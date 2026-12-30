// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::floats::PrimitiveFloat;
use malachite_base::num::conversion::traits::{ExactFrom, RoundingFrom};
use malachite_base::num::float::NiceFloat;
use malachite_base::test_util::bench::bucketers::{
    pair_2_bucketer, triple_2_bucketer, unsigned_direct_bucketer,
};
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::generators::unsigned_gen_var_5;
use malachite_base::test_util::runner::Runner;
use malachite_float::float::gamma::digamma_zero::primitive_float_digamma_zero;
use malachite_float::test_util::generators::{
    unsigned_pair_gen_var_57, unsigned_unsigned_rounding_mode_triple_gen_var_12,
};
use malachite_float::{ComparableFloat, Float};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_float_digamma_zero_prec_round);
    register_demo!(runner, demo_float_digamma_zero_prec_round_debug);
    register_demo!(runner, demo_float_digamma_zero_prec);
    register_demo!(runner, demo_float_digamma_zero_prec_debug);
    register_primitive_float_demos!(runner, demo_primitive_float_digamma_zero);

    register_bench!(runner, benchmark_float_digamma_zero_prec_round);
    register_bench!(runner, benchmark_float_digamma_zero_prec);
    register_primitive_float_benches!(runner, benchmark_primitive_float_digamma_zero);
}

fn demo_float_digamma_zero_prec_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (n, p, rm) in unsigned_unsigned_rounding_mode_triple_gen_var_12()
        .get(gm, config)
        .take(limit)
    {
        println!(
            "Float::digamma_zero_prec_round({}, {}, {}) = {:?}",
            n,
            p,
            rm,
            Float::digamma_zero_prec_round(n, p, rm)
        );
    }
}

fn demo_float_digamma_zero_prec_round_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (n, p, rm) in unsigned_unsigned_rounding_mode_triple_gen_var_12()
        .get(gm, config)
        .take(limit)
    {
        let (x, o) = Float::digamma_zero_prec_round(n, p, rm);
        println!(
            "Float::digamma_zero_prec_round({}, {}, {}) = ({:#x}, {:?})",
            n,
            p,
            rm,
            ComparableFloat(x),
            o
        );
    }
}

fn demo_float_digamma_zero_prec(gm: GenMode, config: &GenConfig, limit: usize) {
    for (n, p) in unsigned_pair_gen_var_57().get(gm, config).take(limit) {
        println!(
            "Float::digamma_zero_prec({}, {}) = {:?}",
            n,
            p,
            Float::digamma_zero_prec(n, p)
        );
    }
}

fn demo_float_digamma_zero_prec_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (n, p) in unsigned_pair_gen_var_57().get(gm, config).take(limit) {
        let (x, o) = Float::digamma_zero_prec(n, p);
        println!(
            "Float::digamma_zero_prec({}, {}) = ({:#x}, {:?})",
            n,
            p,
            ComparableFloat(x),
            o
        );
    }
}

fn benchmark_float_digamma_zero_prec_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Float::digamma_zero_prec_round(u64, u64, RoundingMode)",
        BenchmarkType::Single,
        unsigned_unsigned_rounding_mode_triple_gen_var_12().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_2_bucketer("prec"),
        &mut [("Malachite", &mut |(n, p, rm)| {
            no_out!(Float::digamma_zero_prec_round(n, p, rm));
        })],
    );
}

fn benchmark_float_digamma_zero_prec(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Float::digamma_zero_prec(u64, u64)",
        BenchmarkType::Single,
        unsigned_pair_gen_var_57().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_2_bucketer("prec"),
        &mut [("Malachite", &mut |(n, p)| {
            no_out!(Float::digamma_zero_prec(n, p));
        })],
    );
}

#[allow(clippy::type_repetition_in_bounds)]
fn demo_primitive_float_digamma_zero<T: PrimitiveFloat>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) where
    Float: PartialOrd<T>,
    for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
{
    for n in unsigned_gen_var_5::<u64>().get(gm, config).take(limit) {
        println!(
            "primitive_float_digamma_zero::<{}>({}) = {}",
            T::NAME,
            n,
            NiceFloat(primitive_float_digamma_zero::<T>(n))
        );
    }
}

#[allow(clippy::type_repetition_in_bounds)]
fn benchmark_primitive_float_digamma_zero<T: PrimitiveFloat>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) where
    Float: PartialOrd<T>,
    for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
{
    run_benchmark(
        &format!("primitive_float_digamma_zero::<{}>(u64)", T::NAME),
        BenchmarkType::Single,
        unsigned_gen_var_5::<u64>().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &unsigned_direct_bucketer(),
        &mut [("Malachite", &mut |n| {
            no_out!(primitive_float_digamma_zero::<T>(n));
        })],
    );
}
