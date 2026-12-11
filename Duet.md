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

## 待 D-06 合併後派發

| 派工編號 | CH | 理由 |
| --- | --- | --- |
| D-10 | C113 第 1 部分收尾 | 監督 D-06 審查：同意 `try_*` 並存設計，但 C113 不能憑並存打勾；要把呼叫端改用 `try_*`，原函式改 `pub(crate)` 或刪除。等 PR #12 合併後才轉「已派發」，避免與 D-06 衝突 |

## 派工表

| 派工編號 | CH | 派工內容 | 可修改的檔案 | 通過條件 | 狀態 | Duet 回報 | 監督意見 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| D-01 | C104 第 1 部分 | 新增地球模型模組：WGS84 定義常數（a、1/f、GM、ω）與導出量；大地座標 ↔ ECEF；ECI ↔ ECEF（IERS 2010 慣例：至少地球自轉角 ERA，歲差章動與極移可依 IAU 2006/2000A 或明列省略的誤差上限）；J2–J4 帶諧項重力加速度；日月位置（公開解析星曆，例如 Meeus 或 Montenbruck & Gill，附頁碼）與三體攝動；太陽輻射壓（球形，砲彈模型）。每個常數與係數附來源（NGA、IERS Conventions 2010 TN36、EGM2008 官方係數檔），寫進 `data/earth.yaml` 並通過 C73 稽核。不改任何既有呼叫端 | `core/src/env/earth.rs`（新增）、`core/src/env/mod.rs`（只加一行 `pub mod earth;`）、`data/earth.yaml`（新增）、`tests/checkpoints/C104_*.rs`（新增）、`core/Cargo.toml`（檔尾新增 `[[test]]`）；**12/11 擴充（回覆 PR #9 問題 1、2、5）**：`data/code_constants.yaml`（只新增 `core/src/env/earth.rs` 的條目）、`tests/support/data_audit.ts`（只在 `DATA_FILES` 加 `earth`）、`data/reference/horizons/`（新增，放 Horizons 參考值與查詢參數） | 與公開值比對，容差事先寫在測試裡：WGS84 導出量（b、e²）與 NGA TR8350.2 表值一致到 1e−9 相對；大地↔ECEF 往返 ≤ 1 mm；ERA 與 IERS 公式在指定 UT1 的值一致；J2–J4 重力與 EGM2008 截斷到 4 階的獨立計算一致；日月方向與公開星曆（JPL Horizons 的參考值存成檔案並附查詢參數）差 ≤ 0.1°；CI 全綠 | 進行中 | [草稿 PR #9](https://github.com/shiropai/starship-sim/pull/9)：提出 5 個範圍與來源問題。規格端 12/11 回覆：問題 1、2、5 已擴充清單；問題 3 由製作端把 C104 改「進行中」；問題 4（NGA、IERS、EGM2008、星曆書讀不到）：WGS84 的 a、GM、ω 與 J2 沿用 repo 內已有來源的值（`core/src/env/constants.rs` 與其登記），其餘新值先標 `primary_cited_not_yet_read` 並附完整引用與「待核對原文」，監督核對前程式不得使用；原文摘錄改派 Gemini G-14，最終做法由監督端裁定 | 審查 2：Horizons 原始回應與 SHA 已核對；等 G-14 摘錄經監督核對。見 docs/duet-review/D-01-review-2.md |
| D-02 | C129（Rust 部分） | 把下列測試改成「能因壞物理失敗」：單行公式自驗（C16、C17、C24、C57、C81）改與獨立參考值比對（解析解、公開表值或獨立實作，附來源）；循環驗證（C20）改用 NASA SP-106 等公開數據；C17 的零斷言補斷言。每個改過的測試要附一個「故意弄壞」的對照（在測試內用一個錯誤公式算一次，斷言它會被判失敗），做法同 C95_tests_catch_bad_implementations | `tests/checkpoints/C16_*.rs`、`C17_*.rs`、`C20_*.rs`、`C24_*.rs`、`C57_*.rs`、`C81_*.rs`；新增 `tests/checkpoints/C129_*.rs`；`core/Cargo.toml`（檔尾新增 `[[test]]`） | 每個列出的測試都有獨立參考值與一個被擋下的壞實作；不得放寬任何既有門檻；CI 全綠 | 通過 | [PR #8](https://github.com/shiropai/starship-sim/pull/8)：C16、C17、C20、C24、C57、C81 各加獨立參考值與被擋下的壞實作，C17 補斷言，既有門檻未改；本機 cargo 與 vitest 全過。待監督判斷：C17 的 ±10% 取自 TR R-376 擬合誤差（看過舊輸出後選定）；C20 的 SP-106 實驗點【找不到】。建議：K 值 0.1112 與 0.1113 待核對原文 | 通過（f0652c4，CI 四項全綠）：六個測試各有獨立參考值與被擋下的壞實作；C17 ±10% 接受（已標推導）；C20 實驗點、K 值、r_n≠1 m 案例交製作端後續。見 docs/duet-review/D-02-review-1.md |
| D-03 | C93 | Web Worker 清理：`owedMs` 累積與上限、`setTimeScale` 邊界（0、負值、NaN）、Worker 錯誤傳回主執行緒、快照序號環繞（2^32 或 Number.MAX_SAFE_INTEGER）；熱路徑每步配置記憶體改成重用緩衝；感測器取樣時間漂移（以整數步數排程，不累加浮點時間） | `web/src/sim/sim.worker.ts`、`web/src/sim/protocol.ts`、`core/src/sensors.rs`（只改取樣排程）、新增 `tests/checkpoints/C93_*.test.ts` 與 `tests/checkpoints/C93_*.rs`、`core/Cargo.toml`（檔尾新增 `[[test]]`）；**12/11 擴充（回覆 PR #7 問題 1、3）**：`web/src/sim/channel.ts`、`web/src/sim/client.ts`、`core/src/thermo/conduction.rs`（只改 `Wall::step` 的每步配置）；`core/src/sensors.rs` 另可改 `Sensor::measure` 的負延遲檢查。`core/src/aero/table.rs` 不給（製作端正在做 C107），該項移到 C107 | 每一項各有一個在舊程式上失敗、修好後通過的測試；感測器 10⁶ 步後取樣時間誤差為 0（整數排程）；既有 C02、C53、C54 測試不變且通過；CI 全綠 | 通過 | [PR #7](https://github.com/shiropai/starship-sim/pull/7)（已轉正式）：依審查 D-03-review-1 的 S-1～S-4 完成；protocol.ts 時間倍率上限 100 與欠款上限、sim.worker.ts tick 例外回傳、channel.ts 序號無號運算（2^32 環繞連續）、client.ts 錯誤傳遞、conduction.rs 去除每步配置、感測器整數排程與負延遲檢查；table.rs 依裁定留給 C107 | 通過（b21eb99，CI 全綠）：S-1～S-4、channel 環繞、client 錯誤傳遞、Wall::step 零配置且逐位元相同；次要：延遲檢查移到 Sensor::new。見 docs/duet-review/D-03-review-2.md |
| D-04 | C129 第 2 部分 | 其餘無效測試：C61（敏感度斷言必然成立）改成能因壞實作失敗的斷言（獨立算出的參考值，附來源）；C28 的「只看快照」補上數值斷言（只報告的量不得當門檻，斷言計算的內部一致性，例如殘差與守恆）；C02 與 C48 的 E2E 門檻依外部稽核 §4.2 收緊（新門檻寫明依據）。每項附一個被擋下的壞實作對照 | `tests/checkpoints/C61_*.rs`、`tests/checkpoints/C61_*.test.ts`、`tests/checkpoints/C28_ascent_calibration.rs`（只改斷言）、`tests/checkpoints/C02_snapshot_channel.e2e.ts`、`tests/checkpoints/C48_performance.e2e.ts`；新增 `tests/checkpoints/C129_*.rs` 或 `C129_*.test.ts`；`core/Cargo.toml`（檔尾新增 `[[test]]`） | 每個列出的測試都能因壞實作失敗；沒有放寬任何既有門檻；只報告的量不變成門檻；CI 全綠 | 退回 | [PR #10](https://github.com/shiropai/starship-sim/pull/10)：C61、C28、C02、C48 各與不來自被測程式的參考值比對並附被擋下的壞實作（例：C61 用線性斜坡下 Bo 越過門檻的解析時間）；既有門檻未放寬，只報告的量未變門檻；沒有新增 C129 檔 | 退回 R1：C48 壞實作對照用 3×實測值，機器較快時會誤判，改固定值（2×POWERED_US、COAST_FACTOR/2）；其餘 C28、C61、C02、C48 可接受。見 docs/duet-review/D-04-review-1.md |
| D-05 | C102 | 太空級 GNSS 收尾：寫稽核測試，證明 `data/sensors.yaml` 每筆 GNSS／導航感測器的 GNSS 參數（更新率、位置與速度精度、冷啟動、可用速度與高度）都出自同一份文件（G-06 的 L3Harris TruTrak-M HDA 規格書），且標 analog 與相似性理由；OEM729 不再被任何感測器引用；σ 敏感度（G-06 整合時留下）：導航誤差 σ 取規格書上下限時，C79 動壓預算與 EKF NEES 的變化，只報告；**監督 12/11 補充**：報告與 C30 的模型限制要寫明，若規格書的 20 m 是 1σ，EKF 目前的設定就過度自信 | 新增 `tests/checkpoints/C102_*.rs` 或 `C102_*.test.ts`、`data/reports/c102_gnss_sensitivity.json`、`tools/c102_gnss_sensitivity.*`；`core/Cargo.toml`（檔尾新增 `[[test]]`）；`data/sensors.yaml` 只限 GNSS 感測器的 `source`／`basis` 文字修正 | 把任一參數改成另一份文件或刪掉 analog 標註時稽核測試會失敗；OEM729 引用為 0；敏感度報告由工具重新產生且 CI 檢查一致；CI 全綠 | 進行中 | [草稿 PR #11](https://github.com/shiropai/starship-sim/pull/11)：GNSS 單一文件稽核與 σ 敏感度已寫好，卡在範圍外的 C86 測試用 `f.slice(0, 3)` 取編號，把 C102 誤判成 C10；修法改派 D-07 | 內容審查無需修改；等 D-07 修好 C86/C73 的 slice(0,3) 後轉正式 PR、CI 全綠即通過。見 docs/duet-review/D-05-review-1.md |
| D-06 | C113 第 1 部分 | 邊界測試（不新增依賴，用表格驅動的 NaN、±Inf、0、極大值、負質量與負時間步）：`core/src/gnc/` 的公開 API（ascent、ekf、entry、entry3d）、`core/src/physics/rigid_body.rs`、`core/src/fluid/` 的公開函式。遇到非法輸入會 panic、回傳 NaN 或默默接受的，改成回傳錯誤；不改合法輸入下的數值結果 | 上述目錄與檔案；新增 `tests/checkpoints/C113_*.rs`；`core/Cargo.toml`（檔尾新增 `[[test]]`）；`data/code_constants.yaml`（只新增本次引入的常數） | 每個公開 API 對每類非法輸入都有測試並回傳錯誤；既有 C20、C21、C22、C30、C49、C50、C88 測試數值不變且通過；CI 全綠 | 監督審查中 | [PR #12](https://github.com/shiropai/starship-sim/pull/12)：gnc（ascent、ekf、entry、entry3d）、rigid_body、fluid（pipe、settling、slosh）的公開函式加 `try_*` 版本回傳 `Result<_, InputError>`，原函式保留（範圍外呼叫者多，比照 tank.rs 的 try_step_open）；合法輸入逐位元不變。待監督裁定：並存 `try_*` 的設計，以及原函式的兩個行為例外 | 審查通過，待 cargo test 綠燈；同意 try_* 設計，但 C113 不可憑此打勾，需後續派工切換呼叫端並收起原函式。見 docs/duet-review/D-06-review-1.md |
| D-07 | C56 測試基礎設施（解開 D-05） | `tests/checkpoints/C86_flagged_values.test.ts` 第 77 行與 `tests/checkpoints/C73_first_principle.test.ts` 第 59 行用 `f.slice(0, 3)` 取 checkpoint 編號，三位數編號（C102、C104、C113、C129 等）會被截成兩位數。改成解析完整編號（例如 `f.match(/^C\d+/)?.[0]`），並全 repo 搜尋同類寫法（tests、tools、web/src）一併列出；在這兩個測試內各加一個反例：`C102_x.rs` 必須對到 C102 而不是 C10 | `tests/checkpoints/C86_flagged_values.test.ts`、`tests/checkpoints/C73_first_principle.test.ts`；搜尋到的其他同類寫法只列在 PR 說明，不改 | 兩個測試對三位數編號判定正確並有反例；既有判定結果對兩位數編號不變；CI 全綠 | 已派發 | | |
| D-08 | C113 第 2 部分 | 邊界測試（同 D-06 做法，不新增依賴，表格驅動 NaN、±Inf、0、極大值、負值）：`core/src/env/us1976.rs`、`core/src/env/nrlmsise00/`、`core/src/env/dispersion.rs` 的公開函式（高度、緯度、日期、F10.7、Ap 超出模型定義域時回傳錯誤，定義域依各模型原始文件，附頁碼）、`core/src/tower/` 的公開 API。沿用 D-06 的 `try_*` 並存做法，等監督對 D-06 的裁定；裁定若不同，照裁定改 | 上述檔案；新增 `tests/checkpoints/C113_*.rs`（檔名與 D-06 不同）；`core/Cargo.toml`（檔尾新增 `[[test]]`）；`data/code_constants.yaml`（只新增本次引入的常數） | 每個公開 API 對每類非法輸入都有測試並回傳錯誤；定義域邊界附來源；C09、C10、C59、C76、C32、C90 既有測試數值不變且通過；CI 全綠 | 已派發 | | |
| D-09 | C98 | Starbase 大氣與風資料入庫：NOAA IGRA v2 測站 USM00072250（Brownsville）探空、MERRA-2 或 ERA5 的發射場格點、HWM14、MIL-HDBK-1797 的亂流頻譜參數。原始大檔不進 git，用以網址、版本、SHA-256 釘住的下載工具（同 Blender 做法）；入庫的是精簡後的統計（各高度風速與方向分布、溫度與密度散布）與重算腳本。每個資料集附版本、下載日期、授權與引用格式 | 新增 `data/atmosphere/starbase/`、`tools/c98_*`、`tests/checkpoints/C98_*.test.ts` 或 `C98_*.rs`、`data/reports/c98_*.json`；`core/Cargo.toml`（檔尾新增 `[[test]]`）；`tests/support/data_audit.ts`（只在 `DATA_FILES` 加入新資料檔） | 散布統計可由工具從原始資料重算並和入庫值一致；每個資料集有版本、下載日期與授權；C73 稽核通過；CI 全綠。製作端需先把 C98 改「進行中」 | 已派發 | | |
| D-10 | C113 第 1 部分收尾 | **D-06（PR #12）合併後才開始。** 把 D-06 新增的 `try_*` 變成唯一的公開入口：`core/src/bench.rs`、`core/src/physics/contact.rs`、`core/src/physics/rk4.rs` 與所有測試裡對 gnc（ascent、ekf、entry、entry3d）、rigid_body、fluid（pipe、settling、slosh）原函式的呼叫改用 `try_*` 並處理錯誤；原函式改 `pub(crate)` 或刪除。合法輸入結果逐位元不變 | `core/src/bench.rs`、`core/src/physics/contact.rs`、`core/src/physics/rk4.rs`、`core/src/gnc/`、`core/src/physics/rigid_body.rs`、`core/src/fluid/`、`core/src/lib.rs`（只改 wasm 匯出處的呼叫）、`tests/checkpoints/` 中呼叫這些函式的測試檔（只改呼叫方式，不改斷言與門檻） | crate 外不能再呼叫未檢查的原函式（編譯期保證）；所有既有測試數值不變且通過；CI 全綠 | 待前置合併 | | |
