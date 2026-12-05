// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

// Elliptic curve primality certificates for tests and demos, and ways of corrupting them. Without a
// prover, valid certificates come from fixtures: certificates that FLINT's ecpp_prove produced for
// primes of 65 to 512 bits (and one that Azurite produced, for 2^64 + 961), in the Pari format, one
// "n: certificate" per line, and a few in the Flint format, which keeps D.

use crate::gaussian_integer::GaussianInteger;
use crate::integer::Integer;
use crate::natural::Natural;
use crate::natural::factorization::ecpp::disc::EcppDisc;
use crate::natural::factorization::ecpp::disc_table::disc_table;
use crate::natural::factorization::ecpp::point::EcppPoint;
use crate::natural::factorization::ecpp::{EcppCertificate, EcppStep};
use crate::natural::random::{get_random_natural_with_bits, get_random_natural_with_up_to_bits};
use crate::natural_polynomial::NaturalPolynomial;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;
use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{
    AddMul, FloorSqrt, Parity, Pow, PowerOf2, Square, UnsignedAbs, WrappingMulAssign,
};
use malachite_base::num::basic::traits::{NegativeOne, One, Two, Zero};
use malachite_base::num::conversion::traits::{ExactFrom, RoundingFrom, WrappingFrom};
use malachite_base::num::factorization::traits::{IsPrime, Primes};
use malachite_base::num::logic::traits::{BitAccess, SignificantBits};
use malachite_base::num::modular::traits::{
    DivisibleByPowerOf2, Mod, ModAdd, ModInverse, ModMul, ModPow, ModPowerOf2, ModSqrt, ModSquare,
    ModSquareAssign, ModSub,
};
use malachite_base::num::number_theory::traits::{CoprimeWith, Gcd};
use malachite_base::num::random::{RandomPrimitiveInts, random_primitive_ints};
use malachite_base::polynomial::Polynomial;
use malachite_base::polynomial::modular::traits::ModFromRoots;
use malachite_base::random::Seed;
use malachite_base::rounding_modes::RoundingMode::*;

pub const ECPP_CERTIFICATES_PARI: &str = include_str!("ecpp_certificates.txt");
pub const ECPP_CERTIFICATES_FLINT: &str = include_str!("ecpp_certificates_flint.txt");

// The Pari-format fixtures, as (n, certificate, the certificate's text), smallest n first.
pub fn ecpp_fixtures() -> Vec<(Natural, EcppCertificate, String)> {
    ECPP_CERTIFICATES_PARI
        .lines()
        .map(|line| {
            let (n, s) = line.split_once(": ").unwrap();
            (
                Natural::from_str(n).unwrap(),
                EcppCertificate::from_str(s).unwrap(),
                s.to_string(),
            )
        })
        .collect()
}

// The Flint-format fixtures, as text, each ending with a newline.
pub fn ecpp_flint_fixture_strings() -> Vec<String> {
    ECPP_CERTIFICATES_FLINT
        .split("\n\n")
        .filter(|s| !s.trim().is_empty())
        .map(|s| {
            let mut s = s.trim_end().to_string();
            s.push('\n');
            s
        })
        .collect()
}

// The fields N, t, s, a, x, y of each step of the Pari format.
fn pari_fields(cert: &EcppCertificate) -> Vec<[Integer; 6]> {
    cert.steps
        .iter()
        .map(|st| {
            [
                Integer::from(&st.n),
                Integer::from(&st.n) + Integer::ONE - Integer::from(&st.m),
                Integer::from(&st.m / &st.q),
                Integer::from(&st.a),
                Integer::from(&st.x),
                Integer::from(&st.y),
            ]
        })
        .collect()
}

fn pari_string(fields: &[[Integer; 6]]) -> String {
    let mut s = String::from("[");
    for (i, [n, t, sq, a, x, y]) in fields.iter().enumerate() {
        if i > 0 {
            s.push_str(", ");
        }
        s.push_str(&alloc::format!("[{n}, {t}, {sq}, {a}, [{x}, {y}]]"));
    }
    s.push(']');
    s
}

// A corruption of a fixture, as the input n and the certificate. Certificates are only changed in
// ways the Pari format can express (b always puts the point on the curve), so that every result can
// be printed in that format.
#[derive(Clone, Debug)]
enum CertMutation {
    None,
    // add the value to the input n
    InputN(Integer),
    DropFirst,
    DropLast,
    SwapSteps(usize, usize),
    DuplicateStep(usize),
    // add the value to field f of step i
    Field(usize, usize, Integer),
    // set field f of step i to the value
    SetField(usize, usize, Integer),
}

fn apply_cert_mutation(
    n: &Natural,
    cert: &EcppCertificate,
    mutation: &CertMutation,
) -> Option<(EcppCertificate, Natural)> {
    let mut fields = pari_fields(cert);
    let mut n = n.clone();
    match mutation {
        CertMutation::None => {}
        CertMutation::InputN(d) => {
            n = Natural::try_from(Integer::from(&n) + d).ok()?;
        }
        CertMutation::DropFirst => {
            fields.remove(0);
        }
        CertMutation::DropLast => {
            fields.pop();
        }
        CertMutation::SwapSteps(i, j) => {
            if i == j || *i >= fields.len() || *j >= fields.len() {
                return None;
            }
            fields.swap(*i, *j);
        }
        CertMutation::DuplicateStep(i) => {
            let st = fields.get(*i)?.clone();
            fields.insert(*i, st);
        }
        CertMutation::Field(i, f, d) => {
            *fields.get_mut(*i)?.get_mut(*f)? += d;
        }
        CertMutation::SetField(i, f, v) => {
            fields.get_mut(*i)?.get_mut(*f)?.clone_from(v);
        }
    }
    if fields.is_empty() {
        return None;
    }
    Some((EcppCertificate::from_str(&pari_string(&fields)).ok()?, n))
}

fn special_values(x: &Integer) -> Vec<Integer> {
    let mut vs = alloc::vec![
        Integer::NEGATIVE_ONE,
        Integer::ZERO,
        Integer::ONE,
        Integer::TWO,
        Integer::from(3u32),
        x - Integer::ONE,
        x + Integer::ONE,
        -x,
        Integer::power_of_2(64),
    ];
    vs.retain(|v| v != x);
    vs
}

// Every fixture, then, for each fixture in turn, each of a fixed list of corruptions.
pub fn exhaustive_ecpp_certificate_pairs() -> impl Iterator<Item = (EcppCertificate, Natural)> {
    let fixtures = ecpp_fixtures();
    let mut out: Vec<(EcppCertificate, Natural)> = fixtures
        .iter()
        .map(|(n, cert, _)| (cert.clone(), n.clone()))
        .collect();
    for (n, cert, _) in &fixtures {
        let mut mutations = alloc::vec![
            CertMutation::InputN(Integer::TWO),
            CertMutation::InputN(Integer::from(-2)),
            CertMutation::DropFirst,
            CertMutation::DropLast,
            CertMutation::DuplicateStep(0),
        ];
        if cert.steps.len() > 1 {
            mutations.push(CertMutation::SwapSteps(0, 1));
        }
        for i in 0..cert.steps.len() {
            for f in 0..6 {
                for d in [-1, 1] {
                    mutations.push(CertMutation::Field(i, f, Integer::from(d)));
                }
            }
        }
        out.extend(
            mutations
                .iter()
                .filter_map(|m| apply_cert_mutation(n, cert, m)),
        );
    }
    out.into_iter()
}

// A random fixture, unchanged half of the time and otherwise corrupted at random. With `special`,
// fields are set to special values (0, 1, N - 1, N + 1, ...) rather than offset by a power of 2.
pub fn random_ecpp_certificate_pairs(
    seed: Seed,
    special: bool,
) -> impl Iterator<Item = (EcppCertificate, Natural)> {
    let fixtures = ecpp_fixtures();
    let mut rs = random_primitive_ints::<u64>(seed);
    core::iter::repeat(()).filter_map(move |()| {
        let mut r = || rs.next().unwrap();
        let (n, cert, _) = &fixtures[usize::exact_from(r() % fixtures.len() as u64)];
        let len = cert.steps.len();
        let i = usize::exact_from(r() % len as u64);
        let f = usize::exact_from(r() % 6);
        let mutation = match r() % 16 {
            0..8 => CertMutation::None,
            8 => CertMutation::InputN(Integer::from(i64::exact_from(r() % 9) - 4)),
            9 => CertMutation::DropFirst,
            10 => CertMutation::DropLast,
            11 => CertMutation::SwapSteps(i, usize::exact_from(r() % len as u64)),
            12 => CertMutation::DuplicateStep(i),
            _ => {
                let x = &pari_fields(cert)[i][f];
                if special {
                    let vs = special_values(x);
                    CertMutation::SetField(
                        i,
                        f,
                        vs[usize::exact_from(r() % vs.len() as u64)].clone(),
                    )
                } else {
                    let k = r() % (x.significant_bits() + 2);
                    let d = Integer::power_of_2(k);
                    CertMutation::Field(i, f, if r().even() { d } else { -d })
                }
            }
        };
        apply_cert_mutation(n, cert, &mutation)
    })
}

// The steps of all fixtures: those of the Pari-format ones (D = 0) and those of the Flint-format
// ones (which keep D).
pub fn ecpp_fixture_steps() -> Vec<EcppStep> {
    let mut steps: Vec<EcppStep> = ecpp_fixtures()
        .into_iter()
        .flat_map(|(_, cert, _)| cert.steps)
        .collect();
    for s in ecpp_flint_fixture_strings() {
        steps.extend(EcppCertificate::from_str(&s).unwrap().steps);
    }
    steps
}

const fn step_field(st: &mut EcppStep, f: usize) -> &mut Natural {
    match f {
        0 => &mut st.n,
        1 => &mut st.a,
        2 => &mut st.b,
        3 => &mut st.m,
        4 => &mut st.q,
        5 => &mut st.x,
        _ => &mut st.y,
    }
}

// Every fixture step, then each step with one of its seven Natural fields increased or decreased by
// 1.
pub fn exhaustive_ecpp_steps() -> impl Iterator<Item = EcppStep> {
    let steps = ecpp_fixture_steps();
    let mut out = steps.clone();
    for st in &steps {
        for f in 0..7 {
            let mut up = st.clone();
            *step_field(&mut up, f) += Natural::ONE;
            out.push(up);
            let mut down = st.clone();
            let x = step_field(&mut down, f);
            if *x != 0u32 {
                *x -= Natural::ONE;
                out.push(down);
            }
        }
    }
    out.into_iter()
}

// A random fixture step, unchanged half of the time and otherwise with one field changed: by a
// power of 2, or, with `special`, to a special value.
pub fn random_ecpp_steps(seed: Seed, special: bool) -> impl Iterator<Item = EcppStep> {
    let steps = ecpp_fixture_steps();
    let mut rs = random_primitive_ints::<u64>(seed);
    core::iter::repeat(()).filter_map(move |()| {
        let mut r = || rs.next().unwrap();
        let mut st = steps[usize::exact_from(r() % steps.len() as u64)].clone();
        if r().even() {
            return Some(st);
        }
        let f = usize::exact_from(r() % 8);
        if f == 7 {
            st.d += i64::exact_from(r() % 9) - 4;
            return Some(st);
        }
        let x = Integer::from(&*step_field(&mut st, f));
        let v = if special {
            let vs = special_values(&x);
            vs[usize::exact_from(r() % vs.len() as u64)].clone()
        } else {
            let d = Integer::power_of_2(r() % (x.significant_bits() + 2));
            if r().even() { x + d } else { x - d }
        };
        *step_field(&mut st, f) = Natural::try_from(v).ok()?;
        Some(st)
    })
}

// The fixtures as text: each Pari-format one, each Flint-format one, and each Pari-format one
// printed in the Flint format.
pub fn ecpp_fixture_strings() -> Vec<String> {
    let fixtures = ecpp_fixtures();
    let mut out: Vec<String> = fixtures.iter().map(|(_, _, s)| s.clone()).collect();
    out.extend(ecpp_flint_fixture_strings());
    out.extend(fixtures.iter().map(|(_, cert, _)| cert.to_string()));
    out
}

const EDIT_CHARS: [char; 10] = [' ', '-', '+', '0', '9', '[', ']', ',', '\n', 'x'];

fn edit(s: &str, kind: u64, pos: usize, c: char) -> String {
    let mut chars: Vec<char> = s.chars().collect();
    let pos = pos.min(chars.len());
    match kind {
        // truncate
        0 => chars.truncate(pos),
        // delete
        1 => {
            if pos < chars.len() {
                chars.remove(pos);
            }
        }
        // insert
        2 => chars.insert(pos, c),
        // replace
        _ => {
            if pos < chars.len() {
                chars[pos] = c;
            }
        }
    }
    chars.into_iter().collect()
}

// Every fixture string, then, for the shortest string of each of the two formats, every truncation
// and deletion, and every replacement with one of a few characters.
pub fn exhaustive_ecpp_strings() -> impl Iterator<Item = String> {
    let strings = ecpp_fixture_strings();
    let mut out = strings.clone();
    let shortest_pari = strings
        .iter()
        .filter(|s| s.starts_with('['))
        .min_by_key(|s| s.len());
    let shortest_flint = strings
        .iter()
        .filter(|s| s.starts_with('e'))
        .min_by_key(|s| s.len());
    for s in [shortest_pari, shortest_flint].into_iter().flatten() {
        let len = s.chars().count();
        for pos in 0..len {
            out.push(edit(s, 0, pos, ' '));
            out.push(edit(s, 1, pos, ' '));
            for c in EDIT_CHARS {
                out.push(edit(s, 3, pos, c));
            }
        }
    }
    out.into_iter()
}

// A random fixture string, unchanged a quarter of the time and otherwise truncated, or with a
// character deleted, inserted, or replaced.
pub fn random_ecpp_strings(seed: Seed) -> impl Iterator<Item = String> {
    let strings = ecpp_fixture_strings();
    let mut rs = random_primitive_ints::<u64>(seed);
    core::iter::repeat(()).map(move |()| {
        let mut r = || rs.next().unwrap();
        let s = &strings[usize::exact_from(r() % strings.len() as u64)];
        let kind = r() % 5;
        if kind == 4 {
            return s.clone();
        }
        let pos = usize::exact_from(r() % (s.len() as u64 + 1));
        let c = EDIT_CHARS[usize::exact_from(r() % EDIT_CHARS.len() as u64)];
        edit(s, kind, pos, c)
    })
}

// The affine coordinates of a Jacobian point modulo a prime n, or None for the point at infinity.
pub fn jacobian_to_affine(p: &EcppPoint, n: &Natural) -> Option<(Natural, Natural)> {
    if p.z == 0u32 {
        return None;
    }
    let zi = (&p.z).mod_inverse(n).unwrap();
    let zi2 = (&zi).mod_square(n);
    let x = (&p.x).mod_mul(&zi2, n);
    let y = (&p.y).mod_mul(zi2.mod_mul(zi, n), n);
    Some((x, y))
}

fn affine_add(
    p: &Option<(Natural, Natural)>,
    q: &Option<(Natural, Natural)>,
    a: &Natural,
    n: &Natural,
) -> Option<(Natural, Natural)> {
    let (Some((x1, y1)), Some((x2, y2))) = (p, q) else {
        return if p.is_none() { q.clone() } else { p.clone() };
    };
    let lambda = if x1 == x2 {
        if (y1).mod_add(y2, n) == 0u32 {
            return None;
        }
        // (3 x^2 + a) / (2 y)
        let num = x1
            .mod_square(n)
            .mod_mul(Natural::from(3u32), n)
            .mod_add(a, n);
        num.mod_mul(y1.mod_add(y1, n).mod_inverse(n).unwrap(), n)
    } else {
        y2.mod_sub(y1, n)
            .mod_mul(x2.mod_sub(x1, n).mod_inverse(n).unwrap(), n)
    };
    let x3 = (&lambda).mod_square(n).mod_sub(x1, n).mod_sub(x2, n);
    let y3 = lambda.mod_mul(x1.mod_sub(&x3, n), n).mod_sub(y1, n);
    Some((x3, y3))
}

// k (x, y) on y^2 = x^3 + a x + b modulo a prime n, by affine double-and-add; None for the point at
// infinity.
pub fn ecpp_point_mul_naive(
    x: &Natural,
    y: &Natural,
    k: &Natural,
    a: &Natural,
    n: &Natural,
) -> Option<(Natural, Natural)> {
    let p = Some((x.clone(), y.clone()));
    let mut r = None;
    for i in (0..k.significant_bits()).rev() {
        r = affine_add(&r, &r, a, n);
        if k.get_bit(i) {
            r = affine_add(&r, &p, a, n);
        }
    }
    r
}

/// The width-4 non-adjacent form of `k`, least significant digit first, computed as FLINT's
/// `ecpp_point_mul_gr` computes it: while `k` is nonzero, an odd `k` gives the digit `k` mod 16,
/// taken in `(-8, 8)` and subtracted from `k`, an even one the digit 0, and `k` is halved.
pub fn naf_digits_naive(k: &Natural) -> Vec<i8> {
    let mut naf = Vec::new();
    let mut k = Integer::from(k);
    while k != 0u32 {
        if k.odd() {
            let mut d = i8::exact_from(&(&k).mod_power_of_2(4));
            if d >= 8 {
                d -= 16;
            }
            naf.push(d);
            k -= Integer::from(d);
        } else {
            naf.push(0);
        }
        k >>= 1u32;
    }
    naf
}

// -- Cornacchia --

// d mod n, for negative d.
fn neg_mod(abs_d: u64, n: &Natural) -> Natural {
    let r = Natural::from(abs_d).mod_op(n);
    if r == 0u32 { r } else { n - r }
}

// Whether -abs_d is a discriminant: congruent to 0 or 1 mod 4.
fn is_discriminant(abs_d: u64) -> bool {
    let r = abs_d.mod_power_of_2(2);
    abs_d >= 3 && (r == 0 || r == 3)
}

// Inputs `(n, d, sqrt_d)` for Cornacchia: for each odd n >= 3, each discriminant -4n < d < 0
// coprime to n, and each square root of d modulo n.
pub fn exhaustive_cornacchia_inputs() -> impl Iterator<Item = (Natural, i64, Natural)> {
    (1u64..).flat_map(|k| {
        let n = (k << 1) + 1;
        let mut out = Vec::new();
        for abs_d in 3..n << 2 {
            if !is_discriminant(abs_d) || !abs_d.coprime_with(n) {
                continue;
            }
            let d_mod_n = (n - abs_d % n) % n;
            for s in 0..n {
                if s * s % n == d_mod_n {
                    out.push((Natural::from(n), -i64::exact_from(abs_d), Natural::from(s)));
                }
            }
        }
        out
    })
}

// Random inputs `(n, d, sqrt_d)` for Cornacchia. Half of them are built from a solution: n = (t^2 +
// |d| v^2) / 4 with sqrt_d = t / v mod n, so that Cornacchia should succeed when n is prime. The
// others take a random odd n, usually advanced to a prime, a random discriminant coprime to n, and
// a square root of d modulo n if there is one, or a random residue otherwise. With `special`, n has
// up to 300 bits rather than up to 130.
pub fn random_cornacchia_inputs(
    seed: Seed,
    special: bool,
) -> impl Iterator<Item = (Natural, i64, Natural)> {
    let mut rs = random_primitive_ints::<u64>(seed);
    let max_bits = if special { 300 } else { 130 };
    core::iter::repeat(()).filter_map(move |()| {
        let abs_d = match rs.next().unwrap() % 4 {
            0 => 3,
            1 => 4,
            _ => 3 + rs.next().unwrap() % 2000,
        };
        if !is_discriminant(abs_d) {
            return None;
        }
        let bits = 2 + rs.next().unwrap() % (max_bits - 1);
        let (n, sqrt_d) = if rs.next().unwrap().even() {
            let t = get_random_natural_with_up_to_bits(&mut rs, bits);
            let v = get_random_natural_with_up_to_bits(&mut rs, bits >> 1) + Natural::ONE;
            let four_n = (&t).square().add_mul(Natural::from(abs_d), (&v).square());
            if !(&four_n).divisible_by_power_of_2(2) {
                return None;
            }
            let n = four_n >> 2u32;
            if n < 3u32 || n.even() {
                return None;
            }
            let v_inverse = (&v).mod_op(&n).mod_inverse(&n)?;
            let sqrt_d = t.mod_op(&n).mod_mul(v_inverse, &n);
            (n, sqrt_d)
        } else {
            let mut n = get_random_natural_with_bits(&mut rs, bits);
            n.set_bit(0);
            if n < 3u32 {
                return None;
            }
            if !rs.next().unwrap().is_multiple_of(4) {
                while !n.is_prime() {
                    n += Natural::TWO;
                }
            }
            if !(&n).coprime_with(Natural::from(abs_d)) {
                return None;
            }
            let sqrt_d = match neg_mod(abs_d, &n).mod_sqrt(&n) {
                Some(s) => s,
                None if n.is_prime() => return None,
                None => get_random_natural_with_up_to_bits(&mut rs, bits).mod_op(&n),
            };
            (n, sqrt_d)
        };
        if !(&n).coprime_with(Natural::from(abs_d)) {
            return None;
        }
        Some((n, -i64::exact_from(abs_d), sqrt_d))
    })
}

// -- Discriminant pool --

// The first k odd primes.
pub fn first_odd_primes(k: usize) -> Vec<u64> {
    u64::primes().skip(1).take(k).collect()
}

// Inputs `(k, dmax, hmax, omax, costmax)` for the discriminant table, built on the first k odd
// primes: small bounds, each with a few prime sets and limits.
pub fn exhaustive_disc_table_inputs() -> impl Iterator<Item = (usize, i64, i64, i64, f64)> {
    (3i64..).flat_map(|dmax| {
        let mut out = Vec::new();
        for k in [0, 1, 2, 5, 30] {
            for (hmax, omax, costmax) in [(400, 16, 20.0), (4, 1, 3.0), (400, 1000, f64::INFINITY)]
            {
                out.push((k, dmax, hmax, omax, costmax));
            }
        }
        out
    })
}

// Random inputs `(k, dmax, hmax, omax, costmax)` for the discriminant table: up to 40 primes, dmax
// up to 20000 (or, with `special`, up to 2^18), and random limits.
pub fn random_disc_table_inputs(
    seed: Seed,
    special: bool,
) -> impl Iterator<Item = (usize, i64, i64, i64, f64)> {
    let mut rs = random_primitive_ints::<u64>(seed);
    let max_d = if special { 1 << 18 } else { 20000 };
    core::iter::repeat(()).map(move |()| {
        let mut r = || rs.next().unwrap();
        let k = usize::exact_from(r() % 41);
        let dmax = i64::exact_from(3 + r() % max_d);
        let hmax = i64::exact_from(1 + r() % 500);
        let omax = i64::exact_from(1 + r() % 20);
        let costmax = match r() % 4 {
            0 => 20.0,
            1 => f64::INFINITY,
            _ => f64::rounding_from(r() % 4000, Nearest).0 / 100.0,
        };
        (k, dmax, hmax, omax, costmax)
    })
}

// Every discriminant with |D| <= 20000 that is smooth over the first 30 odd primes and has class
// number at most 2000, with no limit on its odd part or cost.
fn disc_pool() -> Vec<EcppDisc> {
    disc_table(&first_odd_primes(30), 20000, 2000, i64::MAX, f64::INFINITY)
}

// Inputs `(d, veven, nmodp, bits)` for the cost estimate: each discriminant of the pool, with v
// even and odd, without the residues of n, at a few sizes.
type DiscCostInput = (EcppDisc, bool, Option<[u64; 4]>, i64);

pub fn exhaustive_disc_cost_inputs() -> impl Iterator<Item = DiscCostInput> {
    disc_pool().into_iter().flat_map(|d| {
        let mut out = Vec::new();
        for veven in [true, false] {
            for bits in [4000, 100, 1500, 10000] {
                out.push((d, veven, None, bits));
            }
        }
        out
    })
}

// Random inputs `(d, veven, nmodp, bits)` for the cost estimate: a random discriminant of the pool,
// random v parity, residues of n modulo 5, 7, 11, and 13 (or, a quarter of the time, none), and up
// to 10000 bits; with `special`, the residues are 1 or -1 half of the time.
pub fn random_disc_cost_inputs(
    seed: Seed,
    special: bool,
) -> impl Iterator<Item = (EcppDisc, bool, Option<[u64; 4]>, i64)> {
    let pool = disc_pool();
    let mut rs = random_primitive_ints::<u64>(seed);
    core::iter::repeat(()).map(move |()| {
        let mut r = || rs.next().unwrap();
        let d = pool[usize::exact_from(r() % pool.len() as u64)];
        let veven = r().even();
        let nmodp = if r().divisible_by_power_of_2(2) {
            None
        } else {
            let mut residues = [0; 4];
            for (x, p) in residues.iter_mut().zip([5, 7, 11, 13]) {
                *x = if special && r().even() {
                    if r().even() { 1 } else { p - 1 }
                } else {
                    r() % p
                };
            }
            Some(residues)
        };
        let bits = i64::exact_from(r() % 10001);
        (d, veven, nmodp, bits)
    })
}

// One discriminant as text: (D, h, g, o, q0, [prime indices], cost as the bits of the f64).
pub fn disc_string(d: &EcppDisc) -> String {
    let fac: Vec<String> = d.fac[..d.nfac].iter().map(ToString::to_string).collect();
    alloc::format!(
        "({}, {}, {}, {}, {}, [{}], {:#x})",
        d.d,
        d.h,
        d.g,
        d.o,
        d.q0,
        fac.join(", "),
        d.cost.to_bits()
    )
}

// A summary of a discriminant table, short enough to print: its length, an FNV-1a hash of the
// fields of all its entries (D, h, g, o, q0, nfac, the prime indices, and the bits of the cost, as
// little-endian 64-bit words), and its first 3 entries.
pub fn disc_table_summary(table: &[EcppDisc]) -> String {
    let mut hash: u64 = 0xcbf29ce484222325;
    let mut absorb = |x: u64| {
        for b in x.to_le_bytes() {
            hash ^= u64::from(b);
            hash.wrapping_mul_assign(0x100000001b3);
        }
    };
    for d in table {
        for x in [d.d, d.h, d.g, d.o, d.q0] {
            absorb(u64::wrapping_from(x));
        }
        absorb(u64::exact_from(d.nfac));
        for &f in &d.fac[..d.nfac] {
            absorb(u64::from(f));
        }
        absorb(d.cost.to_bits());
    }
    let first: Vec<String> = table.iter().take(3).map(disc_string).collect();
    alloc::format!("{} {:#018x} [{}]", table.len(), hash, first.join(", "))
}

// Whether 4n = t^2 + |d| v^2 has a solution in nonnegative integers, by trying every v.
pub const fn cornacchia_solvable_naive(n: u64, abs_d: u64) -> bool {
    let four_n = n << 2;
    let mut v = 0;
    while abs_d * v * v <= four_n {
        let r = four_n - abs_d * v * v;
        let t = r.isqrt();
        if t * t == r {
            return true;
        }
        v += 1;
    }
    false
}

// The class number of the discriminant -abs_d: the number of reduced primitive forms (a, b, c) with
// b^2 - 4ac = -abs_d, |b| <= a <= c, and b >= 0 when |b| = a or a = c, counted one by one.
pub fn class_number_naive(abs_d: u64) -> u64 {
    let mut h = 0;
    let mut a = 1;
    while 3 * a * a <= abs_d {
        for b in -i64::exact_from(a)..=i64::exact_from(a) {
            let b2 = b.unsigned_abs() * b.unsigned_abs();
            if !(b2 + abs_d).is_multiple_of(a << 2) {
                continue;
            }
            let c = (b2 + abs_d) / (a << 2);
            if c < a || ((b.unsigned_abs() == a || a == c) && b < 0) {
                continue;
            }
            if a.gcd(b.unsigned_abs()).coprime_with(c) {
                h += 1;
            }
        }
        a += 1;
    }
    h
}

// Whether -abs_d is a fundamental discriminant: abs_d = 3 mod 4 and squarefree, or abs_d = 4m with
// m = 1 or 2 mod 4 and squarefree.
pub fn is_fundamental_discriminant_naive(abs_d: u64) -> bool {
    let squarefree = |m: u64| {
        let mut p = 2;
        while p * p <= m {
            if m.is_multiple_of(p * p) {
                return false;
            }
            p += 1;
        }
        true
    };
    match abs_d % 4 {
        3 => squarefree(abs_d),
        0 => {
            let m = abs_d >> 2;
            (m % 4 == 1 || m % 4 == 2) && squarefree(m)
        }
        _ => false,
    }
}

// -- Class polynomial numerics --

// Inputs (a, b, d, p) for the functions at the CM point tau = (-b + sqrt(d)) / (2a) of a positive
// definite form (a, b, c) of discriminant d = b^2 - 4ac, at precision p.
type CmPointInput = (i64, i64, i64, u64);

// The precisions that the exhaustive inputs cycle through.
const EXHAUSTIVE_PRECS: [u64; 4] = [1, 16, 64, 200];

// Positive definite forms (a, b, c), reduced or not, by increasing a + |b| + c, as (a, b, d).
fn exhaustive_forms() -> impl Iterator<Item = (i64, i64, i64)> {
    (2i64..).flat_map(|s| {
        (1..s).flat_map(move |a| {
            (0..s - a).flat_map(move |abs_b| {
                let c = s - a - abs_b;
                let bs: Vec<i64> = if abs_b == 0 {
                    Vec::from([0])
                } else {
                    Vec::from([abs_b, -abs_b])
                };
                bs.into_iter().filter_map(move |b| {
                    (((a * c) << 2) > b * b).then_some((a, b, b * b - ((a * c) << 2)))
                })
            })
        })
    })
}

// A random positive definite form (a, b, c), as (a, b, d), with a < 2^a_bits and c < 2^c_bits.
fn random_form(rs: &mut RandomPrimitiveInts<u64>, a_bits: u64, c_bits: u64) -> (i64, i64, i64) {
    let a = i64::exact_from(1 + rs.next().unwrap() % u64::power_of_2(a_bits));
    let c = i64::exact_from(1 + rs.next().unwrap() % u64::power_of_2(c_bits));
    // |b| < 2 sqrt(ac)
    let b_max = i64::exact_from((((a * c) << 2) - 1).unsigned_abs().floor_sqrt());
    let b = i64::exact_from(rs.next().unwrap() % ((b_max.unsigned_abs() << 1) + 1)) - b_max;
    (a, b, b * b - ((a * c) << 2))
}

pub fn exhaustive_cm_point_inputs() -> impl Iterator<Item = CmPointInput> {
    exhaustive_forms().flat_map(|(a, b, d)| EXHAUSTIVE_PRECS.into_iter().map(move |p| (a, b, d, p)))
}

pub fn random_cm_point_inputs(seed: Seed, special: bool) -> impl Iterator<Item = CmPointInput> {
    let mut rs = random_primitive_ints::<u64>(seed);
    let (a_bits, c_bits, p_max) = if special {
        (12, 16, 4096)
    } else {
        (8, 12, 512)
    };
    core::iter::repeat(()).map(move |()| {
        let (a, b, d) = random_form(&mut rs, a_bits, c_bits);
        (a, b, d, 1 + rs.next().unwrap() % p_max)
    })
}

// Whether the Weber invariant applies to the discriminant d: 4 | d and |d| / 4 = 1, 2, 3, 5, 6, or
// 7 mod 8.
fn is_weber_discriminant(d: i64) -> bool {
    let abs_d = d.unsigned_abs();
    abs_d.divisible_by_power_of_2(2) && !(abs_d >> 2).divisible_by_power_of_2(2)
}

fn is_primitive_form(a: i64, b: i64, d: i64) -> bool {
    let c = crate::natural::factorization::ecpp::eta::form_c(a, b, d);
    a.unsigned_abs()
        .gcd(b.unsigned_abs())
        .coprime_with(c.unsigned_abs())
}

// Inputs (a, b, d, p) for the Weber value: primitive forms of the discriminants of
// `is_weber_discriminant`.
pub fn exhaustive_weber_value_inputs() -> impl Iterator<Item = CmPointInput> {
    exhaustive_forms()
        .filter(|&(a, b, d)| is_weber_discriminant(d) && is_primitive_form(a, b, d))
        .flat_map(|(a, b, d)| EXHAUSTIVE_PRECS.into_iter().map(move |p| (a, b, d, p)))
}

pub fn random_weber_value_inputs(seed: Seed, special: bool) -> impl Iterator<Item = CmPointInput> {
    random_cm_point_inputs(seed, special)
        .filter(|&(a, b, d, _)| is_weber_discriminant(d) && is_primitive_form(a, b, d))
}

// Inputs (z, p) for the complex exponential: |Re z| < 2^10, |Im z| < 2^11, at precision p.
pub fn exhaustive_complex_exp_inputs() -> impl Iterator<Item = (GaussianInteger, u64)> {
    exhaustive_forms().flat_map(|(a, b, d)| {
        EXHAUSTIVE_PRECS.into_iter().map(move |p| {
            let z = GaussianInteger {
                real: Integer::from(b) << p.saturating_sub(4),
                imaginary: Integer::from(d + a) << p.saturating_sub(4),
            };
            (z, p)
        })
    })
}

pub fn random_complex_exp_inputs(
    seed: Seed,
    special: bool,
) -> impl Iterator<Item = (GaussianInteger, u64)> {
    let mut rs = random_primitive_ints::<u64>(seed);
    let p_max = if special { 4096 } else { 512 };
    core::iter::repeat(()).map(move |()| {
        let p = 1 + rs.next().unwrap() % p_max;
        let mut part = |bits: u64| {
            let x = Integer::from(get_random_natural_with_up_to_bits(&mut rs, bits));
            if rs.next().unwrap().even() { x } else { -x }
        };
        let real = part(p + 10);
        let imaginary = part(p + 11);
        (GaussianInteger { real, imaginary }, p)
    })
}

// Precisions for pi.
pub fn exhaustive_fixed_pi_inputs() -> impl Iterator<Item = u64> {
    0..
}

pub fn random_fixed_pi_inputs(seed: Seed, special: bool) -> impl Iterator<Item = u64> {
    let p_max = if special { 100000 } else { 4096 };
    random_primitive_ints::<u64>(seed).map(move |x| x % p_max)
}

// The larger of the distances between the real parts and between the imaginary parts of x and y, in
// units of the last place.
pub fn complex_ulp_distance(x: &GaussianInteger, y: &GaussianInteger) -> Natural {
    let re = (&x.real - &y.real).unsigned_abs();
    let im = (&x.imaginary - &y.imaginary).unsigned_abs();
    if re >= im { re } else { im }
}

// A summary of an integer polynomial, short enough to print: its degree (-1 for zero) and an FNV-1a
// hash of the decimal strings of its coefficients, in ascending order, each followed by a comma.
pub fn integer_polynomial_summary(p: &crate::integer_polynomial::IntegerPolynomial) -> String {
    use malachite_base::polynomial::Polynomial;
    let mut hash: u64 = 0xcbf29ce484222325;
    for c in p.coefficients_asc() {
        for b in c.to_string().bytes().chain(core::iter::once(b',')) {
            hash ^= u64::from(b);
            hash.wrapping_mul_assign(0x100000001b3);
        }
    }
    let degree = p.degree().map_or(-1, i64::exact_from);
    alloc::format!("{degree} {hash:#018x}")
}

// Discriminants, valid or not, for the Hilbert class polynomial: d = 0, -1, -2, ...
pub fn exhaustive_hilbert_class_poly_inputs() -> impl Iterator<Item = i64> {
    (0i64..).map(|x| -x)
}

pub fn random_hilbert_class_poly_inputs(seed: Seed, special: bool) -> impl Iterator<Item = i64> {
    let max = if special { 50000 } else { 20000 };
    random_primitive_ints::<u64>(seed).map(move |x| -i64::exact_from(1 + x % max))
}

// Inputs (d, pstar, sqrts, n) for the genus factor: a discriminant of the pool with g >= 2 genus
// characters, its p_i^* (and q0), a prime n with all genus characters 1, and square roots of the
// p_i^* modulo n; the root for q0 is 2 sqrt(q0 / 4), as in the prover.
type GenusInput = (i64, Vec<i64>, Vec<Natural>, Natural);

fn genus_input(d: &EcppDisc, primes: &[u64], n: &Natural) -> Option<GenusInput> {
    use malachite_base::num::number_theory::traits::KroneckerSymbol;
    let mut pstar = Vec::new();
    for &i in &d.fac[..d.nfac] {
        let p = i64::exact_from(primes[usize::from(i)]);
        pstar.push(if p.mod_power_of_2(2) == 1 { p } else { -p });
    }
    if d.q0 != 1 {
        pstar.push(d.q0);
    }
    let n_int = Integer::from(n);
    let residue = |x: i64| Natural::exact_from(Integer::from(x).mod_op(&n_int));
    if pstar.len() < 2
        || pstar
            .iter()
            .any(|&ps| Integer::from(ps).kronecker_symbol(&n_int) != 1)
    {
        return None;
    }
    let mut sqrts = Vec::new();
    for &ps in &pstar {
        let s = if ps.unsigned_abs() == 4 || ps.unsigned_abs() == 8 {
            residue(ps >> 2)
                .mod_sqrt(n)?
                .mod_add(residue(ps >> 2).mod_sqrt(n)?, n)
        } else {
            residue(ps).mod_sqrt(n)?
        };
        sqrts.push(s);
    }
    Some((d.d, pstar, sqrts, n.clone()))
}

fn genus_pool() -> Vec<EcppDisc> {
    disc_pool().into_iter().filter(|d| d.g >= 2).collect()
}

pub fn exhaustive_genus_inputs() -> impl Iterator<Item = GenusInput> {
    use malachite_base::num::factorization::traits::IsProbablePrime;
    let primes = first_odd_primes(30);
    genus_pool().into_iter().filter_map(move |d| {
        // the first prime above 2^64 with all genus characters 1
        let mut n = Natural::power_of_2(64) + Natural::ONE;
        for _ in 0..10000 {
            if n.is_probable_prime()
                && let Some(input) = genus_input(&d, &primes, &n)
            {
                return Some(input);
            }
            n += Natural::TWO;
        }
        None
    })
}

pub fn random_genus_inputs(seed: Seed, special: bool) -> impl Iterator<Item = GenusInput> {
    use malachite_base::num::factorization::traits::IsProbablePrime;
    let primes = first_odd_primes(30);
    let pool = genus_pool();
    let mut rs = random_primitive_ints::<u64>(seed);
    let (min_bits, max_bits) = if special { (3, 400) } else { (64, 200) };
    core::iter::repeat(()).filter_map(move |()| {
        let d = &pool[usize::exact_from(rs.next().unwrap() % u64::exact_from(pool.len()))];
        let bits = min_bits + rs.next().unwrap() % (max_bits - min_bits + 1);
        let mut n = get_random_natural_with_bits(&mut rs, bits);
        n.set_bit(0);
        if n < 5u32 || !n.is_probable_prime() {
            return None;
        }
        genus_input(d, &primes, &n)
    })
}

// Negative discriminants, valid (0 or 1 mod 4) or not, for the binary quadratic forms: d = -1, -2,
// ..., or random with |d| up to 20000 (special: up to 2^20).
pub fn exhaustive_form_discriminants() -> impl Iterator<Item = i64> {
    (1i64..).map(|x| -x)
}

pub fn random_form_discriminants(seed: Seed, special: bool) -> impl Iterator<Item = i64> {
    let max = if special { 1 << 20 } else { 20000 };
    random_primitive_ints::<u64>(seed).map(move |x| -i64::exact_from(1 + x % max))
}

// Valid negative discriminants and their reduced forms.
fn valid_discriminants_with_forms(
    ds: impl Iterator<Item = i64>,
) -> impl Iterator<Item = (i64, Vec<(i64, i64, i64)>)> {
    ds.filter(|&d| matches!(d.unsigned_abs().mod_power_of_2(2), 0 | 3))
        .map(|d| {
            (
                d,
                crate::natural::factorization::ecpp::reduced_forms::reduced_forms(d),
            )
        })
}

type Form = (i64, i64, i64);

// Inputs (d, f1, f2) for composition: two reduced forms of a valid discriminant d.
pub fn exhaustive_form_compose_inputs() -> impl Iterator<Item = (i64, Form, Form)> {
    valid_discriminants_with_forms(exhaustive_form_discriminants()).flat_map(|(d, forms)| {
        let k = forms.len().min(4);
        let forms = forms[..k].to_vec();
        (0..k).flat_map(move |i| {
            let forms = forms.clone();
            (0..k).map(move |j| (d, forms[i], forms[j]))
        })
    })
}

pub fn random_form_compose_inputs(
    seed: Seed,
    special: bool,
) -> impl Iterator<Item = (i64, Form, Form)> {
    let mut rs = random_primitive_ints::<u64>(seed.fork("indices"));
    valid_discriminants_with_forms(random_form_discriminants(seed, special)).map(
        move |(d, forms)| {
            let len = u64::exact_from(forms.len());
            let i = usize::exact_from(rs.next().unwrap() % len);
            let j = usize::exact_from(rs.next().unwrap() % len);
            (d, forms[i], forms[j])
        },
    )
}

// Inputs (d, f, e) for powering: a reduced form of a valid discriminant d and an exponent.
pub fn exhaustive_form_pow_inputs() -> impl Iterator<Item = (i64, Form, u64)> {
    valid_discriminants_with_forms(exhaustive_form_discriminants()).flat_map(|(d, forms)| {
        let k = forms.len().min(3);
        let forms = forms[..k].to_vec();
        (0..k).flat_map(move |i| {
            let f = forms[i];
            (0..5u64).map(move |e| (d, f, e))
        })
    })
}

pub fn random_form_pow_inputs(seed: Seed, special: bool) -> impl Iterator<Item = (i64, Form, u64)> {
    let mut rs = random_primitive_ints::<u64>(seed.fork("indices"));
    let e_max = if special { u64::MAX } else { 1000 };
    valid_discriminants_with_forms(random_form_discriminants(seed, special)).map(
        move |(d, forms)| {
            let i = usize::exact_from(rs.next().unwrap() % u64::exact_from(forms.len()));
            let e = rs.next().unwrap() % e_max;
            (d, forms[i], e)
        },
    )
}

// Inputs (d, kummer, force_j) for the class field tower numerics: d = -1, -2, ..., each with the
// four combinations of the flags.
pub fn exhaustive_tower_numerics_inputs() -> impl Iterator<Item = (i64, bool, bool)> {
    (1i64..).flat_map(|x| {
        [(false, false), (true, false), (false, true), (true, true)]
            .map(|(kummer, force_j)| (-x, kummer, force_j))
    })
}

// Whether d is a discriminant with 2 <= h <= 64 whose class group series has a level of degree at
// least 5 above the bottom, so that the tower can carry Kummer data.
fn has_kummer_level(d: i64) -> bool {
    use crate::natural::factorization::ecpp::class_group_series::class_group_series;
    use crate::natural::factorization::ecpp::reduced_forms::reduced_forms;
    let forms = reduced_forms(d);
    if !(2..=64).contains(&forms.len()) {
        return false;
    }
    class_group_series(&forms, d).is_some_and(|(_, degs)| degs[1..].iter().any(|&m| m >= 5))
}

// Random inputs (d, kummer, force_j) for the class field tower numerics: d, valid or not, with |d|
// <= 20000 and random flags; or (special) discriminants with |d| <= 100000 and a level that can
// carry Kummer data (see `has_kummer_level`), with kummer set three times in four.
pub fn random_tower_numerics_inputs(
    seed: Seed,
    special: bool,
) -> impl Iterator<Item = (i64, bool, bool)> {
    use malachite_base::bools::random::random_bools;
    let mut flags = random_bools(seed.fork("flags"));
    let max = if special { 100000 } else { 20000 };
    random_primitive_ints::<u64>(seed)
        .map(move |x| -i64::exact_from(1 + x % max))
        .filter(move |&d| !special || has_kummer_level(d))
        .map(move |d| {
            let kummer = flags.next().unwrap() || (special && flags.next().unwrap());
            (d, kummer, flags.next().unwrap())
        })
}

// A summary of the result of `tower_numerics`, short enough to print: None, or the degrees, the
// invariant, the Kummer flags, and the summaries (`integer_polynomial_summary`) of the polynomials
// of each level: the bottom polynomial at level 0; at a level of degree m the m Hecke numerators
// and V', followed by the Kummer data if the level has it.
pub fn tower_numerics_summary(
    t: &Option<crate::natural::factorization::ecpp::tower_numerics::TowerNumerics>,
) -> String {
    use malachite_base::strings::ToDebugString;
    let Some(t) = t else {
        return "None".to_string();
    };
    let levels: Vec<String> =
        t.w.iter()
            .enumerate()
            .map(|(lev, w)| {
                let n = if lev == 0 || t.kummer[lev] {
                    w.len()
                } else {
                    t.degs[lev] + 1
                };
                let ss: Vec<String> = w[..n].iter().map(integer_polynomial_summary).collect();
                alloc::format!("[{}]", ss.join(", "))
            })
            .collect();
    alloc::format!(
        "degs {}, weber {}, kummer {}, w [{}]",
        t.degs.to_debug_string(),
        t.weber,
        t.kummer.to_debug_string(),
        levels.join(", ")
    )
}

// A random prime with exactly `bits` bits, bits >= 3: a random odd number of that size, advanced by
// 2 until prime (wrapping to the smallest odd number of that size).
fn random_prime_with_bits(rs: &mut RandomPrimitiveInts<u64>, bits: u64) -> Natural {
    let mut n = get_random_natural_with_bits(rs, bits);
    n.set_bit(0);
    loop {
        if n.is_prime() {
            return n;
        }
        n += Natural::TWO;
        if n.significant_bits() > bits {
            n = Natural::power_of_2(bits - 1) + Natural::ONE;
        }
    }
}

// A random prime n = 3^s k + 1 with s >= 1 and about `bits` bits, so that 3^s exactly divides n - 1
// for a random s up to 20.
fn random_prime_with_3_adic_part(rs: &mut RandomPrimitiveInts<u64>, bits: u64) -> Natural {
    loop {
        let s = 1 + rs.next().unwrap() % 20;
        let three_s = Natural::from(3u32).pow(s);
        let k_bits = bits.saturating_sub(three_s.significant_bits()).max(2);
        let mut k = get_random_natural_with_bits(rs, k_bits);
        // k even (n odd) and not divisible by 3
        k.clear_bit(0);
        if (&k).mod_op(Natural::from(3u32)) == 0u32 {
            k += Natural::TWO;
        }
        if k == 0u32 {
            continue;
        }
        let n = Natural::ONE.add_mul(three_s, k);
        if n.is_prime() {
            return n;
        }
    }
}

// The odd primes from 5 on.
fn primes_from_5() -> impl Iterator<Item = Natural> {
    u64::primes().skip(2).map(Natural::from)
}

// Exhaustive inputs (z, n, seed) for `cbrt_mod`: every residue z modulo each prime n >= 5, with
// seed 0.
pub fn exhaustive_cbrt_mod_inputs() -> impl Iterator<Item = (Natural, Natural, u64)> {
    primes_from_5().flat_map(|n| {
        let n_u = u64::exact_from(&n);
        (0..n_u).map(move |z| (Natural::from(z), n.clone(), 0))
    })
}

// Random inputs (z, n, seed) for `cbrt_mod`: a prime n of up to 130 bits (special: up to 300 bits,
// with n = 3^s k + 1 for s up to 20 three times in four), and z a cube w^3 half of the time, a
// random residue otherwise.
pub fn random_cbrt_mod_inputs(
    seed: Seed,
    special: bool,
) -> impl Iterator<Item = (Natural, Natural, u64)> {
    let mut rs = random_primitive_ints::<u64>(seed);
    let max_bits = if special { 300 } else { 130 };
    core::iter::repeat(()).map(move |()| {
        let bits = 3 + rs.next().unwrap() % (max_bits - 2);
        let n = if special && !rs.next().unwrap().divisible_by_power_of_2(2) {
            random_prime_with_3_adic_part(&mut rs, bits)
        } else {
            random_prime_with_bits(&mut rs, bits)
        };
        let w = get_random_natural_with_up_to_bits(&mut rs, bits).mod_op(&n);
        let z = if rs.next().unwrap().even() {
            (&w).mod_square(&n).mod_mul(&w, &n)
        } else {
            w
        };
        (z, n, rs.next().unwrap())
    })
}

// The monic polynomial prod (x - r) over the roots, modulo n.
fn monic_from_roots(roots: &[Natural], n: &Natural) -> NaturalPolynomial {
    NaturalPolynomial::mod_from_roots(roots, n)
}

// The nondecreasing sequences of `len` residues modulo n, in lexicographic order.
fn nondecreasing_tuples(n: u64, len: usize) -> Vec<Vec<u64>> {
    let mut out = Vec::new();
    let mut cur = vec![0u64; len];
    if len == 0 {
        out.push(cur);
        return out;
    }
    loop {
        out.push(cur.clone());
        let mut i = len;
        loop {
            if i == 0 {
                return out;
            }
            i -= 1;
            if cur[i] + 1 < n {
                let v = cur[i] + 1;
                for c in &mut cur[i..] {
                    *c = v;
                }
                break;
            }
        }
    }
}

// Exhaustive inputs (f, n, seed) for `root_radicals`: for each prime n >= 5 and degree 1 to 4,
// every monic polynomial of that degree, with seed 0.
pub fn exhaustive_root_radicals_inputs() -> impl Iterator<Item = (NaturalPolynomial, Natural, u64)>
{
    primes_from_5().flat_map(|n| {
        let n_u = u64::exact_from(&n);
        (1..=4usize).flat_map(move |deg| {
            let n = n.clone();
            let count = n_u.pow(u32::exact_from(deg));
            (0..count).map(move |mut code| {
                let mut cs = Vec::with_capacity(deg + 1);
                for _ in 0..deg {
                    cs.push(Natural::from(code % n_u));
                    code /= n_u;
                }
                cs.push(Natural::ONE);
                (NaturalPolynomial::from_coefficients_asc(cs), n.clone(), 0)
            })
        })
    })
}

// Exhaustive inputs (f, n, seed) for `poly_root`: for each prime n >= 5 and degree 1 to 6, the
// monic polynomials with the roots of each nondecreasing tuple, with seed 0.
pub fn exhaustive_poly_root_inputs() -> impl Iterator<Item = (NaturalPolynomial, Natural, u64)> {
    primes_from_5().flat_map(|n| {
        let n_u = u64::exact_from(&n);
        (1..=6usize).flat_map(move |deg| {
            let n = n.clone();
            nondecreasing_tuples(n_u, deg).into_iter().map(move |rs| {
                let roots: Vec<Natural> = rs.into_iter().map(Natural::from).collect();
                (monic_from_roots(&roots, &n), n.clone(), 0)
            })
        })
    })
}

// Random monic polynomials modulo a random prime n of up to `max_bits` bits, of degree up to
// `max_deg`: with `split`, products of x - r over random roots (special: roots from a set of three,
// so that roots repeat); otherwise, one time in four, random monic polynomials.
fn random_monic_inputs(
    seed: Seed,
    max_bits: u64,
    max_deg: u64,
    special: bool,
    split: bool,
) -> impl Iterator<Item = (NaturalPolynomial, Natural, u64)> {
    let mut rs = random_primitive_ints::<u64>(seed);
    core::iter::repeat(()).map(move |()| {
        let bits = 3 + rs.next().unwrap() % (max_bits - 2);
        let n = random_prime_with_bits(&mut rs, bits);
        let deg = usize::exact_from(rs.next().unwrap() % (max_deg + 1));
        let f = if !split && rs.next().unwrap().divisible_by_power_of_2(2) {
            let mut cs: Vec<Natural> = (0..deg)
                .map(|_| get_random_natural_with_up_to_bits(&mut rs, bits).mod_op(&n))
                .collect();
            cs.push(Natural::ONE);
            NaturalPolynomial::from_coefficients_asc(cs)
        } else {
            let pool: Vec<Natural> = (0..3)
                .map(|_| get_random_natural_with_up_to_bits(&mut rs, bits).mod_op(&n))
                .collect();
            let roots: Vec<Natural> = (0..deg)
                .map(|_| {
                    if special {
                        pool[usize::exact_from(rs.next().unwrap() % 3)].clone()
                    } else {
                        get_random_natural_with_up_to_bits(&mut rs, bits).mod_op(&n)
                    }
                })
                .collect();
            monic_from_roots(&roots, &n)
        };
        (f, n, rs.next().unwrap())
    })
}

// Random inputs (f, n, seed) for `root_radicals`: monic polynomials of degree up to 5 modulo a
// prime of up to 130 bits (special: 300 bits, with repeated roots), mostly split.
pub fn random_root_radicals_inputs(
    seed: Seed,
    special: bool,
) -> impl Iterator<Item = (NaturalPolynomial, Natural, u64)> {
    random_monic_inputs(seed, if special { 300 } else { 130 }, 5, special, false)
}

// Random inputs (f, n, seed) for `poly_root`: split monic polynomials of degree up to 16 modulo a
// prime of up to 130 bits (special: 300 bits, with repeated roots).
pub fn random_poly_root_inputs(
    seed: Seed,
    special: bool,
) -> impl Iterator<Item = (NaturalPolynomial, Natural, u64)> {
    random_monic_inputs(seed, if special { 300 } else { 130 }, 16, special, true)
}

// Exhaustive inputs (z, p, n, seed) for `root_mod_p`: for each prime n >= 5 and each prime p in 3,
// 5, 7, 11, 13 less than n, every residue z modulo n, with seed 0.
pub fn exhaustive_root_mod_p_inputs() -> impl Iterator<Item = (Natural, u64, Natural, u64)> {
    primes_from_5().flat_map(|n| {
        let n_u = u64::exact_from(&n);
        [3u64, 5, 7, 11, 13]
            .into_iter()
            .filter(move |&p| p < n_u)
            .flat_map(move |p| {
                let n = n.clone();
                (0..n_u).map(move |z| (Natural::from(z), p, n.clone(), 0))
            })
    })
}

// A random prime n = p^s k + 1 with 1 <= s <= 10 and about `bits` bits.
fn random_prime_with_p_adic_part(rs: &mut RandomPrimitiveInts<u64>, p: u64, bits: u64) -> Natural {
    loop {
        let s = 1 + rs.next().unwrap() % 10;
        let p_s = Natural::from(p).pow(s);
        let k_bits = bits.saturating_sub(p_s.significant_bits()).max(8);
        let mut k = get_random_natural_with_bits(rs, k_bits);
        k.clear_bit(0);
        if (&k).mod_op(Natural::from(p)) == 0u32 {
            continue;
        }
        let n = Natural::ONE.add_mul(p_s, k);
        if n.is_prime() {
            return n;
        }
    }
}

// Random inputs (z, p, n, seed) for `root_mod_p`: p a prime from 3 to 23, n a prime of up to 130
// bits (special: up to 300 bits, with n = p^s k + 1 three times in four), and z a p-th power half
// of the time, a random residue otherwise.
pub fn random_root_mod_p_inputs(
    seed: Seed,
    special: bool,
) -> impl Iterator<Item = (Natural, u64, Natural, u64)> {
    let mut rs = random_primitive_ints::<u64>(seed);
    let max_bits = if special { 300 } else { 130 };
    core::iter::repeat(()).map(move |()| {
        let p = [3u64, 5, 7, 11, 13, 17, 19, 23][usize::exact_from(rs.next().unwrap() % 8)];
        let bits = 6 + rs.next().unwrap() % (max_bits - 5);
        let n = if special && !rs.next().unwrap().divisible_by_power_of_2(2) {
            random_prime_with_p_adic_part(&mut rs, p, bits)
        } else {
            random_prime_with_bits(&mut rs, bits)
        };
        let w = get_random_natural_with_up_to_bits(&mut rs, bits).mod_op(&n);
        let z = if rs.next().unwrap().even() {
            (&w).mod_pow(Natural::from(p), &n)
        } else {
            w
        };
        (z, p, n, rs.next().unwrap())
    })
}

// The discriminants D = -4m for which Weber's invariant applies (m = 1, 2, 3, 5, 6, 7 mod 8), in
// order of |D|.
fn weber_discriminants() -> impl Iterator<Item = i64> {
    use crate::natural::factorization::ecpp::tower_numerics::weber_ok;
    (1i64..).map(|m| -(m << 2)).filter(|&d| weber_ok(d))
}

// Exhaustive inputs (g, d, n) for `weber_to_j`: for each prime n >= 5 and each of the first 12
// Weber discriminants, every residue g modulo n.
pub fn exhaustive_weber_to_j_inputs() -> impl Iterator<Item = (Natural, i64, Natural)> {
    primes_from_5().flat_map(|n| {
        let n_u = u64::exact_from(&n);
        weber_discriminants().take(12).flat_map(move |d| {
            let n = n.clone();
            (0..n_u).map(move |g| (Natural::from(g), d, n.clone()))
        })
    })
}

// Random inputs (g, d, n) for `weber_to_j`: a Weber discriminant with |D| up to 10^6, a prime n of
// up to 130 bits (special: 300), and a random residue g.
pub fn random_weber_to_j_inputs(
    seed: Seed,
    special: bool,
) -> impl Iterator<Item = (Natural, i64, Natural)> {
    use crate::natural::factorization::ecpp::tower_numerics::weber_ok;
    let mut rs = random_primitive_ints::<u64>(seed);
    let max_bits = if special { 300 } else { 130 };
    core::iter::repeat(()).filter_map(move |()| {
        let d = -i64::exact_from((1 + rs.next().unwrap() % 250000) << 2);
        if !weber_ok(d) {
            return None;
        }
        let bits = 3 + rs.next().unwrap() % (max_bits - 2);
        let n = random_prime_with_bits(&mut rs, bits);
        let g = get_random_natural_with_up_to_bits(&mut rs, bits).mod_op(&n);
        Some((g, d, n))
    })
}

// A prime n = (t^2 + |d| v^2) / 4 with t of `bits` bits and 1 <= v < 2^(bits / 4), so that n splits
// completely in the ring class field of d and H_D splits completely modulo n; with `cond`, n must
// also satisfy it. None if no such prime turns up in 2000 tries.
fn split_prime(
    rs: &mut RandomPrimitiveInts<u64>,
    d: i64,
    bits: u64,
    cond: &dyn Fn(&Natural) -> bool,
) -> Option<Natural> {
    let abs_d = Natural::from(d.unsigned_abs());
    for _ in 0..2000 {
        let t = get_random_natural_with_bits(rs, bits);
        let v = get_random_natural_with_up_to_bits(rs, (bits >> 2).max(1)) + Natural::ONE;
        let x = (&t).square().add_mul(&abs_d, (&v).square());
        if !(&x).divisible_by_power_of_2(2) {
            continue;
        }
        let n = x >> 2u32;
        if n > 3u32 && cond(&n) && n.is_prime() {
            return Some(n);
        }
    }
    None
}

// Exhaustive inputs (d, n, kummer, force_j, seed) for `class_poly_tower_with_flags`: for each
// discriminant d (by |d|), the smallest prime n = s^2 + |d| (the norm of s + sqrt(d)) with s >=
// 2^9, with each of the four flag combinations and seed 0.
pub fn exhaustive_class_poly_tower_inputs() -> impl Iterator<Item = (i64, Natural, bool, bool, u64)>
{
    (3u64..).filter(|&a| is_discriminant(a)).flat_map(|abs_d| {
        let d = -i64::exact_from(abs_d);
        let mut s = 1u64 << 9;
        let n = loop {
            let n = Natural::from(s).square() + Natural::from(abs_d);
            if n.is_prime() {
                break n;
            }
            s += 1;
        };
        [(false, false), (true, false), (false, true), (true, true)]
            .map(move |(k, j)| (d, n.clone(), k, j, 0))
    })
}

// Random inputs (d, n, kummer, force_j, seed) for `class_poly_tower_with_flags`: a discriminant
// with |d| <= 20000 and a prime n = (t^2 + |d| v^2) / 4 of up to about 2 * 130 bits, with random
// flags; or (special) a discriminant with |d| <= 100000 and a level that can carry Kummer data,
// with n = 1 or -1 modulo the degree of such a level half of the time, n of up to about 2 * 150
// bits, and kummer set three times in four.
pub fn random_class_poly_tower_inputs(
    seed: Seed,
    special: bool,
) -> impl Iterator<Item = (i64, Natural, bool, bool, u64)> {
    use crate::natural::factorization::ecpp::class_group_series::class_group_series;
    use crate::natural::factorization::ecpp::reduced_forms::reduced_forms;
    let mut rs = random_primitive_ints::<u64>(seed);
    let max = if special { 100000 } else { 20000 };
    let max_bits = if special { 150 } else { 130 };
    core::iter::repeat(()).filter_map(move |()| {
        let abs_d = 3 + rs.next().unwrap() % (max - 2);
        if !is_discriminant(abs_d) {
            return None;
        }
        let d = -i64::exact_from(abs_d);
        if special && !has_kummer_level(d) {
            return None;
        }
        let bits = 8 + rs.next().unwrap() % (max_bits - 7);
        let n = if special && rs.next().unwrap().even() {
            let forms = reduced_forms(d);
            let degs = class_group_series(&forms, d)?.1;
            let m = Natural::from(u64::exact_from(*degs[1..].iter().find(|&&m| m >= 5)?));
            let sign = rs.next().unwrap().even();
            split_prime(&mut rs, d, bits, &|n: &Natural| {
                let r = n.mod_op(&m);
                if sign {
                    r == 1u32
                } else {
                    r == &m - Natural::ONE
                }
            })?
        } else {
            split_prime(&mut rs, d, bits, &|_| true)?
        };
        let kummer = rs.next().unwrap().even() || (special && rs.next().unwrap().even());
        let force_j = rs.next().unwrap().even();
        Some((d, n, kummer, force_j, rs.next().unwrap()))
    })
}

// The data of a level of the class field tower with Kummer data, reached by the descent modulo n.
pub struct KummerLevel {
    // the level's data (see `TowerNumerics`)
    pub w: Vec<crate::integer_polynomial::IntegerPolynomial>,
    // the level's degree
    pub m: usize,
    // the root found above the level, and 1 / V'(r)
    pub r: Natural,
    pub deninv: Natural,
    // a square root of d modulo n
    pub sqrt_d: Natural,
    // the relative polynomial
    pub f: NaturalPolynomial,
}

// Descends the class field tower of d (with Kummer data and the default invariant) modulo n, as
// `class_poly_tower_with_flags` does but always by `poly_root`, down to the first level with Kummer
// data, and returns that level; None if there is none, or a step fails.
pub fn first_kummer_level(
    d: i64,
    n: &Natural,
    rng: &mut crate::natural::factorization::ecpp::rng::EcppRng,
) -> Option<KummerLevel> {
    use crate::integer::Integer;
    use crate::natural::factorization::ecpp::kummer_descent::eval_integer_poly_mod;
    use crate::natural::factorization::ecpp::mod_n::mod_inverse_nonzero;
    use crate::natural::factorization::ecpp::poly_root::poly_root;
    use crate::natural::factorization::ecpp::tower_numerics::tower_numerics;
    use malachite_base::num::arithmetic::traits::UnsignedAbs;
    let t = tower_numerics(d, true, false)?;
    let sqrt_d = Integer::from(d)
        .mod_op(&Integer::from(n))
        .unsigned_abs()
        .mod_sqrt(n)?;
    let mut r = poly_root(&(&t.w[0][0]).mod_op(n), n, rng)?;
    for lev in 1..t.degs.len() {
        let m = t.degs[lev];
        let w = &t.w[lev];
        let deninv = mod_inverse_nonzero(eval_integer_poly_mod(&w[m], &r, n), n)?;
        let mut cs: Vec<Natural> = (0..m)
            .map(|jj| eval_integer_poly_mod(&w[jj], &r, n).mod_mul(&deninv, n))
            .collect();
        cs.push(Natural::ONE);
        let f = NaturalPolynomial::from_coefficients_asc(cs);
        if t.kummer[lev] {
            return Some(KummerLevel {
                w: w.clone(),
                m,
                r,
                deninv,
                sqrt_d,
                f,
            });
        }
        r = poly_root(&f, n, rng)?;
    }
    None
}

// The candidates of the ECPP prover for a prime n and a discriminant d of the table, filled in as
// the prover fills them: one per curve order m given by Cornacchia's 4n = t^2 + |D| v^2 (n + 1 +-
// t, and also n + 1 +- 2v for D = -4, n + 1 +- (t +- 3v) / 2 for D = -3), with q = m without its
// prime factors below 1000 and the genus data (the p_i^* and q0, and their square roots modulo n;
// the root for q0 is 2 sqrt(q0 / 4)). Empty if D is not a square modulo n or Cornacchia fails.
pub fn ecpp_candidates(
    d: &EcppDisc,
    primes: &[u64],
    n: &Natural,
) -> Vec<crate::natural::factorization::ecpp::candidate::EcppCandidate> {
    use crate::natural::factorization::ecpp::candidate::EcppCandidate;
    use crate::natural::factorization::ecpp::cornacchia::cornacchia;
    use crate::natural::factorization::ecpp::disc_use_tower::disc_use_tower;
    use malachite_base::num::arithmetic::traits::DivExactAssign;
    use malachite_base::num::modular::traits::DivisibleBy;
    let n_int = Integer::from(n);
    let residue = |x: i64| Natural::exact_from(Integer::from(x).mod_op(&n_int));
    let Some(sqrt_d) = residue(d.d).mod_sqrt(n) else {
        return Vec::new();
    };
    let Some((t, v)) = cornacchia(n, d.d, &sqrt_d) else {
        return Vec::new();
    };
    let (t, v) = (Integer::from(t), Integer::from(v));
    let mut traces = vec![t.clone(), -&t];
    if d.d == -4 {
        traces.push(&v << 1u32);
        traces.push(-(&v << 1u32));
    } else if d.d == -3 {
        let u = &v * Integer::from(3u32);
        let s = (&t + &u) >> 1u32;
        let r = (&t - &u) >> 1u32;
        traces.extend([s.clone(), -s, r.clone(), -r]);
    }
    let veven = v.even();
    let mut pstar = Vec::new();
    let mut sqrts = Vec::new();
    for &i in &d.fac[..d.nfac] {
        let p = i64::exact_from(primes[usize::from(i)]);
        let ps = if p.mod_power_of_2(2) == 1 { p } else { -p };
        let Some(s) = residue(ps).mod_sqrt(n) else {
            return Vec::new();
        };
        pstar.push(ps);
        sqrts.push(s);
    }
    if d.q0 != 1 {
        let Some(s) = residue(d.q0 >> 2).mod_sqrt(n) else {
            return Vec::new();
        };
        pstar.push(d.q0);
        sqrts.push((&s).mod_add(&s, n));
    }
    let np1 = Integer::from(n) + Integer::ONE;
    traces
        .into_iter()
        .filter_map(|tr| {
            let m = Natural::try_from(&np1 + tr).ok()?;
            let mut q = m.clone();
            for p in 2u32..1000 {
                let p = Natural::from(p);
                while q > 1u32 && (&q).divisible_by(&p) {
                    q.div_exact_assign(&p);
                }
            }
            Some(EcppCandidate {
                d: d.d,
                h: d.h,
                o: d.o,
                cost: d.cost,
                use_tower: disc_use_tower(d, veven).is_some(),
                d_tower: disc_use_tower(d, veven).unwrap_or(d.d),
                veven,
                g: i64::exact_from(pstar.len()),
                pstar: pstar.clone(),
                sqrts: sqrts.clone(),
                m,
                q,
            })
        })
        .collect()
}

// The discriminants with h <= 200 of the table, from which the curve inputs draw candidates.
fn candidate_disc_pool() -> Vec<EcppDisc> {
    disc_table(&first_odd_primes(30), 20000, 200, i64::MAX, f64::INFINITY)
}

// The smallest prime n = s^2 + |d| (the norm of s + sqrt(d)) with s >= 2^32, for which Cornacchia
// succeeds.
fn norm_prime(d: i64) -> Natural {
    let abs_d = Natural::from(d.unsigned_abs());
    let mut s = Natural::power_of_2(32);
    loop {
        let n = (&s).square() + &abs_d;
        if n.is_prime() {
            return n;
        }
        s += Natural::ONE;
    }
}

// A summary of a candidate as the demos print it and the FLINT oracle reads it: `D, h, o,
// use_tower, d_tower, [pstar], [sqrts], m, q`.
pub fn candidate_string(
    c: &crate::natural::factorization::ecpp::candidate::EcppCandidate,
) -> String {
    use itertools::Itertools;
    alloc::format!(
        "{}, {}, {}, {}, {}, [{}], [{}], {}, {}",
        c.d,
        c.h,
        c.o,
        c.use_tower,
        c.d_tower,
        c.pstar.iter().join(", "),
        c.sqrts.iter().join(", "),
        c.m,
        c.q
    )
}

// The candidate written by `candidate_string`, with cost 0 and veven false (neither is written).
// Panics if the string is not of that form.
pub fn candidate_from_string(
    s: &str,
) -> crate::natural::factorization::ecpp::candidate::EcppCandidate {
    use crate::natural::factorization::ecpp::candidate::EcppCandidate;
    let (head, rest) = s.split_once(", [").unwrap();
    let (pstar, rest) = rest.split_once("], [").unwrap();
    let (sqrts, tail) = rest.split_once("], ").unwrap();
    let head: Vec<&str> = head.split(", ").collect();
    let tail: Vec<&str> = tail.split(", ").collect();
    assert_eq!(head.len(), 5);
    assert_eq!(tail.len(), 2);
    fn list(x: &str) -> Vec<&str> {
        if x.is_empty() {
            Vec::new()
        } else {
            x.split(", ").collect()
        }
    }
    let pstar: Vec<i64> = list(pstar)
        .into_iter()
        .map(|x| x.parse().unwrap())
        .collect();
    let sqrts: Vec<Natural> = list(sqrts)
        .into_iter()
        .map(|x| Natural::from_str(x).unwrap())
        .collect();
    assert_eq!(pstar.len(), sqrts.len());
    EcppCandidate {
        d: head[0].parse().unwrap(),
        h: head[1].parse().unwrap(),
        o: head[2].parse().unwrap(),
        cost: 0.0,
        use_tower: head[3].parse().unwrap(),
        d_tower: head[4].parse().unwrap(),
        veven: false,
        g: i64::exact_from(pstar.len()),
        pstar,
        sqrts,
        m: Natural::from_str(tail[0]).unwrap(),
        q: Natural::from_str(tail[1]).unwrap(),
    }
}

// A random probable prime of the given number of bits (>= 2), for inputs that do not need a proof.
fn random_probable_prime_with_bits(rs: &mut RandomPrimitiveInts<u64>, bits: u64) -> Natural {
    use malachite_base::num::factorization::traits::IsProbablePrime;
    let mut n = get_random_natural_with_bits(rs, bits);
    n.set_bit(0);
    loop {
        if n.is_probable_prime() {
            return n;
        }
        n += Natural::TWO;
        if n.significant_bits() > bits {
            n = Natural::power_of_2(bits - 1) + Natural::ONE;
        }
    }
}

// Exhaustive inputs (j, n) for `curve_from_j`: for each prime n >= 5, every j < n.
pub fn exhaustive_curve_from_j_inputs() -> impl Iterator<Item = (Natural, Natural)> {
    Natural::primes().skip(2).flat_map(|n| {
        let k = u64::exact_from(&n);
        (0..k).map(move |j| (Natural::from(j), n.clone()))
    })
}

// Random inputs (j, n) for `curve_from_j`: a probable prime n of 3 to 300 bits (special: up to 500)
// and a random j < n; one time in eight j = 1728 mod n, and one time in sixteen j = 0.
pub fn random_curve_from_j_inputs(
    seed: Seed,
    special: bool,
) -> impl Iterator<Item = (Natural, Natural)> {
    let mut rs = random_primitive_ints::<u64>(seed);
    let max_bits = if special { 500 } else { 300 };
    core::iter::repeat(()).map(move |()| {
        let bits = 3 + rs.next().unwrap() % (max_bits - 2);
        let n = random_probable_prime_with_bits(&mut rs, bits);
        let j = match rs.next().unwrap() % 16 {
            0 | 1 => Natural::from(1728u32).mod_op(&n),
            2 => Natural::ZERO,
            _ => get_random_natural_with_bits(&mut rs, bits).mod_op(&n),
        };
        (j, n)
    })
}

// Exhaustive inputs (a, b, n, seed) for `random_point`: for each odd prime n, every curve (a, b)
// with a, b < n, with seed 0.
pub fn exhaustive_random_point_inputs() -> impl Iterator<Item = (Natural, Natural, Natural, u64)> {
    Natural::primes().skip(1).flat_map(|n| {
        let k = u64::exact_from(&n);
        (0..k * k).map(move |i| (Natural::from(i / k), Natural::from(i % k), n.clone(), 0))
    })
}

// Random inputs (a, b, n, seed) for `random_point`: an odd probable prime n of 2 to 300 bits
// (special: of 2 to 12 bits, where curves without a point found by the search can occur) and a
// random curve.
pub fn random_random_point_inputs(
    seed: Seed,
    special: bool,
) -> impl Iterator<Item = (Natural, Natural, Natural, u64)> {
    let mut rs = random_primitive_ints::<u64>(seed);
    let max_bits = if special { 12 } else { 300 };
    core::iter::repeat(()).filter_map(move |()| {
        let bits = 2 + rs.next().unwrap() % (max_bits - 1);
        let n = random_probable_prime_with_bits(&mut rs, bits);
        if n == 2u32 {
            return None;
        }
        let a = get_random_natural_with_bits(&mut rs, bits).mod_op(&n);
        let b = get_random_natural_with_bits(&mut rs, bits).mod_op(&n);
        Some((a, b, n, rs.next().unwrap()))
    })
}

// The curves of a candidate as `realise` tries them: (a, b) from a root of the class polynomial
// (the base curves for D = -3 and -4), then each twist by the smallest non-residue g (non-cube for
// D = -3). None if no root was found.
fn candidate_twists(
    c: &crate::natural::factorization::ecpp::candidate::EcppCandidate,
    n: &Natural,
) -> Option<Vec<(Natural, Natural)>> {
    use crate::natural::factorization::ecpp::class_poly_root::class_poly_root;
    use crate::natural::factorization::ecpp::curve_from_j::curve_from_j;
    use crate::natural::factorization::ecpp::rng::EcppRng;
    use malachite_base::num::modular::traits::ModMulAssign;
    use malachite_base::num::number_theory::traits::JacobiSymbol;
    let e3 = (n - Natural::ONE) / Natural::from(3u32);
    let mut g = Natural::TWO;
    while (&g).jacobi_symbol(n) != -1 || (c.d == -3 && (&g).mod_pow(&e3, n) == 1u32) {
        g += Natural::ONE;
    }
    let (mut a, mut b, ntwists) = match c.d {
        -3 => (Natural::ZERO, Natural::ONE, 6),
        -4 => (Natural::ONE, Natural::ZERO, 4),
        _ => {
            let j = class_poly_root(c, n, &mut EcppRng::new(0))?;
            let (a, b) = curve_from_j(&j, n)?;
            (a, b, 2)
        }
    };
    let mut out = Vec::new();
    for twist in 0..ntwists {
        if twist > 0 {
            match c.d {
                -3 => b.mod_mul_assign(&g, n),
                -4 => a.mod_mul_assign(&g, n),
                _ => {
                    let t = (&g).mod_square(n);
                    a.mod_mul_assign(&t, n);
                    b.mod_mul_assign(t.mod_mul(&g, n), n);
                }
            }
        }
        out.push((a.clone(), b.clone()));
    }
    Some(out)
}

// Exhaustive inputs (a, b, q, k, n, seed) for `find_point`: for each discriminant of the pool and
// the prime n = s^2 + |d| (see `norm_prime`), each candidate's curves (see `candidate_twists`; one
// of a pair of twists has order m = k q), with seed 0.
pub fn exhaustive_find_point_inputs()
-> impl Iterator<Item = (Natural, Natural, Natural, Natural, Natural, u64)> {
    candidate_disc_pool().into_iter().flat_map(|d| {
        let n = norm_prime(d.d);
        let mut out = Vec::new();
        for c in ecpp_candidates(&d, &first_odd_primes(30), &n) {
            let k = &c.m / &c.q;
            for (a, b) in candidate_twists(&c, &n).unwrap_or_default() {
                out.push((a, b, c.q.clone(), k.clone(), n.clone(), 0));
            }
        }
        out
    })
}

// Random inputs (a, b, q, k, n, seed) for `find_point`: a random discriminant of the pool, a prime
// n = (t^2 + |d| v^2) / 4 of about 20 to 300 bits (special: 10 to 600), and each curve of a random
// candidate, with random seeds.
pub fn random_find_point_inputs(
    seed: Seed,
    special: bool,
) -> impl Iterator<Item = (Natural, Natural, Natural, Natural, Natural, u64)> {
    let pool = candidate_disc_pool();
    let primes = first_odd_primes(30);
    let mut rs = random_primitive_ints::<u64>(seed);
    let (min_bits, max_bits) = if special { (5, 300) } else { (10, 150) };
    core::iter::repeat(()).flat_map(move |()| {
        let d = &pool[usize::exact_from(rs.next().unwrap() % u64::exact_from(pool.len()))];
        let bits = min_bits + rs.next().unwrap() % (max_bits - min_bits + 1);
        let mut out = Vec::new();
        if let Some(n) = split_prime(&mut rs, d.d, bits, &|_| true) {
            let cs = ecpp_candidates(d, &primes, &n);
            if !cs.is_empty() {
                let c = &cs[usize::exact_from(rs.next().unwrap() % u64::exact_from(cs.len()))];
                let k = &c.m / &c.q;
                for (a, b) in candidate_twists(c, &n).unwrap_or_default() {
                    out.push((a, b, c.q.clone(), k.clone(), n.clone(), rs.next().unwrap()));
                }
            }
        }
        out
    })
}

type CandidateInput = (
    crate::natural::factorization::ecpp::candidate::EcppCandidate,
    Natural,
    u64,
);

// Exhaustive inputs (c, n, seed) for `class_poly_root`: for each discriminant of the pool other
// than -3 and -4 and the prime n = s^2 + |d| (see `norm_prime`), the first candidate as the prover
// fills it and the same with use_tower = false, with seed 0.
pub fn exhaustive_class_poly_root_inputs() -> impl Iterator<Item = CandidateInput> {
    candidate_disc_pool()
        .into_iter()
        .filter(|d| d.d != -3 && d.d != -4)
        .flat_map(|d| {
            let n = norm_prime(d.d);
            let mut out = Vec::new();
            if let Some(c) = ecpp_candidates(&d, &first_odd_primes(30), &n)
                .into_iter()
                .next()
            {
                let mut c2 = c.clone();
                c2.use_tower = false;
                out.push((c, n.clone(), 0));
                if c2.use_tower != out[0].0.use_tower {
                    out.push((c2, n, 0));
                }
            }
            out
        })
}

// Random candidates (c, n, seed): a random discriminant of the pool, a prime n = (t^2 + |d| v^2) /
// 4 of about 20 to 300 bits (special: 10 to 600), and a random candidate (one that can make a valid
// step if `usable`), with use_tower cleared half of the time if special, so that the genus factor
// and H_D are used.
fn random_candidate_inputs(
    seed: Seed,
    special: bool,
    pool: Vec<EcppDisc>,
    usable: bool,
) -> impl Iterator<Item = CandidateInput> {
    let primes = first_odd_primes(30);
    let mut rs = random_primitive_ints::<u64>(seed);
    let (min_bits, max_bits) = if special { (5, 300) } else { (10, 150) };
    core::iter::repeat(()).filter_map(move |()| {
        let d = &pool[usize::exact_from(rs.next().unwrap() % u64::exact_from(pool.len()))];
        let bits = min_bits + rs.next().unwrap() % (max_bits - min_bits + 1);
        let n = split_prime(&mut rs, d.d, bits, &|_| true)?;
        let cs: Vec<_> = ecpp_candidates(d, &primes, &n)
            .into_iter()
            .filter(|c| !usable || candidate_is_usable(c, &n))
            .collect();
        if cs.is_empty() {
            return None;
        }
        let mut c = cs[usize::exact_from(rs.next().unwrap() % u64::exact_from(cs.len()))].clone();
        if special && rs.next().unwrap().even() {
            c.use_tower = false;
        }
        Some((c, n, rs.next().unwrap()))
    })
}

// Random inputs (c, n, seed) for `class_poly_root`: see `random_candidate_inputs`, with
// discriminants other than -3 and -4.
pub fn random_class_poly_root_inputs(
    seed: Seed,
    special: bool,
) -> impl Iterator<Item = CandidateInput> {
    let pool = candidate_disc_pool()
        .into_iter()
        .filter(|d| d.d != -3 && d.d != -4)
        .collect();
    random_candidate_inputs(seed, special, pool, false)
}

// Whether a candidate can make a valid step: m / q > 1 and (floor(sqrt(q)) - 1)^4 > n.
fn candidate_is_usable(
    c: &crate::natural::factorization::ecpp::candidate::EcppCandidate,
    n: &Natural,
) -> bool {
    use malachite_base::num::arithmetic::traits::FloorSqrt;
    if c.q == c.m || c.q < 4u32 {
        return false;
    }
    let s = (&c.q).floor_sqrt() - Natural::ONE;
    s.pow(4) > *n
}

// Exhaustive inputs (c, n, seed) for `realise`: for each discriminant of the pool and the prime n =
// s^2 + |d| (see `norm_prime`), each candidate that can make a valid step (m / q > 1, q large
// enough), with seed 0.
pub fn exhaustive_realise_inputs() -> impl Iterator<Item = CandidateInput> {
    candidate_disc_pool().into_iter().flat_map(|d| {
        let n = norm_prime(d.d);
        ecpp_candidates(&d, &first_odd_primes(30), &n)
            .into_iter()
            .filter(|c| candidate_is_usable(c, &n))
            .map(|c| (c, n.clone(), 0))
            .collect::<Vec<_>>()
    })
}

// Random inputs (c, n, seed) for `realise`: see `random_candidate_inputs`, with candidates that can
// make a valid step.
pub fn random_realise_inputs(seed: Seed, special: bool) -> impl Iterator<Item = CandidateInput> {
    random_candidate_inputs(seed, special, candidate_disc_pool(), true)
}

// Exhaustive inputs (bits) for `ecpp_tune`: 1, 2, 3, ...
pub fn exhaustive_tune_inputs() -> impl Iterator<Item = i64> {
    1i64..
}

// Random inputs (bits) for `ecpp_tune`: up to 20000 bits (special: up to 100000).
pub fn random_tune_inputs(seed: Seed, special: bool) -> impl Iterator<Item = i64> {
    let max = if special { 100000 } else { 20000 };
    random_primitive_ints::<u64>(seed).map(move |x| i64::exact_from(1 + x % max))
}

// Exhaustive inputs (a, n) for `sqrt_mod_shared`: for each odd prime n, every 0 < a < n.
pub fn exhaustive_sqrt_mod_shared_inputs() -> impl Iterator<Item = (Natural, Natural)> {
    Natural::primes().skip(1).flat_map(|n| {
        let k = u64::exact_from(&n);
        (1..k).map(move |a| (Natural::from(a), n.clone()))
    })
}

// Random inputs (a, n) for `sqrt_mod_shared`: an odd probable prime n of 2 to 600 bits and a
// random 0 < a < n, a square half of the time (special: n = 1 mod 2^16 a quarter of the time, so
// that the Tonelli-Shanks loop runs long).
pub fn random_sqrt_mod_shared_inputs(
    seed: Seed,
    special: bool,
) -> impl Iterator<Item = (Natural, Natural)> {
    use malachite_base::num::factorization::traits::IsProbablePrime;
    let mut rs = random_primitive_ints::<u64>(seed);
    core::iter::repeat(()).filter_map(move |()| {
        let bits = 2 + rs.next().unwrap() % 599;
        let n = if special && rs.next().unwrap().mod_power_of_2(2) == 0 && bits > 20 {
            let mut n = (get_random_natural_with_bits(&mut rs, bits - 16) << 16u32) + Natural::ONE;
            loop {
                if n.is_probable_prime() {
                    break n;
                }
                n += Natural::power_of_2(16);
            }
        } else {
            random_probable_prime_with_bits(&mut rs, bits)
        };
        if n == 2u32 {
            return None;
        }
        let mut a = get_random_natural_with_bits(&mut rs, bits).mod_op(&n);
        if a == 0u32 {
            return None;
        }
        if rs.next().unwrap().even() {
            a.mod_square_assign(&n);
        }
        Some((a, n))
    })
}

// Exhaustive inputs (x, ms) for `remainder_tree`: x = 0, 1, 2, ..., each with every list of 1 to 3
// moduli from 1 to 5.
pub fn exhaustive_remainder_tree_inputs() -> impl Iterator<Item = (Natural, Vec<Natural>)> {
    (0u64..).flat_map(|x| {
        let mut out = Vec::new();
        for len in 1..=3u32 {
            for code in 0..5u64.pow(len) {
                let mut c = code;
                let ms = (0..len)
                    .map(|_| {
                        let m = Natural::from(c % 5 + 1);
                        c /= 5;
                        m
                    })
                    .collect();
                out.push((Natural::from(x), ms));
            }
        }
        out
    })
}

// Random inputs (x, ms) for `remainder_tree`: x of up to 3000 bits and 1 to 32 nonzero moduli of
// up to 300 bits (special: x of up to 30000 bits and up to 200 moduli of up to 64 bits, as for
// the primorial and the batch of orders).
pub fn random_remainder_tree_inputs(
    seed: Seed,
    special: bool,
) -> impl Iterator<Item = (Natural, Vec<Natural>)> {
    let mut rs = random_primitive_ints::<u64>(seed);
    let (xbits, len, mbits) = if special {
        (30000, 200, 64)
    } else {
        (3000, 32, 300)
    };
    core::iter::repeat(()).map(move |()| {
        let x_bits = 1 + rs.next().unwrap() % xbits;
        let x = get_random_natural_with_up_to_bits(&mut rs, x_bits);
        let k = 1 + rs.next().unwrap() % len;
        let ms = (0..k)
            .map(|_| {
                let m_bits = 1 + rs.next().unwrap() % mbits;
                get_random_natural_with_up_to_bits(&mut rs, m_bits) + Natural::ONE
            })
            .collect();
        (x, ms)
    })
}

// The first k candidates (D, m, q) of the discriminant search for n, with the context that
// `ecpp_prove` builds for n's size on its first attempt; fewer if the pool is exhausted.
pub fn ecpp_scan_candidates(n: &Natural, k: usize) -> Vec<(i64, Natural, Natural)> {
    use crate::natural::factorization::ecpp::context::EcppContext;
    use crate::natural::factorization::ecpp::scan::EcppScan;
    let mut ctx = EcppContext::for_bits(i64::exact_from(n.significant_bits()), 0, 0);
    let mut scan = EcppScan::new(n, &ctx);
    let mut out = Vec::new();
    for _ in 0..k {
        match scan.next_candidate(&mut ctx) {
            Some(c) => out.push((c.d, c.m, c.q)),
            None => break,
        }
    }
    out
}

// Exhaustive inputs (n, k) for the discriminant search: the probable primes above 2^64, with k =
// 3.
pub fn exhaustive_scan_inputs() -> impl Iterator<Item = (Natural, usize)> {
    use malachite_base::num::factorization::traits::IsProbablePrime;
    let mut n = Natural::power_of_2(64) + Natural::ONE;
    core::iter::repeat(()).map(move |()| {
        while !n.is_probable_prime() {
            n += Natural::TWO;
        }
        let out = (n.clone(), 3);
        n += Natural::TWO;
        out
    })
}

// Random inputs (n, k) for the discriminant search: a probable prime n of 65 to 500 bits
// (special: 65 to 1200 bits, n = 7 mod 8 half of the time, which rules out every D = -4m and
// -8m with m = 3 mod 4) and 1 <= k <= 4.
pub fn random_scan_inputs(seed: Seed, special: bool) -> impl Iterator<Item = (Natural, usize)> {
    use malachite_base::num::factorization::traits::IsProbablePrime;
    let mut rs = random_primitive_ints::<u64>(seed);
    let max_bits = if special { 1200 } else { 500 };
    core::iter::repeat(()).map(move |()| {
        let bits = 65 + rs.next().unwrap() % (max_bits - 64);
        let n = if special && rs.next().unwrap().even() {
            let mut n = get_random_natural_with_bits(&mut rs, bits);
            n |= Natural::from(7u32);
            loop {
                if n.is_probable_prime() {
                    break n;
                }
                n += Natural::from(8u32);
            }
        } else {
            random_probable_prime_with_bits(&mut rs, bits)
        };
        (n, 1 + usize::exact_from(rs.next().unwrap() % 4))
    })
}

// Exhaustive inputs n for `EcppCertificate::prove`, taken in turn from three streams: the naturals
// from 0 (decided without ECPP), the probable primes above 2^64, and the odd numbers above 2^64
// (mostly composite).
pub fn exhaustive_prove_inputs() -> impl Iterator<Item = Natural> {
    use malachite_base::num::factorization::traits::IsProbablePrime;
    let mut small = Natural::ZERO;
    let mut prime = Natural::power_of_2(64) + Natural::ONE;
    let mut odd = Natural::power_of_2(64) + Natural::ONE;
    let mut i = 0u64;
    core::iter::repeat(()).map(move |()| {
        i += 1;
        match i % 3 {
            1 => {
                let out = small.clone();
                small += Natural::ONE;
                out
            }
            2 => {
                while !prime.is_probable_prime() {
                    prime += Natural::TWO;
                }
                let out = prime.clone();
                prime += Natural::TWO;
                out
            }
            _ => {
                let out = odd.clone();
                odd += Natural::TWO;
                out
            }
        }
    })
}

// Random inputs n for `EcppCertificate::prove`: half of the time a probable prime of 65 to 300
// bits, otherwise a random number of up to 300 bits or a product of two random probable primes of
// at least 33 bits (composite with no small factor). Special: probable primes of up to 700 bits,
// n = 7 mod 8 half of the time (fewer usable discriminants), and products of two probable primes
// of equal size.
pub fn random_prove_inputs(seed: Seed, special: bool) -> impl Iterator<Item = Natural> {
    use malachite_base::num::factorization::traits::IsProbablePrime;
    let mut rs = random_primitive_ints::<u64>(seed);
    let max_bits = if special { 700 } else { 300 };
    core::iter::repeat(()).map(move |()| match rs.next().unwrap() % 4 {
        0 | 1 => {
            let bits = 65 + rs.next().unwrap() % (max_bits - 64);
            if special && rs.next().unwrap().even() {
                let mut n = get_random_natural_with_bits(&mut rs, bits);
                n |= Natural::from(7u32);
                loop {
                    if n.is_probable_prime() {
                        break n;
                    }
                    n += Natural::from(8u32);
                }
            } else {
                random_probable_prime_with_bits(&mut rs, bits)
            }
        }
        2 if !special => {
            let bits = rs.next().unwrap() % (max_bits + 1);
            get_random_natural_with_up_to_bits(&mut rs, bits)
        }
        _ => {
            let half = max_bits >> 1;
            let p_bits = 33 + rs.next().unwrap() % (half - 32);
            let q_bits = if special {
                p_bits
            } else {
                33 + rs.next().unwrap() % (half - 32)
            };
            random_probable_prime_with_bits(&mut rs, p_bits)
                * random_probable_prime_with_bits(&mut rs, q_bits)
        }
    })
}
