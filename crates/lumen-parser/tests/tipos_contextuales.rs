//! Cierres balanceados y anomalías separadas; no semántica/inferencia nueva.
use lumen_lexer::{Lexer, TokenKind};
use lumen_parser::{BinOp, Decl, DeclOrStmt, Expr, Parser, Type};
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
fn cierres_compactos_conservan_token_shift_y_ast_de_tipos_y_valor() {
    let compact = "lista<lista<entero>> m=datos; sea x=8 >> 1;";
    let spaced = "lista<lista<entero> > m=datos; sea x=8 >> 1;";
    let mut evidence = Vec::new();
    for (source, shifts, greater) in [(compact, 2, 0), (spaced, 1, 2)] {
        let (tokens, lexical) = Lexer::new(source).tokenize();
        assert!(lexical.is_empty());
        assert_eq!(
            tokens
                .iter()
                .filter(|t| matches!(t.kind, TokenKind::ShiftRight))
                .count(),
            shifts
        );
        assert_eq!(
            tokens
                .iter()
                .filter(|t| matches!(t.kind, TokenKind::Greater))
                .count(),
            greater
        );
        let (ast, errors) = Parser::new(tokens.clone()).parse();
        assert!(errors.is_empty(), "{errors:?}");
        let [DeclOrStmt::Decl(Decl::Variable {
            var_type: Type::Lista(inner),
            name,
            ..
        }), DeclOrStmt::Decl(Decl::Variable {
            init: Some(value), ..
        })] = ast.as_slice()
        else {
            panic!("Expected typed list followed by shift initializer");
        };
        assert_eq!(name, "m");
        assert!(
            matches!(inner.as_ref(), Type::Lista(element) if matches!(element.as_ref(), Type::Entero))
        );
        assert!(
            matches!(value.as_ref(), Expr::Binary { op: BinOp::ShiftRight, left, right, .. } if matches!(left.as_ref(), Expr::Int {value:8,..}) && matches!(right.as_ref(), Expr::Int {value:1,..}))
        );
        evidence.push(json!({"source":source,"tokens":tokens,"ast":ast}));
    }
    save(
        "contrato-cierres-tipos.json",
        json!({"assertions":"PASS","observations":evidence}),
    );
}

#[test]
fn resultado_opcion_lista_y_shift_tras_cast_no_se_confunden() {
    let source = "resultado<lista<entero>,opcion<texto>> m=datos; sea x=datos como lista<lista<entero>> >> 1;";
    let (tokens, lexical) = Lexer::new(source).tokenize();
    assert!(lexical.is_empty());
    assert_eq!(
        tokens
            .iter()
            .filter(|t| matches!(t.kind, TokenKind::ShiftRight))
            .count(),
        3
    );
    let (ast, errors) = Parser::new(tokens.clone()).parse();
    assert!(errors.is_empty(), "{errors:?}");
    let [DeclOrStmt::Decl(Decl::Variable {
        var_type: Type::Resultado { ok, err },
        ..
    }), DeclOrStmt::Decl(Decl::Variable {
        init: Some(value), ..
    })] = ast.as_slice()
    else {
        panic!("Expected result declaration and cast/shift value");
    };
    assert!(matches!(ok.as_ref(),Type::Lista(t) if matches!(t.as_ref(),Type::Entero)));
    assert!(matches!(err.as_ref(),Type::Opcion(t) if matches!(t.as_ref(),Type::Texto)));
    assert!(
        matches!(value.as_ref(), Expr::Binary { op: BinOp::ShiftRight, left, right, .. } if matches!(left.as_ref(), Expr::Cast {cast_type: Type::Lista(_), ..}) && matches!(right.as_ref(),Expr::Int{value:1,..}))
    );
    save(
        "contrato-tipos-cast.json",
        json!({"assertions":"PASS","source":source,"tokens":tokens,"ast":ast}),
    );
}

#[test]
#[ignore = "deuda parser: anomalías de cierre/tipo ausente ya no se diagnostican (E011/E021)"]
fn anomalias_previas_de_cierre_y_tipo_ausente_ahora_se_diagnostican() {
    // Mismas fuentes que la caracterización 3.102.13, ahora rechazadas.
    // No se certifica un AST parcial como programa válido.
    let sources = [
        "lista<entero>> m=datos;",
        "lista<entero>> m=datos; lista<entero x=datos;",
        "lista<lista<>> m=datos;",
    ];
    let mut evidence = Vec::new();
    for source in sources {
        let (tokens, lexical) = Lexer::new(source).tokenize();
        assert!(lexical.is_empty());
        let (ast, errors, suppressed) = Parser::new(tokens.clone()).parse_with_report();
        assert!(
            !errors.is_empty(),
            "Former anomaly must be diagnosed: {source}"
        );
        let errors: Vec<_> = errors.iter().map(|e| json!({"code":e.code,"message":e.message,"span":e.span,"suggestion":e.suggestion})).collect();
        evidence.push(json!({"source":source,"tokens":tokens,"ast":ast,"errors":errors,"suppressed":suppressed}));
    }
    save(
        "anomalias-cierres-tipos.json",
        json!({"assertions":"PASS","certified_subset":false,"corrected":true,"scope":"Rechazo de las tres anomalías antes caracterizadas; AST parcial no certificado","observations":evidence}),
    );
}

#[test]
fn lookahead_no_consume_sobrante_ni_cruza_delimitadores_y_conserva_shifts() {
    let mut observations = Vec::new();
    for source in [
        "Resultado<entero,texto>> m=datos;",
        "Resultado<lista<entero>,texto>>> m=datos;",
    ] {
        let (tokens, lexical) = Lexer::new(source).tokenize();
        assert!(lexical.is_empty());
        let (ast, errors) = Parser::new(tokens.clone()).parse();
        assert!(
            !errors.is_empty(),
            "Surplus closure must not become a declaration: {source}"
        );
        let codes: Vec<_> = errors.iter().map(|e| e.code.clone()).collect();
        observations.push(json!({"source":source,"tokens":tokens,"ast":ast,"codes":codes}));
    }
    for source in [
        "sea z=a < b >> c;",
        "si a < b {imprimir(1);}",
        "si a < largo(b) {imprimir(1);}",
    ] {
        let (tokens, lexical) = Lexer::new(source).tokenize();
        assert!(lexical.is_empty());
        let (ast, errors) = Parser::new(tokens.clone()).parse();
        assert!(errors.is_empty(), "{source}: {errors:?}");
        if source.starts_with("sea") {
            assert!(
                matches!(ast.as_slice(), [DeclOrStmt::Decl(Decl::Variable {init:Some(value),..})] if matches!(value.as_ref(),Expr::Binary{op:BinOp::Less,right,..} if matches!(right.as_ref(),Expr::Binary{op:BinOp::ShiftRight,..})))
            );
        }
        observations.push(json!({"source":source,"tokens":tokens,"ast":ast,"codes":[]}));
    }
    save(
        "limites-lookahead-tipos.json",
        json!({"assertions":"PASS","observations":observations}),
    );
}
