// Copyright © 2026 Mikhail Hogrefe
//
// Uses code adopted from the FLINT Library.
//
//      Copyright © 2015 William Hart
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::num::basic::unsigneds::PrimitiveUnsigned;
use crate::unsigned_polynomial::modular::mod_div_exact::mod_div_exact_vec;
use crate::unsigned_polynomial::modular::mod_gcd::checked_monic_gcd;
use crate::unsigned_polynomial::modular::mod_mul::mod_mul_to_out;
use crate::unsigned_polynomial::modular::subproduct_tree::Modulus;
use crate::unsigned_vector::modular::mod_dot::{ModData, accumulate, dot_sum};
use alloc::vec;
use alloc::vec::Vec;

/// The operations of a finite field that the minimal polynomial algorithm needs, on elements and on
/// polynomials given by their coefficients, from the constant coefficient up, without zeros at the
/// end. Sums of products are accumulated in an `Accumulator` and reduced once.
///
/// This is not part of the public API; it is public so that `malachite-nz` can compute minimal
/// polynomials modulo a `Natural`.
#[doc(hidden)]
pub trait MinpolyField {
    type Element: Clone + Eq;
    type Accumulator;

    fn zero(&self) -> Self::Element;

    fn one(&self) -> Self::Element;

    fn is_zero(&self, x: &Self::Element) -> bool;

    fn neg(&self, x: &Self::Element) -> Self::Element;

    // `x` is nonzero.
    fn inverse(&self, x: &Self::Element) -> Self::Element;

    fn mul(&self, x: &Self::Element, y: &Self::Element) -> Self::Element;

    fn accumulator(&self, x: &Self::Element) -> Self::Accumulator;

    // Adds `x * y` to the accumulator.
    fn add_mul(&self, acc: &mut Self::Accumulator, x: &Self::Element, y: &Self::Element);

    fn reduce(&self, acc: &Self::Accumulator) -> Self::Element;

    // The product of the n by n matrix with elements `xs` and the vector `v`.
    fn mul_vector(&self, xs: &[Self::Element], n: usize, v: &[Self::Element])
    -> Vec<Self::Element>;

    // The monic GCD of two nonzero polynomials.
    fn monic_gcd(&self, xs: &[Self::Element], ys: &[Self::Element]) -> Vec<Self::Element>;

    fn mul_polynomials(&self, xs: &[Self::Element], ys: &[Self::Element]) -> Vec<Self::Element>;

    // `xs / ys`, where `ys` divides `xs` and is monic.
    fn div_exact_polynomials(
        &self,
        xs: &[Self::Element],
        ys: &[Self::Element],
    ) -> Vec<Self::Element>;
}

/// The field of integers modulo a word-sized prime.
///
/// This is not part of the public API; it is public so that `malachite-nz` can compute minimal
/// polynomials of `IntegerMatrix`s modulo word-sized primes.
#[doc(hidden)]
pub struct WordMinpolyField<T: PrimitiveUnsigned> {
    p: T,
    data: ModData<T>,
}

impl<T: PrimitiveUnsigned> WordMinpolyField<T> {
    // The field of integers modulo `p`, for matrices of dimension at most `n`: no sum has more than
    // n + 1 terms.
    pub fn new(p: T, n: usize) -> Self {
        Self {
            p,
            data: ModData::new(p, n + 1),
        }
    }
}

impl<T: PrimitiveUnsigned> MinpolyField for WordMinpolyField<T> {
    type Element = T;
    // A sum of products, exactly, in three words, as in FLINT's `nmod_mat_reduce_row`.
    type Accumulator = (T, T, T);

    #[inline]
    fn zero(&self) -> T {
        T::ZERO
    }

    #[inline]
    fn one(&self) -> T {
        T::ONE
    }

    #[inline]
    fn is_zero(&self, x: &T) -> bool {
        *x == T::ZERO
    }

    #[inline]
    fn neg(&self, x: &T) -> T {
        x.mod_neg(self.p)
    }

    #[inline]
    fn inverse(&self, x: &T) -> T {
        x.mod_inverse(self.p).unwrap()
    }

    #[inline]
    fn mul(&self, x: &T, y: &T) -> T {
        x.mod_mul(*y, self.p)
    }

    #[inline]
    fn accumulator(&self, x: &T) -> (T, T, T) {
        (T::ZERO, T::ZERO, *x)
    }

    #[inline]
    fn add_mul(&self, acc: &mut (T, T, T), x: &T, y: &T) {
        accumulate(acc, *x, *y);
    }

    #[inline]
    fn reduce(&self, acc: &(T, T, T)) -> T {
        self.data.reduce_sum(*acc)
    }

    #[inline]
    fn mul_vector(&self, xs: &[T], n: usize, v: &[T]) -> Vec<T> {
        xs.chunks_exact(n)
            .map(|row| self.data.reduce_sum(dot_sum(row, v, &self.data)))
            .collect()
    }

    #[inline]
    fn monic_gcd(&self, xs: &[T], ys: &[T]) -> Vec<T> {
        checked_monic_gcd(xs, ys, &Modulus(self.p)).unwrap()
    }

    fn mul_polynomials(&self, xs: &[T], ys: &[T]) -> Vec<T> {
        let mut out = vec![T::ZERO; xs.len() + ys.len() - 1];
        mod_mul_to_out(&mut out, xs, ys, self.p);
        out
    }

    #[inline]
    fn div_exact_polynomials(&self, xs: &[T], ys: &[T]) -> Vec<T> {
        mod_div_exact_vec(xs, ys, self.p).unwrap()
    }
}

// The rows of an elimination: a matrix of width `width` whose rows are reduced one at a time
// against the rows already reduced. `pivots[i]` is the row whose pivot is in column `i`, if any,
// and `lengths[r]` is one more than the last column of row `r` that can be nonzero; a row's length
// is at least that of every earlier row.
struct Elimination<'a, F: MinpolyField> {
    field: &'a F,
    elements: Vec<F::Element>,
    width: usize,
    pivots: Vec<Option<usize>>,
    lengths: Vec<usize>,
    sums: Vec<F::Accumulator>,
}

impl<'a, F: MinpolyField> Elimination<'a, F> {
    fn new(field: &'a F, height: usize, width: usize, lengths: Vec<usize>) -> Self {
        Elimination {
            field,
            elements: vec![field.zero(); height * width],
            width,
            pivots: vec![None; width],
            lengths,
            sums: Vec::with_capacity(width),
        }
    }

    fn row_mut(&mut self, r: usize) -> &mut [F::Element] {
        &mut self.elements[r * self.width..(r + 1) * self.width]
    }

    // Reduces row `m` against the earlier rows with pivots. If it has a nonzero element in a column
    // without a pivot, the first such column becomes its pivot, the row is scaled to make that
    // element 1, and the column is returned; otherwise the row is reduced to zero and `None` is
    // returned. The updates of each element are summed exactly and reduced only when the element is
    // reached.
    //
    // This is equivalent to `nmod_mat_reduce_row` from `nmod_mat/reduce_row.c`, FLINT 3.7.0-dev.
    fn reduce_row(&mut self, m: usize) -> Option<usize> {
        let f = self.field;
        let width = self.width;
        let (earlier, rest) = self.elements.split_at_mut(m * width);
        let row = &mut rest[..width];
        self.sums.clear();
        self.sums.extend(row.iter().map(|x| f.accumulator(x)));
        for i in 0..width {
            row[i] = f.reduce(&self.sums[i]);
            if f.is_zero(&row[i]) {
                continue;
            }
            if let Some(r) = self.pivots[i] {
                let h = f.neg(&row[i]);
                row[i] = f.zero();
                let pivot_row = &earlier[r * width..(r + 1) * width];
                for (sum, x) in self.sums[i + 1..self.lengths[r]]
                    .iter_mut()
                    .zip(&pivot_row[i + 1..])
                {
                    f.add_mul(sum, x, &h);
                }
            } else {
                let h = f.inverse(&row[i]);
                row[i] = f.one();
                for (x, sum) in row[i + 1..self.lengths[m]]
                    .iter_mut()
                    .zip(&self.sums[i + 1..])
                {
                    *x = f.mul(&f.reduce(sum), &h);
                }
                self.pivots[i] = Some(m);
                return Some(i);
            }
        }
        None
    }
}

/// The coefficients of the minimal polynomial of the n by n matrix with elements `xs` over the
/// field `f`, from the constant coefficient up. If `generators` is given, it must have length `n`
/// and be all `false`; then `generators[i]` is set to `true` for each standard basis vector $e_i$
/// used to start a Krylov sequence. The minimal polynomial is the least common multiple of the
/// minimal polynomials of these vectors, so a polynomial $f$ with $f(A)e_i = 0$ for every such $i$
/// is a multiple of it.
///
/// The Krylov sequence $e_c, Ae_c, A^2e_c, \ldots$ of a basis vector is reduced, together with an
/// identity matrix that records the combinations, until it becomes dependent; the dependency gives
/// the minimal polynomial of $e_c$. The vectors are also reduced against those of the earlier
/// sequences, and the next sequence starts at a basis vector outside their span, until they span
/// the whole space.
///
/// This is not part of the public API; it is public so that `malachite-nz` can compute minimal
/// polynomials of `IntegerMatrix`s and `NaturalMatrix`s.
///
/// This is equivalent to `nmod_mat_minpoly_with_gens` from `nmod_mat/minpoly.c`, FLINT 3.7.0-dev.
#[doc(hidden)]
pub fn minpoly_over_field<F: MinpolyField>(
    f: &F,
    xs: &[F::Element],
    n: usize,
    mut generators: Option<&mut [bool]>,
) -> Vec<F::Element> {
    assert_eq!(xs.len(), n * n);
    if n == 0 {
        return vec![f.one()];
    }
    if n == 1 {
        if let Some(generators) = generators {
            generators[0] = true;
        }
        return vec![f.neg(&xs[0]), f.one()];
    }
    // The current Krylov sequence, with the identity matrix beside it: n + 1 rows of width 2n + 1.
    // Row r has its 1 in column n + r.
    let mut krylov = Elimination::new(f, n + 1, (n << 1) + 1, (n + 1..=(n << 1) + 1).collect());
    // The vectors of all the sequences so far: n rows of width n.
    let mut span = Elimination::new(f, n, n, vec![n; n]);
    span.pivots[0] = Some(0);
    let mut poly = vec![f.one()];
    let mut span_rank = 0;
    let mut start = 0;
    let mut first_poly = true;
    while span_rank < n {
        krylov.pivots.fill(None);
        krylov.pivots[start] = Some(0);
        span.pivots[start] = Some(span_rank);
        let mut v = vec![f.zero(); n];
        v[start] = f.one();
        span.row_mut(span_rank).clone_from_slice(&v);
        let row = krylov.row_mut(0);
        row[..n].clone_from_slice(&v);
        row[n] = f.one();
        if let Some(generators) = generators.as_deref_mut() {
            generators[start] = true;
        }
        let mut independent = true;
        let mut len = 0;
        loop {
            len += 1;
            if independent {
                span_rank += 1;
            }
            v = f.mul_vector(xs, n, &v);
            let row = krylov.row_mut(len);
            row[..n].clone_from_slice(&v);
            for x in &mut row[n..n + len] {
                *x = f.zero();
            }
            row[n + len] = f.one();
            // The row always has a pivot, at the latest in its identity part.
            let pivot = krylov.reduce_row(len).unwrap();
            if independent && span_rank < n && !first_poly {
                span.row_mut(span_rank).clone_from_slice(&v);
                independent = span.reduce_row(span_rank).is_some();
            }
            if pivot >= n || len == n {
                break;
            }
        }
        if first_poly {
            span.pivots.copy_from_slice(&krylov.pivots[..n]);
            span_rank = len;
        }
        // The dependency among the sequence, made monic, is the minimal polynomial of e_start.
        let row = krylov.row_mut(len);
        let h = f.inverse(&row[n + len]);
        let b: Vec<F::Element> = row[n..=n + len].iter().map(|x| f.mul(x, &h)).collect();
        let g = f.monic_gcd(&poly, &b);
        poly = f.div_exact_polynomials(&f.mul_polynomials(&poly, &b), &g);
        if first_poly && span_rank < n {
            for r in 0..len {
                let source = krylov.row_mut(r)[..n].to_vec();
                span.row_mut(r).clone_from_slice(&source);
            }
        }
        first_poly = false;
        if span_rank < n {
            // A basis vector outside the span of the sequences so far
            start = (start + 1..n).find(|&i| span.pivots[i].is_none()).unwrap();
        }
    }
    poly
}
