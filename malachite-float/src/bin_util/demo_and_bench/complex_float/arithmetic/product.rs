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
    quintuple_1_vec_complex_float_sum_complexity_bucketer,
    triple_1_vec_complex_float_sum_complexity_bucketer, vec_complex_float_sum_complexity_bucketer,
};
use malachite_float::test_util::generators::{
    complex_float_vec_gen, complex_float_vec_part_precs_and_rms_gen_var_2,
    complex_float_vec_part_precs_gen, complex_float_vec_rms_gen_var_2,
};
use malachite_float::{ComparableComplexFloatRef, ComplexFloat};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_complex_float_product);
    register_demo!(runner, demo_complex_float_product_debug);
    register_demo!(runner, demo_complex_float_product_ref);
    register_demo!(runner, demo_complex_float_product_ref_debug);
    register_demo!(runner, demo_complex_float_product_prec_round);
    register_demo!(runner, demo_complex_float_product_prec_round_debug);
    register_demo!(runner, demo_complex_float_product_prec);
    register_demo!(runner, demo_complex_float_product_prec_debug);
    register_demo!(runner, demo_complex_float_product_round);
    register_demo!(runner, demo_complex_float_product_round_debug);

    register_bench!(runner, benchmark_complex_float_product_evaluation_strategy);
    register_bench!(runner, benchmark_complex_float_product_prec_round);
    register_bench!(runner, benchmark_complex_float_product_prec);
    register_bench!(runner, benchmark_complex_float_product_round);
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

fn demo_complex_float_product(gm: GenMode, config: &GenConfig, limit: usize) {
    for xs in complex_float_vec_gen().get(gm, config).take(limit) {
        let z = xs.iter().cloned().product::<ComplexFloat>();
        println!("ComplexFloat::product({xs:?}.into_iter()) = {z}");
    }
}

fn demo_complex_float_product_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for xs in complex_float_vec_gen().get(gm, config).take(limit) {
        let z = xs.iter().cloned().product::<ComplexFloat>();
        let xs = hex_list(&xs);
        println!(
            "ComplexFloat::product({xs}.into_iter()) = {:#x}",
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_product_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for xs in complex_float_vec_gen().get(gm, config).take(limit) {
        let z = xs.iter().product::<ComplexFloat>();
        println!("ComplexFloat::product({xs:?}.iter()) = {z}");
    }
}

fn demo_complex_float_product_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for xs in complex_float_vec_gen().get(gm, config).take(limit) {
        let z = xs.iter().product::<ComplexFloat>();
        let xs = hex_list(&xs);
        println!(
            "ComplexFloat::product({xs}.iter()) = {:#x}",
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_product_prec_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (xs, prec_re, prec_im, rm_re, rm_im) in complex_float_vec_part_precs_and_rms_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = ComplexFloat::product_prec_round(&xs, prec_re, prec_im, rm_re, rm_im);
        println!(
            "ComplexFloat::product_prec_round(&{xs:?}, {prec_re}, {prec_im}, {rm_re}, \
{rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_product_prec_round_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (xs, prec_re, prec_im, rm_re, rm_im) in complex_float_vec_part_precs_and_rms_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = ComplexFloat::product_prec_round(&xs, prec_re, prec_im, rm_re, rm_im);
        let xs = hex_list(&xs);
        println!(
            "ComplexFloat::product_prec_round(&{xs}, {prec_re}, {prec_im}, {rm_re}, \
{rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_product_prec(gm: GenMode, config: &GenConfig, limit: usize) {
    for (xs, prec_re, prec_im) in complex_float_vec_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = ComplexFloat::product_prec(&xs, prec_re, prec_im);
        println!(
            "ComplexFloat::product_prec(&{xs:?}, {prec_re}, {prec_im}) = ({z}, {o_re:?}, \
{o_im:?})"
        );
    }
}

fn demo_complex_float_product_prec_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (xs, prec_re, prec_im) in complex_float_vec_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = ComplexFloat::product_prec(&xs, prec_re, prec_im);
        let xs = hex_list(&xs);
        println!(
            "ComplexFloat::product_prec(&{xs}, {prec_re}, {prec_im}) = ({:#x}, {o_re:?}, \
{o_im:?})",
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_product_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (xs, rm_re, rm_im) in complex_float_vec_rms_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = ComplexFloat::product_round(&xs, rm_re, rm_im);
        println!(
            "ComplexFloat::product_round(&{xs:?}, {rm_re}, {rm_im}) = ({z}, {o_re:?}, \
{o_im:?})"
        );
    }
}

fn demo_complex_float_product_round_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (xs, rm_re, rm_im) in complex_float_vec_rms_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = ComplexFloat::product_round(&xs, rm_re, rm_im);
        let xs = hex_list(&xs);
        println!(
            "ComplexFloat::product_round(&{xs}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, \
{o_im:?})",
            ComparableComplexFloatRef(&z)
        );
    }
}

fn benchmark_complex_float_product_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat::product(Iterator<Item = ComplexFloat>)",
        BenchmarkType::EvaluationStrategy,
        complex_float_vec_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &vec_complex_float_sum_complexity_bucketer("xs"),
        &mut [
            (
                "ComplexFloat::product(Iterator<Item = ComplexFloat>)",
                &mut |xs| {
                    no_out!(xs.into_iter().product::<ComplexFloat>());
                },
            ),
            (
                "ComplexFloat::product(Iterator<Item = &ComplexFloat>)",
                &mut |xs| {
                    no_out!(xs.iter().product::<ComplexFloat>());
                },
            ),
        ],
    );
}

fn benchmark_complex_float_product_prec_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat::product_prec_round(&[ComplexFloat], u64, u64, RoundingMode, \
RoundingMode)",
        BenchmarkType::Single,
        complex_float_vec_part_precs_and_rms_gen_var_2().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quintuple_1_vec_complex_float_sum_complexity_bucketer("xs"),
        &mut [("Malachite", &mut |(xs, prec_re, prec_im, rm_re, rm_im)| {
            no_out!(ComplexFloat::product_prec_round(
                &xs, prec_re, prec_im, rm_re, rm_im
            ));
        })],
    );
}

fn benchmark_complex_float_product_prec(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat::product_prec(&[ComplexFloat], u64, u64)",
        BenchmarkType::Single,
        complex_float_vec_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_vec_complex_float_sum_complexity_bucketer("xs"),
        &mut [("Malachite", &mut |(xs, prec_re, prec_im)| {
            no_out!(ComplexFloat::product_prec(&xs, prec_re, prec_im));
        })],
    );
}

fn benchmark_complex_float_product_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat::product_round(&[ComplexFloat], RoundingMode, RoundingMode)",
        BenchmarkType::Single,
        complex_float_vec_rms_gen_var_2().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_vec_complex_float_sum_complexity_bucketer("xs"),
        &mut [("Malachite", &mut |(xs, rm_re, rm_im)| {
            no_out!(ComplexFloat::product_round(&xs, rm_re, rm_im));
        })],
    );
}
