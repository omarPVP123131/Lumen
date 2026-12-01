# 3.102.12 — desestructuración contrastada y tuplas como valor

**Fase 1b · familia acotada de sintaxis actual · validación local.**

## Resultado ejecutivo

La EBNF mantenida distingue declaración y reasignación por desestructuración,
incluido `_`, y describe tuplas valor de dos o más elementos. **No cambia ningún
archivo de producción** de lexer, parser, AST, formatter, walkers o loader. La
EBNF histórica y ambas referencias se conservan.

Primero se caracterizaron 22 fuentes nuevas ES/EN (12 positivas, 10 negativas)
y dos contratos AST sobre la implementación existente: todas pasaron sin
cambiar expectativas. Cuatro tests Python nuevos fallaban antes de ampliar las
reglas; los 154 casos EBNF anteriores seguían pasando. Después se ampliaron las
reglas y se ajustó únicamente el léxico del reconocedor de pruebas para que el
literal `_` siga siendo IDENT, como en Rust, no una keyword global.

| Validación final | Resultado |
|---|---:|
| Rust frontend | **173 PASS, 0 fallos/ignoradas** |
| Rust sema y diferenciales | **91 PASS, 0 fallos/ignoradas** |
| Total Rust disjunto | **264 PASS** |
| Python: reconocedor/inventario/gramática | **25 PASS** |
| Corpus actual | **182/182: 124 aceptados / 58 rechazados** |
| EBNF independiente | **178/178: 120 aceptados / 58 rechazados** |
| Parser-only | **4 aceptados, sin rechazos** |
| Formatter sin exenciones | **124/124** |
| Matriz anterior de ramas vacías | **44/44** |
| Mutaciones de reglas/léxico de pruebas en memoria | **5/5 detectadas: 2/2/4/1/3 casos** |
| Mutaciones estructurales existentes | **4/4 detectadas** |
| Runner / fmt / separación | **exit 0** |
| Clippy frontend all-targets y sema-lib estrictos | **exit 0** |

Clippy sema all-targets estricto sigue en **exit 101** por los mismos 30 dead_code
previos de VM. El resto pasa en otro comando con `-A dead_code`, sin supresiones
al proyecto. No se presenta ese Clippy estricto como aprobado.

Son **dos tests Rust nuevos**, no 22: las fuentes amplían agregados existentes.
Python añade cuatro (21 → 25). No se suman repeticiones ni entradas de matrices
como tests adicionales.

## 1. Dos formas distintas, no una nueva sintaxis

El [plan previo](plan-ebnf-desestructuracion.md) delimita el incremento. Se
verificaron 724 hashes del inventario acotado anterior antes de editar.

Declaración actual:

```lumen
sea a, sea b = (1, 2);
entero a, _, sea c = datos;
```

Cada destino declarado lleva tipo o sea/let, incluido el primero, salvo `_`
desnudo en posiciones posteriores. **`sea a, b = datos;` sigue rechazado**:
se documenta la implementación actual, no se aprueba esta sintaxis como diseño
futuro ni se implementa inferencia nueva.

Reasignación actual:

```lumen
a, b = (1, 2);
a, _, c = datos;
_, b = datos;
```

Exige dos o más identificadores simples. Los destinos parentizados, campos e
índices dentro de esta forma múltiple permanecen rechazados en las fuentes
contrastadas. Esto no prohíbe las asignaciones simples a campo/índice ya cubiertas.
No se añade una reescritura para aceptar destinos anidados.

## 2. `_` conserva su categoría y los metadatos de destinos

El lexer Rust siempre trata `_` como IDENT. El reconocedor independiente reserva
por defecto los literales de sus reglas; al introducir `"_"` se añadió sólo esa
ortografía al conjunto contextual de IDENT del **verificador Python**. No cambia
el lexer de producción ni su tabla de keywords.

Los contratos AST manuales distinguen:

- Decl::Destructure frente a Stmt::Destructure;
- orden y nombres de los destinos, sin eliminar `_`;
- `Some(Type::Entero)`, `Some(Struct("Infer"))` y `None`;
- el primer `sea _` y un `sea _` posterior conservan Some(Infer), mientras un `_`
  desnudo de la cola declarativa conserva None;
- en reasignación, todos los destinos conservan None, incluido `_`;
- valores Tuple anidados con sus elementos en orden.

No se interpreta esa distinción como prueba de descarte semántico correcto ni
como permiso de asignar a cualquier nombre. Aridad, tipos, bindings, propiedad,
asignabilidad y C0 quedan fuera.

## 3. Tupla valor, no tipo de tupla ni patrón más amplio

La EBNF ordinaria incorpora `tuple_expr` con al menos dos expresiones, anidación
y coma final opcional contrastadas:

```lumen
sea a, sea b = (1, (2, 3));
a, b = (1, 2,);
```

Esto permite describir las fuentes existentes con Expr::Tuple. No se introduce
un nodo nuevo ni se implementa sintaxis; el parser/formatter ya las procesaban.
La coma final de tupla no vuelve opcional una coma de argumentos de llamada.

`tuple_expr` usa expression ordinaria. **No se reutiliza en pattern_primary**:
el contexto de match continúa recursivamente sin BitOr. Las pruebas previas de
`|` en agrupación, llamada, lista y campo siguen pasando. Tampoco se reutiliza
control_pattern como valor ordinario, que debe conservar sus operadores.

Tuplas unitarias/vacías, tipos de tupla, arrays C tras el nombre y tipos/contextos
más amplios no quedan certificados. Se mantiene la advertencia anterior sobre
el riesgo del formatter en tuplas unitarias; no se añade aquí una prueba de esa
forma ni una exención para hacer pasar una entrada aceptada.

## 4. Comparación exacta y reclasificación

- **182/182 registros completos del parser idénticos** baseline/final: AST con
  spans, tokens, errores léxicos, diagnósticos completos y contador suprimido.
- Los **160 registros previos** también son idénticos a 3.102.11.
- **124/124 observaciones completas del formatter idénticas** entre etapas;
  las 112 previas coinciden exactamente con la entrega anterior.
- Los **154 resultados EBNF previos** se mantienen exactos.
- Sólo dos casos anteriores cambian de ámbito: desestructuracion y
  desestructuracion_sin_tipos pasan a subset, manteniendo aceptación/rechazo,
  códigos, fuente e ida/vuelta. Los 22 nuevos pasan después a subset: son
  **24 reclasificaciones desde baseline, no 24 fuentes nuevas**.

Quedan cuatro casos parser-only, todos aceptados: tipos_anidados, comprehension,
consulta y control_iflet_or_agrupado. Este último binding `(a | b)` sigue siendo
válido en Rust aunque no entre en el subconjunto EBNF de patrones.

El inventario mantiene **56 métodos/20 familias**, con enlaces y límites revisados
para variables/desestructuración y tuplas primarias. No es cobertura ejecutada
ni certificación integral. El reconocedor tampoco construye AST: los contratos
manuales Rust y los snapshots completos son comprobaciones complementarias.

## 5. Sensibilidad y regresiones

Cinco regresiones ensayadas en memoria, sin escribir originales:

| Regresión | Casos que detectan el cambio |
|---|---:|
| Permitir cola declarativa sin tipo/sea | 2 |
| Permitir campo/índice como destino múltiple | 2 |
| Omitir tupla valor | 4 |
| Omitir `_` desnudo en cola | 1 |
| Convertir `_` en keyword del lexer de pruebas | 3 |

Cada una exige un caso centinela y ausencia de errores del reconocedor. El quinto
ensayo restaura también el conjunto contextual en memoria. Los hashes de EBNF y
verificador quedan iguales durante la sensibilidad. No es detección universal.

Se repiten ambos diferenciales, sus guardas y trece informes de loader, 91 tests
de sema y cuatro mutaciones estructurales sin diferencias inesperadas. El runner
borra/exige ahora **catorce informes frontend frescos**. Las referencias congeladas
y manifests siguen intactos; no se retiran ni se regeneran sus hashes. El loader
congelado aún comparte una dependencia de visibilidad: el oráculo nativo separado
complementa esa limitación, sin prueba universal.

## 6. Evidencia disponible y reproducción

Se repusieron los **15 artefactos loader de 3.102.11** desde su respaldo comprimido
ya entregado, verificando byte por byte los **85 hashes** de aquel manifiesto.
No se regeneró ni reatribuyó un log histórico. La ausencia histórica de 3.102.10
sigue declarada y no se reconstruye su log. La evidencia actual del loader también
se conserva en un respaldo comprimido verificable/restaurable por hash.

Desde la raíz, con Python y Cargo en PATH:

```sh
python3 docs/desarrollo/resultados-ebnf-desestructuracion/validar-suite.py
python3 docs/desarrollo/resultados-ebnf-desestructuracion/comparar.py
python3 docs/desarrollo/resultados-ebnf-desestructuracion/sensibilidad.py
```

[Índice de evidencia](resultados-ebnf-desestructuracion/README.md): baseline antes
de reglas, final, comparadores, sensibilidad, versiones, fuentes, auditoría,
parche inverso y manifiesto. No se sobrescriben las fotografías históricas.

**Fase 1b abierta.** Siguiente: tipos y léxico contextual, incluido `>>`, con sus
propios casos antes de ampliar reglas. Siguen también comprensión/consulta,
interpolación y límites de patrones/tuplas. Después, can_assign/unificación,
fixpoint y VCS/CI real. Sin sintaxis nueva, C0, inferencia, transferencia,
ediciones, gramática integral certificada, workspace completo, nueva matriz
multibackend, sanitizadores, benchmarks, fixpoint, CI remoto, commit/PR,
release estable, sellado ni subida a Drive.
