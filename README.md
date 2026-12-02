# LÚMEN

<p align="center">
  <img src="https://img.shields.io/badge/versi%C3%B3n-3.130.0-green?style=for-the-badge" alt="Versión" />
  <img src="https://img.shields.io/badge/Rust-1.100.1-orange?style=for-the-badge&logo=rust" alt="Rust" />
  <img src="https://img.shields.io/badge/16%20crates-workspace-blue?style=for-the-badge" alt="Crates" />
  <img src="https://img.shields.io/badge/TCP%2FHTTP-nativos-brightgreen?style=for-the-badge" alt="Red" />
  <img src="https://img.shields.io/badge/GPL-3.0-lightgray?style=for-the-badge" alt="License" />
</p>

<h1 align="center">Lenguaje de programación bilingüe español/inglés con VM, JIT y TCP/HTTP nativos</h1>

<p align="center">
  <b>LÚMEN</b> es un lenguaje de programación de alto nivel con sintaxis en español e inglés,
  máquina virtual con JIT (Cranelift), compilación AOT nativa (C / Cranelift / LLVM),
  y <b>20 builtins de red TCP/HTTP</strong> implementados directamente en la VM.
</p>

<p align="center">
  <a href="https://github.com/omarPVP123131/Lumen">🔗 Repositorio</a> ·
  <a href="https://github.com/omarPVP123131/Lumen/tags">🏷️ Releases</a> ·
  <a href="https://github.com/omarPVP123131/Lumen/actions">⚡ CI/CD</a> ·
  <a href="#instalación">🚀 Instalación</a>
</p>

---

## 🎯 ¿Qué es LÚMEN?

LÚMEN v**3.130.0** es un lenguaje de programación diseñado para ser accesible y potente.
Su sintaxis soporta palabras clave en español (<code>funcion</code>, <code>si</code>, <code>mientras</code>,
<code>retornar</code>) con alias completos en inglés (<code>function</code>, <code>if</code>, <code>while</code>,
<code>return</code>). Tú eliges cómo escribir.

Está implementado principalmente en **Rust** (16 crates del workspace) con:
- **VM** de instrucciones de pila con builtins y recursos opacos
- **JIT** con Cranelift (umbral ~15 llamadas, desactivable)
- **AOT** nativo a C, Cranelift (objeto) y LLVM (IR textual)
- **20 builtins de red** TCP/HTTP nativos en la VM
- **95 módulos stdlib** compilando limpio

---

## 📊 Estado del proyecto (v3.130.0)

| Métrica | Valor |
|---------|-------|
| Versión | `3.130.0` (tag `v3.130.0` en GitHub) |
| Crates Rust | 16 |
| Ejemplos verificados | 397 / 397 (0 errores) |
| Módulos stdlib | 95 / 95 compilan limpio |
| Builtins TCP/HTTP | 20 implementados (no son stubs) |
| Tests TDD TCP/HTTP | 5 / 5 pasando |
| Licencia | GPL-3.0 |
| Plataforma | Linux x86_64 demostrado |

---

## 🌐 Red nativa: TCP y HTTP en la VM

LÚMEN incluye **20 builtins de red** implementados en `crates/lumen-vm/src/vm.rs`:

| Grupo | Builtin (español / inglés) | Qué hace |
|-------|---------------------------|----------|
| TCP conectar | `__tcp_abrir` / `__tcp_open` | Abrir conexión TCP (recurso opaco) |
| TCP enviar | `__tcp_enviar_bytes` / `__tcp_send_bytes` | Enviar bytes sobre la conexión |
| TCP recibir | `__tcp_recibir_bytes` / `__tcp_receive_bytes` | Recibir hasta N bytes |
| TCP cerrar | `__tcp_cerrar` / `__tcp_close` | Cerrar conexión (idempotente) |
| TCP escuchar | `__tcp_crear_escucha` / `__tcp_listener_open` | Crear listener (puerto 0 = efímero) |
| TCP puerto local | `__tcp_puerto_local` / `__tcp_listener_port` | Obtener puerto asignado |
| TCP aceptar | `__tcp_aceptar_conexion` / `__tcp_listener_accept` | Aceptar conexión entrante |
| TCP cerrar escucha | `__tcp_cerrar_escucha` / `__tcp_listener_close` | Cerrar listener |
| HTTP leer | `__http_servidor_leer` / `__http_server_read_request` | Leer petición HTTP/1.1 |
| HTTP responder | `__http_servidor_responder` / `__http_server_respond` | Enviar respuesta HTTP |

Los módulos stdlib `tcp.nv` y `http_minimo.nv` proveen wrappers en Lumen sobre estos builtins. Se incluyeron **5 tests TDD** que primero fallaban (stubs) y luego pasaron tras la implementación nativa.

---

## 💻 Ejemplo de código

LÚMEN acepta sintaxis en español e inglés de forma indistinta:

```lumen
// ── Sintaxis en español ──
funcion entero fibonacci(entero n) {
    si (n <= 1) {
        retornar n;
    }
    retornar fibonacci(n - 1) + fibonacci(n - 2);
}

imprimir("Resultado: ", fibonacci(10));
```

```lumen
// ── Sintaxis en inglés ──
function integer fibonacci(integer n) {
    if (n <= 1) {
        return n;
    }
    return fibonacci(n - 1) + fibonacci(n - 2);
}

print("Result: ", fibonacci(10));
```

---

## 🚀 Instalación

No hay paquete en crates.io ni Homebrew todavía. Construye desde el repositorio:

```bash
git clone git@github.com:omarPVP123131/Lumen.git
cd Lumen
cargo build --locked -p lumen-cli -j1
./target/debug/lumen --version
./target/debug/lumen run --no-jit examples/hello.nv
```

**Requisitos:** Rust 1.100.1+, toolchain C (GCC/CC para AOT C), pkg-config y libcurl >= 7.85 (para HTTP nativo), Python 3 (verificadores del repositorio).

> **Nota CLI:** `lumen build programa.nv` genera `programa.nvc` junto al source (no acepta `-o`).

---

## 🏗️ Arquitectura

```
Fuente .nv → Lexer → Parser → Sema → IR → Codegen → VM/JIT → AOT (C / Cranelift / LLVM)
```

| Capa | Responsabilidad |
|------|----------------|
| `lumen-lexer` | Tokenización, palabras clave, spans |
| `lumen-parser` | AST, parser recursivo, diagnósticos |
| `lumen-sema` | Símbolos, tipos, builtins, loader |
| `lumen-ir` | Instrucciones de pila, ámbitos |
| `lumen-codegen` | Bytecode .nvc, encoder/decoder |
| `lumen-vm` | Intérprete, builtins, recursos opacos |
| `lumen-aot` | Generadores C, Cranelift, LLVM IR |

---

## 🧪 Calidad y pruebas

- **397/397** ejemplos pasan `lumen check` (0 errores)
- **95/95** módulos stdlib compilan limpio
- **5/5** tests TDD TCP/HTTP pasando
- Tag release `v3.130.0` creado en GitHub

---

## 📎 Enlaces

- [Repositorio en GitHub](https://github.com/omarPVP123131/Lumen)
- [Releases y tags](https://github.com/omarPVP123131/Lumen/tags)
- [CI/CD (GitHub Actions)](https://github.com/omarPVP123131/Lumen/actions)
- [Reportar problemas](https://github.com/omarPVP123131/Lumen/issues)

> **Nota:** Existe otro proyecto distinto llamado **Lumen** (`fzlzjerry/lumen`) en GitHub. Este es el proyecto **omarPVP123131/Lumen**, versión 3.130.0, con sintaxis en español/inglés y soporte nativo de red TCP/HTTP.

---

<p align="center">
  LÚMEN v3.130.0 · Omar Palomares Velasco · Licencia GPL-3.0
</p>
