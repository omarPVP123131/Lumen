//! Dependencia HTTP opt-in por programa; nunca usar las bibliotecas del host para cross.
use lumen_ir::ir::{Instr, Program};
use std::process::Command;

pub(crate) fn needed(program: &Program) -> bool {
    program.funcs.values().any(|func| func.instrs.iter().any(|ins| {
        matches!(ins, Instr::Call(name, _) if matches!(name.as_str(), "__http_get" | "__http_obtener" | "__http_post" | "__http_enviar" | "__http_get_configured" | "__http_obtener_configurado" | "__http_post_configured" | "__http_enviar_configurado" | "__http_get_response" | "__http_obtener_respuesta" | "__http_post_response" | "__http_enviar_respuesta" | "__http_get_complete" | "__http_obtener_completo" | "__http_post_complete" | "__http_enviar_completo") && !program.funcs.contains_key(name))
    }))
}

pub(crate) fn build_flags(program: &Program, cross: bool) -> Result<Vec<String>, String> {
    if !needed(program) {
        return Ok(Vec::new());
    }
    if cross {
        return Err("E094: HTTP cross-compilado no configurado; no se usarán las bibliotecas libcurl del host para otro target".into());
    }
    let tool = std::env::var_os("PKG_CONFIG").unwrap_or_else(|| "pkg-config".into());
    let version = Command::new(&tool)
        .args(["--atleast-version=7.85.0", "libcurl"])
        .output();
    if !version.is_ok_and(|o| o.status.success()) {
        return Err("E094: HTTP nativo requiere pkg-config y libcurl >= 7.85.0 (cabeceras y biblioteca de desarrollo). Instala la dependencia del host o usa VM/modo JIT".into());
    }
    let output = Command::new(&tool)
        .args(["--cflags", "--libs", "libcurl"])
        .output()
        .map_err(|e| format!("E094: no se pudo consultar libcurl: {e}"))?;
    if !output.status.success() {
        return Err("E094: pkg-config no pudo resolver los flags de libcurl".into());
    }
    let text =
        std::str::from_utf8(&output.stdout).map_err(|_| "E094: flags de libcurl no textuales")?;
    let mut flags = shlex::split(text).ok_or("E094: comillas inválidas en los flags de libcurl")?;
    if flags.is_empty() {
        return Err("E094: pkg-config devolvió flags vacíos para libcurl".into());
    }
    flags.push("-DLUMEN_HTTP_CURL=1".into());
    Ok(flags)
}

#[cfg(test)]
mod tests {
    use super::*;
    use lumen_ir::ir::Func;
    fn program() -> Program {
        let mut p = Program::new();
        p.entry = "main".into();
        p.funcs.insert(
            "main".into(),
            Func {
                name: "main".into(),
                params: vec![],
                defaults: vec![],
                entry: 0,
                instrs: vec![Instr::Call("__http_get".into(), 1)],
            },
        );
        p
    }
    #[test]
    fn no_confunde_funcion_propia_con_dependencia() {
        let mut p = program();
        assert!(needed(&p));
        p.funcs.insert(
            "__http_get".into(),
            Func {
                name: "__http_get".into(),
                params: vec![],
                defaults: vec![],
                entry: 0,
                instrs: vec![],
            },
        );
        assert!(!needed(&p));
        assert!(build_flags(&p, true).unwrap().is_empty());
    }
    #[test]
    fn cross_http_no_consulta_bibliotecas_del_host() {
        let error = build_flags(&program(), true).unwrap_err();
        assert!(error.contains("E094") && error.contains("cross"));
    }
}
