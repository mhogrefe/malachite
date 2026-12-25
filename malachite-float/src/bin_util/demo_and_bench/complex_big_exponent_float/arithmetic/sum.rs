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
use malachite_float::ComplexBigExponentFloat;
use malachite_float::test_util::bench::bucketers::{
    quintuple_1_vec_complex_big_exponent_float_sum_complexity_bucketer,
    triple_1_vec_complex_big_exponent_float_sum_complexity_bucketer,
    vec_complex_big_exponent_float_sum_complexity_bucketer,
};
use malachite_float::test_util::generators::{
    complex_big_exponent_float_vec_gen_var_1,
    complex_big_exponent_float_vec_part_precs_and_rms_gen_var_1,
    complex_big_exponent_float_vec_part_precs_gen,
};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_complex_big_exponent_float_sum);
    register_demo!(runner, demo_complex_big_exponent_float_sum_debug);
    register_demo!(runner, demo_complex_big_exponent_float_sum_ref);
    register_demo!(runner, demo_complex_big_exponent_float_sum_ref_debug);
    register_demo!(runner, demo_complex_big_exponent_float_sum_prec_round);
    register_demo!(runner, demo_complex_big_exponent_float_sum_prec_round_debug);
    register_demo!(runner, demo_complex_big_exponent_float_sum_prec);
    register_demo!(runner, demo_complex_big_exponent_float_sum_prec_debug);

    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_sum_evaluation_strategy
    );
    register_bench!(runner, benchmark_complex_big_exponent_float_sum_prec_round);
    register_bench!(runner, benchmark_complex_big_exponent_float_sum_prec);
}

fn demo_complex_big_exponent_float_sum(gm: GenMode, config: &GenConfig, limit: usize) {
    for xs in complex_big_exponent_float_vec_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let z = xs.iter().cloned().sum::<ComplexBigExponentFloat>();
        println!("ComplexBigExponentFloat::sum({xs:?}.into_iter()) = {z}");
    }
}

fn demo_complex_big_exponent_float_sum_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for xs in complex_big_exponent_float_vec_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let z = xs.iter().cloned().sum::<ComplexBigExponentFloat>();
        println!("ComplexBigExponentFloat::sum({xs:?}.into_iter()) = {z:#x}");
    }
}

fn demo_complex_big_exponent_float_sum_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for xs in complex_big_exponent_float_vec_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let z = xs.iter().sum::<ComplexBigExponentFloat>();
        println!("ComplexBigExponentFloat::sum({xs:?}.iter()) = {z}");
    }
}

fn demo_complex_big_exponent_float_sum_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for xs in complex_big_exponent_float_vec_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let z = xs.iter().sum::<ComplexBigExponentFloat>();
        println!("ComplexBigExponentFloat::sum({xs:?}.iter()) = {z:#x}");
    }
}

fn demo_complex_big_exponent_float_sum_prec_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (xs, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_vec_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let (z, o_re, o_im) =
            ComplexBigExponentFloat::sum_prec_round(&xs, prec_re, prec_im, rm_re, rm_im);
        println!(
            "ComplexBigExponentFloat::sum_prec_round(&{xs:?}, {prec_re}, {prec_im}, \
{rm_re}, {rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_sum_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (xs, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_vec_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let (z, o_re, o_im) =
            ComplexBigExponentFloat::sum_prec_round(&xs, prec_re, prec_im, rm_re, rm_im);
        println!(
            "ComplexBigExponentFloat::sum_prec_round(&{xs:?}, {prec_re}, {prec_im}, \
{rm_re}, {rm_im}) = ({z:#x}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_sum_prec(gm: GenMode, config: &GenConfig, limit: usize) {
    for (xs, prec_re, prec_im) in complex_big_exponent_float_vec_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = ComplexBigExponentFloat::sum_prec(&xs, prec_re, prec_im);
        println!(
            "ComplexBigExponentFloat::sum_prec(&{xs:?}, {prec_re}, {prec_im}) = ({z}, \
{o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_sum_prec_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (xs, prec_re, prec_im) in complex_big_exponent_float_vec_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = ComplexBigExponentFloat::sum_prec(&xs, prec_re, prec_im);
        println!(
            "ComplexBigExponentFloat::sum_prec(&{xs:?}, {prec_re}, {prec_im}) = \
({z:#x}, {o_re:?}, {o_im:?})"
        );
    }
}

fn benchmark_complex_big_exponent_float_sum_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat::sum(Iterator<Item = ComplexBigExponentFloat>)",
        BenchmarkType::EvaluationStrategy,
        complex_big_exponent_float_vec_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &vec_complex_big_exponent_float_sum_complexity_bucketer("xs"),
        &mut [
            (
                "ComplexBigExponentFloat::sum(Iterator<Item = ComplexBigExponentFloat>)",
                &mut |xs| {
                    no_out!(xs.into_iter().sum::<ComplexBigExponentFloat>());
                },
            ),
            (
                "ComplexBigExponentFloat::sum(Iterator<Item = &ComplexBigExponentFloat>)",
                &mut |xs| {
                    no_out!(xs.iter().sum::<ComplexBigExponentFloat>());
                },
            ),
        ],
    );
}

fn benchmark_complex_big_exponent_float_sum_prec_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat::sum_prec_round(&[ComplexBigExponentFloat], u64, \
u64, RoundingMode, RoundingMode)",
        BenchmarkType::Single,
        complex_big_exponent_float_vec_part_precs_and_rms_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quintuple_1_vec_complex_big_exponent_float_sum_complexity_bucketer("xs"),
        &mut [("Malachite", &mut |(xs, prec_re, prec_im, rm_re, rm_im)| {
            no_out!(ComplexBigExponentFloat::sum_prec_round(
                &xs, prec_re, prec_im, rm_re, rm_im
            ));
        })],
    );
}

fn benchmark_complex_big_exponent_float_sum_prec(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat::sum_prec(&[ComplexBigExponentFloat], u64, u64)",
        BenchmarkType::Single,
        complex_big_exponent_float_vec_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_vec_complex_big_exponent_float_sum_complexity_bucketer("xs"),
        &mut [("Malachite", &mut |(xs, prec_re, prec_im)| {
            no_out!(ComplexBigExponentFloat::sum_prec(&xs, prec_re, prec_im));
        })],
    );
}
