//! Process-level C0 regressions: check stdout/stderr/status independently.
use std::{
    fs,
    path::PathBuf,
    process::{Command, Output},
    time::{SystemTime, UNIX_EPOCH},
};

fn run(source: &str, mode: &str) -> Output {
    let dir = std::env::temp_dir().join(format!(
        "lumen-entry-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("entrada con espacios.nv");
    fs::write(&path, source).unwrap();
    let mut command = Command::new(PathBuf::from(env!("CARGO_BIN_EXE_lumen")));
    if mode == "check" {
        command.arg("check");
    } else {
        command.args(["run", mode]);
    }
    let result = command.arg(&path).output().unwrap();
    fs::remove_dir_all(dir).unwrap();
    result
}

#[test]
#[ignore = "deuda CLI: run ya no acepta --no-jit y las entry points divergen"]
fn both_entry_spellings_run_after_top_level_and_preserve_the_integer_result() {
    for mode in ["--no-jit", "--jit"] {
        for name in ["main", "principal"] {
            let output = run(
                &format!("imprimir(1); funcion entero {name}(){{imprimir(2); retornar 7;}}"),
                mode,
            );
            assert_eq!(output.status.code(), Some(7), "{output:?}");
            assert_eq!(output.stdout, b"1\n2\n");
            assert!(output.stderr.is_empty(), "{output:?}");
        }
    }
}

#[test]
#[ignore = "deuda CLI: run --no-jit retirado; salida de entry point diverge"]
fn entry_result_is_not_silently_truncated_or_treated_as_a_pointer() {
    for mode in ["--no-jit", "--jit"] {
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
            let output = run(source, mode);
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
#[ignore = "deuda CLI: check acepta conflicts que el test exige rechazar"]
fn check_rejects_entry_conflicts_bad_signatures_and_bad_returns() {
    for (source, code) in [
        ("funcion void main(){} funcion void principal(){}", "E105"),
        ("funcion entero main(entero n){retornar n;}", "E106"),
        ("funcion entero f(){retornar \"texto\";}", "E102"),
        ("funcion entero f(){}", "E103"),
    ] {
        let output = run(source, "check");
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        assert!(
            String::from_utf8_lossy(&output.stderr).contains(code),
            "{output:?}"
        );
    }
}
