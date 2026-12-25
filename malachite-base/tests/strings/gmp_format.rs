// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::gmp_format;
use malachite_base::strings::gmp_format::{GmpFormatArg, gmp_format, parse_gmp_conversion_spec};
use malachite_base::test_util::generators::{
    signed_string_pair_gen_var_1, unsigned_string_pair_gen_var_4,
};

#[test]
fn test_parse_gmp_conversion_spec() {
    // the pieces land in their fields
    let (spec, rest) = parse_gmp_conversion_spec(b"#-'8.3Zd tail", &mut || None).unwrap();
    assert!(spec.alt);
    assert!(spec.left);
    assert!(spec.group);
    assert_eq!(spec.width, 8);
    assert_eq!(spec.prec, Some(3));
    assert_eq!(spec.type_chr, b'Z');
    assert_eq!(spec.conv, b'd');
    assert_eq!(rest, b" tail");

    // the later of the + and space flags wins in `sign`, but both are recorded
    let spec = parse_gmp_conversion_spec(b"+ d", &mut || None).unwrap().0;
    assert_eq!(spec.sign, b' ');
    assert!(spec.plus);
    assert!(spec.space);

    // a `.` with no digits is Some(-1); no `.` is None
    let spec = parse_gmp_conversion_spec(b".d", &mut || None).unwrap().0;
    assert_eq!(spec.prec, Some(-1));
    let spec = parse_gmp_conversion_spec(b"d", &mut || None).unwrap().0;
    assert_eq!(spec.prec, None);

    // doubled and later-overwritten type characters
    let spec = parse_gmp_conversion_spec(b"lld", &mut || None).unwrap().0;
    assert_eq!(spec.type_chr, b'l');
    assert!(spec.type_doubled);
    let spec = parse_gmp_conversion_spec(b"hZd", &mut || None).unwrap().0;
    assert_eq!(spec.type_chr, b'Z');
    assert!(!spec.type_doubled);

    // MPFR's rounding character comes directly after the R; a Z there is a rounding character, not
    // the mpz type
    let spec = parse_gmp_conversion_spec(b"RZf", &mut || None).unwrap().0;
    assert_eq!(spec.type_chr, b'R');
    assert_eq!(spec.rnd_chr, b'Z');
    assert_eq!(spec.conv, b'f');
    // an F after an R is the conversion; elsewhere it is the mpf type
    let spec = parse_gmp_conversion_spec(b"RF", &mut || None).unwrap().0;
    assert_eq!(spec.conv, b'F');
    let spec = parse_gmp_conversion_spec(b"Fe", &mut || None).unwrap().0;
    assert_eq!(spec.type_chr, b'F');
    assert_eq!(spec.conv, b'e');

    // a `*` consumes from the supplier; a negative width means left justification
    let mut it = [-8i64, 3].into_iter();
    let spec = parse_gmp_conversion_spec(b"*.*d", &mut || it.next())
        .unwrap()
        .0;
    assert!(spec.left);
    assert_eq!(spec.width, 8);
    assert_eq!(spec.prec, Some(3));
    // a negative `*` precision is treated as 0
    let mut it = [-3i64].into_iter();
    let spec = parse_gmp_conversion_spec(b".*d", &mut || it.next())
        .unwrap()
        .0;
    assert_eq!(spec.prec, Some(0));

    // failures: no supplier for `*`, width/precision beyond a C int, a `*` rounding character,
    // truncated or invalid input
    assert!(parse_gmp_conversion_spec(b"*d", &mut || None).is_none());
    assert!(parse_gmp_conversion_spec(b"2147483648d", &mut || None).is_none());
    assert!(parse_gmp_conversion_spec(b".2147483648d", &mut || None).is_none());
    assert!(parse_gmp_conversion_spec(b"R*f", &mut || None).is_none());
    assert!(parse_gmp_conversion_spec(b"", &mut || None).is_none());
    assert!(parse_gmp_conversion_spec(b"8", &mut || None).is_none());
    assert!(parse_gmp_conversion_spec(b"\xff", &mut || None).is_none());
}

#[test]
fn test_gmp_format_primitive_ints() {
    fn test(fmt: &str, arg: &dyn GmpFormatArg, out: Option<&str>) {
        assert_eq!(gmp_format(fmt, &[arg]).as_deref(), out, "{fmt}");
    }
    // the conversion characters
    test("%d", &255u32, Some("255"));
    test("%i", &255u32, Some("255"));
    test("%u", &255u32, Some("255"));
    test("%o", &255u32, Some("377"));
    test("%x", &255u32, Some("ff"));
    test("%X", &255u32, Some("FF"));
    test("%d", &-255i32, Some("-255"));
    test("%d", &0u8, Some("0"));

    // as in C, d and i read the value's bits as signed, and u, o, x, and X as unsigned
    test("%x", &-255i32, Some("ffffff01"));
    test("%u", &-1i32, Some("4294967295"));
    test("%o", &-8i32, Some("37777777770"));
    test("%d", &u32::MAX, Some("-1"));
    test("%i", &0x8000_0000u32, Some("-2147483648"));
    test("%d", &u128::MAX, Some("-1"));
    test(
        "%u",
        &u128::MAX,
        Some("340282366920938463463374607431768211455"),
    );

    // with no length modifier, a value narrower than C's int is promoted to an int, and a wider one
    // keeps its own width
    test("%u", &-1i8, Some("4294967295"));
    test("%d", &255u8, Some("255"));
    test("%d", &5000000000u64, Some("5000000000"));
    test("%x", &-1i64, Some("ffffffffffffffff"));
    test("%d", &u64::MAX, Some("-1"));

    // a C length modifier truncates or extends the value to its width: 8 bits for hh, 16 for h, and
    // 64 for the others, whatever the platform
    test("%hhd", &300u32, Some("44"));
    test("%hhd", &255u32, Some("-1"));
    test("%hhu", &300u32, Some("44"));
    test("%hd", &70000i32, Some("4464"));
    test("%hx", &-1i32, Some("ffff"));
    test("%ld", &255u64, Some("255"));
    test("%lx", &-1i32, Some("ffffffffffffffff"));
    test("%lld", &u64::MAX, Some("-1"));
    test("%jd", &255u64, Some("255"));
    test("%zd", &255u64, Some("255"));
    test("%td", &255u64, Some("255"));
    test("%qd", &255u64, Some("255"));
    test("%Ld", &255u64, Some("255"));
    test("%llu", &u128::MAX, Some("18446744073709551615"));

    // the # flag, only when the digits do not already begin with a zero
    test("%#x", &255u32, Some("0xff"));
    test("%#X", &255u32, Some("0XFF"));
    test("%#o", &255u32, Some("0377"));
    test("%#x", &0u32, Some("0"));
    test("%#o", &0u32, Some("0"));
    // a zero value gets no 0x, even when a precision of 0 leaves it with no digits
    test("%#.0x", &0u32, Some(""));
    test("%#8.0x", &0u32, Some("        "));
    // for o, # only makes the first digit 0, which the precision's zeros may already do
    test("%#.3o", &1u32, Some("001"));
    test("%#.3o", &64u32, Some("0100"));
    test("%#.0o", &0u32, Some("0"));

    // C sign-flag precedence: + overrides space, in either order
    test("%+d", &255u32, Some("+255"));
    test("% d", &255u32, Some(" 255"));
    test("%+ d", &255u32, Some("+255"));
    test("% +d", &255u32, Some("+255"));
    test("%+d", &-255i32, Some("-255"));
    // the + and space flags apply only to the signed conversions
    test("%+x", &255u32, Some("ff"));
    test("%+u", &255u32, Some("255"));
    test("% u", &255u32, Some("255"));
    test("%+o", &8u32, Some("10"));
    test("%+i", &255u32, Some("+255"));

    // width and justification
    test("%8d", &255u32, Some("     255"));
    test("%-8d", &255u32, Some("255     "));
    test("%08d", &255u32, Some("00000255"));
    test("%+08d", &255u32, Some("+0000255"));
    test("%#08x", &255u32, Some("0x0000ff"));
    test("%08d", &-255i32, Some("-0000255"));
    // in C, unlike for GMP's own types, the 0 flag is ignored with left justification or an
    // explicit precision
    test("%-08d", &255u32, Some("255     "));
    test("%08.5d", &255u32, Some("   00255"));

    // precision is the minimum number of digits
    test("%.5d", &255u32, Some("00255"));
    test("%.0d", &0u32, Some(""));
    test("%5.0d", &0u32, Some("     "));
    test("%.d", &0u32, Some(""));

    // the ' flag groups nothing in the C locale
    test("%'d", &1000000u32, Some("1000000"));

    // %c keeps the lowest byte of the value's two's-complement representation, as C does; a byte of
    // 128 or more isn't valid UTF-8 on its own, so it gives None
    test("%c", &65u32, Some("A"));
    test("%c", &321u32, Some("A"));
    test("%c", &-191i32, Some("A"));
    test("%3c", &65u32, Some("  A"));
    test("%c", &255u32, None);
    test("%c", &-1i32, None);

    // conversions that do not apply
    test("%s", &255u32, None);
    test("%Zd", &255u32, None);
    test("%Qd", &255u32, None);
    test("%Rf", &255u32, None);
    test("%e", &255u32, None);
    test("%p", &255u32, None);
    test("%n", &255u32, None);
}

#[test]
fn test_gmp_format_char_and_str() {
    fn test(fmt: &str, arg: &dyn GmpFormatArg, out: Option<&str>) {
        assert_eq!(gmp_format(fmt, &[arg]).as_deref(), out, "{fmt}");
    }
    test("%c", &'A', Some("A"));
    test("%c", &'é', Some("é"));
    test("%5c", &'A', Some("    A"));
    test("%-5c!", &'A', Some("A    !"));
    test("%d", &'A', None);

    test("%s", &"hello", Some("hello"));
    test("%8s", &"hello", Some("   hello"));
    test("%-8s!", &"hello", Some("hello   !"));
    // the precision is the maximum number of bytes
    test("%.3s", &"hello", Some("hel"));
    test("%.8s", &"hello", Some("hello"));
    test("%.0s", &"hello", Some(""));
    // a precision that would split a multi-byte character is rejected
    test("%.1s", &"é", None);
    test("%s", &"hello".to_string(), Some("hello"));
    test("%d", &"hello", None);
    test("%ls", &"hello", None);
}

#[test]
fn test_gmp_format_multiple() {
    // conversions consume the values in order, and literal text passes through
    assert_eq!(
        gmp_format("%d + %d = %d", &[&2u32, &2u32, &4u32]).as_deref(),
        Some("2 + 2 = 4")
    );
    assert_eq!(
        gmp_format("%c%s%c", &[&'(', &"hello", &')']).as_deref(),
        Some("(hello)")
    );
    // a `*` width or precision consumes the next value
    assert_eq!(
        gmp_format("%0*x", &[&8i32, &255u32]).as_deref(),
        Some("000000ff")
    );
    assert_eq!(
        gmp_format("%*d|", &[&-8i32, &255u32]).as_deref(),
        Some("255     |")
    );
    assert_eq!(
        gmp_format("%.*d", &[&5u32, &255u32]).as_deref(),
        Some("00255")
    );
    // no conversions at all is fine
    assert_eq!(gmp_format("100%%", &[]).as_deref(), Some("100%"));
    assert_eq!(gmp_format("", &[]).as_deref(), Some(""));
    // extra values are permitted, as in C
    assert_eq!(gmp_format("%d", &[&1u32, &2u32]).as_deref(), Some("1"));
    // too few values, a non-integer `*` supplier, or a value refusing its conversion
    assert_eq!(gmp_format("%d %d", &[&5u32]), None);
    assert_eq!(gmp_format("%*d", &[&"8", &5u32]), None);
    assert_eq!(gmp_format("%s %d", &[&5u32, &"s"]), None);

    // the macro builds the argument slice
    assert_eq!(
        gmp_format!("%s is %d", "x", 5u32).as_deref(),
        Some("x is 5")
    );
    assert_eq!(gmp_format!("no args").as_deref(), Some("no args"));
}

#[test]
fn test_gmp_format_single_value() {
    fn test(x: &dyn GmpFormatArg, fmt: &str, out: Option<&str>) {
        assert_eq!(gmp_format(fmt, &[x]).as_deref(), out, "{fmt}");
    }
    test(&255u32, "%d", Some("255"));
    test(&255u32, "%#x", Some("0xff"));
    test(&-1i32, "%x", Some("ffffffff"));
    test(&300u32, "%hhd", Some("44"));
    test(&'x', "%c", Some("x"));
    test(&"hello", "%-8s|", Some("hello   |"));
    test(&String::from("hi"), "%.1s", Some("h"));

    // literal text around the conversion, and %%
    test(&255u32, "x = %d!", Some("x = 255!"));
    test(&255u32, "100%% of %d", Some("100% of 255"));
    test(&255u32, "%d%%", Some("255%"));
    test(&'é', "«%c»", Some("«é»"));

    // an unused value is permitted, as in C
    test(&255u32, "", Some(""));
    test(&255u32, "255", Some("255"));
    test(&255u32, "100%%", Some("100%"));
    // too few values
    test(&255u32, "%d %d", None);
    // the conversion must apply to the value's type
    test(&255u32, "%s", None);
    test(&255u32, "%Zd", None);
    test(&'x', "%d", None);
    // a `*` consumes the only value, leaving none for the conversion
    test(&255u32, "%*d", None);
    test(&255u32, "%.*d", None);
    // malformed specifications
    test(&255u32, "%", None);
    test(&255u32, "%5", None);
}

fn gmp_format_single_value_properties_helper(x: &dyn GmpFormatArg, fmt: &str) {
    let out = gmp_format(fmt, &[x]);
    // the result is the value's own formatting of the parsed specification
    let (spec, rest) = parse_gmp_conversion_spec(&fmt.as_bytes()[1..], &mut || None).unwrap();
    assert!(rest.is_empty());
    assert_eq!(out, x.gmp_format(&spec), "{fmt}");
    // surrounding literal text is copied, and makes no other difference
    assert_eq!(
        gmp_format(&format!("<{fmt}>"), &[x]),
        out.map(|s| format!("<{s}>"))
    );
    // a second conversion has no value to consume
    assert_eq!(gmp_format(&format!("{fmt}{fmt}"), &[x]), None);
}

#[test]
fn gmp_format_single_value_properties() {
    unsigned_string_pair_gen_var_4::<u64>().test_properties(|(x, fmt)| {
        gmp_format_single_value_properties_helper(&x, &fmt);
    });
    unsigned_string_pair_gen_var_4::<u8>().test_properties(|(x, fmt)| {
        gmp_format_single_value_properties_helper(&x, &fmt);
    });
    signed_string_pair_gen_var_1::<i64>().test_properties(|(x, fmt)| {
        gmp_format_single_value_properties_helper(&x, &fmt);
    });
    signed_string_pair_gen_var_1::<i8>().test_properties(|(x, fmt)| {
        gmp_format_single_value_properties_helper(&x, &fmt);
    });
}
