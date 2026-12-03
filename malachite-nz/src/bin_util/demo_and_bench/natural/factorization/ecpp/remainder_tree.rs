// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use itertools::Itertools;
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::test_util::bench::bucketers::Bucketer;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_nz::natural::factorization::ecpp::remainder_tree::remainder_tree;
use malachite_nz::test_util::generators::ecpp_remainder_tree_gen;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_ecpp_remainder_tree);
    register_bench!(runner, benchmark_ecpp_remainder_tree);
}

// The output names the FLINT oracle's ecpp_remainder_tree mode, which it expects.
fn demo_ecpp_remainder_tree(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, ms) in ecpp_remainder_tree_gen().get(gm, config).take(limit) {
        let rs = remainder_tree(&x, &ms);
        println!(
            "ecpp_remainder_tree({x}, [{}]) = [{}]",
            ms.iter().join(", "),
            rs.iter().join(", ")
        );
    }
}

fn benchmark_ecpp_remainder_tree(gm: GenMode, config: &GenConfig, limit: usize, file_name: &str) {
    run_benchmark(
        "remainder_tree(&Natural, &[Natural])",
        BenchmarkType::Single,
        ecpp_remainder_tree_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &Bucketer {
            bucketing_function: &|(x, _)| usize::exact_from(x.significant_bits()),
            bucketing_label: "x.significant_bits()".to_string(),
        },
        &mut [("Malachite", &mut |(x, ms)| {
            std::hint::black_box(remainder_tree(&x, &ms));
        })],
    );
}
