// Copyright © 2026 Mikhail Hogrefe
//
// Uses code adapted from the FLINT Library.
//
//      Copyright © 2026 Vincent Neiger
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::num::basic::unsigneds::PrimitiveUnsigned;
use crate::num::conversion::traits::WrappingFrom;
use crate::num::linear_algebra::traits::ModPleDecomposition;
use crate::unsigned_matrix::UnsignedMatrix;
use crate::unsigned_matrix::linear_algebra::mod_lu_decomposition::*;
use crate::unsigned_matrix::modular::vector_mod_mul::vector_block_mod_mul;
use crate::unsigned_vector::modular::mod_dot::{ModData, dot_sum};
use alloc::vec;
use alloc::vec::Vec;

// Rows `src` and `dst` of the block, where `src != dst`: the first for reading, the second for
// writing.
fn row_pair<'a, T: PrimitiveUnsigned>(
    a: &'a mut MatrixBlock<'_, T>,
    src: usize,
    dst: usize,
) -> (&'a [T], &'a mut [T]) {
    let (stride, width) = (a.stride, a.width);
    if src < dst {
        let (top, bottom) = a.xs.split_at_mut(dst * stride);
        (
            &top[src * stride..src * stride + width],
            &mut bottom[..width],
        )
    } else {
        let (top, bottom) = a.xs.split_at_mut(src * stride);
        (
            &bottom[..width],
            &mut top[dst * stride..dst * stride + width],
        )
    }
}

// Swaps rows `i` and `j` of the block, in all its columns.
fn swap_rows<T: PrimitiveUnsigned>(a: &mut MatrixBlock<'_, T>, i: usize, j: usize) {
    if i != j && a.width != 0 {
        let (i, j) = if i < j { (i, j) } else { (j, i) };
        let (x, y) = a.two_rows(i, j);
        x.swap_with_slice(y);
    }
}

// Permutes the rows of `a` in place, so that the new row `i` is the old row `perm[i]`, one cycle of
// `perm` at a time, with one temporary row; rows fixed by `perm` are not touched.
//
// This is equivalent to `_nmod_mat_ple_permute_rows` from `nmod_mat/ple.c`, FLINT 3.7.0-dev.
pub(crate) fn permute_rows<T: PrimitiveUnsigned>(a: &mut MatrixBlock<'_, T>, perm: &[usize]) {
    let (height, width, stride) = (a.height, a.width, a.stride);
    if width == 0 {
        return;
    }
    let Some(start) = (0..height).find(|&i| perm[i] != i) else {
        return;
    };
    let mut tmp = vec![T::ZERO; width];
    let mut done = vec![false; height];
    for i in start..height {
        if done[i] || perm[i] == i {
            continue;
        }
        tmp.copy_from_slice(&a.xs[i * stride..i * stride + width]);
        let mut j = i;
        while perm[j] != i {
            let src = perm[j] * stride;
            a.xs.copy_within(src..src + width, j * stride);
            done[j] = true;
            j = perm[j];
        }
        a.xs[j * stride..j * stride + width].copy_from_slice(&tmp);
        done[j] = true;
    }
}

// Writes the columns without a pivot, in increasing order, to `q[rank..width]`, after the pivot
// columns `q[..rank]`, which are in increasing order.
fn append_nonpivots(q: &mut [usize], width: usize, rank: usize) {
    let mut k = 0;
    let mut l = rank;
    for j in 0..width {
        if k < rank && q[k] == j {
            k += 1;
        } else {
            q[l] = j;
            l += 1;
        }
    }
}

// The end of the base cases that keep the rows in place, with their logical order in `p`: moves row
// `p[i]` to row `i`, and appends the columns without a pivot to `q`.
//
// This is equivalent to `_nmod_mat_ple_finish` from `nmod_mat/ple.c`, FLINT 3.7.0-dev.
fn finish<T: PrimitiveUnsigned>(
    p: &[usize],
    q: &mut [usize],
    a: &mut MatrixBlock<'_, T>,
    rank: usize,
) {
    append_nonpivots(q, a.width, rank);
    permute_rows(a, &p[..a.height]);
}

// The end of the base cases that swap rows (delayed and Crout). These store pivot row `k` in row
// `k` of `a`, and the other rows in rows `rank..height` in any order, `orig[i]` being the index in
// the input of the row stored in row `i`; `p[k] = orig[k]` for `k < rank`. Sets `p[rank..height]`
// to the indices of the other rows in increasing order, puts these rows in this order (`orig` is
// destroyed), and appends the columns without a pivot to `q`.
//
// This is equivalent to `_nmod_mat_ple_rows_finish` from `nmod_mat/ple.c`, FLINT 3.7.0-dev.
fn rows_finish<T: PrimitiveUnsigned>(
    p: &mut [usize],
    q: &mut [usize],
    a: &mut MatrixBlock<'_, T>,
    orig: &mut [usize],
    rank: usize,
) {
    let (height, width, stride) = (a.height, a.width, a.stride);
    if rank < height {
        let mut pos = vec![usize::MAX; height];
        for (k, &pk) in p[..rank].iter().enumerate() {
            pos[pk] = k;
        }
        let mut k = rank;
        for (i, &x) in pos.iter().enumerate() {
            if x == usize::MAX {
                p[k] = i;
                k += 1;
            }
        }
        for i in rank..height {
            pos[orig[i]] = i;
        }
        for k in rank..height {
            orig[k - rank] = pos[p[k]] - rank;
        }
        permute_rows(
            &mut MatrixBlock {
                xs: &mut a.xs[rank * stride..],
                stride,
                height: height - rank,
                width,
            },
            &orig[..height - rank],
        );
    }
    append_nonpivots(q, width, rank);
}

// Counts a column without a pivot, and returns whether there are now more such columns than
// `max_nonpivots`, in which case the decomposition stops.
fn count_nonpivot(nonpivots: &mut usize, max_nonpivots: Option<usize>) -> bool {
    *nonpivots += 1;
    max_nonpivots.is_some_and(|max| *nonpivots > max)
}

// The most columns for which the classical algorithm may avoid inversions.
//
// This is `PLE_NOINV_MAX` from `nmod_mat/ple_classical.c`, FLINT 3.7.0-dev.
const PLE_NOINV_MAX: usize = 8;

// Whether the inversion-free variant of the classical algorithm is used.
//
// This is equivalent to `ple_noinv_wanted` from `nmod_mat/ple_classical.c`, FLINT 3.7.0-dev.
fn ple_noinv_wanted<T: PrimitiveUnsigned>(height: usize, width: usize, m: T) -> bool {
    let bits = m.significant_bits();
    width <= PLE_NOINV_MAX
        && bits >= 16
        && (height >= width || bits > 24)
        && ((height << 1) >= width || bits > 32)
        && (!m.get_highest_bit() || height <= 16)
}

// The classical elimination without inversions until the end, for small matrices.
//
// This is equivalent to `_ple_classical_noinv` from `nmod_mat/ple_classical.c`, FLINT 3.7.0-dev.
fn ple_classical_noinv<T: PrimitiveUnsigned>(
    p: &mut [usize],
    q: &mut [usize],
    a: &mut MatrixBlock<'_, T>,
    m: T,
    max_nonpivots: Option<usize>,
) -> Option<usize> {
    let (height, width) = (a.height, a.width);
    debug_assert!(width <= PLE_NOINV_MAX);
    for (i, x) in p[..height].iter_mut().enumerate() {
        *x = i;
    }
    let mut sig = [T::ZERO; PLE_NOINV_MAX + 1];
    let mut ds = [T::ZERO; PLE_NOINV_MAX];
    let mut isig = [T::ZERO; PLE_NOINV_MAX + 1];
    sig[0] = T::ONE;
    // When the top bit of `m` is clear, `d x + (m - e) y` is less than `2 m^2`, which fits in two
    // words, and is reduced once.
    let fused = !m.get_highest_bit();
    let reduction = ModData::new(m, 2);
    let mut rank = 0;
    let mut nonpivots = 0;
    let mut col = 0;
    while col < width && rank < height {
        let Some(r) = (rank..height).find(|&r| a.get(p[r], col) != T::ZERO) else {
            if count_nonpivot(&mut nonpivots, max_nonpivots) {
                // As the other algorithms do, panic if a pivot met so far is not invertible.
                if rank > 0 {
                    pivot_inverse(sig[rank], m);
                }
                return None;
            }
            col += 1;
            continue;
        };
        p[rank..=r].rotate_right(1);
        let pr = p[rank];
        let d = a.get(pr, col);
        for &ri in &p[rank + 1..height] {
            let e = a.get(ri, col);
            let (prow, row) = row_pair(a, pr, ri);
            if e == T::ZERO {
                if d != T::ONE {
                    for x in &mut row[col + 1..] {
                        x.mod_mul_assign(d, m);
                    }
                }
                continue;
            }
            let ne = m - e;
            if fused {
                for (x, &y) in row[col + 1..].iter_mut().zip(&prow[col + 1..]) {
                    *x = reduction.reduce_2_sum(T::ZERO, d, *x, ne, y);
                }
            } else {
                for (x, &y) in row[col + 1..].iter_mut().zip(&prow[col + 1..]) {
                    *x = d.mod_mul(*x, m).mod_add(ne.mod_mul(y, m), m);
                }
            }
            row[col] = T::ZERO;
            row[rank] = e;
        }
        ds[rank] = d;
        sig[rank + 1] = sig[rank].mod_mul(d, m);
        q[rank] = col;
        rank += 1;
        col += 1;
    }
    if rank > 0 {
        isig[rank] = pivot_inverse(sig[rank], m);
        for r in (1..rank).rev() {
            isig[r] = isig[r + 1].mod_mul(ds[r], m);
        }
        isig[0] = T::ONE;
        for r in 0..rank {
            ds[r] = sig[r].mod_mul(isig[r + 1], m);
        }
        let stride = a.stride;
        for i in 0..height {
            let start = p[i] * stride;
            let row = &mut a.xs[start..start + width];
            let t = i.min(rank);
            for (x, &d) in row[..t].iter_mut().zip(&ds[..t]) {
                x.mod_mul_assign(d, m);
            }
            if i > 0 && i < rank {
                for x in &mut row[q[i]..] {
                    x.mod_mul_assign(isig[i], m);
                }
            }
        }
    }
    finish(p, q, a, rank);
    Some(rank)
}

// Gaussian elimination column by column, with a reduction after each update. The rows stay in
// place: the row in logical position `i` is row `p[i]` of `a`, and bringing the pivot row to
// position `rank` is a rotation of `p[rank..=r]`. Rows with a zero multiplier are not updated.
//
// This is equivalent to `_nmod_mat_ple_classical` from `nmod_mat/ple_classical.c`, FLINT 3.7.0-dev.
pub(crate) fn ple_classical<T: PrimitiveUnsigned>(
    p: &mut [usize],
    q: &mut [usize],
    a: &mut MatrixBlock<'_, T>,
    m: T,
    max_nonpivots: Option<usize>,
) -> Option<usize> {
    let (height, width) = (a.height, a.width);
    if ple_noinv_wanted(height, width, m) {
        return ple_classical_noinv(p, q, a, m, max_nonpivots);
    }
    for (i, x) in p[..height].iter_mut().enumerate() {
        *x = i;
    }
    let data = T::precompute_mod_mul_data(&m);
    let mut rank = 0;
    let mut nonpivots = 0;
    let mut col = 0;
    while col < width && rank < height {
        let Some(r) = (rank..height).find(|&r| a.get(p[r], col) != T::ZERO) else {
            if count_nonpivot(&mut nonpivots, max_nonpivots) {
                return None;
            }
            col += 1;
            continue;
        };
        p[rank..=r].rotate_right(1);
        let pr = p[rank];
        let d = pivot_inverse(a.get(pr, col), m);
        for &ri in &p[rank + 1..height] {
            let mut e = a.get(ri, col);
            if e == T::ZERO {
                continue;
            }
            e.mod_mul_precomputed_assign(d, m, &data);
            let ne = e.mod_neg(m);
            let (prow, row) = row_pair(a, pr, ri);
            for (x, &y) in row[col + 1..].iter_mut().zip(&prow[col + 1..]) {
                x.mod_add_assign(ne.mod_mul_precomputed(y, m, &data), m);
            }
            row[col] = T::ZERO;
            row[rank] = e;
        }
        q[rank] = col;
        rank += 1;
        col += 1;
    }
    finish(p, q, a, rank);
    Some(rank)
}

// For the algorithms that swap rows: moves the pivot row `pr` to the position of the rank, swapping
// it with the row there, along with their indices in the input, `orig`; returns whether the rows
// were swapped.
fn bring_pivot_row<T: PrimitiveUnsigned>(
    a: &mut MatrixBlock<'_, T>,
    orig: &mut [usize],
    rank: usize,
    pr: usize,
) -> bool {
    if pr == rank {
        return false;
    }
    swap_rows(a, rank, pr);
    orig.swap(rank, pr);
    true
}

// The search for the pivot of column `col` among the rows `rank..height`, which have already been
// reduced in that column: the row with a nonzero element whose index in the input, `orig`, is
// smallest.
fn delayed_pivot<T: PrimitiveUnsigned>(
    a: &MatrixBlock<'_, T>,
    orig: &[usize],
    rank: usize,
    col: usize,
) -> Option<usize> {
    let mut best = a.height;
    let mut pr = None;
    for (i, &o) in orig.iter().enumerate().take(a.height).skip(rank) {
        if a.get(i, col) != T::ZERO && o < best {
            best = o;
            pr = Some(i);
        }
    }
    pr
}

// The classical elimination with delayed reductions, with the unreduced elements kept in `a`
// itself, when one word holds them.
//
// This is equivalent to `_ple_delayed_1` and `_ple_delayed` with one word from
// `nmod_mat/ple_classical_delayed.c`, FLINT 3.7.0-dev, with each element reduced with `%`.
fn ple_delayed_1<T: PrimitiveUnsigned>(
    p: &mut [usize],
    q: &mut [usize],
    a: &mut MatrixBlock<'_, T>,
    m: T,
    max_nonpivots: Option<usize>,
) -> Option<usize> {
    let (height, width) = (a.height, a.width);
    let mut orig: Vec<usize> = (0..height).collect();
    let mut rank = 0;
    let mut nonpivots = 0;
    for col in 0..width {
        if rank >= height {
            break;
        }
        let pr = if rank > 0 {
            for i in rank..height {
                let x = a.get(i, col) % m;
                a.set(i, col, x);
            }
            delayed_pivot(a, &orig, rank, col)
        } else {
            (0..height).find(|&i| a.get(i, col) != T::ZERO)
        };
        let Some(pr) = pr else {
            if count_nonpivot(&mut nonpivots, max_nonpivots) {
                return None;
            }
            continue;
        };
        bring_pivot_row(a, &mut orig, rank, pr);
        p[rank] = orig[rank];
        if rank > 0 {
            for j in col + 1..width {
                let x = a.get(rank, j) % m;
                a.set(rank, j, x);
            }
        }
        let d = pivot_inverse(a.get(rank, col), m);
        for i in rank + 1..height {
            let e = a.get(i, col);
            if e == T::ZERO {
                continue;
            }
            let e = if d == T::ONE { e } else { d.mod_mul(e, m) };
            let f = m - e;
            let (prow, row) = row_pair(a, rank, i);
            for (x, &y) in row[col + 1..].iter_mut().zip(&prow[col + 1..]) {
                x.wrapping_add_assign(f.wrapping_mul(y));
            }
            row[col] = T::ZERO;
            row[rank] = e;
        }
        q[rank] = col;
        rank += 1;
    }
    rows_finish(p, q, a, &mut orig, rank);
    Some(rank)
}

// The classical elimination with delayed reductions, with the unreduced elements kept in a separate
// buffer, `b`, in two or three words, given by `U`.
//
// This is equivalent to `_ple_delayed_23` and `_ple_delayed` with two or three words from
// `nmod_mat/ple_classical_delayed.c`, FLINT 3.7.0-dev.
fn ple_delayed_unreduced<T: PrimitiveUnsigned, U: Unreduced<T>>(
    p: &mut [usize],
    q: &mut [usize],
    a: &mut MatrixBlock<'_, T>,
    m: T,
    max_nonpivots: Option<usize>,
    d: &ModData<T>,
) -> Option<usize> {
    let (height, width, stride) = (a.height, a.width, a.stride);
    let mut b: Vec<U> = Vec::with_capacity(height * width);
    for i in 0..height {
        for j in 0..width {
            b.push(U::from_word(a.get(i, j)));
        }
    }
    let data = T::precompute_mod_mul_data(&m);
    let mut orig: Vec<usize> = (0..height).collect();
    let mut rank = 0;
    let mut nonpivots = 0;
    for col in 0..width {
        if rank >= height {
            break;
        }
        let pr = if rank > 0 {
            for i in rank..height {
                a.set(i, col, b[i * width + col].reduce(d));
            }
            delayed_pivot(a, &orig, rank, col)
        } else {
            (0..height).find(|&i| a.get(i, col) != T::ZERO)
        };
        let Some(pr) = pr else {
            if count_nonpivot(&mut nonpivots, max_nonpivots) {
                return None;
            }
            continue;
        };
        bring_pivot_row(a, &mut orig, rank, pr);
        p[rank] = orig[rank];
        // The pivot row, reduced; the other row's unreduced elements move to row `pr` of the
        // buffer.
        if pr != rank {
            for j in col + 1..width {
                let x = b[pr * width + j];
                if rank > 0 {
                    a.set(rank, j, x.reduce(d));
                }
                b[pr * width + j] = b[rank * width + j];
            }
        } else if rank > 0 {
            for j in col + 1..width {
                a.set(rank, j, b[rank * width + j].reduce(d));
            }
        }
        let inverse = pivot_inverse(a.get(rank, col), m);
        for i in rank + 1..height {
            let e = a.get(i, col);
            if e == T::ZERO {
                continue;
            }
            let e = inverse.mod_mul_precomputed(e, m, &data);
            let f = m - e;
            let prow = &a.xs[rank * stride + col + 1..rank * stride + width];
            for (x, &y) in b[i * width + col + 1..(i + 1) * width].iter_mut().zip(prow) {
                x.add_product(f, y);
            }
            a.set(i, col, T::ZERO);
            a.set(i, rank, e);
        }
        q[rank] = col;
        rank += 1;
    }
    rows_finish(p, q, a, &mut orig, rank);
    Some(rank)
}

// The classical elimination with delayed reductions: the updates of an element are accumulated
// unreduced, and an element is reduced when it is about to be used, when its column is searched for
// a pivot and when its row becomes the pivot row. A new pivot row is swapped with the row at the
// position of the rank, so the rows that are not pivot rows are stored in any order; the pivot is
// the one with a nonzero element of smallest index in the input, and their order is restored at the
// end.
//
// This is equivalent to `_nmod_mat_ple_classical_delayed` from `nmod_mat/ple_classical_delayed.c`,
// FLINT 3.7.0-dev. As in LU decomposition, the unreduced sums of types of at most 32 bits are
// accumulated in a `u64` or `u128`, and when three words cannot hold them, the classical algorithm
// is used instead.
pub(crate) fn ple_classical_delayed<T: PrimitiveUnsigned>(
    p: &mut [usize],
    q: &mut [usize],
    a: &mut MatrixBlock<'_, T>,
    m: T,
    max_nonpivots: Option<usize>,
) -> Option<usize> {
    // For the modulus 1, all elements are zero.
    if m == T::ONE {
        return ple_classical(p, q, a, m, max_nonpivots);
    }
    let s = a.height.min(a.width);
    let d = ModData::new(m, s);
    match d.words {
        1 => ple_delayed_1(p, q, a, m, max_nonpivots),
        2 if m.get_highest_bit() => ple_classical(p, q, a, m, max_nonpivots),
        2 if T::WIDTH <= 32 => {
            ple_delayed_unreduced::<T, NarrowUnreduced2>(p, q, a, m, max_nonpivots, &d)
        }
        2 => ple_delayed_unreduced::<T, (T, T)>(p, q, a, m, max_nonpivots, &d),
        3 if s > d.max_terms => ple_classical(p, q, a, m, max_nonpivots),
        _ if T::WIDTH <= 32 => {
            ple_delayed_unreduced::<T, NarrowUnreduced3>(p, q, a, m, max_nonpivots, &d)
        }
        _ => ple_delayed_unreduced::<T, (T, T, T)>(p, q, a, m, max_nonpivots, &d),
    }
}

// From this column, the products of the Crout algorithm skip the leading zero multipliers of a row.
//
// This is `PLE_CROUT_MIN_SKIP` from `nmod_mat/ple_crout.c`, FLINT 3.7.0-dev.
const PLE_CROUT_MIN_SKIP: usize = 16;

// Column-wise Crout elimination. The rows that are not pivot rows yet are not updated as a whole:
// when column `col` is processed, its elements in these rows are updated by dot products of their
// multipliers with the column of U, and when a pivot is found, its row is updated in all the
// columns to its right by a product of its multipliers with the rows of U. The nonzero multipliers
// of the row stored in row `i` are in the columns `lo[i]..hi[i]`.
//
// This is equivalent to `_nmod_mat_ple_crout` from `nmod_mat/ple_crout.c`, FLINT 3.7.0-dev.
pub(crate) fn ple_crout<T: PrimitiveUnsigned>(
    p: &mut [usize],
    q: &mut [usize],
    a: &mut MatrixBlock<'_, T>,
    m: T,
    max_nonpivots: Option<usize>,
) -> Option<usize> {
    let (height, width, stride) = (a.height, a.width, a.stride);
    let s = height.min(width);
    let mut orig: Vec<usize> = (0..height).collect();
    let mut bounds = vec![0; height << 1];
    let (lo, hi) = bounds.split_at_mut(height);
    let mut u = vec![T::ZERO; s];
    let d = ModData::new(m, s.max(1));
    let data = T::precompute_mod_mul_data(&m);
    let mut rank = 0;
    let mut nonpivots = 0;
    for col in 0..width {
        if rank >= height {
            break;
        }
        let pr = if rank > 0 {
            for (k, x) in u[..rank].iter_mut().enumerate() {
                *x = a.get(k, col);
            }
            for i in rank..height {
                let row = &a.xs[i * stride..i * stride + width];
                let mut x = row[col];
                let (l, h) = (lo[i], hi[i]);
                if l >= PLE_CROUT_MIN_SKIP {
                    if l < h {
                        x.mod_sub_assign(d.reduce_sum(dot_sum(&row[l..h], &u[l..h], &d)), m);
                    }
                } else if h > 0 {
                    x.mod_sub_assign(d.reduce_sum(dot_sum(&row[..h], &u[..h], &d)), m);
                }
                a.set(i, col, x);
            }
            delayed_pivot(a, &orig, rank, col)
        } else {
            (0..height).find(|&i| a.get(i, col) != T::ZERO)
        };
        let Some(pr) = pr else {
            if count_nonpivot(&mut nonpivots, max_nonpivots) {
                return None;
            }
            continue;
        };
        if bring_pivot_row(a, &mut orig, rank, pr) {
            lo.swap(rank, pr);
            hi.swap(rank, pr);
        }
        p[rank] = orig[rank];
        // The pivot row to the right of the pivot: minus its multipliers times the rows of U.
        if lo[rank] < hi[rank] && col + 1 < width {
            let l = if lo[rank] < PLE_CROUT_MIN_SKIP {
                0
            } else {
                lo[rank]
            };
            let h = hi[rank];
            let multipliers = a.xs[rank * stride + l..rank * stride + h].to_vec();
            let product = vector_block_mod_mul(
                &multipliers,
                &a.xs[l * stride + col + 1..],
                stride,
                width - col - 1,
                m,
            );
            for (x, y) in a.xs[rank * stride + col + 1..rank * stride + width]
                .iter_mut()
                .zip(product)
            {
                x.mod_sub_assign(y, m);
            }
        }
        let inverse = pivot_inverse(a.get(rank, col), m);
        for i in rank + 1..height {
            let e = a.get(i, col);
            a.set(i, col, T::ZERO);
            a.set(
                i,
                rank,
                if inverse == T::ONE {
                    e
                } else {
                    e.mod_mul_precomputed(inverse, m, &data)
                },
            );
            if e != T::ZERO {
                if lo[i] >= hi[i] {
                    lo[i] = rank;
                }
                hi[i] = rank + 1;
            }
        }
        q[rank] = col;
        rank += 1;
    }
    rows_finish(p, q, a, &mut orig, rank);
    Some(rank)
}

// The decomposition of a block of the recursion: by the dispatcher if `cutoff` is `None`, and
// otherwise recursively when both dimensions are at least `cutoff`, and by the classical algorithm
// with delayed reductions below.
//
// This is equivalent to `_ple_sub` from `nmod_mat/ple_recursive.c`, FLINT 3.7.0-dev.
fn ple_sub<T: PrimitiveUnsigned>(
    p: &mut [usize],
    q: &mut [usize],
    a: &mut MatrixBlock<'_, T>,
    m: T,
    max_nonpivots: Option<usize>,
    cutoff: Option<usize>,
) -> Option<usize> {
    match cutoff {
        None => ple(p, q, a, m, max_nonpivots),
        Some(cutoff) if a.height.min(a.width) >= cutoff => {
            ple_recursive_cutoff(p, q, a, m, max_nonpivots, Some(cutoff))
        }
        _ => ple_classical_delayed(p, q, a, m, max_nonpivots),
    }
}

// The column-split recursion of LU decomposition. The left half is decomposed, the right half gets
// the same row order, its first `r1` rows are solved with the unit lower triangular L of the left
// half and its other rows updated with the rest of that L, and the bottom-right block is
// decomposed. Its row order is applied to the L of the left half, and its L moves to the columns
// `r1`, `r1 + 1`, and so on.
//
// This is equivalent to `_nmod_mat_ple_recursive_cutoff` from `nmod_mat/ple_recursive.c`, FLINT
// 3.7.0-dev. FLINT references the blocks through windows; here the top-right block is copied for
// the triangular solve, which needs a contiguous right-hand side, and the bottom-left block is
// copied for the product, since it shares rows with the bottom-right block.
pub(crate) fn ple_recursive_cutoff<T: PrimitiveUnsigned>(
    p: &mut [usize],
    q: &mut [usize],
    a: &mut MatrixBlock<'_, T>,
    m: T,
    max_nonpivots: Option<usize>,
    cutoff: Option<usize>,
) -> Option<usize> {
    let (height, width, stride) = (a.height, a.width, a.stride);
    if height <= 1 || width <= 1 {
        return ple_classical(p, q, a, m, max_nonpivots);
    }
    let n1 = width >> 1;
    let w2 = width - n1;
    let r1 = ple_sub(
        p,
        q,
        &mut MatrixBlock {
            xs: a.xs,
            stride,
            height,
            width: n1,
        },
        m,
        max_nonpivots,
        cutoff,
    )?;
    // The right half, with its rows in the same order.
    permute_rows(
        &mut MatrixBlock {
            xs: &mut a.xs[n1..],
            stride,
            height,
            width: w2,
        },
        &p[..height],
    );
    let h2 = height - r1;
    update_right_half(a, r1, n1, m);
    // The remaining bound: the left half had `n1 - r1` columns without a pivot, all met while rows
    // remained, unless `r1 == height`, in which case no row remains.
    let max_nonpivots_2 = if r1 == height {
        None
    } else {
        max_nonpivots.map(|max| max - (n1 - r1))
    };
    let mut pq2 = vec![0; h2 + w2];
    let (p2, q2) = pq2.split_at_mut(h2);
    // When no row remains, the bottom-right block is empty, but its decomposition still lists its
    // columns as columns without a pivot; its start is then clamped to the end of the elements.
    let start = (r1 * stride + n1).min(a.xs.len());
    let r2 = ple_sub(
        p2,
        q2,
        &mut MatrixBlock {
            xs: &mut a.xs[start..],
            stride,
            height: h2,
            width: w2,
        },
        m,
        max_nonpivots_2,
        cutoff,
    )?;
    // Rows `r1..height` of the left half (L), in the new order.
    if h2 != 0 {
        permute_rows(
            &mut MatrixBlock {
                xs: &mut a.xs[r1 * stride..],
                stride,
                height: h2,
                width: r1,
            },
            p2,
        );
    }
    let t: Vec<usize> = p2.iter().map(|&i| p[r1 + i]).collect();
    p[r1..height].copy_from_slice(&t);
    // Move the L of the bottom-right block to the columns `r1`, `r1 + 1`, and so on.
    if r1 != n1 {
        for i in 1..h2 {
            let row = &mut a.xs[(r1 + i) * stride..(r1 + i) * stride + width];
            for j in 0..i.min(r2) {
                row[r1 + j] = row[n1 + j];
                row[n1 + j] = T::ZERO;
            }
        }
    }
    // The pivot columns, then the others, in increasing order.
    let t = q[r1..n1].to_vec();
    for k in 0..r2 {
        q[r1 + k] = n1 + q2[k];
    }
    q[r1 + r2..n1 + r2].copy_from_slice(&t);
    for k in r2..w2 {
        q[n1 + k] = n1 + q2[k];
    }
    Some(r1 + r2)
}

// This is equivalent to `_nmod_mat_ple_recursive` from `nmod_mat/ple_recursive.c`, FLINT 3.7.0-dev.
pub(crate) fn ple_recursive<T: PrimitiveUnsigned>(
    p: &mut [usize],
    q: &mut [usize],
    a: &mut MatrixBlock<'_, T>,
    m: T,
    max_nonpivots: Option<usize>,
) -> Option<usize> {
    ple_recursive_cutoff(p, q, a, m, max_nonpivots, None)
}

// The smaller dimension from which the PLE decomposition of a matrix whose height is at most its
// width uses the recursive algorithm, the same for taller matrices, and the smaller dimension from
// which it uses the Crout algorithm when the classical algorithm with delayed reduction would need
// more than one word per unreduced element; `usize::MAX` means never. They depend on the number of
// bits of the modulus, mostly through the number of words in which the unreduced sums of the
// delayed algorithm, and those of the products of the recursion, are accumulated: when the sums of
// a whole matrix need another word but those of its halves do not, as for 29, 30, and 61 bits with
// 64-bit words and 13 and 29 bits with 32-bit words, recursion pays off much earlier. The values
// were measured on aarch64 on random full-rank matrices, square or with one dimension 4 times the
// other, of up to 512 by 512 elements; the first table is used for types of at most 32 bits and the
// second for the others.
//
// FLINT 3.7.0-dev's `ple_rec_wanted` and `ple_crout_min` from `nmod_mat/ple.c` were tuned for its
// own SIMD kernels.
const fn ple_cutoffs<T: PrimitiveUnsigned>(bits: u64) -> (usize, usize, usize) {
    const NEVER: usize = usize::MAX;
    if T::WIDTH <= 32 {
        match bits {
            0..=12 => (256, 128, NEVER),
            13 => (96, 96, NEVER),
            14 => (256, 24, 256),
            15..=27 => (256, 96, 256),
            28 => (192, 96, 192),
            29 => (96, 64, 96),
            _ => (384, 96, 384),
        }
    } else {
        match bits {
            0..=12 => (96, 48, NEVER),
            13 => (NEVER, 48, NEVER),
            14..=27 => (NEVER, NEVER, NEVER),
            28 => (512, NEVER, NEVER),
            29 => (96, 96, NEVER),
            30 => (24, 24, NEVER),
            31..=60 => (384, 384, 48),
            61 => (48, 96, 48),
            62 => (NEVER, 24, 24),
            _ => (NEVER, NEVER, 96),
        }
    }
}

// Computes the PLE decomposition of the block `a`, with elements reduced modulo the prime `m`, in
// place, choosing an algorithm, and returns its rank, or `None` if `max_nonpivots` is not `None`
// and more columns than that have no pivot. Afterwards, `p[i]` is the row of the original block
// that ended up in row `i`; `q[..rank]` holds the pivot columns, in increasing order, and
// `q[rank..width]` the other columns, in increasing order; the rows of the block hold the
// multipliers of L, whose diagonal elements are 1, in the first `rank` columns below the diagonal,
// and the rows of E from their pivot columns on.
//
// This is equivalent to `_nmod_mat_ple` from `nmod_mat/ple.c`, FLINT 3.7.0-dev, except that the
// algorithm is chosen by Malachite's own measurements (see `ple_cutoffs`); since every algorithm
// gives the same output, the results are the same.
pub(crate) fn ple<T: PrimitiveUnsigned>(
    p: &mut [usize],
    q: &mut [usize],
    a: &mut MatrixBlock<'_, T>,
    m: T,
    max_nonpivots: Option<usize>,
) -> Option<usize> {
    let (height, width) = (a.height, a.width);
    let s = height.min(width);
    // The inversion-free classical algorithm is faster than the delayed one for at most 8 columns
    // when the delayed algorithm needs two words, which, for small matrices, happens only for types
    // of at most 32 bits.
    if s <= 3 || (T::WIDTH <= 32 && ple_noinv_wanted(height, width, m)) {
        return ple_classical(p, q, a, m, max_nonpivots);
    }
    let (recursive, recursive_tall, crout) = ple_cutoffs::<T>(m.significant_bits());
    if s >= if height > width {
        recursive_tall
    } else {
        recursive
    } {
        return ple_recursive(p, q, a, m, max_nonpivots);
    }
    if s >= crout && ModData::new(m, s).words >= 2 {
        return ple_crout(p, q, a, m, max_nonpivots);
    }
    ple_classical_delayed(p, q, a, m, max_nonpivots)
}

// Computes the packed PLE decomposition of `a` in place, returning the row permutation followed by
// the pivot and non-pivot columns, in one buffer, and the rank.
pub(crate) fn ple_in_place<T: PrimitiveUnsigned>(
    a: &mut UnsignedMatrix<T>,
    m: T,
) -> (Vec<usize>, usize) {
    let mut pq = vec![0; a.height + a.width];
    let (p, q) = pq.split_at_mut(a.height);
    let rank = ple(
        p,
        q,
        &mut MatrixBlock {
            xs: &mut a.elements,
            stride: a.width,
            height: a.height,
            width: a.width,
        },
        m,
        None,
    )
    .unwrap();
    (pq, rank)
}

// The unpacked PLE decomposition of `a`: the row permutation, the pivot and non-pivot columns, L,
// E, and the rank.
fn mod_ple_decomposition_helper<T: PrimitiveUnsigned>(
    mut a: UnsignedMatrix<T>,
    m: T,
) -> (
    Vec<u64>,
    Vec<u64>,
    UnsignedMatrix<T>,
    UnsignedMatrix<T>,
    u64,
) {
    assert_reduced(&a, m);
    let (pq, rank) = ple_in_place(&mut a, m);
    let (p, q) = pq.split_at(a.height);
    let (height, width) = (a.height, a.width);
    let mut l = Vec::with_capacity(height * rank);
    for i in 0..height {
        for c in 0..rank {
            l.push(match i.cmp(&c) {
                core::cmp::Ordering::Less => T::ZERO,
                core::cmp::Ordering::Equal => T::ONE,
                core::cmp::Ordering::Greater => a.elements[i * width + c],
            });
        }
    }
    let mut e = Vec::with_capacity(rank * width);
    for (i, &qi) in q[..rank].iter().enumerate() {
        for j in 0..width {
            e.push(if j < qi {
                T::ZERO
            } else {
                a.elements[i * width + j]
            });
        }
    }
    (
        p.iter().map(|&x| u64::wrapping_from(x)).collect(),
        q.iter().map(|&x| u64::wrapping_from(x)).collect(),
        UnsignedMatrix {
            elements: l,
            height,
            width: rank,
        },
        UnsignedMatrix {
            elements: e,
            height: rank,
            width,
        },
        u64::wrapping_from(rank),
    )
}

impl<T: PrimitiveUnsigned> ModPleDecomposition<T> for UnsignedMatrix<T> {
    type Output = (Vec<u64>, Vec<u64>, Self, Self, u64);

    /// Computes a PLE decomposition of an [`UnsignedMatrix`] modulo a prime $m$, taking the matrix
    /// by value.
    ///
    /// The elements of the matrix must already be reduced modulo $m$. The result is a tuple $(P, Q,
    /// L, E, r)$, where $r$ is the rank of the $h \times w$ matrix $A$ and:
    /// - $P$ is a permutation of $0, 1, \ldots, h - 1$, and $PA$ is the matrix whose row $i$ is row
    ///   $P_i$ of $A$;
    /// - $Q$ is a permutation of $0, 1, \ldots, w - 1$ whose first $r$ elements are the columns of
    ///   the pivots of $E$, in increasing order, followed by the other columns, in increasing
    ///   order;
    /// - $L$ is an $h \times r$ lower triangular matrix with ones on its diagonal;
    /// - $E$ is an $r \times w$ matrix in row echelon form whose row $k$ has its first nonzero
    ///   element in column $Q_k$;
    ///
    /// and $PA = LE$ modulo $m$. Unlike an LU decomposition, a PLE decomposition reveals the rank
    /// profile matrix of $A$: the matrix with ones at the $r$ positions $(P_k, Q_k)$, for $k < r$,
    /// and zeros elsewhere. It is the only matrix with at most one 1 in each row and column whose
    /// top-left $i \times j$ submatrices have the same ranks as those of $A$, for all $i$ and $j$.
    /// The rows $P_r, \ldots, P_{h - 1}$, which hold no pivot, are in increasing order.
    ///
    /// The modulus must be prime. Elimination only ever divides by a pivot, so if $m$ is composite
    /// but every pivot is a unit modulo $m$, the decomposition is still correct.
    ///
    /// # Worst-case complexity
    /// $T(h, w) = O(hw\min(h, w))$
    ///
    /// $M(h, w) = O(hw)$
    ///
    /// where $T$ is time, $M$ is additional memory, $h$ is the height of the matrix, and $w$ is its
    /// width.
    ///
    /// # Panics
    /// Panics if `m` is zero, if any element of the matrix is greater than or equal to `m`, or if a
    /// pivot is not invertible modulo `m`, which can only happen if `m` is composite.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::linear_algebra::traits::ModPleDecomposition;
    /// use malachite_base::unsigned_matrix::UnsignedMatrix;
    ///
    /// let a = UnsignedMatrix::<u8>::from_str("[0, 1; 1, 0]").unwrap();
    /// let (p, q, l, e, rank) = a.mod_ple_decomposition(7);
    /// assert_eq!(p, &[1, 0]);
    /// assert_eq!(q, &[0, 1]);
    /// assert_eq!(l.to_string(), "[1, 0; 0, 1]");
    /// assert_eq!(e.to_string(), "[1, 0; 0, 1]");
    /// assert_eq!(rank, 2);
    ///
    /// // A matrix of rank 2: its second row is twice its first.
    /// let a = UnsignedMatrix::<u8>::from_str("[1, 2, 3; 2, 4, 6; 1, 0, 1]").unwrap();
    /// let (p, q, l, e, rank) = a.mod_ple_decomposition(7);
    /// assert_eq!(p, &[0, 2, 1]);
    /// assert_eq!(q, &[0, 1, 2]);
    /// assert_eq!(l.to_string(), "[1, 0; 1, 1; 2, 0]");
    /// assert_eq!(e.to_string(), "[1, 2, 3; 0, 5, 5]");
    /// assert_eq!(rank, 2);
    ///
    /// // A matrix whose first column is zero, so that its first pivot is in column 1.
    /// let a = UnsignedMatrix::<u8>::from_str("[0, 2, 4, 1; 0, 1, 2, 3; 0, 3, 1, 4]").unwrap();
    /// let (p, q, l, e, rank) = a.mod_ple_decomposition(5);
    /// assert_eq!(p, &[0, 1, 2]);
    /// assert_eq!(q, &[1, 0, 2, 3]);
    /// assert_eq!(l.to_string(), "[1; 3; 4]");
    /// assert_eq!(e.to_string(), "[0, 2, 4, 1]");
    /// assert_eq!(rank, 1);
    ///
    /// // The pivots are in rows 1 and 3; rows 0 and 2 follow, in increasing order.
    /// let a = UnsignedMatrix::<u8>::from_str("[0, 0; 1, 2; 2, 4; 0, 3]").unwrap();
    /// let (p, q, l, e, rank) = a.mod_ple_decomposition(5);
    /// assert_eq!(p, &[1, 3, 0, 2]);
    /// assert_eq!(q, &[0, 1]);
    /// assert_eq!(l.to_string(), "[1, 0; 0, 1; 0, 0; 2, 0]");
    /// assert_eq!(e.to_string(), "[1, 2; 0, 3]");
    /// assert_eq!(rank, 2);
    /// ```
    ///
    /// This is equivalent to `nmod_mat_ple` from `nmod_mat/ple.c`, FLINT 3.7.0-dev, with no flags,
    /// except that $L$ and $E$ are returned as separate matrices rather than packed into one, and
    /// that it panics if an element is not reduced. The algorithm is chosen by Malachite's own
    /// measurements; every algorithm gives the same output.
    #[inline]
    fn mod_ple_decomposition(self, m: T) -> Self::Output {
        mod_ple_decomposition_helper(self, m)
    }
}

impl<T: PrimitiveUnsigned> ModPleDecomposition<T> for &UnsignedMatrix<T> {
    type Output = (
        Vec<u64>,
        Vec<u64>,
        UnsignedMatrix<T>,
        UnsignedMatrix<T>,
        u64,
    );

    /// Computes a PLE decomposition of an [`UnsignedMatrix`] modulo a prime $m$, taking the matrix
    /// by reference.
    ///
    /// The elements of the matrix must already be reduced modulo $m$. The result is a tuple $(P, Q,
    /// L, E, r)$, where $r$ is the rank of the $h \times w$ matrix $A$ and:
    /// - $P$ is a permutation of $0, 1, \ldots, h - 1$, and $PA$ is the matrix whose row $i$ is row
    ///   $P_i$ of $A$;
    /// - $Q$ is a permutation of $0, 1, \ldots, w - 1$ whose first $r$ elements are the columns of
    ///   the pivots of $E$, in increasing order, followed by the other columns, in increasing
    ///   order;
    /// - $L$ is an $h \times r$ lower triangular matrix with ones on its diagonal;
    /// - $E$ is an $r \times w$ matrix in row echelon form whose row $k$ has its first nonzero
    ///   element in column $Q_k$;
    ///
    /// and $PA = LE$ modulo $m$. Unlike an LU decomposition, a PLE decomposition reveals the rank
    /// profile matrix of $A$: the matrix with ones at the $r$ positions $(P_k, Q_k)$, for $k < r$,
    /// and zeros elsewhere. It is the only matrix with at most one 1 in each row and column whose
    /// top-left $i \times j$ submatrices have the same ranks as those of $A$, for all $i$ and $j$.
    /// The rows $P_r, \ldots, P_{h - 1}$, which hold no pivot, are in increasing order.
    ///
    /// The modulus must be prime. Elimination only ever divides by a pivot, so if $m$ is composite
    /// but every pivot is a unit modulo $m$, the decomposition is still correct.
    ///
    /// # Worst-case complexity
    /// $T(h, w) = O(hw\min(h, w))$
    ///
    /// $M(h, w) = O(hw)$
    ///
    /// where $T$ is time, $M$ is additional memory, $h$ is the height of the matrix, and $w$ is its
    /// width.
    ///
    /// # Panics
    /// Panics if `m` is zero, if any element of the matrix is greater than or equal to `m`, or if a
    /// pivot is not invertible modulo `m`, which can only happen if `m` is composite.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::linear_algebra::traits::ModPleDecomposition;
    /// use malachite_base::unsigned_matrix::UnsignedMatrix;
    ///
    /// let a = UnsignedMatrix::<u8>::from_str("[0, 1; 1, 0]").unwrap();
    /// let (p, q, l, e, rank) = (&a).mod_ple_decomposition(7);
    /// assert_eq!(p, &[1, 0]);
    /// assert_eq!(q, &[0, 1]);
    /// assert_eq!(l.to_string(), "[1, 0; 0, 1]");
    /// assert_eq!(e.to_string(), "[1, 0; 0, 1]");
    /// assert_eq!(rank, 2);
    ///
    /// // A matrix of rank 2: its second row is twice its first.
    /// let a = UnsignedMatrix::<u8>::from_str("[1, 2, 3; 2, 4, 6; 1, 0, 1]").unwrap();
    /// let (p, q, l, e, rank) = (&a).mod_ple_decomposition(7);
    /// assert_eq!(p, &[0, 2, 1]);
    /// assert_eq!(q, &[0, 1, 2]);
    /// assert_eq!(l.to_string(), "[1, 0; 1, 1; 2, 0]");
    /// assert_eq!(e.to_string(), "[1, 2, 3; 0, 5, 5]");
    /// assert_eq!(rank, 2);
    ///
    /// // A matrix whose first column is zero, so that its first pivot is in column 1.
    /// let a = UnsignedMatrix::<u8>::from_str("[0, 2, 4, 1; 0, 1, 2, 3; 0, 3, 1, 4]").unwrap();
    /// let (p, q, l, e, rank) = (&a).mod_ple_decomposition(5);
    /// assert_eq!(p, &[0, 1, 2]);
    /// assert_eq!(q, &[1, 0, 2, 3]);
    /// assert_eq!(l.to_string(), "[1; 3; 4]");
    /// assert_eq!(e.to_string(), "[0, 2, 4, 1]");
    /// assert_eq!(rank, 1);
    ///
    /// // The pivots are in rows 1 and 3; rows 0 and 2 follow, in increasing order.
    /// let a = UnsignedMatrix::<u8>::from_str("[0, 0; 1, 2; 2, 4; 0, 3]").unwrap();
    /// let (p, q, l, e, rank) = (&a).mod_ple_decomposition(5);
    /// assert_eq!(p, &[1, 3, 0, 2]);
    /// assert_eq!(q, &[0, 1]);
    /// assert_eq!(l.to_string(), "[1, 0; 0, 1; 0, 0; 2, 0]");
    /// assert_eq!(e.to_string(), "[1, 2; 0, 3]");
    /// assert_eq!(rank, 2);
    /// ```
    ///
    /// This is equivalent to `nmod_mat_ple` from `nmod_mat/ple.c`, FLINT 3.7.0-dev, with no flags,
    /// except that $L$ and $E$ are returned as separate matrices rather than packed into one, and
    /// that it panics if an element is not reduced. The algorithm is chosen by Malachite's own
    /// measurements; every algorithm gives the same output.
    #[inline]
    fn mod_ple_decomposition(self, m: T) -> Self::Output {
        mod_ple_decomposition_helper(self.clone(), m)
    }
}
