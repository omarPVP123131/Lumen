"""Inventario de métodos y enlaces; no es medida de cobertura ejecutada."""
import json
import os
from pathlib import Path
import re
import unittest

from verificar_ebnf import Grammar

ROOT = Path(__file__).resolve().parents[2]


def parser_entries(source):
    source = source.split("#[cfg(test)]", 1)[0]
    return re.findall(r"^    (?:pub )?fn (parse(?:_[A-Za-z0-9_]+)?)\(", source, re.M)


def check_inventory(source, inventory):
    actual = parser_entries(source)
    listed = [method for family in inventory["families"] for method in family["methods"]]
    if len(listed) != len(set(listed)) or set(actual) != set(listed):
        raise ValueError("Review parser inventory: missing=%r stale=%r duplicate=%r" %
                         (sorted(set(actual) - set(listed)), sorted(set(listed) - set(actual)),
                          len(listed) != len(set(listed))))


class CoverageInventoryTests(unittest.TestCase):
    def setUp(self):
        self.inventory = json.loads((ROOT / "tests/gramatica/cobertura-parser.json").read_text())
        self.source = (ROOT / self.inventory["source"]).read_text()

    def test_metodos_parse_tienen_clasificacion_explicita(self):
        check_inventory(self.source, self.inventory)
        if os.environ.get("LUMEN_GRAMMAR_OUT"):
            output = Path(os.environ["LUMEN_GRAMMAR_OUT"])
            output.mkdir(parents=True, exist_ok=True)
            report = dict(scope=self.inventory["scope"], integral_certified=False,
                          methods=len(parser_entries(self.source)), families=len(self.inventory["families"]),
                          status="PASS", classification=self.inventory["families"])
            (output / "cobertura-parser.json").write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n")

    def test_enlaces_a_reglas_y_casos_no_son_ficticios(self):
        grammar = Grammar((ROOT / self.inventory["maintained_grammar"]).read_text())
        cases = {case["id"]: case for case in json.loads((ROOT / "tests/gramatica/corpus.json").read_text())["cases"]}
        family_ids = set()
        for family in self.inventory["families"]:
            self.assertNotIn(family["id"], family_ids)
            family_ids.add(family["id"])
            self.assertTrue(set(family["ebnf_rules"]) <= set(grammar.rules), family["id"])
            self.assertTrue(set(family["case_ids"]) <= set(cases), family["id"])
            for case_id in family["case_ids"]:
                self.assertTrue((ROOT / "tests/gramatica" / cases[case_id]["file"]).is_file())
            if family["status"] == "partial-subset":
                self.assertTrue(family["ebnf_rules"] and family["case_ids"], family["id"])

    def test_metodo_nuevo_no_pasa_por_un_inventario_viejo(self):
        anchor = "impl Parser {"
        self.assertEqual(self.source.count(anchor), 1)
        changed = self.source.replace(anchor, anchor + "\n    fn parse_sonda_seguridad(&mut self) {}", 1)
        with self.assertRaisesRegex(ValueError, "parse_sonda_seguridad"):
            check_inventory(changed, self.inventory)

    def test_clasificar_no_se_presenta_como_certificar_todo(self):
        self.assertFalse(self.inventory["integral_certified"])
        for family in self.inventory["families"]:
            self.assertIn(family["status"], {"partial-subset", "parser-only", "restricted", "infrastructure"})
            self.assertTrue(family["methods"] and family["limits"].strip(), family["id"])
        # At least one acknowledged uncovered area must remain visible.
        self.assertTrue(any(not family["ebnf_rules"] for family in self.inventory["families"]))


if __name__ == "__main__":
    unittest.main()
