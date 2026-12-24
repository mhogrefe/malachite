// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexBigExponentFloat;
use core::mem::swap;
use malachite_base::num::arithmetic::traits::{MulI, MulIAssign, NegAssign};

impl MulI for ComplexBigExponentFloat {
    type Output = Self;

    /// Multiplies a [`ComplexBigExponentFloat`] by $i$, taking it by value. This is a
    /// counterclockwise quarter turn. The parts are swapped and the new real part is negated, so
    /// the result is exact, and four quarter turns give the original value. This is not always the
    /// same as a product: no part becomes NaN because of an infinity.
    ///
    /// $$
    /// f(a + bi) = (a + bi)i = -b + ai.
    /// $$
    ///
    /// # Worst-case complexity
    /// Constant time and additional memory.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::MulI;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// assert_eq!(
    ///     ComplexBigExponentFloat::from_str("1.5-2.0i")
    ///         .unwrap()
    ///         .mul_i()
    ///         .to_string(),
    ///     "2.0+1.5i"
    /// );
    /// assert_eq!(
    ///     ComplexBigExponentFloat::from_str("3.0")
    ///         .unwrap()
    ///         .mul_i()
    ///         .to_string(),
    ///     "3.0i"
    /// );
    /// assert_eq!(
    ///     ComplexBigExponentFloat::from_str("Infinity")
    ///         .unwrap()
    ///         .mul_i()
    ///         .to_string(),
    ///     "Infinity*i"
    /// );
    /// ```
    #[inline]
    fn mul_i(mut self) -> Self {
        self.mul_i_assign();
        self
    }
}

impl MulI for &ComplexBigExponentFloat {
    type Output = ComplexBigExponentFloat;

    /// Multiplies a [`ComplexBigExponentFloat`] by $i$, taking it by reference. This is a
    /// counterclockwise quarter turn. The parts are swapped and the new real part is negated, so
    /// the result is exact, and four quarter turns give the original value. This is not always the
    /// same as a product: no part becomes NaN because of an infinity.
    ///
    /// $$
    /// f(a + bi) = (a + bi)i = -b + ai.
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
    /// use malachite_base::num::arithmetic::traits::MulI;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// assert_eq!(
    ///     (&ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap())
    ///         .mul_i()
    ///         .to_string(),
    ///     "2.0+1.5i"
    /// );
    /// assert_eq!(
    ///     (&ComplexBigExponentFloat::from_str("3.0").unwrap())
    ///         .mul_i()
    ///         .to_string(),
    ///     "3.0i"
    /// );
    /// assert_eq!(
    ///     (&ComplexBigExponentFloat::from_str("Infinity").unwrap())
    ///         .mul_i()
    ///         .to_string(),
    ///     "Infinity*i"
    /// );
    /// ```
    #[inline]
    fn mul_i(self) -> ComplexBigExponentFloat {
        ComplexBigExponentFloat {
            real: -&self.imaginary,
            imaginary: self.real.clone(),
        }
    }
}

impl MulIAssign for ComplexBigExponentFloat {
    /// Multiplies a [`ComplexBigExponentFloat`] by $i$ in place. This is a counterclockwise quarter
    /// turn. The parts are swapped and the new real part is negated, so the result is exact, and
    /// four quarter turns give the original value. This is not always the same as a product: no
    /// part becomes NaN because of an infinity.
    ///
    /// $$
    /// a + bi \gets -b + ai.
    /// $$
    ///
    /// # Worst-case complexity
    /// Constant time and additional memory.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::MulIAssign;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap();
    /// x.mul_i_assign();
    /// assert_eq!(x.to_string(), "2.0+1.5i");
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("3.0").unwrap();
    /// x.mul_i_assign();
    /// assert_eq!(x.to_string(), "3.0i");
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("Infinity").unwrap();
    /// x.mul_i_assign();
    /// assert_eq!(x.to_string(), "Infinity*i");
    /// ```
    fn mul_i_assign(&mut self) {
        swap(&mut self.real, &mut self.imaginary);
        self.real.neg_assign();
    }
}
