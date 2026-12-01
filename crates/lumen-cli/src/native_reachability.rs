//! Eliminación conservadora de funciones no alcanzables para builds HTTP.
//! Ante invocación indirecta o reflexión por nombre no se elimina ninguna.
use lumen_ir::ir::{Instr, Program};
use std::collections::BTreeSet;

pub(crate) fn prune(program: &mut Program) {
    if !program.funcs.contains_key(&program.entry) {
        return;
    }
    let mut pending = vec![program.entry.clone()];
    let mut keep = BTreeSet::new();
    while let Some(name) = pending.pop() {
        if !keep.insert(name.clone()) {
            continue;
        }
        if let Some(parent) = program.parents.get(&name) {
            pending.push(parent.clone());
        }
        let Some(func) = program.funcs.get(&name) else {
            continue;
        };
        for ins in &func.instrs {
            match ins {
                Instr::CallValue(_) => return,
                Instr::Call(n, _) | Instr::FuncRef(n) if program.funcs.contains_key(n) => {
                    pending.push(n.clone())
                }
                // Lista cerrada de servicios sin callbacks. Un builtin nuevo o no
                // clasificado podría invocar funciones por nombre: conservar todo.
                Instr::Call(n, _)
                    if !matches!(
                        n.as_str(),
                        "__tcp_abrir"
                            | "__tcp_open"
                            | "__tcp_enviar_bytes"
                            | "__tcp_send_bytes"
                            | "__tcp_recibir_bytes"
                            | "__tcp_receive_bytes"
                            | "__tcp_cerrar"
                            | "__tcp_close"
                            | "__http_get"
                            | "__http_obtener"
                            | "__http_post"
                            | "__http_enviar"
                            | "__http_get_configured"
                            | "__http_obtener_configurado"
                            | "__http_post_configured"
                            | "__http_enviar_configurado"
                            | "__http_get_response"
                            | "__http_obtener_respuesta"
                            | "__http_post_response"
                            | "__http_enviar_respuesta"
                            | "__http_get_complete"
                            | "__http_obtener_completo"
                            | "__http_post_complete"
                            | "__http_enviar_completo"
                            | "__argumentos"
                            | "__args"
                            | "__tipo_de"
                            | "__typeof"
                            | "a_texto"
                            | "to_texto"
                            | "__str_from"
                            | "__cast_entero"
                            | "__cast_decimal"
                            | "__cast_booleano"
                            | "a_entero"
                            | "to_integer"
                            | "a_decimal"
                            | "to_decimal"
                            | "largo"
                            | "len"
                            | "length"
                            | "__str_minusculas"
                            | "__str_len"
                            | "__str_longitud"
                            | "imprimir"
                            | "print"
                    ) =>
                {
                    return
                }
                _ => {}
            }
        }
    }
    program.funcs.retain(|name, _| keep.contains(name));
    program
        .parents
        .retain(|name, parent| keep.contains(name) && keep.contains(parent));
    program.fn_decl_lines.retain(|name, _| keep.contains(name));
    program.fn_line_maps.retain(|name, _| keep.contains(name));
}

#[cfg(test)]
mod tests {
    use super::*;
    use lumen_ir::ir::Func;

    fn program(calls: Vec<Instr>) -> Program {
        let mut p = Program::new();
        p.entry = "main".into();
        for (name, instrs) in [
            ("main", calls),
            ("used", vec![Instr::Call("used".into(), 0)]),
            ("unused", vec![Instr::Call("__tcp_aceptar".into(), 0)]),
        ] {
            p.funcs.insert(
                name.into(),
                Func {
                    name: name.into(),
                    params: vec![],
                    defaults: vec![],
                    entry: 0,
                    instrs,
                },
            );
        }
        p
    }

    #[test]
    fn directa_y_recursiva_no_arrastra_funcion_sin_uso() {
        let mut p = program(vec![Instr::Call("used".into(), 0)]);
        prune(&mut p);
        assert_eq!(p.funcs.len(), 2);
        assert!(!p.funcs.contains_key("unused"));
    }

    #[test]
    fn callback_y_callvalue_conservan_todo() {
        for ins in [
            Instr::CallValue(0),
            Instr::Call("__coro_crear".into(), 1),
            Instr::Call("__thread_spawn".into(), 1),
            Instr::Call("__mutex_bloquear".into(), 3),
            Instr::Call("__generador_crear".into(), 1),
            Instr::Call("__nuevo_builtin_desconocido".into(), 0),
        ] {
            let mut p = program(vec![ins]);
            prune(&mut p);
            assert_eq!(p.funcs.len(), 3);
        }
    }

    #[test]
    fn referencia_y_padres_se_conservan() {
        let mut p = program(vec![Instr::FuncRef("used".into())]);
        p.parents.insert("used".into(), "unused".into());
        prune(&mut p);
        assert_eq!(p.funcs.len(), 3);
        assert_eq!(p.parents.len(), 1);
    }

    #[test]
    fn reflexion_en_callee_cancela_la_poda_entera() {
        let mut p = program(vec![Instr::Call("used".into(), 0)]);
        p.funcs
            .get_mut("used")
            .unwrap()
            .instrs
            .push(Instr::CallValue(1));
        prune(&mut p);
        assert_eq!(p.funcs.len(), 3);
    }
}
