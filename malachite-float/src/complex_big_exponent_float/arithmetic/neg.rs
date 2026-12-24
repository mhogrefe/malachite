// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexBigExponentFloat;
use core::ops::Neg;
use malachite_base::num::arithmetic::traits::NegAssign;

impl Neg for ComplexBigExponentFloat {
    type Output = Self;

    /// Negates a [`ComplexBigExponentFloat`], taking it by value. Both parts are negated, including
    /// zeros, infinities, and NaNs, as for [`BigExponentFloat`](crate::BigExponentFloat)s.
    ///
    /// $$
    /// f(z) = -z.
    /// $$
    ///
    /// # Worst-case complexity
    /// Constant time and additional memory.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// assert_eq!(
    ///     (-ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap()).to_string(),
    ///     "-1.5+2.0i"
    /// );
    /// assert_eq!(
    ///     (-ComplexBigExponentFloat::from_str("3.0").unwrap()).to_string(),
    ///     "-3.0"
    /// );
    /// assert_eq!(
    ///     (-ComplexBigExponentFloat::from_str("Infinity+NaN*i").unwrap()).to_string(),
    ///     "-Infinity+NaN*i"
    /// );
    /// ```
    #[inline]
    fn neg(mut self) -> Self {
        self.neg_assign();
        self
    }
}

impl Neg for &ComplexBigExponentFloat {
    type Output = ComplexBigExponentFloat;

    /// Negates a [`ComplexBigExponentFloat`], taking it by reference. Both parts are negated,
    /// including zeros, infinities, and NaNs, as for
    /// [`BigExponentFloat`](crate::BigExponentFloat)s.
    ///
    /// $$
    /// f(z) = -z.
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
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// assert_eq!(
    ///     (-&ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap()).to_string(),
    ///     "-1.5+2.0i"
    /// );
    /// assert_eq!(
    ///     (-&ComplexBigExponentFloat::from_str("3.0").unwrap()).to_string(),
    ///     "-3.0"
    /// );
    /// assert_eq!(
    ///     (-&ComplexBigExponentFloat::from_str("Infinity+NaN*i").unwrap()).to_string(),
    ///     "-Infinity+NaN*i"
    /// );
    /// ```
    fn neg(self) -> ComplexBigExponentFloat {
        ComplexBigExponentFloat {
            real: -&self.real,
            imaginary: -&self.imaginary,
        }
    }
}

impl NegAssign for ComplexBigExponentFloat {
    /// Negates a [`ComplexBigExponentFloat`] in place. Both parts are negated, including zeros,
    /// infinities, and NaNs, as for [`BigExponentFloat`](crate::BigExponentFloat)s.
    ///
    /// $$
    /// z \gets -z.
    /// $$
    ///
    /// # Worst-case complexity
    /// Constant time and additional memory.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::NegAssign;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap();
    /// x.neg_assign();
    /// assert_eq!(x.to_string(), "-1.5+2.0i");
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("3.0").unwrap();
    /// x.neg_assign();
    /// assert_eq!(x.to_string(), "-3.0");
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("Infinity+NaN*i").unwrap();
    /// x.neg_assign();
    /// assert_eq!(x.to_string(), "-Infinity+NaN*i");
    /// ```
    fn neg_assign(&mut self) {
        self.real.neg_assign();
        self.imaginary.neg_assign();
    }
}
