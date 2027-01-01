// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::floats::PrimitiveFloat;
use malachite_base::num::conversion::traits::{ExactFrom, RoundingFrom};
use malachite_base::num::float::NiceFloat;
use malachite_base::test_util::bench::bucketers::{pair_2_bucketer, triple_2_bucketer};
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_float::float::gamma::gamma_extremum::primitive_float_gamma_extremum;
use malachite_float::test_util::generators::natural_unsigned_rounding_mode_triple_gen_var_3;
use malachite_float::{ComparableFloat, Float};
use malachite_nz::test_util::bench::bucketers::natural_bit_bucketer;
use malachite_nz::test_util::generators::{natural_gen, natural_unsigned_pair_gen_var_7};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_float_gamma_extremum_prec_round);
    register_demo!(runner, demo_float_gamma_extremum_prec_round_ref);
    register_demo!(runner, demo_float_gamma_extremum_prec_round_debug);
    register_demo!(runner, demo_float_gamma_extremum_prec_round_ref_debug);
    register_demo!(runner, demo_float_gamma_extremum_prec);
    register_demo!(runner, demo_float_gamma_extremum_prec_ref);
    register_demo!(runner, demo_float_gamma_extremum_prec_debug);
    register_demo!(runner, demo_float_gamma_extremum_prec_ref_debug);
    register_primitive_float_demos!(runner, demo_primitive_float_gamma_extremum);

    register_bench!(
        runner,
        benchmark_float_gamma_extremum_prec_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_float_gamma_extremum_prec_evaluation_strategy
    );
    register_primitive_float_benches!(runner, benchmark_primitive_float_gamma_extremum);
}

fn demo_float_gamma_extremum_prec_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (n, p, rm) in natural_unsigned_rounding_mode_triple_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let n_old = n.clone();
        println!(
            "Float::gamma_extremum_prec_round({n_old}, {p}, {rm}) = {:?}",
            Float::gamma_extremum_prec_round(n, p, rm)
        );
    }
}

fn demo_float_gamma_extremum_prec_round_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (n, p, rm) in natural_unsigned_rounding_mode_triple_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        println!(
            "Float::gamma_extremum_prec_round_ref(&{n}, {p}, {rm}) = {:?}",
            Float::gamma_extremum_prec_round_ref(&n, p, rm)
        );
    }
}

fn demo_float_gamma_extremum_prec_round_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (n, p, rm) in natural_unsigned_rounding_mode_triple_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let n_old = n.clone();
        let (x, o) = Float::gamma_extremum_prec_round(n, p, rm);
        println!(
            "Float::gamma_extremum_prec_round({n_old}, {p}, {rm}) = ({:#x}, {o:?})",
            ComparableFloat(x)
        );
    }
}

fn demo_float_gamma_extremum_prec_round_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (n, p, rm) in natural_unsigned_rounding_mode_triple_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let (x, o) = Float::gamma_extremum_prec_round_ref(&n, p, rm);
        println!(
            "Float::gamma_extremum_prec_round_ref(&{n}, {p}, {rm}) = ({:#x}, {o:?})",
            ComparableFloat(x)
        );
    }
}

fn demo_float_gamma_extremum_prec(gm: GenMode, config: &GenConfig, limit: usize) {
    for (n, p) in natural_unsigned_pair_gen_var_7()
        .get(gm, config)
        .take(limit)
    {
        let n_old = n.clone();
        println!(
            "Float::gamma_extremum_prec({n_old}, {p}) = {:?}",
            Float::gamma_extremum_prec(n, p)
        );
    }
}

fn demo_float_gamma_extremum_prec_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (n, p) in natural_unsigned_pair_gen_var_7()
        .get(gm, config)
        .take(limit)
    {
        println!(
            "Float::gamma_extremum_prec_ref(&{n}, {p}) = {:?}",
            Float::gamma_extremum_prec_ref(&n, p)
        );
    }
}

fn demo_float_gamma_extremum_prec_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (n, p) in natural_unsigned_pair_gen_var_7()
        .get(gm, config)
        .take(limit)
    {
        let n_old = n.clone();
        let (x, o) = Float::gamma_extremum_prec(n, p);
        println!(
            "Float::gamma_extremum_prec({n_old}, {p}) = ({:#x}, {o:?})",
            ComparableFloat(x)
        );
    }
}

fn demo_float_gamma_extremum_prec_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (n, p) in natural_unsigned_pair_gen_var_7()
        .get(gm, config)
        .take(limit)
    {
        let (x, o) = Float::gamma_extremum_prec_ref(&n, p);
        println!(
            "Float::gamma_extremum_prec_ref(&{n}, {p}) = ({:#x}, {o:?})",
            ComparableFloat(x)
        );
    }
}

fn benchmark_float_gamma_extremum_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Float::gamma_extremum_prec_round(Natural, u64, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        natural_unsigned_rounding_mode_triple_gen_var_3().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_2_bucketer("prec"),
        &mut [
            (
                "Float::gamma_extremum_prec_round(Natural, u64, RoundingMode)",
                &mut |(n, p, rm)| {
                    no_out!(Float::gamma_extremum_prec_round(n, p, rm));
                },
            ),
            (
                "Float::gamma_extremum_prec_round_ref(&Natural, u64, RoundingMode)",
                &mut |(n, p, rm)| {
                    no_out!(Float::gamma_extremum_prec_round_ref(&n, p, rm));
                },
            ),
        ],
    );
}

fn benchmark_float_gamma_extremum_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Float::gamma_extremum_prec(Natural, u64)",
        BenchmarkType::EvaluationStrategy,
        natural_unsigned_pair_gen_var_7().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_2_bucketer("prec"),
        &mut [
            ("Float::gamma_extremum_prec(Natural, u64)", &mut |(n, p)| {
                no_out!(Float::gamma_extremum_prec(n, p));
            }),
            (
                "Float::gamma_extremum_prec_ref(&Natural, u64)",
                &mut |(n, p)| {
                    no_out!(Float::gamma_extremum_prec_ref(&n, p));
                },
            ),
        ],
    );
}

#[allow(clippy::type_repetition_in_bounds)]
fn demo_primitive_float_gamma_extremum<T: PrimitiveFloat>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) where
    Float: PartialOrd<T>,
    for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
{
    for n in natural_gen().get(gm, config).take(limit) {
        println!(
            "primitive_float_gamma_extremum::<{}>({}) = {}",
            T::NAME,
            n,
            NiceFloat(primitive_float_gamma_extremum::<T>(&n))
        );
    }
}

#[allow(clippy::type_repetition_in_bounds)]
fn benchmark_primitive_float_gamma_extremum<T: PrimitiveFloat>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) where
    Float: PartialOrd<T>,
    for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
{
    run_benchmark(
        &format!("primitive_float_gamma_extremum::<{}>(&Natural)", T::NAME),
        BenchmarkType::Single,
        natural_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &natural_bit_bucketer("n"),
        &mut [("Malachite", &mut |n| {
            no_out!(primitive_float_gamma_extremum::<T>(&n));
        })],
    );
}
