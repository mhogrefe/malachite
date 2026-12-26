// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::arithmetic::traits::{MulAddMul, MulAddMulAssign};
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_float::ComparableComplexFloatRef;
use malachite_float::test_util::bench::bucketers::{
    octuple_1_2_3_4_complex_float_gaussian_rational_max_complexity_bucketer,
    quadruple_1_2_3_4_complex_float_gaussian_rational_max_complexity_bucketer,
    sextuple_1_2_3_4_complex_float_gaussian_rational_max_complexity_bucketer,
};
use malachite_float::test_util::generators::{
    complex_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1,
    complex_float_triple_gaussian_rational_part_precs_gen,
    complex_float_triple_gaussian_rational_quadruple_gen,
    complex_float_triple_gaussian_rational_rms_gen_var_1,
};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_complex_float_mul_add_mul_gaussian_rational);
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_val_val_val_ref
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_val_val_val_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_val_val_ref_val
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_val_val_ref_val_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_val_val_ref_ref
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_val_val_ref_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_val_ref_val_val
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_val_ref_val_val_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_val_ref_val_ref
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_val_ref_val_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_val_ref_ref_val
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_val_ref_ref_val_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_val_ref_ref_ref
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_val_ref_ref_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_ref_ref_ref_ref
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_ref_ref_ref_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_assign
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_assign_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_assign_val_val_ref
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_assign_val_val_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_assign_val_ref_val
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_assign_val_ref_val_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_assign_val_ref_ref
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_assign_val_ref_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_assign_ref_val_val
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_assign_ref_val_val_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_assign_ref_val_ref
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_assign_ref_val_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_assign_ref_ref_val
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_assign_ref_ref_val_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_assign_ref_ref_ref
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_assign_ref_ref_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_round
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_round_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_round_val_val_val_ref
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_round_val_val_val_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_round_val_val_ref_val
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_round_val_val_ref_val_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_round_val_val_ref_ref
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_round_val_val_ref_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_round_val_ref_val_val
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_round_val_ref_val_val_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_round_val_ref_val_ref
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_round_val_ref_val_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_round_val_ref_ref_val
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_round_val_ref_ref_val_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_round_val_ref_ref_ref
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_round_val_ref_ref_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_round_ref_ref_ref_ref
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_round_ref_ref_ref_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_round_assign
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_round_assign_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_round_assign_val_val_ref
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_round_assign_val_val_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_round_assign_val_ref_val
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_round_assign_val_ref_val_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_round_assign_val_ref_ref
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_round_assign_val_ref_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_round_assign_ref_val_val
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_round_assign_ref_val_val_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_round_assign_ref_val_ref
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_round_assign_ref_val_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_val
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_val_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_ref
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_val_val_val_ref
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_val_val_val_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_val_val_ref_val
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_val_val_ref_val_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_val_val_ref_ref
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_val_val_ref_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_val_ref_val_val
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_val_ref_val_val_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_val_ref_val_ref
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_val_ref_val_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_val_ref_ref_val
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_val_ref_ref_val_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_val_ref_ref_ref
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_val_ref_ref_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_ref_ref_ref_ref
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_ref_ref_ref_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_assign
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_assign_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_assign_val_val_ref
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_assign_val_val_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_assign_val_ref_val
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_assign_val_ref_val_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_assign_val_ref_ref
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_assign_val_ref_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_assign_ref_val_val
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_assign_ref_val_val_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_assign_ref_val_ref
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_assign_ref_val_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_assign_ref_ref_val
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_assign_ref_ref_val_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_assign_ref_ref_ref
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_prec_assign_ref_ref_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_round
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_round_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_round_val_val_val_ref
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_round_val_val_val_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_round_val_val_ref_val
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_round_val_val_ref_val_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_round_val_val_ref_ref
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_round_val_val_ref_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_round_val_ref_val_val
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_round_val_ref_val_val_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_round_val_ref_val_ref
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_round_val_ref_val_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_round_val_ref_ref_val
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_round_val_ref_ref_val_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_round_val_ref_ref_ref
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_round_val_ref_ref_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_round_ref_ref_ref_ref
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_round_ref_ref_ref_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_round_assign
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_round_assign_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_round_assign_val_val_ref
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_round_assign_val_val_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_round_assign_val_ref_val
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_round_assign_val_ref_val_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_round_assign_val_ref_ref
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_round_assign_val_ref_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_round_assign_ref_val_val
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_round_assign_ref_val_val_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_round_assign_ref_val_ref
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_round_assign_ref_val_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_round_assign_ref_ref_val
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_round_assign_ref_ref_val_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_round_assign_ref_ref_ref
    );
    register_demo!(
        runner,
        demo_complex_float_mul_add_mul_gaussian_rational_round_assign_ref_ref_ref_debug
    );

    register_bench!(
        runner,
        benchmark_complex_float_mul_add_mul_gaussian_rational_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_mul_add_mul_gaussian_rational_assign_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_mul_add_mul_gaussian_rational_prec_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_mul_add_mul_gaussian_rational_prec_round_assign_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_mul_add_mul_gaussian_rational_prec_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_mul_add_mul_gaussian_rational_prec_assign_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_mul_add_mul_gaussian_rational_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_mul_add_mul_gaussian_rational_round_assign_evaluation_strategy
    );
}

fn demo_complex_float_mul_add_mul_gaussian_rational(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, z, w) in complex_float_triple_gaussian_rational_quadruple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        let w_old = w.clone();
        let r = x.mul_add_mul(y, z, w);
        println!("({x_old}).mul_add_mul({y_old}, {z_old}, {w_old}) = {r}");
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w) in complex_float_triple_gaussian_rational_quadruple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        let w_old = w.clone();
        let r = x.mul_add_mul(y, z, w);
        println!(
            "({:#x}).mul_add_mul({:#x}, {:#x}, {w_old}) = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&z_old),
            ComparableComplexFloatRef(&r)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_val_val_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w) in complex_float_triple_gaussian_rational_quadruple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        let r = x.mul_add_mul(y, z, &w);
        println!("({x_old}).mul_add_mul({y_old}, {z_old}, &{w}) = {r}");
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_val_val_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w) in complex_float_triple_gaussian_rational_quadruple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        let r = x.mul_add_mul(y, z, &w);
        println!(
            "({:#x}).mul_add_mul({:#x}, {:#x}, &{w}) = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&z_old),
            ComparableComplexFloatRef(&r)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_val_val_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w) in complex_float_triple_gaussian_rational_quadruple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let w_old = w.clone();
        let r = x.mul_add_mul(y, &z, w);
        println!("({x_old}).mul_add_mul({y_old}, &{z}, {w_old}) = {r}");
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_val_val_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w) in complex_float_triple_gaussian_rational_quadruple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let w_old = w.clone();
        let r = x.mul_add_mul(y, &z, w);
        println!(
            "({:#x}).mul_add_mul({:#x}, &{:#x}, {w_old}) = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&z),
            ComparableComplexFloatRef(&r)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_val_val_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w) in complex_float_triple_gaussian_rational_quadruple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let r = x.mul_add_mul(y, &z, &w);
        println!("({x_old}).mul_add_mul({y_old}, &{z}, &{w}) = {r}");
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_val_val_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w) in complex_float_triple_gaussian_rational_quadruple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let r = x.mul_add_mul(y, &z, &w);
        println!(
            "({:#x}).mul_add_mul({:#x}, &{:#x}, &{w}) = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&z),
            ComparableComplexFloatRef(&r)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_val_ref_val_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w) in complex_float_triple_gaussian_rational_quadruple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        let w_old = w.clone();
        let r = x.mul_add_mul(&y, z, w);
        println!("({x_old}).mul_add_mul(&{y}, {z_old}, {w_old}) = {r}");
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_val_ref_val_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w) in complex_float_triple_gaussian_rational_quadruple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        let w_old = w.clone();
        let r = x.mul_add_mul(&y, z, w);
        println!(
            "({:#x}).mul_add_mul(&{:#x}, {:#x}, {w_old}) = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&z_old),
            ComparableComplexFloatRef(&r)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_val_ref_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w) in complex_float_triple_gaussian_rational_quadruple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        let r = x.mul_add_mul(&y, z, &w);
        println!("({x_old}).mul_add_mul(&{y}, {z_old}, &{w}) = {r}");
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_val_ref_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w) in complex_float_triple_gaussian_rational_quadruple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        let r = x.mul_add_mul(&y, z, &w);
        println!(
            "({:#x}).mul_add_mul(&{:#x}, {:#x}, &{w}) = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&z_old),
            ComparableComplexFloatRef(&r)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_val_ref_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w) in complex_float_triple_gaussian_rational_quadruple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let w_old = w.clone();
        let r = x.mul_add_mul(&y, &z, w);
        println!("({x_old}).mul_add_mul(&{y}, &{z}, {w_old}) = {r}");
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_val_ref_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w) in complex_float_triple_gaussian_rational_quadruple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let w_old = w.clone();
        let r = x.mul_add_mul(&y, &z, w);
        println!(
            "({:#x}).mul_add_mul(&{:#x}, &{:#x}, {w_old}) = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&z),
            ComparableComplexFloatRef(&r)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_val_ref_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w) in complex_float_triple_gaussian_rational_quadruple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let r = x.mul_add_mul(&y, &z, &w);
        println!("({x_old}).mul_add_mul(&{y}, &{z}, &{w}) = {r}");
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_val_ref_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w) in complex_float_triple_gaussian_rational_quadruple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let r = x.mul_add_mul(&y, &z, &w);
        println!(
            "({:#x}).mul_add_mul(&{:#x}, &{:#x}, &{w}) = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&z),
            ComparableComplexFloatRef(&r)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_ref_ref_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w) in complex_float_triple_gaussian_rational_quadruple_gen()
        .get(gm, config)
        .take(limit)
    {
        let r = (&x).mul_add_mul(&y, &z, &w);
        println!("(&{x}).mul_add_mul(&{y}, &{z}, &{w}) = {r}");
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_ref_ref_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w) in complex_float_triple_gaussian_rational_quadruple_gen()
        .get(gm, config)
        .take(limit)
    {
        let r = (&x).mul_add_mul(&y, &z, &w);
        println!(
            "(&{:#x}).mul_add_mul(&{:#x}, &{:#x}, &{w}) = {:#x}",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&z),
            ComparableComplexFloatRef(&r)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w) in complex_float_triple_gaussian_rational_quadruple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        let w_old = w.clone();
        x.mul_add_mul_assign(y, z, w);
        println!("x := {x_old}; x.mul_add_mul_assign({y_old}, {z_old}, {w_old}); x = {x}");
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w) in complex_float_triple_gaussian_rational_quadruple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        let w_old = w.clone();
        x.mul_add_mul_assign(y, z, w);
        println!(
            "x := {:#x}; x.mul_add_mul_assign({:#x}, {:#x}, {w_old}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&z_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_assign_val_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w) in complex_float_triple_gaussian_rational_quadruple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        x.mul_add_mul_assign(y, z, &w);
        println!("x := {x_old}; x.mul_add_mul_assign({y_old}, {z_old}, &{w}); x = {x}");
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_assign_val_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w) in complex_float_triple_gaussian_rational_quadruple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        x.mul_add_mul_assign(y, z, &w);
        println!(
            "x := {:#x}; x.mul_add_mul_assign({:#x}, {:#x}, &{w}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&z_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_assign_val_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w) in complex_float_triple_gaussian_rational_quadruple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let w_old = w.clone();
        x.mul_add_mul_assign(y, &z, w);
        println!("x := {x_old}; x.mul_add_mul_assign({y_old}, &{z}, {w_old}); x = {x}");
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_assign_val_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w) in complex_float_triple_gaussian_rational_quadruple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let w_old = w.clone();
        x.mul_add_mul_assign(y, &z, w);
        println!(
            "x := {:#x}; x.mul_add_mul_assign({:#x}, &{:#x}, {w_old}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&z),
            ComparableComplexFloatRef(&x)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_assign_val_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w) in complex_float_triple_gaussian_rational_quadruple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        x.mul_add_mul_assign(y, &z, &w);
        println!("x := {x_old}; x.mul_add_mul_assign({y_old}, &{z}, &{w}); x = {x}");
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_assign_val_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w) in complex_float_triple_gaussian_rational_quadruple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        x.mul_add_mul_assign(y, &z, &w);
        println!(
            "x := {:#x}; x.mul_add_mul_assign({:#x}, &{:#x}, &{w}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&z),
            ComparableComplexFloatRef(&x)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_assign_ref_val_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w) in complex_float_triple_gaussian_rational_quadruple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        let w_old = w.clone();
        x.mul_add_mul_assign(&y, z, w);
        println!("x := {x_old}; x.mul_add_mul_assign(&{y}, {z_old}, {w_old}); x = {x}");
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_assign_ref_val_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w) in complex_float_triple_gaussian_rational_quadruple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        let w_old = w.clone();
        x.mul_add_mul_assign(&y, z, w);
        println!(
            "x := {:#x}; x.mul_add_mul_assign(&{:#x}, {:#x}, {w_old}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&z_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_assign_ref_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w) in complex_float_triple_gaussian_rational_quadruple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        x.mul_add_mul_assign(&y, z, &w);
        println!("x := {x_old}; x.mul_add_mul_assign(&{y}, {z_old}, &{w}); x = {x}");
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_assign_ref_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w) in complex_float_triple_gaussian_rational_quadruple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        x.mul_add_mul_assign(&y, z, &w);
        println!(
            "x := {:#x}; x.mul_add_mul_assign(&{:#x}, {:#x}, &{w}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&z_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_assign_ref_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w) in complex_float_triple_gaussian_rational_quadruple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let w_old = w.clone();
        x.mul_add_mul_assign(&y, &z, w);
        println!("x := {x_old}; x.mul_add_mul_assign(&{y}, &{z}, {w_old}); x = {x}");
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_assign_ref_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w) in complex_float_triple_gaussian_rational_quadruple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let w_old = w.clone();
        x.mul_add_mul_assign(&y, &z, w);
        println!(
            "x := {:#x}; x.mul_add_mul_assign(&{:#x}, &{:#x}, {w_old}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&z),
            ComparableComplexFloatRef(&x)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_assign_ref_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w) in complex_float_triple_gaussian_rational_quadruple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        x.mul_add_mul_assign(&y, &z, &w);
        println!("x := {x_old}; x.mul_add_mul_assign(&{y}, &{z}, &{w}); x = {x}");
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_assign_ref_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w) in complex_float_triple_gaussian_rational_quadruple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        x.mul_add_mul_assign(&y, &z, &w);
        println!(
            "x := {:#x}; x.mul_add_mul_assign(&{:#x}, &{:#x}, &{w}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&z),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_mul_add_mul_gaussian_rational_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.mul_add_mul(\
                ComplexFloat, ComplexFloat, GaussianRational)",
        BenchmarkType::EvaluationStrategy,
        complex_float_triple_gaussian_rational_quadruple_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_2_3_4_complex_float_gaussian_rational_max_complexity_bucketer(
            "x", "y", "z", "w",
        ),
        &mut [
            (
                "ComplexFloat.mul_add_mul(\
                ComplexFloat, ComplexFloat, GaussianRational)",
                &mut |(x, y, z, w)| {
                    no_out!(x.mul_add_mul(y, z, w));
                },
            ),
            (
                "ComplexFloat.mul_add_mul(\
                ComplexFloat, ComplexFloat, &GaussianRational)",
                &mut |(x, y, z, w)| {
                    no_out!(x.mul_add_mul(y, z, &w));
                },
            ),
            (
                "ComplexFloat.mul_add_mul(\
                ComplexFloat, &ComplexFloat, GaussianRational)",
                &mut |(x, y, z, w)| {
                    no_out!(x.mul_add_mul(y, &z, w));
                },
            ),
            (
                "ComplexFloat.mul_add_mul(\
                ComplexFloat, &ComplexFloat, &GaussianRational)",
                &mut |(x, y, z, w)| {
                    no_out!(x.mul_add_mul(y, &z, &w));
                },
            ),
            (
                "ComplexFloat.mul_add_mul(\
                &ComplexFloat, ComplexFloat, GaussianRational)",
                &mut |(x, y, z, w)| {
                    no_out!(x.mul_add_mul(&y, z, w));
                },
            ),
            (
                "ComplexFloat.mul_add_mul(\
                &ComplexFloat, ComplexFloat, &GaussianRational)",
                &mut |(x, y, z, w)| {
                    no_out!(x.mul_add_mul(&y, z, &w));
                },
            ),
            (
                "ComplexFloat.mul_add_mul(\
                &ComplexFloat, &ComplexFloat, GaussianRational)",
                &mut |(x, y, z, w)| {
                    no_out!(x.mul_add_mul(&y, &z, w));
                },
            ),
            (
                "ComplexFloat.mul_add_mul(\
                &ComplexFloat, &ComplexFloat, &GaussianRational)",
                &mut |(x, y, z, w)| {
                    no_out!(x.mul_add_mul(&y, &z, &w));
                },
            ),
            (
                "(&ComplexFloat).mul_add_mul(\
                &ComplexFloat, &ComplexFloat, &GaussianRational)",
                &mut |(x, y, z, w)| {
                    no_out!((&x).mul_add_mul(&y, &z, &w));
                },
            ),
        ],
    );
}

fn benchmark_complex_float_mul_add_mul_gaussian_rational_assign_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.mul_add_mul_assign(\
                ComplexFloat, ComplexFloat, GaussianRational)",
        BenchmarkType::EvaluationStrategy,
        complex_float_triple_gaussian_rational_quadruple_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_2_3_4_complex_float_gaussian_rational_max_complexity_bucketer(
            "x", "y", "z", "w",
        ),
        &mut [
            (
                "ComplexFloat.mul_add_mul_assign(\
                ComplexFloat, ComplexFloat, GaussianRational)",
                &mut |(mut x, y, z, w)| {
                    no_out!(x.mul_add_mul_assign(y, z, w));
                },
            ),
            (
                "ComplexFloat.mul_add_mul_assign(\
                ComplexFloat, ComplexFloat, &GaussianRational)",
                &mut |(mut x, y, z, w)| {
                    no_out!(x.mul_add_mul_assign(y, z, &w));
                },
            ),
            (
                "ComplexFloat.mul_add_mul_assign(\
                ComplexFloat, &ComplexFloat, GaussianRational)",
                &mut |(mut x, y, z, w)| {
                    no_out!(x.mul_add_mul_assign(y, &z, w));
                },
            ),
            (
                "ComplexFloat.mul_add_mul_assign(\
                ComplexFloat, &ComplexFloat, &GaussianRational)",
                &mut |(mut x, y, z, w)| {
                    no_out!(x.mul_add_mul_assign(y, &z, &w));
                },
            ),
            (
                "ComplexFloat.mul_add_mul_assign(\
                &ComplexFloat, ComplexFloat, GaussianRational)",
                &mut |(mut x, y, z, w)| {
                    no_out!(x.mul_add_mul_assign(&y, z, w));
                },
            ),
            (
                "ComplexFloat.mul_add_mul_assign(\
                &ComplexFloat, ComplexFloat, &GaussianRational)",
                &mut |(mut x, y, z, w)| {
                    no_out!(x.mul_add_mul_assign(&y, z, &w));
                },
            ),
            (
                "ComplexFloat.mul_add_mul_assign(\
                &ComplexFloat, &ComplexFloat, GaussianRational)",
                &mut |(mut x, y, z, w)| {
                    no_out!(x.mul_add_mul_assign(&y, &z, w));
                },
            ),
            (
                "ComplexFloat.mul_add_mul_assign(\
                &ComplexFloat, &ComplexFloat, &GaussianRational)",
                &mut |(mut x, y, z, w)| {
                    no_out!(x.mul_add_mul_assign(&y, &z, &w));
                },
            ),
        ],
    );
}

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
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

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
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
            "({:#x}).mul_add_mul_gaussian_rational_prec_round({:#x}, {:#x}, {w_old}, \
{prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&z_old),
            ComparableComplexFloatRef(&r)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_round_val_val_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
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

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_round_val_val_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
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
            "({:#x}).mul_add_mul_gaussian_rational_prec_round_val_val_val_ref({:#x}, \
{:#x}, &{w}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, \
{o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&z_old),
            ComparableComplexFloatRef(&r)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_round_val_val_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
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

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_round_val_val_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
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
            "({:#x}).mul_add_mul_gaussian_rational_prec_round_val_val_ref_val({:#x}, \
&{:#x}, {w_old}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({:#x}, \
{o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&z),
            ComparableComplexFloatRef(&r)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_round_val_val_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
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

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_round_val_val_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (r, o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_val_val_ref_ref(
            y, &z, &w, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "({:#x}).mul_add_mul_gaussian_rational_prec_round_val_val_ref_ref({:#x}, \
&{:#x}, &{w}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, \
{o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&z),
            ComparableComplexFloatRef(&r)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_round_val_ref_val_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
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

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_round_val_ref_val_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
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
            "({:#x}).mul_add_mul_gaussian_rational_prec_round_val_ref_val_val(&{:#x}, \
{:#x}, {w_old}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({:#x}, \
{o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&z_old),
            ComparableComplexFloatRef(&r)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_round_val_ref_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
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

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_round_val_ref_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        let (r, o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_val_ref_val_ref(
            &y, z, &w, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "({:#x}).mul_add_mul_gaussian_rational_prec_round_val_ref_val_ref(&{:#x}, \
{:#x}, &{w}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, \
{o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&z_old),
            ComparableComplexFloatRef(&r)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_round_val_ref_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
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

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_round_val_ref_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let w_old = w.clone();
        let (r, o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_val_ref_ref_val(
            &y, &z, w, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "({:#x}).mul_add_mul_gaussian_rational_prec_round_val_ref_ref_val(&{:#x}, \
&{:#x}, {w_old}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({:#x}, \
{o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&z),
            ComparableComplexFloatRef(&r)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_round_val_ref_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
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

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_round_val_ref_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (r, o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_val_ref_ref_ref(
            &y, &z, &w, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "({:#x}).mul_add_mul_gaussian_rational_prec_round_val_ref_ref_ref(&{:#x}, \
&{:#x}, &{w}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, \
{o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&z),
            ComparableComplexFloatRef(&r)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_round_ref_ref_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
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

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_round_ref_ref_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let (r, o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_ref_ref_ref_ref(
            &y, &z, &w, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "(&{:#x}).mul_add_mul_gaussian_rational_prec_round_ref_ref_ref_ref(&{:#x}, \
&{:#x}, &{w}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, \
{o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&z),
            ComparableComplexFloatRef(&r)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_round_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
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

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_round_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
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
            "x := {:#x}; x.mul_add_mul_gaussian_rational_prec_round_assign({:#x}, \
{:#x}, {w_old}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({o_re:?}, \
{o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&z_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_round_assign_val_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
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

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_round_assign_val_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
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
            "x := {:#x}; \
x.mul_add_mul_gaussian_rational_prec_round_assign_val_val_ref({:#x}, \
{:#x}, &{w}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({o_re:?}, \
{o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&z_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_round_assign_val_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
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

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_round_assign_val_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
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
            "x := {:#x}; \
x.mul_add_mul_gaussian_rational_prec_round_assign_val_ref_val({:#x}, \
&{:#x}, {w_old}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({o_re:?}, \
{o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&z),
            ComparableComplexFloatRef(&x)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_round_assign_val_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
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

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_round_assign_val_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_assign_val_ref_ref(
            y, &z, &w, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "x := {:#x}; \
x.mul_add_mul_gaussian_rational_prec_round_assign_val_ref_ref({:#x}, \
&{:#x}, &{w}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({o_re:?}, \
{o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&z),
            ComparableComplexFloatRef(&x)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_round_assign_ref_val_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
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

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_round_assign_ref_val_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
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
            "x := {:#x}; \
x.mul_add_mul_gaussian_rational_prec_round_assign_ref_val_val(&{:#x}, \
{:#x}, {w_old}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({o_re:?}, \
{o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&z_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_round_assign_ref_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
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

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_round_assign_ref_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        let (o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_assign_ref_val_ref(
            &y, z, &w, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "x := {:#x}; \
x.mul_add_mul_gaussian_rational_prec_round_assign_ref_val_ref(&{:#x}, \
{:#x}, &{w}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({o_re:?}, \
{o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&z_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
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

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let w_old = w.clone();
        let (o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_val(
            &y, &z, w, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "x := {:#x}; \
x.mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_val(&{:#x}, \
&{:#x}, {w_old}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({o_re:?}, \
{o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&z),
            ComparableComplexFloatRef(&x)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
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

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im, rm_re, rm_im) in
        complex_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_ref(
            &y, &z, &w, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "x := {:#x}; \
x.mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_ref(&{:#x}, \
&{:#x}, &{w}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({o_re:?}, \
{o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&z),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_mul_add_mul_gaussian_rational_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.mul_add_mul_gaussian_rational_prec_round(\
                ComplexFloat, ComplexFloat, GaussianRational, u64, u64, RoundingMode, \
                RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &octuple_1_2_3_4_complex_float_gaussian_rational_max_complexity_bucketer(
            "x", "y", "z", "w",
        ),
        &mut [
            (
                "ComplexFloat.mul_add_mul_gaussian_rational_prec_round(\
                ComplexFloat, ComplexFloat, GaussianRational, u64, u64, RoundingMode, \
                RoundingMode)",
                &mut |(x, y, z, w, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_prec_round(
                        y, z, w, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexFloat.mul_add_mul_gaussian_rational_prec_round_val_val_val_ref(\
                ComplexFloat, ComplexFloat, &GaussianRational, u64, u64, RoundingMode, \
                RoundingMode)",
                &mut |(x, y, z, w, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_prec_round_val_val_val_ref(
                        y, z, &w, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexFloat.mul_add_mul_gaussian_rational_prec_round_val_val_ref_val(\
                ComplexFloat, &ComplexFloat, GaussianRational, u64, u64, RoundingMode, \
                RoundingMode)",
                &mut |(x, y, z, w, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_prec_round_val_val_ref_val(
                        y, &z, w, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexFloat.mul_add_mul_gaussian_rational_prec_round_val_val_ref_ref(\
                ComplexFloat, &ComplexFloat, &GaussianRational, u64, u64, RoundingMode, \
                RoundingMode)",
                &mut |(x, y, z, w, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_prec_round_val_val_ref_ref(
                        y, &z, &w, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexFloat.mul_add_mul_gaussian_rational_prec_round_val_ref_val_val(\
                &ComplexFloat, ComplexFloat, GaussianRational, u64, u64, RoundingMode, \
                RoundingMode)",
                &mut |(x, y, z, w, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_prec_round_val_ref_val_val(
                        &y, z, w, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexFloat.mul_add_mul_gaussian_rational_prec_round_val_ref_val_ref(\
                &ComplexFloat, ComplexFloat, &GaussianRational, u64, u64, RoundingMode, \
                RoundingMode)",
                &mut |(x, y, z, w, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_prec_round_val_ref_val_ref(
                        &y, z, &w, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexFloat.mul_add_mul_gaussian_rational_prec_round_val_ref_ref_val(\
                &ComplexFloat, &ComplexFloat, GaussianRational, u64, u64, RoundingMode, \
                RoundingMode)",
                &mut |(x, y, z, w, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_prec_round_val_ref_ref_val(
                        &y, &z, w, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexFloat.mul_add_mul_gaussian_rational_prec_round_val_ref_ref_ref(\
                &ComplexFloat, &ComplexFloat, &GaussianRational, u64, u64, RoundingMode, \
                RoundingMode)",
                &mut |(x, y, z, w, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_prec_round_val_ref_ref_ref(
                        &y, &z, &w, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
            (
                "(&ComplexFloat).mul_add_mul_gaussian_rational_prec_round_ref_ref_ref_ref(\
                &ComplexFloat, &ComplexFloat, &GaussianRational, u64, u64, RoundingMode, \
                RoundingMode)",
                &mut |(x, y, z, w, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_prec_round_ref_ref_ref_ref(
                        &y, &z, &w, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
        ],
    );
}

fn benchmark_complex_float_mul_add_mul_gaussian_rational_prec_round_assign_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.mul_add_mul_gaussian_rational_prec_round_assign(\
                ComplexFloat, ComplexFloat, GaussianRational, u64, u64, RoundingMode, \
                RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &octuple_1_2_3_4_complex_float_gaussian_rational_max_complexity_bucketer(
            "x", "y", "z", "w",
        ),
        &mut [
            (
                "ComplexFloat.mul_add_mul_gaussian_rational_prec_round_assign(\
                ComplexFloat, ComplexFloat, GaussianRational, u64, u64, RoundingMode, \
                RoundingMode)",
                &mut |(mut x, y, z, w, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_prec_round_assign(
                        y, z, w, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexFloat.mul_add_mul_gaussian_rational_prec_round_assign_val_val_ref(\
                ComplexFloat, ComplexFloat, &GaussianRational, u64, u64, RoundingMode, \
                RoundingMode)",
                &mut |(mut x, y, z, w, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(
                        x.mul_add_mul_gaussian_rational_prec_round_assign_val_val_ref(
                            y, z, &w, prec_re, prec_im, rm_re, rm_im
                        )
                    );
                },
            ),
            (
                "ComplexFloat.mul_add_mul_gaussian_rational_prec_round_assign_val_ref_val(\
                ComplexFloat, &ComplexFloat, GaussianRational, u64, u64, RoundingMode, \
                RoundingMode)",
                &mut |(mut x, y, z, w, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(
                        x.mul_add_mul_gaussian_rational_prec_round_assign_val_ref_val(
                            y, &z, w, prec_re, prec_im, rm_re, rm_im
                        )
                    );
                },
            ),
            (
                "ComplexFloat.mul_add_mul_gaussian_rational_prec_round_assign_val_ref_ref(\
                ComplexFloat, &ComplexFloat, &GaussianRational, u64, u64, RoundingMode, \
                RoundingMode)",
                &mut |(mut x, y, z, w, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(
                        x.mul_add_mul_gaussian_rational_prec_round_assign_val_ref_ref(
                            y, &z, &w, prec_re, prec_im, rm_re, rm_im
                        )
                    );
                },
            ),
            (
                "ComplexFloat.mul_add_mul_gaussian_rational_prec_round_assign_ref_val_val(\
                &ComplexFloat, ComplexFloat, GaussianRational, u64, u64, RoundingMode, \
                RoundingMode)",
                &mut |(mut x, y, z, w, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(
                        x.mul_add_mul_gaussian_rational_prec_round_assign_ref_val_val(
                            &y, z, w, prec_re, prec_im, rm_re, rm_im
                        )
                    );
                },
            ),
            (
                "ComplexFloat.mul_add_mul_gaussian_rational_prec_round_assign_ref_val_ref(\
                &ComplexFloat, ComplexFloat, &GaussianRational, u64, u64, RoundingMode, \
                RoundingMode)",
                &mut |(mut x, y, z, w, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(
                        x.mul_add_mul_gaussian_rational_prec_round_assign_ref_val_ref(
                            &y, z, &w, prec_re, prec_im, rm_re, rm_im
                        )
                    );
                },
            ),
            (
                "ComplexFloat.mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_val(\
                &ComplexFloat, &ComplexFloat, GaussianRational, u64, u64, RoundingMode, \
                RoundingMode)",
                &mut |(mut x, y, z, w, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(
                        x.mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_val(
                            &y, &z, w, prec_re, prec_im, rm_re, rm_im
                        )
                    );
                },
            ),
            (
                "ComplexFloat.mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_ref(\
                &ComplexFloat, &ComplexFloat, &GaussianRational, u64, u64, RoundingMode, \
                RoundingMode)",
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

fn demo_complex_float_mul_add_mul_gaussian_rational_prec(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im) in complex_float_triple_gaussian_rational_part_precs_gen()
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

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im) in complex_float_triple_gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        let w_old = w.clone();
        let (r, o_re, o_im) = x.mul_add_mul_gaussian_rational_prec(y, z, w, prec_re, prec_im);
        println!(
            "({:#x}).mul_add_mul_gaussian_rational_prec({:#x}, {:#x}, {w_old}, \
{prec_re}, {prec_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&z_old),
            ComparableComplexFloatRef(&r)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_val_val_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im) in complex_float_triple_gaussian_rational_part_precs_gen()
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

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_val_val_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im) in complex_float_triple_gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        let (r, o_re, o_im) =
            x.mul_add_mul_gaussian_rational_prec_val_val_val_ref(y, z, &w, prec_re, prec_im);
        println!(
            "({:#x}).mul_add_mul_gaussian_rational_prec_val_val_val_ref({:#x}, {:#x}, \
&{w}, {prec_re}, {prec_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&z_old),
            ComparableComplexFloatRef(&r)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_val_val_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im) in complex_float_triple_gaussian_rational_part_precs_gen()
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

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_val_val_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im) in complex_float_triple_gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let w_old = w.clone();
        let (r, o_re, o_im) =
            x.mul_add_mul_gaussian_rational_prec_val_val_ref_val(y, &z, w, prec_re, prec_im);
        println!(
            "({:#x}).mul_add_mul_gaussian_rational_prec_val_val_ref_val({:#x}, &{:#x}, \
{w_old}, {prec_re}, {prec_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&z),
            ComparableComplexFloatRef(&r)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_val_val_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im) in complex_float_triple_gaussian_rational_part_precs_gen()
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

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_val_val_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im) in complex_float_triple_gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (r, o_re, o_im) =
            x.mul_add_mul_gaussian_rational_prec_val_val_ref_ref(y, &z, &w, prec_re, prec_im);
        println!(
            "({:#x}).mul_add_mul_gaussian_rational_prec_val_val_ref_ref({:#x}, &{:#x}, \
&{w}, {prec_re}, {prec_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&z),
            ComparableComplexFloatRef(&r)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_val_ref_val_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im) in complex_float_triple_gaussian_rational_part_precs_gen()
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

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_val_ref_val_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im) in complex_float_triple_gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        let w_old = w.clone();
        let (r, o_re, o_im) =
            x.mul_add_mul_gaussian_rational_prec_val_ref_val_val(&y, z, w, prec_re, prec_im);
        println!(
            "({:#x}).mul_add_mul_gaussian_rational_prec_val_ref_val_val(&{:#x}, {:#x}, \
{w_old}, {prec_re}, {prec_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&z_old),
            ComparableComplexFloatRef(&r)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_val_ref_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im) in complex_float_triple_gaussian_rational_part_precs_gen()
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

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_val_ref_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im) in complex_float_triple_gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        let (r, o_re, o_im) =
            x.mul_add_mul_gaussian_rational_prec_val_ref_val_ref(&y, z, &w, prec_re, prec_im);
        println!(
            "({:#x}).mul_add_mul_gaussian_rational_prec_val_ref_val_ref(&{:#x}, {:#x}, \
&{w}, {prec_re}, {prec_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&z_old),
            ComparableComplexFloatRef(&r)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_val_ref_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im) in complex_float_triple_gaussian_rational_part_precs_gen()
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

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_val_ref_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im) in complex_float_triple_gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let w_old = w.clone();
        let (r, o_re, o_im) =
            x.mul_add_mul_gaussian_rational_prec_val_ref_ref_val(&y, &z, w, prec_re, prec_im);
        println!(
            "({:#x}).mul_add_mul_gaussian_rational_prec_val_ref_ref_val(&{:#x}, &{:#x}, \
{w_old}, {prec_re}, {prec_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&z),
            ComparableComplexFloatRef(&r)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_val_ref_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im) in complex_float_triple_gaussian_rational_part_precs_gen()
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

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_val_ref_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im) in complex_float_triple_gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (r, o_re, o_im) =
            x.mul_add_mul_gaussian_rational_prec_val_ref_ref_ref(&y, &z, &w, prec_re, prec_im);
        println!(
            "({:#x}).mul_add_mul_gaussian_rational_prec_val_ref_ref_ref(&{:#x}, &{:#x}, \
&{w}, {prec_re}, {prec_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&z),
            ComparableComplexFloatRef(&r)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_ref_ref_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im) in complex_float_triple_gaussian_rational_part_precs_gen()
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

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_ref_ref_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, prec_re, prec_im) in complex_float_triple_gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (r, o_re, o_im) =
            x.mul_add_mul_gaussian_rational_prec_ref_ref_ref_ref(&y, &z, &w, prec_re, prec_im);
        println!(
            "(&{:#x}).mul_add_mul_gaussian_rational_prec_ref_ref_ref_ref(&{:#x}, \
&{:#x}, &{w}, {prec_re}, {prec_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&z),
            ComparableComplexFloatRef(&r)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im) in
        complex_float_triple_gaussian_rational_part_precs_gen()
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

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im) in
        complex_float_triple_gaussian_rational_part_precs_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        let w_old = w.clone();
        let (o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_assign(y, z, w, prec_re, prec_im);
        println!(
            "x := {:#x}; x.mul_add_mul_gaussian_rational_prec_assign({:#x}, {:#x}, \
{w_old}, {prec_re}, {prec_im}) = ({o_re:?}, {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&z_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_assign_val_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im) in
        complex_float_triple_gaussian_rational_part_precs_gen()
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

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_assign_val_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im) in
        complex_float_triple_gaussian_rational_part_precs_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        let (o_re, o_im) =
            x.mul_add_mul_gaussian_rational_prec_assign_val_val_ref(y, z, &w, prec_re, prec_im);
        println!(
            "x := {:#x}; x.mul_add_mul_gaussian_rational_prec_assign_val_val_ref({:#x}, \
{:#x}, &{w}, {prec_re}, {prec_im}) = ({o_re:?}, {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&z_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_assign_val_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im) in
        complex_float_triple_gaussian_rational_part_precs_gen()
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

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_assign_val_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im) in
        complex_float_triple_gaussian_rational_part_precs_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let w_old = w.clone();
        let (o_re, o_im) =
            x.mul_add_mul_gaussian_rational_prec_assign_val_ref_val(y, &z, w, prec_re, prec_im);
        println!(
            "x := {:#x}; x.mul_add_mul_gaussian_rational_prec_assign_val_ref_val({:#x}, \
&{:#x}, {w_old}, {prec_re}, {prec_im}) = ({o_re:?}, {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&z),
            ComparableComplexFloatRef(&x)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_assign_val_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im) in
        complex_float_triple_gaussian_rational_part_precs_gen()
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

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_assign_val_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im) in
        complex_float_triple_gaussian_rational_part_precs_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (o_re, o_im) =
            x.mul_add_mul_gaussian_rational_prec_assign_val_ref_ref(y, &z, &w, prec_re, prec_im);
        println!(
            "x := {:#x}; x.mul_add_mul_gaussian_rational_prec_assign_val_ref_ref({:#x}, \
&{:#x}, &{w}, {prec_re}, {prec_im}) = ({o_re:?}, {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&z),
            ComparableComplexFloatRef(&x)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_assign_ref_val_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im) in
        complex_float_triple_gaussian_rational_part_precs_gen()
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

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_assign_ref_val_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im) in
        complex_float_triple_gaussian_rational_part_precs_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        let w_old = w.clone();
        let (o_re, o_im) =
            x.mul_add_mul_gaussian_rational_prec_assign_ref_val_val(&y, z, w, prec_re, prec_im);
        println!(
            "x := {:#x}; \
x.mul_add_mul_gaussian_rational_prec_assign_ref_val_val(&{:#x}, {:#x}, \
{w_old}, {prec_re}, {prec_im}) = ({o_re:?}, {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&z_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_assign_ref_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im) in
        complex_float_triple_gaussian_rational_part_precs_gen()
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

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_assign_ref_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im) in
        complex_float_triple_gaussian_rational_part_precs_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        let (o_re, o_im) =
            x.mul_add_mul_gaussian_rational_prec_assign_ref_val_ref(&y, z, &w, prec_re, prec_im);
        println!(
            "x := {:#x}; \
x.mul_add_mul_gaussian_rational_prec_assign_ref_val_ref(&{:#x}, {:#x}, \
&{w}, {prec_re}, {prec_im}) = ({o_re:?}, {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&z_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_assign_ref_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im) in
        complex_float_triple_gaussian_rational_part_precs_gen()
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

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_assign_ref_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im) in
        complex_float_triple_gaussian_rational_part_precs_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let w_old = w.clone();
        let (o_re, o_im) =
            x.mul_add_mul_gaussian_rational_prec_assign_ref_ref_val(&y, &z, w, prec_re, prec_im);
        println!(
            "x := {:#x}; \
x.mul_add_mul_gaussian_rational_prec_assign_ref_ref_val(&{:#x}, &{:#x}, \
{w_old}, {prec_re}, {prec_im}) = ({o_re:?}, {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&z),
            ComparableComplexFloatRef(&x)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_assign_ref_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im) in
        complex_float_triple_gaussian_rational_part_precs_gen()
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

fn demo_complex_float_mul_add_mul_gaussian_rational_prec_assign_ref_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, prec_re, prec_im) in
        complex_float_triple_gaussian_rational_part_precs_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) =
            x.mul_add_mul_gaussian_rational_prec_assign_ref_ref_ref(&y, &z, &w, prec_re, prec_im);
        println!(
            "x := {:#x}; \
x.mul_add_mul_gaussian_rational_prec_assign_ref_ref_ref(&{:#x}, &{:#x}, \
&{w}, {prec_re}, {prec_im}) = ({o_re:?}, {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&z),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_mul_add_mul_gaussian_rational_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.mul_add_mul_gaussian_rational_prec(\
                ComplexFloat, ComplexFloat, GaussianRational, u64, u64)",
        BenchmarkType::EvaluationStrategy,
        complex_float_triple_gaussian_rational_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &sextuple_1_2_3_4_complex_float_gaussian_rational_max_complexity_bucketer(
            "x", "y", "z", "w",
        ),
        &mut [
            (
                "ComplexFloat.mul_add_mul_gaussian_rational_prec(\
                ComplexFloat, ComplexFloat, GaussianRational, u64, u64)",
                &mut |(x, y, z, w, prec_re, prec_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_prec(y, z, w, prec_re, prec_im));
                },
            ),
            (
                "ComplexFloat.mul_add_mul_gaussian_rational_prec_val_val_val_ref(\
                ComplexFloat, ComplexFloat, &GaussianRational, u64, u64)",
                &mut |(x, y, z, w, prec_re, prec_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_prec_val_val_val_ref(
                        y, z, &w, prec_re, prec_im
                    ));
                },
            ),
            (
                "ComplexFloat.mul_add_mul_gaussian_rational_prec_val_val_ref_val(\
                ComplexFloat, &ComplexFloat, GaussianRational, u64, u64)",
                &mut |(x, y, z, w, prec_re, prec_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_prec_val_val_ref_val(
                        y, &z, w, prec_re, prec_im
                    ));
                },
            ),
            (
                "ComplexFloat.mul_add_mul_gaussian_rational_prec_val_val_ref_ref(\
                ComplexFloat, &ComplexFloat, &GaussianRational, u64, u64)",
                &mut |(x, y, z, w, prec_re, prec_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_prec_val_val_ref_ref(
                        y, &z, &w, prec_re, prec_im
                    ));
                },
            ),
            (
                "ComplexFloat.mul_add_mul_gaussian_rational_prec_val_ref_val_val(\
                &ComplexFloat, ComplexFloat, GaussianRational, u64, u64)",
                &mut |(x, y, z, w, prec_re, prec_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_prec_val_ref_val_val(
                        &y, z, w, prec_re, prec_im
                    ));
                },
            ),
            (
                "ComplexFloat.mul_add_mul_gaussian_rational_prec_val_ref_val_ref(\
                &ComplexFloat, ComplexFloat, &GaussianRational, u64, u64)",
                &mut |(x, y, z, w, prec_re, prec_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_prec_val_ref_val_ref(
                        &y, z, &w, prec_re, prec_im
                    ));
                },
            ),
            (
                "ComplexFloat.mul_add_mul_gaussian_rational_prec_val_ref_ref_val(\
                &ComplexFloat, &ComplexFloat, GaussianRational, u64, u64)",
                &mut |(x, y, z, w, prec_re, prec_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_prec_val_ref_ref_val(
                        &y, &z, w, prec_re, prec_im
                    ));
                },
            ),
            (
                "ComplexFloat.mul_add_mul_gaussian_rational_prec_val_ref_ref_ref(\
                &ComplexFloat, &ComplexFloat, &GaussianRational, u64, u64)",
                &mut |(x, y, z, w, prec_re, prec_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_prec_val_ref_ref_ref(
                        &y, &z, &w, prec_re, prec_im
                    ));
                },
            ),
            (
                "(&ComplexFloat).mul_add_mul_gaussian_rational_prec_ref_ref_ref_ref(\
                &ComplexFloat, &ComplexFloat, &GaussianRational, u64, u64)",
                &mut |(x, y, z, w, prec_re, prec_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_prec_ref_ref_ref_ref(
                        &y, &z, &w, prec_re, prec_im
                    ));
                },
            ),
        ],
    );
}

fn benchmark_complex_float_mul_add_mul_gaussian_rational_prec_assign_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.mul_add_mul_gaussian_rational_prec_assign(\
                ComplexFloat, ComplexFloat, GaussianRational, u64, u64)",
        BenchmarkType::EvaluationStrategy,
        complex_float_triple_gaussian_rational_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &sextuple_1_2_3_4_complex_float_gaussian_rational_max_complexity_bucketer(
            "x", "y", "z", "w",
        ),
        &mut [
            (
                "ComplexFloat.mul_add_mul_gaussian_rational_prec_assign(\
                ComplexFloat, ComplexFloat, GaussianRational, u64, u64)",
                &mut |(mut x, y, z, w, prec_re, prec_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_prec_assign(y, z, w, prec_re, prec_im));
                },
            ),
            (
                "ComplexFloat.mul_add_mul_gaussian_rational_prec_assign_val_val_ref(\
                ComplexFloat, ComplexFloat, &GaussianRational, u64, u64)",
                &mut |(mut x, y, z, w, prec_re, prec_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_prec_assign_val_val_ref(
                        y, z, &w, prec_re, prec_im
                    ));
                },
            ),
            (
                "ComplexFloat.mul_add_mul_gaussian_rational_prec_assign_val_ref_val(\
                ComplexFloat, &ComplexFloat, GaussianRational, u64, u64)",
                &mut |(mut x, y, z, w, prec_re, prec_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_prec_assign_val_ref_val(
                        y, &z, w, prec_re, prec_im
                    ));
                },
            ),
            (
                "ComplexFloat.mul_add_mul_gaussian_rational_prec_assign_val_ref_ref(\
                ComplexFloat, &ComplexFloat, &GaussianRational, u64, u64)",
                &mut |(mut x, y, z, w, prec_re, prec_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_prec_assign_val_ref_ref(
                        y, &z, &w, prec_re, prec_im
                    ));
                },
            ),
            (
                "ComplexFloat.mul_add_mul_gaussian_rational_prec_assign_ref_val_val(\
                &ComplexFloat, ComplexFloat, GaussianRational, u64, u64)",
                &mut |(mut x, y, z, w, prec_re, prec_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_prec_assign_ref_val_val(
                        &y, z, w, prec_re, prec_im
                    ));
                },
            ),
            (
                "ComplexFloat.mul_add_mul_gaussian_rational_prec_assign_ref_val_ref(\
                &ComplexFloat, ComplexFloat, &GaussianRational, u64, u64)",
                &mut |(mut x, y, z, w, prec_re, prec_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_prec_assign_ref_val_ref(
                        &y, z, &w, prec_re, prec_im
                    ));
                },
            ),
            (
                "ComplexFloat.mul_add_mul_gaussian_rational_prec_assign_ref_ref_val(\
                &ComplexFloat, &ComplexFloat, GaussianRational, u64, u64)",
                &mut |(mut x, y, z, w, prec_re, prec_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_prec_assign_ref_ref_val(
                        &y, &z, w, prec_re, prec_im
                    ));
                },
            ),
            (
                "ComplexFloat.mul_add_mul_gaussian_rational_prec_assign_ref_ref_ref(\
                &ComplexFloat, &ComplexFloat, &GaussianRational, u64, u64)",
                &mut |(mut x, y, z, w, prec_re, prec_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_prec_assign_ref_ref_ref(
                        &y, &z, &w, prec_re, prec_im
                    ));
                },
            ),
        ],
    );
}

fn demo_complex_float_mul_add_mul_gaussian_rational_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, rm_re, rm_im) in complex_float_triple_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        let w_old = w.clone();
        let (r, o_re, o_im) = x.mul_add_mul_gaussian_rational_round(y, z, w, rm_re, rm_im);
        println!(
            "({x_old}).mul_add_mul_gaussian_rational_round({y_old}, {z_old}, {w_old}, \
{rm_re}, {rm_im}) = ({r}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, rm_re, rm_im) in complex_float_triple_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        let w_old = w.clone();
        let (r, o_re, o_im) = x.mul_add_mul_gaussian_rational_round(y, z, w, rm_re, rm_im);
        println!(
            "({:#x}).mul_add_mul_gaussian_rational_round({:#x}, {:#x}, {w_old}, \
{rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&z_old),
            ComparableComplexFloatRef(&r)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_round_val_val_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, rm_re, rm_im) in complex_float_triple_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        let (r, o_re, o_im) =
            x.mul_add_mul_gaussian_rational_round_val_val_val_ref(y, z, &w, rm_re, rm_im);
        println!(
            "({x_old}).mul_add_mul_gaussian_rational_round_val_val_val_ref({y_old}, \
{z_old}, &{w}, {rm_re}, {rm_im}) = ({r}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_round_val_val_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, rm_re, rm_im) in complex_float_triple_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        let (r, o_re, o_im) =
            x.mul_add_mul_gaussian_rational_round_val_val_val_ref(y, z, &w, rm_re, rm_im);
        println!(
            "({:#x}).mul_add_mul_gaussian_rational_round_val_val_val_ref({:#x}, {:#x}, \
&{w}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&z_old),
            ComparableComplexFloatRef(&r)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_round_val_val_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, rm_re, rm_im) in complex_float_triple_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let w_old = w.clone();
        let (r, o_re, o_im) =
            x.mul_add_mul_gaussian_rational_round_val_val_ref_val(y, &z, w, rm_re, rm_im);
        println!(
            "({x_old}).mul_add_mul_gaussian_rational_round_val_val_ref_val({y_old}, \
&{z}, {w_old}, {rm_re}, {rm_im}) = ({r}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_round_val_val_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, rm_re, rm_im) in complex_float_triple_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let w_old = w.clone();
        let (r, o_re, o_im) =
            x.mul_add_mul_gaussian_rational_round_val_val_ref_val(y, &z, w, rm_re, rm_im);
        println!(
            "({:#x}).mul_add_mul_gaussian_rational_round_val_val_ref_val({:#x}, &{:#x}, \
{w_old}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&z),
            ComparableComplexFloatRef(&r)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_round_val_val_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, rm_re, rm_im) in complex_float_triple_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (r, o_re, o_im) =
            x.mul_add_mul_gaussian_rational_round_val_val_ref_ref(y, &z, &w, rm_re, rm_im);
        println!(
            "({x_old}).mul_add_mul_gaussian_rational_round_val_val_ref_ref({y_old}, \
&{z}, &{w}, {rm_re}, {rm_im}) = ({r}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_round_val_val_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, rm_re, rm_im) in complex_float_triple_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (r, o_re, o_im) =
            x.mul_add_mul_gaussian_rational_round_val_val_ref_ref(y, &z, &w, rm_re, rm_im);
        println!(
            "({:#x}).mul_add_mul_gaussian_rational_round_val_val_ref_ref({:#x}, &{:#x}, \
&{w}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&z),
            ComparableComplexFloatRef(&r)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_round_val_ref_val_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, rm_re, rm_im) in complex_float_triple_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        let w_old = w.clone();
        let (r, o_re, o_im) =
            x.mul_add_mul_gaussian_rational_round_val_ref_val_val(&y, z, w, rm_re, rm_im);
        println!(
            "({x_old}).mul_add_mul_gaussian_rational_round_val_ref_val_val(&{y}, \
{z_old}, {w_old}, {rm_re}, {rm_im}) = ({r}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_round_val_ref_val_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, rm_re, rm_im) in complex_float_triple_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        let w_old = w.clone();
        let (r, o_re, o_im) =
            x.mul_add_mul_gaussian_rational_round_val_ref_val_val(&y, z, w, rm_re, rm_im);
        println!(
            "({:#x}).mul_add_mul_gaussian_rational_round_val_ref_val_val(&{:#x}, {:#x}, \
{w_old}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&z_old),
            ComparableComplexFloatRef(&r)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_round_val_ref_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, rm_re, rm_im) in complex_float_triple_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        let (r, o_re, o_im) =
            x.mul_add_mul_gaussian_rational_round_val_ref_val_ref(&y, z, &w, rm_re, rm_im);
        println!(
            "({x_old}).mul_add_mul_gaussian_rational_round_val_ref_val_ref(&{y}, \
{z_old}, &{w}, {rm_re}, {rm_im}) = ({r}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_round_val_ref_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, rm_re, rm_im) in complex_float_triple_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        let (r, o_re, o_im) =
            x.mul_add_mul_gaussian_rational_round_val_ref_val_ref(&y, z, &w, rm_re, rm_im);
        println!(
            "({:#x}).mul_add_mul_gaussian_rational_round_val_ref_val_ref(&{:#x}, {:#x}, \
&{w}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&z_old),
            ComparableComplexFloatRef(&r)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_round_val_ref_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, rm_re, rm_im) in complex_float_triple_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let w_old = w.clone();
        let (r, o_re, o_im) =
            x.mul_add_mul_gaussian_rational_round_val_ref_ref_val(&y, &z, w, rm_re, rm_im);
        println!(
            "({x_old}).mul_add_mul_gaussian_rational_round_val_ref_ref_val(&{y}, &{z}, \
{w_old}, {rm_re}, {rm_im}) = ({r}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_round_val_ref_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, rm_re, rm_im) in complex_float_triple_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let w_old = w.clone();
        let (r, o_re, o_im) =
            x.mul_add_mul_gaussian_rational_round_val_ref_ref_val(&y, &z, w, rm_re, rm_im);
        println!(
            "({:#x}).mul_add_mul_gaussian_rational_round_val_ref_ref_val(&{:#x}, \
&{:#x}, {w_old}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&z),
            ComparableComplexFloatRef(&r)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_round_val_ref_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, rm_re, rm_im) in complex_float_triple_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (r, o_re, o_im) =
            x.mul_add_mul_gaussian_rational_round_val_ref_ref_ref(&y, &z, &w, rm_re, rm_im);
        println!(
            "({x_old}).mul_add_mul_gaussian_rational_round_val_ref_ref_ref(&{y}, &{z}, \
&{w}, {rm_re}, {rm_im}) = ({r}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_round_val_ref_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, rm_re, rm_im) in complex_float_triple_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (r, o_re, o_im) =
            x.mul_add_mul_gaussian_rational_round_val_ref_ref_ref(&y, &z, &w, rm_re, rm_im);
        println!(
            "({:#x}).mul_add_mul_gaussian_rational_round_val_ref_ref_ref(&{:#x}, \
&{:#x}, &{w}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&z),
            ComparableComplexFloatRef(&r)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_round_ref_ref_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, rm_re, rm_im) in complex_float_triple_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let (r, o_re, o_im) =
            x.mul_add_mul_gaussian_rational_round_ref_ref_ref_ref(&y, &z, &w, rm_re, rm_im);
        println!(
            "(&{x}).mul_add_mul_gaussian_rational_round_ref_ref_ref_ref(&{y}, &{z}, \
&{w}, {rm_re}, {rm_im}) = ({r}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_round_ref_ref_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w, rm_re, rm_im) in complex_float_triple_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let (r, o_re, o_im) =
            x.mul_add_mul_gaussian_rational_round_ref_ref_ref_ref(&y, &z, &w, rm_re, rm_im);
        println!(
            "(&{:#x}).mul_add_mul_gaussian_rational_round_ref_ref_ref_ref(&{:#x}, \
&{:#x}, &{w}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&z),
            ComparableComplexFloatRef(&r)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_round_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, rm_re, rm_im) in complex_float_triple_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        let w_old = w.clone();
        let (o_re, o_im) = x.mul_add_mul_gaussian_rational_round_assign(y, z, w, rm_re, rm_im);
        println!(
            "x := {x_old}; x.mul_add_mul_gaussian_rational_round_assign({y_old}, \
{z_old}, {w_old}, {rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_round_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, rm_re, rm_im) in complex_float_triple_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        let w_old = w.clone();
        let (o_re, o_im) = x.mul_add_mul_gaussian_rational_round_assign(y, z, w, rm_re, rm_im);
        println!(
            "x := {:#x}; x.mul_add_mul_gaussian_rational_round_assign({:#x}, {:#x}, \
{w_old}, {rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&z_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_round_assign_val_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, rm_re, rm_im) in complex_float_triple_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        let (o_re, o_im) =
            x.mul_add_mul_gaussian_rational_round_assign_val_val_ref(y, z, &w, rm_re, rm_im);
        println!(
            "x := {x_old}; \
x.mul_add_mul_gaussian_rational_round_assign_val_val_ref({y_old}, {z_old}, \
&{w}, {rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_round_assign_val_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, rm_re, rm_im) in complex_float_triple_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        let (o_re, o_im) =
            x.mul_add_mul_gaussian_rational_round_assign_val_val_ref(y, z, &w, rm_re, rm_im);
        println!(
            "x := {:#x}; \
x.mul_add_mul_gaussian_rational_round_assign_val_val_ref({:#x}, {:#x}, \
&{w}, {rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&z_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_round_assign_val_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, rm_re, rm_im) in complex_float_triple_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let w_old = w.clone();
        let (o_re, o_im) =
            x.mul_add_mul_gaussian_rational_round_assign_val_ref_val(y, &z, w, rm_re, rm_im);
        println!(
            "x := {x_old}; \
x.mul_add_mul_gaussian_rational_round_assign_val_ref_val({y_old}, &{z}, \
{w_old}, {rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_round_assign_val_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, rm_re, rm_im) in complex_float_triple_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let w_old = w.clone();
        let (o_re, o_im) =
            x.mul_add_mul_gaussian_rational_round_assign_val_ref_val(y, &z, w, rm_re, rm_im);
        println!(
            "x := {:#x}; \
x.mul_add_mul_gaussian_rational_round_assign_val_ref_val({:#x}, &{:#x}, \
{w_old}, {rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&z),
            ComparableComplexFloatRef(&x)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_round_assign_val_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, rm_re, rm_im) in complex_float_triple_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (o_re, o_im) =
            x.mul_add_mul_gaussian_rational_round_assign_val_ref_ref(y, &z, &w, rm_re, rm_im);
        println!(
            "x := {x_old}; \
x.mul_add_mul_gaussian_rational_round_assign_val_ref_ref({y_old}, &{z}, \
&{w}, {rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_round_assign_val_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, rm_re, rm_im) in complex_float_triple_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (o_re, o_im) =
            x.mul_add_mul_gaussian_rational_round_assign_val_ref_ref(y, &z, &w, rm_re, rm_im);
        println!(
            "x := {:#x}; \
x.mul_add_mul_gaussian_rational_round_assign_val_ref_ref({:#x}, &{:#x}, \
&{w}, {rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&z),
            ComparableComplexFloatRef(&x)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_round_assign_ref_val_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, rm_re, rm_im) in complex_float_triple_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        let w_old = w.clone();
        let (o_re, o_im) =
            x.mul_add_mul_gaussian_rational_round_assign_ref_val_val(&y, z, w, rm_re, rm_im);
        println!(
            "x := {x_old}; \
x.mul_add_mul_gaussian_rational_round_assign_ref_val_val(&{y}, {z_old}, \
{w_old}, {rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_round_assign_ref_val_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, rm_re, rm_im) in complex_float_triple_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        let w_old = w.clone();
        let (o_re, o_im) =
            x.mul_add_mul_gaussian_rational_round_assign_ref_val_val(&y, z, w, rm_re, rm_im);
        println!(
            "x := {:#x}; \
x.mul_add_mul_gaussian_rational_round_assign_ref_val_val(&{:#x}, {:#x}, \
{w_old}, {rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&z_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_round_assign_ref_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, rm_re, rm_im) in complex_float_triple_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        let (o_re, o_im) =
            x.mul_add_mul_gaussian_rational_round_assign_ref_val_ref(&y, z, &w, rm_re, rm_im);
        println!(
            "x := {x_old}; \
x.mul_add_mul_gaussian_rational_round_assign_ref_val_ref(&{y}, {z_old}, \
&{w}, {rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_round_assign_ref_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, rm_re, rm_im) in complex_float_triple_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        let (o_re, o_im) =
            x.mul_add_mul_gaussian_rational_round_assign_ref_val_ref(&y, z, &w, rm_re, rm_im);
        println!(
            "x := {:#x}; \
x.mul_add_mul_gaussian_rational_round_assign_ref_val_ref(&{:#x}, {:#x}, \
&{w}, {rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&z_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_round_assign_ref_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, rm_re, rm_im) in complex_float_triple_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let w_old = w.clone();
        let (o_re, o_im) =
            x.mul_add_mul_gaussian_rational_round_assign_ref_ref_val(&y, &z, w, rm_re, rm_im);
        println!(
            "x := {x_old}; \
x.mul_add_mul_gaussian_rational_round_assign_ref_ref_val(&{y}, &{z}, \
{w_old}, {rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_round_assign_ref_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, rm_re, rm_im) in complex_float_triple_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let w_old = w.clone();
        let (o_re, o_im) =
            x.mul_add_mul_gaussian_rational_round_assign_ref_ref_val(&y, &z, w, rm_re, rm_im);
        println!(
            "x := {:#x}; \
x.mul_add_mul_gaussian_rational_round_assign_ref_ref_val(&{:#x}, &{:#x}, \
{w_old}, {rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&z),
            ComparableComplexFloatRef(&x)
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_round_assign_ref_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, rm_re, rm_im) in complex_float_triple_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) =
            x.mul_add_mul_gaussian_rational_round_assign_ref_ref_ref(&y, &z, &w, rm_re, rm_im);
        println!(
            "x := {x_old}; \
x.mul_add_mul_gaussian_rational_round_assign_ref_ref_ref(&{y}, &{z}, &{w}, \
{rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_mul_add_mul_gaussian_rational_round_assign_ref_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w, rm_re, rm_im) in complex_float_triple_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) =
            x.mul_add_mul_gaussian_rational_round_assign_ref_ref_ref(&y, &z, &w, rm_re, rm_im);
        println!(
            "x := {:#x}; \
x.mul_add_mul_gaussian_rational_round_assign_ref_ref_ref(&{:#x}, &{:#x}, \
&{w}, {rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&z),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_mul_add_mul_gaussian_rational_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.mul_add_mul_gaussian_rational_round(\
                ComplexFloat, ComplexFloat, GaussianRational, RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_triple_gaussian_rational_rms_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &sextuple_1_2_3_4_complex_float_gaussian_rational_max_complexity_bucketer(
            "x", "y", "z", "w",
        ),
        &mut [
            (
                "ComplexFloat.mul_add_mul_gaussian_rational_round(\
                ComplexFloat, ComplexFloat, GaussianRational, RoundingMode, RoundingMode)",
                &mut |(x, y, z, w, rm_re, rm_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_round(y, z, w, rm_re, rm_im));
                },
            ),
            (
                "ComplexFloat.mul_add_mul_gaussian_rational_round_val_val_val_ref(\
                ComplexFloat, ComplexFloat, &GaussianRational, RoundingMode, RoundingMode)",
                &mut |(x, y, z, w, rm_re, rm_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_round_val_val_val_ref(
                        y, z, &w, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexFloat.mul_add_mul_gaussian_rational_round_val_val_ref_val(\
                ComplexFloat, &ComplexFloat, GaussianRational, RoundingMode, RoundingMode)",
                &mut |(x, y, z, w, rm_re, rm_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_round_val_val_ref_val(
                        y, &z, w, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexFloat.mul_add_mul_gaussian_rational_round_val_val_ref_ref(\
                ComplexFloat, &ComplexFloat, &GaussianRational, RoundingMode, RoundingMode)",
                &mut |(x, y, z, w, rm_re, rm_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_round_val_val_ref_ref(
                        y, &z, &w, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexFloat.mul_add_mul_gaussian_rational_round_val_ref_val_val(\
                &ComplexFloat, ComplexFloat, GaussianRational, RoundingMode, RoundingMode)",
                &mut |(x, y, z, w, rm_re, rm_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_round_val_ref_val_val(
                        &y, z, w, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexFloat.mul_add_mul_gaussian_rational_round_val_ref_val_ref(\
                &ComplexFloat, ComplexFloat, &GaussianRational, RoundingMode, RoundingMode)",
                &mut |(x, y, z, w, rm_re, rm_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_round_val_ref_val_ref(
                        &y, z, &w, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexFloat.mul_add_mul_gaussian_rational_round_val_ref_ref_val(\
                &ComplexFloat, &ComplexFloat, GaussianRational, RoundingMode, RoundingMode)",
                &mut |(x, y, z, w, rm_re, rm_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_round_val_ref_ref_val(
                        &y, &z, w, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexFloat.mul_add_mul_gaussian_rational_round_val_ref_ref_ref(\
                &ComplexFloat, &ComplexFloat, &GaussianRational, RoundingMode, RoundingMode)",
                &mut |(x, y, z, w, rm_re, rm_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_round_val_ref_ref_ref(
                        &y, &z, &w, rm_re, rm_im
                    ));
                },
            ),
            (
                "(&ComplexFloat).mul_add_mul_gaussian_rational_round_ref_ref_ref_ref(\
                &ComplexFloat, &ComplexFloat, &GaussianRational, RoundingMode, RoundingMode)",
                &mut |(x, y, z, w, rm_re, rm_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_round_ref_ref_ref_ref(
                        &y, &z, &w, rm_re, rm_im
                    ));
                },
            ),
        ],
    );
}

fn benchmark_complex_float_mul_add_mul_gaussian_rational_round_assign_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.mul_add_mul_gaussian_rational_round_assign(\
                ComplexFloat, ComplexFloat, GaussianRational, RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_triple_gaussian_rational_rms_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &sextuple_1_2_3_4_complex_float_gaussian_rational_max_complexity_bucketer(
            "x", "y", "z", "w",
        ),
        &mut [
            (
                "ComplexFloat.mul_add_mul_gaussian_rational_round_assign(\
                ComplexFloat, ComplexFloat, GaussianRational, RoundingMode, RoundingMode)",
                &mut |(mut x, y, z, w, rm_re, rm_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_round_assign(y, z, w, rm_re, rm_im));
                },
            ),
            (
                "ComplexFloat.mul_add_mul_gaussian_rational_round_assign_val_val_ref(\
                ComplexFloat, ComplexFloat, &GaussianRational, RoundingMode, RoundingMode)",
                &mut |(mut x, y, z, w, rm_re, rm_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_round_assign_val_val_ref(
                        y, z, &w, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexFloat.mul_add_mul_gaussian_rational_round_assign_val_ref_val(\
                ComplexFloat, &ComplexFloat, GaussianRational, RoundingMode, RoundingMode)",
                &mut |(mut x, y, z, w, rm_re, rm_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_round_assign_val_ref_val(
                        y, &z, w, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexFloat.mul_add_mul_gaussian_rational_round_assign_val_ref_ref(\
                ComplexFloat, &ComplexFloat, &GaussianRational, RoundingMode, RoundingMode)",
                &mut |(mut x, y, z, w, rm_re, rm_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_round_assign_val_ref_ref(
                        y, &z, &w, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexFloat.mul_add_mul_gaussian_rational_round_assign_ref_val_val(\
                &ComplexFloat, ComplexFloat, GaussianRational, RoundingMode, RoundingMode)",
                &mut |(mut x, y, z, w, rm_re, rm_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_round_assign_ref_val_val(
                        &y, z, w, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexFloat.mul_add_mul_gaussian_rational_round_assign_ref_val_ref(\
                &ComplexFloat, ComplexFloat, &GaussianRational, RoundingMode, RoundingMode)",
                &mut |(mut x, y, z, w, rm_re, rm_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_round_assign_ref_val_ref(
                        &y, z, &w, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexFloat.mul_add_mul_gaussian_rational_round_assign_ref_ref_val(\
                &ComplexFloat, &ComplexFloat, GaussianRational, RoundingMode, RoundingMode)",
                &mut |(mut x, y, z, w, rm_re, rm_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_round_assign_ref_ref_val(
                        &y, &z, w, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexFloat.mul_add_mul_gaussian_rational_round_assign_ref_ref_ref(\
                &ComplexFloat, &ComplexFloat, &GaussianRational, RoundingMode, RoundingMode)",
                &mut |(mut x, y, z, w, rm_re, rm_im)| {
                    no_out!(x.mul_add_mul_gaussian_rational_round_assign_ref_ref_ref(
                        &y, &z, &w, rm_re, rm_im
                    ));
                },
            ),
        ],
    );
}
