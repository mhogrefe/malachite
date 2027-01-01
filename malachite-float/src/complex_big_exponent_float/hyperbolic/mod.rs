// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

/// The inverse hyperbolic cosine of a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat),
/// with each part rounded only once.
pub mod acosh;
/// The inverse hyperbolic cosine of a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), without rounding the
/// number first.
pub mod acosh_gaussian_rational;
/// The inverse hyperbolic cotangent of a
/// [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat), with each part rounded only once.
pub mod acoth;
/// The inverse hyperbolic cotangent of a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), without rounding the
/// number first.
pub mod acoth_gaussian_rational;
/// The inverse hyperbolic cosecant of a
/// [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat), with each part rounded only once.
pub mod acsch;
/// The inverse hyperbolic cosecant of a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), without rounding the
/// number first.
pub mod acsch_gaussian_rational;
/// The inverse hyperbolic secant of a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat),
/// with each part rounded only once.
pub mod asech;
/// The inverse hyperbolic secant of a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), without rounding the
/// number first.
pub mod asech_gaussian_rational;
/// The inverse hyperbolic sine of a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat),
/// with each part rounded only once.
pub mod asinh;
/// The inverse hyperbolic sine of a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), without rounding the
/// number first.
pub mod asinh_gaussian_rational;
/// The inverse hyperbolic tangent of a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat),
/// with each part rounded only once.
pub mod atanh;
/// The inverse hyperbolic tangent of a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), without rounding the
/// number first.
pub mod atanh_gaussian_rational;
/// The hyperbolic cosine of a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat), with
/// each part rounded only once.
pub mod cosh;
/// The hyperbolic cosine of a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), without rounding the
/// number first.
pub mod cosh_gaussian_rational;
/// The hyperbolic cotangent of a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat), with
/// each part rounded only once.
pub mod coth;
/// The hyperbolic cotangent of a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), without rounding the
/// number first.
pub mod coth_gaussian_rational;
/// The hyperbolic cosecant of a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat), with
/// each part rounded only once.
pub mod csch;
/// The hyperbolic cosecant of a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), without rounding the
/// number first.
pub mod csch_gaussian_rational;
/// The Gudermannian function of a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat), with
/// each part rounded only once.
pub mod gudermannian;
/// The Gudermannian function of a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), computed without
/// rounding the number first.
pub mod gudermannian_gaussian_rational;
pub(crate) mod gudermannian_parts;
/// The inverse Gudermannian function of a
/// [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat), with each part rounded only once.
pub mod inverse_gudermannian;
/// The inverse Gudermannian function of a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), computed without
/// rounding the number first.
pub mod inverse_gudermannian_gaussian_rational;
pub(crate) mod reciprocal_parts;
/// The hyperbolic secant of a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat), with
/// each part rounded only once.
pub mod sech;
/// The hyperbolic secant of a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), without rounding the
/// number first.
pub mod sech_gaussian_rational;
/// The hyperbolic sine of a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat), with each
/// part rounded only once.
pub mod sinh;
/// The hyperbolic sine and cosine of a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat),
/// computed together.
pub mod sinh_cosh;
/// The hyperbolic sine and cosine of a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), computed together,
/// without rounding the number first.
pub mod sinh_cosh_gaussian_rational;
/// The hyperbolic sine of a [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational),
/// without rounding the number first.
pub mod sinh_gaussian_rational;
/// The hyperbolic tangent of a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat), with
/// each part rounded only once.
pub mod tanh;
/// The hyperbolic tangent of a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), without rounding the
/// number first.
pub mod tanh_gaussian_rational;
