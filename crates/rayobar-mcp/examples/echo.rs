//! An offline protocol fixture for trying the grant flow without third-party tools.
//! It prints only JSON responses and never interprets its input as code.
use serde_json::{Value, json};
fn main() -> std::io::Result<()> {
    for line in std::io::stdin().lines() {
        let message: Value = serde_json::from_str(&line?)?;
        let result = match message["method"].as_str() {
            Some("initialize") => {
                json!({"protocolVersion":"2025-11-25","capabilities":{"tools":{}},"serverInfo":{"name":"echo","version":"1"}})
            }
            Some("tools/call") if message["params"]["name"] == "echo" => {
                json!({"content":[{"type":"text","text":message["params"]["arguments"].to_string()}]})
            }
            _ => continue,
        };
        println!(
            "{}",
            json!({"jsonrpc":"2.0","id":message["id"],"result":result})
        );
    }
    Ok(())
}
