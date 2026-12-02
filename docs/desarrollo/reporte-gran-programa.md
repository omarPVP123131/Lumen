# Reporte externo del gran programa: diagnóstico y corrección parcial

Estado: cambios sin publicar sobre fuentes 3.100.0. VERSION no se ha incrementado.
Los paquetes previamente entregados no contienen estas correcciones.

## Reproducciones y estado

| Hallazgo | Reproducción con el ejecutable 3.100.0 entregado | Estado en fuentes |
|---|---|---|
| Escritura prestado mut con otro argumento que consulta un campo | VM/JIT imprimen 1; AOT C imprime 0 | Corregido y con regresión |
| Binding de patrón v afecta a prestado mut v de otra función | VM/JIT fallan con StructGet requires struct value; C también falla | Corregido y con regresión |
| codigo(t[r.pos]) con lista de enums | AOT C falla al inicializar long long con Val | Corregido y con regresión |
| ordenar_por descendente | [10,30,20] permanece 10,30,20 | Confirmado; pendiente |
| comptime con función cuad(7) | E090 | Confirmado; pendiente |
| Cranelift AOT e importar texto.nv | Builtin __desde_utf8 no soportado | Confirmado; pendiente |
| es_digito local e importación de texto.nv | La versión propia que acepta punto devuelve false sin diagnóstico | Confirmado; pendiente |
| Cast de texto a decimal y nombres públicos de conversión | "12.5" y "no-numero" como decimal dan 0; a_decimal/a_entero producen E042 | Confirmado; pendiente |

La reproducción de índice con lista de enteros no falló; con lista de enums sí. Es importante conservar este tipo en la regresión.
No se ha comprobado aquí la comparación histórica con 3.94.24 ni los tiempos del programa externo.

## Cambios

- `crates/lumen-aot/src/lib.rs`: el wrapper gv → parámetros C conserva T_PTR para argumentos Val, en vez de desreferenciar y perder el write-back. El receptor desreferencia en sus lecturas.
- El camino clásico de llamada consume siempre el retorno Val del wrapper, incluso cuando la función nativa interna retorna i64.
- `crates/lumen-ir/src/builder.rs`: bindings y temporales de patrones usan StoreLocal. Cada brazo tiene un ámbito propio, que se cierra también si falla una guarda. Se conserva el ámbito interior del cuerpo para sus posponer/defer.
- Cuatro fixtures en `fuzz/regresiones3101/` y cuatro pruebas `test_reporte_` en `crates/lumen-aot/tests/debug_and_proptest_fuzz.rs`.

## Validación

- `cargo test --workspace -j1`: **1214 pruebas aprobadas, 0 fallidas**.
- Cuatro regresiones específicas aprobadas, con oráculos de salida explícitos.
- Los cuatro fixtures se ejecutaron mediante CLI en VM, JIT, AOT C y AOT Cranelift: salida idéntica por fixture (16 ejecuciones).
- Prueba ampliada: referencias delegadas, contador tanto de éxitos como de fallos, patrones con uno y dos payloads, guarda rechazada y sombreado exterior intacto; salida esperada 5, 1, 6.
- rustfmt --check sobre los tres archivos Rust modificados: correcto.
- LLVM AOT no validado en esta corrección: clang no instalado. Las pruebas existentes omiten condicionalmente ese backend.
- No se ha ejecutado el gran programa completo de 84 aserciones ni una nueva campaña de fuzzing de release. Los mínimos y la suite no sustituyen esa validación.

## Advertencias para una próxima publicación

No afirmar que todos los hallazgos están resueltos. La ordenación silenciosamente omitida y el cast que devuelve cero requieren corrección o un diagnóstico explícito antes de prometer soporte.
El programa externo debería verificar también el total de aserciones esperado, no solo mal == 0. Esa comprobación complementaria no sustituye corregir el compilador.
No sobrescribir ni presentar como corregido el paquete Linux 3.100.0 ya entregado.
Los logs, reproducciones auxiliares y compilación de diagnóstico se mantienen fuera de los fuentes, en caché local.
