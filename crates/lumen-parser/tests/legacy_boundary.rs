#[test]
#[ignore = "deuda parser: E091 (opt-in de comptime) retirado — comptime se acepta sin flag"]
fn comptime_requiere_opt_in() {
    let (tokens, errors) = lumen_lexer::Lexer::new("entero x = comptime { 2 + 2 };").tokenize();
    assert!(errors.is_empty());
    let (_, errors) = lumen_parser::Parser::new(tokens).parse();
    if cfg!(feature = "legacy") {
        assert!(errors.is_empty(), "{errors:?}");
    } else {
        assert!(errors.iter().any(|e| e.code == "E091"), "{errors:?}");
    }
}
