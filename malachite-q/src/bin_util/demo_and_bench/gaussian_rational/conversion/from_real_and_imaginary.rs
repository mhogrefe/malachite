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
use malachite_q::gaussian_rational::GaussianRational;
use malachite_q::test_util::bench::bucketers::pair_rational_max_bit_bucketer;
use malachite_q::test_util::generators::rational_pair_gen;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_gaussian_rational_from_real_and_imaginary);

    register_bench!(runner, benchmark_gaussian_rational_from_real_and_imaginary);
}

fn demo_gaussian_rational_from_real_and_imaginary(gm: GenMode, config: &GenConfig, limit: usize) {
    for (re, im) in rational_pair_gen().get(gm, config).take(limit) {
        let re_old = re.clone();
        let im_old = im.clone();
        println!(
            "GaussianRational::from_real_and_imaginary({}, {}) = {}",
            re_old,
            im_old,
            GaussianRational::from_real_and_imaginary(re, im)
        );
    }
}

fn benchmark_gaussian_rational_from_real_and_imaginary(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "GaussianRational::from_real_and_imaginary(Rational, Rational)",
        BenchmarkType::Single,
        rational_pair_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_rational_max_bit_bucketer("re", "im"),
        &mut [("Malachite", &mut |(re, im)| {
            no_out!(GaussianRational::from_real_and_imaginary(re, im));
        })],
    );
}
