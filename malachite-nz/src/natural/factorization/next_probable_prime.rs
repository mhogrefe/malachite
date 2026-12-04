// Copyright © 2026 Mikhail Hogrefe
//
// Uses code adopted from the GNU MP Library.
//
//      Copyright © 1999-2001, 2008, 2009, 2012, 2020-2022 Free Software Foundation, Inc.
//
//      Contributed by Niels Möller and Torbjörn Granlund. Improved by Seth Troisi.
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::natural::Natural;
use crate::platform::Limb;
use alloc::vec;
use alloc::vec::Vec;
use malachite_base::num::arithmetic::traits::{FloorSqrt, Parity};
use malachite_base::num::basic::traits::One;
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::factorization::checked_next_prime::U64_MAX_PRIME;
use malachite_base::num::factorization::primes::SMALL_PRIMES;
use malachite_base::num::factorization::traits::{
    CheckedNextPrime, IsProbablePrime, NextProbablePrime, NextProbablePrimeAssign, Primes,
};
use malachite_base::num::logic::traits::{BitAccess, SignificantBits};

// Up to 2 * NUMBER_OF_PRIMES bits, the sieve uses the first nbits / 2 odd primes; above, the primes
// up to `calculate_sieve_limit(nbits)`. The cutoff is GMP's.
const NUMBER_OF_PRIMES: u64 = 100;

// A sieve bound for an input of `nbits` bits: about nbits^{5/2} / 124, balancing the cost of
// sieving by one more prime against that of a probable prime test.
//
// This is equivalent to `calculate_sievelimit` from `mpz/nextprime.c`, GMP 6.3.0.
crate_test_fn! {calculate_sieve_limit(nbits: u64) -> u64 {
    if nbits < 12818 {
        let nbits = u128::from(nbits);
        u64::exact_from((nbits * nbits * nbits * nbits * nbits / (124 * 124)).floor_sqrt())
    } else {
        150000001
    }
}}

// Marks, in `composite`, the odd numbers p + 2i that are divisible by one of `primes`, which are
// odd.
fn sieve_window<T: Copy>(composite: &mut [bool], p: &Natural, primes: &[T])
where
    Limb: From<T>,
{
    composite.fill(false);
    let len = composite.len();
    for &prime in primes {
        let prime = Limb::from(prime);
        // the distance to the next multiple of the prime
        let r = p.rem_limb_ref(prime);
        let mut m = if r == 0 { 0 } else { prime - r };
        // only the odd multiples matter
        if m.odd() {
            m += prime;
        }
        let mut m = usize::exact_from(m >> 1);
        let prime = usize::exact_from(prime);
        while m < len {
            composite[m] = true;
            m += prime;
        }
    }
}

// The smallest probable prime greater than or equal to p, where p >= 2^64 - 58, so that p has at
// least 64 bits: the odd numbers from p on are sieved by the small primes, a window at a time, and
// those that survive are tested in order.
//
// This is equivalent to `findnext` from `mpz/nextprime.c`, GMP 6.3.0, with the Baillie-PSW test of
// `is_probable_prime` in place of `mpz_millerrabin(p, 25)` (which is Baillie-PSW followed by 1
// Miller-Rabin test with a random base), and with the largest prime up to the sieve limit, which
// GMP leaves out, included.
fn find_next(mut p: Natural) -> Natural {
    p.set_bit(0);
    let nbits = p.significant_bits();
    let small = nbits >> 1 <= NUMBER_OF_PRIMES;
    let sieve_primes: Vec<u32> = if small {
        Vec::new()
    } else {
        u32::primes_less_than_or_equal_to(&u32::exact_from(calculate_sieve_limit(nbits)))
            .skip(1)
            .collect()
    };
    let odds_in_composite_sieve = if nbits <= 64 {
        1550 >> 1
    } else {
        // corresponds to a prime gap of merit 14, which is rare
        usize::exact_from(5 * nbits)
    };
    let mut composite = vec![false; odds_in_composite_sieve];
    loop {
        if small {
            // the first nbits / 2 odd primes
            sieve_window(
                &mut composite,
                &p,
                &SMALL_PRIMES[1..=usize::exact_from(nbits >> 1)],
            );
        } else {
            sieve_window(&mut composite, &p, &sieve_primes);
        }
        let mut difference = 0u64;
        for &c in &composite {
            if !c {
                p += Natural::from(difference);
                difference = 0;
                if p.is_probable_prime() {
                    return p;
                }
            }
            difference += 2;
        }
        // the next window, very rarely
        p += Natural::from(difference);
    }
}

// The smallest probable prime greater than n.
//
// This is equivalent to `fmpz_nextprime` from `fmpz/nextprime.c`, FLINT 3.7.0-dev, with `proved`
// false: below the largest prime of 64 bits, the next prime of a `u64`, and above it, the search of
// `mpz_nextprime` from `mpz/nextprime.c`, GMP 6.3.0.
pub(crate) fn natural_next_probable_prime(n: &Natural) -> Natural {
    if *n < U64_MAX_PRIME {
        Natural::from(u64::exact_from(n).checked_next_prime().unwrap())
    } else {
        find_next(n + Natural::ONE)
    }
}

impl NextProbablePrime for Natural {
    type Output = Self;

    /// Finds the smallest probable prime greater than a [`Natural`], taking the [`Natural`] by
    /// value.
    ///
    /// $f(x) = p$, where $p$ is the smallest probable prime greater than $x$.
    ///
    /// A number less than $2^{64} - 59$, the largest prime less than $2^{64}$, is handled as a
    /// `u64`, so the answer is prime. For a larger number, the odd numbers after it are sieved by
    /// small primes, a window at a time, and those that survive are tested in order with
    /// [`is_probable_prime`](IsProbablePrime::is_probable_prime), whose Baillie–PSW test no known
    /// composite passes.
    ///
    /// # Expected complexity
    /// $T(n) = O(n^3 \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `self.significant_bits()`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::factorization::traits::NextProbablePrime;
    /// use malachite_nz::natural::Natural;
    ///
    /// let n = Natural::from_str("89").unwrap();
    /// assert_eq!(n.next_probable_prime().to_string(), "97");
    ///
    /// // the largest prime less than 2^64
    /// let n = Natural::from_str("18446744073709551557").unwrap();
    /// assert_eq!(n.next_probable_prime().to_string(), "18446744073709551629");
    ///
    /// // 2^127 - 2
    /// let n = Natural::from_str("170141183460469231731687303715884105726").unwrap();
    /// assert_eq!(
    ///     n.next_probable_prime().to_string(),
    ///     "170141183460469231731687303715884105727"
    /// );
    /// ```
    ///
    /// This is equivalent to `fmpz_nextprime` from `fmpz/nextprime.c`, FLINT 3.7.0-dev, with
    /// `proved` false. Above $2^{64}$, both search as `mpz_nextprime` from `mpz/nextprime.c`, GMP
    /// 6.3.0, does, except that GMP also applies a Miller–Rabin test with a random base.
    #[inline]
    fn next_probable_prime(self) -> Self {
        natural_next_probable_prime(&self)
    }
}

impl NextProbablePrime for &Natural {
    type Output = Natural;

    /// Finds the smallest probable prime greater than a [`Natural`], taking the [`Natural`] by
    /// reference.
    ///
    /// $f(x) = p$, where $p$ is the smallest probable prime greater than $x$.
    ///
    /// A number less than $2^{64} - 59$, the largest prime less than $2^{64}$, is handled as a
    /// `u64`, so the answer is prime. For a larger number, the odd numbers after it are sieved by
    /// small primes, a window at a time, and those that survive are tested in order with
    /// [`is_probable_prime`](IsProbablePrime::is_probable_prime), whose Baillie–PSW test no known
    /// composite passes.
    ///
    /// # Expected complexity
    /// $T(n) = O(n^3 \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `self.significant_bits()`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::factorization::traits::NextProbablePrime;
    /// use malachite_nz::natural::Natural;
    ///
    /// let n = Natural::from_str("89").unwrap();
    /// assert_eq!((&n).next_probable_prime().to_string(), "97");
    ///
    /// // the largest prime less than 2^64
    /// let n = Natural::from_str("18446744073709551557").unwrap();
    /// assert_eq!(
    ///     (&n).next_probable_prime().to_string(),
    ///     "18446744073709551629"
    /// );
    ///
    /// // 2^127 - 2
    /// let n = Natural::from_str("170141183460469231731687303715884105726").unwrap();
    /// assert_eq!(
    ///     (&n).next_probable_prime().to_string(),
    ///     "170141183460469231731687303715884105727"
    /// );
    /// ```
    ///
    /// This is equivalent to `fmpz_nextprime` from `fmpz/nextprime.c`, FLINT 3.7.0-dev, with
    /// `proved` false. Above $2^{64}$, both search as `mpz_nextprime` from `mpz/nextprime.c`, GMP
    /// 6.3.0, does, except that GMP also applies a Miller–Rabin test with a random base.
    #[inline]
    fn next_probable_prime(self) -> Natural {
        natural_next_probable_prime(self)
    }
}

impl NextProbablePrimeAssign for Natural {
    /// Replaces a [`Natural`] with the smallest probable prime greater than it.
    ///
    /// $x \gets p$, where $p$ is the smallest probable prime greater than $x$.
    ///
    /// A number less than $2^{64} - 59$, the largest prime less than $2^{64}$, is handled as a
    /// `u64`, so the answer is prime. For a larger number, the odd numbers after it are sieved by
    /// small primes, a window at a time, and those that survive are tested in order with
    /// [`is_probable_prime`](IsProbablePrime::is_probable_prime), whose Baillie–PSW test no known
    /// composite passes.
    ///
    /// # Expected complexity
    /// $T(n) = O(n^3 \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `self.significant_bits()`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::factorization::traits::NextProbablePrimeAssign;
    /// use malachite_nz::natural::Natural;
    ///
    /// let mut n = Natural::from_str("89").unwrap();
    /// n.next_probable_prime_assign();
    /// assert_eq!(n.to_string(), "97");
    ///
    /// // the largest prime less than 2^64
    /// let mut n = Natural::from_str("18446744073709551557").unwrap();
    /// n.next_probable_prime_assign();
    /// assert_eq!(n.to_string(), "18446744073709551629");
    ///
    /// // 2^127 - 2
    /// let mut n = Natural::from_str("170141183460469231731687303715884105726").unwrap();
    /// n.next_probable_prime_assign();
    /// assert_eq!(n.to_string(), "170141183460469231731687303715884105727");
    /// ```
    ///
    /// This is equivalent to `fmpz_nextprime` from `fmpz/nextprime.c`, FLINT 3.7.0-dev, with
    /// `proved` false. Above $2^{64}$, both search as `mpz_nextprime` from `mpz/nextprime.c`, GMP
    /// 6.3.0, does, except that GMP also applies a Miller–Rabin test with a random base.
    #[inline]
    fn next_probable_prime_assign(&mut self) {
        *self = natural_next_probable_prime(self);
    }
}
