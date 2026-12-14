pub mod analyzer;
pub mod blueprint;
pub mod canvas;
pub mod catalog;
pub mod link_check;
pub mod prompt_studio;
pub mod ui;

use crate::i18n::Lang;
use crate::models::LearnHandoff;
use crate::ui::theme::ThemeMode;
use std::collections::HashSet;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

pub fn app_cache_dir() -> PathBuf {
    if let Ok(xdg) = std::env::var("XDG_CACHE_HOME") {
        if !xdg.trim().is_empty() {
            return PathBuf::from(xdg).join("market-pulse");
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        if !home.trim().is_empty() {
            return PathBuf::from(home).join(".cache").join("market-pulse");
        }
    }
    PathBuf::from(".")
}

pub fn crash_log_path() -> PathBuf {
    app_cache_dir().join("crash.log")
}

pub fn learn_log_path() -> PathBuf {
    app_cache_dir().join("market-learn.log")
}

pub fn log_diagnostic(app: &str, message: &str) {
    let path = crash_log_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(&path) {
        let ts = crate::sources::now_ts();
        let _ = writeln!(file, "[{ts}] [{app}] {message}");
    }
}

/// Installs a global panic hook that records full backtraces to `~/.cache/market-pulse/crash.log`
/// so any crash in GUI mode is always captured even without an attached terminal.
pub fn install_crash_logger(app_name: &'static str) {
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let bt = std::backtrace::Backtrace::force_capture();
        let msg = format!("PANIC: {info}\nBacktrace:\n{bt}\n---");
        log_diagnostic(app_name, &msg);
        eprintln!("[{app_name}] {msg}");
        prev(info);
    }));
}

pub fn handoff_file_path() -> PathBuf {
    app_cache_dir().join("learn_handoff.json")
}

pub fn progress_file_path() -> PathBuf {
    app_cache_dir().join("learn_progress.json")
}

pub fn save_handoff(handoff: &LearnHandoff) -> anyhow::Result<PathBuf> {
    let path = handoff_file_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&path, serde_json::to_vec_pretty(handoff)?)?;
    Ok(path)
}

pub fn load_handoff(path: Option<&PathBuf>) -> Option<LearnHandoff> {
    let target = path.cloned().unwrap_or_else(handoff_file_path);
    let bytes = std::fs::read(target).ok()?;
    serde_json::from_slice(&bytes).ok()
}

pub fn load_progress() -> HashSet<String> {
    let path = progress_file_path();
    std::fs::read(path)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

pub fn save_progress(done: &HashSet<String>) -> anyhow::Result<()> {
    let path = progress_file_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&path, serde_json::to_vec_pretty(done)?)?;
    Ok(())
}

/// Locates the sibling `market-learn` executable next to `market-pulse` (or in PATH)
/// and launches it cleanly as an independent companion window with stderr captured to a log file.
pub fn spawn_companion_learn(
    handoff: Option<&LearnHandoff>,
    mode: &str,
    lang: Lang,
    theme: ThemeMode,
) -> anyhow::Result<()> {
    let mut handoff_path: Option<PathBuf> = None;
    if let Some(h) = handoff {
        handoff_path = Some(save_handoff(h)?);
    }

    let exe_name = if cfg!(windows) {
        "market-learn.exe"
    } else {
        "market-learn"
    };

    let sibling = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|dir| dir.join(exe_name)))
        .filter(|p| p.exists());

    let binary = sibling.unwrap_or_else(|| PathBuf::from(exe_name));

    let theme_arg = match theme {
        ThemeMode::SoftLight => "light",
        ThemeMode::SoftDark => "dark",
    };

    let mut cmd = Command::new(&binary);
    cmd.env("RUST_BACKTRACE", "1")
        .arg("--mode")
        .arg(mode)
        .arg("--lang")
        .arg(lang.code())
        .arg("--theme")
        .arg(theme_arg);

    if let Some(path) = handoff_path {
        cmd.arg("--handoff").arg(path);
    }

    let log_path = learn_log_path();
    if let Some(parent) = log_path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(log_file) = OpenOptions::new().create(true).append(true).open(&log_path) {
        if let Ok(err_file) = log_file.try_clone() {
            cmd.stdout(Stdio::from(log_file));
            cmd.stderr(Stdio::from(err_file));
        }
    }

    let mut child = cmd.spawn().map_err(|e| {
        let err_msg = format!(
            "Не удалось запустить {} ({}): {}",
            binary.display(),
            exe_name,
            e
        );
        log_diagnostic("market-pulse", &err_msg);
        anyhow::anyhow!(err_msg)
    })?;

    // Reap child cleanly in background so it never becomes a zombie and log abnormal exits
    std::thread::spawn(move || {
        if let Ok(status) = child.wait() {
            if !status.success() {
                log_diagnostic("market-learn", &format!("Exited with status: {status}"));
            }
        }
    });

    Ok(())
}

/// Launches the dedicated AI Learning Prompt Studio as its own independent native OS window
/// (`market-learn --mode prompt`), optionally pre-populated with a selected order, skill, or node.
pub fn spawn_prompt_studio(
    prompt_ctx: Option<&prompt_studio::PromptContext>,
    lang: Lang,
    theme: ThemeMode,
) -> anyhow::Result<()> {
    let mut ctx_path: Option<PathBuf> = None;
    if let Some(c) = prompt_ctx {
        ctx_path = Some(prompt_studio::save_prompt_context(c)?);
    }

    let exe_name = if cfg!(windows) {
        "market-learn.exe"
    } else {
        "market-learn"
    };

    let sibling = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|dir| dir.join(exe_name)))
        .filter(|p| p.exists());

    let binary = sibling.unwrap_or_else(|| PathBuf::from(exe_name));

    let theme_arg = match theme {
        ThemeMode::SoftLight => "light",
        ThemeMode::SoftDark => "dark",
    };

    let mut cmd = Command::new(&binary);
    cmd.env("RUST_BACKTRACE", "1")
        .arg("--mode")
        .arg("prompt")
        .arg("--lang")
        .arg(lang.code())
        .arg("--theme")
        .arg(theme_arg);

    if let Some(path) = ctx_path {
        cmd.arg("--prompt-context").arg(path);
    }

    let log_path = app_cache_dir().join("market-prompt.log");
    if let Some(parent) = log_path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(log_file) = OpenOptions::new().create(true).append(true).open(&log_path) {
        if let Ok(err_file) = log_file.try_clone() {
            cmd.stdout(Stdio::from(log_file));
            cmd.stderr(Stdio::from(err_file));
        }
    }

    let mut child = cmd.spawn().map_err(|e| {
        let err_msg = format!(
            "Не удалось запустить генератор промптов ({}): {}",
            binary.display(),
            e
        );
        log_diagnostic("market-prompt", &err_msg);
        anyhow::anyhow!(err_msg)
    })?;

    std::thread::spawn(move || {
        if let Ok(status) = child.wait() {
            if !status.success() {
                log_diagnostic("market-prompt", &format!("Exited with status: {status}"));
            }
        }
    });

    Ok(())
}

/// Opens a URL in the system browser on a background thread so `xdg-open` / `xdg-settings`
/// NEVER blocks the Wayland GUI event loop.
pub fn open_url_async(url: String) {
    std::thread::spawn(move || {
        if let Err(e) = webbrowser::open(&url) {
            log_diagnostic("browser", &format!("Failed to open {url}: {e}"));
        }
    });
}
