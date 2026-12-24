// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::conversion::traits::IsGaussianInteger;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_float::test_util::bench::bucketers::complex_big_exponent_float_complexity_bucketer;
use malachite_float::test_util::generators::complex_big_exponent_float_gen;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_complex_big_exponent_float_is_gaussian_integer);
    register_demo!(
        runner,
        demo_complex_big_exponent_float_is_gaussian_integer_debug
    );

    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_is_gaussian_integer
    );
}

fn demo_complex_big_exponent_float_is_gaussian_integer(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        if x.is_gaussian_integer() {
            println!("{x} is a Gaussian integer");
        } else {
            println!("{x} is not a Gaussian integer");
        }
    }
}

fn demo_complex_big_exponent_float_is_gaussian_integer_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        if x.is_gaussian_integer() {
            println!("{x:#x} is a Gaussian integer");
        } else {
            println!("{x:#x} is not a Gaussian integer");
        }
    }
}

fn benchmark_complex_big_exponent_float_is_gaussian_integer(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat.is_gaussian_integer()",
        BenchmarkType::Single,
        complex_big_exponent_float_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &complex_big_exponent_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |x| {
            no_out!(x.is_gaussian_integer());
        })],
    );
}
