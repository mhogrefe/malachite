// Copyright © 2026 Mikhail Hogrefe
//
// Uses code adopted from the FLINT Library.
//
//      Copyright © 2022 Fredrik Johansson
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::gaussian_rational::{GaussianRational, reduce_twos};
use core::mem::take;
use malachite_base::num::arithmetic::traits::{Square, SquareAssign};

// The numerator is squared as a Gaussian integer, which takes fmpzi_sqr's route of two squarings
// and one product, and so is the denominator. A common factor of the two squares can only be a
// power of 2, so no GCD is needed: see `reduce_twos`.
fn square_val(x: GaussianRational) -> GaussianRational {
    reduce_twos(x.numerator.square(), x.denominator.square())
}

fn square_ref(x: &GaussianRational) -> GaussianRational {
    reduce_twos((&x.numerator).square(), (&x.denominator).square())
}

impl Square for GaussianRational {
    type Output = Self;

    /// Squares a [`GaussianRational`], taking it by value.
    ///
    /// $$
    /// f(x) = x^2.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::Square;
    /// use malachite_base::num::basic::traits::I;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::str::FromStr;
    ///
    /// assert_eq!(GaussianRational::I.square().to_string(), "-1");
    /// let x = GaussianRational::from_str("1/2+i/2").unwrap();
    /// assert_eq!(x.square().to_string(), "i/2");
    /// ```
    #[inline]
    fn square(self) -> Self {
        square_val(self)
    }
}

impl Square for &GaussianRational {
    type Output = GaussianRational;

    /// Squares a [`GaussianRational`], taking it by reference.
    ///
    /// $$
    /// f(x) = x^2.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::Square;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::str::FromStr;
    ///
    /// let x = GaussianRational::from_str("1/2+i/2").unwrap();
    /// assert_eq!((&x).square().to_string(), "i/2");
    /// ```
    #[inline]
    fn square(self) -> GaussianRational {
        square_ref(self)
    }
}

impl SquareAssign for GaussianRational {
    /// Squares a [`GaussianRational`] in place.
    ///
    /// $$
    /// x \gets x^2.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::SquareAssign;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::str::FromStr;
    ///
    /// let mut x = GaussianRational::from_str("1/2+i/2").unwrap();
    /// x.square_assign();
    /// assert_eq!(x.to_string(), "i/2");
    /// ```
    #[inline]
    fn square_assign(&mut self) {
        *self = square_val(take(self));
    }
}
