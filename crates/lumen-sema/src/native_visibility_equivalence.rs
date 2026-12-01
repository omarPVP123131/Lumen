//! Independent pass-level oracle: unlike loader_reference, this calls a frozen
//! native resolver with its own NativeSymbol type, not the production dependency.
use crate::{native_visibility as live, native_visibility_reference as old};
use lumen_parser::ast::*;
use serde_json::{json, Value};
use std::{collections::HashMap, fs, path::PathBuf};

type SymbolSpec = (String, String, String);

fn save(name: &str, data: &Value) {
    if let Some(dir) = std::env::var_os("LUMEN_LOADER_OUT") {
        let dir = PathBuf::from(dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(name), serde_json::to_string_pretty(data).unwrap()).unwrap();
    }
}

fn outcomes(program: Program, specs: &[SymbolSpec], implementation: bool) -> (Value, Value) {
    let mut expected = program.clone();
    let mut actual = program;
    let old_symbols: HashMap<_, _> = specs
        .iter()
        .map(|(exported, original, lowered)| {
            (
                exported.clone(),
                old::NativeSymbol {
                    original: original.clone(),
                    lowered: lowered.clone(),
                },
            )
        })
        .collect();
    let live_symbols: HashMap<_, _> = specs
        .iter()
        .map(|(exported, original, lowered)| {
            (
                exported.clone(),
                live::NativeSymbol {
                    original: original.clone(),
                    lowered: lowered.clone(),
                },
            )
        })
        .collect();
    let expected_errors = old::resolve(&mut expected, &old_symbols, implementation);
    let actual_errors = live::resolve(&mut actual, &live_symbols, implementation);
    // No AST/span/diagnostic filtering, sorting or deduplication.
    (
        json!({"ast":expected,"errors":expected_errors}),
        json!({"ast":actual,"errors":actual_errors}),
    )
}

fn parse(source: &str) -> Program {
    let (tokens, errors) = lumen_lexer::Lexer::new(source).tokenize();
    assert!(errors.is_empty(), "{source}: {errors:?}");
    let (program, errors) = lumen_parser::Parser::new(tokens).parse();
    assert!(errors.is_empty(), "{source}: {errors:?}");
    program
}

fn replace_marker(value: &mut Value) {
    match value {
        Value::String(s) if s == "marker" => *s = "__nativo_privado_a_marker".into(),
        Value::Object(map) => {
            for child in map.values_mut() {
                replace_marker(child);
            }
        }
        Value::Array(items) => {
            for child in items {
                replace_marker(child);
            }
        }
        _ => {}
    }
}

#[test]
fn visibilidad_nativa_diferencial_ast_y_patrones() {
    let fixtures: Vec<Value> = serde_json::from_str(
        &fs::read_to_string(
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../tests/gramatica/ast-variantes.json"),
        )
        .unwrap(),
    )
    .unwrap();
    let mut records = Vec::new();
    let mut differences = Vec::new();
    for context in 0..6 {
        let implementation = matches!(context, 2 | 4);
        let mut specs = Vec::new();
        if context != 0 {
            specs.push((
                "a_marker".into(),
                "marker".into(),
                "__nativo_privado_a_marker".into(),
            ));
        }
        if matches!(context, 3 | 4) {
            specs.push((
                "b_marker".into(),
                "marker".into(),
                "__nativo_privado_b_marker".into(),
            ));
        }
        if context == 5 {
            specs.push((
                "already_lowered".into(),
                "__nativo_privado_a_marker".into(),
                "must_not_rewrite".into(),
            ));
        }
        for fixture in &fixtures {
            let mut ast = fixture["ast"].clone();
            if context == 5 {
                replace_marker(&mut ast);
            }
            let node = match fixture["group"].as_str().unwrap() {
                "DeclOrStmt" => serde_json::from_value(ast.clone()).unwrap(),
                "Decl" => DeclOrStmt::Decl(serde_json::from_value(ast.clone()).unwrap()),
                "Stmt" => DeclOrStmt::Stmt(serde_json::from_value(ast.clone()).unwrap()),
                "Expr" => {
                    let expr: Expr = serde_json::from_value(ast.clone()).unwrap();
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
            let (expected, actual) = outcomes(vec![node], &specs, implementation);
            if expected != actual {
                differences.push(format!(
                    "root/{context}/{}:{}",
                    fixture["group"], fixture["variant"]
                ));
            }
            records.push(json!({"mode":"root","context":context,"group":fixture["group"],"variant":fixture["variant"],"old":expected,"new":actual}));
            if fixture["group"] == "Expr" {
                let mut program=parse("funcion vacio wrapper(){si sea algun(marker)=marker {imprimir(marker);} sino {imprimir(marker);} imprimir(marker);}");
                let DeclOrStmt::Decl(Decl::Function { body, .. }) = &mut program[0] else {
                    unreachable!()
                };
                let DeclOrStmt::Stmt(Stmt::IfLet { pattern, .. }) = &mut body[0] else {
                    unreachable!()
                };
                *pattern = serde_json::from_value(ast).unwrap();
                let (expected, actual) = outcomes(program, &specs, implementation);
                if expected != actual {
                    differences.push(format!("pattern/{context}/{}", fixture["variant"]));
                }
                records.push(json!({"mode":"pattern","context":context,"variant":fixture["variant"],"old":expected,"new":actual}));
            }
        }
    }
    save(
        "visibilidad-ast.json",
        &json!({"contexts":["empty","external","implementation","external-ambiguous","implementation-ambiguous","already-lowered"],"cases":records,"differences":differences}),
    );
    assert!(differences.is_empty(), "{}", differences.join("\n"));
}

#[test]
fn visibilidad_nativa_diferencial_fuentes_y_ambitos() {
    let cases=[
        ("direct","imprimir(_oculto());"),
        ("alias","imprimir(m_oculto());"),
        ("other-alias","imprimir(n_oculto());"),
        ("own-root","entero _oculto=_oculto();imprimir(_oculto);"),
        ("own-function","imprimir(_oculto());funcion entero _oculto(){retornar 1;}"),
        ("nested-function-hoist","funcion vacio f(){imprimir(_oculto());funcion entero _oculto(){retornar 1;}}"),
        ("local-before-binding","funcion vacio f(){entero _oculto=_oculto();imprimir(_oculto);}"),
        ("const-before-binding","funcion vacio f(){const entero _oculto=_oculto();imprimir(_oculto);}"),
        ("param-default","funcion vacio f(entero _oculto=_oculto()){imprimir(_oculto);}"),
        ("param-sequence","funcion vacio f(entero _oculto=1,entero x=_oculto){imprimir(_oculto);}"),
        ("nested-block","funcion vacio f(){{entero _oculto=1;imprimir(_oculto);}imprimir(_oculto);}"),
        ("branches","funcion vacio f(){si _oculto()>0 {entero _oculto=1;} sino {imprimir(_oculto);}imprimir(_oculto);}"),
        ("while","funcion vacio f(){mientras _oculto()>0 {entero _oculto=1;romper;}imprimir(_oculto);}"),
        ("for","funcion vacio f(){para(entero _oculto=_oculto();_oculto<2;_oculto=_oculto+1){imprimir(_oculto);}imprimir(_oculto);}"),
        ("foreach","funcion vacio f(){para _oculto en _oculto {imprimir(_oculto);}imprimir(_oculto);}"),
        ("if-let","funcion vacio f(){si sea algun(_oculto)=_otro {imprimir(_oculto);} sino {imprimir(_oculto);}imprimir(_oculto);}"),
        ("guard-let","funcion vacio f(){sea algun(_oculto)=_otro sino {imprimir(_oculto);retornar;}imprimir(_oculto);}"),
        ("pattern-callee","funcion vacio f(){si sea m_oculto(_oculto)=_otro {imprimir(_oculto);}}"),
        ("pattern-enum","funcion vacio f(){si sea Estado::Bien(_oculto)=_otro {imprimir(_oculto);}}"),
        ("pattern-struct","funcion vacio f(){si sea Caja{campo:_oculto}=_otro {imprimir(_oculto);}}"),
        ("match","funcion vacio f(){elegir(_otro){caso _oculto | _otro si _oculto>0:imprimir(_otro);defecto:imprimir(_oculto);}imprimir(_oculto);}"),
        ("catch","funcion vacio f(){intentar {imprimir(_oculto);}atrapar(_oculto){imprimir(_oculto);}imprimir(_oculto);}"),
        ("defer","funcion vacio f(){posponer {entero _oculto=1;imprimir(_oculto);}imprimir(_oculto);}"),
        ("declaration-destructure","funcion vacio f(){sea _oculto,sea _otro=(_oculto,_otro);imprimir(_oculto+_otro);}"),
        ("assignment","funcion vacio f(){_oculto=_otro;imprimir(_oculto);}"),
        ("stores","obj.campo=_oculto;xs[_oculto]=_otro;"),
        ("lambda","sea f=funcion(entero _oculto=_oculto()){retornar _oculto+_otro;};imprimir(_oculto);"),
        ("cast-method","imprimir((_oculto como entero).metodo(_otro));"),
        ("index-field","imprimir(_oculto[_otro].campo);"),
        ("comprehension","sea ys=[_oculto para _oculto en _oculto si _otro>0];imprimir(_oculto);"),
        ("query","sea ys=consultar _oculto en _oculto donde _otro>0 seleccionar _oculto;imprimir(_oculto);"),
        ("struct-enum-names","sea x=Caja{campo:_oculto};sea y=Estado::Bien(_otro);"),
        ("impl-method","estructura Caja{valor:entero}impl Caja{funcion entero obtener(prestado mut este,entero n=_oculto()){retornar _otro;}}"),
        ("diagnostic-order","imprimir(_otro);imprimir(_oculto);imprimir(_otro);"),
    ];
    let mut records = Vec::new();
    let mut differences = Vec::new();
    for implementation in [false, true] {
        for ambiguous in [false, true] {
            let mut specs = vec![
                (
                    "m_oculto".into(),
                    "_oculto".into(),
                    "__nativo_privado_m_oculto".into(),
                ),
                (
                    "m_otro".into(),
                    "_otro".into(),
                    "__nativo_privado_m_otro".into(),
                ),
            ];
            if ambiguous {
                specs.push((
                    "n_oculto".into(),
                    "_oculto".into(),
                    "__nativo_privado_n_oculto".into(),
                ));
            }
            for (id, source) in cases {
                let (expected, actual) = outcomes(parse(source), &specs, implementation);
                if expected != actual {
                    differences.push(format!("{id}/{implementation}/{ambiguous}"));
                }
                records.push(json!({"id":id,"source":source,"implementation":implementation,"ambiguous":ambiguous,"old":expected,"new":actual}));
            }
        }
    }
    save(
        "visibilidad-fuentes.json",
        &json!({"cases":records,"differences":differences}),
    );
    assert!(differences.is_empty(), "{}", differences.join("\n"));
}

#[test]
fn visibilidad_nativa_contratos_e093_privilegios_y_orden() {
    let specs = vec![(
        "m_oculto".into(),
        "_oculto".into(),
        "__nativo_privado_m_oculto".into(),
    )];
    let source = "_oculto;\nm_oculto;\n_oculto;";
    let contracts=[
        (false,vec!["E093 [1:1]: '_oculto' es implementación interna de un módulo nativo; usa su API pública","E093 [2:1]: 'm_oculto' es implementación interna de un módulo nativo; usa su API pública","E093 [3:1]: '_oculto' es implementación interna de un módulo nativo; usa su API pública"]),
        (true,vec![]),
    ];
    let mut records = Vec::new();
    for (implementation, errors) in contracts {
        let (expected, actual) = outcomes(parse(source), &specs, implementation);
        assert_eq!(expected["errors"], json!(errors));
        assert_eq!(expected, actual);
        let text = serde_json::to_string(&actual["ast"]).unwrap();
        assert_eq!(text.contains("__nativo_privado_m_oculto"), implementation);
        records.push(json!({"id":"exact-diagnostics","implementation":implementation,"old":expected,"new":actual}));
    }
    // Ambiguous shorthand remains forbidden even inside an implementation;
    // an explicit exported alias still identifies one candidate.
    let mut ambiguous = specs.clone();
    ambiguous.push((
        "n_oculto".into(),
        "_oculto".into(),
        "__nativo_privado_n_oculto".into(),
    ));
    for reverse in [false, true] {
        if reverse {
            ambiguous.reverse();
        }
        let (expected, actual) = outcomes(parse("_oculto; m_oculto;"), &ambiguous, true);
        assert_eq!(expected["errors"].as_array().unwrap().len(), 1);
        assert_eq!(expected, actual);
        records.push(json!({"id":"ambiguous-and-explicit","reverse_insertion":reverse,"old":expected,"new":actual}));
    }
    // Internal lowered names are not public source syntax. Preserve the parser's
    // pre-existing E092 rather than relaxing it for this pass-level fixture.
    let (tokens, lex_errors) =
        lumen_lexer::Lexer::new("imprimir(__nativo_privado_m_oculto());").tokenize();
    assert!(lex_errors.is_empty());
    let (_, parse_errors) = lumen_parser::Parser::new(tokens).parse();
    assert!(parse_errors.iter().any(|error| error.code == "E092"));
    let codes: Vec<_> = parse_errors.iter().map(|error| &error.code).collect();
    records
        .push(json!({"id":"source-rejects-lowered","parser_codes":codes,"expected_code":"E092"}));
    save(
        "visibilidad-contratos.json",
        &json!({"cases":records,"differences":[]}),
    );
}
