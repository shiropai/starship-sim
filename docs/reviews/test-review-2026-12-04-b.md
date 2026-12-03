# 程式審查 6：R5 修正與 C83（cf923ec、c369196、d7eb415、55d4726，基準 8555edb，2026-12-04）

審查者：測試監督執行緒（管理者）。
結論：R5-1、R5-2 與三項小修都已處理。C83 的構型切換、預設 V2、V3 推估標記都正確，標「✅（含非正規／模擬數據）」也正確。實際執行全部 TS 測試，107 項通過；C42 這個測試檔沒有執行，因為本機沒有建置 WASM，屬環境因素。

只有一項需修正：主軸 V2 的參數集反而比 V3 缺得多，而且缺的那幾項沒有負責的 checkpoint。

## R6-1（需修正）：V2 參數集有 3 個 unverified 角色，沒有負責的 checkpoint

C83 的 block2 參數集：

- ship_vacuum_engine_count（ship.rvac_engine_count_block2）：unverified、null，note 寫「C85 follow-up」。
- booster_propellant_mass（super_heavy.propellant_mass_block2）：unverified。維基百科資訊框寫 3,400 t、內文寫 3,650 t，兩者矛盾。
- ship_dry_mass（ship.dry_mass_block2）：unverified。來源頁自己標「需要更好的來源」。

問題：

1. C85 是 V3 推估的 checkpoint，不負責 V2，所以這三項沒有人負責。V2 是 Nicholas 指定的主軸，C28、C31、C34、C35 都需要它們，不能等到 V3 的工作。
2. 這三項都沒有 search_log，不符合規則 7。
3. 規格書 §1.1 寫 Block 2 Ship 是「3 海平面 Raptor 2 + 3 RVac 2」（[S1] [S2]，unofficial），yaml 卻是 unverified null，兩邊不一致。

請：

1. 在 docs/CHECKPOINTS.md 與規格書 §16.7 指定負責的 checkpoint，建議新增「V2 參數補齊」並排在 C28 之前，或併入 C84。
2. RVac 數量可以從 SpaceX 官方直播量測：Flight 7、8、10、11 的 Ship 機載畫面看得到引擎，量到就標 sourced，附時間碼。
3. 推進劑量與乾重依規則 7 逐項查過 SpaceX、FAA（例如 2022 PEA 與 FAA_EA2025 的推進劑包絡值，要註明是不是 Block 2 專屬）、NTRS、AIAA，並寫 search_log。真的找不到才用 unofficial，或用 A1、A3 允許的校準：可調參數清單已列出助推器與 Ship 乾重，可以用帶標記的先驗範圍校準。
4. 維基百科兩個互相矛盾的值，不可以挑一個用。改用一手來源，或以校準處理。

## 已確認

- R5-1：新增一手來源 S15（SpaceX Starship 載具頁）。12 個值改為 sourced，Raptor 3 推重比改為 derived；仍是 unofficial 的 17 個值各自有 search_log，寫明查過 S15、各次飛行頁、FAA_EA2025、LC-39A EIS、NTRS、AIAA，查不到的原因寫得具體（例如 S15 只給目前 V3 的值）。auditor 對「not yet searched／未查」判失敗，共用同一段 log 會警告。助推器推力改為 33 × 單顆推力（derived），維基百科的 max_thrust 已刪除。
- S15 的 Ship 1,614 tf 與 3 × 250 + 3 × 275 = 1,575 tf 量級一致（條件不同），與核對 #10 S10-2 的推導相符。S15 標明「無版本、指目前的載具」，只用在 V3 或兩個構型共用的值，正確。
- R5-2：Flight 12／13 改為 S13／S14；新增 C73_spec_sources 測試，確認規格書每個 [Sx] 都在 yaml 中且網址相同。
- 小修：iyd 172 列入常數表（C76）；Re 2300 改 pending C80，C21 退回待補依據；C86 的間接使用偵測延到 C85。
- C83：兩個構型的角色清單相同（14 個）；V2 用 Raptor 2／RVac 2，V3 用 Raptor 3／RVac 3；各航次的 config_id 一致；V3 使用 S3a 官方值；預設 V2；V3 畫面常駐推估標記並顯示數量（e2e）。
