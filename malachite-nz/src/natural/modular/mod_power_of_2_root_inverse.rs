// Copyright © 2026 Mikhail Hogrefe
//
// Uses code adopted from the GNU MP Library.
//
//      Contributed to the GNU project by Martin Boij.
//
//      Copyright © 2009, 2010, 2012, 2013, 2018 Free Software Foundation, Inc.
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::natural::arithmetic::div_exact::{
    limbs_div_exact_limb_to_out, limbs_modular_invert_limb,
};
use crate::natural::arithmetic::mul::limb::limbs_mul_limb_to_out;
use crate::natural::arithmetic::mul::mul_low::limbs_mul_low_same_length;
use crate::natural::arithmetic::neg::limbs_neg_in_place;
use crate::natural::arithmetic::square::{limbs_square_to_out, limbs_square_to_out_scratch_len};
use crate::natural::arithmetic::sub::limbs_sub_same_length_in_place_right;
use crate::natural::logic::not::limbs_not_in_place;
use crate::natural::modular::mod_power_of_2_pow::limbs_pow_low;
use crate::platform::{DoubleLimb, Limb};
use malachite_base::num::arithmetic::traits::{Parity, WrappingMulAssign, WrappingMulSubMul};
use malachite_base::num::basic::integers::PrimitiveInt;

// Computes a ^ (2 * e) mod B. Uses the right-to-left binary algorithm, since typical use will have
// e small.
//
// This is equivalent to `powsquaredlimb` from `mpn/generic/brootinv.c`, GMP 6.3.0.
fn pow_squared_limb(mut a: Limb, mut e: Limb) -> Limb {
    let mut r: Limb = 1;
    loop {
        a.wrapping_mul_assign(a);
        if e.odd() {
            r.wrapping_mul_assign(a);
        }
        e >>= 1;
        if e == 0 {
            break;
        }
    }
    r
}

// Computes r such that r ^ k * y = 1 (mod B ^ bn), for odd k with 3 <= k < `Limb::MAX` and odd y,
// by Hensel lifting:
//
// r' <- k ^ (-1) ((k + 1) r - r ^ (k + 1) y) (mod 2 ^ b),
//
// each time doubling the number of known bits in r. `scratch` must have length at least `5 * bn`.
//
// This is equivalent to `mpn_brootinv` from `mpn/generic/brootinv.c`, GMP 6.3.0.
crate_test_fn! {limbs_root_inverse_mod_power_of_2(
    rs: &mut [Limb],
    ys: &[Limb],
    mut bn: usize,
    k: Limb,
    scratch: &mut [Limb],
) {
    assert_ne!(bn, 0);
    assert!(k.odd());
    // tp = scratch, tp2 = scratch + bn, tp3 = scratch + bn + ((bn + 3) >> 1)
    let tp2 = bn;
    let tp3 = bn + ((bn + 3) >> 1);
    let k2 = (k >> 1) + 1; // (k + 1) / 2, but avoid k + 1 overflow
    let kinv = limbs_modular_invert_limb::<Limb>(k);
    // 4-bit initial approximation:
    //
    // ```
    //  y%16 | 1  3  5  7  9 11 13 15,
    //   k%4 +-------------------------+k2%2
    //    1  | 1 11 13  7  9  3  5 15  |  1
    //    3  | 1  3  5  7  9 11 13 15  |  0
    // ```
    let y0 = ys[0];
    // 4 bits
    let mut r0 = y0 ^ (((y0 << 1) ^ (y0 << 2)) & (k2 << 3) & 8);
    // (k + 1) r - r ^ (k + 1) y = 2 k2 r - y r ^ (2 k2)
    let k2_doubled = k2 << 1;
    // 8 bits
    r0 = kinv.wrapping_mul(k2_doubled.wrapping_mul_sub_mul(
        r0,
        y0,
        pow_squared_limb(r0, k2 & 0x3f),
    ));
    // 16 bits
    r0 = kinv.wrapping_mul(k2_doubled.wrapping_mul_sub_mul(
        r0,
        y0,
        pow_squared_limb(r0, k2 & 0x3fff),
    ));
    let mut prec = 16;
    loop {
        r0 = kinv.wrapping_mul(k2_doubled.wrapping_mul_sub_mul(r0, y0, pow_squared_limb(r0, k2)));
        prec <<= 1;
        if prec >= Limb::WIDTH {
            break;
        }
    }
    rs[0] = r0;
    if bn == 1 {
        return;
    }
    let mut order = [0usize; Limb::WIDTH as usize + 1];
    let mut d = 0;
    while bn != 2 {
        order[d] = bn;
        d += 1;
        bn = (bn + 1) >> 1;
    }
    order[d] = 2;
    bn = 1;
    loop {
        // Result may overlap tp2
        let mut square_scratch = vec![0; limbs_square_to_out_scratch_len(bn)];
        limbs_square_to_out(&mut scratch[..bn << 1], &rs[..bn], &mut square_scratch);
        let carry = limbs_mul_limb_to_out::<DoubleLimb, Limb>(
            &mut scratch[tp2..tp2 + bn],
            &rs[..bn],
            k2_doubled,
        );
        scratch[tp2 + bn] = carry;
        bn = order[d];
        rs[..bn].copy_from_slice(&scratch[..bn]);
        limbs_pow_low(&mut rs[..bn], &[k2], &mut scratch[tp3..]);
        limbs_mul_low_same_length(&mut scratch[..bn], &ys[..bn], &rs[..bn]);
        // mpn_sub (tp, tp2, ((bn + 1) >> 1) + 1, tp, bn); The function above is not handled, ((bn +
        // 1) >> 1) + 1 <= bn Size of tp2
        let pbn = (bn + 3) >> 1;
        let (tp, tp2_slice) = scratch.split_at_mut(tp2);
        let borrow = limbs_sub_same_length_in_place_right(&tp2_slice[..pbn], &mut tp[..pbn]);
        // 3 < bn
        if bn > pbn {
            if borrow {
                limbs_not_in_place(&mut tp[pbn..bn]);
            } else {
                limbs_neg_in_place(&mut tp[pbn..bn]);
            }
        }
        limbs_div_exact_limb_to_out::<DoubleLimb, Limb>(&mut rs[..bn], &scratch[..bn], k);
        if d == 0 {
            break;
        }
        d -= 1;
    }
}}
