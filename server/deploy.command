#!/bin/bash
# NeoRealX Bingo サーバーを Railway にアップロードする(ダブルクリックで実行)
cd "$(dirname "$0")"
if ! command -v railway >/dev/null; then
  if command -v brew >/dev/null; then brew install railway; else npm i -g @railway/cli; fi
fi
railway whoami >/dev/null 2>&1 || railway login
railway up --detach --project 17c4383f-7671-47d1-a4d3-b69d965b3312 --environment 971edaa8-e64c-4e97-9f3f-217c30f90bb3 --service 83b4cd54-c8b0-4026-85a0-f5056fcdd205
echo; echo "アップロードしました。数分後に https://bingo-server-production-c9c2d13a.up.railway.app/health が ok になれば完了です。"
read -n 1 -s -r -p "何かキーを押すと閉じます"
