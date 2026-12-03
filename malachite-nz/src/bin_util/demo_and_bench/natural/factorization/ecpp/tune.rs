// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::test_util::bench::bucketers::Bucketer;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_nz::natural::factorization::ecpp::tune::ecpp_tune;
use malachite_nz::test_util::generators::ecpp_tune_gen;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_ecpp_tune);
    register_bench!(runner, benchmark_ecpp_tune);
}

// The output names the FLINT oracle's ecpp_tune mode, which it expects.
fn demo_ecpp_tune(gm: GenMode, config: &GenConfig, limit: usize) {
    for bits in ecpp_tune_gen().get(gm, config).take(limit) {
        let (pmax, hmax, tdivexp) = ecpp_tune(bits);
        println!("ecpp_tune({bits}) = ({pmax}, {hmax}, {tdivexp})");
    }
}

fn benchmark_ecpp_tune(gm: GenMode, config: &GenConfig, limit: usize, file_name: &str) {
    run_benchmark(
        "ecpp_tune(i64)",
        BenchmarkType::Single,
        ecpp_tune_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &Bucketer {
            bucketing_function: &|&bits| usize::try_from(bits).unwrap(),
            bucketing_label: "bits".to_string(),
        },
        &mut [("Malachite", &mut |bits| {
            std::hint::black_box(ecpp_tune(bits));
        })],
    );
}
