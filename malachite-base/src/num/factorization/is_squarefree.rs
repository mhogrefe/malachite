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

use crate::num::factorization::traits::{IsSquarefree, MoebiusMu};

macro_rules! impl_is_squarefree {
    ($t:ident) => {
        impl IsSquarefree for $t {
            /// Determines whether a number is squarefree: whether it is not divisible by the square
            /// of any prime.
            ///
            /// $f(n) = (n \neq 0 \land \forall p \text{ prime} : p^2 \nmid n)$.
            ///
            /// By convention, 0 is not squarefree.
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
            /// See [here](super::is_squarefree#is_squarefree).
            ///
            /// This is equivalent to `n_is_squarefree` from `ulong_extras.h`, FLINT 3.7.0-dev.
            #[inline]
            fn is_squarefree(&self) -> bool {
                self.moebius_mu() != 0
            }
        }
    };
}
apply_to_unsigneds!(impl_is_squarefree);
