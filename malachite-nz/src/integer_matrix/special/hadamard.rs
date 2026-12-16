// Copyright © 2026 Mikhail Hogrefe
//
// Uses code adopted from the FLINT Library.
//
//      Copyright © 2023 Fredrik Johansson
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::integer::Integer;
use crate::integer_matrix::IntegerMatrix;
use alloc::vec;
use alloc::vec::Vec;
use malachite_base::matrix::Matrix;
use malachite_base::num::arithmetic::traits::{IsPowerOf2, Parity};
use malachite_base::num::basic::traits::{NegativeOne, One, Zero};
use malachite_base::num::conversion::traits::{ExactFrom, WrappingFrom};
use malachite_base::num::factorization::traits::Factor;
use malachite_base::num::linear_algebra::traits::Gram;
use malachite_base::unsigned_polynomial::conway::conway_polynomial;

// If `n` is a power of a prime, the prime and the exponent.
//
// This is equivalent to `n_is_prime_power` from `fmpz_mat/hadamard.c`, FLINT 3.7.0-dev.
fn prime_power(n: u64) -> Option<(u64, u64)> {
    if n < 2 {
        return None;
    }
    let factors = n.factor();
    let mut iter = factors.into_iter();
    let (p, e) = iter.next()?;
    if iter.next().is_some() {
        None
    } else {
        Some((p, u64::from(e)))
    }
}

// The elements of the field with q = p^d elements are polynomials of degree less than d modulo
// `modulus`, a monic irreducible polynomial of degree d, with coefficients modulo p; the element
// whose coefficients are the base-p digits of r, from the least significant one up, has rank r.
struct FiniteField {
    p: u64,
    d: usize,
    modulus: Vec<u64>,
}

impl FiniteField {
    // This is equivalent to `_fq_nmod_unrank` from `fmpz_mat/hadamard.c`, FLINT 3.7.0-dev.
    fn unrank(&self, mut r: u64) -> Vec<u64> {
        let mut x = vec![0; self.d];
        for c in &mut x {
            *c = r % self.p;
            r /= self.p;
        }
        x
    }

    // This is equivalent to `_fq_nmod_rank` from `fmpz_mat/hadamard.c`, FLINT 3.7.0-dev.
    fn rank(&self, x: &[u64]) -> u64 {
        x.iter().rev().fold(0, |t, &c| t * self.p + c)
    }

    fn square(&self, x: &[u64]) -> Vec<u64> {
        let p = u128::from(self.p);
        let d = self.d;
        let mut product = vec![0u128; (d << 1) - 1];
        for (i, &a) in x.iter().enumerate() {
            for (j, &b) in x.iter().enumerate() {
                product[i + j] = (product[i + j] + u128::from(a) * u128::from(b)) % p;
            }
        }
        // Reduce modulo the monic modulus, from the top down.
        for k in (d..(d << 1) - 1).rev() {
            let c = product[k];
            if c != 0 {
                for (j, &m) in self.modulus[..d].iter().enumerate() {
                    let t = product[k - d + j] + p - (c * u128::from(m)) % p;
                    product[k - d + j] = t % p;
                }
                product[k] = 0;
            }
        }
        product[..d]
            .iter()
            .map(|&c| u64::wrapping_from(c))
            .collect()
    }

    fn sub(&self, x: &[u64], y: &[u64]) -> Vec<u64> {
        x.iter()
            .zip(y)
            .map(|(&a, &b)| if a >= b { a - b } else { a + self.p - b })
            .collect()
    }
}

// The q by q Jacobsthal matrix for an odd prime power q, in row-major order: its element in row r
// and column c is the quadratic character of x_r - x_c in the field with q elements, where x_r is
// the element of rank r, so it is 0, 1, or -1. The field is that of FLINT's `fq_nmod_ctx_init_ui`,
// defined by the Conway polynomial; FLINT falls back to a polynomial of minimal weight when the
// Conway polynomial is not in its table, but the table has one for every odd prime power less than
// 2^32 that is not a prime, and a larger q would need a matrix with more than 2^64 elements.
//
// This is equivalent to `fmpz_mat_jacobsthal` from `fmpz_mat/hadamard.c`, FLINT 3.7.0-dev.
fn jacobsthal(q: u64) -> Vec<i8> {
    let (p, d) = prime_power(q).unwrap();
    assert!(q.odd(), "not an odd prime power");
    let field = FiniteField {
        p,
        d: usize::exact_from(d),
        modulus: conway_polynomial(p, d).expect("the Conway polynomial is in the table"),
    };
    let qs = usize::exact_from(q);
    // quadratic[r] is the quadratic character of the element of rank r.
    let mut quadratic = vec![-1i8; qs];
    for r in 1..q {
        let x = field.unrank(r);
        quadratic[usize::exact_from(field.rank(&field.square(&x)))] = 1;
    }
    quadratic[0] = 0;
    let mut matrix = vec![0i8; qs * qs];
    for r in 0..qs {
        let x = field.unrank(u64::wrapping_from(r));
        for c in r..qs {
            let y = field.unrank(u64::wrapping_from(c));
            let v = quadratic[usize::exact_from(field.rank(&field.sub(&x, &y)))];
            matrix[r * qs + c] = v;
            matrix[c * qs + r] = if q % 4 == 1 { v } else { -v };
        }
    }
    matrix
}

// The kind of Paley construction for a Hadamard matrix of order n, and its q: 3 when n is a power
// of 2, so that the doubling construction alone suffices; otherwise, for the first prime power q =
// n/2^i - 1, from i = v - 1 down to 0, where 2^v is the largest power of 2 dividing n, 1 if q = 3
// (mod 4), for Paley's first construction, of order q + 1, and 2 otherwise, for his second, of
// order 2(q + 1); and 0 if there is no such q, or if n is not a multiple of 4.
//
// This is equivalent to `paley_construction` from `fmpz_mat/hadamard.c`, FLINT 3.7.0-dev.
fn paley_construction(n: u64) -> (u8, u64) {
    let v = u64::from(n.trailing_zeros());
    if n.is_power_of_2() {
        return (3, 0);
    }
    if !n.is_multiple_of(4) {
        return (0, 0);
    }
    for i in (0..v).rev() {
        let q = (n >> i) - 1;
        if prime_power(q).is_some() {
            return (if q % 4 == 3 { 1 } else { 2 }, q);
        }
    }
    (0, 0)
}

impl IntegerMatrix {
    /// Returns a Hadamard matrix of order $n$, or `None` if this construction does not produce one.
    ///
    /// A Hadamard matrix is a square matrix whose elements are $\pm 1$ and whose rows are mutually
    /// orthogonal, so that $HH^T = nI$. It can exist only if $n$ is 1, 2, or a multiple of 4, and
    /// it is conjectured to exist for every such $n$. This function uses Paley's constructions and
    /// Sylvester's doubling: if $n$ is a power of 2, it doubles the $1 \times 1$ matrix $[1]$;
    /// otherwise, it looks for an odd prime power $q = n/2^i - 1$, trying $i$ from the largest
    /// possible value down, and builds a matrix of order $q + 1$ (if $q \equiv 3 \pmod 4$) or $2q +
    /// 2$ (if $q \equiv 1 \pmod 4$) from the quadratic characters of the field with $q$ elements,
    /// defined by its Conway polynomial, which it then doubles until the order is $n$. The matrix
    /// of order 0 is the $0 \times 0$ matrix. It returns `None` if $n$ is not 0, 1, 2, or a
    /// multiple of 4, or if no suitable $q$ exists; the smallest such multiple of 4 is 92.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^2 \log n)$
    ///
    /// $M(n) = O(n^2)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `n`. The field has at most $n$
    /// elements, each of $O(\log n)$ digits, and its Jacobsthal matrix has at most $n^2$ elements.
    ///
    /// # Panics
    /// Panics if the matrix is too large to allocate.
    ///
    /// # Examples
    /// ```
    /// use malachite_nz::integer_matrix::IntegerMatrix;
    ///
    /// assert_eq!(
    ///     IntegerMatrix::hadamard(4).unwrap().to_string(),
    ///     "[1, 1, 1, 1; 1, -1, 1, -1; 1, 1, -1, -1; 1, -1, -1, 1]"
    /// );
    /// assert!(IntegerMatrix::hadamard(12).unwrap().is_hadamard());
    /// assert_eq!(IntegerMatrix::hadamard(6), None);
    /// assert_eq!(IntegerMatrix::hadamard(92), None);
    /// ```
    ///
    /// This is equivalent to `fmpz_mat_hadamard` from `fmpz_mat/hadamard.c`, FLINT 3.7.0-dev, which
    /// returns 0 where Malachite returns `None`.
    pub fn hadamard(n: u64) -> Option<Self> {
        if n == 0 {
            return Some(Self::zero(0, 0));
        }
        let (kind, q) = paley_construction(n);
        if kind == 0 {
            return None;
        }
        let ns = usize::exact_from(n);
        let mut a = vec![0i8; ns.checked_mul(ns).expect("the matrix is too large")];
        let mut m = if kind == 3 {
            a[0] = 1;
            1
        } else {
            let qs = usize::exact_from(q);
            let jq = jacobsthal(q);
            if kind == 1 {
                a[0] = 0;
                for i in 0..qs {
                    a[i + 1] = 1;
                    a[(i + 1) * ns] = -1;
                }
                for i in 0..qs {
                    for j in 0..qs {
                        a[(i + 1) * ns + j + 1] = jq[i * qs + j];
                    }
                }
                for i in 0..=qs {
                    a[i * ns + i] += 1;
                }
                qs + 1
            } else {
                let mut set_2x2 = |i: usize, j: usize, x: [i8; 4]| {
                    a[i * ns + j] = x[0];
                    a[i * ns + j + 1] = x[1];
                    a[(i + 1) * ns + j] = x[2];
                    a[(i + 1) * ns + j + 1] = x[3];
                };
                for i in 0..=qs {
                    for j in 0..=qs {
                        let block = if i == j {
                            [1, -1, -1, -1]
                        } else if i == 0 || j == 0 || jq[(i - 1) * qs + j - 1] == 1 {
                            [1, 1, 1, -1]
                        } else {
                            [-1, -1, -1, 1]
                        };
                        set_2x2(i << 1, j << 1, block);
                    }
                }
                (qs + 1) << 1
            }
        };
        // Sylvester's doubling: [H, H; H, -H]
        while m < ns {
            for i in 0..m {
                for j in 0..m {
                    let x = a[i * ns + j];
                    a[i * ns + m + j] = x;
                    a[(i + m) * ns + j] = x;
                    a[(i + m) * ns + m + j] = -x;
                }
            }
            m <<= 1;
        }
        Some(Self::from_owned_elements(
            n,
            n,
            a.into_iter()
                .map(|x| match x {
                    1 => Integer::ONE,
                    -1 => Integer::NEGATIVE_ONE,
                    _ => Integer::ZERO,
                })
                .collect(),
        ))
    }

    /// Determines whether an [`IntegerMatrix`] is a Hadamard matrix: a square matrix whose elements
    /// are $\pm 1$ and whose rows are mutually orthogonal, so that $HH^T = nI$, where $n$ is its
    /// dimension.
    ///
    /// The $0 \times 0$ matrix is a Hadamard matrix. Since a Hadamard matrix can exist only when
    /// $n$ is 1, 2, or a multiple of 4, any other $n$ gives `false` immediately.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3)$
    ///
    /// $M(n) = O(n^2)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the height of the matrix.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_nz::integer_matrix::IntegerMatrix;
    ///
    /// assert!(
    ///     IntegerMatrix::from_str("[1, 1; 1, -1]")
    ///         .unwrap()
    ///         .is_hadamard()
    /// );
    /// assert!(
    ///     !IntegerMatrix::from_str("[1, 1; 1, 1]")
    ///         .unwrap()
    ///         .is_hadamard()
    /// );
    /// assert!(
    ///     !IntegerMatrix::from_str("[1, 2; 2, -1]")
    ///         .unwrap()
    ///         .is_hadamard()
    /// );
    /// assert!(IntegerMatrix::from_str("[]_{0,0}").unwrap().is_hadamard());
    /// ```
    ///
    /// This is equivalent to `fmpz_mat_is_hadamard` from `fmpz_mat/is_hadamard.c`, FLINT 3.7.0-dev.
    pub fn is_hadamard(&self) -> bool {
        let n = self.height;
        if n != self.width
            || n > 2 && !n.is_multiple_of(4)
            || !self.elements.iter().all(|x| *x.unsigned_abs_ref() == 1u32)
        {
            return false;
        }
        let g = self.gram();
        let n_integer = Integer::from(u64::wrapping_from(n));
        g.elements.iter().enumerate().all(|(k, x)| {
            if k / n == k % n {
                *x == n_integer
            } else {
                *x == 0u32
            }
        })
    }
}
