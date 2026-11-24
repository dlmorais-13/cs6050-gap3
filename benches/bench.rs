use std::time::Duration;

use divan;
use gap_3::inputs::generator::generate_input;

fn main() {
    divan::main();
}

const SIZES: [usize; 10] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

#[divan::bench(consts = SIZES, max_time = Duration::from_secs(5 * 60))]
fn bellman_ford<const N: usize>(bencher: divan::Bencher) {
    bencher
        .with_inputs(|| generate_input(N))
        .bench_values(|input| {
            gap_3::algorithms::bellman_ford::bellman_ford(divan::black_box(&input));
        });
}

#[divan::bench(consts = SIZES, max_time = Duration::from_secs(5 * 60))]
fn early_termination<const N: usize>(bencher: divan::Bencher) {
    bencher
        .with_inputs(|| generate_input(N))
        .bench_values(|input| {
            gap_3::algorithms::early_termination::bellman_ford_early_termination(divan::black_box(
                &input,
            ));
        });
}

#[divan::bench(consts = SIZES, max_time = Duration::from_secs(5 * 60))]
fn yen<const N: usize>(bencher: divan::Bencher) {
    bencher
        .with_inputs(|| generate_input(N))
        .bench_values(|input| {
            gap_3::algorithms::yen::yen(divan::black_box(&input));
        });
}

#[divan::bench(consts = SIZES, max_time = Duration::from_secs(5 * 60))]
fn random<const N: usize>(bencher: divan::Bencher) {
    bencher
        .with_inputs(|| generate_input(N))
        .bench_values(|input| {
            gap_3::algorithms::random_yen::random_yen(divan::black_box(&input));
        });
}
