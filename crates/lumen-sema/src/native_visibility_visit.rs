//! Scoped adapter for native visibility. Structural children use VisitorMut;
//! binding order, implementation privileges and diagnostics remain pass policy.
use super::{bind_decl, Checker};
use lumen_parser::{
    ast::*,
    visit::{walk_decl, walk_expr, walk_program, walk_stmt, VisitorMut},
};
use std::collections::HashSet;

pub(super) fn visit_nodes(
    checker: &mut Checker<'_>,
    nodes: &mut [DeclOrStmt],
    scope: &mut HashSet<String>,
) {
    Scoped { checker, scope }.visit_program(nodes);
}

struct Scoped<'a, 'symbols> {
    checker: &'a mut Checker<'symbols>,
    scope: &'a mut HashSet<String>,
}

impl Scoped<'_, '_> {
    fn body_with(&mut self, body: &mut [DeclOrStmt], scope: &mut HashSet<String>) {
        Scoped {
            checker: self.checker,
            scope,
        }
        .visit_program(body);
    }
    fn block(&mut self, body: &mut [DeclOrStmt]) {
        let mut scope = self.scope.clone();
        self.body_with(body, &mut scope);
    }
    fn function(&mut self, params: &mut [Param], body: &mut [DeclOrStmt]) {
        let mut scope = self.scope.clone();
        let mut inner = Scoped {
            checker: self.checker,
            scope: &mut scope,
        };
        for param in params {
            inner.visit_param(param);
        }
        inner.visit_program(body);
    }
    fn pattern(&mut self, pattern: &mut Expr) {
        // Pattern mode is distinct from expression mode: constructors are uses,
        // their arguments bind; fallback forms retain expression traversal.
        Pattern { scoped: self }.visit_expr(pattern);
    }
}

impl VisitorMut for Scoped<'_, '_> {
    fn visit_type(&mut self, _ty: &mut Type) {}

    fn visit_program(&mut self, nodes: &mut [DeclOrStmt]) {
        // Each statement list hoists only function declarations. Root-level
        // prebinding of all declarations remains in resolve, not in blocks.
        for node in nodes.iter() {
            if let DeclOrStmt::Decl(decl @ Decl::Function { .. }) = node {
                bind_decl(decl, self.scope);
            }
        }
        walk_program(self, nodes);
    }

    fn visit_param(&mut self, param: &mut Param) {
        if let Some(value) = &mut param.default {
            self.visit_expr(value);
        }
        self.scope.insert(param.name.clone());
    }

    fn visit_decl(&mut self, decl: &mut Decl) {
        match decl {
            Decl::Variable { .. } | Decl::Const { .. } | Decl::Destructure { .. } => {
                walk_decl(self, decl)
            }
            Decl::Function { params, body, .. } => self.function(params, body),
            Decl::ImplRasgo { methods, .. } => {
                for method in methods {
                    let mut scope = self.scope.clone();
                    Scoped {
                        checker: self.checker,
                        scope: &mut scope,
                    }
                    .visit_decl(method);
                }
            }
            Decl::Struct { .. } | Decl::Enum { .. } | Decl::Rasgo { .. } => {}
        }
        bind_decl(decl, self.scope);
    }

    fn visit_stmt(&mut self, stmt: &mut Stmt) {
        match stmt {
            Stmt::Assignment { name, value, span } => {
                self.checker.name(name, *span, self.scope);
                self.visit_expr(value);
            }
            Stmt::If {
                condition,
                then_body,
                else_body,
                ..
            } => {
                self.visit_expr(condition);
                self.block(then_body);
                if let Some(body) = else_body {
                    self.block(body);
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
                let mut scope = self.scope.clone();
                let mut inner = Scoped {
                    checker: self.checker,
                    scope: &mut scope,
                };
                inner.pattern(pattern);
                inner.visit_program(then_body);
                if let Some(body) = else_body {
                    self.block(body);
                }
            }
            Stmt::GuardLet {
                pattern,
                value,
                else_body,
                ..
            } => {
                self.visit_expr(value);
                self.block(else_body);
                self.pattern(pattern);
            }
            Stmt::While {
                condition, body, ..
            } => {
                self.visit_expr(condition);
                self.block(body);
            }
            Stmt::For {
                init,
                condition,
                update,
                body,
                ..
            } => {
                let mut scope = self.scope.clone();
                let mut inner = Scoped {
                    checker: self.checker,
                    scope: &mut scope,
                };
                inner.visit_decl(init);
                inner.visit_expr(condition);
                inner.visit_stmt(update);
                inner.visit_program(body);
            }
            Stmt::ForEach {
                var_name,
                expr,
                body,
                ..
            } => {
                self.visit_expr(expr);
                let mut scope = self.scope.clone();
                scope.insert(var_name.clone());
                self.body_with(body, &mut scope);
            }
            Stmt::Match {
                expr,
                arms,
                default,
                ..
            } => {
                self.visit_expr(expr);
                for arm in arms {
                    let mut scope = self.scope.clone();
                    let mut inner = Scoped {
                        checker: self.checker,
                        scope: &mut scope,
                    };
                    inner.pattern(&mut arm.value);
                    for pattern in &mut arm.alt_values {
                        inner.pattern(pattern);
                    }
                    if let Some(guard) = &mut arm.guard {
                        inner.visit_expr(guard);
                    }
                    inner.visit_program(&mut arm.body);
                }
                if let Some(body) = default {
                    self.block(body);
                }
            }
            Stmt::Block { stmts, .. } | Stmt::Posponer { body: stmts, .. } => self.block(stmts),
            Stmt::Destructure { targets, value, .. } => {
                self.visit_expr(value);
                self.scope.extend(targets.iter().map(|t| t.name.clone()));
            }
            Stmt::TryCatch {
                try_body,
                err_var,
                catch_body,
                ..
            } => {
                self.block(try_body);
                let mut scope = self.scope.clone();
                scope.insert(err_var.clone());
                self.body_with(catch_body, &mut scope);
            }
            Stmt::Expr { .. }
            | Stmt::Return { .. }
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

    fn visit_expr(&mut self, expr: &mut Expr) {
        match expr {
            Expr::Ident { name, span } => self.checker.name(name, *span, self.scope),
            Expr::Lambda { params, body, .. } => self.function(params, body),
            Expr::Comprehension {
                expr,
                var_name,
                iter,
                condition,
                ..
            } => {
                self.visit_expr(iter);
                let mut scope = self.scope.clone();
                scope.insert(var_name.clone());
                let mut inner = Scoped {
                    checker: self.checker,
                    scope: &mut scope,
                };
                inner.visit_expr(expr);
                if let Some(condition) = condition {
                    inner.visit_expr(condition);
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
                let mut scope = self.scope.clone();
                scope.insert(var_name.clone());
                let mut inner = Scoped {
                    checker: self.checker,
                    scope: &mut scope,
                };
                if let Some(value) = where_clause {
                    inner.visit_expr(value);
                }
                if let Some(value) = order_by {
                    inner.visit_expr(value);
                }
                inner.visit_expr(select_expr);
            }
            Expr::Int { .. }
            | Expr::Float { .. }
            | Expr::Str { .. }
            | Expr::Bool { .. }
            | Expr::Ninguno { .. }
            | Expr::Binary { .. }
            | Expr::Range { .. }
            | Expr::Elvis { .. }
            | Expr::Unary { .. }
            | Expr::Grouping { .. }
            | Expr::Cast { .. }
            | Expr::Exito { .. }
            | Expr::Error { .. }
            | Expr::Intentar { .. }
            | Expr::Algun { .. }
            | Expr::Esperar { .. }
            | Expr::Comptime { .. }
            | Expr::FieldAccess { .. }
            | Expr::SafeFieldAccess { .. }
            | Expr::TupleAccess { .. }
            | Expr::Call { .. }
            | Expr::MethodCall { .. }
            | Expr::List { .. }
            | Expr::Tuple { .. }
            | Expr::EnumCtor { .. }
            | Expr::Index { .. }
            | Expr::StructInit { .. }
            | Expr::Ternary { .. } => walk_expr(self, expr),
        }
    }
}

struct Pattern<'a, 'scope, 'symbols> {
    scoped: &'a mut Scoped<'scope, 'symbols>,
}
impl VisitorMut for Pattern<'_, '_, '_> {
    fn visit_type(&mut self, _ty: &mut Type) {}
    fn visit_expr(&mut self, expr: &mut Expr) {
        match expr {
            Expr::Ident { name, .. } => {
                self.scoped.scope.insert(name.clone());
            }
            Expr::Call { callee, args, .. } => {
                self.scoped.visit_expr(callee);
                for arg in args {
                    self.visit_expr(arg);
                }
            }
            Expr::EnumCtor { .. }
            | Expr::Algun { .. }
            | Expr::Exito { .. }
            | Expr::Error { .. }
            | Expr::Tuple { .. }
            | Expr::List { .. }
            | Expr::StructInit { .. } => walk_expr(self, expr),
            // Fallback must switch back to expression semantics, not blindly
            // bind every nested identifier inside arbitrary expressions.
            Expr::Int { .. }
            | Expr::Float { .. }
            | Expr::Str { .. }
            | Expr::Bool { .. }
            | Expr::Binary { .. }
            | Expr::Unary { .. }
            | Expr::Grouping { .. }
            | Expr::Cast { .. }
            | Expr::Range { .. }
            | Expr::Index { .. }
            | Expr::MethodCall { .. }
            | Expr::Lambda { .. }
            | Expr::FieldAccess { .. }
            | Expr::Intentar { .. }
            | Expr::Ninguno { .. }
            | Expr::TupleAccess { .. }
            | Expr::Ternary { .. }
            | Expr::Esperar { .. }
            | Expr::SafeFieldAccess { .. }
            | Expr::Elvis { .. }
            | Expr::Comprehension { .. }
            | Expr::Query { .. }
            | Expr::Comptime { .. } => self.scoped.visit_expr(expr),
        }
    }
}
