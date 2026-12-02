#!/usr/bin/env python3
"""0011: prototipos retirados rechazan fuente antes de efectos en cinco motores."""
import argparse
import hashlib
import json
from pathlib import Path
from verificar_tcp_opaco import ROOT, run

NAMES=['__tcp_connect','__tcp_conectar','__tcp_connect_async','__tcp_conectar_async','__tcp_listen','__tcp_escuchar','__tcp_accept','__tcp_aceptar','__http_server','__http_servidor']


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('--lumen',required=True,type=Path)
    p.add_argument('--out',required=True,type=Path)
    a=p.parse_args();a.out.mkdir(parents=True,exist_ok=True)
    cli=str(a.lumen.resolve());results=[]
    cases=[(name,'imprimir("NO_DEBE_EJECUTARSE");\n'+name+'("127.0.0.1:1");\n','E097') for name in NAMES]
    cases += [('alias_historico','sea alias=__tcp_connect;\n','E097'),
              ('declaracion_historica','funcion entero __tcp_connect() {retornar 1;}\n','E097')]
    cases += [(name,'importar red;\nimprimir("NO_DEBE_EJECUTARSE");\n'+name+'();\n',None) for name in ['red_tcp_conectar','red_tcp_escuchar','red_tcp_aceptar','red_http_servidor']]
    for name,code,diagnostic in cases:
        source=a.out/(name+'.nv');source.write_text(code)
        for mode in ['vm','jit','c','rust','llvm']:
            exe=a.out/(name+'-'+mode+'.bin')
            if exe.exists():exe.unlink()
            cmd=[cli,'run','--no-jit' if mode=='vm' else '--jit','-L',str(ROOT/'stdlib'),str(source.resolve())] if mode in ['vm','jit'] else [cli,'build','--aot',mode,'-L',str(ROOT/'stdlib'),str(source.resolve()),'-o',str(exe.resolve())]
            actual=run(cmd,30)
            passed=actual['exit'] not in [None,0] and not actual['stdout'] and not exe.exists() and (diagnostic is None or diagnostic in actual['stderr'])
            results.append(dict(case=name,mode=mode,status='PASS' if passed else 'FAIL',diagnostic=diagnostic,actual=actual))
            print(results[-1]['status'],mode,name,flush=True)
    counts={s:sum(r['status']==s for r in results) for s in ['PASS','FAIL']}
    (a.out/'resultado.json').write_text(json.dumps(dict(counts=counts,cli_sha256=hashlib.sha256(a.lumen.read_bytes()).hexdigest(),results=results),indent=2,ensure_ascii=False)+'\n')
    print(counts)
    return int(counts['FAIL']>0 or counts['PASS']!=80)


if __name__=='__main__':
    raise SystemExit(main())
