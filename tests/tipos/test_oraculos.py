"""Tests del inventario y del oráculo; no confundir con programas LÚMEN."""
import json
from pathlib import Path
import unittest
from casos import all_cases, scalar_cases, runtime_cases
from verificar import static_matches, runtime_matches


class AssignabilityAuditTests(unittest.TestCase):
    def test_fixture_matches_reviewed_generator(self):
        expected = [{k: c[k] for k in ["id", "family", "source", "expected_codes"]}
                    | ({"context": c["context"]} if "context" in c else {}) for c in all_cases()]
        self.assertEqual(json.loads(Path(__file__).with_name("casos.json").read_text()), expected)

    def test_inventory_is_unique_and_covers_all_scalar_contexts(self):
        cases = all_cases()
        self.assertEqual(len(cases), 169)
        self.assertEqual(len({c["id"] for c in cases}), 169)
        self.assertEqual(len(scalar_cases()), 144)
        for context in ["declaracion", "reasignacion", "argumento", "retorno"]:
            self.assertEqual(sum(c.get("context") == context for c in cases), 36)
        self.assertEqual(len(runtime_cases()), 12)

    def test_argument_fixture_actually_invokes_the_function(self):
        for c in scalar_cases():
            if c["context"] == "argumento":
                self.assertIn("caso(origen);", c["source"])

    def test_codes_strip_ansi_before_matching(self):
        result = dict(exit=1, stdout="", stderr="\x1b[1;31mE031\x1b[0m incompatible")
        self.assertTrue(static_matches(result, ["E031"]))
        self.assertFalse(static_matches(result, []))
        self.assertFalse(static_matches(dict(result, exit=0), ["E031"]))

    def test_build_failure_is_not_expected_static_rejection(self):
        for result in [dict(exit=1, stdout="", stderr="compilador no encontrado"),
                       dict(exit=None, error="timeout"),
                       dict(exit=1, stdout="E020", stderr="")]:
            self.assertFalse(static_matches(result, ["E031"]))

    def test_runtime_requires_exact_output_and_no_stderr(self):
        good = dict(exit=0, stdout="entero\n7\n", stderr="")
        self.assertTrue(runtime_matches(good, "entero\n7\n"))
        for bad in [dict(good, exit=1), dict(good, stdout="decimal\n7\n"),
                    dict(good, stderr="warning"), dict(exit=None, error="timeout")]:
            self.assertFalse(runtime_matches(bad, "entero\n7\n"))


if __name__ == "__main__":
    unittest.main()
