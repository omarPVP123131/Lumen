# Frontera de módulos nativos oficiales

## Regla del lenguaje estándar

El usuario trabaja con APIs LÚMEN de módulos oficiales, no con punteros, alloc/free ni llamadas arbitrarias a bibliotecas C.

El parser estándar rechaza **cualquier identificador `__ffi_*`** con E092: llamadas, alias, declaraciones y accesos a campos. No basta con ocultarlo dentro de una función. Texto y comentarios que mencionen esos nombres no son operaciones y no se bloquean.

`--features legacy` es opt-in de compilación. En ese binario se conserva la sintaxis histórica. No es un modo que un programa estándar pueda activar mediante un import, una variable, `-L` o una directiva del lenguaje.

## Implementación interna que se conserva

Los módulos actuales `sistema.nv`, `sql.nv`, `tui_core.nv` y `gui.nv` aún implementan parte de sus operaciones mediante FFI. No se les retiró ese mecanismo a ciegas, porque rompería dependencias del alcance retenido.

El loader solo concede el permiso interno al **importar una implementación cuyo nombre y contenido completo coincidan con los incluidos en el compilador construido**. Llamar `sistema.nv` a otro archivo, colocarlo bajo una carpeta llamada stdlib o añadirlo a `-L` no lo convierte en oficial. Copiar sin alterar un módulo aprobado conserva su identidad; no concede permiso al código importador ni a otros archivos que lo acompañen.

El programa principal nunca recibe ese permiso, aunque se le dé la ruta de un módulo oficial. Una modificación de una implementación privilegiada requiere revisar el módulo y reconstruir el compilador. Esta restricción es deliberada y debe tenerse en cuenta al distribuir actualizaciones independientes de la stdlib. Los módulos de alto nivel sin intrínsecos FFI no requieren aprobación byte a byte.

El permiso del parser expuesto al **host Rust** (`Parser::for_official_module`) es para implementación confiable del compilador. No es una API LÚMEN ni un mecanismo disponible desde fuente del usuario.

## Caché

Un AST parseado con permiso interno no puede reutilizarse para un programa sin él. La caché distingue ruta y modo, verifica también el contenido completo y se limita a 128 entradas. No confía solamente en mtime ni devuelve un AST antiguo si el host pasa nuevos bytes con la misma ruta.

## Visibilidad de la implementación nativa

En el build estándar, las declaraciones de nivel superior cuyo nombre comienza con `_` en las cuatro implementaciones nativas se consideran internas. El loader registra su procedencia y no las exporta con el nombre histórico: las baja a un espacio de implementación reservado (`__nativo_privado_...`), que el código del usuario no puede declarar ni referenciar.

Un uso público del helper histórico `tui_core__leer_dword`, de un alias como `tc__leer_word`, de una referencia de función o de un global privado produce **E093**. No se permite escribir un wrapper en otro archivo para reexportarlo. La comprobación recorre expresiones y scopes, incluidas funciones anónimas, comprensiones, consultas, defaults, guards y cuerpos anidados; las declaraciones y los parámetros propios conservan su precedencia.

Las fachadas oficiales `tui.nv` y `tui_temas.nv` pueden acceder a la implementación core únicamente si se importan con el contenido completo aprobado. Ese permiso no pasa al importador ni a una fachada modificada. No les concede por sí mismo permiso de FFI cruda: ese permiso sigue limitado a las cuatro implementaciones nativas anteriores.

Los callbacks **por nombre** no pueden invocar el espacio privado: `VM::run_function`, la creación de corutinas y los despachos por nombre del runtime compartido de C/Cranelift/LLVM aplican la barrera. Las llamadas internas directas continúan siendo válidas.

La reproducción antes aceptada está ahora en `fuzz/diagnosticos/visibilidad_nativa.nv`, como caso **negativo esperado**. Se verifica su rechazo antes de generar código en los cinco modos. No se ejecuta ninguna lectura de una dirección arbitraria.

Esta es visibilidad de la implementación nativa, no un sistema nuevo y completo de modificadores públicos/privados para todas las clases y módulos del lenguaje. Legacy conserva la superficie histórica por activación explícita.

## Qué NO garantiza

El control de fuente y de reflexión por nombre **no es una sandbox**:

- El runtime conserva operaciones internas nativas necesarias para los módulos oficiales.
- No se valida como seguro el bytecode `.nvc` suministrado externamente. No ejecutar bytecode no confiable.
- El host Rust puede construir AST/IR/bytecode o conceder permisos explícitamente; es parte confiable del sistema.
- No hay aislamiento de sistema de archivos, procesos, red, GUI, archivos nativos ni bibliotecas cargadas.
- No se certifica que todos los módulos aprobados sean correctos o portables. Aprobar identidad y visibilidad **no aprueba su funcionalidad**.
- Los handles enteros y otros contratos históricos de recursos públicos todavía requieren auditoría y sustitución por recursos opacos tipados. La barrera no transforma automáticamente todo acceso nativo en una API segura.

## Pruebas de aceptación incorporadas

1. Parser: FFI directa, alias, declaración y uso anidado se rechazan; texto/comentarios no se confunden con código.
2. Loader: las cuatro implementaciones aprobadas se pueden parsear al importarlas.
3. Un módulo modificado o falso con nombre oficial se rechaza.
4. El programa principal no hereda el permiso de una entrada previa en caché.
5. Nuevos bytes en la misma ruta invalidan la entrada antigua.
6. CLI: los cinco modos rechazan fuente FFI pública antes de generar un ejecutable.
7. Rechazo de helpers privados con alias, referencias, lambdas, consultas, comprensiones y wrappers, preservando scopes propios.
8. Fachadas TUI legítimas resuelven sus accesos sin conceder permiso al usuario.
9. La reflexión VM y el despacho C compartido rechazan el espacio privado.
10. Los ejemplos y pruebas de API FFI histórica se preservan bajo `legacy/`, y sus tests se ejecutan únicamente con opt-in.

La decisión pendiente es reemplazar las interfaces internas todavía frágiles por módulos tipados con contratos y errores uniformes; no volver a presentar FFI arbitraria como una capacidad de alto nivel.
