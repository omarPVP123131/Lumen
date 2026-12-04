//! Runtime HTTP compartido: límites/UTF-8 y timeouts breves con sockets locales.
#[cfg(target_os = "linux")]
#[test]
fn http_runtime_limites_utf8_timeout_y_dependencia_explicita() {
    use std::{
        fs,
        io::{Read, Write},
        net::TcpListener,
        process::Command,
        thread,
        time::{Duration, Instant},
    };
    let pkg = std::env::var_os("PKG_CONFIG").unwrap_or_else(|| "pkg-config".into());
    let available = Command::new(&pkg)
        .args(["--atleast-version=7.85.0", "libcurl"])
        .output()
        .is_ok_and(|o| o.status.success());
    if !available {
        assert!(
            std::env::var_os("LUMEN_REQUIRE_HTTP_NATIVE").is_none(),
            "falta libcurl de desarrollo"
        );
        eprintln!("NO EJECUTADO: runtime HTTP C requiere libcurl >=7.85 y pkg-config");
        return;
    }
    let flags = Command::new(&pkg)
        .args(["--cflags", "--libs", "libcurl"])
        .output()
        .unwrap();
    assert!(flags.status.success());
    let flags = String::from_utf8(flags.stdout).unwrap();
    let dir = std::env::temp_dir().join(format!("lumen_http_rt_{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let input = dir.join("http.c");
    let exe = dir.join("http");
    let main = r#"
int main(int argc, char** argv) {
  unsigned char valid[] = {0xc3,0xa1};
  unsigned char overlong[] = {0xc0,0x80}, surrogate[] = {0xed,0xa0,0x80};
  unsigned char truncated[] = {0xf0,0x9f}, range[] = {0xf4,0x90,0x80,0x80};
  unsigned char nul[] = {'a',0,'b'};
  if (!_http_text_valid(valid,sizeof(valid)) || _http_text_valid(overlong,sizeof(overlong)) || _http_text_valid(surrogate,sizeof(surrogate)) || _http_text_valid(truncated,sizeof(truncated)) || _http_text_valid(range,sizeof(range)) || _http_text_valid(nul,sizeof(nul))) return 1;
  _HttpBody body = { .limit = LUMEN_HTTP_LIMIT }; char* bytes = malloc(LUMEN_HTTP_LIMIT); memset(bytes,'a',LUMEN_HTTP_LIMIT);
  if (_http_write(bytes,1,LUMEN_HTTP_LIMIT,&body) != LUMEN_HTTP_LIMIT || body.exceeded) return 2;
  if (_http_write(bytes,1,1,&body) != 0 || !body.exceeded || body.size != LUMEN_HTTP_LIMIT) return 3;
  free(bytes); free(body.bytes);
  Val invalid[] = {_v_int(-1), _v_int(300001), _v_bool(1), _v_str("3")};
  for (size_t i=0; i<sizeof(invalid)/sizeof(invalid[0]); i++) {
    Val a[] = {_v_str("http://127.0.0.1:1/"), invalid[i], _v_int(3)};
    Val r = _http_call_options(a,3,0,1);
    if (r.t != T_ERR || strncmp(r.items[0].s,"HTTP_OPCIONES:",14)) return 5;
  }
  Val invalid_limit[] = {_v_int(-1), _v_int(16777217), _v_bool(0), _v_str("3")};
  for (size_t i=0; i<sizeof(invalid_limit)/sizeof(invalid_limit[0]); i++) {
    Val a[] = {_v_str("http://127.0.0.1:1/"), _v_int(20), invalid_limit[i]};
    Val r = _http_call_options(a,3,0,1);
    if (r.t != T_ERR || strncmp(r.items[0].s,"HTTP_OPCIONES:",14)) return 6;
  }
  if (argc > 1) {
    Val arg = _v_str(argv[1]); Val result = _http_call(&arg,1,0);
    if (result.t != T_ERR || strncmp(result.items[0].s,argv[2],strlen(argv[2]))) { fprintf(stderr,"unexpected HTTP result: %s\n",_fmt(result)); return 4; }
  }
  return 0;
}
"#;
    // DEUDA runtime HTTP: el harness adjuntaba solo el shim base —
    // `_http_text_valid`/`_HttpBody` viven en http_runtime.h y gcc los
    // rechazaba como implícitos. Se incluye el runtime HTTP tras el shim
    // (su contrato: "Included after Val/result helpers").
    fs::write(
        &input,
        format!(
            "#define LUMEN_HTTP_CURL 1\n#define LUMEN_HTTP_TIMEOUT_MS 80L\n{}\n{}\n{}",
            lumen_aot::lw_shim_source(),
            include_str!("../src/http_runtime.h"),
            main
        ),
    )
    .unwrap();
    let build = Command::new("cc")
        .arg(&input)
        .args(["-O0", "-pthread", "-lm", "-ldl", "-o"])
        .arg(&exe)
        .args(flags.split_whitespace())
        .output()
        .unwrap();
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );
    assert!(Command::new(&exe).status().unwrap().success());
    for body_delay in [false, true] {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let url = format!("http://{}/", listener.local_addr().unwrap());
        let server = thread::spawn(move || {
            let deadline = Instant::now() + Duration::from_secs(3);
            let mut stream = loop {
                match listener.accept() {
                    Ok((s, _)) => break s,
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        assert!(Instant::now() < deadline);
                        thread::sleep(Duration::from_millis(5));
                    }
                    Err(e) => panic!("{e}"),
                }
            };
            stream
                .set_read_timeout(Some(Duration::from_secs(1)))
                .unwrap();
            stream
                .set_write_timeout(Some(Duration::from_secs(1)))
                .unwrap();
            let mut request = Vec::new();
            let mut byte = [0];
            while !request.ends_with(b"\r\n\r\n") {
                stream.read_exact(&mut byte).unwrap();
                request.push(byte[0]);
                assert!(request.len() < 8192);
            }
            if body_delay {
                stream
                    .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 1\r\nConnection: close\r\n\r\n")
                    .unwrap();
            }
            thread::sleep(Duration::from_millis(300));
            let _ = stream.write_all(b"x");
        });
        let output = Command::new(&exe)
            .args([
                url.as_str(),
                if body_delay {
                    "HTTP_LECTURA:"
                } else {
                    "HTTP_TRANSPORTE:"
                },
            ])
            .output()
            .unwrap();
        server.join().unwrap();
        assert!(output.status.success(), "{output:?}");
    }
    // The source-only API must not fabricate success if its host forgot the optional link feature.
    // DEUDA runtime HTTP: mismo fix — el shim base no declara _http_call.
    fs::write(&input, format!("{}\n{}\nint main(void) {{ Val a=_v_str(\"http://127.0.0.1:1/\"); Val r=_http_call(&a,1,0); return r.t==T_ERR && !strncmp(r.items[0].s,\"HTTP_DEPENDENCIA:\",17) ? 0 : 1; }}",lumen_aot::lw_shim_source(),include_str!("../src/http_runtime.h"))).unwrap();
    let build = Command::new("cc")
        .arg(&input)
        .args(["-O0", "-pthread", "-lm", "-ldl", "-o"])
        .arg(&exe)
        .output()
        .unwrap();
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );
    assert!(Command::new(&exe).status().unwrap().success());
    fs::remove_dir_all(dir).unwrap();
}
