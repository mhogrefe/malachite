// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

/// Comparison of [`ComparableComplexFloat`](super::ComparableComplexFloat)s and
/// [`ComparableComplexFloatRef`](super::ComparableComplexFloatRef)s.
pub mod cmp;
/// Equality of [`ComplexFloat`](crate::ComplexFloat)s,
/// [`ComparableComplexFloat`](super::ComparableComplexFloat)s, and
/// [`ComparableComplexFloatRef`](super::ComparableComplexFloatRef)s.
pub mod eq;
/// Hashing of [`ComparableComplexFloat`](super::ComparableComplexFloat)s and
/// [`ComparableComplexFloatRef`](super::ComparableComplexFloatRef)s.
pub mod hash;
/// Equality of [`ComplexFloat`](crate::ComplexFloat)s and
/// [`BigExponentFloat`](crate::BigExponentFloat)s.
pub mod partial_eq_big_exponent_float;
/// Equality of [`ComplexFloat`](crate::ComplexFloat)s and [`Float`](crate::Float)s.
pub mod partial_eq_float;
/// Equality of [`ComplexFloat`](crate::ComplexFloat)s and
/// [`GaussianInteger`](malachite_nz::gaussian_integer::GaussianInteger)s.
pub mod partial_eq_gaussian_integer;
/// Equality of [`ComplexFloat`](crate::ComplexFloat)s and
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational)s.
pub mod partial_eq_gaussian_rational;
/// Equality of [`ComplexFloat`](crate::ComplexFloat)s and
/// [`Integer`](malachite_nz::integer::Integer)s.
pub mod partial_eq_integer;
/// Equality of [`ComplexFloat`](crate::ComplexFloat)s and
/// [`Natural`](malachite_nz::natural::Natural)s.
pub mod partial_eq_natural;
/// Equality of [`ComplexFloat`](crate::ComplexFloat)s and primitive floats.
///
/// # partial_eq
/// ```
/// use malachite_base::num::basic::traits::{I, NaN, OneHalf};
/// use malachite_float::ComplexFloat;
///
/// assert!(ComplexFloat::ONE_HALF == 0.5);
/// assert!(ComplexFloat::ONE_HALF != -0.5);
/// assert!(ComplexFloat::I != 0.0);
/// assert!(ComplexFloat::NAN != 0.0);
///
/// assert!(0.5 == ComplexFloat::ONE_HALF);
/// assert!(0.0 != ComplexFloat::I);
/// ```
pub mod partial_eq_primitive_float;
/// Equality of [`ComplexFloat`](crate::ComplexFloat)s and primitive integers.
///
/// # partial_eq
/// ```
/// use malachite_base::num::basic::traits::{I, NegativeOne, Two};
/// use malachite_float::ComplexFloat;
///
/// assert!(ComplexFloat::TWO == 2u64);
/// assert!(ComplexFloat::I != 1u64);
///
/// assert!(ComplexFloat::NEGATIVE_ONE == -1i64);
/// assert!(ComplexFloat::I != -1i64);
///
/// assert!(2u64 == ComplexFloat::TWO);
/// assert!(1u64 != ComplexFloat::I);
///
/// assert!(-1i64 == ComplexFloat::NEGATIVE_ONE);
/// assert!(-1i64 != ComplexFloat::I);
/// ```
pub mod partial_eq_primitive_int;
/// Equality of [`ComplexFloat`](crate::ComplexFloat)s and [`Rational`](malachite_q::Rational)s.
pub mod partial_eq_rational;
