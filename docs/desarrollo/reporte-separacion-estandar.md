# Separación de la superficie estándar — continuación verificada

**Informe histórico de la etapa de separación. No publicado.**

> Los dos hallazgos abiertos de este informe se trataron después; véase `reporte-cierre-helpers-rutas.md` para el estado y las evidencias posteriores. Las cifras y FAIL de esta etapa se conservan como historial. Se mantiene VERSION 3.100.0. Este informe continúa el de [estabilización base](reporte-estabilizacion-base.md), sin sustituir ni inflar sus evidencias.

## 1. Resultados de esta ronda

| Comprobación | Resultado observado |
|---|---|
| Workspace estándar, `cargo test --workspace -j1` | **1214 PASS, 0 FAIL, 0 ignored** |
| Ocho regresiones de base × VM/modo JIT/C/Cranelift/LLVM | **40 PASS, 0 FAIL, 0 NO EJECUTADO** |
| Formato y Clippy estándar/all-targets | **PASS**; permanecen advertencias Cargo de dependencias no utilizadas |
| Clippy CLI/VM con legacy, all-targets | **PASS**; misma advertencia de dependencia histórica |
| Tests históricos de VM activados explícitamente | **17 PASS**: cinco comptime, JWT/AES y diez casos FFI trasladados |
| Evaluación asm/C/Rust no implementada, con CLI legacy, cinco modos | **5 PASS**: lanza error atrapable, nunca devuelve un éxito cero simulado |
| Workspace navegador retirado | **PASS de `cargo check` host**, mediante su manifiesto explícito |
| Verificación estática de separación | **PASS**: 16 miembros estándar; navegador fuera del workspace/CI; scripts y ejemplos FFI históricos separados |
| Tests Python del empaquetador | **4 PASS** |
| Empaquetador contra un CLI legacy real | **PASS**: rechazo sin crear paquete |
| Paquete QA debug extraído fuera del repo | **PASS de contenido, checksums y permisos**; hello en cinco modos, stdlib y carga de módulo oficial |
| Auditoría adicional: `sistema_path_unir` en Linux | **FAIL**: usa separador Windows |
| Auditoría adicional: acceso a helper nativo interno | **FAIL de visibilidad**: `check` lo acepta; **no se ejecutó** el programa peligroso |
| GitHub Actions Windows/macOS y navegador/WASI real | **NO EJECUTADO** en este entorno |
| Suite externa de 37 secciones/84 aserciones | **NO EJECUTADO** |

Los 1214 tests no son necesariamente los mismos casos de la ronda anterior: diez pruebas de API FFI histórica pasaron a legacy y se añadieron diez pruebas de frontera/CLI. No se borraron los tests históricos para aparentar un resultado verde. Los casos nuevos de auditoría fallida están separados de la suite existente y no se presentan como aprobados.

El test histórico AES admite la falta de bcrypt.dll como resultado; no demuestra cifrado operativo en Linux.

## 2. Navegador/playground: retirado del recorrido estándar

Se movieron a `legacy/`:

- `crates/lumen-wasm` → `legacy/targets/lumen-wasm`, con workspace independiente, dependencias reubicadas y lockfile propio.
- Servidor CLI y guía de WASM → `legacy/compiler/playground.rs`, solo con feature legacy.
- Scripts de generación de catálogo/CodeMirror y pruebas de navegador → `legacy/scripts/`.
- CI/CD anterior completo → `legacy/ci/ci-anterior.yml`, fuera de la carpeta de workflows activos.

El workspace principal ya no incluye lumen-wasm. La ayuda y ruta de aprendizaje estándar no anuncian navegador, juegos, gráficos o IA como capacidades disponibles. `serve`, `playground`, `wasm` y bindgen arbitrario fallan explícitamente en el CLI estándar. El CLI legacy se identifica mediante `--build-info`, la ayuda y los mensajes del destino retirado.

El nuevo CI estándar configura formato, Clippy, separación, tests Linux, regresiones en cinco modos y tests de Windows/macOS. No crea etiquetas/releases ni empaqueta navegador. **Se validó su YAML y se ejecutaron localmente los comandos Linux descritos; no se afirma haber ejecutado GitHub Actions ni las plataformas remotas.**

El servidor histórico ejecuta código recibido sin sandbox. No se debe exponer a redes no confiables. No se puso en marcha durante las pruebas.

## 3. FFI: acceso directo bloqueado; encapsulación todavía incompleta

El parser estándar rechaza identificadores `__ffi_*` con E092, incluidos alias, declaraciones y referencias anidadas. No confunde comentarios o strings con operaciones.

El loader solo permite esos intrínsecos al importar las implementaciones de `sistema`, SQL, TUI core y GUI cuyo nombre **y contenido completo** coincidan con los incluidos en el compilador. Un nombre de archivo, directorio stdlib o `-L` no concede ese permiso. El programa principal tampoco hereda permisos de un import anterior.

La caché verifica contenido y modo, además de ruta, y está limitada a 128 entradas; ya no confía solo en mtime ni mezcla AST privilegiado/no privilegiado.

Se preservaron ejemplos FFI históricos, su VM alternativa y tests bajo legacy. Los stubs asm/C/Rust que devolvían cero sin ejecutar nada fueron reemplazados por errores explícitos, tanto en VM como en los runtimes usados por AOT; los fragmentos anteriores permanecen como evidencia histórica no compilada.

**No se declara cerrada toda la frontera:** el loader todavía exporta helpers internos, por ejemplo `tui_core__leer_dword`, que recibe una dirección numérica. Un programa público puede nombrarlo y `check` lo acepta. La comprobación se hizo **sin ejecutar ni leer esa dirección**. Rechazar la FFI directa no basta para prohibir toda vía indirecta a memoria cruda.

Próximo cierre prioritario: visibilidad privada y procedencia de símbolos en módulos nativos, sin romper los accesos internos legítimos entre TUI y su core; después, recursos/handles opacos tipados en vez de enteros arbitrarios. No resolverlo mediante una lista ad hoc de nombres prohibidos.

Véase [frontera de módulos nativos](frontera-modulos-nativos.md). Tampoco se trata el bytecode `.nvc` externo como seguro ni se proporciona una sandbox para él.

## 4. Herramientas y empaquetado

- `bench` ahora sale con error si falla el calentamiento o una iteración. La regresión de división por cero comprueba que no anuncia éxito.
- El hilo principal del CLI ya no ignora un panic: devuelve salida no cero.
- `--build-info` informa versión, legacy, perfil debug, sistema y arquitectura en JSON. No afirma cobertura JIT ni funciones disponibles por plataforma.
- El empaquetador estándar usa un conjunto explícito de fuentes/documentos, genera manifiesto SHA-256 y checksum del tar, preserva permiso ejecutable y excluye legacy, web, WASM, cachés y compilados de pruebas.
- Rechaza un binario con legacy y exige release salvo `--permitir-debug`, destinado únicamente a QA. Esa opción no cambia la etiqueta del perfil.

Se construyó un **paquete temporal QA debug**, no una entrega release. Se extrajo en caché fuera del repo, se verificaron los hashes y se ejecutó desde allí. No se copió a entregas ni se subió a Drive.

### Hallazgo adicional de rutas

La prueba de `sistema_path_unir("a", "b")` produjo `a\\b` en Linux, cuando se esperaba `a/b`. El oráculo **no se cambió para aceptar el resultado**. Se preservó el caso en `fuzz/pendientes/sistema_path_unir.nv`.

La carga del módulo oficial se comprobó adicionalmente con una operación independiente de extracción de extensión que sí pasó. Ese PASS no sustituye ni oculta el FAIL de unión de rutas. Falta delimitar y corregir el contrato de rutas, incluyendo vacíos, rutas absolutas y diferencias de plataforma.

El [plan de cierre de red y herramientas](plan-cierre-red-herramientas.md) registra otros problemas concretos: cliente HTTP con lectura de cuerpo silenciosa, wrappers TCP que descartan conexiones y áreas de herramientas que requieren pruebas negativas. No se certifican esas APIs por estar presentes.

## 5. Evidencias y repetición

Archivos persistidos en [`resultados-separacion/`](resultados-separacion/):

- `workspace-final.log`, `clippy-final.log`, `clippy-legacy-final.log`, `fmt-final.log`.
- `matriz-base.json`, `legacy-eval.json`, `build-info.json`.
- `legacy-tests.log`, `wasm-host-check.log`.
- `separacion-final.log`, `empaquetado-final.log`, `rechazo-legacy.log`.
- `paquete-smoke.json`: éxitos de empaquetado y FAIL adicional de rutas.
- `visibilidad-pendiente.json`: compilación aceptada del helper privado; no ejecución.

```bash
export CARGO_TARGET_DIR=/ruta/fuera/del/repositorio/target
cargo test --workspace -j1
cargo clippy --workspace --all-targets -j1 -- -D warnings
cargo build -p lumen-cli -j1
python3 scripts/verificar_separacion.py
python3 -m unittest discover -s tests/empaquetado -v
python3 scripts/verificar_base_estable.py \
  --lumen "$CARGO_TARGET_DIR/debug/lumen" --out /ruta/externa/resultados
cargo test -p lumen-vm --features legacy \
  --test e2e --test production --test ux_200 legacy_ -j1
cargo check --manifest-path legacy/targets/lumen-wasm/Cargo.toml -j1
```

Entorno local: Linux x86-64, GCC y Clang 19, Rust 1.100.0. Los tiempos de JSON son observaciones debug, no benchmarks release ni mediciones de JIT caliente. El runner solicita modo JIT, pero no instrumenta qué funciones se compilan o usan fallback.

CLI estándar de la matriz final, SHA-256: `09d9d8edcfdb1f571fc3cdb717f14aad223ea0cfcdaced0c0b445baa82b3bb52`.

## 6. Siguiente orden de trabajo

1. Cerrar la exposición indirecta de helpers nativos y delimitar recursos opacos; no anunciar la frontera como terminada antes.
2. Corregir el contrato de rutas y añadir oráculos por plataforma.
3. Continuar el diseño coherente de valor/referencia/transferencia y su terminología; no se reintroducen punteros/free públicos ni se resuelve con un reemplazo mecánico de nombres.
4. Cerrar las APIs de red/herramientas delimitadas en el plan, y continuar formatos.
5. Ejecutar la suite externa completa con límites y estados explícitos después de los cierres previos; publicar paquetes solo con validación de entrega.

**Conclusión:** se completó la retirada del destino navegador del recorrido estándar, se bloqueó FFI directa y se verificó el empaquetado separado. Persisten dos fallos concretos de auditoría; no se declara terminado todo el aislamiento ni estable el proyecto completo.
