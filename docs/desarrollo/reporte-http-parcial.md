# Avance parcial de auditoría HTTP

> Etapa histórica: el cliente nativo se implementó después. Estado vigente en `contrato-http-nativo.md` y `reporte-http-nativo.md`. Se conservan las cifras y carencias de esta etapa como historial.

Continuación de la estabilización base y del cierre de helpers/rutas. VERSION permanece en 3.100.0. No hay publicación ni actualización de Drive.

## Fallos corregidos

1. `http_obtener` / `http_enviar` anunciaban `resultado<texto,texto>`, pero VM entregaba texto sin `exito` y el analizador tipaba los intrínsecos como texto. Ambos niveles ahora concuerdan.
2. `into_string().unwrap_or_default()` ocultaba fallos de lectura como cuerpos vacíos. La lectura ahora propaga error, detecta truncamiento y exige UTF-8 válido.
3. La petición carecía de un límite deliberado de cuerpo y un plazo acotado de cliente. Se establecen 1 MiB y 10 segundos, con la limitación DNS documentada.
4. Los builds nativos no tenían cliente HTTP equivalente; C no debía presentarse como alternativa con «soporte completo». Los tres backends nativos ahora se rechazan con E094 antes de generar archivos. Esto es una corrección de diagnóstico, **no una implementación HTTP nativa**.
5. El test histórico HTTP descartaba el resultado y dependía de un sitio externo. Ahora tiene una aserción determinista y las pruebas funcionales se hacen con servidores locales.

## Contrato y pruebas focalizadas

El contrato completo de esta corrección, sus cambios observables y las carencias restantes están en [contrato-http-parcial.md](contrato-http-parcial.md).

- Tests unitarios HTTP: **10 PASS**. Incluyen GET vacío/Unicode/límite exacto, POST con cuerpo real, límite+1, truncamiento, UTF-8 inválido, errores de estado, Location no seguido, chunked y plazos antes/durante lectura.
- Tests de integración CLI: **2 PASS**. Internamente verifican ocho casos en VM y modo JIT (16 ejecuciones) y cuatro formas de llamada por tres backends nativos (12 rechazos esperados), sin salida generada.
- Un PASS del test de rechazo significa diagnóstico correcto. **C, Cranelift y LLVM siguen NO SOPORTADO para cliente HTTP**.
- No se usaron sitios externos en los tests HTTP. Se restauraron las herramientas de compilación y se descargaron sus dependencias para esta ronda; eso no es una prueba de red del lenguaje.

## Regresión general

Validación nueva, con evidencias en `resultados-http-parcial/`:

| Comprobación | Resultado |
|---|---|
| Workspace completo | **1235 PASS, 0 FAIL, 0 ignorados** |
| Matriz base de nueve positivos y un rechazo esperado × cinco modos | **50 PASS, 0 FAIL, 0 NO EJECUTADO** |
| Clippy workspace/all-targets con `-D warnings` | **PASS** |
| Clippy CLI/VM legacy/all-targets con `-D warnings` | **PASS** |
| Tests legacy seleccionados | **17 PASS**, no suite legacy completa |
| Formato / verificador estático de separación | **PASS** |
| Tests de empaquetado | **4 PASS** |

Los diez unitarios y dos tests CLI HTTP están incluidos en los 1235; no se suman otra vez. Los 50 casos de la matriz base son regresiones generales, **no 50 éxitos HTTP nativos**. Se conservan avisos Cargo de dependencias de manifiesto no utilizadas, aunque Clippy no emite errores.

CLI de la matriz: SHA-256 `6d8bbf04ff4a5ce06ba241409e6097d245a965b13239741c93585ea38716c82c`, estándar, debug, Linux x86_64. Rust 1.100.0, GCC 14 y Clang 19 instalados para la ejecución local. No se genera ni publica un nuevo paquete binario en esta ronda.

## Pendientes y exclusiones

Estado/cabeceras accesibles, límite/plazo configurables desde la API, servicio HTTP nativo, HTTPS probado con CA local, política de proxies/destinos/credenciales y cancelación siguen pendientes. Las pruebas locales no certifican Windows/macOS, TLS, toda la API TCP ni el servidor HTTP. No se implementaron conexiones opacas en esta ronda.

La suite externa de 37 secciones/84 aserciones sigue **NO EJECUTADA**. El modo JIT se ejecutó, pero no se instrumentó si hubo compilación JIT efectiva o fallback para cada llamada. No se declara cerrada la auditoría de red.
