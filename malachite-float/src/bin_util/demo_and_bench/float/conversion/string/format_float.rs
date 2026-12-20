// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::gmp_format;
use malachite_base::strings::gmp_format::GmpFormatArg;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_float::ComparableFloatRef;
use malachite_float::test_util::bench::bucketers::pair_1_float_complexity_bucketer;
use malachite_float::test_util::generators::float_string_pair_gen_var_1;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_gmp_format_float);
    register_demo!(runner, demo_float_gmp_format_str);
    register_demo!(runner, demo_float_gmp_format_str_debug);
    register_bench!(runner, benchmark_float_gmp_format_str);
}

fn demo_float_gmp_format_str(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, s) in float_string_pair_gen_var_1().get(gm, config).take(limit) {
        match x.gmp_format_str(&s) {
            Some(t) => println!("({x}).gmp_format_str({s:?}) = {t:?}"),
            None => println!("({x}).gmp_format_str({s:?}) = None"),
        }
    }
}

fn demo_float_gmp_format_str_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, s) in float_string_pair_gen_var_1().get(gm, config).take(limit) {
        let cx = ComparableFloatRef(&x);
        match x.gmp_format_str(&s) {
            Some(t) => println!("({cx:#x}).gmp_format_str({s:?}) = {t:?}"),
            None => println!("({cx:#x}).gmp_format_str({s:?}) = None"),
        }
    }
}

fn benchmark_float_gmp_format_str(gm: GenMode, config: &GenConfig, limit: usize, file_name: &str) {
    run_benchmark(
        "Float.gmp_format_str(&str)",
        BenchmarkType::Single,
        float_string_pair_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(x, s)| {
            no_out!(x.gmp_format_str(&s));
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
