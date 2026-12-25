// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::arithmetic::traits::{
    ProjectToRiemannSphere, ProjectToRiemannSphereAssign,
};
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_float::test_util::bench::bucketers::complex_big_exponent_float_complexity_bucketer;
use malachite_float::test_util::generators::complex_big_exponent_float_gen;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(
        runner,
        demo_complex_big_exponent_float_project_to_riemann_sphere
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_project_to_riemann_sphere_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_project_to_riemann_sphere_ref
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_project_to_riemann_sphere_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_project_to_riemann_sphere_assign
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_project_to_riemann_sphere_assign_debug
    );

    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_project_to_riemann_sphere_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_project_to_riemann_sphere_assign
    );
}

fn demo_complex_big_exponent_float_project_to_riemann_sphere(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let z = x.project_to_riemann_sphere();
        println!("({x_old}).project_to_riemann_sphere() = {z}");
    }
}

fn demo_complex_big_exponent_float_project_to_riemann_sphere_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let z = x.project_to_riemann_sphere();
        println!("({x_old:#x}).project_to_riemann_sphere() = {z:#x}");
    }
}

fn demo_complex_big_exponent_float_project_to_riemann_sphere_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        let z = (&x).project_to_riemann_sphere();
        println!("(&{x}).project_to_riemann_sphere() = {z}");
    }
}

fn demo_complex_big_exponent_float_project_to_riemann_sphere_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        let z = (&x).project_to_riemann_sphere();
        println!("(&{x:#x}).project_to_riemann_sphere() = {z:#x}");
    }
}

fn demo_complex_big_exponent_float_project_to_riemann_sphere_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for mut x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        x.project_to_riemann_sphere_assign();
        println!("x := {x_old}; x.project_to_riemann_sphere_assign(); x = {x}");
    }
}

fn demo_complex_big_exponent_float_project_to_riemann_sphere_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for mut x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        x.project_to_riemann_sphere_assign();
        println!("x := {x_old:#x}; x.project_to_riemann_sphere_assign(); x = {x:#x}");
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_big_exponent_float_project_to_riemann_sphere_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat.project_to_riemann_sphere()",
        BenchmarkType::EvaluationStrategy,
        complex_big_exponent_float_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &complex_big_exponent_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexBigExponentFloat.project_to_riemann_sphere()",
                &mut |x| {
                    no_out!(x.project_to_riemann_sphere());
                },
            ),
            (
                "(&ComplexBigExponentFloat).project_to_riemann_sphere()",
                &mut |x| {
                    no_out!((&x).project_to_riemann_sphere());
                },
            ),
        ],
    );
}

fn benchmark_complex_big_exponent_float_project_to_riemann_sphere_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat.project_to_riemann_sphere_assign()",
        BenchmarkType::Single,
        complex_big_exponent_float_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &complex_big_exponent_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |mut x| {
            no_out!(x.project_to_riemann_sphere_assign());
        })],
    );
}
