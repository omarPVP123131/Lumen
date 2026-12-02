# 3.102.17 — caracterización IDENT/genéricos y evidencia externa

> Informe histórico. El [cierre acotado 3.102.19](cierre-fase1b-c0-3.102.19.md) cambia las reglas explícitas y rechaza la especialización huérfana. Las cifras y anomalías de abajo corresponden a 3.102.17.

**Fase 1b abierta. Punto de caracterización previo a nuevas reglas.**
No se modifica producción, la EBNF mantenida ni el reconocedor independiente.
Este incremento fija límites observados; no declara implementados genéricos nuevos.

## Resultado local

| Validación | Resultado |
|---|---:|
| Rust frontend | **188 PASS**, cuatro tests nuevos |
| Rust sema | **91 PASS**, sin nuevos tests |
| Rust total disjunto | **279 PASS**, cero fallos/ignoradas |
| Python gramática | **37 PASS**, sin nuevos tests |
| Python higiene del workspace | **4 PASS**, nuevos y separados |
| Corpus parser | **300/300: 193 aceptados / 107 rechazados** |
| EBNF independiente, sin ampliación | **256/256: 166 / 90** |
| Parser-only | **44: 27 aceptados / 17 rechazados** |
| Formatter estricto del corpus | **193/193**, sin exenciones |
| Informes frontend frescos exigidos | **31**, cuatro contratos nuevos |
| Mutaciones estructurales anteriores | **4/4 detectadas** |

Fmt, separación, Clippy frontend all-targets y sema-lib estrictos pasan.
Clippy sema all-targets estricto conserva exit 101 y los mismos 30 dead_code VM;
no se cuenta como aprobado. El comando separado con `-A dead_code` pasa, sin
supresión persistente en código/configuración.

## 1. Caracterización antes de generalizar reglas

Una sonda de **40 fuentes** sobre producción intacta captura tokens, AST con
spans, errores léxicos, diagnósticos completos y contador de suprimidos. Sus 23
aceptadas pasan además formatter en sonda previa, conservando AST normalizado e
idempotencia. Las fuentes se añaden luego al corpus con sus expectativas de
aceptación/códigos y con `scope: parser-only` en los 40 casos.

No se promueve ninguna por mera concordancia accidental. Tampoco se cambia el
ámbito de casos anteriores. El aumento de cuatro a 44 parser-only es deliberado:
se añade caracterización contextual pendiente, no se degrada cobertura previa.
Los 17 rechazos nuevos están también fuera de la afirmación EBNF; no se consideran
rechazos validados por la gramática mantenida sólo porque ésta no los describa.

### Tipos nominales y opcionales

- `Punto x=origen;` produce variable de tipo Struct(Punto).
- `Punto? x=ninguno;` y `Caja<entero>? x=ninguno;` se rechazan en declaración directa.
- `Punto?` se acepta como retorno/parámetro de función ordinaria y como campo.
- `Caja<entero>?` se acepta como campo y como tipo de cast.
- El primer parámetro de método no tiene la misma política: `Punto? x` en ese
  lugar se rechaza. No se reutiliza sin más la regla de parámetro ordinario.

### T y ámbito de genéricos

`funcion entero f<T>(){Caja<T> x=datos; retornar 1;}` se acepta: T se habilita para
el cuerpo y el AST conserva GenericStruct(Caja,[Struct(T)]).
En cambio, `funcion entero f<T>(Caja<T> x){retornar 1;}` se rechaza: el stack que
consulta ese lookahead aún no incluye T al leer la firma. `Caja<T>` después de
la función tampoco hereda T; el AST parcial conserva la función previa, no una
declaración final válida. La declaración genérica de una estructura tampoco
habilita sin más T para un GenericStruct en sus campos.

Esto describe la secuencia actual de parsing; **no** afirma que sea el diseño
deseado ni una regla semántica de alcance que deba preservarse para siempre.
Una corrección futura deberá cambiar explícitamente estos contratos.

### Expresiones, llamadas y una anomalía

- `fabrica<Punto>(dato)` produce Call con type_args=[Struct(Punto)].
- `fabrica<entero>(dato)` y una lista anidada conservan argumentos builtin.
- `Caja<Punto>{campo:dato}` produce StructInit genérico, aunque `Caja<Punto>` no
  se reconozca como tipo de declaración directa en el mismo estado de contexto.
- `a<b>c` es Binary(Greater, Binary(Less,...),...), no llamada genérica.
- `a<b(c)` es comparación con llamada ordinaria a la derecha; los lookaheads no
  deben consumir paréntesis/bloques de condiciones como argumentos de tipo.
- **Anomalía existente:** `fabrica<entero>` sin llamada se acepta, consume los
  argumentos y devuelve sólo Ident(fabrica). La forma con Punto se rechaza E020
  y registra un diagnóstico suprimido. No se vende esto como nueva especialización
  válida ni se pierde ese contador en la fotografía de evidencia.

La EBNF puede aceptar algunas de estas cadenas por una derivación de comparación;
no construye AST. Una coincidencia de aceptación no certifica type_args ni resuelve
la ambigüedad. El formatter estricto contrasta el AST que devuelve el parser, no
la conservación de cada token: pasar ida/vuelta **no corrige** el descarte anterior.

### Cierres y tokens

`Caja<lista<entero>>` y `Caja<lista<entero> >` conservan el mismo Type manualmente
esperado; el lexer mantiene ShiftRight sólo en la primera fuente. Los tests
comprueban también que Parser no muta los tokens del llamador. Coma final, lista
vacía, cierre ausente y cierre extra permanecen rechazados con códigos dirigidos.

## 2. Pruebas y comparación exacta

Cuatro tests nuevos en `crates/lumen-parser/tests/ident_genericos.rs` fijan:
contextos nominales; T y ámbito; llamada/comparación/inicializador; cierres y
rechazos. Son **cuatro tests**, no 40 ni la suma de todas sus observaciones.
Se conservan los 94 archivos Rust previos de crates/ (producción y tests) por hash.

- Los **260 registros parser completos anteriores** y sus expectativas permanecen
  exactos, con spans/tokens/léxico/diagnósticos y suprimidos.
- Las **170 observaciones formatter anteriores** y **256 resultados EBNF previos**
  son exactos. No se amplía normalización ni se introducen exenciones.
- Nueve informes anteriores `contrato-*.json`, las dos matrices contextuales y los
  trece informes loader son exactos. Referencias/manifiestos congelados intactos;
  ambas guardas y diferenciales del runner pasan.
- El runner elimina/exige los **31 informes frontend** antes de ejecutar sus cinco
  etapas; no usa informes antiguos para fingir una ejecución fresca.
- El inventario continúa en 56 métodos/20 familias; no mide cobertura de ejecución
  ni se presenta como gramática integral.

## 3. Limpieza con respaldo previo verificado

Por indicación del usuario, la evidencia deja de vivir junto al código.
Antes de eliminar nada, se guardó en Drive el árbol anterior y las entregas:
**5.270 archivos, 65.193.885 bytes**, manifiesto por miembro comprobado y tamaño/
MD5 remotos coincidentes mediante lectura posterior a la subida.

Después se retiraron **36 directorios de resultados** y las entregas locales:
**4.122 archivos, 186.502.687 bytes** en ese inventario de retirada, aparte de
pycache. Las fixtures de pruebas, incluidas las `.gzip` de red, se conservaron.
El proyecto pasa de aproximadamente 144 MiB a 11 MiB de ocupación de disco.

Se añade `scripts/verificar_workspace_limpio.py`, no destructivo, y cuatro tests
Python de su política. `.gitignore` refuerza la separación; ignorar no reemplaza
respaldar, verificar ni retirar los archivos existentes.

[**RESPALDOS.md**](RESPALDOS.md) identifica el archivo previo, hashes, carpeta de
esta entrega y recuperación externa. Los enlaces históricos a `resultados-*` se
resuelven en el respaldo, no se reconstruyen carpetas de artefactos en el código.
La entrega actual separa fuentes y evidencia, con manifiestos y metadatos remotos
verificados antes de retirar los temporales de empaquetado.

Las brechas históricas declaradas de 3.102.14/3.102.10 siguen explícitas. No se
fabrican logs, no se modifican manifiestos pasados y la limpieza no repara historia.

## Reproducción sin ensuciar fuentes

```sh
export PYTHONDONTWRITEBYTECODE=1
export CARGO_TARGET_DIR=/tmp/lumen-target
python3 tests/gramatica/verificar.py --out /tmp/lumen-resultados
python3 -m unittest discover -s tests/herramientas -p 'test_workspace_limpio.py' -v
python3 scripts/verificar_workspace_limpio.py
```

**Siguiente paso:** decidir y contrastar la frontera EBNF de IDENT/genéricos por
contexto, separando declaración directa, firma, campo, cuerpo y expresión; no
universalizar `is_type_at` ni corregir producción incidentalmente para simplificar
la gramática. La anomalía de especialización sin llamada queda registrada y pendiente.

Sin gramática integral, semántica/inferencia/asignabilidad certificadas, Propuesta D
implementada, C0/transferencia/ediciones, nueva sintaxis, workspace completo, nueva
matriz multibackend, fixpoint, CI remoto, commit/PR, release estable o sellado.
Sí se realizan respaldos en Drive, a diferencia de las entregas inmediatamente
anteriores. **Fase 1b abierta.**
