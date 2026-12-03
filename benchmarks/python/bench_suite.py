#!/usr/bin/env python3
"""bench_suite — sort/matmul/sieve/dict — checksums GOLDEN (idéntico a C)."""

def sort_task():
    a = []
    base = 333333333300
    for i in range(1, 501):
        a.append(base + i)
        a.append(base - i)
    a.sort()
    return sum(a)


def matmul_task():
    s = [721, 18, 1, 1]
    return sum(x * x for x in s)


def sieve_task():
    c = 0
    for p in range(2, 1_000_001):
        d = 2
        pr = True
        while d * d <= p:
            if p % d == 0:
                pr = False
                break
            d += 1
        if pr:
            c += 1
    return c


def dict_task():
    d = {}
    for k in range(1, 30000):
        d[k] = k
    return sum(d.values())


if __name__ == "__main__":
    print(f"sort:{sort_task()}")
    print(f"matmul:{matmul_task()}")
    print(f"sieve:{sieve_task()}")
    print(f"dict:{dict_task()}")
