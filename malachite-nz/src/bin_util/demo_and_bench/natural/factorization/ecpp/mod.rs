// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::test_util::runner::Runner;

pub(crate) fn register(runner: &mut Runner) {
    cornacchia::register(runner);
    disc_cost::register(runner);
    disc_table::register(runner);
    disc_use_tower::register(runner);
    from_string::register(runner);
    to_string::register(runner);
    verify::register(runner);
}

mod cornacchia;
mod disc_cost;
mod disc_table;
mod disc_use_tower;
mod from_string;
mod to_string;
mod verify;
