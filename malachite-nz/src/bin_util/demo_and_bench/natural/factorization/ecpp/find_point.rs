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
use malachite_nz::natural::factorization::ecpp::find_point::find_point;
use malachite_nz::natural::factorization::ecpp::rng::EcppRng;
use malachite_nz::test_util::generators::ecpp_find_point_gen;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_ecpp_find_point);
    register_bench!(runner, benchmark_ecpp_find_point);
}

// The output names the FLINT oracle's ecpp_find_point mode, which it expects.
fn demo_ecpp_find_point(gm: GenMode, config: &GenConfig, limit: usize) {
    for (a, b, q, k, n, seed) in ecpp_find_point_gen().get(gm, config).take(limit) {
        let x = find_point(&a, &b, &q, &k, &n, &mut EcppRng::new(seed));
        println!("ecpp_find_point({a}, {b}, {q}, {k}, {n}, {seed}) = {x:?}");
    }
}

fn benchmark_ecpp_find_point(gm: GenMode, config: &GenConfig, limit: usize, file_name: &str) {
    run_benchmark(
        "find_point(&Natural, &Natural, &Natural, &Natural, &Natural, &mut EcppRng)",
        BenchmarkType::Single,
        ecpp_find_point_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &Bucketer {
            bucketing_function: &|(_, _, _, _, n, _)| usize::exact_from(n.significant_bits()),
            bucketing_label: "n.significant_bits()".to_string(),
        },
        &mut [("Malachite", &mut |(a, b, q, k, n, seed)| {
            std::hint::black_box(find_point(&a, &b, &q, &k, &n, &mut EcppRng::new(seed)));
        })],
    );
}
