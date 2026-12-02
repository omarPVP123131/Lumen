"""Tests del reconocedor independiente; no pretenden verificar todo el lenguaje."""
import unittest
from verificar_ebnf import Grammar


class RecognizerTests(unittest.TestCase):
    def test_consumo_completo(self):
        grammar = Grammar('program = "x", ";" ;')
        self.assertTrue(grammar.accepts("x;"))
        self.assertFalse(grammar.accepts("x;;"))

    def test_alternativas_y_opcionales(self):
        grammar = Grammar('program = ("x" | "y"), [";"], {"!"} ;')
        for source in ["x", "y;", "x;!!"]:
            self.assertTrue(grammar.accepts(source))

    def test_recursion_derecha(self):
        grammar = Grammar('program = "x" | "(", program, ")" ;')
        self.assertTrue(grammar.accepts("((x))"))
        self.assertFalse(grammar.accepts("((x)"))

    def test_repeticion_anulable_termina(self):
        grammar = Grammar('program = { ["x"] } ;')
        self.assertTrue(grammar.accepts(""))
        self.assertTrue(grammar.accepts("x x"))

    def test_referencia_indefinida(self):
        with self.assertRaises(ValueError):
            Grammar('program = undefined ;')

    def test_regla_duplicada(self):
        with self.assertRaises(ValueError):
            Grammar('program = "x" ; program = "y" ;')

    def test_gramatica_malformada(self):
        with self.assertRaises(ValueError):
            Grammar('program = ["x" ;')

    def test_recursion_izquierda_se_diagnostica(self):
        grammar = Grammar('program = program, "x" | "x" ;')
        with self.assertRaises(ValueError):
            grammar.accepts("x")

    def test_comentarios_y_urls_en_cadenas(self):
        grammar = Grammar('(* comment *) program = STRING, ";" ;')
        self.assertTrue(grammar.accepts('"https://ejemplo.test"; // comment'))

    def test_categorias_lexicas(self):
        grammar = Grammar('program = IDENT, "=", ( INT | FLOAT ), ";" ;')
        self.assertTrue(grammar.accepts("value=2.5;"))
        self.assertTrue(grammar.accepts("value=2;"))
        self.assertFalse(grammar.accepts("2=2;"))

    def test_caracter_fuera_de_alcance_no_es_rechazo_sintactico(self):
        grammar = Grammar('program = "x" ;')
        with self.assertRaises(ValueError):
            grammar.accepts("x @")

    def test_receptores_contextuales_siguen_siendo_identificadores(self):
        grammar = Grammar('program = "borrowed", "mut", "self", ";", IDENT, ";" ;')
        self.assertTrue(grammar.accepts("borrowed mut self; self;"))
        self.assertTrue(grammar.accepts("borrowed mut self; other;"))
        self.assertFalse(grammar.accepts("borrowed mut other; self;"))
        self.assertEqual(grammar.tokenize("self")[0], ("IDENT", "self"))

    def test_mutacion_de_regla_cambia_aceptacion(self):
        original = Grammar('program = "function", IDENT, "(", ")", "{" , "}" ;')
        changed = Grammar('program = "function", IDENT, IDENT, "(", ")", "{" , "}" ;')
        sample = "function hello() {}"
        self.assertTrue(original.accepts(sample))
        self.assertFalse(changed.accepts(sample))


if __name__ == "__main__":
    unittest.main()
