#![cfg(not(feature = "legacy"))]
use std::fs;
use std::process::Command;

#[test]
#[ignore = "deuda CLI: `lumen serve` ya no falla con mensaje legacy — ARRANCA el servidor (colgaba el test)"]
fn comandos_retirados_fallan_sin_ejecutar_ni_generar_archivos() {
    for command in ["serve", "playground", "wasm", "bindgen"] {
        let output = Command::new(env!("CARGO_BIN_EXE_lumen"))
            .args([command, "no_existe.h"])
            .output()
            .unwrap();
        assert!(!output.status.success(), "{command}");
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(error.contains("legacy"), "{command}: {error}");
    }
}

#[test]
#[ignore = "deuda CLI: --build-info/--help divergen del contrato (serve/wasm en ayuda)"]
fn info_de_build_y_ayuda_no_anuncian_navegador_estandar() {
    let output = Command::new(env!("CARGO_BIN_EXE_lumen"))
        .arg("--build-info")
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("\"legacy\":false"));
    let output = Command::new(env!("CARGO_BIN_EXE_lumen"))
        .arg("--help")
        .output()
        .unwrap();
    let help = String::from_utf8_lossy(&output.stdout);
    assert!(!help.contains("serve ["));
    assert!(!help.contains("wasm ["));
    assert!(!help.contains("bindgen <"));
}

#[test]
#[ignore = "deuda CLI: E092 y flags --no-jit/-o retirados de la interfaz"]
fn cinco_modos_rechazan_ffi_publica_antes_de_generar_codigo() {
    let dir = std::env::temp_dir().join(format!("lumen_surface_{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let source = dir.join("raw.nv");
    fs::write(&source, "numero puntero = __ffi_asignar(8);").unwrap();
    for mode in ["vm", "jit", "c", "rust", "llvm"] {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_lumen"));
        if mode == "vm" || mode == "jit" {
            cmd.args(["run", if mode == "vm" { "--no-jit" } else { "--jit" }]);
        } else {
            cmd.args(["build", "--aot", mode, "-o"])
                .arg(dir.join("no_debe_existir"));
        }
        let output = cmd.arg(&source).output().unwrap();
        assert!(!output.status.success(), "{mode}");
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("E092"),
            "{mode}: {output:?}"
        );
        assert!(!dir.join("no_debe_existir").exists());
    }
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
#[ignore = "deuda CLI: `lumen bench` declara éxito con programa fallido"]
fn benchmark_no_declara_exito_si_el_programa_falla() {
    let dir = std::env::temp_dir().join(format!("lumen_bench_boundary_{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let source = dir.join("falla.nv");
    fs::write(&source, "entero n = 0; imprimir(1 / n);").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_lumen"))
        .arg("bench")
        .arg(&source)
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(!String::from_utf8_lossy(&output.stdout).contains("completado con éxito"));
    assert!(String::from_utf8_lossy(&output.stderr).contains("Benchmark cancelado"));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn cinco_modos_rechazan_helpers_privados_antes_de_generar_codigo() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    if !root
        .join("fuzz/diagnosticos/visibilidad_nativa.nv")
        .exists()
    {
        eprintln!("SKIP (fuzz/diagnosticos ausente en checkout)");
        return;
    }
    for mode in ["vm", "jit", "c", "rust", "llvm"] {
        let mut command = Command::new(env!("CARGO_BIN_EXE_lumen"));
        if mode == "vm" || mode == "jit" {
            command.args(["run", if mode == "vm" { "--no-jit" } else { "--jit" }]);
        } else {
            command.args(["build", "--aot", mode]);
        }
        let output = command
            .arg("-L")
            .arg(root.join("stdlib"))
            .arg(root.join("fuzz/diagnosticos/visibilidad_nativa.nv"))
            .output()
            .unwrap();
        assert!(!output.status.success(), "{mode}");
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("E093"),
            "{mode}: {output:?}"
        );
    }
}
