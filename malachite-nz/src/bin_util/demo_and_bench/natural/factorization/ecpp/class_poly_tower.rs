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
use malachite_nz::natural::factorization::ecpp::class_poly_tower::class_poly_tower_with_flags;
use malachite_nz::natural::factorization::ecpp::rng::EcppRng;
use malachite_nz::test_util::generators::ecpp_class_poly_tower_gen;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_ecpp_class_poly_tower);
    register_bench!(runner, benchmark_ecpp_class_poly_tower);
}

// The output names the FLINT oracle's ecpp_class_poly_tower mode, which it expects.
fn demo_ecpp_class_poly_tower(gm: GenMode, config: &GenConfig, limit: usize) {
    for (d, n, kummer, force_j, seed) in ecpp_class_poly_tower_gen().get(gm, config).take(limit) {
        let x = class_poly_tower_with_flags(d, kummer, force_j, &n, &mut EcppRng::new(seed));
        println!("ecpp_class_poly_tower({d}, {n}, {kummer}, {force_j}, {seed}) = {x:?}");
    }
}

fn benchmark_ecpp_class_poly_tower(gm: GenMode, config: &GenConfig, limit: usize, file_name: &str) {
    run_benchmark(
        "class_poly_tower_with_flags(i64, bool, bool, &Natural, &mut EcppRng)",
        BenchmarkType::Single,
        ecpp_class_poly_tower_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &Bucketer {
            bucketing_function: &|(d, _, _, _, _)| usize::exact_from(d.unsigned_abs()),
            bucketing_label: "|d|".to_string(),
        },
        &mut [("Malachite", &mut |(d, n, kummer, force_j, seed)| {
            std::hint::black_box(class_poly_tower_with_flags(
                d,
                kummer,
                force_j,
                &n,
                &mut EcppRng::new(seed),
            ));
        })],
    );
}
