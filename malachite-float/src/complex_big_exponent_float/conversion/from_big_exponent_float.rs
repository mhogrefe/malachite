// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::{BigExponentFloat, ComplexBigExponentFloat};
use malachite_base::num::basic::traits::Zero;

impl From<BigExponentFloat> for ComplexBigExponentFloat {
    /// Converts a [`BigExponentFloat`] to a [`ComplexBigExponentFloat`], taking the
    /// [`BigExponentFloat`] by value.
    ///
    /// The value becomes the real part, and the imaginary part is zero.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `x.complexity()`.
    ///
    /// # Examples
    /// ```
    /// use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
    ///
    /// let x = BigExponentFloat::from(1.5);
    /// let z = ComplexBigExponentFloat::from(x);
    /// assert_eq!(z.real.to_string(), "1.5");
    /// assert_eq!(z.imaginary.to_string(), "0.0");
    /// ```
    fn from(x: BigExponentFloat) -> Self {
        Self {
            real: x,
            imaginary: BigExponentFloat::ZERO,
        }
    }
}

impl From<&BigExponentFloat> for ComplexBigExponentFloat {
    /// Converts a [`BigExponentFloat`] to a [`ComplexBigExponentFloat`], taking the
    /// [`BigExponentFloat`] by reference.
    ///
    /// The value becomes the real part, and the imaginary part is zero.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `x.complexity()`.
    ///
    /// # Examples
    /// ```
    /// use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
    ///
    /// let x = BigExponentFloat::from(1.5);
    /// let z = ComplexBigExponentFloat::from(&x);
    /// assert_eq!(z.real.to_string(), "1.5");
    /// assert_eq!(z.imaginary.to_string(), "0.0");
    /// ```
    fn from(x: &BigExponentFloat) -> Self {
        Self {
            real: x.clone(),
            imaginary: BigExponentFloat::ZERO,
        }
    }
}
