# D-82 審查 3（PR #89，9553ef5）— 通過（主線之後合併）

審查者：監督（測試品質）｜日期：2026-12-22｜CI：全綠

## 結論
**通過（主線之後合併）。**

## 審查
- 只新增授權條目，物理內容與審查 2 相同。
- **合併順序：排在 D-39、D-85、D-86、D-105 之後。** 本 PR 把 `ExtremeRow` 換成 `CvRow`（Table 3-15）。我試合併時，`C105_true_atmosphere`、`C105_true_atmosphere_moist`、`C105_entry_space_weather` 都編譯失敗，`C50_entry_guidance` 也匯入舊型別。
- 主線合併後請 rebase，把上述測試改讀 `tm2008_table3_15.yaml`，並重產 C50 報表（σ 改變，Monte Carlo 數字會動）。

> **2026-12-22 更正：** 上面說「C50 報表會動」是錯的。C50 的 Monte Carlo 用自己的 `density_scale`，`density_sigmas` 為 0，不受 σ 表影響，不必重產。D-82 已先合併，舊型別改由 D-39、D-105 處理，見 docs/reviews/test-review-2026-12-22-a.md 第 4 節。
