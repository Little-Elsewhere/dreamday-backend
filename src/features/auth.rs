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

pub(crate) use routes::router;
