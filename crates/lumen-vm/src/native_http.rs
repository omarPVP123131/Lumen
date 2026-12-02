//! Cliente HTTP acotado. No convierte un fallo de lectura en un cuerpo vacío.
use std::io::Read;
use std::time::Duration;

pub(crate) const TIMEOUT: Duration = Duration::from_secs(10);
pub(crate) const BODY_LIMIT: usize = 1024 * 1024;

pub(crate) const MAX_TIMEOUT_MS: i64 = 300_000;
pub(crate) const MAX_BODY_LIMIT: i64 = 16 * 1024 * 1024;

// Limit of the public final-header list, not a global memory limit.
const HEADER_COUNT: usize = 64;
const HEADER_BYTES: usize = 16384;
#[derive(Debug, PartialEq, Eq)]
struct HttpResponse {
    status: u16,
    body: String,
    headers: Vec<(String, String)>,
}

fn response_headers(headers: &reqwest::header::HeaderMap) -> Result<Vec<(String, String)>, String> {
    if headers.len() > HEADER_COUNT {
        return Err("HTTP_CABECERAS: más de 64 campos".into());
    }
    let mut bytes = 0usize;
    let mut fields = Vec::new();
    for (name, value) in headers {
        let value = std::str::from_utf8(value.as_bytes())
            .map_err(|_| "HTTP_CABECERAS: valor no UTF-8".to_string())?
            .trim_matches([' ', '\t']);
        if value.bytes().any(|b| b == 127 || (b < 32 && b != b'\t')) {
            return Err("HTTP_CABECERAS: control inválido".into());
        }
        bytes += name.as_str().len() + value.len() + 4;
        if bytes > HEADER_BYTES {
            return Err("HTTP_CABECERAS: más de 16384 bytes normalizados".into());
        }
        fields.push((name.as_str().to_string(), value.to_string()));
    }
    // Names are canonical lowercase; retain duplicates and their order per name.
    fields.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(fields)
}

pub(crate) fn call_complete(args: &[crate::Value], post: bool) -> Result<crate::Value, String> {
    use crate::Value;
    call_inner(args, post, true, true).map(|response| {
        let fields = response
            .headers
            .into_iter()
            .map(|(name, value)| Value::Tuple(vec![Value::str(name), Value::str(value)]))
            .collect::<Vec<_>>();
        Value::Tuple(vec![
            Value::Int(i64::from(response.status)),
            Value::str(response.body),
            Value::Array(std::sync::Arc::new(fields)),
        ])
    })
}

pub(crate) fn call(args: &[crate::Value], post: bool, configured: bool) -> Result<String, String> {
    call_inner(args, post, configured, false).map(|response| response.body)
}

pub(crate) fn call_response(args: &[crate::Value], post: bool) -> Result<crate::Value, String> {
    use crate::Value;
    call_inner(args, post, true, true).map(|response| {
        Value::Tuple(vec![
            Value::Int(i64::from(response.status)),
            Value::str(response.body),
        ])
    })
}

fn call_inner(
    args: &[crate::Value],
    post: bool,
    configured: bool,
    detailed: bool,
) -> Result<HttpResponse, String> {
    use crate::Value;
    let required = if post { 2 } else { 1 };
    if args.len() != required + if configured { 2 } else { 0 } {
        return Err("HTTP_ARGUMENTOS: aridad incorrecta para la operación HTTP".into());
    }
    let url = args[0].deep_deref();
    let Value::Str(url) = url else {
        return Err("HTTP_ARGUMENTOS: URL y cuerpo deben ser textos".into());
    };
    let payload = if post {
        Some(args[1].deep_deref())
    } else {
        None
    };
    let body = match &payload {
        Some(Value::Str(body)) => Some(body.as_str()),
        None => None,
        _ => return Err("HTTP_ARGUMENTOS: URL y cuerpo deben ser textos".into()),
    };
    let (timeout, limit) = if configured {
        let plazo = args[required].deep_deref();
        let limite = args[required + 1].deep_deref();
        match (plazo, limite) {
            (Value::Int(ms), Value::Int(bytes)) if (1..=MAX_TIMEOUT_MS).contains(&ms) && (0..=MAX_BODY_LIMIT).contains(&bytes) => (Duration::from_millis(ms as u64), bytes as usize),
            _ => return Err("HTTP_OPCIONES: plazo_ms entero de 1 a 300000 y limite_bytes entero de 0 a 16777216".into()),
        }
    } else {
        (TIMEOUT, BODY_LIMIT)
    };
    request_inner(url.as_str(), body, timeout, limit, detailed)
}

// Configuración confiable del proceso, no una opción para desactivar TLS.
fn ca_roots(path: &std::path::Path) -> Result<Vec<reqwest::Certificate>, String> {
    use rustls::pki_types::{pem::PemObject, CertificateDer};
    let file = std::fs::File::open(path)
        .map_err(|_| "HTTP_CONFIGURACION: no se pudo abrir LUMEN_HTTP_CA_FILE".to_string())?;
    let mut bytes = Vec::new();
    file.take(1024 * 1024 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "HTTP_CONFIGURACION: no se pudo leer el archivo CA".to_string())?;
    if bytes.is_empty() || bytes.len() > 1024 * 1024 || bytes.contains(&0) {
        return Err(
            "HTTP_CONFIGURACION: el archivo CA debe ser PEM no vacío de hasta 1 MiB".into(),
        );
    }
    let mut roots = rustls::RootCertStore::empty();
    let mut certificates = Vec::new();
    for cert in CertificateDer::pem_slice_iter(&bytes) {
        let cert = cert.map_err(|_| "HTTP_CONFIGURACION: certificado PEM inválido".to_string())?;
        certificates.push(
            reqwest::Certificate::from_der(cert.as_ref())
                .map_err(|_| "HTTP_CONFIGURACION: certificado CA inválido".to_string())?,
        );
        roots
            .add(cert)
            .map_err(|_| "HTTP_CONFIGURACION: certificado CA inválido".to_string())?;
    }
    if roots.is_empty() {
        return Err("HTTP_CONFIGURACION: el archivo no contiene certificados CA".into());
    }
    Ok(certificates)
}

#[cfg(test)]
pub(crate) fn request(
    url: &str,
    body: Option<&str>,
    timeout: Duration,
    limit: usize,
) -> Result<String, String> {
    request_inner(url, body, timeout, limit, false).map(|response| response.body)
}

fn request_inner(
    url: &str,
    body: Option<&str>,
    timeout: Duration,
    limit: usize,
    detailed: bool,
) -> Result<HttpResponse, String> {
    if !(url.starts_with("http://") || url.starts_with("https://")) {
        return Err("HTTP_URL: se requiere http:// o https://".into());
    }
    // No seguir redirecciones implícitas ni ejecutar otro destino sin autorización.
    let mut builder = reqwest::blocking::Client::builder()
        .use_rustls_tls()
        .min_tls_version(reqwest::tls::Version::TLS_1_2)
        .timeout(timeout)
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .http1_only()
        .http1_ignore_invalid_headers_in_responses(false)
        .http1_allow_obsolete_multiline_headers_in_responses(false)
        .http1_allow_spaces_after_header_name_in_responses(false)
        .gzip(false);
    if url.starts_with("https://") {
        if let Some(path) = std::env::var_os("LUMEN_HTTP_CA_FILE") {
            let roots = ca_roots(std::path::Path::new(&path))?;
            builder = builder.tls_built_in_root_certs(false);
            for root in roots {
                builder = builder.add_root_certificate(root);
            }
        }
    }
    let client = builder
        .build()
        .map_err(|e| format!("HTTP_CONFIGURACION: {e}"))?;
    let response = match body {
        Some(body) => client
            .post(url)
            .header("Content-Type", "text/plain; charset=utf-8")
            .header("Accept-Encoding", "gzip")
            .body(body.to_owned())
            .send(),
        None => client.get(url).header("Accept-Encoding", "gzip").send(),
    }
    .map_err(|e| format!("HTTP_TRANSPORTE: {e}"))?;
    let status = response.status().as_u16();
    if !(200..=599).contains(&status) || (!detailed && status >= 300) {
        return Err(format!("HTTP_ESTADO: {status}"));
    }
    let headers = response_headers(response.headers())?;
    let encodings: Vec<_> = headers
        .iter()
        .filter(|(name, _)| name == "content-encoding")
        .collect();
    if encodings.len() > 1
        || encodings.first().is_some_and(|(_, value)| {
            !value.eq_ignore_ascii_case("gzip") && !value.eq_ignore_ascii_case("identity")
        })
    {
        return Err("HTTP_CABECERAS: Content-Encoding no admitido; solo gzip o identity".into());
    }
    let gzip = encodings
        .first()
        .is_some_and(|(_, value)| value.eq_ignore_ascii_case("gzip"));
    let reader: Box<dyn Read> = if gzip {
        Box::new(flate2::read::MultiGzDecoder::new(response))
    } else {
        Box::new(response)
    };
    let mut bytes = Vec::new();
    reader
        .take(limit.saturating_add(1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|error| format!("HTTP_LECTURA: {error}"))?;
    if bytes.len() > limit {
        return Err(format!("HTTP_LIMITE: el cuerpo supera {limit} bytes"));
    }
    let text = String::from_utf8(bytes)
        .map_err(|_| "HTTP_TEXTO: el cuerpo no es UTF-8 válido o contiene NUL".to_string())?;
    if text.contains('\0') {
        return Err("HTTP_TEXTO: el cuerpo no es UTF-8 válido o contiene NUL".into());
    }
    Ok(HttpResponse {
        status,
        body: text,
        headers,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::net::TcpListener;
    use std::thread;

    #[test]
    fn opciones_son_enteros_estrictos_y_aridad_no_hace_io() {
        use crate::Value;
        let url = Value::str("http://127.0.0.1:1/");
        for invalid in [
            Value::Int(0),
            Value::Int(-1),
            Value::Int(300001),
            Value::Float(20.0),
            Value::Bool(true),
            Value::str("20"),
        ] {
            assert!(call(&[url.clone(), invalid, Value::Int(3)], false, true)
                .unwrap_err()
                .starts_with("HTTP_OPCIONES:"));
        }
        for invalid in [
            Value::Int(-1),
            Value::Int(16777217),
            Value::Float(3.0),
            Value::Bool(false),
            Value::str("3"),
        ] {
            assert!(call(&[url.clone(), Value::Int(20), invalid], false, true)
                .unwrap_err()
                .starts_with("HTTP_OPCIONES:"));
        }
        assert!(call(std::slice::from_ref(&url), false, true)
            .unwrap_err()
            .starts_with("HTTP_ARGUMENTOS:"));
        assert!(call(&[url, Value::Int(3)], true, false)
            .unwrap_err()
            .starts_with("HTTP_ARGUMENTOS:"));
    }

    #[test]
    fn ca_invalida_no_recurre_a_confianza_predeterminada() {
        let dir = std::env::temp_dir().join(format!("lumen_ca_invalida_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("ca.pem");
        assert!(ca_roots(&dir.join("ausente.pem"))
            .unwrap_err()
            .starts_with("HTTP_CONFIGURACION:"));
        for bytes in [
            vec![],
            b"no es PEM".to_vec(),
            b"a\0b".to_vec(),
            vec![b'x'; 1024 * 1024 + 1],
            b"-----BEGIN CERTIFICATE-----\nAAAA\n-----END CERTIFICATE-----\n".to_vec(),
        ] {
            std::fs::write(&file, bytes).unwrap();
            assert!(ca_roots(&file)
                .unwrap_err()
                .starts_with("HTTP_CONFIGURACION:"));
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    fn serve(response: Vec<u8>, delay: Duration) -> (String, thread::JoinHandle<Vec<u8>>) {
        serve_inner(response, delay, false)
    }

    fn serve_inner(
        response: Vec<u8>,
        delay: Duration,
        delay_body: bool,
    ) -> (String, thread::JoinHandle<Vec<u8>>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let url = format!("http://{}/caso", listener.local_addr().unwrap());
        let handle = thread::spawn(move || {
            let deadline = std::time::Instant::now() + Duration::from_secs(3);
            let mut stream = loop {
                match listener.accept() {
                    Ok((stream, _)) => break stream,
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        assert!(std::time::Instant::now() < deadline, "sin cliente local");
                        thread::sleep(Duration::from_millis(5));
                    }
                    Err(e) => panic!("{e}"),
                }
            };
            stream
                .set_read_timeout(Some(Duration::from_secs(1)))
                .unwrap();
            let mut request = Vec::new();
            // Leer cabeceras y el cuerpo pequeño usado por el test de POST.
            let mut byte = [0];
            while !request.ends_with(b"\r\n\r\n") {
                stream.read_exact(&mut byte).unwrap();
                request.push(byte[0]);
                assert!(request.len() < 8192);
            }
            let header = String::from_utf8_lossy(&request);
            let length = header
                .lines()
                .find_map(|line| {
                    let (key, value) = line.split_once(':')?;
                    key.eq_ignore_ascii_case("content-length")
                        .then(|| value.trim().parse::<usize>().unwrap())
                })
                .unwrap_or(0);
            let mut body = vec![0; length];
            stream.read_exact(&mut body).unwrap();
            request.extend(body);
            let split = if delay_body {
                let split = response.windows(4).position(|w| w == b"\r\n\r\n").unwrap() + 4;
                stream.write_all(&response[..split]).unwrap();
                split
            } else {
                0
            };
            thread::sleep(delay);
            let _ = stream.write_all(&response[split..]);
            request
        });
        (url, handle)
    }

    fn response(status: &str, body: &[u8]) -> Vec<u8> {
        let mut data = format!(
            "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            body.len()
        )
        .into_bytes();
        data.extend(body);
        data
    }

    #[test]
    fn get_vacio_unicode_y_limite_exacto() {
        for body in [b"".as_slice(), "hola México".as_bytes(), &[b'x'; 1024]] {
            let (url, server) = serve(response("200 OK", body), Duration::ZERO);
            assert_eq!(request(&url, None, TIMEOUT, 1024).unwrap().as_bytes(), body);
            assert!(server.join().unwrap().starts_with(b"GET /caso HTTP/1.1"));
        }
    }

    #[test]
    fn post_envia_el_cuerpo_y_recibe_texto() {
        let (url, server) = serve(response("201 Created", b"creado"), Duration::ZERO);
        assert_eq!(request(&url, Some("á=1"), TIMEOUT, 1024).unwrap(), "creado");
        let sent = server.join().unwrap();
        assert!(sent.starts_with(b"POST /caso HTTP/1.1"));
        assert!(sent.ends_with("á=1".as_bytes()));
    }

    #[test]
    fn no_oculta_cuerpo_truncado() {
        let (url, server) = serve(
            b"HTTP/1.1 200 OK\r\nContent-Length: 8\r\nConnection: close\r\n\r\nx".to_vec(),
            Duration::ZERO,
        );
        assert!(request(&url, None, TIMEOUT, 1024)
            .unwrap_err()
            .starts_with("HTTP_LECTURA:"));
        server.join().unwrap();
    }

    #[test]
    fn rechaza_limite_mas_uno_y_utf8_invalido() {
        for (body, code) in [
            (vec![b'x'; 1025], "HTTP_LIMITE:"),
            (vec![0xff], "HTTP_TEXTO:"),
        ] {
            let (url, server) = serve(response("200 OK", &body), Duration::ZERO);
            assert!(request(&url, None, TIMEOUT, 1024)
                .unwrap_err()
                .starts_with(code));
            server.join().unwrap();
        }
    }

    #[test]
    fn estado_y_redireccion_no_son_exito() {
        for status in ["404 Not Found", "500 Server Error", "302 Found"] {
            let (url, server) = serve(response(status, b"no"), Duration::ZERO);
            assert!(request(&url, None, TIMEOUT, 1024)
                .unwrap_err()
                .starts_with("HTTP_ESTADO:"));
            server.join().unwrap();
        }
    }

    #[test]
    fn timeout_y_rechazo_de_conexion() {
        let (url, server) = serve(response("200 OK", b"tarde"), Duration::from_millis(300));
        assert!(request(&url, None, Duration::from_millis(50), 1024)
            .unwrap_err()
            .starts_with("HTTP_TRANSPORTE:"));
        server.join().unwrap();
        // Mantener reservado pero no escuchando el puerto no es portable: se usa un puerto
        // liberado, cuya posible carrera solo afecta a este caso negativo local.
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        drop(listener);
        assert!(request(
            &format!("http://{addr}/"),
            None,
            Duration::from_millis(100),
            1024
        )
        .is_err());
    }

    #[test]
    fn timeout_durante_lectura_no_devuelve_exito_vacio() {
        let (url, server) = serve_inner(
            response("200 OK", b"tarde"),
            Duration::from_millis(300),
            true,
        );
        assert!(request(&url, None, Duration::from_millis(80), 1024)
            .unwrap_err()
            .starts_with("HTTP_LECTURA:"));
        server.join().unwrap();
    }

    #[test]
    fn chunked_sin_content_length_respeta_limite() {
        for (limit, expected) in [
            (4, Ok("hola".to_string())),
            (3, Err("HTTP_LIMITE: el cuerpo supera 3 bytes".to_string())),
        ] {
            let (url, server) = serve(b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n4\r\nhola\r\n0\r\n\r\n".to_vec(), Duration::ZERO);
            assert_eq!(request(&url, None, TIMEOUT, limit), expected);
            server.join().unwrap();
        }
    }

    #[test]
    fn no_sigue_location_a_otro_destino() {
        let (url, server) = serve(b"HTTP/1.1 302 Found\r\nLocation: http://127.0.0.1:1/\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec(), Duration::ZERO);
        assert_eq!(
            request(&url, None, TIMEOUT, 1024).unwrap_err(),
            "HTTP_ESTADO: 302"
        );
        server.join().unwrap();
    }

    #[test]
    fn respuesta_tipificada_conserva_estado_y_cuerpo_no_exitosos() {
        let (url, server) = serve(
            response("503 Service Unavailable", "hé".as_bytes()),
            Duration::ZERO,
        );
        assert_eq!(
            request_inner(&url, None, TIMEOUT, 3, true),
            Ok(HttpResponse {
                status: 503,
                body: "hé".into(),
                headers: vec![
                    ("connection".into(), "close".into()),
                    ("content-length".into(), "3".into())
                ]
            })
        );
        server.join().unwrap();
        let (url, server) = serve(
            response("503 Service Unavailable", "hé".as_bytes()),
            Duration::ZERO,
        );
        assert_eq!(
            request(&url, None, TIMEOUT, 3).unwrap_err(),
            "HTTP_ESTADO: 503"
        );
        server.join().unwrap();
    }

    #[test]
    fn esquema_no_http_no_realiza_io() {
        assert!(request("file:///etc/passwd", None, TIMEOUT, 1024)
            .unwrap_err()
            .starts_with("HTTP_URL:"));
    }
}
