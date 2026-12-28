// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

/// The inverse cosine of a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat), with each
/// part rounded only once.
pub mod acos;
/// The inverse cosine of a [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational),
/// without rounding the number first.
pub mod acos_gaussian_rational;
/// The inverse cotangent of a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat), with
/// each part rounded only once.
pub mod acot;
/// The inverse cotangent of a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), without rounding the
/// number first.
pub mod acot_gaussian_rational;
/// The inverse cosecant of a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat), with each
/// part rounded only once.
pub mod acsc;
/// The inverse cosecant of a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), without rounding the
/// number first.
pub mod acsc_gaussian_rational;
/// Functions for computing the argument of a
/// [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat), in radians or in fractions of a
/// turn.
pub mod arg;
/// The argument of a [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational),
/// computed without rounding it first.
pub mod arg_gaussian_rational;
/// The inverse secant of a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat), with each
/// part rounded only once.
pub mod asec;
/// The inverse secant of a [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational),
/// without rounding the number first.
pub mod asec_gaussian_rational;
/// The inverse sine of a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat), with each
/// part rounded only once.
pub mod asin;
/// The inverse sine of a [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational),
/// without rounding the number first.
pub mod asin_gaussian_rational;
/// The inverse tangent of a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat), with each
/// part rounded only once.
pub mod atan;
/// The inverse tangent of a [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational),
/// without rounding the number first.
pub mod atan_gaussian_rational;
/// $e^{ix}=\cos x+i\sin x$, where $x$ is a [`BigExponentFloat`](crate::BigExponentFloat), as a
/// [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat), with each part rounded only once.
/// The angle may be given in radians, as a multiple of $\pi$, or in fractions of a turn.
pub mod cis;
/// $e^{ix}=\cos x+i\sin x$, where $x$ is a [`Rational`](malachite_q::Rational), as a
/// [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat), with each part rounded only once.
/// The angle may be given in radians, as a multiple of $\pi$, or in fractions of a turn.
pub mod cis_rational;
/// The cosine of a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat), with each part
/// rounded only once.
pub mod cos;
/// The cosine of a [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), without
/// rounding the number first.
pub mod cos_gaussian_rational;
/// The cotangent of a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat), with each part
/// rounded only once.
pub mod cot;
/// The cotangent of a [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational),
/// without rounding the number first.
pub mod cot_gaussian_rational;
/// The cosecant of a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat), with each part
/// rounded only once.
pub mod csc;
/// The cosecant of a [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational),
/// without rounding the number first.
pub mod csc_gaussian_rational;
/// Functions for computing a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat) from its
/// absolute value and its argument, with the argument in radians or in fractions of a turn.
pub mod from_polar_form;
/// Functions for computing a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat) from its
/// absolute value and its argument, given as [`Rational`](malachite_q::Rational)s.
pub mod from_polar_form_rational;
pub(crate) mod inverse_parts;
/// Functions for computing the absolute value and the argument of a
/// [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat) together, with the argument in
/// radians or in fractions of a turn.
pub mod polar_form;
/// The polar form of a [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational),
/// computed without rounding it first.
pub mod polar_form_gaussian_rational;
/// The secant of a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat), with each part
/// rounded only once.
pub mod sec;
/// The secant of a [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), without
/// rounding the number first.
pub mod sec_gaussian_rational;
/// The sine of a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat), with each part
/// rounded only once.
pub mod sin;
/// The sine and cosine of a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat), computed
/// together.
pub mod sin_cos;
/// The sine and cosine of a [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational),
/// computed together, without rounding the number first.
pub mod sin_cos_gaussian_rational;
/// The sine of a [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), without
/// rounding the number first.
pub mod sin_gaussian_rational;
/// The tangent of a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat), with each part
/// rounded only once.
pub mod tan;
/// The tangent of a [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), without
/// rounding the number first.
pub mod tan_gaussian_rational;
