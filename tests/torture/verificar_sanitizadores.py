#!/usr/bin/env python3
"""ASan/UBSan C numérico y compuestos en proceso aislado, no certifica ausencia de leaks.
ASan reserva gran espacio virtual: no usa el RLIMIT_AS de ejecutar.py.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import signal
import subprocess
import time
from numericos import CASOS_NUMERICOS
from compuestos import CASOS_COMPUESTOS
from concurrencia import CASOS_CONCURRENCIA
from fuzz_cargas import CASOS_CARGAS, generated


def run(command, cwd, env):
    start = time.monotonic()
    p = subprocess.Popen(command, cwd=cwd, env=env, stdout=subprocess.PIPE,
                         stderr=subprocess.PIPE, text=True, start_new_session=True)
    timeout = False
    try:
        stdout, stderr = p.communicate(timeout=90)
    except subprocess.TimeoutExpired:
        timeout = True
        if os.name == 'posix':
            os.killpg(p.pid, signal.SIGKILL)
        else:
            p.kill()
        stdout, stderr = p.communicate()
    return dict(command=command, exit=p.returncode, stdout=stdout, stderr=stderr,
                timeout=timeout, seconds=time.monotonic()-start)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--lumen', type=Path, required=True)
    parser.add_argument('--out', type=Path, required=True)
    parser.add_argument("--bloque", choices=["todos","numerico","compuestos","concurrencia","fuzz_cargas"], default="todos")
    args = parser.parse_args()
    cli, out = args.lumen.resolve(), args.out.resolve()
    out.mkdir(parents=True, exist_ok=True)
    env = dict(os.environ, ASAN_OPTIONS='detect_leaks=0:halt_on_error=1',
               UBSAN_OPTIONS='halt_on_error=1:print_stacktrace=1')
    results = []
    selected = {"todos":CASOS_NUMERICOS+CASOS_COMPUESTOS+CASOS_CONCURRENCIA+CASOS_CARGAS+[generated(s) for s in range(10001,10017)],"numerico":CASOS_NUMERICOS,"compuestos":CASOS_COMPUESTOS,"concurrencia":CASOS_CONCURRENCIA,"fuzz_cargas":CASOS_CARGAS+[generated(s) for s in range(10001,10017)]}[args.bloque]
    for case in selected:
        source, exe = out/(case['name']+'.nv'), out/(case['name']+'.bin')
        source.write_text(case['code'])
        build = run([str(cli), 'build', '--aot', 'c', '--sanitize', '-L', str(Path(__file__).resolve().parents[2]/'stdlib'), str(source), '-o', str(exe)], out, env)
        run_env = dict(env)
        if case.get('sanitizer_gc'):
            run_env.update(LUMEN_GC_THRESHOLD='65536', LUMEN_GC_LOG='1')
            run_env['ASAN_OPTIONS'] += ':detect_stack_use_after_return=1'
        actual = run([str(exe)], out, run_env) if build['exit'] == 0 else None
        stderr_ok = actual is not None and not actual['stderr']
        if actual is not None and case.get('sanitizer_gc'):
            lines = actual['stderr'].splitlines()
            stderr_ok = bool(lines) and all(line.startswith('[rt-gc] #') for line in lines)
        ok = (actual is not None and not build['timeout'] and actual['exit'] == 0
              and not actual['timeout'] and stderr_ok and actual['stdout'] == case['expected'])
        results.append(dict(case=case['name'], status='PASS' if ok else 'FAIL',
                            build=build, actual=actual, environment={k:run_env[k] for k in ['ASAN_OPTIONS','UBSAN_OPTIONS','LUMEN_GC_THRESHOLD','LUMEN_GC_LOG'] if k in run_env}, expected=case['expected']))
        print(results[-1]['status'], case['name'], flush=True)
    data = dict(block=args.bloque,cli_sha256=hashlib.sha256(cli.read_bytes()).hexdigest(),
                scope='C ASan/UBSan, 90 s por subproceso; leak detection desactivada, no prueba de fugas ni cota global de memoria.',
                environment={k: env[k] for k in ['ASAN_OPTIONS', 'UBSAN_OPTIONS']},
                results=results, counts={k: sum(r['status']==k for r in results) for k in ['PASS','FAIL']})
    (out/'resultado.json').write_text(json.dumps(data, ensure_ascii=False, indent=2)+'\n')
    print(data['counts'])
    return bool(data['counts']['FAIL'])


if __name__ == '__main__':
    raise SystemExit(main())
