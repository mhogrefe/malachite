// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::matrix::Matrix;
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::linear_algebra::lll::LllParams;
use malachite_base::num::linear_algebra::traits::{
    Determinant, HermiteNormalForm, IsLllReduced, IsLllReducedWithRemoval,
};
use malachite_nz::integer_matrix::IntegerMatrix;
use malachite_nz::integer_matrix::linear_algebra::lll_reduce_ulll::{
    lll_ulll, lll_ulll_with_removal,
};
use malachite_nz::natural::Natural;
use malachite_nz::test_util::generators::{
    integer_matrix_gen, integer_matrix_gen_var_6, integer_matrix_gen_var_7,
    integer_matrix_pair_gen_var_4,
};
use malachite_nz::test_util::integer_matrix::lll::{
    is_lll_reduced_with_removal_naive, lll_params_for_index, lll_removal_bound_for_index,
    lll_ulll_new_size_for_index,
};

#[test]
fn test_lll_ulll() {
    let test = |s, new_size, delta, eta, out_ok, out| {
        let a = IntegerMatrix::from_str(s).unwrap();
        let p = LllParams::new(delta, eta);
        let mut b = a.clone();
        let mut u = IntegerMatrix::identity(a.height());
        let ok = lll_ulll(&mut b, Some(&mut u), new_size, p);
        assert!(b.is_valid());
        assert_eq!(&u * &a, b);
        assert_eq!(ok, out_ok);
        if ok {
            assert!(b.is_lll_reduced(p));
        }
        assert_eq!(b.to_string(), out);
    };
    // - no truncation: the elements already fit
    test("[1]", 8, 0.99, 0.51, true, "[1]");
    // - truncation, after which the transformation is the identity, so the elements do not shrink
    test("[-257]", 8, 0.99, 0.51, true, "[-257]");
    // - the transformation shrinks the elements enough to truncate again, until they fit
    test(
        "[7617, 0; -793956, -3]",
        8,
        0.999,
        0.999,
        true,
        "[72, -51; 177, 192]",
    );
    // - the transformation shrinks the elements, but not enough to truncate again
    test(
        "[51357, 1, 0; -1, 0, 1]",
        8,
        0.99,
        0.51,
        true,
        "[-1, 0, 1; 25678, 1, 25679]",
    );
    // - the knapsack strategy fails and the heuristic one succeeds
    test(
        "[-1, 1, 0; -817833108998792780, 0, 1]",
        16,
        0.99,
        0.51,
        true,
        "[-1, 1, 0; -408916554499396390, -408916554499396390, 1]",
    );
    // - the transformation is the identity and new_size < 4, so the elements need not shrink
    test("[-257]", 2, 0.99, 0.51, true, "[-257]");
    // - both double-precision strategies fail and the multiprecision one is used
    test(
        "[-2388377273415423554231177046576412912349454059894488829191178471245102813900398702697653\
        7445199321147017606652340470342926037125087977420146675459921472710553923985585191341811809\
        9270434610003510170266863314250018708764662614357081839677228962762056375989479005614933378\
        643062156195268136721482073240017627847484247408272262133613665200541536255, 1, 0; -512, 0\
        , 1]",
        16,
        0.75,
        0.5,
        true,
        "[-512, 0, 1; -9110901498847674204090015245670956578799725571323080086178177997845096469131\
        2010631431221061623609632141016049668963142253474699452506895598525472244264474065589599592\
        5588579290466232179175660455741161812410116609924906683760350500065525678394636771160958549\
        679051415738019272372905331540641561247553901954443091599718752072836077991952895, 1, -4664\
        7815674100091924940878057835297683454594925174170041232271348966893921951749443292785183551\
        2881316562002174305091288337790461196835305464450417890634107215818749913901352596718710875\
        7379381533394748479539797042815522220852994560335491473380540268344107774356743248578658674\
        54927529748808479358747597800674862899056001061292071931879979655]",
    );
}

// Whether or not it succeeds, ULLL only applies unimodular row operations, so the lattice is
// unchanged and U A = B. Success means that the result is reduced.
fn verify_lll_ulll(a: &IntegerMatrix, i: usize) {
    let p = lll_params_for_index(i);
    let new_size = lll_ulll_new_size_for_index(i);
    let mut b = a.clone();
    let mut u = IntegerMatrix::identity(a.height());
    let ok = lll_ulll(&mut b, Some(&mut u), new_size, p);
    assert!(b.is_valid());
    assert!(u.is_valid());
    assert_eq!(&u * a, b);
    assert_eq!((&u).determinant().unsigned_abs_ref(), &1u32);
    assert_eq!(a.hermite_normal_form(), (&b).hermite_normal_form());
    if ok {
        assert!(b.is_lll_reduced(p));
    }
    let mut c = a.clone();
    assert_eq!(lll_ulll(&mut c, None, new_size, p), ok);
    assert_eq!(c, b);
}

#[test]
fn lll_ulll_properties() {
    let mut i = 0;
    integer_matrix_gen().test_properties(|a| {
        verify_lll_ulll(&a, i);
        i += 1;
    });

    integer_matrix_gen_var_6().test_properties(|a| {
        verify_lll_ulll(&a, i);
        i += 1;
    });

    integer_matrix_gen_var_7().test_properties(|a| {
        verify_lll_ulll(&a, i);
        i += 1;
    });

    integer_matrix_pair_gen_var_4().test_properties(|(a, b)| {
        verify_lll_ulll(&(a * b), i);
        i += 1;
    });
}

#[test]
fn test_lll_ulll_with_removal() {
    let test = |s, new_size, delta, eta, bound, out: &str| {
        let a = IntegerMatrix::from_str(s).unwrap();
        let p = LllParams::new(delta, eta);
        let bound = Natural::from_str(bound).unwrap();
        let mut b = a.clone();
        let newd = lll_ulll_with_removal(&mut b, None, new_size, p, &bound);
        assert!(b.is_valid());
        assert_eq!(a.hermite_normal_form(), (&b).hermite_normal_form());
        if let Some(newd) = newd {
            assert!(is_lll_reduced_with_removal_naive(
                &b,
                p,
                &bound,
                u64::exact_from(newd)
            ));
        }
        assert_eq!(format!("({b}, {newd:?})"), out);
    };
    // - no truncation
    test(
        "[51, -3; -1, 1702]",
        250,
        0.99,
        0.51,
        "0",
        "([51, -3; 101, 1696], Some(0))",
    );
    // - truncation
    test(
        "[51, -3; -1, 1702]",
        8,
        0.99,
        0.51,
        "0",
        "([51, -3; 101, 1696], Some(0))",
    );
    test(
        "[426922, 10; -75, 51]",
        8,
        0.99,
        0.51,
        "1",
        "([-75, 51; 135022, 198502], Some(0))",
    );
}

#[test]
fn lll_ulll_with_removal_properties() {
    let mut i = 0;
    integer_matrix_gen().test_properties(|a| {
        let p = lll_params_for_index(i);
        let bound = lll_removal_bound_for_index(i, &a);
        let mut b = a.clone();
        let mut u = IntegerMatrix::identity(a.height());
        let newd = lll_ulll_with_removal(
            &mut b,
            Some(&mut u),
            lll_ulll_new_size_for_index(i),
            p,
            &bound,
        );
        assert!(b.is_valid());
        assert_eq!(&u * &a, b);
        if let Some(newd) = newd {
            assert!(b.is_lll_reduced_with_removal(p, &bound, u64::exact_from(newd)));
        }
        i += 1;
    });
}
