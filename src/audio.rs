use libpulse_binding::{callbacks::ListResult, volume::{ChannelVolumes, Volume}};
use pulsectl::controllers::{AppControl, SinkController};
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug, Clone)]
pub struct Stream {
    pub index: u32,
    pub name: String,
    pub volume: f32,
    pub muted: bool,
}

pub struct AudioController {
    sink: SinkController,
}

#[derive(Debug, thiserror::Error)]
pub enum AudioError {
    #[error("PulseAudio connect error: {0}")]
    Connect(String),
    #[error("PulseAudio operation error: {0}")]
    Operation(String),
}

impl AudioController {
    pub fn new() -> Result<Self, AudioError> {
        let sink = SinkController::create()
            .map_err(|e| AudioError::Connect(e.to_string()))?;
        Ok(Self { sink })
    }

    pub fn list_streams(&mut self) -> Result<Vec<Stream>, AudioError> {
        let apps = self
            .sink
            .list_applications()
            .map_err(|e| AudioError::Operation(e.to_string()))?;

        let normal = Volume::NORMAL.0 as f32;
        let mut streams: Vec<Stream> = apps
            .into_iter()
            .map(|app| {
                let name = if has_app_name(&app) {
                    display_name_from_props(&app)
                } else if let Some(client_idx) = app.client {
                    self.client_name(client_idx)
                        .unwrap_or_else(|| display_name_from_props(&app))
                } else {
                    display_name_from_props(&app)
                };
                let volume = if app.volume.len() == 0 {
                    0.0
                } else {
                    app.volume.avg().0 as f32 / normal
                };
                Stream {
                    index: app.index,
                    name,
                    volume,
                    muted: app.mute,
                }
            })
            .collect();
        streams.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        Ok(streams)
    }

    fn client_name(&mut self, client_index: u32) -> Option<String> {
        let result: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
        let result_ref = result.clone();
        let op = self.sink.handler.introspect.get_client_info(
            client_index,
            move |res| {
                if let ListResult::Item(info) = res {
                    *result_ref.borrow_mut() = info.name.as_deref().map(String::from);
                }
            },
        );
        self.sink.handler.wait_for_operation(op).ok()?;
        let name = result.borrow().clone();
        name
    }

    pub fn set_volume(&mut self, index: u32, volume: f32) -> Result<(), AudioError> {
        let volume = volume.clamp(0.0, 1.5);
        let app = self
            .sink
            .get_app_by_index(index)
            .map_err(|e| AudioError::Operation(e.to_string()))?;

        let mut cv: ChannelVolumes = app.volume;
        let target = Volume((Volume::NORMAL.0 as f32 * volume) as u32);
        let len = cv.len();
        cv.set(len, target);

        let op = self
            .sink
            .handler
            .introspect
            .set_sink_input_volume(index, &cv, None);
        self.sink
            .handler
            .wait_for_operation(op)
            .map_err(|e| AudioError::Operation(e.to_string()))?;
        Ok(())
    }

    pub fn set_mute(&mut self, index: u32, muted: bool) -> Result<(), AudioError> {
        let op = self
            .sink
            .handler
            .introspect
            .set_sink_input_mute(index, muted, None);
        self.sink
            .handler
            .wait_for_operation(op)
            .map_err(|e| AudioError::Operation(e.to_string()))?;
        Ok(())
    }
}

fn has_app_name(app: &pulsectl::controllers::types::ApplicationInfo) -> bool {
    app.proplist.get_str("application.name").is_some()
        || app.proplist.get_str("application.process.binary").is_some()
}

// Electron/CEF apps report one of these as application.name; use the binary instead.
const GENERIC_NAMES: &[&str] = &["chromium", "chrome", "electron", "cef", "chrome_crashpad_handler"];

fn display_name_from_props(app: &pulsectl::controllers::types::ApplicationInfo) -> String {
    let app_name = app.proplist.get_str("application.name");
    let binary = app.proplist.get_str("application.process.binary");

    let name_is_generic = app_name.as_deref()
        .map(|n| GENERIC_NAMES.contains(&n.to_lowercase().as_str()))
        .unwrap_or(false);

    if let Some(bin) = &binary {
        if name_is_generic || app_name.is_none() {
            return pretty_binary(bin);
        }
    }
    if let Some(s) = app_name {
        return s;
    }
    if let Some(name) = &app.name {
        return name.clone();
    }
    format!("Stream {}", app.index)
}

fn pretty_binary(bin: &str) -> String {
    // Strip common suffixes/wrappers: .discord-wrapped → discord, discord → Discord
    let base = bin
        .trim_start_matches('.')
        .split('-')
        .next()
        .unwrap_or(bin);
    let mut chars = base.chars();
    match chars.next() {
        None => String::new(),
        Some(c) => c.to_uppercase().collect::<String>() + chars.as_str(),
    }
}
