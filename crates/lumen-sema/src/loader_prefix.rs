//! Expression-prefix adapter. Declarations/statements delegate to the scoped
//! visitor; transitive-import resolution is still a separate existing pass.
//! Preserve historical edge cases here until a separately tested semantic fix.
use super::{is_builtin, is_known_prefixed, prefix_node, prefix_type, ModuleSymbols};
use lumen_parser::{
    ast::*,
    visit::{walk_expr, VisitorMut},
};
use std::collections::HashSet;

pub(super) fn prefix_expression(
    expr: &mut Expr,
    prefix: &str,
    locals: &HashSet<String>,
    known: &HashSet<String>,
    module_decls: &ModuleSymbols,
) {
    PrefixExpr {
        prefix,
        locals,
        known,
        module_decls,
    }
    .visit_expr(expr);
}

struct PrefixExpr<'a> {
    prefix: &'a str,
    locals: &'a HashSet<String>,
    known: &'a HashSet<String>,
    module_decls: &'a ModuleSymbols,
}

impl PrefixExpr<'_> {
    fn reference(&self, name: &mut String) {
        if !self.locals.contains(name.as_str())
            && !is_known_prefixed(name, self.known)
            && (self.module_decls.contains(name.as_str()) || !is_builtin(name))
        {
            *name = self.module_decls.qualified(self.prefix, name);
        }
    }

    fn nested(&self, expr: &mut Expr, locals: &HashSet<String>) {
        prefix_expression(expr, self.prefix, locals, self.known, self.module_decls);
    }
}

impl VisitorMut for PrefixExpr<'_> {
    fn visit_type(&mut self, ty: &mut Type) {
        // The existing helper already recurses. Walking again would double-prefix.
        prefix_type(ty, self.prefix, self.known);
    }

    fn visit_expr(&mut self, expr: &mut Expr) {
        match expr {
            Expr::Ident { name, .. } => self.reference(name),
            Expr::StructInit { struct_name, .. } => {
                // Intentionally unconditional, matching the frozen implementation.
                *struct_name = self.module_decls.qualified(self.prefix, struct_name);
                walk_expr(self, expr);
            }
            Expr::EnumCtor { enum_name, .. } => {
                self.reference(enum_name);
                walk_expr(self, expr);
            }
            Expr::Cast {
                expr: inner,
                cast_type,
                ..
            } => {
                self.visit_expr(inner);
                // Do not broaden the old cast-specific behavior into general
                // type traversal: only Struct and Lista<Struct> were rewritten.
                let name = match cast_type {
                    Type::Struct(name) => Some(name),
                    Type::Lista(inner) => match inner.as_mut() {
                        Type::Struct(name) => Some(name),
                        _ => None,
                    },
                    _ => None,
                };
                if let Some(name) = name {
                    if !name.is_empty() && name != "Infer" && !is_known_prefixed(name, self.known) {
                        *name = self.module_decls.qualified(self.prefix, name);
                    }
                }
            }
            Expr::Lambda { params, body, .. } => {
                let mut locals = self.locals.clone();
                for param in params {
                    self.visit_type(&mut param.param_type);
                    locals.insert(param.name.clone());
                    // Defaults deliberately not walked: preserve the old pass.
                }
                for node in body {
                    prefix_node(
                        node,
                        self.prefix,
                        &mut locals,
                        false,
                        self.known,
                        self.module_decls,
                    );
                }
            }
            Expr::Comprehension {
                expr: inner,
                var_name,
                iter,
                condition,
                ..
            } => {
                self.visit_expr(iter);
                let mut locals = self.locals.clone();
                locals.insert(var_name.clone());
                self.nested(inner, &locals);
                if let Some(condition) = condition {
                    self.nested(condition, &locals);
                }
            }
            Expr::Query {
                var_name,
                source,
                where_clause,
                order_by,
                select_expr,
                ..
            } => {
                self.visit_expr(source);
                let mut locals = self.locals.clone();
                locals.insert(var_name.clone());
                if let Some(expr) = where_clause {
                    self.nested(expr, &locals);
                }
                if let Some(expr) = order_by {
                    self.nested(expr, &locals);
                }
                self.nested(select_expr, &locals);
            }
            // Exhaustive variant list: when Expr grows, decide whether the new
            // node needs scope/name handling rather than silently using a wildcard.
            Expr::Int { .. }
            | Expr::Float { .. }
            | Expr::Str { .. }
            | Expr::Bool { .. }
            | Expr::Binary { .. }
            | Expr::Unary { .. }
            | Expr::Call { .. }
            | Expr::Grouping { .. }
            | Expr::List { .. }
            | Expr::Range { .. }
            | Expr::Index { .. }
            | Expr::MethodCall { .. }
            | Expr::FieldAccess { .. }
            | Expr::Exito { .. }
            | Expr::Error { .. }
            | Expr::Intentar { .. }
            | Expr::Algun { .. }
            | Expr::Ninguno { .. }
            | Expr::Tuple { .. }
            | Expr::TupleAccess { .. }
            | Expr::Ternary { .. }
            | Expr::Esperar { .. }
            | Expr::SafeFieldAccess { .. }
            | Expr::Elvis { .. }
            | Expr::Comptime { .. } => walk_expr(self, expr),
        }
    }
}
