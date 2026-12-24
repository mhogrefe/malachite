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
use malachite_float::test_util::bench::bucketers::{
    complex_float_complexity_bucketer, pair_1_complex_float_complexity_bucketer,
};
use malachite_float::test_util::generators::{
    complex_float_gen, complex_float_unsigned_pair_gen_var_1,
};
use malachite_float::{ComparableComplexFloat, ComplexFloat};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_complex_float_from_str);
    register_demo!(runner, demo_complex_float_from_str_targeted);
    register_demo!(runner, demo_complex_float_from_string_base_targeted);
    register_demo!(runner, demo_comparable_complex_float_from_str_targeted);

    register_bench!(runner, benchmark_complex_float_from_str);
    register_bench!(runner, benchmark_complex_float_from_string_base);
}

fn demo_complex_float_from_str(gm: GenMode, config: &GenConfig, limit: usize) {
    for s in string_gen().get(gm, config).take(limit) {
        println!(
            "ComplexFloat::from_str({s:?}) = {:?}",
            ComplexFloat::from_str(&s)
        );
    }
}

fn demo_complex_float_from_str_targeted(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_float_gen().get(gm, config).take(limit) {
        let s = x.to_string();
        println!(
            "ComplexFloat::from_str({s:?}) = {:?}",
            ComplexFloat::from_str(&s)
        );
    }
}

fn demo_complex_float_from_string_base_targeted(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, base) in complex_float_unsigned_pair_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let s = x.to_string_base(base);
        println!(
            "ComplexFloat::from_string_base({base}, {s:?}) = {:?}",
            ComplexFloat::from_string_base(base, &s)
        );
    }
}

fn demo_comparable_complex_float_from_str_targeted(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_float_gen().get(gm, config).take(limit) {
        let s = ComparableComplexFloat(x).to_string();
        println!(
            "ComparableComplexFloat::from_str({s:?}) = {:?}",
            ComparableComplexFloat::from_str(&s)
        );
    }
}

// The string is produced inside the benchmarked function, so the time to write it is included.
fn benchmark_complex_float_from_str(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat::from_str(&ComplexFloat.to_string())",
        BenchmarkType::Single,
        complex_float_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &complex_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |x| {
            no_out!(ComplexFloat::from_str(&x.to_string()).unwrap());
        })],
    );
}

// The string is produced inside the benchmarked function, so the time to write it is included.
fn benchmark_complex_float_from_string_base(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat::from_string_base(u8, &ComplexFloat.to_string_base(u8))",
        BenchmarkType::Single,
        complex_float_unsigned_pair_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_complex_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(x, base)| {
            no_out!(ComplexFloat::from_string_base(base, &x.to_string_base(base)).unwrap());
        })],
    );
}
