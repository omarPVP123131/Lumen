#!/usr/bin/env python3
"""Verificaciones estáticas repetibles de la superficie estándar. Sin red."""
import json
from pathlib import Path
import re
import subprocess
import sys
import tomllib

ROOT = Path(__file__).resolve().parents[1]


def main():
    workspace = tomllib.loads((ROOT / "Cargo.toml").read_text())["workspace"]
    assert "crates/lumen-wasm" not in workspace["members"]
    assert "legacy/targets/lumen-wasm" in workspace["exclude"]
    assert not (ROOT / "crates/lumen-wasm").exists()
    assert (ROOT / "legacy/targets/lumen-wasm/Cargo.toml").exists()
    for script in ["wasm_fuego.ps1", "wasm-smoke-test.mjs", "wasm-ejemplos-test.mjs", "gen-embedded-examples.ps1", "gen-lumen-mode.ps1", "sync-codemirror.ps1"]:
        assert not (ROOT / "scripts" / script).exists(), script
        assert (ROOT / "legacy/scripts" / script).exists(), script
    ci = (ROOT / ".github/workflows/ci.yml").read_text()
    assert "wasm-pkg:" not in ci and "wasm-check:" not in ci
    assert "crates/lumen-wasm" not in ci
    metadata = json.loads(subprocess.check_output(["cargo", "metadata", "--no-deps", "--format-version", "1"], cwd=ROOT))
    assert not any(package["name"] == "lumen-wasm" for package in metadata["packages"])
    for package in metadata["packages"]:
        assert "/legacy/" not in package["manifest_path"], package["manifest_path"]
    for file in (ROOT / "examples").rglob("*.nv"):
        # Inventario conservador. El parser, no esta expresión, decide si es código.
        assert not re.search(r"\b__ffi_\w+", file.read_text()), file
    old_network = r"\b(?:__tcp_(?:connect|conectar)(?:_async)?|__tcp_(?:listen|escuchar|accept|aceptar)|__http_(?:server|servidor)|red_tcp_\w+|red_http_servidor)\b"
    for folder in ["stdlib", "examples"]:
        for file in (ROOT / folder).rglob("*.nv"):
            assert not re.search(old_network,file.read_text()), file
    assert (ROOT / "legacy/stdlib/red_prototipos.nv").exists()
    assert (ROOT / "legacy/examples/red_prototipos/README.md").exists()
    for path in ["README.md", "info.md", "legacy/README.md", "docs/README.md"]:
        assert (ROOT / path).exists(), path
    print("PASS: workspace, CI, scripts y ejemplos estándar sin destino navegador ni ejemplos FFI arbitrarios")
    return 0


if __name__ == "__main__":
    sys.exit(main())
