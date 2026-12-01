# Auditoría técnica transversal — LÚMEN 3.102.18

Corte: **11 de noviembre de 2026**. Punto de partida: **3.102.17**; versión resultante **3.102.18** por corrección dirigida de bytecode. No release certificada, commit, PR ni publicación de binarios. Presentación completa: [README](../../README.md).

## 1. Encargo y criterio de verdad

El encargo pide explicar todo el funcionamiento técnico, lo existente y lo pendiente para una persona que quiere promocionar el proyecto, con auditoría y sin exageraciones. Se cubren transversalmente arquitectura, lenguaje, motores, memoria, biblioteca, red, concurrencia, herramientas, paquetes, integración, seguridad, pruebas, distribución e historial.

**No significa revisión línea por línea de todo el repositorio, verificación formal, pentest independiente ni certificación de todos los programas y plataformas.** Se distingue:

- **S:** observación directa de fuentes/manifests/configuración actuales.
- **E:** ejecución nueva con comando/log y resultado concreto.
- **H:** evidencia histórica declarada como tal y no atribuida a esta pasada.
- **P:** propuesta/objetivo pendiente; no funcionalidad implementada.

El inventario de hashes previo permite identificar modificaciones; esta copia no incluye `.git`. No se han consultado el estado remoto del repositorio, CI, releases públicas, comunidad o adopción.

## 2. Entorno y preservación

Linux x86_64, GCC 14.2, pkg-config/libcurl 8.14.1; toolchain Rust 1.100.0 con rustfmt/Clippy instalada fuera del árbol. Clang no estaba disponible al iniciar la pasada base y se instaló **Clang 19.1.7** durante la auditoría. Por ello **no se atribuye a la pasada inicial cobertura LLVM uniforme**; el cierre y las matrices explícitas posteriores se ejecutan con clang disponible.

Fuentes en `Lumen/`; target, temporales, runners y logs fuera del repositorio. El build es de desarrollo/debug, no benchmark de release. Evidencia externa de trabajo: `/home/user/.cache/auditoria-lumen/`; tras respaldo/limpieza se recupera de Drive según [RESPALDOS.md](RESPALDOS.md), no se promete que esa caché permanezca localmente.

Antes de cambiar fuentes se inventariaron **1.193 archivos**, más hashes SHA-256 por archivo. Subconjunto Rust inventariado: **61 archivos directamente bajo `src/`, 68.893 líneas**; excluye otros niveles, tests, benches y cabeceras. 16 crates. Biblioteca: **43 fuentes .nv = 29 raíz + 14 compiler/**. La inspección inicial confundió su distribución por carpetas; el README y este informe usan el recuento real de paths, no 28/15.

## 3. Mapa de revisión de fuentes

| Área | Anclas de código revisadas | Conclusión de alcance |
|---|---|---|
| Pipeline | manifests de los 16 crates, CLI, lexer/parser/AST, IR/codegen | S: pipeline real; IR orientada a pila, no SSA universal |
| Gramática | parser de tipos/contextos, corpus/runner, informes 3.102.9–17 | S/H: EBNF parcial y fase 1b abierta; no ampliar por inferencia documental |
| Tipado | `lumen-sema/src/sema.rs`, `can_assign`, `Stmt::Return` | S: Numero/TypeVar permisivos; retorno sin contexto de firma; C0 pendiente |
| Módulos | loader y soporte de memoria/transitividad/visibilidad | S: flatten/prefijos, precedencia propia y ambigüedad; no cierre exhaustivo de todo alias/ciclo |
| Bytecode | `lumen-codegen/src/bytecode.rs` | S/E: magic LUMN, versión 7, lectura 6/7; hallazgo y arreglo descritos abajo |
| Runtime | `lumen-vm/src/value.rs`, inicialización/handlers VM, JIT y runtime C | S: enum/Arc/COW; GC nativo separado; JIT umbral 15, no NaN-box universal |
| AOT | `lumen-aot/src/lib.rs`, runtime y enlazado CLI | S: C, objeto Cranelift y LLVM textual; runtime/dependencias, no freestanding |
| API/REPL | implementaciones `lumen-api`, `lumen-repl` | S: fachada textual y detección de import por substring; replay de historia en REPL |
| LSP/doc/fmt | crates correspondientes | S: funciones de editor propias/parciales; doc por líneas; formato por AST no prueba semántica |
| Biblioteca | nombres, cabeceras y funciones de los 43 módulos | S: inventario, no ejecución de cada función; CSV y ORM tienen reservas concretas |
| Red | módulos red/tcp/http_minimo/servidor y contratos/tests | S: no confundir TCP/HTTP real con servidor framework simulado |
| Concurrencia | hilos/concurrencia, handlers y contrato 0009 | S: named callbacks y recursos acotados; no scheduler async completo acreditado |
| Paquetes | `lumen-pkg/src/{lib,operations}.rs`, contrato 0006 | S: SHA-256/SemVer/ustar interno/rollback reales, no limitaciones históricas superadas |
| Separación | legacy README/manifiesto, features, CI/empaquetado | S: wasm excluido; legacy opt-in; FFI oficial aún interna; no sandbox |
| Operación | workflows/scripts, respaldos y guardas | S: CI configurado no es CI remoto ejecutado; backups no son releases |

Las anclas de líneas son susceptibles de cambiar; los paths y funciones se respaldan con hashes. No se pretende haber auditado cada rama de los grandes archivos de VM/AOT.

## 4. Hallazgo corregido: decoder y contadores

### Reproducción roja

`Bytecode::decode` verificaba sólo los ocho bytes magic/versión y leía después `data[pos]...data[pos+3]` sin comprobar que existiera el contador. Con **`LUMN` + versión 6**, exactamente **8 bytes**, la prueba produjo panic `index out of bounds: len is 8 but index is 8`. No se lanzó el test de u32::MAX previo que podía inducir una reserva excesiva.

La reproducción se realizó con un harness `rustc --test` externo que incluía **el archivo productivo original** por path. El comando terminó 101, una prueba fallida, y el log conserva la ubicación del panic. No fue un fallo de compilación presentado como test rojo.

### Cambio productivo

Una función interna `read_count`:

1. Obtiene el campo u32 mediante slice comprobado.
2. Avanza sólo tras disponer de cuatro bytes.
3. Rechaza contadores que no pueden caber en los bytes restantes según tamaño mínimo de entrada.
4. Sólo entonces el contador controla `Vec::with_capacity`.

Se aplica a ocho contadores: strings, enteros, decimales, nombres, funciones (mínimo 16 bytes v6 / 20 v7), parámetros, defaults e instrucciones. No cambia el encoder, magic, opcodes ni CHUNK_VERSION. Mantiene admisión de 6/7; hay rechazo estructural más estricto de chunks incompletos o con contadores imposibles.

### Regresión nueva

Cuatro tests en `crates/lumen-codegen/tests/decoder_limites.rs`:

- Todos los prefijos estrictos de cabecera/chunk vacío para versiones 6/7 devuelven error sin panic; el completo sigue admitido.
- u32::MAX en los seis contadores principales de ambas versiones se rechaza.
- u32::MAX en parámetros/defaults se rechaza.
- Round-trip de chunk v7 con pools, función y cinco formas de default; ninguno de sus prefijos hace panic.

El harness externo pasó **9 tests** (cinco unitarios existentes + cuatro nuevos). No se suman como nueve tests nuevos; **los nuevos son cuatro**. La ejecución Cargo dirigida también aprobó; el resultado definitivo del workspace se registra aparte.

### Límite explícito

No es un verificador integral. Se conserva decodificación tolerante en algunas ramas, retorno de chunks parciales en ciertos casos, opcode desconocido convertido a Nop, sustitución UTF-8 con pérdida y validación semántica/índices/saltos pendiente. No se fija cuota absoluta de memoria ni se prueba cada longitud, plataforma de 32 bits, entrada maliciosa o cantidad de recursos. **Nunca usar este arreglo para anunciar `.nvc` no confiable seguro.**

## 5. Validación nueva: pasada base sin cambios productivos

Runner externo `ejecutar.py`, secuencial, sobre 3.102.17:

| Comando/bloque | Resultado E |
|---|---|
| `cargo test --locked --workspace -j1` | **1.368 PASS, 0 FAIL, 0 ignored** en 64 resúmenes; 667,732 s observados, incluida compilación |
| `tests/gramatica/verificar.py --out ...` | **PASS**, cinco etapas; corpus/EBNF/formatter y contratos del runner |
| `cargo fmt --all -- --check` | **PASS** |
| `cargo clippy --locked --workspace --all-targets -- -D warnings` | **PASS**, exit 0; Cargo emite avisos de dependencias de manifest no usadas |
| `scripts/verificar_separacion.py` | **PASS** |
| unittest `tests/empaquetado` | **5 PASS** |
| unittest higiene | **4 PASS** |
| unittest `tests/torture/test_*.py` | **8 PASS**, oráculos/runner; no la Torture externa completa |
| `cargo build --locked -p lumen-cli -j1` | **PASS** |

Los 1.368 son suma de contadores `test result: ok` del log, no conteo de fixtures/variantes Python ni de cada backend interno. Cero `ignored` **no significa cero omisiones internas**: algunos tests diferenciales son condicionales a compiladores disponibles. Clang se instaló durante esta pasada; no atribuir soporte LLVM completo a esta cifra.

El PASS Clippy de workspace completo **no borra** el resultado histórico de sema aislado: la unificación de features puede compilar un conjunto distinto. Se repite esa configuración aisladamente en el cierre, sin añadir supresiones al proyecto.

## 6. Cierre 3.102.18 y matrices externas

CLI final: `{"version":"3.102.18","legacy":false,"debug":true,"os":"linux","arch":"x86_64"}`.

SHA-256 del ejecutable probado: `7e95d5c8720452edbc65efd151b6c2cb7e55dc449ddb95d1720d60eb24c8ff34`.

### Gates de desarrollo

| Orden/bloque final | Resultado E |
|---|---|
| `cargo test --locked --workspace -j1` | **1.372 PASS, 0 FAIL, 0 ignored**, 65 resúmenes; +4 tests nuevos respecto a la base. 1.004,962 s observados con compilación/clang disponible |
| `cargo fmt --all -- --check` | **PASS**, exit 0 |
| `cargo clippy --locked --workspace --all-targets -- -D warnings` | **PASS**, exit 0; siguen avisos Cargo de dependencias de manifest no usadas |
| `cargo clippy --locked -p lumen-sema --all-targets -- -D warnings` | **BLOQUEO CONOCIDO, exit 101**, 30 errores `dead_code` en `lumen-vm` de esa configuración. No se aplicó `-A dead_code` ni supresión al proyecto |
| Runner gramática | **Cinco etapas PASS**, 31 informes frontend requeridos presentes; 37 unittest Python, corpus 300 (193/107), EBNF 256 y 44 parser-only, formatter estricto 193/193 |
| Separación estándar/legacy | **PASS** |
| Unittest empaquetado / higiene / oráculos Torture | **5 / 4 / 8 PASS**, respectivamente |

Estos son **54 unittest Python** si se suman las cuatro suites (37+5+4+8), no 54 casos de la suite externa completa. El cargo-test de gramática repite un subconjunto de los 1.372 Rust: no se suma de nuevo al total. Los resultados base y final son dos pasadas, no 2.740 tests distintos.

### Matrices de ejecución externas

Todas usan el mismo CLI final, conservan comandos/stdout/stderr/exit y oráculos. Runners y resultados completos en el respaldo de evidencia:

| Directorio de evidencia / script del repositorio | Comprobaciones aprobadas | Alcance real |
|---|---:|---|
| `runtime-base` / `scripts/verificar_base_estable.py` | **55**, 0 FAIL/omitidas | Diez programas × cinco motores + cinco repeticiones del rechazo E093 de frontend |
| `runtime-memoria` / `tests/memoria/verificar_memoria.py` | **105** | 21 casos × VM/JIT/C/Cranelift/LLVM |
| `runtime-memoria-asan` / mismo script `--modes c --sanitize` | **21** | C ASan/UBSan; `detect_leaks=0`, no leak detector |
| `runtime-tcp` / `tests/red/verificar_tcp_opaco.py` | **325** | 65 comprobaciones por motor, cinco motores, loopback; no 325 protocolos o conexiones independientes |
| `runtime-http-servidor` / `tests/red/verificar_http_servidor.py` | **443** | Corpus 87 peticiones por motor + resúmenes stdout y observaciones de GC nativo; cinco motores, no framework/HTTP3 |
| `runtime-confianza-tls` / `tests/red/verificar_confianza_tls.py` | **55** | Once escenarios × cinco motores con PKI local; sin CA, CA correcta/incorrecta, nombre y archivos inválidos |
| `runtime-paquetes` / `tests/herramientas/verificar_paquetes.py` | **17** | Operaciones CLI delimitadas; no registry remoto ni solver transitivo |
| `runtime-fuzz-acotado` / `tests/torture/verificar_fuzz_acotado.py --n 4` | **173** | 108 entradas frontend; cuatro semillas × cinco motores = 20 ejecuciones generadas; nueve cargas × cinco = 45. Semilla inicial 10001, procesos acotados; no fuzzing prolongado |
| `runtime-concurrencia` / `tests/torture/ejecutar.py --bloque concurrencia` | **60 ejecuciones** | Doce programas × cinco motores. La matriz general resultante tiene **11 PASS, 0 FAIL, 39 NO SOPORTADO, 42 NO APLICA y 492 NO EJECUTADO**: no es aprobación de toda Torture |

No se suman estas unidades heterogéneas como un único número comercial de funcionalidades. Los JSON registran hash de CLI (en la base se llama `binary_sha256`), entorno/límites según runner y clasificaciones. La suite TLS puede devolver 0 con omisiones si falta una dependencia: se inspeccionaron sus 55 filas y **todas son PASS**, no se infirió sólo del exit del runner.

Reproducción: cada script anterior acepta `--lumen /ruta/lumen --out /ruta/externa/nueva`; respetar los extras escritos en la tabla. La matriz de memoria usa la pasada `--sanitize` separada; no trasladar su resultado a otros motores o al leak detector. El build y todas estas suites aprobaron salvo el gate Clippy de sema aislado, registrado sin ocultarlo.


### Sondas nuevas de semántica y entrada (caracterización, no aprobación)

Con el CLI 3.102.18 y su hash registrados en los JSON de `sondas/` y `sondas-ampliadas/`:

| Fuente mínima/condición | Observación E |
|---|---|
| `funcion entero f() { retornar "texto"; } imprimir(f());` | `check` exit 0; VM/JIT imprimen `texto`, exit 0: incompatibilidad no diagnosticada |
| Función entero con una variable local y sin retorno; imprimir llamada | `check` exit 0; VM/JIT imprimen `void`, exit 0 |
| `cualquiera x="texto"; entero y=x; imprimir(y);` | `check` exit 0; VM/JIT imprimen `texto`, exit 0: wildcard, no tipado estricto |
| `main` solo / `principal` solo, ambos retornan 7 | En los cinco motores imprime su nombre, exit **0**, no 7 |
| Código superior + main + principal | Cinco motores: `superior` y `main`; no principal, exit 0 |
| Código superior + principal solamente | Cinco motores: imprime sólo `superior`; no invoca principal |
| Código superior + main solamente | Cinco motores: `superior` y `main` |
| Ejemplo sumar del README | Cinco motores: stdout `42\n`, stderr vacío, exit 0 |
| Cabeceras truncadas v6/v7 mediante `disasm` | Error controlado por contador ausente, exit 1, sin panic |

No se cuentan estas aceptaciones erróneas como PASS de tipos. Las sondas iniciales son **35 observaciones** (check/ejecución/disasm); las ampliadas son **14** (incluyen dos repeticiones de disasm). No son 49 nuevos tests mantenidos ni 49 funcionalidades. Los archivos y comandos exactos se conservan en evidencia; no se ejecutan backends nativos para los tres casos de tipos inválidos.

## 7. Carencias confirmadas y clasificación

- **S/H, alta:** análisis de retorno/asignabilidad incompleto; C0 y propuestas D siguen pendientes. Los documentos D contienen propuestas, no cambios realizados por escribirlas.
- **S, alta:** `servidor.nv` no abre transporte para su framework/QUIC. Los métodos `iniciar` sólo actualizan estado/imprimen, el despacho devuelve textos y el handshake WebSocket no sigue RFC 6455. El catálogo `http_router` remite a este prototipo. No se retiró silenciosamente ni se reescribió su API en esta auditoría; se documenta como riesgo.
- **S, alta:** no hay ownership afín/borrow checker completo; `dueno`/`prestado` no otorgan las garantías sugeridas por nombres heredados. Transferencia por diseñar.
- **S, alta:** no hay sandbox de `.nv`/`.nvc`, FFI oficial interna permanece y faltan verificadores/cuotas integrales. El arreglo del decoder no cambia esto.
- **S/H, media-alta:** semántica de main/principal/código superior/exit y diferencias por motor por cerrar.
- **S/H, media:** IDENT/genéricos por contexto, especialización sin llamada con pérdida AST y EBNF no integral.
- **S, media:** REPL reejecuta historial; doc reconoce líneas, no grafo AST; LSP propio/parcial; doctor no prueba plenamente todos los motores.
- **S, media:** CSV simple no RFC 4180 integral; ORM concatena SQL, no garantía de parámetros; GUI Windows no toolkit portable estabilizado.
- **S, media:** paquetes tienen integridad y rollback ordinario pero no autenticidad, solver transitivo, transacción crash-safe o reinstalación universal desde lock.
- **S, media:** referencias de bytecode/arquitectura y comentarios de CI/release obsoletos. Se añadieron avisos explícitos, no se sustituyen resultados antiguos por cifras nuevas.
- **P:** clases/interfaces completas, GUI seleccionada, inferencia/transferencia definitivas, TOML/INI/serialización pública integral y async estructurado no se certifican como entregados.

No se afirma que todos los problemas conocidos de los informes más antiguos sigan presentes: ordenación de consultas, UTF-8 y conversiones tuvieron correcciones posteriores. Se cotejaron contratos posteriores antes de repetir esas acusaciones históricas.

## 8. Qué no se ejecuta ni se promete

No el programa externo original completo de 37 secciones/84 aserciones; no todas las funciones de cada módulo ni todos los ejemplos; no campañas de una hora/GB; no fuzzing prolongado/libFuzzer; no todas las combinaciones Cargo/legacy; no Windows/macOS/cross; no fixpoint completo de autoalojamiento; no benchmark de release ni comparación comercial; no servicios externos reales para estrés o PKI pública; no auditoría completa de CVE/supply chain, pentest o verificación formal.

Los tests de memoria con sanitizadores desactivan el detector de fugas (`detect_leaks=0`) y por ello no prueban ausencia de fugas. La equivalencia observada de stdout/stderr/exit en casos acotados no demuestra toda propiedad interna de GC/JIT.

## 9. Entrega, cambios y trazabilidad

Se entrega README nuevo con 21 áreas, inventario/limitaciones/roadmap; corrección productiva sólo en `bytecode.rs`; cuatro tests; VERSION/Cargo.toml/Cargo.lock 3.102.18; enlaces/advertencias de documentación y entrada de CHANGELOG. No se cambia la gramática, semántica de tipos, stdlib ni runtime de red para ocultar sus limitaciones.

El inventario final contiene **1.195 archivos mantenidos: 12 modificados, dos añadidos y cero eliminados** frente a los 1.193 iniciales. Las dos altas son el test del decoder y este informe. Gramática, corpus, stdlib, sema, VM y AOT productivos permanecen byte a byte intactos. El inventario de diferencias y los manifiestos se conservan con las evidencias. Respaldo de fuentes y evidencia **por separado**, con SHA-256 por miembro, comprobación local de archivo/restauración y lectura remota de tamaño/MD5 antes de limpiar. Los hashes remotos no se presentan como descarga remota de restauración completa. Los respaldos anteriores y las brechas históricas 3.102.14/3.102.10 permanecen.

## 10. Conclusión para promoción

Hay trabajo técnico real y extenso: compilador bilingüe, varios motores, módulos con contratos y pruebas finitas, herramientas e instalación de paquetes. El proyecto todavía no debe venderse como producto cerrado, seguro para terceros, más rápido que otros lenguajes o con todos los protocolos que mencionan sus demos. La promoción útil ahora es **invitar colaboración, revisión y pilotos controlados**, con el README y este informe disponibles, no ocultar los pendientes.
