// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::matrix::Matrix;
use malachite_base::num::basic::traits::Zero;
use malachite_base::num::modular::traits::DivisibleBy;
use malachite_base::num::number_theory::traits::CoprimeWith;
use malachite_nz::integer::Integer;
use malachite_nz::natural::Natural;
use malachite_q::rational_matrix::RationalMatrix;
use malachite_q::test_util::generators::rational_matrix_gen;

#[test]
fn test_mod_natural() {
    let test = |s, m, out: &str| {
        let a = RationalMatrix::from_str(s).unwrap();
        let m = Natural::from_str(m).unwrap();
        let result = a.mod_natural(&m);
        if let Some(r) = &result {
            assert!(r.is_valid());
        }
        assert_eq!(
            result.map_or_else(|| "None".to_string(), |r| r.to_string()),
            out
        );
    };
    test("[]_{0,0}", "7", "[]_{0,0}");
    test("[]_{2,0}", "6", "[]_{2,0}");
    test("[1/2, -2/3; 5, 1/4]", "7", "[4, 4; 5, 2]");
    // - 2 has no inverse modulo 6
    test("[1/2, -2/3; 5, 1/4]", "6", "None");
    // - modulo 1, every residue is 0
    test("[1/2, -2/3; 5, 1/4]", "1", "[0, 0; 0, 0]");
    // - a denominator divisible by the modulus
    test("[1/14, 3]", "7", "None");
    // - a negative element whose residue is 0
    test("[-7/3]", "7", "[0]");
    test(
        "[-1/3, 1/3, -2/3]",
        "1000000000000000000000000000057",
        "[333333333333333333333333333352, 666666666666666666666666666705, 666666666666666666666666\
        666704]",
    );
}

#[test]
#[should_panic]
fn mod_natural_fail() {
    RationalMatrix::from_str("[1, 2]")
        .unwrap()
        .mod_natural(&Natural::ZERO);
}

#[test]
fn mod_natural_properties() {
    let moduli: Vec<Natural> = ["1", "2", "3", "6", "7", "1000000007", "18446744073709551616"]
        .iter()
        .map(|s| Natural::from_str(s).unwrap())
        .collect();
    let mut i = 0;
    rational_matrix_gen().test_properties(|a| {
        let m = &moduli[i % moduli.len()];
        i += 1;
        let result = a.mod_natural(m);
        let invertible = *m == 1u32
            || a.elements_ref()
                .iter()
                .all(|x| x.denominator_ref().coprime_with(m));
        assert_eq!(result.is_some(), invertible);
        if let Some(r) = result {
            assert!(r.is_valid());
            assert_eq!((r.height(), r.width()), (a.height(), a.width()));
            // Each residue r satisfies r d = n modulo m.
            let m_int = Integer::from(m);
            for (x, r) in a.elements_ref().iter().zip(r.elements_ref()) {
                assert!(r < m);
                let n = Integer::from_sign_and_abs_ref(*x >= 0u32, x.numerator_ref());
                assert!(
                    (Integer::from(r) * Integer::from(x.denominator_ref()) - n)
                        .divisible_by(&m_int)
                );
            }
        }
    });
}
