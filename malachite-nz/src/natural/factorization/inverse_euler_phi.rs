// Copyright © 2026 Mikhail Hogrefe
//
// Uses code adapted from Azurite.
//
//      Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::natural::Natural;
use crate::natural::factorization::factor::NaturalFactors;
use alloc::vec;
use alloc::vec::Vec;
use malachite_base::num::arithmetic::traits::{DivExactAssign, Parity, Pow};
use malachite_base::num::basic::traits::{One, Zero};
use malachite_base::num::factorization::traits::{Factor, InverseEulerPhi, IsPrime};
use malachite_base::num::modular::traits::DivisibleBy;

// Adds to `out` every m * k such that k is a product of powers of distinct primes from `primes`
// with φ(k) = r. The primes are in decreasing order, and the first one used is chosen by a loop
// rather than by recursing past the skipped ones, so the recursion is only as deep as the number of
// primes used.
fn inverse_euler_phi_search(primes: &[Natural], r: &Natural, m: &Natural, out: &mut Vec<Natural>) {
    if *r == 1u32 {
        out.push(m.clone());
    }
    for (i, l) in primes.iter().enumerate() {
        let l_minus_1 = l - Natural::ONE;
        if !r.divisible_by(&l_minus_1) {
            continue;
        }
        // Use l: take l - 1 out of r, and then each further power of l that divides what is left.
        let mut r = r.clone();
        r.div_exact_assign(&l_minus_1);
        let mut m = m * l;
        loop {
            let rest: Vec<Natural> = primes[i + 1..]
                .iter()
                .filter(|q| (&r).divisible_by(*q - Natural::ONE))
                .cloned()
                .collect();
            inverse_euler_phi_search(&rest, &r, &m, out);
            if !(&r).divisible_by(l) {
                break;
            }
            r.div_exact_assign(l);
            m *= l;
        }
    }
}

impl NaturalFactors {
    /// Lists, in ascending order, every $m$ such that $\varphi(m)$ is the number $n$ with this
    /// factorization.
    ///
    /// $$
    /// f(n) = \\{m : \varphi(m) = n\\}.
    /// $$
    ///
    /// The empty factorization, that of 1, gives $\\{1, 2\\}$.
    ///
    /// # Worst-case complexity
    /// $T(n) = \exp(O(\sqrt{n \log n}))$
    ///
    /// $M(n) = \exp(O(\sqrt{n \log n}))$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the number of bits of the number
    /// with this factorization. The cost includes a primality test for each $d + 1$, where $d$ is a
    /// divisor of $n$, and a search whose size depends on the number of solutions, which can be
    /// large.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::One;
    /// use malachite_base::num::factorization::traits::Factor;
    /// use malachite_base::strings::ToDebugString;
    /// use malachite_nz::natural::Natural;
    ///
    /// assert_eq!(
    ///     Natural::ONE.factor().inverse_euler_phi().to_debug_string(),
    ///     "[1, 2]"
    /// );
    /// assert_eq!(
    ///     Natural::from(24u32)
    ///         .factor()
    ///         .inverse_euler_phi()
    ///         .to_debug_string(),
    ///     "[35, 39, 45, 52, 56, 70, 72, 78, 84, 90]"
    /// );
    /// ```
    ///
    /// This is equivalent to `inverseTotientOfFactor` from `Azurite.AzNat.Factor.InverseTotient`.
    pub fn inverse_euler_phi(&self) -> Vec<Natural> {
        let n: Natural = self.iter().map(|(p, e)| p.pow(*e)).product();
        // The primes l with l - 1 a divisor of n: the only primes that can divide an m with φ(m) =
        // n. Largest first, so that once one is used, few of the rest still have l - 1 dividing
        // what is left.
        let mut primes: Vec<Natural> = self
            .divisors()
            .into_iter()
            .map(|d| d + Natural::ONE)
            .filter(IsPrime::is_prime)
            .collect();
        primes.reverse();
        let mut out = Vec::new();
        inverse_euler_phi_search(&primes, &n, &Natural::ONE, &mut out);
        out.sort_unstable();
        out.dedup();
        out
    }
}

impl InverseEulerPhi for Natural {
    /// Lists, in ascending order, every $m$ such that $\varphi(m) = n$, where $\varphi$ is Euler's
    /// totient function.
    ///
    /// $$
    /// f(n) = \\{m : \varphi(m) = n\\}.
    /// $$
    ///
    /// By the convention $\varphi(0) = 0$, the result for 0 is $\\{0\\}$; for 1 it is $\\{1, 2\\}$,
    /// and for any other odd number it is empty.
    ///
    /// A solution has the form $m = \prod_j \ell_j^{\gamma_j + 1}$ for distinct primes $\ell_j$
    /// with $n = \prod_j \ell_j^{\gamma_j}(\ell_j - 1)$, so each $\ell_j - 1$ divides $n$. The
    /// primes $\ell$ with $\ell - 1$ a divisor of $n$ are found from the divisors of $n$, and the
    /// solutions by a search over them, largest first, that uses or leaves out each prime and, once
    /// a prime is used, keeps only the primes $q$ for which $q - 1$ still divides what is left of
    /// $n$. This is the method of Contini, Croot, and Shparlinski, _Complexity of inverting the
    /// Euler function_ (2004).
    ///
    /// # Worst-case complexity
    /// $T(n) = \exp(O(\sqrt{n \log n}))$
    ///
    /// $M(n) = \exp(O(\sqrt{n \log n}))$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `self.significant_bits()`. The cost
    /// includes factoring `self` with
    /// [`Factor::factor`](malachite_base::num::factorization::traits::Factor::factor), a primality
    /// test for each $d + 1$, where $d$ is a divisor of `self`, and a search whose size depends on
    /// the number of solutions, which can be large.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::{One, Zero};
    /// use malachite_base::num::factorization::traits::InverseEulerPhi;
    /// use malachite_base::strings::ToDebugString;
    /// use malachite_nz::natural::Natural;
    ///
    /// assert_eq!(Natural::ZERO.inverse_euler_phi().to_debug_string(), "[0]");
    /// assert_eq!(Natural::ONE.inverse_euler_phi().to_debug_string(), "[1, 2]");
    /// assert_eq!(
    ///     Natural::from(12u32).inverse_euler_phi().to_debug_string(),
    ///     "[13, 21, 26, 28, 36, 42]"
    /// );
    /// // 14 is not a totient
    /// assert_eq!(
    ///     Natural::from(14u32).inverse_euler_phi().to_debug_string(),
    ///     "[]"
    /// );
    ///
    /// // 2^32 has 32 preimages, from 2^33 to 4 * (2^32 - 1)
    /// let xs = Natural::from_str("4294967296").unwrap().inverse_euler_phi();
    /// assert_eq!(xs.len(), 32);
    /// assert_eq!(xs[0].to_string(), "8589934592");
    /// assert_eq!(xs[31].to_string(), "17179869180");
    /// ```
    ///
    /// This is equivalent to `inverseTotient` from `Azurite.AzNat.Factor.InverseTotient`.
    fn inverse_euler_phi(&self) -> Vec<Self> {
        if *self == 0u32 {
            return vec![Self::ZERO];
        }
        if *self != 1u32 && self.odd() {
            return Vec::new();
        }
        self.factor().inverse_euler_phi()
    }
}
