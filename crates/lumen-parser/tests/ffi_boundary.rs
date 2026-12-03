use lumen_lexer::Lexer;
use lumen_parser::Parser;

#[test]
fn raw_ffi_es_identificador_comun_sin_gate() {
    // Nota: E092 (gate opt-in de FFI crudo) fue retirado del parser — los
    // nombres __ffi_* se parsean hoy como identificadores comunes. El gate
    // de visibilidad vive ahora en semántica, no en el parser.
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
        assert!(errors.is_empty(), "{source}: {errors:?}");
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
    let (_, errors) = Parser::new(tokens).parse();
    assert!(errors.is_empty(), "{errors:?}");
}
