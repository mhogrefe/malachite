// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::bin_util::demo_and_bench::natural::factorization::factor_trial::factors_string;
use itertools::Itertools;
use malachite_base::test_util::bench::bucketers::vec_len_bucketer;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_nz::natural::Natural;
use malachite_nz::natural::factorization::factor::NaturalFactors;
use malachite_nz::natural::factorization::factor_refine::natural_factor_refine;
use malachite_nz::test_util::generators::natural_vec_gen;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_natural_factor_refine);
    register_bench!(runner, benchmark_natural_factor_refine);
}

// A factorization built from xs, whose bases share factors: the bases are the products of
// neighboring elements, cyclically, and the exponents cycle through 0, 1, and 2.
fn factors_from_vec(xs: &[Natural]) -> NaturalFactors {
    let len = xs.len();
    NaturalFactors {
        factors: (0..len)
            .map(|i| (&xs[i] * &xs[(i + 1) % len], (i % 3) as u64))
            .collect(),
    }
}

fn demo_natural_factor_refine(gm: GenMode, config: &GenConfig, limit: usize) {
    for xs in natural_vec_gen().get(gm, config).take(limit) {
        let factors = factors_from_vec(&xs);
        let input = factors
            .factors
            .iter()
            .map(|(b, e)| format!("({b}, {e})"))
            .join(", ");
        let out = match natural_factor_refine(&factors) {
            None => "None".to_string(),
            Some(refined) => format!("Some({})", factors_string(&refined)),
        };
        println!("natural_factor_refine([{input}]) = {out}");
    }
}

fn benchmark_natural_factor_refine(gm: GenMode, config: &GenConfig, limit: usize, file_name: &str) {
    run_benchmark(
        "natural_factor_refine(&NaturalFactors)",
        BenchmarkType::Single,
        natural_vec_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &vec_len_bucketer(),
        &mut [("Malachite", &mut |xs| {
            no_out!(natural_factor_refine(&factors_from_vec(&xs)));
        })],
    );
}
