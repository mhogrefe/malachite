// Copyright © 2026 Mikhail Hogrefe
//
// Uses code adopted from the FLINT Library.
//
//      Copyright © 2026 Fredrik Johansson
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::natural::Natural;
use crate::natural::factorization::ecpp::candidate::EcppSearch;
use crate::natural::factorization::ecpp::context::EcppContext;
use crate::natural::factorization::ecpp::realise::realise_with_pi_cache;
use crate::natural::factorization::ecpp::scan::EcppScan;
use crate::natural::factorization::ecpp::tune::ecpp_tune;
use crate::natural::factorization::ecpp::{EcppCertificate, EcppProof, EcppStep};
use alloc::vec::Vec;
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::factorization::traits::{IsPrime, IsProbablePrime};
use malachite_base::num::logic::traits::SignificantBits;

// The number of candidates realised for one n of the chain before giving up on it.
const MAX_TRIES: usize = 16;

// The outcome of the proof of one n of the chain.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Outcome {
    Prime,
    Composite,
    GaveUp,
}

// Proves n prime, appending the steps of its chain to `steps`; Composite if n is found to be
// composite, GaveUp if no chain is found (the steps are then as before).
//
// Every n passed here (the input and each q) is a probable prime, and BPSW has no counterexample
// below 2^64, so Composite only arises from a composite that passes BPSW: for such an n of at most
// 64 bits, from a realisation that finds n composite, or from a q below it.
//
// The recursion terminates: each q is at most n / 2 (q <= n >> delta with delta >= 1), so the chain
// loses a bit per step at least and its depth is at most bits(n) - 64.
//
// This is equivalent to `_ecpp_prove_rec` from `ecpp/prove.c`, FLINT 3.7.0-dev, with one thread:
// each candidate is realised before the recursion into its q, so the abandoned outcome (-2) of a
// subtree whose parent step failed does not arise. FLINT also gives up when the depth exceeds 4
// bits(n), which is not needed for termination and which only happens near the end of chains of
// more than 260 steps (inputs of more than about 11000 bits); and it returns Composite for an even
// n or one divisible by 3, which, being a probable prime of more than 64 bits, n is not.
fn prove_rec(steps: &mut Vec<EcppStep>, n: &Natural, ctx: &mut EcppContext) -> Outcome {
    if n.significant_bits() <= 64 {
        return if u64::exact_from(n).is_prime() {
            Outcome::Prime
        } else {
            Outcome::Composite
        };
    }
    let mut scan = EcppScan::new(n, ctx);
    for _ in 0..MAX_TRIES {
        let Some(c) = scan.next_candidate(ctx) else {
            break;
        };
        match realise_with_pi_cache(n, &c, &mut ctx.rng, &mut ctx.pi) {
            EcppSearch::Composite => return Outcome::Composite,
            EcppSearch::NotFound => {}
            EcppSearch::Found(step) => {
                let my_index = steps.len();
                steps.push(step);
                if prove_rec(steps, &c.q, ctx) == Outcome::Prime {
                    return Outcome::Prime;
                }
                // a dead end below (or a composite q, which would have to pass BPSW): the next
                // candidate
                steps.truncate(my_index);
            }
        }
        scan.tried.push(c.q);
    }
    Outcome::GaveUp
}

impl EcppCertificate {
    /// Proves that a [`Natural`] is prime by elliptic curve primality proving (ECPP), producing a
    /// certificate, or finds that it is composite.
    ///
    /// The result is [`EcppProof::Prime`] with a certificate that passes
    /// [`EcppCertificate::verify`] for $n$, [`EcppProof::Composite`], or, if no proof is found,
    /// [`EcppProof::GaveUp`]. A prime less than $2^{64}$ gets the certificate with no steps, and
    /// $0$ and $1$ are composite.
    ///
    /// A larger $n$ must first pass the Baillie-PSW probable prime test. Then each step of the
    /// certificate is found by the method of Atkin and Morain: a discriminant $D$ for which
    /// Cornacchia's algorithm writes $4n = t^2 + |D|v^2$, so that a curve with complex
    /// multiplication by $D$ has $n + 1 \pm t$ points, one of these orders whose cofactor $q$ after
    /// removing small primes is a probable prime, and a curve with that order, built from a root
    /// modulo $n$ of a class polynomial of $D$. The search for orders follows Franke, Kleinjung,
    /// Morain, and Wirth: the square roots modulo $n$ are shared between discriminants, and the
    /// small primes are removed from many orders at once. Then $q$ is proven prime in the same way,
    /// until it is less than $2^{64}$. If the search runs out of candidates, it starts again with
    /// more discriminants.
    ///
    /// The search uses a pseudorandom generator with a fixed seed, so the certificate for a given
    /// $n$ is always the same. A composite $n$ never gets a certificate, and every composite that
    /// fails the Baillie-PSW test, which includes every known composite, gets
    /// [`EcppProof::Composite`]. For a probable prime, [`EcppProof::Composite`] is also returned
    /// when a modular inverse that the curve arithmetic needs does not exist; for a prime $n$ this
    /// could only happen if a point of order 2 were doubled during a scalar multiplication, which
    /// has not been observed. [`EcppProof::GaveUp`] is possible in principle, but has not been
    /// observed either.
    ///
    /// # Expected complexity
    /// $T(n) = O(n^{4 + \varepsilon})$
    ///
    /// $M(n) = O(n^{2 + \varepsilon})$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `n.significant_bits()`, for every
    /// $\varepsilon > 0$. These bounds rest on heuristic assumptions about the distribution of the
    /// curve orders; no proven bound is known.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural::factorization::ecpp::{EcppCertificate, EcppProof};
    ///
    /// let n = Natural::from_str("18446744073709551629").unwrap();
    /// let EcppProof::Prime(cert) = EcppCertificate::prove(&n) else {
    ///     panic!()
    /// };
    /// assert!(cert.verify(&n));
    /// assert_eq!(
    ///     cert.to_pari_string(),
    ///     "[[18446744073709551629, 4649078064, 89474922, 11163109362732193979, \
    ///     [1900383378846508768, 7775361784301949689]]]"
    /// );
    ///
    /// // 2^127 - 1 takes two steps
    /// let n = Natural::from_str("170141183460469231731687303715884105727").unwrap();
    /// let EcppProof::Prime(cert) = EcppCertificate::prove(&n) else {
    ///     panic!()
    /// };
    /// assert!(cert.verify(&n));
    /// assert_eq!(cert.steps.len(), 2);
    ///
    /// // Primes less than 2^64 get the certificate with no steps
    /// assert_eq!(
    ///     EcppCertificate::prove(&Natural::from(97u32)),
    ///     EcppProof::Prime(EcppCertificate::default())
    /// );
    ///
    /// // A product of two primes, of 41 and 42 bits
    /// assert_eq!(
    ///     EcppCertificate::prove(&Natural::from_str("2417851639291930512195989").unwrap()),
    ///     EcppProof::Composite
    /// );
    /// ```
    ///
    /// This is equivalent to `ecpp_prove` from `ecpp/prove.c`, FLINT 3.7.0-dev, with one thread,
    /// except that its Cornacchia step stops its Euclidean loop exactly where Cohen's algorithm
    /// says to. FLINT's occasionally takes one more step, so this function sometimes finds a curve
    /// order that FLINT's misses (or, for $D = -3$, a different one), and its certificate can then
    /// differ.
    pub fn prove(n: &Natural) -> EcppProof {
        let bits = n.significant_bits();
        if bits <= 64 {
            // 0 and 1 are not prime
            return if u64::exact_from(n).is_prime() {
                EcppProof::Prime(Self::default())
            } else {
                EcppProof::Composite
            };
        }
        if !n.is_probable_prime() {
            return EcppProof::Composite;
        }
        let bits = i64::exact_from(bits);
        let pmax = ecpp_tune(bits).0;
        // if the pool is exhausted somewhere in the chain, retry with a larger one: more primes,
        // and larger class numbers and odd parts admitted
        for attempt in (0..).take_while(|&a| pmax << a <= 100000) {
            let mut ctx = EcppContext::for_bits(bits, attempt, 0);
            let mut steps = Vec::new();
            match prove_rec(&mut steps, n, &mut ctx) {
                Outcome::Prime => {
                    // a proof is a chain from n down to a q of at most 64 bits
                    debug_assert!(
                        !steps.is_empty()
                            && steps[0].n == *n
                            && steps.windows(2).all(|w| w[1].n == w[0].q)
                            && steps.last().unwrap().q.significant_bits() <= 64
                    );
                    return EcppProof::Prime(Self { steps });
                }
                Outcome::Composite => return EcppProof::Composite,
                Outcome::GaveUp => {}
            }
        }
        EcppProof::GaveUp
    }
}
