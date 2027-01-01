// Copyright © 2027 Mikhail Hogrefe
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
use malachite_float::test_util::generators::{
    natural_factorial_prec_and_rm_gen, natural_factorial_prec_gen,
    natural_unsigned_rounding_mode_triple_gen_var_3,
};
use malachite_float::{ComparableFloat, Float};
use malachite_nz::test_util::generators::natural_unsigned_pair_gen_var_7;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_float_factorial_prec_round);
    register_demo!(runner, demo_float_factorial_prec_round_ref);
    register_demo!(runner, demo_float_factorial_prec_round_debug);
    register_demo!(runner, demo_float_factorial_prec_round_ref_debug);
    register_demo!(runner, demo_float_factorial_prec);
    register_demo!(runner, demo_float_factorial_prec_ref);
    register_demo!(runner, demo_float_factorial_prec_debug);
    register_demo!(runner, demo_float_factorial_prec_ref_debug);
    register_demo!(runner, demo_float_factorial_prec_extreme);
    register_demo!(runner, demo_float_factorial_prec_extreme_debug);
    register_demo!(runner, demo_float_factorial_prec_round_extreme);
    register_demo!(runner, demo_float_factorial_prec_round_extreme_debug);

    register_bench!(
        runner,
        benchmark_float_factorial_prec_round_evaluation_strategy
    );
    register_bench!(runner, benchmark_float_factorial_prec_evaluation_strategy);
}

fn demo_float_factorial_prec_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (n, p, rm) in natural_factorial_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let n_old = n.clone();
        println!(
            "Float::factorial_prec_round({n_old}, {p}, {rm}) = {:?}",
            Float::factorial_prec_round(n, p, rm)
        );
    }
}

fn demo_float_factorial_prec_round_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (n, p, rm) in natural_factorial_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        println!(
            "Float::factorial_prec_round_ref(&{n}, {p}, {rm}) = {:?}",
            Float::factorial_prec_round_ref(&n, p, rm)
        );
    }
}

fn demo_float_factorial_prec_round_extreme(gm: GenMode, config: &GenConfig, limit: usize) {
    for (n, p, rm) in natural_unsigned_rounding_mode_triple_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        println!(
            "Float::factorial_prec_round_ref(&{n}, {p}, {rm}) = {:?}",
            Float::factorial_prec_round_ref(&n, p, rm)
        );
    }
}

fn demo_float_factorial_prec_round_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (n, p, rm) in natural_factorial_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let n_old = n.clone();
        let (x, o) = Float::factorial_prec_round(n, p, rm);
        println!(
            "Float::factorial_prec_round({n_old}, {p}, {rm}) = ({:#x}, {o:?})",
            ComparableFloat(x)
        );
    }
}

fn demo_float_factorial_prec_round_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (n, p, rm) in natural_factorial_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let (x, o) = Float::factorial_prec_round_ref(&n, p, rm);
        println!(
            "Float::factorial_prec_round_ref(&{n}, {p}, {rm}) = ({:#x}, {o:?})",
            ComparableFloat(x)
        );
    }
}

fn demo_float_factorial_prec_round_extreme_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (n, p, rm) in natural_unsigned_rounding_mode_triple_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let (x, o) = Float::factorial_prec_round_ref(&n, p, rm);
        println!(
            "Float::factorial_prec_round_ref(&{n}, {p}, {rm}) = ({:#x}, {o:?})",
            ComparableFloat(x)
        );
    }
}

fn demo_float_factorial_prec(gm: GenMode, config: &GenConfig, limit: usize) {
    for (n, p) in natural_factorial_prec_gen().get(gm, config).take(limit) {
        let n_old = n.clone();
        println!(
            "Float::factorial_prec({n_old}, {p}) = {:?}",
            Float::factorial_prec(n, p)
        );
    }
}

fn demo_float_factorial_prec_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (n, p) in natural_factorial_prec_gen().get(gm, config).take(limit) {
        println!(
            "Float::factorial_prec_ref(&{n}, {p}) = {:?}",
            Float::factorial_prec_ref(&n, p)
        );
    }
}

fn demo_float_factorial_prec_extreme(gm: GenMode, config: &GenConfig, limit: usize) {
    for (n, p) in natural_unsigned_pair_gen_var_7()
        .get(gm, config)
        .take(limit)
    {
        println!(
            "Float::factorial_prec_ref(&{n}, {p}) = {:?}",
            Float::factorial_prec_ref(&n, p)
        );
    }
}

fn demo_float_factorial_prec_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (n, p) in natural_factorial_prec_gen().get(gm, config).take(limit) {
        let n_old = n.clone();
        let (x, o) = Float::factorial_prec(n, p);
        println!(
            "Float::factorial_prec({n_old}, {p}) = ({:#x}, {o:?})",
            ComparableFloat(x)
        );
    }
}

fn demo_float_factorial_prec_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (n, p) in natural_factorial_prec_gen().get(gm, config).take(limit) {
        let (x, o) = Float::factorial_prec_ref(&n, p);
        println!(
            "Float::factorial_prec_ref(&{n}, {p}) = ({:#x}, {o:?})",
            ComparableFloat(x)
        );
    }
}

fn demo_float_factorial_prec_extreme_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (n, p) in natural_unsigned_pair_gen_var_7()
        .get(gm, config)
        .take(limit)
    {
        let (x, o) = Float::factorial_prec_ref(&n, p);
        println!(
            "Float::factorial_prec_ref(&{n}, {p}) = ({:#x}, {o:?})",
            ComparableFloat(x)
        );
    }
}

fn benchmark_float_factorial_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Float::factorial_prec_round(Natural, u64, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        natural_factorial_prec_and_rm_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_2_bucketer("prec"),
        &mut [
            (
                "Float::factorial_prec_round(Natural, u64, RoundingMode)",
                &mut |(n, p, rm)| {
                    no_out!(Float::factorial_prec_round(n, p, rm));
                },
            ),
            (
                "Float::factorial_prec_round_ref(&Natural, u64, RoundingMode)",
                &mut |(n, p, rm)| {
                    no_out!(Float::factorial_prec_round_ref(&n, p, rm));
                },
            ),
        ],
    );
}

fn benchmark_float_factorial_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Float::factorial_prec(Natural, u64)",
        BenchmarkType::EvaluationStrategy,
        natural_factorial_prec_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_2_bucketer("prec"),
        &mut [
            ("Float::factorial_prec(Natural, u64)", &mut |(n, p)| {
                no_out!(Float::factorial_prec(n, p));
            }),
            ("Float::factorial_prec_ref(&Natural, u64)", &mut |(n, p)| {
                no_out!(Float::factorial_prec_ref(&n, p));
            }),
        ],
    );
}
