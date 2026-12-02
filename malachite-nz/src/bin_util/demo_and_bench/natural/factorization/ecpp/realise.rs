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
use malachite_nz::natural::factorization::ecpp::candidate::EcppSearch;
use malachite_nz::natural::factorization::ecpp::realise::realise;
use malachite_nz::natural::factorization::ecpp::rng::EcppRng;
use malachite_nz::test_util::generators::ecpp_realise_gen;
use malachite_nz::test_util::natural::factorization::ecpp::candidate_string;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_ecpp_realise);
    register_bench!(runner, benchmark_ecpp_realise);
}

// The output names the FLINT oracle's ecpp_realise mode, which it expects: Found(a, b, x, y) for a
// step, whose n, D, m, and q are those of the input.
fn demo_ecpp_realise(gm: GenMode, config: &GenConfig, limit: usize) {
    for (c, n, seed) in ecpp_realise_gen().get(gm, config).take(limit) {
        let x = match realise(&n, &c, &mut EcppRng::new(seed)) {
            EcppSearch::Found(s) => format!("Found({}, {}, {}, {})", s.a, s.b, s.x, s.y),
            EcppSearch::NotFound => "NotFound".to_string(),
            EcppSearch::Composite => "Composite".to_string(),
        };
        println!("ecpp_realise({}, {n}, {seed}) = {x}", candidate_string(&c));
    }
}

fn benchmark_ecpp_realise(gm: GenMode, config: &GenConfig, limit: usize, file_name: &str) {
    run_benchmark(
        "realise(&Natural, &EcppCandidate, &mut EcppRng)",
        BenchmarkType::Single,
        ecpp_realise_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &Bucketer {
            bucketing_function: &|(_, n, _)| usize::exact_from(n.significant_bits()),
            bucketing_label: "n.significant_bits()".to_string(),
        },
        &mut [("Malachite", &mut |(c, n, seed)| {
            std::hint::black_box(realise(&n, &c, &mut EcppRng::new(seed)));
        })],
    );
}
