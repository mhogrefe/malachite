// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_nz::natural::factorization::factor::NaturalFactors;
use malachite_nz::natural::factorization::factor_trial::natural_factor_trial;
use malachite_nz::test_util::bench::bucketers::natural_bit_bucketer;
use malachite_nz::test_util::generators::natural_gen_var_2;
use std::fmt::Write;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_natural_factor_trial);
    register_bench!(runner, benchmark_natural_factor_trial);
}

// Writes the factors in list order as `p^e×q×...`, omitting exponents of 1, or `1` if there are
// none.
pub(crate) fn factors_string(factors: &NaturalFactors) -> String {
    if factors.factors.is_empty() {
        return "1".to_string();
    }
    let mut s = String::new();
    for (i, (p, e)) in factors.factors.iter().enumerate() {
        if i != 0 {
            s.push('×');
        }
        if *e == 1 {
            write!(s, "{p}").unwrap();
        } else {
            write!(s, "{p}^{e}").unwrap();
        }
    }
    s
}

fn demo_natural_factor_trial(gm: GenMode, config: &GenConfig, limit: usize) {
    for n in natural_gen_var_2().get(gm, config).take(limit) {
        for num_primes in [0, 10, 100, 3512] {
            let (factors, complete) = natural_factor_trial(&n, num_primes);
            println!(
                "natural_factor_trial({n}, {num_primes}) = ({}, {complete})",
                factors_string(&factors)
            );
        }
    }
}

fn benchmark_natural_factor_trial(gm: GenMode, config: &GenConfig, limit: usize, file_name: &str) {
    run_benchmark(
        "natural_factor_trial(&Natural, 3512)",
        BenchmarkType::Single,
        natural_gen_var_2().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &natural_bit_bucketer("n"),
        &mut [("Malachite", &mut |n| {
            no_out!(natural_factor_trial(&n, 3512));
        })],
    );
}
