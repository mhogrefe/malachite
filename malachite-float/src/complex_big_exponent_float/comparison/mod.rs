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
/// Comparison of the absolute values of
/// [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat)s.
pub mod cmp_abs;
/// Equality of [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat)s,
/// [`ComparableComplexBigExponentFloat`](super::ComparableComplexBigExponentFloat)s, and
/// [`ComparableComplexBigExponentFloatRef`](super::ComparableComplexBigExponentFloatRef)s.
pub mod eq;
/// Equality of the absolute values of [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat)s.
pub mod eq_abs;
/// Equality of the absolute values of [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat)s
/// and [`BigExponentFloat`](crate::BigExponentFloat)s.
pub mod eq_abs_big_exponent_float;
/// Equality of the absolute values of [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat)s
/// and [`ComplexFloat`](crate::ComplexFloat)s.
pub mod eq_abs_complex_float;
/// Equality of the absolute values of [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat)s
/// and [`Float`](crate::Float)s.
pub mod eq_abs_float;
/// Equality of the absolute values of [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat)s
/// and [`GaussianInteger`](malachite_nz::gaussian_integer::GaussianInteger)s.
pub mod eq_abs_gaussian_integer;
/// Equality of the absolute values of [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat)s
/// and [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational)s.
pub mod eq_abs_gaussian_rational;
/// Equality of the absolute values of [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat)s
/// and [`Integer`](malachite_nz::integer::Integer)s.
pub mod eq_abs_integer;
/// Equality of the absolute values of [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat)s
/// and [`Natural`](malachite_nz::natural::Natural)s.
pub mod eq_abs_natural;
/// Equality of the absolute values of [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat)s
/// and primitive floats.
///
/// # eq_abs
/// ```
/// use core::str::FromStr;
/// use malachite_base::num::comparison::traits::EqAbs;
/// use malachite_float::ComplexBigExponentFloat;
///
/// // |3.0+4.0i| = 5
/// let x = ComplexBigExponentFloat::from_str("3.0+4.0i").unwrap();
/// assert!(x.eq_abs(&5.0f64));
/// assert!(x.ne_abs(&5.5f64));
/// assert!(5.0f64.eq_abs(&x));
/// assert!(x.eq_abs(&-5.0f32));
/// assert!(x.ne_abs(&-5.5f32));
/// assert!((-5.0f32).eq_abs(&x));
/// ```
pub mod eq_abs_primitive_float;
/// Equality of the absolute values of [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat)s
/// and primitive integers.
///
/// # eq_abs
/// ```
/// use core::str::FromStr;
/// use malachite_base::num::comparison::traits::EqAbs;
/// use malachite_float::ComplexBigExponentFloat;
///
/// // |3.0+4.0i| = 5
/// let x = ComplexBigExponentFloat::from_str("3.0+4.0i").unwrap();
/// assert!(x.eq_abs(&5u32));
/// assert!(x.ne_abs(&6u32));
/// assert!(5u32.eq_abs(&x));
/// assert!(x.eq_abs(&-5i32));
/// assert!(x.ne_abs(&-6i32));
/// assert!((-5i32).eq_abs(&x));
/// ```
pub mod eq_abs_primitive_int;
/// Equality of the absolute values of [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat)s
/// and [`Rational`](malachite_q::Rational)s.
pub mod eq_abs_rational;
/// Hashing of [`ComparableComplexBigExponentFloat`](super::ComparableComplexBigExponentFloat)s and
/// [`ComparableComplexBigExponentFloatRef`](super::ComparableComplexBigExponentFloatRef)s.
pub mod hash;
/// Comparison of the absolute values of
/// [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat)s and
/// [`BigExponentFloat`](crate::BigExponentFloat)s.
pub mod partial_cmp_abs_big_exponent_float;
/// Comparison of the absolute values of
/// [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat)s and
/// [`ComplexFloat`](crate::ComplexFloat)s.
pub mod partial_cmp_abs_complex_float;
/// Comparison of the absolute values of
/// [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat)s and [`Float`](crate::Float)s.
pub mod partial_cmp_abs_float;
/// Comparison of the absolute values of
/// [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat)s and
/// [`GaussianInteger`](malachite_nz::gaussian_integer::GaussianInteger)s.
pub mod partial_cmp_abs_gaussian_integer;
/// Comparison of the absolute values of
/// [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat)s and
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational)s.
pub mod partial_cmp_abs_gaussian_rational;
/// Comparison of the absolute values of
/// [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat)s and
/// [`Integer`](malachite_nz::integer::Integer)s.
pub mod partial_cmp_abs_integer;
/// Comparison of the absolute values of
/// [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat)s and
/// [`Natural`](malachite_nz::natural::Natural)s.
pub mod partial_cmp_abs_natural;
/// Comparison of the absolute values of
/// [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat)s and primitive floats.
///
/// # partial_cmp_abs
/// ```
/// use core::str::FromStr;
/// use malachite_base::num::comparison::traits::PartialOrdAbs;
/// use malachite_float::ComplexBigExponentFloat;
/// use std::cmp::Ordering::*;
///
/// // |3.0+4.0i| = 5
/// let x = ComplexBigExponentFloat::from_str("3.0+4.0i").unwrap();
/// assert_eq!(x.partial_cmp_abs(&5.0f64), Some(Equal));
/// assert!(x.lt_abs(&5.5f64));
/// assert!(5.5f64.gt_abs(&x));
/// assert_eq!(x.partial_cmp_abs(&-5.0f32), Some(Equal));
/// assert!(x.lt_abs(&-5.5f32));
/// assert!((-5.5f32).gt_abs(&x));
/// ```
pub mod partial_cmp_abs_primitive_float;
/// Comparison of the absolute values of
/// [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat)s and primitive integers.
///
/// # partial_cmp_abs
/// ```
/// use core::str::FromStr;
/// use malachite_base::num::comparison::traits::PartialOrdAbs;
/// use malachite_float::ComplexBigExponentFloat;
/// use std::cmp::Ordering::*;
///
/// // |3.0+4.0i| = 5
/// let x = ComplexBigExponentFloat::from_str("3.0+4.0i").unwrap();
/// assert_eq!(x.partial_cmp_abs(&5u32), Some(Equal));
/// assert!(x.lt_abs(&6u32));
/// assert!(6u32.gt_abs(&x));
/// assert_eq!(x.partial_cmp_abs(&-5i32), Some(Equal));
/// assert!(x.lt_abs(&-6i32));
/// assert!((-6i32).gt_abs(&x));
/// ```
pub mod partial_cmp_abs_primitive_int;
/// Comparison of the absolute values of
/// [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat)s and
/// [`Rational`](malachite_q::Rational)s.
pub mod partial_cmp_abs_rational;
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
/// Polar comparison of [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat)s: by absolute
/// value and then by argument.
pub mod polar_cmp;
