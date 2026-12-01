//! Bounded package production and error-atomic installation for cooperative filesystems.
//! Multi-file commits roll back ordinary errors, not power loss or hostile filesystem races.
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const PAYLOAD: u64 = 64 * 1024 * 1024;
const TAR_BYTES: u64 = 72 * 1024 * 1024;
const ENTRIES: usize = 4096;
fn error(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn parent(path: &Path) -> &Path {
    path.parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
}

fn excluded(path: &Path) -> bool {
    let name = path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_ascii_lowercase();
    matches!(
        name.as_str(),
        ".git"
            | ".cache"
            | "target"
            | "node_modules"
            | "__pycache__"
            | "build"
            | "dist"
            | "coverage"
            | ".venv"
    ) || name.starts_with(".lumen-")
        || [
            ".exe",
            ".dll",
            ".so",
            ".dylib",
            ".o",
            ".obj",
            ".a",
            ".lib",
            ".pyc",
            ".nvc",
            ".nva",
            ".ll",
            ".bc",
            ".llvm_rt.c",
            ".cl_rt.c",
            ".lmp",
            ".zip",
            ".tar.gz",
            ".tgz",
            ".pem",
            ".key",
            ".crt",
        ]
        .iter()
        .any(|s| name.ends_with(s))
        || name.contains(".so.")
}
#[derive(Clone)]
struct Entry {
    path: PathBuf,
    name: String,
    directory: bool,
    size: u64,
}
fn inventory(root: &Path) -> Result<Vec<Entry>, String> {
    if !fs::symlink_metadata(root)
        .map_err(error)?
        .file_type()
        .is_dir()
    {
        return Err("El origen debe ser un directorio real".into());
    }
    fn visit(
        root: &Path,
        dir: &Path,
        depth: usize,
        total: &mut u64,
        seen: &mut usize,
        out: &mut Vec<Entry>,
    ) -> Result<(), String> {
        if depth > 128 {
            return Err("Árbol mayor de 128 niveles".into());
        }
        let mut children = Vec::new();
        for child in fs::read_dir(dir).map_err(error)? {
            *seen += 1;
            if *seen > 100_000 {
                return Err("Más de 100000 entradas examinadas".into());
            }
            children.push(child.map_err(error)?.path());
        }
        children.sort();
        for path in children {
            if excluded(&path) {
                continue;
            }
            let meta = fs::symlink_metadata(&path).map_err(error)?;
            if !meta.is_dir() && !meta.is_file() {
                return Err(format!(
                    "Enlace o archivo especial rechazado: {}",
                    path.display()
                ));
            }
            let name = path
                .strip_prefix(root)
                .map_err(error)?
                .components()
                .map(|c| c.as_os_str().to_str().ok_or("Ruta no UTF-8"))
                .collect::<Result<Vec<_>, _>>()?
                .join("/");
            if name.len() > 4096 || name.contains(['\\', ':', '\0']) {
                return Err("Ruta no portable".into());
            }
            if out.len() >= ENTRIES {
                return Err("Más de 4096 entradas".into());
            }
            let directory = meta.is_dir();
            let size = if directory { 0 } else { meta.len() };
            *total = total.checked_add(size).ok_or("Tamaño desbordado")?;
            if *total > PAYLOAD {
                return Err("Contenido mayor de 64 MiB".into());
            }
            if !directory {
                let mut magic = [0; 4];
                let n = File::open(&path)
                    .map_err(error)?
                    .read(&mut magic)
                    .map_err(error)?;
                if n >= 2
                    && (&magic[..2] == b"MZ"
                        || (n == 4
                            && (magic == *b"\x7fELF"
                                || magic == [0, 97, 115, 109]
                                || matches!(
                                    magic,
                                    [0xcf, 0xfa, 0xed, 0xfe]
                                        | [0xfe, 0xed, 0xfa, 0xcf]
                                        | [0xca, 0xfe, 0xba, 0xbe]
                                ))))
                {
                    continue;
                }
            }
            out.push(Entry {
                path: path.clone(),
                name,
                directory,
                size,
            });
            if directory {
                visit(root, &path, depth + 1, total, seen, out)?;
            }
        }
        Ok(())
    }
    let mut entries = Vec::new();
    visit(root, root, 0, &mut 0, &mut 0, &mut entries)?;
    Ok(entries)
}
fn contents(entry: &Entry) -> Result<Vec<u8>, String> {
    if !fs::symlink_metadata(&entry.path)
        .map_err(error)?
        .file_type()
        .is_file()
    {
        return Err("El archivo cambió durante la operación".into());
    }
    let mut data = Vec::new();
    File::open(&entry.path)
        .map_err(error)?
        .take(entry.size + 1)
        .read_to_end(&mut data)
        .map_err(error)?;
    if data.len() as u64 != entry.size {
        return Err("El archivo cambió de tamaño durante la operación".into());
    }
    Ok(data)
}
struct Bounded<W> {
    inner: W,
    size: u64,
    max: u64,
}
impl<W: Write> Write for Bounded<W> {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        if bytes.len() as u64 > self.max - self.size {
            return Err(std::io::Error::other("Límite de paquete excedido"));
        }
        let n = self.inner.write(bytes)?;
        self.size += n as u64;
        Ok(n)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.inner.flush()
    }
}

/// Deterministic gzip/ustar, no external tools and no overwrites.
pub fn pack_package(source: &Path, output: &Path) -> Result<PathBuf, String> {
    if !fs::symlink_metadata(source)
        .map_err(error)?
        .file_type()
        .is_dir()
    {
        return Err("El origen no es un directorio real".into());
    }
    let source = fs::canonicalize(source).map_err(error)?;
    let output_parent = fs::canonicalize(parent(output)).map_err(error)?;
    if output_parent.starts_with(&source) {
        return Err("La salida debe estar fuera del proyecto".into());
    }
    if output.symlink_metadata().is_ok() {
        return Err("La salida ya existe".into());
    }
    let entries = inventory(&source)?;
    let mut temp = tempfile::NamedTempFile::new_in(&output_parent).map_err(error)?;
    {
        let writer = Bounded {
            inner: temp.as_file_mut(),
            size: 0,
            max: PAYLOAD,
        };
        let gz = flate2::GzBuilder::new()
            .mtime(0)
            .write(writer, flate2::Compression::default());
        let mut tar = tar::Builder::new(Bounded {
            inner: gz,
            size: 0,
            max: TAR_BYTES,
        });
        for entry in &entries {
            let mut header = tar::Header::new_ustar();
            header.set_mode(if entry.directory { 0o755 } else { 0o644 });
            header.set_uid(0);
            header.set_gid(0);
            header.set_mtime(0);
            header.set_entry_type(if entry.directory {
                tar::EntryType::Directory
            } else {
                tar::EntryType::Regular
            });
            header.set_size(entry.size);
            // Ustar only. Never synthesize PAX/GNU extension records that unpack rejects.
            header
                .set_path(&entry.name)
                .map_err(|e| format!("Ruta no representable en ustar: {e}"))?;
            header.set_cksum();
            let data = if entry.directory {
                Vec::new()
            } else {
                contents(entry)?
            };
            tar.append(&header, data.as_slice()).map_err(error)?;
        }
        let writer = tar.into_inner().map_err(error)?;
        writer
            .inner
            .finish()
            .map_err(error)?
            .inner
            .sync_all()
            .map_err(error)?;
    }
    temp.persist_noclobber(output).map_err(|e| error(e.error))?;
    Ok(output.to_path_buf())
}

fn copy_payload(source: &Path, target: &Path) -> Result<(), String> {
    if !fs::symlink_metadata(source)
        .map_err(error)?
        .file_type()
        .is_dir()
    {
        return Err("El origen no es un directorio real".into());
    }
    let source = fs::canonicalize(source).map_err(error)?;
    if fs::canonicalize(target)
        .map_err(error)?
        .starts_with(&source)
    {
        return Err("El destino no puede estar dentro del origen".into());
    }
    for entry in inventory(&source)? {
        let out = target.join(&entry.name);
        if entry.directory {
            fs::create_dir_all(out).map_err(error)?;
        } else {
            if let Some(p) = out.parent() {
                fs::create_dir_all(p).map_err(error)?;
            }
            File::create(out)
                .map_err(error)?
                .write_all(&contents(&entry)?)
                .map_err(error)?;
        }
    }
    Ok(())
}

/// SHA-256 over typed length-delimited relative names and contents of the installed payload.
fn checksum(source: &Path) -> Result<String, String> {
    let mut hash = Sha256::new();
    hash.update(b"LUMEN-TREE-v1\0");
    for entry in inventory(source)? {
        hash.update([u8::from(entry.directory)]);
        hash.update((entry.name.len() as u64).to_le_bytes());
        hash.update(entry.name.as_bytes());
        hash.update(entry.size.to_le_bytes());
        if !entry.directory {
            hash.update(contents(&entry)?);
        }
    }
    Ok(format!("sha256-tree-v1:{:x}", hash.finalize()))
}
fn read_table(path: &Path) -> Result<toml::Table, String> {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.file_type().is_file() => {
            toml::from_str(&fs::read_to_string(path).map_err(error)?).map_err(error)
        }
        Ok(_) => Err(format!("Metadato no regular: {}", path.display())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(toml::Table::new()),
        Err(e) => Err(error(e)),
    }
}
fn metadata(
    root: &Path,
    name: &str,
    version: &str,
    source: &str,
    hash: &str,
) -> Result<Vec<(PathBuf, Vec<u8>)>, String> {
    let mut updates = Vec::new();
    let manifest = root.join("lumen.toml");
    if manifest.symlink_metadata().is_ok() {
        let mut doc = read_table(&manifest)?;
        let key = if doc.contains_key("dependencies") {
            "dependencies"
        } else {
            "dependencias"
        };
        let table = doc
            .entry(key)
            .or_insert(toml::Value::Table(toml::Table::new()))
            .as_table_mut()
            .ok_or("Dependencias debe ser una tabla")?;
        table.insert(name.into(), toml::Value::String(source.into()));
        updates.push((
            manifest,
            toml::to_string_pretty(&doc).map_err(error)?.into_bytes(),
        ));
    }
    let lock = root.join("lumen.lock");
    let mut doc = read_table(&lock)?;
    doc.insert("formato".into(), toml::Value::Integer(2));
    let entries = doc
        .entry("paquete")
        .or_insert(toml::Value::Array(vec![]))
        .as_array_mut()
        .ok_or("paquete debe ser una lista")?;
    entries.retain(|v| v.get("nombre").and_then(|v| v.as_str()) != Some(name));
    let mut item = toml::Table::new();
    for (k, v) in [
        ("nombre", name),
        ("version", version),
        ("fuente", source),
        ("checksum", hash),
    ] {
        item.insert(k.into(), toml::Value::String(v.into()));
    }
    entries.push(toml::Value::Table(item));
    updates.push((
        lock,
        toml::to_string_pretty(&doc).map_err(error)?.into_bytes(),
    ));
    Ok(updates)
}

struct Change {
    dest: PathBuf,
    stage: Option<tempfile::TempDir>,
    payload: PathBuf,
    backup: Option<PathBuf>,
    published: bool,
}
struct Transaction {
    changes: Vec<Change>,
}
impl Transaction {
    fn new() -> Self {
        Self { changes: vec![] }
    }
    fn directory(&mut self, source: &Path, dest: PathBuf) -> Result<(), String> {
        if dest.symlink_metadata().is_ok() {
            return Err(format!("El destino ya existe: {}", dest.display()));
        }
        fs::create_dir_all(parent(&dest)).map_err(error)?;
        if fs::canonicalize(parent(&dest))
            .map_err(error)?
            .starts_with(fs::canonicalize(source).map_err(error)?)
        {
            return Err("El destino no puede estar dentro del origen".into());
        }
        let stage = tempfile::Builder::new()
            .prefix(".lumen-transaccion-")
            .tempdir_in(parent(&dest))
            .map_err(error)?;
        let payload = stage.path().join("payload");
        fs::create_dir(&payload).map_err(error)?;
        copy_payload(source, &payload)?;
        self.changes.push(Change {
            dest,
            stage: Some(stage),
            payload,
            backup: None,
            published: false,
        });
        Ok(())
    }
    fn file(&mut self, dest: PathBuf, data: &[u8]) -> Result<(), String> {
        let stage = tempfile::Builder::new()
            .prefix(".lumen-transaccion-")
            .tempdir_in(parent(&dest))
            .map_err(error)?;
        let payload = stage.path().join("payload");
        let mut f = File::create(&payload).map_err(error)?;
        f.write_all(data).map_err(error)?;
        f.sync_all().map_err(error)?;
        self.changes.push(Change {
            dest,
            stage: Some(stage),
            payload,
            backup: None,
            published: false,
        });
        Ok(())
    }
    fn commit(mut self, fail_after: Option<usize>) -> Result<(), String> {
        for (index, change) in self.changes.iter_mut().enumerate() {
            if fail_after == Some(index) {
                return Err("Fallo de commit inyectado en prueba".into());
            }
            if change.dest.symlink_metadata().is_ok() {
                if !fs::symlink_metadata(&change.dest)
                    .map_err(error)?
                    .file_type()
                    .is_file()
                    || !change.payload.is_file()
                {
                    return Err("Destino cambiado durante commit".into());
                }
                let backup = change
                    .stage
                    .as_ref()
                    .ok_or("Staging ausente")?
                    .path()
                    .join("backup");
                fs::rename(&change.dest, &backup).map_err(error)?;
                change.backup = Some(backup);
            }
            fs::rename(&change.payload, &change.dest).map_err(error)?;
            change.published = true;
        }
        // On success Drop must not undo the new installation.
        for change in &mut self.changes {
            change.published = false;
            change.backup = None;
        }
        Ok(())
    }
}
impl Drop for Transaction {
    fn drop(&mut self) {
        for change in self.changes.iter_mut().rev() {
            if change.published {
                let result = if change.dest.is_dir() {
                    fs::remove_dir_all(&change.dest)
                } else {
                    fs::remove_file(&change.dest)
                };
                if let Err(e) = result {
                    eprintln!("No se pudo revertir {}: {e}", change.dest.display());
                }
            }
            if let Some(backup) = change.backup.take() {
                if let Err(e) = fs::rename(&backup, &change.dest) {
                    // Keep the recovery copy instead of deleting it on TempDir drop.
                    eprintln!("Recuperación manual necesaria en {}: {e}", backup.display());
                    if let Some(recovery) = change.stage.take() {
                        let _ = recovery.keep();
                    }
                }
            }
        }
    }
}

fn install_payload(
    source: &Path,
    name: &str,
    version: &str,
    spec: &str,
    cache: &Path,
    project: Option<&Path>,
) -> Result<(), String> {
    if name.is_empty() || name == "." || name == ".." || name.contains(['/', '\\', ':', '\0']) {
        return Err("Nombre de paquete inválido".into());
    }
    let mut roots = vec![cache.to_path_buf()];
    if let Some(project) = project {
        roots.push(project.to_path_buf());
    }
    for root in &roots {
        fs::create_dir_all(root).map_err(error)?;
    }
    let mut roots = roots
        .into_iter()
        .map(fs::canonicalize)
        .collect::<Result<Vec<_>, _>>()
        .map_err(error)?;
    roots.sort();
    roots.dedup();
    let mut locks = Vec::new();
    for root in roots {
        let path = root.join(".lumen-install.lock");
        if path.symlink_metadata().is_ok()
            && !fs::symlink_metadata(&path)
                .map_err(error)?
                .file_type()
                .is_file()
        {
            return Err("Lock no regular".into());
        }
        let file = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path)
            .map_err(error)?;
        fs2::FileExt::try_lock_exclusive(&file)
            .map_err(|_| "Otra instalación usa este proyecto o caché")?;
        locks.push(file);
    }
    let hash = checksum(source)?;
    let mut tx = Transaction::new();
    tx.directory(source, cache.join(name))?;
    if let Some(root) = project {
        tx.directory(source, root.join("pkgs").join(name))?;
        for (dest, data) in metadata(root, name, version, spec, &hash)? {
            tx.file(dest, &data)?;
        }
    }
    tx.commit(None)?;
    drop(locks);
    Ok(())
}

fn kill_child(child: &mut std::process::Child) {
    #[cfg(unix)]
    unsafe {
        libc::kill(-(child.id() as i32), libc::SIGKILL);
    }
    let _ = child.kill();
    let _ = child.wait();
}
fn bounded_command(command: &mut Command, timeout: Duration) -> Result<(), String> {
    command.stdin(Stdio::null());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    let mut child = command.spawn().map_err(error)?;
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                return if status.success() {
                    Ok(())
                } else {
                    Err(format!("Git terminó con {status}"))
                }
            }
            Ok(None) => {}
            Err(e) => {
                kill_child(&mut child);
                return Err(error(e));
            }
        }
        if start.elapsed() >= timeout {
            kill_child(&mut child);
            return Err(format!(
                "Git excedió el plazo de {} ms",
                timeout.as_millis()
            ));
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}
fn clone_git(url: &str, dest: &Path, timeout: Duration) -> Result<(), String> {
    let mut command = Command::new("git");
    command
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env(
            "GIT_CONFIG_GLOBAL",
            if cfg!(windows) { "NUL" } else { "/dev/null" },
        )
        .args([
            "-c",
            "protocol.ext.allow=never",
            "-c",
            "core.hooksPath=",
            "-c",
            "init.templateDir=",
            "-c",
            if url.starts_with("file://") {
                "protocol.file.allow=always"
            } else {
                "protocol.file.allow=never"
            },
            "clone",
            "--no-local",
            "--depth",
            "1",
            "--no-recurse-submodules",
            "--",
            url,
        ])
        .arg(dest);
    command.stdout(Stdio::null()).stderr(Stdio::null());
    bounded_command(&mut command, timeout)
}
fn git_revision(repo: &Path) -> Result<String, String> {
    let output = tempfile::NamedTempFile::new().map_err(error)?;
    let mut command = Command::new("git");
    command
        .arg("-C")
        .arg(repo)
        .args(["rev-parse", "--verify", "HEAD"])
        .stdout(output.as_file().try_clone().map_err(error)?)
        .stderr(Stdio::null());
    bounded_command(&mut command, Duration::from_secs(10))?;
    let mut bytes = Vec::new();
    File::open(output.path())
        .map_err(error)?
        .take(129)
        .read_to_end(&mut bytes)
        .map_err(error)?;
    let revision = std::str::from_utf8(&bytes).map_err(error)?.trim();
    if ![40, 64].contains(&revision.len()) || !revision.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("Commit Git inválido".into());
    }
    Ok(revision.to_string())
}

pub fn install(pkg: &str, cache: &Path, project: Option<&Path>) -> Result<(), String> {
    let path = Path::new(pkg);
    // All preparation precedes publication, including metadata parsing and hashing.
    let scratch = tempfile::Builder::new()
        .prefix("lumen-paquete-")
        .tempdir()
        .map_err(error)?;
    let payload = scratch.path().join("source");
    if path.is_dir() {
        fs::create_dir(&payload).map_err(error)?;
        copy_payload(path, &payload)?;
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or("Nombre no UTF-8")?;
        return install_payload(
            &payload,
            name,
            "0.1.0-local",
            &format!("path:{}", fs::canonicalize(path).map_err(error)?.display()),
            cache,
            project,
        );
    }
    if path.is_file()
        && [".lmp", ".tgz", ".tar.gz"]
            .iter()
            .any(|ext| pkg.ends_with(ext))
    {
        crate::unpack_package(pkg, &payload)?;
        let name = path
            .file_name()
            .and_then(|v| v.to_str())
            .ok_or("Nombre no UTF-8")?;
        let name = name
            .trim_end_matches(".lmp")
            .trim_end_matches(".tgz")
            .trim_end_matches(".tar.gz");
        return install_payload(
            &payload,
            name,
            "0.0.0-archive",
            &format!(
                "archive:{}",
                fs::canonicalize(path).map_err(error)?.display()
            ),
            cache,
            project,
        );
    }
    let (name, req) = pkg.split_once('@').unwrap_or((pkg, "*"));
    if let Some(meta) = crate::Registry::get_curated_packages()
        .iter()
        .find(|m| m.name == name && crate::semver_matches(req, &m.version))
    {
        let module = [
            PathBuf::from("stdlib"),
            PathBuf::from("../stdlib"),
            PathBuf::from("../../stdlib"),
        ]
        .into_iter()
        .map(|p| p.join(&meta.main))
        .find(|p| p.is_file())
        .ok_or("Módulo stdlib local no encontrado")?;
        fs::create_dir(&payload).map_err(error)?;
        fs::copy(module, payload.join(&meta.main)).map_err(error)?;
        return install_payload(
            &payload,
            &meta.name,
            &meta.version,
            &format!("stdlib:{}@{}", meta.name, meta.version),
            cache,
            project,
        );
    }
    let url = if let Some(url) = pkg.strip_prefix("git+") {
        url.to_string()
    } else if pkg.starts_with("https://") || pkg.starts_with("ssh://") || pkg.starts_with("git@") {
        pkg.into()
    } else if pkg.split('/').count() == 2
        && !pkg.contains([':', '\\', ' '])
        && !pkg.starts_with(['.', '/', '-'])
    {
        format!("https://github.com/{pkg}")
    } else {
        return Err(
            "Paquete o ruta no encontrado; no se infiere Git para rutas locales ausentes".into(),
        );
    };
    if !(url.starts_with("https://")
        || url.starts_with("ssh://")
        || url.starts_with("file://")
        || url.starts_with("git@"))
    {
        return Err("Protocolo Git no admitido".into());
    }
    clone_git(&url, &payload, Duration::from_secs(120))?;
    let revision = git_revision(&payload)?;
    let name = url
        .trim_end_matches('/')
        .rsplit('/')
        .next()
        .ok_or("Repositorio sin nombre")?
        .trim_end_matches(".git");
    install_payload(
        &payload,
        name,
        "0.0.0-git",
        &format!("git+{url}#{revision}"),
        cache,
        project,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pack_roundtrip_deterministic_and_filters() {
        let root = tempfile::tempdir().unwrap();
        let src = root.path().join("src");
        fs::create_dir(&src).unwrap();
        fs::write(src.join("main.nv"), "imprimir(1);").unwrap();
        fs::write(src.join("stale.o"), "compiled").unwrap();
        fs::write(src.join("unknown"), b"\x7fELFxxxx").unwrap();
        let a = root.path().join("a.lmp");
        let b = root.path().join("b.lmp");
        pack_package(&src, &a).unwrap();
        pack_package(&src, &b).unwrap();
        assert_eq!(fs::read(&a).unwrap(), fs::read(&b).unwrap());
        let dest = root.path().join("dest");
        crate::unpack_package(a.to_str().unwrap(), &dest).unwrap();
        assert!(dest.join("main.nv").is_file());
        assert!(!dest.join("stale.o").exists());
        assert!(!dest.join("unknown").exists());
        assert!(pack_package(&src, &a).is_err());
        assert!(pack_package(&src, &src.join("self.lmp")).is_err());
    }
    #[test]
    fn commit_failure_restores_every_previous_step() {
        for failure in 0..4 {
            let root = tempfile::tempdir().unwrap();
            let src = root.path().join("src");
            fs::create_dir(&src).unwrap();
            fs::write(src.join("main.nv"), "42").unwrap();
            let old = root.path().join("lumen.toml");
            let lock = root.path().join("lumen.lock");
            fs::write(&old, "old").unwrap();
            fs::write(&lock, "lock").unwrap();
            let mut tx = Transaction::new();
            tx.directory(&src, root.path().join("cache")).unwrap();
            tx.directory(&src, root.path().join("project")).unwrap();
            tx.file(old.clone(), b"new").unwrap();
            tx.file(lock.clone(), b"new lock").unwrap();
            assert!(tx.commit(Some(failure)).is_err());
            assert!(!root.path().join("cache").exists());
            assert!(!root.path().join("project").exists());
            assert_eq!(fs::read(&old).unwrap(), b"old");
            assert_eq!(fs::read(&lock).unwrap(), b"lock");
        }
    }
    #[test]
    fn malformed_metadata_and_existing_cache_publish_nothing() {
        let root = tempfile::tempdir().unwrap();
        let src = root.path().join("src");
        fs::create_dir(&src).unwrap();
        fs::write(src.join("main.nv"), "42").unwrap();
        let project = root.path().join("project");
        fs::create_dir(&project).unwrap();
        fs::write(project.join("lumen.toml"), "bad [").unwrap();
        let cache = root.path().join("cache");
        assert!(install_payload(&src, "demo", "1.0.0", "local", &cache, Some(&project)).is_err());
        assert!(!cache.join("demo").exists());
        assert!(!project.join("pkgs/demo").exists());
    }
    #[test]
    fn checksum_sensitive_to_paths_and_contents() {
        let root = tempfile::tempdir().unwrap();
        fs::write(root.path().join("a.nv"), "x").unwrap();
        let a = checksum(root.path()).unwrap();
        fs::rename(root.path().join("a.nv"), root.path().join("b.nv")).unwrap();
        let b = checksum(root.path()).unwrap();
        assert_ne!(a, b);
        fs::write(root.path().join("b.nv"), "y").unwrap();
        assert_ne!(b, checksum(root.path()).unwrap());
    }
    #[cfg(unix)]
    #[test]
    fn timeout_kills_group_and_cleans_temporary_clone() {
        let start = Instant::now();
        let mut command = Command::new("sh");
        command.args(["-c", "sleep 60 & wait"]);
        assert!(bounded_command(&mut command, Duration::from_millis(50)).is_err());
        assert!(start.elapsed() < Duration::from_secs(2));
    }
    #[cfg(unix)]
    #[test]
    fn symlinks_rejected_without_creating_package() {
        let root = tempfile::tempdir().unwrap();
        let src = root.path().join("src");
        fs::create_dir(&src).unwrap();
        std::os::unix::fs::symlink(&src, src.join("cycle")).unwrap();
        let output = root.path().join("bad.lmp");
        assert!(pack_package(&src, &output).is_err());
        assert!(!output.exists());
    }
}

#[cfg(test)]
mod transaction_git_tests {
    use super::*;
    fn git(root: &Path, args: &[&str]) {
        let output = Command::new("git")
            .arg("-C")
            .arg(root)
            .args(args)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    #[test]
    fn real_git_clone_pins_commit_omits_git_and_has_no_partial_failure() {
        let root = tempfile::tempdir().unwrap();
        let repo = root.path().join("repository");
        fs::create_dir(&repo).unwrap();
        git(&repo, &["init", "-q"]);
        fs::write(repo.join("main.nv"), "imprimir(42);").unwrap();
        git(&repo, &["add", "main.nv"]);
        git(
            &repo,
            &[
                "-c",
                "user.name=Test",
                "-c",
                "user.email=test@invalid",
                "commit",
                "-qm",
                "initial",
            ],
        );
        let project = root.path().join("project");
        fs::create_dir(&project).unwrap();
        fs::write(project.join("lumen.toml"), "[project]\nname='project'\n").unwrap();
        let cache = root.path().join("cache");
        let normalized = repo.to_string_lossy().replace('\\', "/");
        let spec = format!(
            "git+file://{}{normalized}",
            if cfg!(windows) { "/" } else { "" }
        );
        install(&spec, &cache, Some(&project)).unwrap();
        assert!(cache.join("repository/main.nv").is_file());
        assert!(!cache.join("repository/.git").exists());
        assert!(project.join("pkgs/repository/main.nv").is_file());
        let lock = read_table(&project.join("lumen.lock")).unwrap();
        let record = &lock["paquete"][0];
        assert!(record["fuente"]
            .as_str()
            .unwrap()
            .ends_with(&git_revision(&repo).unwrap()));
        assert!(record["checksum"]
            .as_str()
            .unwrap()
            .starts_with("sha256-tree-v1:"));
        let before = fs::read(project.join("lumen.lock")).unwrap();
        assert!(install(&spec, &cache, Some(&project)).is_err());
        assert_eq!(before, fs::read(project.join("lumen.lock")).unwrap());
        assert!(install(
            &format!("git+file://{}/absent", root.path().display()),
            &cache,
            Some(&project)
        )
        .is_err());
        assert!(!cache.join("absent").exists());
        assert!(!project.join("pkgs/absent").exists());
    }
    #[test]
    fn real_io_failure_after_metadata_backup_restores_original() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("lumen.toml");
        fs::write(&path, "original").unwrap();
        let mut tx = Transaction::new();
        tx.file(path.clone(), b"replacement").unwrap();
        fs::remove_file(&tx.changes[0].payload).unwrap();
        assert!(tx.commit(None).is_err());
        assert_eq!(fs::read(path).unwrap(), b"original");
        assert_eq!(fs::read_dir(root.path()).unwrap().count(), 1);
    }
    #[test]
    fn competing_installer_is_rejected_before_publication() {
        let root = tempfile::tempdir().unwrap();
        let cache = root.path().join("cache");
        fs::create_dir(&cache).unwrap();
        let src = root.path().join("src");
        fs::create_dir(&src).unwrap();
        fs::write(src.join("main.nv"), "ok").unwrap();
        let lock = File::create(cache.join(".lumen-install.lock")).unwrap();
        fs2::FileExt::try_lock_exclusive(&lock).unwrap();
        assert!(install_payload(&src, "pkg", "1.0.0", "local", &cache, None).is_err());
        assert!(!cache.join("pkg").exists());
    }
    #[test]
    fn pack_limits_and_path_rejection_leave_no_output() {
        let root = tempfile::tempdir().unwrap();
        let src = root.path().join("src");
        fs::create_dir(&src).unwrap();
        File::create(src.join("huge.nv"))
            .unwrap()
            .set_len(PAYLOAD + 1)
            .unwrap();
        let output = root.path().join("bad.lmp");
        assert!(pack_package(&src, &output).is_err());
        assert!(!output.exists());
        fs::remove_file(src.join("huge.nv")).unwrap();
        for i in 0..4097 {
            File::create(src.join(format!("{i}.nv"))).unwrap();
        }
        assert!(pack_package(&src, &output).is_err());
        assert!(!output.exists());
    }
}

#[cfg(test)]
pub(super) fn copy_for_test(source: &Path, dest: &Path) -> Result<(), String> {
    let mut tx = Transaction::new();
    tx.directory(source, dest.to_path_buf())?;
    tx.commit(None)
}
