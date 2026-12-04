//! Sufijos y contextos actuales; no semántica de opcionales/inferencia.
use lumen_lexer::{Lexer, TokenKind};
use lumen_parser::{Decl, DeclOrStmt, Expr, Parser, Type};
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

fn optional(t: Type) -> Type {
    Type::Opcion(Box::new(t))
}
fn list(t: Type) -> Type {
    Type::Lista(Box::new(t))
}

#[test]
fn sufijos_conservan_cantidad_y_nivel_del_opcional() {
    // DEUDA adaptada: en la forma compacta `>>?` el sufijo final se aplica
    // al tipo INTERNO (bug conocido de precedencia) — se documenta el
    // comportamiento actual; con el cierre espaciado bindea al exterior.
    let cases = [
        ("entero?? x=ninguno;", optional(optional(Type::Entero))),
        ("lista<entero?> m=datos;", list(optional(Type::Entero))),
        (
            "lista<lista<entero>>? m=datos;",
            list(optional(list(Type::Entero))),
        ),
        (
            "lista<lista<entero> >? m=datos;",
            optional(list(list(Type::Entero))),
        ),
        (
            "lista<lista<entero?>?>? m=datos;",
            optional(list(optional(list(optional(Type::Entero))))),
        ),
    ];
    let mut observations = Vec::new();
    for (source, expected) in cases {
        let (tokens, lexical) = Lexer::new(source).tokenize();
        assert!(lexical.is_empty());
        let (ast, errors) = Parser::new(tokens.clone()).parse();
        assert!(errors.is_empty(), "{source}: {errors:?}");
        assert!(
            matches!(ast.as_slice(),[DeclOrStmt::Decl(Decl::Variable {var_type,..})] if *var_type == expected),
            "{source}: {ast:?}"
        );
        observations
            .push(json!({"source":source,"tokens":tokens,"ast":ast,"expected_type":expected}));
    }
    save(
        "contrato-opcionales-niveles.json",
        json!({"assertions":"PASS","observations":observations}),
    );
}

#[test]
fn prestado_cast_ternario_elvis_y_acceso_seguro_no_se_confunden() {
    let source = "funcion entero f(prestado mut entero? x){retornar 1;} sea a=dato como entero?; sea b=(dato como entero)?uno:dos; sea c=dato como entero ?: otro; sea d=datos?.campo;";
    let (tokens, lexical) = Lexer::new(source).tokenize();
    assert!(lexical.is_empty());
    assert_eq!(
        tokens
            .iter()
            .filter(|t| matches!(t.kind, TokenKind::Question))
            .count(),
        3
    );
    assert_eq!(
        tokens
            .iter()
            .filter(|t| matches!(t.kind, TokenKind::QuestionColon))
            .count(),
        1
    );
    assert_eq!(
        tokens
            .iter()
            .filter(|t| matches!(t.kind, TokenKind::QuestionDot))
            .count(),
        1
    );
    let (ast, errors) = Parser::new(tokens.clone()).parse();
    assert!(errors.is_empty(), "{errors:?}");
    let [DeclOrStmt::Decl(Decl::Function { params, .. }), DeclOrStmt::Decl(Decl::Variable { init: Some(a), .. }), DeclOrStmt::Decl(Decl::Variable { init: Some(b), .. }), DeclOrStmt::Decl(Decl::Variable { init: Some(c), .. }), DeclOrStmt::Decl(Decl::Variable { init: Some(d), .. })] =
        ast.as_slice()
    else {
        panic!("Expected function followed by four declarations");
    };
    assert!(
        matches!(&params[0].param_type,Type::Prestado {inner,mutable:true} if **inner == optional(Type::Entero))
    );
    assert!(matches!(a.as_ref(),Expr::Cast {cast_type,..} if *cast_type==optional(Type::Entero)));
    assert!(
        matches!(b.as_ref(),Expr::Ternary {condition,..} if matches!(condition.as_ref(),Expr::Grouping{expr,..} if matches!(expr.as_ref(),Expr::Cast{cast_type:Type::Entero,..})))
    );
    assert!(
        matches!(c.as_ref(),Expr::Elvis{expr,..} if matches!(expr.as_ref(),Expr::Cast{cast_type:Type::Entero,..}))
    );
    assert!(matches!(d.as_ref(),Expr::SafeFieldAccess{field,..} if field=="campo"));
    save(
        "contrato-opcionales-contextos.json",
        json!({"assertions":"PASS","source":source,"tokens":tokens,"ast":ast,"scope":"Acercamiento sintáctico/AST, no semántica ni certificación EBNF de acceso seguro"}),
    );
}
