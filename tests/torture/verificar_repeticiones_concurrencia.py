#!/usr/bin/env python3
"""Repite cinco casos de scheduling sin convertir repeticiones en casillas nuevas.
No prueba ausencia de carreras ni justicia del scheduler. Hereda límites del runner.
"""
import argparse
import hashlib
import json
from pathlib import Path
from concurrencia import CASOS_CONCURRENCIA
from ejecutar import run, MODES, ROOT


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--lumen', required=True, type=Path)
    p.add_argument('--out', required=True, type=Path)
    p.add_argument('--veces', type=int, default=20)
    args = p.parse_args()
    if not 1 <= args.veces <= 100:
        p.error('--veces debe estar entre 1 y 100')
    cli, out = args.lumen.resolve(), args.out.resolve()
    out.mkdir(parents=True, exist_ok=True)
    binary_hash = hashlib.sha256(cli.read_bytes()).hexdigest()
    selected = {'canal_consumidores', 'canales_creados_en_workers', 'hilos_ids_vivos',
                'hilos_modulo_publico', 'mutex_callbacks_anidados'}
    results, builds = [], []
    for case in CASOS_CONCURRENCIA:
        if case['name'] not in selected:
            continue
        source = out / (case['name'] + '.nv')
        source.write_text(case['code'])
        for mode in MODES:
            name = case['name'] + '_' + mode
            if mode in ['vm', 'jit']:
                command = [str(cli), 'run', '--no-jit' if mode == 'vm' else '--jit',
                           '-L', str(ROOT/'stdlib'), str(source)]
            else:
                exe = out / (name + '.bin')
                build = run([str(cli), 'build', '--aot', mode, '-L', str(ROOT/'stdlib'),
                             str(source), '-o', str(exe)], out, name+'_build')
                builds.append(dict(case=case['name'], mode=mode, build=build))
                if build['exit'] != 0 or build['timeout']:
                    results.append(dict(case=case['name'], mode=mode, status='FAIL', build=build))
                    continue
                command = [str(exe)]
            for iteration in range(args.veces):
                actual = run(command, out, name+'_'+str(iteration))
                ok = (actual['exit'] == 0 and not actual['timeout'] and not actual['stderr']
                      and actual['stdout'] == case['expected'])
                results.append(dict(case=case['name'], mode=mode, iteration=iteration,
                                    actual=actual, expected=case['expected'],
                                    status='PASS' if ok else 'FAIL'))
            print(name, sum(r['status']=='PASS' for r in results
                            if r['case']==case['name'] and r['mode']==mode), '/', args.veces,
                  flush=True)
    unchanged = hashlib.sha256(cli.read_bytes()).hexdigest() == binary_hash
    counts = {s: sum(r['status']==s for r in results) for s in ['PASS', 'FAIL']}
    data = dict(allocator_environment={'MALLOC_ARENA_MAX':'2'}, cli_sha256=binary_hash, binary_unchanged=unchanged, repetitions=args.veces,
                results=results, builds=builds, counts=counts,
                note='Repeticiones acotadas; no ausencia de carreras ni nuevas casillas del catálogo.')
    (out/'resultado.json').write_text(json.dumps(data, ensure_ascii=False, indent=2)+'\n')
    print(counts)
    return 1 if counts['FAIL'] or not unchanged else 0


if __name__ == '__main__':
    raise SystemExit(main())
