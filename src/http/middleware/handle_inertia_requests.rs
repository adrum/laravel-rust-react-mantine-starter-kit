use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde::Serialize;
use serde_json::json;

use crate::models::User;

pub struct HandleInertiaRequests;

#[derive(Serialize)]
struct SharedUser {
    #[serde(flatten)]
    user: User,
    two_factor_enabled: bool,
}

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user = request.user::<User>().await?.map(|user| SharedUser {
            two_factor_enabled: user.has_enabled_two_factor_authentication(),
            user,
        });

        Ok(props! {
            name => laravel::config().app.name.clone(),
            auth => json!({ "user": user }),
            sidebarOpen => request.cookie("sidebar_state").is_none_or(|state| state == "true"),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("error")
    }
}
