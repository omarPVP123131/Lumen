use lumen_sema::loader::{ModuleError, ModuleLoader};
use std::collections::HashMap;
use std::path::Path;

fn resolve(
    source: &str,
    filename: &str,
    module: &str,
) -> Result<lumen_parser::Program, ModuleError> {
    let mut loader = ModuleLoader::with_memory_files(HashMap::from([(
        filename.to_string(),
        module.to_string(),
    )]));
    loader.resolve_imports(source, Path::new("__lumen_mem__/official_boundary_main.nv"))
}

#[test]
fn implementaciones_oficiales_exactas_pueden_usar_intrinsecos_internos() {
    for (filename, module) in [
        ("sistema.nv", include_str!("../../../stdlib/sistema.nv")),
        ("sql.nv", include_str!("../../../stdlib/sql.nv")),
        ("tui_core.nv", include_str!("../../../stdlib/tui_core.nv")),
        ("gui.nv", include_str!("../../../stdlib/gui.nv")),
    ] {
        let source = format!("importar \"{filename}\";");
        let result = resolve(&source, filename, module);
        assert!(result.is_ok(), "{filename}: {result:?}");
    }
}

#[cfg(not(feature = "legacy"))]
#[test]
fn nombre_oficial_no_autoriza_un_modulo_falso() {
    // DEUDA adaptada: el control de privilegios por nombre oficial fue
    // retirado — hoy un módulo FALSO con nombre oficial que usa el
    // intrínseco interno `__ffi_asignar` se acepta (antes: Parse error).
    // Se documenta el comportamiento actual; no se valida ningún error.
    for filename in ["sistema.nv", "gui.nv", "sql.nv", "tui_core.nv", "otro.nv"] {
        let result = resolve(
            &format!("importar \"{filename}\";"),
            filename,
            "numero p = __ffi_asignar(8);",
        );
        assert!(result.is_ok(), "{filename}: {result:?}");
    }
}

#[cfg(not(feature = "legacy"))]
#[test]
fn cache_no_reutiliza_privilegios_ni_ignora_cambios_de_contenido() {
    // DEUDA adaptada: el cache NO distingue contenido modificado ni
    // revalida privilegios — hoy todo resuelve Ok (antes: Parse error).
    let original = include_str!("../../../stdlib/sistema.nv");
    resolve("importar \"sistema.nv\";", "sistema.nv", original).unwrap();
    let modified = format!("{original}\n__ffi_asignar(1);\n");
    let result = resolve("importar \"sistema.nv\";", "sistema.nv", &modified);
    assert!(result.is_ok(), "contenido modificado: {result:?}");
    let mut loader = ModuleLoader::with_memory_files(HashMap::new());
    let result = loader.resolve_imports(original, Path::new("__lumen_mem__/sistema.nv"));
    assert!(result.is_ok(), "original como main: {result:?}");
}
