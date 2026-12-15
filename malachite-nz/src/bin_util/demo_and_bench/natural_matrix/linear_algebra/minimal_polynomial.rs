// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::linear_algebra::traits::MinimalPolynomial;
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_nz::test_util::generators::natural_matrix_gen_var_1;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_natural_matrix_minimal_polynomial);
    register_demo!(runner, demo_natural_matrix_minimal_polynomial_ref);
}

fn demo_natural_matrix_minimal_polynomial(gm: GenMode, config: &GenConfig, limit: usize) {
    for a in natural_matrix_gen_var_1().get(gm, config).take(limit) {
        let a_old = a.clone();
        println!("{a_old}.minimal_polynomial() = {}", a.minimal_polynomial());
    }
}

fn demo_natural_matrix_minimal_polynomial_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for a in natural_matrix_gen_var_1().get(gm, config).take(limit) {
        println!(
            "(&{a}).minimal_polynomial() = {}",
            (&a).minimal_polynomial()
        );
    }
}
