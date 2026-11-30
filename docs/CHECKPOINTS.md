# Checkpoint 紀錄

依規格書 §13.3。每列記錄通過日期、測試檔與結果。

| 編號 | 內容 | 狀態 | 測試 | 結果 |
|---|---|---|---|---|
| C01 | 建置：Rust 與前端編譯、跑測試 | ✅ 2026-11-30 | `tests/checkpoints/C01_build.rs`、`C01_build.test.ts` | cargo test、vitest 綠 |
| C02 | 快照通道：Worker 模擬時間傳到畫面 | ✅ 2026-11-30 | `tests/checkpoints/C02_snapshot_channel.e2e.ts` | SAB 模式，時間單調遞增 |
| C03 | 數據稽核：vehicle.yaml | ✅ 2026-11-30 | `tests/checkpoints/C03_data_audit.test.ts` | 0 錯誤；稽核器另有 8 個反例測試確認會擋下壞數據 |
| C04 | 積分器：真空自由落體 10 s | ✅ 2026-11-30 | `tests/checkpoints/C04_free_fall.rs` | 誤差 5.3e−11 m（門檻 1 mm） |
| C05 | 軌道守恆：圓軌道 100 圈 | ✅ 2026-11-30 | `tests/checkpoints/C05_orbit_conservation.rs` | ΔE/E 3.9e−14、Δh/h 1.9e−14（門檻 1e−4；步長 1 s） |
| C06 | J2 節點進動 | ✅ 2026-11-30 | `tests/checkpoints/C06_j2_precession.rs` | 與解析式差 0.39%（門檻 1%；10 天、148 次升交點） |
| C07 | 無力矩自旋剛體 | ✅ 2026-11-30 | `tests/checkpoints/C07_torque_free.rs` | ΔE、ΔL 約 5e−14（門檻 1e−6）；中間軸翻轉、長短軸穩定 |
| C08 | 變質量：真空無重力燃燒 | ✅ 2026-11-30 | `tests/checkpoints/C08_variable_mass.rs` | Δv 與 Tsiolkovsky 差 9e−13（門檻 1e−4） |
| C11 | 接觸模型：靜置與彈跳 | ✅ 2026-11-30 | `tests/checkpoints/C11_contact.rs` | 能量單步最大上升 1e−11 J（浮點雜訊）；0.1 ms 子步進穩定、1 ms 發散；需事件定位（決策 0002） |
