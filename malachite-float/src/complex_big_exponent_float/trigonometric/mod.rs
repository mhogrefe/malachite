// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

/// Functions for computing the argument of a
/// [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat), in radians or in fractions of a
/// turn.
pub mod arg;
/// Functions for computing a [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat) from its
/// absolute value and its argument, with the argument in radians or in fractions of a turn.
pub mod from_polar_form;
/// Functions for computing the absolute value and the argument of a
/// [`ComplexBigExponentFloat`](crate::ComplexBigExponentFloat) together, with the argument in
/// radians or in fractions of a turn.
pub mod polar_form;
