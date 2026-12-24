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
use malachite_float::test_util::bench::bucketers::complex_float_complexity_bucketer;
use malachite_float::test_util::generators::complex_float_gen;
use malachite_float::{ComparableComplexFloat, ComparableComplexFloatRef};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_comparable_complex_float_hash);
    register_demo!(runner, demo_comparable_complex_float_hash_debug);
    register_demo!(runner, demo_comparable_complex_float_ref_hash);
    register_demo!(runner, demo_comparable_complex_float_ref_hash_debug);

    register_bench!(
        runner,
        benchmark_comparable_complex_float_hash_evaluation_strategy
    );
}

fn demo_comparable_complex_float_hash(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_float_gen().get(gm, config).take(limit) {
        let h = hash(&ComparableComplexFloat(x.clone()));
        println!("hash({x}) = {h}");
    }
}

fn demo_comparable_complex_float_hash_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_float_gen().get(gm, config).take(limit) {
        let h = hash(&ComparableComplexFloat(x.clone()));
        println!("hash({:#x}) = {h}", ComparableComplexFloatRef(&x));
    }
}

fn demo_comparable_complex_float_ref_hash(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_float_gen().get(gm, config).take(limit) {
        let h = hash(&ComparableComplexFloatRef(&x));
        println!("hash({x}) = {h}");
    }
}

fn demo_comparable_complex_float_ref_hash_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_float_gen().get(gm, config).take(limit) {
        let h = hash(&ComparableComplexFloatRef(&x));
        println!("hash({:#x}) = {h}", ComparableComplexFloatRef(&x));
    }
}

fn benchmark_comparable_complex_float_hash_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "hash(&ComparableComplexFloat)",
        BenchmarkType::EvaluationStrategy,
        complex_float_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &complex_float_complexity_bucketer("x"),
        &mut [
            ("ComparableComplexFloat", &mut |x| {
                no_out!(hash(&ComparableComplexFloat(x)));
            }),
            ("ComparableComplexFloatRef", &mut |x| {
                no_out!(hash(&ComparableComplexFloatRef(&x)));
            }),
        ],
    );
}
