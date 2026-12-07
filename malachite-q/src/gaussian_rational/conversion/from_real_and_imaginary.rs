// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::Rational;
use crate::gaussian_rational::GaussianRational;
use malachite_base::num::arithmetic::traits::DivExact;
use malachite_base::num::number_theory::traits::Lcm;
use malachite_nz::gaussian_integer::GaussianInteger;
use malachite_nz::integer::Integer;

impl GaussianRational {
    /// Creates a [`GaussianRational`] from its real and imaginary parts.
    ///
    /// The denominator is the least common multiple of the parts' denominators. No further
    /// reduction is needed: since each part is in lowest terms, nothing else divides both parts of
    /// the numerator and the denominator.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(real.significant_bits(),
    /// imaginary.significant_bits())`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_q::Rational;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// let x = GaussianRational::from_real_and_imaginary(
    ///     Rational::from_str("1/2").unwrap(),
    ///     Rational::from_str("1/3").unwrap(),
    /// );
    /// assert_eq!(x.to_string(), "1/2+i/3");
    /// assert_eq!(x.numerator_ref().to_string(), "3+2i");
    /// assert_eq!(*x.denominator_ref(), 6);
    /// ```
    pub fn from_real_and_imaginary(real: Rational, imaginary: Rational) -> Self {
        let real_negative = real < 0u32;
        let imaginary_negative = imaginary < 0u32;
        let (u, b) = real.into_numerator_and_denominator();
        let (v, d) = imaginary.into_numerator_and_denominator();
        if b == d {
            return Self {
                numerator: GaussianInteger {
                    real: Integer::from_sign_and_abs(!real_negative, u),
                    imaginary: Integer::from_sign_and_abs(!imaginary_negative, v),
                },
                denominator: b,
            };
        }
        let w = (&b).lcm(&d);
        let u = u * (&w).div_exact(&b);
        let v = v * (&w).div_exact(&d);
        Self {
            numerator: GaussianInteger {
                real: Integer::from_sign_and_abs(!real_negative, u),
                imaginary: Integer::from_sign_and_abs(!imaginary_negative, v),
            },
            denominator: w,
        }
    }
}
