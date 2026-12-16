use divan::counter::BytesCount;
use divan::{Bencher, black_box};

fn main() {
    divan::main();
}

const POWERS: &[u32] = &[
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
];

fn make_ascii_bytes(len: usize) -> Vec<u8> {
    let mut bytes: Vec<u8> = vec![0; len];
    rand::fill(&mut bytes);
    for b in bytes.iter_mut() {
        *b &= 0x7f;
    }
    bytes
}

#[divan::bench(args = POWERS)]
fn from_utf8(bencher: Bencher, power: u32) {
    let len = 1 << power;
    let bytes = make_ascii_bytes(len);
    let bytes_slice = bytes.as_slice();
    bencher
        .counter(BytesCount::u8(len))
        .bench_local(|| str::from_utf8(black_box(bytes_slice)))
}

#[divan::bench(args = POWERS)]
fn from_ascii_bytes_naive(bencher: Bencher, power: u32) {
    let len = 1 << power;
    let bytes = make_ascii_bytes(len);
    let bytes_slice = bytes.as_slice();
    bencher
        .counter(BytesCount::u8(len))
        .bench_local(|| ascii_validation::from_ascii_bytes_naive(black_box(bytes_slice)))
}

#[divan::bench(args = POWERS)]
fn from_ascii_bytes_branchless(bencher: Bencher, power: u32) {
    let len = 1 << power;
    let bytes = make_ascii_bytes(len);
    let bytes_slice = bytes.as_slice();
    bencher
        .counter(BytesCount::u8(len))
        .bench_local(|| ascii_validation::from_ascii_bytes_branchless(black_box(bytes_slice)))
}

#[divan::bench(args = POWERS)]
fn from_ascii_bytes_u64(bencher: Bencher, power: u32) {
    let len = 1 << power;
    let bytes = make_ascii_bytes(len);
    let bytes_slice = bytes.as_slice();
    bencher
        .counter(BytesCount::u8(len))
        .bench_local(|| ascii_validation::from_ascii_bytes_u64(black_box(bytes_slice)))
}

#[divan::bench(args = POWERS)]
fn from_ascii_bytes_u64x2(bencher: Bencher, power: u32) {
    let len = 1 << power;
    let bytes = make_ascii_bytes(len);
    let bytes_slice = bytes.as_slice();
    bencher
        .counter(BytesCount::u8(len))
        .bench_local(|| ascii_validation::from_ascii_bytes_u64x2(black_box(bytes_slice)))
}

#[divan::bench(args = POWERS)]
fn from_ascii_bytes_u64x4(bencher: Bencher, power: u32) {
    let len = 1 << power;
    let bytes = make_ascii_bytes(len);
    let bytes_slice = bytes.as_slice();
    bencher
        .counter(BytesCount::u8(len))
        .bench_local(|| ascii_validation::from_ascii_bytes_u64x4(black_box(bytes_slice)))
}

#[divan::bench(args = POWERS)]
fn from_ascii_bytes_u64s(bencher: Bencher, power: u32) {
    let len = 1 << power;
    let bytes = make_ascii_bytes(len);
    let bytes_slice = bytes.as_slice();
    bencher
        .counter(BytesCount::u8(len))
        .bench_local(|| ascii_validation::from_ascii_bytes_u64s(black_box(bytes_slice)))
}

#[divan::bench(args = POWERS)]
fn from_ascii_bytes_simd(bencher: Bencher, power: u32) {
    let len = 1 << power;
    let bytes = make_ascii_bytes(len);
    let bytes_slice = bytes.as_slice();
    bencher
        .counter(BytesCount::u8(len))
        .bench_local(|| ascii_validation::from_ascii_bytes_simd(black_box(bytes_slice)))
}

#[divan::bench(args = POWERS)]
fn from_ascii_bytes_simd_rayon(bencher: Bencher, power: u32) {
    let len = 1 << power;
    let bytes = make_ascii_bytes(len);
    let bytes_slice = bytes.as_slice();
    bencher
        .counter(BytesCount::u8(len))
        .bench_local(|| ascii_validation::from_ascii_bytes_simd_rayon(black_box(bytes_slice)))
}

#[divan::bench(args = POWERS)]
fn from_ascii_bytes_simd_paralight(bencher: Bencher, power: u32) {
    use paralight::prelude::*;

    let mut thread_pool = ThreadPoolBuilder {
        num_threads: ThreadCount::try_from(4).unwrap(),
        range_strategy: RangeStrategy::Fixed,
        cpu_pinning: CpuPinningPolicy::IfSupported,
    }
    .build();

    let len = 1 << power;
    let bytes = make_ascii_bytes(len);
    let bytes_slice = bytes.as_slice();
    bencher.counter(BytesCount::u8(len)).bench_local(|| {
        ascii_validation::from_ascii_bytes_simd_paralight(black_box(bytes_slice), &mut thread_pool)
    })
}

#[divan::bench(args = POWERS)]
fn from_ascii_bytes_branch_u64(bencher: Bencher, power: u32) {
    let len = 1 << power;
    let bytes = make_ascii_bytes(len);
    let bytes_slice = bytes.as_slice();
    bencher
        .counter(BytesCount::u8(len))
        .bench_local(|| ascii_validation::from_ascii_bytes_branch_u64(black_box(bytes_slice)))
}

#[divan::bench(args = POWERS)]
fn from_ascii_bytes_branch_u64s(bencher: Bencher, power: u32) {
    let len = 1 << power;
    let bytes = make_ascii_bytes(len);
    let bytes_slice = bytes.as_slice();
    bencher
        .counter(BytesCount::u8(len))
        .bench_local(|| ascii_validation::from_ascii_bytes_branch_u64s(black_box(bytes_slice)))
}

#[divan::bench(args = POWERS)]
fn from_ascii_bytes_branch_u64s_rayon(bencher: Bencher, power: u32) {
    let len = 1 << power;
    let bytes = make_ascii_bytes(len);
    let bytes_slice = bytes.as_slice();
    bencher.counter(BytesCount::u8(len)).bench_local(|| {
        ascii_validation::from_ascii_bytes_branch_u64s_rayon(black_box(bytes_slice))
    })
}

#[divan::bench(args = POWERS)]
fn from_ascii_bytes_branch_u64s_paralight(bencher: Bencher, power: u32) {
    use paralight::prelude::*;

    let mut thread_pool = ThreadPoolBuilder {
        num_threads: ThreadCount::try_from(4).unwrap(),
        range_strategy: RangeStrategy::Fixed,
        cpu_pinning: CpuPinningPolicy::IfSupported,
    }
    .build();

    let len = 1 << power;
    let bytes = make_ascii_bytes(len);
    let bytes_slice = bytes.as_slice();
    bencher.counter(BytesCount::u8(len)).bench_local(|| {
        ascii_validation::from_ascii_bytes_branch_u64s_paralight(
            black_box(bytes_slice),
            &mut thread_pool,
        )
    })
}
#[divan::bench(args = POWERS)]
fn from_ascii_bytes_branch_chunks(bencher: Bencher, power: u32) {
    let len = 1 << power;
    let bytes = make_ascii_bytes(len);
    let bytes_slice = bytes.as_slice();
    bencher
        .counter(BytesCount::u8(len))
        .bench_local(|| ascii_validation::from_ascii_bytes_branch_chunks(black_box(bytes_slice)))
}

#[divan::bench(args = POWERS)]
fn from_ascii_bytes_branch_chunks_rayon(bencher: Bencher, power: u32) {
    let len = 1 << power;
    let bytes = make_ascii_bytes(len);
    let bytes_slice = bytes.as_slice();
    bencher.counter(BytesCount::u8(len)).bench_local(|| {
        ascii_validation::from_ascii_bytes_branch_chunks_rayon(black_box(bytes_slice))
    })
}

#[divan::bench(args = POWERS)]
fn from_ascii_bytes_branch_chunks_paralight(bencher: Bencher, power: u32) {
    use paralight::prelude::*;

    let mut thread_pool = ThreadPoolBuilder {
        num_threads: ThreadCount::try_from(4).unwrap(),
        range_strategy: RangeStrategy::Fixed,
        cpu_pinning: CpuPinningPolicy::IfSupported,
    }
    .build();

    let len = 1 << power;
    let bytes = make_ascii_bytes(len);
    let bytes_slice = bytes.as_slice();
    bencher.counter(BytesCount::u8(len)).bench_local(|| {
        ascii_validation::from_ascii_bytes_branch_chunks_paralight(
            black_box(bytes_slice),
            &mut thread_pool,
        )
    })
}
