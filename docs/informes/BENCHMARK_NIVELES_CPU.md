# Benchmark: niveles de CPU (v3 vs v2 vs baseline)

> **Pregunta:** ¿cuánto rinde cada paquete de LÚMEN según el nivel de CPU?
> **Respuesta corta:** en carga típica de VM las diferencias están **dentro del
> ruido (±5%)** — elegir paquete es por **compatibilidad**, no por velocidad.

## Paquetes medidos

Paquetes oficiales `v3.130.3` (mismo código, mismo día, solo cambia `-C target-cpu`):

| Paquete | `target-cpu` | CPU mínima |
|---|---|---|
| `linux-x64` | x86-64-v3 (AVX2+BMI2+FMA) | Haswell 2013+ |
| `linux-x64-v2` | x86-64-v2 (SSE4.2+POPCNT) | Nehalem 2008+ |
| `linux-x64-baseline` | x86-64 (SSE2) | Core2 2006+ |

## Metodología

- **Workload** (`docs/informes/trabajo_cpu.nv`, va en cada paquete):
  fib(26) recursivo + primos ≤ 30 000 por división + suma matmul 90×90 —
  tres tareas determinísticas de CPU puro dentro de la VM.
- **Nativo:** `taskset -c 0`, mediana de **7 corridas**, checksums verificados
  (`121393`, `3245`, `1547127848`) en todos los binarios y modos.
- **CPU vieja simulada:** `qemu-x86_64 -cpu Nehalem` (sin AVX/AVX2/BMI — el
  techo x86-64-v2 de una HP pre-2011), mediana de **3 corridas**.
- Entorno: VM Linux x86_64 (Xeon con AVX2), 2 cores, Debian 13.

## Resultados

### Nativo (CPU moderna con AVX2)

| Paquete | mediana | min | max |
|---|---|---|---|
| v3 | 0.841 s | 0.823 s | 0.876 s |
| v2 | 0.812 s | 0.758 s | 0.893 s |
| baseline | 0.819 s | 0.645 s | 0.863 s |

Los rangos se solapan por completo → **sin diferencia significativa**.
(v3 incluso ligeramente más lento en mediana: el hot loop de la VM es
interpretación de bytecode, no código SIMD que AVX2 acelere.)

### CPU vieja simulada (QEMU `-cpu Nehalem`, sin AVX)

| Paquete | mediana | min | max |
|---|---|---|---|
| v2 | 7.109 s | 7.070 s | 7.298 s |
| baseline | 7.533 s | 6.792 s | 7.601 s |

**v2 ≈ 6% más rápido que baseline** (POPCNT/SSE4.2 ayudan un poco; las
diferencias de código se ven amplificadas bajo emulación TCG — en hardware
real la diferencia puede ser menor). v3 **no corre aquí** (SIGILL, correcto).

## Conclusiones

1. **Para LÚMEN, elegir paquete es por compatibilidad:** los tres niveles
   rinden prácticamente igual en carga de VM (±5%).
2. **El beneficio de AVX2/BMI2 (v3)** está en rutas concretas (crypto
   `ring`, `memchr`, alloc de `mimalloc`), no en el interprete.
3. **Si dudas:** usa `linux-x64-v2` — corre en todo CPU desde 2008 y pierde
   ~0% frente a v3 en este workload. CPUs pre-2008 o distros sin AVX →
   `baseline`; distros viejas sin glibc ≥ 2.39 → `musl` (estático).
4. **Verificación en CI:** cada release se smoke-testea en QEMU
   (`Nehalem` para v2/musl, `qemu64` para baseline) — un binario con
   instrucciones de más no pasa el gate.

## Cómo reproducir

```bash
# Tú eliges la CPU emulada (Nehalem = sin AVX, tu vieja PC)
qemu-x86_64 -cpu Nehalem lumen run docs/informes/trabajo_cpu.nv

# Comparar paquetes en tu máquina
for p in linux-x64 linux-x64-v2 linux-x64-baseline; do
  echo -n "$p: "; /usr/bin/time -f %e ./lumen-$p/lumen run bench_trabajo.nv
done
```

*Informe generado el 2026-12-03 con los paquetes v3.130.3.*
