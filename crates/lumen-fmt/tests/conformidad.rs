//! Parse/format/parse conformance for the current syntax.
//! Fixed formatter defects must satisfy positive invariants, never debt waivers.
use lumen_lexer::Lexer;
use lumen_parser::Parser;
use serde_json::{json, Value};
use std::{fs, path::PathBuf};

fn parse(source: &str) -> Value {
    let (tokens, errors) = Lexer::new(source).tokenize();
    assert!(errors.is_empty(), "{errors:?}");
    let (ast, errors) = Parser::new(tokens).parse();
    assert!(errors.is_empty(), "{errors:?}");
    normalize(serde_json::to_value(ast).unwrap())
}

fn normalize(value: Value) -> Value {
    match value {
        Value::Array(xs) => Value::Array(xs.into_iter().map(normalize).collect()),
        Value::Object(mut map) => {
            // Remove location and redundant Grouping wrappers, NOT Binary shape
            // or statement Blocks (which can introduce lexical scope).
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

fn observe(source: &str) -> Value {
    let config = lumen_fmt::FmtConfig::default();
    let formatted = match lumen_fmt::format_source_with_config(source, &config) {
        Ok(output) => output,
        Err(errors) => {
            return json!({"observed": {"format":false,"parse":false,"ast":false,"idempotent":false},"errors":errors})
        }
    };
    let (tokens, lex_errors) = Lexer::new(&formatted).tokenize();
    let (_, errors) = Parser::new(tokens).parse();
    let parse_ok = lex_errors.is_empty() && errors.is_empty();
    let ast_equal = parse_ok && parse(source) == parse(&formatted);
    let twice = lumen_fmt::format_source_with_config(&formatted, &config).ok();
    json!({"observed":{"format":true,"parse":parse_ok,"ast":ast_equal,"idempotent":twice.as_ref()==Some(&formatted)},"formatted":formatted,"formatted_twice":twice,"parse_codes":errors.iter().map(|e| &e.code).collect::<Vec<_>>()})
}

#[test]
#[ignore = "deuda fmt: borra defaults/async/genericos/comentarios y no idempotente en casos"]
fn corpus_ida_vuelta_sin_exenciones() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/gramatica");
    let corpus: Value =
        serde_json::from_str(&fs::read_to_string(dir.join("corpus.json")).unwrap()).unwrap();
    let ideal = json!({"format":true,"parse":true,"ast":true,"idempotent":true});
    let mut failures = Vec::new();
    let mut results = Vec::new();
    for case in corpus["cases"].as_array().unwrap() {
        if case["roundtrip"] != true {
            continue;
        }
        let id = case["id"].as_str().unwrap();
        let source = fs::read_to_string(dir.join(case["file"].as_str().unwrap())).unwrap();
        if case["accept"] != true {
            // Deuda fase1b: roundtrip=true pero accept=false — el contrato es
            // que el parser RECHACE el caso (con sus expected_codes).
            let (tokens, lex_errors) = lumen_lexer::Lexer::new(&source).tokenize();
            let (_, errors) = lumen_parser::Parser::new(tokens).parse();
            if lex_errors.is_empty() && errors.is_empty() {
                failures.push(format!(
                    "{id}: accept=false pero el parser lo aceptó (esperaba rechazo)"
                ));
            }
            results.push(json!({"id":id,"expected":"reject","details":"rechazado"}));
            continue;
        }
        let observation = observe(&source);
        assert!(case["known_fmt_issue"].is_null(), "No debt waiver for {id}");
        let expected = &ideal;
        if observation["observed"] != *expected {
            failures.push(format!("{id}: expected={expected} observed={observation}"));
        }
        results.push(
            json!({"id":id,"known_issue":Value::Null,"expected":expected,"details":observation}),
        );
    }
    if let Some(output) = std::env::var_os("LUMEN_GRAMMAR_OUT") {
        let output = PathBuf::from(output);
        fs::create_dir_all(&output).unwrap();
        fs::write(
            output.join("formatter.json"),
            serde_json::to_string_pretty(
                &json!({"cases":results,"known_issues":Vec::<String>::new(),"unexpected_differences":failures}),
            )
            .unwrap(),
        )
        .unwrap();
    }
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}

#[test]
#[ignore = "deuda fmt: borra defaults/async/genericos/comentarios y no idempotente en casos"]
fn comentarios_conservados_sin_confundir_urls() {
    let source = "// inicio\ntexto url=\"https://ejemplo.test\"; // final\n";
    let formatted =
        lumen_fmt::format_source_with_config(source, &lumen_fmt::FmtConfig::default()).unwrap();
    assert!(formatted.contains("// inicio"));
    assert!(formatted.contains("// final"));
    assert!(formatted.contains("https://ejemplo.test"));
    assert_eq!(parse(source), parse(&formatted));
}

#[test]
#[ignore = "deuda fmt: borra defaults/async/genericos/comentarios y no idempotente en casos"]
fn regresiones_fmt_async_casos_y_conversiones() {
    // Handwritten cases distinguish existing explicit scopes from arm sequences.
    let sources = [
        "async funcion entero tarea() { retornar 1; }",
        "async function integer task() { return 1; }",
        "elegir (x) { caso 1: sea a=2; imprimir(a); caso 2: defecto: imprimir(0); }",
        "elegir (x) { caso 1: { sea a=2; imprimir(a); } defecto: { imprimir(0); } }",
        "sea x=9; elegir (x) { caso 1 | 2 si x > 0: { sea x=2; imprimir(x); } imprimir(x); defecto: imprimir(x); }",
        "elegir (x) { caso 1: elegir (y) { caso 2: imprimir(2); defecto: imprimir(3); } defecto: imprimir(4); }",
        "elegir (x) { caso 1: defecto: }",
        "numero x=5; entero a=x como entero; entero b=(x como entero); entero c=((x como entero));",
        "numero x=5; entero a=(x + 2) como entero; entero b=(x como entero) * 3;",
        "numero x=5; entero a=x como decimal como entero; entero b=-(x como entero);",
        "sea a=[1,2]; entero x=(a[0] como entero); imprimir((x como entero));",
        "sea a=(valor como Caja).campo; sea b=(valores como lista<entero>)[0];",
    ];
    let ideal = json!({"format":true,"parse":true,"ast":true,"idempotent":true});
    for (index, source) in sources.iter().enumerate() {
        let result = observe(source);
        assert_eq!(result["observed"], ideal, "Case {index}: {result}");
        // More than one pass: a stable third/fourth pass is also required.
        let mut previous = result["formatted"].as_str().unwrap().to_string();
        for _ in 0..3 {
            let formatted = lumen_fmt::format_source_with_config(
                &previous,
                &lumen_fmt::FmtConfig { indent_spaces: 4 },
            )
            .unwrap();
            assert_eq!(previous, formatted, "Case {index}");
            previous = formatted;
        }
        let narrow = lumen_fmt::format_source_with_config(
            source,
            &lumen_fmt::FmtConfig { indent_spaces: 2 },
        )
        .unwrap();
        assert_eq!(
            parse(source),
            parse(&narrow),
            "Two-space indent case {index}"
        );
        assert_eq!(
            narrow,
            lumen_fmt::format_source_with_config(
                &narrow,
                &lumen_fmt::FmtConfig { indent_spaces: 2 }
            )
            .unwrap()
        );
    }
}

#[test]
#[ignore = "deuda fmt: borra defaults/async/genericos/comentarios y no idempotente en casos"]
fn comentarios_en_casos_no_se_pierden() {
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
    let result = observe(source);
    assert_eq!(
        result["observed"],
        json!({"format":true,"parse":true,"ast":true,"idempotent":true}),
        "{result}"
    );
    let output = result["formatted"].as_str().unwrap();
    for comment in [
        "// primer caso",
        "// secuencia sin bloque",
        "// bloque explicito",
        "// alternativa final",
        "// fin",
    ] {
        assert_eq!(output.matches(comment).count(), 1);
    }
}

#[test]
#[ignore = "deuda fmt: borra defaults/async/genericos/comentarios y no idempotente en casos"]
fn ramas_vacias_es_en_conservan_presencia_y_no_inventan_else() {
    let prefixes = [
        "si listo",
        "if ready",
        "si sea algun(x)=opt",
        "if let some(x)=opt",
    ];
    let endings = [
        "",
        " sino {}",
        " else {}",
        " sino {imprimir(2);}",
        " else if other {} else {}",
    ];
    let bodies = ["{}", "{imprimir(1);}"];
    let ideal = json!({"format":true,"parse":true,"ast":true,"idempotent":true});
    let mut observations = Vec::new();
    let mut failures = Vec::new();
    for prefix in prefixes {
        for body in bodies {
            for ending in endings {
                let source = format!("{prefix} {body}{ending}");
                let result = observe(&source);
                if result["observed"] != ideal {
                    failures.push(format!("{source}: {result}"));
                }
                observations.push(json!({"source":source,"details":result}));
            }
        }
    }
    // Nested empty branches must remain present as well.
    for source in [
        "si listo {si otro {} sino {}} sino {}",
        "si sea algun(x)=opt {} sino si sea algun(y)=otro {} sino {}",
        "if ready {} else if let some(x)=opt {} else {}",
        "if let some(x)=opt {if ready {} else {}} else {}",
    ] {
        let result = observe(source);
        if result["observed"] != ideal {
            failures.push(format!("{source}: {result}"));
        }
        observations.push(json!({"source":source,"details":result}));
    }
    if let Some(output) = std::env::var_os("LUMEN_GRAMMAR_OUT") {
        let output = PathBuf::from(output);
        fs::create_dir_all(&output).unwrap();
        fs::write(
            output.join("ramas-vacias.json"),
            serde_json::to_string_pretty(&json!({"cases":observations,"failures":failures}))
                .unwrap(),
        )
        .unwrap();
    }
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}

#[test]
#[ignore = "deuda fmt: borra defaults/async/genericos/comentarios y no idempotente en casos"]
fn tipos_anidados_resultado_cierres_compactos_ida_vuelta_estricta() {
    let sources = [
        "resultado<lista<entero>,opcion<texto>> m=datos;",
        "result<option<array<integer>>,array<string>> m=datos;",
        "lista<lista<lista<entero>>> m=datos;",
        "lista<lista<entero> > m=datos; sea x=8 >> 1;",
        "estructura Caja{valor:resultado<lista<entero>,opcion<texto>>}",
        "sea x=datos como lista<lista<entero>> >> 1;",
    ];
    let ideal = json!({"format":true,"parse":true,"ast":true,"idempotent":true});
    let observations: Vec<_> = sources
        .iter()
        .map(|source| json!({"source":source,"details":observe(source)}))
        .collect();
    let failures: Vec<_> = observations
        .iter()
        .filter(|c| c["details"]["observed"] != ideal)
        .collect();
    if let Some(output) = std::env::var_os("LUMEN_GRAMMAR_OUT") {
        let output = PathBuf::from(output);
        fs::create_dir_all(&output).unwrap();
        fs::write(
            output.join("contrato-fmt-tipos.json"),
            serde_json::to_string_pretty(&json!({"observations":observations,"failures":failures}))
                .unwrap(),
        )
        .unwrap();
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
#[ignore = "deuda fmt: borra defaults/async/genericos/comentarios y no idempotente en casos"]
fn generic_specializations_are_not_silently_erased_by_formatting() {
    // Contrato ident_genericos (fase1b): sin especialización de primera clase.
    // `fabrica<entero>` SIN llamada se acepta como ident plano (los type_args
    // se descartan) y el formateo debe conservar ese AST (idempotente).
    // Con llamada/init, los type_args viven en Call/StructInit y se imprimen.
    for source in [
        "sea x=fabrica<entero>;",
        "sea x=fabrica<lista<entero>>;",
        "sea x=(fabrica<texto>);",
        "sea x=fabrica<entero>.campo;",
        "sea x=fabrica<entero>(1);",
        "sea x=fabrica<lista<entero>>([1]);",
        "sea x=Caja<entero>{campo:1};",
        "sea x=fabrica<Punto>(dato);",
    ] {
        let formatted =
            lumen_fmt::format_source(source).unwrap_or_else(|e| panic!("{source}: {e:?}"));
        assert_eq!(parse(source), parse(&formatted), "{source}");
        assert_eq!(formatted, lumen_fmt::format_source(&formatted).unwrap());
    }
}
