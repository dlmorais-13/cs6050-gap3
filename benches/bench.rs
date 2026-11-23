use divan;
use gap_3::algorithms::common::Graph;
use rand::{RngExt, SeedableRng, rngs::StdRng};

fn main() {
    divan::main();
}

const SIZES: [usize; 10] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

fn generate_input(size: usize) -> Graph {
    let mut rng = StdRng::seed_from_u64((size * 10) as u64);
    let num_nodes = 2u64.pow(size as u32) as usize;
    let edge_probability = 0.5; //rng.random::<f64>();
    let seed = rng.random_range(10000..=20000);
    gap_3::inputs::generator::generate_random_graph(num_nodes, edge_probability, seed)
}

#[divan::bench(consts = SIZES)]
fn bellman_ford<const N: usize>(bencher: divan::Bencher) {
    bencher
        .with_inputs(|| generate_input(N))
        .bench_values(|input| {
            gap_3::algorithms::bellman_ford::bellman_ford(divan::black_box(&input));
        });
}

#[divan::bench(consts = SIZES)]
fn early_termination<const N: usize>(bencher: divan::Bencher) {
    bencher
        .with_inputs(|| generate_input(N))
        .bench_values(|input| {
            gap_3::algorithms::early_termination::bellman_ford_early_termination(divan::black_box(&input));
        });
}

#[divan::bench(consts = SIZES)]
fn yen<const N: usize>(bencher: divan::Bencher) {
    bencher
        .with_inputs(|| generate_input(N))
        .bench_values(|input| {
            gap_3::algorithms::yen::yen(divan::black_box(&input));
        });
}

#[divan::bench(consts = SIZES)]
fn random<const N: usize>(bencher: divan::Bencher) {
    bencher
        .with_inputs(|| generate_input(N))
        .bench_values(|input| {
            gap_3::algorithms::random_yen::random_yen(divan::black_box(&input));
        });
}
