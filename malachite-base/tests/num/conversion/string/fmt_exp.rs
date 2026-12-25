// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::arithmetic::traits::UnsignedAbs;
use malachite_base::num::basic::signeds::PrimitiveSigned;
use malachite_base::num::basic::unsigneds::PrimitiveUnsigned;
use malachite_base::num::conversion::string::to_string::BaseFmtWrapper;
use malachite_base::num::conversion::traits::WrappingFrom;
use malachite_base::rounding_modes::RoundingMode::*;
use malachite_base::test_util::generators::{
    signed_gen, signed_unsigned_pair_gen_var_1, signed_unsigned_pair_gen_var_5, unsigned_gen,
    unsigned_pair_gen_var_2, unsigned_pair_gen_var_8,
};
use std::fmt::{Display, LowerExp, UpperExp};

#[test]
fn test_base_fmt_wrapper_lower_exp() {
    fn test<T>(x: T, base: u8, out: &str)
    where
        BaseFmtWrapper<T>: LowerExp,
    {
        assert_eq!(format!("{:e}", BaseFmtWrapper::new(x, base)), out);
    }
    test(0u8, 2, "0e0");
    test(0u16, 16, "0e+0");
    test(1u32, 10, "1e0");
    test(10u64, 16, "ae+0");
    test(1000000000u32, 10, "1e9");
    test(1000000000u32, 2, "1.11011100110101100101e29");
    test(1000000000u32, 16, "3.b9acae+7");
    test(1000000000u64, 36, "g.jdgxse+5");
    test(1000000000u128, 62, "1.5ftgGe+5");
    test(255u8, 16, "f.fe+1");
    test(100usize, 7, "2.02e2");
    test(u128::MAX, 62, "7.n42DGM5Tflk9n8mt7Fhc7e+21");

    test(0i8, 2, "0e0");
    test(-1i16, 10, "-1e0");
    test(-10i32, 16, "-ae+0");
    test(-1000000000i32, 16, "-3.b9acae+7");
    test(-1000000000i64, 62, "-1.5ftgGe+5");
    test(i8::MIN, 2, "-1e7");
    test(i8::MAX, 16, "7.fe+1");

    fn test_prec<T>(x: T, base: u8, prec: usize, out: &str)
    where
        BaseFmtWrapper<T>: LowerExp,
    {
        assert_eq!(format!("{:.prec$e}", BaseFmtWrapper::new(x, base)), out);
    }
    test_prec(0u8, 16, 2, "0.00e+0");
    test_prec(1000000000u32, 16, 2, "3.bae+7");
    test_prec(1000000000u32, 36, 1, "g.je+5");
    test_prec(1000000000u32, 62, 1, "1.6e+5");
    // ties go to even, in an even base
    test_prec(24u8, 16, 0, "2e+1"); // 0x18 is 1.8e+1, a tie, so it rounds to the even 2
    test_prec(40u8, 16, 0, "2e+1"); // 0x28 is 2.8e+1, a tie, so it stays at the even 2
    test_prec(56u8, 16, 0, "4e+1"); // 0x38 is 3.8e+1, a tie, so it rounds to the even 4
    // a carry into a new digit
    test_prec(255u8, 16, 0, "1e+2");
    test_prec(7u8, 2, 1, "1.0e3");
    test_prec(u64::MAX, 2, 3, "1.000e64");
    // padding with zeros
    test_prec(255u8, 16, 4, "f.f000e+1");
    // the same, for negative numbers
    test_prec(-24i8, 16, 0, "-2e+1");
    test_prec(-56i8, 16, 0, "-4e+1");
    test_prec(-1i8, 16, 2, "-1.00e+0");
    test_prec(i8::MIN, 10, 1, "-1.3e2");
    test_prec(i64::MIN, 2, 0, "-1e63");

    // flags, width, fill, and alignment
    let x = BaseFmtWrapper::new(1000000000u32, 16);
    assert_eq!(format!("{x:#e}"), "3.B9ACAe+7");
    assert_eq!(format!("{x:+e}"), "+3.b9acae+7");
    assert_eq!(format!("{x:015e}"), "000003.b9acae+7");
    assert_eq!(format!("{x:*^15e}"), "**3.b9acae+7***");
    let x = BaseFmtWrapper::new(-1000000000i32, 16);
    assert_eq!(format!("{x:#e}"), "-3.B9ACAe+7");
    assert_eq!(format!("{x:+e}"), "-3.b9acae+7");
    assert_eq!(format!("{x:015e}"), "-00003.b9acae+7");
    assert_eq!(format!("{x:*^15e}"), "**-3.b9acae+7**");
    assert_eq!(format!("{x:<15e}|"), "-3.b9acae+7    |");
}

#[test]
fn test_base_fmt_wrapper_upper_exp() {
    fn test<T>(x: T, base: u8, out: &str)
    where
        BaseFmtWrapper<T>: UpperExp,
    {
        assert_eq!(format!("{:E}", BaseFmtWrapper::new(x, base)), out);
    }
    test(0u8, 2, "0E0");
    test(0u16, 16, "0E+0");
    test(1000000000u32, 10, "1E9");
    test(1000000000u32, 16, "3.b9acaE+7");
    test(1000000000u64, 36, "g.jdgxsE+5");
    test(1000000000u128, 62, "1.5ftgGE+5");
    test(-1000000000i32, 16, "-3.b9acaE+7");
    test(i8::MIN, 2, "-1E7");

    let x = BaseFmtWrapper::new(1000000000u32, 16);
    assert_eq!(format!("{x:#E}"), "3.B9ACAE+7");
    assert_eq!(format!("{x:#.2E}"), "3.BAE+7");
    let x = BaseFmtWrapper::new(-1000000000i32, 36);
    assert_eq!(format!("{x:<15E}|"), "-g.jdgxsE+5    |");
}

// Checks `{:e}` and `{:E}`, with and without a precision, of `x` in `base`, against the value's
// digits in that base.
fn base_exp_properties_helper<T: PrimitiveUnsigned>(x: T, base: u8)
where
    BaseFmtWrapper<T>: Display + LowerExp + UpperExp,
{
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
            let shift = u64::wrapping_from(len - prec - 1);
            let q = x.div_round(T::wrapping_from(base).pow(shift), Nearest).0;
            let q_digits = format!("{}", BaseFmtWrapper::new(q, base));
            if q_digits.len() > prec + 1 {
                (q_digits[..=prec].to_string(), len)
            } else {
                (q_digits, len - 1)
            }
        };
        if x == T::ZERO {
            assert_eq!(mantissa_digits, "0".repeat(prec + 1));
            assert_eq!(exponent, format!("{plus}0"));
        } else {
            assert_eq!(mantissa_digits, expected, "{x} {base} {prec}");
            assert_eq!(exponent, format!("{plus}{expected_exponent}"));
        }
    }
}

fn base_fmt_wrapper_exp_properties_helper_unsigned<T: LowerExp + PrimitiveUnsigned + UpperExp>()
where
    BaseFmtWrapper<T>: Display + LowerExp + UpperExp,
{
    // in base 10, a wrapped number is written as the number itself is
    unsigned_pair_gen_var_2::<T, usize>().test_properties(|(x, prec)| {
        let wrapper = BaseFmtWrapper::new(x, 10);
        assert_eq!(format!("{wrapper:e}"), format!("{x:e}"));
        assert_eq!(format!("{wrapper:E}"), format!("{x:E}"));
        assert_eq!(format!("{wrapper:.prec$e}"), format!("{x:.prec$e}"));
        assert_eq!(format!("{wrapper:.prec$E}"), format!("{x:.prec$E}"));
        assert_eq!(format!("{wrapper:+030.prec$e}"), format!("{x:+030.prec$e}"));
        assert_eq!(format!("{wrapper:*^40.prec$E}"), format!("{x:*^40.prec$E}"));
        assert_eq!(format!("{wrapper:<40e}|"), format!("{x:<40e}|"));
    });

    unsigned_pair_gen_var_8::<T, u8>().test_properties(|(x, base)| {
        base_exp_properties_helper(x, base);
    });

    unsigned_gen::<T>().test_properties(|x| {
        for base in 37..=62 {
            base_exp_properties_helper(x, base);
        }
    });
}

fn base_fmt_wrapper_exp_properties_helper_signed<T: LowerExp + PrimitiveSigned + UpperExp>()
where
    BaseFmtWrapper<T>: LowerExp + UpperExp,
    BaseFmtWrapper<<T as UnsignedAbs>::Output>: LowerExp + UpperExp,
{
    // in base 10, a wrapped number is written as the number itself is
    signed_unsigned_pair_gen_var_1::<T, usize>().test_properties(|(x, prec)| {
        let wrapper = BaseFmtWrapper::new(x, 10);
        assert_eq!(format!("{wrapper:e}"), format!("{x:e}"));
        assert_eq!(format!("{wrapper:E}"), format!("{x:E}"));
        assert_eq!(format!("{wrapper:.prec$e}"), format!("{x:.prec$e}"));
        assert_eq!(format!("{wrapper:.prec$E}"), format!("{x:.prec$E}"));
        assert_eq!(format!("{wrapper:+030.prec$e}"), format!("{x:+030.prec$e}"));
        assert_eq!(format!("{wrapper:*^40.prec$E}"), format!("{x:*^40.prec$E}"));
        assert_eq!(format!("{wrapper:<40e}|"), format!("{x:<40e}|"));
    });

    // a negative number is written as its absolute value is, with a `-`
    let check = |x: T, base: u8| {
        let wrapper = BaseFmtWrapper::new(x, base);
        let abs_wrapper = BaseFmtWrapper::new(x.unsigned_abs(), base);
        let sign = if x < T::ZERO { "-" } else { "" };
        assert_eq!(format!("{wrapper:e}"), format!("{sign}{abs_wrapper:e}"));
        assert_eq!(format!("{wrapper:#E}"), format!("{sign}{abs_wrapper:#E}"));
        for prec in 0..6 {
            assert_eq!(
                format!("{wrapper:.prec$e}"),
                format!("{sign}{abs_wrapper:.prec$e}")
            );
        }
    };
    signed_unsigned_pair_gen_var_5::<T, u8>().test_properties(|(x, base)| check(x, base));
    signed_gen::<T>().test_properties(|x| {
        for base in 37..=62 {
            check(x, base);
        }
    });
}

#[test]
fn base_fmt_wrapper_exp_properties() {
    apply_fn_to_unsigneds!(base_fmt_wrapper_exp_properties_helper_unsigned);
    apply_fn_to_signeds!(base_fmt_wrapper_exp_properties_helper_signed);
}
