// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::test_util::runner::Runner;

pub(crate) fn register(runner: &mut Runner) {
    acos::register(runner);
    acos_gaussian_rational::register(runner);
    acot::register(runner);
    acot_gaussian_rational::register(runner);
    acsc::register(runner);
    acsc_gaussian_rational::register(runner);
    arg::register(runner);
    arg_gaussian_rational::register(runner);
    asec::register(runner);
    asec_gaussian_rational::register(runner);
    asin::register(runner);
    asin_gaussian_rational::register(runner);
    atan::register(runner);
    atan_gaussian_rational::register(runner);
    cis::register(runner);
    cis_rational::register(runner);
    cos::register(runner);
    cos_gaussian_rational::register(runner);
    cot::register(runner);
    cot_gaussian_rational::register(runner);
    csc::register(runner);
    csc_gaussian_rational::register(runner);
    from_polar_form::register(runner);
    from_polar_form_rational::register(runner);
    polar_form::register(runner);
    polar_form_gaussian_rational::register(runner);
    sec::register(runner);
    sec_gaussian_rational::register(runner);
    sin::register(runner);
    sin_cos::register(runner);
    sin_cos_gaussian_rational::register(runner);
    sin_gaussian_rational::register(runner);
    tan::register(runner);
    tan_gaussian_rational::register(runner);
}

mod acos;
mod acos_gaussian_rational;
mod acot;
mod acot_gaussian_rational;
mod acsc;
mod acsc_gaussian_rational;
mod arg;
mod arg_gaussian_rational;
mod asec;
mod asec_gaussian_rational;
mod asin;
mod asin_gaussian_rational;
mod atan;
mod atan_gaussian_rational;
mod cis;
mod cis_rational;
mod cos;
mod cos_gaussian_rational;
mod cot;
mod cot_gaussian_rational;
mod csc;
mod csc_gaussian_rational;
mod from_polar_form;
mod from_polar_form_rational;
mod polar_form;
mod polar_form_gaussian_rational;
mod sec;
mod sec_gaussian_rational;
mod sin;
mod sin_cos;
mod sin_cos_gaussian_rational;
mod sin_gaussian_rational;
mod tan;
mod tan_gaussian_rational;
