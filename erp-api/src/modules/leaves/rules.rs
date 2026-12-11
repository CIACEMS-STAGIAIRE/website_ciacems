//! Who decides and who sees a leave request (decided by the CTO).
//!
//! - Employee, trainee, assistant: the administrator (CTO) or the direction (DG); one is enough.
//! - Administrator: the direction only. Nobody below, and no other administrator, sees it.
//! - Direction: nobody decides; the leave is declared and the administrator is told.

use uuid::Uuid;

use crate::{auth::CurrentUser, users::Role};

/// Roles that may accept or refuse a request made by `requester`.
pub fn deciders(requester: Role) -> &'static [Role] {
    match requester {
        Role::Employe | Role::Stagiaire | Role::Assistante => &[Role::Admin, Role::Direction],
        Role::Admin => &[Role::Direction],
        Role::Direction => &[],
    }
}

/// Roles that see a request made by `requester` (besides the requester).
pub fn watchers(requester: Role) -> &'static [Role] {
    match requester {
        Role::Direction => &[Role::Admin],
        other => deciders(other),
    }
}

pub fn can_see(viewer: &CurrentUser, requester_id: Uuid, requester: Role) -> bool {
    viewer.id == requester_id || viewer.role().is_some_and(|r| watchers(requester).contains(&r))
}

pub fn can_decide(viewer: &CurrentUser, requester_id: Uuid, requester: Role) -> bool {
    viewer.id != requester_id && viewer.role().is_some_and(|r| deciders(requester).contains(&r))
}

/// A decider of anyone (admin or direction): sees the requests, calendar and balances screens.
pub fn is_decider(viewer: &CurrentUser) -> bool {
    matches!(viewer.role(), Some(Role::Admin | Role::Direction))
}
