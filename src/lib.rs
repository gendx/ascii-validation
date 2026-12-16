#![feature(portable_simd)]

use arrayref::{array_ref, array_refs};
use std::simd::Simd;

pub fn from_ascii_bytes_naive(bytes: &[u8]) -> Option<&str> {
    if bytes.iter().all(|b| b.is_ascii()) {
        Some(unsafe { str::from_utf8_unchecked(bytes) })
    } else {
        None
    }
}

pub fn from_ascii_bytes_branchless(bytes: &[u8]) -> Option<&str> {
    if bytes.iter().fold(0, |a, b| a | b) & 0x80 == 0 {
        Some(unsafe { str::from_utf8_unchecked(bytes) })
    } else {
        None
    }
}

pub fn from_ascii_bytes_u64(bytes: &[u8]) -> Option<&str> {
    let (chunks, remainder) = bytes.as_chunks::<8>();

    let word = chunks.iter().fold(0, |acc, chunk| {
        let word = u64::from_ne_bytes(*chunk);
        acc | word
    });
    if word & 0x80808080_80808080 != 0 {
        return None;
    }

    if remainder.iter().fold(0, |a, b| a | b) & 0x80 == 0 {
        Some(unsafe { str::from_utf8_unchecked(bytes) })
    } else {
        None
    }
}

pub fn from_ascii_bytes_u64x2(bytes: &[u8]) -> Option<&str> {
    let (chunks, remainder) = bytes.as_chunks::<16>();

    let (w1, w2) = chunks.iter().fold((0, 0), |(a1, a2), chunk| {
        let (c1, c2) = array_refs![chunk, 8, 8];
        let w1 = u64::from_ne_bytes(*c1);
        let w2 = u64::from_ne_bytes(*c2);
        (a1 | w1, a2 | w2)
    });
    let word = w1 | w2;

    if word & 0x80808080_80808080 != 0 {
        return None;
    }

    if remainder.iter().fold(0, |a, b| a | b) & 0x80 == 0 {
        Some(unsafe { str::from_utf8_unchecked(bytes) })
    } else {
        None
    }
}

pub fn from_ascii_bytes_u64x4(bytes: &[u8]) -> Option<&str> {
    let (chunks, remainder) = bytes.as_chunks::<32>();

    let (w1, w2, w3, w4) = chunks.iter().fold((0, 0, 0, 0), |(a1, a2, a3, a4), chunk| {
        let (c1, c2, c3, c4) = array_refs![chunk, 8, 8, 8, 8];
        let w1 = u64::from_ne_bytes(*c1);
        let w2 = u64::from_ne_bytes(*c2);
        let w3 = u64::from_ne_bytes(*c3);
        let w4 = u64::from_ne_bytes(*c4);
        (a1 | w1, a2 | w2, a3 | w3, a4 | w4)
    });
    let word = w1 | w2 | w3 | w4;

    if word & 0x80808080_80808080 != 0 {
        return None;
    }

    if remainder.iter().fold(0, |a, b| a | b) & 0x80 == 0 {
        Some(unsafe { str::from_utf8_unchecked(bytes) })
    } else {
        None
    }
}

pub fn from_ascii_bytes_u64s(bytes: &[u8]) -> Option<&str> {
    const BLOCK_SIZE: usize = 4;
    let (chunks, remainder) = bytes.as_chunks::<{ 8 * BLOCK_SIZE }>();

    let words = chunks.iter().fold([0; BLOCK_SIZE], |mut a, chunk| {
        for (i, v) in a.iter_mut().enumerate() {
            let c = array_ref![chunk, 8 * i, 8];
            let w = u64::from_ne_bytes(*c);
            *v |= w;
        }
        a
    });
    let word = words.into_iter().fold(0, |x, y| x | y);

    if word & 0x80808080_80808080 != 0 {
        return None;
    }

    if remainder.iter().fold(0, |a, b| a | b) & 0x80 == 0 {
        Some(unsafe { str::from_utf8_unchecked(bytes) })
    } else {
        None
    }
}

pub fn from_ascii_bytes_simd(bytes: &[u8]) -> Option<&str> {
    const LANES: usize = 16;
    let (chunks, remainder) = bytes.as_chunks::<{ 4 * LANES }>();

    let word = chunks.iter().fold(Simd::splat(0), |v, chunk| {
        let chunk: &[u32; LANES] = unsafe { std::mem::transmute(chunk) };
        let w: Simd<u32, LANES> = Simd::load_or_default(chunk);
        v | w
    });

    if word & Simd::splat(0x80808080) != Simd::splat(0) {
        return None;
    }

    if remainder.iter().fold(0, |a, b| a | b) & 0x80 == 0 {
        Some(unsafe { str::from_utf8_unchecked(bytes) })
    } else {
        None
    }
}

pub fn from_ascii_bytes_simd_rayon(bytes: &[u8]) -> Option<&str> {
    use rayon::prelude::*;

    const LANES: usize = 16;
    let (chunks, remainder) = bytes.as_chunks::<{ 4 * LANES }>();

    let word = chunks
        .par_iter()
        .fold(
            || Simd::splat(0),
            |v, chunk| {
                let chunk: &[u32; LANES] = unsafe { std::mem::transmute(chunk) };
                let w: Simd<u32, LANES> = Simd::load_or_default(chunk);
                v | w
            },
        )
        .reduce(|| Simd::splat(0), |v, w| v | w);

    if word & Simd::splat(0x80808080) != Simd::splat(0) {
        return None;
    }

    if remainder.iter().fold(0, |a, b| a | b) & 0x80 == 0 {
        Some(unsafe { str::from_utf8_unchecked(bytes) })
    } else {
        None
    }
}

pub fn from_ascii_bytes_simd_paralight(
    bytes: &[u8],
    thread_pool: impl paralight::prelude::GenericThreadPool,
) -> Option<&str> {
    use paralight::prelude::*;

    const LANES: usize = 16;
    let (chunks, remainder) = bytes.as_chunks::<{ 4 * LANES }>();

    let word = chunks
        .par_iter()
        .with_thread_pool(thread_pool)
        .fold_per_thread(
            || Simd::splat(0),
            |v, chunk| {
                let chunk: &[u32; LANES] = unsafe { std::mem::transmute(chunk) };
                let w: Simd<u32, LANES> = Simd::load_or_default(chunk);
                v | w
            },
            |_| Simd::splat(0),
            |v, w| v | w,
        );

    if word & Simd::splat(0x80808080) != Simd::splat(0) {
        return None;
    }

    if remainder.iter().fold(0, |a, b| a | b) & 0x80 == 0 {
        Some(unsafe { str::from_utf8_unchecked(bytes) })
    } else {
        None
    }
}

pub fn from_ascii_bytes_branch_u64(bytes: &[u8]) -> Option<&str> {
    let (chunks, remainder) = bytes.as_chunks::<8>();

    if chunks.iter().any(|chunk| {
        let word = u64::from_ne_bytes(*chunk);
        word & 0x80808080_80808080 != 0
    }) {
        return None;
    }

    if remainder.iter().fold(0, |a, b| a | b) & 0x80 == 0 {
        Some(unsafe { str::from_utf8_unchecked(bytes) })
    } else {
        None
    }
}

pub fn from_ascii_bytes_branch_u64s(bytes: &[u8]) -> Option<&str> {
    const BLOCK_SIZE: usize = 32;
    let (chunks, remainder) = bytes.as_chunks::<{ 8 * BLOCK_SIZE }>();

    if chunks.iter().any(|chunk| {
        let mut word = 0;
        for i in 0..BLOCK_SIZE {
            let c = array_ref![chunk, 8 * i, 8];
            word |= u64::from_ne_bytes(*c);
        }
        word & 0x80808080_80808080 != 0
    }) {
        return None;
    }

    if remainder.iter().fold(0, |a, b| a | b) & 0x80 == 0 {
        Some(unsafe { str::from_utf8_unchecked(bytes) })
    } else {
        None
    }
}

pub fn from_ascii_bytes_branch_u64s_rayon(bytes: &[u8]) -> Option<&str> {
    use rayon::prelude::*;

    const BLOCK_SIZE: usize = 32;
    let (chunks, remainder) = bytes.as_chunks::<{ 8 * BLOCK_SIZE }>();

    if chunks.par_iter().any(|chunk| {
        let mut word = 0;
        for i in 0..BLOCK_SIZE {
            let c = array_ref![chunk, 8 * i, 8];
            word |= u64::from_ne_bytes(*c);
        }
        word & 0x80808080_80808080 != 0
    }) {
        return None;
    }

    if remainder.iter().fold(0, |a, b| a | b) & 0x80 == 0 {
        Some(unsafe { str::from_utf8_unchecked(bytes) })
    } else {
        None
    }
}

pub fn from_ascii_bytes_branch_u64s_paralight(
    bytes: &[u8],
    thread_pool: impl paralight::prelude::GenericThreadPool,
) -> Option<&str> {
    use paralight::prelude::*;

    const BLOCK_SIZE: usize = 32;
    let (chunks, remainder) = bytes.as_chunks::<{ 8 * BLOCK_SIZE }>();

    if chunks
        .par_iter()
        .with_thread_pool(thread_pool)
        .any(|chunk| {
            let mut word = 0;
            for i in 0..BLOCK_SIZE {
                let c = array_ref![chunk, 8 * i, 8];
                word |= u64::from_ne_bytes(*c);
            }
            word & 0x80808080_80808080 != 0
        })
    {
        return None;
    }

    if remainder.iter().fold(0, |a, b| a | b) & 0x80 == 0 {
        Some(unsafe { str::from_utf8_unchecked(bytes) })
    } else {
        None
    }
}

pub fn from_ascii_bytes_branch_chunks(bytes: &[u8]) -> Option<&str> {
    const BLOCK_SIZE: usize = 256;
    let (chunks, remainder) = bytes.as_chunks::<BLOCK_SIZE>();

    if chunks
        .iter()
        .any(|chunk| chunk.iter().fold(0, |a, b| a | b) & 0x80 != 0)
    {
        return None;
    }

    if remainder.iter().fold(0, |a, b| a | b) & 0x80 == 0 {
        Some(unsafe { str::from_utf8_unchecked(bytes) })
    } else {
        None
    }
}

pub fn from_ascii_bytes_branch_chunks_rayon(bytes: &[u8]) -> Option<&str> {
    use rayon::prelude::*;

    const BLOCK_SIZE: usize = 256;
    let (chunks, remainder) = bytes.as_chunks::<BLOCK_SIZE>();

    if chunks
        .par_iter()
        .any(|chunk| chunk.iter().fold(0, |a, b| a | b) & 0x80 != 0)
    {
        return None;
    }

    if remainder.iter().fold(0, |a, b| a | b) & 0x80 == 0 {
        Some(unsafe { str::from_utf8_unchecked(bytes) })
    } else {
        None
    }
}

pub fn from_ascii_bytes_branch_chunks_paralight(
    bytes: &[u8],
    thread_pool: impl paralight::prelude::GenericThreadPool,
) -> Option<&str> {
    use paralight::prelude::*;

    const BLOCK_SIZE: usize = 256;
    let (chunks, remainder) = bytes.as_chunks::<BLOCK_SIZE>();

    if chunks
        .par_iter()
        .with_thread_pool(thread_pool)
        .any(|chunk| chunk.iter().fold(0, |a, b| a | b) & 0x80 != 0)
    {
        return None;
    }

    if remainder.iter().fold(0, |a, b| a | b) & 0x80 == 0 {
        Some(unsafe { str::from_utf8_unchecked(bytes) })
    } else {
        None
    }
}
