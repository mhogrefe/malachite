// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::unsigneds::PrimitiveUnsigned;
use malachite_base::num::factorization::traits::CheckedSumOfSquaresCount;
use malachite_base::test_util::bench::bucketers::unsigned_bit_bucketer;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::generators::unsigned_gen_var_5;
use malachite_base::test_util::runner::Runner;

pub(crate) fn register(runner: &mut Runner) {
    register_unsigned_demos!(runner, demo_checked_sum_of_squares_count);
    register_unsigned_benches!(runner, benchmark_checked_sum_of_squares_count);
}

// The numbers of squares k tried for each n: each case of the algorithm, and a few series cases.
const KS: [u64; 11] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 12, 24];

// For k = 3 and k = 5 the time taken grows with sqrt(n), and for k >= 6 with n, so n is kept small.
fn demo_checked_sum_of_squares_count<
    T: CheckedSumOfSquaresCount<Output = T> + PrimitiveUnsigned,
>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for n in unsigned_gen_var_5::<T>().get(gm, config).take(limit) {
        for k in KS {
            println!(
                "checked_sum_of_squares_count::<{}>({n}, {k}) = {:?}",
                T::NAME,
                n.checked_sum_of_squares_count(k)
            );
        }
    }
}

fn benchmark_checked_sum_of_squares_count<
    T: CheckedSumOfSquaresCount<Output = T> + PrimitiveUnsigned,
>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        &format!("{}.checked_sum_of_squares_count(4)", T::NAME),
        BenchmarkType::Single,
        unsigned_gen_var_5::<T>().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &unsigned_bit_bucketer(),
        &mut [("Malachite", &mut |n| {
            no_out!(n.checked_sum_of_squares_count(4));
        })],
    );
}
