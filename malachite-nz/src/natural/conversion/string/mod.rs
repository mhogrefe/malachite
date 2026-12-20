// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

/// Implementations of [`LowerExp`](core::fmt::LowerExp) and [`UpperExp`](core::fmt::UpperExp), for
/// writing a [`Natural`](crate::natural::Natural) in scientific notation.
pub mod fmt_exp;
/// An implementation of [`GmpFormatArg`](malachite_base::strings::gmp_format::GmpFormatArg), a
/// trait for formatting values according to GMP-style `printf` format strings.
pub mod format_natural;
/// Implementations of [`FromSciString`](malachite_base::num::conversion::traits::FromSciString).
/// This is a trait for converting strings, possibly using scientific notation, to numbers.
pub mod from_sci_string;
/// Implementations of [`FromStr`](core::str::FromStr) and of
/// [`FromStringBase`](malachite_base::num::conversion::traits::FromStringBase), a trait for
/// converting strings in a specified base to numbers.
pub mod from_string;
/// The implementation of [`ToLatex`](malachite_base::strings::latex::ToLatex) for a
/// [`Natural`](crate::natural::Natural).
pub mod latex;
/// Implementations of [`ToSci`](malachite_base::num::conversion::traits::ToSci), a trait for
/// converting a number to string, possibly using scientific notation.
pub mod to_sci;
/// The [`BaseFmtWrapper`](to_string::BaseFmtWrapper) struct and implementations of
/// [`Display`](core::fmt::Display), [`Debug`], [`Binary`](core::fmt::Binary),
/// [`Octal`](core::fmt::Octal), [`LowerHex`](core::fmt::LowerHex), and
/// [`UpperHex`](core::fmt::UpperHex), and of the
/// [`ToStringBase`](malachite_base::num::conversion::traits::ToStringBase) trait, used for
/// converting numbers to strings.
pub mod to_string;
/// The implementation of [`ToTypst`](malachite_base::strings::typst::ToTypst) for a
/// [`Natural`](crate::natural::Natural).
pub mod typst;
