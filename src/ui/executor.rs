//! 外部プロセス起動・シェル実行およびビルトインコマンド実行モジュール。
//!
//! ショートカット（`.lnk`）、バッチ（`.bat`）、PowerShell（`.ps1`）、EXE への引数付き起動、
//! および各種スラッシュコマンドの OS 連携処理を担当します。

use crate::clipboard::ClipboardProvider;
use crate::command::{
    BuiltinCommand, app_version_string, current_local_date_string, current_local_time_string,
    get_local_ip_string, lock_workstation, system_shutdown, system_sleep,
};
use crate::indexer::ShortcutIndexer;
use crate::ui::state::LauncherState;
use eframe::egui;
use std::path::Path;

/// 指定されたショートカットまたは実行可能ファイルを非同期起動します。
///
/// 引数が指定されている場合は、Windows ネイティブ API である `ShellExecuteW` を用いて
/// パラメータを確実に引き渡します。
/// PowerShell スクリプト（`.ps1`）の場合は、実行ポリシーを自動バイパス（`-ExecutionPolicy Bypass`）して
/// 直接実行します。
pub fn launch_target(path: &Path, args: &str) {
    #[cfg(windows)]
    {
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();

        // 1. PowerShell スクリプト (.ps1) の場合: powershell.exe 経由で実行ポリシーをバイパスして直接キック
        if ext == "ps1" {
            let mut cmd = std::process::Command::new("powershell.exe");
            cmd.arg("-ExecutionPolicy")
                .arg("Bypass")
                .arg("-NoProfile")
                .arg("-File")
                .arg(path);

            if !args.is_empty() {
                for arg in args.split_whitespace() {
                    cmd.arg(arg);
                }
            }
            let _ = cmd.spawn();
            return;
        }

        // 2. 引数が指定されている場合、または open で起動しなかった場合は ShellExecuteW を利用
        if !args.is_empty() {
            use std::os::windows::ffi::OsStrExt;
            use windows_sys::Win32::UI::Shell::ShellExecuteW;
            use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

            let wide_file: Vec<u16> = path
                .as_os_str()
                .encode_wide()
                .chain(std::iter::once(0))
                .collect();
            let wide_args: Vec<u16> = args.encode_utf16().chain(std::iter::once(0)).collect();

            let result = unsafe {
                ShellExecuteW(
                    std::ptr::null_mut(),
                    std::ptr::null(), // "open"
                    wide_file.as_ptr(),
                    wide_args.as_ptr(),
                    std::ptr::null(),
                    SW_SHOWNORMAL,
                )
            };

            if (result as isize) > 32 {
                return;
            }
        }

        // 3. 引数なし、またはフォールバック
        let _ = open::that_detached(path);
    }

    #[cfg(not(windows))]
    {
        let _ = args;
        let _ = open::that_detached(path);
    }
}

/// ビルトイン（スラッシュ）コマンドの実行ロジック。
pub fn execute_builtin_command(
    ctx: &egui::Context,
    cmd: BuiltinCommand,
    indexer: &mut ShortcutIndexer,
    state: &mut LauncherState,
    clipboard: &mut dyn ClipboardProvider,
) {
    match cmd {
        BuiltinCommand::Exit => {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        BuiltinCommand::Config => {
            if let Some(settings_dir) = indexer
                .directories()
                .get(1)
                .or_else(|| indexer.directories().first())
            {
                let _ = open::that_detached(settings_dir);
            }
        }
        BuiltinCommand::Cmd => {
            if let Some(primary_dir) = indexer.directories().first() {
                let _ = open::that_detached(primary_dir);
            }
        }
        BuiltinCommand::Reload => {
            indexer.scan();
            state.refresh_candidates(indexer.items());
        }
        BuiltinCommand::Restart => {
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                if let Ok(exe) = std::env::current_exe() {
                    let exe_str = exe.to_string_lossy().replace('\'', "''");
                    let script = format!(
                        "Start-Sleep -Milliseconds 500; Start-Process -FilePath '{exe_str}'"
                    );
                    let _ = std::process::Command::new("powershell.exe")
                        .arg("-NoProfile")
                        .arg("-WindowStyle")
                        .arg("Hidden")
                        .arg("-Command")
                        .arg(script)
                        .creation_flags(0x08000000)
                        .spawn();
                }
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        BuiltinCommand::Task => {
            let _ = open::that_detached("taskmgr.exe");
        }
        BuiltinCommand::Lock => {
            lock_workstation();
        }
        BuiltinCommand::Sleep => {
            system_sleep();
        }
        BuiltinCommand::Shutdown => {
            system_shutdown();
        }
        BuiltinCommand::Date => {
            let date = current_local_date_string();
            let _ = clipboard.copy_text(&date);
            ctx.copy_text(date);
        }
        BuiltinCommand::Time => {
            let time = current_local_time_string();
            let _ = clipboard.copy_text(&time);
            ctx.copy_text(time);
        }
        BuiltinCommand::Ip => {
            let ip = get_local_ip_string().unwrap_or_else(|| "127.0.0.1".to_string());
            let _ = clipboard.copy_text(&ip);
            ctx.copy_text(ip);
        }
        BuiltinCommand::Help => {
            state.update_query("/", indexer.items());
        }
        BuiltinCommand::Version => {
            let version = app_version_string();
            let _ = clipboard.copy_text(&version);
            ctx.copy_text(version);
            #[cfg(windows)]
            {
                std::thread::spawn(|| {
                    crate::command::show_version_dialog();
                });
            }
            state.update_query("/", indexer.items());
        }
        BuiltinCommand::Update => {
            trigger_update_check(false);
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        }
    }
}

/// バックグラウンドスレッドで GitHub Releases の更新を確認し、
/// 新バージョンがあれば確認ダイアログを出してダウンロード・自己置換・再起動を行います。
pub fn trigger_update_check(silent_if_latest: bool) {
    std::thread::spawn(move || {
        use crate::updater::{
            UpdateCheckResult, UpdateConfig, build_http_agent, check_for_update,
            cleanup_staging_dir_at, download_and_extract, parse_checksum, restart_process,
            swap_in_place,
        };

        let mut config =
            UpdateConfig::new("tkshnkgwr", "KeyStar", env!("CARGO_PKG_VERSION"), "KeyStar");
        if let Some(appdata) = std::env::var_os("APPDATA") {
            let log_path = std::path::PathBuf::from(appdata)
                .join("KeyStar")
                .join("update.log");
            config = config.with_log_path(log_path);
        }

        match check_for_update(&config, true) {
            Ok(UpdateCheckResult::UpToDate { .. }) => {
                if !silent_if_latest {
                    show_info_dialog(
                        "KeyStar 更新確認",
                        &format!(
                            "現在のバージョン (v{}) が最新です。",
                            env!("CARGO_PKG_VERSION")
                        ),
                    );
                }
            }
            Ok(UpdateCheckResult::UpdateAvailable {
                latest_release,
                target_asset,
                sha256_asset,
                ..
            }) => {
                let msg = format!(
                    "新しいバージョン v{} が利用可能です。（現在: v{}）\nダウンロードして再起動しますか？",
                    latest_release.version,
                    env!("CARGO_PKG_VERSION")
                );
                if !ask_yes_no_dialog("KeyStar 更新確認", &msg) {
                    return;
                }

                let expected_sha256 = sha256_asset.as_ref().and_then(|cs_asset| {
                    let agent = build_http_agent(30);
                    agent
                        .get(&cs_asset.download_url)
                        .call()
                        .ok()
                        .and_then(|mut resp| resp.body_mut().read_to_string().ok())
                        .and_then(|content| parse_checksum(&content, &target_asset.name))
                });

                let staging_dir = std::env::temp_dir().join(format!(
                    "keystar_update_{}_{}",
                    latest_release.version,
                    std::process::id()
                ));

                if let Err(e) = download_and_extract(
                    &target_asset,
                    expected_sha256.as_deref(),
                    &staging_dir,
                    None,
                ) {
                    cleanup_staging_dir_at(&staging_dir);
                    show_error_dialog(
                        "KeyStar 更新エラー",
                        &format!("ダウンロードに失敗しました:\n{e}"),
                    );
                    return;
                }

                if let Err(e) = swap_in_place(&staging_dir, &config) {
                    cleanup_staging_dir_at(&staging_dir);
                    show_error_dialog(
                        "KeyStar 更新エラー",
                        &format!("バイナリの置換に失敗しました:\n{e}"),
                    );
                    return;
                }

                cleanup_staging_dir_at(&staging_dir);
                restart_process();
            }
            Err(e) => {
                if !silent_if_latest {
                    show_error_dialog(
                        "KeyStar 更新エラー",
                        &format!("更新確認に失敗しました:\n{e}"),
                    );
                }
            }
        }
    });
}

#[cfg(windows)]
fn show_info_dialog(title: &str, message: &str) {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONINFORMATION, MB_OK, MessageBoxW};

    let w_title: Vec<u16> = OsStr::new(title).encode_wide().chain(Some(0)).collect();
    let w_msg: Vec<u16> = OsStr::new(message).encode_wide().chain(Some(0)).collect();
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            w_msg.as_ptr(),
            w_title.as_ptr(),
            MB_OK | MB_ICONINFORMATION,
        );
    }
}

#[cfg(not(windows))]
fn show_info_dialog(_title: &str, _message: &str) {}

#[cfg(windows)]
fn show_error_dialog(title: &str, message: &str) {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};

    let w_title: Vec<u16> = OsStr::new(title).encode_wide().chain(Some(0)).collect();
    let w_msg: Vec<u16> = OsStr::new(message).encode_wide().chain(Some(0)).collect();
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            w_msg.as_ptr(),
            w_title.as_ptr(),
            MB_OK | MB_ICONERROR,
        );
    }
}

#[cfg(not(windows))]
fn show_error_dialog(_title: &str, _message: &str) {}

#[cfg(windows)]
fn ask_yes_no_dialog(title: &str, message: &str) -> bool {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        IDYES, MB_ICONQUESTION, MB_YESNO, MessageBoxW,
    };

    let w_title: Vec<u16> = OsStr::new(title).encode_wide().chain(Some(0)).collect();
    let w_msg: Vec<u16> = OsStr::new(message).encode_wide().chain(Some(0)).collect();
    let res = unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            w_msg.as_ptr(),
            w_title.as_ptr(),
            MB_YESNO | MB_ICONQUESTION,
        )
    };
    res == IDYES
}

#[cfg(not(windows))]
fn ask_yes_no_dialog(_title: &str, _message: &str) -> bool {
    false
}
