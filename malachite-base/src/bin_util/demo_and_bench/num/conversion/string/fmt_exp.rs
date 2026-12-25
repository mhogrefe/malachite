// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::signeds::PrimitiveSigned;
use malachite_base::num::basic::unsigneds::PrimitiveUnsigned;
use malachite_base::num::conversion::string::to_string::BaseFmtWrapper;
use malachite_base::test_util::bench::bucketers::pair_1_bit_bucketer;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::generators::{
    signed_unsigned_pair_gen_var_5, unsigned_pair_gen_var_8,
};
use malachite_base::test_util::runner::Runner;
use std::fmt::{LowerExp, UpperExp};

pub(crate) fn register(runner: &mut Runner) {
    register_unsigned_demos!(runner, demo_base_fmt_wrapper_lower_exp_unsigned);
    register_signed_demos!(runner, demo_base_fmt_wrapper_lower_exp_signed);
    register_unsigned_demos!(runner, demo_base_fmt_wrapper_upper_exp_unsigned);
    register_signed_demos!(runner, demo_base_fmt_wrapper_upper_exp_signed);

    register_unsigned_benches!(runner, benchmark_base_fmt_wrapper_lower_exp_unsigned);
    register_signed_benches!(runner, benchmark_base_fmt_wrapper_lower_exp_signed);
}

fn demo_base_fmt_wrapper_lower_exp_unsigned<T: PrimitiveUnsigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) where
    BaseFmtWrapper<T>: LowerExp,
{
    for (x, base) in unsigned_pair_gen_var_8::<T, u8>()
        .get(gm, config)
        .take(limit)
    {
        println!(
            "format!(\"{{:e}}\", BaseFmtWrapper::new({x}, {base})) = {:e}",
            BaseFmtWrapper::new(x, base)
        );
    }
}

fn demo_base_fmt_wrapper_lower_exp_signed<T: PrimitiveSigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) where
    BaseFmtWrapper<T>: LowerExp,
{
    for (x, base) in signed_unsigned_pair_gen_var_5::<T, u8>()
        .get(gm, config)
        .take(limit)
    {
        println!(
            "format!(\"{{:e}}\", BaseFmtWrapper::new({x}, {base})) = {:e}",
            BaseFmtWrapper::new(x, base)
        );
    }
}

fn demo_base_fmt_wrapper_upper_exp_unsigned<T: PrimitiveUnsigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) where
    BaseFmtWrapper<T>: UpperExp,
{
    for (x, base) in unsigned_pair_gen_var_8::<T, u8>()
        .get(gm, config)
        .take(limit)
    {
        println!(
            "format!(\"{{:E}}\", BaseFmtWrapper::new({x}, {base})) = {:E}",
            BaseFmtWrapper::new(x, base)
        );
    }
}

fn demo_base_fmt_wrapper_upper_exp_signed<T: PrimitiveSigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) where
    BaseFmtWrapper<T>: UpperExp,
{
    for (x, base) in signed_unsigned_pair_gen_var_5::<T, u8>()
        .get(gm, config)
        .take(limit)
    {
        println!(
            "format!(\"{{:E}}\", BaseFmtWrapper::new({x}, {base})) = {:E}",
            BaseFmtWrapper::new(x, base)
        );
    }
}

fn benchmark_base_fmt_wrapper_lower_exp_unsigned<T: PrimitiveUnsigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) where
    BaseFmtWrapper<T>: LowerExp,
{
    run_benchmark(
        &format!("format!(\"{{:e}}\", BaseFmtWrapper::new({}, u8))", T::NAME),
        BenchmarkType::Single,
        unsigned_pair_gen_var_8::<T, u8>().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_bit_bucketer("x"),
        &mut [("Malachite", &mut |(x, base)| {
            no_out!(format!("{:e}", BaseFmtWrapper::new(x, base)));
        })],
    );
}

fn benchmark_base_fmt_wrapper_lower_exp_signed<T: PrimitiveSigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) where
    BaseFmtWrapper<T>: LowerExp,
{
    run_benchmark(
        &format!("format!(\"{{:e}}\", BaseFmtWrapper::new({}, u8))", T::NAME),
        BenchmarkType::Single,
        signed_unsigned_pair_gen_var_5::<T, u8>().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_bit_bucketer("x"),
        &mut [("Malachite", &mut |(x, base)| {
            no_out!(format!("{:e}", BaseFmtWrapper::new(x, base)));
        })],
    );
}
