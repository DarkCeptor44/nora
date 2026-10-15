use ahash::AHasher;
use divan::{Bencher, black_box, counter::BytesCount};
use nora::cas::hash_content;
use rustc_hash::FxHasher;
use std::hash::{Hash, Hasher};
use twox_hash::XxHash64;

const ARGS: &[usize] = &[50 * 1024, 1024 * 1024];

fn main() {
    divan::main();
}

#[divan::bench(name = "xxhash64", args = ARGS)]
fn bench_xxhash64(b: Bencher, n: usize) {
    let data = vec![b'a'; n];
    b.counter(BytesCount::new(n)).bench(|| {
        let mut hasher = XxHash64::with_seed(0);
        hasher.write(black_box(&data));
        format!("{:016x}", hasher.finish())
    });
}

#[divan::bench(name = "xxhash3_64", args = ARGS)]
fn bench_xxhash3_64(b: Bencher, n: usize) {
    let data = vec![b'a'; n];
    b.counter(BytesCount::new(n))
        .bench(|| hash_content(black_box(&data)));
}

#[divan::bench(name = "ahash", args = ARGS)]
fn bench_ahash(b: Bencher, n: usize) {
    let data = vec![b'a'; n];
    b.counter(BytesCount::new(n)).bench(|| {
        let mut hasher = AHasher::default();
        black_box(&data).hash(&mut hasher);
        format!("{:016x}", hasher.finish())
    });
}

#[divan::bench(name = "fxhash", args = ARGS)]
fn bench_fxhash(b: Bencher, n: usize) {
    let data = vec![b'a'; n];
    b.counter(BytesCount::new(n)).bench(|| {
        let mut hasher = FxHasher::default();
        black_box(&data).hash(&mut hasher);
        format!("{:016x}", hasher.finish())
    });
}

#[divan::bench(name = "blake3", args = ARGS)]
fn bench_blake3(b: Bencher, n: usize) {
    let data = vec![b'a'; n];
    b.counter(BytesCount::new(n))
        .bench(|| blake3::hash(black_box(&data)));
}
