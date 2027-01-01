// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::Float;
use core::cmp::Ordering;
use malachite_base::num::basic::traits::Zero;
use malachite_base::rounding_modes::RoundingMode::{self, *};

impl Float {
    /// Returns an approximation of the omega constant $\Omega$, with the given precision and
    /// rounded using the given [`RoundingMode`]. An [`Ordering`] is also returned, indicating
    /// whether the rounded value is less than or greater than the exact value of the constant.
    /// (Since the constant is irrational, the rounded value is never equal to the exact value.)
    ///
    /// $$
    /// x = \Omega+\varepsilon, \quad \text{where } \Omega e^\Omega = 1.
    /// $$
    /// - If $m$ is not `Nearest`, then $|\varepsilon| < 2^{-p}$.
    /// - If $m$ is `Nearest`, then $|\varepsilon| < 2^{-p-1}$.
    ///
    /// The constant is irrational and transcendental.
    ///
    /// The output has precision `prec`.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^{3/2} \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `prec`.
    ///
    /// # Panics
    /// Panics if `prec` is zero or if `rm` is `Exact`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use std::cmp::Ordering::*;
    ///
    /// let (omega_constant, o) = Float::omega_constant_prec_round(100, Floor);
    /// assert_eq!(
    ///     omega_constant.to_string(),
    ///     "0.56714329040978387299996866221002"
    /// );
    /// assert_eq!(o, Less);
    ///
    /// let (omega_constant, o) = Float::omega_constant_prec_round(100, Ceiling);
    /// assert_eq!(
    ///     omega_constant.to_string(),
    ///     "0.56714329040978387299996866221081"
    /// );
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn omega_constant_prec_round(prec: u64, rm: RoundingMode) -> (Self, Ordering) {
        // This is equivalent to `omegaConstantPrecRound` from `AzFloat/Misc.lean`, Azurite.
        Self::ZERO.wright_omega_prec_round(prec, rm)
    }

    /// Returns an approximation of the omega constant $\Omega$, with the given precision and
    /// rounded to the nearest [`Float`] of that precision. An [`Ordering`] is also returned,
    /// indicating whether the rounded value is less than or greater than the exact value of the
    /// constant. (Since the constant is irrational, the rounded value is never equal to the exact
    /// value.)
    ///
    /// $$
    /// x = \Omega+\varepsilon, \quad \text{where } \Omega e^\Omega = 1.
    /// $$
    /// - $|\varepsilon| < 2^{-p-1}$.
    ///
    /// The constant is irrational and transcendental.
    ///
    /// The output has precision `prec`.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^{3/2} \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `prec`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use malachite_float::Float;
    /// use std::cmp::Ordering::*;
    ///
    /// let (omega_constant, o) = Float::omega_constant_prec(1);
    /// assert_eq!(omega_constant.to_string(), "0.50");
    /// assert_eq!(o, Less);
    ///
    /// let (omega_constant, o) = Float::omega_constant_prec(10);
    /// assert_eq!(omega_constant.to_string(), "0.56738");
    /// assert_eq!(o, Greater);
    ///
    /// let (omega_constant, o) = Float::omega_constant_prec(100);
    /// assert_eq!(
    ///     omega_constant.to_string(),
    ///     "0.56714329040978387299996866221002"
    /// );
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn omega_constant_prec(prec: u64) -> (Self, Ordering) {
        Self::omega_constant_prec_round(prec, Nearest)
    }
}
