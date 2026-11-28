// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::test_util::bench::bucketers::Bucketer;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_nz::natural::factorization::ecpp::eta::eta;
use malachite_nz::test_util::generators::ecpp_cm_point_gen;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_ecpp_eta);
    register_bench!(runner, benchmark_ecpp_eta);
}

// The output is the real and imaginary mantissas of the result at precision p, which the FLINT
// oracle's ecpp_eta mode checks against acb_modular_eta.
fn demo_ecpp_eta(gm: GenMode, config: &GenConfig, limit: usize) {
    for (a, b, d, p) in ecpp_cm_point_gen().get(gm, config).take(limit) {
        let z = eta(a, b, d, p);
        println!(
            "ecpp_eta({a}, {b}, {d}, {p}) = ({}, {})",
            z.real, z.imaginary
        );
    }
}

fn benchmark_ecpp_eta(gm: GenMode, config: &GenConfig, limit: usize, file_name: &str) {
    run_benchmark(
        "eta(i64, i64, i64, u64)",
        BenchmarkType::Single,
        ecpp_cm_point_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &Bucketer {
            bucketing_function: &|&(_, _, _, p)| usize::exact_from(p),
            bucketing_label: "p".to_string(),
        },
        &mut [("Malachite", &mut |(a, b, d, p)| {
            std::hint::black_box(eta(a, b, d, p));
        })],
    );
}
