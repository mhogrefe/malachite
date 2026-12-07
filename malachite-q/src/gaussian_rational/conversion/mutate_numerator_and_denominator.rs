// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::gaussian_rational::{GaussianRational, reduce};
use core::mem::take;
use malachite_nz::gaussian_integer::GaussianInteger;
use malachite_nz::natural::Natural;

impl GaussianRational {
    /// Mutates the numerator of a [`GaussianRational`] using a provided closure, and then returns
    /// whatever the closure returns.
    ///
    /// After the closure executes, this function reduces the [`GaussianRational`], dividing out
    /// whatever both parts of the numerator now share with the denominator.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the total number of bits of the
    /// numerator and the denominator after the closure executes, not counting the closure itself.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_nz::gaussian_integer::GaussianInteger;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// // 1/2+i/3 is (3+2i)/6.
    /// let mut x = GaussianRational::from_str("1/2+i/3").unwrap();
    /// let ret = x.mutate_numerator(|n| {
    ///     *n = GaussianInteger::from_str("3+3i").unwrap();
    ///     true
    /// });
    /// assert_eq!(x.to_string(), "1/2+i/2");
    /// assert_eq!(ret, true);
    /// ```
    pub fn mutate_numerator<F: FnOnce(&mut GaussianInteger) -> T, T>(&mut self, f: F) -> T {
        let out = f(&mut self.numerator);
        *self = reduce(take(&mut self.numerator), take(&mut self.denominator));
        out
    }

    /// Mutates the denominator of a [`GaussianRational`] using a provided closure, and then returns
    /// whatever the closure returns.
    ///
    /// After the closure executes, this function reduces the [`GaussianRational`], dividing out
    /// whatever both parts of the numerator share with the new denominator.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the total number of bits of the
    /// numerator and the denominator after the closure executes, not counting the closure itself.
    ///
    /// # Panics
    /// Panics if the closure sets the denominator to zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_nz::natural::Natural;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// // 1/2+i/3 is (3+2i)/6.
    /// let mut x = GaussianRational::from_str("1/2+i/3").unwrap();
    /// let ret = x.mutate_denominator(|d| {
    ///     *d = Natural::from(4u32);
    ///     true
    /// });
    /// assert_eq!(x.to_string(), "3/4+i/2");
    /// assert_eq!(ret, true);
    /// ```
    pub fn mutate_denominator<F: FnOnce(&mut Natural) -> T, T>(&mut self, f: F) -> T {
        let out = f(&mut self.denominator);
        assert_ne!(self.denominator, 0u32, "the denominator may not be zero");
        *self = reduce(take(&mut self.numerator), take(&mut self.denominator));
        out
    }

    /// Mutates the numerator and denominator of a [`GaussianRational`] using a provided closure,
    /// and then returns whatever the closure returns.
    ///
    /// After the closure executes, this function reduces the [`GaussianRational`], dividing out
    /// whatever both parts of the numerator share with the denominator.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the total number of bits of the
    /// numerator and the denominator after the closure executes, not counting the closure itself.
    ///
    /// # Panics
    /// Panics if the closure sets the denominator to zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_nz::gaussian_integer::GaussianInteger;
    /// use malachite_nz::natural::Natural;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// let mut x = GaussianRational::from_str("1/2+i/3").unwrap();
    /// let ret = x.mutate_numerator_and_denominator(|n, d| {
    ///     *n = GaussianInteger::from_str("6+4i").unwrap();
    ///     *d = Natural::from(4u32);
    ///     true
    /// });
    /// // (6+4i)/4 is reduced to (3+2i)/2.
    /// assert_eq!(x.to_string(), "3/2+i");
    /// assert_eq!(ret, true);
    /// ```
    pub fn mutate_numerator_and_denominator<
        F: FnOnce(&mut GaussianInteger, &mut Natural) -> T,
        T,
    >(
        &mut self,
        f: F,
    ) -> T {
        let out = f(&mut self.numerator, &mut self.denominator);
        assert_ne!(self.denominator, 0u32, "the denominator may not be zero");
        *self = reduce(take(&mut self.numerator), take(&mut self.denominator));
        out
    }
}
