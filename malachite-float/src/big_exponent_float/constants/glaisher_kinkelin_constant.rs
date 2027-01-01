// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::{BigExponentFloat, Float};
use core::cmp::Ordering;
use malachite_base::rounding_modes::RoundingMode;

impl BigExponentFloat {
    /// Returns an approximation of the Glaisher–Kinkelin constant $A$, with the given precision
    /// and rounded using the given [`RoundingMode`]. An [`Ordering`] is also returned, indicating
    /// whether the rounded value is less than or greater than the exact value of the constant. (The
    /// rounded value is never equal to the exact value.)
    ///
    /// $$
    /// x = A+\varepsilon=
    /// \lim_{n\to\infty}\frac{1^1 2^2\cdots n^n}{n^{n^2/2+n/2+1/12}e^{-n^2/4}}+\varepsilon.
    /// $$
    /// - If $m$ is not `Nearest`, then $|\varepsilon| < 2^{-p+1}$.
    /// - If $m$ is `Nearest`, then $|\varepsilon| < 2^{-p}$.
    ///
    /// It isn't known whether the constant is irrational. Finding the result takes it not to be a
    /// rounding boundary, which is a number with at most `prec + 1` significant bits. It isn't one
    /// for any `prec` up to 100,000, and nothing suggests that it ever is; but this function would
    /// not terminate if it were.
    ///
    /// The result is that of [its `Float`
    /// counterpart](crate::Float::glaisher_kinkelin_constant_prec_round), converted to a
    /// [`BigExponentFloat`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `prec`.
    ///
    /// # Panics
    /// Panics if `prec` is zero or if `rm` is `Exact`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let (x, o) = BigExponentFloat::glaisher_kinkelin_constant_prec_round(100, Floor);
    /// assert_eq!(x.to_string(), "1.2824271291006226368753425688683");
    /// assert_eq!(o, Less);
    ///
    /// let (x, o) = BigExponentFloat::glaisher_kinkelin_constant_prec_round(100, Ceiling);
    /// assert_eq!(x.to_string(), "1.282427129100622636875342568870");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn glaisher_kinkelin_constant_prec_round(prec: u64, rm: RoundingMode) -> (Self, Ordering) {
        let (x, o) = Float::glaisher_kinkelin_constant_prec_round(prec, rm);
        (Self::from(x), o)
    }

    /// Returns an approximation of the Glaisher–Kinkelin constant $A$, with the given precision
    /// and rounded to the nearest value of that precision. An [`Ordering`] is also returned,
    /// indicating whether the rounded value is less than or greater than the exact value of the
    /// constant. (The rounded value is never equal to the exact value.)
    ///
    /// $$
    /// x = A+\varepsilon=
    /// \lim_{n\to\infty}\frac{1^1 2^2\cdots n^n}{n^{n^2/2+n/2+1/12}e^{-n^2/4}}+\varepsilon.
    /// $$
    /// - $|\varepsilon| < 2^{-p}$.
    ///
    /// It isn't known whether the constant is irrational. Finding the result takes it not to be a
    /// rounding boundary, which is a number with at most `prec + 1` significant bits. It isn't one
    /// for any `prec` up to 100,000, and nothing suggests that it ever is; but this function would
    /// not terminate if it were.
    ///
    /// The result is that of [its `Float`
    /// counterpart](crate::Float::glaisher_kinkelin_constant_prec), converted to a
    /// [`BigExponentFloat`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `prec`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use malachite_float::BigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let (x, o) = BigExponentFloat::glaisher_kinkelin_constant_prec(1);
    /// assert_eq!(x.to_string(), "1.0");
    /// assert_eq!(o, Less);
    ///
    /// let (x, o) = BigExponentFloat::glaisher_kinkelin_constant_prec(10);
    /// assert_eq!(x.to_string(), "1.2832");
    /// assert_eq!(o, Greater);
    ///
    /// let (x, o) = BigExponentFloat::glaisher_kinkelin_constant_prec(100);
    /// assert_eq!(x.to_string(), "1.282427129100622636875342568870");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn glaisher_kinkelin_constant_prec(prec: u64) -> (Self, Ordering) {
        let (x, o) = Float::glaisher_kinkelin_constant_prec(prec);
        (Self::from(x), o)
    }
}
