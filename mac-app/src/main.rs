//! NeoRealX Bingo 司会用アプリ(macOS)
//! サーバーのスクリーン画面(/screen)を、選んだモニターに全画面で表示する。
//!
//! 設定ファイル: ~/Library/Application Support/NeoRealX Bingo/config.json
//!   { "server_url": "https://xxxx.up.railway.app", "host_key": "司会用の鍵", "monitor": 1 }
//! monitor は 0 が本体の画面、1 以降が外部モニター/プロジェクター。
//! 初回起動時に設定ファイルのひな形を作り、その場所を画面に表示する。
//!
//! 画面上のキー: Space 抽選 / Q 参加QR / W ビンゴ一覧 / Z 取り消し / R リセット
//!               F 全画面の切り替え / M 次のモニターへ移動 / Cmd+Q 終了

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tao::{
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder},
    window::{Fullscreen, WindowBuilder},
};
use wry::WebViewBuilder;

#[derive(Serialize, Deserialize)]
struct Config {
    server_url: String,
    host_key: String,
    #[serde(default = "default_monitor")]
    monitor: usize,
}
fn default_monitor() -> usize {
    1
}

fn config_path() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(home).join("Library/Application Support/NeoRealX Bingo/config.json")
}

fn load_config() -> Result<Config, String> {
    let path = config_path();
    match std::fs::read_to_string(&path) {
        Ok(s) => {
            let c: Config = serde_json::from_str(&s).map_err(|e| format!("設定ファイルの書き方が正しくありません: {e}\n{}", path.display()))?;
            if c.server_url.contains("ここに") || c.host_key.contains("ここに") || c.host_key.is_empty() {
                return Err(format!("設定ファイルに server_url と host_key を書き込んでください。\n{}", path.display()));
            }
            Ok(c)
        }
        Err(_) => {
            let tmpl = Config { server_url: "ここにRailwayのURL".into(), host_key: "ここに司会用の鍵".into(), monitor: 1 };
            let _ = std::fs::create_dir_all(path.parent().unwrap());
            let _ = std::fs::write(&path, serde_json::to_string_pretty(&tmpl).unwrap());
            Err(format!("設定ファイルを作成しました。server_url と host_key を書き込んでから、もう一度起動してください。\n{}", path.display()))
        }
    }
}

fn message_page(msg: &str) -> String {
    let esc = msg.replace('&', "&amp;").replace('<', "&lt;").replace('\n', "<br>");
    format!(r#"<!doctype html><meta charset="utf-8"><body style="margin:0;background:#030942;color:#fff;font:20px -apple-system,sans-serif;display:flex;align-items:center;justify-content:center;height:100vh;text-align:center;line-height:1.8"><div><b style="font-size:28px">NeoRealX Bingo</b><br><br>{esc}</div></body>"#)
}

enum UserEvent {
    ToggleFullscreen,
    NextMonitor,
}

fn main() -> wry::Result<()> {
    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();
    let monitors: Vec<_> = event_loop.available_monitors().collect();

    let config = load_config();
    let mut current = config.as_ref().map(|c| c.monitor).unwrap_or(0).min(monitors.len().saturating_sub(1));
    let target = monitors.get(current).cloned();

    let window = WindowBuilder::new()
        .with_title("NeoRealX Bingo")
        .with_inner_size(tao::dpi::LogicalSize::new(1280.0, 720.0))
        .build(&event_loop)
        .expect("ウィンドウを作れませんでした");
    if let Some(m) = &target {
        window.set_outer_position(m.position());
    }

    let builder = WebViewBuilder::new()
        .with_background_color((3, 9, 66, 255))
        .with_ipc_handler(move |req| {
            let _ = match req.body().as_str() {
                "toggle_fullscreen" => proxy.send_event(UserEvent::ToggleFullscreen),
                "next_monitor" => proxy.send_event(UserEvent::NextMonitor),
                _ => Ok(()),
            };
        });
    let builder = match &config {
        Ok(c) => {
            let url = format!("{}/screen?key={}", c.server_url.trim_end_matches('/'), url_encode(&c.host_key));
            builder.with_url(url)
        }
        Err(msg) => builder.with_html(message_page(msg)),
    };
    let _webview = builder.build(&window)?;

    if config.is_ok() {
        window.set_fullscreen(Some(Fullscreen::Borderless(target)));
    }

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => *control_flow = ControlFlow::Exit,
            Event::UserEvent(UserEvent::ToggleFullscreen) => {
                if window.fullscreen().is_some() {
                    window.set_fullscreen(None)
                } else {
                    window.set_fullscreen(Some(Fullscreen::Borderless(monitors.get(current).cloned())))
                }
            }
            Event::UserEvent(UserEvent::NextMonitor) => {
                if !monitors.is_empty() {
                    current = (current + 1) % monitors.len();
                    let m = monitors[current].clone();
                    window.set_fullscreen(None);
                    window.set_outer_position(m.position());
                    window.set_fullscreen(Some(Fullscreen::Borderless(Some(m))));
                }
            }
            _ => {}
        }
    });
}

fn url_encode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}
