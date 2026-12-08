// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::traits::One;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_nz::natural::Natural;
use malachite_q::test_util::bench::bucketers::{
    pair_gaussian_rational_gaussian_integer_max_bit_bucketer,
    pair_gaussian_rational_natural_max_bit_bucketer,
};
use malachite_q::test_util::generators::{
    gaussian_rational_gaussian_integer_pair_gen, gaussian_rational_natural_pair_gen,
};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_gaussian_rational_mutate_numerator);
    register_demo!(runner, demo_gaussian_rational_mutate_denominator);
    register_demo!(
        runner,
        demo_gaussian_rational_mutate_numerator_and_denominator
    );

    register_bench!(runner, benchmark_gaussian_rational_mutate_numerator);
    register_bench!(runner, benchmark_gaussian_rational_mutate_denominator);
    register_bench!(
        runner,
        benchmark_gaussian_rational_mutate_numerator_and_denominator
    );
}

fn demo_gaussian_rational_mutate_numerator(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, n) in gaussian_rational_gaussian_integer_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let n_old = n.clone();
        x.mutate_numerator(|x_n| *x_n = n);
        println!("x := {x_old}; x.mutate_numerator(|n| *n = {n_old}); x = {x}");
    }
}

fn demo_gaussian_rational_mutate_denominator(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, d) in gaussian_rational_natural_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let d = d + Natural::ONE;
        let x_old = x.clone();
        let d_old = d.clone();
        x.mutate_denominator(|x_d| *x_d = d);
        println!("x := {x_old}; x.mutate_denominator(|d| *d = {d_old}); x = {x}");
    }
}

fn demo_gaussian_rational_mutate_numerator_and_denominator(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, n) in gaussian_rational_gaussian_integer_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let d = x.denominator_ref() + Natural::ONE;
        let x_old = x.clone();
        let n_old = n.clone();
        let d_old = d.clone();
        x.mutate_numerator_and_denominator(|x_n, x_d| {
            *x_n = n;
            *x_d = d;
        });
        println!(
            "x := {x_old}; x.mutate_numerator_and_denominator(|n, d| {{ *n = {n_old}; \
            *d = {d_old} }}); x = {x}"
        );
    }
}

fn benchmark_gaussian_rational_mutate_numerator(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "GaussianRational.mutate_numerator(FnOnce(&mut GaussianInteger))",
        BenchmarkType::Single,
        gaussian_rational_gaussian_integer_pair_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_gaussian_rational_gaussian_integer_max_bit_bucketer("x", "n"),
        &mut [("Malachite", &mut |(mut x, n)| {
            x.mutate_numerator(|x_n| *x_n = n);
        })],
    );
}

fn benchmark_gaussian_rational_mutate_denominator(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "GaussianRational.mutate_denominator(FnOnce(&mut Natural))",
        BenchmarkType::Single,
        gaussian_rational_natural_pair_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_gaussian_rational_natural_max_bit_bucketer("x", "d"),
        &mut [("Malachite", &mut |(mut x, d)| {
            x.mutate_denominator(|x_d| *x_d = d + Natural::ONE);
        })],
    );
}

fn benchmark_gaussian_rational_mutate_numerator_and_denominator(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "GaussianRational.mutate_numerator_and_denominator(FnOnce)",
        BenchmarkType::Single,
        gaussian_rational_gaussian_integer_pair_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_gaussian_rational_gaussian_integer_max_bit_bucketer("x", "n"),
        &mut [("Malachite", &mut |(mut x, n)| {
            let d = x.denominator_ref() + Natural::ONE;
            x.mutate_numerator_and_denominator(|x_n, x_d| {
                *x_n = n;
                *x_d = d;
            });
        })],
    );
}
