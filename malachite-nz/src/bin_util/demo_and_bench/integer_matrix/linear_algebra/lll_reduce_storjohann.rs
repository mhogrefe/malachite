// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_nz::test_util::generators::integer_matrix_gen_var_6;
use malachite_nz::test_util::integer_matrix::lll::lll_params_for_index;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_integer_matrix_lll_reduce_storjohann_assign);
}

fn demo_integer_matrix_lll_reduce_storjohann_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (i, mut a) in integer_matrix_gen_var_6()
        .get(gm, config)
        .take(limit)
        .enumerate()
    {
        let p = lll_params_for_index(i);
        let a_old = a.clone();
        a.lll_reduce_storjohann_assign(p);
        println!(
            "a := {a_old}; a.lll_reduce_storjohann_assign(LllParams::new({}, {})); a = {a}",
            p.delta(),
            p.eta()
        );
    }
}
