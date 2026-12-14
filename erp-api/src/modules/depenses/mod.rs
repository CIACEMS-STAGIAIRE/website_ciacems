//! Dépenses et caisse: expense orders (OD) prepared by the assistant and signed by the DG in
//! the parapheur. The administrator manages the settings but sees neither the orders nor their
//! supporting documents (only the PDFs that go through the parapheur, like everything there).

pub mod attachments;
pub mod orders;
pub mod pdf;
pub mod settings;

use crate::{state::AppState, users::Role};

/// See the orders, their PDF and their supporting documents.
pub const ROLES_READ: &[Role] = &[Role::Direction, Role::Assistante];
/// Prepare, send, cancel.
pub const ROLES_WRITE: &[Role] = &[Role::Assistante];
/// Read the settings (choices of the forms).
pub const ROLES_SETTINGS: &[Role] = &[Role::Admin, Role::Direction, Role::Assistante];

/// Supporting documents of the orders, outside Documents.
pub(crate) fn attachments_dir(state: &AppState) -> std::path::PathBuf {
    state.config.documents_dir.join("depenses")
}
