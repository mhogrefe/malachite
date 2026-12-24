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
use malachite_float::test_util::bench::bucketers::pair_complex_float_max_complexity_bucketer;
use malachite_float::test_util::generators::{complex_float_gen, complex_float_pair_gen};
use malachite_float::{
    ComparableComplexFloatRef, ComplexFloat, PolarComparableComplexFloat,
    PolarComparableComplexFloatRef,
};
use std::cmp::Ordering::*;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_polar_comparable_complex_float_cmp);
    register_demo!(runner, demo_polar_comparable_complex_float_cmp_debug);
    register_demo!(runner, demo_polar_comparable_complex_float_ref_cmp);
    register_demo!(runner, demo_polar_comparable_complex_float_ref_cmp_debug);
    register_demo!(runner, demo_polar_comparable_complex_float_ref_cmp_negative);
    register_demo!(
        runner,
        demo_polar_comparable_complex_float_ref_cmp_negative_debug
    );

    register_bench!(
        runner,
        benchmark_polar_comparable_complex_float_cmp_evaluation_strategy
    );
}

fn demo_polar_comparable_complex_float_cmp(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y) in complex_float_pair_gen().get(gm, config).take(limit) {
        match PolarComparableComplexFloat(x.clone()).cmp(&PolarComparableComplexFloat(y.clone())) {
            Less => {
                println!("{x} < {y}");
            }
            Equal => {
                println!("{x} = {y}");
            }
            Greater => {
                println!("{x} > {y}");
            }
        }
    }
}

fn demo_polar_comparable_complex_float_cmp_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y) in complex_float_pair_gen().get(gm, config).take(limit) {
        match PolarComparableComplexFloat(x.clone()).cmp(&PolarComparableComplexFloat(y.clone())) {
            Less => {
                println!(
                    "{:#x} < {:#x}",
                    ComparableComplexFloatRef(&x),
                    ComparableComplexFloatRef(&y)
                );
            }
            Equal => {
                println!(
                    "{:#x} = {:#x}",
                    ComparableComplexFloatRef(&x),
                    ComparableComplexFloatRef(&y)
                );
            }
            Greater => {
                println!(
                    "{:#x} > {:#x}",
                    ComparableComplexFloatRef(&x),
                    ComparableComplexFloatRef(&y)
                );
            }
        }
    }
}

fn demo_polar_comparable_complex_float_ref_cmp(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y) in complex_float_pair_gen().get(gm, config).take(limit) {
        match PolarComparableComplexFloatRef(&x).cmp(&PolarComparableComplexFloatRef(&y)) {
            Less => {
                println!("{x} < {y}");
            }
            Equal => {
                println!("{x} = {y}");
            }
            Greater => {
                println!("{x} > {y}");
            }
        }
    }
}

fn demo_polar_comparable_complex_float_ref_cmp_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y) in complex_float_pair_gen().get(gm, config).take(limit) {
        match PolarComparableComplexFloatRef(&x).cmp(&PolarComparableComplexFloatRef(&y)) {
            Less => {
                println!(
                    "{:#x} < {:#x}",
                    ComparableComplexFloatRef(&x),
                    ComparableComplexFloatRef(&y)
                );
            }
            Equal => {
                println!(
                    "{:#x} = {:#x}",
                    ComparableComplexFloatRef(&x),
                    ComparableComplexFloatRef(&y)
                );
            }
            Greater => {
                println!(
                    "{:#x} > {:#x}",
                    ComparableComplexFloatRef(&x),
                    ComparableComplexFloatRef(&y)
                );
            }
        }
    }
}

fn demo_polar_comparable_complex_float_ref_cmp_negative(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_float_gen().get(gm, config).take(limit) {
        let y = ComplexFloat {
            real: -&x.real,
            imaginary: -&x.imaginary,
        };
        match PolarComparableComplexFloatRef(&x).cmp(&PolarComparableComplexFloatRef(&y)) {
            Less => {
                println!("{x} < {y}");
            }
            Equal => {
                println!("{x} = {y}");
            }
            Greater => {
                println!("{x} > {y}");
            }
        }
    }
}

fn demo_polar_comparable_complex_float_ref_cmp_negative_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_float_gen().get(gm, config).take(limit) {
        let y = ComplexFloat {
            real: -&x.real,
            imaginary: -&x.imaginary,
        };
        match PolarComparableComplexFloatRef(&x).cmp(&PolarComparableComplexFloatRef(&y)) {
            Less => {
                println!(
                    "{:#x} < {:#x}",
                    ComparableComplexFloatRef(&x),
                    ComparableComplexFloatRef(&y)
                );
            }
            Equal => {
                println!(
                    "{:#x} = {:#x}",
                    ComparableComplexFloatRef(&x),
                    ComparableComplexFloatRef(&y)
                );
            }
            Greater => {
                println!(
                    "{:#x} > {:#x}",
                    ComparableComplexFloatRef(&x),
                    ComparableComplexFloatRef(&y)
                );
            }
        }
    }
}

#[allow(unused_must_use)]
fn benchmark_polar_comparable_complex_float_cmp_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "PolarComparableComplexFloat.cmp(&PolarComparableComplexFloat)",
        BenchmarkType::EvaluationStrategy,
        complex_float_pair_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_complex_float_max_complexity_bucketer("x", "y"),
        &mut [
            ("PolarComparableComplexFloat", &mut |(x, y)| {
                no_out!(PolarComparableComplexFloat(x).cmp(&PolarComparableComplexFloat(y)));
            }),
            ("PolarComparableComplexFloatRef", &mut |(x, y)| {
                no_out!(
                    PolarComparableComplexFloatRef(&x).cmp(&PolarComparableComplexFloatRef(&y))
                );
            }),
        ],
    );
}
