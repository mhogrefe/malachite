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
use malachite_nz::test_util::generators::ecpp_scan_gen;
use malachite_nz::test_util::natural::factorization::ecpp::ecpp_scan_candidates;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_ecpp_scan);
    register_bench!(runner, benchmark_ecpp_scan);
}

// The output names the FLINT oracle's ecpp_scan mode, which it expects: the first k candidates
// (D, m, q) of the discriminant search for n.
fn demo_ecpp_scan(gm: GenMode, config: &GenConfig, limit: usize) {
    for (n, k) in ecpp_scan_gen().get(gm, config).take(limit) {
        let cs = ecpp_scan_candidates(&n, k);
        println!(
            "ecpp_scan({n}, {k}) = [{}]",
            cs.iter()
                .map(|(d, m, q)| format!("({d}, {m}, {q})"))
                .join(", ")
        );
    }
}

fn benchmark_ecpp_scan(gm: GenMode, config: &GenConfig, limit: usize, file_name: &str) {
    run_benchmark(
        "ecpp_scan_candidates(&Natural, usize)",
        BenchmarkType::Single,
        ecpp_scan_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &Bucketer {
            bucketing_function: &|(n, _)| usize::exact_from(n.significant_bits()),
            bucketing_label: "n.significant_bits()".to_string(),
        },
        &mut [("Malachite", &mut |(n, k)| {
            std::hint::black_box(ecpp_scan_candidates(&n, k));
        })],
    );
}
