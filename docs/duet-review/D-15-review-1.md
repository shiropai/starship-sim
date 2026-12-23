# D-15 監督審查 1（C92 積分器，PR #142，head 9bfb5e2）

**結論：物理與數值內容正確，問題 1、2 同意。補完下面「合併前必做」三件再送審，之後只比對差異。**

## 已確認

- **每個 RK4 子步都重新求外力。** `PoweredStep`、`CoastStep`、determinism 場景都用該子步的時間與狀態求推力、大氣、氣動力、重力；空速是 v − ω×r，ω 取自 `env/earth.rs`。
- **只剩會回報錯誤的版本。** `rk4_step`、`rk4_substeps`、`rk4_substeps_events` 已移除，核心與測試沒有遺留的呼叫。進入時檢查時間、步長、狀態；離開時檢查有限、質量為正。
- **收斂階數。** 監督另寫一份 RK4 重算受迫振盪，誤差與階數逐項相同（9.926e-6、6.890e-7、4.517e-8…；3.849、3.931、3.967…）。更粗一級（0.25 s）的階數是 3.624，也在 3.5 到 4.5 之內，所以從 0.125 s 起算不影響結論。整步凍結的反例降到 1 階，測試分得出來。
- **掠擦偵測。** 監督用 199 種穿入深度（0.02 到 4 nm，都在一個子步內進出）試，全部抓到。接觸力模型沒有動，C11 期望值與容差不變。
- **飛行結果不變。** 本機跑 13 個相關測試檔與 64 項核心單元測試，全部通過；`c112_ascent.json` 與入軌乾重報告逐位元不變。C82 與完整 cargo 以 CI 為準。
- **計時。** 本機原生程式每步 3.7 → 9.1 µs（四次求外力）。C48 的門檻是瀏覽器 80 µs，餘裕足夠，但 CI 的 e2e 這次沒跑到（前一步的 C56 先失敗），新 head 必須看到它通過。

## 四個問題的回答

1. `determinism_hash.txt` 重產：**同意**。場景的外力定義改了，雜湊必然改變。
2. `code_constants.yaml` 加 `3.0`：**同意**。
3. C56 失敗：**不是 D-15 的問題**。規格端把 CHECKPOINTS 的 C92 改成「進行中」。
4. wasm 例外的測試：**不選 (a) 也不選 (b)，改用現有的匯出。** 正式的 wasm 不應該為了測試多一個匯出；但通過條件明寫「wasm 匯出拋出例外」要有測試，不能留給 C93。`Sim.load_ascent(NaN, true)` 在 Rust 端回傳 `NotFinite("ship_dry")`，經過的就是同一條 `Result<_, JsError>` 路徑。同意新增 `tests/checkpoints/C92_wasm_error.test.ts`。

## 合併前必做

1. **新增 `tests/checkpoints/C92_wasm_error.test.ts`**，載入方式照 `C42_determinism.test.ts`：
   - `load_ascent` 給 NaN、0、−1、`undefined` 都拋出例外，訊息含 `ship_dry`；給合法值（取自 `Sim.ship_dry_mass_range()`）不拋。
   - 把真的 wasm 例外接上 Worker：用 `createSimWorker`（C93 測試的假環境寫法），讓 `step` 呼叫 `load_ascent(NaN, true)`，斷言主執行緒收到 `type: 'error'`、訊息含 `ship_dry`，而且迴圈停止。
   - 反例：合法輸入時沒有 error 訊息。
   - 檔頭照實寫：現有匯出沒有辦法讓非法狀態走到 RK4 裡面，所以 RK4 的 Err 由 Rust 測試涵蓋，這裡證明的是 Err 變成例外並送到主執行緒的路徑。
2. **等 PR #140 合併後併入 main。** 兩者在 `bench.rs`、`determinism.rs`、`determinism_hash.txt` 有衝突。解法固定如下，不需要另外判斷：
   - 地球常數全部用 #140 的：`EGM2008_GM`、`WGS84_A`、`WGS84_OMEGA`，都取自 `env::earth`；`6.371e6`、`6_371_000.0`、`MU_EARTH` 不得留下（C03 會擋）。
   - 求外力的方式全部用 D-15 的。
   - 雜湊在合併後的程式上重產，原生與 wasm 都要對上；PR 說明更新成新的前後值。
   - `c112_ascent.json` 與最新 main 逐位元比對。
3. **新 head 的 CI 四項全綠**，包含 e2e 的 C48。

## 小修（不擋，建議一起做）

- `hermite_dip` 每次呼叫都配置一個 `Vec`，`contact_gaps` 每個子步配置兩個。這是熱路徑，稽核 #13（C93）正在清這類配置。前者改成固定長度陣列即可；後者若要改介面，留給 C93，請在 PR 說明列出。
- `try_rk4_substeps_events` 只試最早的一個低點；它若其實沒碰到平面（內插誤差），同一子步裡另一個點較晚的真接觸會漏掉。依時間順序逐一試，第一個真的改變接觸狀態的才採用。
- `CoastStep::try_run` 的時間每次呼叫從 0 起算：目前不影響，照你的建議留到有隨時間變化的外力時再改，請在程式註解寫明。
