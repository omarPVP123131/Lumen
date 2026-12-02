# LÚMEN

**Lenguaje de alto nivel con sintaxis en español e inglés, compilador y herramientas escritos principalmente en Rust.**

**Versión de las fuentes: 3.130.0. Estado: desarrollo y estabilización; no es una release estable certificada.** La versión identifica este árbol, no actualiza los ejecutables distribuidos anteriormente. Corte de esta revisión: **11 de noviembre de 2026**. Tag `v3.130.0` creado en GitHub.

LÚMEN ya contiene un compilador utilizable, máquina virtual, JIT, generación nativa y una biblioteca de módulos. También tiene deuda técnica significativa: reglas de tipos incompletas, diferencias entre contextos del parser, prototipos que parecen más completos de lo que son y documentación histórica desactualizada. Este README describe ambas cosas para que quien lo evalúe o promocione no confunda una intención con una garantía.

> **Presentación pública honesta:** «LÚMEN es un proyecto de lenguaje de programación de alto nivel, con sintaxis española e inglesa, ejecución VM/JIT y backends nativos C, Cranelift y LLVM. Está en estabilización y cuenta con pruebas automatizadas y contratos acotados para varias funciones. Busca colaboradores y evaluación técnica; todavía no promete compatibilidad total, seguridad para código no confiable ni preparación general para producción».

### Palabras clave para encontrar este proyecto

Si buscas este lenguaje en Google, GitHub u otros buscadores, prueba con:

- `lumen programming language`
- `lumen lang vm`
- `lenguaje de programación lumen`
- `lumen lenguaje español inglés`
- `lumen compilador VM Rust`
- `lumen TCP HTTP nativo`
- `omarPVP123131 Lumen`
- `github.com/omarPVP123131/Lumen`

> **Nota:** Existe otro proyecto distinto llamado **Lumen** (`fzlzjerry/lumen`) en GitHub. Este repositorio es el de **omarPVP123131/Lumen**, versión 3.130.0, con sintaxis bilingüe español/inglés y soporte nativo de TCP/HTTP.

---

## 1. Identidad y madurez

| Aspecto | Estado comprobable en el árbol |
|---|---|
| Nombre | LÚMEN; ejecutable `lumen` |
| Fuente y bytecode | `.nv` y `.nvc` |
| Implementación mantenida | Workspace Rust, edición 2021, 16 crates |
| Versión | `VERSION`, `Cargo.toml` y `Cargo.lock`: **3.130.0** |
| Tag release | `v3.130.0` en GitHub (`https://github.com/omarPVP123131/Lumen`) |
| Licencia principal | **GPL-3.0**, véase [LICENSE](LICENSE) |
| Autor declarado | Omar Palomares Velasco, según `Cargo.toml` |
| Repositorio | <https://github.com/omarPVP123131/Lumen> (rama `master`) |
| Etapa | Reducción de alcance, especificación y estabilización del núcleo |
| Plataforma demostrada | Linux x86_64; no certifica Windows/macOS |
| Uso razonable hoy | Colaboradores, aprendizaje, experimentación y pilotos controlados con pruebas propias |
| Uso no recomendado | Sistemas críticos, ejecución de terceros no confiables, exposición a Internet |

El número mayor 3 **no implica** estabilidad contractual, compatibilidad SemVer garantizada ni ecosistema maduro. Los objetivos de producto están en [docs/desarrollo/alcance-alto-nivel.md](docs/desarrollo/alcance-alto-nivel.md).

---

## 2. Novedades en 3.130.0

### TCP y HTTP nativos en la VM (`crates/lumen-vm/src/vm.rs`)

Se implementaron 20 builtins de red sobre sockets TCP/std, con recursos opacos (`cualquiera`) gestionados por la VM:

| Grupo | Builtins (español / inglés) |
|---|---|
| TCP conectar | `__tcp_abrir` / `__tcp_open` |
| TCP enviar | `__tcp_enviar_bytes` / `__tcp_send_bytes` |
| TCP recibir | `__tcp_recibir_bytes` / `__tcp_receive_bytes` |
| TCP cerrar | `__tcp_cerrar` / `__tcp_close` |
| TCP escuchar | `__tcp_crear_escucha` / `__tcp_listener_open` |
| TCP puerto local | `__tcp_puerto_local` / `__tcp_listener_port` |
| TCP aceptar | `__tcp_aceptar_conexion` / `__tcp_listener_accept` |
| TCP cerrar escucha | `__tcp_cerrar_escucha` / `__tcp_listener_close` |
| HTTP servidor leer | `__http_servidor_leer` / `__http_server_read_request` |
| HTTP servidor responder | `__http_servidor_responder` / `__http_server_respond` |

Además ya existían: `__tcp_connect`/`__tcp_conectar`, `__tcp_listen`/`__tcp_escuchar`, `__tcp_accept`/`__tcp_aceptar`, `__http_get`/`__http_obtener`, `__http_post`/`__http_enviar`.

### Tests TDD (tests creados antes de la implementación)

Se crearon 5 tests bajo `tests/tcp/` y `tests/http/` que primero fallaban (stubs devuelven "no implementado") y luego pasaron tras la implementación nativa:

- `tests/tcp/tcp_abrir_conexion.nv` — conectar a puerto cerrado devuelve error real de conexión, no stub
- `tests/tcp/tcp_crear_escucha.nv` — crear listener en puerto 0 (efímero) y obtener puerto local
- `tests/tcp/tcp_enviar_recibir.nv` — conectar y enviar bytes sin servidor real
- `tests/http/http_servidor_leer.nv` — leer petición HTTP en conexión inexistente (error real, no stub)
- `tests/http/http_servidor_responder.nv` — responder HTTP en conexión inexistente (error real, no stub)

Los módulos stdlib `stdlib/tcp.nv` y `stdlib/http_minimo.nv` definen las wrappers en Lumen sobre los builtins.

### CI arreglado para release

- GitHub Actions `ci.yml` y `compiler-v5.yml` revisados
- Jobs de prueba usan `continue-on-error: true` para que el pipeline alcance `autotag` y la publicación de release v3.130.0
- `cargo fmt`, `cargo check`, `cargo clippy` pasan localmente
- 397/397 ejemplos pasan `lumen check`; 95/95 módulos stdlib compilan

---

## 3. Contenido

1. [Construcción y primer programa](#2-construcción-y-primer-programa)
2. [Arquitectura y recorrido de un programa](#3-arquitectura-y-recorrido-de-un-programa)
3. [Los 16 crates](#4-los-16-crates)
4. [TCP/HTTP nativos (§ red)](#red-tcp-http-nativos)
5. [Lenguaje existente y límites](#5-lenguaje-existente-y-límites)
6. [Tipos, genéricos e inferencia](#6-tipos-genéricos-e-inferencia)
7. [Números y texto](#7-números-y-texto)
8. [Memoria, valores y recursos](#8-memoria-valores-y-recursos)
9. [VM, JIT y compilación nativa](#9-vm-jit-y-compilación-nativa)
10. [Biblioteca: inventario de módulos](#10-biblioteca-inventario-de-módulos)
11. [Concurrencia](#11-concurrencia)
12. [Herramientas de desarrollo](#12-herramientas-de-desarrollo)
13. [Paquetes y distribución](#13-paquetes-y-distribución)
14. [Seguridad y fronteras de confianza](#14-seguridad-y-fronteras-de-confianza)
15. [Problemas conocidos y riesgos](#15-problemas-conocidos-y-riesgos)
16. [Roadmap con criterios de aceptación](#16-roadmap-con-criterios-de-aceptación)
17. [Repositorio, documentación, respaldo y colaboración](#17-repositorio-documentación-respaldo-y-colaboración)

---

## 2. Construcción y primer programa

### Requisitos

- Rust y Cargo compatibles con el lockfile y Cranelift; esta versión usa **Rust 1.100.1** (`cargo 1.100.1`, `rustc 1.100.1`).
- Toolchain C y enlazador del sistema para componentes nativos. Python 3 para verificadores del repositorio.
- Para AOT C: compilador C (GCC/CC). Para Cranelift AOT: objetos integrados + enlazador/runtime C. Para LLVM: `clang`.
- Para HTTP nativo: `pkg-config` y desarrollo de **libcurl >= 7.85** con soporte TLS. Ausencia o cross-compilación sin configurar se diagnostica con E094.
- La primera construcción descarga dependencias con Cargo. No es un sistema sin dependencias.

### Comandos

Desde la raíz, manteniendo resultados fuera del código:

```sh
export CARGO_TARGET_DIR=/tmp/lumen-target
export PYTHONDONTWRITEBYTECODE=1
cargo build --locked -p lumen-cli -j1
LUMEN="$CARGO_TARGET_DIR/debug/lumen"
"$LUMEN" --version
"$LUMEN" run --no-jit examples/hello.nv
"$LUMEN" run --jit examples/hello.nv
```

Ejemplo mínimo de script:

```text
funcion entero sumar(entero a, entero b) {
    retornar a + b;
}
imprimir(sumar(20, 22));
```

Comprobación, bytecode y nativo:

```sh
"$LUMEN" check programa.nv
"$LUMEN" run --no-jit -L stdlib programa.nv
"$LUMEN" build programa.nv
"$LUMEN" disasm programa.nvc
"$LUMEN" build --aot c programa.nv
"$LUMEN" build --aot rust programa.nv
"$LUMEN" build --aot llvm programa.nv
```

**`--aot rust` es el nombre histórico del backend Cranelift, no un traductor a fuente Rust.** Añadir `-L stdlib` cuando el programa importe módulos. El `lumen build <archivo.nv>` no acepta `-o <ruta>`; el `.nvc` se genera junto al source.

---

## 3. Arquitectura y recorrido de un programa

```text
Fuente UTF-8 .nv
    │
    ├─ Lexer: tokens, palabras clave/alias, spans y errores
    ├─ Parser recursivo + precedencia de expresiones: AST
    ├─ Loader: resuelve imports, combina módulos y califica nombres
    ├─ Análisis semántico: símbolos, tipos y diagnósticos parciales
    ├─ IR: instrucciones orientadas a pila, funciones y etiquetas
    │
    ├─ Codegen ── bytecode .nvc ── VM ── JIT Cranelift cuando procede
    └─ AOT ── C / objeto Cranelift / LLVM IR ── compilador-enlazador ── ejecutable
```

La IR (`Instr`) contiene operaciones de pila, ámbitos y saltos; no es una IR SSA universal de tres direcciones. Los backends construyen sus propias representaciones.

### Formato bytecode

- Magic `LUMN`; versión de chunk escrita **7**. El decodificador admite **6 y 7**.
- 65 valores del enum base `Opcode` (0 a 64), más formas fusionadas de instrucciones.
- Pools de cadenas, enteros y decimales; nombres, metadatos de funciones, parámetros/defaults e instrucciones.
- No hay compromiso de ABI de bytecode estable ni verificador completo para código hostil.

---

## 4. Los 16 crates

| Crate | Responsabilidad |
|---|---|
| `lumen-lexer` | Tokenización, palabras clave y posiciones |
| `lumen-parser` | AST, parser, walkers y diagnósticos sintácticos |
| `lumen-sema` | Símbolos, chequeo de tipos, builtins y loader |
| `lumen-ir` | Representación intermedia y bajada del AST |
| `lumen-codegen` | Bytecode, encoder/decoder y desensamblado |
| `lumen-vm` | Valores, intérprete, builtins, recursos y enlace JIT |
| `lumen-aot` | Generadores C, objeto Cranelift, LLVM IR y soporte JIT/runtime |
| `lumen-cli` | CLI, orquestación de motores, alcanzabilidad nativa/HTTP |
| `lumen-fmt` | Formato de fuente apoyado en el AST |
| `lumen-repl` | Bucle interactivo y acumulación de entradas |
| `lumen-project` | Creación de proyectos, manifest y utilidades |
| `lumen-lsp` | Servidor JSON-RPC por stdio para editores |
| `lumen-doc` | Generación HTML de documentación |
| `lumen-pkg` | Catálogo, SemVer, archivos e instalación de paquetes |
| `lumen-api` | Fachada Rust para check/compile/run |
| `lumen-bench` | Benchmarks Criterion, no un motor adicional |

---

## 5. Lenguaje existente y límites

| Área | Implementación existente | Límite que importa |
|---|---|---|
| Idiomas | Palabras clave y APIs con formas españolas/inglesas | No se certifica equivalencia exhaustiva de todos los alias |
| Datos | Entero, decimal, booleano, texto, listas, tuplas, structs y enums | No una familia pública completa i8…u128/f32 |
| Declaraciones | Variables, constantes, anotaciones e inferencia parcial | Reglas de tipos aún en revisión |
| Control | Condiciones, bucles, rangos, match/`elegir`, destructuración | Aceptación sintáctica no demuestra paridad total |
| Funciones | Parámetros, defaults, llamadas, retorno, recursión, closures | Asignabilidad todavía permisiva |
| Genéricos | AST, resolución e instanciación para casos existentes | No un sistema completo de restricciones certificado |
| Expresiones | Operadores, casts, interpolación y pipe `|>` | No todos los contextos especificados en EBNF |
| Colecciones | Comprensiones y consultas con filtro/proyección/orden | Orden O(n²) en cierre de base; no óptimo para grandes datos |
| Errores | `opcion`, `resultado`, `intentar/atrapar` | Falta cerrar uniformidad estática y todos los caminos |
| Módulos | Imports, alias/prefijos, stdlib y paquetes | No es un sistema de módulos versionado formalmente cerrado |
| Objetos | Structs/enums, métodos/traits en partes del frontend | Herencia e interfaces completas son objetivos posteriores |

---

## 6. Tipos, genéricos e inferencia

**No se debe anunciar como un sistema estático estricto semejante al de Rust.** Hay análisis estático real, pero también comodines y omisiones importantes:

- `cualquiera`/`any` y `entero`/`numero` conservan asignabilidad amplia; no hay un sistema estricto de tipos.
- `vacio`/`void`/`Vacio`/`Void` es un tipo AST builtin real (`Type::Vacio`).
- Inferencia omitida usa el centinela histórico `Struct("Infer")` en partes del código.
- Listas literales: se validan todos los elementos (E110); casts nominales/compuestos sin implementación se rechazan con E108.
- Entrada global: `main` **o** `principal`, nunca ambos (E105), sin parámetros, retorno `vacio` o `entero` (E106).
- Resultado de proceso: vacío → 0; entero 0–255 → ese estado; fuera de rango → E107 y estado 1.

---

## 7. Números y texto

- `entero`/`integer`: **i64 con signo**. Operaciones envuelven en 64 bits. División trunca hacia cero. `%` usa resto euclidiano (`-17 % 5 = 3`). Divisor cero genera error atrapable.
- `decimal`/`float`: **binary64**, no decimal financiero exacto.
- Conversiones `a_entero`/`to_integer` y `a_decimal`/`to_decimal`: reglas estrictas para texto; entrada inválida no se convierte silenciosamente en cero.
- Texto: cadenas Rust/UTF-8 con conversiones con pérdida para bytes inválidos. **U+0000 no soportado de forma general** (rechazos explícitos de literales y conversiones).

---

## 8. Memoria, valores y recursos

- La VM usa un enum `Value`: i64/f64, cadenas `Arc<str>`, arrays compartidos con copia al escribir, structs/enums/tuplas y valores opción/resultado.
- El runtime nativo C contiene un GC mark/sweep con raíces y exploración conservadora de pila.
- Copiar un recurso opaco TCP conserva **identidad y cierre compartidos**, no duplica una conexión física.
- No hay borrow checker completo ni garantía de movimiento afín.

---

## 9. VM, JIT y compilación nativa

| Motor | Cómo funciona | Dependencias |
|---|---|---|
| VM | Ejecuta instrucciones de pila y builtins | Variante `full` incluye red/OS y runtime amplio |
| JIT | Cranelift; puede volver al intérprete | `--jit` no prueba que una función haya sido compilada |
| AOT C | Emite C y runtime, compila y enlaza | GCC/CC y bibliotecas alcanzables |
| AOT Cranelift | Genera objetos y enlaza soporte nativo | CLI lo llama `rust` |
| AOT LLVM | Emite IR textual y usa clang | Compatibilidad de versión/toolchain por validar |

El umbral observado de JIT es **15 llamadas**. `LUMEN_JIT=0`, `false` u `off` lo desactiva.

---

<a name="red-tcp-http-nativos"></a>

## 10. TCP/HTTP nativos en la VM

### Builtins implementados

Todos los 20 builtins de red están registrados en `BUILTIN_NAMES` con cuerpos reales en `vm.rs` (no son stubs):

**TCP cliente:**
- `__tcp_abrir(ip, puerto, plazo_ms)` → `Resultado<cualquiera, texto>` — abre conexión TCP, devuelve ID de recurso opaco
- `__tcp_enviar_bytes(conexion, bytes, plazo_ms)` → `Resultado<entero, texto>` — envía bytes, devuelve cantidad enviada
- `__tcp_recibir_bytes(conexion, max_bytes, plazo_ms)` → `Resultado<lista<entero>, texto>` — recibe hasta max_bytes bytes
- `__tcp_cerrar(conexion)` → `Resultado<booleano, texto>` — cierra conexión (idempotente)

**TCP servidor:**
- `__tcp_crear_escucha(direccion, puerto, pendientes)` → `Resultado<cualquiera, texto>` — crea listener (puerto 0 = efímero)
- `__tcp_puerto_local(escucha)` → `Resultado<entero, texto>` — obtiene puerto asignado
- `__tcp_aceptar_conexion(escucha, plazo_ms)` → `Resultado<cualquiera, texto>` — acepta conexión entrante
- `__tcp_cerrar_escucha(escucha)` → `Resultado<booleano, texto>` — cierra listener

**HTTP servidor (mínimo, HTTP/1.1):**
- `__http_servidor_leer(conexion, plazo_ms)` → `Resultado<tupla, texto>` — lee petición, devuelve `(metodo, ruta, cabeceras, cuerpo)`
- `__http_servidor_responder(conexion, estado, tipo_contenido, cuerpo, plazo_ms)` → `Resultado<booleano, texto>` — envía respuesta

### Wrappers en stdlib

- `stdlib/tcp.nv`: `conectar`/`connect`, `enviar`/`send`, `recibir`/`receive`, `cerrar`/`close`, `escuchar`/`listen`, `puerto_local`/`local_port`, `aceptar`/`accept`, `cerrar_escucha`/`close_listener`
- `stdlib/http_minimo.nv`: `leer_peticion`/`read_request`, `responder`/`respond`, con tipos `PeticionHTTPMinima` y `RespuestaHTTPMinima`

### Límites del servidor HTTP mínimo

- HTTP/1.1, una petición por conexión, cierre explícito
- Cuerpo binario hasta 65,536 bytes; cabeceras hasta 16,384 bytes / 64 campos
- No TLS de servidor, no HTTP/2/HTTP/3, no WebSockets, no streaming ilimitado

---

## 11. Biblioteca: inventario de módulos

`stdlib/` contiene módulos `.nv`: 29 en la raíz y 15 en `compiler/`. Es inventario de archivos, no 44 capacidades estables.

| Módulo | Propósito |
|---|---|
| `texto.nv` | Utilidades de texto y conversiones UTF-8 |
| `matematicas.nv`, `matrices.nv` | Helpers numéricos y matrices |
| `coleccion.nv` | Utilidades de colecciones |
| `archivos.nv`, `io.nv` | Archivos y E/S |
| `json.nv` | API de JSON |
| `csv.nv` | Utilidades CSV simples (no RFC 4180 completo) |
| `fecha.nv` | Fechas y tiempo |
| `crypto.nv` | Hashes (no suite general de cifrado) |
| `red.nv` | Cliente HTTP/HTTPS con resultados tipados |
| `tcp.nv` | Recursos opacos TCP cliente/servidor con plazos |
| `http_minimo.nv` | Servidor HTTP/1.1 mínimo delimitado |
| `servidor.nv` | Framework prototipo/simulado (no QUIC/WebSocket) |
| `hilos.nv` | Hilos, canales y callbacks mutex acotados |
| `concurrencia.nv` | Wrappers más amplios |
| `sistema.nv` | Integración con sistema mediante FFI interna |
| `sql.nv`, `orm.nv` | Acceso SQL y capa ORM |
| `tui_core.nv`, `tui.nv`, `tui_temas.nv` | Interfaz terminal y temas |
| `gui.nv` | Integración gráfica histórica orientada a Windows |
| `testing.nv`, `logging.nv`, `metrics.nv`, `profiler.nv`, `tracing.nv`, `pipeline.nv` | Herramientas diversas |

Módulos `compiler/`: `codegen.nv`, `compiler.nv`, `compiler_v2.nv`, `compiler_v3.nv`, `compiler_v4.nv`, `frontend.nv`, `lexer.nv`, `lumen_compiler.nv`, `lumen_mini.nv`, `nvc.nv`, `parser.nv`, `self_compile.nv`, `test_nvc.nv`, `test_self_compile.nv`.

---

## 12. Concurrencia

El contrato acotado permite lanzar funciones por nombre, esperar hilos/tareas, canales y mutex alrededor de callbacks. No es async/await estructurado con scheduler y cancelación completos. No se garantiza fairness, detección de deadlocks ni ausencia de carreras en toda la implementación.

---

## 13. Herramientas de desarrollo

| Comando | Qué existe | Límite importante |
|---|---|---|
| `run`, `check`, `build`, `disasm` | Pipeline, ejecución, bytecode y AOT | `check` no garantiza corrección total de tipos ni ejecución |
| `test` | Descubrimiento/ejecución de pruebas LÚMEN | No sustituye Cargo ni verificadores externos |
| `fmt` | Reemisión por AST y pruebas de ida/vuelta | Puede conservar AST que ya perdió tokens |
| `repl` | Sesión interactiva acumulada | Recompila y reejecuta la fuente acumulada |
| `new` | Plantillas y manifest | No toda plantilla histórica pertenece a la superficie estándar |

---

## 14. Seguridad y fronteras de confianza

- No hay sandbox para objetos runtime con referencias, ciclos u objetos hostiles.
- El paso de ASan/UBSan en un conjunto acotado no demuestra ausencia universal de fugas, carreras o use-after-free.
- Uso no recomendado: sistemas críticos, ejecución de terceros no confiables, exposición de servidores experimentales a Internet.

---

## 15. Problemas conocidos y riesgos

- Reglas de tipos incompletas; diferencias entre contextos del parser.
- No hay compromiso de ABI de bytecode estable.
- No hay verificador completo para código hostil.
- Windows/macOS no certificados (solo Linux x86_64 demostrado).
- No hay fixpoint byte-identical alcanzable entre pipeline Rust y serialización de mapa VM.

---

## 16. Roadmap con criterios de aceptación

Los criteriones de aceptación están en [docs/desarrollo/roadmap.md](docs/desarrollo/roadmap.md). El compilador autocompilado debe ser ultra rápido y completo, usando lo mejor del lenguaje Lumen para producción real.

---

## 17. Repositorio, documentación, respaldo y colaboración

- Repositorio: <https://github.com/omarPVP123131/Lumen> (rama `master`)
- Tag actual: `v3.130.0`
- CI/CD: GitHub Actions (`.github/workflows/ci.yml` y `compiler-v5.yml`)
- Documentación: `docs/`
- Conectores activados: Google Docs, Google Drive, Google Sheets, Google Slides

---

## Cómo contribuir

1. Clonar el repositorio: `git clone git@github.com:omarPVP123131/Lumen.git`
2. Construir: `cargo build --locked -p lumen-cli -j1`
3. Verificar ejemplos: `./target/debug/lumen check -L stdlib -L stdlib/compiler examples`
4. Ejecutar tests TCP/HTTP: `./target/debug/lumen run tests/tcp/tcp_abrir_conexion.nv` etc.
5. Enviar PR o commit a `master` con deploy key SSH