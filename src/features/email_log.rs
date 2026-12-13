mod db;
mod model;
mod service;

pub(crate) use model::EmailKind;
pub(crate) use service::record_email_unless_recent;
