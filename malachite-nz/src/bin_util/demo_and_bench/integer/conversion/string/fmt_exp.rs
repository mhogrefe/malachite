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
use malachite_nz::natural::conversion::string::to_string::BaseFmtWrapper;
use malachite_nz::test_util::bench::bucketers::{
    integer_bit_bucketer, pair_1_integer_bit_bucketer,
};
use malachite_nz::test_util::generators::{
    integer_gen, integer_unsigned_pair_gen_var_1, integer_unsigned_pair_gen_var_2,
};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_integer_lower_exp);
    register_demo!(runner, demo_integer_lower_exp_with_precision);
    register_demo!(runner, demo_integer_upper_exp);
    register_demo!(runner, demo_integer_upper_exp_with_precision);
    register_demo!(runner, demo_integer_base_fmt_wrapper_lower_exp);
    register_demo!(runner, demo_integer_base_fmt_wrapper_upper_exp);
    register_bench!(runner, benchmark_integer_lower_exp);
    register_bench!(runner, benchmark_integer_lower_exp_with_precision);
}

fn demo_integer_lower_exp(gm: GenMode, config: &GenConfig, limit: usize) {
    for n in integer_gen().get(gm, config).take(limit) {
        println!("format!(\"{{:e}}\", {n}) = {n:e}");
    }
}

fn demo_integer_lower_exp_with_precision(gm: GenMode, config: &GenConfig, limit: usize) {
    for (n, prec) in integer_unsigned_pair_gen_var_2::<usize>()
        .get(gm, config)
        .take(limit)
    {
        println!("format!(\"{{:.{prec}e}}\", {n}) = {n:.prec$e}");
    }
}

fn demo_integer_upper_exp(gm: GenMode, config: &GenConfig, limit: usize) {
    for n in integer_gen().get(gm, config).take(limit) {
        println!("format!(\"{{:E}}\", {n}) = {n:E}");
    }
}

fn demo_integer_upper_exp_with_precision(gm: GenMode, config: &GenConfig, limit: usize) {
    for (n, prec) in integer_unsigned_pair_gen_var_2::<usize>()
        .get(gm, config)
        .take(limit)
    {
        println!("format!(\"{{:.{prec}E}}\", {n}) = {n:.prec$E}");
    }
}

fn demo_integer_base_fmt_wrapper_lower_exp(gm: GenMode, config: &GenConfig, limit: usize) {
    for (n, base) in integer_unsigned_pair_gen_var_1::<u8>()
        .get(gm, config)
        .take(limit)
    {
        println!(
            "format!(\"{{:e}}\", BaseFmtWrapper::new(&{n}, {base})) = {:e}",
            BaseFmtWrapper::new(&n, base)
        );
    }
}

fn demo_integer_base_fmt_wrapper_upper_exp(gm: GenMode, config: &GenConfig, limit: usize) {
    for (n, base) in integer_unsigned_pair_gen_var_1::<u8>()
        .get(gm, config)
        .take(limit)
    {
        println!(
            "format!(\"{{:E}}\", BaseFmtWrapper::new(&{n}, {base})) = {:E}",
            BaseFmtWrapper::new(&n, base)
        );
    }
}

fn benchmark_integer_lower_exp(gm: GenMode, config: &GenConfig, limit: usize, file_name: &str) {
    run_benchmark(
        "format!(\"{{:e}}\", Integer)",
        BenchmarkType::Single,
        integer_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &integer_bit_bucketer("x"),
        &mut [("Malachite", &mut |x| no_out!(format!("{x:e}")))],
    );
}

fn benchmark_integer_lower_exp_with_precision(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "format!(\"{{:.usizee}}\", Integer)",
        BenchmarkType::Single,
        integer_unsigned_pair_gen_var_2::<usize>().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_integer_bit_bucketer("x"),
        &mut [("Malachite", &mut |(x, prec)| {
            no_out!(format!("{x:.prec$e}"));
        })],
    );
}
