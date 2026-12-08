# Gemini 派工登記簿

這份檔案是 Claude（派工）、Gemini（執行）與監督端（審查）共用的唯一派工紀錄。給 Gemini 的完整指示在 [docs/gemini/PROMPT.md](docs/gemini/PROMPT.md)。

## 流程

Gemini 只在 GitHub 上工作，不碰 Nicholas 的桌面。每件派工用自己的分支與 PR，Gemini 永遠不直接推 main，所以不會和製作端在 main 的推送衝突。

1. **派工（Claude 規格端）**：在 main 的派工表新增一列，狀態寫「已派發」，寫清楚範圍、交付檔路徑與通過條件。
2. **執行（Gemini）**：從最新的 main 開分支 `gemini/G-xx`，只在這個分支新增交付檔（`docs/gemini/deliverables/`）。做完開一個 PR 到 main，標題以 `G-xx` 開頭，PR 說明寫回報摘要。Gemini 不改 `Gemini.md`，以免各 PR 互相衝突。
3. **登記（Claude）**：看到 PR 後，在 main 的派工表把狀態改成「Gemini 完成」，把 PR 連結與 Gemini 的摘要填進「Gemini 回報」欄。
4. **審查（監督端）**：狀態改「監督審查中」，審查結果寫在 main 的 `docs/gemini-review/<派工編號>-review-<n>.md`，再改成「通過」或「退回」，並在「監督意見」欄寫一行結論與審查檔路徑。
5. **退回時（Gemini）**：讀 main 上的最新審查檔，在同一個分支修改交付檔，並在交付檔末尾的「## 審查回覆」段逐條回應，推到同一個 PR。Claude 再把狀態改回「Gemini 完成」。
6. **合併與整合（Claude 製作端）**：狀態為「通過」後，由協調端請製作端合併該 PR、拉回 Nicholas 的 Mac，再把數值寫進 `data/`、程式或測試，依原規則打勾，狀態改「已整合」。Gemini 不打勾，也不改 checkpoint 狀態。

狀態只能是：已派發、進行中、Gemini 完成、監督審查中、通過、退回、已整合。（「進行中」由 Claude 在看到 Gemini 開的分支或草稿 PR 時填。）

## 權限

| 角色 | 可以寫的地方 |
| --- | --- |
| Gemini | 自己的 `gemini/G-xx` 分支上、`docs/gemini/deliverables/` 內自己的交付檔；對 main 的 PR |
| 監督端 | main 的 `docs/gemini-review/`；派工表的「狀態」與「監督意見」欄 |
| Claude | main 上的其他所有檔案（規格、資料、程式、測試、CHECKPOINTS.md）；派工表新增列與「Gemini 回報」欄；合併通過的 PR |

Gemini 不得直接推 main，不得修改 `Gemini.md`、`core/`、`web/`、`data/`、`tests/`、`tools/`、`docs/SPEC.md`、`docs/CHECKPOINTS.md`、`docs/reviews/`、`docs/gemini-review/`、README 與 CI 設定。

## 外包範圍分析（規格 rev 363 §16.9，共 140 個 CH）

外包的原則：只外包**查證、一手來源與文獻蒐集**，以及**以照片比對 3D 外觀的獨立稽核**。所有改核心程式、資料檔、測試與 3D 製作的工作都留在 Claude 製作端。外包的是 CH 的「研究部分」，CH 本身的打勾仍由製作端在整合並通過 CI 後負責。

### 第一批（已派發）

| 派工編號 | CH | 外包的部分 | 理由 |
| --- | --- | --- | --- |
| G-01 | C97（P0） | 20 筆 unofficial 載具數據逐筆查一手來源；最低節流 40% 的一手來源 | 純查證：結果是「找到一手改 sourced，找不到寫 search_log」，寫回 vehicle.yaml 由製作端做 |
| G-02 | C130（P1） | Flight 10、11、13、15 的 UTC 發射時刻（官方直播時戳、FAA NOTAM、Space-Track TLE 歷元）；Flight 11 軌道 JSR #850 與 CelesTrak 比對；ascent.yaml perigee 的一手來源 | 純查證與交叉比對，不需改程式 |
| G-03 | C96（P0，只含座標） | 發射台 WGS84 座標：FCC 實驗執照申請的天線座標、FAA 空域公告或其他一手文件 | 審查 18 指出的待查來源；時鐘偵測等程式部分不外包 |
| G-04 | C99（P1，只含參考值） | 裁定 19 第 2 點的參考值（SSME 與 RD-170／RD-180 的泵出口壓力／Pc、渦輪壓比）與第 3 點各項類比的文獻查找，附頁碼 | 裁定 19 明寫「參考值蒐集可與 P0 並行」，且必須先於任何類比更換；L1 重建本身不外包 |
| G-05 | C101（P1） | 稀薄流（Shuttle、X-38、Orion DSMC 橋接論文）與上升段（Ares I、SLS）氣動類比資料 | 通過條件本身就是「每個來源附頁碼與相似性理由」，只負責資料 |
| G-06 | C102（P1） | 太空級 GNSS 接收機規格，取代 OEM729（出口管制 600 m/s 限速），需單一太空級規格文件 | 純規格書查找 |

### 候選（尚未派發，前一批通過後再派）

| CH | 外包的部分 | 理由 |
| --- | --- | --- |
| C100（P1） | entry.yaml 17 個佔位值逐一查來源或推導依據 | 查證為主；程式不讀佔位值的改動由製作端做 |
| C108（P1） | Berry & Horvath 轉捩、Tauber–Sutton 輻射、催化壁的公開飛試或電弧風洞比對數據 | 資料部分可外包，加熱模型由製作端寫 |
| C98（P1） | NOAA IGRA v2 USM00072250、MERRA-2 或 ERA5、HWM14、MIL-HDBK-1797 的版本、下載網址與取用條件 | 來源規格可外包；資料入庫與重算由製作端做 |
| C79、C140（P1、P2） | 其餘感測器（IMU、熱電偶、液位計等）的公開規格書與 search_log | 逐筆查規格書 |
| C64（P1） | 五組資產的外觀細節清單（依公開照片逐項列出可見細節，附照片網址） | 監督要先核對完整性才建模，適合獨立第二雙眼 |
| C120–C124（P1） | 資產完成後，依 C64 清單逐項判定「看得到、位置對、比例對」 | 照片比對的獨立稽核；建模與數值比對工具不外包 |
| C40、C62（P1） | 無標誌審查與發佈前來源稽核的獨立複核 | 稽核性質，不改程式 |

### 不外包

- 核心程式與測試：C88–C95、C104–C107、C109–C113、C128、C129、C131–C139、C93。
- 3D 製作與渲染：C63、C72、C120–C127 的建模本身、C38、C39。
- 需要量測工具鏈的工作：C77（影片逐格量測）、C96 的時鐘偵測。
- 最終驗收：C31、C33–C36、C43、C115–C119。
- 規格、CHECKPOINTS.md 與打勾：由 Claude 與監督端負責。

## 派工表

| 派工編號 | CH | 派工內容 | 交付檔 | 狀態 | Gemini 回報 | 監督意見 |
| --- | --- | --- | --- | --- | --- | --- |
| G-01 | C97 | 讀 `data/vehicle.yaml` 中所有標 unofficial 的數值（約 20 筆），逐筆在 SpaceX 官方頁、FAA 2025/04 Tiered EA、2026/01 LC-39A EIS、2026/02 RTLS EA 查一手來源；另查 Raptor 最低節流 40% 的一手來源。通過條件：每筆是「找到一手（附頁碼）」或「找不到（附 search_log）」 | `docs/gemini/deliverables/G-01_C97_vehicle_sources.md` | 通過 | | PR #2 第 2 輪通過：審查 1 全部處理；整合時 #10 改以 2025-05-30 官網存檔直接值為主，#17–#18 在瀏覽器確認原貼文；見 docs/gemini-review/G-01-review-2.md |
| G-02 | C130 | Flight 10、11、13、15 的 UTC 發射時刻，各以官方直播時戳、FAA NOTAM 或 Space-Track TLE 歷元確認；計畫時間軸標明是計畫值；Flight 11 軌道根數讀 JSR #850 並與 CelesTrak 比對；`data/ascent.yaml` 的 perigee_min、perigee_max 找一手來源。通過條件：每個值附一手來源或明確降級並寫理由 | `docs/gemini/deliverables/G-02_C130_launch_times.md` | 已整合 | 整合（Claude，2026-12-06）：已寫入 entry.yaml、vehicle.yaml、ascent.yaml；SpaceX 頁面已在瀏覽器核對；C130 測試。 | PR #4：全部成立，並抓到 ascent.yaml perigee 誤標；整合注意傾角 26.0–26.5；見 docs/gemini-review/G-02-review-1.md |
| G-03 | C96 | 發射台（Starbase Pad 1、Pad 2）的 WGS84 座標：查 FCC 實驗執照申請（ELS）的天線座標、FAA 空域公告或其他一手文件。FAA 2022 PEA、其附錄 B 與 2025 EA 附錄 B 已確認沒有座標，不必重查。通過條件：找到一手座標（附文件編號與頁碼），或寫完整 search_log | `docs/gemini/deliverables/G-03_C96_pad_coordinates.md` | 已整合 | 整合（Claude，2026-12-06）：已寫入 vehicle.yaml launch_site；OE/AAA 頁已在瀏覽器核對；C96 測試。 | PR #3：FCC 座標已逐字核對，與 OE/AAA、USACE 吻合；整合前在瀏覽器確認 OE/AAA；見 docs/gemini-review/G-03-review-1.md |
| G-04 | C99 | 依 `docs/reviews/ruling-2026-12-05-s-c99-l1-rebuild.md` 第 2、3 點：SSME（RS-25）與 RD-170／RD-180 的泵出口壓力、Pc 與渦輪壓比（兩台泵、兩台渦輪各一），以及第 3 點各項類比（渦輪泵效率、過冷推進劑入口狀態、冷卻夾套壓降、噴注器壓降等）的文獻值。通過條件：每個值附文件、頁碼與原文摘錄；找不到的寫 search_log | `docs/gemini/deliverables/G-04_C99_reference_values.md` | 通過 | | PR #5 第 2 輪通過：RD-170 改【類比】、#11 寫明下界、1.3–1.8 已逐字核對；小修 #25 文件名稱；見 docs/gemini-review/G-04-review-2.md |
| G-05 | C101 | 稀薄流氣動類比：Shuttle、X-38、Orion 的 DSMC 橋接論文；上升段：Ares I、SLS 的公開氣動數據。通過條件：每個來源附頁碼、適用範圍（馬赫數、Kn、攻角）與和 Starship 的相似性理由 | `docs/gemini/deliverables/G-05_C101_aero_analogs.md` | 通過 | | PR #6 第 2 輪通過：指數 1.7128／1.8410 已確認，Moss 2006 改引原文；小修 TM 編號為 107698；見 docs/gemini-review/G-05-review-2.md |
| G-06 | C102 | 找一份太空級 GNSS 接收機的公開規格書（無 COCOM 速度與高度限制），取代 `data/sensors.yaml` 的 OEM729。通過條件：所有 GNSS 參數（更新率、位置與速度精度、冷啟動時間、可用速度與高度）出自同一份文件，附頁碼 | `docs/gemini/deliverables/G-06_C102_space_gnss.md` | 已整合 | 整合（Claude，2026-12-06）：已寫入 sensors.yaml（四個導航感測器與動壓預算）；σ = a 敏感度留給 C102。 | PR #1：規格書逐字核對無誤；整合時 σ 另跑 σ = a 敏感度；見 docs/gemini-review/G-06-review-1.md |
