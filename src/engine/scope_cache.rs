//! Reuse of child selection-set summaries within one operation analysis.
//!
//! The traversals reach the same child selection set more than once. ExactCase
//! summarizes a field's children again in every type region that keeps the field, and
//! both modes expand a named fragment again at every spread. The result is the same
//! each time, so a scope that repeats is stored and cloned afterwards.

use super::BooleanLiteral;
use apollo_compiler::collections::IndexMap;
use apollo_compiler::executable::{Field, FragmentSpread, InlineFragment, Selection};
use apollo_compiler::{Name, Node};
use std::cell::RefCell;

/// Everything a child scope's summary depends on within one analysis. The schema, the
/// document, the request variables and the algebra are fixed while the cache lives.
#[derive(Eq, Hash, PartialEq)]
struct ScopeKey {
    parent_type: Name,
    inherited_boolean_condition: Vec<BooleanLiteral>,
    /// The merged child selections in order, which decides the order of field groups.
    selections: Vec<SelectionKey>,
}

/// A field or an inline fragment is identified by its address in the borrowed
/// document: the same node is the same subtree, and comparing it costs nothing. The
/// pointers are never dereferenced. A spread is compared by fragment name and
/// directives, because every spread of one fragment is a separate node. This lets
/// `{ ...F }` match under every alias.
#[derive(Eq, Hash, PartialEq)]
enum SelectionKey {
    Field(*const Field),
    InlineFragment(*const InlineFragment),
    FragmentSpread(Node<FragmentSpread>),
}

impl From<&Selection> for SelectionKey {
    fn from(selection: &Selection) -> Self {
        match selection {
            Selection::Field(field) => Self::Field(std::ptr::from_ref(&**field)),
            Selection::InlineFragment(fragment) => {
                Self::InlineFragment(std::ptr::from_ref(&**fragment))
            }
            Selection::FragmentSpread(spread) => Self::FragmentSpread(spread.clone()),
        }
    }
}

/// A scope reached once holds `None`, so a scope that never repeats costs its key and
/// no clone of its summary. The summary is stored when the scope is reached again.
/// Scopes are kept in the order they were first reached, so the newest can be forgotten.
pub(super) struct ScopeCache<V> {
    summaries: RefCell<IndexMap<ScopeKey, Option<V>>>,
}

impl<V> Default for ScopeCache<V> {
    fn default() -> Self {
        Self {
            summaries: RefCell::default(),
        }
    }
}

impl<V: Clone> ScopeCache<V> {
    /// Returns the stored summary of the scope, or computes it.
    pub(super) fn get_or_insert_with<'selection>(
        &self,
        parent_type: &Name,
        inherited_boolean_condition: &[BooleanLiteral],
        selection_sets: impl IntoIterator<Item = &'selection [Selection]>,
        summarize: impl FnOnce() -> V,
    ) -> V {
        let key = ScopeKey {
            parent_type: parent_type.clone(),
            inherited_boolean_condition: inherited_boolean_condition.to_vec(),
            selections: selection_sets
                .into_iter()
                .flatten()
                .map(SelectionKey::from)
                .collect(),
        };
        let mut summaries = self.summaries.borrow_mut();
        let recorded = summaries.len();
        let entry = summaries.entry(key);
        let index = entry.index();
        if let Some(summary) = entry.or_insert(None) {
            return summary.clone();
        }
        // No borrow is held across `summarize`, which re-enters the cache for child
        // scopes.
        drop(summaries);
        let summary = summarize();
        // A scope forgotten inside `summarize` was recorded after this one, so the index
        // still names this scope.
        if index < recorded {
            self.summaries.borrow_mut()[index] = Some(summary.clone());
        }
        summary
    }

    /// Runs `summarize`, then forgets every scope it reached for the first time.
    pub(super) fn forgetting_new_scopes<T>(&self, summarize: impl FnOnce() -> T) -> T {
        let recorded = self.summaries.borrow().len();
        let summary = summarize();
        self.summaries.borrow_mut().truncate(recorded);
        summary
    }
}

#[cfg(test)]
mod tests {
    use super::ScopeCache;
    use apollo_compiler::name;
    use std::cell::Cell;

    #[test]
    fn a_scope_first_reached_in_a_forgetting_run_is_summarized_again_after_it() {
        let cache = ScopeCache::default();
        let outer_runs = Cell::new(0);
        let inner_runs = Cell::new(0);
        let inner = || {
            cache.get_or_insert_with(&name!("Inner"), &[], [], || {
                inner_runs.set(inner_runs.get() + 1);
            });
        };
        let outer = || {
            cache.get_or_insert_with(&name!("Outer"), &[], [], || {
                cache.forgetting_new_scopes(|| {
                    inner();
                    inner();
                    inner();
                });
                outer_runs.set(outer_runs.get() + 1);
            });
        };

        outer();
        outer();
        outer();

        // The third visit is served by the summary stored on the second.
        assert_eq!(outer_runs.get(), 2);
        // Each run reaches `Inner` three times and summarizes it twice, because the
        // run before it forgot the scope.
        assert_eq!(inner_runs.get(), 4);
    }
}
