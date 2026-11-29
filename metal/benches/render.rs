use divan::{Bencher, black_box};
use randomart::{pcfg::OpGenerator, seed::derive_seeds};

fn main() {
    divan::main();
}

#[cfg(target_os = "macos")]
#[divan::bench(sample_count = 20)]
fn gpu(bencher: Bencher) {
    let channels = derive_seeds("hello world").map(|seed| OpGenerator::new(seed, 12).collect());
    bencher.bench_local(|| metal::render(black_box(&channels), 512, 512).unwrap());
}
