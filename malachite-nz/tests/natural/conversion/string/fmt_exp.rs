// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::arithmetic::traits::{DivRound, Pow};
use malachite_base::num::conversion::string::to_string::BaseFmtWrapper as PrimitiveBaseFmtWrapper;
use malachite_base::rounding_modes::RoundingMode::*;
use malachite_base::strings::{ToLowerExpString, ToUpperExpString};
use malachite_base::test_util::generators::{
    unsigned_gen, unsigned_pair_gen_var_2, unsigned_pair_gen_var_8,
};
use malachite_nz::natural::Natural;
use malachite_nz::natural::conversion::string::to_string::BaseFmtWrapper;
use malachite_nz::test_util::generators::{
    natural_gen, natural_unsigned_pair_gen_var_3, natural_unsigned_pair_gen_var_4,
};
use std::str::FromStr;

#[test]
fn test_lower_exp() {
    fn test(x: &str, out: &str) {
        let x = Natural::from_str(x).unwrap();
        assert_eq!(format!("{x:e}"), out);
        assert_eq!(format!("{x:E}"), out.replace('e', "E"));
    }
    test("0", "0e0");
    test("1", "1e0");
    test("123", "1.23e2");
    test("1200", "1.2e3");
    test("1000000000000", "1e12");
    test("18446744073709551615", "1.8446744073709551615e19");
    test("18446744073709551616", "1.8446744073709551616e19");
    test("100000000000000000000000000000000", "1e32");
    test(
        "1267650600228229401496703205376",
        "1.267650600228229401496703205376e30",
    );

    fn test_prec(x: &str, prec: usize, out: &str) {
        let x = Natural::from_str(x).unwrap();
        assert_eq!(format!("{x:.prec$e}"), out);
        assert_eq!(format!("{x:.prec$E}"), out.replace('e', "E"));
    }
    test_prec("0", 0, "0e0");
    test_prec("0", 2, "0.00e0");
    test_prec("123", 5, "1.23000e2");
    test_prec("123", 0, "1e2");
    // ties go to even, and a dropped part above a tie rounds up
    test_prec("1250", 1, "1.2e3");
    test_prec("1350", 1, "1.4e3");
    test_prec("1251", 1, "1.3e3");
    test_prec("25", 0, "2e1");
    test_prec("35", 0, "4e1");
    // rounding can carry into a new digit
    test_prec("999", 1, "1.0e3");
    test_prec("999", 0, "1e3");
    // the same, for multi-limb values
    test_prec("125000000000000000000000000000", 1, "1.2e29");
    test_prec("135000000000000000000000000000", 1, "1.4e29");
    test_prec("125000000000000000000000000001", 1, "1.3e29");
    test_prec("999999999999999999999999999999", 3, "1.000e30");
    test_prec("999999999999999999999999999999", 0, "1e30");
    test_prec("1267650600228229401496703205376", 3, "1.268e30");
    test_prec(
        "1267650600228229401496703205376",
        40,
        "1.2676506002282294014967032053760000000000e30",
    );

    // flags, width, fill, and alignment, as for an integer
    let x = Natural::from_str("1267650600228229401496703205376").unwrap();
    assert_eq!(format!("{x:+.2e}"), "+1.27e30");
    assert_eq!(format!("{x:012.2e}"), "000001.27e30");
    assert_eq!(format!("{x:+012.2e}"), "+00001.27e30");
    assert_eq!(format!("{x:>12.2E}"), "     1.27E30");
    assert_eq!(format!("{x:*^12.2e}"), "**1.27e30***");
    assert_eq!(format!("{x:<12.2e}|"), "1.27e30     |");
}

#[test]
fn lower_exp_properties() {
    // a `Natural` is written as the same value as a `u128` would be, with every option
    unsigned_pair_gen_var_2::<u128, usize>().test_properties(|(u, prec)| {
        let x = Natural::from(u);
        assert_eq!(format!("{x:e}"), format!("{u:e}"));
        assert_eq!(format!("{x:E}"), format!("{u:E}"));
        assert_eq!(format!("{x:.prec$e}"), format!("{u:.prec$e}"));
        assert_eq!(format!("{x:.prec$E}"), format!("{u:.prec$E}"));
        assert_eq!(format!("{x:+.prec$e}"), format!("{u:+.prec$e}"));
        assert_eq!(format!("{x:030.prec$e}"), format!("{u:030.prec$e}"));
        assert_eq!(format!("{x:+030e}"), format!("{u:+030e}"));
        assert_eq!(format!("{x:*^40.prec$E}"), format!("{u:*^40.prec$E}"));
        assert_eq!(format!("{x:<40e}|"), format!("{u:<40e}|"));
    });

    unsigned_gen::<u128>().test_properties(|u| {
        let x = Natural::from(u);
        for prec in 0..45 {
            assert_eq!(format!("{x:.prec$e}"), format!("{u:.prec$e}"));
        }
    });

    // without a precision, the digits are the value's, with trailing zeros removed
    natural_gen().test_properties(|x| {
        let s = format!("{x:e}");
        assert_eq!(format!("{x:E}"), s.replace('e', "E"));
        assert_eq!(x.to_lower_exp_string(), s);
        assert_eq!(x.to_upper_exp_string(), s.replace('e', "E"));
        let (mantissa, exponent) = s.split_once('e').unwrap();
        let digits = x.to_string();
        assert_eq!(usize::from_str(exponent).unwrap(), digits.len() - 1);
        let trimmed = digits.trim_end_matches('0');
        let trimmed = if trimmed.is_empty() { "0" } else { trimmed };
        assert_eq!(mantissa.replace('.', ""), trimmed);
        assert_eq!(mantissa.contains('.'), trimmed.len() > 1);
        assert_eq!(&mantissa[..1], &trimmed[..1]);
    });

    // with a precision p, the digits are the value divided by a power of 10 and rounded to nearest,
    // ties to even, to p + 1 digits
    natural_unsigned_pair_gen_var_4::<u64>().test_properties(|(x, prec)| {
        let prec = usize::try_from(prec).unwrap();
        let s = format!("{x:.prec$e}");
        assert_eq!(format!("{x:.prec$E}"), s.replace('e', "E"));
        let (mantissa, exponent) = s.split_once('e').unwrap();
        let exponent = usize::from_str(exponent).unwrap();
        let mantissa_digits = mantissa.replace('.', "");
        assert_eq!(mantissa_digits.len(), prec + 1);
        assert_eq!(mantissa.contains('.'), prec > 0);
        let len = x.to_string().len();
        if x == 0u32 {
            assert_eq!(exponent, 0);
            assert!(mantissa_digits.bytes().all(|b| b == b'0'));
        } else if len <= prec + 1 {
            // no rounding: the digits, padded with zeros
            assert_eq!(exponent, len - 1);
            assert_eq!(
                Natural::from_str(&mantissa_digits).unwrap(),
                &x * Natural::from(10u32).pow(u64::try_from(prec + 1 - len).unwrap())
            );
        } else {
            let shift = u64::try_from(len - prec - 1).unwrap();
            let q = (&x).div_round(Natural::from(10u32).pow(shift), Nearest).0;
            let q_len = q.to_string().len();
            if q_len > prec + 1 {
                // the rounding carried into a new digit, so q is a power of 10
                assert_eq!(exponent, len);
                assert_eq!(
                    Natural::from_str(&mantissa_digits).unwrap() * Natural::from(10u32),
                    q
                );
            } else {
                assert_eq!(exponent, len - 1);
                assert_eq!(Natural::from_str(&mantissa_digits).unwrap(), q);
            }
        }
    });
}

#[test]
fn test_base_fmt_wrapper_lower_exp() {
    fn test(x: &str, base: u8, out: &str) {
        let x = Natural::from_str(x).unwrap();
        assert_eq!(format!("{:e}", BaseFmtWrapper::new(&x, base)), out);
    }
    test("0", 2, "0e0");
    test("0", 16, "0e+0");
    test("1", 10, "1e0");
    test("10", 16, "ae+0");
    test("1000000000", 10, "1e9");
    test("1000000000", 2, "1.11011100110101100101e29");
    test("1000000000", 16, "3.b9acae+7");
    test("1000000000", 36, "g.jdgxse+5");
    test("1000000000", 62, "1.5ftgGe+5");
    test("255", 16, "f.fe+1");
    test("100", 7, "2.02e2");

    fn test_prec(x: &str, base: u8, prec: usize, out: &str) {
        let x = Natural::from_str(x).unwrap();
        assert_eq!(format!("{:.prec$e}", BaseFmtWrapper::new(&x, base)), out);
    }
    test_prec("0", 16, 2, "0.00e+0");
    test_prec("1000000000", 16, 2, "3.bae+7");
    test_prec("1000000000", 36, 1, "g.je+5");
    test_prec("1000000000", 62, 1, "1.6e+5");
    // ties go to even, in an even base
    test_prec("24", 16, 0, "2e+1"); // 0x18 is 1.8e+1, a tie, so it rounds to the even 2
    test_prec("40", 16, 0, "2e+1"); // 0x28 is 2.8e+1, a tie, so it stays at the even 2
    test_prec("56", 16, 0, "4e+1"); // 0x38 is 3.8e+1, a tie, so it rounds to the even 4
    // a carry into a new digit
    test_prec("255", 16, 0, "1e+2");
    test_prec("7", 2, 1, "1.0e3");
    // padding with zeros
    test_prec("255", 16, 4, "f.f000e+1");

    // flags, width, fill, and alignment
    let x = Natural::from(1000000000u32);
    assert_eq!(format!("{:#e}", BaseFmtWrapper::new(&x, 16)), "3.B9ACAe+7");
    assert_eq!(format!("{:#E}", BaseFmtWrapper::new(&x, 16)), "3.B9ACAE+7");
    assert_eq!(format!("{:+e}", BaseFmtWrapper::new(&x, 16)), "+3.b9acae+7");
    assert_eq!(
        format!("{:015e}", BaseFmtWrapper::new(&x, 16)),
        "000003.b9acae+7"
    );
    assert_eq!(
        format!("{:*^15e}", BaseFmtWrapper::new(&x, 16)),
        "**3.b9acae+7***"
    );
    assert_eq!(
        format!("{:<15E}|", BaseFmtWrapper::new(&x, 36)),
        "g.jdgxsE+5     |"
    );
}

// Checks `{:e}` and `{:E}`, with and without a precision, of `x` in `base`, against the value's
// digits in that base.
fn base_exp_properties_helper(x: &Natural, base: u8) {
    let wrapper = BaseFmtWrapper::new(x, base);
    let plus = if base >= 15 { "+" } else { "" };
    let s = format!("{wrapper:e}");
    let (mantissa, exponent) = s.rsplit_once('e').unwrap();
    // `E` differs only in the exponent marker, since `e` and `E` can be digits
    let upper = format!("{wrapper:E}");
    assert_eq!(upper.rsplit_once('E').unwrap(), (mantissa, exponent));
    let digits = format!("{wrapper}");
    let trimmed = digits.trim_end_matches('0');
    let trimmed = if trimmed.is_empty() { "0" } else { trimmed };
    assert_eq!(mantissa.replace('.', ""), trimmed);
    assert_eq!(mantissa.contains('.'), trimmed.len() > 1);
    assert_eq!(exponent, format!("{plus}{}", digits.len() - 1));
    for prec in 0..6 {
        let s = format!("{wrapper:.prec$e}");
        let (mantissa, exponent) = s.rsplit_once('e').unwrap();
        let mantissa_digits = mantissa.replace('.', "");
        assert_eq!(mantissa_digits.len(), prec + 1);
        let len = digits.len();
        let (expected, expected_exponent) = if len <= prec + 1 {
            (format!("{digits:0<width$}", width = prec + 1), len - 1)
        } else {
            let shift = u64::try_from(len - prec - 1).unwrap();
            let q = x.div_round(Natural::from(base).pow(shift), Nearest).0;
            let q_digits = format!("{}", BaseFmtWrapper::new(&q, base));
            if q_digits.len() > prec + 1 {
                (q_digits[..=prec].to_string(), len)
            } else {
                (q_digits, len - 1)
            }
        };
        if *x == 0u32 {
            assert_eq!(mantissa_digits, "0".repeat(prec + 1));
            assert_eq!(exponent, format!("{plus}0"));
        } else {
            assert_eq!(mantissa_digits, expected, "{x} {base} {prec}");
            assert_eq!(exponent, format!("{plus}{expected_exponent}"));
        }
    }
}

#[test]
fn base_fmt_wrapper_exp_properties() {
    // in base 10, a wrapped Natural is written as the Natural itself is
    natural_unsigned_pair_gen_var_4::<u64>().test_properties(|(x, prec)| {
        let prec = usize::try_from(prec).unwrap();
        let wrapper = BaseFmtWrapper::new(&x, 10);
        assert_eq!(format!("{wrapper:e}"), format!("{x:e}"));
        assert_eq!(format!("{wrapper:.prec$E}"), format!("{x:.prec$E}"));
        assert_eq!(format!("{wrapper:+020.prec$e}"), format!("{x:+020.prec$e}"));
    });

    natural_unsigned_pair_gen_var_3::<u8>().test_properties(|(x, base)| {
        base_exp_properties_helper(&x, base);
    });

    natural_gen().test_properties(|x| {
        for base in 37..=62 {
            base_exp_properties_helper(&x, base);
        }
    });

    // a wrapped Natural is written as the same value as a wrapped `u128` would be
    unsigned_pair_gen_var_8::<u128, u8>().test_properties(|(u, base)| {
        let x = Natural::from(u);
        let wrapper = BaseFmtWrapper::new(&x, base);
        let u_wrapper = PrimitiveBaseFmtWrapper::new(u, base);
        assert_eq!(format!("{wrapper:e}"), format!("{u_wrapper:e}"));
        assert_eq!(format!("{wrapper:#E}"), format!("{u_wrapper:#E}"));
        assert_eq!(format!("{wrapper:+030.3e}"), format!("{u_wrapper:+030.3e}"));
    });
    unsigned_gen::<u128>().test_properties(|u| {
        let x = Natural::from(u);
        for base in 37..=62 {
            let wrapper = BaseFmtWrapper::new(&x, base);
            let u_wrapper = PrimitiveBaseFmtWrapper::new(u, base);
            assert_eq!(format!("{wrapper:e}"), format!("{u_wrapper:e}"));
            assert_eq!(format!("{wrapper:.2E}"), format!("{u_wrapper:.2E}"));
        }
    });
}
