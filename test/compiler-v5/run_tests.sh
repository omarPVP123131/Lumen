#!/usr/bin/env bash
# =============================================================================
# Lumen Compiler v5 — Smoke Tests (No-Regression Suite)
#
# Ejecuta todas las pruebas de humo para verificar que el compilador v5
# no rompe el lenguaje. Puede usarse localmente o desde CI.
#
# Uso:
#   ./test/compiler-v5/run_tests.sh [compiler_path] [lumen_path]
#
# Si no se especifica, busca en:
#   dist/compiler-v5/compiler_v5.nvc
#   target/release/lumen (o target/debug/lumen)
# =============================================================================

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
LUMEN_ROOT="$(cd "${SCRIPT_DIR}/../.." && pwd)"
COMPILER="${1:-${LUMEN_ROOT}/dist/compiler-v5/compiler_v5.nvc}"
LUMEN="${2:-${LUMEN_ROOT}/target/release/lumen}"

# Si release no existe, probar con debug
if [ ! -x "${LUMEN}" ]; then
  LUMEN="${LUMEN_ROOT}/target/debug/lumen"
fi

if [ ! -f "${COMPILER}" ]; then
  echo "✗ Compiler not found: ${COMPILER}"
  echo "  Build it first: ${LUMEN} build stdlib/compiler/compiler_v5.nv -o ${COMPILER}"
  exit 1
fi

if [ ! -x "${LUMEN}" ]; then
  echo "✗ Lumen binary not found: ${LUMEN}"
  echo "  Build it first: cargo build --bin lumen --release (or --debug)"
  exit 1
fi

PASS=0
FAIL=0
TOTAL=0

run_test() {
  local name="$1"
  local source="$2"
  local expected="$3"
  TOTAL=$((TOTAL+1))
  echo -n "  [${TOTAL}] ${name} ... "
  echo "${source}" > "/tmp/smoke_${name}.nv"
  "${LUMEN}" run "${COMPILER}" "/tmp/smoke_${name}.nv" -o "/tmp/smoke_${name}.nvc" 2>/dev/null
  if [ $? -ne 0 ]; then
    echo "✗ COMPILE FAILED"
    FAIL=$((FAIL+1))
    return
  fi
  OUTPUT=$("${LUMEN}" run "/tmp/smoke_${name}.nvc" 2>&1)
  if echo "${OUTPUT}" | grep -q "${expected}"; then
    echo "✓ PASS"
    PASS=$((PASS+1))
  else
    echo "✗ FAIL (expected '${expected}', got '${OUTPUT}')"
    FAIL=$((FAIL+1))
  fi
}

echo "═════════════════════════════════════════════════════════════════════════════════"
echo "  Lumen Compiler v5 — Smoke Tests"
echo "  Compiler: ${COMPILER}"
echo "  Lumen:    ${LUMEN}"
echo "═════════════════════════════════════════════════════════════════════════════════"
echo ""

# ── Declaración de variables ──
run_test "vardecl" 'texto hola = "Hola, Mundo";' ""

# ── Lectura de variable ──
run_test "ident" 'texto x = "Mundo"; imprimir(x);' "Mundo"

# ── Asignación ──
run_test "assign" 'texto x = "Hola"; x = "Mundo"; imprimir(x);' "Mundo"

# ── Comparación == ──
run_test "eq" 'entero y = 42; si (y == 42) { imprimir("IGUAL: ", y); }' "IGUAL: 42"

# ── Comparación != ──
run_test "neq" 'entero y = 42; si (y != 43) { imprimir("DIFERENTE"); }' "DIFERENTE"

# ── Comparación < ──
run_test "lt" 'entero a = 5; si (a < 10) { imprimir("MENOR"); }' "MENOR"

# ── Const folding numérico ──
run_test "cf_num" 'imprimir(2 + 3);' "5"
run_test "cf_eq" 'si (10 == 10) { imprimir("IGUAL"); }' "IGUAL"
run_test "cf_mul" 'imprimir(6 * 7);' "42"

# ── Const folding de texto (2 partes) ──
run_test "cf_str2" 'imprimir("Hola" ++ "Mundo");' "HolaMundo"

# ── Const folding de texto (3+ partes — rope) ──
run_test "cf_str3" 'imprimir("A" ++ "B" ++ "C");' "ABC"

# ── Rope con variables ──
run_test "rope_vars" 'texto a = "Hola"; texto b = " "; texto c = "Mundo"; imprimir(a ++ b ++ c);' "Hola Mundo"

# ── Print con múltiples argumentos ──
run_test "print_args" 'imprimir("Hola", " Mundo", 42);' "Hola Mundo42"

# ── Dead Code Elimination ──
run_test "dce" 'funcion entero foo() { retornar 42; imprimir("nunca se ejecuta"); } imprimir(foo());' "42"

# ── Función con retorno ──
run_test "func_ret" 'funcion entero doble(entero x) { retornar x * 2; } imprimir(doble(21));' "42"

# ── Condicional ──
run_test "if_else" 'entero x = 5; si (x > 3) { imprimir("MAYOR"); } sino { imprimir("MENOR"); }' "MAYOR"

# ── Bucle mientras ──
run_test "while" 'entero i = 0; mientras (i < 3) { i = i + 1; } imprimir(i);' "3"

# ── No stack underflow en ejecución compleja ──
TOTAL=$((TOTAL+1))
echo -n "  [${TOTAL}] no_stack_underflow ... "
echo 'imprimir("test"); entero a = 1 + 2 * 3; texto s = "hola" ++ "mundo"; si (a == 7) { imprimir("ok"); }' > /tmp/smoke_nosu.nv
"${LUMEN}" run "${COMPILER}" /tmp/smoke_nosu.nv -o /tmp/smoke_nosu.nvc 2>/dev/null
OUTPUT=$("${LUMEN}" run /tmp/smoke_nosu.nvc 2>&1)
if echo "${OUTPUT}" | grep -q "ok" && ! echo "${OUTPUT}" | grep -qi "stack underflow"; then
  echo "✓ PASS"
  PASS=$((PASS+1))
else
  echo "✗ FAIL (got '${OUTPUT}')"
  FAIL=$((FAIL+1))
fi

echo ""
echo "═════════════════════════════════════════════════════════════════════════════════"
echo "  Resultado: ${PASS}/${TOTAL} pruebas aprobadas, ${FAIL} fallidas"
echo "═════════════════════════════════════════════════════════════════════════════════"

if [ "${FAIL}" -ne 0 ]; then
  exit 1
fi
exit 0