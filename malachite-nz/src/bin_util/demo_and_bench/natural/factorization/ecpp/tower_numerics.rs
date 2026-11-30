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
use malachite_nz::natural::factorization::ecpp::tower_numerics::tower_numerics;
use malachite_nz::test_util::generators::ecpp_tower_numerics_gen;
use malachite_nz::test_util::natural::factorization::ecpp::tower_numerics_summary;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_ecpp_tower_numerics);
    register_bench!(runner, benchmark_ecpp_tower_numerics);
}

// The output names the FLINT oracle's ecpp_tower_numerics mode, which it expects.
fn demo_ecpp_tower_numerics(gm: GenMode, config: &GenConfig, limit: usize) {
    for (d, kummer, force_j) in ecpp_tower_numerics_gen().get(gm, config).take(limit) {
        println!(
            "ecpp_tower_numerics({d}, {kummer}, {force_j}) = {}",
            tower_numerics_summary(&tower_numerics(d, kummer, force_j))
        );
    }
}

fn benchmark_ecpp_tower_numerics(gm: GenMode, config: &GenConfig, limit: usize, file_name: &str) {
    run_benchmark(
        "tower_numerics(i64, bool, bool)",
        BenchmarkType::Single,
        ecpp_tower_numerics_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &Bucketer {
            bucketing_function: &|&(d, _, _)| usize::exact_from(d.unsigned_abs()),
            bucketing_label: "|d|".to_string(),
        },
        &mut [("Malachite", &mut |(d, kummer, force_j)| {
            std::hint::black_box(tower_numerics(d, kummer, force_j));
        })],
    );
}
