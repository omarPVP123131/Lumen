//! Unión léxica nativa: sin acceso a disco ni normalización de . y ...
fn separator(byte: u8, windows: bool) -> bool {
    byte == b'/' || (windows && byte == b'\\')
}
fn drive(bytes: &[u8]) -> bool {
    bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':'
}
fn device(bytes: &[u8]) -> bool {
    bytes.len() >= 4
        && separator(bytes[0], true)
        && separator(bytes[1], true)
        && matches!(bytes[2], b'?' | b'.')
        && separator(bytes[3], true)
}
fn windows_prefix(bytes: &[u8]) -> usize {
    if drive(bytes) {
        return 2;
    }
    if bytes.len() >= 2 && separator(bytes[0], true) && separator(bytes[1], true) {
        let mut pos = 2;
        for component in 0..2 {
            let start = pos;
            while pos < bytes.len() && !separator(bytes[pos], true) {
                pos += 1;
            }
            if start == pos {
                return 0;
            }
            if component == 0 {
                if pos == bytes.len() {
                    return 0;
                }
                pos += 1;
            }
        }
        return pos;
    }
    0
}

pub(crate) fn join(a: &str, b: &str, windows: bool) -> Result<String, &'static str> {
    if windows && (device(a.as_bytes()) || device(b.as_bytes())) {
        return Err("Rutas de dispositivo Windows no soportadas");
    }
    if b.is_empty() {
        return Ok(a.to_string());
    }
    if a.is_empty() {
        return Ok(b.to_string());
    }
    let ab = a.as_bytes();
    let bb = b.as_bytes();
    if !windows && bb[0] == b'/' {
        return Ok(b.to_string());
    }
    if windows && (drive(bb) || (bb.len() >= 2 && separator(bb[0], true) && separator(bb[1], true)))
    {
        return Ok(b.to_string());
    }
    if windows && separator(bb[0], true) {
        let prefix = windows_prefix(ab);
        return Ok(format!("{}{b}", &a[..prefix]));
    }
    let sep = if windows { '\\' } else { '/' };
    let extra = !separator(ab[ab.len() - 1], windows) && !(windows && ab.len() == 2 && drive(ab));
    Ok(if extra {
        format!("{a}{sep}{b}")
    } else {
        format!("{a}{b}")
    })
}

#[cfg(test)]
mod tests {
    use super::join;
    #[test]
    fn posix() {
        for (a, b, want) in [
            ("a", "b", "a/b"),
            ("a/", "b", "a/b"),
            ("a", "/b", "/b"),
            ("", "b", "b"),
            ("a", "", "a"),
            ("", "", ""),
            ("/", "b", "/b"),
            ("a", "../b", "a/../b"),
            ("café", "niño", "café/niño"),
            ("a\\", "b", "a\\/b"),
        ] {
            assert_eq!(join(a, b, false).unwrap(), want);
        }
    }
    #[test]
    fn windows() {
        for (a, b, want) in [
            ("a", "b", "a\\b"),
            ("a\\", "b", "a\\b"),
            ("C:\\a", "\\b", "C:\\b"),
            ("C:\\a", "D:\\b", "D:\\b"),
            ("C:", "b", "C:b"),
            ("C:\\a", "D:b", "D:b"),
            ("a", "/b", "/b"),
            ("\\\\srv\\share\\dir", "\\b", "\\\\srv\\share\\b"),
            ("a", "\\\\srv\\share\\b", "\\\\srv\\share\\b"),
            ("a/", "b", "a/b"),
        ] {
            assert_eq!(join(a, b, true).unwrap(), want);
        }
        assert!(join("\\\\?\\C:\\a", "b", true).is_err());
        assert!(join("a", "\\\\.\\COM1", true).is_err());
    }
}
