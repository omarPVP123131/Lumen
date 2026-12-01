# LÚMEN 3.102.19 — cierre acotado fase 1b y C0

Corte documental: 11 de noviembre de 2026. Desarrollo/estabilización, **no release estable**. La fecha del reloj del sandbox puede diferir; no se usa como fecha de publicación ni como prueba de ejecución remota. Fuentes sin `.git`: comparación por inventario SHA-256, no commit/PR inventado.

## Alcance autorizado y decisiones

1. Especialización sin llamada/inicializador: **rechazar**, no crear un nuevo AST de funciones especializadas de primera clase.
2. Entrada: `main` o `principal` global, excluyentes; código superior primero; función síncrona sin parámetros ni genéricos, retorno vacío o entero.
3. Resultado: vacío → 0; entero en **0–255** → ese estado; entero fuera del rango/tipo dinámico inválido → E107/estado 1, sin reducción módulo 256.
4. Revalidar calidad/matrices afectadas; respaldo verificado en Drive **antes** de limpiar artefactos, nunca borrar fuentes/fixtures por su extensión.

## Implementación

### Gramática y AST

- Firmas, campos y casts usan contexto explícito de tipos: nominales, parámetros de tipo y argumentos nominales/genéricos no dependen de haber visto antes una declaración. Stack de parámetros genéricos restaurado correctamente.
- El inicio ambiguo de sentencia conserva lookahead restringido: `a<b>c;` sigue siendo comparación. No se generaliza `explicit_type` a toda declaración ambigua.
- E104 rechaza `fabrica<entero>` sin llamada/inicializador. Antes se podía perder la lista de argumentos al construir un Ident. Se añaden negativos reales; no se presenta esa pérdida como feature.
- `Type::Vacio` es variante AST propia, reconocida con `vacio`, `void`, `Vacio`, `Void`. Visitors mutables/inmutables, formatter, inventarios, loader de tipos, sema e IR conocen la variante. El loader no prefija vacío como si fuera un nombre nominal importado. Cast explícito a vacío: E109, no implementado.
- Corpus: **308 casos: 203 aceptación/105 rechazo**. EBNF: **270 (177/93)**; parser-only **38 (26/12)**. Formatter estricto **203/203**, AST normalizado e idempotencia sin exenciones. Fixture estructural: 80 raíces incluyendo 16 variantes Type.
- Siete rutas de fixtures desaparecen por **reclasificación/renombrado**, con bytes idénticos comprobados por hash: una especialización pasa a rechazo y seis casos de contexto explícito pasan a aceptación. No son fuentes borradas accidentalmente.

### Retornos

- E102: valor incompatible con la firma, retorno vacío en función con valor o valor en función vacía, según `can_assign` existente.
- E103: camino normal que llega al final sin retornar un valor requerido.
- Análisis estructural de salidas normales/return/throw/break/continue; ramas, bloques y bucles anidados. `mientras verdadero` sin break alcanzable no puede llegar al final: puede retornar o divergir. Declaraciones y bloques diferidos no prueban retorno exterior.
- Resolución recursiva de `Self` y tipos asociados en firmas de métodos/implementaciones; sustitución también en compatibilidad de retorno asociado.
- Se corrigen tres fixtures que declaraban entrada entera sin retornar, sin cambiar la biblioteca TUI oficial para esquivar la comprobación. Regresión de importación de función vacía y casts.

**Límites deliberados:** se conserva asignabilidad permisiva de `Numero`/`cualquiera` y variables de tipo. No es inferencia unificada ni tipado estático estricto. Match sin default no se considera exhaustivo; condiciones arbitrarias y transferencias etiquetadas conservan aproximación conservadora y pueden rechazar programas válidos. No es CFG con resolución completa de etiquetas ni demostración general de terminación.

### Entrada, proceso y herramientas

- E105: entradas globales duplicadas/ambos alias. E106: firma no permitida. Nombres anidados/métodos no son entrada global.
- IR crea wrapper `__main__` incluso en módulos sólo declarativos: inicialización superior, llamada de la entrada global si existe (si no, constante 0), Return. Evita que VM o backend elijan un `main` anidado.
- CLI VM/JIT y `.nvc` devuelven el resultado validado; runtimes nativos C/Cranelift/LLVM usan el mismo rango/tipo de estado.
- `lumen test` retira sólo la cola automática del proceso para ejecutar cada test tras inicialización. No se confunde `Return` nuevo con el antiguo `Halt`.
- Pruebas de proceso verifican stdout, stderr y exit, incluyendo rutas con espacios. El runner C0 exige oráculos exactos, diagnósticos esperados y build real; fallo de build no vale como rechazo correcto.
- Configuración de features de VM corrige funciones/campos no usados en builds parciales; no se silencian los 30 warnings históricos mediante `allow(dead_code)` global.

## Validación local

| Validación final | Resultado observado |
|---|---:|
| Workspace Rust, `--locked --workspace --no-fail-fast` | **1.387 PASS**, 0 FAIL, 0 ignoradas; 67 resúmenes |
| Python (gramática/herramientas/empaquetado/red/torture) | **68 PASS** = 40 + 6 + 11 + 3 + 8 |
| Gramática completa mantenida: reconocedor/EBNF/Rust/loader/mutaciones | **PASS** las cinco etapas |
| Formatter de corpus | **203/203** |
| C0 seis modos | **146 PASS**, 0 FAIL = 84 ejecuciones + 56 builds + 6 rechazos estáticos |
| Base cinco motores | **55 PASS**, 0 FAIL, 0 no ejecutado |
| Memoria cinco motores | **105 PASS**, 0 FAIL |
| C/ASan/UBSan acotado | **21 PASS**, leak detector desactivado |
| Fmt; separación estándar/legacy | **PASS** |
| Clippy `--all-targets -- -D warnings` | **PASS** workspace, sema aislado, VM mínimo, VM mínimo+extra |

Los contadores de corpus y ejecuciones **no se suman** como tests Rust adicionales. Los 47 tests del rerun IR/CLI ya están incluidos en la suite workspace final. La suite completa se repitió sobre las fuentes finales después del cambio del wrapper; no se presenta sólo el éxito anterior al último cambio.

Entorno local: Linux x86_64, Rust 1.100.0, GCC 14.2.0 y clang 19.1.7. CLI estándar debug, legacy=false. Hash SHA-256 del **mismo binario** empleado en C0/base/memoria/sanitizadores finales: `3a69b2774903d37c3412c66ffe4b680d004881708c283fc8387c35d721d65660`.

Evidencia externa: `workspace-cierre.log`, `ir-cli-final.log`, `python-*-cierre.log`, `clippy-*-final.log`, `gramatica-310219-cierre/`, `c0-cierre/`, `base-cierre/`, `memoria-cierre/`, `asan-cierre/`, inventario de fuentes y `validacion-final.json`, incluidos en el respaldo. Las pasadas anteriores se conservan identificadas por su nombre/hash; no son el resultado final.

La primera revalidación tras añadir Vacio falló porque los dos oráculos serializados de visitantes no reconocían su etiqueta unitaria. Se corrigieron ambos oráculos y se repitió toda la batería: reconocedor, EBNF, Rust frontend, equivalencia loader y mutaciones **PASS**. La referencia loader congelada no se modifica para obtener igualdad.

La primera pasada C0 ampliada reprodujo el borde `main` anidado (seis fallos entre modos); se preserva como evidencia roja. La pasada final usa un CLI reconstruido con el wrapper uniforme, no se mezclan hashes ni se borra el fallo histórico.

### Comandos reproducibles

Desde la raíz, herramientas instaladas; resultados fuera del árbol:

```sh
export CARGO_TARGET_DIR=/tmp/lumen-target
export PYTHONDONTWRITEBYTECODE=1
cargo fmt --all -- --check
cargo test --locked --workspace --no-fail-fast
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo clippy --locked -p lumen-sema --all-targets -- -D warnings
cargo clippy --locked -p lumen-vm --no-default-features --all-targets -- -D warnings
cargo clippy --locked -p lumen-vm --no-default-features --features extra --all-targets -- -D warnings
python3 tests/gramatica/verificar.py --out /tmp/lumen-gramatica-nueva
cargo build --locked -p lumen-cli
LUMEN="$CARGO_TARGET_DIR/debug/lumen"
python3 tests/herramientas/verificar_c0.py --lumen "$LUMEN" --out /tmp/lumen-c0-nuevo
python3 scripts/verificar_base_estable.py --lumen "$LUMEN" --out /tmp/lumen-base
python3 tests/memoria/verificar_memoria.py --lumen "$LUMEN" --out /tmp/lumen-memoria
python3 tests/memoria/verificar_memoria.py --lumen "$LUMEN" --out /tmp/lumen-asan --modes c --sanitize
python3 scripts/verificar_separacion.py
python3 scripts/verificar_workspace_limpio.py
```

`verificar_c0.py` requiere salida nueva fuera del repositorio. Modos por defecto: VM, JIT, bytecode, C, `rust` (Cranelift AOT), LLVM. JIT habilitado **no demuestra** que toda función haya sido compilada. Sanitizadores C con leak detector desactivado: no prueba ausencia de fugas. Cargo puede emitir warnings de manifest/dependencias no usadas distintos de warnings Clippy.

## Qué no cambia ni queda certificado

- D1/D2/D3, inferencia uniforme, aridad/resolución genérica universal, ownership afín, transferencia/ediciones: pendientes.
- Gramática integral y equivalencia universal parser/formatter/EBNF: no demostradas por corpus finito.
- Decoder `.nvc` no es verificador integral/sandbox; no ejecutar entradas de terceros como seguras.
- Windows QA1 sigue siendo **3.102.18**, con sus 26 pruebas Wine históricas. Usuario indica haberlo probado; no se recibieron salidas/matriz/versión de Windows para afirmar certificación nueva. No se reconstruye silenciosamente el exe ni se atribuyen a él cambios 3.102.19.
- Matrices históricas TCP/HTTP/TLS/paquetes/fuzz/concurrencia del informe 3.102.18 no se reetiquetan como nuevas. Pruebas workspace/Python actuales son evidencia separada, no repetición de cada campaña histórica.
- No se verifican CI remoto, publicación GitHub, rendimiento comparado, firmas de binarios, soporte universal ni preparación general para producción.

## Respaldo y limpieza

Carpeta de esta entrega: <https://drive.google.com/drive/folders/1YXgCvGe5TUnyAU9W8Qbm2XGf3H2OE6aZ>.
Fuentes/documentación/configuración/fixtures se respaldan separados de la evidencia generada. Verificación de metadata remota (padre, tamaño, MD5) y restauración local de archivo con hashes no equivalen a descargar y restaurar el remoto. El índice externo registra IDs y hashes exactos. Descargas Windows anteriores se conservan fuera de `Lumen/`.
