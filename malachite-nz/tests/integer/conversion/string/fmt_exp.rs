// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::arithmetic::traits::UnsignedAbs;
use malachite_base::num::conversion::string::to_string::BaseFmtWrapper as PrimitiveBaseFmtWrapper;
use malachite_base::strings::{ToLowerExpString, ToUpperExpString};
use malachite_base::test_util::generators::{
    signed_gen, signed_unsigned_pair_gen_var_1, signed_unsigned_pair_gen_var_5,
};
use malachite_nz::integer::Integer;
use malachite_nz::natural::conversion::string::to_string::BaseFmtWrapper;
use malachite_nz::test_util::generators::{
    integer_gen, integer_unsigned_pair_gen_var_1, integer_unsigned_pair_gen_var_2,
};
use std::str::FromStr;

#[test]
fn test_lower_exp() {
    fn test(x: &str, out: &str) {
        let x = Integer::from_str(x).unwrap();
        assert_eq!(format!("{x:e}"), out);
        assert_eq!(format!("{x:E}"), out.replace('e', "E"));
    }
    test("0", "0e0");
    test("1", "1e0");
    test("-1", "-1e0");
    test("123", "1.23e2");
    test("-123", "-1.23e2");
    test("-1200", "-1.2e3");
    test("-1000000000000", "-1e12");
    test("-18446744073709551615", "-1.8446744073709551615e19");
    test("-18446744073709551616", "-1.8446744073709551616e19");
    test("-100000000000000000000000000000000", "-1e32");
    test(
        "-1267650600228229401496703205376",
        "-1.267650600228229401496703205376e30",
    );

    fn test_prec(x: &str, prec: usize, out: &str) {
        let x = Integer::from_str(x).unwrap();
        assert_eq!(format!("{x:.prec$e}"), out);
        assert_eq!(format!("{x:.prec$E}"), out.replace('e', "E"));
    }
    test_prec("0", 2, "0.00e0");
    test_prec("-123", 5, "-1.23000e2");
    test_prec("-123", 0, "-1e2");
    // ties go to even, and a dropped part above a tie rounds up
    test_prec("-1250", 1, "-1.2e3");
    test_prec("-1350", 1, "-1.4e3");
    test_prec("-1251", 1, "-1.3e3");
    // rounding can carry into a new digit
    test_prec("-999", 1, "-1.0e3");
    test_prec("-999999999999999999999999999999", 3, "-1.000e30");
    test_prec("-1267650600228229401496703205376", 3, "-1.268e30");

    // flags, width, fill, and alignment, as for an integer
    let x = Integer::from_str("-1267650600228229401496703205376").unwrap();
    assert_eq!(format!("{x:+.2e}"), "-1.27e30");
    assert_eq!(format!("{x:013.2e}"), "-000001.27e30");
    assert_eq!(format!("{x:>13.2E}"), "     -1.27E30");
    assert_eq!(format!("{x:*^13.2e}"), "**-1.27e30***");
    assert_eq!(format!("{x:<13.2e}|"), "-1.27e30     |");
    let x = -x;
    assert_eq!(format!("{x:+.2e}"), "+1.27e30");
    assert_eq!(format!("{x:+013.2e}"), "+000001.27e30");
}

#[test]
fn lower_exp_properties() {
    // an `Integer` is written as the same value as an `i128` would be, with every option
    signed_unsigned_pair_gen_var_1::<i128, usize>().test_properties(|(i, prec)| {
        let x = Integer::from(i);
        assert_eq!(format!("{x:e}"), format!("{i:e}"));
        assert_eq!(format!("{x:E}"), format!("{i:E}"));
        assert_eq!(format!("{x:.prec$e}"), format!("{i:.prec$e}"));
        assert_eq!(format!("{x:.prec$E}"), format!("{i:.prec$E}"));
        assert_eq!(format!("{x:+.prec$e}"), format!("{i:+.prec$e}"));
        assert_eq!(format!("{x:030.prec$e}"), format!("{i:030.prec$e}"));
        assert_eq!(format!("{x:+030e}"), format!("{i:+030e}"));
        assert_eq!(format!("{x:*^40.prec$E}"), format!("{i:*^40.prec$E}"));
        assert_eq!(format!("{x:<40e}|"), format!("{i:<40e}|"));
    });

    signed_gen::<i128>().test_properties(|i| {
        let x = Integer::from(i);
        for prec in 0..45 {
            assert_eq!(format!("{x:.prec$e}"), format!("{i:.prec$e}"));
        }
    });

    // an `Integer` is written as its absolute value is, with a `-` if it's negative
    integer_unsigned_pair_gen_var_2::<u64>().test_properties(|(x, prec)| {
        let prec = usize::try_from(prec).unwrap();
        let sign = if x < 0u32 { "-" } else { "" };
        let abs = (&x).unsigned_abs();
        let s = format!("{x:e}");
        assert_eq!(s, format!("{sign}{abs:e}"));
        assert_eq!(format!("{x:E}"), format!("{sign}{abs:E}"));
        assert_eq!(x.to_lower_exp_string(), s);
        assert_eq!(x.to_upper_exp_string(), s.replace('e', "E"));
        assert_eq!(format!("{x:.prec$e}"), format!("{sign}{abs:.prec$e}"));
        assert_eq!(format!("{x:.prec$E}"), format!("{sign}{abs:.prec$E}"));
        let neg_sign = if x > 0u32 { "-" } else { "" };
        assert_eq!(format!("{:e}", -&x), format!("{neg_sign}{abs:e}"));
    });
}

#[test]
fn test_base_fmt_wrapper_lower_exp() {
    fn test(x: &str, base: u8, out: &str) {
        let x = Integer::from_str(x).unwrap();
        assert_eq!(format!("{:e}", BaseFmtWrapper::new(&x, base)), out);
    }
    test("0", 2, "0e0");
    test("0", 16, "0e+0");
    test("-1", 10, "-1e0");
    test("-10", 16, "-ae+0");
    test("-1000000000", 10, "-1e9");
    test("-1000000000", 2, "-1.11011100110101100101e29");
    test("-1000000000", 16, "-3.b9acae+7");
    test("1000000000", 36, "g.jdgxse+5");
    test("-1000000000", 62, "-1.5ftgGe+5");

    fn test_prec(x: &str, base: u8, prec: usize, out: &str) {
        let x = Integer::from_str(x).unwrap();
        assert_eq!(format!("{:.prec$e}", BaseFmtWrapper::new(&x, base)), out);
    }
    test_prec("0", 16, 2, "0.00e+0");
    test_prec("-1000000000", 16, 2, "-3.bae+7");
    test_prec("-1000000000", 62, 1, "-1.6e+5");
    // ties go to even, in an even base
    test_prec("-24", 16, 0, "-2e+1");
    test_prec("-40", 16, 0, "-2e+1");
    test_prec("-56", 16, 0, "-4e+1");
    // a carry into a new digit
    test_prec("-255", 16, 0, "-1e+2");
    test_prec("-7", 2, 1, "-1.0e3");

    // flags, width, fill, and alignment
    let x = Integer::from(-1000000000);
    assert_eq!(format!("{:#e}", BaseFmtWrapper::new(&x, 16)), "-3.B9ACAe+7");
    assert_eq!(format!("{:#E}", BaseFmtWrapper::new(&x, 16)), "-3.B9ACAE+7");
    assert_eq!(format!("{:+e}", BaseFmtWrapper::new(&x, 16)), "-3.b9acae+7");
    assert_eq!(
        format!("{:015e}", BaseFmtWrapper::new(&x, 16)),
        "-00003.b9acae+7"
    );
    assert_eq!(
        format!("{:*^15e}", BaseFmtWrapper::new(&x, 16)),
        "**-3.b9acae+7**"
    );
    assert_eq!(
        format!("{:<15E}|", BaseFmtWrapper::new(&x, 36)),
        "-g.jdgxsE+5    |"
    );
    let x = -x;
    assert_eq!(format!("{:+e}", BaseFmtWrapper::new(&x, 16)), "+3.b9acae+7");
}

#[test]
fn base_fmt_wrapper_exp_properties() {
    // in base 10, a wrapped Integer is written as the Integer itself is
    integer_unsigned_pair_gen_var_2::<u64>().test_properties(|(x, prec)| {
        let prec = usize::try_from(prec).unwrap();
        let wrapper = BaseFmtWrapper::new(&x, 10);
        assert_eq!(format!("{wrapper:e}"), format!("{x:e}"));
        assert_eq!(format!("{wrapper:.prec$E}"), format!("{x:.prec$E}"));
        assert_eq!(format!("{wrapper:+020.prec$e}"), format!("{x:+020.prec$e}"));
    });

    // a wrapped Integer is written as its wrapped absolute value is, with a `-` if it's negative
    let check = |x: &Integer, base: u8| {
        let sign = if *x < 0u32 { "-" } else { "" };
        let abs = x.unsigned_abs();
        let wrapper = BaseFmtWrapper::new(x, base);
        let abs_wrapper = BaseFmtWrapper::new(&abs, base);
        assert_eq!(format!("{wrapper:e}"), format!("{sign}{abs_wrapper:e}"));
        assert_eq!(format!("{wrapper:#E}"), format!("{sign}{abs_wrapper:#E}"));
        for prec in 0..6 {
            assert_eq!(
                format!("{wrapper:.prec$e}"),
                format!("{sign}{abs_wrapper:.prec$e}")
            );
        }
    };
    integer_unsigned_pair_gen_var_1::<u8>().test_properties(|(x, base)| check(&x, base));
    integer_gen().test_properties(|x| {
        for base in 37..=62 {
            check(&x, base);
        }
    });

    // a wrapped Integer is written as the same value as a wrapped `i128` would be
    signed_unsigned_pair_gen_var_5::<i128, u8>().test_properties(|(i, base)| {
        let x = Integer::from(i);
        let wrapper = BaseFmtWrapper::new(&x, base);
        let i_wrapper = PrimitiveBaseFmtWrapper::new(i, base);
        assert_eq!(format!("{wrapper:e}"), format!("{i_wrapper:e}"));
        assert_eq!(format!("{wrapper:#E}"), format!("{i_wrapper:#E}"));
        assert_eq!(format!("{wrapper:+030.3e}"), format!("{i_wrapper:+030.3e}"));
    });
    signed_gen::<i128>().test_properties(|i| {
        let x = Integer::from(i);
        for base in 37..=62 {
            let wrapper = BaseFmtWrapper::new(&x, base);
            let i_wrapper = PrimitiveBaseFmtWrapper::new(i, base);
            assert_eq!(format!("{wrapper:e}"), format!("{i_wrapper:e}"));
            assert_eq!(format!("{wrapper:.2E}"), format!("{i_wrapper:.2E}"));
        }
    });
}
