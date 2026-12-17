# NeoRealX Bingo

## 構成
- `server/` … Railway に置くサーバー(Rust/axum)。参加者のスマホ画面(`/`)、スクリーン画面(`/screen`)、参加用QR(`/qr.svg`)を配信し、WebSocketで全員に同期します。
- `mac-app/` … 司会用のMacアプリ(Rust/tao+wry)。サーバーのスクリーン画面を、選んだモニターに全画面表示します。

## サーバーの環境変数(Railway の Variables に設定)
| 名前 | 内容 |
|---|---|
| HOST_KEY | 司会用の鍵(8文字以上。参加者に見せない) |
| JOIN_CODE | 参加用の合言葉(QRコードのURLに入る) |
| PUBLIC_URL | Railway で発行された公開URL(例 https://xxxx.up.railway.app) |
| DATA_DIR | 既定 /data。Railway のボリュームを /data に付けると、再起動しても状態が残る |

## 当日の流れ
1. Macアプリを起動 → スクリーンに全画面表示
2. Q で参加用QRを表示 → 参加者が名前を入力してカードを受け取る
3. Space で抽選。番号とユニフォーム(27種からランダム)が表示され、全員のスマホに届く
4. 参加者がビンゴボタンを押すと、スクリーンに名前が出る

キー: Space 抽選 / Q 参加QR / W ビンゴ一覧 / Z 直前の取り消し(2回押し) / R 抽選リセット(2回押し) / F 全画面 / M モニター切替 / Esc 表示を閉じる

## Macアプリのビルド
Rust を入れた Mac で:
```
cd mac-app
cargo build --release
./target/release/neorealx-bingo
```
初回起動で `~/Library/Application Support/NeoRealX Bingo/config.json` が作られるので、server_url と host_key を書き込んで再起動します。monitor は 0 が本体、1 以降が外部モニターです。

## 本番の設定
- サーバーの環境変数 HOST_KEY / JOIN_CODE は Railway の Variables にだけ置き、このリポジトリには書きません。
- Macアプリの設定は `mac-app/config.example.json` を `~/Library/Application Support/NeoRealX Bingo/config.json` にコピーし、server_url と host_key を書き込みます。
