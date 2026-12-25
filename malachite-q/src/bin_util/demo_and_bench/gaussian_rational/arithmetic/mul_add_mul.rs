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
use malachite_q::test_util::bench::bucketers::quadruple_gaussian_rational_max_bit_bucketer;
use malachite_q::test_util::generators::gaussian_rational_quadruple_gen;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_gaussian_rational_mul_add_mul);
    register_demo!(runner, demo_gaussian_rational_mul_add_mul_val_val_val_ref);
    register_demo!(runner, demo_gaussian_rational_mul_add_mul_val_val_ref_val);
    register_demo!(runner, demo_gaussian_rational_mul_add_mul_val_val_ref_ref);
    register_demo!(runner, demo_gaussian_rational_mul_add_mul_val_ref_val_val);
    register_demo!(runner, demo_gaussian_rational_mul_add_mul_val_ref_val_ref);
    register_demo!(runner, demo_gaussian_rational_mul_add_mul_val_ref_ref_val);
    register_demo!(runner, demo_gaussian_rational_mul_add_mul_val_ref_ref_ref);
    register_demo!(runner, demo_gaussian_rational_mul_add_mul_ref_ref_ref_ref);
    register_demo!(runner, demo_gaussian_rational_mul_add_mul_assign);
    register_demo!(
        runner,
        demo_gaussian_rational_mul_add_mul_assign_val_val_ref
    );
    register_demo!(
        runner,
        demo_gaussian_rational_mul_add_mul_assign_val_ref_val
    );
    register_demo!(
        runner,
        demo_gaussian_rational_mul_add_mul_assign_val_ref_ref
    );
    register_demo!(
        runner,
        demo_gaussian_rational_mul_add_mul_assign_ref_val_val
    );
    register_demo!(
        runner,
        demo_gaussian_rational_mul_add_mul_assign_ref_val_ref
    );
    register_demo!(
        runner,
        demo_gaussian_rational_mul_add_mul_assign_ref_ref_val
    );
    register_demo!(
        runner,
        demo_gaussian_rational_mul_add_mul_assign_ref_ref_ref
    );

    register_bench!(
        runner,
        benchmark_gaussian_rational_mul_add_mul_evaluation_strategy
    );
    register_bench!(runner, benchmark_gaussian_rational_mul_add_mul_algorithms);
    register_bench!(
        runner,
        benchmark_gaussian_rational_mul_add_mul_assign_evaluation_strategy
    );
}

fn demo_gaussian_rational_mul_add_mul(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, z, w) in gaussian_rational_quadruple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        let w_old = w.clone();
        println!(
            "({}).mul_add_mul({}, {}, {}) = {}",
            x_old,
            y_old,
            z_old,
            w_old,
            x.mul_add_mul(y, z, w)
        );
    }
}

fn demo_gaussian_rational_mul_add_mul_val_val_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w) in gaussian_rational_quadruple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        println!(
            "({}).mul_add_mul({}, {}, &({})) = {}",
            x_old,
            y_old,
            z_old,
            w,
            x.mul_add_mul(y, z, &w)
        );
    }
}

fn demo_gaussian_rational_mul_add_mul_val_val_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w) in gaussian_rational_quadruple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let w_old = w.clone();
        println!(
            "({}).mul_add_mul({}, &({}), {}) = {}",
            x_old,
            y_old,
            z,
            w_old,
            x.mul_add_mul(y, &z, w)
        );
    }
}

fn demo_gaussian_rational_mul_add_mul_val_val_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w) in gaussian_rational_quadruple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        println!(
            "({}).mul_add_mul({}, &({}), &({})) = {}",
            x_old,
            y_old,
            z,
            w,
            x.mul_add_mul(y, &z, &w)
        );
    }
}

fn demo_gaussian_rational_mul_add_mul_val_ref_val_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w) in gaussian_rational_quadruple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        let w_old = w.clone();
        println!(
            "({}).mul_add_mul(&({}), {}, {}) = {}",
            x_old,
            y,
            z_old,
            w_old,
            x.mul_add_mul(&y, z, w)
        );
    }
}

fn demo_gaussian_rational_mul_add_mul_val_ref_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w) in gaussian_rational_quadruple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        println!(
            "({}).mul_add_mul(&({}), {}, &({})) = {}",
            x_old,
            y,
            z_old,
            w,
            x.mul_add_mul(&y, z, &w)
        );
    }
}

fn demo_gaussian_rational_mul_add_mul_val_ref_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w) in gaussian_rational_quadruple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let w_old = w.clone();
        println!(
            "({}).mul_add_mul(&({}), &({}), {}) = {}",
            x_old,
            y,
            z,
            w_old,
            x.mul_add_mul(&y, &z, w)
        );
    }
}

fn demo_gaussian_rational_mul_add_mul_val_ref_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w) in gaussian_rational_quadruple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        println!(
            "({}).mul_add_mul(&({}), &({}), &({})) = {}",
            x_old,
            y,
            z,
            w,
            x.mul_add_mul(&y, &z, &w)
        );
    }
}

fn demo_gaussian_rational_mul_add_mul_ref_ref_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, z, w) in gaussian_rational_quadruple_gen()
        .get(gm, config)
        .take(limit)
    {
        println!(
            "(&({})).mul_add_mul(&({}), &({}), &({})) = {}",
            x,
            y,
            z,
            w,
            (&x).mul_add_mul(&y, &z, &w)
        );
    }
}

fn demo_gaussian_rational_mul_add_mul_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, y, z, w) in gaussian_rational_quadruple_gen()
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

fn demo_gaussian_rational_mul_add_mul_assign_val_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w) in gaussian_rational_quadruple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        x.mul_add_mul_assign(y, z, &w);
        println!("x := {x_old}; x.mul_add_mul_assign({y_old}, {z_old}, &({w})); x = {x}");
    }
}

fn demo_gaussian_rational_mul_add_mul_assign_val_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w) in gaussian_rational_quadruple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let w_old = w.clone();
        x.mul_add_mul_assign(y, &z, w);
        println!("x := {x_old}; x.mul_add_mul_assign({y_old}, &({z}), {w_old}); x = {x}");
    }
}

fn demo_gaussian_rational_mul_add_mul_assign_val_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w) in gaussian_rational_quadruple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        x.mul_add_mul_assign(y, &z, &w);
        println!("x := {x_old}; x.mul_add_mul_assign({y_old}, &({z}), &({w})); x = {x}");
    }
}

fn demo_gaussian_rational_mul_add_mul_assign_ref_val_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w) in gaussian_rational_quadruple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        let w_old = w.clone();
        x.mul_add_mul_assign(&y, z, w);
        println!("x := {x_old}; x.mul_add_mul_assign(&({y}), {z_old}, {w_old}); x = {x}");
    }
}

fn demo_gaussian_rational_mul_add_mul_assign_ref_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w) in gaussian_rational_quadruple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let z_old = z.clone();
        x.mul_add_mul_assign(&y, z, &w);
        println!("x := {x_old}; x.mul_add_mul_assign(&({y}), {z_old}, &({w})); x = {x}");
    }
}

fn demo_gaussian_rational_mul_add_mul_assign_ref_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w) in gaussian_rational_quadruple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let w_old = w.clone();
        x.mul_add_mul_assign(&y, &z, w);
        println!("x := {x_old}; x.mul_add_mul_assign(&({y}), &({z}), {w_old}); x = {x}");
    }
}

fn demo_gaussian_rational_mul_add_mul_assign_ref_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, z, w) in gaussian_rational_quadruple_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        x.mul_add_mul_assign(&y, &z, &w);
        println!("x := {x_old}; x.mul_add_mul_assign(&({y}), &({z}), &({w})); x = {x}");
    }
}

fn benchmark_gaussian_rational_mul_add_mul_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "GaussianRational.mul_add_mul(GaussianRational, GaussianRational, GaussianRational)",
        BenchmarkType::EvaluationStrategy,
        gaussian_rational_quadruple_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_gaussian_rational_max_bit_bucketer("x", "y", "z", "w"),
        &mut [
            (
                "GaussianRational.mul_add_mul(\
                GaussianRational, GaussianRational, GaussianRational)",
                &mut |(x, y, z, w)| no_out!(x.mul_add_mul(y, z, w)),
            ),
            (
                "GaussianRational.mul_add_mul(\
                GaussianRational, GaussianRational, &GaussianRational)",
                &mut |(x, y, z, w)| no_out!(x.mul_add_mul(y, z, &w)),
            ),
            (
                "GaussianRational.mul_add_mul(\
                GaussianRational, &GaussianRational, GaussianRational)",
                &mut |(x, y, z, w)| no_out!(x.mul_add_mul(y, &z, w)),
            ),
            (
                "GaussianRational.mul_add_mul(\
                GaussianRational, &GaussianRational, &GaussianRational)",
                &mut |(x, y, z, w)| no_out!(x.mul_add_mul(y, &z, &w)),
            ),
            (
                "GaussianRational.mul_add_mul(\
                &GaussianRational, GaussianRational, GaussianRational)",
                &mut |(x, y, z, w)| no_out!(x.mul_add_mul(&y, z, w)),
            ),
            (
                "GaussianRational.mul_add_mul(\
                &GaussianRational, GaussianRational, &GaussianRational)",
                &mut |(x, y, z, w)| no_out!(x.mul_add_mul(&y, z, &w)),
            ),
            (
                "GaussianRational.mul_add_mul(\
                &GaussianRational, &GaussianRational, GaussianRational)",
                &mut |(x, y, z, w)| no_out!(x.mul_add_mul(&y, &z, w)),
            ),
            (
                "GaussianRational.mul_add_mul(\
                &GaussianRational, &GaussianRational, &GaussianRational)",
                &mut |(x, y, z, w)| no_out!(x.mul_add_mul(&y, &z, &w)),
            ),
            (
                "(&GaussianRational).mul_add_mul(\
                &GaussianRational, &GaussianRational, &GaussianRational)",
                &mut |(x, y, z, w)| no_out!((&x).mul_add_mul(&y, &z, &w)),
            ),
        ],
    );
}

fn benchmark_gaussian_rational_mul_add_mul_algorithms(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "GaussianRational.mul_add_mul(GaussianRational, GaussianRational, GaussianRational)",
        BenchmarkType::Algorithms,
        gaussian_rational_quadruple_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_gaussian_rational_max_bit_bucketer("x", "y", "z", "w"),
        &mut [
            ("default", &mut |(x, y, z, w)| {
                no_out!(x.mul_add_mul(y, z, w));
            }),
            ("naive", &mut |(x, y, z, w)| {
                no_out!(x * y + z * w);
            }),
        ],
    );
}

fn benchmark_gaussian_rational_mul_add_mul_assign_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "GaussianRational.mul_add_mul_assign(GaussianRational, GaussianRational, GaussianRational)",
        BenchmarkType::EvaluationStrategy,
        gaussian_rational_quadruple_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_gaussian_rational_max_bit_bucketer("x", "y", "z", "w"),
        &mut [
            (
                "GaussianRational.mul_add_mul_assign(\
                GaussianRational, GaussianRational, GaussianRational)",
                &mut |(mut x, y, z, w)| x.mul_add_mul_assign(y, z, w),
            ),
            (
                "GaussianRational.mul_add_mul_assign(\
                GaussianRational, GaussianRational, &GaussianRational)",
                &mut |(mut x, y, z, w)| x.mul_add_mul_assign(y, z, &w),
            ),
            (
                "GaussianRational.mul_add_mul_assign(\
                GaussianRational, &GaussianRational, GaussianRational)",
                &mut |(mut x, y, z, w)| x.mul_add_mul_assign(y, &z, w),
            ),
            (
                "GaussianRational.mul_add_mul_assign(\
                GaussianRational, &GaussianRational, &GaussianRational)",
                &mut |(mut x, y, z, w)| x.mul_add_mul_assign(y, &z, &w),
            ),
            (
                "GaussianRational.mul_add_mul_assign(\
                &GaussianRational, GaussianRational, GaussianRational)",
                &mut |(mut x, y, z, w)| x.mul_add_mul_assign(&y, z, w),
            ),
            (
                "GaussianRational.mul_add_mul_assign(\
                &GaussianRational, GaussianRational, &GaussianRational)",
                &mut |(mut x, y, z, w)| x.mul_add_mul_assign(&y, z, &w),
            ),
            (
                "GaussianRational.mul_add_mul_assign(\
                &GaussianRational, &GaussianRational, GaussianRational)",
                &mut |(mut x, y, z, w)| x.mul_add_mul_assign(&y, &z, w),
            ),
            (
                "GaussianRational.mul_add_mul_assign(\
                &GaussianRational, &GaussianRational, &GaussianRational)",
                &mut |(mut x, y, z, w)| x.mul_add_mul_assign(&y, &z, &w),
            ),
        ],
    );
}
