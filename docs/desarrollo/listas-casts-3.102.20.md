# 3.102.20 — listas literales y casts sin implementación

Corte documental: 11 de noviembre de 2026. Los timestamps del sandbox/herramientas pueden diferir. Fuentes de desarrollo/estabilización, **no release estable**. Cambio productivo autorizado tras la [auditoría A1](auditoria-asignabilidad-3.102.19-A1.md).

## Alcance aprobado

Se implementan **dos correcciones**: revisar todos los elementos de los literales de lista y rechazar casts nominales/compuestos que no tienen conversión ni comprobación runtime. No se separan `numero` y `cualquiera`, no se endurece toda la asignabilidad y no se implementan nuevos genéricos/ownership.

## 1. Listas

### Con contexto de elemento conocido

Cada elemento se analiza y comprueba individualmente mediante las reglas de asignabilidad existentes. E110 indica el elemento incompatible y su posición, no sólo la expresión de lista entera. Se siguen analizando los elementos posteriores para no ocultar errores adicionales.

```text
lista<entero> a=[1,"texto"];  // E110 en texto
lista<entero> b=["texto",1];  // E110 en texto
lista<entero> c=[1,2.5];      // E110 en 2.5
lista<entero> d=[2.5,1];      // E110 en 2.5
lista<cualquiera> e=[1,"texto",verdadero]; // permitido
lista<numero> f=[1,"texto"];              // también dinámico, sin cambio de alias
```

Contexto literal en declaraciones/constantes, reasignación, retorno, argumentos de funciones con firma conocida (incluidas instanciaciones genéricas explícitas y callables conocidos), inicialización/asignación de campos, escritura por índice, `agregar`/`push` y defaults de parámetros. Se propaga por agrupaciones, listas anidadas, tuplas y constructores de opción/resultado cuando su destino es conocido. Una lista vacía con destino explícito toma ese tipo.

Los defaults se visitan también aunque la función no se invoque, de modo que no ocultan una lista inválida o cast rechazado. Su compatibilidad con el parámetro se comprueba con las reglas existentes; E041 para un default incompatible no literal.

### Sin contexto explícito

- Se analizan **todos** los elementos antes de resolver/diagnosticar incompatibilidades.
- Inferencia numérica `entero + decimal → decimal`, independiente del orden. Es un tipo estático común: **no se convierten todos los valores runtime a Float**.
- Texto/entero o booleano/entero incompatibles se rechazan con E110, salvo que haya un contexto o componente dinámico explícito.
- Un componente dinámico existente puede aparecer primero o último sin que su posición cambie la aceptación; `numero` sigue siendo el mismo comodín amplio.
- Se unen recursivamente formas de listas/tuplas/opciones/resultados compatibles. Literales vacíos no deben esconder un conflicto posterior como `[[],[1],["texto"]]`.
- `sea xs=[]` conserva el comportamiento dinámico histórico para no introducir aquí otra política de inferencia de vacíos.

No se inspecciona el contenido runtime de una variable lista ya dinámica para convertirla en una lista estricta. `lista<cualquiera>` → `lista<entero>` a través de variables puede seguir siendo aceptado por `can_assign`; esa separación se dejó deliberadamente fuera.

**Límite de contexto:** no es inferencia bidireccional integral. Cuando no se puede obtener una firma/destino útil, se aplican las reglas de inferencia del literal. No se promete propagación contextual por toda expresión arbitraria, overload, método dinámico, destructuración o ternario. Puede requerirse una variable explícita `lista<cualquiera>` en esos sitios. No se inventa una conversión para aceptar el programa.

## 2. Casts

| Destino | Estado actual |
|---|---|
| `entero`, `decimal`, `booleano`, `texto` | Conversión escalar existente; se conserva su implementación y errores runtime |
| `numero`, `cualquiera` y aliases dinámicos | Borrado de precisión estática deliberado, no conversión numérica; comportamiento conservado |
| `vacio`/`void` y aliases | E109, como en C0 |
| Lista, opción, resultado, tupla, estructura/enum nominal, genérico nominal, función, préstamo/dueño y demás destinos no implementados | **E108**, no se deja fingir validación/conversión |

```text
lista<entero> xs=["texto"] como lista<entero>; // E108
estructura P{v:entero}
funcion P f(){retornar "texto" como P;}       // E108
```

Se rechazan también casts de identidad hacia esos destinos no soportados: no se presenta una sintaxis de conversión general como implementada porque un caso particular no necesitaría conversión. Construir un `P{...}` válido o convertir explícitamente los elementos sigue siendo la alternativa.

El operando se analiza, por lo que E108 no oculta una referencia inexistente u otro error interior. Después de emitirlo se conserva un tipo de recuperación para evitar cascadas; **la presencia del diagnóstico detiene la compilación**, no concede una conversión ficticia. CLI/Engine comprueban sema antes de IR. Quien baje un AST directamente a IR sin analizarlo sigue siendo responsable de validarlo; IR crudo no se convierte en un verificador independiente.

## 3. Implementación y compatibilidad

- `lumen-sema/src/sema/literals.rs`: contexto local, recorrido completo y unión de elementos. Sin estado global de contexto que pueda filtrarse a funciones anidadas.
- `sema.rs`: conexión con fronteras conocidas; E108 para destinos no soportados, E109 existente para vacío.
- `lumen-ir/src/builder.rs`: se corrige el comentario obsoleto sobre casts compuestos, no se añaden opcodes ni conversión runtime nueva.
- VERSION/workspace y paquetes locales de Cargo.lock: **3.102.20**. Dependencias externas y formato de bytecode no cambian.
- Fuentes y generador A1 (`tests/tipos/casos.py`, `casos.json`, runner histórico) se conservan. Un overlay de **seis expectativas** identifica exactamente las reproducciones corregidas, sin reescribir su historia. Los 144 casos escalares anteriores mantienen sus oráculos.
- Una prueba C0 de retorno literal pasa de esperar E102 exterior a E110 en el elemento; los retornos incompatibles no literales conservan E102. No se elimina la fuente negativa.
- Los programas que dependían de listas heterogéneas inferidas silenciosamente o casts nominales/compuestos falsos dejan de compilar. Es un cambio de compatibilidad deliberado, no un fallo de backend que deba ocultarse.

## 4. Contratos y validación

**Resultados finales pendientes de recoger; los comandos en curso no son una aprobación.**

### Fixtures y oráculos

- 48 casos fuente nuevos de contrato: rechazos de listas/casts y 16 programas positivos de ejecución.
- 169 casos A1 con seis expectativas corregidas explícitamente: 217 checks estáticos en el runner actual.
- 25 programas runtime (nueve A1 todavía válidos + 16 actuales) y ocho rechazos de proceso representativos.
- Con seis modos: 217 checks + 48 rechazos de run/build + 150 ejecuciones + 100 builds = **515 comprobaciones previstas**. No son 515 tests Rust.
- Siete tests Rust nuevos agregados: fuentes negativas/positivas, promoción numérica, span y visita posterior, permutaciones, posición del dinámico y overlay limitado.
- Seis tests Python nuevos de inventario/oráculos, además de los seis A1.

El CLI anterior restaurado (SHA-256 `3a69b2774903d37c3412c66ffe4b680d004881708c283fc8387c35d721d65660`) se ejecutó contra los checks nuevos: **180 coincidencias / 37 discrepancias** esperadas. Es evidencia roja anterior; no son 37 bugs distintos ni un resultado final de 3.102.20. Incluye cambios de diagnóstico de programas que ya eran rechazados.

Una primera prueba de columna esperaba 24 donde el lexer ubica el contenido del string en 25: se corrigió el oráculo, no el lexer. Una corrida workspace intermedia se interrumpió deliberadamente para cerrar el join con dinámico en posición final; no se cuenta como suite aprobada. La validación final se recoge aparte.

### Reproducir

```sh
export PYTHONDONTWRITEBYTECODE=1
export CARGO_TARGET_DIR=/tmp/lumen-target
cargo test --locked --workspace --no-fail-fast
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo clippy --locked -p lumen-sema --all-targets -- -D warnings
cargo clippy --locked -p lumen-vm --no-default-features --all-targets -- -D warnings
cargo clippy --locked -p lumen-vm --no-default-features --features extra --all-targets -- -D warnings
cargo fmt --all -- --check
cargo build --locked -p lumen-cli
LUMEN="$CARGO_TARGET_DIR/debug/lumen"
python3 tests/tipos/verificar_listas_casts.py --lumen "$LUMEN" --out /tmp/lumen-listas-casts-nuevo
python3 tests/herramientas/verificar_c0.py --lumen "$LUMEN" --out /tmp/lumen-c0-nuevo
python3 tests/gramatica/verificar.py --out /tmp/lumen-gramatica-nueva
python3 scripts/verificar_base_estable.py --lumen "$LUMEN" --out /tmp/lumen-base
python3 tests/memoria/verificar_memoria.py --lumen "$LUMEN" --out /tmp/lumen-memoria
python3 tests/memoria/verificar_memoria.py --lumen "$LUMEN" --out /tmp/lumen-asan --modes c --sanitize
python3 -m unittest discover -s tests/tipos -p 'test*.py' -v
python3 scripts/verificar_workspace_limpio.py
```

`--out` del contrato/C0 debe ser nuevo y externo al proyecto. `rust` = Cranelift AOT; LLVM requiere clang. Los builds rechazados necesitan diagnóstico esperado y **no** pueden dejar ejecutable; falta de compilador no cuenta como rechazo semántico. La ejecución exige stdout/stderr/exit exactos contra oráculos, no consenso entre motores. JIT habilitado no prueba compilación de toda función. C-ASan/UBSan con detector de fugas desactivado no prueba ausencia de fugas.

## 5. Lo que sigue pendiente

- Separar `numero`/`cualquiera`, exigir conversiones del dinámico y fijar política numérica estricta: **sin implementar**, requieren migración aprobada.
- Resolución/aridad/identidad genérica general, TypeVar como wildcard y varianza de callables: no se corrigen en este bloque.
- Ownership/transferencia, reglas de mutabilidad/lifetimes y ausencia de valor uniforme: pendientes.
- No se certifica solidez estática, gramática integral, bytecode hostil, sandbox, rendimiento, CI remoto ni portabilidad universal.
- Windows QA1 entregado sigue siendo **3.102.18**. Los respaldos C0 y A1 siguen en 3.102.19; no se atribuyen a esos ejecutables cambios posteriores ni se entrega un Windows nuevo sin reconstrucción y QA.

## 6. Respaldo y limpieza

[Carpeta Drive 3.102.20](https://drive.google.com/drive/folders/1kpju4VjZ6VbqK8ZMtW0hycflWY8aI9v8). Fuentes y evidencia se archivan por separado, con inventarios SHA-256 y un índice externo de IDs/tamaños/checksums. Verificación de metadata remota y de bytes del archivo local no equivale a descarga/restauración del remoto. No borrar artefactos antes de verificar el respaldo; mantener código, documentación, configuración, pruebas y fixtures, y conservar las descargas Windows anteriores.
