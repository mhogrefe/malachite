// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::gaussian_integer::GaussianInteger;
use crate::integer::Integer;
use crate::natural::Natural;
use alloc::vec::Vec;
use core::cmp::Ordering::*;
use core::fmt::{self, Display, Formatter, Write};
use malachite_base::num::arithmetic::traits::{
    AbsSquared, CheckedSqrt, Conjugate, DivExactAssign, MulSubMul, Pow, Sign, Square, UnsignedAbs,
};
use malachite_base::num::basic::traits::{One, Two, Zero};
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::factorization::traits::Factor;
use malachite_base::num::logic::traits::BitAccess;
use malachite_base::num::modular::traits::{DivisibleBy, ModPowerOf2, ModSqrt};
use malachite_base::num::number_theory::traits::Gcd;

/// The factorization of a nonzero [`GaussianInteger`] into a unit and Gaussian primes, as returned
/// by [`Factor::factor`].
///
/// A nonzero Gaussian integer $n$ is written as $n = i^k \prod_j \pi_j^{e_j}$, where $k \in \\{0,
/// 1, 2, 3\\}$, each $\pi_j$ is a Gaussian prime in canonical unit form (see
/// [`canonicalize_gaussian_unit`](GaussianInteger::canonicalize_gaussian_unit)), and each $e_j$ is
/// positive. The primes are ordered by norm, and a conjugate pair with the same norm by argument,
/// from smallest to largest.
///
/// It is iterated over, by value or by reference, as pairs `(GaussianInteger, u64)`; the unit is
/// given by [`unit_i_pow`](Self::unit_i_pow). It is displayed with the unit first, omitted when it
/// is 1, and the primes after it, parenthesized when they have both a real and an imaginary part:
/// for example, `-i×(1+i)^2×3×(2-i)`.
#[derive(Clone, Debug, Default, Eq, Hash, PartialEq)]
pub struct GaussianIntegerFactors {
    unit_i_pow: u8,
    factors: Vec<(GaussianInteger, u64)>,
}

impl GaussianIntegerFactors {
    /// Returns the $k \in \\{0, 1, 2, 3\\}$ such that the factored value is $i^k$ times the product
    /// of the prime powers.
    ///
    /// # Worst-case complexity
    /// Constant time and additional memory.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::factorization::traits::Factor;
    /// use malachite_nz::gaussian_integer::GaussianInteger;
    /// use std::str::FromStr;
    ///
    /// let f = |s| GaussianInteger::from_str(s).unwrap().factor();
    /// assert_eq!(f("1").unit_i_pow(), 0);
    /// assert_eq!(f("100").unit_i_pow(), 2);
    /// assert_eq!(f("2").unit_i_pow(), 3);
    /// ```
    #[inline]
    pub const fn unit_i_pow(&self) -> u8 {
        self.unit_i_pow
    }

    /// Returns the number of distinct Gaussian primes in the factorization.
    ///
    /// # Worst-case complexity
    /// Constant time and additional memory.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::factorization::traits::Factor;
    /// use malachite_nz::gaussian_integer::GaussianInteger;
    /// use std::str::FromStr;
    ///
    /// let f = |s| GaussianInteger::from_str(s).unwrap().factor();
    /// assert_eq!(f("i").len(), 0);
    /// assert_eq!(f("100").len(), 3);
    /// ```
    #[inline]
    pub const fn len(&self) -> usize {
        self.factors.len()
    }

    /// Returns whether the factorization has no Gaussian primes, which is the case exactly when the
    /// factored value is a unit.
    ///
    /// # Worst-case complexity
    /// Constant time and additional memory.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::factorization::traits::Factor;
    /// use malachite_nz::gaussian_integer::GaussianInteger;
    /// use std::str::FromStr;
    ///
    /// let f = |s| GaussianInteger::from_str(s).unwrap().factor();
    /// assert!(f("-i").is_empty());
    /// assert!(!f("2").is_empty());
    /// ```
    #[inline]
    pub const fn is_empty(&self) -> bool {
        self.factors.is_empty()
    }

    /// Iterates over the pairs $(\pi, e)$ of the factorization by reference, where $\pi$ is a
    /// Gaussian prime in canonical unit form and $e$ is its exponent, ordered by norm and then by
    /// argument.
    ///
    /// # Worst-case complexity
    /// Constant time and additional memory.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::factorization::traits::Factor;
    /// use malachite_nz::gaussian_integer::GaussianInteger;
    /// use std::str::FromStr;
    ///
    /// let factors = GaussianInteger::from_str("10+5i").unwrap().factor();
    /// let pairs: Vec<(String, u64)> = factors.iter().map(|(p, e)| (p.to_string(), *e)).collect();
    /// assert_eq!(pairs, &[("2-i".to_string(), 1), ("2+i".to_string(), 2)]);
    /// ```
    #[inline]
    pub fn iter(&self) -> core::slice::Iter<'_, (GaussianInteger, u64)> {
        self.factors.iter()
    }
}

impl IntoIterator for GaussianIntegerFactors {
    type IntoIter = alloc::vec::IntoIter<(GaussianInteger, u64)>;
    type Item = (GaussianInteger, u64);

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.factors.into_iter()
    }
}

impl<'a> IntoIterator for &'a GaussianIntegerFactors {
    type IntoIter = core::slice::Iter<'a, (GaussianInteger, u64)>;
    type Item = &'a (GaussianInteger, u64);

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.factors.iter()
    }
}

impl Display for GaussianIntegerFactors {
    /// Writes the factorization with the unit first, as `i`, `-1`, or `-i`, and omitted when it is
    /// 1, followed by the prime powers `p^e` separated by `×`, with exponents of 1 omitted and
    /// primes with both a real and an imaginary part parenthesized. The factorization of 1 is
    /// written `1`.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the total number of significant bits
    /// of the parts of the primes.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::factorization::traits::Factor;
    /// use malachite_nz::gaussian_integer::GaussianInteger;
    /// use std::str::FromStr;
    ///
    /// let f = |s| GaussianInteger::from_str(s).unwrap().factor().to_string();
    /// assert_eq!(f("1"), "1");
    /// assert_eq!(f("-i"), "-i");
    /// assert_eq!(f("3"), "3");
    /// assert_eq!(f("2"), "-i×(1+i)^2");
    /// assert_eq!(f("100"), "-1×(1+i)^4×(2-i)^2×(2+i)^2");
    /// ```
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        let unit = match self.unit_i_pow {
            0 => None,
            1 => Some("i"),
            2 => Some("-1"),
            _ => Some("-i"),
        };
        let mut first = true;
        if let Some(unit) = unit {
            f.write_str(unit)?;
            first = false;
        } else if self.factors.is_empty() {
            return f.write_char('1');
        }
        for (p, e) in &self.factors {
            if !first {
                f.write_char('×')?;
            }
            first = false;
            if p.real != 0u32 && p.imaginary != 0u32 {
                write!(f, "({p})")?;
            } else {
                write!(f, "{p}")?;
            }
            if *e != 1 {
                write!(f, "^{e}")?;
            }
        }
        Ok(())
    }
}

// For a prime p congruent to 1 mod 4, finds the A > B > 0 with A^2 + B^2 = p, so that A + Bi and A
// - Bi are the two Gaussian primes above p, both in canonical unit form. This is the
// Hermite–Serret algorithm: if r^2 = -1 mod p, the Euclidean algorithm on p and r reaches a
// remainder below sqrt(p) that is one of A and B.
fn split_prime(p: &Natural) -> (Integer, Integer) {
    let mut u = p.clone();
    let mut v = (p - Natural::ONE).mod_sqrt(p).unwrap();
    while (&v).square() > *p {
        let w = &u % &v;
        u = v;
        v = w;
    }
    let w = (p - (&v).square()).checked_sqrt().unwrap();
    if v > w {
        (Integer::from(v), Integer::from(w))
    } else {
        (Integer::from(w), Integer::from(v))
    }
}

// Adds the factorization of the rational integer q to `factors`, returning the power of i that the
// factorization needs as its unit: 2 = -i(1 + i)^2, a prime congruent to 3 mod 4 is a Gaussian
// prime, and a prime congruent to 1 mod 4 is (A + Bi)(A - Bi).
fn push_rational_factors(factors: &mut Vec<(Natural, GaussianInteger, u64)>, q: &Natural) -> u64 {
    let mut unit_i_pow = 0;
    for (p, e) in q.factor() {
        if p == 2u32 {
            factors.push((Natural::TWO, one_plus_i(), e << 1));
            unit_i_pow = 3 * e;
        } else if p.get_bit(1) {
            factors.push((
                (&p).square(),
                GaussianInteger {
                    real: Integer::from(p),
                    imaginary: Integer::ZERO,
                },
                e,
            ));
        } else {
            let (a, b) = split_prime(&p);
            factors.push((
                p.clone(),
                GaussianInteger {
                    real: a.clone(),
                    imaginary: -&b,
                },
                e,
            ));
            factors.push((
                p,
                GaussianInteger {
                    real: a,
                    imaginary: b,
                },
                e,
            ));
        }
    }
    unit_i_pow
}

#[inline]
const fn one_plus_i() -> GaussianInteger {
    GaussianInteger {
        real: Integer::ONE,
        imaginary: Integer::ONE,
    }
}

impl Factor for GaussianInteger {
    type FACTORS = GaussianIntegerFactors;

    /// Returns the factorization of a [`GaussianInteger`] into a unit and Gaussian primes. The
    /// [`GaussianInteger`] is taken by reference.
    ///
    /// The result is a [`GaussianIntegerFactors`]: a power of $i$ and pairs $(\pi, e)$, where $\pi$
    /// is a Gaussian prime in canonical unit form (see
    /// [`canonicalize_gaussian_unit`](GaussianInteger::canonicalize_gaussian_unit)) and $e$ is its
    /// positive exponent, ordered by norm and then by argument. Every prime is proven prime.
    ///
    /// The value is written as $g x$, where $g$ is the gcd of its real and imaginary parts and $x$
    /// is primitive, and $g$ is factored as a [`Natural`]: 2 becomes $-i(1 + i)^2$, a prime
    /// congruent to 3 mod 4 stays prime, and a prime $p$ congruent to 1 mod 4 becomes $(A + Bi)(A -
    /// Bi)$, where $A^2 + B^2 = p$, found from a square root of $-1$ modulo $p$ with the
    /// Hermite–Serret algorithm. The factor $1 + i$ is removed from $x$ at most once, and then
    /// the norm of $x$ is factored: each of its primes $p$ is congruent to 1 mod 4, and since $x$
    /// is primitive, only one of the two Gaussian primes above $p$ divides it, which a single
    /// divisibility test modulo $p$ decides.
    ///
    /// # Worst-case complexity
    /// $T(n) = \exp(O(\sqrt{n \log n}))$
    ///
    /// $M(n) = \exp(O(\sqrt{n \log n}))$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts. The cost is that of factoring the norm, a [`Natural`]
    /// of up to $2n$ bits, with [`Natural`]'s [`Factor`] implementation.
    ///
    /// # Panics
    /// Panics if `self` is 0.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::factorization::traits::Factor;
    /// use malachite_nz::gaussian_integer::GaussianInteger;
    /// use std::str::FromStr;
    ///
    /// let f = |s| GaussianInteger::from_str(s).unwrap().factor().to_string();
    /// assert_eq!(f("i"), "i");
    /// assert_eq!(f("5"), "(2-i)×(2+i)");
    /// assert_eq!(f("1+2i"), "i×(2-i)");
    /// assert_eq!(f("-7+24i"), "(2+i)^4");
    /// assert_eq!(f("1000000007"), "1000000007");
    /// assert_eq!(
    ///     f("123456789+987654321i"),
    ///     "(1+i)×3^2×(13+8i)×(551-366i)×(5945+4964i)"
    /// );
    /// ```
    fn factor(&self) -> GaussianIntegerFactors {
        assert!(*self != 0u32, "Cannot factor 0");
        // (norm, prime, exponent)
        let mut factors: Vec<(Natural, Self, u64)> = Vec::new();
        // Write self = g * x, where g is the gcd of the parts and x is primitive, and factor g as a
        // rational integer.
        let g = self
            .real
            .unsigned_abs_ref()
            .gcd(self.imaginary.unsigned_abs_ref());
        let mut unit_i_pow = push_rational_factors(&mut factors, &g);
        let mut x = self.clone();
        let g = Integer::from(g);
        x.real.div_exact_assign(&g);
        x.imaginary.div_exact_assign(&g);
        // A primitive x is divisible by 1 + i at most once.
        let k = x.remove_one_plus_i_assign();
        if k != 0 {
            factors.push((Natural::TWO, one_plus_i(), k));
        }
        // The norm of x is now odd, and since x is primitive, every prime p dividing it is
        // congruent to 1 mod 4, and exactly one of the two Gaussian primes above p divides x. A +
        // Bi divides c + di exactly when p divides cB - dA, since i = -A/B modulo A + Bi.
        let norm = (&x).abs_squared().unsigned_abs();
        for (p, e) in norm.factor() {
            let (a, b) = split_prime(&p);
            let p_int = Integer::from(&p);
            let pi = if (&x.real)
                .mul_sub_mul(&b, &x.imaginary, &a)
                .divisible_by(&p_int)
            {
                Self {
                    real: a,
                    imaginary: b,
                }
            } else {
                Self {
                    real: a,
                    imaginary: -b,
                }
            };
            // x / pi^e = x * conj(pi)^e / p^e
            x *= (&pi).conjugate().pow(e);
            let q = p_int.pow(e);
            x.real.div_exact_assign(&q);
            x.imaginary.div_exact_assign(&q);
            factors.push((p, pi, e));
        }
        // What remains is a unit: 1, i, -1, or -i.
        unit_i_pow += match x.imaginary.sign() {
            Equal => {
                if x.real > 0u32 {
                    0
                } else {
                    2
                }
            }
            Greater => 1,
            Less => 3,
        };
        // Sort by norm and then argument, and merge the primes found in both g and x.
        factors.sort_unstable_by(|(m, p, _), (n, q, _)| {
            m.cmp(n).then_with(|| p.imaginary.cmp(&q.imaginary))
        });
        let mut merged: Vec<(Self, u64)> = Vec::with_capacity(factors.len());
        for (_, p, e) in factors {
            if let Some((last, last_e)) = merged.last_mut()
                && *last == p
            {
                *last_e += e;
            } else {
                merged.push((p, e));
            }
        }
        GaussianIntegerFactors {
            unit_i_pow: u8::exact_from(unit_i_pow.mod_power_of_2(2)),
            factors: merged,
        }
    }
}
