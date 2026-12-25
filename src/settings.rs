use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    #[default]
    Ru,
    En,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemePreset {
    #[default]
    Midnight,
    Carbon,
    Nord,
    Light,
}

impl ThemePreset {
    pub fn is_dark(&self) -> bool {
        !matches!(self, Self::Light)
    }
}

fn deserialize_theme_preset<'de, D>(deserializer: D) -> Result<ThemePreset, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let raw = String::deserialize(deserializer)?;
    Ok(match raw.to_ascii_lowercase().as_str() {
        "carbon" => ThemePreset::Carbon,
        "nord" => ThemePreset::Nord,
        "light" => ThemePreset::Light,
        _ => ThemePreset::Midnight,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MarqueeMode {
    #[default]
    Hover,
    Always,
    Off,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ViewMode {
    Cards,
    #[default]
    Table,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct TorrentUserMeta {
    pub category: String,
    pub added_at: DateTime<Utc>,
    pub comment: String,
    pub created_by: String,
    pub completed: bool,
}

impl Default for TorrentUserMeta {
    fn default() -> Self {
        Self {
            category: String::new(),
            added_at: Utc::now(),
            comment: String::new(),
            created_by: String::new(),
            completed: false,
        }
    }
}

fn default_true() -> bool {
    true
}

fn default_win_w() -> u32 {
    1340
}

fn default_win_h() -> u32 {
    840
}

fn default_ui_scale() -> u16 {
    100
}

fn default_sort_col() -> String {
    "id".to_string()
}

fn default_drawer_tab() -> String {
    "general".to_string()
}

fn default_categories() -> Vec<String> {
    vec![
        "Видео".to_string(),
        "Игры".to_string(),
        "Программы".to_string(),
        "Музыка".to_string(),
        "Документы".to_string(),
    ]
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub download_dir: PathBuf,
    pub listen_port_start: u16,
    pub listen_port_end: u16,
    pub enable_dht: bool,
    pub enable_upnp: bool,
    pub enable_utp: bool,
    pub enable_lsd: bool,
    #[serde(default)]
    pub ipv4_only: bool,
    #[serde(default = "default_true")]
    pub auto_public_trackers: bool,
    pub download_limit_kib: u32,
    pub upload_limit_kib: u32,
    pub alt_speed_enabled: bool,
    pub alt_download_limit_kib: u32,
    pub alt_upload_limit_kib: u32,
    #[serde(default, deserialize_with = "deserialize_theme_preset")]
    pub theme: ThemePreset,
    #[serde(default)]
    pub marquee_mode: MarqueeMode,
    #[serde(default)]
    pub view_mode: ViewMode,
    #[serde(default)]
    pub language: Language,
    #[serde(default = "default_ui_scale")]
    pub ui_scale: u16,
    #[serde(default = "default_true")]
    pub confirm_delete: bool,
    #[serde(default)]
    pub start_paused_default: bool,
    #[serde(default = "default_true")]
    pub overwrite_default: bool,
    #[serde(default = "default_true")]
    pub create_subfolder_default: bool,
    #[serde(default = "default_true")]
    pub clipboard_magnet_watch: bool,
    #[serde(default)]
    pub start_with_windows: bool,
    #[serde(default = "default_true")]
    pub minimize_to_tray: bool,
    #[serde(default = "default_true")]
    pub show_sidebar: bool,
    #[serde(default = "default_categories")]
    pub categories: Vec<String>,
    #[serde(default)]
    pub category_dirs: HashMap<String, String>,
    #[serde(default)]
    pub recent_dirs: Vec<String>,
    #[serde(default = "default_win_w")]
    pub window_width: u32,
    #[serde(default = "default_win_h")]
    pub window_height: u32,
    #[serde(default = "default_sort_col")]
    pub ui_sort_col: String,
    #[serde(default = "default_true")]
    pub ui_sort_asc: bool,
    #[serde(default)]
    pub ui_drawer_expanded: bool,
    #[serde(default = "default_drawer_tab")]
    pub ui_drawer_tab: String,
    #[serde(default)]
    pub ui_sidebar_width: Option<u32>,
    #[serde(default)]
    pub ui_drawer_height: Option<u32>,
    #[serde(default)]
    pub ui_hidden_cols: Vec<String>,
    #[serde(default)]
    pub torrent_meta: HashMap<String, TorrentUserMeta>,
}

impl Default for Settings {
    fn default() -> Self {
        let download_dir = directories::UserDirs::new()
            .and_then(|u| u.download_dir().map(|p| p.to_path_buf()))
            .unwrap_or_else(|| {
                std::env::current_dir()
                    .unwrap_or_else(|_| PathBuf::from("."))
                    .join("Downloads")
            });

        Self {
            download_dir,
            listen_port_start: 51413,
            listen_port_end: 51423,
            enable_dht: true,
            enable_upnp: true,
            enable_utp: true,
            enable_lsd: true,
            ipv4_only: false,
            auto_public_trackers: true,
            download_limit_kib: 0,
            upload_limit_kib: 0,
            alt_speed_enabled: false,
            alt_download_limit_kib: 500,
            alt_upload_limit_kib: 125,
            theme: ThemePreset::Midnight,
            marquee_mode: MarqueeMode::Hover,
            view_mode: ViewMode::Table,
            language: Language::Ru,
            ui_scale: default_ui_scale(),
            confirm_delete: true,
            start_paused_default: false,
            overwrite_default: true,
            create_subfolder_default: true,
            clipboard_magnet_watch: true,
            start_with_windows: false,
            minimize_to_tray: true,
            show_sidebar: true,
            categories: default_categories(),
            category_dirs: HashMap::new(),
            recent_dirs: Vec::new(),
            window_width: 1340,
            window_height: 840,
            ui_sort_col: default_sort_col(),
            ui_sort_asc: true,
            ui_drawer_expanded: false,
            ui_drawer_tab: default_drawer_tab(),
            ui_sidebar_width: None,
            ui_drawer_height: None,
            ui_hidden_cols: Vec::new(),
            torrent_meta: HashMap::new(),
        }
    }
}

impl Settings {
    pub fn data_dir() -> PathBuf {
        directories::ProjectDirs::from("com", "MqTorrent", "MqTorrent")
            .map(|p| p.data_local_dir().to_path_buf())
            .unwrap_or_else(|| PathBuf::from("MqTorrentData"))
    }

    pub fn config_path() -> PathBuf {
        Self::data_dir().join("settings.json")
    }

    pub fn session_persistence_dir() -> PathBuf {
        Self::data_dir().join("session")
    }

    pub fn clamp_ui_scale(scale: u16) -> u16 {
        scale.clamp(75, 150)
    }

    pub fn sanitize(&mut self) {
        self.listen_port_start = self.listen_port_start.clamp(1024, 65535);
        self.listen_port_end = self.listen_port_end.clamp(self.listen_port_start, 65535);
        self.ui_scale = Self::clamp_ui_scale(self.ui_scale);
        if !matches!(
            self.ui_sort_col.as_str(),
            "id" | "name" | "size" | "progress" | "state" | "seeds" | "peers" | "dl" | "ul" | "eta" | "ratio" | "cat"
        ) {
            self.ui_sort_col = default_sort_col();
        }
        if !matches!(
            self.ui_drawer_tab.as_str(),
            "general" | "files" | "peers" | "trackers" | "graph" | "logs"
        ) {
            self.ui_drawer_tab = default_drawer_tab();
        }
        if let Some(w) = self.ui_sidebar_width {
            self.ui_sidebar_width = Some(w.clamp(170, 320));
        }
        if let Some(h) = self.ui_drawer_height {
            self.ui_drawer_height = Some(h.clamp(145, 520));
        }
        // Only valid optional columns may be hidden; "name" always stays visible.
        let mut seen = std::collections::HashSet::new();
        self.ui_hidden_cols.retain(|c| {
            matches!(
                c.as_str(),
                "id" | "size" | "progress" | "state" | "seeds" | "peers" | "dl" | "ul" | "eta" | "ratio" | "cat"
            ) && seen.insert(c.clone())
        });
        self.category_dirs.retain(|k, v| {
            let trimmed = v.trim();
            if trimmed.is_empty() || !self.categories.contains(k) {
                false
            } else {
                if trimmed.len() != v.len() {
                    *v = trimmed.to_string();
                }
                true
            }
        });
    }

    pub fn load() -> Self {
        let mut settings = Self::load_from_path(&Self::config_path());
        // Keep autostart toggle in sync with actual Windows Run registry entry (e.g. set by installer).
        settings.start_with_windows = crate::system::is_windows_autostart_enabled();
        settings
    }

    fn load_from_path(path: &std::path::Path) -> Self {
        match std::fs::read_to_string(path) {
            Ok(content) => match serde_json::from_str::<Settings>(&content) {
                Ok(mut settings) => {
                    settings.sanitize();
                    settings
                }
                Err(_) => {
                    // Back up corrupt/unparseable settings before falling back to defaults in memory;
                    // never silently overwrite the user's file.
                    let bak_path = path.with_extension("json.bak");
                    let _ = std::fs::copy(path, &bak_path);
                    Self::default()
                }
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                let s = Self::default();
                let _ = s.save_to_path(path);
                s
            }
            Err(_) => {
                // Transient read error (e.g. AV lock): return defaults in memory without clobbering disk.
                Self::default()
            }
        }
    }

    pub fn save(&self) -> anyhow::Result<()> {
        self.save_to_path(&Self::config_path())
    }

    fn save_to_path(&self, path: &std::path::Path) -> anyhow::Result<()> {
        use std::io::Write;

        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(self)?;
        let tmp_name = format!(
            "{}.{}.tmp",
            path.file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("settings.json"),
            std::process::id()
        );
        let tmp_path = path.with_file_name(tmp_name);
        {
            let mut f = std::fs::File::create(&tmp_path)?;
            f.write_all(json.as_bytes())?;
            let _ = f.sync_all();
        }
        if let Err(e) = std::fs::rename(&tmp_path, path) {
            let _ = std::fs::remove_file(&tmp_path);
            return Err(e.into());
        }
        Ok(())
    }

    pub fn record_recent_dir(&mut self, dir: &str) {
        let mut clean = dir.trim().to_string();
        if clean.is_empty() {
            return;
        }
        if clean.len() == 2 && clean.as_bytes()[1] == b':' {
            clean.push('\\');
        }
        self.recent_dirs
            .retain(|existing| !existing.eq_ignore_ascii_case(&clean));
        self.recent_dirs.insert(0, clean);
        self.recent_dirs.truncate(5);
    }

    pub fn effective_download_limit_bps(&self) -> Option<u32> {
        let kb = if self.alt_speed_enabled {
            self.alt_download_limit_kib
        } else {
            self.download_limit_kib
        };
        if kb == 0 {
            None
        } else {
            // Stored in SI kilobytes/s (1 KB/s = 1000 B/s); field name kept for JSON compatibility.
            Some(kb.saturating_mul(1000))
        }
    }

    pub fn effective_upload_limit_bps(&self) -> Option<u32> {
        let kb = if self.alt_speed_enabled {
            self.alt_upload_limit_kib
        } else {
            self.upload_limit_kib
        };
        if kb == 0 {
            None
        } else {
            Some(kb.saturating_mul(1000))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_atomic_save_and_empty_categories_preserved() {
        let tmp_dir = std::env::temp_dir().join(format!("mqtorrent_settings_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp_dir);
        let cfg_path = tmp_dir.join("settings.json");

        let mut s = Settings::default();
        s.categories.clear();
        s.save_to_path(&cfg_path).expect("atomic save");

        let raw = std::fs::read_to_string(&cfg_path).expect("read saved settings");
        let loaded: Settings = serde_json::from_str(&raw).expect("parse settings");
        assert!(loaded.categories.is_empty(), "empty categories must stay empty");

        // Missing "categories" field in legacy JSON must still populate defaults
        let mut val: serde_json::Value = serde_json::from_str(&raw).unwrap();
        val.as_object_mut().unwrap().remove("categories");
        let legacy: Settings = serde_json::from_value(val).unwrap();
        assert_eq!(legacy.categories.len(), 5);

        let _ = std::fs::remove_dir_all(&tmp_dir);
    }

    #[test]
    fn test_ui_scale_default_and_clamping() {
        assert_eq!(Settings::default().ui_scale, 100);
        assert_eq!(Settings::clamp_ui_scale(10), 75);
        assert_eq!(Settings::clamp_ui_scale(100), 100);
        assert_eq!(Settings::clamp_ui_scale(250), 150);

        // Legacy settings.json without ui_scale must default cleanly to 100
        let mut val = serde_json::to_value(Settings::default()).unwrap();
        val.as_object_mut().unwrap().remove("ui_scale");
        let parsed: Settings = serde_json::from_value(val).unwrap();
        assert_eq!(parsed.ui_scale, 100);
    }

    #[test]
    fn test_load_preserves_corrupt_settings_with_backup_and_clamps_ports() {
        let tmp_dir =
            std::env::temp_dir().join(format!("mqtorrent_corrupt_settings_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp_dir);
        std::fs::create_dir_all(&tmp_dir).unwrap();
        let cfg_path = tmp_dir.join("settings.json");

        // 1. Corrupt JSON must be backed up to settings.json.bak and NOT overwritten
        let bad_json = "{ not valid json";
        std::fs::write(&cfg_path, bad_json).unwrap();
        let loaded = Settings::load_from_path(&cfg_path);
        assert_eq!(loaded.ui_scale, 100);
        assert_eq!(std::fs::read_to_string(&cfg_path).unwrap(), bad_json);
        assert_eq!(
            std::fs::read_to_string(tmp_dir.join("settings.json.bak")).unwrap(),
            bad_json
        );

        // 2. Partial JSON with out-of-range ports must deserialize via struct-level defaults & clamp
        std::fs::write(&cfg_path, r#"{"listen_port_start": 80, "listen_port_end": 50}"#).unwrap();
        let clamped = Settings::load_from_path(&cfg_path);
        assert_eq!(clamped.listen_port_start, 1024);
        assert_eq!(clamped.listen_port_end, 1024);

        let _ = std::fs::remove_dir_all(&tmp_dir);
    }

    #[test]
    fn test_ui_prefs_sanitize_and_persist() {
        let mut s = Settings {
            ui_sort_col: "invalid_col".to_string(),
            ui_sort_asc: false,
            ui_drawer_expanded: true,
            ui_drawer_tab: "bogus".to_string(),
            ui_sidebar_width: Some(50),
            ui_drawer_height: Some(9999),
            ..Settings::default()
        };
        s.sanitize();
        assert_eq!(s.ui_sort_col, "id");
        assert!(!s.ui_sort_asc);
        assert!(s.ui_drawer_expanded);
        assert_eq!(s.ui_drawer_tab, "general");
        assert_eq!(s.ui_sidebar_width, Some(170));
        assert_eq!(s.ui_drawer_height, Some(520));

        // Verify hidden column allowlist ("name" cannot be hidden) & category_dirs cleanup
        s.ui_hidden_cols = vec![
            "name".to_string(),
            "eta".to_string(),
            "eta".to_string(),
            "bogus".to_string(),
        ];
        s.category_dirs.insert("Видео".to_string(), " D:\\Video ".to_string());
        s.category_dirs.insert("DeletedCat".to_string(), "D:\\Gone".to_string());
        s.category_dirs.insert("Игры".to_string(), "   ".to_string());
        s.sanitize();
        assert_eq!(s.ui_hidden_cols, vec!["eta".to_string()]);
        assert_eq!(s.category_dirs.get("Видео").map(String::as_str), Some("D:\\Video"));
        assert!(!s.category_dirs.contains_key("DeletedCat"));
        assert!(!s.category_dirs.contains_key("Игры"));
    }

    #[test]
    fn test_speed_limits_use_si_kilobytes() {
        let mut s = Settings::default();
        assert_eq!(s.effective_download_limit_bps(), None);
        s.download_limit_kib = 5000;
        s.upload_limit_kib = 1250;
        assert_eq!(s.effective_download_limit_bps(), Some(5_000_000));
        assert_eq!(s.effective_upload_limit_bps(), Some(1_250_000));
        s.alt_speed_enabled = true;
        assert_eq!(s.effective_download_limit_bps(), Some(500_000));
        assert_eq!(s.effective_upload_limit_bps(), Some(125_000));
    }
}
