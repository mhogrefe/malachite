// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::oracle_row;
use malachite_base::polynomial::Polynomial;
use malachite_base::polynomial::modular::traits::{ModEvaluate, ModFromRoots};
use malachite_nz::natural::Natural;
use malachite_nz::natural::factorization::ecpp::poly_root::poly_root;
use malachite_nz::natural::factorization::ecpp::rng::EcppRng;
use malachite_nz::natural_polynomial::NaturalPolynomial;
use malachite_nz::test_util::generators::{ecpp_cbrt_mod_gen, ecpp_poly_root_gen};
use std::str::FromStr;

#[test]
fn test_poly_root() {
    // values from the demo, checked against FLINT by the oracle
    let test = |f: &str, n: &str, seed: u64, out: &str| {
        let f = NaturalPolynomial::from_str(f).unwrap();
        let n = Natural::from_str(n).unwrap();
        let result = poly_root(&f, &n, &mut EcppRng::new(seed));
        oracle_row!(
            "flint",
            "ecpp_poly_root",
            "ecpp_poly_root({f}, {n}, {seed}) = {result:?}"
        );
        assert_eq!(format!("{result:?}"), out);
    };
    // - degree 0
    test("1", "23", 477626478356813723, "None");
    test("1", "29910419971876902167", 179837258637149861, "None");
    // - degree 1
    test("x", "5", 0, "Some(0)");
    test(
        "x+34683361424699536036",
        "42755364527282157941",
        6910066119583709169,
        "Some(8072003102582621905)",
    );
    // - a root by radicals
    test("x^2", "5", 0, "Some(0)");
    test(
        "x^2+13537560053091851726*x+7631657347021701406",
        "29259218282082255253",
        16999845037897369837,
        "Some(9475068334217738544)",
    );
    test("x^3", "5", 0, "Some(0)");
    test(
        "x^3+32044962137603683777*x^2+32485355628317385087*x+1801688416716889986",
        "61868547218570598469",
        18037552214410873410,
        "Some(21573832600944090865)",
    );
    test("x^4", "5", 0, "Some(0)");
    // - degree <= 4 without a root by radicals
    // - a proper factor
    // - the cofactor is the smaller
    // - a linear factor is reached
    test(
        "x^4+8434275229433341585*x^3+4955216896649769913*x^2+10404649840516201075*x\
        +10893607214591176828",
        "22698917825406953849",
        2626862987487353537,
        "Some(6518609576097167093)",
    );
    // - the factor is the smaller
    test("x^5", "5", 0, "Some(0)");
    // - a root by radicals after splitting
    test(
        "x^5+15059312790389570330*x^4+2868015118224913657*x^3+13824234977722929039*x^2\
        +73379600279367193265*x+37473500969313346888",
        "87336553636124980477",
        878612358564538366,
        "Some(2652769629243589393)",
    );
    test("x^6", "5", 0, "Some(0)");
    test(
        "x^6+39649561083823925674*x^5+79911225384173118922*x^4+50197746893997835364*x^3\
        +64755390004335325908*x^2+34285720155890212818*x+40471813174558141410",
        "88583958685767605519",
        18629570887520115,
        "Some(22422526608022560886)",
    );
    test(
        "x^7+2*x^5+4*x^4+5*x^2+2*x",
        "7",
        8127703323228814677,
        "Some(4)",
    );
    test(
        "x^7+54716405052398165540*x^6+43250164426861582442*x^5+15031826837571238452*x^4\
        +30908337894931918357*x^3+33470442710321324876*x^2+37373520504877950290*x\
        +55186020513385121220",
        "67545529837274505451",
        12793867224165620072,
        "Some(28847718825835141805)",
    );
    test("x^10+x^3", "7", 2462388221832643154, "Some(6)");
    test(
        "x^8+37095146896623582724*x^7+8442011679887777785*x^6+34958700913119409147*x^5\
        +34488749413523624539*x^4+17319573192332490276*x^3+3154347734093200151*x^2\
        +24514140211101031012*x+34648340689919706901",
        "39854332596236744129",
        9588981652232882515,
        "Some(23753466088767131538)",
    );
    // - f == 0
    test("0", "7", 0, "None");
    // - no proper factor
    // - no linear factor after 30 tries
    test("x^2+2", "5", 0, "None");
}

#[test]
fn test_poly_root_composite() {
    // composite moduli, for which FLINT's gcd may abort, and n = 2, so these rows are not checked
    // against it
    let test = |f: &str, n: &str, seed: u64, out: &str| {
        let f = NaturalPolynomial::from_str(f).unwrap();
        let n = Natural::from_str(n).unwrap();
        let result = poly_root(&f, &n, &mut EcppRng::new(seed));
        assert_eq!(format!("{result:?}"), out);
    };
    // - the gcd fails (n composite)
    test("x^5+x^4+24*x^3+31*x^2+28*x", "35", 0, "None");
    // - e == 0 (n = 2): the powering returns 1, and no root is found
    test("x^2+x+1", "2", 0, "None");
    test("x^5+x^4+x^3+x^2+x", "2", 0, "None");
}

#[test]
fn poly_root_properties() {
    ecpp_poly_root_gen().test_properties(|(f, n, seed)| {
        let result = poly_root(&f, &n, &mut EcppRng::new(seed));
        assert_eq!(poly_root(&f, &n, &mut EcppRng::new(seed)), result);
        // the polynomials split, so a root is found unless the degree is 0
        assert_eq!(result.is_some(), f.degree().unwrap_or(0) > 0);
        if let Some(x) = &result {
            assert!(*x < n);
            assert_eq!((&f).mod_evaluate(x, &n), 0u32);
        }
    });
    // the root is one of the roots
    ecpp_cbrt_mod_gen().test_properties(|(r, n, seed)| {
        let mut rng = EcppRng::new(seed);
        let mut roots = vec![r];
        roots.extend((0..(seed % 12)).map(|_| rng.random_mod(&n)));
        let f = NaturalPolynomial::mod_from_roots(&roots, &n);
        let x = poly_root(&f, &n, &mut rng).unwrap();
        assert!(roots.contains(&x));
    });
}
