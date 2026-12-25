// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

/// Functions for computing the argument of a
/// [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat), in radians or in fractions of a
/// turn.
pub mod arg;
/// The argument of a [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational),
/// computed without rounding it first.
pub mod arg_gaussian_rational;
/// Functions for computing a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat) from its
/// absolute value and its argument, with the argument in radians or in fractions of a turn.
pub mod from_polar_form;
/// Functions for computing a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat) from its
/// absolute value and its argument, given as [`Rational`](malachite_q::Rational)s.
pub mod from_polar_form_rational;
/// Functions for computing the absolute value and the argument of a
/// [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat) together, with the argument in
/// radians or in fractions of a turn.
pub mod polar_form;
/// The polar form of a [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational),
/// computed without rounding it first.
pub mod polar_form_gaussian_rational;
