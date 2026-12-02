//! Opaque TCP resources. Numeric IPs only: no unbounded resolver in the deadline.
#[cfg(any(feature = "full", test))]
use crate::Value;
use std::fmt;
#[cfg(any(feature = "full", test))]
use std::io::{ErrorKind, Read, Write};
#[cfg(any(feature = "full", test))]
use std::net::{IpAddr, Shutdown, SocketAddr, TcpListener, TcpStream};
#[cfg(any(feature = "full", test))]
use std::sync::{Arc, Mutex, MutexGuard, TryLockError};
#[cfg(any(feature = "full", test))]
use std::time::{Duration, Instant};

pub struct TcpResource {
    #[cfg(any(feature = "full", test))]
    stream: Mutex<Option<TcpStream>>,
    #[cfg(any(feature = "full", test))]
    http_phase: std::sync::atomic::AtomicU8,
}
impl fmt::Debug for TcpResource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("<ConexionTCP>")
    }
}

pub struct TcpListenerResource {
    #[cfg(any(feature = "full", test))]
    listener: Mutex<Option<TcpListener>>,
}
impl fmt::Debug for TcpListenerResource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("<EscuchaTCP>")
    }
}
#[cfg(any(feature = "full", test))]
fn listener_resource(v: &Value) -> Result<Arc<TcpListenerResource>, &'static str> {
    match v.deep_deref() {
        Value::TcpListener(r) => Ok(r),
        _ => Err("TCP_ARGUMENTOS"),
    }
}
#[cfg(any(feature = "full", test))]
fn listener_open(args: &[Value]) -> Result<Value, &'static str> {
    if args.len() != 3 {
        return Err("TCP_ARGUMENTOS");
    }
    let Value::Str(ip) = args[0].deep_deref() else {
        return Err("TCP_ARGUMENTOS");
    };
    let port = integer(&args[1], 0, 65535)? as u16;
    let backlog = integer(&args[2], 1, 128)? as i32;
    let ip: IpAddr = ip.parse().map_err(|_| "TCP_DIRECCION")?;
    let socket = socket2::Socket::new(
        if ip.is_ipv4() {
            socket2::Domain::IPV4
        } else {
            socket2::Domain::IPV6
        },
        socket2::Type::STREAM,
        Some(socket2::Protocol::TCP),
    )
    .map_err(|_| "TCP_RECURSOS")?;
    if ip.is_ipv6() {
        socket.set_only_v6(true).map_err(|_| "TCP_RECURSOS")?;
    }
    socket.set_nonblocking(true).map_err(|_| "TCP_RECURSOS")?;
    socket
        .bind(&SocketAddr::new(ip, port).into())
        .map_err(|_| "TCP_ESCUCHA")?;
    socket.listen(backlog).map_err(|_| "TCP_ESCUCHA")?;
    Ok(Value::TcpListener(Arc::new(TcpListenerResource {
        listener: Mutex::new(Some(socket.into())),
    })))
}
#[cfg(any(feature = "full", test))]
fn listener_port(args: &[Value]) -> Result<Value, &'static str> {
    if args.len() != 1 {
        return Err("TCP_ARGUMENTOS");
    }
    let r = listener_resource(&args[0])?;
    let guard = match r.listener.try_lock() {
        Ok(g) => g,
        Err(TryLockError::WouldBlock) => return Err("TCP_OCUPADA"),
        Err(_) => return Err("TCP_RECURSOS"),
    };
    let listener = guard.as_ref().ok_or("TCP_CERRADA")?;
    Ok(Value::Int(
        listener.local_addr().map_err(|_| "TCP_IO")?.port().into(),
    ))
}
#[cfg(any(feature = "full", test))]
fn listener_accept(args: &[Value]) -> Result<Value, &'static str> {
    if args.len() != 2 {
        return Err("TCP_ARGUMENTOS");
    }
    let r = listener_resource(&args[0])?;
    let end = deadline(&args[1])?;
    let guard = loop {
        if Instant::now() >= end {
            return Err("TCP_PLAZO");
        }
        match r.listener.try_lock() {
            Ok(g) => break g,
            Err(TryLockError::WouldBlock) => wait(end)?,
            Err(_) => return Err("TCP_RECURSOS"),
        }
    };
    let listener = guard.as_ref().ok_or("TCP_CERRADA")?;
    loop {
        if Instant::now() >= end {
            return Err("TCP_PLAZO");
        }
        match listener.accept() {
            Ok((stream, _)) => {
                stream.set_nonblocking(true).map_err(|_| "TCP_RECURSOS")?;
                return Ok(Value::Tcp(Arc::new(TcpResource {
                    stream: Mutex::new(Some(stream)),
                    http_phase: std::sync::atomic::AtomicU8::new(0),
                })));
            }
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::Interrupted) => {
                wait(end)?
            }
            Err(_) => return Err("TCP_IO"),
        }
    }
}
#[cfg(any(feature = "full", test))]
fn listener_close(args: &[Value]) -> Result<Value, &'static str> {
    if args.len() != 1 {
        return Err("TCP_ARGUMENTOS");
    }
    let r = listener_resource(&args[0])?;
    let mut guard = match r.listener.try_lock() {
        Ok(g) => g,
        Err(TryLockError::WouldBlock) => return Err("TCP_OCUPADA"),
        Err(_) => return Err("TCP_RECURSOS"),
    };
    guard.take();
    Ok(Value::Bool(true))
}

#[cfg(any(feature = "full", test))]
fn integer(v: &Value, min: i64, max: i64) -> Result<i64, &'static str> {
    match v.deep_deref() {
        Value::Int(n) if (min..=max).contains(&n) => Ok(n),
        _ => Err("TCP_ARGUMENTOS"),
    }
}
#[cfg(any(feature = "full", test))]
fn deadline(v: &Value) -> Result<Instant, &'static str> {
    Ok(Instant::now() + Duration::from_millis(integer(v, 1, 300_000)? as u64))
}
#[cfg(any(feature = "full", test))]
fn wait(end: Instant) -> Result<(), &'static str> {
    let left = end
        .checked_duration_since(Instant::now())
        .ok_or("TCP_PLAZO")?;
    std::thread::sleep(left.min(Duration::from_millis(1)));
    if Instant::now() >= end {
        return Err("TCP_PLAZO");
    }
    Ok(())
}
#[cfg(any(feature = "full", test))]
fn lock(r: &TcpResource, end: Instant) -> Result<MutexGuard<'_, Option<TcpStream>>, &'static str> {
    loop {
        if Instant::now() >= end {
            return Err("TCP_PLAZO");
        }
        match r.stream.try_lock() {
            Ok(g) => return Ok(g),
            Err(TryLockError::WouldBlock) => wait(end)?,
            Err(TryLockError::Poisoned(_)) => return Err("TCP_RECURSOS"),
        }
    }
}
#[cfg(any(feature = "full", test))]
fn resource(v: &Value) -> Result<Arc<TcpResource>, &'static str> {
    match v.deep_deref() {
        Value::Tcp(r) => Ok(r),
        _ => Err("TCP_ARGUMENTOS"),
    }
}
#[cfg(any(feature = "full", test))]
fn connect(args: &[Value]) -> Result<Value, &'static str> {
    if args.len() != 3 {
        return Err("TCP_ARGUMENTOS");
    }
    let Value::Str(ip) = args[0].deep_deref() else {
        return Err("TCP_ARGUMENTOS");
    };
    let port = integer(&args[1], 1, 65535)? as u16;
    // Parse strictly: no DNS, whitespace, NUL, zone IDs or bracket syntax.
    let end = deadline(&args[2])?;
    let ip: IpAddr = ip.parse().map_err(|_| "TCP_DIRECCION")?;
    let stream = TcpStream::connect_timeout(
        &SocketAddr::new(ip, port),
        end.saturating_duration_since(Instant::now()),
    )
    .map_err(|e| {
        if e.kind() == ErrorKind::TimedOut {
            "TCP_PLAZO"
        } else {
            "TCP_CONEXION"
        }
    })?;
    stream.set_nonblocking(true).map_err(|_| "TCP_RECURSOS")?;
    Ok(Value::Tcp(Arc::new(TcpResource {
        stream: Mutex::new(Some(stream)),
        http_phase: std::sync::atomic::AtomicU8::new(0),
    })))
}
#[cfg(any(feature = "full", test))]
fn send(args: &[Value]) -> Result<Value, &'static str> {
    if args.len() != 3 {
        return Err("TCP_ARGUMENTOS");
    }
    let r = resource(&args[0])?;
    let Value::Array(values) = args[1].deep_deref() else {
        return Err("TCP_ARGUMENTOS");
    };
    if values.len() > 65536 {
        return Err("TCP_ARGUMENTOS");
    }
    let bytes = values
        .iter()
        .map(|v| integer(v, 0, 255).map(|v| v as u8))
        .collect::<Result<Vec<_>, _>>()?;
    let end = deadline(&args[2])?;
    let mut guard = lock(&r, end)?;
    let stream = guard.as_mut().ok_or("TCP_CERRADA")?;
    if bytes.is_empty() {
        return Ok(Value::Int(0));
    }
    loop {
        if Instant::now() >= end {
            return Err("TCP_PLAZO");
        }
        match stream.write(&bytes) {
            Ok(0) => return Err("TCP_IO"),
            Ok(n) => return Ok(Value::Int(n as i64)),
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::Interrupted) => {
                wait(end)?
            }
            Err(_) => return Err("TCP_IO"),
        }
    }
}
#[cfg(any(feature = "full", test))]
fn receive(args: &[Value]) -> Result<Value, &'static str> {
    if args.len() != 3 {
        return Err("TCP_ARGUMENTOS");
    }
    let r = resource(&args[0])?;
    let size = integer(&args[1], 1, 65536)? as usize;
    let end = deadline(&args[2])?;
    let mut guard = lock(&r, end)?;
    let stream = guard.as_mut().ok_or("TCP_CERRADA")?;
    let mut bytes = vec![0; size];
    loop {
        if Instant::now() >= end {
            return Err("TCP_PLAZO");
        }
        match stream.read(&mut bytes) {
            Ok(n) => {
                return Ok(Value::arr(
                    bytes[..n]
                        .iter()
                        .map(|b| Value::Int(i64::from(*b)))
                        .collect(),
                ))
            }
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::Interrupted) => {
                wait(end)?
            }
            Err(_) => return Err("TCP_IO"),
        }
    }
}
#[cfg(any(feature = "full", test))]
fn close(args: &[Value]) -> Result<Value, &'static str> {
    if args.len() != 1 {
        return Err("TCP_ARGUMENTOS");
    }
    let r = resource(&args[0])?;
    let mut g = match r.stream.try_lock() {
        Ok(g) => g,
        Err(TryLockError::WouldBlock) => return Err("TCP_OCUPADA"),
        Err(TryLockError::Poisoned(_)) => return Err("TCP_RECURSOS"),
    };
    if let Some(s) = g.take() {
        let _ = s.shutdown(Shutdown::Both);
    }
    Ok(Value::Bool(true))
}

#[cfg(any(feature = "full", test))]
pub(crate) fn call(name: &str, args: &[Value]) -> Value {
    let answer = match name {
        "__http_servidor_leer" | "__http_server_read_request" => http_server::read_request(args),
        "__http_servidor_responder" | "__http_server_respond" => http_server::respond(args),
        "__tcp_crear_escucha" | "__tcp_listener_open" => listener_open(args),
        "__tcp_puerto_local" | "__tcp_listener_port" => listener_port(args),
        "__tcp_aceptar_conexion" | "__tcp_listener_accept" => listener_accept(args),
        "__tcp_cerrar_escucha" | "__tcp_listener_close" => listener_close(args),
        "__tcp_abrir" | "__tcp_open" => connect(args),
        "__tcp_enviar_bytes" | "__tcp_send_bytes" => send(args),
        "__tcp_recibir_bytes" | "__tcp_receive_bytes" => receive(args),
        "__tcp_cerrar" | "__tcp_close" => close(args),
        _ => Err("TCP_ARGUMENTOS"),
    };
    match answer {
        Ok(v) => Value::Exito(Box::new(v)),
        Err(e) => Value::Error(Box::new(Value::str(e))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn listener_identity_bind_accept_and_lifetime() {
        let value =
            listener_open(&[Value::str("127.0.0.1"), Value::Int(0), Value::Int(16)]).unwrap();
        let Value::Int(port) = listener_port(std::slice::from_ref(&value)).unwrap() else {
            panic!("port");
        };
        assert!(port > 0);
        assert_eq!(
            listener_open(&[Value::str("127.0.0.1"), Value::Int(port), Value::Int(16)])
                .unwrap_err(),
            "TCP_ESCUCHA"
        );
        assert_eq!(
            close(std::slice::from_ref(&value)).unwrap_err(),
            "TCP_ARGUMENTOS"
        );
        let mut peer = TcpStream::connect(("127.0.0.1", port as u16)).unwrap();
        let connection = listener_accept(&[value.clone(), Value::Int(1000)]).unwrap();
        assert_eq!(connection.to_string(), "<ConexionTCP>");
        assert_eq!(
            listener_close(std::slice::from_ref(&value)).unwrap(),
            Value::Bool(true)
        );
        assert_eq!(
            listener_port(std::slice::from_ref(&value)).unwrap_err(),
            "TCP_CERRADA"
        );
        peer.write_all(&[0, 128, 255]).unwrap();
        assert_eq!(
            receive(&[connection.clone(), Value::Int(3), Value::Int(1000)]).unwrap(),
            Value::arr(vec![Value::Int(0), Value::Int(128), Value::Int(255)])
        );
        assert_eq!(
            listener_close(std::slice::from_ref(&connection)).unwrap_err(),
            "TCP_ARGUMENTOS"
        );
        close(&[connection]).unwrap();
        // Dropping one alias does not release the port, dropping the last does.
        let value =
            listener_open(&[Value::str("127.0.0.1"), Value::Int(0), Value::Int(1)]).unwrap();
        let Value::Int(port) = listener_port(std::slice::from_ref(&value)).unwrap() else {
            panic!("port");
        };
        let alias = value.clone();
        drop(value);
        assert!(TcpListener::bind(("127.0.0.1", port as u16)).is_err());
        drop(alias);
        assert!(TcpListener::bind(("127.0.0.1", port as u16)).is_ok());
    }
    #[test]
    fn listener_real_contention() {
        let value =
            listener_open(&[Value::str("127.0.0.1"), Value::Int(0), Value::Int(16)]).unwrap();
        let shared = listener_resource(&value).unwrap();
        let other = value.clone();
        let worker = std::thread::spawn(move || listener_accept(&[other, Value::Int(1000)]));
        let end = Instant::now() + Duration::from_secs(2);
        let mut busy = false;
        while Instant::now() < end {
            match shared.listener.try_lock() {
                Err(TryLockError::WouldBlock) => {
                    busy = true;
                    break;
                }
                Ok(guard) => drop(guard),
                Err(_) => panic!("poisoned listener mutex"),
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        assert!(busy);
        assert_eq!(
            listener_close(std::slice::from_ref(&value)).unwrap_err(),
            "TCP_OCUPADA"
        );
        assert_eq!(
            listener_port(std::slice::from_ref(&value)).unwrap_err(),
            "TCP_OCUPADA"
        );
        let start = Instant::now();
        assert_eq!(
            listener_accept(&[value.clone(), Value::Int(20)]).unwrap_err(),
            "TCP_PLAZO"
        );
        assert!(start.elapsed() < Duration::from_millis(500));
        assert_eq!(worker.join().unwrap().unwrap_err(), "TCP_PLAZO");
        listener_close(&[value]).unwrap();
    }

    #[test]
    fn strict_arguments_never_create_a_resource() {
        for args in [
            vec![],
            vec![Value::str("localhost"), Value::Int(9), Value::Int(1)],
            vec![Value::str("127.0.0.1"), Value::Float(9.0), Value::Int(1)],
            vec![Value::str("127.0.0.1"), Value::Int(9), Value::Int(0)],
        ] {
            assert!(matches!(call("__tcp_open", &args), Value::Error(_)));
        }
        assert_eq!(
            call("__tcp_close", &[Value::Int(0)]).to_string(),
            "error(TCP_ARGUMENTOS)"
        );
    }
    #[test]
    fn real_worker_contention_respects_deadlines_and_busy_close() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let value = connect(&[
            Value::str("127.0.0.1"),
            Value::Int(listener.local_addr().unwrap().port().into()),
            Value::Int(1000),
        ])
        .unwrap();
        let (_peer, _) = listener.accept().unwrap();
        let shared = resource(&value).unwrap();
        let other = value.clone();
        let worker = std::thread::spawn(move || receive(&[other, Value::Int(1), Value::Int(1000)]));
        let end = Instant::now() + Duration::from_secs(2);
        let mut busy = false;
        while Instant::now() < end {
            match shared.stream.try_lock() {
                Err(TryLockError::WouldBlock) => {
                    busy = true;
                    break;
                }
                Ok(guard) => drop(guard),
                Err(_) => panic!("poisoned TCP mutex"),
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        assert!(busy, "worker never acquired the operation lock");
        assert_eq!(
            close(std::slice::from_ref(&value)).unwrap_err(),
            "TCP_OCUPADA"
        );
        let start = Instant::now();
        assert_eq!(
            receive(&[value.clone(), Value::Int(1), Value::Int(20)]).unwrap_err(),
            "TCP_PLAZO"
        );
        assert!(start.elapsed() < Duration::from_millis(500));
        assert_eq!(worker.join().unwrap().unwrap_err(), "TCP_PLAZO");
        assert_eq!(
            close(std::slice::from_ref(&value)).unwrap(),
            Value::Bool(true)
        );
    }

    #[test]
    fn alias_and_automatic_drop_close_the_stream() {
        use std::net::TcpListener;
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let value = connect(&[
            Value::str("127.0.0.1"),
            Value::Int(port.into()),
            Value::Int(1000),
        ])
        .unwrap();
        let (mut peer, _) = listener.accept().unwrap();
        peer.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
        let alias = value.clone();
        drop(value);
        assert_eq!(alias.to_string(), "<ConexionTCP>");
        drop(alias);
        let mut b = [0; 1];
        assert_eq!(peer.read(&mut b).unwrap(), 0);
    }
}

#[cfg(any(feature = "full", test))]
#[path = "http_server.rs"]
mod http_server;
