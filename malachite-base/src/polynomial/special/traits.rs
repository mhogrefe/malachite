// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

/// Computes the $n$th Touchard polynomial, whose coefficients are the Stirling numbers of the
/// second kind $S(n, k)$.
pub trait TouchardPolynomial {
    fn touchard_polynomial(n: u64) -> Self;
}

/// Computes the $n$th Touchard polynomial truncated to its first `len` coefficients, which are the
/// Stirling numbers of the second kind $S(n, k)$ for $k < \text{len}$.
pub trait TouchardPolynomialTruncated {
    fn touchard_polynomial_truncated(n: u64, len: u64) -> Self;
}

/// Computes the $n$th rising factorial polynomial $x(x + 1) \cdots (x + n - 1)$, whose coefficients
/// are the unsigned Stirling numbers of the first kind $\left[{n \atop k}\right]$.
pub trait RisingFactorialPolynomial {
    fn rising_factorial_polynomial(n: u64) -> Self;
}

/// Computes the $n$th rising factorial polynomial truncated to its first `len` coefficients, which
/// are the unsigned Stirling numbers of the first kind $\left[{n \atop k}\right]$ for $k <
/// \text{len}$.
pub trait RisingFactorialPolynomialTruncated {
    fn rising_factorial_polynomial_truncated(n: u64, len: u64) -> Self;
}

/// Computes the $n$th falling factorial polynomial $x(x - 1) \cdots (x - n + 1)$, whose
/// coefficients are the Stirling numbers of the first kind $s(n, k)$.
pub trait FallingFactorialPolynomial {
    fn falling_factorial_polynomial(n: u64) -> Self;
}

/// Computes the $n$th falling factorial polynomial truncated to its first `len` coefficients, which
/// are the Stirling numbers of the first kind $s(n, k)$ for $k < \text{len}$.
pub trait FallingFactorialPolynomialTruncated {
    fn falling_factorial_polynomial_truncated(n: u64, len: u64) -> Self;
}

/// Computes the first `len` coefficients of the series $\Delta(q) = q \prod_{k=1}^\infty (1 -
/// q^k)^{24}$, which are the values of the Ramanujan tau function $\tau(n)$ for $n < \text{len}$.
pub trait RamanujanTauSeries {
    fn ramanujan_tau_series(len: u64) -> Self;
}

/// Computes the first `len` coefficients of the series $\theta(q)^k$, where $\theta(q) =
/// \sum_{m=-\infty}^\infty q^{m^2}$; these are the numbers $r_k(n)$ of ways of writing $n$ as a sum
/// of $k$ squares, for $n < \text{len}$.
pub trait SumOfSquaresCountSeries {
    fn sum_of_squares_count_series(k: u64, len: u64) -> Self;
}
