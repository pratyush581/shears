//! Criterion benches — the speed story vs the incumbent lives here.
//! Benchmark the REAL workload (parse N rows, walk N files, diff N KB…),
//! not black_box placeholders, before the README goes out.

use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn bench_todo(c: &mut Criterion) {
    c.bench_function("todo", |b| b.iter(|| black_box(0u32)));
}

criterion_group!(benches, bench_todo);
criterion_main!(benches);