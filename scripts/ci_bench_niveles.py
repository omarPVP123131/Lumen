#!/usr/bin/env python3
"""ci_bench_niveles — benchmark de niveles de CPU (v3 / v2 / baseline / musl).

Corre el workload determinista ``docs/informes/trabajo_cpu.nv``
(fib(26) + primos(30000) + matmul(90)) contra uno o más binarios Lúmen,
nativamente o bajo QEMU con una CPU concreta (p. ej. ``-cpu Nehalem``,
la HP de referencia), y VERIFICA los tres checksums en cada corrida.

Los tiempos son informativos (mediana/min/max); la salida solo falla
(exit 1) si un checksum no coincide o un proceso termina con error —
nunca por umbrales de tiempo, así la CI no se vuelve flaky.

Uso:
  python3 scripts/ci_bench_niveles.py --runs 7 \
      --lumen v3=paquete/lumen --lumen v2=paquete/lumen
  python3 scripts/ci_bench_niveles.py --runs 3 --qemu-cpu Nehalem --summary \
      --title "QEMU Nehalem (HP)" --lumen v2=paquete/lumen

  --lumen LABEL=RUTA   binario a medir (repetible; en Windows acepta sin .exe)
  --qemu-cpu CPU       prefija cada arranque con `qemu-x86_64 -cpu CPU`
  --runs N             corridas por variante (por defecto 5)
  --summary            añade tabla markdown a $GITHUB_STEP_SUMMARY
  --title TEXTO        título para el resumen
"""
import argparse
import os
import re
import shutil
import statistics
import subprocess
import sys
import time

try:
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    sys.stderr.reconfigure(encoding="utf-8", errors="replace")
except Exception:
    pass

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DEFAULT_WORKLOAD = os.path.join(ROOT, "docs", "informes", "trabajo_cpu.nv")

# Checksums exactos del workload (ver docs/informes/BENCHMARK_NIVELES_CPU.md)
EXPECTED = ["121393", "3245", "1547127848"]  # fib(26), primos(30000), matmul(90)


def find_stdlib(binary):
    """Sube desde el directorio del binario hasta encontrar un dir con stdlib/."""
    d = os.path.dirname(os.path.abspath(binary))
    for _ in range(6):
        if os.path.isdir(os.path.join(d, "stdlib")):
            return os.path.join(d, "stdlib")
        parent = os.path.dirname(d)
        if parent == d:
            break
        d = parent
    return None


def resolve_binary(path):
    if os.path.exists(path):
        return path
    if os.path.exists(path + ".exe"):  # Windows: target/debug/lumen → .exe
        return path + ".exe"
    if os.path.exists(path + ".exe.exe"):
        return path + ".exe.exe"
    return None


def parse_checksums(out):
    lines = [l.strip() for l in out.splitlines() if l.strip()]
    return lines[:3] == EXPECTED


def run_once(bin_path, stdlib, workload, qemu_cpu, timeout):
    cmd = []
    if qemu_cpu:
        qemu = shutil.which("qemu-x86_64")
        if not qemu:
            print("ERROR: --qemu-cpu requiere qemu-x86_64 en PATH", file=sys.stderr)
            sys.exit(2)
        cmd += [qemu, "-cpu", qemu_cpu]
    cmd += [bin_path, "run", "-L", stdlib, "-L", os.path.join(stdlib, "compiler"), workload]
    env = os.environ.copy()
    env["LUMEN_HEADLESS"] = "1"
    env["CI"] = "1"
    t0 = time.perf_counter()
    try:
        r = subprocess.run(cmd, capture_output=True, text=True, timeout=timeout, env=env)
    except subprocess.TimeoutExpired:
        return None, (time.perf_counter() - t0), "(timeout)"
    dt = time.perf_counter() - t0
    out = (r.stdout or "") + (r.stderr or "")
    if r.returncode != 0:
        return False, dt, f"rc={r.returncode} {out.strip()[:160]}"
    if not parse_checksums(r.stdout or ""):
        got = [l for l in (r.stdout or "").splitlines() if l.strip()][:3]
        return False, dt, f"checksums incorrectos: {got}"
    return True, dt, ""


def main():
    ap = argparse.ArgumentParser(description="Benchmark de niveles de CPU con checksums")
    ap.add_argument("--lumen", action="append", required=True, metavar="LABEL=RUTA")
    ap.add_argument("--runs", type=int, default=5)
    ap.add_argument("--qemu-cpu", default=None)
    ap.add_argument("--workload", default=DEFAULT_WORKLOAD)
    ap.add_argument("--timeout", type=int, default=300)
    ap.add_argument("--summary", action="store_true")
    ap.add_argument("--title", default="Bench niveles CPU")
    args = ap.parse_args()

    if not os.path.isfile(args.workload):
        print(f"ERROR: workload no encontrado: {args.workload}", file=sys.stderr)
        return 2

    variantes = []
    for spec in args.lumen:
        if "=" not in spec:
            print(f"ERROR: --lumen espera LABEL=RUTA, llegó: {spec}", file=sys.stderr)
            return 2
        label, path = spec.split("=", 1)
        bin_path = resolve_binary(path)
        if not bin_path:
            print(f"ERROR: binario no encontrado: {path}", file=sys.stderr)
            return 2
        stdlib = find_stdlib(bin_path)
        if not stdlib:
            print(f"ERROR: no se encontró stdlib/ arriba de {bin_path}", file=sys.stderr)
            return 2
        variantes.append((label, bin_path, stdlib))

    modo = f"qemu -cpu {args.qemu_cpu}" if args.qemu_cpu else "nativo"
    print(f"=== {args.title} [{modo}] · {args.runs} corridas · checksums {EXPECTED} ===")
    print(f"{'variante':12s} {'mediana':>9s} {'min':>8s} {'max':>8s}  checksums")
    print("-" * 56)

    filas, todo_ok = [], True
    for label, bin_path, stdlib in variantes:
        tiempos, errs = [], []
        for i in range(args.runs):
            ok, dt, msg = run_once(bin_path, stdlib, args.workload, args.qemu_cpu, args.timeout)
            if ok:
                tiempos.append(dt)
            else:
                errs.append(msg or "fallo")
        if errs or len(tiempos) != args.runs:
            todo_ok = False
            print(f"{label:12s} {'—':>9s} {'—':>8s} {'—':>8s}  ✗ {'; '.join(errs)[:90]}")
            filas.append((label, None, None, None, "✗ " + "; ".join(errs)[:60]))
            continue
        med = statistics.median(tiempos)
        mn, mx = min(tiempos), max(tiempos)
        print(f"{label:12s} {med:8.3f}s {mn:7.3f}s {mx:7.3f}s  ✓")
        filas.append((label, med, mn, mx, "✓"))

    print("-" * 56)
    estado = "OK — todos los checksums coinciden" if todo_ok else "FALLA — checksums o ejecución"
    print(f"Resultado: {estado}")

    if args.summary:
        sf = os.environ.get("GITHUB_STEP_SUMMARY")
        if sf:
            with open(sf, "a", encoding="utf-8") as fh:
                fh.write(f"### 📈 {args.title} — `{modo}`, {args.runs} corridas\n\n")
                fh.write("| variante | mediana (s) | min (s) | max (s) | checksums |\n")
                fh.write("|:--|--:|--:|--:|:--:|\n")
                for label, med, mn, mx, chk in filas:
                    if med is None:
                        fh.write(f"| {label} | — | — | — | {chk} |\n")
                    else:
                        fh.write(f"| {label} | {med:.3f} | {mn:.3f} | {mx:.3f} | {chk} |\n")
                fh.write("\n")

    return 0 if todo_ok else 1


if __name__ == "__main__":
    sys.exit(main())
