//! Dark uses the Horizon terminal palette. System follows the desktop.
use iced::{Color, Theme};
use rayobar_core::config::Theme as Choice;
pub fn selected(choice: Choice, mode: iced::theme::Mode) -> Option<Theme> {
    let light = match choice {
        Choice::System => mode == iced::theme::Mode::Light,
        Choice::Light => true,
        Choice::Dark => false,
    };
    let (base, raw) = if light {
        (
            Theme::Light,
            include_str!("../../../assets/themes/light.toml"),
        )
    } else {
        (
            Theme::Dark,
            include_str!("../../../assets/themes/dark.toml"),
        )
    };
    let table = toml::from_str::<toml::Table>(raw).ok()?;
    let color = |k: &str| -> Option<Color> {
        let v = table.get(k)?.as_integer()?;
        Some(Color::from_rgb8((v >> 16) as u8, (v >> 8) as u8, v as u8))
    };
    let mut p = base.palette();
    p.background = color("background")?;
    p.primary = color("primary")?;
    p.text = color("text")?;
    if !light {
        p.success = color("success")?;
        p.warning = color("warning")?;
        p.danger = color("danger")?;
    }
    Some(Theme::custom(if light { "Light" } else { "Horizon" }, p))
}

pub const CYAN: Color = Color::from_rgb8(0x59, 0xe3, 0xe3);
pub const MAGENTA: Color = Color::from_rgb8(0xee, 0x64, 0xae);
pub const TEAL: Color = Color::from_rgb8(0x21, 0x90, 0xa4);

#[test]
fn horizon_is_default_and_system_follows_desktop() {
    use iced::theme::Mode;
    let default = rayobar_core::config::Config::parse("")
        .unwrap()
        .general
        .theme;
    let horizon = selected(default, Mode::Light).unwrap().palette();
    assert_eq!(horizon.background, Color::from_rgb8(28, 30, 38));
    assert_eq!(horizon.text, Color::from_rgb8(253, 240, 237));
    assert_eq!(horizon.primary, Color::from_rgb8(38, 187, 217));
    assert_eq!(
        selected(Choice::System, Mode::Dark).unwrap().palette(),
        horizon
    );
    assert_eq!(
        selected(Choice::System, Mode::Light).unwrap().palette(),
        selected(Choice::Light, Mode::Dark).unwrap().palette()
    );
}
