"""Cierres de contenedores builtin; tokenización máxima, no parser Rust."""
from pathlib import Path
import unittest

from verificar_ebnf import Grammar

ROOT = Path(__file__).resolve().parents[2]


class ContextualTypeTests(unittest.TestCase):
    def setUp(self):
        self.grammar = Grammar((ROOT / "docs/spec/gramatica-base-verificada.ebnf").read_text())

    def test_cierres_compactos_y_espaciados_a_varias_profundidades(self):
        for source in [
            "lista<lista<entero>> m=datos;",
            "lista<lista<entero> > m=datos;",
            "array<option<array<integer>>> m=data;",
            "resultado<lista<entero>,opcion<texto>> m=datos;",
            "funcion entero f(prestado mut lista<opcion<entero>> x){retornar 1;}",
        ]:
            self.assertTrue(self.grammar.accepts(source), source)

    def test_terminal_contextual_no_es_mayor_ordinario(self):
        contextual = Grammar('program = "<", "<", TYPE_CLOSE, TYPE_CLOSE, ";" ;')
        # Use separate '<' so this tiny grammar does not require a << literal.
        self.assertTrue(contextual.accepts("< < >>;"))
        self.assertTrue(contextual.accepts("< < > >;"))
        self.assertFalse(contextual.accepts("< < >;"))
        self.assertFalse(contextual.accepts("< < >>>;"))
        ordinary = Grammar('program = ">", ">", ";" | ">>", ";" ;')
        self.assertEqual(ordinary.tokenize(">>"), [("PUNCT", ">>")])
        self.assertTrue(ordinary.accepts(">> ;"))
        self.assertFalse(Grammar('program = ">", ">", ";" | ">>", IDENT ;').accepts(">>;"))

    def test_no_se_pierde_ni_se_divide_el_shift_de_expresion_o_patron(self):
        for source in ["sea x=8 >> 1;", "sea x=8 > 1;", "sea x=8 >= 1;", "elegir(x){caso 8 >> 1: imprimir(1);}", "sea x=datos como lista<lista<entero>> >> 1;"]:
            self.assertTrue(self.grammar.accepts(source), source)
        for source in ["sea x=8 > > 1;", "elegir(x){caso 8 > > 1:}"]:
            self.assertFalse(self.grammar.accepts(source), source)
        self.assertEqual(self.grammar.tokenize(">> > >="), [("PUNCT", ">>"), ("PUNCT", ">"), ("PUNCT", ">=")])

    def test_consumo_completo_no_presta_media_unidad_a_tokens_ordinarios(self):
        for source in ["lista<lista<entero> m=datos;", "lista<lista<entero>,> m=datos;", "lista<entero>> m=datos;", "lista<lista<entero>>> m=datos;"]:
            self.assertFalse(self.grammar.accepts(source), source)
        self.assertTrue(self.grammar.accepts("lista<lista<entero>> m=datos; sea x=8 >> 1;"))


if __name__ == "__main__":
    unittest.main()
