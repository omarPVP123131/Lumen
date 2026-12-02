//! Contratos manuales de AST; no se deduce la forma del parser ni de la EBNF.
use lumen_lexer::Lexer;
use lumen_parser::{BinOp, DeclOrStmt, Expr, Parser, Stmt};
use serde_json::json;
use std::{fs, path::PathBuf};

fn observe(name: &str, source: &str, ast: &[DeclOrStmt]) {
    if let Some(output) = std::env::var_os("LUMEN_GRAMMAR_OUT") {
        let output = PathBuf::from(output);
        fs::create_dir_all(&output).unwrap();
        fs::write(
            output.join(name),
            serde_json::to_string_pretty(&json!({"source":source,"ast":ast,"assertions":"PASS"}))
                .unwrap(),
        )
        .unwrap();
    }
}

#[test]
fn match_alternativas_rangos_guarda_y_scope_explicito() {
    let source = "match (selector | mascara) {case 1..3 | 5..=7 if cond | mascara: {print(1);} print(2); case State::Value(some(x)): print(x); default:}";
    let (tokens, errors) = Lexer::new(source).tokenize();
    assert!(errors.is_empty());
    let (ast, errors) = Parser::new(tokens).parse();
    assert!(errors.is_empty(), "{errors:?}");
    let [DeclOrStmt::Stmt(Stmt::Match {
        expr,
        arms,
        default,
        ..
    })] = ast.as_slice()
    else {
        panic!("Expected a single match");
    };
    assert!(matches!(
        expr.as_ref(),
        Expr::Binary {
            op: BinOp::BitOr,
            ..
        }
    ));
    assert_eq!(arms.len(), 2);
    assert!(matches!(
        &arms[0].value,
        Expr::Range {
            inclusive: false,
            ..
        }
    ));
    assert!(matches!(
        arms[0].alt_values.as_slice(),
        [Expr::Range {
            inclusive: true,
            ..
        }]
    ));
    assert!(matches!(
        arms[0].guard.as_deref(),
        Some(Expr::Binary {
            op: BinOp::BitOr,
            ..
        })
    ));
    assert_eq!(arms[0].body.len(), 2);
    assert!(
        matches!(&arms[0].body[0], DeclOrStmt::Stmt(Stmt::Block { stmts, .. }) if stmts.len() == 1)
    );
    assert!(matches!(
        &arms[0].body[1],
        DeclOrStmt::Stmt(Stmt::Expr { .. })
    ));
    let Expr::EnumCtor {
        enum_name,
        variant,
        args,
        ..
    } = &arms[1].value
    else {
        panic!("Expected enum constructor as pattern expression");
    };
    assert_eq!((enum_name.as_str(), variant.as_str()), ("State", "Value"));
    assert!(matches!(args.as_slice(), [Expr::Algun { .. }]));
    assert!(arms[1].alt_values.is_empty() && arms[1].guard.is_none());
    assert_eq!(default.as_ref().map(Vec::len), Some(0));
    observe("contrato-match.json", source, &ast);
}

#[test]
fn bindings_son_expresiones_compuestas_y_conservan_else_vacio() {
    let source = "si sea Caja{valor:x}=dato {} sino {} sea (a,b)=dato sino {}";
    let (tokens, errors) = Lexer::new(source).tokenize();
    assert!(errors.is_empty());
    let (ast, errors) = Parser::new(tokens).parse();
    assert!(errors.is_empty(), "{errors:?}");
    let [DeclOrStmt::Stmt(Stmt::IfLet {
        pattern,
        then_body,
        else_body,
        ..
    }), DeclOrStmt::Stmt(Stmt::GuardLet {
        pattern: guard_pattern,
        else_body: guard_else,
        ..
    })] = ast.as_slice()
    else {
        panic!("Expected IfLet and GuardLet");
    };
    assert!(
        matches!(pattern, Expr::StructInit { struct_name, fields, .. } if struct_name == "Caja" && fields.len() == 1 && fields[0].0 == "valor")
    );
    assert!(then_body.is_empty());
    assert_eq!(else_body.as_ref().map(Vec::len), Some(0));
    assert!(matches!(guard_pattern, Expr::Tuple { items, .. } if items.len() == 2));
    assert!(guard_else.is_empty());
    observe("contrato-bindings.json", source, &ast);
}
