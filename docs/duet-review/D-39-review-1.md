# D-39 審查 1（PR #35，8474862）— 進行中（草稿）：裁定範圍

審查者：監督（測試品質）｜日期：2026-12-17｜狀態：草稿

## 結論
**進行中（草稿）：裁定範圍。**

## 審查
**範圍（問題）：選 (a)。** 通過條件是 entry.rs 不再寫死 F10.7、Ap，所以舊路徑要拿掉。放行下列檔案：`data/code_constants.yaml`（刪掉對應計數與 `iyd: 172` 規則）、`core/src/gnc/c113_unchecked.rs`、`tests/checkpoints/C50_entry_guidance.rs`、`C113_input_checks.rs`、`C91_numerical_guards.rs`、`C76_rotating_earth.rs`。
- C50 改用新介面：導引用 NominalAtmosphere，模擬用 TrueAtmosphere。`c50_entry_heat.json` 重新產生，PR 說明逐條寫出每項結果改了多少、為什麼。
**地點（第二個問題）：不能用 Starbase。** 80–120 km 的 NRLMSISE 密度和經緯度、地方太陽時有關，Flight 10–15 的再入在印度洋上空。
- 每次飛行的地點要用有來源的落點或危險區座標，例如 SpaceX 飛行頁或 FAA／航行警告，附頁碼或時間戳。
- 只找得到「印度洋」這種描述時，取有來源的危險區中心，標【非正規】。同時報告 Starbase 與該點在 80、100、120 km 的密度差（只報告）。
- 找不到就標 unverified，C50 的再入結果標只報告。
