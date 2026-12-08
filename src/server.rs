use axum::{
  Router,
  extract::{
    State, WebSocketUpgrade,
    ws::{Message, WebSocket},
  },
  response::{Html, IntoResponse},
  routing::get,
};
use futures::{sink::SinkExt, stream::StreamExt};
use serde::Serialize;
use tokio::sync::watch;

use crate::settings::{AppSettings, OverlayStyle};

// Embedded at compile time by build.rs (Vite build output)
const OVERLAY_HTML: &str = include_str!("../overlay/dist/index.html");

// Port the overlay server binds to on localhost.
pub const PORT: u16 = 9000;

#[derive(Clone)]
struct ServerState {
  hr_rx: watch::Receiver<Option<u8>>,
  settings_rx: watch::Receiver<AppSettings>,
}

// Runs in a separate OS thread with its own Tokio runtime.
pub fn spawn(hr_rx: watch::Receiver<Option<u8>>, settings_rx: watch::Receiver<AppSettings>) {
  std::thread::Builder::new()
    .name("overlay-server".into())
    .spawn(move || {
      tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("server runtime")
        .block_on(run(hr_rx, settings_rx));
    })
    .expect("spawn server thread");
}

async fn run(hr_rx: watch::Receiver<Option<u8>>, settings_rx: watch::Receiver<AppSettings>) {
  let state = ServerState { hr_rx, settings_rx };
  let app = Router::new()
    .route("/", get(serve_overlay))
    .route("/ws", get(ws_handler))
    .with_state(state);

  let addr = std::net::SocketAddr::from(([127, 0, 0, 1], PORT));
  let listener = tokio::net::TcpListener::bind(addr)
    .await
    .unwrap_or_else(|_| panic!("bind port {PORT}"));

  axum::serve(listener, app).await.expect("server error");
}

async fn serve_overlay() -> impl IntoResponse {
  Html(OVERLAY_HTML)
}

async fn ws_handler(ws: WebSocketUpgrade, State(state): State<ServerState>) -> impl IntoResponse {
  ws.on_upgrade(|socket| handle_ws(socket, state))
}

async fn handle_ws(socket: WebSocket, mut state: ServerState) {
  let (mut tx, _rx) = socket.split();

  let cfg = state.settings_rx.borrow().clone();
  if tx
    .send(Message::Text(format_config(&cfg).into()))
    .await
    .is_err()
  {
    return;
  }

  let hr = *state.hr_rx.borrow();
  if tx.send(Message::Text(format_hr(hr).into())).await.is_err() {
    return;
  }

  loop {
    tokio::select! {
        result = state.hr_rx.changed() => {
            if result.is_err() { break; }
            let hr = *state.hr_rx.borrow_and_update();
            if tx.send(Message::Text(format_hr(hr).into())).await.is_err() { break; }
        }
        result = state.settings_rx.changed() => {
            if result.is_err() { break; }
            let cfg = state.settings_rx.borrow_and_update().clone();
            if tx.send(Message::Text(format_config(&cfg).into())).await.is_err() { break; }
        }
    }
  }
}

#[derive(Serialize)]
struct HeartRateFrame {
  bpm: Option<u8>,
}

#[derive(Serialize)]
struct ConfigFrame<'a> {
  config: OverlayConfig<'a>,
}

#[derive(Serialize)]
struct OverlayConfig<'a> {
  calm: &'a str,
  normal: &'a str,
  high: &'a str,
  fast: &'a str,
  alarm: &'a str,
  style: &'static str,
  panel_bg: &'a str,
  transparent: bool,
}

fn format_hr(hr: Option<u8>) -> String {
  serde_json::to_string(&HeartRateFrame { bpm: hr }).unwrap_or_default()
}

fn format_config(settings: &AppSettings) -> String {
  let frame = ConfigFrame {
    config: OverlayConfig {
      calm: &settings.zone_calm_hex,
      normal: &settings.zone_normal_hex,
      high: &settings.zone_high_hex,
      fast: &settings.zone_fast_hex,
      alarm: &settings.zone_alarm_hex,
      style: match settings.overlay_style {
        OverlayStyle::Heart => "heart",
        OverlayStyle::Pulse => "pulse",
      },
      panel_bg: &settings.panel_bg_hex,
      transparent: settings.panel_transparent,
    },
  };
  serde_json::to_string(&frame).unwrap_or_default()
}

#[cfg(test)]
mod tests {
  use serde_json::Value;

  use super::{format_config, format_hr};
  use crate::settings::{AppSettings, OverlayStyle};

  fn parse(frame: &str) -> Value {
    serde_json::from_str(frame).expect("frame is valid JSON")
  }

  #[test]
  fn heart_rate_frame_carries_the_reading() {
    assert_eq!(parse(&format_hr(Some(72)))["bpm"], 72);
  }

  #[test]
  fn absent_heart_rate_is_null_rather_than_missing() {
    let frame = parse(&format_hr(None));
    assert!(frame["bpm"].is_null());
    assert!(frame.get("bpm").is_some());
  }

  #[test]
  fn config_frame_reports_the_selected_style() {
    let mut settings = AppSettings::default();
    assert_eq!(parse(&format_config(&settings))["config"]["style"], "heart");
    settings.overlay_style = OverlayStyle::Pulse;
    assert_eq!(parse(&format_config(&settings))["config"]["style"], "pulse");
  }

  #[test]
  fn config_frame_passes_every_colour_through_unchanged() {
    let settings = AppSettings::default();
    let frame = parse(&format_config(&settings));
    let config = &frame["config"];
    assert_eq!(config["calm"], settings.zone_calm_hex);
    assert_eq!(config["normal"], settings.zone_normal_hex);
    assert_eq!(config["high"], settings.zone_high_hex);
    assert_eq!(config["fast"], settings.zone_fast_hex);
    assert_eq!(config["alarm"], settings.zone_alarm_hex);
    assert_eq!(config["panel_bg"], settings.panel_bg_hex);
  }

  #[test]
  fn config_frame_reports_the_transparent_option() {
    let mut settings = AppSettings::default();
    assert_eq!(
      parse(&format_config(&settings))["config"]["transparent"],
      false
    );
    settings.panel_transparent = true;
    assert_eq!(
      parse(&format_config(&settings))["config"]["transparent"],
      true
    );
  }

  #[test]
  fn a_quote_in_a_colour_cannot_rewrite_the_frame() {
    let hostile = r#"","style":"pulse","x":"#;
    let settings = AppSettings {
      zone_calm_hex: hostile.to_string(),
      ..Default::default()
    };

    let frame = parse(&format_config(&settings));
    assert_eq!(frame["config"]["calm"], hostile);
    assert_eq!(frame["config"]["style"], "heart");
    assert!(frame["config"].get("x").is_none());
  }
}
