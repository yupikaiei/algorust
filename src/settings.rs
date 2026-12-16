//! User settings — currently the LLM provider used by the agent.
//!
//! Stored outside any patch, in `~/.config/algorust/settings.json` (or
//! `$XDG_CONFIG_HOME/algorust/settings.json`, or `$ALGORUST_CONFIG`), mode
//! 0600. The key is never written into a patch, a log line or an API response;
//! the UI only ever sees a masked hint.

use std::fs;
use std::path::{Path, PathBuf};

use crate::json::{self, Json};

pub const DEFAULT_BASE: &str = "https://api.deepseek.com/v1";
pub const DEFAULT_MODEL: &str = "deepseek-chat";

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Settings {
    pub api_key: Option<String>,
    pub base: Option<String>,
    pub model: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeySource {
    Settings,
    Env,
    None,
}

impl KeySource {
    pub fn as_str(self) -> &'static str {
        match self {
            KeySource::Settings => "settings",
            KeySource::Env => "environment",
            KeySource::None => "none",
        }
    }
}

/// What the agent will actually use, after merging settings and environment.
#[derive(Debug, Clone)]
pub struct Resolved {
    pub api_key: Option<String>,
    pub base: String,
    pub model: String,
    pub source: KeySource,
}

impl Resolved {
    pub fn hint(&self) -> Option<String> {
        self.api_key.as_deref().map(mask)
    }
}

impl Settings {
    pub fn path() -> PathBuf {
        if let Ok(p) = std::env::var("ALGORUST_CONFIG") {
            if !p.trim().is_empty() {
                return PathBuf::from(p);
            }
        }
        let base = std::env::var("XDG_CONFIG_HOME")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var("HOME")
                    .ok()
                    .map(|h| PathBuf::from(h).join(".config"))
            })
            .unwrap_or_else(|| PathBuf::from("."));
        base.join("algorust").join("settings.json")
    }

    pub fn load() -> Settings {
        Settings::load_from(&Settings::path())
    }

    pub fn load_from(path: &Path) -> Settings {
        let Ok(text) = fs::read_to_string(path) else {
            return Settings::default();
        };
        let Ok(v) = json::parse(&text) else {
            return Settings::default();
        };
        let get = |k: &str| {
            v.get(k)
                .and_then(|x| x.as_str())
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
        };
        Settings {
            api_key: get("api_key"),
            base: get("base"),
            model: get("model"),
        }
    }

    pub fn save_to(&self, path: &Path) -> Result<(), String> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
        }
        let mut o = Json::obj();
        if let Some(k) = &self.api_key {
            o.set("api_key", Json::Str(k.clone()));
        }
        if let Some(b) = &self.base {
            o.set("base", Json::Str(b.clone()));
        }
        if let Some(m) = &self.model {
            o.set("model", Json::Str(m.clone()));
        }
        fs::write(path, format!("{}\n", o.dump()))
            .map_err(|e| format!("cannot write {}: {e}", path.display()))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o600));
        }
        Ok(())
    }

    pub fn clear_key(&mut self) {
        self.api_key = None;
    }

    /// Settings win over the environment; environment wins over defaults.
    pub fn resolved(&self) -> Resolved {
        let nonempty = |s: &Option<String>| s.clone().filter(|v| !v.trim().is_empty());

        let env_key = ["PULSE_API_KEY", "DEEPSEEK_API_KEY", "OPENAI_API_KEY"]
            .iter()
            .find_map(|k| std::env::var(k).ok().filter(|v| !v.trim().is_empty()));

        let (api_key, source) = match nonempty(&self.api_key) {
            Some(k) => (Some(k), KeySource::Settings),
            None => match env_key {
                Some(k) => (Some(k), KeySource::Env),
                None => (None, KeySource::None),
            },
        };

        let base = nonempty(&self.base)
            .or_else(|| {
                std::env::var("PULSE_API_BASE")
                    .ok()
                    .filter(|v| !v.trim().is_empty())
            })
            .unwrap_or_else(|| DEFAULT_BASE.to_string());
        let model = nonempty(&self.model)
            .or_else(|| {
                std::env::var("PULSE_MODEL")
                    .ok()
                    .filter(|v| !v.trim().is_empty())
            })
            .unwrap_or_else(|| DEFAULT_MODEL.to_string());

        Resolved {
            api_key,
            base,
            model,
            source,
        }
    }

    /// A one-line description for the CLI and the browser.
    pub fn describe(&self) -> String {
        let r = self.resolved();
        match (&r.api_key, r.source) {
            (Some(_), src) => format!(
                "agent · {} · key from {}{}",
                r.model,
                src.as_str(),
                r.hint().map(|h| format!(" ({h})")).unwrap_or_default()
            ),
            (None, _) => "agent · offline composer (no API key)".to_string(),
        }
    }

    /// The only shape of settings the browser is allowed to see.
    pub fn public_json(&self) -> Json {
        let r = self.resolved();
        let mut o = Json::obj();
        o.set("has_key", Json::Bool(r.api_key.is_some()));
        o.set("key_hint", Json::Str(r.hint().unwrap_or_default()));
        o.set("base", Json::Str(r.base));
        o.set("model", Json::Str(r.model));
        o.set("source", Json::Str(r.source.as_str().into()));
        o
    }
}

/// `sk-abcd…9f2a` — enough to recognise a key, not enough to use it.
pub fn mask(key: &str) -> String {
    let chars: Vec<char> = key.trim().chars().collect();
    if chars.len() <= 10 {
        return "••••".into();
    }
    let head: String = chars[..3].iter().collect();
    let tail: String = chars[chars.len() - 4..].iter().collect();
    format!("{head}…{tail}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join("algorust-settings-tests");
        fs::create_dir_all(&dir).unwrap();
        dir.join(name)
    }

    #[test]
    fn round_trips_a_settings_file() {
        let path = temp("roundtrip.json");
        let _ = fs::remove_file(&path);
        let s = Settings {
            api_key: Some("sk-test-1234567890".into()),
            base: Some("https://example.test/v1".into()),
            model: Some("some-model".into()),
        };
        s.save_to(&path).unwrap();
        let back = Settings::load_from(&path);
        assert_eq!(back, s);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o600, "settings file must be private");
        }
    }

    #[test]
    fn missing_or_broken_files_fall_back_to_defaults() {
        assert_eq!(
            Settings::load_from(&temp("does-not-exist.json")),
            Settings::default()
        );
        let path = temp("broken.json");
        fs::write(&path, "{not json").unwrap();
        assert_eq!(Settings::load_from(&path), Settings::default());
    }

    #[test]
    fn key_is_masked() {
        assert_eq!(mask("sk-1234567890abcdef"), "sk-…cdef");
        assert_eq!(mask("short"), "••••");
    }

    #[test]
    fn public_json_never_contains_the_key() {
        let s = Settings {
            api_key: Some("sk-secret-abcdef123456".into()),
            base: None,
            model: None,
        };
        let dump = s.public_json().dump();
        assert!(!dump.contains("abcdef123456"), "{dump}");
        assert!(dump.contains("\"has_key\":true"), "{dump}");
        assert!(dump.contains("sk-…3456"), "{dump}");
        assert!(dump.contains(DEFAULT_BASE), "{dump}");
        assert!(dump.contains(DEFAULT_MODEL), "{dump}");
    }

    #[test]
    fn defaults_apply_when_only_the_key_is_set() {
        let s = Settings {
            api_key: Some("k".into()),
            base: Some("  ".into()),
            model: None,
        };
        let r = s.resolved();
        assert_eq!(r.base, DEFAULT_BASE);
        assert_eq!(r.model, DEFAULT_MODEL);
        assert_eq!(r.source, KeySource::Settings);
    }
}
