#!/usr/bin/env python3
"""bench_oficial — Suite oficial de benchmarks (v3.98.0).

Mide las mismas tareas en: VM (run), AOT C, AOT Cranelift, AOT LLVM y
una referencia en C nativo (mismo algoritmo, compilada -O2). Verifica
que TODAS las salidas coincidan y escribe un CSV versionado en
benchmarks/resultados-v<version>.csv con la razón vs C nativo.

Uso:  python3 scripts/bench_oficial.py [--runs N]
      LUMEN=target/release/lumen python3 scripts/bench_oficial.py
"""
import csv
import os
import statistics
import subprocess
import sys
import tempfile
import time

try:
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
except Exception:
    pass

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
LUMEN = os.environ.get("LUMEN", os.path.join(ROOT, "target", "release", "lumen"))
RUNS = 3
if "--runs" in sys.argv:
    RUNS = int(sys.argv[sys.argv.index("--runs") + 1])

TASKS = {
    "fib30": (
        """funcion entero fib(entero n) {
    si (n < 2) { retornar n; }
    retornar fib(n - 1) + fib(n - 2);
}
imprimir(fib(30));
""",
        """#include <stdio.h>
long long fib(int n){ if(n<2) return n; return fib(n-1)+fib(n-2); }
int main(){ printf("%lld\\n", fib(30)); return 0; }
""",
    ),
    "decimal2m": (
        """decimal acc = 0.0;
decimal x = 0.001;
entero i = 0;
mientras i < 2000000 {
    acc = acc + x * 1.0001;
    x = x + 0.000001;
    i = i + 1;
}
imprimir(acc);
""",
        """#include <stdio.h>
int main(){ double acc=0.0, x=0.001; long long i=0;
while(i<2000000){ acc = acc + x * 1.0001; x = x + 0.000001; i = i + 1; }
printf("%.17g\\n", acc); return 0; }
""",
    ),
    "sieve50k": (
        """entero n = 50000;
lista<entero> primo = [];
entero i = 0;
mientras i < n { primo.agregar(1); i = i + 1; }
primo[0] = 0;
primo[1] = 0;
entero p = 2;
mientras p * p < n {
    si (primo[p] == 1) {
        entero m = p * p;
        mientras m < n { primo[m] = 0; m = m + p; }
    }
    p = p + 1;
}
entero c = 0;
i = 0;
mientras i < n { c = c + primo[i]; i = i + 1; }
imprimir(c);
""",
        """#include <stdio.h>
#include <stdlib.h>
int main(){ int n=50000; char* pr=malloc(n); long long i=0;
while(i<n){ pr[i]=1; i=i+1; } pr[0]=0; pr[1]=0; int p=2;
while(p*p<n){ if(pr[p]==1){ int m=p*p; while(m<n){ pr[m]=0; m=m+p; } } p=p+1; }
long long c=0; i=0; while(i<n){ c=c+pr[i]; i=i+1; }
printf("%lld\\n", c); return 0; }
""",
    ),
    "suma5m": (
        """entero s = 0;
entero i = 0;
mientras i < 5000000 {
    s = s + (i % 97);
    i = i + 1;
}
imprimir(s);
""",
        """#include <stdio.h>
int main(){ long long s=0, i=0;
while(i<5000000){ s = s + (i % 97); i = i + 1; }
printf("%lld\\n", s); return 0; }
""",
    ),
}


def timed(cmd, runs, cwd):
    times = []
    out = ""
    for _ in range(runs):
        t0 = time.perf_counter()
        r = subprocess.run(cmd, capture_output=True, text=True, cwd=cwd, timeout=600)
        times.append((time.perf_counter() - t0) * 1000.0)
        out = r.stdout.strip()
    return statistics.median(times), out


def version():
    vf = os.path.join(ROOT, "VERSION")
    try:
        with open(vf, encoding="utf-8") as fh:
            return fh.read().strip()
    except OSError:
        return "desconocida"


def main():
    if not os.path.exists(LUMEN):
        print(f"No existe LUMEN={LUMEN}")
        return 1
    ver = version()
    tmp = tempfile.mkdtemp(prefix="lumen_bench_")
    rows = []
    todo_ok = True
    for name, (nv_src, c_src) in TASKS.items():
        nv = os.path.join(tmp, f"{name}.nv")
        with open(nv, "w", encoding="utf-8") as fh:
            fh.write(nv_src)
        engines = {}
        ms, out = timed([LUMEN, "run", nv], 1 if name != "decimal2m" else RUNS, tmp)
        engines["vm"] = (ms, out)
        for be in ["c", "rust", "llvm"]:
            exe = os.path.join(tmp, f"{name}_{be}")
            b = subprocess.run(
                [LUMEN, "build", "--aot", be, nv, "-o", exe],
                capture_output=True, text=True, cwd=tmp, timeout=600,
            )
            if b.returncode != 0:
                print(f"{name}/{be}: BUILD_FAIL\n{b.stderr}")
                todo_ok = False
                continue
            engines[be] = timed([exe], RUNS, tmp)
        cfile = os.path.join(tmp, f"{name}_ref.c")
        with open(cfile, "w", encoding="utf-8") as fh:
            fh.write(c_src)
        cexe = os.path.join(tmp, f"{name}_cref")
        cc = subprocess.run(
            ["cc", "-O2", cfile, "-o", cexe, "-lm"],
            capture_output=True, text=True, timeout=300,
        )
        if cc.returncode == 0:
            engines["c_nativo"] = timed([cexe], RUNS, tmp)
        ref = engines["vm"][1]
        c_ms = engines.get("c_nativo", (float("nan"), ""))[0]
        for eng, (ms, out) in engines.items():
            ok = out == ref
            if eng == "c_nativo":
                # la referencia C puede formatear decimales distinto;
                # se compara numéricamente
                try:
                    ok = abs(float(out) - float(ref)) < 1e-9 * max(1.0, abs(float(ref)))
                except ValueError:
                    ok = out == ref
            if not ok:
                todo_ok = False
            ratio = (ms / c_ms) if c_ms == c_ms and c_ms > 0 else float("nan")
            rows.append([ver, name, eng, f"{ms:.2f}", "si" if ok else "NO", f"{ratio:.3f}"])
            print(f"{name:10s} {eng:9s} {ms:10.2f} ms  salida_ok={ok}  ratio_vs_c={ratio:.3f}")
    out_csv = os.path.join(ROOT, "benchmarks", f"resultados-v{ver}.csv")
    with open(out_csv, "w", newline="", encoding="utf-8") as fh:
        w = csv.writer(fh)
        w.writerow(["version", "tarea", "motor", "ms_mediana", "salida_ok", "ratio_vs_c_nativo"])
        w.writerows(rows)
    print(f"CSV: {out_csv}")
    print("bench_oficial:", "OK" if todo_ok else "CON DIFERENCIAS")
    return 0 if todo_ok else 1


if __name__ == "__main__":
    sys.exit(main())
