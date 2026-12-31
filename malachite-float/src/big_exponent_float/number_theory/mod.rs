// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

/// Functions for computing factorials of [`Natural`](malachite_nz::natural::Natural)s, rounded to
/// [`BigExponentFloat`](super::BigExponentFloat)s.
pub mod factorial;
/// Functions for computing the falling factorial of [`BigExponentFloat`](super::BigExponentFloat)s
/// and [`Rational`](malachite_q::Rational)s.
pub mod falling_factorial;
