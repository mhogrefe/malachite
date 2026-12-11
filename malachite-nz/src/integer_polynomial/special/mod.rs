// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

/// Implementations of [`FallingFactorialPolynomial`](
/// malachite_base::polynomial::special::traits::FallingFactorialPolynomial) and
/// [`FallingFactorialPolynomialTruncated`](
/// malachite_base::polynomial::special::traits::FallingFactorialPolynomialTruncated), traits for
/// computing falling factorial polynomials, whose coefficients are the Stirling numbers of the
/// first kind.
pub mod falling_factorial_polynomial;
/// An implementation of [`RamanujanTauSeries`](
/// malachite_base::polynomial::special::traits::RamanujanTauSeries), a trait for computing the
/// series whose coefficients are the values of the Ramanujan tau function.
pub mod ramanujan_tau_series;
