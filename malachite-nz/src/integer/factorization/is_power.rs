// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::integer::Integer;
use crate::natural::factorization::is_power::{express_as_power_with_sign, is_power_with_sign};
use malachite_base::num::basic::traits::NegativeOne;
use malachite_base::num::factorization::traits::{ExpressAsPower, IsPower};

impl IsPower for Integer {
    /// Determines whether an [`Integer`] is a perfect power.
    ///
    /// A perfect power is any number of the form $a^x$ where $x > 1$, with $a$ and $x$ both
    /// integers. In particular, 0 and 1 are considered perfect powers.
    ///
    /// A negative [`Integer`] can only be an odd perfect power, since an even power is
    /// non-negative. For instance $-8 = (-2)^3$ is a perfect power but $-16$ is not, and $-1$ is,
    /// being $(-1)^3$.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `self.significant_bits()`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::{NegativeOne, One, Zero};
    /// use malachite_base::num::factorization::traits::IsPower;
    /// use malachite_nz::integer::Integer;
    ///
    /// assert_eq!(Integer::ZERO.is_power(), true);
    /// assert_eq!(Integer::ONE.is_power(), true);
    /// assert_eq!(Integer::from(8).is_power(), true);
    /// assert_eq!(Integer::from(6).is_power(), false);
    ///
    /// assert_eq!(Integer::NEGATIVE_ONE.is_power(), true);
    /// assert_eq!(Integer::from(-8).is_power(), true);
    /// assert_eq!(Integer::from(-16).is_power(), false);
    /// ```
    fn is_power(&self) -> bool {
        if *self >= 0u32 {
            return self.unsigned_abs_ref().is_power();
        }
        let abs = self.unsigned_abs_ref();
        *abs == 1u32 || is_power_with_sign(abs, true)
    }
}

impl ExpressAsPower for Integer {
    /// Expresses an [`Integer`] as a perfect power if possible.
    ///
    /// Returns `Some((root, exponent))` where `root ^ exponent = self` and `exponent > 1`, or
    /// `None` if the number cannot be expressed as a perfect power.
    ///
    /// The exponent is the largest possible one, so the root is not itself a perfect power,
    /// except when `self` is 0 or 1, for which `Some((self, 2))` is returned, or -1, for which
    /// `Some((self, 3))` is returned. For a negative [`Integer`], the exponent is the largest
    /// possible odd one, since an even power is non-negative.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `self.significant_bits()`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_base::num::factorization::traits::ExpressAsPower;
    /// use malachite_nz::integer::Integer;
    ///
    /// assert_eq!(Integer::from(8).express_as_power(), Some((Integer::TWO, 3)));
    /// assert_eq!(Integer::from(6).express_as_power(), None);
    ///
    /// assert_eq!(
    ///     Integer::from(-8).express_as_power(),
    ///     Some((Integer::from(-2), 3))
    /// );
    /// assert_eq!(Integer::from(-16).express_as_power(), None);
    /// assert_eq!(
    ///     Integer::from(-512).express_as_power(),
    ///     Some((Integer::from(-2), 9))
    /// );
    /// assert_eq!(
    ///     Integer::from(-64).express_as_power(),
    ///     Some((Integer::from(-4), 3))
    /// );
    /// ```
    fn express_as_power(&self) -> Option<(Self, u64)> {
        if *self >= 0u32 {
            return self
                .unsigned_abs_ref()
                .express_as_power()
                .map(|(root, exp)| (Self::from(root), exp));
        }
        let abs = self.unsigned_abs_ref();
        if *abs == 1u32 {
            // -1 = (-1)^3
            return Some((Self::NEGATIVE_ONE, 3));
        }
        express_as_power_with_sign(abs, true).map(|(root, exp)| (-Self::from(root), exp))
    }
}
