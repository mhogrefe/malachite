// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::natural::InnerNatural::{Large, Small};
use crate::natural::Natural;
use crate::natural::conversion::string::to_string::BaseFmtWrapper;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt::{Formatter, LowerExp, Result, UpperExp, Write};
use malachite_base::num::arithmetic::traits::{DivRound, Parity, Pow};
use malachite_base::num::conversion::string::to_string::{
    digit_to_display_byte_large, digit_to_display_byte_lower, digit_to_display_byte_upper,
};
use malachite_base::num::conversion::traits::{Digits, ExactFrom};
use malachite_base::rounding_modes::RoundingMode::*;

// Writes `x`, or its negative if `nonneg` is false, in scientific notation, as Rust's primitive
// integers' `LowerExp` and `UpperExp` implementations do: the decimal digits with trailing zeros
// removed, a point after the first digit (when there is more than one), then `e` (or `E`) and the
// exponent. A precision sets the number of digits after the point: extra digits are rounded away,
// to nearest with ties to even, and missing ones are filled with zeros. The result is padded as an
// integer's would be, so the `+` and `0` flags, width, fill, and alignment all apply.
pub(crate) fn fmt_natural_exp(x: &Natural, nonneg: bool, f: &mut Formatter, upper: bool) -> Result {
    let mut digits = x.to_string().into_bytes();
    let mut exponent = digits.len() - 1;
    while digits.len() > 1 && digits.last() == Some(&b'0') {
        digits.pop();
    }
    if let Some(precision) = f.precision() {
        let len = precision.saturating_add(1);
        if digits.len() > len {
            let first_dropped = digits[len];
            // There are no trailing zeros, so if more digits follow the first dropped one, the
            // dropped part is more than half a unit in the last place
            let more = digits.len() > len + 1;
            digits.truncate(len);
            if first_dropped > b'5'
                || first_dropped == b'5' && (more || (digits[len - 1] - b'0').odd())
            {
                let mut i = len;
                loop {
                    if i == 0 {
                        // every digit was a 9 and is now a 0
                        digits[0] = b'1';
                        exponent += 1;
                        break;
                    }
                    i -= 1;
                    if digits[i] == b'9' {
                        digits[i] = b'0';
                    } else {
                        digits[i] += 1;
                        break;
                    }
                }
            }
        }
        digits.resize(len, b'0');
    }
    let mut s = String::with_capacity(digits.len() + 22);
    s.push(char::from(digits[0]));
    if digits.len() > 1 {
        s.push('.');
        s.push_str(core::str::from_utf8(&digits[1..]).unwrap());
    }
    s.push(if upper { 'E' } else { 'e' });
    write!(s, "{exponent}")?;
    f.pad_integral(nonneg, "", &s)
}

impl LowerExp for Natural {
    /// Writes a [`Natural`] in scientific notation, with a lowercase `e`, as Rust's primitive
    /// integers do.
    ///
    /// The decimal digits are written with their trailing zeros removed, with a point after the
    /// first digit (when there is more than one), followed by `e` and the exponent, so that 1200 is
    /// written `1.2e3`. A precision sets the number of digits after the point: extra digits are
    /// rounded away, to nearest with ties to even, and missing ones are filled with zeros. The `+`
    /// and `0` flags, width, fill, and alignment apply as they do to an integer.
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
    /// use malachite_nz::natural::Natural;
    ///
    /// assert_eq!(format!("{:e}", Natural::ZERO), "0e0");
    /// assert_eq!(format!("{:e}", Natural::from(123u32)), "1.23e2");
    /// assert_eq!(format!("{:e}", Natural::from(1200u32)), "1.2e3");
    /// assert_eq!(format!("{:.1e}", Natural::from(1250u32)), "1.2e3");
    /// assert_eq!(format!("{:.1e}", Natural::from(1350u32)), "1.4e3");
    /// assert_eq!(format!("{:.4e}", Natural::from(123u32)), "1.2300e2");
    /// assert_eq!(format!("{:+010e}", Natural::from(123u32)), "+0001.23e2");
    /// assert_eq!(format!("{:e}", Natural::from(10u32).pow(30)), "1e30");
    /// assert_eq!(format!("{:.3e}", Natural::from(2u32).pow(100)), "1.268e30");
    /// ```
    fn fmt(&self, f: &mut Formatter) -> Result {
        match self {
            Self(Small(x)) => LowerExp::fmt(x, f),
            Self(Large(_)) => fmt_natural_exp(self, true, f, false),
        }
    }
}

impl UpperExp for Natural {
    /// Writes a [`Natural`] in scientific notation, with an uppercase `E`, as Rust's primitive
    /// integers do.
    ///
    /// The decimal digits are written with their trailing zeros removed, with a point after the
    /// first digit (when there is more than one), followed by `E` and the exponent, so that 1200 is
    /// written `1.2E3`. A precision sets the number of digits after the point: extra digits are
    /// rounded away, to nearest with ties to even, and missing ones are filled with zeros. The `+`
    /// and `0` flags, width, fill, and alignment apply as they do to an integer.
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
    /// use malachite_nz::natural::Natural;
    ///
    /// assert_eq!(format!("{:E}", Natural::ZERO), "0E0");
    /// assert_eq!(format!("{:E}", Natural::from(123u32)), "1.23E2");
    /// assert_eq!(format!("{:.1E}", Natural::from(1250u32)), "1.2E3");
    /// assert_eq!(format!("{:.3E}", Natural::from(2u32).pow(100)), "1.268E30");
    /// ```
    fn fmt(&self, f: &mut Formatter) -> Result {
        match self {
            Self(Small(x)) => UpperExp::fmt(x, f),
            Self(Large(_)) => fmt_natural_exp(self, true, f, true),
        }
    }
}

// Writes `x`, or its negative if `nonneg` is false, in scientific notation in base `base`, as
// `fmt_natural_exp` does in base 10: the digits with trailing zeros removed, a point after the
// first digit (when there is more than one), then `e` (or `E`) and the exponent, written in
// decimal. A precision sets the number of digits after the point, rounding to nearest with ties to
// even. Digits above 9 are letters, as for `BaseFmtWrapper`'s `Display`. In bases 15 and up, where
// `e` (or, above 36, `E`) can be a digit, the exponent always has a `+`, as with `ToSci`.
pub(crate) fn fmt_natural_base_exp(
    x: &Natural,
    base: u8,
    nonneg: bool,
    f: &mut Formatter,
    upper: bool,
) -> Result {
    assert!((2..=62).contains(&base), "base out of range");
    let mut digits: Vec<u8> = if *x == 0u32 {
        vec![0]
    } else {
        x.to_digits_desc(&base)
    };
    let mut exponent = digits.len() - 1;
    if let Some(precision) = f.precision() {
        let len = precision.saturating_add(1);
        if digits.len() > len {
            // Round the value to `len` digits, to nearest with ties to even, by dividing by a power
            // of the base; this is exact in every base, including odd ones, where a tie can't occur
            let shift = u64::exact_from(digits.len() - len);
            let q = x.div_round(Natural::from(base).pow(shift), Nearest).0;
            digits = q.to_digits_desc(&base);
            if digits.len() > len {
                // the rounding carried into a new digit, so the value is a power of the base
                digits.truncate(len);
                exponent += 1;
            }
        }
        digits.resize(len, 0);
    } else {
        while digits.len() > 1 && digits.last() == Some(&0) {
            digits.pop();
        }
    }
    for digit in &mut digits {
        *digit = if base > 36 {
            digit_to_display_byte_large(*digit)
        } else if f.alternate() {
            digit_to_display_byte_upper(*digit)
        } else {
            digit_to_display_byte_lower(*digit)
        }
        .unwrap();
    }
    let mut s = String::with_capacity(digits.len() + 23);
    s.push(char::from(digits[0]));
    if digits.len() > 1 {
        s.push('.');
        s.push_str(core::str::from_utf8(&digits[1..]).unwrap());
    }
    s.push(if upper { 'E' } else { 'e' });
    if base >= 15 {
        s.push('+');
    }
    write!(s, "{exponent}")?;
    f.pad_integral(nonneg, "", &s)
}

impl LowerExp for BaseFmtWrapper<&Natural> {
    /// Writes a wrapped [`Natural`] in scientific notation in a specified base, with a lowercase
    /// `e`.
    ///
    /// This works as [`Natural`]'s [`LowerExp`] implementation does, but in the wrapper's base: the
    /// digits are written with their trailing zeros removed, with a point after the first digit
    /// (when there is more than one), followed by `e` and the exponent, which is written in
    /// decimal. A precision sets the number of digits after the point: extra digits are rounded
    /// away, to nearest with ties to even, and missing ones are filled with zeros. Digits above 9
    /// are letters, lowercase by default and uppercase with the `#` flag (which has no effect above
    /// base 36, where the two cases are distinct digits). In bases 15 and up, where `e` can be a
    /// digit, the exponent always has a `+` sign, as with
    /// [`ToSci`](malachite_base::num::conversion::traits::ToSci). The `+` and `0` flags, width,
    /// fill, and alignment apply as they do to an integer.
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
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural::conversion::string::to_string::BaseFmtWrapper;
    ///
    /// let n = Natural::from(1000000000u32);
    /// assert_eq!(format!("{:e}", BaseFmtWrapper::new(&n, 10)), "1e9");
    /// assert_eq!(format!("{:e}", BaseFmtWrapper::new(&n, 16)), "3.b9acae+7");
    /// assert_eq!(format!("{:#.2e}", BaseFmtWrapper::new(&n, 16)), "3.BAe+7");
    /// assert_eq!(format!("{:.3e}", BaseFmtWrapper::new(&n, 2)), "1.111e29");
    /// assert_eq!(format!("{:e}", BaseFmtWrapper::new(&n, 36)), "g.jdgxse+5");
    /// assert_eq!(
    ///     format!("{:>12.1e}", BaseFmtWrapper::new(&n, 36)),
    ///     "      g.je+5"
    /// );
    /// ```
    #[inline]
    fn fmt(&self, f: &mut Formatter) -> Result {
        fmt_natural_base_exp(self.x, self.base, true, f, false)
    }
}

impl UpperExp for BaseFmtWrapper<&Natural> {
    /// Writes a wrapped [`Natural`] in scientific notation in a specified base, with an uppercase
    /// `E`.
    ///
    /// This works as [`Natural`]'s [`UpperExp`] implementation does, but in the wrapper's base: the
    /// digits are written with their trailing zeros removed, with a point after the first digit
    /// (when there is more than one), followed by `E` and the exponent, which is written in
    /// decimal. A precision sets the number of digits after the point: extra digits are rounded
    /// away, to nearest with ties to even, and missing ones are filled with zeros. Digits above 9
    /// are letters, lowercase by default and uppercase with the `#` flag (which has no effect above
    /// base 36, where the two cases are distinct digits). In bases 15 and up, where `E` can be a
    /// digit, the exponent always has a `+` sign, as with
    /// [`ToSci`](malachite_base::num::conversion::traits::ToSci). The `+` and `0` flags, width,
    /// fill, and alignment apply as they do to an integer.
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
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural::conversion::string::to_string::BaseFmtWrapper;
    ///
    /// let n = Natural::from(1000000000u32);
    /// assert_eq!(format!("{:E}", BaseFmtWrapper::new(&n, 10)), "1E9");
    /// assert_eq!(format!("{:#E}", BaseFmtWrapper::new(&n, 16)), "3.B9ACAE+7");
    /// assert_eq!(format!("{:.1E}", BaseFmtWrapper::new(&n, 62)), "1.6E+5");
    /// ```
    #[inline]
    fn fmt(&self, f: &mut Formatter) -> Result {
        fmt_natural_base_exp(self.x, self.base, true, f, true)
    }
}
