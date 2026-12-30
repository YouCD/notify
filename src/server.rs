use serde::{Deserialize, Serialize};
use std::sync::mpsc::Sender;
use tiny_http::{Header, Response, Server};

use crate::estimate;
use crate::window::{Notification, Theme};

#[derive(Deserialize)]
struct Req {
    content: String,
    title: Option<String>,
}

#[derive(Serialize)]
struct Res {
    code: i32,
    message: String,
}

pub fn start(tx: Sender<Notification>, port: u16, _theme: Theme) {
    let addr = format!("0.0.0.0:{}", port);
    let server = match Server::http(&addr) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Failed to start HTTP server: {}", e);
            return;
        }
    };

    println!("HTTP server listening on http://{}", addr);
    println!(
        "Usage: curl -X POST http://localhost:{}/api/notify \\",
        port
    );
    println!("  -H 'Content-Type: application/json' \\");
    println!("  -d '{{\"content\": \"# Hello\\n**world**\"}}'");

    for mut request in server.incoming_requests() {
        let url = request.url().to_string();
        let method = request.method().as_str().to_string();

        let resp = if method != "POST" {
            json(405, -1, "only POST allowed")
        } else if url != "/api/notify" {
            json(404, -1, "not found")
        } else {
            let mut body = String::new();
            if request.as_reader().read_to_string(&mut body).is_err() {
                json(400, -1, "failed to read body")
            } else {
                match serde_json::from_str::<Req>(&body) {
                    Ok(req) if req.content.trim().is_empty() => {
                        json(400, -1, "content is required")
                    }
                    Ok(req) => {
                        // 不再渲染 HTML：源文本直接交给 zorite-markdown，
                        // 这里只做标题提取与高度估算
                        let est_h = estimate::estimate_height(&req.content);
                        let title = req
                            .title
                            .clone()
                            .or_else(|| extract_title(&req.content))
                            .unwrap_or_else(|| "通知".to_string());

                        let _ = tx.send(Notification {
                            title,
                            source: req.content,
                            est_h,
                        });
                        json(200, 0, "ok")
                    }
                    Err(e) => json(400, -1, &format!("invalid json: {}", e)),
                }
            }
        };

        let _ = request.respond(resp);
    }
}

fn extract_title(md: &str) -> Option<String> {
    for line in md.lines() {
        let t = line.trim();
        if let Some(s) = t.strip_prefix("# ") {
            return Some(s.trim().to_string());
        }
        if let Some(s) = t.strip_prefix("## ") {
            return Some(s.trim().to_string());
        }
    }
    None
}

fn json(status: u16, code: i32, msg: &str) -> Response<std::io::Cursor<Vec<u8>>> {
    let body = serde_json::to_string(&Res {
        code,
        message: msg.to_string(),
    })
    .unwrap();
    let ct = Header::from_bytes(&b"Content-Type"[..], &b"application/json; charset=utf-8"[..])
        .unwrap();
    Response::from_string(body)
        .with_status_code(status.try_into().unwrap_or(200))
        .with_header(ct)
}