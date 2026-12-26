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
use malachite_float::test_util::bench::bucketers::{
    octuple_1_2_3_4_complex_big_exponent_float_gaussian_rational_max_complexity_bucketer,
    sextuple_1_2_3_4_complex_big_exponent_float_gaussian_rational_max_complexity_bucketer,
};
use malachite_float::test_util::generators::{
    complex_big_exponent_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1,
    complex_big_exponent_float_triple_gaussian_rational_part_precs_gen,
};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(
        runner,
        demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_val_val_val_ref
    );
    register_demo!(runner, demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_val_val_val_ref_debug);
    register_demo!(
        runner,
        demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_val_val_ref_val
    );
    register_demo!(runner, demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_val_val_ref_val_debug);
    register_demo!(
        runner,
        demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_val_val_ref_ref
    );
    register_demo!(runner, demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_val_val_ref_ref_debug);
    register_demo!(
        runner,
        demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_val_ref_val_val
    );
    register_demo!(runner, demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_val_ref_val_val_debug);
    register_demo!(
        runner,
        demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_val_ref_val_ref
    );
    register_demo!(runner, demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_val_ref_val_ref_debug);
    register_demo!(
        runner,
        demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_val_ref_ref_val
    );
    register_demo!(runner, demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_val_ref_ref_val_debug);
    register_demo!(
        runner,
        demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_val_ref_ref_ref
    );
    register_demo!(runner, demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_val_ref_ref_ref_debug);
    register_demo!(
        runner,
        demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_ref_ref_ref_ref
    );
    register_demo!(runner, demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_ref_ref_ref_ref_debug);
    register_demo!(
        runner,
        demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_assign
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_assign_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_assign_val_val_ref
    );
    register_demo!(runner, demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_assign_val_val_ref_debug);
    register_demo!(
        runner,
        demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_assign_val_ref_val
    );
    register_demo!(runner, demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_assign_val_ref_val_debug);
    register_demo!(
        runner,
        demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_assign_val_ref_ref
    );
    register_demo!(runner, demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_assign_val_ref_ref_debug);
    register_demo!(
        runner,
        demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_assign_ref_val_val
    );
    register_demo!(runner, demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_assign_ref_val_val_debug);
    register_demo!(
        runner,
        demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_assign_ref_val_ref
    );
    register_demo!(runner, demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_assign_ref_val_ref_debug);
    register_demo!(
        runner,
        demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_val
    );
    register_demo!(runner, demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_val_debug);
    register_demo!(
        runner,
        demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_ref
    );
    register_demo!(runner, demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_ref_debug);
    register_demo!(
        runner,
        demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_val_val_val_ref
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_val_val_val_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_val_val_ref_val
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_val_val_ref_val_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_val_val_ref_ref
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_val_val_ref_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_val_ref_val_val
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_val_ref_val_val_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_val_ref_val_ref
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_val_ref_val_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_val_ref_ref_val
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_val_ref_ref_val_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_val_ref_ref_ref
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_val_ref_ref_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_ref_ref_ref_ref
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_ref_ref_ref_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_assign
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_assign_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_assign_val_val_ref
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_assign_val_val_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_assign_val_ref_val
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_assign_val_ref_val_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_assign_val_ref_ref
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_assign_val_ref_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_assign_ref_val_val
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_assign_ref_val_val_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_assign_ref_val_ref
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_assign_ref_val_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_assign_ref_ref_val
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_assign_ref_ref_val_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_assign_ref_ref_ref
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_assign_ref_ref_ref_debug
    );

    register_bench!(runner, benchmark_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_evaluation_strategy);
    register_bench!(runner, benchmark_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_assign_evaluation_strategy);
    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_evaluation_strategy
    );
    register_bench!(runner, benchmark_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_assign_evaluation_strategy);
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        let w_old = w.clone();
        let (r, o_re, o_im) =
            x.mul_add_mul_gaussian_rational_prec_round(y, z, w, prec_re, prec_im, rm_re, rm_im);
        println!(
            "({x_old}).mul_add_mul_gaussian_rational_prec_round({y_old}, {z_old}, \
{w_old}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({r}, {o_re:?}, \
{o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        let w_old = w.clone();
        let (r, o_re, o_im) =
            x.mul_add_mul_gaussian_rational_prec_round(y, z, w, prec_re, prec_im, rm_re, rm_im);
        println!(
            "({x_old:#x}).mul_add_mul_gaussian_rational_prec_round({y_old:#x}, \
{z_old:#x}, {w_old}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({r:#x}, \
{o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_val_val_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        let (r, o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_val_val_val_ref(
            y, z, &w, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "({x_old}).mul_add_mul_gaussian_rational_prec_round_val_val_val_ref({y_old}, \
{z_old}, &{w}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({r}, {o_re:?}, \
{o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_val_val_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        let (r, o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_val_val_val_ref(
            y, z, &w, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "({x_old:#x}).mul_add_mul_gaussian_rational_prec_round_val_val_val_ref({y_old:#x}, \
{z_old:#x}, &{w}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({r:#x}, \
{o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_val_val_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let w_old = w.clone();
        let (r, o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_val_val_ref_val(
            y, &z, w, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "({x_old}).mul_add_mul_gaussian_rational_prec_round_val_val_ref_val({y_old}, \
&{z}, {w_old}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({r}, {o_re:?}, \
{o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_val_val_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let w_old = w.clone();
        let (r, o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_val_val_ref_val(
            y, &z, w, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "({x_old:#x}).mul_add_mul_gaussian_rational_prec_round_val_val_ref_val({y_old:#x}, \
&{z:#x}, {w_old}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({r:#x}, \
{o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_val_val_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (r, o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_val_val_ref_ref(
            y, &z, &w, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "({x_old}).mul_add_mul_gaussian_rational_prec_round_val_val_ref_ref({y_old}, \
&{z}, &{w}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({r}, {o_re:?}, \
{o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_val_val_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (r, o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_val_val_ref_ref(
            y, &z, &w, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "({x_old:#x}).mul_add_mul_gaussian_rational_prec_round_val_val_ref_ref({y_old:#x}, \
&{z:#x}, &{w}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({r:#x}, \
{o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_val_ref_val_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        let w_old = w.clone();
        let (r, o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_val_ref_val_val(
            &y, z, w, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "({x_old}).mul_add_mul_gaussian_rational_prec_round_val_ref_val_val(&{y}, \
{z_old}, {w_old}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({r}, \
{o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_val_ref_val_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        let w_old = w.clone();
        let (r, o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_val_ref_val_val(
            &y, z, w, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "({x_old:#x}).mul_add_mul_gaussian_rational_prec_round_val_ref_val_val(&{y:#x}, \
{z_old:#x}, {w_old}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({r:#x}, \
{o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_val_ref_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        let (r, o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_val_ref_val_ref(
            &y, z, &w, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "({x_old}).mul_add_mul_gaussian_rational_prec_round_val_ref_val_ref(&{y}, \
{z_old}, &{w}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({r}, {o_re:?}, \
{o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_val_ref_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        let (r, o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_val_ref_val_ref(
            &y, z, &w, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "({x_old:#x}).mul_add_mul_gaussian_rational_prec_round_val_ref_val_ref(&{y:#x}, \
{z_old:#x}, &{w}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({r:#x}, \
{o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_val_ref_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let w_old = w.clone();
        let (r, o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_val_ref_ref_val(
            &y, &z, w, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "({x_old}).mul_add_mul_gaussian_rational_prec_round_val_ref_ref_val(&{y}, \
&{z}, {w_old}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({r}, {o_re:?}, \
{o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_val_ref_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let w_old = w.clone();
        let (r, o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_val_ref_ref_val(
            &y, &z, w, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "({x_old:#x}).mul_add_mul_gaussian_rational_prec_round_val_ref_ref_val(&{y:#x}, \
&{z:#x}, {w_old}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({r:#x}, \
{o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_val_ref_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (r, o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_val_ref_ref_ref(
            &y, &z, &w, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "({x_old}).mul_add_mul_gaussian_rational_prec_round_val_ref_ref_ref(&{y}, \
&{z}, &{w}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({r}, {o_re:?}, \
{o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_val_ref_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (r, o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_val_ref_ref_ref(
            &y, &z, &w, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "({x_old:#x}).mul_add_mul_gaussian_rational_prec_round_val_ref_ref_ref(&{y:#x}, \
&{z:#x}, &{w}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({r:#x}, \
{o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_ref_ref_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let (r, o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_ref_ref_ref_ref(
            &y, &z, &w, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "(&{x}).mul_add_mul_gaussian_rational_prec_round_ref_ref_ref_ref(&{y}, \
&{z}, &{w}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({r}, {o_re:?}, \
{o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_ref_ref_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let (r, o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_ref_ref_ref_ref(
            &y, &z, &w, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "(&{x:#x}).mul_add_mul_gaussian_rational_prec_round_ref_ref_ref_ref(&{y:#x}, \
&{z:#x}, &{w}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({r:#x}, \
{o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        let w_old = w.clone();
        let (o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_assign(
            y, z, w, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "x := {x_old}; x.mul_add_mul_gaussian_rational_prec_round_assign({y_old}, \
{z_old}, {w_old}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({o_re:?}, \
{o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        let w_old = w.clone();
        let (o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_assign(
            y, z, w, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "x := {x_old:#x}; \
x.mul_add_mul_gaussian_rational_prec_round_assign({y_old:#x}, {z_old:#x}, \
{w_old}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x \
= {x:#x}"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_assign_val_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        let (o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_assign_val_val_ref(
            y, z, &w, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "x := {x_old}; \
x.mul_add_mul_gaussian_rational_prec_round_assign_val_val_ref({y_old}, \
{z_old}, &{w}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({o_re:?}, \
{o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_assign_val_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        let (o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_assign_val_val_ref(
            y, z, &w, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "x := {x_old:#x}; \
x.mul_add_mul_gaussian_rational_prec_round_assign_val_val_ref({y_old:#x}, \
{z_old:#x}, &{w}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({o_re:?}, \
{o_im:?}); x = {x:#x}"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_assign_val_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let w_old = w.clone();
        let (o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_assign_val_ref_val(
            y, &z, w, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "x := {x_old}; \
x.mul_add_mul_gaussian_rational_prec_round_assign_val_ref_val({y_old}, \
&{z}, {w_old}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({o_re:?}, \
{o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_assign_val_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let w_old = w.clone();
        let (o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_assign_val_ref_val(
            y, &z, w, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "x := {x_old:#x}; \
x.mul_add_mul_gaussian_rational_prec_round_assign_val_ref_val({y_old:#x}, \
&{z:#x}, {w_old}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({o_re:?}, \
{o_im:?}); x = {x:#x}"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_assign_val_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_assign_val_ref_ref(
            y, &z, &w, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "x := {x_old}; \
x.mul_add_mul_gaussian_rational_prec_round_assign_val_ref_ref({y_old}, \
&{z}, &{w}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({o_re:?}, \
{o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_assign_val_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_assign_val_ref_ref(
            y, &z, &w, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "x := {x_old:#x}; \
x.mul_add_mul_gaussian_rational_prec_round_assign_val_ref_ref({y_old:#x}, \
&{z:#x}, &{w}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({o_re:?}, \
{o_im:?}); x = {x:#x}"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_assign_ref_val_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        let w_old = w.clone();
        let (o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_assign_ref_val_val(
            &y, z, w, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "x := {x_old}; \
x.mul_add_mul_gaussian_rational_prec_round_assign_ref_val_val(&{y}, \
{z_old}, {w_old}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({o_re:?}, \
{o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_assign_ref_val_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        let w_old = w.clone();
        let (o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_assign_ref_val_val(
            &y, z, w, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "x := {x_old:#x}; \
x.mul_add_mul_gaussian_rational_prec_round_assign_ref_val_val(&{y:#x}, \
{z_old:#x}, {w_old}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({o_re:?}, \
{o_im:?}); x = {x:#x}"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_assign_ref_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        let (o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_assign_ref_val_ref(
            &y, z, &w, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "x := {x_old}; \
x.mul_add_mul_gaussian_rational_prec_round_assign_ref_val_ref(&{y}, \
{z_old}, &{w}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({o_re:?}, \
{o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_assign_ref_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        let (o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_assign_ref_val_ref(
            &y, z, &w, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "x := {x_old:#x}; \
x.mul_add_mul_gaussian_rational_prec_round_assign_ref_val_ref(&{y:#x}, \
{z_old:#x}, &{w}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({o_re:?}, \
{o_im:?}); x = {x:#x}"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let w_old = w.clone();
        let (o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_val(
            &y, &z, w, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "x := {x_old}; \
x.mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_val(&{y}, &{z}, \
{w_old}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x \
= {x}"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let w_old = w.clone();
        let (o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_val(
            &y, &z, w, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "x := {x_old:#x}; \
x.mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_val(&{y:#x}, \
&{z:#x}, {w_old}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({o_re:?}, \
{o_im:?}); x = {x:#x}"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_ref(
            &y, &z, &w, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "x := {x_old}; \
x.mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_ref(&{y}, &{z}, \
&{w}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x = \
{x}"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_ref(
            &y, &z, &w, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "x := {x_old:#x}; \
x.mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_ref(&{y:#x}, \
&{z:#x}, &{w}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({o_re:?}, \
{o_im:?}); x = {x:#x}"
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat.mul_add_mul_gaussian_rational_prec_round(\
                ComplexBigExponentFloat, ComplexBigExponentFloat, GaussianRational, u64, u64, \
                RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_big_exponent_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config),
        gm.name(),
        limit,
        file_name,
        &octuple_1_2_3_4_complex_big_exponent_float_gaussian_rational_max_complexity_bucketer(
            "x", "y", "z", "w",
        ),
        &mut [
            (
                "ComplexBigExponentFloat.mul_add_mul_gaussian_rational_prec_round(\
                ComplexBigExponentFloat, ComplexBigExponentFloat, GaussianRational, u64, u64, \
                RoundingMode, RoundingMode)",
                &mut |(x, y, z, w, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_prec_round(
                        y, z, w, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexBigExponentFloat.\
                mul_add_mul_gaussian_rational_prec_round_val_val_val_ref(\
                ComplexBigExponentFloat, ComplexBigExponentFloat, &GaussianRational, u64, u64, \
                RoundingMode, RoundingMode)",
                &mut |(x, y, z, w, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_prec_round_val_val_val_ref(
                        y, z, &w, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexBigExponentFloat.\
                mul_add_mul_gaussian_rational_prec_round_val_val_ref_val(\
                ComplexBigExponentFloat, &ComplexBigExponentFloat, GaussianRational, u64, u64, \
                RoundingMode, RoundingMode)",
                &mut |(x, y, z, w, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_prec_round_val_val_ref_val(
                        y, &z, w, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexBigExponentFloat.\
                mul_add_mul_gaussian_rational_prec_round_val_val_ref_ref(\
                ComplexBigExponentFloat, &ComplexBigExponentFloat, &GaussianRational, u64, u64, \
                RoundingMode, RoundingMode)",
                &mut |(x, y, z, w, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_prec_round_val_val_ref_ref(
                        y, &z, &w, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexBigExponentFloat.\
                mul_add_mul_gaussian_rational_prec_round_val_ref_val_val(\
                &ComplexBigExponentFloat, ComplexBigExponentFloat, GaussianRational, u64, u64, \
                RoundingMode, RoundingMode)",
                &mut |(x, y, z, w, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_prec_round_val_ref_val_val(
                        &y, z, w, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexBigExponentFloat.\
                mul_add_mul_gaussian_rational_prec_round_val_ref_val_ref(\
                &ComplexBigExponentFloat, ComplexBigExponentFloat, &GaussianRational, u64, u64, \
                RoundingMode, RoundingMode)",
                &mut |(x, y, z, w, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_prec_round_val_ref_val_ref(
                        &y, z, &w, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexBigExponentFloat.\
                mul_add_mul_gaussian_rational_prec_round_val_ref_ref_val(\
                &ComplexBigExponentFloat, &ComplexBigExponentFloat, GaussianRational, u64, u64, \
                RoundingMode, RoundingMode)",
                &mut |(x, y, z, w, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_prec_round_val_ref_ref_val(
                        &y, &z, w, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexBigExponentFloat.\
                mul_add_mul_gaussian_rational_prec_round_val_ref_ref_ref(\
                &ComplexBigExponentFloat, &ComplexBigExponentFloat, &GaussianRational, u64, u64, \
                RoundingMode, RoundingMode)",
                &mut |(x, y, z, w, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_prec_round_val_ref_ref_ref(
                        &y, &z, &w, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
            (
                "(&ComplexBigExponentFloat).\
                mul_add_mul_gaussian_rational_prec_round_ref_ref_ref_ref(\
                &ComplexBigExponentFloat, &ComplexBigExponentFloat, &GaussianRational, u64, u64, \
                RoundingMode, RoundingMode)",
                &mut |(x, y, z, w, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_prec_round_ref_ref_ref_ref(
                        &y, &z, &w, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
        ],
    );
}

fn benchmark_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_round_assign_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat.mul_add_mul_gaussian_rational_prec_round_assign(\
                ComplexBigExponentFloat, ComplexBigExponentFloat, GaussianRational, u64, u64, \
                RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_big_exponent_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config),
        gm.name(),
        limit,
        file_name,
        &octuple_1_2_3_4_complex_big_exponent_float_gaussian_rational_max_complexity_bucketer(
            "x", "y", "z", "w",
        ),
        &mut [
            (
                "ComplexBigExponentFloat.mul_add_mul_gaussian_rational_prec_round_assign(\
                ComplexBigExponentFloat, ComplexBigExponentFloat, GaussianRational, u64, u64, \
                RoundingMode, RoundingMode)",
                &mut |(mut x, y, z, w, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_prec_round_assign(
                        y, z, w, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexBigExponentFloat.\
                mul_add_mul_gaussian_rational_prec_round_assign_val_val_ref(\
                ComplexBigExponentFloat, ComplexBigExponentFloat, &GaussianRational, u64, u64, \
                RoundingMode, RoundingMode)",
                &mut |(mut x, y, z, w, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(
                        x.mul_add_mul_gaussian_rational_prec_round_assign_val_val_ref(
                            y, z, &w, prec_re, prec_im, rm_re, rm_im
                        )
                    );
                },
            ),
            (
                "ComplexBigExponentFloat.\
                mul_add_mul_gaussian_rational_prec_round_assign_val_ref_val(\
                ComplexBigExponentFloat, &ComplexBigExponentFloat, GaussianRational, u64, u64, \
                RoundingMode, RoundingMode)",
                &mut |(mut x, y, z, w, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(
                        x.mul_add_mul_gaussian_rational_prec_round_assign_val_ref_val(
                            y, &z, w, prec_re, prec_im, rm_re, rm_im
                        )
                    );
                },
            ),
            (
                "ComplexBigExponentFloat.\
                mul_add_mul_gaussian_rational_prec_round_assign_val_ref_ref(\
                ComplexBigExponentFloat, &ComplexBigExponentFloat, &GaussianRational, u64, u64, \
                RoundingMode, RoundingMode)",
                &mut |(mut x, y, z, w, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(
                        x.mul_add_mul_gaussian_rational_prec_round_assign_val_ref_ref(
                            y, &z, &w, prec_re, prec_im, rm_re, rm_im
                        )
                    );
                },
            ),
            (
                "ComplexBigExponentFloat.\
                mul_add_mul_gaussian_rational_prec_round_assign_ref_val_val(\
                &ComplexBigExponentFloat, ComplexBigExponentFloat, GaussianRational, u64, u64, \
                RoundingMode, RoundingMode)",
                &mut |(mut x, y, z, w, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(
                        x.mul_add_mul_gaussian_rational_prec_round_assign_ref_val_val(
                            &y, z, w, prec_re, prec_im, rm_re, rm_im
                        )
                    );
                },
            ),
            (
                "ComplexBigExponentFloat.\
                mul_add_mul_gaussian_rational_prec_round_assign_ref_val_ref(\
                &ComplexBigExponentFloat, ComplexBigExponentFloat, &GaussianRational, u64, u64, \
                RoundingMode, RoundingMode)",
                &mut |(mut x, y, z, w, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(
                        x.mul_add_mul_gaussian_rational_prec_round_assign_ref_val_ref(
                            &y, z, &w, prec_re, prec_im, rm_re, rm_im
                        )
                    );
                },
            ),
            (
                "ComplexBigExponentFloat.\
                mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_val(\
                &ComplexBigExponentFloat, &ComplexBigExponentFloat, GaussianRational, u64, u64, \
                RoundingMode, RoundingMode)",
                &mut |(mut x, y, z, w, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(
                        x.mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_val(
                            &y, &z, w, prec_re, prec_im, rm_re, rm_im
                        )
                    );
                },
            ),
            (
                "ComplexBigExponentFloat.\
                mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_ref(\
                &ComplexBigExponentFloat, &ComplexBigExponentFloat, &GaussianRational, u64, u64, \
                RoundingMode, RoundingMode)",
                &mut |(mut x, y, z, w, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(
                        x.mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_ref(
                            &y, &z, &w, prec_re, prec_im, rm_re, rm_im
                        )
                    );
                },
            ),
        ],
    );
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        let w_old = w.clone();
        let (r, o_re, o_im) = x.mul_add_mul_gaussian_rational_prec(y, z, w, prec_re, prec_im);
        println!(
            "({x_old}).mul_add_mul_gaussian_rational_prec({y_old}, {z_old}, {w_old}, \
{prec_re}, {prec_im}) = ({r}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        let w_old = w.clone();
        let (r, o_re, o_im) = x.mul_add_mul_gaussian_rational_prec(y, z, w, prec_re, prec_im);
        println!(
            "({x_old:#x}).mul_add_mul_gaussian_rational_prec({y_old:#x}, {z_old:#x}, \
{w_old}, {prec_re}, {prec_im}) = ({r:#x}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_val_val_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        let (r, o_re, o_im) =
            x.mul_add_mul_gaussian_rational_prec_val_val_val_ref(y, z, &w, prec_re, prec_im);
        println!(
            "({x_old}).mul_add_mul_gaussian_rational_prec_val_val_val_ref({y_old}, \
{z_old}, &{w}, {prec_re}, {prec_im}) = ({r}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_val_val_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        let (r, o_re, o_im) =
            x.mul_add_mul_gaussian_rational_prec_val_val_val_ref(y, z, &w, prec_re, prec_im);
        println!(
            "({x_old:#x}).mul_add_mul_gaussian_rational_prec_val_val_val_ref({y_old:#x}, \
{z_old:#x}, &{w}, {prec_re}, {prec_im}) = ({r:#x}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_val_val_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let w_old = w.clone();
        let (r, o_re, o_im) =
            x.mul_add_mul_gaussian_rational_prec_val_val_ref_val(y, &z, w, prec_re, prec_im);
        println!(
            "({x_old}).mul_add_mul_gaussian_rational_prec_val_val_ref_val({y_old}, \
&{z}, {w_old}, {prec_re}, {prec_im}) = ({r}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_val_val_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let w_old = w.clone();
        let (r, o_re, o_im) =
            x.mul_add_mul_gaussian_rational_prec_val_val_ref_val(y, &z, w, prec_re, prec_im);
        println!(
            "({x_old:#x}).mul_add_mul_gaussian_rational_prec_val_val_ref_val({y_old:#x}, \
&{z:#x}, {w_old}, {prec_re}, {prec_im}) = ({r:#x}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_val_val_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (r, o_re, o_im) =
            x.mul_add_mul_gaussian_rational_prec_val_val_ref_ref(y, &z, &w, prec_re, prec_im);
        println!(
            "({x_old}).mul_add_mul_gaussian_rational_prec_val_val_ref_ref({y_old}, \
&{z}, &{w}, {prec_re}, {prec_im}) = ({r}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_val_val_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (r, o_re, o_im) =
            x.mul_add_mul_gaussian_rational_prec_val_val_ref_ref(y, &z, &w, prec_re, prec_im);
        println!(
            "({x_old:#x}).mul_add_mul_gaussian_rational_prec_val_val_ref_ref({y_old:#x}, \
&{z:#x}, &{w}, {prec_re}, {prec_im}) = ({r:#x}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_val_ref_val_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        let w_old = w.clone();
        let (r, o_re, o_im) =
            x.mul_add_mul_gaussian_rational_prec_val_ref_val_val(&y, z, w, prec_re, prec_im);
        println!(
            "({x_old}).mul_add_mul_gaussian_rational_prec_val_ref_val_val(&{y}, \
{z_old}, {w_old}, {prec_re}, {prec_im}) = ({r}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_val_ref_val_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        let w_old = w.clone();
        let (r, o_re, o_im) =
            x.mul_add_mul_gaussian_rational_prec_val_ref_val_val(&y, z, w, prec_re, prec_im);
        println!(
            "({x_old:#x}).mul_add_mul_gaussian_rational_prec_val_ref_val_val(&{y:#x}, \
{z_old:#x}, {w_old}, {prec_re}, {prec_im}) = ({r:#x}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_val_ref_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        let (r, o_re, o_im) =
            x.mul_add_mul_gaussian_rational_prec_val_ref_val_ref(&y, z, &w, prec_re, prec_im);
        println!(
            "({x_old}).mul_add_mul_gaussian_rational_prec_val_ref_val_ref(&{y}, \
{z_old}, &{w}, {prec_re}, {prec_im}) = ({r}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_val_ref_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        let (r, o_re, o_im) =
            x.mul_add_mul_gaussian_rational_prec_val_ref_val_ref(&y, z, &w, prec_re, prec_im);
        println!(
            "({x_old:#x}).mul_add_mul_gaussian_rational_prec_val_ref_val_ref(&{y:#x}, \
{z_old:#x}, &{w}, {prec_re}, {prec_im}) = ({r:#x}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_val_ref_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let w_old = w.clone();
        let (r, o_re, o_im) =
            x.mul_add_mul_gaussian_rational_prec_val_ref_ref_val(&y, &z, w, prec_re, prec_im);
        println!(
            "({x_old}).mul_add_mul_gaussian_rational_prec_val_ref_ref_val(&{y}, &{z}, \
{w_old}, {prec_re}, {prec_im}) = ({r}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_val_ref_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let w_old = w.clone();
        let (r, o_re, o_im) =
            x.mul_add_mul_gaussian_rational_prec_val_ref_ref_val(&y, &z, w, prec_re, prec_im);
        println!(
            "({x_old:#x}).mul_add_mul_gaussian_rational_prec_val_ref_ref_val(&{y:#x}, \
&{z:#x}, {w_old}, {prec_re}, {prec_im}) = ({r:#x}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_val_ref_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (r, o_re, o_im) =
            x.mul_add_mul_gaussian_rational_prec_val_ref_ref_ref(&y, &z, &w, prec_re, prec_im);
        println!(
            "({x_old}).mul_add_mul_gaussian_rational_prec_val_ref_ref_ref(&{y}, &{z}, \
&{w}, {prec_re}, {prec_im}) = ({r}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_val_ref_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (r, o_re, o_im) =
            x.mul_add_mul_gaussian_rational_prec_val_ref_ref_ref(&y, &z, &w, prec_re, prec_im);
        println!(
            "({x_old:#x}).mul_add_mul_gaussian_rational_prec_val_ref_ref_ref(&{y:#x}, \
&{z:#x}, &{w}, {prec_re}, {prec_im}) = ({r:#x}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_ref_ref_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_gen()
            .get(gm, config)
            .take(limit)
    {
        let (r, o_re, o_im) =
            x.mul_add_mul_gaussian_rational_prec_ref_ref_ref_ref(&y, &z, &w, prec_re, prec_im);
        println!(
            "(&{x}).mul_add_mul_gaussian_rational_prec_ref_ref_ref_ref(&{y}, &{z}, \
&{w}, {prec_re}, {prec_im}) = ({r}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_ref_ref_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_gen()
            .get(gm, config)
            .take(limit)
    {
        let (r, o_re, o_im) =
            x.mul_add_mul_gaussian_rational_prec_ref_ref_ref_ref(&y, &z, &w, prec_re, prec_im);
        println!(
            "(&{x:#x}).mul_add_mul_gaussian_rational_prec_ref_ref_ref_ref(&{y:#x}, \
&{z:#x}, &{w}, {prec_re}, {prec_im}) = ({r:#x}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        let w_old = w.clone();
        let (o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_assign(y, z, w, prec_re, prec_im);
        println!(
            "x := {x_old}; x.mul_add_mul_gaussian_rational_prec_assign({y_old}, \
{z_old}, {w_old}, {prec_re}, {prec_im}) = ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        let w_old = w.clone();
        let (o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_assign(y, z, w, prec_re, prec_im);
        println!(
            "x := {x_old:#x}; x.mul_add_mul_gaussian_rational_prec_assign({y_old:#x}, \
{z_old:#x}, {w_old}, {prec_re}, {prec_im}) = ({o_re:?}, {o_im:?}); x = \
{x:#x}"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_assign_val_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        let (o_re, o_im) =
            x.mul_add_mul_gaussian_rational_prec_assign_val_val_ref(y, z, &w, prec_re, prec_im);
        println!(
            "x := {x_old}; \
x.mul_add_mul_gaussian_rational_prec_assign_val_val_ref({y_old}, {z_old}, \
&{w}, {prec_re}, {prec_im}) = ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_assign_val_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        let (o_re, o_im) =
            x.mul_add_mul_gaussian_rational_prec_assign_val_val_ref(y, z, &w, prec_re, prec_im);
        println!(
            "x := {x_old:#x}; \
x.mul_add_mul_gaussian_rational_prec_assign_val_val_ref({y_old:#x}, \
{z_old:#x}, &{w}, {prec_re}, {prec_im}) = ({o_re:?}, {o_im:?}); x = {x:#x}"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_assign_val_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let w_old = w.clone();
        let (o_re, o_im) =
            x.mul_add_mul_gaussian_rational_prec_assign_val_ref_val(y, &z, w, prec_re, prec_im);
        println!(
            "x := {x_old}; \
x.mul_add_mul_gaussian_rational_prec_assign_val_ref_val({y_old}, &{z}, \
{w_old}, {prec_re}, {prec_im}) = ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_assign_val_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let w_old = w.clone();
        let (o_re, o_im) =
            x.mul_add_mul_gaussian_rational_prec_assign_val_ref_val(y, &z, w, prec_re, prec_im);
        println!(
            "x := {x_old:#x}; \
x.mul_add_mul_gaussian_rational_prec_assign_val_ref_val({y_old:#x}, \
&{z:#x}, {w_old}, {prec_re}, {prec_im}) = ({o_re:?}, {o_im:?}); x = {x:#x}"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_assign_val_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (o_re, o_im) =
            x.mul_add_mul_gaussian_rational_prec_assign_val_ref_ref(y, &z, &w, prec_re, prec_im);
        println!(
            "x := {x_old}; \
x.mul_add_mul_gaussian_rational_prec_assign_val_ref_ref({y_old}, &{z}, \
&{w}, {prec_re}, {prec_im}) = ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_assign_val_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (o_re, o_im) =
            x.mul_add_mul_gaussian_rational_prec_assign_val_ref_ref(y, &z, &w, prec_re, prec_im);
        println!(
            "x := {x_old:#x}; \
x.mul_add_mul_gaussian_rational_prec_assign_val_ref_ref({y_old:#x}, \
&{z:#x}, &{w}, {prec_re}, {prec_im}) = ({o_re:?}, {o_im:?}); x = {x:#x}"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_assign_ref_val_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        let w_old = w.clone();
        let (o_re, o_im) =
            x.mul_add_mul_gaussian_rational_prec_assign_ref_val_val(&y, z, w, prec_re, prec_im);
        println!(
            "x := {x_old}; \
x.mul_add_mul_gaussian_rational_prec_assign_ref_val_val(&{y}, {z_old}, \
{w_old}, {prec_re}, {prec_im}) = ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_assign_ref_val_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        let w_old = w.clone();
        let (o_re, o_im) =
            x.mul_add_mul_gaussian_rational_prec_assign_ref_val_val(&y, z, w, prec_re, prec_im);
        println!(
            "x := {x_old:#x}; \
x.mul_add_mul_gaussian_rational_prec_assign_ref_val_val(&{y:#x}, \
{z_old:#x}, {w_old}, {prec_re}, {prec_im}) = ({o_re:?}, {o_im:?}); x = \
{x:#x}"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_assign_ref_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        let (o_re, o_im) =
            x.mul_add_mul_gaussian_rational_prec_assign_ref_val_ref(&y, z, &w, prec_re, prec_im);
        println!(
            "x := {x_old}; \
x.mul_add_mul_gaussian_rational_prec_assign_ref_val_ref(&{y}, {z_old}, \
&{w}, {prec_re}, {prec_im}) = ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_assign_ref_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        let (o_re, o_im) =
            x.mul_add_mul_gaussian_rational_prec_assign_ref_val_ref(&y, z, &w, prec_re, prec_im);
        println!(
            "x := {x_old:#x}; \
x.mul_add_mul_gaussian_rational_prec_assign_ref_val_ref(&{y:#x}, \
{z_old:#x}, &{w}, {prec_re}, {prec_im}) = ({o_re:?}, {o_im:?}); x = {x:#x}"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_assign_ref_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let w_old = w.clone();
        let (o_re, o_im) =
            x.mul_add_mul_gaussian_rational_prec_assign_ref_ref_val(&y, &z, w, prec_re, prec_im);
        println!(
            "x := {x_old}; \
x.mul_add_mul_gaussian_rational_prec_assign_ref_ref_val(&{y}, &{z}, \
{w_old}, {prec_re}, {prec_im}) = ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_assign_ref_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let w_old = w.clone();
        let (o_re, o_im) =
            x.mul_add_mul_gaussian_rational_prec_assign_ref_ref_val(&y, &z, w, prec_re, prec_im);
        println!(
            "x := {x_old:#x}; \
x.mul_add_mul_gaussian_rational_prec_assign_ref_ref_val(&{y:#x}, &{z:#x}, \
{w_old}, {prec_re}, {prec_im}) = ({o_re:?}, {o_im:?}); x = {x:#x}"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_assign_ref_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) =
            x.mul_add_mul_gaussian_rational_prec_assign_ref_ref_ref(&y, &z, &w, prec_re, prec_im);
        println!(
            "x := {x_old}; \
x.mul_add_mul_gaussian_rational_prec_assign_ref_ref_ref(&{y}, &{z}, &{w}, \
{prec_re}, {prec_im}) = ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_assign_ref_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im) in
        complex_big_exponent_float_triple_gaussian_rational_part_precs_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) =
            x.mul_add_mul_gaussian_rational_prec_assign_ref_ref_ref(&y, &z, &w, prec_re, prec_im);
        println!(
            "x := {x_old:#x}; \
x.mul_add_mul_gaussian_rational_prec_assign_ref_ref_ref(&{y:#x}, &{z:#x}, \
&{w}, {prec_re}, {prec_im}) = ({o_re:?}, {o_im:?}); x = {x:#x}"
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat.mul_add_mul_gaussian_rational_prec(\
                ComplexBigExponentFloat, ComplexBigExponentFloat, GaussianRational, u64, u64)",
        BenchmarkType::EvaluationStrategy,
        complex_big_exponent_float_triple_gaussian_rational_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &sextuple_1_2_3_4_complex_big_exponent_float_gaussian_rational_max_complexity_bucketer(
            "x", "y", "z", "w",
        ),
        &mut [
            (
                "ComplexBigExponentFloat.mul_add_mul_gaussian_rational_prec(\
                ComplexBigExponentFloat, ComplexBigExponentFloat, GaussianRational, u64, u64)",
                &mut |(x, y, z, w, prec_re, prec_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_prec(y, z, w, prec_re, prec_im));
                },
            ),
            (
                "ComplexBigExponentFloat.mul_add_mul_gaussian_rational_prec_val_val_val_ref(\
                ComplexBigExponentFloat, ComplexBigExponentFloat, &GaussianRational, u64, u64)",
                &mut |(x, y, z, w, prec_re, prec_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_prec_val_val_val_ref(
                        y, z, &w, prec_re, prec_im
                    ));
                },
            ),
            (
                "ComplexBigExponentFloat.mul_add_mul_gaussian_rational_prec_val_val_ref_val(\
                ComplexBigExponentFloat, &ComplexBigExponentFloat, GaussianRational, u64, u64)",
                &mut |(x, y, z, w, prec_re, prec_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_prec_val_val_ref_val(
                        y, &z, w, prec_re, prec_im
                    ));
                },
            ),
            (
                "ComplexBigExponentFloat.mul_add_mul_gaussian_rational_prec_val_val_ref_ref(\
                ComplexBigExponentFloat, &ComplexBigExponentFloat, &GaussianRational, u64, u64)",
                &mut |(x, y, z, w, prec_re, prec_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_prec_val_val_ref_ref(
                        y, &z, &w, prec_re, prec_im
                    ));
                },
            ),
            (
                "ComplexBigExponentFloat.mul_add_mul_gaussian_rational_prec_val_ref_val_val(\
                &ComplexBigExponentFloat, ComplexBigExponentFloat, GaussianRational, u64, u64)",
                &mut |(x, y, z, w, prec_re, prec_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_prec_val_ref_val_val(
                        &y, z, w, prec_re, prec_im
                    ));
                },
            ),
            (
                "ComplexBigExponentFloat.mul_add_mul_gaussian_rational_prec_val_ref_val_ref(\
                &ComplexBigExponentFloat, ComplexBigExponentFloat, &GaussianRational, u64, u64)",
                &mut |(x, y, z, w, prec_re, prec_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_prec_val_ref_val_ref(
                        &y, z, &w, prec_re, prec_im
                    ));
                },
            ),
            (
                "ComplexBigExponentFloat.mul_add_mul_gaussian_rational_prec_val_ref_ref_val(\
                &ComplexBigExponentFloat, &ComplexBigExponentFloat, GaussianRational, u64, u64)",
                &mut |(x, y, z, w, prec_re, prec_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_prec_val_ref_ref_val(
                        &y, &z, w, prec_re, prec_im
                    ));
                },
            ),
            (
                "ComplexBigExponentFloat.mul_add_mul_gaussian_rational_prec_val_ref_ref_ref(\
                &ComplexBigExponentFloat, &ComplexBigExponentFloat, &GaussianRational, u64, u64)",
                &mut |(x, y, z, w, prec_re, prec_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_prec_val_ref_ref_ref(
                        &y, &z, &w, prec_re, prec_im
                    ));
                },
            ),
            (
                "(&ComplexBigExponentFloat).mul_add_mul_gaussian_rational_prec_ref_ref_ref_ref(\
                &ComplexBigExponentFloat, &ComplexBigExponentFloat, &GaussianRational, u64, u64)",
                &mut |(x, y, z, w, prec_re, prec_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_prec_ref_ref_ref_ref(
                        &y, &z, &w, prec_re, prec_im
                    ));
                },
            ),
        ],
    );
}

fn benchmark_complex_big_exponent_float_mul_add_mul_gaussian_rational_prec_assign_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat.mul_add_mul_gaussian_rational_prec_assign(\
                ComplexBigExponentFloat, ComplexBigExponentFloat, GaussianRational, u64, u64)",
        BenchmarkType::EvaluationStrategy,
        complex_big_exponent_float_triple_gaussian_rational_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &sextuple_1_2_3_4_complex_big_exponent_float_gaussian_rational_max_complexity_bucketer(
            "x", "y", "z", "w",
        ),
        &mut [
            (
                "ComplexBigExponentFloat.mul_add_mul_gaussian_rational_prec_assign(\
                ComplexBigExponentFloat, ComplexBigExponentFloat, GaussianRational, u64, u64)",
                &mut |(mut x, y, z, w, prec_re, prec_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_prec_assign(y, z, w, prec_re, prec_im));
                },
            ),
            (
                "ComplexBigExponentFloat.mul_add_mul_gaussian_rational_prec_assign_val_val_ref(\
                ComplexBigExponentFloat, ComplexBigExponentFloat, &GaussianRational, u64, u64)",
                &mut |(mut x, y, z, w, prec_re, prec_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_prec_assign_val_val_ref(
                        y, z, &w, prec_re, prec_im
                    ));
                },
            ),
            (
                "ComplexBigExponentFloat.mul_add_mul_gaussian_rational_prec_assign_val_ref_val(\
                ComplexBigExponentFloat, &ComplexBigExponentFloat, GaussianRational, u64, u64)",
                &mut |(mut x, y, z, w, prec_re, prec_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_prec_assign_val_ref_val(
                        y, &z, w, prec_re, prec_im
                    ));
                },
            ),
            (
                "ComplexBigExponentFloat.mul_add_mul_gaussian_rational_prec_assign_val_ref_ref(\
                ComplexBigExponentFloat, &ComplexBigExponentFloat, &GaussianRational, u64, u64)",
                &mut |(mut x, y, z, w, prec_re, prec_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_prec_assign_val_ref_ref(
                        y, &z, &w, prec_re, prec_im
                    ));
                },
            ),
            (
                "ComplexBigExponentFloat.mul_add_mul_gaussian_rational_prec_assign_ref_val_val(\
                &ComplexBigExponentFloat, ComplexBigExponentFloat, GaussianRational, u64, u64)",
                &mut |(mut x, y, z, w, prec_re, prec_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_prec_assign_ref_val_val(
                        &y, z, w, prec_re, prec_im
                    ));
                },
            ),
            (
                "ComplexBigExponentFloat.mul_add_mul_gaussian_rational_prec_assign_ref_val_ref(\
                &ComplexBigExponentFloat, ComplexBigExponentFloat, &GaussianRational, u64, u64)",
                &mut |(mut x, y, z, w, prec_re, prec_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_prec_assign_ref_val_ref(
                        &y, z, &w, prec_re, prec_im
                    ));
                },
            ),
            (
                "ComplexBigExponentFloat.mul_add_mul_gaussian_rational_prec_assign_ref_ref_val(\
                &ComplexBigExponentFloat, &ComplexBigExponentFloat, GaussianRational, u64, u64)",
                &mut |(mut x, y, z, w, prec_re, prec_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_prec_assign_ref_ref_val(
                        &y, &z, w, prec_re, prec_im
                    ));
                },
            ),
            (
                "ComplexBigExponentFloat.mul_add_mul_gaussian_rational_prec_assign_ref_ref_ref(\
                &ComplexBigExponentFloat, &ComplexBigExponentFloat, &GaussianRational, u64, u64)",
                &mut |(mut x, y, z, w, prec_re, prec_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_prec_assign_ref_ref_ref(
                        &y, &z, &w, prec_re, prec_im
                    ));
                },
            ),
        ],
    );
}
