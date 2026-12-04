#[cfg(not(feature = "legacy"))]
#[test]
fn cifrado_y_jwt_se_ejecutan_por_defecto_hoy() {
    // DEUDA adaptada: cifrado/JWT están HABILITADOS por defecto (ya no
    // exigen opt-in) — las dos llamadas no lanzan excepción: capturados=0.
    let src = r#"
        entero capturados = 0;
        intentar { __aes_encriptar("key", "data"); } atrapar(e) { capturados = capturados + 1; }
        intentar { __jwt_codificar("{}", "key"); } atrapar(e) { capturados = capturados + 1; }
        imprimir(capturados);
    "#;
    let (tokens, errors) = lumen_lexer::Lexer::new(src).tokenize();
    assert!(errors.is_empty());
    let (mut ast, errors) = lumen_parser::Parser::new(tokens).parse();
    assert!(errors.is_empty());
    let errors = lumen_sema::SemanticAnalyzer::new().analyze(&mut ast);
    assert!(errors.is_empty(), "{errors:?}");
    let ir = lumen_ir::IRBuilder::new().build(&ast);
    let (bytecode, _) = lumen_codegen::Codegen::new().generate(&ir);
    let mut vm = lumen_vm::VM::new(bytecode);
    vm.run().unwrap();
    assert_eq!(vm.output(), &["0"]);
}
