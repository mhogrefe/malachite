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
use malachite_float::BigExponentFloat;
use malachite_float::test_util::bench::bucketers::*;
use malachite_float::test_util::generators::*;
use malachite_q::test_util::bench::bucketers::*;
use malachite_q::test_util::generators::rational_rational_unsigned_triple_gen_var_2;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_big_exponent_float_hypot_rational_prec_round);
    register_demo!(
        runner,
        demo_big_exponent_float_hypot_rational_prec_round_debug
    );
    register_demo!(
        runner,
        demo_big_exponent_float_hypot_rational_prec_round_val_ref
    );
    register_demo!(
        runner,
        demo_big_exponent_float_hypot_rational_prec_round_val_ref_debug
    );
    register_demo!(
        runner,
        demo_big_exponent_float_hypot_rational_prec_round_ref_val
    );
    register_demo!(
        runner,
        demo_big_exponent_float_hypot_rational_prec_round_ref_val_debug
    );
    register_demo!(
        runner,
        demo_big_exponent_float_hypot_rational_prec_round_ref_ref
    );
    register_demo!(
        runner,
        demo_big_exponent_float_hypot_rational_prec_round_ref_ref_debug
    );
    register_demo!(runner, demo_big_exponent_float_hypot_rational_prec);
    register_demo!(runner, demo_big_exponent_float_hypot_rational_prec_debug);
    register_demo!(runner, demo_big_exponent_float_hypot_rational_prec_val_ref);
    register_demo!(
        runner,
        demo_big_exponent_float_hypot_rational_prec_val_ref_debug
    );
    register_demo!(runner, demo_big_exponent_float_hypot_rational_prec_ref_val);
    register_demo!(
        runner,
        demo_big_exponent_float_hypot_rational_prec_ref_val_debug
    );
    register_demo!(runner, demo_big_exponent_float_hypot_rational_prec_ref_ref);
    register_demo!(
        runner,
        demo_big_exponent_float_hypot_rational_prec_ref_ref_debug
    );
    register_demo!(
        runner,
        demo_big_exponent_float_hypot_big_exponent_float_rational_prec_round
    );
    register_demo!(
        runner,
        demo_big_exponent_float_hypot_big_exponent_float_rational_prec_round_debug
    );
    register_demo!(
        runner,
        demo_big_exponent_float_hypot_big_exponent_float_rational_prec_round_val_ref
    );
    register_demo!(
        runner,
        demo_big_exponent_float_hypot_big_exponent_float_rational_prec_round_val_ref_debug
    );
    register_demo!(
        runner,
        demo_big_exponent_float_hypot_big_exponent_float_rational_prec_round_ref_val
    );
    register_demo!(
        runner,
        demo_big_exponent_float_hypot_big_exponent_float_rational_prec_round_ref_val_debug
    );
    register_demo!(
        runner,
        demo_big_exponent_float_hypot_big_exponent_float_rational_prec_round_ref_ref
    );
    register_demo!(
        runner,
        demo_big_exponent_float_hypot_big_exponent_float_rational_prec_round_ref_ref_debug
    );
    register_demo!(
        runner,
        demo_big_exponent_float_hypot_big_exponent_float_rational_prec_round_assign
    );
    register_demo!(
        runner,
        demo_big_exponent_float_hypot_big_exponent_float_rational_prec_round_assign_debug
    );
    register_demo!(
        runner,
        demo_big_exponent_float_hypot_big_exponent_float_rational_prec_round_assign_ref
    );
    register_demo!(
        runner,
        demo_big_exponent_float_hypot_big_exponent_float_rational_prec_round_assign_ref_debug
    );
    register_demo!(
        runner,
        demo_big_exponent_float_hypot_big_exponent_float_rational_prec
    );
    register_demo!(
        runner,
        demo_big_exponent_float_hypot_big_exponent_float_rational_prec_debug
    );
    register_demo!(
        runner,
        demo_big_exponent_float_hypot_big_exponent_float_rational_prec_val_ref
    );
    register_demo!(
        runner,
        demo_big_exponent_float_hypot_big_exponent_float_rational_prec_val_ref_debug
    );
    register_demo!(
        runner,
        demo_big_exponent_float_hypot_big_exponent_float_rational_prec_ref_val
    );
    register_demo!(
        runner,
        demo_big_exponent_float_hypot_big_exponent_float_rational_prec_ref_val_debug
    );
    register_demo!(
        runner,
        demo_big_exponent_float_hypot_big_exponent_float_rational_prec_ref_ref
    );
    register_demo!(
        runner,
        demo_big_exponent_float_hypot_big_exponent_float_rational_prec_ref_ref_debug
    );
    register_demo!(
        runner,
        demo_big_exponent_float_hypot_big_exponent_float_rational_prec_assign
    );
    register_demo!(
        runner,
        demo_big_exponent_float_hypot_big_exponent_float_rational_prec_assign_debug
    );
    register_demo!(
        runner,
        demo_big_exponent_float_hypot_big_exponent_float_rational_prec_assign_ref
    );
    register_demo!(
        runner,
        demo_big_exponent_float_hypot_big_exponent_float_rational_prec_assign_ref_debug
    );
    register_bench!(
        runner,
        benchmark_big_exponent_float_hypot_rational_prec_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_big_exponent_float_hypot_big_exponent_float_rational_prec_round_evaluation_strategy
    );
}

fn demo_big_exponent_float_hypot_rational_prec_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, rm) in rational_rational_unsigned_rounding_mode_quadruple_gen_var_6()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = BigExponentFloat::hypot_rational_prec_round(x.clone(), y.clone(), prec, rm);
        println!("hypot_rational_prec_round({x}, {y}, {prec}, {rm}) = ({h}, {o:?})");
    }
}

fn demo_big_exponent_float_hypot_rational_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, rm) in rational_rational_unsigned_rounding_mode_quadruple_gen_var_6()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = BigExponentFloat::hypot_rational_prec_round(x.clone(), y.clone(), prec, rm);
        println!("hypot_rational_prec_round({x}, {y}, {prec}, {rm}) = ({h:#x}, {o:?})");
    }
}

fn demo_big_exponent_float_hypot_rational_prec_round_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, rm) in rational_rational_unsigned_rounding_mode_quadruple_gen_var_6()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = BigExponentFloat::hypot_rational_prec_round_val_ref(x.clone(), &y, prec, rm);
        println!("hypot_rational_prec_round_val_ref({x}, {y}, {prec}, {rm}) = ({h}, {o:?})");
    }
}

fn demo_big_exponent_float_hypot_rational_prec_round_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, rm) in rational_rational_unsigned_rounding_mode_quadruple_gen_var_6()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = BigExponentFloat::hypot_rational_prec_round_val_ref(x.clone(), &y, prec, rm);
        println!("hypot_rational_prec_round_val_ref({x}, {y}, {prec}, {rm}) = ({h:#x}, {o:?})");
    }
}

fn demo_big_exponent_float_hypot_rational_prec_round_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, rm) in rational_rational_unsigned_rounding_mode_quadruple_gen_var_6()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = BigExponentFloat::hypot_rational_prec_round_ref_val(&x, y.clone(), prec, rm);
        println!("hypot_rational_prec_round_ref_val({x}, {y}, {prec}, {rm}) = ({h}, {o:?})");
    }
}

fn demo_big_exponent_float_hypot_rational_prec_round_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, rm) in rational_rational_unsigned_rounding_mode_quadruple_gen_var_6()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = BigExponentFloat::hypot_rational_prec_round_ref_val(&x, y.clone(), prec, rm);
        println!("hypot_rational_prec_round_ref_val({x}, {y}, {prec}, {rm}) = ({h:#x}, {o:?})");
    }
}

fn demo_big_exponent_float_hypot_rational_prec_round_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, rm) in rational_rational_unsigned_rounding_mode_quadruple_gen_var_6()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = BigExponentFloat::hypot_rational_prec_round_ref_ref(&x, &y, prec, rm);
        println!("hypot_rational_prec_round_ref_ref({x}, {y}, {prec}, {rm}) = ({h}, {o:?})");
    }
}

fn demo_big_exponent_float_hypot_rational_prec_round_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, rm) in rational_rational_unsigned_rounding_mode_quadruple_gen_var_6()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = BigExponentFloat::hypot_rational_prec_round_ref_ref(&x, &y, prec, rm);
        println!("hypot_rational_prec_round_ref_ref({x}, {y}, {prec}, {rm}) = ({h:#x}, {o:?})");
    }
}

fn demo_big_exponent_float_hypot_rational_prec(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec) in rational_rational_unsigned_triple_gen_var_2::<u64>()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = BigExponentFloat::hypot_rational_prec(x.clone(), y.clone(), prec);
        println!("hypot_rational_prec({x}, {y}, {prec}) = ({h}, {o:?})");
    }
}

fn demo_big_exponent_float_hypot_rational_prec_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec) in rational_rational_unsigned_triple_gen_var_2::<u64>()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = BigExponentFloat::hypot_rational_prec(x.clone(), y.clone(), prec);
        println!("hypot_rational_prec({x}, {y}, {prec}) = ({h:#x}, {o:?})");
    }
}

fn demo_big_exponent_float_hypot_rational_prec_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec) in rational_rational_unsigned_triple_gen_var_2::<u64>()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = BigExponentFloat::hypot_rational_prec_val_ref(x.clone(), &y, prec);
        println!("hypot_rational_prec_val_ref({x}, {y}, {prec}) = ({h}, {o:?})");
    }
}

fn demo_big_exponent_float_hypot_rational_prec_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec) in rational_rational_unsigned_triple_gen_var_2::<u64>()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = BigExponentFloat::hypot_rational_prec_val_ref(x.clone(), &y, prec);
        println!("hypot_rational_prec_val_ref({x}, {y}, {prec}) = ({h:#x}, {o:?})");
    }
}

fn demo_big_exponent_float_hypot_rational_prec_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec) in rational_rational_unsigned_triple_gen_var_2::<u64>()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = BigExponentFloat::hypot_rational_prec_ref_val(&x, y.clone(), prec);
        println!("hypot_rational_prec_ref_val({x}, {y}, {prec}) = ({h}, {o:?})");
    }
}

fn demo_big_exponent_float_hypot_rational_prec_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec) in rational_rational_unsigned_triple_gen_var_2::<u64>()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = BigExponentFloat::hypot_rational_prec_ref_val(&x, y.clone(), prec);
        println!("hypot_rational_prec_ref_val({x}, {y}, {prec}) = ({h:#x}, {o:?})");
    }
}

fn demo_big_exponent_float_hypot_rational_prec_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec) in rational_rational_unsigned_triple_gen_var_2::<u64>()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = BigExponentFloat::hypot_rational_prec_ref_ref(&x, &y, prec);
        println!("hypot_rational_prec_ref_ref({x}, {y}, {prec}) = ({h}, {o:?})");
    }
}

fn demo_big_exponent_float_hypot_rational_prec_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec) in rational_rational_unsigned_triple_gen_var_2::<u64>()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = BigExponentFloat::hypot_rational_prec_ref_ref(&x, &y, prec);
        println!("hypot_rational_prec_ref_ref({x}, {y}, {prec}) = ({h:#x}, {o:?})");
    }
}

fn demo_big_exponent_float_hypot_big_exponent_float_rational_prec_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec, rm) in
        big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_23()
            .get(gm, config)
            .take(limit)
    {
        let (h, o) = x
            .clone()
            .hypot_big_exponent_float_rational_prec_round(q.clone(), prec, rm);
        println!(
            "({x}).hypot_big_exponent_float_rational_prec_round({q}, {prec}, {rm}) = ({h}, {o:?})"
        );
    }
}

fn demo_big_exponent_float_hypot_big_exponent_float_rational_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec, rm) in
        big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_23()
            .get(gm, config)
            .take(limit)
    {
        let (h, o) = x
            .clone()
            .hypot_big_exponent_float_rational_prec_round(q.clone(), prec, rm);
        println!(
            "({x:#x}).hypot_big_exponent_float_rational_prec_round({q}, {prec}, {rm}) = ({h:#x}, \
            {o:?})"
        );
    }
}

fn demo_big_exponent_float_hypot_big_exponent_float_rational_prec_round_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec, rm) in
        big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_23()
            .get(gm, config)
            .take(limit)
    {
        let (h, o) = x
            .clone()
            .hypot_big_exponent_float_rational_prec_round_val_ref(&q, prec, rm);
        println!(
            "({x}).hypot_big_exponent_float_rational_prec_round_val_ref({q}, {prec}, \
            {rm}) = ({h}, {o:?})"
        );
    }
}

fn demo_big_exponent_float_hypot_big_exponent_float_rational_prec_round_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec, rm) in
        big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_23()
            .get(gm, config)
            .take(limit)
    {
        let (h, o) = x
            .clone()
            .hypot_big_exponent_float_rational_prec_round_val_ref(&q, prec, rm);
        println!(
            "({x:#x}).hypot_big_exponent_float_rational_prec_round_val_ref({q}, {prec}, \
            {rm}) = ({h:#x}, {o:?})"
        );
    }
}

fn demo_big_exponent_float_hypot_big_exponent_float_rational_prec_round_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec, rm) in
        big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_23()
            .get(gm, config)
            .take(limit)
    {
        let (h, o) = x.hypot_big_exponent_float_rational_prec_round_ref_val(q.clone(), prec, rm);
        println!(
            "({x}).hypot_big_exponent_float_rational_prec_round_ref_val({q}, {prec}, \
            {rm}) = ({h}, {o:?})"
        );
    }
}

fn demo_big_exponent_float_hypot_big_exponent_float_rational_prec_round_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec, rm) in
        big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_23()
            .get(gm, config)
            .take(limit)
    {
        let (h, o) = x.hypot_big_exponent_float_rational_prec_round_ref_val(q.clone(), prec, rm);
        println!(
            "({x:#x}).hypot_big_exponent_float_rational_prec_round_ref_val({q}, {prec}, \
            {rm}) = ({h:#x}, {o:?})"
        );
    }
}

fn demo_big_exponent_float_hypot_big_exponent_float_rational_prec_round_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec, rm) in
        big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_23()
            .get(gm, config)
            .take(limit)
    {
        let (h, o) = x.hypot_big_exponent_float_rational_prec_round_ref_ref(&q, prec, rm);
        println!(
            "({x}).hypot_big_exponent_float_rational_prec_round_ref_ref({q}, {prec}, \
            {rm}) = ({h}, {o:?})"
        );
    }
}

fn demo_big_exponent_float_hypot_big_exponent_float_rational_prec_round_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec, rm) in
        big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_23()
            .get(gm, config)
            .take(limit)
    {
        let (h, o) = x.hypot_big_exponent_float_rational_prec_round_ref_ref(&q, prec, rm);
        println!(
            "({x:#x}).hypot_big_exponent_float_rational_prec_round_ref_ref({q}, {prec}, \
            {rm}) = ({h:#x}, {o:?})"
        );
    }
}

fn demo_big_exponent_float_hypot_big_exponent_float_rational_prec_round_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec, rm) in
        big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_23()
            .get(gm, config)
            .take(limit)
    {
        let mut y = x.clone();
        let o = y.hypot_big_exponent_float_rational_prec_round_assign(q.clone(), prec, rm);
        println!(
            "x := {x}; x.hypot_big_exponent_float_rational_prec_round_assign({q}, {prec}, \
            {rm}) = {o:?}; x = {y}"
        );
    }
}

fn demo_big_exponent_float_hypot_big_exponent_float_rational_prec_round_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec, rm) in
        big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_23()
            .get(gm, config)
            .take(limit)
    {
        let mut y = x.clone();
        let o = y.hypot_big_exponent_float_rational_prec_round_assign(q.clone(), prec, rm);
        println!(
            "x := {x:#x}; x.hypot_big_exponent_float_rational_prec_round_assign({q}, {prec}, \
            {rm}) = {o:?}; x = {y:#x}"
        );
    }
}

fn demo_big_exponent_float_hypot_big_exponent_float_rational_prec_round_assign_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec, rm) in
        big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_23()
            .get(gm, config)
            .take(limit)
    {
        let mut y = x.clone();
        let o = y.hypot_big_exponent_float_rational_prec_round_assign_ref(&q, prec, rm);
        println!(
            "x := {x}; x.hypot_big_exponent_float_rational_prec_round_assign_ref({q}, {prec}, \
            {rm}) = {o:?}; x = {y}"
        );
    }
}

fn demo_big_exponent_float_hypot_big_exponent_float_rational_prec_round_assign_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec, rm) in
        big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_23()
            .get(gm, config)
            .take(limit)
    {
        let mut y = x.clone();
        let o = y.hypot_big_exponent_float_rational_prec_round_assign_ref(&q, prec, rm);
        println!(
            "x := {x:#x}; x.hypot_big_exponent_float_rational_prec_round_assign_ref({q}, {prec}, \
            {rm}) = {o:?}; x = {y:#x}"
        );
    }
}

fn demo_big_exponent_float_hypot_big_exponent_float_rational_prec(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec) in big_exponent_float_rational_unsigned_triple_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = x
            .clone()
            .hypot_big_exponent_float_rational_prec(q.clone(), prec);
        println!("({x}).hypot_big_exponent_float_rational_prec({q}, {prec}) = ({h}, {o:?})");
    }
}

fn demo_big_exponent_float_hypot_big_exponent_float_rational_prec_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec) in big_exponent_float_rational_unsigned_triple_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = x
            .clone()
            .hypot_big_exponent_float_rational_prec(q.clone(), prec);
        println!("({x:#x}).hypot_big_exponent_float_rational_prec({q}, {prec}) = ({h:#x}, {o:?})");
    }
}

fn demo_big_exponent_float_hypot_big_exponent_float_rational_prec_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec) in big_exponent_float_rational_unsigned_triple_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = x
            .clone()
            .hypot_big_exponent_float_rational_prec_val_ref(&q, prec);
        println!(
            "({x}).hypot_big_exponent_float_rational_prec_val_ref({q}, {prec}) = ({h}, {o:?})"
        );
    }
}

fn demo_big_exponent_float_hypot_big_exponent_float_rational_prec_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec) in big_exponent_float_rational_unsigned_triple_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = x
            .clone()
            .hypot_big_exponent_float_rational_prec_val_ref(&q, prec);
        println!(
            "({x:#x}).hypot_big_exponent_float_rational_prec_val_ref({q}, {prec}) = ({h:#x}, {o:?})"
        );
    }
}

fn demo_big_exponent_float_hypot_big_exponent_float_rational_prec_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec) in big_exponent_float_rational_unsigned_triple_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = x.hypot_big_exponent_float_rational_prec_ref_val(q.clone(), prec);
        println!(
            "({x}).hypot_big_exponent_float_rational_prec_ref_val({q}, {prec}) = ({h}, {o:?})"
        );
    }
}

fn demo_big_exponent_float_hypot_big_exponent_float_rational_prec_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec) in big_exponent_float_rational_unsigned_triple_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = x.hypot_big_exponent_float_rational_prec_ref_val(q.clone(), prec);
        println!(
            "({x:#x}).hypot_big_exponent_float_rational_prec_ref_val({q}, {prec}) = ({h:#x}, {o:?})"
        );
    }
}

fn demo_big_exponent_float_hypot_big_exponent_float_rational_prec_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec) in big_exponent_float_rational_unsigned_triple_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = x.hypot_big_exponent_float_rational_prec_ref_ref(&q, prec);
        println!(
            "({x}).hypot_big_exponent_float_rational_prec_ref_ref({q}, {prec}) = ({h}, {o:?})"
        );
    }
}

fn demo_big_exponent_float_hypot_big_exponent_float_rational_prec_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec) in big_exponent_float_rational_unsigned_triple_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = x.hypot_big_exponent_float_rational_prec_ref_ref(&q, prec);
        println!(
            "({x:#x}).hypot_big_exponent_float_rational_prec_ref_ref({q}, {prec}) = ({h:#x}, {o:?})"
        );
    }
}

fn demo_big_exponent_float_hypot_big_exponent_float_rational_prec_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec) in big_exponent_float_rational_unsigned_triple_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let mut y = x.clone();
        let o = y.hypot_big_exponent_float_rational_prec_assign(q.clone(), prec);
        println!(
            "x := {x}; x.hypot_big_exponent_float_rational_prec_assign({q}, \
            {prec}) = {o:?}; x = {y}"
        );
    }
}

fn demo_big_exponent_float_hypot_big_exponent_float_rational_prec_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec) in big_exponent_float_rational_unsigned_triple_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let mut y = x.clone();
        let o = y.hypot_big_exponent_float_rational_prec_assign(q.clone(), prec);
        println!(
            "x := {x:#x}; x.hypot_big_exponent_float_rational_prec_assign({q}, \
            {prec}) = {o:?}; x = {y:#x}"
        );
    }
}

fn demo_big_exponent_float_hypot_big_exponent_float_rational_prec_assign_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec) in big_exponent_float_rational_unsigned_triple_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let mut y = x.clone();
        let o = y.hypot_big_exponent_float_rational_prec_assign_ref(&q, prec);
        println!(
            "x := {x}; x.hypot_big_exponent_float_rational_prec_assign_ref({q}, \
            {prec}) = {o:?}; x = {y}"
        );
    }
}

fn demo_big_exponent_float_hypot_big_exponent_float_rational_prec_assign_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec) in big_exponent_float_rational_unsigned_triple_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let mut y = x.clone();
        let o = y.hypot_big_exponent_float_rational_prec_assign_ref(&q, prec);
        println!(
            "x := {x:#x}; x.hypot_big_exponent_float_rational_prec_assign_ref({q}, \
            {prec}) = {o:?}; x = {y:#x}"
        );
    }
}

fn benchmark_big_exponent_float_hypot_rational_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "BigExponentFloat::hypot_rational_prec_round(Rational, Rational, u64, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        rational_rational_unsigned_rounding_mode_quadruple_gen_var_6().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_2_3_rational_rational_primitive_int_max_bit_bucketer("x", "y", "prec"),
        &mut [
            (
                "BigExponentFloat::hypot_rational_prec_round(Rational, Rational, u64, RoundingMode)",
                &mut |(x, y, prec, rm)| {
                    no_out!(BigExponentFloat::hypot_rational_prec_round(x, y, prec, rm));
                },
            ),
            (
                "BigExponentFloat::hypot_rational_prec_round_val_ref(Rational, &Rational, u64, RoundingMode)",
                &mut |(x, y, prec, rm)| {
                    no_out!(BigExponentFloat::hypot_rational_prec_round_val_ref(
                        x, &y, prec, rm
                    ));
                },
            ),
            (
                "BigExponentFloat::hypot_rational_prec_round_ref_val(&Rational, Rational, u64, RoundingMode)",
                &mut |(x, y, prec, rm)| {
                    no_out!(BigExponentFloat::hypot_rational_prec_round_ref_val(
                        &x, y, prec, rm
                    ));
                },
            ),
            (
                "BigExponentFloat::hypot_rational_prec_round_ref_ref(&Rational, &Rational, u64, RoundingMode)",
                &mut |(x, y, prec, rm)| {
                    no_out!(BigExponentFloat::hypot_rational_prec_round_ref_ref(
                        &x, &y, prec, rm
                    ));
                },
            ),
        ],
    );
}

fn benchmark_big_exponent_float_hypot_big_exponent_float_rational_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "BigExponentFloat.hypot_big_exponent_float_rational_prec_round(Rational, u64, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_23().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_2_3_big_exponent_float_rational_max_complexity_bucketer("x", "q", "prec"),
        &mut [
            (
                "BigExponentFloat.hypot_big_exponent_float_rational_prec_round(Rational, u64, RoundingMode)",
                &mut |(x, q, prec, rm)| {
                    no_out!(x.hypot_big_exponent_float_rational_prec_round(q, prec, rm));
                },
            ),
            (
                "BigExponentFloat.hypot_big_exponent_float_rational_prec_round_val_ref(&Rational, u64, RoundingMode)",
                &mut |(x, q, prec, rm)| {
                    no_out!(x.hypot_big_exponent_float_rational_prec_round_val_ref(&q, prec, rm));
                },
            ),
            (
                "(&BigExponentFloat).hypot_big_exponent_float_rational_prec_round_ref_val(Rational, u64, RoundingMode)",
                &mut |(x, q, prec, rm)| {
                    no_out!(x.hypot_big_exponent_float_rational_prec_round_ref_val(q, prec, rm));
                },
            ),
            (
                "(&BigExponentFloat).hypot_big_exponent_float_rational_prec_round_ref_ref(&Rational, u64, RoundingMode)",
                &mut |(x, q, prec, rm)| {
                    no_out!(x.hypot_big_exponent_float_rational_prec_round_ref_ref(&q, prec, rm));
                },
            ),
        ],
    );
}
