//! Structural normal-exit analysis. A literal-true loop with no reachable
//! break cannot fall through (it returns or diverges); other loops may run zero
//! times. Nested functions and deferred bodies never establish an outer return.
use lumen_parser::ast::{DeclOrStmt, Expr, Stmt};

const NEXT: u8 = 1;
const RETURN: u8 = 2;
const BREAK: u8 = 4;
const CONTINUE: u8 = 8;
const LABELLED: u8 = 16;

pub(crate) fn always_returns(body: &[DeclOrStmt]) -> bool {
    exits(body) & (NEXT | BREAK | CONTINUE | LABELLED) == 0
}

fn exits(body: &[DeclOrStmt]) -> u8 {
    let mut result = NEXT;
    for node in body {
        if result & NEXT == 0 {
            break;
        }
        let next = match node {
            DeclOrStmt::Stmt(stmt) => stmt_exits(stmt),
            DeclOrStmt::Decl(_) => NEXT,
        };
        result = (result & !NEXT) | next;
    }
    result
}

fn stmt_exits(stmt: &Stmt) -> u8 {
    match stmt {
        Stmt::Return { .. } => RETURN,
        Stmt::Break { label: None, .. } => BREAK,
        Stmt::Continue { label: None, .. } => CONTINUE,
        // Labels need target-aware CFG resolution: never assume a nested loop
        // consumes a transfer meant for an outer one.
        Stmt::Break { .. } | Stmt::Continue { .. } => LABELLED,
        Stmt::Block { stmts, .. } => exits(stmts),
        Stmt::If {
            then_body,
            else_body,
            ..
        }
        | Stmt::IfLet {
            then_body,
            else_body,
            ..
        } => exits(then_body) | else_body.as_ref().map_or(NEXT, |other| exits(other)),
        Stmt::GuardLet { else_body, .. } => NEXT | exits(else_body),
        Stmt::Match { arms, default, .. } => arms.iter().fold(
            default.as_ref().map_or(NEXT, |other| exits(other)),
            |result, arm| result | exits(&arm.body),
        ),
        Stmt::TryCatch {
            try_body,
            catch_body,
            ..
        } => exits(try_body) | exits(catch_body),
        Stmt::While {
            condition, body, ..
        } => {
            let inner = exits(body);
            if matches!(condition.as_ref(), Expr::Bool { value: true, .. }) {
                (inner & (RETURN | LABELLED))
                    | if inner & (BREAK | LABELLED) != 0 {
                        NEXT
                    } else {
                        0
                    }
            } else {
                NEXT | (inner & (RETURN | LABELLED))
            }
        }
        Stmt::For { body, .. } | Stmt::ForEach { body, .. } => {
            NEXT | (exits(body) & (RETURN | LABELLED))
        }
        _ => NEXT,
    }
}

/// Resolve the same receiver in parameter and return positions. This is scoped
/// to a cloned method signature, never a rewrite of the user's AST/body.
pub(crate) fn resolve_method_type(
    typ: &mut lumen_parser::Type,
    target: &lumen_parser::Type,
    associated: &[lumen_parser::ImplAssociatedType],
) {
    use lumen_parser::visit::{walk_type, VisitorMut};
    use lumen_parser::Type;
    struct Resolve<'a> {
        target: &'a Type,
        associated: &'a [lumen_parser::ImplAssociatedType],
    }
    impl VisitorMut for Resolve<'_> {
        fn visit_type(&mut self, typ: &mut Type) {
            if let Type::Struct(name) = typ {
                if matches!(name.as_str(), "Self" | "self" | "este")
                    || name.ends_with("_Self")
                    || name.ends_with("_self")
                    || name.ends_with("_este")
                {
                    *typ = self.target.clone();
                    return;
                }
                if let Some(assoc) = self.associated.iter().find(|a| &a.name == name) {
                    *typ = assoc.target_type.clone();
                    return;
                }
            }
            walk_type(self, typ);
        }
    }
    Resolve { target, associated }.visit_type(typ);
}
