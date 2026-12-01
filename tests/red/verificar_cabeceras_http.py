#!/usr/bin/env python3
"""Cabeceras HTTP finales: duplicados, límites, provisionales y rechazo malformado."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import socketserver
import tempfile
import threading

from verificar_confianza_tls import run

ROOT = Path(__file__).resolve().parents[2]
MODES = ['vm', 'jit', 'c', 'rust', 'llvm']


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--lumen', type=Path, required=True)
    parser.add_argument('--out', type=Path, required=True)
    args = parser.parse_args()
    args.out.mkdir(parents=True, exist_ok=True)
    expected_ok = 'exito(200|x||||)\n'
    cases = {}

    def reply(fields=b'', status=b'200 OK', body=b'x'):
        return b'HTTP/1.1 ' + status + b'\r\nContent-Length: ' + str(len(body)).encode() + b'\r\n' + fields + b'\r\n' + body

    cases['normal'] = (reply(), expected_ok)
    cases['encoding_no_admitido'] = (reply(b'Content-Encoding: deflate\r\n'), 'error')
    cases['encoding_repetido'] = (reply(b'Content-Encoding: gzip\r\nContent-Encoding: gzip\r\n'), 'error')
    for alias in ['get_es','post_es','post_en']:
        cases[alias] = (reply(b'X-Repeat: alias\r\n'), 'exito(200|x|[alias]|||)\n')
    cases['duplicadas'] = (reply(b'X-Repeat: uno\r\nx-repeat: dos\r\n'), 'exito(200|x|[uno][dos]|||)\n')
    cases['cookies'] = (reply(b'Set-Cookie: a=1; Expires=Wed, 21 Oct 2030 07:28:00 GMT\r\nset-cookie: b=2\r\n'), 'exito(200|x||[a=1; Expires=Wed, 21 Oct 2030 07:28:00 GMT][b=2]||)\n')
    cases['vacia_y_espacios'] = (reply(b'X-Repeat:\t uno \t\r\nX-Repeat: \r\n'), 'exito(200|x|[uno][]|||)\n')
    cases['unicode'] = (reply('X-Repeat: café\r\n'.encode()), 'exito(200|x|[café]|||)\n')
    cases['64_campos'] = (reply(b'X-Z: v\r\n' * 63), expected_ok)
    cases['65_campos'] = (reply(b'X-Z: v\r\n' * 64), 'error')
    # Normalized bytes include lowercase-name + ': ' + trimmed-value + CRLF.
    filler = 16384 - (len('content-length') + 1 + 4) - (len('x-pad') + 4)
    cases['16384_bytes'] = (reply(b'X-Pad: ' + b'a' * filler + b'\r\n'), expected_ok)
    cases['16385_bytes'] = (reply(b'X-Pad: ' + b'a' * (filler + 1) + b'\r\n'), 'error')
    interim = b'HTTP/1.1 100 Continue\r\nX-Interim: oculto\r\n\r\n'
    hints = b'HTTP/1.1 103 Early Hints\r\nX-Interim: pista\r\n\r\n'
    cases['100_final'] = (interim + reply(b'X-Repeat: final\r\n'), 'exito(200|x|[final]|||)\n')
    cases['103_100_final'] = (hints + interim + reply(), expected_ok)
    cases['solo_provisional'] = (interim, 'error')
    cases['100_65_campos_final_valido'] = (b'HTTP/1.1 100 Continue\r\n' + b'X-Hint: v\r\n'*65 + b'\r\n' + reply(), expected_ok)
    cases['trailer_no_expuesto'] = (b'HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n1\r\nx\r\n0\r\nX-Repeat: oculto\r\n\r\n', expected_ok)
    for name, fields in [
        ('nombre_espacio', b'Bad Name: valor\r\n'),
        ('sin_dos_puntos', b'Invalida\r\n'),
        ('folding_obsoleto', b'X-Repeat: a\r\n b\r\n'),
        ('control', b'X-Repeat: a\x01b\r\n'),
        ('NUL', b'X-Repeat: a\0b\r\n'),
        ('valor_no_utf8', b'X-Repeat: \xff\r\n'),
        ('CL_conflicto', b'Content-Length: 2\r\n'),
    ]:
        cases[name] = (reply(fields), 'error')
    cases['cabecera_truncada'] = (b'HTTP/1.1 200 OK\r\nX-Repeat: a', 'error')
    cases['gzip_preserva_metadatos'] = (reply(b'Content-Encoding: gzip\r\n', body=__import__('gzip').compress(b'x')), 'exito(200|x||||[gzip])\n')
    cases['404_cabeceras'] = (reply(b'X-Repeat: error\r\n', status=b'404 Not Found'), 'exito(404|x|[error]|||)\n')

    class Handler(socketserver.BaseRequestHandler):
        def handle(self):
            self.request.settimeout(3)
            data = b''
            while b'\r\n\r\n' not in data and len(data) < 16384:
                chunk = self.request.recv(4096)
                if not chunk:
                    return
                data += chunk
            path = data.split(b' ')[1].decode().lstrip('/')
            response = cases[path][0]
            if path.startswith('post_'):
                headers, body = data.split(b'\r\n\r\n',1)
                length = int(next(line.split(b':',1)[1].strip() for line in headers.split(b'\r\n')[1:] if line.lower().startswith(b'content-length:')))
                while len(body) < length:
                    body += self.request.recv(4096)
                if not data.startswith(b'POST ') or body != 'hé'.encode():
                    response = reply(status=b'500 Invalid Request')
            try:
                self.request.sendall(response)
            except (BrokenPipeError, ConnectionResetError):
                pass

    server = socketserver.ThreadingTCPServer(('127.0.0.1', 0), Handler)
    server.daemon_threads = True
    thread = threading.Thread(target=server.serve_forever, kwargs={'poll_interval': 0.05}, daemon=True)
    thread.start()
    results = []
    with tempfile.TemporaryDirectory(prefix='lumen_cabeceras_') as directory:
        temp = Path(directory)
        source = temp / 'cabeceras.nv'
        source.write_text('''importar red;
funcion texto valores(red_RespuestaHTTPCompleta respuesta, texto nombre) {
    texto salida = "";
    para valor en red_http_headers(respuesta, nombre) { salida = salida + "[" + valor + "]"; }
    retornar salida;
}
funcion resultado<red_RespuestaHTTPCompleta,texto> elegir_api(texto url) {
    texto api = __argumentos()[1];
    si api == "post_es" { retornar red_http_enviar_completo(url, "hé", red_opciones_http()); }
    si api == "post_en" { retornar red_http_post_complete(url, "hé", red_http_options()); }
    si api == "get_es" { retornar red_http_obtener_completo(url, red_opciones_http()); }
    retornar red_http_get_complete(url, red_http_options());
}
funcion resultado<texto,texto> probar(texto url) {
    // Original two-field literals remain valid.
    sea antigua = red_RespuestaHTTP {estado:200, cuerpo:"compatible"};
    sea respuesta = intentar elegir_api(url);

    retornar exito(a_texto(respuesta.estado) + "|" + respuesta.cuerpo + "|" + valores(respuesta, "X-RePeAt") + "|" + valores(respuesta, "SET-cookie") + "|" + valores(respuesta, "X-Interim") + "|" + valores(respuesta, "content-encoding"));
}
imprimir(probar(__argumentos()[0]));
''', encoding='utf-8')
        try:
            for mode in MODES:
                cli = str(args.lumen.resolve())
                build = None
                if mode in ['vm', 'jit']:
                    command = [cli, 'run', '--no-jit' if mode == 'vm' else '--jit', '-L', str(ROOT/'stdlib'), str(source), '--']
                else:
                    exe = temp / (mode + ('.exe' if os.name == 'nt' else ''))
                    build = run([cli, 'build', '--aot', mode, '-L', str(ROOT/'stdlib'), str(source), '-o', str(exe)])
                    if build['exit'] != 0:
                        results.append(dict(mode=mode, case='build', status='FAIL', actual=build))
                        continue
                    command = [str(exe)]
                for name, (_, expected) in cases.items():
                    actual = run(command + [f'http://127.0.0.1:{server.server_address[1]}/{name}', name], timeout=15)
                    matches = actual['stdout'].startswith('error(HTTP_') if expected == 'error' else actual['stdout'] == expected
                    passed = actual['exit'] == 0 and actual['stderr'] == '' and matches
                    results.append(dict(mode=mode, case=name, status='PASS' if passed else 'FAIL', expected=expected, actual=actual, build=build))
                    print(results[-1]['status'], mode, name, flush=True)
        finally:
            server.shutdown()
            server.server_close()
            thread.join(3)
    counts = {state: sum(x['status'] == state for x in results) for state in ['PASS', 'FAIL', 'NO EJECUTADO']}
    report = dict(scope=__doc__, cases_per_mode=len(cases), counts=counts,
                  cli_sha256=hashlib.sha256(args.lumen.read_bytes()).hexdigest(), results=results)
    (args.out/'resultado.json').write_text(json.dumps(report, ensure_ascii=False, indent=2)+'\n', encoding='utf-8')
    print(counts)
    return 0 if counts['PASS'] == len(cases)*len(MODES) and not counts['FAIL'] else 1


if __name__ == '__main__':
    raise SystemExit(main())
