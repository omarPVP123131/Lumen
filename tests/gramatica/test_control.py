"""Contratos independientes del subconjunto EBNF de patrones; no invocan Rust."""
from pathlib import Path
import unittest

from verificar_ebnf import Grammar

ROOT = Path(__file__).resolve().parents[2]


class ControlGrammarTests(unittest.TestCase):
    def setUp(self):
        self.grammar = Grammar((ROOT / "docs/spec/gramatica-base-verificada.ebnf").read_text())

    def test_iflet_guardlet_y_constructores_no_vacios(self):
        for source in [
            "if let some(x)=opt {} else {}",
            "sea (a,b)=dato sino {retornar;}",
            "si sea Caja{valor:x}=dato {} sino si listo {}",
            "if let State::Value([a,b])=data {}",
        ]:
            self.assertTrue(self.grammar.accepts(source), source)
        for source in ["si sea algun()=opt {}", "sea algun(x) opt sino {}", "si sea algun(x)=opt imprimir(x);"]:
            self.assertFalse(self.grammar.accepts(source), source)

    def test_pipe_no_entra_en_patrones_ni_argumentos_anidados(self):
        self.assertTrue(self.grammar.accepts("elegir (a | b) {caso 1 | 2 si c | d:imprimir(e | f);defecto:}"))
        for pattern in ["(a | b)", "Estado::Dato(a | b)", "[a | b]", "Caja{valor:a | b}"]:
            source = "elegir (x) {caso " + pattern + ":imprimir(1);}"
            self.assertFalse(self.grammar.accepts(source), source)

    def test_brazos_vacios_anidados_y_defecto_solo_al_final(self):
        for source in [
            "match (x) {}",
            "elegir (x) {caso 1:caso 2:{imprimir(2);} imprimir(3);defecto:}",
            "match (x) {case 1:match (y) {case 2:default:} print(1);default:}",
        ]:
            self.assertTrue(self.grammar.accepts(source), source)
        for source in [
            "match (x) {default:case 1:}",
            "match (x) {default:default:}",
            "match (x) {print(1);}",
            "match (x) {case 1 print(1);}",
        ]:
            self.assertFalse(self.grammar.accepts(source), source)

    def test_limites_de_subconjunto_no_son_certificacion_integral(self):
        self.assertTrue(self.grammar.accepts("si sea (a,b)=dato {}"))
        # First input is accepted by Rust and remains parser-only. The others
        # are outside this grammar's claims, not certified parser rejections.
        for source in [
            "si sea (a | b)=dato {}",
            "si sea (a,)=dato {}",
            "match (x) {case funcion() {}:}",
        ]:
            self.assertFalse(self.grammar.accepts(source), source)


if __name__ == "__main__":
    unittest.main()
