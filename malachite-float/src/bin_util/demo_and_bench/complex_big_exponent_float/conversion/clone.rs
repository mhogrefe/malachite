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
use malachite_float::test_util::bench::bucketers::{
    complex_big_exponent_float_complexity_bucketer,
    pair_complex_big_exponent_float_max_complexity_bucketer,
};
use malachite_float::test_util::generators::{
    complex_big_exponent_float_gen, complex_big_exponent_float_pair_gen,
};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_complex_big_exponent_float_clone);
    register_demo!(runner, demo_complex_big_exponent_float_clone_debug);
    register_demo!(runner, demo_complex_big_exponent_float_clone_from);
    register_demo!(runner, demo_complex_big_exponent_float_clone_from_debug);

    register_bench!(runner, benchmark_complex_big_exponent_float_clone);
    register_bench!(runner, benchmark_complex_big_exponent_float_clone_from);
}

fn demo_complex_big_exponent_float_clone(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        let y = x.clone();
        println!("clone({x}) = {y}");
    }
}

fn demo_complex_big_exponent_float_clone_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        let y = x.clone();
        println!("clone({x:#x}) = {y:#x}");
    }
}

fn demo_complex_big_exponent_float_clone_from(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, y) in complex_big_exponent_float_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        x.clone_from(&y);
        println!("x := {x_old}; x.clone_from({y}); x = {x}");
    }
}

fn demo_complex_big_exponent_float_clone_from_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, y) in complex_big_exponent_float_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        x.clone_from(&y);
        println!("x := {x_old:#x}; x.clone_from({y:#x}); x = {x:#x}");
    }
}

#[allow(clippy::redundant_clone, unused_must_use)]
fn benchmark_complex_big_exponent_float_clone(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat.clone()",
        BenchmarkType::Single,
        complex_big_exponent_float_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &complex_big_exponent_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |x| {
            no_out!(x.clone());
        })],
    );
}

fn benchmark_complex_big_exponent_float_clone_from(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat.clone_from(&ComplexBigExponentFloat)",
        BenchmarkType::Single,
        complex_big_exponent_float_pair_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_complex_big_exponent_float_max_complexity_bucketer("x", "y"),
        &mut [("Malachite", &mut |(mut x, y)| {
            no_out!(x.clone_from(&y));
        })],
    );
}
