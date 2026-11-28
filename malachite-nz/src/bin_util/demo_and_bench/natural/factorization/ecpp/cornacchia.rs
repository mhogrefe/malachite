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
use malachite_nz::natural::factorization::ecpp::cornacchia::cornacchia;
use malachite_nz::test_util::bench::bucketers::triple_1_natural_bit_bucketer;
use malachite_nz::test_util::generators::ecpp_cornacchia_gen;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_ecpp_cornacchia);
    register_bench!(runner, benchmark_ecpp_cornacchia);
}

// The output names FLINT's function, as the FLINT oracle's ecpp_cornacchia mode expects.
fn demo_ecpp_cornacchia(gm: GenMode, config: &GenConfig, limit: usize) {
    for (n, d, sqrt_d) in ecpp_cornacchia_gen().get(gm, config).take(limit) {
        println!(
            "ecpp_cornacchia({n}, {d}, {sqrt_d}) = {:?}",
            cornacchia(&n, d, &sqrt_d)
        );
    }
}

fn benchmark_ecpp_cornacchia(gm: GenMode, config: &GenConfig, limit: usize, file_name: &str) {
    run_benchmark(
        "cornacchia(&Natural, i64, &Natural)",
        BenchmarkType::Single,
        ecpp_cornacchia_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_natural_bit_bucketer("n"),
        &mut [("Malachite", &mut |(n, d, sqrt_d)| {
            std::hint::black_box(cornacchia(&n, d, &sqrt_d));
        })],
    );
}
