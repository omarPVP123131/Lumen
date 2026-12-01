#!/usr/bin/env python3
"""0014: valor/referencia/vida; oráculos explícitos, cinco motores, C instrumentado."""
import argparse
from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import re
import signal
import subprocess
import time
from casos import CASOS

ROOT=Path(__file__).resolve().parents[2]
GC=re.compile(r'\[rt-gc\] #\d+ swept=\d+ objs \(\d+ B\) live=\d+ B next_thr=\d+ B|\[lw-gc\] boxes swept=\d+/\d+')

def run(cmd,env,timeout):
    start=time.monotonic();p=subprocess.Popen(cmd,cwd=ROOT,env=env,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True,start_new_session=True);timed=False
    try:stdout,stderr=p.communicate(timeout=timeout)
    except subprocess.TimeoutExpired:
        timed=True;os.killpg(p.pid,signal.SIGKILL);stdout,stderr=p.communicate()
    return dict(command=cmd,exit=p.returncode,stdout=stdout,stderr=stderr,timeout=timed,seconds=time.monotonic()-start)

def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--lumen',type=Path,required=True);p.add_argument('--out',type=Path,required=True);p.add_argument('--modes',nargs='+',choices=['vm','jit','c','rust','llvm'],default=['vm','jit','c','rust','llvm']);p.add_argument('--sanitize',action='store_true');p.add_argument('--caso',action='append');a=p.parse_args();out=a.out.resolve();out.mkdir(parents=True,exist_ok=True);cli=str(a.lumen.resolve());results=[]
    if a.sanitize and a.modes!=['c']:p.error('--sanitize requiere --modes c')
    selected=[c for c in CASOS if not a.caso or c['name'] in a.caso]
    if a.caso and set(a.caso)-{c['name'] for c in CASOS}:p.error('Caso desconocido')
    for case in selected:
        source=out/(case['name']+'.nv');source.write_text(case['code']);
        for mode in a.modes:
            env=dict(os.environ,MALLOC_ARENA_MAX='2');build=None
            if a.sanitize:env.update(ASAN_OPTIONS='detect_leaks=0:halt_on_error=1:detect_stack_use_after_return=1',UBSAN_OPTIONS='halt_on_error=1:print_stacktrace=1')
            if case.get('gc') and mode not in ['vm','jit']:env.update(LUMEN_GC_THRESHOLD='65536',LUMEN_GC_LOG='1')
            if mode in ['vm','jit']:cmd=[cli,'run','--no-jit' if mode=='vm' else '--jit','-L',str(ROOT/'stdlib'),str(source)]
            else:
                exe=out/(case['name']+'_'+mode+'.bin');cmd=[cli,'build','--aot',mode,'-O','1','-L',str(ROOT/'stdlib'),str(source),'-o',str(exe)]
                if a.sanitize:cmd+=['--sanitize']
                build=run(cmd,env,180);cmd=[str(exe)]
            actual=run(cmd,env,90 if a.sanitize else 60) if build is None or build['exit']==0 and not build['timeout'] and exe.is_file() else None
            stderr_ok=actual is not None and not actual['stderr']
            if actual is not None and case.get('gc') and mode not in ['vm','jit']:
                logs=actual['stderr'].splitlines();stderr_ok=bool(logs) and all(GC.fullmatch(l) for l in logs)
            ok=actual is not None and actual['exit']==0 and not actual['timeout'] and actual['stdout']==case['expected'] and stderr_ok
            result=dict(case=case['name'],mode=mode,status='PASS' if ok else 'FAIL',expected=case['expected'],source_sha256=hashlib.sha256(source.read_bytes()).hexdigest(),build=build,actual=actual,environment={k:v for k,v in env.items() if k in ['ASAN_OPTIONS','UBSAN_OPTIONS','LUMEN_GC_THRESHOLD','LUMEN_GC_LOG','MALLOC_ARENA_MAX']});results.append(result);print(result['status'],case['name'],mode,flush=True)
            data=dict(cli_sha256=hashlib.sha256(a.lumen.read_bytes()).hexdigest(),modes=a.modes,sanitize=a.sanitize,results=results,counts=dict(Counter(r['status'] for r in results)),scope='0014 memoria Linux acotada; oráculos previos, no consenso VM/AOT; no ownership estático final ni leak detector.')
            (out/'resultado.json').write_text(json.dumps(data,ensure_ascii=False,indent=2)+'\n')
    print(data['counts'],flush=True);return int(data['counts'].get('FAIL',0)>0)

if __name__=='__main__':raise SystemExit(main())
