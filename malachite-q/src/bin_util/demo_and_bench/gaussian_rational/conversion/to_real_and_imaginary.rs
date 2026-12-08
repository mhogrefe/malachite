// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_q::test_util::bench::bucketers::gaussian_rational_bit_bucketer;
use malachite_q::test_util::generators::gaussian_rational_gen;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_gaussian_rational_real);
    register_demo!(runner, demo_gaussian_rational_imaginary);
    register_demo!(runner, demo_gaussian_rational_into_real_and_imaginary);

    register_bench!(
        runner,
        benchmark_gaussian_rational_to_real_and_imaginary_evaluation_strategy
    );
}

fn demo_gaussian_rational_real(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in gaussian_rational_gen().get(gm, config).take(limit) {
        println!("({}).real() = {}", x, x.real());
    }
}

fn demo_gaussian_rational_imaginary(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in gaussian_rational_gen().get(gm, config).take(limit) {
        println!("({}).imaginary() = {}", x, x.imaginary());
    }
}

fn demo_gaussian_rational_into_real_and_imaginary(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in gaussian_rational_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (re, im) = x.into_real_and_imaginary();
        println!("({x_old}).into_real_and_imaginary() = ({re}, {im})");
    }
}

fn benchmark_gaussian_rational_to_real_and_imaginary_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "GaussianRational.into_real_and_imaginary()",
        BenchmarkType::EvaluationStrategy,
        gaussian_rational_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &gaussian_rational_bit_bucketer("x"),
        &mut [
            ("GaussianRational.into_real_and_imaginary()", &mut |x| {
                no_out!(x.into_real_and_imaginary());
            }),
            (
                "(GaussianRational.real(), GaussianRational.imaginary())",
                &mut |x| {
                    no_out!((x.real(), x.imaginary()));
                },
            ),
        ],
    );
}
