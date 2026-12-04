# R10-2：噴泉區（We ≥ 4）沉降的依據搜尋（2026-12-05）

## 搜尋結果
- NTRS 搜尋「liquid reorientation geyser」：Hung 等人 1990–1992 年的一系列論文（19910025488、19920049570、19920067637、19930048568 等）是液氫重新定位的 CFD 研究，不是落塔實驗關聯式。
- **Sumner, I. E., Liquid propellant reorientation in a low-gravity environment, NASA Lewis 1978（NTRS 19780021464）**：把 TN D-3789 的經驗分析延伸到 Weber 數 4–10，也就是會形成小噴泉、之後消散進液面的情況。摘要寫明預測的重新定位時間和未發表的落塔數據相符。附錄 A 式 (A11)（噴泉形成到消散的時間）只依據 3 次試驗（tests 1、5、7）；式 (A19)（液膜離開壁面的時間）作者自己說「at best」只是粗略近似，也沒有落塔數據證實。
- 適用範圍：We 4–10，小尺寸實驗貯箱（例如半徑 3.22 cm）。

## 對 Starship 的適用性
9 m 直徑的 LOX 貯箱（R = 4.5 m）在 a = 1e−5 到 1e−2 m/s² 時，Bo 很大，V0 ≈ 0.48√(aR)，a_L ≈ 0.875 a；以液體行程 4 m、β = 1.15e−5 m³/s² 估算，We ≈ 2.7×10⁶ a，也就是 27 到 2.7×10⁴，遠超過 Sumner 的 4–10。所以這個延伸不能用。

## 處理
- 程式：`fluid::settling::reorientation::burn_settling` 把噴泉區判為 `Unverified { weber }`；`SettlingLog::record` 只在 `Settled` 時才把該次點火視為已沉降，其餘一律列入「沉降未驗證」清單。C22 新增測試 `c22_geyser_regime_is_reported_unverified`。
- 任務模擬目前還沒有接上沉降判定（重新點火在 C28、C31、C34 的任務流程中）。接上時必須用 `burn_settling` 和 `SettlingLog`，並把清單寫進任務報告。
- 若 We 落在 4–10，可以改用 Sumner 1978 的延伸；大型貯箱目前沒有實驗依據。
