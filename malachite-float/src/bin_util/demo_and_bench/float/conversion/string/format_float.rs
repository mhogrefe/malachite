// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::gmp_format;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_float::ComparableFloatRef;
use malachite_float::test_util::bench::bucketers::pair_1_float_complexity_bucketer;
use malachite_float::test_util::generators::float_string_pair_gen_var_1;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_gmp_format_float);
    register_demo!(runner, demo_gmp_format_float_debug);
    register_bench!(runner, benchmark_gmp_format_float);
}

fn demo_gmp_format_float_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, s) in float_string_pair_gen_var_1().get(gm, config).take(limit) {
        let cx = ComparableFloatRef(&x);
        match gmp_format!(&s, x) {
            Some(t) => println!("gmp_format!({s:?}, {cx:#x}) = {t:?}"),
            None => println!("gmp_format!({s:?}, {cx:#x}) = None"),
        }
    }
}

fn benchmark_gmp_format_float(gm: GenMode, config: &GenConfig, limit: usize, file_name: &str) {
    run_benchmark(
        "gmp_format!(&str, Float)",
        BenchmarkType::Single,
        float_string_pair_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(x, s)| {
            no_out!(gmp_format!(&s, x));
        })],
    );
}

// The `%R` templates from the generator sweep every flag subset, rounding character, conversion,
// width, and precision through the multi-argument walker.
fn demo_gmp_format_float(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, fmt) in float_string_pair_gen_var_1().get(gm, config).take(limit) {
        println!(
            "gmp_format!({fmt:?}, {x}) = {:?}",
            gmp_format!(&*fmt, x.clone())
        );
    }
}
