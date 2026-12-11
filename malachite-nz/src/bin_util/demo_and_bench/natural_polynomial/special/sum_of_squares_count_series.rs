// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::polynomial::special::traits::SumOfSquaresCountSeries;
use malachite_base::test_util::bench::bucketers::unsigned_direct_bucketer;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::generators::unsigned_gen_var_5;
use malachite_base::test_util::runner::Runner;
use malachite_nz::natural_polynomial::NaturalPolynomial;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_natural_polynomial_sum_of_squares_count_series);
    register_bench!(
        runner,
        benchmark_natural_polynomial_sum_of_squares_count_series
    );
}

// The numbers of squares k tried for each length: each case of the algorithm, and a few more.
const KS: [u64; 10] = [0, 1, 2, 3, 4, 5, 6, 7, 12, 24];

fn demo_natural_polynomial_sum_of_squares_count_series(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for len in unsigned_gen_var_5::<u64>().get(gm, config).take(limit) {
        for k in KS {
            println!(
                "sum_of_squares_count_series({k}, {len}) = {}",
                NaturalPolynomial::sum_of_squares_count_series(k, len)
            );
        }
    }
}

fn benchmark_natural_polynomial_sum_of_squares_count_series(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "NaturalPolynomial::sum_of_squares_count_series(6, u64)",
        BenchmarkType::Single,
        unsigned_gen_var_5::<u64>().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &unsigned_direct_bucketer(),
        &mut [("Malachite", &mut |len| {
            no_out!(NaturalPolynomial::sum_of_squares_count_series(6, len));
        })],
    );
}
