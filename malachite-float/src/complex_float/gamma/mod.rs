// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

/// The beta function of two [`ComplexFloat`](crate::ComplexFloat)s, with each part rounded only
/// once.
pub mod beta;
/// The beta function of a [`ComplexFloat`](crate::ComplexFloat) and a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), computed without
/// rounding the numbers first.
pub mod beta_complex_float_gaussian_rational;
/// The beta function of two
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational)s, computed without
/// rounding the numbers first.
pub mod beta_gaussian_rational;
/// The digamma function of a [`ComplexFloat`](crate::ComplexFloat), with each part rounded only
/// once.
pub mod digamma;
/// The digamma function of a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), computed without
/// rounding the number first.
pub mod digamma_gaussian_rational;
/// The gamma function of a [`ComplexFloat`](crate::ComplexFloat), with each part rounded only once.
#[allow(clippy::module_inception)]
pub mod gamma;
/// The gamma function of a [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational),
/// computed without rounding the number first.
pub mod gamma_gaussian_rational;
/// The logarithm of the absolute value of the beta function of two
/// [`ComplexFloat`](crate::ComplexFloat)s.
pub mod ln_abs_beta;
/// The logarithm of the absolute value of the beta function of a
/// [`ComplexFloat`](crate::ComplexFloat) and a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), computed without
/// rounding the numbers first.
pub mod ln_abs_beta_complex_float_gaussian_rational;
/// The logarithm of the absolute value of the beta function of two
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational)s, computed without
/// rounding the numbers first.
pub mod ln_abs_beta_gaussian_rational;
/// The logarithm of the absolute value of the gamma function of a
/// [`ComplexFloat`](crate::ComplexFloat).
pub mod ln_abs_gamma;
/// The logarithm of the absolute value of the gamma function of a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), computed without
/// rounding the number first.
pub mod ln_abs_gamma_gaussian_rational;
/// The logarithm of the beta function of two [`ComplexFloat`](crate::ComplexFloat)s, with each part
/// rounded only once.
pub mod ln_beta;
/// The logarithm of the beta function of a [`ComplexFloat`](crate::ComplexFloat) and a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), computed without
/// rounding the numbers first.
pub mod ln_beta_complex_float_gaussian_rational;
/// The logarithm of the beta function of two
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational)s, computed without
/// rounding the numbers first.
pub mod ln_beta_gaussian_rational;
/// The logarithm of the gamma function of a [`ComplexFloat`](crate::ComplexFloat), with each part
/// rounded only once.
pub mod ln_gamma;
/// The logarithm of the gamma function of a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), computed without
/// rounding the number first.
pub mod ln_gamma_gaussian_rational;
/// The reciprocal gamma function of a [`ComplexFloat`](crate::ComplexFloat), with each part rounded
/// only once.
pub mod reciprocal_gamma;
/// The reciprocal gamma function of a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), computed without
/// rounding the number first.
pub mod reciprocal_gamma_gaussian_rational;
