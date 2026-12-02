#!/usr/bin/env python3
"""TCP 0011: fixture local independiente, oráculos exactos, cinco motores."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import socket
import signal
import struct
import subprocess
import threading
import time

ROOT = Path(__file__).resolve().parents[2]
PAYLOAD = bytes([0, 255, 128, 65, 195, 169, 10])


def run(cmd, timeout=120, env=None):
    start = time.monotonic()
    p = subprocess.Popen(cmd, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True,
                         env=env, start_new_session=True)
    try:
        stdout, stderr = p.communicate(timeout=timeout)
        return dict(exit=p.returncode, stdout=stdout, stderr=stderr, seconds=time.monotonic()-start)
    except subprocess.TimeoutExpired:
        os.killpg(p.pid, signal.SIGKILL)
        stdout, stderr = p.communicate()
        return dict(exit=None, stdout=stdout, stderr=stderr+'\nTIMEOUT', seconds=time.monotonic()-start)



class Fixture:
    def __init__(self, behavior, family=socket.AF_INET):
        self.socket = socket.socket(family)
        self.socket.bind(('::1' if family == socket.AF_INET6 else '127.0.0.1', 0))
        self.port = self.socket.getsockname()[1]
        self.socket.listen(32)
        self.socket.settimeout(.1)
        self.stop = threading.Event()
        self.behavior = behavior
        self.events = []
        self.lock = threading.Lock()
        self.workers = []
        self.thread = threading.Thread(target=self.accept, daemon=True)
        self.thread.start()

    def accept(self):
        while not self.stop.is_set():
            try:
                conn, _ = self.socket.accept()
            except socket.timeout:
                continue
            except OSError:
                return
            worker = threading.Thread(target=self.handle, args=(conn,), daemon=True)
            self.workers.append(worker)
            worker.start()

    def handle(self, conn):
        event = dict(behavior=self.behavior, received_hex='', sent_hex='')
        try:
            conn.settimeout(3)
            if self.behavior == 'binary':
                received = b''
                while len(received) < len(PAYLOAD):
                    part = conn.recv(len(PAYLOAD)-len(received))
                    if not part:
                        break
                    received += part
                event['received_hex'] = received.hex()
                if received == PAYLOAD:
                    conn.sendall(PAYLOAD[:2])
                    time.sleep(.01)
                    conn.sendall(PAYLOAD[2:])
                    event['sent_hex'] = PAYLOAD.hex()
            elif self.behavior == 'delay':
                # Handshake makes the timeout independent of scheduling at connect.
                event['received_hex'] = conn.recv(1).hex()
                time.sleep(.15)
                conn.sendall(b'Z')
                event['sent_hex'] = '5a'
            elif self.behavior == 'stall':
                self.stop.wait(2)
            elif self.behavior == 'reset':
                conn.setsockopt(socket.SOL_SOCKET, socket.SO_LINGER, struct.pack('ii', 1, 0))
            elif self.behavior == 'eof':
                pass
        except OSError as e:
            event['error'] = type(e).__name__
        finally:
            conn.close()
            with self.lock:
                self.events.append(event)

    def close(self):
        self.stop.set()
        self.thread.join(2)
        self.socket.close()
        for worker in self.workers:
            worker.join(4)


def source_for(ports):
    invalid = [
        ('ip_dns', '__tcp_open("localhost",80,10)', 'error(TCP_DIRECCION)'),
        ('ip_invalida', '__tcp_abrir("999.1.1.1",80,10)', 'error(TCP_DIRECCION)'),
        ('ip_espacios', '__tcp_open(" 127.0.0.1",80,10)', 'error(TCP_DIRECCION)'),
        ('ip_corchetes', '__tcp_open("[::1]",80,10)', 'error(TCP_DIRECCION)'),
        ('puerto_cero', '__tcp_open("127.0.0.1",0,10)', 'error(TCP_ARGUMENTOS)'),
        ('puerto_exceso', '__tcp_open("127.0.0.1",65536,10)', 'error(TCP_ARGUMENTOS)'),
        ('puerto_decimal', '__tcp_open("127.0.0.1",80.0,10)', 'error(TCP_ARGUMENTOS)'),
        ('puerto_bool', '__tcp_open("127.0.0.1",true,10)', 'error(TCP_ARGUMENTOS)'),
        ('plazo_cero', '__tcp_open("127.0.0.1",80,0)', 'error(TCP_ARGUMENTOS)'),
        ('plazo_exceso', '__tcp_open("127.0.0.1",80,300001)', 'error(TCP_ARGUMENTOS)'),
        ('plazo_texto', '__tcp_open("127.0.0.1",80,"10")', 'error(TCP_ARGUMENTOS)'),
        ('aridad_open', '__tcp_open("127.0.0.1")', 'error(TCP_ARGUMENTOS)'),
        ('aridad_send', '__tcp_send_bytes(1)', 'error(TCP_ARGUMENTOS)'),
        ('aridad_receive', '__tcp_receive_bytes()', 'error(TCP_ARGUMENTOS)'),
        ('aridad_close', '__tcp_close()', 'error(TCP_ARGUMENTOS)'),
        ('falso_entero', '__tcp_close(0)', 'error(TCP_ARGUMENTOS)'),
        ('falso_texto', '__tcp_close("<ConexionTCP>")', 'error(TCP_ARGUMENTOS)'),
        ('falso_lista', '__tcp_receive_bytes([1],1,10)', 'error(TCP_ARGUMENTOS)'),
        ('rechazo', f'__tcp_open("127.0.0.1",{ports["refused"]},1000)', 'error(TCP_CONEXION)'),
    ]
    expected = []
    lines = ['importar tcp;', 'importar hilos;',
        'funcion cualquiera cerrar_worker(cualquiera c) {retornar tcp_cerrar(c);}',
        f'funcion cualquiera abrir_worker(entero puerto) {{ si sea exito(c)=tcp_connect("127.0.0.1",puerto) {{retornar c;}} retornar 0; }}',
        'funcion cualquiera canal_worker(cualquiera canal) {sea c=__canal_recibir(canal); __canal_enviar(canal,c); retornar c;}',
    ]

    def emit(name, expression, value):
        lines.append(f'imprimir({expression});')
        expected.append((name, value))

    for name, expr, result in invalid:
        emit(name, expr, result)
    lines.append(f'si sea exito(c)=tcp_conectar("127.0.0.1",{ports["binary"]}) {{')
    emit('tipo', '__tipo_de(c)', 'conexion_tcp')
    emit('display', 'c', '<ConexionTCP>')
    lines.append('sea alias=c; sea caja=[alias];')
    emit('identidad_alias', 'c==caja[0]', 'true')
    for name, expr in [
        ('byte_negativo', 'tcp_enviar(c,[-1])'),
        ('byte_exceso', 'tcp_enviar(c,[256])'),
        ('byte_decimal', '__tcp_send_bytes(c,[1.0],100)'),
        ('byte_booleano', '__tcp_send_bytes(c,[true],100)'),
        ('bytes_texto', '__tcp_send_bytes(c,"abc",100)'),
        ('bytes_exceso', 'tcp_send(c,0..=65536)'),
        ('size_cero', 'tcp_recibir(c,0)'),
        ('size_exceso', 'tcp_recibir(c,65537)'),
        ('size_decimal', '__tcp_receive_bytes(c,1.0,100)'),
        ('plazo_negativo', 'tcp_recibir(c,1,-1)'),
    ]:
        emit(name, expr, 'error(TCP_ARGUMENTOS)')
    emit('envio_vacio', 'tcp_enviar(c,[])', 'exito(0)')
    # Seven bytes fit into local TCP; still explicitly handle partial writes.
    lines += ['sea bytes=[0,255,128,65,195,169,10]; entero pos=0;',
              'mientras pos<7 { si sea exito(n)=tcp_enviar(c,bytes[pos..7],1000) {pos=pos+n;} sino {romper;} }']
    emit('envio_binario_total', 'pos', '7')
    lines += ['sea recibido=[]; booleano eof=false;',
              'mientras !eof { si sea exito(trozo)=tcp_receive(c,2,1000) {',
              'si largo(trozo)==0 {eof=true;} sino {para byte en trozo {recibido.agregar(byte);}}',
              '} sino {romper;} }']
    emit('binario_exacto', 'recibido', '[0, 255, 128, 65, 195, 169, 10]')
    emit('eof', 'eof', 'true')
    emit('eof_repetido', 'tcp_recibir(c,1)', 'exito([])')
    emit('close_alias', 'tcp_cerrar(caja[0])', 'exito(true)')
    emit('close_idempotente', 'tcp_close(c)', 'exito(true)')
    emit('send_cerrada', 'tcp_send(alias,[1])', 'error(TCP_CERRADA)')
    emit('send_vacia_cerrada', 'tcp_send(c,[])', 'error(TCP_CERRADA)')
    emit('receive_cerrada', 'tcp_receive(c,1)', 'error(TCP_CERRADA)')
    lines += ['} sino {imprimir("FALLO_CONECTAR_BINARIO");}']
    lines.append(f'si sea exito(c)=tcp_connect("127.0.0.1",{ports["delay"]}) {{')
    emit('handshake', 'tcp_send(c,[1])', 'exito(1)')
    emit('timeout_no_eof', 'tcp_recibir(c,1,20)', 'error(TCP_PLAZO)')
    emit('recuperacion_tras_timeout', 'tcp_receive(c,1,2000)', 'exito([90])')
    emit('eof_tras_recuperacion', 'tcp_receive(c,1,2000)', 'exito([])')
    emit('close_delay', 'tcp_cerrar(c)', 'exito(true)')
    lines += ['} sino {imprimir("FALLO_CONECTAR_DELAY");}']
    lines.append(f'si sea exito(c)=tcp_connect("127.0.0.1",{ports["stall"]}) {{')
    lines += ['sea bloque=0..65535; para i en 0..65535 {bloque[i]=255;}',
              'entero intentos=0; booleano plazo=false;',
              'mientras intentos<512 && !plazo {',
              'sea r=tcp_enviar(c,bloque,40); si sea error(e)=r {plazo=e=="TCP_PLAZO"; romper;} intentos=intentos+1;',
              '}']
    emit('backpressure_timeout', 'plazo', 'true')
    emit('close_backpressure', 'tcp_close(c)', 'exito(true)')
    lines += ['} sino {imprimir("FALLO_CONECTAR_STALL");}']
    lines.append(f'si sea exito(c)=tcp_connect("127.0.0.1",{ports["reset"]}) {{')
    emit('peer_reset', 'tcp_recibir(c,1,1000)', 'error(TCP_IO)')
    emit('close_reset', 'tcp_close(c)', 'exito(true)')
    lines += ['} sino {imprimir("FALLO_CONECTAR_RESET");}']
    if 'ipv6' in ports:
        lines.append(f'si sea exito(c)=tcp_connect("::1",{ports["ipv6"]}) {{')
        emit('ipv6_eof', 'tcp_receive(c,1)', 'exito([])')
        emit('ipv6_close', 'tcp_close(c)', 'exito(true)')
        lines.append('} sino {imprimir("FALLO_CONECTAR_IPV6");}')
    lines.append(f'si sea exito(c)=tcp_connect("127.0.0.1",{ports["eof"]}) {{')
    lines.append('sea h=hilos_thread_spawn1("cerrar_worker",c);')
    emit('worker_close', 'hilos_thread_join(h)', 'exito(true)')
    emit('worker_close_compartido', 'tcp_receive(c,1)', 'error(TCP_CERRADA)')
    lines.append('} sino {imprimir("FALLO_THREAD_CLOSE");}')
    lines.append(f'sea h=__hilo_lanzar("abrir_worker",{ports["eof"]}); sea c=__hilo_esperar(h);')
    emit('worker_open_tipo', '__tipo_de(c)', 'conexion_tcp')
    emit('worker_open_eof', 'tcp_recibir(c,1)', 'exito([])')
    lines += ['sea canal=__canal_nuevo(); __canal_enviar(canal,[c]); sea caja=__canal_recibir(canal);']
    emit('canal_identidad', 'caja[0]==c', 'true')
    emit('canal_close', 'tcp_close(caja[0])', 'exito(true)')
    emit('canal_close_compartido', 'tcp_receive(c,1)', 'error(TCP_CERRADA)')
    lines += [f'sea h2=__hilo_lanzar("abrir_worker",{ports["eof"]}); sea c2=__hilo_esperar(h2);',
              'sea canal2=__canal_nuevo(); __canal_enviar(canal2,c2);',
              'sea h3=__hilo_lanzar("canal_worker",canal2); sea c3=__hilo_esperar(h3);',
              'sea c4=__canal_recibir(canal2);']
    emit('canal_worker_identidad', 'c2==c3 && c3==c4', 'true')
    emit('canal_worker_close', 'tcp_close(c3)', 'exito(true)')
    emit('canal_worker_close_compartido', 'tcp_send(c4,[])', 'error(TCP_CERRADA)')
    emit('identidad_distinta', 'c!=c2', 'true')
    return '\n'.join(lines)+'\n', expected


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument('--lumen', required=True, type=Path)
    ap.add_argument('--out', required=True, type=Path)
    ap.add_argument('--modes', nargs='+', default=['vm','jit','c','rust','llvm'])
    ap.add_argument('--sanitize', action='store_true')
    ap.add_argument('--build-timeout', type=int, default=120, help='Límite de compilación en segundos, independiente del plazo TCP y ejecución (30 s).')
    args = ap.parse_args()
    args.out.mkdir(parents=True, exist_ok=True)
    fixtures = {name:Fixture(name) for name in ['binary','delay','stall','reset','eof']}
    refused = socket.socket()
    refused.bind(('127.0.0.1',0))  # Bound but not listening: reserve a refusal port.
    ports = {name:f.port for name,f in fixtures.items()}
    ports['refused'] = refused.getsockname()[1]
    try:
        fixtures['ipv6'] = Fixture('eof', socket.AF_INET6)
        ports['ipv6'] = fixtures['ipv6'].port
    except OSError:
        pass
    source, expected = source_for(ports)
    path = args.out/'tcp.nv'
    path.write_text(source, encoding='utf-8')
    negative = args.out/'ip-nul-rechazada.nv'
    negative.write_text('imprimir("NO_DEBE_EJECUTARSE");\nimprimir(__tcp_open("127.0.0.1'+chr(0)+'invalida",'+str(ports['eof'])+',1000));\n')
    cli = str(args.lumen.resolve())
    results = []
    try:
        for mode in args.modes:
            build = None
            if mode in ['vm','jit']:
                command = [cli,'run','--no-jit' if mode=='vm' else '--jit','-L',str(ROOT/'stdlib'),str(path.resolve())]
            else:
                exe = args.out/(mode+'.bin')
                cmd = [cli,'build','--aot',mode,'-L',str(ROOT/'stdlib'),str(path.resolve()),'-o',str(exe.resolve())]
                if args.sanitize:
                    cmd += ['--sanitize', '-O', '1']
                build = run(cmd,args.build_timeout)
                if build['exit'] != 0:
                    results.append(dict(mode=mode,case='compilacion',status='FAIL',build=build))
                    print('FAIL',mode,'compilacion',build['stderr'],flush=True)
                    continue
                command = [str(exe.resolve())]
            env = dict(os.environ, MALLOC_ARENA_MAX='2')
            if args.sanitize:
                env['ASAN_OPTIONS'] = 'detect_leaks=0:halt_on_error=1'
                env['UBSAN_OPTIONS'] = 'halt_on_error=1'
            actual = run(command,30,env)
            (args.out/(mode+'.stdout')).write_text(actual['stdout'])
            (args.out/(mode+'.stderr')).write_text(actual['stderr'])
            lines = actual['stdout'].splitlines()
            for index,(name,want) in enumerate(expected):
                got = lines[index] if index<len(lines) else ''
                passed = actual['exit']==0 and not actual['stderr'] and len(lines)==len(expected) and got==want
                results.append(dict(mode=mode,case=name,status='PASS' if passed else 'FAIL',expected=want,actual=got,execution=actual,build=build))
                print(results[-1]['status'],mode,name, '' if passed else repr(got),flush=True)
            target = args.out/(mode+'-nul.bin')
            if target.exists():
                target.unlink()
            if mode in ['vm','jit']:
                cmd = [cli,'run','--no-jit' if mode=='vm' else '--jit',str(negative.resolve())]
            else:
                cmd = [cli,'build','--aot',mode,str(negative.resolve()),'-o',str(target.resolve())]
            denied = run(cmd,30)
            passed = denied['exit'] not in [None,0] and 'E096' in denied['stderr'] and not denied['stdout'] and not target.exists()
            results.append(dict(mode=mode,case='literal_nul_rechazado_frontend',status='PASS' if passed else 'FAIL',actual=denied))
            print(results[-1]['status'],mode,'literal_nul_rechazado_frontend',flush=True)
    finally:
        for f in fixtures.values():
            f.close()
        refused.close()
    counts = {s:sum(r['status']==s for r in results) for s in ['PASS','FAIL']}
    report = dict(counts=counts,expected_per_mode=len(expected)+1,modes=args.modes,
                  cli_sha256=hashlib.sha256(args.lumen.read_bytes()).hexdigest(),
                  source_sha256=hashlib.sha256(path.read_bytes()).hexdigest(),
                  fixture_events={name:f.events for name,f in fixtures.items()},results=results)
    (args.out/'resultado.json').write_text(json.dumps(report,indent=2,ensure_ascii=False)+'\n')
    print(counts,flush=True)
    return int(counts['FAIL']>0 or counts['PASS']!=(len(expected)+1)*len(args.modes))


if __name__ == '__main__':
    raise SystemExit(main())
