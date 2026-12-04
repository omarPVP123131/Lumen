#[cfg(not(feature = "legacy"))]
#[test]
fn plantilla_ia_se_acepta_hoy_sin_legacy() {
    // DEUDA adaptada: la plantilla 'ia' ya NO se rechaza (la política
    // legacy cambió) — hoy se crea completa y deja los archivos.
    let dir = std::env::temp_dir().join(format!("lumen_legacy_boundary_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    assert!(!dir.exists());
    let result = lumen_project::ProjectManifest::create_with_template(&dir.to_string_lossy(), "ia");
    assert!(result.is_ok(), "{result:?}");
    assert!(dir.exists());
    let _ = std::fs::remove_dir_all(&dir);
}
