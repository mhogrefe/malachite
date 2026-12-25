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
use malachite_q::test_util::bench::bucketers::triple_gaussian_rational_max_bit_bucketer;
use malachite_q::test_util::generators::gaussian_rational_triple_gen;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_gaussian_rational_add_mul);
    register_demo!(runner, demo_gaussian_rational_add_mul_val_val_ref);
    register_demo!(runner, demo_gaussian_rational_add_mul_val_ref_val);
    register_demo!(runner, demo_gaussian_rational_add_mul_val_ref_ref);
    register_demo!(runner, demo_gaussian_rational_add_mul_ref_ref_ref);
    register_demo!(runner, demo_gaussian_rational_add_mul_assign);
    register_demo!(runner, demo_gaussian_rational_add_mul_assign_val_ref);
    register_demo!(runner, demo_gaussian_rational_add_mul_assign_ref_val);
    register_demo!(runner, demo_gaussian_rational_add_mul_assign_ref_ref);

    register_bench!(
        runner,
        benchmark_gaussian_rational_add_mul_evaluation_strategy
    );
    register_bench!(runner, benchmark_gaussian_rational_add_mul_algorithms);
    register_bench!(
        runner,
        benchmark_gaussian_rational_add_mul_assign_evaluation_strategy
    );
}

fn demo_gaussian_rational_add_mul(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, z) in gaussian_rational_triple_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        println!(
            "({}).add_mul({}, {}) = {}",
            x_old,
            y_old,
            z_old,
            x.add_mul(y, z)
        );
    }
}

fn demo_gaussian_rational_add_mul_val_val_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, z) in gaussian_rational_triple_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let y_old = y.clone();
        println!(
            "({}).add_mul({}, &({})) = {}",
            x_old,
            y_old,
            z,
            x.add_mul(y, &z)
        );
    }
}

fn demo_gaussian_rational_add_mul_val_ref_val(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, z) in gaussian_rational_triple_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let z_old = z.clone();
        println!(
            "({}).add_mul(&({}), {}) = {}",
            x_old,
            y,
            z_old,
            x.add_mul(&y, z)
        );
    }
}

fn demo_gaussian_rational_add_mul_val_ref_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, z) in gaussian_rational_triple_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        println!(
            "({}).add_mul(&({}), &({})) = {}",
            x_old,
            y,
            z,
            x.add_mul(&y, &z)
        );
    }
}

fn demo_gaussian_rational_add_mul_ref_ref_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, z) in gaussian_rational_triple_gen().get(gm, config).take(limit) {
        println!(
            "(&({})).add_mul(&({}), &({})) = {}",
            x,
            y,
            z,
            (&x).add_mul(&y, &z)
        );
    }
}

fn demo_gaussian_rational_add_mul_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, y, z) in gaussian_rational_triple_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let y_old = y.clone();
        let z_old = z.clone();
        x.add_mul_assign(y, z);
        println!("x := {x_old}; x.add_mul_assign({y_old}, {z_old}); x = {x}");
    }
}

fn demo_gaussian_rational_add_mul_assign_val_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, y, z) in gaussian_rational_triple_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let y_old = y.clone();
        x.add_mul_assign(y, &z);
        println!("x := {x_old}; x.add_mul_assign({y_old}, &({z})); x = {x}");
    }
}

fn demo_gaussian_rational_add_mul_assign_ref_val(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, y, z) in gaussian_rational_triple_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let z_old = z.clone();
        x.add_mul_assign(&y, z);
        println!("x := {x_old}; x.add_mul_assign(&({y}), {z_old}); x = {x}");
    }
}

fn demo_gaussian_rational_add_mul_assign_ref_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, y, z) in gaussian_rational_triple_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        x.add_mul_assign(&y, &z);
        println!("x := {x_old}; x.add_mul_assign(&({y}), &({z})); x = {x}");
    }
}

fn benchmark_gaussian_rational_add_mul_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "GaussianRational.add_mul(GaussianRational, GaussianRational)",
        BenchmarkType::EvaluationStrategy,
        gaussian_rational_triple_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_gaussian_rational_max_bit_bucketer("x", "y", "z"),
        &mut [
            (
                "GaussianRational.add_mul(GaussianRational, GaussianRational)",
                &mut |(x, y, z)| no_out!(x.add_mul(y, z)),
            ),
            (
                "GaussianRational.add_mul(GaussianRational, &GaussianRational)",
                &mut |(x, y, z)| no_out!(x.add_mul(y, &z)),
            ),
            (
                "GaussianRational.add_mul(&GaussianRational, GaussianRational)",
                &mut |(x, y, z)| no_out!(x.add_mul(&y, z)),
            ),
            (
                "GaussianRational.add_mul(&GaussianRational, &GaussianRational)",
                &mut |(x, y, z)| no_out!(x.add_mul(&y, &z)),
            ),
            (
                "(&GaussianRational).add_mul(&GaussianRational, &GaussianRational)",
                &mut |(x, y, z)| no_out!((&x).add_mul(&y, &z)),
            ),
        ],
    );
}

fn benchmark_gaussian_rational_add_mul_algorithms(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "GaussianRational.add_mul(GaussianRational, GaussianRational)",
        BenchmarkType::Algorithms,
        gaussian_rational_triple_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_gaussian_rational_max_bit_bucketer("x", "y", "z"),
        &mut [
            ("default", &mut |(x, y, z)| {
                no_out!(x.add_mul(y, z));
            }),
            ("naive", &mut |(x, y, z)| {
                no_out!(x + y * z);
            }),
        ],
    );
}

fn benchmark_gaussian_rational_add_mul_assign_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "GaussianRational.add_mul_assign(GaussianRational, GaussianRational)",
        BenchmarkType::EvaluationStrategy,
        gaussian_rational_triple_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_gaussian_rational_max_bit_bucketer("x", "y", "z"),
        &mut [
            (
                "GaussianRational.add_mul_assign(GaussianRational, GaussianRational)",
                &mut |(mut x, y, z)| x.add_mul_assign(y, z),
            ),
            (
                "GaussianRational.add_mul_assign(GaussianRational, &GaussianRational)",
                &mut |(mut x, y, z)| x.add_mul_assign(y, &z),
            ),
            (
                "GaussianRational.add_mul_assign(&GaussianRational, GaussianRational)",
                &mut |(mut x, y, z)| x.add_mul_assign(&y, z),
            ),
            (
                "GaussianRational.add_mul_assign(&GaussianRational, &GaussianRational)",
                &mut |(mut x, y, z)| x.add_mul_assign(&y, &z),
            ),
        ],
    );
}
