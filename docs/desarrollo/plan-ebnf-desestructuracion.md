# Alcance previo — desestructuración contrastada sobre 3.102.11

## Objetivo

Continuar fase 1b, una familia por vez. No editar lexer, parser, formatter, AST,
walkers, loader ni referencias. Primero caracterizar sobre Rust/formatter; sólo
después ampliar EBNF mantenida y reclasificar casos. Tipos y léxico contextual
complejos quedan en el siguiente bloque; no se corrigen aquí rarezas del parser.

## Formas y límites previstos

- Declaración: primer destino con tipo o sea/let; los siguientes también llevan
  tipo o sea/let, salvo `_` desnudo. No asumir que `sea a, b` sea válida.
- Reasignación: dos o más IDENT simples, sin tipos. Distinguir Stmt::Destructure
  de Decl::Destructure; no convertir campos/índices o destinos parentizados en
  identificadores para aceptar la fuente.
- Contrastar `_` primero, intermedio, final y con/sin sea. Es IDENT en Rust, no
  keyword global. Si aparece como literal EBNF, preservarlo como IDENT en el
  reconocedor de pruebas, con test de sensibilidad; no cambiar el lexer Rust.
- Valores: expresión ordinaria ya acotada, ampliada con tuplas de dos o más
  elementos para las fuentes actuales, incluida anidación/coma final contrastada.
  No usar tuple_expr ordinaria en patrones de match: allí sigue prohibido BitOr
  recursivo. Tuplas unitarias/vacías, tipos de tupla, arrays C tras nombre y
  destinos anidados/campos/índices quedan fuera de afirmaciones positivas.
- Aceptación sintáctica no certifica aridad compatible, asignabilidad, tipos,
  propiedad, bindings o descarte semántico. No C0 ni nueva sintaxis/inferencia.

## Pruebas antes de reglas

- Verificar 724 hashes base y conservar fuentes/corpus anteriores.
- Conservar 160 observaciones completas previas y caracterizar nuevas ES/EN,
  positivas y negativas, siempre parser-only inicialmente. Todos los aceptados
  deben cumplir ida/vuelta estricta, sin exenciones ni normalización extra.
- Contratos AST manuales: variante Decl/Stmt, nombres/tipos por destino,
  diferencia None/Some(Infer), orden y forma de tuplas. Diagnósticos completos
  antes/después en el snapshot existente, no sólo presencia de códigos.
- Tests EBNF independientes deben fallar antes de ampliar reglas. Sensibilidad
  en memoria: omitir segundo sea/tipo, permitir campo como destino, quitar tupla,
  quitar descarte `_` y convertir `_` en keyword del reconocedor.
- Repetir runner/guardas/diferenciales/mutaciones y calidad. Añadir informes
  frescos de contratos. No regenerar referencias ni sus hashes.

## Evidencia y cierre

Se repusieron los 15 artefactos loader de 3.102.11 desde su archivo comprimido
entregado, verificando los 85 hashes de aquel manifiesto. No es una regeneración
ni una nueva atribución de log histórico. La ausencia de 3.102.10 sigue declarada.
Esta entrega también conservará respaldo comprimido verificable de su loader.

Si pasa el alcance, versionar 3.102.12. Fase 1b sigue abierta: tipos/léxico contextual,
interpolación/consultas y límites de patrones pendientes. Sin gramática integral,
workspace completo, nueva matriz multibackend, fixpoint, CI remoto, commit,
release estable, sellado ni subida a Drive.
