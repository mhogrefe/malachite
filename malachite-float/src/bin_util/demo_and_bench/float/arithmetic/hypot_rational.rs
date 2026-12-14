// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::arithmetic::traits::{Hypot, HypotAssign};
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_float::test_util::bench::bucketers::*;
use malachite_float::test_util::generators::*;
use malachite_float::{ComparableFloat, ComparableFloatRef, Float};
use malachite_q::Rational;
use malachite_q::test_util::bench::bucketers::{
    quadruple_1_2_3_rational_rational_primitive_int_max_bit_bucketer,
    triple_rational_rational_primitive_int_max_bit_bucketer,
};
use malachite_q::test_util::generators::rational_rational_unsigned_triple_gen_var_2;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_float_hypot_rational_prec_round);
    register_demo!(runner, demo_float_hypot_rational_prec_round_debug);
    register_demo!(runner, demo_float_hypot_rational_prec_round_val_ref);
    register_demo!(runner, demo_float_hypot_rational_prec_round_val_ref_debug);
    register_demo!(runner, demo_float_hypot_rational_prec_round_ref_val);
    register_demo!(runner, demo_float_hypot_rational_prec_round_ref_val_debug);
    register_demo!(runner, demo_float_hypot_rational_prec_round_ref_ref);
    register_demo!(runner, demo_float_hypot_rational_prec_round_ref_ref_debug);
    register_demo!(runner, demo_float_hypot_rational_prec);
    register_demo!(runner, demo_float_hypot_rational_prec_debug);
    register_demo!(runner, demo_float_hypot_rational_prec_val_ref);
    register_demo!(runner, demo_float_hypot_rational_prec_val_ref_debug);
    register_demo!(runner, demo_float_hypot_rational_prec_ref_val);
    register_demo!(runner, demo_float_hypot_rational_prec_ref_val_debug);
    register_demo!(runner, demo_float_hypot_rational_prec_ref_ref);
    register_demo!(runner, demo_float_hypot_rational_prec_ref_ref_debug);
    register_demo!(runner, demo_float_hypot_float_rational_prec_round);
    register_demo!(runner, demo_float_hypot_float_rational_prec_round_debug);
    register_demo!(runner, demo_float_hypot_float_rational_prec_round_extreme);
    register_demo!(
        runner,
        demo_float_hypot_float_rational_prec_round_extreme_debug
    );
    register_demo!(runner, demo_float_hypot_float_rational_prec_round_val_ref);
    register_demo!(
        runner,
        demo_float_hypot_float_rational_prec_round_val_ref_debug
    );
    register_demo!(runner, demo_float_hypot_float_rational_prec_round_ref_val);
    register_demo!(
        runner,
        demo_float_hypot_float_rational_prec_round_ref_val_debug
    );
    register_demo!(runner, demo_float_hypot_float_rational_prec_round_ref_ref);
    register_demo!(
        runner,
        demo_float_hypot_float_rational_prec_round_ref_ref_debug
    );
    register_demo!(runner, demo_float_hypot_float_rational_prec_round_assign);
    register_demo!(
        runner,
        demo_float_hypot_float_rational_prec_round_assign_debug
    );
    register_demo!(
        runner,
        demo_float_hypot_float_rational_prec_round_assign_ref
    );
    register_demo!(
        runner,
        demo_float_hypot_float_rational_prec_round_assign_ref_debug
    );
    register_demo!(runner, demo_float_hypot_float_rational_prec);
    register_demo!(runner, demo_float_hypot_float_rational_prec_debug);
    register_demo!(runner, demo_float_hypot_float_rational_prec_extreme);
    register_demo!(runner, demo_float_hypot_float_rational_prec_extreme_debug);
    register_demo!(runner, demo_float_hypot_float_rational_prec_val_ref);
    register_demo!(runner, demo_float_hypot_float_rational_prec_val_ref_debug);
    register_demo!(runner, demo_float_hypot_float_rational_prec_ref_val);
    register_demo!(runner, demo_float_hypot_float_rational_prec_ref_val_debug);
    register_demo!(runner, demo_float_hypot_float_rational_prec_ref_ref);
    register_demo!(runner, demo_float_hypot_float_rational_prec_ref_ref_debug);
    register_demo!(runner, demo_float_hypot_float_rational_prec_assign);
    register_demo!(runner, demo_float_hypot_float_rational_prec_assign_debug);
    register_demo!(runner, demo_float_hypot_float_rational_prec_assign_ref);
    register_demo!(
        runner,
        demo_float_hypot_float_rational_prec_assign_ref_debug
    );
    register_demo!(runner, demo_float_hypot_float_rational_round);
    register_demo!(runner, demo_float_hypot_float_rational_round_debug);
    register_demo!(runner, demo_float_hypot_float_rational_round_val_ref);
    register_demo!(runner, demo_float_hypot_float_rational_round_val_ref_debug);
    register_demo!(runner, demo_float_hypot_float_rational_round_ref_val);
    register_demo!(runner, demo_float_hypot_float_rational_round_ref_val_debug);
    register_demo!(runner, demo_float_hypot_float_rational_round_ref_ref);
    register_demo!(runner, demo_float_hypot_float_rational_round_ref_ref_debug);
    register_demo!(runner, demo_float_hypot_float_rational_round_assign);
    register_demo!(runner, demo_float_hypot_float_rational_round_assign_debug);
    register_demo!(runner, demo_float_hypot_float_rational_round_assign_ref);
    register_demo!(
        runner,
        demo_float_hypot_float_rational_round_assign_ref_debug
    );
    register_demo!(runner, demo_float_hypot_float_rational);
    register_demo!(runner, demo_float_hypot_float_rational_debug);
    register_demo!(runner, demo_float_hypot_float_rational_extreme);
    register_demo!(runner, demo_float_hypot_float_rational_extreme_debug);
    register_demo!(runner, demo_float_hypot_float_rational_val_ref);
    register_demo!(runner, demo_float_hypot_float_rational_val_ref_debug);
    register_demo!(runner, demo_float_hypot_float_rational_ref_val);
    register_demo!(runner, demo_float_hypot_float_rational_ref_val_debug);
    register_demo!(runner, demo_float_hypot_float_rational_ref_ref);
    register_demo!(runner, demo_float_hypot_float_rational_ref_ref_debug);
    register_demo!(runner, demo_float_hypot_float_rational_assign);
    register_demo!(runner, demo_float_hypot_float_rational_assign_debug);
    register_demo!(runner, demo_float_hypot_float_rational_assign_ref);
    register_demo!(runner, demo_float_hypot_float_rational_assign_ref_debug);
    register_bench!(
        runner,
        benchmark_float_hypot_rational_prec_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_float_hypot_rational_prec_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_float_hypot_float_rational_prec_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_float_hypot_float_rational_prec_round_assign_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_float_hypot_float_rational_prec_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_float_hypot_float_rational_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_float_hypot_float_rational_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_float_hypot_float_rational_prec_round_algorithms
    );
}

fn demo_float_hypot_rational_prec_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec, rm) in rational_rational_unsigned_rounding_mode_quadruple_gen_var_6()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = Float::hypot_rational_prec_round(x.clone(), y.clone(), prec, rm);
        println!("hypot_rational_prec_round({x}, {y}, {prec}, {rm}) = ({h}, {o:?})");
    }
}

fn demo_float_hypot_rational_prec_round_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec, rm) in rational_rational_unsigned_rounding_mode_quadruple_gen_var_6()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = Float::hypot_rational_prec_round(x.clone(), y.clone(), prec, rm);
        println!(
            "hypot_rational_prec_round({x}, {y}, {prec}, {rm}) = ({:#x}, {o:?})",
            ComparableFloat(h)
        );
    }
}

fn demo_float_hypot_rational_prec_round_val_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec, rm) in rational_rational_unsigned_rounding_mode_quadruple_gen_var_6()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = Float::hypot_rational_prec_round_val_ref(x.clone(), &y, prec, rm);
        println!("hypot_rational_prec_round_val_ref({x}, {y}, {prec}, {rm}) = ({h}, {o:?})");
    }
}

fn demo_float_hypot_rational_prec_round_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, rm) in rational_rational_unsigned_rounding_mode_quadruple_gen_var_6()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = Float::hypot_rational_prec_round_val_ref(x.clone(), &y, prec, rm);
        println!(
            "hypot_rational_prec_round_val_ref({x}, {y}, {prec}, {rm}) = ({:#x}, {o:?})",
            ComparableFloat(h)
        );
    }
}

fn demo_float_hypot_rational_prec_round_ref_val(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec, rm) in rational_rational_unsigned_rounding_mode_quadruple_gen_var_6()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = Float::hypot_rational_prec_round_ref_val(&x, y.clone(), prec, rm);
        println!("hypot_rational_prec_round_ref_val({x}, {y}, {prec}, {rm}) = ({h}, {o:?})");
    }
}

fn demo_float_hypot_rational_prec_round_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, rm) in rational_rational_unsigned_rounding_mode_quadruple_gen_var_6()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = Float::hypot_rational_prec_round_ref_val(&x, y.clone(), prec, rm);
        println!(
            "hypot_rational_prec_round_ref_val({x}, {y}, {prec}, {rm}) = ({:#x}, {o:?})",
            ComparableFloat(h)
        );
    }
}

fn demo_float_hypot_rational_prec_round_ref_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec, rm) in rational_rational_unsigned_rounding_mode_quadruple_gen_var_6()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = Float::hypot_rational_prec_round_ref_ref(&x, &y, prec, rm);
        println!("hypot_rational_prec_round_ref_ref({x}, {y}, {prec}, {rm}) = ({h}, {o:?})");
    }
}

fn demo_float_hypot_rational_prec_round_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, rm) in rational_rational_unsigned_rounding_mode_quadruple_gen_var_6()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = Float::hypot_rational_prec_round_ref_ref(&x, &y, prec, rm);
        println!(
            "hypot_rational_prec_round_ref_ref({x}, {y}, {prec}, {rm}) = ({:#x}, {o:?})",
            ComparableFloat(h)
        );
    }
}

fn demo_float_hypot_rational_prec(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec) in rational_rational_unsigned_triple_gen_var_2::<u64>()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = Float::hypot_rational_prec(x.clone(), y.clone(), prec);
        println!("hypot_rational_prec({x}, {y}, {prec}) = ({h}, {o:?})");
    }
}

fn demo_float_hypot_rational_prec_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec) in rational_rational_unsigned_triple_gen_var_2::<u64>()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = Float::hypot_rational_prec(x.clone(), y.clone(), prec);
        println!(
            "hypot_rational_prec({x}, {y}, {prec}) = ({:#x}, {o:?})",
            ComparableFloat(h)
        );
    }
}

fn demo_float_hypot_rational_prec_val_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec) in rational_rational_unsigned_triple_gen_var_2::<u64>()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = Float::hypot_rational_prec_val_ref(x.clone(), &y, prec);
        println!("hypot_rational_prec_val_ref({x}, {y}, {prec}) = ({h}, {o:?})");
    }
}

fn demo_float_hypot_rational_prec_val_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec) in rational_rational_unsigned_triple_gen_var_2::<u64>()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = Float::hypot_rational_prec_val_ref(x.clone(), &y, prec);
        println!(
            "hypot_rational_prec_val_ref({x}, {y}, {prec}) = ({:#x}, {o:?})",
            ComparableFloat(h)
        );
    }
}

fn demo_float_hypot_rational_prec_ref_val(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec) in rational_rational_unsigned_triple_gen_var_2::<u64>()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = Float::hypot_rational_prec_ref_val(&x, y.clone(), prec);
        println!("hypot_rational_prec_ref_val({x}, {y}, {prec}) = ({h}, {o:?})");
    }
}

fn demo_float_hypot_rational_prec_ref_val_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec) in rational_rational_unsigned_triple_gen_var_2::<u64>()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = Float::hypot_rational_prec_ref_val(&x, y.clone(), prec);
        println!(
            "hypot_rational_prec_ref_val({x}, {y}, {prec}) = ({:#x}, {o:?})",
            ComparableFloat(h)
        );
    }
}

fn demo_float_hypot_rational_prec_ref_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec) in rational_rational_unsigned_triple_gen_var_2::<u64>()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = Float::hypot_rational_prec_ref_ref(&x, &y, prec);
        println!("hypot_rational_prec_ref_ref({x}, {y}, {prec}) = ({h}, {o:?})");
    }
}

fn demo_float_hypot_rational_prec_ref_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec) in rational_rational_unsigned_triple_gen_var_2::<u64>()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = Float::hypot_rational_prec_ref_ref(&x, &y, prec);
        println!(
            "hypot_rational_prec_ref_ref({x}, {y}, {prec}) = ({:#x}, {o:?})",
            ComparableFloat(h)
        );
    }
}

fn demo_float_hypot_float_rational_prec_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, q, prec, rm) in float_rational_unsigned_rounding_mode_quadruple_gen_var_27()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = x
            .clone()
            .hypot_float_rational_prec_round(q.clone(), prec, rm);
        println!("({x}).hypot_float_rational_prec_round({q}, {prec}, {rm}) = ({h}, {o:?})");
    }
}

fn demo_float_hypot_float_rational_prec_round_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, q, prec, rm) in float_rational_unsigned_rounding_mode_quadruple_gen_var_27()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = x
            .clone()
            .hypot_float_rational_prec_round(q.clone(), prec, rm);
        println!(
            "({:#x}).hypot_float_rational_prec_round({q}, {prec}, {rm}) = ({:#x}, {o:?})",
            ComparableFloatRef(&x),
            ComparableFloat(h)
        );
    }
}

fn demo_float_hypot_float_rational_prec_round_extreme(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec, rm) in float_rational_unsigned_rounding_mode_quadruple_gen_var_28()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = x
            .clone()
            .hypot_float_rational_prec_round(q.clone(), prec, rm);
        println!("({x}).hypot_float_rational_prec_round({q}, {prec}, {rm}) = ({h}, {o:?})");
    }
}

fn demo_float_hypot_float_rational_prec_round_extreme_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec, rm) in float_rational_unsigned_rounding_mode_quadruple_gen_var_28()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = x
            .clone()
            .hypot_float_rational_prec_round(q.clone(), prec, rm);
        println!(
            "({:#x}).hypot_float_rational_prec_round({q}, {prec}, {rm}) = ({:#x}, {o:?})",
            ComparableFloatRef(&x),
            ComparableFloat(h)
        );
    }
}

fn demo_float_hypot_float_rational_prec_round_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec, rm) in float_rational_unsigned_rounding_mode_quadruple_gen_var_27()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = x
            .clone()
            .hypot_float_rational_prec_round_val_ref(&q, prec, rm);
        println!("({x}).hypot_float_rational_prec_round_val_ref({q}, {prec}, {rm}) = ({h}, {o:?})");
    }
}

fn demo_float_hypot_float_rational_prec_round_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec, rm) in float_rational_unsigned_rounding_mode_quadruple_gen_var_27()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = x
            .clone()
            .hypot_float_rational_prec_round_val_ref(&q, prec, rm);
        println!(
            "({:#x}).hypot_float_rational_prec_round_val_ref({q}, {prec}, {rm}) = ({:#x}, {o:?})",
            ComparableFloatRef(&x),
            ComparableFloat(h)
        );
    }
}

fn demo_float_hypot_float_rational_prec_round_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec, rm) in float_rational_unsigned_rounding_mode_quadruple_gen_var_27()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = x.hypot_float_rational_prec_round_ref_val(q.clone(), prec, rm);
        println!("({x}).hypot_float_rational_prec_round_ref_val({q}, {prec}, {rm}) = ({h}, {o:?})");
    }
}

fn demo_float_hypot_float_rational_prec_round_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec, rm) in float_rational_unsigned_rounding_mode_quadruple_gen_var_27()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = x.hypot_float_rational_prec_round_ref_val(q.clone(), prec, rm);
        println!(
            "({:#x}).hypot_float_rational_prec_round_ref_val({q}, {prec}, {rm}) = ({:#x}, {o:?})",
            ComparableFloatRef(&x),
            ComparableFloat(h)
        );
    }
}

fn demo_float_hypot_float_rational_prec_round_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec, rm) in float_rational_unsigned_rounding_mode_quadruple_gen_var_27()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = x.hypot_float_rational_prec_round_ref_ref(&q, prec, rm);
        println!("({x}).hypot_float_rational_prec_round_ref_ref({q}, {prec}, {rm}) = ({h}, {o:?})");
    }
}

fn demo_float_hypot_float_rational_prec_round_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec, rm) in float_rational_unsigned_rounding_mode_quadruple_gen_var_27()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = x.hypot_float_rational_prec_round_ref_ref(&q, prec, rm);
        println!(
            "({:#x}).hypot_float_rational_prec_round_ref_ref({q}, {prec}, {rm}) = ({:#x}, {o:?})",
            ComparableFloatRef(&x),
            ComparableFloat(h)
        );
    }
}

fn demo_float_hypot_float_rational_prec_round_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec, rm) in float_rational_unsigned_rounding_mode_quadruple_gen_var_27()
        .get(gm, config)
        .take(limit)
    {
        let mut y = x.clone();
        let o = y.hypot_float_rational_prec_round_assign(q.clone(), prec, rm);
        println!(
            "x := {x}; x.hypot_float_rational_prec_round_assign({q}, {prec}, {rm}) = {o:?}; x = {y}"
        );
    }
}

fn demo_float_hypot_float_rational_prec_round_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec, rm) in float_rational_unsigned_rounding_mode_quadruple_gen_var_27()
        .get(gm, config)
        .take(limit)
    {
        let mut y = x.clone();
        let o = y.hypot_float_rational_prec_round_assign(q.clone(), prec, rm);
        println!(
            "x := {:#x}; x.hypot_float_rational_prec_round_assign({q}, {prec}, \
            {rm}) = {o:?}; x = {:#x}",
            ComparableFloatRef(&x),
            ComparableFloat(y)
        );
    }
}

fn demo_float_hypot_float_rational_prec_round_assign_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec, rm) in float_rational_unsigned_rounding_mode_quadruple_gen_var_27()
        .get(gm, config)
        .take(limit)
    {
        let mut y = x.clone();
        let o = y.hypot_float_rational_prec_round_assign_ref(&q, prec, rm);
        println!(
            "x := {x}; x.hypot_float_rational_prec_round_assign_ref({q}, {prec}, \
            {rm}) = {o:?}; x = {y}"
        );
    }
}

fn demo_float_hypot_float_rational_prec_round_assign_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec, rm) in float_rational_unsigned_rounding_mode_quadruple_gen_var_27()
        .get(gm, config)
        .take(limit)
    {
        let mut y = x.clone();
        let o = y.hypot_float_rational_prec_round_assign_ref(&q, prec, rm);
        println!(
            "x := {:#x}; x.hypot_float_rational_prec_round_assign_ref({q}, {prec}, \
            {rm}) = {o:?}; x = {:#x}",
            ComparableFloatRef(&x),
            ComparableFloat(y)
        );
    }
}

fn demo_float_hypot_float_rational_prec(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, q, prec) in float_rational_unsigned_triple_gen_var_1::<u64>()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = x.clone().hypot_float_rational_prec(q.clone(), prec);
        println!("({x}).hypot_float_rational_prec({q}, {prec}) = ({h}, {o:?})");
    }
}

fn demo_float_hypot_float_rational_prec_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, q, prec) in float_rational_unsigned_triple_gen_var_1::<u64>()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = x.clone().hypot_float_rational_prec(q.clone(), prec);
        println!(
            "({:#x}).hypot_float_rational_prec({q}, {prec}) = ({:#x}, {o:?})",
            ComparableFloatRef(&x),
            ComparableFloat(h)
        );
    }
}

fn demo_float_hypot_float_rational_prec_extreme(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, q, prec) in float_rational_unsigned_triple_gen_var_2::<u64>()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = x.clone().hypot_float_rational_prec(q.clone(), prec);
        println!("({x}).hypot_float_rational_prec({q}, {prec}) = ({h}, {o:?})");
    }
}

fn demo_float_hypot_float_rational_prec_extreme_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec) in float_rational_unsigned_triple_gen_var_2::<u64>()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = x.clone().hypot_float_rational_prec(q.clone(), prec);
        println!(
            "({:#x}).hypot_float_rational_prec({q}, {prec}) = ({:#x}, {o:?})",
            ComparableFloatRef(&x),
            ComparableFloat(h)
        );
    }
}

fn demo_float_hypot_float_rational_prec_val_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, q, prec) in float_rational_unsigned_triple_gen_var_1::<u64>()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = x.clone().hypot_float_rational_prec_val_ref(&q, prec);
        println!("({x}).hypot_float_rational_prec_val_ref({q}, {prec}) = ({h}, {o:?})");
    }
}

fn demo_float_hypot_float_rational_prec_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec) in float_rational_unsigned_triple_gen_var_1::<u64>()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = x.clone().hypot_float_rational_prec_val_ref(&q, prec);
        println!(
            "({:#x}).hypot_float_rational_prec_val_ref({q}, {prec}) = ({:#x}, {o:?})",
            ComparableFloatRef(&x),
            ComparableFloat(h)
        );
    }
}

fn demo_float_hypot_float_rational_prec_ref_val(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, q, prec) in float_rational_unsigned_triple_gen_var_1::<u64>()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = x.hypot_float_rational_prec_ref_val(q.clone(), prec);
        println!("({x}).hypot_float_rational_prec_ref_val({q}, {prec}) = ({h}, {o:?})");
    }
}

fn demo_float_hypot_float_rational_prec_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec) in float_rational_unsigned_triple_gen_var_1::<u64>()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = x.hypot_float_rational_prec_ref_val(q.clone(), prec);
        println!(
            "({:#x}).hypot_float_rational_prec_ref_val({q}, {prec}) = ({:#x}, {o:?})",
            ComparableFloatRef(&x),
            ComparableFloat(h)
        );
    }
}

fn demo_float_hypot_float_rational_prec_ref_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, q, prec) in float_rational_unsigned_triple_gen_var_1::<u64>()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = x.hypot_float_rational_prec_ref_ref(&q, prec);
        println!("({x}).hypot_float_rational_prec_ref_ref({q}, {prec}) = ({h}, {o:?})");
    }
}

fn demo_float_hypot_float_rational_prec_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec) in float_rational_unsigned_triple_gen_var_1::<u64>()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = x.hypot_float_rational_prec_ref_ref(&q, prec);
        println!(
            "({:#x}).hypot_float_rational_prec_ref_ref({q}, {prec}) = ({:#x}, {o:?})",
            ComparableFloatRef(&x),
            ComparableFloat(h)
        );
    }
}

fn demo_float_hypot_float_rational_prec_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, q, prec) in float_rational_unsigned_triple_gen_var_1::<u64>()
        .get(gm, config)
        .take(limit)
    {
        let mut y = x.clone();
        let o = y.hypot_float_rational_prec_assign(q.clone(), prec);
        println!("x := {x}; x.hypot_float_rational_prec_assign({q}, {prec}) = {o:?}; x = {y}");
    }
}

fn demo_float_hypot_float_rational_prec_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec) in float_rational_unsigned_triple_gen_var_1::<u64>()
        .get(gm, config)
        .take(limit)
    {
        let mut y = x.clone();
        let o = y.hypot_float_rational_prec_assign(q.clone(), prec);
        println!(
            "x := {:#x}; x.hypot_float_rational_prec_assign({q}, {prec}) = {o:?}; x = {:#x}",
            ComparableFloatRef(&x),
            ComparableFloat(y)
        );
    }
}

fn demo_float_hypot_float_rational_prec_assign_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, q, prec) in float_rational_unsigned_triple_gen_var_1::<u64>()
        .get(gm, config)
        .take(limit)
    {
        let mut y = x.clone();
        let o = y.hypot_float_rational_prec_assign_ref(&q, prec);
        println!("x := {x}; x.hypot_float_rational_prec_assign_ref({q}, {prec}) = {o:?}; x = {y}");
    }
}

fn demo_float_hypot_float_rational_prec_assign_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec) in float_rational_unsigned_triple_gen_var_1::<u64>()
        .get(gm, config)
        .take(limit)
    {
        let mut y = x.clone();
        let o = y.hypot_float_rational_prec_assign_ref(&q, prec);
        println!(
            "x := {:#x}; x.hypot_float_rational_prec_assign_ref({q}, {prec}) = {o:?}; x = {:#x}",
            ComparableFloatRef(&x),
            ComparableFloat(y)
        );
    }
}

fn demo_float_hypot_float_rational_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, q, rm) in float_rational_rounding_mode_triple_gen_var_25()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = x.clone().hypot_float_rational_round(q.clone(), rm);
        println!("({x}).hypot_float_rational_round({q}, {rm}) = ({h}, {o:?})");
    }
}

fn demo_float_hypot_float_rational_round_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, q, rm) in float_rational_rounding_mode_triple_gen_var_25()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = x.clone().hypot_float_rational_round(q.clone(), rm);
        println!(
            "({:#x}).hypot_float_rational_round({q}, {rm}) = ({:#x}, {o:?})",
            ComparableFloatRef(&x),
            ComparableFloat(h)
        );
    }
}

fn demo_float_hypot_float_rational_round_val_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, q, rm) in float_rational_rounding_mode_triple_gen_var_25()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = x.clone().hypot_float_rational_round_val_ref(&q, rm);
        println!("({x}).hypot_float_rational_round_val_ref({q}, {rm}) = ({h}, {o:?})");
    }
}

fn demo_float_hypot_float_rational_round_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, rm) in float_rational_rounding_mode_triple_gen_var_25()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = x.clone().hypot_float_rational_round_val_ref(&q, rm);
        println!(
            "({:#x}).hypot_float_rational_round_val_ref({q}, {rm}) = ({:#x}, {o:?})",
            ComparableFloatRef(&x),
            ComparableFloat(h)
        );
    }
}

fn demo_float_hypot_float_rational_round_ref_val(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, q, rm) in float_rational_rounding_mode_triple_gen_var_25()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = x.hypot_float_rational_round_ref_val(q.clone(), rm);
        println!("({x}).hypot_float_rational_round_ref_val({q}, {rm}) = ({h}, {o:?})");
    }
}

fn demo_float_hypot_float_rational_round_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, rm) in float_rational_rounding_mode_triple_gen_var_25()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = x.hypot_float_rational_round_ref_val(q.clone(), rm);
        println!(
            "({:#x}).hypot_float_rational_round_ref_val({q}, {rm}) = ({:#x}, {o:?})",
            ComparableFloatRef(&x),
            ComparableFloat(h)
        );
    }
}

fn demo_float_hypot_float_rational_round_ref_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, q, rm) in float_rational_rounding_mode_triple_gen_var_25()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = x.hypot_float_rational_round_ref_ref(&q, rm);
        println!("({x}).hypot_float_rational_round_ref_ref({q}, {rm}) = ({h}, {o:?})");
    }
}

fn demo_float_hypot_float_rational_round_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, rm) in float_rational_rounding_mode_triple_gen_var_25()
        .get(gm, config)
        .take(limit)
    {
        let (h, o) = x.hypot_float_rational_round_ref_ref(&q, rm);
        println!(
            "({:#x}).hypot_float_rational_round_ref_ref({q}, {rm}) = ({:#x}, {o:?})",
            ComparableFloatRef(&x),
            ComparableFloat(h)
        );
    }
}

fn demo_float_hypot_float_rational_round_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, q, rm) in float_rational_rounding_mode_triple_gen_var_25()
        .get(gm, config)
        .take(limit)
    {
        let mut y = x.clone();
        let o = y.hypot_float_rational_round_assign(q.clone(), rm);
        println!("x := {x}; x.hypot_float_rational_round_assign({q}, {rm}) = {o:?}; x = {y}");
    }
}

fn demo_float_hypot_float_rational_round_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, rm) in float_rational_rounding_mode_triple_gen_var_25()
        .get(gm, config)
        .take(limit)
    {
        let mut y = x.clone();
        let o = y.hypot_float_rational_round_assign(q.clone(), rm);
        println!(
            "x := {:#x}; x.hypot_float_rational_round_assign({q}, {rm}) = {o:?}; x = {:#x}",
            ComparableFloatRef(&x),
            ComparableFloat(y)
        );
    }
}

fn demo_float_hypot_float_rational_round_assign_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, q, rm) in float_rational_rounding_mode_triple_gen_var_25()
        .get(gm, config)
        .take(limit)
    {
        let mut y = x.clone();
        let o = y.hypot_float_rational_round_assign_ref(&q, rm);
        println!("x := {x}; x.hypot_float_rational_round_assign_ref({q}, {rm}) = {o:?}; x = {y}");
    }
}

fn demo_float_hypot_float_rational_round_assign_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, rm) in float_rational_rounding_mode_triple_gen_var_25()
        .get(gm, config)
        .take(limit)
    {
        let mut y = x.clone();
        let o = y.hypot_float_rational_round_assign_ref(&q, rm);
        println!(
            "x := {:#x}; x.hypot_float_rational_round_assign_ref({q}, {rm}) = {o:?}; x = {:#x}",
            ComparableFloatRef(&x),
            ComparableFloat(y)
        );
    }
}

fn demo_float_hypot_float_rational(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, q) in float_rational_pair_gen().get(gm, config).take(limit) {
        let h = x.clone().hypot(q.clone());
        println!("hypot({x}, {q}) = {h}");
    }
}

fn demo_float_hypot_float_rational_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, q) in float_rational_pair_gen().get(gm, config).take(limit) {
        let h = x.clone().hypot(q.clone());
        println!(
            "hypot({:#x}, {q}) = {:#x}",
            ComparableFloatRef(&x),
            ComparableFloat(h)
        );
    }
}

fn demo_float_hypot_float_rational_extreme(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, q) in float_rational_pair_gen_var_2().get(gm, config).take(limit) {
        let h = x.clone().hypot(q.clone());
        println!("hypot({x}, {q}) = {h}");
    }
}

fn demo_float_hypot_float_rational_extreme_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, q) in float_rational_pair_gen_var_2().get(gm, config).take(limit) {
        let h = x.clone().hypot(q.clone());
        println!(
            "hypot({:#x}, {q}) = {:#x}",
            ComparableFloatRef(&x),
            ComparableFloat(h)
        );
    }
}

fn demo_float_hypot_float_rational_val_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, q) in float_rational_pair_gen().get(gm, config).take(limit) {
        let h = x.clone().hypot(&q);
        println!("hypot({x}, {q}) = {h}");
    }
}

fn demo_float_hypot_float_rational_val_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, q) in float_rational_pair_gen().get(gm, config).take(limit) {
        let h = x.clone().hypot(&q);
        println!(
            "hypot({:#x}, {q}) = {:#x}",
            ComparableFloatRef(&x),
            ComparableFloat(h)
        );
    }
}

fn demo_float_hypot_float_rational_ref_val(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, q) in float_rational_pair_gen().get(gm, config).take(limit) {
        let h = (&x).hypot(q.clone());
        println!("hypot({x}, {q}) = {h}");
    }
}

fn demo_float_hypot_float_rational_ref_val_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, q) in float_rational_pair_gen().get(gm, config).take(limit) {
        let h = (&x).hypot(q.clone());
        println!(
            "hypot({:#x}, {q}) = {:#x}",
            ComparableFloatRef(&x),
            ComparableFloat(h)
        );
    }
}

fn demo_float_hypot_float_rational_ref_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, q) in float_rational_pair_gen().get(gm, config).take(limit) {
        let h = (&x).hypot(&q);
        println!("hypot({x}, {q}) = {h}");
    }
}

fn demo_float_hypot_float_rational_ref_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, q) in float_rational_pair_gen().get(gm, config).take(limit) {
        let h = (&x).hypot(&q);
        println!(
            "hypot({:#x}, {q}) = {:#x}",
            ComparableFloatRef(&x),
            ComparableFloat(h)
        );
    }
}

fn demo_float_hypot_float_rational_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, q) in float_rational_pair_gen().get(gm, config).take(limit) {
        let mut y = x.clone();
        y.hypot_assign(q.clone());
        println!("x := {x}; x.hypot_assign({q}); x = {y}");
    }
}

fn demo_float_hypot_float_rational_assign_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, q) in float_rational_pair_gen().get(gm, config).take(limit) {
        let mut y = x.clone();
        y.hypot_assign(q.clone());
        println!(
            "x := {:#x}; x.hypot_assign({q}); x = {:#x}",
            ComparableFloatRef(&x),
            ComparableFloat(y)
        );
    }
}

fn demo_float_hypot_float_rational_assign_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, q) in float_rational_pair_gen().get(gm, config).take(limit) {
        let mut y = x.clone();
        y.hypot_assign(&q);
        println!("x := {x}; x.hypot_assign({q}); x = {y}");
    }
}

fn demo_float_hypot_float_rational_assign_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, q) in float_rational_pair_gen().get(gm, config).take(limit) {
        let mut y = x.clone();
        y.hypot_assign(&q);
        println!(
            "x := {:#x}; x.hypot_assign({q}); x = {:#x}",
            ComparableFloatRef(&x),
            ComparableFloat(y)
        );
    }
}

fn benchmark_float_hypot_rational_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Float::hypot_rational_prec_round(Rational, Rational, u64, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        rational_rational_unsigned_rounding_mode_quadruple_gen_var_6().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_2_3_rational_rational_primitive_int_max_bit_bucketer("x", "y", "prec"),
        &mut [
            (
                "Float::hypot_rational_prec_round(Rational, Rational, u64, RoundingMode)",
                &mut |(x, y, prec, rm)| no_out!(Float::hypot_rational_prec_round(x, y, prec, rm)),
            ),
            (
                "Float::hypot_rational_prec_round_val_ref(Rational, &Rational, u64, RoundingMode)",
                &mut |(x, y, prec, rm)| {
                    no_out!(Float::hypot_rational_prec_round_val_ref(x, &y, prec, rm));
                },
            ),
            (
                "Float::hypot_rational_prec_round_ref_val(&Rational, Rational, u64, RoundingMode)",
                &mut |(x, y, prec, rm)| {
                    no_out!(Float::hypot_rational_prec_round_ref_val(&x, y, prec, rm));
                },
            ),
            (
                "Float::hypot_rational_prec_round_ref_ref(&Rational, &Rational, u64, RoundingMode)",
                &mut |(x, y, prec, rm)| {
                    no_out!(Float::hypot_rational_prec_round_ref_ref(&x, &y, prec, rm));
                },
            ),
        ],
    );
}

fn benchmark_float_hypot_rational_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Float::hypot_rational_prec(Rational, Rational, u64)",
        BenchmarkType::EvaluationStrategy,
        rational_rational_unsigned_triple_gen_var_2::<u64>().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_rational_rational_primitive_int_max_bit_bucketer("x", "y", "prec"),
        &mut [
            (
                "Float::hypot_rational_prec(Rational, Rational, u64)",
                &mut |(x, y, prec)| no_out!(Float::hypot_rational_prec(x, y, prec)),
            ),
            (
                "Float::hypot_rational_prec_val_ref(Rational, &Rational, u64)",
                &mut |(x, y, prec)| no_out!(Float::hypot_rational_prec_val_ref(x, &y, prec)),
            ),
            (
                "Float::hypot_rational_prec_ref_val(&Rational, Rational, u64)",
                &mut |(x, y, prec)| no_out!(Float::hypot_rational_prec_ref_val(&x, y, prec)),
            ),
            (
                "Float::hypot_rational_prec_ref_ref(&Rational, &Rational, u64)",
                &mut |(x, y, prec)| no_out!(Float::hypot_rational_prec_ref_ref(&x, &y, prec)),
            ),
        ],
    );
}

fn benchmark_float_hypot_float_rational_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Float.hypot_float_rational_prec_round(Rational, u64, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        float_rational_unsigned_rounding_mode_quadruple_gen_var_27().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_2_3_float_rational_primitive_int_max_complexity_bucketer("x", "q", "prec"),
        &mut [
            (
                "Float.hypot_float_rational_prec_round(Rational, u64, RoundingMode)",
                &mut |(x, q, prec, rm)| no_out!(x.hypot_float_rational_prec_round(q, prec, rm)),
            ),
            (
                "Float.hypot_float_rational_prec_round_val_ref(&Rational, u64, RoundingMode)",
                &mut |(x, q, prec, rm)| {
                    no_out!(x.hypot_float_rational_prec_round_val_ref(&q, prec, rm));
                },
            ),
            (
                "(&Float).hypot_float_rational_prec_round_ref_val(Rational, u64, RoundingMode)",
                &mut |(x, q, prec, rm)| {
                    no_out!(x.hypot_float_rational_prec_round_ref_val(q, prec, rm));
                },
            ),
            (
                "(&Float).hypot_float_rational_prec_round_ref_ref(&Rational, u64, RoundingMode)",
                &mut |(x, q, prec, rm)| {
                    no_out!(x.hypot_float_rational_prec_round_ref_ref(&q, prec, rm));
                },
            ),
        ],
    );
}

fn benchmark_float_hypot_float_rational_prec_round_assign_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Float.hypot_float_rational_prec_round_assign(Rational, u64, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        float_rational_unsigned_rounding_mode_quadruple_gen_var_27().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_2_3_float_rational_primitive_int_max_complexity_bucketer("x", "q", "prec"),
        &mut [
            (
                "Float.hypot_float_rational_prec_round_assign(Rational, u64, RoundingMode)",
                &mut |(mut x, q, prec, rm)| {
                    no_out!(x.hypot_float_rational_prec_round_assign(q, prec, rm));
                },
            ),
            (
                "Float.hypot_float_rational_prec_round_assign_ref(&Rational, u64, RoundingMode)",
                &mut |(mut x, q, prec, rm)| {
                    no_out!(x.hypot_float_rational_prec_round_assign_ref(&q, prec, rm));
                },
            ),
        ],
    );
}

fn benchmark_float_hypot_float_rational_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Float.hypot_float_rational_prec(Rational, u64)",
        BenchmarkType::EvaluationStrategy,
        float_rational_unsigned_triple_gen_var_1::<u64>().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_float_rational_primitive_int_max_complexity_bucketer("x", "q", "prec"),
        &mut [
            (
                "Float.hypot_float_rational_prec(Rational, u64)",
                &mut |(x, q, prec)| no_out!(x.hypot_float_rational_prec(q, prec)),
            ),
            (
                "Float.hypot_float_rational_prec_val_ref(&Rational, u64)",
                &mut |(x, q, prec)| no_out!(x.hypot_float_rational_prec_val_ref(&q, prec)),
            ),
            (
                "(&Float).hypot_float_rational_prec_ref_val(Rational, u64)",
                &mut |(x, q, prec)| no_out!(x.hypot_float_rational_prec_ref_val(q, prec)),
            ),
            (
                "(&Float).hypot_float_rational_prec_ref_ref(&Rational, u64)",
                &mut |(x, q, prec)| no_out!(x.hypot_float_rational_prec_ref_ref(&q, prec)),
            ),
        ],
    );
}

fn benchmark_float_hypot_float_rational_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Float.hypot_float_rational_round(Rational, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        float_rational_rounding_mode_triple_gen_var_25().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_2_float_rational_max_complexity_bucketer("x", "q"),
        &mut [
            (
                "Float.hypot_float_rational_round(Rational, RoundingMode)",
                &mut |(x, q, rm)| no_out!(x.hypot_float_rational_round(q, rm)),
            ),
            (
                "Float.hypot_float_rational_round_val_ref(&Rational, RoundingMode)",
                &mut |(x, q, rm)| no_out!(x.hypot_float_rational_round_val_ref(&q, rm)),
            ),
            (
                "(&Float).hypot_float_rational_round_ref_val(Rational, RoundingMode)",
                &mut |(x, q, rm)| no_out!(x.hypot_float_rational_round_ref_val(q, rm)),
            ),
            (
                "(&Float).hypot_float_rational_round_ref_ref(&Rational, RoundingMode)",
                &mut |(x, q, rm)| no_out!(x.hypot_float_rational_round_ref_ref(&q, rm)),
            ),
        ],
    );
}

fn benchmark_float_hypot_float_rational_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Float.hypot(Rational)",
        BenchmarkType::EvaluationStrategy,
        float_rational_pair_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_float_rational_max_complexity_bucketer("x", "q"),
        &mut [
            ("Float.hypot(Rational)", &mut |(x, q)| no_out!(x.hypot(q))),
            ("Float.hypot(&Rational)", &mut |(x, q)| no_out!(x.hypot(&q))),
            ("(&Float).hypot(Rational)", &mut |(x, q)| {
                no_out!((&x).hypot(q));
            }),
            ("(&Float).hypot(&Rational)", &mut |(x, q)| {
                no_out!((&x).hypot(&q));
            }),
        ],
    );
}

fn benchmark_float_hypot_float_rational_prec_round_algorithms(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Float.hypot_float_rational_prec_round(Rational, u64, RoundingMode)",
        BenchmarkType::Algorithms,
        float_rational_unsigned_rounding_mode_quadruple_gen_var_27().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_2_3_float_rational_primitive_int_max_complexity_bucketer("x", "q", "prec"),
        &mut [
            ("default", &mut |(x, q, prec, rm)| {
                no_out!(x.hypot_float_rational_prec_round(q, prec, rm));
            }),
            ("convert the Float to a Rational", &mut |(
                x,
                q,
                prec,
                rm,
            )| {
                if x.is_finite() {
                    no_out!(Float::hypot_rational_prec_round(
                        Rational::exact_from(&x),
                        q,
                        prec,
                        rm
                    ));
                }
            }),
        ],
    );
}
