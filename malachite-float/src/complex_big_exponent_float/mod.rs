// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::BigExponentFloat;
use core::ops::Deref;

/// A complex floating-point number with arbitrarily large exponents: a complex number whose real
/// and imaginary parts are both [`BigExponentFloat`]s.
///
/// The fields are public, since every combination of real and imaginary parts is a valid
/// `ComplexBigExponentFloat`. In particular, either part may be NaN or infinite. The differences
/// from a [`ComplexFloat`](crate::ComplexFloat) are those between a [`BigExponentFloat`] and a
/// [`Float`](crate::Float): the exponents are unbounded, the parts have no stored precision, and
/// there is no negative zero.
///
/// This is the counterpart of FLINT's `acf_t`.
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
pub struct ComplexBigExponentFloat {
    /// The real part.
    pub real: BigExponentFloat,
    /// The imaginary part.
    pub imaginary: BigExponentFloat,
}

impl ComplexBigExponentFloat {
    /// Determines whether a [`ComplexBigExponentFloat`] is valid: whether its real and imaginary
    /// parts are both valid [`BigExponentFloat`]s.
    ///
    /// This function is only available when the `test_build` feature is enabled.
    #[cfg(feature = "test_build")]
    pub fn is_valid(&self) -> bool {
        self.real.is_valid() && self.imaginary.is_valid()
    }
}

/// `ComparableComplexBigExponentFloat` is a wrapper around a [`ComplexBigExponentFloat`], taking
/// the [`ComplexBigExponentFloat`] by value.
///
/// A NaN part makes an unwrapped [`ComplexBigExponentFloat`] unequal to everything, including
/// itself. When [`ComplexBigExponentFloat`]s are wrapped in `ComparableComplexBigExponentFloat`s,
/// their parts are compared like
/// [`ComparableBigExponentFloat`](crate::big_exponent_float::ComparableBigExponentFloat)s instead:
/// - Two values are equal exactly when they are identical. A NaN part is equal to a NaN part.
/// - The hashing function is compatible with equality.
/// - Ordering is total and lexicographic: values are compared first by real part and then by
///   imaginary part. The complex numbers have no total order that is compatible with their
///   arithmetic, so [`ComplexBigExponentFloat`] itself has no ordering. This one is intended for
///   sorting and for ordered collections.
///
/// `ComparableComplexBigExponentFloat` owns its value. This is useful in many cases, for example if
/// you want to use [`ComplexBigExponentFloat`]s as keys in a hash map. In other situations, it is
/// better to use [`ComparableComplexBigExponentFloatRef`], which only has a reference to its value.
#[derive(Clone)]
pub struct ComparableComplexBigExponentFloat(pub ComplexBigExponentFloat);

/// `ComparableComplexBigExponentFloatRef` is a wrapper around a [`ComplexBigExponentFloat`], taking
/// the [`ComplexBigExponentFloat`] by reference.
///
/// See the [`ComparableComplexBigExponentFloat`] documentation for details.
#[derive(Clone)]
pub struct ComparableComplexBigExponentFloatRef<'a>(pub &'a ComplexBigExponentFloat);

impl ComparableComplexBigExponentFloat {
    /// Returns a [`ComparableComplexBigExponentFloatRef`] referring to the wrapped value.
    ///
    /// # Worst-case complexity
    /// Constant time and additional memory.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::I;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_float::complex_big_exponent_float::{
    ///     ComparableComplexBigExponentFloat, ComparableComplexBigExponentFloatRef,
    /// };
    ///
    /// let x = ComparableComplexBigExponentFloat(ComplexBigExponentFloat::I);
    /// assert_eq!(
    ///     x.as_ref(),
    ///     ComparableComplexBigExponentFloatRef(&ComplexBigExponentFloat::I)
    /// );
    /// ```
    pub const fn as_ref(&self) -> ComparableComplexBigExponentFloatRef<'_> {
        ComparableComplexBigExponentFloatRef(&self.0)
    }
}

impl Deref for ComparableComplexBigExponentFloat {
    type Target = ComplexBigExponentFloat;

    /// Allows a [`ComparableComplexBigExponentFloat`] to dereference to a
    /// [`ComplexBigExponentFloat`].
    ///
    /// ```
    /// use malachite_base::num::basic::traits::I;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloat;
    ///
    /// let x = ComparableComplexBigExponentFloat(ComplexBigExponentFloat::I);
    /// assert_eq!(*x, ComplexBigExponentFloat::I);
    /// ```
    fn deref(&self) -> &ComplexBigExponentFloat {
        &self.0
    }
}

impl Deref for ComparableComplexBigExponentFloatRef<'_> {
    type Target = ComplexBigExponentFloat;

    /// Allows a [`ComparableComplexBigExponentFloatRef`] to dereference to a
    /// [`ComplexBigExponentFloat`].
    ///
    /// ```
    /// use malachite_base::num::basic::traits::I;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
    ///
    /// let x = ComplexBigExponentFloat::I;
    /// let y = ComparableComplexBigExponentFloatRef(&x);
    /// assert_eq!(*y, ComplexBigExponentFloat::I);
    /// ```
    fn deref(&self) -> &ComplexBigExponentFloat {
        self.0
    }
}

/// `PolarComparableComplexBigExponentFloat` is a wrapper around a [`ComplexBigExponentFloat`],
/// taking the [`ComplexBigExponentFloat`] by value, that orders values by absolute value and then
/// by argument.
///
/// Like [`ComparableComplexBigExponentFloat`], it provides an equality, a compatible hash, and a
/// total order, for sorting and for collections. The equality is that of
/// [`ComparableComplexBigExponentFloat`], and the order is the polar one, described in the
/// documentation of the [`Ord`] implementation. The absolute values and arguments are compared
/// exactly, without computing them.
///
/// `PolarComparableComplexBigExponentFloat` owns its value. In other situations, it is better to
/// use [`PolarComparableComplexBigExponentFloatRef`], which only has a reference to its value.
#[derive(Clone)]
pub struct PolarComparableComplexBigExponentFloat(pub ComplexBigExponentFloat);

/// `PolarComparableComplexBigExponentFloatRef` is a wrapper around a [`ComplexBigExponentFloat`],
/// taking the [`ComplexBigExponentFloat`] by reference, that orders values by absolute value and
/// then by argument.
///
/// See the [`PolarComparableComplexBigExponentFloat`] documentation for details.
#[derive(Clone)]
pub struct PolarComparableComplexBigExponentFloatRef<'a>(pub &'a ComplexBigExponentFloat);

impl PolarComparableComplexBigExponentFloat {
    /// Borrows a [`PolarComparableComplexBigExponentFloat`] as a
    /// [`PolarComparableComplexBigExponentFloatRef`].
    ///
    /// # Worst-case complexity
    /// Constant time and additional memory.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::I;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_float::complex_big_exponent_float::{
    ///     PolarComparableComplexBigExponentFloat, PolarComparableComplexBigExponentFloatRef,
    /// };
    ///
    /// let x = PolarComparableComplexBigExponentFloat(ComplexBigExponentFloat::I);
    /// assert_eq!(
    ///     x.as_ref(),
    ///     PolarComparableComplexBigExponentFloatRef(&ComplexBigExponentFloat::I)
    /// );
    /// ```
    pub const fn as_ref(&self) -> PolarComparableComplexBigExponentFloatRef<'_> {
        PolarComparableComplexBigExponentFloatRef(&self.0)
    }
}

impl Deref for PolarComparableComplexBigExponentFloat {
    type Target = ComplexBigExponentFloat;

    /// Allows a [`PolarComparableComplexBigExponentFloat`] to dereference to a
    /// [`ComplexBigExponentFloat`].
    ///
    /// ```
    /// use malachite_base::num::basic::traits::I;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_float::complex_big_exponent_float::PolarComparableComplexBigExponentFloat;
    ///
    /// let x = PolarComparableComplexBigExponentFloat(ComplexBigExponentFloat::I);
    /// assert_eq!(*x, ComplexBigExponentFloat::I);
    /// ```
    fn deref(&self) -> &ComplexBigExponentFloat {
        &self.0
    }
}

impl Deref for PolarComparableComplexBigExponentFloatRef<'_> {
    type Target = ComplexBigExponentFloat;

    /// Allows a [`PolarComparableComplexBigExponentFloatRef`] to dereference to a
    /// [`ComplexBigExponentFloat`].
    ///
    /// ```
    /// use malachite_base::num::basic::traits::I;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_float::complex_big_exponent_float::PolarComparableComplexBigExponentFloatRef;
    ///
    /// let x = ComplexBigExponentFloat::I;
    /// let y = PolarComparableComplexBigExponentFloatRef(&x);
    /// assert_eq!(*y, ComplexBigExponentFloat::I);
    /// ```
    fn deref(&self) -> &ComplexBigExponentFloat {
        self.0
    }
}

/// Traits for arithmetic on [`ComplexBigExponentFloat`]s.
pub mod arithmetic;
/// Basic constants of [`ComplexBigExponentFloat`]s.
pub mod basic;
pub(crate) mod bracket;
/// Traits for comparing [`ComplexBigExponentFloat`]s for equality, with each other and with other
/// numeric types, and for hashing and ordering them.
pub mod comparison;
/// Functions for converting [`ComplexBigExponentFloat`]s to and from other types.
pub mod conversion;
/// Elliptic integrals of [`ComplexBigExponentFloat`]s and related functions, such as the
/// arithmetic-geometric mean.
pub mod elliptic;
/// Iterators that generate [`ComplexBigExponentFloat`]s without repetition.
pub mod exhaustive;
/// Functions related to exponentiation of [`ComplexBigExponentFloat`]s.
pub mod exponential;
/// The gamma function of [`ComplexBigExponentFloat`]s.
pub mod gamma;
/// Hyperbolic functions of [`ComplexBigExponentFloat`]s.
pub mod hyperbolic;
#[cfg(feature = "random")]
/// Iterators that generate [`ComplexBigExponentFloat`]s randomly.
pub mod random;
pub(crate) mod rounding;
/// Trigonometric functions of [`ComplexBigExponentFloat`]s, and functions that give angles.
pub mod trigonometric;
