#!/usr/bin/env python3
"""Detecta artefactos generados dentro del árbol fuente; nunca borra archivos.

Los .json/.gzip de fixtures, lockfiles y documentación son entradas mantenidas,
no artefactos por su extensión. Los resultados deben salir a una ruta externa.
"""
import argparse
from pathlib import Path

GENERATED_DIRS = {"target", "__pycache__", ".cache", "node_modules", "entregas"}
GENERATED_SUFFIXES = {".pyc", ".pyo", ".log", ".stdout", ".stderr", ".o", ".so", ".exe", ".zip"}
ARCHIVE_ENDINGS = (".tar.gz", ".tar.xz", ".tar.bz2")


def artifacts(root):
    found = []
    for path in sorted(root.rglob("*")):
        rel = path.relative_to(root)
        if any(part in GENERATED_DIRS for part in rel.parts):
            # Report the generated directory once rather than every descendant.
            if path.is_dir() and path.name in GENERATED_DIRS and not any(part in GENERATED_DIRS for part in rel.parts[:-1]):
                found.append(str(rel) + "/")
            continue
        if path.is_dir() and rel.parts[:2] == ("docs", "desarrollo") and path.name.startswith("resultados-"):
            found.append(str(rel) + "/")
        elif path.is_file() and (path.suffix in GENERATED_SUFFIXES or path.name.endswith(ARCHIVE_ENDINGS)):
            found.append(str(rel))
    return found


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parents[1])
    args = parser.parse_args()
    found = artifacts(args.root.resolve())
    for name in found:
        print("ARTIFACT:", name)
    print("FAIL" if found else "PASS", "— árbol fuente sin artefactos generados" if not found else "— guardar resultados fuera del árbol fuente y respaldar antes de borrar")
    return int(bool(found))


if __name__ == "__main__":
    raise SystemExit(main())
