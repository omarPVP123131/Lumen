# Ajuste previo a la corrección — literales NUL (0011)

La prueba adicional de IP literal `127.0.0.1<U+0000>invalida` descubrió truncamiento silencioso: VM/JIT retornaron TCP_DIRECCION, C/Cranelift/LLVM conectaron a la dirección prefijo. Evidencia original: 322 PASS, 3 FAIL; no es un pase ni se borra al cambiar el contrato.

El lenguaje no prometía soporte general de NUL en texto (contratos HTTP/unión de rutas e informe de estabilización); la conversión UTF-8 desde bytes ya rechaza U+0000. No se introduce soporte parcial de cadenas binarias ni una transformación del destino IP. Corrección mínima: el lexer común rechaza cualquier literal textual con U+0000 (ordinario o interpolado, incluido un NUL real después de una barra invertida) con E096 **antes de ejecución o generación de artefactos**, en los cinco motores. Datos binarios siguen representándose mediante listas de bytes, donde cero es válido.

Este ajuste convierte un caso que antes divergía en una entrada textual explícitamente no admitida por el frontend común. La prueba negativa exige exit no cero, E096, ninguna impresión centinela y ningún binario generado; no acepta un error TCP de transporte ni una conexión exitosa. Se preserva el fixture y resultado original por separado. Añadir pruebas lexer positivas Unicode/bytes cero y negativas de los cuatro caminos.

Alcance limitado: no promete soporte de NUL introducido por archivos, FFI o cualquier futura API dinámica de texto, ni corrige toda representación C de strings. Esas entradas siguen fuera del contrato de texto; nunca describir esta corrección como soporte general de NUL o auditoría universal de todas las APIs de strings.
