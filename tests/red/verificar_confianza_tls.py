#!/usr/bin/env python3
"""HTTPS local: CA explícita, GET/POST, errores de confianza/configuración en cinco modos."""
import argparse
import hashlib
import http.server
import json
import os
from pathlib import Path
import shutil
import ssl
import subprocess
import sys
import tempfile
import threading

ROOT = Path(__file__).resolve().parents[2]
MODES = ["vm", "jit", "c", "rust", "llvm"]


def run(command, env=None, timeout=120):
    try:
        p = subprocess.run(command, env=env, capture_output=True, text=True, timeout=timeout)
        return {"exit": p.returncode, "stdout": p.stdout, "stderr": p.stderr}
    except subprocess.TimeoutExpired:
        return {"exit": None, "stdout": "", "stderr": "TIMEOUT"}


def openssl(*args):
    result = run(["openssl", *map(str, args)], timeout=30)
    if result["exit"] != 0:
        raise RuntimeError(result["stderr"])


def root_ca(temp, name):
    key, cert = temp / f"{name}.key", temp / f"{name}.pem"
    openssl("req", "-x509", "-newkey", "rsa:2048", "-nodes", "-keyout", key, "-out", cert,
            "-days", "1", "-subj", f"/CN=Lumen {name}", "-addext", "basicConstraints=critical,CA:TRUE",
            "-addext", "keyUsage=critical,keyCertSign,cRLSign")
    return key, cert


def leaf(temp, name, ca_key, ca_cert, san):
    key, csr, cert, ext = [temp / f"{name}.{suffix}" for suffix in ["key", "csr", "pem", "cnf"]]
    openssl("req", "-new", "-newkey", "rsa:2048", "-nodes", "-keyout", key, "-out", csr, "-subj", "/CN=localhost")
    ext.write_text("basicConstraints=critical,CA:FALSE\nkeyUsage=critical,digitalSignature,keyEncipherment\nextendedKeyUsage=serverAuth\nsubjectAltName=" + san + "\n")
    openssl("x509", "-req", "-in", csr, "-CA", ca_cert, "-CAkey", ca_key, "-CAcreateserial", "-out", cert, "-days", "1", "-extfile", ext)
    return key, cert


class Handler(http.server.BaseHTTPRequestHandler):
    def reply(self, text):
        body = text.encode("utf-8")
        self.send_response(200)
        self.send_header("Content-Length", str(len(body)))
        self.send_header("Connection", "close")
        self.end_headers()
        self.wfile.write(body)

    def do_GET(self):
        self.reply("HTTPS correcto" if isinstance(self.connection, ssl.SSLSocket) else "HTTP correcto")

    def do_POST(self):
        size = int(self.headers.get("Content-Length", 0))
        assert size < 8192
        self.reply("recibido:" + self.rfile.read(size).decode("utf-8"))

    def log_message(self, *_args):
        pass


class LocalServer(http.server.ThreadingHTTPServer):
    def handle_error(self, request, client_address):
        # Cierre esperado cuando el cliente rechaza certificado/nombre tras el handshake.
        if isinstance(sys.exc_info()[1], (BrokenPipeError, ConnectionResetError, ssl.SSLError)):
            return
        super().handle_error(request, client_address)


def start_server(cert=None, key=None):
    server = LocalServer(("127.0.0.1", 0), Handler)
    server.socket.settimeout(2)
    if cert:
        context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
        context.load_cert_chain(cert, key)
        server.socket = context.wrap_socket(server.socket, server_side=True)
    thread = threading.Thread(target=server.serve_forever, kwargs={"poll_interval": 0.1}, daemon=True)
    thread.start()
    return server, thread


def verify(cli, output):
    results, builds = [], []
    if not shutil.which("openssl"):
        return {"scope": __doc__, "results": [{"mode": mode, "status": "NO EJECUTADO", "reason": "falta openssl"} for mode in MODES]}
    with tempfile.TemporaryDirectory(prefix="lumen_confianza_") as directory:
        temp = Path(directory)
        ca_key, ca = root_ca(temp, "raiz")
        _, other_ca = root_ca(temp, "otra")
        key, cert = leaf(temp, "valido", ca_key, ca, "IP:127.0.0.1,DNS:localhost")
        wrong_key, wrong_cert = leaf(temp, "otro_nombre", ca_key, ca, "DNS:otro.invalid")
        empty, invalid, big, corrupt = [temp / name for name in ["vacio.pem", "invalido.pem", "grande.pem", "corrupto.pem"]]
        empty.write_bytes(b"")
        invalid.write_text("no es PEM\n")
        big.write_bytes(b"x" * (1024 * 1024 + 1))
        corrupt.write_text("-----BEGIN CERTIFICATE-----\nAAAA\n-----END CERTIFICATE-----\n")
        sources = {"get": temp / "get.nv", "post": temp / "post.nv"}
        sources["get"].write_text('importar red; imprimir(red_http_obtener(__argumentos()[0]));', encoding="utf-8")
        sources["post"].write_text('importar red; imprimir(red_http_enviar(__argumentos()[0], "á=1"));', encoding="utf-8")
        servers = [start_server(cert, key), start_server(wrong_cert, wrong_key), start_server()]
        try:
            good_url = f"https://127.0.0.1:{servers[0][0].server_port}/"
            wrong_url = f"https://127.0.0.1:{servers[1][0].server_port}/"
            plain_url = f"http://127.0.0.1:{servers[2][0].server_port}/"
            cases = [
                ("sin_CA_explicita", "get", good_url, None, "error(HTTP_TRANSPORTE:"),
                ("CA_correcta_GET", "get", good_url, ca, "exito(HTTPS correcto)\n"),
                ("CA_correcta_POST", "post", good_url, ca, "exito(recibido:á=1)\n"),
                ("CA_distinta", "get", good_url, other_ca, "error(HTTP_TRANSPORTE:"),
                ("nombre_incorrecto", "get", wrong_url, ca, "error(HTTP_TRANSPORTE:"),
                ("archivo_ausente", "get", good_url, temp / "no_existe.pem", "error(HTTP_CONFIGURACION:"),
                ("archivo_vacio", "get", good_url, empty, "error(HTTP_CONFIGURACION:"),
                ("archivo_invalido", "get", good_url, invalid, "error(HTTP_CONFIGURACION:"),
                ("archivo_excesivo", "get", good_url, big, "error(HTTP_CONFIGURACION:"),
                ("certificado_corrupto", "get", good_url, corrupt, "error(HTTP_CONFIGURACION:"),
                ("HTTP_ignora_CA_TLS", "get", plain_url, invalid, "exito(HTTP correcto)\n"),
            ]
            env = os.environ.copy()
            env.pop("LUMEN_HTTP_CA_FILE", None)
            for mode in MODES:
                executables = {}
                if mode not in ["vm", "jit"]:
                    for method, source in sources.items():
                        exe = temp / (f"{mode}_{method}" + (".exe" if os.name == "nt" else ""))
                        built = run([cli, "build", "--aot", mode, "-L", str(ROOT / "stdlib"), str(source), "-o", str(exe)], env=env)
                        builds.append({"mode": mode, "method": method, "actual": built})
                        if built["exit"] == 0 and exe.exists():
                            executables[method] = str(exe)
                    if len(executables) != 2:
                        status = "NO EJECUTADO" if any("E094" in b["actual"]["stderr"] for b in builds if b["mode"] == mode) else "FAIL"
                        results.extend({"mode": mode, "case": case[0], "status": status, "reason": "no se generaron ambos ejecutables"} for case in cases)
                        continue
                for name, method, url, trust, expected in cases:
                    case_env = env.copy()
                    if trust is not None:
                        case_env["LUMEN_HTTP_CA_FILE"] = str(trust)
                    command = [cli, "run", "--no-jit" if mode == "vm" else "--jit", "-L", str(ROOT / "stdlib"), str(sources[method]), "--", url] if mode in ["vm", "jit"] else [executables[method], url]
                    actual = run(command, env=case_env, timeout=20)
                    matches = actual["stdout"] == expected if expected.endswith("\n") else actual["stdout"].startswith(expected)
                    status = "PASS" if actual["exit"] == 0 and matches else "FAIL"
                    results.append({"mode": mode, "case": name, "status": status, "expected": expected, "actual": actual})
                    print(status, mode, name, flush=True)
        finally:
            for server, thread in servers:
                server.shutdown()
                server.server_close()
                thread.join(timeout=3)
                assert not thread.is_alive()
    return {"scope": __doc__, "cli_sha256": hashlib.sha256(Path(cli).read_bytes()).hexdigest(), "builds": builds, "results": results}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--lumen", required=True, type=Path)
    parser.add_argument("--out", required=True, type=Path)
    args = parser.parse_args()
    args.out.mkdir(parents=True, exist_ok=True)
    report = verify(str(args.lumen.resolve()), args.out)
    (args.out / "resultado.json").write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    return 1 if any(row["status"] == "FAIL" or (os.environ.get("LUMEN_REQUIRE_HTTP_NATIVE") and row["status"] == "NO EJECUTADO") for row in report["results"]) else 0


if __name__ == "__main__":
    raise SystemExit(main())
