// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

/// The parameters $\delta$ and $\eta$ of LLL reduction.
///
/// A basis $b_0, b_1, \ldots, b_{d-1}$ of a lattice, with Gram–Schmidt vectors $b_i^*$ and
/// coefficients $\mu_{ij} = \langle b_i, b_j^* \rangle / \langle b_j^*, b_j^* \rangle$, is
/// $(\delta, \eta)$-LLL-reduced when it is size-reduced, $|\mu_{ij}| \leq \eta$ for all $j < i$,
/// and satisfies Lovász's condition,
/// $$
/// \lVert b_i^* \rVert^2 \geq (\delta - \mu_{i,i-1}^2) \lVert b_{i-1}^* \rVert^2
/// $$
/// for all $i > 0$. The parameters must satisfy $1/4 < \delta < 1$ and $1/2 \leq \eta <
/// \sqrt{\delta}$. Larger $\delta$ and smaller $\eta$ give a better basis, with a slower reduction.
///
/// The parameters are [`f64`]s, and are used exactly: every finite [`f64`] is a rational number,
/// and the conditions are checked with that number, so `0.99` stands for the [`f64`] nearest to
/// 0.99, not for $99/100$.
///
/// The default parameters are $\delta = 0.99$ and $\eta = 0.51$, as in FLINT.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LllParams {
    delta: f64,
    eta: f64,
}

impl LllParams {
    /// Creates [`LllParams`] from $\delta$ and $\eta$.
    ///
    /// # Worst-case complexity
    /// Constant time and additional memory.
    ///
    /// # Panics
    /// Panics unless $1/4 < \delta < 1$ and $1/2 \leq \eta < \sqrt{\delta}$. In particular, panics
    /// if either parameter is NaN.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::linear_algebra::lll::LllParams;
    ///
    /// let params = LllParams::new(0.75, 0.5);
    /// assert_eq!(params.delta(), 0.75);
    /// assert_eq!(params.eta(), 0.5);
    /// ```
    pub fn new(delta: f64, eta: f64) -> Self {
        assert!(
            delta > 0.25 && delta < 1.0,
            "delta must satisfy 1/4 < delta < 1, but it is {delta}"
        );
        assert!(
            eta >= 0.5 && eta_squared_is_less_than(eta, delta),
            "eta must satisfy 1/2 <= eta < sqrt(delta), but eta is {eta} and delta is {delta}"
        );
        Self { delta, eta }
    }

    /// Returns $\delta$.
    ///
    /// # Worst-case complexity
    /// Constant time and additional memory.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::linear_algebra::lll::LllParams;
    ///
    /// assert_eq!(LllParams::default().delta(), 0.99);
    /// ```
    #[inline]
    pub const fn delta(&self) -> f64 {
        self.delta
    }

    /// Returns $\eta$.
    ///
    /// # Worst-case complexity
    /// Constant time and additional memory.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::linear_algebra::lll::LllParams;
    ///
    /// assert_eq!(LllParams::default().eta(), 0.51);
    /// ```
    #[inline]
    pub const fn eta(&self) -> f64 {
        self.eta
    }
}

impl Default for LllParams {
    /// The default parameters, $\delta = 0.99$ and $\eta = 0.51$.
    ///
    /// # Worst-case complexity
    /// Constant time and additional memory.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::linear_algebra::lll::LllParams;
    ///
    /// let params = LllParams::default();
    /// assert_eq!(params.delta(), 0.99);
    /// assert_eq!(params.eta(), 0.51);
    /// ```
    #[inline]
    fn default() -> Self {
        Self {
            delta: 0.99,
            eta: 0.51,
        }
    }
}

// Whether eta^2 < delta, exactly. The product eta * eta is p + e exactly, where p is the rounded
// product and e = fma(eta, eta, -p) is its error, with |e| at most half an ulp of p; since delta is
// an f64, eta^2 < delta exactly when p < delta, or p = delta and e < 0.
fn eta_squared_is_less_than(eta: f64, delta: f64) -> bool {
    let p = eta * eta;
    p < delta || p == delta && crate::fma!(eta, eta, -p) < 0.0
}
