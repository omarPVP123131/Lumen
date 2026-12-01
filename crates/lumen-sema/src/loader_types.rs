//! Prefix type names through the shared structural walker. This does not infer
//! types or change compatibility; ImplTrait and Self/Infer keep the old policy.
use super::is_known_prefixed;
use lumen_parser::{
    ast::Type,
    visit::{walk_type, VisitorMut},
};
use std::collections::HashSet;

pub(super) fn prefix_type_names(
    ty: &mut Type,
    prefix: &str,
    parameters: &HashSet<String>,
    known: &HashSet<String>,
) {
    TypePrefix {
        prefix,
        parameters,
        known,
    }
    .visit_type(ty);
}

struct TypePrefix<'a> {
    prefix: &'a str,
    parameters: &'a HashSet<String>,
    known: &'a HashSet<String>,
}

impl VisitorMut for TypePrefix<'_> {
    fn visit_type(&mut self, ty: &mut Type) {
        match ty {
            Type::Struct(name) => {
                if !self.parameters.contains(name.as_str())
                    && !matches!(name.as_str(), "Infer" | "Self" | "self" | "este")
                    && !is_known_prefixed(name, self.known)
                {
                    *name = format!("{}_{}", self.prefix, name);
                }
            }
            Type::GenericStruct { name, .. } => {
                if !self.parameters.contains(name.as_str()) && !is_known_prefixed(name, self.known)
                {
                    *name = format!("{}_{}", self.prefix, name);
                }
                walk_type(self, ty);
            }
            Type::Lista(_)
            | Type::Func { .. }
            | Type::Resultado { .. }
            | Type::Opcion(_)
            | Type::Tuple(_)
            | Type::Prestado { .. }
            | Type::Dueno(_) => walk_type(self, ty),
            Type::Vacio
            | Type::Numero
            | Type::Entero
            | Type::Decimal
            | Type::Texto
            | Type::Booleano
            | Type::ImplTrait(_) => {}
        }
    }
}
