// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::gaussian_rational::GaussianRational;
use malachite_nz::gaussian_integer::GaussianInteger;
use malachite_nz::natural::Natural;

impl GaussianRational {
    /// A reference to the numerator of a [`GaussianRational`].
    ///
    /// The Gaussian rational is this [`GaussianInteger`] divided by
    /// [`denominator_ref`](Self::denominator_ref).
    ///
    /// # Worst-case complexity
    /// Constant time and additional memory.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// let x = GaussianRational::from_str("1/2+i/3").unwrap();
    /// assert_eq!(x.numerator_ref().to_string(), "3+2i");
    /// assert_eq!(*x.denominator_ref(), 6);
    /// ```
    #[inline]
    pub const fn numerator_ref(&self) -> &GaussianInteger {
        &self.numerator
    }

    /// A reference to the denominator of a [`GaussianRational`], which is positive.
    ///
    /// # Worst-case complexity
    /// Constant time and additional memory.
    ///
    /// # Examples
    /// See [here](Self::numerator_ref).
    #[inline]
    pub const fn denominator_ref(&self) -> &Natural {
        &self.denominator
    }

    /// Converts a [`GaussianRational`] to its numerator and denominator.
    ///
    /// # Worst-case complexity
    /// Constant time and additional memory.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// let (n, d) = GaussianRational::from_str("1/2+i/3")
    ///     .unwrap()
    ///     .into_numerator_and_denominator();
    /// assert_eq!(n.to_string(), "3+2i");
    /// assert_eq!(d, 6);
    /// ```
    #[inline]
    pub fn into_numerator_and_denominator(self) -> (GaussianInteger, Natural) {
        (self.numerator, self.denominator)
    }
}
