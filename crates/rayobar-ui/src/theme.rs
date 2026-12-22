//! System appearance chooses a neutral palette instead of inheriting the
//! default widget accent. Keep color for command safety warnings.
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
    Some(Theme::custom("RayoBar", p))
}

#[test]
fn all_appearances_use_monochrome_controls() {
    use iced::theme::Mode;
    for choice in [Choice::Dark, Choice::Light, Choice::System] {
        for mode in [Mode::Dark, Mode::Light] {
            let theme = selected(choice, mode).unwrap();
            let p = theme.palette();
            for color in [p.primary, p.text, p.background] {
                assert_eq!(color.r, color.g);
                assert_eq!(color.g, color.b);
            }
            assert_eq!(
                theme.extended_palette().is_dark,
                choice == Choice::Dark || choice == Choice::System && mode == Mode::Dark
            );
        }
    }
}
