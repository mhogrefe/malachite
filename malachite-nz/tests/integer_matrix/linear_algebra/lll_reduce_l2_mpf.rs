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
use malachite_nz::integer_matrix::linear_algebra::lll_reduce_l2_mpf::{
    lll_l2_mpf, lll_l2_mpf_with_packing, lll_l2_mpf_with_removal, lll_mpf, lll_mpf_with_removal,
};
use malachite_nz::natural::Natural;
use malachite_nz::test_util::generators::{integer_matrix_gen, integer_matrix_pair_gen_var_4};
use malachite_nz::test_util::integer_matrix::lll::{
    is_lll_reduced_with_removal_naive, lll_params_for_index, lll_prec_for_index,
    lll_removal_bound_for_index,
};

// The rows are not packed here; see `test_lll_l2_mpf_packed`.
#[test]
fn test_lll_l2_mpf() {
    let test = |s, delta, eta, prec, out_ok, out| {
        let a = IntegerMatrix::from_str(s).unwrap();
        let p = LllParams::new(delta, eta);
        let mut b = a.clone();
        let ok = lll_l2_mpf_with_packing(&mut b, None, p, prec, false);
        assert!(b.is_valid());
        assert_eq!(a.hermite_normal_form(), (&b).hermite_normal_form());
        assert_eq!(ok, out_ok);
        assert_eq!(b.to_string(), out);
    };
    // - d == 0
    test("[]_{0,3}", 0.99, 0.51, 64, true, "[]_{0,3}");
    // - all rows zero
    test("[0, 0; 0, 0]", 0.99, 0.51, 64, true, "[0, 0; 0, 0]");
    test("[5, 3]", 0.99, 0.51, 64, true, "[5, 3]");
    // - |X| >= 2
    test("[1, 0; 5, 1]", 0.99, 0.51, 64, true, "[1, 0; 0, 1]");
    // - a dependent row is reduced to zero and moved to the front
    test(
        "[0, 0; 1, 2; 2, 4]",
        0.99,
        0.51,
        64,
        true,
        "[0, 0; 0, 0; 1, 2]",
    );
    test(
        "[1, 2, 3; 4, 5, 6; 7, 8, 10]",
        0.99,
        0.51,
        16,
        true,
        "[0, 0, 1; -1, 1, 0; 2, 1, 0]",
    );
    test(
        "[1, 2, 3; 4, 5, 6; 7, 8, 10]",
        0.75,
        0.5,
        64,
        true,
        "[0, 0, 1; -1, 1, 0; 2, 1, 0]",
    );
    // - size reduction stops converging after 20 rounds, and the run fails
    #[cfg(not(feature = "32_bit_limbs"))]
    test(
        "[-3943464373349, -4481619, 334081; -5, 14510339800810304938, 6710483632310888354; \
        -2885187166767238374112764939953379626048274668833811, 38023159173122215362375001, \
        16186691611141801011640937752672088162]",
        0.99,
        0.51,
        64,
        false,
        "[-3943464373349, -4481619, 334081; -15773857493401, 14510339800792378462, 671048363231222\
        4678; -885268722927337451783820527912073971988, 670833085623897142388638100729671483622051\
        033, -1450568476936545346794575779391083444192247278]",
    );
    #[cfg(feature = "32_bit_limbs")]
    test(
        "[-3943464373349, -4481619, 334081; -5, 14510339800810304938, 6710483632310888354; \
        -2885187166767238374112764939953379626048274668833811, 38023159173122215362375001, \
        16186691611141801011640937752672088162]",
        0.99,
        0.51,
        64,
        false,
        "[-3943464373349, -4481619, 334081; -15773857493401, 14510339800792378462, 671048363231222\
        4678; -885268722927337451783820539742467092035, 670833085623897142388638100729671483608606\
        176, -1450568476936545346794575779391083444191245035]",
    );
    test(
        "[-3943464373349, -4481619, 334081; -5, 14510339800810304938, 6710483632310888354; \
        -2885187166767238374112764939953379626048274668833811, 38023159173122215362375001, \
        16186691611141801011640937752672088162]",
        0.99,
        0.51,
        128,
        true,
        "[-3943464373349, -4481619, 334081; -15773857493401, 14510339800792378462, 6710483632312224\
        678; -885268722927337451856813694607511600064, 67083308562389714240492692934876475084552420\
        8, -1450568476936545346787042811911404923376453931]",
    );
    test(
        "[1, 0, 0, 0, 0, 0, 1234567890123456789012345678901234567890; \
        0, 1, 0, 0, 0, 0, 9876543210987654321098765432109876543210; \
        0, 0, 1, 0, 0, 0, 1357913579135791357913579135791357913579; \
        0, 0, 0, 1, 0, 0, 2468024680246802468024680246802468024680; \
        0, 0, 0, 0, 1, 0, 1122334455667788990011223344556677889900; \
        0, 0, 0, 0, 0, 1, 9988776655443322110099887766554433221100]",
        0.99,
        0.51,
        64,
        true,
        "[1, 10, -90, 9, 0, 0, 0; 10, 100, 0, 0, -1, -100, 0; 9878, -1221, 110, 1100, -3, -300, 0; \
        -145, -1450, 970, 11014, -14, -1400, 0; 609553, 4877335, 671160, 1224183, -99940623, 593770\
        1, 0; -57881, -488809, -66619, -116559, 9994054, -594601, -100000000000000000001]",
    );
}

// The same inputs as `test_lll_l2_mpf`, with the rows packed: the scalar products are computed
// exactly, which avoids the failures of the approximate ones.
#[test]
fn test_lll_l2_mpf_packed() {
    let test = |s, delta, eta, prec, out_ok, out| {
        let a = IntegerMatrix::from_str(s).unwrap();
        let p = LllParams::new(delta, eta);
        let mut b = a.clone();
        let ok = lll_l2_mpf(&mut b, None, p, prec);
        assert!(b.is_valid());
        assert_eq!(a.hermite_normal_form(), (&b).hermite_normal_form());
        assert_eq!(ok, out_ok);
        assert_eq!(b.to_string(), out);
    };
    test("[]_{0,3}", 0.99, 0.51, 64, true, "[]_{0,3}");
    test("[0, 0; 0, 0]", 0.99, 0.51, 64, true, "[0, 0; 0, 0]");
    test("[5, 3]", 0.99, 0.51, 64, true, "[5, 3]");
    test("[1, 0; 5, 1]", 0.99, 0.51, 64, true, "[1, 0; 0, 1]");
    test(
        "[0, 0; 1, 2; 2, 4]",
        0.99,
        0.51,
        64,
        true,
        "[0, 0; 0, 0; 1, 2]",
    );
    test(
        "[1, 2, 3; 4, 5, 6; 7, 8, 10]",
        0.99,
        0.51,
        16,
        true,
        "[0, 0, 1; -1, 1, 0; 2, 1, 0]",
    );
    test(
        "[1, 2, 3; 4, 5, 6; 7, 8, 10]",
        0.75,
        0.5,
        64,
        true,
        "[0, 0, 1; -1, 1, 0; 2, 1, 0]",
    );
    #[cfg(not(feature = "32_bit_limbs"))]
    test(
        "[-3943464373349, -4481619, 334081; -5, 14510339800810304938, 6710483632310888354; -2885187\
        166767238374112764939953379626048274668833811, 38023159173122215362375001, 1618669161114180\
        1011640937752672088162]",
        0.99,
        0.51,
        64,
        true,
        "[-3943464373349, -4481619, 334081; -15773857493401, 14510339800792378462, 6710483632312224\
        678; -885268722927337451856813694607511600064, 67083308562389714240492692934876475084552420\
        8, -1450568476936545346787042811911404923376453931]",
    );
    // - with 32-bit limbs, the elements have too many limbs to be packed
    #[cfg(feature = "32_bit_limbs")]
    test(
        "[-3943464373349, -4481619, 334081; -5, 14510339800810304938, 6710483632310888354; -2885187\
        166767238374112764939953379626048274668833811, 38023159173122215362375001, 1618669161114180\
        1011640937752672088162]",
        0.99,
        0.51,
        64,
        false,
        "[-3943464373349, -4481619, 334081; -15773857493401, 14510339800792378462, 671048363231222\
        4678; -885268722927337451783820539742467092035, 670833085623897142388638100729671483608606\
        176, -1450568476936545346794575779391083444191245035]",
    );
    test(
        "[-3943464373349, -4481619, 334081; -5, 14510339800810304938, 6710483632310888354; -2885187\
        166767238374112764939953379626048274668833811, 38023159173122215362375001, 1618669161114180\
        1011640937752672088162]",
        0.99,
        0.51,
        128,
        true,
        "[-3943464373349, -4481619, 334081; -15773857493401, 14510339800792378462, 6710483632312224\
        678; -885268722927337451856813694607511600064, 67083308562389714240492692934876475084552420\
        8, -1450568476936545346787042811911404923376453931]",
    );
    test(
        "[1, 0, 0, 0, 0, 0, 1234567890123456789012345678901234567890; 0, 1, 0, 0, 0, 0, 98765432109\
        87654321098765432109876543210; 0, 0, 1, 0, 0, 0, 1357913579135791357913579135791357913579; \
        0, 0, 0, 1, 0, 0, 2468024680246802468024680246802468024680; 0, 0, 0, 0, 1, 0, 1122334455667\
        788990011223344556677889900; 0, 0, 0, 0, 0, 1, 9988776655443322110099887766554433221100]",
        0.99,
        0.51,
        64,
        true,
        "[1, 10, -90, 9, 0, 0, 0; 10, 100, 0, 0, -1, -100, 0; 9878, -1221, 110, 1100, -3, -300, 0; \
        -145, -1450, 970, 11014, -14, -1400, 0; 609553, 4877335, 671160, 1224183, -99940623, 593770\
        1, 0; -57881, -488809, -66619, -116559, 9994054, -594601, -100000000000000000001]",
    );
}

#[test]
fn test_lll_mpf() {
    let test = |s, delta, eta, out_ok, out| {
        let a = IntegerMatrix::from_str(s).unwrap();
        let p = LllParams::new(delta, eta);
        let mut b = a.clone();
        let mut u = IntegerMatrix::identity(a.height());
        let ok = lll_mpf(&mut b, Some(&mut u), p);
        assert_eq!(ok, out_ok);
        if ok {
            assert!(b.is_lll_reduced(p));
        }
        assert_eq!(&u * &a, b);
        assert_eq!(b.to_string(), out);
    };
    test("[1, 0; 5, 1]", 0.99, 0.51, true, "[1, 0; 0, 1]");
    // - leading zero rows, then independent rows
    test("[0, 0; 1, 0; 5, 1]", 0.99, 0.51, true, "[0, 0; 1, 0; 0, 1]");
    // - linearly dependent rows: no attempt is made
    test("[1, 2; 2, 4]", 0.99, 0.51, false, "[1, 2; 2, 4]");
    test(
        "[1, 0; 0, 1; 1, 1]",
        0.99,
        0.51,
        false,
        "[1, 0; 0, 1; 1, 1]",
    );
    // - the first attempt fails and a higher precision succeeds
    test(
        "[-3943464373349, -4481619, 334081; -5, 14510339800810304938, 6710483632310888354; \
        -2885187166767238374112764939953379626048274668833811, 38023159173122215362375001, \
        16186691611141801011640937752672088162]",
        0.99,
        0.51,
        true,
        "[-3943464373349, -4481619, 334081; -15773857493401, 14510339800792378462, 6710483632312224\
        678; -885268722927337451856813694607511600064, 67083308562389714240492692934876475084552420\
        8, -1450568476936545346787042811911404923376453931]",
    );
    // - the precision exceeds the cap: with eta = 1/2, a mu of exactly 1/2 makes the size reduction
    //   oscillate at every precision
    test(
        "[4, 1, 0, 0; 7, 0, 1, 0; 2, 0, 0, 1]",
        0.3,
        0.5,
        false,
        "[-1, -2, 1, 0; -1, 1, -1, 1; 0, -1, 0, 2]",
    );
    // - more than 20 precision increases: the same matrix scaled by 2^230, whose larger elements
    //   raise the cap
    test(
        "[6901746346790563787434755862277025452451108972170386555162524223799296, 17254365866976409\
        46858688965569256363112777243042596638790631055949824, 0, 0; 120780561068834866280108227589\
        84794541789440701298176471534417391648768, 0, 172543658669764094685868896556925636311277724\
        3042596638790631055949824, 0; 3450873173395281893717377931138512726225554486085193277581262\
        111899648, 0, 0, 1725436586697640946858688965569256363112777243042596638790631055949824]",
        0.3,
        0.5,
        false,
        "[-1725436586697640946858688965569256363112777243042596638790631055949824, -345087317339528\
        1893717377931138512726225554486085193277581262111899648, 1725436586697640946858688965569256\
        363112777243042596638790631055949824, 0; -1725436586697640946858688965569256363112777243042\
        596638790631055949824, 17254365866976409468586889655692563631127772430425966387906310559498\
        24, -1725436586697640946858688965569256363112777243042596638790631055949824, 17254365866976\
        40946858688965569256363112777243042596638790631055949824; 345087317339528189371737793113851\
        2726225554486085193277581262111899648, 0, 0, 1725436586697640946858688965569256363112777243\
        042596638790631055949824]",
    );
}

// Whether or not it succeeds, the L^2 algorithm only applies unimodular row operations, so the
// lattice is unchanged and U A = B. Success does not guarantee that the result is reduced, which is
// why lll_mpf checks it.
fn verify_lll_l2_mpf(a: &IntegerMatrix, i: usize) {
    let p = lll_params_for_index(i);
    let prec = lll_prec_for_index(i);
    let mut b = a.clone();
    let mut u = IntegerMatrix::identity(a.height());
    let ok = lll_l2_mpf(&mut b, Some(&mut u), p, prec);
    assert!(b.is_valid());
    assert!(u.is_valid());
    assert_eq!(&u * a, b);
    assert_eq!((&u).determinant().unsigned_abs_ref(), &1u32);
    assert_eq!(a.hermite_normal_form(), (&b).hermite_normal_form());
    let mut c = a.clone();
    assert_eq!(lll_l2_mpf(&mut c, None, p, prec), ok);
    assert_eq!(c, b);

    // Without packing, the result may differ, but the operations are still unimodular.
    let mut b = a.clone();
    let mut u = IntegerMatrix::identity(a.height());
    lll_l2_mpf_with_packing(&mut b, Some(&mut u), p, prec, false);
    assert!(b.is_valid());
    assert_eq!(&u * a, b);
    assert_eq!((&u).determinant().unsigned_abs_ref(), &1u32);

    let mut b = a.clone();
    let mut u = IntegerMatrix::identity(a.height());
    if lll_mpf(&mut b, Some(&mut u), p) {
        assert!(b.is_lll_reduced(p));
    }
    assert_eq!(&u * a, b);
    assert_eq!(a.hermite_normal_form(), (&b).hermite_normal_form());
}

#[test]
fn lll_l2_mpf_properties() {
    let mut i = 0;
    integer_matrix_gen().test_properties(|a| {
        verify_lll_l2_mpf(&a, i);
        i += 1;
    });

    integer_matrix_pair_gen_var_4().test_properties(|(a, b)| {
        verify_lll_l2_mpf(&(a * b), i);
        i += 1;
    });
}

#[test]
fn test_lll_l2_mpf_with_removal() {
    let test = |s, delta, eta, prec, bound, out: &str| {
        let a = IntegerMatrix::from_str(s).unwrap();
        let p = LllParams::new(delta, eta);
        let bound = Natural::from_str(bound).unwrap();
        let mut b = a.clone();
        let newd = lll_l2_mpf_with_removal(&mut b, None, p, prec, &bound);
        assert!(b.is_valid());
        assert_eq!(a.hermite_normal_form(), (&b).hermite_normal_form());
        assert_eq!(format!("({b}, {newd:?})"), out);
    };
    // - the last row is removed early
    test(
        "[3, 1, -1887238, 0, 0; 7, 338, -2, 1, -2]",
        0.99,
        0.51,
        64,
        "0",
        "([3, 1, -1887238, 0, 0; 7, 338, -2, 1, -2], Some(0))",
    );
    // - the last row is not removed early
    test(
        "[98, 1, -1; 1, 1, -1; 3, -2, 0]",
        0.99,
        0.51,
        64,
        "0",
        "([1, 1, -1; 3, -2, 0; 11, 14, 26], Some(0))",
    );
    // - rows are removed at the end
    test(
        "[51, -3; -1, 1702]",
        0.99,
        0.51,
        64,
        "0",
        "([51, -3; 101, 1696], Some(0))",
    );
    test(
        "[51, -3; -1, 1702]",
        0.99,
        0.51,
        128,
        "4096",
        "([51, -3; 101, 1696], Some(1))",
    );
}

#[test]
fn test_lll_mpf_with_removal() {
    let test = |s, delta, eta, bound, out: &str| {
        let a = IntegerMatrix::from_str(s).unwrap();
        let p = LllParams::new(delta, eta);
        let bound = Natural::from_str(bound).unwrap();
        let mut b = a.clone();
        let newd = lll_mpf_with_removal(&mut b, None, p, &bound);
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
    test(
        "[51, -3; -1, 1702]",
        0.99,
        0.51,
        "0",
        "([51, -3; 101, 1696], Some(0))",
    );
    test(
        "[51, -3; -1, 1702]",
        0.99,
        0.51,
        "4096",
        "([51, -3; 101, 1696], Some(1))",
    );
    test(
        "[1000, 0; 504, 861]",
        0.99,
        0.51,
        "800000",
        "([1000, 0; 504, 861], Some(2))",
    );
    // - linearly dependent rows
    test(
        "[1, 2; 2, 4; 3, 7]",
        0.99,
        0.51,
        "0",
        "([1, 2; 2, 4; 3, 7], None)",
    );
}

#[test]
fn lll_mpf_with_removal_properties() {
    let mut i = 0;
    integer_matrix_gen().test_properties(|a| {
        let p = lll_params_for_index(i);
        let bound = lll_removal_bound_for_index(i, &a);
        let mut b = a.clone();
        let mut u = IntegerMatrix::identity(a.height());
        let newd = lll_mpf_with_removal(&mut b, Some(&mut u), p, &bound);
        assert!(b.is_valid());
        assert_eq!(&u * &a, b);
        if let Some(newd) = newd {
            assert!(b.is_lll_reduced_with_removal(p, &bound, u64::exact_from(newd)));
        }
        let mut b = a.clone();
        let newd = lll_l2_mpf_with_removal(&mut b, None, p, lll_prec_for_index(i), &bound);
        assert_eq!((&a).hermite_normal_form(), (&b).hermite_normal_form());
        if let Some(newd) = newd {
            assert!(u64::exact_from(newd) <= b.height());
        }
        i += 1;
    });
}
