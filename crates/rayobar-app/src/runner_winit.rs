//! Reuse mapped desktop windows. On Wayland, winit implements set_visible as a no-op,
//! so release only the toplevel on hide while keeping the daemon and its data alive.
use crate::runtime::{self, Boot};
use iced::{
    Element, Task,
    window::{self, Id},
};
use rayobar_platform::window::winit_mode;
use rayobar_ui::{Bar, Effect, Message};

struct State {
    bar: Bar,
    window: Option<Id>,
    wayland: bool,
}

pub fn run(boot: Boot, wayland: bool) -> anyhow::Result<()> {
    iced::daemon(
        move || {
            let (bar, events) = boot.start();
            (
                State {
                    bar,
                    window: None,
                    wayland,
                },
                events,
            )
        },
        update,
        view,
    )
    .title(|_: &State, _| String::from("RayoBar"))
    .subscription(|_| {
        iced::Subscription::batch([
            rayobar_ui::subscription(),
            window::resize_events().map(|_| Message::Resized),
        ])
    })
    .theme(|s: &State, _| s.bar.theme.clone())
    .style(|_, theme| rayobar_ui::style(theme))
    .run()
    .map_err(|e| anyhow::anyhow!("window startup failed: {e}"))
}

fn view(s: &State, _: Id) -> Element<'_, Message> {
    rayobar_ui::view(&s.bar)
}

fn activate(id: Id, wayland: bool) -> Task<Message> {
    let focus = window::gain_focus(id).chain(runtime::focus());
    if wayland {
        return focus;
    }
    focus.chain(position(id, true))
}

fn position(id: Id, activate: bool) -> Task<Message> {
    window::raw_id::<Message>(id).then(move |raw| {
        Task::perform(
            async move {
                let _ = tokio::task::spawn_blocking(move || {
                    if winit_mode::position(raw, activate).is_err() {
                        tracing::warn!("Desktop denied window placement");
                    }
                })
                .await;
            },
            |_| (),
        )
        .discard()
    })
}

fn update(s: &mut State, message: Message) -> Task<Message> {
    if matches!(message, Message::Resized) {
        return if !s.wayland && s.bar.visible {
            s.window.map_or_else(Task::none, |id| position(id, false))
        } else {
            Task::none()
        };
    }
    let previous = s.bar.size();
    let effect = s.bar.update(message);
    let timer = if effect == Effect::Hide {
        runtime::idle(&s.bar)
    } else {
        Task::none()
    };
    let task = match effect {
        Effect::Trim => s.window.take().map_or_else(Task::none, window::close),
        Effect::Link(url) => runtime::browser(url),
        Effect::Launch(action, hit) => runtime::launch(action, hit),
        Effect::Quit => iced::exit(),
        Effect::Show => {
            if let Some(id) = s.window {
                window::set_mode(id, window::Mode::Windowed).chain(activate(id, s.wayland))
            } else {
                let (id, task) = window::open(winit_mode::settings(true, s.bar.size()));
                s.window = Some(id);
                let wayland = s.wayland;
                task.then(move |id| activate(id, wayland))
            }
        }
        Effect::Hide => match s.window {
            Some(id) if s.wayland => {
                s.window = None;
                window::close(id)
            }
            Some(id) => window::set_mode(id, window::Mode::Hidden),
            None => Task::none(),
        },
        Effect::Focus => runtime::focus(),
        Effect::CheckBlur(epoch) => runtime::check_blur(epoch),
        Effect::None => Task::none(),
    };
    let task = Task::batch([task, timer]);
    if previous != s.bar.size()
        && let Some(id) = s.window
    {
        return Task::batch([task, window::resize(id, s.bar.size())]);
    }
    task
}
