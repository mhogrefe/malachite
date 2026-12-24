// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::arithmetic::traits::{Conjugate, MulI};
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_q::gaussian_rational::{GaussianRational, PolarComparableGaussianRationalRef};
use malachite_q::test_util::bench::bucketers::pair_gaussian_rational_max_bit_bucketer;
use malachite_q::test_util::generators::{gaussian_rational_gen, gaussian_rational_pair_gen};
use std::cmp::Ordering::*;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_polar_comparable_gaussian_rational_cmp);
    register_demo!(
        runner,
        demo_polar_comparable_gaussian_rational_cmp_equal_norms
    );
    register_bench!(runner, benchmark_polar_comparable_gaussian_rational_cmp);
}

fn print_polar_cmp(x: &GaussianRational, y: &GaussianRational) {
    match PolarComparableGaussianRationalRef(x).cmp(&PolarComparableGaussianRationalRef(y)) {
        Less => println!("{x} < {y}"),
        Equal => println!("{x} = {y}"),
        Greater => println!("{x} > {y}"),
    }
}

fn demo_polar_comparable_gaussian_rational_cmp(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y) in gaussian_rational_pair_gen().get(gm, config).take(limit) {
        print_polar_cmp(&x, &y);
    }
}

// Random pairs almost never have equal norms, so here each value is compared with values of the
// same norm, its associates ix and -x and its conjugate, which exercises the argument comparison.
fn demo_polar_comparable_gaussian_rational_cmp_equal_norms(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in gaussian_rational_gen().get(gm, config).take(limit) {
        print_polar_cmp(&x, &(&x).mul_i());
        print_polar_cmp(&x, &-&x);
        print_polar_cmp(&x, &(&x).conjugate());
    }
}

#[allow(unused_must_use)]
fn benchmark_polar_comparable_gaussian_rational_cmp(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "PolarComparableGaussianRationalRef.cmp(&PolarComparableGaussianRationalRef)",
        BenchmarkType::Single,
        gaussian_rational_pair_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_gaussian_rational_max_bit_bucketer("x", "y"),
        &mut [("Malachite", &mut |(x, y)| {
            no_out!(
                PolarComparableGaussianRationalRef(&x).cmp(&PolarComparableGaussianRationalRef(&y))
            );
        })],
    );
}
