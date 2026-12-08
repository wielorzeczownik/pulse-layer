use std::sync::{Arc, Mutex};
use tokio::sync::{
  mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel},
  watch,
};

use iced::{Element, Subscription, Task};

use crate::ble;
use crate::config;
use crate::i18n;
use crate::i18n::Strings;
use crate::server;
use crate::server::PORT;
use crate::settings::AppSettings;
use crate::types::{BleCmd, BleError, BleEvent, DeviceInfo, Message};
use crate::ui;
use crate::update;
use cargo_packager_updater::Update;

#[derive(Debug, Clone, PartialEq)]
pub enum Screen {
  Scanning,
  Connected,
}

pub enum UpdateState {
  None,
  Available(Box<Update>),
  Installing(Box<Update>),
}

pub struct App {
  cmd_tx: UnboundedSender<BleCmd>,
  cmd_rx: Arc<Mutex<Option<UnboundedReceiver<BleCmd>>>>,
  evt_tx: UnboundedSender<BleEvent>,
  evt_rx: Arc<Mutex<Option<UnboundedReceiver<BleEvent>>>>,
  hr_tx: Arc<watch::Sender<Option<u8>>>,
  settings_tx: Arc<watch::Sender<AppSettings>>,

  pub lang: &'static Strings,
  pub screen: Screen,
  pub devices: Vec<DeviceInfo>,
  pub status: String,
  pub scanning: bool,
  pub connected_id: Option<String>,
  pub connected_name: Option<String>,
  pub heart_rate: Option<u8>,

  pub settings: AppSettings,
  pub settings_open: bool,
  pub color_picker_zone: Option<crate::settings::ZoneKind>,
  pub bg_picker_open: bool,

  pub update: UpdateState,
}

impl App {
  pub fn new() -> (Self, Task<Message>) {
    let (cmd_tx, cmd_rx) = unbounded_channel();
    let (evt_tx, evt_rx) = unbounded_channel();
    let (hr_tx, hr_rx) = watch::channel(None::<u8>);

    let loaded = config::load();
    let (settings_tx, settings_rx) = watch::channel(loaded.clone());

    server::spawn(hr_rx, settings_rx);

    let lang = i18n::load();

    let app = Self {
      cmd_tx,
      cmd_rx: Arc::new(Mutex::new(Some(cmd_rx))),
      evt_tx,
      evt_rx: Arc::new(Mutex::new(Some(evt_rx))),
      hr_tx: Arc::new(hr_tx),
      settings_tx: Arc::new(settings_tx),

      lang,
      screen: Screen::Scanning,
      devices: Vec::new(),
      status: format!(
        "{}  {} http://localhost:{}",
        lang.status_initial, lang.overlay_hint, PORT
      ),
      scanning: false,
      connected_id: None,
      connected_name: None,
      heart_rate: None,

      settings: loaded,
      settings_open: false,
      color_picker_zone: None,
      bg_picker_open: false,

      update: UpdateState::None,
    };

    let check = Task::perform(
      async {
        tokio::task::spawn_blocking(update::check)
          .await
          .ok()
          .flatten()
          .map(Box::new)
      },
      Message::UpdateFound,
    );
    (app, check)
  }

  pub fn title(&self) -> String {
    self.lang.app_title.to_string()
  }

  pub fn subscription(&self) -> Subscription<Message> {
    ble::ble_subscription(
      self.cmd_rx.clone(),
      self.evt_rx.clone(),
      self.evt_tx.clone(),
    )
  }

  pub fn update(&mut self, message: Message) -> Task<Message> {
    let lang = self.lang;
    match message {
      Message::StartScan => {
        let _ = self.cmd_tx.send(BleCmd::StartScan);
        self.scanning = true;
        self.status = lang.status_scanning.to_string();
      }
      Message::StopScan => {
        let _ = self.cmd_tx.send(BleCmd::StopScan);
        self.scanning = false;
        self.status = lang.status_stopped.to_string();
      }
      Message::ConnectSelected(id) => {
        let _ = self.cmd_tx.send(BleCmd::Connect(id));
        self.scanning = false;
        self.status = lang.status_connecting.to_string();
      }
      Message::Disconnect => {
        let _ = self.cmd_tx.send(BleCmd::Disconnect);
        self.status = lang.status_disconnecting.to_string();
      }
      Message::OpenSettings => {
        self.settings_open = true;
      }
      Message::CloseSettings => {
        self.settings_open = false;
        self.color_picker_zone = None;
        self.bg_picker_open = false;
      }
      Message::OpenColorPicker(zone) => {
        self.color_picker_zone = Some(zone);
        self.bg_picker_open = false;
      }
      Message::OpenBgPicker => {
        self.bg_picker_open = true;
        self.color_picker_zone = None;
      }
      Message::CloseColorPicker => {
        self.color_picker_zone = None;
        self.bg_picker_open = false;
      }
      Message::SetZoneHex(zone, hex) => {
        self.color_picker_zone = None;
        self.settings.set_zone_hex(zone, hex);
        self.save_settings();
      }
      Message::SetOverlayStyle(style) => {
        self.settings.overlay_style = style;
        self.save_settings();
      }
      Message::SetPanelBg(hex) => {
        self.bg_picker_open = false;
        self.settings.panel_bg_hex = hex;
        self.save_settings();
      }
      Message::SetPanelTransparent(transparent) => {
        self.settings.panel_transparent = transparent;
        self.save_settings();
      }
      Message::UpdateFound(_) | Message::InstallUpdate | Message::UpdateFailed(_) => {
        return self.on_update(message);
      }
      Message::BleEvent(event) => self.on_ble(event),
    }
    Task::none()
  }

  fn on_ble(&mut self, event: BleEvent) {
    let lang = self.lang;
    match event {
      BleEvent::ScanUpdate(list) => {
        self.devices = list;
      }
      BleEvent::Connected(id, name) => {
        self.connected_id = Some(id);
        self.connected_name = Some(name);
        self.scanning = false;
        self.screen = Screen::Connected;
        self.status = format!(
          "{}  {} http://localhost:{}",
          lang.status_connected, lang.overlay_hint, PORT
        );
      }
      BleEvent::Disconnected => {
        self.connected_id = None;
        self.connected_name = None;
        self.heart_rate = None;
        let _ = self.hr_tx.send(None);
        self.screen = Screen::Scanning;
        self.status = lang.status_disconnected.to_string();
      }
      BleEvent::HeartRate(hr) => {
        self.heart_rate = Some(hr);
        let _ = self.hr_tx.send(Some(hr));
      }
      BleEvent::Error(err) => {
        self.status = match err {
          BleError::Permission => lang.err_permission.to_string(),
          BleError::NoAdapter => lang.err_no_adapter.to_string(),
          BleError::Unavailable(detail) => format!("{} ({detail})", lang.err_unavailable),
          BleError::Scan(detail) => {
            self.scanning = false;
            format!("{} ({detail})", lang.err_scan)
          }
          BleError::Connect(detail) => format!("{} ({detail})", lang.err_connect),
        };
      }
    }
  }

  fn save_settings(&self) {
    config::save(&self.settings);
    let _ = self.settings_tx.send(self.settings.clone());
  }

  fn on_update(&mut self, message: Message) -> Task<Message> {
    let lang = self.lang;
    let state = std::mem::replace(&mut self.update, UpdateState::None);
    match (message, state) {
      (Message::UpdateFound(Some(found)), _) => {
        self.update = UpdateState::Available(found);
      }
      (Message::InstallUpdate, UpdateState::Available(found)) => {
        self.status = lang.status_updating.to_string();
        let job = found.clone();
        self.update = UpdateState::Installing(found);
        return Task::perform(
          async move {
            tokio::task::spawn_blocking(move || update::install(&job))
              .await
              .map_err(|err| err.to_string())
              .and_then(|res| res)
          },
          |res| Message::UpdateFailed(res.err().unwrap_or_default()),
        );
      }
      (Message::UpdateFailed(err), UpdateState::Installing(found)) => {
        self.status = format!("{} ({err})", lang.err_update);
        self.update = UpdateState::Available(found);
      }
      (_, state) => self.update = state,
    }
    Task::none()
  }

  pub fn view(&self) -> Element<'_, Message> {
    let screen = if self.settings_open {
      ui::settings_view::settings_view(self)
    } else {
      match self.screen {
        Screen::Scanning => ui::scan_view::scan_view(self),
        Screen::Connected => ui::connected_view::connected_view(self),
      }
    };
    match ui::helpers::update_bar(self) {
      Some(bar) => iced::widget::column![bar, screen].into(),
      None => screen,
    }
  }
}
