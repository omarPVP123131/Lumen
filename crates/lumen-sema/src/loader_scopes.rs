//! Scoped prefixing adapter, NOT control-flow analysis. Explicit overrides
//! preserve the old loader's binding order and deliberately skipped child edges.
use super::{
    is_builtin, is_known_prefixed, prefix_expr, prefix_type, prefix_type_with_params, ModuleSymbols,
};
use lumen_parser::{
    ast::*,
    visit::{walk_stmt, VisitorMut},
};
use std::collections::HashSet;

pub(super) fn prefix_node_scoped(
    node: &mut DeclOrStmt,
    prefix: &str,
    locals: &mut HashSet<String>,
    top_level: bool,
    known: &HashSet<String>,
    module_decls: &ModuleSymbols,
) {
    ScopePrefix {
        prefix,
        locals,
        top_level,
        known,
        module_decls,
    }
    .visit_node(node);
}

struct ScopePrefix<'a> {
    prefix: &'a str,
    locals: &'a mut HashSet<String>,
    top_level: bool,
    known: &'a HashSet<String>,
    module_decls: &'a ModuleSymbols,
}

impl ScopePrefix<'_> {
    fn declaration_name(&mut self, name: &mut String, local_binding: bool) {
        if self.top_level {
            if !is_known_prefixed(name, self.known) {
                *name = self.module_decls.qualified(self.prefix, name);
            }
        } else if local_binding {
            self.locals.insert(name.clone());
        }
    }

    fn body_with(&self, nodes: &mut [DeclOrStmt], locals: &mut HashSet<String>) {
        ScopePrefix {
            prefix: self.prefix,
            locals,
            top_level: false,
            known: self.known,
            module_decls: self.module_decls,
        }
        .visit_program(nodes);
    }

    fn child_body(&self, nodes: &mut [DeclOrStmt]) {
        self.body_with(nodes, &mut self.locals.clone());
    }
}

impl VisitorMut for ScopePrefix<'_> {
    fn visit_type(&mut self, ty: &mut Type) {
        prefix_type(ty, self.prefix, self.known);
    }

    fn visit_expr(&mut self, expr: &mut Expr) {
        prefix_expr(
            expr,
            self.prefix,
            self.locals,
            self.known,
            self.module_decls,
        );
    }

    fn visit_decl(&mut self, decl: &mut Decl) {
        match decl {
            Decl::Variable {
                var_type,
                name,
                init,
                ..
            } => {
                self.visit_type(var_type);
                self.declaration_name(name, true);
                if let Some(expr) = init {
                    self.visit_expr(expr);
                }
            }
            Decl::Const {
                var_type,
                name,
                value,
                ..
            } => {
                self.visit_type(var_type);
                self.declaration_name(name, true);
                self.visit_expr(value);
            }
            Decl::Destructure { targets, init, .. } => {
                for target in targets {
                    if let Some(ty) = &mut target.var_type {
                        self.visit_type(ty);
                    }
                    if target.name != "_" {
                        self.declaration_name(&mut target.name, true);
                    }
                }
                self.visit_expr(init);
            }
            Decl::Function {
                return_type,
                name,
                params,
                body,
                type_params,
                ..
            } => {
                let parameters = type_params.iter().cloned().collect();
                prefix_type_with_params(return_type, self.prefix, &parameters, self.known);
                self.declaration_name(name, false);
                for param in params.iter_mut() {
                    prefix_type_with_params(
                        &mut param.param_type,
                        self.prefix,
                        &parameters,
                        self.known,
                    );
                    // Defaults use the outer locals, before parameters are bound.
                    if let Some(default) = &mut param.default {
                        self.visit_expr(default);
                    }
                }
                let mut locals = self.locals.clone();
                locals.extend(params.iter().map(|p| p.name.clone()));
                self.body_with(body, &mut locals);
            }
            Decl::Struct {
                name,
                fields,
                type_params,
                ..
            } => {
                self.declaration_name(name, false);
                let parameters = type_params.iter().cloned().collect();
                for field in fields {
                    prefix_type_with_params(
                        &mut field.field_type,
                        self.prefix,
                        &parameters,
                        self.known,
                    );
                }
            }
            Decl::Enum { name, variants, .. } => {
                self.declaration_name(name, false);
                for variant in variants {
                    self.visit_variant(variant);
                }
            }
            Decl::Rasgo { name, methods, .. } => {
                self.declaration_name(name, false);
                for method in methods {
                    // Order and skipped defaults/associated types are historical.
                    self.visit_type(&mut method.return_type);
                    for param in &mut method.params {
                        self.visit_type(&mut param.param_type);
                    }
                }
            }
            Decl::ImplRasgo {
                target_type,
                associated_types,
                methods,
                ..
            } => {
                self.visit_type(target_type);
                for associated in associated_types {
                    self.visit_type(&mut associated.target_type);
                }
                let mut methods_visitor = ScopePrefix {
                    prefix: self.prefix,
                    locals: self.locals,
                    top_level: false,
                    known: self.known,
                    module_decls: self.module_decls,
                };
                for method in methods {
                    methods_visitor.visit_decl(method);
                }
            }
        }
    }

    fn visit_stmt(&mut self, stmt: &mut Stmt) {
        match stmt {
            Stmt::Assignment { name, value, .. } => {
                if !self.locals.contains(name.as_str())
                    && !is_known_prefixed(name, self.known)
                    && (self.module_decls.contains(name.as_str()) || !is_builtin(name))
                {
                    *name = self.module_decls.qualified(self.prefix, name);
                }
                self.visit_expr(value);
            }
            Stmt::If {
                condition: value,
                then_body,
                else_body,
                ..
            }
            | Stmt::IfLet {
                value,
                then_body,
                else_body,
                ..
            } => {
                // Do not add pattern variables: the previous prefix pass did not.
                self.visit_expr(value);
                self.child_body(then_body);
                if let Some(body) = else_body {
                    self.child_body(body);
                }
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
                if let Decl::Variable { name, .. } = init.as_mut() {
                    locals.insert(name.clone());
                }
                let mut scoped = ScopePrefix {
                    prefix: self.prefix,
                    locals: &mut locals,
                    top_level: false,
                    known: self.known,
                    module_decls: self.module_decls,
                };
                // The old prefix pass skipped init's type and initializer.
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
                let mut locals = self.locals.clone();
                // Binding before iterable is preserved, even when names collide.
                locals.insert(var_name.clone());
                let mut scoped = ScopePrefix {
                    prefix: self.prefix,
                    locals: &mut locals,
                    top_level: false,
                    known: self.known,
                    module_decls: self.module_decls,
                };
                scoped.visit_expr(expr);
                scoped.visit_program(body);
            }
            Stmt::GuardLet {
                value, else_body, ..
            } => {
                self.visit_expr(value);
                self.child_body(else_body);
            }
            Stmt::Match {
                expr,
                arms,
                default,
                ..
            } => {
                self.visit_expr(expr);
                for arm in arms {
                    self.visit_expr(&mut arm.value);
                    if let Some(guard) = &mut arm.guard {
                        self.visit_expr(guard);
                    }
                    self.child_body(&mut arm.body);
                    // Alternatives were not traversed by the old prefix pass.
                }
                if let Some(body) = default {
                    self.child_body(body);
                }
            }
            Stmt::Block { stmts, .. } => self.child_body(stmts),
            Stmt::Destructure { targets, value, .. } => {
                for target in targets {
                    if target.name != "_" && !self.locals.contains(target.name.as_str()) {
                        target.name = self.module_decls.qualified(self.prefix, &target.name);
                    }
                }
                self.visit_expr(value);
            }
            Stmt::Posponer { body, .. } => self.child_body(body),
            Stmt::TryCatch {
                try_body,
                err_var,
                catch_body,
                ..
            } => {
                self.child_body(try_body);
                let mut locals = self.locals.clone();
                locals.insert(err_var.clone());
                self.body_with(catch_body, &mut locals);
            }
            Stmt::Return { .. }
            | Stmt::Expr { .. }
            | Stmt::FieldAssign { .. }
            | Stmt::ArraySet { .. } => walk_stmt(self, stmt),
            Stmt::Break { .. }
            | Stmt::Continue { .. }
            | Stmt::Import { .. }
            | Stmt::InlineAsm { .. }
            | Stmt::InlineC { .. }
            | Stmt::InlineRust { .. } => {}
        }
    }
}
