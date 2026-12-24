// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

#[cfg(doc)]
use crate::Rational;
use core::ops::Deref;
use malachite_base::named::Named;
use malachite_base::num::arithmetic::traits::DivExactAssign;
use malachite_base::num::basic::traits::{I, NegativeI, NegativeOne, One, OneHalf, Two, Zero};
use malachite_base::num::number_theory::traits::GcdAssign;
use malachite_nz::gaussian_integer::GaussianInteger;
use malachite_nz::integer::Integer;
use malachite_nz::natural::Natural;

/// Traits for arithmetic.
pub mod arithmetic;
/// Comparison of [`ComparableGaussianRational`]s, [`ComparableGaussianRationalRef`]s,
/// [`PolarComparableGaussianRational`]s, and [`PolarComparableGaussianRationalRef`]s.
pub mod comparison;
/// Functions for converting a [`GaussianRational`] to and from other types and strings.
pub mod conversion;
/// Iterators that generate [`GaussianRational`]s without repetition.
pub mod exhaustive;
/// Traits for logic and bit manipulation.
pub mod logic;
#[cfg(feature = "random")]
/// Iterators that generate [`GaussianRational`]s randomly.
pub mod random;

/// A Gaussian rational: a complex number whose real and imaginary parts are both rational.
///
/// It is stored as a [`GaussianInteger`] numerator over a positive [`Natural`] denominator, $(u +
/// vi)/w$, with $\gcd(u, v, w) = 1$, so that every Gaussian rational has exactly one
/// representation. The real and imaginary parts share the denominator, which makes products and
/// quotients cheaper than with two independent [`Rational`]s; [`real`](Self::real) and
/// [`imaginary`](Self::imaginary) give the parts as [`Rational`]s.
#[derive(Eq, Hash, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "SerdeGaussianRational", into = "SerdeGaussianRational")
)]
pub struct GaussianRational {
    pub(crate) numerator: GaussianInteger,
    pub(crate) denominator: Natural,
}

// A `GaussianRational` is serialized through this struct rather than deriving directly, so that
// deserializing checks the invariants that `is_valid` describes.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub(crate) struct SerdeGaussianRational {
    pub(crate) numerator: GaussianInteger,
    pub(crate) denominator: Natural,
}

/// The constant 0.
impl Zero for GaussianRational {
    const ZERO: Self = Self {
        numerator: GaussianInteger::ZERO,
        denominator: Natural::ONE,
    };
}

/// The constant 1.
impl One for GaussianRational {
    const ONE: Self = Self {
        numerator: GaussianInteger::ONE,
        denominator: Natural::ONE,
    };
}

/// The constant 2.
impl Two for GaussianRational {
    const TWO: Self = Self {
        numerator: GaussianInteger::TWO,
        denominator: Natural::ONE,
    };
}

/// The constant 1/2.
impl OneHalf for GaussianRational {
    const ONE_HALF: Self = Self {
        numerator: GaussianInteger::ONE,
        denominator: Natural::TWO,
    };
}

/// The constant -1.
impl NegativeOne for GaussianRational {
    const NEGATIVE_ONE: Self = Self {
        numerator: GaussianInteger::NEGATIVE_ONE,
        denominator: Natural::ONE,
    };
}

/// The constant $i$.
impl I for GaussianRational {
    const I: Self = Self {
        numerator: GaussianInteger::I,
        denominator: Natural::ONE,
    };
}

/// The constant $-i$.
impl NegativeI for GaussianRational {
    const NEGATIVE_I: Self = Self {
        numerator: GaussianInteger::NEGATIVE_I,
        denominator: Natural::ONE,
    };
}

impl Default for GaussianRational {
    /// The default value of a [`GaussianRational`], 0.
    ///
    /// # Worst-case complexity
    /// Constant time and additional memory.
    #[inline]
    fn default() -> Self {
        Self::ZERO
    }
}

// Divides `numerator` and `denominator` by the factor they all share, given a divisor `g` of
// `denominator` that the factor must divide. The GCD chain stops as soon as the factor is 1, which
// for most pairs is after the real part. A zero numerator reduces to 0/1.
//
// This is the reduction of `_fmpq_poly_canonicalise` from `fmpq_poly/canonicalise.c`, FLINT 3.6.0,
// applied to the two parts of a Gaussian integer.
pub(crate) fn reduce_with(
    mut numerator: GaussianInteger,
    mut denominator: Natural,
    mut g: Natural,
) -> GaussianRational {
    if numerator == 0u32 {
        return GaussianRational::ZERO;
    }
    if g == 1u32 {
        return GaussianRational {
            numerator,
            denominator,
        };
    }
    g.gcd_assign(numerator.real.unsigned_abs_ref());
    if g == 1u32 {
        return GaussianRational {
            numerator,
            denominator,
        };
    }
    g.gcd_assign(numerator.imaginary.unsigned_abs_ref());
    if g != 1u32 {
        let gi = Integer::from(&g);
        numerator.real.div_exact_assign(&gi);
        numerator.imaginary.div_exact_assign(&gi);
        denominator.div_exact_assign(&g);
    }
    GaussianRational {
        numerator,
        denominator,
    }
}

// Reduces a numerator and a positive denominator to the one pair that stands for their quotient.
#[inline]
pub(crate) fn reduce(numerator: GaussianInteger, denominator: Natural) -> GaussianRational {
    let g = denominator.clone();
    reduce_with(numerator, denominator, g)
}

// Divides `numerator` and a positive `denominator` by the largest power of 2 that divides all
// three, for a pair whose only possible common factors are powers of 2: a power or square of a
// reduced Gaussian rational, or a shifted one. For a power, the common factor divides both `gcd(re,
// im)^e * 2^k` and `w^e`, and `gcd(re, im)` is coprime to `w`; the `2^k` comes from the Gaussian
// prime `1 + i`, the only Gaussian prime above a rational prime that can divide every power of a
// Gaussian integer with coprime parts, since `(1 + i)^2 = 2i`.
pub(crate) fn reduce_twos(
    mut numerator: GaussianInteger,
    mut denominator: Natural,
) -> GaussianRational {
    if numerator == 0u32 {
        return GaussianRational::ZERO;
    }
    let t = [
        numerator.real.trailing_zeros(),
        numerator.imaginary.trailing_zeros(),
        denominator.trailing_zeros(),
    ]
    .into_iter()
    .flatten()
    .min()
    .unwrap();
    if t != 0 {
        numerator.real >>= t;
        numerator.imaginary >>= t;
        denominator >>= t;
    }
    GaussianRational {
        numerator,
        denominator,
    }
}

impl GaussianRational {
    // Returns true iff `self` is valid.
    //
    // To be valid, its numerator must be valid, its denominator must be positive, and no factor may
    // be shared by the denominator and both parts of the numerator. Zero's denominator must be 1.
    // All `GaussianRational`s must be valid.
    #[cfg(feature = "test_build")]
    pub fn is_valid(&self) -> bool {
        if !self.numerator.real.is_valid()
            || !self.numerator.imaginary.is_valid()
            || self.denominator == 0u32
        {
            return false;
        }
        if self.numerator == 0u32 {
            return self.denominator == 1u32;
        }
        use malachite_base::num::number_theory::traits::{CoprimeWith, Gcd};
        (&self.denominator)
            .gcd(self.numerator.real.unsigned_abs_ref())
            .coprime_with(self.numerator.imaginary.unsigned_abs_ref())
    }
}

impl_named!(GaussianRational);

/// `ComparableGaussianRational` is a wrapper around a [`GaussianRational`], taking the
/// [`GaussianRational`] by value.
///
/// The complex numbers have no total order compatible with their arithmetic, so
/// [`GaussianRational`] does not implement [`Ord`]. Sometimes a canonical order is wanted anyway:
/// for sorting a list of Gaussian rationals, or for using them as keys in a
/// [`BTreeMap`](alloc::collections::BTreeMap) or a [`BTreeSet`](alloc::collections::BTreeSet).
/// Wrapping a [`GaussianRational`] in a `ComparableGaussianRational` provides one: values are
/// compared lexicographically, first by real part and then by imaginary part. This order is total,
/// and equality under it agrees with [`GaussianRational`] equality; it just isn't arithmetically
/// meaningful.
///
/// The analogous wrapper for [`GaussianInteger`](malachite_nz::gaussian_integer::GaussianInteger)s
/// is [`ComparableGaussianInteger`](malachite_nz::gaussian_integer::ComparableGaussianInteger).
///
/// `ComparableGaussianRational` owns its value. This is useful in many cases, for example if you
/// want to use [`GaussianRational`]s as keys in a map. In other situations, it is better to use
/// [`ComparableGaussianRationalRef`], which only has a reference to its value.
// Serialized as its inner `GaussianRational`, since the wrapper adds no data of its own.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct ComparableGaussianRational(pub GaussianRational);

/// `ComparableGaussianRationalRef` is a wrapper around a [`GaussianRational`], taking the
/// [`GaussianRational`] by reference.
///
/// See the [`ComparableGaussianRational`] documentation for details.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct ComparableGaussianRationalRef<'a>(pub &'a GaussianRational);

/// `PolarComparableGaussianRational` is a wrapper around a [`GaussianRational`], taking the
/// [`GaussianRational`] by value, that orders Gaussian rationals by absolute value and then by
/// argument.
///
/// Like [`ComparableGaussianRational`], it provides a total order on Gaussian rationals, whose
/// equality agrees with [`GaussianRational`] equality, for sorting and for ordered collections.
/// This order is the polar one: values are compared first by norm (the square of the absolute
/// value), and values with the same norm by argument, taken in $(-\pi, \pi]$. So 0 comes first, and
/// among the values with absolute value 1, $-i$, 1, $i$, and $-1$ are in that order. The arguments
/// are compared exactly, without computing them.
///
/// `PolarComparableGaussianRational` owns its value. In other situations, it is better to use
/// [`PolarComparableGaussianRationalRef`], which only has a reference to its value.
// Serialized as its inner `GaussianRational`, since the wrapper adds no data of its own.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct PolarComparableGaussianRational(pub GaussianRational);

/// `PolarComparableGaussianRationalRef` is a wrapper around a [`GaussianRational`], taking the
/// [`GaussianRational`] by reference, that orders Gaussian rationals by absolute value and then by
/// argument.
///
/// See the [`PolarComparableGaussianRational`] documentation for details.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct PolarComparableGaussianRationalRef<'a>(pub &'a GaussianRational);

impl PolarComparableGaussianRational {
    /// Borrows a [`PolarComparableGaussianRational`] as a [`PolarComparableGaussianRationalRef`].
    ///
    /// # Worst-case complexity
    /// Constant time and additional memory.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::I;
    /// use malachite_q::gaussian_rational::{
    ///     GaussianRational, PolarComparableGaussianRational, PolarComparableGaussianRationalRef,
    /// };
    ///
    /// let x = PolarComparableGaussianRational(GaussianRational::I);
    /// assert_eq!(
    ///     x.as_ref(),
    ///     PolarComparableGaussianRationalRef(&GaussianRational::I)
    /// );
    /// ```
    pub const fn as_ref(&self) -> PolarComparableGaussianRationalRef<'_> {
        PolarComparableGaussianRationalRef(&self.0)
    }
}

impl Deref for PolarComparableGaussianRational {
    type Target = GaussianRational;

    /// Allows a [`PolarComparableGaussianRational`] to dereference to a [`GaussianRational`].
    ///
    /// ```
    /// use malachite_base::num::basic::traits::One;
    /// use malachite_q::gaussian_rational::{GaussianRational, PolarComparableGaussianRational};
    ///
    /// let x = PolarComparableGaussianRational(GaussianRational::ONE);
    /// assert_eq!(*x, GaussianRational::ONE);
    /// ```
    fn deref(&self) -> &GaussianRational {
        &self.0
    }
}

impl Deref for PolarComparableGaussianRationalRef<'_> {
    type Target = GaussianRational;

    /// Allows a [`PolarComparableGaussianRationalRef`] to dereference to a [`GaussianRational`].
    ///
    /// ```
    /// use malachite_base::num::basic::traits::One;
    /// use malachite_q::gaussian_rational::{
    ///     GaussianRational, PolarComparableGaussianRationalRef,
    /// };
    ///
    /// let x = GaussianRational::ONE;
    /// let y = PolarComparableGaussianRationalRef(&x);
    /// assert_eq!(*y, GaussianRational::ONE);
    /// ```
    fn deref(&self) -> &GaussianRational {
        self.0
    }
}

impl ComparableGaussianRational {
    /// Borrows a [`ComparableGaussianRational`] as a [`ComparableGaussianRationalRef`].
    ///
    /// # Worst-case complexity
    /// Constant time and additional memory.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::I;
    /// use malachite_q::gaussian_rational::{
    ///     ComparableGaussianRational, ComparableGaussianRationalRef, GaussianRational,
    /// };
    ///
    /// let x = ComparableGaussianRational(GaussianRational::I);
    /// assert_eq!(
    ///     x.as_ref(),
    ///     ComparableGaussianRationalRef(&GaussianRational::I)
    /// );
    /// ```
    pub const fn as_ref(&self) -> ComparableGaussianRationalRef<'_> {
        ComparableGaussianRationalRef(&self.0)
    }
}

impl Deref for ComparableGaussianRational {
    type Target = GaussianRational;

    /// Allows a [`ComparableGaussianRational`] to dereference to a [`GaussianRational`].
    ///
    /// ```
    /// use malachite_base::num::basic::traits::One;
    /// use malachite_q::gaussian_rational::{ComparableGaussianRational, GaussianRational};
    ///
    /// let x = ComparableGaussianRational(GaussianRational::ONE);
    /// assert_eq!(*x, GaussianRational::ONE);
    /// ```
    fn deref(&self) -> &GaussianRational {
        &self.0
    }
}

impl Deref for ComparableGaussianRationalRef<'_> {
    type Target = GaussianRational;

    /// Allows a [`ComparableGaussianRationalRef`] to dereference to a [`GaussianRational`].
    ///
    /// ```
    /// use malachite_base::num::basic::traits::One;
    /// use malachite_q::gaussian_rational::{ComparableGaussianRationalRef, GaussianRational};
    ///
    /// let x = GaussianRational::ONE;
    /// let y = ComparableGaussianRationalRef(&x);
    /// assert_eq!(*y, GaussianRational::ONE);
    /// ```
    fn deref(&self) -> &GaussianRational {
        self.0
    }
}
