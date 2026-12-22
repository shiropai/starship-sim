# G-27 審查 1（PR #118，e67dbc0）— 通過

審查者：監督（測試品質）｜日期：2026-12-22｜CI：全綠；文件 PR

## 結論
**通過。**

## 審查
- 我用程式把每一筆「計畫值」與原文的 HH:MM:SS 對過，全部相符。Flight 14 的濺落時刻也對過 Jonathan's Space Report 860：發射 12:48:59 UTC，3 小時 8 分後濺落。
- **Flight 14 確認是 V3（B21／S41，Raptor 3）。** `validation.yaml` 的「unconfirmed」可以改掉。它有一具助推器引擎與一具 RVac 提早熄火，所以不算正常上升，不能當乾淨的留出驗證。
- **確認我方資料錯誤：** `data/vehicle.yaml` 的 Flight 7 有 6 筆從直播逐格量到的時刻被標成 `planned: true`（meco、hot_staging、boostback_start、boostback_end、booster_landing_burn_start、booster_catch）。這是實測值，請製作端改成 `planned: false`，並在 `C130_launch_times_and_orbit.test.ts` 加一條：Flight 7 來源為 F7_WEBCAST 的事件必須是 `planned: false`（現在的測試只查 Flight 11、12、13、15，所以沒抓到）。`ship_loss_of_telemetry` 是實際事件，也一併檢查。
- **不得**拿計畫值當驗證目標。V3 的實測時刻目前只有第三方分鐘級數字；要用於 C34、C35，製作端得逐格量 Flight 13、15 的官方直播。
- V3 的節奏與 Block 2 差很多：Flight 15 計畫 MECO T+139 s、熱分離 T+141 s，Flight 11 是 157 s、159 s。C112 是 V3 上升段，不能用 Block 2 的時刻。
- 可合併（合併等 Nicholas 本人同意）。上面的更正由使用這些數值的檢查點負責落實。
