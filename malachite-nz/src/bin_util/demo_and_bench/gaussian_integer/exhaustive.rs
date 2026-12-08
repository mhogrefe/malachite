// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_nz::gaussian_integer::exhaustive::{
    exhaustive_gaussian_integers, exhaustive_imaginary_gaussian_integers,
    exhaustive_real_gaussian_integers,
};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_exhaustive_gaussian_integers);
    register_demo!(runner, demo_exhaustive_real_gaussian_integers);
    register_demo!(runner, demo_exhaustive_imaginary_gaussian_integers);
}

fn demo_exhaustive_gaussian_integers(_gm: GenMode, _config: &GenConfig, limit: usize) {
    for (i, z) in exhaustive_gaussian_integers().take(limit).enumerate() {
        println!("exhaustive_gaussian_integers()[{i}] = {z}");
    }
}

fn demo_exhaustive_real_gaussian_integers(_gm: GenMode, _config: &GenConfig, limit: usize) {
    for (i, z) in exhaustive_real_gaussian_integers().take(limit).enumerate() {
        println!("exhaustive_real_gaussian_integers()[{i}] = {z}");
    }
}

fn demo_exhaustive_imaginary_gaussian_integers(_gm: GenMode, _config: &GenConfig, limit: usize) {
    for (i, z) in exhaustive_imaginary_gaussian_integers()
        .take(limit)
        .enumerate()
    {
        println!("exhaustive_imaginary_gaussian_integers()[{i}] = {z}");
    }
}
