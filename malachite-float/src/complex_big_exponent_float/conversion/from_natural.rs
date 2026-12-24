// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::{BigExponentFloat, ComplexBigExponentFloat};
use malachite_base::num::basic::traits::Zero;
use malachite_nz::natural::Natural;

impl From<Natural> for ComplexBigExponentFloat {
    /// Converts a [`Natural`] to a [`ComplexBigExponentFloat`], taking the [`Natural`] by value.
    ///
    /// The value becomes the real part, and the imaginary part is zero.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `x.significant_bits()`.
    ///
    /// # Examples
    /// ```
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_nz::natural::Natural;
    ///
    /// let x = Natural::from(123u32);
    /// let z = ComplexBigExponentFloat::from(x);
    /// assert_eq!(z.real.to_string(), "123.0");
    /// assert_eq!(z.imaginary.to_string(), "0.0");
    /// ```
    fn from(x: Natural) -> Self {
        Self {
            real: BigExponentFloat::from(x),
            imaginary: BigExponentFloat::ZERO,
        }
    }
}

impl From<&Natural> for ComplexBigExponentFloat {
    /// Converts a [`Natural`] to a [`ComplexBigExponentFloat`], taking the [`Natural`] by
    /// reference.
    ///
    /// The value becomes the real part, and the imaginary part is zero.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `x.significant_bits()`.
    ///
    /// # Examples
    /// ```
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_nz::natural::Natural;
    ///
    /// let x = Natural::from(123u32);
    /// let z = ComplexBigExponentFloat::from(&x);
    /// assert_eq!(z.real.to_string(), "123.0");
    /// assert_eq!(z.imaginary.to_string(), "0.0");
    /// ```
    fn from(x: &Natural) -> Self {
        Self {
            real: BigExponentFloat::from(x),
            imaginary: BigExponentFloat::ZERO,
        }
    }
}
