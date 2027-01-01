//! Views module: Student views + feature-gated Admin/Studio views.

pub mod login;
pub mod role;
pub mod dashboard;
pub mod revision;
pub mod express;
pub mod exercise;
pub mod indice;
pub mod print;
pub mod print_dialog;
pub mod print_state;
pub mod simulation;
pub mod quiz;
pub mod animation;
pub mod modals;

#[cfg(feature = "admin")]
pub mod admin;
#[cfg(feature = "admin")]
pub mod admin_portfolio;
#[cfg(feature = "admin")]
pub mod studio;
#[cfg(feature = "admin")]
pub mod studio_express;
#[cfg(feature = "admin")]
mod studio_contenu;
#[cfg(feature = "admin")]
pub mod studio_problemes;
