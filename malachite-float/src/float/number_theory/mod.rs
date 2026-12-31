// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

/// Functions for computing factorials of [`Natural`](malachite_nz::natural::Natural)s, rounded to
/// [`Float`](super::Float)s.
pub mod factorial;
/// Implementations of
/// [`FallingFactorial`](malachite_base::num::number_theory::traits::FallingFactorial) and
/// [`FallingFactorialAssign`](malachite_base::num::number_theory::traits::FallingFactorialAssign),
/// traits for computing the falling factorial of a [`Float`](super::Float) and a
/// [`Natural`](malachite_nz::natural::Natural).
pub mod falling_factorial;
