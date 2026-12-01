#!/usr/bin/env python3
"""Comprueba integridad del oráculo 3.102.3 y ejecuta diferencial+regresión sema.

No actualiza hashes ni regenera la referencia. Una diferencia requiere revisión.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[2]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    output = args.out.resolve()
    output.mkdir(parents=True, exist_ok=True)
    manifest = json.loads((ROOT / "tests/gramatica/loader-referencia.json").read_text())
    actual_hash = hashlib.sha256((ROOT / manifest["file"]).read_bytes()).hexdigest()
    integrity = actual_hash == manifest["file_sha256"]
    native_manifest = json.loads((ROOT / "tests/gramatica/visibilidad-referencia.json").read_text())
    native_hash = hashlib.sha256((ROOT / native_manifest["file"]).read_bytes()).hexdigest()
    native_integrity = native_hash == native_manifest["file_sha256"]
    command = ["cargo", "test", "--locked", "-p", "lumen-sema"]
    expected_files = ["disco.json", "memoria.json", "ast.json", "tipos.json", "ambitos.json",
                      "transitivos-ast.json", "transitivos-fuentes.json", "transitivos-modulos.json",
                      "colectores-ast.json", "colectores-fuentes.json",
                      "visibilidad-ast.json", "visibilidad-fuentes.json", "visibilidad-contratos.json"]
    for name in expected_files:
        (output / name).unlink(missing_ok=True)
    code = 125
    if integrity and native_integrity:
        try:
            run = subprocess.run(command, cwd=ROOT,
                                 env=dict(os.environ, LUMEN_LOADER_OUT=str(output)),
                                 text=True, capture_output=True, timeout=1200)
            code = run.returncode
            log = run.stdout + run.stderr
        except (OSError, subprocess.TimeoutExpired) as error:
            log = str(error)
    else:
        log = "FAIL: frozen loader/native-visibility reference changed; do not regenerate its hash to bless differences\n"
    (output / "rust.log").write_text(log)
    # Do not confuse a cached/stale/filtered test binary with an exercised oracle.
    reports_present = all((output / name).exists() for name in expected_files)
    ok = integrity and native_integrity and code == 0 and reports_present
    summary = {"status": "PASS" if ok else "FAIL", "reference_intact": integrity,
               "reference_sha256": actual_hash, "native_reference_intact": native_integrity,
               "native_reference_sha256": native_hash, "command": command, "exit": code,
               "reports_present": reports_present,
               "scope": "exact AST incl. spans and loader diagnostics; no execution-mode proof"}
    (output / "resultado.json").write_text(json.dumps(summary, ensure_ascii=False, indent=2) + "\n")
    print(json.dumps(summary, ensure_ascii=False))
    return int(not ok)


if __name__ == "__main__":
    raise SystemExit(main())
