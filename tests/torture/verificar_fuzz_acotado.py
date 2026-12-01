#!/usr/bin/env python3
"""0010: corpus frontend y programas generados con oráculo independiente.
No es fuzzing prolongado/libFuzzer ni prueba de bytecode malicioso.
"""
import argparse
import hashlib
import json
from pathlib import Path
import random
from ejecutar import run, ROOT, MODES
from fuzz_cargas import generated, CASOS_CARGAS


def frontend_corpus(seed):
    r = random.Random(seed)
    cases = [('valido_unicode', 'texto s="é🚀"; imprimir(s);', 0),
             ('valido_vacio', '', 0),
             ('invalido_expresion', 'entero x = ;', 1),
             ('invalido_cierre', 'funcion entero f() {retornar 1;', 1)]
    alphabet = ['funcion', 'entero', 'texto', 'si', 'sino', 'retornar', 'imprimir',
                'sea', 'intentar', 'atrapar', '(', ')', '{', '}', '[', ']', ';',
                '=', '+', '*', '42', '0', '"é🚀"', 'ñ', '🚀', '\\', '"', '//x\n']
    for n in range(48):
        cases.append((f'tokens_{n}', ' '.join(r.choice(alphabet) for _ in range(r.randint(1,96))), None))
    for n in range(32):
        cases.append((f'texto_{n}', ''.join(r.choice('abc012{}[]();\n\t"\\é🚀中\x00')
                                           for _ in range(r.randint(1,512))), None))
    base='funcion entero f(entero n) {si n<1 {retornar 0;} retornar n+f(n-1);} imprimir(f(8));'
    for n, cut in enumerate(sorted(r.sample(range(1,len(base)),20))):
        cases.append((f'truncado_{n}',base[:cut],None))
    for depth in [8,32,96,192]:
        cases.append((f'nesting_{depth}', 'imprimir('+'('*depth+'1'+')'*depth+');', 0))
    return [dict(name=name, code=code, expected_exit=expected) for name,code,expected in cases]


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('--lumen', type=Path, required=True)
    p.add_argument('--out', type=Path, required=True)
    p.add_argument('--seed', type=int, default=10001)
    p.add_argument('--n', type=int, default=16)
    p.add_argument('--bloque', choices=['todos','frontend','generados','cargas'], default='todos')
    args=p.parse_args()
    if not 1<=args.n<=64: p.error('--n debe estar entre 1 y 64')
    out=args.out.resolve(); out.mkdir(parents=True,exist_ok=False)
    cli=args.lumen.resolve(); sha=hashlib.sha256(cli.read_bytes()).hexdigest()
    results=[]
    def persist():
        data=dict(cli_sha256=sha,binary_unchanged=hashlib.sha256(cli.read_bytes()).hexdigest()==sha,
                  seed=args.seed,n=args.n,block=args.bloque,
                  limits='CPU 30 s; AS 768 MiB; file 32 MiB; wall 35 s por proceso',
                  allocator_environment={'MALLOC_ARENA_MAX':'2'},results=results,
                  counts={s:sum(r['status']==s for r in results) for s in ['PASS','FAIL']})
        (out/'resultado.json').write_text(json.dumps(data,ensure_ascii=False,indent=2)+'\n')
        return data
    if args.bloque in ['todos','frontend']:
        for case in frontend_corpus(args.seed):
            source=out/(case['name']+'.nv');source.write_text(case['code'])
            actual=run([str(cli),'check',str(source)],out,case['name'])
            ok=(actual['exit'] in [0,1] and not actual['timeout']
                and 'panicked at' not in actual['stderr']
                and (case['expected_exit'] is None or actual['exit']==case['expected_exit']))
            results.append(dict(case=case['name'],kind='frontend',status='PASS' if ok else 'FAIL',
                                source_sha256=hashlib.sha256(source.read_bytes()).hexdigest(),
                                expected_exit=case['expected_exit'],actual=actual,
                                oracle='robustez solamente' if case['expected_exit'] is None else 'aceptación/rechazo conocido'))
            persist(); print(results[-1]['status'],case['name'],flush=True)
    cases=[]
    if args.bloque in ['todos','generados']: cases += [generated(s) for s in range(args.seed,args.seed+args.n)]
    if args.bloque in ['todos','cargas']: cases += CASOS_CARGAS
    for case in cases:
        source=out/(case['name']+'.nv');source.write_text(case['code'])
        for mode in MODES:
            tag=case['name']+'_'+mode; build=None
            if mode in ['vm','jit']:
                command=[str(cli),'run','--no-jit' if mode=='vm' else '--jit',str(source)]
            else:
                exe=out/(tag+'.bin')
                build=run([str(cli),'build','--aot',mode,str(source),'-o',str(exe)],out,tag+'_build')
                command=[str(exe)]
            actual=run(command,out,tag) if build is None or (build['exit']==0 and not build['timeout']) else None
            ok=(actual is not None and actual['exit']==0 and not actual['timeout']
                and not actual['stderr'] and actual['stdout']==case['expected'])
            results.append(dict(case=case['name'],seed=case.get('seed'),kind='generated' if 'seed' in case else 'load',
                                mode=mode,status='PASS' if ok else 'FAIL',build=build,actual=actual,
                                expected=case['expected'],coverage=case['coverage'],
                                source_sha256=hashlib.sha256(source.read_bytes()).hexdigest()))
            persist(); print(results[-1]['status'],tag,flush=True)
    data=persist(); print(data['counts'])
    return int(bool(data['counts']['FAIL']) or not data['binary_unchanged'])


if __name__=='__main__':
    raise SystemExit(main())
