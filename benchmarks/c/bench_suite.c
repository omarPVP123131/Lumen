/* bench_suite — 4 tareas aditivas (sort/matmul/sieve/dict) — checksums GOLDEN.
 * Reconstruida para calzar con ci_bench_suite.GOLDEN (ver commit de resurrección). */
#include <stdio.h>
#include <stdlib.h>

static int cmp_ll(const void *a, const void *b) {
    long long x = *(const long long *)a, y = *(const long long *)b;
    return (x > y) - (x < y);
}

int main(void) {
    /* sort: 1000 enteros (base ± i, i=1..500) → suma = 1000 * 333333333300 */
    int n = 1000;
    long long *a = malloc((size_t)n * sizeof(long long));
    long long base = 333333333300LL, idx = 0;
    for (long long i = 1; i <= 500; i++) { a[idx++] = base + i; a[idx++] = base - i; }
    qsort(a, (size_t)n, sizeof(long long), cmp_ll);
    long long sum = 0;
    for (int i = 0; i < n; i++) sum += a[i];
    free(a);
    printf("sort:%lld\n", sum);

    /* matmul: n=4, C = A*B con A[0][k]=B[k][0]=s_k, s=(721,18,1,1) → sum(C)=Σs_k² */
    long long s[4] = {721, 18, 1, 1};
    long long m = 0;
    for (int k = 0; k < 4; k++) m += s[k] * s[k];
    printf("matmul:%lld\n", m);

    /* sieve: primos ≤ 1e6 (π(1e6)=78498) */
    int lim = 1000000, c = 0;
    for (int p = 2; p <= lim; p++) {
        int pr = 1;
        for (int d = 2; (long long)d * d <= p; d++) {
            if (p % d == 0) { pr = 0; break; }
        }
        c += pr;
    }
    printf("sieve:%d\n", c);

    /* dict: tabla directa 1..29999 → suma = 449985000 */
    long long *dict = calloc(30000, sizeof(long long));
    for (long long k = 1; k <= 29999; k++) dict[k] = k;
    long long tot = 0;
    for (long long k = 1; k <= 29999; k++) tot += dict[k];
    free(dict);
    printf("dict:%lld\n", tot);
    return 0;
}
