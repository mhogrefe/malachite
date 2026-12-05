// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use clippy_utils::diagnostics::span_lint_and_sugg;
use clippy_utils::source::snippet_with_context;
use clippy_utils::usage::local_used_after_expr;
use clippy_utils::visitors::for_each_expr;
use rustc_errors::Applicability;
use rustc_hir::def::Res;
use rustc_hir::{Expr, ExprKind, HirId, Node, Path, QPath};
use rustc_lint::{LateContext, LateLintPass};
use rustc_lint::{declare_lint, declare_lint_pass};
use rustc_middle::ty::{self, Ty};
use rustc_span::sym;
use std::ops::ControlFlow;

declare_lint! {
    /// ### What it does
    ///
    /// Flags `xs.iter().cloned()` where `xs` is an owned array or `Vec` that is not needed
    /// afterwards: a temporary, such as an array literal, or a local that is not used again.
    ///
    /// ### Why is this bad?
    ///
    /// `iter().cloned()` clones every element, which for bignums can copy arbitrarily large
    /// values, while `into_iter()` moves them out of a collection that is about to be dropped
    /// anyway.
    ///
    /// ### Example
    ///
    /// ```rust,ignore
    /// let x = Natural::sum([a, b, c].iter().cloned());
    /// ```
    ///
    /// Use instead:
    ///
    /// ```rust,ignore
    /// let x = Natural::sum([a, b, c].into_iter());
    /// ```
    ///
    /// A local is flagged only if no later code, including later iterations of an enclosing loop
    /// or later calls of an enclosing closure, uses it, and if nothing else in the same statement
    /// mentions it. Slices, references, and fields are never flagged.
    pub ITER_CLONED_INTO_ITER,
    Deny,
    "`iter().cloned()` on an owned array or `Vec` that could be consumed with `into_iter()`"
}

declare_lint_pass!(IterClonedIntoIter => [ITER_CLONED_INTO_ITER]);

// Whether `ty` is an array or a `Vec`, which `into_iter` consumes, yielding its elements by value.
fn is_owned_collection<'tcx>(cx: &LateContext<'tcx>, ty: Ty<'tcx>) -> bool {
    match ty.kind() {
        ty::Array(..) => true,
        ty::Adt(adt, _) => cx.tcx.is_diagnostic_item(sym::Vec, adt.did()),
        _ => false,
    }
}

// The local that a whole-local path expression refers to; a field or index projection does not
// count.
fn whole_local(e: &Expr<'_>) -> Option<HirId> {
    match e.kind {
        ExprKind::Path(QPath::Resolved(
            _,
            Path {
                res: Res::Local(id),
                ..
            },
        )) => Some(*id),
        _ => None,
    }
}

// Whether `local` is mentioned anywhere in the outermost expression containing `expr`, other than
// at `recv`. Such a mention may be a borrow that is still live when `recv` is moved, as when a
// `println!` argument borrows the collection that a later argument consumes.
fn local_used_elsewhere_in_statement<'tcx>(
    cx: &LateContext<'tcx>,
    local: HirId,
    expr: &'tcx Expr<'tcx>,
    recv: &'tcx Expr<'tcx>,
) -> bool {
    let mut outermost = expr;
    for (_, node) in cx.tcx.hir_parent_iter(expr.hir_id) {
        match node {
            Node::Expr(e) => outermost = e,
            _ => break,
        }
    }
    for_each_expr(cx.tcx, outermost, |e| {
        if e.hir_id != recv.hir_id && whole_local(e) == Some(local) {
            ControlFlow::Break(())
        } else {
            ControlFlow::Continue(())
        }
    })
    .is_some()
}

impl<'tcx> LateLintPass<'tcx> for IterClonedIntoIter {
    fn check_expr(&mut self, cx: &LateContext<'tcx>, expr: &'tcx Expr<'tcx>) {
        if expr.span.from_expansion() {
            return;
        }
        let ExprKind::MethodCall(cloned, iter_call, [], _) = expr.kind else {
            return;
        };
        if cloned.ident.name.as_str() != "cloned" {
            return;
        }
        let ExprKind::MethodCall(iter, recv, [], _) = iter_call.kind else {
            return;
        };
        if iter.ident.name.as_str() != "iter" || iter_call.span.from_expansion() {
            return;
        }
        // the receiver's own type, before auto-referencing: a reference or slice is not owned
        if !is_owned_collection(cx, cx.typeck_results().expr_ty(recv)) {
            return;
        }
        let applicability = if let Some(local) = whole_local(recv) {
            // moving a local is only possible if nothing uses it afterwards
            if local_used_after_expr(cx, local, expr)
                || local_used_elsewhere_in_statement(cx, local, expr, recv)
            {
                return;
            }
            // the move compiles if the local is not borrowed elsewhere, which the lint does not
            // check
            Applicability::MaybeIncorrect
        } else if recv.is_place_expr(|_| false) {
            // a field, an index, or a dereference: moving out of it is a different change
            return;
        } else {
            // a temporary, which is dropped at the end of the statement anyway
            Applicability::MachineApplicable
        };
        let mut applicability = applicability;
        // the receiver as written at the call, so that a `vec![..]` stays a macro call
        let recv_snippet =
            snippet_with_context(cx, recv.span, expr.span.ctxt(), "..", &mut applicability).0;
        span_lint_and_sugg(
            cx,
            ITER_CLONED_INTO_ITER,
            expr.span,
            "this clones every element of a collection that is not needed afterwards",
            "consume the collection instead",
            format!("{recv_snippet}.into_iter()"),
            applicability,
        );
    }
}
