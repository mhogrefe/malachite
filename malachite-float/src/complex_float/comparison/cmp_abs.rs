// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::{
    BigExponentFloat, ComparableComplexFloat, ComparableComplexFloatRef, ComplexFloat, Float,
};
use core::cmp::Ordering::{self, *};
use malachite_base::num::comparison::traits::{OrdAbs, PartialOrdAbs};
use malachite_nz::natural::Natural;

// A part of a complex number of a floating-point type.
pub(crate) trait ComplexPart: PartialOrd + PartialOrdAbs {
    fn part_is_nan(&self) -> bool;

    fn part_is_infinite(&self) -> bool;

    fn part_is_zero(&self) -> bool;

    // Whether the sign is negative, including that of a zero. False for NaN.
    fn part_is_negative(&self) -> bool;

    fn part_to_big_exponent_float(&self) -> BigExponentFloat;
}

impl ComplexPart for Float {
    #[inline]
    fn part_is_nan(&self) -> bool {
        self.is_nan()
    }

    #[inline]
    fn part_is_infinite(&self) -> bool {
        self.is_infinite()
    }

    #[inline]
    fn part_is_zero(&self) -> bool {
        *self == 0u32
    }

    #[inline]
    fn part_is_negative(&self) -> bool {
        !self.is_nan() && self.is_sign_negative()
    }

    #[inline]
    fn part_to_big_exponent_float(&self) -> BigExponentFloat {
        BigExponentFloat::from(self)
    }
}

impl ComplexPart for BigExponentFloat {
    #[inline]
    fn part_is_nan(&self) -> bool {
        self.is_nan()
    }

    #[inline]
    fn part_is_infinite(&self) -> bool {
        self.is_infinite()
    }

    #[inline]
    fn part_is_zero(&self) -> bool {
        *self == 0u32
    }

    #[inline]
    fn part_is_negative(&self) -> bool {
        self.is_sign_negative()
    }

    #[inline]
    fn part_to_big_exponent_float(&self) -> BigExponentFloat {
        self.clone()
    }
}

// Whether |a + bi| is infinite: whether either part is, even if the other is NaN.
pub(crate) fn abs_is_infinite<T: ComplexPart>(a: &T, b: &T) -> bool {
    a.part_is_infinite() || b.part_is_infinite()
}

// Whether |a + bi| is NaN: whether a part is NaN and the other is not infinite.
pub(crate) fn abs_is_nan<T: ComplexPart>(a: &T, b: &T) -> bool {
    (a.part_is_nan() || b.part_is_nan()) && !abs_is_infinite(a, b)
}

// If two comparisons of parts pull in the same direction, or one is a tie, they decide the
// comparison of the sums of squares.
fn combine(x: Ordering, y: Ordering) -> Option<Ordering> {
    if x == y || y == Equal {
        Some(x)
    } else if x == Equal {
        Some(y)
    } else {
        None
    }
}

// Compares |a + bi| with |c + di|.
pub(crate) fn partial_cmp_abs_parts<T: ComplexPart>(
    a: &T,
    b: &T,
    c: &T,
    d: &T,
) -> Option<Ordering> {
    if abs_is_nan(a, b) || abs_is_nan(c, d) {
        return None;
    }
    let x_infinite = abs_is_infinite(a, b);
    let y_infinite = abs_is_infinite(c, d);
    if x_infinite || y_infinite {
        return Some(x_infinite.cmp(&y_infinite));
    }
    combine(a.partial_cmp_abs(c)?, b.partial_cmp_abs(d)?)
        .or_else(|| combine(a.partial_cmp_abs(d)?, b.partial_cmp_abs(c)?))
        .or_else(|| {
            // The sign of a^2 + b^2 - c^2 - d^2. The dot product is correctly rounded, so one bit
            // is enough, and its cost does not depend on the exponents. The exact squares could
            // need a huge amount of memory.
            let [a, b, c, d] = [a, b, c, d].map(T::part_to_big_exponent_float);
            let minus_c = -&c;
            let minus_d = -&d;
            let xs = [a, b, c, d];
            let [a, b, _, _] = xs.clone();
            BigExponentFloat::dot_prec(&xs, &[a, b, minus_c, minus_d], 1)
                .0
                .partial_cmp(&0u32)
        })
}

// Compares |a + bi| with |(u + vi) / w|, where w is positive, by comparing |aw + bwi| with |u +
// vi|.
pub(crate) fn partial_cmp_abs_rational_parts(
    a: &BigExponentFloat,
    b: &BigExponentFloat,
    u: &BigExponentFloat,
    v: &BigExponentFloat,
    w: &Natural,
) -> Option<Ordering> {
    let w = BigExponentFloat::from(w);
    let w_prec = w.get_prec().unwrap();
    // The products are exact.
    let scale = |x: &BigExponentFloat| x.mul_prec_ref_ref(&w, x.get_prec().unwrap_or(1) + w_prec).0;
    partial_cmp_abs_parts(&scale(a), &scale(b), u, v)
}

impl PartialOrdAbs for ComplexFloat {
    /// Compares the absolute values of two [`ComplexFloat`]s.
    ///
    /// The absolute value of a complex number is its distance from the origin. A complex value with
    /// an infinite part is infinite, even if its other part is NaN, and all infinities have the
    /// same absolute value. Otherwise, a value with a NaN part is not comparable to anything.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self` and `other`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::comparison::traits::PartialOrdAbs;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// // |3.0+4.0i| = 5
    /// let x = ComplexFloat::from_str("3.0+4.0i").unwrap();
    /// let y = ComplexFloat::from_str("4.0-3.0i").unwrap();
    /// let z = ComplexFloat::from_str("4.0-4.0i").unwrap();
    /// assert_eq!(x.partial_cmp_abs(&y), Some(Equal));
    /// assert!(x.lt_abs(&z));
    /// ```
    #[inline]
    fn partial_cmp_abs(&self, other: &Self) -> Option<Ordering> {
        partial_cmp_abs_parts(&self.real, &self.imaginary, &other.real, &other.imaginary)
    }
}

impl OrdAbs for ComparableComplexFloatRef<'_> {
    /// Compares the absolute values of two [`ComparableComplexFloatRef`]s.
    ///
    /// This is a total preorder, unlike the comparison of the absolute values of [`ComplexFloat`]s:
    /// values whose absolute value is NaN are equal to each other in absolute value, and less than
    /// all others. (A value is not NaN in absolute value if it has an infinite part.) Precisions
    /// are ignored.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self` and `other`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::NaN;
    /// use malachite_base::num::comparison::traits::OrdAbs;
    /// use malachite_float::{ComparableComplexFloatRef, ComplexFloat};
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("3.0+4.0i").unwrap();
    /// let y = ComplexFloat::from_str("-5.0i").unwrap();
    /// let z = ComplexFloat::NAN;
    /// assert_eq!(
    ///     ComparableComplexFloatRef(&x).cmp_abs(&ComparableComplexFloatRef(&y)),
    ///     Equal
    /// );
    /// assert_eq!(
    ///     ComparableComplexFloatRef(&x).cmp_abs(&ComparableComplexFloatRef(&z)),
    ///     Greater
    /// );
    /// assert_eq!(
    ///     ComparableComplexFloatRef(&z).cmp_abs(&ComparableComplexFloatRef(&z)),
    ///     Equal
    /// );
    /// ```
    fn cmp_abs(&self, other: &Self) -> Ordering {
        let nan = |z: &ComplexFloat| abs_is_nan(&z.real, &z.imaginary);
        self.0
            .partial_cmp_abs(other.0)
            .unwrap_or_else(|| nan(other.0).cmp(&nan(self.0)))
    }
}

impl PartialOrdAbs for ComparableComplexFloatRef<'_> {
    /// Compares the absolute values of two [`ComparableComplexFloatRef`]s.
    ///
    /// See the documentation for the [`OrdAbs`] implementation.
    #[inline]
    fn partial_cmp_abs(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp_abs(other))
    }
}

impl OrdAbs for ComparableComplexFloat {
    /// Compares the absolute values of two [`ComparableComplexFloat`]s.
    ///
    /// This is a total preorder, unlike the comparison of the absolute values of [`ComplexFloat`]s:
    /// values whose absolute value is NaN are equal to each other in absolute value, and less than
    /// all others. (A value is not NaN in absolute value if it has an infinite part.) Precisions
    /// are ignored.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self` and `other`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::NaN;
    /// use malachite_base::num::comparison::traits::OrdAbs;
    /// use malachite_float::{ComparableComplexFloat, ComplexFloat};
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("3.0+4.0i").unwrap();
    /// let y = ComplexFloat::from_str("-5.0i").unwrap();
    /// let z = ComplexFloat::NAN;
    /// let (x, y, z) = (
    ///     ComparableComplexFloat(x),
    ///     ComparableComplexFloat(y),
    ///     ComparableComplexFloat(z),
    /// );
    /// assert_eq!(x.cmp_abs(&y), Equal);
    /// assert_eq!(x.cmp_abs(&z), Greater);
    /// assert_eq!(z.cmp_abs(&z), Equal);
    /// ```
    #[inline]
    fn cmp_abs(&self, other: &Self) -> Ordering {
        self.as_ref().cmp_abs(&other.as_ref())
    }
}

impl PartialOrdAbs for ComparableComplexFloat {
    /// Compares the absolute values of two [`ComparableComplexFloat`]s.
    ///
    /// See the documentation for the [`OrdAbs`] implementation.
    #[inline]
    fn partial_cmp_abs(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp_abs(other))
    }
}
