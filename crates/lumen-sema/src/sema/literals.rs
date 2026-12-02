//! Literal-list checking, without changing general dynamic assignability.
use super::*;

impl SemanticAnalyzer {
    /// Context applies only to literal structure; arbitrary expressions retain
    /// their inferred type and the existing `can_assign` checks at the caller.
    pub(super) fn analyze_for_target(&mut self, expr: &Expr, target: &TypeInfo) -> TypeInfo {
        let target = match target {
            TypeInfo::Prestado { inner, .. } | TypeInfo::Dueno(inner) => inner.as_ref(),
            other => other,
        };
        match (expr, target) {
            (Expr::Grouping { expr, .. }, _) => self.analyze_for_target(expr, target),
            (Expr::List { items, .. }, TypeInfo::Lista(inner)) if !has_type_var(inner) => {
                self.analyze_list_literal(items, Some(inner))
            }
            (Expr::List { items, .. }, TypeInfo::Numero) => {
                self.analyze_list_literal(items, Some(&TypeInfo::Numero))
            }
            (Expr::Tuple { items, .. }, TypeInfo::Tuple(types)) if items.len() == types.len() => {
                TypeInfo::Tuple(
                    items
                        .iter()
                        .zip(types)
                        .map(|(e, t)| self.analyze_for_target(e, t))
                        .collect(),
                )
            }
            (Expr::Algun { expr, span }, TypeInfo::Opcion(inner)) => {
                let t = self.analyze_for_target(expr, inner);
                self.non_void_payload(&t, *span);
                TypeInfo::Opcion(Box::new(t))
            }
            (Expr::Exito { expr, span }, TypeInfo::Resultado { ok, .. }) => {
                let t = self.analyze_for_target(expr, ok);
                self.non_void_payload(&t, *span);
                TypeInfo::Resultado {
                    ok: Box::new(t),
                    err: Box::new(TypeInfo::Void),
                }
            }
            (Expr::Error { expr, span }, TypeInfo::Resultado { err, .. }) => {
                let t = self.analyze_for_target(expr, err);
                self.non_void_payload(&t, *span);
                TypeInfo::Resultado {
                    ok: Box::new(TypeInfo::Void),
                    err: Box::new(t),
                }
            }
            _ => self.analyze_expr(expr),
        }
    }

    fn non_void_payload(&mut self, t: &TypeInfo, span: Span) {
        if *t == TypeInfo::Void {
            self.errors.push(SemError {
                code: "E064".into(),
                message: "El constructor requiere un valor no vacío".into(),
                span,
                suggestion: "Pasa un valor válido al constructor".into(),
            });
        }
    }

    pub(super) fn analyze_list_literal(
        &mut self,
        items: &[Expr],
        expected: Option<&TypeInfo>,
    ) -> TypeInfo {
        if let Some(expected) = expected {
            for (i, item) in items.iter().enumerate() {
                let actual = self.analyze_for_target(item, expected);
                if !can_assign(expected, &actual) {
                    self.list_element_error(i, item.span(), expected, &actual);
                }
            }
            // A contextual type also types empty literals. Recovery uses the
            // expected type after an error, never a runtime conversion.
            return TypeInfo::Lista(Box::new(expected.clone()));
        }
        let mut common = TypeInfo::Void;
        let mut observed = Vec::with_capacity(items.len());
        for item in items {
            let actual = self.analyze_expr(item);
            // Empty literal is a hole for this join, not an explicit dynamic
            // element. Otherwise [[], [1], ["x"]] could mask the conflict.
            let actual = if empty_literal(item) {
                TypeInfo::Lista(Box::new(TypeInfo::Void))
            } else {
                actual
            };
            if let Some(merged) = join_elements(&common, &actual) {
                common = merged;
            }
            observed.push(actual);
        }
        // Defer incompatibility diagnostics until every element was visited:
        // an explicitly dynamic value may occur last, not only first.
        for (i, (item, actual)) in items.iter().zip(&observed).enumerate() {
            if join_elements(&common, actual).is_none() {
                self.list_element_error(i, item.span(), &common, actual);
            }
        }
        TypeInfo::Lista(Box::new(fill_empty(common)))
    }

    fn list_element_error(
        &mut self,
        index: usize,
        span: Span,
        expected: &TypeInfo,
        actual: &TypeInfo,
    ) {
        self.errors.push(SemError {
            code: "E110".into(),
            message: format!("Elemento {} de lista incompatible: se esperaba {:?}, se obtuvo {:?}", index+1, expected, actual),
            span,
            suggestion: "Usa elementos compatibles o declara explícitamente lista<cualquiera> para una lista dinámica".into(),
        });
    }

    /// Known parameter contexts, before analyzing arguments. Generic inference
    /// still sees the argument's own type when T has not been instantiated.
    pub(super) fn list_call_contexts(&self, callee: &Expr, args: &[Type]) -> Vec<TypeInfo> {
        match callee {
            Expr::Ident { name, .. } => {
                if let Some((_, params, _, type_params)) = self.functions.get(name) {
                    if !type_params.is_empty() && args.is_empty() {
                        return vec![];
                    }
                    let subst: HashMap<_, _> = type_params
                        .iter()
                        .zip(args)
                        .map(|(n, t)| (n.clone(), self.type_to_info(t.clone())))
                        .collect();
                    params
                        .iter()
                        .map(|t| substitute_typevars(t, &subst))
                        .collect()
                } else if let Some(Symbol {
                    var_type: TypeInfo::Func { param_types, .. },
                    ..
                }) = self.lookup(name)
                {
                    param_types.clone()
                } else {
                    vec![]
                }
            }
            Expr::Lambda { params, .. } => params
                .iter()
                .map(|p| self.type_to_info(p.param_type.clone()))
                .collect(),
            _ => vec![],
        }
    }
}

fn has_type_var(t: &TypeInfo) -> bool {
    match t {
        TypeInfo::TypeVar(_) => true,
        TypeInfo::Lista(t)
        | TypeInfo::Opcion(t)
        | TypeInfo::Dueno(t)
        | TypeInfo::Prestado { inner: t, .. } => has_type_var(t),
        TypeInfo::Tuple(ts) => ts.iter().any(has_type_var),
        TypeInfo::Resultado { ok, err } => has_type_var(ok) || has_type_var(err),
        _ => false,
    }
}
fn empty_literal(e: &Expr) -> bool {
    match e {
        Expr::List { items, .. } => items.is_empty(),
        Expr::Grouping { expr, .. } => empty_literal(expr),
        _ => false,
    }
}
fn fill_empty(t: TypeInfo) -> TypeInfo {
    match t {
        TypeInfo::Void => TypeInfo::Numero,
        TypeInfo::Lista(t) => TypeInfo::Lista(Box::new(fill_empty(*t))),
        _ => t,
    }
}
fn join_elements(a: &TypeInfo, b: &TypeInfo) -> Option<TypeInfo> {
    use TypeInfo::*;
    if a == b {
        return Some(a.clone());
    }
    match (a, b) {
        (Void, t) | (t, Void) => Some(t.clone()),
        (Numero, _) | (_, Numero) => Some(Numero),
        (Entero, Decimal) | (Decimal, Entero) => Some(Decimal),
        (Lista(a), Lista(b)) => join_elements(a, b).map(|t| Lista(Box::new(t))),
        (Opcion(a), Opcion(b)) => join_elements(a, b).map(|t| Opcion(Box::new(t))),
        (Resultado { ok: a, err: b }, Resultado { ok: c, err: d }) => Some(Resultado {
            ok: Box::new(join_elements(a, c)?),
            err: Box::new(join_elements(b, d)?),
        }),
        (Tuple(a), Tuple(b)) if a.len() == b.len() => a
            .iter()
            .zip(b)
            .map(|(a, b)| join_elements(a, b))
            .collect::<Option<Vec<_>>>()
            .map(Tuple),
        _ if can_assign(a, b) && can_assign(b, a) => Some(a.clone()),
        _ => None,
    }
}
