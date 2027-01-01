// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::basic::traits::One;
use malachite_base::num::conversion::traits::ToStringBase;
use malachite_base::num::number_theory::traits::Factorial;
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::BigExponentFloat;
use malachite_float::big_exponent_float::ComparableBigExponentFloatRef;
use malachite_float::test_util::generators::{
    natural_factorial_prec_and_rm_gen, natural_factorial_prec_gen,
    natural_unsigned_rounding_mode_triple_gen_var_3,
};
use malachite_nz::natural::Natural;
use malachite_nz::test_util::generators::natural_unsigned_pair_gen_var_7;
use std::cmp::Ordering::{self, *};

// Computes the factorial in both ways, and compares it with the exact one, rounded, if n isn't too
// large.
#[allow(clippy::needless_pass_by_value)]
fn factorial_prec_round_all(
    n: Natural,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    let (f, o) = BigExponentFloat::factorial_prec_round_ref(&n, prec, rm);
    assert!(f.is_valid());
    let (f_alt, o_alt) = BigExponentFloat::factorial_prec_round(n.clone(), prec, rm);
    assert_eq!(
        ComparableBigExponentFloatRef(&f_alt),
        ComparableBigExponentFloatRef(&f)
    );
    assert_eq!(o_alt, o);
    if let Ok(n) = u64::try_from(&n)
        && n <= 20000
    {
        let (f_alt, o_alt) =
            BigExponentFloat::from_natural_prec_round(Natural::factorial(n), prec, rm);
        assert_eq!(
            ComparableBigExponentFloatRef(&f_alt),
            ComparableBigExponentFloatRef(&f)
        );
        assert_eq!(o_alt, o);
    }
    (f, o)
}

#[test]
fn test_factorial_prec_round() {
    let test = |s, prec, rm: RoundingMode, out: &str, o_out: Ordering| {
        let n = Natural::from_str(s).unwrap();
        let (f, o) = factorial_prec_round_all(n, prec, rm);
        oracle_row!(
            "azurite",
            "az_big_exponent_float_factorial",
            "BigExponentFloat::factorial_prec_round({s}, {prec}, {rm}) = ({:#x}, {o:?})",
            f
        );
        assert_eq!(f.to_string_base(16), out);
        assert_eq!(o, o_out);
    };
    // - the exact factorial is rounded
    test("0", 1, Nearest, "1.0", Equal);
    test("0", 20, Floor, "1.0", Equal);
    test("0", 20, Ceiling, "1.0", Equal);
    test("0", 20, Down, "1.0", Equal);
    test("0", 20, Up, "1.0", Equal);
    test("0", 20, Nearest, "1.0", Equal);
    test("0", 53, Nearest, "1.0", Equal);
    test("1", 1, Nearest, "1.0", Equal);
    test("1", 20, Floor, "1.0", Equal);
    test("1", 20, Ceiling, "1.0", Equal);
    test("1", 20, Down, "1.0", Equal);
    test("1", 20, Up, "1.0", Equal);
    test("1", 20, Nearest, "1.0", Equal);
    test("1", 53, Nearest, "1.0", Equal);
    test("2", 1, Nearest, "2.0", Equal);
    test("2", 20, Floor, "2.0", Equal);
    test("2", 20, Ceiling, "2.0", Equal);
    test("2", 20, Down, "2.0", Equal);
    test("2", 20, Up, "2.0", Equal);
    test("2", 20, Nearest, "2.0", Equal);
    test("2", 53, Nearest, "2.0", Equal);
    test("3", 1, Nearest, "8.0", Greater);
    test("3", 20, Floor, "6.0", Equal);
    test("3", 20, Ceiling, "6.0", Equal);
    test("3", 20, Down, "6.0", Equal);
    test("3", 20, Up, "6.0", Equal);
    test("3", 20, Nearest, "6.0", Equal);
    test("3", 53, Nearest, "6.0", Equal);
    test("5", 1, Nearest, "8.0E+1", Greater);
    test("5", 20, Floor, "78.0", Equal);
    test("5", 20, Ceiling, "78.0", Equal);
    test("5", 20, Down, "78.0", Equal);
    test("5", 20, Up, "78.0", Equal);
    test("5", 20, Nearest, "78.0", Equal);
    test("5", 53, Nearest, "78.0", Equal);
    test("10", 1, Nearest, "4.0E+5", Greater);
    test("10", 20, Floor, "3.75fE+5", Equal);
    test("10", 20, Ceiling, "3.75fE+5", Equal);
    test("10", 20, Down, "3.75fE+5", Equal);
    test("10", 20, Up, "3.75fE+5", Equal);
    test("10", 20, Nearest, "3.75fE+5", Equal);
    test("10", 53, Nearest, "3.75fE+5", Equal);
    test("20", 1, Nearest, "2.0E+15", Less);
    test("20", 20, Floor, "2.1c364E+15", Less);
    test("20", 20, Ceiling, "2.1c368E+15", Greater);
    test("20", 20, Down, "2.1c364E+15", Less);
    test("20", 20, Up, "2.1c368E+15", Greater);
    test("20", 20, Nearest, "2.1c368E+15", Greater);
    test("20", 53, Nearest, "2.1c3677c82b4E+15", Equal);
    test("100", 1, Nearest, "2.0E+131", Greater);
    test("100", 20, Floor, "1.b3096E+131", Less);
    test("100", 20, Ceiling, "1.b3098E+131", Greater);
    test("100", 20, Down, "1.b3096E+131", Less);
    test("100", 20, Up, "1.b3098E+131", Greater);
    test("100", 20, Nearest, "1.b3096E+131", Less);
    test("100", 53, Nearest, "1.b30964ec395dcE+131", Less);
    test("1000", 1, Nearest, "2.0E+2132", Less);
    test("1000", 20, Floor, "2.a2a74E+2132", Less);
    test("1000", 20, Ceiling, "2.a2a78E+2132", Greater);
    test("1000", 20, Down, "2.a2a74E+2132", Less);
    test("1000", 20, Up, "2.a2a78E+2132", Greater);
    test("1000", 20, Nearest, "2.a2a78E+2132", Greater);
    test("1000", 53, Nearest, "2.a2a773338969cE+2132", Greater);
    test("1712", 1, Nearest, "4.0E+3981", Less);
    test("1712", 20, Floor, "4.937cE+3981", Less);
    test("1712", 20, Ceiling, "4.937c8E+3981", Greater);
    test("1712", 20, Down, "4.937cE+3981", Less);
    test("1712", 20, Up, "4.937c8E+3981", Greater);
    test("1712", 20, Nearest, "4.937cE+3981", Less);
    test("1712", 53, Nearest, "4.937c1ac1afc94E+3981", Greater);
    test("5", 4, Exact, "78.0", Equal);
    test("20", 100, Exact, "2.1c3677c82b4E+15", Equal);
    // - the gamma function is used
    test("1713", 1, Nearest, "2.0E+3984", Greater);
    test("1713", 20, Floor, "1.e9eeE+3984", Less);
    test("1713", 20, Ceiling, "1.e9ee2E+3984", Greater);
    test("1713", 20, Down, "1.e9eeE+3984", Less);
    test("1713", 20, Up, "1.e9ee2E+3984", Greater);
    test("1713", 20, Nearest, "1.e9ee2E+3984", Greater);
    test("1713", 53, Nearest, "1.e9ee16f0a0941E+3984", Less);
    test(
        "1713",
        100,
        Nearest,
        "1.e9ee16f0a0941436c2f49e5a2E+3984",
        Greater,
    );
    test("10000", 1, Nearest, "4.0E+29614", Less);
    test("10000", 20, Floor, "4.6ab38E+29614", Less);
    test("10000", 20, Ceiling, "4.6ab4E+29614", Greater);
    test("10000", 20, Down, "4.6ab38E+29614", Less);
    test("10000", 20, Up, "4.6ab4E+29614", Greater);
    test("10000", 20, Nearest, "4.6ab38E+29614", Less);
    test("10000", 53, Nearest, "4.6ab3ae489662E+29614", Less);
    test(
        "10000",
        100,
        Nearest,
        "4.6ab3ae48966202d0fde097bf8E+29614",
        Less,
    );
    test("123456", 1, Nearest, "4.0E+477497", Less);
    test("123456", 20, Floor, "5.72dfE+477497", Less);
    test("123456", 20, Ceiling, "5.72df8E+477497", Greater);
    test("123456", 20, Down, "5.72dfE+477497", Less);
    test("123456", 20, Up, "5.72df8E+477497", Greater);
    test("123456", 20, Nearest, "5.72dfE+477497", Less);
    test("123456", 53, Nearest, "5.72df39861d0e4E+477497", Greater);
    test(
        "123456",
        100,
        Nearest,
        "5.72df39861d0e360f06ed40b4E+477497",
        Less,
    );
    test("10000000", 1, Nearest, "2.0E+54527007", Less);
    test("10000000", 20, Floor, "2.46574E+54527007", Less);
    test("10000000", 20, Ceiling, "2.46578E+54527007", Greater);
    test("10000000", 20, Down, "2.46574E+54527007", Less);
    test("10000000", 20, Up, "2.46578E+54527007", Greater);
    test("10000000", 20, Nearest, "2.46578E+54527007", Greater);
    test(
        "10000000",
        53,
        Nearest,
        "2.46577a28ae69cE+54527007",
        Greater,
    );
    test(
        "10000000",
        100,
        Nearest,
        "2.46577a28ae69bbe622366317E+54527007",
        Greater,
    );
    test("44787927", 1, Nearest, "2.0E+268435453", Greater);
    test("44787927", 20, Floor, "1.e6b22E+268435453", Less);
    test("44787927", 20, Ceiling, "1.e6b24E+268435453", Greater);
    test("44787927", 20, Down, "1.e6b22E+268435453", Less);
    test("44787927", 20, Up, "1.e6b24E+268435453", Greater);
    test("44787927", 20, Nearest, "1.e6b24E+268435453", Greater);
    test("44787927", 53, Nearest, "1.e6b2307c9c5beE+268435453", Less);
    test(
        "44787927",
        100,
        Nearest,
        "1.e6b2307c9c5be506f5c36550cE+268435453",
        Greater,
    );
    test("44787928", 20, Floor, "5.13448E+268435459", Less);
    test("44787928", 20, Ceiling, "5.1345E+268435459", Greater);
    test("44787928", 20, Down, "5.13448E+268435459", Less);
    test("44787928", 20, Up, "5.1345E+268435459", Greater);
    test("44787928", 20, Nearest, "5.13448E+268435459", Less);
    test("60000000", 20, Floor, "3.38a1E+365936465", Less);
    test("60000000", 20, Ceiling, "3.38a14E+365936465", Greater);
    test("60000000", 20, Down, "3.38a1E+365936465", Less);
    test("60000000", 20, Up, "3.38a14E+365936465", Greater);
    test("60000000", 20, Nearest, "3.38a1E+365936465", Less);
    test("134217727", 20, Floor, "2.5cfdE+857560848", Less);
    test("134217727", 20, Ceiling, "2.5cfd4E+857560848", Greater);
    test("134217727", 20, Down, "2.5cfdE+857560848", Less);
    test("134217727", 20, Up, "2.5cfd4E+857560848", Greater);
    test("134217727", 20, Nearest, "2.5cfdE+857560848", Less);
    test("134217728", 20, Floor, "1.2e7e8E+857560855", Less);
    test("134217728", 20, Ceiling, "1.2e7eaE+857560855", Greater);
    test("134217728", 20, Down, "1.2e7e8E+857560855", Less);
    test("134217728", 20, Up, "1.2e7eaE+857560855", Greater);
    test("134217728", 20, Nearest, "1.2e7e8E+857560855", Less);
    test(
        "18446744073709551615",
        20,
        Floor,
        "3.92beE+288494648630430664602",
        Less,
    );
    test(
        "18446744073709551615",
        20,
        Ceiling,
        "3.92be4E+288494648630430664602",
        Greater,
    );
    test(
        "18446744073709551615",
        20,
        Down,
        "3.92beE+288494648630430664602",
        Less,
    );
    test(
        "18446744073709551615",
        20,
        Up,
        "3.92be4E+288494648630430664602",
        Greater,
    );
    test(
        "18446744073709551615",
        20,
        Nearest,
        "3.92be4E+288494648630430664602",
        Greater,
    );
    test(
        "1000000000000000000000000000000",
        20,
        Floor,
        "7.d2ce8E+24553786951432976757187414550932",
        Less,
    );
    test(
        "1000000000000000000000000000000",
        20,
        Ceiling,
        "7.d2cfE+24553786951432976757187414550932",
        Greater,
    );
    test(
        "1000000000000000000000000000000",
        20,
        Down,
        "7.d2ce8E+24553786951432976757187414550932",
        Less,
    );
    test(
        "1000000000000000000000000000000",
        20,
        Up,
        "7.d2cfE+24553786951432976757187414550932",
        Greater,
    );
    test(
        "1000000000000000000000000000000",
        20,
        Nearest,
        "7.d2ce8E+24553786951432976757187414550932",
        Less,
    );
    test(
        "100000000000000000000000000000000000000000000000000",
        20,
        Floor,
        "1.ca82aE+4116342742586978849653901169836690416395373092426922",
        Less,
    );
    test(
        "100000000000000000000000000000000000000000000000000",
        20,
        Ceiling,
        "1.ca82cE+4116342742586978849653901169836690416395373092426922",
        Greater,
    );
    test(
        "100000000000000000000000000000000000000000000000000",
        20,
        Down,
        "1.ca82aE+4116342742586978849653901169836690416395373092426922",
        Less,
    );
    test(
        "100000000000000000000000000000000000000000000000000",
        20,
        Up,
        "1.ca82cE+4116342742586978849653901169836690416395373092426922",
        Greater,
    );
    test(
        "100000000000000000000000000000000000000000000000000",
        20,
        Nearest,
        "1.ca82aE+4116342742586978849653901169836690416395373092426922",
        Less,
    );
}

#[test]
#[should_panic]
fn factorial_prec_round_fail_1() {
    BigExponentFloat::factorial_prec_round(Natural::from(5u32), 0, Nearest);
}

#[test]
#[should_panic]
fn factorial_prec_round_fail_2() {
    BigExponentFloat::factorial_prec_round(Natural::from(5u32), 3, Exact);
}

#[test]
#[should_panic]
fn factorial_prec_round_ref_fail_1() {
    BigExponentFloat::factorial_prec_round_ref(&Natural::from(5u32), 0, Nearest);
}

#[test]
#[should_panic]
fn factorial_prec_round_ref_fail_2() {
    BigExponentFloat::factorial_prec_round_ref(&Natural::from(5u32), 3, Exact);
}

#[test]
#[should_panic]
fn factorial_prec_round_fail_3() {
    BigExponentFloat::factorial_prec_round(Natural::from(1000000u32), 20, Exact);
}

#[test]
#[should_panic]
fn factorial_prec_round_ref_fail_3() {
    BigExponentFloat::factorial_prec_round_ref(&Natural::from(1000000u32), 20, Exact);
}

#[test]
#[should_panic]
fn factorial_prec_fail_1() {
    BigExponentFloat::factorial_prec(Natural::from(5u32), 0);
}

#[test]
#[should_panic]
fn factorial_prec_ref_fail_1() {
    BigExponentFloat::factorial_prec_ref(&Natural::from(5u32), 0);
}

// The bounds of a factorial that is rounded exactly need not be representable exactly.
fn rm_or_nearest(rm: RoundingMode) -> RoundingMode {
    if rm == Exact { Nearest } else { rm }
}

#[allow(clippy::needless_pass_by_value)]
fn factorial_prec_round_helper(n: Natural, prec: u64, rm: RoundingMode) {
    let f = factorial_prec_round_all(n.clone(), prec, rm).0;
    assert!(f > 0u32);

    // n! = n * (n - 1)!
    if n != 0u32 {
        let wprec = prec + 64;
        let m = &n - Natural::ONE;
        let n = BigExponentFloat::from(&n);
        let lo = &n * BigExponentFloat::factorial_prec_round_ref(&m, wprec, Floor).0;
        let hi = n * BigExponentFloat::factorial_prec_round(m, wprec, Ceiling).0;
        assert!(lo.round_to_prec_round(prec, rm_or_nearest(rm)).0 <= f);
        assert!(hi.round_to_prec_round(prec, rm_or_nearest(rm)).0 >= f);
    }
}

#[test]
fn factorial_prec_round_properties() {
    natural_factorial_prec_and_rm_gen()
        .test_properties(|(n, prec, rm)| factorial_prec_round_helper(n, prec, rm));
    natural_unsigned_rounding_mode_triple_gen_var_3()
        .test_properties(|(n, prec, rm)| factorial_prec_round_helper(n, prec, rm));
}

#[test]
fn factorial_prec_properties() {
    for g in [natural_factorial_prec_gen(), natural_unsigned_pair_gen_var_7()] {
        g.test_properties(|(n, prec)| {
            let (f, o) = BigExponentFloat::factorial_prec_ref(&n, prec);
            assert!(f.is_valid());
            let (f_alt, o_alt) = BigExponentFloat::factorial_prec(n.clone(), prec);
            assert_eq!(
                ComparableBigExponentFloatRef(&f_alt),
                ComparableBigExponentFloatRef(&f)
            );
            assert_eq!(o_alt, o);
            let (f_alt, o_alt) = BigExponentFloat::factorial_prec_round(n, prec, Nearest);
            assert_eq!(
                ComparableBigExponentFloatRef(&f_alt),
                ComparableBigExponentFloatRef(&f)
            );
            assert_eq!(o_alt, o);
        });
    }
}
