// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::exponential::traits::{
    LogBasePowerOf2Of1PlusX, LogBasePowerOf2Of1PlusXAssign,
};
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_float::ComparableComplexFloatRef;
use malachite_float::test_util::bench::bucketers::{
    pair_1_complex_float_complexity_bucketer, quadruple_1_complex_float_complexity_bucketer,
    sextuple_1_complex_float_complexity_bucketer,
};
use malachite_float::test_util::generators::{
    complex_float_pow_pair_gen, complex_float_pow_part_precs_and_rms_gen_var_2,
    complex_float_pow_part_precs_gen, complex_float_pow_rms_gen_var_2,
};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_complex_float_log_base_power_of_2_1_plus_x);
    register_demo!(
        runner,
        demo_complex_float_log_base_power_of_2_1_plus_x_debug
    );
    register_demo!(runner, demo_complex_float_log_base_power_of_2_1_plus_x_ref);
    register_demo!(
        runner,
        demo_complex_float_log_base_power_of_2_1_plus_x_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_log_base_power_of_2_1_plus_x_assign
    );
    register_demo!(
        runner,
        demo_complex_float_log_base_power_of_2_1_plus_x_assign_debug
    );
    register_demo!(
        runner,
        demo_complex_float_log_base_power_of_2_1_plus_x_prec_round
    );
    register_demo!(
        runner,
        demo_complex_float_log_base_power_of_2_1_plus_x_prec_round_debug
    );
    register_demo!(
        runner,
        demo_complex_float_log_base_power_of_2_1_plus_x_prec_round_ref
    );
    register_demo!(
        runner,
        demo_complex_float_log_base_power_of_2_1_plus_x_prec_round_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_log_base_power_of_2_1_plus_x_prec_round_assign
    );
    register_demo!(
        runner,
        demo_complex_float_log_base_power_of_2_1_plus_x_prec_round_assign_debug
    );
    register_demo!(runner, demo_complex_float_log_base_power_of_2_1_plus_x_prec);
    register_demo!(
        runner,
        demo_complex_float_log_base_power_of_2_1_plus_x_prec_debug
    );
    register_demo!(
        runner,
        demo_complex_float_log_base_power_of_2_1_plus_x_prec_ref
    );
    register_demo!(
        runner,
        demo_complex_float_log_base_power_of_2_1_plus_x_prec_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_log_base_power_of_2_1_plus_x_prec_assign
    );
    register_demo!(
        runner,
        demo_complex_float_log_base_power_of_2_1_plus_x_prec_assign_debug
    );
    register_demo!(
        runner,
        demo_complex_float_log_base_power_of_2_1_plus_x_round
    );
    register_demo!(
        runner,
        demo_complex_float_log_base_power_of_2_1_plus_x_round_debug
    );
    register_demo!(
        runner,
        demo_complex_float_log_base_power_of_2_1_plus_x_round_ref
    );
    register_demo!(
        runner,
        demo_complex_float_log_base_power_of_2_1_plus_x_round_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_log_base_power_of_2_1_plus_x_round_assign
    );
    register_demo!(
        runner,
        demo_complex_float_log_base_power_of_2_1_plus_x_round_assign_debug
    );

    register_bench!(
        runner,
        benchmark_complex_float_log_base_power_of_2_1_plus_x_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_log_base_power_of_2_1_plus_x_assign
    );
    register_bench!(
        runner,
        benchmark_complex_float_log_base_power_of_2_1_plus_x_prec_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_log_base_power_of_2_1_plus_x_prec_round_assign
    );
    register_bench!(
        runner,
        benchmark_complex_float_log_base_power_of_2_1_plus_x_prec_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_log_base_power_of_2_1_plus_x_prec_assign
    );
    register_bench!(
        runner,
        benchmark_complex_float_log_base_power_of_2_1_plus_x_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_log_base_power_of_2_1_plus_x_round_assign
    );
}

fn demo_complex_float_log_base_power_of_2_1_plus_x(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, pow) in complex_float_pow_pair_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let z = x.log_base_power_of_2_1_plus_x(pow);
        println!("({x_old}).log_base_power_of_2_1_plus_x({pow}) = {z}");
    }
}

fn demo_complex_float_log_base_power_of_2_1_plus_x_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, pow) in complex_float_pow_pair_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let z = x.log_base_power_of_2_1_plus_x(pow);
        println!(
            "({:#x}).log_base_power_of_2_1_plus_x({pow}) = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_log_base_power_of_2_1_plus_x_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, pow) in complex_float_pow_pair_gen().get(gm, config).take(limit) {
        let z = (&x).log_base_power_of_2_1_plus_x(pow);
        println!("(&{x}).log_base_power_of_2_1_plus_x({pow}) = {z}");
    }
}

fn demo_complex_float_log_base_power_of_2_1_plus_x_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, pow) in complex_float_pow_pair_gen().get(gm, config).take(limit) {
        let z = (&x).log_base_power_of_2_1_plus_x(pow);
        println!(
            "(&{:#x}).log_base_power_of_2_1_plus_x({pow}) = {:#x}",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_log_base_power_of_2_1_plus_x_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, pow) in complex_float_pow_pair_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        x.log_base_power_of_2_1_plus_x_assign(pow);
        println!("x := {x_old}; x.log_base_power_of_2_1_plus_x_assign({pow}); x = {x}");
    }
}

fn demo_complex_float_log_base_power_of_2_1_plus_x_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, pow) in complex_float_pow_pair_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        x.log_base_power_of_2_1_plus_x_assign(pow);
        println!(
            "x := {:#x}; x.log_base_power_of_2_1_plus_x_assign({pow}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_log_base_power_of_2_1_plus_x_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.log_base_power_of_2_1_plus_x(i64)",
        BenchmarkType::EvaluationStrategy,
        complex_float_pow_pair_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.log_base_power_of_2_1_plus_x(i64)",
                &mut |(x, pow)| {
                    no_out!(x.log_base_power_of_2_1_plus_x(pow));
                },
            ),
            (
                "(&ComplexFloat).log_base_power_of_2_1_plus_x(i64)",
                &mut |(x, pow)| {
                    no_out!((&x).log_base_power_of_2_1_plus_x(pow));
                },
            ),
        ],
    );
}

fn benchmark_complex_float_log_base_power_of_2_1_plus_x_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.log_base_power_of_2_1_plus_x_assign(i64)",
        BenchmarkType::Single,
        complex_float_pow_pair_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_complex_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(mut x, pow)| {
            no_out!(x.log_base_power_of_2_1_plus_x_assign(pow));
        })],
    );
}

fn demo_complex_float_log_base_power_of_2_1_plus_x_prec_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, pow, prec_re, prec_im, rm_re, rm_im) in complex_float_pow_part_precs_and_rms_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) =
            x.log_base_power_of_2_1_plus_x_prec_round(pow, prec_re, prec_im, rm_re, rm_im);
        println!(
            "({x_old}).log_base_power_of_2_1_plus_x_prec_round({pow}, {prec_re}, {prec_im}, \
            {rm_re}, {rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_log_base_power_of_2_1_plus_x_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, pow, prec_re, prec_im, rm_re, rm_im) in complex_float_pow_part_precs_and_rms_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) =
            x.log_base_power_of_2_1_plus_x_prec_round(pow, prec_re, prec_im, rm_re, rm_im);
        println!(
            "({:#x}).log_base_power_of_2_1_plus_x_prec_round({pow}, {prec_re}, {prec_im}, {rm_re}, \
            {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_log_base_power_of_2_1_plus_x_prec_round_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, pow, prec_re, prec_im, rm_re, rm_im) in complex_float_pow_part_precs_and_rms_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) =
            x.log_base_power_of_2_1_plus_x_prec_round_ref(pow, prec_re, prec_im, rm_re, rm_im);
        println!(
            "(&{x}).log_base_power_of_2_1_plus_x_prec_round_ref({pow}, {prec_re}, {prec_im}, \
            {rm_re}, {rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_log_base_power_of_2_1_plus_x_prec_round_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, pow, prec_re, prec_im, rm_re, rm_im) in complex_float_pow_part_precs_and_rms_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) =
            x.log_base_power_of_2_1_plus_x_prec_round_ref(pow, prec_re, prec_im, rm_re, rm_im);
        println!(
            "(&{:#x}).log_base_power_of_2_1_plus_x_prec_round_ref({pow}, {prec_re}, {prec_im}, \
            {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_log_base_power_of_2_1_plus_x_prec_round_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, pow, prec_re, prec_im, rm_re, rm_im) in
        complex_float_pow_part_precs_and_rms_gen_var_2()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) =
            x.log_base_power_of_2_1_plus_x_prec_round_assign(pow, prec_re, prec_im, rm_re, rm_im);
        println!(
            "x := {x_old}; x.log_base_power_of_2_1_plus_x_prec_round_assign({pow}, {prec_re}, \
            {prec_im}, {rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_log_base_power_of_2_1_plus_x_prec_round_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, pow, prec_re, prec_im, rm_re, rm_im) in
        complex_float_pow_part_precs_and_rms_gen_var_2()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) =
            x.log_base_power_of_2_1_plus_x_prec_round_assign(pow, prec_re, prec_im, rm_re, rm_im);
        println!(
            "x := {:#x}; x.log_base_power_of_2_1_plus_x_prec_round_assign({pow}, {prec_re}, \
            {prec_im}, {rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_log_base_power_of_2_1_plus_x_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.log_base_power_of_2_1_plus_x_prec_round(i64, u64, u64, RoundingMode, \
        RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_pow_part_precs_and_rms_gen_var_2().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &sextuple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.log_base_power_of_2_1_plus_x_prec_round(i64, u64, u64, RoundingMode, \
                RoundingMode)",
                &mut |(x, pow, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.log_base_power_of_2_1_plus_x_prec_round(
                        pow, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
            (
                "(&ComplexFloat).log_base_power_of_2_1_plus_x_prec_round_ref(i64, u64, u64, \
                RoundingMode, RoundingMode)",
                &mut |(x, pow, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.log_base_power_of_2_1_plus_x_prec_round_ref(
                        pow, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
        ],
    );
}

fn benchmark_complex_float_log_base_power_of_2_1_plus_x_prec_round_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.log_base_power_of_2_1_plus_x_prec_round_assign(i64, u64, u64, RoundingMode, \
        RoundingMode)",
        BenchmarkType::Single,
        complex_float_pow_part_precs_and_rms_gen_var_2().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &sextuple_1_complex_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(
            mut x,
            pow,
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        )| {
            no_out!(x.log_base_power_of_2_1_plus_x_prec_round_assign(
                pow, prec_re, prec_im, rm_re, rm_im
            ));
        })],
    );
}

fn demo_complex_float_log_base_power_of_2_1_plus_x_prec(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, pow, prec_re, prec_im) in complex_float_pow_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.log_base_power_of_2_1_plus_x_prec(pow, prec_re, prec_im);
        println!(
            "({x_old}).log_base_power_of_2_1_plus_x_prec({pow}, {prec_re}, {prec_im}) = ({z}, \
            {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_log_base_power_of_2_1_plus_x_prec_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, pow, prec_re, prec_im) in complex_float_pow_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.log_base_power_of_2_1_plus_x_prec(pow, prec_re, prec_im);
        println!(
            "({:#x}).log_base_power_of_2_1_plus_x_prec({pow}, {prec_re}, {prec_im}) = ({:#x}, \
            {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_log_base_power_of_2_1_plus_x_prec_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, pow, prec_re, prec_im) in complex_float_pow_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.log_base_power_of_2_1_plus_x_prec_ref(pow, prec_re, prec_im);
        println!(
            "(&{x}).log_base_power_of_2_1_plus_x_prec_ref({pow}, {prec_re}, {prec_im}) = ({z}, \
            {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_log_base_power_of_2_1_plus_x_prec_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, pow, prec_re, prec_im) in complex_float_pow_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.log_base_power_of_2_1_plus_x_prec_ref(pow, prec_re, prec_im);
        println!(
            "(&{:#x}).log_base_power_of_2_1_plus_x_prec_ref({pow}, {prec_re}, {prec_im}) = ({:#x}, \
            {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_log_base_power_of_2_1_plus_x_prec_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, pow, prec_re, prec_im) in complex_float_pow_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.log_base_power_of_2_1_plus_x_prec_assign(pow, prec_re, prec_im);
        println!(
            "x := {x_old}; x.log_base_power_of_2_1_plus_x_prec_assign({pow}, {prec_re}, {prec_im}) \
            = ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_log_base_power_of_2_1_plus_x_prec_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, pow, prec_re, prec_im) in complex_float_pow_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.log_base_power_of_2_1_plus_x_prec_assign(pow, prec_re, prec_im);
        println!(
            "x := {:#x}; x.log_base_power_of_2_1_plus_x_prec_assign({pow}, {prec_re}, {prec_im}) = \
            ({o_re:?}, {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_log_base_power_of_2_1_plus_x_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.log_base_power_of_2_1_plus_x_prec(i64, u64, u64)",
        BenchmarkType::EvaluationStrategy,
        complex_float_pow_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.log_base_power_of_2_1_plus_x_prec(i64, u64, u64)",
                &mut |(x, pow, prec_re, prec_im)| {
                    no_out!(x.log_base_power_of_2_1_plus_x_prec(pow, prec_re, prec_im));
                },
            ),
            (
                "(&ComplexFloat).log_base_power_of_2_1_plus_x_prec_ref(i64, u64, u64)",
                &mut |(x, pow, prec_re, prec_im)| {
                    no_out!(x.log_base_power_of_2_1_plus_x_prec_ref(pow, prec_re, prec_im));
                },
            ),
        ],
    );
}

fn benchmark_complex_float_log_base_power_of_2_1_plus_x_prec_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.log_base_power_of_2_1_plus_x_prec_assign(i64, u64, u64)",
        BenchmarkType::Single,
        complex_float_pow_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_complex_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(mut x, pow, prec_re, prec_im)| {
            no_out!(x.log_base_power_of_2_1_plus_x_prec_assign(pow, prec_re, prec_im));
        })],
    );
}

fn demo_complex_float_log_base_power_of_2_1_plus_x_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, pow, rm_re, rm_im) in complex_float_pow_rms_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.log_base_power_of_2_1_plus_x_round(pow, rm_re, rm_im);
        println!(
            "({x_old}).log_base_power_of_2_1_plus_x_round({pow}, {rm_re}, {rm_im}) = ({z}, \
            {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_log_base_power_of_2_1_plus_x_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, pow, rm_re, rm_im) in complex_float_pow_rms_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.log_base_power_of_2_1_plus_x_round(pow, rm_re, rm_im);
        println!(
            "({:#x}).log_base_power_of_2_1_plus_x_round({pow}, {rm_re}, {rm_im}) = ({:#x}, \
            {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_log_base_power_of_2_1_plus_x_round_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, pow, rm_re, rm_im) in complex_float_pow_rms_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.log_base_power_of_2_1_plus_x_round_ref(pow, rm_re, rm_im);
        println!(
            "(&{x}).log_base_power_of_2_1_plus_x_round_ref({pow}, {rm_re}, {rm_im}) = ({z}, \
            {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_log_base_power_of_2_1_plus_x_round_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, pow, rm_re, rm_im) in complex_float_pow_rms_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.log_base_power_of_2_1_plus_x_round_ref(pow, rm_re, rm_im);
        println!(
            "(&{:#x}).log_base_power_of_2_1_plus_x_round_ref({pow}, {rm_re}, {rm_im}) = ({:#x}, \
            {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_log_base_power_of_2_1_plus_x_round_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, pow, rm_re, rm_im) in complex_float_pow_rms_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.log_base_power_of_2_1_plus_x_round_assign(pow, rm_re, rm_im);
        println!(
            "x := {x_old}; x.log_base_power_of_2_1_plus_x_round_assign({pow}, {rm_re}, {rm_im}) = (\
            {o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_log_base_power_of_2_1_plus_x_round_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, pow, rm_re, rm_im) in complex_float_pow_rms_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.log_base_power_of_2_1_plus_x_round_assign(pow, rm_re, rm_im);
        println!(
            "x := {:#x}; x.log_base_power_of_2_1_plus_x_round_assign({pow}, {rm_re}, {rm_im}) = (\
            {o_re:?}, {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_log_base_power_of_2_1_plus_x_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.log_base_power_of_2_1_plus_x_round(i64, RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_pow_rms_gen_var_2().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.log_base_power_of_2_1_plus_x_round(i64, RoundingMode, RoundingMode)",
                &mut |(x, pow, rm_re, rm_im)| {
                    no_out!(x.log_base_power_of_2_1_plus_x_round(pow, rm_re, rm_im));
                },
            ),
            (
                "(&ComplexFloat).log_base_power_of_2_1_plus_x_round_ref(i64, RoundingMode, \
                RoundingMode)",
                &mut |(x, pow, rm_re, rm_im)| {
                    no_out!(x.log_base_power_of_2_1_plus_x_round_ref(pow, rm_re, rm_im));
                },
            ),
        ],
    );
}

fn benchmark_complex_float_log_base_power_of_2_1_plus_x_round_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.log_base_power_of_2_1_plus_x_round_assign(i64, RoundingMode, RoundingMode)",
        BenchmarkType::Single,
        complex_float_pow_rms_gen_var_2().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_complex_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(mut x, pow, rm_re, rm_im)| {
            no_out!(x.log_base_power_of_2_1_plus_x_round_assign(pow, rm_re, rm_im));
        })],
    );
}
