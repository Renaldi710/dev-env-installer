#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

use tauri::{Window, Emitter};
use std::process::{Command, Stdio};
use std::io::{BufRead, BufReader};
use serde::{Deserialize, Serialize};
use std::thread;

#[derive(Serialize, Deserialize)]
struct Status {
    php: Option<String>,
    composer: Option<String>,
    mysql: Option<String>,
    node: Option<String>,
}

#[derive(Clone, Serialize)]
struct LogPayload {
    tool: String,
    message: String,
}

// Utility to stream events to the frontend
fn emit_log(window: &Window, tool: &str, message: &str) {
    let _ = window.emit("install-log", LogPayload {
        tool: tool.to_string(),
        message: message.to_string(),
    });
}

fn get_command_output(cmd: &str, args: &[&str]) -> Option<String> {
    let output = Command::new(cmd).args(args).output().ok()?;
    if output.status.success() {
        Some(String::from_utf8_lossy(&output.stdout).to_string())
    } else {
        None
    }
}

// Executes a command, pipes stdout/stderr to frontend via Tauri events
fn run_command_with_logs(window: &Window, tool: &str, cmd: &str, args: &[&str]) -> Result<(), String> {
    let mut child = Command::new(cmd)
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;

    let stdout = child.stdout.take().unwrap();
    let stderr = child.stderr.take().unwrap();
    
    let window_clone1 = window.clone();
    let tool_clone1 = tool.to_string();
    thread::spawn(move || {
        let reader = BufReader::new(stdout);
        for line in reader.lines() {
            if let Ok(l) = line {
                emit_log(&window_clone1, &tool_clone1, &l);
            }
        }
    });

    let window_clone2 = window.clone();
    let tool_clone2 = tool.to_string();
    thread::spawn(move || {
        let reader = BufReader::new(stderr);
        for line in reader.lines() {
            if let Ok(l) = line {
                emit_log(&window_clone2, &tool_clone2, &l);
            }
        }
    });

    let status = child.wait().map_err(|e| e.to_string())?;
    if status.success() {
        emit_log(window, tool, "Done.");
        Ok(())
    } else {
        Err(format!("Command failed with status: {}", status))
    }
}

#[tauri::command]
async fn check_status() -> Result<Status, String> {
    tauri::async_runtime::spawn_blocking(|| {
        Status {
            php: get_command_output("php", &["-v"]).map(|s| s.lines().next().unwrap_or("").to_string()),
            composer: get_command_output("composer", &["-V"]).map(|s| s.lines().next().unwrap_or("").to_string()),
            mysql: get_command_output("mysql", &["-V"]).map(|s| s.lines().next().unwrap_or("").to_string()),
            node: get_command_output("bash", &["-c", "source $HOME/.nvm/nvm.sh 2>/dev/null && node -v"])
                .or_else(|| get_command_output("node", &["-v"]))
                .map(|s| s.trim().to_string()),
        }
    }).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn install_php(window: Window, version: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        emit_log(&window, "php", &format!("Starting PHP {} installation...", version));
        run_command_with_logs(&window, "php", "pkexec", &[
            "bash", "-c",
            &format!("apt-get update && apt-get install -y software-properties-common && add-apt-repository -y ppa:ondrej/php && apt-get update && apt-get install -y php{} php{}-cli php{}-fpm php{}-mysql", version, version, version, version)
        ])
    }).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn install_composer(window: Window) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        emit_log(&window, "composer", "Starting Composer installation...");
        run_command_with_logs(&window, "composer", "pkexec", &[
            "bash", "-c",
            "curl -sS https://getcomposer.org/installer | php -- --install-dir=/usr/local/bin --filename=composer"
        ])
    }).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn install_mysql(window: Window) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        emit_log(&window, "mysql", "Starting MySQL installation...");
        run_command_with_logs(&window, "mysql", "pkexec", &[
            "bash", "-c",
            "apt-get update && apt-get install -y mysql-server"
        ])
    }).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn configure_mysql(window: Window, user: String, pass: String, db: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        emit_log(&window, "mysql", "Configuring MySQL database and user...");
        let query = format!(
            "CREATE DATABASE IF NOT EXISTS `{db}`; \
             CREATE USER IF NOT EXISTS '{user}'@'localhost' IDENTIFIED BY '{pass}'; \
             GRANT ALL PRIVILEGES ON `{db}`.* TO '{user}'@'localhost'; \
             FLUSH PRIVILEGES;"
        );
        run_command_with_logs(&window, "mysql", "pkexec", &[
            "mysql", "-e", &query
        ])
    }).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn install_node(window: Window) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        emit_log(&window, "node", "Starting Node.js LTS via NVM installation...");
        run_command_with_logs(&window, "node", "bash", &[
            "-c",
            "curl -o- https://raw.githubusercontent.com/nvm-sh/nvm/v0.39.7/install.sh | bash && export NVM_DIR=\"$HOME/.nvm\" && [ -s \"$NVM_DIR/nvm.sh\" ] && \\. \"$NVM_DIR/nvm.sh\" && nvm install --lts && nvm use --lts"
        ])
    }).await.map_err(|e| e.to_string())?
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            check_status,
            install_php,
            install_composer,
            install_mysql,
            configure_mysql,
            install_node
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
