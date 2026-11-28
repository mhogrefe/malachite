// Copyright © 2026 Mikhail Hogrefe
//
// Uses code adopted from the FLINT Library.
//
//      Copyright © 2012 William Hart
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::integer::Integer;
use crate::natural::arithmetic::add::limbs_slice_add_limb_in_place;
use crate::natural::arithmetic::add_mul::limbs_slice_add_mul_limb_same_length_in_place_left;
use crate::natural::arithmetic::mul::limb::limbs_mul_limb_to_out;
use crate::natural::arithmetic::neg::limbs_neg_in_place;
use crate::natural::arithmetic::sub::limbs_sub_limb_in_place;
use crate::natural::arithmetic::sub_mul::limbs_sub_mul_limb_same_length_in_place_left;
use crate::natural::number_theory::cfrac_helpers::limbs_cmp;
use crate::natural::{Natural, WIDTH_MINUS_1};
use crate::platform::{DoubleLimb, Limb, SignedLimb};
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::{Ordering::*, max};
use core::mem::swap;
use malachite_base::num::arithmetic::traits::{
    DivMod, Parity, SubMulAssign, UnsignedAbs, WrappingSubMul,
};
use malachite_base::num::basic::integers::PrimitiveInt;
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::logic::traits::NotAssign;
use malachite_base::slices::slice_trailing_zeros;

// The bit length of a normalized ascending limb slice.
fn limbs_significant_bits(xs: &[Limb]) -> u64 {
    match xs.last() {
        None => 0,
        Some(&x) => (u64::exact_from(xs.len()) << Limb::LOG_WIDTH) - u64::from(x.leading_zeros()),
    }
}

// `xs >> bits` as a single limb, given that it fits in one.
fn limbs_shr_to_limb(xs: &[Limb], bits: u64) -> Limb {
    let i = usize::exact_from(bits >> Limb::LOG_WIDTH);
    let offset = bits & Limb::WIDTH_MASK;
    let lo = xs.get(i).copied().unwrap_or(0);
    if offset == 0 {
        lo
    } else {
        let hi = xs.get(i + 1).copied().unwrap_or(0);
        (lo >> offset) | (hi << (Limb::WIDTH - offset))
    }
}

// Sets `out` to `x * a + y * b`, where `x` and `y` are given as normalized magnitudes `xs` and `ys`
// with signs `x_neg` and `y_neg`, and returns the result's magnitude in `out` (normalized) and
// whether it is negative. This is the work of FLINT's `fmpz_mul_si` followed by `fmpz_addmul_ui`
// or `fmpz_submul_ui`, writing into a buffer that is reused from round to round.
fn limbs_signed_linear_combination(
    out: &mut Vec<Limb>,
    xs: &[Limb],
    x_neg: bool,
    a: SignedLimb,
    ys: &[Limb],
    y_neg: bool,
    b: SignedLimb,
) -> bool {
    let mut neg = x_neg != (a < 0);
    let y_neg = y_neg != (b < 0);
    let a = a.unsigned_abs();
    let b = b.unsigned_abs();
    // |a|, |b| < 2^(W - 1), so |x * a + y * b| fits in one more limb than the longer input.
    let n = max(xs.len(), ys.len()) + 1;
    out.clear();
    out.resize(n, 0);
    let xs_len = xs.len();
    out[xs_len] = limbs_mul_limb_to_out::<DoubleLimb, Limb>(&mut out[..xs_len], xs, a);
    let ys_len = ys.len();
    let (out_lo, out_hi) = out.split_at_mut(ys_len);
    if y_neg == neg {
        let carry = limbs_slice_add_mul_limb_same_length_in_place_left(out_lo, ys, b);
        assert!(!limbs_slice_add_limb_in_place(out_hi, carry));
    } else {
        let borrow = limbs_sub_mul_limb_same_length_in_place_left(out_lo, ys, b);
        if limbs_sub_limb_in_place(out_hi, borrow) {
            limbs_neg_in_place(out);
            neg.not_assign();
        }
    }
    out.truncate(n - slice_trailing_zeros(out));
    neg && !out.is_empty()
}

fn integer_from_limbs(neg: bool, xs: &[Limb]) -> Integer {
    Integer::from_sign_and_abs(!neg, Natural::from_limbs_asc(xs))
}

// Lehmer extended GCD with early termination: `r1` and `r2` are successive Euclidean remainders,
// and the algorithm runs the remainder sequence until `r1` is at most `l` (or zero), returning
// `(co2, co1, r2, r1)`, the last two cofactors and remainders. The cofactors satisfy `co2 * r1 -
// co1 * r2 == ±r2_orig`, and the GCD of the remainders is preserved. Each round approximates the
// remainders by their top word and runs a word-level extended Euclidean loop with the classic
// alternating termination test, falling back to a single big Euclidean step when no word step is
// possible.
//
// This is fmpz_xgcd_partial from fmpz/xgcd_partial.c, FLINT 3.6.0, with the in-place arguments as
// owned inputs and returned outputs. The remainders and cofactors are kept as limb vectors (with a
// sign for the cofactors) across rounds, and each round's 2-by-2 matrix is applied with
// multiply-by-limb and fused multiply-add-by-limb passes into a second set of buffers, so that a
// round allocates nothing once the buffers have grown. The remainders are nonnegative, which
// FLINT's sign fixups maintain anyway, so its final renormalization of a negative `r2` is
// unreachable and omitted. The word-level candidate updates are computed with wrapping arithmetic
// before the termination test, exactly reproducing the binary behavior of FLINT's signed words.
pub fn extended_gcd_partial(
    r2: Natural,
    r1: Natural,
    l: &Natural,
) -> (Integer, Integer, Natural, Natural) {
    let l = l.to_limbs_asc();
    let mut r2 = r2.into_limbs_asc();
    let mut r1 = r1.into_limbs_asc();
    // co2 = 0, co1 = -1
    let mut co2: Vec<Limb> = Vec::new();
    let mut co2_neg = false;
    let mut co1: Vec<Limb> = vec![1];
    let mut co1_neg = true;
    let mut new_r2 = Vec::new();
    let mut new_r1 = Vec::new();
    let mut new_co2 = Vec::new();
    let mut new_co1 = Vec::new();
    while !r1.is_empty() && limbs_cmp(&r1, &l) == Greater {
        // Shift so that the larger remainder occupies at most a full word less one bit.
        let bits = max(limbs_significant_bits(&r2), limbs_significant_bits(&r1))
            .saturating_sub(WIDTH_MINUS_1);
        let mut rr2 = SignedLimb::exact_from(limbs_shr_to_limb(&r2, bits));
        let mut rr1 = SignedLimb::exact_from(limbs_shr_to_limb(&r1, bits));
        // l < r1 here, so the shifted bound fits as well.
        let bb = SignedLimb::exact_from(limbs_shr_to_limb(&l, bits));
        let mut aa2: SignedLimb = 0;
        let mut aa1: SignedLimb = 1;
        let mut bb2: SignedLimb = 1;
        let mut bb1: SignedLimb = 0;
        let mut i = 0u64;
        while rr1 != 0 && rr1 > bb {
            let qq = rr2 / rr1;
            let t1 = rr2.wrapping_sub_mul(qq, rr1);
            let t2 = aa2.wrapping_sub_mul(qq, aa1);
            let t3 = bb2.wrapping_sub_mul(qq, bb1);
            let stop = if i.odd() {
                t1 < t3.wrapping_neg() || rr1.wrapping_sub(t1) < t2.wrapping_sub(aa1)
            } else {
                t1 < t2.wrapping_neg() || rr1.wrapping_sub(t1) < t3.wrapping_sub(bb1)
            };
            if stop {
                break;
            }
            rr2 = rr1;
            rr1 = t1;
            aa2 = aa1;
            aa1 = t2;
            bb2 = bb1;
            bb1 = t3;
            i += 1;
        }
        if i == 0 {
            // No word step was possible; take a single big Euclidean step.
            let (q, r) = Natural::from_owned_limbs_asc(r2).div_mod(Natural::from_limbs_asc(&r1));
            r2 = r1;
            r1 = r.into_limbs_asc();
            let mut c2 = integer_from_limbs(co2_neg, &co2);
            c2.sub_mul_assign(integer_from_limbs(co1_neg, &co1), Integer::from(q));
            co2_neg = co1_neg;
            swap(&mut co2, &mut co1);
            co1_neg = c2 < 0u32;
            co1 = c2.unsigned_abs().into_limbs_asc();
        } else {
            // Apply the accumulated 2-by-2 word matrix to the remainders and cofactors, moving any
            // temporary negative signs from the remainders onto the cofactors. The coverage sweep
            // never observed either sign fixup firing, over thirty thousand rounds including
            // adversarial near-multiple pairs, consistent with the termination test being
            // Jebelean's exactness criterion, which keeps the true remainders nonnegative; the
            // fixups are retained for fidelity with FLINT, which has them.
            let r2_neg =
                limbs_signed_linear_combination(&mut new_r2, &r2, false, bb2, &r1, false, aa2);
            let r1_neg =
                limbs_signed_linear_combination(&mut new_r1, &r1, false, aa1, &r2, false, bb1);
            let c2_neg = limbs_signed_linear_combination(
                &mut new_co2,
                &co2,
                co2_neg,
                bb2,
                &co1,
                co1_neg,
                aa2,
            );
            let c1_neg = limbs_signed_linear_combination(
                &mut new_co1,
                &co1,
                co1_neg,
                aa1,
                &co2,
                co2_neg,
                bb1,
            );
            swap(&mut r2, &mut new_r2);
            swap(&mut r1, &mut new_r1);
            swap(&mut co2, &mut new_co2);
            swap(&mut co1, &mut new_co1);
            co1_neg = (c1_neg != r1_neg) && !co1.is_empty();
            co2_neg = (c2_neg != r2_neg) && !co2.is_empty();
        }
    }
    (
        integer_from_limbs(co2_neg, &co2),
        integer_from_limbs(co1_neg, &co1),
        Natural::from_owned_limbs_asc(r2),
        Natural::from_owned_limbs_asc(r1),
    )
}
