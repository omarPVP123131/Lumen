// bench_suite — sort/matmul/sieve/dict — checksums GOLDEN (idéntico a C).
#include <algorithm>
#include <cstdio>
#include <unordered_map>
#include <vector>

int main() {
    std::vector<long long> a;
    long long base = 333333333300LL;
    for (long long i = 1; i <= 500; i++) { a.push_back(base + i); a.push_back(base - i); }
    std::sort(a.begin(), a.end());
    long long sum = 0; for (auto v : a) sum += v;
    std::printf("sort:%lld\n", sum);

    long long s[4] = {721, 18, 1, 1};
    long long m = 0; for (int k = 0; k < 4; k++) m += s[k] * s[k];
    std::printf("matmul:%lld\n", m);

    int lim = 1000000, c = 0;
    for (int p = 2; p <= lim; p++) {
        bool pr = true;
        for (int d = 2; (long long)d * d <= p; d++)
            if (p % d == 0) { pr = false; break; }
        c += pr;
    }
    std::printf("sieve:%d\n", c);

    std::unordered_map<long long, long long> dict;
    for (long long k = 1; k <= 29999; k++) dict[k] = k;
    long long tot = 0; for (auto &kv : dict) tot += kv.second;
    std::printf("dict:%lld\n", tot);
    return 0;
}
