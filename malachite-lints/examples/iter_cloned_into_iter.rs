use malachite_nz::natural::Natural;
use std::iter::Sum;

fn takes_slice(xs: &[Natural]) -> Natural {
    // A slice: fine.
    Natural::sum(xs.iter().cloned())
}

fn main() {
    let a = const { Natural::const_from(10) };
    let b = const { Natural::const_from(20) };
    // An array literal: flagged.
    let _ = Natural::sum([a.clone(), b.clone()].iter().cloned());
    // A `vec!` temporary: flagged.
    let _ = Natural::sum(vec![a.clone(), b.clone()].iter().cloned());
    // A local `Vec` not used afterwards: flagged.
    let xs = vec![a.clone(), b.clone()];
    let _ = Natural::sum(xs.iter().cloned());
    // A local `Vec` used afterwards: fine.
    let ys = vec![a.clone(), b.clone()];
    let _ = Natural::sum(ys.iter().cloned());
    let _ = ys.len();
    // A local used again in a later iteration of a loop: fine.
    let zs = vec![a.clone(), b.clone()];
    for _ in 0..2 {
        let _ = Natural::sum(zs.iter().cloned());
    }
    // A local borrowed elsewhere in the same statement: fine.
    let vs = vec![a.clone(), b.clone()];
    println!("{:?} {}", vs, Natural::sum(vs.iter().cloned()));
    // A reference to an array: fine.
    let ws = &[a.clone(), b.clone()];
    let _ = Natural::sum(ws.iter().cloned());
    // A field: fine.
    let pair = (vec![a.clone()], 1u32);
    let _ = Natural::sum(pair.0.iter().cloned());
    let _ = takes_slice(&[a, b]);
}
