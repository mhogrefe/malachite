// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::conversion::traits::ImaginaryFrom;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_float::test_util::bench::bucketers::float_complexity_bucketer;
use malachite_float::test_util::generators::float_gen;
use malachite_float::{ComparableComplexFloatRef, ComparableFloatRef, ComplexFloat};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_complex_float_imaginary_from_float);
    register_demo!(runner, demo_complex_float_imaginary_from_float_debug);

    register_bench!(runner, benchmark_complex_float_imaginary_from_float);
}

fn demo_complex_float_imaginary_from_float(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in float_gen().get(gm, config).take(limit) {
        let y = ComplexFloat::imaginary_from(x.clone());
        println!("ComplexFloat::imaginary_from({x}) = {y}");
    }
}

fn demo_complex_float_imaginary_from_float_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in float_gen().get(gm, config).take(limit) {
        let y = ComplexFloat::imaginary_from(x.clone());
        println!(
            "ComplexFloat::imaginary_from({:#x}) = {:#x}",
            ComparableFloatRef(&x),
            ComparableComplexFloatRef(&y)
        );
    }
}

fn benchmark_complex_float_imaginary_from_float(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat::imaginary_from(Float)",
        BenchmarkType::Single,
        float_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |x| {
            no_out!(ComplexFloat::imaginary_from(x));
        })],
    );
}
