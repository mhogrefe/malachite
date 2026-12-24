// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexBigExponentFloat;
use malachite_base::num::arithmetic::traits::{Conjugate, ConjugateAssign, NegAssign};

impl Conjugate for ComplexBigExponentFloat {
    type Output = Self;

    /// Computes the complex conjugate of a [`ComplexBigExponentFloat`], taking it by value. The
    /// imaginary part is negated.
    ///
    /// $$
    /// f(z) = \overline{z} = \Re(z) - \Im(z) i.
    /// $$
    ///
    /// # Worst-case complexity
    /// Constant time and additional memory.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::Conjugate;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// assert_eq!(
    ///     ComplexBigExponentFloat::from_str("1.5-2.0i")
    ///         .unwrap()
    ///         .conjugate()
    ///         .to_string(),
    ///     "1.5+2.0i"
    /// );
    /// assert_eq!(
    ///     ComplexBigExponentFloat::from_str("3.0")
    ///         .unwrap()
    ///         .conjugate()
    ///         .to_string(),
    ///     "3.0"
    /// );
    /// assert_eq!(
    ///     ComplexBigExponentFloat::from_str("NaN+Infinity*i")
    ///         .unwrap()
    ///         .conjugate()
    ///         .to_string(),
    ///     "NaN-Infinity*i"
    /// );
    /// ```
    #[inline]
    fn conjugate(mut self) -> Self {
        self.conjugate_assign();
        self
    }
}

impl Conjugate for &ComplexBigExponentFloat {
    type Output = ComplexBigExponentFloat;

    /// Computes the complex conjugate of a [`ComplexBigExponentFloat`], taking it by reference. The
    /// imaginary part is negated.
    ///
    /// $$
    /// f(z) = \overline{z} = \Re(z) - \Im(z) i.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::Conjugate;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// assert_eq!(
    ///     (&ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap())
    ///         .conjugate()
    ///         .to_string(),
    ///     "1.5+2.0i"
    /// );
    /// assert_eq!(
    ///     (&ComplexBigExponentFloat::from_str("3.0").unwrap())
    ///         .conjugate()
    ///         .to_string(),
    ///     "3.0"
    /// );
    /// assert_eq!(
    ///     (&ComplexBigExponentFloat::from_str("NaN+Infinity*i").unwrap())
    ///         .conjugate()
    ///         .to_string(),
    ///     "NaN-Infinity*i"
    /// );
    /// ```
    #[inline]
    fn conjugate(self) -> ComplexBigExponentFloat {
        ComplexBigExponentFloat {
            real: self.real.clone(),
            imaginary: -&self.imaginary,
        }
    }
}

impl ConjugateAssign for ComplexBigExponentFloat {
    /// Replaces a [`ComplexBigExponentFloat`] with its complex conjugate. The imaginary part is
    /// negated.
    ///
    /// $$
    /// z \gets \overline{z} = \Re(z) - \Im(z) i.
    /// $$
    ///
    /// # Worst-case complexity
    /// Constant time and additional memory.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::ConjugateAssign;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap();
    /// x.conjugate_assign();
    /// assert_eq!(x.to_string(), "1.5+2.0i");
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("3.0").unwrap();
    /// x.conjugate_assign();
    /// assert_eq!(x.to_string(), "3.0");
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("NaN+Infinity*i").unwrap();
    /// x.conjugate_assign();
    /// assert_eq!(x.to_string(), "NaN-Infinity*i");
    /// ```
    #[inline]
    fn conjugate_assign(&mut self) {
        self.imaginary.neg_assign();
    }
}
