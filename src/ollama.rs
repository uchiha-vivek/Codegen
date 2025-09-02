use futures_util::StreamExt; // for .next()
use reqwest::Client;
use serde::Deserialize;
use std::io::{self, Write};

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum OllamaEvent {
    Chunk { response: Option<String>, done: Option<bool> },
    Error { error: String },
}

pub async fn query_ollama(prompt: &str) -> Result<String, reqwest::Error> {
    let client = Client::new();

    let mut stream = client
        .post("http://localhost:11434/api/generate")
        .json(&serde_json::json!({
            "model": "gemma3:latest",
            "prompt": prompt
        }))
        .send()
        .await?
        .bytes_stream();

    let mut output = String::new();
    let mut buffer = String::new();

    while let Some(chunk) = stream.next().await {
        let chunk = chunk?;
        let text = String::from_utf8_lossy(&chunk);
        buffer.push_str(&text);

        // process NDJSON line by line
        while let Some(nl) = buffer.find('\n') {
            let line = buffer[..nl].to_string();
            buffer.drain(..=nl);

            if line.trim().is_empty() {
                continue;
            }

            match serde_json::from_str::<OllamaEvent>(&line) {
                Ok(OllamaEvent::Chunk { response, done }) => {
                    if let Some(r) = response {
                        print!("{}", r); // live stream
                        io::stdout().flush().ok();
                        output.push_str(&r);
                    }
                    if done.unwrap_or(false) {
                        println!();
                        return Ok(output.trim().to_string());
                    }
                }
                Ok(OllamaEvent::Error { error }) => {
                    eprintln!("\n[ollama error] {}", error);
                    return Ok(output.trim().to_string());
                }
                Err(_) => {} // ignore incomplete/invalid JSON
            }
        }
    }

    println!();
    Ok(output.trim().to_string())
}
