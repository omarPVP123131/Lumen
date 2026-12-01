#!/usr/bin/env python3
"""Contrato de listas/casts 3.102.20; no tipado sólido integral.

Todos los resultados van fuera del repositorio. Los fallos de build jamás cuentan
como rechazo semántico. Sin aprobaciones automáticas de nuevos comportamientos.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import time
from contrato_listas_casts import all_cases, runtime_cases, rejected_process_cases

ROOT = Path(__file__).resolve().parents[2]
ANSI = re.compile(r"\x1b\[[0-?]*[ -/]*[@-~]")


def codes(result):
    text = ANSI.sub("", result.get("stdout", "") + result.get("stderr", ""))
    return sorted(set(re.findall(r"\bE\d{3}\b", text)))


def static_matches(result, expected):
    return (not result.get("error") and result.get("exit") == (1 if expected else 0)
            and codes(result) == sorted(expected))


def runtime_matches(result, expected):
    return (not result.get("error") and result.get("exit") == 0
            and result.get("stdout") == expected and result.get("stderr") == "")


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--lumen", required=True, type=Path)
    p.add_argument("--out", required=True, type=Path)
    p.add_argument("--modes", nargs="+", choices=["vm", "jit", "bytecode", "c", "rust", "llvm"],
                   default=["vm", "jit", "bytecode", "c", "rust", "llvm"])
    p.add_argument("--static-only", action="store_true")
    a = p.parse_args()
    out = a.out.resolve()
    if out == ROOT or ROOT in out.parents or out.exists():
        p.error("--out debe ser nuevo y estar fuera del árbol fuente")
    binary = a.lumen.resolve(strict=True)
    out.mkdir(parents=True)
    src = out / "fuentes con espacios"
    src.mkdir()
    records = []
    report = dict(scope="Contrato listas/casts 3.102.20; caracterización escalar A1 preservada, no tipado sólido integral. rust=Cranelift AOT; JIT habilitado no prueba compilación de toda función.",
                  binary_sha256=hashlib.sha256(binary.read_bytes()).hexdigest(), modes=a.modes,
                  static_cases=len(all_cases()), runtime_sources=len(runtime_cases()), results=records)

    def run(cmd):
        start = time.monotonic()
        try:
            r = subprocess.run(list(map(str, cmd)), cwd=ROOT, env=dict(os.environ),
                               capture_output=True, text=True, timeout=180)
            return dict(command=list(map(str, cmd)), exit=r.returncode, stdout=r.stdout,
                        stderr=r.stderr, seconds=round(time.monotonic()-start, 3))
        except (OSError, subprocess.TimeoutExpired) as e:
            return dict(command=list(map(str, cmd)), exit=None, error=str(e))

    def record(name, actual, expected, ok):
        records.append(dict(name=name, actual=actual, expected=expected, status="PASS" if ok else "FAIL"))
        report["counts"] = {s: sum(r["status"] == s for r in records) for s in ["PASS", "FAIL"]}
        (out / "resultado.json").write_text(json.dumps(report, ensure_ascii=False, indent=2)+"\n")
        print(records[-1]["status"], name, flush=True)

    for case in all_cases():
        f = src / (case["id"]+".nv")
        f.write_text(case["source"])
        r = run([binary, "check", f])
        record(case["id"]+"/check", r, dict(codes=case["expected_codes"]), static_matches(r, case["expected_codes"]))
    if a.static_only:
        return int(any(r["status"] == "FAIL" for r in records))
    for case in rejected_process_cases():
        f = src / (case["id"]+"-rechazo.nv")
        f.write_text(case["source"])
        for mode in a.modes:
            exe = src / (case["id"]+"-rechazo-"+mode)
            if mode in ("vm", "jit"):
                cmd = [binary, "run", "--no-jit" if mode == "vm" else "--jit", f]
            else:
                cmd = [binary,"build"]
                if mode != "bytecode":
                    cmd += ["--aot",mode]
                cmd += [f,"-o",exe]
            r = run(cmd)
            ok = static_matches(r,case["expected_codes"]) and not exe.exists()
            record(case["id"]+"/"+mode+"/rechazo",r,dict(codes=case["expected_codes"],artifact=False),ok)
    for case in runtime_cases():
        f = src / (case["id"]+"-runtime.nv")
        f.write_text(case["source"])
        for mode in a.modes:
            if mode in ("vm", "jit"):
                cmd = [binary, "run", "--no-jit" if mode == "vm" else "--jit", f]
            else:
                exe = src / (case["id"]+(".nvc" if mode == "bytecode" else "-"+mode))
                cmd = [binary, "build"]
                if mode != "bytecode":
                    cmd += ["--aot", mode]
                r = run(cmd+[f, "-o", exe])
                ok = r.get("exit") == 0 and not r.get("error") and exe.is_file()
                record(case["id"]+"/"+mode+"/build", r, dict(exit=0, artifact=True), ok)
                if not ok:
                    continue
                cmd = [binary, "run", "--no-jit", exe] if mode == "bytecode" else [exe]
            r = run(cmd)
            record(case["id"]+"/"+mode, r, dict(exit=0, stdout=case["expected_stdout"], stderr=""),
                   runtime_matches(r, case["expected_stdout"]))
    return int(any(r["status"] == "FAIL" for r in records))


if __name__ == "__main__":
    raise SystemExit(main())
