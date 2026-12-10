// Copyright © 2026 Mikhail Hogrefe
//
// Uses code adopted from the FLINT Library.
//
//      Copyright © 2006 Jason Papadopoulos
//
//      Copyright © 2006, 2011 William Hart
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

// Montgomery's block Lanczos algorithm for finding nullspace vectors of a sparse matrix over GF(2),
// and the light filtering that precedes it.

use crate::num::arithmetic::traits::{Parity, PowerOf2};
use crate::num::conversion::traits::WrappingFrom;
use crate::num::factorization::factor::FlintRandomState;
use crate::num::factorization::qsieve::linalg::LaCol;
use crate::num::logic::traits::BitAccess;
use crate::num::modular::traits::ModPowerOf2;
use crate::split_into_chunks_mut;
use alloc::vec::Vec;

// Returns whether the entry with indices i and l is 1 in the supplied 64 x N matrix. This is used
// to read the nullspace vectors that are output by the Lanczos routine.
//
// This is get_null_entry from qsieve/block_lanczos.c, FLINT 3.7.0-dev.
#[inline]
pub const fn get_null_entry(nullrows: &[u64], i: usize, l: u64) -> bool {
    nullrows[i] & (1 << l) != 0
}

// Performs light filtering on the nrows x ncols matrix specified by `cols`: deletes the columns
// that contain a singleton row, then resizes the matrix to have `extra_rels` more columns than
// rows. Since deleting a column reduces the counts in several rows, the process iterates to
// convergence. This is not intended to make the Lanczos iteration faster (though it does); without
// it, the matrix step fails outright for some factorizations. Returns the new numbers of rows and
// columns; the rows are renumbered to be consecutive.
//
// This is reduce_matrix from qsieve/block_lanczos.c, FLINT 3.7.0-dev, which takes extra_rels from
// the sieve state.
pub fn reduce_matrix(
    extra_rels: usize,
    nrows: usize,
    ncols: usize,
    cols: &mut [LaCol],
) -> (usize, usize) {
    // count the number of nonzero entries in each row
    let mut counts = vec![0usize; nrows];
    for col in &cols[..ncols] {
        for &r in &col.data {
            counts[r] += 1;
        }
    }
    let mut reduced_rows = nrows;
    let mut reduced_cols = ncols;
    loop {
        let r = reduced_rows;
        // Remove any columns that contain the only entry in one or more rows, then update the row
        // counts to reflect the missing column. Iterate until no more columns can be deleted.
        loop {
            let c = reduced_cols;
            let mut j = 0;
            for i in 0..reduced_cols {
                if cols[i].data.iter().any(|&row| counts[row] < 2) {
                    for &row in &cols[i].data {
                        counts[row] -= 1;
                    }
                    cols[i].clear();
                } else {
                    cols.swap(j, i);
                    j += 1;
                }
            }
            reduced_cols = j;
            if c == reduced_cols {
                break;
            }
        }
        // count the number of rows that contain a nonzero entry
        reduced_rows = counts.iter().filter(|&&c| c != 0).count();
        // Since deleting a column reduces the weight of many rows, the number of nonzero rows may
        // be much less than the number of columns. Delete more columns until the matrix has the
        // correct aspect ratio. The columns at the end are the heaviest, so delete those (and
        // update the row counts again).
        if reduced_cols > reduced_rows + extra_rels {
            for col in &mut cols[reduced_rows + extra_rels..reduced_cols] {
                for &row in &col.data {
                    counts[row] -= 1;
                }
                col.clear();
            }
            reduced_cols = reduced_rows + extra_rels;
        }
        // If any columns were deleted in the previous step, the matrix is less dense and more
        // columns can be deleted; iterate until no further deletions are possible.
        if r == reduced_rows {
            break;
        }
    }
    let mut j = 0;
    for c in &mut counts {
        if *c > 0 {
            *c = j;
            j += 1;
        }
    }
    for col in &mut cols[..reduced_cols] {
        for row in &mut col.data {
            *row = counts[*row];
        }
    }
    (reduced_rows, reduced_cols)
}

// Computes c = a b, where all operands are 64 x 64 matrices (64 words of 64 bits each).
//
// This is mul_64x64_64x64 from qsieve/block_lanczos.c, FLINT 3.7.0-dev.
fn mul_64x64_64x64(a: &[u64; 64], b: &[u64; 64]) -> [u64; 64] {
    let mut tmp = [0; 64];
    for (t, &a_i) in tmp.iter_mut().zip(a.iter()) {
        let mut ai = a_i;
        let mut j = 0;
        let mut accum = 0;
        while ai != 0 {
            if ai.odd() {
                accum ^= b[j];
            }
            ai >>= 1;
            j += 1;
        }
        *t = accum;
    }
    tmp
}

// Fills c, an 8 x 256 matrix of words, with partial matrix products: for 0 <= i < 256, row j of c
// holds (i << 8j) x, with the parenthesized value a 1 x 64 vector over GF(2).
//
// This is precompute_Nx64_64x64 from qsieve/block_lanczos.c, FLINT 3.7.0-dev.
fn precompute_nx64_64x64(x: &[u64; 64], c: &mut [u64]) {
    for j in 0..8 {
        for i in 0..256 {
            let mut k = 0;
            let mut index = i;
            let mut accum = 0;
            while index != 0 {
                if index.odd() {
                    accum ^= x[(j << 3) + k];
                }
                index >>= 1;
                k += 1;
            }
            c[(j << 8) + i] = accum;
        }
    }
}

// Multiplies the n x 64 matrix v by the 64 x 64 matrix x, and XORs the n x 64 result into y. c is
// an 8 x 256 scratch matrix.
//
// This is mul_Nx64_64x64_acc from qsieve/block_lanczos.c, FLINT 3.7.0-dev.
fn mul_nx64_64x64_acc(v: &[u64], x: &[u64; 64], c: &mut [u64], y: &mut [u64], n: usize) {
    precompute_nx64_64x64(x, c);
    for (yi, &word) in y[..n].iter_mut().zip(v[..n].iter()) {
        *yi ^= c[word.mod_power_of_2(8) as usize]
            ^ c[256 + (word >> 8).mod_power_of_2(8) as usize]
            ^ c[2 * 256 + (word >> 16).mod_power_of_2(8) as usize]
            ^ c[3 * 256 + (word >> 24).mod_power_of_2(8) as usize]
            ^ c[4 * 256 + (word >> 32).mod_power_of_2(8) as usize]
            ^ c[5 * 256 + (word >> 40).mod_power_of_2(8) as usize]
            ^ c[6 * 256 + (word >> 48).mod_power_of_2(8) as usize]
            ^ c[7 * 256 + (word >> 56) as usize];
    }
}

// Computes the 64 x 64 matrix x^T y, for n x 64 matrices x and y. c is a 256 x 8 scratch matrix.
//
// This is mul_64xN_Nx64 from qsieve/block_lanczos.c, FLINT 3.7.0-dev.
fn mul_64xn_nx64(x: &[u64], y: &[u64], c: &mut [u64], n: usize) -> [u64; 64] {
    c[..256 * 8].fill(0);
    let mut xy = [0; 64];
    for (&xi, &yi) in x[..n].iter().zip(y[..n].iter()) {
        for k in 0..8 {
            c[(k << 8) + (xi >> (k << 3)).mod_power_of_2(8) as usize] ^= yi;
        }
    }
    for i in 0..8 {
        let mut a = [0u64; 8];
        for j in 0..256 {
            if (j >> i).odd() {
                for (k, a_k) in a.iter_mut().enumerate() {
                    *a_k ^= c[(k << 8) + j];
                }
            }
        }
        for (k, &a_k) in a.iter().enumerate() {
            xy[(k << 3) + i] = a_k;
        }
    }
    xy
}

// Given a 64 x 64 matrix t and a list `last_s` of column indices, finds a submatrix of t that is
// invertible, inverts it into w, and lists in s the columns represented in w. Returns the number of
// such columns, or 0 on failure.
//
// This is find_nonsingular_sub from qsieve/block_lanczos.c, FLINT 3.7.0-dev.
fn find_nonsingular_sub(
    t: &[u64; 64],
    s: &mut [usize; 64],
    last_s: &[usize; 64],
    last_dim: usize,
    w: &mut [u64; 64],
) -> usize {
    // M = [t | I], for I the 64 x 64 identity matrix
    let mut m = [[0u64; 2]; 64];
    for i in 0..64 {
        m[i] = [t[i], u64::power_of_2(u64::wrapping_from(i))];
    }
    // Put the column indices from last_s at the back of cols, and copy to the beginning of cols any
    // column indices not in last_s.
    let mut cols = [0usize; 64];
    let mut mask = 0u64;
    for i in 0..last_dim {
        cols[63 - i] = last_s[i];
        mask |= u64::power_of_2(u64::wrapping_from(last_s[i]));
    }
    let mut j = 0;
    for i in 0..64 {
        if !mask.get_bit(u64::wrapping_from(i)) {
            cols[j] = i;
            j += 1;
        }
    }
    // compute the inverse of t
    let mut dim = 0;
    for i in 0..64 {
        // find the next pivot row and put it in row i
        let mask = u64::power_of_2(u64::wrapping_from(cols[i]));
        let ci = cols[i];
        let mut found = None;
        for &cj in &cols[i..] {
            if m[cj][0] & mask != 0 {
                m.swap(ci, cj);
                found = Some(cj);
                break;
            }
        }
        // if a pivot row was found, eliminate the pivot column from all other rows
        if found.is_some() {
            for &cj in &cols {
                if cj != ci && m[cj][0] & mask != 0 {
                    m[cj][0] ^= m[ci][0];
                    m[cj][1] ^= m[ci][1];
                }
            }
            // add the pivot column to the list of accepted columns
            s[dim] = cols[i];
            dim += 1;
            continue;
        }
        // otherwise, use the right-hand half of M to compensate for the absence of a pivot column
        let mut found = false;
        for &cj in &cols[i..] {
            if m[cj][1] & mask != 0 {
                m.swap(ci, cj);
                found = true;
                break;
            }
        }
        if !found {
            // the submatrix is not invertible
            return 0;
        }
        // eliminate the pivot column from the other rows of the inverse
        for &cj in &cols {
            if cj != ci && m[cj][1] & mask != 0 {
                m[cj][0] ^= m[ci][0];
                m[cj][1] ^= m[ci][1];
            }
        }
        // wipe out the pivot row
        m[ci] = [0, 0];
    }
    // the right-hand half of M is the desired inverse
    for i in 0..64 {
        w[i] = m[i][1];
    }
    // The block Lanczos recurrence depends on all columns of t appearing in s or last_s.
    let mut mask = 0u64;
    for &c in &s[..dim] {
        mask |= u64::power_of_2(u64::wrapping_from(c));
    }
    for &c in &last_s[..last_dim] {
        mask |= u64::power_of_2(u64::wrapping_from(c));
    }
    if mask != u64::MAX {
        // not all columns are used
        return 0;
    }
    dim
}

// Computes b = A x, for the matrix A stored by columns. b has `vsize` words.
//
// This is mul_MxN_Nx64 from qsieve/block_lanczos.c, FLINT 3.7.0-dev, without dense rows, which the
// quadratic sieve does not use.
fn mul_mxn_nx64(vsize: usize, ncols: usize, a: &[LaCol], x: &[u64], b: &mut [u64]) {
    b[..vsize].fill(0);
    for (col, &tmp) in a[..ncols].iter().zip(x.iter()) {
        for &row in &col.data {
            b[row] ^= tmp;
        }
    }
}

// Computes b = A^T x, for the matrix A stored by columns.
//
// This is mul_trans_MxN_Nx64 from qsieve/block_lanczos.c, FLINT 3.7.0-dev, without dense rows.
fn mul_trans_mxn_nx64(ncols: usize, a: &[LaCol], x: &[u64], b: &mut [u64]) {
    for (bi, col) in b[..ncols].iter_mut().zip(a[..ncols].iter()) {
        let mut accum = 0;
        for &row in &col.data {
            accum ^= x[row];
        }
        *bi = accum;
    }
}

// Transposes the vector v of 64-bit words into the 64 rows of trans, each of `row_words` words.
//
// This is transpose_vector from qsieve/block_lanczos.c, FLINT 3.7.0-dev.
fn transpose_vector(ncols: usize, v: &[u64], trans: &mut [u64], row_words: usize) {
    for (i, &w) in v[..ncols].iter().enumerate() {
        let col = i >> 6;
        let mask = u64::power_of_2(u64::wrapping_from(i % 64));
        let mut word = w;
        let mut j = 0;
        while word != 0 {
            if word.odd() {
                trans[j * row_words + col] |= mask;
            }
            word >>= 1;
            j += 1;
        }
    }
}

// Once the block Lanczos iteration has finished, x and v contain mostly nullspace vectors between
// them, and possibly some columns that are linear combinations of nullspace vectors. Given ax and
// av, the products of x and v with the matrix, this uses Gaussian elimination on the columns of [ax
// | av] to find all the linearly dependent columns. The column operations are mirrored in [x | v],
// the independent columns are skipped, and the dependent columns are copied back into x, which
// becomes the nullspace output.
//
// This is combine_cols from qsieve/block_lanczos.c, FLINT 3.7.0-dev, with both v and av present.
fn combine_cols(ncols: usize, x: &mut [u64], v: &[u64], ax: &[u64], av: &[u64]) {
    let num_deps = 128;
    let col_words = ncols.div_ceil(64);
    // num_deps rows of col_words words each
    let mut buffer = vec![0u64; (num_deps * col_words) << 1];
    let (matrix, amatrix) = buffer.split_at_mut(num_deps * col_words);
    // Operations on columns become operations on rows if all the vectors are first transposed.
    let half = col_words << 6;
    transpose_vector(ncols, x, &mut matrix[..half], col_words);
    transpose_vector(ncols, ax, &mut amatrix[..half], col_words);
    transpose_vector(ncols, v, &mut matrix[half..], col_words);
    transpose_vector(ncols, av, &mut amatrix[half..], col_words);
    // Keep eliminating rows until the unprocessed part of amatrix is all zero. The rows where this
    // happens correspond to linearly dependent vectors in the nullspace.
    let mut i = 0;
    let mut bitpos = 0;
    while i < num_deps && bitpos < ncols {
        // find the next pivot row
        let mask = u64::power_of_2(u64::wrapping_from(bitpos % 64));
        let col = bitpos >> 6;
        if let Some(j) = (i..num_deps).find(|&j| amatrix[j * col_words + col] & mask != 0) {
            swap_rows(matrix, col_words, i, j);
            swap_rows(amatrix, col_words, i, j);
            // A pivot was found; eliminate it from the remaining rows. The entire row, not just its
            // nonzero part, must be eliminated, since the corresponding (dense) row of matrix must
            // have the same operation applied.
            for j in j + 1..num_deps {
                if amatrix[j * col_words + col] & mask != 0 {
                    xor_row_into(amatrix, col_words, i, j);
                    xor_row_into(matrix, col_words, i, j);
                }
            }
            i += 1;
        }
        bitpos += 1;
    }
    // transpose rows i to 64 back into x
    for (j, xj) in x[..ncols].iter_mut().enumerate() {
        let col = j >> 6;
        let mask = u64::power_of_2(u64::wrapping_from(j % 64));
        let mut word = 0;
        for (k, row) in matrix.chunks_exact(col_words).enumerate().take(64).skip(i) {
            if row[col] & mask != 0 {
                word |= u64::power_of_2(u64::wrapping_from(k));
            }
        }
        *xj = word;
    }
}

// Swaps rows i and j of a matrix stored by rows of `row_words` words.
fn swap_rows(m: &mut [u64], row_words: usize, i: usize, j: usize) {
    if i != j {
        let (i, j) = (i.min(j), i.max(j));
        let (a, b) = m.split_at_mut(j * row_words);
        a[i * row_words..(i + 1) * row_words].swap_with_slice(&mut b[..row_words]);
    }
}

// Applies row_j ^= row_i, for i < j, to a matrix stored by rows of `row_words` words.
fn xor_row_into(m: &mut [u64], row_words: usize, i: usize, j: usize) {
    let (a, b) = m.split_at_mut(j * row_words);
    for (x, &y) in b[..row_words]
        .iter_mut()
        .zip(&a[i * row_words..(i + 1) * row_words])
    {
        *x ^= y;
    }
}

#[doc(hidden)]
pub fn block_lanczos(
    state: &mut FlintRandomState,
    nrows: usize,
    ncols: usize,
    b: &[LaCol],
) -> Option<Vec<u64>> {
    // Solves B x = 0 for nonzero x, returning up to 64 nullspace vectors as the bits of the words
    // of x, or None after a recoverable failure, in which case the caller tries again.
    //
    // This is block_lanczos from qsieve/block_lanczos.c, FLINT 3.7.0-dev, without dense rows.
    let n = ncols;
    // Since B has been preprocessed to ignore singleton rows, the number of rows may really be less
    // than nrows and may be greater than ncols; vsize is the maximum of the two.
    let vsize = nrows.max(ncols);
    // v[0], v[1], v[2], vnext, and the scratch space, in one allocation; the iteration rotates the
    // slices. The vectors are padded apart by 8 words: the products read v[0], v[1], and v[2] and
    // write vnext at equal offsets, and vectors exactly vsize words apart are slower.
    let stride = vsize + 8;
    let mut buffer = vec![0u64; (stride << 2) + vsize.max(256 << 3)];
    split_into_chunks_mut!(buffer, stride, [v0, v1, v2, vnext], scratch);
    let mut vnext = &mut vnext[..vsize];
    let mut v: [&mut [u64]; 3] = [&mut v0[..vsize], &mut v1[..vsize], &mut v2[..vsize]];
    let mut winv = [[0u64; 64]; 3];
    let mut vt_a_v = [[0u64; 64]; 2];
    let mut vt_a2_v = [[0u64; 64]; 2];
    // The iteration computes v[0], vt_a_v[0], vt_a2_v[0], s[0], and winv[0]. The previous versions
    // start off empty, except for s[1], which contains all the column indices.
    let mut s = [[0usize; 64]; 2];
    for (i, si) in s[1].iter_mut().enumerate() {
        *si = i;
    }
    let mut dim0 = 0;
    let mut dim1 = 64;
    let mut mask1 = u64::MAX;
    // The computed solution x starts off random, and v[0] starts off as B x. This initial copy of
    // v[0] must be saved separately.
    for vi in &mut v[0][..n] {
        *vi = state.next_limb();
    }
    let mut x = v[0].to_vec();
    mul_mxn_nx64(vsize, ncols, b, v[0], scratch);
    mul_trans_mxn_nx64(ncols, b, scratch, v[0]);
    let v0 = v[0].to_vec();
    loop {
        // Multiply the current v[0] by a symmetrized version of B, B^T B, called A.
        mul_mxn_nx64(vsize, ncols, b, v[0], scratch);
        mul_trans_mxn_nx64(ncols, b, scratch, vnext);
        // compute v0^T A v0 and (A v0)^T (A v0)
        vt_a_v[0] = mul_64xn_nx64(v[0], vnext, scratch, n);
        vt_a2_v[0] = mul_64xn_nx64(vnext, vnext, scratch, n);
        // if the former is orthogonal to itself, the iteration has finished
        if vt_a_v[0].iter().all(|&w| w == 0) {
            break;
        }
        // Find the size-dim0 nonsingular submatrix of v0^T A v0, invert it, and list the column
        // indices present in the submatrix.
        let (s0, s1) = s.split_at_mut(1);
        dim0 = find_nonsingular_sub(&vt_a_v[0], &mut s0[0], &s1[0], dim1, &mut winv[0]);
        if dim0 == 0 {
            break;
        }
        // mask0 has a set bit for every column that participates in the inverted submatrix
        let mut mask0 = 0u64;
        for &c in &s[0][..dim0] {
            mask0 |= u64::power_of_2(u64::wrapping_from(c));
        }
        // compute d
        let mut d = [0u64; 64];
        for i in 0..64 {
            d[i] = (vt_a2_v[0][i] & mask0) ^ vt_a_v[0][i];
        }
        d = mul_64x64_64x64(&winv[0], &d);
        for (i, di) in d.iter_mut().enumerate() {
            *di ^= u64::power_of_2(u64::wrapping_from(i));
        }
        // compute e
        let mut e = mul_64x64_64x64(&winv[1], &vt_a_v[0]);
        for ei in &mut e {
            *ei &= mask0;
        }
        // compute f
        let mut f = mul_64x64_64x64(&vt_a_v[1], &winv[1]);
        for (i, fi) in f.iter_mut().enumerate() {
            *fi ^= u64::power_of_2(u64::wrapping_from(i));
        }
        f = mul_64x64_64x64(&winv[2], &f);
        let mut f2 = [0u64; 64];
        for i in 0..64 {
            f2[i] = ((vt_a2_v[1][i] & mask1) ^ vt_a_v[1][i]) & mask0;
        }
        f = mul_64x64_64x64(&f, &f2);
        // compute the next v
        for w in &mut vnext[..n] {
            *w &= mask0;
        }
        mul_nx64_64x64_acc(v[0], &d, scratch, vnext, n);
        mul_nx64_64x64_acc(v[1], &e, scratch, vnext, n);
        mul_nx64_64x64_acc(v[2], &f, scratch, vnext, n);
        // update the computed solution x
        let mut d = mul_64xn_nx64(v[0], &v0, scratch, n);
        d = mul_64x64_64x64(&winv[0], &d);
        mul_nx64_64x64_acc(v[0], &d, scratch, &mut x, n);
        // rotate all the variables
        v.rotate_right(1);
        core::mem::swap(&mut v[0], &mut vnext);
        winv.rotate_right(1);
        vt_a_v.swap(0, 1);
        vt_a2_v.swap(0, 1);
        s[1] = s[0];
        mask1 = mask0;
        dim1 = dim0;
    }
    // if a recoverable failure occurred, start everything over again
    if dim0 == 0 {
        return None;
    }
    // convert the output of the iteration to an actual collection of nullspace vectors
    let [v0_vec, v1_vec, v2_vec] = &mut v;
    mul_mxn_nx64(vsize, ncols, b, &x, v1_vec);
    mul_mxn_nx64(vsize, ncols, b, v0_vec, v2_vec);
    combine_cols(ncols, &mut x, v0_vec, v1_vec, v2_vec);
    // verify that these really are linear dependencies of B
    mul_mxn_nx64(vsize, ncols, b, &x, v0_vec);
    if let Some(i) = v0_vec[..ncols].iter().position(|&w| w != 0) {
        panic!("lanczos error: dependencies don't work {i}");
    }
    Some(x)
}
