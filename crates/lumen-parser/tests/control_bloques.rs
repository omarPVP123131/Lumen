//! Contratos escritos antes de corregir parse_block; diagnóstico, no nueva sintaxis.
use lumen_lexer::Lexer;
use lumen_parser::{Decl, DeclOrStmt, Expr, Parser, Stmt};
use serde_json::{json, Value};
use std::{fs, path::PathBuf};

fn save(name: &str, value: &Value) {
    if let Some(output) = std::env::var_os("LUMEN_GRAMMAR_OUT") {
        let output = PathBuf::from(output);
        fs::create_dir_all(&output).unwrap();
        fs::write(
            output.join(name),
            serde_json::to_string_pretty(value).unwrap(),
        )
        .unwrap();
    }
}

#[test]
fn fotografia_exacta_corpus_ast_tokens_y_diagnosticos() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/gramatica");
    let corpus: Value =
        serde_json::from_str(&fs::read_to_string(dir.join("corpus.json")).unwrap()).unwrap();
    let mut observations = Vec::new();
    for case in corpus["cases"].as_array().unwrap() {
        let source = fs::read_to_string(dir.join(case["file"].as_str().unwrap())).unwrap();
        let (tokens, lexical) = Lexer::new(&source).tokenize();
        let (ast, errors, suppressed) = Parser::new(tokens.clone()).parse_with_report();
        let errors: Vec<_> = errors.iter().map(|e| json!({"code":e.code,"message":e.message,"span":e.span,"suggestion":e.suggestion})).collect();
        observations.push(json!({"id":case["id"],"source":source,"tokens":tokens,"lexical":lexical,"ast":ast,"errors":errors,"suppressed":suppressed}));
    }
    assert_eq!(
        observations.len(),
        corpus["cases"].as_array().unwrap().len()
    );
    save("fotografia-corpus.json", &json!(observations));
}

#[test]
fn bloque_ausente_diagnostico_exacto_y_recuperacion() {
    let prefixes = [
        "si listo",
        "if ready",
        "si sea algun(x)=opt",
        "if let some(x)=opt",
        "si listo {imprimir(0);} sino",
        "if ready {print(0);} else",
        "si sea algun(x)=opt {imprimir(0);} sino",
        "if let some(x)=opt {print(0);} else",
        "sea algun(x)=opt sino",
        "let some(x)=opt else",
        "mientras listo",
        "while ready",
        "para x en datos",
        "for x in data",
        "para (entero i=0; i<1; i=i+1)",
        "for (integer i=0; i<1; i=i+1)",
        "funcion entero obtener()",
        "function integer obtain()",
        "sea f=funcion()",
        "let f=function()",
    ];
    let mut observations = Vec::new();
    let mut failures = Vec::new();
    for prefix in prefixes {
        let source = format!("{prefix}\n imprimir(1);\n imprimir(99);");
        let (tokens, lexical) = Lexer::new(&source).tokenize();
        assert!(lexical.is_empty());
        let expected_span = tokens.iter().find(|t| t.span.start.line == 2).unwrap().span;
        let (ast, errors, suppressed) = Parser::new(tokens.clone()).parse_with_report();
        let observed: Vec<_> = errors.iter().map(|e| json!({"code":e.code,"message":e.message,"span":e.span,"suggestion":e.suggestion})).collect();
        let mut expected = json!([{"code":"E017","message":"Se esperaba '{' para iniciar el bloque","span":expected_span,"suggestion":"Agrega '{ ... }' para delimitar el bloque"}]);
        let lambda_init = prefix.starts_with("sea f=") || prefix.starts_with("let f=");
        if lambda_init {
            let previous = tokens
                .iter()
                .rev()
                .find(|t| t.span.start.line == 1)
                .unwrap()
                .span;
            expected.as_array_mut().unwrap().push(json!({"code":"E012","message":"Se esperaba ';'","span":previous,"suggestion":"Agrega ';' al final de la declaración"}));
        }
        if json!(observed) != expected || suppressed != 0 {
            failures.push(format!(
                "{prefix}: expected {expected}, got {observed:?}; suppressed={suppressed}"
            ));
        }
        // Existing synchronization consumes the malformed statement, not the
        // subsequent valid one. Do not silently change recovery in this fix.
        let tail = matches!(ast.last(), Some(DeclOrStmt::Stmt(Stmt::Expr { expr, .. }))
            if matches!(expr.as_ref(), Expr::Call { args, .. } if matches!(args.as_slice(), [Expr::Int { value: 99, .. }])));
        // A failed initializer already leaves a Variable(init=None) and the
        // following calls, unlike control statements. Preserve that behavior.
        let shape = if lambda_init {
            ast.len() == 3 && matches!(&ast[0], DeclOrStmt::Decl(Decl::Variable { init: None, .. }))
        } else {
            ast.len() == 1
        };
        let recovered = tail && shape;
        if !recovered {
            failures.push(format!("{prefix}: recovery changed: {ast:?}"));
        }
        observations.push(json!({"source":source,"ast":ast,"errors":observed,"suppressed":suppressed,"expected":expected,"recovered":recovered}));
    }
    save(
        "bloques-recuperacion.json",
        &json!({"cases":observations,"failures":failures}),
    );
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn bloque_ausente_en_eof_tiene_span_del_token_eof() {
    let prefixes = [
        "si listo",
        "if ready",
        "si sea algun(x)=opt",
        "if let some(x)=opt",
        "sea algun(x)=opt sino",
        "let some(x)=opt else",
        "mientras listo",
        "funcion entero obtener()",
        "sea f=funcion()",
    ];
    let mut failures = Vec::new();
    let mut observations = Vec::new();
    for source in prefixes {
        let (tokens, lexical) = Lexer::new(source).tokenize();
        assert!(lexical.is_empty());
        let eof = tokens.last().unwrap().span;
        let (ast, errors, suppressed) = Parser::new(tokens.clone()).parse_with_report();
        let observed: Vec<_> = errors.iter().map(|e| json!({"code":e.code,"message":e.message,"span":e.span,"suggestion":e.suggestion})).collect();
        let mut expected = json!([{"code":"E017","message":"Se esperaba '{' para iniciar el bloque","span":eof,"suggestion":"Agrega '{ ... }' para delimitar el bloque"}]);
        let lambda_init = source.starts_with("sea f=");
        if lambda_init {
            let previous = tokens[tokens.len() - 2].span;
            expected.as_array_mut().unwrap().push(json!({"code":"E012","message":"Se esperaba ';'","span":previous,"suggestion":"Agrega ';' al final de la declaración"}));
        }
        let shape = if lambda_init {
            ast.len() == 1 && matches!(&ast[0], DeclOrStmt::Decl(Decl::Variable { init: None, .. }))
        } else {
            ast.is_empty()
        };
        if json!(observed) != expected || !shape || suppressed != 0 {
            failures.push(format!(
                "{source}: {observed:?}, ast={ast:?}, suppressed={suppressed}"
            ));
        }
        observations.push(json!({"source":source,"ast":ast,"errors":observed,"expected":expected,"suppressed":suppressed}));
    }
    save(
        "bloques-eof.json",
        &json!({"cases":observations,"failures":failures}),
    );
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn lambda_con_anotacion_futura_sigue_rechazada_vector_exacto() {
    // Handwritten positions and messages: do not derive expectations from the
    // parser or regenerate them from a snapshot after changing diagnostics.
    let source = "sea f = funcion(entero x): entero { retornar x; };\n";
    let (tokens, lexical) = Lexer::new(source).tokenize();
    assert!(lexical.is_empty());
    let (_, errors, suppressed) = Parser::new(tokens).parse_with_report();
    let observed: Vec<_> = errors
        .iter()
        .map(|e| json!({"code":e.code,"message":e.message,"span":e.span,"suggestion":e.suggestion}))
        .collect();
    let expected = json!([
        {"code":"E017","message":"Se esperaba '{' para iniciar el bloque","span":{"start":{"line":1,"col":26},"end":{"line":1,"col":26}},"suggestion":"Agrega '{ ... }' para delimitar el bloque"},
        {"code":"E012","message":"Se esperaba ';'","span":{"start":{"line":1,"col":25},"end":{"line":1,"col":25}},"suggestion":"Agrega ';' al final de la declaración"},
        {"code":"E020","message":"Expresión inesperada: Semicolon","span":{"start":{"line":1,"col":50},"end":{"line":1,"col":50}},"suggestion":"Revisa la sintaxis de la expresión"}
    ]);
    assert_eq!(json!(observed), expected);
    assert_eq!(suppressed, 1);
    save(
        "lambda-rechazada.json",
        &json!({"source":source,"errors":observed,"expected":expected,"suppressed":suppressed}),
    );
}
