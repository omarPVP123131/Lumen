#!/usr/bin/env python3
"""Regresiones del cierre de base; NO es la Torture Suite completa.

No requiere paquetes Python. Compilados/logs viven en --out, fuera del repo.
Cada salida tiene oráculo independiente: no basta con comparar motores.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import shutil
import signal
import subprocess
import tempfile
import time

ROOT = Path(__file__).resolve().parents[1]
CASES = {
    "fuzz/estabilizacion/sombreado_funcion.nv": "4\n11\n",
    "fuzz/regresiones3101/prestado_campo.nv": "1\n",
    "fuzz/regresiones3101/patron_nombre.nv": "3\n1\n",
    "fuzz/regresiones3101/indice_campo.nv": "1\n",
    "fuzz/regresiones3101/patrones_y_referencias.nv": "5\n1\n6\n",
    "fuzz/estabilizacion/bordes.nv": "9223372036854775807\n9223372036854775807\n-9223372036854775808\n1\ntrue\ntrue\ntrue\ntrue\ntrue\n8\n��\n���\n",
    "fuzz/estabilizacion/consultas.nv": "10,10,20,30\n90,60\n30,10\n99\n0\n42315\n",
    "fuzz/estabilizacion/conversiones.nv": "12.5\n-9223372036854775808\n42\n125\n0.5\n3\n-3\n6\n",
    "fuzz/estabilizacion/rutas_unir.nv": ("a\\b\na/b\nb\na\n/b\ncafé\\niño\na\\../b\n1\n" if os.name == "nt" else "a/b\na/b\nb\na\n/b\ncafé/niño\na/../b\n1\n"),
    "fuzz/estabilizacion/texto_import.nv": "true\nfalse\nhola\nhé🚀\n�\n�(�\n\n",
}


def run(command, cwd, timeout):
    started = time.monotonic()
    proc = subprocess.Popen(command, cwd=cwd, stdout=subprocess.PIPE,
                            stderr=subprocess.PIPE, start_new_session=True)
    try:
        stdout, stderr = proc.communicate(timeout=timeout)
        return {"exit": proc.returncode, "stdout": stdout.decode("utf-8", "replace"),
                "stderr": stderr.decode("utf-8", "replace"),
                "elapsed_seconds": time.monotonic() - started}
    except subprocess.TimeoutExpired:
        os.killpg(proc.pid, signal.SIGKILL)
        stdout, stderr = proc.communicate()
        return {"exit": proc.returncode, "timeout": True,
                "stdout": stdout.decode("utf-8", "replace"),
                "stderr": stderr.decode("utf-8", "replace"),
                "elapsed_seconds": time.monotonic() - started}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--lumen", type=Path, required=True)
    parser.add_argument("--out", type=Path)
    args = parser.parse_args()
    binary = args.lumen.resolve()
    out = (args.out or Path(tempfile.mkdtemp(prefix="lumen_base_"))).resolve()
    # Evitar que un comando de pruebas llene el árbol de fuentes.
    if out == ROOT or ROOT in out.parents:
        parser.error("--out debe estar fuera del repositorio")
    out.mkdir(parents=True, exist_ok=True)
    results = []
    for name, expected in CASES.items():
        source = ROOT / name
        for backend in ["vm", "jit", "c", "rust", "llvm"]:
            item = {"case": name, "backend": backend, "expected_stdout": expected}
            if backend in ("c", "rust", "llvm"):
                tool = "clang" if backend == "llvm" else "cc"
                if not shutil.which(tool):
                    item.update(status="NO EJECUTADO", reason=f"Falta {tool}")
                    results.append(item)
                    continue
                exe = out / f"{source.stem}_{backend}"
                build = run([str(binary), "build", "--aot", backend, "-L", str(ROOT / "stdlib"),
                             str(source), "-o", str(exe)], out, 90)
                item["build"] = build
                if build["exit"] != 0:
                    item["status"] = "FAIL"
                    results.append(item)
                    print("FAIL build", name, backend, flush=True)
                    continue
                command = [str(exe)]
                item["executable_bytes"] = exe.stat().st_size
            else:
                command = [str(binary), "run", "--no-jit" if backend == "vm" else "--jit",
                           "-L", str(ROOT / "stdlib"), str(source)]
            actual = run(command, out, 30)
            item["actual"] = actual
            item["status"] = "PASS" if actual["exit"] == 0 and actual["stdout"] == expected and actual["stderr"] == "" else "FAIL"
            results.append(item)
            print(item["status"], name, backend, flush=True)
    # Estos rechazos ocurren antes del backend: no requieren su compilador C.
    negative = [("fuzz/diagnosticos/visibilidad_nativa.nv", "E093")]
    for name, diagnostic in negative:
        for backend in ["vm", "jit", "c", "rust", "llvm"]:
            exe = out / f"negativo_{backend}"
            command = [str(binary), "run", "--no-jit" if backend == "vm" else "--jit"] if backend in ("vm", "jit") else [str(binary), "build", "--aot", backend, "-o", str(exe)]
            command += ["-L", str(ROOT / "stdlib"), str(ROOT / name)]
            actual = run(command, out, 30)
            passed = actual["exit"] != 0 and diagnostic in actual["stderr"] and not exe.exists() and not actual.get("timeout")
            item = {"case": name, "backend": backend, "kind": "rechazo esperado", "expected_diagnostic": diagnostic, "actual": actual, "status": "PASS" if passed else "FAIL"}
            results.append(item)
            print(item["status"], name, backend, flush=True)
    report = {"scope": f"{len(CASES)} regresiones positivas y {len(negative)} negativas, no Torture Suite completa",
              "version": run([str(binary), "--version"], out, 10),
              "binary_sha256": hashlib.sha256(binary.read_bytes()).hexdigest(),
              "platform": platform.platform(), "machine": platform.machine(),
              "timing_note": "Tiempos observados del CLI proporcionado; no separar startup/JIT warmup sin instrumentación",
              "results": results,
              "counts": {state: sum(x["status"] == state for x in results)
                         for state in ["PASS", "FAIL", "NO EJECUTADO"]}}
    (out / "resultado.json").write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n")
    print(json.dumps(report["counts"], ensure_ascii=False), "Reporte:", out / "resultado.json")
    return 1 if report["counts"]["FAIL"] else 0


if __name__ == "__main__":
    raise SystemExit(main())
