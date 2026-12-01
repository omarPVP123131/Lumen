#!/usr/bin/env python3
"""Contratos C0 observables por proceso. No acepta coincidencias por fallo de build.

Salida/evidencia y binarios se crean fuera del árbol mantenido; stdout, stderr y
exit se verifican contra oráculos explícitos, no contra otro motor.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import time

ROOT = Path(__file__).resolve().parents[2]
MODES = ("vm", "jit", "bytecode", "c", "rust", "llvm")
CASES = {
    "script": ("imprimir(42);", 0, "42\n", ""),
    "solo_declaraciones": ('funcion entero f(){imprimir("no"); retornar 7;}', 0, "", ""),
    "main_anidado_no_es_entrada": ('funcion entero f(){funcion entero main(){imprimir("no"); retornar 7;} retornar 1;}', 0, "", ""),
    "main": ("funcion entero main(){retornar 7;}", 7, "", ""),
    "principal": ("funcion entero principal(){retornar 7;}", 7, "", ""),
    "main_top": ('imprimir("top"); funcion entero main(){imprimir("entrada"); retornar 7;}', 7, "top\nentrada\n", ""),
    "principal_top": ('imprimir("top"); funcion entero principal(){imprimir("entrada"); retornar 7;}', 7, "top\nentrada\n", ""),
    "main_void": ("funcion void main(){}", 0, "", ""),
    "principal_vacio": ("funcion vacio principal(){retornar;}", 0, "", ""),
    "limite_255": ("funcion entero main(){retornar 255;}", 255, "", ""),
    "negativo": ("funcion entero principal(){retornar -1;}", 1, "", "E107"),
    "exceso": ("funcion entero main(){retornar 256;}", 1, "", "E107"),
    "dinamico_invalido": ('funcion entero main(){cualquiera x="mal"; retornar x;}', 1, "", "E107"),
    "caliente": ("funcion entero doble(entero x){retornar x*2;} funcion entero main(){entero total=0; para(entero i=0;i<100;i=i+1){total=total+doble(i);} imprimir(total); retornar 23;}", 23, "9900\n", ""),
}
REJECTIONS = {
    "retorno_tipo": ('funcion entero f(){retornar "mal";}', "E102"),
    "retorno_vacio": ("funcion entero f(){retornar;}", "E102"),
    "sin_camino": ("funcion entero f(booleano b){si b {retornar 1;}}", "E103"),
    "ambos": ("funcion void main(){} funcion void principal(){}", "E105"),
    "firma": ("funcion entero principal(entero x){retornar x;}", "E106"),
    "generico_sin_llamada": ("sea x=fabrica<entero>;", "E104"),
}


def matches(result, code, stdout, diagnostic=""):
    return (result.get("exit") == code and result.get("stdout") == stdout
            and ((diagnostic in result.get("stderr", "")) if diagnostic
                 else result.get("stderr") == ""))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--lumen", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--modes", nargs="+", choices=MODES, default=list(MODES))
    args = parser.parse_args()
    output = args.out.resolve()
    if output == ROOT or ROOT in output.parents or output.exists():
        parser.error("--out debe ser nuevo y estar fuera del repositorio")
    binary = args.lumen.resolve(strict=True)
    output.mkdir(parents=True)
    sources = output / "casos con espacios"
    sources.mkdir()
    records = []

    def run(command):
        start = time.monotonic()
        try:
            proc = subprocess.run(command, cwd=ROOT, capture_output=True,
                                  text=True, encoding="utf-8", timeout=180,
                                  env=dict(os.environ))
            return dict(command=list(map(str, command)), exit=proc.returncode,
                        stdout=proc.stdout, stderr=proc.stderr,
                        seconds=round(time.monotonic() - start, 3))
        except (OSError, subprocess.TimeoutExpired) as exc:
            return dict(command=list(map(str, command)), exit=None, error=str(exc))

    def record(name, result, ok):
        records.append(dict(name=name, status="PASS" if ok else "FAIL", actual=result))
        report = dict(binary_sha256=hashlib.sha256(binary.read_bytes()).hexdigest(),
                      scope="Contratos C0 Linux local; rust es Cranelift AOT. JIT habilitado no prueba compilación de cada función.",
                      results=records,
                      counts={s: sum(r["status"] == s for r in records) for s in ("PASS", "FAIL")})
        (output / "resultado.json").write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
        print(records[-1]["status"], name, flush=True)

    for name, (source, code, stdout, diagnostic) in CASES.items():
        path = sources / (name + ".nv")
        path.write_text(source, encoding="utf-8")
        for mode in args.modes:
            if mode in ("vm", "jit"):
                command = [str(binary), "run", "--no-jit" if mode == "vm" else "--jit", str(path)]
            else:
                exe = sources / (name + (".nvc" if mode == "bytecode" else "-" + mode))
                build = [str(binary), "build"]
                if mode != "bytecode":
                    build += ["--aot", mode]
                build += [str(path), "-o", str(exe)]
                built = run(build)
                record(name + "/" + mode + "/build", built, built.get("exit") == 0 and exe.is_file())
                if built.get("exit") != 0 or not exe.is_file():
                    continue
                command = ([str(binary), "run", "--no-jit", str(exe)]
                           if mode == "bytecode" else [str(exe)])
            actual = run(command)
            record(name + "/" + mode, actual, matches(actual, code, stdout, diagnostic))
    for name, (source, diagnostic) in REJECTIONS.items():
        path = sources / (name + ".nv")
        path.write_text(source, encoding="utf-8")
        actual = run([str(binary), "check", str(path)])
        record(name + "/check", actual, actual.get("exit") == 1 and diagnostic in actual.get("stderr", ""))
    return int(any(r["status"] != "PASS" for r in records))


if __name__ == "__main__":
    raise SystemExit(main())
