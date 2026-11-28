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
use malachite_nz::natural::factorization::ecpp::fixed_exp::complex_exp;
use malachite_nz::test_util::generators::ecpp_complex_exp_gen;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_ecpp_complex_exp);
    register_bench!(runner, benchmark_ecpp_complex_exp);
}

// The input and output are real and imaginary mantissas at precision p; the FLINT oracle's
// ecpp_complex_exp mode checks the output against acb_exp.
fn demo_ecpp_complex_exp(gm: GenMode, config: &GenConfig, limit: usize) {
    for (z, p) in ecpp_complex_exp_gen().get(gm, config).take(limit) {
        let e = complex_exp(&z, p);
        println!(
            "ecpp_complex_exp({}, {}, {p}) = ({}, {})",
            z.real, z.imaginary, e.real, e.imaginary
        );
    }
}

fn benchmark_ecpp_complex_exp(gm: GenMode, config: &GenConfig, limit: usize, file_name: &str) {
    run_benchmark(
        "complex_exp(&GaussianInteger, u64)",
        BenchmarkType::Single,
        ecpp_complex_exp_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &Bucketer {
            bucketing_function: &|(_, p)| usize::exact_from(*p),
            bucketing_label: "p".to_string(),
        },
        &mut [("Malachite", &mut |(z, p)| {
            std::hint::black_box(complex_exp(&z, p));
        })],
    );
}
