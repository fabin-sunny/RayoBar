//! Background mode leaves no invisible input region. Map on the active output on demand.
use crate::runtime::{self, Boot};
use iced::{Element, Task, window::Id};
use iced_layershell::{
    reexport::{Anchor, KeyboardInteractivity, Layer, NewLayerShellSettings},
    settings::{LayerShellSettings, StartMode},
    to_layer_message,
};
use rayobar_ui::{Bar, Effect, Message};

#[to_layer_message(multi)]
#[derive(Debug, Clone)]
enum Event {
    Ui(Message),
}

struct State {
    bar: Bar,
    surface: Option<Id>,
}

pub fn run(boot: Boot) -> anyhow::Result<()> {
    iced_layershell::daemon(
        move || {
            let (bar, events) = boot.start();
            (State { bar, surface: None }, events.map(Event::Ui))
        },
        "rayobar",
        update,
        view,
    )
    .layer_settings(LayerShellSettings {
        start_mode: StartMode::Background,
        ..Default::default()
    })
    .subscription(|_| rayobar_ui::subscription().map(Event::Ui))
    .theme(|s: &State, _| s.bar.theme.clone())
    .style(|_, theme| rayobar_ui::style(theme))
    .run()
    .map_err(|e| anyhow::anyhow!("layer-shell startup failed: {e}"))
}

fn view(s: &State, _: Id) -> Element<'_, Event> {
    rayobar_ui::view(&s.bar).map(Event::Ui)
}

fn update(s: &mut State, event: Event) -> Task<Event> {
    let Event::Ui(message) = event else {
        return Task::none();
    };
    let previous = s.bar.size();
    let effect = s.bar.update(message);
    let current = s.bar.size();
    let size = (current.width as u32, current.height as u32);
    let timer = if effect == Effect::Hide {
        runtime::idle(&s.bar).map(Event::Ui)
    } else {
        Task::none()
    };
    let task = match effect {
        Effect::Trim => Task::none(),
        Effect::Link(url) => runtime::browser(url).map(Event::Ui),
        Effect::Launch(action, hit) => runtime::launch(action, hit).map(Event::Ui),
        Effect::Quit => iced::exit(),
        Effect::Show if s.surface.is_none() => {
            let (id, task) = Event::layershell_open(NewLayerShellSettings {
                layer: Layer::Overlay,
                anchor: Anchor::empty(),
                size: Some(size),
                margin: None,
                keyboard_interactivity: KeyboardInteractivity::OnDemand,
                ..Default::default()
            });
            s.surface = Some(id);
            task.chain(runtime::focus())
        }
        Effect::Hide => s
            .surface
            .take()
            .map_or_else(Task::none, |id| Task::done(Event::RemoveWindow(id))),
        Effect::Show | Effect::Focus => runtime::focus(),
        Effect::CheckBlur(epoch) => runtime::check_blur(epoch).map(Event::Ui),
        Effect::None => Task::none(),
    };
    let task = Task::batch([task, timer]);
    if previous != current
        && let Some(id) = s.surface
    {
        return Task::batch([task, Task::done(Event::SizeChange { id, size })]);
    }
    task
}
