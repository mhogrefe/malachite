// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::arithmetic::traits::IsUnit;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_float::test_util::bench::bucketers::complex_big_exponent_float_complexity_bucketer;
use malachite_float::test_util::generators::complex_big_exponent_float_gen;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_complex_big_exponent_float_is_unit);
    register_demo!(runner, demo_complex_big_exponent_float_is_unit_debug);

    register_bench!(runner, benchmark_complex_big_exponent_float_is_unit);
}

fn demo_complex_big_exponent_float_is_unit(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        if x.is_unit() {
            println!("{x} is a unit");
        } else {
            println!("{x} is not a unit");
        }
    }
}

fn demo_complex_big_exponent_float_is_unit_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        if x.is_unit() {
            println!("{x:#x} is a unit");
        } else {
            println!("{x:#x} is not a unit");
        }
    }
}

fn benchmark_complex_big_exponent_float_is_unit(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat.is_unit()",
        BenchmarkType::Single,
        complex_big_exponent_float_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &complex_big_exponent_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |x| {
            no_out!(x.is_unit());
        })],
    );
}
