//! Transitive-name resolution with the shared visitor. This is a scoped AST
//! transformation, not execution/control-flow analysis. Preserve skipped edges
//! and binding order from the frozen loader until separately reviewed fixes.
use super::{collect_pattern_idents, is_builtin, is_known_prefixed, resolve_imported_name};
use lumen_parser::{
    ast::*,
    visit::{walk_expr, walk_stmt, VisitorMut},
};
use std::collections::HashSet;

pub(super) fn fix_node(
    node: &mut DeclOrStmt,
    locals: &mut HashSet<String>,
    imported: &HashSet<String>,
    known: &HashSet<String>,
    ambiguities: &mut Vec<String>,
) {
    Transitive {
        locals,
        imported,
        known,
        ambiguities,
    }
    .visit_node(node);
}

struct Transitive<'a> {
    locals: &'a mut HashSet<String>,
    imported: &'a HashSet<String>,
    known: &'a HashSet<String>,
    ambiguities: &'a mut Vec<String>,
}

impl Transitive<'_> {
    fn reference(&mut self, name: &mut String) {
        if !self.locals.contains(name) && !is_known_prefixed(name, self.known) && !is_builtin(name)
        {
            resolve_imported_name(name, self.imported, self.known, self.ambiguities);
        }
    }

    fn body_with(&mut self, nodes: &mut [DeclOrStmt], locals: &mut HashSet<String>) {
        Transitive {
            locals,
            imported: self.imported,
            known: self.known,
            ambiguities: self.ambiguities,
        }
        .visit_program(nodes);
    }

    fn child_body(&mut self, nodes: &mut [DeclOrStmt]) {
        let mut locals = self.locals.clone();
        self.body_with(nodes, &mut locals);
    }
}

impl VisitorMut for Transitive<'_> {
    fn visit_type(&mut self, _ty: &mut Type) {
        // Type annotations/arguments were never rewritten by this pass.
    }

    fn visit_decl(&mut self, decl: &mut Decl) {
        match decl {
            Decl::Variable { name, init, .. } => {
                if let Some(expr) = init {
                    self.visit_expr(expr);
                }
                self.locals.insert(name.clone());
            }
            Decl::Const { name, value, .. } => {
                self.visit_expr(value);
                self.locals.insert(name.clone());
            }
            Decl::Function { params, body, .. } => {
                let mut locals = self.locals.clone();
                locals.extend(params.iter().map(|p| p.name.clone()));
                self.body_with(body, &mut locals);
                // Defaults and signature types deliberately remain untouched.
            }
            Decl::Destructure { targets, init, .. } => {
                self.visit_expr(init);
                self.locals.extend(
                    targets
                        .iter()
                        .filter(|t| t.name != "_")
                        .map(|t| t.name.clone()),
                );
            }
            Decl::ImplRasgo { methods, .. } => {
                for method in methods {
                    if matches!(method, Decl::Function { .. }) {
                        self.visit_decl(method);
                    }
                }
            }
            Decl::Struct { .. } | Decl::Enum { .. } | Decl::Rasgo { .. } => {}
        }
    }

    fn visit_stmt(&mut self, stmt: &mut Stmt) {
        match stmt {
            Stmt::Assignment { name, value, .. } => {
                self.visit_expr(value);
                // Historical policy: LHS is a binding, not a reference.
                self.locals.insert(name.clone());
            }
            Stmt::If {
                condition,
                then_body,
                else_body,
                ..
            } => {
                self.visit_expr(condition);
                self.child_body(then_body);
                if let Some(body) = else_body {
                    self.child_body(body);
                }
            }
            Stmt::IfLet {
                pattern,
                value,
                then_body,
                else_body,
                ..
            } => {
                self.visit_expr(value);
                let mut locals = self.locals.clone();
                collect_pattern_idents(pattern, &mut locals);
                self.body_with(then_body, &mut locals);
                if let Some(body) = else_body {
                    self.child_body(body);
                }
            }
            Stmt::GuardLet {
                pattern,
                value,
                else_body,
                ..
            } => {
                self.visit_expr(value);
                collect_pattern_idents(pattern, self.locals);
                self.child_body(else_body);
            }
            Stmt::While {
                condition, body, ..
            } => {
                self.visit_expr(condition);
                self.child_body(body);
            }
            Stmt::For {
                init,
                condition,
                update,
                body,
                ..
            } => {
                let mut locals = self.locals.clone();
                let mut scoped = Transitive {
                    locals: &mut locals,
                    imported: self.imported,
                    known: self.known,
                    ambiguities: self.ambiguities,
                };
                scoped.visit_decl(init);
                scoped.visit_expr(condition);
                scoped.visit_stmt(update);
                scoped.visit_program(body);
            }
            Stmt::ForEach {
                var_name,
                expr,
                body,
                ..
            } => {
                // Unlike prefixing, the iterable is resolved before the binding.
                self.visit_expr(expr);
                let mut locals = self.locals.clone();
                locals.insert(var_name.clone());
                self.body_with(body, &mut locals);
            }
            Stmt::Match {
                expr,
                arms,
                default,
                ..
            } => {
                self.visit_expr(expr);
                for arm in arms {
                    let mut locals = self.locals.clone();
                    collect_pattern_idents(&arm.value, &mut locals);
                    let mut scoped = Transitive {
                        locals: &mut locals,
                        imported: self.imported,
                        known: self.known,
                        ambiguities: self.ambiguities,
                    };
                    // Primary pattern binds; additional alternatives are uses.
                    for alt in &mut arm.alt_values {
                        scoped.visit_expr(alt);
                    }
                    if let Some(guard) = &mut arm.guard {
                        scoped.visit_expr(guard);
                    }
                    scoped.visit_program(&mut arm.body);
                }
                if let Some(body) = default {
                    self.child_body(body);
                }
            }
            Stmt::Block { stmts, .. } => self.child_body(stmts),
            Stmt::TryCatch {
                try_body,
                catch_body,
                ..
            } => {
                self.child_body(try_body);
                self.child_body(catch_body);
                // The old transitive pass did not bind the catch variable.
            }
            Stmt::Expr { .. } | Stmt::Return { .. } => walk_stmt(self, stmt),
            // Preserve every historical omission explicitly, not with a wildcard.
            Stmt::Break { .. }
            | Stmt::Continue { .. }
            | Stmt::Import { .. }
            | Stmt::FieldAssign { .. }
            | Stmt::ArraySet { .. }
            | Stmt::Destructure { .. }
            | Stmt::Posponer { .. }
            | Stmt::InlineAsm { .. }
            | Stmt::InlineC { .. }
            | Stmt::InlineRust { .. } => {}
        }
    }

    fn visit_expr(&mut self, expr: &mut Expr) {
        match expr {
            Expr::Ident { name, .. } => self.reference(name),
            Expr::StructInit { struct_name, .. } => {
                self.reference(struct_name);
                walk_expr(self, expr);
            }
            Expr::EnumCtor { enum_name, .. } => {
                self.reference(enum_name);
                walk_expr(self, expr);
            }
            Expr::Call { .. }
            | Expr::FieldAccess { .. }
            | Expr::Index { .. }
            | Expr::Binary { .. }
            | Expr::Unary { .. }
            | Expr::Grouping { .. }
            | Expr::Tuple { .. }
            | Expr::List { .. }
            | Expr::Algun { .. }
            | Expr::Exito { .. }
            | Expr::Error { .. }
            | Expr::Range { .. }
            | Expr::Ternary { .. }
            | Expr::Comptime { .. } => walk_expr(self, expr),
            Expr::Int { .. }
            | Expr::Float { .. }
            | Expr::Str { .. }
            | Expr::Bool { .. }
            | Expr::Cast { .. }
            | Expr::MethodCall { .. }
            | Expr::Lambda { .. }
            | Expr::Intentar { .. }
            | Expr::Ninguno { .. }
            | Expr::TupleAccess { .. }
            | Expr::Esperar { .. }
            | Expr::SafeFieldAccess { .. }
            | Expr::Elvis { .. }
            | Expr::Comprehension { .. }
            | Expr::Query { .. } => {}
        }
    }
}
