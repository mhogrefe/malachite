// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::gaussian_rational::{GaussianRational, reduce};
use malachite_nz::gaussian_integer::GaussianInteger;
use malachite_nz::natural::Natural;

impl GaussianRational {
    /// Converts a [`GaussianInteger`] and a positive [`Natural`] to a [`GaussianRational`].
    ///
    /// The result is the Gaussian integer divided by the denominator, reduced to the one numerator
    /// and denominator that stand for it.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the total number of bits of the
    /// numerator and the denominator.
    ///
    /// # Panics
    /// Panics if `denominator` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_nz::gaussian_integer::GaussianInteger;
    /// use malachite_nz::natural::Natural;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// let n = GaussianInteger::from_str("3+2i").unwrap();
    /// let x = GaussianRational::from_numerator_and_denominator(n, Natural::from(6u32));
    /// assert_eq!(x.to_string(), "1/2+i/3");
    ///
    /// // The pair is reduced, so a common factor makes no difference.
    /// let n = GaussianInteger::from_str("6+4i").unwrap();
    /// let y = GaussianRational::from_numerator_and_denominator(n, Natural::from(12u32));
    /// assert_eq!(x, y);
    /// ```
    #[inline]
    pub fn from_numerator_and_denominator(
        numerator: GaussianInteger,
        denominator: Natural,
    ) -> Self {
        assert_ne!(denominator, 0u32, "the denominator may not be zero");
        reduce(numerator, denominator)
    }
}
