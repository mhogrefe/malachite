// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::polynomial::special::traits::RamanujanTauSeries;
use malachite_base::test_util::bench::bucketers::unsigned_direct_bucketer;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::generators::unsigned_gen_var_5;
use malachite_base::test_util::runner::Runner;
use malachite_nz::integer_polynomial::IntegerPolynomial;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_integer_polynomial_ramanujan_tau_series);
    register_bench!(runner, benchmark_integer_polynomial_ramanujan_tau_series);
}

fn demo_integer_polynomial_ramanujan_tau_series(gm: GenMode, config: &GenConfig, limit: usize) {
    for len in unsigned_gen_var_5::<u64>().get(gm, config).take(limit) {
        println!(
            "ramanujan_tau_series({len}) = {}",
            IntegerPolynomial::ramanujan_tau_series(len)
        );
    }
}

fn benchmark_integer_polynomial_ramanujan_tau_series(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "IntegerPolynomial::ramanujan_tau_series(u64)",
        BenchmarkType::Single,
        unsigned_gen_var_5::<u64>().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &unsigned_direct_bucketer(),
        &mut [("Malachite", &mut |len| {
            no_out!(IntegerPolynomial::ramanujan_tau_series(len));
        })],
    );
}
