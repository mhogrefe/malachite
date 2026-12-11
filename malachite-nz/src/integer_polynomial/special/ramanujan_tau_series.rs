// Copyright © 2026 Mikhail Hogrefe
//
// Uses code adopted from the FLINT Library.
//
//      Copyright © 2010 Fredrik Johansson
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::integer::Integer;
use crate::integer_polynomial::IntegerPolynomial;
use malachite_base::num::basic::traits::Zero;
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::factorization::ramanujan_tau::eta_6_coefficients;
use malachite_base::polynomial::Polynomial;
use malachite_base::polynomial::arithmetic::traits::MulPowerOfX;
use malachite_base::polynomial::series::traits::SquareTruncated;
use malachite_base::polynomial::special::traits::RamanujanTauSeries;

impl RamanujanTauSeries for IntegerPolynomial {
    /// Computes the series $\Delta(q) = q \prod_ {k=1}^\infty (1 - q^k)^{24}$, truncated to its
    /// first `len` coefficients, which are the values of the Ramanujan tau function.
    ///
    /// $$
    /// f(\ell) = \sum_ {n=0}^{\ell - 1} \tau(n) x^n.
    /// $$
    ///
    /// The coefficients of $\prod_ {k=1}^\infty (1 - q^k)^6$ are computed in small integers, using
    /// Jacobi's identity, and two squarings and a shift give $\Delta(q)$.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `len`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::polynomial::special::traits::RamanujanTauSeries;
    /// use malachite_nz::integer_polynomial::IntegerPolynomial;
    ///
    /// assert_eq!(IntegerPolynomial::ramanujan_tau_series(0).to_string(), "0");
    /// assert_eq!(IntegerPolynomial::ramanujan_tau_series(1).to_string(), "0");
    /// assert_eq!(
    ///     IntegerPolynomial::ramanujan_tau_series(6).to_string(),
    ///     "4830*x^5-1472*x^4+252*x^3-24*x^2+x"
    /// );
    /// ```
    ///
    /// This is equivalent to `arith_ramanujan_tau_series` from `arith.h`, FLINT 3.7.0-dev.
    fn ramanujan_tau_series(len: u64) -> Self {
        if len <= 1 {
            return Self::ZERO;
        }
        let coefficients = eta_6_coefficients(usize::exact_from(len))
            .into_iter()
            .map(Integer::from)
            .collect();
        Self::from_coefficients_asc(coefficients)
            .square_truncated(len - 1)
            .square_truncated(len - 1)
            .mul_power_of_x(1)
    }
}
