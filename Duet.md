# Duet 派工登記簿

Duet 是第二個 Claude Code 代理，只在 GitHub 上工作。這份檔案是 Claude（規格端派工、製作端整合）、Duet（執行）與監督端（審查）共用的派工紀錄。給 Duet 的完整指示在 [docs/duet/PROMPT.md](docs/duet/PROMPT.md)。

和 Gemini 不同，Duet 可以改程式、資料與測試，但**只能改該筆派工「可修改的檔案」欄列出的檔案**。

## ⛔ 禁令：不要讀 Flight 16 的時間軸與遙測（2026-12-22 起）

Flight 16 已在台灣時間 2026-12-22 早上升空，監督端把它留作盲測。**模型、輸入、門檻與預測值全部先提交到 main、並由監督端公告解除之前，任何人都不得讀取、搜尋、記錄或引用 Flight 16 的時間軸與遙測**，包括直播畫面、官方頁面、新聞、維基與論壇上的速度、高度、事件時刻與落點。

- 只有監督端指定的人，在需要確認引擎是否正常時才可以看直播的引擎圖示；速度與高度在同一個畫面，所以要先用固定座標把畫面裁成只剩引擎圖示再看，截圖也只存裁過的，不記速度、高度與時刻。Duet 與 Gemini 都不做這件事。
- 查其他航次的資料時，如果意外看到 Flight 16 的數字，不要寫進任何檔案，也不要寫出數字，只在 PR 說明「看到了哪一類資料、在哪個網頁」，由監督端判斷盲測是否還成立。
- **監督端公告解禁之前，Duet 不做也不審這三類工作**：Flight 16 的預測與門檻、V3 飛行程序的輸入、上升與返航時刻的比對。原因：D-88 找直播連結時，把 Flight 16 的頁面資料也抓了下來，裡面有事件時間表。沒有數字進到儲存庫，盲測仍然成立，但不能當成沒看過（docs/duet-review/D-88-review-2.md）。
- **查 SpaceX 官網的資料，一次只取一個航次**，不要整批抓。

## ⚠ 動手前先看：分支規則（2026-12-25 更新）

先前排隊的分支（D-15、D-28、D-49、D-83、D-96、D-108、D-109、D-110）已在 2026-12-24 前全部合併，**不要再往這些分支推**。D-37、D-50、D-57、D-74、D-88（PR #159、#154、#155、#153、#158）已在 2026-12-25 經整合分支（PR #164）合併，**也不要再推**。還要改的 Duet 分支有 D-116（PR #168，退回）與 D-25（PR #33，還沒做完）；D-107（PR #123）與 D-26（PR #169）已通過，等合併，不要再推。

改這兩個分支時：

1. 先 `git fetch origin`，以 `origin/duet/D-xx` 的最新提交為準，再開始改。本機舊的分支不要直接往上推。
2. 不可強制推送（`--force`、`--force-with-lease` 都不行），否則會蓋掉製作端的提交。
3. 要跟上 main 時用 merge，不要 rebase。這幾個分支不適用 PROMPT.md 的「先 rebase 到最新的 main」。
4. 推送被拒絕時，先 fetch 再合併遠端的提交，不要覆蓋。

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

**報告重產（監督第 7 輪通則）**：改 `data/*.yaml` 的派工，可以在獨立的 commit 用既有工具或開關重產 `data/reports/*.json`；那個 commit 只能放機械輸出，不得手改。

**授權登記（監督 test-review-2026-12-19-a 通則）**：任何 PR 只要新增 `data/reference/` 底下的子目錄，或引進新的外部來源（文件、資料檔、網址），就要在同一個 PR 更新 `data/reference/licenses.yaml`：每個新條目寫 `rights.status`；還沒讀過條款的寫「待查證」並附理由。`data/reference/licenses.yaml` 對每筆派工都視為在允許清單內，但只能追加或修正該 PR 帶進來的條目。`tests/lint/licenses_inventory.test.ts` 會擋下漏登的條目與無法解析的網址（含全形文字或括號不成對）。

**產生區塊（規格 rev 381 §16.9 流程改善）**：job PR 不得改規格 rev 號、checkpoint 統計數字，或任何 `<!-- generated:start -->` 到 `<!-- generated:end -->` 的產生區塊。這些由規格端在改 rev 的同一個 commit、或由製作端合併 PR 後用產生器更新。

**來源存檔（監督第 9 輪通則）**：`data/*.yaml` 新增或改動來源時，同一個 PR 就要用 `node tools/c62_archive_lookup.mjs --query` 重產 `data/reference/archive/source_archive.yaml`，不得手填。這個檔案對每筆派工都視為在允許清單內。連不到 archive.org 時在 PR 寫明，交製作端在 Mac 上跑。

**測試讀取（監督第 9 輪通則）**：測試不得從 note 之類給人看的文字解析數值或日期，要讀結構化欄位；沒有欄位就先加欄位。

Duet 一律不得：直接推 main、合併自己的 PR、修改 `Duet.md`、`Gemini.md`、`docs/SPEC.md`、`docs/CHECKPOINTS.md`、`docs/reviews/`、`docs/duet-review/`、`README.md`、`.github/`，以及任何未列在該筆派工的檔案。`core/Cargo.toml` 只能在檔尾**新增** `[[test]]` 區塊，不可改動既有內容。

## 主線優先（規格 rev 382 §16.9 流程改善；Nicholas 12/22：「現在全線開始工作」）

關鍵路徑是 C104 → C105 → C112（上升段垂直切片，止於熱分離）。Duet 請依下列順序處理，排在其他派工前面：

1. **D-01（C104 第 1 部分，PR #9）**：已合併。
2. **D-39、D-105、D-106（C105）**：已合併。
3. **D-96（C137）**：已合併。
4. **D-116（C111 第 1 部分，PR #168，退回）**：現在最先修，四項，見 docs/duet-review/D-116-review-1.md。在原分支上改，改檔範圍不擴大。D-26（C128，PR #169）審查 2 已通過、等合併，不要再改內容。D-27（C106）已合併（PR #175，2026-12-27），所以 **D-34（C110）與 D-117（C119）可以開始**，排在 D-116 之後。D-74 已合併。
5. **D-107（PR #123）**：審查 3 已通過，等合併，不要再改內容；排在最後合併，合併前由製作端重產一次報告，見 docs/duet-review/D-107-review-3.md。**D-25（C132，PR #33，草稿）**：排在 D-116 之後續做，照 docs/duet-review/D-25-review-2.md：STS-1 比對只報告；另外加做 LI-900 實測導熱係數的比對。
6. **D-111（改用 GFZ，含 Flight 15 的 81 日平均重算）**：已合併（PR #166，2026-12-27），Duet 不用再做。
7. **D-112（C105，ERA5 高度換算）**：製作端已完成並合併（PR #138），Duet 不用做。
8. **D-15（C92，積分器）**：已合併（PR #142，2026-12-24），Duet 不用再做。
9. 其他派工照原順序。

主線上其他人的工作：

| 誰 | 工作 |
| --- | --- |
| 製作端 | 合併已通過審查的 PR：每個都要 Nicholas 本人同意，每合併一個等 CI 全綠再合併下一個 |
| 製作端 | C98 的 ERA5 接線與 10 m 風 |
| 製作端 | C112 的助推段（PR #137）已合併。C28 擬合修正（PR #139）也已合併，C112 已打勾；C28 下次重算時改用 `env::earth` 的當地重力（最晚在 A1 用 Flight 11 驗證之前），求解方法要讓至少三個起點到同一個最小值，並一起改 `tools/calibration/booster_dry_bound.py`（test-review-2026-12-22-e 第 3 節） |
| 製作端 | C138 接上 Ship 再入與翻轉段時，導航濾波器補償 IMU 延遲（D-96 審查；C137 之後做，不擋 C112） |

## 第十一批的挑選理由（2026-12-25，監督 docs/reviews/review-2026-12-24-a-seven-prs-next-batch.md；大斷點：審查通過的 PR 已全部合併，C104、C92、C41 已打勾）

**main 的四項測試全綠、而且 Nicholas 啟動之後才開始。** 開工時一律從最新的 main 開分支。

放行 D-26、D-27，新增 D-113 到 D-119 共 7 件；D-34、D-117 等 D-27 合併。D-33 仍不派（`Sim` 還沒有感測器輸出）。不增加 CH。逐件核對過，沒有一件碰到檔頭禁令列的三類工作（Flight 16 的預測與門檻、V3 飛行程序的輸入、上升與返航時刻的比對）。

| 順序 | 派工編號 | 說明 |
| --- | --- | --- |
| 第一波 | D-27、D-116、D-26 | 依這個順序做，也可以同時做。D-27 擋住 C110、C111 與 D-34、D-117；D-116 是獨立模組，C111 的正式計算在等它（監督裁定 99、103）；D-26 擋住 C135。不得改變既有呼叫端與 C42 雜湊 |
| 第二波（可以和第一波同時） | D-118、D-114、D-113、D-115、D-119 | 獨立模組。D-114 要動 `core/src/thermo/mod.rs`，D-25（PR #33）若先合併就以它為準 |
| 第三波（D-27 合併後） | D-34、D-117 | 都要用 D-27 的時變慣量或變質量剛體 |

檔案衝突：沒有兩件改同一個程式檔的既有內容，只有共用檔會各自追加。`core/Cargo.toml` 檔尾與 `data/code_constants.yaml` 每件都可能動；`core/src/physics/mod.rs` 是 D-26、D-27、D-34；`core/src/fluid/mod.rs` 是 D-113、D-115。衝突時兩邊的行都保留。同一波通過審查的 PR 由製作端合成一個整合分支，Nicholas 一次同意。

## 派工表

已整合的派工與第一到第十批的挑選理由移到 [docs/duet/ARCHIVE.md](docs/duet/ARCHIVE.md)，新的派工不用讀。狀態改成「已整合」後，把整列原樣搬到封存檔，兩邊不可以重複；進度總覽兩份一起讀。

| 派工編號 | CH | 派工內容 | 可修改的檔案 | 通過條件 | 狀態 | Duet 回報 | 監督意見 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| D-25 | C132 第 1 部分 | **12/12 放行（前置 PR 已合併）。** TPS 傳導獨立模組（不接進再入模擬）：溫變物性（Shuttle LI-900 瓦與 RCG 塗層等公開 NASA 數據，標 analog「同級材料」；Starship 瓦材未公開）；表面輻射冷卻耦合（q = εσT⁴，ε 附來源）；多層結構（瓦、應變隔離墊、結構鋼）；熱滲入低溫貯箱壁的邊界條件。與公開電弧風洞或飛試的溫度歷程比對 | 新增 `core/src/thermo/tps.rs`；`core/src/thermo/mod.rs`（只加一行 `pub mod`）；`core/src/thermo/conduction.rs`（只加溫變物性所需介面，既有結果逐位元不變）；新增 `tests/checkpoints/C132_*.rs`、`data/reference/c132/`；`core/Cargo.toml`（檔尾新增 `[[test]]`）；`data/code_constants.yaml`（只新增本模組常數） | 能量守恆（門檻由數值誤差推導並寫明）；STS-1 溫度歷程比對（只報告）與 LI-900 實測導熱係數比對都做完並全部列出（審查 2 改，原為至少一組溫度歷程在容差內）；既有 C80、C76 測試不變；PR 說明寫明 C132 打勾還要等 C108 與 C76 接線；CI 全綠 | 進行中（草稿） | [PR #33](https://github.com/shiropai/starship-sim/pull/33)（草稿）：還沒做完，缺審查 1 要的 STS-1 溫度比對，不進這次的整合分支 | 審查 2：STS-1 只報告，加做導熱係數比對。見 docs/duet-review/D-25-review-2.md |
| D-26 | C128 | **12/25 放行：D-15 與 D-15 加快（PR #142、#163）都已合併。**接觸模型（裁定 22 的 C90b）：移動有限平面或 ECEF 地表、靜摩擦、法向量檢查、分離時不累計能量；含載具偏離模型，C32 中止後「無臂與載具接觸」可用幾何判定（審查 16 R16-2）。摩擦係數用 C77 已入庫的鋼對鋼乾摩擦上下限 0.5、0.97（NASA TN D-5916，analog），兩端都跑，不自選單一值（12/25 補充：掠擦偵測 D-15 已做，這件只要不弄壞；既有 `plane_contact` 等函式的簽名與逐位元結果不變，新功能用新函式） | `core/src/physics/contact.rs`；新增 `core/src/physics/contact_geometry.rs`；`core/src/physics/mod.rs`（只加一行）；新增 `tests/checkpoints/C128_*.rs`；`core/Cargo.toml`（檔尾新增 `[[test]]`）；`data/code_constants.yaml`（只新增本次引入的常數） | 地表靜置物體相對速度為 0；靜摩擦停在斜坡（臨界角 tan θ = μ 解析解比對）；掠擦被偵測；分離不增加能量；C32 中止後無接觸可由幾何判定；既有 C11 測試仍通過；既有呼叫端與 C42 雜湊不變；C48 門檻 40 µs 不變；CI 全綠 | 通過（待合併） | [草稿 PR #169](https://github.com/shiropai/starship-sim/pull/169) | 審查 2 通過（74ae7de2）；接觸點只算正面進來的，刷毛隨平面轉。塔臂尺寸沒有來源，只能寫「在這組測試尺寸下」；通訊中斷那一案「不能確定」，留給 C36。見 docs/duet-review/D-26-review-2.md |
| D-33 | C55 | **先不派（監督 advice-2026-12-22-next-batch-rev444）：`Sim` 還沒有感測器輸出；等感測器接進 `Sim`，且 D-83 合併後才開始。** 感測器檢視介面：任選感測器看即時數值與曲線，標示「模擬感測器」；數值來自模擬核心的感測器輸出（含 D-17 的偏差、雜訊、延遲），unverified 的參數不顯示數字而顯示 `--` | `web/src/` 下新增感測器檢視的元件檔（檔名在 PR 列出）與掛載點的最小改動；新增 `tests/checkpoints/C55_*.e2e.ts` | Playwright 逐一選取全部感測器，皆顯示數值或 `--`；數值與模擬核心同一時刻的輸出一致（反例：換掉輸出時測試失敗）；標示「模擬感測器」；CI 全綠 | 待前置合併 | | |
| D-34 | C110 | **12/27 放行：D-27 已合併（PR #175）。** 晃動回耦合 6DOF：2D 或多模態晃動（NASA SP-106 的等效擺或彈簧–質量模型，參數附頁碼），晃動力與力矩回饋到剛體；6DOF、變質量與晃動的耦合測試（12/25 補充：用 D-27 的時變慣量；參考資料用 `data/reference/slosh/`） | `core/src/fluid/slosh.rs`；新增 `core/src/physics/slosh_coupling.rs`；`core/src/physics/mod.rs`（只加一行）；新增 `tests/checkpoints/C110_*.rs`；`core/Cargo.toml`（檔尾新增 `[[test]]`） | 晃動頻率與 NASA SP-106 比對（容差依原文數據散布）；耦合下動量與能量守恆（門檻由數值誤差推導）；既有 C20、C22 測試仍通過；C42 雜湊不變；CI 全綠 | 已派發 |  |  |
| D-107 | C44 第 2 部分（授權「只存事實」掃描） | 監督 test-review-2026-12-19-c 第 3 節。優先序依 §16.9：C44 屬最後一組，排在本批其他派工之後，不得插到現行 P0／P1 前面。寫 `tools/licence_facts_scan` 與測試，輸出 `data/reports/licence_facts_scan.json`。對 `data/reference/licenses.yaml` 每筆「待查證」條目列出：(1) used_in 每個檔案的類型，標出二進位或媒體檔（影像、影片、柵格、模型、壓縮檔）；(2) 檔內每段引號引文，超過一句或超過 200 字元者全部列出，交監督人工判讀（這只是篩選門檻，不是通過標準）；(3) 是否引用影像、影片路徑或嵌入連結。分類：有二進位或媒體、或檔案本身是下載來的，判 A 類；其餘判 B 類候選。只掃描與分類，不改 licenses.yaml 的狀態 | 新增 `tools/licence_facts_scan.*`、`data/reports/licence_facts_scan.json`（由工具產生）、`tests/lint/licence_facts_scan.test.ts` 或 `tests/checkpoints/C44_facts_scan.test.ts` | 每筆「待查證」條目都出現在報告並有 A／B 分類；反例：假影像檔與一段長引文都必須被標出；報告可由工具重產且 CI 核對一致；CI 全綠 | 通過 | [PR #123](https://github.com/shiropai/starship-sim/pull/123)（12/20 開，正式） | 審查 3：通過，照更正入庫。排最後合併，合併前重跑 `tools/licence_facts_scan.mjs` 重產報告。見 docs/duet-review/D-107-review-3.md |
| D-116 | C111 第 1 部分 | 依程式模組類通用規則（第七批 R-模組）。只完成該 CH 的一部分，不能單獨讓 CH 打勾。線性穩定裕度工具：由轉移函數求增益與相位裕度。C82 的控制增益裕度之後可用。不設計控制器，也不挑增益；裕度門檻沒有來源就不寫 | 新增 `core/src/gnc/margins.rs`、`core/src/gnc/mod.rs`（追加一行）、`tests/checkpoints/C111_margins.rs`；`core/Cargo.toml`（檔尾新增 `[[test]]`）；`data/code_constants.yaml`（只新增本模組常數） | 對有解析解的二階、三階系統；含純時間延遲、多個穿越頻率、條件穩定、開迴路不穩定四種案例，並用閉迴路極點或 Nyquist 圈數核對；純時間延遲用精確的 e^(−sT)，不可只用有理式近似，用近似時列出差異；頻率掃描的範圍與間距附收斂證據，找不到穿越頻率時回傳「沒有穿越」，不可回傳無限大；C111 不因這件打勾，也不得寫「控制足夠」；既有測試與 C42 雜湊不變；CI 全綠 | 退回 | [PR #168](https://github.com/shiropai/starship-sim/pull/168) | 審查 1：退回，四項要修。見 docs/duet-review/D-116-review-1.md |
| D-117 | C119 第 1 部分 | 依程式模組類通用規則（第七批 R-模組）。只完成該 CH 的一部分，不能單獨讓 CH 打勾。RocketPy 單節無控制 6DOF 比對，**12/27 放行：D-27 已合併（PR #175）。**（規格 §16.8 要求 6DOF，變質量剛體在 D-27）。兩邊用同一組輸入；用短程低空案例，寫明兩邊的地球模型差異 | 新增 `tools/c119_rocketpy/`、`data/reference/c119/`、`tests/checkpoints/C119_rocketpy.rs`；`core/Cargo.toml`（檔尾新增 `[[test]]`）；`data/code_constants.yaml`（只新增本模組常數）；`data/reference/licenses.yaml`（登記來源） | 先提交要比的量（燃盡速度、頂點高度、頂點時間、射程）再跑；規格既定的差 ≤ 1%；兩邊各自做步長收斂，誤差遠小於 1%；RocketPy 只當外部工具，版本固定，CI 讀入庫輸出、不安裝它；不使用 Starship 飛行資料。留出驗證（A6）不在本件；既有測試與 C42 雜湊不變；CI 全綠 | 已派發 |  |  |
