// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::arithmetic::traits::{AddMul, AddMulAssign};
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_float::ComparableComplexFloatRef;
use malachite_float::test_util::bench::bucketers::{
    quintuple_1_2_3_complex_float_pair_gaussian_rational_max_complexity_bucketer,
    septuple_1_2_3_complex_float_pair_gaussian_rational_max_complexity_bucketer,
    triple_1_2_3_complex_float_pair_gaussian_rational_max_complexity_bucketer,
};
use malachite_float::test_util::generators::{
    complex_float_pair_gaussian_rational_part_precs_and_rms_gen_var_1,
    complex_float_pair_gaussian_rational_part_precs_gen,
    complex_float_pair_gaussian_rational_rms_gen_var_1,
    complex_float_pair_gaussian_rational_triple_gen,
};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_complex_float_add_mul_gaussian_rational);
    register_demo!(runner, demo_complex_float_add_mul_gaussian_rational_debug);
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_val_val_ref
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_val_val_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_val_ref_val
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_val_ref_val_debug
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_val_ref_ref
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_val_ref_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_ref_val_val
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_ref_val_val_debug
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_ref_val_ref
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_ref_val_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_ref_ref_val
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_ref_ref_val_debug
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_ref_ref_ref
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_ref_ref_ref_debug
    );
    register_demo!(runner, demo_complex_float_add_mul_gaussian_rational_assign);
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_assign_debug
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_assign_val_ref
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_assign_val_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_assign_ref_val
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_assign_ref_val_debug
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_assign_ref_ref
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_assign_ref_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_prec_round
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_prec_round_debug
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_prec_round_val_val_ref
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_prec_round_val_val_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_prec_round_val_ref_val
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_prec_round_val_ref_val_debug
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_prec_round_val_ref_ref
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_prec_round_val_ref_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_prec_round_ref_val_val
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_prec_round_ref_val_val_debug
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_prec_round_ref_val_ref
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_prec_round_ref_val_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_prec_round_ref_ref_val
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_prec_round_ref_ref_val_debug
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_prec_round_ref_ref_ref
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_prec_round_ref_ref_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_prec_round_assign
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_prec_round_assign_debug
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_prec_round_assign_val_ref
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_prec_round_assign_val_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_prec_round_assign_ref_val
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_prec_round_assign_ref_val_debug
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_prec_round_assign_ref_ref
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_prec_round_assign_ref_ref_debug
    );
    register_demo!(runner, demo_complex_float_add_mul_gaussian_rational_prec);
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_prec_debug
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_prec_val_val_ref
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_prec_val_val_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_prec_val_ref_val
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_prec_val_ref_val_debug
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_prec_val_ref_ref
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_prec_val_ref_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_prec_ref_val_val
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_prec_ref_val_val_debug
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_prec_ref_val_ref
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_prec_ref_val_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_prec_ref_ref_val
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_prec_ref_ref_val_debug
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_prec_ref_ref_ref
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_prec_ref_ref_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_prec_assign
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_prec_assign_debug
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_prec_assign_val_ref
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_prec_assign_val_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_prec_assign_ref_val
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_prec_assign_ref_val_debug
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_prec_assign_ref_ref
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_prec_assign_ref_ref_debug
    );
    register_demo!(runner, demo_complex_float_add_mul_gaussian_rational_round);
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_round_debug
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_round_val_val_ref
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_round_val_val_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_round_val_ref_val
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_round_val_ref_val_debug
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_round_val_ref_ref
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_round_val_ref_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_round_ref_val_val
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_round_ref_val_val_debug
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_round_ref_val_ref
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_round_ref_val_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_round_ref_ref_val
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_round_ref_ref_val_debug
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_round_ref_ref_ref
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_round_ref_ref_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_round_assign
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_round_assign_debug
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_round_assign_val_ref
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_round_assign_val_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_round_assign_ref_val
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_round_assign_ref_val_debug
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_round_assign_ref_ref
    );
    register_demo!(
        runner,
        demo_complex_float_add_mul_gaussian_rational_round_assign_ref_ref_debug
    );

    register_bench!(
        runner,
        benchmark_complex_float_add_mul_gaussian_rational_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_add_mul_gaussian_rational_assign_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_add_mul_gaussian_rational_prec_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_add_mul_gaussian_rational_prec_round_assign_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_add_mul_gaussian_rational_prec_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_add_mul_gaussian_rational_prec_assign_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_add_mul_gaussian_rational_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_add_mul_gaussian_rational_round_assign_evaluation_strategy
    );
}

fn demo_complex_float_add_mul_gaussian_rational(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, z) in complex_float_pair_gaussian_rational_triple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        let w = x.add_mul(y, z);
        println!("({x_old}).add_mul({y_old}, {z_old}) = {w}");
    }
}

fn demo_complex_float_add_mul_gaussian_rational_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z) in complex_float_pair_gaussian_rational_triple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        let w = x.add_mul(y, z);
        println!(
            "({:#x}).add_mul({:#x}, {z_old}) = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&w)
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_val_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z) in complex_float_pair_gaussian_rational_triple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let w = x.add_mul(y, &z);
        println!("({x_old}).add_mul({y_old}, &{z}) = {w}");
    }
}

fn demo_complex_float_add_mul_gaussian_rational_val_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z) in complex_float_pair_gaussian_rational_triple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let w = x.add_mul(y, &z);
        println!(
            "({:#x}).add_mul({:#x}, &{z}) = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&w)
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_val_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z) in complex_float_pair_gaussian_rational_triple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        let w = x.add_mul(&y, z);
        println!("({x_old}).add_mul(&{y}, {z_old}) = {w}");
    }
}

fn demo_complex_float_add_mul_gaussian_rational_val_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z) in complex_float_pair_gaussian_rational_triple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        let w = x.add_mul(&y, z);
        println!(
            "({:#x}).add_mul(&{:#x}, {z_old}) = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&w)
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_val_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z) in complex_float_pair_gaussian_rational_triple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let w = x.add_mul(&y, &z);
        println!("({x_old}).add_mul(&{y}, &{z}) = {w}");
    }
}

fn demo_complex_float_add_mul_gaussian_rational_val_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z) in complex_float_pair_gaussian_rational_triple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let w = x.add_mul(&y, &z);
        println!(
            "({:#x}).add_mul(&{:#x}, &{z}) = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&w)
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_ref_val_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z) in complex_float_pair_gaussian_rational_triple_gen()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        let z_old = z.clone();
        let w = (&x).add_mul(y, z);
        println!("(&{x}).add_mul({y_old}, {z_old}) = {w}");
    }
}

fn demo_complex_float_add_mul_gaussian_rational_ref_val_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z) in complex_float_pair_gaussian_rational_triple_gen()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        let z_old = z.clone();
        let w = (&x).add_mul(y, z);
        println!(
            "(&{:#x}).add_mul({:#x}, {z_old}) = {:#x}",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&w)
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_ref_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z) in complex_float_pair_gaussian_rational_triple_gen()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        let w = (&x).add_mul(y, &z);
        println!("(&{x}).add_mul({y_old}, &{z}) = {w}");
    }
}

fn demo_complex_float_add_mul_gaussian_rational_ref_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z) in complex_float_pair_gaussian_rational_triple_gen()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        let w = (&x).add_mul(y, &z);
        println!(
            "(&{:#x}).add_mul({:#x}, &{z}) = {:#x}",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&w)
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_ref_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z) in complex_float_pair_gaussian_rational_triple_gen()
        .get(gm, config)
        .take(limit)
    {
        let z_old = z.clone();
        let w = (&x).add_mul(&y, z);
        println!("(&{x}).add_mul(&{y}, {z_old}) = {w}");
    }
}

fn demo_complex_float_add_mul_gaussian_rational_ref_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z) in complex_float_pair_gaussian_rational_triple_gen()
        .get(gm, config)
        .take(limit)
    {
        let z_old = z.clone();
        let w = (&x).add_mul(&y, z);
        println!(
            "(&{:#x}).add_mul(&{:#x}, {z_old}) = {:#x}",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&w)
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_ref_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z) in complex_float_pair_gaussian_rational_triple_gen()
        .get(gm, config)
        .take(limit)
    {
        let w = (&x).add_mul(&y, &z);
        println!("(&{x}).add_mul(&{y}, &{z}) = {w}");
    }
}

fn demo_complex_float_add_mul_gaussian_rational_ref_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z) in complex_float_pair_gaussian_rational_triple_gen()
        .get(gm, config)
        .take(limit)
    {
        let w = (&x).add_mul(&y, &z);
        println!(
            "(&{:#x}).add_mul(&{:#x}, &{z}) = {:#x}",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&w)
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z) in complex_float_pair_gaussian_rational_triple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        x.add_mul_assign(y, z);
        println!("x := {x_old}; x.add_mul_assign({y_old}, {z_old}); x = {x}");
    }
}

fn demo_complex_float_add_mul_gaussian_rational_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z) in complex_float_pair_gaussian_rational_triple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        x.add_mul_assign(y, z);
        println!(
            "x := {:#x}; x.add_mul_assign({:#x}, {z_old}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_assign_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z) in complex_float_pair_gaussian_rational_triple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        x.add_mul_assign(y, &z);
        println!("x := {x_old}; x.add_mul_assign({y_old}, &{z}); x = {x}");
    }
}

fn demo_complex_float_add_mul_gaussian_rational_assign_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z) in complex_float_pair_gaussian_rational_triple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        x.add_mul_assign(y, &z);
        println!(
            "x := {:#x}; x.add_mul_assign({:#x}, &{z}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_assign_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z) in complex_float_pair_gaussian_rational_triple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        x.add_mul_assign(&y, z);
        println!("x := {x_old}; x.add_mul_assign(&{y}, {z_old}); x = {x}");
    }
}

fn demo_complex_float_add_mul_gaussian_rational_assign_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z) in complex_float_pair_gaussian_rational_triple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        x.add_mul_assign(&y, z);
        println!(
            "x := {:#x}; x.add_mul_assign(&{:#x}, {z_old}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&x)
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_assign_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z) in complex_float_pair_gaussian_rational_triple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        x.add_mul_assign(&y, &z);
        println!("x := {x_old}; x.add_mul_assign(&{y}, &{z}); x = {x}");
    }
}

fn demo_complex_float_add_mul_gaussian_rational_assign_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z) in complex_float_pair_gaussian_rational_triple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        x.add_mul_assign(&y, &z);
        println!(
            "x := {:#x}; x.add_mul_assign(&{:#x}, &{z}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_add_mul_gaussian_rational_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.add_mul(ComplexFloat, GaussianRational)",
        BenchmarkType::EvaluationStrategy,
        complex_float_pair_gaussian_rational_triple_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_2_3_complex_float_pair_gaussian_rational_max_complexity_bucketer("x", "y", "z"),
        &mut [
            (
                "ComplexFloat.add_mul(ComplexFloat, GaussianRational)",
                &mut |(x, y, z)| {
                    no_out!(x.add_mul(y, z));
                },
            ),
            (
                "ComplexFloat.add_mul(ComplexFloat, &GaussianRational)",
                &mut |(x, y, z)| {
                    no_out!(x.add_mul(y, &z));
                },
            ),
            (
                "ComplexFloat.add_mul(&ComplexFloat, GaussianRational)",
                &mut |(x, y, z)| {
                    no_out!(x.add_mul(&y, z));
                },
            ),
            (
                "ComplexFloat.add_mul(&ComplexFloat, &GaussianRational)",
                &mut |(x, y, z)| {
                    no_out!(x.add_mul(&y, &z));
                },
            ),
            (
                "(&ComplexFloat).add_mul(ComplexFloat, GaussianRational)",
                &mut |(x, y, z)| {
                    no_out!((&x).add_mul(y, z));
                },
            ),
            (
                "(&ComplexFloat).add_mul(ComplexFloat, &GaussianRational)",
                &mut |(x, y, z)| {
                    no_out!((&x).add_mul(y, &z));
                },
            ),
            (
                "(&ComplexFloat).add_mul(&ComplexFloat, GaussianRational)",
                &mut |(x, y, z)| {
                    no_out!((&x).add_mul(&y, z));
                },
            ),
            (
                "(&ComplexFloat).add_mul(&ComplexFloat, &GaussianRational)",
                &mut |(x, y, z)| {
                    no_out!((&x).add_mul(&y, &z));
                },
            ),
        ],
    );
}

fn benchmark_complex_float_add_mul_gaussian_rational_assign_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.add_mul_assign(ComplexFloat, GaussianRational)",
        BenchmarkType::EvaluationStrategy,
        complex_float_pair_gaussian_rational_triple_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_2_3_complex_float_pair_gaussian_rational_max_complexity_bucketer("x", "y", "z"),
        &mut [
            (
                "ComplexFloat.add_mul_assign(ComplexFloat, GaussianRational)",
                &mut |(mut x, y, z)| {
                    no_out!(x.add_mul_assign(y, z));
                },
            ),
            (
                "ComplexFloat.add_mul_assign(ComplexFloat, &GaussianRational)",
                &mut |(mut x, y, z)| {
                    no_out!(x.add_mul_assign(y, &z));
                },
            ),
            (
                "ComplexFloat.add_mul_assign(&ComplexFloat, GaussianRational)",
                &mut |(mut x, y, z)| {
                    no_out!(x.add_mul_assign(&y, z));
                },
            ),
            (
                "ComplexFloat.add_mul_assign(&ComplexFloat, &GaussianRational)",
                &mut |(mut x, y, z)| {
                    no_out!(x.add_mul_assign(&y, &z));
                },
            ),
        ],
    );
}

fn demo_complex_float_add_mul_gaussian_rational_prec_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, prec_re, prec_im, rm_re, rm_im) in
        complex_float_pair_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        let (w, o_re, o_im) =
            x.add_mul_gaussian_rational_prec_round(y, z, prec_re, prec_im, rm_re, rm_im);
        println!(
            "({x_old}).add_mul_gaussian_rational_prec_round({y_old}, {z_old}, \
{prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({w}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, prec_re, prec_im, rm_re, rm_im) in
        complex_float_pair_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        let (w, o_re, o_im) =
            x.add_mul_gaussian_rational_prec_round(y, z, prec_re, prec_im, rm_re, rm_im);
        println!(
            "({:#x}).add_mul_gaussian_rational_prec_round({:#x}, {z_old}, {prec_re}, \
{prec_im}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&w)
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_prec_round_val_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, prec_re, prec_im, rm_re, rm_im) in
        complex_float_pair_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (w, o_re, o_im) = x.add_mul_gaussian_rational_prec_round_val_val_ref(
            y, &z, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "({x_old}).add_mul_gaussian_rational_prec_round_val_val_ref({y_old}, &{z}, \
{prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({w}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_prec_round_val_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, prec_re, prec_im, rm_re, rm_im) in
        complex_float_pair_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (w, o_re, o_im) = x.add_mul_gaussian_rational_prec_round_val_val_ref(
            y, &z, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "({:#x}).add_mul_gaussian_rational_prec_round_val_val_ref({:#x}, &{z}, \
{prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&w)
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_prec_round_val_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, prec_re, prec_im, rm_re, rm_im) in
        complex_float_pair_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        let (w, o_re, o_im) = x.add_mul_gaussian_rational_prec_round_val_ref_val(
            &y, z, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "({x_old}).add_mul_gaussian_rational_prec_round_val_ref_val(&{y}, {z_old}, \
{prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({w}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_prec_round_val_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, prec_re, prec_im, rm_re, rm_im) in
        complex_float_pair_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        let (w, o_re, o_im) = x.add_mul_gaussian_rational_prec_round_val_ref_val(
            &y, z, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "({:#x}).add_mul_gaussian_rational_prec_round_val_ref_val(&{:#x}, {z_old}, \
{prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&w)
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_prec_round_val_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, prec_re, prec_im, rm_re, rm_im) in
        complex_float_pair_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (w, o_re, o_im) = x.add_mul_gaussian_rational_prec_round_val_ref_ref(
            &y, &z, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "({x_old}).add_mul_gaussian_rational_prec_round_val_ref_ref(&{y}, &{z}, \
{prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({w}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_prec_round_val_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, prec_re, prec_im, rm_re, rm_im) in
        complex_float_pair_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (w, o_re, o_im) = x.add_mul_gaussian_rational_prec_round_val_ref_ref(
            &y, &z, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "({:#x}).add_mul_gaussian_rational_prec_round_val_ref_ref(&{:#x}, &{z}, \
{prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&w)
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_prec_round_ref_val_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, prec_re, prec_im, rm_re, rm_im) in
        complex_float_pair_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let y_old = y.clone();
        let z_old = z.clone();
        let (w, o_re, o_im) = x
            .add_mul_gaussian_rational_prec_round_ref_val_val(y, z, prec_re, prec_im, rm_re, rm_im);
        println!(
            "(&{x}).add_mul_gaussian_rational_prec_round_ref_val_val({y_old}, {z_old}, \
{prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({w}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_prec_round_ref_val_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, prec_re, prec_im, rm_re, rm_im) in
        complex_float_pair_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let y_old = y.clone();
        let z_old = z.clone();
        let (w, o_re, o_im) = x
            .add_mul_gaussian_rational_prec_round_ref_val_val(y, z, prec_re, prec_im, rm_re, rm_im);
        println!(
            "(&{:#x}).add_mul_gaussian_rational_prec_round_ref_val_val({:#x}, {z_old}, \
{prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&w)
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_prec_round_ref_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, prec_re, prec_im, rm_re, rm_im) in
        complex_float_pair_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let y_old = y.clone();
        let (w, o_re, o_im) = x.add_mul_gaussian_rational_prec_round_ref_val_ref(
            y, &z, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "(&{x}).add_mul_gaussian_rational_prec_round_ref_val_ref({y_old}, &{z}, \
{prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({w}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_prec_round_ref_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, prec_re, prec_im, rm_re, rm_im) in
        complex_float_pair_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let y_old = y.clone();
        let (w, o_re, o_im) = x.add_mul_gaussian_rational_prec_round_ref_val_ref(
            y, &z, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "(&{:#x}).add_mul_gaussian_rational_prec_round_ref_val_ref({:#x}, &{z}, \
{prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&w)
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_prec_round_ref_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, prec_re, prec_im, rm_re, rm_im) in
        complex_float_pair_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let z_old = z.clone();
        let (w, o_re, o_im) = x.add_mul_gaussian_rational_prec_round_ref_ref_val(
            &y, z, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "(&{x}).add_mul_gaussian_rational_prec_round_ref_ref_val(&{y}, {z_old}, \
{prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({w}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_prec_round_ref_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, prec_re, prec_im, rm_re, rm_im) in
        complex_float_pair_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let z_old = z.clone();
        let (w, o_re, o_im) = x.add_mul_gaussian_rational_prec_round_ref_ref_val(
            &y, z, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "(&{:#x}).add_mul_gaussian_rational_prec_round_ref_ref_val(&{:#x}, {z_old}, \
{prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&w)
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_prec_round_ref_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, prec_re, prec_im, rm_re, rm_im) in
        complex_float_pair_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let (w, o_re, o_im) = x.add_mul_gaussian_rational_prec_round_ref_ref_ref(
            &y, &z, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "(&{x}).add_mul_gaussian_rational_prec_round_ref_ref_ref(&{y}, &{z}, \
{prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({w}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_prec_round_ref_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, prec_re, prec_im, rm_re, rm_im) in
        complex_float_pair_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let (w, o_re, o_im) = x.add_mul_gaussian_rational_prec_round_ref_ref_ref(
            &y, &z, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "(&{:#x}).add_mul_gaussian_rational_prec_round_ref_ref_ref(&{:#x}, &{z}, \
{prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&w)
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_prec_round_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, prec_re, prec_im, rm_re, rm_im) in
        complex_float_pair_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        let (o_re, o_im) =
            x.add_mul_gaussian_rational_prec_round_assign(y, z, prec_re, prec_im, rm_re, rm_im);
        println!(
            "x := {x_old}; x.add_mul_gaussian_rational_prec_round_assign({y_old}, \
{z_old}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x \
= {x}"
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_prec_round_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, prec_re, prec_im, rm_re, rm_im) in
        complex_float_pair_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        let (o_re, o_im) =
            x.add_mul_gaussian_rational_prec_round_assign(y, z, prec_re, prec_im, rm_re, rm_im);
        println!(
            "x := {:#x}; x.add_mul_gaussian_rational_prec_round_assign({:#x}, {z_old}, \
{prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_prec_round_assign_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, prec_re, prec_im, rm_re, rm_im) in
        complex_float_pair_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (o_re, o_im) = x.add_mul_gaussian_rational_prec_round_assign_val_ref(
            y, &z, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "x := {x_old}; \
x.add_mul_gaussian_rational_prec_round_assign_val_ref({y_old}, &{z}, \
{prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_prec_round_assign_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, prec_re, prec_im, rm_re, rm_im) in
        complex_float_pair_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (o_re, o_im) = x.add_mul_gaussian_rational_prec_round_assign_val_ref(
            y, &z, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "x := {:#x}; x.add_mul_gaussian_rational_prec_round_assign_val_ref({:#x}, \
&{z}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x = \
{:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_prec_round_assign_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, prec_re, prec_im, rm_re, rm_im) in
        complex_float_pair_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        let (o_re, o_im) = x.add_mul_gaussian_rational_prec_round_assign_ref_val(
            &y, z, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "x := {x_old}; x.add_mul_gaussian_rational_prec_round_assign_ref_val(&{y}, \
{z_old}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x \
= {x}"
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_prec_round_assign_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, prec_re, prec_im, rm_re, rm_im) in
        complex_float_pair_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        let (o_re, o_im) = x.add_mul_gaussian_rational_prec_round_assign_ref_val(
            &y, z, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "x := {:#x}; x.add_mul_gaussian_rational_prec_round_assign_ref_val(&{:#x}, \
{z_old}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x \
= {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&x)
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_prec_round_assign_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, prec_re, prec_im, rm_re, rm_im) in
        complex_float_pair_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.add_mul_gaussian_rational_prec_round_assign_ref_ref(
            &y, &z, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "x := {x_old}; x.add_mul_gaussian_rational_prec_round_assign_ref_ref(&{y}, \
&{z}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x = \
{x}"
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_prec_round_assign_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, prec_re, prec_im, rm_re, rm_im) in
        complex_float_pair_gaussian_rational_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.add_mul_gaussian_rational_prec_round_assign_ref_ref(
            &y, &z, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "x := {:#x}; x.add_mul_gaussian_rational_prec_round_assign_ref_ref(&{:#x}, \
&{z}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x = \
{:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_add_mul_gaussian_rational_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.add_mul_gaussian_rational_prec_round(\
        ComplexFloat, GaussianRational, u64, u64, RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_pair_gaussian_rational_part_precs_and_rms_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &septuple_1_2_3_complex_float_pair_gaussian_rational_max_complexity_bucketer("x", "y", "z"),
        &mut [
            (
                "ComplexFloat.add_mul_gaussian_rational_prec_round(\
                ComplexFloat, GaussianRational, u64, u64, RoundingMode, RoundingMode)",
                &mut |(x, y, z, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.add_mul_gaussian_rational_prec_round(
                        y, z, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexFloat.add_mul_gaussian_rational_prec_round_val_val_ref(\
                ComplexFloat, &GaussianRational, u64, u64, RoundingMode, RoundingMode)",
                &mut |(x, y, z, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.add_mul_gaussian_rational_prec_round_val_val_ref(
                        y, &z, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexFloat.add_mul_gaussian_rational_prec_round_val_ref_val(\
                &ComplexFloat, GaussianRational, u64, u64, RoundingMode, RoundingMode)",
                &mut |(x, y, z, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.add_mul_gaussian_rational_prec_round_val_ref_val(
                        &y, z, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexFloat.add_mul_gaussian_rational_prec_round_val_ref_ref(\
                &ComplexFloat, &GaussianRational, u64, u64, RoundingMode, RoundingMode)",
                &mut |(x, y, z, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.add_mul_gaussian_rational_prec_round_val_ref_ref(
                        &y, &z, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
            (
                "(&ComplexFloat).add_mul_gaussian_rational_prec_round_ref_val_val(\
                ComplexFloat, GaussianRational, u64, u64, RoundingMode, RoundingMode)",
                &mut |(x, y, z, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.add_mul_gaussian_rational_prec_round_ref_val_val(
                        y, z, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
            (
                "(&ComplexFloat).add_mul_gaussian_rational_prec_round_ref_val_ref(\
                ComplexFloat, &GaussianRational, u64, u64, RoundingMode, RoundingMode)",
                &mut |(x, y, z, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.add_mul_gaussian_rational_prec_round_ref_val_ref(
                        y, &z, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
            (
                "(&ComplexFloat).add_mul_gaussian_rational_prec_round_ref_ref_val(\
                &ComplexFloat, GaussianRational, u64, u64, RoundingMode, RoundingMode)",
                &mut |(x, y, z, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.add_mul_gaussian_rational_prec_round_ref_ref_val(
                        &y, z, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
            (
                "(&ComplexFloat).add_mul_gaussian_rational_prec_round_ref_ref_ref(\
                &ComplexFloat, &GaussianRational, u64, u64, RoundingMode, RoundingMode)",
                &mut |(x, y, z, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.add_mul_gaussian_rational_prec_round_ref_ref_ref(
                        &y, &z, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
        ],
    );
}

fn benchmark_complex_float_add_mul_gaussian_rational_prec_round_assign_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.add_mul_gaussian_rational_prec_round_assign(\
        ComplexFloat, GaussianRational, u64, u64, RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_pair_gaussian_rational_part_precs_and_rms_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &septuple_1_2_3_complex_float_pair_gaussian_rational_max_complexity_bucketer("x", "y", "z"),
        &mut [
            (
                "ComplexFloat.add_mul_gaussian_rational_prec_round_assign(\
                ComplexFloat, GaussianRational, u64, u64, RoundingMode, RoundingMode)",
                &mut |(mut x, y, z, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.add_mul_gaussian_rational_prec_round_assign(
                        y, z, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexFloat.add_mul_gaussian_rational_prec_round_assign_val_ref(\
                ComplexFloat, &GaussianRational, u64, u64, RoundingMode, RoundingMode)",
                &mut |(mut x, y, z, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.add_mul_gaussian_rational_prec_round_assign_val_ref(
                        y, &z, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexFloat.add_mul_gaussian_rational_prec_round_assign_ref_val(\
                &ComplexFloat, GaussianRational, u64, u64, RoundingMode, RoundingMode)",
                &mut |(mut x, y, z, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.add_mul_gaussian_rational_prec_round_assign_ref_val(
                        &y, z, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexFloat.add_mul_gaussian_rational_prec_round_assign_ref_ref(\
                &ComplexFloat, &GaussianRational, u64, u64, RoundingMode, RoundingMode)",
                &mut |(mut x, y, z, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.add_mul_gaussian_rational_prec_round_assign_ref_ref(
                        &y, &z, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
        ],
    );
}

fn demo_complex_float_add_mul_gaussian_rational_prec(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, prec_re, prec_im) in complex_float_pair_gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        let (w, o_re, o_im) = x.add_mul_gaussian_rational_prec(y, z, prec_re, prec_im);
        println!(
            "({x_old}).add_mul_gaussian_rational_prec({y_old}, {z_old}, {prec_re}, \
{prec_im}) = ({w}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_prec_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, prec_re, prec_im) in complex_float_pair_gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        let (w, o_re, o_im) = x.add_mul_gaussian_rational_prec(y, z, prec_re, prec_im);
        println!(
            "({:#x}).add_mul_gaussian_rational_prec({:#x}, {z_old}, {prec_re}, \
{prec_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&w)
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_prec_val_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, prec_re, prec_im) in complex_float_pair_gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (w, o_re, o_im) = x.add_mul_gaussian_rational_prec_val_val_ref(y, &z, prec_re, prec_im);
        println!(
            "({x_old}).add_mul_gaussian_rational_prec_val_val_ref({y_old}, &{z}, \
{prec_re}, {prec_im}) = ({w}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_prec_val_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, prec_re, prec_im) in complex_float_pair_gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (w, o_re, o_im) = x.add_mul_gaussian_rational_prec_val_val_ref(y, &z, prec_re, prec_im);
        println!(
            "({:#x}).add_mul_gaussian_rational_prec_val_val_ref({:#x}, &{z}, {prec_re}, \
{prec_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&w)
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_prec_val_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, prec_re, prec_im) in complex_float_pair_gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        let (w, o_re, o_im) = x.add_mul_gaussian_rational_prec_val_ref_val(&y, z, prec_re, prec_im);
        println!(
            "({x_old}).add_mul_gaussian_rational_prec_val_ref_val(&{y}, {z_old}, \
{prec_re}, {prec_im}) = ({w}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_prec_val_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, prec_re, prec_im) in complex_float_pair_gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        let (w, o_re, o_im) = x.add_mul_gaussian_rational_prec_val_ref_val(&y, z, prec_re, prec_im);
        println!(
            "({:#x}).add_mul_gaussian_rational_prec_val_ref_val(&{:#x}, {z_old}, \
{prec_re}, {prec_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&w)
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_prec_val_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, prec_re, prec_im) in complex_float_pair_gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (w, o_re, o_im) =
            x.add_mul_gaussian_rational_prec_val_ref_ref(&y, &z, prec_re, prec_im);
        println!(
            "({x_old}).add_mul_gaussian_rational_prec_val_ref_ref(&{y}, &{z}, \
{prec_re}, {prec_im}) = ({w}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_prec_val_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, prec_re, prec_im) in complex_float_pair_gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (w, o_re, o_im) =
            x.add_mul_gaussian_rational_prec_val_ref_ref(&y, &z, prec_re, prec_im);
        println!(
            "({:#x}).add_mul_gaussian_rational_prec_val_ref_ref(&{:#x}, &{z}, \
{prec_re}, {prec_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&w)
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_prec_ref_val_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, prec_re, prec_im) in complex_float_pair_gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        let z_old = z.clone();
        let (w, o_re, o_im) = x.add_mul_gaussian_rational_prec_ref_val_val(y, z, prec_re, prec_im);
        println!(
            "(&{x}).add_mul_gaussian_rational_prec_ref_val_val({y_old}, {z_old}, \
{prec_re}, {prec_im}) = ({w}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_prec_ref_val_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, prec_re, prec_im) in complex_float_pair_gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        let z_old = z.clone();
        let (w, o_re, o_im) = x.add_mul_gaussian_rational_prec_ref_val_val(y, z, prec_re, prec_im);
        println!(
            "(&{:#x}).add_mul_gaussian_rational_prec_ref_val_val({:#x}, {z_old}, \
{prec_re}, {prec_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&w)
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_prec_ref_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, prec_re, prec_im) in complex_float_pair_gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        let (w, o_re, o_im) = x.add_mul_gaussian_rational_prec_ref_val_ref(y, &z, prec_re, prec_im);
        println!(
            "(&{x}).add_mul_gaussian_rational_prec_ref_val_ref({y_old}, &{z}, \
{prec_re}, {prec_im}) = ({w}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_prec_ref_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, prec_re, prec_im) in complex_float_pair_gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        let (w, o_re, o_im) = x.add_mul_gaussian_rational_prec_ref_val_ref(y, &z, prec_re, prec_im);
        println!(
            "(&{:#x}).add_mul_gaussian_rational_prec_ref_val_ref({:#x}, &{z}, \
{prec_re}, {prec_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&w)
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_prec_ref_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, prec_re, prec_im) in complex_float_pair_gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let z_old = z.clone();
        let (w, o_re, o_im) = x.add_mul_gaussian_rational_prec_ref_ref_val(&y, z, prec_re, prec_im);
        println!(
            "(&{x}).add_mul_gaussian_rational_prec_ref_ref_val(&{y}, {z_old}, \
{prec_re}, {prec_im}) = ({w}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_prec_ref_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, prec_re, prec_im) in complex_float_pair_gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let z_old = z.clone();
        let (w, o_re, o_im) = x.add_mul_gaussian_rational_prec_ref_ref_val(&y, z, prec_re, prec_im);
        println!(
            "(&{:#x}).add_mul_gaussian_rational_prec_ref_ref_val(&{:#x}, {z_old}, \
{prec_re}, {prec_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&w)
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_prec_ref_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, prec_re, prec_im) in complex_float_pair_gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (w, o_re, o_im) =
            x.add_mul_gaussian_rational_prec_ref_ref_ref(&y, &z, prec_re, prec_im);
        println!(
            "(&{x}).add_mul_gaussian_rational_prec_ref_ref_ref(&{y}, &{z}, {prec_re}, \
{prec_im}) = ({w}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_prec_ref_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, prec_re, prec_im) in complex_float_pair_gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (w, o_re, o_im) =
            x.add_mul_gaussian_rational_prec_ref_ref_ref(&y, &z, prec_re, prec_im);
        println!(
            "(&{:#x}).add_mul_gaussian_rational_prec_ref_ref_ref(&{:#x}, &{z}, \
{prec_re}, {prec_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&w)
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_prec_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, prec_re, prec_im) in complex_float_pair_gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        let (o_re, o_im) = x.add_mul_gaussian_rational_prec_assign(y, z, prec_re, prec_im);
        println!(
            "x := {x_old}; x.add_mul_gaussian_rational_prec_assign({y_old}, {z_old}, \
{prec_re}, {prec_im}) = ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_prec_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, prec_re, prec_im) in complex_float_pair_gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        let (o_re, o_im) = x.add_mul_gaussian_rational_prec_assign(y, z, prec_re, prec_im);
        println!(
            "x := {:#x}; x.add_mul_gaussian_rational_prec_assign({:#x}, {z_old}, \
{prec_re}, {prec_im}) = ({o_re:?}, {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_prec_assign_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, prec_re, prec_im) in complex_float_pair_gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (o_re, o_im) = x.add_mul_gaussian_rational_prec_assign_val_ref(y, &z, prec_re, prec_im);
        println!(
            "x := {x_old}; x.add_mul_gaussian_rational_prec_assign_val_ref({y_old}, \
&{z}, {prec_re}, {prec_im}) = ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_prec_assign_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, prec_re, prec_im) in complex_float_pair_gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (o_re, o_im) = x.add_mul_gaussian_rational_prec_assign_val_ref(y, &z, prec_re, prec_im);
        println!(
            "x := {:#x}; x.add_mul_gaussian_rational_prec_assign_val_ref({:#x}, &{z}, \
{prec_re}, {prec_im}) = ({o_re:?}, {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_prec_assign_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, prec_re, prec_im) in complex_float_pair_gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        let (o_re, o_im) = x.add_mul_gaussian_rational_prec_assign_ref_val(&y, z, prec_re, prec_im);
        println!(
            "x := {x_old}; x.add_mul_gaussian_rational_prec_assign_ref_val(&{y}, \
{z_old}, {prec_re}, {prec_im}) = ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_prec_assign_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, prec_re, prec_im) in complex_float_pair_gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        let (o_re, o_im) = x.add_mul_gaussian_rational_prec_assign_ref_val(&y, z, prec_re, prec_im);
        println!(
            "x := {:#x}; x.add_mul_gaussian_rational_prec_assign_ref_val(&{:#x}, \
{z_old}, {prec_re}, {prec_im}) = ({o_re:?}, {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&x)
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_prec_assign_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, prec_re, prec_im) in complex_float_pair_gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) =
            x.add_mul_gaussian_rational_prec_assign_ref_ref(&y, &z, prec_re, prec_im);
        println!(
            "x := {x_old}; x.add_mul_gaussian_rational_prec_assign_ref_ref(&{y}, &{z}, \
{prec_re}, {prec_im}) = ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_prec_assign_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, prec_re, prec_im) in complex_float_pair_gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) =
            x.add_mul_gaussian_rational_prec_assign_ref_ref(&y, &z, prec_re, prec_im);
        println!(
            "x := {:#x}; x.add_mul_gaussian_rational_prec_assign_ref_ref(&{:#x}, &{z}, \
{prec_re}, {prec_im}) = ({o_re:?}, {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_add_mul_gaussian_rational_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.add_mul_gaussian_rational_prec(ComplexFloat, GaussianRational, u64, u64)",
        BenchmarkType::EvaluationStrategy,
        complex_float_pair_gaussian_rational_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quintuple_1_2_3_complex_float_pair_gaussian_rational_max_complexity_bucketer(
            "x", "y", "z",
        ),
        &mut [
            (
                "ComplexFloat.add_mul_gaussian_rational_prec(\
                ComplexFloat, GaussianRational, u64, u64)",
                &mut |(x, y, z, prec_re, prec_im)| {
                    no_out!(x.add_mul_gaussian_rational_prec(y, z, prec_re, prec_im));
                },
            ),
            (
                "ComplexFloat.add_mul_gaussian_rational_prec_val_val_ref(\
                ComplexFloat, &GaussianRational, u64, u64)",
                &mut |(x, y, z, prec_re, prec_im)| {
                    no_out!(x.add_mul_gaussian_rational_prec_val_val_ref(y, &z, prec_re, prec_im));
                },
            ),
            (
                "ComplexFloat.add_mul_gaussian_rational_prec_val_ref_val(\
                &ComplexFloat, GaussianRational, u64, u64)",
                &mut |(x, y, z, prec_re, prec_im)| {
                    no_out!(x.add_mul_gaussian_rational_prec_val_ref_val(&y, z, prec_re, prec_im));
                },
            ),
            (
                "ComplexFloat.add_mul_gaussian_rational_prec_val_ref_ref(\
                &ComplexFloat, &GaussianRational, u64, u64)",
                &mut |(x, y, z, prec_re, prec_im)| {
                    no_out!(x.add_mul_gaussian_rational_prec_val_ref_ref(&y, &z, prec_re, prec_im));
                },
            ),
            (
                "(&ComplexFloat).add_mul_gaussian_rational_prec_ref_val_val(\
                ComplexFloat, GaussianRational, u64, u64)",
                &mut |(x, y, z, prec_re, prec_im)| {
                    no_out!(x.add_mul_gaussian_rational_prec_ref_val_val(y, z, prec_re, prec_im));
                },
            ),
            (
                "(&ComplexFloat).add_mul_gaussian_rational_prec_ref_val_ref(\
                ComplexFloat, &GaussianRational, u64, u64)",
                &mut |(x, y, z, prec_re, prec_im)| {
                    no_out!(x.add_mul_gaussian_rational_prec_ref_val_ref(y, &z, prec_re, prec_im));
                },
            ),
            (
                "(&ComplexFloat).add_mul_gaussian_rational_prec_ref_ref_val(\
                &ComplexFloat, GaussianRational, u64, u64)",
                &mut |(x, y, z, prec_re, prec_im)| {
                    no_out!(x.add_mul_gaussian_rational_prec_ref_ref_val(&y, z, prec_re, prec_im));
                },
            ),
            (
                "(&ComplexFloat).add_mul_gaussian_rational_prec_ref_ref_ref(\
                &ComplexFloat, &GaussianRational, u64, u64)",
                &mut |(x, y, z, prec_re, prec_im)| {
                    no_out!(x.add_mul_gaussian_rational_prec_ref_ref_ref(&y, &z, prec_re, prec_im));
                },
            ),
        ],
    );
}

fn benchmark_complex_float_add_mul_gaussian_rational_prec_assign_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.add_mul_gaussian_rational_prec_assign(\
        ComplexFloat, GaussianRational, u64, u64)",
        BenchmarkType::EvaluationStrategy,
        complex_float_pair_gaussian_rational_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quintuple_1_2_3_complex_float_pair_gaussian_rational_max_complexity_bucketer(
            "x", "y", "z",
        ),
        &mut [
            (
                "ComplexFloat.add_mul_gaussian_rational_prec_assign(\
                ComplexFloat, GaussianRational, u64, u64)",
                &mut |(mut x, y, z, prec_re, prec_im)| {
                    no_out!(x.add_mul_gaussian_rational_prec_assign(y, z, prec_re, prec_im));
                },
            ),
            (
                "ComplexFloat.add_mul_gaussian_rational_prec_assign_val_ref(\
                ComplexFloat, &GaussianRational, u64, u64)",
                &mut |(mut x, y, z, prec_re, prec_im)| {
                    no_out!(
                        x.add_mul_gaussian_rational_prec_assign_val_ref(y, &z, prec_re, prec_im)
                    );
                },
            ),
            (
                "ComplexFloat.add_mul_gaussian_rational_prec_assign_ref_val(\
                &ComplexFloat, GaussianRational, u64, u64)",
                &mut |(mut x, y, z, prec_re, prec_im)| {
                    no_out!(
                        x.add_mul_gaussian_rational_prec_assign_ref_val(&y, z, prec_re, prec_im)
                    );
                },
            ),
            (
                "ComplexFloat.add_mul_gaussian_rational_prec_assign_ref_ref(\
                &ComplexFloat, &GaussianRational, u64, u64)",
                &mut |(mut x, y, z, prec_re, prec_im)| {
                    no_out!(
                        x.add_mul_gaussian_rational_prec_assign_ref_ref(&y, &z, prec_re, prec_im)
                    );
                },
            ),
        ],
    );
}

fn demo_complex_float_add_mul_gaussian_rational_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, rm_re, rm_im) in complex_float_pair_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        let (w, o_re, o_im) = x.add_mul_gaussian_rational_round(y, z, rm_re, rm_im);
        println!(
            "({x_old}).add_mul_gaussian_rational_round({y_old}, {z_old}, {rm_re}, \
{rm_im}) = ({w}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, rm_re, rm_im) in complex_float_pair_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        let (w, o_re, o_im) = x.add_mul_gaussian_rational_round(y, z, rm_re, rm_im);
        println!(
            "({:#x}).add_mul_gaussian_rational_round({:#x}, {z_old}, {rm_re}, {rm_im}) \
= ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&w)
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_round_val_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, rm_re, rm_im) in complex_float_pair_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (w, o_re, o_im) = x.add_mul_gaussian_rational_round_val_val_ref(y, &z, rm_re, rm_im);
        println!(
            "({x_old}).add_mul_gaussian_rational_round_val_val_ref({y_old}, &{z}, \
{rm_re}, {rm_im}) = ({w}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_round_val_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, rm_re, rm_im) in complex_float_pair_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (w, o_re, o_im) = x.add_mul_gaussian_rational_round_val_val_ref(y, &z, rm_re, rm_im);
        println!(
            "({:#x}).add_mul_gaussian_rational_round_val_val_ref({:#x}, &{z}, {rm_re}, \
{rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&w)
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_round_val_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, rm_re, rm_im) in complex_float_pair_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        let (w, o_re, o_im) = x.add_mul_gaussian_rational_round_val_ref_val(&y, z, rm_re, rm_im);
        println!(
            "({x_old}).add_mul_gaussian_rational_round_val_ref_val(&{y}, {z_old}, \
{rm_re}, {rm_im}) = ({w}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_round_val_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, rm_re, rm_im) in complex_float_pair_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        let (w, o_re, o_im) = x.add_mul_gaussian_rational_round_val_ref_val(&y, z, rm_re, rm_im);
        println!(
            "({:#x}).add_mul_gaussian_rational_round_val_ref_val(&{:#x}, {z_old}, \
{rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&w)
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_round_val_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, rm_re, rm_im) in complex_float_pair_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (w, o_re, o_im) = x.add_mul_gaussian_rational_round_val_ref_ref(&y, &z, rm_re, rm_im);
        println!(
            "({x_old}).add_mul_gaussian_rational_round_val_ref_ref(&{y}, &{z}, {rm_re}, \
{rm_im}) = ({w}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_round_val_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, rm_re, rm_im) in complex_float_pair_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (w, o_re, o_im) = x.add_mul_gaussian_rational_round_val_ref_ref(&y, &z, rm_re, rm_im);
        println!(
            "({:#x}).add_mul_gaussian_rational_round_val_ref_ref(&{:#x}, &{z}, {rm_re}, \
{rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&w)
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_round_ref_val_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, rm_re, rm_im) in complex_float_pair_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        let z_old = z.clone();
        let (w, o_re, o_im) = x.add_mul_gaussian_rational_round_ref_val_val(y, z, rm_re, rm_im);
        println!(
            "(&{x}).add_mul_gaussian_rational_round_ref_val_val({y_old}, {z_old}, \
{rm_re}, {rm_im}) = ({w}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_round_ref_val_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, rm_re, rm_im) in complex_float_pair_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        let z_old = z.clone();
        let (w, o_re, o_im) = x.add_mul_gaussian_rational_round_ref_val_val(y, z, rm_re, rm_im);
        println!(
            "(&{:#x}).add_mul_gaussian_rational_round_ref_val_val({:#x}, {z_old}, \
{rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&w)
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_round_ref_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, rm_re, rm_im) in complex_float_pair_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        let (w, o_re, o_im) = x.add_mul_gaussian_rational_round_ref_val_ref(y, &z, rm_re, rm_im);
        println!(
            "(&{x}).add_mul_gaussian_rational_round_ref_val_ref({y_old}, &{z}, {rm_re}, \
{rm_im}) = ({w}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_round_ref_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, rm_re, rm_im) in complex_float_pair_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        let (w, o_re, o_im) = x.add_mul_gaussian_rational_round_ref_val_ref(y, &z, rm_re, rm_im);
        println!(
            "(&{:#x}).add_mul_gaussian_rational_round_ref_val_ref({:#x}, &{z}, {rm_re}, \
{rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&w)
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_round_ref_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, rm_re, rm_im) in complex_float_pair_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let z_old = z.clone();
        let (w, o_re, o_im) = x.add_mul_gaussian_rational_round_ref_ref_val(&y, z, rm_re, rm_im);
        println!(
            "(&{x}).add_mul_gaussian_rational_round_ref_ref_val(&{y}, {z_old}, {rm_re}, \
{rm_im}) = ({w}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_round_ref_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, rm_re, rm_im) in complex_float_pair_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let z_old = z.clone();
        let (w, o_re, o_im) = x.add_mul_gaussian_rational_round_ref_ref_val(&y, z, rm_re, rm_im);
        println!(
            "(&{:#x}).add_mul_gaussian_rational_round_ref_ref_val(&{:#x}, {z_old}, \
{rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&w)
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_round_ref_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, rm_re, rm_im) in complex_float_pair_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let (w, o_re, o_im) = x.add_mul_gaussian_rational_round_ref_ref_ref(&y, &z, rm_re, rm_im);
        println!(
            "(&{x}).add_mul_gaussian_rational_round_ref_ref_ref(&{y}, &{z}, {rm_re}, \
{rm_im}) = ({w}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_round_ref_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, rm_re, rm_im) in complex_float_pair_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let (w, o_re, o_im) = x.add_mul_gaussian_rational_round_ref_ref_ref(&y, &z, rm_re, rm_im);
        println!(
            "(&{:#x}).add_mul_gaussian_rational_round_ref_ref_ref(&{:#x}, &{z}, \
{rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&w)
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_round_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, rm_re, rm_im) in complex_float_pair_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        let (o_re, o_im) = x.add_mul_gaussian_rational_round_assign(y, z, rm_re, rm_im);
        println!(
            "x := {x_old}; x.add_mul_gaussian_rational_round_assign({y_old}, {z_old}, \
{rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_round_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, rm_re, rm_im) in complex_float_pair_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        let (o_re, o_im) = x.add_mul_gaussian_rational_round_assign(y, z, rm_re, rm_im);
        println!(
            "x := {:#x}; x.add_mul_gaussian_rational_round_assign({:#x}, {z_old}, \
{rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_round_assign_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, rm_re, rm_im) in complex_float_pair_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (o_re, o_im) = x.add_mul_gaussian_rational_round_assign_val_ref(y, &z, rm_re, rm_im);
        println!(
            "x := {x_old}; x.add_mul_gaussian_rational_round_assign_val_ref({y_old}, \
&{z}, {rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_round_assign_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, rm_re, rm_im) in complex_float_pair_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (o_re, o_im) = x.add_mul_gaussian_rational_round_assign_val_ref(y, &z, rm_re, rm_im);
        println!(
            "x := {:#x}; x.add_mul_gaussian_rational_round_assign_val_ref({:#x}, &{z}, \
{rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_round_assign_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, rm_re, rm_im) in complex_float_pair_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        let (o_re, o_im) = x.add_mul_gaussian_rational_round_assign_ref_val(&y, z, rm_re, rm_im);
        println!(
            "x := {x_old}; x.add_mul_gaussian_rational_round_assign_ref_val(&{y}, \
{z_old}, {rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_round_assign_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, rm_re, rm_im) in complex_float_pair_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        let (o_re, o_im) = x.add_mul_gaussian_rational_round_assign_ref_val(&y, z, rm_re, rm_im);
        println!(
            "x := {:#x}; x.add_mul_gaussian_rational_round_assign_ref_val(&{:#x}, \
{z_old}, {rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&x)
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_round_assign_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, rm_re, rm_im) in complex_float_pair_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.add_mul_gaussian_rational_round_assign_ref_ref(&y, &z, rm_re, rm_im);
        println!(
            "x := {x_old}; x.add_mul_gaussian_rational_round_assign_ref_ref(&{y}, &{z}, \
{rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_add_mul_gaussian_rational_round_assign_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, rm_re, rm_im) in complex_float_pair_gaussian_rational_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.add_mul_gaussian_rational_round_assign_ref_ref(&y, &z, rm_re, rm_im);
        println!(
            "x := {:#x}; x.add_mul_gaussian_rational_round_assign_ref_ref(&{:#x}, &{z}, \
{rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_add_mul_gaussian_rational_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.add_mul_gaussian_rational_round(\
        ComplexFloat, GaussianRational, RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_pair_gaussian_rational_rms_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quintuple_1_2_3_complex_float_pair_gaussian_rational_max_complexity_bucketer(
            "x", "y", "z",
        ),
        &mut [
            (
                "ComplexFloat.add_mul_gaussian_rational_round(\
                ComplexFloat, GaussianRational, RoundingMode, RoundingMode)",
                &mut |(x, y, z, rm_re, rm_im)| {
                    no_out!(x.add_mul_gaussian_rational_round(y, z, rm_re, rm_im));
                },
            ),
            (
                "ComplexFloat.add_mul_gaussian_rational_round_val_val_ref(\
                ComplexFloat, &GaussianRational, RoundingMode, RoundingMode)",
                &mut |(x, y, z, rm_re, rm_im)| {
                    no_out!(x.add_mul_gaussian_rational_round_val_val_ref(y, &z, rm_re, rm_im));
                },
            ),
            (
                "ComplexFloat.add_mul_gaussian_rational_round_val_ref_val(\
                &ComplexFloat, GaussianRational, RoundingMode, RoundingMode)",
                &mut |(x, y, z, rm_re, rm_im)| {
                    no_out!(x.add_mul_gaussian_rational_round_val_ref_val(&y, z, rm_re, rm_im));
                },
            ),
            (
                "ComplexFloat.add_mul_gaussian_rational_round_val_ref_ref(\
                &ComplexFloat, &GaussianRational, RoundingMode, RoundingMode)",
                &mut |(x, y, z, rm_re, rm_im)| {
                    no_out!(x.add_mul_gaussian_rational_round_val_ref_ref(&y, &z, rm_re, rm_im));
                },
            ),
            (
                "(&ComplexFloat).add_mul_gaussian_rational_round_ref_val_val(\
                ComplexFloat, GaussianRational, RoundingMode, RoundingMode)",
                &mut |(x, y, z, rm_re, rm_im)| {
                    no_out!(x.add_mul_gaussian_rational_round_ref_val_val(y, z, rm_re, rm_im));
                },
            ),
            (
                "(&ComplexFloat).add_mul_gaussian_rational_round_ref_val_ref(\
                ComplexFloat, &GaussianRational, RoundingMode, RoundingMode)",
                &mut |(x, y, z, rm_re, rm_im)| {
                    no_out!(x.add_mul_gaussian_rational_round_ref_val_ref(y, &z, rm_re, rm_im));
                },
            ),
            (
                "(&ComplexFloat).add_mul_gaussian_rational_round_ref_ref_val(\
                &ComplexFloat, GaussianRational, RoundingMode, RoundingMode)",
                &mut |(x, y, z, rm_re, rm_im)| {
                    no_out!(x.add_mul_gaussian_rational_round_ref_ref_val(&y, z, rm_re, rm_im));
                },
            ),
            (
                "(&ComplexFloat).add_mul_gaussian_rational_round_ref_ref_ref(\
                &ComplexFloat, &GaussianRational, RoundingMode, RoundingMode)",
                &mut |(x, y, z, rm_re, rm_im)| {
                    no_out!(x.add_mul_gaussian_rational_round_ref_ref_ref(&y, &z, rm_re, rm_im));
                },
            ),
        ],
    );
}

fn benchmark_complex_float_add_mul_gaussian_rational_round_assign_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.add_mul_gaussian_rational_round_assign(\
        ComplexFloat, GaussianRational, RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_pair_gaussian_rational_rms_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quintuple_1_2_3_complex_float_pair_gaussian_rational_max_complexity_bucketer(
            "x", "y", "z",
        ),
        &mut [
            (
                "ComplexFloat.add_mul_gaussian_rational_round_assign(\
                ComplexFloat, GaussianRational, RoundingMode, RoundingMode)",
                &mut |(mut x, y, z, rm_re, rm_im)| {
                    no_out!(x.add_mul_gaussian_rational_round_assign(y, z, rm_re, rm_im));
                },
            ),
            (
                "ComplexFloat.add_mul_gaussian_rational_round_assign_val_ref(\
                ComplexFloat, &GaussianRational, RoundingMode, RoundingMode)",
                &mut |(mut x, y, z, rm_re, rm_im)| {
                    no_out!(x.add_mul_gaussian_rational_round_assign_val_ref(y, &z, rm_re, rm_im));
                },
            ),
            (
                "ComplexFloat.add_mul_gaussian_rational_round_assign_ref_val(\
                &ComplexFloat, GaussianRational, RoundingMode, RoundingMode)",
                &mut |(mut x, y, z, rm_re, rm_im)| {
                    no_out!(x.add_mul_gaussian_rational_round_assign_ref_val(&y, z, rm_re, rm_im));
                },
            ),
            (
                "ComplexFloat.add_mul_gaussian_rational_round_assign_ref_ref(\
                &ComplexFloat, &GaussianRational, RoundingMode, RoundingMode)",
                &mut |(mut x, y, z, rm_re, rm_im)| {
                    no_out!(x.add_mul_gaussian_rational_round_assign_ref_ref(&y, &z, rm_re, rm_im));
                },
            ),
        ],
    );
}
