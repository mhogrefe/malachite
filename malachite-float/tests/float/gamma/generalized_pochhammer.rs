// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{Abs, ReciprocalAssign};
use malachite_base::num::basic::floats::PrimitiveFloat;
use malachite_base::num::basic::traits::One;
use malachite_base::num::comparison::traits::PartialOrdAbs;
use malachite_base::num::conversion::traits::{
    ExactFrom, FromStringBase, IsInteger, RoundingFrom, ToStringBase,
};
use malachite_base::num::float::NiceFloat;
use malachite_base::num::gamma::traits::{GeneralizedPochhammer, GeneralizedPochhammerAssign};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_base::test_util::generators::primitive_float_pair_gen;
use malachite_float::float::gamma::generalized_pochhammer::{
    primitive_float_generalized_pochhammer, primitive_float_generalized_pochhammer_rational,
};
use malachite_float::test_util::generators::*;
use malachite_float::{BigExponentFloat, ComparableFloatRef, Float};
use malachite_q::Rational;
use malachite_q::test_util::generators::{
    rational_pair_gen, rational_rational_unsigned_triple_gen_var_2,
};
use std::cmp::Ordering::{self, *};
use std::cmp::max;

// All the forms of the function give the same result.
#[allow(clippy::needless_pass_by_value)]
fn generalized_pochhammer_prec_round_all(
    x: Float,
    y: Float,
    prec: u64,
    rm: RoundingMode,
) -> (Float, Ordering) {
    let (z, o) = x.generalized_pochhammer_prec_round_ref_ref(&y, prec, rm);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let o_1 = z_1.generalized_pochhammer_prec_round_assign(y.clone(), prec, rm);
    let mut z_2 = x.clone();
    let o_2 = z_2.generalized_pochhammer_prec_round_assign_ref(&y, prec, rm);
    for (z_alt, o_alt) in [
        x.clone()
            .generalized_pochhammer_prec_round(y.clone(), prec, rm),
        x.clone()
            .generalized_pochhammer_prec_round_val_ref(&y, prec, rm),
        x.generalized_pochhammer_prec_round_ref_val(y.clone(), prec, rm),
        (z_1, o_1),
        (z_2, o_2),
    ] {
        assert_eq!(ComparableFloatRef(&z_alt), ComparableFloatRef(&z));
        assert_eq!(o_alt, o);
    }
    (z, o)
}

// All the forms of the function give the same result.
#[allow(clippy::needless_pass_by_value)]
fn generalized_pochhammer_prec_all(x: Float, y: Float, prec: u64) -> (Float, Ordering) {
    let (z, o) = x.generalized_pochhammer_prec_ref_ref(&y, prec);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let o_1 = z_1.generalized_pochhammer_prec_assign(y.clone(), prec);
    let mut z_2 = x.clone();
    let o_2 = z_2.generalized_pochhammer_prec_assign_ref(&y, prec);
    for (z_alt, o_alt) in [
        x.clone().generalized_pochhammer_prec(y.clone(), prec),
        x.clone().generalized_pochhammer_prec_val_ref(&y, prec),
        x.generalized_pochhammer_prec_ref_val(y.clone(), prec),
        (z_1, o_1),
        (z_2, o_2),
    ] {
        assert_eq!(ComparableFloatRef(&z_alt), ComparableFloatRef(&z));
        assert_eq!(o_alt, o);
    }
    (z, o)
}

// All the forms of the function give the same result.
#[allow(clippy::needless_pass_by_value)]
fn generalized_pochhammer_round_all(x: Float, y: Float, rm: RoundingMode) -> (Float, Ordering) {
    let (z, o) = x.generalized_pochhammer_round_ref_ref(&y, rm);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let o_1 = z_1.generalized_pochhammer_round_assign(y.clone(), rm);
    let mut z_2 = x.clone();
    let o_2 = z_2.generalized_pochhammer_round_assign_ref(&y, rm);
    for (z_alt, o_alt) in [
        x.clone().generalized_pochhammer_round(y.clone(), rm),
        x.clone().generalized_pochhammer_round_val_ref(&y, rm),
        x.generalized_pochhammer_round_ref_val(y.clone(), rm),
        (z_1, o_1),
        (z_2, o_2),
    ] {
        assert_eq!(ComparableFloatRef(&z_alt), ComparableFloatRef(&z));
        assert_eq!(o_alt, o);
    }
    (z, o)
}

// All the forms of the function give the same result.
#[allow(clippy::needless_pass_by_value)]
fn generalized_pochhammer_all(x: Float, y: Float) -> Float {
    let z = (&x).generalized_pochhammer(&y);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    z_1.generalized_pochhammer_assign(y.clone());
    let mut z_2 = x.clone();
    z_2.generalized_pochhammer_assign(&y);
    for z_alt in [
        x.clone().generalized_pochhammer(y.clone()),
        x.clone().generalized_pochhammer(&y),
        (&x).generalized_pochhammer(y.clone()),
        z_1,
        z_2,
    ] {
        assert_eq!(ComparableFloatRef(&z_alt), ComparableFloatRef(&z));
    }
    z
}

#[test]
fn test_generalized_pochhammer_prec_round() {
    let test = |s, t, prec, rm: RoundingMode, out: &str, o_out: Ordering| {
        let x = Float::from_str(s).unwrap();
        let y = Float::from_str(t).unwrap();
        let (z, o) = generalized_pochhammer_prec_round_all(x.clone(), y.clone(), prec, rm);
        oracle_row!(
            "azurite",
            "az_float_generalized_pochhammer",
            "({:#x}).generalized_pochhammer_prec_round({:#x}, {prec}, {rm}) = ({:#x}, {o:?})",
            ComparableFloatRef(&x),
            ComparableFloatRef(&y),
            ComparableFloatRef(&z)
        );
        assert_eq!(ComparableFloatRef(&z).to_string(), out);
        assert_eq!(o, o_out);
    };
    test("0.5", "0.5", 1, Floor, "0.50#1", Less);
    test("0.5", "0.5", 1, Ceiling, "1.0#1", Greater);
    test("0.5", "0.5", 1, Down, "0.50#1", Less);
    test("0.5", "0.5", 1, Up, "1.0#1", Greater);
    test("0.5", "0.5", 1, Nearest, "0.50#1", Less);
    test("0.5", "0.5", 20, Floor, "0.56418896#20", Less);
    test("0.5", "0.5", 20, Ceiling, "0.56418991#20", Greater);
    test("0.5", "0.5", 20, Down, "0.56418896#20", Less);
    test("0.5", "0.5", 20, Up, "0.56418991#20", Greater);
    test("0.5", "0.5", 20, Nearest, "0.56418991#20", Greater);
    test(
        "0.5",
        "0.5",
        100,
        Floor,
        "0.56418958354775628694807945156018#100",
        Less,
    );
    test(
        "0.5",
        "0.5",
        100,
        Ceiling,
        "0.56418958354775628694807945156097#100",
        Greater,
    );
    test("1.0", "0.5", 1, Floor, "0.50#1", Less);
    test("1.0", "0.5", 1, Ceiling, "1.0#1", Greater);
    test("1.0", "0.5", 1, Down, "0.50#1", Less);
    test("1.0", "0.5", 1, Up, "1.0#1", Greater);
    test("1.0", "0.5", 1, Nearest, "1.0#1", Greater);
    test("1.0", "0.5", 20, Floor, "0.88622665#20", Less);
    test("1.0", "0.5", 20, Ceiling, "0.88622761#20", Greater);
    test("1.0", "0.5", 20, Down, "0.88622665#20", Less);
    test("1.0", "0.5", 20, Up, "0.88622761#20", Greater);
    test("1.0", "0.5", 20, Nearest, "0.88622665#20", Less);
    test(
        "1.0",
        "0.5",
        100,
        Floor,
        "0.88622692545275801364908374166984#100",
        Less,
    );
    test(
        "1.0",
        "0.5",
        100,
        Ceiling,
        "0.88622692545275801364908374167063#100",
        Greater,
    );
    test("2.5", "3.0", 1, Floor, "32.0#1", Less);
    test("2.5", "3.0", 1, Ceiling, "64.0#1", Greater);
    test("2.5", "3.0", 1, Down, "32.0#1", Less);
    test("2.5", "3.0", 1, Up, "64.0#1", Greater);
    test("2.5", "3.0", 1, Nearest, "32.0#1", Less);
    test("2.5", "3.0", 20, Floor, "39.375000#20", Equal);
    test("2.5", "3.0", 20, Ceiling, "39.375000#20", Equal);
    test("2.5", "3.0", 20, Down, "39.375000#20", Equal);
    test("2.5", "3.0", 20, Up, "39.375000#20", Equal);
    test("2.5", "3.0", 20, Nearest, "39.375000#20", Equal);
    test(
        "2.5",
        "3.0",
        100,
        Floor,
        "39.375000000000000000000000000000#100",
        Equal,
    );
    test(
        "2.5",
        "3.0",
        100,
        Ceiling,
        "39.375000000000000000000000000000#100",
        Equal,
    );
    test("2.5", "-2.0", 1, Floor, "1.0#1", Less);
    test("2.5", "-2.0", 1, Ceiling, "2.0#1", Greater);
    test("2.5", "-2.0", 1, Down, "1.0#1", Less);
    test("2.5", "-2.0", 1, Up, "2.0#1", Greater);
    test("2.5", "-2.0", 1, Nearest, "1.0#1", Less);
    test("2.5", "-2.0", 20, Floor, "1.3333321#20", Less);
    test("2.5", "-2.0", 20, Ceiling, "1.3333340#20", Greater);
    test("2.5", "-2.0", 20, Down, "1.3333321#20", Less);
    test("2.5", "-2.0", 20, Up, "1.3333340#20", Greater);
    test("2.5", "-2.0", 20, Nearest, "1.3333340#20", Greater);
    test(
        "2.5",
        "-2.0",
        100,
        Floor,
        "1.3333333333333333333333333333323#100",
        Less,
    );
    test(
        "2.5",
        "-2.0",
        100,
        Ceiling,
        "1.3333333333333333333333333333339#100",
        Greater,
    );
    test("4.0", "-3.0", 1, Floor, "0.12#1", Less);
    test("4.0", "-3.0", 1, Ceiling, "0.25#1", Greater);
    test("4.0", "-3.0", 1, Down, "0.12#1", Less);
    test("4.0", "-3.0", 1, Up, "0.25#1", Greater);
    test("4.0", "-3.0", 1, Nearest, "0.12#1", Less);
    test("4.0", "-3.0", 20, Floor, "0.16666651#20", Less);
    test("4.0", "-3.0", 20, Ceiling, "0.16666675#20", Greater);
    test("4.0", "-3.0", 20, Down, "0.16666651#20", Less);
    test("4.0", "-3.0", 20, Up, "0.16666675#20", Greater);
    test("4.0", "-3.0", 20, Nearest, "0.16666675#20", Greater);
    test(
        "4.0",
        "-3.0",
        100,
        Floor,
        "0.16666666666666666666666666666654#100",
        Less,
    );
    test(
        "4.0",
        "-3.0",
        100,
        Ceiling,
        "0.16666666666666666666666666666673#100",
        Greater,
    );
    test("-2.0", "-3.0", 1, Floor, "-0.031#1", Less);
    test("-2.0", "-3.0", 1, Ceiling, "-0.016#1", Greater);
    test("-2.0", "-3.0", 1, Down, "-0.016#1", Greater);
    test("-2.0", "-3.0", 1, Up, "-0.031#1", Less);
    test("-2.0", "-3.0", 1, Nearest, "-0.016#1", Greater);
    test("-2.0", "-3.0", 20, Floor, "-0.016666681#20", Less);
    test("-2.0", "-3.0", 20, Ceiling, "-0.016666651#20", Greater);
    test("-2.0", "-3.0", 20, Down, "-0.016666651#20", Greater);
    test("-2.0", "-3.0", 20, Up, "-0.016666681#20", Less);
    test("-2.0", "-3.0", 20, Nearest, "-0.016666681#20", Less);
    test(
        "-2.0",
        "-3.0",
        100,
        Floor,
        "-0.016666666666666666666666666666678#100",
        Less,
    );
    test(
        "-2.0",
        "-3.0",
        100,
        Ceiling,
        "-0.016666666666666666666666666666654#100",
        Greater,
    );
    test("0.0", "-5.0", 1, Floor, "-0.016#1", Less);
    test("0.0", "-5.0", 1, Ceiling, "-0.0078#1", Greater);
    test("0.0", "-5.0", 1, Down, "-0.0078#1", Greater);
    test("0.0", "-5.0", 1, Up, "-0.016#1", Less);
    test("0.0", "-5.0", 1, Nearest, "-0.0078#1", Greater);
    test("0.0", "-5.0", 20, Floor, "-0.0083333403#20", Less);
    test("0.0", "-5.0", 20, Ceiling, "-0.0083333254#20", Greater);
    test("0.0", "-5.0", 20, Down, "-0.0083333254#20", Greater);
    test("0.0", "-5.0", 20, Up, "-0.0083333403#20", Less);
    test("0.0", "-5.0", 20, Nearest, "-0.0083333403#20", Less);
    test(
        "0.0",
        "-5.0",
        100,
        Floor,
        "-0.0083333333333333333333333333333391#100",
        Less,
    );
    test(
        "0.0",
        "-5.0",
        100,
        Ceiling,
        "-0.0083333333333333333333333333333268#100",
        Greater,
    );
    test("0.5", "-1000.0", 1, Floor, "1.0e-2566#1", Less);
    test("0.5", "-1000.0", 1, Ceiling, "2.1e-2566#1", Greater);
    test("0.5", "-1000.0", 1, Down, "1.0e-2566#1", Less);
    test("0.5", "-1000.0", 1, Up, "2.1e-2566#1", Greater);
    test("0.5", "-1000.0", 1, Nearest, "1.0e-2566#1", Less);
    test("0.5", "-1000.0", 20, Floor, "1.3931081e-2566#20", Less);
    test("0.5", "-1000.0", 20, Ceiling, "1.3931101e-2566#20", Greater);
    test("0.5", "-1000.0", 20, Down, "1.3931081e-2566#20", Less);
    test("0.5", "-1000.0", 20, Up, "1.3931101e-2566#20", Greater);
    test("0.5", "-1000.0", 20, Nearest, "1.3931081e-2566#20", Less);
    test(
        "0.5",
        "-1000.0",
        100,
        Floor,
        "1.3931086891239053035101753385454e-2566#100",
        Less,
    );
    test(
        "0.5",
        "-1000.0",
        100,
        Ceiling,
        "1.3931086891239053035101753385471e-2566#100",
        Greater,
    );
    test("100.5", "-300.0", 1, Floor, "3.8e-531#1", Less);
    test("100.5", "-300.0", 1, Ceiling, "7.7e-531#1", Greater);
    test("100.5", "-300.0", 1, Down, "3.8e-531#1", Less);
    test("100.5", "-300.0", 1, Up, "7.7e-531#1", Greater);
    test("100.5", "-300.0", 1, Nearest, "7.7e-531#1", Greater);
    test("100.5", "-300.0", 20, Floor, "6.0476496e-531#20", Less);
    test("100.5", "-300.0", 20, Ceiling, "6.0476569e-531#20", Greater);
    test("100.5", "-300.0", 20, Down, "6.0476496e-531#20", Less);
    test("100.5", "-300.0", 20, Up, "6.0476569e-531#20", Greater);
    test("100.5", "-300.0", 20, Nearest, "6.0476496e-531#20", Less);
    test(
        "100.5",
        "-300.0",
        100,
        Floor,
        "6.0476531526119670615491462905429e-531#100",
        Less,
    );
    test(
        "100.5",
        "-300.0",
        100,
        Ceiling,
        "6.0476531526119670615491462905490e-531#100",
        Greater,
    );
    test("-100.5", "-300.0", 1, Floor, "4.6e-712#1", Less);
    test("-100.5", "-300.0", 1, Ceiling, "9.3e-712#1", Greater);
    test("-100.5", "-300.0", 1, Down, "4.6e-712#1", Less);
    test("-100.5", "-300.0", 1, Up, "9.3e-712#1", Greater);
    test("-100.5", "-300.0", 1, Nearest, "9.3e-712#1", Greater);
    test("-100.5", "-300.0", 20, Floor, "7.3076181e-712#20", Less);
    test(
        "-100.5",
        "-300.0",
        20,
        Ceiling,
        "7.3076270e-712#20",
        Greater,
    );
    test("-100.5", "-300.0", 20, Down, "7.3076181e-712#20", Less);
    test("-100.5", "-300.0", 20, Up, "7.3076270e-712#20", Greater);
    test("-100.5", "-300.0", 20, Nearest, "7.3076181e-712#20", Less);
    test(
        "-100.5",
        "-300.0",
        100,
        Floor,
        "7.3076184756808900007784059668969e-712#100",
        Less,
    );
    test(
        "-100.5",
        "-300.0",
        100,
        Ceiling,
        "7.3076184756808900007784059669042e-712#100",
        Greater,
    );
    test("-7.0", "-200.0", 1, Floor, "3.8e-388#1", Less);
    test("-7.0", "-200.0", 1, Ceiling, "7.5e-388#1", Greater);
    test("-7.0", "-200.0", 1, Down, "3.8e-388#1", Less);
    test("-7.0", "-200.0", 1, Up, "7.5e-388#1", Greater);
    test("-7.0", "-200.0", 1, Nearest, "3.8e-388#1", Less);
    test("-7.0", "-200.0", 20, Floor, "4.3478659e-388#20", Less);
    test("-7.0", "-200.0", 20, Ceiling, "4.3478730e-388#20", Greater);
    test("-7.0", "-200.0", 20, Down, "4.3478659e-388#20", Less);
    test("-7.0", "-200.0", 20, Up, "4.3478730e-388#20", Greater);
    test("-7.0", "-200.0", 20, Nearest, "4.3478730e-388#20", Greater);
    test(
        "-7.0",
        "-200.0",
        100,
        Floor,
        "4.3478728730825176061781382442321e-388#100",
        Less,
    );
    test(
        "-7.0",
        "-200.0",
        100,
        Ceiling,
        "4.3478728730825176061781382442380e-388#100",
        Greater,
    );
    test("0.75", "-0.25", 1, Floor, "1.0#1", Less);
    test("0.75", "-0.25", 1, Ceiling, "2.0#1", Greater);
    test("0.75", "-0.25", 1, Down, "1.0#1", Less);
    test("0.75", "-0.25", 1, Up, "2.0#1", Greater);
    test("0.75", "-0.25", 1, Nearest, "1.0#1", Less);
    test("0.75", "-0.25", 20, Floor, "1.4464073#20", Less);
    test("0.75", "-0.25", 20, Ceiling, "1.4464092#20", Greater);
    test("0.75", "-0.25", 20, Down, "1.4464073#20", Less);
    test("0.75", "-0.25", 20, Up, "1.4464092#20", Greater);
    test("0.75", "-0.25", 20, Nearest, "1.4464092#20", Greater);
    test(
        "0.75",
        "-0.25",
        100,
        Floor,
        "1.4464090846320771425357014498424#100",
        Less,
    );
    test(
        "0.75",
        "-0.25",
        100,
        Ceiling,
        "1.4464090846320771425357014498440#100",
        Greater,
    );
    test("0.3", "2.5", 1, Floor, "0.50#1", Less);
    test("0.3", "2.5", 1, Ceiling, "1.0#1", Greater);
    test("0.3", "2.5", 1, Down, "0.50#1", Less);
    test("0.3", "2.5", 1, Up, "1.0#1", Greater);
    test("0.3", "2.5", 1, Nearest, "0.50#1", Less);
    test("0.3", "2.5", 20, Floor, "0.59113693#20", Less);
    test("0.3", "2.5", 20, Ceiling, "0.59113789#20", Greater);
    test("0.3", "2.5", 20, Down, "0.59113693#20", Less);
    test("0.3", "2.5", 20, Up, "0.59113789#20", Greater);
    test("0.3", "2.5", 20, Nearest, "0.59113789#20", Greater);
    test(
        "0.3",
        "2.5",
        100,
        Floor,
        "0.59113769279358942349212089118272#100",
        Less,
    );
    test(
        "0.3",
        "2.5",
        100,
        Ceiling,
        "0.59113769279358942349212089118351#100",
        Greater,
    );
    test("-2.5", "0.25", 1, Floor, "1.0#1", Less);
    test("-2.5", "0.25", 1, Ceiling, "2.0#1", Greater);
    test("-2.5", "0.25", 1, Down, "1.0#1", Less);
    test("-2.5", "0.25", 1, Up, "2.0#1", Greater);
    test("-2.5", "0.25", 1, Nearest, "2.0#1", Greater);
    test("-2.5", "0.25", 20, Floor, "1.8436451#20", Less);
    test("-2.5", "0.25", 20, Ceiling, "1.8436470#20", Greater);
    test("-2.5", "0.25", 20, Down, "1.8436451#20", Less);
    test("-2.5", "0.25", 20, Up, "1.8436470#20", Greater);
    test("-2.5", "0.25", 20, Nearest, "1.8436470#20", Greater);
    test(
        "-2.5",
        "0.25",
        100,
        Floor,
        "1.8436462374301156014207815983269#100",
        Less,
    );
    test(
        "-2.5",
        "0.25",
        100,
        Ceiling,
        "1.8436462374301156014207815983285#100",
        Greater,
    );
    test("-2.5", "5.25", 1, Floor, "-2.0#1", Less);
    test("-2.5", "5.25", 1, Ceiling, "-1.0#1", Greater);
    test("-2.5", "5.25", 1, Down, "-1.0#1", Greater);
    test("-2.5", "5.25", 1, Up, "-2.0#1", Less);
    test("-2.5", "5.25", 1, Nearest, "-2.0#1", Less);
    test("-2.5", "5.25", 20, Floor, "-1.7014122#20", Less);
    test("-2.5", "5.25", 20, Ceiling, "-1.7014103#20", Greater);
    test("-2.5", "5.25", 20, Down, "-1.7014103#20", Greater);
    test("-2.5", "5.25", 20, Up, "-1.7014122#20", Less);
    test("-2.5", "5.25", 20, Nearest, "-1.7014122#20", Less);
    test(
        "-2.5",
        "5.25",
        100,
        Floor,
        "-1.7014118109096281673267955179896#100",
        Less,
    );
    test(
        "-2.5",
        "5.25",
        100,
        Ceiling,
        "-1.7014118109096281673267955179881#100",
        Greater,
    );
    test("2.5", "-5.25", 1, Floor, "-1.0#1", Less);
    test("2.5", "-5.25", 1, Ceiling, "-0.50#1", Greater);
    test("2.5", "-5.25", 1, Down, "-0.50#1", Greater);
    test("2.5", "-5.25", 1, Up, "-1.0#1", Less);
    test("2.5", "-5.25", 1, Nearest, "-1.0#1", Less);
    test("2.5", "-5.25", 20, Floor, "-0.75563717#20", Less);
    test("2.5", "-5.25", 20, Ceiling, "-0.75563622#20", Greater);
    test("2.5", "-5.25", 20, Down, "-0.75563622#20", Greater);
    test("2.5", "-5.25", 20, Up, "-0.75563717#20", Less);
    test("2.5", "-5.25", 20, Nearest, "-0.75563622#20", Greater);
    test(
        "2.5",
        "-5.25",
        100,
        Floor,
        "-0.75563639844436126964629861481305#100",
        Less,
    );
    test(
        "2.5",
        "-5.25",
        100,
        Ceiling,
        "-0.75563639844436126964629861481226#100",
        Greater,
    );
    test("-3.7", "-2.6", 1, Floor, "-0.016#1", Less);
    test("-3.7", "-2.6", 1, Ceiling, "-0.0078#1", Greater);
    test("-3.7", "-2.6", 1, Down, "-0.0078#1", Greater);
    test("-3.7", "-2.6", 1, Up, "-0.016#1", Less);
    test("-3.7", "-2.6", 1, Nearest, "-0.016#1", Less);
    test("-3.7", "-2.6", 20, Floor, "-0.013291895#20", Less);
    test("-3.7", "-2.6", 20, Ceiling, "-0.013291880#20", Greater);
    test("-3.7", "-2.6", 20, Down, "-0.013291880#20", Greater);
    test("-3.7", "-2.6", 20, Up, "-0.013291895#20", Less);
    test("-3.7", "-2.6", 20, Nearest, "-0.013291895#20", Less);
    test(
        "-3.7",
        "-2.6",
        100,
        Floor,
        "-0.013291890631019080782981495044902#100",
        Less,
    );
    test(
        "-3.7",
        "-2.6",
        100,
        Ceiling,
        "-0.013291890631019080782981495044890#100",
        Greater,
    );
    test("-3.7", "1.2", 1, Floor, "-4.0#1", Less);
    test("-3.7", "1.2", 1, Ceiling, "-2.0#1", Greater);
    test("-3.7", "1.2", 1, Down, "-2.0#1", Greater);
    test("-3.7", "1.2", 1, Up, "-4.0#1", Less);
    test("-3.7", "1.2", 1, Nearest, "-4.0#1", Less);
    test("-3.7", "1.2", 20, Floor, "-3.8625374#20", Less);
    test("-3.7", "1.2", 20, Ceiling, "-3.8625336#20", Greater);
    test("-3.7", "1.2", 20, Down, "-3.8625336#20", Greater);
    test("-3.7", "1.2", 20, Up, "-3.8625374#20", Less);
    test("-3.7", "1.2", 20, Nearest, "-3.8625336#20", Greater);
    test(
        "-3.7",
        "1.2",
        100,
        Floor,
        "-3.8625340179258384448218517289148#100",
        Less,
    );
    test(
        "-3.7",
        "1.2",
        100,
        Ceiling,
        "-3.8625340179258384448218517289117#100",
        Greater,
    );
    test("100.5", "-1000.25", 1, Floor, "2.0e-2426#1", Less);
    test("100.5", "-1000.25", 1, Ceiling, "4.0e-2426#1", Greater);
    test("100.5", "-1000.25", 1, Down, "2.0e-2426#1", Less);
    test("100.5", "-1000.25", 1, Up, "4.0e-2426#1", Greater);
    test("100.5", "-1000.25", 1, Nearest, "4.0e-2426#1", Greater);
    test("100.5", "-1000.25", 20, Floor, "3.8666381e-2426#20", Less);
    test(
        "100.5",
        "-1000.25",
        20,
        Ceiling,
        "3.8666419e-2426#20",
        Greater,
    );
    test("100.5", "-1000.25", 20, Down, "3.8666381e-2426#20", Less);
    test("100.5", "-1000.25", 20, Up, "3.8666419e-2426#20", Greater);
    test(
        "100.5",
        "-1000.25",
        20,
        Nearest,
        "3.8666419e-2426#20",
        Greater,
    );
    test(
        "100.5",
        "-1000.25",
        100,
        Floor,
        "3.8666401838635949698211444192825e-2426#100",
        Less,
    );
    test(
        "100.5",
        "-1000.25",
        100,
        Ceiling,
        "3.8666401838635949698211444192857e-2426#100",
        Greater,
    );
    test("1000000.0", "0.5", 1, Floor, "5.1e2#1", Less);
    test("1000000.0", "0.5", 1, Ceiling, "1.0e3#1", Greater);
    test("1000000.0", "0.5", 1, Down, "5.1e2#1", Less);
    test("1000000.0", "0.5", 1, Up, "1.0e3#1", Greater);
    test("1000000.0", "0.5", 1, Nearest, "1.0e3#1", Greater);
    test("1000000.0", "0.5", 20, Floor, "999.99902#20", Less);
    test("1000000.0", "0.5", 20, Ceiling, "1000.0000#20", Greater);
    test("1000000.0", "0.5", 20, Down, "999.99902#20", Less);
    test("1000000.0", "0.5", 20, Up, "1000.0000#20", Greater);
    test("1000000.0", "0.5", 20, Nearest, "1000.0000#20", Greater);
    test(
        "1000000.0",
        "0.5",
        100,
        Floor,
        "999.99987500000781250488281185866#100",
        Less,
    );
    test(
        "1000000.0",
        "0.5",
        100,
        Ceiling,
        "999.99987500000781250488281185947#100",
        Greater,
    );
    test("1.0e25", "100.3", 1, Floor, "1.9e2507#1", Less);
    test("1.0e25", "100.3", 1, Ceiling, "3.8e2507#1", Greater);
    test("1.0e25", "100.3", 1, Down, "1.9e2507#1", Less);
    test("1.0e25", "100.3", 1, Up, "3.8e2507#1", Greater);
    test("1.0e25", "100.3", 1, Nearest, "1.9e2507#1", Less);
    test("1.0e25", "100.3", 20, Floor, "2.0271917e2507#20", Less);
    test("1.0e25", "100.3", 20, Ceiling, "2.0271953e2507#20", Greater);
    test("1.0e25", "100.3", 20, Down, "2.0271917e2507#20", Less);
    test("1.0e25", "100.3", 20, Up, "2.0271953e2507#20", Greater);
    test("1.0e25", "100.3", 20, Nearest, "2.0271917e2507#20", Less);
    test(
        "1.0e25",
        "100.3",
        100,
        Floor,
        "2.0271917487365903087620868784084e2507#100",
        Less,
    );
    test(
        "1.0e25",
        "100.3",
        100,
        Ceiling,
        "2.0271917487365903087620868784114e2507#100",
        Greater,
    );
    test("1.0e25", "-100.3", 1, Floor, "2.6e-2508#1", Less);
    test("1.0e25", "-100.3", 1, Ceiling, "5.3e-2508#1", Greater);
    test("1.0e25", "-100.3", 1, Down, "2.6e-2508#1", Less);
    test("1.0e25", "-100.3", 1, Up, "5.3e-2508#1", Greater);
    test("1.0e25", "-100.3", 1, Nearest, "5.3e-2508#1", Greater);
    test("1.0e25", "-100.3", 20, Floor, "4.9329321e-2508#20", Less);
    test(
        "1.0e25",
        "-100.3",
        20,
        Ceiling,
        "4.9329371e-2508#20",
        Greater,
    );
    test("1.0e25", "-100.3", 20, Down, "4.9329321e-2508#20", Less);
    test("1.0e25", "-100.3", 20, Up, "4.9329371e-2508#20", Greater);
    test("1.0e25", "-100.3", 20, Nearest, "4.9329321e-2508#20", Less);
    test(
        "1.0e25",
        "-100.3",
        100,
        Floor,
        "4.9329324698723318544824213161874e-2508#100",
        Less,
    );
    test(
        "1.0e25",
        "-100.3",
        100,
        Ceiling,
        "4.9329324698723318544824213161916e-2508#100",
        Greater,
    );
    test("-1000000.3", "500000.1", 1, Floor, "2.7e2933368#1", Less);
    test(
        "-1000000.3",
        "500000.1",
        1,
        Ceiling,
        "5.4e2933368#1",
        Greater,
    );
    test("-1000000.3", "500000.1", 1, Down, "2.7e2933368#1", Less);
    test("-1000000.3", "500000.1", 1, Up, "5.4e2933368#1", Greater);
    test(
        "-1000000.3",
        "500000.1",
        1,
        Nearest,
        "5.4e2933368#1",
        Greater,
    );
    test(
        "-1000000.3",
        "500000.1",
        20,
        Floor,
        "4.5797562e2933368#20",
        Less,
    );
    test(
        "-1000000.3",
        "500000.1",
        20,
        Ceiling,
        "4.5797613e2933368#20",
        Greater,
    );
    test(
        "-1000000.3",
        "500000.1",
        20,
        Down,
        "4.5797562e2933368#20",
        Less,
    );
    test(
        "-1000000.3",
        "500000.1",
        20,
        Up,
        "4.5797613e2933368#20",
        Greater,
    );
    test(
        "-1000000.3",
        "500000.1",
        20,
        Nearest,
        "4.5797613e2933368#20",
        Greater,
    );
    test(
        "-1000000.3",
        "500000.1",
        100,
        Floor,
        "4.5797598006762860655704418204930e2933368#100",
        Less,
    );
    test(
        "-1000000.3",
        "500000.1",
        100,
        Ceiling,
        "4.5797598006762860655704418204973e2933368#100",
        Greater,
    );
    test("-1000000.3", "-500000.1", 1, Floor, "2.0e-3046991#1", Less);
    test(
        "-1000000.3",
        "-500000.1",
        1,
        Ceiling,
        "4.0e-3046991#1",
        Greater,
    );
    test("-1000000.3", "-500000.1", 1, Down, "2.0e-3046991#1", Less);
    test("-1000000.3", "-500000.1", 1, Up, "4.0e-3046991#1", Greater);
    test(
        "-1000000.3",
        "-500000.1",
        1,
        Nearest,
        "4.0e-3046991#1",
        Greater,
    );
    test(
        "-1000000.3",
        "-500000.1",
        20,
        Floor,
        "3.6645744e-3046991#20",
        Less,
    );
    test(
        "-1000000.3",
        "-500000.1",
        20,
        Ceiling,
        "3.6645782e-3046991#20",
        Greater,
    );
    test(
        "-1000000.3",
        "-500000.1",
        20,
        Down,
        "3.6645744e-3046991#20",
        Less,
    );
    test(
        "-1000000.3",
        "-500000.1",
        20,
        Up,
        "3.6645782e-3046991#20",
        Greater,
    );
    test(
        "-1000000.3",
        "-500000.1",
        20,
        Nearest,
        "3.6645782e-3046991#20",
        Greater,
    );
    test(
        "-1000000.3",
        "-500000.1",
        100,
        Floor,
        "3.6645779605173508454379769305061e-3046991#100",
        Less,
    );
    test(
        "-1000000.3",
        "-500000.1",
        100,
        Ceiling,
        "3.6645779605173508454379769305093e-3046991#100",
        Greater,
    );
    test("-2047.984375", "2048.25", 1, Floor, "4.6e5892#1", Less);
    test("-2047.984375", "2048.25", 1, Ceiling, "9.2e5892#1", Greater);
    test("-2047.984375", "2048.25", 1, Down, "4.6e5892#1", Less);
    test("-2047.984375", "2048.25", 1, Up, "9.2e5892#1", Greater);
    test("-2047.984375", "2048.25", 1, Nearest, "9.2e5892#1", Greater);
    test(
        "-2047.984375",
        "2048.25",
        20,
        Floor,
        "7.8866353e5892#20",
        Less,
    );
    test(
        "-2047.984375",
        "2048.25",
        20,
        Ceiling,
        "7.8866440e5892#20",
        Greater,
    );
    test(
        "-2047.984375",
        "2048.25",
        20,
        Down,
        "7.8866353e5892#20",
        Less,
    );
    test(
        "-2047.984375",
        "2048.25",
        20,
        Up,
        "7.8866440e5892#20",
        Greater,
    );
    test(
        "-2047.984375",
        "2048.25",
        20,
        Nearest,
        "7.8866440e5892#20",
        Greater,
    );
    test(
        "-2047.984375",
        "2048.25",
        100,
        Floor,
        "7.8866430476146120677319244100406e5892#100",
        Less,
    );
    test(
        "-2047.984375",
        "2048.25",
        100,
        Ceiling,
        "7.8866430476146120677319244100479e5892#100",
        Greater,
    );
    test("3.0", "-2.0", 10, Exact, "0.50000#10", Equal);
    test("0.0", "-1.0", 10, Exact, "-1.0000#10", Equal);
    test("0.5", "-1.0", 10, Exact, "-2.0000#10", Equal);
    test("2.5", "3.0", 10, Exact, "39.375#10", Equal);
    test("-2.0", "0.5", 10, Exact, "0.0", Equal);
}

#[test]
fn test_generalized_pochhammer_prec() {
    let test = |s, t, prec, out: &str, o_out: Ordering| {
        let (z, o) = generalized_pochhammer_prec_all(
            Float::from_str(s).unwrap(),
            Float::from_str(t).unwrap(),
            prec,
        );
        assert_eq!(ComparableFloatRef(&z).to_string(), out);
        assert_eq!(o, o_out);
    };
    test("0.5", "0.5", 1, "0.50#1", Less);
    test("0.5", "0.5", 20, "0.56418991#20", Greater);
    test("0.5", "0.5", 53, "0.56418958354775628#53", Less);
    test(
        "0.5",
        "0.5",
        200,
        "0.56418958354775628694807945156077258584405062932899885684408595#200",
        Greater,
    );
    test("1.0", "0.5", 1, "1.0#1", Greater);
    test("1.0", "0.5", 20, "0.88622665#20", Less);
    test("1.0", "0.5", 53, "0.88622692545275805#53", Greater);
    test(
        "1.0",
        "0.5",
        200,
        "0.88622692545275801364908374167057259139877472806119356410690388#200",
        Less,
    );
    test("2.5", "3.0", 1, "32.0#1", Less);
    test("2.5", "3.0", 20, "39.375000#20", Equal);
    test("2.5", "3.0", 53, "39.375000000000000#53", Equal);
    test(
        "2.5",
        "3.0",
        200,
        "39.375000000000000000000000000000000000000000000000000000000000#200",
        Equal,
    );
    test("2.5", "-2.0", 1, "1.0#1", Less);
    test("2.5", "-2.0", 20, "1.3333340#20", Greater);
    test("2.5", "-2.0", 53, "1.3333333333333333#53", Less);
    test(
        "2.5",
        "-2.0",
        200,
        "1.3333333333333333333333333333333333333333333333333333333333337#200",
        Greater,
    );
    test("4.0", "-3.0", 1, "0.12#1", Less);
    test("4.0", "-3.0", 20, "0.16666675#20", Greater);
    test("4.0", "-3.0", 53, "0.16666666666666666#53", Less);
    test(
        "4.0",
        "-3.0",
        200,
        "0.16666666666666666666666666666666666666666666666666666666666672#200",
        Greater,
    );
    test("-2.0", "-3.0", 1, "-0.016#1", Greater);
    test("-2.0", "-3.0", 20, "-0.016666681#20", Less);
    test("-2.0", "-3.0", 53, "-0.016666666666666666#53", Greater);
    test(
        "-2.0",
        "-3.0",
        200,
        "-0.016666666666666666666666666666666666666666666666666666666666676#200",
        Less,
    );
    test("0.0", "-5.0", 1, "-0.0078#1", Greater);
    test("0.0", "-5.0", 20, "-0.0083333403#20", Less);
    test("0.0", "-5.0", 53, "-0.0083333333333333332#53", Greater);
    test(
        "0.0",
        "-5.0",
        200,
        "-0.0083333333333333333333333333333333333333333333333333333333333379#200",
        Less,
    );
    test("0.5", "-1000.0", 1, "1.0e-2566#1", Less);
    test("0.5", "-1000.0", 20, "1.3931081e-2566#20", Less);
    test("0.5", "-1000.0", 53, "1.3931086891239053e-2566#53", Less);
    test(
        "0.5",
        "-1000.0",
        200,
        "1.3931086891239053035101753385461035303553595371762577850574194e-2566#200",
        Greater,
    );
    test("100.5", "-300.0", 1, "7.7e-531#1", Greater);
    test("100.5", "-300.0", 20, "6.0476496e-531#20", Less);
    test("100.5", "-300.0", 53, "6.0476531526119672e-531#53", Greater);
    test(
        "100.5",
        "-300.0",
        200,
        "6.0476531526119670615491462905455813923716128975912284832008357e-531#200",
        Greater,
    );
    test("-100.5", "-300.0", 1, "9.3e-712#1", Greater);
    test("-100.5", "-300.0", 20, "7.3076181e-712#20", Less);
    test(
        "-100.5",
        "-300.0",
        53,
        "7.3076184756808903e-712#53",
        Greater,
    );
    test(
        "-100.5",
        "-300.0",
        200,
        "7.3076184756808900007784059668977516749009868870976463482385244e-712#200",
        Greater,
    );
    test("-7.0", "-200.0", 1, "3.8e-388#1", Less);
    test("-7.0", "-200.0", 20, "4.3478730e-388#20", Greater);
    test("-7.0", "-200.0", 53, "4.3478728730825179e-388#53", Greater);
    test(
        "-7.0",
        "-200.0",
        200,
        "4.3478728730825176061781382442374513581564969103112934312704230e-388#200",
        Greater,
    );
    test("0.75", "-0.25", 1, "1.0#1", Less);
    test("0.75", "-0.25", 20, "1.4464092#20", Greater);
    test("0.75", "-0.25", 53, "1.4464090846320772#53", Greater);
    test(
        "0.75",
        "-0.25",
        200,
        "1.4464090846320771425357014498431290033987440628294334348746456#200",
        Less,
    );
    test("0.3", "2.5", 1, "0.50#1", Less);
    test("0.3", "2.5", 20, "0.59113789#20", Greater);
    test("0.3", "2.5", 53, "0.59113769279358941#53", Less);
    test(
        "0.3",
        "2.5",
        200,
        "0.59113769279358942349212089118304395998155723345238557822492725#200",
        Less,
    );
    test("-2.5", "0.25", 1, "2.0#1", Greater);
    test("-2.5", "0.25", 20, "1.8436470#20", Greater);
    test("-2.5", "0.25", 53, "1.8436462374301157#53", Greater);
    test(
        "-2.5",
        "0.25",
        200,
        "1.8436462374301156014207815983281430468991061937667240990090081#200",
        Greater,
    );
    test("-2.5", "5.25", 1, "-2.0#1", Less);
    test("-2.5", "5.25", 20, "-1.7014122#20", Less);
    test("-2.5", "5.25", 53, "-1.7014118109096281#53", Greater);
    test(
        "-2.5",
        "5.25",
        200,
        "-1.7014118109096281673267955179883741985543509307710490952768676#200",
        Greater,
    );
    test("2.5", "-5.25", 1, "-1.0#1", Less);
    test("2.5", "-5.25", 20, "-0.75563622#20", Greater);
    test("2.5", "-5.25", 53, "-0.75563639844436126#53", Greater);
    test(
        "2.5",
        "-5.25",
        200,
        "-0.75563639844436126964629861481254910633448242052077468827274922#200",
        Greater,
    );
    test("-3.7", "-2.6", 1, "-0.016#1", Less);
    test("-3.7", "-2.6", 20, "-0.013291895#20", Less);
    test("-3.7", "-2.6", 53, "-0.013291890631019081#53", Less);
    test(
        "-3.7",
        "-2.6",
        200,
        "-0.013291890631019080782981495044899912148371959552643947986627148#200",
        Greater,
    );
    test("-3.7", "1.2", 1, "-4.0#1", Less);
    test("-3.7", "1.2", 20, "-3.8625336#20", Greater);
    test("-3.7", "1.2", 53, "-3.8625340179258383#53", Greater);
    test(
        "-3.7",
        "1.2",
        200,
        "-3.8625340179258384448218517289138592198169693366925008365406395#200",
        Greater,
    );
    test("100.5", "-1000.25", 1, "4.0e-2426#1", Greater);
    test("100.5", "-1000.25", 20, "3.8666419e-2426#20", Greater);
    test(
        "100.5",
        "-1000.25",
        53,
        "3.8666401838635951e-2426#53",
        Greater,
    );
    test(
        "100.5",
        "-1000.25",
        200,
        "3.8666401838635949698211444192827651312132835406297586600872346e-2426#200",
        Greater,
    );
    test("1000000.0", "0.5", 1, "1.0e3#1", Greater);
    test("1000000.0", "0.5", 20, "1000.0000#20", Greater);
    test("1000000.0", "0.5", 53, "999.99987500000782#53", Greater);
    test(
        "1000000.0",
        "0.5",
        200,
        "999.99987500000781250488281185912933731099820254221542995395610#200",
        Less,
    );
    test("1.0e25", "100.3", 1, "1.9e2507#1", Less);
    test("1.0e25", "100.3", 20, "2.0271917e2507#20", Less);
    test("1.0e25", "100.3", 53, "2.0271917487365905e2507#53", Greater);
    test(
        "1.0e25",
        "100.3",
        200,
        "2.0271917487365903087620868784084520772472922182906363908393871e2507#200",
        Greater,
    );
    test("1.0e25", "-100.3", 1, "5.3e-2508#1", Greater);
    test("1.0e25", "-100.3", 20, "4.9329321e-2508#20", Less);
    test(
        "1.0e25",
        "-100.3",
        53,
        "4.9329324698723321e-2508#53",
        Greater,
    );
    test(
        "1.0e25",
        "-100.3",
        200,
        "4.9329324698723318544824213161886527804378871679556868106869864e-2508#200",
        Greater,
    );
    test("-1000000.3", "500000.1", 1, "5.4e2933368#1", Greater);
    test(
        "-1000000.3",
        "500000.1",
        20,
        "4.5797613e2933368#20",
        Greater,
    );
    test(
        "-1000000.3",
        "500000.1",
        53,
        "4.5797598006762863e2933368#53",
        Greater,
    );
    test(
        "-1000000.3",
        "500000.1",
        200,
        "4.5797598006762860655704418204942796023328931759469600364663760e2933368#200",
        Less,
    );
    test("-1000000.3", "-500000.1", 1, "4.0e-3046991#1", Greater);
    test(
        "-1000000.3",
        "-500000.1",
        20,
        "3.6645782e-3046991#20",
        Greater,
    );
    test(
        "-1000000.3",
        "-500000.1",
        53,
        "3.6645779605173507e-3046991#53",
        Less,
    );
    test(
        "-1000000.3",
        "-500000.1",
        200,
        "3.6645779605173508454379769305075588652521952603652425970841409e-3046991#200",
        Less,
    );
    test("-2047.984375", "2048.25", 1, "9.2e5892#1", Greater);
    test("-2047.984375", "2048.25", 20, "7.8866440e5892#20", Greater);
    test(
        "-2047.984375",
        "2048.25",
        53,
        "7.8866430476146121e5892#53",
        Greater,
    );
    test(
        "-2047.984375",
        "2048.25",
        200,
        "7.8866430476146120677319244100456422363760681656308422947856997e5892#200",
        Less,
    );
}

#[test]
fn test_generalized_pochhammer_round() {
    let test = |s, t, rm, out: &str, o_out: Ordering| {
        let (z, o) = generalized_pochhammer_round_all(
            Float::from_str(s).unwrap(),
            Float::from_str(t).unwrap(),
            rm,
        );
        assert_eq!(ComparableFloatRef(&z).to_string(), out);
        assert_eq!(o, o_out);
    };
    test("0.5", "0.5", Floor, "0.50#1", Less);
    test("0.5", "0.5", Ceiling, "1.0#1", Greater);
    test("0.5", "0.5", Down, "0.50#1", Less);
    test("0.5", "0.5", Up, "1.0#1", Greater);
    test("0.5", "0.5", Nearest, "0.50#1", Less);
    test("1.0", "0.5", Floor, "0.50#1", Less);
    test("1.0", "0.5", Ceiling, "1.0#1", Greater);
    test("1.0", "0.5", Down, "0.50#1", Less);
    test("1.0", "0.5", Up, "1.0#1", Greater);
    test("1.0", "0.5", Nearest, "1.0#1", Greater);
    test("2.5", "3.0", Floor, "32.0#3", Less);
    test("2.5", "3.0", Ceiling, "40.0#3", Greater);
    test("2.5", "3.0", Down, "32.0#3", Less);
    test("2.5", "3.0", Up, "40.0#3", Greater);
    test("2.5", "3.0", Nearest, "40.0#3", Greater);
    test("2.5", "-2.0", Floor, "1.2#3", Less);
    test("2.5", "-2.0", Ceiling, "1.5#3", Greater);
    test("2.5", "-2.0", Down, "1.2#3", Less);
    test("2.5", "-2.0", Up, "1.5#3", Greater);
    test("2.5", "-2.0", Nearest, "1.2#3", Less);
    test("4.0", "-3.0", Floor, "0.12#2", Less);
    test("4.0", "-3.0", Ceiling, "0.19#2", Greater);
    test("4.0", "-3.0", Down, "0.12#2", Less);
    test("4.0", "-3.0", Up, "0.19#2", Greater);
    test("4.0", "-3.0", Nearest, "0.19#2", Greater);
    test("-2.0", "-3.0", Floor, "-0.023#2", Less);
    test("-2.0", "-3.0", Ceiling, "-0.016#2", Greater);
    test("-2.0", "-3.0", Down, "-0.016#2", Greater);
    test("-2.0", "-3.0", Up, "-0.023#2", Less);
    test("-2.0", "-3.0", Nearest, "-0.016#2", Greater);
    test("0.0", "-5.0", Floor, "-0.0098#3", Less);
    test("0.0", "-5.0", Ceiling, "-0.0078#3", Greater);
    test("0.0", "-5.0", Down, "-0.0078#3", Greater);
    test("0.0", "-5.0", Up, "-0.0098#3", Less);
    test("0.0", "-5.0", Nearest, "-0.0078#3", Greater);
    test("0.5", "-1000.0", Floor, "1.392e-2566#7", Less);
    test("0.5", "-1000.0", Ceiling, "1.408e-2566#7", Greater);
    test("0.5", "-1000.0", Down, "1.392e-2566#7", Less);
    test("0.5", "-1000.0", Up, "1.408e-2566#7", Greater);
    test("0.5", "-1000.0", Nearest, "1.392e-2566#7", Less);
    test("100.5", "-300.0", Floor, "6.041e-531#8", Less);
    test("100.5", "-300.0", Ceiling, "6.071e-531#8", Greater);
    test("100.5", "-300.0", Down, "6.041e-531#8", Less);
    test("100.5", "-300.0", Up, "6.071e-531#8", Greater);
    test("100.5", "-300.0", Nearest, "6.041e-531#8", Less);
    test("-100.5", "-300.0", Floor, "7.280e-712#8", Less);
    test("-100.5", "-300.0", Ceiling, "7.316e-712#8", Greater);
    test("-100.5", "-300.0", Down, "7.280e-712#8", Less);
    test("-100.5", "-300.0", Up, "7.316e-712#8", Greater);
    test("-100.5", "-300.0", Nearest, "7.316e-712#8", Greater);
    test("-7.0", "-200.0", Floor, "4.22e-388#5", Less);
    test("-7.0", "-200.0", Ceiling, "4.46e-388#5", Greater);
    test("-7.0", "-200.0", Down, "4.22e-388#5", Less);
    test("-7.0", "-200.0", Up, "4.46e-388#5", Greater);
    test("-7.0", "-200.0", Nearest, "4.46e-388#5", Greater);
    test("0.75", "-0.25", Floor, "1.0#2", Less);
    test("0.75", "-0.25", Ceiling, "1.5#2", Greater);
    test("0.75", "-0.25", Down, "1.0#2", Less);
    test("0.75", "-0.25", Up, "1.5#2", Greater);
    test("0.75", "-0.25", Nearest, "1.5#2", Greater);
    test("0.3", "2.5", Floor, "0.562#4", Less);
    test("0.3", "2.5", Ceiling, "0.625#4", Greater);
    test("0.3", "2.5", Down, "0.562#4", Less);
    test("0.3", "2.5", Up, "0.625#4", Greater);
    test("0.3", "2.5", Nearest, "0.562#4", Less);
    test("-2.5", "0.25", Floor, "1.8#3", Less);
    test("-2.5", "0.25", Ceiling, "2.0#3", Greater);
    test("-2.5", "0.25", Down, "1.8#3", Less);
    test("-2.5", "0.25", Up, "2.0#3", Greater);
    test("-2.5", "0.25", Nearest, "1.8#3", Less);
    test("-2.5", "5.25", Floor, "-1.75#5", Less);
    test("-2.5", "5.25", Ceiling, "-1.69#5", Greater);
    test("-2.5", "5.25", Down, "-1.69#5", Greater);
    test("-2.5", "5.25", Up, "-1.75#5", Less);
    test("-2.5", "5.25", Nearest, "-1.69#5", Greater);
    test("2.5", "-5.25", Floor, "-0.781#5", Less);
    test("2.5", "-5.25", Ceiling, "-0.750#5", Greater);
    test("2.5", "-5.25", Down, "-0.750#5", Greater);
    test("2.5", "-5.25", Up, "-0.781#5", Less);
    test("2.5", "-5.25", Nearest, "-0.750#5", Greater);
    test("-3.7", "-2.6", Floor, "-0.01331#7", Less);
    test("-3.7", "-2.6", Ceiling, "-0.01318#7", Greater);
    test("-3.7", "-2.6", Down, "-0.01318#7", Greater);
    test("-3.7", "-2.6", Up, "-0.01331#7", Less);
    test("-3.7", "-2.6", Nearest, "-0.01331#7", Less);
    test("-3.7", "1.2", Floor, "-3.875#7", Less);
    test("-3.7", "1.2", Ceiling, "-3.844#7", Greater);
    test("-3.7", "1.2", Down, "-3.844#7", Greater);
    test("-3.7", "1.2", Up, "-3.875#7", Less);
    test("-3.7", "1.2", Nearest, "-3.875#7", Less);
    test("100.5", "-1000.25", Floor, "3.8665e-2426#12", Less);
    test("100.5", "-1000.25", Ceiling, "3.8675e-2426#12", Greater);
    test("100.5", "-1000.25", Down, "3.8665e-2426#12", Less);
    test("100.5", "-1000.25", Up, "3.8675e-2426#12", Greater);
    test("100.5", "-1000.25", Nearest, "3.8665e-2426#12", Less);
    test("1000000.0", "0.5", Floor, "999.938#14", Less);
    test("1000000.0", "0.5", Ceiling, "1000.00#14", Greater);
    test("1000000.0", "0.5", Down, "999.938#14", Less);
    test("1000000.0", "0.5", Up, "1000.00#14", Greater);
    test("1000000.0", "0.5", Nearest, "1000.00#14", Greater);
    test("1.0e25", "100.3", Floor, "2.02701e2507#14", Less);
    test("1.0e25", "100.3", Ceiling, "2.02724e2507#14", Greater);
    test("1.0e25", "100.3", Down, "2.02701e2507#14", Less);
    test("1.0e25", "100.3", Up, "2.02724e2507#14", Greater);
    test("1.0e25", "100.3", Nearest, "2.02724e2507#14", Greater);
    test("1.0e25", "-100.3", Floor, "4.93266e-2508#14", Less);
    test("1.0e25", "-100.3", Ceiling, "4.93298e-2508#14", Greater);
    test("1.0e25", "-100.3", Down, "4.93266e-2508#14", Less);
    test("1.0e25", "-100.3", Up, "4.93298e-2508#14", Greater);
    test("1.0e25", "-100.3", Nearest, "4.93298e-2508#14", Greater);
    test(
        "-1000000.3",
        "500000.1",
        Floor,
        "4.579759775e2933368#27",
        Less,
    );
    test(
        "-1000000.3",
        "500000.1",
        Ceiling,
        "4.579759815e2933368#27",
        Greater,
    );
    test(
        "-1000000.3",
        "500000.1",
        Down,
        "4.579759775e2933368#27",
        Less,
    );
    test(
        "-1000000.3",
        "500000.1",
        Up,
        "4.579759815e2933368#27",
        Greater,
    );
    test(
        "-1000000.3",
        "500000.1",
        Nearest,
        "4.579759815e2933368#27",
        Greater,
    );
    test(
        "-1000000.3",
        "-500000.1",
        Floor,
        "3.664577944e-3046991#27",
        Less,
    );
    test(
        "-1000000.3",
        "-500000.1",
        Ceiling,
        "3.664577974e-3046991#27",
        Greater,
    );
    test(
        "-1000000.3",
        "-500000.1",
        Down,
        "3.664577944e-3046991#27",
        Less,
    );
    test(
        "-1000000.3",
        "-500000.1",
        Up,
        "3.664577974e-3046991#27",
        Greater,
    );
    test(
        "-1000000.3",
        "-500000.1",
        Nearest,
        "3.664577974e-3046991#27",
        Greater,
    );
    test("-2047.984375", "2048.25", Floor, "7.886635e5892#17", Less);
    test(
        "-2047.984375",
        "2048.25",
        Ceiling,
        "7.886705e5892#17",
        Greater,
    );
    test("-2047.984375", "2048.25", Down, "7.886635e5892#17", Less);
    test("-2047.984375", "2048.25", Up, "7.886705e5892#17", Greater);
    test("-2047.984375", "2048.25", Nearest, "7.886635e5892#17", Less);
}

// All the forms of the function give the same result.
#[allow(clippy::needless_pass_by_value)]
fn generalized_pochhammer_rational_prec_round_all(
    x: Rational,
    y: Rational,
    prec: u64,
    rm: RoundingMode,
) -> (Float, Ordering) {
    let (z, o) = Float::generalized_pochhammer_rational_prec_round_ref_ref(&x, &y, prec, rm);
    assert!(z.is_valid());
    for (z_alt, o_alt) in [
        Float::generalized_pochhammer_rational_prec_round(x.clone(), y.clone(), prec, rm),
        Float::generalized_pochhammer_rational_prec_round_val_ref(x.clone(), &y, prec, rm),
        Float::generalized_pochhammer_rational_prec_round_ref_val(&x, y.clone(), prec, rm),
    ] {
        assert_eq!(ComparableFloatRef(&z_alt), ComparableFloatRef(&z));
        assert_eq!(o_alt, o);
    }
    (z, o)
}

// All the forms of the function give the same result.
#[allow(clippy::needless_pass_by_value)]
fn generalized_pochhammer_rational_prec_all(
    x: Rational,
    y: Rational,
    prec: u64,
) -> (Float, Ordering) {
    let (z, o) = Float::generalized_pochhammer_rational_prec_ref_ref(&x, &y, prec);
    assert!(z.is_valid());
    for (z_alt, o_alt) in [
        Float::generalized_pochhammer_rational_prec(x.clone(), y.clone(), prec),
        Float::generalized_pochhammer_rational_prec_val_ref(x.clone(), &y, prec),
        Float::generalized_pochhammer_rational_prec_ref_val(&x, y.clone(), prec),
    ] {
        assert_eq!(ComparableFloatRef(&z_alt), ComparableFloatRef(&z));
        assert_eq!(o_alt, o);
    }
    (z, o)
}

#[test]
fn test_generalized_pochhammer_rational_prec_round() {
    let test = |s, t, prec, rm: RoundingMode, out: &str, o_out: Ordering| {
        let (z, o) = generalized_pochhammer_rational_prec_round_all(
            Rational::from_str(s).unwrap(),
            Rational::from_str(t).unwrap(),
            prec,
            rm,
        );
        oracle_row!(
            "azurite",
            "az_float_generalized_pochhammer_rational",
            "generalized_pochhammer_rational_prec_round({s}, {t}, {prec}, {rm}) = ({:#x}, {o:?})",
            ComparableFloatRef(&z)
        );
        assert_eq!(ComparableFloatRef(&z).to_string(), out);
        assert_eq!(o, o_out);
    };
    test("1/2", "1/2", 1, Floor, "0.50#1", Less);
    test("1/2", "1/2", 1, Ceiling, "1.0#1", Greater);
    test("1/2", "1/2", 1, Down, "0.50#1", Less);
    test("1/2", "1/2", 1, Up, "1.0#1", Greater);
    test("1/2", "1/2", 1, Nearest, "0.50#1", Less);
    test("1/2", "1/2", 20, Floor, "0.56418896#20", Less);
    test("1/2", "1/2", 20, Ceiling, "0.56418991#20", Greater);
    test("1/2", "1/2", 20, Down, "0.56418896#20", Less);
    test("1/2", "1/2", 20, Up, "0.56418991#20", Greater);
    test("1/2", "1/2", 20, Nearest, "0.56418991#20", Greater);
    test(
        "1/2",
        "1/2",
        100,
        Floor,
        "0.56418958354775628694807945156018#100",
        Less,
    );
    test(
        "1/2",
        "1/2",
        100,
        Ceiling,
        "0.56418958354775628694807945156097#100",
        Greater,
    );
    test("1/3", "2/7", 1, Floor, "0.50#1", Less);
    test("1/3", "2/7", 1, Ceiling, "1.0#1", Greater);
    test("1/3", "2/7", 1, Down, "0.50#1", Less);
    test("1/3", "2/7", 1, Up, "1.0#1", Greater);
    test("1/3", "2/7", 1, Nearest, "0.50#1", Less);
    test("1/3", "2/7", 20, Floor, "0.54016304#20", Less);
    test("1/3", "2/7", 20, Ceiling, "0.54016399#20", Greater);
    test("1/3", "2/7", 20, Down, "0.54016304#20", Less);
    test("1/3", "2/7", 20, Up, "0.54016399#20", Greater);
    test("1/3", "2/7", 20, Nearest, "0.54016304#20", Less);
    test(
        "1/3",
        "2/7",
        100,
        Floor,
        "0.54016344558205732638199607436830#100",
        Less,
    );
    test(
        "1/3",
        "2/7",
        100,
        Ceiling,
        "0.54016344558205732638199607436909#100",
        Greater,
    );
    test("1/3", "-1", 1, Floor, "-2.0#1", Less);
    test("1/3", "-1", 1, Ceiling, "-1.0#1", Greater);
    test("1/3", "-1", 1, Down, "-1.0#1", Greater);
    test("1/3", "-1", 1, Up, "-2.0#1", Less);
    test("1/3", "-1", 1, Nearest, "-2.0#1", Less);
    test("1/3", "-1", 20, Floor, "-1.5000000#20", Equal);
    test("1/3", "-1", 20, Ceiling, "-1.5000000#20", Equal);
    test("1/3", "-1", 20, Down, "-1.5000000#20", Equal);
    test("1/3", "-1", 20, Up, "-1.5000000#20", Equal);
    test("1/3", "-1", 20, Nearest, "-1.5000000#20", Equal);
    test(
        "1/3",
        "-1",
        100,
        Floor,
        "-1.5000000000000000000000000000000#100",
        Equal,
    );
    test(
        "1/3",
        "-1",
        100,
        Ceiling,
        "-1.5000000000000000000000000000000#100",
        Equal,
    );
    test("1/3", "-3", 1, Floor, "-0.50#1", Less);
    test("1/3", "-3", 1, Ceiling, "-0.25#1", Greater);
    test("1/3", "-3", 1, Down, "-0.25#1", Greater);
    test("1/3", "-3", 1, Up, "-0.50#1", Less);
    test("1/3", "-3", 1, Nearest, "-0.25#1", Greater);
    test("1/3", "-3", 20, Floor, "-0.33750010#20", Less);
    test("1/3", "-3", 20, Ceiling, "-0.33749962#20", Greater);
    test("1/3", "-3", 20, Down, "-0.33749962#20", Greater);
    test("1/3", "-3", 20, Up, "-0.33750010#20", Less);
    test("1/3", "-3", 20, Nearest, "-0.33750010#20", Less);
    test(
        "1/3",
        "-3",
        100,
        Floor,
        "-0.33750000000000000000000000000008#100",
        Less,
    );
    test(
        "1/3",
        "-3",
        100,
        Ceiling,
        "-0.33749999999999999999999999999968#100",
        Greater,
    );
    test("1/3", "10", 1, Floor, "2.6e5#1", Less);
    test("1/3", "10", 1, Ceiling, "5.2e5#1", Greater);
    test("1/3", "10", 1, Down, "2.6e5#1", Less);
    test("1/3", "10", 1, Up, "5.2e5#1", Greater);
    test("1/3", "10", 1, Nearest, "2.6e5#1", Less);
    test("1/3", "10", 20, Floor, "288591.00#20", Less);
    test("1/3", "10", 20, Ceiling, "288591.50#20", Greater);
    test("1/3", "10", 20, Down, "288591.00#20", Less);
    test("1/3", "10", 20, Up, "288591.50#20", Greater);
    test("1/3", "10", 20, Nearest, "288591.00#20", Less);
    test(
        "1/3",
        "10",
        100,
        Floor,
        "288591.23778556791816965570966478#100",
        Less,
    );
    test(
        "1/3",
        "10",
        100,
        Ceiling,
        "288591.23778556791816965570966520#100",
        Greater,
    );
    test("4/3", "-3", 1, Floor, "2.0#1", Less);
    test("4/3", "-3", 1, Ceiling, "4.0#1", Greater);
    test("4/3", "-3", 1, Down, "2.0#1", Less);
    test("4/3", "-3", 1, Up, "4.0#1", Greater);
    test("4/3", "-3", 1, Nearest, "2.0#1", Less);
    test("4/3", "-3", 20, Floor, "2.6999969#20", Less);
    test("4/3", "-3", 20, Ceiling, "2.7000008#20", Greater);
    test("4/3", "-3", 20, Down, "2.6999969#20", Less);
    test("4/3", "-3", 20, Up, "2.7000008#20", Greater);
    test("4/3", "-3", 20, Nearest, "2.7000008#20", Greater);
    test(
        "4/3",
        "-3",
        100,
        Floor,
        "2.6999999999999999999999999999975#100",
        Less,
    );
    test(
        "4/3",
        "-3",
        100,
        Ceiling,
        "2.7000000000000000000000000000006#100",
        Greater,
    );
    test("-10/3", "-7", 1, Floor, "-1.9e-6#1", Less);
    test("-10/3", "-7", 1, Ceiling, "-9.5e-7#1", Greater);
    test("-10/3", "-7", 1, Down, "-9.5e-7#1", Greater);
    test("-10/3", "-7", 1, Up, "-1.9e-6#1", Less);
    test("-10/3", "-7", 1, Nearest, "-9.5e-7#1", Greater);
    test("-10/3", "-7", 20, Floor, "-1.1591765e-6#20", Less);
    test("-10/3", "-7", 20, Ceiling, "-1.1591746e-6#20", Greater);
    test("-10/3", "-7", 20, Down, "-1.1591746e-6#20", Greater);
    test("-10/3", "-7", 20, Up, "-1.1591765e-6#20", Less);
    test("-10/3", "-7", 20, Nearest, "-1.1591765e-6#20", Less);
    test(
        "-10/3",
        "-7",
        100,
        Floor,
        "-1.1591761379537270878527245250511e-6#100",
        Less,
    );
    test(
        "-10/3",
        "-7",
        100,
        Ceiling,
        "-1.1591761379537270878527245250496e-6#100",
        Greater,
    );
    test("22/7", "-1000", 1, Floor, "-2.8e-2558#1", Less);
    test("22/7", "-1000", 1, Ceiling, "-1.4e-2558#1", Greater);
    test("22/7", "-1000", 1, Down, "-1.4e-2558#1", Greater);
    test("22/7", "-1000", 1, Up, "-2.8e-2558#1", Less);
    test("22/7", "-1000", 1, Nearest, "-1.4e-2558#1", Greater);
    test("22/7", "-1000", 20, Floor, "-2.1001024e-2558#20", Less);
    test("22/7", "-1000", 20, Ceiling, "-2.1000997e-2558#20", Greater);
    test("22/7", "-1000", 20, Down, "-2.1000997e-2558#20", Greater);
    test("22/7", "-1000", 20, Up, "-2.1001024e-2558#20", Less);
    test("22/7", "-1000", 20, Nearest, "-2.1000997e-2558#20", Greater);
    test(
        "22/7",
        "-1000",
        100,
        Floor,
        "-2.1001002353111759605339595470839e-2558#100",
        Less,
    );
    test(
        "22/7",
        "-1000",
        100,
        Ceiling,
        "-2.1001002353111759605339595470817e-2558#100",
        Greater,
    );
    test("-22/7", "-1000", 1, Floor, "6.1e-2577#1", Less);
    test("-22/7", "-1000", 1, Ceiling, "1.2e-2576#1", Greater);
    test("-22/7", "-1000", 1, Down, "6.1e-2577#1", Less);
    test("-22/7", "-1000", 1, Up, "1.2e-2576#1", Greater);
    test("-22/7", "-1000", 1, Nearest, "6.1e-2577#1", Less);
    test("-22/7", "-1000", 20, Floor, "6.6265117e-2577#20", Less);
    test("-22/7", "-1000", 20, Ceiling, "6.6265234e-2577#20", Greater);
    test("-22/7", "-1000", 20, Down, "6.6265117e-2577#20", Less);
    test("-22/7", "-1000", 20, Up, "6.6265234e-2577#20", Greater);
    test("-22/7", "-1000", 20, Nearest, "6.6265117e-2577#20", Less);
    test(
        "-22/7",
        "-1000",
        100,
        Floor,
        "6.6265128228146903146531682562912e-2577#100",
        Less,
    );
    test(
        "-22/7",
        "-1000",
        100,
        Ceiling,
        "6.6265128228146903146531682563008e-2577#100",
        Greater,
    );
    test("5", "-4", 1, Floor, "0.031#1", Less);
    test("5", "-4", 1, Ceiling, "0.062#1", Greater);
    test("5", "-4", 1, Down, "0.031#1", Less);
    test("5", "-4", 1, Up, "0.062#1", Greater);
    test("5", "-4", 1, Nearest, "0.031#1", Less);
    test("5", "-4", 20, Floor, "0.041666627#20", Less);
    test("5", "-4", 20, Ceiling, "0.041666687#20", Greater);
    test("5", "-4", 20, Down, "0.041666627#20", Less);
    test("5", "-4", 20, Up, "0.041666687#20", Greater);
    test("5", "-4", 20, Nearest, "0.041666687#20", Greater);
    test(
        "5",
        "-4",
        100,
        Floor,
        "0.041666666666666666666666666666634#100",
        Less,
    );
    test(
        "5",
        "-4",
        100,
        Ceiling,
        "0.041666666666666666666666666666683#100",
        Greater,
    );
    test("-5", "-4", 1, Floor, "0.00024#1", Less);
    test("-5", "-4", 1, Ceiling, "0.00049#1", Greater);
    test("-5", "-4", 1, Down, "0.00024#1", Less);
    test("-5", "-4", 1, Up, "0.00049#1", Greater);
    test("-5", "-4", 1, Nearest, "0.00024#1", Less);
    test("-5", "-4", 20, Floor, "0.00033068750#20", Less);
    test("-5", "-4", 20, Ceiling, "0.00033068797#20", Greater);
    test("-5", "-4", 20, Down, "0.00033068750#20", Less);
    test("-5", "-4", 20, Up, "0.00033068797#20", Greater);
    test("-5", "-4", 20, Nearest, "0.00033068797#20", Greater);
    test(
        "-5",
        "-4",
        100,
        Floor,
        "0.00033068783068783068783068783068764#100",
        Less,
    );
    test(
        "-5",
        "-4",
        100,
        Ceiling,
        "0.00033068783068783068783068783068802#100",
        Greater,
    );
    test("-10/3", "2/7", 1, Floor, "8.0#1", Less);
    test("-10/3", "2/7", 1, Ceiling, "16.0#1", Greater);
    test("-10/3", "2/7", 1, Down, "8.0#1", Less);
    test("-10/3", "2/7", 1, Up, "16.0#1", Greater);
    test("-10/3", "2/7", 1, Nearest, "8.0#1", Less);
    test("-10/3", "2/7", 20, Floor, "8.4447937#20", Less);
    test("-10/3", "2/7", 20, Ceiling, "8.4448090#20", Greater);
    test("-10/3", "2/7", 20, Down, "8.4447937#20", Less);
    test("-10/3", "2/7", 20, Up, "8.4448090#20", Greater);
    test("-10/3", "2/7", 20, Nearest, "8.4447937#20", Less);
    test(
        "-10/3",
        "2/7",
        100,
        Floor,
        "8.4447964481134368942198762432102#100",
        Less,
    );
    test(
        "-10/3",
        "2/7",
        100,
        Ceiling,
        "8.4447964481134368942198762432228#100",
        Greater,
    );
    test("-10/3", "11/3", 1, Floor, "4.0#1", Less);
    test("-10/3", "11/3", 1, Ceiling, "8.0#1", Greater);
    test("-10/3", "11/3", 1, Down, "4.0#1", Less);
    test("-10/3", "11/3", 1, Up, "8.0#1", Greater);
    test("-10/3", "11/3", 1, Nearest, "8.0#1", Greater);
    test("-10/3", "11/3", 20, Floor, "6.8387833#20", Less);
    test("-10/3", "11/3", 20, Ceiling, "6.8387909#20", Greater);
    test("-10/3", "11/3", 20, Down, "6.8387833#20", Less);
    test("-10/3", "11/3", 20, Up, "6.8387909#20", Greater);
    test("-10/3", "11/3", 20, Nearest, "6.8387909#20", Greater);
    test(
        "-10/3",
        "11/3",
        100,
        Floor,
        "6.8387900333469287670219067761291#100",
        Less,
    );
    test(
        "-10/3",
        "11/3",
        100,
        Ceiling,
        "6.8387900333469287670219067761354#100",
        Greater,
    );
    test("10/3", "-11/2", 1, Floor, "-1.0#1", Less);
    test("10/3", "-11/2", 1, Ceiling, "-0.50#1", Greater);
    test("10/3", "-11/2", 1, Down, "-0.50#1", Greater);
    test("10/3", "-11/2", 1, Up, "-1.0#1", Less);
    test("10/3", "-11/2", 1, Nearest, "-1.0#1", Less);
    test("10/3", "-11/2", 20, Floor, "-0.96442318#20", Less);
    test("10/3", "-11/2", 20, Ceiling, "-0.96442223#20", Greater);
    test("10/3", "-11/2", 20, Down, "-0.96442223#20", Greater);
    test("10/3", "-11/2", 20, Up, "-0.96442318#20", Less);
    test("10/3", "-11/2", 20, Nearest, "-0.96442223#20", Greater);
    test(
        "10/3",
        "-11/2",
        100,
        Floor,
        "-0.96442254222128348176516493248010#100",
        Less,
    );
    test(
        "10/3",
        "-11/2",
        100,
        Ceiling,
        "-0.96442254222128348176516493247931#100",
        Greater,
    );
    test("-1/3", "-100/3", 1, Floor, "-1.2e-38#1", Less);
    test("-1/3", "-100/3", 1, Ceiling, "-5.9e-39#1", Greater);
    test("-1/3", "-100/3", 1, Down, "-5.9e-39#1", Greater);
    test("-1/3", "-100/3", 1, Up, "-1.2e-38#1", Less);
    test("-1/3", "-100/3", 1, Nearest, "-1.2e-38#1", Less);
    test("-1/3", "-100/3", 20, Floor, "-9.8307589e-39#20", Less);
    test("-1/3", "-100/3", 20, Ceiling, "-9.8307477e-39#20", Greater);
    test("-1/3", "-100/3", 20, Down, "-9.8307477e-39#20", Greater);
    test("-1/3", "-100/3", 20, Up, "-9.8307589e-39#20", Less);
    test("-1/3", "-100/3", 20, Nearest, "-9.8307477e-39#20", Greater);
    test(
        "-1/3",
        "-100/3",
        100,
        Floor,
        "-9.8307524857992029827909107081293e-39#100",
        Less,
    );
    test(
        "-1/3",
        "-100/3",
        100,
        Ceiling,
        "-9.8307524857992029827909107081200e-39#100",
        Greater,
    );
    test("1000/3", "1000/7", 1, Floor, "5.9e371#1", Less);
    test("1000/3", "1000/7", 1, Ceiling, "1.2e372#1", Greater);
    test("1000/3", "1000/7", 1, Down, "5.9e371#1", Less);
    test("1000/3", "1000/7", 1, Up, "1.2e372#1", Greater);
    test("1000/3", "1000/7", 1, Nearest, "1.2e372#1", Greater);
    test("1000/3", "1000/7", 20, Floor, "1.1337960e372#20", Less);
    test("1000/3", "1000/7", 20, Ceiling, "1.1337971e372#20", Greater);
    test("1000/3", "1000/7", 20, Down, "1.1337960e372#20", Less);
    test("1000/3", "1000/7", 20, Up, "1.1337971e372#20", Greater);
    test("1000/3", "1000/7", 20, Nearest, "1.1337960e372#20", Less);
    test(
        "1000/3",
        "1000/7",
        100,
        Floor,
        "1.1337962567670814468840540199368e372#100",
        Less,
    );
    test(
        "1000/3",
        "1000/7",
        100,
        Ceiling,
        "1.1337962567670814468840540199377e372#100",
        Greater,
    );
    test("1000/3", "-1000/7", 1, Floor, "2.1e-345#1", Less);
    test("1000/3", "-1000/7", 1, Ceiling, "4.2e-345#1", Greater);
    test("1000/3", "-1000/7", 1, Down, "2.1e-345#1", Less);
    test("1000/3", "-1000/7", 1, Up, "4.2e-345#1", Greater);
    test("1000/3", "-1000/7", 1, Nearest, "2.1e-345#1", Less);
    test("1000/3", "-1000/7", 20, Floor, "2.8804345e-345#20", Less);
    test(
        "1000/3",
        "-1000/7",
        20,
        Ceiling,
        "2.8804385e-345#20",
        Greater,
    );
    test("1000/3", "-1000/7", 20, Down, "2.8804345e-345#20", Less);
    test("1000/3", "-1000/7", 20, Up, "2.8804385e-345#20", Greater);
    test(
        "1000/3",
        "-1000/7",
        20,
        Nearest,
        "2.8804385e-345#20",
        Greater,
    );
    test(
        "1000/3",
        "-1000/7",
        100,
        Floor,
        "2.8804365790216675640284870897258e-345#100",
        Less,
    );
    test(
        "1000/3",
        "-1000/7",
        100,
        Ceiling,
        "2.8804365790216675640284870897291e-345#100",
        Greater,
    );
    test(
        "100000000000000000000000000/3",
        "1/3",
        1,
        Floor,
        "2.7e8#1",
        Less,
    );
    test(
        "100000000000000000000000000/3",
        "1/3",
        1,
        Ceiling,
        "5.4e8#1",
        Greater,
    );
    test(
        "100000000000000000000000000/3",
        "1/3",
        1,
        Down,
        "2.7e8#1",
        Less,
    );
    test(
        "100000000000000000000000000/3",
        "1/3",
        1,
        Up,
        "5.4e8#1",
        Greater,
    );
    test(
        "100000000000000000000000000/3",
        "1/3",
        1,
        Nearest,
        "2.7e8#1",
        Less,
    );
    test(
        "100000000000000000000000000/3",
        "1/3",
        20,
        Floor,
        "3.2182938e8#20",
        Less,
    );
    test(
        "100000000000000000000000000/3",
        "1/3",
        20,
        Ceiling,
        "3.2182989e8#20",
        Greater,
    );
    test(
        "100000000000000000000000000/3",
        "1/3",
        20,
        Down,
        "3.2182938e8#20",
        Less,
    );
    test(
        "100000000000000000000000000/3",
        "1/3",
        20,
        Up,
        "3.2182989e8#20",
        Greater,
    );
    test(
        "100000000000000000000000000/3",
        "1/3",
        20,
        Nearest,
        "3.2182989e8#20",
        Greater,
    );
    test(
        "100000000000000000000000000/3",
        "1/3",
        100,
        Floor,
        "321829794.86854325261997759373879#100",
        Less,
    );
    test(
        "100000000000000000000000000/3",
        "1/3",
        100,
        Ceiling,
        "321829794.86854325261997759373921#100",
        Greater,
    );
    test(
        "100000000000000000000000000/3",
        "-7/3",
        1,
        Floor,
        "2.5e-60#1",
        Less,
    );
    test(
        "100000000000000000000000000/3",
        "-7/3",
        1,
        Ceiling,
        "5.0e-60#1",
        Greater,
    );
    test(
        "100000000000000000000000000/3",
        "-7/3",
        1,
        Down,
        "2.5e-60#1",
        Less,
    );
    test(
        "100000000000000000000000000/3",
        "-7/3",
        1,
        Up,
        "5.0e-60#1",
        Greater,
    );
    test(
        "100000000000000000000000000/3",
        "-7/3",
        1,
        Nearest,
        "2.5e-60#1",
        Less,
    );
    test(
        "100000000000000000000000000/3",
        "-7/3",
        20,
        Floor,
        "2.7965064e-60#20",
        Less,
    );
    test(
        "100000000000000000000000000/3",
        "-7/3",
        20,
        Ceiling,
        "2.7965112e-60#20",
        Greater,
    );
    test(
        "100000000000000000000000000/3",
        "-7/3",
        20,
        Down,
        "2.7965064e-60#20",
        Less,
    );
    test(
        "100000000000000000000000000/3",
        "-7/3",
        20,
        Up,
        "2.7965112e-60#20",
        Greater,
    );
    test(
        "100000000000000000000000000/3",
        "-7/3",
        20,
        Nearest,
        "2.7965112e-60#20",
        Greater,
    );
    test(
        "100000000000000000000000000/3",
        "-7/3",
        100,
        Floor,
        "2.7965092553584729801898965110283e-60#100",
        Less,
    );
    test(
        "100000000000000000000000000/3",
        "-7/3",
        100,
        Ceiling,
        "2.7965092553584729801898965110323e-60#100",
        Greater,
    );
    test(
        "-100000000000000000000000000/3",
        "7/5",
        1,
        Floor,
        "1.3e36#1",
        Less,
    );
    test(
        "-100000000000000000000000000/3",
        "7/5",
        1,
        Ceiling,
        "2.7e36#1",
        Greater,
    );
    test(
        "-100000000000000000000000000/3",
        "7/5",
        1,
        Down,
        "1.3e36#1",
        Less,
    );
    test(
        "-100000000000000000000000000/3",
        "7/5",
        1,
        Up,
        "2.7e36#1",
        Greater,
    );
    test(
        "-100000000000000000000000000/3",
        "7/5",
        1,
        Nearest,
        "2.7e36#1",
        Greater,
    );
    test(
        "-100000000000000000000000000/3",
        "7/5",
        20,
        Floor,
        "2.2474076e36#20",
        Less,
    );
    test(
        "-100000000000000000000000000/3",
        "7/5",
        20,
        Ceiling,
        "2.2474101e36#20",
        Greater,
    );
    test(
        "-100000000000000000000000000/3",
        "7/5",
        20,
        Down,
        "2.2474076e36#20",
        Less,
    );
    test(
        "-100000000000000000000000000/3",
        "7/5",
        20,
        Up,
        "2.2474101e36#20",
        Greater,
    );
    test(
        "-100000000000000000000000000/3",
        "7/5",
        20,
        Nearest,
        "2.2474076e36#20",
        Less,
    );
    test(
        "-100000000000000000000000000/3",
        "7/5",
        100,
        Floor,
        "2.2474082191034535873777489874979e36#100",
        Less,
    );
    test(
        "-100000000000000000000000000/3",
        "7/5",
        100,
        Ceiling,
        "2.2474082191034535873777489875000e36#100",
        Greater,
    );
    test(
        "-100000000000000000000000000/3",
        "-7/5",
        1,
        Floor,
        "-3.0e-36#1",
        Less,
    );
    test(
        "-100000000000000000000000000/3",
        "-7/5",
        1,
        Ceiling,
        "-1.5e-36#1",
        Greater,
    );
    test(
        "-100000000000000000000000000/3",
        "-7/5",
        1,
        Down,
        "-1.5e-36#1",
        Greater,
    );
    test(
        "-100000000000000000000000000/3",
        "-7/5",
        1,
        Up,
        "-3.0e-36#1",
        Less,
    );
    test(
        "-100000000000000000000000000/3",
        "-7/5",
        1,
        Nearest,
        "-1.5e-36#1",
        Greater,
    );
    test(
        "-100000000000000000000000000/3",
        "-7/5",
        20,
        Floor,
        "-2.1598676e-36#20",
        Less,
    );
    test(
        "-100000000000000000000000000/3",
        "-7/5",
        20,
        Ceiling,
        "-2.1598647e-36#20",
        Greater,
    );
    test(
        "-100000000000000000000000000/3",
        "-7/5",
        20,
        Down,
        "-2.1598647e-36#20",
        Greater,
    );
    test(
        "-100000000000000000000000000/3",
        "-7/5",
        20,
        Up,
        "-2.1598676e-36#20",
        Less,
    );
    test(
        "-100000000000000000000000000/3",
        "-7/5",
        20,
        Nearest,
        "-2.1598676e-36#20",
        Less,
    );
    test(
        "-100000000000000000000000000/3",
        "-7/5",
        100,
        Floor,
        "-2.1598666076722390930228496859476e-36#100",
        Less,
    );
    test(
        "-100000000000000000000000000/3",
        "-7/5",
        100,
        Ceiling,
        "-2.1598666076722390930228496859452e-36#100",
        Greater,
    );
    test(
        "1/100000000000000000000000000",
        "1/3",
        1,
        Floor,
        "2.6e-26#1",
        Less,
    );
    test(
        "1/100000000000000000000000000",
        "1/3",
        1,
        Ceiling,
        "5.2e-26#1",
        Greater,
    );
    test(
        "1/100000000000000000000000000",
        "1/3",
        1,
        Down,
        "2.6e-26#1",
        Less,
    );
    test(
        "1/100000000000000000000000000",
        "1/3",
        1,
        Up,
        "5.2e-26#1",
        Greater,
    );
    test(
        "1/100000000000000000000000000",
        "1/3",
        1,
        Nearest,
        "2.6e-26#1",
        Less,
    );
    test(
        "1/100000000000000000000000000",
        "1/3",
        20,
        Floor,
        "2.6789371e-26#20",
        Less,
    );
    test(
        "1/100000000000000000000000000",
        "1/3",
        20,
        Ceiling,
        "2.6789421e-26#20",
        Greater,
    );
    test(
        "1/100000000000000000000000000",
        "1/3",
        20,
        Down,
        "2.6789371e-26#20",
        Less,
    );
    test(
        "1/100000000000000000000000000",
        "1/3",
        20,
        Up,
        "2.6789421e-26#20",
        Greater,
    );
    test(
        "1/100000000000000000000000000",
        "1/3",
        20,
        Nearest,
        "2.6789371e-26#20",
        Less,
    );
    test(
        "1/100000000000000000000000000",
        "1/3",
        100,
        Floor,
        "2.6789385347077476336556928725292e-26#100",
        Less,
    );
    test(
        "1/100000000000000000000000000",
        "1/3",
        100,
        Ceiling,
        "2.6789385347077476336556928725332e-26#100",
        Greater,
    );
    test(
        "1/3",
        "1/100000000000000000000000000",
        1,
        Floor,
        "0.50#1",
        Less,
    );
    test(
        "1/3",
        "1/100000000000000000000000000",
        1,
        Ceiling,
        "1.0#1",
        Greater,
    );
    test(
        "1/3",
        "1/100000000000000000000000000",
        1,
        Down,
        "0.50#1",
        Less,
    );
    test(
        "1/3",
        "1/100000000000000000000000000",
        1,
        Up,
        "1.0#1",
        Greater,
    );
    test(
        "1/3",
        "1/100000000000000000000000000",
        1,
        Nearest,
        "1.0#1",
        Greater,
    );
    test(
        "1/3",
        "1/100000000000000000000000000",
        20,
        Floor,
        "0.99999905#20",
        Less,
    );
    test(
        "1/3",
        "1/100000000000000000000000000",
        20,
        Ceiling,
        "1.0000000#20",
        Greater,
    );
    test(
        "1/3",
        "1/100000000000000000000000000",
        20,
        Down,
        "0.99999905#20",
        Less,
    );
    test(
        "1/3",
        "1/100000000000000000000000000",
        20,
        Up,
        "1.0000000#20",
        Greater,
    );
    test(
        "1/3",
        "1/100000000000000000000000000",
        20,
        Nearest,
        "1.0000000#20",
        Greater,
    );
    test(
        "1/3",
        "1/100000000000000000000000000",
        100,
        Floor,
        "0.99999999999999999999999996867907#100",
        Less,
    );
    test(
        "1/3",
        "1/100000000000000000000000000",
        100,
        Ceiling,
        "0.99999999999999999999999996867986#100",
        Greater,
    );
}

#[test]
fn test_generalized_pochhammer_rational_prec() {
    let test = |s, t, prec, out: &str, o_out: Ordering| {
        let (z, o) = generalized_pochhammer_rational_prec_all(
            Rational::from_str(s).unwrap(),
            Rational::from_str(t).unwrap(),
            prec,
        );
        assert_eq!(ComparableFloatRef(&z).to_string(), out);
        assert_eq!(o, o_out);
    };
    test("1/2", "1/2", 1, "0.50#1", Less);
    test("1/2", "1/2", 20, "0.56418991#20", Greater);
    test("1/2", "1/2", 53, "0.56418958354775628#53", Less);
    test(
        "1/2",
        "1/2",
        200,
        "0.56418958354775628694807945156077258584405062932899885684408595#200",
        Greater,
    );
    test("1/3", "2/7", 1, "0.50#1", Less);
    test("1/3", "2/7", 20, "0.54016304#20", Less);
    test("1/3", "2/7", 53, "0.54016344558205731#53", Less);
    test(
        "1/3",
        "2/7",
        200,
        "0.54016344558205732638199607436860273808948153597278233303433558#200",
        Greater,
    );
    test("1/3", "-1", 1, "-2.0#1", Less);
    test("1/3", "-1", 20, "-1.5000000#20", Equal);
    test("1/3", "-1", 53, "-1.5000000000000000#53", Equal);
    test(
        "1/3",
        "-1",
        200,
        "-1.5000000000000000000000000000000000000000000000000000000000000#200",
        Equal,
    );
    test("1/3", "-3", 1, "-0.25#1", Greater);
    test("1/3", "-3", 20, "-0.33750010#20", Less);
    test("1/3", "-3", 53, "-0.33750000000000002#53", Less);
    test(
        "1/3",
        "-3",
        200,
        "-0.33750000000000000000000000000000000000000000000000000000000006#200",
        Less,
    );
    test("1/3", "10", 1, "2.6e5#1", Less);
    test("1/3", "10", 20, "288591.00#20", Less);
    test("1/3", "10", 53, "288591.23778556794#53", Greater);
    test(
        "1/3",
        "10",
        200,
        "288591.23778556791816965570966485461227116462598858575081711787#200",
        Less,
    );
    test("4/3", "-3", 1, "2.0#1", Less);
    test("4/3", "-3", 20, "2.7000008#20", Greater);
    test("4/3", "-3", 53, "2.7000000000000002#53", Greater);
    test(
        "4/3",
        "-3",
        200,
        "2.7000000000000000000000000000000000000000000000000000000000005#200",
        Greater,
    );
    test("-10/3", "-7", 1, "-9.5e-7#1", Greater);
    test("-10/3", "-7", 20, "-1.1591765e-6#20", Less);
    test("-10/3", "-7", 53, "-1.1591761379537271e-6#53", Less);
    test(
        "-10/3",
        "-7",
        200,
        "-1.1591761379537270878527245250505012814011116218246948297882086e-6#200",
        Less,
    );
    test("22/7", "-1000", 1, "-1.4e-2558#1", Greater);
    test("22/7", "-1000", 20, "-2.1000997e-2558#20", Greater);
    test("22/7", "-1000", 53, "-2.1001002353111759e-2558#53", Greater);
    test(
        "22/7",
        "-1000",
        200,
        "-2.1001002353111759605339595470836345139609557921813380431885076e-2558#200",
        Less,
    );
    test("-22/7", "-1000", 1, "6.1e-2577#1", Less);
    test("-22/7", "-1000", 20, "6.6265117e-2577#20", Less);
    test("-22/7", "-1000", 53, "6.6265128228146902e-2577#53", Less);
    test(
        "-22/7",
        "-1000",
        200,
        "6.6265128228146903146531682562957275318331342188474122597661087e-2577#200",
        Less,
    );
    test("5", "-4", 1, "0.031#1", Less);
    test("5", "-4", 20, "0.041666687#20", Greater);
    test("5", "-4", 53, "0.041666666666666664#53", Less);
    test(
        "5",
        "-4",
        200,
        "0.041666666666666666666666666666666666666666666666666666666666680#200",
        Greater,
    );
    test("-5", "-4", 1, "0.00024#1", Less);
    test("-5", "-4", 20, "0.00033068797#20", Greater);
    test("-5", "-4", 53, "0.00033068783068783067#53", Less);
    test(
        "-5",
        "-4",
        200,
        "0.00033068783068783068783068783068783068783068783068783068783068792#200",
        Greater,
    );
    test("-10/3", "2/7", 1, "8.0#1", Less);
    test("-10/3", "2/7", 20, "8.4447937#20", Less);
    test("-10/3", "2/7", 53, "8.4447964481134363#53", Less);
    test(
        "-10/3",
        "2/7",
        200,
        "8.4447964481134368942198762432160404872033503364019944464764880#200",
        Less,
    );
    test("-10/3", "11/3", 1, "8.0#1", Greater);
    test("-10/3", "11/3", 20, "6.8387909#20", Greater);
    test("-10/3", "11/3", 53, "6.8387900333469291#53", Greater);
    test(
        "-10/3",
        "11/3",
        200,
        "6.8387900333469287670219067761343401456910120766837763672517479#200",
        Greater,
    );
    test("10/3", "-11/2", 1, "-1.0#1", Less);
    test("10/3", "-11/2", 20, "-0.96442223#20", Greater);
    test("10/3", "-11/2", 53, "-0.96442254222128343#53", Greater);
    test(
        "10/3",
        "-11/2",
        200,
        "-0.96442254222128348176516493247934453432047492831209883369506049#200",
        Greater,
    );
    test("-1/3", "-100/3", 1, "-1.2e-38#1", Less);
    test("-1/3", "-100/3", 20, "-9.8307477e-39#20", Greater);
    test("-1/3", "-100/3", 53, "-9.8307524857992024e-39#53", Greater);
    test(
        "-1/3",
        "-100/3",
        200,
        "-9.8307524857992029827909107081282762501991978732549408475551471e-39#200",
        Greater,
    );
    test("1000/3", "1000/7", 1, "1.2e372#1", Greater);
    test("1000/3", "1000/7", 20, "1.1337960e372#20", Less);
    test("1000/3", "1000/7", 53, "1.1337962567670815e372#53", Greater);
    test(
        "1000/3",
        "1000/7",
        200,
        "1.1337962567670814468840540199376067202529942432987500563335948e372#200",
        Greater,
    );
    test("1000/3", "-1000/7", 1, "2.1e-345#1", Less);
    test("1000/3", "-1000/7", 20, "2.8804385e-345#20", Greater);
    test("1000/3", "-1000/7", 53, "2.8804365790216675e-345#53", Less);
    test(
        "1000/3",
        "-1000/7",
        200,
        "2.8804365790216675640284870897271862400321505502374861434491252e-345#200",
        Less,
    );
    test("100000000000000000000000000/3", "1/3", 1, "2.7e8#1", Less);
    test(
        "100000000000000000000000000/3",
        "1/3",
        20,
        "3.2182989e8#20",
        Greater,
    );
    test(
        "100000000000000000000000000/3",
        "1/3",
        53,
        "321829794.86854327#53",
        Greater,
    );
    test(
        "100000000000000000000000000/3",
        "1/3",
        200,
        "321829794.86854325261997759373892298964245231873698551580932080#200",
        Greater,
    );
    test(
        "100000000000000000000000000/3",
        "-7/3",
        1,
        "2.5e-60#1",
        Less,
    );
    test(
        "100000000000000000000000000/3",
        "-7/3",
        20,
        "2.7965112e-60#20",
        Greater,
    );
    test(
        "100000000000000000000000000/3",
        "-7/3",
        53,
        "2.7965092553584729e-60#53",
        Less,
    );
    test(
        "100000000000000000000000000/3",
        "-7/3",
        200,
        "2.7965092553584729801898965110295608517245971683152629669903082e-60#200",
        Greater,
    );
    test(
        "-100000000000000000000000000/3",
        "7/5",
        1,
        "2.7e36#1",
        Greater,
    );
    test(
        "-100000000000000000000000000/3",
        "7/5",
        20,
        "2.2474076e36#20",
        Less,
    );
    test(
        "-100000000000000000000000000/3",
        "7/5",
        53,
        "2.2474082191034537e36#53",
        Greater,
    );
    test(
        "-100000000000000000000000000/3",
        "7/5",
        200,
        "2247408219103453587377748987499793005.2751425229328808411490204#200",
        Less,
    );
    test(
        "-100000000000000000000000000/3",
        "-7/5",
        1,
        "-1.5e-36#1",
        Greater,
    );
    test(
        "-100000000000000000000000000/3",
        "-7/5",
        20,
        "-2.1598676e-36#20",
        Less,
    );
    test(
        "-100000000000000000000000000/3",
        "-7/5",
        53,
        "-2.1598666076722391e-36#53",
        Greater,
    );
    test(
        "-100000000000000000000000000/3",
        "-7/5",
        200,
        "-2.1598666076722390930228496859466532441533959396995177227380538e-36#200",
        Less,
    );
    test("1/100000000000000000000000000", "1/3", 1, "2.6e-26#1", Less);
    test(
        "1/100000000000000000000000000",
        "1/3",
        20,
        "2.6789371e-26#20",
        Less,
    );
    test(
        "1/100000000000000000000000000",
        "1/3",
        53,
        "2.6789385347077478e-26#53",
        Greater,
    );
    test(
        "1/100000000000000000000000000",
        "1/3",
        200,
        "2.6789385347077476336556928725326706665043277791944524881126077e-26#200",
        Less,
    );
    test("1/3", "1/100000000000000000000000000", 1, "1.0#1", Greater);
    test(
        "1/3",
        "1/100000000000000000000000000",
        20,
        "1.0000000#20",
        Greater,
    );
    test(
        "1/3",
        "1/100000000000000000000000000",
        53,
        "1.0000000000000000#53",
        Greater,
    );
    test(
        "1/3",
        "1/100000000000000000000000000",
        200,
        "0.99999999999999999999999996867966219979193677003581025238894754#200",
        Less,
    );
}

#[test]
fn test_generalized_pochhammer_special() {
    let test = |s, t, out: &str| {
        let z =
            generalized_pochhammer_all(Float::from_str(s).unwrap(), Float::from_str(t).unwrap());
        assert_eq!(ComparableFloatRef(&z).to_string(), out);
    };
    test("NaN", "NaN", "NaN");
    test("NaN", "Infinity", "NaN");
    test("NaN", "-Infinity", "NaN");
    test("NaN", "0.0", "NaN");
    test("NaN", "-0.0", "NaN");
    test("NaN", "1.0", "NaN");
    test("NaN", "3.0", "NaN");
    test("NaN", "-1.0", "NaN");
    test("NaN", "-2.0", "NaN");
    test("NaN", "0.5", "NaN");
    test("NaN", "-0.5", "NaN");
    test("NaN", "-1.5", "NaN");
    test("NaN", "2.5", "NaN");
    test("Infinity", "NaN", "NaN");
    test("Infinity", "Infinity", "NaN");
    test("Infinity", "-Infinity", "NaN");
    test("Infinity", "0.0", "NaN");
    test("Infinity", "-0.0", "NaN");
    test("Infinity", "1.0", "NaN");
    test("Infinity", "3.0", "NaN");
    test("Infinity", "-1.0", "NaN");
    test("Infinity", "-2.0", "NaN");
    test("Infinity", "0.5", "NaN");
    test("Infinity", "-0.5", "NaN");
    test("Infinity", "-1.5", "NaN");
    test("Infinity", "2.5", "NaN");
    test("-Infinity", "NaN", "NaN");
    test("-Infinity", "Infinity", "NaN");
    test("-Infinity", "-Infinity", "NaN");
    test("-Infinity", "0.0", "NaN");
    test("-Infinity", "-0.0", "NaN");
    test("-Infinity", "1.0", "NaN");
    test("-Infinity", "3.0", "NaN");
    test("-Infinity", "-1.0", "NaN");
    test("-Infinity", "-2.0", "NaN");
    test("-Infinity", "0.5", "NaN");
    test("-Infinity", "-0.5", "NaN");
    test("-Infinity", "-1.5", "NaN");
    test("-Infinity", "2.5", "NaN");
    test("0.0", "NaN", "NaN");
    test("0.0", "Infinity", "NaN");
    test("0.0", "-Infinity", "NaN");
    test("0.0", "0.0", "1.0#1");
    test("0.0", "-0.0", "1.0#1");
    test("0.0", "1.0", "0.0");
    test("0.0", "3.0", "0.0");
    test("0.0", "-1.0", "-1.0#1");
    test("0.0", "-2.0", "0.50#1");
    test("0.0", "0.5", "0.0");
    test("0.0", "-0.5", "-0.0");
    test("0.0", "-1.5", "0.0");
    test("0.0", "2.5", "0.0");
    test("-0.0", "NaN", "NaN");
    test("-0.0", "Infinity", "NaN");
    test("-0.0", "-Infinity", "NaN");
    test("-0.0", "0.0", "1.0#1");
    test("-0.0", "-0.0", "1.0#1");
    test("-0.0", "1.0", "-0.0");
    test("-0.0", "3.0", "-0.0");
    test("-0.0", "-1.0", "-1.0#1");
    test("-0.0", "-2.0", "0.50#1");
    test("-0.0", "0.5", "-0.0");
    test("-0.0", "-0.5", "0.0");
    test("-0.0", "-1.5", "-0.0");
    test("-0.0", "2.5", "-0.0");
    test("1.0", "NaN", "NaN");
    test("1.0", "Infinity", "NaN");
    test("1.0", "-Infinity", "NaN");
    test("1.0", "0.0", "1.0#1");
    test("1.0", "-0.0", "1.0#1");
    test("1.0", "1.0", "1.0#1");
    test("1.0", "3.0", "6.0#2");
    test("1.0", "-1.0", "NaN");
    test("1.0", "-2.0", "NaN");
    test("1.0", "0.5", "1.0#1");
    test("1.0", "-0.5", "2.0#1");
    test("1.0", "-1.5", "-4.0#2");
    test("1.0", "2.5", "3.5#3");
    test("3.0", "NaN", "NaN");
    test("3.0", "Infinity", "NaN");
    test("3.0", "-Infinity", "NaN");
    test("3.0", "0.0", "1.0#2");
    test("3.0", "-0.0", "1.0#2");
    test("3.0", "1.0", "3.0#2");
    test("3.0", "3.0", "64.0#2");
    test("3.0", "-1.0", "0.50#2");
    test("3.0", "-2.0", "0.50#2");
    test("3.0", "0.5", "1.5#2");
    test("3.0", "-0.5", "0.75#2");
    test("3.0", "-1.5", "0.50#2");
    test("3.0", "2.5", "28.0#3");
    test("-1.0", "NaN", "NaN");
    test("-1.0", "Infinity", "NaN");
    test("-1.0", "-Infinity", "NaN");
    test("-1.0", "0.0", "1.0#1");
    test("-1.0", "-0.0", "1.0#1");
    test("-1.0", "1.0", "-1.0#1");
    test("-1.0", "3.0", "0.0");
    test("-1.0", "-1.0", "-0.50#1");
    test("-1.0", "-2.0", "0.12#1");
    test("-1.0", "0.5", "0.0");
    test("-1.0", "-0.5", "0.0");
    test("-1.0", "-1.5", "0.0");
    test("-1.0", "2.5", "0.0");
    test("-2.0", "NaN", "NaN");
    test("-2.0", "Infinity", "NaN");
    test("-2.0", "-Infinity", "NaN");
    test("-2.0", "0.0", "1.0#1");
    test("-2.0", "-0.0", "1.0#1");
    test("-2.0", "1.0", "-2.0#1");
    test("-2.0", "3.0", "0.0");
    test("-2.0", "-1.0", "-0.25#1");
    test("-2.0", "-2.0", "0.062#1");
    test("-2.0", "0.5", "0.0");
    test("-2.0", "-0.5", "0.0");
    test("-2.0", "-1.5", "0.0");
    test("-2.0", "2.5", "0.0");
    test("0.5", "NaN", "NaN");
    test("0.5", "Infinity", "NaN");
    test("0.5", "-Infinity", "NaN");
    test("0.5", "0.0", "1.0#1");
    test("0.5", "-0.0", "1.0#1");
    test("0.5", "1.0", "0.50#1");
    test("0.5", "3.0", "2.0#2");
    test("0.5", "-1.0", "-2.0#1");
    test("0.5", "-2.0", "1.0#1");
    test("0.5", "0.5", "0.50#1");
    test("0.5", "-0.5", "NaN");
    test("0.5", "-1.5", "NaN");
    test("0.5", "2.5", "1.2#3");
    test("-0.5", "NaN", "NaN");
    test("-0.5", "Infinity", "NaN");
    test("-0.5", "-Infinity", "NaN");
    test("-0.5", "0.0", "1.0#1");
    test("-0.5", "-0.0", "1.0#1");
    test("-0.5", "1.0", "-0.50#1");
    test("-0.5", "3.0", "-0.38#2");
    test("-0.5", "-1.0", "-0.50#1");
    test("-0.5", "-2.0", "0.25#1");
    test("-0.5", "0.5", "NaN");
    test("-0.5", "-0.5", "NaN");
    test("-0.5", "-1.5", "NaN");
    test("-0.5", "2.5", "-0.31#3");
    test("-1.5", "NaN", "NaN");
    test("-1.5", "Infinity", "NaN");
    test("-1.5", "-Infinity", "NaN");
    test("-1.5", "0.0", "1.0#2");
    test("-1.5", "-0.0", "1.0#2");
    test("-1.5", "1.0", "-1.5#2");
    test("-1.5", "3.0", "0.38#2");
    test("-1.5", "-1.0", "-0.38#2");
    test("-1.5", "-2.0", "0.12#2");
    test("-1.5", "0.5", "NaN");
    test("-1.5", "-0.5", "NaN");
    test("-1.5", "-1.5", "NaN");
    test("-1.5", "2.5", "0.44#3");
    test("2.5", "NaN", "NaN");
    test("2.5", "Infinity", "NaN");
    test("2.5", "-Infinity", "NaN");
    test("2.5", "0.0", "1.0#3");
    test("2.5", "-0.0", "1.0#3");
    test("2.5", "1.0", "2.5#3");
    test("2.5", "3.0", "40.0#3");
    test("2.5", "-1.0", "0.62#3");
    test("2.5", "-2.0", "1.2#3");
    test("2.5", "0.5", "1.5#3");
    test("2.5", "-0.5", "0.75#3");
    test("2.5", "-1.5", "0.75#3");
    test("2.5", "2.5", "20.0#3");
}

#[test]
fn test_generalized_pochhammer_rational_special() {
    let test = |s, t, out: &str| {
        let z = generalized_pochhammer_rational_prec_all(
            Rational::from_str(s).unwrap(),
            Rational::from_str(t).unwrap(),
            2,
        )
        .0;
        assert_eq!(ComparableFloatRef(&z).to_string(), out);
    };
    test("0", "0", "1.0#2");
    test("0", "1", "0.0");
    test("0", "3", "0.0");
    test("0", "-1", "-1.0#2");
    test("0", "-2", "0.50#2");
    test("0", "1/2", "0.0");
    test("0", "-1/2", "0.0");
    test("0", "1/3", "0.0");
    test("0", "-1/3", "0.0");
    test("0", "-4/3", "0.0");
    test("1", "0", "1.0#2");
    test("1", "1", "1.0#2");
    test("1", "3", "6.0#2");
    test("1", "-1", "NaN");
    test("1", "-2", "NaN");
    test("1", "1/2", "1.0#2");
    test("1", "-1/2", "2.0#2");
    test("1", "1/3", "1.0#2");
    test("1", "-1/3", "1.5#2");
    test("1", "-4/3", "-4.0#2");
    test("3", "0", "1.0#2");
    test("3", "1", "3.0#2");
    test("3", "3", "64.0#2");
    test("3", "-1", "0.50#2");
    test("3", "-2", "0.50#2");
    test("3", "1/2", "1.5#2");
    test("3", "-1/2", "0.75#2");
    test("3", "1/3", "1.5#2");
    test("3", "-1/3", "0.75#2");
    test("3", "-4/3", "0.50#2");
    test("-1", "0", "1.0#2");
    test("-1", "1", "-1.0#2");
    test("-1", "3", "0.0");
    test("-1", "-1", "-0.50#2");
    test("-1", "-2", "0.19#2");
    test("-1", "1/2", "0.0");
    test("-1", "-1/2", "0.0");
    test("-1", "1/3", "0.0");
    test("-1", "-1/3", "0.0");
    test("-1", "-4/3", "0.0");
    test("-2", "0", "1.0#2");
    test("-2", "1", "-2.0#2");
    test("-2", "3", "0.0");
    test("-2", "-1", "-0.38#2");
    test("-2", "-2", "0.094#2");
    test("-2", "1/2", "0.0");
    test("-2", "-1/2", "0.0");
    test("-2", "1/3", "0.0");
    test("-2", "-1/3", "0.0");
    test("-2", "-4/3", "0.0");
    test("1/2", "0", "1.0#2");
    test("1/2", "1", "0.50#2");
    test("1/2", "3", "2.0#2");
    test("1/2", "-1", "-2.0#2");
    test("1/2", "-2", "1.5#2");
    test("1/2", "1/2", "0.50#2");
    test("1/2", "-1/2", "NaN");
    test("1/2", "1/3", "0.75#2");
    test("1/2", "-1/3", "3.0#2");
    test("1/2", "-4/3", "-4.0#2");
    test("-1/2", "0", "1.0#2");
    test("-1/2", "1", "-0.50#2");
    test("-1/2", "3", "-0.38#2");
    test("-1/2", "-1", "-0.75#2");
    test("-1/2", "-2", "0.25#2");
    test("-1/2", "1/2", "NaN");
    test("-1/2", "-1/2", "NaN");
    test("-1/2", "1/3", "2.0#2");
    test("-1/2", "-1/3", "2.0#2");
    test("-1/2", "-4/3", "-1.0#2");
    test("1/3", "0", "1.0#2");
    test("1/3", "1", "0.38#2");
    test("1/3", "3", "1.0#2");
    test("1/3", "-1", "-1.5#2");
    test("1/3", "-2", "1.0#2");
    test("1/3", "1/2", "0.38#2");
    test("1/3", "-1/2", "-3.0#2");
    test("1/3", "1/3", "0.50#2");
    test("1/3", "-1/3", "NaN");
    test("1/3", "-4/3", "NaN");
    test("-1/3", "0", "1.0#2");
    test("-1/3", "1", "-0.38#2");
    test("-1/3", "3", "-0.38#2");
    test("-1/3", "-1", "-0.75#2");
    test("-1/3", "-2", "0.38#2");
    test("-1/3", "1/2", "-1.5#2");
    test("-1/3", "-1/2", "1.5#2");
    test("-1/3", "1/3", "NaN");
    test("-1/3", "-1/3", "1.0#2");
    test("-1/3", "-4/3", "-0.50#2");
    test("-4/3", "0", "1.0#2");
    test("-4/3", "1", "-1.5#2");
    test("-4/3", "3", "0.25#2");
    test("-4/3", "-1", "-0.38#2");
    test("-4/3", "-2", "0.12#2");
    test("-4/3", "1/2", "-2.0#2");
    test("-4/3", "-1/2", "1.0#2");
    test("-4/3", "1/3", "NaN");
    test("-4/3", "-1/3", "0.75#2");
    test("-4/3", "-4/3", "-0.25#2");
}

// Arguments with very large or very small exponents, or results that are extremely close to a
// number with few bits
#[test]
fn test_generalized_pochhammer_extreme() {
    let test = |s, t, rm, out: &str, o_out: Ordering| {
        let x = Float::from_string_base(16, s).unwrap();
        let y = Float::from_string_base(16, t).unwrap();
        let (z, o) = generalized_pochhammer_prec_round_all(x, y, 20, rm);
        assert_eq!(ComparableFloatRef(&z).to_string_base(16), out);
        assert_eq!(o, o_out);
    };
    test("1.0E-200000000", "0.8", Floor, "1.c5bf8E-200000000", Less);
    test(
        "1.0E-200000000",
        "0.8",
        Ceiling,
        "1.c5bfaE-200000000",
        Greater,
    );
    test("1.0E-200000000", "0.8", Nearest, "1.c5bf8E-200000000", Less);
    test("-1.0E-200000000", "-0.8", Floor, "3.8b7f0E-200000000", Less);
    test(
        "-1.0E-200000000",
        "-0.8",
        Ceiling,
        "3.8b7f4E-200000000",
        Greater,
    );
    test(
        "-1.0E-200000000",
        "-0.8",
        Nearest,
        "3.8b7f0E-200000000",
        Less,
    );
    test("1.0E-200000000", "1.0E-200000000", Floor, "0.7ffff8", Less);
    test(
        "1.0E-200000000",
        "1.0E-200000000",
        Ceiling,
        "0.80000",
        Greater,
    );
    test(
        "1.0E-200000000",
        "1.0E-200000000",
        Nearest,
        "0.80000",
        Greater,
    );
    test("1.0E-200000000", "-3.0E-200000000", Floor, "-0.80001", Less);
    test(
        "1.0E-200000000",
        "-3.0E-200000000",
        Ceiling,
        "-0.80000",
        Greater,
    );
    test(
        "1.0E-200000000",
        "-3.0E-200000000",
        Nearest,
        "-0.80000",
        Greater,
    );
    test(
        "1.0E-200000000",
        "1.0E-100000000",
        Floor,
        "f.ffffE-100000001",
        Less,
    );
    test(
        "1.0E-200000000",
        "1.0E-100000000",
        Ceiling,
        "1.00000E-100000000",
        Greater,
    );
    test(
        "1.0E-200000000",
        "1.0E-100000000",
        Nearest,
        "1.00000E-100000000",
        Greater,
    );
    test("1.0E-200000000", "-1.0", Floor, "-1.00002", Less);
    test("1.0E-200000000", "-1.0", Ceiling, "-1.00000", Greater);
    test("1.0E-200000000", "-1.0", Nearest, "-1.00000", Greater);
    test("1.0E-200000000", "-2.0", Floor, "0.80000", Less);
    test("1.0E-200000000", "-2.0", Ceiling, "0.80001", Greater);
    test("1.0E-200000000", "-2.0", Nearest, "0.80000", Less);
    test("1.0E-200000000", "-3.0", Floor, "-0.2aaaac", Less);
    test("1.0E-200000000", "-3.0", Ceiling, "-0.2aaaa8", Greater);
    test("1.0E-200000000", "-3.0", Nearest, "-0.2aaaac", Less);
    test("3.0", "1.0E-200000000", Floor, "1.00000", Less);
    test("3.0", "1.0E-200000000", Ceiling, "1.00002", Greater);
    test("3.0", "1.0E-200000000", Nearest, "1.00000", Less);
    test("-0.8", "1.0E-200000000", Floor, "1.00000", Less);
    test("-0.8", "1.0E-200000000", Ceiling, "1.00002", Greater);
    test("-0.8", "1.0E-200000000", Nearest, "1.00000", Less);
    test("1.0", "1.0E-200000000", Floor, "0.fffff", Less);
    test("1.0", "1.0E-200000000", Ceiling, "1.00000", Greater);
    test("1.0", "1.0E-200000000", Nearest, "1.00000", Greater);
    test("1.0E+200000000", "0.8", Floor, "f.ffffE+99999999", Less);
    test(
        "1.0E+200000000",
        "0.8",
        Ceiling,
        "1.00000E+100000000",
        Greater,
    );
    test(
        "1.0E+200000000",
        "0.8",
        Nearest,
        "1.00000E+100000000",
        Greater,
    );
    test("1.0E+200000000", "1.8", Floor, "7.ffff8E+268435455", Less);
    test("1.0E+200000000", "1.8", Ceiling, "Infinity", Greater);
    test("1.0E+200000000", "1.8", Nearest, "Infinity", Greater);
    test("1.0E+200000000", "-0.8", Floor, "1.00000E-100000000", Less);
    test(
        "1.0E+200000000",
        "-0.8",
        Ceiling,
        "1.00002E-100000000",
        Greater,
    );
    test(
        "1.0E+200000000",
        "-0.8",
        Nearest,
        "1.00000E-100000000",
        Less,
    );
    test("4.0E+200000000", "0.4", Floor, "1.6a09eE+50000000", Less);
    test(
        "4.0E+200000000",
        "0.4",
        Ceiling,
        "1.6a0a0E+50000000",
        Greater,
    );
    test("4.0E+200000000", "0.4", Nearest, "1.6a09eE+50000000", Less);
    test("3.0E+200000000", "0.8", Floor, "1.bb67aE+100000000", Less);
    test(
        "3.0E+200000000",
        "0.8",
        Ceiling,
        "1.bb67cE+100000000",
        Greater,
    );
    test("3.0E+200000000", "0.8", Nearest, "1.bb67aE+100000000", Less);
    test("1.0E+200000000", "-1.0", Floor, "1.00000E-200000000", Less);
    test(
        "1.0E+200000000",
        "-1.0",
        Ceiling,
        "1.00002E-200000000",
        Greater,
    );
    test(
        "1.0E+200000000",
        "-1.0",
        Nearest,
        "1.00000E-200000000",
        Less,
    );
    test("1.0E+200000000", "-2.0", Floor, "0.0", Less);
    test(
        "1.0E+200000000",
        "-2.0",
        Ceiling,
        "1.00000E-268435456",
        Greater,
    );
    test("1.0E+200000000", "-2.0", Nearest, "0.0", Less);
    test("-1.0E+100000000", "-2.0", Floor, "f.ffffE-200000001", Less);
    test(
        "-1.0E+100000000",
        "-2.0",
        Ceiling,
        "1.00000E-200000000",
        Greater,
    );
    test(
        "-1.0E+100000000",
        "-2.0",
        Nearest,
        "1.00000E-200000000",
        Greater,
    );
    test("-1.0E+10000000", "-3.0", Floor, "-1.00000E-30000000", Less);
    test(
        "-1.0E+10000000",
        "-3.0",
        Ceiling,
        "-f.ffffE-30000001",
        Greater,
    );
    test(
        "-1.0E+10000000",
        "-3.0",
        Nearest,
        "-1.00000E-30000000",
        Less,
    );
    test(
        "-1.0E+200000000",
        "-3.0",
        Floor,
        "-1.00000E-268435456",
        Less,
    );
    test("-1.0E+200000000", "-3.0", Ceiling, "-0.0", Greater);
    test("-1.0E+200000000", "-3.0", Nearest, "-0.0", Greater);
    test("-1.0E+200000000", "0.8", Floor, "0.0", Equal);
    test("-1.0E+200000000", "0.8", Ceiling, "0.0", Equal);
    test("-1.0E+200000000", "0.8", Nearest, "0.0", Equal);
    test("0.8", "1.0E+200000000", Floor, "7.ffff8E+268435455", Less);
    test("0.8", "1.0E+200000000", Ceiling, "Infinity", Greater);
    test("0.8", "1.0E+200000000", Nearest, "Infinity", Greater);
    test("0.8", "-1.0E+200000000", Floor, "0.0", Less);
    test(
        "0.8",
        "-1.0E+200000000",
        Ceiling,
        "1.00000E-268435456",
        Greater,
    );
    test("0.8", "-1.0E+200000000", Nearest, "0.0", Less);
    test("0.0", "-1.0E+200000000", Floor, "0.0", Less);
    test(
        "0.0",
        "-1.0E+200000000",
        Ceiling,
        "1.00000E-268435456",
        Greater,
    );
    test("0.0", "-1.0E+200000000", Nearest, "0.0", Less);
    test("-5.0", "-1.0E+200000000", Floor, "0.0", Less);
    test(
        "-5.0",
        "-1.0E+200000000",
        Ceiling,
        "1.00000E-268435456",
        Greater,
    );
    test("-5.0", "-1.0E+200000000", Nearest, "0.0", Less);
    test("-5.0", "-1.8E+2", Floor, "c.c9c8E-697", Less);
    test("-5.0", "-1.8E+2", Ceiling, "c.c9c9E-697", Greater);
    test("-5.0", "-1.8E+2", Nearest, "c.c9c8E-697", Less);
    test("5.0", "-1.0E+200000000", Floor, "NaN", Equal);
    test("5.0", "-1.0E+200000000", Ceiling, "NaN", Equal);
    test("5.0", "-1.0E+200000000", Nearest, "NaN", Equal);
    test("-5.0", "1.0E+200000000", Floor, "0.0", Equal);
    test("-5.0", "1.0E+200000000", Ceiling, "0.0", Equal);
    test("-5.0", "1.0E+200000000", Nearest, "0.0", Equal);
    test(
        "-1.0E+200000000",
        "1.0E+200000000",
        Floor,
        "7.ffff8E+268435455",
        Less,
    );
    test(
        "-1.0E+200000000",
        "1.0E+200000000",
        Ceiling,
        "Infinity",
        Greater,
    );
    test(
        "-1.0E+200000000",
        "1.0E+200000000",
        Nearest,
        "Infinity",
        Greater,
    );
    test(
        "-1.0E+200000000",
        "1.0E+100000000",
        Floor,
        "7.ffff8E+268435455",
        Less,
    );
    test(
        "-1.0E+200000000",
        "1.0E+100000000",
        Ceiling,
        "Infinity",
        Greater,
    );
    test(
        "-1.0E+200000000",
        "1.0E+100000000",
        Nearest,
        "Infinity",
        Greater,
    );
    test(
        "1.0E+200000000",
        "1.0E+200000000",
        Floor,
        "7.ffff8E+268435455",
        Less,
    );
    test(
        "1.0E+200000000",
        "1.0E+200000000",
        Ceiling,
        "Infinity",
        Greater,
    );
    test(
        "1.0E+200000000",
        "1.0E+200000000",
        Nearest,
        "Infinity",
        Greater,
    );
    test("1.0E+200000000", "-1.0E+100000000", Floor, "0.0", Less);
    test(
        "1.0E+200000000",
        "-1.0E+100000000",
        Ceiling,
        "1.00000E-268435456",
        Greater,
    );
    test("1.0E+200000000", "-1.0E+100000000", Nearest, "0.0", Less);
    test("-2.8", "1.0E+30", Floor, "-Infinity", Less);
    test("-2.8", "1.0E+30", Ceiling, "-7.ffff8E+268435455", Greater);
    test("-2.8", "1.0E+30", Nearest, "-Infinity", Less);
    test("-3.8", "1.0E+30", Floor, "7.ffff8E+268435455", Less);
    test("-3.8", "1.0E+30", Ceiling, "Infinity", Greater);
    test("-3.8", "1.0E+30", Nearest, "Infinity", Greater);
    test("-2.8", "-1.0E+30", Floor, "0.0", Less);
    test("-2.8", "-1.0E+30", Ceiling, "1.00000E-268435456", Greater);
    test("-2.8", "-1.0E+30", Nearest, "0.0", Less);
    test("-3.8", "-1.0E+30", Floor, "0.0", Less);
    test("-3.8", "-1.0E+30", Ceiling, "1.00000E-268435456", Greater);
    test("-3.8", "-1.0E+30", Nearest, "0.0", Less);
    test("3.8", "-1.0E+30", Floor, "-1.00000E-268435456", Less);
    test("3.8", "-1.0E+30", Ceiling, "-0.0", Greater);
    test("3.8", "-1.0E+30", Nearest, "-0.0", Greater);
    test("2.8", "-1.0E+30", Floor, "0.0", Less);
    test("2.8", "-1.0E+30", Ceiling, "1.00000E-268435456", Greater);
    test("2.8", "-1.0E+30", Nearest, "0.0", Less);
    test("0.4", "100000000000.8", Floor, "7.ffff8E+268435455", Less);
    test("0.4", "100000000000.8", Ceiling, "Infinity", Greater);
    test("0.4", "100000000000.8", Nearest, "Infinity", Greater);
    test("0.4", "-100000000000.8", Floor, "-1.00000E-268435456", Less);
    test("0.4", "-100000000000.8", Ceiling, "-0.0", Greater);
    test("0.4", "-100000000000.8", Nearest, "-0.0", Greater);
    test(
        "-100000000000.4",
        "100000000000.8",
        Floor,
        "-Infinity",
        Less,
    );
    test(
        "-100000000000.4",
        "100000000000.8",
        Ceiling,
        "-7.ffff8E+268435455",
        Greater,
    );
    test(
        "-100000000000.4",
        "100000000000.8",
        Nearest,
        "-Infinity",
        Less,
    );
    test(
        "-100000000000.4",
        "100000000000.2",
        Floor,
        "7.ffff8E+268435455",
        Less,
    );
    test(
        "-100000000000.4",
        "100000000000.2",
        Ceiling,
        "Infinity",
        Greater,
    );
    test(
        "-100000000000.4",
        "100000000000.2",
        Nearest,
        "Infinity",
        Greater,
    );
    test(
        "100000000000.4",
        "-200000000000.8",
        Floor,
        "-1.00000E-268435456",
        Less,
    );
    test(
        "100000000000.4",
        "-200000000000.8",
        Ceiling,
        "-0.0",
        Greater,
    );
    test(
        "100000000000.4",
        "-200000000000.8",
        Nearest,
        "-0.0",
        Greater,
    );
    test("0.4", "1000000.8", Floor, "8.d798E+94612195", Less);
    test("0.4", "1000000.8", Ceiling, "8.d799E+94612195", Greater);
    test("0.4", "1000000.8", Nearest, "8.d799E+94612195", Greater);
    test("0.4", "-1000000.8", Floor, "-9.c918E-94612200", Less);
    test("0.4", "-1000000.8", Ceiling, "-9.c917E-94612200", Greater);
    test("0.4", "-1000000.8", Nearest, "-9.c917E-94612200", Greater);
    test("0.4", "10000000.8", Floor, "7.ffff8E+268435455", Less);
    test("0.4", "10000000.8", Ceiling, "Infinity", Greater);
    test("0.4", "10000000.8", Nearest, "Infinity", Greater);
    test("-10000000.4", "-10000000.8", Floor, "0.0", Less);
    test(
        "-10000000.4",
        "-10000000.8",
        Ceiling,
        "1.00000E-268435456",
        Greater,
    );
    test("-10000000.4", "-10000000.8", Nearest, "0.0", Less);
    test("0.4", "8000000000.8", Floor, "7.ffff8E+268435455", Less);
    test("0.4", "8000000000.8", Ceiling, "Infinity", Greater);
    test("0.4", "8000000000.8", Nearest, "Infinity", Greater);
    test(
        "1.0E-200000000",
        "8000000.8",
        Floor,
        "7.ffff8E+268435455",
        Less,
    );
    test("1.0E-200000000", "8000000.8", Ceiling, "Infinity", Greater);
    test("1.0E-200000000", "8000000.8", Nearest, "Infinity", Greater);
    test(
        "1.0E-200000000",
        "-8000000.8",
        Floor,
        "-1.00000E-268435456",
        Less,
    );
    test("1.0E-200000000", "-8000000.8", Ceiling, "-0.0", Greater);
    test("1.0E-200000000", "-8000000.8", Nearest, "-0.0", Greater);
}

#[test]
#[should_panic]
fn generalized_pochhammer_prec_round_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.generalized_pochhammer_prec_round(y, 0, Floor);
}

#[test]
#[should_panic]
fn generalized_pochhammer_prec_round_val_ref_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.generalized_pochhammer_prec_round_val_ref(&y, 0, Floor);
}

#[test]
#[should_panic]
fn generalized_pochhammer_prec_round_ref_val_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.generalized_pochhammer_prec_round_ref_val(y, 0, Floor);
}

#[test]
#[should_panic]
fn generalized_pochhammer_prec_round_ref_ref_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.generalized_pochhammer_prec_round_ref_ref(&y, 0, Floor);
}

#[test]
#[should_panic]
fn generalized_pochhammer_prec_round_assign_fail_1() {
    let mut x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.generalized_pochhammer_prec_round_assign(y, 0, Floor);
}

#[test]
#[should_panic]
fn generalized_pochhammer_prec_round_assign_ref_fail_1() {
    let mut x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.generalized_pochhammer_prec_round_assign_ref(&y, 0, Floor);
}

#[test]
#[should_panic]
fn generalized_pochhammer_prec_round_fail_2() {
    let x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.generalized_pochhammer_prec_round(y, 10, Exact);
}

#[test]
#[should_panic]
fn generalized_pochhammer_prec_round_val_ref_fail_2() {
    let x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.generalized_pochhammer_prec_round_val_ref(&y, 10, Exact);
}

#[test]
#[should_panic]
fn generalized_pochhammer_prec_round_ref_val_fail_2() {
    let x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.generalized_pochhammer_prec_round_ref_val(y, 10, Exact);
}

#[test]
#[should_panic]
fn generalized_pochhammer_prec_round_ref_ref_fail_2() {
    let x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.generalized_pochhammer_prec_round_ref_ref(&y, 10, Exact);
}

#[test]
#[should_panic]
fn generalized_pochhammer_prec_round_assign_fail_2() {
    let mut x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.generalized_pochhammer_prec_round_assign(y, 10, Exact);
}

#[test]
#[should_panic]
fn generalized_pochhammer_prec_round_assign_ref_fail_2() {
    let mut x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.generalized_pochhammer_prec_round_assign_ref(&y, 10, Exact);
}

#[test]
#[should_panic]
fn generalized_pochhammer_prec_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.generalized_pochhammer_prec(y, 0);
}

#[test]
#[should_panic]
fn generalized_pochhammer_prec_val_ref_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.generalized_pochhammer_prec_val_ref(&y, 0);
}

#[test]
#[should_panic]
fn generalized_pochhammer_prec_ref_val_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.generalized_pochhammer_prec_ref_val(y, 0);
}

#[test]
#[should_panic]
fn generalized_pochhammer_prec_ref_ref_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.generalized_pochhammer_prec_ref_ref(&y, 0);
}

#[test]
#[should_panic]
fn generalized_pochhammer_prec_assign_fail_1() {
    let mut x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.generalized_pochhammer_prec_assign(y, 0);
}

#[test]
#[should_panic]
fn generalized_pochhammer_prec_assign_ref_fail_1() {
    let mut x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.generalized_pochhammer_prec_assign_ref(&y, 0);
}

#[test]
#[should_panic]
fn generalized_pochhammer_round_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.generalized_pochhammer_round(y, Exact);
}

#[test]
#[should_panic]
fn generalized_pochhammer_round_val_ref_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.generalized_pochhammer_round_val_ref(&y, Exact);
}

#[test]
#[should_panic]
fn generalized_pochhammer_round_ref_val_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.generalized_pochhammer_round_ref_val(y, Exact);
}

#[test]
#[should_panic]
fn generalized_pochhammer_round_ref_ref_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.generalized_pochhammer_round_ref_ref(&y, Exact);
}

#[test]
#[should_panic]
fn generalized_pochhammer_round_assign_fail_1() {
    let mut x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.generalized_pochhammer_round_assign(y, Exact);
}

#[test]
#[should_panic]
fn generalized_pochhammer_round_assign_ref_fail_1() {
    let mut x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.generalized_pochhammer_round_assign_ref(&y, Exact);
}

#[test]
#[should_panic]
fn generalized_pochhammer_rational_prec_round_fail_1() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    Float::generalized_pochhammer_rational_prec_round(x, y, 0, Floor);
}

#[test]
#[should_panic]
fn generalized_pochhammer_rational_prec_round_val_ref_fail_1() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    Float::generalized_pochhammer_rational_prec_round_val_ref(x, &y, 0, Floor);
}

#[test]
#[should_panic]
fn generalized_pochhammer_rational_prec_round_ref_val_fail_1() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    Float::generalized_pochhammer_rational_prec_round_ref_val(&x, y, 0, Floor);
}

#[test]
#[should_panic]
fn generalized_pochhammer_rational_prec_round_ref_ref_fail_1() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    Float::generalized_pochhammer_rational_prec_round_ref_ref(&x, &y, 0, Floor);
}

#[test]
#[should_panic]
fn generalized_pochhammer_rational_prec_round_fail_2() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    Float::generalized_pochhammer_rational_prec_round(x, y, 10, Exact);
}

#[test]
#[should_panic]
fn generalized_pochhammer_rational_prec_round_val_ref_fail_2() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    Float::generalized_pochhammer_rational_prec_round_val_ref(x, &y, 10, Exact);
}

#[test]
#[should_panic]
fn generalized_pochhammer_rational_prec_round_ref_val_fail_2() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    Float::generalized_pochhammer_rational_prec_round_ref_val(&x, y, 10, Exact);
}

#[test]
#[should_panic]
fn generalized_pochhammer_rational_prec_round_ref_ref_fail_2() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    Float::generalized_pochhammer_rational_prec_round_ref_ref(&x, &y, 10, Exact);
}

#[test]
#[should_panic]
fn generalized_pochhammer_rational_prec_fail_1() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    Float::generalized_pochhammer_rational_prec(x, y, 0);
}

#[test]
#[should_panic]
fn generalized_pochhammer_rational_prec_val_ref_fail_1() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    Float::generalized_pochhammer_rational_prec_val_ref(x, &y, 0);
}

#[test]
#[should_panic]
fn generalized_pochhammer_rational_prec_ref_val_fail_1() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    Float::generalized_pochhammer_rational_prec_ref_val(&x, y, 0);
}

#[test]
#[should_panic]
fn generalized_pochhammer_rational_prec_ref_ref_fail_1() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    Float::generalized_pochhammer_rational_prec_ref_ref(&x, &y, 0);
}

// The gamma function has a pole at x.
fn is_pole(x: &Rational) -> bool {
    *x <= 0u32 && x.is_integer()
}

// Compares a result with the quotient of the gamma functions, or with the exact product or its
// reciprocal if y is an integer, if the arguments aren't extreme.
fn check_with_gamma(
    x: &Rational,
    y: &Rational,
    prec: u64,
    rm: RoundingMode,
    z: &Float,
    o: Ordering,
) {
    let is_moderate = |x: &Rational| {
        (-100..=12).contains(&x.floor_log_base_2_abs()) && x.significant_bits() < 500
    };
    if *x == 0u32 || *y == 0u32 || !is_moderate(x) || !is_moderate(y) {
        return;
    }
    let s = x + y;
    if y.is_integer() {
        if (&s - Rational::ONE).gt_abs(&5000u32) || y.gt_abs(&300u32) {
            return;
        }
        // The factors are the numbers from min(x, s) to max(x, s) - 1.
        let (mut factor, end) = if *y > 0u32 {
            (x.clone(), s)
        } else {
            (s, x.clone())
        };
        let mut product = Rational::ONE;
        while factor < end {
            product *= &factor;
            factor += Rational::ONE;
        }
        if *y < 0u32 {
            if product == 0u32 {
                assert!(z.is_nan());
                return;
            }
            product.reciprocal_assign();
        }
        let (z_alt, o_alt) = Float::from_rational_prec_round(product, prec, rm);
        assert_eq!(z_alt, *z);
        assert_eq!(o_alt, o);
    } else if is_pole(x) {
        assert_eq!(*z, 0u32);
    } else if is_pole(&s) {
        assert!(z.is_nan());
    } else {
        // The relative error of the quotient is less than 2^(4 - wprec).
        let wprec = prec + 100;
        let gamma = |x| BigExponentFloat::gamma_rational_prec_ref(x, wprec).0;
        let q = gamma(&s).div_prec(gamma(x), wprec).0;
        let error = (&q).abs() >> (wprec - 4);
        let lo = q.sub_prec_ref_ref(&error, wprec + 10).0;
        let hi = q.add_prec(error, wprec + 10).0;
        let z = BigExponentFloat::from(z);
        assert!(lo.round_to_prec_round(prec, rm).0 <= z);
        assert!(hi.round_to_prec_round(prec, rm).0 >= z);
    }
}

#[allow(clippy::needless_pass_by_value)]
fn generalized_pochhammer_prec_round_helper(x: Float, y: Float, prec: u64, rm: RoundingMode) {
    let (z, o) = generalized_pochhammer_prec_round_all(x.clone(), y.clone(), prec, rm);
    if z.is_normal() {
        assert_eq!(z.get_prec(), Some(prec));
    }
    if x > 0u32 && y > 0u32 && !z.is_nan() {
        assert!(z >= 0u32);
    }
    let is_moderate = |x: &Float| x.get_exponent().is_some_and(|e| (-100..=12).contains(&e));
    if is_moderate(&x) && is_moderate(&y) {
        let [x, y] = [&x, &y].map(Rational::exact_from);
        check_with_gamma(&x, &y, prec, rm, &z, o);
    }

    // - the result agrees with that of `BigExponentFloat`
    if z.is_normal() && z.get_exponent().unwrap().unsigned_abs() < 1000000000 {
        let (z_alt, o_alt) = BigExponentFloat::from(&x).generalized_pochhammer_prec_round(
            BigExponentFloat::from(&y),
            prec,
            rm,
        );
        assert_eq!(z_alt, BigExponentFloat::from(&z));
        assert_eq!(o_alt, o);
    }
}

#[test]
fn generalized_pochhammer_rational_prec_round_properties() {
    rational_rational_generalized_pochhammer_prec_and_rm_gen().test_properties(
        |(x, y, prec, rm)| {
            let (z, o) =
                generalized_pochhammer_rational_prec_round_all(x.clone(), y.clone(), prec, rm);
            check_with_gamma(&x, &y, prec, rm, &z, o);

            // - the result agrees with that of the function of `Float`s, if there are equal
            //   `Float`s
            if let Ok(x) = Float::try_from(&x)
                && let Ok(y) = Float::try_from(&y)
            {
                let (z_alt, o_alt) = x.generalized_pochhammer_prec_round_ref_val(y, prec, rm);
                if x == 0u32 {
                    // The sign of the result depends on that of the `Float` 0.0.
                    assert_eq!(z_alt, z);
                } else {
                    assert_eq!(ComparableFloatRef(&z_alt), ComparableFloatRef(&z));
                }
                assert_eq!(o_alt, o);
            }
        },
    );
}

#[test]
fn generalized_pochhammer_prec_round_properties() {
    float_float_generalized_pochhammer_prec_and_rm_gen().test_properties(|(x, y, prec, rm)| {
        generalized_pochhammer_prec_round_helper(x, y, prec, rm);
    });
    float_float_generalized_pochhammer_prec_and_rm_gen_var_1().test_properties(
        |(x, y, prec, rm)| generalized_pochhammer_prec_round_helper(x, y, prec, rm),
    );
}

#[test]
fn generalized_pochhammer_prec_properties() {
    float_float_unsigned_triple_gen_var_1().test_properties(|(x, y, prec)| {
        let (z, o) = generalized_pochhammer_prec_all(x.clone(), y.clone(), prec);
        let (z_alt, o_alt) = x.generalized_pochhammer_prec_round(y, prec, Nearest);
        assert_eq!(ComparableFloatRef(&z_alt), ComparableFloatRef(&z));
        assert_eq!(o_alt, o);
    });
}

#[test]
fn generalized_pochhammer_round_properties() {
    for g in [
        float_float_generalized_pochhammer_rm_gen(),
        float_float_generalized_pochhammer_rm_gen_var_1(),
    ] {
        g.test_properties(|(x, y, rm)| {
            let (z, o) = generalized_pochhammer_round_all(x.clone(), y.clone(), rm);
            let prec = max(x.significant_bits(), y.significant_bits());
            let (z_alt, o_alt) = x.generalized_pochhammer_prec_round(y, prec, rm);
            assert_eq!(ComparableFloatRef(&z_alt), ComparableFloatRef(&z));
            assert_eq!(o_alt, o);
        });
    }
}

#[test]
fn generalized_pochhammer_properties() {
    float_pair_gen().test_properties(|(x, y)| {
        let z = generalized_pochhammer_all(x.clone(), y.clone());
        assert_eq!(
            ComparableFloatRef(&x.generalized_pochhammer_round(y, Nearest).0),
            ComparableFloatRef(&z)
        );
    });
}

#[test]
fn generalized_pochhammer_rational_prec_properties() {
    rational_rational_unsigned_triple_gen_var_2().test_properties(|(x, y, prec)| {
        let (z, o) = generalized_pochhammer_rational_prec_all(x.clone(), y.clone(), prec);
        let (z_alt, o_alt) = Float::generalized_pochhammer_rational_prec_round(x, y, prec, Nearest);
        assert_eq!(ComparableFloatRef(&z_alt), ComparableFloatRef(&z));
        assert_eq!(o_alt, o);
    });
}

#[allow(clippy::type_repetition_in_bounds)]
#[test]
fn test_primitive_float_generalized_pochhammer() {
    fn test<T: PrimitiveFloat>(x: T, y: T, out: T)
    where
        Float: From<T> + PartialOrd<T>,
        for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
    {
        assert_eq!(
            NiceFloat(primitive_float_generalized_pochhammer(x, y)),
            NiceFloat(out)
        );
    }
    test::<f32>(0.5, 0.5, 0.5641896);
    test::<f32>(0.1, 0.2, 0.31445488);
    test::<f32>(-0.3, 5.5, -7.5292854);
    test::<f32>(0.5, -1.0, -2.0);
    test::<f32>(3.0, -2.0, 0.5);
    test::<f32>(3.0, -3.0, f32::NAN);
    test::<f32>(-2.0, 0.5, 0.0);
    test::<f32>(-2.5, 0.5, f32::NAN);
    test::<f32>(30.0, 35.5, f32::INFINITY);
    test::<f32>(100.5, 1000.0, f32::INFINITY);
    test::<f32>(100.5, -1000.25, 0.0);
    test::<f32>(-0.0, 0.5, -0.0);
    test::<f32>(-0.0, -0.5, 0.0);
    test::<f32>(1.0e30, 0.5, 1.0e15);
    test::<f32>(0.5, 170.5, f32::INFINITY);
    test::<f64>(0.5, 0.5, 0.5641895835477563);
    test::<f64>(0.1, 0.2, 0.3144548869294776);
    test::<f64>(-0.3, 5.5, -7.529285207869518);
    test::<f64>(0.5, -1.0, -2.0);
    test::<f64>(3.0, -2.0, 0.5);
    test::<f64>(3.0, -3.0, f64::NAN);
    test::<f64>(-2.0, 0.5, 0.0);
    test::<f64>(-2.5, 0.5, f64::NAN);
    test::<f64>(30.0, 35.5, 1.1547808732135075e59);
    test::<f64>(100.5, 1000.0, f64::INFINITY);
    test::<f64>(100.5, -1000.25, 0.0);
    test::<f64>(-0.0, 0.5, -0.0);
    test::<f64>(-0.0, -0.5, 0.0);
    test::<f64>(1.0e30, 0.5, 1000000000000000.0);
    test::<f64>(0.5, 170.5, 4.0945582936336037e306);
}

#[allow(clippy::type_repetition_in_bounds)]
#[test]
fn test_primitive_float_generalized_pochhammer_rational() {
    fn test<T: PrimitiveFloat>(s: &str, t: &str, out: T)
    where
        Float: PartialOrd<T>,
        for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
    {
        let x = Rational::from_str(s).unwrap();
        let y = Rational::from_str(t).unwrap();
        assert_eq!(
            NiceFloat(primitive_float_generalized_pochhammer_rational::<T>(&x, &y)),
            NiceFloat(out)
        );
    }
    test::<f32>("1/3", "2/7", 0.54016346);
    test::<f64>("1/3", "2/7", 0.5401634455820573);
    test::<f32>("-10/3", "-2/7", 0.6267095);
    test::<f64>("-10/3", "-2/7", 0.6267095289007913);
    test::<f32>("1000/3", "1000/3", f32::INFINITY);
    test::<f64>("1000/3", "1000/3", f64::INFINITY);
    test::<f32>("1/3", "-4", 0.092045456);
    test::<f64>("1/3", "-4", 0.09204545454545454);
    test::<f32>("4", "-4", f32::NAN);
    test::<f64>("4", "-4", f64::NAN);
    test::<f32>("-4", "-1/3", 0.0);
    test::<f64>("-4", "-1/3", 0.0);
    test::<f32>("1/3", "2000/3", f32::INFINITY);
    test::<f64>("1/3", "2000/3", f64::INFINITY);
    test::<f32>("1/3", "-2000/3", -0.0);
    test::<f64>("1/3", "-2000/3", -0.0);
}

#[allow(clippy::type_repetition_in_bounds)]
fn primitive_float_generalized_pochhammer_properties_helper<T: PrimitiveFloat>()
where
    Float: From<T> + PartialOrd<T>,
    for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
{
    primitive_float_pair_gen::<T>().test_properties(|(x, y)| {
        let z = primitive_float_generalized_pochhammer(x, y);
        if z.is_normal() {
            let z_alt = Float::from(x)
                .generalized_pochhammer_prec(Float::from(y), T::MANTISSA_WIDTH + 1)
                .0;
            assert_eq!(NiceFloat(T::exact_from(&z_alt)), NiceFloat(z));
        }
    });
    rational_pair_gen().test_properties(|(x, y)| {
        let z = primitive_float_generalized_pochhammer_rational::<T>(&x, &y);
        if z.is_normal() {
            let z_alt = Float::generalized_pochhammer_rational_prec(x, y, T::MANTISSA_WIDTH + 1).0;
            assert_eq!(NiceFloat(T::exact_from(&z_alt)), NiceFloat(z));
        }
    });
}

#[test]
fn primitive_float_generalized_pochhammer_properties() {
    primitive_float_generalized_pochhammer_properties_helper::<f32>();
    primitive_float_generalized_pochhammer_properties_helper::<f64>();
}
