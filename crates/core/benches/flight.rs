//! Budgets for the simulation. `tools/benchbudget.py` fails CI when a mean
//! goes over its budget in `crates/core/benches/budgets.json`.
use criterion::{Criterion, black_box, criterion_group, criterion_main};
use sandbox_core::rocket::{World, scripted_input};

fn bench(c: &mut Criterion) {
    let mut flying = World::test_rocket(1);
    for _ in 0..6_000 {
        let i = scripted_input(&flying);
        flying.step(i);
    }
    c.bench_function("rocket_step", |b| {
        b.iter_batched_ref(
            || flying.clone(),
            |w| {
                let i = scripted_input(w);
                w.step(black_box(i));
            },
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("flight_to_orbit", |b| {
        b.iter(|| {
            let mut w = World::test_rocket(black_box(0x5A4D_B0C5));
            for _ in 0..40_000 {
                let i = scripted_input(&w);
                w.step(i);
            }
            w.state_hash()
        })
    });
}

criterion_group!(benches, bench);
criterion_main!(benches);
