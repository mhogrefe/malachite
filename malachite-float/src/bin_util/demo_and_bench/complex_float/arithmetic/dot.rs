// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use itertools::Itertools;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_float::test_util::bench::bucketers::{
    pair_1_2_vec_complex_float_sum_complexity_bucketer,
    quadruple_1_2_vec_complex_float_sum_complexity_bucketer,
    sextuple_1_2_vec_complex_float_sum_complexity_bucketer,
};
use malachite_float::test_util::generators::{
    complex_float_vec_pair_gen, complex_float_vec_pair_part_precs_and_rms_gen_var_1,
    complex_float_vec_pair_part_precs_gen, complex_float_vec_pair_rms_gen_var_1,
};
use malachite_float::{ComparableComplexFloatRef, ComplexFloat};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_complex_float_dot);
    register_demo!(runner, demo_complex_float_dot_debug);
    register_demo!(runner, demo_complex_float_dot_prec_round);
    register_demo!(runner, demo_complex_float_dot_prec_round_debug);
    register_demo!(runner, demo_complex_float_dot_prec);
    register_demo!(runner, demo_complex_float_dot_prec_debug);
    register_demo!(runner, demo_complex_float_dot_round);
    register_demo!(runner, demo_complex_float_dot_round_debug);

    register_bench!(runner, benchmark_complex_float_dot);
    register_bench!(runner, benchmark_complex_float_dot_prec_round);
    register_bench!(runner, benchmark_complex_float_dot_prec);
    register_bench!(runner, benchmark_complex_float_dot_round);
}

// The numbers in a slice in hexadecimal, as `[0x1.0#1+0x1.0#1i, ...]`, so that a reader can recover
// them exactly.
fn hex_list(xs: &[ComplexFloat]) -> String {
    format!(
        "[{}]",
        xs.iter()
            .map(|x| format!("{:#x}", ComparableComplexFloatRef(x)))
            .join(", ")
    )
}

fn demo_complex_float_dot(gm: GenMode, config: &GenConfig, limit: usize) {
    for (xs, ys) in complex_float_vec_pair_gen().get(gm, config).take(limit) {
        let z = ComplexFloat::dot(&xs, &ys);
        println!("ComplexFloat::dot(&{xs:?}, &{ys:?}) = {z}");
    }
}

fn demo_complex_float_dot_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (xs, ys) in complex_float_vec_pair_gen().get(gm, config).take(limit) {
        let z = ComplexFloat::dot(&xs, &ys);
        let xs = hex_list(&xs);
        let ys = hex_list(&ys);
        println!(
            "ComplexFloat::dot(&{xs}, &{ys}) = {:#x}",
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_dot_prec_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (xs, ys, prec_re, prec_im, rm_re, rm_im) in
        complex_float_vec_pair_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let (z, o_re, o_im) =
            ComplexFloat::dot_prec_round(&xs, &ys, prec_re, prec_im, rm_re, rm_im);
        println!(
            "ComplexFloat::dot_prec_round(&{xs:?}, &{ys:?}, {prec_re}, {prec_im}, \
{rm_re}, {rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_dot_prec_round_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (xs, ys, prec_re, prec_im, rm_re, rm_im) in
        complex_float_vec_pair_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let (z, o_re, o_im) =
            ComplexFloat::dot_prec_round(&xs, &ys, prec_re, prec_im, rm_re, rm_im);
        let xs = hex_list(&xs);
        let ys = hex_list(&ys);
        println!(
            "ComplexFloat::dot_prec_round(&{xs}, &{ys}, {prec_re}, {prec_im}, \
{rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_dot_prec(gm: GenMode, config: &GenConfig, limit: usize) {
    for (xs, ys, prec_re, prec_im) in complex_float_vec_pair_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = ComplexFloat::dot_prec(&xs, &ys, prec_re, prec_im);
        println!(
            "ComplexFloat::dot_prec(&{xs:?}, &{ys:?}, {prec_re}, {prec_im}) = ({z}, \
{o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_dot_prec_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (xs, ys, prec_re, prec_im) in complex_float_vec_pair_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = ComplexFloat::dot_prec(&xs, &ys, prec_re, prec_im);
        let xs = hex_list(&xs);
        let ys = hex_list(&ys);
        println!(
            "ComplexFloat::dot_prec(&{xs}, &{ys}, {prec_re}, {prec_im}) = ({:#x}, \
{o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_dot_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (xs, ys, rm_re, rm_im) in complex_float_vec_pair_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = ComplexFloat::dot_round(&xs, &ys, rm_re, rm_im);
        println!(
            "ComplexFloat::dot_round(&{xs:?}, &{ys:?}, {rm_re}, {rm_im}) = ({z}, \
{o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_dot_round_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (xs, ys, rm_re, rm_im) in complex_float_vec_pair_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = ComplexFloat::dot_round(&xs, &ys, rm_re, rm_im);
        let xs = hex_list(&xs);
        let ys = hex_list(&ys);
        println!(
            "ComplexFloat::dot_round(&{xs}, &{ys}, {rm_re}, {rm_im}) = ({:#x}, \
{o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&z)
        );
    }
}

fn benchmark_complex_float_dot(gm: GenMode, config: &GenConfig, limit: usize, file_name: &str) {
    run_benchmark(
        "ComplexFloat::dot(&[ComplexFloat], &[ComplexFloat])",
        BenchmarkType::Single,
        complex_float_vec_pair_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_2_vec_complex_float_sum_complexity_bucketer("xs", "ys"),
        &mut [("Malachite", &mut |(xs, ys)| {
            no_out!(ComplexFloat::dot(&xs, &ys));
        })],
    );
}

fn benchmark_complex_float_dot_prec_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat::dot_prec_round(&[ComplexFloat], &[ComplexFloat], u64, u64, \
RoundingMode, RoundingMode)",
        BenchmarkType::Single,
        complex_float_vec_pair_part_precs_and_rms_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &sextuple_1_2_vec_complex_float_sum_complexity_bucketer("xs", "ys"),
        &mut [("Malachite", &mut |(
            xs,
            ys,
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        )| {
            no_out!(ComplexFloat::dot_prec_round(
                &xs, &ys, prec_re, prec_im, rm_re, rm_im
            ));
        })],
    );
}

fn benchmark_complex_float_dot_prec(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat::dot_prec(&[ComplexFloat], &[ComplexFloat], u64, u64)",
        BenchmarkType::Single,
        complex_float_vec_pair_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_2_vec_complex_float_sum_complexity_bucketer("xs", "ys"),
        &mut [("Malachite", &mut |(xs, ys, prec_re, prec_im)| {
            no_out!(ComplexFloat::dot_prec(&xs, &ys, prec_re, prec_im));
        })],
    );
}

fn benchmark_complex_float_dot_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat::dot_round(&[ComplexFloat], &[ComplexFloat], RoundingMode, \
RoundingMode)",
        BenchmarkType::Single,
        complex_float_vec_pair_rms_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_2_vec_complex_float_sum_complexity_bucketer("xs", "ys"),
        &mut [("Malachite", &mut |(xs, ys, rm_re, rm_im)| {
            no_out!(ComplexFloat::dot_round(&xs, &ys, rm_re, rm_im));
        })],
    );
}
