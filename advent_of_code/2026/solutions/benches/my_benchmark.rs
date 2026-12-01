use aoc2026::{AoCData, day_01};
use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;

fn bench_day(c: &mut Criterion) {
    let input = "";
    let data = day_01::Data::try_new(input).unwrap();

    c.bench_function("Day 01 / part 1", |b| b.iter(|| black_box(data.part_1())));
    c.bench_function("Day 01 / part 2", |b| b.iter(|| black_box(data.part_2())));
}

criterion_group!(benches, bench_day);
criterion_main!(benches);
