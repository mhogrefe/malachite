// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::Float;
use core::ops::Deref;

/// A complex floating-point number: a complex number whose real and imaginary parts are both
/// [`Float`]s.
///
/// The fields are public, since every combination of real and imaginary parts is a valid
/// `ComplexFloat`. In particular, the parts may have different precisions, and either part may be
/// NaN, infinite, or a zero of either sign.
///
/// This is the counterpart of the `mpc_t` type in [MPC](https://www.multiprecision.org/mpc/). As
/// with [`Float`]s and `mpfr_t`s, one difference is that a part that is NaN, infinite, or zero has
/// no precision.
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
pub struct ComplexFloat {
    /// The real part.
    pub real: Float,
    /// The imaginary part.
    pub imaginary: Float,
}

impl ComplexFloat {
    /// Determines whether a [`ComplexFloat`] is valid: whether its real and imaginary parts are
    /// both valid [`Float`]s.
    ///
    /// This function is only available when the `test_build` feature is enabled.
    #[cfg(feature = "test_build")]
    pub fn is_valid(&self) -> bool {
        self.real.is_valid() && self.imaginary.is_valid()
    }
}

/// `ComparableComplexFloat` is a wrapper around a [`ComplexFloat`], taking the [`ComplexFloat`] by
/// value.
///
/// The parts of unwrapped [`ComplexFloat`]s are compared like [`Float`]s: the two zeros are equal,
/// precision is ignored, and a value with a NaN part is unequal to everything, including itself.
/// When [`ComplexFloat`]s are wrapped in `ComparableComplexFloat`s, their parts are compared like
/// [`ComparableFloat`](crate::ComparableFloat)s instead:
/// - Two values are equal exactly when they are identical: when their real parts are identical and
///   their imaginary parts are identical, including the signs of zeros and the precisions. A NaN
///   part is equal to a NaN part.
/// - The hashing function is compatible with equality.
/// - Ordering is total and lexicographic: values are compared first by real part and then by
///   imaginary part. The complex numbers have no total order that is compatible with their
///   arithmetic, so [`ComplexFloat`] itself has no ordering. This one is intended for sorting and
///   for ordered collections.
///
/// `ComparableComplexFloat` owns its value. This is useful in many cases, for example if you want
/// to use [`ComplexFloat`]s as keys in a hash map. In other situations, it is better to use
/// [`ComparableComplexFloatRef`], which only has a reference to its value.
// Serialized as its inner `ComplexFloat`, since the wrapper adds no data of its own.
#[derive(Clone)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct ComparableComplexFloat(pub ComplexFloat);

/// `ComparableComplexFloatRef` is a wrapper around a [`ComplexFloat`], taking the [`ComplexFloat`]
/// by reference.
///
/// See the [`ComparableComplexFloat`] documentation for details.
#[derive(Clone)]
pub struct ComparableComplexFloatRef<'a>(pub &'a ComplexFloat);

impl ComparableComplexFloat {
    /// Returns a [`ComparableComplexFloatRef`] referring to the wrapped value.
    ///
    /// # Worst-case complexity
    /// Constant time and additional memory.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::I;
    /// use malachite_float::{ComparableComplexFloat, ComparableComplexFloatRef, ComplexFloat};
    ///
    /// let x = ComparableComplexFloat(ComplexFloat::I);
    /// assert_eq!(x.as_ref(), ComparableComplexFloatRef(&ComplexFloat::I));
    /// ```
    pub const fn as_ref(&self) -> ComparableComplexFloatRef<'_> {
        ComparableComplexFloatRef(&self.0)
    }
}

impl Deref for ComparableComplexFloat {
    type Target = ComplexFloat;

    /// Allows a [`ComparableComplexFloat`] to dereference to a [`ComplexFloat`].
    ///
    /// ```
    /// use malachite_base::num::basic::traits::I;
    /// use malachite_float::{ComparableComplexFloat, ComplexFloat};
    ///
    /// let x = ComparableComplexFloat(ComplexFloat::I);
    /// assert_eq!(*x, ComplexFloat::I);
    /// ```
    fn deref(&self) -> &ComplexFloat {
        &self.0
    }
}

impl Deref for ComparableComplexFloatRef<'_> {
    type Target = ComplexFloat;

    /// Allows a [`ComparableComplexFloatRef`] to dereference to a [`ComplexFloat`].
    ///
    /// ```
    /// use malachite_base::num::basic::traits::I;
    /// use malachite_float::{ComparableComplexFloatRef, ComplexFloat};
    ///
    /// let x = ComplexFloat::I;
    /// let y = ComparableComplexFloatRef(&x);
    /// assert_eq!(*y, ComplexFloat::I);
    /// ```
    fn deref(&self) -> &ComplexFloat {
        self.0
    }
}

/// `PolarComparableComplexFloat` is a wrapper around a [`ComplexFloat`], taking the
/// [`ComplexFloat`] by value, that orders values by absolute value and then by argument.
///
/// Like [`ComparableComplexFloat`], it provides an equality, a compatible hash, and a total order,
/// for sorting and for collections. The equality is that of [`ComparableComplexFloat`], and the
/// order is the polar one, described in the documentation of the [`Ord`] implementation. The
/// absolute values and arguments are compared exactly, without computing them.
///
/// `PolarComparableComplexFloat` owns its value. In other situations, it is better to use
/// [`PolarComparableComplexFloatRef`], which only has a reference to its value.
// Serialized as its inner `ComplexFloat`, since the wrapper adds no data of its own.
#[derive(Clone)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct PolarComparableComplexFloat(pub ComplexFloat);

/// `PolarComparableComplexFloatRef` is a wrapper around a [`ComplexFloat`], taking the
/// [`ComplexFloat`] by reference, that orders values by absolute value and then by argument.
///
/// See the [`PolarComparableComplexFloat`] documentation for details.
#[derive(Clone)]
pub struct PolarComparableComplexFloatRef<'a>(pub &'a ComplexFloat);

impl PolarComparableComplexFloat {
    /// Borrows a [`PolarComparableComplexFloat`] as a [`PolarComparableComplexFloatRef`].
    ///
    /// # Worst-case complexity
    /// Constant time and additional memory.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::I;
    /// use malachite_float::{
    ///     ComplexFloat, PolarComparableComplexFloat, PolarComparableComplexFloatRef,
    /// };
    ///
    /// let x = PolarComparableComplexFloat(ComplexFloat::I);
    /// assert_eq!(x.as_ref(), PolarComparableComplexFloatRef(&ComplexFloat::I));
    /// ```
    pub const fn as_ref(&self) -> PolarComparableComplexFloatRef<'_> {
        PolarComparableComplexFloatRef(&self.0)
    }
}

impl Deref for PolarComparableComplexFloat {
    type Target = ComplexFloat;

    /// Allows a [`PolarComparableComplexFloat`] to dereference to a [`ComplexFloat`].
    ///
    /// ```
    /// use malachite_base::num::basic::traits::I;
    /// use malachite_float::{ComplexFloat, PolarComparableComplexFloat};
    ///
    /// let x = PolarComparableComplexFloat(ComplexFloat::I);
    /// assert_eq!(*x, ComplexFloat::I);
    /// ```
    fn deref(&self) -> &ComplexFloat {
        &self.0
    }
}

impl Deref for PolarComparableComplexFloatRef<'_> {
    type Target = ComplexFloat;

    /// Allows a [`PolarComparableComplexFloatRef`] to dereference to a [`ComplexFloat`].
    ///
    /// ```
    /// use malachite_base::num::basic::traits::I;
    /// use malachite_float::{ComplexFloat, PolarComparableComplexFloatRef};
    ///
    /// let x = ComplexFloat::I;
    /// let y = PolarComparableComplexFloatRef(&x);
    /// assert_eq!(*y, ComplexFloat::I);
    /// ```
    fn deref(&self) -> &ComplexFloat {
        self.0
    }
}

/// Traits for arithmetic on [`ComplexFloat`]s.
pub mod arithmetic;
/// Basic constants of [`ComplexFloat`]s.
pub mod basic;
/// Traits for comparing [`ComplexFloat`]s for equality, with each other and with other numeric
/// types, and for hashing and ordering them.
pub mod comparison;
/// Functions for converting [`ComplexFloat`]s to and from other types.
pub mod conversion;
/// Elliptic integrals of [`ComplexFloat`]s and related functions, such as the arithmetic-geometric
/// mean.
pub mod elliptic;
/// Iterators that generate [`ComplexFloat`]s without repetition.
pub mod exhaustive;
/// Functions related to exponentiation of [`ComplexFloat`]s.
pub mod exponential;
/// The gamma function of [`ComplexFloat`]s.
pub mod gamma;
/// Hyperbolic functions of [`ComplexFloat`]s.
pub mod hyperbolic;
#[cfg(feature = "random")]
/// Iterators that generate [`ComplexFloat`]s randomly.
pub mod random;
/// Trigonometric functions of [`ComplexFloat`]s, and functions that give angles.
pub mod trigonometric;
