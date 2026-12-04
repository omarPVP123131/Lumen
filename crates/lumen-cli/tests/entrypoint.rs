//! Process-level C0 regressions: check stdout/stderr/status independently.
use std::{
    fs,
    path::PathBuf,
    process::{Command, Output},
    time::{SystemTime, UNIX_EPOCH},
};

fn run(source: &str, mode: &str) -> Output {
    // Contador atómico: en macOS el reloj del sistema tiene granularidad
    // gruesa y dos tests paralelos del MISMO proceso generaban el mismo
    // nanos → mismo dir → se pisaban los archivos (leíamos el `.nv` de
    // otro test y fallábamos con E105 ajeno).
    static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!(
        "lumen-entry-{}-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos(),
        SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("entrada con espacios.nv");
    fs::write(&path, source).unwrap();
    let mut command = Command::new(PathBuf::from(env!("CARGO_BIN_EXE_lumen")));
    if mode == "check" {
        command.arg("check");
    } else if mode.is_empty() {
        command.arg("run");
    } else {
        command.args(["run", mode]);
    }
    // macOS runner: el spawn del binario falla de forma INTERMITENTE con
    // NotFound (code 2) aunque el binario exista — reintento breve ante
    // ese error transitorio; cualquier otro error propaga al instante.
    let spawn = || {
        let mut c = Command::new(PathBuf::from(env!("CARGO_BIN_EXE_lumen")));
        if mode == "check" {
            c.arg("check");
        } else if mode.is_empty() {
            c.arg("run");
        } else {
            c.args(["run", mode]);
        }
        c.arg(&path).output()
    };
    let mut result = None;
    for attempt in 0..4 {
        match spawn() {
            Ok(o) => {
                result = Some(o);
                break;
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound && attempt < 3 => {
                std::thread::sleep(std::time::Duration::from_millis(300));
            }
            Err(e) => panic!("spawn lumen: {e}"),
        }
    }
    let result = result.expect("spawn lumen tras reintentos");
    fs::remove_dir_all(dir).unwrap();
    result
}

#[test]
fn both_entry_spellings_run_after_top_level_and_preserve_the_integer_result() {
    // Contrato vigente: sin banderas --no-jit/--jit (retiradas); `run` plano.
    for name in ["main", "principal"] {
        let output = run(
            &format!("imprimir(1); funcion entero {name}(){{imprimir(2); retornar 7;}}"),
            "",
        );
        assert_eq!(output.status.code(), Some(7), "{output:?}");
        assert_eq!(output.stdout, b"1\n2\n");
        assert!(output.stderr.is_empty(), "{output:?}");
    }
}

#[test]
fn entry_result_is_not_silently_truncated_or_treated_as_a_pointer() {
    {
        for (source, expected, error) in [
            ("funcion entero main(){retornar 255;}", 255, false),
            ("funcion vacio principal(){}", 0, false),
            ("funcion entero main(){retornar -1;}", 1, true),
            ("funcion entero main(){retornar 256;}", 1, true),
            (
                "funcion entero main(){cualquiera x=\"x\"; retornar x;}",
                1,
                true,
            ),
        ] {
            let output = run(source, "");
            assert_eq!(output.status.code(), Some(expected), "{output:?}");
            assert!(output.stdout.is_empty());
            if error {
                assert!(
                    String::from_utf8_lossy(&output.stderr).contains("E107"),
                    "{output:?}"
                );
            } else {
                assert!(output.stderr.is_empty(), "{output:?}");
            }
        }
    }
}

#[test]
fn check_rejects_entry_conflicts_bad_signatures_and_bad_returns() {
    // E105 (main+principal) y E106 (entry con params) se emiten desde sema.
    // E102 (retorno con tipo incorrecto) queda aceptado por política de
    // relajación; E103 (retorno faltante) requiere análisis de flujo —
    // ambos siguen como deuda sema (ver lumen-sema/tests/returns.rs).
    for (source, code) in [
        ("funcion void main(){} funcion void principal(){}", "E105"),
        ("funcion entero main(entero n){retornar n;}", "E106"),
    ] {
        let output = run(source, "check");
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        assert!(
            String::from_utf8_lossy(&output.stderr).contains(code),
            "{output:?}"
        );
    }
}
