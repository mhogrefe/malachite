// Copyright © 2026 Mikhail Hogrefe
//
// Some optimizations contributed by florian1345.
//
// Uses code adopted from the GNU MP Library.
//
//      Copyright © 1992-1994, 1996, 2000, 2001, 2002, 2004, 2005, 2012, 2016 Free Software
//      Foundation, Inc.
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::natural::InnerNatural::{Large, Small};
use crate::natural::Natural;
use crate::natural::arithmetic::add::{
    limbs_add_greater, limbs_slice_add_greater_in_place_left, limbs_slice_add_limb_in_place,
};
use crate::natural::arithmetic::mul::limb::{limbs_mul_limb_to_out, limbs_slice_mul_limb_in_place};
use crate::natural::arithmetic::mul::{limbs_mul_to_out, limbs_mul_to_out_scratch_len};
use crate::platform::{DoubleLimb, Limb, MUL_TOOM22_THRESHOLD};
use alloc::vec::Vec;
use core::cmp::max;
use malachite_base::num::arithmetic::traits::{
    AddMul, AddMulAssign, OverflowingAddAssign, XMulYToZZ,
};
use malachite_base::num::basic::integers::PrimitiveInt;
use malachite_base::num::basic::traits::{One, Zero};
use malachite_base::num::conversion::traits::{SplitInHalf, WrappingFrom};

// Given the limbs of two `Natural`s x and y, and a limb `z`, returns the limbs of x + y * z. `xs`
// and `ys` should be nonempty and have no trailing zeros, and `z` should be nonzero. The result
// will have no trailing zeros.
//
// # Worst-case complexity
// $T(n) = O(n)$
//
// $M(n) = O(n)$
//
// where $T$ is time, $M$ is additional memory, and $n$ is `max(xs.len(), ys.len())`.
//
// This is equivalent to `mpz_aorsmul_1` from `mpz/aorsmul_i.c`, GMP 6.2.1, where `w` and `x` are
// positive, `sub` is positive, and `w` is returned instead of overwriting the first input.
private_test_fn! {limbs_add_mul_limb(xs: &[Limb], ys: &[Limb], limb: Limb) -> Vec<Limb> {
    let mut out;
    if xs.len() >= ys.len() {
        out = xs.to_vec();
        limbs_vec_add_mul_limb_greater_in_place_left(&mut out, ys, limb);
    } else {
        out = ys.to_vec();
        limbs_vec_add_mul_limb_smaller_in_place_right(xs, &mut out, limb);
    }
    out
}}

// Given the equal-length limbs of two `Natural`s x and y, and a limb `z`, computes x + y * z. The
// lowest `xs.len()` limbs of the result are written to `xs`, and the highest limb of y * z, plus
// the carry-out from the addition, is returned.
//
// # Worst-case complexity
// $T(n) = O(n)$
//
// $M(n) = O(1)$
//
// where $T$ is time, $M$ is additional memory, and $n$ is `xs.len()`.
//
// # Panics
// Panics if `xs` and `ys` have different lengths.
//
// This is equivalent to `mpn_addmul_1` from `mpn/generic/addmul_1.c`, GMP 6.2.1.
#[doc(hidden)]
pub fn limbs_slice_add_mul_limb_same_length_in_place_left(
    xs: &mut [Limb],
    ys: &[Limb],
    z: Limb,
) -> Limb {
    assert_eq!(xs.len(), ys.len());
    // Four limbs at a time, with two carry chains, as in GMP's `mpn/arm64/applem1/aorsmul_1.asm`:
    // the first chain adds the low halves of the products, shifted up by one limb with the high
    // halves in between, to x, and the second adds the carry-in and the rest. Each chain's
    // carry-out goes into the top high half, which cannot overflow, since x + y * z + carry <
    // B^2. Measured at 0.6 to 0.8 times the cost of one comparison-carry limb at a time on Apple
    // Silicon, from 3 limbs on.
    let mut carry = 0;
    let (x_chunks, xs_tail) = xs.as_chunks_mut::<4>();
    let (y_chunks, ys_tail) = ys.as_chunks::<4>();
    for (x, y) in x_chunks.iter_mut().zip(y_chunks) {
        let (hi_0, lo_0) = Limb::x_mul_y_to_zz(y[0], z);
        let (hi_1, lo_1) = Limb::x_mul_y_to_zz(y[1], z);
        let (hi_2, lo_2) = Limb::x_mul_y_to_zz(y[2], z);
        let (hi_3, lo_3) = Limb::x_mul_y_to_zz(y[3], z);
        let (x_0, c) = x[0].overflowing_add(lo_0);
        let (x_1, c) = x[1].carrying_add(hi_0, c);
        let (x_2, c) = x[2].carrying_add(hi_1, c);
        let (x_3, c) = x[3].carrying_add(hi_2, c);
        let hi_3 = hi_3 + Limb::from(c);
        let (sum_0, c) = x_0.overflowing_add(carry);
        let (sum_1, c) = x_1.carrying_add(lo_1, c);
        let (sum_2, c) = x_2.carrying_add(lo_2, c);
        let (sum_3, c) = x_3.carrying_add(lo_3, c);
        carry = hi_3 + Limb::from(c);
        x[0] = sum_0;
        x[1] = sum_1;
        x[2] = sum_2;
        x[3] = sum_3;
    }
    for (x, &y) in xs_tail.iter_mut().zip(ys_tail) {
        let (product_hi, product_lo) = Limb::x_mul_y_to_zz(y, z);
        let (partial_sum, c_0) = x.overflowing_add(product_lo);
        let (sum, c_1) = partial_sum.overflowing_add(carry);
        *x = sum;
        carry = product_hi + Limb::from(c_0) + Limb::from(c_1);
    }
    carry
}

pub(crate) fn limbs_slice_add_mul_two_limbs_matching_length_in_place_left(
    xs: &mut [Limb],
    ys: &[Limb],
    zs: [Limb; 2],
) -> Limb {
    let len = ys.len();
    assert_eq!(xs.len(), len + 1);
    // Double-width accumulation: both partial sums fit exactly (x + carry + y * z <= 2^(2W) - 1),
    // so no carry is lost. Measured 3-13% faster than the comparison-carry shape on Apple Silicon,
    // growing with the length; the single-limb addmul/submul loops measured the opposite, so only
    // this kernel uses the double-width shape.
    let mut carry_lo: Limb = 0;
    let mut carry_hi: Limb = 0;
    let z_0 = DoubleLimb::from(zs[0]);
    let z_1 = DoubleLimb::from(zs[1]);
    for (x, &y) in xs[..len].iter_mut().zip(ys.iter()) {
        let y = DoubleLimb::from(y);
        let t = DoubleLimb::from(*x) + DoubleLimb::from(carry_lo) + y * z_0;
        let (t_hi, t_lo) = t.split_in_half();
        *x = t_lo;
        let t_2 = DoubleLimb::from(t_hi) + DoubleLimb::from(carry_hi) + y * z_1;
        (carry_hi, carry_lo) = t_2.split_in_half();
    }
    xs[len] = carry_lo;
    carry_hi
}

// Given the limbs of two `Natural`s x and y, and a limb `z`, computes x + y * z. The lowest limbs
// of the result are written to `ys` and the highest limb is returned. `xs` must have the same
// length as `ys`.
//
// # Worst-case complexity
// $T(n) = O(n)$
//
// $M(n) = O(1)$
//
// where $T$ is time, $M$ is additional memory, and $n$ is `xs.len()`.
//
// # Panics
// Panics if `xs` and `ys` have different lengths.
//
// This is equivalent to `mpz_aorsmul_1` from `mpz/aorsmul_i.c`, GMP 6.2.1, where `w` and `x` are
// positive and have the same lengths, `sub` is positive, the lowest limbs of the result are written
// to the second input rather than the first, and the highest limb is returned.
private_test_fn! {limbs_slice_add_mul_limb_same_length_in_place_right(
    xs: &[Limb],
    ys: &mut [Limb],
    z: Limb,
) -> Limb {
    let xs_len = xs.len();
    assert_eq!(ys.len(), xs_len);
    let mut carry = 0;
    let dz = DoubleLimb::from(z);
    for (&x, y) in xs.iter().zip(ys.iter_mut()) {
        let out = DoubleLimb::from(x) + DoubleLimb::from(*y) * dz + carry;
        *y = out.lower_half();
        carry = out >> Limb::WIDTH;
    }
    Limb::wrapping_from(carry)
}}

// Given the limbs of two `Natural`s a and b, and a limb c, writes the limbs of a + b * c to the
// first (left) input, corresponding to the limbs of a. `xs` and `ys` should be nonempty and have no
// trailing zeros, and `z` should be nonzero. The result will have no trailing zeros.
//
// # Worst-case complexity
// $T(n) = O(n)$
//
// $M(m) = O(m)$
//
// where $T$ is time, $M$ is additional memory, $n$ is `max(xs.len(), ys.len())` and $m$ is `max(1,
// ys.len() - xs.len())`.
//
// This is equivalent to `mpz_aorsmul_1` from `mpz/aorsmul_i.c`, GMP 6.2.1, where `w` and `x` are
// positive and sub is positive.
private_test_fn! {limbs_vec_add_mul_limb_in_place_left(xs: &mut Vec<Limb>, ys: &[Limb], z: Limb) {
    let xs_len = xs.len();
    if xs_len >= ys.len() {
        limbs_vec_add_mul_limb_greater_in_place_left(xs, ys, z);
    } else {
        xs.resize(ys.len(), 0);
        let (xs_lo, xs_hi) = xs.split_at_mut(xs_len);
        let (ys_lo, ys_hi) = ys.split_at(xs_len);
        let mut carry = limbs_mul_limb_to_out::<DoubleLimb, Limb>(xs_hi, ys_hi, z);
        let inner_carry = limbs_slice_add_mul_limb_same_length_in_place_left(xs_lo, ys_lo, z);
        if inner_carry != 0 && limbs_slice_add_limb_in_place(xs_hi, inner_carry) {
            carry += 1;
        }
        if carry != 0 {
            xs.push(carry);
        }
    }
}}

// ys.len() > 0, xs.len() >= ys.len(), z != 0
fn limbs_vec_add_mul_limb_greater_in_place_left(xs: &mut Vec<Limb>, ys: &[Limb], z: Limb) {
    let ys_len = ys.len();
    let carry = limbs_slice_add_mul_limb_same_length_in_place_left(&mut xs[..ys_len], ys, z);
    if carry != 0 {
        if xs.len() == ys_len {
            xs.push(carry);
        } else if limbs_slice_add_limb_in_place(&mut xs[ys_len..], carry) {
            xs.push(1);
        }
    }
}

// Given the limbs of two `Natural`s x and y, and a limb `z`, writes the limbs of x + y * z to the
// second (right) input, corresponding to the limbs of y. `xs` and `ys` should be nonempty and have
// no trailing zeros, and `z` should be nonzero. The result will have no trailing zeros.
//
// # Worst-case complexity
// $T(n) = O(n)$
//
// $M(m) = O(m)$
//
// where $T$ is time, $M$ is additional memory, $n$ is `max(xs.len(), ys.len())` and $m$ is `max(1,
// ys.len() - xs.len())`.
//
// This is equivalent to `mpz_aorsmul_1` from `mpz/aorsmul_i.c`, GMP 6.2.1, where `w` and `x` are
// positive, `sub` is positive, and the result is written to the second input rather than the first.
private_test_fn! {limbs_vec_add_mul_limb_in_place_right(xs: &[Limb], ys: &mut Vec<Limb>, z: Limb) {
    let ys_len = ys.len();
    if xs.len() >= ys_len {
        let carry = limbs_slice_add_mul_limb_same_length_in_place_right(&xs[..ys_len], ys, z);
        ys.extend_from_slice(&xs[ys_len..]);
        if carry != 0 {
            if xs.len() == ys_len {
                ys.push(carry);
            } else if limbs_slice_add_limb_in_place(&mut ys[ys_len..], carry) {
                ys.push(1);
            }
        }
    } else {
        limbs_vec_add_mul_limb_smaller_in_place_right(xs, ys, z);
    }
}}

// xs.len() > 0, xs.len() < ys.len(), z != 0
fn limbs_vec_add_mul_limb_smaller_in_place_right(xs: &[Limb], ys: &mut Vec<Limb>, z: Limb) {
    let (ys_lo, ys_hi) = ys.split_at_mut(xs.len());
    let mut carry = limbs_slice_mul_limb_in_place(ys_hi, z);
    let inner_carry = limbs_slice_add_mul_limb_same_length_in_place_right(xs, ys_lo, z);
    if inner_carry != 0 && limbs_slice_add_limb_in_place(ys_hi, inner_carry) {
        carry += 1;
    }
    if carry != 0 {
        ys.push(carry);
    }
}

// Given the limbs of two `Natural`s x and y, and a limb `z`, writes the limbs of x + y * z to
// whichever input is longer. If the result is written to the first input, `false` is returned; if
// to the second, `true` is returned. `xs` and `ys` should be nonempty and have no trailing zeros,
// and `z` should be nonzero. The result will have no trailing zeros.
//
// # Worst-case complexity
// $T(n) = O(n)$
//
// $M(n) = O(1)$
//
// where $T$ is time, $M$ is additional memory, and $n$ is `max(xs.len(), ys.len())`.
//
// This is equivalent to `mpz_aorsmul_1` from `mpz/aorsmul_i.c`, GMP 6.2.1, where `w` and `x` are
// positive, `sub` is positive, and the result is written to the longer input.
private_test_fn! {limbs_vec_add_mul_limb_in_place_either(
    xs: &mut Vec<Limb>,
    ys: &mut Vec<Limb>,
    z: Limb,
) -> bool {
    if xs.len() >= ys.len() {
        limbs_vec_add_mul_limb_greater_in_place_left(xs, ys, z);
        false
    } else {
        limbs_vec_add_mul_limb_smaller_in_place_right(xs, ys, z);
        true
    }
}}

// Given the limbs `xs`, `ys` and `zs` of three `Natural`s x, y, and z, returns the limbs of x + y
// * z. `xs` should be nonempty and `ys` and `zs` should have length at least 2. None of the slices
// should have any trailing zeros. The result will have no trailing zeros.
//
// # Worst-case complexity
// $T(n, m) = O(m + n \log n \log\log n)$
//
// $M(n, m) = O(m + n \log n)$
//
// where $T$ is time, $M$ is additional memory, $n$ is `max(ys.len(), zs.len())`, and $m$ is
// `xs.len()`.
//
// # Panics
// Panics if `ys` or `zs` are empty.
//
// This is equivalent to `mpz_aorsmul` from `mpz/aorsmul.c`, GMP 6.2.1, where `w`, `x`, and `y` are
// positive, `sub` is positive, and `w` is returned instead of overwriting the first input.
private_test_fn! {
// The multiplication scratch stays a separate allocation: the product buffer becomes the returned
// value, and a merged parent would either retain the scratch capacity or pay a shrinking copy.
#[cfg_attr(dylint_lib = "malachite_lints", allow(adjacent_vec_allocations))]
limbs_add_mul(xs: &[Limb], ys: &[Limb], zs: &[Limb]) -> Vec<Limb> {
    assert!(!ys.is_empty());
    assert!(!zs.is_empty());
    let (long, short) = if ys.len() >= zs.len() { (ys, zs) } else { (zs, ys) };
    if short.len() < MUL_TOOM22_THRESHOLD {
        // The one extra slot means neither the resize inside the basecase nor a final carry push
        // can reallocate.
        let mut out = Vec::with_capacity(max(xs.len(), long.len() + short.len()) + 1);
        out.extend_from_slice(xs);
        limbs_add_mul_basecase_in_place_left(&mut out, long, short);
        out
    } else {
        let xs_len = xs.len();
        let mut out_len = long.len() + short.len();
        // The scratch is a separate allocation so that the product, which may become the returned
        // value, carries no scratch-sized slack; unlike a shared allocation, nothing has to be
        // shrunk (and therefore copied) afterward.
        let mut out = vec![0; out_len];
        let mut mul_scratch = vec![0; limbs_mul_to_out_scratch_len(long.len(), short.len())];
        if limbs_mul_to_out(&mut out, long, short, &mut mul_scratch) == 0 {
            out_len -= 1;
            out.pop();
        }
        drop(mul_scratch);
        assert_ne!(*out.last().unwrap(), 0);
        if xs_len >= out_len {
            limbs_add_greater(xs, &out)
        } else {
            if limbs_slice_add_greater_in_place_left(&mut out, xs) {
                out.push(1);
            }
            out
        }
    }
}}

// Accumulates y * z directly into `xs`, one addmul row per limb of the shorter input, with no
// product temporary. `ys` must be at least as long as `zs`, and `zs` must be nonempty; no slice may
// have trailing zeros. The result has no trailing zeros.
//
// # Worst-case complexity
// $T(n, m) = O(nm)$
//
// $M(n) = O(n)$
//
// where $T$ is time, $M$ is additional memory, $n$ is `ys.len()`, and $m$ is `zs.len()`.
fn limbs_add_mul_basecase_in_place_left(xs: &mut Vec<Limb>, ys: &[Limb], zs: &[Limb]) {
    let ys_len = ys.len();
    let zs_len = zs.len();
    let out_len = ys_len + zs_len;
    if xs.len() < out_len {
        xs.resize(out_len, 0);
    }
    let mut i = 0;
    while i + 1 < zs_len {
        let z_pair = [zs[i], zs[i + 1]];
        if z_pair != [0, 0] {
            let end = i + ys_len + 2;
            if limbs_slice_add_mul_two_limbs_in_place_left(&mut xs[i..end], ys, z_pair)
                && limbs_slice_add_limb_in_place(&mut xs[end..], 1)
            {
                xs.push(1);
            }
        }
        i += 2;
    }
    if i < zs_len && zs[i] != 0 {
        let end = i + ys_len;
        let carry = limbs_slice_add_mul_limb_same_length_in_place_left(&mut xs[i..end], ys, zs[i]);
        if carry != 0 && limbs_slice_add_limb_in_place(&mut xs[end..], carry) {
            xs.push(1);
        }
    }
    // Only the top limb can be zero: the result is at least y * z, which has at least out_len - 1
    // significant limbs.
    if *xs.last().unwrap() == 0 {
        xs.pop();
    }
}

// Adds x + y * (z[0] + z[1] * B) into `xs`, where B is 2^W: the two's-limb analogue of an addmul
// row that accumulates into all of `xs`, including its top two limbs, rather than overwriting them.
// `xs` must be exactly two limbs longer than `ys`. Returns whether a carry escaped the window; the
// escape is at most one, since the window's value and the addend are each less than B^(len + 2).
fn limbs_slice_add_mul_two_limbs_in_place_left(
    xs: &mut [Limb],
    ys: &[Limb],
    zs: [Limb; 2],
) -> bool {
    let len = ys.len();
    assert_eq!(xs.len(), len + 2);
    let mut carry_lo: Limb = 0;
    let mut carry_hi: Limb = 0;
    let z_0 = DoubleLimb::from(zs[0]);
    let z_1 = DoubleLimb::from(zs[1]);
    for (x, &y) in xs[..len].iter_mut().zip(ys.iter()) {
        let y = DoubleLimb::from(y);
        let t = DoubleLimb::from(*x) + DoubleLimb::from(carry_lo) + y * z_0;
        let (t_hi, t_lo) = t.split_in_half();
        *x = t_lo;
        let t_2 = DoubleLimb::from(t_hi) + DoubleLimb::from(carry_hi) + y * z_1;
        (carry_hi, carry_lo) = t_2.split_in_half();
    }
    let (sum, carry_1) = xs[len].overflowing_add(carry_lo);
    xs[len] = sum;
    let carry_2 = carry_hi.overflowing_add_assign(Limb::from(carry_1));
    let (sum, carry_3) = xs[len + 1].overflowing_add(carry_hi);
    xs[len + 1] = sum;
    carry_2 || carry_3
}

// Given the limbs `xs`, `ys` and `zs` of three `Natural`s x, y, and z, computes x + y * z. The
// limbs of the result are written to `xs`. `xs` should be nonempty and `ys` and `zs` should have
// length at least 2. None of the slices should have any trailing zeros. The result will have no
// trailing zeros.
//
// # Worst-case complexity
// $T(n, m) = O(m + n \log n \log\log n)$
//
// $M(n) = O(n \log n)$
//
// where $T$ is time, $M$ is additional memory, $n$ is `max(ys.len(), zs.len())`, and $m$ is
// `xs.len()`.
//
// # Panics
// Panics if `ys` or `zs` are empty.
//
// This is equivalent to `mpz_aorsmul` from `mpz/aorsmul.c`, GMP 6.2.1, where `w`, `x`, and `y` are
// positive and `sub` is positive.
private_test_fn! {
// The multiplication scratch stays a separate allocation: the product buffer becomes the new xs,
// and a merged parent would either retain the scratch capacity or pay a shrinking copy.
#[cfg_attr(dylint_lib = "malachite_lints", allow(adjacent_vec_allocations))]
limbs_add_mul_in_place_left(xs: &mut Vec<Limb>, ys: &[Limb], zs: &[Limb]) {
    assert!(!ys.is_empty());
    assert!(!zs.is_empty());
    let (long, short) = if ys.len() >= zs.len() { (ys, zs) } else { (zs, ys) };
    let out_len = long.len() + short.len();
    if short.len() < MUL_TOOM22_THRESHOLD && (xs.len() >= out_len || xs.capacity() > out_len) {
        // Accumulating rows directly into xs beats a product temporary, but only when xs does not
        // have to reallocate to make room.
        limbs_add_mul_basecase_in_place_left(xs, long, short);
    } else if xs.len() >= out_len {
        // The product is a temporary that is dropped whole, scratch tail and all; nothing is shrunk
        // or swapped, so xs keeps its capacity across repeated calls.
        let mut product_len = out_len;
        let mut product =
            vec![0; product_len + limbs_mul_to_out_scratch_len(long.len(), short.len())];
        let (product_slice, mul_scratch) = product.split_at_mut(product_len);
        if limbs_mul_to_out(product_slice, long, short, mul_scratch) == 0 {
            product_len -= 1;
        }
        let product = &product[..product_len];
        assert_ne!(*product.last().unwrap(), 0);
        if limbs_slice_add_greater_in_place_left(xs, product) {
            xs.push(1);
        }
    } else {
        // xs is shorter than the product, so the product's buffer becomes the result; the scratch
        // is a separate allocation so that the result carries no scratch-sized slack.
        let mut out = vec![0; out_len];
        let mut mul_scratch = vec![0; limbs_mul_to_out_scratch_len(long.len(), short.len())];
        if limbs_mul_to_out(&mut out, long, short, &mut mul_scratch) == 0 {
            out.pop();
        }
        drop(mul_scratch);
        assert_ne!(*out.last().unwrap(), 0);
        if limbs_slice_add_greater_in_place_left(&mut out, xs) {
            out.push(1);
        }
        *xs = out;
    }
}}

impl Natural {
    fn add_mul_limb_ref_ref(&self, y: &Self, z: Limb) -> Self {
        match (self, y, z) {
            (x, _, 0) | (x, &Self::ZERO, _) => x.clone(),
            (x, y, 1) => x + y,
            (x, &Self::ONE, z) => x + Self::from(z),
            (Self(Large(xs)), Self(Large(ys)), z) => Self(Large(limbs_add_mul_limb(xs, ys, z))),
            (x, y, z) => x + y * Self::from(z),
        }
    }

    fn add_mul_assign_limb(&mut self, mut y: Self, z: Limb) {
        match (&mut *self, &mut y, z) {
            (_, _, 0) | (_, &mut Self::ZERO, _) => {}
            (x, _, 1) => *x += y,
            (x, &mut Self::ONE, z) => *x += Self::from(z),
            (Self(Large(xs)), Self(Large(ys)), z) => {
                if limbs_vec_add_mul_limb_in_place_either(xs, ys, z) {
                    *self = y;
                }
            }
            (x, _, z) => *x += y * Self::from(z),
        }
    }

    fn add_mul_assign_limb_ref(&mut self, y: &Self, z: Limb) {
        match (&mut *self, y, z) {
            (_, _, 0) | (_, &Self::ZERO, _) => {}
            (x, y, 1) => *x += y,
            (x, &Self::ONE, z) => *x += Self::from(z),
            (Self(Large(xs)), Self(Large(ys)), z) => {
                limbs_vec_add_mul_limb_in_place_left(xs, ys, z);
            }
            (x, y, z) => *x += y * Self::from(z),
        }
    }
}

impl AddMul<Self, Self> for Natural {
    type Output = Self;

    /// Adds a [`Natural`] and the product of two other [`Natural`]s, taking all three by value.
    ///
    /// $f(x, y, z) = x + yz$.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m + n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(y.significant_bits(),
    /// z.significant_bits())`, and $m$ is `self.significant_bits()`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::{AddMul, Pow};
    /// use malachite_nz::natural::Natural;
    ///
    /// assert_eq!(
    ///     Natural::from(10u32).add_mul(Natural::from(3u32), Natural::from(4u32)),
    ///     22
    /// );
    /// assert_eq!(
    ///     Natural::from(10u32)
    ///         .pow(12)
    ///         .add_mul(Natural::from(0x10000u32), Natural::from(10u32).pow(12)),
    ///     65537000000000000u64
    /// );
    /// ```
    #[inline]
    fn add_mul(mut self, y: Self, z: Self) -> Self {
        self.add_mul_assign(y, z);
        self
    }
}

impl<'a> AddMul<Self, &'a Self> for Natural {
    type Output = Self;

    /// Adds a [`Natural`] and the product of two other [`Natural`]s, taking the first two by value
    /// and the third by reference.
    ///
    /// $f(x, y, z) = x + yz$.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m + n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(y.significant_bits(),
    /// z.significant_bits())`, and $m$ is `self.significant_bits()`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::{AddMul, Pow};
    /// use malachite_nz::natural::Natural;
    ///
    /// assert_eq!(
    ///     Natural::from(10u32).add_mul(Natural::from(3u32), &Natural::from(4u32)),
    ///     22
    /// );
    /// assert_eq!(
    ///     Natural::from(10u32)
    ///         .pow(12)
    ///         .add_mul(Natural::from(0x10000u32), &Natural::from(10u32).pow(12)),
    ///     65537000000000000u64
    /// );
    /// ```
    #[inline]
    fn add_mul(mut self, y: Self, z: &'a Self) -> Self {
        self.add_mul_assign(y, z);
        self
    }
}

impl<'a> AddMul<&'a Self, Self> for Natural {
    type Output = Self;

    /// Adds a [`Natural`] and the product of two other [`Natural`]s, taking the first and third by
    /// value and the second by reference.
    ///
    /// $f(x, y, z) = x + yz$.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m + n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(y.significant_bits(),
    /// z.significant_bits())`, and $m$ is `self.significant_bits()`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::{AddMul, Pow};
    /// use malachite_nz::natural::Natural;
    ///
    /// assert_eq!(
    ///     Natural::from(10u32).add_mul(&Natural::from(3u32), Natural::from(4u32)),
    ///     22
    /// );
    /// assert_eq!(
    ///     Natural::from(10u32)
    ///         .pow(12)
    ///         .add_mul(&Natural::from(0x10000u32), Natural::from(10u32).pow(12)),
    ///     65537000000000000u64
    /// );
    /// ```
    #[inline]
    fn add_mul(mut self, y: &'a Self, z: Self) -> Self {
        self.add_mul_assign(y, z);
        self
    }
}

impl<'a, 'b> AddMul<&'a Self, &'b Self> for Natural {
    type Output = Self;

    /// Adds a [`Natural`] and the product of two other [`Natural`]s, taking the first by value and
    /// the second and third by reference.
    ///
    /// $f(x, y, z) = x + yz$.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m + n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(y.significant_bits(),
    /// z.significant_bits())`, and $m$ is `self.significant_bits()`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::{AddMul, Pow};
    /// use malachite_nz::natural::Natural;
    ///
    /// assert_eq!(
    ///     Natural::from(10u32).add_mul(&Natural::from(3u32), &Natural::from(4u32)),
    ///     22
    /// );
    /// assert_eq!(
    ///     Natural::from(10u32)
    ///         .pow(12)
    ///         .add_mul(&Natural::from(0x10000u32), &Natural::from(10u32).pow(12)),
    ///     65537000000000000u64
    /// );
    /// ```
    #[inline]
    fn add_mul(mut self, y: &'a Self, z: &'b Self) -> Self {
        self.add_mul_assign(y, z);
        self
    }
}

impl AddMul<&Natural, &Natural> for &Natural {
    type Output = Natural;

    /// Adds a [`Natural`] and the product of two other [`Natural`]s, taking all three by reference.
    ///
    /// $f(x, y, z) = x + yz$.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m + n \log n \log\log n)$
    ///
    /// $M(n, m) = O(m + n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(y.significant_bits(),
    /// z.significant_bits())`, and $m$ is `self.significant_bits()`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::{AddMul, Pow};
    /// use malachite_nz::natural::Natural;
    ///
    /// assert_eq!(
    ///     (&Natural::from(10u32)).add_mul(&Natural::from(3u32), &Natural::from(4u32)),
    ///     22
    /// );
    /// assert_eq!(
    ///     (&Natural::from(10u32).pow(12))
    ///         .add_mul(&Natural::from(0x10000u32), &Natural::from(10u32).pow(12)),
    ///     65537000000000000u64
    /// );
    /// ```
    fn add_mul(self, y: &Natural, z: &Natural) -> Natural {
        match (self, y, z) {
            (Natural(Small(x)), y, z) => (y * z).add_limb(*x),
            (x, Natural(Small(y)), z) => x.add_mul_limb_ref_ref(z, *y),
            (x, y, Natural(Small(z))) => x.add_mul_limb_ref_ref(y, *z),
            (Natural(Large(xs)), Natural(Large(ys)), Natural(Large(zs))) => {
                Natural(Large(limbs_add_mul(xs, ys, zs)))
            }
        }
    }
}

impl AddMulAssign<Self, Self> for Natural {
    /// Adds the product of two other [`Natural`]s to a [`Natural`] in place, taking both
    /// [`Natural`]s on the right-hand side by value.
    ///
    /// $x \gets x + yz$.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m + n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(y.significant_bits(),
    /// z.significant_bits())`, and $m$ is `self.significant_bits()`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::{AddMulAssign, Pow};
    /// use malachite_nz::natural::Natural;
    ///
    /// let mut x = Natural::from(10u32);
    /// x.add_mul_assign(Natural::from(3u32), Natural::from(4u32));
    /// assert_eq!(x, 22);
    ///
    /// let mut x = Natural::from(10u32).pow(12);
    /// x.add_mul_assign(Natural::from(0x10000u32), Natural::from(10u32).pow(12));
    /// assert_eq!(x, 65537000000000000u64);
    /// ```
    fn add_mul_assign(&mut self, mut y: Self, mut z: Self) {
        match (&mut *self, &mut y, &mut z) {
            (Self(Small(x)), _, _) => *self = (y * z).add_limb(*x),
            (_, Self(Small(y)), _) => self.add_mul_assign_limb(z, *y),
            (_, _, Self(Small(z))) => self.add_mul_assign_limb(y, *z),
            (Self(Large(xs)), Self(Large(ys)), Self(Large(zs))) => {
                limbs_add_mul_in_place_left(xs, ys, zs);
            }
        }
    }
}

impl<'a> AddMulAssign<Self, &'a Self> for Natural {
    /// Adds the product of two other [`Natural`]s to a [`Natural`] in place, taking the first
    /// [`Natural`] on the right-hand side by value and the second by reference.
    ///
    /// $x \gets x + yz$.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m + n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(y.significant_bits(),
    /// z.significant_bits())`, and $m$ is `self.significant_bits()`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::{AddMulAssign, Pow};
    /// use malachite_nz::natural::Natural;
    ///
    /// let mut x = Natural::from(10u32);
    /// x.add_mul_assign(Natural::from(3u32), &Natural::from(4u32));
    /// assert_eq!(x, 22);
    ///
    /// let mut x = Natural::from(10u32).pow(12);
    /// x.add_mul_assign(Natural::from(0x10000u32), &Natural::from(10u32).pow(12));
    /// assert_eq!(x, 65537000000000000u64);
    /// ```
    fn add_mul_assign(&mut self, mut y: Self, z: &'a Self) {
        match (&mut *self, &mut y, z) {
            (Self(Small(x)), _, _) => *self = (y * z).add_limb(*x),
            (_, Self(Small(y)), _) => self.add_mul_assign_limb_ref(z, *y),
            (_, _, Self(Small(z))) => self.add_mul_assign_limb(y, *z),
            (Self(Large(xs)), Self(Large(ys)), Self(Large(zs))) => {
                limbs_add_mul_in_place_left(xs, ys, zs);
            }
        }
    }
}

impl<'a> AddMulAssign<&'a Self, Self> for Natural {
    /// Adds the product of two other [`Natural`]s to a [`Natural`] in place, taking the first
    /// [`Natural`] on the right-hand side by reference and the second by value.
    ///
    /// $x \gets x + yz$.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m + n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(y.significant_bits(),
    /// z.significant_bits())`, and $m$ is `self.significant_bits()`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::{AddMulAssign, Pow};
    /// use malachite_nz::natural::Natural;
    ///
    /// let mut x = Natural::from(10u32);
    /// x.add_mul_assign(&Natural::from(3u32), Natural::from(4u32));
    /// assert_eq!(x, 22);
    ///
    /// let mut x = Natural::from(10u32).pow(12);
    /// x.add_mul_assign(&Natural::from(0x10000u32), Natural::from(10u32).pow(12));
    /// assert_eq!(x, 65537000000000000u64);
    /// ```
    fn add_mul_assign(&mut self, y: &'a Self, mut z: Self) {
        match (&mut *self, y, &mut z) {
            (Self(Small(x)), _, _) => *self = (y * z).add_limb(*x),
            (_, Self(Small(y)), _) => self.add_mul_assign_limb(z, *y),
            (_, _, Self(Small(z))) => self.add_mul_assign_limb_ref(y, *z),
            (Self(Large(xs)), Self(Large(ys)), Self(Large(zs))) => {
                limbs_add_mul_in_place_left(xs, ys, zs);
            }
        }
    }
}

impl<'a, 'b> AddMulAssign<&'a Self, &'b Self> for Natural {
    /// Adds the product of two other [`Natural`]s to a [`Natural`] in place, taking both
    /// [`Natural`]s on the right-hand side by reference.
    ///
    /// $x \gets x + yz$.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m + n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(y.significant_bits(),
    /// z.significant_bits())`, and $m$ is `self.significant_bits()`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::{AddMulAssign, Pow};
    /// use malachite_nz::natural::Natural;
    ///
    /// let mut x = Natural::from(10u32);
    /// x.add_mul_assign(&Natural::from(3u32), &Natural::from(4u32));
    /// assert_eq!(x, 22);
    ///
    /// let mut x = Natural::from(10u32).pow(12);
    /// x.add_mul_assign(&Natural::from(0x10000u32), &Natural::from(10u32).pow(12));
    /// assert_eq!(x, 65537000000000000u64);
    /// ```
    fn add_mul_assign(&mut self, y: &'a Self, z: &'b Self) {
        match (&mut *self, y, z) {
            (Self(Small(x)), _, _) => *self = (y * z).add_limb(*x),
            (_, Self(Small(y)), _) => self.add_mul_assign_limb_ref(z, *y),
            (_, _, Self(Small(z))) => self.add_mul_assign_limb_ref(y, *z),
            (Self(Large(xs)), Self(Large(ys)), Self(Large(zs))) => {
                limbs_add_mul_in_place_left(xs, ys, zs);
            }
        }
    }
}
