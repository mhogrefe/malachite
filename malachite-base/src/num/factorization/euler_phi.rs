// Copyright © 2026 Mikhail Hogrefe
//
// Uses code adopted from the FLINT Library.
//
//      Copyright © 2010 Fredrik Johansson
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::num::basic::unsigneds::PrimitiveUnsigned;
use crate::num::factorization::traits::EulerPhi;

// This is n_euler_phi from ulong_extras/euler_phi.c, FLINT 3.7.0-dev.
fn euler_phi<T: PrimitiveUnsigned>(n: T) -> T {
    if n < T::TWO {
        return n;
    }
    let mut phi = T::ONE;
    for (p, e) in n.factor() {
        phi *= (p - T::ONE) * p.pow(u64::from(e - 1));
    }
    phi
}

macro_rules! impl_euler_phi {
    ($t:ident) => {
        impl EulerPhi for $t {
            type Output = $t;

            /// Computes Euler's totient function of a number: the number of integers in $[1, n]$
            /// that are coprime to $n$.
            ///
            /// $$
            /// f(n) = \varphi(n) = n \prod_ {p \mid n} \left ( 1 - \frac{1}{p} \right ),
            /// $$
            /// where the product is over the primes $p$ dividing $n$. By convention, $\varphi(0) =
            /// 0$.
            ///
            /// # Worst-case complexity
            /// $T(n) = \exp(O(\sqrt{n \log n}))$
            ///
            /// $M(n) = \exp(O(\sqrt{n \log n}))$
            ///
            /// where $T$ is time, $M$ is additional memory, and $n$ is `self.significant_bits()`.
            /// The cost is that of factoring `self` with
            /// [`Factor::factor`](crate::num::factorization::traits::Factor::factor); for types of
            /// at most 64 bits, that takes $O(2^{n/4})$ time and constant memory.
            ///
            /// # Examples
            /// See [here](super::euler_phi#euler_phi).
            #[inline]
            fn euler_phi(&self) -> $t {
                euler_phi(*self)
            }
        }
    };
}
apply_to_unsigneds!(impl_euler_phi);
