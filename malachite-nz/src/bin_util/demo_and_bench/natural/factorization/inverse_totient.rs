// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use itertools::Itertools;
use malachite_base::num::factorization::traits::{Factor, InverseTotient, Totient};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_nz::natural::Natural;
use malachite_nz::test_util::bench::bucketers::natural_bit_bucketer;
use malachite_nz::test_util::generators::natural_gen;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_natural_inverse_totient);
    register_demo!(runner, demo_natural_inverse_totient_of_totients);
    register_demo!(runner, demo_natural_factors_inverse_totient);
    register_bench!(runner, benchmark_natural_inverse_totient);
}

// Naturals of at most 32 bits, 16 on average unless the config says otherwise. A totient with many
// divisors can have a great many preimages (some of 80 bits have millions), so the inputs are much
// smaller than those of the factor demo.
fn inverse_totient_inputs(gm: GenMode, config: &GenConfig) -> impl Iterator<Item = Natural> {
    let mut config = config.clone();
    if config.get_or("mean_bits_n", 0) == 0 {
        config.insert("mean_bits_n", 16);
    }
    natural_gen()
        .get(gm, &config)
        .filter(|n| n.significant_bits() <= 32)
}

fn list(xs: Vec<Natural>) -> String {
    format!("[{}]", xs.into_iter().join(", "))
}

fn demo_natural_inverse_totient(gm: GenMode, config: &GenConfig, limit: usize) {
    for n in inverse_totient_inputs(gm, config).take(limit) {
        println!("inverse_totient({n}) = {}", list(n.inverse_totient()));
    }
}

// Most numbers are not totients, so these inputs are φ(k) for k from the same inputs, which always
// have preimages (k among them).
fn demo_natural_inverse_totient_of_totients(gm: GenMode, config: &GenConfig, limit: usize) {
    for n in inverse_totient_inputs(gm, config)
        .map(|k| k.totient())
        .take(limit)
    {
        println!("inverse_totient({n}) = {}", list(n.inverse_totient()));
    }
}

fn demo_natural_factors_inverse_totient(gm: GenMode, config: &GenConfig, limit: usize) {
    for n in inverse_totient_inputs(gm, config)
        .filter(|n| *n != 0u32)
        .map(|k| k.totient())
        .take(limit)
    {
        println!(
            "inverse_totient({n}) = {}",
            list(n.factor().inverse_totient())
        );
    }
}

fn benchmark_natural_inverse_totient(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Natural.inverse_totient()",
        BenchmarkType::Single,
        inverse_totient_inputs(gm, config).map(|k| k.totient()),
        gm.name(),
        limit,
        file_name,
        &natural_bit_bucketer("n"),
        &mut [("Malachite", &mut |n| no_out!(n.inverse_totient()))],
    );
}
