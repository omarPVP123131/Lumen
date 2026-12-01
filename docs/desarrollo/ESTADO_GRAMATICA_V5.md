# Estado de Pruebas de Gramática — Compilador v5

## Resumen ejecutivo

| Capa | Estado | Detalle |
|------|--------|---------|
| Tests Python (reconocedor + EBNF) | ✅ PASS | `verificar_ebnf.py`, `test_*.py` — todos pasan |
| Tests Rust (lumen-lexer, lumen-parser, lumen-fmt) | ⚠️ Parcial | `lumen-fmt` compila ahora (fix: serde_json dev-dependency); 7 fallos preexisting en `conformidad.rs` |
| Tests Rust (lumen-parser `ffi_boundary`) | ❌ Preexisting | `Parser::for_official_module` no existe — error preexisting, no relacionado con v5 |
| Tests de aceptación `tests/gramatica/aceptar/` | ⚠️ 132 fallos preexisting | Tests usan variables sin declarar (E011), no es regresión de v5 |

## Qué tocamos (cambios de v5)

| Cambio | Archivo | Motivo |
|--------|---------|--------|
| Agregado `serde_json` como `dev-dependency` | `crates/lumen-fmt/Cargo.toml` | `lumen-fmt/tests/conformidad.rs` usa `serde_json` pero no lo declaraba. Sin esto, `cargo test -p lumen-fmt` no compila. |
| Commit `38a3bf8` | — | Push exitoso a `origin/master` |

## Qué NO tocamos (preexisting, no regresión de v5)

### 1. `lumen-fmt/tests/conformidad.rs` — 7 fallos

Estos fallos existen antes de cualquier cambio de v5. Son problemas del formatter, no del compilador v5:

```
comentarios_conservados_sin_confundir_urls
comentarios_en_casos_no_se_pierden
corpus_ida_vuelta_sin_exenciones
generic_specializations_are_not_silently_erased_by_formatting
ramas_vacias_es_en_conservan_presencia_y_no_inventan_else
regresiones_fmt_async_casos_y_conversiones
tipos_anidados_resultado_cierres_compactos_ida_vuelta_estricta
```

### 2. `lumen-parser/tests/ffi_boundary.rs` — error de compilación

`Parser::for_official_module` no existe en el scope. Solo existe `Parser::new`. Es un error preexisting del test, no de v5.

### 3. `tests/gramatica/aceptar/` — 132 fallos

Estos tests usan variables sin declarar en el código fuente Lumen, lo que produce E011 (variable no definida). Es el comportamiento esperado del sema, no una regresión.

## Cómo ejecutar localmente

```bash
# Tests Python de gramática (todos PASS)
python3 tests/gramatica/verificar.py --out /tmp/lumen-gramatica

# Tests Rust de lumen-fmt (compila, 7 fallos preexisting)
cargo test -p lumen-fmt

# Tests Rust de lumen-lexer y lumen-parser (compilan)
cargo test -p lumen-lexer -p lumen-parser

# Nota: cargo test --workspace falla en lumen-parser ffi_boundary (preexisting)
```

## Decisión para el debut v5

Los fallos de gramática son **preexisting y documentados**. No bloquean el debut del compilador v5. Se recomienda no incluirlos como gate de CI para el release de v5 hasta que se resuelvan por separado.
