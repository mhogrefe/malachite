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

//! A packed representation of the rows of a basis, for the floating-point LLL algorithms, ported
//! from FLINT's `fmpz_lll/packed.c`.
//!
//! Every element is stored in a slot of `m` limbs, in two's complement, and the slots of a row are
//! contiguous. Rows are addressed through a table of offsets, so that moving a row is O(d). Row
//! operations are done slot by slot modulo $2^{mW}$, where $W$ is the width of a limb, with no
//! carries between slots. This is exact because an upper bound on the bit length of the elements of
//! each row is maintained: an operation is only done if the bound on its result fits in the slots;
//! otherwise the exact bit lengths are recomputed and, if necessary, the slots are widened by a
//! limb. Slots are narrowed again when every row fits comfortably in one limb fewer.

use crate::integer::Integer;
use crate::integer_matrix::IntegerMatrix;
use crate::natural::arithmetic::add::limbs_slice_add_same_length_in_place_left;
use crate::natural::arithmetic::add_mul::limbs_slice_add_mul_limb_same_length_in_place_left;
use crate::natural::arithmetic::mul::mul_low::limbs_mul_low_same_length;
use crate::natural::arithmetic::neg::limbs_neg_in_place;
use crate::natural::arithmetic::shl::limbs_shl_to_out;
use crate::natural::arithmetic::sub::limbs_sub_same_length_in_place_left;
use crate::natural::arithmetic::sub_mul::limbs_sub_mul_limb_same_length_in_place_left;
use crate::platform::{DoubleLimb, Limb, SignedLimb};
use alloc::vec;
use alloc::vec::Vec;
use malachite_base::num::arithmetic::traits::NegAssign;
use malachite_base::num::basic::integers::PrimitiveInt;
use malachite_base::num::conversion::traits::{
    ConvertibleFrom, ExactFrom, JoinHalves, SplitInHalf, WrappingFrom,
};
use malachite_base::num::logic::traits::SignificantBits;

// Elements with at most this many bits fit in slots of `m` limbs. This is FLINT's `SLOT_MAX_BITS`.
const fn slot_max_bits(m: usize) -> u64 {
    ((m as u64) << Limb::LOG_WIDTH) - 2
}

// Headroom, in bits, when choosing the number of limbs per slot. This is FLINT's `PACKED_HEADROOM`.
const PACKED_HEADROOM: u64 = 16;

// Do not pack if the elements need more than this many limbs. This is FLINT's
// `FMPZ_LLL_PACKED_MAX_LIMBS`.
pub(crate) const PACKED_MAX_LIMBS: usize = 32;

// Do not pack if the packed matrix would need more than this many limbs. This is FLINT's
// `FMPZ_LLL_PACKED_MAX_SIZE`.
pub(crate) const PACKED_MAX_SIZE: usize = 1 << 26;

// Whether the slot `x` is negative.
#[inline]
fn is_negative(x: &[Limb]) -> bool {
    x.last().unwrap().get_highest_bit()
}

// Sets `abs` to the absolute value of the slot `x`, returning its number of significant limbs.
fn abs_limbs(abs: &mut [Limb], x: &[Limb]) -> usize {
    abs.copy_from_slice(x);
    if is_negative(x) {
        limbs_neg_in_place(abs);
    }
    abs.iter().rposition(|&y| y != 0).map_or(0, |i| i + 1)
}

// The bit length of the absolute value of an m-limb two's complement value, using `tmp`, of length
// `m`, as scratch. This is FLINT's `_twos_bits`.
fn twos_bits(x: &[Limb], tmp: &mut [Limb]) -> u64 {
    let size = abs_limbs(tmp, x);
    if size == 0 {
        0
    } else {
        ((size as u64 - 1) << Limb::LOG_WIDTH) + tmp[size - 1].significant_bits()
    }
}

// `x` as a limb, if it fits; it always does with 64-bit limbs.
#[inline]
fn limb_from_u64(x: u64) -> Option<Limb> {
    Limb::convertible_from(x).then(|| Limb::wrapping_from(x))
}

// The top 53 bits of the nonzero natural number `xs` (without trailing zero limbs), which has
// `bits` significant bits, truncated.
fn top_53(xs: &[Limb], bits: u64) -> u64 {
    // At most 53 + W - 1 bits are needed, which span at most three limbs.
    let shift = bits.saturating_sub(53);
    let start = usize::exact_from(shift >> Limb::LOG_WIDTH);
    let mut acc = 0u128;
    for (k, &x) in xs[start..].iter().enumerate().take(3) {
        acc |= u128::from(x) << ((k as u64) << Limb::LOG_WIDTH);
    }
    u64::wrapping_from(acc >> (shift & Limb::WIDTH_MASK))
}

// The largest number of limbs per slot for which `PackedRows::dot` keeps its scratch on the stack.
// This is FLINT's `FLINT_MPN_DOT_TAB_N`, and FLINT's multiprecision LLL only packs rows with slots
// of at most this many limbs, as FLINT's `FMPZ_LLL_PACKED_MAX_LIMBS_MPF`.
pub(crate) const PACKED_MAX_LIMBS_MPF: usize = 4;

// Adds |x| |y|, or, if `negative`, subtracts it, to the two's complement accumulator `acc`, where
// `x` and `y` have the same length, `prod` is scratch of twice that length, and `acc` is at least
// twice as long.
fn add_signed_product(acc: &mut [Limb], prod: &mut [Limb], x: &[Limb], y: &[Limb], negative: bool) {
    let m = x.len();
    prod.fill(0);
    for (i, &xi) in x.iter().enumerate() {
        let mut carry: Limb = 0;
        for (j, &yj) in y.iter().enumerate() {
            let t = DoubleLimb::from(xi) * DoubleLimb::from(yj)
                + DoubleLimb::from(prod[i + j])
                + DoubleLimb::from(carry);
            prod[i + j] = Limb::wrapping_from(t);
            carry = t.upper_half();
        }
        prod[i + m] = carry;
    }
    let mut carry = false;
    for (k, a) in acc.iter_mut().enumerate() {
        let p = if k < m << 1 { prod[k] } else { 0 };
        if !carry && p == 0 && k >= m << 1 {
            break;
        }
        let (t, c1) = if negative {
            a.overflowing_sub(p)
        } else {
            a.overflowing_add(p)
        };
        let (t, c2) = if negative {
            t.overflowing_sub(Limb::from(carry))
        } else {
            t.overflowing_add(Limb::from(carry))
        };
        *a = t;
        carry = c1 || c2;
    }
}

// The exact scalar product of the two's complement slots of `a` and `b`, each of `m` limbs, using
// `scratch`, of length 6 m + 2. The result has at most 2 (m W - 2) + bits(len) + 1 bits, which fit
// in 2 m + 2 limbs.
fn dot_slots(a: &[Limb], b: &[Limb], m: usize, scratch: &mut [Limb]) -> Integer {
    let (acc, scratch) = scratch.split_at_mut((m << 1) + 2);
    let (prod, scratch) = scratch.split_at_mut(m << 1);
    let (ax, ay) = scratch.split_at_mut(m);
    for (x, y) in a.chunks_exact(m).zip(b.chunks_exact(m)) {
        abs_limbs(ax, x);
        abs_limbs(ay, y);
        add_signed_product(acc, prod, ax, ay, is_negative(x) != is_negative(y));
    }
    Integer::from_twos_complement_limbs_asc(acc)
}

// Sets each slot of `a`, of `m` limbs, to itself plus (if `add`) or minus the corresponding slot of
// `b`, modulo 2^(m W). One- and two-limb slots are handled in a `Limb` or `DoubleLimb`, as FLINT's
// `_add` and `_sub` do for m = 1 and m = 2.
fn aors_slots(a: &mut [Limb], b: &[Limb], m: usize, add: bool) {
    match m {
        1 => {
            for (x, &y) in a.iter_mut().zip(b) {
                *x = if add {
                    x.wrapping_add(y)
                } else {
                    x.wrapping_sub(y)
                };
            }
        }
        2 => {
            for (x, y) in a
                .as_chunks_mut::<2>()
                .0
                .iter_mut()
                .zip(b.as_chunks::<2>().0)
            {
                let xv = DoubleLimb::join_halves(x[1], x[0]);
                let yv = DoubleLimb::join_halves(y[1], y[0]);
                let r = if add {
                    xv.wrapping_add(yv)
                } else {
                    xv.wrapping_sub(yv)
                };
                (x[1], x[0]) = r.split_in_half();
            }
        }
        _ => {
            for (x, y) in a.chunks_exact_mut(m).zip(b.chunks_exact(m)) {
                if add {
                    limbs_slice_add_same_length_in_place_left(x, y);
                } else {
                    limbs_sub_same_length_in_place_left(x, y);
                }
            }
        }
    }
}

// Sets each slot of `a`, of `m` limbs, to itself plus (if `add`) or minus `u` times the
// corresponding slot of `b`, modulo 2^(m W). One- and two-limb slots are handled in a `Limb` or
// `DoubleLimb`, as FLINT's `_addmul_1` and `_submul_1` do for m = 1 and m = 2.
fn aors_mul_limb_slots(a: &mut [Limb], b: &[Limb], m: usize, u: Limb, add: bool) {
    match m {
        1 => {
            for (x, &y) in a.iter_mut().zip(b) {
                let p = y.wrapping_mul(u);
                *x = if add {
                    x.wrapping_add(p)
                } else {
                    x.wrapping_sub(p)
                };
            }
        }
        2 => {
            let u = DoubleLimb::from(u);
            for (x, y) in a
                .as_chunks_mut::<2>()
                .0
                .iter_mut()
                .zip(b.as_chunks::<2>().0)
            {
                let xv = DoubleLimb::join_halves(x[1], x[0]);
                let p = DoubleLimb::join_halves(y[1], y[0]).wrapping_mul(u);
                let r = if add {
                    xv.wrapping_add(p)
                } else {
                    xv.wrapping_sub(p)
                };
                (x[1], x[0]) = r.split_in_half();
            }
        }
        _ => {
            for (x, y) in a.chunks_exact_mut(m).zip(b.chunks_exact(m)) {
                if add {
                    limbs_slice_add_mul_limb_same_length_in_place_left(x, y, u);
                } else {
                    limbs_sub_mul_limb_same_length_in_place_left(x, y, u);
                }
            }
        }
    }
}

crate_test_fn! {
// The number of limbs per slot for the elements of `b`, including headroom. This is FLINT's
// `fmpz_lll_packed_limbs`.
packed_limbs(b: &IntegerMatrix) -> usize {
    let bits = b.elements.iter().map(SignificantBits::significant_bits).max().unwrap_or(0);
    usize::exact_from((bits + 2 + PACKED_HEADROOM).div_ceil(Limb::WIDTH))
}}

crate_test_struct! {
// The rows of a d x n matrix, each element in a slot of m limbs. This is FLINT's
// `fmpz_lll_packed_struct`.
#[derive(Clone, Debug)]
PackedRows {
    entries: Vec<Limb>,
    // The offset in `entries` of each row; permuted by row moves.
    rows: Vec<usize>,
    // An upper bound on the bit length of the elements of each row.
    bits: Vec<u64>,
    d: usize,
    n: usize,
    m: usize,
}}

impl PackedRows {
    crate_test_fn! {
    // The rows of `b`, in slots of `m` limbs, which must be large enough. This is FLINT's
    // `fmpz_lll_packed_init` followed by `fmpz_lll_packed_set_fmpz_mat`.
    from_matrix(b: &IntegerMatrix, m: usize) -> Self {
        let d = b.height;
        let n = b.width;
        let mut entries = vec![0; d * n * m];
        for i in 0..d {
            for j in 0..n {
                let x = &b.elements[i * n + j];
                let slot = &mut entries[(i * n + j) * m..(i * n + j + 1) * m];
                let limbs = x.to_twos_complement_limbs_asc();
                let fill = if *x < 0u32 { Limb::MAX } else { 0 };
                for (k, s) in slot.iter_mut().enumerate() {
                    *s = limbs.get(k).copied().unwrap_or(fill);
                }
            }
        }
        let bits = (0..d)
            .map(|i| {
                b.elements[i * n..(i + 1) * n]
                    .iter()
                    .map(SignificantBits::significant_bits)
                    .max()
                    .unwrap_or(0)
            })
            .collect();
        Self {
            entries,
            rows: (0..d).map(|i| i * n * m).collect(),
            bits,
            d,
            n,
            m,
        }
    }}

    crate_test_fn! {
    // Writes the rows back to `b`, a d x n matrix. This is FLINT's `fmpz_lll_packed_get_fmpz_mat`.
    to_matrix(&self, b: &mut IntegerMatrix) {
        let (n, m) = (self.n, self.m);
        for i in 0..self.d {
            let row = &self.entries[self.rows[i]..self.rows[i] + n * m];
            for (j, slot) in row.chunks_exact(m).enumerate() {
                b.elements[i * n + j] = Integer::from_twos_complement_limbs_asc(slot);
            }
        }
    }}

    crate_test_const_fn! {
    // The number of limbs per slot.
    #[inline]
    limbs(&self) -> usize {
        self.m
    }}

    crate_test_fn! {
    // The current upper bound on the bit length of the elements of row `i`.
    #[inline]
    row_bits(&self, i: usize) -> u64 {
        self.bits[i]
    }}

    #[inline]
    fn row(&self, i: usize) -> &[Limb] {
        &self.entries[self.rows[i]..self.rows[i] + self.n * self.m]
    }

    // Row `i`, mutably, and row `j`, for `i != j`.
    fn rows_mut(&mut self, i: usize, j: usize) -> (&mut [Limb], &[Limb]) {
        let len = self.n * self.m;
        let (oi, oj) = (self.rows[i], self.rows[j]);
        if oi < oj {
            let (lo, hi) = self.entries.split_at_mut(oj);
            (&mut lo[oi..oi + len], &hi[..len])
        } else {
            let (lo, hi) = self.entries.split_at_mut(oi);
            (&mut hi[..len], &lo[oj..oj + len])
        }
    }

    crate_test_fn! {
    // Recomputes the exact bit bound of row `i`. This is FLINT's `fmpz_lll_packed_tighten`.
    tighten(&mut self, i: usize) {
        let m = self.m;
        let mut tmp = vec![0; m];
        let bits = self
            .row(i)
            .chunks_exact(m)
            .map(|slot| twos_bits(slot, &mut tmp))
            .max()
            .unwrap_or(0);
        self.bits[i] = bits;
    }}

    // Changes the number of limbs per slot to `m2`; the values must fit. This is FLINT's
    // `_packed_resize`.
    fn resize(&mut self, m2: usize) {
        let (d, n, m) = (self.d, self.n, self.m);
        let mm = m.min(m2);
        let mut entries = vec![0; d * n * m2];
        for i in 0..d {
            let src = &self.entries[self.rows[i]..self.rows[i] + n * m];
            let dst = &mut entries[i * n * m2..(i + 1) * n * m2];
            for (s, t) in src.chunks_exact(m).zip(dst.chunks_exact_mut(m2)) {
                t[..mm].copy_from_slice(&s[..mm]);
                let ext = if is_negative(s) { Limb::MAX } else { 0 };
                t[mm..].fill(ext);
            }
        }
        self.entries = entries;
        self.m = m2;
        for (i, r) in self.rows.iter_mut().enumerate() {
            *r = i * n * m2;
        }
    }

    crate_test_fn! {
    // Widens the slots by one limb. This is FLINT's `fmpz_lll_packed_grow`.
    #[inline]
    grow(&mut self) {
        self.resize(self.m + 1);
    }}

    crate_test_fn! {
    // Narrows the slots by one limb if every row fits comfortably. This is FLINT's
    // `fmpz_lll_packed_maybe_shrink`.
    maybe_shrink(&mut self) {
        if self.m <= 1 {
            return;
        }
        let max_bits = self.bits.iter().copied().max().unwrap_or(0);
        // Hysteresis: half the initial headroom is required.
        if max_bits + 2 + const { PACKED_HEADROOM >> 1 } <= slot_max_bits(self.m - 1) {
            self.resize(self.m - 1);
        }
    }}

    crate_test_fn! {
    // Moves row `i` to position `j`, shifting the rows in between. This is FLINT's
    // `fmpz_lll_packed_move_row`.
    move_row(&mut self, i: usize, j: usize) {
        if i > j {
            self.rows[j..=i].rotate_right(1);
            self.bits[j..=i].rotate_right(1);
        } else if i < j {
            self.rows[i..=j].rotate_left(1);
            self.bits[i..=j].rotate_left(1);
        }
    }}

    // Makes sure that the slots can hold the result of an operation on rows `i` and `j` whose
    // elements are bounded by `bound` bits, where the bound was computed from the row bounds as
    // max(bits[i], bits[j] + extra_j) + 1: the bounds are first tightened, and the slots then grown
    // if still necessary. Returns the recomputed bound. This is FLINT's `_ensure`.
    fn ensure(&mut self, i: usize, j: usize, extra_j: u64, bound: u64) -> u64 {
        if bound <= slot_max_bits(self.m) {
            return bound;
        }
        self.tighten(i);
        self.tighten(j);
        let bound = self.bits[i].max(self.bits[j] + extra_j) + 1;
        while bound > slot_max_bits(self.m) {
            self.grow();
        }
        bound
    }

    crate_test_fn! {
    // Row i -= row j. This is FLINT's `fmpz_lll_packed_row_sub`.
    row_sub(&mut self, i: usize, j: usize) {
        let bound = self.bits[i].max(self.bits[j]) + 1;
        let bound = self.ensure(i, j, 0, bound);
        let m = self.m;
        let (a, b) = self.rows_mut(i, j);
        aors_slots(a, b, m, false);
        self.bits[i] = bound;
    }}

    crate_test_fn! {
    // Row i += row j. This is FLINT's `fmpz_lll_packed_row_add`.
    row_add(&mut self, i: usize, j: usize) {
        let bound = self.bits[i].max(self.bits[j]) + 1;
        let bound = self.ensure(i, j, 0, bound);
        let m = self.m;
        let (a, b) = self.rows_mut(i, j);
        aors_slots(a, b, m, true);
        self.bits[i] = bound;
    }}

    // Row i -= u row j, or, if `add`, row i += u row j, slot by slot; the caller has made sure that
    // the results fit.
    fn aors_mul_limb(&mut self, i: usize, j: usize, u: Limb, add: bool) {
        let m = self.m;
        let (a, b) = self.rows_mut(i, j);
        aors_mul_limb_slots(a, b, m, u, add);
    }

    // Row i -= x row j, where |x| has at least two limbs, so that the slots have at least two limbs
    // too.
    fn row_sub_mul_multi_limb(&mut self, i: usize, j: usize, x: &Integer) {
        let bx = x.significant_bits();
        let bound = self.bits[i].max(self.bits[j] + bx) + 1;
        let bound = self.ensure(i, j, bx, bound);
        let m = self.m;
        // x mod 2^(m W)
        let limbs = x.to_twos_complement_limbs_asc();
        let fill = if *x < 0u32 { Limb::MAX } else { 0 };
        let xl: Vec<Limb> = (0..m)
            .map(|k| limbs.get(k).copied().unwrap_or(fill))
            .collect();
        let mut t = vec![0; m];
        let (a, b) = self.rows_mut(i, j);
        for (s, y) in a.chunks_exact_mut(m).zip(b.chunks_exact(m)) {
            // The low m limbs of the product are the product mod 2^(m W).
            limbs_mul_low_same_length(&mut t, y, &xl);
            limbs_sub_same_length_in_place_left(s, &t);
        }
        self.bits[i] = bound;
    }

    crate_test_fn! {
    // Row i -= x row j. This is FLINT's `fmpz_lll_packed_row_submul_si`; with 32-bit limbs, an x
    // that does not fit in a limb is handled by the multi-limb kernel.
    row_sub_mul_i64(&mut self, i: usize, j: usize, x: i64) {
        if x == 0 {
            return;
        }
        let Some(u) = limb_from_u64(x.unsigned_abs()) else {
            self.row_sub_mul_multi_limb(i, j, &Integer::from(x));
            return;
        };
        let bx = u.significant_bits();
        let bound = self.bits[i].max(self.bits[j] + bx) + 1;
        let bound = self.ensure(i, j, bx, bound);
        self.aors_mul_limb(i, j, u, x < 0);
        self.bits[i] = bound;
    }}

    crate_test_fn! {
    // Row i -= x row j. This is FLINT's `fmpz_lll_packed_row_submul_fmpz`.
    row_sub_mul(&mut self, i: usize, j: usize, x: &Integer) {
        if *x == 0u32 {
            return;
        }
        if let Ok(x) = i64::try_from(x) {
            self.row_sub_mul_i64(i, j, x);
        } else {
            self.row_sub_mul_multi_limb(i, j, x);
        }
    }}

    crate_test_fn! {
    // Row i -= x 2^e row j. This is FLINT's `fmpz_lll_packed_row_submul_si_2exp`; with 32-bit
    // limbs, an x that does not fit in a limb is handled by the multi-limb kernel.
    row_sub_mul_i64_shl(&mut self, i: usize, j: usize, x: i64, e: u64) {
        if x == 0 {
            return;
        }
        if e == 0 {
            self.row_sub_mul_i64(i, j, x);
            return;
        }
        let Some(u) = limb_from_u64(x.unsigned_abs()) else {
            self.row_sub_mul_multi_limb(i, j, &(Integer::from(x) << e));
            return;
        };
        let bx = u.significant_bits() + e;
        let bound = self.bits[i].max(self.bits[j] + bx) + 1;
        let bound = self.ensure(i, j, bx, bound);
        let m = self.m;
        let s = usize::exact_from(e >> Limb::LOG_WIDTH);
        let r = e & Limb::WIDTH_MASK;
        let mut tmp = vec![0; m];
        let (a, b) = self.rows_mut(i, j);
        for (slot, y) in a.chunks_exact_mut(m).zip(b.chunks_exact(m)) {
            // tmp = y 2^e mod 2^(m W)
            tmp.fill(0);
            if s < m {
                if r == 0 {
                    tmp[s..].copy_from_slice(&y[..m - s]);
                } else {
                    limbs_shl_to_out(&mut tmp[s..], &y[..m - s], r);
                }
            }
            if x < 0 {
                limbs_slice_add_mul_limb_same_length_in_place_left(slot, &tmp, u);
            } else {
                limbs_sub_mul_limb_same_length_in_place_left(slot, &tmp, u);
            }
        }
        self.bits[i] = bound;
    }}

    crate_test_fn! {
    // Sets `out` to approximations of the elements of row `i` scaled by 2^-e, where e is the
    // largest exponent of the elements, and returns e; also sets the exact bit bound of the row.
    // The result is the same as that of `get_d_vec_2exp` on the unpacked row. This is FLINT's
    // `fmpz_lll_packed_get_d_vec_2exp`.
    get_d_vec_2exp(&mut self, out: &mut [f64], i: usize) -> i64 {
        let m = self.m;
        let mut tmp = vec![0; m];
        let mut max_exp = 0;
        let mut exps = Vec::with_capacity(self.n);
        let row = &self.entries[self.rows[i]..self.rows[i] + self.n * m];
        for (o, slot) in out.iter_mut().zip(row.chunks_exact(m)) {
            let size = abs_limbs(&mut tmp, slot);
            if size == 0 {
                *o = 0.0;
                exps.push(0);
            } else {
                let bits =
                    ((size as u64 - 1) << Limb::LOG_WIDTH) + tmp[size - 1].significant_bits();
                // As in `get_d_2exp`: the top 53 bits, truncated, scaled into [1/2, 1).
                #[allow(clippy::cast_precision_loss)]
                let mut x = libm::scalbn(
                    top_53(&tmp[..size], bits) as f64,
                    -i32::exact_from(bits.min(53)),
                );
                if is_negative(slot) {
                    x.neg_assign();
                }
                *o = x;
                let e = i64::exact_from(bits);
                exps.push(e);
                max_exp = max_exp.max(e);
            }
        }
        for (o, e) in out.iter_mut().zip(exps) {
            *o = libm::scalbn(*o, i32::exact_from((e - max_exp).clamp(-4000, 4000)));
        }
        self.bits[i] = u64::exact_from(max_exp);
        max_exp
    }}

    crate_test_fn! {
    // The exact scalar product of the first `len` elements of rows `i` and `j`. This is FLINT's
    // `fmpz_lll_packed_dot`, with an `i128` accumulator for one-limb slots in place of FLINT's
    // fixed-size dot product kernels, and a schoolbook kernel on the slots for wider ones in place
    // of FLINT's `fmpz` fallback.
    dot(&self, i: usize, j: usize, len: usize) -> Integer {
        let m = self.m;
        let a = &self.row(i)[..len * m];
        let b = &self.row(j)[..len * m];
        let need = self.bits[i] + self.bits[j] + (len as u64).significant_bits() + 1;
        if m == 1 && need <= 127 {
            let mut acc = 0i128;
            for (&x, &y) in a.iter().zip(b) {
                acc += i128::from(SignedLimb::wrapping_from(x))
                    * i128::from(SignedLimb::wrapping_from(y));
            }
            return Integer::from(acc);
        }
        // The accumulator, the product, and the two absolute values take 2 m + 2, 2 m, m, and m
        // limbs.
        let len = 6 * m + 2;
        if m <= PACKED_MAX_LIMBS_MPF {
            let mut scratch = [0; 6 * PACKED_MAX_LIMBS_MPF + 2];
            dot_slots(a, b, m, &mut scratch[..len])
        } else {
            dot_slots(a, b, m, &mut vec![0; len])
        }
    }}
}
