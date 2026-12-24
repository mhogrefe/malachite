// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::strings::latex::ToLatex;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_float::test_util::bench::bucketers::complex_big_exponent_float_complexity_bucketer;
use malachite_float::test_util::generators::complex_big_exponent_float_gen;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_complex_big_exponent_float_to_latex_string);

    register_bench!(runner, benchmark_complex_big_exponent_float_to_latex_string);
}

fn demo_complex_big_exponent_float_to_latex_string(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        println!("({x}).to_latex_string() = {}", x.to_latex_string());
    }
}

fn benchmark_complex_big_exponent_float_to_latex_string(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat.to_latex_string()",
        BenchmarkType::Single,
        complex_big_exponent_float_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &complex_big_exponent_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |x| {
            no_out!(x.to_latex_string());
        })],
    );
}
