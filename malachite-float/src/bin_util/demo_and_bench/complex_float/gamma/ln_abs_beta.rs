// Copyright © 2027 Mikhail Hogrefe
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
    quadruple_1_complex_float_complexity_bucketer, sextuple_1_complex_float_complexity_bucketer,
};
use malachite_float::test_util::generators::{
    complex_float_ln_beta_part_precs_and_rms_gen, complex_float_ln_beta_rms_gen,
    complex_float_pair_part_precs_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComparableFloatRef};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_complex_float_ln_abs_beta_prec_round);
    register_demo!(runner, demo_complex_float_ln_abs_beta_prec_round_debug);
    register_demo!(runner, demo_complex_float_ln_abs_beta_prec_round_val_ref);
    register_demo!(
        runner,
        demo_complex_float_ln_abs_beta_prec_round_val_ref_debug
    );
    register_demo!(runner, demo_complex_float_ln_abs_beta_prec_round_ref_val);
    register_demo!(
        runner,
        demo_complex_float_ln_abs_beta_prec_round_ref_val_debug
    );
    register_demo!(runner, demo_complex_float_ln_abs_beta_prec_round_ref_ref);
    register_demo!(
        runner,
        demo_complex_float_ln_abs_beta_prec_round_ref_ref_debug
    );
    register_demo!(runner, demo_complex_float_ln_abs_beta_prec);
    register_demo!(runner, demo_complex_float_ln_abs_beta_prec_debug);
    register_demo!(runner, demo_complex_float_ln_abs_beta_prec_val_ref);
    register_demo!(runner, demo_complex_float_ln_abs_beta_prec_val_ref_debug);
    register_demo!(runner, demo_complex_float_ln_abs_beta_prec_ref_val);
    register_demo!(runner, demo_complex_float_ln_abs_beta_prec_ref_val_debug);
    register_demo!(runner, demo_complex_float_ln_abs_beta_prec_ref_ref);
    register_demo!(runner, demo_complex_float_ln_abs_beta_prec_ref_ref_debug);
    register_demo!(runner, demo_complex_float_ln_abs_beta_round);
    register_demo!(runner, demo_complex_float_ln_abs_beta_round_debug);
    register_demo!(runner, demo_complex_float_ln_abs_beta_round_val_ref);
    register_demo!(runner, demo_complex_float_ln_abs_beta_round_val_ref_debug);
    register_demo!(runner, demo_complex_float_ln_abs_beta_round_ref_val);
    register_demo!(runner, demo_complex_float_ln_abs_beta_round_ref_val_debug);
    register_demo!(runner, demo_complex_float_ln_abs_beta_round_ref_ref);
    register_demo!(runner, demo_complex_float_ln_abs_beta_round_ref_ref_debug);

    register_bench!(
        runner,
        benchmark_complex_float_ln_abs_beta_prec_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_ln_abs_beta_prec_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_ln_abs_beta_round_evaluation_strategy
    );
}

fn demo_complex_float_ln_abs_beta_prec_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec, _, rm, _) in complex_float_ln_beta_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (z, o) = x.ln_abs_beta_prec_round(y, prec, rm);
        println!("({x_old}).ln_abs_beta_prec_round({y_old}, {prec}, {rm}) = ({z}, {o:?})");
    }
}

fn demo_complex_float_ln_abs_beta_prec_round_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec, _, rm, _) in complex_float_ln_beta_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (z, o) = x.ln_abs_beta_prec_round(y, prec, rm);
        println!(
            "({:#x}).ln_abs_beta_prec_round({:#x}, {prec}, {rm}) = ({:#x}, {o:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableFloatRef(&z)
        );
    }
}

fn demo_complex_float_ln_abs_beta_prec_round_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, _, rm, _) in complex_float_ln_beta_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o) = x.ln_abs_beta_prec_round_val_ref(&y, prec, rm);
        println!("({x_old}).ln_abs_beta_prec_round_val_ref(&{y}, {prec}, {rm}) = ({z}, {o:?})");
    }
}

fn demo_complex_float_ln_abs_beta_prec_round_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, _, rm, _) in complex_float_ln_beta_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o) = x.ln_abs_beta_prec_round_val_ref(&y, prec, rm);
        println!(
            "({:#x}).ln_abs_beta_prec_round_val_ref(&{:#x}, {prec}, {rm}) = ({:#x}, {o:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableFloatRef(&z)
        );
    }
}

fn demo_complex_float_ln_abs_beta_prec_round_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, _, rm, _) in complex_float_ln_beta_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        let (z, o) = x.ln_abs_beta_prec_round_ref_val(y, prec, rm);
        println!("(&{x}).ln_abs_beta_prec_round_ref_val({y_old}, {prec}, {rm}) = ({z}, {o:?})");
    }
}

fn demo_complex_float_ln_abs_beta_prec_round_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, _, rm, _) in complex_float_ln_beta_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        let (z, o) = x.ln_abs_beta_prec_round_ref_val(y, prec, rm);
        println!(
            "(&{:#x}).ln_abs_beta_prec_round_ref_val({:#x}, {prec}, {rm}) = ({:#x}, {o:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&y_old),
            ComparableFloatRef(&z)
        );
    }
}

fn demo_complex_float_ln_abs_beta_prec_round_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, _, rm, _) in complex_float_ln_beta_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o) = x.ln_abs_beta_prec_round_ref_ref(&y, prec, rm);
        println!("(&{x}).ln_abs_beta_prec_round_ref_ref(&{y}, {prec}, {rm}) = ({z}, {o:?})");
    }
}

fn demo_complex_float_ln_abs_beta_prec_round_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, _, rm, _) in complex_float_ln_beta_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o) = x.ln_abs_beta_prec_round_ref_ref(&y, prec, rm);
        println!(
            "(&{:#x}).ln_abs_beta_prec_round_ref_ref(&{:#x}, {prec}, {rm}) = ({:#x}, {o:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&y),
            ComparableFloatRef(&z)
        );
    }
}

fn benchmark_complex_float_ln_abs_beta_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.ln_abs_beta_prec_round(ComplexFloat, u64, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_ln_beta_part_precs_and_rms_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &sextuple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.ln_abs_beta_prec_round(ComplexFloat, u64, RoundingMode)",
                &mut |(x, y, prec, _, rm, _)| {
                    no_out!(x.ln_abs_beta_prec_round(y, prec, rm));
                },
            ),
            (
                "ComplexFloat.ln_abs_beta_prec_round_val_ref(&ComplexFloat, u64, RoundingMode)",
                &mut |(x, y, prec, _, rm, _)| {
                    no_out!(x.ln_abs_beta_prec_round_val_ref(&y, prec, rm));
                },
            ),
            (
                "(&ComplexFloat).ln_abs_beta_prec_round_ref_val(ComplexFloat, u64, RoundingMode)",
                &mut |(x, y, prec, _, rm, _)| {
                    no_out!(x.ln_abs_beta_prec_round_ref_val(y, prec, rm));
                },
            ),
            (
                "(&ComplexFloat).ln_abs_beta_prec_round_ref_ref(&ComplexFloat, u64, RoundingMode)",
                &mut |(x, y, prec, _, rm, _)| {
                    no_out!(x.ln_abs_beta_prec_round_ref_ref(&y, prec, rm));
                },
            ),
        ],
    );
}

fn demo_complex_float_ln_abs_beta_prec(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec, _) in complex_float_pair_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (z, o) = x.ln_abs_beta_prec(y, prec);
        println!("({x_old}).ln_abs_beta_prec({y_old}, {prec}) = ({z}, {o:?})");
    }
}

fn demo_complex_float_ln_abs_beta_prec_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec, _) in complex_float_pair_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (z, o) = x.ln_abs_beta_prec(y, prec);
        println!(
            "({:#x}).ln_abs_beta_prec({:#x}, {prec}) = ({:#x}, {o:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableFloatRef(&z)
        );
    }
}

fn demo_complex_float_ln_abs_beta_prec_val_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec, _) in complex_float_pair_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o) = x.ln_abs_beta_prec_val_ref(&y, prec);
        println!("({x_old}).ln_abs_beta_prec_val_ref(&{y}, {prec}) = ({z}, {o:?})");
    }
}

fn demo_complex_float_ln_abs_beta_prec_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, _) in complex_float_pair_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o) = x.ln_abs_beta_prec_val_ref(&y, prec);
        println!(
            "({:#x}).ln_abs_beta_prec_val_ref(&{:#x}, {prec}) = ({:#x}, {o:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableFloatRef(&z)
        );
    }
}

fn demo_complex_float_ln_abs_beta_prec_ref_val(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec, _) in complex_float_pair_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        let (z, o) = x.ln_abs_beta_prec_ref_val(y, prec);
        println!("(&{x}).ln_abs_beta_prec_ref_val({y_old}, {prec}) = ({z}, {o:?})");
    }
}

fn demo_complex_float_ln_abs_beta_prec_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, _) in complex_float_pair_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        let (z, o) = x.ln_abs_beta_prec_ref_val(y, prec);
        println!(
            "(&{:#x}).ln_abs_beta_prec_ref_val({:#x}, {prec}) = ({:#x}, {o:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&y_old),
            ComparableFloatRef(&z)
        );
    }
}

fn demo_complex_float_ln_abs_beta_prec_ref_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec, _) in complex_float_pair_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o) = x.ln_abs_beta_prec_ref_ref(&y, prec);
        println!("(&{x}).ln_abs_beta_prec_ref_ref(&{y}, {prec}) = ({z}, {o:?})");
    }
}

fn demo_complex_float_ln_abs_beta_prec_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, _) in complex_float_pair_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o) = x.ln_abs_beta_prec_ref_ref(&y, prec);
        println!(
            "(&{:#x}).ln_abs_beta_prec_ref_ref(&{:#x}, {prec}) = ({:#x}, {o:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&y),
            ComparableFloatRef(&z)
        );
    }
}

fn benchmark_complex_float_ln_abs_beta_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.ln_abs_beta_prec(ComplexFloat, u64)",
        BenchmarkType::EvaluationStrategy,
        complex_float_pair_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.ln_abs_beta_prec(ComplexFloat, u64)",
                &mut |(x, y, prec, _)| {
                    no_out!(x.ln_abs_beta_prec(y, prec));
                },
            ),
            (
                "ComplexFloat.ln_abs_beta_prec_val_ref(&ComplexFloat, u64)",
                &mut |(x, y, prec, _)| {
                    no_out!(x.ln_abs_beta_prec_val_ref(&y, prec));
                },
            ),
            (
                "(&ComplexFloat).ln_abs_beta_prec_ref_val(ComplexFloat, u64)",
                &mut |(x, y, prec, _)| {
                    no_out!(x.ln_abs_beta_prec_ref_val(y, prec));
                },
            ),
            (
                "(&ComplexFloat).ln_abs_beta_prec_ref_ref(&ComplexFloat, u64)",
                &mut |(x, y, prec, _)| {
                    no_out!(x.ln_abs_beta_prec_ref_ref(&y, prec));
                },
            ),
        ],
    );
}

fn demo_complex_float_ln_abs_beta_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, rm, _) in complex_float_ln_beta_rms_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let y_old = y.clone();
        let (z, o) = x.ln_abs_beta_round(y, rm);
        println!("({x_old}).ln_abs_beta_round({y_old}, {rm}) = ({z}, {o:?})");
    }
}

fn demo_complex_float_ln_abs_beta_round_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, rm, _) in complex_float_ln_beta_rms_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let y_old = y.clone();
        let (z, o) = x.ln_abs_beta_round(y, rm);
        println!(
            "({:#x}).ln_abs_beta_round({:#x}, {rm}) = ({:#x}, {o:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableFloatRef(&z)
        );
    }
}

fn demo_complex_float_ln_abs_beta_round_val_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, rm, _) in complex_float_ln_beta_rms_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (z, o) = x.ln_abs_beta_round_val_ref(&y, rm);
        println!("({x_old}).ln_abs_beta_round_val_ref(&{y}, {rm}) = ({z}, {o:?})");
    }
}

fn demo_complex_float_ln_abs_beta_round_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, rm, _) in complex_float_ln_beta_rms_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (z, o) = x.ln_abs_beta_round_val_ref(&y, rm);
        println!(
            "({:#x}).ln_abs_beta_round_val_ref(&{:#x}, {rm}) = ({:#x}, {o:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableFloatRef(&z)
        );
    }
}

fn demo_complex_float_ln_abs_beta_round_ref_val(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, rm, _) in complex_float_ln_beta_rms_gen().get(gm, config).take(limit) {
        let y_old = y.clone();
        let (z, o) = x.ln_abs_beta_round_ref_val(y, rm);
        println!("(&{x}).ln_abs_beta_round_ref_val({y_old}, {rm}) = ({z}, {o:?})");
    }
}

fn demo_complex_float_ln_abs_beta_round_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, rm, _) in complex_float_ln_beta_rms_gen().get(gm, config).take(limit) {
        let y_old = y.clone();
        let (z, o) = x.ln_abs_beta_round_ref_val(y, rm);
        println!(
            "(&{:#x}).ln_abs_beta_round_ref_val({:#x}, {rm}) = ({:#x}, {o:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&y_old),
            ComparableFloatRef(&z)
        );
    }
}

fn demo_complex_float_ln_abs_beta_round_ref_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, rm, _) in complex_float_ln_beta_rms_gen().get(gm, config).take(limit) {
        let (z, o) = x.ln_abs_beta_round_ref_ref(&y, rm);
        println!("(&{x}).ln_abs_beta_round_ref_ref(&{y}, {rm}) = ({z}, {o:?})");
    }
}

fn demo_complex_float_ln_abs_beta_round_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, rm, _) in complex_float_ln_beta_rms_gen().get(gm, config).take(limit) {
        let (z, o) = x.ln_abs_beta_round_ref_ref(&y, rm);
        println!(
            "(&{:#x}).ln_abs_beta_round_ref_ref(&{:#x}, {rm}) = ({:#x}, {o:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&y),
            ComparableFloatRef(&z)
        );
    }
}

fn benchmark_complex_float_ln_abs_beta_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.ln_abs_beta_round(ComplexFloat, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_ln_beta_rms_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.ln_abs_beta_round(ComplexFloat, RoundingMode)",
                &mut |(x, y, rm, _)| {
                    no_out!(x.ln_abs_beta_round(y, rm));
                },
            ),
            (
                "ComplexFloat.ln_abs_beta_round_val_ref(&ComplexFloat, RoundingMode)",
                &mut |(x, y, rm, _)| {
                    no_out!(x.ln_abs_beta_round_val_ref(&y, rm));
                },
            ),
            (
                "(&ComplexFloat).ln_abs_beta_round_ref_val(ComplexFloat, RoundingMode)",
                &mut |(x, y, rm, _)| {
                    no_out!(x.ln_abs_beta_round_ref_val(y, rm));
                },
            ),
            (
                "(&ComplexFloat).ln_abs_beta_round_ref_ref(&ComplexFloat, RoundingMode)",
                &mut |(x, y, rm, _)| {
                    no_out!(x.ln_abs_beta_round_ref_ref(&y, rm));
                },
            ),
        ],
    );
}
