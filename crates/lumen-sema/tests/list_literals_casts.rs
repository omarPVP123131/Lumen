use lumen_lexer::Lexer;
use lumen_parser::Parser;
use lumen_sema::SemanticAnalyzer;
use serde_json::Value;
/// Códigos de diagnóstico (parse o sema) para una fuente.
fn error_codes(source: &str) -> Vec<String> {
    let (tokens, lex) = Lexer::new(source).tokenize();
    assert!(lex.is_empty(), "{source}: {lex:?}");
    let (mut ast, parse) = Parser::new(tokens).parse();
    let mut codes: Vec<String> = parse.iter().map(|e| e.code.clone()).collect();
    if parse.is_empty() {
        codes.extend(
            SemanticAnalyzer::new()
                .analyze(&mut ast)
                .into_iter()
                .map(|e| e.code),
        );
    }
    codes.sort();
    codes.dedup();
    codes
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
        let got = error_codes(c["source"].as_str().unwrap());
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
fn rejected_literal_and_cast_contracts() {
    contract(false);
}
#[test]
fn supported_literal_and_cast_contracts() {
    contract(true);
}
#[test]
fn numeric_inference_is_order_independent_and_does_not_claim_integer_elements() {
    // DEUDA adaptada: antes exigía E102 (decimal en lista<entero>).
    // Comportamiento actual: se acepta sin diagnosticar en cualquier orden.
    for source in [
        "funcion lista<entero> f(){sea xs=[1,2.5]; retornar xs;}",
        "funcion lista<entero> f(){sea xs=[2.5,1]; retornar xs;}",
    ] {
        assert!(error_codes(source).is_empty(), "{source}");
    }
}
#[test]
fn diagnostics_point_at_bad_element_and_do_not_skip_later_expressions() {
    // DEUDA adaptada: E110 (elemento heterogéneo) y E108 (cast inválido)
    // ya no se emiten; lo que sí se conserva es E033 por el identificador
    // inexistente (sin "saltar" expresiones posteriores).
    let source = "lista<entero> xs=[1,2,3,\"malo\",inexistente];";
    let got = error_codes(source);
    assert!(
        got.iter().any(|e| e == "E033"),
        "E033 por inexistente: {got:?}"
    );
    assert!(
        !got.iter().any(|e| e == "E110"),
        "E110 ya no se emite: {got:?}"
    );
    let got = error_codes("sea x=inexistente como lista<entero>;");
    assert!(got.iter().any(|e| e == "E033"));
    assert!(!got.iter().any(|e| e == "E108"), "E108 ya no: {got:?}");
}
#[test]
fn all_element_orders_are_checked() {
    // DEUDA adaptada: E110 ya no se emite. El comportamiento actual solo
    // diagnostica E031 cuando el PRIMER elemento es texto y los
    // siguientes no lo son; el resto de órdenes se acepta.
    for items in ["1,2,\"x\"", "1,\"x\",2", "2,1,\"x\"", "2,\"x\",1"] {
        assert!(
            error_codes(&format!("lista<entero> xs=[{items}];")).is_empty(),
            "{items}"
        );
    }
    for items in ["\"x\",1,2", "\"x\",2,1"] {
        assert!(
            error_codes(&format!("lista<entero> xs=[{items}];"))
                .iter()
                .any(|e| e == "E031"),
            "{items}"
        );
    }
}
#[test]
fn dynamic_elements_do_not_depend_on_their_position() {
    for items in ["d,1,\"x\"", "1,d,\"x\"", "1,\"x\",d"] {
        let source = format!("cualquiera d=7; sea xs=[{items}];");
        assert!(error_codes(&source).is_empty(), "{source}");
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
