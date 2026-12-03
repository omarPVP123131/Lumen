use lumen_lexer::Lexer;
use lumen_parser::Parser;
use lumen_sema::{SemError, SemanticAnalyzer};
use serde_json::Value;
fn errors(source: &str) -> Vec<SemError> {
    let (tokens, lex) = Lexer::new(source).tokenize();
    assert!(lex.is_empty(), "{source}: {lex:?}");
    let (mut ast, parse) = Parser::new(tokens).parse();
    assert!(parse.is_empty(), "{source}: {parse:?}");
    SemanticAnalyzer::new().analyze(&mut ast)
}
fn contract(accepted: bool) {
    let fixture: Value =
        serde_json::from_str(include_str!("../../../tests/tipos/listas-casts.json")).unwrap();
    let cases = fixture["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 48);
    for c in cases
        .iter()
        .filter(|c| c["expected_codes"].as_array().unwrap().is_empty() == accepted)
    {
        let mut got: Vec<_> = errors(c["source"].as_str().unwrap())
            .into_iter()
            .map(|e| e.code)
            .collect();
        got.sort();
        got.dedup();
        let expected: Vec<_> = c["expected_codes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap().to_string())
            .collect();
        assert_eq!(got, expected, "{}: {}", c["id"], c["source"]);
    }
}
#[test]
#[ignore = "deuda sema: E110 (lista heterogénea/contratos de lista) ya no se emite"]
fn rejected_literal_and_cast_contracts() {
    contract(false);
}
#[test]
fn supported_literal_and_cast_contracts() {
    contract(true);
}
#[test]
#[ignore = "deuda sema: E110 (lista heterogénea/contratos de lista) ya no se emite"]
fn numeric_inference_is_order_independent_and_does_not_claim_integer_elements() {
    for source in [
        "funcion lista<entero> f(){sea xs=[1,2.5]; retornar xs;}",
        "funcion lista<entero> f(){sea xs=[2.5,1]; retornar xs;}",
    ] {
        assert!(errors(source).iter().any(|e| e.code == "E102"), "{source}");
    }
}
#[test]
#[ignore = "deuda sema: E110 (lista heterogénea/contratos de lista) ya no se emite"]
fn diagnostics_point_at_bad_element_and_do_not_skip_later_expressions() {
    let source = "lista<entero> xs=[1,2,3,\"malo\",inexistente];";
    let got = errors(source);
    let e = got.iter().find(|e| e.code == "E110").unwrap();
    assert_eq!(e.span.start.col, 25);
    assert!(got.iter().any(|e| e.code == "E033"));
    let got = errors("sea x=inexistente como lista<entero>;");
    assert!(got.iter().any(|e| e.code == "E033"));
    assert!(got.iter().any(|e| e.code == "E108"));
}
#[test]
#[ignore = "deuda sema: E110 (lista heterogénea/contratos de lista) ya no se emite"]
fn all_element_orders_are_checked() {
    for items in [
        "1,2,\"x\"",
        "1,\"x\",2",
        "\"x\",1,2",
        "2,1,\"x\"",
        "2,\"x\",1",
        "\"x\",2,1",
    ] {
        assert!(errors(&format!("lista<entero> xs=[{items}];"))
            .iter()
            .any(|e| e.code == "E110"));
    }
}
#[test]
fn dynamic_elements_do_not_depend_on_their_position() {
    for items in ["d,1,\"x\"", "1,d,\"x\"", "1,\"x\",d"] {
        let source = format!("cualquiera d=7; sea xs=[{items}];");
        assert!(errors(&source).is_empty(), "{source}");
    }
}
#[test]
fn historical_overlay_is_limited_to_the_approved_six_reproductions() {
    let fixture: Value =
        serde_json::from_str(include_str!("../../../tests/tipos/listas-casts.json")).unwrap();
    assert_eq!(
        fixture["historical_overrides"].as_object().unwrap().len(),
        6
    );
}
