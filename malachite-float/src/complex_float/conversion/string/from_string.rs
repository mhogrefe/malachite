// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::{ComparableComplexFloat, ComplexFloat, Float};
use core::str::FromStr;
use malachite_base::num::basic::traits::Zero;
use malachite_base::num::conversion::traits::FromStringBase;

// Whether the sign at index `i` of `s` belongs to an exponent, rather than joining the two parts of
// a complex number. An exponent's sign follows `e` or `E`. From base 15 up, those are also digits,
// so that a real part may end with one. Then the sign belongs to an exponent if the decimal digits
// that follow it end the part: the parts that are written always have a point, and exponents never
// do.
fn is_exponent_sign(s: &str, i: usize, base: u8) -> bool {
    if !s[..i].ends_with(['e', 'E']) {
        return false;
    }
    if base < 15 {
        return true;
    }
    let rest = &s[i + 1..];
    let after = rest.trim_start_matches(|c: char| c.is_ascii_digit());
    after.len() < rest.len() && (after.is_empty() || after.starts_with(['+', '-', '#']))
}

// Splits a string that represents a complex number into its real and imaginary parts, either of
// which may be missing, and parses them with `parse`. An imaginary part without a coefficient, as
// in `i` and `1-i`, is 1 or -1.
pub(crate) fn parse_complex<T>(
    base: u8,
    s: &str,
    parse: impl Fn(&str) -> Option<T>,
) -> Option<(Option<T>, Option<T>)> {
    let body = if let Some(body) = s.strip_suffix("*i") {
        if body.is_empty() || body.ends_with(['+', '-']) {
            return None;
        }
        body
    } else if base < 19
        && let Some(body) = s.strip_suffix('i')
    {
        body
    } else {
        return Some((Some(parse(s)?), None));
    };
    // The sign that joins the parts is the last one that does not belong to an exponent, unless it
    // starts the string, in which case it is the imaginary part's own.
    let join = body
        .char_indices()
        .rev()
        .find(|&(i, c)| (c == '+' || c == '-') && !is_exponent_sign(body, i, base))
        .map_or(0, |(i, _)| i);
    let (real, imaginary) = body.split_at(join);
    let imaginary = match imaginary {
        "" | "+" => parse("1"),
        "-" => parse("-1"),
        _ if real.is_empty() => parse(imaginary),
        _ => parse(imaginary.strip_prefix('+').unwrap_or(imaginary)),
    }?;
    Some((
        if real.is_empty() {
            None
        } else {
            Some(parse(real)?)
        },
        Some(imaginary),
    ))
}

impl FromStringBase for ComplexFloat {
    /// Converts a string, in a specified base, to a [`ComplexFloat`].
    ///
    /// The string is a real part, an imaginary part followed by `i` or `*i`, or both, with a `+` or
    /// `-` between them; whitespace is not allowed. A missing part is zero. Each part is parsed by
    /// [`Float`]'s [`from_string_base`](FromStringBase::from_string_base), so an imaginary part may
    /// be `NaN` or infinite, and an imaginary part without a coefficient, as in `i` and `1.5-i`, is
    /// 1 or -1. From base 19 up, where `i` is a digit, `*i` must be used.
    ///
    /// From base 15 up, where `e` is a digit, `e+` or `e-` followed by decimal digits that end the
    /// part is read as an exponent, so that in base 16 `1e+2i` is $256i$. This does not affect the
    /// strings that [`ToStringBase`](malachite_base::num::conversion::traits::ToStringBase) writes,
    /// whose parts always have a point.
    ///
    /// If the string is not valid, `None` is returned.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `s.len()`.
    ///
    /// # Panics
    /// Panics if `base` is less than 2 or greater than 36.
    /// # Examples
    /// ```
    /// use malachite_base::num::conversion::traits::FromStringBase;
    /// use malachite_float::ComplexFloat;
    ///
    /// let s = |base, s| ComplexFloat::from_string_base(base, s).map(|z| z.to_string());
    /// assert_eq!(s(10, "1.5-2.0i").as_deref(), Some("1.5-2.0i"));
    /// assert_eq!(s(16, "0x1.8-0x2.0i").as_deref(), Some("1.5-2.0i"));
    /// assert_eq!(s(32, "1.g-2.0*i").as_deref(), Some("1.5-2.0i"));
    /// assert_eq!(s(10, "NaN-Infinity*i").as_deref(), Some("NaN-Infinity*i"));
    ///
    /// assert_eq!(s(10, "1.5 - 2.0i"), None);
    /// assert_eq!(s(10, "2.0i+1.5"), None);
    /// ```
    fn from_string_base(base: u8, s: &str) -> Option<Self> {
        let (real, imaginary) = parse_complex(base, s, |t| Float::from_string_base(base, t))?;
        Some(Self {
            real: real.unwrap_or(Float::ZERO),
            imaginary: imaginary.unwrap_or(Float::ZERO),
        })
    }
}

impl FromStr for ComplexFloat {
    type Err = ();

    /// Converts a string to a [`ComplexFloat`].
    ///
    /// This is [`from_string_base`](ComplexFloat::from_string_base) in base 10, so it reads what
    /// [`Display`](core::fmt::Display) writes.
    ///
    /// Without a `#` suffix, which [`ComparableComplexFloat`]'s [`Display`](core::fmt::Display)
    /// adds, the precision of each part is inferred from its digits.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `s.len()`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    ///
    /// let z = ComplexFloat::from_str("1.5-2.0i").unwrap();
    /// assert_eq!(z.to_string(), "1.5-2.0i");
    ///
    /// assert_eq!(ComplexFloat::from_str("i").unwrap().to_string(), "1.0i");
    /// assert!(ComplexFloat::from_str("abc").is_err());
    /// ```
    #[inline]
    fn from_str(s: &str) -> Result<Self, ()> {
        Self::from_string_base(10, s).ok_or(())
    }
}

impl FromStr for ComparableComplexFloat {
    type Err = ();

    /// Converts a string to a [`ComparableComplexFloat`].
    ///
    /// This is [`ComplexFloat`]'s [`FromStr`] with the result wrapped, so it accepts exactly the
    /// same strings. It is the inverse of [`ComparableComplexFloat`]'s
    /// [`Display`](core::fmt::Display), which writes the precisions, so that the round trip
    /// preserves them.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `s.len()`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::{ComparableComplexFloat, ComplexFloat};
    ///
    /// let z = ComparableComplexFloat(ComplexFloat::from_str("1.5-2.0i").unwrap());
    /// assert_eq!(z.to_string(), "1.5#2-2.0#1i");
    /// assert_eq!(ComparableComplexFloat::from_str(&z.to_string()).unwrap(), z);
    /// ```
    #[inline]
    fn from_str(s: &str) -> Result<Self, ()> {
        ComplexFloat::from_str(s).map(Self)
    }
}
