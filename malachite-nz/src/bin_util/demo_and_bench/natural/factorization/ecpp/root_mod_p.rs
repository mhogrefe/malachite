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
use malachite_nz::natural::factorization::ecpp::rng::EcppRng;
use malachite_nz::natural::factorization::ecpp::root_mod_p::root_mod_p;
use malachite_nz::test_util::generators::ecpp_root_mod_p_gen;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_ecpp_root_mod_p);
    register_bench!(runner, benchmark_ecpp_root_mod_p);
}

// The output names the FLINT oracle's ecpp_root_mod_p mode, which it expects.
fn demo_ecpp_root_mod_p(gm: GenMode, config: &GenConfig, limit: usize) {
    for (z, p, n, seed) in ecpp_root_mod_p_gen().get(gm, config).take(limit) {
        let x = root_mod_p(&z, p, &n, &mut EcppRng::new(seed));
        println!("ecpp_root_mod_p({z}, {p}, {n}, {seed}) = {x:?}");
    }
}

fn benchmark_ecpp_root_mod_p(gm: GenMode, config: &GenConfig, limit: usize, file_name: &str) {
    run_benchmark(
        "root_mod_p(&Natural, u64, &Natural, &mut EcppRng)",
        BenchmarkType::Single,
        ecpp_root_mod_p_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &Bucketer {
            bucketing_function: &|(_, _, n, _)| usize::exact_from(n.significant_bits()),
            bucketing_label: "n.significant_bits()".to_string(),
        },
        &mut [("Malachite", &mut |(z, p, n, seed)| {
            std::hint::black_box(root_mod_p(&z, p, &n, &mut EcppRng::new(seed)));
        })],
    );
}
