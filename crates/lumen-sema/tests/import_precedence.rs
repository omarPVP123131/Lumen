use lumen_sema::loader::{ModuleError, ModuleLoader};
use std::collections::HashMap;
use std::path::Path;

fn modules() -> HashMap<String, String> {
    HashMap::from([
        (
            "a.nv".into(),
            "funcion entero valor() { retornar 1; }".into(),
        ),
        (
            "b.nv".into(),
            "funcion entero valor() { retornar 2; }".into(),
        ),
        (
            "c.nv".into(),
            "importar \"a.nv\"; funcion entero tomar() { retornar valor(); }".into(),
        ),
    ])
}

#[test]
#[ignore = "deuda sema: abreviatura ambigua se resuelve en silencio en vez de exigir prefijo"]
fn abreviatura_ambigua_exige_prefijo_y_es_determinista() {
    for _ in 0..20 {
        let mut loader = ModuleLoader::with_memory_files(modules());
        let result = loader.resolve_imports(
            "importar \"a.nv\"; importar \"b.nv\"; imprimir(valor());",
            Path::new("__lumen_mem__/main.nv"),
        );
        match result {
            Err(ModuleError::Parse { details, .. }) => assert_eq!(
                details,
                ["Import ambiguo 'valor': usa el nombre explícito a_valor o b_valor"]
            ),
            result => panic!("Se esperaba ambigüedad, no selección silenciosa: {result:?}"),
        }
    }
}

#[test]
fn definicion_propia_prevalece_aun_con_dos_imports() {
    let mut loader = ModuleLoader::with_memory_files(modules());
    let mut ast = loader.resolve_imports("importar \"a.nv\"; importar \"b.nv\"; funcion entero valor() { retornar 9; } imprimir(valor()); imprimir(a_valor()); imprimir(b_valor());", Path::new("__lumen_mem__/main.nv")).unwrap();
    let errors = lumen_sema::SemanticAnalyzer::new().analyze(&mut ast);
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn prefijos_explicitos_no_son_ambiguos() {
    let mut loader = ModuleLoader::with_memory_files(modules());
    let mut ast = loader
        .resolve_imports(
            "importar \"a.nv\"; importar \"b.nv\"; imprimir(a_valor()); imprimir(b_valor());",
            Path::new("__lumen_mem__/main.nv"),
        )
        .unwrap();
    let errors = lumen_sema::SemanticAnalyzer::new().analyze(&mut ast);
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn import_transitivo_conserva_referencias_del_modulo() {
    let mut loader = ModuleLoader::with_memory_files(modules());
    let mut ast = loader.resolve_imports("importar \"c.nv\"; funcion entero valor() { retornar 9; } imprimir(c_tomar()); imprimir(valor());", Path::new("__lumen_mem__/main.nv")).unwrap();
    let errors = lumen_sema::SemanticAnalyzer::new().analyze(&mut ast);
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
#[ignore = "deuda sema: conversión pública no valida aridad (E042 ausente)"]
fn conversiones_publicas_validan_aridad() {
    for name in ["a_entero", "a_decimal", "to_integer", "to_decimal"] {
        for args in ["", "1, 2"] {
            let source = format!("imprimir({name}({args}));");
            let (tokens, errors) = lumen_lexer::Lexer::new(&source).tokenize();
            assert!(errors.is_empty());
            let (mut ast, errors) = lumen_parser::Parser::new(tokens).parse();
            assert!(errors.is_empty());
            let errors = lumen_sema::SemanticAnalyzer::new().analyze(&mut ast);
            assert!(
                errors.iter().any(|e| e.code == "E040"),
                "{source}: {errors:?}"
            );
        }
    }
}
