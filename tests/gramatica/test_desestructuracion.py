"""Subconjunto mantenido de declaraciones/reasignaciones; no ejecuta Rust."""
from pathlib import Path
import unittest

from verificar_ebnf import Grammar

ROOT = Path(__file__).resolve().parents[2]


class DestructureGrammarTests(unittest.TestCase):
    def setUp(self):
        self.grammar = Grammar((ROOT / "docs/spec/gramatica-base-verificada.ebnf").read_text())

    def test_declaraciones_requieren_tipo_por_destino_salvo_descarte(self):
        for source in ["sea a, sea b=(1,2);", "integer a, string b=datos;", "sea a, _, sea c=datos;", "sea _, let b=datos;"]:
            self.assertTrue(self.grammar.accepts(source), source)
        for source in ["sea a,b=datos;", "let a,b=datos;", "sea (a,b)=datos;", "sea a,entero=datos;"]:
            self.assertFalse(self.grammar.accepts(source), source)

    def test_reasignacion_solo_destinos_ident_simples(self):
        for source in ["a,b=datos;", "_,b=datos;", "a,_,c=(1,2,3);"]:
            self.assertTrue(self.grammar.accepts(source), source)
        for source in ["a,b.campo=datos;", "a,b[0]=datos;", "a,b,=datos;", "(a,b)=datos;"]:
            self.assertFalse(self.grammar.accepts(source), source)

    def test_tupla_valor_anidada_coma_final_no_extiende_patrones(self):
        for source in ["sea a,sea b=(1,(2,3));", "a,b=(1,2,);", "imprimir((1,2,));"]:
            self.assertTrue(self.grammar.accepts(source), source)
        # Calls still forbid a trailing comma; singleton tuples are out of scope.
        for source in ["a,b=(1,);", "imprimir(1,);", "elegir(x){caso (a | b):}"]:
            self.assertFalse(self.grammar.accepts(source), source)

    def test_guion_bajo_literal_sigue_siendo_identificador(self):
        grammar = Grammar('program = "_", ";", IDENT, ";" ;')
        self.assertEqual(grammar.tokenize("_"), [("IDENT", "_")])
        self.assertTrue(grammar.accepts("_; _;"))
        self.assertTrue(grammar.accepts("_; nombre;"))


if __name__ == "__main__":
    unittest.main()
