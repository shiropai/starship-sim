# Duet 派工登記簿

Duet 是第二個 Claude Code 代理，只在 GitHub 上工作。這份檔案是 Claude（規格端派工、製作端整合）、Duet（執行）與監督端（審查）共用的派工紀錄。給 Duet 的完整指示在 [docs/duet/PROMPT.md](docs/duet/PROMPT.md)。

和 Gemini 不同，Duet 可以改程式、資料與測試，但**只能改該筆派工「可修改的檔案」欄列出的檔案**。

## 流程

1. **派工（Claude 規格端）**：在 main 的派工表新增一列，狀態寫「已派發」，寫清楚範圍、可修改的檔案與通過條件。
2. **執行（Duet）**：從最新的 main 開分支 `duet/D-xx`，只改該列列出的檔案。做完開一個 PR 到 main，標題以 `D-xx` 開頭，PR 說明寫回報摘要、改了哪些檔案、CI 結果。Duet 不改 `Duet.md`。
3. **登記（Claude）**：看到 PR 後，在 main 的派工表把狀態改成「Duet 完成」，並在「Duet 回報」欄填入 PR 連結與摘要。
4. **審查（監督端）**：狀態改「監督審查中」，審查結果寫在 main 的 `docs/duet-review/<派工編號>-review-<n>.md`，再改成「通過」或「退回」，並在「監督意見」欄寫一行結論與審查檔路徑。PR 的 CI 必須全綠才能通過。
5. **退回時（Duet）**：讀 main 上最新的審查檔，在同一個分支修改，並在 PR 留言逐條回應，推到同一個 PR。Claude 再把狀態改回「Duet 完成」。
6. **合併與整合（Claude 製作端）**：狀態為「通過」後，由協調端請製作端合併 PR（必要時先 rebase）、拉回 Nicholas 的 Mac，更新 CHECKPOINTS.md 並依原規則打勾，狀態改「已整合」。Duet 不打勾。

狀態只能是：待前置合併、已派發、進行中、Duet 完成、監督審查中、通過、退回、已整合。

## 權限

| 角色 | 可以寫的地方 |
| --- | --- |
| Duet | 自己的 `duet/D-xx` 分支上，該筆派工「可修改的檔案」欄列出的檔案；對 main 的 PR 與 PR 留言 |
| 監督端 | main 的 `docs/duet-review/`；派工表的「狀態」與「監督意見」欄 |
| Claude | main 上的其他所有檔案；派工表新增列與「Duet 回報」欄；合併通過的 PR |

Duet 一律不得：直接推 main、合併自己的 PR、修改 `Duet.md`、`Gemini.md`、`docs/SPEC.md`、`docs/CHECKPOINTS.md`、`docs/reviews/`、`docs/duet-review/`、`README.md`、`.github/`，以及任何未列在該筆派工的檔案。`core/Cargo.toml` 只能在檔尾**新增** `[[test]]` 區塊，不可改動既有內容。

## 第一批的挑選理由（規格 rev 374 §16.9）

製作端目前在做 C63、C39（3D 管線與 GPU 預算）、C99（Raptor L1 類比重建，分支 c99-swaps）與 C107（係數表）。第一批只挑依賴已滿足、不碰這些檔案、可以自成一個 PR 的 CH：

| 派工編號 | CH | 理由 |
| --- | --- | --- |
| D-01 | C104（P1，第 1 部分） | 依賴只有已完成的 C06；新模組加新測試，不改既有呼叫端。改寫呼叫端統一常數是第 2 部分，等 C92 時由製作端做 |
| D-02 | C129（P1，Rust 物理測試部分） | 依賴 C95 已完成；只改已完成 checkpoint 的測試檔，與製作端進行中的工作無交集。C28、C45、C75（Raptor 區）、C65（3D）、E2E 與 C61 不含在內 |
| D-03 | C93（P2） | 依賴 C02 已完成；只碰 Web Worker 與感測器取樣，自成一塊 |

暫不派：C113（要改 core/src 多數檔案，和製作端衝突）、C92 與 C112（依賴 C104）、C105（依賴 C98，資料仍在 Gemini G-09）、3D 資產（製作端與 C63 綁定）。

## 第二批的挑選理由（2026-12-11，規格 rev 374）

製作端正在做 C99（含裁定 26 的修正）、C107 第 2 部分、C63、C39。第二批不碰這些檔案，也不依賴尚未合併的 D-01 到 D-03（所以依賴 C104 的 C92、C112、C128 等仍不派）。

| 派工編號 | CH | 理由 |
| --- | --- | --- |
| D-04 | C129 第 2 部分 | 依賴 C95 已完成；只改 C61、C28 的測試與 C02、C48 的 E2E 門檻，和 D-02 不重疊。C45、C75 屬 Raptor 區（製作端 C99），C65 屬 3D，都不含 |
| D-05 | C102 | 依賴無；Gemini G-06 的規格書已整合進 sensors.yaml，剩下「單一文件」的稽核測試與 σ 敏感度，只碰 GNSS 感測器；**監督 12/11 補充**：報告與 C30 的模型限制要寫明，若規格書的 20 m 是 1σ，EKF 目前的設定就過度自信 |
| D-06 | C113 第 1 部分 | 依賴 C88、C89、C91 都已完成；只派導引（`core/src/gnc/`）、剛體（`core/src/physics/rigid_body.rs`）與流體（`core/src/fluid/`），不碰 Raptor、氣動表、熱傳導與感測器 |

新測試檔（`C129_*`、`C102_*`、`C113_*`）需要製作端先把 C102、C129、C113 在 CHECKPOINTS.md 改成「進行中」，否則 C56 會擋下。

## 第三批的挑選理由（2026-12-11 下午，規格 rev 374）

不碰製作端的 C99（含裁定 26）、C107、C63、C39，也不碰仍未關閉的 Duet 派工檔案（D-01 的 env/earth.rs 與 env/mod.rs；D-03 的 web/src/sim、sensors.rs、conduction.rs；D-05 的 GNSS；D-06 的 gnc、rigid_body、fluid）。

| 派工編號 | CH | 理由 |
| --- | --- | --- |
| D-07 | C56（測試基礎設施） | D-05 被 C86 把三位數編號截成兩位數擋下（`f.slice(0, 3)`），C73 也有同樣寫法；改成解析完整編號，解開 D-05 與之後所有 C1xx 測試檔。只改兩個測試檔，範圍小 |
| D-08 | C113 第 2 部分 | 同一個 CH，但檔案與 D-06 完全不重疊：只做 `core/src/env/` 的大氣模型（us1976、nrlmsise00、dispersion）與 `core/src/tower/`；不碰 gravity.rs、constants.rs、mod.rs、earth.rs（D-01 區） |
| D-09 | C98 | 依賴無；只新增 Starbase 大氣與風的資料檔、下載與重算工具、稽核測試，不改任何程式模組。來源若在 Duet 環境讀不到，照流程開草稿 PR 提問（可等 Gemini G-09 的來源清單） |

## 第四批的挑選理由（2026-12-11 傍晚，規格 rev 374；Nicholas：「放行下一批，直接給多一點」）

仍不碰製作端的 C99（含裁定 26）、C107、C63、C39，也不碰未關閉的 D-01、D-04、D-05、D-07 到 D-10 的檔案。依賴已滿足、可以馬上做的只有三件（D-11 到 D-13）；其餘四件（D-14 到 D-17）的依賴還在別的 Duet PR 上，先登記為「待前置合併」，前置 PR 合併後由規格端轉「已派發」，Duet 不必再等新一批。

| 派工編號 | CH | 理由 |
| --- | --- | --- |
| D-11 | C113 第 3 部分 | 同一個 CH 的剩餘模組：熱傳導與貯箱、感測器、載具、math。與 D-06、D-08、D-10 檔案不重疊；stagnation.rs 留給 C76 與 C108 |
| D-12 | C101 | 依賴 C28（只報告）與 C81 已完成；只新增資料檔與稽核測試。係數表與氣動模型屬製作端的 C107，不碰 |
| D-13 | C108 第 1 部分 | 只寫獨立的加熱關聯式模組與對公開數據的比對，不接進再入模擬；接線要等 C76（製作端），所以 C108 打勾也等 C76 |
| D-14 | C80（待 D-04、D-10 合併） | 依賴 C95 已完成、C129 在 D-04；測試檔會被 D-10 改呼叫方式，等兩者合併後再改斷言 |
| D-15 | C92（待 D-01、D-10、D-11 合併） | 依賴 C104（D-01）；要改 rk4.rs、bench.rs、contact.rs（與 D-10 相同）與 vehicle/staging.rs（D-11） |
| D-16 | C105（待 D-08、D-09 合併） | 依賴 C98（D-09）；要改 env 的大氣檔，與 D-08 相同檔案 |
| D-17 | C137（待 D-05、D-10、D-11 合併） | 依賴 C102（D-05）與 C88；要改 ekf.rs（D-10）與 sensors.rs（D-11） |

新測試檔需要製作端先把 C101、C108 在 CHECKPOINTS.md 改成「進行中」（C113 已是）；D-14 到 D-17 轉「已派發」時，再把 C80、C92、C105、C137 改成「進行中」。

## 待 D-06 合併後派發

| 派工編號 | CH | 理由 |
| --- | --- | --- |
| D-10 | C113 第 1 部分收尾 | 監督 D-06 審查：同意 `try_*` 並存設計，但 C113 不能憑並存打勾；要把呼叫端改用 `try_*`，原函式改 `pub(crate)` 或刪除。PR #12 已於 63a0591 合併，12/11 轉「已派發」 |

## 派工表

| 派工編號 | CH | 派工內容 | 可修改的檔案 | 通過條件 | 狀態 | Duet 回報 | 監督意見 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| D-01 | C104 第 1 部分 | 新增地球模型模組：WGS84 定義常數（a、1/f、GM、ω）與導出量；大地座標 ↔ ECEF；ECI ↔ ECEF（IERS 2010 慣例：至少地球自轉角 ERA，歲差章動與極移可依 IAU 2006/2000A 或明列省略的誤差上限）；J2–J4 帶諧項重力加速度；日月位置（公開解析星曆，例如 Meeus 或 Montenbruck & Gill，附頁碼）與三體攝動；太陽輻射壓（球形，砲彈模型）。每個常數與係數附來源（NGA、IERS Conventions 2010 TN36、EGM2008 官方係數檔），寫進 `data/earth.yaml` 並通過 C73 稽核。不改任何既有呼叫端 | `core/src/env/earth.rs`（新增）、`core/src/env/mod.rs`（只加一行 `pub mod earth;`）、`data/earth.yaml`（新增）、`tests/checkpoints/C104_*.rs`（新增）、`core/Cargo.toml`（檔尾新增 `[[test]]`）；**12/11 擴充（回覆 PR #9 問題 1、2、5）**：`data/code_constants.yaml`（只新增 `core/src/env/earth.rs` 的條目）、`tests/support/data_audit.ts`（只在 `DATA_FILES` 加 `earth`）、`data/reference/horizons/`（新增，放 Horizons 參考值與查詢參數） | 與公開值比對，容差事先寫在測試裡：WGS84 導出量（b、e²）與 NGA TR8350.2 表值一致到 1e−9 相對；大地↔ECEF 往返 ≤ 1 mm；ERA 與 IERS 公式在指定 UT1 的值一致；J2–J4 重力與 EGM2008 截斷到 4 階的獨立計算一致；日月方向與公開星曆（JPL Horizons 的參考值存成檔案並附查詢參數）差 ≤ 0.1°；CI 全綠 | 進行中 | [草稿 PR #9](https://github.com/shiropai/starship-sim/pull/9)：提出 5 個範圍與來源問題。規格端 12/11 回覆：問題 1、2、5 已擴充清單；問題 3 由製作端把 C104 改「進行中」；問題 4（NGA、IERS、EGM2008、星曆書讀不到）：WGS84 的 a、GM、ω 與 J2 沿用 repo 內已有來源的值（`core/src/env/constants.rs` 與其登記），其餘新值先標 `primary_cited_not_yet_read` 並附完整引用與「待核對原文」，監督核對前程式不得使用；原文摘錄改派 Gemini G-14，最終做法由監督端裁定 | 審查 2：Horizons 原始回應與 SHA 已核對；等 G-14 摘錄經監督核對。見 docs/duet-review/D-01-review-2.md |
| D-02 | C129（Rust 部分） | 把下列測試改成「能因壞物理失敗」：單行公式自驗（C16、C17、C24、C57、C81）改與獨立參考值比對（解析解、公開表值或獨立實作，附來源）；循環驗證（C20）改用 NASA SP-106 等公開數據；C17 的零斷言補斷言。每個改過的測試要附一個「故意弄壞」的對照（在測試內用一個錯誤公式算一次，斷言它會被判失敗），做法同 C95_tests_catch_bad_implementations | `tests/checkpoints/C16_*.rs`、`C17_*.rs`、`C20_*.rs`、`C24_*.rs`、`C57_*.rs`、`C81_*.rs`；新增 `tests/checkpoints/C129_*.rs`；`core/Cargo.toml`（檔尾新增 `[[test]]`） | 每個列出的測試都有獨立參考值與一個被擋下的壞實作；不得放寬任何既有門檻；CI 全綠 | 通過 | [PR #8](https://github.com/shiropai/starship-sim/pull/8)：C16、C17、C20、C24、C57、C81 各加獨立參考值與被擋下的壞實作，C17 補斷言，既有門檻未改；本機 cargo 與 vitest 全過。待監督判斷：C17 的 ±10% 取自 TR R-376 擬合誤差（看過舊輸出後選定）；C20 的 SP-106 實驗點【找不到】。建議：K 值 0.1112 與 0.1113 待核對原文 | 通過（f0652c4，CI 四項全綠）：六個測試各有獨立參考值與被擋下的壞實作；C17 ±10% 接受（已標推導）；C20 實驗點、K 值、r_n≠1 m 案例交製作端後續。見 docs/duet-review/D-02-review-1.md |
| D-03 | C93 | Web Worker 清理：`owedMs` 累積與上限、`setTimeScale` 邊界（0、負值、NaN）、Worker 錯誤傳回主執行緒、快照序號環繞（2^32 或 Number.MAX_SAFE_INTEGER）；熱路徑每步配置記憶體改成重用緩衝；感測器取樣時間漂移（以整數步數排程，不累加浮點時間） | `web/src/sim/sim.worker.ts`、`web/src/sim/protocol.ts`、`core/src/sensors.rs`（只改取樣排程）、新增 `tests/checkpoints/C93_*.test.ts` 與 `tests/checkpoints/C93_*.rs`、`core/Cargo.toml`（檔尾新增 `[[test]]`）；**12/11 擴充（回覆 PR #7 問題 1、3）**：`web/src/sim/channel.ts`、`web/src/sim/client.ts`、`core/src/thermo/conduction.rs`（只改 `Wall::step` 的每步配置）；`core/src/sensors.rs` 另可改 `Sensor::measure` 的負延遲檢查。`core/src/aero/table.rs` 不給（製作端正在做 C107），該項移到 C107 | 每一項各有一個在舊程式上失敗、修好後通過的測試；感測器 10⁶ 步後取樣時間誤差為 0（整數排程）；既有 C02、C53、C54 測試不變且通過；CI 全綠 | 通過 | [PR #7](https://github.com/shiropai/starship-sim/pull/7)（已轉正式）：依審查 D-03-review-1 的 S-1～S-4 完成；protocol.ts 時間倍率上限 100 與欠款上限、sim.worker.ts tick 例外回傳、channel.ts 序號無號運算（2^32 環繞連續）、client.ts 錯誤傳遞、conduction.rs 去除每步配置、感測器整數排程與負延遲檢查；table.rs 依裁定留給 C107 | 通過（b21eb99，CI 全綠）：S-1～S-4、channel 環繞、client 錯誤傳遞、Wall::step 零配置且逐位元相同；次要：延遲檢查移到 Sensor::new。見 docs/duet-review/D-03-review-2.md |
| D-04 | C129 第 2 部分 | 其餘無效測試：C61（敏感度斷言必然成立）改成能因壞實作失敗的斷言（獨立算出的參考值，附來源）；C28 的「只看快照」補上數值斷言（只報告的量不得當門檻，斷言計算的內部一致性，例如殘差與守恆）；C02 與 C48 的 E2E 門檻依外部稽核 §4.2 收緊（新門檻寫明依據）。每項附一個被擋下的壞實作對照 | `tests/checkpoints/C61_*.rs`、`tests/checkpoints/C61_*.test.ts`、`tests/checkpoints/C28_ascent_calibration.rs`（只改斷言）、`tests/checkpoints/C02_snapshot_channel.e2e.ts`、`tests/checkpoints/C48_performance.e2e.ts`；新增 `tests/checkpoints/C129_*.rs` 或 `C129_*.test.ts`；`core/Cargo.toml`（檔尾新增 `[[test]]`） | 每個列出的測試都能因壞實作失敗；沒有放寬任何既有門檻；只報告的量不變成門檻；CI 全綠 | 通過 | [PR #10](https://github.com/shiropai/starship-sim/pull/10)：C61、C28、C02、C48 各與不來自被測程式的參考值比對並附被擋下的壞實作；**回應審查 1 R1（1c6f70e）**：C48 壞實作改固定值（動力 2×POWERED_US = 80 µs、滑行 COAST_FACTOR/2 = 625×），門檻 40 µs、1250× 未改；已合併最新 main；CI 四項全綠 | 通過（1c6f70e，CI 全綠）：R1 已改固定值。見 docs/duet-review/D-04-review-2.md |
| D-05 | C102 | 太空級 GNSS 收尾：寫稽核測試，證明 `data/sensors.yaml` 每筆 GNSS／導航感測器的 GNSS 參數（更新率、位置與速度精度、冷啟動、可用速度與高度）都出自同一份文件（G-06 的 L3Harris TruTrak-M HDA 規格書），且標 analog 與相似性理由；OEM729 不再被任何感測器引用；σ 敏感度（G-06 整合時留下）：導航誤差 σ 取規格書上下限時，C79 動壓預算與 EKF NEES 的變化，只報告；**監督 12/11 補充**：報告與 C30 的模型限制要寫明，若規格書的 20 m 是 1σ，EKF 目前的設定就過度自信 | 新增 `tests/checkpoints/C102_*.rs` 或 `C102_*.test.ts`、`data/reports/c102_gnss_sensitivity.json`、`tools/c102_gnss_sensitivity.*`；`core/Cargo.toml`（檔尾新增 `[[test]]`）；`data/sensors.yaml` 只限 GNSS 感測器的 `source`／`basis` 文字修正 | 把任一參數改成另一份文件或刪掉 analog 標註時稽核測試會失敗；OEM729 引用為 0；敏感度報告由工具重新產生且 CI 檢查一致；CI 全綠 | 通過 | [草稿 PR #11](https://github.com/shiropai/starship-sim/pull/11)：GNSS 單一文件稽核與 σ 敏感度已寫好，卡在範圍外的 C86 測試用 `f.slice(0, 3)` 取編號，把 C102 誤判成 C10；修法改派 D-07 | 通過（09da097，CI 全綠）。見 docs/duet-review/D-05-review-3.md |
| D-06 | C113 第 1 部分 | 邊界測試（不新增依賴，用表格驅動的 NaN、±Inf、0、極大值、負質量與負時間步）：`core/src/gnc/` 的公開 API（ascent、ekf、entry、entry3d）、`core/src/physics/rigid_body.rs`、`core/src/fluid/` 的公開函式。遇到非法輸入會 panic、回傳 NaN 或默默接受的，改成回傳錯誤；不改合法輸入下的數值結果 | 上述目錄與檔案；新增 `tests/checkpoints/C113_*.rs`；`core/Cargo.toml`（檔尾新增 `[[test]]`）；`data/code_constants.yaml`（只新增本次引入的常數） | 每個公開 API 對每類非法輸入都有測試並回傳錯誤；既有 C20、C21、C22、C30、C49、C50、C88 測試數值不變且通過；CI 全綠 | 通過 | [PR #12](https://github.com/shiropai/starship-sim/pull/12)：gnc（ascent、ekf、entry、entry3d）、rigid_body、fluid（pipe、settling、slosh）的公開函式加 `try_*` 版本回傳 `Result<_, InputError>`，原函式保留（範圍外呼叫者多，比照 tank.rs 的 try_step_open）；合法輸入逐位元不變。待監督裁定：並存 `try_*` 的設計，以及原函式的兩個行為例外 | 通過（6b11156，CI 全綠）：同意 try_* 設計；C113 不可憑此打勾，需後續派工切換呼叫端並收起原函式。見 docs/duet-review/D-06-review-1.md |
| D-07 | C56 測試基礎設施（解開 D-05） | `tests/checkpoints/C86_flagged_values.test.ts` 第 77 行與 `tests/checkpoints/C73_first_principle.test.ts` 第 59 行用 `f.slice(0, 3)` 取 checkpoint 編號，三位數編號（C102、C104、C113、C129 等）會被截成兩位數。改成解析完整編號（例如 `f.match(/^C\d+/)?.[0]`），並全 repo 搜尋同類寫法（tests、tools、web/src）一併列出；在這兩個測試內各加一個反例：`C102_x.rs` 必須對到 C102 而不是 C10 | `tests/checkpoints/C86_flagged_values.test.ts`、`tests/checkpoints/C73_first_principle.test.ts`；搜尋到的其他同類寫法只列在 PR 說明，不改 | 兩個測試對三位數編號判定正確並有反例；既有判定結果對兩位數編號不變；CI 全綠 | 通過 | [PR #13](https://github.com/shiropai/starship-sim/pull/13)（24147c6）：C86、C73 改用 `checkpointId(f) = f.match(/^C\d+/)` 取完整編號；另修同一錯誤的列比對（讀 CHECKPOINTS.md 時只比對兩位數編號，改成任意位數）（否則 C1xx 狀態查不到、pending 常數檢查對 C1xx 永遠放行）；判定邏輯未改；反例：改回 slice(0,3) 或 C\d\d 時新測試失敗；把 D-05 的 C102 測試暫放進分支時 C86、C73 通過；CI 四項全綠 | 通過（24147c6，CI 全綠）。見 docs/duet-review/D-07-review-1.md |
| D-08 | C113 第 2 部分 | 邊界測試（同 D-06 做法，不新增依賴，表格驅動 NaN、±Inf、0、極大值、負值）：`core/src/env/us1976.rs`、`core/src/env/nrlmsise00/`、`core/src/env/dispersion.rs` 的公開函式（高度、緯度、日期、F10.7、Ap 超出模型定義域時回傳錯誤，定義域依各模型原始文件，附頁碼）、`core/src/tower/` 的公開 API。沿用 D-06 的 `try_*` 並存做法，等監督對 D-06 的裁定；裁定若不同，照裁定改 | 上述檔案；新增 `tests/checkpoints/C113_*.rs`（檔名與 D-06 不同）；`core/Cargo.toml`（檔尾新增 `[[test]]`）；`data/code_constants.yaml`（只新增本次引入的常數） | 每個公開 API 對每類非法輸入都有測試並回傳錯誤；定義域邊界附來源；C09、C10、C59、C76、C32、C90 既有測試數值不變且通過；CI 全綠 | 通過 | [PR #15](https://github.com/shiropai/starship-sim/pull/15)（696b01e）：us1976、nrlmsise00、dispersion、tower::supervisor 加 `try_*`（沿用 `gnc::check::InputError`），定義域附來源頁碼（US1976 −5～86 km、TM-2008-215633 表範圍、GTD7 年中日 1～366）；故障起始 +∞ 合法（C32、C90 用來表示無故障）；原函式兩處改動：`sigma_rel` NaN 回傳 None、`closing_time` 迴圈抽成私有函式（panic 訊息不變）；CI 四項全綠 | 通過（696b01e，CI 全綠）；次要：env/tower 依賴 gnc::check，統一錯誤型別時處理。見 docs/duet-review/D-08-review-1.md |
| D-09 | C98 | Starbase 大氣與風資料入庫：NOAA IGRA v2 測站 USM00072250（Brownsville）探空、MERRA-2 或 ERA5 的發射場格點、HWM14、MIL-HDBK-1797 的亂流頻譜參數。原始大檔不進 git，用以網址、版本、SHA-256 釘住的下載工具（同 Blender 做法）；入庫的是精簡後的統計（各高度風速與方向分布、溫度與密度散布）與重算腳本。每個資料集附版本、下載日期、授權與引用格式。**監督審查 1 裁定（12/11）**：門檻不改。先 (c) 查明原因：下載 IGRA derived-por 的本站資料（約 170 MB，不進 git，釘 SHA-256），檢查品管旗標與 derived 產品能否完全重現 NCEI 月平均；查不出才 (b)：測試 2 改只報告，標「未解釋的系統差」並寫出差值。HWM14 先查 PyPI 上官方或論文作者發布的套件（確認作者與授權）；MIL-HDBK-1797 查不到就維持【找不到】；**再分析資料決定（12/11，Nicholas 授權協調端決定）**：用 ERA5（Copernicus CDS，0.25°、逐時），不用 MERRA-2。Duet 不持有帳號或金鑰，所以 ERA5 不在本派工下載：由製作端在 Nicholas 的 Mac 上用他的 CDS 金鑰執行下載（金鑰絕不進 git）。Duet 可以寫 `tools/c98_era5.*` 下載與精簡腳本（請求參數、格點、時段、輸出 SHA-256 寫進腳本，金鑰從 `~/.cdsapirc` 讀，不得寫進任何檔案），本派工的測試不依賴 ERA5 資料 | 新增 `data/atmosphere/starbase/`、`tools/c98_*`、`tests/checkpoints/C98_*.test.ts` 或 `C98_*.rs`、`data/reports/c98_*.json`；`core/Cargo.toml`（檔尾新增 `[[test]]`）；`tests/support/data_audit.ts`（只在 `DATA_FILES` 加入新資料檔） | 散布統計可由工具從原始資料重算並和入庫值一致；每個資料集有版本、下載日期與授權；C73 稽核通過；CI 全綠。製作端需先把 C98 改「進行中」 | 通過 | [草稿 PR #14](https://github.com/shiropai/starship-sim/pull/14)（98c1945）：IGRA v2.2 USM00072250 2006–2025 年 14 774 次探空的各氣壓層統計入庫（下載網址與 SHA-256 釘住，原始檔不進 git）；**待監督裁定**：與 NCEI 自己的月平均比對未達事先訂的門檻（vitest 紅燈，Duet 未放寬門檻）；MERRA-2／ERA5 需帳號、HWM14 與 MIL-HDBK-1797 官網從 Duet 環境連不到，標【找不到】 | 通過，帶「未解釋的系統差」（b6338eb，CI 全綠）：(c) 查無可重現規則，(b) 只報告且測試鎖住數字與旗標。見 docs/duet-review/D-09-review-2.md |
| D-10 | C113 第 1 部分收尾 | **D-06（PR #12）合併後才開始。** 把 D-06 新增的 `try_*` 變成唯一的公開入口：`core/src/bench.rs`、`core/src/physics/contact.rs`、`core/src/physics/rk4.rs` 與所有測試裡對 gnc（ascent、ekf、entry、entry3d）、rigid_body、fluid（pipe、settling、slosh）原函式的呼叫改用 `try_*` 並處理錯誤；原函式改 `pub(crate)` 或刪除。合法輸入結果逐位元不變。**監督審查 1 補充（12/11）**：rk4.rs、contact.rs、bench.rs 的內部呼叫本派工不改（移到 D-15）；另在 crate 內補 C88 Cholesky 防護的覆蓋：用原本的 `update_position` 直接餵 σ_r = 0 與 P 為 NaN 兩個案例，斷言防護回傳 false 且狀態不變 | `core/src/bench.rs`、`core/src/physics/contact.rs`、`core/src/physics/rk4.rs`、`core/src/gnc/`、`core/src/physics/rigid_body.rs`、`core/src/fluid/`、`core/src/lib.rs`（只改 wasm 匯出處的呼叫）、`tests/checkpoints/` 中呼叫這些函式的測試檔（只改呼叫方式，不改斷言與門檻）；（12/11 規格端擴充，回覆 PR #16 問題 1、3）`core/src/physics/mod.rs`（只把第 8 行重新匯出的 `derivative` 換成 `try_derivative`）；新增 `core/src/gnc/c113_unchecked.rs`（只放 `#[cfg(test)]` 測試，D-06 的第 2、4 項原封搬入） | crate 外不能再呼叫未檢查的原函式（編譯期保證）；所有既有測試數值不變且通過；CI 全綠；physics/mod.rs 第 8 行改好、Cholesky 兩案例補上後轉正式 PR | 進行中 | [草稿 PR #16](https://github.com/shiropai/starship-sim/pull/16)（d65d9ea，CI 全綠）：44 個原函式改 `pub(crate)`，crate 外測試改用 `try_*`；提出 3 個範圍問題。**規格端 12/11 回覆**：問題 1 准改 `physics/mod.rs` 第 8 行（重新匯出改成 `try_derivative`，`derivative` 再改 `pub(crate)`）；問題 2 本派工不改 rk4.rs、contact.rs、bench.rs 的內部呼叫（crate 內呼叫 `pub(crate)` 原函式符合「crate 外不能呼叫未檢查函式」），這三個檔案的檢查入口（並存的 `try_rk4_step`、`try_plane_contact`）併入 D-15（C92）一起做；問題 3 接受把 D-06 第 2、4 項原封搬進 crate 內的 `c113_unchecked.rs`（搬移不算改斷言）。照此修改後轉正式 PR | 同意規格端對問題 1、3 的回覆；問題 2 改裁 (b)：D-15 讓 rk4_step／plane_contact 回傳 Result 傳到 wasm 匯出（加 staging.rs、lib.rs，排在 D-11 後）；本 PR 另補 Cholesky 覆蓋測試。見 docs/duet-review/D-10-review-1.md |
| D-11 | C113 第 3 部分 | 邊界測試（同 D-06 做法：不新增依賴，表格驅動 NaN、±Inf、0、極大值、負值與負時間步）：`core/src/thermo/conduction.rs`、`core/src/thermo/tank.rs`、`core/src/sensors.rs`、`core/src/vehicle/`、`core/src/math.rs` 的公開函式。非法輸入回傳錯誤（新增 `try_*`，錯誤型別與命名沿用 D-06），合法輸入結果逐位元不變。列出檔案內的呼叫端一併改用 `try_*`；`core/src/lib.rs` 的 wasm 匯出只能在 D-10 合併並 rebase 後才改，否則在 PR 說明列出、留給收尾。不碰 `thermo/stagnation.rs`（C76、C108）、aero（C107）、raptor（C99）、env 與 tower（D-01、D-08）、gnc、physics、fluid（D-10） | `core/src/thermo/conduction.rs`、`core/src/thermo/tank.rs`、`core/src/sensors.rs`、`core/src/vehicle/`、`core/src/math.rs`；新增 `core/src/thermo/check.rs`（若需要；`core/src/thermo/mod.rs` 只加一行 `mod` 宣告）；新增 `tests/checkpoints/C113_*.rs`（檔名與 D-06、D-08 不同）；`core/Cargo.toml`（檔尾新增 `[[test]]`）；`data/code_constants.yaml`（只新增本次引入的常數）；D-10 合併後另可改 `core/src/lib.rs`（只改這些模組的 wasm 匯出呼叫） | 列出模組的每個公開函式都有非法輸入測試，且回傳錯誤（不 panic、不回傳 NaN）；既有測試數值不變且通過；CI 全綠 | 通過 |  | 通過（c03a28c，CI 全綠）；次要：慣性張量的對稱、半正定與三角不等式，統一錯誤型別；C113 仍待 D-15。見 docs/duet-review/D-11-review-1.md |
| D-12 | C101 | 氣動類比資料入庫（只負責資料；係數表與模型屬 C107，由製作端做）：稀薄流用 Shuttle、X-38、Orion 的 DSMC 橋接論文；上升段用 Ares I、SLS 的公開風洞或 CFD 數據。每筆附來源（網址、頁碼、圖表編號）、相似性理由（外形、馬赫數、Kn、Re 範圍）與適用範圍，標 analog。先讀 main 上已整合的 Gemini G-05 資料（C107 第 1 部分的 Shuttle 橋接），重複的條目引用既有來源 id，不另抄一份。讀不到原文的來源標 `primary_cited_not_yet_read`，不得填數字 | 新增 `data/aero_analogs.yaml`、`data/reference/aero_analogs/`（數位化表格與擷取紀錄）、`tests/checkpoints/C101_*.test.ts`；`tests/support/data_audit.ts`（只在 `DATA_FILES` 加入新資料檔；其他派工也會加，衝突時 rebase 保留全部） | 稽核測試：每個來源附頁碼與相似性理由；每個數值有 kind 與來源 id；數位化的點附量測不確定度；不改 `core/src/aero/` 與 C107 使用的任何檔案；CI 全綠 | 通過 |  | 通過（5109d08，CI 全綠）；交 C107：Fig. 11 在 Kn=1e-4 與 C107 差 1.9%，先查端點值出處。見 docs/duet-review/D-12-review-1.md |
| D-13 | C108 第 1 部分 | 再入加熱關聯式的獨立模組（不接進再入模擬；接線屬 C76，由製作端做）：層流到紊流轉捩（Berry & Horvath 的 Reθ/Me 準則，以 Shuttle 飛試數據為依據）、激波層輻射加熱（Tauber–Sutton 關聯式與其地球大氣係數表）、催化壁修正（含原 C103 的資料；表面復合效率取公開 TPS 材料數據）。每個係數附出處頁碼，寫進 code_constants.yaml。測試與 NASA 公開飛試或電弧風洞數據比對（例如 Shuttle 的邊界層轉捩飛試、FIRE II、Apollo 4），容差依數據本身的不確定度訂並寫明出處。Gemini G-08 的來源清單若已交付，先讀。讀不到原文的來源標 `primary_cited_not_yet_read`，不得填數字 | 新增 `core/src/thermo/transition.rs`、`core/src/thermo/radiation.rs`、`core/src/thermo/catalytic.rs`；`core/src/thermo/mod.rs`（只加 `pub mod` 行）；新增 `tests/checkpoints/C108_*.rs`、`data/reference/c108/`（比對用數位化數據與擷取紀錄）；`core/Cargo.toml`（檔尾新增 `[[test]]`）；`data/code_constants.yaml`（只新增本模組常數） | 三個關聯式各與至少一組公開飛試或電弧風洞數據比對，並落在寫明來源的容差內；非法輸入回傳錯誤；PR 說明寫明 C108 打勾仍要等 C76 接線；CI 全綠 | 已派發 |  | 裁定：輻射移到第 2 部分（優先取得 Tauber–Sutton 原文，否則 TM-102652 由兩方獨立轉錄；範圍外不外插）；催化第 1 部分只做解析檢查可；Goulard 式維持推導。更新說明、轉正式、CI 全綠即通過。見 docs/duet-review/D-13-review-1.md |
| D-14 | C80 | **D-04（PR #10）與 D-10 合併後才開始。** 把 C80（流體與熱）的測試改成能因壞物理失敗，做法同 D-02、D-04：死碼斷言（永遠成立或永遠不執行的分支）刪除或改成真正的斷言；單行公式自驗改與獨立參考值比對（NASA TN D-2267 的臨界 Bond 數、NASA SP-125 的管流、NIST 物性表值，附頁碼） | `tests/checkpoints/C80_reorientation.rs`（只改斷言與參考值，不改門檻的來源）；新增 `data/reference/c80/` | 每個改寫的斷言都附反例（故意改壞公式時測試會失敗），在 PR 說明列出；CI 全綠 | 待前置合併 |  |  |
| D-15 | C92 | **D-01（PR #9）、D-10（PR #16）與 D-11 合併後才開始。** 積分器：bench 與 determinism 在 RK4 的每個子步內求外力（不再整步凍結）；空速扣除隨地球自轉的大氣速度（ω 用 D-01 的 `env/earth.rs`）；全專案的地球半徑統一引用 `env/earth.rs`；四元數每步正規化；接觸改成掠擦偵測（子步內穿越也要抓到，只改偵測，不改接觸力模型，那屬 C128）；**另含 D-10 問題 2（監督 D-10 審查 1 裁定 (b)）**：`rk4_step` 與 `plane_contact` 本身改成回傳 `Result`（不加並存版本），bench.rs、determinism.rs、staging.rs 等 crate 內呼叫端改用 `try_*` 並把錯誤往上傳，經 `lib.rs` 的 wasm 匯出變成 JS 例外，再由 D-03 已完成的 Worker 錯誤路徑送到主執行緒；Worker 端若需要改程式，在 PR 提問，不自行擴大範圍。完成後 C113 第 1 部分才可打勾 | `core/src/bench.rs`、`core/src/determinism.rs`、`core/src/physics/rk4.rs`、`core/src/physics/rigid_body.rs`、`core/src/physics/contact.rs`（只改偵測）、`core/src/env/constants.rs`（只刪除或改指向 earth.rs 的重複半徑）、`core/src/vehicle/staging.rs`、`core/src/lib.rs`（兩者只改錯誤傳遞）；新增 `tests/checkpoints/C92_*.rs`；`core/Cargo.toml`（檔尾新增 `[[test]]`） | RK4 收斂階數為 4（同一軌跡三種步長的 Richardson 階數；依監督裁定 14，只在誤差高於捨入下限 100 倍的步長組檢查）；四元數範數漂移 ≤ 1e−12；既有守恆測試（C05、C60）仍通過；任何既有數值改變要在 PR 說明列出原因與幅度；CI 全綠；非法狀態進入 `rk4_step`、`plane_contact` 時回傳錯誤並在主執行緒收到（測試涵蓋 Rust 端回傳 Err 與 wasm 匯出拋出例外） | 待前置合併 |  |  |
| D-16 | C105 | **D-08（PR #15）與 D-09（PR #14）合併後才開始。** 大氣與風（含原 C76 第 6 部分）：US1976 在 86 km 的密度與導數連續（依 US1976 原文的幾何與位勢高度換算，附頁碼）；黏度用 Sutherland 公式、平均自由程用 US1976 公式；「真值大氣」（模擬用，含散布與 D-09 入庫的 Starbase 風）與「飛控名目大氣」（導引用）分開（審查 14 R14-2）；風場與亂流用 MIL-HDBK-1797 的頻譜，參數取自 D-09 入庫的資料；發射日期與太陽活動指數從設定讀取，不寫死 | `core/src/env/us1976.rs`、`core/src/env/nrlmsise00/mod.rs`（只改輸入介面）、`core/src/env/dispersion.rs`；新增 `core/src/env/wind.rs`；`core/src/env/mod.rs`（只加一行 `pub mod wind;`）；新增 `tests/checkpoints/C105_*.rs`；`core/Cargo.toml`（檔尾新增 `[[test]]`）；`data/code_constants.yaml`（只新增本次引入的常數） | 86 km 兩側密度與導數連續（差值在浮點捨入等級，門檻寫明推導）；亂流頻譜與 MIL-HDBK-1797 公式一致（頻帶與容差寫明）；真值與名目大氣可分開設定；既有大氣測試（C09、C59）仍通過；CI 全綠 | 待前置合併 |  |  |
| D-17 | C137 | **D-05（PR #11）、D-10、D-11 合併後才開始。** EKF 與感測器誤差：EKF 加入姿態、陀螺偏差與加速度計偏差狀態；電漿黑障期間 GNSS 不可用（黑障時段要有來源：公開直播的訊號中斷時段或文獻，附時間戳）；感測器偏差、隨機游走、延遲與量化取自 `data/sensors.yaml`（已補依據的值，未補的標 unverified 不可用）；GNSS 雜訊依 D-05 的結論設定（若 20 m 是 1σ，不得過度自信）；感測器→EKF→導引→飛控→致動器飽和的耦合測試 | `core/src/gnc/ekf.rs`、`core/src/sensors.rs`；新增 `tests/checkpoints/C137_*.rs`、`data/reports/c137_*.json`；`core/Cargo.toml`（檔尾新增 `[[test]]`） | NEES 在模型失配下仍可判定（卡方信賴區間，寫明自由度、機率與出處）；黑障期間協方差增長且不發散；既有 C30 測試仍通過或在 PR 說明逐條說明改變原因；CI 全綠 | 待前置合併 |  |  |
