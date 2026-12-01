use base::config::keys;
use hbb_common::config;

// Values are baked in at compile time from CI secrets so the public fork holds no server details.
const RENDEZVOUS_SERVER: Option<&str> = option_env!("RD_RENDEZVOUS_SERVER");
const RELAY_SERVER: Option<&str> = option_env!("RD_RELAY_SERVER");
const API_SERVER: Option<&str> = option_env!("RD_API_SERVER");
const SERVER_KEY: Option<&str> = option_env!("RD_KEY");
// "incoming" for controlled-only hosts, "outgoing" for controller-only builds such as Android.
const CONN_TYPE: Option<&str> = option_env!("RD_CONN_TYPE");
// A distinct name gives the build its own config dir, IPC pipes and service, so it can run
// beside an official RustDesk install.
const APP_NAME: Option<&str> = option_env!("RD_APP_NAME");

pub const OPTION_TEXT_PRIORITY: &str = "text-priority";
// Bitrate floor relative to the configured quality while text priority is on; below it
// congestion is answered by fps instead, so glyphs stay sharp.
const TEXT_PRIORITY_MIN_RATIO: f32 = 0.6;

pub fn apply() {
    if let Some(v) = non_empty(APP_NAME) {
        *config::APP_NAME.write().unwrap() = v.to_owned();
    }

    let server = [
        (keys::OPTION_CUSTOM_RENDEZVOUS_SERVER, RENDEZVOUS_SERVER),
        (keys::OPTION_RELAY_SERVER, RELAY_SERVER),
        (keys::OPTION_API_SERVER, API_SERVER),
        (keys::OPTION_KEY, SERVER_KEY),
    ];
    {
        let mut overwrite = config::OVERWRITE_SETTINGS.write().unwrap();
        for (k, v) in server {
            if let Some(v) = non_empty(v) {
                overwrite.insert(k.to_owned(), v.to_owned());
            }
        }
    }
    if let Some(v) = non_empty(CONN_TYPE) {
        config::HARD_SETTINGS
            .write()
            .unwrap()
            .insert("conn-type".to_owned(), v.to_owned());
    }
    {
        let mut display = config::DEFAULT_DISPLAY_SETTINGS.write().unwrap();
        for (k, v) in coding_display_defaults() {
            display.entry(k.to_owned()).or_insert_with(|| v.to_owned());
        }
    }
    config::DEFAULT_SETTINGS
        .write()
        .unwrap()
        .entry(OPTION_TEXT_PRIORITY.to_owned())
        .or_insert_with(|| "Y".to_owned());
}

fn coding_display_defaults() -> [(&'static str, &'static str); 3] {
    [
        (keys::OPTION_CODEC_PREFERENCE, "av1"),
        (keys::OPTION_I444, "Y"),
        (keys::OPTION_IMAGE_QUALITY, "best"),
    ]
}

fn non_empty(v: Option<&'static str>) -> Option<&'static str> {
    v.map(str::trim).filter(|v| !v.is_empty())
}

pub fn text_priority() -> bool {
    config::Config::get_option(OPTION_TEXT_PRIORITY) == "Y"
}

pub fn text_priority_min_ratio(quality_ratio: f32, default_min: f32) -> f32 {
    default_min.max(quality_ratio * TEXT_PRIORITY_MIN_RATIO)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_priority_floor_never_lowers_default() {
        assert_eq!(text_priority_min_ratio(1.5, 1.0), 1.0);
        assert!((text_priority_min_ratio(1.5, 0.2) - 0.9).abs() < 1e-6);
    }

    #[test]
    fn empty_build_values_are_ignored() {
        assert_eq!(non_empty(Some("  ")), None);
        assert_eq!(non_empty(Some(" hk.example.com ")), Some("hk.example.com"));
        assert_eq!(non_empty(None), None);
    }
}
