"""Cursor contextual: estados alternativos, consumo y balance finito."""
import itertools
import json
import os
from pathlib import Path
import unittest

from verificar_ebnf import Grammar


class TypeCloseCursorTests(unittest.TestCase):
    def test_no_presta_media_unidad_a_literal_categoria_ni_eof(self):
        for tail, source in [('IDENT', '>> nombre'), ('INT', '>> 1'), ('STRING', '>> "x"'), ('">"', '>> >')]:
            grammar = Grammar('program = TYPE_CLOSE, ' + tail + ' ;')
            self.assertFalse(grammar.accepts(source), (tail, source))
        self.assertFalse(Grammar('program = TYPE_CLOSE ;').accepts('>>'))
        self.assertTrue(Grammar('program = TYPE_CLOSE ;').accepts('>'))
        self.assertTrue(Grammar('program = TYPE_CLOSE, TYPE_CLOSE ;').accepts('>>'))
        # An ordinary > must not consume the pending half either.
        self.assertFalse(Grammar('program = TYPE_CLOSE, ">" ;').accepts('>>'))

    def test_memo_y_alternativas_no_comparten_estado_pendiente_mutable(self):
        grammar = Grammar('program = ( close, IDENT | close, close ), ";" ; close = TYPE_CLOSE ;')
        self.assertTrue(grammar.accepts('>>;'))
        self.assertTrue(grammar.accepts('> nombre;'))
        self.assertFalse(grammar.accepts('>> nombre;'))
        recursive = Grammar('program = nested, ";" ; nested = "<", ( nested | IDENT ), TYPE_CLOSE ;')
        self.assertTrue(recursive.accepts('< < x >>;'))
        self.assertFalse(recursive.accepts('< < x >;'))
        # Failed matches do not contaminate a later call.
        self.assertTrue(grammar.accepts('>>;'))

    def test_tokenizacion_maxima_no_convierte_dos_mayores_en_shift(self):
        grammar = Grammar('program = TYPE_CLOSE, TYPE_CLOSE, ">>", INT ;')
        self.assertEqual(grammar.tokenize('>>>>1'), [('PUNCT', '>>'), ('PUNCT', '>>'), ('INT', '1')])
        self.assertTrue(grammar.accepts('>>>>1'))
        self.assertTrue(grammar.accepts('> > >>1'))
        self.assertFalse(grammar.accepts('>> > >1'))
        # The standalone > alternative keeps malformed input in this tiny
        # grammar's lexical contract; lexical errors must never count as rejects.
        ordinary = Grammar('program = INT, ">>", INT | ">" ;')
        self.assertTrue(ordinary.accepts('8>>1'))
        self.assertFalse(ordinary.accepts('8> >1'))

    def test_balance_generado_a_profundidad_seis_sin_heuristica_de_anidacion(self):
        grammar = Grammar('program = nested, ";" ; nested = "L", "<", ( nested | "int" ), TYPE_CLOSE ;')
        observations, sources = [], set()
        for depth in range(1, 7):
            for breaks in itertools.product(['', ' '], repeat=depth - 1):
                closings = '>'.join([''] + list(breaks) + [''])
                valid = 'L<' * depth + 'int' + closings + ';'
                missing = 'L<' * depth + 'int' + '>' * (depth - 1) + ';'
                extra = 'L<' * depth + 'int' + '>' * (depth + 1) + ';'
                actual = [grammar.accepts(source) for source in [valid, missing, extra]]
                self.assertEqual(actual, [True, False, False], valid)
                sources.update([valid, missing, extra])
                observations.append(dict(depth=depth, valid=valid, missing=missing, extra=extra, accepted=actual))
        self.assertEqual(len(observations), 63)
        self.assertEqual(len(sources), 75)
        if os.environ.get('LUMEN_GRAMMAR_OUT'):
            output = Path(os.environ['LUMEN_GRAMMAR_OUT'])
            output.mkdir(parents=True, exist_ok=True)
            report = dict(status='PASS', balanced_variants=63, evaluations=189, unique_sources=75,
                          scope='Gramática sintética independiente, finita, no corpus Rust ni tests adicionales.',
                          observations=observations)
            (output / 'matriz-type-close.json').write_text(json.dumps(report, ensure_ascii=False, indent=2) + '\n')


if __name__ == '__main__':
    unittest.main()
