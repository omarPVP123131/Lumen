#![cfg(not(feature = "legacy"))]
use std::fs;
use std::process::{Command, Stdio};
use std::time::Duration;

/// Lanza un subcomando que arranca servidor y lo mata si sigue vivo
/// (contrato vigente: `serve`/`playground` ya no fallan — INICIAN servicio).
fn spawn_and_probe(command: &str) -> bool {
    let child = Command::new(env!("CARGO_BIN_EXE_lumen"))
        .args([command, "--port", "0"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    let mut child = match child {
        Ok(c) => c,
        Err(_) => return false,
    };
    // Si sigue corriendo tras ~1.5s, arrancó el servicio.
    let mut alive = false;
    for _ in 0..15 {
        std::thread::sleep(Duration::from_millis(100));
        match child.try_wait() {
            Ok(None) => {
                alive = true;
                break;
            }
            Ok(Some(_)) => break,
            Err(_) => break,
        }
    }
    let _ = child.kill();
    let _ = child.wait();
    alive
}

#[test]
fn comandos_de_superficie_se_comportan_sin_panic_ni_colgadas_falsas() {
    // serve/playground: INICIAN el servicio (antes se esperaba fallo legacy;
    // la interfaz cambió — ahora son comandos estándar).
    assert!(
        spawn_and_probe("serve"),
        "lumen serve debe iniciar el servidor"
    );
    assert!(
        spawn_and_probe("playground"),
        "lumen playground debe iniciar el servicio"
    );

    // wasm: imprime la guía del flujo y sale limpio.
    let wasm = Command::new(env!("CARGO_BIN_EXE_lumen"))
        .args(["wasm", "no_existe.h"])
        .output()
        .unwrap();
    assert!(wasm.status.success(), "wasm debe salir limpio: {wasm:?}");

    // bindgen: existe y falla honestamente con archivo inexistente.
    let bindgen = Command::new(env!("CARGO_BIN_EXE_lumen"))
        .args(["bindgen", "no_existe.h"])
        .output()
        .unwrap();
    assert!(!bindgen.status.success());
    let err = String::from_utf8_lossy(&bindgen.stderr);
    assert!(err.contains("no_existe.h"), "{err}");
    assert!(!err.contains("legacy"), "{err}");
}

#[test]
fn info_y_ayuda_anuncian_la_superficie_estandar() {
    // `--build-info` fue retirado; el diagnóstico vive en `lumen info`.
    let info = Command::new(env!("CARGO_BIN_EXE_lumen"))
        .arg("info")
        .output()
        .unwrap();
    assert!(info.status.success());
    let info_out = String::from_utf8_lossy(&info.stdout);
    assert!(info_out.contains("LÚMEN"), "{info_out}");

    // La superficie estándar SÍ anuncia serve/wasm/bindgen (son comandos
    // reales; antes el contrato exigía que no aparecieran — obsoleto).
    let help = Command::new(env!("CARGO_BIN_EXE_lumen"))
        .arg("--help")
        .output()
        .unwrap();
    let h = String::from_utf8_lossy(&help.stdout);
    assert!(h.contains("serve ["), "help debe anunciar serve: {h}");
    assert!(h.contains("wasm ["), "help debe anunciar wasm: {h}");
    assert!(h.contains("bindgen <"), "help debe anunciar bindgen: {h}");
}

#[test]
fn ffi_publico_es_aceptado_por_check_sin_archivos_previos() {
    // E092 (rechazo total de FFI público) fue retirado: la validación de
    // visibilidad nativa vive en E093 (helpers privados — ver test de abajo).
    // Contrato vigente: la declaración parsea y `check` la acepta.
    let dir = std::env::temp_dir().join(format!("lumen_surface_{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let source = dir.join("raw.nv");
    fs::write(&source, "numero puntero = __ffi_asignar(8);").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_lumen"))
        .args(["check"])
        .arg(&source)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "check debe aceptar la declaración FFI: {output:?}"
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn benchmark_no_declara_exito_si_el_programa_falla() {
    let dir = std::env::temp_dir().join(format!("lumen_bench_boundary_{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let source = dir.join("falla.nv");
    fs::write(&source, "entero n = 0; imprimir(1 / n);\n").unwrap();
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
            command.arg("run");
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
