"""La guarda sólo detecta artefactos: no elimina fixtures ni fuentes."""
import importlib.util
from pathlib import Path
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
SPEC = importlib.util.spec_from_file_location("workspace_limpio", ROOT / "scripts/verificar_workspace_limpio.py")
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)


class WorkspaceHygieneTests(unittest.TestCase):
    def test_fuentes_configuracion_documentos_y_fixtures_no_son_artefactos(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            for name in ["Cargo.lock", "README.md", "src/lib.rs", "tests/corpus.json", "tests/red/hola.gzip", "tests/caso.nv"]:
                path = root / name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_bytes(b"fixture")
            self.assertEqual(MODULE.artifacts(root), [])

    def test_directorios_generados_incluso_vacios_fallan(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            for name in ["target", ".cache", "entregas", "tests/__pycache__", "docs/desarrollo/resultados-sonda"]:
                (root / name).mkdir(parents=True)
            self.assertEqual(len(MODULE.artifacts(root)), 5)

    def test_logs_archivos_y_binarios_generados_fallan_sin_borrarse(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            names = ["ejecucion.log", "respaldo.tar.gz", "paquete.zip", "salida.stdout", "objeto.o"]
            for name in names:
                (root / name).write_text("conservar hasta respaldo")
            self.assertEqual(set(MODULE.artifacts(root)), set(names))
            self.assertTrue(all((root / name).read_text() == "conservar hasta respaldo" for name in names))

    def test_descendientes_cache_se_reportan_una_sola_vez(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            (root / "target/subdir").mkdir(parents=True)
            (root / "target/subdir/programa.exe").write_bytes(b"generated")
            self.assertEqual(MODULE.artifacts(root), ["target/"])


if __name__ == "__main__":
    unittest.main()
