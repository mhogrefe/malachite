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
use malachite_base::num::gamma::traits::{LnAbsBeta, LnAbsBetaAssign};
use malachite_base::test_util::bench::bucketers::pair_max_primitive_float_bucketer;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::generators::primitive_float_pair_gen;
use malachite_base::test_util::runner::Runner;
use malachite_float::float::gamma::ln_abs_beta::{
    primitive_float_ln_abs_beta, primitive_float_ln_abs_beta_rational,
};
use malachite_float::test_util::bench::bucketers::{
    pair_float_max_complexity_bucketer, pair_float_rational_max_complexity_bucketer,
    quadruple_1_2_3_float_float_primitive_int_max_complexity_bucketer,
    quadruple_1_2_3_float_rational_primitive_int_max_complexity_bucketer,
    triple_1_2_float_max_complexity_bucketer, triple_1_2_float_rational_max_complexity_bucketer,
    triple_float_float_primitive_int_max_complexity_bucketer,
    triple_float_rational_primitive_int_max_complexity_bucketer,
};
use malachite_float::test_util::generators::*;
use malachite_float::{ComparableFloat, ComparableFloatRef, Float};
use malachite_q::test_util::bench::bucketers::{
    pair_rational_max_bit_bucketer,
    quadruple_1_2_3_rational_rational_primitive_int_max_bit_bucketer,
    triple_rational_rational_primitive_int_max_bit_bucketer,
};
use malachite_q::test_util::generators::{
    rational_pair_gen, rational_rational_unsigned_triple_gen_var_2,
};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_float_ln_abs_beta);
    register_demo!(runner, demo_float_ln_abs_beta_debug);
    register_demo!(runner, demo_float_ln_abs_beta_extreme);
    register_demo!(runner, demo_float_ln_abs_beta_extreme_debug);
    register_demo!(runner, demo_float_ln_abs_beta_val_ref);
    register_demo!(runner, demo_float_ln_abs_beta_val_ref_debug);
    register_demo!(runner, demo_float_ln_abs_beta_ref_val);
    register_demo!(runner, demo_float_ln_abs_beta_ref_val_debug);
    register_demo!(runner, demo_float_ln_abs_beta_ref_ref);
    register_demo!(runner, demo_float_ln_abs_beta_ref_ref_debug);
    register_demo!(runner, demo_float_ln_abs_beta_assign);
    register_demo!(runner, demo_float_ln_abs_beta_assign_debug);
    register_demo!(runner, demo_float_ln_abs_beta_assign_ref);
    register_demo!(runner, demo_float_ln_abs_beta_assign_ref_debug);
    register_demo!(runner, demo_float_ln_abs_beta_prec);
    register_demo!(runner, demo_float_ln_abs_beta_prec_debug);
    register_demo!(runner, demo_float_ln_abs_beta_prec_extreme);
    register_demo!(runner, demo_float_ln_abs_beta_prec_extreme_debug);
    register_demo!(runner, demo_float_ln_abs_beta_prec_val_ref);
    register_demo!(runner, demo_float_ln_abs_beta_prec_val_ref_debug);
    register_demo!(runner, demo_float_ln_abs_beta_prec_ref_val);
    register_demo!(runner, demo_float_ln_abs_beta_prec_ref_val_debug);
    register_demo!(runner, demo_float_ln_abs_beta_prec_ref_ref);
    register_demo!(runner, demo_float_ln_abs_beta_prec_ref_ref_debug);
    register_demo!(runner, demo_float_ln_abs_beta_prec_assign);
    register_demo!(runner, demo_float_ln_abs_beta_prec_assign_debug);
    register_demo!(runner, demo_float_ln_abs_beta_prec_assign_ref);
    register_demo!(runner, demo_float_ln_abs_beta_prec_assign_ref_debug);
    register_demo!(runner, demo_float_ln_abs_beta_round);
    register_demo!(runner, demo_float_ln_abs_beta_round_debug);
    register_demo!(runner, demo_float_ln_abs_beta_round_extreme);
    register_demo!(runner, demo_float_ln_abs_beta_round_extreme_debug);
    register_demo!(runner, demo_float_ln_abs_beta_round_val_ref);
    register_demo!(runner, demo_float_ln_abs_beta_round_val_ref_debug);
    register_demo!(runner, demo_float_ln_abs_beta_round_ref_val);
    register_demo!(runner, demo_float_ln_abs_beta_round_ref_val_debug);
    register_demo!(runner, demo_float_ln_abs_beta_round_ref_ref);
    register_demo!(runner, demo_float_ln_abs_beta_round_ref_ref_debug);
    register_demo!(runner, demo_float_ln_abs_beta_round_assign);
    register_demo!(runner, demo_float_ln_abs_beta_round_assign_debug);
    register_demo!(runner, demo_float_ln_abs_beta_round_assign_ref);
    register_demo!(runner, demo_float_ln_abs_beta_round_assign_ref_debug);
    register_demo!(runner, demo_float_ln_abs_beta_prec_round);
    register_demo!(runner, demo_float_ln_abs_beta_prec_round_debug);
    register_demo!(runner, demo_float_ln_abs_beta_prec_round_extreme);
    register_demo!(runner, demo_float_ln_abs_beta_prec_round_extreme_debug);
    register_demo!(runner, demo_float_ln_abs_beta_prec_round_val_ref);
    register_demo!(runner, demo_float_ln_abs_beta_prec_round_val_ref_debug);
    register_demo!(runner, demo_float_ln_abs_beta_prec_round_ref_val);
    register_demo!(runner, demo_float_ln_abs_beta_prec_round_ref_val_debug);
    register_demo!(runner, demo_float_ln_abs_beta_prec_round_ref_ref);
    register_demo!(runner, demo_float_ln_abs_beta_prec_round_ref_ref_debug);
    register_demo!(runner, demo_float_ln_abs_beta_prec_round_assign);
    register_demo!(runner, demo_float_ln_abs_beta_prec_round_assign_debug);
    register_demo!(runner, demo_float_ln_abs_beta_prec_round_assign_ref);
    register_demo!(runner, demo_float_ln_abs_beta_prec_round_assign_ref_debug);
    register_primitive_float_demos!(runner, demo_primitive_float_ln_abs_beta);
    register_demo!(runner, demo_ln_abs_beta_rational_prec);
    register_demo!(runner, demo_ln_abs_beta_rational_prec_debug);
    register_demo!(runner, demo_ln_abs_beta_rational_prec_val_ref);
    register_demo!(runner, demo_ln_abs_beta_rational_prec_val_ref_debug);
    register_demo!(runner, demo_ln_abs_beta_rational_prec_ref_val);
    register_demo!(runner, demo_ln_abs_beta_rational_prec_ref_val_debug);
    register_demo!(runner, demo_ln_abs_beta_rational_prec_ref_ref);
    register_demo!(runner, demo_ln_abs_beta_rational_prec_ref_ref_debug);
    register_demo!(runner, demo_ln_abs_beta_rational_prec_round);
    register_demo!(runner, demo_ln_abs_beta_rational_prec_round_debug);
    register_demo!(runner, demo_ln_abs_beta_rational_prec_round_val_ref);
    register_demo!(runner, demo_ln_abs_beta_rational_prec_round_val_ref_debug);
    register_demo!(runner, demo_ln_abs_beta_rational_prec_round_ref_val);
    register_demo!(runner, demo_ln_abs_beta_rational_prec_round_ref_val_debug);
    register_demo!(runner, demo_ln_abs_beta_rational_prec_round_ref_ref);
    register_demo!(runner, demo_ln_abs_beta_rational_prec_round_ref_ref_debug);
    register_primitive_float_demos!(runner, demo_primitive_float_ln_abs_beta_rational);

    register_bench!(runner, benchmark_float_ln_abs_beta_evaluation_strategy);
    register_bench!(
        runner,
        benchmark_float_ln_abs_beta_assign_evaluation_strategy
    );
    register_bench!(runner, benchmark_float_ln_abs_beta_prec_evaluation_strategy);
    register_bench!(
        runner,
        benchmark_float_ln_abs_beta_prec_assign_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_float_ln_abs_beta_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_float_ln_abs_beta_round_assign_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_float_ln_abs_beta_prec_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_float_ln_abs_beta_prec_round_assign_evaluation_strategy
    );
    register_primitive_float_benches!(runner, benchmark_primitive_float_ln_abs_beta);
    register_bench!(
        runner,
        benchmark_ln_abs_beta_rational_prec_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_ln_abs_beta_rational_prec_round_evaluation_strategy
    );
    register_primitive_float_benches!(runner, benchmark_primitive_float_ln_abs_beta_rational);
    register_demo!(runner, demo_float_ln_abs_beta_float_rational);
    register_demo!(runner, demo_float_ln_abs_beta_float_rational_debug);
    register_demo!(runner, demo_float_ln_abs_beta_float_rational_extreme);
    register_demo!(runner, demo_float_ln_abs_beta_float_rational_extreme_debug);
    register_demo!(runner, demo_float_ln_abs_beta_float_rational_val_ref);
    register_demo!(runner, demo_float_ln_abs_beta_float_rational_val_ref_debug);
    register_demo!(runner, demo_float_ln_abs_beta_float_rational_ref_val);
    register_demo!(runner, demo_float_ln_abs_beta_float_rational_ref_val_debug);
    register_demo!(runner, demo_float_ln_abs_beta_float_rational_ref_ref);
    register_demo!(runner, demo_float_ln_abs_beta_float_rational_ref_ref_debug);
    register_demo!(runner, demo_float_ln_abs_beta_float_rational_assign);
    register_demo!(runner, demo_float_ln_abs_beta_float_rational_assign_debug);
    register_demo!(runner, demo_float_ln_abs_beta_float_rational_assign_ref);
    register_demo!(
        runner,
        demo_float_ln_abs_beta_float_rational_assign_ref_debug
    );
    register_demo!(runner, demo_float_ln_abs_beta_float_rational_prec);
    register_demo!(runner, demo_float_ln_abs_beta_float_rational_prec_debug);
    register_demo!(runner, demo_float_ln_abs_beta_float_rational_prec_extreme);
    register_demo!(
        runner,
        demo_float_ln_abs_beta_float_rational_prec_extreme_debug
    );
    register_demo!(runner, demo_float_ln_abs_beta_float_rational_prec_val_ref);
    register_demo!(
        runner,
        demo_float_ln_abs_beta_float_rational_prec_val_ref_debug
    );
    register_demo!(runner, demo_float_ln_abs_beta_float_rational_prec_ref_val);
    register_demo!(
        runner,
        demo_float_ln_abs_beta_float_rational_prec_ref_val_debug
    );
    register_demo!(runner, demo_float_ln_abs_beta_float_rational_prec_ref_ref);
    register_demo!(
        runner,
        demo_float_ln_abs_beta_float_rational_prec_ref_ref_debug
    );
    register_demo!(runner, demo_float_ln_abs_beta_float_rational_prec_assign);
    register_demo!(
        runner,
        demo_float_ln_abs_beta_float_rational_prec_assign_debug
    );
    register_demo!(
        runner,
        demo_float_ln_abs_beta_float_rational_prec_assign_ref
    );
    register_demo!(
        runner,
        demo_float_ln_abs_beta_float_rational_prec_assign_ref_debug
    );
    register_demo!(runner, demo_float_ln_abs_beta_float_rational_round);
    register_demo!(runner, demo_float_ln_abs_beta_float_rational_round_debug);
    register_demo!(runner, demo_float_ln_abs_beta_float_rational_round_val_ref);
    register_demo!(
        runner,
        demo_float_ln_abs_beta_float_rational_round_val_ref_debug
    );
    register_demo!(runner, demo_float_ln_abs_beta_float_rational_round_ref_val);
    register_demo!(
        runner,
        demo_float_ln_abs_beta_float_rational_round_ref_val_debug
    );
    register_demo!(runner, demo_float_ln_abs_beta_float_rational_round_ref_ref);
    register_demo!(
        runner,
        demo_float_ln_abs_beta_float_rational_round_ref_ref_debug
    );
    register_demo!(runner, demo_float_ln_abs_beta_float_rational_round_assign);
    register_demo!(
        runner,
        demo_float_ln_abs_beta_float_rational_round_assign_debug
    );
    register_demo!(
        runner,
        demo_float_ln_abs_beta_float_rational_round_assign_ref
    );
    register_demo!(
        runner,
        demo_float_ln_abs_beta_float_rational_round_assign_ref_debug
    );
    register_demo!(runner, demo_float_ln_abs_beta_float_rational_prec_round);
    register_demo!(
        runner,
        demo_float_ln_abs_beta_float_rational_prec_round_debug
    );
    register_demo!(
        runner,
        demo_float_ln_abs_beta_float_rational_prec_round_extreme
    );
    register_demo!(
        runner,
        demo_float_ln_abs_beta_float_rational_prec_round_extreme_debug
    );
    register_demo!(
        runner,
        demo_float_ln_abs_beta_float_rational_prec_round_val_ref
    );
    register_demo!(
        runner,
        demo_float_ln_abs_beta_float_rational_prec_round_val_ref_debug
    );
    register_demo!(
        runner,
        demo_float_ln_abs_beta_float_rational_prec_round_ref_val
    );
    register_demo!(
        runner,
        demo_float_ln_abs_beta_float_rational_prec_round_ref_val_debug
    );
    register_demo!(
        runner,
        demo_float_ln_abs_beta_float_rational_prec_round_ref_ref
    );
    register_demo!(
        runner,
        demo_float_ln_abs_beta_float_rational_prec_round_ref_ref_debug
    );
    register_demo!(
        runner,
        demo_float_ln_abs_beta_float_rational_prec_round_assign
    );
    register_demo!(
        runner,
        demo_float_ln_abs_beta_float_rational_prec_round_assign_debug
    );
    register_demo!(
        runner,
        demo_float_ln_abs_beta_float_rational_prec_round_assign_ref
    );
    register_demo!(
        runner,
        demo_float_ln_abs_beta_float_rational_prec_round_assign_ref_debug
    );
    register_bench!(
        runner,
        benchmark_float_ln_abs_beta_float_rational_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_float_ln_abs_beta_float_rational_prec_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_float_ln_abs_beta_float_rational_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_float_ln_abs_beta_float_rational_prec_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_float_ln_abs_beta_float_rational_prec_round_assign_evaluation_strategy
    );
}

fn demo_float_ln_abs_beta(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y) in float_pair_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let y_old = y.clone();
        let (z, sign) = x.ln_abs_beta(y);
        println!("ln_abs_beta({x_old}, {y_old}) = ({z}, {sign})");
    }
}

fn demo_float_ln_abs_beta_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y) in float_pair_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let y_old = y.clone();
        let (z, sign) = x.ln_abs_beta(y);
        println!(
            "ln_abs_beta({:#x}, {:#x}) = ({:#x}, {sign})",
            ComparableFloat(x_old),
            ComparableFloat(y_old),
            ComparableFloat(z)
        );
    }
}

fn demo_float_ln_abs_beta_extreme(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y) in float_pair_gen_var_10().get(gm, config).take(limit) {
        let x_old = x.clone();
        let y_old = y.clone();
        let (z, sign) = x.ln_abs_beta(y);
        println!("ln_abs_beta({x_old}, {y_old}) = ({z}, {sign})");
    }
}

fn demo_float_ln_abs_beta_extreme_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y) in float_pair_gen_var_10().get(gm, config).take(limit) {
        let x_old = x.clone();
        let y_old = y.clone();
        let (z, sign) = x.ln_abs_beta(y);
        println!(
            "ln_abs_beta({:#x}, {:#x}) = ({:#x}, {sign})",
            ComparableFloat(x_old),
            ComparableFloat(y_old),
            ComparableFloat(z)
        );
    }
}

fn demo_float_ln_abs_beta_val_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y) in float_pair_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (z, sign) = x.ln_abs_beta(&y);
        println!("ln_abs_beta({x_old}, &{y}) = ({z}, {sign})");
    }
}

fn demo_float_ln_abs_beta_val_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y) in float_pair_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (z, sign) = x.ln_abs_beta(&y);
        println!(
            "ln_abs_beta({:#x}, &{:#x}) = ({:#x}, {sign})",
            ComparableFloat(x_old),
            ComparableFloatRef(&y),
            ComparableFloat(z)
        );
    }
}

fn demo_float_ln_abs_beta_ref_val(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y) in float_pair_gen().get(gm, config).take(limit) {
        let y_old = y.clone();
        let (z, sign) = (&x).ln_abs_beta(y);
        println!("ln_abs_beta(&{x}, {y_old}) = ({z}, {sign})");
    }
}

fn demo_float_ln_abs_beta_ref_val_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y) in float_pair_gen().get(gm, config).take(limit) {
        let y_old = y.clone();
        let (z, sign) = (&x).ln_abs_beta(y);
        println!(
            "ln_abs_beta(&{:#x}, {:#x}) = ({:#x}, {sign})",
            ComparableFloatRef(&x),
            ComparableFloat(y_old),
            ComparableFloat(z)
        );
    }
}

fn demo_float_ln_abs_beta_ref_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y) in float_pair_gen().get(gm, config).take(limit) {
        let (z, sign) = (&x).ln_abs_beta(&y);
        println!("ln_abs_beta(&{x}, &{y}) = ({z}, {sign})");
    }
}

fn demo_float_ln_abs_beta_ref_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y) in float_pair_gen().get(gm, config).take(limit) {
        let (z, sign) = (&x).ln_abs_beta(&y);
        println!(
            "ln_abs_beta(&{:#x}, &{:#x}) = ({:#x}, {sign})",
            ComparableFloatRef(&x),
            ComparableFloatRef(&y),
            ComparableFloat(z)
        );
    }
}

fn demo_float_ln_abs_beta_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, y) in float_pair_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let sign = x.ln_abs_beta_assign(y.clone());
        println!("x := {x_old}; x.ln_abs_beta_assign({y}) = {sign}; x = {x}");
    }
}

fn demo_float_ln_abs_beta_assign_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, y) in float_pair_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let sign = x.ln_abs_beta_assign(y.clone());
        println!(
            "x := {:#x}; x.ln_abs_beta_assign({:#x}) = {sign}; x = {:#x}",
            ComparableFloat(x_old),
            ComparableFloat(y),
            ComparableFloat(x)
        );
    }
}

fn demo_float_ln_abs_beta_assign_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, y) in float_pair_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let sign = x.ln_abs_beta_assign(&y);
        println!("x := {x_old}; x.ln_abs_beta_assign(&{y}) = {sign}; x = {x}");
    }
}

fn demo_float_ln_abs_beta_assign_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, y) in float_pair_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let sign = x.ln_abs_beta_assign(&y);
        println!(
            "x := {:#x}; x.ln_abs_beta_assign(&{:#x}) = {sign}; x = {:#x}",
            ComparableFloat(x_old),
            ComparableFloat(y),
            ComparableFloat(x)
        );
    }
}

fn demo_float_ln_abs_beta_prec(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec) in float_float_unsigned_triple_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        println!(
            "({}).ln_abs_beta_prec({}, {}) = {:?}",
            x_old,
            y_old,
            prec,
            x.ln_abs_beta_prec(y, prec)
        );
    }
}

fn demo_float_ln_abs_beta_prec_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec) in float_float_unsigned_triple_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (z, sign, o) = x.ln_abs_beta_prec(y, prec);
        println!(
            "({:#x}).ln_abs_beta_prec({:#x}, {}) = ({:#x}, {sign}, {:?})",
            ComparableFloat(x_old),
            ComparableFloat(y_old),
            prec,
            ComparableFloat(z),
            o
        );
    }
}

fn demo_float_ln_abs_beta_prec_extreme(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec) in float_float_unsigned_triple_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        println!(
            "({}).ln_abs_beta_prec({}, {}) = {:?}",
            x_old,
            y_old,
            prec,
            x.ln_abs_beta_prec(y, prec)
        );
    }
}

fn demo_float_ln_abs_beta_prec_extreme_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec) in float_float_unsigned_triple_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (z, sign, o) = x.ln_abs_beta_prec(y, prec);
        println!(
            "({:#x}).ln_abs_beta_prec({:#x}, {}) = ({:#x}, {sign}, {:?})",
            ComparableFloat(x_old),
            ComparableFloat(y_old),
            prec,
            ComparableFloat(z),
            o
        );
    }
}

fn demo_float_ln_abs_beta_prec_val_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec) in float_float_unsigned_triple_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        println!(
            "({}).ln_abs_beta_prec_val_ref(&{}, {}) = {:?}",
            x_old,
            y,
            prec,
            x.ln_abs_beta_prec_val_ref(&y, prec)
        );
    }
}

fn demo_float_ln_abs_beta_prec_val_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec) in float_float_unsigned_triple_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, sign, o) = x.ln_abs_beta_prec_val_ref(&y, prec);
        println!(
            "({:#x}).ln_abs_beta_prec_val_ref(&{:#x}, {}) = ({:#x}, {sign}, {:?})",
            ComparableFloat(x_old),
            ComparableFloat(y),
            prec,
            ComparableFloat(z),
            o
        );
    }
}

fn demo_float_ln_abs_beta_prec_ref_val(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec) in float_float_unsigned_triple_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        println!(
            "(&{}).ln_abs_beta_prec_ref_val({}, {}) = {:?}",
            x,
            y_old,
            prec,
            x.ln_abs_beta_prec_ref_val(y, prec)
        );
    }
}

fn demo_float_ln_abs_beta_prec_ref_val_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec) in float_float_unsigned_triple_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        let (z, sign, o) = x.ln_abs_beta_prec_ref_val(y, prec);
        println!(
            "(&{:#x}).ln_abs_beta_prec_ref_val({:#x}, {}) = ({:#x}, {sign}, {:?})",
            ComparableFloat(x),
            ComparableFloat(y_old),
            prec,
            ComparableFloat(z),
            o
        );
    }
}

fn demo_float_ln_abs_beta_prec_ref_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec) in float_float_unsigned_triple_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        println!(
            "(&{}).ln_abs_beta_prec_ref_ref(&{}, {}) = {:?}",
            x,
            y,
            prec,
            x.ln_abs_beta_prec_ref_ref(&y, prec)
        );
    }
}

fn demo_float_ln_abs_beta_prec_ref_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec) in float_float_unsigned_triple_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let (z, sign, o) = x.ln_abs_beta_prec_ref_ref(&y, prec);
        println!(
            "(&{:#x}).ln_abs_beta_prec_ref_ref(&{:#x}, {}) = ({:#x}, {sign}, {:?})",
            ComparableFloat(x),
            ComparableFloat(y),
            prec,
            ComparableFloat(z),
            o
        );
    }
}

fn demo_float_ln_abs_beta_prec_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, y, prec) in float_float_unsigned_triple_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        x.ln_abs_beta_prec_assign(y, prec);
        println!("x := {x_old}; x.ln_abs_beta_prec_assign({y_old}, {prec}); x = {x}");
    }
}

fn demo_float_ln_abs_beta_prec_assign_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, y, prec) in float_float_unsigned_triple_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let o = x.ln_abs_beta_prec_assign(y, prec);
        println!(
            "x := {:#x}; x.ln_abs_beta_prec_assign({:#x}, {}) = {:?}; x = {:#x}",
            ComparableFloat(x_old),
            ComparableFloat(y_old),
            prec,
            o,
            ComparableFloat(x)
        );
    }
}

fn demo_float_ln_abs_beta_prec_assign_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, y, prec) in float_float_unsigned_triple_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        x.ln_abs_beta_prec_assign_ref(&y, prec);
        println!("x := {x_old}; x.ln_abs_beta_prec_assign({y}, {prec}); x = {x}");
    }
}

fn demo_float_ln_abs_beta_prec_assign_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, y, prec) in float_float_unsigned_triple_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let o = x.ln_abs_beta_prec_assign_ref(&y, prec);
        println!(
            "x := {:#x}; x.ln_abs_beta_prec_assign({:#x}, {}) = {:?}; x = {:#x}",
            ComparableFloat(x_old),
            ComparableFloat(y),
            prec,
            o,
            ComparableFloat(x)
        );
    }
}

fn demo_float_ln_abs_beta_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, rm) in float_float_ln_beta_rm_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let y_old = y.clone();
        println!(
            "({}).ln_abs_beta_round({}, {}) = {:?}",
            x_old,
            y_old,
            rm,
            x.ln_abs_beta_round(y, rm)
        );
    }
}

fn demo_float_ln_abs_beta_round_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, rm) in float_float_ln_beta_rm_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let y_old = y.clone();
        let (z, sign, o) = x.ln_abs_beta_round(y, rm);
        println!(
            "({:#x}).ln_abs_beta_round({:#x}, {}) = ({:#x}, {sign}, {:?})",
            ComparableFloat(x_old),
            ComparableFloat(y_old),
            rm,
            ComparableFloat(z),
            o
        );
    }
}

fn demo_float_ln_abs_beta_round_extreme(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, rm) in float_float_ln_beta_rm_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        println!(
            "({}).ln_abs_beta_round({}, {}) = {:?}",
            x_old,
            y_old,
            rm,
            x.ln_abs_beta_round(y, rm)
        );
    }
}

fn demo_float_ln_abs_beta_round_extreme_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, rm) in float_float_ln_beta_rm_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (z, sign, o) = x.ln_abs_beta_round(y, rm);
        println!(
            "({:#x}).ln_abs_beta_round({:#x}, {}) = ({:#x}, {sign}, {:?})",
            ComparableFloat(x_old),
            ComparableFloat(y_old),
            rm,
            ComparableFloat(z),
            o
        );
    }
}

fn demo_float_ln_abs_beta_round_val_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, rm) in float_float_ln_beta_rm_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        println!(
            "({}).ln_abs_beta_round_val_ref(&{}, {}) = {:?}",
            x_old,
            y,
            rm,
            x.ln_abs_beta_round_val_ref(&y, rm)
        );
    }
}

fn demo_float_ln_abs_beta_round_val_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, rm) in float_float_ln_beta_rm_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (z, sign, o) = x.ln_abs_beta_round_val_ref(&y, rm);
        println!(
            "({:#x}).ln_abs_beta_round_val_ref(&{:#x}, {}) = ({:#x}, {sign}, {:?})",
            ComparableFloat(x_old),
            ComparableFloat(y),
            rm,
            ComparableFloat(z),
            o
        );
    }
}

fn demo_float_ln_abs_beta_round_ref_val(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, rm) in float_float_ln_beta_rm_gen().get(gm, config).take(limit) {
        let y_old = y.clone();
        println!(
            "(&{}).ln_abs_beta_round_ref_val({}, {}) = {:?}",
            x,
            y_old,
            rm,
            x.ln_abs_beta_round_ref_val(y, rm)
        );
    }
}

fn demo_float_ln_abs_beta_round_ref_val_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, rm) in float_float_ln_beta_rm_gen().get(gm, config).take(limit) {
        let y_old = y.clone();
        let (z, sign, o) = x.ln_abs_beta_round_ref_val(y, rm);
        println!(
            "(&{:#x}).ln_abs_beta_round_ref_val({:#x}, {}) = ({:#x}, {sign}, {:?})",
            ComparableFloat(x),
            ComparableFloat(y_old),
            rm,
            ComparableFloat(z),
            o
        );
    }
}

fn demo_float_ln_abs_beta_round_ref_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, rm) in float_float_ln_beta_rm_gen().get(gm, config).take(limit) {
        println!(
            "(&{}).ln_abs_beta_round_ref_ref(&{}, {}) = {:?}",
            x,
            y,
            rm,
            x.ln_abs_beta_round_ref_ref(&y, rm)
        );
    }
}

fn demo_float_ln_abs_beta_round_ref_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, rm) in float_float_ln_beta_rm_gen().get(gm, config).take(limit) {
        let (z, sign, o) = x.ln_abs_beta_round_ref_ref(&y, rm);
        println!(
            "(&{:#x}).ln_abs_beta_round_ref_ref(&{:#x}, {}) = ({:#x}, {sign}, {:?})",
            ComparableFloat(x),
            ComparableFloat(y),
            rm,
            ComparableFloat(z),
            o
        );
    }
}

fn demo_float_ln_abs_beta_round_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, y, rm) in float_float_ln_beta_rm_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let y_old = y.clone();
        x.ln_abs_beta_round_assign(y, rm);
        println!("x := {x_old}; x.ln_abs_beta_round_assign({y_old}, {rm}); x = {x}");
    }
}

fn demo_float_ln_abs_beta_round_assign_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, y, rm) in float_float_ln_beta_rm_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let y_old = y.clone();
        let o = x.ln_abs_beta_round_assign(y, rm);
        println!(
            "x := {:#x}; x.ln_abs_beta_round_assign({:#x}, {}) = {:?}; x = {:#x}",
            ComparableFloat(x_old),
            ComparableFloat(y_old),
            rm,
            o,
            ComparableFloat(x)
        );
    }
}

fn demo_float_ln_abs_beta_round_assign_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, y, rm) in float_float_ln_beta_rm_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        x.ln_abs_beta_round_assign_ref(&y, rm);
        println!("x := {x_old}; x.ln_abs_beta_round_assign({y}, {rm}); x = {x}");
    }
}

fn demo_float_ln_abs_beta_round_assign_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, y, rm) in float_float_ln_beta_rm_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let o = x.ln_abs_beta_round_assign_ref(&y, rm);
        println!(
            "x := {:#x}; x.ln_abs_beta_round_assign({:#x}, {}) = {:?}; x = {:#x}",
            ComparableFloat(x_old),
            ComparableFloat(y),
            rm,
            o,
            ComparableFloat(x)
        );
    }
}

fn demo_float_ln_abs_beta_prec_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec, rm) in float_float_ln_beta_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        println!(
            "({}).ln_abs_beta_prec_round({}, {}, {}) = {:?}",
            x_old,
            y_old,
            prec,
            rm,
            x.ln_abs_beta_prec_round(y, prec, rm)
        );
    }
}

fn demo_float_ln_abs_beta_prec_round_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec, rm) in float_float_ln_beta_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (z, sign, o) = x.ln_abs_beta_prec_round(y, prec, rm);
        println!(
            "({:#x}).ln_abs_beta_prec_round({:#x}, {}, {}) = ({:#x}, {sign}, {:?})",
            ComparableFloat(x_old),
            ComparableFloat(y_old),
            prec,
            rm,
            ComparableFloat(z),
            o
        );
    }
}

fn demo_float_ln_abs_beta_prec_round_extreme(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec, rm) in float_float_ln_beta_prec_and_rm_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        println!(
            "({}).ln_abs_beta_prec_round({}, {}, {}) = {:?}",
            x_old,
            y_old,
            prec,
            rm,
            x.ln_abs_beta_prec_round(y, prec, rm)
        );
    }
}

fn demo_float_ln_abs_beta_prec_round_extreme_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec, rm) in float_float_ln_beta_prec_and_rm_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (z, sign, o) = x.ln_abs_beta_prec_round(y, prec, rm);
        println!(
            "({:#x}).ln_abs_beta_prec_round({:#x}, {}, {}) = ({:#x}, {sign}, {:?})",
            ComparableFloat(x_old),
            ComparableFloat(y_old),
            prec,
            rm,
            ComparableFloat(z),
            o
        );
    }
}

fn demo_float_ln_abs_beta_prec_round_val_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec, rm) in float_float_ln_beta_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        println!(
            "({}).ln_abs_beta_prec_round(&{}, {}, {}) = {:?}",
            x_old,
            y,
            prec,
            rm,
            x.ln_abs_beta_prec_round_val_ref(&y, prec, rm)
        );
    }
}

fn demo_float_ln_abs_beta_prec_round_val_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec, rm) in float_float_ln_beta_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, sign, o) = x.ln_abs_beta_prec_round_val_ref(&y, prec, rm);
        println!(
            "({:#x}).ln_abs_beta_prec_round_val_ref(&{:#x}, {}, {}) = ({:#x}, {sign}, {:?})",
            ComparableFloat(x_old),
            ComparableFloat(y),
            prec,
            rm,
            ComparableFloat(z),
            o
        );
    }
}

fn demo_float_ln_abs_beta_prec_round_ref_val(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec, rm) in float_float_ln_beta_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        println!(
            "(&{}).ln_abs_beta_prec_round_ref_val({}, {}, {}) = {:?}",
            x,
            y_old,
            prec,
            rm,
            x.ln_abs_beta_prec_round_ref_val(y, prec, rm)
        );
    }
}

fn demo_float_ln_abs_beta_prec_round_ref_val_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec, rm) in float_float_ln_beta_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        let (z, sign, o) = x.ln_abs_beta_prec_round_ref_val(y, prec, rm);
        println!(
            "(&{:#x}).ln_abs_beta_prec_round_ref_val({:#x}, {}, {}) = ({:#x}, {sign}, {:?})",
            ComparableFloat(x),
            ComparableFloat(y_old),
            prec,
            rm,
            ComparableFloat(z),
            o
        );
    }
}

fn demo_float_ln_abs_beta_prec_round_ref_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec, rm) in float_float_ln_beta_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        println!(
            "({}).ln_abs_beta_prec_round({}, {}, {}) = {:?}",
            x,
            y,
            prec,
            rm,
            x.ln_abs_beta_prec_round_ref_ref(&y, prec, rm)
        );
    }
}

fn demo_float_ln_abs_beta_prec_round_ref_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec, rm) in float_float_ln_beta_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, sign, o) = x.ln_abs_beta_prec_round_ref_ref(&y, prec, rm);
        println!(
            "({:#x}).ln_abs_beta_prec_round_ref_ref(&{:#x}, {}, {}) = ({:#x}, {sign}, {:?})",
            ComparableFloat(x),
            ComparableFloat(y),
            prec,
            rm,
            ComparableFloat(z),
            o
        );
    }
}

fn demo_float_ln_abs_beta_prec_round_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, y, prec, rm) in float_float_ln_beta_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let o = x.ln_abs_beta_prec_round_assign(y, prec, rm);
        println!("x := {x_old}; x.ln_abs_beta_prec_round({y_old}, {prec}, {rm}) = {o:?}; x = {x}");
    }
}

fn demo_float_ln_abs_beta_prec_round_assign_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, y, prec, rm) in float_float_ln_beta_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let o = x.ln_abs_beta_prec_round_assign(y, prec, rm);
        println!(
            "x := {:#x}; x.ln_abs_beta_prec_round({:#x}, {}, {}) = {:?}; x = {:#x}",
            ComparableFloat(x_old),
            ComparableFloat(y_old),
            prec,
            rm,
            o,
            ComparableFloat(x)
        );
    }
}

fn demo_float_ln_abs_beta_prec_round_assign_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, y, prec, rm) in float_float_ln_beta_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let o = x.ln_abs_beta_prec_round_assign_ref(&y, prec, rm);
        println!("x := {x_old}; x.ln_abs_beta_prec_round_ref(&{y}, {prec}, {rm}) = {o:?}; x = {x}");
    }
}

fn demo_float_ln_abs_beta_prec_round_assign_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, prec, rm) in float_float_ln_beta_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let o = x.ln_abs_beta_prec_round_assign_ref(&y, prec, rm);
        println!(
            "x := {:#x}; x.ln_abs_beta_prec_round_ref(&{:#x}, {}, {}) = {:?}; x = {:#x}",
            ComparableFloat(x_old),
            ComparableFloat(y),
            prec,
            rm,
            o,
            ComparableFloat(x)
        );
    }
}

#[allow(clippy::type_repetition_in_bounds)]
fn demo_primitive_float_ln_abs_beta<T: PrimitiveFloat>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) where
    Float: From<T> + PartialOrd<T>,
    for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
{
    for (x, y) in primitive_float_pair_gen::<T>().get(gm, config).take(limit) {
        let (z, sign) = primitive_float_ln_abs_beta(x, y);
        println!(
            "primitive_float_ln_abs_beta({}, {}) = ({}, {sign})",
            NiceFloat(x),
            NiceFloat(y),
            NiceFloat(z)
        );
    }
}

fn demo_ln_abs_beta_rational_prec(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec) in rational_rational_unsigned_triple_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        println!(
            "ln_abs_beta_rational_prec({}, {}, {}) = {:?}",
            x_old,
            y_old,
            prec,
            Float::ln_abs_beta_rational_prec(x, y, prec)
        );
    }
}

fn demo_ln_abs_beta_rational_prec_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec) in rational_rational_unsigned_triple_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (z, sign, o) = Float::ln_abs_beta_rational_prec(x, y, prec);
        println!(
            "ln_abs_beta_rational_prec({}, {}, {}) = ({:#x}, {sign}, {:?})",
            x_old,
            y_old,
            prec,
            ComparableFloat(z),
            o
        );
    }
}

fn demo_ln_abs_beta_rational_prec_val_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec) in rational_rational_unsigned_triple_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        println!(
            "ln_abs_beta_rational_prec_val_ref({}, {}, {}) = {:?}",
            x_old,
            y,
            prec,
            Float::ln_abs_beta_rational_prec_val_ref(x, &y, prec)
        );
    }
}

fn demo_ln_abs_beta_rational_prec_val_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec) in rational_rational_unsigned_triple_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, sign, o) = Float::ln_abs_beta_rational_prec_val_ref(x, &y, prec);
        println!(
            "ln_abs_beta_rational_prec_val_ref({}, {}, {}) = ({:#x}, {sign}, {:?})",
            x_old,
            y,
            prec,
            ComparableFloat(z),
            o
        );
    }
}

fn demo_ln_abs_beta_rational_prec_ref_val(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec) in rational_rational_unsigned_triple_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        println!(
            "ln_abs_beta_rational_prec_ref_val({}, {}, {}) = {:?}",
            x,
            y_old,
            prec,
            Float::ln_abs_beta_rational_prec_ref_val(&x, y, prec)
        );
    }
}

fn demo_ln_abs_beta_rational_prec_ref_val_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec) in rational_rational_unsigned_triple_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        let (z, sign, o) = Float::ln_abs_beta_rational_prec_ref_val(&x, y, prec);
        println!(
            "ln_abs_beta_rational_prec_ref_val({}, {}, {}) = ({:#x}, {sign}, {:?})",
            x,
            y_old,
            prec,
            ComparableFloat(z),
            o
        );
    }
}

fn demo_ln_abs_beta_rational_prec_ref_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec) in rational_rational_unsigned_triple_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        println!(
            "ln_abs_beta_rational_prec_ref_ref({}, {}, {}) = {:?}",
            x,
            y,
            prec,
            Float::ln_abs_beta_rational_prec_ref_ref(&x, &y, prec)
        );
    }
}

fn demo_ln_abs_beta_rational_prec_ref_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec) in rational_rational_unsigned_triple_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (z, sign, o) = Float::ln_abs_beta_rational_prec(x, y, prec);
        println!(
            "ln_abs_beta_rational_prec({}, {}, {}) = ({:#x}, {sign}, {:?})",
            x_old,
            y_old,
            prec,
            ComparableFloat(z),
            o
        );
    }
}

fn demo_ln_abs_beta_rational_prec_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec, rm) in rational_rational_ln_beta_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        println!(
            "ln_abs_beta_rational_prec_round({}, {}, {}, {:?}) = {:?}",
            x_old,
            y_old,
            prec,
            rm,
            Float::ln_abs_beta_rational_prec_round(x, y, prec, rm)
        );
    }
}

fn demo_ln_abs_beta_rational_prec_round_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec, rm) in rational_rational_ln_beta_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (z, sign, o) = Float::ln_abs_beta_rational_prec_round(x, y, prec, rm);
        println!(
            "ln_abs_beta_rational_prec_round({}, {}, {}, {:?}) = ({:#x}, {sign}, {:?})",
            x_old,
            y_old,
            prec,
            rm,
            ComparableFloat(z),
            o
        );
    }
}

fn demo_ln_abs_beta_rational_prec_round_val_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec, rm) in rational_rational_ln_beta_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        println!(
            "ln_abs_beta_rational_prec_round_val_ref({}, {}, {}, {:?}) = {:?}",
            x_old,
            y,
            prec,
            rm,
            Float::ln_abs_beta_rational_prec_round_val_ref(x, &y, prec, rm)
        );
    }
}

fn demo_ln_abs_beta_rational_prec_round_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, rm) in rational_rational_ln_beta_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, sign, o) = Float::ln_abs_beta_rational_prec_round_val_ref(x, &y, prec, rm);
        println!(
            "ln_abs_beta_rational_prec_round_val_ref({}, {}, {}, {:?}) = ({:#x}, {sign}, {:?})",
            x_old,
            y,
            prec,
            rm,
            ComparableFloat(z),
            o
        );
    }
}

fn demo_ln_abs_beta_rational_prec_round_ref_val(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec, rm) in rational_rational_ln_beta_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        println!(
            "ln_abs_beta_rational_prec_round_ref_val({}, {}, {}, {:?}) = {:?}",
            x,
            y_old,
            prec,
            rm,
            Float::ln_abs_beta_rational_prec_round_ref_val(&x, y, prec, rm)
        );
    }
}

fn demo_ln_abs_beta_rational_prec_round_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, rm) in rational_rational_ln_beta_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        let (z, sign, o) = Float::ln_abs_beta_rational_prec_round_ref_val(&x, y, prec, rm);
        println!(
            "ln_abs_beta_rational_prec_round_ref_val({}, {}, {}, {:?}) = ({:#x}, {sign}, {:?})",
            x,
            y_old,
            prec,
            rm,
            ComparableFloat(z),
            o
        );
    }
}

fn demo_ln_abs_beta_rational_prec_round_ref_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec, rm) in rational_rational_ln_beta_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        println!(
            "ln_abs_beta_rational_prec_round_ref_ref({}, {}, {}, {:?}) = {:?}",
            x,
            y,
            prec,
            rm,
            Float::ln_abs_beta_rational_prec_round_ref_ref(&x, &y, prec, rm)
        );
    }
}

fn demo_ln_abs_beta_rational_prec_round_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, rm) in rational_rational_ln_beta_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, sign, o) = Float::ln_abs_beta_rational_prec_round_ref_ref(&x, &y, prec, rm);
        println!(
            "ln_abs_beta_rational_prec_round_ref_ref({}, {}, {}, {:?}) = ({:#x}, {sign}, {:?})",
            x,
            y,
            prec,
            rm,
            ComparableFloat(z),
            o
        );
    }
}

#[allow(clippy::type_repetition_in_bounds)]
fn demo_primitive_float_ln_abs_beta_rational<T: PrimitiveFloat>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) where
    Float: PartialOrd<T>,
    for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
{
    for (x, y) in rational_pair_gen().get(gm, config).take(limit) {
        let (z, sign) = primitive_float_ln_abs_beta_rational::<T>(&x, &y);
        println!(
            "primitive_float_ln_abs_beta_rational({}, {}) = ({}, {sign})",
            x,
            y,
            NiceFloat(z)
        );
    }
}

#[allow(clippy::no_effect, unused_must_use)]
fn benchmark_float_ln_abs_beta_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Float.ln_abs_beta(Float)",
        BenchmarkType::EvaluationStrategy,
        float_pair_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_float_max_complexity_bucketer("x", "y"),
        &mut [
            ("Float.ln_abs_beta(Float)", &mut |(x, y)| {
                no_out!(x.ln_abs_beta(y));
            }),
            ("Float.ln_abs_beta(&Float)", &mut |(x, y)| {
                no_out!(x.ln_abs_beta(&y));
            }),
            ("(&Float).ln_abs_beta(Float)", &mut |(x, y)| {
                no_out!((&x).ln_abs_beta(y));
            }),
            ("(&Float).ln_abs_beta(&Float)", &mut |(x, y)| {
                no_out!((&x).ln_abs_beta(&y));
            }),
        ],
    );
}

fn benchmark_float_ln_abs_beta_assign_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Float.ln_abs_beta_assign(Float)",
        BenchmarkType::EvaluationStrategy,
        float_pair_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_float_max_complexity_bucketer("x", "y"),
        &mut [
            ("Float.ln_abs_beta_assign(Float)", &mut |(mut x, y)| {
                x.ln_abs_beta_assign(y);
            }),
            ("Float.ln_abs_beta_assign(&Float)", &mut |(mut x, y)| {
                x.ln_abs_beta_assign(&y);
            }),
        ],
    );
}

fn benchmark_float_ln_abs_beta_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Float.ln_abs_beta_prec(Float, u64)",
        BenchmarkType::EvaluationStrategy,
        float_float_unsigned_triple_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_float_float_primitive_int_max_complexity_bucketer("x", "y", "prec"),
        &mut [
            ("Float.ln_abs_beta_prec(Float, u64)", &mut |(x, y, prec)| {
                no_out!(x.ln_abs_beta_prec(y, prec));
            }),
            (
                "Float.ln_abs_beta_prec_val_ref(&Float, u64)",
                &mut |(x, y, prec)| {
                    no_out!(x.ln_abs_beta_prec_val_ref(&y, prec));
                },
            ),
            (
                "(&Float).ln_abs_beta_prec_ref_val(Float, u64)",
                &mut |(x, y, prec)| no_out!(x.ln_abs_beta_prec_ref_val(y, prec)),
            ),
            (
                "(&Float).ln_abs_beta_prec_ref_ref(&Float, u64)",
                &mut |(x, y, prec)| no_out!(x.ln_abs_beta_prec_ref_ref(&y, prec)),
            ),
        ],
    );
}

fn benchmark_float_ln_abs_beta_prec_assign_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Float.ln_abs_beta_prec_assign(Float, u64)",
        BenchmarkType::EvaluationStrategy,
        float_float_unsigned_triple_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_float_float_primitive_int_max_complexity_bucketer("x", "y", "prec"),
        &mut [
            (
                "Float.ln_abs_beta_prec_assign(Float, u64)",
                &mut |(mut x, y, prec)| {
                    no_out!(x.ln_abs_beta_prec_assign(y, prec));
                },
            ),
            (
                "Float.ln_abs_beta_prec_assign_ref(&Float, u64)",
                &mut |(mut x, y, prec)| no_out!(x.ln_abs_beta_prec_assign_ref(&y, prec)),
            ),
        ],
    );
}

fn benchmark_float_ln_abs_beta_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Float.ln_abs_beta_round(Float, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        float_float_ln_beta_rm_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_2_float_max_complexity_bucketer("x", "y"),
        &mut [
            (
                "Float.ln_abs_beta_round(Float, RoundingMode)",
                &mut |(x, y, rm)| {
                    no_out!(x.ln_abs_beta_round(y, rm));
                },
            ),
            (
                "Float.ln_abs_beta_round_val_ref(&Float, RoundingMode)",
                &mut |(x, y, rm)| no_out!(x.ln_abs_beta_round_val_ref(&y, rm)),
            ),
            (
                "(&Float).ln_abs_beta_round_ref_val(Float, RoundingMode)",
                &mut |(x, y, rm)| no_out!(x.ln_abs_beta_round_ref_val(y, rm)),
            ),
            (
                "(&Float).ln_abs_beta_round_ref_ref(&Float, RoundingMode)",
                &mut |(x, y, rm)| no_out!(x.ln_abs_beta_round_ref_ref(&y, rm)),
            ),
        ],
    );
}

fn benchmark_float_ln_abs_beta_round_assign_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Float.ln_abs_beta_round_assign(Float, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        float_float_ln_beta_rm_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_2_float_max_complexity_bucketer("x", "y"),
        &mut [
            (
                "Float.ln_abs_beta_round_assign(Float, RoundingMode)",
                &mut |(mut x, y, rm)| no_out!(x.ln_abs_beta_round_assign(y, rm)),
            ),
            (
                "Float.ln_abs_beta_round_assign_ref(&Float, RoundingMode)",
                &mut |(mut x, y, rm)| no_out!(x.ln_abs_beta_round_assign_ref(&y, rm)),
            ),
        ],
    );
}

fn benchmark_float_ln_abs_beta_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Float.ln_abs_beta_prec_round(Float, u64, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        float_float_ln_beta_prec_and_rm_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_2_3_float_float_primitive_int_max_complexity_bucketer("x", "y", "prec"),
        &mut [
            (
                "Float.ln_abs_beta_prec_round(Float, u64, RoundingMode)",
                &mut |(x, y, prec, rm)| no_out!(x.ln_abs_beta_prec_round(y, prec, rm)),
            ),
            (
                "Float.ln_abs_beta_prec_round_val_ref(&Float, u64, RoundingMode)",
                &mut |(x, y, prec, rm)| no_out!(x.ln_abs_beta_prec_round_val_ref(&y, prec, rm)),
            ),
            (
                "(&Float).ln_abs_beta_prec_round_ref_val(Float, u64, RoundingMode)",
                &mut |(x, y, prec, rm)| no_out!(x.ln_abs_beta_prec_round_ref_val(y, prec, rm)),
            ),
            (
                "(&Float).ln_abs_beta_prec_round_ref_ref(&Float, u64, RoundingMode)",
                &mut |(x, y, prec, rm)| no_out!(x.ln_abs_beta_prec_round_ref_ref(&y, prec, rm)),
            ),
        ],
    );
}

fn benchmark_float_ln_abs_beta_prec_round_assign_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Float.ln_abs_beta_prec_round_assign(Float, u64, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        float_float_ln_beta_prec_and_rm_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_2_3_float_float_primitive_int_max_complexity_bucketer("x", "y", "prec"),
        &mut [
            (
                "Float.ln_abs_beta_prec_round_assign(Float, u64, RoundingMode)",
                &mut |(mut x, y, prec, rm)| no_out!(x.ln_abs_beta_prec_round_assign(y, prec, rm)),
            ),
            (
                "Float.ln_abs_beta_prec_round_assign_ref(&Float, u64, RoundingMode)",
                &mut |(mut x, y, prec, rm)| {
                    no_out!(x.ln_abs_beta_prec_round_assign_ref(&y, prec, rm));
                },
            ),
        ],
    );
}

#[allow(clippy::type_repetition_in_bounds)]
fn benchmark_primitive_float_ln_abs_beta<T: PrimitiveFloat>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) where
    Float: From<T> + PartialOrd<T>,
    for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
{
    run_benchmark(
        &format!("primitive_float_ln_abs_beta({})", T::NAME),
        BenchmarkType::EvaluationStrategy,
        primitive_float_pair_gen::<T>().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_max_primitive_float_bucketer("x", "y"),
        &mut [("malachite", &mut |(x, y)| {
            no_out!(primitive_float_ln_abs_beta(x, y));
        })],
    );
}

fn benchmark_ln_abs_beta_rational_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Float::ln_abs_beta_rational_prec(Rational, Rational, u64)",
        BenchmarkType::EvaluationStrategy,
        rational_rational_unsigned_triple_gen_var_2().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_rational_rational_primitive_int_max_bit_bucketer("x", "y", "prec"),
        &mut [
            (
                "Float::ln_abs_beta_rational_prec(Rational, Rational, u64)",
                &mut |(x, y, prec)| {
                    no_out!(Float::ln_abs_beta_rational_prec(x, y, prec));
                },
            ),
            (
                "Float::ln_abs_beta_rational_prec_val_ref(Rational, &Rational, u64)",
                &mut |(x, y, prec)| {
                    no_out!(Float::ln_abs_beta_rational_prec_val_ref(x, &y, prec));
                },
            ),
            (
                "Float::ln_abs_beta_rational_prec_ref_val(&Rational, Rational, u64)",
                &mut |(x, y, prec)| no_out!(Float::ln_abs_beta_rational_prec_ref_val(&x, y, prec)),
            ),
            (
                "Float::ln_abs_beta_rational_prec_ref_ref(&Rational, &Rational, u64)",
                &mut |(x, y, prec)| no_out!(Float::ln_abs_beta_rational_prec_ref_ref(&x, &y, prec)),
            ),
        ],
    );
}

fn benchmark_ln_abs_beta_rational_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Float::ln_abs_beta_rational_prec_round(Rational, Rational, u64, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        rational_rational_ln_beta_prec_and_rm_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_2_3_rational_rational_primitive_int_max_bit_bucketer("x", "y", "prec"),
        &mut [
            (
                "Float::ln_abs_beta_rational_prec_round(Rational, Rational, u64, RoundingMode)",
                &mut |(x, y, prec, rm)| {
                    no_out!(Float::ln_abs_beta_rational_prec_round(x, y, prec, rm));
                },
            ),
            (
                "Float::ln_abs_beta_rational_prec_round_val_ref(Rational, &Rational, u64, RoundingMode)",
                &mut |(x, y, prec, rm)| {
                    no_out!(Float::ln_abs_beta_rational_prec_round_val_ref(
                        x, &y, prec, rm
                    ));
                },
            ),
            (
                "Float::ln_abs_beta_rational_prec_round_ref_val(&Rational, Rational, u64, RoundingMode)",
                &mut |(x, y, prec, rm)| {
                    no_out!(Float::ln_abs_beta_rational_prec_round_ref_val(
                        &x, y, prec, rm
                    ));
                },
            ),
            (
                "Float::ln_abs_beta_rational_prec_round_ref_ref(&Rational, &Rational, u64, RoundingMode)",
                &mut |(x, y, prec, rm)| {
                    no_out!(Float::ln_abs_beta_rational_prec_round_ref_ref(
                        &x, &y, prec, rm
                    ));
                },
            ),
        ],
    );
}

#[allow(clippy::type_repetition_in_bounds)]
fn benchmark_primitive_float_ln_abs_beta_rational<T: PrimitiveFloat>(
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
            "primitive_float_ln_abs_beta_rational_prec::<{}>(Rational, Rational)",
            T::NAME
        ),
        BenchmarkType::Single,
        rational_pair_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_rational_max_bit_bucketer("x", "y"),
        &mut [("Malachite", &mut |(x, y)| {
            no_out!(primitive_float_ln_abs_beta_rational::<T>(&x, &y));
        })],
    );
}

fn demo_float_ln_abs_beta_float_rational(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, q) in float_rational_pair_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let q_old = q.clone();
        let (r, sign) = x.ln_abs_beta(q);
        println!("ln_abs_beta({x_old}, {q_old}) = ({r}, {sign})");
    }
}

fn demo_float_ln_abs_beta_float_rational_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, q) in float_rational_pair_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let q_old = q.clone();
        let (r, sign) = x.ln_abs_beta(q);
        println!(
            "ln_abs_beta({:#x}, {}) = ({:#x}, {sign})",
            ComparableFloat(x_old),
            q_old,
            ComparableFloat(r)
        );
    }
}

fn demo_float_ln_abs_beta_float_rational_extreme(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, q) in float_rational_pair_gen_var_2().get(gm, config).take(limit) {
        let x_old = x.clone();
        let q_old = q.clone();
        let (r, sign) = x.ln_abs_beta(q);
        println!("ln_abs_beta({x_old}, {q_old}) = ({r}, {sign})");
    }
}

fn demo_float_ln_abs_beta_float_rational_extreme_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q) in float_rational_pair_gen_var_2().get(gm, config).take(limit) {
        let x_old = x.clone();
        let q_old = q.clone();
        let (r, sign) = x.ln_abs_beta(q);
        println!(
            "ln_abs_beta({:#x}, {}) = ({:#x}, {sign})",
            ComparableFloat(x_old),
            q_old,
            ComparableFloat(r)
        );
    }
}

fn demo_float_ln_abs_beta_float_rational_val_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, q) in float_rational_pair_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let q_old = q.clone();
        let (r, sign) = x.ln_abs_beta(&q);
        println!("ln_abs_beta({x_old}, {q_old}) = ({r}, {sign})");
    }
}

fn demo_float_ln_abs_beta_float_rational_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q) in float_rational_pair_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let q_old = q.clone();
        let (r, sign) = x.ln_abs_beta(&q);
        println!(
            "ln_abs_beta({:#x}, {}) = ({:#x}, {sign})",
            ComparableFloat(x_old),
            q_old,
            ComparableFloat(r)
        );
    }
}

fn demo_float_ln_abs_beta_float_rational_ref_val(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, q) in float_rational_pair_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let q_old = q.clone();
        let (r, sign) = (&x).ln_abs_beta(q);
        println!("ln_abs_beta({x_old}, {q_old}) = ({r}, {sign})");
    }
}

fn demo_float_ln_abs_beta_float_rational_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q) in float_rational_pair_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let q_old = q.clone();
        let (r, sign) = (&x).ln_abs_beta(q);
        println!(
            "ln_abs_beta({:#x}, {}) = ({:#x}, {sign})",
            ComparableFloat(x_old),
            q_old,
            ComparableFloat(r)
        );
    }
}

fn demo_float_ln_abs_beta_float_rational_ref_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, q) in float_rational_pair_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let q_old = q.clone();
        let (r, sign) = (&x).ln_abs_beta(&q);
        println!("ln_abs_beta({x_old}, {q_old}) = ({r}, {sign})");
    }
}

fn demo_float_ln_abs_beta_float_rational_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q) in float_rational_pair_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let q_old = q.clone();
        let (r, sign) = (&x).ln_abs_beta(&q);
        println!(
            "ln_abs_beta({:#x}, {}) = ({:#x}, {sign})",
            ComparableFloat(x_old),
            q_old,
            ComparableFloat(r)
        );
    }
}

fn demo_float_ln_abs_beta_float_rational_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, q) in float_rational_pair_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let q_old = q.clone();
        let sign = x.ln_abs_beta_assign(q);
        println!("x := {x_old}; x.ln_abs_beta_assign({q_old}) = {sign}; x = {x}");
    }
}

fn demo_float_ln_abs_beta_float_rational_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, q) in float_rational_pair_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let q_old = q.clone();
        let sign = x.ln_abs_beta_assign(q);
        println!(
            "x := {:#x}; x.ln_abs_beta_assign({}) = {sign}; x = {:#x}",
            ComparableFloat(x_old),
            q_old,
            ComparableFloat(x)
        );
    }
}

fn demo_float_ln_abs_beta_float_rational_assign_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, q) in float_rational_pair_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let q_old = q.clone();
        let sign = x.ln_abs_beta_assign(&q);
        println!("x := {x_old}; x.ln_abs_beta_assign({q_old}) = {sign}; x = {x}");
    }
}

fn demo_float_ln_abs_beta_float_rational_assign_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, q) in float_rational_pair_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let q_old = q.clone();
        let sign = x.ln_abs_beta_assign(&q);
        println!(
            "x := {:#x}; x.ln_abs_beta_assign({}) = {sign}; x = {:#x}",
            ComparableFloat(x_old),
            q_old,
            ComparableFloat(x)
        );
    }
}

fn demo_float_ln_abs_beta_float_rational_prec(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, q, prec) in float_rational_unsigned_triple_gen_var_1::<u64>()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let q_old = q.clone();
        let (r, sign, o) = x.ln_abs_beta_float_rational_prec(q, prec);
        println!(
            "({x_old}).ln_abs_beta_float_rational_prec({q_old}, {prec}) = ({r}, {sign}, {o:?})"
        );
    }
}

fn demo_float_ln_abs_beta_float_rational_prec_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, q, prec) in float_rational_unsigned_triple_gen_var_1::<u64>()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let q_old = q.clone();
        let (r, sign, o) = x.ln_abs_beta_float_rational_prec(q, prec);
        println!(
            "({:#x}).ln_abs_beta_float_rational_prec({}, {}) = ({:#x}, {sign}, {:?})",
            ComparableFloat(x_old),
            q_old,
            prec,
            ComparableFloat(r),
            o
        );
    }
}

fn demo_float_ln_abs_beta_float_rational_prec_extreme(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec) in float_rational_unsigned_triple_gen_var_2::<u64>()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let q_old = q.clone();
        let (r, sign, o) = x.ln_abs_beta_float_rational_prec(q, prec);
        println!(
            "({x_old}).ln_abs_beta_float_rational_prec({q_old}, {prec}) = ({r}, {sign}, {o:?})"
        );
    }
}

fn demo_float_ln_abs_beta_float_rational_prec_extreme_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec) in float_rational_unsigned_triple_gen_var_2::<u64>()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let q_old = q.clone();
        let (r, sign, o) = x.ln_abs_beta_float_rational_prec(q, prec);
        println!(
            "({:#x}).ln_abs_beta_float_rational_prec({}, {}) = ({:#x}, {sign}, {:?})",
            ComparableFloat(x_old),
            q_old,
            prec,
            ComparableFloat(r),
            o
        );
    }
}

fn demo_float_ln_abs_beta_float_rational_prec_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec) in float_rational_unsigned_triple_gen_var_1::<u64>()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let q_old = q.clone();
        let (r, sign, o) = x.ln_abs_beta_float_rational_prec_val_ref(&q, prec);
        println!(
            "({x_old}).ln_abs_beta_float_rational_prec_val_ref({q_old}, {prec}) = ({r}, {sign}, {o:?})"
        );
    }
}

fn demo_float_ln_abs_beta_float_rational_prec_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec) in float_rational_unsigned_triple_gen_var_1::<u64>()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let q_old = q.clone();
        let (r, sign, o) = x.ln_abs_beta_float_rational_prec_val_ref(&q, prec);
        println!(
            "({:#x}).ln_abs_beta_float_rational_prec_val_ref({}, {}) = ({:#x}, {sign}, {:?})",
            ComparableFloat(x_old),
            q_old,
            prec,
            ComparableFloat(r),
            o
        );
    }
}

fn demo_float_ln_abs_beta_float_rational_prec_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec) in float_rational_unsigned_triple_gen_var_1::<u64>()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let q_old = q.clone();
        let (r, sign, o) = x.ln_abs_beta_float_rational_prec_ref_val(q, prec);
        println!(
            "({x_old}).ln_abs_beta_float_rational_prec_ref_val({q_old}, {prec}) = ({r}, {sign}, {o:?})"
        );
    }
}

fn demo_float_ln_abs_beta_float_rational_prec_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec) in float_rational_unsigned_triple_gen_var_1::<u64>()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let q_old = q.clone();
        let (r, sign, o) = x.ln_abs_beta_float_rational_prec_ref_val(q, prec);
        println!(
            "({:#x}).ln_abs_beta_float_rational_prec_ref_val({}, {}) = ({:#x}, {sign}, {:?})",
            ComparableFloat(x_old),
            q_old,
            prec,
            ComparableFloat(r),
            o
        );
    }
}

fn demo_float_ln_abs_beta_float_rational_prec_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec) in float_rational_unsigned_triple_gen_var_1::<u64>()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let q_old = q.clone();
        let (r, sign, o) = x.ln_abs_beta_float_rational_prec_ref_ref(&q, prec);
        println!(
            "({x_old}).ln_abs_beta_float_rational_prec_ref_ref({q_old}, {prec}) = ({r}, {sign}, {o:?})"
        );
    }
}

fn demo_float_ln_abs_beta_float_rational_prec_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec) in float_rational_unsigned_triple_gen_var_1::<u64>()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let q_old = q.clone();
        let (r, sign, o) = x.ln_abs_beta_float_rational_prec_ref_ref(&q, prec);
        println!(
            "({:#x}).ln_abs_beta_float_rational_prec_ref_ref({}, {}) = ({:#x}, {sign}, {:?})",
            ComparableFloat(x_old),
            q_old,
            prec,
            ComparableFloat(r),
            o
        );
    }
}

fn demo_float_ln_abs_beta_float_rational_prec_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, q, prec) in float_rational_unsigned_triple_gen_var_1::<u64>()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let q_old = q.clone();
        let o = x.ln_abs_beta_float_rational_prec_assign(q, prec);
        println!(
            "x := {x_old}; x.ln_abs_beta_float_rational_prec_assign({q_old}, {prec}) = {o:?}; x = {x}"
        );
    }
}

fn demo_float_ln_abs_beta_float_rational_prec_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, q, prec) in float_rational_unsigned_triple_gen_var_1::<u64>()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let q_old = q.clone();
        let o = x.ln_abs_beta_float_rational_prec_assign(q, prec);
        println!(
            "x := {:#x}; x.ln_abs_beta_float_rational_prec_assign({}, {}) = {:?}; x = {:#x}",
            ComparableFloat(x_old),
            q_old,
            prec,
            o,
            ComparableFloat(x)
        );
    }
}

fn demo_float_ln_abs_beta_float_rational_prec_assign_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, q, prec) in float_rational_unsigned_triple_gen_var_1::<u64>()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let q_old = q.clone();
        let o = x.ln_abs_beta_float_rational_prec_assign_ref(&q, prec);
        println!(
            "x := {x_old}; x.ln_abs_beta_float_rational_prec_assign_ref({q_old}, {prec}) = {o:?}; x = {x}"
        );
    }
}

fn demo_float_ln_abs_beta_float_rational_prec_assign_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, q, prec) in float_rational_unsigned_triple_gen_var_1::<u64>()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let q_old = q.clone();
        let o = x.ln_abs_beta_float_rational_prec_assign_ref(&q, prec);
        println!(
            "x := {:#x}; x.ln_abs_beta_float_rational_prec_assign_ref({}, {}) = {:?}; x = {:#x}",
            ComparableFloat(x_old),
            q_old,
            prec,
            o,
            ComparableFloat(x)
        );
    }
}

fn demo_float_ln_abs_beta_float_rational_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, q, rm) in float_rational_ln_beta_rm_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let q_old = q.clone();
        let (r, sign, o) = x.ln_abs_beta_float_rational_round(q, rm);
        println!(
            "({x_old}).ln_abs_beta_float_rational_round({q_old}, {rm}) = ({r}, {sign}, {o:?})"
        );
    }
}

fn demo_float_ln_abs_beta_float_rational_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, rm) in float_rational_ln_beta_rm_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let q_old = q.clone();
        let (r, sign, o) = x.ln_abs_beta_float_rational_round(q, rm);
        println!(
            "({:#x}).ln_abs_beta_float_rational_round({}, {}) = ({:#x}, {sign}, {:?})",
            ComparableFloat(x_old),
            q_old,
            rm,
            ComparableFloat(r),
            o
        );
    }
}

fn demo_float_ln_abs_beta_float_rational_round_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, rm) in float_rational_ln_beta_rm_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let q_old = q.clone();
        let (r, sign, o) = x.ln_abs_beta_float_rational_round_val_ref(&q, rm);
        println!(
            "({x_old}).ln_abs_beta_float_rational_round_val_ref({q_old}, {rm}) = ({r}, {sign}, {o:?})"
        );
    }
}

fn demo_float_ln_abs_beta_float_rational_round_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, rm) in float_rational_ln_beta_rm_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let q_old = q.clone();
        let (r, sign, o) = x.ln_abs_beta_float_rational_round_val_ref(&q, rm);
        println!(
            "({:#x}).ln_abs_beta_float_rational_round_val_ref({}, {}) = ({:#x}, {sign}, {:?})",
            ComparableFloat(x_old),
            q_old,
            rm,
            ComparableFloat(r),
            o
        );
    }
}

fn demo_float_ln_abs_beta_float_rational_round_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, rm) in float_rational_ln_beta_rm_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let q_old = q.clone();
        let (r, sign, o) = x.ln_abs_beta_float_rational_round_ref_val(q, rm);
        println!(
            "({x_old}).ln_abs_beta_float_rational_round_ref_val({q_old}, {rm}) = ({r}, {sign}, {o:?})"
        );
    }
}

fn demo_float_ln_abs_beta_float_rational_round_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, rm) in float_rational_ln_beta_rm_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let q_old = q.clone();
        let (r, sign, o) = x.ln_abs_beta_float_rational_round_ref_val(q, rm);
        println!(
            "({:#x}).ln_abs_beta_float_rational_round_ref_val({}, {}) = ({:#x}, {sign}, {:?})",
            ComparableFloat(x_old),
            q_old,
            rm,
            ComparableFloat(r),
            o
        );
    }
}

fn demo_float_ln_abs_beta_float_rational_round_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, rm) in float_rational_ln_beta_rm_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let q_old = q.clone();
        let (r, sign, o) = x.ln_abs_beta_float_rational_round_ref_ref(&q, rm);
        println!(
            "({x_old}).ln_abs_beta_float_rational_round_ref_ref({q_old}, {rm}) = ({r}, {sign}, {o:?})"
        );
    }
}

fn demo_float_ln_abs_beta_float_rational_round_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, rm) in float_rational_ln_beta_rm_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let q_old = q.clone();
        let (r, sign, o) = x.ln_abs_beta_float_rational_round_ref_ref(&q, rm);
        println!(
            "({:#x}).ln_abs_beta_float_rational_round_ref_ref({}, {}) = ({:#x}, {sign}, {:?})",
            ComparableFloat(x_old),
            q_old,
            rm,
            ComparableFloat(r),
            o
        );
    }
}

fn demo_float_ln_abs_beta_float_rational_round_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, q, rm) in float_rational_ln_beta_rm_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let q_old = q.clone();
        let o = x.ln_abs_beta_float_rational_round_assign(q, rm);
        println!(
            "x := {x_old}; x.ln_abs_beta_float_rational_round_assign({q_old}, {rm}) = {o:?}; x = {x}"
        );
    }
}

fn demo_float_ln_abs_beta_float_rational_round_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, q, rm) in float_rational_ln_beta_rm_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let q_old = q.clone();
        let o = x.ln_abs_beta_float_rational_round_assign(q, rm);
        println!(
            "x := {:#x}; x.ln_abs_beta_float_rational_round_assign({}, {}) = {:?}; x = {:#x}",
            ComparableFloat(x_old),
            q_old,
            rm,
            o,
            ComparableFloat(x)
        );
    }
}

fn demo_float_ln_abs_beta_float_rational_round_assign_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, q, rm) in float_rational_ln_beta_rm_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let q_old = q.clone();
        let o = x.ln_abs_beta_float_rational_round_assign_ref(&q, rm);
        println!(
            "x := {x_old}; x.ln_abs_beta_float_rational_round_assign_ref({q_old}, {rm}) = {o:?}; x = {x}"
        );
    }
}

fn demo_float_ln_abs_beta_float_rational_round_assign_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, q, rm) in float_rational_ln_beta_rm_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let q_old = q.clone();
        let o = x.ln_abs_beta_float_rational_round_assign_ref(&q, rm);
        println!(
            "x := {:#x}; x.ln_abs_beta_float_rational_round_assign_ref({}, {}) = {:?}; x = {:#x}",
            ComparableFloat(x_old),
            q_old,
            rm,
            o,
            ComparableFloat(x)
        );
    }
}

fn demo_float_ln_abs_beta_float_rational_prec_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, q, prec, rm) in float_rational_ln_beta_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let q_old = q.clone();
        let (r, sign, o) = x.ln_abs_beta_float_rational_prec_round(q, prec, rm);
        println!(
            "({x_old}).ln_abs_beta_float_rational_prec_round({q_old}, {prec}, {rm}) = ({r}, {sign}, {o:?})"
        );
    }
}

fn demo_float_ln_abs_beta_float_rational_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec, rm) in float_rational_ln_beta_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let q_old = q.clone();
        let (r, sign, o) = x.ln_abs_beta_float_rational_prec_round(q, prec, rm);
        println!(
            "({:#x}).ln_abs_beta_float_rational_prec_round({}, {}, {}) = ({:#x}, {sign}, {:?})",
            ComparableFloat(x_old),
            q_old,
            prec,
            rm,
            ComparableFloat(r),
            o
        );
    }
}

fn demo_float_ln_abs_beta_float_rational_prec_round_extreme(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec, rm) in float_rational_ln_beta_prec_and_rm_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let q_old = q.clone();
        let (r, sign, o) = x.ln_abs_beta_float_rational_prec_round(q, prec, rm);
        println!(
            "({x_old}).ln_abs_beta_float_rational_prec_round({q_old}, {prec}, {rm}) = ({r}, {sign}, {o:?})"
        );
    }
}

fn demo_float_ln_abs_beta_float_rational_prec_round_extreme_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec, rm) in float_rational_ln_beta_prec_and_rm_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let q_old = q.clone();
        let (r, sign, o) = x.ln_abs_beta_float_rational_prec_round(q, prec, rm);
        println!(
            "({:#x}).ln_abs_beta_float_rational_prec_round({}, {}, {}) = ({:#x}, {sign}, {:?})",
            ComparableFloat(x_old),
            q_old,
            prec,
            rm,
            ComparableFloat(r),
            o
        );
    }
}

fn demo_float_ln_abs_beta_float_rational_prec_round_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec, rm) in float_rational_ln_beta_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let q_old = q.clone();
        let (r, sign, o) = x.ln_abs_beta_float_rational_prec_round_val_ref(&q, prec, rm);
        println!(
            "({x_old}).ln_abs_beta_float_rational_prec_round_val_ref({q_old}, {prec}, {rm}) = ({r}, {sign}, {o:?})"
        );
    }
}

fn demo_float_ln_abs_beta_float_rational_prec_round_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec, rm) in float_rational_ln_beta_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let q_old = q.clone();
        let (r, sign, o) = x.ln_abs_beta_float_rational_prec_round_val_ref(&q, prec, rm);
        println!(
            "({:#x}).ln_abs_beta_float_rational_prec_round_val_ref({}, {}, {}) = ({:#x}, {sign}, {:?})",
            ComparableFloat(x_old),
            q_old,
            prec,
            rm,
            ComparableFloat(r),
            o
        );
    }
}

fn demo_float_ln_abs_beta_float_rational_prec_round_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec, rm) in float_rational_ln_beta_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let q_old = q.clone();
        let (r, sign, o) = x.ln_abs_beta_float_rational_prec_round_ref_val(q, prec, rm);
        println!(
            "({x_old}).ln_abs_beta_float_rational_prec_round_ref_val({q_old}, {prec}, {rm}) = ({r}, {sign}, {o:?})"
        );
    }
}

fn demo_float_ln_abs_beta_float_rational_prec_round_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec, rm) in float_rational_ln_beta_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let q_old = q.clone();
        let (r, sign, o) = x.ln_abs_beta_float_rational_prec_round_ref_val(q, prec, rm);
        println!(
            "({:#x}).ln_abs_beta_float_rational_prec_round_ref_val({}, {}, {}) = ({:#x}, {sign}, {:?})",
            ComparableFloat(x_old),
            q_old,
            prec,
            rm,
            ComparableFloat(r),
            o
        );
    }
}

fn demo_float_ln_abs_beta_float_rational_prec_round_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec, rm) in float_rational_ln_beta_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let q_old = q.clone();
        let (r, sign, o) = x.ln_abs_beta_float_rational_prec_round_ref_ref(&q, prec, rm);
        println!(
            "({x_old}).ln_abs_beta_float_rational_prec_round_ref_ref({q_old}, {prec}, {rm}) = ({r}, {sign}, {o:?})"
        );
    }
}

fn demo_float_ln_abs_beta_float_rational_prec_round_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, q, prec, rm) in float_rational_ln_beta_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let q_old = q.clone();
        let (r, sign, o) = x.ln_abs_beta_float_rational_prec_round_ref_ref(&q, prec, rm);
        println!(
            "({:#x}).ln_abs_beta_float_rational_prec_round_ref_ref({}, {}, {}) = ({:#x}, {sign}, {:?})",
            ComparableFloat(x_old),
            q_old,
            prec,
            rm,
            ComparableFloat(r),
            o
        );
    }
}

fn demo_float_ln_abs_beta_float_rational_prec_round_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, q, prec, rm) in float_rational_ln_beta_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let q_old = q.clone();
        let o = x.ln_abs_beta_float_rational_prec_round_assign(q, prec, rm);
        println!(
            "x := {x_old}; x.ln_abs_beta_float_rational_prec_round_assign({q_old}, {prec}, {rm}) = \
             {o:?}; x = {x}"
        );
    }
}

fn demo_float_ln_abs_beta_float_rational_prec_round_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, q, prec, rm) in float_rational_ln_beta_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let q_old = q.clone();
        let o = x.ln_abs_beta_float_rational_prec_round_assign(q, prec, rm);
        println!(
            "x := {:#x}; x.ln_abs_beta_float_rational_prec_round_assign({}, {}, {}) = {:?}; x = {:#x}",
            ComparableFloat(x_old),
            q_old,
            prec,
            rm,
            o,
            ComparableFloat(x)
        );
    }
}

fn demo_float_ln_abs_beta_float_rational_prec_round_assign_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, q, prec, rm) in float_rational_ln_beta_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let q_old = q.clone();
        let o = x.ln_abs_beta_float_rational_prec_round_assign_ref(&q, prec, rm);
        println!(
            "x := {x_old}; x.ln_abs_beta_float_rational_prec_round_assign_ref({q_old}, {prec}, {rm}) = \
             {o:?}; x = {x}"
        );
    }
}

fn demo_float_ln_abs_beta_float_rational_prec_round_assign_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, q, prec, rm) in float_rational_ln_beta_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let q_old = q.clone();
        let o = x.ln_abs_beta_float_rational_prec_round_assign_ref(&q, prec, rm);
        println!(
            "x := {:#x}; x.ln_abs_beta_float_rational_prec_round_assign_ref({}, {}, {}) = {:?}; x = {:#x}",
            ComparableFloat(x_old),
            q_old,
            prec,
            rm,
            o,
            ComparableFloat(x)
        );
    }
}

fn benchmark_float_ln_abs_beta_float_rational_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Float.ln_abs_beta(Rational)",
        BenchmarkType::EvaluationStrategy,
        float_rational_pair_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_float_rational_max_complexity_bucketer("x", "q"),
        &mut [
            ("Float.ln_abs_beta(Rational)", &mut |(x, q)| {
                no_out!(x.ln_abs_beta(q));
            }),
            ("Float.ln_abs_beta(&Rational)", &mut |(x, q)| {
                no_out!(x.ln_abs_beta(&q));
            }),
            ("(&Float).ln_abs_beta(Rational)", &mut |(x, q)| {
                no_out!((&x).ln_abs_beta(q));
            }),
            ("(&Float).ln_abs_beta(&Rational)", &mut |(x, q)| {
                no_out!((&x).ln_abs_beta(&q));
            }),
        ],
    );
}

fn benchmark_float_ln_abs_beta_float_rational_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Float.ln_abs_beta_float_rational_prec(Rational, u64)",
        BenchmarkType::EvaluationStrategy,
        float_rational_unsigned_triple_gen_var_1::<u64>().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_float_rational_primitive_int_max_complexity_bucketer("x", "q", "prec"),
        &mut [
            (
                "Float.ln_abs_beta_float_rational_prec(Rational, u64)",
                &mut |(x, q, prec)| {
                    no_out!(x.ln_abs_beta_float_rational_prec(q, prec));
                },
            ),
            (
                "Float.ln_abs_beta_float_rational_prec_val_ref(&Rational, u64)",
                &mut |(x, q, prec)| {
                    no_out!(x.ln_abs_beta_float_rational_prec_val_ref(&q, prec));
                },
            ),
            (
                "(&Float).ln_abs_beta_float_rational_prec_ref_val(Rational, u64)",
                &mut |(x, q, prec)| {
                    no_out!(x.ln_abs_beta_float_rational_prec_ref_val(q, prec));
                },
            ),
            (
                "(&Float).ln_abs_beta_float_rational_prec_ref_ref(&Rational, u64)",
                &mut |(x, q, prec)| {
                    no_out!(x.ln_abs_beta_float_rational_prec_ref_ref(&q, prec));
                },
            ),
        ],
    );
}

fn benchmark_float_ln_abs_beta_float_rational_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Float.ln_abs_beta_float_rational_round(Rational, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        float_rational_ln_beta_rm_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_2_float_rational_max_complexity_bucketer("x", "q"),
        &mut [
            (
                "Float.ln_abs_beta_float_rational_round(Rational, RoundingMode)",
                &mut |(x, q, rm)| {
                    no_out!(x.ln_abs_beta_float_rational_round(q, rm));
                },
            ),
            (
                "Float.ln_abs_beta_float_rational_round_val_ref(&Rational, RoundingMode)",
                &mut |(x, q, rm)| {
                    no_out!(x.ln_abs_beta_float_rational_round_val_ref(&q, rm));
                },
            ),
            (
                "(&Float).ln_abs_beta_float_rational_round_ref_val(Rational, RoundingMode)",
                &mut |(x, q, rm)| {
                    no_out!(x.ln_abs_beta_float_rational_round_ref_val(q, rm));
                },
            ),
            (
                "(&Float).ln_abs_beta_float_rational_round_ref_ref(&Rational, RoundingMode)",
                &mut |(x, q, rm)| {
                    no_out!(x.ln_abs_beta_float_rational_round_ref_ref(&q, rm));
                },
            ),
        ],
    );
}

fn benchmark_float_ln_abs_beta_float_rational_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Float.ln_abs_beta_float_rational_prec_round(Rational, u64, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        float_rational_ln_beta_prec_and_rm_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_2_3_float_rational_primitive_int_max_complexity_bucketer("x", "q", "prec"),
        &mut [
            (
                "Float.ln_abs_beta_float_rational_prec_round(Rational, u64, RoundingMode)",
                &mut |(x, q, prec, rm)| {
                    no_out!(x.ln_abs_beta_float_rational_prec_round(q, prec, rm));
                },
            ),
            (
                "Float.ln_abs_beta_float_rational_prec_round_val_ref(&Rational, u64, RoundingMode)",
                &mut |(x, q, prec, rm)| {
                    no_out!(x.ln_abs_beta_float_rational_prec_round_val_ref(&q, prec, rm));
                },
            ),
            (
                "(&Float).ln_abs_beta_float_rational_prec_round_ref_val(Rational, u64, RoundingMode)",
                &mut |(x, q, prec, rm)| {
                    no_out!(x.ln_abs_beta_float_rational_prec_round_ref_val(q, prec, rm));
                },
            ),
            (
                "(&Float).ln_abs_beta_float_rational_prec_round_ref_ref(&Rational, u64, RoundingMode)",
                &mut |(x, q, prec, rm)| {
                    no_out!(x.ln_abs_beta_float_rational_prec_round_ref_ref(&q, prec, rm));
                },
            ),
        ],
    );
}

fn benchmark_float_ln_abs_beta_float_rational_prec_round_assign_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Float.ln_abs_beta_float_rational_prec_round_assign(Rational, u64, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        float_rational_ln_beta_prec_and_rm_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_2_3_float_rational_primitive_int_max_complexity_bucketer("x", "q", "prec"),
        &mut [
            (
                "Float.ln_abs_beta_float_rational_prec_round_assign(Rational, u64, RoundingMode)",
                &mut |(mut x, q, prec, rm)| {
                    no_out!(x.ln_abs_beta_float_rational_prec_round_assign(q, prec, rm));
                },
            ),
            (
                "Float.ln_abs_beta_float_rational_prec_round_assign_ref(&Rational, u64, RoundingMode)",
                &mut |(mut x, q, prec, rm)| {
                    no_out!(x.ln_abs_beta_float_rational_prec_round_assign_ref(&q, prec, rm));
                },
            ),
        ],
    );
}
