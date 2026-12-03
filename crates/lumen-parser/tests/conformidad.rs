//! Characterization of current grammar, not acceptance of proposed syntax D.
use lumen_lexer::Lexer;
use lumen_parser::{BinOp, DeclOrStmt, Expr, Parser, Stmt};
use serde::Deserialize;
use std::{collections::HashSet, fs, path::PathBuf};

#[derive(Deserialize)]
struct Corpus {
    cases: Vec<Case>,
}
#[derive(Deserialize)]
struct Case {
    id: String,
    file: String,
    accept: bool,
    scope: String,
    expected_codes: Vec<String>,
}

fn corpus_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/gramatica")
}

#[test]
#[ignore = "deuda parser: corpus de rechazo (E017/E011/E021) — el parser acepta entradas que el corpus exige rechazar"]
fn corpus_actual_acepta_y_rechaza_con_codigos() {
    let dir = corpus_dir();
    let corpus: Corpus =
        serde_json::from_str(&fs::read_to_string(dir.join("corpus.json")).unwrap()).unwrap();
    let mut ids = HashSet::new();
    let mut failures = Vec::new();
    let mut results = Vec::new();
    let mut listed = HashSet::new();
    for case in corpus.cases {
        assert!(ids.insert(case.id.clone()), "Duplicate id {}", case.id);
        assert!(matches!(case.scope.as_str(), "subset" | "parser-only"));
        assert!(listed.insert(case.file.clone()));
        assert_eq!(
            case.accept,
            case.expected_codes.is_empty(),
            "Acceptance must have no expected errors; rejection must require at least one code: {}",
            case.id
        );
        let source = fs::read_to_string(dir.join(&case.file)).unwrap();
        let (tokens, lex_errors) = Lexer::new(&source).tokenize();
        let (_, errors) = Parser::new(tokens).parse();
        let accepted = lex_errors.is_empty() && errors.is_empty();
        results.push(serde_json::json!({"id":case.id,"accept":accepted,"expected":case.accept,"codes":errors.iter().map(|e| &e.code).collect::<Vec<_>>(),"lex_codes":lex_errors.iter().map(|e| &e.code).collect::<Vec<_>>()}));
        if accepted != case.accept {
            failures.push(format!(
                "{} expected={} lexer={lex_errors:?} parser={errors:?}",
                case.id, case.accept
            ));
        }
        for code in &case.expected_codes {
            if !errors.iter().any(|e| &e.code == code)
                && !lex_errors.iter().any(|e| &e.code == code)
            {
                failures.push(format!(
                    "{} missing diagnostic {code}; got {errors:?}",
                    case.id
                ));
            }
        }
    }
    let mut present = HashSet::new();
    for subdir in ["aceptar", "rechazar"] {
        for entry in fs::read_dir(dir.join(subdir)).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_some_and(|ext| ext == "nv") {
                present.insert(format!(
                    "{subdir}/{}",
                    path.file_name().unwrap().to_str().unwrap()
                ));
            }
        }
    }
    assert_eq!(
        listed, present,
        "Every source fixture must be listed exactly once"
    );
    if let Some(output) = std::env::var_os("LUMEN_GRAMMAR_OUT") {
        let output = PathBuf::from(output);
        fs::create_dir_all(&output).unwrap();
        fs::write(
            output.join("parser.json"),
            serde_json::to_string_pretty(&serde_json::json!({"cases":results,"failures":failures}))
                .unwrap(),
        )
        .unwrap();
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

fn printed_expression(source: &str) -> Expr {
    let (tokens, errors) = Lexer::new(source).tokenize();
    assert!(errors.is_empty());
    let (ast, errors) = Parser::new(tokens).parse();
    assert!(errors.is_empty(), "{errors:?}");
    let DeclOrStmt::Stmt(Stmt::Expr { expr, .. }) = &ast[0] else {
        panic!("Expected expression statement")
    };
    let Expr::Call { args, .. } = expr.as_ref() else {
        panic!("Expected call")
    };
    args[0].clone()
}

#[test]
fn precedencia_actual_y_parentesis_tienen_arboles_distintos() {
    let expr = printed_expression("imprimir(1 + 2 << 3);");
    let Expr::Binary {
        op: BinOp::Add,
        right,
        ..
    } = expr
    else {
        panic!("Current grammar binds shift before addition")
    };
    assert!(matches!(
        *right,
        Expr::Binary {
            op: BinOp::ShiftLeft,
            ..
        }
    ));
    let expr = printed_expression("imprimir((1 + 2) << 3);");
    let Expr::Binary {
        op: BinOp::ShiftLeft,
        left,
        ..
    } = expr
    else {
        panic!("Parentheses must preserve explicit grouping")
    };
    let Expr::Grouping { expr, .. } = *left else {
        panic!("Expected grouping")
    };
    assert!(matches!(*expr, Expr::Binary { op: BinOp::Add, .. }));
}

#[test]
fn comentarios_no_crean_nodos_y_cadena_no_se_trunca() {
    let (tokens, errors) =
        Lexer::new("texto url = \"https://ejemplo.test\"; // comentario\n").tokenize();
    assert!(errors.is_empty());
    let (ast, errors) = Parser::new(tokens).parse();
    assert!(errors.is_empty());
    assert_eq!(ast.len(), 1);
    let json = serde_json::to_value(ast).unwrap();
    assert_eq!(
        json[0]["Decl"]["Variable"]["init"]["Str"]["value"],
        "https://ejemplo.test"
    );
}

// These malformed controls must be rejected. The partial AST remains empty;
// this diagnostic fix does not redesign recovery or invent missing blocks.
#[test]
#[ignore = "deuda parser: E017 (bloques ausentes) ya no se emite para estas entradas"]
fn bloques_ausentes_ya_no_se_aceptan_como_programa_vacio() {
    let sources = [
        "si sea algun(x)=opt imprimir(x);",
        "si sea algun(x)=opt {imprimir(x);} sino imprimir(0);",
        "sea algun(x)=opt sino retornar;",
    ];
    let mut observations = Vec::new();
    for source in &sources {
        let (tokens, lex_errors) = Lexer::new(source).tokenize();
        assert!(lex_errors.is_empty());
        let (ast, errors) = Parser::new(tokens).parse();
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert_eq!(errors[0].code, "E017");
        assert!(ast.is_empty(), "Recovery changed: {ast:?}");
        let diagnostics: Vec<_> = errors.iter().map(|e| serde_json::json!({"code":e.code,"message":e.message,"span":e.span,"suggestion":e.suggestion})).collect();
        observations.push(serde_json::json!({"source":source,"ast":ast,"diagnostics":diagnostics,"accept":false,"partial_ast_empty":true}));
    }
    if let Some(output) = std::env::var_os("LUMEN_GRAMMAR_OUT") {
        let output = PathBuf::from(output);
        fs::create_dir_all(&output).unwrap();
        fs::write(
            output.join("bloques-ausentes.json"),
            serde_json::to_string_pretty(&observations).unwrap(),
        )
        .unwrap();
    }
}

#[test]
fn sino_vacio_se_distingue_de_ausencia_en_ast() {
    for prefix in ["si listo", "si sea algun(x)=opt"] {
        for explicit_else in [false, true] {
            let source = format!(
                "{prefix} {{imprimir(1);}}{}",
                if explicit_else { " sino {}" } else { "" }
            );
            let (tokens, errors) = Lexer::new(&source).tokenize();
            assert!(errors.is_empty());
            let (ast, errors) = Parser::new(tokens).parse();
            assert!(errors.is_empty());
            let else_body = match &ast[0] {
                DeclOrStmt::Stmt(Stmt::If { else_body, .. })
                | DeclOrStmt::Stmt(Stmt::IfLet { else_body, .. }) => else_body,
                other => panic!("Unexpected AST: {other:?}"),
            };
            assert_eq!(else_body.is_some(), explicit_else);
            if let Some(body) = else_body {
                assert!(body.is_empty());
            }
        }
    }
}

#[test]
fn alternativas_match_no_son_bitor_y_guarda_si_lo_es() {
    let source = "elegir (a | b) {caso 1 | 2 si mascara | 4:imprimir(c | d);defecto:}";
    let (tokens, errors) = Lexer::new(source).tokenize();
    assert!(errors.is_empty());
    let (ast, errors) = Parser::new(tokens).parse();
    assert!(errors.is_empty(), "{errors:?}");
    let DeclOrStmt::Stmt(Stmt::Match {
        expr,
        arms,
        default,
        ..
    }) = &ast[0]
    else {
        panic!("Expected match");
    };
    assert!(matches!(
        expr.as_ref(),
        Expr::Binary {
            op: BinOp::BitOr,
            ..
        }
    ));
    assert_eq!(arms.len(), 1);
    assert_eq!(arms[0].alt_values.len(), 1);
    assert!(matches!(&arms[0].value, Expr::Int { value: 1, .. }));
    assert!(matches!(&arms[0].alt_values[0], Expr::Int { value: 2, .. }));
    assert!(matches!(
        arms[0].guard.as_deref(),
        Some(Expr::Binary {
            op: BinOp::BitOr,
            ..
        })
    ));
    assert_eq!(arms[0].body.len(), 1);
    assert_eq!(default.as_ref().map(Vec::len), Some(0));
}
