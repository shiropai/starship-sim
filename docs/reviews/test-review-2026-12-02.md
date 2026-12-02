# 程式審查 4：C73 第一準則稽核（69d3425，基準 dd001da，2026-12-02）

審查者：測試監督執行緒（管理者）。
結論：C73 的骨架正確：每個值都有 kind，physical + design 一律判失敗，placeholder 只准待補依據的測試讀，R3-1 的 CF 效率 0.9644 與 Pc 356.95 bar 也已實作。但 C73 在規格書裡的任務是「讓所有違規浮上來」，目前它只看得到 yaml 的 value 欄位。寫在 assumptions 文字裡、寫死在程式裡，或被歸成 numerical 的物理量，都看不到。以下 R4-1 到 R4-3 要先修，C73 才能維持打勾。

## R4-1（P1）：三種藏起來的物理假設，C73 看不到

1. **Raptor 3 借用 2019 引擎幾何，卻沒標 analog**：raptor3.l1.chamber_pressure_100（357 bar，calibrated）的 assumptions 寫「Raptor 3 喉部 = 2019 喉部 4.362 in」「擴張比 = 34.34」「c* 效率 = 98.6%」。這些都是把另一具引擎的值拿來用，依 §16.1 規則 6 必須是 analog。請新增 raptor3.l1.throat_radius、nozzle_area_ratio、cstar_efficiency 三筆 analog 參數（analog_of 指向 family.*_2019，附 FAA_APPG 頁碼與相似性理由，比照 cf_efficiency 的寫法），並把 Pc 與 rvac3.area_ratio 的 depends_on 改指向這三筆。
2. **推進劑入口狀態是寫在文字裡的設計值**：Pc 的 assumptions 寫「propellants at normal boiling point (C23 design choice)」。Raptor 用的是過冷推進劑（Musk 2017），沸點是自訂假設。請把它改成 yaml 參數（kind physical；找到有來源的溫度就 sourced，否則 unverified）。C23 燃燒表依賴它，C57 的 γ 與 C26 的 c* 又來自 C23 表，依規則 4，C23、C57 改為待補依據（由 C75 補齊）。另外，請用沸點與過冷兩端做 c* 敏感度：若 c* 變化遠小於 C26 的 3% 門檻，就記錄數字，C26 維持打勾；否則 C26 也改待補依據。
3. **程式裡寫死的物理常數不在 C73 報告裡**：
   - core/src/tower/supervisor.rs:133 `0.2 / damper`、`3.0`
   - :63 `3.0 * actuator_lag`
   - core/src/gnc/entry.rs:39 的 NRLMSISE 輸入（iyd 172、f107 150、ap 4、glat 26、glong −97）

   它們分屬已待補依據的 C32、C50，但 C73 必須把它們列出來。請在 C73 加一個程式掃描：core/src 物理模組中不是從 yaml 載入的浮點常數都要列出，每個都要在允許清單寫明 yaml 路徑，或寫明所屬的待補依據 checkpoint。之後新增寫死的物理數字，CI 就會失敗。

## R4-2（P1）：calibrated 參數的輸入狀態沒有被檢查

c73_kind.mjs 的 FORCE_UNVERIFIED 是空集合，auditParams 也不檢查 calibrated 參數的 depends_on 指向什麼狀態。所以一個校準值可以依賴 unverified 的輸入，仍算合格。

請在 auditParams 加規則：calibrated 或 derived 參數的 depends_on／derived_from 只要含 unverified，就列為違規，使用它的 checkpoint 必須是待補依據。

另外兩段 assumptions 文字已經過時：

- Pc 的「cf_efficiency = 1 until C46」
- rvac3.area_ratio 的「cf_efficiency = 1, same as the sea-level model」

程式實際用的是 0.9644（C47 傳入 b.cf_efficiency）。請更正，並訂規則：assumptions 不重抄 depends_on 目標的數值，只寫路徑，避免再過時。

## R4-3（P2）：numerical 白名單可以藏物理量，規則 2 也沒有強制

1. **limits.flip_miss（1,000 m）被歸成 numerical**：它的說明是「翻轉與著陸點火還能修正的航程誤差」，這是載具的修正能力，取決於推力、質量、推進劑與氣動，是物理量。請改為 physical：能由著陸點火推力與質量推導就是 derived，否則 unverified；C50 已待補依據。
2. **CEA 表格的定義域被當成物理範圍**：chamber_pressure_100.physical_range 的 100／500 bar 是表格範圍（數值設定），C73 卻把它歸成 physical 並清成 null，C47 的範圍檢查因此沒有上下限。請改為 kind numerical，保留數值，並註明「表格定義域」。真正的物理範圍若要保留，另立一筆，需有來源。
3. **規則 2 沒有強制**：numerical + design 應附收斂或穩定性證據，但 auditParams 沒有檢查。請要求 numerical design 參數帶 evidence 欄位，指向收斂報告或 C82 的對應項；C82 完成前可寫「pending C82」，但一定要有這個欄位。驗證容差類（例如 sim.cfd_validation_mean_abs_dcp）的依據是實驗或量測不確定度，不是收斂，evidence 要指向那個不確定度的來源（C13：Schmitt & Charpin 的 Cp 量測不確定度）。

## R4-4（P3）：二手清單測試在檔案不存在時會自己寫出答案

C73_first_principle.test.ts 第三個測試在 secondary_only.json 不存在時，會先寫入再比對，結果必定通過。請改為：檔案不存在就失敗；只有設 UPDATE_SECONDARY_LIST 時才寫入。

## 已確認

- 每個值物件都有 kind；physical + design 判失敗；故意放錯的反例（design、缺 kind、analog 缺參考系統）都會被抓到。
- core/src、web/src 不讀 placeholder（bench 只計時，列為例外）；讀 placeholder 的測試都屬待補依據 checkpoint。
- R3-1：cf_efficiency 0.9644 標 analog，附參考系統、頁碼與相似性理由；Pc 重新校準為 356.95 bar；C26 已刪除 349.6 s 的 report-only 輸出。
- data/validation.yaml 的構型說明（block2 = Flight 7、11；v3 = Flight 12）已過時，依 §16.6 更新，見規格核對 #8 S8-6。
