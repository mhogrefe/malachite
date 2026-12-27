// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::test_util::runner::Runner;

pub(crate) fn register(runner: &mut Runner) {
    abs::register(runner);
    abs_gaussian_rational::register(runner);
    abs_squared::register(runner);
    add::register(runner);
    add_gaussian_rational::register(runner);
    add_mul::register(runner);
    add_mul_gaussian_rational::register(runner);
    average::register(runner);
    canonical_unit_i_pow::register(runner);
    canonicalize_gaussian_unit::register(runner);
    canonicalize_unit::register(runner);
    conjugate::register(runner);
    div::register(runner);
    div_gaussian_rational::register(runner);
    div_i::register(runner);
    dot::register(runner);
    fractional_part::register(runner);
    gaussian_rational_div::register(runner);
    gaussian_rational_pow::register(runner);
    gaussian_rational_pow_gaussian_rational::register(runner);
    is_power_of_2::register(runner);
    is_unit::register(runner);
    mul::register(runner);
    mul_add_mul::register(runner);
    mul_add_mul_gaussian_rational::register(runner);
    mul_gaussian_rational::register(runner);
    mul_i::register(runner);
    mul_i_pow::register(runner);
    mul_sub_mul::register(runner);
    mul_sub_mul_gaussian_rational::register(runner);
    neg::register(runner);
    pow::register(runner);
    pow_gaussian_rational::register(runner);
    pow_integer::register(runner);
    pow_s::register(runner);
    pow_u::register(runner);
    power_of_2::register(runner);
    product::register(runner);
    project_to_riemann_sphere::register(runner);
    reciprocal::register(runner);
    reciprocal_sqrt::register(runner);
    reciprocal_sqrt_gaussian_rational::register(runner);
    round_to_integer::register(runner);
    shl::register(runner);
    shl_round::register(runner);
    shr::register(runner);
    shr_round::register(runner);
    sqrt::register(runner);
    sqrt_gaussian_rational::register(runner);
    square::register(runner);
    sub::register(runner);
    sub_gaussian_rational::register(runner);
    sub_mul::register(runner);
    sub_mul_gaussian_rational::register(runner);
    sum::register(runner);
}

mod abs;
mod abs_gaussian_rational;
mod abs_squared;
mod add;
mod add_gaussian_rational;
mod add_mul;
mod add_mul_gaussian_rational;
mod average;
mod canonical_unit_i_pow;
mod canonicalize_gaussian_unit;
mod canonicalize_unit;
mod conjugate;
mod div;
mod div_gaussian_rational;
mod div_i;
mod dot;
mod fractional_part;
mod gaussian_rational_div;
mod gaussian_rational_pow;
mod gaussian_rational_pow_gaussian_rational;
mod is_power_of_2;
mod is_unit;
mod mul;
mod mul_add_mul;
mod mul_add_mul_gaussian_rational;
mod mul_gaussian_rational;
mod mul_i;
mod mul_i_pow;
mod mul_sub_mul;
mod mul_sub_mul_gaussian_rational;
mod neg;
mod pow;
mod pow_gaussian_rational;
mod pow_integer;
mod pow_s;
mod pow_u;
mod power_of_2;
mod product;
mod project_to_riemann_sphere;
mod reciprocal;
mod reciprocal_sqrt;
mod reciprocal_sqrt_gaussian_rational;
mod round_to_integer;
mod shl;
mod shl_round;
mod shr;
mod shr_round;
mod sqrt;
mod sqrt_gaussian_rational;
mod square;
mod sub;
mod sub_gaussian_rational;
mod sub_mul;
mod sub_mul_gaussian_rational;
mod sum;
