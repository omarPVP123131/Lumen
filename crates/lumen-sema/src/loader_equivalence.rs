//! Differential oracle lives below the frozen reference to access its private
//! passes without exposing test-only APIs in the production loader.
use super as old;
use super::super as live;
use lumen_parser::ast::*;
use serde_json::{json, Value};
use std::{
    collections::{HashMap, HashSet},
    fs,
    path::{Path, PathBuf},
};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn save(name: &str, value: &Value) {
    if let Some(dir) = std::env::var_os("LUMEN_LOADER_OUT") {
        let dir = PathBuf::from(dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(name), serde_json::to_string_pretty(value).unwrap()).unwrap();
    }
}

// Exact serde tree comparison: no normalization, no span/name filtering.
fn old_outcome(result: Result<Program, old::ModuleError>) -> Value {
    match result {
        Ok(ast) => json!({"ok":ast}),
        Err(error) => {
            let error = match error {
                old::ModuleError::Io { path, message } => {
                    json!({"kind":"Io","path":path,"message":message})
                }
                old::ModuleError::Lex { path, details } => {
                    json!({"kind":"Lex","path":path,"details":details})
                }
                old::ModuleError::Parse { path, details } => {
                    json!({"kind":"Parse","path":path,"details":details})
                }
                old::ModuleError::Circular { path, span } => {
                    json!({"kind":"Circular","path":path,"span":span})
                }
            };
            json!({"error":error})
        }
    }
}
fn live_outcome(result: Result<Program, live::ModuleError>) -> Value {
    match result {
        Ok(ast) => json!({"ok":ast}),
        Err(error) => {
            let error = match error {
                live::ModuleError::Io { path, message } => {
                    json!({"kind":"Io","path":path,"message":message})
                }
                live::ModuleError::Lex { path, details } => {
                    json!({"kind":"Lex","path":path,"details":details})
                }
                live::ModuleError::Parse { path, details } => {
                    json!({"kind":"Parse","path":path,"details":details})
                }
                live::ModuleError::Circular { path, span } => {
                    json!({"kind":"Circular","path":path,"span":span})
                }
            };
            json!({"error":error})
        }
    }
}

fn first_difference(left: &Value, right: &Value, path: &str) -> Option<String> {
    if left == right {
        return None;
    }
    match (left, right) {
        (Value::Array(a), Value::Array(b)) if a.len() == b.len() => {
            for (i, (x, y)) in a.iter().zip(b).enumerate() {
                if let Some(diff) = first_difference(x, y, &format!("{path}/{i}")) {
                    return Some(diff);
                }
            }
        }
        (Value::Object(a), Value::Object(b)) if a.keys().eq(b.keys()) => {
            for (key, x) in a {
                if let Some(diff) = first_difference(x, &b[key], &format!("{path}/{key}")) {
                    return Some(diff);
                }
            }
        }
        _ => {}
    }
    Some(format!(
        "{path}: old={} new={}",
        left.to_string().chars().take(200).collect::<String>(),
        right.to_string().chars().take(200).collect::<String>()
    ))
}

fn compare_disk(source: &str, path: &Path) -> (Value, Value) {
    let search = vec![root().join("stdlib"), root().join("examples")];
    let expected =
        old_outcome(old::ModuleLoader::new(search.clone()).resolve_imports(source, path));
    let actual = live_outcome(live::ModuleLoader::new(search).resolve_imports(source, path));
    (expected, actual)
}

fn nv_files(dir: &Path, files: &mut Vec<PathBuf>) {
    let mut entries: Vec<_> = fs::read_dir(dir)
        .unwrap()
        .map(|x| x.unwrap().path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            nv_files(&path, files);
        } else if path.extension().is_some_and(|e| e == "nv") {
            files.push(path);
        }
    }
}

#[test]
fn loader_equivalencia_examples_y_stdlib_sin_excluir_errores() {
    let mut files = Vec::new();
    nv_files(&root().join("examples"), &mut files);
    nv_files(&root().join("stdlib"), &mut files);
    assert!(!files.is_empty());
    let mut records = Vec::new();
    let mut differences = Vec::new();
    let mut ok_count = 0;
    for path in &files {
        let source = fs::read_to_string(path).unwrap();
        let (expected, actual) = compare_disk(&source, path);
        let diff = first_difference(&expected, &actual, "");
        if let Some(d) = &diff {
            differences.push(format!("{}: {d}", path.display()));
        }
        if actual.get("ok").is_some() {
            ok_count += 1;
        }
        // Inventory imports lexically, not regex; malformed roots remain listed.
        let (tokens, _) = lumen_lexer::Lexer::new(&source).tokenize();
        let imports = tokens
            .iter()
            .filter(|t| {
                matches!(
                    t.kind,
                    lumen_lexer::TokenKind::Importar | lumen_lexer::TokenKind::Import
                )
            })
            .count();
        let (raw_ast, _) = lumen_parser::Parser::new(tokens).parse();
        let module_imports = raw_ast.iter().filter(|node| matches!(node,
            DeclOrStmt::Stmt(Stmt::Import { path, .. }) if path != "ingles" && path != "english"
        )).count();
        records.push(json!({"file":path.strip_prefix(root()).unwrap(),"source_module_imports":module_imports,"source_import_tokens":imports,"status":if actual.get("ok").is_some(){"resolved"}else{"baseline-error"},"nodes":actual.get("ok").and_then(Value::as_array).map(Vec::len),"error":actual.get("error"),"difference":diff}));
    }
    // Also import every stdlib file as a module: official raw-FFI privileges
    // differ from opening the same file as a root. No source is silently skipped.
    let mut modules = Vec::new();
    nv_files(&root().join("stdlib"), &mut modules);
    for path in modules {
        let source = format!("importar \"{}\";", path.display());
        let (expected, actual) =
            compare_disk(&source, &root().join("__loader_equivalence_driver__.nv"));
        let diff = first_difference(&expected, &actual, "");
        if let Some(d) = &diff {
            differences.push(format!("module {}: {d}", path.display()));
        }
        records.push(json!({"imported_module":path.strip_prefix(root()).unwrap(),"status":if actual.get("ok").is_some(){"resolved"}else{"baseline-error"},"nodes":actual.get("ok").and_then(Value::as_array).map(Vec::len),"error":actual.get("error"),"difference":diff}));
    }
    save(
        "disco.json",
        &json!({"root_files":files.len(),"root_resolved":ok_count,"records":records,"differences":differences}),
    );
    assert!(
        ok_count > 0,
        "Must exercise successful resolutions, not only matching errors"
    );
    assert!(differences.is_empty(), "{}", differences.join("\n"));
}

fn memory_case(files: &[(&str, &str)], source: &str) -> (Value, Value) {
    let files: HashMap<String, String> = files
        .iter()
        .map(|(name, source)| (name.to_string(), source.to_string()))
        .collect();
    let path = Path::new("__lumen_mem__/driver.nv");
    (
        old_outcome(
            old::ModuleLoader::with_memory_files(files.clone()).resolve_imports(source, path),
        ),
        live_outcome(live::ModuleLoader::with_memory_files(files).resolve_imports(source, path)),
    )
}

#[test]
fn loader_equivalencia_alias_sombras_transitivos_y_errores() {
    let valid = "entero global=7; funcion entero f(entero x=global) { retornar x+global; }";
    type MemoryCase<'a> = (&'a str, Vec<(&'a str, &'a str)>, &'a str);
    let cases: Vec<MemoryCase<'_>> = vec![
        ("alias",vec![("util.nv",valid)],"importar util como u; imprimir(u_f(1));"),
        ("duplicate",vec![("util.nv",valid)],"importar util; importar util; imprimir(util_f(1));"),
        ("transitive",vec![("a.nv","importar b; funcion entero usar(){ retornar b_dato(); }"),("b.nv","funcion entero dato(){retornar 9;}")],"importar a; imprimir(usar());"),
        ("own-definition",vec![("a.nv","funcion entero f(){retornar 2;}")],"importar a; funcion entero f(){retornar 3;} imprimir(f());"),
        ("ambiguous",vec![("a.nv","funcion entero f(){retornar 2;}"),("b.nv","funcion entero f(){retornar 3;}")],"importar a; importar b; imprimir(f());"),
        ("missing",vec![],"importar __missing_loader_fixture__;"),
        ("parse-error",vec![("a.nv","entero x = ;")],"importar a;"),
        ("lex-error",vec![("a.nv","sea x=@;")],"importar a;"),
        ("ffi-boundary",vec![("a.nv","bloque_c { int x; }")],"importar a;"),
        ("cycle",vec![("a.nv","importar b; entero a=1;"),("b.nv","importar a; entero b=2;")],"importar a;"),
        ("self-import",vec![("a.nv","importar a; entero x=1;")],"importar a;"),
        ("shadow-lambda",vec![("a.nv","entero x=3; funcion entero f(entero x) { sea g=funcion(entero x){ retornar x; }; { entero x=5; imprimir(x); } retornar x; }")],"importar a; imprimir(a_f(2));"),
        ("query-comprehension",vec![("a.nv","entero x=3; lista<entero> nums=[1,2]; sea doble=[x*2 para x en nums si x>0]; sea r=consultar x en nums donde x>0 ordenar_por x descendente seleccionar x;")],"importar a;"),
        ("casts",vec![("a.nv","estructura Caja { valor: entero } sea x=1; sea y=x como Caja; sea z=x como lista<Caja>;")],"importar a;"),
        ("baseline-silent-signature", vec![("a.nv", "funcion entero f( {")], "importar a;"),
        ("generic-typevar-explicit", vec![("a.nv", "estructura Caja<T>{valor:T} funcion opcion<lista<T>> f<T>(resultado<Caja<T>,texto> x){retornar ninguno;}")], "importar a;"),
    ];
    let mut results = Vec::new();
    let mut differences = Vec::new();
    for (name, files, source) in cases {
        let (expected, actual) = memory_case(&files, source);
        let expected_error = matches!(
            name,
            "ambiguous"
                | "missing"
                | "parse-error"
                | "lex-error"
                | "ffi-boundary"
                | "baseline-silent-signature"
        );
        assert_eq!(
            expected.get("error").is_some(),
            expected_error,
            "Unexpected baseline classification for {name}: {expected}"
        );
        if name == "baseline-silent-signature" {
            // Antes parse_type retornaba None sin diagnóstico. Ambas rutas
            // comparten parser: no cambiar ni regenerar las referencias loader.
            assert_eq!(expected["error"]["kind"], "Parse");
            assert_eq!(
                expected["error"]["details"],
                json!(["E021 [1:19]: Se esperaba un tipo (Escribe un tipo válido)"])
            );
        }
        let diff = first_difference(&expected, &actual, "");
        if let Some(d) = &diff {
            differences.push(format!("{name}: {d}"));
        }
        results.push(json!({"id":name,"outcome":actual,"difference":diff}));
    }
    save(
        "memoria.json",
        &json!({"cases":results,"differences":differences}),
    );
    assert!(differences.is_empty(), "{}", differences.join("\n"));
}

#[test]
fn loader_equivalencia_79_raices_ast_con_spans_y_metadatos() {
    let fixtures: Vec<Value> = serde_json::from_str(
        &fs::read_to_string(root().join("tests/gramatica/ast-variantes.json")).unwrap(),
    )
    .unwrap();
    let known: HashSet<String> = ["otro".to_string()].into_iter().collect();
    let private: HashSet<String> = ["marker".to_string()].into_iter().collect();
    let mut results = Vec::new();
    for fixture in fixtures {
        let ast = fixture["ast"].clone();
        let (expected, actual) = match fixture["group"].as_str().unwrap() {
            "DeclOrStmt" => {
                let mut a: Program = vec![serde_json::from_value(ast).unwrap()];
                let mut b = a.clone();
                old::prefix_program(&mut a, "modulo", &known, &private);
                live::prefix_program(&mut b, "modulo", &known, &private);
                (json!(a), json!(b))
            }
            "Decl" | "Stmt" | "Expr" => {
                let node = match fixture["group"].as_str().unwrap() {
                    "Decl" => DeclOrStmt::Decl(serde_json::from_value(ast).unwrap()),
                    "Stmt" => DeclOrStmt::Stmt(serde_json::from_value(ast).unwrap()),
                    _ => {
                        let expr: Expr = serde_json::from_value(ast).unwrap();
                        let span = expr.span();
                        DeclOrStmt::Stmt(Stmt::Expr {
                            expr: Box::new(expr),
                            span,
                        })
                    }
                };
                let mut a = vec![node];
                let mut b = a.clone();
                old::prefix_program(&mut a, "modulo", &known, &private);
                live::prefix_program(&mut b, "modulo", &known, &private);
                (json!(a), json!(b))
            }
            "Type" => {
                let mut a: Type = serde_json::from_value(ast).unwrap();
                let mut b = a.clone();
                old::prefix_type(&mut a, "modulo", &known);
                live::prefix_type(&mut b, "modulo", &known);
                (json!(a), json!(b))
            }
            other => panic!("Unknown AST group {other}"),
        };
        let diff = first_difference(&expected, &actual, "");
        results
            .push(json!({"group":fixture["group"],"variant":fixture["variant"],"difference":diff}));
        assert!(
            diff.is_none(),
            "{} {}: {diff:?}",
            fixture["group"],
            fixture["variant"]
        );
    }
    save("ast.json", &json!({"cases":results}));
}

#[test]
fn loader_comparador_detecta_cambios_de_nombres_y_spans() {
    let original = json!({"Ident":{"name":"a_x","span":{"start":{"line":1,"col":2},"end":{"line":1,"col":3}}}});
    let mut changed = original.clone();
    changed["Ident"]["name"] = json!("x");
    assert!(first_difference(&original, &changed, "")
        .unwrap()
        .contains("name"));
    changed = original.clone();
    changed["Ident"]["span"]["start"]["line"] = json!(9);
    assert!(first_difference(&original, &changed, "")
        .unwrap()
        .contains("span/start/line"));
}

#[test]
fn loader_equivalencia_tipos_con_y_sin_parametros() {
    let fixtures: Vec<Value> = serde_json::from_str(
        &fs::read_to_string(root().join("tests/gramatica/ast-variantes.json")).unwrap(),
    )
    .unwrap();
    let mut types: Vec<Type> = fixtures
        .iter()
        .filter(|f| f["group"] == "Type")
        .map(|f| serde_json::from_value(f["ast"].clone()).unwrap())
        .collect();
    for name in [
        "T",
        "Caja",
        "Infer",
        "Self",
        "self",
        "este",
        "",
        "otro_Caja",
        "__lumen_native_private__x",
    ] {
        types.push(Type::Struct(name.to_string()));
        types.push(Type::GenericStruct {
            name: name.to_string(),
            args: vec![
                Type::Struct("T".into()),
                Type::Opcion(Box::new(Type::Struct("Caja".into()))),
            ],
        });
    }
    let nested = Type::Resultado {
        ok: Box::new(Type::Func {
            param_types: vec![Type::Prestado {
                inner: Box::new(Type::Struct("T".into())),
                mutable: true,
            }],
            return_type: Box::new(Type::Lista(Box::new(Type::Struct("Caja".into())))),
        }),
        err: Box::new(Type::Dueno(Box::new(Type::Tuple(vec![
            Type::Struct("Self".into()),
            Type::ImplTrait("Rasgo".into()),
        ])))),
    };
    types.push(nested);
    let known: HashSet<String> = ["otro".to_string()].into_iter().collect();
    let contexts: Vec<HashSet<String>> = vec![
        HashSet::new(),
        ["T".into()].into_iter().collect(),
        ["T".into(), "Caja".into()].into_iter().collect(),
    ];
    let mut records = Vec::new();
    let mut differences = Vec::new();
    for (index, ty) in types.iter().enumerate() {
        let mut a = ty.clone();
        let mut b = ty.clone();
        old::prefix_type(&mut a, "m", &known);
        live::prefix_type(&mut b, "m", &known);
        let diff = first_difference(&json!(a), &json!(b), "");
        if let Some(d) = &diff {
            differences.push(format!("ordinary {index}: {d}"));
        }
        records.push(json!({"index":index,"context":"ordinary","input":ty,"old":a,"new":b,"difference":diff}));
        for (context, params) in contexts.iter().enumerate() {
            let mut a = ty.clone();
            let mut b = ty.clone();
            old::prefix_type_with_params(&mut a, "m", params, &known);
            live::prefix_type_with_params(&mut b, "m", params, &known);
            let diff = first_difference(&json!(a), &json!(b), "");
            if let Some(d) = &diff {
                differences.push(format!("generic {index}/{context}: {d}"));
            }
            records.push(json!({"index":index,"context":context,"input":ty,"old":a,"new":b,"difference":diff}));
        }
    }
    save(
        "tipos.json",
        &json!({"type_inputs":types.len(),"cases":records,"differences":differences}),
    );
    assert!(differences.is_empty(), "{}", differences.join("\n"));
}

#[test]
fn loader_equivalencia_ambitos_y_orden_de_bindings() {
    let cases = [
        ("initializer-shadow", "entero x=7; funcion entero f(){ entero x=x; retornar x; }"),
        ("default-outer", "entero x=7; funcion entero f(entero x=x){ retornar x; }"),
        ("nested-function", "entero g=2; funcion entero f(){ funcion entero h(entero n=g){retornar n+g;} retornar h(); }"),
        ("generic-function-struct", "estructura Caja<T> { valor:T } funcion T identidad<T>(T x){ retornar x; }"),
        ("generic-nested-types", "estructura Caja<T>{valor:T} funcion opcion<lista<T>> f<T>(resultado<lista<T>,texto> x){ retornar ninguno; }"),
        ("if-branches", "entero x=7; funcion entero f(booleano c){ si c {entero x=1; imprimir(x);} sino {entero x=2; imprimir(x);} retornar x; }"),
        ("block", "entero x=7; funcion entero f(){ { entero x=3; imprimir(x); } retornar x; }"),
        ("while", "entero x=7; funcion entero f(){ mientras x>0 { entero x=1; romper; } retornar x; }"),
        ("classic-for-init", "entero g=7; funcion entero f(){ para(entero i=g; i<g; i=i+1){ entero g=2; imprimir(i+g); } retornar g; }"),
        ("foreach-collision", "lista<entero> x=[1,2]; funcion vacio f(){ para x en x {imprimir(x);} imprimir(x); }"),
        ("try-catch", "texto e=\"global\"; funcion vacio f(){intentar {imprimir(e);} atrapar(e){imprimir(e);} imprimir(e);}"),
        ("defer", "entero g=2; funcion entero f(){ posponer {entero g=3; imprimir(g);} retornar g; }"),
        ("decl-destructure", "entero g=2; sea a,sea b=(g,g); funcion entero f(){sea a,sea b=(g,g); retornar a+b+g;}"),
        ("match-guard-alternatives", "entero g=2; funcion vacio f(){ elegir(g){caso 1 | g si g>0: entero g=9; imprimir(g); defecto: imprimir(g);} imprimir(g); }"),
        ("if-let", "entero x=2; opcion<entero> opt=algun(1); funcion vacio f(){si sea algun(x)=opt {imprimir(x);} sino {imprimir(x);} imprimir(x);}"),
        ("guard-let", "entero x=2; opcion<entero> opt=algun(1); funcion vacio f(){sea algun(x)=opt sino {retornar;} imprimir(x);}"),
        ("lambda-default", "entero g=2; sea f=funcion(entero x=g){retornar x+g;};"),
        ("impl", "estructura Caja{valor:entero} impl Caja{funcion entero obtener(prestado mut este){retornar este.valor;}}"),
        ("enum", "enum Estado{Bien(entero),Mal(texto)} funcion Estado f(){retornar Estado::Bien(2);}"),
        ("constant", "const entero g=2; funcion entero f(){const entero g=3; retornar g;}"),
    ];
    let mut records = Vec::new();
    let mut differences = Vec::new();
    for (name, module) in cases {
        let (expected, actual) = memory_case(&[("m.nv", module)], "importar m;");
        assert!(
            expected.get("ok").is_some(),
            "Fixture {name} must load before migration: {expected}"
        );
        let diff = first_difference(&expected, &actual, "");
        if let Some(d) = &diff {
            differences.push(format!("{name}: {d}"));
        }
        records
            .push(json!({"id":name,"source":module,"old":expected,"new":actual,"difference":diff}));
    }
    save(
        "ambitos.json",
        &json!({"cases":records,"differences":differences}),
    );
    assert!(differences.is_empty(), "{}", differences.join("\n"));
}

fn transitive_outcomes(
    program: Program,
    initial: &HashSet<String>,
    imported: &HashSet<String>,
    known: &HashSet<String>,
) -> (Value, Value) {
    let mut expected = program.clone();
    let mut actual = program;
    let mut old_locals = initial.clone();
    let mut new_locals = initial.clone();
    let mut old_errors = Vec::new();
    let mut new_errors = Vec::new();
    for node in &mut expected {
        old::fix_transitive_node(node, &mut old_locals, imported, known, &mut old_errors);
    }
    for node in &mut actual {
        live::fix_transitive_node(node, &mut new_locals, imported, known, &mut new_errors);
    }
    // Only set iteration order is canonicalized. AST/spans and the diagnostic
    // sequence (before flatten's sort/dedup) are compared without normalization.
    let old_locals: std::collections::BTreeSet<_> = old_locals.into_iter().collect();
    let new_locals: std::collections::BTreeSet<_> = new_locals.into_iter().collect();
    (
        json!({"ast":expected,"locals":old_locals,"ambiguities":old_errors}),
        json!({"ast":actual,"locals":new_locals,"ambiguities":new_errors}),
    )
}

fn qualify_fixture_markers(value: &mut Value) {
    match value {
        Value::String(s) if s == "marker" => *s = "a_marker".into(),
        Value::Object(map) => {
            for child in map.values_mut() {
                qualify_fixture_markers(child);
            }
        }
        Value::Array(items) => {
            for child in items {
                qualify_fixture_markers(child);
            }
        }
        _ => {}
    }
}

#[test]
fn loader_equivalencia_transitivos_79_raices_cinco_contextos() {
    let fixtures: Vec<Value> = serde_json::from_str(
        &fs::read_to_string(root().join("tests/gramatica/ast-variantes.json")).unwrap(),
    )
    .unwrap();
    let known: HashSet<String> = ["a".into(), "b".into()].into_iter().collect();
    let mut records = Vec::new();
    let mut differences = Vec::new();
    for context in 0..5 {
        let names: &[&str] = match context {
            0 => &[],
            1 => &["a_marker", "a_a_marker"],
            2 | 3 => &["a_marker", "b_marker", "a_a_marker"],
            _ => &["a_a_marker", "b_a_marker"],
        };
        let imported: HashSet<String> = names.iter().map(|s| s.to_string()).collect();
        let initial: HashSet<String> = if context == 3 {
            ["marker".into()].into_iter().collect()
        } else {
            HashSet::new()
        };
        for fixture in &fixtures {
            let mut ast = fixture["ast"].clone();
            if context == 4 {
                qualify_fixture_markers(&mut ast);
            }
            let node = match fixture["group"].as_str().unwrap() {
                "DeclOrStmt" => serde_json::from_value(ast).unwrap(),
                "Decl" => DeclOrStmt::Decl(serde_json::from_value(ast).unwrap()),
                "Stmt" => DeclOrStmt::Stmt(serde_json::from_value(ast).unwrap()),
                "Expr" => {
                    let expr: Expr = serde_json::from_value(ast).unwrap();
                    let span = expr.span();
                    DeclOrStmt::Stmt(Stmt::Expr {
                        expr: Box::new(expr),
                        span,
                    })
                }
                "Type" => serde_json::from_value(json!({"Decl":{"Variable":{
                    "name":"holder","var_type":ast,"init":null,
                    "span":{"start":{"line":1,"col":1},"end":{"line":1,"col":2}}
                }}}))
                .unwrap(),
                other => panic!("Unknown AST group {other}"),
            };
            let (expected, actual) = transitive_outcomes(vec![node], &initial, &imported, &known);
            let diff = first_difference(&expected, &actual, "");
            if let Some(d) = &diff {
                differences.push(format!(
                    "{context} {} {}: {d}",
                    fixture["group"], fixture["variant"]
                ));
            }
            records.push(json!({"context":context,"group":fixture["group"],"variant":fixture["variant"],"old":expected,"new":actual,"difference":diff}));
        }
    }
    save(
        "transitivos-ast.json",
        &json!({"contexts":["none","unique","ambiguous","shadowed","known-prefix"],"cases":records,"differences":differences}),
    );
    assert!(differences.is_empty(), "{}", differences.join("\n"));
}

#[test]
fn loader_equivalencia_transitivos_bindings_y_diagnosticos() {
    let cases=[
        ("call","imprimir(f());"),
        ("own-definition","funcion entero f(){retornar 3;} imprimir(f());"),
        ("qualified","imprimir(a_f());"),
        ("parameter","funcion vacio p(entero f){imprimir(f);} imprimir(f());"),
        ("initializer-before-binding","funcion vacio p(){entero x=x; imprimir(x);} imprimir(x);"),
        ("assignment-binding","funcion vacio p(){x=x; imprimir(x);} imprimir(x);"),
        ("if-branches","funcion vacio p(booleano c){si c {entero x=1; imprimir(x);} sino {imprimir(x);} imprimir(x);}"),
        ("block","funcion vacio p(){{entero x=1; imprimir(x);} imprimir(x);}"),
        ("while","funcion vacio p(){mientras x>0 {entero x=1; romper;} imprimir(x);}"),
        ("for-init-update","funcion vacio p(){para(entero i=f();i<x;i=i+1){entero x=1; imprimir(x+i);} imprimir(x);}"),
        ("foreach-before-binding","funcion vacio p(){para x en x {imprimir(x);} imprimir(x);}"),
        ("if-let","funcion vacio p(){si sea algun(x)=opt {imprimir(x);} sino {imprimir(x);} imprimir(x);}"),
        ("guard-let","funcion vacio p(){sea algun(x)=opt sino {imprimir(x);retornar;} imprimir(x);}"),
        ("catch-variable","funcion vacio p(){intentar {imprimir(e);} atrapar(e){imprimir(e);} imprimir(e);}"),
        ("match-alternatives","funcion vacio p(){elegir(x){caso x | g si g>0:imprimir(x); defecto:imprimir(x);}}"),
        ("nested-pattern","funcion vacio p(){si sea Estado::Bien(x)=valor {imprimir(x);} imprimir(x);}"),
        ("destructure","funcion vacio p(){sea x,sea y=(x,f());imprimir(x+y);} imprimir(x);"),
        ("ignored-default","funcion entero p(entero n=f()){retornar f();}"),
        ("ignored-lambda","sea p=funcion(entero n){retornar f();};imprimir(f());"),
        ("ignored-cast","sea y=x como entero;imprimir(x);"),
        ("ignored-method","sea y=x.metodo(f());imprimir(x);"),
        ("index-field","imprimir(xs[f()].dato);"),
        ("ignored-stores","caja.valor=f();xs[f()]=x;imprimir(x);"),
        ("ignored-defer","posponer {imprimir(f());} imprimir(f());"),
        ("ignored-comprehension","sea c=[x para x en nums];imprimir(x);"),
        ("ignored-query","sea c=consultar x en nums donde x>0 seleccionar x;imprimir(x);"),
    ];
    let known: HashSet<String> = ["a".into(), "b".into()].into_iter().collect();
    let mut records = Vec::new();
    let mut differences = Vec::new();
    for ambiguous in [false, true] {
        let mut imported: HashSet<String> = [
            "f", "x", "opt", "g", "e", "Caja", "Estado", "xs", "caja", "nums", "valor",
        ]
        .iter()
        .map(|s| format!("a_{s}"))
        .collect();
        if ambiguous {
            imported.extend(["b_f".into(), "b_x".into()]);
        }
        for (name, source) in cases {
            let (tokens, errors) = lumen_lexer::Lexer::new(source).tokenize();
            assert!(errors.is_empty(), "{name}: {errors:?}");
            let (program, errors) = lumen_parser::Parser::new(tokens).parse();
            assert!(errors.is_empty(), "{name}: {errors:?}");
            let initial = old::collect_module_declarations(&program);
            let (expected, actual) = transitive_outcomes(program, &initial, &imported, &known);
            let diff = first_difference(&expected, &actual, "");
            if let Some(d) = &diff {
                differences.push(format!("{name}/{ambiguous}: {d}"));
            }
            records.push(json!({"id":name,"ambiguous_context":ambiguous,"source":source,"old":expected,"new":actual,"difference":diff}));
        }
    }
    save(
        "transitivos-fuentes.json",
        &json!({"cases":records,"differences":differences}),
    );
    assert!(differences.is_empty(), "{}", differences.join("\n"));
}

#[test]
fn loader_equivalencia_transitivos_cadenas_y_alias() {
    type ModulesCase<'a> = (&'a str, Vec<(&'a str, &'a str)>, &'a str, bool);
    let base = "entero x=5; funcion entero dato(){retornar 7;}";
    let cases: Vec<ModulesCase<'_>> = vec![
        (
            "chain",
            vec![
                ("base.nv", base),
                (
                    "a.nv",
                    "importar base; funcion entero envolver(){retornar dato();}",
                ),
            ],
            "importar a; imprimir(dato());",
            false,
        ),
        (
            "aliased-chain",
            vec![
                ("base.nv", base),
                (
                    "a.nv",
                    "importar base como b; funcion entero envolver(){retornar dato();}",
                ),
            ],
            "importar a como lib; imprimir(dato());",
            false,
        ),
        (
            "diamond",
            vec![
                ("base.nv", base),
                (
                    "a.nv",
                    "importar base; funcion entero fa(){retornar dato();}",
                ),
                (
                    "b.nv",
                    "importar base; funcion entero fb(){retornar dato();}",
                ),
            ],
            "importar a; importar b; imprimir(dato());",
            false,
        ),
        (
            "ambiguity",
            vec![("a.nv", base), ("b.nv", base)],
            "importar a; importar b; imprimir(dato());",
            true,
        ),
        (
            "ambiguity-reversed",
            vec![("a.nv", base), ("b.nv", base)],
            "importar b; importar a; imprimir(dato());",
            true,
        ),
        (
            "explicit-prefix",
            vec![("a.nv", base), ("b.nv", base)],
            "importar a; importar b; imprimir(a_dato());",
            false,
        ),
        (
            "own-function",
            vec![("a.nv", base), ("b.nv", base)],
            "importar a; importar b; funcion entero dato(){retornar 3;} imprimir(dato());",
            false,
        ),
        (
            "local-shadow",
            vec![("a.nv", base), ("b.nv", base)],
            "importar a; importar b; funcion vacio p(entero x){imprimir(x);}",
            false,
        ),
    ];
    let mut records = Vec::new();
    let mut differences = Vec::new();
    for (name, files, source, error_expected) in cases {
        let (expected, actual) = memory_case(&files, source);
        assert_eq!(
            expected.get("error").is_some(),
            error_expected,
            "Unexpected baseline for {name}: {expected}"
        );
        let diff = first_difference(&expected, &actual, "");
        if let Some(d) = &diff {
            differences.push(format!("{name}: {d}"));
        }
        records.push(json!({"id":name,"old":expected,"new":actual,"difference":diff}));
    }
    save(
        "transitivos-modulos.json",
        &json!({"cases":records,"differences":differences}),
    );
    assert!(differences.is_empty(), "{}", differences.join("\n"));
}

fn sorted_names(names: HashSet<String>) -> Vec<String> {
    let mut names: Vec<_> = names.into_iter().collect();
    names.sort();
    names
}

#[test]
fn loader_equivalencia_colectores_raices_y_estados() {
    let fixtures: Vec<Value> = serde_json::from_str(
        &fs::read_to_string(root().join("tests/gramatica/ast-variantes.json")).unwrap(),
    )
    .unwrap();
    let mut records = Vec::new();
    let mut differences = Vec::new();
    for fixture in &fixtures {
        let ast = fixture["ast"].clone();
        let node = match fixture["group"].as_str().unwrap() {
            "DeclOrStmt" => serde_json::from_value(ast).unwrap(),
            "Decl" => DeclOrStmt::Decl(serde_json::from_value(ast).unwrap()),
            "Stmt" => DeclOrStmt::Stmt(serde_json::from_value(ast).unwrap()),
            "Expr" => {
                let expr: Expr = serde_json::from_value(ast).unwrap();
                let span = expr.span();
                DeclOrStmt::Stmt(Stmt::Expr {
                    expr: Box::new(expr),
                    span,
                })
            }
            "Type" => serde_json::from_value(json!({"Decl":{"Variable":{
                "name":"holder","var_type":ast,"init":null,
                "span":{"start":{"line":1,"col":1},"end":{"line":1,"col":2}}
            }}}))
            .unwrap(),
            other => panic!("Unknown group {other}"),
        };
        let program = vec![node];
        let before = serde_json::to_value(&program).unwrap();
        let expected = sorted_names(old::collect_module_declarations(&program));
        let actual = sorted_names(live::collect_module_declarations(&program));
        if expected != actual {
            differences.push(format!(
                "module {} {}: {expected:?} != {actual:?}",
                fixture["group"], fixture["variant"]
            ));
        }
        assert_eq!(before, serde_json::to_value(&program).unwrap());
        records.push(json!({"collector":"module","group":fixture["group"],"variant":fixture["variant"],"old":expected,"new":actual,"ast":before}));
        if fixture["group"] == "Expr" {
            let expr: Expr = serde_json::from_value(fixture["ast"].clone()).unwrap();
            for seed in [vec![], vec!["sentinel"], vec!["marker", "sentinel"]] {
                let initial: HashSet<String> = seed.iter().map(|s| s.to_string()).collect();
                let mut expected = initial.clone();
                let mut actual = initial;
                old::collect_pattern_idents(&expr, &mut expected);
                live::collect_pattern_idents(&expr, &mut actual);
                let expected = sorted_names(expected);
                let actual = sorted_names(actual);
                if expected != actual {
                    differences.push(format!(
                        "pattern {} {seed:?}: {expected:?} != {actual:?}",
                        fixture["variant"]
                    ));
                }
                records.push(json!({"collector":"pattern","variant":fixture["variant"],"seed":seed,"old":expected,"new":actual,"ast":fixture["ast"]}));
            }
        }
    }
    save(
        "colectores-ast.json",
        &json!({"cases":records,"differences":differences}),
    );
    assert!(differences.is_empty(), "{}", differences.join("\n"));
}

#[test]
fn loader_equivalencia_colectores_fuentes_y_contratos() {
    type SourceCase<'a> = (&'a str, &'a str, &'a [&'a str]);
    let modules: &[SourceCase<'_>]=&[
        ("variable","entero x=1;",&["x"]),
        ("constant","const entero k=2;",&["k"]),
        ("function-boundary","funcion entero f(entero p){entero local=1;funcion entero interna(){retornar 1;} retornar p;}",&["f"]),
        ("struct-fields","estructura Caja<T>{valor:T}",&["Caja"]),
        ("enum-variants","enum Estado{Bien(entero),Mal(texto)}",&["Estado","Bien","Mal"]),
        ("impl-skipped","estructura Caja{valor:entero} impl Caja{funcion entero obtener(prestado mut este){retornar este.valor;}}",&["Caja"]),
        ("assignment","x=valor;",&["x"]),
        ("destructure-underscore","sea a,sea _,sea b=(1,2,3);",&["a","b"]),
        ("duplicates","entero x=1;x=2;const entero x=3;",&["x"]),
        ("block-ignored","{entero local=1;x=2;}",&[]),
        ("if-ignored","si verdadero {entero local=1;} sino {otro=2;}",&[]),
        ("loop-ignored","para(entero i=0;i<2;i=i+1){entero local=1;}",&[]),
        ("foreach-ignored","para item en [1] {entero local=item;}",&[]),
        ("catch-ignored","intentar {entero local=1;} atrapar(e){otro=2;}",&[]),
        ("lambda-body-ignored","sea f=funcion(entero p){entero local=1;retornar p;};",&["f"]),
        ("imports-expressions","importar modulo como alias; imprimir(valor);",&[]),
    ];
    let patterns: &[SourceCase<'_>] = &[
        ("identifier", "x", &["x"]),
        ("call-callee-ignored", "Ctor(x,y)", &["x", "y"]),
        ("enum-name-ignored", "Estado::Bien(x)", &["x"]),
        ("struct-labels-ignored", "Caja{campo:x}", &["x"]),
        (
            "containers",
            "[x,algun(y),exito(z),error(x)]",
            &["x", "y", "z"],
        ),
        ("tuple-duplicates", "(x,y,x)", &["x", "y"]),
        ("grouping-ignored", "(x)", &[]),
        ("binary-subtrees-ignored", "Ctor(x)+y", &[]),
        ("method-ignored", "obj.metodo(x)", &[]),
        ("cast-ignored", "x como entero", &[]),
        ("underscore-is-ident", "_", &["_"]),
        ("lambda-ignored", "funcion(entero p){retornar x;}", &[]),
        ("nested-call", "algun(Ctor(x))", &["x"]),
    ];
    let parse = |source: &str| {
        let (tokens, errors) = lumen_lexer::Lexer::new(source).tokenize();
        assert!(errors.is_empty(), "{source}: {errors:?}");
        let (program, errors) = lumen_parser::Parser::new(tokens).parse();
        assert!(errors.is_empty(), "{source}: {errors:?}");
        program
    };
    let mut records = Vec::new();
    let mut differences = Vec::new();
    for (id, source, names) in modules {
        let program = parse(source);
        let ast = serde_json::to_value(&program).unwrap();
        let expected = sorted_names(old::collect_module_declarations(&program));
        let actual = sorted_names(live::collect_module_declarations(&program));
        let mut contract: Vec<_> = names.iter().map(|s| s.to_string()).collect();
        contract.sort();
        assert_eq!(expected, contract, "Baseline module {id}");
        if expected != actual {
            differences.push(format!("module {id}: {expected:?} != {actual:?}"));
        }
        records.push(json!({"collector":"module","id":id,"source":source,"contract":contract,"old":expected,"new":actual,"ast":ast}));
        assert_eq!(ast, serde_json::to_value(&program).unwrap());
    }
    for (id, expr_source, names) in patterns {
        let source = format!("sea holder={expr_source};");
        let program = parse(&source);
        let DeclOrStmt::Decl(Decl::Variable {
            init: Some(expr), ..
        }) = &program[0]
        else {
            panic!("{id}")
        };
        let ast = serde_json::to_value(expr).unwrap();
        let mut expected = HashSet::new();
        let mut actual = HashSet::new();
        old::collect_pattern_idents(expr, &mut expected);
        live::collect_pattern_idents(expr, &mut actual);
        let expected = sorted_names(expected);
        let actual = sorted_names(actual);
        let mut contract: Vec<_> = names.iter().map(|s| s.to_string()).collect();
        contract.sort();
        assert_eq!(expected, contract, "Baseline pattern {id}");
        if expected != actual {
            differences.push(format!("pattern {id}: {expected:?} != {actual:?}"));
        }
        records.push(json!({"collector":"pattern","id":id,"source":source,"contract":contract,"old":expected,"new":actual,"ast":ast}));
        assert_eq!(ast, serde_json::to_value(expr).unwrap());
    }
    save(
        "colectores-fuentes.json",
        &json!({"cases":records,"differences":differences}),
    );
    assert!(differences.is_empty(), "{}", differences.join("\n"));
}
