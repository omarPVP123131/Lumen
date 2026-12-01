"""La frontera explícita de tipo no universaliza el inicio ambiguo de sentencia."""
from pathlib import Path
import unittest
from verificar_ebnf import Grammar

ROOT = Path(__file__).resolve().parents[2]


class ExplicitNominalTypes(unittest.TestCase):
    def setUp(self):
        self.grammar = Grammar((ROOT / 'docs/spec/gramatica-base-verificada.ebnf').read_text())

    def test_firmas_campos_casts_y_primer_parametro_nominal(self):
        for source in [
            'funcion Caja<Punto>? f(Caja<T> x){retornar x;}',
            'estructura Caja<T>{campo:Caja<T>}',
            'estructura C{campo:Caja<lista<Punto?>>?}',
            'sea x=dato como Caja<Punto>?;',
            'rasgo R{funcion Punto? f(Punto? x);}',
            'impl P{funcion entero f(x:Caja<Punto>){retornar 1;}}',
        ]:
            self.assertTrue(self.grammar.accepts(source), source)

    def test_no_se_amplia_la_declaracion_directa_ambigua(self):
        self.assertTrue(self.grammar.accepts('a<b>c;'))
        for source in ['Punto? x=ninguno;', 'Caja<Punto> x=datos;',
                       'Caja<entero>? x=ninguno;']:
            self.assertFalse(self.grammar.accepts(source), source)

    def test_argumentos_requieren_tipos_cierres_y_separadores(self):
        for source in ['estructura C{campo:Caja<>}',
                       'funcion entero f(Caja<Punto,> x){retornar 1;}',
                       'estructura C{campo:Caja<Punto}',
                       'sea x=dato como Caja<Punto>>;']:
            self.assertFalse(self.grammar.accepts(source), source)


if __name__ == '__main__':
    unittest.main()
