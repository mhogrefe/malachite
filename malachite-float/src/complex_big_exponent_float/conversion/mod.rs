// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

/// Functions for converting a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat) to a
/// [`BigExponentFloat`](crate::BigExponentFloat).
pub mod big_exponent_float_from_complex_big_exponent_float;
/// An implementation of [`Clone`] for [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat)s.
pub mod clone;
/// Functions for converting a [`ComplexFloat`](crate::ComplexFloat) to a
/// [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat).
pub mod complex_big_exponent_float_from_complex_float;
/// Functions for converting a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat) to a
/// [`ComplexFloat`](crate::ComplexFloat), exactly or with rounding.
pub mod complex_float_from_complex_big_exponent_float;
/// Functions for converting a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat) to a
/// [`Float`](crate::Float).
pub mod float_from_complex_big_exponent_float;
/// Functions for converting a [`BigExponentFloat`](crate::BigExponentFloat) to a
/// [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat).
pub mod from_big_exponent_float;
/// Functions for converting a [`Float`](crate::Float) to a
/// [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat).
pub mod from_float;
/// Functions for converting a [`GaussianInteger`](malachite_nz::gaussian_integer::GaussianInteger)
/// to a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat), exactly or with rounding.
pub mod from_gaussian_integer;
/// Functions for converting a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational) to a
/// [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat), exactly or with rounding.
pub mod from_gaussian_rational;
/// Functions for converting an [`Integer`](malachite_nz::integer::Integer) to a
/// [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat).
pub mod from_integer;
/// Functions for converting a [`Natural`](malachite_nz::natural::Natural) to a
/// [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat).
pub mod from_natural;
/// Functions for converting a primitive float to a
/// [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat).
///
/// # from
/// ```
/// use malachite_float::ComplexBigExponentFloat;
///
/// let z = ComplexBigExponentFloat::from(1.5f64);
/// assert_eq!(z.real.to_string(), "1.5");
/// assert_eq!(z.imaginary.to_string(), "0.0");
///
/// assert_eq!(
///     ComplexBigExponentFloat::from(f32::INFINITY)
///         .real
///         .to_string(),
///     "Infinity"
/// );
/// ```
pub mod from_primitive_float;
/// Functions for converting a primitive integer to a
/// [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat).
///
/// # from
/// ```
/// use malachite_float::ComplexBigExponentFloat;
///
/// let z = ComplexBigExponentFloat::from(123u8);
/// assert_eq!(z.real.to_string(), "123.0");
/// assert_eq!(z.imaginary.to_string(), "0.0");
///
/// assert_eq!(
///     ComplexBigExponentFloat::from(-123i64).real.to_string(),
///     "-123.0"
/// );
/// ```
pub mod from_primitive_int;
/// Functions for converting a [`Rational`](malachite_q::Rational) to a
/// [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat).
pub mod from_rational;
/// Functions for converting a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat) to a
/// [`GaussianInteger`](malachite_nz::gaussian_integer::GaussianInteger).
pub mod gaussian_integer_from_complex_big_exponent_float;
/// Functions for converting a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat) to a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational).
pub mod gaussian_rational_from_complex_big_exponent_float;
/// Functions for converting a real value to a purely imaginary
/// [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat).
pub mod imaginary_from;
/// Functions for converting a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat) to an
/// [`Integer`](malachite_nz::integer::Integer).
pub mod integer_from_complex_big_exponent_float;
/// Functions for determining whether a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat)
/// is a Gaussian integer.
pub mod is_gaussian_integer;
/// Functions for determining whether a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat)
/// is an integer.
pub mod is_integer;
/// Functions for determining whether a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat)
/// is a real number.
pub mod is_real;
/// Functions for converting a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat) to a
/// [`Natural`](malachite_nz::natural::Natural).
pub mod natural_from_complex_big_exponent_float;
/// Functions for converting a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat) to a
/// primitive float.
///
/// # try_from
/// ```
/// use malachite_base::num::basic::traits::I;
/// use malachite_float::ComplexBigExponentFloat;
///
/// let z = ComplexBigExponentFloat::from(1.5);
/// assert_eq!(f64::try_from(&z).unwrap(), 1.5);
/// assert_eq!(f64::try_from(z).unwrap(), 1.5);
///
/// // not real
/// assert!(f64::try_from(ComplexBigExponentFloat::I).is_err());
/// // not representable
/// assert!(f32::try_from(ComplexBigExponentFloat::from(0.1f64)).is_err());
/// ```
///
/// # convertible_from
/// ```
/// use malachite_base::num::basic::traits::I;
/// use malachite_base::num::conversion::traits::ConvertibleFrom;
/// use malachite_float::ComplexBigExponentFloat;
///
/// assert_eq!(
///     f64::convertible_from(&ComplexBigExponentFloat::from(1.5)),
///     true
/// );
/// assert_eq!(f64::convertible_from(&ComplexBigExponentFloat::I), false);
/// assert_eq!(
///     f32::convertible_from(&ComplexBigExponentFloat::from(0.1f64)),
///     false
/// );
/// ```
pub mod primitive_float_from_complex_big_exponent_float;
/// Functions for converting a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat) to a
/// primitive integer.
///
/// # try_from
/// ```
/// use malachite_base::num::basic::traits::I;
/// use malachite_float::ComplexBigExponentFloat;
///
/// let z = ComplexBigExponentFloat::from(-123);
/// assert_eq!(i32::try_from(&z).unwrap(), -123);
/// assert_eq!(i32::try_from(z).unwrap(), -123);
///
/// // not real
/// assert!(i32::try_from(ComplexBigExponentFloat::I).is_err());
/// // not representable
/// assert!(u8::try_from(ComplexBigExponentFloat::from(256)).is_err());
/// ```
///
/// # convertible_from
/// ```
/// use malachite_base::num::basic::traits::I;
/// use malachite_base::num::conversion::traits::ConvertibleFrom;
/// use malachite_float::ComplexBigExponentFloat;
///
/// assert_eq!(
///     i32::convertible_from(&ComplexBigExponentFloat::from(-123)),
///     true
/// );
/// assert_eq!(i32::convertible_from(&ComplexBigExponentFloat::I), false);
/// assert_eq!(
///     u8::convertible_from(&ComplexBigExponentFloat::from(256)),
///     false
/// );
/// ```
pub mod primitive_int_from_complex_big_exponent_float;
/// Functions for converting a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat) to a
/// [`Rational`](malachite_q::Rational).
pub mod rational_from_complex_big_exponent_float;
