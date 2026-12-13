// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::num::arithmetic::traits::Parity;
use crate::num::basic::unsigneds::PrimitiveUnsigned;
use crate::num::factorization::traits::SquarefreePart;

fn squarefree_part<T: PrimitiveUnsigned>(n: T) -> T {
    if n == T::ZERO {
        return T::ZERO;
    }
    let mut s = T::ONE;
    for (p, e) in n.factor() {
        if e.odd() {
            s *= p;
        }
    }
    s
}

macro_rules! impl_squarefree_part {
    ($t:ident) => {
        impl SquarefreePart for $t {
            type Output = $t;

            /// Computes the squarefree part of a number: the unique squarefree $s$ such that the
            /// number is $s m^2$ for some $m$.
            ///
            /// $$
            /// f(p_1^{e_1} \cdots p_k^{e_k}) = \prod_ {e_i \text{ odd}} p_i.
            /// $$
            /// By convention, the squarefree part of 0 is 0.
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
            /// See [here](super::squarefree_part#squarefree_part).
            #[inline]
            fn squarefree_part(&self) -> $t {
                squarefree_part(*self)
            }
        }
    };
}
apply_to_unsigneds!(impl_squarefree_part);
