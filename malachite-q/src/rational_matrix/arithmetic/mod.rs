// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

/// Implementations of [`Add`](core::ops::Add) and [`AddAssign`](core::ops::AddAssign), for adding
/// matrices of the same shape.
pub mod add;
/// Adding a multiple of one matrix to another, by implementations of
/// [`AddMul`](malachite_base::num::arithmetic::traits::AddMul) and
/// [`AddMulAssign`](malachite_base::num::arithmetic::traits::AddMulAssign).
///
/// # add_mul
/// ```
/// use core::str::FromStr;
/// use malachite_base::num::arithmetic::traits::AddMul;
/// use malachite_base::num::basic::traits::{NegativeOne, One, Zero};
/// use malachite_q::Rational;
/// use malachite_q::rational_matrix::RationalMatrix;
///
/// assert_eq!(
///     RationalMatrix::from_str("[]_{0,0}")
///         .unwrap()
///         .add_mul(
///             RationalMatrix::from_str("[]_{0,0}").unwrap(),
///             Rational::from(5)
///         )
///         .to_string(),
///     "[]_{0,0}"
/// );
/// assert_eq!(
///     RationalMatrix::from_str("[1/2, -2, 3]")
///         .unwrap()
///         .add_mul(
///             RationalMatrix::from_str("[4, 1/3, -6]").unwrap(),
///             Rational::ZERO
///         )
///         .to_string(),
///     "[1/2, -2, 3]"
/// );
/// assert_eq!(
///     RationalMatrix::from_str("[1/2, -2, 3]")
///         .unwrap()
///         .add_mul(
///             RationalMatrix::from_str("[4, 1/3, -6]").unwrap(),
///             Rational::ONE
///         )
///         .to_string(),
///     "[9/2, -5/3, -3]"
/// );
/// assert_eq!(
///     RationalMatrix::from_str("[1/2, -2, 3]")
///         .unwrap()
///         .add_mul(
///             RationalMatrix::from_str("[4, 1/3, -6]").unwrap(),
///             Rational::NEGATIVE_ONE
///         )
///         .to_string(),
///     "[-7/2, -7/3, 9]"
/// );
/// assert_eq!(
///     (&RationalMatrix::from_str("[1/2, -2, 3]").unwrap())
///         .add_mul(
///             &RationalMatrix::from_str("[4, 1/3, -6]").unwrap(),
///             &Rational::from_signeds(3, 2)
///         )
///         .to_string(),
///     "[13/2, -3/2, -6]"
/// );
/// ```
///
/// # add_mul_assign
/// ```
/// use core::str::FromStr;
/// use malachite_base::num::arithmetic::traits::AddMulAssign;
/// use malachite_q::Rational;
/// use malachite_q::rational_matrix::RationalMatrix;
///
/// let mut a = RationalMatrix::from_str("[1/2, -2, 3]").unwrap();
/// a.add_mul_assign(
///     RationalMatrix::from_str("[4, 1/3, -6]").unwrap(),
///     Rational::from_signeds(3, 2),
/// );
/// assert_eq!(a.to_string(), "[13/2, -3/2, -6]");
/// ```
pub mod add_mul;
/// Implementations of [`CanonicalPrimitivePart`](
/// malachite_base::num::arithmetic::traits::CanonicalPrimitivePart) and
/// [`ContentAndCanonicalPrimitivePart`](
/// malachite_base::num::arithmetic::traits::ContentAndCanonicalPrimitivePart), which compute the
/// primitive part of a matrix with its first nonzero element, in row-major order, made positive.
pub mod canonical_primitive_part;
/// Implementations of [`Content`](malachite_base::num::arithmetic::traits::Content),
/// [`PrimitivePart`](malachite_base::num::arithmetic::traits::PrimitivePart), and
/// [`ContentAndPrimitivePart`](malachite_base::num::arithmetic::traits::ContentAndPrimitivePart),
/// which split a matrix into a rational scalar and a matrix of coprime integers.
pub mod content;
/// Implementations of [`ContentChained`](malachite_base::num::arithmetic::traits::ContentChained),
/// which computes the GCD of a number and a matrix's elements.
pub mod content_chained;
/// Implementations of [`Mul`](core::ops::Mul) for multiplying an
/// [`IntegerMatrix`](malachite_nz::integer_matrix::IntegerMatrix) by a
/// [`RationalMatrix`](super::RationalMatrix).
pub mod integer_matrix_mul;
/// Implementations of
/// [`KroneckerProduct`](malachite_base::num::arithmetic::traits::KroneckerProduct) and
/// [`KroneckerProductAssign`](malachite_base::num::arithmetic::traits::KroneckerProductAssign), for
/// computing the Kronecker product of two [`RationalMatrix`](super::RationalMatrix)s.
pub mod kronecker_product;
/// Implementations of [`Mul`](core::ops::Mul) and [`MulAssign`](core::ops::MulAssign), for
/// multiplying two [`RationalMatrix`](super::RationalMatrix)s.
pub mod mul;
/// Implementations of [`Mul`](core::ops::Mul) and [`MulAssign`](core::ops::MulAssign), for
/// multiplying a [`RationalMatrix`](super::RationalMatrix) by an
/// [`IntegerMatrix`](malachite_nz::integer_matrix::IntegerMatrix).
pub mod mul_integer_matrix;
/// Implementations of [`Mul`](core::ops::Mul) for multiplying a
/// [`RationalMatrix`](super::RationalMatrix) by a
/// [`RationalVector`](crate::rational_vector::RationalVector) on the right.
pub mod mul_vector;
/// Implementations of [`Neg`](core::ops::Neg) and
/// [`NegAssign`](malachite_base::num::arithmetic::traits::NegAssign), for negating a matrix.
pub mod neg;
/// Implementations of [`Pow`](malachite_base::num::arithmetic::traits::Pow) and
/// [`PowAssign`](malachite_base::num::arithmetic::traits::PowAssign), for raising a square
/// [`RationalMatrix`](super::RationalMatrix) to a power.
pub mod pow;
/// Implementations of [`Div`](core::ops::Div) and [`DivAssign`](core::ops::DivAssign), for
/// dividing a [`RationalMatrix`](super::RationalMatrix) by a scalar.
pub mod scalar_div;
/// Implementations of [`Mul`](core::ops::Mul) and [`MulAssign`](core::ops::MulAssign), for
/// multiplying a [`RationalMatrix`](super::RationalMatrix) by a scalar on either side.
pub mod scalar_mul;
/// Left-shifting a matrix (multiplying it by a power of 2), by implementations of
/// [`Shl`](core::ops::Shl) and [`ShlAssign`](core::ops::ShlAssign).
///
/// # shl
/// ```
/// use core::str::FromStr;
/// use malachite_q::rational_matrix::RationalMatrix;
///
/// assert_eq!(
///     (RationalMatrix::from_str("[]_{0,0}").unwrap() << 10u8).to_string(),
///     "[]_{0,0}"
/// );
/// assert_eq!(
///     (RationalMatrix::from_str("[1/2, -3/4, 3]").unwrap() << 0u16).to_string(),
///     "[1/2, -3/4, 3]"
/// );
/// assert_eq!(
///     (RationalMatrix::from_str("[1/2, -3/4, 3]").unwrap() << 2u32).to_string(),
///     "[2, -3, 12]"
/// );
/// assert_eq!(
///     (&RationalMatrix::from_str("[1/8, 0]").unwrap() << 100u64).to_string(),
///     "[158456325028528675187087900672, 0]"
/// );
///
/// assert_eq!(
///     (RationalMatrix::from_str("[1/2, -3/4, 3]").unwrap() << 2i8).to_string(),
///     "[2, -3, 12]"
/// );
/// assert_eq!(
///     (&RationalMatrix::from_str("[1/2, -3/4, 3]").unwrap() << -2i64).to_string(),
///     "[1/8, -3/16, 3/4]"
/// );
/// ```
///
/// # shl_assign
/// ```
/// use core::str::FromStr;
/// use malachite_q::rational_matrix::RationalMatrix;
///
/// let mut a = RationalMatrix::from_str("[1/2, -3/4, 3]").unwrap();
/// a <<= 2u32;
/// assert_eq!(a.to_string(), "[2, -3, 12]");
///
/// let mut a = RationalMatrix::from_str("[1/2, -3/4, 3]").unwrap();
/// a <<= -2i32;
/// assert_eq!(a.to_string(), "[1/8, -3/16, 3/4]");
/// ```
pub mod shl;
/// Right-shifting a matrix (dividing it by a power of 2), by implementations of
/// [`Shr`](core::ops::Shr) and [`ShrAssign`](core::ops::ShrAssign).
///
/// # shr
/// ```
/// use core::str::FromStr;
/// use malachite_q::rational_matrix::RationalMatrix;
///
/// assert_eq!(
///     (RationalMatrix::from_str("[]_{0,0}").unwrap() >> 10u8).to_string(),
///     "[]_{0,0}"
/// );
/// assert_eq!(
///     (RationalMatrix::from_str("[1/2, -3/4, 3]").unwrap() >> 0u16).to_string(),
///     "[1/2, -3/4, 3]"
/// );
/// assert_eq!(
///     (RationalMatrix::from_str("[1/2, -3/4, 3]").unwrap() >> 2u32).to_string(),
///     "[1/8, -3/16, 3/4]"
/// );
/// assert_eq!(
///     (&RationalMatrix::from_str("[12, 0]").unwrap() >> 100u64).to_string(),
///     "[3/316912650057057350374175801344, 0]"
/// );
///
/// assert_eq!(
///     (RationalMatrix::from_str("[1/2, -3/4, 3]").unwrap() >> 2i8).to_string(),
///     "[1/8, -3/16, 3/4]"
/// );
/// assert_eq!(
///     (&RationalMatrix::from_str("[1/2, -3/4, 3]").unwrap() >> -2i64).to_string(),
///     "[2, -3, 12]"
/// );
/// ```
///
/// # shr_assign
/// ```
/// use core::str::FromStr;
/// use malachite_q::rational_matrix::RationalMatrix;
///
/// let mut a = RationalMatrix::from_str("[1/2, -3/4, 3]").unwrap();
/// a >>= 2u32;
/// assert_eq!(a.to_string(), "[1/8, -3/16, 3/4]");
///
/// let mut a = RationalMatrix::from_str("[1/2, -3/4, 3]").unwrap();
/// a >>= -2i32;
/// assert_eq!(a.to_string(), "[2, -3, 12]");
/// ```
pub mod shr;
/// Implementations of [`Square`](malachite_base::num::arithmetic::traits::Square) and
/// [`SquareAssign`](malachite_base::num::arithmetic::traits::SquareAssign), for squaring a square
/// [`RationalMatrix`](super::RationalMatrix).
pub mod square;
/// Implementations of [`Sub`](core::ops::Sub) and [`SubAssign`](core::ops::SubAssign), for
/// subtracting matrices of the same shape.
pub mod sub;
/// Subtracting a multiple of one matrix from another, by implementations of
/// [`SubMul`](malachite_base::num::arithmetic::traits::SubMul) and
/// [`SubMulAssign`](malachite_base::num::arithmetic::traits::SubMulAssign).
///
/// # sub_mul
/// ```
/// use core::str::FromStr;
/// use malachite_base::num::arithmetic::traits::SubMul;
/// use malachite_base::num::basic::traits::{NegativeOne, One, Zero};
/// use malachite_q::Rational;
/// use malachite_q::rational_matrix::RationalMatrix;
///
/// assert_eq!(
///     RationalMatrix::from_str("[]_{0,0}")
///         .unwrap()
///         .sub_mul(
///             RationalMatrix::from_str("[]_{0,0}").unwrap(),
///             Rational::from(5)
///         )
///         .to_string(),
///     "[]_{0,0}"
/// );
/// assert_eq!(
///     RationalMatrix::from_str("[1/2, -2, 3]")
///         .unwrap()
///         .sub_mul(
///             RationalMatrix::from_str("[4, 1/3, -6]").unwrap(),
///             Rational::ZERO
///         )
///         .to_string(),
///     "[1/2, -2, 3]"
/// );
/// assert_eq!(
///     RationalMatrix::from_str("[1/2, -2, 3]")
///         .unwrap()
///         .sub_mul(
///             RationalMatrix::from_str("[4, 1/3, -6]").unwrap(),
///             Rational::ONE
///         )
///         .to_string(),
///     "[-7/2, -7/3, 9]"
/// );
/// assert_eq!(
///     RationalMatrix::from_str("[1/2, -2, 3]")
///         .unwrap()
///         .sub_mul(
///             RationalMatrix::from_str("[4, 1/3, -6]").unwrap(),
///             Rational::NEGATIVE_ONE
///         )
///         .to_string(),
///     "[9/2, -5/3, -3]"
/// );
/// assert_eq!(
///     (&RationalMatrix::from_str("[1/2, -2, 3]").unwrap())
///         .sub_mul(
///             &RationalMatrix::from_str("[4, 1/3, -6]").unwrap(),
///             &Rational::from_signeds(3, 2)
///         )
///         .to_string(),
///     "[-11/2, -5/2, 12]"
/// );
/// ```
///
/// # sub_mul_assign
/// ```
/// use core::str::FromStr;
/// use malachite_base::num::arithmetic::traits::SubMulAssign;
/// use malachite_q::Rational;
/// use malachite_q::rational_matrix::RationalMatrix;
///
/// let mut a = RationalMatrix::from_str("[1/2, -2, 3]").unwrap();
/// a.sub_mul_assign(
///     RationalMatrix::from_str("[4, 1/3, -6]").unwrap(),
///     Rational::from_signeds(3, 2),
/// );
/// assert_eq!(a.to_string(), "[-11/2, -5/2, 12]");
/// ```
pub mod sub_mul;
/// Implementations of [`Mul`](core::ops::Mul) for multiplying a
/// [`RationalVector`](crate::rational_vector::RationalVector) by a
/// [`RationalMatrix`](super::RationalMatrix) on the right.
pub mod vector_mul;
