use laravel::inertia;
use serde::Serialize;

/// The kinds of toast that the frontend's `Notifications` component shows.
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ToastType {
    Success,
    Info,
    Warning,
    Error,
}

#[derive(Serialize)]
struct Toast<'a> {
    #[serde(rename = "type")]
    kind: ToastType,
    message: &'a str,
}

/// Flashes a toast that the next page shows once.
pub fn toast(kind: ToastType, message: &str) -> laravel::Result<()> {
    inertia::flash("toast", Toast { kind, message })
}

pub fn success(message: &str) -> laravel::Result<()> {
    toast(ToastType::Success, message)
}
