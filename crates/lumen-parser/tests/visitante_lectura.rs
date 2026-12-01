//! Serialized fixtures plus a JSON-tree oracle cover AST variants/child edges.
use lumen_parser::{ast::*, visit_ref::*};
use serde::Serialize;
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::PathBuf,
};

type Counts = BTreeMap<String, usize>;

fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/gramatica")
}

fn inventory() -> BTreeMap<String, Vec<String>> {
    serde_json::from_str(&fs::read_to_string(fixtures_dir().join("ast-inventario.json")).unwrap())
        .unwrap()
}

fn tag<T: Serialize>(node: &T) -> String {
    match serde_json::to_value(node).unwrap() {
        Value::String(name) => name,
        Value::Object(map) => {
            assert_eq!(map.len(), 1);
            map.keys().next().unwrap().clone()
        }
        other => panic!("Expected serialized enum, got {other}"),
    }
}

#[derive(Default)]
struct Counter(Counts);
impl Counter {
    fn record<T: Serialize>(&mut self, node: &T) {
        *self.0.entry(tag(node)).or_default() += 1;
    }
}
impl Visitor for Counter {
    fn visit_node(&mut self, node: &DeclOrStmt) {
        self.record(node);
        walk_node(self, node);
    }
    fn visit_decl(&mut self, node: &Decl) {
        self.record(node);
        walk_decl(self, node);
    }
    fn visit_stmt(&mut self, node: &Stmt) {
        self.record(node);
        walk_stmt(self, node);
    }
    fn visit_expr(&mut self, node: &Expr) {
        self.record(node);
        walk_expr(self, node);
    }
    fn visit_type(&mut self, node: &Type) {
        self.record(node);
        walk_type(self, node);
    }
}

// A serialization-tree oracle, not a second call into the walker. Fixture names
// and text use "marker", never a Type unit-variant name. Spans/operators are
// scalars and deliberately outside traversal's child-node contract.
fn serialized_counts(
    value: &Value,
    tags: &BTreeSet<String>,
    units: &BTreeSet<String>,
    result: &mut Counts,
) {
    match value {
        Value::String(s) if units.contains(s) => {
            *result.entry(s.clone()).or_default() += 1;
        }
        Value::Array(items) => {
            for item in items {
                serialized_counts(item, tags, units, result);
            }
        }
        Value::Object(map) => {
            if map.len() == 1 {
                let name = map.keys().next().unwrap();
                if tags.contains(name) {
                    *result.entry(name.clone()).or_default() += 1;
                }
            }
            for child in map.values() {
                serialized_counts(child, tags, units, result);
            }
        }
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
    }
}

fn run_fixture(fixture: &Value) -> (Value, Counts) {
    let mut counter = Counter::default();
    let ast = fixture["ast"].clone();
    macro_rules! visit {
        ($ty:ty, $method:ident) => {{
            let value: $ty = serde_json::from_value(ast).unwrap();
            counter.$method(&value);
            serde_json::to_value(value).unwrap()
        }};
    }
    let after = match fixture["group"].as_str().unwrap() {
        "DeclOrStmt" => visit!(DeclOrStmt, visit_node),
        "Decl" => visit!(Decl, visit_decl),
        "Stmt" => visit!(Stmt, visit_stmt),
        "Expr" => visit!(Expr, visit_expr),
        "Type" => visit!(Type, visit_type),
        other => panic!("Unknown fixture group {other}"),
    };
    (after, counter.0)
}

#[test]
fn lectura_cada_variante_y_cada_hijo_sin_alterar_el_arbol() {
    let fixtures: Vec<Value> = serde_json::from_str(
        &fs::read_to_string(fixtures_dir().join("ast-variantes.json")).unwrap(),
    )
    .unwrap();
    let inventory = inventory();
    let tags: BTreeSet<String> = inventory.values().flatten().cloned().collect();
    let units: BTreeSet<String> = ["Vacio", "Numero", "Entero", "Decimal", "Texto", "Booleano"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    let mut covered: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for fixture in &fixtures {
        let group = fixture["group"].as_str().unwrap().to_string();
        let variant = fixture["variant"].as_str().unwrap().to_string();
        assert!(
            covered.entry(group).or_default().insert(variant.clone()),
            "Duplicate fixture {variant}"
        );
        let mut expected = Counts::new();
        serialized_counts(&fixture["ast"], &tags, &units, &mut expected);
        let (after, actual) = run_fixture(fixture);
        assert_eq!(fixture["ast"], after, "No-op walker changed {variant}");
        assert_eq!(
            expected, actual,
            "Missing or duplicated child traversal in {variant}"
        );
    }
    for (group, variants) in inventory {
        assert_eq!(
            covered[&group],
            variants.into_iter().collect(),
            "Missing fixtures for {group}"
        );
    }
}

#[test]
fn lectura_defaults_y_cuerpos_en_orden_estructural() {
    #[derive(Default)]
    struct Names(Vec<String>);
    impl Visitor for Names {
        fn visit_expr(&mut self, expr: &Expr) {
            if let Expr::Ident { name, .. } = expr {
                self.0.push(name.clone());
            }
            walk_expr(self, expr);
        }
    }
    let source = "funcion entero f(entero x=g(7)){sea h=funcion(entero y=q(2)){retornar y+x;};retornar h(x);}";
    let (tokens, errors) = lumen_lexer::Lexer::new(source).tokenize();
    assert!(errors.is_empty());
    let (ast, errors) = lumen_parser::Parser::new(tokens).parse();
    assert!(errors.is_empty(), "{errors:?}");
    let before = serde_json::to_value(&ast).unwrap();
    let mut names = Names::default();
    names.visit_program(&ast);
    assert_eq!(names.0, ["g", "q", "y", "x", "h", "x"]);
    assert_eq!(before, serde_json::to_value(&ast).unwrap());
}
