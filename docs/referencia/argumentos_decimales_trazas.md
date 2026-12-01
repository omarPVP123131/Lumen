# Referencia: argumentos CLI, `decimal` nativo y trazas de error

Documento de referencia de tres comportamientos estabilizados entre la
v3.95.0 y la v3.100.0. Todo lo descrito aquí tiene paridad byte-idéntica
entre la VM y los backends AOT (C, Cranelift y LLVM), verificada por
`scripts/paridad_decimal.sh` y `scripts/fuzz_diferencial.py`.

---

## 1. Argumentos de línea de comandos: `__argumentos()`

```lumen
lista<texto> args = __argumentos();   // alias: __args()
```

Devuelve los argumentos pasados al programa, en orden, **sin** incluir
el nombre del programa ni el del archivo `.nv`:

```bash
$ lumen run app.nv uno "dos tres"
$ ./app_compilada uno "dos tres"
```

En ambos casos `__argumentos()` es `["uno", "dos tres"]`:
`largo(__argumentos())` → `2`, `__argumentos()[0]` → `"uno"`.

Semántica por motor (idéntica para el programa):

| Motor | Origen de los argumentos |
|---|---|
| VM (`run`) | Argumentos tras el nombre del script al invocar `lumen run` |
| AOT C / Cranelift / LLVM | `argv` del proceso (vía `_rt_args()`; en Linux se lee de `/proc/self/cmdline`) |
| JIT | Igual que la VM |

También está disponible envuelto en la stdlib:

```lumen
importar "sistema";
lista<texto> a = sistema::argumentos();   // alias: sistema::args()
```

### Uso típico: CLIs y el compilador auto-hospedado

```lumen
funcion vacio principal() {
    lista<texto> a = __argumentos();
    si (largo(a) < 2) {
        imprimir("uso: herramienta <entrada.nv> <salida>");
        retornar;
    }
    imprimir("entrada: " + a[0] + ", salida: " + a[1]);
}
```

El compilador auto-hospedado (`stdlib/compiler/compiler_v4.nv`) usa esta
API desde la v3.95.0: `compiler_v4 <entrada.nv> [salida.nvc]`; sin
argumentos, recurre a `stdlib/compiler/target.txt`.

---

## 2. Especialización `decimal`

Los valores `decimal` (f64) se representan **sin boxing** dentro de las
funciones cuando el análisis interprocedural demuestra que una variable
o parámetro es siempre decimal:

| Backend | Mecanismo | Desde |
|---|---|---|
| C | Kind 5 f64 en la pila de expresiones, locales `double` por key léxica, operaciones y matemática sin boxing; ABI `Val` conservada en los bordes | v3.100.0 |
| LLVM | `LlVal::Float`, celdas `alloca double`, ABI `fastcc double` con wrappers de handles, intrínsecos `llvm.sqrt/fabs/floor/ceil/round/pow.f64` | v3.96.0 |
| Cranelift | Kind 5 (f64 crudo) en la pila, slots f64 + cache SSA, `fadd/fsub/fmul/fdiv/fcmp` nativos; ABI de handles conservada (`_lw_h2f` al entrar, `_lw_flt` al salir) | v3.97.0 |
| VM/JIT | Valores `Val` etiquetados; el JIT emite `f64const`/ops f64 | — |

Reglas del análisis (compartido `ll_params_flt_analysis` /
`ll_returns_flt_analysis` / `flt_vars_by_name`):

- Una local es decimal especializada si se declara **una sola vez** y
  todas sus asignaciones son decimales (constantes `decimal`, resultados
  de `+ - * /` entre decimales/enteros, llamadas a funciones que
  retornan `decimal`, negación decimal).
- Un parámetro es decimal si **ningún** llamador directo le pasa algo
  no decimal y nunca se reasigna en el cuerpo. Las funciones invocadas
  dinámicamente (referencias a función, hilos) quedan fuera.
- Mezclar entero con decimal en una operación promueve el entero
  (`fcvt`/`sitofp`); el resultado es decimal, como en la VM.
- La división decimal por cero **lanza** `División por cero`
  (comprobación explícita en los backends nativos), salvo que la
  expresión sea constante y el evaluador comptime la pliegue — en ese
  caso el resultado es el literal `inf`/`NaN` IEEE, igual que en la VM.
- `%` (módulo) entre decimales y las operaciones bit a bit caen al
  camino genérico del runtime (`_lw_bin`), con la misma semántica.

Rendimiento orientativo (bucle decimal de 2M iteraciones,
`benchmarks/resultados-v3.98.0.csv`): VM ≈ 413 ms, Cranelift ≈ 6.5 ms,
C ≈ 9.9 ms, LLVM ≈ 2.5 ms, C nativo ≈ 2.6 ms.

En C, esta especialización es local: excluye parámetros, nombres con
sombreado, referencias mutables, capturas y globales usadas por otras
funciones. Las llamadas con resultado `Val` conservan el camino genérico;
no se afirma una ABI decimal interprocedural para C. Los builtins nativos
son `raiz`, `piso`, `techo`, `redondear`, `abs` y potencia cuando hay un
argumento decimal. Las operaciones mixtas i64/f64 convierten a `double`.
La contracción FMA se desactiva para respetar el redondeo separado de cada
operación, incluso al compilar el C generado con `-O3 -march=native`.

En LLVM, desde v3.100.0 un nombre declarado una sola vez puede promoverse
aunque nazca dentro de un bucle. El valor se reinicializa cada vez que
se ejecuta la declaración; el sombreado real sigue usando celdas por scope.
Los globales privados de entrada se promueven solo si ninguna otra función
los referencia. Préstamos, capturas y globales compartidos siguen excluidos.

Las conversiones en los bordes son automáticas: imprimir un decimal,
pasarlo a una función no especializada o guardarlo en una lista lo
convierte a `Val`/handle (C: `_v_flt`/`_asf`; Cranelift y LLVM:
`_lw_flt`/`_lw_h2f`).

---

## 3. Formato de trazas de error

Desde la v3.96.1, un error no capturado produce una salida **byte-idéntica**
en la VM y en los tres backends AOT:

```
Error: Índice 9 fuera de rango (largo: 2)

Pila de llamadas:
  · nivel2 (cadena.nv:6)
  · nivel3 (cadena.nv:3)
```

Formato exacto:

1. **Primera línea**: `Error: <mensaje>`. Los mensajes internos nunca
   llevan el prefijo (p. ej. al capturarse con `atrapar (e)`, `e` es
   `"Índice 9 fuera de rango (largo: 2)"`); el prefijo `Error: ` se
   añade una sola vez al imprimir el error no capturado.
2. **Línea en blanco** y el encabezado `Pila de llamadas:`.
3. **Un frame por línea**: `  · <función> (<archivo>:<línea>)`, del
   llamador más externo a la instrucción que lanzó. La función de nivel
   superior se llama `principal`; su frame solo aparece si el error
   ocurre directamente en el nivel superior (la VM no lo lista como
   llamador intermedio, y el runtime AOT omite el frame raíz
   `principal` cuando hay frames internos).
4. **Código de salida**: `1` en todos los motores.

Los backends mantienen la línea actual de cada frame con
`bt_set_line` antes de llamadas y operaciones que pueden lanzar
(indexación, división), por lo que las líneas de la traza coinciden
con las de la VM.

Mensajes canónicos (idénticos en los 4 motores):

| Situación | Mensaje |
|---|---|
| División entera o decimal por cero | `División por cero` |
| Índice fuera de rango | `Índice <i> fuera de rango (largo: <n>)` |

La indexación escalar de listas exige `0 <= i < largo(xs)`: los índices
negativos se rechazan tanto al leer como al escribir. Por ejemplo,
`xs[-1]` lanza `Índice -1 fuera de rango (largo: <n>)`; no accede al
último elemento. Las funciones de rodajas tienen reglas propias.
Esta precisión corrige la descripción anterior; no cambia la ejecución.


## 4. Matemática y errores de archivos (v3.99.0)

`piso`/`floor`, `techo`/`ceil` y `redondear`/`round` devuelven `entero`.
La conversión final es saturante: los resultados superiores al máximo i64
se limitan a `9223372036854775807`, los inferiores al mínimo a
`-9223372036854775808`, y NaN se convierte en `0`. El redondeo de mitades
es alejándose de cero (`2.5` → `3`, `-2.5` → `-3`). C y LLVM usan ahora
la misma semántica que VM y Cranelift también fuera del rango representable.

Los errores de `__leer_archivo`/`__file_read` y
`__escribir_archivo`/`__file_write` son valores `resultado`, no excepciones:
`error(No se pudo leer archivo)` y `error(No se pudo escribir archivo)`.
Los mensajes síncronos son estables y no dependen del idioma del SO.
Esto no promete el mismo contrato para las variantes asíncronas.
