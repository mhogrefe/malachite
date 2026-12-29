// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::test_util::runner::Runner;

pub(crate) fn register(runner: &mut Runner) {
    acosh::register(runner);
    acosh_gaussian_rational::register(runner);
    acoth::register(runner);
    acoth_gaussian_rational::register(runner);
    acsch::register(runner);
    acsch_gaussian_rational::register(runner);
    asech::register(runner);
    asech_gaussian_rational::register(runner);
    asinh::register(runner);
    asinh_gaussian_rational::register(runner);
    atanh::register(runner);
    atanh_gaussian_rational::register(runner);
    cosh::register(runner);
    cosh_gaussian_rational::register(runner);
    coth::register(runner);
    coth_gaussian_rational::register(runner);
    csch::register(runner);
    csch_gaussian_rational::register(runner);
    gudermannian::register(runner);
    gudermannian_gaussian_rational::register(runner);
    inverse_gudermannian::register(runner);
    inverse_gudermannian_gaussian_rational::register(runner);
    sech::register(runner);
    sech_gaussian_rational::register(runner);
    sinh::register(runner);
    sinh_cosh::register(runner);
    sinh_cosh_gaussian_rational::register(runner);
    sinh_gaussian_rational::register(runner);
    tanh::register(runner);
    tanh_gaussian_rational::register(runner);
}

mod acosh;
mod acosh_gaussian_rational;
mod acoth;
mod acoth_gaussian_rational;
mod acsch;
mod acsch_gaussian_rational;
mod asech;
mod asech_gaussian_rational;
mod asinh;
mod asinh_gaussian_rational;
mod atanh;
mod atanh_gaussian_rational;
mod cosh;
mod cosh_gaussian_rational;
mod coth;
mod coth_gaussian_rational;
mod csch;
mod csch_gaussian_rational;
mod gudermannian;
mod gudermannian_gaussian_rational;
mod inverse_gudermannian;
mod inverse_gudermannian_gaussian_rational;
mod sech;
mod sech_gaussian_rational;
mod sinh;
mod sinh_cosh;
mod sinh_cosh_gaussian_rational;
mod sinh_gaussian_rational;
mod tanh;
mod tanh_gaussian_rational;
