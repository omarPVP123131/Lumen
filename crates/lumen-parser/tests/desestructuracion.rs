//! Forma y metadatos de destinos; no comprueba semántica de asignación/descarte.
use lumen_lexer::Lexer;
use lumen_parser::{Decl, DeclOrStmt, Expr, Parser, Stmt, Type};
use serde_json::json;
use std::{fs, path::PathBuf};

fn save(name: &str, source: &str, ast: &[DeclOrStmt]) {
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
fn declaracion_y_reasignacion_conservan_variantes_tipos_y_orden() {
    let source = "entero a, _, sea c = (1, (2, 3)); a, _, c = datos;";
    let (tokens, lexical) = Lexer::new(source).tokenize();
    assert!(lexical.is_empty());
    let (ast, errors) = Parser::new(tokens).parse();
    assert!(errors.is_empty(), "{errors:?}");
    let [DeclOrStmt::Decl(Decl::Destructure { targets, init, .. }), DeclOrStmt::Stmt(Stmt::Destructure {
        targets: assigned,
        value,
        ..
    })] = ast.as_slice()
    else {
        panic!("Expected Decl::Destructure followed by Stmt::Destructure");
    };
    assert_eq!(
        targets.iter().map(|t| t.name.as_str()).collect::<Vec<_>>(),
        ["a", "_", "c"]
    );
    assert!(matches!(&targets[0].var_type, Some(Type::Entero)));
    assert!(targets[1].var_type.is_none());
    assert!(matches!(&targets[2].var_type, Some(Type::Struct(name)) if name == "Infer"));
    let Expr::Tuple { items, .. } = init.as_ref() else {
        panic!("Expected outer tuple");
    };
    assert!(matches!(
        items.as_slice(),
        [Expr::Int { value: 1, .. }, Expr::Tuple { .. }]
    ));
    let Expr::Tuple { items: nested, .. } = &items[1] else {
        unreachable!()
    };
    assert!(matches!(
        nested.as_slice(),
        [Expr::Int { value: 2, .. }, Expr::Int { value: 3, .. }]
    ));
    assert_eq!(
        assigned.iter().map(|t| t.name.as_str()).collect::<Vec<_>>(),
        ["a", "_", "c"]
    );
    assert!(assigned.iter().all(|t| t.var_type.is_none()));
    assert!(matches!(value.as_ref(), Expr::Ident { name, .. } if name == "datos"));
    save("contrato-desestructuracion.json", source, &ast);
}

#[test]
fn guion_bajo_no_borra_diferencia_entre_none_e_infer() {
    let source = "sea _, _, sea _ = datos; _, _ = datos;";
    let (tokens, lexical) = Lexer::new(source).tokenize();
    assert!(lexical.is_empty());
    let (ast, errors) = Parser::new(tokens).parse();
    assert!(errors.is_empty(), "{errors:?}");
    let [DeclOrStmt::Decl(Decl::Destructure { targets, .. }), DeclOrStmt::Stmt(Stmt::Destructure {
        targets: assigned, ..
    })] = ast.as_slice()
    else {
        panic!("Expected declaration and assignment");
    };
    assert_eq!(targets.len(), 3);
    assert!(targets.iter().all(|t| t.name == "_"));
    assert!(matches!(&targets[0].var_type, Some(Type::Struct(name)) if name == "Infer"));
    assert!(targets[1].var_type.is_none());
    assert!(matches!(&targets[2].var_type, Some(Type::Struct(name)) if name == "Infer"));
    assert_eq!(assigned.len(), 2);
    assert!(assigned
        .iter()
        .all(|t| t.name == "_" && t.var_type.is_none()));
    save("contrato-guiones.json", source, &ast);
}
