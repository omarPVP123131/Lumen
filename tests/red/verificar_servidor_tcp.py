#!/usr/bin/env python3
"""0012: LÚMEN escucha; clientes Python independientes verifican el protocolo binario."""
import argparse
from collections import Counter
import errno
import hashlib
import json
import os
from pathlib import Path
import pty
import re
import select
import signal
import socket
import subprocess
import tempfile
import termios
import threading
import time
from verificar_tcp_opaco import run, ROOT


def basic(ip):
    lines=['importar tcp;', 'importar hilos;', 'funcion cualquiera listener_worker(cualquiera l) {retornar l;}', 'funcion cualquiera listener_create_worker() {si sea exito(l)=tcp_listen("127.0.0.1",0) {retornar l;} retornar 0;}']
    expected=[]
    def emit(name, expr, answer):
        lines.append('imprimir('+expr+');')
        expected.append((name, answer))
    invalid=[
        ('aridad_open','__tcp_listener_open()', 'TCP_ARGUMENTOS'),
        ('direccion_tipo','__tcp_crear_escucha(123,0,16)','TCP_ARGUMENTOS'),
        ('dns','__tcp_listener_open("localhost",0,16)','TCP_DIRECCION'),
        ('direccion','__tcp_listener_open("999.1.1.1",0,16)','TCP_DIRECCION'),
        ('espacios','__tcp_listener_open(" 127.0.0.1",0,16)','TCP_DIRECCION'),
        ('corchetes','__tcp_listener_open("[::1]",0,16)','TCP_DIRECCION'),
        ('puerto_negativo','__tcp_listener_open("127.0.0.1",-1,16)','TCP_ARGUMENTOS'),
        ('puerto_grande','__tcp_listener_open("127.0.0.1",65536,16)','TCP_ARGUMENTOS'),
        ('puerto_decimal','__tcp_listener_open("127.0.0.1",1.0,16)','TCP_ARGUMENTOS'),
        ('puerto_bool','__tcp_listener_open("127.0.0.1",true,16)','TCP_ARGUMENTOS'),
        ('backlog_cero','__tcp_listener_open("127.0.0.1",0,0)','TCP_ARGUMENTOS'),
        ('backlog_exceso','__tcp_listener_open("127.0.0.1",0,129)','TCP_ARGUMENTOS'),
        ('backlog_decimal','__tcp_listener_open("127.0.0.1",0,16.0)','TCP_ARGUMENTOS'),
        ('backlog_texto','__tcp_listener_open("127.0.0.1",0,"16")','TCP_ARGUMENTOS'),
        ('puerto_falso','__tcp_listener_port(0)','TCP_ARGUMENTOS'),
        ('puerto_aridad','__tcp_puerto_local()','TCP_ARGUMENTOS'),
        ('aceptar_falso','__tcp_listener_accept("<EscuchaTCP>",10)','TCP_ARGUMENTOS'),
        ('aceptar_aridad','__tcp_aceptar_conexion()','TCP_ARGUMENTOS'),
        ('cerrar_falso','__tcp_listener_close(0)','TCP_ARGUMENTOS'),
        ('cerrar_aridad','__tcp_cerrar_escucha()','TCP_ARGUMENTOS'),
    ]
    for name,expr,error in invalid:emit(name,expr,'error('+error+')')
    lines += [f'sea l1=(intentar tcp_escuchar("{ip}",0));',f'sea l2=(intentar tcp_listen("{ip}",0,128));','sea alias=l1; sea cajas=[alias,l2];']
    lines += ['sea worker=hilos_thread_spawn1("listener_worker",l1); sea transferida=hilos_thread_join(worker);', 'sea canal=__canal_nuevo(); __canal_enviar(canal,l2); sea por_canal=__canal_recibir(canal);', 'sea creador=__hilo_lanzar("listener_create_worker"); sea creada=__hilo_esperar(creador);']
    emit('worker_identidad','transferida==l1','true')
    emit('canal_identidad','por_canal==l2','true')
    emit('worker_creacion','__tipo_de(creada)','escucha_tcp')
    emit('worker_cierre','tcp_close_listener(creada)','exito(true)')
    emit('tipo','__tipo_de(l1)','escucha_tcp')
    emit('opaco','l1','<EscuchaTCP>')
    emit('alias','l1==cajas[0]','true')
    emit('distintas','l1==l2','false')
    emit('no_conexion','tcp_close(l1)','error(TCP_ARGUMENTOS)')
    emit('no_send','tcp_enviar(l1,[0])','error(TCP_ARGUMENTOS)')
    emit('no_receive','tcp_receive(l1)','error(TCP_ARGUMENTOS)')
    emit('plazo_cero','tcp_accept(l1,0)','error(TCP_ARGUMENTOS)')
    emit('plazo_grande','tcp_aceptar(l1,300001)','error(TCP_ARGUMENTOS)')
    emit('plazo_decimal','__tcp_listener_accept(l1,1.0)','error(TCP_ARGUMENTOS)')
    emit('sin_cliente','tcp_aceptar(l1,20)','error(TCP_PLAZO)')
    emit('ocupado',f'tcp_escuchar("{ip}",(intentar tcp_puerto_local(l1)))','error(TCP_ESCUCHA)')
    emit('puerto1','"PORT1:"+a_texto((intentar tcp_puerto_local(l1)))',None)
    emit('puerto2','"PORT2:"+a_texto((intentar tcp_local_port(l2)))',None)
    for index in [1,2]:
        listen='l'+str(index)
        lines += [f'sea c{index}=(intentar tcp_aceptar({listen},3000));']
        emit(f'conexion{index}',f'__tipo_de(c{index})','conexion_tcp')
        emit(f'listener_no_conexion{index}',f'{listen}==c{index}','false')
        emit(f'conexion_no_listener{index}',f'tcp_puerto_local(c{index})','error(TCP_ARGUMENTOS)')
        emit(f'cerrar_escucha{index}',f'tcp_close_listener({listen})','exito(true)')
        emit(f'cerrar_idempotente{index}',f'tcp_cerrar_escucha({listen})','exito(true)')
        emit(f'puerto_cerrado{index}',f'tcp_puerto_local({listen})','error(TCP_CERRADA)')
        emit(f'accept_cerrado{index}',f'tcp_accept({listen},10)','error(TCP_CERRADA)')
        lines += [f'lista<entero> datos{index}=[];',f'para j en 0..7 {{ sea b=(intentar tcp_receive(c{index},1,1000)); datos{index}.agregar(b[0]); }}']
        emit(f'binario{index}',f'datos{index}', '[0, 128, 255, 65, 195, 169, '+str(index)+']')
        emit(f'eof{index}',f'tcp_recibir(c{index},1,1000)','exito([])')
        lines += [f'entero enviados{index}=0;',f'para b en datos{index} {{ enviados{index}=enviados{index}+(intentar tcp_enviar(c{index},[b],1000)); }}']
        emit(f'eco{index}',f'enviados{index}','7')
        emit(f'cerrar_conexion{index}',f'tcp_close(c{index})','exito(true)')
    emit('alias_cerrado','tcp_puerto_local(alias)','error(TCP_CERRADA)')
    return '\n'.join(lines)+'\n',expected


def pressure():
    return '''// Sin imports, 100 conexiones aceptadas vivas bajo GC, más 32 escuchas.
estructura Caja { valor:cualquiera }
sea l=(intentar __tcp_listener_open("127.0.0.1",0,128));
lista<Caja> escuchas=[];
para i en 0..32 {escuchas.agregar(Caja{valor:(intentar __tcp_crear_escucha("127.0.0.1",0,1))});}
imprimir("PORT1:"+a_texto((intentar __tcp_listener_port(l))));
lista<Caja> conexiones=[];
para i en 0..100 {conexiones.agregar(Caja{valor:(intentar __tcp_listener_accept(l,3000))});}
imprimir(largo(conexiones));
imprimir(__tcp_listener_close(l));
para i en 0..200 {
    sea basura=[];
    para j en 0..256 {basura.agregar("temporal-é-"+a_texto(i)+"-"+a_texto(j));}
}
entero enviados=0;
para caja en conexiones {
    para j en 0..4 {
        sea b=(intentar __tcp_receive_bytes(caja.valor,1,1000));
        enviados=enviados+(intentar __tcp_send_bytes(caja.valor,b,1000));
    }
}
imprimir(enviados);
entero puertos=0;
para caja en escuchas { si (intentar __tcp_puerto_local(caja.valor))>0 {puertos=puertos+1;} }
imprimir(puertos);
entero cerradas=0;
para caja en conexiones {si (intentar __tcp_close(caja.valor)) {cerradas=cerradas+1;}}
para caja en escuchas {si (intentar __tcp_cerrar_escucha(caja.valor)) {cerradas=cerradas+1;}}
imprimir(cerradas);
imprimir(__tcp_listener_accept(l,10));
''', [('puerto1',None),('conexiones','100'),('cierre_listener','exito(true)'),('bytes_eco','400'),('escuchas_vivas','32'),('cierres','132'),('cerrada','error(TCP_CERRADA)')]


def execute(command,env,kind,ip):
    """PTY sólo hace line-buffering del proceso: no altera sockets ni plazos TCP."""
    master,slave=pty.openpty()
    attrs=termios.tcgetattr(slave);attrs[1] &= ~termios.OPOST;termios.tcsetattr(slave,termios.TCSANOW,attrs)
    transcript=[];workers=[];seen={};data=bytearray();errors=[];started=time.monotonic()
    def peer(port,index):
        payload=bytes([index,0,128,255]) if kind=='presion' else bytes([0,128,255,65,195,169,index])
        event=dict(index=index,port=port,sent_hex=payload.hex(),received_hex='',eof=False)
        try:
            with socket.create_connection((ip,port),timeout=8) as client:
                client.settimeout(8);client.sendall(payload);client.shutdown(socket.SHUT_WR)
                response=bytearray()
                while True:
                    b=client.recv(4096)
                    if not b:event['eof']=True;break
                    response.extend(b)
                event['received_hex']=response.hex()
                event['ok']=bytes(response)==payload and event['eof']
        except Exception as e:event.update(ok=False,error=repr(e))
        transcript.append(event)
    with tempfile.TemporaryFile() as err:
        process=subprocess.Popen(command,stdin=subprocess.DEVNULL,stdout=slave,stderr=err,env=env,start_new_session=True)
        os.close(slave);pending=b'';deadline=started+30
        try:
            while time.monotonic()<deadline:
                ready,_,_=select.select([master],[],[],.1)
                if ready:
                    try:b=os.read(master,65536)
                    except OSError as e:
                        if e.errno==errno.EIO:break
                        raise
                    if not b:break
                    data.extend(b);pending+=b
                    while b'\n' in pending:
                        line,pending=pending.split(b'\n',1)
                        m=re.fullmatch(rb'PORT([12]):([0-9]+)',line)
                        if m:
                            slot,port=int(m[1]),int(m[2]);seen[slot]=port
                            indices=range(100) if kind=='presion' else [slot]
                            for i in indices:
                                t=threading.Thread(target=peer,args=(port,i),daemon=True);workers.append(t);t.start()
            if process.poll() is None:
                try:process.wait(timeout=max(.01,deadline-time.monotonic()))
                except subprocess.TimeoutExpired:
                    errors.append('TIMEOUT');os.killpg(process.pid,signal.SIGKILL);process.wait()
            for t in workers:t.join(timeout=max(.01,deadline-time.monotonic()))
            if any(t.is_alive() for t in workers):errors.append('PEER_TIMEOUT')
            err.seek(0);stderr=err.read().decode(errors='replace')
        finally:
            if process.poll() is None:os.killpg(process.pid,signal.SIGKILL);process.wait()
            os.close(master)
    return dict(exit=process.returncode,stdout=data.decode(errors='replace'),stderr=stderr,seconds=time.monotonic()-started,ports=seen,fixture=sorted(transcript,key=lambda e:e['index']),errors=errors)


def main():
    ap=argparse.ArgumentParser(description=__doc__)
    ap.add_argument('--lumen',type=Path,required=True);ap.add_argument('--out',type=Path,required=True)
    ap.add_argument('--modes',nargs='+',default=['vm','jit','c','rust','llvm']);ap.add_argument('--sanitize',action='store_true')
    args=ap.parse_args();args.out.mkdir(parents=True,exist_ok=True);cli=str(args.lumen.resolve())
    results=[];builds=[];runs=[];programs=[('basico-v4',*basic('127.0.0.1'),'127.0.0.1'),('presion',*pressure(),'127.0.0.1')]
    try:
        with socket.socket(socket.AF_INET6) as s:s.bind(('::1',0))
        programs.append(('basico-v6',*basic('::1'),'::1'))
    except OSError:
        results.append(dict(case='ipv6',mode='all',status='NO EJECUTADO',reason='Loopback IPv6 no disponible'))
    for kind,source,expected,ip in programs:
        path=(args.out/(kind+'.nv')).resolve();path.write_text(source)
        for mode in args.modes:
            build=None
            if mode in ['vm','jit']:command=[cli,'run','--no-jit' if mode=='vm' else '--jit','-L',str(ROOT/'stdlib'),str(path)]
            else:
                exe=(args.out/(kind+'-'+mode+'.bin')).resolve()
                cmd=[cli,'build','--aot',mode,'-L',str(ROOT/'stdlib'),str(path),'-o',str(exe)]
                if args.sanitize:cmd+=['--sanitize','-O','1']
                build=run(cmd,300);builds.append(dict(program=kind,mode=mode,**build))
                if build['exit']!=0:
                    results.append(dict(program=kind,mode=mode,case='compilacion',status='FAIL',build=build));print('FAIL',kind,mode,build,flush=True);continue
                command=[str(exe)]
            env=dict(os.environ,MALLOC_ARENA_MAX='2')
            if kind=='presion':env.update(LUMEN_GC_THRESHOLD='65536',LUMEN_GC_LOG='1')
            if args.sanitize:env.update(ASAN_OPTIONS='detect_leaks=0:halt_on_error=1',UBSAN_OPTIONS='halt_on_error=1')
            actual=execute(command,env,kind,ip);actual.update(program=kind,mode=mode);runs.append(actual)
            (args.out/(kind+'-'+mode+'.stdout')).write_text(actual['stdout']);(args.out/(kind+'-'+mode+'.stderr')).write_text(actual['stderr'])
            stderr_lines=actual['stderr'].splitlines()
            gc_pattern=r'(?:\[rt-gc\] #\d+ swept=\d+ objs \(\d+ B\) live=\d+ B next_thr=\d+ B|\[lw-gc\] boxes swept=\d+/\d+)'
            stderr_ok=not stderr_lines or kind=='presion' and all(re.fullmatch(gc_pattern,l) for l in stderr_lines)
            lines=actual['stdout'].splitlines();process_ok=actual['exit']==0 and not actual['errors'] and stderr_ok and len(lines)==len(expected)
            for i,(name,want) in enumerate(expected):
                got=lines[i] if i<len(lines) else None
                ok=got==want if want is not None else bool(got and re.fullmatch(r'PORT[12]:[1-9][0-9]{0,4}',got) and 1<=int(got.split(':')[1])<=65535)
                results.append(dict(program=kind,mode=mode,case=name,status='PASS' if ok and process_ok else 'FAIL',expected=want,actual=got))
            peers=actual['fixture'];n=100 if kind=='presion' else 2
            fixture_ok=len(peers)==n and all(e['ok'] for e in peers) and len({e['index'] for e in peers})==n
            ports=actual['ports'];port_ok=len(ports)==(1 if kind=='presion' else 2) and len(set(ports.values()))==len(ports)
            results.append(dict(program=kind,mode=mode,case='fixture_independiente',status='PASS' if fixture_ok and port_ok and process_ok else 'FAIL'))
            if kind=='presion' and mode not in ['vm','jit']:
                results.append(dict(program=kind,mode=mode,case='gc_observado',status='PASS' if stderr_ok and len(stderr_lines)>0 and process_ok else 'FAIL',collections=len(stderr_lines)))
            print(kind,mode,Counter(r['status'] for r in results if r.get('program')==kind and r['mode']==mode),flush=True)
    counts=dict(Counter(r['status'] for r in results));report=dict(counts=counts,cli_sha256=hashlib.sha256(args.lumen.read_bytes()).hexdigest(),modes=args.modes,sanitize=args.sanitize,sources={str(p.name):hashlib.sha256(p.read_bytes()).hexdigest() for p in args.out.glob('*.nv')},builds=builds,runs=runs,results=results,scope='Servidor TCP opaco Linux loopback, Python cliente independiente; IPv4/IPv6, 100 conexiones aceptadas y 32 escuchas vivas bajo GC. Sin HTTP/TLS/DNS, benchmark, garantía de memoria global ni leak detector.')
    (args.out/'resultado.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n');print(counts,flush=True)
    return int(counts.get('FAIL',0)>0)


if __name__=='__main__':raise SystemExit(main())
