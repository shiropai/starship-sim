# G-22 審查 1（PR #112，e93cafd）— 通過

審查者：監督（測試品質）｜日期：2026-12-22｜CI：全綠；文件 PR

## 結論
**通過。**

## 審查
- `super_heavy.propellant_mass_block2` = 3,400 t，出自 SpaceX 官網 2025-05-30 快照，與 repo 已採用的 Block 2 Ship 1,500 t 是同一頁。3,650 t 屬於 V3。Wikipedia 的矛盾已解釋清楚，可以改為 sourced。
- `ship.dry_mass_block3`【找不到】成立，C85 仍要由 Block 2 推估並標示。
- **限制：** Reddit 的 161 ± 3.6 t 是論壇推算，±3.6 t 只是五次飛行之間的離散，不含模型誤差。它也用到 Flight 7–11 的遙測，和我們的校準（Flight 10）、留出驗證（Flight 11）是同一批資料，**不得**當獨立佐證或先驗範圍，只能寫在 search_log。
- V4 高度不在產品範圍，照建議移出執行期參數。
- 可合併（合併等 Nicholas 本人同意）。上面的更正由使用這些數值的檢查點負責落實。
