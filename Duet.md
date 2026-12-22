# Duet 派工登記簿

Duet 是第二個 Claude Code 代理，只在 GitHub 上工作。這份檔案是 Claude（規格端派工、製作端整合）、Duet（執行）與監督端（審查）共用的派工紀錄。給 Duet 的完整指示在 [docs/duet/PROMPT.md](docs/duet/PROMPT.md)。

和 Gemini 不同，Duet 可以改程式、資料與測試，但**只能改該筆派工「可修改的檔案」欄列出的檔案**。

## ⚠ 動手前先看：製作端也在這幾個分支上工作（2026-12-22）

製作端已在下列分支推了新提交（併入 main、解衝突、補必改項）：

| 分支 | 最新提交（台北時間 12/22 12:48） |
| --- | --- |
| `duet/D-01` | 16a5a9e |
| `duet/D-28` | d1450e6 |
| `duet/D-49` | 9f4970d |
| `duet/D-83` | b7f2f52 |
| `duet/D-104` | a9c2363（疊放） |
| `duet/D-36` | af65159（疊放） |
| `duet/D-66` | 651a48b（疊放） |
| `duet/D-103` | 65ce376（疊放） |
| `duet/D-101` | 7ac0807（疊放） |
| `duet/D-102` | 64eb07b（疊放） |

**合併順序**：D-104 → D-36 → D-66 → D-103 → D-101 → D-102。Duet 若在其中一個推新提交，排在它後面的分支都要重新合併並重跑 CI。

上表的分支都已審查通過，正在排隊合併，**非必要不要動**。已合併的分支不再列出。

Duet 要再改這些分支時：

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

1. **D-01（C104 第 1 部分，PR #9）**：已審查通過，等 CI 後由製作端合併；Duet 不用再動。原本的 24 小時接手規則已取消。
2. **D-39、D-105、D-106（C105）**：已合併。
3. **D-109（PR #131，退回小修）**：現在就做。兩點必修見 docs/duet-review/D-109-review-1.md：論文第 2 頁寫明 OASPL_max 是 1 秒最大值；加列 10.5 km 比對，只報告、不列入判定。事先登記的門檻不改，更正寫在 README 末尾新的一節。D-49 合併後把 main 併進來，CI 才會跑。D-108、D-110 已通過，不用再動。
4. **D-74（C104 第 3 部分，時間尺度）**：D-109 修完後接著做這件。
5. **D-111（改用 GFZ，含 Flight 15 的 81 日平均重算）**：D-104 與 D-110 合併後、約 12/25 開始，期限 12/31。
6. **D-15（C92）**：C112 合併後第一個放行，現在先不要動。
7. 其他派工照原順序。

主線上其他人的工作：

| 誰 | 工作 |
| --- | --- |
| 製作端 | 依監督第 9 輪的順序合併（等 Nicholas 本人同意，每合併一個等 CI 全綠）：D-86 → D-85 → D-39 → D-105 → D-106；再來 D-93 → D-97 → D-104；其餘順序見 `docs/reviews/review-2026-12-22-round9.md` 第 2 節 |
| 製作端 | C98 的 ERA5 接線與 10 m 風；D-01 合併後接著做 C104 第 2 部分（既有呼叫端改用同一套地球常數），不等 C92（監督同意）。**接線前必須先完成**（D-01 審查 4）：加入有出處的 GMST 式子，把日月向量轉到 ERA 所用的座標系，並附測試（轉換前後的差等於 GMST − ERA） |
| 製作端 | C50 的 Monte Carlo 改平行跑：輸出必須和現在逐位元相同，不得減少案例數（CI 目前單這一項要 19 分鐘） |
| 製作端 | C112：把 L0、6DOF、上升導引接進 `Sim::step`；大氣必須呼叫 D-105 的濕空氣版本；外力在 RK4 每個子步內求值，空速扣掉隨地球自轉的大氣速度，並附「改成整步凍結就必須失敗」的測試（監督 test-review-2026-12-22-b 第 13 節） |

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

## 第五批的挑選理由（2026-12-12，規格 rev 374；Nicholas：「先檢核再發一批工作（不要太少）」）

D-04、D-07、D-08 已合併；監督第四輪（f6f8499）通過 D-05、D-09、D-11、D-12，並建議放行 D-14、D-16、D-17、C108 第 2 部分與 ARES_A106 數位化。第五批新增 D-18 到 D-29 共 12 件，並放行 D-14、D-16（縮小範圍）、D-17。現在就能開工的有 9 件：D-14、D-16、D-17、D-19、D-20、D-21、D-22、D-28、D-29；其餘 7 件標明前置條件。**Duet 先把 D-10 收尾**（只差兩項小修），D-14 與 D-17 動到 D-10 的同一批檔案，D-10 合併後要立即 rebase。仍不碰製作端的 C99（含裁定 26）、C107、C63、C39、C76，也不碰未關閉的 D-01、D-05、D-09 到 D-13 的檔案。

| 派工編號 | CH | 理由 |
| --- | --- | --- |
| D-14 | C80（放行） | 監督第四輪建議放行；依賴 C129 已由 D-02、D-04 完成。C80 測試檔也被 D-10 改呼叫方式，D-10 合併後 rebase |
| D-16 | C105 第 1 部分（放行） | D-08 已合併，大氣檔沒有衝突。風場與亂流需要 D-09 的資料，拆到 D-18 |
| D-17 | C137（放行） | 監督第四輪建議放行；D-05、D-11 已通過。ekf.rs 也在 D-10，D-10 先合併 |
| D-18 | C105 第 2 部分（待 D-09、D-16 合併） | 風場與亂流，依賴 D-09 入庫的探空統計 |
| D-19 | C129 第 3 部分 | 外部稽核列出的 4 個只驗靜態 DOM 的 E2E（C45 屬 Raptor 區，不含）。只改測試檔 |
| D-20 | C126 第 1 部分 | 只做地形與地球外觀的資料管線（下載腳本、高度基準換算、對齊門檻），不做渲染；渲染要等 C72 |
| D-21 | C100（資料查證） | Gemini G-07 從 12/8 尚未交件；Duet 只交查證紀錄，不改 entry.yaml 與程式（整合屬 C76，由製作端做），兩份交叉核對 |
| D-22 | C79、C140（資料查證） | 同上，Gemini G-10 尚未交件；只交查證紀錄，不改 sensors.yaml（避開 D-05） |
| D-23 | C79 整合（待 D-05、D-22 合併） | 把查證結果寫進 sensors.yaml，C53、C54 重新通過 |
| D-24 | C113 收尾，錯誤型別統一（待 D-10、D-11 合併） | 監督 D-08 審查的次要事項：env、tower、thermo 不應依賴 `gnc::check` |
| D-25 | C132 第 1 部分（待 D-11、D-13 合併） | TPS 傳導獨立模組；接線與打勾要等 C108、C76 |
| D-26 | C128（待 D-15 合併） | 依賴 C92（D-15）與 C104（D-01），改 contact.rs |
| D-27 | C106（待 D-15 合併） | 依賴 C92（D-15），改 rigid_body.rs |
| D-28 | C108 第 2 部分 | 監督 D-13 審查 1 裁定輻射加熱移到第 2 部分；Duet 轉錄 TM-102652 並寫模組，Gemini G-15 獨立轉錄並設法取得 Tauber & Sutton 1991 原文 |
| D-29 | C101 補充 | 監督 D-12 審查 1 建議：ARES_A106_UQ2010 的不確定度圖有絕對刻度，數位化作為上升段係數不確定度的類比 |

製作端現在要把 C80、C100、C105、C126、C137、C140 在 CHECKPOINTS.md 改成「進行中」（C79、C101、C108、C113、C129 已是）。之後轉「已派發」時，再改 C92（D-15）、C128（D-26）、C106（D-27）、C132（D-25）。

## 第六批的挑選理由（2026-12-12 下午，規格 rev 374；Nicholas：「這一批工作已完成請審核」）

第五批交回 9 個 PR（#16、#19 到 #26），已登記待監督審查。D-05、D-09、D-11、D-12 已合併，但排隊件的前置還有一件未合併，所以這次沒有排隊件轉「已派發」。第六批新增 D-30 到 D-37 共 8 件，其中 5 件現在就能開工（D-30、D-31、D-32、D-36、D-37），3 件排隊。仍不碰製作端的 C99（含裁定 26）、C107、C63、C39、C76 的程式，也不碰未關閉的 Duet 派工檔案。

| 派工編號 | CH | 理由 |
| --- | --- | --- |
| D-30 | C129 第 4 部分 | C129 剩下的單行公式自驗：C76 的測試（例如後掠圓柱加熱只和手寫公式比對）。只改測試與參考資料，不改 C76 的程式 |
| D-31 | C113 第 4 部分 | 熱模組剩下的 `thermo/stagnation.rs` 加 `try_*`；aero（C107）與 raptor（C99）仍屬製作端 |
| D-32 | C73 資料清單一致 | 監督 D-12 審查 1：網頁的 DATA_DOCS 漏了 aero_analogs；補齊並加測試防止再漏 |
| D-33 | C55（待 D-17、D-23 合併） | 依賴 C137（D-17）；感測器檢視介面要等感測器規格整合 |
| D-34 | C110（待 D-27 合併） | 依賴 C106（D-27） |
| D-35 | C112（待 D-01、D-16、D-18 合併） | 依賴 C104、C105（D-01、D-16、D-18），C88、C89、C91 已完成。這是第一段整合，製作端若要自己做可以收回 |
| D-36 | C127 第 1 部分 | 只做代表物理量的特效計算（噴流馬赫盤位置與膨脹），附公式來源；渲染要等 C126 |
| D-37 | C126 第 2 部分 | 只做太陽位置與大氣散射係數的計算模組，用公開的測試值驗證；渲染要等 C72 |
| D-38 | C129 第 5 部分 | 監督 D-19 審查 1：C45 的 E2E 也只驗靜態 DOM，另派；只改那一個測試檔 |
| D-39 | C105 第 3 部分（待 D-10、D-16 合併） | 監督 D-16 審查 1：entry.rs 仍寫死 NRLMSISE 輸入，改讀 SpaceWeather；gnc 檔案在 D-10 |

製作端現在要把 C127 改成「進行中」（D-36）。其他新開工的 CH 都已經是「進行中」或已完成：C113、C126、C129 是進行中，C73 已完成（D-32 的新測試放在 `tests/lint/`，C56 不會擋）。排隊件轉「已派發」時，再改 C55（D-33）、C110（D-34）、C112（D-35）。

## 第七批的挑選理由（2026-12-12 深夜；Nicholas：「增加 duet 的工作量到一週的量（參考前兩天的量），並且都是可以不給檢核就可以先跑的」）

前兩天 Duet 交了約 25 個 PR。第七批新增 D-40 到 D-80 共 41 件，全部「已派發」，**彼此獨立，也不依賴任何未合併的 PR**，Duet 可以照編號順序一路做下去，不必等審查。加上已派發未交的 11 件（D-14、D-17、D-18、D-23、D-24、D-25、D-30、D-36 到 D-39），共 52 件，約是前兩天速度的四到五天量。剩下的 CH 不是依賴製作端的 C99、C107、C63，就是依賴這些 PR 合併；合併後會再放行 D-15、D-26、D-27、D-33 到 D-35。

做法：
- 每件一個 `duet/D-xx` 分支與 PR，從最新 main 開，只改該列的檔案。審查與合併照常進行，但 Duet 不必停下來等。
- `core/Cargo.toml`、`core/src/lib.rs`、各模組 `mod.rs`、`data/code_constants.yaml` 只能**追加**；多個 PR 在這些檔尾衝突時，rebase 保留全部的行。
- 第七批大多是資料查證與獨立模組，不改既有的 `data/*.yaml` 與既有程式（例外寫在各列）。

**資料查證類通用規則（第七批 R-資料）**：只新增該列的 `data/reference/<目錄>/` 與 `tests/lint/<名稱>.test.ts`，不改 `data/*.yaml`（整合由製作端或之後的派工做）。每筆附網址、標題、頁碼或段落、讀取日期。非官方來源可以用，但依 12/3 例外醒目標【非正規】。讀不到原文的標 `primary_cited_not_yet_read`，不填數字。找不到的標 unverified，並附 search_log。數位化做法同 D-12。稽核測試檢查每筆欄位完整、每個數字都有來源，並附反例。

**程式模組類通用規則（第七批 R-模組）**：新目錄的模組，非法輸入回傳 crate 的 `InputError`（D-24 合併後路徑改成 `crate::check`）。必須和公開數據或解析解比對，容差取自來源或由數值誤差推導並寫明。常數只追加到 `data/code_constants.yaml`。不接進 `Sim::step`，接線由製作端或之後的整合派工做。

新測試放在 `tests/checkpoints/` 的派工，製作端要先把 CH 改成「進行中」：**C115（D-50）、C116（D-57）、C133（D-52）**。C76、C104、C105、C113、C127 已是進行中。C20 是改既有檔，D-59 到 D-61、D-65 到 D-69 與所有 `tests/lint/` 的測試不受 C56 限制。

| 派工編號 | CH | 類別 |
| --- | --- | --- |
| D-40 | C97 補充（質量與尺寸查證） | 資料查證 |
| D-41 | C77 資料（塔臂參數的非影片來源） | 資料查證 |
| D-42 | C101 補充（未讀原文重試） | 資料查證 |
| D-43 | C119 資料（飛行事件時間軸） | 資料查證 |
| D-44 | C117、C139 資料（實際故障目錄） | 資料查證 |
| D-45 | C110 資料（晃動頻率與阻尼數據） | 資料查證 |
| D-46 | C108 驗證資料（FIRE II 與 Apollo 4 輻射熱流） | 資料查證 |
| D-47 | C132 驗證資料（TPS 溫度歷程） | 資料查證 |
| D-48 | C126 資料（Starbase 外海海況） | 資料查證 |
| D-49 | C127 第 2 部分（發射噪音） | 獨立模組 |
| D-50 | C115 第 0 部分（軌道根數工具） | 獨立模組 |
| D-51 | C76 驗證參考（Allen–Eggers 解析解） | 獨立模組 |
| D-52 | C133 第 0 部分（噴嘴流分離準則） | 獨立模組 |
| D-53 | C131 資料（羽流衝擊、稀薄流力矩、地面效應） | 資料查證 |
| D-54 | C109 資料（NPSH 與啟停暫態類比） | 資料查證 |
| D-55 | C134 資料（貯箱自增壓與管路） | 資料查證 |
| D-56 | C111 資料（格柵翼與襟翼氣動類比） | 資料查證 |
| D-57 | C116 第 0 部分（統計工具） | 獨立模組 |
| D-58 | C116 資料（散布參數來源） | 資料查證 |
| D-59 | C73 單位稽核 | 測試或報告 |
| D-60 | C62 第 1 部分（來源存檔） | 測試或報告 |
| D-61 | C73 來源欄位完整性報告 | 測試或報告 |
| D-62 | C64 資料（V3 外型尺寸） | 資料查證 |
| D-63 | C122 資料（Raptor 3、RVac 3 外觀尺寸） | 資料查證 |
| D-64 | C126 資料（飛行日雲圖產品） | 資料查證 |
| D-65 | C113 第 5 部分（math 單元測試） | 測試或報告 |
| D-66 | C113 第 6 部分（env 單元測試） | 測試或報告 |
| D-67 | C113 第 7 部分（thermo 單元測試） | 測試或報告 |
| D-68 | C113 第 8 部分（fluid 單元測試） | 測試或報告 |
| D-69 | C113 第 9 部分（tower 與 vehicle 單元測試） | 測試或報告 |
| D-70 | C20 補充（D-02 審查留下的兩項） | 測試或報告 |
| D-71 | C108 補充（Goulard 式一手確認） | 資料查證 |
| D-72 | C105 報告（IGRA 與 US1976 比較） | 測試或報告 |
| D-73 | C137 資料（再入通訊與電漿黑障） | 資料查證 |
| D-74 | C104 第 3 部分（時間尺度） | 獨立模組 |
| D-75 | C106 資料（彎曲模態與 POGO 類比） | 資料查證 |
| D-76 | C111、C133 資料（致動器） | 資料查證 |
| D-77 | C44 第 1 部分（第三方資料授權清單） | 資料查證 |
| D-78 | C123、C124 資料（塔、發射台、快速斷接臂與捕捉臂外觀尺寸） | 資料查證 |
| D-79 | C120、C121 資料（V3 外觀細節清單） | 資料查證 |
| D-80 | C125 資料（Raptor 3 內部剖面參考） | 資料查證 |

## 第八批的挑選理由（2026-12-18，監督第 6 輪審查 94a7003；Nicholas：「監督端去審核目前的 PR，審核完之後再將所有可以派出去的分工都派出去」）

依 docs/reviews/review-2026-12-17-round6.md「可派出的後續工作」第 1–17 項，派出 D-81 到 D-93 共 13 件，另外派 Gemini G-16 一件。第 5 項（RVac 3 出口直徑以 MA 旗標調和）與第 9 項（C74 offline 的 NRL 鏡像與 17 個 Fortran 案例）屬製作端；第 6 項（C126 文字）由規格端改；D-70 已退回，Duet 依審查檔修改。

**疊在前置 PR 上（第八批規則）**：多數後續工作要改的檔案，還在等 Nicholas 同意合併的 PR 裡。為了不讓 Duet 停下來等，這些派工一律直接開工：從列出的前置 PR 分支開新分支 `duet/D-xx`。PR 仍以 main 為目標，說明裡寫明依賴哪些 PR。前置合併後再 rebase 到 main。前置有兩個以上時，從其中一個開分支，另一個的改動等它合併後再 rebase 進來。

| 派工編號 | 來源（第 6 輪摘要第幾項） | 前置 |
| --- | --- | --- |
| D-81 | 1 | D-30、D-31 |
| D-82 | 2 | D-18、D-30 |
| D-83 | 3 | D-17、D-23、D-84 |
| D-84 | 4、11 | D-23、D-59、D-61 |
| D-85 | 7 | D-18 |
| D-86 | 8 | 無（ERA5 部分等製作端下載） |
| D-87 | 10 | D-32、D-65 |
| D-88 | 12 | D-79 |
| D-89 | 13 (a) | 無 |
| D-90 | 14 | G-08 |
| D-91 | 15 | D-52 |
| D-92 | 16 | 無 |
| D-93 | 17 | G-07 |
| D-94 | test-review-2026-12-18-a（C93） | 無 |
| D-95 | test-review-2026-12-18-a（C101） | 無 |
| D-96 | test-review-2026-12-18-a（C137） | D-83 |
| D-97 | 第 7 輪第 3 項 | D-93 |
| D-98 | 第 7 輪第 8 項 | D-95、G-17 |
| D-99 | 第 7 輪第 9 項 | D-87 |
| D-100 | 第 7 輪第 11 項 | D-90 |
| D-101 | test-review-2026-12-18-b 1(a) | 無 |
| D-102 | test-review-2026-12-18-b 總檢查 | D-82、D-101 |

需要製作端設為「進行中」的 CH：本批用到的 C76、C105、C108、C127、C133、C140 都已經是「進行中」。D-87 改的是 C73 的既有測試，D-84 改的是 C62 的既有測試。

## 第九批的挑選理由（2026-12-19，監督第 8 輪審查 docs/reviews/review-2026-12-19-round8.md；Nicholas：「監督端去審核目前的 PR，審核完之後再將所有可以派出去的分工都派出去」）

依第 8 輪「待派發的後續工作」派出 D-103 到 D-106 共 4 件；另依 test-review-2026-12-19-c 派 D-107（C44 第 2 部分，優先序最低，放在本批最後做）。第 4 項（ERA5 10 m 風）與第 7 項（由 Flight 15 畫面量 Pad 2 臂投影下界）屬製作端；第 10、11 項（C101、C129 重判）等合併後由監督端做。新的授權登記通則（見「權限」一節）從本批起適用於每一筆派工。

請 Duet 先處理既有 PR：
- **轉為正式 PR**：D-81、D-82、D-84、D-85、D-86、D-87、D-89、D-93、D-94、D-95。D-84 另須 rebase 到 main（C62 已設為進行中，1128700）。
- **D-81 小修**：`try_` 版加上後掠角絕對值不超過 π/2 的定義域檢查（範圍外回傳錯誤），並在 `data/code_constants.yaml` 依 §16.1 規則 9 登記 MA 編號（取下一個未用的號碼）。
- **D-85 用詞**：k 旗標寫成「主值 k = 2.8；Table 2-63 的 2.7 為推定製表誤代」，用「推定」，不寫成已核對（監督尚未逐字核對 CR-1998-208859 §6.2）。
- **退回的 D-83、D-101**：依各自最新的審查檔修改（D-83：SEB 是準靜態誤差，白噪改用 2003 版規格書的 15 mV p-p；D-101：渦輪功率獨立重算，壞實作要是仍會收斂的錯誤渦輪式，c* 取 CEA 表）。

| 派工編號 | 來源（第 8 輪後續第幾項） | 前置 |
| --- | --- | --- |
| D-103 | 1 | 無（D-52、D-91 已合併） |
| D-104 | 2 | D-97（D-93） |
| D-105 | 3 | D-86 |
| D-106 | 5 | D-86 |
| D-107 | test-review-2026-12-19-c 第 3 節（C44 第 2 部分，最後做） | 無 |

## 第十批的挑選理由（2026-12-22，監督第 9 輪審查 docs/reviews/review-2026-12-22-round9.md 第 7 節）

派出 D-108 到 D-110 共 3 件，全部排在「主線優先」一節的工作之後，不佔新的 CH 編號。同一節的第 4 項（AETB-8 與 TUFI 導熱係數出處）派 Gemini G-32；第 5 項（逐格量 Flight 13、15 直播的 MECO、熱分離、SECO）屬製作端，需要下載影片。

| 派工編號 | 來源（第 9 輪第 7 節第幾項） | 前置 |
| --- | --- | --- |
| D-108 | 1 | D-39 |
| D-109 | 2 | D-49 |
| D-110 | 3 | 無 |

12/22 追加 D-111：D-104 與 D-110 的後續，併成一件，見 docs/reviews/test-review-2026-12-22-b.md 第 9、13 節。

## 待 D-06 合併後派發

| 派工編號 | CH | 理由 |
| --- | --- | --- |
| D-10 | C113 第 1 部分收尾 | 監督 D-06 審查：同意 `try_*` 並存設計，但 C113 不能憑並存打勾；要把呼叫端改用 `try_*`，原函式改 `pub(crate)` 或刪除。PR #12 已於 63a0591 合併，12/11 轉「已派發」 |

## 派工表

| 派工編號 | CH | 派工內容 | 可修改的檔案 | 通過條件 | 狀態 | Duet 回報 | 監督意見 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| D-01 | C104 第 1 部分 | 新增地球模型模組：WGS84 定義常數（a、1/f、GM、ω）與導出量；大地座標 ↔ ECEF；ECI ↔ ECEF（IERS 2010 慣例：至少地球自轉角 ERA，歲差章動與極移可依 IAU 2006/2000A 或明列省略的誤差上限）；J2–J4 帶諧項重力加速度；日月位置（公開解析星曆，例如 Meeus 或 Montenbruck & Gill，附頁碼）與三體攝動；太陽輻射壓（球形，砲彈模型）。每個常數與係數附來源（NGA、IERS Conventions 2010 TN36、EGM2008 官方係數檔），寫進 `data/earth.yaml` 並通過 C73 稽核。不改任何既有呼叫端 | `core/src/env/earth.rs`（新增）、`core/src/env/mod.rs`（只加一行 `pub mod earth;`）、`data/earth.yaml`（新增）、`tests/checkpoints/C104_*.rs`（新增）、`core/Cargo.toml`（檔尾新增 `[[test]]`）；**12/11 擴充（回覆 PR #9 問題 1、2、5）**：`data/code_constants.yaml`（只新增 `core/src/env/earth.rs` 的條目）、`tests/support/data_audit.ts`（只在 `DATA_FILES` 加 `earth`）、`data/reference/horizons/`（新增，放 Horizons 參考值與查詢參數） | 與公開值比對，容差事先寫在測試裡：WGS84 導出量（b、e²）與 NGA TR8350.2 表值一致到 1e−9 相對；大地↔ECEF 往返 ≤ 1 mm；ERA 與 IERS 公式在指定 UT1 的值一致；J2–J4 重力與 EGM2008 截斷到 4 階的獨立計算一致；日月方向與公開星曆（JPL Horizons 的參考值存成檔案並附查詢參數）差 ≤ 0.1°；CI 全綠 | 通過 | [草稿 PR #9](https://github.com/shiropai/starship-sim/pull/9)：提出 5 個範圍與來源問題。規格端 12/11 回覆：問題 1、2、5 已擴充清單；問題 3 由製作端把 C104 改「進行中」；問題 4（NGA、IERS、EGM2008、星曆書讀不到）：WGS84 的 a、GM、ω 與 J2 沿用 repo 內已有來源的值（`core/src/env/constants.rs` 與其登記），其餘新值先標 `primary_cited_not_yet_read` 並附完整引用與「待核對原文」，監督核對前程式不得使用；原文摘錄改派 Gemini G-14，最終做法由監督端裁定 | 審查 5：審查 4 的三項已補好（a6bebc5），物理式與容差沒有改；Nicholas 12/22 同意合併，等 CI 全綠。見 docs/duet-review/D-01-review-5.md |
| D-02 | C129（Rust 部分） | 把下列測試改成「能因壞物理失敗」：單行公式自驗（C16、C17、C24、C57、C81）改與獨立參考值比對（解析解、公開表值或獨立實作，附來源）；循環驗證（C20）改用 NASA SP-106 等公開數據；C17 的零斷言補斷言。每個改過的測試要附一個「故意弄壞」的對照（在測試內用一個錯誤公式算一次，斷言它會被判失敗），做法同 C95_tests_catch_bad_implementations | `tests/checkpoints/C16_*.rs`、`C17_*.rs`、`C20_*.rs`、`C24_*.rs`、`C57_*.rs`、`C81_*.rs`；新增 `tests/checkpoints/C129_*.rs`；`core/Cargo.toml`（檔尾新增 `[[test]]`） | 每個列出的測試都有獨立參考值與一個被擋下的壞實作；不得放寬任何既有門檻；CI 全綠 | 已整合 | [PR #8](https://github.com/shiropai/starship-sim/pull/8)：C16、C17、C20、C24、C57、C81 各加獨立參考值與被擋下的壞實作，C17 補斷言，既有門檻未改；本機 cargo 與 vitest 全過。待監督判斷：C17 的 ±10% 取自 TR R-376 擬合誤差（看過舊輸出後選定）；C20 的 SP-106 實驗點【找不到】。建議：K 值 0.1112 與 0.1113 待核對原文 | 通過（f0652c4，CI 四項全綠）：六個測試各有獨立參考值與被擋下的壞實作；C17 ±10% 接受（已標推導）；C20 實驗點、K 值、r_n≠1 m 案例交製作端後續。見 docs/duet-review/D-02-review-1.md |
| D-03 | C93 | Web Worker 清理：`owedMs` 累積與上限、`setTimeScale` 邊界（0、負值、NaN）、Worker 錯誤傳回主執行緒、快照序號環繞（2^32 或 Number.MAX_SAFE_INTEGER）；熱路徑每步配置記憶體改成重用緩衝；感測器取樣時間漂移（以整數步數排程，不累加浮點時間） | `web/src/sim/sim.worker.ts`、`web/src/sim/protocol.ts`、`core/src/sensors.rs`（只改取樣排程）、新增 `tests/checkpoints/C93_*.test.ts` 與 `tests/checkpoints/C93_*.rs`、`core/Cargo.toml`（檔尾新增 `[[test]]`）；**12/11 擴充（回覆 PR #7 問題 1、3）**：`web/src/sim/channel.ts`、`web/src/sim/client.ts`、`core/src/thermo/conduction.rs`（只改 `Wall::step` 的每步配置）；`core/src/sensors.rs` 另可改 `Sensor::measure` 的負延遲檢查。`core/src/aero/table.rs` 不給（製作端正在做 C107），該項移到 C107 | 每一項各有一個在舊程式上失敗、修好後通過的測試；感測器 10⁶ 步後取樣時間誤差為 0（整數排程）；既有 C02、C53、C54 測試不變且通過；CI 全綠 | 已整合 | [PR #7](https://github.com/shiropai/starship-sim/pull/7)（已轉正式）：依審查 D-03-review-1 的 S-1～S-4 完成；protocol.ts 時間倍率上限 100 與欠款上限、sim.worker.ts tick 例外回傳、channel.ts 序號無號運算（2^32 環繞連續）、client.ts 錯誤傳遞、conduction.rs 去除每步配置、感測器整數排程與負延遲檢查；table.rs 依裁定留給 C107 | 通過（b21eb99，CI 全綠）：S-1～S-4、channel 環繞、client 錯誤傳遞、Wall::step 零配置且逐位元相同；次要：延遲檢查移到 Sensor::new。見 docs/duet-review/D-03-review-2.md |
| D-04 | C129 第 2 部分 | 其餘無效測試：C61（敏感度斷言必然成立）改成能因壞實作失敗的斷言（獨立算出的參考值，附來源）；C28 的「只看快照」補上數值斷言（只報告的量不得當門檻，斷言計算的內部一致性，例如殘差與守恆）；C02 與 C48 的 E2E 門檻依外部稽核 §4.2 收緊（新門檻寫明依據）。每項附一個被擋下的壞實作對照 | `tests/checkpoints/C61_*.rs`、`tests/checkpoints/C61_*.test.ts`、`tests/checkpoints/C28_ascent_calibration.rs`（只改斷言）、`tests/checkpoints/C02_snapshot_channel.e2e.ts`、`tests/checkpoints/C48_performance.e2e.ts`；新增 `tests/checkpoints/C129_*.rs` 或 `C129_*.test.ts`；`core/Cargo.toml`（檔尾新增 `[[test]]`） | 每個列出的測試都能因壞實作失敗；沒有放寬任何既有門檻；只報告的量不變成門檻；CI 全綠 | 已整合 | [PR #10](https://github.com/shiropai/starship-sim/pull/10)：C61、C28、C02、C48 各與不來自被測程式的參考值比對並附被擋下的壞實作；**回應審查 1 R1（1c6f70e）**：C48 壞實作改固定值（動力 2×POWERED_US = 80 µs、滑行 COAST_FACTOR/2 = 625×），門檻 40 µs、1250× 未改；已合併最新 main；CI 四項全綠 | 通過（1c6f70e，CI 全綠）：R1 已改固定值。見 docs/duet-review/D-04-review-2.md |
| D-05 | C102 | 太空級 GNSS 收尾：寫稽核測試，證明 `data/sensors.yaml` 每筆 GNSS／導航感測器的 GNSS 參數（更新率、位置與速度精度、冷啟動、可用速度與高度）都出自同一份文件（G-06 的 L3Harris TruTrak-M HDA 規格書），且標 analog 與相似性理由；OEM729 不再被任何感測器引用；σ 敏感度（G-06 整合時留下）：導航誤差 σ 取規格書上下限時，C79 動壓預算與 EKF NEES 的變化，只報告；**監督 12/11 補充**：報告與 C30 的模型限制要寫明，若規格書的 20 m 是 1σ，EKF 目前的設定就過度自信 | 新增 `tests/checkpoints/C102_*.rs` 或 `C102_*.test.ts`、`data/reports/c102_gnss_sensitivity.json`、`tools/c102_gnss_sensitivity.*`；`core/Cargo.toml`（檔尾新增 `[[test]]`）；`data/sensors.yaml` 只限 GNSS 感測器的 `source`／`basis` 文字修正 | 把任一參數改成另一份文件或刪掉 analog 標註時稽核測試會失敗；OEM729 引用為 0；敏感度報告由工具重新產生且 CI 檢查一致；CI 全綠 | 已整合 | [PR #11](https://github.com/shiropai/starship-sim/pull/11)（09da097，已轉正式）：D-07 合併後 C86 不再擋下；GNSS 單一文件稽核（L3Harris TruTrak-M HDA L31349，OEM729 引用 0 次，10 個反例）與 σ 三種讀法（a/2、a/√3、a）的只報告敏感度；sensors.yaml 未修改（4 筆導航感測器已符合）；已合併最新 main；CI 四項全綠 | 通過（09da097，CI 全綠）。見 docs/duet-review/D-05-review-3.md |
| D-06 | C113 第 1 部分 | 邊界測試（不新增依賴，用表格驅動的 NaN、±Inf、0、極大值、負質量與負時間步）：`core/src/gnc/` 的公開 API（ascent、ekf、entry、entry3d）、`core/src/physics/rigid_body.rs`、`core/src/fluid/` 的公開函式。遇到非法輸入會 panic、回傳 NaN 或默默接受的，改成回傳錯誤；不改合法輸入下的數值結果 | 上述目錄與檔案；新增 `tests/checkpoints/C113_*.rs`；`core/Cargo.toml`（檔尾新增 `[[test]]`）；`data/code_constants.yaml`（只新增本次引入的常數） | 每個公開 API 對每類非法輸入都有測試並回傳錯誤；既有 C20、C21、C22、C30、C49、C50、C88 測試數值不變且通過；CI 全綠 | 已整合 | [PR #12](https://github.com/shiropai/starship-sim/pull/12)：gnc（ascent、ekf、entry、entry3d）、rigid_body、fluid（pipe、settling、slosh）的公開函式加 `try_*` 版本回傳 `Result<_, InputError>`，原函式保留（範圍外呼叫者多，比照 tank.rs 的 try_step_open）；合法輸入逐位元不變。待監督裁定：並存 `try_*` 的設計，以及原函式的兩個行為例外 | 通過（6b11156，CI 全綠）：同意 try_* 設計；C113 不可憑此打勾，需後續派工切換呼叫端並收起原函式。見 docs/duet-review/D-06-review-1.md |
| D-07 | C56 測試基礎設施（解開 D-05） | `tests/checkpoints/C86_flagged_values.test.ts` 第 77 行與 `tests/checkpoints/C73_first_principle.test.ts` 第 59 行用 `f.slice(0, 3)` 取 checkpoint 編號，三位數編號（C102、C104、C113、C129 等）會被截成兩位數。改成解析完整編號（例如 `f.match(/^C\d+/)?.[0]`），並全 repo 搜尋同類寫法（tests、tools、web/src）一併列出；在這兩個測試內各加一個反例：`C102_x.rs` 必須對到 C102 而不是 C10 | `tests/checkpoints/C86_flagged_values.test.ts`、`tests/checkpoints/C73_first_principle.test.ts`；搜尋到的其他同類寫法只列在 PR 說明，不改 | 兩個測試對三位數編號判定正確並有反例；既有判定結果對兩位數編號不變；CI 全綠 | 已整合 | [PR #13](https://github.com/shiropai/starship-sim/pull/13)（24147c6）：C86、C73 改用 `checkpointId(f) = f.match(/^C\d+/)` 取完整編號；另修同一錯誤的列比對（讀 CHECKPOINTS.md 時只比對兩位數編號，改成任意位數）（否則 C1xx 狀態查不到、pending 常數檢查對 C1xx 永遠放行）；判定邏輯未改；反例：改回 slice(0,3) 或 C\d\d 時新測試失敗；把 D-05 的 C102 測試暫放進分支時 C86、C73 通過；CI 四項全綠 | 通過（24147c6，CI 全綠）。見 docs/duet-review/D-07-review-1.md |
| D-08 | C113 第 2 部分 | 邊界測試（同 D-06 做法，不新增依賴，表格驅動 NaN、±Inf、0、極大值、負值）：`core/src/env/us1976.rs`、`core/src/env/nrlmsise00/`、`core/src/env/dispersion.rs` 的公開函式（高度、緯度、日期、F10.7、Ap 超出模型定義域時回傳錯誤，定義域依各模型原始文件，附頁碼）、`core/src/tower/` 的公開 API。沿用 D-06 的 `try_*` 並存做法，等監督對 D-06 的裁定；裁定若不同，照裁定改 | 上述檔案；新增 `tests/checkpoints/C113_*.rs`（檔名與 D-06 不同）；`core/Cargo.toml`（檔尾新增 `[[test]]`）；`data/code_constants.yaml`（只新增本次引入的常數） | 每個公開 API 對每類非法輸入都有測試並回傳錯誤；定義域邊界附來源；C09、C10、C59、C76、C32、C90 既有測試數值不變且通過；CI 全綠 | 已整合 | [PR #15](https://github.com/shiropai/starship-sim/pull/15)（696b01e）：us1976、nrlmsise00、dispersion、tower::supervisor 加 `try_*`（沿用 `gnc::check::InputError`），定義域附來源頁碼（US1976 −5～86 km、TM-2008-215633 表範圍、GTD7 年中日 1～366）；故障起始 +∞ 合法（C32、C90 用來表示無故障）；原函式兩處改動：`sigma_rel` NaN 回傳 None、`closing_time` 迴圈抽成私有函式（panic 訊息不變）；CI 四項全綠 | 通過（696b01e，CI 全綠）；次要：env/tower 依賴 gnc::check，統一錯誤型別時處理。見 docs/duet-review/D-08-review-1.md |
| D-09 | C98 | Starbase 大氣與風資料入庫：NOAA IGRA v2 測站 USM00072250（Brownsville）探空、MERRA-2 或 ERA5 的發射場格點、HWM14、MIL-HDBK-1797 的亂流頻譜參數。原始大檔不進 git，用以網址、版本、SHA-256 釘住的下載工具（同 Blender 做法）；入庫的是精簡後的統計（各高度風速與方向分布、溫度與密度散布）與重算腳本。每個資料集附版本、下載日期、授權與引用格式。**監督審查 1 裁定（12/11）**：門檻不改。先 (c) 查明原因：下載 IGRA derived-por 的本站資料（約 170 MB，不進 git，釘 SHA-256），檢查品管旗標與 derived 產品能否完全重現 NCEI 月平均；查不出才 (b)：測試 2 改只報告，標「未解釋的系統差」並寫出差值。HWM14 先查 PyPI 上官方或論文作者發布的套件（確認作者與授權）；MIL-HDBK-1797 查不到就維持【找不到】；**再分析資料決定（12/11，Nicholas 授權協調端決定）**：用 ERA5（Copernicus CDS，0.25°、逐時），不用 MERRA-2。Duet 不持有帳號或金鑰，所以 ERA5 不在本派工下載：由製作端在 Nicholas 的 Mac 上用他的 CDS 金鑰執行下載（金鑰絕不進 git）。Duet 可以寫 `tools/c98_era5.*` 下載與精簡腳本（請求參數、格點、時段、輸出 SHA-256 寫進腳本，金鑰從 `~/.cdsapirc` 讀，不得寫進任何檔案），本派工的測試不依賴 ERA5 資料 | 新增 `data/atmosphere/starbase/`、`tools/c98_*`、`tests/checkpoints/C98_*.test.ts` 或 `C98_*.rs`、`data/reports/c98_*.json`；`core/Cargo.toml`（檔尾新增 `[[test]]`）；`tests/support/data_audit.ts`（只在 `DATA_FILES` 加入新資料檔） | 散布統計可由工具從原始資料重算並和入庫值一致；每個資料集有版本、下載日期與授權；C73 稽核通過；CI 全綠。製作端需先把 C98 改「進行中」 | 已整合 | [PR #14](https://github.com/shiropai/starship-sim/pull/14)（b6338eb，已轉正式）：IGRA v2.2 USM00072250 2006–2025 年 14 774 次探空統計入庫；**依監督審查 1**：(c) 下載 derived-por（SHA-256 釘住）並逐一試品管旗標與跨月邊界，找不到能完全重現 NCEI 月平均的規則，改採 (b)：門檻不變、改只報告並標「未解釋的系統差」，差值寫進 data/reports/c98_ncei_comparison.json；`tools/c98_era5.*` 未寫（CDS 官方文件從 Duet 環境連不到，請求欄位無法對照），建議移給製作端；CI 四項全綠 | 通過，帶「未解釋的系統差」（b6338eb，CI 全綠）：(c) 查無可重現規則，(b) 只報告且測試鎖住數字與旗標。見 docs/duet-review/D-09-review-2.md |
| D-10 | C113 第 1 部分收尾 | **D-06（PR #12）合併後才開始。** 把 D-06 新增的 `try_*` 變成唯一的公開入口：`core/src/bench.rs`、`core/src/physics/contact.rs`、`core/src/physics/rk4.rs` 與所有測試裡對 gnc（ascent、ekf、entry、entry3d）、rigid_body、fluid（pipe、settling、slosh）原函式的呼叫改用 `try_*` 並處理錯誤；原函式改 `pub(crate)` 或刪除。合法輸入結果逐位元不變。**監督審查 1 補充（12/11）**：rk4.rs、contact.rs、bench.rs 的內部呼叫本派工不改（移到 D-15）；另在 crate 內補 C88 Cholesky 防護的覆蓋：用原本的 `update_position` 直接餵 σ_r = 0 與 P 為 NaN 兩個案例，斷言防護回傳 false 且狀態不變 | `core/src/bench.rs`、`core/src/physics/contact.rs`、`core/src/physics/rk4.rs`、`core/src/gnc/`、`core/src/physics/rigid_body.rs`、`core/src/fluid/`、`core/src/lib.rs`（只改 wasm 匯出處的呼叫）、`tests/checkpoints/` 中呼叫這些函式的測試檔（只改呼叫方式，不改斷言與門檻）；（12/11 規格端擴充，回覆 PR #16 問題 1、3）`core/src/physics/mod.rs`（只把第 8 行重新匯出的 `derivative` 換成 `try_derivative`）；新增 `core/src/gnc/c113_unchecked.rs`（只放 `#[cfg(test)]` 測試，D-06 的第 2、4 項原封搬入） | crate 外不能再呼叫未檢查的原函式（編譯期保證）；所有既有測試數值不變且通過；CI 全綠；physics/mod.rs 第 8 行改好、Cholesky 兩案例補上後轉正式 PR | 已整合 | [PR #16](https://github.com/shiropai/starship-sim/pull/16)（ebed457，已轉正式）：依審查 1 改 physics/mod.rs 第 8 行（`derivative` 也改 pub(crate)，共 45 個原函式收起），補 C88 Cholesky 兩個案例的 crate 內測試；問題 2 依裁定移到 D-15；22 個測試檔改呼叫 `try_*`，斷言字面不變；CI 四項全綠 | 審查 2 通過（ebed457，CI 綠）：Cholesky 防護反例測試與 pub(crate) 均已做；C113 仍待 D-15。見 docs/duet-review/D-10-review-2.md；合併等 Nicholas 同意 |
| D-11 | C113 第 3 部分 | 邊界測試（同 D-06 做法：不新增依賴，表格驅動 NaN、±Inf、0、極大值、負值與負時間步）：`core/src/thermo/conduction.rs`、`core/src/thermo/tank.rs`、`core/src/sensors.rs`、`core/src/vehicle/`、`core/src/math.rs` 的公開函式。非法輸入回傳錯誤（新增 `try_*`，錯誤型別與命名沿用 D-06），合法輸入結果逐位元不變。列出檔案內的呼叫端一併改用 `try_*`；`core/src/lib.rs` 的 wasm 匯出只能在 D-10 合併並 rebase 後才改，否則在 PR 說明列出、留給收尾。不碰 `thermo/stagnation.rs`（C76、C108）、aero（C107）、raptor（C99）、env 與 tower（D-01、D-08）、gnc、physics、fluid（D-10） | `core/src/thermo/conduction.rs`、`core/src/thermo/tank.rs`、`core/src/sensors.rs`、`core/src/vehicle/`、`core/src/math.rs`；新增 `core/src/thermo/check.rs`（若需要；`core/src/thermo/mod.rs` 只加一行 `mod` 宣告）；新增 `tests/checkpoints/C113_*.rs`（檔名與 D-06、D-08 不同）；`core/Cargo.toml`（檔尾新增 `[[test]]`）；`data/code_constants.yaml`（只新增本次引入的常數）；D-10 合併後另可改 `core/src/lib.rs`（只改這些模組的 wasm 匯出呼叫） | 列出模組的每個公開函式都有非法輸入測試，且回傳錯誤（不 panic、不回傳 NaN）；既有測試數值不變且通過；CI 全綠 | 已整合 | [PR #18](https://github.com/shiropai/starship-sim/pull/18)（c03a28c）：conduction、tank、sensors、math、vehicle/staging 加 `try_*`（沿用 `gnc::InputError`；`TankError` 加 `Input` 變體；sensors 抽出共用的 `due_index`），合法輸入逐位元相同；新增 C113_thermo_sensor_vehicle_checks.rs（4 個表格驅動測試）；沒有新物理常數；CI 四項全綠 | 通過（c03a28c，CI 全綠）；次要：慣性張量的對稱、半正定與三角不等式，統一錯誤型別；C113 仍待 D-15。見 docs/duet-review/D-11-review-1.md |
| D-12 | C101 | 氣動類比資料入庫（只負責資料；係數表與模型屬 C107，由製作端做）：稀薄流用 Shuttle、X-38、Orion 的 DSMC 橋接論文；上升段用 Ares I、SLS 的公開風洞或 CFD 數據。每筆附來源（網址、頁碼、圖表編號）、相似性理由（外形、馬赫數、Kn、Re 範圍）與適用範圍，標 analog。先讀 main 上已整合的 Gemini G-05 資料（C107 第 1 部分的 Shuttle 橋接），重複的條目引用既有來源 id，不另抄一份。讀不到原文的來源標 `primary_cited_not_yet_read`，不得填數字 | 新增 `data/aero_analogs.yaml`、`data/reference/aero_analogs/`（數位化表格與擷取紀錄）、`tests/checkpoints/C101_*.test.ts`；`tests/support/data_audit.ts`（只在 `DATA_FILES` 加入新資料檔；其他派工也會加，衝突時 rebase 保留全部） | 稽核測試：每個來源附頁碼與相似性理由；每個數值有 kind 與來源 id；數位化的點附量測不確定度；不改 `core/src/aero/` 與 C107 使用的任何檔案；CI 全綠 | 已整合 | [PR #17](https://github.com/shiropai/starship-sim/pull/17)（5109d08）：新增 data/aero_analogs.yaml，13 個類比條目（稀薄流 Shuttle、Orion、X-38；上升段 Ares I-X、Ares I、SLS），每條附來源、圖號、頁碼、相似性理由；G-05 既有條目用 `existing` 指回不重抄；新數值只有 BLM1994 Fig. 11 的 10 點與 Ares I-X Fig. 15 的峰值馬赫數（附數位化紀錄與不確定度）；SLS 只入庫試驗範圍；不碰 core/src/aero 與 C107 檔案；CI 四項全綠 | 通過（5109d08，CI 全綠）；交 C107：Fig. 11 在 Kn=1e-4 與 C107 差 1.9%，先查端點值出處。見 docs/duet-review/D-12-review-1.md |
| D-13 | C108 第 1 部分 | 再入加熱關聯式的獨立模組（不接進再入模擬；接線屬 C76，由製作端做）：層流到紊流轉捩（Berry & Horvath 的 Reθ/Me 準則，以 Shuttle 飛試數據為依據）、激波層輻射加熱（Tauber–Sutton 關聯式與其地球大氣係數表）、催化壁修正（含原 C103 的資料；表面復合效率取公開 TPS 材料數據）。每個係數附出處頁碼，寫進 code_constants.yaml。測試與 NASA 公開飛試或電弧風洞數據比對（例如 Shuttle 的邊界層轉捩飛試、FIRE II、Apollo 4），容差依數據本身的不確定度訂並寫明出處。Gemini G-08 的來源清單若已交付，先讀。讀不到原文的來源標 `primary_cited_not_yet_read`，不得填數字 | 新增 `core/src/thermo/transition.rs`、`core/src/thermo/radiation.rs`、`core/src/thermo/catalytic.rs`；`core/src/thermo/mod.rs`（只加 `pub mod` 行）；新增 `tests/checkpoints/C108_*.rs`、`data/reference/c108/`（比對用數位化數據與擷取紀錄）；`core/Cargo.toml`（檔尾新增 `[[test]]`）；`data/code_constants.yaml`（只新增本模組常數） | 三個關聯式各與至少一組公開飛試或電弧風洞數據比對，並落在寫明來源的容差內；非法輸入回傳錯誤；PR 說明寫明 C108 打勾仍要等 C76 接線；CI 全綠 | 已整合 | [PR #19](https://github.com/shiropai/starship-sim/pull/19)（61a292c，已轉正式）：依審查 1，輻射移到 D-28，本 PR 只含轉捩（Berry & Horvath，Fig. 9 飛試 7 點）與催化壁（Stewart TM-110383）；說明寫明 C108 打勾還要等 C76 接線、催化壁實測比對、Goulard 式一手確認與輻射第 2 部分；CI 四項全綠 | 審查 2 通過（61a292c，CI 綠），依審查 1 裁定。見 docs/duet-review/D-13-review-2.md；合併等 Nicholas 同意 |
| D-14 | C80 | **12/12 放行（D-04 已合併；監督第四輪建議）。先完成 D-10；本 PR 動到 D-10 也改過的 C80_reorientation.rs，D-10 合併後立即 rebase，保留 D-10 的呼叫方式。** 把 C80（流體與熱）的測試改成能因壞物理失敗，做法同 D-02、D-04：死碼斷言（永遠成立或永遠不執行的分支）刪除或改成真正的斷言；單行公式自驗改與獨立參考值比對（NASA TN D-2267 的臨界 Bond 數、NASA SP-125 的管流、NIST 物性表值，附頁碼） | `tests/checkpoints/C80_reorientation.rs`（只改斷言與參考值，不改門檻的來源）；新增 `data/reference/c80/` | 每個改寫的斷言都附反例（故意改壞公式時測試會失敗），在 PR 說明列出；CI 全綠 | 已整合 |  | 審查 1：通過，可合併（合併等 Nicholas 本人同意）。見 docs/duet-review/D-14-review-1.md |
| D-15 | C92 | **C112 合併後第一個放行（監督 test-review-2026-12-22-b 第 13 節）；D-01、D-10、D-11 也要先合併。** 積分器：bench 與 determinism 在 RK4 的每個子步內求外力（不再整步凍結）；空速扣除隨地球自轉的大氣速度（ω 用 D-01 的 `env/earth.rs`）；地球半徑與其他地球常數的統一由 C104 第 2 部分（製作端）做，不在本件；放行時規格端再對照 C104 第 2 部分的實際改動調整本列；四元數每步正規化；接觸改成掠擦偵測（子步內穿越也要抓到，只改偵測，不改接觸力模型，那屬 C128）；**另含 D-10 問題 2（監督 D-10 審查 1 裁定 (b)）**：`rk4_step` 與 `plane_contact` 本身改成回傳 `Result`（不加並存版本），bench.rs、determinism.rs、staging.rs 等 crate 內呼叫端改用 `try_*` 並把錯誤往上傳，經 `lib.rs` 的 wasm 匯出變成 JS 例外，再由 D-03 已完成的 Worker 錯誤路徑送到主執行緒；Worker 端若需要改程式，在 PR 提問，不自行擴大範圍。完成後 C113 第 1 部分才可打勾 | `core/src/bench.rs`、`core/src/determinism.rs`、`core/src/physics/rk4.rs`、`core/src/physics/rigid_body.rs`、`core/src/physics/contact.rs`（只改偵測）、`core/src/vehicle/staging.rs`、`core/src/lib.rs`（兩者只改錯誤傳遞）；新增 `tests/checkpoints/C92_*.rs`；`core/Cargo.toml`（檔尾新增 `[[test]]`） | RK4 收斂階數為 4（同一軌跡三種步長的 Richardson 階數；依監督裁定 14，只在誤差高於捨入下限 100 倍的步長組檢查）；四元數範數漂移 ≤ 1e−12；既有守恆測試（C05、C60）仍通過；任何既有數值改變要在 PR 說明列出原因與幅度；CI 全綠；非法狀態進入 `rk4_step`、`plane_contact` 時回傳錯誤並在主執行緒收到（測試涵蓋 Rust 端回傳 Err 與 wasm 匯出拋出例外） | 待前置合併 |  |  |
| D-16 | C105 第 1 部分 | **12/12 放行（D-08 已合併）；風場與亂流拆到 D-18。** 大氣與風（含原 C76 第 6 部分）：US1976 在 86 km 的密度與導數連續（依 US1976 原文的幾何與位勢高度換算，附頁碼）；黏度用 Sutherland 公式、平均自由程用 US1976 公式；「真值大氣」（模擬用，含散布；風在 D-18 加入）與「飛控名目大氣」（導引用）分開（審查 14 R14-2）；發射日期與太陽活動指數從設定讀取，不寫死 | `core/src/env/us1976.rs`、`core/src/env/nrlmsise00/mod.rs`（只改輸入介面）、`core/src/env/dispersion.rs`；新增 `tests/checkpoints/C105_*.rs`；`core/Cargo.toml`（檔尾新增 `[[test]]`）；`data/code_constants.yaml`（只新增本次引入的常數） | 86 km 兩側密度與導數連續（差值在浮點捨入等級，門檻寫明推導）；真值與名目大氣可分開設定；既有大氣測試（C09、C59）仍通過；CI 全綠 | 已整合 | [PR #20](https://github.com/shiropai/starship-sim/pull/20)（abe65d3）：80–86 km 用 Earth-GRAM 的 cos² 淡入淡出把 US1976 接到 NRLMSISE-00（兩端值與一階導數連續，80 km 以下與 86 km 以上逐位元不變）；Sutherland（US1976 式 51）與平均自由程（式 47）；`TrueAtmosphere` 與 `NominalAtmosphere` 分開；`SpaceWeather` 與發射場經緯度從設定傳入，地方太陽時依官方 Fortran 定義；風場未碰；CI 四項全綠 | 審查 1 通過（abe65d3，CI 綠）；90 km 以上散布與 entry.rs 寫死的 NRLMSISE 輸入交 D-18／C76。見 docs/duet-review/D-16-review-1.md；合併等 Nicholas 同意 |
| D-17 | C137 | **12/12 放行（D-05、D-11 已通過；監督第四輪建議）。先完成 D-10；ekf.rs 也在 D-10，D-10 合併後立即 rebase。** EKF 與感測器誤差：EKF 加入姿態、陀螺偏差與加速度計偏差狀態；電漿黑障期間 GNSS 不可用（黑障時段要有來源：公開直播的訊號中斷時段或文獻，附時間戳）；感測器偏差、隨機游走、延遲與量化取自 `data/sensors.yaml`（已補依據的值，未補的標 unverified 不可用）；GNSS 雜訊依 D-05 的結論設定（若 20 m 是 1σ，不得過度自信）；感測器→EKF→導引→飛控→致動器飽和的耦合測試 | `core/src/gnc/ekf.rs`、`core/src/sensors.rs`；新增 `tests/checkpoints/C137_*.rs`、`data/reports/c137_*.json`；`core/Cargo.toml`（檔尾新增 `[[test]]`） | NEES 在模型失配下仍可判定（卡方信賴區間，寫明自由度、機率與出處）；黑障期間協方差增長且不發散；既有 C30 測試仍通過或在 PR 說明逐條說明改變原因；CI 全綠 | 已整合 |  | 審查 1：通過，可合併（合併等 Nicholas 本人同意）。見 docs/duet-review/D-17-review-1.md |
| D-18 | C105 第 2 部分 | **12/12 放行（前置 PR 已合併）。** 風場與亂流：亂流頻譜用 MIL-HDBK-1797 的 Dryden 或 von Kármán 形式；該文件讀不到時（D-09 標【找不到】），改用可讀的一手替代來源（例如 MIL-F-8785C 或 NASA 技術報告，附頁碼），仍找不到就維持 unverified。平均風剖面與散布取自 D-09 入庫的 IGRA 統計（之後的 ERA5 由製作端補）。真值大氣加入風，飛控名目大氣不含。HWM14 若 D-09 找到官方或作者發布的套件，就接入高層風。**D-09 的 IGRA 統計帶「未解釋的系統差」旗標（監督 D-09 審查 2）**，用到它的輸出與 C105 打勾都要帶這個旗標 | 新增 `core/src/env/wind.rs`；`core/src/env/mod.rs`（只加一行 `pub mod wind;`）；`core/src/env/dispersion.rs`（只加風的散布）；新增 `tests/checkpoints/C105_wind_*.rs`；`core/Cargo.toml`（檔尾新增 `[[test]]`）；`data/code_constants.yaml`（只新增本次引入的常數） | 亂流頻譜與所引公式一致（頻帶與容差寫明）；平均風剖面可由入庫統計重算；同種子逐位元重現；CI 全綠 | 已整合 |  | 審查 1：通過，可合併（合併等 Nicholas 本人同意）。見 docs/duet-review/D-18-review-1.md |
| D-19 | C129 第 3 部分 | 靜態 DOM E2E 改列介面測試：外部稽核（docs/reviews/external-audit-2026-12-05.md 第 185–186 行）列出的只驗靜態 DOM 的 Playwright 測試中，C58、C82、C83、C86 四個（C45 屬 Raptor 區，不在本派工）。每個檔案：(1) 測試標題與檔頭註解標明「介面測試（不驗物理）」；(2) 能做到的話，改成驗證畫面上的值來自模擬狀態或資料檔（例如改變輸入或時間後數字跟著變，或與資料檔的值逐一比對），不再只比對寫死的文字；做不到的保留為介面測試，在 PR 說明逐檔說明原因。在 PR 說明寫出建議給製作端的 CHECKPOINTS.md 文字（Duet 不改 CHECKPOINTS.md） | `tests/checkpoints/C58_assumptions.e2e.ts`、`tests/checkpoints/C82_model_adjustments.e2e.ts`、`tests/checkpoints/C83_config_selector.e2e.ts`、`tests/checkpoints/C86_flagged_values.e2e.ts` | 每個改成動態驗證的測試都附反例（故意讓畫面顯示錯的值或不更新時會失敗），在 PR 說明列出；CI 全綠 | 已整合 | [PR #21](https://github.com/shiropai/starship-sim/pull/21)（927f6fb）：C58、C82、C83、C86 的 E2E 標明「介面測試（不驗物理）」，四個都改成動態驗證（`problems()` 逐項比對資料檔或執行中的模擬核心，真實頁面回傳空清單，故意弄錯一項時必須回報）；只改測試；CI 四項全綠 | 審查 1 通過（927f6fb，CI 綠）；C45 另派、標籤表兩份待統一。見 docs/duet-review/D-19-review-1.md；合併等 Nicholas 同意 |
| D-20 | C126 第 1 部分 | Starbase 地形與地球外觀的資料管線（只做資料與工具，不做渲染；渲染、相機與 3D 整合由製作端在 C72 之後做）。依規格 C126 列：Copernicus GLO-30 DEM 取 Starbase 周邊圖塊（AWS 公開資料桶）；EGM2008 高度換算成 WGS84 橢球高；DSM 早於發射台，結構物要遮罩；由柵格 geotransform 讀出的網格與 C96 座標的對齊門檻照規格 C126 列；BMNG 用釘住網址與 SHA-256 的下載腳本。只當外觀，不當物理輸入。大檔不進 git。每個資料集附網址、版本、下載日期與授權條款，授權未確認者標「待查證」、不得提交資料（Gemini G-13 交件後交叉核對）。GEBCO 與 Black Marble 授權未定，不做 | 新增 `tools/c126_*`、`data/reference/c126/`（只放中繼資料、SHA-256 與小型精簡結果）、`tests/checkpoints/C126_*.test.ts` 或 `C126_*.rs`；`core/Cargo.toml`（檔尾新增 `[[test]]`） | 下載腳本可重現（SHA-256 一致）；對齊門檻依規格 C126 列通過；高度基準換算與至少一個獨立參考點比對（公開的大地基準點或 EGM2008 官方測試值，附出處）；每個資料集有授權欄；CI 不下載大檔，只用已入庫的精簡結果與 SHA-256 檢查；CI 全綠 | 已整合 | [PR #26](https://github.com/shiropai/starship-sim/pull/26)（a4d1c9e，已轉正式，依監督 D-20 審查 1 裁定處理）：GLO-30 地形窗、EGM2008 換算、結構物遮罩、釘住 SHA-256 的下載腳本；CI 四項全綠 | 審查 2：通過，可合併（合併等 Nicholas 本人同意）。見 docs/duet-review/D-20-review-2.md |
| D-21 | C100（資料查證） | entry.yaml 17 個佔位值的來源查證（只做資料，不改 `data/entry.yaml`、不改程式；整合屬 C76，由製作端做）：逐一列出 entry.yaml 的佔位值，每個找公開一手來源（NASA、FAA、論文）或同級類比（標 analog 與相似性理由）。讀不到原文的標 `primary_cited_not_yet_read`、不填數字；找不到就維持 unverified 並寫搜尋紀錄。Gemini G-07 交件後兩份交叉核對 | 新增 `data/reference/c100/`（候選值、來源、頁碼、搜尋紀錄）、`tests/checkpoints/C100_*.test.ts` | 稽核測試：17 個佔位值每個都有一筆查證紀錄；有數字的附來源與頁碼；不改 entry.yaml 與程式；CI 全綠 | 已整合 | [PR #24](https://github.com/shiropai/starship-sim/pull/24)（37c4b1a）：entry.yaml 現有 16 個佔位值，第 17 個 `limits.heat_flux` 已被 C95 移除（標 removed）；結果 3 個推導、3 個同檔已有來源、2 個已被取代、9 個找不到（附搜尋紀錄）；引用原文都已讀並記頁碼與 SHA-256；不改 entry.yaml 與程式；G-07 交叉核對待交件；CI 四項全綠 | 審查 1 通過（37c4b1a，CI 綠）；C76 須核對參考面積 468 m² 與係數正規化面積、壁溫不可取熱壁上限。見 docs/duet-review/D-21-review-1.md；合併等 Nicholas 同意 |
| D-22 | C79、C140（資料查證） | 感測器規格查證（只做資料，不改 `data/sensors.yaml`；整合在 D-23）：sensors.yaml 中尚未補依據的每個感測器（C79），以及 C140 的其餘規格（單一航太級 IMU 規格書、熱電偶與液位計、SLS／Orion／Shuttle 儀器的 search_log），各找同級真實航太硬體的公開規格表，標「同級真實硬體」，不宣稱 SpaceX 使用。GNSS 已由 D-05 完成，不重做；塔臂運動學屬 C77，不含。Gemini G-10 交件後交叉核對 | 新增 `data/reference/sensors/`、`tests/checkpoints/C140_*.test.ts` | 稽核測試：每個尚未補依據的感測器都有查證紀錄；有數字的附規格表網址與頁碼；不改 sensors.yaml；CI 全綠 | 已整合 | [PR #25](https://github.com/shiropai/starship-sim/pull/25)（ed9c906）：sensors.yaml 未補依據的 9 個參數逐筆查證（例：液位計與翼面角度取樣率 unverified；動壓 10 Hz 與 0 Pa 為推導）與 C140 其餘規格的查證紀錄，全部標「同級真實硬體」；不改 sensors.yaml（寫入屬 D-23）；CI 四項全綠 | 審查 1 通過（ed9c906，CI 綠）；動壓 σ 在 D-23 須合成風與密度誤差。見 docs/duet-review/D-22-review-1.md；合併等 Nicholas 同意 |
| D-23 | C79 整合 | **12/12 放行（前置 PR 已合併）。** 把 D-22 的查證結果寫進 `data/sensors.yaml`（每筆 source／basis，標 analog「同級真實硬體」）；找不到的標 unverified，程式不得讀取；C53、C54 的測試依新值重新通過（只改參考值，不改門檻來源）。**監督 D-22 審查 1 附註**：HG1700-AG58 是單一規格書 IMU 候選，由本派工決定是否採用；動壓 σ 依審查 13 R13-1 要再合成風（ρvΔw）與密度模型誤差，D-22 的 80.4 Pa 只是感測器本身，不可當總誤差；Gemini G-10 若已交件，不一致的項目先列出 | `data/sensors.yaml`、`tests/checkpoints/C53_sensor_catalog.test.ts`、`tests/checkpoints/C54_sensor_model.rs`（只改參考值）、`tests/checkpoints/C79_*`、`tests/checkpoints/C140_*` | 每個感測器參數附規格表來源；C53、C54 通過；sensors.yaml 沒有佔位值被程式讀取；CI 全綠 | 已整合 |  | 審查 1：通過，可合併（合併等 Nicholas 本人同意）。見 docs/duet-review/D-23-review-1.md |
| D-24 | C113 收尾（錯誤型別統一） | **12/12 放行（前置 PR 已合併）。** 把 `InputError` 與檢查函式從 `core/src/gnc/check.rs` 移到 crate 層的 `core/src/check.rs`（監督 D-08 審查的次要事項：env、tower、thermo、sensors、vehicle 不應依賴 gnc）；`fluid/check.rs` 重複的部分合併；所有引用只改 `use` 路徑；行為與錯誤訊息不變。與 D-15 同時進行時，後合併者 rebase | 新增 `core/src/check.rs`；`core/src/lib.rs`（只加模組宣告）；`core/src/gnc/check.rs`、`core/src/gnc/mod.rs`、`core/src/fluid/check.rs`、`core/src/fluid/mod.rs`；其他引用 `gnc::check` 或 `gnc::InputError` 的 `core/src/` 檔案與測試（只改 `use` 路徑） | 編譯通過；所有測試數值與錯誤訊息不變；`core/src/` 中 gnc 以外的模組不再引用 `gnc::check`；CI 全綠 | 已整合 |  | 審查 1：通過，可合併（合併等 Nicholas 本人同意）。見 docs/duet-review/D-24-review-1.md |
| D-25 | C132 第 1 部分 | **12/12 放行（前置 PR 已合併）。** TPS 傳導獨立模組（不接進再入模擬）：溫變物性（Shuttle LI-900 瓦與 RCG 塗層等公開 NASA 數據，標 analog「同級材料」；Starship 瓦材未公開）；表面輻射冷卻耦合（q = εσT⁴，ε 附來源）；多層結構（瓦、應變隔離墊、結構鋼）；熱滲入低溫貯箱壁的邊界條件。與公開電弧風洞或飛試的溫度歷程比對 | 新增 `core/src/thermo/tps.rs`；`core/src/thermo/mod.rs`（只加一行 `pub mod`）；`core/src/thermo/conduction.rs`（只加溫變物性所需介面，既有結果逐位元不變）；新增 `tests/checkpoints/C132_*.rs`、`data/reference/c132/`；`core/Cargo.toml`（檔尾新增 `[[test]]`）；`data/code_constants.yaml`（只新增本模組常數） | 能量守恆（門檻由數值誤差推導並寫明）；至少一組公開試驗溫度歷程在寫明來源的容差內；既有 C80、C76 測試不變；PR 說明寫明 C132 打勾還要等 C108 與 C76 接線；CI 全綠 | 已派發 |  | 審查 1：草稿問題已裁決，依裁決續做後轉正式。見 docs/duet-review/D-25-review-1.md |
| D-26 | C128 | **D-15 合併後才開始**（D-15 已要求 D-01 先合併）。接觸模型（裁定 22 的 C90b）：移動有限平面或 ECEF 地表、靜摩擦、法向量檢查、分離時不累計能量；含載具偏離模型，C32 中止後「無臂與載具接觸」可用幾何判定（審查 16 R16-2）。摩擦係數用 C77 已入庫的鋼對鋼乾摩擦上下限 0.5、0.97（NASA TN D-5916，analog），兩端都跑，不自選單一值 | `core/src/physics/contact.rs`；新增 `core/src/physics/contact_geometry.rs`；`core/src/physics/mod.rs`（只加一行）；新增 `tests/checkpoints/C128_*.rs`；`core/Cargo.toml`（檔尾新增 `[[test]]`）；`data/code_constants.yaml`（只新增本次引入的常數） | 地表靜置物體相對速度為 0；靜摩擦停在斜坡（臨界角 tan θ = μ 解析解比對）；掠擦被偵測；分離不增加能量；C32 中止後無接觸可由幾何判定；既有 C11 測試仍通過；CI 全綠 | 待前置合併 | | |
| D-27 | C106 | **D-15 合併後才開始。** 剛體與結構：時變質心與慣量（含 −İω 項）、噴射阻尼、TVC 擺動慣性、一階彎曲模態（沒有公開數據的參數標 unverified 或用同級類比，附來源）、POGO（沒有數據只報告） | `core/src/physics/rigid_body.rs`；新增 `core/src/physics/structure.rs`；`core/src/physics/mod.rs`（只加一行）；新增 `tests/checkpoints/C106_*.rs`；`core/Cargo.toml`（檔尾新增 `[[test]]`）；`data/code_constants.yaml`（只新增本次引入的常數） | 變質量下動量與角動量守恆（以公開教科書或 NASA 報告的變質量解析案例比對，附來源）；既有 C07、C08 測試仍通過；CI 全綠 | 待前置合併 | | |
| D-28 | C108 第 2 部分 | 激波層輻射加熱（監督 D-13 審查 1 裁定）：來源優先用 Tauber & Sutton 1991 原文（由 Gemini G-15 設法取得）；拿不到原文，改用 Sutton & Hartung 1990（NASA TM-102652），因為它是掃描文字，表格由 Duet 與 Gemini G-15 各自獨立轉錄，逐格一致才可入庫，附頁碼。只在原文寫的速度適用範圍內使用，範圍外不得外插；若範圍不涵蓋 Starship 近地軌道再入約 7.5 km/s，就回報「超出關聯式範圍」，不得硬算。用 Apollo 4（Ried 1972）或 FIRE II 的飛試數據驗證。另依審查 1 第 2 點，嘗試用 STS-2 到 STS-5 催化效應飛試（NTRS 19840002085）的流場狀態比對 D-13 的催化壁模組；流場資料不足就標【找不到】。不接進再入模擬。**12/18**：G-15 逐格比對已通過（監督第 6 輪），CI 全綠，請轉為正式 PR | 新增 `core/src/thermo/radiation.rs`；`core/src/thermo/mod.rs`（只加一行 `pub mod`）；新增 `tests/checkpoints/C108_radiation*.rs`、`tests/checkpoints/C108_catalytic_flight*.rs`、`data/reference/c108/`（新檔，不改 D-13 已入庫的檔案）；`core/Cargo.toml`（檔尾新增 `[[test]]`）；`data/code_constants.yaml`（只新增本模組常數） | 轉錄表與 G-15 逐格一致（不一致處列出並回原文確認）；範圍外回傳錯誤或「超出範圍」而不是數值；與至少一組飛試數據比對，落在寫明來源的容差內；PR 說明寫明 C108 打勾還要等 C76 接線；CI 全綠 | 通過（5b80e24，CI 綠後合併） | [草稿 PR #23](https://github.com/shiropai/starship-sim/pull/23)（b657e93，CI 全綠）：Tauber & Sutton 1991 等 G-15，先用 Sutton & Hartung 1990（TM-102652）表 1–10：624 列逐格轉錄並附頁碼（OCR 起步，全部以 200 dpi 原圖再核，OCR 錯 19 格已改），範圍 30–84 km、8–18 km/s、鼻半徑 0.05–10 m；**等 G-15 的獨立轉錄逐格比對後才轉正式** | 審查 3：必改項（G-15 比對紀錄）已滿足，四筆 NTRS 授權已補；CI 全綠即可合併 |
| D-29 | C101 補充 | 數位化 ARES_A106_UQ2010 的不確定度圖（監督 D-12 審查 1 建議；該圖有絕對刻度），作為上升段氣動係數不確定度的類比：做法同 D-12 的 BLM1994 Fig. 11（軸刻度最小平方校正含旋轉、兩種符號中心模板、不確定度上界、腳本與 PDF 的 SHA-256，原始圖片不入庫）。在 `data/aero_analogs.yaml` 的對應條目加指向新檔的連結；該檔在 D-12（PR #17）合併前先只做新檔，合併後 rebase 再改 | 新增 `data/reference/aero_analogs/ares_a106_*`（數位化結果與擷取紀錄）、`tools/c101_*`（擷取腳本）；`data/aero_analogs.yaml`（只改 ARES_A106_UQ2010 條目）；`tests/checkpoints/C101_*.test.ts`（只新增 A106 的檢查） | 數位化點可由腳本與紀錄重算；每點附量測不確定度；條目標 analog 與相似性理由；不改 core/src/aero 與 C107 檔案；CI 全綠 | 已整合 | [PR #22](https://github.com/shiropai/starship-sim/pull/22)（b603294）：數位化 ARES_A106_UQ2010（NTRS 20100036626）圖 19–24 的總不確定度與四個分量對 Mach 0.5–4.5；圖是向量路徑，直接讀繪圖座標；軸校正含旋轉（殘差約滿刻度 1e−4）、兩種中心估計、不確定度上界；CI 四項全綠 | 審查 1 通過（b603294，CI 綠）；小修：測試 (11) 改標回歸檢查、類比只轉移形狀。見 docs/duet-review/D-29-review-1.md；合併等 Nicholas 同意 |
| D-30 | C129 第 4 部分 | C129 剩下的單行公式自驗：C76 的測試裡只和手寫公式比對的項目（例如 `C76_swept_cylinder_heating.rs` 的「實作與手寫公式差 5e−16」），改成和獨立參考值比對（Tauber NASA TP-2914 的表值或圖值、Fay–Riddell 等獨立實作，附頁碼），做法同 D-02、D-04。逐一檢查 C76 的五個測試檔，只有單行自驗的才改 | `tests/checkpoints/C76_*.rs`、`tests/checkpoints/C76_*.test.ts`（只改斷言與參考值，不改門檻來源）；新增 `data/reference/c76/` | 每個改寫的斷言附反例（故意改壞公式時測試會失敗），在 PR 說明列出；不改 `core/src/` 的 C76 程式；CI 全綠 | 已整合 | | 審查 2：通過，可合併（合併等 Nicholas 本人同意）；D-81、D-82 疊在其上，先合併。見 docs/duet-review/D-30-review-2.md |
| D-31 | C113 第 4 部分 | 邊界測試（同 D-06、D-11 做法）：`core/src/thermo/stagnation.rs` 的公開函式加 `try_*`，非法輸入回傳 `InputError`，合法輸入逐位元不變；檔內呼叫端一併改用 `try_*` | `core/src/thermo/stagnation.rs`；新增 `tests/checkpoints/C113_stagnation_checks.rs`；`core/Cargo.toml`（檔尾新增 `[[test]]`） | 每個公開函式都有非法輸入測試且回傳錯誤；既有 C76 測試數值不變且通過；CI 全綠 | 已整合 | [PR #28](https://github.com/shiropai/starship-sim/pull/28)（14b8c06）：thermo::stagnation 的 `try_*` 入口（C113 第 4 部分）；CI 四項全綠 | 審查 1：通過，可合併（合併等 Nicholas 本人同意）。見 docs/duet-review/D-31-review-1.md |
| D-32 | C73 資料清單一致 | 監督 D-12 審查 1：`web/src/data/allData.ts` 的 DATA_DOCS 要和 `tests/support/data_audit.ts` 的 DATA_FILES 一致（目前缺 aero_analogs）。補齊缺的項目，並新增測試：兩份清單的集合相同，缺一項或多一項就失敗 | `web/src/data/allData.ts`（只改 DATA_DOCS）；新增 `tests/lint/data_docs_sync.test.ts` | 兩份清單一致；反例（刪掉一項時測試失敗）；網頁的資料頁照常顯示（既有 E2E 通過）；CI 全綠 | 已整合 | [PR #27](https://github.com/shiropai/starship-sim/pull/27)（b3f5e5e）：DATA_DOCS 補上 aero_analogs.yaml，新增與 DATA_FILES 的同步測試；CI 四項全綠 | 審查 1：通過，可合併（合併等 Nicholas 本人同意）。見 docs/duet-review/D-32-review-1.md |
| D-33 | C55 | **D-17 與 D-23 合併後才開始。** 感測器檢視介面：任選感測器看即時數值與曲線，標示「模擬感測器」；數值來自模擬核心的感測器輸出（含 D-17 的偏差、雜訊、延遲），unverified 的參數不顯示數字而顯示 `--` | `web/src/` 下新增感測器檢視的元件檔（檔名在 PR 列出）與掛載點的最小改動；新增 `tests/checkpoints/C55_*.e2e.ts` | Playwright 逐一選取全部感測器，皆顯示數值或 `--`；數值與模擬核心同一時刻的輸出一致（反例：換掉輸出時測試失敗）；標示「模擬感測器」；CI 全綠 | 待前置合併 | | |
| D-34 | C110 | **D-27 合併後才開始。** 晃動回耦合 6DOF：2D 或多模態晃動（NASA SP-106 的等效擺或彈簧–質量模型，參數附頁碼），晃動力與力矩回饋到剛體；6DOF、變質量與晃動的耦合測試 | `core/src/fluid/slosh.rs`；新增 `core/src/physics/slosh_coupling.rs`；`core/src/physics/mod.rs`（只加一行）；新增 `tests/checkpoints/C110_*.rs`；`core/Cargo.toml`（檔尾新增 `[[test]]`） | 晃動頻率與 NASA SP-106 比對（容差依原文數據散布）；耦合下動量與能量守恆（門檻由數值誤差推導）；既有 C20、C22 測試仍通過；CI 全綠 | 待前置合併 | | |
| D-35 | C112 | **D-01、D-16、D-18 合併後才開始；製作端若要自己做，可收回。** 第一段整合，上升段垂直切片（裁定 22 第 2 點）：L0、6DOF、上升導引接進 `Sim::step`，從 T−60 s 跑到熱分離；設定被讀取，快照擴充；README 照實寫接到哪一段（README 由製作端改，Duet 在 PR 說明附建議文字）；V3（Flight 12–15）上升段初始條件用 `launch_site.pad2_site_*`（unofficial，旗標往下傳），不沿用 Pad 1 座標（程式審查 19 R19-3） | `core/src/lib.rs`、`core/src/vehicle/`、新增 `core/src/sim/`（若需要）、`web/src/sim/` 的快照欄位；新增 `tests/checkpoints/C112_*.rs` 或 `C112_*.test.ts`；`core/Cargo.toml`（檔尾新增 `[[test]]`） | 呼叫計數測試證明每步呼叫各模組；Pad 2 座標與 unofficial 旗標被讀到並傳到快照；物理輸出只報告；CI 全綠 | 待前置合併 | | |
| D-36 | C127 第 1 部分 | 特效中代表物理量的計算（不做渲染，渲染等 C126）：噴流馬赫盤位置與噴流邊界隨環境壓力的變化（公開的欠膨脹噴流實驗關聯式，例如 Crist、Sherman & Glass 1966，附頁碼與適用範圍），由模擬輸出（燃燒室或出口壓力、環境壓力）驅動；範圍外回傳「超出關聯式範圍」，不外插。電漿亮度與結霜高度若找不到可用的一手關聯式，標【找不到】並寫搜尋紀錄。純美術參數不在本派工。**監督第 7 輪後續第 7 項（G-16 交件後）**：馬赫盤常數改用 Ashkenas & Sherman 式 (5) 的一手值 0.67，Duet 自己讀頁面影像並記頁碼（取代二手重述的 0.645）；γ ≠ 1.4 的實測（Belan、Maté，G-16）只做只報告的敏感度，不當門檻 | 新增 `core/src/effects/mod.rs`、`core/src/effects/plume.rs`；`core/src/lib.rs`（只加一行 `pub mod effects;`）；新增 `tests/checkpoints/C127_*.rs`、`data/reference/c127/`；`core/Cargo.toml`（檔尾新增 `[[test]]`）；`data/code_constants.yaml`（只新增本模組常數） | 馬赫盤位置與至少一組公開實驗數據比對，落在寫明來源的容差內；範圍外回傳錯誤；非法輸入回傳錯誤；CI 全綠 | 通過 |  | 審查 2：馬赫盤比較只報告，旗標已補。合併等 Nicholas 本人同意。見 docs/duet-review/D-36-review-2.md |
| D-37 | C126 第 2 部分 | 環境計算模組（不做渲染，渲染等 C72）：太陽位置用 NREL SPA（Reda & Andreas 2004，NREL/TP-560-34302），以原文附錄的測試案例逐位驗證；Rayleigh 散射截面與光學厚度用公開參考（例如 Bucholtz 1995，附頁碼）；Mie 氣溶膠參數若找不到可讀的一手來源，標【找不到】。只供外觀，不作物理輸入（規格 C126 註 (e)） | 新增 `core/src/env/sun.rs`、`core/src/env/sky.rs`；`core/src/env/mod.rs`（只加兩行 `pub mod`）；新增 `tests/checkpoints/C126_sun_*.rs`；`core/Cargo.toml`（檔尾新增 `[[test]]`）；`data/code_constants.yaml`（只新增本模組常數） | SPA 測試案例的太陽天頂角與方位角符合原文附錄給的值與精度；Rayleigh 光學厚度與參考表值比對（容差依原文）；非法輸入回傳錯誤；CI 全綠 | 已派發 | | |
| D-38 | C129 第 5 部分 | 監督 D-19 審查 1：`tests/checkpoints/C45_full_power_level.e2e.ts` 仍只驗靜態 DOM。做法同 D-19：標明「介面測試（不驗物理）」，改成把畫面上的值逐項和資料檔或執行中的模擬核心比對，並附反例。C45 屬 Raptor 區，只改這個 E2E 檔，不改 Raptor 程式與資料；若製作端的 C99 修改了顯示的值，以 main 為準 rebase | `tests/checkpoints/C45_full_power_level.e2e.ts` | 動態驗證並附反例（故意讓畫面顯示錯的值時會失敗）；CI 全綠 | 已整合 | | 審查 1：通過，可合併（合併等 Nicholas 本人同意）。見 docs/duet-review/D-38-review-1.md |
| D-39 | C105 第 3 部分 | **12/12 放行（前置 PR 已合併）。** 監督 D-16 審查 1：`core/src/gnc/entry.rs` 仍寫死 NRLMSISE 輸入（F10.7、Ap），改讀 D-16 的 `SpaceWeather`；導引用名目大氣，模擬用真值大氣，兩邊各自設定。各飛行日的 F10.7、F10.7A、Ap 要用觀測值，來源附網址與日期（例如 GFZ Potsdam 或 NOAA SWPC 的公開歷史檔）；讀不到就標 unverified、不填數字 | `core/src/gnc/entry.rs`、`core/src/gnc/entry3d.rs`（只改大氣輸入）；新增 `data/reference/space_weather/`；新增 `tests/checkpoints/C105_entry_space_weather*.rs`；`core/Cargo.toml`（檔尾新增 `[[test]]`） | entry.rs 不再有寫死的 F10.7、Ap（測試以 grep 或結構檢查證明）；改設定時結果隨之改變（反例）；每個飛行日的指數附來源；既有 C50、C76 測試仍通過或在 PR 說明逐條說明改變原因；CI 全綠 | 已整合 | [草稿 PR #35](https://github.com/shiropai/starship-sim/pull/35)：範圍照裁定 (a) 做完；12/20 提問：再入地點找不到有來源的座標，待監督裁定 | 審查 3：entry.rs 與已通過版相同，共用大氣設定與 msis_day 完成；CI 全綠即可合併。後續：c113_unchecked.rs:661 改讀 msis_day 12/22 合併（製作端）。 |
| D-40 | C97 補充（質量與尺寸查證） | 依 資料查證類通用規則（第七批 R-資料）。vehicle.yaml 中 Raptor 以外仍是 unverified 的四項：Super Heavy Block 2 推進劑質量、Ship V4 高度、Ship Block 2 與 Block 3 乾重。查 FAA 文件、SpaceX 官方頁面與簡報、公開論文；SpaceX 人員公開發言可用但標【非正規】。不改 vehicle.yaml（整合由製作端做） | 新增 `data/reference/mass_properties/`、`tests/lint/mass_properties_sources.test.ts` | 四項各有查證紀錄；有數字者附來源與頁碼或時間戳；CI 全綠 | 已整合 | | 審查 1：通過，可合併（合併等 Nicholas 本人同意）。見 docs/duet-review/D-40-review-1.md |
| D-41 | C77 資料（塔臂參數的非影片來源） | 依 資料查證類通用規則（第七批 R-資料）。tower.yaml 的 13 個 unverified 參數（臂張角、偏航角速度上限、致動延遲、阻尼器、閉合容差、監控逾時與門檻、接近時間、摩擦係數），找影片以外的公開來源：FAA 環境文件（Starbase PEA、KSC LC-39A 與 LC-49 的環境影響文件）、地方與州政府許可文件、USPTO 專利、SpaceX 官方說明。影片逐格量測屬 C77，由製作端做，不在本派工。不改 tower.yaml | 新增 `data/reference/tower/`、`tests/lint/tower_sources.test.ts` | 13 項各有查證紀錄（找不到者附 search_log）；CI 全綠 | 已整合 | | 審查 1：通過，可合併（合併等 Nicholas 本人同意）。見 docs/duet-review/D-41-review-1.md |
| D-42 | C101 補充（未讀原文重試） | 依 資料查證類通用規則（第七批 R-資料）。`data/aero_analogs.yaml` 中 5 個 unverified 條目（shuttle_sin2 的 a1、a2；x38 的 bridge_kn_m；Ares I 與 SLS 官方表的絕對係數）再試一次取得原文（NTRS、AIAA 公開版、DTIC）。讀到原文才填數字；SLS 與 Ares I 若確認因出口管制移除，就記錄該句原文與頁碼並維持 unverified | `data/aero_analogs.yaml`（只改這 5 個條目）；新增 `data/reference/aero_analogs/retry/` | 5 項各有新的查證紀錄；填了數字的附頁碼；既有 C101 測試仍通過；CI 全綠 | 已整合 | | 審查 1：通過，可合併（合併等 Nicholas 本人同意）。見 docs/duet-review/D-42-review-1.md |
| D-43 | C119 資料（飛行事件時間軸） | 依 資料查證類通用規則（第七批 R-資料）。Flight 7 到 Flight 15 每次飛行的實際事件時間（點火、MECO、熱分離、返航點火、助推器著陸或捕捉、SECO、再入、翻轉、濺落或失聯），以 SpaceX 官方飛行頁面與回顧、FAA 聲明為主；計畫時間與實際時間分開；每筆附來源與時間戳。Block 2 與 V3 分開標記 | 新增 `data/reference/flights/`、`tests/lint/flight_timeline.test.ts` | 每次飛行一個檔；每筆事件有來源；計畫與實際分開；CI 全綠 | 已整合 | | 審查 1：通過，可合併（合併等 Nicholas 本人同意）。見 docs/duet-review/D-43-review-1.md |
| D-44 | C117、C139 資料（實際故障目錄） | 依 資料查證類通用規則（第七批 R-資料）。Flight 1 到 Flight 15 的實際異常與故障（引擎熄火、洩漏、火災、失聯、自毀、捕捉中止），每筆附發生時間、子系統、官方調查結論（FAA 結案聲明、SpaceX 調查摘要）與來源。作為故障注入情境的依據，不推測未公開的原因 | 新增 `data/reference/anomalies/`、`tests/lint/anomaly_catalog.test.ts` | 每筆有時間、子系統、來源；官方未公布原因者標「原因未公開」；CI 全綠 | 已整合 | | 審查 1：通過，可合併（合併等 Nicholas 本人同意）。見 docs/duet-review/D-44-review-1.md |
| D-45 | C110 資料（晃動頻率與阻尼數據） | 依 資料查證類通用規則（第七批 R-資料）。數位化 NASA SP-106（Abramson 1966）中圓柱與球底貯箱的晃動頻率參數對液深、阻尼比（含 Miles 公式的試驗比對圖），做法同 D-12 的數位化（軸校正、兩種中心估計、不確定度上界、腳本與 PDF 的 SHA-256，原圖不入庫）。SP-106 從 Duet 環境讀不到時，標【找不到】並寫 search_log，改找其他可讀的 NASA 晃動試驗報告 | 新增 `data/reference/slosh/`、`tools/c110_digitize_*`、`tests/lint/slosh_reference.test.ts` | 數位化點可由腳本重算；每點附不確定度；CI 全綠 | 已整合 | | 審查 1：通過，可合併（合併等 Nicholas 本人同意）。見 docs/duet-review/D-45-review-1.md |
| D-46 | C108 驗證資料（FIRE II 與 Apollo 4 輻射熱流） | 依 資料查證類通用規則（第七批 R-資料）。數位化 FIRE II（NASA 技術報告，例如 TM X-1402 系列）與 Apollo 4（Ried 等 1972）的飛行輻射熱流與總熱流時間歷程，附當時的速度、高度與鼻半徑。做法同 D-12。放在新目錄，不改 D-13、D-28 的檔案；D-28 之後可引用 | 新增 `data/reference/c108_validation/`、`tools/c108_digitize_*`、`tests/lint/c108_validation_data.test.ts` | 數位化點可重算並附不確定度；飛行狀態附頁碼；CI 全綠 | 已整合 | | 審查 1：通過，可合併（合併等 Nicholas 本人同意）。見 docs/duet-review/D-46-review-1.md |
| D-47 | C132 驗證資料（TPS 溫度歷程） | 依 資料查證類通用規則（第七批 R-資料）。收集並數位化太空梭 TPS 的飛行溫度量測（公開的 OEX、DTO 或熱電偶報告）與 LI-900 等瓦材的電弧風洞溫度歷程，附加熱條件與量測位置。只做驗證數據；物性表屬 D-25，不重複 | 新增 `data/reference/tps_validation/`、`tools/c132_digitize_*`、`tests/lint/tps_validation_data.test.ts` | 每組數據附加熱條件與頁碼；數位化點可重算並附不確定度；CI 全綠 | 已整合 | | 審查 1：通過，可合併（合併等 Nicholas 本人同意）。見 docs/duet-review/D-47-review-1.md |
| D-48 | C126 資料（Starbase 外海海況） | 依 資料查證類通用規則（第七批 R-資料）。NOAA NDBC 離 Starbase 最近、資料完整的浮標或岸站（選站理由寫明），取多年波高、週期、波向統計；海浪頻譜形式（例如 JONSWAP）的參數來源附頁碼。只供外觀（規格 C126 註 (e)）。原始檔不進 git，用釘住網址與 SHA-256 的下載腳本 | 新增 `data/reference/sea_state/`、`tools/c126_ndbc_*`、`tests/lint/sea_state.test.ts` | 統計可由腳本重算；資料集附版本、下載日期與使用條款；CI 全綠 | 已整合 | | 審查 1：通過，可合併（合併等 Nicholas 本人同意）。見 docs/duet-review/D-48-review-1.md |
| D-49 | C127 第 2 部分（發射噪音） | 依 程式模組類通用規則（第七批 R-模組）。依 NASA SP-8072（Eldred 1971）的方法計算火箭噴流的總聲壓級與頻譜隨距離的變化，輸入是推力、排氣速度與噴嘴參數（由呼叫端給）。用公開量測值驗證（例如 Saturn V、太空梭的近場量測，或 FAA Starship 環境文件的噪音分析結果，附頁碼），容差取自來源。只供音效，不回饋物理 | 新增 `core/src/acoustics/`（mod.rs、eldred.rs）；`core/src/lib.rs`（只追加一行）；新增 `tests/checkpoints/C127_acoustics*.rs`、`data/reference/acoustics/`；`core/Cargo.toml`（只追加 `[[test]]`）；`data/code_constants.yaml`（只追加） | 與至少一組公開量測比對，落在寫明來源的容差內；非法輸入回傳錯誤；CI 全綠 | 通過（640fdb4，CI 綠後合併） | | 審查 3：效率標註已改正，模型數值沒改，兩個效率並列只報告；驗證條件仍未達成。CI 全綠即可合併 |
| D-50 | C115 第 0 部分（軌道根數工具） | 依 程式模組類通用規則（第七批 R-模組）。位置速度與古典軌道根數互換、近地點與遠地點高度（地球半徑用 repo 既有常數）。用 Vallado《Fundamentals of Astrodynamics and Applications》的例題驗證（例題編號、版次、頁碼寫明）；拋物線、赤道與圓軌道的奇異情形要處理 | 新增 `core/src/orbit/`（mod.rs、elements.rs）；`core/src/lib.rs`（只追加一行）；新增 `tests/checkpoints/C115_orbit_elements.rs`；`core/Cargo.toml`（只追加 `[[test]]`） | 例題數值符合到原書給的位數；來回轉換誤差在數值捨入等級（門檻寫明推導）；奇異情形不回傳 NaN；CI 全綠 | 已派發 | | |
| D-51 | C76 驗證參考（Allen–Eggers 解析解） | 依 程式模組類通用規則（第七批 R-模組）。在測試檔內獨立實作 Allen & Eggers（NACA TR-1381）的彈道再入解析解（指數大氣、定飛行路徑角、忽略重力與升力），在同樣假設下和 repo 的再入積分結果比對。只新增測試，不改 `core/src/` | 新增 `tests/checkpoints/C76_allen_eggers_reference.rs`；`core/Cargo.toml`（只追加 `[[test]]`） | 在解析解假設成立的區間內，速度與減速度峰值落在由假設誤差推導並寫明的容差內；反例（故意改壞積分器時測試失敗）；CI 全綠 | 已整合 | | 審查 1：通過，可合併（合併等 Nicholas 本人同意）。見 docs/duet-review/D-51-review-1.md |
| D-52 | C133 第 0 部分（噴嘴流分離準則） | 依 程式模組類通用規則（第七批 R-模組）。過膨脹噴嘴的流分離準則（Summerfield 準則、Schmucker 準則等公開關聯式，附原文頁碼與適用範圍），輸入是出口壓力、環境壓力與噴嘴參數；用公開的冷流或熱試數據驗證。範圍外回報「超出關聯式範圍」，不外插。不改 `core/src/raptor/`（C99） | 新增 `core/src/nozzle_flow/`（mod.rs、separation.rs）；`core/src/lib.rs`（只追加一行）；新增 `tests/checkpoints/C133_separation*.rs`、`data/reference/nozzle_separation/`；`core/Cargo.toml`（只追加 `[[test]]`）；`data/code_constants.yaml`（只追加） | 與至少一組公開數據比對，落在寫明來源的容差內；範圍外與非法輸入回傳錯誤；CI 全綠 | 已整合 | | 審查 1：通過，可合併（合併等 Nicholas 本人同意）。見 docs/duet-review/D-52-review-1.md |
| D-53 | C131 資料（羽流衝擊、稀薄流力矩、地面效應） | 依 資料查證類通用規則（第七批 R-資料）。熱分離時羽流衝擊上級的公開試驗或 CFD 數據（NASA、AIAA 公開版）、稀薄流區的力矩係數類比、發射台地面效應的公開數據；每筆附相似性理由與適用範圍 | 新增 `data/reference/c131/`、`tests/lint/c131_sources.test.ts` | 三類各有查證紀錄；有數字者附頁碼；CI 全綠 | 已整合 | | 審查 1：通過，可合併（合併等 Nicholas 本人同意）。見 docs/duet-review/D-53-review-1.md |
| D-54 | C109 資料（NPSH 與啟停暫態類比） | 依 資料查證類通用規則（第七批 R-資料）。公開渦輪泵的 NPSH 需求與汽蝕數據、引擎啟動與關機暫態時間歷程（例如 SSME、J-2X、RS-68 的 NASA 公開報告），標 analog 與相似性理由。Raptor 3 本身的值未公開，不得推測 | 新增 `data/reference/c109/`、`tests/lint/c109_sources.test.ts` | 每筆附頁碼與相似性理由；CI 全綠 | 已整合 | | 審查 1：通過，可合併（合併等 Nicholas 本人同意）。見 docs/duet-review/D-54-review-1.md |
| D-55 | C134 資料（貯箱自增壓與管路） | 依 資料查證類通用規則（第七批 R-資料）。液氧與液態甲烷貯箱的自增壓、加壓氣體塌陷、分層試驗數據（NASA Glenn 等公開報告），以及低溫管路壓降與冷卻試驗；附試驗條件 | 新增 `data/reference/c134/`、`tests/lint/c134_sources.test.ts` | 每組數據附試驗條件與頁碼；CI 全綠 | 已整合 | | 審查 1：通過，可合併（合併等 Nicholas 本人同意）。見 docs/duet-review/D-55-review-1.md |
| D-56 | C111 資料（格柵翼與襟翼氣動類比） | 依 資料查證類通用規則（第七批 R-資料）。格柵翼的公開風洞與 CFD 數據（法向力、鉸鏈力矩、跨音速阻塞），以及大面積控制面的效能類比（太空梭機身襟翼與升降副翼、X-38），附相似性理由與馬赫數範圍 | 新增 `data/reference/c111/`、`tests/lint/c111_sources.test.ts` | 每筆附頁碼、相似性理由與適用範圍；CI 全綠 | 已整合 | | 審查 1：通過，可合併（合併等 Nicholas 本人同意）。見 docs/duet-review/D-56-review-1.md |
| D-57 | C116 第 0 部分（統計工具） | 依 程式模組類通用規則（第七批 R-模組）。成功率信賴區間（Wilson、Clopper–Pearson）、分位數估計與其信賴區間。用 NIST/SEMATECH e-Handbook 或統計教科書的例題驗證（附頁碼或網址）。蒙地卡羅成功率只報告，不當門檻（Nicholas 規則） | 新增 `core/src/stats/`（mod.rs、intervals.rs）；`core/src/lib.rs`（只追加一行）；新增 `tests/checkpoints/C116_stats*.rs`；`core/Cargo.toml`（只追加 `[[test]]`） | 例題數值符合原文位數；邊界情形（0 次、全部成功）正確；CI 全綠 | 已派發 | | |
| D-58 | C116 資料（散布參數來源） | 依 資料查證類通用規則（第七批 R-資料）。蒙地卡羅要用的散布參數，各附來源與統計量種類（1σ、3σ、範圍）：推力與比衝散布（公開引擎驗收數據的類比）、質量、阻力係數、密度（TM-2008-215633）、風（D-09 的 IGRA 統計，帶「未解釋的系統差」旗標）、感測器誤差（sensors.yaml 既有來源）。**12/18 合併後退回（製作端 87073a5）**：main 合併 D-23 後 sensors.yaml 已變，本 PR 的稽核測試有 18 處不符。rebase 到最新 main，用新的 sensors.yaml 重算 dispersion_sources，再推同一個 PR | 新增 `data/reference/dispersions/`、`tests/lint/dispersion_sources.test.ts` | 每個參數附來源與統計量種類；找不到的標 unverified；CI 全綠 | 已整合 |  | 審查 2：通過，可合併（合併等 Nicholas 本人同意）；須先於 D-83 合併。見 docs/duet-review/D-58-review-2.md |
| D-59 | C73 單位稽核 | 寫一個只報告的稽核：`data/*.yaml` 中每個物理值都有單位字串，且屬於允許的 SI 或明確換算的單位清單；不符的列進報告，不修改資料檔。測試只檢查報告與重算結果一致（資料改了沒重產就失敗） | 新增 `tools/c73_units_audit.*`、`data/reports/units_audit.json`、`tests/lint/units_audit.test.ts` | 報告可重算；反例（加一個無單位的值時報告列出）；CI 全綠 | 已整合 | | 審查 1：通過，可合併（合併等 Nicholas 本人同意）。見 docs/duet-review/D-59-review-1.md |
| D-60 | C62 第 1 部分（來源存檔） | 對 `data/*.yaml` 的每個來源網址，查 Internet Archive 是否已有存檔快照（只查詢既有快照，不送出新的存檔請求），記錄快照網址與日期；沒有快照的標 no_snapshot。連不到 archive.org 時，整份標【找不到】並開草稿 PR 說明。**12/18 合併後退回（製作端 87073a5）**：其他 PR 合併後新增了來源，本 PR 的稽核缺 6 筆（另有 2 筆是預期中的差異，請在說明寫明）。rebase 到最新 main，補上新來源的存檔紀錄（仍只查既有快照），再推同一個 PR | 新增 `tools/c62_archive_lookup.*`、`data/reference/archive/source_archive.yaml`、`tests/lint/source_archive.test.ts` | 每個來源 id 都有一筆紀錄；測試檢查清單涵蓋全部來源；CI 全綠 | 已整合 |  | 審查 2：通過，可合併（合併等 Nicholas 本人同意）。見 docs/duet-review/D-60-review-2.md |
| D-61 | C73 來源欄位完整性報告 | 只報告：`data/*.yaml` 的每個來源是否有標題、發布單位、日期、網址、讀取日期；缺的列進報告，不修改資料檔。測試檢查報告與重算一致 | 新增 `tools/c73_source_fields.*`、`data/reports/source_fields.json`、`tests/lint/source_fields.test.ts` | 報告可重算；反例；CI 全綠 | 已整合 | | 審查 1：通過，可合併（合併等 Nicholas 本人同意）。見 docs/duet-review/D-61-review-1.md |
| D-62 | C64 資料（V3 外型尺寸） | 依 資料查證類通用規則（第七批 R-資料）。Super Heavy V3 與 Ship V3 的外型尺寸：高度、直徑、格柵翼尺寸與數量、襟翼尺寸、熱分離環、整流條（chine）、引擎排列。有官方數字的附來源；只能從照片估計的標「依照片估計」並寫比例基準（例如 9 m 直徑）與不確定度。Gemini G-11 交件後交叉核對。不改 `data/models/dimensions.yaml`（C63 管線屬製作端） | 新增 `data/reference/dimensions/`、`tests/lint/dimensions_sources.test.ts` | 每個尺寸有來源或估計方法與不確定度；CI 全綠 | 已整合 | | 審查 1：通過，可合併（合併等 Nicholas 本人同意）。見 docs/duet-review/D-62-review-1.md |
| D-63 | C122 資料（Raptor 3、RVac 3 外觀尺寸） | 依 資料查證類通用規則（第七批 R-資料）。Raptor 3 海平面版與 RVac 3 的外觀尺寸（長度、噴嘴出口直徑、萬向架位置）與公開照片清單，只供外觀。官方數字附來源；照片估計寫比例基準與不確定度。不改 Raptor 的物理資料（C99） | 新增 `data/reference/raptor_exterior/`、`tests/lint/raptor_exterior_sources.test.ts` | 每個尺寸有來源或估計方法；照片附授權或使用條款；CI 全綠 | 已整合 | | 審查 1：通過，可合併（合併等 Nicholas 本人同意）。見 docs/duet-review/D-63-review-1.md |
| D-64 | C126 資料（飛行日雲圖產品） | 依 資料查證類通用規則（第七批 R-資料）。規格 C126 註 (e)：飛行日的雲圖要引用產品名稱與日期。為 Flight 7 到 Flight 15 的發射日，列出 NOAA GOES-East ABI 的對應產品（產品名稱、波段、時間、存取網址）與使用條款；只做清單，不下載影像 | 新增 `data/reference/clouds/`、`tests/lint/cloud_products.test.ts` | 每個飛行日一筆，附產品名稱與時間；CI 全綠 | 已整合 | | 審查 1：通過，可合併（合併等 Nicholas 本人同意）。見 docs/duet-review/D-64-review-1.md |
| D-65 | C113 第 5 部分（math 單元測試） | 外部稽核指出 core/src 幾乎沒有內嵌單元測試。替 `core/src/math.rs` 加 crate 內測試：特殊函數與 Abramowitz & Stegun 或 NIST DLMF 的表值比對（附表號），以及反函數來回、奇偶性等性質。只新增測試檔 | 新增 `core/src/math_tests_c113.rs`；`core/src/lib.rs`（只追加一行 `#[cfg(test)] mod math_tests_c113;`） | 每個函數至少一個表值比對與一個性質測試；反例；CI 全綠 | 已整合 | | 審查 1：通過，可合併（合併等 Nicholas 本人同意）。見 docs/duet-review/D-65-review-1.md |
| D-66 | C113 第 6 部分（env 單元測試） | 替 `core/src/env/` 加 crate 內測試：US1976 的靜力平衡一致性（dp/dz 與 −ρg 的數值差）、各層邊界連續、NRLMSISE-00 官方測試向量（repo 既有的 data/reference/nrlmsise00 以外再加原始碼附帶的測試輸出）。只新增測試檔。**12/18**：CI 全綠，請轉為正式 PR（監督第 6 輪：轉正式即通過） | 新增 `core/src/env/tests_c113.rs`；`core/src/env/mod.rs`（只追加一行 `#[cfg(test)] mod tests_c113;`） | 靜力平衡差在由步長推導並寫明的門檻內；官方測試向量符合原文位數；CI 全綠 | 通過 |  | 審查 2：已轉正式；合併前先併入最新 main。合併等 Nicholas 本人同意。見 docs/duet-review/D-66-review-2.md |
| D-67 | C113 第 7 部分（thermo 單元測試） | 替 `core/src/thermo/` 加 crate 內測試：傳導與半無限體 erfc 解析解、穩態平板解比對（解析解出處附頁碼，例如 Carslaw & Jaeger 或 Incropera）；貯箱第一定律與理想氣體封閉解比對。只新增測試檔 | 新增 `core/src/thermo/tests_c113.rs`；`core/src/thermo/mod.rs`（只追加一行 `#[cfg(test)] mod tests_c113;`） | 與解析解的差在由網格與步長推導並寫明的門檻內；反例；CI 全綠 | 已整合 | | 審查 1：通過，可合併（合併等 Nicholas 本人同意）。見 docs/duet-review/D-67-review-1.md |
| D-68 | C113 第 8 部分（fluid 單元測試） | 替 `core/src/fluid/` 加 crate 內測試：管流摩擦係數與 Colebrook 方程的獨立數值解及公開 Moody 圖表值比對；沉降與晃動的解析極限情形。只新增測試檔 | 新增 `core/src/fluid/tests_c113.rs`；`core/src/fluid/mod.rs`（只追加一行 `#[cfg(test)] mod tests_c113;`） | 與獨立解比對在寫明的容差內；反例；CI 全綠 | 已整合 | | 審查 1：通過，可合併（合併等 Nicholas 本人同意）。見 docs/duet-review/D-68-review-1.md |
| D-69 | C113 第 9 部分（tower 與 vehicle 單元測試） | 替 `core/src/tower/` 與 `core/src/vehicle/` 加 crate 內測試：分離後慣量張量的對稱、半正定與三角不等式（監督 D-11 審查的次要事項），平行軸定理的解析案例；塔臂監控狀態機的每個轉移至少一個案例。只新增測試檔 | 新增 `core/src/tower/tests_c113.rs`、`core/src/vehicle/tests_c113.rs`；兩個 mod.rs 各只追加一行 `#[cfg(test)] mod tests_c113;` | 每個性質都有反例；CI 全綠 | 已整合 | | 審查 1：通過，可合併（合併等 Nicholas 本人同意）。見 docs/duet-review/D-69-review-1.md |
| D-70 | C20 補充（D-02 審查留下的兩項） | 依 docs/duet-review/D-02-review-1.md：(1) 刪掉沒有作用的常數比較 `assert!((3.8317 − xi_ind).abs() > 5e-4)`；(2) 補 SP-106 的試驗頻率點（理論與試驗比較圖，附圖號與頁碼）作為獨立參考。SP-106 從 Duet 環境讀不到時，(2) 標【找不到】並寫 search_log，只做 (1)。原本交製作端，製作端要收回可以收回 | `tests/checkpoints/C20_slosh_frequency.rs`（只刪該行與新增測試）；新增 `data/reference/c20/` | (1) 刪除後其餘斷言不變；(2) 若有數據，附反例；CI 全綠 | 已整合 | | 審查 2：通過，可合併（合併等 Nicholas 本人同意）。見 docs/duet-review/D-70-review-2.md |
| D-71 | C108 補充（Goulard 式一手確認） | 依 資料查證類通用規則（第七批 R-資料）。監督 D-13 審查 1 第 3 點：找一份把 Goulard 催化因子式完整印出的一手文件（Goulard 1958 原文，或其他 NASA 報告），記錄原文句子、式號與頁碼，和 D-13 的【推導】形式逐項比對 | 新增 `data/reference/c108_goulard/`、`tests/lint/goulard_source.test.ts` | 有一手來源時附式號與頁碼並比對一致與否；找不到時寫 search_log；CI 全綠 | 已整合 | | 審查 1：通過，可合併（合併等 Nicholas 本人同意）。見 docs/duet-review/D-71-review-1.md |
| D-72 | C105 報告（IGRA 與 US1976 比較） | 只報告：用 D-09 入庫的 Brownsville IGRA 統計，逐標準氣壓層比較溫度與密度和 US1976 的差（平均、季節變化），報告帶 D-09 的「未解釋的系統差」旗標。不改大氣模型 | 新增 `tools/c105_igra_vs_us1976.*`、`data/reports/c105_igra_vs_us1976.json`、`tests/checkpoints/C105_igra_compare.test.ts` | 報告可由工具重算；旗標在報告中；CI 全綠 | 已整合 | | 審查 1：通過，可合併（合併等 Nicholas 本人同意）。見 docs/duet-review/D-72-review-1.md |
| D-73 | C137 資料（再入通訊與電漿黑障） | 依 資料查證類通用規則（第七批 R-資料）。Starship 再入期間的通訊情形（SpaceX 公開說明的 Starlink 連線、直播畫面中斷的時段，附時間戳）與電漿黑障的公開文獻（例如 NASA RAM-C 試驗），作為 D-17 黑障時段的依據。只做資料 | 新增 `data/reference/blackout/`、`tests/lint/blackout_sources.test.ts` | 每筆附來源與時間戳；CI 全綠 | 已整合 | | 審查 1：通過，可合併（合併等 Nicholas 本人同意）。見 docs/duet-review/D-73-review-1.md |
| D-74 | C104 第 3 部分（時間尺度） | 依 程式模組類通用規則（第七批 R-模組）。UTC、TAI、TT 互換與儒略日；閏秒表取自 IERS Bulletin C（附版次與網址，存成資料檔）。用 IAU SOFA 文件「SOFA Time Scale and Calendar Tools」的例題驗證。與 D-01 的地球模型分開，不改 `core/src/env/` | 新增 `core/src/time/`（mod.rs、scales.rs）；`core/src/lib.rs`（只追加一行）；新增 `data/reference/time/leap_seconds.yaml`、`tests/checkpoints/C104_time_scales.rs`；`core/Cargo.toml`（只追加 `[[test]]`） | SOFA 例題符合原文位數；閏秒前後正確；CI 全綠 | 已派發 | | |
| D-75 | C106 資料（彎曲模態與 POGO 類比） | 依 資料查證類通用規則（第七批 R-資料）。大型液體火箭第一彎曲模態頻率與阻尼的公開數據（Saturn V、太空梭、SLS 的 NASA 報告），以及 POGO 事件與抑制的公開紀錄；附相似性理由。Starship 本身的值未公開，不得推測 | 新增 `data/reference/c106/`、`tests/lint/c106_sources.test.ts` | 每筆附頁碼與相似性理由；CI 全綠 | 已整合 | | 審查 1：通過，可合併（合併等 Nicholas 本人同意）。見 docs/duet-review/D-75-review-1.md |
| D-76 | C111、C133 資料（致動器） | 依 資料查證類通用規則（第七批 R-資料）。推力向量控制、格柵翼與控制面致動器的公開規格類比（頻寬、速率上限、行程，例如 SLS、太空梭、公開文獻中的電動致動器），附相似性理由 | 新增 `data/reference/actuators/`、`tests/lint/actuator_sources.test.ts` | 每筆附來源、頁碼與相似性理由；CI 全綠 | 已整合 | | 審查 1：通過，可合併（合併等 Nicholas 本人同意）。見 docs/duet-review/D-76-review-1.md |
| D-77 | C44 第 1 部分（第三方資料授權清單） | 依 資料查證類通用規則（第七批 R-資料）。列出 repo 用到的每個外部資料集、程式碼與資產（data/reference/ 各目錄、下載腳本取得的資料），各附授權條款或使用條款、署名格式；授權未確認的標「待查證」。測試檢查 data/reference/ 的每個子目錄都出現在清單中。**12/18 合併後退回（製作端 87073a5）**：其他 PR 合併後 data/reference/ 多了 37 個項目，授權清單未涵蓋。rebase 到最新 main，逐項補授權或使用條款（查不到的標「待查證」），其中包含 `data/reference/era5/`（ERA5 為 CC-BY-4.0，依 G-09 附條款網址與署名格式），再推同一個 PR | 新增 `data/reference/licenses.yaml`、`tests/lint/licenses_inventory.test.ts` | 每個子目錄都有一筆；有授權的附網址；CI 全綠 | 已整合 |  | 審查 2：通過，可合併（合併等 Nicholas 本人同意）。見 docs/duet-review/D-77-review-2.md |
| D-78 | C123、C124 資料（塔、發射台、快速斷接臂與捕捉臂外觀尺寸） | 依 資料查證類通用規則（第七批 R-資料）。Starbase Pad 1、Pad 2 的塔高、桁架截面、發射台、快速斷接臂、捕捉臂與滑車的外觀尺寸。有官方或 FAA 數字的附來源；照片估計寫比例基準與不確定度。只供外觀；臂的運動學參數屬 D-41 與 C77 | 新增 `data/reference/tower_exterior/`、`tests/lint/tower_exterior_sources.test.ts` | 每個尺寸有來源或估計方法；CI 全綠 | 已整合 | | 審查 1：通過，可合併（合併等 Nicholas 本人同意）。見 docs/duet-review/D-78-review-1.md |
| D-79 | C120、C121 資料（V3 外觀細節清單） | 依 資料查證類通用規則（第七批 R-資料）。依裁定 21 的 M1 外觀細節清單：Super Heavy V3 與 Ship V3 可見的外觀特徵（隔熱瓦分區、整流條、管線罩、熱分離環開口、格柵翼與襟翼鉸鏈、標誌位置），每項附公開照片來源（官方圖片優先）與拍攝日期 | 新增 `data/reference/exterior_details/`、`tests/lint/exterior_details.test.ts` | 每項附照片來源與日期；CI 全綠 | 已整合 | | 審查 1：通過，可合併（合併等 Nicholas 本人同意）。見 docs/duet-review/D-79-review-1.md |
| D-80 | C125 資料（Raptor 3 內部剖面參考） | 依 資料查證類通用規則（第七批 R-資料）。Raptor 3 內部構造的公開參考（SpaceX 官方圖片與說明、公開的全流量分級燃燒循環文獻），作為 1/4 剖面的外觀依據；SpaceX 未公開的內部幾何標「未公開」，不得推測尺寸 | 新增 `data/reference/raptor_cutaway/`、`tests/lint/raptor_cutaway_sources.test.ts` | 每項附來源；未公開項目明確標示；CI 全綠 | 已整合 | | 審查 1：通過，可合併（合併等 Nicholas 本人同意）。見 docs/duet-review/D-80-review-1.md |
| D-81 | C76（TP-2914 式 (36b) 大後掠角） | 監督 D-30 審查 1 問題 1：後掠圓柱駐點線加熱在大後掠角、強冷壁時，依 TP-2914 p. 5 改用式 (36b)（附式號與頁碼），完成後把 `c76_sweep_ratio_vs_naca1379_pr07` 恢復成通過條件：Pr 0.7 三點與 NACA 1379 Table III(b) 比值在 ±25 % 內（D-30 原訂、看結果之前已定的門檻）。不得在看過結果後只取實際 Λ 範圍。疊在前置 PR 上（第八批規則）：D-30（PR #36）、D-31（PR #28） | `core/src/thermo/stagnation.rs`（只改後掠模型）；`tests/checkpoints/C76_swept_cylinder_heating.rs`（只恢復通過條件與新增 36b 檢查）；`data/code_constants.yaml`（只追加） | 36b 的實作與原文式逐項對照（附頁碼）；Pr 0.7 三點在 ±25 % 內；反例（改回舊式時測試失敗）；CI 全綠 | 已整合 | | 審查 3：通過；MA-003 歸本項，C99 旗標改 MA-004。可合併（合併等 Nicholas 本人同意）。見 docs/duet-review/D-81-review-3.md |Λ|≤π/2 定義域檢查並登記 MA 編號。見 docs/duet-review/D-81-review-2.md |
| D-82 | C76（密度散布改用 Table 3-15） | 監督 D-30 審查 1 問題 2：`dispersion::sigma_rel` 改用 TM-2008-215633 Table 3-15 直接給的 σ(ρ)/ρ（轉錄到資料檔，附頁碼），取代「最大值與最小值的絕對值取大者再除以 3」的自行換算；測試改成和 Table 3-15 逐高度相等（轉錄精度內），刪掉 D-30 留下的「自我驗證」註解。疊在前置 PR 上（第八批規則）：D-18（PR #31）、D-30（PR #36） | `core/src/env/dispersion.rs`（只改 sigma_rel 的資料來源）；新增 `data/reference/tm2008_table3_15.yaml`；`tests/checkpoints/C76_density_dispersion.rs` | 逐高度和轉錄表一致；轉錄附頁碼與兩次獨立核對紀錄；反例；CI 全綠 | 已整合 | | 審查 3：通過；排在 D-39／D-85／D-86／D-105 之後，rebase 時把 4 個測試改成 CvRow 並重產 C50 報表。合併等 Nicholas 本人同意。12/22 合併（製作端）：型別改寫與測試已在製作端合併時修正，C50 測試在合併樹通過。見 docs/duet-review/D-82-review-3.md |
| D-83 | C140、C79（IMU 改用 STIM377H，誤差拆成偏差與雜訊） | 監督 D-23 審查 1 與 G-10 審查 1：讀 Safran STIM377H 原廠規格書（TS1673 rev.4，Gemini G-10 找到），確認應用範圍含運載火箭與參數齊全後，把 IMU 由 HG1700-AG58 改為 STIM377H；取樣率取規格書的合法設定值並寫明理由。把偏差、偏差穩定度、隨機游走補成 sensors.yaml 的獨立欄位，供 D-17 的 BiasedSensor 讀取；壓力感測器的 ±1 % FSO 總誤差帶拆成偏差與雜訊兩部分（拆法附規格書依據），或註明當成雜訊是保守處理。液位計在 note 補 Saturn V S-IVB 約 0.3 % 作交叉佐證。疊在前置 PR 上（第八批規則）：D-17（PR #30）、D-23（PR #32）、D-84 | `data/sensors.yaml`；`core/src/sensors.rs`（只加讀取偏差欄位）；`tests/checkpoints/C140_*`、`tests/checkpoints/C53_sensor_catalog.test.ts`、`tests/checkpoints/C54_sensor_model.rs`（只改參考值）；`tests/checkpoints/C137_*`（只在需要時用 `UPDATE_C137=1` 重產報告） | 每個 IMU 參數附 STIM377H 頁碼；偏差與雜訊分欄；C53、C54、C137 通過（ANEES 仍在區間內）；CI 全綠 | 通過（362efac，CI 綠後合併） | | 審查 4：四筆存檔由工具查得，TABER 逾時標 unverified；CI 全綠即可合併 |
| D-84 | C73、C62（來源標記、單位與來源欄位整理） | 合併三份稽核的後續：(1) 監督 G-12 審查 1 的六項：FOX26_F4 與 11 筆 Wikipedia／媒體來源的 kind 改為 unofficial；`sensors[16].basis` 改 unofficial；`tests/support/audit.ts` 把 `basis.status: unofficial` 納入 flagged；已有一手來源的 9 筆參數移除 Wikipedia S3；ascent.yaml 兩處過期文字；C62 的掃描範圍納入 `data/models/dimensions.yaml`。(2) D-59 單位稽核的 3 個不符（`kg m2` 兩筆、`-` 一筆）改成允許的單位寫法。(3) D-61 來源欄位稽核缺的發布單位 20、日期 35、讀取日 61 逐筆補上（只補查得到的，查不到的留空並在報告標示）。只改標記、單位寫法與來源欄位，不改任何數值。疊在前置 PR 上（第八批規則）：D-23（PR #32）、D-59（PR #66）、D-61（PR #65） | `data/*.yaml` 的來源區塊、kind、單位字串與 ascent.yaml 的兩處文字；`tests/support/audit.ts`；`tests/checkpoints/C62_*`（只擴大掃描範圍）；`data/reports/units_audit.json`、`data/reports/source_fields.json`（用工具重產） | G-12 六項逐項完成並附反例；單位稽核 0 個不符；來源欄位報告的缺漏數下降且可重算；沒有任何數值改變（測試比對前後數值）；CI 全綠 | 已整合 | | 審查 2：已轉正式且 CI 全綠；可合併（合併等 Nicholas 本人同意）。見 docs/duet-review/D-84-review-2.md |
| D-85 | C105（風場接線前的整理） | 監督 D-18 審查 1 與 G-09 審查 1：(1) 上升初段飛行路徑在垂直 30° 以內時，依 TM-2008-215633 §2.3.15 用垂直飛行模型（離散陣風），不直接套水平飛行的連續亂流頻譜；(2) 測試檔裡轉錄的 Table 2-70、2-71 移到 `data/reference/`，附頁碼；(3) 1,000–2,000 ft 間隙依 MIL-F-8785C 沒有定義，寫明處理方式，若要內插就依 §16.1 規則 9 標模型調整；測試註解改引這個交界當理由；(4) IGRA 頂層以上的平均風：ERA5 資料到位前取 0 並帶【找不到】旗標；(5) MIL-F-8785C 的 PDF 記 SHA-256；HWM14 不得放進 repo，要用只能由腳本下載並釘 SHA-256。疊在前置 PR 上（第八批規則）：D-18（PR #31）。**12/18 ERA5**：ERA5 萃取已在 main（cb43ead，`data/reference/era5/`：2021–2025 逐月氣壓層與地面氣候統計、Flight 7 到 Flight 14 的飛行日剖面、附 SHA-256 的 manifest）。直接接入 ERA5，拿掉【待 ERA5】旗標；先用 manifest 驗 SHA-256。Flight 12 到 14 可能是 ERA5T（初步版），用到時標【ERA5T 初步】並在報告寫明；Flight 15 沒有公開的升空時刻，維持 IGRA 並標【無升空時刻】。ERA5 授權為 CC-BY-4.0（G-09），署名照條款。**監督第 7 輪後續第 2 項併入本派工**：飛行日平均風整段用 ERA5 飛行日剖面（`data/reference/era5/`），有飛行日探空時並列比較；IGRA 氣候平均只給統計與蒙地卡羅 | `core/src/env/wind.rs`；新增 `data/reference/tm2008_table2_70_71.yaml`、`data/reference/mil_f_8785c.yaml`；`tests/checkpoints/C105_wind_*.rs`；新增 `tools/c105_hwm14_fetch.*`（只在使用 HWM14 時） | 垂直模型與 §2.3.15 逐項對照；轉錄表附頁碼；旗標在輸出中；HWM14 原始碼不在 repo；CI 全綠 | 已整合 | [PR #92](https://github.com/shiropai/starship-sim/pull/92) 已轉正式（12/20） | 審查 3：k = 2.8 已由文字層核對；可合併（合併等 Nicholas 本人同意）。見 docs/duet-review/D-85-review-3.md |
| D-86 | C105、C98（真值大氣改用飛行日探空） | 監督 D-72 審查 1：Brownsville 對流層比 US1976 暖 9–14 K，所以上升段的真值大氣在 30 km 以下不能用 US1976。改成用飛行日最接近發射時刻的 IGRA 探空（USM00072250，00 或 12 UTC，選擇理由寫明），以上接 D-16 的 NRLMSISE-00 銜接；ERA5 格點資料由製作端用 Nicholas 的 CDS 金鑰下載後再接（保留介面與【待 ERA5】旗標，不得用假資料測試）。US1976 只留給飛控的名目大氣。探空原始檔不進 git，用釘住網址與 SHA-256 的下載腳本。**12/18 ERA5**：ERA5 萃取已在 main（cb43ead，`data/reference/era5/`：2021–2025 逐月氣壓層與地面氣候統計、Flight 7 到 Flight 14 的飛行日剖面、附 SHA-256 的 manifest）。直接接入 ERA5，拿掉【待 ERA5】旗標；先用 manifest 驗 SHA-256。Flight 12 到 14 可能是 ERA5T（初步版），用到時標【ERA5T 初步】並在報告寫明；Flight 15 沒有公開的升空時刻，維持 IGRA 並標【無升空時刻】。ERA5 授權為 CC-BY-4.0（G-09），署名照條款 | `core/src/env/`（只改 `TrueAtmosphere` 的剖面來源；新增 `core/src/env/sounding.rs`，`mod.rs` 只追加一行）；新增 `data/reference/flight_day_soundings/`、`tools/c105_flight_soundings.*`、`tests/checkpoints/C105_true_atmosphere*.rs`；`core/Cargo.toml`（只追加 `[[test]]`）；讀取 `data/reference/era5/`（由製作端提供，不改其內容） | 各飛行日的剖面可由腳本重算；探空頂層以上的銜接連續；名目大氣不變；CI 全綠 | 已整合 | [PR #93](https://github.com/shiropai/starship-sim/pull/93) 已轉正式（12/20） | 審查 3：只加授權條目；主線優先合併，D-82 排在後面並負責改型別。可合併（合併等 Nicholas 本人同意）。見 docs/duet-review/D-86-review-3.md |
| D-87 | C73（DATA_FILES 規則與測試模組排除） | 監督 D-32 與 D-65 審查：(1) C73 加一條規則：`data/*.yaml` 的參數檔都要列在 `DATA_FILES`，漏列就失敗；(2) C73 的程式常數掃描略過只經 `#[cfg(test)] mod` 引入的檔案（例如 D-65 到 D-69 的 tests_c113.rs）。疊在前置 PR 上（第八批規則）：D-32（PR #27）、D-65（PR #58） | `tests/checkpoints/C73_first_principle.test.ts`；`tests/support/data_audit.ts`（只在需要時補 DATA_FILES） | 兩條規則各附反例（漏列一個 yaml 時失敗；測試模組裡的常數不被抓）；CI 全綠 | 已整合 | | 審查 2：已轉正式且 CI 全綠；可合併（合併等 Nicholas 本人同意）。見 docs/duet-review/D-87-review-2.md |
| D-88 | C120、C121 資料（底部與引擎艙視角） | 依第七批 R-資料。監督 D-79 審查 1：Flickr 在本環境被擋，底部與引擎艙視角改用 SpaceX 官方直播畫面，記錄影片網址與時間戳，補齊 D-79 標【找不到】的項目；Gemini G-11 的清單作交叉核對。影片連不到時維持【找不到】並寫 search_log。疊在前置 PR 上（第八批規則）：D-79（PR #83） | `data/reference/exterior_details/`（只新增或補這些項目）；`tests/lint/exterior_details.test.ts` | 補上的每項附影片網址與時間戳；CI 全綠 | 已派發 | | |
| D-89 | C127（TR R-6 超音速噴口數位化） | 依第七批 R-資料。監督 D-36 審查 1 後續 (a)：數位化 NASA TR R-6 Figs. 8(b)–(e)（超音速噴口的馬赫盤位置），做法同 D-12；作為 D-36 馬赫盤關聯式在音速噴口以外的參考。燃氣 γ 不是 1.4 的數據一併記錄。原文的資料散布若有寫，照錄 | 新增 `data/reference/c127_tr_r6/`、`tools/c127_digitize_*`、`tests/lint/c127_tr_r6.test.ts` | 數位化點可重算並附不確定度；每張圖附頁碼與條件；CI 全綠 | 已整合 | | 審查 2：已轉正式且 CI 全綠；可合併（合併等 Nicholas 本人同意）。見 docs/duet-review/D-89-review-2.md |
| D-90 | C108（催化壁三檔測試） | 監督 G-08 審查 1：C108 催化壁測試加三檔括號：RCG、SiC/SiC 與完全催化 φ = 1；表面復合效率取 G-08 交件中附頁碼的值（TM-110383、TM-112206、CP-2283）。只加測試，不改模組。疊在前置 PR 上（第八批規則）：G-08（PR #46） | 新增 `tests/checkpoints/C108_catalytic_brackets.rs`、`data/reference/c108_catalysis/`；`core/Cargo.toml`（只追加 `[[test]]`） | 三檔各有來源與頁碼；三檔結果的順序與極限符合物理（φ=1 最大）；反例；CI 全綠 | 已整合 | | 審查 1：通過，可合併（合併等 Nicholas 本人同意）。見 docs/duet-review/D-90-review-1.md |
| D-91 | C133（TP-1207 獨立分離數據） | 依第七批 R-資料。監督 D-52 審查 1：D-52 的 14 個熱試點與準則同作者擬合，不算獨立驗證。數位化 NASA TP-1207 的噴嘴流分離數據（附圖號、頁碼與試驗條件），用來和 D-52 的 Summerfield、Schmucker 準則比對；比對門檻在算之前寫進 PR 說明。疊在前置 PR 上（第八批規則）：D-52（PR #64） | 新增 `data/reference/nozzle_separation_tp1207/`、`tools/c133_digitize_*`、`tests/checkpoints/C133_separation_tp1207.rs`；`core/Cargo.toml`（只追加 `[[test]]`） | 數位化點可重算並附不確定度；比對結果照實報告（未達門檻也不放寬）；CI 全綠 | 已整合 | | 審查 1：誠實負結果：Schmucker 對鐘形噴嘴偏 +7.2–22 %；建議 C133 改用 TP-1207 式 (10) 並另找獨立鐘形噴嘴資料。可合併（合併等 Nicholas 本人同意）。見 docs/duet-review/D-91-review-1.md |
| D-92 | C123、C124 資料（Pad 2 捕捉臂長度） | 依第七批 R-資料。監督 G-11 審查 1：Pad 2 的捕捉臂長度不得沿用 Pad 1 的 36.8 m，要另找有來源的數字（FAA 或許可文件、SpaceX 官方說明、可量測的官方照片，照片估計要寫比例基準與不確定度）；找不到就標【找不到】 | 新增 `data/reference/pad2_arms/`、`tests/lint/pad2_arms.test.ts` | 有來源或估計方法與不確定度；不引用 Pad 1 數值；CI 全綠 | 已整合 | | 審查 1：通過，可合併（合併等 Nicholas 本人同意）；後續 build 由 F15 畫面量 Pad 2 臂投影下界。見 docs/duet-review/D-92-review-1.md |
| D-93 | C100、C76（entry.yaml 依查證結果更新） | 監督 G-07 審查 1 與 D-21 審查 1：(1) 壁面焓統一用 D-21 的 1.519 MJ/kg（N₂／O₂，298.15 K 為零點），G-07 的 1.508 MJ/kg 記為交叉檢查；並註明 1640 K 熱壁屬非保守，C76 應改用輻射平衡壁溫（C132）或冷壁；(2) target_range 與 300 psf 動壓上限的類比不採用，維持 unverified，把 G-07 的引文寫進 search_log；C76 改為報告重建出的實際最大動壓，不設上限；(3) interface_speed 與 fpa 依 Flight 15 直播讀數（與 interface_states 一致）取代佔位值；(4) 參考面積 468 m² 註明要和氣動係數的正規化面積一致。製作端要自己做可以收回。疊在前置 PR 上（第八批規則）：D-21（已合併）、G-07（PR #44） | `data/entry.yaml`；`tests/checkpoints/C100_*`、`tests/checkpoints/C50_entry_data.test.ts`（只改參考值與期望的狀態） | 每個改動附來源與 G-07／D-21 的對應；沒有新的 design 值；C73、C86 通過；CI 全綠 | 已整合 | | 審查 2：已轉正式且 CI 全綠；可合併（合併等 Nicholas 本人同意）。見 docs/duet-review/D-93-review-2.md |
| D-94 | C93（CoeffTable::eval 不配置記憶體） | 監督 test-review-2026-12-18-a：外部稽核 #13 列的熱路徑配置還剩 `CoeffTable::eval`（`core/src/aero/table.rs` 第 35–36、52 行每次查詢都 `vec!` 配置 2 + 2^n_d 個 Vec）。改成不配置：維度上限用固定大小陣列，超出上限回傳錯誤（不 panic）。測試照 `C93_conduction_alloc` 的做法，用計數配置器證明暖機後 0 次配置；新實作與舊實作在一組有代表性的查詢上逐位元相同；同一個計數器要能抓到舊實作會配置（反例）。只動 eval 的內部，不改係數表的內容與介面（C107 屬製作端）；製作端若同時在改 table.rs，以 main 為準 rebase | `core/src/aero/table.rs`（只改 eval 的內部與維度上限錯誤）；新增 `tests/checkpoints/C93_coeff_table_alloc.rs`；`core/Cargo.toml`（只追加 `[[test]]`） | 暖機後 0 次配置；與舊實作逐位元相同；反例；超出維度回傳錯誤；既有 C107、C14 測試仍通過；CI 全綠 | 已整合 | | 審查 3：已轉正式且 CI 全綠；可合併（合併等 Nicholas 本人同意）。見 docs/duet-review/D-94-review-3.md |
| D-95 | C101（讀三份 NTRS 文件並轉錄） | 依第七批 R-資料。監督 test-review-2026-12-18-a：讀 BIBB2011（NTRS 20110013644）、SHEA2020（NTRS 20200002382）、DWW2008（NTRS），把 Orion、X-38 橋接與 SLS、Ares I 相關的有用數值轉錄進 `data/aero_analogs.yaml` 的對應條目，附頁碼、圖表號與不確定度（數位化做法同 D-12），狀態由 not read 改成已讀。讀完仍找不到需要的值，就記錄讀過的頁碼範圍並維持 unverified。JIANG2022 由 Gemini G-17 取得，不在本派工 | `data/aero_analogs.yaml`（只改這三份來源與其條目）；新增 `data/reference/aero_analogs/ntrs_2011_2020_2008/`；`tests/checkpoints/C101_*.test.ts`（只新增這三份的檢查） | 每個轉錄值附頁碼與不確定度；讀過但沒找到的有頁碼範圍紀錄；既有 C101 測試仍通過；CI 全綠 | 已整合 | | 審查 2：內容通過；source_archive.yaml 3 筆網址要重跑 c62_archive_lookup。12/22 合併（製作端）：3 筆存檔紀錄已重查。見 docs/duet-review/D-95-review-2.md |
| D-96 | C137 收尾（讀 sensors.yaml 的 IMU 欄位，加黑障敏感度） | **疊在 D-83 上（第八批規則）。** 監督 test-review-2026-12-18-a：(a) D-83 把 STIM377H 的偏差、偏差穩定度、隨機游走（以及規格書有的延遲與解析度）補進 sensors.yaml 後，C137 改讀這些欄位，不再用測試輸入，用 `UPDATE_C137=1` 重產報告；規格書沒有的才保留【找不到】並附 search_log。(b) 加一個只報告的黑障敏感度，跑「無黑障」與「Orion EFT-1 時段 EI+33～187 s【類比】」兩端；並列 RAM C 頻率換算的說明（臨界電子密度與頻率平方成正比，所以 Ku 頻段的 Starlink 不斷線不能推論 L 頻段的 GNSS 不中斷，標【推導】）；V3 沒有一手時間戳，黑障時段維持為情境輸入 | `core/src/gnc/ekf.rs`、`core/src/sensors.rs`（只改讀取來源）；`tests/checkpoints/C137_*`；`data/reports/c137_*.json`（用工具重產） | IMU 參數全部來自 sensors.yaml（測試以結構檢查證明沒有寫死）；ANEES 仍在區間內或照實報告；兩端敏感度都在報告中；CI 全綠 | 退回 | | [審查 1](docs/duet-review/D-96-review-1.md)：延遲沒有真的被測到（真值是常數），加一個角速度變化的只報告案例並改寫說法 |
| D-97 | C105、C76（各次飛行的太空天氣輸入） | **疊在 D-93 上（第八批規則）。** 監督第 7 輪後續第 3 項（D-86 R2）：在 `data/entry.yaml` 補 Flight 7、8、9、12、14 的 space_weather（F10.7、F10.7 81 日平均、Ap），取 CelesTrak 公開的太空天氣檔（附檔案網址、版本或下載日期、SHA-256 與對應日期列），不得借用他日的值；查不到的日子標 unverified 並寫 search_log。只補資料，不改程式 | `data/entry.yaml`（只加這五次飛行的 space_weather）；新增 `data/reference/space_weather/celestrak/`；`tests/checkpoints/C105_entry_space_weather*.rs` 或 `C76_*`（只新增這五次的檢查）；`data/reports/*.json`（只能在獨立 commit 用既有工具重產） | 五次飛行各有值或 unverified 紀錄；每個值可對回 CelesTrak 檔的日期列；CI 全綠 | 已整合 | | 審查 2：與 D-86 合併後 4 個測試 panic（從 note 字串解析日期）；加結構化日期欄位並改 3 個測試讀取處，排在 D-86／D-39／D-105 之後。12/22 合併（製作端）：已加 msis_day 欄位，兩個測試改讀該欄位。見 docs/duet-review/D-97-review-2.md |
| D-98 | C101（Jiang 2022 寫進 x38 條目） | **疊在 D-95 與 G-17 上（第八批規則）。** 監督第 7 輪後續第 8 項：把 G-17 交件的 Jiang 2022（Entropy 24(6) 836）數值以 analog 寫進 `data/aero_analogs.yaml` 的 `rarefied.x38`，附頁碼與相似性理由；`bridge_kn_m` 維持【找不到】。式 (27) 的 M∞ 次方要對照頁面影像逐字確認，並在紀錄中寫明確認方式 | `data/aero_analogs.yaml`（只改 rarefied.x38）；`data/reference/aero_analogs/jiang2022/`（新增）；`tests/checkpoints/C101_*.test.ts`（只新增 Jiang 2022 的檢查） | 數值附頁碼；式 (27) 有逐字確認紀錄；bridge_kn_m 仍是【找不到】；CI 全綠 | 已整合 | | 審查 1：Eq. 27 分母 M∞² 經 MathML 確認；須在 D-95 之後合併。見 docs/duet-review/D-98-review-1.md |
| D-99 | C73（小修：FILES 與測試檔標記） | **疊在 D-87 上（第八批規則）。** 監督第 7 輪後續第 9 項：C73 的 `FILES` 清單加入 aero_analogs；拿掉 D-65 到 D-69 的 tests_c113.rs 檔頭為 C73 放的 `#[cfg(test)]` 標記（D-87 的排除規則已能處理） | `tests/checkpoints/C73_first_principle.test.ts`；`core/src/**/tests_c113.rs`、`core/src/math_tests_c113.rs`（只刪檔頭標記） | C73 通過且涵蓋 aero_analogs；反例；CI 全綠 | 已整合 | | 審查 1：通過，須在 D-87 之後合併。見 docs/duet-review/D-99-review-1.md |
| D-100 | C108（低催化檔依壁溫選擇） | **疊在 D-90 上（第八批規則）。** 監督第 7 輪後續第 11 項：D-90 發現氧在 RCG 上的復合效率約在 1505 K 以上反超 SiC/SiC。低催化檔改依壁溫選取較低者（兩條曲線的來源與適用溫度範圍附頁碼），交叉溫度由曲線計算，不手打；在模組說明寫明這個行為。範圍外回傳錯誤 | `core/src/thermo/catalytic.rs`（只加依壁溫選檔的函式與說明）；`tests/checkpoints/C108_catalytic_brackets.rs`（只新增測試） | 交叉溫度由曲線算出並與 D-90 報告一致；兩側各有測試；範圍外回錯；CI 全綠 | 已整合 | | 審查 1：通過；C76 壁溫超過 1644 K 的部分只報告。見 docs/duet-review/D-100-review-1.md |
| D-101 | C129 第 6 部分（C75 的四個測試檔） | 監督 test-review-2026-12-18-b 第 1(a) 項：外部稽核第 180 行點名的 `C75_branch_stability.rs`、`C75_cooling_jacket_sensitivity.rs`、`C75_fuel_rich_uncertainty.rs`、`C75_turbomachinery_sensitivity.rs`，目前主要只檢查「報告必須是最新的」。做法同 D-04 的 C28：(1) 每個有解的點，斷言功率平衡殘差在求解器容差內，並斷言質量與能量守恆；(2) 無解點的數目與原因逐一列出，並斷言與報告一致；(3) 每個檔案各附一個會被擋下的壞實作（例如渦輪效率代錯、焓差符號反）。敏感度依裁定 8、10 仍只報告，不得把只報告的量當門檻。只改這四個測試檔，不改 `core/src/raptor/` 與資料（C99 屬製作端）；製作端的 C99 若改了報告，以 main 為準 rebase | 上列四個 `tests/checkpoints/C75_*.rs`（只改斷言與新增反例，不改門檻來源）；`data/reports/*.json`（只能在獨立 commit 用既有工具重產） | 每檔有守恆與殘差斷言、無解點一致性斷言、一個被擋下的壞實作（在 PR 說明列出）；沒有把只報告的量當門檻；CI 全綠 | 通過 | | 審查 2：渦輪功率與 c* 獨立重算，3 個反例有效；可合併（合併等 Nicholas 本人同意）。見 docs/duet-review/D-101-review-2.md |
| D-102 | C129 收尾（總檢查） | **疊在 D-82 與 D-101 上（第八批規則）。** 監督 test-review-2026-12-18-b：新增 `tests/checkpoints/C129_coverage.test.ts` 當作可失敗的總檢查：(1) C129 範圍內每個測試檔都含至少一個壞實作反例；(2) 沒有留下標「自我驗證，待」的行（D-82 合併後 `C76_density_dispersion.rs` 第 42 行應已消失）；(3) 沒有一個測試函式只靠「報告必須是最新的」通過。三條各附反例：把條件改壞的副本必須失敗。C65 部分已移交 C65（規格 rev 378），不在範圍內。C129 的打勾由製作端做 | 新增 `tests/checkpoints/C129_coverage.test.ts` | 三條斷言在 main 上通過，各自的反例失敗；CI 全綠 | 通過（待 D-82、D-101 合併） | | 審查 1：通過；待 D-82、D-101 合併後 CI 綠。見 docs/duet-review/D-102-review-1.md |
| D-103 | C133（TP-1207 式 (10) 分離準則與獨立鐘形噴嘴資料） | 監督第 8 輪後續第 1 項（D-91 審查 1）：D-91 顯示 Schmucker 準則對鐘形噴嘴偏 +7.2–22 %。在 `core/src/nozzle_flow/separation.rs` 新增 NASA TP-1207 式 (10) 的分離準則（附式號、頁碼與原文適用範圍），並檢查 Raptor 的分離馬赫數 M_s 2.4–4.5 在適用範圍內，範圍外回傳錯誤。另找至少一組獨立的鐘形噴嘴分離數據（不是 TP-1207，也不是 D-52 擬合準則的同一批作者），數位化並附圖號、頁碼與試驗條件，拿來比對式 (10)。比對門檻在算之前寫進 PR 說明；未達門檻照實報告，不放寬。Summerfield 與 Schmucker 準則保留做交叉檢查。前置的 D-52、D-91 都已合併，直接從 main 開分支 | `core/src/nozzle_flow/separation.rs`（只追加式 (10) 與說明）；新增 `data/reference/nozzle_separation_bell/`、`tools/c133_digitize_bell*`；`tests/checkpoints/C133_separation*.rs`（只新增）；`core/Cargo.toml`（只追加 `[[test]]`）；`data/code_constants.yaml`（只追加） | 式 (10) 的實作與原文逐項對照（附頁碼）；反例（係數改錯或範圍檢查拿掉時測試失敗）；獨立資料可重算並附不確定度；比對結果照實報告；新來源已登記在 licenses.yaml；CI 全綠 | 通過 | [PR #120](https://github.com/shiropai/starship-sim/pull/120)（12/20 開，正式） | 審查 1：式 (10) 核對相符，獨立資料中位數 +3～+10 %；Raptor 只報告。可合併（合併等 Nicholas 本人同意）。見 docs/duet-review/D-103-review-1.md |
| D-104 | C105、C76（Flight 15 的 F10.7 81 日平均改用觀測值） | **疊在 D-97 上（第八批規則；D-97 疊在 D-93 上）。** 監督第 8 輪後續第 2 項（D-97 審查 1）：`data/entry.yaml` 的 `space_weather.flight15.f107a` 現值 111.3 用到了含預報值的 81 日平均。改成只用 CelesTrak 檔裡的觀測值重算（監督算出 109.3，由 Duet 從檔案逐日重算確認，不一致就照實回報），附檔案網址、下載日期、SHA-256、用到的日期列與計算方式，並在 note 寫明 111.3 為何不採用。81 日窗內若有日子只有預報值，寫明如何處理；若處理方式偏離原定義，依 §16.1 規則 9 標模型調整。只改資料，不改程式。**12/22 擴充（回覆 PR #121）**：可改 `tests/checkpoints/C76_space_weather.test.ts` 中 flight15 `f107a` 的那一項檢查，改為由觀測日重算的平均，不得刪除或放寬其他檢查；`core/Cargo.toml` 檔尾追加 `[[test]]` 同意。數值（110.4 或 109.3）與模型調整標記由監督裁定。**12/22 監督審查 1 裁定**：採 110.4（76 個觀測日平均）；`C105_entry_space_weather.rs` 中 D-39 對 flight15 `f107a` 的核對也由後合併的一方改對 `sw_rows_d104.csv` | `data/entry.yaml`（只改 `space_weather.flight15.f107a`）；`tests/checkpoints/C76_space_weather.test.ts`（只改 flight15 f107a 檢查）；`core/Cargo.toml`（只追加 `[[test]]`）；`data/reference/space_weather/celestrak/`（只追加）；`tests/checkpoints/C105_entry_space_weather*.rs`（只新增 Flight 15 的檢查）；`data/reports/*.json`（只能在獨立 commit 用既有工具重產） | 值可由 CelesTrak 檔逐日重算；反例（把預報日算進去時測試失敗）；C73、C86 通過；CI 全綠 | 通過（a9c2363，CI 綠後合併） | [草稿 PR #121](https://github.com/shiropai/starship-sim/pull/121)：檔案範圍已擴充，數值已裁定 | 兩處測試照裁定改好，重算 76 個觀測日平均 110.353。約 12/25 用完整 81 天重算並拿掉旗標。見 docs/reviews/test-review-2026-12-22-b.md 第 9 節 |
| D-105 | C105、C98（真值大氣密度改用虛溫） | **疊在 D-86 上（第八批規則）。** 監督第 8 輪後續第 3 項（D-86 審查 2）：真值大氣的密度改用虛溫計算，ρ = p／(R_d·T_v)，T_v 由 ERA5 的比濕（濕度已在 main，ab6d1e7）與探空的露點求得，式子附出處與頁碼（例如 WMO 或大氣科學教科書）。濕度可忽略的高度以上改回乾空氣，門檻與理由寫明。報告各飛行日乾、濕密度的最大相對差，只報告。飛控用的名目大氣（US1976）不變 | `core/src/env/sounding.rs` 與 `TrueAtmosphere` 的密度計算；`tests/checkpoints/C105_true_atmosphere*.rs`（只新增）；新增 `tools/c105_virtual_temperature.*`、`data/reports/c105_virtual_temperature.json`（由工具產生）；`data/code_constants.yaml`（只追加） | T_v 式與出處逐項對照；比濕為 0 時退回原乾空氣密度（反例）；名目大氣不變；報告由工具重產且 CI 核對一致；CI 全綠 | 已整合 | [PR #122](https://github.com/shiropai/starship-sim/pull/122)（12/20 開，正式） | 審查 1 通過；moist 測試改用 CvRow；0.61w 近似誤差寫明或改精確式；C112 須呼叫濕空氣版本。Nicholas 12/22 同意合併。見 docs/reviews/test-review-2026-12-22-a.md 第 4 節 12/22 合併（製作端）。 |
| D-106 | C105（ERA5 剖面與探空比對） | **疊在 D-86 上（第八批規則）。** 監督第 8 輪後續第 5 項（D-85 審查 2）：D-86 把真值大氣接上 ERA5 之後，拿 IGRA 探空（USM00072250）比對 Flight 7 到 Flight 14 各飛行日的 ERA5 剖面：各氣壓層的溫度、風與密度差。比對門檻在算之前寫進 PR 說明，可引 ERA5 文件裡的探空偏差統計（附頁碼）。ERA5 同化了這些探空，所以兩者不完全獨立，要寫明，結果只報告。ERA5T 的飛行日照 D-86 的旗標標示 | 新增 `tools/c105_era5_vs_sounding.*`、`data/reports/c105_era5_vs_sounding.json`、`tests/checkpoints/C105_era5_vs_sounding*.rs`；`core/Cargo.toml`（只追加 `[[test]]`）；只讀 `data/reference/era5/` 與 `data/reference/flight_day_soundings/` | 每個飛行日每一層都有差值或缺資料的理由；報告可由工具重算且 CI 核對一致；CI 全綠 | 已整合 | [PR #124](https://github.com/shiropai/starship-sim/pull/124)（12/20 開，正式，只報告） | 審查 1 通過；補 TM 926 授權條目。Nicholas 12/22 同意合併。見 docs/duet-review/D-106-review-1.md 12/22 合併（製作端）。 |
| D-107 | C44 第 2 部分（授權「只存事實」掃描） | 監督 test-review-2026-12-19-c 第 3 節。優先序依 §16.9：C44 屬最後一組，排在本批其他派工之後，不得插到現行 P0／P1 前面。寫 `tools/licence_facts_scan` 與測試，輸出 `data/reports/licence_facts_scan.json`。對 `data/reference/licenses.yaml` 每筆「待查證」條目列出：(1) used_in 每個檔案的類型，標出二進位或媒體檔（影像、影片、柵格、模型、壓縮檔）；(2) 檔內每段引號引文，超過一句或超過 200 字元者全部列出，交監督人工判讀（這只是篩選門檻，不是通過標準）；(3) 是否引用影像、影片路徑或嵌入連結。分類：有二進位或媒體、或檔案本身是下載來的，判 A 類；其餘判 B 類候選。只掃描與分類，不改 licenses.yaml 的狀態 | 新增 `tools/licence_facts_scan.*`、`data/reports/licence_facts_scan.json`（由工具產生）、`tests/lint/licence_facts_scan.test.ts` 或 `tests/checkpoints/C44_facts_scan.test.ts` | 每筆「待查證」條目都出現在報告並有 A／B 分類；反例：假影像檔與一段長引文都必須被標出；報告可由工具重產且 CI 核對一致；CI 全綠 | 退回 | [PR #123](https://github.com/shiropai/starship-sim/pull/123)（12/20 開，正式） | 審查 2：收回審查 1 的通過。工具漏掉 `quote:` 欄位的長引文（去重後 76 段），列出的多半是程式字串；五點必修。仍排本批最後。見 docs/duet-review/D-107-review-2.md |
| D-108 | C105（再入地點代替值的密度敏感度） | 監督第 9 輪第 7 節第 1 項（D-39 審查 2）：C50 的大氣用 Starbase 座標代替印度洋的再入地點。算出 80、100、120 km 三個高度，Starbase 與印度洋範圍內 NRLMSISE-00 密度的差，說明這個代替造成多大誤差。印度洋的範圍引可引用的界線（例如 IHO S-23，附頁碼），在範圍內取網格，報告最小、最大與中位數；日期與太空天氣用 Flight 10 的觀測值。只報告，不得挑一個座標當真值，也不改 C50。疊在 D-39 上（第八批規則） | 新增 `tools/c105_entry_site_density.*`、`data/reports/c105_entry_site_density.json`（由工具產生）、`tests/checkpoints/C105_entry_site_density*.rs`、`data/reference/ocean_limits/`；`core/Cargo.toml`（只追加 `[[test]]`） | 三個高度都有差值範圍；報告可由工具重產且 CI 核對一致；界線來源附頁碼並登記授權；CI 全綠 | 通過（c8b4018，合併等 Nicholas 同意） | [PR #130](https://github.com/shiropai/starship-sim/pull/130)（12/22 開，正式） | 審查 1：通過，監督用 pymsis 全部重算相符；中位數未做面積加權，引用時寫範圍。見 docs/duet-review/D-108-review-1.md |
| D-109 | C127（用 Starship 實測噪音驗證 SP-8072） | 監督第 9 輪第 7 節第 2 項（D-49 審查 2）：用 Gee 等人 2025（ACOUSTICS 2025 論文集第 126 篇，見 G-30 第 8 到 10 筆）的 Starship 遠場量測，驗證 D-49 的 SP-8072 模組：1、5、10 km 的 OASPL_max 為 145.7、131.5、125.2 dB，10.5 km 頻譜寬峰在 4–16 Hz。先讀原文核對這些數字與推力、測站條件。測站、容差（SP-8072 的 ±4 dB）與兩個效率（0.5 % 與 1.0 %）的主從，都在計算前寫進 PR 說明；未達成照實報告，不放寬、不擬合。疊在 D-49 上（第八批規則） | 新增 `data/reference/c127_starship_noise/`、`tests/checkpoints/C127_starship_noise*.rs`、`data/reports/c127_starship_noise.json`；`core/Cargo.toml`（只追加 `[[test]]`） | 門檻的 commit 早於計算結果；兩個效率的結果都列出；反例（錯誤的距離衰減會失敗）；授權已登記；CI 全綠 | 通過（20c6252，等 D-49 合併後 CI 綠與 Nicholas 同意） | [PR #131](https://github.com/shiropai/starship-sim/pull/131)（12/22 開，正式）：部分未達成，依賴 D-49（PR #57） | 審查 2：兩點必修已改對，「未達成」不變。見 docs/duet-review/D-109-review-2.md |
| D-110 | C44、C105（太空天氣改用 GFZ 合併檔） | 監督第 9 輪第 7 節第 3 項：太空天氣來源由 CelesTrak 改用 GFZ Potsdam 的 Kp、ap、F10.7 合併檔（CC BY 4.0，先讀條款並署名；太陽黑子數的授權不同，不取）。逐日與現有 CelesTrak 的 Ap、F10.7 比對，差異全部列出並說明（觀測值或調整值、初步值或定稿值）。本件只加資料與比對報告；`data/entry.yaml` 改引用 GFZ 留到主線與 D-97、D-104 合併之後另派。連不到 GFZ 就開草稿寫「問題：」 | 新增 `data/reference/space_weather/gfz/`、`tools/c44_gfz_compare.*`、`data/reports/c44_gfz_compare.json`、`tests/checkpoints/C44_gfz_space_weather.test.ts`；`data/reference/licenses.yaml` | 用到的每一天都有比對結果；檔案附網址、下載日期與 SHA-256；不含太陽黑子數；反例；CI 全綠 | 通過（7282c8c，合併等 Nicholas 同意） | [PR #129](https://github.com/shiropai/starship-sim/pull/129)（12/22 開，正式） | 審查 1：通過；改用 GFZ 時另派，須含 D-104 日期與 81 日平均。見 docs/duet-review/D-110-review-1.md |
| D-111 | C105、C44（太空天氣改用 GFZ，含 Flight 15 的 f107a 重算） | 監督 D-110 審查 1 與 test-review-2026-12-22-b 第 9、13 節。**D-104 與 D-110 合併後，而且 2026-12-24 的觀測值已發布才開始，約 12/25。** (1) `data/entry.yaml` 的 `space_weather` 全部飛行改引用 D-110 的 GFZ 檔（單日 F10.7、Ap）。(2) 把 `sw_rows_d104.csv` 的日期納入 GFZ 與 CelesTrak 比對，其中的預測列分開標示，不算不一致。(3) 81 日平均 F10.7 由 GFZ 逐日觀測值（未校正到 1 AU 的欄位）重算，各次飛行都要，並與 CelesTrak 的 CENTER81 比對。(4) Flight 15 的視窗是 2026-10-05 到 2026-12-24，目前的 110.4 只含 76 個觀測日；用完整 81 天重算並拿掉「⚠ 模型調整」（這是資料視窗不完整，不是改模型）。只要有一天不是觀測值就停下來在 PR 寫明，不得用預報日補。(5) `celestrak_sw_all` 的授權處理隨引用一起更新。任何數值改變都在 PR 列出幅度與受影響的報告。**期限 12/31**：到時 (4) 沒完成，規格端會登記下一個 MA 編號 | `data/entry.yaml`（只改 `space_weather` 區與來源清單）；`data/reference/space_weather/gfz/`、`data/reference/space_weather/celestrak/`（只追加）；`data/reference/licenses.yaml`；`tools/c44_gfz_compare.*`；`tests/checkpoints/C44_gfz_space_weather.test.ts`、`tests/checkpoints/C76_space_weather*.test.ts`、`tests/checkpoints/C105_entry_space_weather*.rs`（只改太空天氣來源與數值的檢查）；`data/reports/*.json`（只能在獨立 commit 用既有工具重產） | 每個單日值與 81 日平均都能由存檔的 GFZ 列逐日重算；Flight 15 的 81 天全部是觀測值；反例（少一天、混入預報日、誤用 1 AU 校正值時測試失敗）；不含太陽黑子數；Flight 15 的旗標已移除；C73、C86 通過；CI 全綠 | 待前置合併 |  |  |
