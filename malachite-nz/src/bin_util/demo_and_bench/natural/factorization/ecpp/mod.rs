// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::test_util::runner::Runner;

pub(crate) fn register(runner: &mut Runner) {
    cbrt_mod::register(runner);
    class_group_series::register(runner);
    class_poly_root::register(runner);
    class_poly_tower::register(runner);
    complex_exp::register(runner);
    cornacchia::register(runner);
    curve_from_j::register(runner);
    disc_cost::register(runner);
    disc_table::register(runner);
    disc_use_tower::register(runner);
    eta::register(runner);
    find_point::register(runner);
    fixed_pi::register(runner);
    form_compose::register(runner);
    form_pow::register(runner);
    from_string::register(runner);
    genus_poly::register(runner);
    hilbert_class_poly::register(runner);
    j_invariant::register(runner);
    poly_root::register(runner);
    prove::register(runner);
    random_point::register(runner);
    realise::register(runner);
    reduced_forms::register(runner);
    remainder_tree::register(runner);
    root_mod_p::register(runner);
    root_radicals::register(runner);
    scan::register(runner);
    sqrt_mod_shared::register(runner);
    to_string::register(runner);
    tower_numerics::register(runner);
    tune::register(runner);
    verify::register(runner);
    weber_to_j::register(runner);
    weber_value::register(runner);
}

mod cbrt_mod;
mod class_group_series;
mod class_poly_root;
mod class_poly_tower;
mod complex_exp;
mod cornacchia;
mod curve_from_j;
mod disc_cost;
mod disc_table;
mod disc_use_tower;
mod eta;
mod find_point;
mod fixed_pi;
mod form_compose;
mod form_pow;
mod from_string;
mod genus_poly;
mod hilbert_class_poly;
mod j_invariant;
mod poly_root;
mod prove;
mod random_point;
mod realise;
mod reduced_forms;
mod remainder_tree;
mod root_mod_p;
mod root_radicals;
mod scan;
mod sqrt_mod_shared;
mod to_string;
mod tower_numerics;
mod tune;
mod verify;
mod weber_to_j;
mod weber_value;
