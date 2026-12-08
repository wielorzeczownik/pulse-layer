use iced::theme::Palette;
use iced::widget::{button, container, text_input};
use iced::{Background, Border, Color, Theme};
use iced_aw::style::Status as CpStatus;
use iced_aw::style::color_picker::Style as CpStyle;

// One cool neutral ramp, darkest to lightest. Every text color below passes 4.5:1 on
// every surface it sits on (the tightest pair, TEXT_DIM on SURFACE, is 4.6:1).
const SUNKEN: Color = Color::from_rgb(0.085, 0.085, 0.105);
const WINDOW: Color = Color::from_rgb(0.115, 0.115, 0.14);
const SURFACE: Color = Color::from_rgb(0.155, 0.155, 0.185);
const BORDER: Color = Color::from_rgba(1.0, 1.0, 1.0, 0.08);
const BORDER_HOVER: Color = Color::from_rgba(1.0, 1.0, 1.0, 0.16);
pub const TEXT: Color = Color::from_rgb(0.92, 0.92, 0.95);
pub const TEXT_MUTED: Color = Color::from_rgb(0.72, 0.72, 0.77);
pub const TEXT_DIM: Color = Color::from_rgb(0.56, 0.56, 0.62);

// White text on every accent state passes 4.5:1.
const ACCENT: Color = Color::from_rgb(0.30, 0.38, 0.80);
const ACCENT_HOVER: Color = Color::from_rgb(0.34, 0.43, 0.86);
const ACCENT_PRESSED: Color = Color::from_rgb(0.26, 0.33, 0.72);

// Two radii: small for controls and badges, larger for the surfaces that hold them.
pub const CONTROL_RADIUS: f32 = 6.0;
const SURFACE_RADIUS: f32 = 10.0;

pub fn theme() -> Theme {
  Theme::custom(
    "PulseLayer",
    Palette {
      background: WINDOW,
      text: TEXT,
      primary: ACCENT,
      ..Palette::DARK
    },
  )
}

// Full-width strip for the update notice, one step above the window.
pub fn bar(_theme: &Theme) -> container::Style {
  container::Style {
    background: Some(Background::Color(SURFACE)),
    ..Default::default()
  }
}

pub fn card(_theme: &Theme) -> container::Style {
  container::Style {
    background: Some(Background::Color(SURFACE)),
    border: Border {
      color: BORDER,
      width: 1.0,
      radius: SURFACE_RADIUS.into(),
    },
    ..Default::default()
  }
}

pub fn btn_primary(_theme: &Theme, status: button::Status) -> button::Style {
  let bg = match status {
    button::Status::Hovered => ACCENT_HOVER,
    button::Status::Pressed => ACCENT_PRESSED,
    button::Status::Disabled => ACCENT.scale_alpha(0.38),
    button::Status::Active => ACCENT,
  };
  button::Style {
    background: Some(Background::Color(bg)),
    text_color: Color::WHITE,
    border: Border {
      radius: CONTROL_RADIUS.into(),
      ..Default::default()
    },
    ..Default::default()
  }
}

pub fn btn_ghost(_theme: &Theme, status: button::Status) -> button::Style {
  let (fill, text_color) = match status {
    button::Status::Hovered => (0.10, TEXT),
    button::Status::Pressed => (0.18, TEXT),
    button::Status::Disabled => (0.02, TEXT_DIM),
    button::Status::Active => (0.04, TEXT),
  };
  button::Style {
    background: Some(Background::Color(Color::WHITE.scale_alpha(fill))),
    text_color,
    border: Border {
      color: BORDER,
      width: 1.0,
      radius: CONTROL_RADIUS.into(),
    },
    ..Default::default()
  }
}

// iced_aw only exposes the frame and the bar outlines; the buttons and labels inside
// follow the theme palette set in theme().
pub fn color_picker(_theme: &Theme, status: CpStatus) -> CpStyle {
  CpStyle {
    background: Background::Color(SURFACE),
    border_radius: SURFACE_RADIUS,
    border_width: 1.0,
    border_color: BORDER_HOVER,
    bar_border_radius: CONTROL_RADIUS,
    bar_border_width: 1.0,
    bar_border_color: if status == CpStatus::Focused {
      ACCENT
    } else {
      BORDER
    },
  }
}

pub fn text_input_field(_theme: &Theme, status: text_input::Status) -> text_input::Style {
  let border_color = match status {
    text_input::Status::Focused { .. } => ACCENT,
    text_input::Status::Hovered => BORDER_HOVER,
    _ => BORDER,
  };
  text_input::Style {
    background: Background::Color(SUNKEN),
    border: Border {
      color: border_color,
      width: 1.0,
      radius: CONTROL_RADIUS.into(),
    },
    icon: TEXT_DIM,
    placeholder: TEXT_DIM,
    value: TEXT,
    selection: ACCENT.scale_alpha(0.35),
  }
}

// Clickable color swatch that opens a picker; the border brightens on hover.
pub fn swatch(color: Color) -> impl Fn(&Theme, button::Status) -> button::Style {
  move |_theme, status| button::Style {
    background: Some(Background::Color(color)),
    border: Border {
      color: color.scale_alpha(if status == button::Status::Hovered {
        0.80
      } else {
        0.45
      }),
      width: 2.0,
      radius: CONTROL_RADIUS.into(),
    },
    ..Default::default()
  }
}
