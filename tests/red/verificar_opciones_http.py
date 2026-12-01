#!/usr/bin/env python3
"""Contrato local de opciones HTTP en cinco modos; no requiere red externa."""
import argparse
import gzip
import hashlib
import http.server
import json
import os
from pathlib import Path
import subprocess
import tempfile
import threading
import time

ROOT = Path(__file__).resolve().parents[2]


def run(command, timeout=120):
    started = time.monotonic()
    try:
        p = subprocess.run(command, capture_output=True, text=True, timeout=timeout)
        return dict(exit=p.returncode, stdout=p.stdout, stderr=p.stderr,
                    seconds=time.monotonic() - started)
    except subprocess.TimeoutExpired:
        return dict(exit=None, stdout="", stderr="TIMEOUT", seconds=time.monotonic() - started)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--lumen", required=True, type=Path)
    parser.add_argument("--out", required=True, type=Path)
    args = parser.parse_args()
    args.out.mkdir(parents=True, exist_ok=True)

    class Handler(http.server.BaseHTTPRequestHandler):
        def do_GET(self):
            payload = b"" if self.path == "/empty" else "hé".encode()
            if self.path == "/slow":
                time.sleep(0.3)
            if self.path == "/slowbody":
                self.send_response(200)
                self.send_header("Content-Length", "3")
                self.end_headers()
                time.sleep(0.3)
            else:
                self.send_response(200)
                if self.path == "/gzip":
                    payload = gzip.compress(payload)
                    self.send_header("Content-Encoding", "gzip")
                self.send_header("Content-Length", str(len(payload)))
                self.end_headers()
            try:
                self.wfile.write(payload)
            except (BrokenPipeError, ConnectionResetError):
                pass

        def do_POST(self):
            payload = self.rfile.read(int(self.headers.get("Content-Length", "0")))
            self.send_response(200)
            self.send_header("Content-Length", str(len(payload)))
            self.end_headers()
            self.wfile.write(payload)

        def log_message(self, *_args):
            pass

    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    server.daemon_threads = True
    thread = threading.Thread(target=server.serve_forever, kwargs={"poll_interval": 0.05}, daemon=True)
    thread.start()
    base = f"http://127.0.0.1:{server.server_port}"
    cases = []

    def get(name, path, ms, limit, expected):
        cases.append((name, f'red_http_obtener_con_opciones("{base}{path}", red_opciones_http({ms}, {limit}))', expected))

    get("vacio_limite_cero", "/empty", 1000, 0, "exito()")
    get("no_vacio_limite_cero", "/", 1000, 0, "error(HTTP_LIMITE:")
    get("utf8_bytes_exacto", "/", 1000, 3, "exito(hé)")
    get("utf8_exceso", "/", 1000, 2, "error(HTTP_LIMITE:")
    get("gzip_exacto_descomprimido", "/gzip", 1000, 3, "exito(hé)")
    get("gzip_exceso_descomprimido", "/gzip", 1000, 2, "error(HTTP_LIMITE:")
    get("plazo_cabeceras", "/slow", 20, 3, "error(HTTP_TRANSPORTE:")
    # VM distinguishes body read errors; native reports transport failures.
    get("plazo_cuerpo", "/slowbody", 20, 3, ("error(HTTP_TRANSPORTE:", "error(HTTP_LECTURA:"))
    for ms, limit in [(0, 3), (-1, 3), (300001, 3), (1000, -1), (1000, 16777217)]:
        get(f"opciones_invalidas_{ms}_{limit}", "/", ms, limit, "error(HTTP_OPCIONES:")
    get("maximos", "/", 300000, 16777216, "exito(hé)")
    cases += [
        ("post_es", f'red_http_enviar_con_opciones("{base}/", "hé", red_opciones_http(1000, 3))', "exito(hé)"),
        ("post_en", f'red_http_post_with_options("{base}/", "hé", red_http_options(1000, 2))', "error(HTTP_LIMITE:"),
        ("get_en", f'red_http_get_with_options("{base}/", red_http_options())', "exito(hé)"),
        ("get_anterior", f'red_http_obtener("{base}/")', "exito(hé)"),
        ("post_anterior", f'red_http_enviar("{base}/", "hé")', "exito(hé)"),
    ]
    # Probe internal dispatch directly: the public API is statically typed.
    for index, (ms, limit) in enumerate([("20.0", "3"), ("true", "3"), ('"20"', "3"), ("20", "3.0"), ("20", "false"), ("20", '"3"')]):
        cases.append((f"tipo_estricto_{index}", f'__http_get_configured("{base}/", {ms}, {limit})', "error(HTTP_OPCIONES:"))
    cases.append(("aridad_incorrecta", f'__http_get_configured("{base}/")', "error(HTTP_ARGUMENTOS:"))
    results = []
    try:
        with tempfile.TemporaryDirectory(prefix="lumen_opciones_") as tmp:
            tmp = Path(tmp)
            source = tmp / "opciones.nv"
            source.write_text("importar red;\n" + "\n".join(f"imprimir({expr});" for _, expr, _ in cases) + "\n", encoding="utf-8")
            for mode in ["vm", "jit", "c", "rust", "llvm"]:
                cli = str(args.lumen.resolve())
                build = None
                if mode in ["vm", "jit"]:
                    command = [cli, "run", "--no-jit" if mode == "vm" else "--jit", "-L", str(ROOT / "stdlib"), str(source)]
                else:
                    exe = tmp / (mode + (".exe" if os.name == "nt" else ""))
                    build = run([cli, "build", "--aot", mode, "-L", str(ROOT / "stdlib"), str(source), "-o", str(exe)])
                    if build["exit"] != 0:
                        results.append(dict(mode=mode, case="compilacion", status="FAIL", build=build))
                        continue
                    command = [str(exe)]
                actual = run(command, 15)
                lines = actual["stdout"].splitlines()
                for index, (name, _, expected) in enumerate(cases):
                    line = lines[index] if index < len(lines) else ""
                    passed = actual["exit"] == 0 and not actual["stderr"] and len(lines) == len(cases)
                    passed = passed and (line == expected if isinstance(expected, str) and expected.startswith("exito(") else line.startswith(expected))
                    # Two local 20 ms deadlines must not consume the 300 ms server delays.
                    if name.startswith("plazo_"):
                        passed = passed and actual["seconds"] < 5
                    results.append(dict(mode=mode, case=name, status="PASS" if passed else "FAIL", expected=expected, line=line, actual=actual, build=build))
                    print(results[-1]["status"], mode, name, flush=True)
    finally:
        server.shutdown()
        server.server_close()
        thread.join(3)
    counts = {state: sum(x["status"] == state for x in results) for state in ["PASS", "FAIL", "NO EJECUTADO"]}
    report = dict(scope="26 casos locales por cinco modos; reloj tolerante, no tiempo real ni DNS", counts=counts,
                  binary_sha256=hashlib.sha256(args.lumen.read_bytes()).hexdigest(), results=results)
    (args.out / "resultado.json").write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(counts)
    return 0 if counts["PASS"] == 130 and not counts["FAIL"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
