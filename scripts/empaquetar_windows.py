#!/usr/bin/env python3
"""ZIP portable Windows x64 verificado por ejecución; no firma ni certifica Windows.

Desde Windows ejecuta el .exe directamente. Desde Linux se permite un runner
explícito (p.ej. --runner /usr/lib/wine/wine64); --build-info sigue siendo leído
del binario, nunca se acepta metadata inventada para saltarse su ejecución.
"""
import argparse
import hashlib
import json
from pathlib import Path
import struct
import subprocess
import zipfile

from empaquetar_estandar import ROOT, source_files


def validate_pe(data):
    """Validación estructural mínima PE32+ AMD64 de consola, no análisis de malware."""
    if len(data) < 64 or data[:2] != b"MZ":
        raise ValueError("Se requiere un ejecutable PE de Windows, no un binario de otro sistema")
    offset = struct.unpack_from("<I", data, 60)[0]
    if offset < 64 or offset + 24 > len(data) or data[offset:offset + 4] != b"PE\0\0":
        raise ValueError("Cabecera PE truncada o inválida")
    machine, _, _, _, _, optional_size, characteristics = struct.unpack_from("<HHIIIHH", data, offset + 4)
    optional = offset + 24
    if machine != 0x8664 or optional_size < 70 or optional + optional_size > len(data):
        raise ValueError("Se requiere PE32+ para Windows x86_64")
    if (struct.unpack_from("<H", data, optional)[0] != 0x20B
            or not characteristics & 2 or characteristics & 0x2000
            or struct.unpack_from("<H", data, optional + 68)[0] != 3):
        raise ValueError("Se requiere un .exe PE32+ de consola, no DLL u otro formato")
    return {"format": "PE32+", "machine": "AMD64", "subsystem": "console"}


def build_package(binary, output, runner=None, instructions=None):
    binary, output = Path(binary).resolve(), Path(output).resolve()
    if output == ROOT or ROOT in output.parents:
        raise ValueError("El paquete debe escribirse fuera del repositorio")
    if output == binary or output.exists():
        raise ValueError("No se sobrescribe el ejecutable ni una salida existente")
    data = binary.read_bytes()
    pe = validate_pe(data)
    command = ([str(runner)] if runner else []) + [str(binary), "--build-info"]
    info = json.loads(subprocess.check_output(command, timeout=60, text=True, encoding="utf-8"))
    if (info.get("version") != (ROOT / "VERSION").read_text(encoding="utf-8").strip()
            or info.get("os") != "windows" or info.get("arch") != "x86_64"):
        raise ValueError("build-info no coincide con VERSION/Windows/x86_64")
    if info.get("legacy") is not False or info.get("debug") is not False:
        raise ValueError("Se requiere release estándar con legacy=false y debug=false")
    # Detect accidental modification between inspection/execution and packaging.
    if binary.read_bytes() != data:
        raise ValueError("El ejecutable cambió durante la validación")
    payload = {str(p.relative_to(ROOT)): p.read_bytes() for p in source_files()}
    for rel in ["docs/desarrollo/auditoria-integral-3.102.18.md",
                "docs/desarrollo/entrega-windows-3.102.18.md"]:
        if (ROOT / rel).is_file():
            payload[rel] = (ROOT / rel).read_bytes()
    payload["lumen.exe"] = data
    if instructions is not None:
        payload["LEEME-WINDOWS.txt"] = Path(instructions).read_bytes()
    manifest = {
        "version": info["version"], "build_info": info, "pe": pe,
        "status": "QA portable, no release estable ni firma Authenticode",
        "verification": "Wine: no equivale a Windows real" if runner else "build-info ejecutado directamente; no certifica toda la plataforma",
        "excluded": ["legacy", "toolchains", "resultados de pruebas"],
        "files": {name: hashlib.sha256(content).hexdigest() for name, content in sorted(payload.items())},
    }
    payload["MANIFIESTO.json"] = (json.dumps(manifest, ensure_ascii=False, indent=2) + "\n").encode()
    output.parent.mkdir(parents=True, exist_ok=True)
    # mode x avoids a clobber if another cooperative producer wins the race.
    with zipfile.ZipFile(output, "x", compression=zipfile.ZIP_DEFLATED, compresslevel=9) as archive:
        for name, content in sorted(payload.items()):
            entry = zipfile.ZipInfo(name, date_time=(1980, 1, 1, 0, 0, 0))
            entry.create_system = 3
            entry.external_attr = (0o100755 if name == "lumen.exe" else 0o100644) << 16
            entry.compress_type = zipfile.ZIP_DEFLATED
            archive.writestr(entry, content)
    digest = hashlib.sha256(output.read_bytes()).hexdigest()
    output.with_name(output.name + ".sha256").write_text(f"{digest}  {output.name}\n", encoding="utf-8")
    return manifest


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--lumen", required=True, type=Path)
    parser.add_argument("--out", required=True, type=Path)
    parser.add_argument("--runner", type=Path)
    parser.add_argument("--instrucciones", type=Path)
    args = parser.parse_args()
    try:
        manifest = build_package(args.lumen, args.out, args.runner, args.instrucciones)
    except (OSError, ValueError, subprocess.SubprocessError) as error:
        parser.exit(1, f"Error: {error}\n")
    print(f"ZIP Windows sin publicar: {args.out}; {len(manifest['files'])} archivos verificados")


if __name__ == "__main__":
    main()
