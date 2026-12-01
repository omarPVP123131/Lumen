#!/usr/bin/env python3
"""Paquete binario explícito, sin legacy, navegador ni artefactos del workspace.

No publica, no etiqueta versiones y no certifica plataforma ni rendimiento.
El ejecutable debe ser del host para verificar --build-info. Para un paquete
release se debe construir release primero; --permitir-debug es solo para QA.
"""
import argparse
import hashlib
import io
import json
from pathlib import Path
import subprocess
import tarfile

ROOT = Path(__file__).resolve().parents[1]


def source_files():
    files = [ROOT / name for name in ["README.md", "info.md", "LICENSE", "VERSION", "CHANGELOG.md"]]
    for folder in ["stdlib", "examples"]:
        files.extend(sorted((ROOT / folder).rglob("*.nv")))
    files.extend(ROOT / name for name in [
        "docs/README.md", "docs/desarrollo/alcance-alto-nivel.md",
        "docs/desarrollo/reporte-estabilizacion-base.md",
        "docs/desarrollo/reporte-separacion-estandar.md",
        "docs/desarrollo/reporte-gran-programa.md",
        "docs/desarrollo/frontera-modulos-nativos.md",
        "docs/desarrollo/plan-cierre-red-herramientas.md",
        "docs/desarrollo/contrato-union-rutas.md",
        "docs/desarrollo/reporte-cierre-helpers-rutas.md",
        "docs/desarrollo/contrato-http-parcial.md",
        "docs/desarrollo/reporte-http-parcial.md",
        "docs/desarrollo/contrato-http-nativo.md",
        "docs/desarrollo/reporte-http-nativo.md",
        "docs/desarrollo/contrato-confianza-https.md",
        "docs/desarrollo/reporte-confianza-https.md",
        "docs/desarrollo/contrato-opciones-http.md",
        "docs/desarrollo/reporte-opciones-http.md",
        "docs/desarrollo/contrato-respuesta-http.md",
        "docs/desarrollo/reporte-respuesta-http.md",
        "docs/desarrollo/gestion-versiones-drive.md",
        "docs/desarrollo/contrato-cabeceras-http.md",
        "docs/desarrollo/auditoria-herramientas-paquetes.md",
        "docs/desarrollo/contrato-paquetes-transaccionales.md",
        "docs/desarrollo/reporte-paquetes-0006.md",
        "docs/desarrollo/contrato-numerico.md",
        "docs/desarrollo/reporte-numerico-0007.md",
        "docs/desarrollo/contrato-compuestos-errores.md",
        "docs/desarrollo/reporte-compuestos-0008.md",
        "docs/desarrollo/alcance-concurrencia-0009.md",
        "docs/desarrollo/contrato-hilos-0009.md",
        "docs/desarrollo/reporte-concurrencia-0009.md",
        "docs/desarrollo/alcance-fuzz-cargas-0010.md",
        "docs/desarrollo/contrato-fuzz-cargas-0010.md",
        "docs/desarrollo/reporte-fuzz-cargas-0010.md",
        "docs/desarrollo/alcance-memoria-0014.md",
        "docs/desarrollo/contrato-memoria-0014.md",
        "docs/desarrollo/reporte-memoria-0014.md",
        "docs/desarrollo/alcance-http-servidor-0013.md",
        "docs/desarrollo/contrato-http-servidor-0013.md",
        "docs/desarrollo/reporte-http-servidor-0013.md",
        "docs/desarrollo/alcance-servidor-tcp-0012.md",
        "docs/desarrollo/reporte-servidor-tcp-0012.md",
        "docs/desarrollo/alcance-tcp-opaco-0011.md",
        "docs/desarrollo/ajuste-literales-nul-0011.md",
        "docs/desarrollo/reporte-avance-tcp-0011.md",
        "docs/desarrollo/alcance-cierre-tcp-0011.md",
        "docs/desarrollo/reporte-tcp-opaco-0011.md",
        "docs/desarrollo/reporte-cabeceras-auditoria.md",
    ] if (ROOT / name).exists())
    return files


def build_package(binary, output, allow_debug=False):
    binary, output = Path(binary).resolve(), Path(output).resolve()
    if output == binary:
        raise ValueError("El paquete no puede sobrescribir el ejecutable de entrada")
    if output == ROOT or ROOT in output.parents:
        raise ValueError("El paquete debe escribirse fuera del repositorio")
    info = json.loads(subprocess.check_output([str(binary), "--build-info"], timeout=10, text=True))
    if info.get("version") != (ROOT / "VERSION").read_text().strip():
        raise ValueError("La versión del ejecutable no coincide con VERSION; reconstruye antes de empaquetar")
    if info.get("legacy") is not False:
        raise ValueError("Se rechaza un ejecutable con legacy activado o sin identificación estándar")
    if info.get("debug") is not False and not allow_debug:
        raise ValueError("El ejecutable es debug; usa release o --permitir-debug únicamente para QA")
    files = source_files()
    manifest = {"build_info": info, "status": "QA, no publicado" if info["debug"] else "no publicado",
                "excluded": ["legacy", "web", "WASM", "caches", "compilados de pruebas"],
                "files": {}}
    output.parent.mkdir(parents=True, exist_ok=True)
    with tarfile.open(output, "w:gz") as tar:
        for file in files + [binary]:
            name = "lumen.exe" if file == binary and info["os"] == "windows" else "lumen" if file == binary else str(file.relative_to(ROOT))
            data = file.read_bytes()
            manifest["files"][name] = hashlib.sha256(data).hexdigest()
            entry = tarfile.TarInfo(name)
            entry.size, entry.mode = len(data), 0o755 if file == binary else 0o644
            tar.addfile(entry, io.BytesIO(data))
        data = (json.dumps(manifest, ensure_ascii=False, indent=2) + "\n").encode()
        entry = tarfile.TarInfo("MANIFIESTO.json")
        entry.size, entry.mode = len(data), 0o644
        tar.addfile(entry, io.BytesIO(data))
    checksum = hashlib.sha256(output.read_bytes()).hexdigest()
    output.with_name(output.name + ".sha256").write_text(f"{checksum}  {output.name}\n")
    return manifest


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--lumen", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--permitir-debug", action="store_true")
    args = parser.parse_args()
    try:
        manifest = build_package(args.lumen, args.out, args.permitir_debug)
    except (ValueError, OSError, subprocess.SubprocessError) as error:
        parser.exit(1, f"Error: {error}\n")
    print(f"Paquete sin publicar: {args.out}; {len(manifest['files'])} archivos, legacy=false")


if __name__ == "__main__":
    main()
