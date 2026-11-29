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
use malachite_nz::natural::factorization::ecpp::hilbert_class_poly::hilbert_class_poly;
use malachite_nz::test_util::generators::ecpp_hilbert_class_poly_gen;
use malachite_nz::test_util::natural::factorization::ecpp::integer_polynomial_summary;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_ecpp_hilbert_class_poly);
    register_bench!(runner, benchmark_ecpp_hilbert_class_poly);
}

// The output is a summary of the polynomial (its degree and a hash of its coefficients), which the
// FLINT oracle's ecpp_hilbert_class_poly mode compares with that of acb_modular_hilbert_class_poly.
fn demo_ecpp_hilbert_class_poly(gm: GenMode, config: &GenConfig, limit: usize) {
    for d in ecpp_hilbert_class_poly_gen().get(gm, config).take(limit) {
        println!(
            "ecpp_hilbert_class_poly({d}) = {}",
            integer_polynomial_summary(&hilbert_class_poly(d))
        );
    }
}

fn benchmark_ecpp_hilbert_class_poly(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "hilbert_class_poly(i64)",
        BenchmarkType::Single,
        ecpp_hilbert_class_poly_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &Bucketer {
            bucketing_function: &|&d| usize::exact_from(d.unsigned_abs()),
            bucketing_label: "|d|".to_string(),
        },
        &mut [("Malachite", &mut |d| {
            std::hint::black_box(hilbert_class_poly(d));
        })],
    );
}
