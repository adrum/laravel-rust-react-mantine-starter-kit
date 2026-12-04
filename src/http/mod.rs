pub mod handlers;
pub mod middleware;
pub mod toast;

/// The hint that password inputs pass to password managers, matching the default `password`
/// validation rule.
pub const PASSWORD_RULES: &str = "minlength: 8;";
