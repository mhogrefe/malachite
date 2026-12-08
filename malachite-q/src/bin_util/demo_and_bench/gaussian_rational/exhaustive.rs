// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_q::gaussian_rational::exhaustive::{
    exhaustive_gaussian_rationals, exhaustive_imaginary_gaussian_rationals,
    exhaustive_real_gaussian_rationals,
};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_exhaustive_gaussian_rationals);
    register_demo!(runner, demo_exhaustive_real_gaussian_rationals);
    register_demo!(runner, demo_exhaustive_imaginary_gaussian_rationals);
}

fn demo_exhaustive_gaussian_rationals(_gm: GenMode, _config: &GenConfig, limit: usize) {
    for (i, z) in exhaustive_gaussian_rationals().take(limit).enumerate() {
        println!("exhaustive_gaussian_rationals()[{i}] = {z}");
    }
}

fn demo_exhaustive_real_gaussian_rationals(_gm: GenMode, _config: &GenConfig, limit: usize) {
    for (i, z) in exhaustive_real_gaussian_rationals().take(limit).enumerate() {
        println!("exhaustive_real_gaussian_rationals()[{i}] = {z}");
    }
}

fn demo_exhaustive_imaginary_gaussian_rationals(_gm: GenMode, _config: &GenConfig, limit: usize) {
    for (i, z) in exhaustive_imaginary_gaussian_rationals()
        .take(limit)
        .enumerate()
    {
        println!("exhaustive_imaginary_gaussian_rationals()[{i}] = {z}");
    }
}
