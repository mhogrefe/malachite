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
use malachite_nz::natural::factorization::ecpp::rng::EcppRng;
use malachite_nz::natural::factorization::ecpp::root_radicals::root_radicals;
use malachite_nz::natural_polynomial::NaturalPolynomial;
use malachite_nz::test_util::generators::{ecpp_cbrt_mod_gen, ecpp_root_radicals_gen};
use std::str::FromStr;

#[test]
fn test_root_radicals() {
    // values from the demo, checked against FLINT by the oracle
    let test = |f: &str, n: &str, seed: u64, out: &str| {
        let f = NaturalPolynomial::from_str(f).unwrap();
        let n = Natural::from_str(n).unwrap();
        let result = root_radicals(&f, &n, &mut EcppRng::new(seed));
        oracle_row!(
            "flint",
            "ecpp_root_radicals",
            "ecpp_root_radicals({f}, {n}, {seed}) = {result:?}"
        );
        assert_eq!(format!("{result:?}"), out);
    };
    // - the degree is not 2, 3, or 4
    test("1", "13", 1446417371585083076, "None");
    test("1", "5", 1409442517708135099, "None");
    test("x+21", "37", 5680259065064656926, "None");
    test("x", "5", 0, "None");
    // - degree 2
    test("x^2", "7", 8666871195298010540, "Some(0)");
    test("x^2+30*x+14", "43", 1682146631145114486, "None");
    test("x^2", "5", 0, "Some(0)");
    test("x^2+2", "5", 0, "None");
    // - degree 3
    test("x^3+31*x^2+12*x+30", "37", 13906251769482033986, "Some(1)");
    test("x^3+9*x^2+14*x+22", "37", 9950155724821404544, "None");
    test("x^3+x^2+2*x+2", "11", 12961683461387286397, "Some(3)");
    test(
        "x^3+63332653*x^2+34977101*x+137257080",
        "152141663",
        4514540760843378927,
        "None",
    );
    test(
        "x^3+102*x^2+48*x+39",
        "139",
        1602003564446839261,
        "Some(134)",
    );
    test(
        "x^3+94016495*x^2+332773173*x+238021673",
        "422493781",
        7763970665061573565,
        "None",
    );
    test("x^3", "5", 0, "Some(0)");
    test("x^3+x+1", "5", 0, "None");
    test("x^3+5*x^2", "7", 609862988622158062, "Some(0)");
    test("x^3+169*x^2+24*x+32", "331", 11566323759864715739, "None");
    // - n is not 1 mod 3 or 2, 5 mod 9
    test("x^3+148*x^2+97*x+74", "269", 15904142555184766999, "None");
    // - degree 4
    test(
        "x^4+121*x^3+72*x^2+103*x+24",
        "127",
        9986160986786531120,
        "Some(78)",
    );
    test(
        "x^4+53078003*x^3+5652443*x^2+36611914*x+78879829",
        "121606687",
        13176954443893965977,
        "None",
    );
    test(
        "x^4+x^3+9*x^2+10*x+1",
        "11",
        13260374834426870527,
        "Some(7)",
    );
    test("x^4+5*x^3+3*x^2+9*x+4", "11", 787524622981890496, "None");
    test(
        "x^4+18131*x^3+49846*x^2+9077*x+9158",
        "59107",
        15717932605293163242,
        "Some(501)",
    );
    test(
        "x^4+37203*x^3+90251*x^2+100010*x+41688",
        "160159",
        9197501073382268800,
        "None",
    );
    test("x^4", "5", 0, "Some(0)");
    test("x^4+1", "5", 0, "None");
    test(
        "x^4+260*x^3+134*x^2+315*x+156",
        "367",
        13822270948120146722,
        "Some(12)",
    );
    test("x^4+4", "7", 2467467843617839336, "None");
    test(
        "x^4+733*x^3+147*x^2+692*x+735",
        "1259",
        16283236648037525126,
        "None",
    );
    test(
        "x^5+314240*x^4+181622*x^3+23681*x^2+10891*x+113178",
        "322849",
        7098417737424807480,
        "None",
    );
    test(
        "x^5+9*x^4+6*x^3+4*x^2+10*x+4",
        "11",
        4270161184819464607,
        "None",
    );
    test("x^5+5*x^4+13*x^3+10*x+7", "31", 7442806608249206365, "None");
    test("x^5", "5", 0, "None");
    test("x^5+5*x^4+x^3+x^2+x+5", "7", 16590720809267165832, "None");
    test(
        "x^5+479*x^4+259*x^3+535*x^2+204*x+21",
        "557",
        3896733046369302009,
        "None",
    );
    // not monic
    // - f is not monic
    test("2*x^2+3*x+1", "7", 0, "None");
    // - f == 0
    test("0", "7", 0, "None");
}

#[test]
fn root_radicals_properties() {
    ecpp_root_radicals_gen().test_properties(|(f, n, seed)| {
        let result = root_radicals(&f, &n, &mut EcppRng::new(seed));
        assert_eq!(root_radicals(&f, &n, &mut EcppRng::new(seed)), result);
        if let Some(x) = &result {
            assert!(*x < n);
            assert_eq!((&f).mod_evaluate(x, &n), 0u32);
        }
        if !(2..=4).contains(&f.degree().unwrap_or(0)) {
            assert!(result.is_none());
        }
    });
    // split polynomials of degree 2 to 4 have a root whenever the radicals apply
    ecpp_cbrt_mod_gen().test_properties(|(r, n, seed)| {
        let mut rng = EcppRng::new(seed);
        let n9 = &n % Natural::from(9u32);
        let allowed = n9 == 1u32 || n9 == 2u32 || n9 == 4u32 || n9 == 5u32 || n9 == 7u32;
        for deg in 2..=4 {
            let mut roots = vec![r.clone()];
            roots.extend((1..deg).map(|_| rng.random_mod(&n)));
            let f = NaturalPolynomial::mod_from_roots(&roots, &n);
            let result = root_radicals(&f, &n, &mut rng);
            if let Some(x) = &result {
                assert!(roots.contains(x));
            }
            if deg == 2 || allowed {
                assert!(result.is_some());
            } else {
                assert!(result.is_none());
            }
        }
    });
}
