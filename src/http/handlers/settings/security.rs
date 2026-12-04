use laravel::inertia::{self, Page, props};

use crate::http::PASSWORD_RULES;

pub async fn edit() -> Page {
    inertia::render("settings/security", props! { passwordRules => PASSWORD_RULES })
}
