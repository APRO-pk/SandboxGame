//! Baseline cost of the deterministic maths, so later budgets have a reference.
use criterion::{Criterion, black_box, criterion_group, criterion_main};
use sandbox_core::det_math;

fn bench(c: &mut Criterion) {
    c.bench_function("det_math::sin", |b| {
        b.iter(|| det_math::sin(black_box(0.7)))
    });
    c.bench_function("det_math::exp", |b| {
        b.iter(|| det_math::exp(black_box(0.7)))
    });
}

criterion_group!(benches, bench);
criterion_main!(benches);
