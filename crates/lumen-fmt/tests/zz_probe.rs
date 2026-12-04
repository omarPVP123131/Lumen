use serde_json::json;

fn parse(source: &str) -> serde_json::Value {
    let (tokens, errors) = lumen_lexer::Lexer::new(source).tokenize();
    assert!(errors.is_empty(), "{errors:?}");
    let (ast, errors) = lumen_parser::Parser::new(tokens).parse();
    assert!(errors.is_empty(), "{errors:?}");
    normalize(serde_json::to_value(ast).unwrap())
}

fn normalize(value: serde_json::Value) -> serde_json::Value {
    use serde_json::Value;
    match value {
        Value::Array(xs) => Value::Array(xs.into_iter().map(normalize).collect()),
        Value::Object(mut map) => {
            if map.len() == 1 && map.contains_key("Grouping") {
                return normalize(map.remove("Grouping").unwrap().get("expr").unwrap().clone());
            }
            map.remove("span");
            Value::Object(
                map.into_iter()
                    .map(|(key, val)| (key, normalize(val)))
                    .collect(),
            )
        }
        other => other,
    }
}

fn observe(source: &str) -> serde_json::Value {
    let config = lumen_fmt::FmtConfig::default();
    let formatted = match lumen_fmt::format_source_with_config(source, &config) {
        Ok(f) => f,
        Err(e) => return json!({"error": format!("{e:?}")}),
    };
    let (tokens, lex) = lumen_lexer::Lexer::new(&formatted).tokenize();
    let parse_ok = lex.is_empty();
    let (ast, errors) = lumen_parser::Parser::new(tokens).parse();
    let parse_ok = parse_ok && errors.is_empty();
    let ast_equal = parse_ok && parse(source) == parse(&formatted);
    let twice = lumen_fmt::format_source_with_config(&formatted, &config).ok();
    json!({"observed":{"format":true,"parse":parse_ok,"ast":ast_equal,"idempotent":twice.as_ref()==Some(&formatted)},"formatted":formatted})
}

#[test]
fn probe_fmt() {
    // comentarios
    let source = "// inicio\ntexto url=\"https://ejemplo.test\"; // final\n";
    println!("FMT::comentarios || {}", observe(source));
    // async
    println!(
        "FMT::async || {}",
        observe("async funcion entero tarea() { retornar 1; }")
    );
    // generics + defaults
    println!(
        "FMT::generico || {}",
        observe("funcion T id<T>(T x) { retornar x; }")
    );
    println!(
        "FMT::defaults || {}",
        observe("funcion entero f(entero x=1) { retornar x; }")
    );
    // comentarios en casos
    let source = r#"elegir (x) {
// primer caso
caso 1:
// secuencia sin bloque
imprimir(1);
caso 2: {
// bloque explicito
imprimir(2);
}
defecto:
// alternativa final
imprimir(0);
// fin
}
"#;
    println!("FMT::casos-comentarios || {}", observe(source));
    // si vacío
    println!("FMT::si-vacio || {}", observe("si listo {\n}"));
    // idempotencia global en corpus roundtrip:
    let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/gramatica");
    let corpus: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(dir.join("corpus.json")).unwrap()).unwrap();
    let mut total = 0;
    let mut bad = Vec::new();
    for case in corpus["cases"].as_array().unwrap() {
        if case["roundtrip"] != true {
            continue;
        }
        total += 1;
        let source = std::fs::read_to_string(dir.join(case["file"].as_str().unwrap())).unwrap();
        let obs = observe(&source);
        let ideal = json!({"format":true,"parse":true,"ast":true,"idempotent":true});
        if obs["observed"] != ideal {
            bad.push(format!("{}: {}", case["id"], obs["observed"]));
        }
    }
    println!("FMT::roundtrip total={total} bad={}", bad.len());
    for b in bad.iter().take(30) {
        println!("FMT::BAD::{b}");
    }
}
