# starship-sim

非官方的 Starship 全任務模擬器與 Raptor 3 引擎模擬器，所有實體參數只取自公開來源（見 `data/vehicle.yaml`）。

**非官方、依公開資料。與 SpaceX 無關，不代表其內部數據。**

## 結構（規格書 §9.3）

| 路徑 | 內容 |
|---|---|
| `core/` | Rust 物理核心（編譯為 WebAssembly） |
| `web/` | React + TypeScript 前端，模擬在 Web Worker 執行 |
| `data/vehicle.yaml` | 載具、引擎與飛行時間軸參數，每項附來源 |
| `tests/checkpoints/` | C01–C44 checkpoint 測試（規格書 §13） |
| `tools/` | Python 離線工具 |
| `docs/` | 設計決策與 checkpoint 紀錄 |

## 開發

需要 Rust（含 `wasm32-unknown-unknown` target）、wasm-pack、Node.js。

```bash
npm ci
npm run dev          # 編譯 WASM 並啟動開發伺服器
cargo test           # Rust 物理測試
npx vitest run       # 前端與數據稽核測試
npx playwright test  # 端對端測試（需先 npx vite build）
```

## 數據規則

1. 實體參數必須附公開來源網址才能使用。
2. 模擬器自己的可調設定標 `design`（設計參數）。
3. 有實體意義但尚無可靠來源的值標 `unverified`，程式不得直接使用。
4. 畫面無資料時顯示 `--`，不放示範數字。
