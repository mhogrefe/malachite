// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::{
    ComparableComplexFloat, ComparableComplexFloatRef, ComparableFloatRef, ComplexFloat, Float,
};
use alloc::string::String;
use core::fmt::{Binary, Debug, Display, Formatter, LowerHex, Octal, Result, UpperHex, Write};
use malachite_base::num::conversion::traits::ToStringBase;

// What `write_complex` needs to know about a part of a complex number.
pub(crate) struct PartKind {
    pub(crate) positive_zero: bool,
    pub(crate) negative: bool,
    pub(crate) finite: bool,
}

// Writes a complex number, given functions that write its parts. A part that is a positive zero is
// left out, unless both are, in which case the real part is written. The imaginary part is followed
// by `suffix` if it is finite, and by `non_finite_suffix` otherwise.
pub(crate) fn write_complex<W: Write>(
    w: &mut W,
    real: &PartKind,
    imaginary: &PartKind,
    suffix: &str,
    non_finite_suffix: &str,
    write_real: impl Fn(&mut W) -> Result,
    write_imaginary: impl Fn(&mut W) -> Result,
) -> Result {
    if imaginary.positive_zero {
        return write_real(w);
    }
    if !real.positive_zero {
        write_real(w)?;
        if !imaginary.negative {
            w.write_char('+')?;
        }
    }
    write_imaginary(w)?;
    w.write_str(if imaginary.finite {
        suffix
    } else {
        non_finite_suffix
    })
}

// Writes the imaginary part of a complex number, given as the LaTeX or Typst fragment `s`, before
// the imaginary unit. A fragment with a power of 10 is put in parentheses, after any sign, so that
// the unit clearly multiplies all of it.
pub(crate) fn write_math_imaginary<W: Write>(w: &mut W, s: &str) -> Result {
    if !s.contains('^') {
        return w.write_str(s);
    }
    let abs = if let Some(abs) = s.strip_prefix('-') {
        w.write_char('-')?;
        abs
    } else {
        s
    };
    write!(w, "({abs})")
}

// What follows a finite imaginary part in a given base. From base 19 up, `i` is a digit.
pub(crate) const fn finite_suffix(base: u8) -> &'static str {
    if base < 19 { "i" } else { "*i" }
}

// What `write_complex` needs to know about a `Float`.
pub(crate) fn float_kind(x: &Float) -> PartKind {
    let negative = !x.is_nan() && x.is_sign_negative();
    PartKind {
        positive_zero: *x == 0u32 && !negative,
        negative,
        finite: x.is_finite(),
    }
}

// Writes a [`ComplexFloat`] in a base less than 19, writing each part with `fmt`.
fn fmt_parts(
    z: &ComplexFloat,
    f: &mut Formatter,
    fmt: impl Fn(&Float, &mut Formatter) -> Result,
) -> Result {
    write_complex(
        f,
        &float_kind(&z.real),
        &float_kind(&z.imaginary),
        "i",
        "*i",
        |f| fmt(&z.real, f),
        |f| fmt(&z.imaginary, f),
    )
}

// Writes a [`ComplexFloat`] in any base, writing each part with `to_string`.
fn parts_to_string(z: &ComplexFloat, base: u8, to_string: impl Fn(&Float) -> String) -> String {
    let mut s = String::new();
    write_complex(
        &mut s,
        &float_kind(&z.real),
        &float_kind(&z.imaginary),
        finite_suffix(base),
        "*i",
        |s| s.write_str(&to_string(&z.real)),
        |s| s.write_str(&to_string(&z.imaginary)),
    )
    .unwrap();
    s
}

impl Display for ComplexFloat {
    /// Converts a [`ComplexFloat`] to a [`String`].
    ///
    /// The value is written as its real part followed by its imaginary part and `i`, as in
    /// `1.5-2.0i`, where each part is written as [`Float`]'s [`Display`] writes it. A part that is
    /// zero is left out, as in `1.5` and `-2.0i`; if both parts are zero, the result is `0.0`. Only
    /// a positive zero is left out: a negative zero is always written, so that the signs of zeros
    /// are not lost.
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
    /// use malachite_base::num::basic::traits::{I, NaN, NegativeZero, Zero};
    /// use malachite_float::{ComplexFloat, Float};
    ///
    /// let z = ComplexFloat {
    ///     real: Float::from(1.5),
    ///     imaginary: Float::from(-2),
    /// };
    /// assert_eq!(z.to_string(), "1.5-2.0i");
    /// assert_eq!(ComplexFloat::from(1.5).to_string(), "1.5");
    /// assert_eq!(ComplexFloat::ZERO.to_string(), "0.0");
    /// assert_eq!(ComplexFloat::I.to_string(), "1.0i");
    /// assert_eq!(ComplexFloat::NAN.to_string(), "NaN+NaN*i");
    ///
    /// let z = ComplexFloat {
    ///     real: Float::from(1.5),
    ///     imaginary: Float::NEGATIVE_ZERO,
    /// };
    /// assert_eq!(z.to_string(), "1.5-0.0i");
    /// ```
    #[inline]
    fn fmt(&self, f: &mut Formatter) -> Result {
        fmt_parts(self, f, Display::fmt)
    }
}

impl Debug for ComplexFloat {
    /// Converts a [`ComplexFloat`] to a [`String`].
    ///
    /// This is the same implementation as for [`Display`].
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
    /// use core::str::FromStr;
    /// use malachite_base::strings::ToDebugString;
    /// use malachite_float::ComplexFloat;
    ///
    /// let z = ComplexFloat::from_str("1.5-2.0i").unwrap();
    /// assert_eq!(z.to_debug_string(), "1.5-2.0i");
    /// ```
    #[inline]
    fn fmt(&self, f: &mut Formatter) -> Result {
        Display::fmt(self, f)
    }
}

impl LowerHex for ComplexFloat {
    /// Converts a [`ComplexFloat`] to a hexadecimal [`String`], using lowercase digits.
    ///
    /// The parts are written as [`Float`]'s [`LowerHex`] writes them, and arranged as in the
    /// [`Display`] implementation. Using the `#` format flag prepends a prefix to each part, after
    /// any sign.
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
    /// use malachite_float::ComplexFloat;
    ///
    /// let z = ComplexFloat::from_str("1.5-2.0i").unwrap();
    /// assert_eq!(format!("{z:x}"), "1.8-2.0i");
    /// assert_eq!(format!("{z:#x}"), "0x1.8-0x2.0i");
    /// ```
    #[inline]
    fn fmt(&self, f: &mut Formatter) -> Result {
        fmt_parts(self, f, LowerHex::fmt)
    }
}

impl UpperHex for ComplexFloat {
    /// Converts a [`ComplexFloat`] to a hexadecimal [`String`], using uppercase digits.
    ///
    /// The parts are written as [`Float`]'s [`UpperHex`] writes them, and arranged as in the
    /// [`Display`] implementation. Using the `#` format flag prepends a prefix to each part, after
    /// any sign.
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
    /// use malachite_float::ComplexFloat;
    ///
    /// let z = ComplexFloat::from_str("1.5-2.0i").unwrap();
    /// assert_eq!(format!("{z:X}"), "1.8-2.0i");
    /// assert_eq!(format!("{z:#X}"), "0x1.8-0x2.0i");
    /// ```
    #[inline]
    fn fmt(&self, f: &mut Formatter) -> Result {
        fmt_parts(self, f, UpperHex::fmt)
    }
}

impl Binary for ComplexFloat {
    /// Converts a [`ComplexFloat`] to a binary [`String`].
    ///
    /// The parts are written as [`Float`]'s [`Binary`] writes them, and arranged as in the
    /// [`Display`] implementation. Using the `#` format flag prepends a prefix to each part, after
    /// any sign.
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
    /// use malachite_float::ComplexFloat;
    ///
    /// let z = ComplexFloat::from_str("1.5-2.0i").unwrap();
    /// assert_eq!(format!("{z:b}"), "1.1-1.0E1i");
    /// assert_eq!(format!("{z:#b}"), "0b1.1-0b1.0E1i");
    /// ```
    #[inline]
    fn fmt(&self, f: &mut Formatter) -> Result {
        fmt_parts(self, f, Binary::fmt)
    }
}

impl Octal for ComplexFloat {
    /// Converts a [`ComplexFloat`] to an octal [`String`].
    ///
    /// The parts are written as [`Float`]'s [`Octal`] writes them, and arranged as in the
    /// [`Display`] implementation. Using the `#` format flag prepends a prefix to each part, after
    /// any sign.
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
    /// use malachite_float::ComplexFloat;
    ///
    /// let z = ComplexFloat::from_str("1.5-2.0i").unwrap();
    /// assert_eq!(format!("{z:o}"), "1.4-2.0i");
    /// assert_eq!(format!("{z:#o}"), "0o1.4-0o2.0i");
    /// ```
    #[inline]
    fn fmt(&self, f: &mut Formatter) -> Result {
        fmt_parts(self, f, Octal::fmt)
    }
}

impl ToStringBase for ComplexFloat {
    /// Converts a [`ComplexFloat`] to a [`String`] using a specified base.
    ///
    /// The parts are written as [`Float`]'s [`to_string_base`](ToStringBase::to_string_base) writes
    /// them, and arranged as in the [`Display`] implementation. From base 19 up, where `i` is a
    /// digit, every imaginary part is separated from the `i` by a `*`.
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
    /// use malachite_float::ComplexFloat;
    ///
    /// let z = ComplexFloat::from_str("1.5-2.0i").unwrap();
    /// assert_eq!(z.to_string_base(10), "1.5-2.0i");
    /// assert_eq!(z.to_string_base(2), "1.1-1.0E1i");
    /// assert_eq!(z.to_string_base(32), "1.g-2.0*i");
    /// ```
    #[inline]
    fn to_string_base(&self, base: u8) -> String {
        parts_to_string(self, base, |x| x.to_string_base(base))
    }

    /// Converts a [`ComplexFloat`] to a [`String`] using a specified base, with digits being
    /// uppercase.
    ///
    /// The parts are written as [`Float`]'s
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
    /// use malachite_float::ComplexFloat;
    ///
    /// let z = ComplexFloat::from_str("1.5-2.0i").unwrap();
    /// assert_eq!(z.to_string_base_upper(10), "1.5-2.0i");
    /// assert_eq!(z.to_string_base_upper(32), "1.G-2.0*i");
    /// ```
    #[inline]
    fn to_string_base_upper(&self, base: u8) -> String {
        parts_to_string(self, base, |x| x.to_string_base_upper(base))
    }
}

impl Display for ComparableComplexFloatRef<'_> {
    /// Converts a [`ComparableComplexFloatRef`] to a [`String`].
    ///
    /// The parts are written as [`ComparableFloatRef`]'s [`Display`] writes them, each followed by
    /// `#` and its precision if it has one, and arranged as in [`ComplexFloat`]'s [`Display`]
    /// implementation.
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
    /// use core::str::FromStr;
    /// use malachite_float::{ComparableComplexFloatRef, ComplexFloat};
    ///
    /// let z = ComplexFloat::from_str("1.5-2.0i").unwrap();
    /// assert_eq!(ComparableComplexFloatRef(&z).to_string(), "1.5#2-2.0#1i");
    /// ```
    #[inline]
    fn fmt(&self, f: &mut Formatter) -> Result {
        fmt_parts(self.0, f, |x, f| Display::fmt(&ComparableFloatRef(x), f))
    }
}

impl Display for ComparableComplexFloat {
    /// Converts a [`ComparableComplexFloat`] to a [`String`].
    ///
    /// The parts are written as [`ComparableFloatRef`]'s [`Display`] writes them, each followed by
    /// `#` and its precision if it has one, and arranged as in [`ComplexFloat`]'s [`Display`]
    /// implementation.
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
    /// use core::str::FromStr;
    /// use malachite_float::{ComparableComplexFloat, ComplexFloat};
    ///
    /// let z = ComplexFloat::from_str("1.5-2.0i").unwrap();
    /// assert_eq!(ComparableComplexFloat(z).to_string(), "1.5#2-2.0#1i");
    /// ```
    #[inline]
    fn fmt(&self, f: &mut Formatter) -> Result {
        Display::fmt(&self.as_ref(), f)
    }
}

impl Debug for ComparableComplexFloatRef<'_> {
    /// Converts a [`ComparableComplexFloatRef`] to a [`String`].
    ///
    /// The parts are written as [`ComparableFloatRef`]'s [`Debug`] writes them, each followed by
    /// `#` and its precision if it has one, and arranged as in [`ComplexFloat`]'s [`Display`]
    /// implementation.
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
    /// use core::str::FromStr;
    /// use malachite_base::strings::ToDebugString;
    /// use malachite_float::{ComparableComplexFloatRef, ComplexFloat};
    ///
    /// let z = ComplexFloat::from_str("1.5-2.0i").unwrap();
    /// assert_eq!(
    ///     ComparableComplexFloatRef(&z).to_debug_string(),
    ///     "1.5#2-2.0#1i"
    /// );
    /// ```
    #[inline]
    fn fmt(&self, f: &mut Formatter) -> Result {
        Display::fmt(self, f)
    }
}

impl Debug for ComparableComplexFloat {
    /// Converts a [`ComparableComplexFloat`] to a [`String`].
    ///
    /// The parts are written as [`ComparableFloatRef`]'s [`Debug`] writes them, each followed by
    /// `#` and its precision if it has one, and arranged as in [`ComplexFloat`]'s [`Display`]
    /// implementation.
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
    /// use core::str::FromStr;
    /// use malachite_base::strings::ToDebugString;
    /// use malachite_float::{ComparableComplexFloat, ComplexFloat};
    ///
    /// let z = ComplexFloat::from_str("1.5-2.0i").unwrap();
    /// assert_eq!(ComparableComplexFloat(z).to_debug_string(), "1.5#2-2.0#1i");
    /// ```
    #[inline]
    fn fmt(&self, f: &mut Formatter) -> Result {
        Debug::fmt(&self.as_ref(), f)
    }
}

impl LowerHex for ComparableComplexFloatRef<'_> {
    /// Converts a [`ComparableComplexFloatRef`] to a hexadecimal [`String`], using lowercase
    /// digits.
    ///
    /// The parts are written as [`ComparableFloatRef`]'s [`LowerHex`] writes them, each followed by
    /// `#` and its precision if it has one, and arranged as in [`ComplexFloat`]'s [`Display`]
    /// implementation.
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
    /// use malachite_float::{ComparableComplexFloatRef, ComplexFloat};
    ///
    /// let z = ComplexFloat::from_str("1.5-2.0i").unwrap();
    /// let x = ComparableComplexFloatRef(&z);
    /// assert_eq!(format!("{x:x}"), "1.8#2-2.0#1i");
    /// assert_eq!(format!("{x:#x}"), "0x1.8#2-0x2.0#1i");
    /// ```
    #[inline]
    fn fmt(&self, f: &mut Formatter) -> Result {
        fmt_parts(self.0, f, |x, f| LowerHex::fmt(&ComparableFloatRef(x), f))
    }
}

impl LowerHex for ComparableComplexFloat {
    /// Converts a [`ComparableComplexFloat`] to a hexadecimal [`String`], using lowercase digits.
    ///
    /// The parts are written as [`ComparableFloatRef`]'s [`LowerHex`] writes them, each followed by
    /// `#` and its precision if it has one, and arranged as in [`ComplexFloat`]'s [`Display`]
    /// implementation.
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
    /// use malachite_float::{ComparableComplexFloat, ComplexFloat};
    ///
    /// let z = ComplexFloat::from_str("1.5-2.0i").unwrap();
    /// let x = ComparableComplexFloat(z);
    /// assert_eq!(format!("{x:x}"), "1.8#2-2.0#1i");
    /// assert_eq!(format!("{x:#x}"), "0x1.8#2-0x2.0#1i");
    /// ```
    #[inline]
    fn fmt(&self, f: &mut Formatter) -> Result {
        LowerHex::fmt(&self.as_ref(), f)
    }
}

impl UpperHex for ComparableComplexFloatRef<'_> {
    /// Converts a [`ComparableComplexFloatRef`] to a hexadecimal [`String`], using uppercase
    /// digits.
    ///
    /// The parts are written as [`ComparableFloatRef`]'s [`UpperHex`] writes them, each followed by
    /// `#` and its precision if it has one, and arranged as in [`ComplexFloat`]'s [`Display`]
    /// implementation.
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
    /// use malachite_float::{ComparableComplexFloatRef, ComplexFloat};
    ///
    /// let z = ComplexFloat::from_str("1.5-2.0i").unwrap();
    /// let x = ComparableComplexFloatRef(&z);
    /// assert_eq!(format!("{x:X}"), "1.8#2-2.0#1i");
    /// assert_eq!(format!("{x:#X}"), "0x1.8#2-0x2.0#1i");
    /// ```
    #[inline]
    fn fmt(&self, f: &mut Formatter) -> Result {
        fmt_parts(self.0, f, |x, f| UpperHex::fmt(&ComparableFloatRef(x), f))
    }
}

impl UpperHex for ComparableComplexFloat {
    /// Converts a [`ComparableComplexFloat`] to a hexadecimal [`String`], using uppercase digits.
    ///
    /// The parts are written as [`ComparableFloatRef`]'s [`UpperHex`] writes them, each followed by
    /// `#` and its precision if it has one, and arranged as in [`ComplexFloat`]'s [`Display`]
    /// implementation.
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
    /// use malachite_float::{ComparableComplexFloat, ComplexFloat};
    ///
    /// let z = ComplexFloat::from_str("1.5-2.0i").unwrap();
    /// let x = ComparableComplexFloat(z);
    /// assert_eq!(format!("{x:X}"), "1.8#2-2.0#1i");
    /// assert_eq!(format!("{x:#X}"), "0x1.8#2-0x2.0#1i");
    /// ```
    #[inline]
    fn fmt(&self, f: &mut Formatter) -> Result {
        UpperHex::fmt(&self.as_ref(), f)
    }
}

impl Binary for ComparableComplexFloatRef<'_> {
    /// Converts a [`ComparableComplexFloatRef`] to a binary [`String`].
    ///
    /// The parts are written as [`ComparableFloatRef`]'s [`Binary`] writes them, each followed by
    /// `#` and its precision if it has one, and arranged as in [`ComplexFloat`]'s [`Display`]
    /// implementation.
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
    /// use malachite_float::{ComparableComplexFloatRef, ComplexFloat};
    ///
    /// let z = ComplexFloat::from_str("1.5-2.0i").unwrap();
    /// let x = ComparableComplexFloatRef(&z);
    /// assert_eq!(format!("{x:b}"), "1.1#2-1.0E1#1i");
    /// assert_eq!(format!("{x:#b}"), "0b1.1#2-0b1.0E1#1i");
    /// ```
    #[inline]
    fn fmt(&self, f: &mut Formatter) -> Result {
        fmt_parts(self.0, f, |x, f| Binary::fmt(&ComparableFloatRef(x), f))
    }
}

impl Binary for ComparableComplexFloat {
    /// Converts a [`ComparableComplexFloat`] to a binary [`String`].
    ///
    /// The parts are written as [`ComparableFloatRef`]'s [`Binary`] writes them, each followed by
    /// `#` and its precision if it has one, and arranged as in [`ComplexFloat`]'s [`Display`]
    /// implementation.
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
    /// use malachite_float::{ComparableComplexFloat, ComplexFloat};
    ///
    /// let z = ComplexFloat::from_str("1.5-2.0i").unwrap();
    /// let x = ComparableComplexFloat(z);
    /// assert_eq!(format!("{x:b}"), "1.1#2-1.0E1#1i");
    /// assert_eq!(format!("{x:#b}"), "0b1.1#2-0b1.0E1#1i");
    /// ```
    #[inline]
    fn fmt(&self, f: &mut Formatter) -> Result {
        Binary::fmt(&self.as_ref(), f)
    }
}

impl Octal for ComparableComplexFloatRef<'_> {
    /// Converts a [`ComparableComplexFloatRef`] to an octal [`String`].
    ///
    /// The parts are written as [`ComparableFloatRef`]'s [`Octal`] writes them, each followed by
    /// `#` and its precision if it has one, and arranged as in [`ComplexFloat`]'s [`Display`]
    /// implementation.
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
    /// use malachite_float::{ComparableComplexFloatRef, ComplexFloat};
    ///
    /// let z = ComplexFloat::from_str("1.5-2.0i").unwrap();
    /// let x = ComparableComplexFloatRef(&z);
    /// assert_eq!(format!("{x:o}"), "1.4#2-2.0#1i");
    /// assert_eq!(format!("{x:#o}"), "0o1.4#2-0o2.0#1i");
    /// ```
    #[inline]
    fn fmt(&self, f: &mut Formatter) -> Result {
        fmt_parts(self.0, f, |x, f| Octal::fmt(&ComparableFloatRef(x), f))
    }
}

impl Octal for ComparableComplexFloat {
    /// Converts a [`ComparableComplexFloat`] to an octal [`String`].
    ///
    /// The parts are written as [`ComparableFloatRef`]'s [`Octal`] writes them, each followed by
    /// `#` and its precision if it has one, and arranged as in [`ComplexFloat`]'s [`Display`]
    /// implementation.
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
    /// use malachite_float::{ComparableComplexFloat, ComplexFloat};
    ///
    /// let z = ComplexFloat::from_str("1.5-2.0i").unwrap();
    /// let x = ComparableComplexFloat(z);
    /// assert_eq!(format!("{x:o}"), "1.4#2-2.0#1i");
    /// assert_eq!(format!("{x:#o}"), "0o1.4#2-0o2.0#1i");
    /// ```
    #[inline]
    fn fmt(&self, f: &mut Formatter) -> Result {
        Octal::fmt(&self.as_ref(), f)
    }
}
