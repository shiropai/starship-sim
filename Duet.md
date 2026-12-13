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
| D-05 | C102 | 太空級 GNSS 收尾：寫稽核測試，證明 `data/sensors.yaml` 每筆 GNSS／導航感測器的 GNSS 參數（更新率、位置與速度精度、冷啟動、可用速度與高度）都出自同一份文件（G-06 的 L3Harris TruTrak-M HDA 規格書），且標 analog 與相似性理由；OEM729 不再被任何感測器引用；σ 敏感度（G-06 整合時留下）：導航誤差 σ 取規格書上下限時，C79 動壓預算與 EKF NEES 的變化，只報告；**監督 12/11 補充**：報告與 C30 的模型限制要寫明，若規格書的 20 m 是 1σ，EKF 目前的設定就過度自信 | 新增 `tests/checkpoints/C102_*.rs` 或 `C102_*.test.ts`、`data/reports/c102_gnss_sensitivity.json`、`tools/c102_gnss_sensitivity.*`；`core/Cargo.toml`（檔尾新增 `[[test]]`）；`data/sensors.yaml` 只限 GNSS 感測器的 `source`／`basis` 文字修正 | 把任一參數改成另一份文件或刪掉 analog 標註時稽核測試會失敗；OEM729 引用為 0；敏感度報告由工具重新產生且 CI 檢查一致；CI 全綠 | 通過 | [PR #11](https://github.com/shiropai/starship-sim/pull/11)（09da097，已轉正式）：D-07 合併後 C86 不再擋下；GNSS 單一文件稽核（L3Harris TruTrak-M HDA L31349，OEM729 引用 0 次，10 個反例）與 σ 三種讀法（a/2、a/√3、a）的只報告敏感度；sensors.yaml 未修改（4 筆導航感測器已符合）；已合併最新 main；CI 四項全綠 | 通過（09da097，CI 全綠）。見 docs/duet-review/D-05-review-3.md |
| D-06 | C113 第 1 部分 | 邊界測試（不新增依賴，用表格驅動的 NaN、±Inf、0、極大值、負質量與負時間步）：`core/src/gnc/` 的公開 API（ascent、ekf、entry、entry3d）、`core/src/physics/rigid_body.rs`、`core/src/fluid/` 的公開函式。遇到非法輸入會 panic、回傳 NaN 或默默接受的，改成回傳錯誤；不改合法輸入下的數值結果 | 上述目錄與檔案；新增 `tests/checkpoints/C113_*.rs`；`core/Cargo.toml`（檔尾新增 `[[test]]`）；`data/code_constants.yaml`（只新增本次引入的常數） | 每個公開 API 對每類非法輸入都有測試並回傳錯誤；既有 C20、C21、C22、C30、C49、C50、C88 測試數值不變且通過；CI 全綠 | 通過 | [PR #12](https://github.com/shiropai/starship-sim/pull/12)：gnc（ascent、ekf、entry、entry3d）、rigid_body、fluid（pipe、settling、slosh）的公開函式加 `try_*` 版本回傳 `Result<_, InputError>`，原函式保留（範圍外呼叫者多，比照 tank.rs 的 try_step_open）；合法輸入逐位元不變。待監督裁定：並存 `try_*` 的設計，以及原函式的兩個行為例外 | 通過（6b11156，CI 全綠）：同意 try_* 設計；C113 不可憑此打勾，需後續派工切換呼叫端並收起原函式。見 docs/duet-review/D-06-review-1.md |
| D-07 | C56 測試基礎設施（解開 D-05） | `tests/checkpoints/C86_flagged_values.test.ts` 第 77 行與 `tests/checkpoints/C73_first_principle.test.ts` 第 59 行用 `f.slice(0, 3)` 取 checkpoint 編號，三位數編號（C102、C104、C113、C129 等）會被截成兩位數。改成解析完整編號（例如 `f.match(/^C\d+/)?.[0]`），並全 repo 搜尋同類寫法（tests、tools、web/src）一併列出；在這兩個測試內各加一個反例：`C102_x.rs` 必須對到 C102 而不是 C10 | `tests/checkpoints/C86_flagged_values.test.ts`、`tests/checkpoints/C73_first_principle.test.ts`；搜尋到的其他同類寫法只列在 PR 說明，不改 | 兩個測試對三位數編號判定正確並有反例；既有判定結果對兩位數編號不變；CI 全綠 | 通過 | [PR #13](https://github.com/shiropai/starship-sim/pull/13)（24147c6）：C86、C73 改用 `checkpointId(f) = f.match(/^C\d+/)` 取完整編號；另修同一錯誤的列比對（讀 CHECKPOINTS.md 時只比對兩位數編號，改成任意位數）（否則 C1xx 狀態查不到、pending 常數檢查對 C1xx 永遠放行）；判定邏輯未改；反例：改回 slice(0,3) 或 C\d\d 時新測試失敗；把 D-05 的 C102 測試暫放進分支時 C86、C73 通過；CI 四項全綠 | 通過（24147c6，CI 全綠）。見 docs/duet-review/D-07-review-1.md |
| D-08 | C113 第 2 部分 | 邊界測試（同 D-06 做法，不新增依賴，表格驅動 NaN、±Inf、0、極大值、負值）：`core/src/env/us1976.rs`、`core/src/env/nrlmsise00/`、`core/src/env/dispersion.rs` 的公開函式（高度、緯度、日期、F10.7、Ap 超出模型定義域時回傳錯誤，定義域依各模型原始文件，附頁碼）、`core/src/tower/` 的公開 API。沿用 D-06 的 `try_*` 並存做法，等監督對 D-06 的裁定；裁定若不同，照裁定改 | 上述檔案；新增 `tests/checkpoints/C113_*.rs`（檔名與 D-06 不同）；`core/Cargo.toml`（檔尾新增 `[[test]]`）；`data/code_constants.yaml`（只新增本次引入的常數） | 每個公開 API 對每類非法輸入都有測試並回傳錯誤；定義域邊界附來源；C09、C10、C59、C76、C32、C90 既有測試數值不變且通過；CI 全綠 | 通過 | [PR #15](https://github.com/shiropai/starship-sim/pull/15)（696b01e）：us1976、nrlmsise00、dispersion、tower::supervisor 加 `try_*`（沿用 `gnc::check::InputError`），定義域附來源頁碼（US1976 −5～86 km、TM-2008-215633 表範圍、GTD7 年中日 1～366）；故障起始 +∞ 合法（C32、C90 用來表示無故障）；原函式兩處改動：`sigma_rel` NaN 回傳 None、`closing_time` 迴圈抽成私有函式（panic 訊息不變）；CI 四項全綠 | 通過（696b01e，CI 全綠）；次要：env/tower 依賴 gnc::check，統一錯誤型別時處理。見 docs/duet-review/D-08-review-1.md |
| D-09 | C98 | Starbase 大氣與風資料入庫：NOAA IGRA v2 測站 USM00072250（Brownsville）探空、MERRA-2 或 ERA5 的發射場格點、HWM14、MIL-HDBK-1797 的亂流頻譜參數。原始大檔不進 git，用以網址、版本、SHA-256 釘住的下載工具（同 Blender 做法）；入庫的是精簡後的統計（各高度風速與方向分布、溫度與密度散布）與重算腳本。每個資料集附版本、下載日期、授權與引用格式。**監督審查 1 裁定（12/11）**：門檻不改。先 (c) 查明原因：下載 IGRA derived-por 的本站資料（約 170 MB，不進 git，釘 SHA-256），檢查品管旗標與 derived 產品能否完全重現 NCEI 月平均；查不出才 (b)：測試 2 改只報告，標「未解釋的系統差」並寫出差值。HWM14 先查 PyPI 上官方或論文作者發布的套件（確認作者與授權）；MIL-HDBK-1797 查不到就維持【找不到】；**再分析資料決定（12/11，Nicholas 授權協調端決定）**：用 ERA5（Copernicus CDS，0.25°、逐時），不用 MERRA-2。Duet 不持有帳號或金鑰，所以 ERA5 不在本派工下載：由製作端在 Nicholas 的 Mac 上用他的 CDS 金鑰執行下載（金鑰絕不進 git）。Duet 可以寫 `tools/c98_era5.*` 下載與精簡腳本（請求參數、格點、時段、輸出 SHA-256 寫進腳本，金鑰從 `~/.cdsapirc` 讀，不得寫進任何檔案），本派工的測試不依賴 ERA5 資料 | 新增 `data/atmosphere/starbase/`、`tools/c98_*`、`tests/checkpoints/C98_*.test.ts` 或 `C98_*.rs`、`data/reports/c98_*.json`；`core/Cargo.toml`（檔尾新增 `[[test]]`）；`tests/support/data_audit.ts`（只在 `DATA_FILES` 加入新資料檔） | 散布統計可由工具從原始資料重算並和入庫值一致；每個資料集有版本、下載日期與授權；C73 稽核通過；CI 全綠。製作端需先把 C98 改「進行中」 | 通過 | [PR #14](https://github.com/shiropai/starship-sim/pull/14)（b6338eb，已轉正式）：IGRA v2.2 USM00072250 2006–2025 年 14 774 次探空統計入庫；**依監督審查 1**：(c) 下載 derived-por（SHA-256 釘住）並逐一試品管旗標與跨月邊界，找不到能完全重現 NCEI 月平均的規則，改採 (b)：門檻不變、改只報告並標「未解釋的系統差」，差值寫進 data/reports/c98_ncei_comparison.json；`tools/c98_era5.*` 未寫（CDS 官方文件從 Duet 環境連不到，請求欄位無法對照），建議移給製作端；CI 四項全綠 | 通過，帶「未解釋的系統差」（b6338eb，CI 全綠）：(c) 查無可重現規則，(b) 只報告且測試鎖住數字與旗標。見 docs/duet-review/D-09-review-2.md |
| D-10 | C113 第 1 部分收尾 | **D-06（PR #12）合併後才開始。** 把 D-06 新增的 `try_*` 變成唯一的公開入口：`core/src/bench.rs`、`core/src/physics/contact.rs`、`core/src/physics/rk4.rs` 與所有測試裡對 gnc（ascent、ekf、entry、entry3d）、rigid_body、fluid（pipe、settling、slosh）原函式的呼叫改用 `try_*` 並處理錯誤；原函式改 `pub(crate)` 或刪除。合法輸入結果逐位元不變。**監督審查 1 補充（12/11）**：rk4.rs、contact.rs、bench.rs 的內部呼叫本派工不改（移到 D-15）；另在 crate 內補 C88 Cholesky 防護的覆蓋：用原本的 `update_position` 直接餵 σ_r = 0 與 P 為 NaN 兩個案例，斷言防護回傳 false 且狀態不變 | `core/src/bench.rs`、`core/src/physics/contact.rs`、`core/src/physics/rk4.rs`、`core/src/gnc/`、`core/src/physics/rigid_body.rs`、`core/src/fluid/`、`core/src/lib.rs`（只改 wasm 匯出處的呼叫）、`tests/checkpoints/` 中呼叫這些函式的測試檔（只改呼叫方式，不改斷言與門檻）；（12/11 規格端擴充，回覆 PR #16 問題 1、3）`core/src/physics/mod.rs`（只把第 8 行重新匯出的 `derivative` 換成 `try_derivative`）；新增 `core/src/gnc/c113_unchecked.rs`（只放 `#[cfg(test)]` 測試，D-06 的第 2、4 項原封搬入） | crate 外不能再呼叫未檢查的原函式（編譯期保證）；所有既有測試數值不變且通過；CI 全綠；physics/mod.rs 第 8 行改好、Cholesky 兩案例補上後轉正式 PR | 通過 | [PR #16](https://github.com/shiropai/starship-sim/pull/16)（ebed457，已轉正式）：依審查 1 改 physics/mod.rs 第 8 行（`derivative` 也改 pub(crate)，共 45 個原函式收起），補 C88 Cholesky 兩個案例的 crate 內測試；問題 2 依裁定移到 D-15；22 個測試檔改呼叫 `try_*`，斷言字面不變；CI 四項全綠 | 審查 2 通過（ebed457，CI 綠）：Cholesky 防護反例測試與 pub(crate) 均已做；C113 仍待 D-15。見 docs/duet-review/D-10-review-2.md；合併等 Nicholas 同意 |
| D-11 | C113 第 3 部分 | 邊界測試（同 D-06 做法：不新增依賴，表格驅動 NaN、±Inf、0、極大值、負值與負時間步）：`core/src/thermo/conduction.rs`、`core/src/thermo/tank.rs`、`core/src/sensors.rs`、`core/src/vehicle/`、`core/src/math.rs` 的公開函式。非法輸入回傳錯誤（新增 `try_*`，錯誤型別與命名沿用 D-06），合法輸入結果逐位元不變。列出檔案內的呼叫端一併改用 `try_*`；`core/src/lib.rs` 的 wasm 匯出只能在 D-10 合併並 rebase 後才改，否則在 PR 說明列出、留給收尾。不碰 `thermo/stagnation.rs`（C76、C108）、aero（C107）、raptor（C99）、env 與 tower（D-01、D-08）、gnc、physics、fluid（D-10） | `core/src/thermo/conduction.rs`、`core/src/thermo/tank.rs`、`core/src/sensors.rs`、`core/src/vehicle/`、`core/src/math.rs`；新增 `core/src/thermo/check.rs`（若需要；`core/src/thermo/mod.rs` 只加一行 `mod` 宣告）；新增 `tests/checkpoints/C113_*.rs`（檔名與 D-06、D-08 不同）；`core/Cargo.toml`（檔尾新增 `[[test]]`）；`data/code_constants.yaml`（只新增本次引入的常數）；D-10 合併後另可改 `core/src/lib.rs`（只改這些模組的 wasm 匯出呼叫） | 列出模組的每個公開函式都有非法輸入測試，且回傳錯誤（不 panic、不回傳 NaN）；既有測試數值不變且通過；CI 全綠 | 通過 | [PR #18](https://github.com/shiropai/starship-sim/pull/18)（c03a28c）：conduction、tank、sensors、math、vehicle/staging 加 `try_*`（沿用 `gnc::InputError`；`TankError` 加 `Input` 變體；sensors 抽出共用的 `due_index`），合法輸入逐位元相同；新增 C113_thermo_sensor_vehicle_checks.rs（4 個表格驅動測試）；沒有新物理常數；CI 四項全綠 | 通過（c03a28c，CI 全綠）；次要：慣性張量的對稱、半正定與三角不等式，統一錯誤型別；C113 仍待 D-15。見 docs/duet-review/D-11-review-1.md |
| D-12 | C101 | 氣動類比資料入庫（只負責資料；係數表與模型屬 C107，由製作端做）：稀薄流用 Shuttle、X-38、Orion 的 DSMC 橋接論文；上升段用 Ares I、SLS 的公開風洞或 CFD 數據。每筆附來源（網址、頁碼、圖表編號）、相似性理由（外形、馬赫數、Kn、Re 範圍）與適用範圍，標 analog。先讀 main 上已整合的 Gemini G-05 資料（C107 第 1 部分的 Shuttle 橋接），重複的條目引用既有來源 id，不另抄一份。讀不到原文的來源標 `primary_cited_not_yet_read`，不得填數字 | 新增 `data/aero_analogs.yaml`、`data/reference/aero_analogs/`（數位化表格與擷取紀錄）、`tests/checkpoints/C101_*.test.ts`；`tests/support/data_audit.ts`（只在 `DATA_FILES` 加入新資料檔；其他派工也會加，衝突時 rebase 保留全部） | 稽核測試：每個來源附頁碼與相似性理由；每個數值有 kind 與來源 id；數位化的點附量測不確定度；不改 `core/src/aero/` 與 C107 使用的任何檔案；CI 全綠 | 通過 | [PR #17](https://github.com/shiropai/starship-sim/pull/17)（5109d08）：新增 data/aero_analogs.yaml，13 個類比條目（稀薄流 Shuttle、Orion、X-38；上升段 Ares I-X、Ares I、SLS），每條附來源、圖號、頁碼、相似性理由；G-05 既有條目用 `existing` 指回不重抄；新數值只有 BLM1994 Fig. 11 的 10 點與 Ares I-X Fig. 15 的峰值馬赫數（附數位化紀錄與不確定度）；SLS 只入庫試驗範圍；不碰 core/src/aero 與 C107 檔案；CI 四項全綠 | 通過（5109d08，CI 全綠）；交 C107：Fig. 11 在 Kn=1e-4 與 C107 差 1.9%，先查端點值出處。見 docs/duet-review/D-12-review-1.md |
| D-13 | C108 第 1 部分 | 再入加熱關聯式的獨立模組（不接進再入模擬；接線屬 C76，由製作端做）：層流到紊流轉捩（Berry & Horvath 的 Reθ/Me 準則，以 Shuttle 飛試數據為依據）、激波層輻射加熱（Tauber–Sutton 關聯式與其地球大氣係數表）、催化壁修正（含原 C103 的資料；表面復合效率取公開 TPS 材料數據）。每個係數附出處頁碼，寫進 code_constants.yaml。測試與 NASA 公開飛試或電弧風洞數據比對（例如 Shuttle 的邊界層轉捩飛試、FIRE II、Apollo 4），容差依數據本身的不確定度訂並寫明出處。Gemini G-08 的來源清單若已交付，先讀。讀不到原文的來源標 `primary_cited_not_yet_read`，不得填數字 | 新增 `core/src/thermo/transition.rs`、`core/src/thermo/radiation.rs`、`core/src/thermo/catalytic.rs`；`core/src/thermo/mod.rs`（只加 `pub mod` 行）；新增 `tests/checkpoints/C108_*.rs`、`data/reference/c108/`（比對用數位化數據與擷取紀錄）；`core/Cargo.toml`（檔尾新增 `[[test]]`）；`data/code_constants.yaml`（只新增本模組常數） | 三個關聯式各與至少一組公開飛試或電弧風洞數據比對，並落在寫明來源的容差內；非法輸入回傳錯誤；PR 說明寫明 C108 打勾仍要等 C76 接線；CI 全綠 | 通過 | [PR #19](https://github.com/shiropai/starship-sim/pull/19)（61a292c，已轉正式）：依審查 1，輻射移到 D-28，本 PR 只含轉捩（Berry & Horvath，Fig. 9 飛試 7 點）與催化壁（Stewart TM-110383）；說明寫明 C108 打勾還要等 C76 接線、催化壁實測比對、Goulard 式一手確認與輻射第 2 部分；CI 四項全綠 | 審查 2 通過（61a292c，CI 綠），依審查 1 裁定。見 docs/duet-review/D-13-review-2.md；合併等 Nicholas 同意 |
| D-14 | C80 | **12/12 放行（D-04 已合併；監督第四輪建議）。先完成 D-10；本 PR 動到 D-10 也改過的 C80_reorientation.rs，D-10 合併後立即 rebase，保留 D-10 的呼叫方式。** 把 C80（流體與熱）的測試改成能因壞物理失敗，做法同 D-02、D-04：死碼斷言（永遠成立或永遠不執行的分支）刪除或改成真正的斷言；單行公式自驗改與獨立參考值比對（NASA TN D-2267 的臨界 Bond 數、NASA SP-125 的管流、NIST 物性表值，附頁碼） | `tests/checkpoints/C80_reorientation.rs`（只改斷言與參考值，不改門檻的來源）；新增 `data/reference/c80/` | 每個改寫的斷言都附反例（故意改壞公式時測試會失敗），在 PR 說明列出；CI 全綠 | 已派發 |  |  |
| D-15 | C92 | **D-01（PR #9）、D-10（PR #16）與 D-11 合併後才開始。** 積分器：bench 與 determinism 在 RK4 的每個子步內求外力（不再整步凍結）；空速扣除隨地球自轉的大氣速度（ω 用 D-01 的 `env/earth.rs`）；全專案的地球半徑統一引用 `env/earth.rs`；四元數每步正規化；接觸改成掠擦偵測（子步內穿越也要抓到，只改偵測，不改接觸力模型，那屬 C128）；**另含 D-10 問題 2（監督 D-10 審查 1 裁定 (b)）**：`rk4_step` 與 `plane_contact` 本身改成回傳 `Result`（不加並存版本），bench.rs、determinism.rs、staging.rs 等 crate 內呼叫端改用 `try_*` 並把錯誤往上傳，經 `lib.rs` 的 wasm 匯出變成 JS 例外，再由 D-03 已完成的 Worker 錯誤路徑送到主執行緒；Worker 端若需要改程式，在 PR 提問，不自行擴大範圍。完成後 C113 第 1 部分才可打勾 | `core/src/bench.rs`、`core/src/determinism.rs`、`core/src/physics/rk4.rs`、`core/src/physics/rigid_body.rs`、`core/src/physics/contact.rs`（只改偵測）、`core/src/env/constants.rs`（只刪除或改指向 earth.rs 的重複半徑）、`core/src/vehicle/staging.rs`、`core/src/lib.rs`（兩者只改錯誤傳遞）；新增 `tests/checkpoints/C92_*.rs`；`core/Cargo.toml`（檔尾新增 `[[test]]`） | RK4 收斂階數為 4（同一軌跡三種步長的 Richardson 階數；依監督裁定 14，只在誤差高於捨入下限 100 倍的步長組檢查）；四元數範數漂移 ≤ 1e−12；既有守恆測試（C05、C60）仍通過；任何既有數值改變要在 PR 說明列出原因與幅度；CI 全綠；非法狀態進入 `rk4_step`、`plane_contact` 時回傳錯誤並在主執行緒收到（測試涵蓋 Rust 端回傳 Err 與 wasm 匯出拋出例外） | 待前置合併 |  |  |
| D-16 | C105 第 1 部分 | **12/12 放行（D-08 已合併）；風場與亂流拆到 D-18。** 大氣與風（含原 C76 第 6 部分）：US1976 在 86 km 的密度與導數連續（依 US1976 原文的幾何與位勢高度換算，附頁碼）；黏度用 Sutherland 公式、平均自由程用 US1976 公式；「真值大氣」（模擬用，含散布；風在 D-18 加入）與「飛控名目大氣」（導引用）分開（審查 14 R14-2）；發射日期與太陽活動指數從設定讀取，不寫死 | `core/src/env/us1976.rs`、`core/src/env/nrlmsise00/mod.rs`（只改輸入介面）、`core/src/env/dispersion.rs`；新增 `tests/checkpoints/C105_*.rs`；`core/Cargo.toml`（檔尾新增 `[[test]]`）；`data/code_constants.yaml`（只新增本次引入的常數） | 86 km 兩側密度與導數連續（差值在浮點捨入等級，門檻寫明推導）；真值與名目大氣可分開設定；既有大氣測試（C09、C59）仍通過；CI 全綠 | 通過 | [PR #20](https://github.com/shiropai/starship-sim/pull/20)（abe65d3）：80–86 km 用 Earth-GRAM 的 cos² 淡入淡出把 US1976 接到 NRLMSISE-00（兩端值與一階導數連續，80 km 以下與 86 km 以上逐位元不變）；Sutherland（US1976 式 51）與平均自由程（式 47）；`TrueAtmosphere` 與 `NominalAtmosphere` 分開；`SpaceWeather` 與發射場經緯度從設定傳入，地方太陽時依官方 Fortran 定義；風場未碰；CI 四項全綠 | 審查 1 通過（abe65d3，CI 綠）；90 km 以上散布與 entry.rs 寫死的 NRLMSISE 輸入交 D-18／C76。見 docs/duet-review/D-16-review-1.md；合併等 Nicholas 同意 |
| D-17 | C137 | **12/12 放行（D-05、D-11 已通過；監督第四輪建議）。先完成 D-10；ekf.rs 也在 D-10，D-10 合併後立即 rebase。** EKF 與感測器誤差：EKF 加入姿態、陀螺偏差與加速度計偏差狀態；電漿黑障期間 GNSS 不可用（黑障時段要有來源：公開直播的訊號中斷時段或文獻，附時間戳）；感測器偏差、隨機游走、延遲與量化取自 `data/sensors.yaml`（已補依據的值，未補的標 unverified 不可用）；GNSS 雜訊依 D-05 的結論設定（若 20 m 是 1σ，不得過度自信）；感測器→EKF→導引→飛控→致動器飽和的耦合測試 | `core/src/gnc/ekf.rs`、`core/src/sensors.rs`；新增 `tests/checkpoints/C137_*.rs`、`data/reports/c137_*.json`；`core/Cargo.toml`（檔尾新增 `[[test]]`） | NEES 在模型失配下仍可判定（卡方信賴區間，寫明自由度、機率與出處）；黑障期間協方差增長且不發散；既有 C30 測試仍通過或在 PR 說明逐條說明改變原因；CI 全綠 | 已派發 |  |  |
| D-18 | C105 第 2 部分 | **12/12 放行（前置 PR 已合併）。** 風場與亂流：亂流頻譜用 MIL-HDBK-1797 的 Dryden 或 von Kármán 形式；該文件讀不到時（D-09 標【找不到】），改用可讀的一手替代來源（例如 MIL-F-8785C 或 NASA 技術報告，附頁碼），仍找不到就維持 unverified。平均風剖面與散布取自 D-09 入庫的 IGRA 統計（之後的 ERA5 由製作端補）。真值大氣加入風，飛控名目大氣不含。HWM14 若 D-09 找到官方或作者發布的套件，就接入高層風。**D-09 的 IGRA 統計帶「未解釋的系統差」旗標（監督 D-09 審查 2）**，用到它的輸出與 C105 打勾都要帶這個旗標 | 新增 `core/src/env/wind.rs`；`core/src/env/mod.rs`（只加一行 `pub mod wind;`）；`core/src/env/dispersion.rs`（只加風的散布）；新增 `tests/checkpoints/C105_wind_*.rs`；`core/Cargo.toml`（檔尾新增 `[[test]]`）；`data/code_constants.yaml`（只新增本次引入的常數） | 亂流頻譜與所引公式一致（頻帶與容差寫明）；平均風剖面可由入庫統計重算；同種子逐位元重現；CI 全綠 | 已派發 |  |  |
| D-19 | C129 第 3 部分 | 靜態 DOM E2E 改列介面測試：外部稽核（docs/reviews/external-audit-2026-12-05.md 第 185–186 行）列出的只驗靜態 DOM 的 Playwright 測試中，C58、C82、C83、C86 四個（C45 屬 Raptor 區，不在本派工）。每個檔案：(1) 測試標題與檔頭註解標明「介面測試（不驗物理）」；(2) 能做到的話，改成驗證畫面上的值來自模擬狀態或資料檔（例如改變輸入或時間後數字跟著變，或與資料檔的值逐一比對），不再只比對寫死的文字；做不到的保留為介面測試，在 PR 說明逐檔說明原因。在 PR 說明寫出建議給製作端的 CHECKPOINTS.md 文字（Duet 不改 CHECKPOINTS.md） | `tests/checkpoints/C58_assumptions.e2e.ts`、`tests/checkpoints/C82_model_adjustments.e2e.ts`、`tests/checkpoints/C83_config_selector.e2e.ts`、`tests/checkpoints/C86_flagged_values.e2e.ts` | 每個改成動態驗證的測試都附反例（故意讓畫面顯示錯的值或不更新時會失敗），在 PR 說明列出；CI 全綠 | 通過 | [PR #21](https://github.com/shiropai/starship-sim/pull/21)（927f6fb）：C58、C82、C83、C86 的 E2E 標明「介面測試（不驗物理）」，四個都改成動態驗證（`problems()` 逐項比對資料檔或執行中的模擬核心，真實頁面回傳空清單，故意弄錯一項時必須回報）；只改測試；CI 四項全綠 | 審查 1 通過（927f6fb，CI 綠）；C45 另派、標籤表兩份待統一。見 docs/duet-review/D-19-review-1.md；合併等 Nicholas 同意 |
| D-20 | C126 第 1 部分 | Starbase 地形與地球外觀的資料管線（只做資料與工具，不做渲染；渲染、相機與 3D 整合由製作端在 C72 之後做）。依規格 C126 列：Copernicus GLO-30 DEM 取 Starbase 周邊圖塊（AWS 公開資料桶）；EGM2008 高度換算成 WGS84 橢球高；DSM 早於發射台，結構物要遮罩；由柵格 geotransform 讀出的網格與 C96 座標的對齊門檻照規格 C126 列；BMNG 用釘住網址與 SHA-256 的下載腳本。只當外觀，不當物理輸入。大檔不進 git。每個資料集附網址、版本、下載日期與授權條款，授權未確認者標「待查證」、不得提交資料（Gemini G-13 交件後交叉核對）。GEBCO 與 Black Marble 授權未定，不做 | 新增 `tools/c126_*`、`data/reference/c126/`（只放中繼資料、SHA-256 與小型精簡結果）、`tests/checkpoints/C126_*.test.ts` 或 `C126_*.rs`；`core/Cargo.toml`（檔尾新增 `[[test]]`） | 下載腳本可重現（SHA-256 一致）；對齊門檻依規格 C126 列通過；高度基準換算與至少一個獨立參考點比對（公開的大地基準點或 EGM2008 官方測試值，附出處）；每個資料集有授權欄；CI 不下載大檔，只用已入庫的精簡結果與 SHA-256 檢查；CI 全綠 | Duet 完成 | [PR #26](https://github.com/shiropai/starship-sim/pull/26)（a4d1c9e，已轉正式，依監督 D-20 審查 1 裁定處理）：GLO-30 地形窗、EGM2008 換算、結構物遮罩、釘住 SHA-256 的下載腳本；CI 四項全綠 | 審查 1 裁定：(1) −0.406 m 偏移由引用常數算出零階項且差 ≤0.03 m 才標【推導】，否則標未解釋系統差；絕對值檢查待 NGA 測試值；(2) egm2008_check.json 授權待查證前不入庫，測試缺檔時報告略過。照做、轉正式、CI 綠即通過。見 docs/duet-review/D-20-review-1.md |
| D-21 | C100（資料查證） | entry.yaml 17 個佔位值的來源查證（只做資料，不改 `data/entry.yaml`、不改程式；整合屬 C76，由製作端做）：逐一列出 entry.yaml 的佔位值，每個找公開一手來源（NASA、FAA、論文）或同級類比（標 analog 與相似性理由）。讀不到原文的標 `primary_cited_not_yet_read`、不填數字；找不到就維持 unverified 並寫搜尋紀錄。Gemini G-07 交件後兩份交叉核對 | 新增 `data/reference/c100/`（候選值、來源、頁碼、搜尋紀錄）、`tests/checkpoints/C100_*.test.ts` | 稽核測試：17 個佔位值每個都有一筆查證紀錄；有數字的附來源與頁碼；不改 entry.yaml 與程式；CI 全綠 | 通過 | [PR #24](https://github.com/shiropai/starship-sim/pull/24)（37c4b1a）：entry.yaml 現有 16 個佔位值，第 17 個 `limits.heat_flux` 已被 C95 移除（標 removed）；結果 3 個推導、3 個同檔已有來源、2 個已被取代、9 個找不到（附搜尋紀錄）；引用原文都已讀並記頁碼與 SHA-256；不改 entry.yaml 與程式；G-07 交叉核對待交件；CI 四項全綠 | 審查 1 通過（37c4b1a，CI 綠）；C76 須核對參考面積 468 m² 與係數正規化面積、壁溫不可取熱壁上限。見 docs/duet-review/D-21-review-1.md；合併等 Nicholas 同意 |
| D-22 | C79、C140（資料查證） | 感測器規格查證（只做資料，不改 `data/sensors.yaml`；整合在 D-23）：sensors.yaml 中尚未補依據的每個感測器（C79），以及 C140 的其餘規格（單一航太級 IMU 規格書、熱電偶與液位計、SLS／Orion／Shuttle 儀器的 search_log），各找同級真實航太硬體的公開規格表，標「同級真實硬體」，不宣稱 SpaceX 使用。GNSS 已由 D-05 完成，不重做；塔臂運動學屬 C77，不含。Gemini G-10 交件後交叉核對 | 新增 `data/reference/sensors/`、`tests/checkpoints/C140_*.test.ts` | 稽核測試：每個尚未補依據的感測器都有查證紀錄；有數字的附規格表網址與頁碼；不改 sensors.yaml；CI 全綠 | 通過 | [PR #25](https://github.com/shiropai/starship-sim/pull/25)（ed9c906）：sensors.yaml 未補依據的 9 個參數逐筆查證（例：液位計與翼面角度取樣率 unverified；動壓 10 Hz 與 0 Pa 為推導）與 C140 其餘規格的查證紀錄，全部標「同級真實硬體」；不改 sensors.yaml（寫入屬 D-23）；CI 四項全綠 | 審查 1 通過（ed9c906，CI 綠）；動壓 σ 在 D-23 須合成風與密度誤差。見 docs/duet-review/D-22-review-1.md；合併等 Nicholas 同意 |
| D-23 | C79 整合 | **12/12 放行（前置 PR 已合併）。** 把 D-22 的查證結果寫進 `data/sensors.yaml`（每筆 source／basis，標 analog「同級真實硬體」）；找不到的標 unverified，程式不得讀取；C53、C54 的測試依新值重新通過（只改參考值，不改門檻來源）。**監督 D-22 審查 1 附註**：HG1700-AG58 是單一規格書 IMU 候選，由本派工決定是否採用；動壓 σ 依審查 13 R13-1 要再合成風（ρvΔw）與密度模型誤差，D-22 的 80.4 Pa 只是感測器本身，不可當總誤差；Gemini G-10 若已交件，不一致的項目先列出 | `data/sensors.yaml`、`tests/checkpoints/C53_sensor_catalog.test.ts`、`tests/checkpoints/C54_sensor_model.rs`（只改參考值）、`tests/checkpoints/C79_*`、`tests/checkpoints/C140_*` | 每個感測器參數附規格表來源；C53、C54 通過；sensors.yaml 沒有佔位值被程式讀取；CI 全綠 | 已派發 |  |  |
| D-24 | C113 收尾（錯誤型別統一） | **12/12 放行（前置 PR 已合併）。** 把 `InputError` 與檢查函式從 `core/src/gnc/check.rs` 移到 crate 層的 `core/src/check.rs`（監督 D-08 審查的次要事項：env、tower、thermo、sensors、vehicle 不應依賴 gnc）；`fluid/check.rs` 重複的部分合併；所有引用只改 `use` 路徑；行為與錯誤訊息不變。與 D-15 同時進行時，後合併者 rebase | 新增 `core/src/check.rs`；`core/src/lib.rs`（只加模組宣告）；`core/src/gnc/check.rs`、`core/src/gnc/mod.rs`、`core/src/fluid/check.rs`、`core/src/fluid/mod.rs`；其他引用 `gnc::check` 或 `gnc::InputError` 的 `core/src/` 檔案與測試（只改 `use` 路徑） | 編譯通過；所有測試數值與錯誤訊息不變；`core/src/` 中 gnc 以外的模組不再引用 `gnc::check`；CI 全綠 | 已派發 |  |  |
| D-25 | C132 第 1 部分 | **12/12 放行（前置 PR 已合併）。** TPS 傳導獨立模組（不接進再入模擬）：溫變物性（Shuttle LI-900 瓦與 RCG 塗層等公開 NASA 數據，標 analog「同級材料」；Starship 瓦材未公開）；表面輻射冷卻耦合（q = εσT⁴，ε 附來源）；多層結構（瓦、應變隔離墊、結構鋼）；熱滲入低溫貯箱壁的邊界條件。與公開電弧風洞或飛試的溫度歷程比對 | 新增 `core/src/thermo/tps.rs`；`core/src/thermo/mod.rs`（只加一行 `pub mod`）；`core/src/thermo/conduction.rs`（只加溫變物性所需介面，既有結果逐位元不變）；新增 `tests/checkpoints/C132_*.rs`、`data/reference/c132/`；`core/Cargo.toml`（檔尾新增 `[[test]]`）；`data/code_constants.yaml`（只新增本模組常數） | 能量守恆（門檻由數值誤差推導並寫明）；至少一組公開試驗溫度歷程在寫明來源的容差內；既有 C80、C76 測試不變；PR 說明寫明 C132 打勾還要等 C108 與 C76 接線；CI 全綠 | 已派發 |  |  |
| D-26 | C128 | **D-15 合併後才開始**（D-15 已要求 D-01 先合併）。接觸模型（裁定 22 的 C90b）：移動有限平面或 ECEF 地表、靜摩擦、法向量檢查、分離時不累計能量；含載具偏離模型，C32 中止後「無臂與載具接觸」可用幾何判定（審查 16 R16-2）。摩擦係數用 C77 已入庫的鋼對鋼乾摩擦上下限 0.5、0.97（NASA TN D-5916，analog），兩端都跑，不自選單一值 | `core/src/physics/contact.rs`；新增 `core/src/physics/contact_geometry.rs`；`core/src/physics/mod.rs`（只加一行）；新增 `tests/checkpoints/C128_*.rs`；`core/Cargo.toml`（檔尾新增 `[[test]]`）；`data/code_constants.yaml`（只新增本次引入的常數） | 地表靜置物體相對速度為 0；靜摩擦停在斜坡（臨界角 tan θ = μ 解析解比對）；掠擦被偵測；分離不增加能量；C32 中止後無接觸可由幾何判定；既有 C11 測試仍通過；CI 全綠 | 待前置合併 | | |
| D-27 | C106 | **D-15 合併後才開始。** 剛體與結構：時變質心與慣量（含 −İω 項）、噴射阻尼、TVC 擺動慣性、一階彎曲模態（沒有公開數據的參數標 unverified 或用同級類比，附來源）、POGO（沒有數據只報告） | `core/src/physics/rigid_body.rs`；新增 `core/src/physics/structure.rs`；`core/src/physics/mod.rs`（只加一行）；新增 `tests/checkpoints/C106_*.rs`；`core/Cargo.toml`（檔尾新增 `[[test]]`）；`data/code_constants.yaml`（只新增本次引入的常數） | 變質量下動量與角動量守恆（以公開教科書或 NASA 報告的變質量解析案例比對，附來源）；既有 C07、C08 測試仍通過；CI 全綠 | 待前置合併 | | |
| D-28 | C108 第 2 部分 | 激波層輻射加熱（監督 D-13 審查 1 裁定）：來源優先用 Tauber & Sutton 1991 原文（由 Gemini G-15 設法取得）；拿不到原文，改用 Sutton & Hartung 1990（NASA TM-102652），因為它是掃描文字，表格由 Duet 與 Gemini G-15 各自獨立轉錄，逐格一致才可入庫，附頁碼。只在原文寫的速度適用範圍內使用，範圍外不得外插；若範圍不涵蓋 Starship 近地軌道再入約 7.5 km/s，就回報「超出關聯式範圍」，不得硬算。用 Apollo 4（Ried 1972）或 FIRE II 的飛試數據驗證。另依審查 1 第 2 點，嘗試用 STS-2 到 STS-5 催化效應飛試（NTRS 19840002085）的流場狀態比對 D-13 的催化壁模組；流場資料不足就標【找不到】。不接進再入模擬 | 新增 `core/src/thermo/radiation.rs`；`core/src/thermo/mod.rs`（只加一行 `pub mod`）；新增 `tests/checkpoints/C108_radiation*.rs`、`tests/checkpoints/C108_catalytic_flight*.rs`、`data/reference/c108/`（新檔，不改 D-13 已入庫的檔案）；`core/Cargo.toml`（檔尾新增 `[[test]]`）；`data/code_constants.yaml`（只新增本模組常數） | 轉錄表與 G-15 逐格一致（不一致處列出並回原文確認）；範圍外回傳錯誤或「超出範圍」而不是數值；與至少一組飛試數據比對，落在寫明來源的容差內；PR 說明寫明 C108 打勾還要等 C76 接線；CI 全綠 | 進行中 | [草稿 PR #23](https://github.com/shiropai/starship-sim/pull/23)（b657e93，CI 全綠）：Tauber & Sutton 1991 等 G-15，先用 Sutton & Hartung 1990（TM-102652）表 1–10：624 列逐格轉錄並附頁碼（OCR 起步，全部以 200 dpi 原圖再核，OCR 錯 19 格已改），範圍 30–84 km、8–18 km/s、鼻半徑 0.05–10 m；**等 G-15 的獨立轉錄逐格比對後才轉正式** | 審查 1：計畫符合 D-13 裁定；等 G-15 獨立轉錄逐格一致、轉正式、CI 綠即通過。見 docs/duet-review/D-28-review-1.md |
| D-29 | C101 補充 | 數位化 ARES_A106_UQ2010 的不確定度圖（監督 D-12 審查 1 建議；該圖有絕對刻度），作為上升段氣動係數不確定度的類比：做法同 D-12 的 BLM1994 Fig. 11（軸刻度最小平方校正含旋轉、兩種符號中心模板、不確定度上界、腳本與 PDF 的 SHA-256，原始圖片不入庫）。在 `data/aero_analogs.yaml` 的對應條目加指向新檔的連結；該檔在 D-12（PR #17）合併前先只做新檔，合併後 rebase 再改 | 新增 `data/reference/aero_analogs/ares_a106_*`（數位化結果與擷取紀錄）、`tools/c101_*`（擷取腳本）；`data/aero_analogs.yaml`（只改 ARES_A106_UQ2010 條目）；`tests/checkpoints/C101_*.test.ts`（只新增 A106 的檢查） | 數位化點可由腳本與紀錄重算；每點附量測不確定度；條目標 analog 與相似性理由；不改 core/src/aero 與 C107 檔案；CI 全綠 | 通過 | [PR #22](https://github.com/shiropai/starship-sim/pull/22)（b603294）：數位化 ARES_A106_UQ2010（NTRS 20100036626）圖 19–24 的總不確定度與四個分量對 Mach 0.5–4.5；圖是向量路徑，直接讀繪圖座標；軸校正含旋轉（殘差約滿刻度 1e−4）、兩種中心估計、不確定度上界；CI 四項全綠 | 審查 1 通過（b603294，CI 綠）；小修：測試 (11) 改標回歸檢查、類比只轉移形狀。見 docs/duet-review/D-29-review-1.md；合併等 Nicholas 同意 |
| D-30 | C129 第 4 部分 | C129 剩下的單行公式自驗：C76 的測試裡只和手寫公式比對的項目（例如 `C76_swept_cylinder_heating.rs` 的「實作與手寫公式差 5e−16」），改成和獨立參考值比對（Tauber NASA TP-2914 的表值或圖值、Fay–Riddell 等獨立實作，附頁碼），做法同 D-02、D-04。逐一檢查 C76 的五個測試檔，只有單行自驗的才改 | `tests/checkpoints/C76_*.rs`、`tests/checkpoints/C76_*.test.ts`（只改斷言與參考值，不改門檻來源）；新增 `data/reference/c76/` | 每個改寫的斷言附反例（故意改壞公式時測試會失敗），在 PR 說明列出；不改 `core/src/` 的 C76 程式；CI 全綠 | 已派發 | | |
| D-31 | C113 第 4 部分 | 邊界測試（同 D-06、D-11 做法）：`core/src/thermo/stagnation.rs` 的公開函式加 `try_*`，非法輸入回傳 `InputError`，合法輸入逐位元不變；檔內呼叫端一併改用 `try_*` | `core/src/thermo/stagnation.rs`；新增 `tests/checkpoints/C113_stagnation_checks.rs`；`core/Cargo.toml`（檔尾新增 `[[test]]`） | 每個公開函式都有非法輸入測試且回傳錯誤；既有 C76 測試數值不變且通過；CI 全綠 | Duet 完成 | [PR #28](https://github.com/shiropai/starship-sim/pull/28)（14b8c06）：thermo::stagnation 的 `try_*` 入口（C113 第 4 部分）；CI 四項全綠 |  |
| D-32 | C73 資料清單一致 | 監督 D-12 審查 1：`web/src/data/allData.ts` 的 DATA_DOCS 要和 `tests/support/data_audit.ts` 的 DATA_FILES 一致（目前缺 aero_analogs）。補齊缺的項目，並新增測試：兩份清單的集合相同，缺一項或多一項就失敗 | `web/src/data/allData.ts`（只改 DATA_DOCS）；新增 `tests/lint/data_docs_sync.test.ts` | 兩份清單一致；反例（刪掉一項時測試失敗）；網頁的資料頁照常顯示（既有 E2E 通過）；CI 全綠 | Duet 完成 | [PR #27](https://github.com/shiropai/starship-sim/pull/27)（b3f5e5e）：DATA_DOCS 補上 aero_analogs.yaml，新增與 DATA_FILES 的同步測試；CI 四項全綠 |  |
| D-33 | C55 | **D-17 與 D-23 合併後才開始。** 感測器檢視介面：任選感測器看即時數值與曲線，標示「模擬感測器」；數值來自模擬核心的感測器輸出（含 D-17 的偏差、雜訊、延遲），unverified 的參數不顯示數字而顯示 `--` | `web/src/` 下新增感測器檢視的元件檔（檔名在 PR 列出）與掛載點的最小改動；新增 `tests/checkpoints/C55_*.e2e.ts` | Playwright 逐一選取全部感測器，皆顯示數值或 `--`；數值與模擬核心同一時刻的輸出一致（反例：換掉輸出時測試失敗）；標示「模擬感測器」；CI 全綠 | 待前置合併 | | |
| D-34 | C110 | **D-27 合併後才開始。** 晃動回耦合 6DOF：2D 或多模態晃動（NASA SP-106 的等效擺或彈簧–質量模型，參數附頁碼），晃動力與力矩回饋到剛體；6DOF、變質量與晃動的耦合測試 | `core/src/fluid/slosh.rs`；新增 `core/src/physics/slosh_coupling.rs`；`core/src/physics/mod.rs`（只加一行）；新增 `tests/checkpoints/C110_*.rs`；`core/Cargo.toml`（檔尾新增 `[[test]]`） | 晃動頻率與 NASA SP-106 比對（容差依原文數據散布）；耦合下動量與能量守恆（門檻由數值誤差推導）；既有 C20、C22 測試仍通過；CI 全綠 | 待前置合併 | | |
| D-35 | C112 | **D-01、D-16、D-18 合併後才開始；製作端若要自己做，可收回。** 第一段整合，上升段垂直切片（裁定 22 第 2 點）：L0、6DOF、上升導引接進 `Sim::step`，從 T−60 s 跑到熱分離；設定被讀取，快照擴充；README 照實寫接到哪一段（README 由製作端改，Duet 在 PR 說明附建議文字）；V3（Flight 12–15）上升段初始條件用 `launch_site.pad2_site_*`（unofficial，旗標往下傳），不沿用 Pad 1 座標（程式審查 19 R19-3） | `core/src/lib.rs`、`core/src/vehicle/`、新增 `core/src/sim/`（若需要）、`web/src/sim/` 的快照欄位；新增 `tests/checkpoints/C112_*.rs` 或 `C112_*.test.ts`；`core/Cargo.toml`（檔尾新增 `[[test]]`） | 呼叫計數測試證明每步呼叫各模組；Pad 2 座標與 unofficial 旗標被讀到並傳到快照；物理輸出只報告；CI 全綠 | 待前置合併 | | |
| D-36 | C127 第 1 部分 | 特效中代表物理量的計算（不做渲染，渲染等 C126）：噴流馬赫盤位置與噴流邊界隨環境壓力的變化（公開的欠膨脹噴流實驗關聯式，例如 Crist、Sherman & Glass 1966，附頁碼與適用範圍），由模擬輸出（燃燒室或出口壓力、環境壓力）驅動；範圍外回傳「超出關聯式範圍」，不外插。電漿亮度與結霜高度若找不到可用的一手關聯式，標【找不到】並寫搜尋紀錄。純美術參數不在本派工 | 新增 `core/src/effects/mod.rs`、`core/src/effects/plume.rs`；`core/src/lib.rs`（只加一行 `pub mod effects;`）；新增 `tests/checkpoints/C127_*.rs`、`data/reference/c127/`；`core/Cargo.toml`（檔尾新增 `[[test]]`）；`data/code_constants.yaml`（只新增本模組常數） | 馬赫盤位置與至少一組公開實驗數據比對，落在寫明來源的容差內；範圍外回傳錯誤；非法輸入回傳錯誤；CI 全綠 | 已派發 | | |
| D-37 | C126 第 2 部分 | 環境計算模組（不做渲染，渲染等 C72）：太陽位置用 NREL SPA（Reda & Andreas 2004，NREL/TP-560-34302），以原文附錄的測試案例逐位驗證；Rayleigh 散射截面與光學厚度用公開參考（例如 Bucholtz 1995，附頁碼）；Mie 氣溶膠參數若找不到可讀的一手來源，標【找不到】。只供外觀，不作物理輸入（規格 C126 註 (e)） | 新增 `core/src/env/sun.rs`、`core/src/env/sky.rs`；`core/src/env/mod.rs`（只加兩行 `pub mod`）；新增 `tests/checkpoints/C126_sun_*.rs`；`core/Cargo.toml`（檔尾新增 `[[test]]`）；`data/code_constants.yaml`（只新增本模組常數） | SPA 測試案例的太陽天頂角與方位角符合原文附錄給的值與精度；Rayleigh 光學厚度與參考表值比對（容差依原文）；非法輸入回傳錯誤；CI 全綠 | 已派發 | | |
| D-38 | C129 第 5 部分 | 監督 D-19 審查 1：`tests/checkpoints/C45_full_power_level.e2e.ts` 仍只驗靜態 DOM。做法同 D-19：標明「介面測試（不驗物理）」，改成把畫面上的值逐項和資料檔或執行中的模擬核心比對，並附反例。C45 屬 Raptor 區，只改這個 E2E 檔，不改 Raptor 程式與資料；若製作端的 C99 修改了顯示的值，以 main 為準 rebase | `tests/checkpoints/C45_full_power_level.e2e.ts` | 動態驗證並附反例（故意讓畫面顯示錯的值時會失敗）；CI 全綠 | 已派發 | | |
| D-39 | C105 第 3 部分 | **12/12 放行（前置 PR 已合併）。** 監督 D-16 審查 1：`core/src/gnc/entry.rs` 仍寫死 NRLMSISE 輸入（F10.7、Ap），改讀 D-16 的 `SpaceWeather`；導引用名目大氣，模擬用真值大氣，兩邊各自設定。各飛行日的 F10.7、F10.7A、Ap 要用觀測值，來源附網址與日期（例如 GFZ Potsdam 或 NOAA SWPC 的公開歷史檔）；讀不到就標 unverified、不填數字 | `core/src/gnc/entry.rs`、`core/src/gnc/entry3d.rs`（只改大氣輸入）；新增 `data/reference/space_weather/`；新增 `tests/checkpoints/C105_entry_space_weather*.rs`；`core/Cargo.toml`（檔尾新增 `[[test]]`） | entry.rs 不再有寫死的 F10.7、Ap（測試以 grep 或結構檢查證明）；改設定時結果隨之改變（反例）；每個飛行日的指數附來源；既有 C50、C76 測試仍通過或在 PR 說明逐條說明改變原因；CI 全綠 | 已派發 |  |  |
| D-40 | C97 補充（質量與尺寸查證） | 依 資料查證類通用規則（第七批 R-資料）。vehicle.yaml 中 Raptor 以外仍是 unverified 的四項：Super Heavy Block 2 推進劑質量、Ship V4 高度、Ship Block 2 與 Block 3 乾重。查 FAA 文件、SpaceX 官方頁面與簡報、公開論文；SpaceX 人員公開發言可用但標【非正規】。不改 vehicle.yaml（整合由製作端做） | 新增 `data/reference/mass_properties/`、`tests/lint/mass_properties_sources.test.ts` | 四項各有查證紀錄；有數字者附來源與頁碼或時間戳；CI 全綠 | 已派發 | | |
| D-41 | C77 資料（塔臂參數的非影片來源） | 依 資料查證類通用規則（第七批 R-資料）。tower.yaml 的 13 個 unverified 參數（臂張角、偏航角速度上限、致動延遲、阻尼器、閉合容差、監控逾時與門檻、接近時間、摩擦係數），找影片以外的公開來源：FAA 環境文件（Starbase PEA、KSC LC-39A 與 LC-49 的環境影響文件）、地方與州政府許可文件、USPTO 專利、SpaceX 官方說明。影片逐格量測屬 C77，由製作端做，不在本派工。不改 tower.yaml | 新增 `data/reference/tower/`、`tests/lint/tower_sources.test.ts` | 13 項各有查證紀錄（找不到者附 search_log）；CI 全綠 | 已派發 | | |
| D-42 | C101 補充（未讀原文重試） | 依 資料查證類通用規則（第七批 R-資料）。`data/aero_analogs.yaml` 中 5 個 unverified 條目（shuttle_sin2 的 a1、a2；x38 的 bridge_kn_m；Ares I 與 SLS 官方表的絕對係數）再試一次取得原文（NTRS、AIAA 公開版、DTIC）。讀到原文才填數字；SLS 與 Ares I 若確認因出口管制移除，就記錄該句原文與頁碼並維持 unverified | `data/aero_analogs.yaml`（只改這 5 個條目）；新增 `data/reference/aero_analogs/retry/` | 5 項各有新的查證紀錄；填了數字的附頁碼；既有 C101 測試仍通過；CI 全綠 | 已派發 | | |
| D-43 | C119 資料（飛行事件時間軸） | 依 資料查證類通用規則（第七批 R-資料）。Flight 7 到 Flight 15 每次飛行的實際事件時間（點火、MECO、熱分離、返航點火、助推器著陸或捕捉、SECO、再入、翻轉、濺落或失聯），以 SpaceX 官方飛行頁面與回顧、FAA 聲明為主；計畫時間與實際時間分開；每筆附來源與時間戳。Block 2 與 V3 分開標記 | 新增 `data/reference/flights/`、`tests/lint/flight_timeline.test.ts` | 每次飛行一個檔；每筆事件有來源；計畫與實際分開；CI 全綠 | 已派發 | | |
| D-44 | C117、C139 資料（實際故障目錄） | 依 資料查證類通用規則（第七批 R-資料）。Flight 1 到 Flight 15 的實際異常與故障（引擎熄火、洩漏、火災、失聯、自毀、捕捉中止），每筆附發生時間、子系統、官方調查結論（FAA 結案聲明、SpaceX 調查摘要）與來源。作為故障注入情境的依據，不推測未公開的原因 | 新增 `data/reference/anomalies/`、`tests/lint/anomaly_catalog.test.ts` | 每筆有時間、子系統、來源；官方未公布原因者標「原因未公開」；CI 全綠 | 已派發 | | |
| D-45 | C110 資料（晃動頻率與阻尼數據） | 依 資料查證類通用規則（第七批 R-資料）。數位化 NASA SP-106（Abramson 1966）中圓柱與球底貯箱的晃動頻率參數對液深、阻尼比（含 Miles 公式的試驗比對圖），做法同 D-12 的數位化（軸校正、兩種中心估計、不確定度上界、腳本與 PDF 的 SHA-256，原圖不入庫）。SP-106 從 Duet 環境讀不到時，標【找不到】並寫 search_log，改找其他可讀的 NASA 晃動試驗報告 | 新增 `data/reference/slosh/`、`tools/c110_digitize_*`、`tests/lint/slosh_reference.test.ts` | 數位化點可由腳本重算；每點附不確定度；CI 全綠 | 已派發 | | |
| D-46 | C108 驗證資料（FIRE II 與 Apollo 4 輻射熱流） | 依 資料查證類通用規則（第七批 R-資料）。數位化 FIRE II（NASA 技術報告，例如 TM X-1402 系列）與 Apollo 4（Ried 等 1972）的飛行輻射熱流與總熱流時間歷程，附當時的速度、高度與鼻半徑。做法同 D-12。放在新目錄，不改 D-13、D-28 的檔案；D-28 之後可引用 | 新增 `data/reference/c108_validation/`、`tools/c108_digitize_*`、`tests/lint/c108_validation_data.test.ts` | 數位化點可重算並附不確定度；飛行狀態附頁碼；CI 全綠 | 已派發 | | |
| D-47 | C132 驗證資料（TPS 溫度歷程） | 依 資料查證類通用規則（第七批 R-資料）。收集並數位化太空梭 TPS 的飛行溫度量測（公開的 OEX、DTO 或熱電偶報告）與 LI-900 等瓦材的電弧風洞溫度歷程，附加熱條件與量測位置。只做驗證數據；物性表屬 D-25，不重複 | 新增 `data/reference/tps_validation/`、`tools/c132_digitize_*`、`tests/lint/tps_validation_data.test.ts` | 每組數據附加熱條件與頁碼；數位化點可重算並附不確定度；CI 全綠 | 已派發 | | |
| D-48 | C126 資料（Starbase 外海海況） | 依 資料查證類通用規則（第七批 R-資料）。NOAA NDBC 離 Starbase 最近、資料完整的浮標或岸站（選站理由寫明），取多年波高、週期、波向統計；海浪頻譜形式（例如 JONSWAP）的參數來源附頁碼。只供外觀（規格 C126 註 (e)）。原始檔不進 git，用釘住網址與 SHA-256 的下載腳本 | 新增 `data/reference/sea_state/`、`tools/c126_ndbc_*`、`tests/lint/sea_state.test.ts` | 統計可由腳本重算；資料集附版本、下載日期與使用條款；CI 全綠 | 已派發 | | |
| D-49 | C127 第 2 部分（發射噪音） | 依 程式模組類通用規則（第七批 R-模組）。依 NASA SP-8072（Eldred 1971）的方法計算火箭噴流的總聲壓級與頻譜隨距離的變化，輸入是推力、排氣速度與噴嘴參數（由呼叫端給）。用公開量測值驗證（例如 Saturn V、太空梭的近場量測，或 FAA Starship 環境文件的噪音分析結果，附頁碼），容差取自來源。只供音效，不回饋物理 | 新增 `core/src/acoustics/`（mod.rs、eldred.rs）；`core/src/lib.rs`（只追加一行）；新增 `tests/checkpoints/C127_acoustics*.rs`、`data/reference/acoustics/`；`core/Cargo.toml`（只追加 `[[test]]`）；`data/code_constants.yaml`（只追加） | 與至少一組公開量測比對，落在寫明來源的容差內；非法輸入回傳錯誤；CI 全綠 | 已派發 | | |
| D-50 | C115 第 0 部分（軌道根數工具） | 依 程式模組類通用規則（第七批 R-模組）。位置速度與古典軌道根數互換、近地點與遠地點高度（地球半徑用 repo 既有常數）。用 Vallado《Fundamentals of Astrodynamics and Applications》的例題驗證（例題編號、版次、頁碼寫明）；拋物線、赤道與圓軌道的奇異情形要處理 | 新增 `core/src/orbit/`（mod.rs、elements.rs）；`core/src/lib.rs`（只追加一行）；新增 `tests/checkpoints/C115_orbit_elements.rs`；`core/Cargo.toml`（只追加 `[[test]]`） | 例題數值符合到原書給的位數；來回轉換誤差在數值捨入等級（門檻寫明推導）；奇異情形不回傳 NaN；CI 全綠 | 已派發 | | |
| D-51 | C76 驗證參考（Allen–Eggers 解析解） | 依 程式模組類通用規則（第七批 R-模組）。在測試檔內獨立實作 Allen & Eggers（NACA TR-1381）的彈道再入解析解（指數大氣、定飛行路徑角、忽略重力與升力），在同樣假設下和 repo 的再入積分結果比對。只新增測試，不改 `core/src/` | 新增 `tests/checkpoints/C76_allen_eggers_reference.rs`；`core/Cargo.toml`（只追加 `[[test]]`） | 在解析解假設成立的區間內，速度與減速度峰值落在由假設誤差推導並寫明的容差內；反例（故意改壞積分器時測試失敗）；CI 全綠 | 已派發 | | |
| D-52 | C133 第 0 部分（噴嘴流分離準則） | 依 程式模組類通用規則（第七批 R-模組）。過膨脹噴嘴的流分離準則（Summerfield 準則、Schmucker 準則等公開關聯式，附原文頁碼與適用範圍），輸入是出口壓力、環境壓力與噴嘴參數；用公開的冷流或熱試數據驗證。範圍外回報「超出關聯式範圍」，不外插。不改 `core/src/raptor/`（C99） | 新增 `core/src/nozzle_flow/`（mod.rs、separation.rs）；`core/src/lib.rs`（只追加一行）；新增 `tests/checkpoints/C133_separation*.rs`、`data/reference/nozzle_separation/`；`core/Cargo.toml`（只追加 `[[test]]`）；`data/code_constants.yaml`（只追加） | 與至少一組公開數據比對，落在寫明來源的容差內；範圍外與非法輸入回傳錯誤；CI 全綠 | 已派發 | | |
| D-53 | C131 資料（羽流衝擊、稀薄流力矩、地面效應） | 依 資料查證類通用規則（第七批 R-資料）。熱分離時羽流衝擊上級的公開試驗或 CFD 數據（NASA、AIAA 公開版）、稀薄流區的力矩係數類比、發射台地面效應的公開數據；每筆附相似性理由與適用範圍 | 新增 `data/reference/c131/`、`tests/lint/c131_sources.test.ts` | 三類各有查證紀錄；有數字者附頁碼；CI 全綠 | 已派發 | | |
| D-54 | C109 資料（NPSH 與啟停暫態類比） | 依 資料查證類通用規則（第七批 R-資料）。公開渦輪泵的 NPSH 需求與汽蝕數據、引擎啟動與關機暫態時間歷程（例如 SSME、J-2X、RS-68 的 NASA 公開報告），標 analog 與相似性理由。Raptor 3 本身的值未公開，不得推測 | 新增 `data/reference/c109/`、`tests/lint/c109_sources.test.ts` | 每筆附頁碼與相似性理由；CI 全綠 | 已派發 | | |
| D-55 | C134 資料（貯箱自增壓與管路） | 依 資料查證類通用規則（第七批 R-資料）。液氧與液態甲烷貯箱的自增壓、加壓氣體塌陷、分層試驗數據（NASA Glenn 等公開報告），以及低溫管路壓降與冷卻試驗；附試驗條件 | 新增 `data/reference/c134/`、`tests/lint/c134_sources.test.ts` | 每組數據附試驗條件與頁碼；CI 全綠 | 已派發 | | |
| D-56 | C111 資料（格柵翼與襟翼氣動類比） | 依 資料查證類通用規則（第七批 R-資料）。格柵翼的公開風洞與 CFD 數據（法向力、鉸鏈力矩、跨音速阻塞），以及大面積控制面的效能類比（太空梭機身襟翼與升降副翼、X-38），附相似性理由與馬赫數範圍 | 新增 `data/reference/c111/`、`tests/lint/c111_sources.test.ts` | 每筆附頁碼、相似性理由與適用範圍；CI 全綠 | 已派發 | | |
| D-57 | C116 第 0 部分（統計工具） | 依 程式模組類通用規則（第七批 R-模組）。成功率信賴區間（Wilson、Clopper–Pearson）、分位數估計與其信賴區間。用 NIST/SEMATECH e-Handbook 或統計教科書的例題驗證（附頁碼或網址）。蒙地卡羅成功率只報告，不當門檻（Nicholas 規則） | 新增 `core/src/stats/`（mod.rs、intervals.rs）；`core/src/lib.rs`（只追加一行）；新增 `tests/checkpoints/C116_stats*.rs`；`core/Cargo.toml`（只追加 `[[test]]`） | 例題數值符合原文位數；邊界情形（0 次、全部成功）正確；CI 全綠 | 已派發 | | |
| D-58 | C116 資料（散布參數來源） | 依 資料查證類通用規則（第七批 R-資料）。蒙地卡羅要用的散布參數，各附來源與統計量種類（1σ、3σ、範圍）：推力與比衝散布（公開引擎驗收數據的類比）、質量、阻力係數、密度（TM-2008-215633）、風（D-09 的 IGRA 統計，帶「未解釋的系統差」旗標）、感測器誤差（sensors.yaml 既有來源） | 新增 `data/reference/dispersions/`、`tests/lint/dispersion_sources.test.ts` | 每個參數附來源與統計量種類；找不到的標 unverified；CI 全綠 | 已派發 | | |
| D-59 | C73 單位稽核 | 寫一個只報告的稽核：`data/*.yaml` 中每個物理值都有單位字串，且屬於允許的 SI 或明確換算的單位清單；不符的列進報告，不修改資料檔。測試只檢查報告與重算結果一致（資料改了沒重產就失敗） | 新增 `tools/c73_units_audit.*`、`data/reports/units_audit.json`、`tests/lint/units_audit.test.ts` | 報告可重算；反例（加一個無單位的值時報告列出）；CI 全綠 | 已派發 | | |
| D-60 | C62 第 1 部分（來源存檔） | 對 `data/*.yaml` 的每個來源網址，查 Internet Archive 是否已有存檔快照（只查詢既有快照，不送出新的存檔請求），記錄快照網址與日期；沒有快照的標 no_snapshot。連不到 archive.org 時，整份標【找不到】並開草稿 PR 說明 | 新增 `tools/c62_archive_lookup.*`、`data/reference/archive/source_archive.yaml`、`tests/lint/source_archive.test.ts` | 每個來源 id 都有一筆紀錄；測試檢查清單涵蓋全部來源；CI 全綠 | 已派發 | | |
| D-61 | C73 來源欄位完整性報告 | 只報告：`data/*.yaml` 的每個來源是否有標題、發布單位、日期、網址、讀取日期；缺的列進報告，不修改資料檔。測試檢查報告與重算一致 | 新增 `tools/c73_source_fields.*`、`data/reports/source_fields.json`、`tests/lint/source_fields.test.ts` | 報告可重算；反例；CI 全綠 | 已派發 | | |
| D-62 | C64 資料（V3 外型尺寸） | 依 資料查證類通用規則（第七批 R-資料）。Super Heavy V3 與 Ship V3 的外型尺寸：高度、直徑、格柵翼尺寸與數量、襟翼尺寸、熱分離環、整流條（chine）、引擎排列。有官方數字的附來源；只能從照片估計的標「依照片估計」並寫比例基準（例如 9 m 直徑）與不確定度。Gemini G-11 交件後交叉核對。不改 `data/models/dimensions.yaml`（C63 管線屬製作端） | 新增 `data/reference/dimensions/`、`tests/lint/dimensions_sources.test.ts` | 每個尺寸有來源或估計方法與不確定度；CI 全綠 | 已派發 | | |
| D-63 | C122 資料（Raptor 3、RVac 3 外觀尺寸） | 依 資料查證類通用規則（第七批 R-資料）。Raptor 3 海平面版與 RVac 3 的外觀尺寸（長度、噴嘴出口直徑、萬向架位置）與公開照片清單，只供外觀。官方數字附來源；照片估計寫比例基準與不確定度。不改 Raptor 的物理資料（C99） | 新增 `data/reference/raptor_exterior/`、`tests/lint/raptor_exterior_sources.test.ts` | 每個尺寸有來源或估計方法；照片附授權或使用條款；CI 全綠 | 已派發 | | |
| D-64 | C126 資料（飛行日雲圖產品） | 依 資料查證類通用規則（第七批 R-資料）。規格 C126 註 (e)：飛行日的雲圖要引用產品名稱與日期。為 Flight 7 到 Flight 15 的發射日，列出 NOAA GOES-East ABI 的對應產品（產品名稱、波段、時間、存取網址）與使用條款；只做清單，不下載影像 | 新增 `data/reference/clouds/`、`tests/lint/cloud_products.test.ts` | 每個飛行日一筆，附產品名稱與時間；CI 全綠 | 已派發 | | |
| D-65 | C113 第 5 部分（math 單元測試） | 外部稽核指出 core/src 幾乎沒有內嵌單元測試。替 `core/src/math.rs` 加 crate 內測試：特殊函數與 Abramowitz & Stegun 或 NIST DLMF 的表值比對（附表號），以及反函數來回、奇偶性等性質。只新增測試檔 | 新增 `core/src/math_tests_c113.rs`；`core/src/lib.rs`（只追加一行 `#[cfg(test)] mod math_tests_c113;`） | 每個函數至少一個表值比對與一個性質測試；反例；CI 全綠 | 已派發 | | |
| D-66 | C113 第 6 部分（env 單元測試） | 替 `core/src/env/` 加 crate 內測試：US1976 的靜力平衡一致性（dp/dz 與 −ρg 的數值差）、各層邊界連續、NRLMSISE-00 官方測試向量（repo 既有的 data/reference/nrlmsise00 以外再加原始碼附帶的測試輸出）。只新增測試檔 | 新增 `core/src/env/tests_c113.rs`；`core/src/env/mod.rs`（只追加一行 `#[cfg(test)] mod tests_c113;`） | 靜力平衡差在由步長推導並寫明的門檻內；官方測試向量符合原文位數；CI 全綠 | 已派發 | | |
| D-67 | C113 第 7 部分（thermo 單元測試） | 替 `core/src/thermo/` 加 crate 內測試：傳導與半無限體 erfc 解析解、穩態平板解比對（解析解出處附頁碼，例如 Carslaw & Jaeger 或 Incropera）；貯箱第一定律與理想氣體封閉解比對。只新增測試檔 | 新增 `core/src/thermo/tests_c113.rs`；`core/src/thermo/mod.rs`（只追加一行 `#[cfg(test)] mod tests_c113;`） | 與解析解的差在由網格與步長推導並寫明的門檻內；反例；CI 全綠 | 已派發 | | |
| D-68 | C113 第 8 部分（fluid 單元測試） | 替 `core/src/fluid/` 加 crate 內測試：管流摩擦係數與 Colebrook 方程的獨立數值解及公開 Moody 圖表值比對；沉降與晃動的解析極限情形。只新增測試檔 | 新增 `core/src/fluid/tests_c113.rs`；`core/src/fluid/mod.rs`（只追加一行 `#[cfg(test)] mod tests_c113;`） | 與獨立解比對在寫明的容差內；反例；CI 全綠 | 已派發 | | |
| D-69 | C113 第 9 部分（tower 與 vehicle 單元測試） | 替 `core/src/tower/` 與 `core/src/vehicle/` 加 crate 內測試：分離後慣量張量的對稱、半正定與三角不等式（監督 D-11 審查的次要事項），平行軸定理的解析案例；塔臂監控狀態機的每個轉移至少一個案例。只新增測試檔 | 新增 `core/src/tower/tests_c113.rs`、`core/src/vehicle/tests_c113.rs`；兩個 mod.rs 各只追加一行 `#[cfg(test)] mod tests_c113;` | 每個性質都有反例；CI 全綠 | 已派發 | | |
| D-70 | C20 補充（D-02 審查留下的兩項） | 依 docs/duet-review/D-02-review-1.md：(1) 刪掉沒有作用的常數比較 `assert!((3.8317 − xi_ind).abs() > 5e-4)`；(2) 補 SP-106 的試驗頻率點（理論與試驗比較圖，附圖號與頁碼）作為獨立參考。SP-106 從 Duet 環境讀不到時，(2) 標【找不到】並寫 search_log，只做 (1)。原本交製作端，製作端要收回可以收回 | `tests/checkpoints/C20_slosh_frequency.rs`（只刪該行與新增測試）；新增 `data/reference/c20/` | (1) 刪除後其餘斷言不變；(2) 若有數據，附反例；CI 全綠 | 已派發 | | |
| D-71 | C108 補充（Goulard 式一手確認） | 依 資料查證類通用規則（第七批 R-資料）。監督 D-13 審查 1 第 3 點：找一份把 Goulard 催化因子式完整印出的一手文件（Goulard 1958 原文，或其他 NASA 報告），記錄原文句子、式號與頁碼，和 D-13 的【推導】形式逐項比對 | 新增 `data/reference/c108_goulard/`、`tests/lint/goulard_source.test.ts` | 有一手來源時附式號與頁碼並比對一致與否；找不到時寫 search_log；CI 全綠 | 已派發 | | |
| D-72 | C105 報告（IGRA 與 US1976 比較） | 只報告：用 D-09 入庫的 Brownsville IGRA 統計，逐標準氣壓層比較溫度與密度和 US1976 的差（平均、季節變化），報告帶 D-09 的「未解釋的系統差」旗標。不改大氣模型 | 新增 `tools/c105_igra_vs_us1976.*`、`data/reports/c105_igra_vs_us1976.json`、`tests/checkpoints/C105_igra_compare.test.ts` | 報告可由工具重算；旗標在報告中；CI 全綠 | 已派發 | | |
| D-73 | C137 資料（再入通訊與電漿黑障） | 依 資料查證類通用規則（第七批 R-資料）。Starship 再入期間的通訊情形（SpaceX 公開說明的 Starlink 連線、直播畫面中斷的時段，附時間戳）與電漿黑障的公開文獻（例如 NASA RAM-C 試驗），作為 D-17 黑障時段的依據。只做資料 | 新增 `data/reference/blackout/`、`tests/lint/blackout_sources.test.ts` | 每筆附來源與時間戳；CI 全綠 | 已派發 | | |
| D-74 | C104 第 3 部分（時間尺度） | 依 程式模組類通用規則（第七批 R-模組）。UTC、TAI、TT 互換與儒略日；閏秒表取自 IERS Bulletin C（附版次與網址，存成資料檔）。用 IAU SOFA 文件「SOFA Time Scale and Calendar Tools」的例題驗證。與 D-01 的地球模型分開，不改 `core/src/env/` | 新增 `core/src/time/`（mod.rs、scales.rs）；`core/src/lib.rs`（只追加一行）；新增 `data/reference/time/leap_seconds.yaml`、`tests/checkpoints/C104_time_scales.rs`；`core/Cargo.toml`（只追加 `[[test]]`） | SOFA 例題符合原文位數；閏秒前後正確；CI 全綠 | 已派發 | | |
| D-75 | C106 資料（彎曲模態與 POGO 類比） | 依 資料查證類通用規則（第七批 R-資料）。大型液體火箭第一彎曲模態頻率與阻尼的公開數據（Saturn V、太空梭、SLS 的 NASA 報告），以及 POGO 事件與抑制的公開紀錄；附相似性理由。Starship 本身的值未公開，不得推測 | 新增 `data/reference/c106/`、`tests/lint/c106_sources.test.ts` | 每筆附頁碼與相似性理由；CI 全綠 | 已派發 | | |
| D-76 | C111、C133 資料（致動器） | 依 資料查證類通用規則（第七批 R-資料）。推力向量控制、格柵翼與控制面致動器的公開規格類比（頻寬、速率上限、行程，例如 SLS、太空梭、公開文獻中的電動致動器），附相似性理由 | 新增 `data/reference/actuators/`、`tests/lint/actuator_sources.test.ts` | 每筆附來源、頁碼與相似性理由；CI 全綠 | 已派發 | | |
| D-77 | C44 第 1 部分（第三方資料授權清單） | 依 資料查證類通用規則（第七批 R-資料）。列出 repo 用到的每個外部資料集、程式碼與資產（data/reference/ 各目錄、下載腳本取得的資料），各附授權條款或使用條款、署名格式；授權未確認的標「待查證」。測試檢查 data/reference/ 的每個子目錄都出現在清單中 | 新增 `data/reference/licenses.yaml`、`tests/lint/licenses_inventory.test.ts` | 每個子目錄都有一筆；有授權的附網址；CI 全綠 | 已派發 | | |
| D-78 | C123、C124 資料（塔、發射台、快速斷接臂與捕捉臂外觀尺寸） | 依 資料查證類通用規則（第七批 R-資料）。Starbase Pad 1、Pad 2 的塔高、桁架截面、發射台、快速斷接臂、捕捉臂與滑車的外觀尺寸。有官方或 FAA 數字的附來源；照片估計寫比例基準與不確定度。只供外觀；臂的運動學參數屬 D-41 與 C77 | 新增 `data/reference/tower_exterior/`、`tests/lint/tower_exterior_sources.test.ts` | 每個尺寸有來源或估計方法；CI 全綠 | 已派發 | | |
| D-79 | C120、C121 資料（V3 外觀細節清單） | 依 資料查證類通用規則（第七批 R-資料）。依裁定 21 的 M1 外觀細節清單：Super Heavy V3 與 Ship V3 可見的外觀特徵（隔熱瓦分區、整流條、管線罩、熱分離環開口、格柵翼與襟翼鉸鏈、標誌位置），每項附公開照片來源（官方圖片優先）與拍攝日期 | 新增 `data/reference/exterior_details/`、`tests/lint/exterior_details.test.ts` | 每項附照片來源與日期；CI 全綠 | 已派發 | | |
| D-80 | C125 資料（Raptor 3 內部剖面參考） | 依 資料查證類通用規則（第七批 R-資料）。Raptor 3 內部構造的公開參考（SpaceX 官方圖片與說明、公開的全流量分級燃燒循環文獻），作為 1/4 剖面的外觀依據；SpaceX 未公開的內部幾何標「未公開」，不得推測尺寸 | 新增 `data/reference/raptor_cutaway/`、`tests/lint/raptor_cutaway_sources.test.ts` | 每項附來源；未公開項目明確標示；CI 全綠 | 已派發 | | |
