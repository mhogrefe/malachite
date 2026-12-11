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

use crate::natural::Natural;
use crate::natural::factorization::factor::NaturalFactors;
use alloc::vec::Vec;
use malachite_base::num::arithmetic::traits::{DivExactAssign, Pow};
use malachite_base::num::basic::traits::{One, Zero};
use malachite_base::num::factorization::traits::{Divisors, Factor, UnorderedDivisors};

// A prime power p^e dividing n, and the exponent of p in the current divisor.
#[derive(Clone, Debug)]
struct OdometerDigit {
    p: Natural,
    e: u64,
    // p^e
    power: Natural,
    // the exponent of p in the current divisor, from 0 to e
    exponent: u64,
}

/// An iterator over the divisors of a [`Natural`], in an unspecified order.
///
/// This `struct` is created by [`UnorderedDivisors::unordered_divisors`] and
/// [`NaturalFactors::unordered_divisors`]; see their documentation for more.
#[derive(Clone, Debug)]
pub struct NaturalUnorderedDivisorsIterator {
    digits: Vec<OdometerDigit>,
    // the next divisor
    d: Natural,
    done: bool,
}

impl NaturalUnorderedDivisorsIterator {
    const fn empty() -> Self {
        Self {
            digits: Vec::new(),
            d: Natural::ZERO,
            done: true,
        }
    }
}

// This is the loop of _arith_divisors from arith/divisors.c, FLINT 3.7.0-dev: the exponents are
// advanced like an odometer, so each divisor is obtained from the previous one by a multiplication
// and possibly some exact divisions.
impl Iterator for NaturalUnorderedDivisorsIterator {
    type Item = Natural;

    fn next(&mut self) -> Option<Natural> {
        if self.done {
            return None;
        }
        let d = self.d.clone();
        for digit in &mut self.digits {
            if digit.exponent < digit.e {
                digit.exponent += 1;
                self.d *= &digit.p;
                return Some(d);
            }
            digit.exponent = 0;
            self.d.div_exact_assign(&digit.power);
        }
        // every digit wrapped around, so d is 1 again and all divisors have been produced
        self.done = true;
        Some(d)
    }
}

impl NaturalFactors {
    /// Returns the positive divisors of the number with this factorization, in ascending order.
    ///
    /// $f(p_1^{e_1} \cdots p_m^{e_m}) = (d_1, d_2, \ldots, d_r)$, where $d_1 < d_2 < \cdots < d_r$
    /// are the $r = \prod_ {i=1}^m (e_i + 1)$ positive divisors of $p_1^{e_1} \cdots p_m^{e_m}$.
    ///
    /// # Worst-case complexity
    /// $T(n, d) = O(dn \log d)$
    ///
    /// $M(n, d) = O(dn)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the number of bits of the number with
    /// this factorization, and $d$ is its number of divisors.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::Pow;
    /// use malachite_base::num::factorization::traits::Factor;
    /// use malachite_nz::natural::Natural;
    ///
    /// assert_eq!(
    ///     Natural::from(12u32).factor().divisors(),
    ///     &[1u32, 2, 3, 4, 6, 12]
    /// );
    ///
    /// // 10^20
    /// let divisors = Natural::from(10u32).pow(20).factor().divisors();
    /// assert_eq!(divisors.len(), 441);
    /// assert_eq!(divisors[..5], [1u32, 2, 4, 5, 8]);
    /// ```
    ///
    /// This is equivalent to `arith_divisors` from `arith.h`, FLINT 3.7.0-dev.
    pub fn divisors(&self) -> Vec<Natural> {
        let mut ds: Vec<Natural> = self.unordered_divisors().collect();
        ds.sort_unstable();
        ds
    }

    /// Returns an iterator over the positive divisors of the number with this factorization, in an
    /// unspecified order.
    ///
    /// The divisors are generated as products of prime powers, each from the previous one with one
    /// multiplication and possibly some exact divisions, so the iterator avoids the sort that
    /// [`NaturalFactors::divisors`] performs.
    ///
    /// # Worst-case complexity
    /// Constructing the iterator takes
    ///
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the number of bits of the number
    /// with this factorization. Each call to `next` then takes $O(n (\log n)^2 \log\log n)$ time
    /// and $O(n)$ additional memory.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::factorization::traits::Factor;
    /// use malachite_nz::natural::Natural;
    ///
    /// let factors = Natural::from(12u32).factor();
    /// let mut divisors: Vec<Natural> = factors.unordered_divisors().collect();
    /// divisors.sort_unstable();
    /// assert_eq!(divisors, &[1u32, 2, 3, 4, 6, 12]);
    /// ```
    pub fn unordered_divisors(&self) -> NaturalUnorderedDivisorsIterator {
        NaturalUnorderedDivisorsIterator {
            digits: self
                .iter()
                .map(|(p, e)| OdometerDigit {
                    p: p.clone(),
                    e: *e,
                    power: p.pow(*e),
                    exponent: 0,
                })
                .collect(),
            d: Natural::ONE,
            done: false,
        }
    }
}

impl Divisors for Natural {
    /// Returns the positive divisors of a [`Natural`], in ascending order.
    ///
    /// $f(n) = (d_1, d_2, \ldots, d_m)$, where $d_1 < d_2 < \cdots < d_m$ are the positive divisors
    /// of $n$. In particular, $f(1) = (1)$, and $f(0)$ is empty.
    ///
    /// # Worst-case complexity
    /// $T(n, d) = \exp(O(\sqrt{n \log n})) + O(dn \log d)$
    ///
    /// $M(n, d) = \exp(O(\sqrt{n \log n})) + O(dn)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `self.significant_bits()`, and $d$ is
    /// the number of divisors of `self`. The first term is the cost of factoring `self` with
    /// [`Factor::factor`](malachite_base::num::factorization::traits::Factor::factor).
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::Zero;
    /// use malachite_base::num::factorization::traits::Divisors;
    /// use malachite_nz::natural::Natural;
    ///
    /// assert!(Natural::ZERO.divisors().is_empty());
    /// assert_eq!(Natural::from(12u32).divisors(), &[1u32, 2, 3, 4, 6, 12]);
    ///
    /// // 2^64 + 1 = 274177 * 67280421310721
    /// let n = Natural::from_str("18446744073709551617").unwrap();
    /// assert_eq!(
    ///     n.divisors()
    ///         .iter()
    ///         .map(Natural::to_string)
    ///         .collect::<Vec<_>>(),
    ///     &["1", "274177", "67280421310721", "18446744073709551617"]
    /// );
    /// ```
    ///
    /// This is equivalent to `arith_divisors` from `arith.h`, FLINT 3.7.0-dev.
    fn divisors(&self) -> Vec<Self> {
        if let Ok(n) = u64::try_from(self) {
            return n.divisors().into_iter().map(Self::from).collect();
        }
        self.factor().divisors()
    }
}

impl UnorderedDivisors for Natural {
    type I = NaturalUnorderedDivisorsIterator;

    /// Returns an iterator over the positive divisors of a [`Natural`], in an unspecified order.
    ///
    /// The divisors are generated as products of prime powers, each from the previous one with one
    /// multiplication and possibly some exact divisions, so the iterator avoids the sort that
    /// [`Divisors::divisors`] performs. The iterator over the divisors of 0 is empty.
    ///
    /// # Worst-case complexity
    /// Constructing the iterator takes
    ///
    /// $T(n) = \exp(O(\sqrt{n \log n}))$
    ///
    /// $M(n) = \exp(O(\sqrt{n \log n}))$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `self.significant_bits()`. The cost
    /// is that of factoring `self` with
    /// [`Factor::factor`](malachite_base::num::factorization::traits::Factor::factor). Each call to
    /// `next` then takes $O(n (\log n)^2 \log\log n)$ time and $O(n)$ additional memory.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::Zero;
    /// use malachite_base::num::factorization::traits::UnorderedDivisors;
    /// use malachite_nz::natural::Natural;
    ///
    /// assert_eq!(Natural::ZERO.unordered_divisors().count(), 0);
    ///
    /// let mut divisors: Vec<Natural> = Natural::from(12u32).unordered_divisors().collect();
    /// divisors.sort_unstable();
    /// assert_eq!(divisors, &[1u32, 2, 3, 4, 6, 12]);
    /// ```
    fn unordered_divisors(&self) -> NaturalUnorderedDivisorsIterator {
        if *self == 0u32 {
            NaturalUnorderedDivisorsIterator::empty()
        } else {
            self.factor().unordered_divisors()
        }
    }
}
