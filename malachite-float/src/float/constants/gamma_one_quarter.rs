// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::Float;
use core::cmp::Ordering;
use malachite_base::num::arithmetic::traits::Sqrt;
use malachite_base::num::basic::integers::PrimitiveInt;
use malachite_base::num::basic::traits::One;
use malachite_base::num::elliptic::traits::Agm;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::natural::arithmetic::float::round::float_can_round;
use malachite_nz::platform::Limb;

impl Float {
    /// Returns an approximation of $\Gamma(1/4)$, with the given precision and rounded using the
    /// given [`RoundingMode`]. An [`Ordering`] is also returned, indicating whether the rounded
    /// value is less than or greater than the exact value of the constant. (Since the constant is
    /// irrational, the rounded value is never equal to the exact value.)
    ///
    /// $$
    /// x = \Gamma(1/4)+\varepsilon.
    /// $$
    /// - If $m$ is not `Nearest`, then $|\varepsilon| < 2^{-p+2}$.
    /// - If $m$ is `Nearest`, then $|\varepsilon| < 2^{-p+1}$.
    ///
    /// The constant is irrational and transcendental.
    ///
    /// The output has precision `prec`.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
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
    /// let (gamma_one_quarter, o) = Float::gamma_one_quarter_prec_round(100, Floor);
    /// assert_eq!(
    ///     gamma_one_quarter.to_string(),
    ///     "3.6256099082219083119306851558673"
    /// );
    /// assert_eq!(o, Less);
    ///
    /// let (gamma_one_quarter, o) = Float::gamma_one_quarter_prec_round(100, Ceiling);
    /// assert_eq!(
    ///     gamma_one_quarter.to_string(),
    ///     "3.6256099082219083119306851558705"
    /// );
    /// assert_eq!(o, Greater);
    /// ```
    pub fn gamma_one_quarter_prec_round(prec: u64, rm: RoundingMode) -> (Self, Ordering) {
        // By the formula
        //
        // Gamma(1/4)^2 = tau^(3/2) / AGM(1, sqrt(2)).
        //
        // This is equivalent to `gammaOneQuarterPrecRound` from `AzFloat/Misc.lean`, Azurite,
        // except that it rounds to nearest and bounds the error, instead of computing an interval.
        let mut working_prec = prec + 10;
        let mut increment = Limb::WIDTH;
        loop {
            // Each operation has a relative error of at most u = 2^-`working_prec`, and the AGM of
            // two numbers changes by a factor between those by which the numbers change. So the
            // relative error is less than 5u, and the absolute error is less than 32u.
            let tau = Self::tau_prec(working_prec).0;
            let agm = Self::ONE.agm(Self::sqrt_2_prec(working_prec).0);
            let gamma_one_quarter = ((&tau).sqrt() * tau / agm).sqrt();
            if float_can_round(
                gamma_one_quarter.significand_ref().unwrap(),
                working_prec - 3,
                prec,
                rm,
            ) {
                return Self::from_float_prec_round(gamma_one_quarter, prec, rm);
            }
            working_prec += increment;
            increment = working_prec >> 1;
        }
    }

    /// Returns an approximation of $\Gamma(1/4)$, with the given precision and rounded to the
    /// nearest [`Float`] of that precision. An [`Ordering`] is also returned, indicating whether
    /// the rounded value is less than or greater than the exact value of the constant. (Since the
    /// constant is irrational, the rounded value is never equal to the exact value.)
    ///
    /// $$
    /// x = \Gamma(1/4)+\varepsilon.
    /// $$
    /// - $|\varepsilon| < 2^{-p+1}$.
    ///
    /// The constant is irrational and transcendental.
    ///
    /// The output has precision `prec`.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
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
    /// let (gamma_one_quarter, o) = Float::gamma_one_quarter_prec(1);
    /// assert_eq!(gamma_one_quarter.to_string(), "4.0");
    /// assert_eq!(o, Greater);
    ///
    /// let (gamma_one_quarter, o) = Float::gamma_one_quarter_prec(10);
    /// assert_eq!(gamma_one_quarter.to_string(), "3.6250");
    /// assert_eq!(o, Less);
    ///
    /// let (gamma_one_quarter, o) = Float::gamma_one_quarter_prec(100);
    /// assert_eq!(
    ///     gamma_one_quarter.to_string(),
    ///     "3.6256099082219083119306851558673"
    /// );
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn gamma_one_quarter_prec(prec: u64) -> (Self, Ordering) {
        Self::gamma_one_quarter_prec_round(prec, Nearest)
    }
}
