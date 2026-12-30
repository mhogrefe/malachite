// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::test_util::bench::bucketers::{pair_2_bucketer, triple_2_bucketer};
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_float::BigExponentFloat;
use malachite_float::test_util::generators::natural_unsigned_rounding_mode_triple_gen_var_3;
use malachite_nz::test_util::generators::natural_unsigned_pair_gen_var_7;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_big_exponent_float_gamma_extremum_prec_round);
    register_demo!(
        runner,
        demo_big_exponent_float_gamma_extremum_prec_round_ref
    );
    register_demo!(
        runner,
        demo_big_exponent_float_gamma_extremum_prec_round_debug
    );
    register_demo!(
        runner,
        demo_big_exponent_float_gamma_extremum_prec_round_ref_debug
    );
    register_demo!(runner, demo_big_exponent_float_gamma_extremum_prec);
    register_demo!(runner, demo_big_exponent_float_gamma_extremum_prec_ref);
    register_demo!(runner, demo_big_exponent_float_gamma_extremum_prec_debug);
    register_demo!(
        runner,
        demo_big_exponent_float_gamma_extremum_prec_ref_debug
    );

    register_bench!(
        runner,
        benchmark_big_exponent_float_gamma_extremum_prec_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_big_exponent_float_gamma_extremum_prec_evaluation_strategy
    );
}

fn demo_big_exponent_float_gamma_extremum_prec_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (n, p, rm) in natural_unsigned_rounding_mode_triple_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let n_old = n.clone();
        println!(
            "BigExponentFloat::gamma_extremum_prec_round({n_old}, {p}, {rm}) = {:?}",
            BigExponentFloat::gamma_extremum_prec_round(n, p, rm)
        );
    }
}

fn demo_big_exponent_float_gamma_extremum_prec_round_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (n, p, rm) in natural_unsigned_rounding_mode_triple_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        println!(
            "BigExponentFloat::gamma_extremum_prec_round_ref(&{n}, {p}, {rm}) = {:?}",
            BigExponentFloat::gamma_extremum_prec_round_ref(&n, p, rm)
        );
    }
}

fn demo_big_exponent_float_gamma_extremum_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (n, p, rm) in natural_unsigned_rounding_mode_triple_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let n_old = n.clone();
        let (x, o) = BigExponentFloat::gamma_extremum_prec_round(n, p, rm);
        println!(
            "BigExponentFloat::gamma_extremum_prec_round({n_old}, {p}, {rm}) = ({x:#x}, {o:?})"
        );
    }
}

fn demo_big_exponent_float_gamma_extremum_prec_round_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (n, p, rm) in natural_unsigned_rounding_mode_triple_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let (x, o) = BigExponentFloat::gamma_extremum_prec_round_ref(&n, p, rm);
        println!(
            "BigExponentFloat::gamma_extremum_prec_round_ref(&{n}, {p}, {rm}) = ({x:#x}, {o:?})"
        );
    }
}

fn demo_big_exponent_float_gamma_extremum_prec(gm: GenMode, config: &GenConfig, limit: usize) {
    for (n, p) in natural_unsigned_pair_gen_var_7()
        .get(gm, config)
        .take(limit)
    {
        let n_old = n.clone();
        println!(
            "BigExponentFloat::gamma_extremum_prec({n_old}, {p}) = {:?}",
            BigExponentFloat::gamma_extremum_prec(n, p)
        );
    }
}

fn demo_big_exponent_float_gamma_extremum_prec_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (n, p) in natural_unsigned_pair_gen_var_7()
        .get(gm, config)
        .take(limit)
    {
        println!(
            "BigExponentFloat::gamma_extremum_prec_ref(&{n}, {p}) = {:?}",
            BigExponentFloat::gamma_extremum_prec_ref(&n, p)
        );
    }
}

fn demo_big_exponent_float_gamma_extremum_prec_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (n, p) in natural_unsigned_pair_gen_var_7()
        .get(gm, config)
        .take(limit)
    {
        let n_old = n.clone();
        let (x, o) = BigExponentFloat::gamma_extremum_prec(n, p);
        println!("BigExponentFloat::gamma_extremum_prec({n_old}, {p}) = ({x:#x}, {o:?})");
    }
}

fn demo_big_exponent_float_gamma_extremum_prec_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (n, p) in natural_unsigned_pair_gen_var_7()
        .get(gm, config)
        .take(limit)
    {
        let (x, o) = BigExponentFloat::gamma_extremum_prec_ref(&n, p);
        println!("BigExponentFloat::gamma_extremum_prec_ref(&{n}, {p}) = ({x:#x}, {o:?})");
    }
}

fn benchmark_big_exponent_float_gamma_extremum_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "BigExponentFloat::gamma_extremum_prec_round(Natural, u64, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        natural_unsigned_rounding_mode_triple_gen_var_3().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_2_bucketer("prec"),
        &mut [
            (
                "BigExponentFloat::gamma_extremum_prec_round(Natural, u64, RoundingMode)",
                &mut |(n, p, rm)| {
                    no_out!(BigExponentFloat::gamma_extremum_prec_round(n, p, rm));
                },
            ),
            (
                "BigExponentFloat::gamma_extremum_prec_round_ref(&Natural, u64, RoundingMode)",
                &mut |(n, p, rm)| {
                    no_out!(BigExponentFloat::gamma_extremum_prec_round_ref(&n, p, rm));
                },
            ),
        ],
    );
}

fn benchmark_big_exponent_float_gamma_extremum_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "BigExponentFloat::gamma_extremum_prec(Natural, u64)",
        BenchmarkType::EvaluationStrategy,
        natural_unsigned_pair_gen_var_7().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_2_bucketer("prec"),
        &mut [
            (
                "BigExponentFloat::gamma_extremum_prec(Natural, u64)",
                &mut |(n, p)| {
                    no_out!(BigExponentFloat::gamma_extremum_prec(n, p));
                },
            ),
            (
                "BigExponentFloat::gamma_extremum_prec_ref(&Natural, u64)",
                &mut |(n, p)| {
                    no_out!(BigExponentFloat::gamma_extremum_prec_ref(&n, p));
                },
            ),
        ],
    );
}
