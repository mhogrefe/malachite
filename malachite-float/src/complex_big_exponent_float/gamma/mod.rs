// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

/// The beta function of two [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat)s, with each
/// part rounded only once.
pub mod beta;
/// The beta function of a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat) and a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), computed without
/// rounding the numbers first.
pub mod beta_complex_big_exponent_float_gaussian_rational;
/// The beta function of two
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational)s, computed without
/// rounding the numbers first.
pub mod beta_gaussian_rational;
pub(crate) mod beta_parts;
/// The digamma function of a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat), with each
/// part rounded only once.
pub mod digamma;
/// The digamma function of a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), computed without
/// rounding the number first.
pub mod digamma_gaussian_rational;
pub(crate) mod digamma_parts;
/// The gamma function of a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat), with each
/// part rounded only once.
#[allow(clippy::module_inception)]
pub mod gamma;
/// The gamma function of a [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational),
/// computed without rounding the number first.
pub mod gamma_gaussian_rational;
pub(crate) mod gamma_parts;
/// The logarithm of the absolute value of the beta function of two
/// [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat)s.
pub mod ln_abs_beta;
/// The logarithm of the absolute value of the beta function of a
/// [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat) and a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), computed without
/// rounding the numbers first.
pub mod ln_abs_beta_complex_big_exponent_float_gaussian_rational;
/// The logarithm of the absolute value of the beta function of two
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational)s, computed without
/// rounding the numbers first.
pub mod ln_abs_beta_gaussian_rational;
/// The logarithm of the absolute value of the gamma function of a
/// [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat).
pub mod ln_abs_gamma;
/// The logarithm of the absolute value of the gamma function of a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), computed without
/// rounding the number first.
pub mod ln_abs_gamma_gaussian_rational;
/// The logarithm of the beta function of two
/// [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat)s, with each part rounded only once.
pub mod ln_beta;
/// The logarithm of the beta function of a
/// [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat) and a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), computed without
/// rounding the numbers first.
pub mod ln_beta_complex_big_exponent_float_gaussian_rational;
/// The logarithm of the beta function of two
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational)s, computed without
/// rounding the numbers first.
pub mod ln_beta_gaussian_rational;
pub(crate) mod ln_beta_parts;
/// The logarithm of the gamma function of a
/// [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat), with each part rounded only once.
pub mod ln_gamma;
/// The logarithm of the gamma function of a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), computed without
/// rounding the number first.
pub mod ln_gamma_gaussian_rational;
pub(crate) mod ln_gamma_parts;
/// The reciprocal gamma function of a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat),
/// with each part rounded only once.
pub mod reciprocal_gamma;
/// The reciprocal gamma function of a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), computed without
/// rounding the number first.
pub mod reciprocal_gamma_gaussian_rational;
pub(crate) mod reciprocal_gamma_parts;
