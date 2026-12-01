"""Transcripción normalizada de la suite aportada por el usuario (secciones 0–36).
Cada elemento separado por | corresponde a una casilla del original. No es una
especificación que obligue a ampliar el alcance acordado del lenguaje.
"""
SECCIONES = [
(0, 'Smoke Tests', {'General': 'Hello World|Variables|Constantes|Comentarios|Funciones|Parámetros|Retornos|Scope|Shadowing|Operadores aritméticos|Comparaciones|Booleanos|if|else|while|for|break|continue|Recursión|Arrays|Strings|Structs|Enums|Módulos/imports', 'Ejecutar': 'VM|JIT|Native|Sin std|Con std'}),
(1, 'Tipos numéricos', {'Enteros': 'i8|i16|i32|i64|i128|u8|u16|u32|u64|u128', 'Floating point': 'f32|f64', 'Límites por tipo disponible': '0|1|-1|MIN|MAX|MIN - 1|MAX + 1', 'Verificar': 'Overflow|Underflow|División por cero|Conversión inválida|Truncamiento|Saturación|Wraparound|Error de compilación/runtime correcto'}),
(2, 'Operaciones bit a bit', {'Operaciones': 'AND|OR|XOR|NOT|Shift left|Shift right|Rotaciones|Máscaras|Extracción de bits|Inserción de bits|Sign extension|Zero extension', 'Pruebas': '0|1|Todos los bits en 1|Alternancia 10101010|Shift por 0|Shift por 1|Shift por tamaño del tipo|Shift mayor al tamaño del tipo'}),
(3, 'Control Flow', {'General': 'if|else|else if|while|for|Nested loops|break|continue|Early return|Recursión|Recursión profunda|Muchos branches|Branches anidados', 'Casos extremos': 'Loop de 1000 iteraciones|Loop de 1000000|Loop de 100000000|Loop infinito controlado por timeout|Recursión 100 niveles|Recursión 1000 niveles|Recursión hasta stack overflow'}),
(4, 'Funciones', {'General': 'Función sin argumentos|Un argumento|Muchos argumentos|Retorno simple|Retorno compuesto|Funciones anidadas|Recursión|Recursión mutua|Funciones pequeñas|Funciones enormes|Millones de llamadas|Funciones inlineables|Funciones no inlineables', 'JIT': 'Inlining|Hot function|Hot loop|Deoptimization|Especialización|Código frío/caliente'}),
(5, 'Arrays', {'General': 'Array vacío|Array de 1 elemento|Array de 1000 elementos|Array de 1000000 elementos|Array multidimensional|Array de structs|Array de strings|Indexación|Escritura|Lectura|Iteración|Out-of-bounds|Resize|Copy|Move|Array enorme'}),
(6, 'Strings', {'General': 'String vacío|String ASCII|UTF-8|Unicode|Caracteres especiales|String de 1 carácter|String de 1 KB|String de 1 MB|String de 100 MB|Concatenación|Substring|Comparación|Búsqueda|Reemplazo|Split|Join|Conversión número → string|Conversión string → número', 'Stress': '1000 concatenaciones|100000 concatenaciones|1000000 concatenaciones|Strings creados/destruidos rápidamente'}),
(7, 'Memoria', {'Allocations': '1 allocation|1000 allocations|100000 allocations|1000000 allocations|Allocations pequeñas|Allocations grandes|Allocations aleatorias', 'Liberación': 'Free normal|Free repetido|Double free|Uso después de liberar|Referencia inválida|Memory leak|Fragmentación', 'Stress': '1 MB|10 MB|100 MB|1 GB|Out of memory|Recuperación después de OOM'}),
(8, 'Structs / Objects', {'General': 'Struct pequeño|Struct grande|Struct anidado|Array de structs|Struct con strings|Struct con arrays|Crear/destruir millones|Copy|Move|Referencias|Nested objects'}),
(9, 'Algoritmos — CPU', {'Implementar y ejecutar': 'Fibonacci iterativo|Fibonacci recursivo|Factorial|Ackermann|GCD|LCM|Primalidad|Sieve of Eratosthenes|Sieve of Atkin|Binary search|Linear search|Bubble sort|Insertion sort|Selection sort|Quick sort|Merge sort|Heap sort|Radix sort|Hash table|Mandelbrot|Julia set|Monte Carlo π|N-body|Matrix multiplication|FFT|Convolution'}),
(10, 'Criptografía / Hashing', {'Algoritmos': 'CRC32|MD5|SHA-1|SHA-256|SHA-512|BLAKE2|BLAKE3|AES|ChaCha20', 'Medir': 'MB/s|CPU|RAM|VM|JIT|Native'}),
(11, 'Serialización', {'Formatos': 'JSON parser|JSON generator|CSV parser|CSV generator|INI parser|TOML parser|Binary serialization|Deserialization', 'Casos': 'Archivo vacío|Objeto pequeño|Objeto grande|Arrays enormes|Datos corruptos|Unicode|Deep nesting'}),
(12, 'Filesystem — STD', {'Operaciones': 'Crear archivo|Leer archivo|Escribir archivo|Append|Seek|Truncate|Rename|Delete|Crear directorio|Eliminar directorio|Listar directorio|Obtener metadata|Permisos', 'Tamaños': '0 B|1 B|1 KB|1 MB|100 MB|1 GB', 'Errores': 'Archivo inexistente|Directorio inexistente|Sin permisos|Archivo bloqueado|Disco lleno|Path inválido'}),
(13, 'Filesystem — SIN STD', {'Mecanismos': 'Syscalls|FFI|API mínima del runtime|Primitivas nativas de LÚMEN'}),
(14, 'Procesos', {'Con STD': 'Crear proceso|Ejecutar programa externo|Argumentos|Environment variables|stdin|stdout|stderr|Exit code|Kill process|Wait process', 'Sin STD': 'Syscall/API equivalente|Crear proceso|Ejecutar programa|Comunicación|Exit status'}),
(15, 'Networking', {'TCP': 'TCP client|TCP server|Connect|Accept|Send|Receive|Disconnect', 'UDP': 'UDP sender|UDP receiver|Packet loss|Large packets|Many packets', 'Protocolos': 'HTTP client|HTTP server|DNS|WebSocket|TLS', 'Stress': '1 conexión|100 conexiones|1000 conexiones|10000 conexiones|Requests/sec|MB/sec|Latencia|RAM|CPU'}),
(16, 'Networking — SIN STD', {'Mecanismos': 'Syscalls|FFI|API nativa', 'Primitivas': 'socket|bind|listen|accept|connect|send|recv|close'}),
(17, 'Concurrencia', {'Threads/tasks': '2 threads|4 threads|8 threads|16 threads|64 threads|1000 tasks', 'Primitivas': 'Mutex|RWLock|Spinlock|Atomic|Channel|Semaphore|Thread pool', 'Problemas': 'Race condition|Deadlock|Livelock|Starvation|Priority inversion', 'Stress': '100 threads incrementando una variable|1000000 operaciones concurrentes|Producer/consumer|Multiple producers|Multiple consumers'}),
(18, 'FFI', {'Interacción con C': 'Llamar función C|Pasar i32|Pasar i64|Pasar float|Pasar structs|Pasar arrays|Pasar strings|Recibir valores|Callbacks|Memory ownership|ABI compatibility', 'Bibliotecas': 'libc|pthread|OpenGL|SDL|SQLite|zlib'}),
(19, 'Low-Level / ABI', {'General': 'Alignment|Padding|Struct layout|Endianness|Calling convention|Stack layout|Register passing|Return values|Variadic functions|C ABI|Syscalls|Inline/native code, si existe'}),
(20, 'VM', {'Medir': 'Startup|Tiempo de ejecución|RAM|Bytecode size|Throughput|GC/runtime overhead, si existe', 'Programas': 'Programa pequeño|Programa mediano|Programa grande|Programa CPU-bound|Programa memory-bound|Programa I/O-bound'}),
(21, 'JIT', {'Medir': 'Startup|Compilation time|Warm-up|Hot loops|Hot functions|Inlining|Constant folding|Dead-code elimination|Register allocation|Deoptimization|Code cache'}),
(22, 'Native Compiler', {'Ejecutables': 'Programa mínimo|Programa grande|CLI|Filesystem|Networking|Threads|FFI', 'Medir': 'Tiempo de compilación|Tamaño del ejecutable|Startup|RAM|CPU|Rendimiento'}),
(23, 'VM vs JIT vs Native', {'Comparar': 'Resultado idéntico|stdout idéntico|stderr esperado|Exit code idéntico|Sin crashes|Sin memory leaks'}),
(24, 'Differential Testing', {'Comparar': 'Resultado|Tiempo|RAM|CPU|Tamaño|Startup', 'Programas en LÚMEN VM/JIT/Native y C/C++/Rust/Python/JavaScript': 'Fibonacci|Sorting|Hashing|Matrix multiplication|JSON parsing|Regex|Networking'}),
(25, 'Fuzzing', {'Parser fuzzing': 'Tokens aleatorios|Strings aleatorios|Expresiones aleatorias|Nesting extremo|Unicode|Archivos enormes|Código truncado', 'Compiler fuzzing': 'Compiler crash|Panic|Segfault|Infinite loop|Wrong code generation|Incorrect diagnostics', 'VM fuzzing': 'VM crash|Invalid bytecode|Stack corruption|Invalid opcode|Infinite execution', 'JIT fuzzing': 'JIT crash|Incorrect machine code|VM != JIT|JIT != Native|Incorrect optimization'}),
(26, 'Compiler Differential Testing', {'Conservación source/AST/bytecode/VM/JIT/native': 'Semántica|Resultado|Tipos|Control flow|Side effects'}),
(27, 'Security Tests', {'General': 'Buffer overflow|Out-of-bounds|Integer overflow|Integer underflow|Use-after-free|Double-free|Null dereference|Invalid pointer|Stack overflow|Heap corruption|Memory leak|Path traversal|Command injection|Malformed input|Malicious bytecode'}),
(28, 'Stress Tests', {'CPU': '1 segundo|10 segundos|1 minuto|10 minutos|1 hora', 'RAM': '10 MB|100 MB|500 MB|1 GB|Máximo disponible', 'Código': '100 líneas|1000 líneas|10000 líneas|100000 líneas|1000000 líneas'}),
(29, 'Real-World Programs', {'Implementar en LÚMEN': 'cat|echo|wc|head|tail|sort|grep|find|CLI argument parser|Logger|Config parser|JSON parser|CSV parser|Markdown parser|HTTP client|HTTP server|TCP server|Downloader|Key-value database|Cache|Shell|Mini compiler|Interpreter|Text editor|2D game'}),
(30, 'No-STD Challenge', {'Aplicación sin imports de std': 'Hello World|Calculadora|Fibonacci|Parser|File reader|File writer|TCP client|TCP server|CLI tool|Multithread application|Mini database|HTTP server'}),
(31, 'Minimal Runtime Challenge', {'Objetivo (no casilla original)': 'Determinar runtime mínimo útil sin std, frameworks ni bibliotecas externas; syscalls/FFI cuando corresponda'}),
(32, 'Bootstrap Challenge', {'Herramientas de LÚMEN en LÚMEN': 'Lexer|Parser|AST|Interpreter|Bytecode compiler|Bytecode VM|Assembler|Linker|Package manager|Formatter|Linter|Test runner'}),
(33, 'Benchmark Record', {'Plantilla (no casilla original)': 'Name|Version|Platform|CPU|RAM|OS|LÚMEN version|Backend|STD yes/no|Compile time|Startup|Execution time|Peak RAM|Executable size|Expected result|Actual result|Status'}),
(34, 'Clasificación de fallos', {'Categorías (no pruebas funcionales)': 'Parser|Type checker|Compiler|Optimizer|Bytecode|VM|JIT|Native backend|Runtime|STD|FFI|ABI|Memory management|Concurrency|Documentation|Developer experience|Performance'}),
(35, 'Severidad', {'Escala (no casillas originales)': 'P0: crash compilador, corrupción, ejecución arbitraria, wrong code|P1: leak importante, deadlock, JIT incorrecto, divergencia nativa, crash frecuente|P2: diagnóstico, rendimiento inesperado, feature parcialmente rota|P3: mensaje, UX, optimización menor, documentación'}),
(36, 'Objetivo final', {'Preguntas de cierre (no casillas originales)': '¿Funciona?|¿Funciona sin std?|¿Misma semántica VM/JIT/Native?|¿Es seguro?|¿Qué tan rápido es?|¿Cuánta memoria consume?|¿Primer fallo?|¿Capa responsable?|¿Solución sin complejidad innecesaria?|¿Bootstrap progresivo?'}),
]


def catalogo():
    rows = []
    for section, title, groups in SECCIONES:
        index = 0
        for group, text in groups.items():
            for label in text.split('|'):
                index += 1
                rows.append(dict(id=f'{section:02d}.{index:03d}', section=section, title=title,
                                 group=group, label=label, status='NO EJECUTADO',
                                 reason='Sin ejecución específica registrada en esta pasada.'))
    return rows
