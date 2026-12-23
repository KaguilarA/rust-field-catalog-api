pub mod api;
pub mod config;
pub mod controllers;
pub mod db;
pub mod errors;
pub mod interfaces;
pub mod middlewares;
pub mod models;
pub mod repositories;
pub mod routes;
pub mod services;
pub mod views;

pub use api::router::app;
