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
    register_demo!(runner, demo_gaussian_rational_numerator_ref);
    register_demo!(runner, demo_gaussian_rational_denominator_ref);
    register_demo!(
        runner,
        demo_gaussian_rational_into_numerator_and_denominator
    );

    register_bench!(
        runner,
        benchmark_gaussian_rational_to_numerator_and_denominator_evaluation_strategy
    );
}

fn demo_gaussian_rational_numerator_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in gaussian_rational_gen().get(gm, config).take(limit) {
        println!("({}).numerator_ref() = {}", x, x.numerator_ref());
    }
}

fn demo_gaussian_rational_denominator_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in gaussian_rational_gen().get(gm, config).take(limit) {
        println!("({}).denominator_ref() = {}", x, x.denominator_ref());
    }
}

fn demo_gaussian_rational_into_numerator_and_denominator(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in gaussian_rational_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (n, d) = x.into_numerator_and_denominator();
        println!("({x_old}).into_numerator_and_denominator() = ({n}, {d})");
    }
}

fn benchmark_gaussian_rational_to_numerator_and_denominator_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "GaussianRational.into_numerator_and_denominator()",
        BenchmarkType::EvaluationStrategy,
        gaussian_rational_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &gaussian_rational_bit_bucketer("x"),
        &mut [
            (
                "GaussianRational.into_numerator_and_denominator()",
                &mut |x| {
                    no_out!(x.into_numerator_and_denominator());
                },
            ),
            (
                "(numerator_ref().clone(), denominator_ref().clone())",
                &mut |x| no_out!((x.numerator_ref().clone(), x.denominator_ref().clone())),
            ),
        ],
    );
}
