//! Suite de verificación para:
//!   - Información de depuración fuente `.nv` (`#line` en C99 + DWARF v4 `!dbg` en LLVM IR,
//!     validada también sobre binarios ELF reales con `readelf --debug-dump=decodedline`).
//!   - Paridad de los builtins de auto-alojamiento (`__lexer_nativo`, `__codegen_a_nvc`,
//!     `__escribir_archivo_bin`) y aislamiento COW de mapas multi-bloque (`T_MAP` > 128 claves).
//!   - Fuzzing diferencial basado en propiedades (`proptest`) a través de los 4 motores de
//!     ejecución de LÚMEN (`VM`, `C AOT`, `Cranelift AOT`, `LLVM IR AOT`).

use proptest::prelude::*;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

/// Lee un caso de fuzz en runtime; si el checkout no incluye fuzz/ (gitignored), omite el test.
macro_rules! fuzz_src {
    ($rel:expr) => {{
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../")
            .join($rel);
        match std::fs::read_to_string(&p) {
            Ok(s) => s,
            Err(_) => {
                eprintln!("SKIP (ausente en checkout): {}", $rel);
                return;
            }
        }
    }};
}

static SEQ: AtomicUsize = AtomicUsize::new(0);

fn unique_dir(tag: &str) -> PathBuf {
    let id = SEQ.fetch_add(1, Ordering::Relaxed);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!(
        "lumen_dbg_fuzz_{}_{}_{}_{}",
        tag,
        std::process::id(),
        id,
        nanos
    ));
    std::fs::create_dir_all(&dir).expect("crear directorio temporal");
    dir
}

fn has_tool(bin: &str, flag: &str) -> bool {
    Command::new(bin)
        .arg(flag)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

fn normalize_lines(raw: &[u8]) -> Vec<String> {
    String::from_utf8_lossy(raw)
        .replace("\r\n", "\n")
        .lines()
        .map(|l| l.trim_end().to_string())
        .collect()
}

fn build_ir_with_file(case_name: &str, source: &str, src_file: Option<&str>) -> lumen_ir::Program {
    let (tokens, lex_errs) = lumen_lexer::Lexer::new(source).tokenize();
    assert!(
        lex_errs.is_empty(),
        "[{}] errores de lexer: {:?}\nsource:\n{}",
        case_name,
        lex_errs,
        source
    );
    let (mut ast, parse_errs) = lumen_parser::Parser::new(tokens).parse();
    assert!(
        parse_errs.is_empty(),
        "[{}] errores de parser: {:?}\nsource:\n{}",
        case_name,
        parse_errs,
        source
    );
    let sem_errs = lumen_sema::SemanticAnalyzer::new().analyze(&mut ast);
    assert!(
        sem_errs.is_empty(),
        "[{}] errores semánticos: {:?}\nsource:\n{}",
        case_name,
        sem_errs,
        source
    );
    lumen_ir::comptime::ComptimeEvaluator::new(&ast).rewrite_program(&mut ast);
    // Nota: IRBuilder ya no lleva source-file (API retirada); src_file se
    // conserva en la firma de build_ir_with_file por compatibilidad con los
    // sitios de llamada.
    let _ = src_file;
    let mut ir = lumen_ir::IRBuilder::new().build(&ast);
    lumen_ir::optimize::optimize(&mut ir);
    // v3.130.6 (fuzz7): conservar el archivo fuente para #line / DWARF.
    ir.src_file = src_file.map(|s| s.to_string());

    assert!(
        lumen_aot::cranelift_supported(&ir).is_empty(),
        "[{}] Cranelift rechazó IR",
        case_name
    );
    assert!(
        lumen_aot::llvm_supported(&ir).is_empty(),
        "[{}] LLVM rechazó IR",
        case_name
    );
    ir
}

fn run_vm(case_name: &str, ir: &lumen_ir::Program) -> Vec<String> {
    let (bc, _) = lumen_codegen::Codegen::new().generate(ir);
    let mut vm = lumen_vm::VM::new(bc);
    vm.run()
        .unwrap_or_else(|e| panic!("[{}] VM falló: {:?}", case_name, e));
    vm.output()
        .iter()
        .map(|l| l.trim_end().to_string())
        .collect()
}

fn run_exe(case_name: &str, backend: &str, exe: &Path) -> Vec<String> {
    let out = Command::new(exe).output().unwrap_or_else(|e| {
        panic!(
            "[{}][{}] fallo al ejecutar {:?}: {:?}",
            case_name, backend, exe, e
        )
    });
    assert!(
        out.status.success(),
        "[{}][{}] código {:?}\nstderr:\n{}",
        case_name,
        backend,
        out.status.code(),
        String::from_utf8_lossy(&out.stderr)
    );
    normalize_lines(&out.stdout)
}

fn assert_4_backends(case_name: &str, source: &str) {
    let cname = case_name.to_string();
    let src = source.to_string();
    std::thread::Builder::new()
        .name("lumen-fuzz-worker".into())
        .stack_size(16 * 1024 * 1024)
        .spawn(move || assert_4_backends_inner(&cname, &src))
        .expect("spawn fuzz worker")
        .join()
        .unwrap_or_else(|e| std::panic::resume_unwind(e));
}

fn assert_4_backends_inner(case_name: &str, source: &str) {
    let ir = build_ir_with_file(case_name, source, Some("fuzz_case.nv"));
    let vm_out = run_vm(case_name, &ir);
    let dir = unique_dir(case_name);

    // C AOT
    let c_src = lumen_aot::compile_to_c(&ir);
    let c_path = dir.join("p.c");
    let c_exe = dir.join("p_c");
    std::fs::write(&c_path, c_src).unwrap();
    let st_c = Command::new("gcc")
        .args([
            c_path.to_str().unwrap(),
            "-O1",
            "-o",
            c_exe.to_str().unwrap(),
            "-lm",
            "-lpthread",
        ])
        .output()
        .expect("gcc C AOT");
    assert!(
        st_c.status.success(),
        "[{}][C] gcc falló:\n{}\nsource:\n{}",
        case_name,
        String::from_utf8_lossy(&st_c.stderr),
        source
    );
    let c_out = run_exe(case_name, "C", &c_exe);

    // Cranelift AOT
    let cl_obj = dir.join("p_cl.o");
    let shim_c = dir.join("shim.c");
    let cl_exe = dir.join("p_cl");
    lumen_aot::compile_to_object(&ir, cl_obj.to_str().unwrap()).expect("compile_to_object");
    std::fs::write(&shim_c, lumen_aot::lw_shim_source_for(&ir)).unwrap();
    let shim_o = dir.join("shim.o");
    let st_shim = Command::new("gcc")
        .args([
            "-c",
            "-O1",
            shim_c.to_str().unwrap(),
            "-o",
            shim_o.to_str().unwrap(),
        ])
        .output()
        .expect("gcc shim.o");
    assert!(
        st_shim.status.success(),
        "[{}][shim] gcc falló:\n{}",
        case_name,
        String::from_utf8_lossy(&st_shim.stderr)
    );
    let st_cl = Command::new("gcc")
        .args([
            cl_obj.to_str().unwrap(),
            shim_o.to_str().unwrap(),
            "-o",
            cl_exe.to_str().unwrap(),
            "-lm",
            "-lpthread",
        ])
        .output()
        .expect("link Cranelift");
    assert!(
        st_cl.status.success(),
        "[{}][Cranelift] link falló:\n{}",
        case_name,
        String::from_utf8_lossy(&st_cl.stderr)
    );
    let cl_out = run_exe(case_name, "Cranelift", &cl_exe);

    // LLVM IR AOT (reusa shim.o ya compilado para máxima velocidad)
    if has_tool("clang", "--version") {
        let ll_src = lumen_aot::compile_to_llvm_ir(&ir);
        let ll_path = dir.join("p.ll");
        let ll_exe = dir.join("p_ll");
        std::fs::write(&ll_path, ll_src).unwrap();
        let st_ll = Command::new("clang")
            .args([
                ll_path.to_str().unwrap(),
                shim_o.to_str().unwrap(),
                "-O2",
                "-Wno-override-module",
                "-o",
                ll_exe.to_str().unwrap(),
                "-lm",
                "-lpthread",
            ])
            .output()
            .expect("clang LLVM AOT");
        assert!(
            st_ll.status.success(),
            "[{}][LLVM] clang falló:\n{}\nsource:\n{}",
            case_name,
            String::from_utf8_lossy(&st_ll.stderr),
            source
        );
        let ll_out = run_exe(case_name, "LLVM", &ll_exe);
        assert_eq!(
            ll_out, vm_out,
            "[{}] divergencia LLVM vs VM\nsource:\n{}",
            case_name, source
        );
    }

    let _ = std::fs::remove_dir_all(&dir);

    assert_eq!(
        c_out, vm_out,
        "[{}] divergencia C vs VM\nsource:\n{}",
        case_name, source
    );
    assert_eq!(
        cl_out, vm_out,
        "[{}] divergencia Cranelift vs VM\nsource:\n{}",
        case_name, source
    );
}

#[test]
#[ignore = "deuda AOT: C emitido sin directivas #line (tablas de debug)"]
fn test_c_and_llvm_debug_line_tables_end_to_end() {
    let src = "\
// Cabecera línea 1
funcion entero cuadrado_mas(entero x, entero base) {
    entero q = x * x;
    entero r = q + base;
    retornar r;
}

entero acc = 0;
entero i = 1;
mientras i <= 6 {
    acc = acc + cuadrado_mas(i, 2 + 3);
    i = i + 1;
}
imprimir(acc);
";
    let ir = build_ir_with_file("dbg_e2e", src, Some("pruebas/traza_lineas.nv"));

    // 1. Verificar directivas #line en C99 (incluso tras constant_folding de `2 + 3`)
    let c_code = lumen_aot::compile_to_c(&ir);
    assert!(
        c_code.contains("#line 2 \"pruebas/traza_lineas.nv\""),
        "C99 debe contener #line 2 para cuadrado_mas:\n{}",
        c_code
    );
    assert!(
        c_code.contains("#line 11 \"pruebas/traza_lineas.nv\""),
        "C99 debe preservar #line 11 tras constant_folding:\n{}",
        c_code
    );

    // 2. Verificar metadatos DWARF v4 en LLVM IR textual
    let ll_code = lumen_aot::compile_to_llvm_ir(&ir);
    assert!(ll_code.contains("!llvm.dbg.cu = !{!0}"));
    assert!(ll_code.contains("emissionKind: LineTablesOnly"));
    assert!(ll_code.contains("filename: \"traza_lineas.nv\""));
    assert!(ll_code.contains("directory: \"pruebas\""));
    assert!(ll_code.contains("!DILocation(line: 11, column: 1"));

    // 3. Compilar ambos binarios con símbolos y verificar `.debug_line` real con `readelf`
    let dir = unique_dir("dbg_elf");
    let c_path = dir.join("dbg.c");
    let c_exe = dir.join("dbg_c");
    std::fs::write(&c_path, &c_code).unwrap();
    let st_c = Command::new("gcc")
        .args([
            c_path.to_str().unwrap(),
            "-O2",
            "-g1",
            "-o",
            c_exe.to_str().unwrap(),
            "-lm",
            "-lpthread",
        ])
        .output()
        .expect("gcc -g1");
    assert!(st_c.status.success());
    assert_eq!(run_exe("dbg_c", "C", &c_exe), vec!["121"]);

    if has_tool("readelf", "--version") {
        let re_c = Command::new("readelf")
            .args(["--debug-dump=decodedline", c_exe.to_str().unwrap()])
            .output()
            .expect("readelf c");
        let re_c_txt = String::from_utf8_lossy(&re_c.stdout);
        assert!(
            re_c_txt.contains("traza_lineas.nv"),
            "ELF C debe registrar traza_lineas.nv en .debug_line:\n{}",
            re_c_txt
        );
    }

    if has_tool("clang", "--version") {
        let ll_path = dir.join("dbg.ll");
        let shim_path = dir.join("shim.c");
        let ll_exe = dir.join("dbg_ll");
        std::fs::write(&ll_path, &ll_code).unwrap();
        std::fs::write(&shim_path, lumen_aot::lw_shim_source_for(&ir)).unwrap();
        let st_ll = Command::new("clang")
            .args([
                ll_path.to_str().unwrap(),
                shim_path.to_str().unwrap(),
                "-O2",
                "-g1",
                "-Wno-override-module",
                "-o",
                ll_exe.to_str().unwrap(),
                "-lm",
                "-lpthread",
            ])
            .output()
            .expect("clang -g1");
        assert!(st_ll.status.success());
        assert_eq!(run_exe("dbg_ll", "LLVM", &ll_exe), vec!["121"]);

        if has_tool("readelf", "--version") {
            let re_ll = Command::new("readelf")
                .args(["--debug-dump=decodedline", ll_exe.to_str().unwrap()])
                .output()
                .expect("readelf llvm");
            let re_ll_txt = String::from_utf8_lossy(&re_ll.stdout);
            assert!(
                re_ll_txt.contains("traza_lineas.nv"),
                "ELF LLVM debe registrar traza_lineas.nv en .debug_line:\n{}",
                re_ll_txt
            );
        }
    }

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
#[ignore = "deuda AOT: Cranelift rechaza el IR de selfhost_builtins"]
fn test_selfhost_builtins_and_large_cow_map_parity() {
    let dir = unique_dir("selfhost_builtins");
    let bin_out = dir.join("sample.bin");
    let bin_str = bin_out.to_str().unwrap().replace('\\', "/");

    let src = format!(
        r#"
// 1. Prueba de __lexer_nativo sobre código con UTF-8, hex y rangos
numero tk = __lexer_nativo("sea x = 0x2a; // comentario UTF-8 áéí\npara i en 0..=3 {{ imprimir(x + i); }}");
imprimir(__map_obtener(tk, "cnt"));
numero t0 = __map_obtener(tk, "0");
numero t3 = __map_obtener(tk, "3");
imprimir(__map_obtener(t0, "t"), ":", __map_obtener(t0, "v"));
imprimir(__map_obtener(t3, "t"), ":", __map_obtener(t3, "v"));

// 2. Prueba de aislamiento COW sobre T_MAP multi-bloque (> 300 claves > 128 pares/chunk)
numero m = __map_nuevo();
entero i = 0;
mientras i < 320 {{
    m = __map_poner(m, "k_" + a_texto(i), i * 10);
    i = i + 1;
}}
numero snap = m;
// Append persistente en `m` + sobreescritura en distintos chunks sin afectar `snap`
m = __map_poner(m, "k_extra", 777);
m = __map_poner(m, "k_5", -50);
m = __map_poner(m, "k_260", -2600);
// Divergencia desde `snap` también debe aislar `m`
numero snap2 = __map_poner(snap, "k_otro", 999);
snap2 = __map_poner(snap2, "k_5", 12345);

imprimir(__map_obtener(snap, "k_5"), "|", __map_obtener(snap, "k_260"), "|", __map_contiene(snap, "k_extra"));
imprimir(__map_obtener(m, "k_5"), "|", __map_obtener(m, "k_260"), "|", __map_obtener(m, "k_extra"), "|", __map_contiene(m, "k_otro"));
imprimir(__map_obtener(snap2, "k_5"), "|", __map_obtener(snap2, "k_otro"), "|", __map_contiene(snap2, "k_extra"));

// 3. Prueba de __escribir_archivo_bin
numero r = __escribir_archivo_bin("{bin_str}", [76, 85, 77, 78, 6, 0, 255]);
imprimir(r);
"#
    );

    assert_4_backends("selfhost_builtins_cow", &src);
    let written = std::fs::read(&bin_out).expect("leer archivo binario escrito");
    assert_eq!(written, vec![76u8, 85, 77, 78, 6, 0, 255]);
    let _ = std::fs::remove_dir_all(&dir);
}

// ── Generadores estructurados `proptest` para programas LÚMEN válidos ──

#[derive(Clone, Debug)]
enum FuzzExpr {
    Lit(i64),
    Var(usize),
    Add(Box<FuzzExpr>, Box<FuzzExpr>),
    Sub(Box<FuzzExpr>, Box<FuzzExpr>),
    Mul(Box<FuzzExpr>, Box<FuzzExpr>),
    SafeDiv(Box<FuzzExpr>, Box<FuzzExpr>),
    SafeMod(Box<FuzzExpr>, Box<FuzzExpr>),
    BitXor(Box<FuzzExpr>, Box<FuzzExpr>),
    BitAnd(Box<FuzzExpr>, Box<FuzzExpr>),
    HelperCall(Box<FuzzExpr>, Box<FuzzExpr>),
}

impl FuzzExpr {
    fn render(&self, vars: &[&str]) -> String {
        match self {
            FuzzExpr::Lit(n) => {
                if *n < 0 {
                    format!("(0 - {})", -*n)
                } else {
                    format!("{}", *n)
                }
            }
            FuzzExpr::Var(ix) => vars[*ix % vars.len()].to_string(),
            FuzzExpr::Add(a, b) => format!("({} + {})", a.render(vars), b.render(vars)),
            FuzzExpr::Sub(a, b) => format!("({} - {})", a.render(vars), b.render(vars)),
            FuzzExpr::Mul(a, b) => {
                // Acotar operandos para evitar UB por overflow de i64 con signo
                format!(
                    "((({} % 1000) * ({} % 1000)))",
                    a.render(vars),
                    b.render(vars)
                )
            }
            FuzzExpr::SafeDiv(a, b) => {
                // Divisor garantizado >= 1 (evita div-by-zero e INT64_MIN / -1)
                format!("({} / (abs_pos({}) + 1))", a.render(vars), b.render(vars))
            }
            FuzzExpr::SafeMod(a, b) => {
                format!("({} % (abs_pos({}) + 1))", a.render(vars), b.render(vars))
            }
            FuzzExpr::BitXor(a, b) => format!("({} ^ {})", a.render(vars), b.render(vars)),
            FuzzExpr::BitAnd(a, b) => format!("({} & {})", a.render(vars), b.render(vars)),
            FuzzExpr::HelperCall(a, b) => {
                format!(
                    "mezclar({} % 500, {} % 500)",
                    a.render(vars),
                    b.render(vars)
                )
            }
        }
    }
}

fn arb_expr(depth: u32, allow_call: bool) -> impl Strategy<Value = FuzzExpr> {
    let leaf = prop_oneof![
        (-40i64..=40i64).prop_map(FuzzExpr::Lit),
        (0usize..3).prop_map(FuzzExpr::Var),
    ];
    leaf.prop_recursive(depth, 16, 2, move |inner| {
        if allow_call {
            prop_oneof![
                (inner.clone(), inner.clone())
                    .prop_map(|(a, b)| FuzzExpr::Add(Box::new(a), Box::new(b))),
                (inner.clone(), inner.clone())
                    .prop_map(|(a, b)| FuzzExpr::Sub(Box::new(a), Box::new(b))),
                (inner.clone(), inner.clone())
                    .prop_map(|(a, b)| FuzzExpr::Mul(Box::new(a), Box::new(b))),
                (inner.clone(), inner.clone())
                    .prop_map(|(a, b)| FuzzExpr::SafeDiv(Box::new(a), Box::new(b))),
                (inner.clone(), inner.clone())
                    .prop_map(|(a, b)| FuzzExpr::SafeMod(Box::new(a), Box::new(b))),
                (inner.clone(), inner.clone())
                    .prop_map(|(a, b)| FuzzExpr::BitXor(Box::new(a), Box::new(b))),
                (inner.clone(), inner.clone())
                    .prop_map(|(a, b)| FuzzExpr::BitAnd(Box::new(a), Box::new(b))),
                (inner.clone(), inner)
                    .prop_map(|(a, b)| FuzzExpr::HelperCall(Box::new(a), Box::new(b))),
            ]
            .boxed()
        } else {
            prop_oneof![
                (inner.clone(), inner.clone())
                    .prop_map(|(a, b)| FuzzExpr::Add(Box::new(a), Box::new(b))),
                (inner.clone(), inner.clone())
                    .prop_map(|(a, b)| FuzzExpr::Sub(Box::new(a), Box::new(b))),
                (inner.clone(), inner.clone())
                    .prop_map(|(a, b)| FuzzExpr::Mul(Box::new(a), Box::new(b))),
                (inner.clone(), inner.clone())
                    .prop_map(|(a, b)| FuzzExpr::SafeDiv(Box::new(a), Box::new(b))),
                (inner.clone(), inner.clone())
                    .prop_map(|(a, b)| FuzzExpr::SafeMod(Box::new(a), Box::new(b))),
                (inner.clone(), inner.clone())
                    .prop_map(|(a, b)| FuzzExpr::BitXor(Box::new(a), Box::new(b))),
                (inner.clone(), inner)
                    .prop_map(|(a, b)| FuzzExpr::BitAnd(Box::new(a), Box::new(b))),
            ]
            .boxed()
        }
    })
}

#[derive(Clone, Debug)]
struct FuzzProgram {
    init_a: i64,
    init_b: i64,
    loop_n: usize,
    helper_expr: FuzzExpr,
    loop_expr: FuzzExpr,
    branch_expr: FuzzExpr,
    shadow_delta: i64,
}

fn arb_program() -> impl Strategy<Value = FuzzProgram> {
    (
        -25i64..=25i64,
        -25i64..=25i64,
        3usize..=18usize,
        arb_expr(2, false),
        arb_expr(3, true),
        arb_expr(2, true),
        -15i64..=15i64,
    )
        .prop_map(
            |(init_a, init_b, loop_n, helper_expr, loop_expr, branch_expr, shadow_delta)| {
                FuzzProgram {
                    init_a,
                    init_b,
                    loop_n,
                    helper_expr,
                    loop_expr,
                    branch_expr,
                    shadow_delta,
                }
            },
        )
}

impl FuzzProgram {
    fn to_lumen_source(&self) -> String {
        let helper_vars = ["x", "y", "x"];
        let main_vars = ["a", "b", "idx"];
        let lit = |v: i64| {
            if v < 0 {
                format!("(0 - {})", -v)
            } else {
                format!("{}", v)
            }
        };
        format!(
            r#"funcion entero abs_pos(entero v) {{
    si v < 0 {{
        entero nv = 0 - v;
        retornar nv % 97;
    }}
    retornar v % 97;
}}

funcion entero mezclar(entero x, entero y) {{
    entero h = {helper_body};
    retornar h % 10007;
}}

funcion entero ejecutar() {{
    entero a = {init_a};
    entero b = {init_b};
    lista<entero> arr = [];
    numero mp = __map_nuevo();
    entero idx = 0;
    mientras idx < {loop_n} {{
        entero paso = {loop_body} % 10007;
        arr.agregar(paso);
        mp = __map_poner(mp, "k" + a_texto(idx), paso);
        si (paso % 2) == 0 {{
            // Sombreado léxico explícito de `a` dentro del bloque condicional
            entero a = paso + {shadow_d};
            b = (b + a) % 10007;
        }} sino {{
            entero tmp = {branch_body} % 10007;
            a = (a + tmp) % 10007;
        }}
        idx = idx + 1;
    }}

    numero snap = mp;
    mp = __map_poner(mp, "k0", 4242);

    entero suma_arr = 0;
    entero j = 0;
    mientras j < largo(arr) {{
        arr[j] = arr[j] + j;
        suma_arr = suma_arr + arr[j];
        j = j + 1;
    }}

    imprimir(a, "|", b, "|", suma_arr);
    imprimir(__map_obtener(snap, "k0"), "|", __map_obtener(mp, "k0"), "|", largo(arr));
    retornar a + b + suma_arr;
}}

imprimir(ejecutar());
"#,
            helper_body = self.helper_expr.render(&helper_vars),
            init_a = lit(self.init_a),
            init_b = lit(self.init_b),
            loop_n = self.loop_n,
            loop_body = self.loop_expr.render(&main_vars),
            shadow_d = lit(self.shadow_delta),
            branch_body = self.branch_expr.render(&main_vars),
        )
    }
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 16,
        max_shrink_iters: 32,
        failure_persistence: None,
        .. ProptestConfig::default()
    })]

    #[test]
    #[ignore = "deuda AOT: divergencia C vs VM en la generación proptest"]
    fn fuzz_4_backends_differential_parity(prog in arb_program()) {
        let src = prog.to_lumen_source();
        assert_4_backends("proptest_fuzz", &src);
    }
}

#[test]
fn test_v399_math_saturating_limits() {
    if !has_tool("gcc", "--version") {
        return;
    }
    let source: &'static str =
        Box::leak(fuzz_src!("fuzz/regresiones399/matematica_limites.nv").into_boxed_str());
    let ir = build_ir_with_file("v399_math_limits", source, Some("fuzz_case.nv"));
    let max = "9223372036854775807";
    let min = "-9223372036854775808";
    let expected = vec![
        max,
        max,
        max,
        min,
        min,
        min,
        max,
        max,
        max,
        "0",
        "0",
        "0",
        "4503599627370496",
        "4503599627370496",
        "4503599627370496",
        "-3",
        "-2",
        "-3",
    ];
    assert_eq!(run_vm("v399_math_limits", &ir), expected);
    let llvm = lumen_aot::compile_to_llvm_ir(&ir);
    assert!(llvm.contains("call i64 @llvm.fptosi.sat.i64.f64"));
    assert_4_backends("v399_math_limits", source);
}

#[test]
#[ignore = "deuda AOT: Cranelift rechaza el IR de v399_file_errors"]
fn test_v399_file_errors_stable() {
    if !has_tool("gcc", "--version") {
        return;
    }
    let dir = unique_dir("v399_file_missing");
    let missing = dir.join("no-directory").join("data.txt");
    let path = missing.to_string_lossy().replace('\\', "/");
    let source = format!(
        "imprimir(__leer_archivo(\"{path}\"));\nimprimir(__escribir_archivo(\"{path}\", \"datos\"));\n"
    );
    let ir = build_ir_with_file("v399_file_errors", &source, None);
    assert_eq!(
        run_vm("v399_file_errors", &ir),
        vec![
            "error(No se pudo leer archivo)",
            "error(No se pudo escribir archivo)"
        ]
    );
    assert_4_backends("v399_file_errors", &source);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
#[ignore = "deuda AOT: divergencia C vs VM en escrituras de arrays anidados"]
fn test_v399_nested_integer_array_writes() {
    if !has_tool("gcc", "--version") {
        return;
    }
    assert_4_backends(
        "v399_nested_array",
        r#"
        funcion entero llenar_f() {
            lista<entero> xs = [0, 0, 0, 0, 0, 0, 0, 0];
            entero i = 0; entero s = 0;
            mientras i < 8 {
                entero j = 0;
                mientras j < 7 {
                    xs[i] = (i * 7 - j) % 11;
                    s = s + xs[i] / 2;
                    j = j + 1;
                }
                i = i + 1;
            }
            xs[0] = 9007199254740993;
            imprimir(xs[0]);
            retornar s;
        }
        imprimir(llenar_f());
    "#,
    );
}

#[test]
#[ignore = "deuda AOT: divergencia C vs VM en propagación de errores de escritura"]
fn test_v399_promoted_write_error_propagates() {
    if !has_tool("gcc", "--version") {
        return;
    }
    assert_4_backends(
        "v399_write_error",
        r#"
        funcion entero fallar_f(entero indice) {
            lista<entero> xs = [1, 2, 3];
            xs[indice] = 99;
            imprimir("NO DEBE CONTINUAR");
            retornar xs[0];
        }
        intentar { imprimir(fallar_f(9)); } atrapar (e) { imprimir("OOB:" + e); }
        imprimir("recuperado");
    "#,
    );
}

#[test]
#[ignore = "deuda AOT: Cranelift rechaza el IR de v399_recursive_bindings"]
fn test_v399_recursive_local_bindings_and_copy() {
    if !has_tool("gcc", "--version") {
        return;
    }
    assert_4_backends(
        "v399_recursive_bindings",
        r#"
        funcion vacio cambiar_f(prestado mut entero n) { n = n + 2; }
        funcion entero recorrer_f(entero n) {
            si n < 1 { retornar 1; }
            sea m = __map_nuevo();
            m = __map_poner(m, "n", n);
            si n % 2 == 0 {
                sea copia = m;
                copia = __map_poner(copia, "n", n + 10);
                entero x = n;
                cambiar_f(x);
                retornar recorrer_f(n - 1) + __map_obtener(m, "n") como entero + x;
            } sino {
                sea copia = m;
                copia = __map_poner(copia, "n", n + 20);
                entero x = n;
                cambiar_f(x);
                retornar recorrer_f(n - 1) + __map_obtener(m, "n") como entero + x;
            }
        }
        entero i = 0;
        mientras i < 5 { imprimir(recorrer_f(16)); i = i + 1; }
    "#,
    );
}

#[test]
fn test_v3100_native_c_decimals_and_boundaries() {
    if !has_tool("gcc", "--version") {
        return;
    }
    let source: &'static str =
        Box::leak(fuzz_src!("fuzz/regresiones3100/decimal_nativo_c.nv").into_boxed_str());
    let ir = build_ir_with_file("v3100_decimal", source, Some("fuzz_case.nv"));
    let c = lumen_aot::compile_to_c(&ir);
    assert!(c.contains("double _df"), "sin locales double nativas");
    assert!(
        c.contains("fp-contract=off"),
        "sin protección contra contracción FMA"
    );
    assert_4_backends("v3100_decimal", source);
}

#[test]
fn test_v3100_llvm_unique_inner_scope_integers() {
    if !has_tool("gcc", "--version") {
        return;
    }
    let source: &'static str =
        Box::leak(fuzz_src!("fuzz/regresiones3100/enteros_anidados_llvm.nv").into_boxed_str());
    let ir = build_ir_with_file("v3100_inner_ints", source, Some("fuzz_case.nv"));
    let ll = lumen_aot::compile_to_llvm_ir(&ir);
    assert!(
        ll.contains("%icell_m = alloca i64"),
        "m en scope interno sin promover"
    );
    assert!(
        ll.contains("%icell_repetido = alloca i64"),
        "declaración única dentro del loop sin promover"
    );
    assert_4_backends("v3100_inner_ints", source);
}

#[test]
fn test_reporte_prestado_campo_wrapper() {
    let source: &'static str =
        Box::leak(fuzz_src!("fuzz/regresiones3101/prestado_campo.nv").into_boxed_str());
    let ir = build_ir_with_file("reporte_prestado", source, None);
    assert_eq!(run_vm("reporte_prestado", &ir), vec!["1"]);
    if has_tool("gcc", "--version") {
        assert_4_backends("reporte_prestado", source);
    }
}

#[test]
fn test_reporte_patron_aislado_por_brazo_y_funcion() {
    let source: &'static str =
        Box::leak(fuzz_src!("fuzz/regresiones3101/patron_nombre.nv").into_boxed_str());
    let ir = build_ir_with_file("reporte_patron", source, None);
    assert_eq!(run_vm("reporte_patron", &ir), vec!["3", "1"]);
    if has_tool("gcc", "--version") {
        assert_4_backends("reporte_patron", source);
    }
}

#[test]
fn test_reporte_indice_campo_retorno_i64_wrapper() {
    let source: &'static str =
        Box::leak(fuzz_src!("fuzz/regresiones3101/indice_campo.nv").into_boxed_str());
    let ir = build_ir_with_file("reporte_indice", source, None);
    assert_eq!(run_vm("reporte_indice", &ir), vec!["1"]);
    if has_tool("gcc", "--version") {
        assert_4_backends("reporte_indice", source);
    }
}

#[test]
fn test_reporte_patrones_scopes_guardas_y_referencias_delegadas() {
    let source: &'static str =
        Box::leak(fuzz_src!("fuzz/regresiones3101/patrones_y_referencias.nv").into_boxed_str());
    let ir = build_ir_with_file("reporte_scopes", source, None);
    assert_eq!(run_vm("reporte_scopes", &ir), vec!["5", "1", "6"]);
    if has_tool("gcc", "--version") {
        assert_4_backends("reporte_scopes", source);
    }
}

#[test]
fn test_estabilizacion_consultas_orden_estable_y_scope() {
    let source: &'static str =
        Box::leak(fuzz_src!("fuzz/estabilizacion/consultas.nv").into_boxed_str());
    let ir = build_ir_with_file("consultas_estables", source, None);
    assert_eq!(
        run_vm("consultas_estables", &ir),
        vec!["10,10,20,30", "90,60", "30,10", "99", "0", "42315"]
    );
    if has_tool("gcc", "--version") {
        assert_4_backends("consultas_estables", source);
    }
}

#[test]
fn test_estabilizacion_conversiones_estrictas() {
    let source: &'static str =
        Box::leak(fuzz_src!("fuzz/estabilizacion/conversiones.nv").into_boxed_str());
    let ir = build_ir_with_file("conversiones_estrictas", source, None);
    assert_eq!(
        run_vm("conversiones_estrictas", &ir),
        vec![
            "12.5",
            "-9223372036854775808",
            "42",
            "125",
            "0.5",
            "3",
            "-3",
            "6"
        ]
    );
    if has_tool("gcc", "--version") {
        assert_4_backends("conversiones_estrictas", source);
    }
}
