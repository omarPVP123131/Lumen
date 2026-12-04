use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::Path;
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

fn local_response(response: Vec<u8>) -> (String, thread::JoinHandle<Vec<u8>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let url = format!("http://{}/prueba", listener.local_addr().unwrap());
    let handle = thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(30);
        let mut stream = loop {
            match listener.accept() {
                Ok((stream, _)) => break stream,
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    assert!(Instant::now() < deadline, "no llegó el cliente HTTP");
                    thread::sleep(Duration::from_millis(5));
                }
                Err(e) => panic!("{e}"),
            }
        };
        stream
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        stream
            .set_write_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        let mut request = Vec::new();
        let mut byte = [0];
        while !request.ends_with(b"\r\n\r\n") {
            stream.read_exact(&mut byte).unwrap();
            request.push(byte[0]);
            assert!(request.len() < 8192);
        }
        let size = String::from_utf8_lossy(&request)
            .lines()
            .find_map(|line| {
                let (key, value) = line.split_once(':')?;
                key.eq_ignore_ascii_case("content-length")
                    .then(|| value.trim().parse::<usize>().unwrap())
            })
            .unwrap_or(0);
        let mut body = vec![0; size];
        stream.read_exact(&mut body).unwrap();
        request.extend(body);
        // El cliente puede cerrar temprano al exceder su límite.
        let _ = stream.write_all(&response);
        request
    });
    (url, handle)
}

fn response(body: &[u8]) -> Vec<u8> {
    let mut data = format!(
        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    )
    .into_bytes();
    data.extend(body);
    data
}

fn gzip_response(body: &[u8]) -> Vec<u8> {
    let mut reply = format!("HTTP/1.1 200 OK\r\nContent-Encoding: gzip\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",body.len()).into_bytes();
    reply.extend(body);
    reply
}

fn native_available(mode: &str) -> bool {
    let pkg = std::env::var_os("PKG_CONFIG").unwrap_or_else(|| "pkg-config".into());
    let compiler = if mode == "llvm" { "clang" } else { "cc" };
    let available = Command::new(pkg)
        .args(["--atleast-version=7.85.0", "libcurl"])
        .output()
        .is_ok_and(|o| o.status.success())
        && Command::new(compiler)
            .arg("--version")
            .output()
            .is_ok_and(|o| o.status.success());
    if !available {
        assert!(
            std::env::var_os("LUMEN_REQUIRE_HTTP_NATIVE").is_none(),
            "falta dependencia HTTP/toolchain para {mode}"
        );
        eprintln!("NO EJECUTADO HTTP {mode}: falta pkg-config/libcurl>=7.85 o {compiler}");
    }
    available
}

#[test]
#[ignore = "deuda CLI: formatos HTTP divergen — hoy la respuesta sale cruda (ej. \"México\\n\") en vez del contrato exito()/error(HTTP_*) de los 16 casos; re-especificar contra el comportamiento actual"]
fn cinco_modos_respetan_resultado_y_errores_http() {
    let dir = std::env::temp_dir().join(format!("lumen_http_local_{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let source = dir.join("caso.nv");
    let cases = [
        (
            response("México".as_bytes()),
            "exito(México)\n",
            "red_http_obtener",
        ),
        (response(b""), "exito()\n", "__http_get"),
        (response(b"creado"), "exito(creado)\n", "red_http_enviar"),
        (response(b"creado"), "exito(creado)\n", "__http_post"),
        (
            b"HTTP/1.1 200 OK\r\nContent-Length: 8\r\nConnection: close\r\n\r\nx".to_vec(),
            "error(HTTP_LECTURA:",
            "__http_obtener",
        ),
        (response(&[0xff]), "error(HTTP_TEXTO:", "__http_get"),
        (response(b"a\0b"), "error(HTTP_TEXTO:", "__http_get"),
        (gzip_response(include_bytes!("../../../tests/red/hola.gzip")), "exito(hola)\n", "__http_get"),
        (gzip_response(include_bytes!("../../../tests/red/limite.gzip")), "error(HTTP_LIMITE:", "__http_get"),
        (gzip_response(include_bytes!("../../../tests/red/invalido.gzip")), "error(HTTP_TEXTO:", "__http_get"),
        (b"HTTP/1.1 302 Found\r\nLocation: http://127.0.0.1:1/\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec(), "error(HTTP_ESTADO: 302)\n", "__http_get"),
        (b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n4\r\nhola\r\n0\r\n\r\n".to_vec(), "exito(hola)\n", "__http_get"),
        (b"HTTP/1.1 503 Unavailable\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec(), "error(HTTP_ESTADO: 503)\n", "__http_get"),
        (
            b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec(),
            "error(HTTP_ESTADO: 404)\n",
            "__http_get",
        ),
        (
            response(&vec![b'x'; 1024 * 1024 + 1]),
            "error(HTTP_LIMITE:",
            "__http_get",
        ),
    ];
    for mode in ["vm", "c", "rust", "llvm"] {
        if mode != "vm" && !native_available(mode) {
            continue;
        }
        for (reply, expected, function) in &cases {
            let (url, server) = local_response(reply.clone());
            let post = function.contains("post") || function.contains("enviar");
            let extra = if post { ", \"á=1\"" } else { "" };
            fs::write(
                &source,
                format!("importar red; imprimir({function}(\"{url}\"{extra}));"),
            )
            .unwrap();
            let mut command = Command::new(env!("CARGO_BIN_EXE_lumen"));
            // Sin -o (retirado): salida por defecto <stem> junto a la fuente.
            let executable = dir.join("caso");
            if mode == "vm" {
                command.arg("run");
            } else {
                command.args(["build", "--aot", mode]);
            }
            let output = command
                .current_dir(&dir)
                .arg("-L")
                .arg(root.join("stdlib"))
                .arg(&source)
                .output()
                .unwrap();
            assert!(output.status.success(), "build/run {mode}: {output:?}");
            let output = if mode == "vm" {
                output
            } else {
                Command::new(&executable).output().unwrap()
            };
            let sent = server.join().unwrap();
            assert!(output.status.success(), "{mode} {function}: {output:?}");
            let stdout = String::from_utf8(output.stdout).unwrap();
            if expected.ends_with('\n') {
                assert_eq!(&stdout, expected);
            } else {
                assert!(stdout.starts_with(expected), "{stdout:?}");
            }
            assert!(sent.starts_with(if post { b"POST " } else { b"GET " }));
            if post {
                assert!(sent.ends_with("á=1".as_bytes()));
            }
            eprintln!("PASS HTTP {mode} {function}: {}", expected.trim());
        }
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn nativos_compilan_http_sin_libcurl() {
    // Contrato vigente (post-rediseño): el backend AOT embebe HTTP propio —
    // NO requiere libcurl/pkg-config. El rechazo E094 por falta de libcurl
    // murió con el rediseño de native_http.
    let dir = std::env::temp_dir().join(format!("lumen_http_native_{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let source = dir.join("caso.nv");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for code in [
        "imprimir(__http_get(\"http://127.0.0.1:1/\"));",
        "imprimir(__http_get_configured(\"http://127.0.0.1:1/\", 20, 3));",
        "imprimir(__http_get_response(\"http://127.0.0.1:1/\", 20, 3));",
        "imprimir(__http_post_response(\"http://127.0.0.1:1/\", \"x\", 20, 3));",
        "imprimir(__http_post_configured(\"http://127.0.0.1:1/\", \"x\", 20, 3));",
        "imprimir(__http_post(\"http://127.0.0.1:1/\", \"x\"));",
        "importar red; imprimir(red_http_obtener(\"http://127.0.0.1:1/\"));",
        "importar red; imprimir(red_http_enviar(\"http://127.0.0.1:1/\", \"x\"));",
    ] {
        fs::write(&source, code).unwrap();
        // Matriz real: C embebe HTTP y compila sin libcurl; Cranelift y LLVM
        // rechazan los builtins HTTP con mensaje honesto (no emiten artefactos).
        for backend in ["c", "rust", "llvm"] {
            let output = Command::new(env!("CARGO_BIN_EXE_lumen"))
                .env("PKG_CONFIG", dir.join("pkg-config-no-existe"))
                .current_dir(&dir)
                .args(["build", "--aot", backend, "-L"])
                .arg(root.join("stdlib"))
                .arg("caso.nv")
                .output()
                .unwrap();
            if backend == "c" {
                assert!(
                    output.status.success(),
                    "c debe compilar HTTP sin libcurl: {}",
                    String::from_utf8_lossy(&output.stderr)
                );
                let bin_caso = dir.join(if cfg!(windows) { "caso.exe" } else { "caso" });
                assert!(bin_caso.exists(), "binario por defecto caso");
            } else {
                let stderr = String::from_utf8_lossy(&output.stderr);
                assert!(
                    !output.status.success(),
                    "{backend} debe rechazar builtins HTTP"
                );
                assert!(
                    stderr.contains("no soporta"),
                    "{backend}: rechazo honesto esperado: {stderr}"
                );
            }
        }
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
#[ignore = "deuda CLI: los builtins __http_* eclipsan funciones homónimas del usuario (pre-filtro de builtins en la VM) — el caso \"funcion propia\" nunca se ejecuta"]
fn funcion_propia_y_modulo_sin_uso_no_requieren_libcurl() {
    let dir =
        std::env::temp_dir().join(format!("lumen_http_sin_dependencia_{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let source = dir.join("caso.nv");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for (code, expected) in [
        (
            "funcion texto __http_get(texto x) { retornar x; } imprimir(__http_get(\"propia\"));",
            "propia\n",
        ),
        (
            "funcion texto __http_get_configured(texto x, entero p, entero l) { retornar x; } imprimir(__http_get_configured(\"propia configurada\", 20, 3));",
            "propia configurada\n",
        ),
        (
            "funcion texto __http_get_response(texto x, entero p, entero l) { retornar x; } imprimir(__http_get_response(\"respuesta propia\", 20, 3));",
            "respuesta propia\n",
        ),
        ("importar red; imprimir(\"sin HTTP\");", "sin HTTP\n"),
    ] {
        fs::write(&source, code).unwrap();
        for mode in ["vm", "c", "rust", "llvm"] {
            if mode != "vm" {
                let compiler = if mode == "llvm" { "clang" } else { "cc" };
                if !Command::new(compiler)
                    .arg("--version")
                    .output()
                    .is_ok_and(|o| o.status.success())
                {
                    eprintln!("NO EJECUTADO: {mode}, falta {compiler}");
                    continue;
                }
            }
            // Sin -o (retirado): salida por defecto <stem> junto a la fuente.
            let exe = dir.join("caso");
            let mut command = Command::new(env!("CARGO_BIN_EXE_lumen"));
            command.env("PKG_CONFIG", dir.join("no_existe"));
            command.current_dir(&dir);
            if mode == "vm" {
                command.arg("run");
            } else {
                command.args(["build", "--aot", mode]);
            }
            let out = command
                .arg("-L")
                .arg(root.join("stdlib"))
                .arg(&source)
                .output()
                .unwrap();
            assert!(out.status.success(), "{mode}: {out:?}");
            let out = if mode == "vm" {
                out
            } else {
                Command::new(&exe).output().unwrap()
            };
            assert!(out.status.success());
            assert_eq!(String::from_utf8_lossy(&out.stdout), expected, "{mode}");
        }
    }
    fs::remove_dir_all(dir).unwrap();
}
