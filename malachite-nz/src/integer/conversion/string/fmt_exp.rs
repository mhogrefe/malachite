// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::integer::Integer;
use crate::natural::conversion::string::fmt_exp::{fmt_natural_base_exp, fmt_natural_exp};
use crate::natural::conversion::string::to_string::BaseFmtWrapper;
use core::fmt::{Formatter, LowerExp, Result, UpperExp};

impl LowerExp for Integer {
    /// Writes an [`Integer`] in scientific notation, with a lowercase `e`, as Rust's primitive
    /// integers do.
    ///
    /// A negative [`Integer`] gets a `-`, and then the decimal digits of its absolute value are
    /// written with their trailing zeros removed, with a point after the first digit (when there is
    /// more than one), followed by `e` and the exponent, so that $-1200$ is written `-1.2e3`. A
    /// precision sets the number of digits after the point: extra digits are rounded away, to
    /// nearest with ties to even, and missing ones are filled with zeros. The `+` and `0` flags,
    /// width, fill, and alignment apply as they do to an integer.
    ///
    /// # Worst-case complexity
    /// $T(n, p) = O(n (\log n)^2 \log\log n + p)$
    ///
    /// $M(n, p) = O(n \log n + p)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `self.significant_bits()`, and $p$ is
    /// the precision, or 0 if there is none.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::Pow;
    /// use malachite_base::num::basic::traits::Zero;
    /// use malachite_nz::integer::Integer;
    ///
    /// assert_eq!(format!("{:e}", Integer::ZERO), "0e0");
    /// assert_eq!(format!("{:e}", Integer::from(123)), "1.23e2");
    /// assert_eq!(format!("{:e}", Integer::from(-1200)), "-1.2e3");
    /// assert_eq!(format!("{:.1e}", Integer::from(-1250)), "-1.2e3");
    /// assert_eq!(format!("{:.1e}", Integer::from(-1350)), "-1.4e3");
    /// assert_eq!(format!("{:.4e}", Integer::from(-123)), "-1.2300e2");
    /// assert_eq!(format!("{:+010e}", Integer::from(123)), "+0001.23e2");
    /// assert_eq!(format!("{:010e}", Integer::from(-123)), "-0001.23e2");
    /// assert_eq!(format!("{:e}", -Integer::from(10).pow(30)), "-1e30");
    /// assert_eq!(format!("{:.3e}", -Integer::from(2).pow(100)), "-1.268e30");
    /// ```
    #[inline]
    fn fmt(&self, f: &mut Formatter) -> Result {
        fmt_natural_exp(&self.abs, self.sign, f, false)
    }
}

impl UpperExp for Integer {
    /// Writes an [`Integer`] in scientific notation, with an uppercase `E`, as Rust's primitive
    /// integers do.
    ///
    /// A negative [`Integer`] gets a `-`, and then the decimal digits of its absolute value are
    /// written with their trailing zeros removed, with a point after the first digit (when there is
    /// more than one), followed by `E` and the exponent, so that $-1200$ is written `-1.2E3`. A
    /// precision sets the number of digits after the point: extra digits are rounded away, to
    /// nearest with ties to even, and missing ones are filled with zeros. The `+` and `0` flags,
    /// width, fill, and alignment apply as they do to an integer.
    ///
    /// # Worst-case complexity
    /// $T(n, p) = O(n (\log n)^2 \log\log n + p)$
    ///
    /// $M(n, p) = O(n \log n + p)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `self.significant_bits()`, and $p$ is
    /// the precision, or 0 if there is none.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::Pow;
    /// use malachite_base::num::basic::traits::Zero;
    /// use malachite_nz::integer::Integer;
    ///
    /// assert_eq!(format!("{:E}", Integer::ZERO), "0E0");
    /// assert_eq!(format!("{:E}", Integer::from(123)), "1.23E2");
    /// assert_eq!(format!("{:E}", Integer::from(-1200)), "-1.2E3");
    /// assert_eq!(format!("{:.1E}", Integer::from(-1250)), "-1.2E3");
    /// assert_eq!(format!("{:.1E}", Integer::from(-1350)), "-1.4E3");
    /// assert_eq!(format!("{:.4E}", Integer::from(-123)), "-1.2300E2");
    /// assert_eq!(format!("{:+010E}", Integer::from(123)), "+0001.23E2");
    /// assert_eq!(format!("{:010E}", Integer::from(-123)), "-0001.23E2");
    /// assert_eq!(format!("{:E}", -Integer::from(10).pow(30)), "-1E30");
    /// assert_eq!(format!("{:.3E}", -Integer::from(2).pow(100)), "-1.268E30");
    /// ```
    #[inline]
    fn fmt(&self, f: &mut Formatter) -> Result {
        fmt_natural_exp(&self.abs, self.sign, f, true)
    }
}

impl LowerExp for BaseFmtWrapper<&Integer> {
    /// Writes a wrapped [`Integer`] in scientific notation in a specified base, with a lowercase
    /// `e`.
    ///
    /// This works as [`Integer`]'s [`LowerExp`] implementation does, but in the wrapper's base: a
    /// negative [`Integer`] gets a `-`, and then the digits of its absolute value are written with
    /// their trailing zeros removed, with a point after the first digit (when there is more than
    /// one), followed by `e` and the exponent, which is written in decimal. A precision sets the
    /// number of digits after the point: extra digits are rounded away, to nearest with ties to
    /// even, and missing ones are filled with zeros. Digits above 9 are letters, lowercase by
    /// default and uppercase with the `#` flag (which has no effect above base 36, where the two
    /// cases are distinct digits). In bases 15 and up, where `e` can be a digit, the exponent
    /// always has a `+` sign, as with [`ToSci`](malachite_base::num::conversion::traits::ToSci).
    /// The `+` and `0` flags, width, fill, and alignment apply as they do to an integer.
    ///
    /// # Worst-case complexity
    /// $T(n, p) = O(n (\log n)^2 \log\log n + p)$
    ///
    /// $M(n, p) = O(n \log n + p)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `self.significant_bits()`, and $p$ is
    /// the precision, or 0 if there is none.
    ///
    /// # Panics
    /// Panics if `base` is less than 2 or greater than 62.
    ///
    /// # Examples
    /// ```
    /// use malachite_nz::integer::Integer;
    /// use malachite_nz::natural::conversion::string::to_string::BaseFmtWrapper;
    ///
    /// let n = Integer::from(-1000000000);
    /// assert_eq!(format!("{:e}", BaseFmtWrapper::new(&n, 10)), "-1e9");
    /// assert_eq!(format!("{:e}", BaseFmtWrapper::new(&n, 16)), "-3.b9acae+7");
    /// assert_eq!(format!("{:#.2e}", BaseFmtWrapper::new(&n, 16)), "-3.BAe+7");
    /// assert_eq!(format!("{:.3e}", BaseFmtWrapper::new(&n, 2)), "-1.111e29");
    /// assert_eq!(format!("{:e}", BaseFmtWrapper::new(&n, 36)), "-g.jdgxse+5");
    /// assert_eq!(
    ///     format!("{:013.1e}", BaseFmtWrapper::new(&n, 36)),
    ///     "-000000g.je+5"
    /// );
    /// assert_eq!(
    ///     format!("{:+e}", BaseFmtWrapper::new(&-n, 36)),
    ///     "+g.jdgxse+5"
    /// );
    /// ```
    #[inline]
    fn fmt(&self, f: &mut Formatter) -> Result {
        fmt_natural_base_exp(&self.x.abs, self.base, self.x.sign, f, false)
    }
}

impl UpperExp for BaseFmtWrapper<&Integer> {
    /// Writes a wrapped [`Integer`] in scientific notation in a specified base, with an uppercase
    /// `E`.
    ///
    /// This works as [`Integer`]'s [`UpperExp`] implementation does, but in the wrapper's base: a
    /// negative [`Integer`] gets a `-`, and then the digits of its absolute value are written with
    /// their trailing zeros removed, with a point after the first digit (when there is more than
    /// one), followed by `E` and the exponent, which is written in decimal. A precision sets the
    /// number of digits after the point: extra digits are rounded away, to nearest with ties to
    /// even, and missing ones are filled with zeros. Digits above 9 are letters, lowercase by
    /// default and uppercase with the `#` flag (which has no effect above base 36, where the two
    /// cases are distinct digits). In bases 15 and up, where `E` can be a digit, the exponent
    /// always has a `+` sign, as with [`ToSci`](malachite_base::num::conversion::traits::ToSci).
    /// The `+` and `0` flags, width, fill, and alignment apply as they do to an integer.
    ///
    /// # Worst-case complexity
    /// $T(n, p) = O(n (\log n)^2 \log\log n + p)$
    ///
    /// $M(n, p) = O(n \log n + p)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `self.significant_bits()`, and $p$ is
    /// the precision, or 0 if there is none.
    ///
    /// # Panics
    /// Panics if `base` is less than 2 or greater than 62.
    ///
    /// # Examples
    /// ```
    /// use malachite_nz::integer::Integer;
    /// use malachite_nz::natural::conversion::string::to_string::BaseFmtWrapper;
    ///
    /// let n = Integer::from(-1000000000);
    /// assert_eq!(format!("{:E}", BaseFmtWrapper::new(&n, 10)), "-1E9");
    /// assert_eq!(format!("{:#E}", BaseFmtWrapper::new(&n, 16)), "-3.B9ACAE+7");
    /// assert_eq!(format!("{:.1E}", BaseFmtWrapper::new(&n, 62)), "-1.6E+5");
    /// ```
    #[inline]
    fn fmt(&self, f: &mut Formatter) -> Result {
        fmt_natural_base_exp(&self.x.abs, self.base, self.x.sign, f, true)
    }
}
