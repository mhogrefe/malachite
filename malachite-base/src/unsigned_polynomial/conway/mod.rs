// Copyright © 2026 Mikhail Hogrefe
//
// Uses code adopted from the FLINT Library.
//
//      Copyright © 2024 Albin Ahlbäck
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::num::conversion::traits::ExactFrom;
use alloc::vec;
use alloc::vec::Vec;
use data::*;

/// The tables of Conway polynomials.
mod data;

// The index of `prime` in a zero-terminated list of primes, or `None` if it is not there.
fn find_prime<T: Copy + Into<u64>>(primes: &[T], prime: u64) -> Option<usize> {
    primes
        .iter()
        .take_while(|&&p| p.into() != 0)
        .position(|&p| p.into() == prime)
}

// For primes less than 260. The primes are stored offset by 2, so that 257 fits in a byte; the
// degrees present for each prime are stored in increasing order, starting with 1, one prime after
// another; and the coefficients below the leading one that are not all zero at the top are stored
// one polynomial after another, with their numbers in `NUMNTCOEFFS0`.
//
// This is equivalent to `conway_polynomial_lt_260` from `nmod_poly/conway.c`, FLINT 3.7.0-dev.
fn conway_polynomial_lt_260(prime: u64, deg: u64) -> Option<Vec<u64>> {
    let prime = prime - 2;
    // The first offset prime is 0, so it is checked before the terminating 0 is looked for.
    let ix = if u64::from(CP_PRIMES0[0]) == prime {
        0
    } else {
        let mut ix = 0;
        loop {
            ix += 1;
            if u64::from(CP_PRIMES0[ix]) == prime {
                break ix;
            } else if CP_PRIMES0[ix] == 0 {
                return None;
            }
        }
    };
    // Skip the degrees of the earlier primes.
    let mut kx = 0;
    for _ in 0..ix {
        while CP_DEGREES0[kx] < CP_DEGREES0[kx + 1] {
            kx += 1;
        }
        kx += 1;
    }
    if deg != 1 {
        loop {
            kx += 1;
            let d = u64::from(CP_DEGREES0[kx]);
            // d == 1 means that the next prime has been reached, and d == 0 that the list has
            // ended.
            if !(d < deg && d != 1 && d != 0) {
                break;
            }
        }
    }
    if u64::from(CP_DEGREES0[kx]) != deg {
        return None;
    }
    let sum: usize = NUMNTCOEFFS0[..kx].iter().map(|&c| usize::from(c)).sum();
    let numnt = usize::from(NUMNTCOEFFS0[kx]);
    let mut op = vec![0; usize::exact_from(deg) + 1];
    op[usize::exact_from(deg)] = 1;
    for (o, &c) in op.iter_mut().zip(&NTCOEFFS0[sum..sum + numnt]) {
        *o = u64::from(c);
    }
    Some(op)
}

// The coefficients of a polynomial of degree `deg` from a table that stores, for each prime, the
// constant coefficient (the same for every degree of the same parity) and a few others, in a list
// of small coefficients and a list of large ones. `places[d - 1]` lists, for degree d, where each
// of the coefficients of x^0, x^1, ... comes from, as (true, i) for the i-th large coefficient and
// (false, i) for the i-th small one; the other coefficients below the leading one are 0.
fn table_polynomial<S: Copy + Into<u64>, B: Copy + Into<u64>>(
    deg: u64,
    small: &[S],
    large: &[B],
    places: &[(bool, usize)],
) -> Vec<u64> {
    let d = usize::exact_from(deg);
    let mut op = vec![0; d + 1];
    op[d] = 1;
    for (o, &(is_large, i)) in op.iter_mut().zip(places) {
        *o = if is_large {
            large[i].into()
        } else {
            small[i].into()
        };
    }
    op
}

// Where the coefficients of each degree come from, in the tables for primes from 260 to 1000; see
// `table_polynomial`.
const L: bool = true;
const S: bool = false;

// This is equivalent to `conway_polynomial_lt_300` from `nmod_poly/conway.c`, FLINT 3.7.0-dev.
fn conway_polynomial_lt_300(prime: u64, deg: u64) -> Option<Vec<u64>> {
    if deg > 12 {
        return None;
    }
    let ix = find_prime(&CP_PRIMES1, prime)?;
    let ap = &CP_SM_COEFFS1[23 * ix..];
    let bp = &CP_MD_COEFFS1[11 * ix..];
    let places: &[(bool, usize)] = match deg {
        1 => &[(L, 0)],
        2 => &[(S, 0), (L, 1)],
        3 => &[(L, 0), (S, 1)],
        4 => &[(S, 0), (L, 2), (S, 2)],
        5 => &[(L, 0), (S, 3)],
        6 => &[(S, 0), (L, 3), (S, 4), (S, 5), (S, 6)],
        7 => &[(L, 0), (S, 7)],
        8 => &[(S, 0), (S, 8), (L, 4), (S, 9), (S, 10)],
        9 => &[(L, 0), (L, 5), (L, 6), (S, 11)],
        10 => &[(S, 0), (L, 7), (S, 12), (L, 8), (S, 13), (L, 9), (S, 14)],
        11 => &[(L, 0), (S, 15)],
        12 => &[(S, 0), (S, 16), (L, 10), (S, 17), (S, 18), (S, 19), (S, 20), (S, 21), (S, 22)],
        _ => unreachable!(),
    };
    Some(table_polynomial(deg, ap, bp, places))
}

// This is equivalent to `conway_polynomial_lt_1000` from `nmod_poly/conway.c`, FLINT 3.7.0-dev.
fn conway_polynomial_lt_1000(prime: u64, deg: u64) -> Option<Vec<u64>> {
    if deg > 9 {
        return None;
    }
    let ix = find_prime(&CP_PRIMES2, prime)?;
    let ap = &CP_SM_COEFFS2[ix << 3..];
    let bp = &CP_MD_COEFFS2[11 * ix..];
    let places: &[(bool, usize)] = match deg {
        1 => &[(L, 0)],
        2 => &[(S, 0), (L, 1)],
        3 => &[(L, 0), (S, 1)],
        4 => &[(S, 0), (L, 2), (S, 2)],
        5 => &[(L, 0), (S, 3)],
        6 => &[(S, 0), (L, 3), (L, 4), (L, 5), (S, 4)],
        7 => &[(L, 0), (S, 5)],
        8 => &[(S, 0), (L, 6), (L, 7), (L, 8), (S, 6)],
        9 => &[(L, 0), (L, 9), (L, 10), (S, 7)],
        _ => unreachable!(),
    };
    Some(table_polynomial(deg, ap, bp, places))
}

// This is equivalent to `conway_polynomial_lt_3371` from `nmod_poly/conway.c`, FLINT 3.7.0-dev.
fn conway_polynomial_lt_3371(prime: u64, deg: u64) -> Option<Vec<u64>> {
    if deg > 9 || deg == 8 || deg > 6 && [2689, 2797, 2833, 3019, 3163, 3209, 3331].contains(&prime)
    {
        return None;
    }
    let ix = find_prime(&CP_PRIMES3, prime)?;
    let ap = &CP_SM_COEFFS3[7 * ix..];
    let bp = &CP_MD_COEFFS3[ix << 3..];
    let places: &[(bool, usize)] = match deg {
        1 => &[(L, 0)],
        2 => &[(S, 0), (L, 1)],
        3 => &[(L, 0), (S, 1)],
        4 => &[(S, 0), (L, 2), (S, 2)],
        5 => &[(L, 0), (S, 3)],
        6 => &[(S, 0), (L, 3), (L, 4), (L, 5), (S, 4)],
        7 => &[(L, 0), (S, 5)],
        9 => &[(L, 0), (L, 6), (L, 7), (S, 6)],
        _ => unreachable!(),
    };
    Some(table_polynomial(deg, ap, bp, places))
}

// This is equivalent to `conway_polynomial_lt_11000` from `nmod_poly/conway.c`, FLINT 3.7.0-dev.
fn conway_polynomial_lt_11000(prime: u64, deg: u64) -> Option<Vec<u64>> {
    if deg > 6 {
        return None;
    }
    let ix = find_prime(&CP_PRIMES4, prime)?;
    let ap = &CP_SM_COEFFS4[5 * ix..];
    let bp = &CP_MD_COEFFS4[6 * ix..];
    let places: &[(bool, usize)] = match deg {
        1 => &[(L, 0)],
        2 => &[(S, 0), (L, 1)],
        3 => &[(L, 0), (S, 1)],
        4 => &[(S, 0), (L, 2), (S, 2)],
        5 => &[(L, 0), (S, 3)],
        6 => &[(S, 0), (L, 3), (L, 4), (L, 5), (S, 4)],
        _ => unreachable!(),
    };
    Some(table_polynomial(deg, ap, bp, places))
}

// This is equivalent to `conway_polynomial_lt_65536` from `nmod_poly/conway.c`, FLINT 3.7.0-dev.
fn conway_polynomial_lt_65536(prime: u64, deg: u64) -> Option<Vec<u64>> {
    if deg > 4 {
        return None;
    }
    let ix = find_prime(&CP_PRIMES5, prime)?;
    let ap = &CP_SM_COEFFS5[3 * ix..];
    let bp = &CP_MD_COEFFS5[3 * ix..];
    let places: &[(bool, usize)] = match deg {
        1 => &[(L, 0)],
        2 => &[(S, 0), (L, 1)],
        3 => &[(L, 0), (S, 1)],
        4 => &[(S, 0), (L, 2), (S, 2)],
        _ => unreachable!(),
    };
    Some(table_polynomial(deg, ap, bp, places))
}

// For primes from 2^16 to 109988, only degree 4 is stored; the primes are stored offset by 2^16.
//
// This is equivalent to `conway_polynomial_lt_109988` from `nmod_poly/conway.c`, FLINT 3.7.0-dev.
fn conway_polynomial_lt_109988(prime: u64, deg: u64) -> Option<Vec<u64>> {
    if deg != 4 {
        return None;
    }
    let ix = find_prime(&CP_PRIMES6, prime - (1 << 16))?;
    let ap = &CP_SM_COEFFS6[ix << 1..];
    let bp = &CP_LG_COEFFS6[ix..];
    Some(vec![
        u64::from(ap[0]),
        u64::from(bp[0]),
        u64::from(ap[1]),
        0,
        1,
    ])
}

/// The coefficients of the Conway polynomial of degree `deg` over the integers modulo the prime
/// `prime`, from the constant coefficient up, if it is in FLINT's table, which has those of Frank
/// Lübeck's table for primes less than 109988.
///
/// This is not part of the public API; it is public so that `malachite-nz` can construct Hadamard
/// matrices over fields of prime-power order.
///
/// This is equivalent to `_nmod_poly_conway` from `nmod_poly/conway.c`, FLINT 3.7.0-dev.
#[doc(hidden)]
pub fn conway_polynomial(prime: u64, deg: u64) -> Option<Vec<u64>> {
    if deg == 0 || prime < 2 {
        None
    } else if prime < 260 {
        conway_polynomial_lt_260(prime, deg)
    } else if prime.is_multiple_of(2) {
        None
    } else if prime < 300 {
        conway_polynomial_lt_300(prime, deg)
    } else if prime < 1000 {
        conway_polynomial_lt_1000(prime, deg)
    } else if prime < 3371 {
        conway_polynomial_lt_3371(prime, deg)
    } else if prime < 11000 {
        conway_polynomial_lt_11000(prime, deg)
    } else if prime < 65536 {
        conway_polynomial_lt_65536(prime, deg)
    } else if prime < 109988 {
        conway_polynomial_lt_109988(prime, deg)
    } else {
        None
    }
}
