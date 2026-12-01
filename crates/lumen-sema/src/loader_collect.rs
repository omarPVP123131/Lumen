//! Read-only loader collectors. These are deliberately NOT general symbol
//! resolution/pattern validation: preserve the frozen loader's shallow module
//! boundary and selective pattern edges, including historical omissions.
use lumen_parser::{
    ast::*,
    visit_ref::{walk_expr, Visitor},
};
use std::collections::HashSet;

pub(super) fn module_names(program: &[DeclOrStmt]) -> HashSet<String> {
    let mut collector = ModuleNames(HashSet::new());
    collector.visit_program(program);
    collector.0
}

pub(super) fn pattern_names(expr: &Expr, names: &mut HashSet<String>) {
    PatternNames(names).visit_expr(expr);
}

struct ModuleNames(HashSet<String>);

impl Visitor for ModuleNames {
    fn visit_decl(&mut self, decl: &Decl) {
        match decl {
            Decl::Variable { name, .. }
            | Decl::Const { name, .. }
            | Decl::Function { name, .. }
            | Decl::Struct { name, .. }
            | Decl::Rasgo { name, .. } => {
                self.0.insert(name.clone());
                // Do not walk initializers, signatures, fields or bodies.
            }
            Decl::Enum { name, variants, .. } => {
                self.0.insert(name.clone());
                for variant in variants {
                    self.visit_variant(variant);
                }
            }
            Decl::Destructure { targets, .. } => {
                for target in targets {
                    self.visit_target(target);
                }
            }
            Decl::ImplRasgo { .. } => {}
        }
    }

    fn visit_variant(&mut self, variant: &EnumVariant) {
        self.0.insert(variant.name.clone());
    }

    fn visit_target(&mut self, target: &DestructureTarget) {
        if target.name != "_" {
            self.0.insert(target.name.clone());
        }
    }

    fn visit_stmt(&mut self, stmt: &Stmt) {
        match stmt {
            Stmt::Assignment { name, .. } => {
                self.0.insert(name.clone());
            }
            Stmt::If { .. }
            | Stmt::IfLet { .. }
            | Stmt::GuardLet { .. }
            | Stmt::While { .. }
            | Stmt::For { .. }
            | Stmt::Return { .. }
            | Stmt::Break { .. }
            | Stmt::Continue { .. }
            | Stmt::Match { .. }
            | Stmt::Expr { .. }
            | Stmt::FieldAssign { .. }
            | Stmt::ArraySet { .. }
            | Stmt::Block { .. }
            | Stmt::Import { .. }
            | Stmt::ForEach { .. }
            | Stmt::Destructure { .. }
            | Stmt::Posponer { .. }
            | Stmt::TryCatch { .. }
            | Stmt::InlineAsm { .. }
            | Stmt::InlineC { .. }
            | Stmt::InlineRust { .. } => {}
        }
    }
}

struct PatternNames<'a>(&'a mut HashSet<String>);

impl Visitor for PatternNames<'_> {
    fn visit_type(&mut self, _ty: &Type) {
        // Even type arguments inside a constructor are outside this collector.
    }

    fn visit_expr(&mut self, expr: &Expr) {
        match expr {
            Expr::Ident { name, .. } => {
                // Unlike declaration destructuring, '_' is an identifier here.
                self.0.insert(name.clone());
            }
            Expr::Call { args, .. } => {
                // The constructor/callee is not a binding.
                for arg in args {
                    self.visit_expr(arg);
                }
            }
            Expr::Algun { .. }
            | Expr::Exito { .. }
            | Expr::Error { .. }
            | Expr::EnumCtor { .. }
            | Expr::Tuple { .. }
            | Expr::StructInit { .. }
            | Expr::List { .. } => walk_expr(self, expr),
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
            | Expr::Comptime { .. } => {}
        }
    }
}
