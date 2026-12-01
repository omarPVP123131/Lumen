"""Tests del oráculo/generador 0010: no requieren el compilador."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from fuzz_cargas import evaluate, generated, CASOS_CARGAS, i64
from verificar_fuzz_acotado import frontend_corpus
from ejecutar import run


class OracleTests(unittest.TestCase):
    def test_wrap(self):
        self.assertEqual(i64(1 << 63), -(1 << 63))
        self.assertEqual(evaluate('+', (1 << 63)-1, 1), -(1 << 63))
        self.assertEqual(evaluate('*', (1 << 62), 4), 0)
        self.assertEqual(evaluate('-', -(1 << 63), 1), (1 << 63)-1)

    def test_division_and_modulo(self):
        self.assertEqual(evaluate('/', -7, 3), -2)
        self.assertEqual(evaluate('/', 7, -3), -2)
        self.assertEqual(evaluate('/', -(1 << 63), -1), -(1 << 63))
        self.assertEqual(evaluate('%', -7, -3), 2)
        self.assertEqual(evaluate('%', 7, -3), 1)
        with self.assertRaises(ZeroDivisionError): evaluate('/', 1, 0)

    def test_bits(self):
        for op, a, b, answer in [('<<',1,63,-(1 << 63)),('>>',-8,2,-2),
                                  ('&',-1,7,7),('|',8,3,11),('^',7,3,4)]:
            self.assertEqual(evaluate(op,a,b),answer)
        with self.assertRaises(ValueError): evaluate('???',0,0)

    def test_reproducibility_and_size(self):
        a=generated(10001); b=generated(10001); c=generated(10002)
        self.assertEqual(a,b); self.assertNotEqual(a['code'],c['code'])
        self.assertEqual(len(a['expected'].splitlines()),20)
        self.assertLess(len(a['code']),32768)
        self.assertEqual(a['coverage'],[])

    def test_frontend_corpus(self):
        cases=frontend_corpus(10001)
        self.assertEqual(cases,frontend_corpus(10001))
        self.assertEqual(len(cases),108)
        self.assertEqual(len({c['name'] for c in cases}),len(cases))
        self.assertLess(max(len(c['code'].encode()) for c in cases),4096)
        self.assertEqual(sum(c['expected_exit'] is not None for c in cases),8)

    def test_loads(self):
        self.assertEqual(len(CASOS_CARGAS),9)
        c={c['name']:c for c in CASOS_CARGAS}
        self.assertEqual(len(c['fuente_1000_lineas']['code'].splitlines()),1000)
        self.assertEqual(c['criba_2000']['expected'],'303\n277050\n')
        self.assertEqual(c['recursion_100']['expected'],'5050\n')
        self.assertEqual(c['loop_millon']['expected'],'1000000\n499999500000\n')
        self.assertEqual(len(c['matriz_16']['expected'].splitlines()),256)


class RunnerTests(unittest.TestCase):
    def test_timeout_and_transcript(self):
        with tempfile.TemporaryDirectory() as tmp:
            a=run([sys.executable,'-c','import time; print("inicio",flush=True); time.sleep(30)'],Path(tmp),'timeout',timeout=0.2)
            self.assertTrue(a['timeout']); self.assertNotEqual(a['exit'],0)
            self.assertEqual(a['stdout'],'inicio\n')
            # The recorded result must remain JSON serializable even with unknown RAM.
            json.dumps(a)

    def test_normal_exit_and_stderr(self):
        with tempfile.TemporaryDirectory() as tmp:
            a=run([sys.executable,'-c','import sys; print("salida"); print("error",file=sys.stderr); sys.exit(7)'],Path(tmp),'exit')
            self.assertFalse(a['timeout']); self.assertEqual(a['exit'],7)
            self.assertEqual(a['stdout'],'salida\n'); self.assertEqual(a['stderr'],'error\n')


if __name__=='__main__':
    unittest.main()
