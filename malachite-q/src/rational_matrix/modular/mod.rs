// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

/// The method [`mod_natural`](super::RationalMatrix::mod_natural), for reducing a rational matrix
/// modulo a [`Natural`](malachite_nz::natural::Natural).
pub mod mod_natural;
/// The methods [`reconstruct`](super::RationalMatrix::reconstruct) and
/// [`reconstruct_ref`](super::RationalMatrix::reconstruct_ref), for recovering a rational matrix
/// from its residues by rational reconstruction.
pub mod reconstruct;
