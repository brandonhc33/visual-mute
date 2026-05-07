// SPDX-License-Identifier: MIT

use crate::config::Config;
use cosmic::cosmic_config::{self, CosmicConfigEntry};
use cosmic::iced::{Color, Length, Subscription, time, window::Id};
use cosmic::prelude::*;
use cosmic::{theme, widget};
use std::process::Command;
use std::time::Duration;

const MIC_ON_ICON: &[u8] = include_bytes!("../resources/icons/mic-on.svg");
const MIC_MUTED_ICON: &[u8] = include_bytes!("../resources/icons/mic-muted.svg");

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum MicState {
    Active,
    Muted,
    #[default]
    Unknown,
}

/// The application model stores app-specific state used to describe its interface and
/// drive its logic.
#[derive(Default)]
pub struct AppModel {
    /// Application state which is managed by the COSMIC runtime.
    core: cosmic::Core,
    /// Configuration data that persists between application runs.
    config: Config,
    /// Current system microphone mute state.
    mic_state: MicState,
}

/// Messages emitted by the application and its widgets.
#[derive(Debug, Clone)]
pub enum Message {
    PopupClosed,
    RefreshMicrophoneState,
    MicrophoneStateChanged(MicState),
    ToggleMicrophoneMute,
    Surface(cosmic::surface::Action),
    UpdateConfig(Config),
}

/// Create a COSMIC application from the app model
impl cosmic::Application for AppModel {
    /// The async executor that will be used to run your application's commands.
    type Executor = cosmic::executor::Default;

    /// Data that your application receives to its init method.
    type Flags = ();

    /// Messages which the application and its widgets will emit.
    type Message = Message;

    /// Unique identifier in RDNN (reverse domain name notation) format.
    const APP_ID: &'static str = "com.github.brandonhc33.visual-mute";

    fn core(&self) -> &cosmic::Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut cosmic::Core {
        &mut self.core
    }

    /// Initializes the application with any given flags and startup commands.
    fn init(
        core: cosmic::Core,
        _flags: Self::Flags,
    ) -> (Self, Task<cosmic::Action<Self::Message>>) {
        // Construct the app model with the runtime's core.
        let app = AppModel {
            core,
            mic_state: get_microphone_state(),
            config: cosmic_config::Config::new(Self::APP_ID, Config::VERSION)
                .map(|context| match Config::get_entry(&context) {
                    Ok(config) => config,
                    Err((_errors, config)) => {
                        // for why in errors {
                        //     tracing::error!(%why, "error loading app config");
                        // }

                        config
                    }
                })
                .unwrap_or_default(),
        };

        (app, Task::none())
    }

    fn on_close_requested(&self, _id: Id) -> Option<Message> {
        Some(Message::PopupClosed)
    }

    /// Describes the interface based on the current state of the application model.
    ///
    /// The applet's button in the panel will be drawn using the main view method.
    fn view(&self) -> Element<'_, Self::Message> {
        let label = mic_state_label(self.mic_state);
        let color = mic_state_color(self.mic_state);
        let suggested = self.core.applet.suggested_size(true);
        let (padding_major, padding_minor) = self.core.applet.suggested_padding(true);
        let vertical_padding = if self.core.applet.is_horizontal() {
            padding_minor
        } else {
            padding_major
        };
        let button_width = f32::from(suggested.0) + 10.0;
        let button_height = f32::from(suggested.1 + 2 * vertical_padding);
        let icon = widget::icon(mic_state_icon(self.mic_state))
            .class(theme::Svg::custom(move |_| {
                cosmic::iced::widget::svg::Style { color: Some(color) }
            }))
            .width(Length::Fixed(f32::from(suggested.0)))
            .height(Length::Fixed(f32::from(suggested.1)));

        let button = widget::button::custom(widget::layer_container(icon).center(Length::Fill))
            .width(Length::Fixed(button_width))
            .height(Length::Fixed(button_height))
            .padding(0)
            .class(theme::Button::AppletIcon)
            .on_press(Message::ToggleMicrophoneMute);

        self.core
            .applet
            .applet_tooltip(
                button,
                label,
                false,
                Message::Surface,
                self.core.main_window_id(),
            )
            .into()
    }

    /// The applet does not open a popup, but the template's trait still allows one.
    fn view_window(&self, _id: Id) -> Element<'_, Self::Message> {
        widget::container(widget::text(mic_state_label(self.mic_state))).into()
    }

    /// Register subscriptions for this application.
    ///
    /// Subscriptions are long-lived async tasks running in the background which
    /// emit messages to the application through a channel. They may be conditionally
    /// activated by selectively appending to the subscription batch, and will
    /// continue to execute for the duration that they remain in the batch.
    fn subscription(&self) -> Subscription<Self::Message> {
        Subscription::batch(vec![
            time::every(Duration::from_millis(500)).map(|_| Message::RefreshMicrophoneState),
            // Watch for application configuration changes.
            self.core()
                .watch_config::<Config>(Self::APP_ID)
                .map(|update| {
                    // for why in update.errors {
                    //     tracing::error!(?why, "app config error");
                    // }

                    Message::UpdateConfig(update.config)
                }),
        ])
    }

    /// Handles messages emitted by the application and its widgets.
    ///
    /// Tasks may be returned for asynchronous execution of code in the background
    /// on the application's async runtime. The application will not exit until all
    /// tasks are finished.
    fn update(&mut self, message: Self::Message) -> Task<cosmic::Action<Self::Message>> {
        match message {
            Message::RefreshMicrophoneState => {
                return cosmic::task::future(async {
                    Message::MicrophoneStateChanged(get_microphone_state())
                });
            }
            Message::MicrophoneStateChanged(state) => {
                self.mic_state = state;
            }
            Message::ToggleMicrophoneMute => {
                return cosmic::task::future(async {
                    if let Err(why) = toggle_microphone_mute() {
                        eprintln!("visual-mute-applet: no se pudo alternar el microfono: {why}");
                    }

                    Message::MicrophoneStateChanged(get_microphone_state())
                });
            }
            Message::Surface(action) => {
                return cosmic::task::message(cosmic::Action::Cosmic(
                    cosmic::app::Action::Surface(action),
                ));
            }
            Message::UpdateConfig(config) => {
                self.config = config;
            }
            Message::PopupClosed => {}
        }
        Task::none()
    }

    fn style(&self) -> Option<cosmic::iced::theme::Style> {
        Some(cosmic::applet::style())
    }
}

fn get_microphone_state() -> MicState {
    match read_microphone_state() {
        Ok(state) => state,
        Err(why) => {
            eprintln!("visual-mute-applet: no se pudo leer el estado del microfono: {why}");
            MicState::Unknown
        }
    }
}

fn read_microphone_state() -> Result<MicState, String> {
    let output = Command::new("pactl")
        .args(["get-source-mute", "@DEFAULT_SOURCE@"])
        .output()
        .map_err(|err| format!("pactl get-source-mute fallo: {err}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_owned();
        return Err(if stderr.is_empty() {
            format!("pactl termino con estado {}", output.status)
        } else {
            format!("pactl termino con estado {}: {stderr}", output.status)
        });
    }

    parse_microphone_state(&String::from_utf8_lossy(&output.stdout))
}

fn parse_microphone_state(output: &str) -> Result<MicState, String> {
    let normalized = output.trim().to_lowercase();

    if normalized.contains("yes") || normalized.contains("si") || normalized.contains("sí") {
        Ok(MicState::Muted)
    } else if normalized.contains("no") {
        Ok(MicState::Active)
    } else {
        Err(format!("salida inesperada de pactl: {normalized:?}"))
    }
}

fn toggle_microphone_mute() -> Result<(), String> {
    let output = Command::new("pactl")
        .args(["set-source-mute", "@DEFAULT_SOURCE@", "toggle"])
        .output()
        .map_err(|err| format!("pactl set-source-mute fallo: {err}"))?;

    if output.status.success() {
        Ok(())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_owned();
        Err(if stderr.is_empty() {
            format!("pactl termino con estado {}", output.status)
        } else {
            format!("pactl termino con estado {}: {stderr}", output.status)
        })
    }
}

fn mic_state_label(state: MicState) -> &'static str {
    match state {
        MicState::Active => "Micrófono activo",
        MicState::Muted => "Micrófono muteado",
        MicState::Unknown => "Estado del micrófono desconocido",
    }
}

fn mic_state_icon(state: MicState) -> widget::icon::Handle {
    let bytes = match state {
        MicState::Active => MIC_ON_ICON,
        MicState::Muted | MicState::Unknown => MIC_MUTED_ICON,
    };

    widget::icon::from_svg_bytes(bytes).symbolic(true)
}

fn mic_state_color(state: MicState) -> Color {
    match state {
        MicState::Active => Color::from_rgb(0.18, 0.70, 0.28),
        MicState::Muted => Color::from_rgb(0.90, 0.18, 0.22),
        MicState::Unknown => Color::from_rgb(0.55, 0.57, 0.60),
    }
}
