# Contrato actual 3.102.20 — listas y casts

[Contrato y límites](../../docs/desarrollo/listas-casts-3.102.20.md).
`listas-casts.json` contiene 48 fuentes y el overlay explícito de seis expectativas
A1. `contrato_listas_casts.py` conserva las 169 fuentes A1 y añade el contrato:
217 checks, 25 programas runtime y ocho rechazos de run/build. Siete tests Rust
nuevos agrupados y seis Python de oráculos actuales (12 Python contando A1).

```sh
export PYTHONDONTWRITEBYTECODE=1
python3 tests/tipos/verificar_listas_casts.py --lumen /ruta/a/lumen --out /tmp/listas-casts-nuevo
python3 -m unittest discover -s tests/tipos -p 'test*.py' -v
```

Por defecto se prueban VM/JIT/bytecode/C/Cranelift/LLVM. `--static-only` ejecuta sólo
los checks; el runner histórico `verificar.py` sigue caracterizando 3.102.19 y
**debe discrepar** de un compilador nuevo en las reproducciones corregidas.
Los generadores y fuentes A1 no se regeneran ni se borran para ocultar el cambio.

---

# Auditoría histórica de asignabilidad — A1, 3.102.19

**Caracteriza el estado actual, incluso defectos; no especifica lo deseable.**
[Informe y propuesta pendientes de aprobación](../../docs/desarrollo/auditoria-asignabilidad-3.102.19-A1.md).
No cambia el compilador, los runtimes, VERSION ni los locks.

- `casos.py`: oráculos explícitos revisados y generador de fuentes.
- `casos.json`: 169 fixtures del lexer/parser/sema; 144 combinaciones escalares
  y 25 bordes. El test Python comprueba identidad con el generador.
- `crates/lumen-sema/tests/assignability_characterization.rs`: seis tests agregados,
  incluidos los cuatro contextos y la identidad AST numero/cualquiera.
- `verificar.py`: 169 checks de CLI y 12 fuentes runtime con oráculos de
  stdout/stderr/exit. Los builds fallidos nunca cuentan como rechazo correcto.
- `test_oraculos.py`: seis tests de inventario, llamadas realmente invocadas,
  diagnósticos ANSI, rechazo de fallos ajenos y salida exacta.

## Ejecutar

Desde la raíz:

```sh
export PYTHONDONTWRITEBYTECODE=1
export CARGO_TARGET_DIR=/tmp/lumen-tipos-target
cargo test --locked -p lumen-sema
python3 -m unittest discover -s tests/tipos -p 'test_*.py' -v
python3 tests/tipos/verificar.py --lumen /ruta/a/lumen --out /tmp/lumen-tipos-nuevo
```

`--out` debe ser nuevo y externo al árbol. Por defecto: VM, JIT, bytecode,
C y `rust` (Cranelift AOT). LLVM es opción explícita y requiere su toolchain;
no se ejecutó en la pasada A1. JIT habilitado no prueba compilación de toda función.

## Resultado A1

**265/265** comprobaciones de proceso: 169 checks (119 aceptaciones/50 rechazos),
60 ejecuciones y 36 builds. Suite sema **105 PASS**, seis nuevos tests agregados;
regresión Python **74 PASS**, incluidos los seis de aquí. Fmt y Clippy sema estricto
all-targets aprobaron. No sumar casos o ejecuciones como tests Rust adicionales.

El CLI probado es el 3.102.19 estándar debug restaurado con SHA-256 comprobado,
no un ejecutable nuevo de esta auditoría. Los archivos productivos no cambian.

## Al corregir un hallazgo

Es normal que una caracterización antigua deje de aprobar al cambiar un contrato.
No borrar el caso ni actualizar automáticamente las expectativas: registrar decisión,
conservar evidencia previa y añadir el contrato nuevo positivo/negativo. En particular,
aceptar texto como entero o un cast compuesto no-op **no es una garantía a mantener**.
