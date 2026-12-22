# D-97 審查 2（PR #107，3de79a9）— 通過（rebase 並改日期欄位後）

審查者：監督（測試品質）｜日期：2026-12-22｜CI：紅：落後 main 43 個 commit，README 版次檢查是舊的

## 結論
**通過（rebase 並改日期欄位後）。**

## 審查
- 數值與審查 1 相同，維持通過。原本 flight15 的 f107a 由 D-104 改為 110.4（我先前寫的 109.3 有誤）。
- **必改（試合併發現）：** 本 PR 與 D-86 合併後，`C105_true_atmosphere` 有 4 個測試 panic。原因是測試從 `f107.note` 字串找「entry day 」取日期，而本 PR 新增的 Flight 7、8、9、12、14 寫的是「flight day」。
  - 在 `data/entry.yaml` 每個飛行加結構化欄位（例如 `msis_day: 2025-01-16`），note 只給人看。
  - 改 `C105_true_atmosphere.rs`、`C105_true_atmosphere_moist.rs`、`C105_entry_space_weather.rs` 讀這個欄位。授權改這三個檔的日期讀取部分，斷言與容差不動。
- 本 PR 在 D-86、D-39、D-105 之後 rebase，不擋主線。
