// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::Rational;
use crate::gaussian_rational::GaussianRational;
use malachite_nz::integer::Integer;

impl GaussianRational {
    /// The real part of a [`GaussianRational`], as a [`Rational`].
    ///
    /// The real part is not stored on its own, so it is computed from the numerator and denominator
    /// and reduced to lowest terms.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `self.significant_bits()`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// let x = GaussianRational::from_str("1/2+i/3").unwrap();
    /// assert_eq!(x.real().to_string(), "1/2");
    /// assert_eq!(x.imaginary().to_string(), "1/3");
    /// ```
    #[inline]
    pub fn real(&self) -> Rational {
        Rational::from_integers_ref(&self.numerator.real, &Integer::from(&self.denominator))
    }

    /// The imaginary part of a [`GaussianRational`], as a [`Rational`].
    ///
    /// The imaginary part is not stored on its own, so it is computed from the numerator and
    /// denominator and reduced to lowest terms.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `self.significant_bits()`.
    ///
    /// # Examples
    /// See [here](Self::real).
    #[inline]
    pub fn imaginary(&self) -> Rational {
        Rational::from_integers_ref(&self.numerator.imaginary, &Integer::from(&self.denominator))
    }

    /// Converts a [`GaussianRational`] to its real and imaginary parts, taking it by value.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `self.significant_bits()`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// let (re, im) = GaussianRational::from_str("1/2+i/3")
    ///     .unwrap()
    ///     .into_real_and_imaginary();
    /// assert_eq!(re.to_string(), "1/2");
    /// assert_eq!(im.to_string(), "1/3");
    /// ```
    pub fn into_real_and_imaginary(self) -> (Rational, Rational) {
        let d = Integer::from(self.denominator);
        (
            Rational::from_integers_ref(&self.numerator.real, &d),
            Rational::from_integers(self.numerator.imaginary, d),
        )
    }
}
