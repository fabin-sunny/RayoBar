//! One request per process. Bound each line before JSON decoding and never
//! dispatch incoming requests, even when a server claims client capabilities.
use crate::Error;
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, BufReader};

const VERSION: &str = "2025-11-25";
const LIMIT: usize = 128 * 1024;

async fn send(out: &mut (impl AsyncWrite + Unpin), msg: Value) -> Result<(), Error> {
    let mut bytes = serde_json::to_vec(&msg)?;
    bytes.push(b'\n');
    out.write_all(&bytes).await?;
    out.flush().await?;
    Ok(())
}
async fn reply(stream: &mut BufReader<impl AsyncRead + Unpin>, id: u8) -> Result<Value, Error> {
    let mut line = Vec::new();
    for _ in 0..16 {
        line.clear();
        stream
            .take((LIMIT + 1) as u64)
            .read_until(b'\n', &mut line)
            .await?;
        if line.len() > LIMIT || line.last() != Some(&b'\n') {
            return Err(Error::Protocol);
        }
        let mut v: Value = serde_json::from_slice(&line)?;
        if v["jsonrpc"] != "2.0" {
            return Err(Error::Protocol);
        }
        if v.get("id").is_none()
            && v["method"]
                .as_str()
                .is_some_and(|s| s.starts_with("notifications/"))
        {
            continue;
        }
        if v["id"] != id
            || v.get("error").is_some()
            || v.get("method").is_some()
            || !v["result"].is_object()
        {
            return Err(Error::Protocol);
        }
        return Ok(v["result"].take());
    }
    Err(Error::Protocol)
}
pub async fn call(
    input: impl AsyncRead + Unpin,
    mut output: impl AsyncWrite + Unpin,
    tool: &str,
    args: &Value,
) -> Result<String, Error> {
    let mut stream = BufReader::new(input);
    send(&mut output,json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{
        "protocolVersion":VERSION,"capabilities":{},"clientInfo":{"name":"RayoBar","version":env!("CARGO_PKG_VERSION")}}})).await?;
    let init = reply(&mut stream, 1).await?;
    if init["protocolVersion"] != VERSION || !init["capabilities"]["tools"].is_object() {
        return Err(Error::Protocol);
    }
    send(
        &mut output,
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
    )
    .await?;
    send(&mut output,json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":tool,"arguments":args}})).await?;
    let result = reply(&mut stream, 2).await?;
    let content = result["content"].as_array().ok_or(Error::Protocol)?;
    let mut text = String::new();
    if result["isError"] == true {
        text.push_str("Tool reported an error\n")
    }
    for item in content {
        if item["type"] == "text" {
            text.push_str(item["text"].as_str().ok_or(Error::Protocol)?);
            text.push('\n');
        }
    }
    if let Some(obj) = result.get("structuredContent") {
        text.push_str(&obj.to_string())
    }
    if text.is_empty() {
        text.push_str("No text returned")
    }
    if text.len() > 16384 {
        text.truncate(text.floor_char_boundary(16384));
        text.push_str("… (truncated)")
    }
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn stdio_handshake_and_inert_text() {
        let (client, server) = tokio::io::duplex(4096);
        let (r, w) = tokio::io::split(client);
        let (input, mut out) = tokio::io::split(server);
        let mock = async {
            let mut lines = BufReader::new(input).lines();
            let mut read = async || {
                serde_json::from_str::<Value>(&lines.next_line().await.unwrap().unwrap()).unwrap()
            };
            assert_eq!(read().await["method"], "initialize");
            send(&mut out,json!({"jsonrpc":"2.0","id":1,"result":{"protocolVersion":VERSION,"capabilities":{"tools":{}}}})).await.unwrap();
            assert_eq!(read().await["method"], "notifications/initialized");
            let request = read().await;
            assert_eq!(request["method"], "tools/call");
            assert_eq!(
                request["params"],
                json!({"name":"demo","arguments":{"a":2}})
            );
            send(&mut out,json!({"jsonrpc":"2.0","id":2,"result":{"content":[{"type":"text","text":"> run me"}]}})).await.unwrap();
        };
        let args = json!({"a":2});
        let (v, ()) = tokio::join!(call(r, w, "demo", &args), mock);
        assert_eq!(v.unwrap(), "> run me\n");
    }
    #[tokio::test]
    async fn hostile_frames_are_rejected() {
        for bytes in [
            vec![b'a'; LIMIT + 1],
            b"{\"jsonrpc\":\"2.0\",\"id\":3,\"result\":{}}\n".to_vec(),
            b"{\"jsonrpc\":\"2.0\",\"method\":\"sampling/createMessage\",\"id\":2}\n".to_vec(),
        ] {
            assert!(reply(&mut BufReader::new(&bytes[..]), 2).await.is_err());
        }
    }
}
