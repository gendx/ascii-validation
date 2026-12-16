use criterion::{Bencher, BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use std::hint::black_box;

fn make_ascii_bytes(len: usize) -> Vec<u8> {
    let mut bytes: Vec<u8> = vec![0; len];
    rand::fill(&mut bytes);
    for b in bytes.iter_mut() {
        *b &= 0x7f;
    }
    bytes
}

fn utf8(c: &mut Criterion) {
    let mut group = c.benchmark_group("utf8");
    for power in 0..=25 {
        let len = 1 << power;
        group.throughput(Throughput::Bytes(len as u64));
        group.bench_with_input(BenchmarkId::new("from_utf8", power), &len, from_utf8);
        group.bench_with_input(
            BenchmarkId::new("from_ascii_bytes_naive", power),
            &len,
            from_ascii_bytes_naive,
        );
        group.bench_with_input(
            BenchmarkId::new("from_ascii_bytes_branchless", power),
            &len,
            from_ascii_bytes_branchless,
        );
        group.bench_with_input(
            BenchmarkId::new("from_ascii_bytes_u64", power),
            &len,
            from_ascii_bytes_u64,
        );
        group.bench_with_input(
            BenchmarkId::new("from_ascii_bytes_u64x2", power),
            &len,
            from_ascii_bytes_u64x2,
        );
        group.bench_with_input(
            BenchmarkId::new("from_ascii_bytes_u64x4", power),
            &len,
            from_ascii_bytes_u64x4,
        );
        group.bench_with_input(
            BenchmarkId::new("from_ascii_bytes_u64s", power),
            &len,
            from_ascii_bytes_u64s,
        );
        group.bench_with_input(
            BenchmarkId::new("from_ascii_bytes_simd", power),
            &len,
            from_ascii_bytes_simd,
        );
        group.bench_with_input(
            BenchmarkId::new("from_ascii_bytes_simd_rayon", power),
            &len,
            from_ascii_bytes_simd_rayon,
        );
        group.bench_with_input(
            BenchmarkId::new("from_ascii_bytes_simd_paralight", power),
            &len,
            from_ascii_bytes_simd_paralight,
        );
        group.bench_with_input(
            BenchmarkId::new("from_ascii_bytes_branch_u64", power),
            &len,
            from_ascii_bytes_branch_u64,
        );
        group.bench_with_input(
            BenchmarkId::new("from_ascii_bytes_branch_u64s", power),
            &len,
            from_ascii_bytes_branch_u64s,
        );
        group.bench_with_input(
            BenchmarkId::new("from_ascii_bytes_branch_u64s_rayon", power),
            &len,
            from_ascii_bytes_branch_u64s_rayon,
        );
        group.bench_with_input(
            BenchmarkId::new("from_ascii_bytes_branch_u64s_paralight", power),
            &len,
            from_ascii_bytes_branch_u64s_paralight,
        );
        group.bench_with_input(
            BenchmarkId::new("from_ascii_bytes_branch_chunks", power),
            &len,
            from_ascii_bytes_branch_chunks,
        );
        group.bench_with_input(
            BenchmarkId::new("from_ascii_bytes_branch_chunks_rayon", power),
            &len,
            from_ascii_bytes_branch_chunks_rayon,
        );
        group.bench_with_input(
            BenchmarkId::new("from_ascii_bytes_branch_chunks_paralight", power),
            &len,
            from_ascii_bytes_branch_chunks_paralight,
        );
    }
    group.finish();
}

fn from_utf8(bencher: &mut Bencher, len: &usize) {
    let bytes = make_ascii_bytes(*len);
    let bytes_slice = bytes.as_slice();
    bencher.iter(|| str::from_utf8(black_box(bytes_slice)))
}

fn from_ascii_bytes_naive(bencher: &mut Bencher, len: &usize) {
    let bytes = make_ascii_bytes(*len);
    let bytes_slice = bytes.as_slice();
    bencher.iter(|| ascii_validation::from_ascii_bytes_naive(black_box(bytes_slice)))
}

fn from_ascii_bytes_branchless(bencher: &mut Bencher, len: &usize) {
    let bytes = make_ascii_bytes(*len);
    let bytes_slice = bytes.as_slice();
    bencher.iter(|| ascii_validation::from_ascii_bytes_branchless(black_box(bytes_slice)))
}

fn from_ascii_bytes_u64(bencher: &mut Bencher, len: &usize) {
    let bytes = make_ascii_bytes(*len);
    let bytes_slice = bytes.as_slice();
    bencher.iter(|| ascii_validation::from_ascii_bytes_u64(black_box(bytes_slice)))
}

fn from_ascii_bytes_u64x2(bencher: &mut Bencher, len: &usize) {
    let bytes = make_ascii_bytes(*len);
    let bytes_slice = bytes.as_slice();
    bencher.iter(|| ascii_validation::from_ascii_bytes_u64x2(black_box(bytes_slice)))
}

fn from_ascii_bytes_u64x4(bencher: &mut Bencher, len: &usize) {
    let bytes = make_ascii_bytes(*len);
    let bytes_slice = bytes.as_slice();
    bencher.iter(|| ascii_validation::from_ascii_bytes_u64x4(black_box(bytes_slice)))
}

fn from_ascii_bytes_u64s(bencher: &mut Bencher, len: &usize) {
    let bytes = make_ascii_bytes(*len);
    let bytes_slice = bytes.as_slice();
    bencher.iter(|| ascii_validation::from_ascii_bytes_u64s(black_box(bytes_slice)))
}

fn from_ascii_bytes_simd(bencher: &mut Bencher, len: &usize) {
    let bytes = make_ascii_bytes(*len);
    let bytes_slice = bytes.as_slice();
    bencher.iter(|| ascii_validation::from_ascii_bytes_simd(black_box(bytes_slice)))
}

fn from_ascii_bytes_simd_rayon(bencher: &mut Bencher, len: &usize) {
    let bytes = make_ascii_bytes(*len);
    let bytes_slice = bytes.as_slice();
    bencher.iter(|| ascii_validation::from_ascii_bytes_simd_rayon(black_box(bytes_slice)))
}

fn from_ascii_bytes_simd_paralight(bencher: &mut Bencher, len: &usize) {
    use paralight::prelude::*;

    let mut thread_pool = ThreadPoolBuilder {
        num_threads: ThreadCount::try_from(4).unwrap(),
        range_strategy: RangeStrategy::Fixed,
        cpu_pinning: CpuPinningPolicy::IfSupported,
    }
    .build();

    let bytes = make_ascii_bytes(*len);
    let bytes_slice = bytes.as_slice();
    bencher.iter(|| {
        ascii_validation::from_ascii_bytes_simd_paralight(black_box(bytes_slice), &mut thread_pool)
    })
}

fn from_ascii_bytes_branch_u64(bencher: &mut Bencher, len: &usize) {
    let bytes = make_ascii_bytes(*len);
    let bytes_slice = bytes.as_slice();
    bencher.iter(|| ascii_validation::from_ascii_bytes_branch_u64(black_box(bytes_slice)))
}

fn from_ascii_bytes_branch_u64s(bencher: &mut Bencher, len: &usize) {
    let bytes = make_ascii_bytes(*len);
    let bytes_slice = bytes.as_slice();
    bencher.iter(|| ascii_validation::from_ascii_bytes_branch_u64s(black_box(bytes_slice)))
}

fn from_ascii_bytes_branch_u64s_rayon(bencher: &mut Bencher, len: &usize) {
    let bytes = make_ascii_bytes(*len);
    let bytes_slice = bytes.as_slice();
    bencher.iter(|| ascii_validation::from_ascii_bytes_branch_u64s_rayon(black_box(bytes_slice)))
}

fn from_ascii_bytes_branch_u64s_paralight(bencher: &mut Bencher, len: &usize) {
    use paralight::prelude::*;

    let mut thread_pool = ThreadPoolBuilder {
        num_threads: ThreadCount::try_from(4).unwrap(),
        range_strategy: RangeStrategy::Fixed,
        cpu_pinning: CpuPinningPolicy::IfSupported,
    }
    .build();

    let bytes = make_ascii_bytes(*len);
    let bytes_slice = bytes.as_slice();
    bencher.iter(|| {
        ascii_validation::from_ascii_bytes_branch_u64s_paralight(
            black_box(bytes_slice),
            &mut thread_pool,
        )
    })
}

fn from_ascii_bytes_branch_chunks(bencher: &mut Bencher, len: &usize) {
    let bytes = make_ascii_bytes(*len);
    let bytes_slice = bytes.as_slice();
    bencher.iter(|| ascii_validation::from_ascii_bytes_branch_chunks(black_box(bytes_slice)))
}

fn from_ascii_bytes_branch_chunks_rayon(bencher: &mut Bencher, len: &usize) {
    let bytes = make_ascii_bytes(*len);
    let bytes_slice = bytes.as_slice();
    bencher.iter(|| ascii_validation::from_ascii_bytes_branch_chunks_rayon(black_box(bytes_slice)))
}

fn from_ascii_bytes_branch_chunks_paralight(bencher: &mut Bencher, len: &usize) {
    use paralight::prelude::*;

    let mut thread_pool = ThreadPoolBuilder {
        num_threads: ThreadCount::try_from(4).unwrap(),
        range_strategy: RangeStrategy::Fixed,
        cpu_pinning: CpuPinningPolicy::IfSupported,
    }
    .build();

    let bytes = make_ascii_bytes(*len);
    let bytes_slice = bytes.as_slice();
    bencher.iter(|| {
        ascii_validation::from_ascii_bytes_branch_chunks_paralight(
            black_box(bytes_slice),
            &mut thread_pool,
        )
    })
}

criterion_group!(benches, utf8);
criterion_main!(benches);
