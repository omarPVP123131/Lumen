// bench_suite — sort/matmul/sieve/dict — checksums GOLDEN (idéntico a C).
use std::collections::HashMap;

fn main() {
    let mut a: Vec<i64> = Vec::with_capacity(1000);
    let base: i64 = 333333333300;
    for i in 1..=500i64 { a.push(base + i); a.push(base - i); }
    a.sort_unstable();
    let sum: i64 = a.iter().sum();
    println!("sort:{}", sum);

    let s: [i64; 4] = [721, 18, 1, 1];
    let m: i64 = s.iter().map(|x| x * x).sum();
    println!("matmul:{}", m);

    let mut c = 0usize;
    for p in 2..=1_000_000usize {
        let mut pr = true;
        let mut d = 2usize;
        while d * d <= p {
            if p % d == 0 { pr = false; break; }
            d += 1;
        }
        if pr { c += 1; }
    }
    println!("sieve:{}", c);

    let mut dict: HashMap<i64, i64> = HashMap::new();
    for k in 1..=29999i64 { dict.insert(k, k); }
    let tot: i64 = dict.values().sum();
    println!("dict:{}", tot);
}
