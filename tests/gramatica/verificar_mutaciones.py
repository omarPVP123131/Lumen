#!/usr/bin/env python3
"""Ensayos negativos del visitante en una copia temporal, nunca sobre el repo.

Requiere primero una copia sana que pase su suite de visitante. Una compilación
fallida por red/dependencias NO cuenta como detección de la mutación.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[2]


def replace_unique(source, old, new):
    if source.count(old) != 1:
        raise ValueError("Mutation anchor must match exactly once; review AST change")
    return source.replace(old, new, 1)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    output = args.out.resolve()
    output.mkdir(parents=True, exist_ok=True)
    paths = [Path("crates/lumen-parser/src/ast.rs"), Path("crates/lumen-parser/src/visit.rs"),
             Path("crates/lumen-parser/src/visit_ref.rs")]
    before = {str(p): hashlib.sha256((ROOT / p).read_bytes()).hexdigest() for p in paths}
    results = []
    env = dict(os.environ, CARGO_BUILD_JOBS="1")
    # Do NOT share target artifacts with the original workspace: copied sources
    # can keep mtimes and binaries embed CARGO_MANIFEST_DIR. Isolation prevents
    # stale binaries from referring to a deleted temporary directory.
    with tempfile.TemporaryDirectory(prefix="lumen-visitor-mutations-") as tmp:
        copy = Path(tmp)
        env["CARGO_TARGET_DIR"] = str(copy / "target")
        env.pop("CARGO_BUILD_BUILD_DIR", None)
        for crate in ["lumen-lexer", "lumen-parser"]:
            shutil.copytree(ROOT / "crates" / crate, copy / "crates" / crate,
                            ignore=shutil.ignore_patterns("target", "__pycache__"))
        shutil.copytree(ROOT / "tests/gramatica", copy / "tests/gramatica",
                        ignore=shutil.ignore_patterns("__pycache__"))
        workspace = (ROOT / "Cargo.toml").read_text()
        workspace, count = re.subn(r"members = \[.*?\]", 'members = ["crates/lumen-lexer", "crates/lumen-parser"]', workspace, count=1, flags=re.S)
        if count != 1:
            raise ValueError("Workspace members anchor not found")
        (copy / "Cargo.toml").write_text(workspace)
        shutil.copy2(ROOT / "Cargo.lock", copy / "Cargo.lock")

        def run(name, command, expected):
            try:
                proc = subprocess.run(command, cwd=copy, env=env, text=True,
                                      capture_output=True, timeout=240)
                stdout, stderr, code = proc.stdout, proc.stderr, proc.returncode
                ok = expected(code, stdout, stderr)
            except (OSError, subprocess.TimeoutExpired) as error:
                stdout, stderr, code, ok = "", str(error), 125, False
            (output / (name + ".log")).write_text(stdout + stderr)
            results.append({"name": name, "command": command, "exit": code, "expected_outcome": ok})
            return ok

        # Offline permits pruning the copied workspace lock without resolving new
        # versions; normal runner has already fetched/built these exact crates.
        baseline = ["cargo", "test", "--offline", "-p", "lumen-parser", "--test", "visitante", "--test", "visitante_lectura"]
        healthy = run("baseline", baseline, lambda code, out, err: code == 0 and "3 passed" in out and "2 passed" in out)
        if healthy:
            ast_path, visitor_path, read_path = [copy / p for p in paths]
            ast, visitor, reader = ast_path.read_text(), visitor_path.read_text(), read_path.read_text()
            try:
                visitor_path.write_text(replace_unique(visitor,
                    "        Expr::Exito { expr, span: _ } => {\n            v.visit_expr(expr);\n        }",
                    "        Expr::Exito { expr: _, span: _ } => {}"))
                run("hijo-omitido", ["cargo", "test", "--locked", "--offline", "-p", "lumen-parser", "--test", "visitante", "cada_variante_y_cada_hijo"],
                    lambda code, out, err: code != 0 and "Missing or duplicated child traversal in Exito" in out and "FAILED" in out)
                visitor_path.write_text(visitor)
                read_path.write_text(replace_unique(reader,
                    "        Expr::Exito { expr, span: _ } => {\n            v.visit_expr(expr);\n        }",
                    "        Expr::Exito { expr: _, span: _ } => {}"))
                run("lectura-hijo-omitido", ["cargo", "test", "--locked", "--offline", "-p", "lumen-parser", "--test", "visitante_lectura", "lectura_cada_variante_y_cada_hijo"],
                    lambda code, out, err: code == 101 and "Missing or duplicated child traversal in Exito" in out and "FAILED" in out)
                read_path.write_text(reader)
                ast_path.write_text(replace_unique(ast, "pub enum Expr {\n", "pub enum Expr {\n    SafetyProbe,\n"))
                run("variante-nueva", ["cargo", "check", "--locked", "--offline", "-p", "lumen-parser"],
                    lambda code, out, err: code != 0 and "visit.rs" in err and "visit_ref.rs" in err and "SafetyProbe" in err and "E0004" in err)
                ast_path.write_text(replace_unique(ast, "    pub var_type: Option<Type>,\n", "    pub var_type: Option<Type>,\n    pub safety_probe: bool,\n"))
                run("campo-nuevo", ["cargo", "check", "--locked", "--offline", "-p", "lumen-parser"],
                    lambda code, out, err: code != 0 and "visit.rs" in err and "visit_ref.rs" in err and "safety_probe" in err and "E0027" in err)
            finally:
                ast_path.write_text(ast)
                visitor_path.write_text(visitor)
                read_path.write_text(reader)
            run("restauracion", ["cargo", "test", "--locked", "--offline", "-p", "lumen-parser", "--test", "visitante", "--test", "visitante_lectura"],
                lambda code, out, err: code == 0 and "3 passed" in out and "2 passed" in out)
    after = {str(p): hashlib.sha256((ROOT / p).read_bytes()).hexdigest() for p in paths}
    ok = len(results) == 6 and all(r["expected_outcome"] for r in results) and before == after
    report = {"status": "PASS" if ok else "FAIL", "original_sources_unchanged": before == after,
              "source_sha256": before, "experiments": results,
              "scope": "four mutations, finite evidence; not proof for all regressions"}
    (output / "resultado.json").write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n")
    print(json.dumps(report, ensure_ascii=False))
    return int(not ok)


if __name__ == "__main__":
    raise SystemExit(main())
