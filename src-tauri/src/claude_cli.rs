use std::process::Stdio;
use tokio::process::Command;

pub async fn send_to_claude(text: &str) -> Result<String, String> {
    // Use echo with pipe and -p flag for non-interactive execution
    let child = Command::new("sh")
        .arg("-c")
        .arg(format!("echo {} | claude -p", shell_escape(text)))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to spawn claude process: {}", e))?;

    let output = child
        .wait_with_output()
        .await
        .map_err(|e| format!("Failed to get claude output: {}", e))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("Claude process failed: {}", stderr));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    Ok(stdout.trim().to_string())
}

pub async fn send_to_claude_interactive(text: &str) -> Result<(), String> {
    // Open an interactive Claude session with the text as the initial prompt
    Command::new("sh")
        .arg("-c")
        .arg(format!("osascript -e 'tell application \"Terminal\" to do script \"claude {}\"'", shell_escape(text)))
        .spawn()
        .map_err(|e| format!("Failed to open Claude in terminal: {}", e))?;

    Ok(())
}

fn shell_escape(s: &str) -> String {
    // Escape single quotes for shell
    format!("'{}'", s.replace("'", "'\\''"))
}
