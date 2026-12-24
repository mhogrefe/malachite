// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::hash::hash;
use malachite_base::test_util::runner::Runner;
use malachite_float::complex_big_exponent_float::{
    ComparableComplexBigExponentFloat, ComparableComplexBigExponentFloatRef,
};
use malachite_float::test_util::bench::bucketers::complex_big_exponent_float_complexity_bucketer;
use malachite_float::test_util::generators::complex_big_exponent_float_gen;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_comparable_complex_big_exponent_float_hash);
    register_demo!(
        runner,
        demo_comparable_complex_big_exponent_float_hash_debug
    );
    register_demo!(runner, demo_comparable_complex_big_exponent_float_ref_hash);
    register_demo!(
        runner,
        demo_comparable_complex_big_exponent_float_ref_hash_debug
    );

    register_bench!(
        runner,
        benchmark_comparable_complex_big_exponent_float_hash_evaluation_strategy
    );
}

fn demo_comparable_complex_big_exponent_float_hash(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        let h = hash(&ComparableComplexBigExponentFloat(x.clone()));
        println!("hash({x}) = {h}");
    }
}

fn demo_comparable_complex_big_exponent_float_hash_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        let h = hash(&ComparableComplexBigExponentFloat(x.clone()));
        println!("hash({x:#x}) = {h}");
    }
}

fn demo_comparable_complex_big_exponent_float_ref_hash(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        let h = hash(&ComparableComplexBigExponentFloatRef(&x));
        println!("hash({x}) = {h}");
    }
}

fn demo_comparable_complex_big_exponent_float_ref_hash_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        let h = hash(&ComparableComplexBigExponentFloatRef(&x));
        println!("hash({x:#x}) = {h}");
    }
}

fn benchmark_comparable_complex_big_exponent_float_hash_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "hash(&ComparableComplexBigExponentFloat)",
        BenchmarkType::EvaluationStrategy,
        complex_big_exponent_float_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &complex_big_exponent_float_complexity_bucketer("x"),
        &mut [
            ("ComparableComplexBigExponentFloat", &mut |x| {
                no_out!(hash(&ComparableComplexBigExponentFloat(x)));
            }),
            ("ComparableComplexBigExponentFloatRef", &mut |x| {
                no_out!(hash(&ComparableComplexBigExponentFloatRef(&x)));
            }),
        ],
    );
}
