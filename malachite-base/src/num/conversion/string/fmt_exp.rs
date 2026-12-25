// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::num::basic::unsigneds::PrimitiveUnsigned;
use crate::num::conversion::string::to_string::{
    BaseFmtWrapper, digit_to_display_byte_large, digit_to_display_byte_lower,
    digit_to_display_byte_upper,
};
use crate::num::conversion::traits::ExactFrom;
use crate::rounding_modes::RoundingMode::*;
use alloc::string::String;
use alloc::vec;
use core::fmt::{Formatter, LowerExp, Result, UpperExp, Write};

// Writes `x`, or its negative if `nonneg` is false, in scientific notation in base `base`: the
// digits with trailing zeros removed, a point after the first digit (when there is more than one),
// then `e` (or `E`) and the exponent, written in decimal. A precision sets the number of digits
// after the point, rounding to nearest with ties to even. Digits above 9 are letters, as for
// `BaseFmtWrapper`'s `Display`. In bases 15 and up, where `e` (or, above 36, `E`) can be a digit,
// the exponent always has a `+`, as with `ToSci`.
fn fmt_unsigned_base_exp<T: PrimitiveUnsigned>(
    x: T,
    base: u8,
    nonneg: bool,
    f: &mut Formatter,
    upper: bool,
) -> Result {
    assert!((2..=62).contains(&base), "base out of range");
    let mut digits = if x == T::ZERO {
        vec![0]
    } else {
        x.to_digits_desc(&base)
    };
    let mut exponent = digits.len() - 1;
    if let Some(precision) = f.precision() {
        let len = precision.saturating_add(1);
        if digits.len() > len {
            // Round the value to `len` digits, to nearest with ties to even, by dividing by a power
            // of the base. The power is at most `x`, so it can't overflow.
            let shift = u64::exact_from(digits.len() - len);
            let q = x.div_round(T::wrapping_from(base).pow(shift), Nearest).0;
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
    let mut s = String::with_capacity(digits.len() + 7);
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

macro_rules! impl_base_exp_unsigned {
    ($t:ident) => {
        impl LowerExp for BaseFmtWrapper<$t> {
            /// Writes a wrapped unsigned number in scientific notation in a specified base, with a
            /// lowercase `e`.
            ///
            /// This works as the number's own [`LowerExp`] implementation does, but in the
            /// wrapper's base: the digits are written with their trailing zeros removed, with a
            /// point after the first digit (when there is more than one), followed by `e` and the
            /// exponent, which is written in decimal. A precision sets the number of digits after
            /// the point: extra digits are rounded away, to nearest with ties to even, and missing
            /// ones are filled with zeros. Digits above 9 are letters, lowercase by default and
            /// uppercase with the `#` flag (which has no effect above base 36, where the two cases
            /// are distinct digits). In bases 15 and up, where `e` can be a digit, the exponent
            /// always has a `+` sign, as with [`ToSci`](crate::num::conversion::traits::ToSci). The
            /// `+` and `0` flags, width, fill, and alignment apply as they do to an integer.
            ///
            /// # Worst-case complexity
            /// $T(n, p) = O(n + p)$
            ///
            /// $M(n, p) = O(n + p)$
            ///
            /// where $T$ is time, $M$ is additional memory, $n$ is `self.significant_bits()`, and
            /// $p$ is the precision, or 0 if there is none.
            ///
            /// # Panics
            /// Panics if `base` is less than 2 or greater than 62.
            ///
            /// # Examples
            /// See [here](super::fmt_exp).
            #[inline]
            fn fmt(&self, f: &mut Formatter) -> Result {
                fmt_unsigned_base_exp(self.x, self.base, true, f, false)
            }
        }

        impl UpperExp for BaseFmtWrapper<$t> {
            /// Writes a wrapped unsigned number in scientific notation in a specified base, with an
            /// uppercase `E`.
            ///
            /// This works as the number's own [`UpperExp`] implementation does, but in the
            /// wrapper's base: the digits are written with their trailing zeros removed, with a
            /// point after the first digit (when there is more than one), followed by `E` and the
            /// exponent, which is written in decimal. A precision sets the number of digits after
            /// the point: extra digits are rounded away, to nearest with ties to even, and missing
            /// ones are filled with zeros. Digits above 9 are letters, lowercase by default and
            /// uppercase with the `#` flag (which has no effect above base 36, where the two cases
            /// are distinct digits). In bases 15 and up, where `E` can be a digit, the exponent
            /// always has a `+` sign, as with [`ToSci`](crate::num::conversion::traits::ToSci). The
            /// `+` and `0` flags, width, fill, and alignment apply as they do to an integer.
            ///
            /// # Worst-case complexity
            /// $T(n, p) = O(n + p)$
            ///
            /// $M(n, p) = O(n + p)$
            ///
            /// where $T$ is time, $M$ is additional memory, $n$ is `self.significant_bits()`, and
            /// $p$ is the precision, or 0 if there is none.
            ///
            /// # Panics
            /// Panics if `base` is less than 2 or greater than 62.
            ///
            /// # Examples
            /// See [here](super::fmt_exp).
            #[inline]
            fn fmt(&self, f: &mut Formatter) -> Result {
                fmt_unsigned_base_exp(self.x, self.base, true, f, true)
            }
        }
    };
}
apply_to_unsigneds!(impl_base_exp_unsigned);

macro_rules! impl_base_exp_signed {
    ($t:ident) => {
        impl LowerExp for BaseFmtWrapper<$t> {
            /// Writes a wrapped signed number in scientific notation in a specified base, with a
            /// lowercase `e`.
            ///
            /// This works as the number's own [`LowerExp`] implementation does, but in the
            /// wrapper's base: a negative number gets a `-`, and then the digits of its absolute
            /// value are written with their trailing zeros removed, with a point after the first
            /// digit (when there is more than one), followed by `e` and the exponent, which is
            /// written in decimal. A precision sets the number of digits after the point: extra
            /// digits are rounded away, to nearest with ties to even, and missing ones are filled
            /// with zeros. Digits above 9 are letters, lowercase by default and uppercase with the
            /// `#` flag (which has no effect above base 36, where the two cases are distinct
            /// digits). In bases 15 and up, where `e` can be a digit, the exponent always has a `+`
            /// sign, as with [`ToSci`](crate::num::conversion::traits::ToSci). The `+` and `0`
            /// flags, width, fill, and alignment apply as they do to an integer.
            ///
            /// # Worst-case complexity
            /// $T(n, p) = O(n + p)$
            ///
            /// $M(n, p) = O(n + p)$
            ///
            /// where $T$ is time, $M$ is additional memory, $n$ is `self.significant_bits()`, and
            /// $p$ is the precision, or 0 if there is none.
            ///
            /// # Panics
            /// Panics if `base` is less than 2 or greater than 62.
            ///
            /// # Examples
            /// See [here](super::fmt_exp).
            #[inline]
            fn fmt(&self, f: &mut Formatter) -> Result {
                fmt_unsigned_base_exp(self.x.unsigned_abs(), self.base, self.x >= 0, f, false)
            }
        }

        impl UpperExp for BaseFmtWrapper<$t> {
            /// Writes a wrapped signed number in scientific notation in a specified base, with an
            /// uppercase `E`.
            ///
            /// This works as the number's own [`UpperExp`] implementation does, but in the
            /// wrapper's base: a negative number gets a `-`, and then the digits of its absolute
            /// value are written with their trailing zeros removed, with a point after the first
            /// digit (when there is more than one), followed by `E` and the exponent, which is
            /// written in decimal. A precision sets the number of digits after the point: extra
            /// digits are rounded away, to nearest with ties to even, and missing ones are filled
            /// with zeros. Digits above 9 are letters, lowercase by default and uppercase with the
            /// `#` flag (which has no effect above base 36, where the two cases are distinct
            /// digits). In bases 15 and up, where `E` can be a digit, the exponent always has a `+`
            /// sign, as with [`ToSci`](crate::num::conversion::traits::ToSci). The `+` and `0`
            /// flags, width, fill, and alignment apply as they do to an integer.
            ///
            /// # Worst-case complexity
            /// $T(n, p) = O(n + p)$
            ///
            /// $M(n, p) = O(n + p)$
            ///
            /// where $T$ is time, $M$ is additional memory, $n$ is `self.significant_bits()`, and
            /// $p$ is the precision, or 0 if there is none.
            ///
            /// # Panics
            /// Panics if `base` is less than 2 or greater than 62.
            ///
            /// # Examples
            /// See [here](super::fmt_exp).
            #[inline]
            fn fmt(&self, f: &mut Formatter) -> Result {
                fmt_unsigned_base_exp(self.x.unsigned_abs(), self.base, self.x >= 0, f, true)
            }
        }
    };
}
apply_to_signeds!(impl_base_exp_signed);
