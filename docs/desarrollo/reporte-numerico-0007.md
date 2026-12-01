# 0007 — Torture numérico: hallazgos y cierre

Revisión de desarrollo `3.100.0-dev.0007-torture-numerico`. VERSION sigue en **3.100.0**; no release ni certificación total del lenguaje.

## Alcance

Primer bloque de ampliación Torture después de 0006: enteros disponibles, wrap/overflow/underflow, división/resto, desplazamientos, máscaras y conversiones. [Contrato y reproducción](contrato-numerico.md).

Ocho programas nuevos × cinco motores = **40 ejecuciones nuevas**. Son programas con múltiples entradas y resultados esperados calculados independientemente, no 40 casillas del catálogo ni una afirmación de exhaustividad.

## Fallos encontrados y correcciones

| Hallazgo reproducible | Capa | Corrección |
|---|---|---|
| 1<<64 devuelve 1 y 1>>−1 devuelve 0 en nativos; VM/JIT lanzan | Optimización/AOT/runtime | Contador 0..63 comprobado. Los shifts AOT pasan por el runtime validado; se desactiva su fusión no comprobada y se actualiza el análisis de funciones/instrucciones que pueden lanzar. |
| −8>>2 produce 4611686018427387902 en Cranelift | AOT Cranelift | Extensión de signo a través del mismo helper; no desplazamiento lógico unsigned. |
| Extracciones/retornos de i64 en C pasan por f64 y pierden bits; MAX/1 y MIN/3 divergen | AOT C/puente runtime | `_asi` conserva i64 exacto y convierte f64 con saturación sin cast fuera de rango. Sustituye el rodeo por `_asf` en extracción de enteros generada. |
| `~MAX` sobre elementos de lista da MAX en nativos | Runtime compartido | Complemento usa extracción entera exacta, no double intermedio. |
| Módulo literal de un negativo se pliega con `%` truncante | Optimizador IR | `rem_euclid`, igual que VM y operadores dinámicos; −17%5=−17%−5=3. |
| 1.5/0.0 y 0.0/0.0 literales se convierten en inf/NaN en vez de lanzar | Optimizador IR | No plegar división por ±0.0, también en combinaciones mixtas. La validación runtime sigue siendo observable. |
| Suma/resta/multiplicación enteras en `_bin`/`_arith` dependen de overflow signed de C | Runtime C | Operaciones unsigned y reinterpretación al resultado signed de 64 bits, como el wrap de VM. |

Se conserva `antes.json` con el diagnóstico original de shifts/overflow/conversiones. La primera ampliación hizo visibles además los errores de división/máscaras; el JSON fallido también se preserva. La prueba antigua `matematica_limites.nv` obtenía infinito por `1.0/0.0` literal y dependía del bug de plegado: ahora genera infinito por overflow de multiplicación decimal y conserva el mismo oráculo de saturación. Se mantiene el log del fallo preliminar para no ocultar esa corrección del fixture.

No se cambió el contrato para aceptar la salida errónea de la mayoría de los motores. Se verifican stdout exacto, exit, stderr y límites, además de la paridad.

## Validación

- Ocho programas numéricos, **40 PASS / 0 FAIL**, VM/JIT/C/Cranelift/LLVM.
- Los mismos ocho, C `--sanitize`, **8 PASS / 0 FAIL**, ASan/UBSan sin diagnósticos. Leak detection desactivada explícitamente; no prueba ausencia de fugas. Plazo 90 s por subproceso, sin límite virtual incompatible con ASan.
- Tres tests permanentes de paridad con oráculos literales: shifts/rango/error, extracción i64/módulo, división decimal por cero. Tres tests unitarios del optimizador.
- Workspace final: **1271 PASS / 0 FAIL / 0 ignorados**. Las seis nuevas pruebas Rust están incluidas en ese total.
- Regresiones: paquetes CLI 17, herramientas 27, base 55, cabeceras HTTP 145, respuesta HTTP 165, opciones HTTP 130 y HTTPS 55 PASS. Formato, Clippy y separación exit 0; quedan los avisos de manifiesto Cargo registrados, no salida supuestamente libre de warnings. Empaquetado Python: 4 PASS.
- Torture conjunto: **105 ejecuciones PASS / 0 FAIL**; catálogo **584 casillas: 109 PASS, 0 FAIL, 39 NO SOPORTADO, 42 NO APLICA y 394 NO EJECUTADO**. Frente a 0006 son 30 casillas con nueva evidencia y diez anchos reclasificados explícitamente, no 40 casillas ejecutadas adicionales.
- Evidencias finales: `resultados-numerico-0007/README.md` y JSON persistidos. CLI SHA-256 `d00dbbaf983b207e94297778d9c023268bd62c0fedd8ff47e402623ae83f7626`; los resultados finales identifican ese mismo binario. Los diagnósticos preliminares conservan sus propios hashes y no se confunden con el cierre.

## Interpretación del catálogo

Las etiquetas i64 y f64 son representaciones de `entero/integer` y `decimal/float`, no sintaxis nueva. Diez anchos/signos independientes no disponibles se clasifican NO SOPORTADO con razón explícita. Eso no es ejecución aprobada y no reduce el pendiente haciéndose pasar por cobertura.

La tabla de shifts cubre siete patrones con los 64 contadores válidos; los inválidos incluyen negativos y extremos i64. Las tablas de enteros usan precisión arbitraria Python. No se ejecutan los 2^64 valores posibles ni todas las plataformas.

Las comparaciones decimales usan valores binarios exactos y casos concretos sobre el límite 2^53. No certifican subnormales, todas las variantes de NaN, locale, todas las funciones matemáticas ni IEEE-754 exhaustivo. Rotaciones/zero-extension tipadas independientes no se inventan como capacidades nuevas.

## Entrega y siguiente bloque

Fuentes limpias, contrato, tests y evidencias en snapshot separado de Drive, carpeta `3.100.0-dev.0007-torture-numerico`; 0001–0006 no se sobrescriben. El índice vivo se actualiza después del sellado, no dentro de un ZIP ya publicado.

Siguiente bloque autorizado: arrays/strings/scopes/referencias/errores, corrigiendo divergencias antes de pasar a concurrencia y después fuzz/cargas. **TCP opaco y servidores todavía no implementados**. OOM/1 GB/una hora requieren entorno dedicado. Clases/interfaces/GUI siguen diferidas. CI remoto y Windows/macOS no ejecutados en este cierre.
