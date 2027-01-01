// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

/// $(1+x)^n$, where $x$ is a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat) and $n$ is
/// an [`i64`], with each part rounded only once.
pub mod compound;
/// $(1+x)^n$, where $x$ is a [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational)
/// and $n$ is an [`i64`], computed without rounding $x$ first.
pub mod compound_gaussian_rational;
/// The exponential of a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat), with each part
/// rounded only once.
pub mod exp;
/// The exponential of a [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational),
/// computed without rounding it first.
pub mod exp_gaussian_rational;
/// $e^x-1$, where $x$ is a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat), with each
/// part rounded only once.
pub mod exp_x_minus_1;
/// $e^x-1$, where $x$ is a [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational),
/// computed without rounding $x$ first.
pub mod exp_x_minus_1_gaussian_rational;
/// $W_k(x)$, the $k$th branch of the Lambert $W$ function, where $x$ is a
/// [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat), with each part rounded only once.
pub mod lambert_w;
/// $W_k(x)$, the $k$th branch of the Lambert $W$ function, where $x$ is a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), computed without
/// rounding $x$ first.
pub mod lambert_w_gaussian_rational;
pub(crate) mod lambert_w_parts;
/// The natural logarithm of a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat), with
/// each part rounded only once.
pub mod ln;
/// $\ln(1+x)$, where $x$ is a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat), with
/// each part rounded only once.
pub mod ln_1_plus_x;
/// $\ln(1+x)$, where $x$ is a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), computed without
/// rounding $x$ first.
pub mod ln_1_plus_x_gaussian_rational;
/// The natural logarithm of a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), computed without
/// rounding it first.
pub mod ln_gaussian_rational;
/// $\log_b x$, where $x$ is a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat) and $b$
/// is an integer greater than 1, with each part rounded only once.
pub mod log_base;
/// $\log_{10} x$, where $x$ is a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat), with
/// each part rounded only once.
pub mod log_base_10;
/// $\log_{10}(1+x)$, where $x$ is a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat),
/// with each part rounded only once.
pub mod log_base_10_1_plus_x;
/// $\log_{10}(1+x)$, where $x$ is a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), computed without
/// rounding $x$ first.
pub mod log_base_10_1_plus_x_gaussian_rational;
/// $\log_{10} x$, where $x$ is a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), computed without
/// rounding $x$ first.
pub mod log_base_10_gaussian_rational;
/// $\log_b(1+x)$, where $x$ is a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat) and
/// $b$ is an integer greater than 1, with each part rounded only once.
pub mod log_base_1_plus_x;
/// $\log_b(1+x)$, where $x$ is a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational) and $b$ is an integer
/// greater than 1, computed without rounding $x$ first.
pub mod log_base_1_plus_x_gaussian_rational;
/// $\log_2 x$, where $x$ is a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat), with
/// each part rounded only once.
pub mod log_base_2;
/// $\log_2(1+x)$, where $x$ is a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat), with
/// each part rounded only once.
pub mod log_base_2_1_plus_x;
/// $\log_2(1+x)$, where $x$ is a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), computed without
/// rounding $x$ first.
pub mod log_base_2_1_plus_x_gaussian_rational;
/// $\log_2 x$, where $x$ is a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), computed without
/// rounding $x$ first.
pub mod log_base_2_gaussian_rational;
/// $\log_b x$, where $x$ is a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat) and $b$
/// is a [`BigExponentFloat`](crate::BigExponentFloat), with each part rounded only once.
pub mod log_base_big_exponent_float_base;
/// $\log_b(1+x)$, where $x$ is a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat) and
/// $b$ is a [`BigExponentFloat`](crate::BigExponentFloat), with each part rounded only once.
pub mod log_base_big_exponent_float_base_1_plus_x;
/// $\log_b(1+x)$, where $x$ is a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational) and $b$ is a
/// [`BigExponentFloat`](crate::BigExponentFloat), computed without rounding $x$ first.
pub mod log_base_big_exponent_float_base_1_plus_x_gaussian_rational;
/// $\log_b x$, where $x$ is a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational) and $b$ is an integer
/// greater than 1, computed without rounding $x$ first.
pub mod log_base_gaussian_rational;
/// $\log_b x$, where $x$ is a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational) and $b$ is a
/// [`BigExponentFloat`](crate::BigExponentFloat), computed without rounding $x$ first.
pub mod log_base_gaussian_rational_big_exponent_float_base;
/// $\log_b x$, where $x$ is a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational) and $b$ is a
/// [`Rational`](malachite_q::Rational) greater than 1, computed without rounding $x$ first.
pub mod log_base_gaussian_rational_rational_base;
/// $\log_{2^k} x$, where $x$ is a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat) and
/// $k$ is a nonzero integer, with each part rounded only once.
pub mod log_base_power_of_2;
/// $\log_{2^k}(1+x)$, where $x$ is a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat)
/// and $k$ is a nonzero integer, with each part rounded only once.
pub mod log_base_power_of_2_1_plus_x;
/// $\log_{2^k}(1+x)$, where $x$ is a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational) and $k$ is a nonzero
/// integer, computed without rounding $x$ first.
pub mod log_base_power_of_2_1_plus_x_gaussian_rational;
/// $\log_{2^k} x$, where $x$ is a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational) and $k$ is a nonzero
/// integer, computed without rounding $x$ first.
pub mod log_base_power_of_2_gaussian_rational;
/// $\log_b x$, where $x$ is a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat) and $b$
/// is a [`Rational`](malachite_q::Rational) greater than 1, with each part rounded only once.
pub mod log_base_rational_base;
/// $\log_b(1+x)$, where $x$ is a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat) and
/// $b$ is a [`Rational`](malachite_q::Rational) greater than 1, with each part rounded only once.
pub mod log_base_rational_base_1_plus_x;
/// $\log_b(1+x)$, where $x$ is a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational) and $b$ is a
/// [`Rational`](malachite_q::Rational) greater than 1, computed without rounding $x$ first.
pub mod log_base_rational_base_1_plus_x_gaussian_rational;
/// $10^x$, where $x$ is a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat), with each
/// part rounded only once.
pub mod power_of_10;
/// $10^x$, where $x$ is a [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational),
/// computed without rounding $x$ first.
pub mod power_of_10_gaussian_rational;
/// $10^x-1$, where $x$ is a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat), with each
/// part rounded only once.
pub mod power_of_10_x_minus_1;
/// $10^x-1$, where $x$ is a [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational),
/// computed without rounding $x$ first.
pub mod power_of_10_x_minus_1_gaussian_rational;
/// $2^x$, where $x$ is a [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational),
/// computed without rounding $x$ first.
pub mod power_of_2_gaussian_rational;
/// $2^x$, where $x$ is a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat), with each
/// part rounded only once.
pub mod power_of_2_of_complex_big_exponent_float;
/// $2^x-1$, where $x$ is a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat), with each
/// part rounded only once.
pub mod power_of_2_x_minus_1;
/// $2^x-1$, where $x$ is a [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational),
/// computed without rounding $x$ first.
pub mod power_of_2_x_minus_1_gaussian_rational;
/// $T_k(x)$, the $k$th branch of the tree function, where $x$ is a
/// [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat), with each part rounded only once.
pub mod tree_t;
/// $T_k(x)$, the $k$th branch of the tree function, where $x$ is a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), computed without
/// rounding $x$ first.
pub mod tree_t_gaussian_rational;
/// $u^x$, where $u$ is a [`u64`] and $x$ is a
/// [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat), with each part rounded only once.
pub mod unsigned_pow;
/// $u^x$, where $u$ is a [`u64`] and $x$ is a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), computed without
/// rounding $x$ first.
pub mod unsigned_pow_gaussian_rational;
/// $u^x-1$, where $u$ is a [`u64`] and $x$ is a
/// [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat), with each part rounded only once.
pub mod unsigned_pow_x_minus_1;
/// $u^x-1$, where $u$ is a [`u64`] and $x$ is a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), computed without
/// rounding $x$ first.
pub mod unsigned_pow_x_minus_1_gaussian_rational;
/// The Wright omega function of a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat), with
/// each part rounded only once.
pub mod wright_omega;
/// The Wright omega function of a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), computed without
/// rounding the number first.
pub mod wright_omega_gaussian_rational;
pub(crate) mod wright_omega_parts;
