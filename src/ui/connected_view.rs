use iced::widget::{Space, button, column, container, row, text};
use iced::{Alignment, Element, Length};

use super::{helpers, style};
use crate::App;
use crate::settings::{ZoneKind, parse_hex_color};
use crate::types::Message;

// Upper BPM bound of each zone, anything above is Alarm. Keep in sync with the range
// labels in settings_view.rs and with overlay/src/zones.ts.
fn current_zone(bpm: u8) -> ZoneKind {
  [
    (64, ZoneKind::Calm),
    (80, ZoneKind::Normal),
    (100, ZoneKind::High),
    (130, ZoneKind::Fast),
  ]
  .into_iter()
  .find(|&(max, _)| bpm <= max)
  .map_or(ZoneKind::Alarm, |(_, zone)| zone)
}

fn zone_label(zone: ZoneKind, lang: &crate::i18n::Strings) -> &str {
  match zone {
    ZoneKind::Calm => lang.zone_calm,
    ZoneKind::Normal => lang.zone_normal,
    ZoneKind::High => lang.zone_high,
    ZoneKind::Fast => lang.zone_fast,
    ZoneKind::Alarm => lang.zone_alarm,
  }
}

pub fn connected_view(app: &App) -> Element<'_, Message> {
  let lang = app.lang;
  let settings = &app.settings;
  let device_name = app.connected_name.as_deref().unwrap_or(lang.unknown_device);

  let (hr_str, zone_col, badge_label) = if let Some(bpm) = app.heart_rate {
    let zone = current_zone(bpm);
    let color = parse_hex_color(settings.zone_hex(zone));
    (format!("{bpm}"), color, zone_label(zone, lang))
  } else {
    let idle = parse_hex_color(settings.zone_hex(ZoneKind::Calm));
    ("--".to_string(), idle, "---")
  };

  let header = row![
    column![
      text(device_name).size(14.0).color(style::TEXT),
      text(&app.status).size(11.0).color(style::TEXT_DIM),
    ]
    .spacing(2)
    .width(Length::Fill),
    button(text(lang.btn_settings).size(12.5))
      .style(style::btn_ghost)
      .on_press(Message::OpenSettings)
      .padding([7, 14]),
  ]
  .align_y(Alignment::Center);

  let hr_card = container(
    column![
      row![
        text("♥").size(44.0).color(zone_col),
        text(hr_str).size(80.0).color(zone_col),
      ]
      .spacing(8)
      .align_y(Alignment::Center),
      text(lang.bpm).size(11.5).color(style::TEXT_DIM),
      Space::new().height(6.0),
      helpers::zone_badge(badge_label, zone_col),
    ]
    .spacing(4)
    .align_x(Alignment::Center),
  )
  .style(style::card)
  .padding([26, 40])
  .align_x(Alignment::Center)
  .width(Length::Fill);

  let content = column![
    header,
    Space::new().height(14.0),
    hr_card,
    Space::new().height(14.0),
    button(text(lang.btn_disconnect).size(13.0))
      .style(style::btn_ghost)
      .on_press(Message::Disconnect)
      .padding([9, 18]),
  ]
  .padding(18)
  .spacing(0);

  container(content)
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}
