mod constants;
mod db;
mod dto;
mod error;
mod extract;
mod handlers;
mod mail;
mod model;
mod routes;
mod security;
mod service;

pub(crate) use error::AuthError;
pub(crate) use extract::CurrentUser;
pub(crate) use model::Account;
pub(crate) use routes::router;
pub(crate) use service::{get_account, rename_account, replace_avatar_key};
