// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::oracle_row;
use malachite_nz::natural::factorization::ecpp::disc::EcppDisc;
use malachite_nz::natural::factorization::ecpp::disc_cost::disc_cost;
use malachite_nz::natural::factorization::ecpp::disc_table::disc_table;
use malachite_nz::test_util::generators::ecpp_disc_table_gen;
use malachite_nz::test_util::natural::factorization::ecpp::{
    class_number_naive, disc_table_summary, first_odd_primes, is_fundamental_discriminant_naive,
};

#[test]
fn test_disc_table() {
    let test = |k, dmax, hmax, omax, costmax: f64, out| {
        let summary =
            disc_table_summary(&disc_table(&first_odd_primes(k), dmax, hmax, omax, costmax));
        oracle_row!(
            "flint",
            "ecpp_disc_table",
            "ecpp_disc_table({k}, {dmax}, {hmax}, {omax}, {costmax}) = {summary}"
        );
        assert_eq!(summary, out);
    };
    // - d0 >= hi (b = 0 or b = a)
    // - d0 >= hi (0 < b < a)
    // - rem[i] != 1
    test(0, 3, 400, 16, 20.0, "0 0xcbf29ce484222325 []");
    // - hd == 0
    // - d % 4 == 3
    // - d.divisible_by_power_of_2(2) && ((d >> 2) % 4 == 1 || (d >> 2) % 4 == 2)
    // - m.odd() with 4 | d
    // - p % 4 == 3
    // - entry.q0 == 1
    // - entry.q0 != 1
    // - entry.q0 == -4
    // - entry.o <= omax
    // - wa != wb
    test(
        2,
        5,
        4,
        1,
        3.0,
        "2 0x3c3e5786d3f90af1 [(-3, 1, 1, 1, 1, [0], 0x4012000000000000), (-4, 1, 1, 1, -4, [], 0x\
        400c000000000000)]",
    );
    test(
        30,
        7,
        400,
        1000,
        f64::INFINITY,
        "3 0xa4788ffc62dba7d9 [(-3, 1, 1, 1, 1, [0], 0x4012000000000000), (-4, 1, 1, 1, -4, [], 0x\
        400c000000000000), (-7, 1, 1, 1, 1, [2], 0x3ff8000000000000)]",
    );
    // - m.even()
    // - entry.q0 == -8
    test(
        2,
        10,
        400,
        16,
        20.0,
        "3 0xb9706a076b0f3075 [(-3, 1, 1, 1, 1, [0], 0x4012000000000000), (-4, 1, 1, 1, -4, [], 0x\
        400c000000000000), (-8, 1, 1, 1, -8, [], 0x3ff8000000000000)]",
    );
    // - D not fundamental
    // - wa == wb && a.o == b.o && a.cost == b.cost
    test(
        30,
        12,
        4,
        1,
        3.0,
        "5 0x61b742b6af06cda8 [(-3, 1, 1, 1, 1, [0], 0x4012000000000000), (-4, 1, 1, 1, -4, [], 0x\
        400c000000000000), (-7, 1, 1, 1, 1, [2], 0x3ff8000000000000)]",
    );
    // - d0 >= lo (0 < b < a)
    test(
        1,
        15,
        400,
        1000,
        f64::INFINITY,
        "3 0xb9706a076b0f3075 [(-3, 1, 1, 1, 1, [0], 0x4012000000000000), (-4, 1, 1, 1, -4, [], 0x\
        400c000000000000), (-8, 1, 1, 1, -8, [], 0x3ff8000000000000)]",
    );
    // - p % 4 == 1
    // - g >= 2
    // - a.cost != b.cost
    test(
        30,
        17,
        400,
        16,
        20.0,
        "6 0x82ea652b8a6e6b55 [(-3, 1, 1, 1, 1, [0], 0x4012000000000000), (-4, 1, 1, 1, -4, [], 0x\
        400c000000000000), (-7, 1, 1, 1, 1, [2], 0x3ff8000000000000)]",
    );
    test(
        1,
        20,
        4,
        1,
        3.0,
        "3 0xb9706a076b0f3075 [(-3, 1, 1, 1, 1, [0], 0x4012000000000000), (-4, 1, 1, 1, -4, [], 0x\
        400c000000000000), (-8, 1, 1, 1, -8, [], 0x3ff8000000000000)]",
    );
    test(
        5,
        22,
        400,
        1000,
        f64::INFINITY,
        "7 0x1cb9b8d0b47f023c [(-3, 1, 1, 1, 1, [0], 0x4012000000000000), (-4, 1, 1, 1, -4, [], 0x\
        400c000000000000), (-7, 1, 1, 1, 1, [2], 0x3ff8000000000000)]",
    );
    // - entry.q0 == 8
    test(
        1,
        25,
        400,
        16,
        20.0,
        "4 0x6f8976f34e8a7046 [(-3, 1, 1, 1, 1, [0], 0x4012000000000000), (-4, 1, 1, 1, -4, [], 0x\
        400c000000000000), (-8, 1, 1, 1, -8, [], 0x3ff8000000000000)]",
    );
    // - hd > hmax
    // - m.divisible_by(p)
    // - m != 1
    test(
        1,
        19354,
        54,
        14,
        25.37,
        "4 0x6f8976f34e8a7046 [(-3, 1, 1, 1, 1, [0], 0x4012000000000000), (-4, 1, 1, 1, -4, [], 0x\
        400c000000000000), (-8, 1, 1, 1, -8, [], 0x3ff8000000000000)]",
    );
    // - entry.o > omax && entry.cost >= costmax
    // - entry.o > omax && entry.cost < costmax
    // - a.o != b.o
    test(
        31,
        1547,
        319,
        8,
        20.0,
        "264 0x8974b1b5e19dcefd [(-3, 1, 1, 1, 1, [0], 0x4012000000000000), (-4, 1, 1, 1, -4, [], \
        0x400c000000000000), (-7, 1, 1, 1, 1, [2], 0x3ff8000000000000)]",
    );
    test(
        30,
        15825,
        294,
        19,
        17.71,
        "1291 0x064be77113044d17 [(-3, 1, 1, 1, 1, [0], 0x4012000000000000), (-4, 1, 1, 1, -4, []\
        , 0x400c000000000000), (-7, 1, 1, 1, 1, [2], 0x3ff8000000000000)]",
    );
    test(
        2,
        10294,
        468,
        2,
        f64::INFINITY,
        "8 0x88594c0f5088793d [(-3, 1, 1, 1, 1, [0], 0x4012000000000000), (-4, 1, 1, 1, -4, [], 0x\
        400c000000000000), (-8, 1, 1, 1, -8, [], 0x3ff8000000000000)]",
    );
    test(
        4,
        3268,
        355,
        15,
        11.11,
        "31 0x52a3927385466141 [(-3, 1, 1, 1, 1, [0], 0x4012000000000000), (-4, 1, 1, 1, -4, [], 0\
        x400c000000000000), (-7, 1, 1, 1, 1, [2], 0x3ff8000000000000)]",
    );
    test(
        17,
        8968,
        438,
        13,
        1.83,
        "516 0xc285f8444f11c3dc [(-3, 1, 1, 1, 1, [0], 0x4012000000000000), (-4, 1, 1, 1, -4, [], \
        0x400c000000000000), (-7, 1, 1, 1, 1, [2], 0x3ff8000000000000)]",
    );
    test(
        31,
        9524,
        64,
        9,
        20.0,
        "870 0xa59f09611d0e863d [(-3, 1, 1, 1, 1, [0], 0x4012000000000000), (-4, 1, 1, 1, -4, [], \
        0x400c000000000000), (-7, 1, 1, 1, 1, [2], 0x3ff8000000000000)]",
    );
    test(
        12,
        5247,
        328,
        19,
        f64::INFINITY,
        "272 0xb9fd27244e06bc95 [(-3, 1, 1, 1, 1, [0], 0x4012000000000000), (-4, 1, 1, 1, -4, [], \
        0x400c000000000000), (-7, 1, 1, 1, 1, [2], 0x3ff8000000000000)]",
    );
    test(
        26,
        6062,
        150,
        12,
        f64::INFINITY,
        "637 0xf32394ddb85cc086 [(-3, 1, 1, 1, 1, [0], 0x4012000000000000), (-4, 1, 1, 1, -4, [], \
        0x400c000000000000), (-7, 1, 1, 1, 1, [2], 0x3ff8000000000000)]",
    );
    test(
        21,
        19878,
        463,
        17,
        f64::INFINITY,
        "1082 0xde4d4fff1b225106 [(-3, 1, 1, 1, 1, [0], 0x4012000000000000), (-4, 1, 1, 1, -4, []\
        , 0x400c000000000000), (-7, 1, 1, 1, 1, [2], 0x3ff8000000000000)]",
    );
    // - lo > 0
    // - d0 < lo (b = 0 or b = a)
    // - d0 < lo (0 < b < a)
    test(
        30,
        270000,
        400,
        16,
        20.0,
        "5900 0x69563903043fc8d7 [(-3, 1, 1, 1, 1, [0], 0x4012000000000000), (-4, 1, 1, 1, -4, []\
        , 0x400c000000000000), (-7, 1, 1, 1, 1, [2], 0x3ff8000000000000)]",
    );
}

// The table, built directly from its definition: every fundamental discriminant -dmax <= D < 0
// whose odd prime factors are among the primes, with at most 8 of them and class number at most
// hmax, admitted if its odd part is at most omax or its cost is below costmax, and sorted.
fn disc_table_naive(
    primes: &[u64],
    dmax: i64,
    hmax: i64,
    omax: i64,
    costmax: f64,
) -> Vec<EcppDisc> {
    let mut t = Vec::new();
    for abs_d in 3..=u64::try_from(dmax).unwrap() {
        if !is_fundamental_discriminant_naive(abs_d) {
            continue;
        }
        let h = i64::try_from(class_number_naive(abs_d)).unwrap();
        if h > hmax {
            continue;
        }
        let mut odd = abs_d;
        while odd % 2 == 0 {
            odd /= 2;
        }
        let mut fac = [0; 8];
        let mut nfac = 0;
        let mut prodstar = 1;
        let mut ok = true;
        for (i, &p) in primes.iter().enumerate() {
            if odd % p == 0 {
                odd /= p;
                if nfac == 8 {
                    ok = false;
                    break;
                }
                fac[nfac] = u16::try_from(i).unwrap();
                nfac += 1;
                let p = i64::try_from(p).unwrap();
                prodstar *= if p % 4 == 1 { p } else { -p };
            }
        }
        if !ok || odd != 1 {
            continue;
        }
        let d = -i64::try_from(abs_d).unwrap();
        let q0 = d / prodstar;
        let g = i64::try_from(nfac).unwrap() + i64::from(q0 != 1);
        let mut o = h;
        for _ in 1..g {
            o = (o + 1) / 2;
        }
        let mut entry = EcppDisc {
            d,
            h,
            g,
            o: o.max(1),
            q0,
            nfac,
            fac,
            cost: 0.0,
        };
        entry.cost = disc_cost(&entry);
        if entry.o <= omax || entry.cost < costmax {
            t.push(entry);
        }
    }
    let units = |d: i64| match d {
        -3 => 6,
        -4 => 4,
        _ => 2,
    };
    t.sort_by(|a, b| {
        units(b.d)
            .cmp(&units(a.d))
            .then(a.o.cmp(&b.o))
            .then(a.cost.partial_cmp(&b.cost).unwrap())
            .then(b.d.cmp(&a.d))
    });
    t
}

#[test]
fn disc_table_properties() {
    ecpp_disc_table_gen().test_properties(|(k, dmax, hmax, omax, costmax)| {
        let primes = first_odd_primes(k);
        let table = disc_table(&primes, dmax, hmax, omax, costmax);
        for d in &table {
            assert!(d.d < 0 && -d.d <= dmax);
            assert!(d.h <= hmax);
            assert!(d.o <= omax || d.cost < costmax);
            assert!([1, -4, 8, -8].contains(&d.q0));
            // the genus characters: one for each odd prime, and one for q0 unless it is 1
            assert_eq!(d.g, i64::try_from(d.nfac).unwrap() + i64::from(d.q0 != 1));
            // D = q0 prod p^*
            let mut prodstar = d.q0;
            for &i in &d.fac[..d.nfac] {
                let p = i64::try_from(primes[usize::from(i)]).unwrap();
                prodstar *= if p % 4 == 1 { p } else { -p };
            }
            assert_eq!(prodstar, d.d);
            assert_eq!(d.cost, disc_cost(d));
        }
        // the class numbers come from a sieve, which needs to agree with counting forms one by one
        if dmax <= 3000 {
            assert_eq!(table, disc_table_naive(&primes, dmax, hmax, omax, costmax));
        }
    });
}
