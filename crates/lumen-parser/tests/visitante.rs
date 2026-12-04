//! Independent serialized fixtures cover every AST enum variant and child edge.
use lumen_parser::{ast::*, visit::*};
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
impl VisitorMut for Counter {
    fn visit_node(&mut self, node: &mut DeclOrStmt) {
        self.record(node);
        walk_node(self, node);
    }
    fn visit_decl(&mut self, node: &mut Decl) {
        self.record(node);
        walk_decl(self, node);
    }
    fn visit_stmt(&mut self, node: &mut Stmt) {
        self.record(node);
        walk_stmt(self, node);
    }
    fn visit_expr(&mut self, node: &mut Expr) {
        self.record(node);
        walk_expr(self, node);
    }
    fn visit_type(&mut self, node: &mut Type) {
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
            let mut value: $ty = serde_json::from_value(ast).unwrap();
            counter.$method(&mut value);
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
fn cada_variante_y_cada_hijo_se_visitan_sin_alterar_el_arbol() {
    let fixtures: Vec<Value> = serde_json::from_str(
        &fs::read_to_string(fixtures_dir().join("ast-variantes.json")).unwrap(),
    )
    .unwrap();
    let inventory = inventory();
    let tags: BTreeSet<String> = inventory.values().flatten().cloned().collect();
    let units: BTreeSet<String> = ["Numero", "Entero", "Decimal", "Texto", "Booleano"]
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
fn inventario_de_fixtures_coincide_con_los_enums_del_codigo() {
    // En Windows el checkout es CRLF: include_str! trae \r\n y los
    // split_once con \n no matchean — normalizamos a LF.
    let source = include_str!("../src/ast.rs").replace("\r\n", "\n");
    for (name, expected) in inventory() {
        let prefix = format!("pub enum {name} {{\n");
        let body = source
            .split_once(&prefix)
            .unwrap()
            .1
            .split_once("\n}")
            .unwrap()
            .0;
        let actual: Vec<String> = body
            .lines()
            .filter_map(|line| {
                let rest = line.strip_prefix("    ")?;
                if !rest.starts_with(|c: char| c.is_ascii_uppercase()) {
                    return None;
                }
                Some(
                    rest.split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
                        .next()
                        .unwrap()
                        .to_string(),
                )
            })
            .collect();
        assert_eq!(
            expected, actual,
            "Update fixtures and traversal for enum {name}"
        );
    }
}

#[test]
fn los_hooks_mutables_alcanzan_defaults_tipos_y_cuerpos_anidados() {
    struct Edit;
    impl VisitorMut for Edit {
        fn visit_expr(&mut self, node: &mut Expr) {
            walk_expr(self, node);
            if let Expr::Int { value, .. } = node {
                *value += 1;
            }
        }
        fn visit_type(&mut self, node: &mut Type) {
            walk_type(self, node);
            if *node == Type::Entero {
                *node = Type::Decimal;
            }
        }
    }
    let source = "funcion entero f(entero x = 7) { sea g=funcion(entero y) { retornar y+2; }; retornar x+3; }";
    let (tokens, errors) = lumen_lexer::Lexer::new(source).tokenize();
    assert!(errors.is_empty());
    let (mut ast, errors) = lumen_parser::Parser::new(tokens).parse();
    assert!(errors.is_empty(), "{errors:?}");
    Edit.visit_program(&mut ast);
    let json = serde_json::to_value(ast).unwrap();
    let function = &json[0]["Decl"]["Function"];
    assert_eq!(function["return_type"], "Decimal");
    assert_eq!(function["params"][0]["param_type"], "Decimal");
    assert_eq!(function["params"][0]["default"]["Int"]["value"], 8);
    assert_eq!(
        function["body"][0]["Decl"]["Variable"]["init"]["Lambda"]["params"][0]["param_type"],
        "Decimal"
    );
    assert_eq!(
        function["body"][0]["Decl"]["Variable"]["init"]["Lambda"]["body"][0]["Stmt"]["Return"]
            ["value"]["Binary"]["right"]["Int"]["value"],
        3
    );
}
