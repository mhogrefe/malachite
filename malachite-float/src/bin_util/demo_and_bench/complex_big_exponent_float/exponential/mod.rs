// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::test_util::runner::Runner;

pub(crate) fn register(runner: &mut Runner) {
    compound::register(runner);
    compound_gaussian_rational::register(runner);
    exp::register(runner);
    exp_gaussian_rational::register(runner);
    exp_x_minus_1::register(runner);
    exp_x_minus_1_gaussian_rational::register(runner);
    lambert_w::register(runner);
    lambert_w_gaussian_rational::register(runner);
    ln::register(runner);
    ln_1_plus_x::register(runner);
    ln_1_plus_x_gaussian_rational::register(runner);
    ln_gaussian_rational::register(runner);
    log_base::register(runner);
    log_base_10::register(runner);
    log_base_10_1_plus_x::register(runner);
    log_base_10_1_plus_x_gaussian_rational::register(runner);
    log_base_10_gaussian_rational::register(runner);
    log_base_1_plus_x::register(runner);
    log_base_1_plus_x_gaussian_rational::register(runner);
    log_base_2::register(runner);
    log_base_2_1_plus_x::register(runner);
    log_base_2_1_plus_x_gaussian_rational::register(runner);
    log_base_2_gaussian_rational::register(runner);
    log_base_big_exponent_float_base::register(runner);
    log_base_big_exponent_float_base_1_plus_x::register(runner);
    log_base_big_exponent_float_base_1_plus_x_gaussian_rational::register(runner);
    log_base_gaussian_rational::register(runner);
    log_base_gaussian_rational_big_exponent_float_base::register(runner);
    log_base_gaussian_rational_rational_base::register(runner);
    log_base_power_of_2::register(runner);
    log_base_power_of_2_1_plus_x::register(runner);
    log_base_power_of_2_1_plus_x_gaussian_rational::register(runner);
    log_base_power_of_2_gaussian_rational::register(runner);
    log_base_rational_base::register(runner);
    log_base_rational_base_1_plus_x::register(runner);
    log_base_rational_base_1_plus_x_gaussian_rational::register(runner);
    power_of_10::register(runner);
    power_of_10_gaussian_rational::register(runner);
    power_of_10_x_minus_1::register(runner);
    power_of_10_x_minus_1_gaussian_rational::register(runner);
    power_of_2_gaussian_rational::register(runner);
    power_of_2_of_complex_big_exponent_float::register(runner);
    power_of_2_x_minus_1::register(runner);
    power_of_2_x_minus_1_gaussian_rational::register(runner);
    tree_t::register(runner);
    tree_t_gaussian_rational::register(runner);
    unsigned_pow::register(runner);
    unsigned_pow_gaussian_rational::register(runner);
    unsigned_pow_x_minus_1::register(runner);
    unsigned_pow_x_minus_1_gaussian_rational::register(runner);
    wright_omega::register(runner);
    wright_omega_gaussian_rational::register(runner);
}

mod compound;
mod compound_gaussian_rational;
mod exp;
mod exp_gaussian_rational;
mod exp_x_minus_1;
mod exp_x_minus_1_gaussian_rational;
mod lambert_w;
mod lambert_w_gaussian_rational;
mod ln;
mod ln_1_plus_x;
mod ln_1_plus_x_gaussian_rational;
mod ln_gaussian_rational;
mod log_base;
mod log_base_10;
mod log_base_10_1_plus_x;
mod log_base_10_1_plus_x_gaussian_rational;
mod log_base_10_gaussian_rational;
mod log_base_1_plus_x;
mod log_base_1_plus_x_gaussian_rational;
mod log_base_2;
mod log_base_2_1_plus_x;
mod log_base_2_1_plus_x_gaussian_rational;
mod log_base_2_gaussian_rational;
mod log_base_big_exponent_float_base;
mod log_base_big_exponent_float_base_1_plus_x;
mod log_base_big_exponent_float_base_1_plus_x_gaussian_rational;
mod log_base_gaussian_rational;
mod log_base_gaussian_rational_big_exponent_float_base;
mod log_base_gaussian_rational_rational_base;
mod log_base_power_of_2;
mod log_base_power_of_2_1_plus_x;
mod log_base_power_of_2_1_plus_x_gaussian_rational;
mod log_base_power_of_2_gaussian_rational;
mod log_base_rational_base;
mod log_base_rational_base_1_plus_x;
mod log_base_rational_base_1_plus_x_gaussian_rational;
mod power_of_10;
mod power_of_10_gaussian_rational;
mod power_of_10_x_minus_1;
mod power_of_10_x_minus_1_gaussian_rational;
mod power_of_2_gaussian_rational;
mod power_of_2_of_complex_big_exponent_float;
mod power_of_2_x_minus_1;
mod power_of_2_x_minus_1_gaussian_rational;
mod tree_t;
mod tree_t_gaussian_rational;
mod unsigned_pow;
mod unsigned_pow_gaussian_rational;
mod unsigned_pow_x_minus_1;
mod unsigned_pow_x_minus_1_gaussian_rational;
mod wright_omega;
mod wright_omega_gaussian_rational;
