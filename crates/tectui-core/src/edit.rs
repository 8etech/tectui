// SPDX-License-Identifier: MPL-2.0
//! Transactional editing, undo/redo and file-backed document sessions.

use std::{
    collections::{BTreeSet, VecDeque},
    fmt,
    path::PathBuf,
    sync::Arc,
};

use crate::diagnostic::Diagnostic;
use crate::model::{Action, Binding, EventMapping, Layout, NodeId, PropertyValue, ValueType};
use crate::{ValidatedDocument, read::validate_edit};

mod operations;
mod save;

pub use save::{Conflict, SaveError};

/// Maximum operations in one transaction, including no-ops.
pub const MAX_TRANSACTION_OPS: usize = 256;
/// Maximum number of undo and redo snapshots combined.
pub const MAX_HISTORY_ENTRIES: usize = 32;

/// An edit against persistent document IDs. Child indexes are zero-based.
/// Move indexes are in the destination list after detaching the moving node.
#[derive(Clone, Debug)]
pub enum Edit {
    Insert {
        parent: NodeId,
        index: usize,
        id: NodeId,
        widget_type: String,
    },
    Remove {
        node: NodeId,
    },
    Duplicate {
        node: NodeId,
        parent: NodeId,
        index: usize,
    },
    Reparent {
        node: NodeId,
        parent: NodeId,
        index: usize,
    },
    Reorder {
        node: NodeId,
        index: usize,
    },
    RenameNode {
        node: NodeId,
        name: Option<String>,
    },
    /// Use None to remove an authored literal and expose the schema default
    /// if there is no binding. An existing binding remains in place.
    Property {
        node: NodeId,
        name: String,
        value: Option<PropertyValue>,
    },
    /// Replace the authored layout record. Omitted fields use schema defaults.
    Layout {
        node: NodeId,
        layout: Layout,
    },
    /// Declare or change a property. None removes the declaration.
    ApplicationProperty {
        name: String,
        kind: Option<ValueType>,
    },
    /// Rename a declaration without editing its consumers.
    RenameApplicationProperty {
        from: String,
        to: String,
    },
    /// Declare or change an action. None removes the declaration.
    Action {
        name: String,
        action: Option<Action>,
    },
    /// Rename a declaration without editing its consumers.
    RenameAction {
        from: String,
        to: String,
    },
    Binding {
        node: NodeId,
        name: String,
        binding: Option<Binding>,
    },
    Event {
        node: NodeId,
        name: String,
        mapping: Option<EventMapping>,
    },
}

/// Diagnostics from one operation or from validating the candidate as a whole.
#[derive(Debug)]
pub struct EditError {
    /// Zero-based position of the operation, when it failed before final validation.
    pub operation: Option<usize>,
    pub diagnostics: Vec<Diagnostic>,
}

impl fmt::Display for EditError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(index) = self.operation {
            write!(formatter, "edit {} failed", index + 1)?;
        } else {
            write!(formatter, "transaction failed validation")?;
        }
        for diagnostic in &self.diagnostics {
            write!(formatter, "\n{diagnostic}")?;
        }
        Ok(())
    }
}

impl std::error::Error for EditError {}

#[derive(Debug, Default)]
pub struct EditOutcome {
    pub changed: bool,
    /// IDs created in operation order (subtrees in pre-order) and still present at commit.
    pub created: Vec<NodeId>,
}

struct Saved {
    path: PathBuf,
    bytes: Vec<u8>,
    document: Arc<ValidatedDocument>,
}

/// Owns one valid document, bounded editing history, and its last file baseline.
pub struct DocumentSession {
    current: Arc<ValidatedDocument>,
    undo: VecDeque<Arc<ValidatedDocument>>,
    redo: Vec<Arc<ValidatedDocument>>,
    saved: Option<Saved>,
}

impl DocumentSession {
    /// Start an unsaved session from already validated source.
    pub fn new(document: ValidatedDocument) -> Self {
        Self {
            current: Arc::new(document),
            undo: VecDeque::new(),
            redo: Vec::new(),
            saved: None,
        }
    }

    pub fn document(&self) -> &ValidatedDocument {
        &self.current
    }

    /// Unsaved new documents are dirty. File-backed sessions compare canonical
    /// content to the saved semantic snapshot, even if it left undo history.
    pub fn is_dirty(&self) -> bool {
        self.saved
            .as_ref()
            .is_none_or(|saved| self.current.canonical_bytes() != saved.document.canonical_bytes())
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// Apply one edit through the same boundary as a composite transaction.
    pub fn apply(&mut self, edit: Edit) -> Result<EditOutcome, EditError> {
        self.transact([edit])
    }

    /// Apply edits in order on an isolated copy, validate the finished source
    /// and record one history entry if canonical content changed.
    pub fn transact(
        &mut self,
        edits: impl IntoIterator<Item = Edit>,
    ) -> Result<EditOutcome, EditError> {
        let mut edits = edits.into_iter().enumerate().peekable();
        if edits.peek().is_none() {
            return Ok(EditOutcome::default());
        }

        let mut candidate = self.current.source().clone();
        let mut created = Vec::new();
        let mut reserved = BTreeSet::new();
        operations::collect_ids(&candidate.root, &mut reserved);
        for (index, edit) in edits {
            let result = if index < MAX_TRANSACTION_OPS {
                operations::apply(&mut candidate, edit, &mut reserved, &mut created)
            } else {
                Err(Diagnostic::error(
                    "EDIT_LIMIT",
                    "",
                    format!("a transaction supports at most {MAX_TRANSACTION_OPS} operations"),
                ))
            };
            result.map_err(|diagnostic| EditError {
                operation: Some(index),
                diagnostics: vec![diagnostic],
            })?;
        }
        let next = validate_edit(&candidate).map_err(|diagnostics| EditError {
            operation: None,
            diagnostics,
        })?;
        if next.canonical_bytes() == self.current.canonical_bytes() {
            return Ok(EditOutcome::default());
        }

        created.retain(|id| operations::contains(&next.source().root, id));
        let previous = std::mem::replace(&mut self.current, Arc::new(next));
        self.undo.push_back(previous);
        self.redo.clear();
        if self.undo.len() > MAX_HISTORY_ENTRIES {
            self.undo.pop_front();
        }
        Ok(EditOutcome {
            changed: true,
            created,
        })
    }

    /// Restore the previous committed snapshot. Returns false with no history.
    pub fn undo(&mut self) -> bool {
        let Some(previous) = self.undo.pop_back() else {
            return false;
        };
        self.redo
            .push(std::mem::replace(&mut self.current, previous));
        true
    }

    /// Restore the next committed snapshot. Returns false with no redo history.
    pub fn redo(&mut self) -> bool {
        let Some(next) = self.redo.pop() else {
            return false;
        };
        self.undo
            .push_back(std::mem::replace(&mut self.current, next));
        true
    }
}
