# 0014 — memoria, valor, referencia y transferencia: alcance previo al código

Autorización: cerrar el contrato, auditar y corregir la implementación, probar cinco motores con presión acotada y ejecutar la regresión completa antes de sellar/Drive. Base inmutable: `3.102.0-dev.0013-http-servidor`. Estado inicial: **auditoría; ninguna corrección nueva validada**.

## Orden obligatorio

1. Inventariar sintaxis y semántica reales de asignación, parámetros/retornos, compuestos anidados, patrones, referencias mutables/inmutables, capturas, errores, hilos/canales y recursos opacos. Distinguir sema estático, IR y runtime.
2. Escribir contrato de comportamiento observable y matriz de compatibilidad antes de corregir código. No equiparar copia interna/COW con alias observable. No renombrar `dueno` mecánicamente ni inventar palabras clave. Su grafía existente se documenta como compatibilidad, no elección terminológica final.
3. Añadir pruebas con expectativas explícitas independientes (no usar VM como único oráculo). Preservar cada fallo antes de reparar. Cambios incompatibles o sintaxis nueva requieren decisión explícita, no una reinterpretación silenciosa del alcance.
4. Corregir fallos acotados; comprobar VM, JIT, C, Cranelift y LLVM, core/lifetime/GC y C ASan/UBSan sin leak detector.
5. Regresión completa anterior, auditoría de VERSION/Cargo.lock/paquete, informe/evidencia; sólo entonces snapshot inmutable propio y Drive. No modificar 0001–0013.

## Contrato objetivo

Gestión automática con control explícito de valor, referencia y transferencia, sin punteros ni liberación manual públicos. Definir qué se copia, qué se comparte, qué se invalida y cuánto dura un préstamo, incluso ante retorno/error/captura. Recursos opacos conservan identidad compartida documentada; copiarlos no debe duplicar un socket del SO. Transferencia entre heaps/hilos no equivale automáticamente a invalidación estática del emisor.

Primera entrega: estabilizar mecanismos existentes correctamente terminables. Si falta una capacidad elegida para el lenguaje, se registra como pendiente concreta; no se elimina del objetivo de alto nivel ni se finge implementada.

## Versión y límites

VERSION inicial 3.102.0. Si el cierre únicamente corrige comportamiento existente, 3.102.1; si incorpora capacidad compatible nueva, 3.103.0. El número de revisión 0014 es independiente. Fijar la versión al clasificar los cambios, antes de la compilación final.

Sin clases/interfaces/GUI, TLS u otros protocolos nuevos. Sin reescritura global del recolector ni promesa de ausencia universal de fugas, cancelación estructurada/async completo, límite global de RAM, OOM/1 GB/una hora, ThreadSanitizer, CI remoto o certificación multiplataforma. Cargas y límites de presión se fijarán antes de ejecutarlas. Los antecedentes 0008/0009/0011–0013 no sustituyen estas pruebas ni autorizan afirmar una semántica distinta de la que realmente se valida.
