//! Keep manual palettes in TOML. System mode delegates appearance and changes
//! to iced. The launcher has no required transition animations.
use iced::{Color, Theme};
use rayobar_core::config::Theme as Choice;
pub fn selected(choice: Choice) -> Option<Theme> {
    let (base, raw) = match choice {
        Choice::System => return None,
        Choice::Light => (
            Theme::Light,
            include_str!("../../../assets/themes/light.toml"),
        ),
        Choice::Dark => (
            Theme::Dark,
            include_str!("../../../assets/themes/dark.toml"),
        ),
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
    Some(Theme::custom("RayoBar", p))
}

#[test]
fn palettes_parse() {
    for choice in [Choice::Dark, Choice::Light] {
        assert!(selected(choice).is_some())
    }
}
