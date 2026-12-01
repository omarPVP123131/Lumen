#!/usr/bin/env python3
"""0013: HTTP servidor LÚMEN contra clientes/oráculos Python independientes."""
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


def corpus():
    cases=[]
    def good(name,method='GET',target='/',headers=None,body=b'',**options):
        headers=[('Host','localhost')]+(headers or [])
        if body:headers.append(('Content-Length',str(len(body))))
        raw=(method+' '+target+' HTTP/1.1\r\n'+''.join(k+': '+v+'\r\n' for k,v in headers)+'\r\n').encode()+body
        cases.append(dict(name=name,raw=raw,method=method,target=target,headers=[(k.lower(),v.strip(' \t')) for k,v in headers],body=body,**options))
    def bad(name,raw,error,**options):cases.append(dict(name=name,raw=raw,error=error,body=b'',**options))
    good('get_vacio');good('post_vacio','POST');good('post_binario','POST','/eco?q=%20',body=bytes([0,128,255,65,195,169]))
    good('fragmentos','POST','/fragmentado',headers=[('X-Uno','valor')],body=bytes([0,255,128]),fragment=1,delay=.001)
    good('cuerpo_limite','POST',body=bytes(range(256))*256)
    good('linea_limite',target='/'+'x'*4082)
    good('64_campos',headers=[('X-'+str(i),'v') for i in range(63)])
    base=b'GET / HTTP/1.1\r\nHost: a\r\nX: \r\n\r\n';fill='v'*(16384-len(base))
    cases.append(dict(name='cabeceras_limite',raw=base.replace(b'X: ',b'X: '+fill.encode()),method='GET',target='/',headers=[('host','a'),('x',fill)],body=b''))
    good('duplicados_genericos',headers=[('X-A','uno'),('x-a','dos')])
    good('host_ipv6',headers=[('X-P','v')]);cases[-1]['raw']=cases[-1]['raw'].replace(b'localhost',b'[::1]:8080');cases[-1]['headers'][0]=('host','[::1]:8080')
    good('ows',headers=[('X-O','\t a b \t')]);good('connection_close',headers=[('Connection','cLoSe')])
    good('ceros_content_length',headers=[('Content-Length','0000')]);good('get_con_cuerpo',body=b'abc')
    for code in [201,204,205,304,599]:good('estado_'+str(code),response_status=code)
    for name,expr in [('estado_bajo','199'),('estado_alto','600'),('tipo_estado','200.0')]:good(name,reject_code=expr)
    for name,ctype in [('content_type_vacio','""'),('content_type_largo','"'+'a'*257+'"'),('inyeccion','"x\\r\\nInjected: yes"')]:good(name,reject_type=ctype)
    for name,body in [('byte_negativo','[-1]'),('byte_grande','[256]'),('byte_bool','[true]'),('byte_decimal','[1.0]'),('respuesta_exceso','0..=65536')]:good(name,reject_body=body)
    good('204_con_cuerpo',reject_code='204',reject_body='[1]');good('plazo_respuesta_cero',reject_timeout='0')
    good('relectura',action='reread');good('respond_sin_leer',action='without_read',wire=b'')
    def req(extra=b'',line=b'GET / HTTP/1.1',host=b'Host: a\r\n'):return line+b'\r\n'+host+extra+b'\r\n'
    bad('metodo',req(line=b'PUT / HTTP/1.1'),'HTTP_SERV_METODO')
    bad('version',req(line=b'GET / HTTP/1.0'),'HTTP_SERV_VERSION')
    bad('doble_espacio',req(line=b'GET  / HTTP/1.1'),'HTTP_SERV_FORMATO')
    bad('target_absoluto',req(line=b'GET http://a/ HTTP/1.1'),'HTTP_SERV_FORMATO')
    bad('fragmento',req(line=b'GET /#x HTTP/1.1'),'HTTP_SERV_FORMATO')
    bad('escape_mal',req(line=b'GET /%xz HTTP/1.1'),'HTTP_SERV_FORMATO')
    bad('target_no_ascii',req(line=b'GET /\xff HTTP/1.1'),'HTTP_SERV_FORMATO')
    bad('lf_suelto',b'GET / HTTP/1.1\nHost: a\n\n','HTTP_SERV_FORMATO')
    bad('cr_suelto',b'GET / HTTP/1.1\rX','HTTP_SERV_FORMATO')
    bad('nul',req(b'X: a\x00b\r\n'),'HTTP_SERV_FORMATO')
    bad('obs_fold',req(b' X: v\r\n'),'HTTP_SERV_FORMATO')
    bad('espacio_nombre',req(b'X : v\r\n'),'HTTP_SERV_FORMATO')
    bad('tab_interior',req(b'X: a\tb\r\n'),'HTTP_SERV_FORMATO')
    bad('control',req(b'X: a\x7fb\r\n'),'HTTP_SERV_FORMATO')
    bad('sin_host',req(host=b''),'HTTP_SERV_HOST')
    bad('host_duplicado',req(b'Host: a\r\n'),'HTTP_SERV_HOST')
    for i,host in enumerate([b'',b'a,b',b'user@host',b'::1',b'[invalid]',b'[::1%lo]',b'a:0',b'a:65536',b'a:80:90',b'-a',b'a-',b'a..b',b'a.',b'a b',b'a'*64]):bad('host_invalido_'+str(i),req(host=b'Host: '+host+b'\r\n'),'HTTP_SERV_HOST')
    for i,value in enumerate([b'',b'-1',b'+1',b'1,1',b'1x',b'18446744073709551616',b'0'*21]):bad('longitud_invalida_'+str(i),req(b'Content-Length: '+value+b'\r\n'),'HTTP_SERV_LONGITUD')
    bad('longitud_duplicada',req(b'Content-Length: 0\r\ncontent-length: 0\r\n'),'HTTP_SERV_LONGITUD')
    bad('cuerpo_exceso',req(b'Content-Length: 65537\r\n'),'HTTP_SERV_LIMITE')
    bad('65_campos',req(b''.join(b'X: v\r\n' for _ in range(64))),'HTTP_SERV_LIMITE')
    bad('linea_exceso',req(line=b'GET /'+b'x'*4083+b' HTTP/1.1'),'HTTP_SERV_LIMITE')
    bad('cabeceras_exceso',base.replace(b'X: ',b'X: '+fill.encode()+b'v'),'HTTP_SERV_LIMITE')
    for i,header in enumerate([b'Transfer-Encoding: chunked\r\n',b'Transfer-Encoding: identity\r\nContent-Length: 0\r\n',b'Expect: 100-continue\r\n',b'Upgrade: websocket\r\n',b'Connection: keep-alive\r\n',b'Connection: close\r\nConnection: close\r\n']):bad('no_soportado_'+str(i),req(header),'HTTP_SERV_NO_SOPORTADO')
    bad('eof_cabecera',b'GET / HTTP/1.1\r\nHost: a','HTTP_SERV_EOF')
    bad('eof_cuerpo',req(b'Content-Length: 4\r\n')+b'abc','HTTP_SERV_EOF')
    bad('slow_cabecera',req(),'HTTP_SERV_PLAZO',fragment=1,delay=.025,timeout=70)
    bad('slow_cuerpo',req(b'Content-Length: 4\r\n')+b'abcd','HTTP_SERV_PLAZO',body_delay=True,timeout=70)
    return cases


def expanded_source_for(cases):
    lines=['importar tcp;','importar http_minimo;','sea l=(intentar tcp_listen("127.0.0.1",0,16));','imprimir("PORT:"+a_texto((intentar tcp_local_port(l))));']
    expected=[]
    for i,c in enumerate(cases):
        lines+=['{','imprimir("READY:'+str(i)+'");','sea c=(intentar tcp_accept(l,3000));','sea alias=c;', 'imprimir(__http_server_read_request(c,0));', 'imprimir(__http_servidor_leer(c,300001));']
        expected.extend(['READY:'+str(i),'error(HTTP_SERV_ARGUMENTOS)','error(HTTP_SERV_ARGUMENTOS)'])
        if c.get('action')=='without_read':
            lines+=['imprimir(http_minimo_respond(c,http_minimo_response(200,[])));'];expected+=['error(HTTP_SERV_ESTADO)']
        else:
            lines+=['si sea exito(p)=http_minimo_leer_peticion(c,'+str(c.get('timeout',1000))+') {']
            lines+=['imprimir(p.metodo);','imprimir(p.ruta);','imprimir(p.cabeceras);','imprimir(largo(p.cuerpo));']
            if not c.get('error'):
                expected += [c['method'],c['target'],'['+', '.join('('+k+', '+v+')' for k,v in c['headers'])+']',str(len(c['body']))]
            if c.get('action')=='reread':
                lines+=['imprimir(http_minimo_read_request(c,10));'];expected+=['error(HTTP_SERV_ESTADO)']
            else:
                if any(k.startswith('reject_') for k in c):
                    expr='__http_server_respond(c,'+c.get('reject_code','200')+','+c.get('reject_type','"application/octet-stream"')+','+c.get('reject_body','[]')+','+c.get('reject_timeout','1000')+')'
                    lines+=['imprimir('+expr+');'];expected+=['error(HTTP_SERV_ARGUMENTOS)']
                lines+=['imprimir(http_minimo_responder(c,http_minimo_respuesta('+str(c.get('response_status',200))+',p.cuerpo),1000));']
                if not c.get('error'):expected+=['exito(true)']
            lines+=['} sino { imprimir("FALLO_INESPERADO"); }']
            # Capture the first read result once: verify the actual error, not a constant.
            if c.get('error'):
                at=next(j for j in range(len(lines)-1,-1,-1) if lines[j].startswith('si sea exito(p)='))
                lines[at]='sea lectura=http_minimo_leer_peticion(c,'+str(c.get('timeout',1000))+'); si sea exito(p)=lectura {'
                lines[-1]='} sino { imprimir(lectura); }'
                expected+=['error('+c['error']+')']
        lines+=['imprimir(tcp_receive(alias,1,10));','}'];expected+=['error(TCP_CERRADA)']
    lines+=['imprimir(tcp_close_listener(l));'];expected+=['exito(true)']
    return '\n'.join(lines)+'\n',expected


def source_for(cases):
    # Same full oracle, one shared routine: avoid quadratic sanitizer compiler work.
    _,expected=expanded_source_for(cases)
    lines=['importar tcp;','importar http_minimo;',
      'funcion vacio atender(cualquiera l, entero i, entero plazo, entero estado, entero accion) {',
      'imprimir("READY:"+a_texto(i));','sea c=(intentar tcp_accept(l,3000));','sea alias=c;',
      'imprimir(__http_server_read_request(c,0));','imprimir(__http_servidor_leer(c,300001));',
      'si accion==2 { imprimir(http_minimo_respond(c,http_minimo_response(200,[]))); } sino {',
      'sea lectura=http_minimo_leer_peticion(c,plazo); si sea exito(p)=lectura {',
      'imprimir(p.metodo); imprimir(p.ruta); imprimir(p.cabeceras); imprimir(largo(p.cuerpo));',
      'si accion==1 { imprimir(http_minimo_read_request(c,10)); } sino {']
    for i,c in enumerate(cases):
        if any(k.startswith('reject_') for k in c):
            expr='__http_server_respond(c,'+c.get('reject_code','200')+','+c.get('reject_type','"application/octet-stream"')+','+c.get('reject_body','[]')+','+c.get('reject_timeout','1000')+')'
            lines+=['si i=='+str(i)+' { imprimir('+expr+'); }']
    lines+=['imprimir(http_minimo_responder(c,http_minimo_respuesta(estado,p.cuerpo),1000));',
      '} } sino { imprimir(lectura); } }', 'imprimir(tcp_receive(alias,1,10));','}',
      'sea l=(intentar tcp_listen("127.0.0.1",0,16));',
      'imprimir("PORT:"+a_texto((intentar tcp_local_port(l))));']
    for i,c in enumerate(cases):
        action={'reread':1,'without_read':2}.get(c.get('action'),0)
        lines+=['atender(l,'+','.join(map(str,[i,c.get('timeout',1000),c.get('response_status',200),action]))+');']
    lines+=['imprimir(tcp_close_listener(l));']
    return '\n'.join(lines)+'\n',expected


def response_bytes(case):
    if case.get('error') or case.get('action') in ['reread','without_read']:return b''
    code=case.get('response_status',200);body=case['body'];reasons={200:'OK',201:'Created',204:'No Content',205:'Reset Content',304:'Not Modified'}
    head=f'HTTP/1.1 {code} {reasons.get(code,"Response")}\r\nContent-Type: application/octet-stream\r\n'
    if code not in [204,304]:head+=f'Content-Length: {len(body)}\r\n'
    return head.encode()+b'Connection: close\r\n\r\n'+body


def execute(command,env,cases):
    master,slave=pty.openpty();attrs=termios.tcgetattr(slave);attrs[1]&=~termios.OPOST;termios.tcsetattr(slave,termios.TCSANOW,attrs)
    data=bytearray();pending=b'';events=[];workers=[];errors=[];port=None;start=time.monotonic();deadline=start+90
    def peer(case,index,port):
        sent=bytearray();response=bytearray();event=dict(case=case['name'],index=index,eof=False,reset=False);began=time.monotonic()
        try:
            with socket.create_connection(('127.0.0.1',port),timeout=3) as sock:
                sock.settimeout(3);raw=case.get('wire',case['raw'])
                chunks=[raw[i:i+case.get('fragment',4096)] for i in range(0,len(raw),case.get('fragment',4096))]
                if case.get('body_delay'):
                    p=raw.index(b'\r\n\r\n')+4;chunks=[raw[:p]]+[bytes([b]) for b in raw[p:]]
                for chunk in chunks:
                    try:sock.sendall(chunk);sent.extend(chunk)
                    except (BrokenPipeError,ConnectionResetError):event['reset']=True;break
                    if case.get('delay'):time.sleep(case['delay'])
                    if case.get('body_delay'):time.sleep(.03)
                try:sock.shutdown(socket.SHUT_WR)
                except OSError:pass
                while True:
                    try:b=sock.recv(65536)
                    except ConnectionResetError:event['reset']=True;break
                    if not b:event['eof']=True;break
                    response.extend(b)
            event['ok']=bytes(response)==response_bytes(case) and (event['eof'] or event['reset'])
            if case.get('timeout'):event['ok']=event['ok'] and .04<=time.monotonic()-began<1.5
        except Exception as e:event.update(ok=False,error=repr(e))
        event.update(sent_hex=sent.hex(),received_hex=response.hex(),seconds=time.monotonic()-began);events.append(event)
    with tempfile.TemporaryFile() as err:
        process=subprocess.Popen(command,stdin=subprocess.DEVNULL,stdout=slave,stderr=err,env=env,start_new_session=True);os.close(slave)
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
                        if line.startswith(b'PORT:'):port=int(line[5:])
                        if line.startswith(b'READY:'):
                            index=int(line[6:]);t=threading.Thread(target=peer,args=(cases[index],index,port),daemon=True);workers.append(t);t.start()
            if process.poll() is None:
                try:process.wait(timeout=max(.01,deadline-time.monotonic()))
                except subprocess.TimeoutExpired:errors.append('TIMEOUT');os.killpg(process.pid,signal.SIGKILL);process.wait()
            for t in workers:t.join(4)
            if any(t.is_alive() for t in workers):errors.append('PEER_TIMEOUT')
            err.seek(0);stderr=err.read().decode(errors='replace')
        finally:
            if process.poll() is None:os.killpg(process.pid,signal.SIGKILL);process.wait()
            os.close(master)
    return dict(exit=process.returncode,stdout=data.decode(errors='replace'),stderr=stderr,seconds=time.monotonic()-start,fixture=sorted(events,key=lambda e:e['index']),errors=errors)


def main():
    ap=argparse.ArgumentParser(description=__doc__);ap.add_argument('--lumen',type=Path,required=True);ap.add_argument('--out',type=Path,required=True);ap.add_argument('--modes',nargs='+',default=['vm','jit','c','rust','llvm']);ap.add_argument('--sanitize',action='store_true');args=ap.parse_args();args.out.mkdir(parents=True,exist_ok=True)
    cases=corpus();source,expected=source_for(cases);path=(args.out/'http-servidor.nv').resolve();path.write_text(source)
    (args.out/'corpus.json').write_text(json.dumps([{k:(v.hex() if isinstance(v,bytes) else v) for k,v in c.items()} for c in cases],ensure_ascii=False,indent=2)+'\n')
    results=[];runs=[];builds=[];cli=str(args.lumen.resolve())
    for mode in args.modes:
        if mode in ['vm','jit']:command=[cli,'run','--no-jit' if mode=='vm' else '--jit','-L',str(ROOT/'stdlib'),str(path)]
        else:
            exe=(args.out/(mode+'.bin')).resolve();cmd=[cli,'build','--aot',mode,'-L',str(ROOT/'stdlib'),str(path),'-o',str(exe)]
            if args.sanitize:cmd+=['--sanitize','-O','1']
            built=run(cmd,300);builds.append(dict(mode=mode,**built));(args.out/(mode+'.build.json')).write_text(json.dumps(built,indent=2)+'\n')
            if built['exit']!=0 or not exe.is_file():results.append(dict(mode=mode,case='compilacion',status='FAIL',build=built));print('FAIL',mode,'compilacion',built['stderr'][:1000],flush=True);continue
            command=[str(exe)]
        env=dict(os.environ,MALLOC_ARENA_MAX='2',LUMEN_GC_THRESHOLD='65536',LUMEN_GC_LOG='1')
        if args.sanitize:env.update(ASAN_OPTIONS='detect_leaks=0:halt_on_error=1',UBSAN_OPTIONS='halt_on_error=1')
        actual=execute(command,env,cases);actual['mode']=mode;runs.append(actual);(args.out/(mode+'.stdout')).write_text(actual['stdout']);(args.out/(mode+'.stderr')).write_text(actual['stderr'])
        logs=actual['stderr'].splitlines();gc_pattern=r'\[rt-gc\] #\d+ swept=\d+ objs \(\d+ B\) live=\d+ B next_thr=\d+ B|\[lw-gc\] boxes swept=\d+/\d+'
        stderr_ok=all(re.fullmatch(gc_pattern,l) for l in logs) if mode not in ['vm','jit'] else not logs
        lines=actual['stdout'].splitlines();port_ok=bool(lines and re.fullmatch(r'PORT:[1-9][0-9]{0,4}',lines[0]));lines=lines[1:]
        process_ok=actual['exit']==0 and not actual['errors'] and stderr_ok and port_ok and len(lines)==len(expected)
        results.append(dict(mode=mode,case='stdout_completo',status='PASS' if process_ok and lines==expected else 'FAIL',expected=expected,actual=lines))
        events={e['index']:e for e in actual['fixture']}
        for i,c in enumerate(cases):
            event=events.get(i,{});results.append(dict(mode=mode,case=c['name'],status='PASS' if event.get('ok') and process_ok and lines==expected else 'FAIL',fixture=event))
        if mode not in ['vm','jit']:results.append(dict(mode=mode,case='gc_observado',status='PASS' if process_ok and any(l.startswith('[rt-gc]') for l in logs) else 'FAIL',collections=len(logs)))
        print(mode,Counter(r['status'] for r in results if r['mode']==mode),flush=True)
    counts=dict(Counter(r['status'] for r in results));report=dict(counts=counts,cli_sha256=hashlib.sha256(args.lumen.read_bytes()).hexdigest(),modes=args.modes,sanitize=args.sanitize,source_sha256=hashlib.sha256(path.read_bytes()).hexdigest(),case_count=len(cases),builds=builds,runs=runs,results=results,scope='HTTP/1.1 GET/POST mínimo Linux: programas LÚMEN servidor, clientes Python independientes, límites/errores/framing/deadlines/bytes/respuestas exactas. Sin TLS/framework/keep-alive y sin leak detector.')
    (args.out/'resultado.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n');print(counts,flush=True);return int(counts.get('FAIL',0)>0)

if __name__=='__main__':raise SystemExit(main())
