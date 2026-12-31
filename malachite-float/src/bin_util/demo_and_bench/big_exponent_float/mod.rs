// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::test_util::runner::Runner;

pub(crate) fn register(runner: &mut Runner) {
    arithmetic::register(runner);
    basic::register(runner);
    comparison::register(runner);
    constants::register(runner);
    conversion::register(runner);
    elliptic::register(runner);
    exponential::register(runner);
    gamma::register(runner);
    hyperbolic::register(runner);
    number_theory::register(runner);
    trigonometric::register(runner);
}

mod arithmetic;
mod basic;
mod comparison;
mod constants;
mod conversion;
mod elliptic;
mod exponential;
mod gamma;
mod hyperbolic;
mod number_theory;
mod trigonometric;
