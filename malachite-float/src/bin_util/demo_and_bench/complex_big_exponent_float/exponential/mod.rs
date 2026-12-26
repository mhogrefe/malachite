// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::test_util::runner::Runner;

pub(crate) fn register(runner: &mut Runner) {
    exp::register(runner);
    exp_gaussian_rational::register(runner);
    exp_x_minus_1::register(runner);
    exp_x_minus_1_gaussian_rational::register(runner);
}

mod exp;
mod exp_gaussian_rational;
mod exp_x_minus_1;
mod exp_x_minus_1_gaussian_rational;
