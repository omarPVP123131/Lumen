#!/usr/bin/env python3
"""Respuesta HTTP tipada: estados/cuerpo y errores locales en cinco modos, con HTTPS."""
import argparse
import gzip
import hashlib
import http.server
import json
import os
from pathlib import Path
import ssl
import tempfile
import threading
import time

from verificar_confianza_tls import LocalServer, leaf, root_ca, run

ROOT = Path(__file__).resolve().parents[2]
MODES = ["vm", "jit", "c", "rust", "llvm"]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--lumen", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    args.out.mkdir(parents=True, exist_ok=True)
    results = []
    redirected = []

    class Handler(http.server.BaseHTTPRequestHandler):
        protocol_version = "HTTP/1.1"

        def do_GET(self):
            status, body = 200, "hé".encode()
            if self.path == "/destino":
                redirected.append(self.path)
            if self.path.startswith("/404"):
                status, body = 404, b"no"
            if self.path.startswith("/500"):
                status, body = 500, b"fallo"
            if self.path == "/503":
                status = 503
            if self.path == "/large500":
                status, body = 500, b"a" * 1048577
            if self.path in ["/204", "/304"]:
                status, body = int(self.path[1:]), b""
            if self.path == "/302":
                status, body = 302, b"mover"
            if self.path == "/404gzip":
                body = gzip.compress("hé".encode())
            if self.path == "/slowheaders":
                time.sleep(0.3)
            self.send_response(status)
            if self.path == "/302":
                self.send_header("Location", f"http://127.0.0.1:{self.server.server_port}/destino")
            if self.path == "/404gzip":
                self.send_header("Content-Encoding", "gzip")
            if self.path == "/500invalid":
                body = b"\xff"
            if self.path == "/500nul":
                body = b"a\x00b"
            if self.path == "/404chunked":
                self.send_header("Transfer-Encoding", "chunked")
            else:
                self.send_header("Content-Length", "8" if self.path == "/404truncated" else str(len(body)))
            self.send_header("Connection", "close")
            self.end_headers()
            if self.path == "/404slowbody":
                time.sleep(0.3)
            if self.path == "/404truncated":
                body = b"x"
            if self.path == "/404chunked":
                body = b"2\r\nno\r\n0\r\n\r\n"
            try:
                self.wfile.write(body)
            except (BrokenPipeError, ConnectionResetError, ssl.SSLError):
                pass

        def do_POST(self):
            body = self.rfile.read(int(self.headers.get("Content-Length", "0")))
            self.send_response(201)
            self.send_header("Content-Length", str(len(body)))
            self.send_header("Connection", "close")
            self.end_headers()
            self.wfile.write(body)

        def log_message(self, *_args):
            pass

    with tempfile.TemporaryDirectory(prefix="lumen_respuesta_") as directory:
        temp = Path(directory)
        ca_key, ca = root_ca(temp, "raiz")
        key, cert = leaf(temp, "servidor", ca_key, ca, "IP:127.0.0.1,DNS:localhost")
        servers = []
        for secure in [False, True]:
            server = LocalServer(("127.0.0.1", 0), Handler)
            server.daemon_threads = True
            if secure:
                context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
                context.load_cert_chain(cert, key)
                server.socket = context.wrap_socket(server.socket, server_side=True)
            thread = threading.Thread(target=server.serve_forever, kwargs={"poll_interval": 0.05}, daemon=True)
            thread.start()
            servers.append((server, thread))
        base = f"http://127.0.0.1:{servers[0][0].server_port}"
        tls = f"https://127.0.0.1:{servers[1][0].server_port}"
        cases = []

        def get(name, path, expected, limit=64, ms=1000, api="red_http_obtener_respuesta", address=base):
            cases.append((name, f'resumen({api}("{address}{path}", red_opciones_http({ms}, {limit})))', expected))

        get("estado200", "/", "exito(200|hé)")
        get("estado204_vacio_cero", "/204", "exito(204|)", 0)
        get("estado304_vacio_cero", "/304", "exito(304|)", 0)
        get("estado404_cuerpo", "/404", "exito(404|no)")
        get("estado500_cuerpo", "/500", "exito(500|fallo)")
        get("estado302_sin_seguir", "/302", "exito(302|mover)")
        get("estado503_limite_exacto", "/503", "exito(503|hé)", 3)
        get("estado503_limite_excedido", "/503", "error(HTTP_LIMITE:", 2)
        get("estado404_gzip_exacto", "/404gzip", "exito(404|hé)", 3)
        get("estado404_gzip_exceso", "/404gzip", "error(HTTP_LIMITE:", 2)
        get("estado404_chunked", "/404chunked", "exito(404|no)", 2)
        get("estado404_chunked_exceso", "/404chunked", "error(HTTP_LIMITE:", 1)
        get("estado404_truncado", "/404truncated", "error(HTTP_LECTURA:")
        get("estado500_utf8_invalido", "/500invalid", "error(HTTP_TEXTO:")
        get("estado500_nul", "/500nul", "error(HTTP_TEXTO:")
        get("plazo_cabeceras", "/slowheaders", "error(HTTP_TRANSPORTE:", ms=20)
        get("plazo_cuerpo404", "/404slowbody", "error(HTTP_LECTURA:", ms=20)
        get("opciones_invalidas", "/", "error(HTTP_OPCIONES:", ms=0)
        get("get_ingles", "/404", "exito(404|no)", api="red_http_get_response")
        for api in ["red_http_enviar_respuesta", "red_http_post_response"]:
            cases.append((api, f'resumen({api}("{base}/", "hé", red_http_options()))', "exito(201|hé)"))
        get("HTTPS404_CA", "/404", "exito(404|no)", address=tls)
        cases.append(("HTTPS_POST201_CA", f'resumen(red_http_post_response("{tls}/", "hé", red_http_options()))', "exito(201|hé)"))
        cases.append(("limite_mayor_1MiB", f'medida(red_http_obtener_respuesta("{base}/large500", red_opciones_http(1000, 1048577)))', "exito(500|1048577)"))
        get("limite_predeterminado_1MiB", "/large500", "error(HTTP_LIMITE:", 1048576)
        cases.append(("API_anterior404", f'red_http_obtener("{base}/404")', "error(HTTP_ESTADO: 404)"))
        cases.append(("API_opciones_anterior500", f'red_http_obtener_con_opciones("{base}/500", red_opciones_http())', "error(HTTP_ESTADO: 500)"))
        for api in ["__http_get_response", "__http_obtener_respuesta"]:
            cases.append((api, f'{api}("{base}/404", 1000, 64)', "exito((404, no))"))
        for api in ["__http_post_response", "__http_enviar_respuesta"]:
            cases.append((api, f'{api}("{base}/", "hé", 1000, 64)', "exito((201, hé))"))
        cases.append(("tipo_estricto", f'__http_get_response("{base}/", true, 64)', "error(HTTP_OPCIONES:"))
        cases.append(("aridad", f'__http_post_response("{base}/")', "error(HTTP_ARGUMENTOS:"))
        helpers = '''importar red;
funcion resultado<texto,texto> resumen(resultado<red_RespuestaHTTP,texto> r) {
    sea respuesta = intentar r;
    retornar exito(a_texto(respuesta.estado) + "|" + respuesta.cuerpo);
}
funcion resultado<texto,texto> medida(resultado<red_RespuestaHTTP,texto> r) {
    sea respuesta = intentar r;
    retornar exito(a_texto(respuesta.estado) + "|" + a_texto(largo(respuesta.cuerpo)));
}
'''
        source = temp / "respuesta.nv"
        source.write_text(helpers + "\n".join(f"imprimir({expr});" for _, expr, _ in cases) + "\n", encoding="utf-8")
        env = os.environ.copy()
        env["LUMEN_HTTP_CA_FILE"] = str(ca)
        try:
            for mode in MODES:
                cli = str(args.lumen.resolve())
                build = None
                if mode in ["vm", "jit"]:
                    command = [cli, "run", "--no-jit" if mode == "vm" else "--jit", "-L", str(ROOT / "stdlib"), str(source)]
                else:
                    exe = temp / (mode + (".exe" if os.name == "nt" else ""))
                    build = run([cli, "build", "--aot", mode, "-L", str(ROOT / "stdlib"), str(source), "-o", str(exe)], env=env)
                    if build["exit"] != 0:
                        results.append(dict(mode=mode, case="build", status="FAIL", actual=build))
                        continue
                    command = [str(exe)]
                started = time.monotonic()
                actual = run(command, env=env, timeout=20)
                elapsed = time.monotonic() - started
                lines = actual["stdout"].splitlines()
                for index, (name, _, expected) in enumerate(cases):
                    line = lines[index] if index < len(lines) else ""
                    matches = line == expected if expected.endswith(")") else line.startswith(expected)
                    passed = matches and actual["exit"] == 0 and actual["stderr"] == "" and len(lines) == len(cases) and not redirected
                    if name.startswith("plazo_"):
                        passed = passed and elapsed < 5
                    results.append(dict(mode=mode, case=name, status="PASS" if passed else "FAIL", expected=expected, line=line, actual=actual, seconds=elapsed, build=build))
                    print(results[-1]["status"], mode, name, flush=True)
        finally:
            for server, thread in servers:
                server.shutdown()
                server.server_close()
                thread.join(3)
                assert not thread.is_alive()
    counts = {state: sum(x["status"] == state for x in results) for state in ["PASS", "FAIL", "NO EJECUTADO"]}
    report = dict(scope=__doc__, counts=counts, cases_per_mode=len(cases), redirected_requests=len(redirected),
                  cli_sha256=hashlib.sha256(args.lumen.read_bytes()).hexdigest(), results=results)
    (args.out / "resultado.json").write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(counts)
    return 0 if counts["PASS"] == len(cases) * len(MODES) and not counts["FAIL"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
