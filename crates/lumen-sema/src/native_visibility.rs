//! Resolución de implementación nativa: visita exhaustiva, con scopes.
//! Los nombres internos no se exportan como parte de la API de fuente.
use lumen_lexer::token::Span;
use lumen_parser::ast::*;
use std::collections::{HashMap, HashSet};

pub(crate) const PRIVATE_PREFIX: &str = "__nativo_privado_";

#[derive(Clone)]
pub(crate) struct NativeSymbol {
    pub original: String,
    pub lowered: String,
}

pub(crate) fn resolve(
    nodes: &mut [DeclOrStmt],
    symbols: &HashMap<String, NativeSymbol>,
    implementation: bool,
) -> Vec<String> {
    let mut checker = Checker {
        symbols,
        implementation,
        errors: Vec::new(),
    };
    let mut scope = HashSet::new();
    // Las declaraciones propias prevalecen sobre abreviaturas importadas.
    for node in nodes.iter() {
        if let DeclOrStmt::Decl(decl) = node {
            bind_decl(decl, &mut scope);
        }
    }
    traversal::visit_nodes(&mut checker, nodes, &mut scope);
    checker.errors
}

fn bind_decl(decl: &Decl, scope: &mut HashSet<String>) {
    match decl {
        Decl::Variable { name, .. }
        | Decl::Const { name, .. }
        | Decl::Function { name, .. }
        | Decl::Struct { name, .. }
        | Decl::Enum { name, .. }
        | Decl::Rasgo { name, .. } => {
            scope.insert(name.clone());
        }
        Decl::Destructure { targets, .. } => {
            scope.extend(targets.iter().map(|t| t.name.clone()));
        }
        Decl::ImplRasgo { .. } => {}
    }
}

struct Checker<'a> {
    symbols: &'a HashMap<String, NativeSymbol>,
    implementation: bool,
    errors: Vec<String>,
}

impl Checker<'_> {
    fn name(&mut self, name: &mut String, span: Span, scope: &HashSet<String>) {
        if scope.contains(name) || name.starts_with(PRIVATE_PREFIX) {
            return;
        }
        let mut matches: Vec<_> = self
            .symbols
            .iter()
            .filter(|(exported, symbol)| *exported == name || symbol.original == *name)
            .collect();
        matches.sort_by(|a, b| a.0.cmp(b.0));
        if matches.is_empty() {
            return;
        }
        if self.implementation && matches.len() == 1 {
            *name = matches[0].1.lowered.clone();
        } else {
            self.errors.push(format!("E093 [{}:{}]: '{}' es implementación interna de un módulo nativo; usa su API pública", span.start.line, span.start.col, name));
        }
    }
}

#[path = "native_visibility_visit.rs"]
mod traversal;
