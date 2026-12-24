// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::test_util::runner::Runner;

pub(crate) fn register(runner: &mut Runner) {
    cmp::register(runner);
    cmp_abs::register(runner);
    eq::register(runner);
    eq_abs::register(runner);
    eq_abs_big_exponent_float::register(runner);
    eq_abs_complex_float::register(runner);
    eq_abs_float::register(runner);
    eq_abs_gaussian_integer::register(runner);
    eq_abs_gaussian_rational::register(runner);
    eq_abs_integer::register(runner);
    eq_abs_natural::register(runner);
    eq_abs_primitive_float::register(runner);
    eq_abs_primitive_int::register(runner);
    eq_abs_rational::register(runner);
    hash::register(runner);
    partial_cmp_abs_big_exponent_float::register(runner);
    partial_cmp_abs_complex_float::register(runner);
    partial_cmp_abs_float::register(runner);
    partial_cmp_abs_gaussian_integer::register(runner);
    partial_cmp_abs_gaussian_rational::register(runner);
    partial_cmp_abs_integer::register(runner);
    partial_cmp_abs_natural::register(runner);
    partial_cmp_abs_primitive_float::register(runner);
    partial_cmp_abs_primitive_int::register(runner);
    partial_cmp_abs_rational::register(runner);
    partial_eq_big_exponent_float::register(runner);
    partial_eq_complex_float::register(runner);
    partial_eq_float::register(runner);
    partial_eq_gaussian_integer::register(runner);
    partial_eq_gaussian_rational::register(runner);
    partial_eq_integer::register(runner);
    partial_eq_natural::register(runner);
    partial_eq_primitive_float::register(runner);
    partial_eq_primitive_int::register(runner);
    partial_eq_rational::register(runner);
    polar_cmp::register(runner);
}

mod cmp;
mod cmp_abs;
mod eq;
mod eq_abs;
mod eq_abs_big_exponent_float;
mod eq_abs_complex_float;
mod eq_abs_float;
mod eq_abs_gaussian_integer;
mod eq_abs_gaussian_rational;
mod eq_abs_integer;
mod eq_abs_natural;
mod eq_abs_primitive_float;
mod eq_abs_primitive_int;
mod eq_abs_rational;
mod hash;
mod partial_cmp_abs_big_exponent_float;
mod partial_cmp_abs_complex_float;
mod partial_cmp_abs_float;
mod partial_cmp_abs_gaussian_integer;
mod partial_cmp_abs_gaussian_rational;
mod partial_cmp_abs_integer;
mod partial_cmp_abs_natural;
mod partial_cmp_abs_primitive_float;
mod partial_cmp_abs_primitive_int;
mod partial_cmp_abs_rational;
mod partial_eq_big_exponent_float;
mod partial_eq_complex_float;
mod partial_eq_float;
mod partial_eq_gaussian_integer;
mod partial_eq_gaussian_rational;
mod partial_eq_integer;
mod partial_eq_natural;
mod partial_eq_primitive_float;
mod partial_eq_primitive_int;
mod partial_eq_rational;
mod polar_cmp;
