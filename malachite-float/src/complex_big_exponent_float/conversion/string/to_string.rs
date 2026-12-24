// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::complex_big_exponent_float::{
    ComparableComplexBigExponentFloat, ComparableComplexBigExponentFloatRef,
};
use crate::complex_float::conversion::string::to_string::{PartKind, finite_suffix, write_complex};
use crate::{BigExponentFloat, ComplexBigExponentFloat};
use alloc::string::String;
use core::fmt::{Binary, Debug, Display, Formatter, LowerHex, Octal, Result, UpperHex, Write};
use malachite_base::num::conversion::traits::ToStringBase;

// What `write_complex` needs to know about a `BigExponentFloat`.
pub(crate) fn big_exponent_float_kind(x: &BigExponentFloat) -> PartKind {
    PartKind {
        positive_zero: *x == 0u32,
        negative: !x.is_nan() && x.is_sign_negative(),
        finite: x.is_finite(),
    }
}

// Writes a [`ComplexBigExponentFloat`] in a base less than 19, writing each part with `fmt`.
fn fmt_parts(
    z: &ComplexBigExponentFloat,
    f: &mut Formatter,
    fmt: impl Fn(&BigExponentFloat, &mut Formatter) -> Result,
) -> Result {
    write_complex(
        f,
        &big_exponent_float_kind(&z.real),
        &big_exponent_float_kind(&z.imaginary),
        "i",
        "*i",
        |f| fmt(&z.real, f),
        |f| fmt(&z.imaginary, f),
    )
}

// Writes a [`ComplexBigExponentFloat`] in any base, writing each part with `to_string`.
fn parts_to_string(
    z: &ComplexBigExponentFloat,
    base: u8,
    to_string: impl Fn(&BigExponentFloat) -> String,
) -> String {
    let mut s = String::new();
    write_complex(
        &mut s,
        &big_exponent_float_kind(&z.real),
        &big_exponent_float_kind(&z.imaginary),
        finite_suffix(base),
        "*i",
        |s| s.write_str(&to_string(&z.real)),
        |s| s.write_str(&to_string(&z.imaginary)),
    )
    .unwrap();
    s
}

impl Display for ComplexBigExponentFloat {
    /// Converts a [`ComplexBigExponentFloat`] to a [`String`].
    ///
    /// The value is written as its real part followed by its imaginary part and `i`, as in
    /// `1.5-2.0i`, where each part is written as [`BigExponentFloat`]'s [`Display`] writes it. A
    /// part that is zero is left out, as in `1.5` and `-2.0i`; if both parts are zero, the result
    /// is `0.0`.
    ///
    /// An imaginary part that is NaN or infinite is separated from the `i` by a `*`, as in
    /// `1.5+NaN*i` and `-Infinity*i`.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum complexity of the parts
    /// of the value.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::{I, NaN, Zero};
    /// use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
    ///
    /// let z = ComplexBigExponentFloat {
    ///     real: BigExponentFloat::from(1.5),
    ///     imaginary: BigExponentFloat::from(-2),
    /// };
    /// assert_eq!(z.to_string(), "1.5-2.0i");
    /// assert_eq!(ComplexBigExponentFloat::from(1.5).to_string(), "1.5");
    /// assert_eq!(ComplexBigExponentFloat::ZERO.to_string(), "0.0");
    /// assert_eq!(ComplexBigExponentFloat::I.to_string(), "1.0i");
    /// assert_eq!(ComplexBigExponentFloat::NAN.to_string(), "NaN+NaN*i");
    /// ```
    #[inline]
    fn fmt(&self, f: &mut Formatter) -> Result {
        fmt_parts(self, f, Display::fmt)
    }
}

impl Debug for ComplexBigExponentFloat {
    /// Converts a [`ComplexBigExponentFloat`] to a [`String`].
    ///
    /// The parts are written as [`BigExponentFloat`]'s [`Debug`] writes them: exactly, in
    /// hexadecimal. The parts are arranged as in the [`Display`] implementation.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum complexity of the parts
    /// of the value.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::strings::ToDebugString;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let z = ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap();
    /// assert_eq!(z.to_debug_string(), "0x1.8-0x2.0i");
    /// ```
    #[inline]
    fn fmt(&self, f: &mut Formatter) -> Result {
        fmt_parts(self, f, Debug::fmt)
    }
}

impl LowerHex for ComplexBigExponentFloat {
    /// Converts a [`ComplexBigExponentFloat`] to a hexadecimal [`String`], using lowercase digits.
    ///
    /// The parts are written as [`BigExponentFloat`]'s [`LowerHex`] writes them, and arranged as in
    /// the [`Display`] implementation. Using the `#` format flag prepends a prefix to each part,
    /// after any sign.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum complexity of the parts
    /// of the value.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let z = ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap();
    /// assert_eq!(format!("{z:x}"), "1.8-2.0i");
    /// assert_eq!(format!("{z:#x}"), "0x1.8-0x2.0i");
    /// ```
    #[inline]
    fn fmt(&self, f: &mut Formatter) -> Result {
        fmt_parts(self, f, LowerHex::fmt)
    }
}

impl UpperHex for ComplexBigExponentFloat {
    /// Converts a [`ComplexBigExponentFloat`] to a hexadecimal [`String`], using uppercase digits.
    ///
    /// The parts are written as [`BigExponentFloat`]'s [`UpperHex`] writes them, and arranged as in
    /// the [`Display`] implementation. Using the `#` format flag prepends a prefix to each part,
    /// after any sign.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum complexity of the parts
    /// of the value.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let z = ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap();
    /// assert_eq!(format!("{z:X}"), "1.8-2.0i");
    /// assert_eq!(format!("{z:#X}"), "0x1.8-0x2.0i");
    /// ```
    #[inline]
    fn fmt(&self, f: &mut Formatter) -> Result {
        fmt_parts(self, f, UpperHex::fmt)
    }
}

impl Binary for ComplexBigExponentFloat {
    /// Converts a [`ComplexBigExponentFloat`] to a binary [`String`].
    ///
    /// The parts are written as [`BigExponentFloat`]'s [`Binary`] writes them, and arranged as in
    /// the [`Display`] implementation. Using the `#` format flag prepends a prefix to each part,
    /// after any sign.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum complexity of the parts
    /// of the value.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let z = ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap();
    /// assert_eq!(format!("{z:b}"), "1.1-1.0E1i");
    /// assert_eq!(format!("{z:#b}"), "0b1.1-0b1.0E1i");
    /// ```
    #[inline]
    fn fmt(&self, f: &mut Formatter) -> Result {
        fmt_parts(self, f, Binary::fmt)
    }
}

impl Octal for ComplexBigExponentFloat {
    /// Converts a [`ComplexBigExponentFloat`] to an octal [`String`].
    ///
    /// The parts are written as [`BigExponentFloat`]'s [`Octal`] writes them, and arranged as in
    /// the [`Display`] implementation. Using the `#` format flag prepends a prefix to each part,
    /// after any sign.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum complexity of the parts
    /// of the value.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let z = ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap();
    /// assert_eq!(format!("{z:o}"), "1.4-2.0i");
    /// assert_eq!(format!("{z:#o}"), "0o1.4-0o2.0i");
    /// ```
    #[inline]
    fn fmt(&self, f: &mut Formatter) -> Result {
        fmt_parts(self, f, Octal::fmt)
    }
}

impl ToStringBase for ComplexBigExponentFloat {
    /// Converts a [`ComplexBigExponentFloat`] to a [`String`] using a specified base.
    ///
    /// The parts are written as [`BigExponentFloat`]'s
    /// [`to_string_base`](ToStringBase::to_string_base) writes them, and arranged as in the
    /// [`Display`] implementation. From base 19 up, where `i` is a digit, every imaginary part is
    /// separated from the `i` by a `*`.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum complexity of the parts
    /// of the value.
    ///
    /// # Panics
    /// Panics if `base` is less than 2 or greater than 36.
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::conversion::traits::ToStringBase;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let z = ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap();
    /// assert_eq!(z.to_string_base(10), "1.5-2.0i");
    /// assert_eq!(z.to_string_base(2), "1.1-1.0E1i");
    /// assert_eq!(z.to_string_base(32), "1.g-2.0*i");
    /// ```
    #[inline]
    fn to_string_base(&self, base: u8) -> String {
        parts_to_string(self, base, |x| x.to_string_base(base))
    }

    /// Converts a [`ComplexBigExponentFloat`] to a [`String`] using a specified base, with digits
    /// being uppercase.
    ///
    /// The parts are written as [`BigExponentFloat`]'s
    /// [`to_string_base_upper`](ToStringBase::to_string_base_upper) writes them, and arranged as in
    /// the [`Display`] implementation. From base 19 up, where `i` is a digit, every imaginary part
    /// is separated from the `i` by a `*`. The `i` is always lowercase.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum complexity of the parts
    /// of the value.
    ///
    /// # Panics
    /// Panics if `base` is less than 2 or greater than 36.
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::conversion::traits::ToStringBase;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let z = ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap();
    /// assert_eq!(z.to_string_base_upper(10), "1.5-2.0i");
    /// assert_eq!(z.to_string_base_upper(32), "1.G-2.0*i");
    /// ```
    #[inline]
    fn to_string_base_upper(&self, base: u8) -> String {
        parts_to_string(self, base, |x| x.to_string_base_upper(base))
    }
}

impl Debug for ComparableComplexBigExponentFloatRef<'_> {
    /// Converts a [`ComparableComplexBigExponentFloatRef`] to a [`String`].
    ///
    /// The wrapped [`ComplexBigExponentFloat`] is written as its own [`Debug`] implementation
    /// writes it.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum complexity of the parts
    /// of the value.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::strings::ToDebugString;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
    ///
    /// let z = ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap();
    /// assert_eq!(
    ///     ComparableComplexBigExponentFloatRef(&z).to_debug_string(),
    ///     "0x1.8-0x2.0i"
    /// );
    /// ```
    #[inline]
    fn fmt(&self, f: &mut Formatter) -> Result {
        Debug::fmt(self.0, f)
    }
}

impl Debug for ComparableComplexBigExponentFloat {
    /// Converts a [`ComparableComplexBigExponentFloat`] to a [`String`].
    ///
    /// The wrapped [`ComplexBigExponentFloat`] is written as its own [`Debug`] implementation
    /// writes it.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum complexity of the parts
    /// of the value.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::strings::ToDebugString;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloat;
    ///
    /// let z = ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap();
    /// assert_eq!(
    ///     ComparableComplexBigExponentFloat(z).to_debug_string(),
    ///     "0x1.8-0x2.0i"
    /// );
    /// ```
    #[inline]
    fn fmt(&self, f: &mut Formatter) -> Result {
        Debug::fmt(&self.as_ref(), f)
    }
}

impl LowerHex for ComparableComplexBigExponentFloatRef<'_> {
    /// Converts a [`ComparableComplexBigExponentFloatRef`] to a hexadecimal [`String`], using
    /// lowercase digits.
    ///
    /// The wrapped [`ComplexBigExponentFloat`] is written as its own [`LowerHex`] implementation
    /// writes it.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum complexity of the parts
    /// of the value.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
    ///
    /// let z = ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap();
    /// let x = ComparableComplexBigExponentFloatRef(&z);
    /// assert_eq!(format!("{x:x}"), "1.8-2.0i");
    /// assert_eq!(format!("{x:#x}"), "0x1.8-0x2.0i");
    /// ```
    #[inline]
    fn fmt(&self, f: &mut Formatter) -> Result {
        LowerHex::fmt(self.0, f)
    }
}

impl LowerHex for ComparableComplexBigExponentFloat {
    /// Converts a [`ComparableComplexBigExponentFloat`] to a hexadecimal [`String`], using
    /// lowercase digits.
    ///
    /// The wrapped [`ComplexBigExponentFloat`] is written as its own [`LowerHex`] implementation
    /// writes it.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum complexity of the parts
    /// of the value.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloat;
    ///
    /// let z = ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap();
    /// let x = ComparableComplexBigExponentFloat(z);
    /// assert_eq!(format!("{x:x}"), "1.8-2.0i");
    /// assert_eq!(format!("{x:#x}"), "0x1.8-0x2.0i");
    /// ```
    #[inline]
    fn fmt(&self, f: &mut Formatter) -> Result {
        LowerHex::fmt(&self.as_ref(), f)
    }
}

impl UpperHex for ComparableComplexBigExponentFloatRef<'_> {
    /// Converts a [`ComparableComplexBigExponentFloatRef`] to a hexadecimal [`String`], using
    /// uppercase digits.
    ///
    /// The wrapped [`ComplexBigExponentFloat`] is written as its own [`UpperHex`] implementation
    /// writes it.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum complexity of the parts
    /// of the value.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
    ///
    /// let z = ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap();
    /// let x = ComparableComplexBigExponentFloatRef(&z);
    /// assert_eq!(format!("{x:X}"), "1.8-2.0i");
    /// assert_eq!(format!("{x:#X}"), "0x1.8-0x2.0i");
    /// ```
    #[inline]
    fn fmt(&self, f: &mut Formatter) -> Result {
        UpperHex::fmt(self.0, f)
    }
}

impl UpperHex for ComparableComplexBigExponentFloat {
    /// Converts a [`ComparableComplexBigExponentFloat`] to a hexadecimal [`String`], using
    /// uppercase digits.
    ///
    /// The wrapped [`ComplexBigExponentFloat`] is written as its own [`UpperHex`] implementation
    /// writes it.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum complexity of the parts
    /// of the value.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloat;
    ///
    /// let z = ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap();
    /// let x = ComparableComplexBigExponentFloat(z);
    /// assert_eq!(format!("{x:X}"), "1.8-2.0i");
    /// assert_eq!(format!("{x:#X}"), "0x1.8-0x2.0i");
    /// ```
    #[inline]
    fn fmt(&self, f: &mut Formatter) -> Result {
        UpperHex::fmt(&self.as_ref(), f)
    }
}

impl Binary for ComparableComplexBigExponentFloatRef<'_> {
    /// Converts a [`ComparableComplexBigExponentFloatRef`] to a binary [`String`].
    ///
    /// The wrapped [`ComplexBigExponentFloat`] is written as its own [`Binary`] implementation
    /// writes it.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum complexity of the parts
    /// of the value.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
    ///
    /// let z = ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap();
    /// let x = ComparableComplexBigExponentFloatRef(&z);
    /// assert_eq!(format!("{x:b}"), "1.1-1.0E1i");
    /// assert_eq!(format!("{x:#b}"), "0b1.1-0b1.0E1i");
    /// ```
    #[inline]
    fn fmt(&self, f: &mut Formatter) -> Result {
        Binary::fmt(self.0, f)
    }
}

impl Binary for ComparableComplexBigExponentFloat {
    /// Converts a [`ComparableComplexBigExponentFloat`] to a binary [`String`].
    ///
    /// The wrapped [`ComplexBigExponentFloat`] is written as its own [`Binary`] implementation
    /// writes it.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum complexity of the parts
    /// of the value.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloat;
    ///
    /// let z = ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap();
    /// let x = ComparableComplexBigExponentFloat(z);
    /// assert_eq!(format!("{x:b}"), "1.1-1.0E1i");
    /// assert_eq!(format!("{x:#b}"), "0b1.1-0b1.0E1i");
    /// ```
    #[inline]
    fn fmt(&self, f: &mut Formatter) -> Result {
        Binary::fmt(&self.as_ref(), f)
    }
}

impl Octal for ComparableComplexBigExponentFloatRef<'_> {
    /// Converts a [`ComparableComplexBigExponentFloatRef`] to an octal [`String`].
    ///
    /// The wrapped [`ComplexBigExponentFloat`] is written as its own [`Octal`] implementation
    /// writes it.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum complexity of the parts
    /// of the value.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
    ///
    /// let z = ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap();
    /// let x = ComparableComplexBigExponentFloatRef(&z);
    /// assert_eq!(format!("{x:o}"), "1.4-2.0i");
    /// assert_eq!(format!("{x:#o}"), "0o1.4-0o2.0i");
    /// ```
    #[inline]
    fn fmt(&self, f: &mut Formatter) -> Result {
        Octal::fmt(self.0, f)
    }
}

impl Octal for ComparableComplexBigExponentFloat {
    /// Converts a [`ComparableComplexBigExponentFloat`] to an octal [`String`].
    ///
    /// The wrapped [`ComplexBigExponentFloat`] is written as its own [`Octal`] implementation
    /// writes it.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum complexity of the parts
    /// of the value.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloat;
    ///
    /// let z = ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap();
    /// let x = ComparableComplexBigExponentFloat(z);
    /// assert_eq!(format!("{x:o}"), "1.4-2.0i");
    /// assert_eq!(format!("{x:#o}"), "0o1.4-0o2.0i");
    /// ```
    #[inline]
    fn fmt(&self, f: &mut Formatter) -> Result {
        Octal::fmt(&self.as_ref(), f)
    }
}
