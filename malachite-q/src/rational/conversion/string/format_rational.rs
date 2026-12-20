// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::rational::Rational;
use alloc::string::String;
use malachite_base::strings::gmp_format::{GmpConversionSpec, GmpFormatArg};
use malachite_nz::natural::conversion::string::format_natural::format_gmp_integer_spec;

impl GmpFormatArg for Rational {
    /// Formats a [`Rational`] according to a single parsed conversion specification, which must be
    /// a `%Q` conversion, for strict compatibility with GMP's `gmp_printf` family. This is what
    /// [`gmp_format_str`](GmpFormatArg::gmp_format_str) and
    /// [`gmp_format`](malachite_base::strings::gmp_format::gmp_format) call for each conversion
    /// that a [`Rational`] fills.
    ///
    /// A conversion of a [`Rational`] is written `%[flags][width][.precision]Q[conv]`. The value is
    /// written as the numerator's digits, and, unless the denominator is 1, a slash and the
    /// denominator's digits, as with `mpq_get_str`. The pieces are:
    /// - **flags**: any of `-` (left-justify within the field), `+` (always show a sign), space
    ///   (show a space before a nonnegative value), `#` (alternate form: prefix hexadecimal output
    ///   with `0x` or `0X` and octal output with `0`, on the numerator and on the denominator,
    ///   unless the respective digits already begin with a zero), and `0` (pad the field with
    ///   leading zeros). The `'` flag is accepted but, as in GMP, has no effect on GMP types.
    /// - **width**: the minimum field width, as a decimal integer; the numerator, slash, and
    ///   denominator are justified as a unit.
    /// - **precision**: following a `.`, a minimum digit count; GMP documents the influence of the
    ///   precision on a rational as undefined, and this function reproduces what its code does,
    ///   padding the numerator with leading zeros until the whole string, slash and denominator
    ///   included, reaches the precision.
    /// - **`Q`**: marks the argument as a multiple-precision rational (GMP's type character).
    /// - **conv**: the conversion — `d`, `i`, or `u` (decimal; all three are the same, and a
    ///   negative value keeps its sign under every conversion), `o` (octal), or `x`/`X`
    ///   (lowercase/uppercase hexadecimal).
    ///
    /// A negative value is written as a `-` followed by the absolute value, and with the `#` flag
    /// the sign precedes the numerator's base prefix, as in `-0xff/0x10`.
    ///
    /// The flags, width, and precision follow GMP's rules rather than C's, as listed in full for
    /// `Natural`'s `GmpFormatArg` implementation: among them, `-` does not cancel `0`, a precision
    /// does not cancel `0`, the last of `+` and space applies, and a `.` with no number is the
    /// default precision.
    ///
    /// Returns [`None`] when the specification is not a `%Q` conversion. For the format strings
    /// that [`gmp_format_str`](GmpFormatArg::gmp_format_str) accepts, see its documentation.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(self.significant_bits(), p,
    /// w)`, with `p` and `w` the precision and field width of the specification.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::strings::gmp_format::GmpFormatArg;
    /// use malachite_q::Rational;
    ///
    /// let x = Rational::from_signeds(255, 16);
    /// assert_eq!(x.gmp_format_str("%Qd"), Some("255/16".to_string()));
    /// assert_eq!(x.gmp_format_str("%#Qx"), Some("0xff/0x10".to_string()));
    /// assert_eq!(x.gmp_format_str("%10Qd"), Some("    255/16".to_string()));
    /// assert_eq!((-&x).gmp_format_str("%Qd"), Some("-255/16".to_string()));
    ///
    /// // a denominator of 1 is omitted, as with `mpq_get_str`
    /// assert_eq!(
    ///     Rational::from(255).gmp_format_str("%Qd"),
    ///     Some("255".to_string())
    /// );
    ///
    /// // invalid or unsupported format strings
    /// let x = Rational::from_signeds(255, 16);
    /// assert_eq!(x.gmp_format_str("%Zd"), None);
    /// assert_eq!(x.gmp_format_str("%*Qd"), None);
    /// assert_eq!(x.gmp_format_str("%Qd %Qd"), None);
    ///
    /// // as one of several values
    /// assert_eq!(
    ///     malachite_base::gmp_format!("%Qd of them", Rational::from_signeds(255, 16)),
    ///     Some("255/16 of them".to_string())
    /// );
    /// ```
    ///
    /// This is `__gmp_doprnt_integer` from `printf/doprnti.c`, GMP 6.3.0, together with the
    /// `mpq_get_str` call from the `Q` argument case of `__gmp_doprnt`.
    fn gmp_format(&self, spec: &GmpConversionSpec) -> Option<String> {
        if spec.type_chr != b'Q' {
            return None;
        }
        let den = self.denominator_ref();
        format_gmp_integer_spec(
            *self < 0u32,
            self.numerator_ref(),
            if *den == 1u32 { None } else { Some(den) },
            spec,
        )
    }
}
