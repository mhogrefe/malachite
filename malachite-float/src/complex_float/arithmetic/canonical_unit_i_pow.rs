// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexFloat;
use crate::complex_float::comparison::cmp_abs::ComplexPart;
use core::cmp::Ordering::*;
use malachite_base::num::arithmetic::traits::CanonicalUnitIPow;

// The power of i that rotates a + bi so that its argument is in (-pi/4, pi/4], going by the signs
// of the parts, so that all four rotations of any value, special ones included, become the same
// one. A NaN part does not decide anything unless both parts are NaN.
pub(crate) fn canonical_unit_i_pow_parts<T: ComplexPart>(a: &T, b: &T) -> u64 {
    let a_negative = a.part_is_negative();
    let b_negative = b.part_is_negative();
    // Which part has the larger absolute value, or is not NaN
    let cmp = match (a.part_is_nan(), b.part_is_nan()) {
        (true, true) => return 0,
        (true, false) => Less,
        (false, true) => Greater,
        (false, false) => a.partial_cmp_abs(b).unwrap(),
    };
    match (cmp, a_negative, b_negative) {
        (Equal, false, false) | (Greater, false, _) => 0,
        (Equal, false, true) | (Less, _, true) => 1,
        (Equal, true, true) | (Greater, true, _) => 2,
        (Equal, true, false) | (Less, _, false) => 3,
    }
}

impl CanonicalUnitIPow for ComplexFloat {
    /// Finds the power of $i$ that brings a [`ComplexFloat`] into canonical Gaussian-unit form.
    ///
    /// A nonzero value has four Gaussian associates, $z$, $iz$, $-z$, and $-iz$; the canonical one
    /// is the associate whose argument lies in $(-\pi/4, \pi/4]$, that is, whose real part $a$ is
    /// positive and whose imaginary part $b$ satisfies $-a < b \leq a$. The result is the $k \in
    /// \\{0, 1, 2, 3\\}$ such that $z i^k$ is canonical.
    ///
    /// The signs of the parts are used, including those of zeros, so this function works for every
    /// value: all four rotations of a value are brought to the same one. Zeros are brought to
    /// $0.0+0.0i$, and a value with two infinite parts to $\infty+\infty i$. If exactly one part is
    /// NaN, the other part becomes the real part, and its sign becomes positive; if both are NaN,
    /// the result is 0.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(1)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::CanonicalUnitIPow;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     ComplexFloat::from_str("2.0+1.0i")
    ///         .unwrap()
    ///         .canonical_unit_i_pow(),
    ///     0
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("-1.0+2.0i")
    ///         .unwrap()
    ///         .canonical_unit_i_pow(),
    ///     3
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("-2.0-1.0i")
    ///         .unwrap()
    ///         .canonical_unit_i_pow(),
    ///     2
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("1.0-2.0i")
    ///         .unwrap()
    ///         .canonical_unit_i_pow(),
    ///     1
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("1.0+1.0i")
    ///         .unwrap()
    ///         .canonical_unit_i_pow(),
    ///     0
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("1.0-1.0i")
    ///         .unwrap()
    ///         .canonical_unit_i_pow(),
    ///     1
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("0.0")
    ///         .unwrap()
    ///         .canonical_unit_i_pow(),
    ///     0
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("NaN-Infinity*i")
    ///         .unwrap()
    ///         .canonical_unit_i_pow(),
    ///     1
    /// );
    /// ```
    #[inline]
    fn canonical_unit_i_pow(&self) -> u64 {
        canonical_unit_i_pow_parts(&self.real, &self.imaginary)
    }
}
