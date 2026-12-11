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

狀態只能是：已派發、進行中、Duet 完成、監督審查中、通過、退回、已整合。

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

## 派工表

| 派工編號 | CH | 派工內容 | 可修改的檔案 | 通過條件 | 狀態 | Duet 回報 | 監督意見 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| D-01 | C104 第 1 部分 | 新增地球模型模組：WGS84 定義常數（a、1/f、GM、ω）與導出量；大地座標 ↔ ECEF；ECI ↔ ECEF（IERS 2010 慣例：至少地球自轉角 ERA，歲差章動與極移可依 IAU 2006/2000A 或明列省略的誤差上限）；J2–J4 帶諧項重力加速度；日月位置（公開解析星曆，例如 Meeus 或 Montenbruck & Gill，附頁碼）與三體攝動；太陽輻射壓（球形，砲彈模型）。每個常數與係數附來源（NGA、IERS Conventions 2010 TN36、EGM2008 官方係數檔），寫進 `data/earth.yaml` 並通過 C73 稽核。不改任何既有呼叫端 | `core/src/env/earth.rs`（新增）、`core/src/env/mod.rs`（只加一行 `pub mod earth;`）、`data/earth.yaml`（新增）、`tests/checkpoints/C104_*.rs`（新增）、`core/Cargo.toml`（檔尾新增 `[[test]]`） | 與公開值比對，容差事先寫在測試裡：WGS84 導出量（b、e²）與 NGA TR8350.2 表值一致到 1e−9 相對；大地↔ECEF 往返 ≤ 1 mm；ERA 與 IERS 公式在指定 UT1 的值一致；J2–J4 重力與 EGM2008 截斷到 4 階的獨立計算一致；日月方向與公開星曆（JPL Horizons 的參考值存成檔案並附查詢參數）差 ≤ 0.1°；CI 全綠 | 已派發 | | |
| D-02 | C129（Rust 部分） | 把下列測試改成「能因壞物理失敗」：單行公式自驗（C16、C17、C24、C57、C81）改與獨立參考值比對（解析解、公開表值或獨立實作，附來源）；循環驗證（C20）改用 NASA SP-106 等公開數據；C17 的零斷言補斷言。每個改過的測試要附一個「故意弄壞」的對照（在測試內用一個錯誤公式算一次，斷言它會被判失敗），做法同 C95_tests_catch_bad_implementations | `tests/checkpoints/C16_*.rs`、`C17_*.rs`、`C20_*.rs`、`C24_*.rs`、`C57_*.rs`、`C81_*.rs`；新增 `tests/checkpoints/C129_*.rs`；`core/Cargo.toml`（檔尾新增 `[[test]]`） | 每個列出的測試都有獨立參考值與一個被擋下的壞實作；不得放寬任何既有門檻；CI 全綠 | 已派發 | | |
| D-03 | C93 | Web Worker 清理：`owedMs` 累積與上限、`setTimeScale` 邊界（0、負值、NaN）、Worker 錯誤傳回主執行緒、快照序號環繞（2^32 或 Number.MAX_SAFE_INTEGER）；熱路徑每步配置記憶體改成重用緩衝；感測器取樣時間漂移（以整數步數排程，不累加浮點時間） | `web/src/sim/sim.worker.ts`、`web/src/sim/protocol.ts`、`core/src/sensors.rs`（只改取樣排程）、新增 `tests/checkpoints/C93_*.test.ts` 與 `tests/checkpoints/C93_*.rs`、`core/Cargo.toml`（檔尾新增 `[[test]]`） | 每一項各有一個在舊程式上失敗、修好後通過的測試；感測器 10⁶ 步後取樣時間誤差為 0（整數排程）；既有 C02、C53、C54 測試不變且通過；CI 全綠 | 已派發 | | |
