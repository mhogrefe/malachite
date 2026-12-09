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
use core::mem::{swap, take};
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
// whether it is negative. This is the work of FLINT's `fmpz_mul_si` followed by `fmpz_addmul_ui` or
// `fmpz_submul_ui`, writing into a buffer that is reused from round to round.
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

// One full Euclidean step on the remainders `(r2, r1)` and the signed cofactors `(co2, co1)`: `(r2,
// r1) <- (r1, r2 mod r1)` and `(co2, co1) <- (co1, co2 - q * co1)`, where `q = r2 / r1`. `r1` must
// be nonzero.
fn limbs_euclidean_step(
    r2: &mut Vec<Limb>,
    r1: &mut Vec<Limb>,
    co2: &mut Vec<Limb>,
    co2_neg: &mut bool,
    co1: &mut Vec<Limb>,
    co1_neg: &mut bool,
) {
    let (q, r) = Natural::from_owned_limbs_asc(take(r2)).div_mod(Natural::from_limbs_asc(r1));
    *r2 = take(r1);
    *r1 = r.into_limbs_asc();
    let mut c2 = integer_from_limbs(*co2_neg, co2);
    c2.sub_mul_assign(integer_from_limbs(*co1_neg, co1), Integer::from(q));
    *co2_neg = *co1_neg;
    swap(co2, co1);
    *co1_neg = c2 < 0u32;
    *co1 = c2.unsigned_abs().into_limbs_asc();
}

/// Runs the extended Euclidean algorithm on two successive remainders until the second is at most a
/// bound, returning the last two remainders and their cofactors.
///
/// The inputs define a sequence of states $(s_k, t_k, a_k, b_k)$: $(s_0, t_0, a_0, b_0) = (0, -1,
/// r_2, r_1)$, and while $b_k \neq 0$,
/// $$
/// (s_{k+1}, t_{k+1}, a_{k+1}, b_{k+1}) = (t_k, s_k - q_k t_k, b_k, a_k - q_k b_k),
/// $$
/// where $q_k = \lfloor a_k / b_k \rfloor$. So $a_k$ and $b_k$ are successive remainders of the
/// Euclidean algorithm, and every state satisfies $s_k b_k - t_k a_k = \pm r_2$ and $\gcd(a_k, b_k)
/// = \gcd(r_2, r_1)$. The function returns $(s_K, t_K, a_K, b_K)$, as `(co2, co1, r2, r1)`, where
/// $K$ is the least $k$ with $b_k = 0$ or $b_k \leq l$. So if $r_1 = 0$ or $r_1 \leq l$, the result
/// is $(0, -1, r_2, r_1)$, and otherwise the returned `r2` is greater than $l$ and the returned
/// `r1` is not.
///
/// # Worst-case complexity
/// $T(n) = O(n^2)$
///
/// $M(n) = O(n)$
///
/// where $T$ is time, $M$ is additional memory, and $n$ is `max(r2.significant_bits(),
/// r1.significant_bits())`.
///
///
/// This is `fmpz_xgcd_partial` from `fmpz/xgcd_partial.c`, FLINT 3.6.0, with one difference:
/// FLINT's function sometimes returns the state one step past $K$, and this one never does. Each
/// round approximates the remainders by their top word and runs a word-level extended Euclidean
/// loop with Jebelean's termination test, falling back to a single full Euclidean step when no word
/// step is possible. The loop compares approximations of the remainders with an approximation of
/// $l$, so a round can go past $K$; when the round's new `r2` is already at most $l$, this function
/// discards the round and finishes with full Euclidean steps, where FLINT keeps the round. That
/// makes the result independent of the word size. The in-place arguments of FLINT's function are
/// owned inputs and returned outputs here. The remainders and cofactors are kept as limb vectors
/// (with a sign for the cofactors) across rounds, and each round's 2-by-2 matrix is applied with
/// multiply-by-limb and fused multiply-add-by-limb passes into a second set of buffers, so that a
/// round allocates nothing once the buffers have grown. The remainders are nonnegative, which
/// FLINT's sign fixups maintain anyway, so its final renormalization of a negative `r2` is
/// unreachable and omitted. The word-level candidate updates are computed with wrapping arithmetic
/// before the termination test, exactly reproducing the binary behavior of FLINT's signed words.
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
            limbs_euclidean_step(
                &mut r2,
                &mut r1,
                &mut co2,
                &mut co2_neg,
                &mut co1,
                &mut co1_neg,
            );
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
            if limbs_cmp(&new_r2, &l) != Greater {
                // The round's last step went past the first remainder at most `l`: the new `r2`,
                // the remainder before the last one computed, is already at most `l`. The
                // word-level test compares approximations of the remainders with an approximation
                // of `l`, so this can happen, and FLINT's function returns this later state.
                // Discard the round and finish with exact Euclidean steps, so that the result is
                // the first state whose `r1` is at most `l`.
                while !r1.is_empty() && limbs_cmp(&r1, &l) == Greater {
                    limbs_euclidean_step(
                        &mut r2,
                        &mut r1,
                        &mut co2,
                        &mut co2_neg,
                        &mut co1,
                        &mut co1_neg,
                    );
                }
                break;
            }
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
