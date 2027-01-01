// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_float::test_util::bench::bucketers::{
    pair_1_complex_float_complexity_bucketer, triple_1_complex_float_complexity_bucketer,
};
use malachite_float::test_util::generators::{
    complex_float_ln_abs_gamma_prec_and_rm_gen, complex_float_ln_abs_gamma_rm_gen,
    complex_float_unsigned_pair_gen_var_3,
};
use malachite_float::{ComparableComplexFloatRef, ComparableFloatRef};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_complex_float_ln_abs_gamma_prec_round);
    register_demo!(runner, demo_complex_float_ln_abs_gamma_prec_round_debug);
    register_demo!(runner, demo_complex_float_ln_abs_gamma_prec_round_ref);
    register_demo!(runner, demo_complex_float_ln_abs_gamma_prec_round_ref_debug);
    register_demo!(runner, demo_complex_float_ln_abs_gamma_prec);
    register_demo!(runner, demo_complex_float_ln_abs_gamma_prec_debug);
    register_demo!(runner, demo_complex_float_ln_abs_gamma_prec_ref);
    register_demo!(runner, demo_complex_float_ln_abs_gamma_prec_ref_debug);
    register_demo!(runner, demo_complex_float_ln_abs_gamma_round);
    register_demo!(runner, demo_complex_float_ln_abs_gamma_round_debug);
    register_demo!(runner, demo_complex_float_ln_abs_gamma_round_ref);
    register_demo!(runner, demo_complex_float_ln_abs_gamma_round_ref_debug);

    register_bench!(
        runner,
        benchmark_complex_float_ln_abs_gamma_prec_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_ln_abs_gamma_prec_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_ln_abs_gamma_round_evaluation_strategy
    );
}

fn demo_complex_float_ln_abs_gamma_prec_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec, rm) in complex_float_ln_abs_gamma_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = x.ln_abs_gamma_prec_round(prec, rm);
        println!("({x_old}).ln_abs_gamma_prec_round({prec}, {rm}) = ({y}, {o:?})");
    }
}

fn demo_complex_float_ln_abs_gamma_prec_round_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec, rm) in complex_float_ln_abs_gamma_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = x.ln_abs_gamma_prec_round(prec, rm);
        println!(
            "({:#x}).ln_abs_gamma_prec_round({prec}, {rm}) = ({:#x}, {o:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableFloatRef(&y)
        );
    }
}

fn demo_complex_float_ln_abs_gamma_prec_round_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec, rm) in complex_float_ln_abs_gamma_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) = x.ln_abs_gamma_prec_round_ref(prec, rm);
        println!("(&{x}).ln_abs_gamma_prec_round_ref({prec}, {rm}) = ({y}, {o:?})");
    }
}

fn demo_complex_float_ln_abs_gamma_prec_round_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec, rm) in complex_float_ln_abs_gamma_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) = x.ln_abs_gamma_prec_round_ref(prec, rm);
        println!(
            "(&{:#x}).ln_abs_gamma_prec_round_ref({prec}, {rm}) = ({:#x}, {o:?})",
            ComparableComplexFloatRef(&x),
            ComparableFloatRef(&y)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_ln_abs_gamma_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.ln_abs_gamma_prec_round(u64, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_ln_abs_gamma_prec_and_rm_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.ln_abs_gamma_prec_round(u64, RoundingMode)",
                &mut |(x, prec, rm)| {
                    no_out!(x.ln_abs_gamma_prec_round(prec, rm));
                },
            ),
            (
                "(&ComplexFloat).ln_abs_gamma_prec_round_ref(u64, RoundingMode)",
                &mut |(x, prec, rm)| {
                    no_out!(x.ln_abs_gamma_prec_round_ref(prec, rm));
                },
            ),
        ],
    );
}

fn demo_complex_float_ln_abs_gamma_prec(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec) in complex_float_unsigned_pair_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = x.ln_abs_gamma_prec(prec);
        println!("({x_old}).ln_abs_gamma_prec({prec}) = ({y}, {o:?})");
    }
}

fn demo_complex_float_ln_abs_gamma_prec_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec) in complex_float_unsigned_pair_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = x.ln_abs_gamma_prec(prec);
        println!(
            "({:#x}).ln_abs_gamma_prec({prec}) = ({:#x}, {o:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableFloatRef(&y)
        );
    }
}

fn demo_complex_float_ln_abs_gamma_prec_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec) in complex_float_unsigned_pair_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) = x.ln_abs_gamma_prec_ref(prec);
        println!("(&{x}).ln_abs_gamma_prec_ref({prec}) = ({y}, {o:?})");
    }
}

fn demo_complex_float_ln_abs_gamma_prec_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec) in complex_float_unsigned_pair_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) = x.ln_abs_gamma_prec_ref(prec);
        println!(
            "(&{:#x}).ln_abs_gamma_prec_ref({prec}) = ({:#x}, {o:?})",
            ComparableComplexFloatRef(&x),
            ComparableFloatRef(&y)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_ln_abs_gamma_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.ln_abs_gamma_prec(u64)",
        BenchmarkType::EvaluationStrategy,
        complex_float_unsigned_pair_gen_var_3().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_complex_float_complexity_bucketer("x"),
        &mut [
            ("ComplexFloat.ln_abs_gamma_prec(u64)", &mut |(x, prec)| {
                no_out!(x.ln_abs_gamma_prec(prec));
            }),
            (
                "(&ComplexFloat).ln_abs_gamma_prec_ref(u64)",
                &mut |(x, prec)| {
                    no_out!(x.ln_abs_gamma_prec_ref(prec));
                },
            ),
        ],
    );
}

fn demo_complex_float_ln_abs_gamma_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, rm) in complex_float_ln_abs_gamma_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = x.ln_abs_gamma_round(rm);
        println!("({x_old}).ln_abs_gamma_round({rm}) = ({y}, {o:?})");
    }
}

fn demo_complex_float_ln_abs_gamma_round_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, rm) in complex_float_ln_abs_gamma_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = x.ln_abs_gamma_round(rm);
        println!(
            "({:#x}).ln_abs_gamma_round({rm}) = ({:#x}, {o:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableFloatRef(&y)
        );
    }
}

fn demo_complex_float_ln_abs_gamma_round_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, rm) in complex_float_ln_abs_gamma_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) = x.ln_abs_gamma_round_ref(rm);
        println!("(&{x}).ln_abs_gamma_round_ref({rm}) = ({y}, {o:?})");
    }
}

fn demo_complex_float_ln_abs_gamma_round_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, rm) in complex_float_ln_abs_gamma_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) = x.ln_abs_gamma_round_ref(rm);
        println!(
            "(&{:#x}).ln_abs_gamma_round_ref({rm}) = ({:#x}, {o:?})",
            ComparableComplexFloatRef(&x),
            ComparableFloatRef(&y)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_ln_abs_gamma_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.ln_abs_gamma_round(RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_ln_abs_gamma_rm_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.ln_abs_gamma_round(RoundingMode)",
                &mut |(x, rm)| {
                    no_out!(x.ln_abs_gamma_round(rm));
                },
            ),
            (
                "(&ComplexFloat).ln_abs_gamma_round_ref(RoundingMode)",
                &mut |(x, rm)| {
                    no_out!(x.ln_abs_gamma_round_ref(rm));
                },
            ),
        ],
    );
}
