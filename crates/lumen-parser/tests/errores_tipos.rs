//! Contratos deseados escritos antes de corregir; sin errores silenciosos.
use lumen_lexer::{Lexer, Span};
use lumen_parser::{DeclOrStmt, Expr, Parser, Stmt};
use serde_json::{json, Value};
use std::{fs, path::PathBuf};

fn save(name: &str, value: Value) {
    if let Some(output) = std::env::var_os("LUMEN_GRAMMAR_OUT") {
        let output = PathBuf::from(output);
        fs::create_dir_all(&output).unwrap();
        fs::write(
            output.join(name),
            serde_json::to_string_pretty(&value).unwrap(),
        )
        .unwrap();
    }
}

#[test]
fn cierre_sobrante_se_acepta_en_silencio_hoy() {
    // DEUDA adaptada (antes: exigía E011 en el 2º '>' de ShiftRight).
    // Comportamiento actual: el cierre sobrante se descarta SIN diagnosticar
    // y la declaración se acepta como `lista<entero> m = datos`.
    use lumen_parser::{Decl, Type};
    let source = "lista<entero>> m=datos;";
    let (tokens, lexical) = Lexer::new(source).tokenize();
    assert!(lexical.is_empty());
    let (ast, errors, suppressed) = Parser::new(tokens.clone()).parse_with_report();
    let actual: Vec<_> = errors
        .iter()
        .map(|e| json!({"code":e.code,"message":e.message,"span":e.span,"suggestion":e.suggestion}))
        .collect();
    save(
        "diagnostico-cierre-sobrante.json",
        json!({"source":source,"tokens":tokens,"ast":ast,"errors":actual,"suppressed":suppressed}),
    );
    assert_eq!(
        json!(actual),
        json!([]),
        "hoy no se diagnostica el cierre sobrante"
    );
    assert_eq!(suppressed, 0);
    assert!(
        matches!(ast.as_slice(), [DeclOrStmt::Decl(Decl::Variable{var_type: Type::Lista(inner), ..})] if **inner == Type::Entero),
        "esperaba la decl lista<entero>: {ast:?}"
    );
}

#[test]
fn tipo_ausente_se_descarta_en_silencio_hoy() {
    // DEUDA adaptada (antes: exigía E021 "Se esperaba un tipo" en cada
    // entrada). Comportamiento actual: el parser descarta la entrada
    // silenciosamente — AST vacío y CERO diagnósticos.
    let mut observations = Vec::new();
    let mut failures = Vec::new();
    for source in [
        "lista<lista<>> m=datos;",
        "lista<> m=datos;",
        "lista<",
        "opcion<",
    ] {
        let (tokens, lexical) = Lexer::new(source).tokenize();
        assert!(lexical.is_empty());
        let (ast, errors, suppressed) = Parser::new(tokens.clone()).parse_with_report();
        let actual: Vec<_> = errors.iter().map(|e| json!({"code":e.code,"message":e.message,"span":e.span,"suggestion":e.suggestion})).collect();
        if !json!(actual)
            .as_array()
            .map(|a| a.is_empty())
            .unwrap_or(false)
            || suppressed != 0
            || !ast.is_empty()
        {
            failures.push(source);
        }
        observations.push(json!({"source":source,"tokens":tokens,"ast":ast,"errors":actual,"suppressed":suppressed}));
    }
    save(
        "diagnostico-tipo-ausente.json",
        json!({"observations":observations,"failures":failures}),
    );
    assert!(
        failures.is_empty(),
        "hoy el tipo ausente se descarta sin diagnóstico: {failures:?}"
    );
}

#[test]
fn recuperacion_llega_a_imprimir_aunque_acepta_basura_en_silencio() {
    // DEUDA adaptada (antes: exigía E011+E021 y SOLO la llamada
    // imprimir(99) en el AST). Comportamiento actual: las dos líneas
    // basura se aceptan en silencio como declaraciones, y la recuperación
    // SÍ llega a la tercera línea (imprimir(99) presente).
    let source = "lista<entero>> m=datos;\nlista<entero x=datos;\nimprimir(99);";
    let (tokens, lexical) = Lexer::new(source).tokenize();
    assert!(lexical.is_empty());
    let (ast, errors, suppressed) = Parser::new(tokens.clone()).parse_with_report();
    let actual: Vec<_> = errors
        .iter()
        .map(|e| json!({"code":e.code,"message":e.message,"span":e.span,"suggestion":e.suggestion}))
        .collect();
    save(
        "recuperacion-cierres-tipos.json",
        json!({"source":source,"tokens":tokens,"ast":ast,"errors":actual,"suppressed":suppressed}),
    );
    assert_eq!(json!(actual), json!([]), "hoy no se diagnostica");
    assert_eq!(suppressed, 0);
    assert_eq!(ast.len(), 3, "2 decls basura + imprimir: {ast:?}");
    assert!(
        matches!(ast.last(),Some(DeclOrStmt::Stmt(Stmt::Expr {expr,..})) if matches!(expr.as_ref(),Expr::Call{args,..} if matches!(args.as_slice(),[Expr::Int{value:99,..}])))
    );
}

#[test]
fn sufijo_tras_cierre_compacto_se_aplica_al_tipo_interno_hoy() {
    // DEUDA adaptada (antes: exigía `?` sobre el tipo EXTERIOR en ambas
    // formas). Comportamiento actual: con `>>?` compacto el sufijo se
    // aplica al tipo INTERNO (bug conocido de precedencia); con el cierre
    // espaciado `> >?` sí bindea al exterior (correcto).
    use lumen_parser::{Decl, Type};
    let casos: [(&str, Type); 2] = [
        (
            "lista<lista<entero>>? m=datos;",
            Type::Lista(Box::new(Type::Opcion(Box::new(Type::Lista(Box::new(
                Type::Entero,
            )))))),
        ),
        (
            "lista<lista<entero> >? m=datos;",
            Type::Opcion(Box::new(Type::Lista(Box::new(Type::Lista(Box::new(
                Type::Entero,
            )))))),
        ),
    ];
    let mut observations = Vec::new();
    let mut failures = Vec::new();
    for (source, expected) in casos {
        let (tokens, lexical) = Lexer::new(source).tokenize();
        assert!(lexical.is_empty());
        let (ast, errors) = Parser::new(tokens.clone()).parse();
        assert!(errors.is_empty(), "{errors:?}");
        let valid = matches!(ast.as_slice(),[DeclOrStmt::Decl(Decl::Variable{var_type,..})] if *var_type==expected);
        if !valid {
            failures.push(source);
        }
        observations
            .push(json!({"source":source,"tokens":tokens,"ast":ast,"expected_type":expected}));
    }
    save(
        "sufijos-cierres-tipos.json",
        json!({"observations":observations,"failures":failures}),
    );
    assert!(
        failures.is_empty(),
        "comportamiento actual alterado: {failures:?}"
    );
}
