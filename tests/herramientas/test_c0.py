"""El oráculo no confunde un fallo de compilación/ejecución con salida válida."""
import unittest
from verificar_c0 import matches


class C0OracleTests(unittest.TestCase):
    def test_success_requires_exact_output_exit_and_empty_stderr(self):
        self.assertTrue(matches(dict(exit=7, stdout="top\n", stderr=""), 7, "top\n"))
        for result in [dict(exit=0, stdout="top\n", stderr=""),
                       dict(exit=7, stdout="", stderr=""),
                       dict(exit=7, stdout="top\n", stderr="warning"),
                       dict(exit=None, error="timeout")]:
            self.assertFalse(matches(result, 7, "top\n"))

    def test_invalid_exit_requires_its_diagnostic_not_just_status_one(self):
        self.assertTrue(matches(dict(exit=1, stdout="", stderr="E107: inválido\n"), 1, "", "E107"))
        self.assertFalse(matches(dict(exit=1, stdout="", stderr="compilador no encontrado"), 1, "", "E107"))
        self.assertFalse(matches(dict(exit=0, stdout="", stderr="E107"), 1, "", "E107"))


if __name__ == "__main__":
    unittest.main()
