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
use malachite_nz::natural::factorization::ecpp::root_radicals::root_radicals;
use malachite_nz::test_util::generators::ecpp_root_radicals_gen;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_ecpp_root_radicals);
    register_bench!(runner, benchmark_ecpp_root_radicals);
}

// The output names the FLINT oracle's ecpp_root_radicals mode, which it expects.
fn demo_ecpp_root_radicals(gm: GenMode, config: &GenConfig, limit: usize) {
    for (f, n, seed) in ecpp_root_radicals_gen().get(gm, config).take(limit) {
        let x = root_radicals(&f, &n, &mut EcppRng::new(seed));
        println!("ecpp_root_radicals({f}, {n}, {seed}) = {x:?}");
    }
}

fn benchmark_ecpp_root_radicals(gm: GenMode, config: &GenConfig, limit: usize, file_name: &str) {
    run_benchmark(
        "root_radicals(&NaturalPolynomial, &Natural, &mut EcppRng)",
        BenchmarkType::Single,
        ecpp_root_radicals_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &Bucketer {
            bucketing_function: &|(_, n, _)| usize::exact_from(n.significant_bits()),
            bucketing_label: "n.significant_bits()".to_string(),
        },
        &mut [("Malachite", &mut |(f, n, seed)| {
            std::hint::black_box(root_radicals(&f, &n, &mut EcppRng::new(seed)));
        })],
    );
}
