// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_float::complex_big_exponent_float::exhaustive::{
    exhaustive_complex_big_exponent_floats, exhaustive_finite_complex_big_exponent_floats,
    exhaustive_imaginary_complex_big_exponent_floats, exhaustive_real_complex_big_exponent_floats,
};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_exhaustive_complex_big_exponent_floats);
    register_demo!(runner, demo_exhaustive_real_complex_big_exponent_floats);
    register_demo!(
        runner,
        demo_exhaustive_imaginary_complex_big_exponent_floats
    );
    register_demo!(runner, demo_exhaustive_finite_complex_big_exponent_floats);
}

fn demo_exhaustive_complex_big_exponent_floats(_gm: GenMode, _config: &GenConfig, limit: usize) {
    for (i, z) in exhaustive_complex_big_exponent_floats()
        .take(limit)
        .enumerate()
    {
        println!("exhaustive_complex_big_exponent_floats()[{i}] = {z}");
    }
}

fn demo_exhaustive_real_complex_big_exponent_floats(
    _gm: GenMode,
    _config: &GenConfig,
    limit: usize,
) {
    for (i, z) in exhaustive_real_complex_big_exponent_floats()
        .take(limit)
        .enumerate()
    {
        println!("exhaustive_real_complex_big_exponent_floats()[{i}] = {z}");
    }
}

fn demo_exhaustive_imaginary_complex_big_exponent_floats(
    _gm: GenMode,
    _config: &GenConfig,
    limit: usize,
) {
    for (i, z) in exhaustive_imaginary_complex_big_exponent_floats()
        .take(limit)
        .enumerate()
    {
        println!("exhaustive_imaginary_complex_big_exponent_floats()[{i}] = {z}");
    }
}

fn demo_exhaustive_finite_complex_big_exponent_floats(
    _gm: GenMode,
    _config: &GenConfig,
    limit: usize,
) {
    for (i, z) in exhaustive_finite_complex_big_exponent_floats()
        .take(limit)
        .enumerate()
    {
        println!("exhaustive_finite_complex_big_exponent_floats()[{i}] = {z}");
    }
}
