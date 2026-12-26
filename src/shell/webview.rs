//! The page, shown by the browser engine that comes with the system of the computer.

use super::Window;
use crate::shared::Shared;
use crate::{page, receive, with_app};
use std::borrow::Cow;
use std::path::Path;
use std::sync::Arc;
pub use wry::WebView as Page;
use wry::http::Response;
use wry::{DragDropEvent, NewWindowResponse, WebContext, WebViewBuilder};

const ORIGIN: &str = if cfg!(windows) { "http://eskop.localhost/" } else { "eskop://localhost/" };

pub fn make_page(window: &Window, shared: Arc<Shared>, folder: &Path) -> wry::Result<Page> {
    let uses_gpu = shared.config().hardware_acceleration;
    let receiver = shared.clone();
    let mut context = WebContext::new(Some(folder.into()));
    let page = WebViewBuilder::new_with_web_context(&mut context)
        .with_custom_protocol("eskop".into(), move |_, request| {
            let (view, is_maximized) =
                with_app(|app| (app.view.clone(), app.window.is_maximized())).unwrap_or_default();
            let address = request.uri();
            let query = address.query().unwrap_or_default();
            let response = page::respond(address.path(), query, &shared, &view, is_maximized);
            let (kind, rules, contents) = response.unwrap_or_default();
            Response::builder()
                .status(if kind.is_empty() { 404 } else { 200 })
                .header("Content-Type", kind)
                .header("Content-Security-Policy", rules)
                .header("X-Content-Type-Options", "nosniff")
                .header("Referrer-Policy", "no-referrer")
                .header("Cache-Control", "no-store")
                .body(Cow::Owned(contents))
                .unwrap_or_default()
        })
        .with_ipc_handler(move |request| receive(request.body(), &receiver))
        .with_drag_drop_handler(|event| {
            if let DragDropEvent::Drop { paths, .. } = event {
                with_app(|app| app.add_files(paths));
            }
            true
        })
        .with_navigation_handler(|address| address.starts_with(ORIGIN))
        .with_new_window_req_handler(|_, _| NewWindowResponse::Deny)
        .with_download_started_handler(|_, _| false)
        .with_devtools(cfg!(debug_assertions));
    let page = window.add_page(page, uses_gpu)?;
    page.load_url(ORIGIN)?;
    Ok(page)
}
