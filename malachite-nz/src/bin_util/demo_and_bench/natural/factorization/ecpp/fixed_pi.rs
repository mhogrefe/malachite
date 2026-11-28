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
use malachite_nz::natural::factorization::ecpp::fixed_pi::fixed_pi;
use malachite_nz::test_util::generators::ecpp_fixed_pi_gen;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_ecpp_fixed_pi);
    register_bench!(runner, benchmark_ecpp_fixed_pi);
}

// The output is the mantissa of pi at precision p, which the FLINT oracle's ecpp_fixed_pi mode
// checks against arb_const_pi.
fn demo_ecpp_fixed_pi(gm: GenMode, config: &GenConfig, limit: usize) {
    for p in ecpp_fixed_pi_gen().get(gm, config).take(limit) {
        println!("ecpp_fixed_pi({p}) = {}", fixed_pi(p));
    }
}

fn benchmark_ecpp_fixed_pi(gm: GenMode, config: &GenConfig, limit: usize, file_name: &str) {
    run_benchmark(
        "fixed_pi(u64)",
        BenchmarkType::Single,
        ecpp_fixed_pi_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &Bucketer {
            bucketing_function: &|&p| usize::exact_from(p),
            bucketing_label: "p".to_string(),
        },
        &mut [("Malachite", &mut |p| {
            std::hint::black_box(fixed_pi(p));
        })],
    );
}
