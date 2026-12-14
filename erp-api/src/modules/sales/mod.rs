//! Sales (lot 6, part 2): quotes, invoices, credit notes, payments.
//! Certification with the tax administration (FNE) is not connected yet: its reference is typed by hand.

pub mod documents;
pub mod money;
pub mod pdf;
pub mod settings;

use crate::users::Role;

/// Sales are seen and prepared by the direction, the administrator and the assistant.
pub const ROLES: &[Role] = &[Role::Admin, Role::Direction, Role::Assistante];
