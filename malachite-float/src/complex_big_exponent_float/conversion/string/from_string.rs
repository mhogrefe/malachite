// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::complex_float::conversion::string::from_string::parse_complex;
use crate::{BigExponentFloat, ComplexBigExponentFloat};
use core::str::FromStr;
use malachite_base::num::basic::traits::Zero;
use malachite_base::num::conversion::traits::FromStringBase;

impl FromStringBase for ComplexBigExponentFloat {
    /// Converts a string, in a specified base, to a [`ComplexBigExponentFloat`].
    ///
    /// The string is a real part, an imaginary part followed by `i` or `*i`, or both, with a `+` or
    /// `-` between them; whitespace is not allowed. A missing part is zero. Each part is parsed by
    /// [`BigExponentFloat`]'s [`from_string_base`](FromStringBase::from_string_base), so an
    /// imaginary part may be `NaN` or infinite, and an imaginary part without a coefficient, as in
    /// `i` and `1.5-i`, is 1 or -1. From base 19 up, where `i` is a digit, `*i` must be used.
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
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let s = |base, s| ComplexBigExponentFloat::from_string_base(base, s).map(|z| z.to_string());
    /// assert_eq!(s(10, "1.5-2.0i").as_deref(), Some("1.5-2.0i"));
    /// assert_eq!(s(16, "0x1.8-0x2.0i").as_deref(), Some("1.5-2.0i"));
    /// assert_eq!(s(32, "1.g-2.0*i").as_deref(), Some("1.5-2.0i"));
    /// assert_eq!(s(10, "NaN-Infinity*i").as_deref(), Some("NaN-Infinity*i"));
    ///
    /// assert_eq!(s(10, "1.5 - 2.0i"), None);
    /// assert_eq!(s(10, "2.0i+1.5"), None);
    /// ```
    fn from_string_base(base: u8, s: &str) -> Option<Self> {
        let (real, imaginary) =
            parse_complex(base, s, |t| BigExponentFloat::from_string_base(base, t))?;
        Some(Self {
            real: real.unwrap_or(BigExponentFloat::ZERO),
            imaginary: imaginary.unwrap_or(BigExponentFloat::ZERO),
        })
    }
}

impl FromStr for ComplexBigExponentFloat {
    type Err = ();

    /// Converts a string to a [`ComplexBigExponentFloat`].
    ///
    /// This is [`from_string_base`](ComplexBigExponentFloat::from_string_base) in base 10, so it
    /// reads what [`Display`](core::fmt::Display) writes.
    ///
    /// The precision of each part is inferred from its digits, and the part is rounded to nearest,
    /// so the result is in general only close to the value that was written.
    /// [`Debug`](core::fmt::Debug)'s hexadecimal output, which
    /// [`from_string_base`](ComplexBigExponentFloat::from_string_base) reads in base 16, gives an
    /// exact round trip.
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
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let z = ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap();
    /// assert_eq!(z.to_string(), "1.5-2.0i");
    ///
    /// assert_eq!(
    ///     ComplexBigExponentFloat::from_str("i").unwrap().to_string(),
    ///     "1.0i"
    /// );
    /// assert!(ComplexBigExponentFloat::from_str("abc").is_err());
    /// ```
    #[inline]
    fn from_str(s: &str) -> Result<Self, ()> {
        Self::from_string_base(10, s).ok_or(())
    }
}
