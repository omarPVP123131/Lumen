#ifndef LUMEN_RT_H
#define LUMEN_RT_H

#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <math.h>
#include <time.h>

/* POSIX headers for non-Windows (Linux + macOS) */
#if !defined(_WIN32)
#include <unistd.h>
#include <pthread.h>
#if !defined(__APPLE__)
#include <regex.h>
#include <dirent.h>
#endif
#endif

#ifdef _WIN32
#include <windows.h>
#include <process.h>
#else
extern char** environ;
#endif

typedef struct Val {
  int t;
  int64_t i;
  double f;
  const char* s;
  int argc;
  int cap; /* capacidad de items (arrays) — crecimiento amortizado v3.5.7 */
  struct Val* items;
  struct Val (*fp)(void);
  const char* en;
  const char* vr;
  struct Val* p;
} Val;
/* LW_VAL_SIZE (80) debe coincidir con sizeof(Val) — fallo de compile si no.
   (el campo cap rellenó el padding de argc: el tamaño no cambió) */
typedef char _lw_val_size_check[(sizeof(Val) == 80) ? 1 : -1];

#define T_INT 0
#define T_FLT 1
#define T_STR 2
#define T_BOL 3
#define T_ARR 4
#define T_TUP 5
#define T_VOD 6
#define T_OK  7
#define T_ERR 8
#define T_SOM 9
#define T_NON 10
#define T_ENM 11
#define T_FRE 12
#define T_STT 13
#define T_MAP 14
#define T_PTR 15

static int64_t _rt_pid(void) {
#ifdef _WIN32
  return (int64_t)GetCurrentProcessId();
#else
  return (int64_t)getpid();
#endif
}

/* v3.5.10: ST/SP thread-local — cada hilo de __hilo_lanzar corre con su
   propia pila de evaluación (las corutinas ya se coordinan por handshake
   mutex/condvar y no intercambian valores por la pila, así que TLS es seguro
   y además elimina el riesgo teórico de carrera que tenían antes). */
#if defined(_WIN32)
#define LW_TLS __declspec(thread)
#else
#define LW_TLS _Thread_local
#endif

/* v3.5.20: hot-helpers con inlining FORZADO — Val pesa 80B y la heurística
   de GCC rechaza inlinearlas por tamaño de código; sin inlining cada op del
   bucle paga una llamada real (45× más lento que C puro). */
#if defined(__GNUC__) || defined(__clang__)
#define LW_HOT static inline __attribute__((always_inline))
#else
#define LW_HOT static inline
#endif
static LW_TLS Val ST[16384];
static LW_TLS int SP = 0;
/* 3.5.5: PUSH vía función inline — el macro anterior (ST[SP++] = (v)) dejaba
   sin secuencia el SP++ del subíndice frente a los efectos de (v). Con
   PUSH(_arr_len(POP())) gcc evaluaba el RHS primero (correcto) pero clang
   (macOS) calculaba la dirección ST[SP++] antes del --SP del POP, escribiendo
   en el slot equivocado y desincronizando la pila (test_c_backend_gcc_runtime
   imprimía "abc" en vez de 3). Como función, los argumentos (incluido POP)
   se evalúan y secuencian ANTES de tocar SP (C11 6.5.2.2). */
static inline void _push_impl(Val v) { ST[SP] = v; SP++; }
#define PUSH(v) (_push_impl(v))
/* Guard contra underflow: las funciones void retornan sin valor apilado;
   el VM hace pop().unwrap_or(Void), aquí devolvemos Void igualmente. */
#define POP() ((SP) > 0 ? ST[--(SP)] : _v_void())
#define TOP() (ST[SP - 1])

/* v3.5.10: globales/slots-de-param thread-local — los hilos de
   __hilo_lanzar corren con sus propios slots (paridad con la VM, que crea
   una VM nueva por hilo). El hilo main mantiene los suyos. */
static LW_TLS Val gv[16384];
static LW_TLS const char* gn[16384];
static LW_TLS int gc = 0;

/* ── intentar/atrapar (sin unwinding: bandera de error + chequeos estáticos) ──
   Cada operación riesgosa pone _err=1; el código generado chequea después de
   cada una y salta al manejador abierto más cercano (etiqueta estática).
   Es determinista, seguro con -O3 y no depende de setjmp/longjmp. */
static LW_TLS char* _last_err_msg = 0;
static LW_TLS int _err = 0;
static int _h_sp[64];
static int _hn = 0;
static char* _fmt(Val v);
static void _rt_throw_val(Val v) {
  if (_hn > 0 || _err) {
    _last_err_msg = _fmt(v);
    _err = 1;
    return;
  }
  /* Sin manejador en ninguna función del camino: fallar como siempre */
  fprintf(stderr, "%s\n", _fmt(v));
  exit(3);
}
static void _rt_throw(const char* msg) {
  char* m = (char*)malloc(strlen(msg) + 1);
  strcpy(m, msg);
  _rt_throw_val((Val){.t = T_STR, .s = m});
}
/* Chequeo con manejador abierto: restaurar stack, apilar mensaje, saltar */
#define _ERRCHK(lbl)                                                          \
  do {                                                                        \
    if (__builtin_expect(_err, 0)) {                                          \
      _hn--;                                                                  \
      SP = _h_sp[_hn];                                                        \
      PUSH(_v_str(_last_err_msg));                                            \
      _err = 0;                                                               \
      goto lbl;                                                               \
    }                                                                         \
  } while (0)
/* Chequeo sin manejador en esta función: propagar al llamador */
#define _ERRPROP()                                       \
  do {                                                   \
    if (__builtin_expect(_err, 0)) return _v_void();     \
  } while (0)
static int _try_begin(void) {
  if (_hn >= 64) _rt_throw("Demasiados manejadores intentar anidados");
  _h_sp[_hn] = SP;
  return _hn++;
}
static void _try_end(void) { if (_hn > 0) _hn--; }

static void _reg(const char* n) {
  for (int i = 0; i < gc; i++)
    if (!strcmp(gn[i], n)) return;
  gn[gc] = n;
  gc++;
}

static int _fv(const char* n) {
  for (int i = 0; i < gc; i++)
    if (!strcmp(gn[i], n)) return i;
  return 0;
}

#define MAX_PARF 256
#define MAX_PARP 32
static LW_TLS const char* _pars[MAX_PARF][MAX_PARP];
static LW_TLS int _parc[MAX_PARF];
static LW_TLS int _parn = 0;

static void _regpars(const char* fn, const char** ps, int argc) {
  _pars[_parn][0] = fn;
  for (int i = 0; i < argc && i < MAX_PARP - 1; i++) _pars[_parn][i + 1] = ps[i];
  _parc[_parn] = argc;
  _parn++;
}

static const char* _par(const char* fn, int ix) {
  for (int k = 0; k < _parn; k++)
    if (!strcmp(_pars[k][0], fn)) return _pars[k][ix + 1];
  return "";
}

static int _parcnt(const char* fn) {
  for (int k = 0; k < _parn; k++)
    if (!strcmp(_pars[k][0], fn)) return _parc[k];
  return 0;
}

static inline Val _v_int(int64_t x) { return (Val){.i = x, .t = T_INT}; }
static inline Val _v_flt(double x) { return (Val){.f = x, .t = T_FLT}; }
LW_HOT Val _v_bool(int x) { return (Val){.i = x ? 1 : 0, .t = T_BOL}; }
LW_HOT Val _v_void(void) { return (Val){.t = T_VOD}; }
/* Referencia mutable (prestado mut): apunta a un slot gv[] estable. */
LW_HOT Val _v_ptr(Val* p) { return (Val){.p = p, .t = T_PTR}; }
LW_HOT Val _deref(Val v) {
  int guard = 0;
  while (v.t == T_PTR && v.p && guard++ < 1024) v = *v.p;
  return v;
}
/* v3.5.25: ARENA bump TLS para buffers de texto. Los strings de LÚMEN son
   inmutables y nunca se liberan (no hay GC que los reclame), así que una
   arena por hilo elimina el costo de malloc por concatenación/conversión.
   IMPORTANTE: ningún buffer de esta arena puede pasar a free(). */
#define LW_STR_ARENA_BLOCK (1 << 22)
static LW_TLS char* lw_sa_cur;
static LW_TLS size_t lw_sa_left;
static inline char* _sa_alloc(size_t n) {
  if (lw_sa_left < n) {
    size_t sz = LW_STR_ARENA_BLOCK > n ? LW_STR_ARENA_BLOCK : n;
    char* nb = (char*)malloc(sz);
    if (!nb) return NULL;
    lw_sa_cur = nb;
    lw_sa_left = sz;
  }
  char* p = lw_sa_cur;
  lw_sa_cur += n;
  lw_sa_left -= n;
  return p;
}
static Val _v_str(const char* s) {
  size_t n = strlen(s);
  char* m = _sa_alloc(n + 1);
  if (!m) m = (char*)malloc(n + 1);
  memcpy(m, s, n + 1);
  Val v = _v_int(0);
  v.t = T_STR;
  v.s = m;
  return v;
}
/* v3.5.24: adopta un buffer malloc'ado sin recopiarlo (el buffer de _fmt). */
static Val _v_str_take(char* s) {
  Val v = _v_int(0);
  v.t = T_STR;
  v.s = s;
  return v;
}
/* v3.5.27: envuelve un literal estático SIN copiarlo (los textos son
   inmutables; el literal vive en el binario para siempre). */
static inline Val _v_str_lit(const char* s) {
  Val v = _v_int(0);
  v.t = T_STR;
  v.s = (char*)s;
  return v;
}
/* v3.5.27: itoa rápido (sin snprintf). Devuelve el largo escrito. */
static inline int _itoa_ll(long long v, char* buf) {
  unsigned long long u;
  int neg = 0;
  if (v < 0) { neg = 1; u = 0ULL - (unsigned long long)v; } else { u = (unsigned long long)v; }
  char tmp[24];
  int n = 0;
  do { tmp[n++] = (char)('0' + (int)(u % 10)); u /= 10; } while (u);
  int o = 0;
  if (neg) buf[o++] = '-';
  while (n > 0) buf[o++] = tmp[--n];
  buf[o] = 0;
  return o;
}
/* v3.5.27: entero → texto en el arena (sin malloc, sin snprintf). */
static inline char* _itoa_sa(long long v) {
  char* b = _sa_alloc(32);
  if (!b) { b = (char*)malloc(32); if (!b) return (char*)""; }
  _itoa_ll(v, b);
  return b;
}
/* v3.5.24: concat rápido STR+STR — un solo malloc, sin ida/vuelta por _fmt.
   El camino general (otros tipos) delega en _bin(2, ...). */
static inline Val _bin(int op, Val a, Val b); /* forward (definida más abajo) */
static inline Val _concat2(Val a, Val b) {
  a = _deref(a);
  b = _deref(b);
  if (a.t == T_STR && b.t == T_STR) {
    const char* sa = a.s ? a.s : "";
    const char* sb = b.s ? b.s : "";
    size_t la = strlen(sa), lb = strlen(sb);
    char* m = _sa_alloc(la + lb + 1);
    if (!m) m = (char*)malloc(la + lb + 1);
    memcpy(m, sa, la);
    memcpy(m + la, sb, lb + 1);
    Val v = _v_int(0);
    v.t = T_STR;
    v.s = m;
    return v;
  }
  return _bin(2, a, b);
}
static Val _vfref(const char* n, Val (*fp)(void)) {
  Val v = _v_int(0);
  v.t = T_FRE;
  v.s = n;
  v.fp = fp;
  return v;
}
/* v3.5.42 (bug fuzz closure_multi): un closure que CAPTURA lleva en .p/.en/.i
   sus celdas capturadas (direcciones + snapshot profundo). Al llamarlo,
   _fref_call guarda el estado global actual, instala el snapshot del closure,
   llama, actualiza el snapshot con el estado resultante y restaura el estado
   del llamador. Cada closure tiene así su propio estado (paridad VM: frame
   por instanciación del definidor), sin celdas globales compartidas. */
static inline Val _dcp(Val v);
static Val _vfref_c(const char* n, Val (*fp)(void), Val** cells, Val* snaps, int count) {
  Val v = _vfref(n, fp);
  v.p = (Val*)cells;
  v.en = (const char*)snaps;
  v.i = count;
  return v;
}
static Val _vfref_snap(const char* n, Val (*fp)(void), const char** names, int count) {
  Val** cells = (Val**)malloc(sizeof(Val*) * (size_t)count);
  Val* snaps = (Val*)malloc(sizeof(Val) * (size_t)count);
  for (int k = 0; k < count; k++) {
    cells[k] = &gv[_fv(names[k])];
    // v3.130.6 (t_memoria): el snapshot captura el VALOR, no un T_PTR —
    // un param prestado staged como referencia (gv = T_PTR al slot del
    // llamador) haría que la closure aliasara la variable externa (las
    // mutaciones se filtraban: 52/55 en vez de 3/6). La VM captura
    // `Value::Ref → cell.lock().clone()` (el valor en la celda).
    snaps[k] = _dcp(_deref(*cells[k]));
  }
  return _vfref_c(n, fp, cells, snaps, count);
}
static Val _fref_call(Val v) {
  if (!v.fp) return _v_void();
  if (v.p && v.i > 0) {
    Val** cells = (Val**)v.p;
    Val* snaps = (Val*)v.en;
    int n = (int)v.i;
    Val* saved = (Val*)malloc(sizeof(Val) * (size_t)n);
    for (int k = 0; k < n; k++) { saved[k] = *cells[k]; *cells[k] = snaps[k]; }
    Val r = v.fp();
    for (int k = 0; k < n; k++) { snaps[k] = *cells[k]; *cells[k] = saved[k]; }
    free(saved);
    return r;
  }
  return v.fp();
}

static int _isnum(Val v) { return v.t == T_INT || v.t == T_FLT || v.t == T_BOL; }
static double _asf(Val v) { return v.t == T_FLT ? v.f : (double)v.i; }

static inline int _eq(Val a, Val b) {
  a = _deref(a);
  b = _deref(b);
  if (__builtin_expect(a.t == T_INT && b.t == T_INT, 1)) return a.i == b.i;
  if (_isnum(a) && _isnum(b)) return _asf(a) == _asf(b);
  if (a.t == T_STR && b.t == T_STR) return strcmp(a.s, b.s) == 0;
  if (a.t != b.t) return 0;
  switch (a.t) {
    case T_ARR:
    case T_TUP:
      if (a.argc != b.argc) return 0;
      for (int i = 0; i < a.argc; i++)
        if (!_eq(a.items[i], b.items[i])) return 0;
      return 1;
    case T_SOM:
    case T_OK:
      return _eq(a.items[0], b.items[0]);
    case T_ENM:
      if (strcmp(a.en, b.en) != 0 || strcmp(a.vr, b.vr) != 0 || a.argc != b.argc) return 0;
      for (int i = 0; i < a.argc; i++)
        if (!_eq(a.items[i], b.items[i])) return 0;
      return 1;
    default:
      return a.i == b.i;
  }
}

static inline int _lts(Val a, Val b) {
  if (__builtin_expect(a.t == T_INT && b.t == T_INT, 1)) return a.i < b.i;
  if (_isnum(a) && _isnum(b)) return _asf(a) < _asf(b);
  if (a.t == T_STR && b.t == T_STR) return strcmp(a.s, b.s) < 0;
  return a.t < b.t;
}

LW_HOT int _truthy(Val v) {
  v = _deref(v);
  switch (v.t) {
    case T_BOL:
    case T_INT:
      return v.i != 0;
    case T_FLT:
      return v.f != 0.0;
    case T_STR:
      return strlen(v.s) > 0;
    case T_ARR:
    case T_TUP:
      return v.argc > 0;
    case T_MAP:
      return v.argc > 0;
    case T_NON:
    case T_VOD:
      return 0;
    default:
      return 1;
  }
}

/* v3.130.6 (deuda paridad t22): shifts CON RANGO — la VM lanza
   "Desplazamiento N fuera de rango (0-63)" para bits <0 o >63
   (Opcode::ShiftLeft/ShiftRight); el %&63 anterior enmascaraba el error. */
static long long _sh_check(long long x, long long y, int left) {
  if (y < 0 || y > 63) {
    char eb[80];
    snprintf(eb, sizeof eb, "Desplazamiento %lld fuera de rango (0-63)", (long long)y);
    _rt_throw(eb);
    return 0;
  }
  return left ? (long long)((uint64_t)x << (unsigned)y) : (x >> y);
}

static Val _arith(int op, Val a, Val b) {
  int isf = a.t == T_FLT || b.t == T_FLT;
  if (!isf) {
    int64_t x = a.i, y = b.i;
    switch (op) {
      case 1: return _v_int(x + y);
      case 3: return _v_int(x - y);
      case 4: return _v_int(x * y);
      case 5: if (!y) { _rt_throw("Error: Division por cero"); return _v_void(); } if (x == INT64_MIN && y == -1) return _v_int(x); return _v_int(x / y);
      case 6: { if (!y) { _rt_throw("Error: Division por cero"); return _v_void(); } if (x == INT64_MIN && y == -1) return _v_int(0);
        /* v3.130.6 (deuda paridad t23): rem_euclid — paridad con la VM
           (x.rem_euclid(y)), NO el % truncante de C. En el borde
           y == INT64_MIN, abs() envuelve (paridad con Rust release). */
        long long r = x % y;
        if (r < 0) { long long ay = (y == INT64_MIN) ? y : (y < 0 ? -y : y); r += ay; }
        return _v_int(r); }
    }
    return _v_int(0);
  }
  double x = _asf(a), y = _asf(b);
  switch (op) {
    case 1: return _v_flt(x + y);
    case 3: return _v_flt(x - y);
    case 4: return _v_flt(x * y);
    case 5: if (y == 0.0) { _rt_throw("Error: Division por cero"); return _v_void(); } return _v_flt(x / y);
    case 6: if (y == 0.0) { _rt_throw("Error: Division por cero"); return _v_void(); } return _v_flt(fmod(x, y));
  }
  return _v_flt(0);
}

static char* _fmt(Val v);

LW_HOT Val _bin(int op, Val a, Val b) {
  if (__builtin_expect(a.t == T_INT && b.t == T_INT, 1)) {
    int64_t x = a.i, y = b.i;
    switch (op) {
      case 1:  return (Val){.i = x + y, .t = T_INT};
      case 3:  return (Val){.i = x - y, .t = T_INT};
      case 4:  return (Val){.i = x * y, .t = T_INT};
      case 5:  if (!y) { _rt_throw("Error: Division por cero"); return _v_void(); } if (x == INT64_MIN && y == -1) return (Val){.i = x, .t = T_INT}; return (Val){.i = x / y, .t = T_INT};
      case 6:  { if (!y) { _rt_throw("Error: Division por cero"); return _v_void(); } if (x == INT64_MIN && y == -1) return (Val){.i = 0, .t = T_INT};
        long long r = x % y;
        if (r < 0) { long long ay = (y == INT64_MIN) ? y : (y < 0 ? -y : y); r += ay; }
        return (Val){.i = r, .t = T_INT}; }
      case 7:  return (Val){.i = (x == y), .t = T_BOL};
      case 8:  return (Val){.i = (x != y), .t = T_BOL};
      case 9:  return (Val){.i = (x < y), .t = T_BOL};
      case 10: return (Val){.i = (x <= y), .t = T_BOL};
      case 11: return (Val){.i = (x > y), .t = T_BOL};
      case 12: return (Val){.i = (x >= y), .t = T_BOL};
      case 13: return (Val){.i = (x != 0 && y != 0), .t = T_BOL};
      case 14: return (Val){.i = (x != 0 || y != 0), .t = T_BOL};
      case 15: return (Val){.i = x | y, .t = T_INT};
      case 16: return (Val){.i = x & y, .t = T_INT};
      case 17: return (Val){.i = _sh_check(x, y, 1), .t = T_INT};
      case 18: return (Val){.i = _sh_check(x, y, 0), .t = T_INT};
      case 19: return (Val){.i = x ^ y, .t = T_INT};
    }
  }
  if (op == 1 && (a.t == T_STR || b.t == T_STR)) {
    /* v3.5.27: STR+STR → _concat2 (arena, 1 alloc, sin _fmt ni leaks).
       Antes: _fmt(a) + _fmt(b) (2 malloc+copias) + malloc + _v_str (3ª copia
       al arena) con 3 buffers perdidos por llamada — el hotspot del gap de
       texto. Mixto (texto + otro tipo): solo se formatea el lado no-texto. */
    if (a.t == T_STR && b.t == T_STR) return _concat2(a, b);
    char* as = a.t == T_STR ? NULL : _fmt(a);
    char* bs = b.t == T_STR ? NULL : _fmt(b);
    const char* sa = a.t == T_STR ? (a.s ? a.s : "") : as;
    const char* sb = b.t == T_STR ? (b.s ? b.s : "") : bs;
    size_t l1 = strlen(sa), l2 = strlen(sb);
    char* m = _sa_alloc(l1 + l2 + 1);
    if (!m) m = (char*)malloc(l1 + l2 + 1);
    memcpy(m, sa, l1);
    memcpy(m + l1, sb, l2);
    m[l1 + l2] = 0;
    if (as) free(as);
    if (bs) free(bs);
    return _v_str_take(m);
  }
  if (op >= 1 && op <= 6) return _arith(op, a, b);
  switch (op) {
    case 7:  return _v_bool(_eq(a, b));
    case 8:  return _v_bool(!_eq(a, b));
    case 9:  return _v_bool(_lts(a, b));
    case 10: return _v_bool(_lts(a, b) || _eq(a, b));
    case 11: return _v_bool(!(_lts(a, b) || _eq(a, b)));
    case 12: return _v_bool(!_lts(a, b));
    case 13: return _v_bool(_truthy(a) && _truthy(b));
    case 14: return _v_bool(_truthy(a) || _truthy(b));
    case 15: return _v_int((int64_t)_asf(a) | (int64_t)_asf(b));
    case 16: return _v_int((int64_t)_asf(a) & (int64_t)_asf(b));
    case 17: return _v_int(_sh_check((int64_t)_asf(a), (int64_t)_asf(b), 1));
    case 18: return _v_int(_sh_check((int64_t)_asf(a), (int64_t)_asf(b), 0));
    case 19: return _v_int((int64_t)_asf(a) ^ (int64_t)_asf(b));
  }
  return _v_int(0);
}

LW_HOT Val _neg(Val a) {
  if (a.t == T_FLT) return _v_flt(-a.f);
  /* wrap de INT64_MIN (paridad VM: wrapping_neg) */
  if (a.i == INT64_MIN) return a;
  return _v_int(-a.i);
}
LW_HOT Val _not(Val a) { return _v_bool(!_truthy(a)); }
LW_HOT Val _bnot(Val a) {
  /* v3.130.6 (t23): entero directo — el paso por double perdía
     precisión en INT64_MAX ((double)2^63-1 = 2^63) → UB. */
  if (a.t == T_INT) return _v_int(~a.i);
  return _v_int(~(int64_t)_asf(a));
}

/* QA (cast real): conversiones runtime de `X como T`. */
LW_HOT Val _to_int(Val a) {
  a = _deref(a);
  if (a.t == T_FLT) return _v_int((int64_t)a.f); /* trunca hacia cero */
  if (a.t == T_INT) return a;
  if (a.t == T_BOL) return _v_int(a.i != 0 ? 1 : 0);
  return _v_int(0);
}
/* v3.130.6 (deuda paridad t17): `__str_a_entero` — paridad VM
   (format! → trunca en '.' → parse i64 completo; fallo → 0). */
static Val _str_a_entero(Val v) {
  char* s = _fmt(_deref(v));
  char* dot = strchr(s, '.');
  if (dot) *dot = 0;
  char* end = NULL;
  long long n = strtoll(s, &end, 10);
  int ok = (end != s && end && *end == '\0');
  free(s);
  return _v_int(ok ? (int64_t)n : 0);
}

LW_HOT Val _to_flt(Val a) {
  a = _deref(a);
  if (a.t == T_FLT) return a;
  if (a.t == T_INT) return _v_flt((double)a.i);
  if (a.t == T_BOL) return _v_flt(a.i != 0 ? 1.0 : 0.0);
  return _v_flt(0.0);
}

/* v3.5.12: forward decls UTF-8 (definiciones más abajo, antes de _case_str) */
static int _utf8_decode(const unsigned char* p, unsigned* cp);
static int _utf8_encode(unsigned cp, char* out);
static size_t _utf8_len(const char* s);

/* QA (slice de rango): `a[x..y]` / `a[x..=y]` sobre texto y listas, con la
   MISMA semántica que la VM (ArrayGet con índice-rango): los negativos
   saturan a 0 y los índices fuera de rango se omiten. */
static Val _arrn(Val* xs, int n); /* forward (definida más abajo) */
static Val _rodaja(Val c, Val s0, Val e0, Val inc) {
  c = _deref(c);
  int64_t start = (int64_t)_asf(s0);
  int64_t end = (int64_t)_asf(e0);
  int inclusive = _truthy(inc);
  int64_t last = inclusive ? end : end - 1;
  if (c.t == T_STR) {
    const char* cs = c.s ? c.s : "";
    int64_t n = (int64_t)_utf8_len(cs);
    int64_t cnt = 0, i;
    if (start <= last) {
      for (i = start; i <= last; i++) {
        int64_t u = i < 0 ? 0 : i;
        if (u < n) cnt++;
      }
    }
    char* buf = (char*)malloc((size_t)(cnt * 4 + 1));
    if (!buf) return _v_str("");
    int64_t o = 0;
    if (start <= last) {
      for (i = start; i <= last; i++) {
        int64_t u = i < 0 ? 0 : i;
        if (u >= n) continue;
        const unsigned char* q = (const unsigned char*)cs;
        unsigned cp = 0; int L = 1; int64_t j = 0;
        while (*q && j < u) { L = _utf8_decode(q, &cp); q += L; j++; }
        L = _utf8_decode(q, &cp);
        int el = _utf8_encode(cp, buf + o);
        o += el;
      }
    }
    buf[o] = 0;
    return _v_str_take(buf);
  }
  if (c.t == T_ARR) {
    int64_t n = c.argc;
    int64_t cap = (start <= last && last >= start) ? (last - start + 1) : 0;
    Val* out = (Val*)malloc(sizeof(Val) * (size_t)cap);
    int64_t o = 0, i;
    if (start <= last) {
      for (i = start; i <= last; i++) {
        int64_t u = i < 0 ? 0 : i;
        if (u < n) out[o++] = _dcp(c.items[u]);
      }
    }
    return _arrn(out, (int)o);
  }
  return c;
}

static inline Val _dcp(Val v) {
  if (__builtin_expect(v.t <= T_BOL || v.t == T_STR || v.t == T_NON || v.t == T_VOD, 1)) return v;
  /* Una referencia se copia tal cual (el punto de escritura no cambia). */
  if (v.t == T_PTR || v.t == T_FRE) return v;
  if (v.t == T_ARR || v.t == T_TUP || v.t == T_ENM) {
    Val nv = v;
    /* v3.5.12: reservar también la CAPACIDAD sobrante. Antes se malloc(eabais)
       argc slots pero nv heredaba cap (p.ej. 8 por crecimiento amortizado);
       el siguiente push in-place (_arr_push_ip, cap>argc) escribía FUERA del
       buffer → corrupción de heap (test_vectordb / iso: xs[0][0]=0, abort de
       glibc con aliasing cur=xs; cur.agregar; xs=cur). */
    size_t alloc = v.cap > 0 ? v.cap : (v.argc > 0 ? (size_t)v.argc : 1);
    nv.items = (Val*)malloc(sizeof(Val) * alloc);
    for (int i = 0; i < v.argc; i++) nv.items[i] = _dcp(v.items[i]);
    return nv;
  }
  if (v.t == T_MAP) {
    Val nv = v;
    nv.items = (Val*)malloc(sizeof(Val) * (v.argc > 0 ? v.argc * 2 : 2));
    for (int i = 0; i < v.argc * 2; i++) nv.items[i] = _dcp(v.items[i]);
    return nv;
  }
  if (v.t == T_STT) {
    Val nv = v;
    nv.items = (Val*)malloc(sizeof(Val) * (v.argc > 0 ? v.argc * 2 : 2));
    for (int i = 0; i < v.argc * 2; i++) nv.items[i] = _dcp(v.items[i]);
    return nv;
  }
  return v;
}

static Val _arrn(Val* xs, int n) {
  Val v = _v_int(0);
  v.t = T_ARR;
  v.argc = n;
  v.cap = n;
  v.items = (Val*)malloc(sizeof(Val) * (n > 0 ? n : 1));
  for (int i = 0; i < n; i++) v.items[i] = xs[i];
  return v;
}
static Val _tupn(Val* xs, int n) {
  Val v = _arrn(xs, n);
  v.t = T_TUP;
  return v;
}
static Val _arr_push(Val a, Val x) {
  /* semántica de copia (receptores no-variables / builtins) */
  Val* ns = (Val*)malloc(sizeof(Val) * (a.argc + 1));
  for (int i = 0; i < a.argc; i++) ns[i] = a.items[i];
  ns[a.argc] = x;
  a.argc++;
  a.cap = a.argc;
  a.items = ns;
  return a;
}
/* v3.5.7: push in-place con crecimiento amortizado (O(1) amort). Solo para
   ArrayPushVar: el buffer es exclusivo del slot (Stores y args de llamada se
   copian en profundidad), así que mutar in-place preserva la semántica de
   valores y da O(n) en bucles de agregar (stress_04). */
static inline Val _arr_push_ip(Val a, Val x) {
  if (__builtin_expect(a.cap > a.argc, 1)) {
    a.items[a.argc++] = x;
    return a;
  }
  int ncap = a.argc < 8 ? 8 : a.argc * 2;
  Val* ns = (Val*)realloc(a.items, sizeof(Val) * ncap);
  if (!ns) { ns = (Val*)malloc(sizeof(Val) * ncap); for (int i = 0; i < a.argc; i++) ns[i] = a.items[i]; }
  ns[a.argc++] = x;
  a.items = ns;
  a.cap = ncap;
  return a;
}
static inline Val _arr_get(Val a, int64_t ix) {
  /* Fuzzing 3.3.6: indexado de textos "abc"[1] (paridad con VM).
     v3.5.12: devuelve el CODEPOINT ix (no el byte).
     v3.5.25: fast-path T_ARR con expectativas de rama. */
  if (__builtin_expect(a.t == T_ARR, 1)) {
    if (__builtin_expect(ix >= 0 && ix < a.argc, 1)) return a.items[ix];
    char _eb[96];
    snprintf(_eb, sizeof _eb, "Índice %lld fuera de rango (largo: %d)", (long long)ix, a.argc);
    _rt_throw(_eb);
    return _v_void();
  }
  if (a.t == T_STR) {
    const char* cs = a.s ? a.s : "";
    int64_t n = (int64_t)_utf8_len(cs);
    if (ix < 0 || ix >= n) {
      char _eb[96];
      snprintf(_eb, sizeof _eb, "Índice %lld fuera de rango (largo: %lld)", (long long)ix, (long long)n);
      _rt_throw(_eb);
    }
    const unsigned char* p = (const unsigned char*)cs;
    int64_t i = 0; unsigned cp = 0; int L = 1;
    while (*p && i <= ix) { L = _utf8_decode(p, &cp); if (i == ix) break; p += L; i++; }
    char buf[5]; int el = _utf8_encode(cp, buf); buf[el] = 0;
    return _v_str(buf);
  }
  /* v3.5.25: camino genérico (tuplas y demás) con bounds. */
  if (ix < 0 || ix >= a.argc) {
    char _eb[96];
    snprintf(_eb, sizeof _eb, "Índice %lld fuera de rango (largo: %d)", (long long)ix, a.argc);
    _rt_throw(_eb);
  }
  return a.items[ix];
}
/* v3.94.24 (bug rango-en-variable): indexado con un VALOR, no un entero crudo.
   La VM acepta `a[r]` / `s[r]` donde `r` es una variable con un rango
   (lista<entero>): para cada entero del rango se selecciona ese índice (los
   fuera de rango se omiten). El backend C coaccionaba el rango a entero con
   `_i.i` (== 0) y devolvía el primer elemento. */
static Val _arr_getv(Val a, Val ix) {
  if (ix.t == T_ARR) {
    if (a.t == T_STR) {
      const char* cs = a.s ? a.s : "";
      int64_t n = (int64_t)_utf8_len(cs);
      char* buf = (char*)malloc((size_t)(ix.argc * 4 + 1));
      if (!buf) return _v_str("");
      int64_t o = 0;
      for (int k = 0; k < ix.argc; k++) {
        int64_t u = (int64_t)_asf(ix.items[k]);
        if (u < 0 || u >= n) continue;
        const unsigned char* p = (const unsigned char*)cs;
        unsigned cp = 0; int L = 1; int64_t j = 0;
        while (*p && j < u) { L = _utf8_decode(p, &cp); p += L; j++; }
        L = _utf8_decode(p, &cp);
        o += _utf8_encode(cp, buf + o);
      }
      buf[o] = 0;
      return _v_str_take(buf);
    }
    if (a.t == T_ARR) {
      Val* out = (Val*)malloc(sizeof(Val) * (size_t)(ix.argc > 0 ? ix.argc : 1));
      int64_t o = 0;
      for (int k = 0; k < ix.argc; k++) {
        int64_t u = (int64_t)_asf(ix.items[k]);
        if (u >= 0 && u < a.argc) out[o++] = _dcp(a.items[u]);
      }
      return _arrn(out, (int)o);
    }
    return _arr_get(a, 0);
  }
  return _arr_get(a, (int64_t)_asf(ix));
}

static Val _arr_set(Val a, int64_t ix, Val x) {
  (void)x;
  if (a.t == T_STR) {
    char _eb[96];
    snprintf(_eb, sizeof _eb, "No se puede asignar a un índice de texto");
    _rt_throw(_eb);
  }
  if (ix < 0 || ix >= a.argc) {
    char _eb[96];
    snprintf(_eb, sizeof _eb, "Índice %lld fuera de rango (largo: %d)", (long long)ix, a.argc);
    _rt_throw(_eb);
  }
  a.items[ix] = x;
  return a;
}
LW_HOT Val _arr_len(Val a) {
  /* Fuzzing 3.3.6: largo() sobre texto también (paridad con VM).
     v3.5.12: cuenta CODEPOINTS UTF-8, no bytes (paridad chars().count()). */
  if (a.t == T_STR) return _v_int((int64_t)_utf8_len(a.s ? a.s : ""));
  return _v_int(a.argc);
}
static Val _arr_rev(Val a) {
  Val* ns = (Val*)malloc(sizeof(Val) * (a.argc + 1));
  for (int i = 0; i < a.argc; i++) ns[i] = a.items[a.argc - 1 - i];
  return _arrn(ns, a.argc);
}
static int _asc_cmp(const void* pa, const void* pb) {
  Val a = *(Val*)pa, b = *(Val*)pb;
  double an = (a.t == T_FLT) ? a.f : (double)a.i;
  double bn = (b.t == T_FLT) ? b.f : (double)b.i;
  if (an < bn) return -1;
  if (an > bn) return 1;
  return 0;
}
static Val _arr_sort(Val a) {
  Val* ns = (Val*)malloc(sizeof(Val) * (a.argc + 1));
  for (int i = 0; i < a.argc; i++) ns[i] = a.items[i];
  if (a.argc > 1) qsort(ns, a.argc, sizeof(Val), _asc_cmp);
  return _arrn(ns, a.argc);
}

static Val _res(Val x, int ok) {
  Val v = _arrn(&x, 1);
  v.t = ok ? T_OK : T_ERR;
  return v;
}
/* v3.130.6 (deuda paridad t18): file I/O — paridad VM
   (__existe_archivo → bool; __escribir_archivo → exito(bool)/error;
   __leer_archivo → exito(texto)/error). */
static Val _file_exists_v(Val p) {
  const char* s = (p.t == T_STR && p.s) ? p.s : "";
  FILE* f = fopen(s, "rb");
  if (f) { fclose(f); return _v_bool(1); }
  return _v_bool(0);
}
static Val _file_write_v(Val p, Val c) {
  const char* s = (p.t == T_STR && p.s) ? p.s : "";
  const char* d = (c.t == T_STR && c.s) ? c.s : "";
  FILE* f = fopen(s, "wb");
  if (!f) return _res(_v_str("No se pudo escribir archivo"), 0);
  size_t n = strlen(d);
  size_t w = fwrite(d, 1, n, f);
  fclose(f);
  if (w != n) return _res(_v_str("No se pudo escribir archivo"), 0);
  return _res(_v_bool(1), 1);
}
static Val _file_read_v(Val p) {
  const char* s = (p.t == T_STR && p.s) ? p.s : "";
  FILE* f = fopen(s, "rb");
  if (!f) return _res(_v_str("No se pudo leer archivo"), 0);
  if (fseek(f, 0, SEEK_END) != 0) { fclose(f); return _res(_v_str("No se pudo leer archivo"), 0); }
  long sz = ftell(f);
  if (sz < 0) { fclose(f); return _res(_v_str("No se pudo leer archivo"), 0); }
  rewind(f);
  char* buf = (char*)malloc((size_t)sz + 1);
  if (!buf) { fclose(f); return _res(_v_str("sin memoria"), 0); }
  size_t r = fread(buf, 1, (size_t)sz, f);
  buf[r] = 0;
  fclose(f);
  Val v = _v_str(buf);
  return _res(v, 1);
}
static Val _unwrap(Val v) {
  if (v.t == T_OK || v.t == T_SOM) return v.items[0];
  return v;
}
static Val _some(Val x) {
  Val v = _arrn(&x, 1);
  v.t = T_SOM;
  return v;
}
static Val _none(void) { Val v = _v_int(0); v.t = T_NON; return v; }

static Val _enm(const char* en, const char* vr, int argc, Val* xs) {
  Val v = _v_int(0);
  v.t = T_ENM;
  v.en = en;
  v.vr = vr;
  v.argc = argc;
  v.items = (Val*)malloc(sizeof(Val) * (argc > 0 ? argc : 1));
  for (int i = 0; i < argc; i++) v.items[i] = xs[i];
  return v;
}
static Val _st_new(const char* nm, int n, Val* vs, const char** ns) {
  Val v = _v_int(0);
  v.t = T_STT;
  v.en = nm;
  v.argc = n;
  v.items = (Val*)malloc(sizeof(Val) * (n > 0 ? n * 2 : 2));
  for (int i = 0; i < n; i++) {
    v.items[2 * i] = _v_str(ns[i]);
    v.items[2 * i + 1] = vs[i];
  }
  return v;
}
static Val _st_get(Val s, const char* f) {
  for (int i = 0; i < s.argc; i++) {
    if (!strcmp(s.items[2 * i].s, f)) return s.items[2 * i + 1];
  }
  fprintf(stderr, "Campo '%s' no encontrado en struct\n", f);
  exit(3);
  return _v_int(0);
}
static Val _st_set(Val s, const char* f, Val x) {
  for (int i = 0; i < s.argc; i++) {
    if (!strcmp(s.items[2 * i].s, f)) {
      s.items[2 * i + 1] = x;
      return s;
    }
  }
  fprintf(stderr, "Campo '%s' no encontrado en struct\n", f);
  exit(3);
  return s;
}

/* v3.5.18: _fmt con buffers de tamaño exacto. Antes: malloc(8192) por
   llamada (leak de ~8-40KB por iteración en bucles de strings — descubierto
   por el benchmark) y memcpy sin límite para T_STR/arrays (heap-overflow
   con textos >8KB). Ahora cada caso reserva lo que necesita. */
static char* _fmt_grow(char* b, size_t* cap, size_t need) {
  if (need <= *cap) return b;
  while (*cap < need) *cap *= 2;
  return (char*)realloc(b, *cap);
}

static char* _fmt(Val v) {
  v = _deref(v);
  switch (v.t) {
    case T_INT: {
      char* b = (char*)malloc(32);
      /* v3.5.27: itoa manual — snprintf("%lld") costaba ~100-300ns por llamada. */
      _itoa_ll((long long)v.i, b);
      return b;
    }
    case T_FLT: {
      double d = v.f;
      char* b = (char*)malloc(512);
      if (isinf(d)) { snprintf(b, 512, "%s", d > 0 ? "inf" : "-inf"); return b; }
      if (isnan(d)) { snprintf(b, 512, "NaN"); return b; }
      if (d == (double)(int64_t)d && fabs(d) < 1e16) {
        snprintf(b, 512, "%lld", (long long)d);
        return b;
      } else {
        /* Paridad VM (Display de Rust): notación decimal plana con los
           dígitos mínimos que round-tripan — nunca notación científica.
           1) %.*g con precisión mínima que round-tripa (dígitos exactos).
           2) Conversión de esa cadena (quizá con e±XX) a decimal plano. */
        int _p; char _t[64];
        for (_p = 1; _p <= 17; _p++) {
          snprintf(_t, sizeof _t, "%.*g", _p, d);
          if (strtod(_t, NULL) == d) break;
        }
        if (_p > 17) { snprintf(_t, sizeof _t, "%.17g", d); _p = 17; }
        char* _src = _t;
        int _neg = 0;
        if (*_src == '-') { _neg = 1; _src++; }
        char _dig[64]; int _nd = 0; int _exp = 0; int _frac = -1; int _i;
        for (_i = 0; _src[_i] && _src[_i] != 'e' && _src[_i] != 'E'; _i++) {
          if (_src[_i] == '.') { _frac = _nd; continue; }
          _dig[_nd++] = _src[_i];
        }
        if (_src[_i] == 'e' || _src[_i] == 'E') _exp = atoi(_src + _i + 1);
        if (_frac < 0) _frac = _nd; /* entero tipo 1e+30 */
        int _pos = _frac + _exp; /* dígitos antes del punto decimal */
        char* _o = b;
        if (_neg) *_o++ = '-';
        if (_pos <= 0) {
          *_o++ = '0'; *_o++ = '.';
          int _z; for (_z = 0; _z < -_pos && _o < b + 500; _z++) *_o++ = '0';
          for (_i = 0; _i < _nd && _o < b + 500; _i++) *_o++ = _dig[_i];
        } else if (_pos >= _nd) {
          for (_i = 0; _i < _nd; _i++) *_o++ = _dig[_i];
          for (_i = _nd; _i < _pos && _o < b + 500; _i++) *_o++ = '0';
        } else {
          for (_i = 0; _i < _pos; _i++) *_o++ = _dig[_i];
          *_o++ = '.';
          for (_i = _pos; _i < _nd && _o < b + 500; _i++) *_o++ = _dig[_i];
        }
        *_o = 0;
        return b;
      }
    }
    case T_BOL: {
      char* b = (char*)malloc(8);
      snprintf(b, 8, "%s", v.i ? "true" : "false");
      return b;
    }
    case T_STR: {
      const char* s = v.s ? v.s : "";
      size_t n = strlen(s);
      char* b = (char*)malloc(n + 1);
      memcpy(b, s, n + 1);
      return b;
    }
    case T_FRE: {
      char* b = (char*)malloc(64 + (v.s ? strlen(v.s) : 1));
      snprintf(b, 64 + (v.s ? strlen(v.s) : 1), "<funcion %s>", v.s ? v.s : "?");
      return b;
    }
    case T_VOD: {
      char* b = (char*)malloc(8); snprintf(b, 8, "void"); return b;
    }
    case T_NON: {
      char* b = (char*)malloc(8); snprintf(b, 8, "ninguno"); return b;
    }
    case T_OK: {
      char* x = _fmt(v.items[0]);
      char* b = (char*)malloc(strlen(x) + 16);
      snprintf(b, strlen(x) + 16, "exito(%s)", x);
      free(x);
      return b;
    }
    case T_ERR: {
      char* x = _fmt(v.items[0]);
      char* b = (char*)malloc(strlen(x) + 16);
      snprintf(b, strlen(x) + 16, "error(%s)", x);
      free(x);
      return b;
    }
    case T_SOM: {
      char* x = _fmt(v.items[0]);
      char* b = (char*)malloc(strlen(x) + 16);
      snprintf(b, strlen(x) + 16, "algun(%s)", x);
      free(x);
      return b;
    }
    case T_ARR: {
      size_t cap = 64, off = 0;
      char* b = (char*)malloc(cap);
      b[off++] = '[';
      for (int i = 0; i < v.argc; i++) {
        if (i > 0) { b = _fmt_grow(b, &cap, off + 3); b[off++] = ','; b[off++] = ' '; }
        char* item = _fmt(v.items[i]);
        size_t n = strlen(item);
        b = _fmt_grow(b, &cap, off + n + 2);
        memcpy(b + off, item, n);
        off += n;
        free(item);
      }
      b = _fmt_grow(b, &cap, off + 2);
      b[off++] = ']';
      b[off] = 0;
      return b;
    }
    case T_TUP: {
      size_t cap = 64, off = 0;
      char* b = (char*)malloc(cap);
      b[off++] = '(';
      for (int i = 0; i < v.argc; i++) {
        if (i > 0) { b = _fmt_grow(b, &cap, off + 3); b[off++] = ','; b[off++] = ' '; }
        char* item = _fmt(v.items[i]);
        size_t n = strlen(item);
        b = _fmt_grow(b, &cap, off + n + 2);
        memcpy(b + off, item, n);
        off += n;
        free(item);
      }
      b = _fmt_grow(b, &cap, off + 2);
      b[off++] = ')';
      b[off] = 0;
      return b;
    }
    case T_ENM: {
      size_t cap = 64 + strlen(v.en ? v.en : "") + strlen(v.vr ? v.vr : "");
      char* b = (char*)malloc(cap);
      size_t off;
      if (v.argc == 0) {
        snprintf(b, cap, "%s::%s", v.en, v.vr);
        return b;
      }
      int n0 = snprintf(b, cap, "%s::%s(", v.en, v.vr);
      off = n0 > 0 ? (size_t)n0 : 0;
      for (int i = 0; i < v.argc; i++) {
        if (i > 0) { b = _fmt_grow(b, &cap, off + 3); b[off++] = ','; b[off++] = ' '; }
        char* item = _fmt(v.items[i]);
        size_t n2 = strlen(item);
        b = _fmt_grow(b, &cap, off + n2 + 2);
        memcpy(b + off, item, n2);
        off += n2;
        free(item);
      }
      b = _fmt_grow(b, &cap, off + 2);
      b[off++] = ')';
      b[off] = 0;
      return b;
    }
    case T_STT: {
      size_t cap = 64, off = 0;
      char* b = (char*)malloc(cap);
      b[off++] = '{';
      b[off++] = ' ';
      for (int i = 0; i < v.argc; i++) {
        if (i > 0) { b = _fmt_grow(b, &cap, off + 3); b[off++] = ','; b[off++] = ' '; }
        char* f = _fmt(v.items[2 * i]);
        char* fv = _fmt(v.items[2 * i + 1]);
        size_t n1 = strlen(f), n2 = strlen(fv);
        b = _fmt_grow(b, &cap, off + n1 + n2 + 4);
        memcpy(b + off, f, n1); off += n1;
        b[off++] = ':'; b[off++] = ' ';
        memcpy(b + off, fv, n2); off += n2;
        free(f); free(fv);
      }
      b = _fmt_grow(b, &cap, off + 3);
      b[off++] = ' ';
      b[off] = '}';
      b[off + 1] = 0;
      return b;
    }
    case T_MAP: {
      size_t cap = 64, off = 0;
      char* b = (char*)malloc(cap);
      b[off++] = '{';
      for (int i = 0; i < v.argc; i++) {
        if (i > 0) { b = _fmt_grow(b, &cap, off + 3); b[off++] = ','; b[off++] = ' '; }
        char* k = _fmt(v.items[2 * i]);
        char* kv = _fmt(v.items[2 * i + 1]);
        size_t n1 = strlen(k), n2 = strlen(kv);
        b = _fmt_grow(b, &cap, off + n1 + n2 + 4);
        memcpy(b + off, k, n1); off += n1;
        b[off++] = ':'; b[off++] = ' ';
        memcpy(b + off, kv, n2); off += n2;
        free(k); free(kv);
      }
      b = _fmt_grow(b, &cap, off + 3);
      b[off++] = ' ';
      b[off] = '}';
      b[off + 1] = 0;
      return b;
    }
    default: {
      char* b = (char*)malloc(1);
      b[0] = 0;
      return b;
    }
  }
}

/* v3.5.27: a_texto() como función del runtime. Fast-path entero: itoa manual
   directo al arena (sin snprintf, sin malloc). El resto delega en _fmt, igual
   que antes (_v_str_take adopta el buffer). */
static inline Val _to_text_ll(long long v) {
  Val r = _v_int(0);
  r.t = T_STR;
  r.s = _itoa_sa(v);
  return r;
}
static inline Val _to_text(Val v) {
  v = _deref(v);
  if (__builtin_expect(v.t == T_INT, 1)) return _to_text_ll((long long)v.i);
  if (v.t == T_STR) return v; /* inmutable: compartir == copiar */
  return _v_str_take(_fmt(v));
}
/* v3.5.27: largo() como función del runtime (para el camino de expresiones).
   MISMA tabla que la emisión legacy: ARR/TUP/MAP → argc, STR → utf8, resto 0. */
static inline long long _largo_ll(Val x) {
  x = _deref(x);
  if (x.t == T_ARR || x.t == T_TUP || x.t == T_MAP) return (long long)x.argc;
  if (x.t == T_STR) return (long long)_utf8_len(x.s ? x.s : "");
  return 0;
}

static Val _read_ln(void) {
  char buf[4096];
  if (!fgets(buf, sizeof(buf), stdin)) return _v_str("");
  size_t n = strlen(buf);
  while (n > 0 && (buf[n - 1] == '\n' || buf[n - 1] == '\r')) buf[--n] = 0;
  char* end = NULL;
  long long ll = strtoll(buf, &end, 10);
  if (end != buf && *end == 0) return _v_int(ll);
  double d = strtod(buf, &end);
  if (end != buf && *end == 0) return _v_flt(d);
  return _v_str(buf);
}

/* ==================== builtin natives ==================== */

static Val _call_by_name(const char* nm);

static Val _map_new(void) { Val v = _v_int(0); v.t = T_MAP; v.argc = 0; v.items = NULL; return v; }
static Val _map_set(Val m, Val k, Val x) {
  /* NOTA (limitación documentada): este mapa es de VALOR (copia en cada
     asignación vía _dcp), por lo que `d = __map_poner(d, ...)` en bucle es
     O(n) por inserción en el backend C (la VM usa ImMap persistente, O(log
     n)). El buffer anterior no se libera (sin recuento de referencias), así
     que mapas muy grandes en AOT-C consumen O(n²) de memoria — usar la VM
     para mapas masivos. Ver AUDITORIA_V39424.md, ítem 8. */
  int n = m.argc;
  /* v3.130.6 (deuda paridad): si la clave YA existe, reemplazar su valor.
     Antes se siempre se anexaba un par nuevo y `_map_get` devolvía la
     PRIMERA aparición → sobrescritura silenciosamente perdida (t02). */
  for (int i = 0; i < n; i++) {
    if (_eq(m.items[2 * i], k)) {
      Val nv = m;
      Val* ni = (Val*)malloc(sizeof(Val) * (size_t)n * 2);
      for (int j = 0; j < n * 2; j++) ni[j] = m.items[j];
      ni[2 * i + 1] = x;
      nv.items = ni;
      return nv;
    }
  }
  Val nv = m;
  Val* ni = (Val*)malloc(sizeof(Val) * ((size_t)n + 1) * 2);
  for (int i = 0; i < n * 2; i++) ni[i] = m.items[i];
  ni[2 * n] = k; ni[2 * n + 1] = x;
  nv.items = ni; nv.argc = n + 1;
  return nv;
}
/* v3.130.7 (paridad de recursos): mutación in-place del slot para MapSetVar
   (`d = __map_poner(d, k, v)`). El buffer es dueño exclusivo del slot (los
   demás Stores y args de llamada se deep-copian vía _dcp), igual que
   _arr_push_ip. Reemplazar clave existente: 0 allocs. Insertar: realloc
   libera el buffer viejo si se mueve → O(n) de memoria en vez de O(n²)
   (antes cada inserción copiaba el mapa completo y el buffer anterior quedaba
   huérfano — AUDITORIA_V39424 ítem 8). */
static Val _map_set_ip(Val m, Val k, Val x) {
  if (m.t != T_MAP) return _map_set(m, k, x);
  int n = m.argc;
  /* Semántica de valor en el write-back (MapSetVar no pasa por Store+_dcp). */
  x = _dcp(x);
  for (int i = 0; i < n; i++) {
    if (_eq(m.items[2 * i], k)) {
      m.items[2 * i + 1] = x;
      return m;
    }
  }
  Val* ni = (Val*)realloc(m.items, sizeof(Val) * (size_t)(n + 1) * 2);
  if (!ni) return m; /* OOM: conserva el mapa anterior (pierde el set) */
  ni[2 * n] = _dcp(k);
  ni[2 * n + 1] = x;
  m.items = ni;
  m.argc = n + 1;
  return m;
}
static Val _map_get(Val m, Val k) {
  for (int i = 0; i < m.argc; i++) if (_eq(m.items[2 * i], k)) return m.items[2 * i + 1];
  return _v_void();
}
static Val _map_has(Val m, Val k) {
  for (int i = 0; i < m.argc; i++) if (_eq(m.items[2 * i], k)) return _v_bool(1);
  return _v_bool(0);
}
static Val _map_len(Val m) { return _v_int(m.argc); }
static Val _map_keys(Val m) {
  Val* ns = (Val*)malloc(sizeof(Val) * (m.argc + 1));
  for (int i = 0; i < m.argc; i++) ns[i] = m.items[2 * i];
  return _arrn(ns, m.argc);
}

/* v3.130.6 (fuzz7/selfhost): puerto C de native_lex (crates/lumen-vm).
   Produce EXACTAMENTE el mismo mapa: "0".. → {t,v,linea,col}, token EOF en
   la clave a_texto(cnt) y "cnt" → entero. Tipos: 1=Ident 2=Numero 3=String
   4=Oper 5=Punt 6=Kw 99=EOF. */
static const char* _lx_kws[] = {
  "si","if","sino","else","mientras","while","para","for",
  "funcion","function","retornar","return","entero","texto","numero",
  "booleano","decimal","lista","diccionario","void","importar","romper",
  "continuar","verdadero","falso","imprimir","intentar","try","exito",
  "error","const","true","false","estructura","struct","enum","elegir",
  "opcion","resultado","sea","let","en","in","algun","some","ninguno",
  "none","rasgo","trait","impl","como","posponer","defer", NULL };
static int _lx_kw(const char* s) {
  for (int i = 0; _lx_kws[i]; i++) if (strcmp(_lx_kws[i], s) == 0) return 1;
  return 0;
}
static int _lx_idst(unsigned char c) {
  return (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') || c == '_';
}
static int _lx_idct(unsigned char c) { return _lx_idst(c) || (c >= '0' && c <= '9'); }
static int _lx_dg(unsigned char c) { return c >= '0' && c <= '9'; }
static int _lx_hex(unsigned char c) {
  return _lx_dg(c) || (c >= 'a' && c <= 'f') || (c >= 'A' && c <= 'F');
}
static int _lx_pt(unsigned char c) {
  return c==';'||c=='('||c==')'||c=='{'||c=='}'||c==','||c=='.'||
         c=='['||c==']'||c==':';
}
/* longitud en bytes del codepoint UTF-8 que empieza en p (1..4) */
static int _lx_u8(const char* p) {
  unsigned char c = (unsigned char)*p;
  if (c < 0x80) return 1;
  if ((c >> 5) == 6) return 2;
  if ((c >> 4) == 14) return 3;
  if ((c >> 3) == 30) return 4;
  return 1;
}
typedef struct { long t; char* v; long ln, cl; } LXTok;
static Val _lx_tokmap(long t, const char* v, long ln, long cl) {
  Val m = _map_new();
  m = _map_set(m, _v_str("t"), _v_int(t));
  m = _map_set(m, _v_str("v"), _v_str(v ? v : ""));
  m = _map_set(m, _v_str("linea"), _v_int(ln));
  m = _map_set(m, _v_str("col"), _v_int(cl));
  return m;
}
static char* _lx_dup(const char* s, long n) {
  char* m = (char*)malloc((size_t)n + 1);
  if (!m) return NULL;
  memcpy(m, s, (size_t)n);
  m[n] = 0;
  return m;
}
static Val _lexer_nativo_v(Val sv) {
  const char* src = (sv.t == T_STR && sv.s) ? sv.s : "";
  /* Normaliza CRLF → LF y elimina CR sueltos (igual que native_lex). */
  size_t sl = strlen(src);
  char* norm = (char*)malloc(sl + 1);
  if (!norm) return _map_new();
  size_t j = 0;
  for (size_t i = 0; i < sl; i++) {
    if (src[i] == '\r') {
      if (i + 1 < sl && src[i + 1] == '\n') { i++; norm[j++] = '\n'; }
    } else {
      norm[j++] = src[i];
    }
  }
  norm[j] = 0;
  const char* s = norm;
  long n = (long)j;
  long cap = 64, cnt = 0;
  LXTok* tk = (LXTok*)malloc(sizeof(LXTok) * (size_t)cap);
  if (!tk) { free(norm); return _map_new(); }
  long i = 0, ln = 1, cl = 1;
  while (i < n) {
    unsigned char c = (unsigned char)s[i];
    if (c == ' ' || c == '\t') { i++; cl++; continue; }
    if (c == '\n') { i++; ln++; cl = 1; continue; }
    if (c == '\r') { i++; continue; }
    /* Identificador / palabra clave */
    if (_lx_idst(c)) {
      long st = i;
      while (i < n && _lx_idct((unsigned char)s[i])) i++;
      long len = i - st;
      char* id = _lx_dup(s + st, len);
      if (!id) break;
      long t = _lx_kw(id) ? 6 : 1;
      if (cnt == cap) {
        cap *= 2;
        tk = (LXTok*)realloc(tk, sizeof(LXTok) * (size_t)cap);
        if (!tk) { free(id); free(norm); return _map_new(); }
      }
      tk[cnt].t = t; tk[cnt].v = id; tk[cnt].ln = ln; tk[cnt].cl = cl;
      cnt++;
      cl += len;
      continue;
    }
    /* Número (decimal o hexadecimal) */
    if (_lx_dg(c)) {
      long st = i;
      if (s[st] == '0' && st + 1 < n && (s[st + 1] == 'x' || s[st + 1] == 'X')) {
        i = st + 2;
        long long hv = 0;
        while (i < n && _lx_hex((unsigned char)s[i])) {
          unsigned char ch = (unsigned char)s[i];
          int dv = (ch >= '0' && ch <= '9') ? (int)ch - '0'
                : (ch >= 'a' && ch <= 'f') ? (int)ch - 'a' + 10
                : (int)ch - 'A' + 10;
          hv = hv * 16 + dv;
          i++;
        }
        long adv = i - st;
        char buf[32];
        snprintf(buf, sizeof buf, "%lld", hv);
        if (cnt == cap) {
          cap *= 2;
          tk = (LXTok*)realloc(tk, sizeof(LXTok) * (size_t)cap);
          if (!tk) { free(norm); return _map_new(); }
        }
        tk[cnt].t = 2; tk[cnt].v = _lx_dup(buf, (long)strlen(buf));
        tk[cnt].ln = ln; tk[cnt].cl = cl;
        cnt++;
        cl += adv;
        continue;
      }
      /* Decimal: dígitos y un único punto interior. */
      int prev_not_dot = (st == 0) ? 1 : (s[st - 1] != '.');
      int dot = 0;
      while (i < n) {
        unsigned char cc = (unsigned char)s[i];
        if (_lx_dg(cc)) { i++; continue; }
        if (cc == '.' && i + 1 < n && _lx_dg((unsigned char)s[i + 1]) &&
            !dot && i > st && prev_not_dot) {
          dot = 1; i++; continue;
        }
        break;
      }
      long adv = i - st;
      char* num = _lx_dup(s + st, adv);
      if (!num) break;
      if (cnt == cap) {
        cap *= 2;
        tk = (LXTok*)realloc(tk, sizeof(LXTok) * (size_t)cap);
        if (!tk) { free(num); free(norm); return _map_new(); }
      }
      tk[cnt].t = 2; tk[cnt].v = num; tk[cnt].ln = ln; tk[cnt].cl = cl;
      cnt++;
      cl += adv;
      continue;
    }
    /* Rango .. o ..= (antes que punct) — cl DESPUÉS de consumir (paridad). */
    if (c == '.' && i + 1 < n && s[i + 1] == '.') {
      char rng[4] = {'.', '.', 0, 0};
      i += 2; cl += 2;
      if (i < n && s[i] == '=') { rng[2] = '='; i++; cl++; }
      if (cnt == cap) {
        cap *= 2;
        tk = (LXTok*)realloc(tk, sizeof(LXTok) * (size_t)cap);
        if (!tk) { free(norm); return _map_new(); }
      }
      tk[cnt].t = 4; tk[cnt].v = _lx_dup(rng, (long)strlen(rng));
      tk[cnt].ln = ln; tk[cnt].cl = cl;
      cnt++;
      continue;
    }
    /* Puntuación */
    if (_lx_pt(c)) {
      char p2[2] = {(char)c, 0};
      if (cnt == cap) {
        cap *= 2;
        tk = (LXTok*)realloc(tk, sizeof(LXTok) * (size_t)cap);
        if (!tk) { free(norm); return _map_new(); }
      }
      tk[cnt].t = 5; tk[cnt].v = _lx_dup(p2, 1);
      tk[cnt].ln = ln; tk[cnt].cl = cl;
      cnt++;
      i++; cl++;
      continue;
    }
    /* Comentario de línea */
    if (c == '/' && i + 1 < n && s[i + 1] == '/') {
      while (i < n && s[i] != '\n') i++;
      continue;
    }
    /* Comentario de bloque */
    if (c == '/' && i + 1 < n && s[i + 1] == '*') {
      i += 2;
      while (i + 1 < n && !(s[i] == '*' && s[i + 1] == '/')) i++;
      if (i + 1 < n) i += 2;
      continue;
    }
    /* Cadena con escapes */
    if (c == '"') {
      i++; cl++;
      char* sb = (char*)malloc((size_t)n + 2);
      long sbn = 0;
      if (!sb) break;
      while (i < n && s[i] != '"') {
        if (s[i] == '\\' && i + 1 < n) {
          char nxt = s[i + 1];
          char out;
          switch (nxt) {
            case 'n': out = '\n'; break;
            case 't': out = '\t'; break;
            case 'r': out = '\r'; break;
            case '"': out = '"'; break;
            case '\\': out = '\\'; break;
            default: out = nxt; break;
          }
          sb[sbn++] = out;
          i += 2; cl += 2;
        } else {
          int ul = _lx_u8(s + i);
          for (int k = 0; k < ul && i < n; k++) sb[sbn++] = s[i++];
          cl += 1;
        }
      }
      if (i < n) { i++; cl++; }
      sb[sbn] = 0;
      if (cnt == cap) {
        cap *= 2;
        tk = (LXTok*)realloc(tk, sizeof(LXTok) * (size_t)cap);
        if (!tk) { free(sb); free(norm); return _map_new(); }
      }
      tk[cnt].t = 3; tk[cnt].v = sb; tk[cnt].ln = ln; tk[cnt].cl = cl;
      cnt++;
      continue;
    }
    /* Operadores multi-carácter */
    if (i + 1 < n) {
      char two[3] = {s[i], s[i + 1], 0};
      if (strcmp(two, "||") == 0 || strcmp(two, "&&") == 0 ||
          strcmp(two, "==") == 0 || strcmp(two, "!=") == 0 ||
          strcmp(two, "<=") == 0 || strcmp(two, ">=") == 0 ||
          strcmp(two, "<<") == 0 || strcmp(two, ">>") == 0 ||
          strcmp(two, "++") == 0) {
        if (cnt == cap) {
          cap *= 2;
          tk = (LXTok*)realloc(tk, sizeof(LXTok) * (size_t)cap);
          if (!tk) { free(norm); return _map_new(); }
        }
        tk[cnt].t = 4; tk[cnt].v = _lx_dup(two, 2);
        tk[cnt].ln = ln; tk[cnt].cl = cl;
        cnt++;
        i += 2; cl += 2;
        continue;
      }
    }
    /* Operador de un carácter (o codepoint UTF-8 suelto) */
    {
      int ul = (c >= 0x80) ? _lx_u8(s + i) : 1;
      char* op = _lx_dup(s + i, ul);
      if (!op) break;
      if (cnt == cap) {
        cap *= 2;
        tk = (LXTok*)realloc(tk, sizeof(LXTok) * (size_t)cap);
        if (!tk) { free(op); free(norm); return _map_new(); }
      }
      tk[cnt].t = 4; tk[cnt].v = op;
      tk[cnt].ln = ln; tk[cnt].cl = cl;
      cnt++;
      i += ul; cl += 1;
    }
  }
  /* Post-proceso: fusiona oper(1 car) + ident en palabra clave. */
  long outn = 0;
  LXTok* out = (LXTok*)malloc(sizeof(LXTok) * (size_t)(cnt + 1));
  if (!out) { free(norm); return _map_new(); }
  long ii = 0;
  while (ii < cnt) {
    LXTok* tkp = &tk[ii];
    if (tkp->t == 4 && strlen(tkp->v) == 1 && ii + 1 < cnt) {
      LXTok* nx = &tk[ii + 1];
      if (nx->t == 1) {
        long cl2 = (long)strlen(tkp->v) + (long)strlen(nx->v);
        char* comb = (char*)malloc((size_t)cl2 + 1);
        if (comb) {
          strcpy(comb, tkp->v);
          strcat(comb, nx->v);
          if (_lx_kw(comb)) {
            out[outn].t = 6;
            out[outn].v = comb;
            out[outn].ln = tkp->ln;
            out[outn].cl = tkp->cl;
            outn++;
            ii += 2;
            continue;
          }
          free(comb);
        }
      }
    }
    out[outn++] = *tkp;
    ii++;
  }
  /* Construir el mapa final. */
  Val m = _map_new();
  char kbuf[32];
  for (long idx = 0; idx < outn; idx++) {
    snprintf(kbuf, sizeof kbuf, "%ld", idx);
    m = _map_set(m, _v_str(kbuf),
                 _lx_tokmap(out[idx].t, out[idx].v, out[idx].ln, out[idx].cl));
  }
  snprintf(kbuf, sizeof kbuf, "%ld", outn);
  m = _map_set(m, _v_str(kbuf), _lx_tokmap(99, "", ln, cl));
  m = _map_set(m, _v_str("cnt"), _v_int(outn));
  free(norm);
  return m;
}

/* v3.130.6 (fuzz7/selfhost): escritura binaria — paridad con la VM
   (__escribir_archivo_bin): bytes 0..=255 válidos; el resto se omite. */
static Val _file_write_bin_v(Val p, Val a) {
  const char* s = (p.t == T_STR && p.s) ? p.s : "";
  FILE* f = fopen(s, "wb");
  if (!f) return _res(_v_str("No se pudo escribir archivo"), 0);
  if (a.t == T_ARR) {
    for (int i = 0; i < a.argc; i++) {
      Val b = a.items[i];
      if (b.t != T_INT || b.i < 0 || b.i > 255) continue;
      unsigned char byte = (unsigned char)b.i;
      if (fwrite(&byte, 1, 1, f) != 1) {
        fclose(f);
        return _res(_v_str("No se pudo escribir archivo"), 0);
      }
    }
  }
  fclose(f);
  return _res(_v_bool(1), 1);
}


static Val _set_new(void) { return _arrn(NULL, 0); }
static Val _set_add(Val s, Val x) {
  for (int i = 0; i < s.argc; i++) if (_eq(s.items[i], x)) return s;
  return _arr_push(s, x);
}
static Val _set_has(Val s, Val x) {
  for (int i = 0; i < s.argc; i++) if (_eq(s.items[i], x)) return _v_bool(1);
  return _v_bool(0);
}
static Val _set_union(Val a, Val b) {
  Val r = _arrn(NULL, 0);
  for (int i = 0; i < a.argc; i++) r = _set_add(r, a.items[i]);
  for (int i = 0; i < b.argc; i++) r = _set_add(r, b.items[i]);
  return r;
}
static Val _set_inter(Val a, Val b) {
  Val r = _arrn(NULL, 0);
  for (int i = 0; i < a.argc; i++) if (_set_has(b, a.items[i]).i) r = _set_add(r, a.items[i]);
  return r;
}
static Val _set_diff(Val a, Val b) {
  Val r = _arrn(NULL, 0);
  for (int i = 0; i < a.argc; i++) if (!_set_has(b, a.items[i]).i) r = _set_add(r, a.items[i]);
  return r;
}

static Val _bytes_arr(Val* xs, int n) { return _arrn(xs, n); }
static Val _push_front(Val a, Val x) {
  Val* ns = (Val*)malloc(sizeof(Val) * (a.argc + 1));
  ns[0] = x;
  for (int i = 0; i < a.argc; i++) ns[i + 1] = a.items[i];
  a.argc++;
  /* v3.130.6 (deuda paridad t13): SIN cap actualizado, el siguiente
     _dcp reservaba `cap` (< argc) y escribía argc items → corrupción
     de heap ("malloc(): invalid size") en push_front sobre listas
     existentes. cap = argc (el buffer recién malloc'ado es exacto). */
  a.cap = a.argc;
  a.items = ns;
  return a;
}
static Val _pop_front(Val a) {
  if (a.argc == 0) return _v_void();
  Val r = a.items[0];
  a.argc--;
  a.items = a.items + 1;
  return r;
}
static Val _pop_back(Val a) {
  if (a.argc == 0) return _v_void();
  return a.items[a.argc - 1];
}

static int _hc_cmp(const void* pa, const void* pb) {
  Val a = *(Val*)pa, b = *(Val*)pb;
  double an = (a.t == T_FLT) ? a.f : (double)a.i;
  double bn = (b.t == T_FLT) ? b.f : (double)b.i;
  if (an < bn) return 1;
  if (an > bn) return -1;
  return 0;
}
static Val _heap_agregar(Val h, Val x) {
  Val nv = _arr_push(h, x);
  if (nv.argc > 1) qsort(nv.items, nv.argc, sizeof(Val), _hc_cmp);
  return nv;
}

/* ── Motor regex PROPIO por backtracking (v3.3.7) ─────────────────────
   Puerto fiel de crates/lumen-vm/src/min_regex.rs: misma sintaxis soportada
   (^ $ . \d \D \w \W \s \S [a-z] clases con negación, * + ?, grupos (),
   alternancia |), misma semántica greedy/backtracking — paridad exacta
   VM↔nativo en TODAS las plataformas (elimina POSIX regex y stubs). */
enum { R_LIT, R_ANY, R_DIG, R_NDIG, R_WRD, R_NWRD, R_SPC, R_NSPC,
       R_CLASS, R_QUANT, R_START, R_END, R_CAP, R_ALT, R_LOOK, R_NLOOK };
typedef struct RPc RPc;
struct RPc {
  int t; char lit; int neg;
  char ccls[128]; int nccls;
  struct { char lo, hi; } crng[32]; int nrng;
  RPc *inner; int qmin, qmax;      /* qmax < 0 = ilimitado */
  RPc **seq; int nseq;             /* secuencia (raíz / captura) */
  int idx;
  RPc ***alts; int *alts_n; int nalts;
};
static RPc *_rp(int t) {
  RPc *p = (RPc*)calloc(1, sizeof(RPc));
  p->t = t; p->qmax = -1;
  return p;
}

static int _rp_groups = 0;
static RPc **_rp_seq(const char *s, int *i, int *out_n);
static RPc *_rp_alt(const char *s, int *i);

static RPc *_rp_piece(const char *s, int *i) {
  char c = s[*i];
  (*i)++;
  if (c == '^') return _rp(R_START);
  if (c == '$') return _rp(R_END);
  if (c == '.') return _rp(R_ANY);
  if (c == '\\') {
    if (!s[*i]) return NULL;
    char e = s[*i]; (*i)++;
    switch (e) {
      case 'd': return _rp(R_DIG);  case 'D': return _rp(R_NDIG);
      case 'w': return _rp(R_WRD);  case 'W': return _rp(R_NWRD);
      case 's': return _rp(R_SPC);  case 'S': return _rp(R_NSPC);
      default: { RPc *p = _rp(R_LIT); p->lit = e; return p; }
    }
  }
  if (c == '[') {
    RPc *p = _rp(R_CLASS);
    if (s[*i] == '^') { p->neg = 1; (*i)++; }
    while (s[*i] && s[*i] != ']') {
      if (s[*i+1] == '-' && s[*i+2] && s[*i+2] != ']' &&
          p->nrng < 32) {
        p->crng[p->nrng].lo = s[*i];
        p->crng[p->nrng].hi = s[*i+2];
        p->nrng++; (*i) += 3;
      } else if (p->nccls < 128) {
        p->ccls[p->nccls++] = s[*i]; (*i)++;
      } else (*i)++;
    }
    if (s[*i]) (*i)++; /* ']' */
    return p;
  }
  if (c == '(') {
    /* v3.4.6: lookaheads (?=...) y (?!...) - cero ancho */
    if (s[*i] == '?' && s[*i + 1] == '=') {
      (*i) += 2;
      RPc *lk = _rp(R_LOOK);
      lk->seq = (RPc**)_rp_seq(s, i, &lk->nseq);
      if (s[*i] != ')') return NULL;
      (*i)++;
      return lk;
    }
    if (s[*i] == '?' && s[*i + 1] == '!') {
      (*i) += 2;
      RPc *lk = _rp(R_NLOOK);
      lk->seq = (RPc**)_rp_seq(s, i, &lk->nseq);
      if (s[*i] != ')') return NULL;
      (*i)++;
      return lk;
    }
    RPc *cap = _rp(R_CAP);
    /* v3.4.4: `(?:...)` no capturante — idx=0 no graba en el matcher */
    if (s[*i] == '?' && s[*i + 1] == ':') { (*i) += 2; cap->idx = 0; }
    else cap->idx = ++_rp_groups;
    cap->seq = (RPc**)_rp_seq(s, i, &cap->nseq);
    if (s[*i] != ')') return NULL;
    (*i)++;
    return cap;
  }
  if (c == ')' || c == '|') return NULL;
  { RPc *p = _rp(R_LIT); p->lit = c; return p; }
}

/* Parsea una secuencia hasta '|' o ')' (o fin); devuelve NULL en error */
static RPc **_rp_seq(const char *s, int *i, int *out_n) {
  RPc **items = (RPc**)malloc(sizeof(RPc*) * strlen(s));
  int n = 0;
  while (s[*i] && s[*i] != '|' && s[*i] != ')') {
    RPc *p = _rp_piece(s, i);
    if (!p) { return NULL; }
    if (s[*i] == '*' || s[*i] == '+' || s[*i] == '?') {
      RPc *q = _rp(R_QUANT);
      q->inner = p;
      if (s[*i] == '*') { q->qmin = 0; q->qmax = -1; }
      else if (s[*i] == '+') { q->qmin = 1; q->qmax = -1; }
      else { q->qmin = 0; q->qmax = 1; }
      (*i)++;
      items[n++] = q;
      continue;
    }
    /* v3.4.2: acotador {m}, {m,}, {m,n}; malformado → '{' queda literal */
    if (s[*i] == '{') {
      int save = *i, mn = 0, has_m = 0, mx = -1;
      (*i)++;
      while (s[*i] >= '0' && s[*i] <= '9') { mn = mn * 10 + (s[*i] - '0'); has_m = 1; (*i)++; }
      if (has_m) {
        if (s[*i] == ',') {
          (*i)++;
          if (s[*i] >= '0' && s[*i] <= '9') {
            int v = 0;
            while (s[*i] >= '0' && s[*i] <= '9') { v = v * 10 + (s[*i] - '0'); (*i)++; }
            mx = v;
          } else mx = -1; /* {m,} = ilimitado */
        } else mx = mn;   /* {m} exacto */
        if (s[*i] == '}') {
          (*i)++;
          RPc *q = _rp(R_QUANT);
          q->inner = p; q->qmin = mn; q->qmax = mx < 0 ? -1 : mx;
          items[n++] = q;
          continue;
        }
      }
      *i = save; /* no válido → pieza normal y '{' literal después */
    }
    items[n++] = p;
  }
  *out_n = n;
  return items;
}

static RPc *_rp_alt(const char *s, int *i) {
  int cap = 4, n = 0;
  RPc ***alts = (RPc***)malloc(sizeof(RPc**) * cap);
  int *ns = (int*)malloc(sizeof(int) * cap);
  for (;;) {
    int sn = 0;
    RPc **seq = _rp_seq(s, i, &sn);
    if (!seq) return NULL;
    if (n == cap) { cap *= 2; alts = realloc(alts, sizeof(RPc**)*cap); ns = realloc(ns, sizeof(int)*cap); }
    alts[n] = seq; ns[n] = sn; n++;
    if (s[*i] == '|') { (*i)++; continue; }
    break;
  }
  if (n == 1) {
    RPc *root = _rp(R_CAP); root->idx = 0; root->seq = alts[0]; root->nseq = ns[0];
    return root;
  }
  /* Raíz con alternancia: envolver el ALT en un CAP raíz para que
     root->seq/nseq siempre sean válidos en los escaneos */
  RPc *alt = _rp(R_ALT);
  alt->alts = alts; alt->alts_n = ns; alt->nalts = n;
  RPc *wrap = _rp(R_CAP);
  wrap->idx = 0;
  wrap->seq = (RPc**)malloc(sizeof(RPc*));
  wrap->seq[0] = alt; wrap->nseq = 1;
  return wrap;
}

static int _risdig(char c){ return c>='0'&&c<='9'; }
static int _riswrd(char c){ return _risdig(c)||(c>='a'&&c<='z')||(c>='A'&&c<='Z')||c=='_'; }
static int _risspc(char c){ return c==' '||c=='\t'||c=='\n'||c=='\r'||c=='\f'||c=='\v'; }

static struct { int st, en; } _rcaps[16];
static int _rcaps_on = 0;
/* Backtracking: devuelve posición final o -1 (espejo de try_match_cap) */
static int _rtry(RPc **seq, int n, const char *cs, int cl, int ci, int pi) {
  while (pi < n) {
    RPc *p = seq[pi];
    switch (p->t) {
      case R_START: if (ci != 0) return -1; pi++; break;
      case R_END:   if (ci != cl) return -1; pi++; break;
      case R_ANY:   if (ci >= cl || cs[ci] == '\n') return -1; ci++; pi++; break;
      case R_LIT:   if (ci >= cl || cs[ci] != p->lit) return -1; ci++; pi++; break;
      case R_DIG:   if (ci >= cl || !_risdig(cs[ci])) return -1; ci++; pi++; break;
      case R_NDIG:  if (ci >= cl ||  _risdig(cs[ci])) return -1; ci++; pi++; break;
      case R_WRD:   if (ci >= cl || !_riswrd(cs[ci])) return -1; ci++; pi++; break;
      case R_NWRD:  if (ci >= cl ||  _riswrd(cs[ci])) return -1; ci++; pi++; break;
      case R_SPC:   if (ci >= cl || !_risspc(cs[ci])) return -1; ci++; pi++; break;
      case R_NSPC:  if (ci >= cl ||  _risspc(cs[ci])) return -1; ci++; pi++; break;
      case R_CLASS: {
        if (ci >= cl) return -1;
        char ch = cs[ci];
        int m = 0;
        for (int k = 0; k < p->nccls; k++) if (p->ccls[k] == ch) m = 1;
        for (int k = 0; k < p->nrng; k++)
          if (ch >= p->crng[k].lo && ch <= p->crng[k].hi) m = 1;
        if (p->neg) m = !m;
        if (!m) return -1;
        ci++; pi++; break;
      }
      case R_QUANT: {
        int count = 0;
        while (p->qmax < 0 || count < p->qmax) {
          int e = _rtry(&p->inner, 1, cs, cl, ci, 0);
          if (e < 0) break;
          ci = e; count++;
        }
        if (count < p->qmin) return -1;
        { int e = _rtry(seq, n, cs, cl, ci, pi + 1);
          if (e >= 0) return e; }
        return -1;
      }
      case R_CAP: {
        int e = _rtry(p->seq, p->nseq, cs, cl, ci, 0);
        if (e < 0) return -1;
        if (_rcaps_on && p->idx > 0 && p->idx < 16) { _rcaps[p->idx].st = ci; _rcaps[p->idx].en = e; }
        ci = e; pi++; break;
      }
      case R_LOOK: {
        int e = _rtry(p->seq, p->nseq, cs, cl, ci, 0);
        if (e < 0) return -1;
        pi++; break; /* cero ancho: no consume */
      }
      case R_NLOOK: {
        int e = _rtry(p->seq, p->nseq, cs, cl, ci, 0);
        if (e >= 0) return -1;
        pi++; break; /* cero ancho: no consume */
      }
      case R_ALT: {
        for (int k = 0; k < p->nalts; k++) {
          int e = _rtry(p->alts[k], p->alts_n[k], cs, cl, ci, 0);
          if (e >= 0) { ci = e; break; }
          if (k == p->nalts - 1) return -1;
        }
        pi++; break;
      }
      default: return -1;
    }
  }
  return ci;
}


typedef struct { RPc *root; int anchored; int ngroups; } RegexC;

static RegexC _regex_compile(const char *pat) {
  RegexC r; r.root = NULL; r.anchored = 0;
  int i = 0;
  _rp_groups = 0;
  RPc *root = _rp_alt(pat, &i);
  if (!root || pat[i]) return r;
  r.root = root;
  r.ngroups = _rp_groups;
  if (root->nseq > 0 && root->seq[0]->t == R_START) r.anchored = 1;
  return r;
}

/* ¿La raíz casa empezando en pos? Devuelve fin o -1 */
static int _rtry_root(RegexC *r, const char *cs, int cl, int pos) {
  return _rtry(r->root->seq, r->root->nseq, cs, cl, pos, 0);
}

static int _regex_m(const char* pat, const char* s);

/* Coincidencia con paridad de errores del VM: patrón malformado devuelve
   Error(texto) en vez de false silencioso (v3.4.3) */
static Val _regex_m_val(const char* pat, const char* s) {
  RegexC r = _regex_compile(pat);
  if (!r.root) {
    char msg[128];
    snprintf(msg, sizeof msg,
      "error(regex parse error:\n    %s\n     ^\nerror: unclosed counted repetition)", pat);
    Val* it = (Val*)malloc(sizeof(Val));
    it[0] = _v_str(msg);
    return (Val){ .t = T_ERR, .argc = 1, .items = it };
  }
  int cl = (int)strlen(s);
  int found = 0;
  if (r.anchored) found = _rtry_root(&r, s, cl, 0) >= 0;
  else { for (int i = 0; i <= cl && !found; i++) found = _rtry_root(&r, s, cl, i) >= 0; }
  return _v_bool(found);
}

static int _regex_m(const char* pat, const char* s) {
  RegexC r = _regex_compile(pat);
  if (!r.root) return 0;
  int cl = (int)strlen(s);
  if (r.anchored) return _rtry_root(&r, s, cl, 0) >= 0;
  for (int i = 0; i <= cl; i++)
    if (_rtry_root(&r, s, cl, i) >= 0) return 1;
  return 0;
}

/* Capturas: devuelve T_ARR de T_STR ([0]=match completo, [1..]=grupos) o vacío */
static Val _regex_caps(const char* pat, const char* s) {
  Val empty = { .t = T_ARR, .argc = 0, .items = (Val*)malloc(sizeof(Val)) };
  RegexC r = _regex_compile(pat);
  if (!r.root) return empty;
  int cl = (int)strlen(s);
  for (int pos = 0; pos <= cl; pos++) {
    memset(_rcaps, 0, sizeof(_rcaps));
    _rcaps_on = 1;
    int end = _rtry(r.root->seq, r.root->nseq, s, cl, pos, 0);
    _rcaps_on = 0;
    if (end >= 0 && r.root->idx >= 0 && r.root->idx < 16) {
      _rcaps[0].st = pos; _rcaps[0].en = end;
      int n = r.ngroups + 1;
      Val* arr = (Val*)malloc(sizeof(Val) * (n > 0 ? n : 1));
      for (int k = 0; k < n; k++) {
        int a = _rcaps[k].st, b = _rcaps[k].en;
        if (b > a && b <= cl) {
          char* m = (char*)malloc((size_t)(b - a) + 1);
          memcpy(m, s + a, (size_t)(b - a)); m[b - a] = 0;
          arr[k] = _v_str(m);
        } else arr[k] = _v_str("");
      }
      return (Val){ .t = T_ARR, .argc = n, .items = arr };
    }
  }
  return empty;
}
static char* _regex_rep(const char* pat, const char* s, const char* rep) {
  RegexC r = _regex_compile(pat);
  size_t cap = strlen(s) * 4 + strlen(rep) * 8 + 64;
  char* out = (char*)malloc(cap);
  size_t oi = 0;
  if (!r.root) { strcpy(out, s); return out; }
  int cl = (int)strlen(s);
  int pos = 0;
  while (pos < cl) {
    _rcaps_on = 1;
    memset(_rcaps, 0, sizeof(_rcaps));
    int end = _rtry_root(&r, s, cl, pos);
    if (end >= 0) {
      /* $0 = match completo: la raíz CAP no pasa por R_CAP en _rtry */
      _rcaps[0].st = pos; _rcaps[0].en = end;
      /* v3.4.0: expansión de $N y ${N} sobre las capturas */
      const char* rp = rep;
      while (*rp) {
        if (rp[0] == '$' && rp[1] == '{') {
          const char* close = strchr(rp + 2, '}');
          if (close) {
            char num[8]; size_t nl = (size_t)(close - (rp + 2));
            if (nl < sizeof num) { memcpy(num, rp + 2, nl); num[nl] = 0; }
            else num[0] = 0;
            int n = atoi(num);
            if (n >= 0 && n < 16 && r.ngroups >= n && _rcaps[n].en > _rcaps[n].st) {
              int a = _rcaps[n].st, b = _rcaps[n].en;
              while (oi + (size_t)(b - a) + 1 > cap) { cap *= 2; out = (char*)realloc(out, cap); }
              memcpy(out + oi, s + a, (size_t)(b - a)); oi += (size_t)(b - a);
            }
            rp = close + 1;
            continue;
          }
        } else if (rp[0] == '$' && rp[1] >= '0' && rp[1] <= '9') {
          int n = rp[1] - '0';
          if (n < 16 && r.ngroups >= n && _rcaps[n].en > _rcaps[n].st) {
            int a = _rcaps[n].st, b = _rcaps[n].en;
            while (oi + (size_t)(b - a) + 1 > cap) { cap *= 2; out = (char*)realloc(out, cap); }
            memcpy(out + oi, s + a, (size_t)(b - a)); oi += (size_t)(b - a);
          }
          rp += 2;
          continue;
        }
        if (oi + 2 > cap) { cap *= 2; out = (char*)realloc(out, cap); }
        out[oi++] = *rp++;
      }
      pos = end > pos ? end : pos + 1; /* evita bucle en match vacío */
      _rcaps_on = 0;
    } else {
      _rcaps_on = 0;
      if (oi + 2 > cap) { cap *= 2; out = (char*)realloc(out, cap); }
      out[oi++] = s[pos];
      pos++;
    }
  }
  out[oi] = 0;
  return out;
}

static const uint32_t _dec_tab[][3] = {
  {0x00C0,0x41,0x300},{0x00C1,0x41,0x301},{0x00C2,0x41,0x302},{0x00C3,0x41,0x303},{0x00C4,0x41,0x308},{0x00C5,0x41,0x30A},
  {0x00C7,0x43,0x327},{0x00C8,0x45,0x300},{0x00C9,0x45,0x301},{0x00CA,0x45,0x302},{0x00CB,0x45,0x308},
  {0x00CC,0x49,0x300},{0x00CD,0x49,0x301},{0x00CE,0x49,0x302},{0x00CF,0x49,0x308},
  {0x00D1,0x4E,0x303},{0x00D2,0x4F,0x300},{0x00D3,0x4F,0x301},{0x00D4,0x4F,0x302},{0x00D5,0x4F,0x303},{0x00D6,0x4F,0x308},
  {0x00D9,0x55,0x300},{0x00DA,0x55,0x301},{0x00DB,0x55,0x302},{0x00DC,0x55,0x308},
  {0x00DD,0x59,0x301},{0x00E0,0x61,0x300},{0x00E1,0x61,0x301},{0x00E2,0x61,0x302},{0x00E3,0x61,0x303},{0x00E4,0x61,0x308},{0x00E5,0x61,0x30A},
  {0x00E7,0x63,0x327},{0x00E8,0x65,0x300},{0x00E9,0x65,0x301},{0x00EA,0x65,0x302},{0x00EB,0x65,0x308},
  {0x00EC,0x69,0x300},{0x00ED,0x69,0x301},{0x00EE,0x69,0x302},{0x00EF,0x69,0x308},
  {0x00F1,0x6E,0x303},{0x00F2,0x6F,0x300},{0x00F3,0x6F,0x301},{0x00F4,0x6F,0x302},{0x00F5,0x6F,0x303},{0x00F6,0x6F,0x308},
  {0x00F9,0x75,0x300},{0x00FA,0x75,0x301},{0x00FB,0x75,0x302},{0x00FC,0x75,0x308},
  {0x00FD,0x79,0x301},{0x00FF,0x79,0x308}
};
static int _u8d(const unsigned char* s, size_t* i, uint32_t* cp) {
  unsigned char c = s[*i];
  if (c < 0x80) { *cp = c; (*i)++; return 1; }
  if ((c >> 5) == 0x6 && (s[*i + 1] & 0xC0) == 0x80 && s[*i + 1] != 0) { *cp = ((c & 0x1F) << 6) | (s[*i + 1] & 0x3F); (*i) += 2; return 1; }
  if ((c >> 4) == 0xE && (s[*i + 1] & 0xC0) == 0x80 && (s[*i + 2] & 0xC0) == 0x80 && s[*i + 1] != 0 && s[*i + 2] != 0) { *cp = ((c & 0x0F) << 12) | ((s[*i + 1] & 0x3F) << 6) | (s[*i + 2] & 0x3F); (*i) += 3; return 1; }
  *cp = c; (*i)++;
  return 1;
}
static size_t _u8e(uint32_t cp, unsigned char* b) {
  if (cp < 0x80) { b[0] = (unsigned char)cp; return 1; }
  if (cp < 0x800) { b[0] = 0xC0 | (cp >> 6); b[1] = 0x80 | (cp & 0x3F); return 2; }
  b[0] = 0xE0 | (cp >> 12); b[1] = 0x80 | ((cp >> 6) & 0x3F); b[2] = 0x80 | (cp & 0x3F); return 3;
}
static char* _norm(const char* s, const char* form) {
  uint32_t cps[256];
  size_t nc = 0, i = 0;
  while (s[i] && nc < 256) { uint32_t cp; _u8d((const unsigned char*)s, &i, &cp); cps[nc++] = cp; }
  int compose = 1;
  if (form && !strcmp(form, "NFD")) compose = 0;
  if (form && !strcmp(form, "NFKD")) compose = 0;
  uint32_t out[512];
  size_t no = 0;
  for (size_t k = 0; k < nc; k++) {
    uint32_t cp = cps[k];
    if (compose && no > 0 && cp >= 0x300 && cp <= 0x30F) {
      int found = 0;
      for (size_t t = 0; t < sizeof(_dec_tab) / sizeof(_dec_tab[0]); t++) {
        if (_dec_tab[t][1] == out[no - 1] && _dec_tab[t][2] == cp) { out[no - 1] = _dec_tab[t][0]; found = 1; break; }
      }
      if (found) continue;
    }
    if (!compose) {
      int found = 0;
      for (size_t t = 0; t < sizeof(_dec_tab) / sizeof(_dec_tab[0]); t++) {
        if (_dec_tab[t][0] == cp) { out[no++] = _dec_tab[t][1]; out[no++] = _dec_tab[t][2]; found = 1; break; }
      }
      if (found) continue;
    }
    out[no++] = cp;
  }
  unsigned char tmp[8];
  size_t total = no * 4 + 1;
  char* r = (char*)malloc(total);
  size_t ri = 0;
  for (size_t k = 0; k < no; k++) {
    size_t n = _u8e(out[k], tmp);
    memcpy(r + ri, tmp, n); ri += n;
  }
  r[ri] = 0;
  return r;
}

static char* _pad_str(const char* s, int64_t len, const char* ch, int start) {
  /* v3.5.12: ancho en CODEPOINTS (paridad VM); el relleno es ASCII (1 byte). */
  int64_t slb = (int64_t)strlen(s);
  int64_t sl = (int64_t)_utf8_len(s);
  int64_t need = len > sl ? len - sl : 0;
  char* m = (char*)malloc((size_t)(slb + need + 1));
  char c = ch && ch[0] ? ch[0] : ' ';
  if (start) {
    for (int64_t k = 0; k < need; k++) m[k] = c;
    memcpy(m + need, s, (size_t)slb + 1);
  } else {
    memcpy(m, s, (size_t)slb);
    for (int64_t k = 0; k < need; k++) m[slb + k] = c;
    m[slb + need] = 0;
  }
  return m;
}
static Val _utf8_bytes(const char* s) {
  size_t n = strlen(s);
  Val* xs = (Val*)malloc(sizeof(Val) * (n > 0 ? n : 1));
  for (size_t i = 0; i < n; i++) xs[i] = _v_int((unsigned char)s[i]);
  Val v = _arrn(xs, (int)n);
  free(xs);
  return v;
}
static const char* _tipo_de_b(Val v) {
  switch (v.t) {
    case T_INT: return "entero";
    case T_FLT: return "decimal";
    case T_BOL: return "booleano";
    case T_STR: return "texto";
    case T_ARR: return "lista";
    case T_MAP: return "diccionario";
    case T_VOD: return "nulo";
    case T_FRE: return "funcion";
    case T_STT: return "estructura";
    case T_ENM: return "enumeracion";
    case T_TUP: return "tupla";
    case T_OK: return "exito";
    case T_ERR: return "error";
    default: return "opcion";
  }
}
/* ── v3.5.12: utilerías UTF-8 (paridad VM: largo/índice/case por codepoint) ── */
static int _utf8_decode(const unsigned char* p, unsigned* cp) {
  if (p[0] < 0x80) { *cp = p[0]; return 1; }
  if ((p[0] & 0xE0) == 0xC0) { *cp = ((unsigned)(p[0]&0x1F)<<6) | (p[1]&0x3F); return 2; }
  if ((p[0] & 0xF0) == 0xE0) { *cp = ((unsigned)(p[0]&0x0F)<<12) | ((unsigned)(p[1]&0x3F)<<6) | (p[2]&0x3F); return 3; }
  if ((p[0] & 0xF8) == 0xF0) { *cp = ((unsigned)(p[0]&0x07)<<18) | ((unsigned)(p[1]&0x3F)<<12) | ((unsigned)(p[2]&0x3F)<<6) | (p[3]&0x3F); return 4; }
  *cp = p[0]; return 1;
}
static int _utf8_encode(unsigned cp, char* out) {
  if (cp < 0x80) { out[0] = (char)cp; return 1; }
  if (cp < 0x800) { out[0] = (char)(0xC0|(cp>>6)); out[1] = (char)(0x80|(cp&0x3F)); return 2; }
  if (cp < 0x10000) { out[0] = (char)(0xE0|(cp>>12)); out[1] = (char)(0x80|((cp>>6)&0x3F)); out[2] = (char)(0x80|(cp&0x3F)); return 3; }
  out[0] = (char)(0xF0|(cp>>18)); out[1] = (char)(0x80|((cp>>12)&0x3F)); out[2] = (char)(0x80|((cp>>6)&0x3F)); out[3] = (char)(0x80|(cp&0x3F)); return 4;
}
static size_t _utf8_len(const char* s) {
  size_t n = 0; const unsigned char* p = (const unsigned char*)s;
  while (*p) { unsigned cp; int L = _utf8_decode(p, &cp); p += L; n++; }
  return n;
}
/* Mapa de caso 1:1 (ASCII + Latin-1 + especiales comunes). Coincide con
   char::to_uppercase de Rust para estos rangos; el resto queda igual. */
static unsigned _cp_upper(unsigned cp) {
  if (cp >= 'a' && cp <= 'z') return cp - 32;
  if (cp >= 0x00E0 && cp <= 0x00F6) return cp - 0x20;
  if (cp >= 0x00F8 && cp <= 0x00FE) return cp - 0x20;
  if (cp == 0x00FF) return 0x0178;
  if (cp == 0x00B5) return 0x039C;
  return cp;
}
static unsigned _cp_lower(unsigned cp) {
  if (cp >= 'A' && cp <= 'Z') return cp + 32;
  if (cp >= 0x00C0 && cp <= 0x00D6) return cp + 0x20;
  if (cp >= 0x00D8 && cp <= 0x00DE) return cp + 0x20;
  if (cp == 0x0178) return 0x00FF;
  return cp;
}

static char* _case_str(const char* s, int up) {
  size_t blen = strlen(s);
  char* m = (char*)malloc(blen * 4 + 4);
  size_t o = 0; const unsigned char* p = (const unsigned char*)s;
  while (*p) {
    unsigned cp; int L = _utf8_decode(p, &cp); p += L;
    cp = up ? _cp_upper(cp) : _cp_lower(cp);
    o += _utf8_encode(cp, m + o);
  }
  m[o] = 0;
  return m;
}
/* ── v3.5.13: builtins matemáticos (paridad con la VM) ── */
static Val _m_abs(Val a) {
  a = _deref(a);
  if (a.t == T_INT) { int64_t i = a.i; return _v_int(i < 0 ? -i : i); }
  double d = _asf(a); if (d < 0) d = -d; return _v_flt(d);
}
static Val _m_sqrt(Val a) { return _v_flt(sqrt(_asf(_deref(a)))); }
static Val _m_floor(Val a) { return _v_int((int64_t)floor(_asf(_deref(a)))); }
static Val _m_ceil(Val a) { return _v_int((int64_t)ceil(_asf(_deref(a)))); }
static Val _m_round(Val a) { return _v_int((int64_t)round(_asf(_deref(a)))); }
static Val _m_pow(Val a, Val b) {
  a = _deref(a); b = _deref(b);
  if (a.t == T_INT && b.t == T_INT && b.i >= 0) {
    int64_t r = 1; for (int64_t k = 0; k < b.i; k++) r *= a.i;
    return _v_int(r);
  }
  return _v_flt(pow(_asf(a), _asf(b)));
}
static Val _m_min(Val a, Val b) {
  a = _deref(a); b = _deref(b);
  if (a.t == T_INT && b.t == T_INT) return _v_int(a.i < b.i ? a.i : b.i);
  double x = _asf(a), y = _asf(b); return _v_flt(x < y ? x : y);
}
static Val _m_max(Val a, Val b) {
  a = _deref(a); b = _deref(b);
  if (a.t == T_INT && b.t == T_INT) return _v_int(a.i > b.i ? a.i : b.i);
  double x = _asf(a), y = _asf(b); return _v_flt(x > y ? x : y);
}
static Val _time_now(void) { return _v_int((int64_t)time(NULL)); }
static int64_t _time_parse(const char* s) {
  if (!s) return 0;
  char buf[64];
  snprintf(buf, sizeof buf, "%s", s);
  if (!strchr(buf, 'T')) { char* sp = strchr(buf, ' '); if (sp) *sp = 'T'; }
  size_t bl = strlen(buf);
  if (bl > 0 && buf[bl - 1] == 'Z') buf[bl - 1] = 0;
  int y = 0, mo = 0, d = 0, h = 0, mi = 0, se = 0;
  if (sscanf(buf, "%d-%d-%d", &y, &mo, &d) != 3) return 0;
  char* t = strchr(buf, 'T');
  if (t && sscanf(t + 1, "%d:%d:%d", &h, &mi, &se) != 3) return 0;
  struct tm tmv;
  memset(&tmv, 0, sizeof tmv);
  tmv.tm_year = y - 1900; tmv.tm_mon = mo - 1; tmv.tm_mday = d;
  tmv.tm_hour = h; tmv.tm_min = mi; tmv.tm_sec = se;
#if defined(_WIN32)
  return (int64_t)_mkgmtime(&tmv);
#else
  return (int64_t)timegm(&tmv);
#endif
}
static Val _str_split(const char* s, const char* delim) {
  if (!s) return _arrn(NULL, 0);
  if (!delim || !delim[0]) {
    size_t n = strlen(s);
    Val* xs = (Val*)malloc(sizeof(Val) * (n + 1));
    for (size_t i = 0; i < n; i++) {
      char c[2] = { s[i], 0 };
      xs[i] = _v_str(c);
    }
    Val v = _arrn(xs, n);
    free(xs);
    return v;
  }
  size_t dl = strlen(delim), n = 0;
  Val* xs = NULL;
  int cap = 0;
  const char* p = s;
  while (1) {
    const char* q = strstr(p, delim);
    if (n >= cap) { cap = cap ? cap * 2 : 8; xs = (Val*)realloc(xs, sizeof(Val) * cap); }
    if (q) {
      size_t ln = (size_t)(q - p);
      char* m = (char*)malloc(ln + 1);
      memcpy(m, p, ln); m[ln] = 0;
      xs[n++] = _v_str(m);
      p = q + dl;
    } else {
      xs[n++] = _v_str(p);
      break;
    }
  }
  Val v = _arrn(xs, n);
  free(xs);
  return v;
}
static char* _time_fmt(int64_t ts, const char* fmt) {
  time_t t = (time_t)ts;
  struct tm tmv;
#if defined(_WIN32)
  struct tm* tp = gmtime_s(&tmv, &t) == 0 ? &tmv : NULL;
#else
  struct tm* tp = gmtime_r(&t, &tmv);
#endif
  if (!tp) { char* b = (char*)malloc(32); snprintf(b, 32, "%lldT00:00:00Z", (long long)ts); return b; }
  char buf[128];
  if (fmt && fmt[0] && strcmp(fmt, "%Y-%m-%dT%H:%M:%SZ")) {
    strftime(buf, sizeof buf, fmt, tp);
  } else {
    strftime(buf, sizeof buf, "%Y-%m-%dT%H:%M:%SZ", tp);
  }
  char* m = (char*)malloc(strlen(buf) + 1);
  strcpy(m, buf);
  return m;
}
static Val _env_get(const char* k) {
  const char* v = getenv(k ? k : "");
  return _v_str(v ? v : "");
}
static Val _env_list(void) {
#if !defined(_WIN32) && !defined(__APPLE__)
  int n = 0;
  while (environ[n]) n++;
  Val* xs = (Val*)malloc(sizeof(Val) * (n > 0 ? n : 1));
  for (int i = 0; i < n; i++) xs[i] = _v_str(environ[i]);
  Val v = _arrn(xs, n);
  free(xs);
  return v;
#else
  (void)0;
  return _arrn(NULL, 0);
#endif
}
static Val _fs_list(const char* path) {
#if !defined(_WIN32) && !defined(__APPLE__)
  DIR* d = opendir(path);
  if (!d) return _v_void();
  Val* xs = NULL;
  int n = 0, cap = 0;
  struct dirent* e;
  while ((e = readdir(d)) != NULL) {
    if (!strcmp(e->d_name, ".") || !strcmp(e->d_name, "..")) continue;
    if (n >= cap) { cap = cap ? cap * 2 : 16; xs = (Val*)realloc(xs, sizeof(Val) * cap); }
    xs[n++] = _v_str(e->d_name);
  }
  closedir(d);
  Val v = _arrn(xs, n);
  free(xs);
  return v;
#else
  (void)path;
  return _v_void();
#endif
}
static char* _trim(const char* s) {
  const char* p = s;
  while (*p == ' ' || *p == '\t' || *p == '\n' || *p == '\r' || *p == '\v' || *p == '\f') p++;
  size_t n = strlen(p);
  while (n > 0 && (p[n-1] == ' ' || p[n-1] == '\t' || p[n-1] == '\n' || p[n-1] == '\r' || p[n-1] == '\v' || p[n-1] == '\f')) n--;
  char* m = (char*)malloc(n + 1);
  memcpy(m, p, n); m[n] = 0;
  return m;
}
static char* _sub(const char* s, int64_t st, int64_t en) {
  int64_t n = (int64_t)_utf8_len(s);
  if (st < 0) st = 0; if (st > n) st = n;
  if (en < 0) en = n; if (en > n) en = n;
  if (en < st) en = st;
  const unsigned char* p = (const unsigned char*)s;
  int64_t i = 0; size_t off = 0;
  while (*p && i < st) { unsigned cp; int L = _utf8_decode(p, &cp); p += L; off += L; i++; }
  size_t start_off = off;
  while (*p && i < en) { unsigned cp; int L = _utf8_decode(p, &cp); p += L; off += L; i++; }
  size_t len = off - start_off;
  char* m = (char*)malloc(len + 1);
  memcpy(m, s + start_off, len); m[len] = 0;
  return m;
}
static Val _to_chars(const char* s) {
  size_t n = _utf8_len(s);
  Val* xs = (Val*)malloc(sizeof(Val) * (n + 1));
  const unsigned char* p = (const unsigned char*)s;
  size_t i = 0;
  while (*p) { unsigned cp; int L = _utf8_decode(p, &cp); p += L; char buf[5]; int el = _utf8_encode(cp, buf); buf[el] = 0; xs[i++] = _v_str(buf); }
  Val v = _arrn(xs, n); free(xs);
  return v;
}
static Val _str_codes(const char* s) {
  size_t n = _utf8_len(s);
  Val* xs = (Val*)malloc(sizeof(Val) * (n + 1));
  const unsigned char* p = (const unsigned char*)s;
  size_t i = 0;
  while (*p) { unsigned cp; int L = _utf8_decode(p, &cp); p += L; xs[i++] = _v_int((int64_t)cp); }
  Val v = _arrn(xs, n); free(xs);
  return v;
}

/* v3.130.6 (deuda paridad t08): subcadena sobre lista de chars —
   clamps de la VM (st<0→0, en<0→n, ambos a [0,n]; join Display). */
static Val _str_subchars(Val cs, Val stv, Val env) {
  int64_t n = (cs.t == T_ARR) ? cs.argc : 0;
  int64_t a = (int64_t)_asf(stv);
  int64_t b = (int64_t)_asf(env);
  if (a < 0) a = 0;
  if (a > n) a = n;
  if (b < 0) b = n;
  if (b > n) b = n;
  if (b < a) b = a;
  size_t total = 1;
  for (int64_t i = a; i < b; i++) { char* p = _fmt(_arr_get(cs, i)); total += strlen(p); free(p); }
  char* out = (char*)malloc(total);
  if (!out) return _v_str("");
  out[0] = 0;
  for (int64_t i = a; i < b; i++) { char* p = _fmt(_arr_get(cs, i)); strcat(out, p); free(p); }
  return _v_str(out);
}
static char* _replace(const char* s, const char* from, const char* to) {
  if (!from || !from[0]) { char* m = (char*)malloc(strlen(s) + 1); strcpy(m, s); return m; }
  size_t fl = strlen(from), tl = strlen(to), n = strlen(s), cap = n + 1, ln = 0;
  char* out = (char*)malloc(cap);
  const char* p = s;
  for (;;) {
    const char* q = strstr(p, from);
    if (!q) {
      size_t rem = strlen(p);
      if (ln + rem + 1 > cap) { cap = ln + rem + 1; out = (char*)realloc(out, cap); }
      memcpy(out + ln, p, rem); ln += rem;
      break;
    }
    size_t pre = (size_t)(q - p);
    if (ln + pre + tl + 1 > cap) { cap = (ln + pre + tl + 1) * 2; out = (char*)realloc(out, cap); }
    memcpy(out + ln, p, pre); ln += pre;
    memcpy(out + ln, to, tl); ln += tl;
    p = q + fl;
  }
  out[ln] = 0;
  return out;
}
static Val _concat_list(Val list) {
  size_t cap = 64, ln = 0;
  char* out = (char*)malloc(cap);
  for (int i = 0; i < list.argc; i++) {
    const char* x = _fmt(list.items[i]);
    size_t xl = strlen(x);
    if (ln + xl + 1 > cap) { cap = (ln + xl + 1) * 2; out = (char*)realloc(out, cap); }
    memcpy(out + ln, x, xl); ln += xl;
  }
  out[ln] = 0;
  return _v_str(out);
}
static Val _buf_write(const char* path, const char* content) {
  FILE* f = fopen(path, "wb");
  if (!f) return _res(_v_str("no se pudo escribir"), 0);
  fwrite(content, 1, strlen(content), f);
  fclose(f);
  return _res(_v_bool(1), 1);
}

/* FFI minimo (system/getenv/putenv/getpid/memoria) */
static int64_t _ffi_ptr_alloc(size_t n) { return (int64_t)(intptr_t)malloc(n ? n : 1); }
static Val _ffi_call(Val h, const char* nm, Val args, const char* ret) {
  (void)h; (void)ret;
  if (!strcmp(nm, "system")) {
    if (args.argc > 0) return _v_int(system(args.items[args.argc - 1].s ? args.items[args.argc - 1].s : ""));
    return _v_int(0);
  }
#if defined(_WIN32)
  if (!strcmp(nm, "_getpid")) return _v_int((int64_t)_getpid());
#else
  if (!strcmp(nm, "_getpid")) return _v_int((int64_t)getpid());
#endif
  if (!strcmp(nm, "getenv")) {
    if (args.argc > 0) return _v_int((int64_t)(intptr_t)getenv(args.items[0].s ? args.items[0].s : ""));
    return _v_int(0);
  }
#if defined(_WIN32)
  if (!strcmp(nm, "_putenv")) {
    if (args.argc > 0) return _v_int(_putenv(args.items[0].s ? args.items[0].s : ""));
    return _v_int(0);
  }
#else
  if (!strcmp(nm, "_putenv")) {
    if (args.argc > 0) {
      /* putenv takes char* not const char*; macOS/Linux both need mutable string */
      char* env_str = args.items[0].s ? (char*)args.items[0].s : "";
      return _v_int(putenv(env_str));
    }
    return _v_int(0);
  }
#endif
  return _v_int(0);
}

/* corutinas (reanudables, un hilo por corutina, un solo hilo activo a la vez) */
static int _coro_seq = 0;
/* v3.130.6 (t20): staging de args de corutina — el creador (hilo
   principal) deja aquí los handles; _coro_thread los copia al TLS
   lw_thr_args antes del dispatch (paridad gv[] del backend C). */
static Val lw_coro_args[8];
static int lw_coro_argc;
static void _lw_coro_stage(Val* args, int argc) {
  lw_coro_argc = argc > 8 ? 8 : argc;
  if (lw_coro_argc < 0) lw_coro_argc = 0;
  for (int k = 0; k < lw_coro_argc; k++) lw_coro_args[k] = args[k];
}
static void _lw_coro_stage_tls(void); /* fwd — se define con lw_thr_args */
static Val _call_by_name_thread(const char* nm); /* fwd — tabla _lft/_ft_ */
static const char* _coro_names[256];
static char _coro_done[256];
static volatile int _coro_active = -1;
static Val _call_by_name(const char* nm);
#if defined(_WIN32)
static HANDLE _coro_ev_resume[256];
static HANDLE _coro_ev_cede[256];
static DWORD WINAPI _coro_thread(LPVOID p) {
  int i = (int)(intptr_t)p;
  for (;;) {
    WaitForSingleObject(_coro_ev_resume[i], INFINITE);
    ResetEvent(_coro_ev_resume[i]);
    if (_coro_done[i]) break;
    _coro_active = i;
    _lw_coro_stage_tls(); /* args estagiados → TLS de este hilo */
    /* v3.130.6 (t20): dispatch por _call_by_name_thread — los trampolines
       _ft_/__lumen_ft_ copian lw_thr_args a los slots estáticos de params.
       _call_by_name (sin staging) dejaba los params en 0 (gv[2]=0). */
    Val r = _call_by_name_thread(_coro_names[i]);
    if (_coro_active == i) { _coro_active = -1; _coro_done[i] = 1; }
    (void)r;
    SetEvent(_coro_ev_cede[i]);
  }
  return 0;
}
static Val _coro_create(const char* nm) {
  char buf[16];
  snprintf(buf, sizeof buf, "coro_%d", _coro_seq);
  if (_coro_seq < 256) {
    _coro_names[_coro_seq] = nm;
    _coro_done[_coro_seq] = 0;
    _coro_ev_resume[_coro_seq] = CreateEvent(NULL, TRUE, FALSE, NULL);
    _coro_ev_cede[_coro_seq] = CreateEvent(NULL, TRUE, FALSE, NULL);
    HANDLE h = CreateThread(NULL, 0, _coro_thread, (LPVOID)(intptr_t)_coro_seq, 0, NULL);
    if (h) CloseHandle(h);
    _coro_seq++;
  }
  return _v_str(buf);
}
static Val _coro_resume(const char* id) {
  for (int i = 0; i < _coro_seq; i++) {
    char cid[16];
    snprintf(cid, sizeof cid, "coro_%d", i);
    if (!strcmp(cid, id)) {
      if (_coro_done[i]) return _v_void();
      SetEvent(_coro_ev_resume[i]);
      WaitForSingleObject(_coro_ev_cede[i], INFINITE);
      ResetEvent(_coro_ev_cede[i]);
      return _v_void();
    }
  }
  return _v_void();
}
static Val _coro_cede(void) {
  if (_coro_active >= 0) {
    int i = _coro_active;
    _coro_active = -1;
    SetEvent(_coro_ev_cede[i]);
    WaitForSingleObject(_coro_ev_resume[i], INFINITE);
    ResetEvent(_coro_ev_resume[i]);
    _coro_active = i;
  }
  return _v_void();
}
#else
static pthread_t _coro_thr[256];
static pthread_mutex_t _coro_mx[256];
static pthread_cond_t _coro_cv_resume[256];
static pthread_cond_t _coro_cv_cede[256];
static volatile int _coro_want[256];
static volatile int _coro_yielded[256];
static void* _coro_thread(void* p) {
  int i = (int)(intptr_t)p;
  for (;;) {
    pthread_mutex_lock(&_coro_mx[i]);
    while (!_coro_want[i]) pthread_cond_wait(&_coro_cv_resume[i], &_coro_mx[i]);
    _coro_want[i] = 0;
    int done = _coro_done[i];
    pthread_mutex_unlock(&_coro_mx[i]);
    if (done) break;
    _coro_active = i;
    _lw_coro_stage_tls(); /* args estagiados → TLS de este hilo */
    /* v3.130.6 (t20): dispatch por _call_by_name_thread — los trampolines
       _ft_/__lumen_ft_ copian lw_thr_args a los slots estáticos de params.
       _call_by_name (sin staging) dejaba los params en 0 (gv[2]=0). */
    Val r = _call_by_name_thread(_coro_names[i]);
    if (_coro_active == i) { _coro_active = -1; _coro_done[i] = 1; }
    (void)r;
    pthread_mutex_lock(&_coro_mx[i]);
    _coro_yielded[i] = 1;
    pthread_cond_signal(&_coro_cv_cede[i]);
    pthread_mutex_unlock(&_coro_mx[i]);
  }
  return NULL;
}
static Val _coro_create(const char* nm) {
  char buf[16];
  snprintf(buf, sizeof buf, "coro_%d", _coro_seq);
  if (_coro_seq < 256) {
    _coro_names[_coro_seq] = nm;
    _coro_done[_coro_seq] = 0;
    _coro_want[_coro_seq] = 0;
    _coro_yielded[_coro_seq] = 0;
    pthread_mutex_init(&_coro_mx[_coro_seq], NULL);
    pthread_cond_init(&_coro_cv_resume[_coro_seq], NULL);
    pthread_cond_init(&_coro_cv_cede[_coro_seq], NULL);
    pthread_create(&_coro_thr[_coro_seq], NULL, _coro_thread, (void*)(intptr_t)_coro_seq);
    _coro_seq++;
  }
  return _v_str(buf);
}
static Val _coro_resume(const char* id) {
  for (int i = 0; i < _coro_seq; i++) {
    char cid[16];
    snprintf(cid, sizeof cid, "coro_%d", i);
    if (!strcmp(cid, id)) {
      if (_coro_done[i]) return _v_void();
      pthread_mutex_lock(&_coro_mx[i]);
      _coro_want[i] = 1;
      pthread_cond_signal(&_coro_cv_resume[i]);
      while (!_coro_yielded[i]) pthread_cond_wait(&_coro_cv_cede[i], &_coro_mx[i]);
      _coro_yielded[i] = 0;
      pthread_mutex_unlock(&_coro_mx[i]);
      return _v_void();
    }
  }
  return _v_void();
}
static Val _coro_cede(void) {
  if (_coro_active >= 0) {
    int i = _coro_active;
    _coro_active = -1;
    pthread_mutex_lock(&_coro_mx[i]);
    _coro_yielded[i] = 1;
    pthread_cond_signal(&_coro_cv_cede[i]);
    while (!_coro_want[i]) pthread_cond_wait(&_coro_cv_resume[i], &_coro_mx[i]);
    _coro_want[i] = 0;
    pthread_mutex_unlock(&_coro_mx[i]);
    _coro_active = i;
  }
  return _v_void();
}
#endif

/* SHA-256 */
#define ROTR32(x,n) (((x) >> (n)) | ((x) << (32 - (n))))
static const uint32_t _K256[64] = {
  0x428a2f98,0x71374491,0xb5c0fbcf,0xe9b5dba5,0x3956c25b,0x59f111f1,0x923f82a4,0xab1c5ed5,
  0xd807aa98,0x12835b01,0x243185be,0x550c7dc3,0x72be5d74,0x80deb1fe,0x9bdc06a7,0xc19bf174,
  0xe49b69c1,0xefbe4786,0x0fc19dc6,0x240ca1cc,0x2de92c6f,0x4a7484aa,0x5cb0a9dc,0x76f988da,
  0x983e5152,0xa831c66d,0xb00327c8,0xbf597fc7,0xc6e00bf3,0xd5a79147,0x06ca6351,0x14292967,
  0x27b70a85,0x2e1b2138,0x4d2c6dfc,0x53380d13,0x650a7354,0x766a0abb,0x81c2c92e,0x92722c85,
  0xa2bfe8a1,0xa81a664b,0xc24b8b70,0xc76c51a3,0xd192e819,0xd6990624,0xf40e3585,0x106aa070,
  0x19a4c116,0x1e376c08,0x2748774c,0x34b0bcb5,0x391c0cb3,0x4ed8aa4a,0x5b9cca4f,0x682e6ff3,
  0x748f82ee,0x78a5636f,0x84c87814,0x8cc70208,0x90befffa,0xa4506ceb,0xbef9a3f7,0xc67178f2
};
static void _sha256(const unsigned char* d, size_t n, unsigned char* out) {
  uint32_t h[8] = {0x6a09e667,0xbb67ae85,0x3c6ef372,0xa54ff53a,0x510e527f,0x9b05688c,0x1f83d9ab,0x5be0cd19};
  size_t ml = n + 1;
  while (ml % 64 != 56) ml++;
  ml += 8;
  unsigned char* m = (unsigned char*)calloc(ml, 1);
  memcpy(m, d, n);
  m[n] = 0x80;
  uint64_t bits = (uint64_t)n * 8;
  for (int i = 0; i < 8; i++) m[ml - 1 - i] = (unsigned char)(bits >> (8 * i));
  for (size_t off = 0; off < ml; off += 64) {
    uint32_t w[64];
    for (int i = 0; i < 16; i++) w[i] = ((uint32_t)m[off + 4 * i] << 24) | ((uint32_t)m[off + 4 * i + 1] << 16) | ((uint32_t)m[off + 4 * i + 2] << 8) | m[off + 4 * i + 3];
    for (int i = 16; i < 64; i++) {
      uint32_t s0 = ROTR32(w[i - 15], 7) ^ ROTR32(w[i - 15], 18) ^ (w[i - 15] >> 3);
      uint32_t s1 = ROTR32(w[i - 2], 17) ^ ROTR32(w[i - 2], 19) ^ (w[i - 2] >> 10);
      w[i] = w[i - 16] + s0 + w[i - 7] + s1;
    }
    uint32_t a = h[0], b = h[1], c = h[2], dd = h[3], e = h[4], f = h[5], g = h[6], hh = h[7];
    for (int i = 0; i < 64; i++) {
      uint32_t S1 = ROTR32(e, 6) ^ ROTR32(e, 11) ^ ROTR32(e, 25);
      uint32_t ch = (e & f) ^ (~e & g);
      uint32_t t1 = hh + S1 + ch + _K256[i] + w[i];
      uint32_t S0 = ROTR32(a, 2) ^ ROTR32(a, 13) ^ ROTR32(a, 22);
      uint32_t maj = (a & b) ^ (a & c) ^ (b & c);
      uint32_t t2 = S0 + maj;
      hh = g; g = f; f = e; e = dd + t1; dd = c; c = b; b = a; a = t1 + t2;
    }
    h[0] += a; h[1] += b; h[2] += c; h[3] += dd; h[4] += e; h[5] += f; h[6] += g; h[7] += hh;
  }
  free(m);
  for (int i = 0; i < 8; i++) {
    out[4 * i] = (unsigned char)(h[i] >> 24); out[4 * i + 1] = (unsigned char)(h[i] >> 16);
    out[4 * i + 2] = (unsigned char)(h[i] >> 8); out[4 * i + 3] = (unsigned char)h[i];
  }
}

/* SHA-512 */
#define ROTR64(x,n) (((x) >> (n)) | ((x) << (64 - (n))))
static const uint64_t _K512[80] = {
  0x428a2f98d728ae22ULL,0x7137449123ef65cdULL,0xb5c0fbcfec4d3b2fULL,0xe9b5dba58189dbbcULL,0x3956c25bf348b538ULL,0x59f111f1b605d019ULL,0x923f82a4af194f9bULL,0xab1c5ed5da6d8118ULL,
  0xd807aa98a3030242ULL,0x12835b0145706fbeULL,0x243185be4ee4b28cULL,0x550c7dc3d5ffb4e2ULL,0x72be5d74f27b896fULL,0x80deb1fe3b1696b1ULL,0x9bdc06a725c71235ULL,0xc19bf174cf692694ULL,
  0xe49b69c19ef14ad2ULL,0xefbe4786384f25e3ULL,0x0fc19dc68b8cd5b5ULL,0x240ca1cc77ac9c65ULL,0x2de92c6f592b0275ULL,0x4a7484aa6ea6e483ULL,0x5cb0a9dcbd41fbd4ULL,0x76f988da831153b5ULL,
  0x983e5152ee66dfabULL,0xa831c66d2db43210ULL,0xb00327c898fb213fULL,0xbf597fc7beef0ee4ULL,0xc6e00bf33da88fc2ULL,0xd5a79147930aa725ULL,0x06ca6351e003826fULL,0x142929670a0e6e70ULL,
  0x27b70a8546d22ffcULL,0x2e1b21385c26c926ULL,0x4d2c6dfc5ac42aedULL,0x53380d139d95b3dfULL,0x650a73548baf63deULL,0x766a0abb3c77b2a8ULL,0x81c2c92e47edaee6ULL,0x92722c851482353bULL,
  0xa2bfe8a14cf10364ULL,0xa81a664bbc423001ULL,0xc24b8b70d0f89791ULL,0xc76c51a30654be30ULL,0xd192e819d6ef5218ULL,0xd69906245565a910ULL,0xf40e35855771202aULL,0x106aa07032bbd1b8ULL,
  0x19a4c116b8d2d0c8ULL,0x1e376c085141ab53ULL,0x2748774cdf8eeb99ULL,0x34b0bcb5e19b48a8ULL,0x391c0cb3c5c95a63ULL,0x4ed8aa4ae3418acbULL,0x5b9cca4f7763e373ULL,0x682e6ff3d6b2b8a3ULL,
  0x748f82ee5defb2fcULL,0x78a5636f43172f60ULL,0x84c87814a1f0ab72ULL,0x8cc702081a6439ecULL,0x90befffa23631e28ULL,0xa4506cebde82bde9ULL,0xbef9a3f7b2c67915ULL,0xc67178f2e372532bULL,
  0xca273eceea26619cULL,0xd186b8c721c0c207ULL,0xeada7dd6cde0eb1eULL,0xf57d4f7fee6ed178ULL,0x06f067aa72176fbaULL,0x0a637dc5a2c898a6ULL,0x113f9804bef90daeULL,0x1b710b35131c471bULL,
  0x28db77f523047d84ULL,0x32caab7b40c72493ULL,0x3c9ebe0a15c9bebcULL,0x431d67c49c100d4cULL,0x4cc5d4becb3e42b6ULL,0x597f299cfc657e2aULL,0x5fcb6fab3ad6faecULL,0x6c44198c4a475817ULL
};
static void _sha512(const unsigned char* d, size_t n, unsigned char* out) {
  uint64_t h[8] = {0x6a09e667f3bcc908ULL,0xbb67ae8584caa73bULL,0x3c6ef372fe94f82bULL,0xa54ff53a5f1d36f1ULL,0x510e527fade682d1ULL,0x9b05688c2b3e6c1fULL,0x1f83d9abfb41bd6bULL,0x5be0cd19137e2179ULL};
  size_t ml = n + 1;
  while (ml % 128 != 112) ml++;
  ml += 16;
  unsigned char* m = (unsigned char*)calloc(ml, 1);
  memcpy(m, d, n);
  m[n] = 0x80;
  uint64_t bits = (uint64_t)n * 8;
  for (int i = 0; i < 8; i++) m[ml - 1 - i] = (unsigned char)(bits >> (8 * i));
  for (size_t off = 0; off < ml; off += 128) {
    uint64_t w[80];
    for (int i = 0; i < 16; i++) {
      w[i] = 0;
      for (int j = 0; j < 8; j++) w[i] = (w[i] << 8) | m[off + 8 * i + j];
    }
    for (int i = 16; i < 80; i++) {
      uint64_t s0 = ROTR64(w[i - 15], 1) ^ ROTR64(w[i - 15], 8) ^ (w[i - 15] >> 7);
      uint64_t s1 = ROTR64(w[i - 2], 19) ^ ROTR64(w[i - 2], 61) ^ (w[i - 2] >> 6);
      w[i] = w[i - 16] + s0 + w[i - 7] + s1;
    }
    uint64_t a = h[0], b = h[1], c = h[2], dd = h[3], e = h[4], f = h[5], g = h[6], hh = h[7];
    for (int i = 0; i < 80; i++) {
      uint64_t S1 = ROTR64(e, 14) ^ ROTR64(e, 18) ^ ROTR64(e, 41);
      uint64_t ch = (e & f) ^ (~e & g);
      uint64_t t1 = hh + S1 + ch + _K512[i] + w[i];
      uint64_t S0 = ROTR64(a, 28) ^ ROTR64(a, 34) ^ ROTR64(a, 39);
      uint64_t maj = (a & b) ^ (a & c) ^ (b & c);
      uint64_t t2 = S0 + maj;
      hh = g; g = f; f = e; e = dd + t1; dd = c; c = b; b = a; a = t1 + t2;
    }
    h[0] += a; h[1] += b; h[2] += c; h[3] += dd; h[4] += e; h[5] += f; h[6] += g; h[7] += hh;
  }
  free(m);
  for (int i = 0; i < 8; i++) {
    for (int j = 0; j < 8; j++) out[8 * i + j] = (unsigned char)(h[i] >> (56 - 8 * j));
  }
}
static char* _hash_hex(const char* s, int bits) {
  size_t n = strlen(s);
  unsigned char dig[64];
  if (bits == 256) _sha256((const unsigned char*)s, n, dig);
  else _sha512((const unsigned char*)s, n, dig);
  int dl = bits / 8;
  char* out = (char*)malloc((size_t)dl * 2 + 1);
  for (int i = 0; i < dl; i++) snprintf(out + i * 2, 3, "%02x", dig[i]);
  return out;
}

/* JSON minimo (objetos/arrays/strings/numeros/bools/null) */
static const char* _jp;
static void _js_skip(void) { while (*_jp == ' ' || *_jp == '\t' || *_jp == '\n' || *_jp == '\r') _jp++; }
static char* _js_str(void) {
  _jp++;
  size_t cap = 64, len = 0;
  char* b = (char*)malloc(cap);
  while (*_jp && *_jp != '"') {
    char c = *_jp;
    if (c == '\\') {
      _jp++;
      switch (*_jp) {
        case 'n': c = '\n'; break;
        case 't': c = '\t'; break;
        case 'r': c = '\r'; break;
        case 'b': c = '\b'; break;
        case 'f': c = '\f'; break;
        case '/': c = '/'; break;
        case '"': c = '"'; break;
        case '\\': c = '\\'; break;
        case 'u': {
          if (_jp[1] && _jp[2] && _jp[3] && _jp[4]) {
            uint32_t cp = (uint32_t)strtol(_jp + 1, NULL, 16);
            unsigned char u8[4];
            size_t nn = _u8e(cp, u8);
            if (len + nn + 1 > cap) { cap *= 2; b = (char*)realloc(b, cap); }
            memcpy(b + len, u8, nn); len += nn;
            _jp += 4;
          }
          c = 0;
          break;
        }
        default: c = *(_jp = _jp - 1); break;
      }
    }
    if (c) {
      if (len + 2 > cap) { cap *= 2; b = (char*)realloc(b, cap); }
      b[len++] = c;
    }
    _jp++;
  }
  if (*_jp == '"') _jp++;
  b[len] = 0;
  return b;
}
static Val _js_value(void);
static Val _js_value(void) {
  _js_skip();
  if (*_jp == '{') {
    _jp++;
    Val m = _map_new();
    while (1) {
      _js_skip();
      if (*_jp == '}') { _jp++; return m; }
      char* k = _js_str();
      _js_skip();
      if (*_jp == ':') _jp++;
      Val v = _js_value();
      m = _map_set(m, _v_str(k), v);
      _js_skip();
      if (*_jp == ',') { _jp++; continue; }
      if (*_jp == '}') { _jp++; return m; }
      return m;
    }
  }
  if (*_jp == '[') {
    _jp++;
    Val* xs = NULL;
    int n = 0, cap = 0;
    while (1) {
      _js_skip();
      if (*_jp == ']') { _jp++; break; }
      if (n >= cap) { cap = cap ? cap * 2 : 8; xs = (Val*)realloc(xs, sizeof(Val) * cap); }
      xs[n++] = _js_value();
      _js_skip();
      if (*_jp == ',') { _jp++; continue; }
      if (*_jp == ']') { _jp++; break; }
      break;
    }
    Val v = _arrn(xs, n);
    free(xs);
    return v;
  }
  if (*_jp == '"') return _v_str(_js_str());
  if (!strncmp(_jp, "true", 4)) { _jp += 4; return _v_bool(1); }
  if (!strncmp(_jp, "false", 5)) { _jp += 5; return _v_bool(0); }
  if (!strncmp(_jp, "null", 4)) { _jp += 4; return _v_void(); }
  char* end = NULL;
  double dv = strtod(_jp, &end);
  _jp = end;
  if (dv == (double)(int64_t)dv && fabs(dv) < 9e15) return _v_int((int64_t)dv);
  return _v_flt(dv);
}
static Val _json_parse(const char* s) { _jp = s; return _js_value(); }
static const char* _jesc(const char* s) { return s; }
static char* _json_text(Val v) {
  char* b = (char*)malloc(1024);
  size_t len = 0;
  switch (v.t) {
    case T_MAP: {
      int* idx = (int*)malloc(sizeof(int) * (v.argc > 0 ? v.argc : 1));
      for (int i = 0; i < v.argc; i++) idx[i] = i;
      for (int i = 0; i < v.argc; i++)
        for (int j = i + 1; j < v.argc; j++)
          if (v.items[idx[j] * 2].s && v.items[idx[i] * 2].s && strcmp(v.items[idx[j] * 2].s, v.items[idx[i] * 2].s) < 0) { int t2 = idx[i]; idx[i] = idx[j]; idx[j] = t2; }
      b[len++] = '{';
      for (int i = 0; i < v.argc; i++) {
        if (i > 0) b[len++] = ',';
        Val k = v.items[idx[i] * 2];
        b[len++] = '"';
        const char* ks = k.s ? k.s : "";
        memcpy(b + len, ks, strlen(ks)); len += strlen(ks);
        b[len++] = '"';
        b[len++] = ':';
        char* tv = _json_text(v.items[idx[i] * 2 + 1]);
        size_t tl = strlen(tv);
        if (len + tl + 16 > 1024) { size_t nc = len + tl + 32; char* nb = (char*)realloc(b, nc); b = nb; }
        memcpy(b + len, tv, tl); len += tl;
        free(tv);
      }
      b[len++] = '}';
      b[len] = 0;
      free(idx);
      break;
    }
    case T_ARR: {
      b[len++] = '[';
      for (int i = 0; i < v.argc; i++) {
        if (i > 0) b[len++] = ',';
        char* tv = _json_text(v.items[i]);
        size_t tl = strlen(tv);
        if (len + tl + 16 > 1024) { size_t nc = len + tl + 32; b = (char*)realloc(b, nc); }
        memcpy(b + len, tv, tl); len += tl;
        free(tv);
      }
      b[len++] = ']';
      b[len] = 0;
      break;
    }
    case T_STR: {
      b[len++] = '"';
      const char* s2 = v.s ? v.s : "";
      const char* p = s2;
      while (*p) {
        if (*p == '"' || *p == '\\') { b[len++] = '\\'; b[len++] = *p; }
        else b[len++] = *p;
        p++;
      }
      b[len++] = '"';
      b[len] = 0;
      break;
    }
    case T_INT:
      len = (size_t)snprintf(b, 1024, "%lld", (long long)v.i);
      break;
    case T_FLT: {
      char buf[64];
      if (v.f == (double)(int64_t)v.f && fabs(v.f) < 1e16) snprintf(buf, sizeof buf, "%lld", (long long)v.f);
      else snprintf(buf, sizeof buf, "%.17g", v.f);
      len = (size_t)snprintf(b, 1024, "%s", buf);
      break;
    }
    case T_BOL:
      len = (size_t)snprintf(b, 1024, "%s", v.i ? "true" : "false");
      break;
    default:
      len = (size_t)snprintf(b, 1024, "null");
      break;
  }
  (void)_jesc;
  return b;
}

/* ════════════════════════════════════════════════════════════════════
   Hilos reales (v3.5.10) — __hilo_lanzar / __hilo_esperar (+ __tarea_*).
   Cada hilo: pila thread-local (ST/SP TLS), llama _call_by_name con sus
   args pre-apilados y guarda el resultado en el registro lw_thr[].
   ════════════════════════════════════════════════════════════════════ */
static Val _call_by_name(const char* nm);
static Val _call_by_name_thread(const char* nm); /* tabla _lft (wrappers _ft_) */
static void _init(void);                          /* registro por hilo (TLS) */
static LW_TLS Val lw_thr_args[8];
static LW_TLS int lw_thr_argc;
/* v3.130.6 (t20): define de la fwd de la sección corutinas. */
static void _lw_coro_stage_tls(void) {
  lw_thr_argc = lw_coro_argc;
  for (int k = 0; k < lw_coro_argc; k++) lw_thr_args[k] = lw_coro_args[k];
}

typedef struct {
  const char* fn;
  Val args[8];
  int argc;
  Val result;
  volatile int done;
#ifdef _WIN32
  HANDLE th;
#else
  pthread_t th;
#endif
} LwThread;

static LwThread lw_thr[256];
static int lw_thr_n = 0;
#ifdef _WIN32
static CRITICAL_SECTION lw_thr_cs;
static volatile int lw_thr_cs_ok = 0;
static void lw_thr_lock_init(void) {
  if (!lw_thr_cs_ok) { InitializeCriticalSection(&lw_thr_cs); lw_thr_cs_ok = 1; }
}
#else
static pthread_mutex_t lw_thr_mu = PTHREAD_MUTEX_INITIALIZER;
#endif

static void* lw_thr_main(void* p) {
  LwThread* t = (LwThread*)p;
  SP = 0;            /* pila thread-local */
  _init();           /* registra nombres en las tablas TLS de este hilo */
  lw_thr_argc = t->argc;
  for (int k = 0; k < t->argc; k++) lw_thr_args[k] = t->args[k];
  /* El wrapper _ft_<fn> (generado) copia lw_thr_args a los slots de
     params (gv TLS) y llama a _f_<fn>. */
  t->result = _call_by_name_thread(t->fn);
  t->done = 1;
  return NULL;
}

#ifdef _WIN32
static DWORD WINAPI lw_thr_main_w(LPVOID p) { lw_thr_main(p); return 0; }
#endif

static int64_t _lw_thr_spawn(const char* fn, Val* args, int argc) {
#ifdef _WIN32
  lw_thr_lock_init();
  EnterCriticalSection(&lw_thr_cs);
#else
  pthread_mutex_lock(&lw_thr_mu);
#endif
  if (lw_thr_n >= 256) {
#ifdef _WIN32
    LeaveCriticalSection(&lw_thr_cs);
#else
    pthread_mutex_unlock(&lw_thr_mu);
#endif
    return -1;
  }
  int id = lw_thr_n++;
  LwThread* t = &lw_thr[id];
  t->fn = fn;
  t->argc = argc > 8 ? 8 : argc;
  for (int k = 0; k < t->argc; k++) t->args[k] = args[k];
  t->done = 0;
  /* v3.5.30: inicializar el resultado ANTES de lanzar — si CreateThread
     falla (o el hilo muere sin escribir), el join devuelve void en vez de
     memoria sin inicializar (carrera observada en Windows). */
  t->result = _v_void();
#ifdef _WIN32
  t->th = CreateThread(NULL, 0, lw_thr_main_w, t, 0, NULL);
  if (!t->th) {
    LeaveCriticalSection(&lw_thr_cs);
    return -1;
  }
  LeaveCriticalSection(&lw_thr_cs);
#else
  pthread_create(&t->th, NULL, lw_thr_main, t);
  pthread_mutex_unlock(&lw_thr_mu);
#endif
  return (int64_t)id;
}

static Val _lw_thr_join(int64_t id) {
  if (id < 0 || id >= lw_thr_n) return _v_void();
  LwThread* t = &lw_thr[id];
#ifdef _WIN32
  if (t->th) { WaitForSingleObject(t->th, INFINITE); CloseHandle(t->th); t->th = NULL; }
#else
  pthread_join(t->th, NULL);
#endif
  return t->result;
}

/* ════════════════════════════════════════════════════════════════════
   Canales y mutexes (v3.5.17) — __canal_* / __mutex_* en nativo.
   Paridad VM: id de canal/mutex es un texto ("chan_N"/"mutex_N");
   recv bloquea hasta que haya un valor; mutex_bloquear ejecuta la
   función nombrada con su argumento bajo el cerrojo.
   ════════════════════════════════════════════════════════════════════ */
typedef struct LwChan {
  Val* buf;
  int head, count, cap;
#ifdef _WIN32
  CRITICAL_SECTION cs;
  CONDITION_VARIABLE cv;
#else
  pthread_mutex_t mu;
  pthread_cond_t cv;
#endif
} LwChan;

static LwChan* lw_chan[256];
static int lw_chan_n = 0;
static LwChan* lw_mtx[256]; /* cerrojos: LwChan solo aporta mu/cs */
static int lw_mtx_n = 0;

static int64_t _parse_id(const char* s, const char* pfx) {
  if (!s) return -1;
  size_t pl = strlen(pfx);
  if (strncmp(s, pfx, pl) != 0) return -1;
  return strtoll(s + pl, NULL, 10);
}

static int64_t _lw_chan_new(void) {
#ifdef _WIN32
  lw_thr_lock_init();
  EnterCriticalSection(&lw_thr_cs);
#else
  pthread_mutex_lock(&lw_thr_mu);
#endif
  if (lw_chan_n >= 256) {
#ifdef _WIN32
    LeaveCriticalSection(&lw_thr_cs);
#else
    pthread_mutex_unlock(&lw_thr_mu);
#endif
    return -1;
  }
  int id = lw_chan_n++;
#ifdef _WIN32
  LeaveCriticalSection(&lw_thr_cs);
#else
  pthread_mutex_unlock(&lw_thr_mu);
#endif
  LwChan* c = (LwChan*)calloc(1, sizeof(LwChan));
  c->buf = (Val*)malloc(sizeof(Val) * 8);
  c->cap = 8; c->head = 0; c->count = 0;
#ifdef _WIN32
  InitializeCriticalSection(&c->cs);
  InitializeConditionVariable(&c->cv);
#else
  pthread_mutex_init(&c->mu, NULL);
  pthread_cond_init(&c->cv, NULL);
#endif
  lw_chan[id] = c;
  return id;
}

static int64_t _lw_chan_send(int64_t id, Val v) {
  if (id < 0 || id >= lw_chan_n || !lw_chan[id]) return 0;
  LwChan* c = lw_chan[id];
#ifdef _WIN32
  EnterCriticalSection(&c->cs);
#else
  pthread_mutex_lock(&c->mu);
#endif
  if (c->count == c->cap) {
    int nc = c->cap * 2;
    Val* nb = (Val*)malloc(sizeof(Val) * nc);
    for (int k = 0; k < c->count; k++) nb[k] = c->buf[(c->head + k) % c->cap];
    free(c->buf);
    c->buf = nb; c->cap = nc; c->head = 0;
  }
  c->buf[(c->head + c->count) % c->cap] = v;
  c->count++;
#ifdef _WIN32
  WakeConditionVariable(&c->cv);
  LeaveCriticalSection(&c->cs);
#else
  pthread_cond_signal(&c->cv);
  pthread_mutex_unlock(&c->mu);
#endif
  return 1;
}

static Val _lw_chan_recv(int64_t id) {
  if (id < 0 || id >= lw_chan_n || !lw_chan[id])
    return _res(_v_str("Canal no encontrado"), 0);
  LwChan* c = lw_chan[id];
#ifdef _WIN32
  EnterCriticalSection(&c->cs);
  while (c->count == 0) SleepConditionVariableCS(&c->cv, &c->cs, INFINITE);
#else
  pthread_mutex_lock(&c->mu);
  while (c->count == 0) pthread_cond_wait(&c->cv, &c->mu);
#endif
  Val v = c->buf[c->head];
  c->head = (c->head + 1) % c->cap;
  c->count--;
#ifdef _WIN32
  LeaveCriticalSection(&c->cs);
#else
  pthread_mutex_unlock(&c->mu);
#endif
  return v;
}

static int64_t _lw_mutex_new(void) {
#ifdef _WIN32
  lw_thr_lock_init();
  EnterCriticalSection(&lw_thr_cs);
#else
  pthread_mutex_lock(&lw_thr_mu);
#endif
  if (lw_mtx_n >= 256) {
#ifdef _WIN32
    LeaveCriticalSection(&lw_thr_cs);
#else
    pthread_mutex_unlock(&lw_thr_mu);
#endif
    return -1;
  }
  int id = lw_mtx_n++;
#ifdef _WIN32
  LeaveCriticalSection(&lw_thr_cs);
#else
  pthread_mutex_unlock(&lw_thr_mu);
#endif
  LwChan* m = (LwChan*)calloc(1, sizeof(LwChan));
#ifdef _WIN32
  InitializeCriticalSection(&m->cs);
#else
  pthread_mutex_init(&m->mu, NULL);
#endif
  lw_mtx[id] = m;
  return id;
}

/* Ejecuta `_call_by_name_thread(fn)` con 1 argumento estagiado bajo el
   cerrojo. Usa lw_thr_args (TLS) como zona de staging: cada hilo tiene la
   suya, sin interferencia con hilos reales activos. */
static Val _lw_mutex_lock_call(int64_t id, const char* fn, Val arg) {
  if (id < 0 || id >= lw_mtx_n || !lw_mtx[id])
    return _res(_v_str("Mutex no encontrado"), 0);
  LwChan* m = lw_mtx[id];
#ifdef _WIN32
  EnterCriticalSection(&m->cs);
#else
  pthread_mutex_lock(&m->mu);
#endif
  lw_thr_argc = 1;
  lw_thr_args[0] = arg;
  Val r = _call_by_name_thread(fn);
#ifdef _WIN32
  LeaveCriticalSection(&m->cs);
#else
  pthread_mutex_unlock(&m->mu);
#endif
  return r;
}

/* v3.5.17: calendarios Hijri/Persa (porte exacto de la VM) */
static Val _rt_calendario_hijri(int64_t ts) {
  long long days = ts / 86400 + 719163;
  long long hy = (long long)((double)days / 354.367) + 1;
  long long rem = days - (long long)((double)(hy - 1) * 354.367);
  long long hm = rem / 30; if (hm < 1) hm = 1; if (hm > 12) hm = 12;
  long long hd = rem % 30 + 1; if (hd > 30) hd = 30;
  char b[64]; snprintf(b, sizeof b, "%lld-%02lld-%02lld AH", hy, hm, hd);
  return _v_str(b);
}
static Val _rt_calendario_persa(int64_t ts) {
  long long days = ts / 86400;
  long long py = (long long)(((double)days - 226899.0) / 365.242) + 1;
  long long tm = (days % 365) / 31; if (tm > 11) tm = 11;
  long long td = days % 31; if (td > 30) td = 30;
  char b[64]; snprintf(b, sizeof b, "%lld-%02lld-%02lld AP", py, 1 + tm, 1 + td);
  return _v_str(b);
}

/* Capa Val (usada directamente por el backend C) */
static Val _rt_chan_new_v(void) {
  char b[32]; snprintf(b, sizeof b, "chan_%lld", (long long)_lw_chan_new());
  return _v_str(b);
}
static Val _rt_chan_send_v(Val cid, Val v) {
  return _v_bool(_lw_chan_send(_parse_id(cid.s, "chan_"), v));
}
static Val _rt_chan_recv_v(Val cid) {
  return _lw_chan_recv(_parse_id(cid.s, "chan_"));
}
static Val _rt_mutex_new_v(void) {
  char b[32]; snprintf(b, sizeof b, "mutex_%lld", (long long)_lw_mutex_new());
  return _v_str(b);
}
static Val _rt_mutex_lock_call_v(Val mid, Val fn, Val arg) {
  return _lw_mutex_lock_call(_parse_id(mid.s, "mutex_"), fn.s ? fn.s : "", arg);
}


/* v3.130.5 (deuda runtime paths): unión léxica de rutas con estilo
   (posix=0 / windows=1). Solo forma — sin tocar el disco. Espejo
   exacto de las 18 expectativas de tests/native_paths.rs. */
static Val _path_join_style(Val a, Val b, int win) {
  const char* sa = (a.t == T_STR && a.s) ? a.s : "";
  const char* sb = (b.t == T_STR && b.s) ? b.s : "";
  size_t la = strlen(sa), lb = strlen(sb);
  if (lb == 0) return _v_str(sa);
  if (la == 0) return _v_str(sb);
  if (!win) {
    /* POSIX: b absoluto (raíz) gana; si a ya termina en '/' no se
       agrega otro separador; un '\' en a es literal. */
    if (sb[0] == '/') return _v_str(sb);
    int need = (sa[la - 1] != '/');
    char* r = (char*)malloc(la + lb + (size_t)need + 1);
    if (!r) return _v_str("");
    memcpy(r, sa, la);
    if (need) r[la] = '/';
    memcpy(r + la + need, sb, lb + 1);
    return _v_str_take(r);
  }
  /* WINDOWS */
  int b_unc = (lb >= 2 && sb[0] == '\\' && sb[1] == '\\');
  int b_drive = (lb >= 2 && sb[1] == ':' &&
                 ((sb[0] >= 'A' && sb[0] <= 'Z') || (sb[0] >= 'a' && sb[0] <= 'z')));
  int b_root = (sb[0] == '\\' || sb[0] == '/');
  int a_drive = (la >= 2 && sa[1] == ':' &&
                 ((sa[0] >= 'A' && sa[0] <= 'Z') || (sa[0] >= 'a' && sa[0] <= 'z')));
  int a_unc = (la >= 2 && sa[0] == '\\' && sa[1] == '\\');
  if (b_unc || b_drive) return _v_str(sb);
  if (b_root) {
    if (a_drive) {
      /* C:\a + \b → C:\b (la raíz conserva el drive de a) */
      char* r = (char*)malloc(2 + lb + 1);
      if (!r) return _v_str("");
      r[0] = sa[0];
      r[1] = ':';
      memcpy(r + 2, sb, lb + 1);
      return _v_str_take(r);
    }
    if (a_unc) {
      /* \\srv\share\dir + \b → \\srv\share\b (raíz = tras el share) */
      size_t i = 2, seps = 0, cut = 0;
      for (; i < la; i++) {
        if (sa[i] == '\\') {
          seps++;
          if (seps == 2) { cut = i; break; }
        }
      }
      if (seps == 2) {
        char* r = (char*)malloc(cut + lb + 1);
        if (!r) return _v_str("");
        memcpy(r, sa, cut);
        memcpy(r + cut, sb, lb + 1);
        return _v_str_take(r);
      }
    }
    return _v_str(sb);
  }
  /* b relativo */
  if (a_drive && la == 2) {
    /* "C:" + "b" → "C:b" (pegado, sin separador) */
    char* r = (char*)malloc(la + lb + 1);
    if (!r) return _v_str("");
    memcpy(r, sa, la);
    memcpy(r + la, sb, lb + 1);
    return _v_str_take(r);
  }
  int need = (sa[la - 1] != '\\' && sa[la - 1] != '/');
  char* r = (char*)malloc(la + lb + (size_t)need + 1);
  if (!r) return _v_str("");
  memcpy(r, sa, la);
  if (need) r[la] = '\\';
  memcpy(r + la + need, sb, lb + 1);
  return _v_str_take(r);
}
#endif