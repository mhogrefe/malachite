// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::test_util::runner::Runner;

pub(crate) fn register(runner: &mut Runner) {
    beta::register(runner);
    beta_complex_big_exponent_float_gaussian_rational::register(runner);
    beta_gaussian_rational::register(runner);
    digamma::register(runner);
    digamma_gaussian_rational::register(runner);
    gamma::register(runner);
    gamma_gaussian_rational::register(runner);
    ln_abs_beta::register(runner);
    ln_abs_beta_complex_big_exponent_float_gaussian_rational::register(runner);
    ln_abs_beta_gaussian_rational::register(runner);
    ln_abs_gamma::register(runner);
    ln_abs_gamma_gaussian_rational::register(runner);
    ln_beta::register(runner);
    ln_beta_complex_big_exponent_float_gaussian_rational::register(runner);
    ln_beta_gaussian_rational::register(runner);
    ln_gamma::register(runner);
    ln_gamma_gaussian_rational::register(runner);
    reciprocal_gamma::register(runner);
    reciprocal_gamma_gaussian_rational::register(runner);
}

mod beta;
mod beta_complex_big_exponent_float_gaussian_rational;
mod beta_gaussian_rational;
mod digamma;
mod digamma_gaussian_rational;
#[allow(clippy::module_inception)]
mod gamma;
mod gamma_gaussian_rational;
mod ln_abs_beta;
mod ln_abs_beta_complex_big_exponent_float_gaussian_rational;
mod ln_abs_beta_gaussian_rational;
mod ln_abs_gamma;
mod ln_abs_gamma_gaussian_rational;
mod ln_beta;
mod ln_beta_complex_big_exponent_float_gaussian_rational;
mod ln_beta_gaussian_rational;
mod ln_gamma;
mod ln_gamma_gaussian_rational;
mod reciprocal_gamma;
mod reciprocal_gamma_gaussian_rational;
