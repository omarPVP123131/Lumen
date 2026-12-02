#!/usr/bin/env python3
"""0011: 100 conexiones vivas, presión GC y eco binario; sin imports stdlib."""
import argparse
from collections import Counter
import hashlib
import json
import os
import re
from pathlib import Path
import socket
import threading
import time
from verificar_tcp_opaco import run, ROOT


class Echo:
    def __init__(self):
        self.listener = socket.socket()
        self.listener.bind(('127.0.0.1',0))
        self.listener.listen(128)
        self.listener.settimeout(.1)
        self.port = self.listener.getsockname()[1]
        self.stop = threading.Event()
        self.condition = threading.Condition()
        self.events = []
        self.workers = []
        self.thread = threading.Thread(target=self.accept,daemon=True)
        self.thread.start()

    def accept(self):
        while not self.stop.is_set():
            try:
                peer,_ = self.listener.accept()
            except socket.timeout:
                continue
            except OSError:
                break
            t = threading.Thread(target=self.handle,args=(peer,),daemon=True)
            self.workers.append(t)
            t.start()

    def handle(self,peer):
        received, sent = b'', b''
        error = None
        eof = False
        peer.settimeout(.1)
        try:
            while not self.stop.is_set():
                try:
                    data = peer.recv(4096)
                except socket.timeout:
                    continue
                if not data:
                    eof = True
                    break
                received += data
                peer.sendall(data)
                sent += data
        except OSError as e:
            error = type(e).__name__
        finally:
            peer.close()
            with self.condition:
                self.events.append(dict(received_hex=received.hex(),sent_hex=sent.hex(),eof=eof,error=error))
                self.condition.notify_all()

    def close(self):
        self.stop.set()
        self.thread.join(2)
        self.listener.close()
        for t in self.workers:
            t.join(2)


def source(port):
    return '''// Fuente sin imports: el core TCP es un recurso del runtime, no FFI pública.
estructura CajaTCP { conexion:cualquiera, indice:entero }
lista<CajaTCP> conexiones=[];
entero abiertas=0;
para i en 0..100 {
    si sea exito(c)=__tcp_open("127.0.0.1",PORT,1000) {
        conexiones.agregar(CajaTCP{conexion:c,indice:i}); abiertas=abiertas+1;
    }
}
imprimir(abiertas);
entero correctas=0;
si abiertas==100 {
    para i en 0..200 {
        // Alocaciones desechables; el array conserva los enlaces opacos vivos.
        sea basura=[];
        para j en 0..256 {basura.agregar("é-"+a_texto(i)+"-"+a_texto(j));}
        sea caja=conexiones[i%100];
        si sea exito(n)=__tcp_send_bytes(caja.conexion,[i],1000) {
            si sea exito(bytes)=__tcp_receive_bytes(caja.conexion,1,1000) {
                si n==1 && largo(bytes)==1 && bytes[0]==i {correctas=correctas+1;}
            }
        }
    }
}
imprimir(correctas);
entero cerradas=0;
para caja en conexiones {
    si sea exito(ok)=__tcp_close(caja.conexion) {si ok {cerradas=cerradas+1;}}
}
imprimir(cerradas);
si abiertas==100 {imprimir(__tcp_receive_bytes(conexiones[99].conexion,1,100));}
'''.replace('PORT',str(port))


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--lumen',required=True,type=Path)
    p.add_argument('--out',required=True,type=Path)
    p.add_argument('--modes',nargs='+',default=['vm','jit','c','rust','llvm'])
    p.add_argument('--sanitize',action='store_true')
    a = p.parse_args()
    a.out.mkdir(parents=True,exist_ok=True)
    echo = Echo()
    path = a.out/'presion_tcp.nv'
    path.write_text(source(echo.port))
    results = []
    cli = str(a.lumen.resolve())
    expected = '100\n200\n100\nerror(TCP_CERRADA)\n'
    try:
        for mode in a.modes:
            with echo.condition:
                before = len(echo.events)
            build = None
            if mode in ['vm','jit']:
                command=[cli,'run','--no-jit' if mode=='vm' else '--jit',str(path.resolve())]
            else:
                exe=a.out/(mode+'.bin')
                cmd=[cli,'build','--aot',mode,str(path.resolve()),'-o',str(exe.resolve())]
                if a.sanitize:
                    cmd += ['--sanitize','-O','1']
                build=run(cmd,300)
                command=[str(exe.resolve())]
            env=dict(os.environ,MALLOC_ARENA_MAX='2',LUMEN_GC_THRESHOLD='65536',LUMEN_GC_LOG='1')
            if a.sanitize:
                env.update(ASAN_OPTIONS='detect_leaks=0:halt_on_error=1:detect_stack_use_after_return=1',UBSAN_OPTIONS='halt_on_error=1:print_stacktrace=1')
            actual=run(command,30,env) if build is None or build['exit']==0 else None
            with echo.condition:
                echo.condition.wait_for(lambda:len(echo.events)>=before+100,timeout=2)
                events=echo.events[before:]
            gc_lines=[] if actual is None else actual['stderr'].splitlines()
            rt_lines=[line for line in gc_lines if line.startswith('[rt-gc] #')]
            stderr_ok=(bool(rt_lines) and all(re.fullmatch(r'\[rt-gc\] #\d+ swept=\d+ objs \(\d+ B\) live=\d+ B next_thr=\d+ B|\[lw-gc\] boxes swept=\d+/\d+',line) for line in gc_lines)
                       if mode not in ['vm','jit'] else actual is not None and not actual['stderr'])
            transcript_ok=(len(events)==100 and all(e['eof'] and e['error'] is None and e['received_hex']==e['sent_hex'] for e in events)
                           and Counter(e['received_hex'] for e in events)==Counter(bytes([i,i+100]).hex() for i in range(100)))
            passed=actual is not None and actual['exit']==0 and actual['stdout']==expected and stderr_ok and transcript_ok
            results.append(dict(mode=mode,status='PASS' if passed else 'FAIL',expected=expected,build=build,actual=actual,fixture=events,
                                gc_collections=len(rt_lines) if mode not in ['vm','jit'] else None,box_collections=len(gc_lines)-len(rt_lines) if mode not in ['vm','jit'] else None,environment={k:v for k,v in env.items() if k.startswith(('LUMEN_GC_','ASAN_','UBSAN_','MALLOC_'))}))
            print(results[-1]['status'],mode,'100 conexiones / GC / 200 ecos / cierres',flush=True)
    finally:
        echo.close()
    counts={s:sum(r['status']==s for r in results) for s in ['PASS','FAIL']}
    data=dict(counts=counts,cli_sha256=hashlib.sha256(a.lumen.read_bytes()).hexdigest(),source_sha256=hashlib.sha256(path.read_bytes()).hexdigest(),
              scope='100 conexiones loopback simultáneas, 200 ecos, 51200 textos temporales, GC nativo 64 KiB; sin imports, sin benchmark, sin garantía universal de leaks.',results=results)
    (a.out/'resultado.json').write_text(json.dumps(data,indent=2,ensure_ascii=False)+'\n')
    print(counts,flush=True)
    return int(counts['FAIL']>0 or counts['PASS']!=len(a.modes))


if __name__=='__main__':
    raise SystemExit(main())
