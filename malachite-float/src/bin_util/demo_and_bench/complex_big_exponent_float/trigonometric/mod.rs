// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::test_util::runner::Runner;

pub(crate) fn register(runner: &mut Runner) {
    arg::register(runner);
    arg_gaussian_rational::register(runner);
    from_polar_form::register(runner);
    from_polar_form_rational::register(runner);
    polar_form::register(runner);
    polar_form_gaussian_rational::register(runner);
}

mod arg;
mod arg_gaussian_rational;
mod from_polar_form;
mod from_polar_form_rational;
mod polar_form;
mod polar_form_gaussian_rational;
