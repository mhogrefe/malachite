// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexFloat;
use core::mem::swap;
use malachite_base::num::arithmetic::traits::{DivI, DivIAssign, NegAssign};

impl DivI for ComplexFloat {
    type Output = Self;

    /// Divides a [`ComplexFloat`] by $i$, taking it by value. This is a clockwise quarter turn. The
    /// parts are swapped and the new imaginary part is negated, so the result is exact, and four
    /// quarter turns give the original value, including the signs of zeros.
    ///
    /// $$
    /// f(a + bi) = (a + bi)/i = b - ai.
    /// $$
    ///
    /// # Worst-case complexity
    /// Constant time and additional memory.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::DivI;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     ComplexFloat::from_str("1.5-2.0i")
    ///         .unwrap()
    ///         .div_i()
    ///         .to_string(),
    ///     "-2.0-1.5i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("3.0i").unwrap().div_i().to_string(),
    ///     "3.0-0.0i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("Infinity*i")
    ///         .unwrap()
    ///         .div_i()
    ///         .to_string(),
    ///     "Infinity-0.0i"
    /// );
    /// ```
    #[inline]
    fn div_i(mut self) -> Self {
        self.div_i_assign();
        self
    }
}

impl DivI for &ComplexFloat {
    type Output = ComplexFloat;

    /// Divides a [`ComplexFloat`] by $i$, taking it by reference. This is a clockwise quarter turn.
    /// The parts are swapped and the new imaginary part is negated, so the result is exact, and
    /// four quarter turns give the original value, including the signs of zeros.
    ///
    /// $$
    /// f(a + bi) = (a + bi)/i = b - ai.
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
    /// use malachite_base::num::arithmetic::traits::DivI;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("1.5-2.0i").unwrap())
    ///         .div_i()
    ///         .to_string(),
    ///     "-2.0-1.5i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("3.0i").unwrap())
    ///         .div_i()
    ///         .to_string(),
    ///     "3.0-0.0i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("Infinity*i").unwrap())
    ///         .div_i()
    ///         .to_string(),
    ///     "Infinity-0.0i"
    /// );
    /// ```
    #[inline]
    fn div_i(self) -> ComplexFloat {
        ComplexFloat {
            real: self.imaginary.clone(),
            imaginary: -&self.real,
        }
    }
}

impl DivIAssign for ComplexFloat {
    /// Divides a [`ComplexFloat`] by $i$ in place. This is a clockwise quarter turn. The parts are
    /// swapped and the new imaginary part is negated, so the result is exact, and four quarter
    /// turns give the original value, including the signs of zeros.
    ///
    /// $$
    /// a + bi \gets b - ai.
    /// $$
    ///
    /// # Worst-case complexity
    /// Constant time and additional memory.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::DivIAssign;
    /// use malachite_float::ComplexFloat;
    ///
    /// let mut x = ComplexFloat::from_str("1.5-2.0i").unwrap();
    /// x.div_i_assign();
    /// assert_eq!(x.to_string(), "-2.0-1.5i");
    ///
    /// let mut x = ComplexFloat::from_str("3.0i").unwrap();
    /// x.div_i_assign();
    /// assert_eq!(x.to_string(), "3.0-0.0i");
    ///
    /// let mut x = ComplexFloat::from_str("Infinity*i").unwrap();
    /// x.div_i_assign();
    /// assert_eq!(x.to_string(), "Infinity-0.0i");
    /// ```
    fn div_i_assign(&mut self) {
        swap(&mut self.real, &mut self.imaginary);
        self.imaginary.neg_assign();
    }
}
