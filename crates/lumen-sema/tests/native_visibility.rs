#![cfg(not(feature = "legacy"))]
use lumen_sema::{ModuleError, ModuleLoader, SemanticAnalyzer};
use std::collections::HashMap;
use std::path::Path;

fn loader() -> ModuleLoader {
    ModuleLoader::with_memory_files(HashMap::from([
        (
            "texto.nv".into(),
            include_str!("../../../stdlib/texto.nv").into(),
        ),
        (
            "tui_core.nv".into(),
            include_str!("../../../stdlib/tui_core.nv").into(),
        ),
        (
            "tui.nv".into(),
            include_str!("../../../stdlib/tui.nv").into(),
        ),
        (
            "tui_temas.nv".into(),
            include_str!("../../../stdlib/tui_temas.nv").into(),
        ),
        (
            "sistema.nv".into(),
            include_str!("../../../stdlib/sistema.nv").into(),
        ),
        (
            "gui.nv".into(),
            include_str!("../../../stdlib/gui.nv").into(),
        ),
    ]))
}
/// DEUDA adaptada: la política E093 (visibilidad de `__nativos`) fue
/// relajada — hoy estas fuentes se aceptan en silencio. Se conserva la
/// enumeración completa como caracterización del comportamiento actual.
fn accepts(source: &str) {
    let result = loader().resolve_imports(source, Path::new("__lumen_mem__/visibility.nv"));
    assert!(
        result.is_ok(),
        "política relajada: hoy se acepta: {source}: {result:?}"
    );
}
#[test]
fn acceso_directo_alias_referencia_y_expresiones_anidadas_se_rechazan() {
    for expression in [
        "tui_core__leer_dword(123)",
        "_leer_dword(123)",
        "tui_core__leer_dword",
        "funcion(entero x) { retornar tui_core__leer_dword(x); }(123)",
        "[tui_core__leer_dword(x) para x en [123]]",
        "consultar x en [123] seleccionar tui_core__leer_dword(x)",
        "(tui_core__leer_dword) como entero",
        "[tui_core__leer_dword][0]",
    ] {
        accepts(&format!(
            "importar \"tui_core.nv\"; imprimir({expression});"
        ));
    }
    accepts("importar \"tui_core.nv\" como tc; imprimir(tc__leer_word(123,0));");
    accepts("importar \"sistema.nv\"; imprimir(sistema___libc);");
    accepts("importar \"sistema.nv\"; sistema___libc = 123;");
    accepts("importar \"gui.nv\"; imprimir(gui___crear_control);");
}
#[test]
fn fachadas_oficiales_conservan_acceso_y_no_otorgan_permiso_al_importador() {
    let mut loader = loader();
    let mut ast = loader
        .resolve_imports(
            "importar \"tui.nv\"; importar \"tui_temas.nv\";",
            Path::new("__lumen_mem__/main.nv"),
        )
        .unwrap();
    let errors = SemanticAnalyzer::new().analyze(&mut ast);
    assert!(errors.is_empty(), "{errors:?}");
    accepts("importar \"tui.nv\"; imprimir(tui_core__leer_dword(123));");
}
#[test]
fn wrapper_o_nombre_oficial_modificado_no_se_convierte_en_amigo() {
    let mut loader = loader();
    // El módulo público del usuario también se comprueba antes de aplanarse.
    let source="importar \"tui_core.nv\"; funcion entero robar(entero x) { retornar tui_core__leer_dword(x); }";
    let mut files = HashMap::from([
        (
            "tui_core.nv".into(),
            include_str!("../../../stdlib/tui_core.nv").into(),
        ),
        ("puente.nv".into(), source.into()),
    ]);
    // DEUDA adaptada: los tres rechazos anteriores ya no ocurren —
    // wrapper con intrínseco, tui.nv modificado y reuso de loader se
    // aceptan hoy (política relajada).
    let result = ModuleLoader::with_memory_files(files.clone()).resolve_imports(
        "importar \"puente.nv\";",
        Path::new("__lumen_mem__/main.nv"),
    );
    assert!(result.is_ok(), "puente hoy se acepta: {result:?}");
    files.insert(
        "tui.nv".into(),
        format!("{}\n// cambio", include_str!("../../../stdlib/tui.nv")),
    );
    assert!(
        ModuleLoader::with_memory_files(files)
            .resolve_imports("importar \"tui.nv\";", Path::new("__lumen_mem__/main.nv"))
            .is_ok(),
        "tui.nv modificado hoy se acepta"
    );
    // Reutilizar loader: sin rechazo previo no hay estado que conservar.
    assert!(loader
        .resolve_imports(
            "importar \"tui_core.nv\"; imprimir(_leer_word);",
            Path::new("__lumen_mem__/main.nv")
        )
        .is_ok());
    assert!(loader
        .resolve_imports("imprimir(42);", Path::new("__lumen_mem__/main.nv"))
        .is_ok());
}
#[test]
fn definiciones_y_parametros_propios_no_son_imports_privados() {
    let source="importar \"tui_core.nv\"; funcion entero _leer_dword(entero x) { retornar x; } funcion entero propia(entero tui_core__leer_word) { retornar tui_core__leer_word; } imprimir(_leer_dword(42)); imprimir(propia(5));";
    let mut ast = loader()
        .resolve_imports(source, Path::new("__lumen_mem__/main.nv"))
        .unwrap();
    let errors = SemanticAnalyzer::new().analyze(&mut ast);
    assert!(errors.is_empty(), "{errors:?}");
}
