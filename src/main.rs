mod audio;
mod theme;

use audio::{AudioController, Stream};
use iced::{
    keyboard::{self, key::Named, Key},
    time,
    widget::{button, column, container, mouse_area, row, scrollable, slider, text, Space},
    Alignment, Element, Font, Length, Padding, Subscription, Task, Theme,
};
use std::time::Duration;
use tracing::warn;

const JBM: Font = Font::with_name("JetBrainsMono Nerd Font Mono");

fn main() -> iced::Result {
    tracing_subscriber::fmt()
        .with_env_filter("smix=debug")
        .init();

    iced::application("smix", Mixer::update, Mixer::view)
        .subscription(Mixer::subscription)
        .theme(Mixer::theme)
        .default_font(JBM)
        .run_with(Mixer::new)
}

struct Mixer {
    audio: Option<AudioController>,
    streams: Vec<Stream>,
    dragging: Option<u32>,
    error: Option<String>,
}

#[derive(Debug, Clone)]
enum Message {
    Tick,
    StreamsLoaded(Result<Vec<Stream>, String>),
    VolumeChanged(u32, f32),
    VolumeReleased(u32, f32),
    ResetVolume(u32),
    MuteToggled(u32),
    Exit,
}

impl Mixer {
    fn new() -> (Self, Task<Message>) {
        let (audio, error) = match AudioController::new() {
            Ok(a) => (Some(a), None),
            Err(e) => {
                warn!("Failed to connect to PulseAudio: {e}");
                (None, Some(e.to_string()))
            }
        };
        let mixer = Self {
            audio,
            streams: Vec::new(),
            dragging: None,
            error,
        };
        (mixer, Task::done(Message::Tick))
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Tick => {
                let result = self
                    .audio
                    .as_mut()
                    .map(|a| a.list_streams().map_err(|e| e.to_string()))
                    .unwrap_or(Ok(Vec::new()));
                Task::done(Message::StreamsLoaded(result))
            }

            Message::StreamsLoaded(Ok(mut streams)) => {
                // Don't overwrite the volume of the stream currently being dragged —
                // PA hasn't received the new value yet so it would snap the slider back.
                if let Some(drag_idx) = self.dragging {
                    if let Some(local) = self.streams.iter().find(|s| s.index == drag_idx) {
                        let local_vol = local.volume;
                        if let Some(fresh) = streams.iter_mut().find(|s| s.index == drag_idx) {
                            fresh.volume = local_vol;
                        }
                    }
                }
                self.streams = streams;
                self.error = None;
                Task::none()
            }

            Message::StreamsLoaded(Err(e)) => {
                warn!("Failed to list streams: {e}");
                self.error = Some(e);
                Task::none()
            }

            Message::VolumeChanged(index, volume) => {
                self.dragging = Some(index);
                if let Some(s) = self.streams.iter_mut().find(|s| s.index == index) {
                    s.volume = volume;
                }
                if let Some(audio) = &mut self.audio {
                    if let Err(e) = audio.set_volume(index, volume) {
                        warn!("set_volume failed: {e}");
                    }
                }
                Task::none()
            }

            Message::VolumeReleased(index, volume) => {
                self.dragging = None;
                if let Some(audio) = &mut self.audio {
                    if let Err(e) = audio.set_volume(index, volume) {
                        warn!("set_volume failed: {e}");
                    }
                }
                Task::none()
            }

            Message::ResetVolume(index) => {
                if let Some(s) = self.streams.iter_mut().find(|s| s.index == index) {
                    s.volume = 1.0;
                }
                if let Some(audio) = &mut self.audio {
                    if let Err(e) = audio.set_volume(index, 1.0) {
                        warn!("set_volume failed: {e}");
                    }
                }
                Task::none()
            }

            Message::Exit => iced::exit(),

            Message::MuteToggled(index) => {
                if let Some(stream) = self.streams.iter_mut().find(|s| s.index == index) {
                    let new_muted = !stream.muted;
                    stream.muted = new_muted;
                    if let Some(audio) = &mut self.audio {
                        if let Err(e) = audio.set_mute(index, new_muted) {
                            warn!("set_mute failed: {e}");
                            // Revert
                            stream.muted = !new_muted;
                        }
                    }
                }
                Task::none()
            }
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let content: Element<Message> = if let Some(err) = &self.error {
            container(
                text(format!("Audio error: {err}"))
                    .font(JBM)
                    .size(14)
                    .style(theme::percent_label),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .center(Length::Fill)
            .into()
        } else if self.streams.is_empty() {
            container(
                text("No active audio streams")
                    .font(JBM)
                    .size(14)
                    .style(theme::percent_label),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .center(Length::Fill)
            .into()
        } else {
            let cards: Vec<Element<Message>> = self.streams.iter().map(|s| stream_card(s)).collect();
            scrollable(
                column(cards)
                    .spacing(8)
                    .padding(Padding::new(16.0)),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
        };

        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(|_theme| container::Style {
                background: Some(iced::Background::Color(theme::BG)),
                ..Default::default()
            })
            .into()
    }

    fn subscription(&self) -> Subscription<Message> {
        Subscription::batch([
            time::every(Duration::from_millis(500)).map(|_| Message::Tick),
            keyboard::on_key_press(|key, _mods| match key {
                Key::Named(Named::Escape) => Some(Message::Exit),
                _ => None,
            }),
        ])
    }

    fn theme(&self) -> Theme {
        theme::build()
    }
}

fn stream_card(stream: &Stream) -> Element<'_, Message> {
    let index = stream.index;
    let volume = stream.volume;
    let muted = stream.muted;
    let pct = (volume * 100.0).round() as u32;

    let name_row = row![
        text(&stream.name)
            .font(JBM)
            .size(14)
            .style(theme::app_name),
        Space::with_width(Length::Fill),
        mouse_area(
            text(format!("{pct:>3} %"))
                .font(JBM)
                .size(13)
                .style(theme::percent_label),
        )
        .on_press(Message::ResetVolume(index)),
    ]
    .align_y(Alignment::Center);

    let mute_label = if muted { "\u{f026}" } else { "M" };
    let slider_row = row![
        slider(0.0..=1.5, volume, move |v| Message::VolumeChanged(index, v))
            .on_release(Message::VolumeReleased(index, volume))
            .step(0.01)
            .style(theme::volume_slider)
            .width(Length::Fill),
        button(
            text(mute_label)
                .font(JBM)
                .size(12)
        )
        .on_press(Message::MuteToggled(index))
        .style(theme::mute_button(muted))
        .padding([4, 8]),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    container(
        column![name_row, slider_row]
            .spacing(8)
            .padding(Padding::new(12.0)),
    )
    .style(theme::card)
    .width(Length::Fill)
    .into()
}
