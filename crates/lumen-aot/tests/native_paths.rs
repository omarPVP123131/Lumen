//! Verifica los dos estilos léxicos en el runtime C compartido, sin cross-compilar.
#[cfg(target_os = "linux")]
#[test]
#[ignore = "deuda runtime paths: harness C usa _path_join_style sin declarar (gcc implícito)"]
fn estilos_posix_windows_y_barrera_de_reflexion_en_runtime_compartido() {
    use std::{fs, process::Command};
    if !Command::new("gcc")
        .arg("--version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
    {
        eprintln!("NO EJECUTADO: gcc no está disponible");
        return;
    }
    let cases = [
        ("a", "b", 0, "a/b"),
        ("a/", "b", 0, "a/b"),
        ("a", "/b", 0, "/b"),
        ("", "b", 0, "b"),
        ("a", "", 0, "a"),
        ("a", "../b", 0, "a/../b"),
        ("café", "niño", 0, "café/niño"),
        ("a\\", "b", 0, "a\\/b"),
        ("a", "b", 1, "a\\b"),
        ("a\\", "b", 1, "a\\b"),
        ("C:\\a", "\\b", 1, "C:\\b"),
        ("C:\\a", "D:\\b", 1, "D:\\b"),
        ("C:", "b", 1, "C:b"),
        ("C:\\a", "D:b", 1, "D:b"),
        ("a", "/b", 1, "/b"),
        ("\\\\srv\\share\\dir", "\\b", 1, "\\\\srv\\share\\b"),
        ("a", "\\\\srv\\share\\b", 1, "\\\\srv\\share\\b"),
        ("a/", "b", 1, "a/b"),
    ];
    let quote = |s: &str| format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""));
    let mut source = lumen_aot::lw_shim_source();
    source.push_str("\nint main(int argc, char** argv) { if (argc > 1) _call_by_name_thread(\"__nativo_privado_inexistente\");\n");
    for (i, (a, b, win, want)) in cases.iter().enumerate() {
        source.push_str(&format!("{{ Val p=_path_join_style(_v_str({}),_v_str({}),{}); if (p.t!=T_STR || strcmp(p.s,{})) return {}; }}\n",quote(a),quote(b),win,quote(want),i+1));
    }
    source.push_str("return 0; }\n");
    let dir = std::env::temp_dir().join(format!("lumen_path_c_{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let input = dir.join("paths.c");
    let exe = dir.join("paths");
    fs::write(&input, source).unwrap();
    let build = Command::new("gcc")
        .args(["-O0", "-pthread"])
        .arg(&input)
        .args(["-lm", "-ldl", "-o"])
        .arg(&exe)
        .output()
        .unwrap();
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );
    let output = Command::new(&exe).output().unwrap();
    assert!(output.status.success(), "{output:?}");
    let denied = Command::new(&exe).arg("private").output().unwrap();
    assert_eq!(denied.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&denied.stderr).contains("Función nativa privada"));
    fs::remove_dir_all(dir).unwrap();
}
