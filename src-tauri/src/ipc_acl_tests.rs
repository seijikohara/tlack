//! Tests of the IPC access control: which pages may call which commands.
//!
//! The tests build the application with the real configuration and capabilities on the mock
//! runtime, and send IPC requests as a page would.

use std::sync::Arc;

use tauri::ipc::{CallbackFn, InvokeBody, InvokeResponseBody};
use tauri::test::{INVOKE_KEY, MockRuntime, get_ipc_response, mock_builder};
use tauri::utils::config::FrontendDist;
use tauri::webview::InvokeRequest;
use tauri::{App, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

use crate::notification::tests::RecordingSink;
use crate::notification::{NativeNotification, Notifier};
use crate::window::MAIN_WINDOW_LABEL;
use crate::{register_commands, slack};

const SLACK_PAGE: &str = "https://app.slack.com/client/T00000000/C00000000";
const SIGN_IN_PAGE: &str = "https://slack.com/signin";
const FOREIGN_PAGE: &str = "https://example.com/";
const POPUP_LABEL: &str = "popup-1";

fn build_app() -> (App<MockRuntime>, Arc<RecordingSink>) {
    let sink = Arc::new(RecordingSink::default());
    let app = register_commands(mock_builder())
        .plugin(tauri_plugin_notification::init())
        .manage(Notifier::new(sink.clone()))
        .build(tauri::generate_context!(test = true))
        .unwrap();
    (app, sink)
}

fn open_window(app: &App<MockRuntime>, label: &str) -> WebviewWindow<MockRuntime> {
    WebviewWindowBuilder::new(
        app,
        label,
        WebviewUrl::External(slack::CLIENT_URL.parse().unwrap()),
    )
    .build()
    .unwrap()
}

fn invoke(
    window: &WebviewWindow<MockRuntime>,
    page: &str,
    command: &str,
    body: serde_json::Value,
) -> Result<InvokeResponseBody, serde_json::Value> {
    get_ipc_response(
        window,
        InvokeRequest {
            cmd: command.into(),
            callback: CallbackFn(0),
            error: CallbackFn(1),
            url: page.parse().unwrap(),
            body: InvokeBody::Json(body),
            headers: tauri::http::HeaderMap::default(),
            invoke_key: INVOKE_KEY.into(),
        },
    )
}

fn notify_body(id: u32) -> serde_json::Value {
    serde_json::json!({ "request": { "id": id, "title": "Alice", "body": "Hello" } })
}

#[test]
fn slack_client_may_notify() {
    let (app, sink) = build_app();
    let window = open_window(&app, MAIN_WINDOW_LABEL);

    let response = invoke(&window, SLACK_PAGE, "notify", notify_body(5));

    assert!(response.is_ok(), "{response:?}");
    assert_eq!(
        *sink.shown.lock().unwrap(),
        vec![NativeNotification {
            id: 1,
            title: "Alice".to_owned(),
            body: "Hello".to_owned(),
        }]
    );
}

#[test]
fn other_origins_may_not_notify() {
    let (app, sink) = build_app();
    let window = open_window(&app, MAIN_WINDOW_LABEL);

    for page in [SIGN_IN_PAGE, FOREIGN_PAGE] {
        let response = invoke(&window, page, "notify", notify_body(1));
        assert!(response.is_err(), "{page}");
    }
    assert!(sink.shown.lock().unwrap().is_empty());
}

#[test]
fn popup_windows_may_not_notify() {
    let (app, sink) = build_app();
    let popup = open_window(&app, POPUP_LABEL);

    let response = invoke(&popup, SLACK_PAGE, "notify", notify_body(1));

    assert!(response.is_err());
    assert!(sink.shown.lock().unwrap().is_empty());
}

#[test]
fn invalid_notifications_are_rejected_with_a_message() {
    let (app, sink) = build_app();
    let window = open_window(&app, MAIN_WINDOW_LABEL);

    let response = invoke(&window, SLACK_PAGE, "notify", notify_body(0));

    assert_eq!(
        response.unwrap_err(),
        serde_json::json!("invalid notification: the identifier is zero")
    );
    assert!(sink.shown.lock().unwrap().is_empty());
}

#[test]
fn slack_client_may_drag_the_window() {
    let (app, _) = build_app();
    let window = open_window(&app, MAIN_WINDOW_LABEL);

    let response = invoke(
        &window,
        SLACK_PAGE,
        "plugin:window|start_dragging",
        serde_json::json!({ "label": MAIN_WINDOW_LABEL }),
    );

    assert!(response.is_ok(), "{response:?}");
}

#[test]
fn slack_client_may_not_call_other_window_commands() {
    let (app, _) = build_app();
    let window = open_window(&app, MAIN_WINDOW_LABEL);

    for command in [
        "plugin:window|close",
        "plugin:window|set_title",
        "plugin:webview|create_webview_window",
        "plugin:event|emit",
    ] {
        let response = invoke(&window, SLACK_PAGE, command, serde_json::json!({}));
        assert!(response.is_err(), "{command}");
    }
}

#[test]
fn slack_client_may_only_query_the_notification_permission_of_the_plugin() {
    let (app, _) = build_app();
    let window = open_window(&app, MAIN_WINDOW_LABEL);

    let query = invoke(
        &window,
        SLACK_PAGE,
        "plugin:notification|is_permission_granted",
        serde_json::json!({}),
    );
    let notify = invoke(
        &window,
        SLACK_PAGE,
        "plugin:notification|notify",
        serde_json::json!({ "options": { "title": "Alice" } }),
    );

    assert!(query.is_ok(), "{query:?}");
    assert!(notify.is_err());
}

/// Bundled builds treat every page under a `build.frontendDist` URL as the application's own
/// local frontend, so the remote-only `slack-remote` capability would not apply to the Slack
/// client and Tauri would reject all of its IPC calls. `cargo test` builds with `cfg(dev)`, where
/// Tauri reads `build.devUrl` instead, so the other tests cannot detect such a configuration.
#[test]
fn the_configuration_declares_no_remote_frontend() {
    let context: tauri::Context<MockRuntime> = tauri::generate_context!(test = true);

    let build = &context.config().build;

    assert!(
        !matches!(build.frontend_dist, Some(FrontendDist::Url(_))),
        "build.frontendDist must not be a URL"
    );
    assert!(build.dev_url.is_none(), "build.devUrl must not be set");
}
