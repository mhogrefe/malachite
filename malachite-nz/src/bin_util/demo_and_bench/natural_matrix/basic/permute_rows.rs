// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::matrix::Matrix;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_nz::test_util::bench::bucketers::natural_matrix_bit_bucketer;
use malachite_nz::test_util::generators::natural_matrix_gen;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_natural_matrix_permute_rows);
    register_bench!(runner, benchmark_natural_matrix_permute_rows);
}

// A permutation of the rows: a rotation by one.
fn rotation(height: u64) -> Vec<u64> {
    (0..height).map(|i| (i + 1) % height).collect()
}

fn demo_natural_matrix_permute_rows(gm: GenMode, config: &GenConfig, limit: usize) {
    for mut a in natural_matrix_gen().get(gm, config).take(limit) {
        let a_old = a.clone();
        let perm = rotation(a.height());
        a.permute_rows(&perm);
        println!("a := {a_old}; a.permute_rows(&{perm:?}); a = {a}");
    }
}

fn benchmark_natural_matrix_permute_rows(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "NaturalMatrix.permute_rows(&[u64])",
        BenchmarkType::Single,
        natural_matrix_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &natural_matrix_bit_bucketer("a"),
        &mut [("Malachite", &mut |mut a| {
            let perm = rotation(a.height());
            a.permute_rows(&perm);
        })],
    );
}
