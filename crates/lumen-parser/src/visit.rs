//! Exhaustive mutable traversal of AST child nodes.
//!
//! Structural field order, NOT runtime evaluation order. Override hooks for
//! scope-sensitive transformations and delegate to walk_* when appropriate.
//! Names, spans, operators and other scalar metadata are intentionally not
//! rewritten. Adding a variant or field requires updating these matches.
//! Loader prefixing and transitive-import resolution use scoped adapters over
//! this infrastructure. This visitor is not control-flow analysis.

use crate::ast::*;

pub trait VisitorMut {
    fn visit_program(&mut self, node: &mut [DeclOrStmt]) {
        walk_program(self, node);
    }
    fn visit_node(&mut self, node: &mut DeclOrStmt) {
        walk_node(self, node);
    }
    fn visit_decl(&mut self, node: &mut Decl) {
        walk_decl(self, node);
    }
    fn visit_stmt(&mut self, node: &mut Stmt) {
        walk_stmt(self, node);
    }
    fn visit_expr(&mut self, node: &mut Expr) {
        walk_expr(self, node);
    }
    fn visit_type(&mut self, node: &mut Type) {
        walk_type(self, node);
    }
    fn visit_param(&mut self, node: &mut Param) {
        walk_param(self, node);
    }
    fn visit_field(&mut self, node: &mut StructField) {
        walk_field(self, node);
    }
    fn visit_variant(&mut self, node: &mut EnumVariant) {
        walk_variant(self, node);
    }
    fn visit_trait_method(&mut self, node: &mut TraitMethod) {
        walk_trait_method(self, node);
    }
    fn visit_associated_type(&mut self, node: &mut AssociatedType) {
        walk_associated_type(self, node);
    }
    fn visit_impl_associated_type(&mut self, node: &mut ImplAssociatedType) {
        walk_impl_associated_type(self, node);
    }
    fn visit_target(&mut self, node: &mut DestructureTarget) {
        walk_target(self, node);
    }
    fn visit_arm(&mut self, node: &mut MatchArm) {
        walk_arm(self, node);
    }
}

pub fn walk_program<V: VisitorMut + ?Sized>(v: &mut V, nodes: &mut [DeclOrStmt]) {
    for node in nodes {
        v.visit_node(node);
    }
}

pub fn walk_node<V: VisitorMut + ?Sized>(v: &mut V, node: &mut DeclOrStmt) {
    match node {
        DeclOrStmt::Decl(child) => {
            v.visit_decl(child);
        }
        DeclOrStmt::Stmt(child) => {
            v.visit_stmt(child);
        }
    }
}

pub fn walk_decl<V: VisitorMut + ?Sized>(v: &mut V, node: &mut Decl) {
    match node {
        Decl::Variable {
            var_type,
            name: _,
            init,
            span: _,
        } => {
            v.visit_type(var_type);
            if let Some(child0) = init {
                v.visit_expr(child0);
            }
        }
        Decl::Destructure {
            targets,
            init,
            span: _,
        } => {
            for child0 in targets {
                v.visit_target(child0);
            }
            v.visit_expr(init);
        }
        Decl::Function {
            return_type,
            name: _,
            params,
            body,
            type_params: _,
            type_param_bounds: _,
            is_async: _,
            span: _,
        } => {
            v.visit_type(return_type);
            for child0 in params {
                v.visit_param(child0);
            }
            for child0 in body {
                v.visit_node(child0);
            }
        }
        Decl::Struct {
            name: _,
            fields,
            type_params: _,
            type_param_bounds: _,
            span: _,
        } => {
            for child0 in fields {
                v.visit_field(child0);
            }
        }
        Decl::Enum {
            name: _,
            variants,
            span: _,
        } => {
            for child0 in variants {
                v.visit_variant(child0);
            }
        }
        Decl::Const {
            var_type,
            name: _,
            value,
            span: _,
        } => {
            v.visit_type(var_type);
            v.visit_expr(value);
        }
        Decl::Rasgo {
            name: _,
            methods,
            associated_types,
            span: _,
        } => {
            for child0 in methods {
                v.visit_trait_method(child0);
            }
            for child0 in associated_types {
                v.visit_associated_type(child0);
            }
        }
        Decl::ImplRasgo {
            trait_name: _,
            target_type,
            associated_types,
            methods,
            span: _,
        } => {
            v.visit_type(target_type);
            for child0 in associated_types {
                v.visit_impl_associated_type(child0);
            }
            for child0 in methods {
                v.visit_decl(child0);
            }
        }
    }
}

pub fn walk_stmt<V: VisitorMut + ?Sized>(v: &mut V, node: &mut Stmt) {
    match node {
        Stmt::Assignment {
            name: _,
            value,
            span: _,
        } => {
            v.visit_expr(value);
        }
        Stmt::If {
            condition,
            then_body,
            else_body,
            span: _,
        } => {
            v.visit_expr(condition);
            for child0 in then_body {
                v.visit_node(child0);
            }
            if let Some(child0) = else_body {
                for child1 in child0 {
                    v.visit_node(child1);
                }
            }
        }
        Stmt::IfLet {
            pattern,
            value,
            then_body,
            else_body,
            span: _,
        } => {
            v.visit_expr(pattern);
            v.visit_expr(value);
            for child0 in then_body {
                v.visit_node(child0);
            }
            if let Some(child0) = else_body {
                for child1 in child0 {
                    v.visit_node(child1);
                }
            }
        }
        Stmt::GuardLet {
            pattern,
            value,
            else_body,
            span: _,
        } => {
            v.visit_expr(pattern);
            v.visit_expr(value);
            for child0 in else_body {
                v.visit_node(child0);
            }
        }
        Stmt::While {
            condition,
            body,
            span: _,
        } => {
            v.visit_expr(condition);
            for child0 in body {
                v.visit_node(child0);
            }
        }
        Stmt::For {
            init,
            condition,
            update,
            body,
            span: _,
        } => {
            v.visit_decl(init);
            v.visit_expr(condition);
            v.visit_stmt(update);
            for child0 in body {
                v.visit_node(child0);
            }
        }
        Stmt::Return { value, span: _ } => {
            if let Some(child0) = value {
                v.visit_expr(child0);
            }
        }
        Stmt::Break { label: _, span: _ } => {}
        Stmt::Continue { label: _, span: _ } => {}
        Stmt::Match {
            expr,
            arms,
            default,
            span: _,
        } => {
            v.visit_expr(expr);
            for child0 in arms {
                v.visit_arm(child0);
            }
            if let Some(child0) = default {
                for child1 in child0 {
                    v.visit_node(child1);
                }
            }
        }
        Stmt::Expr { expr, span: _ } => {
            v.visit_expr(expr);
        }
        Stmt::FieldAssign {
            expr,
            field: _,
            value,
            span: _,
        } => {
            v.visit_expr(expr);
            v.visit_expr(value);
        }
        Stmt::ArraySet {
            arr,
            index,
            value,
            span: _,
        } => {
            v.visit_expr(arr);
            v.visit_expr(index);
            v.visit_expr(value);
        }
        Stmt::Block { stmts, span: _ } => {
            for child0 in stmts {
                v.visit_node(child0);
            }
        }
        Stmt::Import {
            path: _,
            alias: _,
            span: _,
        } => {}
        Stmt::ForEach {
            var_name: _,
            expr,
            body,
            span: _,
        } => {
            v.visit_expr(expr);
            for child0 in body {
                v.visit_node(child0);
            }
        }
        Stmt::Destructure {
            targets,
            value,
            span: _,
        } => {
            for child0 in targets {
                v.visit_target(child0);
            }
            v.visit_expr(value);
        }
        Stmt::Posponer { body, span: _ } => {
            for child0 in body {
                v.visit_node(child0);
            }
        }
        Stmt::TryCatch {
            try_body,
            err_var: _,
            catch_body,
            span: _,
        } => {
            for child0 in try_body {
                v.visit_node(child0);
            }
            for child0 in catch_body {
                v.visit_node(child0);
            }
        }
        Stmt::InlineAsm { code: _, span: _ } => {}
        Stmt::InlineC { code: _, span: _ } => {}
        Stmt::InlineRust { code: _, span: _ } => {}
    }
}

pub fn walk_expr<V: VisitorMut + ?Sized>(v: &mut V, node: &mut Expr) {
    match node {
        Expr::Int { value: _, span: _ } => {}
        Expr::Float { value: _, span: _ } => {}
        Expr::Str { value: _, span: _ } => {}
        Expr::Bool { value: _, span: _ } => {}
        Expr::Ident { name: _, span: _ } => {}
        Expr::Binary {
            op: _,
            left,
            right,
            resolved_method: _,
            span: _,
        } => {
            v.visit_expr(left);
            v.visit_expr(right);
        }
        Expr::Unary {
            op: _,
            operand,
            span: _,
        } => {
            v.visit_expr(operand);
        }
        Expr::Call {
            callee,
            args,
            type_args,
            span: _,
        } => {
            v.visit_expr(callee);
            for child0 in args {
                v.visit_expr(child0);
            }
            for child0 in type_args {
                v.visit_type(child0);
            }
        }
        Expr::Grouping { expr, span: _ } => {
            v.visit_expr(expr);
        }
        Expr::Cast {
            expr,
            cast_type,
            span: _,
        } => {
            v.visit_expr(expr);
            v.visit_type(cast_type);
        }
        Expr::List { items, span: _ } => {
            for child0 in items {
                v.visit_expr(child0);
            }
        }
        Expr::Range {
            start,
            end,
            inclusive: _,
            span: _,
        } => {
            v.visit_expr(start);
            v.visit_expr(end);
        }
        Expr::Index {
            expr,
            index,
            span: _,
        } => {
            v.visit_expr(expr);
            v.visit_expr(index);
        }
        Expr::MethodCall {
            expr,
            method: _,
            args,
            resolved_func: _,
            span: _,
        } => {
            v.visit_expr(expr);
            for child0 in args {
                v.visit_expr(child0);
            }
        }
        Expr::Lambda {
            params,
            body,
            span: _,
        } => {
            for child0 in params {
                v.visit_param(child0);
            }
            for child0 in body {
                v.visit_node(child0);
            }
        }
        Expr::StructInit {
            struct_name: _,
            fields,
            type_args,
            span: _,
        } => {
            for child0 in fields {
                v.visit_expr(&mut child0.1);
            }
            for child0 in type_args {
                v.visit_type(child0);
            }
        }
        Expr::FieldAccess {
            expr,
            field: _,
            span: _,
        } => {
            v.visit_expr(expr);
        }
        Expr::Exito { expr, span: _ } => {
            v.visit_expr(expr);
        }
        Expr::Error { expr, span: _ } => {
            v.visit_expr(expr);
        }
        Expr::Intentar { expr, span: _ } => {
            v.visit_expr(expr);
        }
        Expr::Algun { expr, span: _ } => {
            v.visit_expr(expr);
        }
        Expr::Ninguno { span: _ } => {}
        Expr::EnumCtor {
            enum_name: _,
            variant: _,
            args,
            span: _,
        } => {
            for child0 in args {
                v.visit_expr(child0);
            }
        }
        Expr::Tuple { items, span: _ } => {
            for child0 in items {
                v.visit_expr(child0);
            }
        }
        Expr::TupleAccess {
            expr,
            index: _,
            span: _,
        } => {
            v.visit_expr(expr);
        }
        Expr::Ternary {
            condition,
            true_branch,
            false_branch,
            span: _,
        } => {
            v.visit_expr(condition);
            v.visit_expr(true_branch);
            v.visit_expr(false_branch);
        }
        Expr::Esperar { expr, span: _ } => {
            v.visit_expr(expr);
        }
        Expr::SafeFieldAccess {
            expr,
            field: _,
            span: _,
        } => {
            v.visit_expr(expr);
        }
        Expr::Elvis {
            expr,
            default,
            span: _,
        } => {
            v.visit_expr(expr);
            v.visit_expr(default);
        }
        Expr::Comprehension {
            expr,
            var_name: _,
            iter,
            condition,
            span: _,
        } => {
            v.visit_expr(expr);
            v.visit_expr(iter);
            if let Some(child0) = condition {
                v.visit_expr(child0);
            }
        }
        Expr::Query {
            var_name: _,
            source,
            where_clause,
            order_by,
            descending: _,
            select_expr,
            span: _,
        } => {
            v.visit_expr(source);
            if let Some(child0) = where_clause {
                v.visit_expr(child0);
            }
            if let Some(child0) = order_by {
                v.visit_expr(child0);
            }
            v.visit_expr(select_expr);
        }
        Expr::Comptime { expr, span: _ } => {
            v.visit_expr(expr);
        }
    }
}

pub fn walk_type<V: VisitorMut + ?Sized>(v: &mut V, node: &mut Type) {
    match node {
        Type::Vacio => {}
        Type::Numero => {}
        Type::Entero => {}
        Type::Decimal => {}
        Type::Texto => {}
        Type::Booleano => {}
        Type::Lista(child) => {
            v.visit_type(child);
        }
        Type::Func {
            param_types,
            return_type,
        } => {
            for child0 in param_types {
                v.visit_type(child0);
            }
            v.visit_type(return_type);
        }
        Type::Struct(_) => {}
        Type::GenericStruct { name: _, args } => {
            for child0 in args {
                v.visit_type(child0);
            }
        }
        Type::Resultado { ok, err } => {
            v.visit_type(ok);
            v.visit_type(err);
        }
        Type::Opcion(child) => {
            v.visit_type(child);
        }
        Type::Tuple(child) => {
            for child0 in child {
                v.visit_type(child0);
            }
        }
        Type::ImplTrait(_) => {}
        Type::Prestado { inner, mutable: _ } => {
            v.visit_type(inner);
        }
        Type::Dueno(child) => {
            v.visit_type(child);
        }
    }
}

pub fn walk_param<V: VisitorMut + ?Sized>(v: &mut V, node: &mut Param) {
    let Param {
        param_type,
        name: _,
        default,
        span: _,
    } = node;
    v.visit_type(param_type);
    if let Some(child0) = default {
        v.visit_expr(child0);
    }
}

pub fn walk_field<V: VisitorMut + ?Sized>(v: &mut V, node: &mut StructField) {
    let StructField {
        field_type,
        name: _,
        span: _,
    } = node;
    v.visit_type(field_type);
}

pub fn walk_variant<V: VisitorMut + ?Sized>(v: &mut V, node: &mut EnumVariant) {
    let EnumVariant {
        name: _,
        types,
        span: _,
    } = node;
    for child0 in types {
        v.visit_type(child0);
    }
}

pub fn walk_trait_method<V: VisitorMut + ?Sized>(v: &mut V, node: &mut TraitMethod) {
    let TraitMethod {
        name: _,
        params,
        return_type,
    } = node;
    for child0 in params {
        v.visit_param(child0);
    }
    v.visit_type(return_type);
}

pub fn walk_associated_type<V: VisitorMut + ?Sized>(v: &mut V, node: &mut AssociatedType) {
    let AssociatedType {
        name: _,
        default,
        span: _,
    } = node;
    if let Some(child0) = default {
        v.visit_type(child0);
    }
}

pub fn walk_impl_associated_type<V: VisitorMut + ?Sized>(v: &mut V, node: &mut ImplAssociatedType) {
    let ImplAssociatedType {
        name: _,
        target_type,
        span: _,
    } = node;
    v.visit_type(target_type);
}

pub fn walk_target<V: VisitorMut + ?Sized>(v: &mut V, node: &mut DestructureTarget) {
    let DestructureTarget {
        var_type,
        name: _,
        span: _,
    } = node;
    if let Some(child0) = var_type {
        v.visit_type(child0);
    }
}

pub fn walk_arm<V: VisitorMut + ?Sized>(v: &mut V, node: &mut MatchArm) {
    let MatchArm {
        value,
        guard,
        body,
        alt_values,
        span: _,
    } = node;
    v.visit_expr(value);
    if let Some(child0) = guard {
        v.visit_expr(child0);
    }
    for child0 in body {
        v.visit_node(child0);
    }
    for child0 in alt_values {
        v.visit_expr(child0);
    }
}
