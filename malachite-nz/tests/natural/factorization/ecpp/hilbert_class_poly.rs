// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::number_theory::traits::Gcd;
use malachite_base::oracle_row;
use malachite_base::polynomial::Polynomial;
use malachite_nz::natural::factorization::ecpp::hilbert_class_poly::{
    class_group_forms, hilbert_class_poly, hilbert_class_poly_from_precision,
};
use malachite_nz::test_util::generators::ecpp_hilbert_class_poly_gen;
use malachite_nz::test_util::natural::factorization::ecpp::integer_polynomial_summary;

#[test]
fn test_hilbert_class_poly() {
    let test = |d: i64, out: &str| {
        let h = hilbert_class_poly(d);
        oracle_row!(
            "flint",
            "ecpp_hilbert_class_poly",
            "ecpp_hilbert_class_poly({d}) = {}",
            integer_polynomial_summary(&h)
        );
        assert_eq!(h.to_string(), out);
    };
    // - d >= 0 || d.rem_euclid(4) > 1
    test(0, "0");
    test(1, "0");
    test(-1, "0");
    test(-2, "0");
    // - (a, b, ac / a) is a primitive form
    // - a == b
    // - a == b || a * a == ac || b == 0
    // - b >= 0 (a linear factor)
    // - identified at the first precision
    test(-3, "x");
    // - a * a == ac
    test(-4, "x-1728");
    test(-5, "0");
    test(-7, "x+3375");
    // - b == 0
    test(-8, "x-8000");
    test(-11, "x+32768");
    // - (a, b, ac / a) is not primitive
    test(-12, "x-54000");
    // - hi - lo > 1
    test(-15, "x^2+191025*x-121287375");
    // - !ac.divisible_by(a)
    test(-16, "x-287496");
    test(-19, "x+884736");
    test(-20, "x^2-1264000*x-681472000");
    // - a paired form
    // - b < 0 (a quadratic factor)
    test(-23, "x^3+3491750*x^2-5151296875*x+12771880859375");
    test(-24, "x^2-4834944*x+14670139392");
    test(-27, "x+12288000");
    test(-28, "x-16581375");
    test(-31, "x^3+39491307*x^2-58682638134*x+1566028350940383");
    test(-36, "x^2-153542016*x-1790957481984");
    test(
        -39,
        "x^4+331531596*x^3-429878960946*x^2+109873509788637459*x+20919104368024767633",
    );
    test(
        -56,
        "x^4-16220384512*x^3+2059647197077504*x^2+2257767342088912896*x+10064086044321563803648",
    );
    test(
        -71,
        "x^7+313645809715*x^6-3091990138604570*x^5+98394038810047812049302*x^4-82353426343973077996\
        8091389*x^3+5138800366453976780323726329446*x^2-425319473946139603274605151187659*x+737707\
        086760731113357714241006081263",
    );
    test(
        -84,
        "x^4-3196800946944*x^3-5663679223085309952*x^2+88821246589810089394176*x-513320165321098605\
        7826304",
    );
    test(-163, "x+262537412640768000");
    test(
        -199,
        "x^9+17656190279770938660*x^8+1331303100189256816837434*x^7+3117410552463972288423107841033\
        71345424*x^6+23969299805117437326359388515188205981243787*x^5+9346828488034341558973586624\
        78037099871861466271*x^4-15361831050875895680622837467024669907518877308748738*x^3+8131150\
        4213341585710631261056689664491326495914681965478*x^2-262648565634938630871054990973171108\
        23999604480371275106459*x+6073712999849700354466000422348421795990254023608138785279471",
    );
}

#[test]
fn test_hilbert_class_poly_summary() {
    let test = |d: i64, out: &str| {
        let summary = integer_polynomial_summary(&hilbert_class_poly(d));
        oracle_row!(
            "flint",
            "ecpp_hilbert_class_poly",
            "ecpp_hilbert_class_poly({d}) = {summary}"
        );
        assert_eq!(summary, out);
    };
    test(-1003, "4 0x92ea86b4c99fe0a7");
    test(-10007, "77 0xd661ab15e7ca7098");
    test(-40003, "30 0xb2980636de947839");
}

#[test]
fn test_hilbert_class_poly_from_precision() {
    // too low a starting precision: some coefficient is not identified, and the precision is raised
    let test = |d: i64, p: u64| {
        assert_eq!(
            hilbert_class_poly_from_precision(d, &class_group_forms(d), p),
            hilbert_class_poly(d)
        );
    };
    // - a coefficient not close to an integer
    // - precision raised
    test(-23, 32);
    test(-71, 40);
    test(-10007, 100);
}

#[test]
fn class_group_forms_properties() {
    ecpp_hilbert_class_poly_gen().test_properties_with_limit(200, |d| {
        if d >= 0 || d.rem_euclid(4) > 1 {
            return;
        }
        for (a, b, c) in class_group_forms(d) {
            // reduced, primitive, of discriminant d; b < 0 marks a pair (a, |b|, c), (a, -|b|, c)
            let abs_b = b.abs();
            assert_eq!(abs_b * abs_b - 4 * a * c, d);
            assert!(abs_b <= a && a <= c);
            assert_eq!(
                a.unsigned_abs()
                    .gcd(abs_b.unsigned_abs())
                    .gcd(c.unsigned_abs()),
                1
            );
            if b < 0 {
                assert!(abs_b != a && a != c);
            }
        }
    });
}

#[test]
fn hilbert_class_poly_properties() {
    ecpp_hilbert_class_poly_gen().test_properties_with_limit(200, |d| {
        let h = hilbert_class_poly(d);
        if d >= 0 || d.rem_euclid(4) > 1 {
            assert_eq!(h.degree(), None);
            return;
        }
        // monic, of degree the class number
        let class_number: u64 = class_group_forms(d)
            .iter()
            .map(|&(_, b, _)| if b < 0 { 2 } else { 1 })
            .sum();
        assert_eq!(h.degree(), Some(class_number));
        assert_eq!(*h.coefficients_asc().last().unwrap(), 1u32);
    });
}
