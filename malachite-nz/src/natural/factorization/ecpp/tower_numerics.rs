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

use crate::gaussian_integer::GaussianInteger;
use crate::integer::Integer;
use crate::integer_polynomial::IntegerPolynomial;
use crate::natural::factorization::ecpp::class_group_series::class_group_series;
use crate::natural::factorization::ecpp::complex_poly::{
    ComplexPolynomial, MARGIN_BITS, complex_poly_product_roots, complex_poly_round_to_integer,
    complex_poly_round_to_k,
};
use crate::natural::factorization::ecpp::fixed::real_sqrt;
use crate::natural::factorization::ecpp::fixed_exp::exp_pi_i_rational;
use crate::natural::factorization::ecpp::fixed_pi::PiCache;
use crate::natural::factorization::ecpp::hecke_tree::hecke_tree;
use crate::natural::factorization::ecpp::j_invariant::j_invariant_with_pi_cache;
use crate::natural::factorization::ecpp::kummer_values::{kummer_values, level_size};
use crate::natural::factorization::ecpp::reduced_forms::reduced_forms;
use crate::natural::factorization::ecpp::weber_value::weber_value_with_pi_cache;
use alloc::vec;
use alloc::vec::Vec;
use malachite_base::fail_on_untested_path;
use malachite_base::num::arithmetic::traits::Sqrt;
use malachite_base::num::basic::traits::Zero;
use malachite_base::num::conversion::traits::{ExactFrom, RoundingFrom};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::num::modular::traits::{DivisibleBy, DivisibleByPowerOf2, ModPowerOf2};
use malachite_base::polynomial::calculus::traits::Derivative;
use malachite_base::rounding_modes::RoundingMode::*;

// The numerical data of the class field tower of a discriminant D, from which the descent modulo n
// finds a root of the Hilbert class polynomial: for the class group series with relative degrees
// degs (bottom first, from `class_group_series`), w[0] = [the class polynomial of the bottom level,
// of degree degs[0]], and for each level lev >= 1 of degree m = degs[lev], w[lev] holds
// `level_size(m)` polynomials: [0, m) the Hecke numerators of the coefficients of the relative
// polynomial, [m] V', then, if kummer[lev], the Kummer data (see `kummer_values`), each coordinate
// as two polynomials u and v of the coefficients (u + v sqrt(D)) / 2; otherwise those are zero.
// The invariant is Weber's (from `weber_value`) if weber, and j otherwise.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct TowerNumerics {
    pub degs: Vec<usize>,
    pub weber: bool,
    pub w: Vec<Vec<IntegerPolynomial>>,
    pub kummer: Vec<bool>,
}

// Whether Weber's function gives a class invariant for D: fundamental-type D = -4m with m = 1, 2,
// 3, 5, 6, 7 mod 8.
//
// The time is O(1).
//
// This is equivalent to `_weber_ok` from `ecpp/tower.c`, FLINT 3.7.0-dev.
pub fn weber_ok(d: i64) -> bool {
    if d >= 0 {
        return false;
    }
    let abs_d = d.unsigned_abs();
    if !abs_d.divisible_by_power_of_2(2) {
        return false;
    }
    matches!((abs_d >> 2).mod_power_of_2(3), 1 | 2 | 3 | 5 | 6 | 7)
}

// The factor 72 / e by which the height of the Weber class polynomial is smaller than that of the
// Hilbert class polynomial.
//
// The result is meaningful when `weber_ok(d)`. The time is O(1).
//
// This is equivalent to `_weber_factor` from `ecpp/tower.c`, FLINT 3.7.0-dev.
pub fn weber_factor(d: i64) -> f64 {
    let abs_d = d.unsigned_abs();
    let m8 = (abs_d >> 2).mod_power_of_2(3);
    let mut e = match m8 {
        5 => 4.0,
        3 | 7 => 1.0,
        _ => 2.0,
    };
    if abs_d.divisible_by(3) {
        e *= 3.0;
    }
    72.0 / e
}

// Whether y and z differ by at least 2^-MARGIN_BITS in the real or the imaginary part, at
// precision p. This replaces FLINT's test that the ball of y - z does not contain zero.
// Requires p >= MARGIN_BITS.
fn distinct(y: &GaussianInteger, z: &GaussianInteger, p: u64) -> bool {
    let diff = y - z;
    let bits = p - MARGIN_BITS;
    diff.real.unsigned_abs_ref().significant_bits() > bits
        || diff.imaginary.unsigned_abs_ref().significant_bits() > bits
}

// The numerical data of the class field tower of the discriminant d (see `TowerNumerics`), with
// Kummer data at the levels of prime degree p >= 5 if `kummer` (and Weber's invariant is used or h
// <= 64), and with j as the invariant if `force_j` (otherwise Weber's when it applies). None if d
// is not a discriminant, its class number is 1, or the data is not identified at any precision up
// to FLINT's bound.
//
// Requires |d| < 2^30 (checked only in debug builds, by `reduced_forms`). The precision P starts at
// about 1.5 H bits, with H = pi sqrt(|d|) (sum 1 / a) / log(2), over the reduced forms (a, b, c),
// the height of H_D (H / weber_factor(d) with Weber's invariant). It has always sufficed in tests;
// otherwise it grows by a factor of 3 / 2, and a failed Kummer identification doubles it once. The
// time is dominated by the h evaluations of the invariant at precision P (see `j_invariant` and
// `weber_value`); the trees add O(M(h P) log h) per level, times about m^2 at a Kummer level of
// degree m. The memory is O(h P), times about m^2 at a Kummer level.
//
// This is equivalent to the numerical part of `_ecpp_class_poly_tower` from `ecpp/tower.c`, FLINT
// 3.7.0-dev, up to the descent modulo n; `kummer` and `force_j` are its flags
// `ECPP_TOWER_KUMMER` and `ECPP_TOWER_J`.
#[inline]
pub fn tower_numerics(d: i64, kummer: bool, force_j: bool) -> Option<TowerNumerics> {
    tower_numerics_with_pi_cache(d, kummer, force_j, &mut PiCache::default())
}

// `tower_numerics`, with pi and the roots of unity from `pi`, which several computations can
// share.
#[allow(clippy::approx_constant)]
pub fn tower_numerics_with_pi_cache(
    d: i64,
    kummer: bool,
    force_j: bool,
    pi: &mut PiCache,
) -> Option<TowerNumerics> {
    if d >= 0 {
        return None;
    }
    let weber = weber_ok(d) && !force_j;
    let forms = reduced_forms(d);
    let h = forms.len();
    if h < 2 {
        return None;
    }
    let (perm, degs) = class_group_series(&forms, d)?;
    // The precision. The Lagrange numerators of the Hecke forms are sums of terms of the size of V
    // times the coefficients, with heavy cancellation, at every level; FLINT's precision is about
    // 1.5 times the height of H_D (with j as the invariant; smaller for Weber's). As an absolute
    // precision of fixed point it is at least as accurate as FLINT's floating precision.
    let mut lgh = 0.0;
    for &(a, _, _) in &forms {
        lgh += 1.0 / f64::rounding_from(a, Nearest).0;
    }
    let base = 3.141593 * Sqrt::sqrt(f64::rounding_from(-d, Nearest).0) * lgh * 1.442696;
    let divisor = if weber { weber_factor(d) } else { 1.0 };
    let mut prec = u64::rounding_from(
        base * 1.5 / divisor + 64.0 + f64::rounding_from(i64::exact_from(h << 2), Nearest).0,
        Down,
    )
    .0;
    let tower = Tower {
        d,
        forms: &forms,
        perm: &perm,
        degs: &degs,
        weber,
        kummer,
    };
    let mut kummer_retried = false;
    loop {
        if let Some((numerics, kummer_failed)) = tower_at_precision(&tower, prec, pi) {
            // the Kummer numerators are larger than the polynomial ones: a retry at higher
            // precision before giving them up
            if !kummer_failed || kummer_retried {
                return Some(numerics);
            }
            kummer_retried = true;
            prec = (prec << 1) + 64;
            continue;
        }
        // not reached for |d| <= 12000: the initial precision always suffices
        fail_on_untested_path("tower_numerics, the data not identified at a precision");
        if f64::rounding_from(prec, Nearest).0 > 40.0 * (base + 1000.0) {
            return None;
        }
        prec = ((prec * 3) >> 1) + 64;
    }
}

// The data of the tower of a discriminant d that does not depend on the precision: the reduced
// forms, the class group series (`perm` and `degs`, from `class_group_series`), and the flags.
struct Tower<'a> {
    d: i64,
    forms: &'a [(i64, i64, i64)],
    perm: &'a [usize],
    degs: &'a [usize],
    weber: bool,
    kummer: bool,
}

// The numerical data of the tower at precision p, and whether the Kummer data was requested but not
// identified at some level (that data is then zero); or None if the polynomial data is not
// identified.
fn tower_at_precision(tower: &Tower, p: u64, pi: &mut PiCache) -> Option<(TowerNumerics, bool)> {
    let &Tower {
        d,
        forms,
        perm,
        degs,
        weber,
        kummer,
    } = tower;
    let h = forms.len();
    let levels = degs.len();
    let mut num = h;
    let mut kummer_failed = false;
    let mut kummer_flags = vec![false; levels];
    let mut w = vec![Vec::new(); levels];
    // the invariant at the classes, in class group order
    let mut roots: Vec<GaussianInteger> = perm
        .iter()
        .map(|&i| {
            let (a, b, _) = forms[i];
            if weber {
                weber_value_with_pi_cache(a, b, d, p, pi)
            } else {
                j_invariant_with_pi_cache(a, b, d, p, pi)
            }
        })
        .collect();
    let sqrt_abs_d = real_sqrt(&(Integer::from(-d) << p), p);
    for lev in (1..levels).rev() {
        let m = degs[lev];
        let nn = num / m;
        let us: Vec<ComplexPolynomial> = (0..nn)
            .map(|k| complex_poly_product_roots(&roots[m * k..m * (k + 1)], p))
            .collect();
        // the coefficients c_{jj, k} of the U_k
        let mut cs: Vec<Vec<GaussianInteger>> = (0..m)
            .map(|jj| {
                us.iter()
                    .map(|u| u.coefficient(u64::exact_from(jj)))
                    .collect()
            })
            .collect();
        // a generator among the coefficients, the trace first
        let ys = cs
            .iter()
            .rev()
            .find(|c| c[1..].iter().all(|y| distinct(&c[0], y, p)))?
            .clone();
        // V = prod (x - y_k) and the Hecke numerators of the coefficients, by a subproduct tree;
        // the Kummer vectors, whose numerators are larger than the polynomial ones, only where the
        // numerics are cheap
        let nk = if m >= 5 && (weber || h <= 64) && kummer {
            (m - 1) + (m - 2) * (m - 1)
        } else {
            0
        };
        if nk > 0 {
            let m64 = u64::exact_from(m);
            let zeta: Vec<GaussianInteger> = (0..m)
                .map(|u| exp_pi_i_rational(i64::exact_from(u << 1), m64, p, pi))
                .collect();
            let vals: Vec<Vec<GaussianInteger>> = (0..nn)
                .map(|k| kummer_values(&roots[m * k..m * (k + 1)], &zeta, p))
                .collect();
            for jj in 0..nk {
                cs.push(vals.iter().map(|v| v[jj].clone()).collect());
            }
        }
        let (v, ws) = hecke_tree(&ys, &cs, 0, nn, p);
        let mut level = Vec::with_capacity(level_size(m));
        for c in &ws[..m] {
            level.push(complex_poly_round_to_integer(c, p)?);
        }
        level.push(complex_poly_round_to_integer(&v, p)?.derivative());
        // the Kummer data may fail to be integral (e.g. zeta in L_i): then only the polynomial is
        // kept, and the Kummer slots stay zero
        if nk > 0 {
            let data: Option<Vec<(IntegerPolynomial, IntegerPolynomial)>> = ws[m..]
                .iter()
                .map(|c| complex_poly_round_to_k(c, &sqrt_abs_d, p))
                .collect();
            if let Some(data) = data {
                kummer_flags[lev] = true;
                for (u, v) in data {
                    level.push(u);
                    level.push(v);
                }
            } else {
                kummer_failed = true;
            }
        }
        level.resize(level_size(m), IntegerPolynomial::ZERO);
        w[lev] = level;
        // the conjugates of y are the roots of the next level
        roots = ys;
        num = nn;
    }
    w[0] = vec![complex_poly_round_to_integer(&complex_poly_product_roots(&roots[..num], p), p)?];
    Some((
        TowerNumerics {
            degs: degs.to_vec(),
            weber,
            w,
            kummer: kummer_flags,
        },
        kummer_failed,
    ))
}
