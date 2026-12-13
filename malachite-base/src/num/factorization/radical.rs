// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::num::basic::unsigneds::PrimitiveUnsigned;
use crate::num::factorization::traits::Radical;

fn radical<T: PrimitiveUnsigned>(n: T) -> T {
    if n == T::ZERO {
        return T::ONE;
    }
    let mut r = T::ONE;
    for (p, _) in n.factor() {
        r *= p;
    }
    r
}

macro_rules! impl_radical {
    ($t:ident) => {
        impl Radical for $t {
            type Output = $t;

            /// Computes the radical of a number: the product of its distinct prime factors, which
            /// is its largest squarefree divisor.
            ///
            /// $$
            /// f(n) = \operatorname{rad}(n) = \prod_ {p \mid n} p,
            /// $$
            /// where the product is over the primes $p$ dividing $n$. By convention,
            /// $\operatorname{rad}(0) = 1$.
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
            /// See [here](super::radical#radical).
            #[inline]
            fn radical(&self) -> $t {
                radical(*self)
            }
        }
    };
}
apply_to_unsigneds!(impl_radical);
