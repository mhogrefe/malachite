// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::unsigneds::PrimitiveUnsigned;
use malachite_base::num::factorization::traits::NextProbablePrime;
use malachite_base::test_util::generators::unsigned_gen_var_14;
use std::panic::catch_unwind;

fn next_probable_prime_helper<T: PrimitiveUnsigned>() {
    let test = |n: u8, out: u8| {
        let n = T::from(n);
        let out = T::from(out);
        assert_eq!(n.next_probable_prime(), out);
        let mut n = n;
        n.next_probable_prime_assign();
        assert_eq!(n, out);
    };
    test(0, 2);
    test(1, 2);
    test(2, 3);
    test(89, 97);
    test(250, 251);
}

#[test]
fn test_next_probable_prime() {
    apply_fn_to_unsigneds!(next_probable_prime_helper);
    // values from checked_next_probable_prime's tests
    assert_eq!(4294967290u32.next_probable_prime(), 4294967291);
    assert_eq!(
        18446744073709551556u64.next_probable_prime(),
        18446744073709551557
    );
    assert_eq!(
        18446744073709551557u128.next_probable_prime(),
        18446744073709551629
    );
}

fn next_probable_prime_fail_helper<T: PrimitiveUnsigned>() {
    assert_panic!(T::MAX.next_probable_prime());
    assert_panic!({
        let mut n = T::MAX;
        n.next_probable_prime_assign();
    });
}

#[test]
fn next_probable_prime_fail() {
    apply_fn_to_unsigneds!(next_probable_prime_fail_helper);
}

fn next_probable_prime_properties_helper<T: PrimitiveUnsigned>() {
    unsigned_gen_var_14::<T>().test_properties(|n| {
        let p = n.next_probable_prime();
        assert_eq!(n.checked_next_probable_prime(), Some(p));
        let mut n_alt = n;
        n_alt.next_probable_prime_assign();
        assert_eq!(n_alt, p);
    });
}

#[test]
fn next_probable_prime_properties() {
    apply_fn_to_unsigneds!(next_probable_prime_properties_helper);
}
