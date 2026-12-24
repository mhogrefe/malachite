// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

/// Comparison of [`ComparableComplexBigExponentFloat`](super::ComparableComplexBigExponentFloat)s
/// and [`ComparableComplexBigExponentFloatRef`](super::ComparableComplexBigExponentFloatRef)s.
pub mod cmp;
/// Equality of [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat)s,
/// [`ComparableComplexBigExponentFloat`](super::ComparableComplexBigExponentFloat)s, and
/// [`ComparableComplexBigExponentFloatRef`](super::ComparableComplexBigExponentFloatRef)s.
pub mod eq;
/// Hashing of [`ComparableComplexBigExponentFloat`](super::ComparableComplexBigExponentFloat)s and
/// [`ComparableComplexBigExponentFloatRef`](super::ComparableComplexBigExponentFloatRef)s.
pub mod hash;
/// Equality of [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat)s and
/// [`BigExponentFloat`](crate::BigExponentFloat)s.
pub mod partial_eq_big_exponent_float;
/// Equality of [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat)s and
/// [`ComplexFloat`](crate::ComplexFloat)s.
pub mod partial_eq_complex_float;
/// Equality of [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat)s and
/// [`Float`](crate::Float)s.
pub mod partial_eq_float;
/// Equality of [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat)s and
/// [`GaussianInteger`](malachite_nz::gaussian_integer::GaussianInteger)s.
pub mod partial_eq_gaussian_integer;
/// Equality of [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat)s and
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational)s.
pub mod partial_eq_gaussian_rational;
/// Equality of [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat)s and
/// [`Integer`](malachite_nz::integer::Integer)s.
pub mod partial_eq_integer;
/// Equality of [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat)s and
/// [`Natural`](malachite_nz::natural::Natural)s.
pub mod partial_eq_natural;
/// Equality of [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat)s and primitive floats.
///
/// # partial_eq
/// ```
/// use malachite_base::num::basic::traits::{I, NaN, OneHalf};
/// use malachite_float::ComplexBigExponentFloat;
///
/// assert!(ComplexBigExponentFloat::ONE_HALF == 0.5);
/// assert!(ComplexBigExponentFloat::ONE_HALF != -0.5);
/// assert!(ComplexBigExponentFloat::I != 0.0);
/// assert!(ComplexBigExponentFloat::NAN != 0.0);
///
/// assert!(0.5 == ComplexBigExponentFloat::ONE_HALF);
/// assert!(0.0 != ComplexBigExponentFloat::I);
/// ```
pub mod partial_eq_primitive_float;
/// Equality of [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat)s and primitive integers.
///
/// # partial_eq
/// ```
/// use malachite_base::num::basic::traits::{I, NegativeOne, Two};
/// use malachite_float::ComplexBigExponentFloat;
///
/// assert!(ComplexBigExponentFloat::TWO == 2u64);
/// assert!(ComplexBigExponentFloat::I != 1u64);
///
/// assert!(ComplexBigExponentFloat::NEGATIVE_ONE == -1i64);
/// assert!(ComplexBigExponentFloat::I != -1i64);
///
/// assert!(2u64 == ComplexBigExponentFloat::TWO);
/// assert!(1u64 != ComplexBigExponentFloat::I);
///
/// assert!(-1i64 == ComplexBigExponentFloat::NEGATIVE_ONE);
/// assert!(-1i64 != ComplexBigExponentFloat::I);
/// ```
pub mod partial_eq_primitive_int;
/// Equality of [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat)s and
/// [`Rational`](malachite_q::Rational)s.
pub mod partial_eq_rational;
