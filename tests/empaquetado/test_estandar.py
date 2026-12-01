import hashlib
import json
from pathlib import Path
import sys
import tarfile
import tempfile
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts"))
import empaquetar_estandar as package


class StandardPackageTests(unittest.TestCase):
    def info(self, legacy=False, debug=False):
        return json.dumps({"version": (ROOT / "VERSION").read_text().strip(), "legacy": legacy, "debug": debug,
                           "os": "linux", "arch": "x86_64"})

    def test_rechaza_binario_de_version_anterior(self):
        with tempfile.TemporaryDirectory() as folder:
            output = Path(folder) / "standard.tar.gz"
            old = json.loads(self.info())
            old["version"] = "3.100.0"
            with patch.object(package.subprocess, "check_output", return_value=json.dumps(old)):
                with self.assertRaisesRegex(ValueError, "VERSION"):
                    package.build_package(Path(folder) / "lumen", output)
            self.assertFalse(output.exists())

    def test_rechaza_ejecutable_legacy_sin_escribir_paquete(self):
        with tempfile.TemporaryDirectory() as folder:
            output = Path(folder) / "standard.tar.gz"
            with patch.object(package.subprocess, "check_output", return_value=self.info(legacy=True)):
                with self.assertRaisesRegex(ValueError, "legacy"):
                    package.build_package(Path(folder) / "lumen", output)
            self.assertFalse(output.exists())

    def test_debug_no_se_presenta_como_release(self):
        with tempfile.TemporaryDirectory() as folder:
            output = Path(folder) / "standard.tar.gz"
            with patch.object(package.subprocess, "check_output", return_value=self.info(debug=True)):
                with self.assertRaisesRegex(ValueError, "debug"):
                    package.build_package(Path(folder) / "lumen", output)
            self.assertFalse(output.exists())

    def test_contenido_explicito_checksum_y_modo_ejecutable(self):
        with tempfile.TemporaryDirectory() as folder:
            binary = Path(folder) / "binary"
            binary.write_bytes(b"test executable; no es una compilacion real")
            output = Path(folder) / "standard.tar.gz"
            with patch.object(package.subprocess, "check_output", return_value=self.info()):
                manifest = package.build_package(binary, output)
            with tarfile.open(output) as tar:
                names = tar.getnames()
                self.assertIn("stdlib/texto.nv", names)
                self.assertIn("stdlib/http_minimo.nv", names)
                self.assertIn("examples/http_servidor_minimo.nv", names)
                self.assertIn("docs/desarrollo/contrato-http-servidor-0013.md", names)
                self.assertIn("docs/desarrollo/contrato-memoria-0014.md", names)
                self.assertIn("docs/desarrollo/reporte-memoria-0014.md", names)
                self.assertIn("examples/hello.nv", names)
                self.assertIn("LICENSE", names)
                self.assertEqual(tar.getmember("lumen").mode, 0o755)
                self.assertFalse(any(n.startswith(("legacy/", "web/", "crates/")) for n in names))
                self.assertFalse(any("wasm" in n.lower() or n.endswith(".nvc") for n in names))
                for name, checksum in manifest["files"].items():
                    self.assertEqual(hashlib.sha256(tar.extractfile(name).read()).hexdigest(), checksum)
            checksum = output.with_name(output.name + ".sha256").read_text().split()[0]
            self.assertEqual(hashlib.sha256(output.read_bytes()).hexdigest(), checksum)

    def test_no_escribe_artefactos_dentro_del_repo(self):
        with self.assertRaisesRegex(ValueError, "fuera del repositorio"):
            package.build_package(ROOT / "binary", ROOT / "standard.tar.gz")


if __name__ == "__main__":
    unittest.main()
