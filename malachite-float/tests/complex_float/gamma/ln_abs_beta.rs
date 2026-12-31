// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::test_util::generators::{
    complex_float_ln_beta_part_precs_and_rms_gen, complex_float_ln_beta_rms_gen,
    complex_float_pair_part_precs_gen,
};
use malachite_float::{ComparableFloatRef, ComplexFloat};
use std::cmp::Ordering::{self, *};
use std::cmp::max;

#[test]
fn test_ln_abs_beta_prec_round() {
    let test = |s, t, prec: u64, rm: RoundingMode, out: &str, o_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let y = ComplexFloat::from_str(t).unwrap();
        let (z, o) = x.ln_abs_beta_prec_round_ref_ref(&y, prec, rm);
        oracle_row!(
            "azurite",
            "az_complex_float",
            "({:#x}).ln_abs_beta_prec_round_ref_ref({:#x}, {prec}, {rm}) = ({:#x}, {o:?})",
            malachite_float::ComparableComplexFloatRef(&x),
            malachite_float::ComparableComplexFloatRef(&y),
            ComparableFloatRef(&z)
        );
        assert!(z.is_valid());
        assert_eq!(o, o_out);
        for (z, o) in [
            x.clone().ln_abs_beta_prec_round(y.clone(), prec, rm),
            x.clone().ln_abs_beta_prec_round_val_ref(&y, prec, rm),
            x.ln_abs_beta_prec_round_ref_val(y.clone(), prec, rm),
            x.ln_abs_beta_prec_round_ref_ref(&y, prec, rm),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableFloatRef(&z).to_string(), out);
            assert_eq!(o, o_out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        1,
        Floor,
        "-4.0#1",
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        1,
        Ceiling,
        "-2.0#1",
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        1,
        Down,
        "-2.0#1",
        Greater,
    );
    test("0.33333333-2.7182818i", "1.5+0.5i", 1, Up, "-4.0#1", Less);
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        1,
        Nearest,
        "-2.0#1",
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        10,
        Floor,
        "-2.3125#10",
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        10,
        Ceiling,
        "-2.3086#10",
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        10,
        Down,
        "-2.3086#10",
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        10,
        Up,
        "-2.3125#10",
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        10,
        Nearest,
        "-2.3125#10",
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        53,
        Floor,
        "-2.3120940880844487#53",
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        53,
        Ceiling,
        "-2.3120940880844483#53",
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        53,
        Down,
        "-2.3120940880844483#53",
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        53,
        Up,
        "-2.3120940880844487#53",
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        53,
        Nearest,
        "-2.3120940880844483#53",
        Greater,
    );
    test("-3.1415927+0.1i", "2.5-1.25i", 1, Floor, "0.50#1", Less);
    test("-3.1415927+0.1i", "2.5-1.25i", 1, Ceiling, "1.0#1", Greater);
    test("-3.1415927+0.1i", "2.5-1.25i", 1, Down, "0.50#1", Less);
    test("-3.1415927+0.1i", "2.5-1.25i", 1, Up, "1.0#1", Greater);
    test("-3.1415927+0.1i", "2.5-1.25i", 1, Nearest, "1.0#1", Greater);
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        10,
        Floor,
        "0.88770#10",
        Less,
    );
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        10,
        Ceiling,
        "0.88867#10",
        Greater,
    );
    test("-3.1415927+0.1i", "2.5-1.25i", 10, Down, "0.88770#10", Less);
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        10,
        Up,
        "0.88867#10",
        Greater,
    );
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        10,
        Nearest,
        "0.88770#10",
        Less,
    );
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        53,
        Floor,
        "0.88778303702300809#53",
        Less,
    );
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        53,
        Ceiling,
        "0.88778303702300820#53",
        Greater,
    );
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        53,
        Down,
        "0.88778303702300809#53",
        Less,
    );
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        53,
        Up,
        "0.88778303702300820#53",
        Greater,
    );
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        53,
        Nearest,
        "0.88778303702300820#53",
        Greater,
    );
    test("100.0+3.0i", "-20.5+7.0i", 1, Floor, "16.0#1", Less);
    test("100.0+3.0i", "-20.5+7.0i", 1, Ceiling, "32.0#1", Greater);
    test("100.0+3.0i", "-20.5+7.0i", 1, Down, "16.0#1", Less);
    test("100.0+3.0i", "-20.5+7.0i", 1, Up, "32.0#1", Greater);
    test("100.0+3.0i", "-20.5+7.0i", 1, Nearest, "32.0#1", Greater);
    test("100.0+3.0i", "-20.5+7.0i", 10, Floor, "29.750#10", Less);
    test(
        "100.0+3.0i",
        "-20.5+7.0i",
        10,
        Ceiling,
        "29.781#10",
        Greater,
    );
    test("100.0+3.0i", "-20.5+7.0i", 10, Down, "29.750#10", Less);
    test("100.0+3.0i", "-20.5+7.0i", 10, Up, "29.781#10", Greater);
    test("100.0+3.0i", "-20.5+7.0i", 10, Nearest, "29.750#10", Less);
    test(
        "100.0+3.0i",
        "-20.5+7.0i",
        53,
        Floor,
        "29.755991449483808#53",
        Less,
    );
    test(
        "100.0+3.0i",
        "-20.5+7.0i",
        53,
        Ceiling,
        "29.755991449483812#53",
        Greater,
    );
    test(
        "100.0+3.0i",
        "-20.5+7.0i",
        53,
        Down,
        "29.755991449483808#53",
        Less,
    );
    test(
        "100.0+3.0i",
        "-20.5+7.0i",
        53,
        Up,
        "29.755991449483812#53",
        Greater,
    );
    test(
        "100.0+3.0i",
        "-20.5+7.0i",
        53,
        Nearest,
        "29.755991449483808#53",
        Less,
    );
    test("0.001+0.002i", "4.0-0.5i", 1, Floor, "4.0#1", Less);
    test("0.001+0.002i", "4.0-0.5i", 1, Ceiling, "8.0#1", Greater);
    test("0.001+0.002i", "4.0-0.5i", 1, Down, "4.0#1", Less);
    test("0.001+0.002i", "4.0-0.5i", 1, Up, "8.0#1", Greater);
    test("0.001+0.002i", "4.0-0.5i", 1, Nearest, "8.0#1", Greater);
    test("0.001+0.002i", "4.0-0.5i", 10, Floor, "6.1172#10", Less);
    test(
        "0.001+0.002i",
        "4.0-0.5i",
        10,
        Ceiling,
        "6.1250#10",
        Greater,
    );
    test("0.001+0.002i", "4.0-0.5i", 10, Down, "6.1172#10", Less);
    test("0.001+0.002i", "4.0-0.5i", 10, Up, "6.1250#10", Greater);
    test(
        "0.001+0.002i",
        "4.0-0.5i",
        10,
        Nearest,
        "6.1250#10",
        Greater,
    );
    test(
        "0.001+0.002i",
        "4.0-0.5i",
        53,
        Floor,
        "6.1246755662543526#53",
        Less,
    );
    test(
        "0.001+0.002i",
        "4.0-0.5i",
        53,
        Ceiling,
        "6.1246755662543535#53",
        Greater,
    );
    test(
        "0.001+0.002i",
        "4.0-0.5i",
        53,
        Down,
        "6.1246755662543526#53",
        Less,
    );
    test(
        "0.001+0.002i",
        "4.0-0.5i",
        53,
        Up,
        "6.1246755662543535#53",
        Greater,
    );
    test(
        "0.001+0.002i",
        "4.0-0.5i",
        53,
        Nearest,
        "6.1246755662543526#53",
        Less,
    );
    test("NaN", "1.0+1.0i", 10, Nearest, "NaN", Equal);
    test("1.0+NaN*i", "1.5", 10, Nearest, "NaN", Equal);
    test("1.5+0.5i", "NaN", 10, Nearest, "NaN", Equal);
    test("Infinity", "1.0+1.0i", 10, Nearest, "NaN", Equal);
    test("Infinity", "1.5", 10, Nearest, "NaN", Equal);
    test("1.5+Infinity*i", "1.5", 10, Nearest, "NaN", Equal);
    test("1.5", "-Infinity", 10, Nearest, "NaN", Equal);
    test("2.0", "1.0-Infinity*i", 10, Nearest, "NaN", Equal);
    test("0.0", "1.5+0.5i", 10, Nearest, "NaN", Equal);
    test("1.5+0.5i", "-2.0", 10, Nearest, "NaN", Equal);
    test("-1.0", "2.0", 10, Nearest, "NaN", Equal);
    test("0.0", "0.0", 10, Nearest, "NaN", Equal);
    test("1.5", "2.5", 10, Nearest, "-1.6270#10", Greater);
    test("1.5+0.0i", "2.5-0.0i", 10, Nearest, "-1.6270#10", Greater);
    test("1.5-0.0i", "2.5-0.0i", 10, Nearest, "-1.6270#10", Greater);
    test("-0.5", "2.0-0.0i", 10, Nearest, "1.3867#10", Greater);
    test("0.5", "-1.5", 10, Nearest, "-Infinity", Equal);
    test("0.5-0.0i", "-1.5-0.0i", 10, Nearest, "-Infinity", Equal);
    test("3.0", "2.0", 10, Floor, "-2.4883#10", Less);
    test("1.5+0.5i", "-1.5-0.5i", 10, Exact, "-Infinity", Equal);
    test("0.25-3.0i", "-4.25+3.0i", 10, Exact, "-Infinity", Equal);
    test("2.0+1.0i", "3.0", 10, Nearest, "-2.6797#10", Less);
    test("-4.0+0.25i", "9.0", 10, Nearest, "5.5469#10", Less);
    test("0.5+0.5i", "70.0", 20, Nearest, "-2.0082893#20", Less);
    test("1.5+0.5i", "1.5-0.5i", 20, Nearest, "-1.1615200#20", Less);
    test(
        "0.25+1.0i",
        "0.75-1.0i",
        20,
        Nearest,
        "-1.3037167#20",
        Greater,
    );
    test(
        "2.5+1.0i",
        "0.5-1.0i",
        20,
        Nearest,
        "-1.2978287#20",
        Greater,
    );
    test(
        "2.125-0.25i",
        "0.125+0.25i",
        20,
        Nearest,
        "1.0862389#20",
        Less,
    );
    test("1.0i", "4.0-1.0i", 20, Nearest, "-0.79102039#20", Greater);
    test("4.0+1.0i", "-1.0i", 20, Nearest, "-0.79102039#20", Greater);
    test(
        "2.125-0.375i",
        "0.125+0.375i",
        20,
        Nearest,
        "0.66488266#20",
        Less,
    );
    test(
        "0.125+0.375i",
        "2.125-0.375i",
        20,
        Nearest,
        "0.66488266#20",
        Less,
    );
    test("1.0", "1.0*i", 1, Floor, "0.0", Equal);
    test("1.0", "1.0*i", 1, Nearest, "0.0", Equal);
    test("1.0", "1.0*i", 20, Floor, "0.0", Equal);
    test("1.0", "1.0*i", 20, Nearest, "0.0", Equal);
    test("1.0", "0.0-1.0i", 1, Floor, "0.0", Equal);
    test("1.0", "0.0-1.0i", 1, Nearest, "0.0", Equal);
    test("1.0", "0.0-1.0i", 20, Floor, "0.0", Equal);
    test("1.0", "0.0-1.0i", 20, Nearest, "0.0", Equal);
    test("1.0*i", "1.0", 1, Floor, "0.0", Equal);
    test("1.0*i", "1.0", 1, Nearest, "0.0", Equal);
    test("1.0*i", "1.0", 20, Floor, "0.0", Equal);
    test("1.0*i", "1.0", 20, Nearest, "0.0", Equal);
    test("1.0", "1.0+1.0e-30i", 1, Floor, "-6.2e-61#1", Less);
    test("1.0", "1.0+1.0e-30i", 1, Nearest, "-6.2e-61#1", Less);
    test("1.0", "1.0+1.0e-30i", 20, Floor, "-4.9840336e-61#20", Less);
    test(
        "1.0",
        "1.0+1.0e-30i",
        20,
        Nearest,
        "-4.9840336e-61#20",
        Less,
    );
    test("1.0+1.0e-30i", "1.0*i", 1, Floor, "7.9e-31#1", Less);
    test("1.0+1.0e-30i", "1.0*i", 1, Nearest, "7.9e-31#1", Less);
    test("1.0+1.0e-30i", "1.0*i", 20, Floor, "1.0749533e-30#20", Less);
    test(
        "1.0+1.0e-30i",
        "1.0*i",
        20,
        Nearest,
        "1.0749533e-30#20",
        Less,
    );
    test("1.0-1.0e-20i", "1.0+3.0e-20i", 1, Floor, "-7.3e-40#1", Less);
    test(
        "1.0-1.0e-20i",
        "1.0+3.0e-20i",
        1,
        Nearest,
        "-7.3e-40#1",
        Less,
    );
    test(
        "1.0-1.0e-20i",
        "1.0+3.0e-20i",
        20,
        Floor,
        "-6.9463136e-40#20",
        Less,
    );
    test(
        "1.0-1.0e-20i",
        "1.0+3.0e-20i",
        20,
        Nearest,
        "-6.9463136e-40#20",
        Less,
    );
    test("1.0", "2.0+1.0e-30i", 1, Floor, "-1.0#1", Less);
    test("1.0", "2.0+1.0e-30i", 1, Nearest, "-0.50#1", Greater);
    test("1.0", "2.0+1.0e-30i", 20, Floor, "-0.69314766#20", Less);
    test(
        "1.0",
        "2.0+1.0e-30i",
        20,
        Nearest,
        "-0.69314671#20",
        Greater,
    );
    test("0.5+1.0e-30i", "1.5-1.0e-30i", 1, Floor, "0.25#1", Less);
    test(
        "0.5+1.0e-30i",
        "1.5-1.0e-30i",
        1,
        Nearest,
        "0.50#1",
        Greater,
    );
    test(
        "0.5+1.0e-30i",
        "1.5-1.0e-30i",
        20,
        Floor,
        "0.45158243#20",
        Less,
    );
    test(
        "0.5+1.0e-30i",
        "1.5-1.0e-30i",
        20,
        Nearest,
        "0.45158291#20",
        Greater,
    );
    test("1.0e-30", "2.0+3.0i", 1, Floor, "64.0#1", Less);
    test("1.0e-30", "2.0+3.0i", 1, Nearest, "64.0#1", Less);
    test("1.0e-30", "2.0+3.0i", 20, Floor, "69.079102#20", Less);
    test("1.0e-30", "2.0+3.0i", 20, Nearest, "69.079102#20", Less);
    test("1.0e-30+1.0i", "2.0e-30-1.0i", 1, Floor, "-1.3e2#1", Less);
    test(
        "1.0e-30+1.0i",
        "2.0e-30-1.0i",
        1,
        Nearest,
        "-64.0#1",
        Greater,
    );
    test(
        "1.0e-30+1.0i",
        "2.0e-30-1.0i",
        20,
        Floor,
        "-69.282471#20",
        Less,
    );
    test(
        "1.0e-30+1.0i",
        "2.0e-30-1.0i",
        20,
        Nearest,
        "-69.282349#20",
        Greater,
    );
    test("-2.5+1.0e-9i", "0.25-3.0i", 1, Floor, "2.0#1", Less);
    test("-2.5+1.0e-9i", "0.25-3.0i", 1, Nearest, "2.0#1", Less);
    test("-2.5+1.0e-9i", "0.25-3.0i", 20, Floor, "2.9986992#20", Less);
    test(
        "-2.5+1.0e-9i",
        "0.25-3.0i",
        20,
        Nearest,
        "2.9987030#20",
        Greater,
    );
    test("-2.5", "0.75+2.0i", 1, Floor, "2.0#1", Less);
    test("-2.5", "0.75+2.0i", 1, Nearest, "2.0#1", Less);
    test("-2.5", "0.75+2.0i", 20, Floor, "2.0225754#20", Less);
    test("-2.5", "0.75+2.0i", 20, Nearest, "2.0225792#20", Greater);
    test("-7.25-0.5i", "-3.5+0.5i", 1, Floor, "4.0#1", Less);
    test("-7.25-0.5i", "-3.5+0.5i", 1, Nearest, "4.0#1", Less);
    test("-7.25-0.5i", "-3.5+0.5i", 20, Floor, "4.4541779#20", Less);
    test("-7.25-0.5i", "-3.5+0.5i", 20, Nearest, "4.4541779#20", Less);
    test("1.0e30+4.0i", "0.5", 1, Floor, "-64.0#1", Less);
    test("1.0e30+4.0i", "0.5", 1, Nearest, "-32.0#1", Greater);
    test("1.0e30+4.0i", "0.5", 20, Floor, "-33.966553#20", Less);
    test("1.0e30+4.0i", "0.5", 20, Nearest, "-33.966553#20", Less);
    test("-1.0e30+4.0i", "0.5+3.0i", 1, Floor, "-32.0#1", Less);
    test("-1.0e30+4.0i", "0.5+3.0i", 1, Nearest, "-32.0#1", Less);
    test("-1.0e30+4.0i", "0.5+3.0i", 20, Floor, "-28.907593#20", Less);
    test(
        "-1.0e30+4.0i",
        "0.5+3.0i",
        20,
        Nearest,
        "-28.907562#20",
        Greater,
    );
    test("1.0e30", "-0.5+1.0i", 1, Floor, "32.0#1", Less);
    test("1.0e30", "-0.5+1.0i", 1, Nearest, "32.0#1", Less);
    test("1.0e30", "-0.5+1.0i", 20, Floor, "33.774536#20", Less);
    test("1.0e30", "-0.5+1.0i", 20, Nearest, "33.774536#20", Less);
    test("1.0e30*i", "2.5", 1, Floor, "-2.6e2#1", Less);
    test("1.0e30*i", "2.5", 1, Nearest, "-1.3e2#1", Greater);
    test("1.0e30*i", "2.5", 20, Floor, "-172.40991#20", Less);
    test("1.0e30*i", "2.5", 20, Nearest, "-172.40991#20", Less);
    test("1.0e30+3.0e29i", "-1.0e30+4.0i", 1, Floor, "3.2e29#1", Less);
    test(
        "1.0e30+3.0e29i",
        "-1.0e30+4.0i",
        1,
        Nearest,
        "3.2e29#1",
        Less,
    );
    test(
        "1.0e30+3.0e29i",
        "-1.0e30+4.0i",
        20,
        Floor,
        "4.2636577e29#20",
        Less,
    );
    test(
        "1.0e30+3.0e29i",
        "-1.0e30+4.0i",
        20,
        Nearest,
        "4.2636638e29#20",
        Greater,
    );
    test("-1.0e30", "1.0e30+2.0i", 1, Floor, "NaN", Equal);
    test("-1.0e30", "1.0e30+2.0i", 1, Nearest, "NaN", Equal);
    test("-1.0e30", "1.0e30+2.0i", 20, Floor, "NaN", Equal);
    test("-1.0e30", "1.0e30+2.0i", 20, Nearest, "NaN", Equal);
    test(
        "1.0e30+2.0e30i",
        "3.0e29-1.0e30i",
        1,
        Floor,
        "-5.1e30#1",
        Less,
    );
    test(
        "1.0e30+2.0e30i",
        "3.0e29-1.0e30i",
        1,
        Nearest,
        "-2.5e30#1",
        Greater,
    );
    test(
        "1.0e30+2.0e30i",
        "3.0e29-1.0e30i",
        20,
        Floor,
        "-2.6639551e30#20",
        Less,
    );
    test(
        "1.0e30+2.0e30i",
        "3.0e29-1.0e30i",
        20,
        Nearest,
        "-2.6639551e30#20",
        Less,
    );
    test(
        "-1.0e30+2.0e25i",
        "-3.0e29-1.0e24i",
        1,
        Floor,
        "6.3e29#1",
        Less,
    );
    test(
        "-1.0e30+2.0e25i",
        "-3.0e29-1.0e24i",
        1,
        Nearest,
        "6.3e29#1",
        Less,
    );
    test(
        "-1.0e30+2.0e25i",
        "-3.0e29-1.0e24i",
        20,
        Floor,
        "7.0171132e29#20",
        Less,
    );
    test(
        "-1.0e30+2.0e25i",
        "-3.0e29-1.0e24i",
        20,
        Nearest,
        "7.0171253e29#20",
        Greater,
    );
    test(
        "-1.0e30+2.0e25i",
        "-3.0e29+1.0e24i",
        1,
        Floor,
        "6.3e29#1",
        Less,
    );
    test(
        "-1.0e30+2.0e25i",
        "-3.0e29+1.0e24i",
        1,
        Nearest,
        "6.3e29#1",
        Less,
    );
    test(
        "-1.0e30+2.0e25i",
        "-3.0e29+1.0e24i",
        20,
        Floor,
        "7.0171737e29#20",
        Less,
    );
    test(
        "-1.0e30+2.0e25i",
        "-3.0e29+1.0e24i",
        20,
        Nearest,
        "7.0171857e29#20",
        Greater,
    );
    test(
        "-1.0e30-2.0e25i",
        "-3.0e29-1.0e26i",
        1,
        Floor,
        "6.3e29#1",
        Less,
    );
    test(
        "-1.0e30-2.0e25i",
        "-3.0e29-1.0e26i",
        1,
        Nearest,
        "6.3e29#1",
        Less,
    );
    test(
        "-1.0e30-2.0e25i",
        "-3.0e29-1.0e26i",
        20,
        Floor,
        "7.0171737e29#20",
        Less,
    );
    test(
        "-1.0e30-2.0e25i",
        "-3.0e29-1.0e26i",
        20,
        Nearest,
        "7.0171857e29#20",
        Greater,
    );
    test(
        "-1.0e30-2.0e24i",
        "-3.0e29+1.0e25i",
        1,
        Floor,
        "6.3e29#1",
        Less,
    );
    test(
        "-1.0e30-2.0e24i",
        "-3.0e29+1.0e25i",
        1,
        Nearest,
        "6.3e29#1",
        Less,
    );
    test(
        "-1.0e30-2.0e24i",
        "-3.0e29+1.0e25i",
        20,
        Floor,
        "7.0170528e29#20",
        Less,
    );
    test(
        "-1.0e30-2.0e24i",
        "-3.0e29+1.0e25i",
        20,
        Nearest,
        "7.0170528e29#20",
        Less,
    );
    test("1.0e30*i", "0.0-1.0e28i", 1, Floor, "-4.0e28#1", Less);
    test("1.0e30*i", "0.0-1.0e28i", 1, Nearest, "-4.0e28#1", Less);
    test(
        "1.0e30*i",
        "0.0-1.0e28i",
        20,
        Floor,
        "-3.1598979e28#20",
        Less,
    );
    test(
        "1.0e30*i",
        "0.0-1.0e28i",
        20,
        Nearest,
        "-3.1598979e28#20",
        Less,
    );
    test("0.0-1.0e30i", "1.0e28*i", 1, Floor, "-4.0e28#1", Less);
    test("0.0-1.0e30i", "1.0e28*i", 1, Nearest, "-4.0e28#1", Less);
    test(
        "0.0-1.0e30i",
        "1.0e28*i",
        20,
        Floor,
        "-3.1598979e28#20",
        Less,
    );
    test(
        "0.0-1.0e30i",
        "1.0e28*i",
        20,
        Nearest,
        "-3.1598979e28#20",
        Less,
    );
    test("1.0e30+1.0i", "-1.0e28", 1, Floor, "NaN", Equal);
    test("1.0e30+1.0i", "-1.0e28", 1, Nearest, "NaN", Equal);
    test("1.0e30+1.0i", "-1.0e28", 20, Floor, "NaN", Equal);
    test("1.0e30+1.0i", "-1.0e28", 20, Nearest, "NaN", Equal);
    test("1.0e90+1.0i", "1.0e30", 1, Floor, "-1.6e32#1", Less);
    test("1.0e90+1.0i", "1.0e30", 1, Nearest, "-1.6e32#1", Less);
    test("1.0e90+1.0i", "1.0e30", 20, Floor, "-1.3919305e32#20", Less);
    test(
        "1.0e90+1.0i",
        "1.0e30",
        20,
        Nearest,
        "-1.3919305e32#20",
        Less,
    );
    test(
        "1.0e90+1.0i",
        "1.0e30+1.0e-90i",
        1,
        Floor,
        "-1.6e32#1",
        Less,
    );
    test(
        "1.0e90+1.0i",
        "1.0e30+1.0e-90i",
        1,
        Nearest,
        "-1.6e32#1",
        Less,
    );
    test(
        "1.0e90+1.0i",
        "1.0e30+1.0e-90i",
        20,
        Floor,
        "-1.3919305e32#20",
        Less,
    );
    test(
        "1.0e90+1.0i",
        "1.0e30+1.0e-90i",
        20,
        Nearest,
        "-1.3919305e32#20",
        Less,
    );
    test("1.0e60+1.0e90i", "1.0e40*i", 1, Floor, "-1.7e10#1", Less);
    test(
        "1.0e60+1.0e90i",
        "1.0e40*i",
        1,
        Nearest,
        "-8.6e9#1",
        Greater,
    );
    test(
        "1.0e60+1.0e90i",
        "1.0e40*i",
        20,
        Floor,
        "-1.0055680e10#20",
        Less,
    );
    test(
        "1.0e60+1.0e90i",
        "1.0e40*i",
        20,
        Nearest,
        "-1.0055680e10#20",
        Less,
    );
    test(
        "-1.0e60-1.0e90i",
        "1.0e-60-1.0e40i",
        1,
        Floor,
        "8.6e9#1",
        Less,
    );
    test(
        "-1.0e60-1.0e90i",
        "1.0e-60-1.0e40i",
        1,
        Nearest,
        "8.6e9#1",
        Less,
    );
    test(
        "-1.0e60-1.0e90i",
        "1.0e-60-1.0e40i",
        20,
        Floor,
        "1.0055664e10#20",
        Less,
    );
    test(
        "-1.0e60-1.0e90i",
        "1.0e-60-1.0e40i",
        20,
        Nearest,
        "1.0055680e10#20",
        Greater,
    );
    test("1.0", "1.0+7.0e-6i", 1, Floor, "-2.9e-11#1", Less);
    test("1.0", "1.0+7.0e-6i", 1, Nearest, "-2.9e-11#1", Less);
    test("1.0", "1.0+7.0e-6i", 20, Floor, "-2.4316549e-11#20", Less);
    test("1.0", "1.0+7.0e-6i", 20, Nearest, "-2.4316549e-11#20", Less);
    test("1.0", "1.0+0.0033i", 1, Floor, "-7.6e-6#1", Less);
    test("1.0", "1.0+0.0033i", 1, Nearest, "-3.8e-6#1", Greater);
    test("1.0", "1.0+0.0033i", 20, Floor, "-5.4314442e-6#20", Less);
    test("1.0", "1.0+0.0033i", 20, Nearest, "-5.4314442e-6#20", Less);
    test(
        "0.5+0.43325965i",
        "1.5-0.43325965i",
        1,
        Floor,
        "-7.5e-9#1",
        Less,
    );
    test(
        "0.5+0.43325965i",
        "1.5-0.43325965i",
        1,
        Nearest,
        "-7.5e-9#1",
        Less,
    );
    test(
        "0.5+0.43325965i",
        "1.5-0.43325965i",
        20,
        Floor,
        "-5.8361564e-9#20",
        Less,
    );
    test(
        "0.5+0.43325965i",
        "1.5-0.43325965i",
        20,
        Nearest,
        "-5.8361564e-9#20",
        Less,
    );
    test(
        "2.5+1.0i",
        "2.50000000000000000001-1.0i",
        1,
        Floor,
        "-4.0#1",
        Less,
    );
    test(
        "2.5+1.0i",
        "2.50000000000000000001-1.0i",
        1,
        Nearest,
        "-4.0#1",
        Less,
    );
    test(
        "2.5+1.0i",
        "2.50000000000000000001-1.0i",
        20,
        Floor,
        "-3.0818367#20",
        Less,
    );
    test(
        "2.5+1.0i",
        "2.50000000000000000001-1.0i",
        20,
        Nearest,
        "-3.0818367#20",
        Less,
    );
    test(
        "1.0e30+1.0e30i",
        "-5.0e29-4.0e29i",
        1,
        Floor,
        "-6.3e29#1",
        Less,
    );
    test(
        "1.0e30+1.0e30i",
        "-5.0e29-4.0e29i",
        1,
        Nearest,
        "-6.3e29#1",
        Less,
    );
    test(
        "1.0e30+1.0e30i",
        "-5.0e29-4.0e29i",
        20,
        Floor,
        "-5.5690800e29#20",
        Less,
    );
    test(
        "1.0e30+1.0e30i",
        "-5.0e29-4.0e29i",
        20,
        Nearest,
        "-5.5690800e29#20",
        Less,
    );
    test(
        "-1.0e30+1.0e25i",
        "-3.0e29-1.0e25i",
        1,
        Floor,
        "-Infinity",
        Equal,
    );
    test(
        "-1.0e30+1.0e25i",
        "-3.0e29-1.0e25i",
        1,
        Nearest,
        "-Infinity",
        Equal,
    );
    test(
        "-1.0e30+1.0e25i",
        "-3.0e29-1.0e25i",
        20,
        Floor,
        "-Infinity",
        Equal,
    );
    test(
        "-1.0e30+1.0e25i",
        "-3.0e29-1.0e25i",
        20,
        Nearest,
        "-Infinity",
        Equal,
    );
    test("1.0e40*i", "1.0e60+1.0e90i", 1, Floor, "-1.7e10#1", Less);
    test(
        "1.0e40*i",
        "1.0e60+1.0e90i",
        1,
        Nearest,
        "-8.6e9#1",
        Greater,
    );
    test(
        "1.0e40*i",
        "1.0e60+1.0e90i",
        20,
        Floor,
        "-1.0055680e10#20",
        Less,
    );
    test(
        "1.0e40*i",
        "1.0e60+1.0e90i",
        20,
        Nearest,
        "-1.0055680e10#20",
        Less,
    );
    test(
        "-73786976294838206464.5+2.0i",
        "-73786976294838206464.0-2.0i",
        1,
        Floor,
        "7.4e19#1",
        Less,
    );
    test(
        "-73786976294838206464.5+2.0i",
        "-73786976294838206464.0-2.0i",
        1,
        Nearest,
        "7.4e19#1",
        Less,
    );
    test(
        "-73786976294838206464.5+2.0i",
        "-73786976294838206464.0-2.0i",
        20,
        Floor,
        "1.0229040e20#20",
        Less,
    );
    test(
        "-73786976294838206464.5+2.0i",
        "-73786976294838206464.0-2.0i",
        20,
        Nearest,
        "1.0229040e20#20",
        Less,
    );
    test("1.0", "1.0", 1, Floor, "0.0", Equal);
    test("1.0", "1.0", 1, Nearest, "0.0", Equal);
    test("1.0", "1.0", 20, Floor, "0.0", Equal);
    test("1.0", "1.0", 20, Nearest, "0.0", Equal);
    test(
        "-73786976294838206464.0+2.0i",
        "73786976294838206464.5",
        1,
        Floor,
        "-32.0#1",
        Less,
    );
    test(
        "-73786976294838206464.0+2.0i",
        "73786976294838206464.5",
        1,
        Nearest,
        "-32.0#1",
        Less,
    );
    test(
        "-73786976294838206464.0+2.0i",
        "73786976294838206464.5",
        20,
        Floor,
        "-25.096527#20",
        Less,
    );
    test(
        "-73786976294838206464.0+2.0i",
        "73786976294838206464.5",
        20,
        Nearest,
        "-25.096497#20",
        Greater,
    );
    test(
        "73786976294838206464.5",
        "-73786976294838206464.0+2.0i",
        1,
        Floor,
        "-32.0#1",
        Less,
    );
    test(
        "73786976294838206464.5",
        "-73786976294838206464.0+2.0i",
        1,
        Nearest,
        "-32.0#1",
        Less,
    );
    test(
        "73786976294838206464.5",
        "-73786976294838206464.0+2.0i",
        20,
        Floor,
        "-25.096527#20",
        Less,
    );
    test(
        "73786976294838206464.5",
        "-73786976294838206464.0+2.0i",
        20,
        Nearest,
        "-25.096497#20",
        Greater,
    );
    test("-2.5", "0.75", 1, Floor, "-1.0#1", Less);
    test("-2.5", "0.75", 1, Nearest, "-1.0#1", Less);
    test("-2.5", "0.75", 20, Floor, "-0.86905193#20", Less);
    test("-2.5", "0.75", 20, Nearest, "-0.86905193#20", Less);
    test("-1.25+1.0i", "-1.25-1.0i", 1, Floor, "-4.0#1", Less);
    test("-1.25+1.0i", "-1.25-1.0i", 1, Nearest, "-2.0#1", Greater);
    test("-1.25+1.0i", "-1.25-1.0i", 20, Floor, "-2.2680664#20", Less);
    test(
        "-1.25+1.0i",
        "-1.25-1.0i",
        20,
        Nearest,
        "-2.2680664#20",
        Less,
    );
    test("-1.0e20+0.25i", "-3.0e19-0.5i", 1, Floor, "3.7e19#1", Less);
    test(
        "-1.0e20+0.25i",
        "-3.0e19-0.5i",
        1,
        Nearest,
        "7.4e19#1",
        Greater,
    );
    test(
        "-1.0e20+0.25i",
        "-3.0e19-0.5i",
        20,
        Floor,
        "7.0270861e19#20",
        Less,
    );
    test(
        "-1.0e20+0.25i",
        "-3.0e19-0.5i",
        20,
        Nearest,
        "7.0270932e19#20",
        Greater,
    );
    test("-1.0e20+0.25i", "4.0e19-0.5i", 1, Floor, "-7.4e19#1", Less);
    test(
        "-1.0e20+0.25i",
        "4.0e19-0.5i",
        1,
        Nearest,
        "-7.4e19#1",
        Less,
    );
    test(
        "-1.0e20+0.25i",
        "4.0e19-0.5i",
        20,
        Floor,
        "-6.7363154e19#20",
        Less,
    );
    test(
        "-1.0e20+0.25i",
        "4.0e19-0.5i",
        20,
        Nearest,
        "-6.7363154e19#20",
        Less,
    );
}

#[test]
fn test_ln_abs_beta_extreme() {
    let test = |s, t, prec: u64, rm: RoundingMode, out: &str, o_out: Ordering| {
        let x = ComplexFloat::from_string_base(16, s).unwrap();
        let y = ComplexFloat::from_string_base(16, t).unwrap();
        for (z, o) in [
            x.clone().ln_abs_beta_prec_round(y.clone(), prec, rm),
            x.clone().ln_abs_beta_prec_round_val_ref(&y, prec, rm),
            x.ln_abs_beta_prec_round_ref_val(y.clone(), prec, rm),
            x.ln_abs_beta_prec_round_ref_ref(&y, prec, rm),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableFloatRef(&z).to_string_base(16), out);
            assert_eq!(o, o_out);
        }
    };
    test(
        "1.0+1.0E-100000000i",
        "1.0+3.0E-100000000i",
        20,
        Nearest,
        "-3.10b0cE-200000000",
        Greater,
    );
    test(
        "2.0+1.0E-1000i",
        "-3.0E-200000+1.0E-70000000i",
        20,
        Nearest,
        "87615.0",
        Greater,
    );
    test(
        "1.0E-1000+1.0E-100000i",
        "-3.0-1.0E-100000i",
        20,
        Nearest,
        "43b0b.0",
        Greater,
    );
    test(
        "1.0+1.0E-20i",
        "2.0-3.0E-20i",
        20,
        Nearest,
        "-0.b1721",
        Greater,
    );
    test(
        "1.4E-807635-2.0E-22327i",
        "1.0+2.0E-22327i",
        20,
        Nearest,
        "f1ce.e",
        Less,
    );
    test(
        "6.0E-8286+8.0E-96i",
        "-1.4E-19597-8.0E-96i",
        20,
        Nearest,
        "-57ab.b0",
        Greater,
    );
    test("4.0E-4000i", "-4.0E-4000i", 20, Nearest, "-Infinity", Equal);
    test(
        "1.0+4.0E-4000i",
        "-4.0E-4000i",
        20,
        Nearest,
        "2b50.f8",
        Greater,
    );
    test(
        "1.0+1.0E-2000i",
        "2.0-3.0E-2000i",
        20,
        Nearest,
        "-0.b1721",
        Greater,
    );
    test(
        "-21.0+2.0E-120317i",
        "-2.8E-4276060",
        20,
        Nearest,
        "b.4e79E+5",
        Greater,
    );
    test("0.8", "1.0+1.0E-100000000i", 20, Nearest, "0.b1721", Less);
    test(
        "1.8+2.0i",
        "1.0E-100000000+1.0E-90000000i",
        20,
        Nearest,
        "e.df92E+6",
        Less,
    );
    test(
        "8.0E+7046+1.0i",
        "-2.8E-13656",
        20,
        Nearest,
        "93e5.9",
        Greater,
    );
    test(
        "1.0E+5000000+1.0i",
        "2.0+1.0E-100i",
        20,
        Nearest,
        "-1.a7104E+6",
        Less,
    );
    test(
        "-0.8+1.0E-3000i",
        "2.0-1.0E-5000i",
        20,
        Nearest,
        "1.62e42",
        Less,
    );
    test(
        "8.0E+3-1.0E-50000i",
        "1.0+1.0E-100000i",
        20,
        Nearest,
        "-a.65af",
        Greater,
    );
    test(
        "1.0E+40+1.0E+25i",
        "-1.0E-5000",
        30,
        Nearest,
        "3626.f191",
        Greater,
    );
    test(
        "1.0E+30+1.0E+10i",
        "-1.0E-5000",
        30,
        Nearest,
        "3626.f191",
        Greater,
    );
    test("-5.4+c8.0i", "1.0E-1000", 20, Nearest, "ad4.97", Greater);
    test("-5.4+1.0i", "1.0E-1000i", 20, Nearest, "ad4.97", Greater);
    test(
        "1.0E+10+1.0E+10i",
        "1.0+1.0E-1000i",
        20,
        Nearest,
        "-1c.128c",
        Greater,
    );
    test(
        "-1.0E+100000+1.0E-100000i",
        "2.0+3.0E-100000i",
        20,
        Nearest,
        "-87614.0",
        Greater,
    );
    test(
        "-2.0E+6441753+a.0E-379074i",
        "-4.0E-1469516",
        20,
        Nearest,
        "3e2b7c.0",
        Greater,
    );
    test(
        "-1.0E+100+1.0E-30i",
        "2.0",
        20,
        Nearest,
        "-22a.848",
        Greater,
    );
    test(
        "-1.0E+1000000+1.0E-1000i",
        "1.0+1.0E-1000i",
        20,
        Nearest,
        "-2a4e6c.0",
        Greater,
    );
    test(
        "-1.0E+1000+1.0E-50i",
        "2.0+3.0E-50i",
        430,
        Nearest,
        "-15a7.ca88d06ceffb450d77e4e74b60b6f74f300beb303f0ba2bf04ffbe1587b3e7b174fa892a28fa3f41cf3686f071d99ad21850edd58",
        Less,
    );
    test(
        "2.0i",
        "1.0E-100000000-2.0i",
        20,
        Nearest,
        "-1.086a2E+7",
        Greater,
    );
    test(
        "1.0+2.0i",
        "1.0E-100000000-2.0i",
        20,
        Nearest,
        "-4.71ff8",
        Less,
    );
    test(
        "-3.0+1.0E-1000i",
        "4.0-1.0E-1000i",
        20,
        Nearest,
        "ad4.97",
        Greater,
    );
    test(
        "-1.0E+20+1.0E-1000i",
        "1.0E+20+1.0E-1005i",
        20,
        Nearest,
        "-37.73a8",
        Less,
    );
    test("2.0i", "4.0-2.0i", 20, Nearest, "-3.1c32c", Greater);
    test("1.8+3.0i", "-6.8-3.0i", 20, Nearest, "-Infinity", Equal);
    test(
        "2.0i",
        "1.0E-50-2.0i",
        430,
        Nearest,
        "-8f.c4944f9c6f1938dd0bee195760575ae1cb533dd41bc4a4a4466542ae49ebc8848bb202f727212596068bee78ba8934927cb91c27ec",
        Less,
    );
    test(
        "10000000000000000.0",
        "-10000000000000000.0000000001+1.0E-20i",
        20,
        Nearest,
        "-2c.5c84",
        Greater,
    );
    test(
        "10000000000000000.0000000001+1.0E-20i",
        "-10000000000000000.0+3.0E-20i",
        20,
        Nearest,
        "-11.bbf0",
        Greater,
    );
    test(
        "1.4+1.0E+20i",
        "0.c-1.0E+20i",
        20,
        Nearest,
        "-3.243f8E+20",
        Less,
    );
    test("1.0E+100000", "1.8+2.0i", 20, Nearest, "-65892.0", Less);
    test(
        "1.8+2.0i",
        "1.0E+100000+1.0i",
        20,
        Nearest,
        "-65892.0",
        Less,
    );
    test(
        "-1.0E+100+3.0i",
        "2.4+1.0i",
        20,
        Nearest,
        "-26c.d50",
        Greater,
    );
    test(
        "1.0E+100+3.0i",
        "-2.4+1.0i",
        20,
        Nearest,
        "26d.c50",
        Greater,
    );
    test(
        "1.0E+20i",
        "2.8-1.0E+20i",
        20,
        Nearest,
        "-3.243f8E+20",
        Less,
    );
    test(
        "1.0E+20i",
        "2.8-1.3E+20i",
        20,
        Nearest,
        "-3.243f8E+20",
        Less,
    );
    test(
        "-8.4-1.4E+11429i",
        "-0.4+1.4E+11429i",
        20,
        Nearest,
        "-3.ed4f4E+11429",
        Greater,
    );
    test("-1.0E+30+3.0i", "1.0E+30", 20, Nearest, "-56.6bf8", Greater);
    test("1.0E+30+1.0i", "3.0-1.0i", 20, Nearest, "-f9.086", Less);
    test("100.4+1.0i", "0.4-1.0i", 20, Nearest, "-2.07ce8", Less);
    test(
        "1.0E+20",
        "1.0E+20+3.0i",
        20,
        Nearest,
        "-1.62e42E+20",
        Greater,
    );
    test(
        "1.0E+20",
        "-3.8E+20+1.0i",
        20,
        Nearest,
        "-2.180ccE+20",
        Less,
    );
    test(
        "-1.0E+20+1.0i",
        "-3.0E+20+1.0i",
        20,
        Nearest,
        "2.3fd4cE+20",
        Less,
    );
    test("1.8+4.0E-10000000i", "1.0", 1, Floor, "-0.8", Less);
    test("1.8+4.0E-10000000i", "1.0", 1, Nearest, "-0.8", Less);
    test("1.8+4.0E-10000000i", "1.0", 20, Floor, "-0.67cc90", Less);
    test("1.8+4.0E-10000000i", "1.0", 20, Nearest, "-0.67cc90", Less);
    test("1.0E+100+1.0i", "0.8", 1, Floor, "-1.0E+2", Less);
    test("1.0E+100+1.0i", "0.8", 1, Nearest, "-8.0E+1", Greater);
    test("1.0E+100+1.0i", "0.8", 20, Floor, "-8a.0ea", Less);
    test("1.0E+100+1.0i", "0.8", 20, Nearest, "-8a.0ea", Less);
    test("1.0E+100000+1.0i", "0.8", 1, Floor, "-4.0E+4", Less);
    test("1.0E+100000+1.0i", "0.8", 1, Nearest, "-2.0E+4", Greater);
    test("1.0E+100000+1.0i", "0.8", 20, Floor, "-21d85.0", Less);
    test("1.0E+100000+1.0i", "0.8", 20, Nearest, "-21d84.c", Greater);
    test(
        "1.0E+100000+1.0i",
        "0.8+1.0E-300000i",
        1,
        Floor,
        "-4.0E+4",
        Less,
    );
    test(
        "1.0E+100000+1.0i",
        "0.8+1.0E-300000i",
        1,
        Nearest,
        "-2.0E+4",
        Greater,
    );
    test(
        "1.0E+100000+1.0i",
        "0.8+1.0E-300000i",
        20,
        Floor,
        "-21d85.0",
        Less,
    );
    test(
        "1.0E+100000+1.0i",
        "0.8+1.0E-300000i",
        20,
        Nearest,
        "-21d84.c",
        Greater,
    );
    test(
        "1.0E+100000+1.0i",
        "1.0E+50000+1.0E-300000i",
        1,
        Floor,
        "-4.0E+50004",
        Less,
    );
    test(
        "1.0E+100000+1.0i",
        "1.0E+50000+1.0E-300000i",
        1,
        Nearest,
        "-2.0E+50004",
        Greater,
    );
    test(
        "1.0E+100000+1.0i",
        "1.0E+50000+1.0E-300000i",
        20,
        Floor,
        "-2.1d868E+50004",
        Less,
    );
    test(
        "1.0E+100000+1.0i",
        "1.0E+50000+1.0E-300000i",
        20,
        Nearest,
        "-2.1d868E+50004",
        Less,
    );
    test(
        "-3.0E+139440+1.2E+172870i",
        "6.0E+142970*i",
        1,
        Floor,
        "8.0E+109540",
        Less,
    );
    test(
        "-3.0E+139440+1.2E+172870i",
        "6.0E+142970*i",
        1,
        Nearest,
        "1.0E+109541",
        Greater,
    );
    test(
        "-3.0E+139440+1.2E+172870i",
        "6.0E+142970*i",
        20,
        Floor,
        "f.ffffE+109540",
        Less,
    );
    test(
        "-3.0E+139440+1.2E+172870i",
        "6.0E+142970*i",
        20,
        Nearest,
        "1.00000E+109541",
        Greater,
    );
    test(
        "3.0E+139440-1.2E+172870i",
        "1.0E-9000-6.0E+142970i",
        1,
        Floor,
        "-1.0E+109541",
        Less,
    );
    test(
        "3.0E+139440-1.2E+172870i",
        "1.0E-9000-6.0E+142970i",
        1,
        Nearest,
        "-1.0E+109541",
        Less,
    );
    test(
        "3.0E+139440-1.2E+172870i",
        "1.0E-9000-6.0E+142970i",
        20,
        Floor,
        "-1.00000E+109541",
        Less,
    );
    test(
        "3.0E+139440-1.2E+172870i",
        "1.0E-9000-6.0E+142970i",
        20,
        Nearest,
        "-1.00000E+109541",
        Less,
    );
    test(
        "0.8+1.0E-100000i",
        "1.8-1.0E-100000i",
        1,
        Floor,
        "0.4",
        Less,
    );
    test(
        "0.8+1.0E-100000i",
        "1.8-1.0E-100000i",
        1,
        Nearest,
        "0.8",
        Greater,
    );
    test(
        "0.8+1.0E-100000i",
        "1.8-1.0E-100000i",
        20,
        Floor,
        "0.739ae8",
        Less,
    );
    test(
        "0.8+1.0E-100000i",
        "1.8-1.0E-100000i",
        20,
        Nearest,
        "0.739af0",
        Greater,
    );
    test("1.0", "1.0+1.0E-100000i", 1, Floor, "-8.0E-200001", Less);
    test("1.0", "1.0+1.0E-100000i", 1, Nearest, "-8.0E-200001", Less);
    test(
        "1.0",
        "1.0+1.0E-100000i",
        20,
        Floor,
        "-8.0000E-200001",
        Less,
    );
    test(
        "1.0",
        "1.0+1.0E-100000i",
        20,
        Nearest,
        "-8.0000E-200001",
        Less,
    );
    test("0.8", "1.0E+100000+1.0i", 1, Floor, "-4.0E+4", Less);
    test("0.8", "1.0E+100000+1.0i", 1, Nearest, "-2.0E+4", Greater);
    test("0.8", "1.0E+100000+1.0i", 20, Floor, "-21d85.0", Less);
    test("0.8", "1.0E+100000+1.0i", 20, Nearest, "-21d84.c", Greater);
    test(
        "1.0E-9000-6.0E+142970i",
        "3.0E+139440-1.2E+172870i",
        1,
        Floor,
        "-1.0E+109541",
        Less,
    );
    test(
        "1.0E-9000-6.0E+142970i",
        "3.0E+139440-1.2E+172870i",
        1,
        Nearest,
        "-1.0E+109541",
        Less,
    );
    test(
        "1.0E-9000-6.0E+142970i",
        "3.0E+139440-1.2E+172870i",
        20,
        Floor,
        "-1.00000E+109541",
        Less,
    );
    test(
        "1.0E-9000-6.0E+142970i",
        "3.0E+139440-1.2E+172870i",
        20,
        Nearest,
        "-1.00000E+109541",
        Less,
    );
    test("1.0E+100000i", "1.0E+99999i", 1, Floor, "-4.0E+4", Less);
    test(
        "1.0E+100000i",
        "1.0E+99999i",
        1,
        Nearest,
        "-2.0E+4",
        Greater,
    );
    test("1.0E+100000i", "1.0E+99999i", 20, Floor, "-21d83.4", Less);
    test(
        "1.0E+100000i",
        "1.0E+99999i",
        20,
        Nearest,
        "-21d83.0",
        Greater,
    );
    test(
        "1.8E+100000+1.0E+100000i",
        "1.8E+100000-1.0E+100000i",
        1,
        Floor,
        "-4.0E+100000",
        Less,
    );
    test(
        "1.8E+100000+1.0E+100000i",
        "1.8E+100000-1.0E+100000i",
        1,
        Nearest,
        "-2.0E+100000",
        Greater,
    );
    test(
        "1.8E+100000+1.0E+100000i",
        "1.8E+100000-1.0E+100000i",
        20,
        Floor,
        "-2.b4304E+100000",
        Less,
    );
    test(
        "1.8E+100000+1.0E+100000i",
        "1.8E+100000-1.0E+100000i",
        20,
        Nearest,
        "-2.b4304E+100000",
        Less,
    );
}

#[test]
fn test_ln_abs_beta_prec() {
    let test = |s, t, prec: u64, out: &str, o_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let y = ComplexFloat::from_str(t).unwrap();
        for (z, o) in [
            x.clone().ln_abs_beta_prec(y.clone(), prec),
            x.clone().ln_abs_beta_prec_val_ref(&y, prec),
            x.ln_abs_beta_prec_ref_val(y.clone(), prec),
            x.ln_abs_beta_prec_ref_ref(&y, prec),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableFloatRef(&z).to_string(), out);
            assert_eq!(o, o_out);
        }
    };
    test("0.33333333-2.7182818i", "1.5+0.5i", 1, "-2.0#1", Greater);
    test("0.33333333-2.7182818i", "1.5+0.5i", 10, "-2.3125#10", Less);
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        53,
        "-2.3120940880844483#53",
        Greater,
    );
    test("-3.1415927+0.1i", "2.5-1.25i", 1, "1.0#1", Greater);
    test("-3.1415927+0.1i", "2.5-1.25i", 10, "0.88770#10", Less);
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        53,
        "0.88778303702300820#53",
        Greater,
    );
    test("100.0+3.0i", "-20.5+7.0i", 1, "32.0#1", Greater);
    test("100.0+3.0i", "-20.5+7.0i", 10, "29.750#10", Less);
    test(
        "100.0+3.0i",
        "-20.5+7.0i",
        53,
        "29.755991449483808#53",
        Less,
    );
    test("0.001+0.002i", "4.0-0.5i", 1, "8.0#1", Greater);
    test("0.001+0.002i", "4.0-0.5i", 10, "6.1250#10", Greater);
    test(
        "0.001+0.002i",
        "4.0-0.5i",
        53,
        "6.1246755662543526#53",
        Less,
    );
    test("NaN", "1.0+1.0i", 10, "NaN", Equal);
    test("1.0+NaN*i", "1.5", 10, "NaN", Equal);
    test("1.5+0.5i", "NaN", 10, "NaN", Equal);
    test("Infinity", "1.0+1.0i", 10, "NaN", Equal);
    test("Infinity", "1.5", 10, "NaN", Equal);
    test("1.5+Infinity*i", "1.5", 10, "NaN", Equal);
    test("1.5", "-Infinity", 10, "NaN", Equal);
    test("2.0", "1.0-Infinity*i", 10, "NaN", Equal);
    test("0.0", "1.5+0.5i", 10, "NaN", Equal);
    test("1.5+0.5i", "-2.0", 10, "NaN", Equal);
    test("-1.0", "2.0", 10, "NaN", Equal);
    test("0.0", "0.0", 10, "NaN", Equal);
}

#[test]
fn test_ln_abs_beta_round() {
    let test = |s, t, rm: RoundingMode, out: &str, o_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let y = ComplexFloat::from_str(t).unwrap();
        for (z, o) in [
            x.clone().ln_abs_beta_round(y.clone(), rm),
            x.clone().ln_abs_beta_round_val_ref(&y, rm),
            x.ln_abs_beta_round_ref_val(y.clone(), rm),
            x.ln_abs_beta_round_ref_ref(&y, rm),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableFloatRef(&z).to_string(), out);
            assert_eq!(o, o_out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        Floor,
        "-2.312094092#27",
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        Ceiling,
        "-2.312094063#27",
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        Down,
        "-2.312094063#27",
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        Up,
        "-2.312094092#27",
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        Nearest,
        "-2.312094092#27",
        Less,
    );
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        Floor,
        "0.8877830356#27",
        Less,
    );
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        Ceiling,
        "0.8877830431#27",
        Greater,
    );
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        Down,
        "0.8877830356#27",
        Less,
    );
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        Up,
        "0.8877830431#27",
        Greater,
    );
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        Nearest,
        "0.8877830356#27",
        Less,
    );
    test("100.0+3.0i", "-20.5+7.0i", Floor, "29.5#6", Less);
    test("100.0+3.0i", "-20.5+7.0i", Ceiling, "30.0#6", Greater);
    test("100.0+3.0i", "-20.5+7.0i", Down, "29.5#6", Less);
    test("100.0+3.0i", "-20.5+7.0i", Up, "30.0#6", Greater);
    test("100.0+3.0i", "-20.5+7.0i", Nearest, "30.0#6", Greater);
    test("0.001+0.002i", "4.0-0.5i", Floor, "6.00#4", Less);
    test("0.001+0.002i", "4.0-0.5i", Ceiling, "6.50#4", Greater);
    test("0.001+0.002i", "4.0-0.5i", Down, "6.00#4", Less);
    test("0.001+0.002i", "4.0-0.5i", Up, "6.50#4", Greater);
    test("0.001+0.002i", "4.0-0.5i", Nearest, "6.00#4", Less);
    test("0.5", "1.0", Floor, "0.50#1", Less);
    test("0.5", "1.0", Ceiling, "1.0#1", Greater);
    test("0.5", "1.0", Down, "0.50#1", Less);
    test("0.5", "1.0", Up, "1.0#1", Greater);
    test("0.5", "1.0", Nearest, "0.50#1", Less);
    test("0.0", "1.5", Floor, "NaN", Equal);
    test("0.0", "1.5", Ceiling, "NaN", Equal);
    test("0.0", "1.5", Down, "NaN", Equal);
    test("0.0", "1.5", Up, "NaN", Equal);
    test("0.0", "1.5", Nearest, "NaN", Equal);
    test("1.5+0.5i", "1.5-0.5i", Floor, "-1.5#2", Less);
    test("1.5+0.5i", "1.5-0.5i", Ceiling, "-1.0#2", Greater);
    test("1.5+0.5i", "1.5-0.5i", Down, "-1.0#2", Greater);
    test("1.5+0.5i", "1.5-0.5i", Up, "-1.5#2", Less);
    test("1.5+0.5i", "1.5-0.5i", Nearest, "-1.0#2", Greater);
}

#[test]
#[should_panic]
fn ln_abs_beta_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_abs_beta_prec_round(y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_abs_beta_prec_round_val_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_abs_beta_prec_round_val_ref(&y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_abs_beta_prec_round_ref_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_abs_beta_prec_round_ref_val(y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_abs_beta_prec_round_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_abs_beta_prec_round_ref_ref(&y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_abs_beta_prec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_abs_beta_prec_round(y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_prec_round_val_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_abs_beta_prec_round_val_ref(&y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_prec_round_ref_val_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_abs_beta_prec_round_ref_val(y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_prec_round_ref_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_abs_beta_prec_round_ref_ref(&y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_prec_fail() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_abs_beta_prec(y, 0);
}

#[test]
#[should_panic]
fn ln_abs_beta_prec_val_ref_fail() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_abs_beta_prec_val_ref(&y, 0);
}

#[test]
#[should_panic]
fn ln_abs_beta_prec_ref_val_fail() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_abs_beta_prec_ref_val(y, 0);
}

#[test]
#[should_panic]
fn ln_abs_beta_prec_ref_ref_fail() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_abs_beta_prec_ref_ref(&y, 0);
}

#[test]
#[should_panic]
fn ln_abs_beta_round_fail() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_abs_beta_round(y, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_round_val_ref_fail() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_abs_beta_round_val_ref(&y, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_round_ref_val_fail() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_abs_beta_round_ref_val(y, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_round_ref_ref_fail() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_abs_beta_round_ref_ref(&y, Exact);
}

#[test]
fn ln_abs_beta_prec_round_properties() {
    complex_float_ln_beta_part_precs_and_rms_gen().test_properties(
        |(x, y, prec, prec_im, rm, _)| {
            let (z, o) = x.ln_abs_beta_prec_round_ref_ref(&y, prec, rm);
            assert!(z.is_valid());
            for (z_alt, o_alt) in [
                x.clone().ln_abs_beta_prec_round(y.clone(), prec, rm),
                x.clone().ln_abs_beta_prec_round_val_ref(&y, prec, rm),
                x.ln_abs_beta_prec_round_ref_val(y.clone(), prec, rm),
                x.ln_abs_beta_prec_round_ref_ref(&y, prec, rm),
            ] {
                assert_eq!(ComparableFloatRef(&z_alt), ComparableFloatRef(&z));
                assert_eq!(o_alt, o);
            }
            // - this is the real part of the logarithm
            let (w, o_alt, _) = x.ln_beta_prec_round_ref_ref(&y, prec, prec_im, rm, Nearest);
            assert_eq!(ComparableFloatRef(&w.real), ComparableFloatRef(&z));
            assert_eq!(o_alt, o);
        },
    );
}

#[test]
fn ln_abs_beta_prec_properties() {
    complex_float_pair_part_precs_gen().test_properties(|(x, y, prec, _)| {
        let (z, o) = x.ln_abs_beta_prec_round_ref_ref(&y, prec, Nearest);
        for (z_alt, o_alt) in [
            x.clone().ln_abs_beta_prec(y.clone(), prec),
            x.clone().ln_abs_beta_prec_val_ref(&y, prec),
            x.ln_abs_beta_prec_ref_val(y.clone(), prec),
            x.ln_abs_beta_prec_ref_ref(&y, prec),
        ] {
            assert_eq!(ComparableFloatRef(&z_alt), ComparableFloatRef(&z));
            assert_eq!(o_alt, o);
        }
    });
}

#[test]
fn ln_abs_beta_round_properties() {
    complex_float_ln_beta_rms_gen().test_properties(|(x, y, rm, _)| {
        let prec = max(
            max(x.real.significant_bits(), x.imaginary.significant_bits()),
            max(y.real.significant_bits(), y.imaginary.significant_bits()),
        );
        let (z, o) = x.ln_abs_beta_prec_round_ref_ref(&y, prec, rm);
        for (z_alt, o_alt) in [
            x.clone().ln_abs_beta_round(y.clone(), rm),
            x.clone().ln_abs_beta_round_val_ref(&y, rm),
            x.ln_abs_beta_round_ref_val(y.clone(), rm),
            x.ln_abs_beta_round_ref_ref(&y, rm),
        ] {
            assert_eq!(ComparableFloatRef(&z_alt), ComparableFloatRef(&z));
            assert_eq!(o_alt, o);
        }
    });
}
