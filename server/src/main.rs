//! NeoRealX Bingo サーバー
//! 参加者のスマホ画面と、司会(Mac)のスクリーン画面に WebSocket で状態を配信する。
//!
//! 環境変数
//!   PORT        待ち受けポート(Railway が自動で設定)
//!   PUBLIC_URL  参加用URLの基点(例: https://bingo.up.railway.app)。QRコードに使う
//!   JOIN_CODE   参加用の合言葉。QRコードのURLに含める
//!   HOST_KEY    司会用の鍵。スクリーン画面とMacアプリが使う
//!   DATA_DIR    状態を保存するフォルダ(Railway のボリュームを推奨。無ければ保存しない)

use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        Path, Query, State,
    },
    http::{header, StatusCode},
    response::{Html, IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use futures::{SinkExt, StreamExt};
use rand::{seq::SliceRandom, Rng};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::{
    collections::{BTreeSet, HashMap},
    path::PathBuf,
    sync::Arc,
};
use tokio::sync::{broadcast, Mutex};

const UNIFORM_COUNT: u8 = 27;
const MAX_PLAYERS: usize = 300;
const MAX_NAME: usize = 20;

#[derive(Clone, Serialize, Deserialize)]
struct Player {
    id: String,
    secret: String,
    name: String,
    /// 列ごと(B,I,N,G,O)に5つずつ。中央(N列の3つ目)は0 = FREE
    card: [[u8; 5]; 5],
    marked: BTreeSet<u8>,
    bingo_at: Option<usize>,
    /// 参加番号(1から)
    #[serde(default)]
    no: usize,
}

#[derive(Default, Serialize, Deserialize)]
struct Game {
    players: HashMap<String, Player>,
    drawn: Vec<u8>,
    uniforms: Vec<u8>,
    /// ビンゴ宣言の順番(プレイヤーID)
    winners: Vec<String>,
    /// 司会がリールを回している最中か(番号はまだ決まっていない)
    #[serde(default)]
    spinning: bool,
    /// スタート演出のあと(ゲーム画面)か
    #[serde(default)]
    started: bool,
    /// スマホに見せてよい抽選数(スクリーンからの合図で増える)
    #[serde(default)]
    revealed: usize,
}

struct App {
    game: Mutex<Game>,
    tx: broadcast::Sender<String>,
    join_code: String,
    host_key: String,
    public_url: String,
    data_file: Option<PathBuf>,
}

type Shared = Arc<App>;

fn token(len: usize) -> String {
    const CH: &[u8] = b"abcdefghijkmnpqrstuvwxyz23456789";
    let mut r = rand::thread_rng();
    (0..len).map(|_| CH[r.gen_range(0..CH.len())] as char).collect()
}

fn new_card() -> [[u8; 5]; 5] {
    let mut r = rand::thread_rng();
    let mut card = [[0u8; 5]; 5];
    for (c, col) in card.iter_mut().enumerate() {
        let lo = c as u8 * 15 + 1;
        let mut pool: Vec<u8> = (lo..lo + 15).collect();
        pool.shuffle(&mut r);
        col.copy_from_slice(&pool[..5]);
    }
    card[2][2] = 0;
    card
}

/// 揃っているラインの数と、リーチ(あと1つ)の数
fn lines(card: &[[u8; 5]; 5], drawn: &BTreeSet<u8>) -> (usize, usize) {
    let hit = |c: usize, r: usize| card[c][r] == 0 || drawn.contains(&card[c][r]);
    let mut all: Vec<[(usize, usize); 5]> = Vec::new();
    for i in 0..5 {
        all.push(std::array::from_fn(|k| (i, k)));
        all.push(std::array::from_fn(|k| (k, i)));
    }
    all.push(std::array::from_fn(|k| (k, k)));
    all.push(std::array::from_fn(|k| (k, 4 - k)));
    let (mut bingo, mut reach) = (0, 0);
    for l in all {
        let n = l.iter().filter(|&&(c, r)| hit(c, r)).count();
        if n == 5 {
            bingo += 1
        } else if n == 4 {
            reach += 1
        }
    }
    (bingo, reach)
}

impl Game {
    fn drawn_set(&self) -> BTreeSet<u8> {
        self.drawn.iter().copied().collect()
    }
    /// スマホに見せてよい番号
    fn shown(&self) -> &[u8] {
        &self.drawn[..self.revealed.min(self.drawn.len())]
    }
    fn shown_set(&self) -> BTreeSet<u8> {
        self.shown().iter().copied().collect()
    }
    fn player_view(&self, p: &Player) -> serde_json::Value {
        let (bingo, reach) = lines(&p.card, &self.shown_set());
        json!({"type":"me","id":p.id,"name":p.name,"no":p.no,"card":p.card,"marked":p.marked,
               "bingo":bingo,"reach":reach,"declared":p.bingo_at.is_some(),
               "rank": self.winners.iter().position(|w| *w == p.id).map(|i| i + 1)})
    }
    fn public(&self) -> serde_json::Value {
        json!({"type":"state","drawn":self.shown(),"uniform":self.uniforms.get(self.shown().len().wrapping_sub(1)),
               "players":self.players.len(),
               "winners": self.winners.iter().filter_map(|w| self.players.get(w)).map(|p| &p.name).collect::<Vec<_>>()})
    }
    fn host_view(&self) -> serde_json::Value {
        let d = self.drawn_set();
        let mut reach_count = 0;
        let mut list: Vec<_> = self
            .players
            .values()
            .map(|p| {
                let (b, r) = lines(&p.card, &d);
                if r > 0 && b == 0 {
                    reach_count += 1
                }
                json!({"name":p.name,"bingo":b,"reach":r,"declared":p.bingo_at.is_some()})
            })
            .collect();
        list.sort_by(|a, b| a["name"].as_str().cmp(&b["name"].as_str()));
        let mut v = self.public();
        v["type"] = json!("host");
        v["drawn"] = json!(self.drawn);
        v["uniform"] = json!(self.uniforms.last());
        v["spinning"] = json!(self.spinning);
        v["started"] = json!(self.started);
        let mut entries: Vec<_> = self.players.values().map(|p| json!({"name":p.name,"no":p.no})).collect();
        entries.sort_by_key(|e| e["no"].as_u64());
        v["entries"] = json!(entries);
        v["reachCount"] = json!(reach_count);
        v["list"] = json!(list);
        v
    }
}

impl App {
    async fn save(&self, g: &Game) {
        if let Some(f) = &self.data_file {
            if let Ok(s) = serde_json::to_string(g) {
                let tmp = f.with_extension("tmp");
                if tokio::fs::write(&tmp, s).await.is_ok() {
                    let _ = tokio::fs::rename(&tmp, f).await;
                }
            }
        }
    }
    fn notify(&self) {
        let _ = self.tx.send("changed".into());
    }
}

#[tokio::main]
async fn main() {
    let env = |k: &str, d: &str| std::env::var(k).unwrap_or_else(|_| d.to_string());
    let data_file = std::env::var("DATA_DIR").ok().map(|d| PathBuf::from(d).join("state.json"));
    let game = match &data_file {
        Some(f) => std::fs::read_to_string(f)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default(),
        None => Game::default(),
    };
    let mut game = game;
    if game.revealed > game.drawn.len() || (game.revealed == 0 && !game.drawn.is_empty() && !game.spinning) { game.revealed = game.drawn.len(); }
    let host_key = env("HOST_KEY", "");
    let join_code = env("JOIN_CODE", "");
    if host_key.len() < 8 || join_code.is_empty() {
        eprintln!("HOST_KEY(8文字以上) と JOIN_CODE を設定してください");
        std::process::exit(1);
    }
    let (tx, _) = broadcast::channel(64);
    let app = Arc::new(App {
        game: Mutex::new(game),
        tx,
        join_code,
        host_key,
        public_url: env("PUBLIC_URL", "http://localhost:8080").trim_end_matches('/').to_string(),
        data_file,
    });

    let router = Router::new()
        .route("/", get(|| async { Html(include_str!("../static/play.html")) }))
        .route("/screen", get(|| async { Html(include_str!("../static/screen.html")) }))
        .route("/uniforms.js", get(|| async { ([(header::CONTENT_TYPE, "text/javascript")], include_str!("../static/uniforms.js")) }))
        .route("/logo.png", get(|| async { ([(header::CONTENT_TYPE, "image/png"), (header::CACHE_CONTROL, "max-age=86400")], include_bytes!("../static/logo.png").as_slice()) }))
        .route("/qr.svg", get(qr))
        .route("/health", get(|| async { "ok" }))
        .route("/api/join", post(join))
        .route("/api/me", get(me_check))
        .route("/ws", get(ws_player))
        .route("/ws/host", get(ws_host))
        .route("/audio/:name", get(audio_get).put(audio_put))
        .layer(axum::extract::DefaultBodyLimit::max(80 * 1024 * 1024))
        .with_state(app);

    let addr = format!("0.0.0.0:{}", env("PORT", "8080"));
    println!("listening on {addr}");
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, router).await.unwrap();
}

async fn qr(State(app): State<Shared>) -> Response {
    let url = format!("{}/?code={}", app.public_url, app.join_code);
    let code = qrcode::QrCode::new(url.as_bytes()).unwrap();
    let svg = code.render::<qrcode::render::svg::Color>().min_dimensions(400, 400).quiet_zone(true).build();
    ([(header::CONTENT_TYPE, "image/svg+xml")], svg).into_response()
}

#[derive(Deserialize)]
struct JoinReq {
    code: String,
    name: String,
}

async fn join(State(app): State<Shared>, Json(req): Json<JoinReq>) -> Response {
    if req.code != app.join_code {
        return (StatusCode::FORBIDDEN, Json(json!({"error":"参加コードが違います。QRコードを読み直してください。"}))).into_response();
    }
    let name: String = req.name.trim().chars().filter(|c| !c.is_control()).take(MAX_NAME).collect();
    if name.is_empty() {
        return (StatusCode::BAD_REQUEST, Json(json!({"error":"名前を入力してください。"}))).into_response();
    }
    let mut g = app.game.lock().await;
    if g.players.len() >= MAX_PLAYERS {
        return (StatusCode::BAD_REQUEST, Json(json!({"error":"参加者の上限に達しました。"}))).into_response();
    }
    let no = g.players.len() + 1;
    let p = Player { id: token(10), secret: token(24), name, card: new_card(), marked: BTreeSet::new(), bingo_at: None, no };
    let out = json!({"id":p.id,"secret":p.secret});
    g.players.insert(p.id.clone(), p);
    app.save(&g).await;
    drop(g);
    app.notify();
    Json(out).into_response()
}

#[derive(Deserialize)]
struct PlayerQ {
    id: String,
    secret: String,
}

async fn me_check(State(app): State<Shared>, Query(q): Query<PlayerQ>) -> StatusCode {
    if app.game.lock().await.players.get(&q.id).is_some_and(|p| p.secret == q.secret) { StatusCode::OK } else { StatusCode::UNAUTHORIZED }
}

async fn ws_player(State(app): State<Shared>, Query(q): Query<PlayerQ>, ws: WebSocketUpgrade) -> Response {
    let ok = app.game.lock().await.players.get(&q.id).is_some_and(|p| p.secret == q.secret);
    if !ok {
        return (StatusCode::UNAUTHORIZED, "unknown player").into_response();
    }
    ws.on_upgrade(move |s| player_loop(app, q.id, s))
}

async fn player_loop(app: Shared, id: String, socket: WebSocket) {
    let (mut out, mut inp) = socket.split();
    let mut rx = app.tx.subscribe();
    let snapshot = |g: &Game| -> Option<String> {
        let p = g.players.get(&id)?;
        Some(json!([g.public(), g.player_view(p)]).to_string())
    };
    if let Some(s) = snapshot(&*app.game.lock().await) {
        if out.send(Message::Text(s)).await.is_err() {
            return;
        }
    } else {
        return;
    }
    loop {
        tokio::select! {
            msg = inp.next() => {
                let Some(Ok(Message::Text(t))) = msg else {
                    if matches!(msg, Some(Ok(_))) { continue } else { break }
                };
                let Ok(v) = serde_json::from_str::<serde_json::Value>(&t) else { continue };
                let mut g = app.game.lock().await;
                let drawn = g.shown_set();
                let winners_len = g.winners.len();
                let Some(p) = g.players.get_mut(&id) else { break };
                let mut changed = false;
                if let Some(n) = v["mark"].as_u64() {
                    let n = n as u8;
                    if p.card.iter().flatten().any(|&x| x == n) && drawn.contains(&n) {
                        p.marked.insert(n);
                        changed = true;
                    }
                }
                if v["bingo"].as_bool() == Some(true) && p.bingo_at.is_none() && lines(&p.card, &drawn).0 > 0 {
                    p.bingo_at = Some(winners_len);
                    let pid = p.id.clone();
                    g.winners.push(pid);
                    changed = true;
                }
                if changed {
                    app.save(&g).await;
                    drop(g);
                    app.notify();
                }
            }
            r = rx.recv() => {
                match r {
                    Ok(_) | Err(broadcast::error::RecvError::Lagged(_)) => {
                        let Some(s) = snapshot(&*app.game.lock().await) else { break };
                        if out.send(Message::Text(s)).await.is_err() { break }
                    }
                    Err(_) => break,
                }
            }
        }
    }
}

#[derive(Deserialize)]
struct HostQ {
    key: String,
}

async fn ws_host(State(app): State<Shared>, Query(q): Query<HostQ>, ws: WebSocketUpgrade) -> Response {
    if q.key != app.host_key {
        return (StatusCode::UNAUTHORIZED, "bad key").into_response();
    }
    ws.on_upgrade(move |s| host_loop(app, s))
}

async fn host_loop(app: Shared, socket: WebSocket) {
    let (mut out, mut inp) = socket.split();
    let mut rx = app.tx.subscribe();
    let view = |g: &Game, app: &App| {
        let mut v = g.host_view();
        v["joinUrl"] = json!(format!("{}/?code={}", app.public_url, app.join_code));
        v.to_string()
    };
    if out.send(Message::Text(view(&*app.game.lock().await, &app))).await.is_err() {
        return;
    }
    loop {
        tokio::select! {
            msg = inp.next() => {
                let Some(Ok(Message::Text(t))) = msg else {
                    if matches!(msg, Some(Ok(_))) { continue } else { break }
                };
                let Ok(v) = serde_json::from_str::<serde_json::Value>(&t) else { continue };
                let mut g = app.game.lock().await;
                match v["cmd"].as_str() {
                    Some("start") => { g.started = true; }
                    // スクリーンからの合図(ストップの3秒後): ここで初めてスマホに番号を見せる
                    Some("reveal") => { g.revealed = g.drawn.len(); }
                    Some("lobby") => { g.started = false; g.spinning = false; }
                    // 回し始め: 番号はまだ決めない
                    Some("spin") => {
                        if g.drawn.len() >= 75 || g.spinning { continue }
                        g.revealed = g.drawn.len();
                        g.spinning = true;
                    }
                    // ストップ: この瞬間にサーバーが番号を決める
                    Some("stop") | Some("draw") => {
                        g.spinning = false;
                        let left: Vec<u8> = (1..=75).filter(|n| !g.drawn.contains(n)).collect();
                        if let Some(&n) = left.choose(&mut rand::thread_rng()) {
                            let prev = g.uniforms.last().copied();
                            let mut u = rand::thread_rng().gen_range(1..=UNIFORM_COUNT);
                            while Some(u) == prev { u = rand::thread_rng().gen_range(1..=UNIFORM_COUNT); }
                            g.drawn.push(n);
                            g.uniforms.push(u);
                        }
                    }
                    Some("undo") => {
                        g.spinning = false;
                        if let Some(n) = g.drawn.pop() {
                            g.uniforms.pop();
                            g.revealed = g.revealed.min(g.drawn.len());
                            for p in g.players.values_mut() { p.marked.remove(&n); }
                        }
                    }
                    Some("reset") => {
                        // 参加者とカードは残し、抽選と穴あけだけを初期化する
                        g.drawn.clear(); g.uniforms.clear(); g.winners.clear(); g.spinning = false; g.revealed = 0;
                        for p in g.players.values_mut() { p.marked.clear(); p.bingo_at = None; }
                    }
                    Some("reset_all") => { *g = Game::default(); }
                    _ => continue,
                }
                app.save(&g).await;
                drop(g);
                app.notify();
            }
            r = rx.recv() => {
                match r {
                    Ok(_) | Err(broadcast::error::RecvError::Lagged(_)) => {
                        let s = view(&*app.game.lock().await, &app);
                        if out.send(Message::Text(s)).await.is_err() { break }
                    }
                    Err(_) => break,
                }
            }
        }
    }
}

// ===== 効果音・BGM =====
// 音源はリポジトリに入れず、ボリューム(DATA_DIR/audio)に置く。読み書きとも司会用の鍵が必要。
const AUDIO_FILES: &[&str] = &[
    "join.wav", "letsbingo.wav", "reelstart.wav", "reelloop.wav", "reelstop.wav", "confirm.wav",
    "bgm_wait.flac", "game1.mp3", "game2.mp3", "game3.mp3", "game4.mp3",
];
fn audio_path(app: &App, name: &str) -> Option<PathBuf> {
    if !AUDIO_FILES.contains(&name) { return None; }
    app.data_file.as_ref().and_then(|f| f.parent()).map(|d| d.join("audio").join(name))
}
async fn audio_get(State(app): State<Shared>, Path(name): Path<String>, Query(q): Query<HostQ>) -> Response {
    if q.key != app.host_key { return StatusCode::FORBIDDEN.into_response(); }
    let Some(path) = audio_path(&app, &name) else { return StatusCode::NOT_FOUND.into_response() };
    match tokio::fs::read(&path).await {
        Ok(b) => {
            let ct = if name.ends_with(".wav") { "audio/wav" } else if name.ends_with(".flac") { "audio/flac" } else { "audio/mpeg" };
            ([(header::CONTENT_TYPE, ct), (header::CACHE_CONTROL, "private, max-age=3600")], b).into_response()
        }
        Err(_) => StatusCode::NOT_FOUND.into_response(),
    }
}
async fn audio_put(State(app): State<Shared>, Path(name): Path<String>, Query(q): Query<HostQ>, body: axum::body::Bytes) -> StatusCode {
    if q.key != app.host_key { return StatusCode::FORBIDDEN; }
    let Some(path) = audio_path(&app, &name) else { return StatusCode::NOT_FOUND };
    if let Some(d) = path.parent() { if tokio::fs::create_dir_all(d).await.is_err() { return StatusCode::INTERNAL_SERVER_ERROR; } }
    let tmp = path.with_extension("tmp");
    if tokio::fs::write(&tmp, &body).await.is_err() || tokio::fs::rename(&tmp, &path).await.is_err() { return StatusCode::INTERNAL_SERVER_ERROR; }
    StatusCode::OK
}
