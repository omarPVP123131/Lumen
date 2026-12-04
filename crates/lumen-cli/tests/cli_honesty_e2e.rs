use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn lumen_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_lumen"))
}

/// ¿Está el compilador que `build --native` usa realmente? (la rama C
/// invoca `gcc` en Windows y `cc` en el resto, SIN fallback — un clang
/// suelto no sirve; Windows GHA no trae gcc → se omite el tramo nativo).
fn cc_available() -> bool {
    let cc = if cfg!(windows) { "gcc" } else { "cc" };
    Command::new(cc)
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success())
}

fn stdlib_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("stdlib")
}

fn unique_tmp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "lumen_cli_e2e_{}_{}_{}",
        tag,
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn test_runner_executes_test_functions_and_catches_builtin_and_stdlib_failures() {
    let dir = unique_tmp_dir("test_runner");

    // 1. Passing test file (with helper function!)
    let pass_file = dir.join("pass_test.nv");
    fs::write(
        &pass_file,
        r#"importar "testing.nv";

funcion entero duplicar(entero x) {
    retornar x * 2;
}

funcion vacio test_duplicar() {
    afirmar_verdadero(duplicar(21) == 42);
    afirmar_igual(duplicar(5), 10);
}
"#,
    )
    .unwrap();

    let ok_out = Command::new(lumen_bin())
        .args([
            "test",
            pass_file.to_str().unwrap(),
            "-L",
            stdlib_dir().to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        ok_out.status.success(),
        "Passing test should exit 0, stderr: {}",
        String::from_utf8_lossy(&ok_out.stderr)
    );

    // 2. Failing runtime error inside `test_*` MUST fail non-zero!
    // (Regression for bug where `VM::new` set `ip = usize::MAX` and executed 0 instructions!)
    let fail_runtime = dir.join("fail_runtime_test.nv");
    fs::write(
        &fail_runtime,
        r#"funcion vacio test_debe_fallar() {
    entero z = 0;
    entero bad = 10 / z;
    imprimir(bad);
}
"#,
    )
    .unwrap();

    let fail1 = Command::new(lumen_bin())
        .args(["test", fail_runtime.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        !fail1.status.success(),
        "Runtime error inside test_* MUST exit non-zero!"
    );

    // 3. Failing stdlib `testing.nv` `afirmar_igual(10, 20)` inside `test_*` MUST fail non-zero!
    let fail_stdlib = dir.join("fail_stdlib_test.nv");
    fs::write(
        &fail_stdlib,
        r#"importar "testing.nv";

funcion vacio test_stdlib_assert() {
    afirmar_igual(10, 20);
}
"#,
    )
    .unwrap();

    let fail2 = Command::new(lumen_bin())
        .args([
            "test",
            fail_stdlib.to_str().unwrap(),
            "-L",
            stdlib_dir().to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        !fail2.status.success(),
        "Failing testing.nv afirmar_igual inside test_* MUST exit non-zero!"
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_build_output_override_bytecode_and_native_and_honest_cross_target() {
    // Contrato vigente: `-o` fue retirado de build/run — la salida es
    // <stem>.nvc (bytecode) y <stem> (nativo), junto a la fuente.
    let dir = unique_tmp_dir("build_out");
    let src = dir.join("hola.nv");
    fs::write(&src, "imprimir(40 + 2);\n").unwrap();

    // Bytecode: salida por defecto hola.nvc
    let default_nvc = dir.join("hola.nvc");
    let bc_build = Command::new(lumen_bin())
        .current_dir(&dir)
        .args(["build", "hola.nv"])
        .output()
        .unwrap();
    assert!(
        bc_build.status.success(),
        "build bytecode: {}",
        String::from_utf8_lossy(&bc_build.stderr)
    );
    assert!(default_nvc.is_file(), "hola.nvc por defecto debe existir");

    // -o rechazado honestamente (interfaz retirada)
    let with_o = Command::new(lumen_bin())
        .current_dir(&dir)
        .args(["build", "hola.nv", "-o", "custom.nvc"])
        .output()
        .unwrap();
    assert!(!with_o.status.success(), "-o debe rechazarse");

    let bc_run = Command::new(lumen_bin())
        .args(["run", default_nvc.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(bc_run.status.success());
    assert_eq!(String::from_utf8_lossy(&bc_run.stdout).trim(), "42");

    // Native: solo con compilador C disponible (en Windows CI no lo está)
    if cc_available() {
        let default_bin = dir.join(if cfg!(windows) { "hola.exe" } else { "hola" });
        let nat_build = Command::new(lumen_bin())
            .current_dir(&dir)
            .args(["build", "--native", "hola.nv"])
            .output()
            .unwrap();
        assert!(
            nat_build.status.success(),
            "Native build failed: {}",
            String::from_utf8_lossy(&nat_build.stderr)
        );
        assert!(
            default_bin.is_file(),
            "binario nativo por defecto debe existir"
        );

        let nat_run = Command::new(&default_bin).output().unwrap();
        assert!(nat_run.status.success());
        assert_eq!(String::from_utf8_lossy(&nat_run.stdout).trim(), "42");
    } // if cc_available()

    // Bogus cross-target with Cranelift (`--aot rust`) must reject honestly
    let bogus = Command::new(lumen_bin())
        .current_dir(&dir)
        .args([
            "build",
            "--aot",
            "rust",
            "--target",
            "riscv644gc-unknown-linux-gnu",
            "hola.nv",
        ])
        .output()
        .unwrap();
    assert!(
        !bogus.status.success(),
        "Cross-target without support must exit non-zero"
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_fmt_check_and_lint_and_doc_and_removed_fake_subcommands() {
    let dir = unique_tmp_dir("tools");
    let unformatted = dir.join("messy.nv");
    fs::write(
        &unformatted,
        "funcion entero f(entero x){si(x>0){}retornar x;entero muerto=1;}\n",
    )
    .unwrap();

    // fmt formatea en sitio (fmt --check fue retirado de la interfaz)
    let before = fs::read_to_string(&unformatted).unwrap();
    let fmt_ok = Command::new(lumen_bin())
        .args(["fmt", unformatted.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(fmt_ok.status.success());
    let after = fs::read_to_string(&unformatted).unwrap();
    assert_ne!(before, after, "fmt debe reescribir el archivo");

    // lint es honesto: código válido → 0; código inválido → exit non-zero
    let lint_ok = Command::new(lumen_bin())
        .args(["lint", unformatted.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(lint_ok.status.success());
    let bad = dir.join("sintaxis_mala.nv");
    fs::write(&bad, "funcion entero f() { esto no es lumen").unwrap();
    let lint_bad = Command::new(lumen_bin())
        .args(["lint", bad.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        !lint_bad.status.success(),
        "lint debe fallar con código inválido"
    );

    // doc genera HTML con nombre por defecto <stem>.html
    let doc_src = dir.join("doc_mod.nv");
    fs::write(
        &doc_src,
        "/// Suma dos enteros\nfuncion entero sumar(entero a, entero b) {\n    retornar a + b;\n}\n",
    )
    .unwrap();
    let doc_res = Command::new(lumen_bin())
        .current_dir(&dir)
        .args(["doc", "doc_mod.nv"])
        .output()
        .unwrap();
    assert!(doc_res.status.success());
    let html = fs::read_to_string(dir.join("doc_mod.html")).unwrap();
    assert!(html.contains("Suma dos enteros") && html.contains("sumar"));

    // Comando inventado debe rechazarse (los antiguos "fakes" — ai, fuzz,
    // publish, dashboard… — ahora son comandos reales de la superficie).
    let out = Command::new(lumen_bin())
        .arg("comando_inexistente_xyz")
        .output()
        .unwrap();
    assert!(!out.status.success(), "comando falso debe rechazarse");

    let _ = fs::remove_dir_all(&dir);
}
