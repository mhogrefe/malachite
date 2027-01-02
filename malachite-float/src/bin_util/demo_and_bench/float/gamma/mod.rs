// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::test_util::runner::Runner;

pub(crate) fn register(runner: &mut Runner) {
    barnes_g::register(runner);
    beta::register(runner);
    digamma::register(runner);
    digamma_zero::register(runner);
    gamma::register(runner);
    gamma_extremum::register(runner);
    generalized_pochhammer::register(runner);
    ln_abs_beta::register(runner);
    ln_abs_gamma::register(runner);
    ln_beta::register(runner);
    ln_gamma::register(runner);
    pochhammer::register(runner);
    polygamma::register(runner);
    reciprocal_gamma::register(runner);
    trigamma::register(runner);
}

mod barnes_g;
mod beta;
mod digamma;
mod digamma_zero;
#[allow(clippy::module_inception)]
mod gamma;
mod gamma_extremum;
mod generalized_pochhammer;
mod ln_abs_beta;
mod ln_abs_gamma;
mod ln_beta;
mod ln_gamma;
mod pochhammer;
mod polygamma;
mod reciprocal_gamma;
mod trigamma;
