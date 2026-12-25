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
    pair_1_2_vec_complex_big_exponent_float_sum_complexity_bucketer,
    quadruple_1_2_vec_complex_big_exponent_float_sum_complexity_bucketer,
    sextuple_1_2_vec_complex_big_exponent_float_sum_complexity_bucketer,
};
use malachite_float::test_util::generators::{
    complex_big_exponent_float_vec_pair_gen_var_1,
    complex_big_exponent_float_vec_pair_part_precs_and_rms_gen_var_1,
    complex_big_exponent_float_vec_pair_part_precs_gen,
};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_complex_big_exponent_float_dot);
    register_demo!(runner, demo_complex_big_exponent_float_dot_debug);
    register_demo!(runner, demo_complex_big_exponent_float_dot_prec_round);
    register_demo!(runner, demo_complex_big_exponent_float_dot_prec_round_debug);
    register_demo!(runner, demo_complex_big_exponent_float_dot_prec);
    register_demo!(runner, demo_complex_big_exponent_float_dot_prec_debug);

    register_bench!(runner, benchmark_complex_big_exponent_float_dot);
    register_bench!(runner, benchmark_complex_big_exponent_float_dot_prec_round);
    register_bench!(runner, benchmark_complex_big_exponent_float_dot_prec);
}

fn demo_complex_big_exponent_float_dot(gm: GenMode, config: &GenConfig, limit: usize) {
    for (xs, ys) in complex_big_exponent_float_vec_pair_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let z = ComplexBigExponentFloat::dot(&xs, &ys);
        println!("ComplexBigExponentFloat::dot(&{xs:?}, &{ys:?}) = {z}");
    }
}

fn demo_complex_big_exponent_float_dot_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (xs, ys) in complex_big_exponent_float_vec_pair_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let z = ComplexBigExponentFloat::dot(&xs, &ys);
        println!("ComplexBigExponentFloat::dot(&{xs:?}, &{ys:?}) = {z:#x}");
    }
}

fn demo_complex_big_exponent_float_dot_prec_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (xs, ys, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_vec_pair_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let (z, o_re, o_im) =
            ComplexBigExponentFloat::dot_prec_round(&xs, &ys, prec_re, prec_im, rm_re, rm_im);
        println!(
            "ComplexBigExponentFloat::dot_prec_round(&{xs:?}, &{ys:?}, {prec_re}, \
{prec_im}, {rm_re}, {rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_dot_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (xs, ys, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_vec_pair_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let (z, o_re, o_im) =
            ComplexBigExponentFloat::dot_prec_round(&xs, &ys, prec_re, prec_im, rm_re, rm_im);
        println!(
            "ComplexBigExponentFloat::dot_prec_round(&{xs:?}, &{ys:?}, {prec_re}, \
{prec_im}, {rm_re}, {rm_im}) = ({z:#x}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_dot_prec(gm: GenMode, config: &GenConfig, limit: usize) {
    for (xs, ys, prec_re, prec_im) in complex_big_exponent_float_vec_pair_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = ComplexBigExponentFloat::dot_prec(&xs, &ys, prec_re, prec_im);
        println!(
            "ComplexBigExponentFloat::dot_prec(&{xs:?}, &{ys:?}, {prec_re}, {prec_im}) \
= ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_dot_prec_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (xs, ys, prec_re, prec_im) in complex_big_exponent_float_vec_pair_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = ComplexBigExponentFloat::dot_prec(&xs, &ys, prec_re, prec_im);
        println!(
            "ComplexBigExponentFloat::dot_prec(&{xs:?}, &{ys:?}, {prec_re}, {prec_im}) \
= ({z:#x}, {o_re:?}, {o_im:?})"
        );
    }
}

fn benchmark_complex_big_exponent_float_dot(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat::dot(&[ComplexBigExponentFloat], \
&[ComplexBigExponentFloat])",
        BenchmarkType::Single,
        complex_big_exponent_float_vec_pair_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_2_vec_complex_big_exponent_float_sum_complexity_bucketer("xs", "ys"),
        &mut [("Malachite", &mut |(xs, ys)| {
            no_out!(ComplexBigExponentFloat::dot(&xs, &ys));
        })],
    );
}

fn benchmark_complex_big_exponent_float_dot_prec_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat::dot_prec_round(&[ComplexBigExponentFloat], \
&[ComplexBigExponentFloat], u64, u64, RoundingMode, RoundingMode)",
        BenchmarkType::Single,
        complex_big_exponent_float_vec_pair_part_precs_and_rms_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &sextuple_1_2_vec_complex_big_exponent_float_sum_complexity_bucketer("xs", "ys"),
        &mut [("Malachite", &mut |(
            xs,
            ys,
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        )| {
            no_out!(ComplexBigExponentFloat::dot_prec_round(
                &xs, &ys, prec_re, prec_im, rm_re, rm_im
            ));
        })],
    );
}

fn benchmark_complex_big_exponent_float_dot_prec(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat::dot_prec(&[ComplexBigExponentFloat], \
&[ComplexBigExponentFloat], u64, u64)",
        BenchmarkType::Single,
        complex_big_exponent_float_vec_pair_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_2_vec_complex_big_exponent_float_sum_complexity_bucketer("xs", "ys"),
        &mut [("Malachite", &mut |(xs, ys, prec_re, prec_im)| {
            no_out!(ComplexBigExponentFloat::dot_prec(
                &xs, &ys, prec_re, prec_im
            ));
        })],
    );
}
