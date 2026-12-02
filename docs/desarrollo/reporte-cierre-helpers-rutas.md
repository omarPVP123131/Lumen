# Cierre de helpers privados y unión de rutas

Continuación del informe histórico `reporte-separacion-estandar.md`. No constituye publicación ni ejecución de la suite externa completa.

## Cambios

1. **Helpers nativos privados:** el loader estándar reserva y baja las declaraciones internas de las implementaciones oficiales a nombres no accesibles al usuario. E093 rechaza el acceso directo, con alias o como referencia. Las fachadas oficiales TUI conservan su acceso sin transferirlo al usuario. El parser reserva los nombres bajados y el runtime impide su invocación mediante despacho por nombre.
2. **Unión de rutas:** `sistema_path_unir` y su alias inglés usan el estilo del host. VM y runtime C compartido implementan el mismo contrato léxico, detallado en `contrato-union-rutas.md`.

Los FAIL originales se conservan en `resultados-separacion/`; no se altera su resultado histórico.

## Validación de esta continuación

- Workspace: **1223 PASS, 0 FAIL, 0 ignorados**.
- Matriz de fuente: **50 PASS, 0 FAIL, 0 NO EJECUTADO**: nueve casos positivos y un rechazo esperado, cada uno en VM, modo JIT, C, Cranelift (opción `rust`) y LLVM.
- El caso negativo requiere E093 antes de generar código; no se ejecuta ninguna lectura de dirección arbitraria.
- Los tests de rutas Rust y C ejercitan estilos POSIX y Windows sobre Linux.
- Legacy seleccionado: **17 PASS** (no toda la superficie legacy).
- Clippy estándar y legacy con `-D warnings`, formato y verificador estático de separación: **PASS**. Cargo sigue avisando de dependencias de manifiesto no utilizadas; no se ocultan esos avisos.
- Tests de empaquetado: **4 PASS**. Paquete QA debug real: 336 archivos con hashes y permisos comprobados, `legacy=false`, sin directorios legacy/web. La unión de rutas desde el paquete extraído pasó en los cinco modos. Es un artefacto temporal de QA, no una entrega release; su copia documental precede al cierre de este informe.
- Check del crate WASM archivado sobre el host: **PASS**; no es prueba de navegador ni WASI.
- Evidencias persistidas: `resultados-cierre-helpers-rutas/`. SHA-256 del CLI de la matriz: `c8ba664e8a4a30e121b0fa918eca6668bd129497f6c4805aef5cc8e294ccbdb2`.

## Límites

- No se ejecutó Windows ni macOS. Simular reglas de Windows no certifica sus toolchains ni sus APIs de archivos.
- El modo JIT no instrumenta qué funciones se compilaron realmente frente al fallback.
- El cierre de visibilidad no es una sandbox de bytecode, host Rust, red, procesos o archivos.
- Los contratos de recursos opacos y la corrección/portabilidad de sistema, SQL y GUI siguen sujetos a auditoría. `_fullpath` y otras operaciones específicas no quedan certificados por la unión léxica.
- Clases/interfaces y GUI siguen en la etapa posterior acordada.
- Suite externa de 37 secciones/84 aserciones: **NO EJECUTADA**.
- Sin incremento de versión, publicación ni subida a Drive.
