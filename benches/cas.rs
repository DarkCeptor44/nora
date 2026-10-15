use divan::{Bencher, black_box};
use nora::cas::store_object;
use tempfile::tempdir;

fn main() {
    divan::main();
}

#[divan::bench(name = "store_object")]
fn bench_store_object(b: Bencher) {
    let dir = tempdir().unwrap();
    let repo_path = dir.path();
    let data = b"hello nora cas";

    b.bench(|| store_object(black_box(repo_path), black_box(data)).unwrap());
}
