//! Watches the files a theme can come from, so a color generator that rewrites them is followed
//! while Fily runs: the user's theme files, the flux desktop's `qs_colors.json` and `settings.json`,
//! and the desktop's light/dark preference and accent color, which the System palette follows
//! outside a flux session.
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver};
use std::time::{Duration, Instant};

use eframe::egui;
use notify::{EventKind, RecommendedWatcher, RecursiveMode, Watcher};

/// Writers truncate and then fill a file, so a change is read once things have been quiet this long.
const SETTLE: Duration = Duration::from_millis(150);

pub struct ThemeWatch {
    watcher: RecommendedWatcher,
    /// The folders watched so far; one missing at start is taken up once it appears.
    watched: Vec<PathBuf>,
    events: Receiver<()>,
    due: Option<Instant>,
}

impl ThemeWatch {
    pub fn new(ctx: &egui::Context) -> Option<Self> {
        let (tx, events) = channel();
        let (desktop_tx, desktop_repaint) = (tx.clone(), ctx.clone());
        let repaint = ctx.clone();
        let mut watcher = notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
            let Ok(event) = event else { return };
            let touched = matches!(event.kind, EventKind::Create(_) | EventKind::Modify(_) | EventKind::Remove(_));
            // A theme file, or the flux folder itself appearing in its parent
            let ours = event.paths.iter().any(|p| p.extension().is_some_and(|e| e == "json") || p.file_name().is_some_and(|n| n == "flux"));
            if touched && ours && tx.send(()).is_ok() {
                crate::app::wake_windows(&repaint);
            }
        })
        .ok()?;
        crate::ui::appearance::watch(move || {
            let alive = desktop_tx.send(()).is_ok();
            if alive {
                crate::app::wake_windows(&desktop_repaint);
            }
            alive
        });
        let mut watch = Self { watcher, watched: Vec::new(), events, due: None };
        watch.watch_new_folders();
        Some(watch)
    }

    /// The folders, not the files: generators replace a file by renaming a new one over it. A
    /// desktop folder that doesn't exist yet is waited for in its parent.
    fn watch_new_folders(&mut self) {
        for dir in folders() {
            if self.watched.contains(&dir) {
                continue;
            }
            if self.watcher.watch(&dir, RecursiveMode::NonRecursive).is_ok() {
                self.watched.push(dir);
            }
        }
    }

    /// True once a watched file has changed and stopped changing; asks for another frame while waiting.
    pub fn changed(&mut self, ctx: &egui::Context) -> bool {
        if self.events.try_iter().count() > 0 {
            self.due = Some(Instant::now() + SETTLE);
        }
        match self.due {
            Some(at) if Instant::now() >= at => {
                self.due = None;
                self.watch_new_folders();
                true
            }
            Some(at) => {
                ctx.request_repaint_after(at - Instant::now());
                false
            }
            None => false,
        }
    }
}

fn folders() -> Vec<PathBuf> {
    let themes = crate::ui::theme::user_themes_dir();
    // The themes folder may not exist before the first theme is saved
    if let Some(dir) = &themes
        && !crate::fs::admin::is_admin()
    {
        let _ = std::fs::create_dir_all(dir);
    }
    let desktop = crate::ui::theme::DesktopDirs::current();
    let desktop = desktop.folders().filter_map(|dir| {
        if dir.is_dir() {
            Some(dir.clone())
        } else {
            // Until the desktop creates it, its parent tells when it does
            dir.parent().filter(|parent| parent.is_dir()).map(Path::to_path_buf)
        }
    });
    let mut out: Vec<PathBuf> = themes.into_iter().filter(|d| d.is_dir()).chain(desktop).collect();
    out.dedup();
    out
}
