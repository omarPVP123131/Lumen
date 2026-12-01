#!/usr/bin/env python3
"""Prueba negativa TLS local en cinco modos; NO certifica HTTPS con CA confiable."""
import argparse
import http.server
import json
import os
from pathlib import Path
import shutil
import ssl
import subprocess
import tempfile
import threading

ROOT = Path(__file__).resolve().parents[2]


def run(command, timeout=120):
    try:
        p = subprocess.run(command, capture_output=True, text=True, timeout=timeout)
        return {"exit": p.returncode, "stdout": p.stdout, "stderr": p.stderr}
    except subprocess.TimeoutExpired:
        return {"exit": None, "stdout": "", "stderr": "TIMEOUT"}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--lumen", required=True, type=Path)
    parser.add_argument("--out", required=True, type=Path)
    args = parser.parse_args()
    args.out.mkdir(parents=True, exist_ok=True)
    results = []
    if not shutil.which("openssl"):
        results = [{"mode": mode, "status": "NO EJECUTADO", "reason": "falta openssl"} for mode in ["vm", "jit", "c", "rust", "llvm"]]
    else:
        with tempfile.TemporaryDirectory(prefix="lumen_tls_") as temp:
            temp = Path(temp)
            cert, key = temp / "cert.pem", temp / "key.pem"
            gen = run(["openssl", "req", "-x509", "-newkey", "rsa:2048", "-nodes", "-keyout", str(key), "-out", str(cert), "-days", "1", "-subj", "/CN=localhost", "-addext", "subjectAltName=IP:127.0.0.1,DNS:localhost"], 30)
            if gen["exit"] != 0:
                raise SystemExit(f"No se pudo crear el certificado efímero: {gen['stderr']}")

            class Handler(http.server.BaseHTTPRequestHandler):
                def do_GET(self):
                    self.send_response(200)
                    self.end_headers()
                    self.wfile.write(b"NO debe aceptarse este certificado")

                def log_message(self, *_args):
                    pass

            server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler)
            server.socket.settimeout(2)
            context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
            context.load_cert_chain(cert, key)
            server.socket = context.wrap_socket(server.socket, server_side=True)
            thread = threading.Thread(target=server.serve_forever, kwargs={"poll_interval": 0.1}, daemon=True)
            thread.start()
            try:
                source = temp / "untrusted.nv"
                source.write_text(f'importar red; imprimir(red_http_obtener("https://127.0.0.1:{server.server_port}/"));', encoding="utf-8")
                for mode in ["vm", "jit", "c", "rust", "llvm"]:
                    item = {"mode": mode, "case": "certificado_local_no_confiable"}
                    cli = str(args.lumen.resolve())
                    if mode in ["vm", "jit"]:
                        actual = run([cli, "run", "--no-jit" if mode == "vm" else "--jit", "-L", str(ROOT / "stdlib"), str(source)], 20)
                    else:
                        exe = temp / (f"tls_{mode}" + (".exe" if os.name == "nt" else ""))
                        build = run([cli, "build", "--aot", mode, "-L", str(ROOT / "stdlib"), str(source), "-o", str(exe)])
                        item["build"] = build
                        if build["exit"] != 0 or not exe.exists():
                            item["status"] = "NO EJECUTADO" if "E094" in build["stderr"] else "FAIL"
                            results.append(item)
                            continue
                        actual = run([str(exe)], 20)
                    item["actual"] = actual
                    item["status"] = "PASS" if actual["exit"] == 0 and actual["stdout"].startswith("error(HTTP_TRANSPORTE:") else "FAIL"
                    results.append(item)
            finally:
                server.shutdown()
                server.server_close()
                thread.join(timeout=3)
                assert not thread.is_alive()
    report = {"scope": "rechazo de un certificado local no confiable; no prueba HTTPS positivo ni auditoría TLS completa", "results": results}
    (args.out / "resultado.json").write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    for item in results:
        print(item["status"], item["mode"], "TLS local no confiable")
    return 1 if any(item["status"] == "FAIL" for item in results) else 0


if __name__ == "__main__":
    raise SystemExit(main())
