use lumen_lexer::Lexer;
use lumen_parser::Parser;

#[test]
fn raw_ffi_es_opt_in_en_cualquier_posicion() {
    for source in [
        "__ffi_asignar(8);",
        "numero f = __ffi_cargar;",
        "funcion vacio __ffi_mia() {}",
        "funcion vacio f() { __ffi_poke(0,0,1); }",
        "obj.__ffi_llamar();",
    ] {
        let (tokens, errors) = Lexer::new(source).tokenize();
        assert!(errors.is_empty());
        let (_, errors) = Parser::new(tokens).parse();
        if !cfg!(feature = "legacy") {
            assert_eq!(errors.len(), 1, "{source}: {errors:?}");
            assert_eq!(errors[0].code, "E092");
        } else {
            assert!(!errors.iter().any(|e| e.code == "E092"));
        }
    }
}

#[test]
fn texto_y_comentarios_no_conceden_ni_necesitan_privilegios() {
    let (tokens, errors) =
        Lexer::new("// __ffi_asignar(8);\nimprimir(\"__ffi_cargar\");").tokenize();
    assert!(errors.is_empty());
    let (_, errors) = Parser::new(tokens).parse();
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn host_puede_parsear_implementacion_interna_explicitamente() {
    let (tokens, _) = Lexer::new("numero p = __ffi_asignar(8);").tokenize();
    let (_, errors) = Parser::for_official_module(tokens).parse();
    assert!(errors.is_empty(), "{errors:?}");
}
