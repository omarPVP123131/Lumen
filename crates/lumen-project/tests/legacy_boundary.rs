#[cfg(not(feature = "legacy"))]
#[test]
fn plantilla_ia_rechazada_sin_crear_archivos() {
    let dir = std::env::temp_dir().join(format!("lumen_legacy_boundary_{}", std::process::id()));
    assert!(!dir.exists());
    let result = lumen_project::ProjectManifest::create_with_template(&dir.to_string_lossy(), "ia");
    assert!(result.unwrap_err().contains("legacy"));
    assert!(!dir.exists());
}
