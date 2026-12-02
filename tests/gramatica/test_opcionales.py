"""Opcionales builtin; avidez de parse_type y léxico distinto de ternario/Elvis."""
import json
import os
from pathlib import Path
import unittest

from verificar_ebnf import Grammar

ROOT = Path(__file__).resolve().parents[2]


class OptionalGrammarTests(unittest.TestCase):
    def setUp(self):
        self.grammar = Grammar((ROOT / 'docs/spec/gramatica-base-verificada.ebnf').read_text())

    def test_sufijos_builtin_repetidos_y_cierres_a_distintos_niveles(self):
        for source in ['entero? x=ninguno;', 'integer?? x=none;', 'lista<entero?> m=datos;', 'lista<lista<entero>>? m=datos;', 'resultado<entero?,texto?>? m=datos;', 'funcion entero? f(entero? x){retornar x;}']:
            self.assertTrue(self.grammar.accepts(source), source)
        # IDENT? remains out of the maintained type rules, even in contexts
        # where Rust may accept it. No universal rejection claim for Rust.
        self.assertFalse(self.grammar.accepts('Punto? x=datos;'))

    def test_maximo_recorrido_no_presta_pregunta_a_ternario_tras_cast(self):
        self.assertFalse(self.grammar.accepts('sea x=dato como entero ? uno:dos;'))
        self.assertTrue(self.grammar.accepts('sea x=(dato como entero)?uno:dos;'))
        self.assertTrue(self.grammar.accepts('sea x=dato como entero ?: otro;'))
        greedy = Grammar('program = "T", TYPE_SUFFIX, "?", IDENT, ";" ;')
        self.assertFalse(greedy.accepts('T?x;'))
        repeated = Grammar('program = "T", TYPE_SUFFIX, IDENT, ";" ;')
        self.assertTrue(repeated.accepts('T???x;'))
        pending = Grammar('program = TYPE_CLOSE, TYPE_SUFFIX, TYPE_CLOSE, TYPE_SUFFIX ;')
        self.assertTrue(pending.accepts('>>??'))
        self.assertFalse(pending.accepts('>>?>>'))

    def test_tokens_pregunta_elvis_y_seguro_no_se_fragmentan(self):
        grammar = Grammar('program = "T", TYPE_SUFFIX, ";" ;')
        self.assertEqual(grammar.tokenize('? ?: ?.'), [('PUNCT','?'), ('PUNCT','?:'), ('PUNCT','?.')])
        self.assertTrue(grammar.accepts('T??;'))
        self.assertFalse(grammar.accepts('T?:;'))
        self.assertFalse(grammar.accepts('T?.;'))
        self.assertFalse(self.grammar.accepts('entero?: x=datos;'))
        self.assertFalse(self.grammar.accepts('elegir(x){caso y como entero?:}'))
        self.assertTrue(self.grammar.accepts('elegir(x){caso y como entero? :}'))

    def test_matriz_finita_64_variantes_interior_exterior(self):
        grammar = Grammar('program = type, ";" ; type = atom, TYPE_SUFFIX ; atom = "T" | "L", "<", type, TYPE_CLOSE ;')
        observations, sources = [], set()
        for depth in range(1, 5):
            for inner in range(4):
                for outer in range(4):
                    source = 'L<' * depth + 'T' + '?' * inner + '>' * depth + '?' * outer + ';'
                    accepted = grammar.accepts(source)
                    self.assertTrue(accepted, source)
                    sources.add(source)
                    observations.append(dict(depth=depth, inner=inner, outer=outer, source=source, accepted=accepted))
        self.assertEqual(len(sources), 64)
        if os.environ.get('LUMEN_GRAMMAR_OUT'):
            output = Path(os.environ['LUMEN_GRAMMAR_OUT'])
            output.mkdir(parents=True, exist_ok=True)
            report = dict(status='PASS', variants=64, unique_sources=64, scope='Gramática sintética, no corpus Rust ni tests adicionales.', observations=observations)
            (output / 'matriz-opcionales.json').write_text(json.dumps(report, ensure_ascii=False, indent=2) + '\n')


if __name__ == '__main__':
    unittest.main()
