"""Pruebas de empaquetado; PE sintético sólo como fixture, nunca ejecutable entregado."""
import hashlib
import json
from pathlib import Path
import struct
import sys
import tempfile
import unittest
from unittest.mock import patch
import zipfile

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts"))
import empaquetar_windows as package


def synthetic_pe():
    data = bytearray(512)
    data[:2] = b"MZ"
    struct.pack_into("<I", data, 60, 128)
    data[128:132] = b"PE\0\0"
    struct.pack_into("<HHIIIHH", data, 132, 0x8664, 0, 0, 0, 0, 240, 2)
    struct.pack_into("<H", data, 152, 0x20B)
    struct.pack_into("<H", data, 220, 3)
    return data


class WindowsPackageTests(unittest.TestCase):
    def info(self, **changes):
        info = dict(version=(ROOT / "VERSION").read_text().strip(), legacy=False,
                    debug=False, os="windows", arch="x86_64")
        info.update(changes)
        return json.dumps(info)

    def test_pe_no_acepta_elf_truncamiento_x86_dll_o_gui(self):
        for data in [b"\x7fELF", b"MZ", b"MZ" + b"\0" * 62]:
            with self.assertRaises(ValueError):
                package.validate_pe(data)
        for offset, value in [(132, 0x14c), (150, 0x2002), (152, 0x10b), (220, 2), (148, 65535)]:
            data = synthetic_pe()
            struct.pack_into("<H", data, offset, value)
            with self.assertRaises(ValueError):
                package.validate_pe(data)
        self.assertEqual(package.validate_pe(synthetic_pe())["machine"], "AMD64")

    def test_build_info_incorrecto_no_produce_zip(self):
        with tempfile.TemporaryDirectory() as folder:
            binary = Path(folder) / "lumen.exe"
            binary.write_bytes(synthetic_pe())
            out = Path(folder) / "lumen.zip"
            for changes in [dict(version="0.0.0"), dict(os="linux"), dict(arch="aarch64"),
                            dict(debug=True), dict(legacy=True)]:
                with patch.object(package.subprocess, "check_output", return_value=self.info(**changes)):
                    with self.assertRaises(ValueError):
                        package.build_package(binary, out)
                self.assertFalse(out.exists())

    def test_zip_determinista_hashes_y_runner_ejecutado(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            binary = root / "lumen.exe"
            binary.write_bytes(synthetic_pe())
            instructions = root / "leeme.txt"
            instructions.write_text("QA; no Windows real")
            with patch.object(package.subprocess, "check_output", return_value=self.info()) as probe:
                manifest = package.build_package(binary, root / "uno.zip", Path("/runner"), instructions)
                package.build_package(binary, root / "dos.zip", Path("/runner"), instructions)
                self.assertEqual(probe.call_args.args[0], ["/runner", str(binary), "--build-info"])
            self.assertEqual((root / "uno.zip").read_bytes(), (root / "dos.zip").read_bytes())
            with zipfile.ZipFile(root / "uno.zip") as archive:
                names = archive.namelist()
                self.assertIn("lumen.exe", names)
                self.assertIn("stdlib/texto.nv", names)
                self.assertIn("LEEME-WINDOWS.txt", names)
                self.assertFalse(any(name.startswith("legacy/") for name in names))
                for name, digest in manifest["files"].items():
                    self.assertEqual(hashlib.sha256(archive.read(name)).hexdigest(), digest)
            self.assertEqual((root / "uno.zip.sha256").read_text().split()[0],
                             hashlib.sha256((root / "uno.zip").read_bytes()).hexdigest())

    def test_no_sobrescribe_ni_escribe_en_fuentes(self):
        with tempfile.TemporaryDirectory() as folder:
            binary = Path(folder) / "lumen.exe"
            binary.write_bytes(synthetic_pe())
            with self.assertRaises(ValueError):
                package.build_package(binary, binary)
            output = Path(folder) / "exists.zip"
            output.write_bytes(b"original")
            with self.assertRaises(ValueError):
                package.build_package(binary, output)
            self.assertEqual(output.read_bytes(), b"original")
            with self.assertRaises(ValueError):
                package.build_package(binary, ROOT / "Windows.zip")

    def test_fallo_del_runner_no_crea_paquete(self):
        with tempfile.TemporaryDirectory() as folder:
            binary = Path(folder) / "lumen.exe"
            binary.write_bytes(synthetic_pe())
            output = Path(folder) / "lumen.zip"
            with patch.object(package.subprocess, "check_output", side_effect=OSError("runner ausente")):
                with self.assertRaises(OSError):
                    package.build_package(binary, output)
            self.assertFalse(output.exists())

    def test_mutacion_del_ejecutable_durante_probe_se_rechaza(self):
        with tempfile.TemporaryDirectory() as folder:
            binary = Path(folder) / "lumen.exe"
            binary.write_bytes(synthetic_pe())
            output = Path(folder) / "lumen.zip"
            def mutate(*args, **kwargs):
                binary.write_bytes(synthetic_pe() + b"cambio")
                return self.info()
            with patch.object(package.subprocess, "check_output", side_effect=mutate):
                with self.assertRaisesRegex(ValueError, "cambió"):
                    package.build_package(binary, output)
            self.assertFalse(output.exists())


if __name__ == "__main__":
    unittest.main()
