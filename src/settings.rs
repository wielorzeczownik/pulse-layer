use iced::Color;
use serde::{Deserialize, Serialize};

pub fn color_to_hex(color: iced::Color) -> String {
  let [red, green, blue, _alpha] = color.into_rgba8();
  format!("#{red:02X}{green:02X}{blue:02X}")
}

const FALLBACK_COLOR: Color = Color {
  r: 0.6,
  g: 0.6,
  b: 0.65,
  a: 1.0,
};

/// Parses "#RRGGBB" or "RRGGBB" into an iced Color. Falls back to gray on bad input.
pub fn parse_hex_color(hex: &str) -> Color {
  let trimmed = hex.trim_start_matches('#');
  if trimmed.len() == 6
    && trimmed.bytes().all(|byte| byte.is_ascii_hexdigit())
    && let (Ok(red), Ok(green), Ok(blue)) = (
      u8::from_str_radix(&trimmed[0..2], 16),
      u8::from_str_radix(&trimmed[2..4], 16),
      u8::from_str_radix(&trimmed[4..6], 16),
    )
  {
    return Color::from_rgb8(red, green, blue);
  }
  FALLBACK_COLOR
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
pub enum OverlayStyle {
  #[default]
  Heart,
  Pulse,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ZoneKind {
  Calm,
  Normal,
  High,
  Fast,
  Alarm,
}

// Colors are hex strings ("#RRGGBB") zone color applies to glyph, number, and badge.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
  pub zone_calm_hex: String,
  pub zone_normal_hex: String,
  pub zone_high_hex: String,
  pub zone_fast_hex: String,
  pub zone_alarm_hex: String,
  pub overlay_style: OverlayStyle,
  pub panel_bg_hex: String,
  // Defaulted so settings files saved before this field existed still load.
  #[serde(default)]
  pub panel_transparent: bool,
}

impl AppSettings {
  pub fn zone_hex(&self, zone: ZoneKind) -> &str {
    match zone {
      ZoneKind::Calm => &self.zone_calm_hex,
      ZoneKind::Normal => &self.zone_normal_hex,
      ZoneKind::High => &self.zone_high_hex,
      ZoneKind::Fast => &self.zone_fast_hex,
      ZoneKind::Alarm => &self.zone_alarm_hex,
    }
  }

  pub fn set_zone_hex(&mut self, zone: ZoneKind, hex: String) {
    match zone {
      ZoneKind::Calm => self.zone_calm_hex = hex,
      ZoneKind::Normal => self.zone_normal_hex = hex,
      ZoneKind::High => self.zone_high_hex = hex,
      ZoneKind::Fast => self.zone_fast_hex = hex,
      ZoneKind::Alarm => self.zone_alarm_hex = hex,
    }
  }
}

impl Default for AppSettings {
  fn default() -> Self {
    Self {
      zone_calm_hex: "#52C27A".to_string(),   // soft green
      zone_normal_hex: "#5B9BD5".to_string(), // calm blue
      zone_high_hex: "#E5B950".to_string(),   // warm amber
      zone_fast_hex: "#E07A30".to_string(),   // orange
      zone_alarm_hex: "#D94545".to_string(),  // red
      overlay_style: OverlayStyle::Heart,
      panel_bg_hex: "#0A0A12".to_string(),
      panel_transparent: false,
    }
  }
}

#[cfg(test)]
mod tests {
  use super::{AppSettings, FALLBACK_COLOR, ZoneKind, color_to_hex, parse_hex_color};

  const ZONES: [ZoneKind; 5] = [
    ZoneKind::Calm,
    ZoneKind::Normal,
    ZoneKind::High,
    ZoneKind::Fast,
    ZoneKind::Alarm,
  ];

  #[test]
  fn hex_survives_a_parse_and_format_round_trip() {
    for hex in ["#52C27A", "#000000", "#FFFFFF", "#0A0A12"] {
      assert_eq!(color_to_hex(parse_hex_color(hex)), hex);
    }
  }

  #[test]
  fn the_leading_hash_is_optional() {
    assert_eq!(parse_hex_color("52C27A"), parse_hex_color("#52C27A"));
  }

  #[test]
  fn lower_case_digits_parse_the_same_as_upper_case() {
    assert_eq!(parse_hex_color("#abcdef"), parse_hex_color("#ABCDEF"));
  }

  #[test]
  fn malformed_input_falls_back_instead_of_panicking() {
    // "€abc" is six bytes but four characters: slicing it by byte index would
    // split the euro sign and panic.
    for hex in ["", "#", "12345", "1234567", "#GGGGGG", "€abc", "#€abc"] {
      assert_eq!(parse_hex_color(hex), FALLBACK_COLOR);
    }
  }

  #[test]
  fn each_zone_reads_back_the_value_it_was_given() {
    let mut settings = AppSettings::default();
    for (index, zone) in ZONES.into_iter().enumerate() {
      settings.set_zone_hex(zone, format!("#00000{index}"));
    }
    for (index, zone) in ZONES.into_iter().enumerate() {
      assert_eq!(settings.zone_hex(zone), format!("#00000{index}"));
    }
  }

  #[test]
  fn settings_saved_before_the_transparent_option_still_load() {
    let old = r##"{"zone_calm_hex":"#2D352D","zone_normal_hex":"#3C7B98","zone_high_hex":"#E5B9B0",
      "zone_fast_hex":"#E09230","zone_alarm_hex":"#D94545","overlay_style":"Heart","panel_bg_hex":"#000000"}"##;
    let settings: AppSettings = serde_json::from_str(old).expect("old settings parse");
    assert_eq!(settings.zone_calm_hex, "#2D352D");
    assert!(!settings.panel_transparent);
  }

  #[test]
  fn defaults_are_all_parseable_colours() {
    let settings = AppSettings::default();
    for zone in ZONES {
      assert_ne!(parse_hex_color(settings.zone_hex(zone)), FALLBACK_COLOR);
    }
    assert_ne!(parse_hex_color(&settings.panel_bg_hex), FALLBACK_COLOR);
  }
}
