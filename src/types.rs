use crate::settings::{OverlayStyle, ZoneKind};

#[derive(Debug, Clone)]
pub struct DeviceInfo {
  pub id: String,
  pub name: String,
  pub rssi: Option<i16>,
}

// Detail strings are the platform's own error text, shown after the localized message.
#[derive(Debug, Clone)]
pub enum BleError {
  Permission,
  NoAdapter,
  Unavailable(String),
  Scan(String),
  Connect(String),
}

#[derive(Debug, Clone)]
pub enum BleCmd {
  StartScan,
  StopScan,
  Connect(String),
  Disconnect,
}

#[derive(Debug, Clone)]
pub enum BleEvent {
  ScanUpdate(Vec<DeviceInfo>),
  Connected(String, String),
  Disconnected,
  HeartRate(u8),
  Error(BleError),
}

#[derive(Debug, Clone)]
pub enum Message {
  // Scan
  StartScan,
  StopScan,
  ConnectSelected(String),

  // Connected
  Disconnect,

  // Settings
  OpenSettings,
  CloseSettings,
  OpenColorPicker(ZoneKind),
  OpenBgPicker,
  CloseColorPicker,
  SetZoneHex(ZoneKind, String),
  SetOverlayStyle(OverlayStyle),
  SetPanelBg(String),
  SetPanelTransparent(bool),

  // BLE events
  BleEvent(BleEvent),

  // Self-update
  UpdateFound(Option<Box<cargo_packager_updater::Update>>),
  InstallUpdate,
  UpdateFailed(String),
}
