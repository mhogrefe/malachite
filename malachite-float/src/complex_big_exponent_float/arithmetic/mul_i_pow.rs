// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexBigExponentFloat;
use malachite_base::num::arithmetic::traits::{
    DivI, DivIAssign, MulI, MulIAssign, MulIPow, MulIPowAssign, NegAssign,
};
use malachite_base::num::modular::traits::ModPowerOf2;

impl MulIPow for ComplexBigExponentFloat {
    type Output = Self;

    /// Multiplies a [`ComplexBigExponentFloat`] by $i^k$, taking it by value. Only $k$ modulo 4
    /// matters: the result is the number itself, a counterclockwise quarter turn, a half turn, or a
    /// clockwise quarter turn, and it is exact. Since $i^{-k} = i^{3k}$, a negative power is a
    /// matter of tripling the exponent.
    ///
    /// $$
    /// f(z, k) = i^k z.
    /// $$
    ///
    /// # Worst-case complexity
    /// Constant time and additional memory.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::MulIPow;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// assert_eq!(
    ///     ComplexBigExponentFloat::from_str("1.5-2.0i")
    ///         .unwrap()
    ///         .mul_i_pow(0)
    ///         .to_string(),
    ///     "1.5-2.0i"
    /// );
    /// assert_eq!(
    ///     ComplexBigExponentFloat::from_str("1.5-2.0i")
    ///         .unwrap()
    ///         .mul_i_pow(1)
    ///         .to_string(),
    ///     "2.0+1.5i"
    /// );
    /// assert_eq!(
    ///     ComplexBigExponentFloat::from_str("1.5-2.0i")
    ///         .unwrap()
    ///         .mul_i_pow(2)
    ///         .to_string(),
    ///     "-1.5+2.0i"
    /// );
    /// assert_eq!(
    ///     ComplexBigExponentFloat::from_str("1.5-2.0i")
    ///         .unwrap()
    ///         .mul_i_pow(3)
    ///         .to_string(),
    ///     "-2.0-1.5i"
    /// );
    /// assert_eq!(
    ///     ComplexBigExponentFloat::from_str("1.5-2.0i")
    ///         .unwrap()
    ///         .mul_i_pow(1000000000001)
    ///         .to_string(),
    ///     "2.0+1.5i"
    /// );
    /// ```
    #[inline]
    fn mul_i_pow(mut self, k: u64) -> Self {
        self.mul_i_pow_assign(k);
        self
    }
}

impl MulIPow for &ComplexBigExponentFloat {
    type Output = ComplexBigExponentFloat;

    /// Multiplies a [`ComplexBigExponentFloat`] by $i^k$, taking it by reference. Only $k$ modulo 4
    /// matters: the result is the number itself, a counterclockwise quarter turn, a half turn, or a
    /// clockwise quarter turn, and it is exact. Since $i^{-k} = i^{3k}$, a negative power is a
    /// matter of tripling the exponent.
    ///
    /// $$
    /// f(z, k) = i^k z.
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
    /// use malachite_base::num::arithmetic::traits::MulIPow;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// assert_eq!(
    ///     (&ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap())
    ///         .mul_i_pow(0)
    ///         .to_string(),
    ///     "1.5-2.0i"
    /// );
    /// assert_eq!(
    ///     (&ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap())
    ///         .mul_i_pow(1)
    ///         .to_string(),
    ///     "2.0+1.5i"
    /// );
    /// assert_eq!(
    ///     (&ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap())
    ///         .mul_i_pow(2)
    ///         .to_string(),
    ///     "-1.5+2.0i"
    /// );
    /// assert_eq!(
    ///     (&ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap())
    ///         .mul_i_pow(3)
    ///         .to_string(),
    ///     "-2.0-1.5i"
    /// );
    /// assert_eq!(
    ///     (&ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap())
    ///         .mul_i_pow(1000000000001)
    ///         .to_string(),
    ///     "2.0+1.5i"
    /// );
    /// ```
    #[inline]
    fn mul_i_pow(self, k: u64) -> ComplexBigExponentFloat {
        match k.mod_power_of_2(2) {
            0 => self.clone(),
            1 => self.mul_i(),
            2 => -self,
            _ => self.div_i(),
        }
    }
}

impl MulIPowAssign for ComplexBigExponentFloat {
    /// Multiplies a [`ComplexBigExponentFloat`] by $i^k$ in place. Only $k$ modulo 4 matters: the
    /// result is the number itself, a counterclockwise quarter turn, a half turn, or a clockwise
    /// quarter turn, and it is exact. Since $i^{-k} = i^{3k}$, a negative power is a matter of
    /// tripling the exponent.
    ///
    /// $$
    /// z \gets i^k z.
    /// $$
    ///
    /// # Worst-case complexity
    /// Constant time and additional memory.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::MulIPowAssign;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap();
    /// x.mul_i_pow_assign(0);
    /// assert_eq!(x.to_string(), "1.5-2.0i");
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap();
    /// x.mul_i_pow_assign(1);
    /// assert_eq!(x.to_string(), "2.0+1.5i");
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap();
    /// x.mul_i_pow_assign(2);
    /// assert_eq!(x.to_string(), "-1.5+2.0i");
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap();
    /// x.mul_i_pow_assign(3);
    /// assert_eq!(x.to_string(), "-2.0-1.5i");
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap();
    /// x.mul_i_pow_assign(1000000000001);
    /// assert_eq!(x.to_string(), "2.0+1.5i");
    /// ```
    fn mul_i_pow_assign(&mut self, k: u64) {
        match k.mod_power_of_2(2) {
            0 => {}
            1 => self.mul_i_assign(),
            2 => self.neg_assign(),
            _ => self.div_i_assign(),
        }
    }
}
