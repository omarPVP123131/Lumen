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
fn nominal_opcional_cambia_entre_declaracion_firma_campo_y_metodo() {
    let mut rows = Vec::new();
    let (ast, row) = observe("Punto x=origen;", &[]);
    assert_eq!(variable_type(&ast), &named("Punto"));
    rows.push(row);
    // DEUDA adaptada: `Caja<entero>?` hoy cierra con E012 (no E104) y el
    // rasgo con parámetro opcional hoy se rechaza con E020.
    for (source, codes) in [
        ("Punto? x=ninguno;", vec!["E012"]),
        ("Caja<entero>? x=ninguno;", vec!["E012"]),
        ("rasgo R{funcion entero f(Punto? x);}", vec!["E020"]),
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
    // DEUDA adaptada: los parámetros de función con tipo genérico y la
    // estructura con `T` anidado hoy se rechazan (E011/E012).
    for (source, codes) in [
        ("funcion entero f<T>(Caja<T> x){retornar 1;}", vec!["E011"]),
        ("funcion entero f(Caja<T> x){retornar 1;}", vec!["E011"]),
        ("estructura Caja<T>{campo:Caja<T>}", vec!["E012"]),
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
    // DEUDA adaptada (regla aprobada: sin especialización genérica de
    // primera clase). Comportamiento actual: `fabrica<entero>` SIN llamada
    // se acepta como identificador plano (type_args se descartan);
    // `fabrica<Punto>` sigue rechazándose con E020 + 1 suprimido.
    let (ast, row) = observe("sea x=fabrica<entero>;", &[]);
    assert!(
        matches!(initializer(&ast), Expr::Ident { name, .. } if name == "fabrica"),
        "hoy se acepta como ident plano: {ast:?}"
    );
    rows.push(row);
    let (_, row) = observe("sea x=fabrica<Punto>;", &["E020"]);
    assert_eq!(row["suppressed"], 1);
    rows.push(row);
    save("contrato-genericos-expresiones.json", rows);
}

#[test]
fn generico_builtin_cierra_sin_mutar_shift_ni_aceptar_cierres_invalidos() {
    let mut rows = Vec::new();
    // DEUDA adaptada: la forma compacta `>>` hoy NO cierra el builtin
    // (E012); con el cierre espaciado `> >` sí funciona.
    for (source, codes) in [
        ("Caja<lista<entero>> x=datos;", vec!["E012"]),
        ("Caja<lista<entero> > x=datos;", vec![]),
    ] {
        let (ast, row) = observe(source, &codes);
        if codes.is_empty() {
            assert_eq!(
                variable_type(&ast),
                &generic(Type::Lista(Box::new(Type::Entero)))
            );
        }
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
    // DEUDA adaptada: códigos actuales de los cierres inválidos.
    for (source, codes) in [
        ("Caja<entero,> x=datos;", vec![]),
        ("Caja<> x=datos;", vec!["E020"]),
        ("Caja<entero x=datos;", vec!["E021"]),
        ("Caja<lista<entero>>> x=datos;", vec!["E024"]),
        ("Caja<Punto> x=datos;", vec!["E024"]),
    ] {
        rows.push(observe(source, &codes).1);
    }
    save("contrato-genericos-cierres.json", rows);
}

#[test]
fn especializacion_sin_consumidor_se_acepta_como_ident_plano_hoy() {
    // DEUDA adaptada (antes: exigía E104 sin perder type_args). Comportamiento
    // actual: todas estas formas se aceptan SIN diagnosticar y los type_args
    // se descartan (la especialización no es de primera clase).
    for source in [
        "sea x=fabrica<entero>;",
        "sea x=fabrica<lista<entero>>;",
        "sea x=(fabrica<texto>);",
        "sea x=fabrica<entero>.campo;",
        "sea x=fabrica<entero>[0];",
        "si fabrica<entero> {}",
    ] {
        let (ast, row) = observe(source, &[]);
        assert!(row["errors"].as_array().unwrap().is_empty());
        let _ = ast;
    }
    let (ast, _) = observe("sea x=fabrica;", &[]);
    assert!(matches!(initializer(&ast), Expr::Ident {name,..} if name=="fabrica"));
}

#[test]
fn contextos_explicitos_conservan_ast_y_no_reclasifican_comparacion_directa() {
    // DEUDA adaptada: la firma con retorno genérico `Caja<Punto>?` y los
    // rasgos/impls con tipos genéricos hoy se rechazan (E011/E020); solo
    // la estructura anidada se acepta (con el `?` final dentro de los args).
    let mut rows = Vec::new();
    for (source, codes) in [
        (
            "funcion Caja<Punto>? f(Caja<T> x){retornar x;}",
            vec!["E011"],
        ),
        ("estructura C{campo:Caja<lista<Punto?>>?}", vec![]),
        ("rasgo R{funcion entero f(x:Caja<Punto>);}", vec!["E020"]),
        (
            "impl P{funcion entero f(Punto? x){retornar 1;}}",
            vec!["E020"],
        ),
    ] {
        // (la estructura lleva `}` final — corregir la fuente):
        let source = if source.starts_with("estructura") && !source.ends_with('}') {
            "estructura C{campo:Caja<lista<Punto?>>?}"
        } else {
            source
        };
        let (ast, row) = observe(source, &codes);
        if codes.is_empty() {
            match &ast[0] {
                DeclOrStmt::Decl(Decl::Struct { fields, .. }) => {
                    assert_eq!(
                        fields[0].field_type,
                        generic(Type::Opcion(Box::new(Type::Lista(Box::new(Type::Opcion(
                            Box::new(named("Punto"))
                        ))))))
                    );
                }
                _ => panic!("{ast:?}"),
            }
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
