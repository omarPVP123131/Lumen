# Contrato numérico estándar y bloque Torture 0007

El incremento mantiene VERSION **3.100.0**. Documenta la semántica existente de VM y corrige divergencias de optimización/AOT; no añade tipos de bajo nivel.

## Tipos

- `entero` / `integer`: entero con signo de 64 bits, −9223372036854775808 a 9223372036854775807.
- `decimal` / `float`: binary64 (f64). No se promete precisión decimal arbitraria.
- Las etiquetas i64/f64 del catálogo son equivalencias de representación, **no** keywords públicas nuevas.
- i8/i16/i32/i128, u8/u16/u32/u64/u128 y f32 no son anchos independientes disponibles en la superficie estándar. Se clasifican NO SOPORTADO, no PASS ni fallo del compilador. El tipo genérico histórico `numero` no convierte estos anchos en capacidades distintas.

## Enteros

Suma, resta, multiplicación y negación usan wrap de 64 bits (módulo 2^64, interpretado con signo). Por ejemplo MAX+1=MIN y −MIN=MIN. Los caminos C no deben depender de overflow aritmético signed ni de convertir un entero a double para extraerlo después.

`/` entre enteros trunca hacia cero. MIN/−1 devuelve MIN por wrap. `%` entre enteros es **resto euclidiano**, no el operador `%` de C para negativos: −17%5=3 y −17%−5=3. MIN%−1=0. Divisor cero lanza un error atrapable. El mismo contrato se aplica al plegado de constantes y a funciones/bucles dinámicos.

AND, OR, XOR y NOT trabajan sobre los 64 bits. `<<` descarta bits altos y conserva los 64 bajos; desplazar un negativo no puede invocar comportamiento indefinido de C. `>>` es aritmético, extiende el signo: −8>>2=−2 y −1>>63=−1.

El contador válido de ambos desplazamientos es **0..63**. Valores negativos, 64 o mayores lanzan error atrapable, no se reducen módulo 64. Si una optimización no demuestra ese rango debe conservar la validación y la propagación del error. En 0007 los desplazamientos AOT se envían al runtime comprobado; no se sacrifica la semántica por mantener una fusión no validada.

## Decimales y conversiones

Suma/resta/multiplicación decimal siguen binary64; pueden producir infinito por overflow. División por ±0.0 lanza, incluso si ambos operandos son literales. 0.0/0.0 no es un atajo autorizado para generar NaN. Las funciones matemáticas pueden devolver NaN (por ejemplo raíz de un negativo); este bloque no certifica toda la biblioteca matemática ni todos los valores no finitos.

`a_entero` / `to_integer`:

- Entero: identidad exacta, sin pasar por binary64.
- Decimal: trunca hacia cero; satura fuera del rango i64; NaN se convierte en cero, según la semántica de conversión existente. La nueva prueba de bloque comprueba truncamiento, saturación y −0.0; no se atribuye a ella cobertura exhaustiva de cada payload NaN.
- Booleano: falso=0, verdadero=1.
- Texto: signo opcional y dígitos decimales ASCII, espacios ASCII solo al principio/final, rango i64 estricto. No admite exponente, fracción ni hex. Rechaza Unicode que parezca un dígito/espacio ASCII.

`a_decimal` / `to_decimal` admite texto decimal con punto/exponente y signo, sin caracteres sobrantes ni resultados no finitos del parseo. Convertir i64 a f64 puede redondear sobre 2^53; esto no autoriza a redondear un i64 al devolverlo desde una función entera.

Los nombres de helpers internos históricos `__str_a_entero`/`__texto_a_entero` no se redefinen como si fueran las conversiones estrictas públicas de arriba.

## Qué se ejecuta

`tests/torture/numericos.py` define ocho programas con oráculos independientes:

1. Tabla 7×7 de suma/resta/multiplicación en funciones (147 resultados).
2. División/resto de nueve dividendos y seis divisores extremos; errores por cero, módulo literal negativo.
3. Siete patrones × todos los contadores 0..63 × dos direcciones (896 resultados).
4. Contadores inválidos, funciones, asignaciones locales, constantes y handlers anidados.
5. Máscaras, extracción/inserción de bits y complemento en extremos.
6. Conversiones: i64/texto/decimal/bool, truncamiento y saturación.
7. Veintiséis textos inválidos o fuera de rango.
8. Operaciones binary64 exactas, aliases bilingües y redondeo al convertir sobre 2^53.

Los oráculos de enteros usan precisión arbitraria Python y reducción explícita a 64 bits. División usa cociente entero de valores absolutos con signo; no pasa por float. El resto usa divisor absoluto. Los resultados esperados no se toman del motor que primero termina ni del consenso entre motores.

```sh
python3 tests/torture/ejecutar.py --lumen /ruta/lumen --out /tmp/numerico --bloque numerico
python3 tests/torture/ejecutar.py --lumen /ruta/lumen --out /tmp/completo --bloque todos
python3 tests/torture/verificar_sanitizadores.py --lumen /ruta/lumen --out /tmp/sanitizadores
```

`todos` incluye base y numérico. Un resultado de bloque aislado no fusiona ni hereda casillas PASS de una pasada anterior. Solo vincula evidencia HTTP si coincide el hash del CLI. El script de sanitizadores C compara stdout exacto, exige exit 0/stderr vacío y aborta ante hallazgos ASan/UBSan; desactiva detección de leaks y no prueba ausencia de fugas. No usa RLIMIT_AS porque la reserva de espacio virtual de ASan es incompatible con el límite normal del runner.

**No se extrapola a** rotaciones/zero-extension como operaciones tipadas independientes, enteros sin signo nuevos, todos los decimales no finitos/subnormales, variantes de locale, todas las plataformas, exhaustividad de 2^64 operandos, certificación de seguridad ni rendimiento de release. Los demás bloques Torture y TCP/servidores siguen separados.
