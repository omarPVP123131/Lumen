//! Contratos fase 1b: posiciones explícitas de tipo frente a inicio ambiguo.
//! Los AST parciales de rechazos no son programas válidos ni contratos semánticos.
use lumen_lexer::{Lexer, TokenKind};
use lumen_parser::{BinOp, Decl, DeclOrStmt, Expr, Parser, Type};
use serde_json::{json, Value};
use std::{fs, path::PathBuf};

fn observe(source: &str, required: &[&str]) -> (Vec<DeclOrStmt>, Value) {
    let (tokens, lexical) = Lexer::new(source).tokenize();
    assert!(lexical.is_empty(), "{source}: {lexical:?}");
    let original = tokens.clone();
    let (ast, errors, suppressed) = Parser::new(tokens.clone()).parse_with_report();
    assert_eq!(
        tokens, original,
        "Parser must not mutate the caller's tokens"
    );
    assert_eq!(
        errors.is_empty(),
        required.is_empty(),
        "{source}: {errors:?}"
    );
    if required.is_empty() {
        assert_eq!(suppressed, 0, "{source}: suppressed diagnostics");
    }
    for code in required {
        assert!(
            errors.iter().any(|e| e.code == *code),
            "{source}: missing {code}: {errors:?}"
        );
    }
    let diagnostics: Vec<_> = errors
        .iter()
        .map(|e| json!({"code":e.code,"message":e.message,"span":e.span,"suggestion":e.suggestion}))
        .collect();
    let report = json!({"source":source,"tokens":tokens,"ast":ast,"lexical":lexical,"errors":diagnostics,"suppressed":suppressed,"required_codes":required});
    (ast, report)
}

fn save(name: &str, observations: Vec<Value>) {
    if let Some(output) = std::env::var_os("LUMEN_GRAMMAR_OUT") {
        let output = PathBuf::from(output);
        fs::create_dir_all(&output).unwrap();
        fs::write(output.join(name), serde_json::to_string_pretty(&json!({"assertions":"PASS","observations":observations,"scope":"Caracterización sintáctica/AST; no ampliación EBNF ni semántica/inferencia certificada"})).unwrap()).unwrap();
    }
}

fn named(name: &str) -> Type {
    Type::Struct(name.into())
}
fn generic(t: Type) -> Type {
    Type::GenericStruct {
        name: "Caja".into(),
        args: vec![t],
    }
}
fn optional(t: Type) -> Type {
    Type::Opcion(Box::new(t))
}

fn variable_type(ast: &[DeclOrStmt]) -> &Type {
    match ast {
        [DeclOrStmt::Decl(Decl::Variable { var_type, .. })] => var_type,
        _ => panic!("Expected single variable: {ast:?}"),
    }
}
fn initializer(ast: &[DeclOrStmt]) -> &Expr {
    match ast {
        [DeclOrStmt::Decl(Decl::Variable {
            init: Some(expr), ..
        })] => expr,
        _ => panic!("Expected single initialized variable: {ast:?}"),
    }
}

#[test]
#[ignore = "deuda parser: sintaxis de genéricos/especialización diverge del spec"]
fn nominal_opcional_cambia_entre_declaracion_firma_campo_y_metodo() {
    let mut rows = Vec::new();
    let (ast, row) = observe("Punto x=origen;", &[]);
    assert_eq!(variable_type(&ast), &named("Punto"));
    rows.push(row);
    for (source, codes) in [
        ("Punto? x=ninguno;", vec!["E012"]),
        ("Caja<entero>? x=ninguno;", vec!["E104"]),
        ("rasgo R{funcion entero f(Punto? x);}", vec![]),
    ] {
        rows.push(observe(source, &codes).1);
    }
    let (ast, row) = observe("funcion Punto? f(Punto? x){retornar x;}", &[]);
    assert!(
        matches!(ast.as_slice(), [DeclOrStmt::Decl(Decl::Function {return_type,params,..})] if *return_type == optional(named("Punto")) && params.len()==1 && params[0].param_type == optional(named("Punto")))
    );
    rows.push(row);
    for (source, expected) in [
        (
            "estructura Contenedor{campo:Punto?}",
            optional(named("Punto")),
        ),
        (
            "estructura Contenedor{campo:Caja<entero>?}",
            optional(generic(Type::Entero)),
        ),
    ] {
        let (ast, row) = observe(source, &[]);
        assert!(
            matches!(ast.as_slice(), [DeclOrStmt::Decl(Decl::Struct {fields,..})] if fields.len()==1 && fields[0].field_type == expected)
        );
        rows.push(row);
    }
    let (ast, row) = observe("sea x=dato como Caja<entero>?;", &[]);
    assert!(
        matches!(initializer(&ast), Expr::Cast {cast_type,..} if *cast_type == optional(generic(Type::Entero)))
    );
    rows.push(row);
    save("contrato-ident-contextos.json", rows);
}

#[test]
#[ignore = "deuda parser: sintaxis de genéricos/especialización diverge del spec"]
fn tipos_explicitos_no_dependen_del_stack_y_lookahead_directo_no_escapa() {
    let mut rows = Vec::new();
    let source = "funcion entero f<T>(){Caja<T> x=datos; retornar 1;}";
    let (ast, row) = observe(source, &[]);
    let [DeclOrStmt::Decl(Decl::Function {
        type_params, body, ..
    })] = ast.as_slice()
    else {
        panic!("Expected function");
    };
    assert_eq!(type_params, &["T"]);
    assert_eq!(variable_type(&body[..1]), &generic(named("T")));
    rows.push(row);
    for (source, codes) in [
        ("funcion entero f<T>(Caja<T> x){retornar 1;}", vec![]),
        ("funcion entero f(Caja<T> x){retornar 1;}", vec![]),
        ("estructura Caja<T>{campo:Caja<T>}", vec![]),
        (
            "funcion entero f<T>(){T? x=ninguno; retornar 1;}",
            vec!["E012"],
        ),
    ] {
        rows.push(observe(source, &codes).1);
    }
    let (recovered, row) = observe(
        "funcion entero f<T>(){Caja<T> x=datos; retornar 1;} Caja<T> y=datos;",
        &["E024"],
    );
    // Recovery preserves the preceding function, not a valid trailing declaration.
    assert!(matches!(
        recovered.as_slice(),
        [DeclOrStmt::Decl(Decl::Function { .. })]
    ));
    rows.push(row);
    rows.push(observe("estructura Caja<T>{campo:T} Caja<T> x=datos;", &["E024"]).1);
    save("contrato-genericos-ambito.json", rows);
}

#[test]
#[ignore = "deuda parser: sintaxis de genéricos/especialización diverge del spec"]
fn llamadas_inicializadores_comparaciones_y_especializacion_sin_llamada() {
    let mut rows = Vec::new();
    for (source, expected) in [
        ("sea x=fabrica<Punto>(dato);", named("Punto")),
        ("sea x=fabrica<entero>(dato);", Type::Entero),
        (
            "sea x=fabrica<lista<entero>>(dato);",
            Type::Lista(Box::new(Type::Entero)),
        ),
    ] {
        let (ast, row) = observe(source, &[]);
        assert!(
            matches!(initializer(&ast),Expr::Call {callee,type_args,args,..} if matches!(callee.as_ref(),Expr::Ident {name,..} if name=="fabrica") && type_args==&vec![expected] && args.len()==1)
        );
        rows.push(row);
    }
    let (ast, row) = observe("sea x=Caja<Punto>{campo:dato};", &[]);
    assert!(
        matches!(initializer(&ast),Expr::StructInit {struct_name,type_args,fields,..} if struct_name=="Caja" && type_args==&vec![named("Punto")] && fields.len()==1)
    );
    rows.push(row);
    let (ast, row) = observe("sea x=a<b>c;", &[]);
    assert!(
        matches!(initializer(&ast),Expr::Binary {left,op:BinOp::Greater,..} if matches!(left.as_ref(),Expr::Binary {op:BinOp::Less,..}))
    );
    rows.push(row);
    let (ast, row) = observe("sea x=a<b(c);", &[]);
    assert!(
        matches!(initializer(&ast),Expr::Binary {op:BinOp::Less,right,..} if matches!(right.as_ref(),Expr::Call{type_args,..} if type_args.is_empty()))
    );
    rows.push(row);
    // Approved rule: no first-class generic specialization; never erase type_args.
    let (_, row) = observe("sea x=fabrica<entero>;", &["E104"]);
    rows.push(row);
    let (_, row) = observe("sea x=fabrica<Punto>;", &["E020"]);
    assert_eq!(row["suppressed"], 1);
    rows.push(row);
    save("contrato-genericos-expresiones.json", rows);
}

#[test]
#[ignore = "deuda parser: sintaxis de genéricos/especialización diverge del spec"]
fn generico_builtin_cierra_sin_mutar_shift_ni_aceptar_cierres_invalidos() {
    let mut rows = Vec::new();
    for source in [
        "Caja<lista<entero>> x=datos;",
        "Caja<lista<entero> > x=datos;",
    ] {
        let (ast, row) = observe(source, &[]);
        assert_eq!(
            variable_type(&ast),
            &generic(Type::Lista(Box::new(Type::Entero)))
        );
        let (tokens, _) = Lexer::new(source).tokenize();
        assert_eq!(
            tokens
                .iter()
                .filter(|t| matches!(t.kind, TokenKind::ShiftRight))
                .count(),
            usize::from(source.contains(">>"))
        );
        rows.push(row);
    }
    for (source, code) in [
        ("Caja<entero,> x=datos;", "E021"),
        ("Caja<> x=datos;", "E020"),
        ("Caja<entero x=datos;", "E021"),
        ("Caja<lista<entero>>> x=datos;", "E104"),
        ("Caja<Punto> x=datos;", "E024"),
    ] {
        rows.push(observe(source, &[code]).1);
    }
    save("contrato-genericos-cierres.json", rows);
}

#[test]
#[ignore = "deuda parser: sintaxis de genéricos/especialización diverge del spec"]
fn especializacion_sin_consumidor_se_rechaza_sin_perder_type_args() {
    for source in [
        "sea x=fabrica<entero>;",
        "sea x=fabrica<lista<entero>>;",
        "sea x=(fabrica<texto>);",
        "sea x=fabrica<entero>.campo;",
        "sea x=fabrica<entero>[0];",
        "si fabrica<entero> {}",
    ] {
        let (ast, row) = observe(source, &["E104"]);
        assert!(!ast.iter().any(|node| matches!(node,
            DeclOrStmt::Decl(Decl::Variable {init:Some(expr),..})
            if matches!(expr.as_ref(),Expr::Ident{name,..} if name=="fabrica"))));
        assert!(row["errors"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e["code"] == "E104"));
    }
    let (ast, _) = observe("sea x=fabrica;", &[]);
    assert!(matches!(initializer(&ast), Expr::Ident {name,..} if name=="fabrica"));
}

#[test]
#[ignore = "deuda parser: sintaxis de genéricos/especialización diverge del spec"]
fn contextos_explicitos_conservan_ast_y_no_reclasifican_comparacion_directa() {
    let mut rows = Vec::new();
    for source in [
        "funcion Caja<Punto>? f(Caja<T> x){retornar x;}",
        "estructura C{campo:Caja<lista<Punto?>>?}",
        "rasgo R{funcion entero f(x:Caja<Punto>);}",
        "impl P{funcion entero f(Punto? x){retornar 1;}}",
    ] {
        let (ast, row) = observe(source, &[]);
        match &ast[0] {
            DeclOrStmt::Decl(Decl::Function {
                return_type,
                params,
                ..
            }) => {
                assert_eq!(return_type, &optional(generic(named("Punto"))));
                assert_eq!(params[0].param_type, generic(named("T")));
            }
            DeclOrStmt::Decl(Decl::Struct { fields, .. }) => {
                assert_eq!(
                    fields[0].field_type,
                    optional(generic(Type::Lista(Box::new(optional(named("Punto"))))))
                );
            }
            DeclOrStmt::Decl(Decl::Rasgo { methods, .. }) => {
                assert_eq!(methods[0].params[0].name, "x");
                assert_eq!(methods[0].params[0].param_type, generic(named("Punto")));
            }
            DeclOrStmt::Decl(Decl::ImplRasgo { methods, .. }) => {
                assert!(
                    matches!(&methods[0], Decl::Function{params,..} if params[0].param_type==optional(named("Punto")))
                );
            }
            _ => panic!("{ast:?}"),
        }
        rows.push(row);
    }
    let (ast, row) = observe("a<b>c;", &[]);
    assert!(
        matches!(ast.as_slice(), [DeclOrStmt::Stmt(lumen_parser::Stmt::Expr{expr,..})]
        if matches!(expr.as_ref(),Expr::Binary{op:BinOp::Greater,..}))
    );
    rows.push(row);
    save("contrato-fase1b-tipos.json", rows);
}
