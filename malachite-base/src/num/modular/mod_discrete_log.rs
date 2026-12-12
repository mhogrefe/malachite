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

use crate::num::basic::unsigneds::PrimitiveUnsigned;
use crate::num::modular::mod_sqrt::mod_pow_full_width;
use crate::num::modular::traits::{ModDiscreteLog, ModDiscreteLogPrecomputed, ModMulPrecomputed};
use crate::rounding_modes::RoundingMode::*;
use alloc::vec::Vec;
use core::fmt::{self, Debug, Formatter};

/// Data precomputed from a modulus $m$ for finding discrete logarithms modulo $m$: the
/// factorization of $m$, the Carmichael function $\lambda(m)$ (the exponent of the multiplicative
/// group modulo $m$) and its prime factors, and the data for multiplying modulo $m$.
pub struct ModDiscreteLogData<T: PrimitiveUnsigned> {
    factors: Vec<(T, u64)>,
    lambda: T,
    primes: Vec<T>,
    mul_data: <T as ModMulPrecomputed<T, T>>::Data,
}

impl<T: PrimitiveUnsigned> Clone for ModDiscreteLogData<T>
where
    <T as ModMulPrecomputed<T, T>>::Data: Clone,
{
    fn clone(&self) -> Self {
        Self {
            factors: self.factors.clone(),
            lambda: self.lambda,
            primes: self.primes.clone(),
            mul_data: self.mul_data.clone(),
        }
    }
}

impl<T: PrimitiveUnsigned> Debug for ModDiscreteLogData<T> {
    // The multiplication data is determined by the modulus, so it is left out.
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_struct("ModDiscreteLogData")
            .field("factors", &self.factors)
            .field("lambda", &self.lambda)
            .field("primes", &self.primes)
            .finish()
    }
}

impl<T: PrimitiveUnsigned> PartialEq for ModDiscreteLogData<T> {
    // The multiplication data is determined by the modulus, so it is not compared.
    fn eq(&self, other: &Self) -> bool {
        self.factors == other.factors && self.lambda == other.lambda && self.primes == other.primes
    }
}

impl<T: PrimitiveUnsigned> Eq for ModDiscreteLogData<T> {}

// The Carmichael function lambda(m), the least positive e with a^e = 1 mod m for every a coprime to
// m, from the factorization of m: lambda(p^k) is p^(k - 1) (p - 1) for odd p, and lambda(2) = 1,
// lambda(4) = 2, lambda(2^k) = 2^(k - 2) for k >= 3; lambda of a product of coprime prime powers is
// the LCM of theirs.
fn carmichael_lambda<T: PrimitiveUnsigned>(factors: &[(T, u64)]) -> T {
    let mut lambda = T::ONE;
    for &(p, k) in factors {
        let lambda_p = if p == T::TWO {
            if k < 3 {
                T::power_of_2(k - 1)
            } else {
                T::power_of_2(k - 2)
            }
        } else {
            p.pow(k - 1) * (p - T::ONE)
        };
        lambda.lcm_assign(lambda_p);
    }
    lambda
}

fn precompute_mod_discrete_log_data<T: PrimitiveUnsigned>(m: T) -> ModDiscreteLogData<T> {
    assert_ne!(m, T::ZERO);
    let factors: Vec<(T, u64)> = m
        .factor()
        .into_iter()
        .map(|(p, k)| (p, u64::from(k)))
        .collect();
    let lambda = carmichael_lambda(&factors);
    let primes = lambda.factor().into_iter().map(|(q, _)| q).collect();
    ModDiscreteLogData {
        factors,
        lambda,
        primes,
        mul_data: T::precompute_mod_mul_data(&m),
    }
}

// A table for finding discrete logarithms to the base gamma, which has prime order q, by baby steps
// and giant steps: the powers gamma^k for k < steps = ceil(sqrt(q)), sorted, and gamma^(-steps).
//
// This is bsgs_table_init from ulong_extras/discrete_log_bsgs.c, FLINT 3.7.0-dev, with the order of
// gamma in place of the modulus.
struct SubgroupTable<T> {
    steps: T,
    table: Vec<(T, T)>,
    giant: T,
}

impl<T: PrimitiveUnsigned> SubgroupTable<T> {
    fn new(gamma: T, q: T, m: T, data: &<T as ModMulPrecomputed<T, T>>::Data) -> Self {
        let steps = q.ceiling_sqrt();
        assert!(
            steps.significant_bits() <= 40,
            "the multiplicative order of the base has a prime factor too large for a \
            baby-step giant-step table"
        );
        let mut table: Vec<(T, T)> = Vec::with_capacity(steps.exact_into());
        let mut power = T::ONE;
        let mut k = T::ZERO;
        while k < steps {
            table.push((power, k));
            power.mod_mul_precomputed_assign(gamma, m, data);
            k += T::ONE;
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
    fn log(&self, h: T, m: T, data: &<T as ModMulPrecomputed<T, T>>::Data) -> Option<T> {
        let mut c = h;
        let mut i = T::ZERO;
        while i < self.steps {
            let j = self.table.partition_point(|&(x, _)| x < c);
            if j < self.table.len() && self.table[j].0 == c {
                return Some(i * self.steps + self.table[j].1);
            }
            c.mod_mul_precomputed_assign(self.giant, m, data);
            i += T::ONE;
        }
        None
    }
}

// The least x >= 0 with a^x = b mod m, and the order of a, for a invertible modulo m, where lambda
// is lambda(m) and primes are its prime factors (or a superset of them). The order of a, which
// divides lambda(m), is found first; the logarithm modulo each prime power q^e dividing the order
// is then found digit by digit, as in the Pohlig–Hellman method of
// nmod_discrete_log_pohlig_hellman_run from nmod_vec/discrete_log_pohlig_hellman.c, FLINT
// 3.7.0-dev, but in the subgroup generated by a rather than in the whole multiplicative group
// modulo a prime, and the residues are combined with the Chinese remainder theorem. Every solution
// is congruent to x modulo the order, so the residue is the least solution, and it is checked at
// the end, since b need not be a power of a.
fn invertible_log<T: PrimitiveUnsigned>(
    b: T,
    a: T,
    m: T,
    lambda: T,
    primes: &[T],
    mul_data: &<T as ModMulPrecomputed<T, T>>::Data,
) -> Option<(T, T)> {
    let one = T::ONE.mod_op(m);
    // The order of a
    let mut order = lambda;
    for &q in primes {
        while order.divisible_by(q) && mod_pow_full_width(a, order / q, m, mul_data) == one {
            order /= q;
        }
    }
    let mut x = T::ZERO;
    let mut modulus = T::ONE;
    for &q in primes {
        let mut qe = T::ONE;
        let mut e = 0u64;
        while (order / qe).divisible_by(q) {
            qe *= q;
            e += 1;
        }
        if e == 0 {
            continue;
        }
        let cofactor = order / qe;
        // a_q has order q^e, and gamma has order q
        let a_q = mod_pow_full_width(a, cofactor, m, mul_data);
        let a_q_inverse = a_q.mod_inverse(m).unwrap();
        let b_q = mod_pow_full_width(b, cofactor, m, mul_data);
        let mut gamma_exp = qe / q;
        let gamma = mod_pow_full_width(a_q, gamma_exp, m, mul_data);
        let table = SubgroupTable::new(gamma, q, m, mul_data);
        let mut x_q = T::ZERO;
        let mut q_power = T::ONE;
        for _ in 0..e {
            let h = mod_pow_full_width(a_q_inverse, x_q, m, mul_data)
                .mod_mul_precomputed(b_q, m, mul_data);
            let h = mod_pow_full_width(h, gamma_exp, m, mul_data);
            let d = table.log(h, m, mul_data)?;
            x_q += d * q_power;
            q_power *= q;
            gamma_exp /= q;
        }
        // Combine x mod modulus with x_q mod q^e
        let t = x_q
            .mod_sub(x % qe, qe)
            .mod_mul((modulus % qe).mod_inverse(qe).unwrap(), qe);
        x += modulus * t;
        modulus *= qe;
    }
    if mod_pow_full_width(a, x, m, mul_data) == b {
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
fn mod_discrete_log_precomputed<T: PrimitiveUnsigned>(
    b: T,
    a: T,
    m: T,
    data: &ModDiscreteLogData<T>,
) -> Option<T> {
    assert!(b < m, "b must be reduced modulo m");
    assert!(a < m, "a must be reduced modulo m");
    if a.coprime_with(m) {
        return invertible_log(b, a, m, data.lambda, &data.primes, &data.mul_data).map(|p| p.0);
    }
    let mut k_max = 0;
    let mut m_2_factors = Vec::new();
    for &(p, k) in &data.factors {
        if a.divisible_by(p) {
            k_max = k_max.max(k);
        } else {
            m_2_factors.push((p, k));
        }
    }
    let mut power = T::ONE.mod_op(m);
    for x in 0..k_max {
        if power == b {
            return Some(T::exact_from(x));
        }
        power.mod_mul_precomputed_assign(a, m, &data.mul_data);
    }
    let m_2: T = m_2_factors.iter().map(|&(p, k)| p.pow(k)).product();
    let m_1 = m / m_2;
    if !b.divisible_by(m_1) {
        return None;
    }
    let k_max = T::exact_from(k_max);
    if m_2 == T::ONE {
        return Some(k_max);
    }
    // lambda(m_2) divides lambda(m), so its prime factors are among those of lambda(m)
    let (x, order) = invertible_log(
        b % m_2,
        a % m_2,
        m_2,
        carmichael_lambda(&m_2_factors),
        &data.primes,
        &T::precompute_mod_mul_data(&m_2),
    )?;
    Some(if x >= k_max {
        x
    } else {
        x + (k_max - x).div_round(order, Ceiling).0 * order
    })
}

macro_rules! impl_mod_discrete_log {
    ($t:ident) => {
        impl ModDiscreteLog<$t> for $t {
            type Output = $t;

            /// Finds the least discrete logarithm of a number modulo another number $m$: the least
            /// $x \geq 0$ with $a^x \equiv b \pmod m$, where $b$ is `self` and $a$ is `base`, or
            /// `None` if there is no such $x$. The inputs must be already reduced modulo $m$.
            ///
            /// The order of the base modulo the part of $m$ coprime to it is found from the
            /// Carmichael function $\lambda$; the logarithm modulo each prime power dividing the
            /// order is then found digit by digit, by the Pohlig–Hellman method, with a baby-step
            /// giant-step search for each digit, and the residues are combined with the Chinese
            /// remainder theorem. A base that is not invertible modulo $m$ is handled by checking
            /// the exponents less than the largest exponent of a prime of $m$ dividing the base,
            /// and then reducing to the part of $m$ coprime to the base.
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
            /// $T(n, q) = \exp(O(\sqrt{n \log n})) + O(n \sqrt{q})$
            ///
            /// $M(n, q) = \exp(O(\sqrt{n \log n})) + O(\sqrt{q})$
            ///
            /// where $T$ is time, $M$ is additional memory, $n$ is `m.significant_bits()`, and $q$
            /// is the largest prime factor of the multiplicative order of the base. The first term
            /// is the cost of factoring $m$ and $\lambda(m)$, and the second that of the baby-step
            /// giant-step searches, so this is practical only when the prime factors of the order
            /// are small.
            ///
            /// # Panics
            /// Panics if `self` or `base` is greater than or equal to `m`, or if the multiplicative
            /// order of `base` modulo the part of $m$ coprime to it has a prime factor of more than
            /// 80 bits.
            ///
            /// # Examples
            /// See [here](super::mod_discrete_log#mod_discrete_log).
            #[inline]
            fn mod_discrete_log(self, base: $t, m: $t) -> Option<$t> {
                mod_discrete_log_precomputed(self, base, m, &precompute_mod_discrete_log_data(m))
            }
        }

        impl ModDiscreteLogPrecomputed<$t> for $t {
            type Output = $t;
            type Data = ModDiscreteLogData<$t>;

            /// Precomputes data for finding discrete logarithms modulo $m$: the factorization of
            /// $m$, and the Carmichael function $\lambda(m)$ and its prime factors.
            ///
            /// # Worst-case complexity
            /// $T(n) = \exp(O(\sqrt{n \log n}))$
            ///
            /// $M(n) = \exp(O(\sqrt{n \log n}))$
            ///
            /// where $T$ is time, $M$ is additional memory, and $n$ is `m.significant_bits()`: the
            /// cost is that of factoring $m$ and $\lambda(m)$.
            ///
            /// # Panics
            /// Panics if `m` is 0.
            ///
            /// # Examples
            /// See [here](super::mod_discrete_log#mod_discrete_log_precomputed).
            #[inline]
            fn precompute_mod_discrete_log_data(m: &$t) -> ModDiscreteLogData<$t> {
                precompute_mod_discrete_log_data(*m)
            }

            /// Finds the least discrete logarithm of a number modulo another number $m$, using data
            /// precomputed from $m$: the least $x \geq 0$ with $a^x \equiv b \pmod m$, where $b$ is
            /// `self` and $a$ is `base`, or `None` if there is no such $x$. The inputs must be
            /// already reduced modulo $m$, and `data` must be computed from $m$ by
            /// `precompute_mod_discrete_log_data`.
            ///
            /// The order of the base modulo the part of $m$ coprime to it is found from the
            /// Carmichael function $\lambda$; the logarithm modulo each prime power dividing the
            /// order is then found digit by digit, by the Pohlig–Hellman method, with a baby-step
            /// giant-step search for each digit, and the residues are combined with the Chinese
            /// remainder theorem. A base that is not invertible modulo $m$ is handled by checking
            /// the exponents less than the largest exponent of a prime of $m$ dividing the base,
            /// and then reducing to the part of $m$ coprime to the base.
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
            /// $T(n, q) = O(n \sqrt{q})$
            ///
            /// $M(q) = O(\sqrt{q})$
            ///
            /// where $T$ is time, $M$ is additional memory, $n$ is `m.significant_bits()`, and $q$
            /// is the largest prime factor of the multiplicative order of the base: the cost is
            /// that of the baby-step giant-step searches, so this is practical only when the prime
            /// factors of the order are small.
            ///
            /// # Panics
            /// Panics if `self` or `base` is greater than or equal to `m`, or if the multiplicative
            /// order of `base` modulo the part of $m$ coprime to it has a prime factor of more than
            /// 80 bits. If `data` was not computed from `m`, the result is unspecified.
            ///
            /// # Examples
            /// See [here](super::mod_discrete_log#mod_discrete_log_precomputed).
            #[inline]
            fn mod_discrete_log_precomputed(
                self,
                base: $t,
                m: $t,
                data: &ModDiscreteLogData<$t>,
            ) -> Option<$t> {
                mod_discrete_log_precomputed(self, base, m, data)
            }
        }
    };
}
apply_to_unsigneds!(impl_mod_discrete_log);
