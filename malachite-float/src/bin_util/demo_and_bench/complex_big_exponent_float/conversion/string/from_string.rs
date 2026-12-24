// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::generators::string_gen;
use malachite_base::test_util::runner::Runner;
use malachite_float::ComplexBigExponentFloat;
use malachite_float::test_util::bench::bucketers::{
    complex_big_exponent_float_complexity_bucketer,
    pair_1_complex_big_exponent_float_complexity_bucketer,
};
use malachite_float::test_util::generators::{
    complex_big_exponent_float_gen, complex_big_exponent_float_unsigned_pair_gen_var_1,
};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_complex_big_exponent_float_from_str);
    register_demo!(runner, demo_complex_big_exponent_float_from_str_targeted);
    register_demo!(
        runner,
        demo_complex_big_exponent_float_from_string_base_targeted
    );

    register_bench!(runner, benchmark_complex_big_exponent_float_from_str);
    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_from_string_base
    );
}

fn demo_complex_big_exponent_float_from_str(gm: GenMode, config: &GenConfig, limit: usize) {
    for s in string_gen().get(gm, config).take(limit) {
        println!(
            "ComplexBigExponentFloat::from_str({s:?}) = {:?}",
            ComplexBigExponentFloat::from_str(&s)
        );
    }
}

fn demo_complex_big_exponent_float_from_str_targeted(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        let s = x.to_string();
        println!(
            "ComplexBigExponentFloat::from_str({s:?}) = {:?}",
            ComplexBigExponentFloat::from_str(&s)
        );
    }
}

fn demo_complex_big_exponent_float_from_string_base_targeted(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, base) in complex_big_exponent_float_unsigned_pair_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let s = x.to_string_base(base);
        println!(
            "ComplexBigExponentFloat::from_string_base({base}, {s:?}) = {:?}",
            ComplexBigExponentFloat::from_string_base(base, &s)
        );
    }
}

// The string is produced inside the benchmarked function, so the time to write it is included.
fn benchmark_complex_big_exponent_float_from_str(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat::from_str(&ComplexBigExponentFloat.to_string())",
        BenchmarkType::Single,
        complex_big_exponent_float_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &complex_big_exponent_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |x| {
            no_out!(ComplexBigExponentFloat::from_str(&x.to_string()).unwrap());
        })],
    );
}

// The string is produced inside the benchmarked function, so the time to write it is included.
fn benchmark_complex_big_exponent_float_from_string_base(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat::from_string_base(u8, \
         &ComplexBigExponentFloat.to_string_base(u8))",
        BenchmarkType::Single,
        complex_big_exponent_float_unsigned_pair_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_complex_big_exponent_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(x, base)| {
            no_out!(
                ComplexBigExponentFloat::from_string_base(base, &x.to_string_base(base)).unwrap()
            );
        })],
    );
}
