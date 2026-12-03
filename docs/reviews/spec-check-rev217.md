# 規格書核對 #9：rev 217（基準 rev 215，repo 52a8f2e，2026-12-03）

核對者：測試監督執行緒（管理者）。
結論：S8-1～S8-6 都已正確處理。實際執行 `npx vitest run tests/lint tests/checkpoints/C52_calibration_validation_audit.test.ts`，47／47 通過（不是先前回報的 66 個）。§16.6 有 16 列，validation.yaml 逐列一致，C52 的反例都會失敗。協調者指定的三項之中，(a)、(b) 需修正，(c) 依表內規則已經正確擋住。另外，Nicholas 12/3 的兩條新規則還沒寫進規格（rev 217 早於新規則），下面 S9-4、S9-5 列出寫入時必須滿足的條件，讓規格製作者一次寫對。

## S9-1（需修正）：A11、A9 的塔別，已查到來源

- Flight 7：助推器由 Tower A 接住 [NASASpaceFlight 2025-03，Flight 8 報導回顧 Flight 7]。
- Flight 8：從 OLP-A 發射 [同上]，但文中只寫「被發射塔接住」，沒寫哪一座，屬間接證據。
- Flight 5：未查。
- Flight 15：從 Pad 2 發射 [Space.com 2026-11]，Ship 42 在 Launch Pad 2 的塔被接住 [EarthSky 2026-11]。

請修正：

1. A11 的依據改為「Flight 7 = Tower A（有來源）；Flight 8 發射於 OLP-A，捕捉塔為間接證據；Flight 5 待查。三者都由 C77 讀影片確認。」
2. A9 註明 Flight 15 的 Ship 捕捉在 Pad 2 的塔，與 Flight 5、7、8（Pad 1）不是同一座塔。Pad 1 量到的臂參數不得直接用在 C36。若要用，依 S9-4 標為模擬或推估值，並重點標註。

## S9-2（需修正）：±1 s 只是捨入誤差，不是時間軸的不確定度

§16.6 寫「官方時間以整秒公布，所以區間不確定度取 ±1 s」。但 §1.3 自己寫了 SpaceX 時間軸是「約略」值，不是遙測量測值。約略時間與實際事件的差距不只有捨入。

請改為：

1. A1～A4 的時間門檻，參考值改用 C76／C77 從直播逐格量出的實際事件時間。
2. 門檻下限取該量測記錄的不確定度（畫格時間加上事件判定誤差，建檔時寫明），且不小於 ±1 s。
3. 量測完成前，用 SpaceX 約略時間比對的結果只報告，不判定通過。

## S9-3（需修正）：A11 的門檻定義會誤判

「量測值與 Flight 8 的差不得超過量測不確定度」：兩次量測各有不確定度 u₁、u₂，就算機構完全相同，差值也常會超過單一的 u。請改為 |Δ| ≤ 2·√(u₁² + u₂²)（約 95%）。

## S9-4（寫入新規則的必要條件）：Nicholas 12/3「找不到時可用非正規或自行模擬數據，但必須重點標註」

這條放寬的是「數據來源」，不是模型：方程式與模型形式仍然必須是物理的（第一準則）。「自行模擬」指用物理模型、以有來源的輸入算出來的值，不是自己填一個數字。請在 §16.1 寫成規則 7，並由 C73 auditor 強制：

1. 新增兩種狀態：
   - `unofficial`：非正式管道，例如社群貼文、媒體估計、論壇或影片分析（包括 @Whataboutit）。
   - `simulated`：本專案自己用模型算出的值，必須附 method 與 derived_from，寫法比照 derived。
   - 優先順序：sourced > derived > analog > unofficial > simulated > unverified。
   - 由我們自己從 SpaceX 官方直播量出的值不屬於非正規，標 sourced，並附量測不確定度。
2. 「真的找不到」要留紀錄：必填 search_log，寫明查過的資料庫（NTRS、FAA、AIAA／期刊、SpaceX 官方頁與直播）與日期。缺少就判失敗。
3. 「重點標註」由程式保證：
   - 介面上每個顯示值都要有明顯標記。
   - 報告列出全部這類值。
   - 由這類值推導或校準出來的結果，自動繼承標記（auditor 沿 depends_on／derived_from 傳遞）。
4. 驗證限制（C52 強制）：
   - `simulated` 永遠不能當驗證參考（循環論證）。
   - `unofficial` 只能當只報告的比對，不計入 ±3% 目標。
5. 待補依據的 checkpoint 可以改用這類值繼續做。打勾時要標「✅（含非正規／模擬數據）」，並列出用到的值；C56 另外計數。每筆值都寫明有真實數據時要換掉哪一筆。

## S9-5（寫入新規則的必要條件）：Nicholas 12/3「二代為主軸，三代由二代數據推估，使用者可選」

1. **已公開的 V3 官方數據照用，不得用 V2 推估值取代**：Raptor 3 海平面 250 tf、RVac 3 275 tf、1,525 kg（SpaceX 2026-05-12），以及 Flight 12、13、15 的官方資料。只有找不到的 V3 數值才由 V2 推估，標 `simulated`，method 寫明推估方式。
2. **V3 飛行改當外推驗證**：V3 模型是「V2 校準後的模型」加「V3 官方改動」，所以 Flight 13、15（確認正常上升後）可以當這次外推的留出資料，結果只報告。不得用 V3 飛行去調任何 V3 推估值，否則就失去留出資料（C52）。A6 依此改寫，取代「待定」。
3. **介面**：V2／V3 選單；選 V3 時每個畫面常駐「推估：由 V2 數據推算」標記，並列出推估值的數量。
4. **§16.6 依構型分組**：V2（A1～A5、A11、A13）是主軸；V3 各列寫明哪些是官方、哪些是推估。

## 小修（累積到下一批）

- spec_lint 的「已失效」豁免現在套用到整行、任何章節。請在程式中限定只對 §14、§15 有效，而且只豁免標記前的那一句。
- A15 的「邊界條件」欄放了 2019 引擎的喉部、面積比、c* 效率，這些是類比輸入，不是邊界條件。請移到依據欄，並對應程式審查 4 R4-1 的三筆 analog 參數。

## 已確認通過

- S8-1：C34 的遠地點與傾角只報告；A5 標為導引輸入。
- S8-2：A2～A4 改為區間門檻，絕對時間只報告。
- S8-3、S8-4：C31 標題、§14.1 兩句已處理。
- S8-5：16 列，加上可調參數與邊界條件兩欄。
- S8-6：spec_lint R1～R12 各有反例；validation.yaml 的 allocation 與 §16.6 逐列一致；C52 新增 5 個反例；docs/SPEC.md 開頭有 rev 217 與匯出時間。
- (c) A15：先驗範圍是 unverified，依 §16.6 開頭規則「補齊前不得校準」，C25、C46、C47 維持待補依據，處理正確。依 S9-4，現在可以改用有標註的非正規先驗值解鎖。

來源：
- https://www.nasaspaceflight.com/2025/03/starship-flight-8-launch/
- https://www.space.com/space-exploration/launches-spacecraft/relive-starships-historic-flight-15-with-our-best-photos-from-launch-and-mechazilla-tower-catch
- https://earthsky.org/space/glorious-starship-capture-spacex-makes-spaceflight-history-again/
