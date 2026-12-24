// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::Float;
use core::cmp::Ordering::{self, *};
use core::cmp::max;
use malachite_base::num::arithmetic::traits::AbsSquared;
use malachite_base::num::comparison::traits::PartialOrdAbs;
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_q::Rational;
use malachite_q::gaussian_rational::GaussianRational;

impl PartialOrdAbs<GaussianRational> for Float {
    /// Compares the absolute values of a [`Float`] and a [`GaussianRational`].
    ///
    /// The absolute value of a complex number is its distance from the origin, so this is
    /// equivalent to comparing squared absolute values. The [`Float`] is smaller in absolute value
    /// unless it exceeds both components in absolute value, and it is greater if its exponent is
    /// large enough, so the squared absolute values are only computed when the two are close. NaN
    /// is not comparable to any [`GaussianRational`]; $\infty$ and $-\infty$ are greater in
    /// absolute value than any [`GaussianRational`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of `self` and of the real and imaginary parts of `other`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::Infinity;
    /// use malachite_base::num::comparison::traits::{EqAbs, PartialOrdAbs};
    /// use malachite_float::Float;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::str::FromStr;
    ///
    /// let y = GaussianRational::from_str("3/2+2i").unwrap();
    /// assert!(Float::from(2.5).eq_abs(&y));
    /// assert!(Float::from(2).lt_abs(&y));
    /// assert!(Float::from(-3).gt_abs(&y));
    /// assert!(Float::INFINITY.gt_abs(&y));
    /// ```
    fn partial_cmp_abs(&self, other: &GaussianRational) -> Option<Ordering> {
        if self.is_nan() {
            None
        } else if !self.is_finite() {
            Some(Greater)
        } else if other.imaginary() == 0u32 {
            self.partial_cmp_abs(&other.real())
        } else if other.real() == 0u32 {
            self.partial_cmp_abs(&other.imaginary())
        } else if !self.gt_abs(&other.real()) || !self.gt_abs(&other.imaginary()) {
            Some(Less)
        } else {
            // Now `self` is finite and larger than both parts in absolute value. With |re|, |im| <
            // 2^b, the modulus is less than 2^(b + 1); if `self` has an exponent above b + 1, it is
            // at least 2^(b + 1) and wins. Otherwise its exponent is close to those of the parts,
            // and the squares, whose size is then bounded, are compared exactly.
            let b = max(
                other.real().floor_log_base_2_abs(),
                other.imaginary().floor_log_base_2_abs(),
            ) + 1;
            if i64::from(self.get_exponent().unwrap()) > b + 1 {
                Some(Greater)
            } else {
                Some(
                    Rational::exact_from(self)
                        .abs_squared()
                        .cmp(&other.abs_squared()),
                )
            }
        }
    }
}

impl PartialOrdAbs<Float> for GaussianRational {
    /// Compares the absolute values of a [`GaussianRational`] and a [`Float`].
    ///
    /// No [`GaussianRational`] is comparable to NaN, and every [`GaussianRational`] is smaller in
    /// absolute value than $\infty$ and $-\infty$.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of `other` and of the real and imaginary parts of `self`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::Infinity;
    /// use malachite_base::num::comparison::traits::{EqAbs, PartialOrdAbs};
    /// use malachite_float::Float;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::str::FromStr;
    ///
    /// let x = GaussianRational::from_str("3/2+2i").unwrap();
    /// assert!(x.eq_abs(&Float::from(2.5)));
    /// assert!(x.gt_abs(&Float::from(2)));
    /// assert!(x.lt_abs(&Float::from(-3)));
    /// assert!(x.lt_abs(&Float::INFINITY));
    /// ```
    #[inline]
    fn partial_cmp_abs(&self, other: &Float) -> Option<Ordering> {
        other.partial_cmp_abs(self).map(Ordering::reverse)
    }
}
