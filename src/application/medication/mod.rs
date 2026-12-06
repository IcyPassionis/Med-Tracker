pub mod dosetype;
// `application::medication::medication` is the established public path used
// across the UI; renaming it would be a cross-crate refactor.
#[allow(clippy::module_inception)]
pub mod medication;
pub mod medicationform;
pub mod occurrencestatus;
pub mod periodtype;
pub mod record;
pub mod schedule;
