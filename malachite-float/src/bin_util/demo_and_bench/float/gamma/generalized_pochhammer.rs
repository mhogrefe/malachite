// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::floats::PrimitiveFloat;
use malachite_base::num::conversion::traits::{ExactFrom, RoundingFrom};
use malachite_base::num::float::NiceFloat;
use malachite_base::num::gamma::traits::{GeneralizedPochhammer, GeneralizedPochhammerAssign};
use malachite_base::test_util::bench::bucketers::pair_max_primitive_float_bucketer;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::generators::primitive_float_pair_gen;
use malachite_base::test_util::runner::Runner;
use malachite_float::float::gamma::generalized_pochhammer::{
    primitive_float_generalized_pochhammer, primitive_float_generalized_pochhammer_rational,
};
use malachite_float::test_util::bench::bucketers::{
    pair_float_max_complexity_bucketer,
    quadruple_1_2_3_float_float_primitive_int_max_complexity_bucketer,
    triple_1_2_float_max_complexity_bucketer,
    triple_float_float_primitive_int_max_complexity_bucketer,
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
    register_demo!(runner, demo_float_generalized_pochhammer);
    register_demo!(runner, demo_float_generalized_pochhammer_debug);
    register_demo!(runner, demo_float_generalized_pochhammer_extreme);
    register_demo!(runner, demo_float_generalized_pochhammer_extreme_debug);
    register_demo!(runner, demo_float_generalized_pochhammer_val_ref);
    register_demo!(runner, demo_float_generalized_pochhammer_val_ref_debug);
    register_demo!(runner, demo_float_generalized_pochhammer_ref_val);
    register_demo!(runner, demo_float_generalized_pochhammer_ref_val_debug);
    register_demo!(runner, demo_float_generalized_pochhammer_ref_ref);
    register_demo!(runner, demo_float_generalized_pochhammer_ref_ref_debug);
    register_demo!(runner, demo_float_generalized_pochhammer_assign);
    register_demo!(runner, demo_float_generalized_pochhammer_assign_debug);
    register_demo!(runner, demo_float_generalized_pochhammer_assign_ref);
    register_demo!(runner, demo_float_generalized_pochhammer_assign_ref_debug);
    register_demo!(runner, demo_float_generalized_pochhammer_prec);
    register_demo!(runner, demo_float_generalized_pochhammer_prec_debug);
    register_demo!(runner, demo_float_generalized_pochhammer_prec_extreme);
    register_demo!(runner, demo_float_generalized_pochhammer_prec_extreme_debug);
    register_demo!(runner, demo_float_generalized_pochhammer_prec_val_ref);
    register_demo!(runner, demo_float_generalized_pochhammer_prec_val_ref_debug);
    register_demo!(runner, demo_float_generalized_pochhammer_prec_ref_val);
    register_demo!(runner, demo_float_generalized_pochhammer_prec_ref_val_debug);
    register_demo!(runner, demo_float_generalized_pochhammer_prec_ref_ref);
    register_demo!(runner, demo_float_generalized_pochhammer_prec_ref_ref_debug);
    register_demo!(runner, demo_float_generalized_pochhammer_prec_assign);
    register_demo!(runner, demo_float_generalized_pochhammer_prec_assign_debug);
    register_demo!(runner, demo_float_generalized_pochhammer_prec_assign_ref);
    register_demo!(
        runner,
        demo_float_generalized_pochhammer_prec_assign_ref_debug
    );
    register_demo!(runner, demo_float_generalized_pochhammer_round);
    register_demo!(runner, demo_float_generalized_pochhammer_round_debug);
    register_demo!(runner, demo_float_generalized_pochhammer_round_extreme);
    register_demo!(
        runner,
        demo_float_generalized_pochhammer_round_extreme_debug
    );
    register_demo!(runner, demo_float_generalized_pochhammer_round_val_ref);
    register_demo!(
        runner,
        demo_float_generalized_pochhammer_round_val_ref_debug
    );
    register_demo!(runner, demo_float_generalized_pochhammer_round_ref_val);
    register_demo!(
        runner,
        demo_float_generalized_pochhammer_round_ref_val_debug
    );
    register_demo!(runner, demo_float_generalized_pochhammer_round_ref_ref);
    register_demo!(
        runner,
        demo_float_generalized_pochhammer_round_ref_ref_debug
    );
    register_demo!(runner, demo_float_generalized_pochhammer_round_assign);
    register_demo!(runner, demo_float_generalized_pochhammer_round_assign_debug);
    register_demo!(runner, demo_float_generalized_pochhammer_round_assign_ref);
    register_demo!(
        runner,
        demo_float_generalized_pochhammer_round_assign_ref_debug
    );
    register_demo!(runner, demo_float_generalized_pochhammer_prec_round);
    register_demo!(runner, demo_float_generalized_pochhammer_prec_round_debug);
    register_demo!(runner, demo_float_generalized_pochhammer_prec_round_extreme);
    register_demo!(
        runner,
        demo_float_generalized_pochhammer_prec_round_extreme_debug
    );
    register_demo!(runner, demo_float_generalized_pochhammer_prec_round_val_ref);
    register_demo!(
        runner,
        demo_float_generalized_pochhammer_prec_round_val_ref_debug
    );
    register_demo!(runner, demo_float_generalized_pochhammer_prec_round_ref_val);
    register_demo!(
        runner,
        demo_float_generalized_pochhammer_prec_round_ref_val_debug
    );
    register_demo!(runner, demo_float_generalized_pochhammer_prec_round_ref_ref);
    register_demo!(
        runner,
        demo_float_generalized_pochhammer_prec_round_ref_ref_debug
    );
    register_demo!(runner, demo_float_generalized_pochhammer_prec_round_assign);
    register_demo!(
        runner,
        demo_float_generalized_pochhammer_prec_round_assign_debug
    );
    register_demo!(
        runner,
        demo_float_generalized_pochhammer_prec_round_assign_ref
    );
    register_demo!(
        runner,
        demo_float_generalized_pochhammer_prec_round_assign_ref_debug
    );
    register_primitive_float_demos!(runner, demo_primitive_float_generalized_pochhammer);
    register_demo!(runner, demo_generalized_pochhammer_rational_prec);
    register_demo!(runner, demo_generalized_pochhammer_rational_prec_debug);
    register_demo!(runner, demo_generalized_pochhammer_rational_prec_val_ref);
    register_demo!(
        runner,
        demo_generalized_pochhammer_rational_prec_val_ref_debug
    );
    register_demo!(runner, demo_generalized_pochhammer_rational_prec_ref_val);
    register_demo!(
        runner,
        demo_generalized_pochhammer_rational_prec_ref_val_debug
    );
    register_demo!(runner, demo_generalized_pochhammer_rational_prec_ref_ref);
    register_demo!(
        runner,
        demo_generalized_pochhammer_rational_prec_ref_ref_debug
    );
    register_demo!(runner, demo_generalized_pochhammer_rational_prec_round);
    register_demo!(
        runner,
        demo_generalized_pochhammer_rational_prec_round_debug
    );
    register_demo!(
        runner,
        demo_generalized_pochhammer_rational_prec_round_val_ref
    );
    register_demo!(
        runner,
        demo_generalized_pochhammer_rational_prec_round_val_ref_debug
    );
    register_demo!(
        runner,
        demo_generalized_pochhammer_rational_prec_round_ref_val
    );
    register_demo!(
        runner,
        demo_generalized_pochhammer_rational_prec_round_ref_val_debug
    );
    register_demo!(
        runner,
        demo_generalized_pochhammer_rational_prec_round_ref_ref
    );
    register_demo!(
        runner,
        demo_generalized_pochhammer_rational_prec_round_ref_ref_debug
    );
    register_primitive_float_demos!(runner, demo_primitive_float_generalized_pochhammer_rational);

    register_bench!(
        runner,
        benchmark_float_generalized_pochhammer_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_float_generalized_pochhammer_assign_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_float_generalized_pochhammer_prec_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_float_generalized_pochhammer_prec_assign_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_float_generalized_pochhammer_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_float_generalized_pochhammer_round_assign_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_float_generalized_pochhammer_prec_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_float_generalized_pochhammer_prec_round_assign_evaluation_strategy
    );
    register_primitive_float_benches!(runner, benchmark_primitive_float_generalized_pochhammer);
    register_bench!(
        runner,
        benchmark_generalized_pochhammer_rational_prec_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_generalized_pochhammer_rational_prec_round_evaluation_strategy
    );
    register_primitive_float_benches!(
        runner,
        benchmark_primitive_float_generalized_pochhammer_rational
    );
}

fn demo_float_generalized_pochhammer(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y) in float_pair_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let y_old = y.clone();
        println!(
            "generalized_pochhammer({}, {}) = {}",
            x_old,
            y_old,
            x.generalized_pochhammer(y)
        );
    }
}

fn demo_float_generalized_pochhammer_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y) in float_pair_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let y_old = y.clone();
        println!(
            "generalized_pochhammer({:#x}, {:#x}) = {:#x}",
            ComparableFloat(x_old),
            ComparableFloat(y_old),
            ComparableFloat(x.generalized_pochhammer(y))
        );
    }
}

fn demo_float_generalized_pochhammer_extreme(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y) in float_pair_gen_var_10().get(gm, config).take(limit) {
        let x_old = x.clone();
        let y_old = y.clone();
        println!(
            "generalized_pochhammer({}, {}) = {}",
            x_old,
            y_old,
            x.generalized_pochhammer(y)
        );
    }
}

fn demo_float_generalized_pochhammer_extreme_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y) in float_pair_gen_var_10().get(gm, config).take(limit) {
        let x_old = x.clone();
        let y_old = y.clone();
        println!(
            "generalized_pochhammer({:#x}, {:#x}) = {:#x}",
            ComparableFloat(x_old),
            ComparableFloat(y_old),
            ComparableFloat(x.generalized_pochhammer(y))
        );
    }
}

fn demo_float_generalized_pochhammer_val_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y) in float_pair_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        println!(
            "generalized_pochhammer({}, &{}) = {}",
            x_old,
            y,
            x.generalized_pochhammer(&y)
        );
    }
}

fn demo_float_generalized_pochhammer_val_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y) in float_pair_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        println!(
            "generalized_pochhammer({:#x}, &{:#x}) = {:#x}",
            ComparableFloat(x_old),
            ComparableFloatRef(&y),
            ComparableFloat(x.generalized_pochhammer(&y))
        );
    }
}

fn demo_float_generalized_pochhammer_ref_val(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y) in float_pair_gen().get(gm, config).take(limit) {
        let y_old = y.clone();
        println!(
            "generalized_pochhammer(&{}, {}) = {}",
            x,
            y_old,
            (&x).generalized_pochhammer(y)
        );
    }
}

fn demo_float_generalized_pochhammer_ref_val_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y) in float_pair_gen().get(gm, config).take(limit) {
        let y_old = y.clone();
        println!(
            "generalized_pochhammer(&{:#x}, {:#x}) = {:#x}",
            ComparableFloatRef(&x),
            ComparableFloat(y_old),
            ComparableFloat((&x).generalized_pochhammer(y))
        );
    }
}

fn demo_float_generalized_pochhammer_ref_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y) in float_pair_gen().get(gm, config).take(limit) {
        println!(
            "generalized_pochhammer(&{}, &{}) = {}",
            x,
            y,
            (&x).generalized_pochhammer(&y)
        );
    }
}

fn demo_float_generalized_pochhammer_ref_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y) in float_pair_gen().get(gm, config).take(limit) {
        println!(
            "generalized_pochhammer(&{:#x}, &{:#x}) = {:#x}",
            ComparableFloatRef(&x),
            ComparableFloatRef(&y),
            ComparableFloat((&x).generalized_pochhammer(&y))
        );
    }
}

fn demo_float_generalized_pochhammer_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, y) in float_pair_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        x.generalized_pochhammer_assign(y.clone());
        println!("x := {x_old}; x.generalized_pochhammer_assign({y}); x = {x}");
    }
}

fn demo_float_generalized_pochhammer_assign_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, y) in float_pair_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        x.generalized_pochhammer_assign(y.clone());
        println!(
            "x := {:#x}; x.generalized_pochhammer_assign({:#x}); x = {:#x}",
            ComparableFloat(x_old),
            ComparableFloat(y),
            ComparableFloat(x)
        );
    }
}

fn demo_float_generalized_pochhammer_assign_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, y) in float_pair_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        x.generalized_pochhammer_assign(&y);
        println!("x := {x_old}; x.generalized_pochhammer_assign(&{y}); x = {x}");
    }
}

fn demo_float_generalized_pochhammer_assign_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y) in float_pair_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        x.generalized_pochhammer_assign(&y);
        println!(
            "x := {:#x}; x.generalized_pochhammer_assign(&{:#x}); x = {:#x}",
            ComparableFloat(x_old),
            ComparableFloat(y),
            ComparableFloat(x)
        );
    }
}

fn demo_float_generalized_pochhammer_prec(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec) in float_float_unsigned_triple_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        println!(
            "({}).generalized_pochhammer_prec({}, {}) = {:?}",
            x_old,
            y_old,
            prec,
            x.generalized_pochhammer_prec(y, prec)
        );
    }
}

fn demo_float_generalized_pochhammer_prec_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec) in float_float_unsigned_triple_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (generalized_pochhammer, o) = x.generalized_pochhammer_prec(y, prec);
        println!(
            "({:#x}).generalized_pochhammer_prec({:#x}, {}) = ({:#x}, {:?})",
            ComparableFloat(x_old),
            ComparableFloat(y_old),
            prec,
            ComparableFloat(generalized_pochhammer),
            o
        );
    }
}

fn demo_float_generalized_pochhammer_prec_extreme(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec) in float_float_unsigned_triple_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        println!(
            "({}).generalized_pochhammer_prec({}, {}) = {:?}",
            x_old,
            y_old,
            prec,
            x.generalized_pochhammer_prec(y, prec)
        );
    }
}

fn demo_float_generalized_pochhammer_prec_extreme_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec) in float_float_unsigned_triple_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (generalized_pochhammer, o) = x.generalized_pochhammer_prec(y, prec);
        println!(
            "({:#x}).generalized_pochhammer_prec({:#x}, {}) = ({:#x}, {:?})",
            ComparableFloat(x_old),
            ComparableFloat(y_old),
            prec,
            ComparableFloat(generalized_pochhammer),
            o
        );
    }
}

fn demo_float_generalized_pochhammer_prec_val_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec) in float_float_unsigned_triple_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        println!(
            "({}).generalized_pochhammer_prec_val_ref(&{}, {}) = {:?}",
            x_old,
            y,
            prec,
            x.generalized_pochhammer_prec_val_ref(&y, prec)
        );
    }
}

fn demo_float_generalized_pochhammer_prec_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec) in float_float_unsigned_triple_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (generalized_pochhammer, o) = x.generalized_pochhammer_prec_val_ref(&y, prec);
        println!(
            "({:#x}).generalized_pochhammer_prec_val_ref(&{:#x}, {}) = ({:#x}, {:?})",
            ComparableFloat(x_old),
            ComparableFloat(y),
            prec,
            ComparableFloat(generalized_pochhammer),
            o
        );
    }
}

fn demo_float_generalized_pochhammer_prec_ref_val(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec) in float_float_unsigned_triple_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        println!(
            "(&{}).generalized_pochhammer_prec_ref_val({}, {}) = {:?}",
            x,
            y_old,
            prec,
            x.generalized_pochhammer_prec_ref_val(y, prec)
        );
    }
}

fn demo_float_generalized_pochhammer_prec_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec) in float_float_unsigned_triple_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        let (generalized_pochhammer, o) = x.generalized_pochhammer_prec_ref_val(y, prec);
        println!(
            "(&{:#x}).generalized_pochhammer_prec_ref_val({:#x}, {}) = ({:#x}, {:?})",
            ComparableFloat(x),
            ComparableFloat(y_old),
            prec,
            ComparableFloat(generalized_pochhammer),
            o
        );
    }
}

fn demo_float_generalized_pochhammer_prec_ref_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec) in float_float_unsigned_triple_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        println!(
            "(&{}).generalized_pochhammer_prec_ref_ref(&{}, {}) = {:?}",
            x,
            y,
            prec,
            x.generalized_pochhammer_prec_ref_ref(&y, prec)
        );
    }
}

fn demo_float_generalized_pochhammer_prec_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec) in float_float_unsigned_triple_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let (generalized_pochhammer, o) = x.generalized_pochhammer_prec_ref_ref(&y, prec);
        println!(
            "(&{:#x}).generalized_pochhammer_prec_ref_ref(&{:#x}, {}) = ({:#x}, {:?})",
            ComparableFloat(x),
            ComparableFloat(y),
            prec,
            ComparableFloat(generalized_pochhammer),
            o
        );
    }
}

fn demo_float_generalized_pochhammer_prec_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, y, prec) in float_float_unsigned_triple_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        x.generalized_pochhammer_prec_assign(y, prec);
        println!("x := {x_old}; x.generalized_pochhammer_prec_assign({y_old}, {prec}); x = {x}");
    }
}

fn demo_float_generalized_pochhammer_prec_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, prec) in float_float_unsigned_triple_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let o = x.generalized_pochhammer_prec_assign(y, prec);
        println!(
            "x := {:#x}; x.generalized_pochhammer_prec_assign({:#x}, {}) = {:?}; x = {:#x}",
            ComparableFloat(x_old),
            ComparableFloat(y_old),
            prec,
            o,
            ComparableFloat(x)
        );
    }
}

fn demo_float_generalized_pochhammer_prec_assign_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, prec) in float_float_unsigned_triple_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        x.generalized_pochhammer_prec_assign_ref(&y, prec);
        println!("x := {x_old}; x.generalized_pochhammer_prec_assign({y}, {prec}); x = {x}");
    }
}

fn demo_float_generalized_pochhammer_prec_assign_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, prec) in float_float_unsigned_triple_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let o = x.generalized_pochhammer_prec_assign_ref(&y, prec);
        println!(
            "x := {:#x}; x.generalized_pochhammer_prec_assign({:#x}, {}) = {:?}; x = {:#x}",
            ComparableFloat(x_old),
            ComparableFloat(y),
            prec,
            o,
            ComparableFloat(x)
        );
    }
}

fn demo_float_generalized_pochhammer_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, rm) in float_float_generalized_pochhammer_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        println!(
            "({}).generalized_pochhammer_round({}, {}) = {:?}",
            x_old,
            y_old,
            rm,
            x.generalized_pochhammer_round(y, rm)
        );
    }
}

fn demo_float_generalized_pochhammer_round_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, rm) in float_float_generalized_pochhammer_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (generalized_pochhammer, o) = x.generalized_pochhammer_round(y, rm);
        println!(
            "({:#x}).generalized_pochhammer_round({:#x}, {}) = ({:#x}, {:?})",
            ComparableFloat(x_old),
            ComparableFloat(y_old),
            rm,
            ComparableFloat(generalized_pochhammer),
            o
        );
    }
}

fn demo_float_generalized_pochhammer_round_extreme(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, rm) in float_float_generalized_pochhammer_rm_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        println!(
            "({}).generalized_pochhammer_round({}, {}) = {:?}",
            x_old,
            y_old,
            rm,
            x.generalized_pochhammer_round(y, rm)
        );
    }
}

fn demo_float_generalized_pochhammer_round_extreme_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, rm) in float_float_generalized_pochhammer_rm_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (generalized_pochhammer, o) = x.generalized_pochhammer_round(y, rm);
        println!(
            "({:#x}).generalized_pochhammer_round({:#x}, {}) = ({:#x}, {:?})",
            ComparableFloat(x_old),
            ComparableFloat(y_old),
            rm,
            ComparableFloat(generalized_pochhammer),
            o
        );
    }
}

fn demo_float_generalized_pochhammer_round_val_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, rm) in float_float_generalized_pochhammer_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        println!(
            "({}).generalized_pochhammer_round_val_ref(&{}, {}) = {:?}",
            x_old,
            y,
            rm,
            x.generalized_pochhammer_round_val_ref(&y, rm)
        );
    }
}

fn demo_float_generalized_pochhammer_round_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, rm) in float_float_generalized_pochhammer_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (generalized_pochhammer, o) = x.generalized_pochhammer_round_val_ref(&y, rm);
        println!(
            "({:#x}).generalized_pochhammer_round_val_ref(&{:#x}, {}) = ({:#x}, {:?})",
            ComparableFloat(x_old),
            ComparableFloat(y),
            rm,
            ComparableFloat(generalized_pochhammer),
            o
        );
    }
}

fn demo_float_generalized_pochhammer_round_ref_val(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, rm) in float_float_generalized_pochhammer_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        println!(
            "(&{}).generalized_pochhammer_round_ref_val({}, {}) = {:?}",
            x,
            y_old,
            rm,
            x.generalized_pochhammer_round_ref_val(y, rm)
        );
    }
}

fn demo_float_generalized_pochhammer_round_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, rm) in float_float_generalized_pochhammer_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        let (generalized_pochhammer, o) = x.generalized_pochhammer_round_ref_val(y, rm);
        println!(
            "(&{:#x}).generalized_pochhammer_round_ref_val({:#x}, {}) = ({:#x}, {:?})",
            ComparableFloat(x),
            ComparableFloat(y_old),
            rm,
            ComparableFloat(generalized_pochhammer),
            o
        );
    }
}

fn demo_float_generalized_pochhammer_round_ref_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, rm) in float_float_generalized_pochhammer_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        println!(
            "(&{}).generalized_pochhammer_round_ref_ref(&{}, {}) = {:?}",
            x,
            y,
            rm,
            x.generalized_pochhammer_round_ref_ref(&y, rm)
        );
    }
}

fn demo_float_generalized_pochhammer_round_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, rm) in float_float_generalized_pochhammer_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let (generalized_pochhammer, o) = x.generalized_pochhammer_round_ref_ref(&y, rm);
        println!(
            "(&{:#x}).generalized_pochhammer_round_ref_ref(&{:#x}, {}) = ({:#x}, {:?})",
            ComparableFloat(x),
            ComparableFloat(y),
            rm,
            ComparableFloat(generalized_pochhammer),
            o
        );
    }
}

fn demo_float_generalized_pochhammer_round_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, y, rm) in float_float_generalized_pochhammer_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        x.generalized_pochhammer_round_assign(y, rm);
        println!("x := {x_old}; x.generalized_pochhammer_round_assign({y_old}, {rm}); x = {x}");
    }
}

fn demo_float_generalized_pochhammer_round_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, rm) in float_float_generalized_pochhammer_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let o = x.generalized_pochhammer_round_assign(y, rm);
        println!(
            "x := {:#x}; x.generalized_pochhammer_round_assign({:#x}, {}) = {:?}; x = {:#x}",
            ComparableFloat(x_old),
            ComparableFloat(y_old),
            rm,
            o,
            ComparableFloat(x)
        );
    }
}

fn demo_float_generalized_pochhammer_round_assign_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, rm) in float_float_generalized_pochhammer_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        x.generalized_pochhammer_round_assign_ref(&y, rm);
        println!("x := {x_old}; x.generalized_pochhammer_round_assign({y}, {rm}); x = {x}");
    }
}

fn demo_float_generalized_pochhammer_round_assign_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, rm) in float_float_generalized_pochhammer_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let o = x.generalized_pochhammer_round_assign_ref(&y, rm);
        println!(
            "x := {:#x}; x.generalized_pochhammer_round_assign({:#x}, {}) = {:?}; x = {:#x}",
            ComparableFloat(x_old),
            ComparableFloat(y),
            rm,
            o,
            ComparableFloat(x)
        );
    }
}

fn demo_float_generalized_pochhammer_prec_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec, rm) in float_float_generalized_pochhammer_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        println!(
            "({}).generalized_pochhammer_prec_round({}, {}, {}) = {:?}",
            x_old,
            y_old,
            prec,
            rm,
            x.generalized_pochhammer_prec_round(y, prec, rm)
        );
    }
}

fn demo_float_generalized_pochhammer_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, rm) in float_float_generalized_pochhammer_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (generalized_pochhammer, o) = x.generalized_pochhammer_prec_round(y, prec, rm);
        println!(
            "({:#x}).generalized_pochhammer_prec_round({:#x}, {}, {}) = ({:#x}, {:?})",
            ComparableFloat(x_old),
            ComparableFloat(y_old),
            prec,
            rm,
            ComparableFloat(generalized_pochhammer),
            o
        );
    }
}

fn demo_float_generalized_pochhammer_prec_round_extreme(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, rm) in float_float_generalized_pochhammer_prec_and_rm_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        println!(
            "({}).generalized_pochhammer_prec_round({}, {}, {}) = {:?}",
            x_old,
            y_old,
            prec,
            rm,
            x.generalized_pochhammer_prec_round(y, prec, rm)
        );
    }
}

fn demo_float_generalized_pochhammer_prec_round_extreme_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, rm) in float_float_generalized_pochhammer_prec_and_rm_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (generalized_pochhammer, o) = x.generalized_pochhammer_prec_round(y, prec, rm);
        println!(
            "({:#x}).generalized_pochhammer_prec_round({:#x}, {}, {}) = ({:#x}, {:?})",
            ComparableFloat(x_old),
            ComparableFloat(y_old),
            prec,
            rm,
            ComparableFloat(generalized_pochhammer),
            o
        );
    }
}

fn demo_float_generalized_pochhammer_prec_round_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, rm) in float_float_generalized_pochhammer_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        println!(
            "({}).generalized_pochhammer_prec_round(&{}, {}, {}) = {:?}",
            x_old,
            y,
            prec,
            rm,
            x.generalized_pochhammer_prec_round_val_ref(&y, prec, rm)
        );
    }
}

fn demo_float_generalized_pochhammer_prec_round_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, rm) in float_float_generalized_pochhammer_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (generalized_pochhammer, o) = x.generalized_pochhammer_prec_round_val_ref(&y, prec, rm);
        println!(
            "({:#x}).generalized_pochhammer_prec_round_val_ref(&{:#x}, {}, {}) = ({:#x}, {:?})",
            ComparableFloat(x_old),
            ComparableFloat(y),
            prec,
            rm,
            ComparableFloat(generalized_pochhammer),
            o
        );
    }
}

fn demo_float_generalized_pochhammer_prec_round_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, rm) in float_float_generalized_pochhammer_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        println!(
            "(&{}).generalized_pochhammer_prec_round_ref_val({}, {}, {}) = {:?}",
            x,
            y_old,
            prec,
            rm,
            x.generalized_pochhammer_prec_round_ref_val(y, prec, rm)
        );
    }
}

fn demo_float_generalized_pochhammer_prec_round_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, rm) in float_float_generalized_pochhammer_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        let (generalized_pochhammer, o) = x.generalized_pochhammer_prec_round_ref_val(y, prec, rm);
        println!(
            "(&{:#x}).generalized_pochhammer_prec_round_ref_val({:#x}, {}, {}) = ({:#x}, {:?})",
            ComparableFloat(x),
            ComparableFloat(y_old),
            prec,
            rm,
            ComparableFloat(generalized_pochhammer),
            o
        );
    }
}

fn demo_float_generalized_pochhammer_prec_round_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, rm) in float_float_generalized_pochhammer_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        println!(
            "({}).generalized_pochhammer_prec_round({}, {}, {}) = {:?}",
            x,
            y,
            prec,
            rm,
            x.generalized_pochhammer_prec_round_ref_ref(&y, prec, rm)
        );
    }
}

fn demo_float_generalized_pochhammer_prec_round_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, rm) in float_float_generalized_pochhammer_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let (generalized_pochhammer, o) = x.generalized_pochhammer_prec_round_ref_ref(&y, prec, rm);
        println!(
            "({:#x}).generalized_pochhammer_prec_round_ref_ref(&{:#x}, {}, {}) = ({:#x}, {:?})",
            ComparableFloat(x),
            ComparableFloat(y),
            prec,
            rm,
            ComparableFloat(generalized_pochhammer),
            o
        );
    }
}

fn demo_float_generalized_pochhammer_prec_round_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, prec, rm) in float_float_generalized_pochhammer_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let o = x.generalized_pochhammer_prec_round_assign(y, prec, rm);
        println!(
            "x := {x_old}; x.generalized_pochhammer_prec_round({y_old}, {prec}, {rm}) = {o:?}; x = {x}"
        );
    }
}

fn demo_float_generalized_pochhammer_prec_round_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, prec, rm) in float_float_generalized_pochhammer_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let o = x.generalized_pochhammer_prec_round_assign(y, prec, rm);
        println!(
            "x := {:#x}; x.generalized_pochhammer_prec_round({:#x}, {}, {}) = {:?}; x = {:#x}",
            ComparableFloat(x_old),
            ComparableFloat(y_old),
            prec,
            rm,
            o,
            ComparableFloat(x)
        );
    }
}

fn demo_float_generalized_pochhammer_prec_round_assign_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, prec, rm) in float_float_generalized_pochhammer_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let o = x.generalized_pochhammer_prec_round_assign_ref(&y, prec, rm);
        println!(
            "x := {x_old}; x.generalized_pochhammer_prec_round_ref(&{y}, {prec}, {rm}) = {o:?}; x = {x}"
        );
    }
}

fn demo_float_generalized_pochhammer_prec_round_assign_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, prec, rm) in float_float_generalized_pochhammer_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let o = x.generalized_pochhammer_prec_round_assign_ref(&y, prec, rm);
        println!(
            "x := {:#x}; x.generalized_pochhammer_prec_round_ref(&{:#x}, {}, {}) = {:?}; x = {:#x}",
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
fn demo_primitive_float_generalized_pochhammer<T: PrimitiveFloat>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) where
    Float: From<T> + PartialOrd<T>,
    for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
{
    for (x, y) in primitive_float_pair_gen::<T>().get(gm, config).take(limit) {
        println!(
            "primitive_float_generalized_pochhammer({}, {}) = {}",
            NiceFloat(x),
            NiceFloat(y),
            NiceFloat(primitive_float_generalized_pochhammer(x, y))
        );
    }
}

fn demo_generalized_pochhammer_rational_prec(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec) in rational_rational_unsigned_triple_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        println!(
            "generalized_pochhammer_rational_prec({}, {}, {}) = {:?}",
            x_old,
            y_old,
            prec,
            Float::generalized_pochhammer_rational_prec(x, y, prec)
        );
    }
}

fn demo_generalized_pochhammer_rational_prec_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec) in rational_rational_unsigned_triple_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (generalized_pochhammer, o) = Float::generalized_pochhammer_rational_prec(x, y, prec);
        println!(
            "generalized_pochhammer_rational_prec({}, {}, {}) = ({:#x}, {:?})",
            x_old,
            y_old,
            prec,
            ComparableFloat(generalized_pochhammer),
            o
        );
    }
}

fn demo_generalized_pochhammer_rational_prec_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec) in rational_rational_unsigned_triple_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        println!(
            "generalized_pochhammer_rational_prec_val_ref({}, {}, {}) = {:?}",
            x_old,
            y,
            prec,
            Float::generalized_pochhammer_rational_prec_val_ref(x, &y, prec)
        );
    }
}

fn demo_generalized_pochhammer_rational_prec_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec) in rational_rational_unsigned_triple_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (generalized_pochhammer, o) =
            Float::generalized_pochhammer_rational_prec_val_ref(x, &y, prec);
        println!(
            "generalized_pochhammer_rational_prec_val_ref({}, {}, {}) = ({:#x}, {:?})",
            x_old,
            y,
            prec,
            ComparableFloat(generalized_pochhammer),
            o
        );
    }
}

fn demo_generalized_pochhammer_rational_prec_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec) in rational_rational_unsigned_triple_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        println!(
            "generalized_pochhammer_rational_prec_ref_val({}, {}, {}) = {:?}",
            x,
            y_old,
            prec,
            Float::generalized_pochhammer_rational_prec_ref_val(&x, y, prec)
        );
    }
}

fn demo_generalized_pochhammer_rational_prec_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec) in rational_rational_unsigned_triple_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        let (generalized_pochhammer, o) =
            Float::generalized_pochhammer_rational_prec_ref_val(&x, y, prec);
        println!(
            "generalized_pochhammer_rational_prec_ref_val({}, {}, {}) = ({:#x}, {:?})",
            x,
            y_old,
            prec,
            ComparableFloat(generalized_pochhammer),
            o
        );
    }
}

fn demo_generalized_pochhammer_rational_prec_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec) in rational_rational_unsigned_triple_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        println!(
            "generalized_pochhammer_rational_prec_ref_ref({}, {}, {}) = {:?}",
            x,
            y,
            prec,
            Float::generalized_pochhammer_rational_prec_ref_ref(&x, &y, prec)
        );
    }
}

fn demo_generalized_pochhammer_rational_prec_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec) in rational_rational_unsigned_triple_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (generalized_pochhammer, o) = Float::generalized_pochhammer_rational_prec(x, y, prec);
        println!(
            "generalized_pochhammer_rational_prec({}, {}, {}) = ({:#x}, {:?})",
            x_old,
            y_old,
            prec,
            ComparableFloat(generalized_pochhammer),
            o
        );
    }
}

fn demo_generalized_pochhammer_rational_prec_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec, rm) in rational_rational_generalized_pochhammer_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        println!(
            "generalized_pochhammer_rational_prec_round({}, {}, {}, {:?}) = {:?}",
            x_old,
            y_old,
            prec,
            rm,
            Float::generalized_pochhammer_rational_prec_round(x, y, prec, rm)
        );
    }
}

fn demo_generalized_pochhammer_rational_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, rm) in rational_rational_generalized_pochhammer_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (generalized_pochhammer, o) =
            Float::generalized_pochhammer_rational_prec_round(x, y, prec, rm);
        println!(
            "generalized_pochhammer_rational_prec_round({}, {}, {}, {:?}) = ({:#x}, {:?})",
            x_old,
            y_old,
            prec,
            rm,
            ComparableFloat(generalized_pochhammer),
            o
        );
    }
}

fn demo_generalized_pochhammer_rational_prec_round_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, rm) in rational_rational_generalized_pochhammer_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        println!(
            "generalized_pochhammer_rational_prec_round_val_ref({}, {}, {}, {:?}) = {:?}",
            x_old,
            y,
            prec,
            rm,
            Float::generalized_pochhammer_rational_prec_round_val_ref(x, &y, prec, rm)
        );
    }
}

fn demo_generalized_pochhammer_rational_prec_round_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, rm) in rational_rational_generalized_pochhammer_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (generalized_pochhammer, o) =
            Float::generalized_pochhammer_rational_prec_round_val_ref(x, &y, prec, rm);
        println!(
            "generalized_pochhammer_rational_prec_round_val_ref({}, {}, {}, {:?}) = ({:#x}, {:?})",
            x_old,
            y,
            prec,
            rm,
            ComparableFloat(generalized_pochhammer),
            o
        );
    }
}

fn demo_generalized_pochhammer_rational_prec_round_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, rm) in rational_rational_generalized_pochhammer_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        println!(
            "generalized_pochhammer_rational_prec_round_ref_val({}, {}, {}, {:?}) = {:?}",
            x,
            y_old,
            prec,
            rm,
            Float::generalized_pochhammer_rational_prec_round_ref_val(&x, y, prec, rm)
        );
    }
}

fn demo_generalized_pochhammer_rational_prec_round_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, rm) in rational_rational_generalized_pochhammer_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        let (generalized_pochhammer, o) =
            Float::generalized_pochhammer_rational_prec_round_ref_val(&x, y, prec, rm);
        println!(
            "generalized_pochhammer_rational_prec_round_ref_val({}, {}, {}, {:?}) = ({:#x}, {:?})",
            x,
            y_old,
            prec,
            rm,
            ComparableFloat(generalized_pochhammer),
            o
        );
    }
}

fn demo_generalized_pochhammer_rational_prec_round_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, rm) in rational_rational_generalized_pochhammer_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        println!(
            "generalized_pochhammer_rational_prec_round_ref_ref({}, {}, {}, {:?}) = {:?}",
            x,
            y,
            prec,
            rm,
            Float::generalized_pochhammer_rational_prec_round_ref_ref(&x, &y, prec, rm)
        );
    }
}

fn demo_generalized_pochhammer_rational_prec_round_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, rm) in rational_rational_generalized_pochhammer_prec_and_rm_gen()
        .get(gm, config)
        .take(limit)
    {
        let (generalized_pochhammer, o) =
            Float::generalized_pochhammer_rational_prec_round_ref_ref(&x, &y, prec, rm);
        println!(
            "generalized_pochhammer_rational_prec_round_ref_ref({}, {}, {}, {:?}) = ({:#x}, {:?})",
            x,
            y,
            prec,
            rm,
            ComparableFloat(generalized_pochhammer),
            o
        );
    }
}

#[allow(clippy::type_repetition_in_bounds)]
fn demo_primitive_float_generalized_pochhammer_rational<T: PrimitiveFloat>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) where
    Float: PartialOrd<T>,
    for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
{
    for (x, y) in rational_pair_gen().get(gm, config).take(limit) {
        println!(
            "primitive_float_generalized_pochhammer_rational({}, {}) = {}",
            x,
            y,
            NiceFloat(primitive_float_generalized_pochhammer_rational::<T>(&x, &y))
        );
    }
}

#[allow(clippy::no_effect, unused_must_use)]
fn benchmark_float_generalized_pochhammer_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Float.generalized_pochhammer(Float)",
        BenchmarkType::EvaluationStrategy,
        float_pair_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_float_max_complexity_bucketer("x", "y"),
        &mut [
            ("Float.generalized_pochhammer(Float)", &mut |(x, y)| {
                no_out!(x.generalized_pochhammer(y));
            }),
            ("Float.generalized_pochhammer(&Float)", &mut |(x, y)| {
                no_out!(x.generalized_pochhammer(&y));
            }),
            ("(&Float).generalized_pochhammer(Float)", &mut |(x, y)| {
                no_out!((&x).generalized_pochhammer(y));
            }),
            ("(&Float).generalized_pochhammer(&Float)", &mut |(x, y)| {
                no_out!((&x).generalized_pochhammer(&y));
            }),
        ],
    );
}

fn benchmark_float_generalized_pochhammer_assign_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Float.generalized_pochhammer_assign(Float)",
        BenchmarkType::EvaluationStrategy,
        float_pair_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_float_max_complexity_bucketer("x", "y"),
        &mut [
            (
                "Float.generalized_pochhammer_assign(Float)",
                &mut |(mut x, y)| {
                    x.generalized_pochhammer_assign(y);
                },
            ),
            (
                "Float.generalized_pochhammer_assign(&Float)",
                &mut |(mut x, y)| {
                    x.generalized_pochhammer_assign(&y);
                },
            ),
        ],
    );
}

fn benchmark_float_generalized_pochhammer_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Float.generalized_pochhammer_prec(Float, u64)",
        BenchmarkType::EvaluationStrategy,
        float_float_unsigned_triple_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_float_float_primitive_int_max_complexity_bucketer("x", "y", "prec"),
        &mut [
            (
                "Float.generalized_pochhammer_prec(Float, u64)",
                &mut |(x, y, prec)| {
                    no_out!(x.generalized_pochhammer_prec(y, prec));
                },
            ),
            (
                "Float.generalized_pochhammer_prec_val_ref(&Float, u64)",
                &mut |(x, y, prec)| {
                    no_out!(x.generalized_pochhammer_prec_val_ref(&y, prec));
                },
            ),
            (
                "(&Float).generalized_pochhammer_prec_ref_val(Float, u64)",
                &mut |(x, y, prec)| no_out!(x.generalized_pochhammer_prec_ref_val(y, prec)),
            ),
            (
                "(&Float).generalized_pochhammer_prec_ref_ref(&Float, u64)",
                &mut |(x, y, prec)| no_out!(x.generalized_pochhammer_prec_ref_ref(&y, prec)),
            ),
        ],
    );
}

fn benchmark_float_generalized_pochhammer_prec_assign_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Float.generalized_pochhammer_prec_assign(Float, u64)",
        BenchmarkType::EvaluationStrategy,
        float_float_unsigned_triple_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_float_float_primitive_int_max_complexity_bucketer("x", "y", "prec"),
        &mut [
            (
                "Float.generalized_pochhammer_prec_assign(Float, u64)",
                &mut |(mut x, y, prec)| {
                    no_out!(x.generalized_pochhammer_prec_assign(y, prec));
                },
            ),
            (
                "Float.generalized_pochhammer_prec_assign_ref(&Float, u64)",
                &mut |(mut x, y, prec)| no_out!(x.generalized_pochhammer_prec_assign_ref(&y, prec)),
            ),
        ],
    );
}

fn benchmark_float_generalized_pochhammer_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Float.generalized_pochhammer_round(Float, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        float_float_generalized_pochhammer_rm_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_2_float_max_complexity_bucketer("x", "y"),
        &mut [
            (
                "Float.generalized_pochhammer_round(Float, RoundingMode)",
                &mut |(x, y, rm)| {
                    no_out!(x.generalized_pochhammer_round(y, rm));
                },
            ),
            (
                "Float.generalized_pochhammer_round_val_ref(&Float, RoundingMode)",
                &mut |(x, y, rm)| no_out!(x.generalized_pochhammer_round_val_ref(&y, rm)),
            ),
            (
                "(&Float).generalized_pochhammer_round_ref_val(Float, RoundingMode)",
                &mut |(x, y, rm)| no_out!(x.generalized_pochhammer_round_ref_val(y, rm)),
            ),
            (
                "(&Float).generalized_pochhammer_round_ref_ref(&Float, RoundingMode)",
                &mut |(x, y, rm)| no_out!(x.generalized_pochhammer_round_ref_ref(&y, rm)),
            ),
        ],
    );
}

fn benchmark_float_generalized_pochhammer_round_assign_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Float.generalized_pochhammer_round_assign(Float, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        float_float_generalized_pochhammer_rm_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_2_float_max_complexity_bucketer("x", "y"),
        &mut [
            (
                "Float.generalized_pochhammer_round_assign(Float, RoundingMode)",
                &mut |(mut x, y, rm)| no_out!(x.generalized_pochhammer_round_assign(y, rm)),
            ),
            (
                "Float.generalized_pochhammer_round_assign_ref(&Float, RoundingMode)",
                &mut |(mut x, y, rm)| no_out!(x.generalized_pochhammer_round_assign_ref(&y, rm)),
            ),
        ],
    );
}

fn benchmark_float_generalized_pochhammer_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Float.generalized_pochhammer_prec_round(Float, u64, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        float_float_generalized_pochhammer_prec_and_rm_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_2_3_float_float_primitive_int_max_complexity_bucketer("x", "y", "prec"),
        &mut [
            (
                "Float.generalized_pochhammer_prec_round(Float, u64, RoundingMode)",
                &mut |(x, y, prec, rm)| no_out!(x.generalized_pochhammer_prec_round(y, prec, rm)),
            ),
            (
                "Float.generalized_pochhammer_prec_round_val_ref(&Float, u64, RoundingMode)",
                &mut |(x, y, prec, rm)| {
                    no_out!(x.generalized_pochhammer_prec_round_val_ref(&y, prec, rm));
                },
            ),
            (
                "(&Float).generalized_pochhammer_prec_round_ref_val(Float, u64, RoundingMode)",
                &mut |(x, y, prec, rm)| {
                    no_out!(x.generalized_pochhammer_prec_round_ref_val(y, prec, rm));
                },
            ),
            (
                "(&Float).generalized_pochhammer_prec_round_ref_ref(&Float, u64, RoundingMode)",
                &mut |(x, y, prec, rm)| {
                    no_out!(x.generalized_pochhammer_prec_round_ref_ref(&y, prec, rm));
                },
            ),
        ],
    );
}

fn benchmark_float_generalized_pochhammer_prec_round_assign_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Float.generalized_pochhammer_prec_round_assign(Float, u64, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        float_float_generalized_pochhammer_prec_and_rm_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_2_3_float_float_primitive_int_max_complexity_bucketer("x", "y", "prec"),
        &mut [
            (
                "Float.generalized_pochhammer_prec_round_assign(Float, u64, RoundingMode)",
                &mut |(mut x, y, prec, rm)| {
                    no_out!(x.generalized_pochhammer_prec_round_assign(y, prec, rm));
                },
            ),
            (
                "Float.generalized_pochhammer_prec_round_assign_ref(&Float, u64, RoundingMode)",
                &mut |(mut x, y, prec, rm)| {
                    no_out!(x.generalized_pochhammer_prec_round_assign_ref(&y, prec, rm));
                },
            ),
        ],
    );
}

#[allow(clippy::type_repetition_in_bounds)]
fn benchmark_primitive_float_generalized_pochhammer<T: PrimitiveFloat>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) where
    Float: From<T> + PartialOrd<T>,
    for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
{
    run_benchmark(
        &format!("primitive_float_generalized_pochhammer({})", T::NAME),
        BenchmarkType::EvaluationStrategy,
        primitive_float_pair_gen::<T>().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_max_primitive_float_bucketer("x", "y"),
        &mut [("malachite", &mut |(x, y)| {
            no_out!(primitive_float_generalized_pochhammer(x, y));
        })],
    );
}

fn benchmark_generalized_pochhammer_rational_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Float::generalized_pochhammer_rational_prec(Rational, Rational, u64)",
        BenchmarkType::EvaluationStrategy,
        rational_rational_unsigned_triple_gen_var_2().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_rational_rational_primitive_int_max_bit_bucketer("x", "y", "prec"),
        &mut [
            (
                "Float::generalized_pochhammer_rational_prec(Rational, Rational, u64)",
                &mut |(x, y, prec)| {
                    no_out!(Float::generalized_pochhammer_rational_prec(x, y, prec));
                },
            ),
            (
                "Float::generalized_pochhammer_rational_prec_val_ref(Rational, &Rational, u64)",
                &mut |(x, y, prec)| {
                    no_out!(Float::generalized_pochhammer_rational_prec_val_ref(
                        x, &y, prec
                    ));
                },
            ),
            (
                "Float::generalized_pochhammer_rational_prec_ref_val(&Rational, Rational, u64)",
                &mut |(x, y, prec)| {
                    no_out!(Float::generalized_pochhammer_rational_prec_ref_val(
                        &x, y, prec
                    ));
                },
            ),
            (
                "Float::generalized_pochhammer_rational_prec_ref_ref(&Rational, &Rational, u64)",
                &mut |(x, y, prec)| {
                    no_out!(Float::generalized_pochhammer_rational_prec_ref_ref(
                        &x, &y, prec
                    ));
                },
            ),
        ],
    );
}

fn benchmark_generalized_pochhammer_rational_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Float::generalized_pochhammer_rational_prec_round(Rational, Rational, u64, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        rational_rational_generalized_pochhammer_prec_and_rm_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_2_3_rational_rational_primitive_int_max_bit_bucketer("x", "y", "prec"),
        &mut [
            (
                "Float::generalized_pochhammer_rational_prec_round(Rational, Rational, u64, RoundingMode)",
                &mut |(x, y, prec, rm)| {
                    no_out!(Float::generalized_pochhammer_rational_prec_round(
                        x, y, prec, rm
                    ));
                },
            ),
            (
                "Float::generalized_pochhammer_rational_prec_round_val_ref(Rational, &Rational, u64, RoundingMode)",
                &mut |(x, y, prec, rm)| {
                    no_out!(Float::generalized_pochhammer_rational_prec_round_val_ref(
                        x, &y, prec, rm
                    ));
                },
            ),
            (
                "Float::generalized_pochhammer_rational_prec_round_ref_val(&Rational, Rational, u64, RoundingMode)",
                &mut |(x, y, prec, rm)| {
                    no_out!(Float::generalized_pochhammer_rational_prec_round_ref_val(
                        &x, y, prec, rm
                    ));
                },
            ),
            (
                "Float::generalized_pochhammer_rational_prec_round_ref_ref(&Rational, &Rational, u64, RoundingMode)",
                &mut |(x, y, prec, rm)| {
                    no_out!(Float::generalized_pochhammer_rational_prec_round_ref_ref(
                        &x, &y, prec, rm
                    ));
                },
            ),
        ],
    );
}

#[allow(clippy::type_repetition_in_bounds)]
fn benchmark_primitive_float_generalized_pochhammer_rational<T: PrimitiveFloat>(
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
            "primitive_float_generalized_pochhammer_rational_prec::<{}>(Rational, Rational)",
            T::NAME
        ),
        BenchmarkType::Single,
        rational_pair_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_rational_max_bit_bucketer("x", "y"),
        &mut [("Malachite", &mut |(x, y)| {
            no_out!(primitive_float_generalized_pochhammer_rational::<T>(&x, &y));
        })],
    );
}
