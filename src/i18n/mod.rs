pub mod en;
pub mod pl;

pub struct Strings {
  // App
  pub app_title: &'static str,

  // Scan view
  pub scan_start: &'static str,
  pub scan_stop: &'static str,
  pub scan_searching: &'static str,
  pub btn_connect: &'static str,
  pub devices_found: &'static str,

  // Connected view
  pub unknown_device: &'static str,
  pub zone_calm: &'static str,
  pub zone_normal: &'static str,
  pub zone_high: &'static str,
  pub zone_fast: &'static str,
  pub zone_alarm: &'static str,
  pub bpm: &'static str,
  pub btn_disconnect: &'static str,

  // Settings view
  pub settings_title: &'static str,
  pub btn_settings: &'static str,
  pub btn_close: &'static str,
  pub label_bg: &'static str,
  pub label_transparent: &'static str,
  pub label_indicator_color: &'static str,
  pub label_style: &'static str,
  pub style_heart: &'static str,
  pub style_pulse: &'static str,
  pub label_preview: &'static str,
  pub hex_placeholder: &'static str,

  // Status messages
  pub status_initial: &'static str,
  pub status_scanning: &'static str,
  pub status_stopped: &'static str,
  pub status_connecting: &'static str,
  pub status_connected: &'static str,
  pub status_disconnecting: &'static str,
  pub status_disconnected: &'static str,
  pub err_permission: &'static str,
  pub err_no_adapter: &'static str,
  pub err_unavailable: &'static str,
  pub err_scan: &'static str,
  pub err_connect: &'static str,
  pub err_update: &'static str,
  pub update_available: &'static str,
  pub btn_update: &'static str,
  pub status_updating: &'static str,
  pub overlay_hint: &'static str,
}

pub fn for_locale(locale: &str) -> &'static Strings {
  let language = locale
    .split(['-', '_', '.'])
    .next()
    .unwrap_or_default()
    .to_ascii_lowercase();
  if language == "pl" { &pl::PL } else { &en::EN }
}

pub fn load() -> &'static Strings {
  for_locale(&sys_locale::get_locale().unwrap_or_default())
}

#[cfg(test)]
mod tests {
  use super::{en, for_locale, pl};

  #[test]
  fn polish_locales_select_polish_strings() {
    for locale in ["pl", "pl-PL", "pl_PL.UTF-8"] {
      assert!(std::ptr::eq(for_locale(locale), &raw const pl::PL));
    }
  }

  #[test]
  fn everything_else_falls_back_to_english() {
    for locale in ["en-US", "de-DE", "", "polski"] {
      assert!(std::ptr::eq(for_locale(locale), &raw const en::EN));
    }
  }
}
