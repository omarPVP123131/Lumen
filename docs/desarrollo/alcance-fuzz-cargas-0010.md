# Alcance 0010 — fuzz reproducible y cargas acotadas

Posterior al snapshot inmutable 0009; VERSION 3.100.0. Estado: abierto.

## Objetivo y oráculos

1. Corpus de frontend: entradas aleatorias de tokens/texto/Unicode, truncamientos y nesting acotado. Ejecutar `check` en procesos aislados; aceptar únicamente exit normal 0/1 para entradas sin oráculo de validez, sin panic/crash/timeout. Fixtures válidos e inválidos conocidos tienen además oráculo de aceptación/rechazo. No denominar esto corrección completa del diagnóstico, fuzz de bytecode o cobertura libFuzzer.
2. Dieciséis semillas consecutivas, generador determinista de programas válidos: expresiones integer i64, control, listas/copia, closures y errores/préstamos. Oráculo Python independiente, escrito junto al generador antes de ejecutar. VM/JIT/C/Cranelift/LLVM deben dar exit 0, stderr vacío y stdout exacto del oráculo. No usar consenso de motores como verdad.
3. Cargas mayores pero limitadas: millón de iteraciones y llamadas, búsquedas/ordenación/criba/matrices y fuente de mil líneas, con resultados calculados en Python. No un benchmark release ni extrapolación a tamaños no ejecutados; la carga y número exactos se conservan en cada fuente.

## Presupuesto y fallos

CPU 30 s, virtual 768 MiB, archivo 32 MiB, wall 35 s por proceso, `MALLOC_ARENA_MAX=2` declarado. Un proceso a la vez por runner, sin reservar 1 GB ni pruebas de una hora/OOM. Compilación y ejecución tienen registros separados. Directorios de resultados nuevos para no mezclar pasadas. Todos los fuentes, semillas, hashes y transcript se conservan; ejecutables/cachés fuera del repo.

Los fallos no se eliminan del corpus para obtener verde. Reproducir, reducir y corregir antes de continuar, con regresiones permanentes cuando sea fallo del proyecto. Si es generador inválido, documentarlo y corregir el generador sin llamar PASS a la pasada inicial. Un timeout esperado se prueba en caso aislado explícito, no se confunde con un cuelgue del compilador.

## Cierre previsto

Pruebas unitarias del generador/oráculo/runner; corpus frontend, semillas y cargas en cinco modos; sanitizer C de los nuevos programas acotados; regresión previa, workspace/fmt/Clippy/separación/empaquetado. Matriz distingue ejecuciones concretas, robustez aleatoria y casillas. Guardar evidencia y snapshot propio 0010 en Drive, sin sobrescribir 0009.

## Exclusiones explícitas

LibFuzzer prolongado, entradas de 100 MB, bytecode malicioso/inválido, stack overflow, recursión no acotada, OOM, fugas/carreras/seguridad universal, throughput release, CI remoto y otras plataformas no quedan certificados. Fuzz superficial no convierte toda la sección 25 en PASS. Después: TCP opaco con bytes/EOF/timeout/cierre; servidores TCP y después HTTP mínimo. Clases/interfaces/GUI diferidas.

## Hallazgo y ajuste de implementación autorizado por este alcance

La carga original de millón de llamadas materializa antes un rango de millón de enteros. Tres nativos agotaron wall 35 s: el IR usaba `ArrayPush` genérico, que copia toda la lista en cada paso. Se corrige la construcción del rango con un temporal local exclusivo y `ArrayPushVar`, cuyo crecimiento existente es amortizado; no se cambia el contrato genérico por valor de `ArrayPush`. Se corrige también su delta de pila AOT a -2, consistente con consumo de receptor+valor ya implementado. La nueva novena carga/regresión verifica rangos vacíos, negativos, inclusivos, copias, recursión, anidamiento y error capturado. Conservar los tres timeouts antes de corregir; no bajar millón a un tamaño que oculte el coste cuadrático.
