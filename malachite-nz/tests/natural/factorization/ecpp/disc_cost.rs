// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::oracle_row;
use malachite_nz::natural::factorization::ecpp::disc::EcppDisc;
use malachite_nz::natural::factorization::ecpp::disc_cost::{disc_cost, disc_cost_n};
use malachite_nz::test_util::generators::ecpp_disc_cost_gen;

// A discriminant with the fields that the cost reads; the others are irrelevant to it.
const fn disc(d: i64, h: i64, o: i64) -> EcppDisc {
    EcppDisc {
        d,
        h,
        g: 0,
        o,
        q0: 0,
        nfac: 0,
        fac: [0; 8],
        cost: 0.0,
    }
}

#[test]
fn test_disc_cost_n() {
    let test = |d, h, o, veven: bool, nmodp: Option<[u64; 4]>, bits, out: u64| {
        let cost = disc_cost_n(&disc(d, h, o), veven, nmodp.as_ref(), bits);
        oracle_row!(
            "flint",
            "ecpp_disc_cost_n",
            "ecpp_disc_cost_n({d}, {h}, {o}, {}, {}, {bits}) = {:#x}",
            u8::from(veven),
            nmodp.map_or("NULL".to_string(), |r| format!("{r:?}")),
            cost.to_bits()
        );
        assert_eq!(cost.to_bits(), out);
    };
    // - 1 <= numfac <= 500
    // - abs_d.odd() && veven
    // - d.d == -3
    // - h == 1
    test(-3, 1, 1, true, None, 4000, 0x4012000000000000);
    // - bits < 200
    // - numfac > 500
    test(-3, 1, 1, true, None, 100, 0x4012000000000000);
    test(-3, 1, 1, true, None, 1500, 0x4012000000000000);
    // - numfac < 1
    test(-3, 1, 1, true, None, 10000, 0x4012000000000000);
    // - abs_d.odd() && !veven
    test(-3, 1, 1, false, None, 4000, 0x4012000000000000);
    test(-3, 1, 1, false, None, 100, 0x4012000000000000);
    test(-3, 1, 1, false, None, 1500, 0x4012000000000000);
    test(-3, 1, 1, false, None, 10000, 0x4012000000000000);
    // - abs_d.divisible_by_power_of_2(2) && m_8 != 4 && m_8 != 0
    // - d.d == -4
    test(-4, 1, 1, true, None, 4000, 0x400c000000000000);
    test(-4, 1, 1, true, None, 100, 0x400c000000000000);
    test(-4, 1, 1, true, None, 1500, 0x400c000000000000);
    test(-4, 1, 1, true, None, 10000, 0x400c000000000000);
    test(-4, 1, 1, false, None, 4000, 0x400c000000000000);
    test(-4, 1, 1, false, None, 100, 0x400c000000000000);
    test(-4, 1, 1, false, None, 1500, 0x400c000000000000);
    test(-4, 1, 1, false, None, 10000, 0x400c000000000000);
    // - d.d != -3 && d.d != -4
    test(-7, 1, 1, true, None, 4000, 0x3ff8000000000000);
    test(-7, 1, 1, true, None, 100, 0x3ff8000000000000);
    test(-7, 1, 1, true, None, 1500, 0x3ff8000000000000);
    test(-7, 1, 1, true, None, 10000, 0x3ff8000000000000);
    test(-7, 1, 1, false, None, 4000, 0x3ff8000000000000);
    test(-7, 1, 1, false, None, 100, 0x3ff8000000000000);
    test(-7, 1, 1, false, None, 1500, 0x3ff8000000000000);
    test(-7, 1, 1, false, None, 10000, 0x3ff8000000000000);
    test(-8, 1, 1, true, None, 4000, 0x3ff8000000000000);
    test(-8, 1, 1, true, None, 100, 0x3ff8000000000000);
    test(-8, 1, 1, true, None, 1500, 0x3ff8000000000000);
    test(-8, 1, 1, true, None, 10000, 0x3ff8000000000000);
    test(-8, 1, 1, false, None, 4000, 0x3ff8000000000000);
    test(-8, 1, 1, false, None, 100, 0x3ff8000000000000);
    test(-8, 1, 1, false, None, 1500, 0x3ff8000000000000);
    test(-8, 1, 1, false, None, 10000, 0x3ff8000000000000);
    test(-11, 1, 1, true, None, 4000, 0x3ff8000000000000);
    test(-11, 1, 1, true, None, 100, 0x3ff8000000000000);
    test(-11, 1, 1, true, None, 1500, 0x3ff8000000000000);
    test(-11, 1, 1, true, None, 10000, 0x3ff8000000000000);
    test(-11, 1, 1, false, None, 4000, 0x3ff8000000000000);
    test(-11, 1, 1, false, None, 100, 0x3ff8000000000000);
    test(-11, 1, 1, false, None, 1500, 0x3ff8000000000000);
    test(-11, 1, 1, false, None, 10000, 0x3ff8000000000000);
    // - d.o > 4
    // - !weber && h <= 48
    // - p == 2
    // - p == 5
    // - bits >= ECPP_KUMMER_BITS && r != 1 && r != p - 1
    // - genus < cost
    test(
        -14691,
        40,
        10,
        false,
        Some([3, 1, 7, 9]),
        6106,
        0x4033800000000000,
    );
    // - weber
    // - p == 7
    // - nmodp is None
    // - genus >= cost
    test(-4628, 28, 7, false, None, 9643, 0x4023e147ae147ae2);
    // - !weber && h > 48
    // - p == 3
    test(
        -18183,
        72,
        9,
        false,
        Some([0, 5, 10, 9]),
        9100,
        0x4032199999999999,
    );
    test(-7455, 56, 7, false, None, 3374, 0x402e999999999999);
    // - weber && abs_d.odd() && abs_d.mod_power_of_2(3) == 3
    // - d.o <= 4
    test(
        -11571,
        32,
        4,
        true,
        Some([1, 5, 3, 3]),
        3876,
        0x400599999999999a,
    );
    // - bits >= ECPP_KUMMER_BITS && r == 1
    test(
        -8319,
        80,
        20,
        false,
        Some([1, 2, 10, 5]),
        2658,
        0x4040c00000000000,
    );
    test(
        -152,
        6,
        3,
        false,
        Some([4, 1, 3, 10]),
        5131,
        0x4003333333333333,
    );
    test(
        -9455,
        120,
        30,
        false,
        Some([2, 4, 8, 9]),
        3284,
        0x4047c00000000000,
    );
    test(
        -5848,
        16,
        4,
        false,
        Some([0, 6, 9, 5]),
        2700,
        0x400599999999999a,
    );
    // - bits >= ECPP_KUMMER_BITS && r == p - 1
    test(
        -12264,
        40,
        5,
        true,
        Some([1, 5, 8, 1]),
        3189,
        0x40164067984cbcd5,
    );
    test(
        -1003,
        4,
        2,
        false,
        Some([4, 3, 0, 7]),
        9023,
        0x4000cccccccccccd,
    );
    test(
        -3480,
        16,
        2,
        false,
        Some([0, 4, 10, 12]),
        9491,
        0x4000cccccccccccd,
    );
    // - bits < ECPP_KUMMER_BITS
    test(
        -11960,
        40,
        5,
        true,
        Some([1, 4, 0, 12]),
        1267,
        0x4029000000000000,
    );
    // - weber && abs_d.odd() && abs_d.mod_power_of_2(3) != 3
    // - p == 13
    test(
        -6319,
        52,
        26,
        true,
        Some([2, 6, 6, 0]),
        8298,
        0x4044f33333333333,
    );
    test(
        -91,
        2,
        1,
        true,
        Some([1, 2, 9, 5]),
        6370,
        0x3ffccccccccccccd,
    );
    test(
        -15515,
        32,
        8,
        true,
        Some([2, 0, 3, 8]),
        6428,
        0x401d851eb851eb84,
    );
    test(
        -3135,
        40,
        5,
        true,
        Some([2, 3, 10, 8]),
        6236,
        0x4023333333333333,
    );
    test(-3835, 12, 3, true, None, 934, 0x4003333333333333);
    test(-15035, 32, 8, true, None, 5954, 0x401d851eb851eb84);
    test(
        -259,
        4,
        2,
        true,
        Some([3, 0, 2, 0]),
        705,
        0x4000cccccccccccd,
    );
    test(
        -14691,
        40,
        10,
        false,
        Some([0, 6, 1, 10]),
        9643,
        0x4033800000000000,
    );
    test(
        -18183,
        72,
        9,
        false,
        Some([4, 2, 9, 6]),
        3374,
        0x4032199999999999,
    );
    test(
        -11571,
        32,
        4,
        true,
        Some([4, 0, 10, 3]),
        2293,
        0x400599999999999a,
    );
    test(-10807, 48, 24, true, None, 2658, 0x4020bc28dc9a6754);
    test(
        -152,
        6,
        3,
        false,
        Some([0, 6, 5, 8]),
        4097,
        0x4003333333333333,
    );
    test(
        -13079,
        156,
        39,
        false,
        Some([3, 1, 10, 1]),
        2700,
        0x404e0ccccccccccc,
    );
    test(
        -12264,
        40,
        5,
        true,
        Some([4, 6, 10, 4]),
        4827,
        0x4012666666666666,
    );
    test(
        -2759,
        54,
        27,
        false,
        Some([4, 0, 2, 12]),
        9491,
        0x4045a66666666666,
    );
    test(
        -11960,
        40,
        5,
        true,
        Some([4, 5, 10, 1]),
        8913,
        0x4012666666666666,
    );
    test(
        -1131,
        8,
        2,
        false,
        Some([4, 1, 1, 5]),
        6370,
        0x4000cccccccccccd,
    );
    test(
        -15515,
        32,
        8,
        true,
        Some([4, 2, 1, 12]),
        2081,
        0x4030b33333333333,
    );
    test(-13528, 20, 5, true, None, 6236, 0x4018cccccccccccc);
    // - p == 11
    test(-623, 22, 11, true, None, 4000, 0x4034e66666666666);
    // - p > 13
    test(-1079, 34, 17, true, None, 4000, 0x403d4ccccccccccc);
    // - abs_d.divisible_by_power_of_2(2) && m_8 == 4 (D not fundamental)
    test(-16, 2, 1, true, None, 4000, 0x3ffccccccccccccd);
    // - abs_d.divisible_by_power_of_2(2) && m_8 == 0 (D not fundamental)
    test(-32, 4, 1, false, None, 4000, 0x3ffccccccccccccd);
}

#[test]
fn disc_cost_properties() {
    ecpp_disc_cost_gen().test_properties(|(d, veven, nmodp, bits)| {
        let cost = disc_cost_n(&d, veven, nmodp.as_ref(), bits);
        assert!(cost > 0.0);
        // a class number of 1 costs only the twists
        if d.h == 1 {
            assert_eq!(
                cost,
                match d.d {
                    -3 => 4.5,
                    -4 => 3.5,
                    _ => 1.5,
                }
            );
        }
        // sizes below 200 bits count as 200
        if bits < 200 {
            assert_eq!(cost, disc_cost_n(&d, veven, nmodp.as_ref(), 200));
        }
        // without the residues of n, the size of n matters only through the class polynomial
        // numerics, which are no cheaper for a larger n
        if nmodp.is_none() && bits >= 200 {
            assert!(disc_cost_n(&d, veven, None, bits + 1) <= cost);
        }
        assert_eq!(disc_cost(&d), disc_cost_n(&d, true, None, 4000));
    });
}
