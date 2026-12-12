// Copyright © 2026 Mikhail Hogrefe
//
// Uses code adopted from the FLINT Library.
//
//      Copyright © 2013 Mike Hansen
//
//      Copyright © 2016 Pascal Molin
//
//      Copyright © 2019 Daniel Schultz
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::natural::Natural;
use alloc::vec::Vec;
use malachite_base::num::arithmetic::traits::{
    AddMul, AddMulAssign, CeilingSqrt, DivExact, DivRound, Pow, PowerOf2,
};
use malachite_base::num::basic::traits::{One, Zero};
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::factorization::traits::Factor;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::num::modular::traits::{
    DivisibleBy, ModDiscreteLog, ModDiscreteLogPrecomputed, ModInverse, ModMul, ModMulAssign,
    ModPow, ModSub,
};
use malachite_base::num::number_theory::traits::{CoprimeWith, LcmAssign};
use malachite_base::rounding_modes::RoundingMode::*;

/// Data precomputed from a modulus $m$ for finding discrete logarithms modulo $m$: the
/// factorization of $m$, and the Carmichael function $\lambda(m)$ (the exponent of the
/// multiplicative group modulo $m$) and its prime factors.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NaturalModDiscreteLogData {
    factors: Vec<(Natural, u64)>,
    lambda: Natural,
    primes: Vec<(Natural, u64)>,
}

// The Carmichael function lambda(m), the least positive e with a^e = 1 mod m for every a coprime to
// m, from the factorization of m: lambda(p^k) is p^(k - 1) (p - 1) for odd p, and lambda(2) = 1,
// lambda(4) = 2, lambda(2^k) = 2^(k - 2) for k >= 3; lambda of a product of coprime prime powers is
// the LCM of theirs.
fn carmichael_lambda(factors: &[(Natural, u64)]) -> Natural {
    let mut lambda = Natural::ONE;
    for (p, k) in factors {
        let k = *k;
        let lambda_p = if *p == 2u32 {
            Natural::power_of_2(if k < 3 { k - 1 } else { k - 2 })
        } else {
            p.pow(k - 1) * (p - Natural::ONE)
        };
        lambda.lcm_assign(lambda_p);
    }
    lambda
}

fn precompute_mod_discrete_log_data(m: &Natural) -> NaturalModDiscreteLogData {
    assert_ne!(*m, 0u32);
    let factors: Vec<(Natural, u64)> = m.factor().into_iter().collect();
    let lambda = carmichael_lambda(&factors);
    let primes = lambda.factor().into_iter().collect();
    NaturalModDiscreteLogData {
        factors,
        lambda,
        primes,
    }
}

// A table for finding discrete logarithms to the base gamma, which has prime order q, by baby steps
// and giant steps: the powers gamma^k for k < steps = ceil(sqrt(q)), sorted, and gamma^(-steps).
//
// This is bsgs_table_init from ulong_extras/discrete_log_bsgs.c, FLINT 3.7.0-dev, with the order of
// gamma in place of the modulus.
struct SubgroupTable {
    steps: Natural,
    table: Vec<(Natural, usize)>,
    giant: Natural,
}

impl SubgroupTable {
    fn new(gamma: &Natural, q: &Natural, m: &Natural) -> Self {
        let steps = q.ceiling_sqrt();
        assert!(
            steps.significant_bits() <= 40,
            "the multiplicative order of the base has a prime factor too large for a \
            baby-step giant-step table"
        );
        let steps_usize = usize::exact_from(&steps);
        let mut table: Vec<(Natural, usize)> = Vec::with_capacity(steps_usize);
        let mut power = Natural::ONE;
        for k in 0..steps_usize {
            let next = (&power).mod_mul(gamma, m);
            table.push((power, k));
            power = next;
        }
        table.sort_unstable();
        // power is now gamma^steps, which is invertible since gamma is
        Self {
            steps,
            table,
            giant: power.mod_inverse(m).unwrap(),
        }
    }

    // The d with 0 <= d < q and gamma^d = h, or `None` if h is not a power of gamma.
    //
    // This is n_discrete_log_bsgs_table from ulong_extras/discrete_log_bsgs.c, FLINT 3.7.0-dev,
    // returning `None` where FLINT throws.
    fn log(&self, h: &Natural, m: &Natural) -> Option<Natural> {
        let mut c = h.clone();
        for i in 0..self.table.len() {
            if let Ok(j) = self.table.binary_search_by(|(x, _)| x.cmp(&c)) {
                return Some(Natural::from(self.table[j].1).add_mul(Natural::from(i), &self.steps));
            }
            c.mod_mul_assign(&self.giant, m);
        }
        None
    }
}

// The least x >= 0 with a^x = b mod m, and the order of a, for a invertible modulo m, where lambda
// is lambda(m) and primes are its prime factors (or a superset of them). The order of a, which
// divides lambda(m), is found first; the logarithm modulo each prime power q^e dividing the order
// is then found digit by digit, as in the Pohlig–Hellman method of
// fmpz_mod_discrete_log_pohlig_hellman_run from fmpz_mod/discrete_log_pohlig_hellman.c, FLINT
// 3.7.0-dev, but in the subgroup generated by a rather than in the whole multiplicative group
// modulo a prime, and the residues are combined with the Chinese remainder theorem. Every solution
// is congruent to x modulo the order, so the residue is the least solution, and it is checked at
// the end, since b need not be a power of a.
fn invertible_log(
    b: &Natural,
    a: &Natural,
    m: &Natural,
    lambda: &Natural,
    primes: &[(Natural, u64)],
) -> Option<(Natural, Natural)> {
    let one = Natural::ONE % m;
    // The order of a, which divides lambda; lambda(m_2) may have smaller exponents than the
    // lambda(m) whose primes are given, so divisibility is checked before each division.
    let mut order = lambda.clone();
    for (q, e) in primes {
        for _ in 0..*e {
            if !(&order).divisible_by(q) {
                break;
            }
            let reduced = (&order).div_exact(q);
            if a.mod_pow(&reduced, m) != one {
                break;
            }
            order = reduced;
        }
    }
    let mut x = Natural::ZERO;
    let mut modulus = Natural::ONE;
    for (q, _) in primes {
        let mut qe = Natural::ONE;
        let mut e = 0u64;
        while (&order / &qe).divisible_by(q) {
            qe *= q;
            e += 1;
        }
        if e == 0 {
            continue;
        }
        let cofactor = &order / &qe;
        // a_q has order q^e, and gamma has order q
        let a_q = a.mod_pow(&cofactor, m);
        let a_q_inverse = (&a_q).mod_inverse(m).unwrap();
        let b_q = b.mod_pow(&cofactor, m);
        let mut gamma_exp = &qe / q;
        let gamma = (&a_q).mod_pow(&gamma_exp, m);
        let table = SubgroupTable::new(&gamma, q, m);
        let mut x_q = Natural::ZERO;
        let mut q_power = Natural::ONE;
        for _ in 0..e {
            let h = (&a_q_inverse)
                .mod_pow(&x_q, m)
                .mod_mul(&b_q, m)
                .mod_pow(&gamma_exp, m);
            let d = table.log(&h, m)?;
            x_q.add_mul_assign(d, &q_power);
            q_power *= q;
            gamma_exp /= q;
        }
        // Combine x mod modulus with x_q mod q^e
        let t = x_q
            .mod_sub(&x % &qe, &qe)
            .mod_mul((&modulus % &qe).mod_inverse(&qe).unwrap(), &qe);
        x.add_mul_assign(&modulus, t);
        modulus *= qe;
    }
    if a.mod_pow(&x, m) == *b {
        Some((x, order))
    } else {
        None
    }
}

// The least x >= 0 with a^x = b mod m.
//
// If a is not invertible modulo m, let m_1 be the largest divisor of m whose primes all divide a,
// m_2 = m / m_1, and K the largest exponent of a prime in m_1. Then a^x = 0 mod m_1 for x >= K, so
// after checking the x < K directly, a solution needs b = 0 mod m_1 and a^x = b mod m_2, where a is
// invertible modulo m_2; the least solution of the latter, adjusted by multiples of the order of a
// modulo m_2 to be at least K, is the least solution.
fn mod_discrete_log_precomputed(
    b: &Natural,
    a: &Natural,
    m: &Natural,
    data: &NaturalModDiscreteLogData,
) -> Option<Natural> {
    assert!(b < m, "b must be reduced modulo m");
    assert!(a < m, "a must be reduced modulo m");
    if a.coprime_with(m) {
        return invertible_log(b, a, m, &data.lambda, &data.primes).map(|p| p.0);
    }
    let mut k_max = 0;
    let mut m_2_factors = Vec::new();
    for (p, k) in &data.factors {
        if a.divisible_by(p) {
            k_max = k_max.max(*k);
        } else {
            m_2_factors.push((p.clone(), *k));
        }
    }
    let mut power = Natural::ONE % m;
    for x in 0..k_max {
        if power == *b {
            return Some(Natural::from(x));
        }
        power.mod_mul_assign(a, m);
    }
    let m_2: Natural = m_2_factors.iter().map(|(p, k)| p.pow(*k)).product();
    let m_1 = m / &m_2;
    if !b.divisible_by(&m_1) {
        return None;
    }
    let k_max = Natural::from(k_max);
    if m_2 == 1u32 {
        return Some(k_max);
    }
    // lambda(m_2) divides lambda(m), so its prime factors are among those of lambda(m)
    let (x, order) = invertible_log(
        &(b % &m_2),
        &(a % &m_2),
        &m_2,
        &carmichael_lambda(&m_2_factors),
        &data.primes,
    )?;
    Some(if x >= k_max {
        x
    } else {
        let steps = (&k_max - &x).div_round(&order, Ceiling).0;
        x.add_mul(steps, order)
    })
}

impl ModDiscreteLog<Self, Self> for Natural {
    type Output = Self;

    /// Finds the least discrete logarithm of a [`Natural`] modulo another [`Natural`] $m$: the
    /// least $x \geq 0$ with $a^x \equiv b \pmod m$, where $b$ is `self` and $a$ is `base`, or
    /// `None` if there is no such $x$. The inputs must be already reduced modulo $m$. All three
    /// [`Natural`]s are taken by value.
    ///
    /// The order of the base modulo the part of $m$ coprime to it is found from the Carmichael
    /// function $\lambda$; the logarithm modulo each prime power dividing the order is then found
    /// digit by digit, by the Pohlig–Hellman method, with a baby-step giant-step search for each
    /// digit, and the residues are combined with the Chinese remainder theorem. A base that is not
    /// invertible modulo $m$ is handled by checking the exponents less than the largest exponent of
    /// a prime of $m$ dividing the base, and then reducing to the part of $m$ coprime to the base.
    ///
    /// $$
    /// f(b, a, m) = \\begin{cases}
    ///     \operatorname{Some}(\min\\{x \in \mathbb{N} : a^x \equiv b \pmod m\\}) &
    ///         \text{if such an } x \text{ exists}, \\\\
    ///     \operatorname{None} & \text{otherwise}.
    /// \\end{cases}
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n, q) = \exp(O(\sqrt{n \log n})) + O(n^3 \sqrt{q} \log n \log\log n)$
    ///
    /// $M(n, q) = \exp(O(\sqrt{n \log n})) + O(n \sqrt{q})$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `m.significant_bits()`, and $q$ is the
    /// largest prime factor of the multiplicative order of the base. The first term is the cost of
    /// factoring $m$ and $\lambda(m)$ with
    /// [`Factor::factor`](malachite_base::num::factorization::traits::Factor::factor), and the
    /// second that of the baby-step giant-step searches, so this is practical only when the prime
    /// factors of the order are small.
    ///
    /// # Panics
    /// Panics if `self` or `base` is greater than or equal to `m`, or if the multiplicative order
    /// of `base` modulo the part of $m$ coprime to it has a prime factor of more than 80 bits.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_base::num::modular::traits::ModDiscreteLog;
    /// use malachite_nz::natural::Natural;
    ///
    /// assert_eq!(
    ///     Natural::from(8u32).mod_discrete_log(Natural::TWO, Natural::from(15u32)),
    ///     Some(Natural::from(3u32))
    /// );
    /// assert_eq!(
    ///     Natural::from(7u32).mod_discrete_log(Natural::TWO, Natural::from(15u32)),
    ///     None
    /// );
    /// ```
    #[inline]
    fn mod_discrete_log(self, base: Self, m: Self) -> Option<Self> {
        mod_discrete_log_precomputed(&self, &base, &m, &precompute_mod_discrete_log_data(&m))
    }
}

impl ModDiscreteLogPrecomputed<Self, Self> for Natural {
    type Output = Self;
    type Data = NaturalModDiscreteLogData;

    /// Precomputes data for finding discrete logarithms modulo $m$: the Carmichael function
    /// $\lambda(m)$ and its prime factors.
    ///
    /// # Worst-case complexity
    /// $T(n) = \exp(O(\sqrt{n \log n}))$
    ///
    /// $M(n) = \exp(O(\sqrt{n \log n}))$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `m.significant_bits()`: the cost is
    /// that of factoring $m$ and $\lambda(m)$ with
    /// [`Factor::factor`](malachite_base::num::factorization::traits::Factor::factor).
    ///
    /// # Panics
    /// Panics if `m` is 0.
    #[inline]
    fn precompute_mod_discrete_log_data(m: &Self) -> NaturalModDiscreteLogData {
        precompute_mod_discrete_log_data(m)
    }

    /// Finds the least discrete logarithm of a [`Natural`] modulo another [`Natural`] $m$, using
    /// data precomputed from $m$: the least $x \geq 0$ with $a^x \equiv b \pmod m$, where $b$ is
    /// `self` and $a$ is `base`, or `None` if there is no such $x$. The inputs must be already
    /// reduced modulo $m$. All three [`Natural`]s are taken by value.
    ///
    /// `data` must be computed from $m$ by `precompute_mod_discrete_log_data`.
    ///
    /// The order of the base modulo the part of $m$ coprime to it is found from the Carmichael
    /// function $\lambda$; the logarithm modulo each prime power dividing the order is then found
    /// digit by digit, by the Pohlig–Hellman method, with a baby-step giant-step search for each
    /// digit, and the residues are combined with the Chinese remainder theorem. A base that is not
    /// invertible modulo $m$ is handled by checking the exponents less than the largest exponent of
    /// a prime of $m$ dividing the base, and then reducing to the part of $m$ coprime to the base.
    ///
    /// $$
    /// f(b, a, m) = \\begin{cases}
    ///     \operatorname{Some}(\min\\{x \in \mathbb{N} : a^x \equiv b \pmod m\\}) &
    ///         \text{if such an } x \text{ exists}, \\\\
    ///     \operatorname{None} & \text{otherwise}.
    /// \\end{cases}
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n, q) = O(n^3 \sqrt{q} \log n \log\log n)$
    ///
    /// $M(n, q) = O(n \sqrt{q})$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `m.significant_bits()`, and $q$ is the
    /// largest prime factor of the multiplicative order of the base: the cost is that of the
    /// baby-step giant-step searches, so this is practical only when the prime factors of the order
    /// are small.
    ///
    /// # Panics
    /// Panics if `self` or `base` is greater than or equal to `m`, or if the multiplicative order
    /// of `base` modulo the part of $m$ coprime to it has a prime factor of more than 80 bits. If
    /// `data` was not computed from `m`, the result is unspecified.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_base::num::modular::traits::ModDiscreteLogPrecomputed;
    /// use malachite_nz::natural::Natural;
    ///
    /// let m = Natural::from(15u32);
    /// let data = ModDiscreteLogPrecomputed::<Natural>::precompute_mod_discrete_log_data(&m);
    /// assert_eq!(
    ///     Natural::from(8u32).mod_discrete_log_precomputed(Natural::TWO, m.clone(), &data),
    ///     Some(Natural::from(3u32))
    /// );
    /// assert_eq!(
    ///     Natural::from(7u32).mod_discrete_log_precomputed(Natural::TWO, m.clone(), &data),
    ///     None
    /// );
    /// ```
    #[inline]
    fn mod_discrete_log_precomputed(
        self,
        base: Self,
        m: Self,
        data: &NaturalModDiscreteLogData,
    ) -> Option<Self> {
        mod_discrete_log_precomputed(&self, &base, &m, data)
    }
}

impl<'a> ModDiscreteLog<Self, &'a Self> for Natural {
    type Output = Self;

    /// Finds the least discrete logarithm of a [`Natural`] modulo another [`Natural`] $m$: the
    /// least $x \geq 0$ with $a^x \equiv b \pmod m$, where $b$ is `self` and $a$ is `base`, or
    /// `None` if there is no such $x$. The inputs must be already reduced modulo $m$. The first two
    /// [`Natural`]s are taken by value and the third by reference.
    ///
    /// The order of the base modulo the part of $m$ coprime to it is found from the Carmichael
    /// function $\lambda$; the logarithm modulo each prime power dividing the order is then found
    /// digit by digit, by the Pohlig–Hellman method, with a baby-step giant-step search for each
    /// digit, and the residues are combined with the Chinese remainder theorem. A base that is not
    /// invertible modulo $m$ is handled by checking the exponents less than the largest exponent of
    /// a prime of $m$ dividing the base, and then reducing to the part of $m$ coprime to the base.
    ///
    /// $$
    /// f(b, a, m) = \\begin{cases}
    ///     \operatorname{Some}(\min\\{x \in \mathbb{N} : a^x \equiv b \pmod m\\}) &
    ///         \text{if such an } x \text{ exists}, \\\\
    ///     \operatorname{None} & \text{otherwise}.
    /// \\end{cases}
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n, q) = \exp(O(\sqrt{n \log n})) + O(n^3 \sqrt{q} \log n \log\log n)$
    ///
    /// $M(n, q) = \exp(O(\sqrt{n \log n})) + O(n \sqrt{q})$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `m.significant_bits()`, and $q$ is the
    /// largest prime factor of the multiplicative order of the base. The first term is the cost of
    /// factoring $m$ and $\lambda(m)$ with
    /// [`Factor::factor`](malachite_base::num::factorization::traits::Factor::factor), and the
    /// second that of the baby-step giant-step searches, so this is practical only when the prime
    /// factors of the order are small.
    ///
    /// # Panics
    /// Panics if `self` or `base` is greater than or equal to `m`, or if the multiplicative order
    /// of `base` modulo the part of $m$ coprime to it has a prime factor of more than 80 bits.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_base::num::modular::traits::ModDiscreteLog;
    /// use malachite_nz::natural::Natural;
    ///
    /// assert_eq!(
    ///     Natural::from(8u32).mod_discrete_log(Natural::TWO, &Natural::from(15u32)),
    ///     Some(Natural::from(3u32))
    /// );
    /// assert_eq!(
    ///     Natural::from(7u32).mod_discrete_log(Natural::TWO, &Natural::from(15u32)),
    ///     None
    /// );
    /// ```
    #[inline]
    fn mod_discrete_log(self, base: Self, m: &'a Self) -> Option<Self> {
        mod_discrete_log_precomputed(&self, &base, m, &precompute_mod_discrete_log_data(m))
    }
}

impl<'a> ModDiscreteLogPrecomputed<Self, &'a Self> for Natural {
    type Output = Self;
    type Data = NaturalModDiscreteLogData;

    /// Precomputes data for finding discrete logarithms modulo $m$: the Carmichael function
    /// $\lambda(m)$ and its prime factors.
    ///
    /// # Worst-case complexity
    /// $T(n) = \exp(O(\sqrt{n \log n}))$
    ///
    /// $M(n) = \exp(O(\sqrt{n \log n}))$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `m.significant_bits()`: the cost is
    /// that of factoring $m$ and $\lambda(m)$ with
    /// [`Factor::factor`](malachite_base::num::factorization::traits::Factor::factor).
    ///
    /// # Panics
    /// Panics if `m` is 0.
    #[inline]
    fn precompute_mod_discrete_log_data(m: &&'a Self) -> NaturalModDiscreteLogData {
        precompute_mod_discrete_log_data(m)
    }

    /// Finds the least discrete logarithm of a [`Natural`] modulo another [`Natural`] $m$, using
    /// data precomputed from $m$: the least $x \geq 0$ with $a^x \equiv b \pmod m$, where $b$ is
    /// `self` and $a$ is `base`, or `None` if there is no such $x$. The inputs must be already
    /// reduced modulo $m$. The first two [`Natural`]s are taken by value and the third by
    /// reference.
    ///
    /// `data` must be computed from $m$ by `precompute_mod_discrete_log_data`.
    ///
    /// The order of the base modulo the part of $m$ coprime to it is found from the Carmichael
    /// function $\lambda$; the logarithm modulo each prime power dividing the order is then found
    /// digit by digit, by the Pohlig–Hellman method, with a baby-step giant-step search for each
    /// digit, and the residues are combined with the Chinese remainder theorem. A base that is not
    /// invertible modulo $m$ is handled by checking the exponents less than the largest exponent of
    /// a prime of $m$ dividing the base, and then reducing to the part of $m$ coprime to the base.
    ///
    /// $$
    /// f(b, a, m) = \\begin{cases}
    ///     \operatorname{Some}(\min\\{x \in \mathbb{N} : a^x \equiv b \pmod m\\}) &
    ///         \text{if such an } x \text{ exists}, \\\\
    ///     \operatorname{None} & \text{otherwise}.
    /// \\end{cases}
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n, q) = O(n^3 \sqrt{q} \log n \log\log n)$
    ///
    /// $M(n, q) = O(n \sqrt{q})$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `m.significant_bits()`, and $q$ is the
    /// largest prime factor of the multiplicative order of the base: the cost is that of the
    /// baby-step giant-step searches, so this is practical only when the prime factors of the order
    /// are small.
    ///
    /// # Panics
    /// Panics if `self` or `base` is greater than or equal to `m`, or if the multiplicative order
    /// of `base` modulo the part of $m$ coprime to it has a prime factor of more than 80 bits. If
    /// `data` was not computed from `m`, the result is unspecified.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_base::num::modular::traits::ModDiscreteLogPrecomputed;
    /// use malachite_nz::natural::Natural;
    ///
    /// let m = Natural::from(15u32);
    /// let data = ModDiscreteLogPrecomputed::<Natural>::precompute_mod_discrete_log_data(&m);
    /// assert_eq!(
    ///     Natural::from(8u32).mod_discrete_log_precomputed(Natural::TWO, &m, &data),
    ///     Some(Natural::from(3u32))
    /// );
    /// assert_eq!(
    ///     Natural::from(7u32).mod_discrete_log_precomputed(Natural::TWO, &m, &data),
    ///     None
    /// );
    /// ```
    #[inline]
    fn mod_discrete_log_precomputed(
        self,
        base: Self,
        m: &'a Self,
        data: &NaturalModDiscreteLogData,
    ) -> Option<Self> {
        mod_discrete_log_precomputed(&self, &base, m, data)
    }
}

impl<'a> ModDiscreteLog<&'a Self, Self> for Natural {
    type Output = Self;

    /// Finds the least discrete logarithm of a [`Natural`] modulo another [`Natural`] $m$: the
    /// least $x \geq 0$ with $a^x \equiv b \pmod m$, where $b$ is `self` and $a$ is `base`, or
    /// `None` if there is no such $x$. The inputs must be already reduced modulo $m$. The first and
    /// third [`Natural`]s are taken by value and the second by reference.
    ///
    /// The order of the base modulo the part of $m$ coprime to it is found from the Carmichael
    /// function $\lambda$; the logarithm modulo each prime power dividing the order is then found
    /// digit by digit, by the Pohlig–Hellman method, with a baby-step giant-step search for each
    /// digit, and the residues are combined with the Chinese remainder theorem. A base that is not
    /// invertible modulo $m$ is handled by checking the exponents less than the largest exponent of
    /// a prime of $m$ dividing the base, and then reducing to the part of $m$ coprime to the base.
    ///
    /// $$
    /// f(b, a, m) = \\begin{cases}
    ///     \operatorname{Some}(\min\\{x \in \mathbb{N} : a^x \equiv b \pmod m\\}) &
    ///         \text{if such an } x \text{ exists}, \\\\
    ///     \operatorname{None} & \text{otherwise}.
    /// \\end{cases}
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n, q) = \exp(O(\sqrt{n \log n})) + O(n^3 \sqrt{q} \log n \log\log n)$
    ///
    /// $M(n, q) = \exp(O(\sqrt{n \log n})) + O(n \sqrt{q})$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `m.significant_bits()`, and $q$ is the
    /// largest prime factor of the multiplicative order of the base. The first term is the cost of
    /// factoring $m$ and $\lambda(m)$ with
    /// [`Factor::factor`](malachite_base::num::factorization::traits::Factor::factor), and the
    /// second that of the baby-step giant-step searches, so this is practical only when the prime
    /// factors of the order are small.
    ///
    /// # Panics
    /// Panics if `self` or `base` is greater than or equal to `m`, or if the multiplicative order
    /// of `base` modulo the part of $m$ coprime to it has a prime factor of more than 80 bits.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_base::num::modular::traits::ModDiscreteLog;
    /// use malachite_nz::natural::Natural;
    ///
    /// assert_eq!(
    ///     Natural::from(8u32).mod_discrete_log(&Natural::TWO, Natural::from(15u32)),
    ///     Some(Natural::from(3u32))
    /// );
    /// assert_eq!(
    ///     Natural::from(7u32).mod_discrete_log(&Natural::TWO, Natural::from(15u32)),
    ///     None
    /// );
    /// ```
    #[inline]
    fn mod_discrete_log(self, base: &'a Self, m: Self) -> Option<Self> {
        mod_discrete_log_precomputed(&self, base, &m, &precompute_mod_discrete_log_data(&m))
    }
}

impl<'a> ModDiscreteLogPrecomputed<&'a Self, Self> for Natural {
    type Output = Self;
    type Data = NaturalModDiscreteLogData;

    /// Precomputes data for finding discrete logarithms modulo $m$: the Carmichael function
    /// $\lambda(m)$ and its prime factors.
    ///
    /// # Worst-case complexity
    /// $T(n) = \exp(O(\sqrt{n \log n}))$
    ///
    /// $M(n) = \exp(O(\sqrt{n \log n}))$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `m.significant_bits()`: the cost is
    /// that of factoring $m$ and $\lambda(m)$ with
    /// [`Factor::factor`](malachite_base::num::factorization::traits::Factor::factor).
    ///
    /// # Panics
    /// Panics if `m` is 0.
    #[inline]
    fn precompute_mod_discrete_log_data(m: &Self) -> NaturalModDiscreteLogData {
        precompute_mod_discrete_log_data(m)
    }

    /// Finds the least discrete logarithm of a [`Natural`] modulo another [`Natural`] $m$, using
    /// data precomputed from $m$: the least $x \geq 0$ with $a^x \equiv b \pmod m$, where $b$ is
    /// `self` and $a$ is `base`, or `None` if there is no such $x$. The inputs must be already
    /// reduced modulo $m$. The first and third [`Natural`]s are taken by value and the second by
    /// reference.
    ///
    /// `data` must be computed from $m$ by `precompute_mod_discrete_log_data`.
    ///
    /// The order of the base modulo the part of $m$ coprime to it is found from the Carmichael
    /// function $\lambda$; the logarithm modulo each prime power dividing the order is then found
    /// digit by digit, by the Pohlig–Hellman method, with a baby-step giant-step search for each
    /// digit, and the residues are combined with the Chinese remainder theorem. A base that is not
    /// invertible modulo $m$ is handled by checking the exponents less than the largest exponent of
    /// a prime of $m$ dividing the base, and then reducing to the part of $m$ coprime to the base.
    ///
    /// $$
    /// f(b, a, m) = \\begin{cases}
    ///     \operatorname{Some}(\min\\{x \in \mathbb{N} : a^x \equiv b \pmod m\\}) &
    ///         \text{if such an } x \text{ exists}, \\\\
    ///     \operatorname{None} & \text{otherwise}.
    /// \\end{cases}
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n, q) = O(n^3 \sqrt{q} \log n \log\log n)$
    ///
    /// $M(n, q) = O(n \sqrt{q})$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `m.significant_bits()`, and $q$ is the
    /// largest prime factor of the multiplicative order of the base: the cost is that of the
    /// baby-step giant-step searches, so this is practical only when the prime factors of the order
    /// are small.
    ///
    /// # Panics
    /// Panics if `self` or `base` is greater than or equal to `m`, or if the multiplicative order
    /// of `base` modulo the part of $m$ coprime to it has a prime factor of more than 80 bits. If
    /// `data` was not computed from `m`, the result is unspecified.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_base::num::modular::traits::ModDiscreteLogPrecomputed;
    /// use malachite_nz::natural::Natural;
    ///
    /// let m = Natural::from(15u32);
    /// let data = ModDiscreteLogPrecomputed::<Natural>::precompute_mod_discrete_log_data(&m);
    /// assert_eq!(
    ///     Natural::from(8u32).mod_discrete_log_precomputed(&Natural::TWO, m.clone(), &data),
    ///     Some(Natural::from(3u32))
    /// );
    /// assert_eq!(
    ///     Natural::from(7u32).mod_discrete_log_precomputed(&Natural::TWO, m.clone(), &data),
    ///     None
    /// );
    /// ```
    #[inline]
    fn mod_discrete_log_precomputed(
        self,
        base: &'a Self,
        m: Self,
        data: &NaturalModDiscreteLogData,
    ) -> Option<Self> {
        mod_discrete_log_precomputed(&self, base, &m, data)
    }
}

impl<'a, 'b> ModDiscreteLog<&'a Self, &'b Self> for Natural {
    type Output = Self;

    /// Finds the least discrete logarithm of a [`Natural`] modulo another [`Natural`] $m$: the
    /// least $x \geq 0$ with $a^x \equiv b \pmod m$, where $b$ is `self` and $a$ is `base`, or
    /// `None` if there is no such $x$. The inputs must be already reduced modulo $m$. The first
    /// [`Natural`] is taken by value and the second and third by reference.
    ///
    /// The order of the base modulo the part of $m$ coprime to it is found from the Carmichael
    /// function $\lambda$; the logarithm modulo each prime power dividing the order is then found
    /// digit by digit, by the Pohlig–Hellman method, with a baby-step giant-step search for each
    /// digit, and the residues are combined with the Chinese remainder theorem. A base that is not
    /// invertible modulo $m$ is handled by checking the exponents less than the largest exponent of
    /// a prime of $m$ dividing the base, and then reducing to the part of $m$ coprime to the base.
    ///
    /// $$
    /// f(b, a, m) = \\begin{cases}
    ///     \operatorname{Some}(\min\\{x \in \mathbb{N} : a^x \equiv b \pmod m\\}) &
    ///         \text{if such an } x \text{ exists}, \\\\
    ///     \operatorname{None} & \text{otherwise}.
    /// \\end{cases}
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n, q) = \exp(O(\sqrt{n \log n})) + O(n^3 \sqrt{q} \log n \log\log n)$
    ///
    /// $M(n, q) = \exp(O(\sqrt{n \log n})) + O(n \sqrt{q})$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `m.significant_bits()`, and $q$ is the
    /// largest prime factor of the multiplicative order of the base. The first term is the cost of
    /// factoring $m$ and $\lambda(m)$ with
    /// [`Factor::factor`](malachite_base::num::factorization::traits::Factor::factor), and the
    /// second that of the baby-step giant-step searches, so this is practical only when the prime
    /// factors of the order are small.
    ///
    /// # Panics
    /// Panics if `self` or `base` is greater than or equal to `m`, or if the multiplicative order
    /// of `base` modulo the part of $m$ coprime to it has a prime factor of more than 80 bits.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_base::num::modular::traits::ModDiscreteLog;
    /// use malachite_nz::natural::Natural;
    ///
    /// assert_eq!(
    ///     Natural::from(8u32).mod_discrete_log(&Natural::TWO, &Natural::from(15u32)),
    ///     Some(Natural::from(3u32))
    /// );
    /// assert_eq!(
    ///     Natural::from(7u32).mod_discrete_log(&Natural::TWO, &Natural::from(15u32)),
    ///     None
    /// );
    /// ```
    #[inline]
    fn mod_discrete_log(self, base: &'a Self, m: &'b Self) -> Option<Self> {
        mod_discrete_log_precomputed(&self, base, m, &precompute_mod_discrete_log_data(m))
    }
}

impl<'a, 'b> ModDiscreteLogPrecomputed<&'a Self, &'b Self> for Natural {
    type Output = Self;
    type Data = NaturalModDiscreteLogData;

    /// Precomputes data for finding discrete logarithms modulo $m$: the Carmichael function
    /// $\lambda(m)$ and its prime factors.
    ///
    /// # Worst-case complexity
    /// $T(n) = \exp(O(\sqrt{n \log n}))$
    ///
    /// $M(n) = \exp(O(\sqrt{n \log n}))$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `m.significant_bits()`: the cost is
    /// that of factoring $m$ and $\lambda(m)$ with
    /// [`Factor::factor`](malachite_base::num::factorization::traits::Factor::factor).
    ///
    /// # Panics
    /// Panics if `m` is 0.
    #[inline]
    fn precompute_mod_discrete_log_data(m: &&'b Self) -> NaturalModDiscreteLogData {
        precompute_mod_discrete_log_data(m)
    }

    /// Finds the least discrete logarithm of a [`Natural`] modulo another [`Natural`] $m$, using
    /// data precomputed from $m$: the least $x \geq 0$ with $a^x \equiv b \pmod m$, where $b$ is
    /// `self` and $a$ is `base`, or `None` if there is no such $x$. The inputs must be already
    /// reduced modulo $m$. The first [`Natural`] is taken by value and the second and third by
    /// reference.
    ///
    /// `data` must be computed from $m$ by `precompute_mod_discrete_log_data`.
    ///
    /// The order of the base modulo the part of $m$ coprime to it is found from the Carmichael
    /// function $\lambda$; the logarithm modulo each prime power dividing the order is then found
    /// digit by digit, by the Pohlig–Hellman method, with a baby-step giant-step search for each
    /// digit, and the residues are combined with the Chinese remainder theorem. A base that is not
    /// invertible modulo $m$ is handled by checking the exponents less than the largest exponent of
    /// a prime of $m$ dividing the base, and then reducing to the part of $m$ coprime to the base.
    ///
    /// $$
    /// f(b, a, m) = \\begin{cases}
    ///     \operatorname{Some}(\min\\{x \in \mathbb{N} : a^x \equiv b \pmod m\\}) &
    ///         \text{if such an } x \text{ exists}, \\\\
    ///     \operatorname{None} & \text{otherwise}.
    /// \\end{cases}
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n, q) = O(n^3 \sqrt{q} \log n \log\log n)$
    ///
    /// $M(n, q) = O(n \sqrt{q})$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `m.significant_bits()`, and $q$ is the
    /// largest prime factor of the multiplicative order of the base: the cost is that of the
    /// baby-step giant-step searches, so this is practical only when the prime factors of the order
    /// are small.
    ///
    /// # Panics
    /// Panics if `self` or `base` is greater than or equal to `m`, or if the multiplicative order
    /// of `base` modulo the part of $m$ coprime to it has a prime factor of more than 80 bits. If
    /// `data` was not computed from `m`, the result is unspecified.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_base::num::modular::traits::ModDiscreteLogPrecomputed;
    /// use malachite_nz::natural::Natural;
    ///
    /// let m = Natural::from(15u32);
    /// let data = ModDiscreteLogPrecomputed::<Natural>::precompute_mod_discrete_log_data(&m);
    /// assert_eq!(
    ///     Natural::from(8u32).mod_discrete_log_precomputed(&Natural::TWO, &m, &data),
    ///     Some(Natural::from(3u32))
    /// );
    /// assert_eq!(
    ///     Natural::from(7u32).mod_discrete_log_precomputed(&Natural::TWO, &m, &data),
    ///     None
    /// );
    /// ```
    #[inline]
    fn mod_discrete_log_precomputed(
        self,
        base: &'a Self,
        m: &'b Self,
        data: &NaturalModDiscreteLogData,
    ) -> Option<Self> {
        mod_discrete_log_precomputed(&self, base, m, data)
    }
}

impl ModDiscreteLog<Natural, Natural> for &Natural {
    type Output = Natural;

    /// Finds the least discrete logarithm of a [`Natural`] modulo another [`Natural`] $m$: the
    /// least $x \geq 0$ with $a^x \equiv b \pmod m$, where $b$ is `self` and $a$ is `base`, or
    /// `None` if there is no such $x$. The inputs must be already reduced modulo $m$. The first
    /// [`Natural`] is taken by reference and the second and third by value.
    ///
    /// The order of the base modulo the part of $m$ coprime to it is found from the Carmichael
    /// function $\lambda$; the logarithm modulo each prime power dividing the order is then found
    /// digit by digit, by the Pohlig–Hellman method, with a baby-step giant-step search for each
    /// digit, and the residues are combined with the Chinese remainder theorem. A base that is not
    /// invertible modulo $m$ is handled by checking the exponents less than the largest exponent of
    /// a prime of $m$ dividing the base, and then reducing to the part of $m$ coprime to the base.
    ///
    /// $$
    /// f(b, a, m) = \\begin{cases}
    ///     \operatorname{Some}(\min\\{x \in \mathbb{N} : a^x \equiv b \pmod m\\}) &
    ///         \text{if such an } x \text{ exists}, \\\\
    ///     \operatorname{None} & \text{otherwise}.
    /// \\end{cases}
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n, q) = \exp(O(\sqrt{n \log n})) + O(n^3 \sqrt{q} \log n \log\log n)$
    ///
    /// $M(n, q) = \exp(O(\sqrt{n \log n})) + O(n \sqrt{q})$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `m.significant_bits()`, and $q$ is the
    /// largest prime factor of the multiplicative order of the base. The first term is the cost of
    /// factoring $m$ and $\lambda(m)$ with
    /// [`Factor::factor`](malachite_base::num::factorization::traits::Factor::factor), and the
    /// second that of the baby-step giant-step searches, so this is practical only when the prime
    /// factors of the order are small.
    ///
    /// # Panics
    /// Panics if `self` or `base` is greater than or equal to `m`, or if the multiplicative order
    /// of `base` modulo the part of $m$ coprime to it has a prime factor of more than 80 bits.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_base::num::modular::traits::ModDiscreteLog;
    /// use malachite_nz::natural::Natural;
    ///
    /// assert_eq!(
    ///     (&Natural::from(8u32)).mod_discrete_log(Natural::TWO, Natural::from(15u32)),
    ///     Some(Natural::from(3u32))
    /// );
    /// assert_eq!(
    ///     (&Natural::from(7u32)).mod_discrete_log(Natural::TWO, Natural::from(15u32)),
    ///     None
    /// );
    /// ```
    #[inline]
    fn mod_discrete_log(self, base: Natural, m: Natural) -> Option<Natural> {
        mod_discrete_log_precomputed(self, &base, &m, &precompute_mod_discrete_log_data(&m))
    }
}

impl ModDiscreteLogPrecomputed<Natural, Natural> for &Natural {
    type Output = Natural;
    type Data = NaturalModDiscreteLogData;

    /// Precomputes data for finding discrete logarithms modulo $m$: the Carmichael function
    /// $\lambda(m)$ and its prime factors.
    ///
    /// # Worst-case complexity
    /// $T(n) = \exp(O(\sqrt{n \log n}))$
    ///
    /// $M(n) = \exp(O(\sqrt{n \log n}))$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `m.significant_bits()`: the cost is
    /// that of factoring $m$ and $\lambda(m)$ with
    /// [`Factor::factor`](malachite_base::num::factorization::traits::Factor::factor).
    ///
    /// # Panics
    /// Panics if `m` is 0.
    #[inline]
    fn precompute_mod_discrete_log_data(m: &Natural) -> NaturalModDiscreteLogData {
        precompute_mod_discrete_log_data(m)
    }

    /// Finds the least discrete logarithm of a [`Natural`] modulo another [`Natural`] $m$, using
    /// data precomputed from $m$: the least $x \geq 0$ with $a^x \equiv b \pmod m$, where $b$ is
    /// `self` and $a$ is `base`, or `None` if there is no such $x$. The inputs must be already
    /// reduced modulo $m$. The first [`Natural`] is taken by reference and the second and third by
    /// value.
    ///
    /// `data` must be computed from $m$ by `precompute_mod_discrete_log_data`.
    ///
    /// The order of the base modulo the part of $m$ coprime to it is found from the Carmichael
    /// function $\lambda$; the logarithm modulo each prime power dividing the order is then found
    /// digit by digit, by the Pohlig–Hellman method, with a baby-step giant-step search for each
    /// digit, and the residues are combined with the Chinese remainder theorem. A base that is not
    /// invertible modulo $m$ is handled by checking the exponents less than the largest exponent of
    /// a prime of $m$ dividing the base, and then reducing to the part of $m$ coprime to the base.
    ///
    /// $$
    /// f(b, a, m) = \\begin{cases}
    ///     \operatorname{Some}(\min\\{x \in \mathbb{N} : a^x \equiv b \pmod m\\}) &
    ///         \text{if such an } x \text{ exists}, \\\\
    ///     \operatorname{None} & \text{otherwise}.
    /// \\end{cases}
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n, q) = O(n^3 \sqrt{q} \log n \log\log n)$
    ///
    /// $M(n, q) = O(n \sqrt{q})$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `m.significant_bits()`, and $q$ is the
    /// largest prime factor of the multiplicative order of the base: the cost is that of the
    /// baby-step giant-step searches, so this is practical only when the prime factors of the order
    /// are small.
    ///
    /// # Panics
    /// Panics if `self` or `base` is greater than or equal to `m`, or if the multiplicative order
    /// of `base` modulo the part of $m$ coprime to it has a prime factor of more than 80 bits. If
    /// `data` was not computed from `m`, the result is unspecified.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_base::num::modular::traits::ModDiscreteLogPrecomputed;
    /// use malachite_nz::natural::Natural;
    ///
    /// let m = Natural::from(15u32);
    /// let data = ModDiscreteLogPrecomputed::<Natural>::precompute_mod_discrete_log_data(&m);
    /// assert_eq!(
    ///     (&Natural::from(8u32)).mod_discrete_log_precomputed(Natural::TWO, m.clone(), &data),
    ///     Some(Natural::from(3u32))
    /// );
    /// assert_eq!(
    ///     (&Natural::from(7u32)).mod_discrete_log_precomputed(Natural::TWO, m.clone(), &data),
    ///     None
    /// );
    /// ```
    #[inline]
    fn mod_discrete_log_precomputed(
        self,
        base: Natural,
        m: Natural,
        data: &NaturalModDiscreteLogData,
    ) -> Option<Natural> {
        mod_discrete_log_precomputed(self, &base, &m, data)
    }
}

impl ModDiscreteLog<Natural, &Natural> for &Natural {
    type Output = Natural;

    /// Finds the least discrete logarithm of a [`Natural`] modulo another [`Natural`] $m$: the
    /// least $x \geq 0$ with $a^x \equiv b \pmod m$, where $b$ is `self` and $a$ is `base`, or
    /// `None` if there is no such $x$. The inputs must be already reduced modulo $m$. The first and
    /// third [`Natural`]s are taken by reference and the second by value.
    ///
    /// The order of the base modulo the part of $m$ coprime to it is found from the Carmichael
    /// function $\lambda$; the logarithm modulo each prime power dividing the order is then found
    /// digit by digit, by the Pohlig–Hellman method, with a baby-step giant-step search for each
    /// digit, and the residues are combined with the Chinese remainder theorem. A base that is not
    /// invertible modulo $m$ is handled by checking the exponents less than the largest exponent of
    /// a prime of $m$ dividing the base, and then reducing to the part of $m$ coprime to the base.
    ///
    /// $$
    /// f(b, a, m) = \\begin{cases}
    ///     \operatorname{Some}(\min\\{x \in \mathbb{N} : a^x \equiv b \pmod m\\}) &
    ///         \text{if such an } x \text{ exists}, \\\\
    ///     \operatorname{None} & \text{otherwise}.
    /// \\end{cases}
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n, q) = \exp(O(\sqrt{n \log n})) + O(n^3 \sqrt{q} \log n \log\log n)$
    ///
    /// $M(n, q) = \exp(O(\sqrt{n \log n})) + O(n \sqrt{q})$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `m.significant_bits()`, and $q$ is the
    /// largest prime factor of the multiplicative order of the base. The first term is the cost of
    /// factoring $m$ and $\lambda(m)$ with
    /// [`Factor::factor`](malachite_base::num::factorization::traits::Factor::factor), and the
    /// second that of the baby-step giant-step searches, so this is practical only when the prime
    /// factors of the order are small.
    ///
    /// # Panics
    /// Panics if `self` or `base` is greater than or equal to `m`, or if the multiplicative order
    /// of `base` modulo the part of $m$ coprime to it has a prime factor of more than 80 bits.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_base::num::modular::traits::ModDiscreteLog;
    /// use malachite_nz::natural::Natural;
    ///
    /// assert_eq!(
    ///     (&Natural::from(8u32)).mod_discrete_log(Natural::TWO, &Natural::from(15u32)),
    ///     Some(Natural::from(3u32))
    /// );
    /// assert_eq!(
    ///     (&Natural::from(7u32)).mod_discrete_log(Natural::TWO, &Natural::from(15u32)),
    ///     None
    /// );
    /// ```
    #[inline]
    fn mod_discrete_log(self, base: Natural, m: &Natural) -> Option<Natural> {
        mod_discrete_log_precomputed(self, &base, m, &precompute_mod_discrete_log_data(m))
    }
}

impl ModDiscreteLogPrecomputed<Natural, &Natural> for &Natural {
    type Output = Natural;
    type Data = NaturalModDiscreteLogData;

    /// Precomputes data for finding discrete logarithms modulo $m$: the Carmichael function
    /// $\lambda(m)$ and its prime factors.
    ///
    /// # Worst-case complexity
    /// $T(n) = \exp(O(\sqrt{n \log n}))$
    ///
    /// $M(n) = \exp(O(\sqrt{n \log n}))$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `m.significant_bits()`: the cost is
    /// that of factoring $m$ and $\lambda(m)$ with
    /// [`Factor::factor`](malachite_base::num::factorization::traits::Factor::factor).
    ///
    /// # Panics
    /// Panics if `m` is 0.
    #[inline]
    fn precompute_mod_discrete_log_data(m: &&Natural) -> NaturalModDiscreteLogData {
        precompute_mod_discrete_log_data(m)
    }

    /// Finds the least discrete logarithm of a [`Natural`] modulo another [`Natural`] $m$, using
    /// data precomputed from $m$: the least $x \geq 0$ with $a^x \equiv b \pmod m$, where $b$ is
    /// `self` and $a$ is `base`, or `None` if there is no such $x$. The inputs must be already
    /// reduced modulo $m$. The first and third [`Natural`]s are taken by reference and the second
    /// by value.
    ///
    /// `data` must be computed from $m$ by `precompute_mod_discrete_log_data`.
    ///
    /// The order of the base modulo the part of $m$ coprime to it is found from the Carmichael
    /// function $\lambda$; the logarithm modulo each prime power dividing the order is then found
    /// digit by digit, by the Pohlig–Hellman method, with a baby-step giant-step search for each
    /// digit, and the residues are combined with the Chinese remainder theorem. A base that is not
    /// invertible modulo $m$ is handled by checking the exponents less than the largest exponent of
    /// a prime of $m$ dividing the base, and then reducing to the part of $m$ coprime to the base.
    ///
    /// $$
    /// f(b, a, m) = \\begin{cases}
    ///     \operatorname{Some}(\min\\{x \in \mathbb{N} : a^x \equiv b \pmod m\\}) &
    ///         \text{if such an } x \text{ exists}, \\\\
    ///     \operatorname{None} & \text{otherwise}.
    /// \\end{cases}
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n, q) = O(n^3 \sqrt{q} \log n \log\log n)$
    ///
    /// $M(n, q) = O(n \sqrt{q})$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `m.significant_bits()`, and $q$ is the
    /// largest prime factor of the multiplicative order of the base: the cost is that of the
    /// baby-step giant-step searches, so this is practical only when the prime factors of the order
    /// are small.
    ///
    /// # Panics
    /// Panics if `self` or `base` is greater than or equal to `m`, or if the multiplicative order
    /// of `base` modulo the part of $m$ coprime to it has a prime factor of more than 80 bits. If
    /// `data` was not computed from `m`, the result is unspecified.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_base::num::modular::traits::ModDiscreteLogPrecomputed;
    /// use malachite_nz::natural::Natural;
    ///
    /// let m = Natural::from(15u32);
    /// let data = ModDiscreteLogPrecomputed::<Natural>::precompute_mod_discrete_log_data(&m);
    /// assert_eq!(
    ///     (&Natural::from(8u32)).mod_discrete_log_precomputed(Natural::TWO, &m, &data),
    ///     Some(Natural::from(3u32))
    /// );
    /// assert_eq!(
    ///     (&Natural::from(7u32)).mod_discrete_log_precomputed(Natural::TWO, &m, &data),
    ///     None
    /// );
    /// ```
    #[inline]
    fn mod_discrete_log_precomputed(
        self,
        base: Natural,
        m: &Natural,
        data: &NaturalModDiscreteLogData,
    ) -> Option<Natural> {
        mod_discrete_log_precomputed(self, &base, m, data)
    }
}

impl ModDiscreteLog<&Natural, Natural> for &Natural {
    type Output = Natural;

    /// Finds the least discrete logarithm of a [`Natural`] modulo another [`Natural`] $m$: the
    /// least $x \geq 0$ with $a^x \equiv b \pmod m$, where $b$ is `self` and $a$ is `base`, or
    /// `None` if there is no such $x$. The inputs must be already reduced modulo $m$. The first two
    /// [`Natural`]s are taken by reference and the third by value.
    ///
    /// The order of the base modulo the part of $m$ coprime to it is found from the Carmichael
    /// function $\lambda$; the logarithm modulo each prime power dividing the order is then found
    /// digit by digit, by the Pohlig–Hellman method, with a baby-step giant-step search for each
    /// digit, and the residues are combined with the Chinese remainder theorem. A base that is not
    /// invertible modulo $m$ is handled by checking the exponents less than the largest exponent of
    /// a prime of $m$ dividing the base, and then reducing to the part of $m$ coprime to the base.
    ///
    /// $$
    /// f(b, a, m) = \\begin{cases}
    ///     \operatorname{Some}(\min\\{x \in \mathbb{N} : a^x \equiv b \pmod m\\}) &
    ///         \text{if such an } x \text{ exists}, \\\\
    ///     \operatorname{None} & \text{otherwise}.
    /// \\end{cases}
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n, q) = \exp(O(\sqrt{n \log n})) + O(n^3 \sqrt{q} \log n \log\log n)$
    ///
    /// $M(n, q) = \exp(O(\sqrt{n \log n})) + O(n \sqrt{q})$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `m.significant_bits()`, and $q$ is the
    /// largest prime factor of the multiplicative order of the base. The first term is the cost of
    /// factoring $m$ and $\lambda(m)$ with
    /// [`Factor::factor`](malachite_base::num::factorization::traits::Factor::factor), and the
    /// second that of the baby-step giant-step searches, so this is practical only when the prime
    /// factors of the order are small.
    ///
    /// # Panics
    /// Panics if `self` or `base` is greater than or equal to `m`, or if the multiplicative order
    /// of `base` modulo the part of $m$ coprime to it has a prime factor of more than 80 bits.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_base::num::modular::traits::ModDiscreteLog;
    /// use malachite_nz::natural::Natural;
    ///
    /// assert_eq!(
    ///     (&Natural::from(8u32)).mod_discrete_log(&Natural::TWO, Natural::from(15u32)),
    ///     Some(Natural::from(3u32))
    /// );
    /// assert_eq!(
    ///     (&Natural::from(7u32)).mod_discrete_log(&Natural::TWO, Natural::from(15u32)),
    ///     None
    /// );
    /// ```
    #[inline]
    fn mod_discrete_log(self, base: &Natural, m: Natural) -> Option<Natural> {
        mod_discrete_log_precomputed(self, base, &m, &precompute_mod_discrete_log_data(&m))
    }
}

impl ModDiscreteLogPrecomputed<&Natural, Natural> for &Natural {
    type Output = Natural;
    type Data = NaturalModDiscreteLogData;

    /// Precomputes data for finding discrete logarithms modulo $m$: the Carmichael function
    /// $\lambda(m)$ and its prime factors.
    ///
    /// # Worst-case complexity
    /// $T(n) = \exp(O(\sqrt{n \log n}))$
    ///
    /// $M(n) = \exp(O(\sqrt{n \log n}))$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `m.significant_bits()`: the cost is
    /// that of factoring $m$ and $\lambda(m)$ with
    /// [`Factor::factor`](malachite_base::num::factorization::traits::Factor::factor).
    ///
    /// # Panics
    /// Panics if `m` is 0.
    #[inline]
    fn precompute_mod_discrete_log_data(m: &Natural) -> NaturalModDiscreteLogData {
        precompute_mod_discrete_log_data(m)
    }

    /// Finds the least discrete logarithm of a [`Natural`] modulo another [`Natural`] $m$, using
    /// data precomputed from $m$: the least $x \geq 0$ with $a^x \equiv b \pmod m$, where $b$ is
    /// `self` and $a$ is `base`, or `None` if there is no such $x$. The inputs must be already
    /// reduced modulo $m$. The first two [`Natural`]s are taken by reference and the third by
    /// value.
    ///
    /// `data` must be computed from $m$ by `precompute_mod_discrete_log_data`.
    ///
    /// The order of the base modulo the part of $m$ coprime to it is found from the Carmichael
    /// function $\lambda$; the logarithm modulo each prime power dividing the order is then found
    /// digit by digit, by the Pohlig–Hellman method, with a baby-step giant-step search for each
    /// digit, and the residues are combined with the Chinese remainder theorem. A base that is not
    /// invertible modulo $m$ is handled by checking the exponents less than the largest exponent of
    /// a prime of $m$ dividing the base, and then reducing to the part of $m$ coprime to the base.
    ///
    /// $$
    /// f(b, a, m) = \\begin{cases}
    ///     \operatorname{Some}(\min\\{x \in \mathbb{N} : a^x \equiv b \pmod m\\}) &
    ///         \text{if such an } x \text{ exists}, \\\\
    ///     \operatorname{None} & \text{otherwise}.
    /// \\end{cases}
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n, q) = O(n^3 \sqrt{q} \log n \log\log n)$
    ///
    /// $M(n, q) = O(n \sqrt{q})$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `m.significant_bits()`, and $q$ is the
    /// largest prime factor of the multiplicative order of the base: the cost is that of the
    /// baby-step giant-step searches, so this is practical only when the prime factors of the order
    /// are small.
    ///
    /// # Panics
    /// Panics if `self` or `base` is greater than or equal to `m`, or if the multiplicative order
    /// of `base` modulo the part of $m$ coprime to it has a prime factor of more than 80 bits. If
    /// `data` was not computed from `m`, the result is unspecified.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_base::num::modular::traits::ModDiscreteLogPrecomputed;
    /// use malachite_nz::natural::Natural;
    ///
    /// let m = Natural::from(15u32);
    /// let data = ModDiscreteLogPrecomputed::<Natural>::precompute_mod_discrete_log_data(&m);
    /// assert_eq!(
    ///     (&Natural::from(8u32)).mod_discrete_log_precomputed(&Natural::TWO, m.clone(), &data),
    ///     Some(Natural::from(3u32))
    /// );
    /// assert_eq!(
    ///     (&Natural::from(7u32)).mod_discrete_log_precomputed(&Natural::TWO, m.clone(), &data),
    ///     None
    /// );
    /// ```
    #[inline]
    fn mod_discrete_log_precomputed(
        self,
        base: &Natural,
        m: Natural,
        data: &NaturalModDiscreteLogData,
    ) -> Option<Natural> {
        mod_discrete_log_precomputed(self, base, &m, data)
    }
}

impl ModDiscreteLog<&Natural, &Natural> for &Natural {
    type Output = Natural;

    /// Finds the least discrete logarithm of a [`Natural`] modulo another [`Natural`] $m$: the
    /// least $x \geq 0$ with $a^x \equiv b \pmod m$, where $b$ is `self` and $a$ is `base`, or
    /// `None` if there is no such $x$. The inputs must be already reduced modulo $m$. All three
    /// [`Natural`]s are taken by reference.
    ///
    /// The order of the base modulo the part of $m$ coprime to it is found from the Carmichael
    /// function $\lambda$; the logarithm modulo each prime power dividing the order is then found
    /// digit by digit, by the Pohlig–Hellman method, with a baby-step giant-step search for each
    /// digit, and the residues are combined with the Chinese remainder theorem. A base that is not
    /// invertible modulo $m$ is handled by checking the exponents less than the largest exponent of
    /// a prime of $m$ dividing the base, and then reducing to the part of $m$ coprime to the base.
    ///
    /// $$
    /// f(b, a, m) = \\begin{cases}
    ///     \operatorname{Some}(\min\\{x \in \mathbb{N} : a^x \equiv b \pmod m\\}) &
    ///         \text{if such an } x \text{ exists}, \\\\
    ///     \operatorname{None} & \text{otherwise}.
    /// \\end{cases}
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n, q) = \exp(O(\sqrt{n \log n})) + O(n^3 \sqrt{q} \log n \log\log n)$
    ///
    /// $M(n, q) = \exp(O(\sqrt{n \log n})) + O(n \sqrt{q})$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `m.significant_bits()`, and $q$ is the
    /// largest prime factor of the multiplicative order of the base. The first term is the cost of
    /// factoring $m$ and $\lambda(m)$ with
    /// [`Factor::factor`](malachite_base::num::factorization::traits::Factor::factor), and the
    /// second that of the baby-step giant-step searches, so this is practical only when the prime
    /// factors of the order are small.
    ///
    /// # Panics
    /// Panics if `self` or `base` is greater than or equal to `m`, or if the multiplicative order
    /// of `base` modulo the part of $m$ coprime to it has a prime factor of more than 80 bits.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_base::num::modular::traits::ModDiscreteLog;
    /// use malachite_nz::natural::Natural;
    ///
    /// assert_eq!(
    ///     (&Natural::from(8u32)).mod_discrete_log(&Natural::TWO, &Natural::from(15u32)),
    ///     Some(Natural::from(3u32))
    /// );
    /// assert_eq!(
    ///     (&Natural::from(7u32)).mod_discrete_log(&Natural::TWO, &Natural::from(15u32)),
    ///     None
    /// );
    /// ```
    #[inline]
    fn mod_discrete_log(self, base: &Natural, m: &Natural) -> Option<Natural> {
        mod_discrete_log_precomputed(self, base, m, &precompute_mod_discrete_log_data(m))
    }
}

impl ModDiscreteLogPrecomputed<&Natural, &Natural> for &Natural {
    type Output = Natural;
    type Data = NaturalModDiscreteLogData;

    /// Precomputes data for finding discrete logarithms modulo $m$: the Carmichael function
    /// $\lambda(m)$ and its prime factors.
    ///
    /// # Worst-case complexity
    /// $T(n) = \exp(O(\sqrt{n \log n}))$
    ///
    /// $M(n) = \exp(O(\sqrt{n \log n}))$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `m.significant_bits()`: the cost is
    /// that of factoring $m$ and $\lambda(m)$ with
    /// [`Factor::factor`](malachite_base::num::factorization::traits::Factor::factor).
    ///
    /// # Panics
    /// Panics if `m` is 0.
    #[inline]
    fn precompute_mod_discrete_log_data(m: &&Natural) -> NaturalModDiscreteLogData {
        precompute_mod_discrete_log_data(m)
    }

    /// Finds the least discrete logarithm of a [`Natural`] modulo another [`Natural`] $m$, using
    /// data precomputed from $m$: the least $x \geq 0$ with $a^x \equiv b \pmod m$, where $b$ is
    /// `self` and $a$ is `base`, or `None` if there is no such $x$. The inputs must be already
    /// reduced modulo $m$. All three [`Natural`]s are taken by reference.
    ///
    /// `data` must be computed from $m$ by `precompute_mod_discrete_log_data`.
    ///
    /// The order of the base modulo the part of $m$ coprime to it is found from the Carmichael
    /// function $\lambda$; the logarithm modulo each prime power dividing the order is then found
    /// digit by digit, by the Pohlig–Hellman method, with a baby-step giant-step search for each
    /// digit, and the residues are combined with the Chinese remainder theorem. A base that is not
    /// invertible modulo $m$ is handled by checking the exponents less than the largest exponent of
    /// a prime of $m$ dividing the base, and then reducing to the part of $m$ coprime to the base.
    ///
    /// $$
    /// f(b, a, m) = \\begin{cases}
    ///     \operatorname{Some}(\min\\{x \in \mathbb{N} : a^x \equiv b \pmod m\\}) &
    ///         \text{if such an } x \text{ exists}, \\\\
    ///     \operatorname{None} & \text{otherwise}.
    /// \\end{cases}
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n, q) = O(n^3 \sqrt{q} \log n \log\log n)$
    ///
    /// $M(n, q) = O(n \sqrt{q})$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `m.significant_bits()`, and $q$ is the
    /// largest prime factor of the multiplicative order of the base: the cost is that of the
    /// baby-step giant-step searches, so this is practical only when the prime factors of the order
    /// are small.
    ///
    /// # Panics
    /// Panics if `self` or `base` is greater than or equal to `m`, or if the multiplicative order
    /// of `base` modulo the part of $m$ coprime to it has a prime factor of more than 80 bits. If
    /// `data` was not computed from `m`, the result is unspecified.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_base::num::modular::traits::ModDiscreteLogPrecomputed;
    /// use malachite_nz::natural::Natural;
    ///
    /// let m = Natural::from(15u32);
    /// let data = ModDiscreteLogPrecomputed::<Natural>::precompute_mod_discrete_log_data(&m);
    /// assert_eq!(
    ///     (&Natural::from(8u32)).mod_discrete_log_precomputed(&Natural::TWO, &m, &data),
    ///     Some(Natural::from(3u32))
    /// );
    /// assert_eq!(
    ///     (&Natural::from(7u32)).mod_discrete_log_precomputed(&Natural::TWO, &m, &data),
    ///     None
    /// );
    /// ```
    #[inline]
    fn mod_discrete_log_precomputed(
        self,
        base: &Natural,
        m: &Natural,
        data: &NaturalModDiscreteLogData,
    ) -> Option<Natural> {
        mod_discrete_log_precomputed(self, base, m, data)
    }
}
