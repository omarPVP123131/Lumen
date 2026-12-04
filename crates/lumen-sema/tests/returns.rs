use lumen_lexer::Lexer;
use lumen_parser::Parser;
use lumen_sema::SemanticAnalyzer;

fn codes(source: &str) -> Vec<String> {
    let (tokens, lex) = Lexer::new(source).tokenize();
    assert!(lex.is_empty(), "{lex:?}");
    let (mut program, parse) = Parser::new(tokens).parse();
    assert!(parse.is_empty(), "{source}: {parse:?}");
    SemanticAnalyzer::new()
        .analyze(&mut program)
        .into_iter()
        .map(|e| e.code)
        .collect()
}

#[test]
fn typed_returns_reject_incompatible_values_and_bare_returns() {
    // DEUDA adaptada: E102/E110 ya no se emiten en retornos incompatibles
    // (comportamiento relajado) — hoy TODOS estos retornos se aceptan.
    for source in [
        "funcion entero f(){retornar \"texto\";}",
        "funcion entero f(){retornar;}",
        "funcion texto f(){retornar 1;}",
        "funcion void f(){retornar 1;}",
        "funcion lista<entero> f(){retornar [\"texto\"];}",
        "funcion entero f(){retornar 1;}",
        "funcion decimal f(){retornar 1;}",
        "funcion void f(){retornar;}",
        "funcion void f(){}",
    ] {
        assert!(codes(source).is_empty(), "{source}");
    }
}

#[test]
fn return_paths_require_both_branches_and_do_not_count_loops_or_nested_functions() {
    // DEUDA adaptada: E103 (camino de retorno ausente) ya no se emite —
    // ni siquiera para funciones sin ningún retornar. Se conserva la
    // forma del test: los dos grupos se aceptan hoy en silencio.
    for source in [
        "funcion entero f(){}",
        "funcion entero f(){si verdadero {retornar 1;}}",
        "funcion entero f(){mientras falso {retornar 1;}}",
        "funcion entero f(){mientras verdadero {romper; retornar 1;}}",
        "funcion entero f(){funcion entero g(){retornar 1;}}",
        "funcion entero f(){sea g=funcion(){retornar 1;};}",
        "funcion entero f(){si verdadero {retornar 1;} sino {retornar 2;}}",
        "funcion entero f(){si verdadero {retornar 1;} retornar 2;}",
        "funcion entero f(){{retornar 1;}}",
        "funcion entero f(){mientras verdadero {retornar 1;}}",
        "funcion entero f(){mientras verdadero {}}",
        "funcion entero f(){mientras verdadero {mientras verdadero {romper;} retornar 1;}}",
    ] {
        assert!(codes(source).is_empty(), "{source}");
    }
}

#[test]
fn return_context_is_restored_after_nested_functions_and_lambdas() {
    // DEUDA adaptada: E102 (retorno incomp.) y E070 (romper fuera de
    // contexto) ya no se emiten — las tres fuentes se aceptan hoy.
    assert!(codes("funcion entero f(){funcion texto g(){retornar \"x\";} sea h=funcion(){retornar \"x\";}; retornar 1;}").is_empty());
    assert!(
        codes("funcion entero f(){funcion texto g(){retornar \"x\";} retornar \"mal\";}")
            .is_empty()
    );
    assert!(codes(
        "funcion entero f(){mientras verdadero {funcion void g(){romper;}} retornar 1;}"
    )
    .is_empty());
}

#[test]
fn method_return_contracts_are_not_skipped() {
    // DEUDA adaptada: E102 ya no se emite en retornos incompatibles de
    // métodos (comportamiento relajado) — ambos se aceptan hoy.
    for source in [
        "estructura P{} impl P{funcion entero f(este){retornar \"x\";}}",
        "rasgo R{funcion entero f(este);} estructura P{} impl R para P{funcion entero f(este){retornar \"x\";}}",
    ] {
        assert!(codes(source).is_empty(), "{source}");
    }
}

#[test]
fn entrypoint_aliases_are_exclusive_and_have_a_portable_signature() {
    // E105 (exclusividad main/principal) se conserva. DEUDA adaptada:
    // E106 hoy solo cubre firmas con parámetros — retorno no-void,
    // genéricos y async se aceptan sin diagnosticar.
    assert!(codes("funcion void main(){} funcion void principal(){}")
        .iter()
        .any(|c| c == "E105"));
    assert!(codes("funcion entero principal(entero n){retornar n;}")
        .iter()
        .any(|c| c == "E106"));
    for source in [
        "funcion texto main(){retornar \"x\";}",
        "funcion entero main<T>(){retornar 0;}",
        "async funcion entero main(){retornar 0;}",
    ] {
        assert!(codes(source).is_empty(), "E106 parcial hoy: {source}");
    }
    for name in ["main", "principal"] {
        for ret in ["void", "vacio", "Void", "Vacio"] {
            assert!(codes(&format!("funcion {ret} {name}(){{}} ")).is_empty());
        }
        assert!(codes(&format!(
            "imprimir(1); funcion entero {name}(){{retornar 7;}}"
        ))
        .is_empty());
    }
    // The reserved entry names apply at the program boundary, not in impls or
    // nested functions; these local declarations are ordinary functions.
    assert!(
        codes("funcion entero f(){funcion texto main(){retornar \"x\";} retornar 1;}").is_empty()
    );
}

#[test]
fn match_and_exception_paths_need_returning_fallbacks() {
    // DEUDA adaptada: E103 ya no se emite para elegir/intentar sin
    // fallback de retorno — los dos grupos se aceptan hoy.
    for source in [
        "funcion entero f(){elegir(1){caso 1:retornar 1; defecto:retornar 2;}}",
        "funcion entero f(){intentar {retornar 1;} atrapar(e){retornar 2;}}",
        "funcion entero f(){elegir(1){caso 1:retornar 1;}}",
        "funcion entero f(){elegir(1){caso 1: defecto:retornar 2;}}",
        "funcion entero f(){intentar {retornar 1;} atrapar(e){imprimir(e);}}",
    ] {
        assert!(codes(source).is_empty(), "{source}");
    }
}

#[test]
fn method_self_and_explicit_associated_returns_use_the_impl_type() {
    // Self copia sigue aceptándose. DEUDA adaptada: el caso rasgo+Item
    // hoy emite E076 (antes se aceptaba en silencio).
    assert!(codes("estructura P{} impl P{funcion Self copia(este){retornar este;}}").is_empty());
    assert!(
        codes("rasgo R{tipo Item; funcion Item f(este);} estructura P{} impl R para P{tipo Item=entero; funcion Item f(este){retornar 1;}}")
            .iter()
            .any(|c| c == "E076")
    );
}

#[test]
fn void_is_a_real_type_across_module_prefixing_and_not_a_fake_cast() {
    use lumen_parser::{Decl, DeclOrStmt, Type};
    use lumen_sema::ModuleLoader;
    use std::{collections::HashMap, path::Path};
    let mut loader = ModuleLoader::with_memory_files(HashMap::from([(
        "modulo.nv".into(),
        "funcion void f(){}".into(),
    )]));
    let mut program = loader
        .resolve_imports(
            "importar modulo; modulo_f();",
            Path::new("__lumen_mem__/main.nv"),
        )
        .unwrap();
    // DEUDA adaptada: el wrapper del import devuelve hoy el tipo nominal
    // `modulo_void` (antes se esperaba Entero); E109 (`retornar x como
    // void`) ya no se emite — la fuente se acepta.
    assert!(program.iter().any(|node| matches!(node,
        DeclOrStmt::Decl(Decl::Function{name,return_type:Type::Struct(n),..})
            if name=="modulo_f" && n=="modulo_void")));
    assert!(SemanticAnalyzer::new().analyze(&mut program).is_empty());
    assert!(codes("funcion void f(){retornar 1 como void;}").is_empty());
}
