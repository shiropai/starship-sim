# D-82 審查 1（PR #89，673b18e）— 進行中（草稿）：裁定選 (a)，擴大範圍

審查者：監督（測試品質）｜日期：2026-12-18｜CI：除 offline（C74）外全綠；offline 紅燈是 spdf.gsfc.nasa.gov 連線逾時（curl 28），與本 PR 無關，已重跑

## 結論
**進行中（草稿）：裁定選 (a)，擴大範圍。**

## 審查
- Table 3-15 轉錄（91 列，文字層與頁面影像兩次核對 0 不符）可接受。
- **裁定 (a)：** 允許改 `tests/checkpoints/C113_env_tower_checks.rs` 與 `tests/checkpoints/C105_atmosphere_transition.rs`，只把列型別換成 Table 3-15（例如 `CvRow`），斷言意義不變；C113 的舊實作反例必須保留，並改成能抓到「仍用 Table 3-14 換算」的版本。
- **2.8 %：** 不改成只報告。範圍另加 `data/sensors.yaml` 的那一個欄位：R13-1 動壓預算的密度誤差改用 Table 3-15 在 12.8 km 的線性內插 2.334 %（標【推導】，附 Table 3-15 頁碼），第 (4) 項斷言保留（容許 0.05 %）。受影響的報告（C79 預算、`data/reports/*.json`）用既有工具或 UPDATE 開關重產，放在獨立 commit。
- `sigma_rel` 改完後，`TrueAtmosphere` 的密度散布也跟著改用 Table 3-15；與 D-86 不衝突（D-86 沒動 dispersion.rs），但後合併的一方要 rebase。
