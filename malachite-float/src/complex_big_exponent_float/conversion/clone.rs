// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexBigExponentFloat;

impl Clone for ComplexBigExponentFloat {
    /// Clones a [`ComplexBigExponentFloat`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the total number of limbs in the
    /// exponents and significands of `self`'s real and imaginary parts.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let x = ComplexBigExponentFloat::from_str("1.5-0.25i").unwrap();
    /// let y = x.clone();
    /// assert_eq!(y.to_string(), "1.5-0.25i");
    /// ```
    #[inline]
    fn clone(&self) -> Self {
        Self {
            real: self.real.clone(),
            imaginary: self.imaginary.clone(),
        }
    }

    /// Copies a [`ComplexBigExponentFloat`] into `self`, reusing `self`'s memory where possible.
    ///
    /// The real and imaginary parts are copied with their own `clone_from`s, which reuse `self`'s
    /// memory where they can.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the total number of limbs in the
    /// exponents and significands of `source`'s real and imaginary parts.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::I;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("1.5-0.25i").unwrap();
    /// x.clone_from(&ComplexBigExponentFloat::I);
    /// assert_eq!(x.to_string(), "1.0i");
    /// ```
    #[inline]
    fn clone_from(&mut self, source: &Self) {
        self.real.clone_from(&source.real);
        self.imaginary.clone_from(&source.imaginary);
    }
}
