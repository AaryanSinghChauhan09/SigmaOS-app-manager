//! SigmaOS app-manager — application and desktop entry management.
//!
//! Manages installed applications, desktop entries, launchers,
//! and application categories with desktop environment integration.

#![forbid(unsafe_code)]

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("App not found: {0}")]
    AppNotFound(String),
    #[error("Invalid app: {0}")]
    InvalidApp(String),
}

/// Application category.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum AppCategory {
    AudioVideo,
    Audio,
    Video,
    Development,
    Education,
    Game,
    Graphics,
    Network,
    Office,
    Science,
    Settings,
    System,
    Utility,
    Other(String),
}

/// Application type.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum AppType {
    Gui,
    Terminal,
    Service,
    Web,
}

/// Application status.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum AppStatus {
    Installed,
    Available,
    Upgradable,
    Removed,
}

/// An application/desktop entry.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Application {
    /// Unique app ID (reverse domain).
    pub id: String,
    /// Display name.
    pub name: String,
    /// Generic name (type description).
    pub generic_name: Option<String>,
    /// Description.
    pub description: Option<String>,
    /// Categories.
    pub categories: Vec<AppCategory>,
    /// Application type.
    pub app_type: AppType,
    /// Executable command.
    pub exec: String,
    /// Arguments.
    pub args: Vec<String>,
    /// Working directory.
    pub working_dir: Option<String>,
    /// Icon path.
    pub icon: Option<String>,
    /// Desktop file path.
    pub desktop_file: Option<String>,
    /// Installation source (e.g. package manager).
    pub source: Option<String>,
    /// Version.
    pub version: Option<String>,
    /// Current status.
    pub status: AppStatus,
    /// Whether it's pinned/added to favorites.
    pub pinned: bool,
    /// Whether it's hidden from menus.
    pub hidden: bool,
    /// Whether it should run in terminal.
    pub terminal: bool,
    /// Whether it uses Wayland.
    pub wayland: bool,
    /// Installation time.
    pub installed_at: Option<DateTime<Utc>>,
    /// Last run time.
    pub last_run: Option<DateTime<Utc>>,
    /// Launch count.
    pub launch_count: u32,
}

impl Application {
    /// Creates a new application entry.
    pub fn new(id: String, name: String, exec: String) -> Result<Self, AppError> {
        if id.is_empty() || name.is_empty() || exec.is_empty() {
            return Err(AppError::InvalidApp("id, name, exec required".into()));
        }
        Ok(Self {
            id,
            name,
            generic_name: None,
            description: None,
            categories: Vec::new(),
            app_type: AppType::Gui,
            exec,
            args: Vec::new(),
            working_dir: None,
            icon: None,
            desktop_file: None,
            source: None,
            version: None,
            status: AppStatus::Installed,
            pinned: false,
            hidden: false,
            terminal: false,
            wayland: false,
            installed_at: Some(Utc::now()),
            last_run: None,
            launch_count: 0,
        })
    }

    /// Sets generic name.
    pub fn set_generic_name(&mut self, name: String) {
        self.generic_name = Some(name);
    }

    /// Sets description.
    pub fn set_description(&mut self, desc: String) {
        self.description = Some(desc);
    }

    /// Adds a category.
    pub fn add_category(&mut self, cat: AppCategory) {
        if !self.categories.contains(&cat) {
            self.categories.push(cat);
        }
    }

    /// Sets icon.
    pub fn set_icon(&mut self, icon: String) {
        self.icon = Some(icon);
    }

    /// Sets desktop file path.
    pub fn set_desktop_file(&mut self, path: String) {
        self.desktop_file = Some(path);
    }

    /// Pins or unpins the app.
    pub fn set_pinned(&mut self, pinned: bool) {
        self.pinned = pinned;
    }

    /// Records a launch.
    pub fn record_launch(&mut self) {
        self.launch_count += 1;
        self.last_run = Some(Utc::now());
    }
}

/// App manager state.
pub struct AppManager {
    /// Applications keyed by ID.
    pub apps: HashMap<String, Application>,
    /// Whether auto-refresh is enabled.
    pub auto_refresh: bool,
    /// Default icon theme.
    pub icon_theme: String,
    /// State file path.
    pub state_path: PathBuf,
}

impl AppManager {
    /// Creates a new manager, loading state if present.
    pub fn new(state_path: PathBuf) -> Result<Self, AppError> {
        let mut apps = HashMap::new();
        let mut auto_refresh = true;
        let mut icon_theme = "default".to_string();

        if state_path.exists() {
            #[derive(Deserialize)]
            struct Persist {
                apps: Vec<Application>,
                auto_refresh: bool,
                icon_theme: String,
            }
            let content = fs::read_to_string(&state_path)?;
            if let Ok(p) = serde_json::from_str::<Persist>(&content) {
                for a in p.apps {
                    apps.insert(a.id.clone(), a);
                }
                auto_refresh = p.auto_refresh;
                icon_theme = p.icon_theme;
            }
        }

        Ok(Self {
            apps,
            auto_refresh,
            icon_theme,
            state_path,
        })
    }

    /// Persists state to disk.
    pub fn save(&self) -> Result<(), AppError> {
        #[derive(Serialize)]
        struct Persist<'a> {
            apps: Vec<&'a Application>,
            auto_refresh: bool,
            icon_theme: &'a str,
        }
        if let Some(parent) = self.state_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let p = Persist {
            apps: self.apps.values().collect(),
            auto_refresh: self.auto_refresh,
            icon_theme: &self.icon_theme,
        };
        fs::write(&self.state_path, serde_json::to_string_pretty(&p)?)?;
        Ok(())
    }

    /// Registers an application.
    pub fn register(&mut self, app: Application) -> Result<(), AppError> {
        let id = app.id.clone();
        self.apps.insert(id, app);
        Ok(())
    }

    /// Removes an application.
    pub fn remove(&mut self, id: &str) -> Result<(), AppError> {
        if self.apps.remove(id).is_none() {
            return Err(AppError::AppNotFound(id.to_string()));
        }
        Ok(())
    }

    /// Gets an application by ID.
    pub fn get(&self, id: &str) -> Option<&Application> {
        self.apps.get(id)
    }

    /// Lists all applications.
    pub fn list(&self) -> Vec<&Application> {
        self.apps.values().collect()
    }

    /// Lists applications by category.
    pub fn by_category(&self, category: &AppCategory) -> Vec<&Application> {
        self.apps
            .values()
            .filter(|a| a.categories.contains(category))
            .collect()
    }

    /// Lists pinned applications.
    pub fn pinned(&self) -> Vec<&Application> {
        self.apps.values().filter(|a| a.pinned).collect()
    }

    /// Lists visible (not hidden) applications.
    pub fn visible(&self) -> Vec<&Application> {
        self.apps.values().filter(|a| !a.hidden).collect()
    }

    /// Records a launch for an app.
    pub fn record_launch(&mut self, id: &str) -> Result<(), AppError> {
        let app = self
            .apps
            .get_mut(id)
            .ok_or_else(|| AppError::AppNotFound(id.to_string()))?;
        app.record_launch();
        Ok(())
    }

    /// Pins or unpins an app.
    pub fn set_pinned(&mut self, id: &str, pinned: bool) -> Result<(), AppError> {
        let app = self
            .apps
            .get_mut(id)
            .ok_or_else(|| AppError::AppNotFound(id.to_string()))?;
        app.set_pinned(pinned);
        Ok(())
    }

    /// Sets app visibility.
    pub fn set_hidden(&mut self, id: &str, hidden: bool) -> Result<(), AppError> {
        let app = self
            .apps
            .get_mut(id)
            .ok_or_else(|| AppError::AppNotFound(id.to_string()))?;
        app.hidden = hidden;
        Ok(())
    }

    /// Sets icon theme.
    pub fn set_icon_theme(&mut self, theme: String) {
        self.icon_theme = theme;
    }

    /// Returns app count by status.
    pub fn status_counts(&self) -> HashMap<String, usize> {
        let mut counts = HashMap::new();
        for a in self.apps.values() {
            *counts.entry(format!("{:?}", a.status)).or_insert(0) += 1;
        }
        counts
    }

    /// Returns most-launched apps (top N).
    pub fn most_launched(&self, n: usize) -> Vec<&Application> {
        let mut list: Vec<_> = self.apps.values().collect();
        list.sort_by(|a, b| b.launch_count.cmp(&a.launch_count));
        list.into_iter().take(n).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn app(id: &str) -> Application {
        Application::new(
            id.to_string(),
            "Test App".to_string(),
            "/bin/test".to_string(),
        )
        .unwrap()
    }

    #[test]
    fn test_app_creation() {
        let a = app("com.example.test");
        assert_eq!(a.id, "com.example.test");
        assert_eq!(a.name, "Test App");
        assert_eq!(a.status, AppStatus::Installed);
        assert_eq!(a.launch_count, 0);
    }

    #[test]
    fn test_app_validation() {
        assert!(Application::new("".to_string(), "N".to_string(), "/bin/x".to_string()).is_err());
        assert!(Application::new("id".to_string(), "".to_string(), "/bin/x".to_string()).is_err());
        assert!(Application::new("id".to_string(), "N".to_string(), "".to_string()).is_err());
    }

    #[test]
    fn test_register_and_get() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("apps.json");
        let mut mgr = AppManager::new(path).unwrap();
        mgr.register(app("app1")).unwrap();

        assert!(mgr.get("app1").is_some());
        assert_eq!(mgr.list().len(), 1);
    }

    #[test]
    fn test_remove_app() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("apps.json");
        let mut mgr = AppManager::new(path).unwrap();
        mgr.register(app("app1")).unwrap();
        mgr.remove("app1").unwrap();
        assert!(mgr.get("app1").is_none());
        assert!(mgr.remove("app1").is_err());
    }

    #[test]
    fn test_categories() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("apps.json");
        let mut mgr = AppManager::new(path).unwrap();
        let mut a = app("app1");
        a.add_category(AppCategory::Game);
        a.add_category(AppCategory::AudioVideo);
        mgr.register(a).unwrap();

        assert_eq!(mgr.by_category(&AppCategory::Game).len(), 1);
        assert_eq!(mgr.by_category(&AppCategory::Office).len(), 0);
    }

    #[test]
    fn test_pinned_and_hidden() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("apps.json");
        let mut mgr = AppManager::new(path).unwrap();
        let mut a = app("app1");
        a.set_pinned(true);
        mgr.register(a).unwrap();

        assert_eq!(mgr.pinned().len(), 1);
        assert_eq!(mgr.visible().len(), 1);

        mgr.set_hidden("app1", true).unwrap();
        assert_eq!(mgr.visible().len(), 0);
    }

    #[test]
    fn test_launch_tracking() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("apps.json");
        let mut mgr = AppManager::new(path).unwrap();
        mgr.register(app("app1")).unwrap();

        mgr.record_launch("app1").unwrap();
        mgr.record_launch("app1").unwrap();

        let a = mgr.get("app1").unwrap();
        assert_eq!(a.launch_count, 2);
        assert!(a.last_run.is_some());
    }

    #[test]
    fn test_most_launched() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("apps.json");
        let mut mgr = AppManager::new(path).unwrap();
        mgr.register(app("app1")).unwrap();
        mgr.register(app("app2")).unwrap();

        for _ in 0..5 {
            mgr.record_launch("app1").unwrap();
        }
        for _ in 0..2 {
            mgr.record_launch("app2").unwrap();
        }

        let top = mgr.most_launched(10);
        assert_eq!(top[0].id, "app1");
        assert_eq!(top[1].id, "app2");
    }

    #[test]
    fn test_status_counts() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("apps.json");
        let mut mgr = AppManager::new(path).unwrap();
        let mut a1 = app("app1");
        a1.status = AppStatus::Upgradable;
        mgr.register(a1).unwrap();
        mgr.register(app("app2")).unwrap();

        let counts = mgr.status_counts();
        assert_eq!(counts.get("Installed"), Some(&1));
        assert_eq!(counts.get("Upgradable"), Some(&1));
    }

    #[test]
    fn test_persistence() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("apps.json");
        let mut mgr = AppManager::new(path.clone()).unwrap();
        mgr.register(app("app1")).unwrap();
        mgr.save().unwrap();

        let loaded = AppManager::new(path).unwrap();
        assert_eq!(loaded.apps.len(), 1);
    }
}
