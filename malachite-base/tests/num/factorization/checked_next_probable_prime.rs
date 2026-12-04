// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::unsigneds::PrimitiveUnsigned;
use malachite_base::num::exhaustive::exhaustive_unsigneds;
use malachite_base::num::factorization::traits::CheckedNextProbablePrime;
use malachite_base::test_util::generators::unsigned_gen;
use malachite_base::test_util::num::factorization::next_prime::checked_next_prime_naive;

// The expected result for a type T: n's result, if n and the result are T's.
fn checked_next_probable_prime_helper<T: PrimitiveUnsigned>(n: u128, out: Option<u128>) {
    if let Ok(n) = T::try_from(n) {
        let expected = out.and_then(|p| T::try_from(p).ok());
        assert_eq!(n.checked_next_probable_prime(), expected);
    }
}

#[test]
fn test_checked_next_probable_prime() {
    // values from a script, checked against FLINT by the oracle (fmpz_nextprime) and by brute force
    let test = |n: u128, out: Option<u128>| {
        #[cfg(feature = "oracle")]
        if let Some(p) = out {
            malachite_base::oracle_row!(
                "flint",
                "fmpz_nextprime",
                "{n}.next_probable_prime() = {p}"
            );
        }
        checked_next_probable_prime_helper::<u8>(n, out);
        checked_next_probable_prime_helper::<u16>(n, out);
        checked_next_probable_prime_helper::<u32>(n, out);
        checked_next_probable_prime_helper::<u64>(n, out);
        checked_next_probable_prime_helper::<u128>(n, out);
        checked_next_probable_prime_helper::<usize>(n, out);
    };
    // - n <= 1
    test(0, Some(2));
    test(1, Some(2));
    // - n < 32749, with a prime left in the 128-number block of the table
    test(2, Some(3));
    test(3, Some(5));
    test(13, Some(17));
    test(89, Some(97));
    // the largest prime of a u8
    test(250, Some(251));
    // - n < 32749, with no prime left in the block: the next block
    test(251, Some(257));
    // the largest prime in the first table
    test(32748, Some(32749));
    // - 32749 <= n < 1048573, with no prime left in the mod-30 byte of the second table: the next
    //   byte
    test(32749, Some(32771));
    // the largest prime of a u16
    test(65520, Some(65521));
    // - 32749 <= n < 1048573, with a prime left in the byte
    test(65521, Some(65537));
    // the largest prime in the second table
    test(1048572, Some(1048573));
    // - n >= 1048573: the search over the residues coprime to 30
    test(1048573, Some(1048583));
    // the largest prime of a u32
    test(4294967290, Some(4294967291));
    test(4294967291, Some(4294967311));
    test(4294967296, Some(4294967311));
    // just below the table of the primes above 2^63
    test(9223372036854775807, Some(9223372036854775837));
    // - 2^63 <= n < 2^63 + 3341: the table of the primes above 2^63
    test(9223372036854775808, Some(9223372036854775837));
    test(9223372036854775837, Some(9223372036854775907));
    test(9223372036854779148, Some(9223372036854779149));
    // - just above the table
    test(9223372036854779149, Some(9223372036854779173));
    // the largest prime of a u64
    test(18446744073709551556, Some(18446744073709551557));
    // - n at least the largest prime of a u64: none for a u64, the search above it for a u128
    test(18446744073709551557, Some(18446744073709551629));
    test(18446744073709551615, Some(18446744073709551629));
    // the largest prime of a u128
    test(
        340282366920938463463374607431768211296,
        Some(340282366920938463463374607431768211297),
    );
    // - n at least the largest prime of a u128
    test(340282366920938463463374607431768211297, None);
    test(340282366920938463463374607431768211455, None);
}

fn checked_next_probable_prime_properties_helper<T: PrimitiveUnsigned>() {
    unsigned_gen::<T>().test_properties(|n| {
        let result = n.checked_next_probable_prime();
        assert_eq!(result, checked_next_prime_naive(n));
        if let Some(p) = result {
            assert!(p > n);
            assert!(p.is_prime());
        }
    });
}

#[test]
fn checked_next_probable_prime_properties() {
    apply_fn_to_unsigneds!(checked_next_probable_prime_properties_helper);

    for n in exhaustive_unsigneds::<u8>() {
        assert_eq!(n.checked_next_probable_prime(), checked_next_prime_naive(n));
    }
    for n in exhaustive_unsigneds::<u16>() {
        assert_eq!(n.checked_next_probable_prime(), checked_next_prime_naive(n));
    }
}
