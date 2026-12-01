# LÚMEN — avance verificado de estabilización de la base

**Estado: parcial, no es una entrega final ni una versión publicada.** Fuentes basadas en 3.100.0. Los paquetes anteriores no se han actualizado.

> Este informe conserva los resultados de la primera etapa. La continuación de FFI/navegador y los resultados posteriores están en [reporte-separacion-estandar.md](reporte-separacion-estandar.md). Sus pendientes históricos no son una descripción del estado posterior.

## 1. Resultado comprobado

| Verificación | Resultado | Alcance real |
|---|---:|---|
| `cargo test --workspace -j1` | **1214 PASS, 0 FAIL, 0 ignored** | Workspace actual en Linux; no equivale a la suite externa |
| Ocho regresiones × cinco modos/motores | **40 PASS, 0 FAIL, 0 NO EJECUTADO** | VM, modo `--jit`, C, Cranelift y LLVM |
| `cargo fmt --all -- --check` | **PASS** | Formato del workspace |
| Clippy estándar, workspace/all-targets, `-D warnings` | **PASS** | Sin errores Clippy; Cargo aún emite advertencias de dependencias no utilizadas |
| Clippy CLI/VM con `legacy`, all-targets, `-D warnings` | **PASS** | Incluye el código extraído y activado explícitamente |
| IR con feature `legacy` | **22 PASS** | Incluye el evaluador histórico |
| E2E legacy de VM | **7 PASS** | Cinco comptime, JWT y test histórico de AES |
| Project con feature `legacy` | **2 PASS** | Incluye plantilla histórica |
| CLI con feature `legacy` | **PASS de compilación/check** | No certifica todos los ejemplos legacy |
| Torture & Compatibility Test Suite externa | **NO EJECUTADO** | No se ejecutaron sus 37 secciones/84 aserciones |

El caso histórico de AES permite como resultado la falta de `bcrypt.dll`; su PASS **no demuestra cifrado operativo en Linux**. No se agrupan esos siete casos como siete funcionalidades portables.

## 2. Correcciones incorporadas

### Consultas

- La ordenación ya no se ignora: ascendente/descendente, filtro, proyección y empates estables.
- Variables de consulta en su scope; no sustituyen la variable externa del mismo nombre.
- Claves y proyecciones se almacenan para ordenar, evitando reevaluarlas en cada comparación.
- Implementación inicial: inserción estable **O(n²)**. No se afirma aptitud para ordenar datos masivos.
- Se detectó una corrupción de Cranelift al promover variables de cabecera SSA en bucles anidados. Se desactiva esa promoción para funciones con bucles anidados y se conservan slots materializados. Es una restricción de optimización deliberada, no una retirada del backend. El coste de rendimiento está pendiente de medición.

### Imports

- Las declaraciones propias prevalecen sobre abreviaturas de símbolos importados.
- Los nombres explícitos con prefijo siguen disponibles.
- Si hay varios candidatos para un nombre abreviado, el loader emite un error con candidatos ordenados y exige prefijo. No depende de la iteración de un HashSet.
- Cinco pruebas nuevas cubren ambigüedad repetida, precedencia propia, prefijos explícitos, imports transitivos y aridad de conversiones.
- No se declara exhaustivamente resuelto todo caso de alias, ciclos, tipos y colisiones del sistema de módulos.

### Texto y UTF-8

- `texto.nv` y la conversión desde UTF-8 se ejecutan en los cinco modos de la matriz.
- Secuencias inválidas se sustituyen de forma coherente con el decodificador lossy de Rust.
- Cobertura adicional: truncamiento, bytes inválidos, codificación demasiado larga, sustitutos UTF-16 codificados inválidamente y entrada vacía.
- U+0000 se rechaza explícitamente en las dos rutas de conversión desde bytes; no se promete soporte general de NUL.

### Conversiones numéricas

- Alias públicos: `a_entero`/`to_integer`, `a_decimal`/`to_decimal`.
- Texto inválido provoca excepción: no se convierte silenciosamente a cero.
- Enteros: signo opcional, dígitos y rango i64. Decimales de texto: sintaxis decimal/exponente, resultado finito; sin hexadecimal, NaN, infinito ni basura posterior.
- Espacios ASCII permitidos solo en los extremos; el espacio Unicode no se acepta como equivalente.
- Float → entero: truncamiento y saturación coherentes con Rust; se prueban extremos positivos y negativos.
- Se prueban subnormales y subdesbordamiento decimal hasta cero. No se ha unificado toda API histórica de parseo.

### Correcciones anteriores conservadas

La matriz también vuelve a ejecutar los cuatro programas de referencias prestadas, contaminación de bindings de patrones y wrappers de índice/campo que se habían corregido antes de esta reducción.

## 3. Separación legacy implementada

Se conservaron dentro del repositorio, organizados bajo `legacy/`:

- IA/tensores/NN/autograd/búsqueda vectorial, dataframe, audio y gráficos/juegos históricos.
- Sus ejemplos dependientes y documentación histórica identificada.
- Evaluador comptime, sus cinco pruebas y plantilla IA.
- Generador bindgen arbitrario.
- Handlers históricos de AES/JWT/autorreparación, biblioteca DLL criptográfica y pruebas relacionadas.
- API criptográfica histórica completa; el módulo activo de crypto expone solo hashes.

Comptime, plantilla IA, bindgen y handlers históricos requieren **activación explícita de la feature `legacy`**. El parser estándar rechaza comptime con E091; la plantilla IA no crea archivos al rechazarse; juegos no cae silenciosamente en la plantilla por defecto. Los hashes activos usan `sha2` y no cargan la DLL de cifrado.

Hay README/info e índice documental nuevos que distinguen contrato, estado y material histórico. El manifiesto registra orígenes/destinos y hashes al migrar; ediciones posteriores pueden cambiar el hash actual. Véase [guía legacy](../../legacy/README.md).

**El aislamiento no está completo.** FFI interna sigue siendo necesaria para módulos oficiales existentes y parte del acceso arbitrario sigue alcanzable. También permanece activo el crate del destino navegador con su integración de CI/empaquetado. No basta con retirar módulos de stdlib para afirmar que toda capacidad descartada está fuera del build estándar.

## 4. Evidencias y repetición

Evidencias persistidas en [`resultados-estabilizacion/`](resultados-estabilizacion/):

- `matriz-base.json`: comandos, códigos de salida, stdout/stderr, tiempos observados y tamaños de ejecutables.
- `workspace-cierre.log`: suite estándar completa.
- `clippy.log`, `clippy-legacy.log`, `fmt-final.log`.
- `legacy-ir.log`, `legacy-vm-final.log`, `legacy-project.log`, `legacy-cli-final.log`.

```bash
export CARGO_TARGET_DIR=/ruta/fuera/del/repositorio/target
cargo build -p lumen-cli -j1
python3 scripts/verificar_base_estable.py \
  --lumen "$CARGO_TARGET_DIR/debug/lumen" \
  --out /ruta/fuera/del/repositorio/resultados
```

El runner tiene oráculos de salida independientes, tiempos máximos por compilación y ejecución, y ejecución secuencial. No es una sandbox de recursos ni reemplaza las pruebas de estrés aisladas que requiere la suite externa.

Entorno observado: Linux x86-64, glibc 2.41; GCC y Clang 19 disponibles. La matriz usa un ejecutable **debug**. Sus tiempos no son un benchmark release, no separan startup de ejecución caliente y no sirven para comparar rendimiento de los cinco motores. El modo JIT se solicita mediante CLI; el runner no instrumenta qué funciones se compilaron ni cuáles recurrieron al intérprete.

SHA-256 del CLI usado en la matriz: `2904abc38ed8bdcb40a01946e8082742cc5ef1c9de309178e22ec7973eabe5d0`.

## 5. Lo que falta antes de cerrar la primera entrega

1. **Completar la frontera estándar/legacy:** distinguir módulos oficiales tipados de FFI arbitraria; mover el destino navegador/playground y su CI/empaquetado fuera del recorrido estándar. Revisar referencias históricas de scripts y paquetes.
2. Cerrar las reglas y terminología de valor/referencia/transferencia. No declarar terminado el modelo de memoria ni sustituir diseño por un cambio mecánico de nombres.
3. Auditoría delimitada de red, herramientas y formatos, con dependencias y pruebas por API. No aprobar todo por existir en el árbol.
4. Ejecutar la suite externa completa cuando se hayan cerrado los pendientes previos, registrando PASS/FAIL/NO SOPORTADO/NO APLICA/NO EJECUTADO. Estas ocho regresiones no son sus 84 aserciones.
5. Validación de plataforma, rendimiento y empaquetado. No se generó release, no se cambió VERSION y no se subió un archivo nuevo a Drive.

**Conclusión:** se corrigieron y probaron los fallos base identificados y se avanzó la separación legacy, pero no se declara terminado el proyecto ni cumplido todavía todo el aislamiento solicitado.
