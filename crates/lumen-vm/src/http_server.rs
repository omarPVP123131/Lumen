//! HTTP/1.1 mínimo privado; parser de bytes común con AOT, no FFI pública.
use super::*;
#[cfg(target_os = "linux")]
use std::sync::atomic::Ordering;

#[cfg(target_os = "linux")]
extern "C" {
    fn lumen_http_server_parse(b: *const u8, n: i32, out: *mut i32) -> i32;
    fn lumen_http_server_response(
        code: i64,
        content_type: *const u8,
        length: usize,
        body: i32,
        out: *mut u8,
        cap: usize,
    ) -> i32;
}
fn arguments() -> &'static str {
    "HTTP_SERV_ARGUMENTOS"
}
#[cfg(target_os = "linux")]
fn error(code: i32) -> &'static str {
    match code {
        1 => "HTTP_SERV_ARGUMENTOS",
        2 => "HTTP_SERV_FORMATO",
        3 => "HTTP_SERV_METODO",
        4 => "HTTP_SERV_VERSION",
        5 => "HTTP_SERV_HOST",
        6 => "HTTP_SERV_LONGITUD",
        7 => "HTTP_SERV_LIMITE",
        8 => "HTTP_SERV_NO_SOPORTADO",
        9 => "HTTP_SERV_EOF",
        10 => "HTTP_SERV_PLAZO",
        11 => "HTTP_SERV_IO",
        12 => "HTTP_SERV_ESTADO",
        13 => "HTTP_SERV_RECURSOS",
        _ => "HTTP_SERV_IO",
    }
}
#[cfg(target_os = "linux")]
fn http_lock(
    r: &TcpResource,
    end: Instant,
) -> Result<MutexGuard<'_, Option<TcpStream>>, &'static str> {
    lock(r, end).map_err(|e| {
        if e == "TCP_PLAZO" {
            error(10)
        } else {
            error(13)
        }
    })
}
#[cfg(target_os = "linux")]
fn pause(end: Instant) -> Result<(), &'static str> {
    wait(end).map_err(|_| error(10))
}
#[cfg(target_os = "linux")]
fn end_time(v: &Value) -> Result<Instant, &'static str> {
    Ok(Instant::now()
        + Duration::from_millis(integer(v, 1, 300000).map_err(|_| arguments())? as u64))
}
#[cfg(target_os = "linux")]
fn terminal(r: &TcpResource, g: &mut Option<TcpStream>) {
    r.http_phase.store(2, Ordering::Relaxed);
    if let Some(s) = g.take() {
        let _ = s.shutdown(Shutdown::Both);
    }
}
#[cfg(target_os = "linux")]
fn read_some(
    stream: &mut TcpStream,
    bytes: &mut [u8],
    end: Instant,
) -> Result<usize, &'static str> {
    loop {
        if Instant::now() >= end {
            return Err(error(10));
        }
        match stream.read(bytes) {
            Ok(0) => return Err(error(9)),
            Ok(n) => return Ok(n),
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::Interrupted) => {
                pause(end)?
            }
            Err(_) => return Err(error(11)),
        }
    }
}
#[cfg(target_os = "linux")]
fn read_inner(stream: &mut TcpStream, end: Instant) -> Result<Value, &'static str> {
    let mut head = Vec::with_capacity(16384);
    let mut first = true;
    let mut line = 0;
    loop {
        let mut b = [0u8; 1];
        read_some(stream, &mut b, end)?;
        let c = b[0];
        let prev = head.last().copied();
        if c == b'\n' && prev != Some(b'\r') || prev == Some(b'\r') && c != b'\n' {
            return Err(error(2));
        }
        if c == 0 || c > 127 {
            return Err(error(2));
        }
        if first {
            if c == b'\n' {
                first = false;
            } else if c != b'\r' {
                line += 1;
                if line > 4096 {
                    return Err(error(7));
                }
            }
        }
        head.push(c);
        if head.ends_with(b"\r\n\r\n") {
            break;
        }
        if head.len() >= 16384 {
            return Err(error(7));
        }
    }
    let mut offsets = [0i32; 262];
    // SAFETY: header <=16384, output is exactly HS_WORDS int32 elements;
    // codec validates all offsets and never retains pointers or mutates input.
    let status =
        unsafe { lumen_http_server_parse(head.as_ptr(), head.len() as i32, offsets.as_mut_ptr()) };
    if status != 0 {
        return Err(error(status));
    }
    let mut body = vec![0; offsets[4] as usize];
    let mut pos = 0;
    while pos < body.len() {
        let n = read_some(stream, &mut body[pos..], end)?;
        pos += n;
    }
    if Instant::now() >= end {
        return Err(error(10));
    }
    let text = |at: usize, len: usize| String::from_utf8_lossy(&head[at..at + len]).into_owned();
    let mut fields = Vec::with_capacity(offsets[5] as usize);
    for i in 0..offsets[5] as usize {
        let at = 6 + 4 * i;
        fields.push(Value::Tuple(vec![
            Value::str(text(offsets[at] as usize, offsets[at + 1] as usize).to_ascii_lowercase()),
            Value::str(text(offsets[at + 2] as usize, offsets[at + 3] as usize)),
        ]));
    }
    Ok(Value::Tuple(vec![
        Value::str(text(offsets[0] as usize, offsets[1] as usize)),
        Value::str(text(offsets[2] as usize, offsets[3] as usize)),
        Value::arr(fields),
        Value::arr(body.into_iter().map(|b| Value::Int(b.into())).collect()),
    ]))
}
#[cfg(target_os = "linux")]
pub(super) fn read_request(args: &[Value]) -> Result<Value, &'static str> {
    if args.len() != 2 {
        return Err(arguments());
    }
    let r = resource(&args[0]).map_err(|_| arguments())?;
    let end = end_time(&args[1])?;
    let mut g = http_lock(&r, end)?;
    if g.is_none() {
        return Err("TCP_CERRADA");
    }
    let answer = if r.http_phase.load(Ordering::Relaxed) != 0 {
        Err(error(12))
    } else {
        read_inner(g.as_mut().expect("checked stream"), end)
    };
    if answer.is_err() {
        terminal(&r, &mut g);
    } else {
        r.http_phase.store(1, Ordering::Relaxed);
    }
    answer
}
#[cfg(target_os = "linux")]
pub(super) fn respond(args: &[Value]) -> Result<Value, &'static str> {
    if args.len() != 5 {
        return Err(arguments());
    }
    let r = resource(&args[0]).map_err(|_| arguments())?;
    let code = integer(&args[1], 200, 599).map_err(|_| arguments())?;
    let Value::Str(content_type) = args[2].deep_deref() else {
        return Err(arguments());
    };
    let Value::Array(values) = args[3].deep_deref() else {
        return Err(arguments());
    };
    if values.len() > 65536 {
        return Err(arguments());
    }
    let bytes = values
        .iter()
        .map(|v| integer(v, 0, 255).map(|n| n as u8).map_err(|_| arguments()))
        .collect::<Result<Vec<_>, _>>()?;
    let mut header = [0u8; 512];
    // SAFETY: codec only reads bounded input and writes at most header.len().
    let n = unsafe {
        lumen_http_server_response(
            code,
            content_type.as_ptr(),
            content_type.len(),
            bytes.len() as i32,
            header.as_mut_ptr(),
            header.len(),
        )
    };
    if n < 0 {
        return Err(error(-n));
    }
    let end = end_time(&args[4])?;
    let mut g = http_lock(&r, end)?;
    if g.is_none() {
        return Err("TCP_CERRADA");
    }
    let answer = (|| {
        if r.http_phase.load(Ordering::Relaxed) != 1 {
            return Err(error(12));
        }
        let stream = g.as_mut().expect("checked stream");
        for data in [&header[..n as usize], &bytes[..]] {
            let mut pos = 0;
            while pos < data.len() {
                if Instant::now() >= end {
                    return Err(error(10));
                }
                match stream.write(&data[pos..]) {
                    Ok(0) => return Err(error(11)),
                    Ok(n) => pos += n,
                    Err(e)
                        if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::Interrupted) =>
                    {
                        pause(end)?
                    }
                    Err(_) => return Err(error(11)),
                }
            }
        }
        Ok(Value::Bool(true))
    })();
    terminal(&r, &mut g);
    answer
}
#[cfg(not(target_os = "linux"))]
pub(super) fn read_request(_args: &[Value]) -> Result<Value, &'static str> {
    Err("HTTP_SERV_NO_SOPORTADO")
}
#[cfg(not(target_os = "linux"))]
pub(super) fn respond(_args: &[Value]) -> Result<Value, &'static str> {
    Err("HTTP_SERV_NO_SOPORTADO")
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;
    fn pair() -> (Value, TcpStream) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let peer = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        let (stream, _) = listener.accept().unwrap();
        stream.set_nonblocking(true).unwrap();
        (
            Value::Tcp(Arc::new(TcpResource {
                stream: Mutex::new(Some(stream)),
                http_phase: std::sync::atomic::AtomicU8::new(0),
            })),
            peer,
        )
    }
    #[test]
    fn binary_request_invalid_response_preserves_state_then_closes_alias() {
        let (value, mut peer) = pair();
        peer.write_all(b"POST /x HTTP/1.1\r\nHost: a\r\nContent-Length: 3\r\n\r\n\0\x80\xff")
            .unwrap();
        assert_eq!(
            read_request(&[value.clone(), Value::Int(0)]).unwrap_err(),
            arguments()
        );
        let request = read_request(&[value.clone(), Value::Int(1000)]).unwrap();
        let Value::Tuple(fields) = request else {
            panic!("tuple");
        };
        assert_eq!(fields[3].to_string(), "[0, 128, 255]");
        let mut args = vec![
            value.clone(),
            Value::Int(200),
            Value::str("x\r\nInjected: yes"),
            fields[3].clone(),
            Value::Int(1000),
        ];
        assert_eq!(respond(&args).unwrap_err(), arguments());
        args[2] = Value::str("application/octet-stream");
        assert_eq!(respond(&args).unwrap(), Value::Bool(true));
        peer.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
        let mut bytes = Vec::new();
        peer.read_to_end(&mut bytes).unwrap();
        assert_eq!(bytes,b"HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nContent-Length: 3\r\nConnection: close\r\n\r\n\0\x80\xff");
        assert_eq!(
            read_request(&[value, Value::Int(10)]).unwrap_err(),
            "TCP_CERRADA"
        );
    }
    #[test]
    fn real_read_lock_deadline_does_not_close_holder() {
        let (value, _peer) = pair();
        let shared = resource(&value).unwrap();
        let other = value.clone();
        let worker = std::thread::spawn(move || read_request(&[other, Value::Int(250)]));
        let end = Instant::now() + Duration::from_secs(2);
        let mut busy = false;
        while Instant::now() < end {
            match shared.stream.try_lock() {
                Err(TryLockError::WouldBlock) => {
                    busy = true;
                    break;
                }
                Ok(g) => drop(g),
                Err(_) => panic!("poisoned"),
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        assert!(busy);
        assert_eq!(
            close(std::slice::from_ref(&value)).unwrap_err(),
            "TCP_OCUPADA"
        );
        assert_eq!(
            read_request(&[value.clone(), Value::Int(20)]).unwrap_err(),
            error(10)
        );
        assert_eq!(worker.join().unwrap().unwrap_err(), error(10));
        assert!(shared.stream.lock().unwrap().is_none());
    }
    #[test]
    fn blocked_writer_total_deadline_closes_resource() {
        let (value, _peer) = pair();
        let shared = resource(&value).unwrap();
        {
            let mut g = shared.stream.lock().unwrap();
            let stream = g.as_mut().unwrap();
            socket2::SockRef::from(&*stream)
                .set_send_buffer_size(4096)
                .unwrap();
            let end = Instant::now() + Duration::from_secs(2);
            loop {
                assert!(Instant::now() < end);
                match stream.write(&[0; 65536]) {
                    Ok(_) => {}
                    Err(e) if e.kind() == ErrorKind::WouldBlock => break,
                    Err(e) => panic!("{e}"),
                }
            }
        }
        shared.http_phase.store(1, Ordering::Relaxed);
        let start = Instant::now();
        assert_eq!(
            respond(&[
                value,
                Value::Int(200),
                Value::str("x"),
                Value::arr(vec![Value::Int(1); 65536]),
                Value::Int(40)
            ])
            .unwrap_err(),
            error(10)
        );
        assert!(start.elapsed() < Duration::from_millis(500));
        assert!(shared.stream.lock().unwrap().is_none());
    }
}
