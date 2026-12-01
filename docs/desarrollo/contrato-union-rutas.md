# Contrato de unión de rutas

API pública: `sistema_path_unir(a, b)` / `sistema_path_join(a, b)`. Los intrínsecos de implementación `__ruta_unir` / `__path_join` reciben igualmente dos textos.

## Reglas comunes

- Es una operación **léxica**, no un acceso al sistema de archivos.
- No resuelve el directorio actual, enlaces simbólicos, permisos ni existencia.
- No elimina componentes `.` o `..`, ni normaliza separadores interiores.
- Si un componente está vacío, devuelve el otro sin añadir un separador.
- Una ruta independiente en el segundo argumento sustituye la base, según las reglas de plataforma de abajo.
- Conserva los caracteres Unicode de los componentes.
- El resultado es texto: los límites de longitud y permisos de una futura operación de disco son responsabilidad de esa operación.
- La llamada requiere dos textos. Una aridad incorrecta produce diagnóstico; tipos no textuales producen error, no una conversión silenciosa.
- No se promete soporte general de U+0000/NUL en el lenguaje ni en el runtime nativo. No usar NUL en rutas.

## POSIX

Separador añadido: `/`. Una barra invertida forma parte del nombre, no es un separador POSIX.

| a | b | resultado |
|---|---|---|
| `a` | `b` | `a/b` |
| `a/` | `b` | `a/b` |
| `a` | `/b` | `/b` |
| `a` | `../b` | `a/../b` |
| vacío | `b` | `b` |
| `a` | vacío | `a` |

## Windows

Reconoce `/` y `\` como separadores. Cuando necesita añadir uno, utiliza `\`. No reemplaza los separadores que el usuario ya haya escrito.

- Un segundo argumento con unidad, por ejemplo `D:\b` o `D:b`, sustituye la base y se conserva tal cual. `D:b` sigue siendo relativo al directorio de esa unidad; no se transforma en absoluto.
- Una segunda ruta UNC sustituye la base.
- Si el segundo argumento empieza por un solo separador, conserva la unidad de la base, o su prefijo UNC servidor/recurso si está completo; sustituye el resto.
- Una base compuesta solo de unidad, como `C:`, no recibe un separador adicional: unir `C:` y `b` devuelve `C:b`, no `C:\b`.
- Las rutas especiales de dispositivo `\\?\...` y `\\.\...` **no están soportadas por esta API**: producen un error explícito en el estilo Windows. No se reinterpretan silenciosamente como rutas normales.

Ejemplos:

| a | b | resultado |
|---|---|---|
| `C:\a` | `b` | `C:\a\b` |
| `C:\a` | `\b` | `C:\b` |
| `C:\a` | `D:\b` | `D:\b` |
| `C:` | `b` | `C:b` |
| `\\srv\share\dir` | `\b` | `\\srv\share\b` |
| `a/` | `b` | `a/b` |

## Implementación y prueba

- VM: `crates/lumen-vm/src/native_paths.rs`.
- C/Cranelift/LLVM: helper del runtime C compartido, con la misma selección de estilo.
- Regresión de fuente: `fuzz/estabilizacion/rutas_unir.nv`.
- Tests Rust verifican ambos estilos, incluidos los rechazos de dispositivo.
- Un harness C verifica ambos estilos y la barrera de reflexión privada sin acceder a rutas reales.

Ejecutar el estilo Windows en Linux prueba el algoritmo léxico; **no prueba Windows, sus bibliotecas, su sistema de archivos ni las toolchains de esa plataforma**. El runner de regresiones usa el estilo nativo del host; no es un verificador de cross-compilación.
