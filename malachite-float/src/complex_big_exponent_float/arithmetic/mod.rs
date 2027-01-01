// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

/// Functions for computing the absolute value of a
/// [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat).
pub mod abs;
/// The absolute value of a [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational),
/// computed without rounding it first.
pub mod abs_gaussian_rational;
/// Implementations of [`AbsSquared`](malachite_base::num::arithmetic::traits::AbsSquared) and
/// related functions, for computing the squared absolute value of a
/// [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat).
pub mod abs_squared;
/// Addition of [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat)s, exact or with each
/// part rounded separately.
pub mod add;
/// Addition of [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat)s and
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational)s, with each part rounded
/// separately. The Gaussian rationals are not rounded first, so each part is rounded only once.
pub mod add_gaussian_rational;
/// Implementations of [`AddMul`](malachite_base::num::arithmetic::traits::AddMul) and
/// [`AddMulAssign`](malachite_base::num::arithmetic::traits::AddMulAssign), traits for adding a
/// number and the product of two other numbers, and related functions.
pub mod add_mul;
/// Functions for adding a number and the product of two other numbers, where the last factor is a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational).
pub mod add_mul_gaussian_rational;
/// Implementations of [`Average`](malachite_base::num::arithmetic::traits::Average) and
/// [`AverageAssign`](malachite_base::num::arithmetic::traits::AverageAssign), traits for computing
/// the average of two numbers, and related functions.
pub mod average;
/// An implementation of
/// [`CanonicalUnitIPow`](malachite_base::num::arithmetic::traits::CanonicalUnitIPow), a trait for
/// finding the power of $i$ that brings a number into canonical Gaussian-unit form.
pub mod canonical_unit_i_pow;
/// Implementations of
/// [`CanonicalizeGaussianUnit`](malachite_base::num::arithmetic::traits::CanonicalizeGaussianUnit)
/// and [`CanonicalizeGaussianUnitAssign`](
/// malachite_base::num::arithmetic::traits::CanonicalizeGaussianUnitAssign), traits for bringing a
/// number into canonical Gaussian-unit form.
pub mod canonicalize_gaussian_unit;
/// Implementations of
/// [`CanonicalizeUnit`](malachite_base::num::arithmetic::traits::CanonicalizeUnit) and
/// [`CanonicalizeUnitAssign`](malachite_base::num::arithmetic::traits::CanonicalizeUnitAssign),
/// traits for bringing a number into canonical unit form.
pub mod canonicalize_unit;
/// The principal cube root of a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat), with
/// each part rounded only once.
pub mod cbrt;
/// The principal cube root of a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), computed without
/// rounding it first.
pub mod cbrt_gaussian_rational;
/// Implementations of [`Conjugate`](malachite_base::num::arithmetic::traits::Conjugate) and
/// [`ConjugateAssign`](malachite_base::num::arithmetic::traits::ConjugateAssign), traits for
/// computing the complex conjugate of a number: the sign of the imaginary part is flipped.
pub mod conjugate;
/// Division of [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat)s, with each part rounded
/// once.
pub mod div;
/// Division of [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat)s by
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational)s, with each part rounded
/// once. The Gaussian rationals are not rounded first.
pub mod div_gaussian_rational;
/// Implementations of [`DivI`](malachite_base::num::arithmetic::traits::DivI) and
/// [`DivIAssign`](malachite_base::num::arithmetic::traits::DivIAssign), traits for dividing a
/// number by $i$: a clockwise quarter turn.
pub mod div_i;
/// Dot products of slices of [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat)s, with
/// each part rounded only once.
pub mod dot;
/// Functions for splitting a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat) into a
/// Gaussian integer and a remainder.
pub mod fractional_part;
/// Division of [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational)s by
/// [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat)s, with each part rounded once. The
/// Gaussian rationals are not rounded first.
pub mod gaussian_rational_div;
/// Raising a [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational) to the power of
/// a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat), without rounding the base first.
pub mod gaussian_rational_pow;
/// Raising a [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational) to the power of
/// another one, with the result as a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat).
pub mod gaussian_rational_pow_gaussian_rational;
/// An implementation of [`IsPowerOf2`](malachite_base::num::arithmetic::traits::IsPowerOf2), a
/// trait for determining whether a number is an integer power of 2.
pub mod is_power_of_2;
/// An implementation of [`IsUnit`](malachite_base::num::arithmetic::traits::IsUnit), a trait for
/// determining whether a number is a unit of its ring.
pub mod is_unit;
/// Multiplication of [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat)s, exact or with
/// each part rounded once.
pub mod mul;
/// Implementations of [`MulAddMul`](malachite_base::num::arithmetic::traits::MulAddMul) and
/// [`MulAddMulAssign`](malachite_base::num::arithmetic::traits::MulAddMulAssign), traits for adding
/// the products of two pairs of numbers, and related functions.
pub mod mul_add_mul;
/// Functions for adding the products of two pairs of numbers, where the last factor is a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational).
pub mod mul_add_mul_gaussian_rational;
/// Multiplication of [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat)s and
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational)s, with each part rounded
/// once. The Gaussian rationals are not rounded first.
pub mod mul_gaussian_rational;
/// Implementations of [`MulI`](malachite_base::num::arithmetic::traits::MulI) and
/// [`MulIAssign`](malachite_base::num::arithmetic::traits::MulIAssign), traits for multiplying a
/// number by $i$: a counterclockwise quarter turn.
pub mod mul_i;
/// Implementations of [`MulIPow`](malachite_base::num::arithmetic::traits::MulIPow) and
/// [`MulIPowAssign`](malachite_base::num::arithmetic::traits::MulIPowAssign), traits for
/// multiplying a number by a power of $i$: a multiple of a quarter turn.
pub mod mul_i_pow;
/// Implementations of [`MulSubMul`](malachite_base::num::arithmetic::traits::MulSubMul) and
/// [`MulSubMulAssign`](malachite_base::num::arithmetic::traits::MulSubMulAssign), traits for
/// subtracting the product of two numbers from the product of two other numbers, and related
/// functions.
pub mod mul_sub_mul;
/// Functions for subtracting the product of two numbers from the product of two other numbers,
/// where the last factor is a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational).
pub mod mul_sub_mul_gaussian_rational;
/// Implementations of [`Neg`](core::ops::Neg) and
/// [`NegAssign`](malachite_base::num::arithmetic::traits::NegAssign), for negating a
/// [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat).
pub mod neg;
/// Raising a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat) to the power of another
/// one, with each part rounded only once.
pub mod pow;
/// Raising a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat) to the power of a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), without rounding the
/// exponent first.
pub mod pow_gaussian_rational;
/// Raising a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat) to the power of an
/// [`Integer`](malachite_nz::integer::Integer), with each part rounded only once.
pub mod pow_integer;
/// Raising a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat) to the power of an
/// [`i64`], with each part rounded only once.
pub mod pow_s;
/// Raising a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat) to the power of a [`u64`],
/// exactly or with each part rounded only once.
pub mod pow_u;
/// Implementations of [`PowerOf2`](malachite_base::num::arithmetic::traits::PowerOf2), a trait for
/// computing a power of 2.
pub mod power_of_2;
/// The product of any number of [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat)s, with
/// each part rounded only once.
pub mod product;
/// Implementations of
/// [`ProjectToRiemannSphere`](malachite_base::num::arithmetic::traits::ProjectToRiemannSphere), a
/// trait for projecting a complex number onto the Riemann sphere, and its [in-place
/// version](malachite_base::num::arithmetic::traits::ProjectToRiemannSphereAssign).
pub mod project_to_riemann_sphere;
/// The reciprocal of a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat), with each part
/// rounded once.
pub mod reciprocal;
/// The reciprocal of the square root of a
/// [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat), with each part rounded only once.
pub mod reciprocal_sqrt;
/// The reciprocal of the square root of a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), computed without
/// rounding it first.
pub mod reciprocal_sqrt_gaussian_rational;
/// The principal $n$th root of a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat), where
/// $n$ is an [`i64`], with each part rounded only once.
pub mod root_s;
/// The principal $n$th root of a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), where $n$ is an [`i64`],
/// computed without rounding the number first.
pub mod root_s_gaussian_rational;
/// The principal $n$th root of a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat), where
/// $n$ is a [`u64`], with each part rounded only once.
pub mod root_u;
/// The principal $n$th root of a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), where $n$ is a [`u64`],
/// computed without rounding the number first.
pub mod root_u_gaussian_rational;
/// Functions for rounding the parts of a
/// [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat) to integers.
pub mod round_to_integer;
/// Left-shifting a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat) (multiplying it by a
/// power of 2). A negative shift amount shifts in the opposite direction.
///
/// # shl
/// ```
/// use core::str::FromStr;
/// use malachite_float::ComplexBigExponentFloat;
///
/// let x = ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap();
/// assert_eq!((&x << 2u8).to_string(), "6.0-8.0i");
/// assert_eq!((&x << -2i64).to_string(), "0.38-0.50i");
/// assert_eq!((x << 0u32).to_string(), "1.5-2.0i");
/// let x = ComplexBigExponentFloat::from_str("Infinity+NaN*i").unwrap();
/// assert_eq!((x << 2u32).to_string(), "Infinity+NaN*i");
/// ```
///
/// # shl_assign
/// ```
/// use core::str::FromStr;
/// use malachite_float::ComplexBigExponentFloat;
///
/// let mut x = ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap();
/// x <<= 2u8;
/// assert_eq!(x.to_string(), "6.0-8.0i");
/// x <<= -4i64;
/// assert_eq!(x.to_string(), "0.38-0.50i");
/// ```
pub mod shl;
/// Right-shifting a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat) (dividing it by a
/// power of 2). A negative shift amount shifts in the opposite direction.
///
/// # shr
/// ```
/// use core::str::FromStr;
/// use malachite_float::ComplexBigExponentFloat;
///
/// let x = ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap();
/// assert_eq!((&x >> 2u8).to_string(), "0.38-0.50i");
/// assert_eq!((&x >> -2i64).to_string(), "6.0-8.0i");
/// assert_eq!((x >> 0u32).to_string(), "1.5-2.0i");
/// let x = ComplexBigExponentFloat::from_str("Infinity+NaN*i").unwrap();
/// assert_eq!((x >> 2u32).to_string(), "Infinity+NaN*i");
/// ```
///
/// # shr_assign
/// ```
/// use core::str::FromStr;
/// use malachite_float::ComplexBigExponentFloat;
///
/// let mut x = ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap();
/// x >>= 2u8;
/// assert_eq!(x.to_string(), "0.38-0.50i");
/// x >>= -4i64;
/// assert_eq!(x.to_string(), "6.0-8.0i");
/// ```
pub mod shr;
pub(crate) mod sparse;
/// The square root of a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat), with each part
/// rounded only once.
pub mod sqrt;
/// The square root of a [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational),
/// computed without rounding it first.
pub mod sqrt_gaussian_rational;
/// Squaring of [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat)s, exact or with each
/// part rounded once.
pub mod square;
/// Subtraction of [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat)s, exact or with each
/// part rounded separately.
pub mod sub;
/// Subtraction of [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat)s and
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational)s, with each part rounded
/// separately. The Gaussian rationals are not rounded first, so each part is rounded only once.
pub mod sub_gaussian_rational;
/// Implementations of [`SubMul`](malachite_base::num::arithmetic::traits::SubMul) and
/// [`SubMulAssign`](malachite_base::num::arithmetic::traits::SubMulAssign), traits for subtracting
/// the product of two numbers from a number, and related functions.
pub mod sub_mul;
/// Functions for subtracting the product of two numbers from a number, where the last factor is a
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational).
pub mod sub_mul_gaussian_rational;
/// Sums of [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat)s, with each part rounded
/// only once.
pub mod sum;
