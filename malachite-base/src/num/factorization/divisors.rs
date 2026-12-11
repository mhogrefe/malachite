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

use crate::num::basic::unsigneds::PrimitiveUnsigned;
use crate::num::conversion::traits::WrappingFrom;
use crate::num::factorization::traits::{Divisors, UnorderedDivisors};
use crate::num::logic::traits::BitAccess;
use alloc::vec::Vec;

// This is FLINT_NUM_TINY_DIVISORS from arith/divisors.c, FLINT 3.7.0-dev, on a 64-bit machine.
const NUM_TINY_DIVISORS: usize = 64;

// Bit k of entry n is set if k divides n, for 1 <= k <= n.
const fn tiny_divisors_lookup() -> [u64; NUM_TINY_DIVISORS] {
    let mut lookup = [0; NUM_TINY_DIVISORS];
    let mut n = 1;
    while n < NUM_TINY_DIVISORS {
        let mut k = 1;
        while k <= n {
            if n.is_multiple_of(k) {
                lookup[n] |= 1 << k;
            }
            k += 1;
        }
        n += 1;
    }
    lookup
}

// This is FLINT_TINY_DIVISORS_LOOKUP from arith/divisors.c, FLINT 3.7.0-dev, computed rather than
// listed. FLINT_TINY_DIVISORS_SIZE is the population count of each entry.
const TINY_DIVISORS_LOOKUP: [u64; NUM_TINY_DIVISORS] = tiny_divisors_lookup();

// A prime power p^e dividing n, and the exponent of p in the current divisor.
#[derive(Clone, Debug)]
struct OdometerDigit<T> {
    p: T,
    e: u8,
    // p^e
    power: T,
    // the exponent of p in the current divisor, from 0 to e
    exponent: u8,
}

/// An iterator over the divisors of a number, in an unspecified order.
///
/// This `struct` is created by [`UnorderedDivisors::unordered_divisors`]; see its documentation for
/// more.
#[derive(Clone, Debug)]
pub struct UnorderedDivisorsIterator<T: PrimitiveUnsigned> {
    digits: Vec<OdometerDigit<T>>,
    // the next divisor
    d: T,
    done: bool,
}

impl<T: PrimitiveUnsigned> UnorderedDivisorsIterator<T> {
    fn new(n: T) -> Self {
        let digits = if n == T::ZERO {
            Vec::new()
        } else {
            n.factor()
                .into_iter()
                .map(|(p, e)| OdometerDigit {
                    p,
                    e,
                    power: p.pow(u64::from(e)),
                    exponent: 0,
                })
                .collect()
        };
        Self {
            digits,
            d: T::ONE,
            done: n == T::ZERO,
        }
    }
}

// This is the loop of _arith_divisors from arith/divisors.c, FLINT 3.7.0-dev: the exponents are
// advanced like an odometer, so each divisor is obtained from the previous one by a multiplication
// and possibly some exact divisions.
impl<T: PrimitiveUnsigned> Iterator for UnorderedDivisorsIterator<T> {
    type Item = T;

    fn next(&mut self) -> Option<T> {
        if self.done {
            return None;
        }
        let d = self.d;
        for digit in &mut self.digits {
            if digit.exponent < digit.e {
                digit.exponent += 1;
                self.d *= digit.p;
                return Some(d);
            }
            digit.exponent = 0;
            self.d.div_exact_assign(digit.power);
        }
        // every digit wrapped around, so d is 1 again and all divisors have been produced
        self.done = true;
        Some(d)
    }
}

// This is arith_divisors from arith/divisors.c, FLINT 3.7.0-dev, returning an empty `Vec` for n =
// 0.
fn divisors<T: PrimitiveUnsigned>(n: T) -> Vec<T> {
    if n < T::from(64u8) {
        // This is _arith_divisors_tiny from arith/divisors.c, FLINT 3.7.0-dev.
        let i: usize = n.wrapping_into();
        let lookup = TINY_DIVISORS_LOOKUP[i];
        let mut ds = Vec::with_capacity(usize::wrapping_from(lookup.count_ones()));
        for k in 1..=i {
            if lookup.get_bit(u64::wrapping_from(k)) {
                ds.push(T::wrapping_from(k));
            }
        }
        return ds;
    }
    let mut ds: Vec<T> = UnorderedDivisorsIterator::new(n).collect();
    ds.sort_unstable();
    ds
}

macro_rules! impl_divisors {
    ($t:ident) => {
        impl Divisors for $t {
            /// Returns the positive divisors of a number, in ascending order.
            ///
            /// $f(n) = (d_1, d_2, \ldots, d_m)$, where $d_1 < d_2 < \cdots < d_m$ are the positive
            /// divisors of $n$. In particular, $f(1) = (1)$, and $f(0)$ is empty.
            ///
            /// # Worst-case complexity
            /// $T(n, d) = \exp(O(\sqrt{n \log n})) + O(d \log d)$
            ///
            /// $M(n, d) = \exp(O(\sqrt{n \log n})) + O(d)$
            ///
            /// where $T$ is time, $M$ is additional memory, $n$ is `self.significant_bits()`, and
            /// $d$ is the number of divisors of `self`. The first term is the cost of factoring
            /// `self` with [`Factor::factor`](crate::num::factorization::traits::Factor::factor);
            /// for types of at most 64 bits, that takes $O(2^{n/4})$ time and constant memory.
            ///
            /// # Examples
            /// See [here](super::divisors#divisors).
            ///
            /// This is equivalent to `arith_divisors` from `arith.h`, FLINT 3.7.0-dev.
            #[inline]
            fn divisors(&self) -> Vec<$t> {
                divisors(*self)
            }
        }

        impl UnorderedDivisors for $t {
            type I = UnorderedDivisorsIterator<$t>;

            /// Returns an iterator over the positive divisors of a number, in an unspecified order.
            ///
            /// The divisors are generated as products of prime powers, each from the previous one
            /// with one multiplication and possibly some exact divisions, so the iterator avoids
            /// the sort that [`Divisors::divisors`] performs. The iterator over the divisors of 0
            /// is empty.
            ///
            /// # Worst-case complexity
            /// Constructing the iterator takes
            ///
            /// $T(n) = \exp(O(\sqrt{n \log n}))$
            ///
            /// $M(n) = \exp(O(\sqrt{n \log n}))$
            ///
            /// where $T$ is time, $M$ is additional memory, and $n$ is `self.significant_bits()`.
            /// The cost is that of factoring `self` with
            /// [`Factor::factor`](crate::num::factorization::traits::Factor::factor); for types of
            /// at most 64 bits, that takes $O(2^{n/4})$ time and constant memory. Each call to
            /// `next` then takes $O(1)$ amortized time.
            ///
            /// # Examples
            /// See [here](super::divisors#unordered_divisors).
            #[inline]
            fn unordered_divisors(&self) -> UnorderedDivisorsIterator<$t> {
                UnorderedDivisorsIterator::new(*self)
            }
        }
    };
}
apply_to_unsigneds!(impl_divisors);
