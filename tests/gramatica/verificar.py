#!/usr/bin/env python3
"""Ejecuta la red acotada de gramática/AST, sin modificar fuentes."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[2]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    output = args.out.resolve()
    output.mkdir(parents=True, exist_ok=True)
    required_reports = [
        "cobertura-parser.json", "parser.json", "formatter.json", "ebnf.json",
        "bloques-ausentes.json", "fotografia-corpus.json", "bloques-recuperacion.json",
        "bloques-eof.json", "ramas-vacias.json", "lambda-rechazada.json",
        "contrato-match.json", "contrato-bindings.json",
        "contrato-desestructuracion.json", "contrato-guiones.json",
        "contrato-cierres-tipos.json", "contrato-tipos-cast.json",
        "anomalias-cierres-tipos.json", "limites-lookahead-tipos.json",
        "contrato-fmt-tipos.json",
        "diagnostico-cierre-sobrante.json", "diagnostico-tipo-ausente.json",
        "recuperacion-cierres-tipos.json", "sufijos-cierres-tipos.json",
        "matriz-type-close.json", "matriz-opcionales.json",
        "contrato-opcionales-niveles.json", "contrato-opcionales-contextos.json",
        "contrato-fase1b-tipos.json",
        "contrato-ident-contextos.json", "contrato-genericos-ambito.json",
        "contrato-genericos-expresiones.json", "contrato-genericos-cierres.json",
    ]
    for name in required_reports:
        (output / name).unlink(missing_ok=True)
    env = dict(os.environ, LUMEN_GRAMMAR_OUT=str(output))
    stages = [
        ("reconocedor", [sys.executable, "-m", "unittest", "discover", "-s", "tests/gramatica", "-p", "test_*.py", "-v"]),
        ("ebnf", [sys.executable, "tests/gramatica/verificar_ebnf.py", "--out", str(output / "ebnf.json")]),
        ("rust", ["cargo", "test", "--locked", "-p", "lumen-lexer", "-p", "lumen-parser", "-p", "lumen-fmt"]),
        ("loader", [sys.executable, "tests/gramatica/verificar_loader.py", "--out", str(output / "loader")]),
        ("mutaciones", [sys.executable, "tests/gramatica/verificar_mutaciones.py", "--out", str(output / "mutaciones")]),
    ]
    results = []
    for name, command in stages:
        print("+", " ".join(command), flush=True)
        try:
            run = subprocess.run(command, cwd=ROOT, env=env, capture_output=True, text=True, timeout=1200)
            code, stdout, stderr = run.returncode, run.stdout, run.stderr
        except (OSError, subprocess.TimeoutExpired) as error:
            code, stdout, stderr = 125, "", str(error)
        (output / (name + ".log")).write_text(stdout + stderr, encoding="utf-8")
        results.append({"stage": name, "command": command, "exit": code})
        print(name, "PASS" if code == 0 else "FAIL", flush=True)
    missing_reports = [name for name in required_reports if not (output / name).is_file()]
    summary = {"fresh_reports_missing": missing_reports, "scope": "corpus finito; no equivalencia universal; formatter sin exenciones y cuatro mutaciones temporales", "stages": results}
    (output / "resultado.json").write_text(json.dumps(summary, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    return int(bool(missing_reports) or any(result["exit"] != 0 for result in results))


if __name__ == "__main__":
    raise SystemExit(main())
