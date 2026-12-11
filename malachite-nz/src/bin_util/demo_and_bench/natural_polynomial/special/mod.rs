// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::test_util::runner::Runner;

pub(crate) fn register(runner: &mut Runner) {
    rising_factorial_polynomial::register(runner);
    sum_of_squares_count_series::register(runner);
    touchard_polynomial::register(runner);
}

mod rising_factorial_polynomial;
mod sum_of_squares_count_series;
mod touchard_polynomial;
