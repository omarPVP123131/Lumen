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
    checker.nodes(nodes, &mut scope);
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
    fn nodes(&mut self, nodes: &mut [DeclOrStmt], scope: &mut HashSet<String>) {
        for node in nodes.iter() {
            if let DeclOrStmt::Decl(decl @ Decl::Function { .. }) = node {
                bind_decl(decl, scope);
            }
        }
        for node in nodes {
            match node {
                DeclOrStmt::Decl(decl) => self.decl(decl, scope),
                DeclOrStmt::Stmt(stmt) => self.stmt(stmt, scope),
            }
        }
    }
    fn block(&mut self, nodes: &mut [DeclOrStmt], scope: &HashSet<String>) {
        self.nodes(nodes, &mut scope.clone());
    }
    fn params(&mut self, params: &mut [Param], scope: &mut HashSet<String>) {
        for param in params {
            if let Some(value) = &mut param.default {
                self.expr(value, scope);
            }
            scope.insert(param.name.clone());
        }
    }
    fn decl(&mut self, decl: &mut Decl, scope: &mut HashSet<String>) {
        match decl {
            Decl::Variable { init, .. } => {
                if let Some(value) = init {
                    self.expr(value, scope);
                }
            }
            Decl::Const { value, .. } | Decl::Destructure { init: value, .. } => {
                self.expr(value, scope)
            }
            Decl::Function { params, body, .. } => {
                let mut inner = scope.clone();
                self.params(params, &mut inner);
                self.nodes(body, &mut inner);
            }
            Decl::ImplRasgo { methods, .. } => {
                for method in methods {
                    self.decl(method, &mut scope.clone());
                }
            }
            Decl::Struct { .. } | Decl::Enum { .. } | Decl::Rasgo { .. } => {}
        }
        bind_decl(decl, scope);
    }
    fn pattern(&mut self, pattern: &mut Expr, scope: &mut HashSet<String>) {
        match pattern {
            Expr::Ident { name, .. } => {
                scope.insert(name.clone());
            }
            Expr::Call { callee, args, .. } => {
                self.expr(callee, scope);
                for arg in args {
                    self.pattern(arg, scope);
                }
            }
            Expr::EnumCtor { args, .. } => {
                for arg in args {
                    self.pattern(arg, scope);
                }
            }
            Expr::Algun { expr, .. } | Expr::Exito { expr, .. } | Expr::Error { expr, .. } => {
                self.pattern(expr, scope)
            }
            Expr::Tuple { items, .. } | Expr::List { items, .. } => {
                for item in items {
                    self.pattern(item, scope);
                }
            }
            Expr::StructInit { fields, .. } => {
                for (_, value) in fields {
                    self.pattern(value, scope);
                }
            }
            _ => self.expr(pattern, scope),
        }
    }
    fn stmt(&mut self, stmt: &mut Stmt, scope: &mut HashSet<String>) {
        match stmt {
            Stmt::Assignment { name, value, span } => {
                self.name(name, *span, scope);
                self.expr(value, scope);
            }
            Stmt::Expr { expr, .. } => self.expr(expr, scope),
            Stmt::Return { value, .. } => {
                if let Some(value) = value {
                    self.expr(value, scope);
                }
            }
            Stmt::If {
                condition,
                then_body,
                else_body,
                ..
            } => {
                self.expr(condition, scope);
                self.block(then_body, scope);
                if let Some(body) = else_body {
                    self.block(body, scope);
                }
            }
            Stmt::IfLet {
                pattern,
                value,
                then_body,
                else_body,
                ..
            } => {
                self.expr(value, scope);
                let mut inner = scope.clone();
                self.pattern(pattern, &mut inner);
                self.nodes(then_body, &mut inner);
                if let Some(body) = else_body {
                    self.block(body, scope);
                }
            }
            Stmt::GuardLet {
                pattern,
                value,
                else_body,
                ..
            } => {
                self.expr(value, scope);
                self.block(else_body, scope);
                self.pattern(pattern, scope);
            }
            Stmt::While {
                condition, body, ..
            } => {
                self.expr(condition, scope);
                self.block(body, scope);
            }
            Stmt::For {
                init,
                condition,
                update,
                body,
                ..
            } => {
                let mut inner = scope.clone();
                self.decl(init, &mut inner);
                self.expr(condition, &inner);
                self.stmt(update, &mut inner);
                self.nodes(body, &mut inner);
            }
            Stmt::ForEach {
                var_name,
                expr,
                body,
                ..
            } => {
                self.expr(expr, scope);
                let mut inner = scope.clone();
                inner.insert(var_name.clone());
                self.nodes(body, &mut inner);
            }
            Stmt::Match {
                expr,
                arms,
                default,
                ..
            } => {
                self.expr(expr, scope);
                for arm in arms {
                    let mut inner = scope.clone();
                    self.pattern(&mut arm.value, &mut inner);
                    for pattern in &mut arm.alt_values {
                        self.pattern(pattern, &mut inner);
                    }
                    if let Some(guard) = &mut arm.guard {
                        self.expr(guard, &inner);
                    }
                    self.nodes(&mut arm.body, &mut inner);
                }
                if let Some(body) = default {
                    self.block(body, scope);
                }
            }
            Stmt::FieldAssign { expr, value, .. } => {
                self.expr(expr, scope);
                self.expr(value, scope);
            }
            Stmt::ArraySet {
                arr, index, value, ..
            } => {
                self.expr(arr, scope);
                self.expr(index, scope);
                self.expr(value, scope);
            }
            Stmt::Block { stmts, .. } | Stmt::Posponer { body: stmts, .. } => {
                self.block(stmts, scope)
            }
            Stmt::Destructure { targets, value, .. } => {
                self.expr(value, scope);
                scope.extend(targets.iter().map(|t| t.name.clone()));
            }
            Stmt::TryCatch {
                try_body,
                err_var,
                catch_body,
                ..
            } => {
                self.block(try_body, scope);
                let mut inner = scope.clone();
                inner.insert(err_var.clone());
                self.nodes(catch_body, &mut inner);
            }
            Stmt::Break { .. }
            | Stmt::Continue { .. }
            | Stmt::Import { .. }
            | Stmt::InlineAsm { .. }
            | Stmt::InlineC { .. }
            | Stmt::InlineRust { .. } => {}
        }
    }
    fn expr(&mut self, expr: &mut Expr, scope: &HashSet<String>) {
        match expr {
            Expr::Ident { name, span } => self.name(name, *span, scope),
            Expr::Binary { left, right, .. } => {
                self.expr(left, scope);
                self.expr(right, scope);
            }
            Expr::Range {
                start: left,
                end: right,
                ..
            } => {
                self.expr(left, scope);
                self.expr(right, scope);
            }
            Expr::Elvis {
                expr: left,
                default: right,
                ..
            } => {
                self.expr(left, scope);
                self.expr(right, scope);
            }
            Expr::Unary { operand: expr, .. }
            | Expr::Grouping { expr, .. }
            | Expr::Cast { expr, .. }
            | Expr::Exito { expr, .. }
            | Expr::Error { expr, .. }
            | Expr::Intentar { expr, .. }
            | Expr::Algun { expr, .. }
            | Expr::Esperar { expr, .. }
            | Expr::Comptime { expr, .. }
            | Expr::FieldAccess { expr, .. }
            | Expr::SafeFieldAccess { expr, .. }
            | Expr::TupleAccess { expr, .. } => self.expr(expr, scope),
            Expr::Call { callee, args, .. } => {
                self.expr(callee, scope);
                for arg in args {
                    self.expr(arg, scope);
                }
            }
            Expr::MethodCall { expr, args, .. } => {
                self.expr(expr, scope);
                for arg in args {
                    self.expr(arg, scope);
                }
            }
            Expr::List { items, .. }
            | Expr::Tuple { items, .. }
            | Expr::EnumCtor { args: items, .. } => {
                for item in items {
                    self.expr(item, scope);
                }
            }
            Expr::Index { expr, index, .. } => {
                self.expr(expr, scope);
                self.expr(index, scope);
            }
            Expr::Lambda { params, body, .. } => {
                let mut inner = scope.clone();
                self.params(params, &mut inner);
                self.nodes(body, &mut inner);
            }
            Expr::StructInit { fields, .. } => {
                for (_, value) in fields {
                    self.expr(value, scope);
                }
            }
            Expr::Ternary {
                condition,
                true_branch,
                false_branch,
                ..
            } => {
                self.expr(condition, scope);
                self.expr(true_branch, scope);
                self.expr(false_branch, scope);
            }
            Expr::Comprehension {
                expr,
                var_name,
                iter,
                condition,
                ..
            } => {
                self.expr(iter, scope);
                let mut inner = scope.clone();
                inner.insert(var_name.clone());
                self.expr(expr, &inner);
                if let Some(condition) = condition {
                    self.expr(condition, &inner);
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
                self.expr(source, scope);
                let mut inner = scope.clone();
                inner.insert(var_name.clone());
                if let Some(value) = where_clause {
                    self.expr(value, &inner);
                }
                if let Some(value) = order_by {
                    self.expr(value, &inner);
                }
                self.expr(select_expr, &inner);
            }
            Expr::Int { .. }
            | Expr::Float { .. }
            | Expr::Str { .. }
            | Expr::Bool { .. }
            | Expr::Ninguno { .. } => {}
        }
    }
}
