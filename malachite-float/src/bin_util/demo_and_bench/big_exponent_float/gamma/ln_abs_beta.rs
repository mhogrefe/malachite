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
use malachite_float::test_util::bench::bucketers::*;
use malachite_float::test_util::generators::*;
use malachite_float::{BigExponentFloat, Float};
use malachite_q::test_util::bench::bucketers::{
    quadruple_1_2_3_rational_rational_primitive_int_max_bit_bucketer,
    triple_rational_rational_primitive_int_max_bit_bucketer,
};
use malachite_q::test_util::generators::rational_rational_unsigned_triple_gen_var_2;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_big_exponent_float_ln_abs_beta_prec_round);
    register_demo!(
        runner,
        demo_big_exponent_float_ln_abs_beta_prec_round_extreme
    );
    register_demo!(
        runner,
        demo_big_exponent_float_ln_abs_beta_prec_round_val_ref
    );
    register_demo!(
        runner,
        demo_big_exponent_float_ln_abs_beta_prec_round_ref_val
    );
    register_demo!(
        runner,
        demo_big_exponent_float_ln_abs_beta_prec_round_ref_ref
    );
    register_demo!(
        runner,
        demo_big_exponent_float_ln_abs_beta_prec_round_assign
    );
    register_demo!(
        runner,
        demo_big_exponent_float_ln_abs_beta_prec_round_assign_ref
    );
    register_demo!(runner, demo_big_exponent_float_ln_abs_beta_prec_round_debug);
    register_demo!(
        runner,
        demo_big_exponent_float_ln_abs_beta_prec_round_extreme_debug
    );
    register_demo!(
        runner,
        demo_big_exponent_float_ln_abs_beta_prec_round_val_ref_debug
    );
    register_demo!(
        runner,
        demo_big_exponent_float_ln_abs_beta_prec_round_ref_val_debug
    );
    register_demo!(
        runner,
        demo_big_exponent_float_ln_abs_beta_prec_round_ref_ref_debug
    );
    register_demo!(
        runner,
        demo_big_exponent_float_ln_abs_beta_prec_round_assign_debug
    );
    register_demo!(
        runner,
        demo_big_exponent_float_ln_abs_beta_prec_round_assign_ref_debug
    );
    register_demo!(runner, demo_big_exponent_float_ln_abs_beta_prec);
    register_demo!(runner, demo_big_exponent_float_ln_abs_beta_prec_val_ref);
    register_demo!(runner, demo_big_exponent_float_ln_abs_beta_prec_ref_val);
    register_demo!(runner, demo_big_exponent_float_ln_abs_beta_prec_ref_ref);
    register_demo!(runner, demo_big_exponent_float_ln_abs_beta_prec_assign);
    register_demo!(runner, demo_big_exponent_float_ln_abs_beta_prec_assign_ref);
    register_demo!(runner, demo_big_exponent_float_ln_abs_beta_prec_debug);
    register_demo!(
        runner,
        demo_big_exponent_float_ln_abs_beta_prec_val_ref_debug
    );
    register_demo!(
        runner,
        demo_big_exponent_float_ln_abs_beta_prec_ref_val_debug
    );
    register_demo!(
        runner,
        demo_big_exponent_float_ln_abs_beta_prec_ref_ref_debug
    );
    register_demo!(
        runner,
        demo_big_exponent_float_ln_abs_beta_prec_assign_debug
    );
    register_demo!(
        runner,
        demo_big_exponent_float_ln_abs_beta_prec_assign_ref_debug
    );
    register_demo!(
        runner,
        demo_big_exponent_float_ln_abs_beta_rational_prec_round
    );
    register_demo!(
        runner,
        demo_big_exponent_float_ln_abs_beta_rational_prec_round_debug
    );
    register_demo!(runner, demo_big_exponent_float_ln_abs_beta_rational_prec);
    register_demo!(
        runner,
        demo_big_exponent_float_ln_abs_beta_rational_prec_debug
    );
    register_demo!(
        runner,
        demo_big_exponent_float_ln_abs_beta_big_exponent_float_rational_prec_round
    );
    register_demo!(
        runner,
        demo_big_exponent_float_ln_abs_beta_big_exponent_float_rational_prec_round_extreme
    );
    register_demo!(
        runner,
        demo_big_exponent_float_ln_abs_beta_big_exponent_float_rational_prec_round_debug
    );
    register_demo!(
        runner,
        demo_big_exponent_float_ln_abs_beta_big_exponent_float_rational_prec_round_extreme_debug
    );
    register_demo!(
        runner,
        demo_big_exponent_float_ln_abs_beta_big_exponent_float_rational_prec
    );
    register_demo!(
        runner,
        demo_big_exponent_float_ln_abs_beta_big_exponent_float_rational_prec_debug
    );

    register_bench!(
        runner,
        benchmark_big_exponent_float_ln_abs_beta_prec_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_big_exponent_float_ln_abs_beta_prec_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_big_exponent_float_ln_abs_beta_rational_prec_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_big_exponent_float_ln_abs_beta_rational_prec_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_big_exponent_float_ln_abs_beta_rational_prec_round_float_comparison
    );
    register_bench!(
        runner,
        benchmark_big_exponent_float_ln_abs_beta_big_exponent_float_rational_prec_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_big_exponent_float_ln_abs_beta_big_exponent_float_rational_prec_evaluation_strategy
    );
}

// The oracles need much time and memory if an exponent is very large or very small. The demos whose
// names contain `extreme` include such exponents.
fn exponent_is_moderate(x: &BigExponentFloat) -> bool {
    x.get_exponent().is_none_or(|e| (-1000..=1000).contains(e))
}

fn demo_big_exponent_float_ln_abs_beta_prec_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec, rm) in big_exponent_float_pair_ln_beta_prec_and_rm_gen()
        .get(gm, config)
        .filter(|(x, y, ..)| exponent_is_moderate(x) && exponent_is_moderate(y))
        .take(limit)
    {
        let (z, sign, o) = x.ln_abs_beta_prec_round_ref_ref(&y, prec, rm);
        println!("({x}).ln_abs_beta_prec_round({y}, {prec}, {rm}) = ({z}, {sign}, {o:?})");
    }
}

fn demo_big_exponent_float_ln_abs_beta_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, rm) in big_exponent_float_pair_ln_beta_prec_and_rm_gen()
        .get(gm, config)
        .filter(|(x, y, ..)| exponent_is_moderate(x) && exponent_is_moderate(y))
        .take(limit)
    {
        let (z, sign, o) = x.ln_abs_beta_prec_round_ref_ref(&y, prec, rm);
        println!("({x:#x}).ln_abs_beta_prec_round({y:#x}, {prec}, {rm}) = ({z:#x}, {sign}, {o:?})");
    }
}

fn demo_big_exponent_float_ln_abs_beta_prec(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec) in big_exponent_float_pair_beta_prec_gen()
        .get(gm, config)
        .filter(|(x, y, ..)| exponent_is_moderate(x) && exponent_is_moderate(y))
        .take(limit)
    {
        let (z, sign, o) = x.ln_abs_beta_prec_ref_ref(&y, prec);
        println!("({x}).ln_abs_beta_prec({y}, {prec}) = ({z}, {sign}, {o:?})");
    }
}

fn demo_big_exponent_float_ln_abs_beta_prec_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec) in big_exponent_float_pair_beta_prec_gen()
        .get(gm, config)
        .filter(|(x, y, ..)| exponent_is_moderate(x) && exponent_is_moderate(y))
        .take(limit)
    {
        let (z, sign, o) = x.ln_abs_beta_prec_ref_ref(&y, prec);
        println!("({x:#x}).ln_abs_beta_prec({y:#x}, {prec}) = ({z:#x}, {sign}, {o:?})");
    }
}

fn demo_big_exponent_float_ln_abs_beta_rational_prec_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, rm) in rational_rational_ln_beta_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, sign, o) =
            BigExponentFloat::ln_abs_beta_rational_prec_round_ref_ref(&x, &y, prec, rm);
        println!(
            "BigExponentFloat::ln_abs_beta_rational_prec_round({x}, {y}, {prec}, {rm}) = ({z}, {sign}, {o:?})"
        );
    }
}

fn demo_big_exponent_float_ln_abs_beta_rational_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, rm) in rational_rational_ln_beta_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, sign, o) =
            BigExponentFloat::ln_abs_beta_rational_prec_round_ref_ref(&x, &y, prec, rm);
        println!(
            "BigExponentFloat::ln_abs_beta_rational_prec_round({x}, {y}, {prec}, {rm}) = ({z:#x}, {sign}, {o:?})"
        );
    }
}

fn demo_big_exponent_float_ln_abs_beta_rational_prec(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec) in rational_rational_unsigned_triple_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let (z, sign, o) = BigExponentFloat::ln_abs_beta_rational_prec_ref_ref(&x, &y, prec);
        println!(
            "BigExponentFloat::ln_abs_beta_rational_prec({x}, {y}, {prec}) = ({z}, {sign}, {o:?})"
        );
    }
}

fn demo_big_exponent_float_ln_abs_beta_rational_prec_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec) in rational_rational_unsigned_triple_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let (z, sign, o) = BigExponentFloat::ln_abs_beta_rational_prec_ref_ref(&x, &y, prec);
        println!(
            "BigExponentFloat::ln_abs_beta_rational_prec({x}, {y}, {prec}) = ({z:#x}, {sign}, {o:?})"
        );
    }
}

fn demo_big_exponent_float_ln_abs_beta_big_exponent_float_rational_prec_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, rm) in big_exponent_float_rational_ln_beta_prec_and_rm_gen()
        .get(gm, config)
        .filter(|(x, ..)| exponent_is_moderate(x))
        .take(limit)
    {
        let (z, sign, o) =
            x.ln_abs_beta_big_exponent_float_rational_prec_round_ref_ref(&y, prec, rm);
        println!(
            "({x}).ln_abs_beta_big_exponent_float_rational_prec_round({y}, {prec}, {rm}) = ({z}, \
            {sign}, {o:?})"
        );
    }
}

fn demo_big_exponent_float_ln_abs_beta_big_exponent_float_rational_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, rm) in big_exponent_float_rational_ln_beta_prec_and_rm_gen()
        .get(gm, config)
        .filter(|(x, ..)| exponent_is_moderate(x))
        .take(limit)
    {
        let (z, sign, o) =
            x.ln_abs_beta_big_exponent_float_rational_prec_round_ref_ref(&y, prec, rm);
        println!(
            "({x:#x}).ln_abs_beta_big_exponent_float_rational_prec_round({y}, {prec}, {rm}) = ({z:#x}, \
            {sign}, {o:?})"
        );
    }
}

fn demo_big_exponent_float_ln_abs_beta_big_exponent_float_rational_prec(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec) in big_exponent_float_rational_unsigned_triple_gen_var_1()
        .get(gm, config)
        .filter(|(x, ..)| exponent_is_moderate(x))
        .take(limit)
    {
        let (z, sign, o) = x.ln_abs_beta_big_exponent_float_rational_prec_ref_ref(&y, prec);
        println!(
            "({x}).ln_abs_beta_big_exponent_float_rational_prec({y}, {prec}) = ({z}, {sign}, {o:?})"
        );
    }
}

fn demo_big_exponent_float_ln_abs_beta_big_exponent_float_rational_prec_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec) in big_exponent_float_rational_unsigned_triple_gen_var_1()
        .get(gm, config)
        .filter(|(x, ..)| exponent_is_moderate(x))
        .take(limit)
    {
        let (z, sign, o) = x.ln_abs_beta_big_exponent_float_rational_prec_ref_ref(&y, prec);
        println!(
            "({x:#x}).ln_abs_beta_big_exponent_float_rational_prec({y}, {prec}) = ({z:#x}, {sign}, {o:?})"
        );
    }
}

fn demo_big_exponent_float_ln_abs_beta_prec_val_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec) in big_exponent_float_pair_beta_prec_gen()
        .get(gm, config)
        .filter(|(x, y, ..)| exponent_is_moderate(x) && exponent_is_moderate(y))
        .take(limit)
    {
        let x_old = x.clone();
        println!(
            "({x_old}).ln_abs_beta_prec_val_ref(&{y}, {prec}) = {:?}",
            x.ln_abs_beta_prec_val_ref(&y, prec)
        );
    }
}

fn demo_big_exponent_float_ln_abs_beta_prec_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec) in big_exponent_float_pair_beta_prec_gen()
        .get(gm, config)
        .filter(|(x, y, ..)| exponent_is_moderate(x) && exponent_is_moderate(y))
        .take(limit)
    {
        let x_old = x.clone();
        let (z, sign, o) = x.ln_abs_beta_prec_val_ref(&y, prec);
        println!(
            "({x_old:#x}).ln_abs_beta_prec_val_ref(&{y:#x}, {prec}) = ({z:#x}, {sign}, {o:?})"
        );
    }
}

fn demo_big_exponent_float_ln_abs_beta_prec_ref_val(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec) in big_exponent_float_pair_beta_prec_gen()
        .get(gm, config)
        .filter(|(x, y, ..)| exponent_is_moderate(x) && exponent_is_moderate(y))
        .take(limit)
    {
        let y_old = y.clone();
        println!(
            "(&{x}).ln_abs_beta_prec_ref_val({y_old}, {prec}) = {:?}",
            x.ln_abs_beta_prec_ref_val(y, prec)
        );
    }
}

fn demo_big_exponent_float_ln_abs_beta_prec_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec) in big_exponent_float_pair_beta_prec_gen()
        .get(gm, config)
        .filter(|(x, y, ..)| exponent_is_moderate(x) && exponent_is_moderate(y))
        .take(limit)
    {
        let y_old = y.clone();
        let (z, sign, o) = x.ln_abs_beta_prec_ref_val(y, prec);
        println!(
            "(&{x:#x}).ln_abs_beta_prec_ref_val({y_old:#x}, {prec}) = ({z:#x}, {sign}, {o:?})"
        );
    }
}

fn demo_big_exponent_float_ln_abs_beta_prec_ref_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec) in big_exponent_float_pair_beta_prec_gen()
        .get(gm, config)
        .filter(|(x, y, ..)| exponent_is_moderate(x) && exponent_is_moderate(y))
        .take(limit)
    {
        println!(
            "(&{x}).ln_abs_beta_prec_ref_ref(&{y}, {prec}) = {:?}",
            x.ln_abs_beta_prec_ref_ref(&y, prec)
        );
    }
}

fn demo_big_exponent_float_ln_abs_beta_prec_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec) in big_exponent_float_pair_beta_prec_gen()
        .get(gm, config)
        .filter(|(x, y, ..)| exponent_is_moderate(x) && exponent_is_moderate(y))
        .take(limit)
    {
        let (z, sign, o) = x.ln_abs_beta_prec_ref_ref(&y, prec);
        println!("(&{x:#x}).ln_abs_beta_prec_ref_ref(&{y:#x}, {prec}) = ({z:#x}, {sign}, {o:?})");
    }
}

fn demo_big_exponent_float_ln_abs_beta_prec_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, y, prec) in big_exponent_float_pair_beta_prec_gen()
        .get(gm, config)
        .filter(|(x, y, ..)| exponent_is_moderate(x) && exponent_is_moderate(y))
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        x.ln_abs_beta_prec_assign(y, prec);
        println!("x := {x_old}; x.ln_abs_beta_prec_assign({y_old}, {prec}); x = {x}");
    }
}

fn demo_big_exponent_float_ln_abs_beta_prec_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, prec) in big_exponent_float_pair_beta_prec_gen()
        .get(gm, config)
        .filter(|(x, y, ..)| exponent_is_moderate(x) && exponent_is_moderate(y))
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let o = x.ln_abs_beta_prec_assign(y, prec);
        println!(
            "x := {x_old:#x}; x.ln_abs_beta_prec_assign({y_old:#x}, {prec}) = {o:?}; x = {x:#x}"
        );
    }
}

fn demo_big_exponent_float_ln_abs_beta_prec_assign_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, prec) in big_exponent_float_pair_beta_prec_gen()
        .get(gm, config)
        .filter(|(x, y, ..)| exponent_is_moderate(x) && exponent_is_moderate(y))
        .take(limit)
    {
        let x_old = x.clone();
        x.ln_abs_beta_prec_assign_ref(&y, prec);
        println!("x := {x_old}; x.ln_abs_beta_prec_assign({y}, {prec}); x = {x}");
    }
}

fn demo_big_exponent_float_ln_abs_beta_prec_assign_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, prec) in big_exponent_float_pair_beta_prec_gen()
        .get(gm, config)
        .filter(|(x, y, ..)| exponent_is_moderate(x) && exponent_is_moderate(y))
        .take(limit)
    {
        let x_old = x.clone();
        let o = x.ln_abs_beta_prec_assign_ref(&y, prec);
        println!("x := {x_old:#x}; x.ln_abs_beta_prec_assign({y:#x}, {prec}) = {o:?}; x = {x:#x}");
    }
}

fn demo_big_exponent_float_ln_abs_beta_prec_round_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, rm) in big_exponent_float_pair_ln_beta_prec_and_rm_gen()
        .get(gm, config)
        .filter(|(x, y, ..)| exponent_is_moderate(x) && exponent_is_moderate(y))
        .take(limit)
    {
        let x_old = x.clone();
        println!(
            "({x_old}).ln_abs_beta_prec_round(&{y}, {prec}, {rm}) = {:?}",
            x.ln_abs_beta_prec_round_val_ref(&y, prec, rm)
        );
    }
}

fn demo_big_exponent_float_ln_abs_beta_prec_round_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, rm) in big_exponent_float_pair_ln_beta_prec_and_rm_gen()
        .get(gm, config)
        .filter(|(x, y, ..)| exponent_is_moderate(x) && exponent_is_moderate(y))
        .take(limit)
    {
        let x_old = x.clone();
        let (z, sign, o) = x.ln_abs_beta_prec_round_val_ref(&y, prec, rm);
        println!(
            "({x_old:#x}).ln_abs_beta_prec_round_val_ref(&{y:#x}, {prec}, {rm}) = ({z:#x}, {sign}, {o:?})"
        );
    }
}

fn demo_big_exponent_float_ln_abs_beta_prec_round_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, rm) in big_exponent_float_pair_ln_beta_prec_and_rm_gen()
        .get(gm, config)
        .filter(|(x, y, ..)| exponent_is_moderate(x) && exponent_is_moderate(y))
        .take(limit)
    {
        let y_old = y.clone();
        println!(
            "(&{x}).ln_abs_beta_prec_round_ref_val({y_old}, {prec}, {rm}) = {:?}",
            x.ln_abs_beta_prec_round_ref_val(y, prec, rm)
        );
    }
}

fn demo_big_exponent_float_ln_abs_beta_prec_round_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, rm) in big_exponent_float_pair_ln_beta_prec_and_rm_gen()
        .get(gm, config)
        .filter(|(x, y, ..)| exponent_is_moderate(x) && exponent_is_moderate(y))
        .take(limit)
    {
        let y_old = y.clone();
        let (z, sign, o) = x.ln_abs_beta_prec_round_ref_val(y, prec, rm);
        println!(
            "(&{x:#x}).ln_abs_beta_prec_round_ref_val({y_old:#x}, {prec}, {rm}) = ({z:#x}, {sign}, {o:?})"
        );
    }
}

fn demo_big_exponent_float_ln_abs_beta_prec_round_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, rm) in big_exponent_float_pair_ln_beta_prec_and_rm_gen()
        .get(gm, config)
        .filter(|(x, y, ..)| exponent_is_moderate(x) && exponent_is_moderate(y))
        .take(limit)
    {
        println!(
            "({x}).ln_abs_beta_prec_round({y}, {prec}, {rm}) = {:?}",
            x.ln_abs_beta_prec_round_ref_ref(&y, prec, rm)
        );
    }
}

fn demo_big_exponent_float_ln_abs_beta_prec_round_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, rm) in big_exponent_float_pair_ln_beta_prec_and_rm_gen()
        .get(gm, config)
        .filter(|(x, y, ..)| exponent_is_moderate(x) && exponent_is_moderate(y))
        .take(limit)
    {
        let (z, sign, o) = x.ln_abs_beta_prec_round_ref_ref(&y, prec, rm);
        println!(
            "({x:#x}).ln_abs_beta_prec_round_ref_ref(&{y:#x}, {prec}, {rm}) = ({z:#x}, {sign}, {o:?})"
        );
    }
}

fn demo_big_exponent_float_ln_abs_beta_prec_round_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, prec, rm) in big_exponent_float_pair_ln_beta_prec_and_rm_gen()
        .get(gm, config)
        .filter(|(x, y, ..)| exponent_is_moderate(x) && exponent_is_moderate(y))
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let o = x.ln_abs_beta_prec_round_assign(y, prec, rm);
        println!("x := {x_old}; x.ln_abs_beta_prec_round({y_old}, {prec}, {rm}) = {o:?}; x = {x}");
    }
}

fn demo_big_exponent_float_ln_abs_beta_prec_round_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, prec, rm) in big_exponent_float_pair_ln_beta_prec_and_rm_gen()
        .get(gm, config)
        .filter(|(x, y, ..)| exponent_is_moderate(x) && exponent_is_moderate(y))
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let o = x.ln_abs_beta_prec_round_assign(y, prec, rm);
        println!(
            "x := {x_old:#x}; x.ln_abs_beta_prec_round({y_old:#x}, {prec}, {rm}) = {o:?}; x = {x:#x}"
        );
    }
}

fn demo_big_exponent_float_ln_abs_beta_prec_round_assign_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, prec, rm) in big_exponent_float_pair_ln_beta_prec_and_rm_gen()
        .get(gm, config)
        .filter(|(x, y, ..)| exponent_is_moderate(x) && exponent_is_moderate(y))
        .take(limit)
    {
        let x_old = x.clone();
        let o = x.ln_abs_beta_prec_round_assign_ref(&y, prec, rm);
        println!("x := {x_old}; x.ln_abs_beta_prec_round_ref(&{y}, {prec}, {rm}) = {o:?}; x = {x}");
    }
}

fn demo_big_exponent_float_ln_abs_beta_prec_round_assign_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, prec, rm) in big_exponent_float_pair_ln_beta_prec_and_rm_gen()
        .get(gm, config)
        .filter(|(x, y, ..)| exponent_is_moderate(x) && exponent_is_moderate(y))
        .take(limit)
    {
        let x_old = x.clone();
        let o = x.ln_abs_beta_prec_round_assign_ref(&y, prec, rm);
        println!(
            "x := {x_old:#x}; x.ln_abs_beta_prec_round_ref(&{y:#x}, {prec}, {rm}) = {o:?}; x = {x:#x}"
        );
    }
}

fn demo_big_exponent_float_ln_abs_beta_prec_round_extreme(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, rm) in big_exponent_float_pair_ln_beta_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, sign, o) = x.ln_abs_beta_prec_round_ref_ref(&y, prec, rm);
        println!("({x}).ln_abs_beta_prec_round({y}, {prec}, {rm}) = ({z}, {sign}, {o:?})");
    }
}

fn demo_big_exponent_float_ln_abs_beta_prec_round_extreme_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, rm) in big_exponent_float_pair_ln_beta_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, sign, o) = x.ln_abs_beta_prec_round_ref_ref(&y, prec, rm);
        println!("({x:#x}).ln_abs_beta_prec_round({y:#x}, {prec}, {rm}) = ({z:#x}, {sign}, {o:?})");
    }
}

fn demo_big_exponent_float_ln_abs_beta_big_exponent_float_rational_prec_round_extreme(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, rm) in big_exponent_float_rational_ln_beta_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, sign, o) =
            x.ln_abs_beta_big_exponent_float_rational_prec_round_ref_ref(&y, prec, rm);
        println!(
            "({x}).ln_abs_beta_big_exponent_float_rational_prec_round({y}, {prec}, {rm}) = ({z}, \
            {sign}, {o:?})"
        );
    }
}

fn demo_big_exponent_float_ln_abs_beta_big_exponent_float_rational_prec_round_extreme_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, rm) in big_exponent_float_rational_ln_beta_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, sign, o) =
            x.ln_abs_beta_big_exponent_float_rational_prec_round_ref_ref(&y, prec, rm);
        println!(
            "({x:#x}).ln_abs_beta_big_exponent_float_rational_prec_round({y}, {prec}, {rm}) = ({z:#x}, \
            {sign}, {o:?})"
        );
    }
}

fn benchmark_big_exponent_float_ln_abs_beta_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "BigExponentFloat.ln_abs_beta_prec_round(BigExponentFloat, u64, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        big_exponent_float_pair_ln_beta_prec_and_rm_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_2_3_big_exponent_float_max_complexity_bucketer("x", "y", "prec"),
        &mut [
            (
                "BigExponentFloat.ln_abs_beta_prec_round(BigExponentFloat, u64, RoundingMode)",
                &mut |(x, y, prec, rm)| {
                    no_out!(x.ln_abs_beta_prec_round(y, prec, rm));
                },
            ),
            (
                "BigExponentFloat.ln_abs_beta_prec_round_val_ref(&BigExponentFloat, u64, RoundingMode)",
                &mut |(x, y, prec, rm)| {
                    no_out!(x.ln_abs_beta_prec_round_val_ref(&y, prec, rm));
                },
            ),
            (
                "BigExponentFloat.ln_abs_beta_prec_round_ref_val(BigExponentFloat, u64, RoundingMode)",
                &mut |(x, y, prec, rm)| {
                    no_out!(x.ln_abs_beta_prec_round_ref_val(y, prec, rm));
                },
            ),
            (
                "BigExponentFloat.ln_abs_beta_prec_round_ref_ref(&BigExponentFloat, u64, RoundingMode)",
                &mut |(x, y, prec, rm)| {
                    no_out!(x.ln_abs_beta_prec_round_ref_ref(&y, prec, rm));
                },
            ),
            (
                "BigExponentFloat.ln_abs_beta_prec_round_assign(BigExponentFloat, u64, RoundingMode)",
                &mut |(mut x, y, prec, rm)| {
                    no_out!(x.ln_abs_beta_prec_round_assign(y, prec, rm));
                },
            ),
            (
                "BigExponentFloat.ln_abs_beta_prec_round_assign_ref(&BigExponentFloat, u64, RoundingMode)",
                &mut |(mut x, y, prec, rm)| {
                    no_out!(x.ln_abs_beta_prec_round_assign_ref(&y, prec, rm));
                },
            ),
        ],
    );
}

fn benchmark_big_exponent_float_ln_abs_beta_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "BigExponentFloat.ln_abs_beta_prec(BigExponentFloat, u64)",
        BenchmarkType::EvaluationStrategy,
        big_exponent_float_pair_beta_prec_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_2_3_big_exponent_float_max_complexity_bucketer("x", "y", "prec"),
        &mut [
            (
                "BigExponentFloat.ln_abs_beta_prec(BigExponentFloat, u64)",
                &mut |(x, y, prec)| {
                    no_out!(x.ln_abs_beta_prec(y, prec));
                },
            ),
            (
                "BigExponentFloat.ln_abs_beta_prec_val_ref(&BigExponentFloat, u64)",
                &mut |(x, y, prec)| {
                    no_out!(x.ln_abs_beta_prec_val_ref(&y, prec));
                },
            ),
            (
                "BigExponentFloat.ln_abs_beta_prec_ref_val(BigExponentFloat, u64)",
                &mut |(x, y, prec)| {
                    no_out!(x.ln_abs_beta_prec_ref_val(y, prec));
                },
            ),
            (
                "BigExponentFloat.ln_abs_beta_prec_ref_ref(&BigExponentFloat, u64)",
                &mut |(x, y, prec)| {
                    no_out!(x.ln_abs_beta_prec_ref_ref(&y, prec));
                },
            ),
            (
                "BigExponentFloat.ln_abs_beta_prec_assign(BigExponentFloat, u64)",
                &mut |(mut x, y, prec)| {
                    no_out!(x.ln_abs_beta_prec_assign(y, prec));
                },
            ),
            (
                "BigExponentFloat.ln_abs_beta_prec_assign_ref(&BigExponentFloat, u64)",
                &mut |(mut x, y, prec)| {
                    no_out!(x.ln_abs_beta_prec_assign_ref(&y, prec));
                },
            ),
        ],
    );
}

fn benchmark_big_exponent_float_ln_abs_beta_rational_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "BigExponentFloat::ln_abs_beta_rational_prec_round(Rational, Rational, u64, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        rational_rational_ln_beta_prec_and_rm_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_2_3_rational_rational_primitive_int_max_bit_bucketer("x", "y", "prec"),
        &mut [
            (
                "BigExponentFloat::ln_abs_beta_rational_prec_round(Rational, Rational, u64, RoundingMode)",
                &mut |(x, y, prec, rm)| {
                    no_out!(BigExponentFloat::ln_abs_beta_rational_prec_round(
                        x, y, prec, rm
                    ));
                },
            ),
            (
                "BigExponentFloat::ln_abs_beta_rational_prec_round_val_ref(Rational, &Rational, u64, RoundingMode)",
                &mut |(x, y, prec, rm)| {
                    no_out!(BigExponentFloat::ln_abs_beta_rational_prec_round_val_ref(
                        x, &y, prec, rm
                    ));
                },
            ),
            (
                "BigExponentFloat::ln_abs_beta_rational_prec_round_ref_val(&Rational, Rational, u64, RoundingMode)",
                &mut |(x, y, prec, rm)| {
                    no_out!(BigExponentFloat::ln_abs_beta_rational_prec_round_ref_val(
                        &x, y, prec, rm
                    ));
                },
            ),
            (
                "BigExponentFloat::ln_abs_beta_rational_prec_round_ref_ref(&Rational, &Rational, u64, RoundingMode)",
                &mut |(x, y, prec, rm)| {
                    no_out!(BigExponentFloat::ln_abs_beta_rational_prec_round_ref_ref(
                        &x, &y, prec, rm
                    ));
                },
            ),
        ],
    );
}

fn benchmark_big_exponent_float_ln_abs_beta_rational_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "BigExponentFloat::ln_abs_beta_rational_prec(Rational, Rational, u64)",
        BenchmarkType::EvaluationStrategy,
        rational_rational_unsigned_triple_gen_var_2().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_rational_rational_primitive_int_max_bit_bucketer("x", "y", "prec"),
        &mut [
            (
                "BigExponentFloat::ln_abs_beta_rational_prec(Rational, Rational, u64)",
                &mut |(x, y, prec)| {
                    no_out!(BigExponentFloat::ln_abs_beta_rational_prec(x, y, prec));
                },
            ),
            (
                "BigExponentFloat::ln_abs_beta_rational_prec_val_ref(Rational, &Rational, u64)",
                &mut |(x, y, prec)| {
                    no_out!(BigExponentFloat::ln_abs_beta_rational_prec_val_ref(
                        x, &y, prec
                    ));
                },
            ),
            (
                "BigExponentFloat::ln_abs_beta_rational_prec_ref_val(&Rational, Rational, u64)",
                &mut |(x, y, prec)| {
                    no_out!(BigExponentFloat::ln_abs_beta_rational_prec_ref_val(
                        &x, y, prec
                    ));
                },
            ),
            (
                "BigExponentFloat::ln_abs_beta_rational_prec_ref_ref(&Rational, &Rational, u64)",
                &mut |(x, y, prec)| {
                    no_out!(BigExponentFloat::ln_abs_beta_rational_prec_ref_ref(
                        &x, &y, prec
                    ));
                },
            ),
        ],
    );
}

fn benchmark_big_exponent_float_ln_abs_beta_rational_prec_round_float_comparison(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "BigExponentFloat::ln_abs_beta_rational_prec_round(&Rational, &Rational, u64, RoundingMode)",
        BenchmarkType::LibraryComparison,
        rational_rational_ln_beta_prec_and_rm_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_2_3_rational_rational_primitive_int_max_bit_bucketer("x", "y", "prec"),
        &mut [
            ("BigExponentFloat", &mut |(x, y, prec, rm)| {
                no_out!(BigExponentFloat::ln_abs_beta_rational_prec_round_ref_ref(
                    &x, &y, prec, rm
                ));
            }),
            ("Float", &mut |(x, y, prec, rm)| {
                no_out!(Float::ln_abs_beta_rational_prec_round_ref_ref(
                    &x, &y, prec, rm
                ));
            }),
        ],
    );
}

fn benchmark_big_exponent_float_ln_abs_beta_big_exponent_float_rational_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "BigExponentFloat.ln_abs_beta_big_exponent_float_rational_prec_round(Rational, u64, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        big_exponent_float_rational_ln_beta_prec_and_rm_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_2_3_big_exponent_float_rational_max_complexity_bucketer("x", "y", "prec"),
        &mut [
            (
                "BigExponentFloat.ln_abs_beta_big_exponent_float_rational_prec_round(Rational, u64, RoundingMode)",
                &mut |(x, y, prec, rm)| {
                    no_out!(x.ln_abs_beta_big_exponent_float_rational_prec_round(y, prec, rm));
                },
            ),
            (
                "BigExponentFloat.ln_abs_beta_big_exponent_float_rational_prec_round_val_ref(&Rational, u64, RoundingMode)",
                &mut |(x, y, prec, rm)| {
                    no_out!(
                        x.ln_abs_beta_big_exponent_float_rational_prec_round_val_ref(&y, prec, rm)
                    );
                },
            ),
            (
                "BigExponentFloat.ln_abs_beta_big_exponent_float_rational_prec_round_ref_val(Rational, u64, RoundingMode)",
                &mut |(x, y, prec, rm)| {
                    no_out!(
                        x.ln_abs_beta_big_exponent_float_rational_prec_round_ref_val(y, prec, rm)
                    );
                },
            ),
            (
                "BigExponentFloat.ln_abs_beta_big_exponent_float_rational_prec_round_ref_ref(&Rational, u64, RoundingMode)",
                &mut |(x, y, prec, rm)| {
                    no_out!(
                        x.ln_abs_beta_big_exponent_float_rational_prec_round_ref_ref(&y, prec, rm)
                    );
                },
            ),
            (
                "BigExponentFloat.ln_abs_beta_big_exponent_float_rational_prec_round_assign(Rational, u64, RoundingMode)",
                &mut |(mut x, y, prec, rm)| {
                    no_out!(
                        x.ln_abs_beta_big_exponent_float_rational_prec_round_assign(y, prec, rm)
                    );
                },
            ),
            (
                "BigExponentFloat.ln_abs_beta_big_exponent_float_rational_prec_round_assign_ref(&Rational, u64, RoundingMode)",
                &mut |(mut x, y, prec, rm)| {
                    no_out!(
                        x.ln_abs_beta_big_exponent_float_rational_prec_round_assign_ref(
                            &y, prec, rm
                        )
                    );
                },
            ),
        ],
    );
}

fn benchmark_big_exponent_float_ln_abs_beta_big_exponent_float_rational_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "BigExponentFloat.ln_abs_beta_big_exponent_float_rational_prec(Rational, u64)",
        BenchmarkType::EvaluationStrategy,
        big_exponent_float_rational_unsigned_triple_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_2_3_big_exponent_float_rational_max_complexity_bucketer("x", "y", "prec"),
        &mut [
            (
                "BigExponentFloat.ln_abs_beta_big_exponent_float_rational_prec(Rational, u64)",
                &mut |(x, y, prec)| {
                    no_out!(x.ln_abs_beta_big_exponent_float_rational_prec(y, prec));
                },
            ),
            (
                "BigExponentFloat.ln_abs_beta_big_exponent_float_rational_prec_val_ref(&Rational, u64)",
                &mut |(x, y, prec)| {
                    no_out!(x.ln_abs_beta_big_exponent_float_rational_prec_val_ref(&y, prec));
                },
            ),
            (
                "BigExponentFloat.ln_abs_beta_big_exponent_float_rational_prec_ref_val(Rational, u64)",
                &mut |(x, y, prec)| {
                    no_out!(x.ln_abs_beta_big_exponent_float_rational_prec_ref_val(y, prec));
                },
            ),
            (
                "BigExponentFloat.ln_abs_beta_big_exponent_float_rational_prec_ref_ref(&Rational, u64)",
                &mut |(x, y, prec)| {
                    no_out!(x.ln_abs_beta_big_exponent_float_rational_prec_ref_ref(&y, prec));
                },
            ),
            (
                "BigExponentFloat.ln_abs_beta_big_exponent_float_rational_prec_assign(Rational, u64)",
                &mut |(mut x, y, prec)| {
                    no_out!(x.ln_abs_beta_big_exponent_float_rational_prec_assign(y, prec));
                },
            ),
            (
                "BigExponentFloat.ln_abs_beta_big_exponent_float_rational_prec_assign_ref(&Rational, u64)",
                &mut |(mut x, y, prec)| {
                    no_out!(x.ln_abs_beta_big_exponent_float_rational_prec_assign_ref(&y, prec));
                },
            ),
        ],
    );
}
