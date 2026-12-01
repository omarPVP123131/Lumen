#!/usr/bin/env python3
"""fuzz_diferencial — Fuzzing diferencial permanente (v3.99.0).

Genera programas Lúmen aleatorios (semilla reproducible) que mezclan:
aritmética entera y decimal, arrays con índices negativos, división por
cero, intentar/atrapar, funciones tipadas, condicionales, texto/unicode,
__argumentos(), Y bloques de características: structs, mapas, closures
con captura, enums con `si sea`, opcion, tuplas, hilos deterministas,
archivos (escribir/leer), recursión, operadores de bits y ternario.

Cada programa se ejecuta en la VM, en la VM con JIT (--jit) y compilado
con los backends C, Cranelift y LLVM; stdout+stderr y el código de
salida deben ser BYTE-IDÉNTICOS en los 5 motores (paridad estricta
desde la 3.96.1).

Uso:
  python3 scripts/fuzz_diferencial.py [--seed N] [--n N] [--keep]
  LUMEN=target/release/lumen python3 scripts/fuzz_diferencial.py

Exit 0 si todas las semillas coinciden en todos los motores.
"""
import argparse
import concurrent.futures
import json
from pathlib import Path
import os
import random
import shutil
import signal
import subprocess
import sys
import tempfile

try:
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
except Exception:
    pass

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
LUMEN = os.environ.get(
    "LUMEN", os.path.join(ROOT, "target", "release", "lumen")
)
BACKENDS = ["c", "rust", "llvm"]


# ── Bloques de características (decls van al inicio; body en el flujo) ──

def blk_struct(r):
    a, b, c = r.randint(-9, 30), r.randint(-9, 30), r.randint(1, 9)
    return (
        [
            "estructura PuntoF { x: entero, y: entero }",
            "impl PuntoF { funcion vacio mover(prestado mut este, entero dx) { este.x = este.x + dx; } funcion entero suma(este) { retornar este.x + este.y; } }",
            "funcion vacio aumentar_f(prestado mut entero z) { z = z + 3; }",
        ],
        [
            f"PuntoF pt = PuntoF {{ x: {a}, y: {b} }};",
            f"pt.x = pt.x + {c};",
            "imprimir(pt.x * 10 + pt.y);",
            "imprimir(pt);",
            f"pt.mover({c});",
            "imprimir(pt.suma());",
            f"entero mutable_f = {a};",
            "aumentar_f(mutable_f);",
            "imprimir(mutable_f);",
        ],
    )


def blk_mapa(r):
    a, b = r.randint(-50, 50), r.randint(-50, 50)
    k1 = r.choice(["alfa", "beta", "clave"])
    return (
        [],
        [
            "sea mp = __map_nuevo();",
            f'mp = __map_poner(mp, "{k1}", {a});',
            f'mp = __map_poner(mp, "otra", {b});',
            f'imprimir(__map_obtener(mp, "{k1}"));',
            "imprimir(__map_longitud(mp));",
            'imprimir(__map_contiene(mp, "otra"));',
            'imprimir(__map_contiene(mp, "ausente"));',
        ],
    )


def blk_closure(r):
    f, x = r.randint(2, 9), r.randint(-20, 20)
    return (
        [],
        [
            f"entero factor = {f};",
            "sea mult = funcion(entero x) { retornar x * factor; };",
            f"imprimir(mult({x}));",
            f"imprimir(funcion(entero a, entero b) {{ retornar a - b; }}({x}, {f}));",
        ],
    )


def blk_enum(r):
    v = r.randint(-30, 60)
    return (
        ["enum FiguraF { Circulo(entero), Cuadrado(entero, entero), Nada }"],
        [
            f"FiguraF fg = FiguraF::Circulo({v});",
            "imprimir(fg);",
            "si sea FiguraF::Circulo(rd) = fg { imprimir(rd + 1); } sino { imprimir(-1); }",
            "FiguraF fg2 = FiguraF::Nada;",
            "si sea FiguraF::Circulo(rd2) = fg2 { imprimir(rd2); } sino { imprimir(-2); }",
        ],
    )


def blk_opcion(r):
    v = r.randint(-40, 40)
    return (
        [],
        [
            f"opcion<entero> op = algun({v});",
            "si sea algun(vv) = op { imprimir(vv * 2); } sino { imprimir(-9); }",
            "opcion<entero> op2 = ninguno;",
            "si sea algun(vv2) = op2 { imprimir(vv2); } sino { imprimir(-8); }",
            "imprimir(op);",
            "imprimir(op2);",
        ],
    )


def blk_tupla(r):
    a = r.randint(-99, 99)
    t = r.choice(["hola", "lúmen", "x"])
    return (
        [],
        [
            f'(entero, texto) tp = ({a}, "{t}");',
            "imprimir(tp.0 + 1);",
            "imprimir(tp.1);",
            "imprimir(tp);",
            f"imprimir(({a}, 2.5, verdadero));",
        ],
    )


def blk_texto(r):
    base = r.choice(["Canción", "niño", "árbol 🎵", "pingüino"])
    n = r.randint(1, 9)
    return (
        [],
        [
            f'texto tx = "{base} {n}";',
            "imprimir(largo(tx));",
            'imprimir(tx + "!");',
            "imprimir(__str_subcadena(tx, 0, 3));",
            f'imprimir(tx == "{base} {n}");',
        ],
    )


def blk_hilo(r):
    v = r.randint(-25, 25)
    return (
        ["funcion entero doble_h(entero x) { retornar x * 2; }"],
        [
            f'sea th = __hilo_lanzar("doble_h", {v});',
            "imprimir(__hilo_esperar(th));",
        ],
    )


def blk_archivo(r):
    txt = r.choice(["linea-uno", "datos 42", "canción"])
    return (
        [],
        [
            f'sea rw_ = __escribir_archivo("fuzz_datos.txt", "{txt}");',
            "imprimir(rw_);",
            'imprimir(__leer_archivo("fuzz_datos.txt"));',
            'imprimir(__leer_archivo("no_existe_fuzz.txt"));',
            f'imprimir(__escribir_archivo("sin_directorio_fuzz/datos.txt", "{txt}"));',
        ],
    )


def blk_recursion_bits(r):
    n = r.choice([10, 12, 15])
    a, b = r.randint(1, 15), r.randint(1, 15)
    return (
        ["funcion entero fib_f(entero n) { si (n < 2) { retornar n; } retornar fib_f(n - 1) + fib_f(n - 2); }"],
        [
            f"imprimir(fib_f({n}));",
            f"imprimir(({a} << 2) | ({b} & 7) ^ 3);",
            f"imprimir({a} > {b} ? \"mayor\" : \"menor\");",
            "entero tot = 0;",
            "entero q = 0;",
            "mientras q < 20 { si (q == 13) { q = q + 1; continuar; } si (q > 16) { romper; } tot = tot + q; q = q + 1; }",
            "imprimir(tot);",
        ],
    )


def blk_decimales_math(r):
    x = round(r.uniform(-20, 20), 2)
    return (
        [],
        [
            f"decimal mx = {x};",
            "imprimir(piso(mx) + techo(mx) + redondear(mx));",
            "imprimir(raiz(mx * mx + 2.0));",
            "imprimir(abs(mx));",
            "imprimir(potencia(mx, 2) + potencia(2, 8));",
            "imprimir(min(3, 7) + max(3.5, 7));",
        ],
    )


def blk_bucles(r):
    n, m, offset = r.randint(3, 8), r.randint(2, 6), r.randint(-8, 8)
    return [], [
        "lista<entero> celdas_f = [0, 1, 2, 3, 4, 5, 6, 7];",
        "entero suma_f = 0; entero ii_f = 0;",
        f"mientras ii_f < {n} {{ entero jj_f = 0; mientras jj_f < {m} {{ celdas_f[ii_f] = (ii_f * 7 + jj_f + {offset}) % 11; suma_f = suma_f + celdas_f[ii_f]; jj_f = jj_f + 1; }} ii_f = ii_f + 1; }}",
        "imprimir(suma_f); imprimir(celdas_f);",
        'intentar { celdas_f[-1] = 4; } atrapar (e) { imprimir("WRITE:" + e); }',
        "imprimir(celdas_f[7]);",
    ]


def blk_expresiones(r):
    def expr(depth):
        if depth == 0 or r.random() < 0.25:
            return str(r.randint(-15, 15))
        op = r.choice(["+", "-", "*", "/", "%"])
        lhs = expr(depth - 1)
        # Divisores no nulos; el resto también explora negativos.
        rhs = str(r.choice([-7, -3, 2, 5, 9])) if op in ("/", "%") else expr(depth - 1)
        return f"({lhs} {op} {rhs})"
    return ["funcion entero ident_f(entero z) { retornar z; }"], [
        f"imprimir(ident_f({expr(4)}));" for _ in range(6)
    ]


BLOCKS = [
    blk_struct, blk_mapa, blk_closure, blk_enum, blk_opcion, blk_tupla,
    blk_texto, blk_hilo, blk_archivo, blk_recursion_bits, blk_decimales_math,
    blk_bucles, blk_expresiones,
]


def gen_program(rng: random.Random):
    """Genera un programa determinista a partir de la semilla."""
    ints = [rng.randint(-20, 50) for _ in range(6)]
    flts = [round(rng.uniform(-9.5, 9.5), rng.choice([1, 2, 3])) for _ in range(6)]
    nombre = rng.choice(["par", "argumento", "bandera", "--modo", "x"])
    usar_args = rng.random() < 0.35
    div_cero = rng.random() < 0.3
    idx_neg = rng.random() < 0.5
    decls = [
        f"funcion entero suma_e(entero a, entero b) {{ retornar a * {max(1, ints[5] % 5)} + b; }}",
        f"funcion decimal mezcla(decimal x, entero k) {{ retornar x * {flts[5]} + k / 2; }}",
    ]
    p = []
    p.append(f"entero a = {ints[0]};")
    p.append(f"entero b = {ints[1]};")
    p.append(f"decimal d = {flts[0]};")
    p.append(f"decimal e = {flts[1]};")
    p.append(f"lista<entero> xs = [{ints[2]}, {ints[3]}, {ints[4]}, {max(1, abs(ints[5]))}];")
    p.append("imprimir(a + b * 2 - suma_e(a, b));")
    p.append("imprimir(d * e + mezcla(d, b));")
    p.append("imprimir(d / 2 + e * 3 - 1.5);")
    p.append("imprimir(a / 3);")
    p.append("imprimir(xs[0] + xs[xs.largo() - 1]);")
    if idx_neg:
        p.append("intentar { imprimir(xs[-1]); } atrapar (e) { imprimir(\"NEG:\" + e); }")
    p.append("intentar { imprimir(xs[99]); } atrapar (e) { imprimir(\"OOB:\" + e); }")
    if div_cero:
        p.append("intentar { imprimir(1 / (a - a)); } atrapar (e) { imprimir(\"DIV:\" + e); }")
        p.append("intentar { decimal z = d / (e - e); imprimir(z); } atrapar (e) { imprimir(\"FDIV:\" + e); }")
    else:
        p.append("intentar { imprimir(100 / (b - b + 4)); } atrapar (e) { imprimir(\"DIV:\" + e); }")
    p.append("entero s = 0;")
    p.append("entero i = 0;")
    p.append("mientras i < xs.largo() { s = s + xs[i]; i = i + 1; }")
    p.append("imprimir(s);")
    p.append("decimal acc = 0.0;")
    p.append("decimal paso = 0.25;")
    p.append("entero j = 0;")
    p.append("mientras j < 8 { acc = acc + paso * j; paso = paso + 0.125; j = j + 1; }")
    p.append("imprimir(acc);")
    p.append(f"si (acc > {flts[2]}) {{ imprimir(\"grande\"); }} sino {{ imprimir(\"chico\"); }}")
    p.append(f"si (d < e) {{ imprimir(\"menor\"); }} sino {{ imprimir(\"mayor\"); }}")
    p.append("imprimir(\"txt:\" + a_texto(a) + \":\" + a_texto(d));")
    p.append("imprimir(-d + 1.0);")
    p.append("imprimir(piso(d) + techo(e) + redondear(acc));")
    # Bloques de características: subconjunto aleatorio (0 a 4) en orden fijo
    elegidos = [b for b in BLOCKS if rng.random() < 0.38]
    rng.shuffle(elegidos)
    for b in elegidos[:4]:
        d2, body = b(rng)
        decls.extend(d2)
        p.extend(body)
    if usar_args:
        p.append("imprimir(\"argc:\" + a_texto(largo(__argumentos())));")
        p.append("si (largo(__argumentos()) > 1) { imprimir(\"a1:\" + __argumentos()[1]); }")
        p.append(f"imprimir(\"nom:\" + \"{nombre}\");")
    return "\n".join(decls + p) + "\n", [nombre, "valor7"]


def run(cmd, cwd):
    # Un build puede crear gcc/clang: matar solo el CLI deja hijos huérfanos.
    with subprocess.Popen(cmd, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                          cwd=cwd, start_new_session=(os.name == "posix")) as proc:
        try:
            stdout, stderr = proc.communicate(timeout=90)
            return stdout, stderr, proc.returncode
        except subprocess.TimeoutExpired:
            if os.name == "posix":
                try:
                    os.killpg(proc.pid, signal.SIGKILL)
                except ProcessLookupError:
                    pass
            else:
                proc.kill()
            stdout, stderr = proc.communicate()
            return stdout, stderr + b"<TIMEOUT>", -99


def run_seed(lumen, seed, root):
    work = root / str(seed)
    work.mkdir()
    src, cli_args = gen_program(random.Random(seed))
    prog = work / "caso.nv"
    prog.write_text(src, encoding="utf-8")
    commands = {}
    results = {}
    failures = []

    def record(name, cmd):
        commands[name] = [str(x) for x in cmd]
        result = run(commands[name], work)
        results[name] = result
        (work / (name + ".stdout")).write_bytes(result[0])
        (work / (name + ".stderr")).write_bytes(result[1])
        return result

    # Jamás considerar un error sintáctico compartido como paridad válida.
    check = record("check", [lumen, "check", prog])
    if check[2] != 0:
        failures.append("GENERATOR_INVALID")
    else:
        exp = record("vm", [lumen, "run", "--no-jit", prog] + cli_args)
        if exp[2] != 0:
            failures.append("VM_FAILURE")
        else:
            got = record("jit", [lumen, "run", "--jit", prog] + cli_args)
            if got != exp:
                failures.append("jit: DIFF")
            for be in BACKENDS:
                exe = work / ("caso_" + be)
                build = record("build_" + be, [lumen, "build", "--aot", be, prog, "-o", exe])
                if build[2] != 0 or not exe.exists():
                    failures.append(be + ": BUILD_FAIL")
                    continue
                got = record(be, [exe] + cli_args)
                if got != exp:
                    failures.append(be + ": DIFF")
    meta = {
        "seed": seed, "commands": commands, "failures": failures,
        "exit_codes": {k: v[2] for k, v in results.items()},
    }
    (work / "resultados.json").write_text(json.dumps(meta, indent=2), encoding="utf-8")
    if failures:
        return seed, failures, str(work)
    return seed, [], str(work)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--seed", type=int, default=399001)
    parser.add_argument("--n", type=int, default=60)
    parser.add_argument("--jobs", type=int, default=1)
    parser.add_argument("--keep", action="store_true")
    parser.add_argument("--out", help="Directorio nuevo para artefactos y resumen JSON")
    args = parser.parse_args()
    if args.n < 1 or args.jobs < 1:
        parser.error("--n y --jobs deben ser positivos")
    lumen = os.path.abspath(LUMEN)
    if not os.path.exists(lumen):
        parser.error(f"No existe el binario LUMEN={lumen}")
    root = Path(args.out).absolute() if args.out else Path(tempfile.mkdtemp(prefix="lumen_fuzz_"))
    if args.out:
        root.mkdir(parents=True, exist_ok=False)
    summary = {"seed": args.seed, "n": args.n, "motors": ["vm", "jit"] + BACKENDS, "failures": []}
    with concurrent.futures.ThreadPoolExecutor(max_workers=args.jobs) as pool:
        futures = [pool.submit(run_seed, lumen, seed, root) for seed in range(args.seed, args.seed + args.n)]
        for i, future in enumerate(concurrent.futures.as_completed(futures), 1):
            seed, failures, work = future.result()
            if failures:
                print(f"[seed {seed}] {', '.join(failures)}; artefactos: {work}", flush=True)
                summary["failures"].append({"seed": seed, "failures": failures, "path": work})
            elif not args.keep:
                shutil.rmtree(work)
            if i % 10 == 0 or i == args.n:
                print(f"progreso: {i}/{args.n}, semillas con fallos={len(summary['failures'])}", flush=True)
    (root / "resumen.json").write_text(json.dumps(summary, indent=2), encoding="utf-8")
    print(f"fuzz_diferencial: {args.n} semillas x 5 motores, semillas con fallos={len(summary['failures'])}")
    print(f"resumen: {root / 'resumen.json'}")
    return 1 if summary["failures"] else 0


if __name__ == "__main__":
    sys.exit(main())
