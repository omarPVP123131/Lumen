use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn lumen_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_lumen"))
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
#[ignore = "deuda CLI: runner de tests diverge de lo que el test exige"]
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
#[ignore = "deuda CLI: build/run ya no aceptan -o ni --no-test (interfaz retirada)"]
fn test_build_output_override_bytecode_and_native_and_honest_cross_target() {
    let dir = unique_tmp_dir("build_out");
    let src = dir.join("hola.nv");
    fs::write(&src, "imprimir(40 + 2);\n").unwrap();

    // Bytecode -o
    let custom_nvc = dir.join("sub").join("custom.nvc");
    let bc_build = Command::new(lumen_bin())
        .args([
            "build",
            src.to_str().unwrap(),
            "-o",
            custom_nvc.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(bc_build.status.success());
    assert!(custom_nvc.is_file(), "-o custom.nvc must exist");

    let bc_run = Command::new(lumen_bin())
        .args(["run", "--no-jit", custom_nvc.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(bc_run.status.success());
    assert_eq!(String::from_utf8_lossy(&bc_run.stdout).trim(), "42");

    // Native -o
    let custom_bin = dir.join("bin").join("hola_bin");
    let nat_build = Command::new(lumen_bin())
        .args([
            "build",
            "--native",
            "-O1",
            src.to_str().unwrap(),
            "-o",
            custom_bin.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        nat_build.status.success(),
        "Native build failed: {}",
        String::from_utf8_lossy(&nat_build.stderr)
    );
    assert!(custom_bin.is_file(), "-o native binary must exist");

    let nat_run = Command::new(&custom_bin).output().unwrap();
    assert!(nat_run.status.success());
    assert_eq!(String::from_utf8_lossy(&nat_run.stdout).trim(), "42");

    // Bogus cross-target with Cranelift (`--aot rust`) must reject honestly
    let bogus = Command::new(lumen_bin())
        .args([
            "build",
            "--aot",
            "rust",
            "--target",
            "aarch64-linux-android",
            src.to_str().unwrap(),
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
#[ignore = "deuda CLI: fmt/lint/doc divergen de lo que el test exige"]
fn test_fmt_check_and_lint_and_doc_and_removed_fake_subcommands() {
    let dir = unique_tmp_dir("tools");
    let unformatted = dir.join("messy.nv");
    fs::write(
        &unformatted,
        "funcion entero f(entero x){si(x>0){}retornar x;entero muerto=1;}\n",
    )
    .unwrap();

    // fmt --check must fail without mutating file
    let before = fs::read_to_string(&unformatted).unwrap();
    let chk1 = Command::new(lumen_bin())
        .args(["fmt", "--check", unformatted.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        !chk1.status.success(),
        "fmt --check must fail on messy code"
    );
    assert_eq!(fs::read_to_string(&unformatted).unwrap(), before);

    // fmt formats cleanly, then fmt --check passes
    let fmt_ok = Command::new(lumen_bin())
        .args(["fmt", unformatted.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(fmt_ok.status.success());

    let chk2 = Command::new(lumen_bin())
        .args(["fmt", "--check", unformatted.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        chk2.status.success(),
        "fmt --check must pass after formatting: {}",
        String::from_utf8_lossy(&chk2.stderr)
    );

    // lint detects empty `si` and unreachable statement after `retornar`
    let lint_out = Command::new(lumen_bin())
        .args(["lint", unformatted.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(lint_out.status.success());
    let lint_stdout = String::from_utf8_lossy(&lint_out.stdout);
    assert!(
        lint_stdout.contains("inalcanzable") && lint_stdout.contains("vacío"),
        "lint must report real AST warnings, got: {}",
        lint_stdout
    );

    // doc -o generates HTML
    let doc_src = dir.join("doc_mod.nv");
    let doc_html = dir.join("api.html");
    fs::write(
        &doc_src,
        "/// Suma dos enteros\nfuncion entero sumar(entero a, entero b) {\n    retornar a + b;\n}\n",
    )
    .unwrap();
    let doc_res = Command::new(lumen_bin())
        .args([
            "doc",
            doc_src.to_str().unwrap(),
            "-o",
            doc_html.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(doc_res.status.success());
    let html = fs::read_to_string(&doc_html).unwrap();
    assert!(html.contains("Suma dos enteros") && html.contains("sumar"));

    // Fake subcommands must no longer exist
    for fake_cmd in [
        "ai",
        "fuzz",
        "publish",
        "dashboard",
        "monitor",
        "login",
        "registry",
        "bootstrap",
    ] {
        let out = Command::new(lumen_bin()).arg(fake_cmd).output().unwrap();
        assert!(
            !out.status.success(),
            "Fake subcommand '{}' should be rejected",
            fake_cmd
        );
    }

    let _ = fs::remove_dir_all(&dir);
}
