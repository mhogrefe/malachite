// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::factorization::traits::Factor;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_nz::natural::Natural;
use malachite_nz::test_util::bench::bucketers::natural_bit_bucketer;
use malachite_nz::test_util::generators::natural_gen_var_2;
use std::fmt::Write;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_natural_factor);
    register_bench!(runner, benchmark_natural_factor);
}

// Positive Naturals of at most 200 bits, with a mean of 100 bits unless the config says otherwise;
// larger inputs can take the quadratic sieve a long time.
pub(crate) fn factor_inputs(gm: GenMode, config: &GenConfig) -> impl Iterator<Item = Natural> {
    let mut config = config.clone();
    if config.get_or("mean_bits_n", 0) == 0 {
        config.insert("mean_bits_n", 100);
    }
    natural_gen_var_2()
        .get(gm, &config)
        .filter(|n| n.significant_bits() <= 200)
}

fn demo_natural_factor(gm: GenMode, config: &GenConfig, limit: usize) {
    for n in factor_inputs(gm, config).take(limit) {
        let mut s = String::new();
        for (i, (p, e)) in n.factor().into_iter().enumerate() {
            if i != 0 {
                s.push('×');
            }
            if e == 1 {
                write!(s, "{p}").unwrap();
            } else {
                write!(s, "{p}^{e}").unwrap();
            }
        }
        if s.is_empty() {
            s.push('1');
        }
        println!("factor({n}) = {s}");
    }
}

fn benchmark_natural_factor(gm: GenMode, config: &GenConfig, limit: usize, file_name: &str) {
    run_benchmark(
        "Natural.factor()",
        BenchmarkType::Single,
        factor_inputs(gm, config),
        gm.name(),
        limit,
        file_name,
        &natural_bit_bucketer("n"),
        &mut [("Malachite", &mut |n| no_out!(n.factor()))],
    );
}
