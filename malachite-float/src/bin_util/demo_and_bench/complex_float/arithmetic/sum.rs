// Copyright © 2027 Mikhail Hogrefe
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
    quintuple_1_vec_complex_float_sum_complexity_bucketer,
    triple_1_vec_complex_float_sum_complexity_bucketer, vec_complex_float_sum_complexity_bucketer,
};
use malachite_float::test_util::generators::{
    complex_float_vec_gen, complex_float_vec_part_precs_and_rms_gen_var_1,
    complex_float_vec_part_precs_gen, complex_float_vec_rms_gen_var_1,
};
use malachite_float::{ComparableComplexFloatRef, ComplexFloat};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_complex_float_sum);
    register_demo!(runner, demo_complex_float_sum_debug);
    register_demo!(runner, demo_complex_float_sum_ref);
    register_demo!(runner, demo_complex_float_sum_ref_debug);
    register_demo!(runner, demo_complex_float_sum_prec_round);
    register_demo!(runner, demo_complex_float_sum_prec_round_debug);
    register_demo!(runner, demo_complex_float_sum_prec);
    register_demo!(runner, demo_complex_float_sum_prec_debug);
    register_demo!(runner, demo_complex_float_sum_round);
    register_demo!(runner, demo_complex_float_sum_round_debug);

    register_bench!(runner, benchmark_complex_float_sum_evaluation_strategy);
    register_bench!(runner, benchmark_complex_float_sum_prec_round);
    register_bench!(runner, benchmark_complex_float_sum_prec);
    register_bench!(runner, benchmark_complex_float_sum_round);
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

fn demo_complex_float_sum(gm: GenMode, config: &GenConfig, limit: usize) {
    for xs in complex_float_vec_gen().get(gm, config).take(limit) {
        let z = xs.iter().cloned().sum::<ComplexFloat>();
        println!("ComplexFloat::sum({xs:?}.into_iter()) = {z}");
    }
}

fn demo_complex_float_sum_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for xs in complex_float_vec_gen().get(gm, config).take(limit) {
        let z = xs.iter().cloned().sum::<ComplexFloat>();
        let xs = hex_list(&xs);
        println!(
            "ComplexFloat::sum({xs}.into_iter()) = {:#x}",
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_sum_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for xs in complex_float_vec_gen().get(gm, config).take(limit) {
        let z = xs.iter().sum::<ComplexFloat>();
        println!("ComplexFloat::sum({xs:?}.iter()) = {z}");
    }
}

fn demo_complex_float_sum_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for xs in complex_float_vec_gen().get(gm, config).take(limit) {
        let z = xs.iter().sum::<ComplexFloat>();
        let xs = hex_list(&xs);
        println!(
            "ComplexFloat::sum({xs}.iter()) = {:#x}",
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_sum_prec_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (xs, prec_re, prec_im, rm_re, rm_im) in complex_float_vec_part_precs_and_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = ComplexFloat::sum_prec_round(&xs, prec_re, prec_im, rm_re, rm_im);
        println!(
            "ComplexFloat::sum_prec_round(&{xs:?}, {prec_re}, {prec_im}, {rm_re}, \
{rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_sum_prec_round_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (xs, prec_re, prec_im, rm_re, rm_im) in complex_float_vec_part_precs_and_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = ComplexFloat::sum_prec_round(&xs, prec_re, prec_im, rm_re, rm_im);
        let xs = hex_list(&xs);
        println!(
            "ComplexFloat::sum_prec_round(&{xs}, {prec_re}, {prec_im}, {rm_re}, \
{rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_sum_prec(gm: GenMode, config: &GenConfig, limit: usize) {
    for (xs, prec_re, prec_im) in complex_float_vec_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = ComplexFloat::sum_prec(&xs, prec_re, prec_im);
        println!(
            "ComplexFloat::sum_prec(&{xs:?}, {prec_re}, {prec_im}) = ({z}, {o_re:?}, \
{o_im:?})"
        );
    }
}

fn demo_complex_float_sum_prec_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (xs, prec_re, prec_im) in complex_float_vec_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = ComplexFloat::sum_prec(&xs, prec_re, prec_im);
        let xs = hex_list(&xs);
        println!(
            "ComplexFloat::sum_prec(&{xs}, {prec_re}, {prec_im}) = ({:#x}, {o_re:?}, \
{o_im:?})",
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_sum_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (xs, rm_re, rm_im) in complex_float_vec_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = ComplexFloat::sum_round(&xs, rm_re, rm_im);
        println!(
            "ComplexFloat::sum_round(&{xs:?}, {rm_re}, {rm_im}) = ({z}, {o_re:?}, \
{o_im:?})"
        );
    }
}

fn demo_complex_float_sum_round_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (xs, rm_re, rm_im) in complex_float_vec_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = ComplexFloat::sum_round(&xs, rm_re, rm_im);
        let xs = hex_list(&xs);
        println!(
            "ComplexFloat::sum_round(&{xs}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, \
{o_im:?})",
            ComparableComplexFloatRef(&z)
        );
    }
}

fn benchmark_complex_float_sum_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat::sum(Iterator<Item = ComplexFloat>)",
        BenchmarkType::EvaluationStrategy,
        complex_float_vec_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &vec_complex_float_sum_complexity_bucketer("xs"),
        &mut [
            (
                "ComplexFloat::sum(Iterator<Item = ComplexFloat>)",
                &mut |xs| {
                    no_out!(xs.into_iter().sum::<ComplexFloat>());
                },
            ),
            (
                "ComplexFloat::sum(Iterator<Item = &ComplexFloat>)",
                &mut |xs| {
                    no_out!(xs.iter().sum::<ComplexFloat>());
                },
            ),
        ],
    );
}

fn benchmark_complex_float_sum_prec_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat::sum_prec_round(&[ComplexFloat], u64, u64, RoundingMode, \
RoundingMode)",
        BenchmarkType::Single,
        complex_float_vec_part_precs_and_rms_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quintuple_1_vec_complex_float_sum_complexity_bucketer("xs"),
        &mut [("Malachite", &mut |(xs, prec_re, prec_im, rm_re, rm_im)| {
            no_out!(ComplexFloat::sum_prec_round(
                &xs, prec_re, prec_im, rm_re, rm_im
            ));
        })],
    );
}

fn benchmark_complex_float_sum_prec(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat::sum_prec(&[ComplexFloat], u64, u64)",
        BenchmarkType::Single,
        complex_float_vec_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_vec_complex_float_sum_complexity_bucketer("xs"),
        &mut [("Malachite", &mut |(xs, prec_re, prec_im)| {
            no_out!(ComplexFloat::sum_prec(&xs, prec_re, prec_im));
        })],
    );
}

fn benchmark_complex_float_sum_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat::sum_round(&[ComplexFloat], RoundingMode, RoundingMode)",
        BenchmarkType::Single,
        complex_float_vec_rms_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_vec_complex_float_sum_complexity_bucketer("xs"),
        &mut [("Malachite", &mut |(xs, rm_re, rm_im)| {
            no_out!(ComplexFloat::sum_round(&xs, rm_re, rm_im));
        })],
    );
}
