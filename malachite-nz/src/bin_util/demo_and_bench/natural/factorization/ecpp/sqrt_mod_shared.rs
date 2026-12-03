// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::test_util::bench::bucketers::Bucketer;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_nz::natural::factorization::ecpp::sqrt_mod_shared::{TonelliShanks, sqrt_mod_shared};
use malachite_nz::test_util::generators::ecpp_sqrt_mod_shared_gen;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_ecpp_sqrt_mod_shared);
    register_bench!(runner, benchmark_ecpp_sqrt_mod_shared);
}

// The output names the FLINT oracle's ecpp_sqrt_mod_shared mode, which it expects.
fn demo_ecpp_sqrt_mod_shared(gm: GenMode, config: &GenConfig, limit: usize) {
    for (a, n) in ecpp_sqrt_mod_shared_gen().get(gm, config).take(limit) {
        let x = sqrt_mod_shared(&a, &TonelliShanks::new(&n), &n);
        println!("ecpp_sqrt_mod_shared({a}, {n}) = {x:?}");
    }
}

fn benchmark_ecpp_sqrt_mod_shared(gm: GenMode, config: &GenConfig, limit: usize, file_name: &str) {
    run_benchmark(
        "sqrt_mod_shared(&Natural, &TonelliShanks, &Natural)",
        BenchmarkType::Single,
        ecpp_sqrt_mod_shared_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &Bucketer {
            bucketing_function: &|(_, n)| usize::exact_from(n.significant_bits()),
            bucketing_label: "n.significant_bits()".to_string(),
        },
        &mut [("Malachite", &mut |(a, n)| {
            std::hint::black_box(sqrt_mod_shared(&a, &TonelliShanks::new(&n), &n));
        })],
    );
}
