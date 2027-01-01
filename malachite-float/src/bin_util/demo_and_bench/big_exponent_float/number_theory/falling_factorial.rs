// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::test_util::bench::bucketers::{quadruple_3_bucketer, triple_3_bucketer};
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_float::BigExponentFloat;
use malachite_float::test_util::generators::*;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_big_exponent_float_falling_factorial_prec_round);
    register_demo!(
        runner,
        demo_big_exponent_float_falling_factorial_prec_round_debug
    );
    register_demo!(
        runner,
        demo_big_exponent_float_falling_factorial_prec_round_val_ref
    );
    register_demo!(
        runner,
        demo_big_exponent_float_falling_factorial_prec_round_val_ref_debug
    );
    register_demo!(
        runner,
        demo_big_exponent_float_falling_factorial_prec_round_ref_val
    );
    register_demo!(
        runner,
        demo_big_exponent_float_falling_factorial_prec_round_ref_val_debug
    );
    register_demo!(
        runner,
        demo_big_exponent_float_falling_factorial_prec_round_ref_ref
    );
    register_demo!(
        runner,
        demo_big_exponent_float_falling_factorial_prec_round_ref_ref_debug
    );
    register_demo!(
        runner,
        demo_big_exponent_float_falling_factorial_prec_round_extreme
    );
    register_demo!(
        runner,
        demo_big_exponent_float_falling_factorial_prec_round_extreme_debug
    );
    register_demo!(
        runner,
        demo_big_exponent_float_falling_factorial_prec_round_assign
    );
    register_demo!(
        runner,
        demo_big_exponent_float_falling_factorial_prec_round_assign_debug
    );
    register_demo!(
        runner,
        demo_big_exponent_float_falling_factorial_prec_round_assign_ref
    );
    register_demo!(
        runner,
        demo_big_exponent_float_falling_factorial_prec_round_assign_ref_debug
    );
    register_demo!(runner, demo_big_exponent_float_falling_factorial_prec);
    register_demo!(runner, demo_big_exponent_float_falling_factorial_prec_debug);
    register_demo!(
        runner,
        demo_big_exponent_float_falling_factorial_prec_val_ref
    );
    register_demo!(
        runner,
        demo_big_exponent_float_falling_factorial_prec_val_ref_debug
    );
    register_demo!(
        runner,
        demo_big_exponent_float_falling_factorial_prec_ref_val
    );
    register_demo!(
        runner,
        demo_big_exponent_float_falling_factorial_prec_ref_val_debug
    );
    register_demo!(
        runner,
        demo_big_exponent_float_falling_factorial_prec_ref_ref
    );
    register_demo!(
        runner,
        demo_big_exponent_float_falling_factorial_prec_ref_ref_debug
    );
    register_demo!(
        runner,
        demo_big_exponent_float_falling_factorial_prec_extreme
    );
    register_demo!(
        runner,
        demo_big_exponent_float_falling_factorial_prec_extreme_debug
    );
    register_demo!(
        runner,
        demo_big_exponent_float_falling_factorial_prec_assign
    );
    register_demo!(
        runner,
        demo_big_exponent_float_falling_factorial_prec_assign_debug
    );
    register_demo!(
        runner,
        demo_big_exponent_float_falling_factorial_prec_assign_ref
    );
    register_demo!(
        runner,
        demo_big_exponent_float_falling_factorial_prec_assign_ref_debug
    );
    register_demo!(
        runner,
        demo_big_exponent_float_falling_factorial_rational_prec
    );
    register_demo!(
        runner,
        demo_big_exponent_float_falling_factorial_rational_prec_debug
    );
    register_demo!(
        runner,
        demo_big_exponent_float_falling_factorial_rational_prec_val_ref
    );
    register_demo!(
        runner,
        demo_big_exponent_float_falling_factorial_rational_prec_val_ref_debug
    );
    register_demo!(
        runner,
        demo_big_exponent_float_falling_factorial_rational_prec_ref_val
    );
    register_demo!(
        runner,
        demo_big_exponent_float_falling_factorial_rational_prec_ref_val_debug
    );
    register_demo!(
        runner,
        demo_big_exponent_float_falling_factorial_rational_prec_ref_ref
    );
    register_demo!(
        runner,
        demo_big_exponent_float_falling_factorial_rational_prec_ref_ref_debug
    );
    register_demo!(
        runner,
        demo_big_exponent_float_falling_factorial_rational_prec_round
    );
    register_demo!(
        runner,
        demo_big_exponent_float_falling_factorial_rational_prec_round_debug
    );
    register_demo!(
        runner,
        demo_big_exponent_float_falling_factorial_rational_prec_round_val_ref
    );
    register_demo!(
        runner,
        demo_big_exponent_float_falling_factorial_rational_prec_round_val_ref_debug
    );
    register_demo!(
        runner,
        demo_big_exponent_float_falling_factorial_rational_prec_round_ref_val
    );
    register_demo!(
        runner,
        demo_big_exponent_float_falling_factorial_rational_prec_round_ref_val_debug
    );
    register_demo!(
        runner,
        demo_big_exponent_float_falling_factorial_rational_prec_round_ref_ref
    );
    register_demo!(
        runner,
        demo_big_exponent_float_falling_factorial_rational_prec_round_ref_ref_debug
    );

    register_bench!(
        runner,
        benchmark_big_exponent_float_falling_factorial_prec_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_big_exponent_float_falling_factorial_prec_round_assign_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_big_exponent_float_falling_factorial_prec_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_big_exponent_float_falling_factorial_prec_assign_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_big_exponent_float_falling_factorial_rational_prec_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_big_exponent_float_falling_factorial_rational_prec_round_evaluation_strategy
    );
}

// The demos whose names contain `extreme` include very large and very small exponents.
fn exponent_is_moderate(x: &BigExponentFloat) -> bool {
    x.get_exponent().is_none_or(|e| (-1000..=1000).contains(e))
}

fn demo_big_exponent_float_falling_factorial_prec_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, prec, rm) in big_exponent_float_natural_falling_factorial_prec_and_rm_gen()
        .get(gm, config)
        .filter(|(x, ..)| exponent_is_moderate(x))
        .take(limit)
    {
        let x_old = x.clone();
        let n_old = n.clone();
        println!(
            "({x_old}).falling_factorial_prec_round({n_old}, {prec}, {rm}) = {:?}",
            x.falling_factorial_prec_round(n, prec, rm)
        );
    }
}

fn demo_big_exponent_float_falling_factorial_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, prec, rm) in big_exponent_float_natural_falling_factorial_prec_and_rm_gen()
        .get(gm, config)
        .filter(|(x, ..)| exponent_is_moderate(x))
        .take(limit)
    {
        let x_old = x.clone();
        let n_old = n.clone();
        let (y, o) = x.falling_factorial_prec_round(n, prec, rm);
        println!(
            "({x_old:#x}).falling_factorial_prec_round({n_old}, {prec}, {rm}) = ({y:#x}, {o:?})"
        );
    }
}

fn demo_big_exponent_float_falling_factorial_prec_round_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, prec, rm) in big_exponent_float_natural_falling_factorial_prec_and_rm_gen()
        .get(gm, config)
        .filter(|(x, ..)| exponent_is_moderate(x))
        .take(limit)
    {
        let x_old = x.clone();
        println!(
            "({x_old}).falling_factorial_prec_round_val_ref(&{n}, {prec}, {rm}) = {:?}",
            x.falling_factorial_prec_round_val_ref(&n, prec, rm)
        );
    }
}

fn demo_big_exponent_float_falling_factorial_prec_round_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, prec, rm) in big_exponent_float_natural_falling_factorial_prec_and_rm_gen()
        .get(gm, config)
        .filter(|(x, ..)| exponent_is_moderate(x))
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = x.falling_factorial_prec_round_val_ref(&n, prec, rm);
        println!(
            "({x_old:#x}).falling_factorial_prec_round_val_ref(&{n}, {prec}, {rm}) = ({y:#x}, {o:?})"
        );
    }
}

fn demo_big_exponent_float_falling_factorial_prec_round_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, prec, rm) in big_exponent_float_natural_falling_factorial_prec_and_rm_gen()
        .get(gm, config)
        .filter(|(x, ..)| exponent_is_moderate(x))
        .take(limit)
    {
        let n_old = n.clone();
        println!(
            "(&{x}).falling_factorial_prec_round_ref_val({n_old}, {prec}, {rm}) = {:?}",
            x.falling_factorial_prec_round_ref_val(n, prec, rm)
        );
    }
}

fn demo_big_exponent_float_falling_factorial_prec_round_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, prec, rm) in big_exponent_float_natural_falling_factorial_prec_and_rm_gen()
        .get(gm, config)
        .filter(|(x, ..)| exponent_is_moderate(x))
        .take(limit)
    {
        let n_old = n.clone();
        let (y, o) = x.falling_factorial_prec_round_ref_val(n, prec, rm);
        println!(
            "(&{x:#x}).falling_factorial_prec_round_ref_val({n_old}, {prec}, {rm}) = ({y:#x}, {o:?})"
        );
    }
}

fn demo_big_exponent_float_falling_factorial_prec_round_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, prec, rm) in big_exponent_float_natural_falling_factorial_prec_and_rm_gen()
        .get(gm, config)
        .filter(|(x, ..)| exponent_is_moderate(x))
        .take(limit)
    {
        println!(
            "(&{x}).falling_factorial_prec_round_ref_ref(&{n}, {prec}, {rm}) = {:?}",
            x.falling_factorial_prec_round_ref_ref(&n, prec, rm)
        );
    }
}

fn demo_big_exponent_float_falling_factorial_prec_round_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, prec, rm) in big_exponent_float_natural_falling_factorial_prec_and_rm_gen()
        .get(gm, config)
        .filter(|(x, ..)| exponent_is_moderate(x))
        .take(limit)
    {
        let (y, o) = x.falling_factorial_prec_round_ref_ref(&n, prec, rm);
        println!(
            "(&{x:#x}).falling_factorial_prec_round_ref_ref(&{n}, {prec}, {rm}) = ({y:#x}, {o:?})"
        );
    }
}

fn demo_big_exponent_float_falling_factorial_prec_round_extreme(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, prec, rm) in big_exponent_float_natural_falling_factorial_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let n_old = n.clone();
        println!(
            "({x_old}).falling_factorial_prec_round({n_old}, {prec}, {rm}) = {:?}",
            x.falling_factorial_prec_round(n, prec, rm)
        );
    }
}

fn demo_big_exponent_float_falling_factorial_prec_round_extreme_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, prec, rm) in big_exponent_float_natural_falling_factorial_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let n_old = n.clone();
        let (y, o) = x.falling_factorial_prec_round(n, prec, rm);
        println!(
            "({x_old:#x}).falling_factorial_prec_round({n_old}, {prec}, {rm}) = ({y:#x}, {o:?})"
        );
    }
}

fn demo_big_exponent_float_falling_factorial_prec_round_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, n, prec, rm) in big_exponent_float_natural_falling_factorial_prec_and_rm_gen()
        .get(gm, config)
        .filter(|(x, ..)| exponent_is_moderate(x))
        .take(limit)
    {
        let x_old = x.clone();
        let o = x.falling_factorial_prec_round_assign(n.clone(), prec, rm);
        println!(
            "x := {x_old}; x.falling_factorial_prec_round_assign({n}, {prec}, {rm}) = {o:?}; x = {x}"
        );
    }
}

fn demo_big_exponent_float_falling_factorial_prec_round_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, n, prec, rm) in big_exponent_float_natural_falling_factorial_prec_and_rm_gen()
        .get(gm, config)
        .filter(|(x, ..)| exponent_is_moderate(x))
        .take(limit)
    {
        let x_old = x.clone();
        let o = x.falling_factorial_prec_round_assign(n.clone(), prec, rm);
        println!(
            "x := {x_old:#x}; x.falling_factorial_prec_round_assign({n}, {prec}, {rm}) = {o:?}; x = {x:#x}"
        );
    }
}

fn demo_big_exponent_float_falling_factorial_prec_round_assign_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, n, prec, rm) in big_exponent_float_natural_falling_factorial_prec_and_rm_gen()
        .get(gm, config)
        .filter(|(x, ..)| exponent_is_moderate(x))
        .take(limit)
    {
        let x_old = x.clone();
        let o = x.falling_factorial_prec_round_assign_ref(&n, prec, rm);
        println!(
            "x := {x_old}; x.falling_factorial_prec_round_assign_ref(&{n}, {prec}, {rm}) = {o:?}; x = {x}"
        );
    }
}

fn demo_big_exponent_float_falling_factorial_prec_round_assign_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, n, prec, rm) in big_exponent_float_natural_falling_factorial_prec_and_rm_gen()
        .get(gm, config)
        .filter(|(x, ..)| exponent_is_moderate(x))
        .take(limit)
    {
        let x_old = x.clone();
        let o = x.falling_factorial_prec_round_assign_ref(&n, prec, rm);
        println!(
            "x := {x_old:#x}; x.falling_factorial_prec_round_assign_ref(&{n}, {prec}, {rm}) = {o:?}; x = {x:#x}"
        );
    }
}

fn demo_big_exponent_float_falling_factorial_prec(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, prec) in big_exponent_float_natural_pochhammer_prec_gen()
        .get(gm, config)
        .filter(|(x, ..)| exponent_is_moderate(x))
        .take(limit)
    {
        let x_old = x.clone();
        let n_old = n.clone();
        println!(
            "({x_old}).falling_factorial_prec({n_old}, {prec}) = {:?}",
            x.falling_factorial_prec(n, prec)
        );
    }
}

fn demo_big_exponent_float_falling_factorial_prec_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, prec) in big_exponent_float_natural_pochhammer_prec_gen()
        .get(gm, config)
        .filter(|(x, ..)| exponent_is_moderate(x))
        .take(limit)
    {
        let x_old = x.clone();
        let n_old = n.clone();
        let (y, o) = x.falling_factorial_prec(n, prec);
        println!("({x_old:#x}).falling_factorial_prec({n_old}, {prec}) = ({y:#x}, {o:?})");
    }
}

fn demo_big_exponent_float_falling_factorial_prec_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, prec) in big_exponent_float_natural_pochhammer_prec_gen()
        .get(gm, config)
        .filter(|(x, ..)| exponent_is_moderate(x))
        .take(limit)
    {
        let x_old = x.clone();
        println!(
            "({x_old}).falling_factorial_prec_val_ref(&{n}, {prec}) = {:?}",
            x.falling_factorial_prec_val_ref(&n, prec)
        );
    }
}

fn demo_big_exponent_float_falling_factorial_prec_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, prec) in big_exponent_float_natural_pochhammer_prec_gen()
        .get(gm, config)
        .filter(|(x, ..)| exponent_is_moderate(x))
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = x.falling_factorial_prec_val_ref(&n, prec);
        println!("({x_old:#x}).falling_factorial_prec_val_ref(&{n}, {prec}) = ({y:#x}, {o:?})");
    }
}

fn demo_big_exponent_float_falling_factorial_prec_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, prec) in big_exponent_float_natural_pochhammer_prec_gen()
        .get(gm, config)
        .filter(|(x, ..)| exponent_is_moderate(x))
        .take(limit)
    {
        let n_old = n.clone();
        println!(
            "(&{x}).falling_factorial_prec_ref_val({n_old}, {prec}) = {:?}",
            x.falling_factorial_prec_ref_val(n, prec)
        );
    }
}

fn demo_big_exponent_float_falling_factorial_prec_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, prec) in big_exponent_float_natural_pochhammer_prec_gen()
        .get(gm, config)
        .filter(|(x, ..)| exponent_is_moderate(x))
        .take(limit)
    {
        let n_old = n.clone();
        let (y, o) = x.falling_factorial_prec_ref_val(n, prec);
        println!("(&{x:#x}).falling_factorial_prec_ref_val({n_old}, {prec}) = ({y:#x}, {o:?})");
    }
}

fn demo_big_exponent_float_falling_factorial_prec_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, prec) in big_exponent_float_natural_pochhammer_prec_gen()
        .get(gm, config)
        .filter(|(x, ..)| exponent_is_moderate(x))
        .take(limit)
    {
        println!(
            "(&{x}).falling_factorial_prec_ref_ref(&{n}, {prec}) = {:?}",
            x.falling_factorial_prec_ref_ref(&n, prec)
        );
    }
}

fn demo_big_exponent_float_falling_factorial_prec_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, prec) in big_exponent_float_natural_pochhammer_prec_gen()
        .get(gm, config)
        .filter(|(x, ..)| exponent_is_moderate(x))
        .take(limit)
    {
        let (y, o) = x.falling_factorial_prec_ref_ref(&n, prec);
        println!("(&{x:#x}).falling_factorial_prec_ref_ref(&{n}, {prec}) = ({y:#x}, {o:?})");
    }
}

fn demo_big_exponent_float_falling_factorial_prec_extreme(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, prec) in big_exponent_float_natural_pochhammer_prec_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let n_old = n.clone();
        println!(
            "({x_old}).falling_factorial_prec({n_old}, {prec}) = {:?}",
            x.falling_factorial_prec(n, prec)
        );
    }
}

fn demo_big_exponent_float_falling_factorial_prec_extreme_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, prec) in big_exponent_float_natural_pochhammer_prec_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let n_old = n.clone();
        let (y, o) = x.falling_factorial_prec(n, prec);
        println!("({x_old:#x}).falling_factorial_prec({n_old}, {prec}) = ({y:#x}, {o:?})");
    }
}

fn demo_big_exponent_float_falling_factorial_prec_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, n, prec) in big_exponent_float_natural_pochhammer_prec_gen()
        .get(gm, config)
        .filter(|(x, ..)| exponent_is_moderate(x))
        .take(limit)
    {
        let x_old = x.clone();
        let o = x.falling_factorial_prec_assign(n.clone(), prec);
        println!("x := {x_old}; x.falling_factorial_prec_assign({n}, {prec}) = {o:?}; x = {x}");
    }
}

fn demo_big_exponent_float_falling_factorial_prec_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, n, prec) in big_exponent_float_natural_pochhammer_prec_gen()
        .get(gm, config)
        .filter(|(x, ..)| exponent_is_moderate(x))
        .take(limit)
    {
        let x_old = x.clone();
        let o = x.falling_factorial_prec_assign(n.clone(), prec);
        println!(
            "x := {x_old:#x}; x.falling_factorial_prec_assign({n}, {prec}) = {o:?}; x = {x:#x}"
        );
    }
}

fn demo_big_exponent_float_falling_factorial_prec_assign_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, n, prec) in big_exponent_float_natural_pochhammer_prec_gen()
        .get(gm, config)
        .filter(|(x, ..)| exponent_is_moderate(x))
        .take(limit)
    {
        let x_old = x.clone();
        let o = x.falling_factorial_prec_assign_ref(&n, prec);
        println!(
            "x := {x_old}; x.falling_factorial_prec_assign_ref(&{n}, {prec}) = {o:?}; x = {x}"
        );
    }
}

fn demo_big_exponent_float_falling_factorial_prec_assign_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, n, prec) in big_exponent_float_natural_pochhammer_prec_gen()
        .get(gm, config)
        .filter(|(x, ..)| exponent_is_moderate(x))
        .take(limit)
    {
        let x_old = x.clone();
        let o = x.falling_factorial_prec_assign_ref(&n, prec);
        println!(
            "x := {x_old:#x}; x.falling_factorial_prec_assign_ref(&{n}, {prec}) = {o:?}; x = {x:#x}"
        );
    }
}

fn demo_big_exponent_float_falling_factorial_rational_prec(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, prec) in rational_natural_pochhammer_prec_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let n_old = n.clone();
        println!(
            "BigExponentFloat::falling_factorial_rational_prec({x_old}, {n_old}, {prec}) = {:?}",
            BigExponentFloat::falling_factorial_rational_prec(x, n, prec)
        );
    }
}

fn demo_big_exponent_float_falling_factorial_rational_prec_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, prec) in rational_natural_pochhammer_prec_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let n_old = n.clone();
        let (y, o) = BigExponentFloat::falling_factorial_rational_prec(x, n, prec);
        println!(
            "BigExponentFloat::falling_factorial_rational_prec({x_old}, {n_old}, {prec}) \
            = ({y:#x}, {o:?})"
        );
    }
}

fn demo_big_exponent_float_falling_factorial_rational_prec_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, prec) in rational_natural_pochhammer_prec_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        println!(
            "BigExponentFloat::falling_factorial_rational_prec_val_ref({x_old}, &{n}, {prec}) = {:?}",
            BigExponentFloat::falling_factorial_rational_prec_val_ref(x, &n, prec)
        );
    }
}

fn demo_big_exponent_float_falling_factorial_rational_prec_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, prec) in rational_natural_pochhammer_prec_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = BigExponentFloat::falling_factorial_rational_prec_val_ref(x, &n, prec);
        println!(
            "BigExponentFloat::falling_factorial_rational_prec_val_ref({x_old}, &{n}, {prec}) \
            = ({y:#x}, {o:?})"
        );
    }
}

fn demo_big_exponent_float_falling_factorial_rational_prec_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, prec) in rational_natural_pochhammer_prec_gen()
        .get(gm, config)
        .take(limit)
    {
        let n_old = n.clone();
        println!(
            "BigExponentFloat::falling_factorial_rational_prec_ref_val(&{x}, {n_old}, {prec}) = {:?}",
            BigExponentFloat::falling_factorial_rational_prec_ref_val(&x, n, prec)
        );
    }
}

fn demo_big_exponent_float_falling_factorial_rational_prec_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, prec) in rational_natural_pochhammer_prec_gen()
        .get(gm, config)
        .take(limit)
    {
        let n_old = n.clone();
        let (y, o) = BigExponentFloat::falling_factorial_rational_prec_ref_val(&x, n, prec);
        println!(
            "BigExponentFloat::falling_factorial_rational_prec_ref_val(&{x}, {n_old}, {prec}) \
            = ({y:#x}, {o:?})"
        );
    }
}

fn demo_big_exponent_float_falling_factorial_rational_prec_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, prec) in rational_natural_pochhammer_prec_gen()
        .get(gm, config)
        .take(limit)
    {
        println!(
            "BigExponentFloat::falling_factorial_rational_prec_ref_ref(&{x}, &{n}, {prec}) = {:?}",
            BigExponentFloat::falling_factorial_rational_prec_ref_ref(&x, &n, prec)
        );
    }
}

fn demo_big_exponent_float_falling_factorial_rational_prec_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, prec) in rational_natural_pochhammer_prec_gen()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) = BigExponentFloat::falling_factorial_rational_prec_ref_ref(&x, &n, prec);
        println!(
            "BigExponentFloat::falling_factorial_rational_prec_ref_ref(&{x}, &{n}, {prec}) \
            = ({y:#x}, {o:?})"
        );
    }
}

fn demo_big_exponent_float_falling_factorial_rational_prec_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, prec, rm) in rational_natural_falling_factorial_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let n_old = n.clone();
        println!(
            "BigExponentFloat::falling_factorial_rational_prec_round({x_old}, {n_old}, {prec}, {rm}) \
            = {:?}",
            BigExponentFloat::falling_factorial_rational_prec_round(x, n, prec, rm)
        );
    }
}

fn demo_big_exponent_float_falling_factorial_rational_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, prec, rm) in rational_natural_falling_factorial_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let n_old = n.clone();
        let (y, o) = BigExponentFloat::falling_factorial_rational_prec_round(x, n, prec, rm);
        println!(
            "BigExponentFloat::falling_factorial_rational_prec_round({x_old}, {n_old}, {prec}, {rm}) \
            = ({y:#x}, {o:?})"
        );
    }
}

fn demo_big_exponent_float_falling_factorial_rational_prec_round_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, prec, rm) in rational_natural_falling_factorial_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        println!(
            "BigExponentFloat::falling_factorial_rational_prec_round_val_ref({x_old}, &{n}, {prec}, {rm}) \
            = {:?}",
            BigExponentFloat::falling_factorial_rational_prec_round_val_ref(x, &n, prec, rm)
        );
    }
}

fn demo_big_exponent_float_falling_factorial_rational_prec_round_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, prec, rm) in rational_natural_falling_factorial_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) =
            BigExponentFloat::falling_factorial_rational_prec_round_val_ref(x, &n, prec, rm);
        println!(
            "BigExponentFloat::falling_factorial_rational_prec_round_val_ref({x_old}, &{n}, {prec}, {rm}) \
            = ({y:#x}, {o:?})"
        );
    }
}

fn demo_big_exponent_float_falling_factorial_rational_prec_round_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, prec, rm) in rational_natural_falling_factorial_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let n_old = n.clone();
        println!(
            "BigExponentFloat::falling_factorial_rational_prec_round_ref_val(&{x}, {n_old}, {prec}, {rm}) \
            = {:?}",
            BigExponentFloat::falling_factorial_rational_prec_round_ref_val(&x, n, prec, rm)
        );
    }
}

fn demo_big_exponent_float_falling_factorial_rational_prec_round_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, prec, rm) in rational_natural_falling_factorial_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let n_old = n.clone();
        let (y, o) =
            BigExponentFloat::falling_factorial_rational_prec_round_ref_val(&x, n, prec, rm);
        println!(
            "BigExponentFloat::falling_factorial_rational_prec_round_ref_val(&{x}, {n_old}, {prec}, {rm}) \
            = ({y:#x}, {o:?})"
        );
    }
}

fn demo_big_exponent_float_falling_factorial_rational_prec_round_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, prec, rm) in rational_natural_falling_factorial_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        println!(
            "BigExponentFloat::falling_factorial_rational_prec_round_ref_ref(&{x}, &{n}, {prec}, {rm}) \
            = {:?}",
            BigExponentFloat::falling_factorial_rational_prec_round_ref_ref(&x, &n, prec, rm)
        );
    }
}

fn demo_big_exponent_float_falling_factorial_rational_prec_round_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, prec, rm) in rational_natural_falling_factorial_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) =
            BigExponentFloat::falling_factorial_rational_prec_round_ref_ref(&x, &n, prec, rm);
        println!(
            "BigExponentFloat::falling_factorial_rational_prec_round_ref_ref(&{x}, &{n}, {prec}, {rm}) \
            = ({y:#x}, {o:?})"
        );
    }
}

#[allow(clippy::no_effect, unused_must_use)]
fn benchmark_big_exponent_float_falling_factorial_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "BigExponentFloat.falling_factorial_prec_round(Natural, u64, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        big_exponent_float_natural_falling_factorial_prec_and_rm_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_3_bucketer("prec"),
        &mut [
            (
                "BigExponentFloat.falling_factorial_prec_round(Natural, u64, RoundingMode)",
                &mut |(x, n, prec, rm)| {
                    no_out!(x.falling_factorial_prec_round(n, prec, rm));
                },
            ),
            (
                "BigExponentFloat.falling_factorial_prec_round_val_ref(&Natural, u64, RoundingMode)",
                &mut |(x, n, prec, rm)| {
                    no_out!(x.falling_factorial_prec_round_val_ref(&n, prec, rm));
                },
            ),
            (
                "(&BigExponentFloat).falling_factorial_prec_round_ref_val(Natural, u64, RoundingMode)",
                &mut |(x, n, prec, rm)| {
                    no_out!(x.falling_factorial_prec_round_ref_val(n, prec, rm));
                },
            ),
            (
                "(&BigExponentFloat).falling_factorial_prec_round_ref_ref(&Natural, u64, RoundingMode)",
                &mut |(x, n, prec, rm)| {
                    no_out!(x.falling_factorial_prec_round_ref_ref(&n, prec, rm));
                },
            ),
        ],
    );
}

#[allow(clippy::no_effect, unused_must_use)]
fn benchmark_big_exponent_float_falling_factorial_prec_round_assign_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "BigExponentFloat.falling_factorial_prec_round_assign(Natural, u64, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        big_exponent_float_natural_falling_factorial_prec_and_rm_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_3_bucketer("prec"),
        &mut [
            (
                "BigExponentFloat.falling_factorial_prec_round_assign(Natural, u64, RoundingMode)",
                &mut |(mut x, n, prec, rm)| {
                    no_out!(x.falling_factorial_prec_round_assign(n, prec, rm));
                },
            ),
            (
                "BigExponentFloat.falling_factorial_prec_round_assign_ref(&Natural, u64, RoundingMode)",
                &mut |(mut x, n, prec, rm)| {
                    no_out!(x.falling_factorial_prec_round_assign_ref(&n, prec, rm));
                },
            ),
        ],
    );
}

#[allow(clippy::no_effect, unused_must_use)]
fn benchmark_big_exponent_float_falling_factorial_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "BigExponentFloat.falling_factorial_prec(Natural, u64)",
        BenchmarkType::EvaluationStrategy,
        big_exponent_float_natural_pochhammer_prec_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_3_bucketer("prec"),
        &mut [
            (
                "BigExponentFloat.falling_factorial_prec(Natural, u64)",
                &mut |(x, n, prec)| {
                    no_out!(x.falling_factorial_prec(n, prec));
                },
            ),
            (
                "BigExponentFloat.falling_factorial_prec_val_ref(&Natural, u64)",
                &mut |(x, n, prec)| {
                    no_out!(x.falling_factorial_prec_val_ref(&n, prec));
                },
            ),
            (
                "(&BigExponentFloat).falling_factorial_prec_ref_val(Natural, u64)",
                &mut |(x, n, prec)| {
                    no_out!(x.falling_factorial_prec_ref_val(n, prec));
                },
            ),
            (
                "(&BigExponentFloat).falling_factorial_prec_ref_ref(&Natural, u64)",
                &mut |(x, n, prec)| {
                    no_out!(x.falling_factorial_prec_ref_ref(&n, prec));
                },
            ),
        ],
    );
}

#[allow(clippy::no_effect, unused_must_use)]
fn benchmark_big_exponent_float_falling_factorial_prec_assign_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "BigExponentFloat.falling_factorial_prec_assign(Natural, u64)",
        BenchmarkType::EvaluationStrategy,
        big_exponent_float_natural_pochhammer_prec_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_3_bucketer("prec"),
        &mut [
            (
                "BigExponentFloat.falling_factorial_prec_assign(Natural, u64)",
                &mut |(mut x, n, prec)| {
                    no_out!(x.falling_factorial_prec_assign(n, prec));
                },
            ),
            (
                "BigExponentFloat.falling_factorial_prec_assign_ref(&Natural, u64)",
                &mut |(mut x, n, prec)| {
                    no_out!(x.falling_factorial_prec_assign_ref(&n, prec));
                },
            ),
        ],
    );
}

#[allow(clippy::no_effect, unused_must_use)]
fn benchmark_big_exponent_float_falling_factorial_rational_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "BigExponentFloat::falling_factorial_rational_prec(Rational, Natural, u64)",
        BenchmarkType::EvaluationStrategy,
        rational_natural_pochhammer_prec_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_3_bucketer("prec"),
        &mut [
            (
                "BigExponentFloat::falling_factorial_rational_prec(Rational, Natural, u64)",
                &mut |(x, n, prec)| {
                    no_out!(BigExponentFloat::falling_factorial_rational_prec(
                        x, n, prec
                    ));
                },
            ),
            (
                "BigExponentFloat::falling_factorial_rational_prec_val_ref(Rational, &Natural, u64)",
                &mut |(x, n, prec)| {
                    no_out!(BigExponentFloat::falling_factorial_rational_prec_val_ref(
                        x, &n, prec
                    ));
                },
            ),
            (
                "BigExponentFloat::falling_factorial_rational_prec_ref_val(&Rational, Natural, u64)",
                &mut |(x, n, prec)| {
                    no_out!(BigExponentFloat::falling_factorial_rational_prec_ref_val(
                        &x, n, prec
                    ));
                },
            ),
            (
                "BigExponentFloat::falling_factorial_rational_prec_ref_ref(&Rational, &Natural, u64)",
                &mut |(x, n, prec)| {
                    no_out!(BigExponentFloat::falling_factorial_rational_prec_ref_ref(
                        &x, &n, prec
                    ));
                },
            ),
        ],
    );
}

#[allow(clippy::no_effect, unused_must_use)]
fn benchmark_big_exponent_float_falling_factorial_rational_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "BigExponentFloat::falling_factorial_rational_prec_round(Rational, Natural, u64, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        rational_natural_falling_factorial_prec_and_rm_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_3_bucketer("prec"),
        &mut [
            (
                "BigExponentFloat::falling_factorial_rational_prec_round(Rational, Natural, u64, RoundingMode)",
                &mut |(x, n, prec, rm)| {
                    no_out!(BigExponentFloat::falling_factorial_rational_prec_round(
                        x, n, prec, rm
                    ));
                },
            ),
            (
                "BigExponentFloat::falling_factorial_rational_prec_round_val_ref(Rational, &Natural, u64, RoundingMode)",
                &mut |(x, n, prec, rm)| {
                    no_out!(
                        BigExponentFloat::falling_factorial_rational_prec_round_val_ref(
                            x, &n, prec, rm
                        )
                    );
                },
            ),
            (
                "BigExponentFloat::falling_factorial_rational_prec_round_ref_val(&Rational, Natural, u64, RoundingMode)",
                &mut |(x, n, prec, rm)| {
                    no_out!(
                        BigExponentFloat::falling_factorial_rational_prec_round_ref_val(
                            &x, n, prec, rm
                        )
                    );
                },
            ),
            (
                "BigExponentFloat::falling_factorial_rational_prec_round_ref_ref(&Rational, &Natural, u64, RoundingMode)",
                &mut |(x, n, prec, rm)| {
                    no_out!(
                        BigExponentFloat::falling_factorial_rational_prec_round_ref_ref(
                            &x, &n, prec, rm
                        )
                    );
                },
            ),
        ],
    );
}
