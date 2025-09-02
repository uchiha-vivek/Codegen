mod ollama;

use clap::Parser;
use colored::*;
use std::process::Command;

#[derive(Parser)]
#[command(name = "codegen", about = "AI-powered commit message generator")]
struct Args {
    /// Optional custom prompt
    #[arg(short, long)]
    prompt: Option<String>,

    /// Whether to use conventional commit style
    #[arg(long, default_value_t = false)]
    conventional: bool,
}

#[tokio::main]
async fn main() {
    let args = Args::parse();

    // Get git diff
    let diff_output = Command::new("git")
        .args(["diff", "--cached"])
        .output()
        .expect("Failed to run git diff");

    let diff = String::from_utf8_lossy(&diff_output.stdout);

    if diff.trim().is_empty() {
        eprintln!("{}", "No staged changes found!".red());
        return;
    }

    // Build prompt (force short one-liner)
    let mut prompt = format!(
        "Generate ONLY a short git commit message, no explanations, no markdown, no extra text.
        Format: <commit-message>
        Example: add binary search implementation

        Diff:\n\n{}",
        diff
    );

    if args.conventional {
        prompt.push_str("\nFollow Conventional Commit style (e.g., feat:, fix:, docs:, chore:).");
    }

    if let Some(custom) = args.prompt {
        prompt.push_str(&format!("\nExtra instructions: {}", custom));
    }

    // Query Ollama
    match ollama::query_ollama(&prompt).await {
        Ok(msg) => {
            let clean_msg = msg.trim(); // remove newlines/extra spaces
            println!("{}", "Suggested commit message:".green().bold());
            println!("{}", clean_msg.yellow().bold());
        }
        Err(err) => eprintln!("{} {}", "Error:".red(), err),
    }
}
