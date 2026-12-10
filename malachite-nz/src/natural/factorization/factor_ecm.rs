// Copyright © 2026 Mikhail Hogrefe
//
// Uses code adopted from the FLINT Library.
//
//      Copyright © 2015 Kushagra Singh
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::natural::Natural;
use crate::natural::arithmetic::add::limbs_slice_add_same_length_in_place_left;
use crate::natural::arithmetic::sub::limbs_sub_same_length_in_place_left;
use crate::natural::comparison::cmp::limbs_cmp_same_length;
use crate::natural::factorization::factor_pollard_brent::natural_random_below;
use crate::natural::modular::mod_pow::LimbsRedc;
use crate::platform::Limb;
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering;
use core::mem::swap;
use malachite_base::num::arithmetic::traits::Parity;
use malachite_base::num::basic::integers::PrimitiveInt;
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::exponential::traits::FloorLogBase;
use malachite_base::num::factorization::factor::FlintRandomState;
use malachite_base::num::factorization::factor_ecm::{EcmStageIiTables, u64_factor_ecm};
use malachite_base::num::factorization::traits::Primes;
use malachite_base::num::logic::traits::{BitAccess, SignificantBits};
use malachite_base::num::modular::traits::ModInverse;
use malachite_base::num::number_theory::traits::Gcd;
use malachite_base::slices::{slice_set_zero, slice_test_zero};
use malachite_base::split_into_chunks_mut;

// Subtracts n from xs if xs >= n; xs must be less than 2n.
fn reduce_once(xs: &mut [Limb], ns: &[Limb]) {
    if limbs_cmp_same_length(xs, ns) != Ordering::Less {
        limbs_sub_same_length_in_place_left(xs, ns);
    }
}

// Montgomery arithmetic modulo the odd n, which has at least two limbs, on fully reduced values.
//
// FLINT works with values shifted left so that n's top bit is set, multiplying with a precomputed
// inverse. Its arithmetic is that of residues scaled by a power of 2, so Montgomery form gives the
// same residues, gcds, and factors, except where FLINT leaves modular arithmetic: the inverse of
// the curve's denominator, and the integer division by 4 in computing (a + 2) / 4, which are done
// here on standard residues.
struct Arithmetic<'a> {
    n: &'a Natural,
    redc: LimbsRedc<'a>,
}

impl Arithmetic<'_> {
    const fn ns(&self) -> &[Limb] {
        self.redc.ms
    }

    fn to_redc(&self, x: &Natural) -> Vec<Limb> {
        self.redc.to_redc(x.as_limbs_asc())
    }

    fn standard_residue(&mut self, xs: &[Limb]) -> Natural {
        Natural::from_owned_limbs_asc(self.redc.redc_to_reduced(xs))
    }

    // out = xs ys.
    fn mul(&mut self, out: &mut [Limb], xs: &[Limb], ys: &[Limb]) {
        self.redc.mul(out, xs, ys);
        // the product of reduced values is less than n B^len, so its REDC is less than 2n
        reduce_once(out, self.redc.ms);
    }

    // out = xs + ys.
    //
    // This is flint_mpn_addmod_n from mpn_extras.h, FLINT 3.7.0-dev.
    fn add(&self, out: &mut [Limb], xs: &[Limb], ys: &[Limb]) {
        out.copy_from_slice(xs);
        if limbs_slice_add_same_length_in_place_left(out, ys)
            || limbs_cmp_same_length(out, self.ns()) != Ordering::Less
        {
            limbs_sub_same_length_in_place_left(out, self.ns());
        }
    }

    // out = xs - ys.
    //
    // This is flint_mpn_submod_n from mpn_extras.h, FLINT 3.7.0-dev.
    fn sub(&self, out: &mut [Limb], xs: &[Limb], ys: &[Limb]) {
        out.copy_from_slice(xs);
        if limbs_sub_same_length_in_place_left(out, ys) {
            limbs_slice_add_same_length_in_place_left(out, self.ns());
        }
    }

    // The gcd of xs and n, or None if it is 1 or n.
    fn nontrivial_gcd(&self, xs: &[Limb]) -> Option<Natural> {
        let g = Natural::from_limbs_asc(xs).gcd(self.n);
        if g == 1u32 || g == *self.n {
            None
        } else {
            Some(g)
        }
    }
}

// The curve's (a + 2) / 4, the temporaries of point arithmetic, and the result of the last point
// operation, in (rx : rz).
//
// This is part of ecm_s from fmpz_factor.h, FLINT 3.7.0-dev.
struct Scratch {
    a24: Vec<Limb>,
    t: Vec<Limb>,
    u: Vec<Limb>,
    v: Vec<Limb>,
    w: Vec<Limb>,
    rx: Vec<Limb>,
    rz: Vec<Limb>,
}

impl Scratch {
    fn new(len: usize) -> Self {
        Self {
            a24: vec![0; len],
            t: vec![0; len],
            u: vec![0; len],
            v: vec![0; len],
            w: vec![0; len],
            rx: vec![0; len],
            rz: vec![0; len],
        }
    }

    // (rx : rz) = 2 P0 (x0 : z0).
    //
    // This is fmpz_factor_ecm_double from fmpz_factor/ecm_double.c, FLINT 3.7.0-dev.
    fn double(&mut self, ar: &mut Arithmetic, x0: &[Limb], z0: &[Limb]) {
        if slice_test_zero(z0) {
            self.rx.copy_from_slice(x0);
            slice_set_zero(&mut self.rz);
            return;
        }
        // u = (x0 + z0)^2, v = (x0 - z0)^2
        ar.add(&mut self.w, x0, z0);
        ar.mul(&mut self.u, &self.w, &self.w);
        ar.sub(&mut self.w, x0, z0);
        ar.mul(&mut self.v, &self.w, &self.w);
        ar.mul(&mut self.rx, &self.u, &self.v);
        // w = 4 x0 z0
        ar.sub(&mut self.w, &self.u, &self.v);
        ar.mul(&mut self.t, &self.w, &self.a24);
        ar.add(&mut self.u, &self.t, &self.v);
        ar.mul(&mut self.rz, &self.w, &self.u);
    }

    // (rx : rz) = P1 (x1 : z1) + P2 (x2 : z2), where P0 (x0 : z0) is P2 - P1. None of the inputs
    // may be rx or rz.
    //
    // This is fmpz_factor_ecm_add from fmpz_factor/ecm_add.c, FLINT 3.7.0-dev.
    #[allow(clippy::too_many_arguments)]
    fn add_points(
        &mut self,
        ar: &mut Arithmetic,
        x1: &[Limb],
        z1: &[Limb],
        x2: &[Limb],
        z2: &[Limb],
        x0: &[Limb],
        z0: &[Limb],
    ) {
        if slice_test_zero(z1) {
            self.rx.copy_from_slice(x2);
            self.rz.copy_from_slice(z2);
            return;
        }
        if slice_test_zero(z2) {
            self.rx.copy_from_slice(x1);
            self.rz.copy_from_slice(z1);
            return;
        }
        if slice_test_zero(z0) {
            self.double(ar, x1, z1);
            return;
        }
        // w = (x2 - z2)(x1 + z1), t = (x1 - z1)(x2 + z2)
        ar.sub(&mut self.u, x2, z2);
        ar.add(&mut self.v, x1, z1);
        ar.mul(&mut self.w, &self.u, &self.v);
        ar.sub(&mut self.u, x1, z1);
        ar.add(&mut self.v, x2, z2);
        ar.mul(&mut self.t, &self.u, &self.v);
        // u = 2 (x1 x2 - z1 z2), v = 2 (x2 z1 - x1 z2)
        ar.add(&mut self.u, &self.w, &self.t);
        ar.sub(&mut self.v, &self.t, &self.w);
        ar.mul(&mut self.w, &self.u, &self.u);
        ar.mul(&mut self.t, &self.v, &self.v);
        ar.mul(&mut self.rx, z0, &self.w);
        ar.mul(&mut self.rz, x0, &self.t);
    }
}

// The two points Q (x1 : z1) and P (x2 : z2) of the Montgomery ladder.
struct Ladder {
    x1: Vec<Limb>,
    z1: Vec<Limb>,
    x2: Vec<Limb>,
    z2: Vec<Limb>,
}

impl Ladder {
    fn new(len: usize) -> Self {
        Self {
            x1: vec![0; len],
            z1: vec![0; len],
            x2: vec![0; len],
            z2: vec![0; len],
        }
    }

    // Sets (x1 : z1) to k P0 (x0 : z0), by the Montgomery ladder.
    //
    // This is fmpz_factor_ecm_mul_montgomery_ladder from fmpz_factor/ecm_mul_montgomery_ladder.c,
    // FLINT 3.7.0-dev.
    fn multiply(&mut self, ar: &mut Arithmetic, s: &mut Scratch, x0: &[Limb], z0: &[Limb], k: u64) {
        if k == 0 {
            slice_set_zero(&mut self.x1);
            slice_set_zero(&mut self.z1);
            return;
        }
        self.x1.copy_from_slice(x0);
        self.z1.copy_from_slice(z0);
        if k == 1 {
            return;
        }
        s.double(ar, x0, z0);
        self.x2.copy_from_slice(&s.rx);
        self.z2.copy_from_slice(&s.rz);
        for i in (0..k.significant_bits() - 1).rev() {
            s.add_points(ar, &self.x1, &self.z1, &self.x2, &self.z2, x0, z0);
            if k.get_bit(i) {
                // Q = P + Q, P = 2 P
                self.x1.copy_from_slice(&s.rx);
                self.z1.copy_from_slice(&s.rz);
                s.double(ar, &self.x2, &self.z2);
                self.x2.copy_from_slice(&s.rx);
                self.z2.copy_from_slice(&s.rz);
            } else {
                // P = P + Q, Q = 2 Q
                self.x2.copy_from_slice(&s.rx);
                self.z2.copy_from_slice(&s.rz);
                s.double(ar, &self.x1, &self.z1);
                self.x1.copy_from_slice(&s.rx);
                self.z1.copy_from_slice(&s.rz);
            }
        }
    }
}

// The state of ECM: the point (x : z) on the current curve, and the constants 1, 2, 3, 4, and 5,
// all in Montgomery form.
//
// This is ecm_s from fmpz_factor.h, FLINT 3.7.0-dev.
struct Ecm<'a> {
    ar: Arithmetic<'a>,
    s: Scratch,
    ladder: Ladder,
    x: Vec<Limb>,
    z: Vec<Limb>,
    one: Vec<Limb>,
    two: Vec<Limb>,
    three: Vec<Limb>,
    four: Vec<Limb>,
    five: Vec<Limb>,
}

enum CurveSelection {
    // the curve's denominator is 0 mod n, and FLINT skips the curve
    Degenerate,
    Factor(Natural),
    Selected,
}

impl<'a> Ecm<'a> {
    fn new(n: &'a Natural) -> Self {
        let redc = LimbsRedc::new(n.as_limbs_asc());
        let len = redc.ms.len();
        let ar = Arithmetic { n, redc };
        let constant = |k: u32| ar.to_redc(&Natural::from(k));
        let (one, two, three, four, five) = (
            constant(1),
            constant(2),
            constant(3),
            constant(4),
            constant(5),
        );
        Self {
            ar,
            s: Scratch::new(len),
            ladder: Ladder::new(len),
            x: vec![0; len],
            z: vec![0; len],
            one,
            two,
            three,
            four,
            five,
        }
    }

    // Selects the Montgomery curve and starting point given by Suyama's parameterization with
    // parameter sig (in Montgomery form).
    //
    // This is fmpz_factor_ecm_select_curve from fmpz_factor/ecm_select_curve.c, FLINT 3.7.0-dev.
    fn select_curve(&mut self, sig: &[Limb]) -> CurveSelection {
        let len = sig.len();
        let ar = &mut self.ar;
        let mut buffer = vec![0; 6 * len];
        // `old` holds the previous value of a variable that is updated from itself
        split_into_chunks_mut!(buffer, len, [u, v, w, t, a24], old);
        ar.mul(v, sig, &self.four);
        ar.mul(w, sig, sig);
        ar.sub(u, w, &self.five);
        ar.mul(w, u, u);
        ar.mul(&mut self.x, w, u);
        ar.mul(w, v, v);
        ar.mul(&mut self.z, w, v);
        ar.mul(w, &self.x, v);
        ar.mul(t, w, &self.four);
        ar.mul(w, u, &self.three);
        // u = v - u, v = v + w
        old.copy_from_slice(u);
        ar.sub(u, v, old);
        old.copy_from_slice(v);
        ar.add(v, old, w);
        ar.mul(w, u, u);
        old.copy_from_slice(u);
        ar.mul(u, old, w);
        ar.mul(a24, u, v);
        ar.mul(v, t, &self.z);
        // This is rare but possible: v has the factor (4 sig)^3, so for instance with n = 3^41, any
        // sig divisible by 3^14 gives v = 0.
        if slice_test_zero(v) {
            return CurveSelection::Degenerate;
        }
        if let Some(f) = ar.nontrivial_gcd(v) {
            return CurveSelection::Factor(f);
        }
        let inverse = ar.standard_residue(v).mod_inverse(ar.n).unwrap();
        u.copy_from_slice(&ar.to_redc(&inverse));
        ar.mul(v, u, t);
        old.copy_from_slice(&self.x);
        ar.mul(&mut self.x, old, v);
        ar.mul(v, u, &self.z);
        ar.mul(w, a24, v);
        // FLINT shifts the representative of w + 2 right by 2: an integer division by 4
        ar.add(t, w, &self.two);
        let a24 = ar.standard_residue(t) >> 2u32;
        self.s.a24 = ar.to_redc(&a24);
        self.z.copy_from_slice(&self.one);
        CurveSelection::Selected
    }

    // Stage I: multiplies the point by the largest power of each prime not exceeding B1, checking
    // gcd(z, n) after each prime. Stops without a factor if z becomes 0.
    //
    // This is fmpz_factor_ecm_stage_I from fmpz_factor/ecm_stage_I.c, FLINT 3.7.0-dev.
    fn stage_i(&mut self, primes: &[u64], b1: u64) -> Option<Natural> {
        for &p in primes {
            for _ in 0..b1.floor_log_base(p) {
                self.ladder
                    .multiply(&mut self.ar, &mut self.s, &self.x, &self.z, p);
                self.x.copy_from_slice(&self.ladder.x1);
                self.z.copy_from_slice(&self.ladder.z1);
            }
            if slice_test_zero(&self.z) {
                return None;
            }
            if let Some(f) = self.ar.nontrivial_gcd(&self.z) {
                return Some(f);
            }
        }
        None
    }

    // Stage II, with the standard continuation using baby steps j Q0 for odd j and giant steps m P
    // Q0.
    //
    // This is fmpz_factor_ecm_stage_II from fmpz_factor/ecm_stage_II.c, FLINT 3.7.0-dev.
    fn stage_ii(&mut self, tables: &EcmStageIiTables) -> Option<Natural> {
        let len = self.x.len();
        let half = usize::exact_from(tables.max_j >> 1);
        let (ar, s, ladder) = (&mut self.ar, &mut self.s, &mut self.ladder);
        // arr_x[j] and arr_z[j], in blocks of len limbs, hold (2 j + 1) Q0
        let mut arr = vec![0; ((half + 1) * len) << 1];
        let (arr_x, arr_z) = arr.split_at_mut((half + 1) * len);
        arr_x[..len].copy_from_slice(&self.x);
        arr_z[..len].copy_from_slice(&self.z);
        s.double(ar, &self.x, &self.z);
        let q0_x2 = s.rx.clone();
        let q0_z2 = s.rz.clone();
        s.add_points(ar, &q0_x2, &q0_z2, &self.x, &self.z, &self.x, &self.z);
        if half >= 1 {
            arr_x[len..len << 1].copy_from_slice(&s.rx);
            arr_z[len..len << 1].copy_from_slice(&s.rz);
        }
        for j in 2..=half {
            let (done_x, rest_x) = arr_x.split_at_mut(j * len);
            let (done_z, rest_z) = arr_z.split_at_mut(j * len);
            s.add_points(
                ar,
                &done_x[(j - 1) * len..],
                &done_z[(j - 1) * len..],
                &q0_x2,
                &q0_z2,
                &done_x[(j - 2) * len..(j - 1) * len],
                &done_z[(j - 2) * len..(j - 1) * len],
            );
            rest_x[..len].copy_from_slice(&s.rx);
            rest_z[..len].copy_from_slice(&s.rz);
        }
        ladder.multiply(ar, s, &self.x, &self.z, tables.p);
        let (q_x, q_z) = (ladder.x1.clone(), ladder.z1.clone());
        ladder.multiply(ar, s, &q_x, &q_z, tables.m_min);
        let (mut r_x, mut r_z) = (ladder.x1.clone(), ladder.z1.clone());
        // m_min is 0 when B1 < P / 2, and then FLINT's m_min - 1 wraps around
        ladder.multiply(ar, s, &q_x, &q_z, tables.m_min.wrapping_sub(1));
        let (mut qd_x, mut qd_z) = (ladder.x1.clone(), ladder.z1.clone());
        let mut g = self.one.clone();
        let mut buffer = vec![0; 3 * len];
        split_into_chunks_mut!(buffer, len, [a, b], old_a);
        let mut product = vec![0; len];
        for m in tables.m_min..=tables.m_max {
            for j in (1..=tables.max_j).step_by(2) {
                if tables.is_prime_entry(m, j) {
                    let k = usize::exact_from(j >> 1) * len;
                    ar.mul(a, &r_x, &arr_z[k..k + len]);
                    ar.mul(b, &r_z, &arr_x[k..k + len]);
                    old_a.copy_from_slice(a);
                    ar.sub(a, old_a, b);
                    ar.mul(&mut product, &g, a);
                    swap(&mut g, &mut product);
                }
            }
            // R = R + Q, with difference Qd; then Qd is the old R
            s.add_points(ar, &r_x, &r_z, &q_x, &q_z, &qd_x, &qd_z);
            swap(&mut qd_x, &mut r_x);
            swap(&mut qd_z, &mut r_z);
            r_x.copy_from_slice(&s.rx);
            r_z.copy_from_slice(&s.rz);
        }
        if slice_test_zero(&g) {
            return None;
        }
        ar.nontrivial_gcd(&g)
    }
}

// The elliptic curve method on the odd n, with up to `curves` curves, stage I bound B1, and stage
// II bound B2, drawing each curve's parameter from [7, n - 2] with `state` (all parameters are
// drawn before the first curve is tried). Returns a factor of n other than 1 and n, and the stage
// that found it (0 while selecting the curve, 1 or 2), or None. For n less than 2^64 the word-sized
// version is used.
//
// This is fmpz_factor_ecm from fmpz_factor/ecm.c, FLINT 3.7.0-dev, which reports the stage as -1,
// 1, or 2, with one thread: FLINT spreads the curves over its threads, keeping the factor from the
// curve with the lowest index among those that find one.
crate_test_fn! {natural_factor_ecm(
    state: &mut FlintRandomState,
    n: &Natural,
    curves: u64,
    b1: u64,
    b2: u64,
) -> Option<(Natural, u8)> {
    assert!(n.odd());
    if n.significant_bits() <= u64::WIDTH {
        return u64_factor_ecm(state, u64::exact_from(n), curves, b1, b2)
            .map(|(f, stage)| (Natural::from(f), stage));
    }
    let primes: Vec<u64> = u64::primes().take_while(|&p| p <= b1).collect();
    let tables = EcmStageIiTables::new(b1, b2);
    let n_minus_8 = n - const { Natural::const_from(8) };
    let sigmas: Vec<Natural> = (0..curves)
        .map(|_| natural_random_below(state, &n_minus_8) + const { Natural::const_from(7) })
        .collect();
    let mut ecm = Ecm::new(n);
    for sigma in &sigmas {
        let sig = ecm.ar.to_redc(sigma);
        match ecm.select_curve(&sig) {
            CurveSelection::Degenerate => continue,
            CurveSelection::Factor(f) => return Some((f, 0)),
            CurveSelection::Selected => {}
        }
        if let Some(f) = ecm.stage_i(&primes, b1) {
            return Some((f, 1));
        }
        if let Some(f) = ecm.stage_ii(&tables) {
            return Some((f, 2));
        }
    }
    None
}}
