// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::floats::PrimitiveFloat;
use malachite_base::num::conversion::traits::{ExactFrom, RoundingFrom};
use malachite_base::num::float::NiceFloat;
use malachite_base::num::number_theory::traits::{FallingFactorial, FallingFactorialAssign};
use malachite_base::test_util::bench::bucketers::{quadruple_3_bucketer, triple_3_bucketer};
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_float::float::number_theory::falling_factorial::{
    primitive_float_falling_factorial, primitive_float_falling_factorial_rational,
};
use malachite_float::test_util::bench::bucketers::{
    pair_float_natural_max_complexity_bucketer, triple_1_float_complexity_bucketer,
};
use malachite_float::test_util::generators::*;
use malachite_float::{ComparableFloat, ComparableFloatRef, Float};
use malachite_nz::test_util::bench::bucketers::pair_2_natural_bit_bucketer;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_float_falling_factorial);
    register_demo!(runner, demo_float_falling_factorial_debug);
    register_demo!(runner, demo_float_falling_factorial_val_ref);
    register_demo!(runner, demo_float_falling_factorial_val_ref_debug);
    register_demo!(runner, demo_float_falling_factorial_ref_val);
    register_demo!(runner, demo_float_falling_factorial_ref_val_debug);
    register_demo!(runner, demo_float_falling_factorial_ref_ref);
    register_demo!(runner, demo_float_falling_factorial_ref_ref_debug);
    register_demo!(runner, demo_float_falling_factorial_extreme);
    register_demo!(runner, demo_float_falling_factorial_extreme_debug);
    register_demo!(runner, demo_float_falling_factorial_assign);
    register_demo!(runner, demo_float_falling_factorial_assign_debug);
    register_demo!(runner, demo_float_falling_factorial_assign_ref);
    register_demo!(runner, demo_float_falling_factorial_assign_ref_debug);
    register_demo!(runner, demo_float_falling_factorial_prec);
    register_demo!(runner, demo_float_falling_factorial_prec_debug);
    register_demo!(runner, demo_float_falling_factorial_prec_val_ref);
    register_demo!(runner, demo_float_falling_factorial_prec_val_ref_debug);
    register_demo!(runner, demo_float_falling_factorial_prec_ref_val);
    register_demo!(runner, demo_float_falling_factorial_prec_ref_val_debug);
    register_demo!(runner, demo_float_falling_factorial_prec_ref_ref);
    register_demo!(runner, demo_float_falling_factorial_prec_ref_ref_debug);
    register_demo!(runner, demo_float_falling_factorial_prec_extreme);
    register_demo!(runner, demo_float_falling_factorial_prec_extreme_debug);
    register_demo!(runner, demo_float_falling_factorial_prec_assign);
    register_demo!(runner, demo_float_falling_factorial_prec_assign_debug);
    register_demo!(runner, demo_float_falling_factorial_prec_assign_ref);
    register_demo!(runner, demo_float_falling_factorial_prec_assign_ref_debug);
    register_demo!(runner, demo_float_falling_factorial_round);
    register_demo!(runner, demo_float_falling_factorial_round_debug);
    register_demo!(runner, demo_float_falling_factorial_round_val_ref);
    register_demo!(runner, demo_float_falling_factorial_round_val_ref_debug);
    register_demo!(runner, demo_float_falling_factorial_round_ref_val);
    register_demo!(runner, demo_float_falling_factorial_round_ref_val_debug);
    register_demo!(runner, demo_float_falling_factorial_round_ref_ref);
    register_demo!(runner, demo_float_falling_factorial_round_ref_ref_debug);
    register_demo!(runner, demo_float_falling_factorial_round_extreme);
    register_demo!(runner, demo_float_falling_factorial_round_extreme_debug);
    register_demo!(runner, demo_float_falling_factorial_round_assign);
    register_demo!(runner, demo_float_falling_factorial_round_assign_debug);
    register_demo!(runner, demo_float_falling_factorial_round_assign_ref);
    register_demo!(runner, demo_float_falling_factorial_round_assign_ref_debug);
    register_demo!(runner, demo_float_falling_factorial_prec_round);
    register_demo!(runner, demo_float_falling_factorial_prec_round_debug);
    register_demo!(runner, demo_float_falling_factorial_prec_round_val_ref);
    register_demo!(
        runner,
        demo_float_falling_factorial_prec_round_val_ref_debug
    );
    register_demo!(runner, demo_float_falling_factorial_prec_round_ref_val);
    register_demo!(
        runner,
        demo_float_falling_factorial_prec_round_ref_val_debug
    );
    register_demo!(runner, demo_float_falling_factorial_prec_round_ref_ref);
    register_demo!(
        runner,
        demo_float_falling_factorial_prec_round_ref_ref_debug
    );
    register_demo!(runner, demo_float_falling_factorial_prec_round_extreme);
    register_demo!(
        runner,
        demo_float_falling_factorial_prec_round_extreme_debug
    );
    register_demo!(runner, demo_float_falling_factorial_prec_round_assign);
    register_demo!(runner, demo_float_falling_factorial_prec_round_assign_debug);
    register_demo!(runner, demo_float_falling_factorial_prec_round_assign_ref);
    register_demo!(
        runner,
        demo_float_falling_factorial_prec_round_assign_ref_debug
    );
    register_demo!(runner, demo_falling_factorial_rational_prec);
    register_demo!(runner, demo_falling_factorial_rational_prec_debug);
    register_demo!(runner, demo_falling_factorial_rational_prec_val_ref);
    register_demo!(runner, demo_falling_factorial_rational_prec_val_ref_debug);
    register_demo!(runner, demo_falling_factorial_rational_prec_ref_val);
    register_demo!(runner, demo_falling_factorial_rational_prec_ref_val_debug);
    register_demo!(runner, demo_falling_factorial_rational_prec_ref_ref);
    register_demo!(runner, demo_falling_factorial_rational_prec_ref_ref_debug);
    register_demo!(runner, demo_falling_factorial_rational_prec_round);
    register_demo!(runner, demo_falling_factorial_rational_prec_round_debug);
    register_demo!(runner, demo_falling_factorial_rational_prec_round_val_ref);
    register_demo!(
        runner,
        demo_falling_factorial_rational_prec_round_val_ref_debug
    );
    register_demo!(runner, demo_falling_factorial_rational_prec_round_ref_val);
    register_demo!(
        runner,
        demo_falling_factorial_rational_prec_round_ref_val_debug
    );
    register_demo!(runner, demo_falling_factorial_rational_prec_round_ref_ref);
    register_demo!(
        runner,
        demo_falling_factorial_rational_prec_round_ref_ref_debug
    );
    register_primitive_float_demos!(runner, demo_primitive_float_falling_factorial);
    register_primitive_float_demos!(runner, demo_primitive_float_falling_factorial_rational);

    register_bench!(
        runner,
        benchmark_float_falling_factorial_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_float_falling_factorial_assign_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_float_falling_factorial_prec_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_float_falling_factorial_prec_assign_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_float_falling_factorial_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_float_falling_factorial_round_assign_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_float_falling_factorial_prec_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_float_falling_factorial_prec_round_assign_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_falling_factorial_rational_prec_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_falling_factorial_rational_prec_round_evaluation_strategy
    );
    register_primitive_float_benches!(runner, benchmark_primitive_float_falling_factorial);
    register_primitive_float_benches!(runner, benchmark_primitive_float_falling_factorial_rational);
}

fn demo_float_falling_factorial(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n) in float_natural_pochhammer_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let n_old = n.clone();
        println!(
            "falling_factorial({x_old}, {n_old}) = {}",
            x.falling_factorial(n)
        );
    }
}

fn demo_float_falling_factorial_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n) in float_natural_pochhammer_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let n_old = n.clone();
        println!(
            "falling_factorial({:#x}, {n_old}) = {:#x}",
            ComparableFloat(x_old),
            ComparableFloat(x.falling_factorial(n))
        );
    }
}

fn demo_float_falling_factorial_val_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n) in float_natural_pochhammer_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        println!(
            "falling_factorial({x_old}, &{n}) = {}",
            x.falling_factorial(&n)
        );
    }
}

fn demo_float_falling_factorial_val_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n) in float_natural_pochhammer_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        println!(
            "falling_factorial({:#x}, &{n}) = {:#x}",
            ComparableFloat(x_old),
            ComparableFloat(x.falling_factorial(&n))
        );
    }
}

fn demo_float_falling_factorial_ref_val(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n) in float_natural_pochhammer_gen().get(gm, config).take(limit) {
        let n_old = n.clone();
        println!(
            "falling_factorial(&{x}, {n_old}) = {}",
            (&x).falling_factorial(n)
        );
    }
}

fn demo_float_falling_factorial_ref_val_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n) in float_natural_pochhammer_gen().get(gm, config).take(limit) {
        let n_old = n.clone();
        println!(
            "falling_factorial(&{:#x}, {n_old}) = {:#x}",
            ComparableFloatRef(&x),
            ComparableFloat((&x).falling_factorial(n))
        );
    }
}

fn demo_float_falling_factorial_ref_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n) in float_natural_pochhammer_gen().get(gm, config).take(limit) {
        println!(
            "falling_factorial(&{x}, &{n}) = {}",
            (&x).falling_factorial(&n)
        );
    }
}

fn demo_float_falling_factorial_ref_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n) in float_natural_pochhammer_gen().get(gm, config).take(limit) {
        println!(
            "falling_factorial(&{:#x}, &{n}) = {:#x}",
            ComparableFloatRef(&x),
            ComparableFloat((&x).falling_factorial(&n))
        );
    }
}

fn demo_float_falling_factorial_extreme(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n) in float_natural_pochhammer_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let n_old = n.clone();
        println!(
            "falling_factorial({x_old}, {n_old}) = {}",
            x.falling_factorial(n)
        );
    }
}

fn demo_float_falling_factorial_extreme_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n) in float_natural_pochhammer_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let n_old = n.clone();
        println!(
            "falling_factorial({:#x}, {n_old}) = {:#x}",
            ComparableFloat(x_old),
            ComparableFloat(x.falling_factorial(n))
        );
    }
}

fn demo_float_falling_factorial_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, n) in float_natural_pochhammer_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        x.falling_factorial_assign(n.clone());
        println!("x := {x_old}; x.falling_factorial_assign({n}); x = {x}");
    }
}

fn demo_float_falling_factorial_assign_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, n) in float_natural_pochhammer_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        x.falling_factorial_assign(n.clone());
        println!(
            "x := {:#x}; x.falling_factorial_assign({n}); x = {:#x}",
            ComparableFloat(x_old),
            ComparableFloat(x)
        );
    }
}

fn demo_float_falling_factorial_assign_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, n) in float_natural_pochhammer_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        x.falling_factorial_assign(&n);
        println!("x := {x_old}; x.falling_factorial_assign(&{n}); x = {x}");
    }
}

fn demo_float_falling_factorial_assign_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, n) in float_natural_pochhammer_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        x.falling_factorial_assign(&n);
        println!(
            "x := {:#x}; x.falling_factorial_assign(&{n}); x = {:#x}",
            ComparableFloat(x_old),
            ComparableFloat(x)
        );
    }
}

fn demo_float_falling_factorial_prec(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, prec) in float_natural_pochhammer_prec_gen()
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

fn demo_float_falling_factorial_prec_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, prec) in float_natural_pochhammer_prec_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let n_old = n.clone();
        let (y, o) = x.falling_factorial_prec(n, prec);
        println!(
            "({:#x}).falling_factorial_prec({n_old}, {prec}) = ({:#x}, {o:?})",
            ComparableFloat(x_old),
            ComparableFloat(y)
        );
    }
}

fn demo_float_falling_factorial_prec_val_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, prec) in float_natural_pochhammer_prec_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        println!(
            "({x_old}).falling_factorial_prec_val_ref(&{n}, {prec}) = {:?}",
            x.falling_factorial_prec_val_ref(&n, prec)
        );
    }
}

fn demo_float_falling_factorial_prec_val_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, prec) in float_natural_pochhammer_prec_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = x.falling_factorial_prec_val_ref(&n, prec);
        println!(
            "({:#x}).falling_factorial_prec_val_ref(&{n}, {prec}) = ({:#x}, {o:?})",
            ComparableFloat(x_old),
            ComparableFloat(y)
        );
    }
}

fn demo_float_falling_factorial_prec_ref_val(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, prec) in float_natural_pochhammer_prec_gen()
        .get(gm, config)
        .take(limit)
    {
        let n_old = n.clone();
        println!(
            "(&{x}).falling_factorial_prec_ref_val({n_old}, {prec}) = {:?}",
            x.falling_factorial_prec_ref_val(n, prec)
        );
    }
}

fn demo_float_falling_factorial_prec_ref_val_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, prec) in float_natural_pochhammer_prec_gen()
        .get(gm, config)
        .take(limit)
    {
        let n_old = n.clone();
        let (y, o) = x.falling_factorial_prec_ref_val(n, prec);
        println!(
            "(&{:#x}).falling_factorial_prec_ref_val({n_old}, {prec}) = ({:#x}, {o:?})",
            ComparableFloatRef(&x),
            ComparableFloat(y)
        );
    }
}

fn demo_float_falling_factorial_prec_ref_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, prec) in float_natural_pochhammer_prec_gen()
        .get(gm, config)
        .take(limit)
    {
        println!(
            "(&{x}).falling_factorial_prec_ref_ref(&{n}, {prec}) = {:?}",
            x.falling_factorial_prec_ref_ref(&n, prec)
        );
    }
}

fn demo_float_falling_factorial_prec_ref_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, prec) in float_natural_pochhammer_prec_gen()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) = x.falling_factorial_prec_ref_ref(&n, prec);
        println!(
            "(&{:#x}).falling_factorial_prec_ref_ref(&{n}, {prec}) = ({:#x}, {o:?})",
            ComparableFloatRef(&x),
            ComparableFloat(y)
        );
    }
}

fn demo_float_falling_factorial_prec_extreme(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, prec) in float_natural_pochhammer_prec_gen_var_1()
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

fn demo_float_falling_factorial_prec_extreme_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, prec) in float_natural_pochhammer_prec_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let n_old = n.clone();
        let (y, o) = x.falling_factorial_prec(n, prec);
        println!(
            "({:#x}).falling_factorial_prec({n_old}, {prec}) = ({:#x}, {o:?})",
            ComparableFloat(x_old),
            ComparableFloat(y)
        );
    }
}

fn demo_float_falling_factorial_prec_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, n, prec) in float_natural_pochhammer_prec_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let o = x.falling_factorial_prec_assign(n.clone(), prec);
        println!("x := {x_old}; x.falling_factorial_prec_assign({n}, {prec}) = {o:?}; x = {x}");
    }
}

fn demo_float_falling_factorial_prec_assign_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, n, prec) in float_natural_pochhammer_prec_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let o = x.falling_factorial_prec_assign(n.clone(), prec);
        println!(
            "x := {:#x}; x.falling_factorial_prec_assign({n}, {prec}) = {o:?}; x = {:#x}",
            ComparableFloat(x_old),
            ComparableFloat(x)
        );
    }
}

fn demo_float_falling_factorial_prec_assign_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, n, prec) in float_natural_pochhammer_prec_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let o = x.falling_factorial_prec_assign_ref(&n, prec);
        println!(
            "x := {x_old}; x.falling_factorial_prec_assign_ref(&{n}, {prec}) = {o:?}; x = {x}"
        );
    }
}

fn demo_float_falling_factorial_prec_assign_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, n, prec) in float_natural_pochhammer_prec_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let o = x.falling_factorial_prec_assign_ref(&n, prec);
        println!(
            "x := {:#x}; x.falling_factorial_prec_assign_ref(&{n}, {prec}) = {o:?}; x = {:#x}",
            ComparableFloat(x_old),
            ComparableFloat(x)
        );
    }
}

fn demo_float_falling_factorial_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, rm) in float_natural_falling_factorial_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let n_old = n.clone();
        println!(
            "({x_old}).falling_factorial_round({n_old}, {rm}) = {:?}",
            x.falling_factorial_round(n, rm)
        );
    }
}

fn demo_float_falling_factorial_round_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, rm) in float_natural_falling_factorial_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let n_old = n.clone();
        let (y, o) = x.falling_factorial_round(n, rm);
        println!(
            "({:#x}).falling_factorial_round({n_old}, {rm}) = ({:#x}, {o:?})",
            ComparableFloat(x_old),
            ComparableFloat(y)
        );
    }
}

fn demo_float_falling_factorial_round_val_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, rm) in float_natural_falling_factorial_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        println!(
            "({x_old}).falling_factorial_round_val_ref(&{n}, {rm}) = {:?}",
            x.falling_factorial_round_val_ref(&n, rm)
        );
    }
}

fn demo_float_falling_factorial_round_val_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, rm) in float_natural_falling_factorial_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = x.falling_factorial_round_val_ref(&n, rm);
        println!(
            "({:#x}).falling_factorial_round_val_ref(&{n}, {rm}) = ({:#x}, {o:?})",
            ComparableFloat(x_old),
            ComparableFloat(y)
        );
    }
}

fn demo_float_falling_factorial_round_ref_val(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, rm) in float_natural_falling_factorial_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let n_old = n.clone();
        println!(
            "(&{x}).falling_factorial_round_ref_val({n_old}, {rm}) = {:?}",
            x.falling_factorial_round_ref_val(n, rm)
        );
    }
}

fn demo_float_falling_factorial_round_ref_val_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, rm) in float_natural_falling_factorial_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let n_old = n.clone();
        let (y, o) = x.falling_factorial_round_ref_val(n, rm);
        println!(
            "(&{:#x}).falling_factorial_round_ref_val({n_old}, {rm}) = ({:#x}, {o:?})",
            ComparableFloatRef(&x),
            ComparableFloat(y)
        );
    }
}

fn demo_float_falling_factorial_round_ref_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, rm) in float_natural_falling_factorial_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        println!(
            "(&{x}).falling_factorial_round_ref_ref(&{n}, {rm}) = {:?}",
            x.falling_factorial_round_ref_ref(&n, rm)
        );
    }
}

fn demo_float_falling_factorial_round_ref_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, rm) in float_natural_falling_factorial_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) = x.falling_factorial_round_ref_ref(&n, rm);
        println!(
            "(&{:#x}).falling_factorial_round_ref_ref(&{n}, {rm}) = ({:#x}, {o:?})",
            ComparableFloatRef(&x),
            ComparableFloat(y)
        );
    }
}

fn demo_float_falling_factorial_round_extreme(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, rm) in float_natural_falling_factorial_rm_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let n_old = n.clone();
        println!(
            "({x_old}).falling_factorial_round({n_old}, {rm}) = {:?}",
            x.falling_factorial_round(n, rm)
        );
    }
}

fn demo_float_falling_factorial_round_extreme_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, rm) in float_natural_falling_factorial_rm_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let n_old = n.clone();
        let (y, o) = x.falling_factorial_round(n, rm);
        println!(
            "({:#x}).falling_factorial_round({n_old}, {rm}) = ({:#x}, {o:?})",
            ComparableFloat(x_old),
            ComparableFloat(y)
        );
    }
}

fn demo_float_falling_factorial_round_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, n, rm) in float_natural_falling_factorial_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let o = x.falling_factorial_round_assign(n.clone(), rm);
        println!("x := {x_old}; x.falling_factorial_round_assign({n}, {rm}) = {o:?}; x = {x}");
    }
}

fn demo_float_falling_factorial_round_assign_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, n, rm) in float_natural_falling_factorial_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let o = x.falling_factorial_round_assign(n.clone(), rm);
        println!(
            "x := {:#x}; x.falling_factorial_round_assign({n}, {rm}) = {o:?}; x = {:#x}",
            ComparableFloat(x_old),
            ComparableFloat(x)
        );
    }
}

fn demo_float_falling_factorial_round_assign_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, n, rm) in float_natural_falling_factorial_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let o = x.falling_factorial_round_assign_ref(&n, rm);
        println!("x := {x_old}; x.falling_factorial_round_assign_ref(&{n}, {rm}) = {o:?}; x = {x}");
    }
}

fn demo_float_falling_factorial_round_assign_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, n, rm) in float_natural_falling_factorial_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let o = x.falling_factorial_round_assign_ref(&n, rm);
        println!(
            "x := {:#x}; x.falling_factorial_round_assign_ref(&{n}, {rm}) = {o:?}; x = {:#x}",
            ComparableFloat(x_old),
            ComparableFloat(x)
        );
    }
}

fn demo_float_falling_factorial_prec_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, prec, rm) in float_natural_falling_factorial_prec_and_rm_gen()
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

fn demo_float_falling_factorial_prec_round_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, prec, rm) in float_natural_falling_factorial_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let n_old = n.clone();
        let (y, o) = x.falling_factorial_prec_round(n, prec, rm);
        println!(
            "({:#x}).falling_factorial_prec_round({n_old}, {prec}, {rm}) = ({:#x}, {o:?})",
            ComparableFloat(x_old),
            ComparableFloat(y)
        );
    }
}

fn demo_float_falling_factorial_prec_round_val_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, prec, rm) in float_natural_falling_factorial_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        println!(
            "({x_old}).falling_factorial_prec_round_val_ref(&{n}, {prec}, {rm}) = {:?}",
            x.falling_factorial_prec_round_val_ref(&n, prec, rm)
        );
    }
}

fn demo_float_falling_factorial_prec_round_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, prec, rm) in float_natural_falling_factorial_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = x.falling_factorial_prec_round_val_ref(&n, prec, rm);
        println!(
            "({:#x}).falling_factorial_prec_round_val_ref(&{n}, {prec}, {rm}) = ({:#x}, {o:?})",
            ComparableFloat(x_old),
            ComparableFloat(y)
        );
    }
}

fn demo_float_falling_factorial_prec_round_ref_val(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, prec, rm) in float_natural_falling_factorial_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let n_old = n.clone();
        println!(
            "(&{x}).falling_factorial_prec_round_ref_val({n_old}, {prec}, {rm}) = {:?}",
            x.falling_factorial_prec_round_ref_val(n, prec, rm)
        );
    }
}

fn demo_float_falling_factorial_prec_round_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, prec, rm) in float_natural_falling_factorial_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let n_old = n.clone();
        let (y, o) = x.falling_factorial_prec_round_ref_val(n, prec, rm);
        println!(
            "(&{:#x}).falling_factorial_prec_round_ref_val({n_old}, {prec}, {rm}) = ({:#x}, {o:?})",
            ComparableFloatRef(&x),
            ComparableFloat(y)
        );
    }
}

fn demo_float_falling_factorial_prec_round_ref_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, prec, rm) in float_natural_falling_factorial_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        println!(
            "(&{x}).falling_factorial_prec_round_ref_ref(&{n}, {prec}, {rm}) = {:?}",
            x.falling_factorial_prec_round_ref_ref(&n, prec, rm)
        );
    }
}

fn demo_float_falling_factorial_prec_round_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, prec, rm) in float_natural_falling_factorial_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) = x.falling_factorial_prec_round_ref_ref(&n, prec, rm);
        println!(
            "(&{:#x}).falling_factorial_prec_round_ref_ref(&{n}, {prec}, {rm}) = ({:#x}, {o:?})",
            ComparableFloatRef(&x),
            ComparableFloat(y)
        );
    }
}

fn demo_float_falling_factorial_prec_round_extreme(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, prec, rm) in float_natural_falling_factorial_prec_and_rm_gen_var_1()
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

fn demo_float_falling_factorial_prec_round_extreme_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, prec, rm) in float_natural_falling_factorial_prec_and_rm_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let n_old = n.clone();
        let (y, o) = x.falling_factorial_prec_round(n, prec, rm);
        println!(
            "({:#x}).falling_factorial_prec_round({n_old}, {prec}, {rm}) = ({:#x}, {o:?})",
            ComparableFloat(x_old),
            ComparableFloat(y)
        );
    }
}

fn demo_float_falling_factorial_prec_round_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, n, prec, rm) in float_natural_falling_factorial_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let o = x.falling_factorial_prec_round_assign(n.clone(), prec, rm);
        println!(
            "x := {x_old}; x.falling_factorial_prec_round_assign({n}, {prec}, {rm}) = {o:?}; x = {x}"
        );
    }
}

fn demo_float_falling_factorial_prec_round_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, n, prec, rm) in float_natural_falling_factorial_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let o = x.falling_factorial_prec_round_assign(n.clone(), prec, rm);
        println!(
            "x := {:#x}; x.falling_factorial_prec_round_assign({n}, {prec}, {rm}) = {o:?}; x = {:#x}",
            ComparableFloat(x_old),
            ComparableFloat(x)
        );
    }
}

fn demo_float_falling_factorial_prec_round_assign_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, n, prec, rm) in float_natural_falling_factorial_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let o = x.falling_factorial_prec_round_assign_ref(&n, prec, rm);
        println!(
            "x := {x_old}; x.falling_factorial_prec_round_assign_ref(&{n}, {prec}, {rm}) = {o:?}; x = {x}"
        );
    }
}

fn demo_float_falling_factorial_prec_round_assign_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, n, prec, rm) in float_natural_falling_factorial_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let o = x.falling_factorial_prec_round_assign_ref(&n, prec, rm);
        println!(
            "x := {:#x}; x.falling_factorial_prec_round_assign_ref(&{n}, {prec}, {rm}) = {o:?}; x = {:#x}",
            ComparableFloat(x_old),
            ComparableFloat(x)
        );
    }
}

fn demo_falling_factorial_rational_prec(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, prec) in rational_natural_pochhammer_prec_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let n_old = n.clone();
        println!(
            "Float::falling_factorial_rational_prec({x_old}, {n_old}, {prec}) = {:?}",
            Float::falling_factorial_rational_prec(x, n, prec)
        );
    }
}

fn demo_falling_factorial_rational_prec_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, prec) in rational_natural_pochhammer_prec_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let n_old = n.clone();
        let (y, o) = Float::falling_factorial_rational_prec(x, n, prec);
        println!(
            "Float::falling_factorial_rational_prec({x_old}, {n_old}, {prec}) = ({:#x}, {o:?})",
            ComparableFloat(y)
        );
    }
}

fn demo_falling_factorial_rational_prec_val_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, prec) in rational_natural_pochhammer_prec_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        println!(
            "Float::falling_factorial_rational_prec_val_ref({x_old}, &{n}, {prec}) = {:?}",
            Float::falling_factorial_rational_prec_val_ref(x, &n, prec)
        );
    }
}

fn demo_falling_factorial_rational_prec_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, prec) in rational_natural_pochhammer_prec_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = Float::falling_factorial_rational_prec_val_ref(x, &n, prec);
        println!(
            "Float::falling_factorial_rational_prec_val_ref({x_old}, &{n}, {prec}) = ({:#x}, {o:?})",
            ComparableFloat(y)
        );
    }
}

fn demo_falling_factorial_rational_prec_ref_val(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, prec) in rational_natural_pochhammer_prec_gen()
        .get(gm, config)
        .take(limit)
    {
        let n_old = n.clone();
        println!(
            "Float::falling_factorial_rational_prec_ref_val(&{x}, {n_old}, {prec}) = {:?}",
            Float::falling_factorial_rational_prec_ref_val(&x, n, prec)
        );
    }
}

fn demo_falling_factorial_rational_prec_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, prec) in rational_natural_pochhammer_prec_gen()
        .get(gm, config)
        .take(limit)
    {
        let n_old = n.clone();
        let (y, o) = Float::falling_factorial_rational_prec_ref_val(&x, n, prec);
        println!(
            "Float::falling_factorial_rational_prec_ref_val(&{x}, {n_old}, {prec}) = ({:#x}, {o:?})",
            ComparableFloat(y)
        );
    }
}

fn demo_falling_factorial_rational_prec_ref_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, prec) in rational_natural_pochhammer_prec_gen()
        .get(gm, config)
        .take(limit)
    {
        println!(
            "Float::falling_factorial_rational_prec_ref_ref(&{x}, &{n}, {prec}) = {:?}",
            Float::falling_factorial_rational_prec_ref_ref(&x, &n, prec)
        );
    }
}

fn demo_falling_factorial_rational_prec_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, prec) in rational_natural_pochhammer_prec_gen()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) = Float::falling_factorial_rational_prec_ref_ref(&x, &n, prec);
        println!(
            "Float::falling_factorial_rational_prec_ref_ref(&{x}, &{n}, {prec}) = ({:#x}, {o:?})",
            ComparableFloat(y)
        );
    }
}

fn demo_falling_factorial_rational_prec_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, prec, rm) in rational_natural_falling_factorial_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let n_old = n.clone();
        println!(
            "Float::falling_factorial_rational_prec_round({x_old}, {n_old}, {prec}, {rm}) = {:?}",
            Float::falling_factorial_rational_prec_round(x, n, prec, rm)
        );
    }
}

fn demo_falling_factorial_rational_prec_round_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, prec, rm) in rational_natural_falling_factorial_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let n_old = n.clone();
        let (y, o) = Float::falling_factorial_rational_prec_round(x, n, prec, rm);
        println!(
            "Float::falling_factorial_rational_prec_round({x_old}, {n_old}, {prec}, {rm}) \
            = ({:#x}, {o:?})",
            ComparableFloat(y)
        );
    }
}

fn demo_falling_factorial_rational_prec_round_val_ref(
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
            "Float::falling_factorial_rational_prec_round_val_ref({x_old}, &{n}, {prec}, {rm}) = {:?}",
            Float::falling_factorial_rational_prec_round_val_ref(x, &n, prec, rm)
        );
    }
}

fn demo_falling_factorial_rational_prec_round_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, prec, rm) in rational_natural_falling_factorial_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = Float::falling_factorial_rational_prec_round_val_ref(x, &n, prec, rm);
        println!(
            "Float::falling_factorial_rational_prec_round_val_ref({x_old}, &{n}, {prec}, {rm}) \
            = ({:#x}, {o:?})",
            ComparableFloat(y)
        );
    }
}

fn demo_falling_factorial_rational_prec_round_ref_val(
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
            "Float::falling_factorial_rational_prec_round_ref_val(&{x}, {n_old}, {prec}, {rm}) = {:?}",
            Float::falling_factorial_rational_prec_round_ref_val(&x, n, prec, rm)
        );
    }
}

fn demo_falling_factorial_rational_prec_round_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, prec, rm) in rational_natural_falling_factorial_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let n_old = n.clone();
        let (y, o) = Float::falling_factorial_rational_prec_round_ref_val(&x, n, prec, rm);
        println!(
            "Float::falling_factorial_rational_prec_round_ref_val(&{x}, {n_old}, {prec}, {rm}) \
            = ({:#x}, {o:?})",
            ComparableFloat(y)
        );
    }
}

fn demo_falling_factorial_rational_prec_round_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, prec, rm) in rational_natural_falling_factorial_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        println!(
            "Float::falling_factorial_rational_prec_round_ref_ref(&{x}, &{n}, {prec}, {rm}) = {:?}",
            Float::falling_factorial_rational_prec_round_ref_ref(&x, &n, prec, rm)
        );
    }
}

fn demo_falling_factorial_rational_prec_round_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, prec, rm) in rational_natural_falling_factorial_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) = Float::falling_factorial_rational_prec_round_ref_ref(&x, &n, prec, rm);
        println!(
            "Float::falling_factorial_rational_prec_round_ref_ref(&{x}, &{n}, {prec}, {rm}) \
            = ({:#x}, {o:?})",
            ComparableFloat(y)
        );
    }
}

#[allow(clippy::type_repetition_in_bounds)]
fn demo_primitive_float_falling_factorial<T: PrimitiveFloat>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) where
    Float: From<T> + PartialOrd<T>,
    for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
{
    for (x, n) in primitive_float_natural_pochhammer_gen::<T>()
        .get(gm, config)
        .take(limit)
    {
        println!(
            "primitive_float_falling_factorial({}, &{n}) = {}",
            NiceFloat(x),
            NiceFloat(primitive_float_falling_factorial(x, &n))
        );
    }
}

#[allow(clippy::type_repetition_in_bounds)]
fn demo_primitive_float_falling_factorial_rational<T: PrimitiveFloat>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) where
    Float: PartialOrd<T>,
    for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
{
    for (x, n) in rational_natural_pochhammer_gen()
        .get(gm, config)
        .take(limit)
    {
        println!(
            "primitive_float_falling_factorial_rational(&{x}, &{n}) = {}",
            NiceFloat(primitive_float_falling_factorial_rational::<T>(&x, &n))
        );
    }
}

#[allow(clippy::no_effect, unused_must_use)]
fn benchmark_float_falling_factorial_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Float.falling_factorial(Natural)",
        BenchmarkType::EvaluationStrategy,
        float_natural_pochhammer_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_float_natural_max_complexity_bucketer("x", "n"),
        &mut [
            ("Float.falling_factorial(Natural)", &mut |(x, n)| {
                no_out!(x.falling_factorial(n));
            }),
            ("Float.falling_factorial(&Natural)", &mut |(x, n)| {
                no_out!(x.falling_factorial(&n));
            }),
            ("(&Float).falling_factorial(Natural)", &mut |(x, n)| {
                no_out!((&x).falling_factorial(n));
            }),
            ("(&Float).falling_factorial(&Natural)", &mut |(x, n)| {
                no_out!((&x).falling_factorial(&n));
            }),
        ],
    );
}

#[allow(clippy::no_effect, unused_must_use)]
fn benchmark_float_falling_factorial_assign_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Float.falling_factorial_assign(Natural)",
        BenchmarkType::EvaluationStrategy,
        float_natural_pochhammer_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_float_natural_max_complexity_bucketer("x", "n"),
        &mut [
            (
                "Float.falling_factorial_assign(Natural)",
                &mut |(mut x, n)| {
                    no_out!(x.falling_factorial_assign(n));
                },
            ),
            (
                "Float.falling_factorial_assign(&Natural)",
                &mut |(mut x, n)| {
                    no_out!(x.falling_factorial_assign(&n));
                },
            ),
        ],
    );
}

#[allow(clippy::no_effect, unused_must_use)]
fn benchmark_float_falling_factorial_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Float.falling_factorial_prec(Natural, u64)",
        BenchmarkType::EvaluationStrategy,
        float_natural_pochhammer_prec_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_3_bucketer("prec"),
        &mut [
            (
                "Float.falling_factorial_prec(Natural, u64)",
                &mut |(x, n, prec)| {
                    no_out!(x.falling_factorial_prec(n, prec));
                },
            ),
            (
                "Float.falling_factorial_prec_val_ref(&Natural, u64)",
                &mut |(x, n, prec)| {
                    no_out!(x.falling_factorial_prec_val_ref(&n, prec));
                },
            ),
            (
                "(&Float).falling_factorial_prec_ref_val(Natural, u64)",
                &mut |(x, n, prec)| {
                    no_out!(x.falling_factorial_prec_ref_val(n, prec));
                },
            ),
            (
                "(&Float).falling_factorial_prec_ref_ref(&Natural, u64)",
                &mut |(x, n, prec)| {
                    no_out!(x.falling_factorial_prec_ref_ref(&n, prec));
                },
            ),
        ],
    );
}

#[allow(clippy::no_effect, unused_must_use)]
fn benchmark_float_falling_factorial_prec_assign_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Float.falling_factorial_prec_assign(Natural, u64)",
        BenchmarkType::EvaluationStrategy,
        float_natural_pochhammer_prec_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_3_bucketer("prec"),
        &mut [
            (
                "Float.falling_factorial_prec_assign(Natural, u64)",
                &mut |(mut x, n, prec)| {
                    no_out!(x.falling_factorial_prec_assign(n, prec));
                },
            ),
            (
                "Float.falling_factorial_prec_assign_ref(&Natural, u64)",
                &mut |(mut x, n, prec)| {
                    no_out!(x.falling_factorial_prec_assign_ref(&n, prec));
                },
            ),
        ],
    );
}

#[allow(clippy::no_effect, unused_must_use)]
fn benchmark_float_falling_factorial_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Float.falling_factorial_round(Natural, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        float_natural_falling_factorial_rm_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_float_complexity_bucketer("x"),
        &mut [
            (
                "Float.falling_factorial_round(Natural, RoundingMode)",
                &mut |(x, n, rm)| {
                    no_out!(x.falling_factorial_round(n, rm));
                },
            ),
            (
                "Float.falling_factorial_round_val_ref(&Natural, RoundingMode)",
                &mut |(x, n, rm)| {
                    no_out!(x.falling_factorial_round_val_ref(&n, rm));
                },
            ),
            (
                "(&Float).falling_factorial_round_ref_val(Natural, RoundingMode)",
                &mut |(x, n, rm)| {
                    no_out!(x.falling_factorial_round_ref_val(n, rm));
                },
            ),
            (
                "(&Float).falling_factorial_round_ref_ref(&Natural, RoundingMode)",
                &mut |(x, n, rm)| {
                    no_out!(x.falling_factorial_round_ref_ref(&n, rm));
                },
            ),
        ],
    );
}

#[allow(clippy::no_effect, unused_must_use)]
fn benchmark_float_falling_factorial_round_assign_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Float.falling_factorial_round_assign(Natural, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        float_natural_falling_factorial_rm_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_float_complexity_bucketer("x"),
        &mut [
            (
                "Float.falling_factorial_round_assign(Natural, RoundingMode)",
                &mut |(mut x, n, rm)| {
                    no_out!(x.falling_factorial_round_assign(n, rm));
                },
            ),
            (
                "Float.falling_factorial_round_assign_ref(&Natural, RoundingMode)",
                &mut |(mut x, n, rm)| {
                    no_out!(x.falling_factorial_round_assign_ref(&n, rm));
                },
            ),
        ],
    );
}

#[allow(clippy::no_effect, unused_must_use)]
fn benchmark_float_falling_factorial_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Float.falling_factorial_prec_round(Natural, u64, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        float_natural_falling_factorial_prec_and_rm_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_3_bucketer("prec"),
        &mut [
            (
                "Float.falling_factorial_prec_round(Natural, u64, RoundingMode)",
                &mut |(x, n, prec, rm)| {
                    no_out!(x.falling_factorial_prec_round(n, prec, rm));
                },
            ),
            (
                "Float.falling_factorial_prec_round_val_ref(&Natural, u64, RoundingMode)",
                &mut |(x, n, prec, rm)| {
                    no_out!(x.falling_factorial_prec_round_val_ref(&n, prec, rm));
                },
            ),
            (
                "(&Float).falling_factorial_prec_round_ref_val(Natural, u64, RoundingMode)",
                &mut |(x, n, prec, rm)| {
                    no_out!(x.falling_factorial_prec_round_ref_val(n, prec, rm));
                },
            ),
            (
                "(&Float).falling_factorial_prec_round_ref_ref(&Natural, u64, RoundingMode)",
                &mut |(x, n, prec, rm)| {
                    no_out!(x.falling_factorial_prec_round_ref_ref(&n, prec, rm));
                },
            ),
        ],
    );
}

#[allow(clippy::no_effect, unused_must_use)]
fn benchmark_float_falling_factorial_prec_round_assign_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Float.falling_factorial_prec_round_assign(Natural, u64, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        float_natural_falling_factorial_prec_and_rm_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_3_bucketer("prec"),
        &mut [
            (
                "Float.falling_factorial_prec_round_assign(Natural, u64, RoundingMode)",
                &mut |(mut x, n, prec, rm)| {
                    no_out!(x.falling_factorial_prec_round_assign(n, prec, rm));
                },
            ),
            (
                "Float.falling_factorial_prec_round_assign_ref(&Natural, u64, RoundingMode)",
                &mut |(mut x, n, prec, rm)| {
                    no_out!(x.falling_factorial_prec_round_assign_ref(&n, prec, rm));
                },
            ),
        ],
    );
}

#[allow(clippy::no_effect, unused_must_use)]
fn benchmark_falling_factorial_rational_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Float::falling_factorial_rational_prec(Rational, Natural, u64)",
        BenchmarkType::EvaluationStrategy,
        rational_natural_pochhammer_prec_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_3_bucketer("prec"),
        &mut [
            (
                "Float::falling_factorial_rational_prec(Rational, Natural, u64)",
                &mut |(x, n, prec)| {
                    no_out!(Float::falling_factorial_rational_prec(x, n, prec));
                },
            ),
            (
                "Float::falling_factorial_rational_prec_val_ref(Rational, &Natural, u64)",
                &mut |(x, n, prec)| {
                    no_out!(Float::falling_factorial_rational_prec_val_ref(x, &n, prec));
                },
            ),
            (
                "Float::falling_factorial_rational_prec_ref_val(&Rational, Natural, u64)",
                &mut |(x, n, prec)| {
                    no_out!(Float::falling_factorial_rational_prec_ref_val(&x, n, prec));
                },
            ),
            (
                "Float::falling_factorial_rational_prec_ref_ref(&Rational, &Natural, u64)",
                &mut |(x, n, prec)| {
                    no_out!(Float::falling_factorial_rational_prec_ref_ref(&x, &n, prec));
                },
            ),
        ],
    );
}

#[allow(clippy::no_effect, unused_must_use)]
fn benchmark_falling_factorial_rational_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Float::falling_factorial_rational_prec_round(Rational, Natural, u64, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        rational_natural_falling_factorial_prec_and_rm_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_3_bucketer("prec"),
        &mut [
            (
                "Float::falling_factorial_rational_prec_round(Rational, Natural, u64, RoundingMode)",
                &mut |(x, n, prec, rm)| {
                    no_out!(Float::falling_factorial_rational_prec_round(x, n, prec, rm));
                },
            ),
            (
                "Float::falling_factorial_rational_prec_round_val_ref(Rational, &Natural, u64, RoundingMode)",
                &mut |(x, n, prec, rm)| {
                    no_out!(Float::falling_factorial_rational_prec_round_val_ref(
                        x, &n, prec, rm
                    ));
                },
            ),
            (
                "Float::falling_factorial_rational_prec_round_ref_val(&Rational, Natural, u64, RoundingMode)",
                &mut |(x, n, prec, rm)| {
                    no_out!(Float::falling_factorial_rational_prec_round_ref_val(
                        &x, n, prec, rm
                    ));
                },
            ),
            (
                "Float::falling_factorial_rational_prec_round_ref_ref(&Rational, &Natural, u64, RoundingMode)",
                &mut |(x, n, prec, rm)| {
                    no_out!(Float::falling_factorial_rational_prec_round_ref_ref(
                        &x, &n, prec, rm
                    ));
                },
            ),
        ],
    );
}

#[allow(clippy::no_effect, unused_must_use)]
#[allow(clippy::type_repetition_in_bounds)]
fn benchmark_primitive_float_falling_factorial<T: PrimitiveFloat>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) where
    Float: From<T> + PartialOrd<T>,
    for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
{
    run_benchmark(
        &format!(
            "primitive_float_falling_factorial::<{}>({}, &Natural)",
            T::NAME,
            T::NAME
        ),
        BenchmarkType::Single,
        primitive_float_natural_pochhammer_gen::<T>().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_2_natural_bit_bucketer("n"),
        &mut [("Malachite", &mut |(x, n)| {
            no_out!(primitive_float_falling_factorial(x, &n));
        })],
    );
}

#[allow(clippy::no_effect, unused_must_use)]
#[allow(clippy::type_repetition_in_bounds)]
fn benchmark_primitive_float_falling_factorial_rational<T: PrimitiveFloat>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) where
    Float: From<T> + PartialOrd<T>,
    for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
{
    run_benchmark(
        &format!(
            "primitive_float_falling_factorial_rational::<{}>(&Rational, &Natural)",
            T::NAME
        ),
        BenchmarkType::Single,
        rational_natural_pochhammer_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_2_natural_bit_bucketer("n"),
        &mut [("Malachite", &mut |(x, n)| {
            no_out!(primitive_float_falling_factorial_rational::<T>(&x, &n));
        })],
    );
}
