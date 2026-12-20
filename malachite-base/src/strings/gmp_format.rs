// Copyright © 2026 Mikhail Hogrefe
//
// Uses code adapted from the GNU MP Library.
//
//      Copyright © 1993-2019 Free Software Foundation, Inc.
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::num::basic::integers::PrimitiveInt;
use crate::num::conversion::traits::{ToStringBase, WrappingFrom};
use crate::num::logic::traits::BitAccess;
use crate::num::modular::traits::{ModPowerOf2, ModPowerOf2Assign};
use alloc::string::String;
use alloc::vec::Vec;
use core::cmp::max;

/// A single parsed `printf`-style conversion specification, as GMP's and MPFR's formatted-output
/// functions understand them: `% [flags] [width] [.precision] [type] [rounding] conv`.
///
/// The struct is purely syntactic: it records what was written, and each [`GmpFormatArg`]
/// implementation applies its own library's interpretation. In particular:
/// - `sign` is the *last* `+` or space flag written (or 0 for neither), which is what GMP's own
///   types use, while `plus` and `space` record whether each flag appeared at all, which is what
///   the C conversions need (`+` overrides space in C, regardless of order).
/// - `prec` is [`None`] when no precision was written, and `Some(-1)` for a `.` with no digits,
///   which GMP reads as "all necessary digits" and C and MPFR read as 0.
/// - `type_chr` is the type or length-modifier character (`Z`, `Q`, `R`, `l`, `h`, and so on, or 0
///   for none), with `type_doubled` distinguishing `hh` and `ll`. As in GMP's parser, a later type
///   character overwrites an earlier one.
/// - `rnd_chr` is MPFR's rounding character, only ever set directly after an `R`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GmpConversionSpec {
    pub sign: u8,
    pub plus: bool,
    pub space: bool,
    pub alt: bool,
    pub left: bool,
    pub group: bool,
    pub fill: u8,
    pub width: i64,
    pub prec: Option<i64>,
    pub type_chr: u8,
    pub type_doubled: bool,
    pub rnd_chr: u8,
    pub conv: u8,
}

// Reads a run of decimal digits (the first of which is `c`) from the front of `fmt`, returning the
// value and the unconsumed tail. GMP stores widths and precisions in a C `int`, so values beyond
// `i32::MAX` cannot be expressed in a format string and are rejected.
fn read_digits(c: u8, mut fmt: &[u8]) -> Option<(i64, &[u8])> {
    let mut n = i64::from(c - b'0');
    while let Some((&d, tail)) = fmt.split_first()
        && d.is_ascii_digit()
    {
        n = n.checked_mul(10)?.checked_add(i64::from(d - b'0'))?;
        fmt = tail;
    }
    if n > const { i32::MAX as i64 } {
        return None;
    }
    Some((n, fmt))
}

/// Parses a single conversion specification, starting just after the `%`, and returns it along with
/// the unconsumed tail. `star` supplies the value of a `*` field width or precision, from the
/// argument list; it may fail, and a caller with no argument list simply passes `&mut || None`.
///
/// The parser mirrors GMP's single-pass structure, including its quirks: flags may appear after the
/// width, a later `+` or space flag overwrites the `sign` of an earlier one, a later type character
/// overwrites an earlier one, and a `-` flag does not reset the `0` flag's fill character. A
/// negative `*` width means left justification, and a negative `*` precision is treated as 0.
/// Returns [`None`] if a width or precision overflows the range of a C `int` (beyond which GMP
/// cannot express them), if `star` fails, or on a character with no role in a conversion
/// specification.
///
/// # Worst-case complexity
/// $T(n) = O(n)$
///
/// $M(n) = O(1)$
///
/// where $T$ is time, $M$ is additional memory, and $n$ is `fmt.len()`.
///
/// # Examples
/// ```
/// use malachite_base::strings::gmp_format::parse_gmp_conversion_spec;
///
/// let (spec, rest) = parse_gmp_conversion_spec(b"+8.3Zd tail", &mut || None).unwrap();
/// assert_eq!(spec.sign, b'+');
/// assert_eq!(spec.width, 8);
/// assert_eq!(spec.prec, Some(3));
/// assert_eq!(spec.type_chr, b'Z');
/// assert_eq!(spec.conv, b'd');
/// assert_eq!(rest, b" tail");
/// ```
///
/// This is the format-parsing loop of `__gmp_doprnt` from `printf/doprnt.c`, GMP 6.3.0, with MPFR's
/// `R` type and rounding characters from `vasprintf.c`, MPFR 4.2.2.
pub fn parse_gmp_conversion_spec<'a>(
    mut fmt: &'a [u8],
    star: &mut dyn FnMut() -> Option<i64>,
) -> Option<(GmpConversionSpec, &'a [u8])> {
    let mut spec = GmpConversionSpec {
        sign: 0,
        plus: false,
        space: false,
        alt: false,
        left: false,
        group: false,
        fill: b' ',
        width: 0,
        prec: None,
        type_chr: 0,
        type_doubled: false,
        rnd_chr: 0,
        conv: 0,
    };
    let mut in_width = true;
    loop {
        let (&c, tail) = fmt.split_first()?;
        fmt = tail;
        match c {
            b'#' => spec.alt = true,
            b'\'' => spec.group = true,
            b'+' => {
                spec.plus = true;
                spec.sign = c;
            }
            b' ' => {
                spec.space = true;
                spec.sign = c;
            }
            b'-' => spec.left = true,
            b'0' => {
                if in_width {
                    // in the width field, `0` is a flag setting the fill
                    spec.fill = b'0';
                } else {
                    spec.prec = Some(0);
                }
            }
            b'1'..=b'9' => {
                let (n, tail) = read_digits(c, fmt)?;
                fmt = tail;
                if in_width {
                    spec.width = n;
                } else {
                    spec.prec = Some(n);
                }
            }
            b'.' => {
                // `.` alone is `Some(-1)`; any following digits overwrite it
                spec.prec = Some(-1);
                in_width = false;
            }
            b'*' => {
                let n = star()?;
                if n.unsigned_abs() > const { i32::MAX as u64 } {
                    return None;
                }
                if in_width {
                    spec.width = if n < 0 {
                        // a negative width means left justification
                        spec.left = true;
                        -n
                    } else {
                        n
                    };
                } else {
                    // a negative precision is not allowed
                    spec.prec = Some(max(0, n));
                }
            }
            b'h' | b'l' => {
                spec.type_chr = c;
                spec.type_doubled = false;
                if let Some((&d, tail)) = fmt.split_first()
                    && d == c
                {
                    spec.type_doubled = true;
                    fmt = tail;
                }
            }
            b'j' | b'q' | b't' | b'z' | b'L' | b'Q' | b'M' | b'N' | b'Z' | b'P' => {
                spec.type_chr = c;
                spec.type_doubled = false;
            }
            b'R' => {
                spec.type_chr = c;
                spec.type_doubled = false;
                // MPFR's rounding character comes directly after the `R`; `*`, which in C fetches
                // the mode from the argument list, is not supported
                if let Some((&d, tail)) = fmt.split_first() {
                    match d {
                        b'N' | b'D' | b'U' | b'Y' | b'Z' => {
                            spec.rnd_chr = d;
                            fmt = tail;
                        }
                        b'*' => return None,
                        _ => {}
                    }
                }
            }
            b'F' => {
                if spec.type_chr == b'R' {
                    // after an `R`, `F` is MPFR's uppercase fixed-point conversion
                    spec.conv = c;
                    return Some((spec, fmt));
                }
                // elsewhere it is GMP's `mpf_t` type character
                spec.type_chr = c;
                spec.type_doubled = false;
            }
            b'd' | b'i' | b'u' | b'o' | b'x' | b'X' | b'e' | b'E' | b'f' | b'g' | b'G' | b'a'
            | b'A' | b'b' | b'c' | b's' | b'p' | b'n' | b'm' => {
                spec.conv = c;
                return Some((spec, fmt));
            }
            _ => return None,
        }
    }
}

/// A value that can be consumed by a conversion of a GMP-style format string; see [`gmp_format`].
///
/// Each implementation accepts the conversions its library counterpart would: `Natural` and
/// `Integer` take `%Z` integer conversions, `Rational` takes `%Q`, `Float` takes `%R`, primitive
/// integers take the plain C integer conversions (and `%c`), [`char`] takes `%c`, and strings take
/// `%s`. [`gmp_format`](GmpFormatArg::gmp_format) returns the formatted piece, or [`None`] when the
/// specification does not apply to the value's type.
pub trait GmpFormatArg {
    /// Formats this value according to a single parsed conversion specification, or returns
    /// [`None`] when the specification does not apply to this type.
    fn gmp_format(&self, spec: &GmpConversionSpec) -> Option<String>;

    /// The integer consumed by a `*` field width or precision, when this value is a primitive
    /// integer that fits in an `i64`.
    fn printf_int(&self) -> Option<i64> {
        None
    }

    /// Formats this value according to a GMP-style `printf` format string containing exactly one
    /// conversion specification, which this value fills.
    ///
    /// Literal text around the conversion is copied, and `%%` is a literal `%`. The conversions
    /// this value accepts depend on its type, as for [`gmp_format`]: `%Z` integer conversions for
    /// `Natural` and `Integer`, `%Q` for `Rational`, `%R` float conversions for `Float`, the plain
    /// C integer conversions (and `%c`) for primitive integers, `%c` for [`char`], and `%s` for
    /// strings. Each type's [`gmp_format`](GmpFormatArg::gmp_format) documents its conversions.
    ///
    /// Returns [`None`] if the format string contains no conversion or more than one, if the
    /// conversion does not apply to this value's type, if it uses `*` for the field width or
    /// precision (which would need a second value), or if it requests a width or precision beyond
    /// `i32::MAX` (the range of the C `int` GMP itself stores them in).
    ///
    /// # Worst-case complexity
    /// Same as the time and additional memory complexity of this type's
    /// [`gmp_format`](GmpFormatArg::gmp_format) for the conversion, plus time and additional memory
    /// linear in `fmt.len()`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::strings::gmp_format::GmpFormatArg;
    ///
    /// assert_eq!(255u32.gmp_format_str("%#x"), Some("0xff".to_string()));
    /// assert_eq!(
    ///     255u32.gmp_format_str("[%8d]"),
    ///     Some("[     255]".to_string())
    /// );
    /// assert_eq!(300u32.gmp_format_str("%hhd"), Some("44".to_string()));
    /// assert_eq!('x'.gmp_format_str("100%% %c"), Some("100% x".to_string()));
    /// assert_eq!("hi".gmp_format_str("%-4s|"), Some("hi  |".to_string()));
    ///
    /// // no conversion, two conversions, a conversion of another type, and a `*` width
    /// assert_eq!(255u32.gmp_format_str("255"), None);
    /// assert_eq!(255u32.gmp_format_str("%d %d"), None);
    /// assert_eq!(255u32.gmp_format_str("%s"), None);
    /// assert_eq!(255u32.gmp_format_str("%*d"), None);
    /// ```
    ///
    /// This is `gmp_snprintf` from `printf/snprintf.c`, GMP 6.3.0, or `mpfr_snprintf` from
    /// `vasprintf.c`, MPFR 4.2.2, where the format string contains a single conversion and the
    /// buffer is always large enough.
    fn gmp_format_str(&self, fmt: &str) -> Option<String> {
        let bytes = fmt.as_bytes();
        let mut out = Vec::new();
        let mut i = 0;
        let mut converted = false;
        while i < bytes.len() {
            if bytes[i] == b'%' {
                if bytes.get(i + 1) == Some(&b'%') {
                    out.push(b'%');
                    i += 2;
                    continue;
                }
                // with a single value there is nothing for a `*` to draw from
                let (spec, rest) = parse_gmp_conversion_spec(&bytes[i + 1..], &mut || None)?;
                if converted {
                    return None;
                }
                converted = true;
                out.extend_from_slice(self.gmp_format(&spec)?.as_bytes());
                i = bytes.len() - rest.len();
            } else {
                out.push(bytes[i]);
                i += 1;
            }
        }
        if !converted {
            return None;
        }
        // Literal text is copied byte-for-byte from the input `&str` and the conversion's output is
        // a `String`, so the output is valid UTF-8.
        String::from_utf8(out).ok()
    }
}

// Appends `n` copies of `fill` to `out`.
fn pad(out: &mut Vec<u8>, fill: u8, n: usize) {
    out.resize(out.len() + n, fill);
}

// Applies the field width of `spec` to the already-rendered `body`, left- or right-justifying it.
// Used by the conversions whose zero-fill handling is trivial (`%c`, `%s`): the fill is always a
// space, as in C.
fn justify(body: &[u8], spec: &GmpConversionSpec) -> Option<String> {
    let width = usize::try_from(spec.width).unwrap_or(0);
    let padding = width.saturating_sub(body.len());
    let mut out = Vec::with_capacity(body.len() + padding);
    if !spec.left {
        pad(&mut out, b' ', padding);
    }
    out.extend_from_slice(body);
    if spec.left {
        pad(&mut out, b' ', padding);
    }
    // `body` comes from a `str` or is ASCII
    String::from_utf8(out).ok()
}

// Whether `spec` is an integer conversion with no type character or with a C length modifier.
const fn is_c_integer_spec(spec: &GmpConversionSpec) -> bool {
    matches!(spec.conv, b'd' | b'i' | b'u' | b'o' | b'x' | b'X')
        && matches!(
            spec.type_chr,
            0 | b'h' | b'l' | b'j' | b'q' | b't' | b'z' | b'L'
        )
}

// Formats a primitive integer with sign `neg` and absolute-value digits produced by `to_base`,
// following the C `printf` rules: the `+` and space flags apply only to the signed conversions, `d`
// and `i`, and `+` overrides the space flag; the `0` flag is ignored with left justification or an
// explicit precision; the `#` flag's `0x` prefix is applied only to a nonzero value, and its octal
// `0` only when the digits do not already begin with a zero; and a zero value with a precision of 0
// produces no digits. In the C locale the `'` flag groups nothing, so it is accepted and ignored.
//
// This is the behavior `gmp_printf` gets by handing the standard conversions to the C library.
fn format_c_integer(
    neg: bool,
    to_base: &dyn Fn(u8, bool) -> String,
    spec: &GmpConversionSpec,
) -> Option<String> {
    if !is_c_integer_spec(spec) {
        return None;
    }
    let digits = match spec.conv {
        b'o' => to_base(8, false),
        b'x' => to_base(16, false),
        b'X' => to_base(16, true),
        _ => to_base(10, false),
    };
    let mut s = digits.as_bytes();
    let signed = matches!(spec.conv, b'd' | b'i');
    let sign = if neg {
        b'-'
    } else if signed && spec.plus {
        b'+'
    } else if signed && spec.space {
        b' '
    } else {
        0
    };
    let sign_len = usize::from(sign != 0);
    // C reads a `.` with no digits (`Some(-1)`) as a precision of 0
    let prec = spec.prec.map_or(-1, |p| max(0, p));
    let zero = s == b"0";
    if prec == 0 && zero {
        s = b"";
    }
    let zeros = usize::try_from(max(0, prec - i64::try_from(s.len()).ok()?)).ok()?;
    // The # flag gives a nonzero hexadecimal value a 0x or 0X prefix, and makes an octal value's
    // first digit 0, adding one only if the digits, after the precision's zeros, don't already
    // begin with one
    let showbase: &[u8] = match spec.conv {
        _ if !spec.alt => b"",
        b'x' if !zero => b"0x",
        b'X' if !zero => b"0X",
        b'o' if zeros == 0 && s.first() != Some(&b'0') => b"0",
        _ => b"",
    };
    let core = sign_len + showbase.len() + zeros + s.len();
    let width = usize::try_from(spec.width).unwrap_or(0);
    let padding = width.saturating_sub(core);
    // the 0 flag is ignored with left justification or an explicit precision
    let zero_fill = spec.fill == b'0' && !spec.left && spec.prec.is_none();
    let mut out = Vec::with_capacity(core + padding);
    if !spec.left && !zero_fill {
        pad(&mut out, b' ', padding);
    }
    if sign != 0 {
        out.push(sign);
    }
    out.extend_from_slice(showbase);
    if zero_fill {
        pad(&mut out, b'0', padding);
    }
    pad(&mut out, b'0', zeros);
    out.extend_from_slice(s);
    if spec.left {
        pad(&mut out, b' ', padding);
    }
    // ASCII by construction
    String::from_utf8(out).ok()
}

// Formats a primitive integer for a `%c` conversion, as C does: the value is converted to an
// `unsigned char`, keeping the lowest byte of its two's-complement representation. A byte of 128 or
// more is not valid UTF-8 on its own, so it gives `None`.
fn format_c_char_of_int(byte: u8, spec: &GmpConversionSpec) -> Option<String> {
    if spec.conv != b'c' || !matches!(spec.type_chr, 0 | b'h' | b'l') {
        return None;
    }
    justify(&[byte], spec)
}

// The width, in bits, of the integer that a C conversion with `spec`'s length modifier reads: 8 for
// `hh`, 16 for `h`, and 64 for `l`, `ll`, `q`, `j`, `z`, `t`, and `L`, as on 64-bit Linux and
// macOS, whatever the platform. With no length modifier, C reads an `int`, to which narrower
// arguments are promoted; here a wider argument keeps its own width rather than being truncated.
const fn c_integer_width(spec: &GmpConversionSpec, type_width: u64) -> u64 {
    match spec.type_chr {
        0 => {
            if type_width > 32 {
                type_width
            } else {
                32
            }
        }
        b'h' => {
            if spec.type_doubled {
                8
            } else {
                16
            }
        }
        _ => 64,
    }
}

// Formats a primitive integer, given by its two's-complement bits sign-extended to 128 bits and by
// its type's width, as C's `printf` does: the bits are truncated or extended to the width that the
// length modifier specifies (see `c_integer_width`) and read as signed for `d` and `i` and as
// unsigned for `u`, `o`, `x`, and `X`.
fn format_c_primitive_int(
    mut bits: u128,
    type_width: u64,
    spec: &GmpConversionSpec,
) -> Option<String> {
    if spec.conv == b'c' {
        return format_c_char_of_int(u8::wrapping_from(bits), spec);
    }
    if !is_c_integer_spec(spec) {
        return None;
    }
    let width = c_integer_width(spec, type_width);
    bits.mod_power_of_2_assign(width);
    // Read as signed, bits with the top bit set are the negative value bits - 2^width, whose
    // absolute value is (2^128 - bits) mod 2^width
    let neg = matches!(spec.conv, b'd' | b'i') && bits.get_bit(width - 1);
    let abs = if neg {
        bits.wrapping_neg().mod_power_of_2(width)
    } else {
        bits
    };
    format_c_integer(
        neg,
        &|base, upper| {
            if upper {
                abs.to_string_base_upper(base)
            } else {
                abs.to_string_base(base)
            }
        },
        spec,
    )
}

macro_rules! impl_gmp_format_arg_unsigned {
    ($t:ident) => {
        impl GmpFormatArg for $t {
            /// Formats an unsigned primitive integer according to a single parsed conversion
            /// specification: a plain C integer conversion (`d`, `i`, `u`, `o`, `x`, or `X`), or
            /// `c`.
            ///
            /// As C's `printf` does, the conversion reinterprets the value's bits: they are
            /// truncated or extended to the width of the length modifier (8 bits for `hh`, 16 for
            /// `h`, and 64 for `l`, `ll`, `q`, `j`, `z`, `t`, and `L`), and read as signed for `d`
            /// and `i`, so `%hhd` formats 300 as 44 and `%d` formats `u32::MAX` as $-1$. With no
            /// length modifier the width is 32 bits, C's `int`, or the type's width if that's
            /// larger. `c` keeps the value's lowest byte, and returns [`None`] if that byte is 128
            /// or more, since a lone such byte is not valid UTF-8.
            ///
            /// # Worst-case complexity
            /// $T(n, w, p) = O(n + w + p)$
            ///
            /// $M(n, w, p) = O(n + w + p)$
            ///
            /// where $T$ is time, $M$ is additional memory, $n$ is `self.significant_bits()`, $w$
            /// is the field width stored in `spec`, and $p$ is the precision stored in `spec`:
            /// rendering the digits is linear in the value's bits, and padding to the field width
            /// or precision is linear in those settings.
            ///
            /// # Examples
            /// See [here](super::gmp_format#gmp_format).
            fn gmp_format(&self, spec: &GmpConversionSpec) -> Option<String> {
                format_c_primitive_int(u128::wrapping_from(*self), $t::WIDTH, spec)
            }

            fn printf_int(&self) -> Option<i64> {
                i64::try_from(*self).ok()
            }
        }
    };
}
apply_to_unsigneds!(impl_gmp_format_arg_unsigned);

macro_rules! impl_gmp_format_arg_signed {
    ($t:ident) => {
        impl GmpFormatArg for $t {
            /// Formats a signed primitive integer according to a single parsed conversion
            /// specification: a plain C integer conversion (`d`, `i`, `u`, `o`, `x`, or `X`), or
            /// `c`.
            ///
            /// As C's `printf` does, the conversion reinterprets the value's two's-complement bits:
            /// they are truncated or extended to the width of the length modifier (8 bits for `hh`,
            /// 16 for `h`, and 64 for `l`, `ll`, `q`, `j`, `z`, `t`, and `L`), and read as unsigned
            /// for `u`, `o`, `x`, and `X`, so `%x` formats $-1$ as `ffffffff`. With no length
            /// modifier the width is 32 bits, C's `int`, or the type's width if that's larger. `c`
            /// keeps the lowest byte of the value's two's-complement representation, and returns
            /// [`None`] if that byte is 128 or more, since a lone such byte is not valid UTF-8.
            ///
            /// # Worst-case complexity
            /// $T(n, w, p) = O(n + w + p)$
            ///
            /// $M(n, w, p) = O(n + w + p)$
            ///
            /// where $T$ is time, $M$ is additional memory, $n$ is `self.significant_bits()`, $w$
            /// is the field width stored in `spec`, and $p$ is the precision stored in `spec`:
            /// rendering the digits is linear in the value's bits, and padding to the field width
            /// or precision is linear in those settings.
            ///
            /// # Examples
            /// See [here](super::gmp_format#gmp_format).
            fn gmp_format(&self, spec: &GmpConversionSpec) -> Option<String> {
                format_c_primitive_int(
                    u128::wrapping_from(i128::wrapping_from(*self)),
                    $t::WIDTH,
                    spec,
                )
            }

            fn printf_int(&self) -> Option<i64> {
                i64::try_from(*self).ok()
            }
        }
    };
}
apply_to_signeds!(impl_gmp_format_arg_signed);

impl GmpFormatArg for char {
    /// Formats a [`char`] according to a single parsed conversion specification, which must be a
    /// `%c` conversion with no type character.
    ///
    /// # Worst-case complexity
    /// $T(w) = O(w)$
    ///
    /// $M(w) = O(w)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $w$ is the field width stored in `spec`:
    /// the character itself is constant-size, but the output is padded to the field width.
    ///
    /// # Examples
    /// See [here](super::gmp_format#gmp_format).
    fn gmp_format(&self, spec: &GmpConversionSpec) -> Option<String> {
        if spec.conv != b'c' || spec.type_chr != 0 {
            return None;
        }
        let mut buf = [0; 4];
        justify(self.encode_utf8(&mut buf).as_bytes(), spec)
    }
}

impl GmpFormatArg for &str {
    /// Formats a string according to a single parsed conversion specification, which must be a `%s`
    /// conversion with no type character. As in C, the precision is the maximum number of bytes
    /// written; if that limit would split a multi-byte character, [`None`] is returned, since the
    /// output could not be a valid string.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(self.len(), w)`, with `w` the
    /// field width requested by the format string.
    ///
    /// # Examples
    /// See [here](super::gmp_format#gmp_format).
    fn gmp_format(&self, spec: &GmpConversionSpec) -> Option<String> {
        if spec.conv != b's' || spec.type_chr != 0 {
            return None;
        }
        let mut s = *self;
        if let Some(prec) = spec.prec {
            let prec = usize::try_from(max(0, prec)).ok()?;
            if prec < s.len() {
                if !s.is_char_boundary(prec) {
                    return None;
                }
                s = &s[..prec];
            }
        }
        justify(s.as_bytes(), spec)
    }
}

impl GmpFormatArg for String {
    /// Formats a string according to a single parsed conversion specification; see the
    /// [`&str`](GmpFormatArg#impl-GmpFormatArg-for-%26str) implementation.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(self.len(), w)`, with `w` the
    /// field width requested by the format string.
    ///
    /// # Examples
    /// See [here](super::gmp_format#gmp_format).
    #[inline]
    fn gmp_format(&self, spec: &GmpConversionSpec) -> Option<String> {
        (&**self).gmp_format(spec)
    }
}

/// Formats a sequence of values according to a GMP-style `printf` format string, each conversion
/// consuming the next value, as `gmp_printf` and `mpfr_printf` do.
///
/// The format string may contain literal text, `%%` escapes, and any number of conversions, each
/// written `%[flags][width][.precision][type][rounding]conv`. Which conversions a value accepts is
/// up to its [`GmpFormatArg`] implementation: `%Z` integer conversions for `Natural` and `Integer`,
/// `%Q` for `Rational`, `%R` float conversions for `Float`, and the plain C conversions for
/// primitive integers (`d`, `i`, `u`, `o`, `x`, `X`, `c`), [`char`]s (`c`), and strings (`s`). A
/// `*` field width or precision consumes the next value, which must be a primitive integer; a
/// negative `*` width means left justification.
///
/// Returns [`None`] when a conversion specification is malformed or requests a width or precision
/// beyond `i32::MAX` (the range of the C `int` GMP itself stores them in), when a conversion does
/// not apply to the value it would consume, when there are too few values (extra values are
/// permitted, as in C), or when the conversion is one this function does not support: `%n`, `%p`,
/// `%m`, `%F` (GMP's `mpf_t`), `%M` and `%N` (limbs), `%P` (MPFR precisions), and the C float
/// conversions on primitive floats (use a `Float`).
///
/// The [`gmp_format!`](crate::gmp_format) macro wraps this function, building the argument slice.
///
/// # Worst-case complexity
/// $T(n) = O(n (\log n)^2 \log\log n)$
///
/// $M(n) = O(n \log n)$
///
/// where $T$ is time, $M$ is additional memory, and $n$ is the sum over the conversions of
/// `max(x.significant_bits(), p, w)`, with `p` and `w` each conversion's precision and field width,
/// plus `fmt.len()`.
///
/// # Examples
/// ```
/// use malachite_base::strings::gmp_format::gmp_format;
///
/// assert_eq!(
///     gmp_format("%d + %d = %d", &[&2u32, &2u32, &4u32]),
///     Some("2 + 2 = 4".to_string())
/// );
/// assert_eq!(
///     gmp_format("%c%s%c", &[&'(', &"hello", &')']),
///     Some("(hello)".to_string())
/// );
/// assert_eq!(
///     gmp_format("%0*x", &[&8i32, &255u32]),
///     Some("000000ff".to_string())
/// );
/// // 100% literal
/// assert_eq!(gmp_format("100%%", &[]), Some("100%".to_string()));
///
/// // a conversion that does not apply to its value
/// assert_eq!(gmp_format("%s", &[&5u32]), None);
/// // too few values
/// assert_eq!(gmp_format("%d %d", &[&5u32]), None);
/// ```
///
/// This is `gmp_snprintf` from `printf/snprintf.c`, GMP 6.3.0, and `mpfr_snprintf` from
/// `vasprintf.c`, MPFR 4.2.2, where the buffer is always large enough.
pub fn gmp_format(fmt: &str, args: &[&dyn GmpFormatArg]) -> Option<String> {
    let bytes = fmt.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    let mut next = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            if bytes.get(i + 1) == Some(&b'%') {
                out.push(b'%');
                i += 2;
                continue;
            }
            let (spec, rest) = {
                let mut star = || {
                    let arg = args.get(next)?;
                    next += 1;
                    arg.printf_int()
                };
                parse_gmp_conversion_spec(&bytes[i + 1..], &mut star)?
            };
            let arg = args.get(next)?;
            next += 1;
            out.extend_from_slice(arg.gmp_format(&spec)?.as_bytes());
            i = bytes.len() - rest.len();
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    // Literal text is copied byte-for-byte from the input `&str` and every conversion's output is a
    // `String`, so the output is valid UTF-8.
    String::from_utf8(out).ok()
}

/// Formats values according to a GMP-style `printf` format string, as
/// [`gmp_format`](crate::gmp_format) does, taking the values as ordinary arguments:
/// `gmp_format!("%Zd of %d", n, k)`.
///
/// The result is an `Option<String>`; see [`gmp_format`](crate::gmp_format) for the supported
/// conversions and failure conditions.
///
/// # Examples
/// ```
/// use malachite_base::gmp_format;
///
/// assert_eq!(
///     gmp_format!("%d + %d = %d", 2u32, 2u32, 4u32),
///     Some("2 + 2 = 4".to_string())
/// );
/// ```
#[macro_export]
macro_rules! gmp_format {
    ($fmt:expr $(, $args:expr)* $(,)?) => {
        $crate::strings::gmp_format::gmp_format(
            $fmt,
            &[$(&$args as &dyn $crate::strings::gmp_format::GmpFormatArg),*],
        )
    };
}
