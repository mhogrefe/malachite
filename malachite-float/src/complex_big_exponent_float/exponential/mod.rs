// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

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
