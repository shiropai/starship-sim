# Checkpoint 紀錄

依規格書 §13.3。每列記錄通過日期、測試檔與結果。

| 編號 | 內容 | 狀態 | 測試 | 結果 |
|---|---|---|---|---|
| C01 | 建置：Rust 與前端編譯、跑測試 | ✅ 2026-11-30 | `tests/checkpoints/C01_build.rs`、`C01_build.test.ts` | cargo test、vitest 綠 |
| C02 | 快照通道：Worker 模擬時間傳到畫面 | ✅ 2026-11-30 | `tests/checkpoints/C02_snapshot_channel.e2e.ts` | SAB 模式，時間單調遞增 |
