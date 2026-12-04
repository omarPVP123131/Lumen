#[test]
fn comptime_se_acepta_sin_opt_in_hoy() {
    // DEUDA adaptada (antes: exigía E091 sin flag `legacy`). El opt-in de
    // comptime fue retirado del producto: hoy se acepta siempre.
    let (tokens, errors) = lumen_lexer::Lexer::new("entero x = comptime { 2 + 2 };").tokenize();
    assert!(errors.is_empty());
    let (ast, errors) = lumen_parser::Parser::new(tokens).parse();
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(ast.len(), 1);
}
