//! Contratos deseados escritos antes de corregir; sin errores silenciosos.
use lumen_lexer::{Lexer, Span, TokenKind};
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
#[ignore = "deuda parser: diagnósticos E011/E021 de tipos (silenciosos hoy)"]
fn cierre_sobrante_se_diagnostica_en_su_segundo_caracter() {
    let source = "lista<entero>> m=datos;";
    let (tokens, lexical) = Lexer::new(source).tokenize();
    assert!(lexical.is_empty());
    let shift = tokens
        .iter()
        .find(|t| matches!(t.kind, TokenKind::ShiftRight))
        .unwrap();
    let mut second = shift.span.start;
    second.col += 1;
    let expected = json!([{"code":"E011","message":"Se esperaba un nombre de variable","span":Span::new(second,second),"suggestion":"Escribe un identificador"}]);
    let (ast, errors, suppressed) = Parser::new(tokens.clone()).parse_with_report();
    let actual: Vec<_> = errors
        .iter()
        .map(|e| json!({"code":e.code,"message":e.message,"span":e.span,"suggestion":e.suggestion}))
        .collect();
    save(
        "diagnostico-cierre-sobrante.json",
        json!({"source":source,"tokens":tokens,"ast":ast,"errors":actual,"suppressed":suppressed,"expected":expected}),
    );
    assert_eq!(
        json!(actual),
        expected,
        "Surplus second closure must remain visible"
    );
    assert!(ast.is_empty());
    assert_eq!(suppressed, 0);
}

#[test]
#[ignore = "deuda parser: diagnósticos E011/E021 de tipos (silenciosos hoy)"]
fn tipo_ausente_no_retorna_silenciosamente_incluso_en_eof() {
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
        let bad = tokens
            .iter()
            .find(|t| {
                matches!(
                    t.kind,
                    TokenKind::ShiftRight | TokenKind::Greater | TokenKind::Eof
                )
            })
            .unwrap()
            .span;
        let expected = json!([{"code":"E021","message":"Se esperaba un tipo","span":bad,"suggestion":"Escribe un tipo válido"}]);
        let (ast, errors, suppressed) = Parser::new(tokens.clone()).parse_with_report();
        let actual: Vec<_> = errors.iter().map(|e| json!({"code":e.code,"message":e.message,"span":e.span,"suggestion":e.suggestion})).collect();
        if json!(actual) != expected || suppressed != 0 || !ast.is_empty() {
            failures.push(source);
        }
        observations.push(json!({"source":source,"tokens":tokens,"ast":ast,"errors":actual,"suppressed":suppressed,"expected":expected}));
    }
    save(
        "diagnostico-tipo-ausente.json",
        json!({"observations":observations,"failures":failures}),
    );
    assert!(
        failures.is_empty(),
        "Missing type must be diagnosed: {failures:?}"
    );
}

#[test]
#[ignore = "deuda parser: diagnósticos E011/E021 de tipos (silenciosos hoy)"]
fn cierre_no_escapa_a_declaracion_posterior_y_recupera_print() {
    let source = "lista<entero>> m=datos;\nlista<entero x=datos;\nimprimir(99);";
    let (tokens, lexical) = Lexer::new(source).tokenize();
    assert!(lexical.is_empty());
    let shift = tokens
        .iter()
        .find(|t| matches!(t.kind, TokenKind::ShiftRight))
        .unwrap()
        .span;
    let mut second = shift.start;
    second.col += 1;
    let next_list = tokens.iter().find(|t| t.span.start.line == 2).unwrap().span;
    let expected = json!([
        {"code":"E011","message":"Se esperaba un nombre de variable","span":Span::new(second,second),"suggestion":"Escribe un identificador"},
        {"code":"E021","message":"Se esperaba '>' para cerrar el tipo lista","span":next_list,"suggestion":"Agrega '>' después del tipo interno"}
    ]);
    let (ast, errors, suppressed) = Parser::new(tokens.clone()).parse_with_report();
    let actual: Vec<_> = errors
        .iter()
        .map(|e| json!({"code":e.code,"message":e.message,"span":e.span,"suggestion":e.suggestion}))
        .collect();
    save(
        "recuperacion-cierres-tipos.json",
        json!({"source":source,"tokens":tokens,"ast":ast,"errors":actual,"suppressed":suppressed,"expected":expected}),
    );
    assert_eq!(
        json!(actual),
        expected,
        "Closure must not escape to the next declaration"
    );
    assert_eq!(suppressed, 0);
    assert!(
        matches!(ast.as_slice(),[DeclOrStmt::Stmt(Stmt::Expr {expr,..})] if matches!(expr.as_ref(),Expr::Call{args,..} if matches!(args.as_slice(),[Expr::Int{value:99,..}])))
    );
}

#[test]
#[ignore = "deuda parser: diagnósticos E011/E021 de tipos (silenciosos hoy)"]
fn sufijo_tras_cierre_compacto_pertenece_al_tipo_exterior() {
    use lumen_parser::{Decl, Type};
    let mut observations = Vec::new();
    let mut failures = Vec::new();
    for source in [
        "lista<lista<entero>>? m=datos;",
        "lista<lista<entero> >? m=datos;",
    ] {
        let (tokens, lexical) = Lexer::new(source).tokenize();
        assert!(lexical.is_empty());
        let (ast, errors) = Parser::new(tokens.clone()).parse();
        assert!(errors.is_empty(), "{errors:?}");
        let expected = Type::Opcion(Box::new(Type::Lista(Box::new(Type::Lista(Box::new(
            Type::Entero,
        ))))));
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
        "Suffix must bind outside both closings: {failures:?}"
    );
}
