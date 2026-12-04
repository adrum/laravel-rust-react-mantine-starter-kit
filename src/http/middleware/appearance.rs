use laravel::http::{Next, middleware};
use laravel::prelude::*;

/// Shares the visitor's color scheme with the root view so the page doesn't flash the wrong theme
/// before React loads.
#[middleware]
pub async fn handle_appearance(request: Request, next: Next) -> Response {
    let appearance = match request.cookie("appearance").as_deref() {
        Some("light") => "light",
        Some("dark") => "dark",
        _ => "system",
    };

    laravel::view::share("appearance", appearance);

    next.run(request).await
}
