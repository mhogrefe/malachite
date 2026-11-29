// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::test_util::runner::Runner;

pub(crate) fn register(runner: &mut Runner) {
    complex_exp::register(runner);
    cornacchia::register(runner);
    disc_cost::register(runner);
    disc_table::register(runner);
    disc_use_tower::register(runner);
    eta::register(runner);
    fixed_pi::register(runner);
    genus_poly::register(runner);
    from_string::register(runner);
    hilbert_class_poly::register(runner);
    j_invariant::register(runner);
    to_string::register(runner);
    verify::register(runner);
    weber_value::register(runner);
}

mod complex_exp;
mod cornacchia;
mod disc_cost;
mod disc_table;
mod disc_use_tower;
mod eta;
mod fixed_pi;
mod from_string;
mod genus_poly;
mod hilbert_class_poly;
mod j_invariant;
mod to_string;
mod verify;
mod weber_value;
