# Gemini 派工登記簿

這份檔案是 Claude（派工）、Gemini（執行）與監督端（審查）共用的唯一派工紀錄。給 Gemini 的完整指示在 [docs/gemini/PROMPT.md](docs/gemini/PROMPT.md)。

## ⛔ 禁令：不要讀 Flight 16 的時間軸與遙測（2026-12-22 起）

Flight 16 已在台灣時間 2026-12-22 早上升空，監督端把它留作盲測。**模型、輸入、門檻與預測值全部先提交到 main、並由監督端公告解除之前，任何人都不得讀取、搜尋、記錄或引用 Flight 16 的時間軸與遙測**，包括直播畫面、官方頁面、新聞、維基與論壇上的速度、高度、事件時刻與落點。

- 只有監督端指定的人，在需要確認引擎是否正常時才可以看直播的引擎圖示；速度與高度在同一個畫面，所以要先用固定座標把畫面裁成只剩引擎圖示再看，截圖也只存裁過的，不記速度、高度與時刻。Duet 與 Gemini 都不做這件事。
- 查其他航次的資料時，如果意外看到 Flight 16 的數字，不要寫進任何檔案，也不要寫出數字，只在 PR 說明「看到了哪一類資料、在哪個網頁」，由監督端判斷盲測是否還成立。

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

### 第一批（已完成：六件都已通過監督審查並合併；G-01、G-02、G-03、G-05、G-06 已整合，G-04 已合併、待 C99 恢復後整合）

| 派工編號 | CH | 外包的部分 | 理由 |
| --- | --- | --- | --- |
| G-01 | C97（P0） | 20 筆 unofficial 載具數據逐筆查一手來源；最低節流 40% 的一手來源 | 純查證：結果是「找到一手改 sourced，找不到寫 search_log」，寫回 vehicle.yaml 由製作端做 |
| G-02 | C130（P1） | Flight 10、11、13、15 的 UTC 發射時刻（官方直播時戳、FAA NOTAM、Space-Track TLE 歷元）；Flight 11 軌道 JSR #850 與 CelesTrak 比對；ascent.yaml perigee 的一手來源 | 純查證與交叉比對，不需改程式 |
| G-03 | C96（P0，只含座標） | 發射台 WGS84 座標：FCC 實驗執照申請的天線座標、FAA 空域公告或其他一手文件 | 審查 18 指出的待查來源；時鐘偵測等程式部分不外包 |
| G-04 | C99（P1，只含參考值） | 裁定 19 第 2 點的參考值（SSME 與 RD-170／RD-180 的泵出口壓力／Pc、渦輪壓比）與第 3 點各項類比的文獻查找，附頁碼 | 裁定 19 明寫「參考值蒐集可與 P0 並行」，且必須先於任何類比更換；L1 重建本身不外包 |
| G-05 | C101（P1） | 稀薄流（Shuttle、X-38、Orion DSMC 橋接論文）與上升段（Ares I、SLS）氣動類比資料 | 通過條件本身就是「每個來源附頁碼與相似性理由」，只負責資料 |
| G-06 | C102（P1） | 太空級 GNSS 接收機規格，取代 OEM729（出口管制 600 m/s 限速），需單一太空級規格文件 | 純規格書查找 |

### 第二批（已派發，2026-12-08，Nicholas 指示）

| 派工編號 | CH | 外包的部分 | 理由 |
| --- | --- | --- | --- |
| G-07 | C100（P1） | entry.yaml 17 個佔位值逐一查來源或推導依據 | 查證為主；程式不讀佔位值的改動由製作端做 |
| G-08 | C108（P1） | Berry & Horvath 轉捩、Tauber–Sutton 輻射、催化壁的公開飛試或電弧風洞比對數據 | 資料部分可外包，加熱模型由製作端寫 |
| G-09 | C98（P1） | NOAA IGRA v2 USM00072250、MERRA-2 或 ERA5、HWM14、MIL-HDBK-1797 的版本、下載網址與取用條件 | 來源規格可外包；資料入庫與重算由製作端做 |
| G-10 | C79、C140（P1、P2） | 其餘感測器（IMU、熱電偶、液位計等）的公開規格書與 search_log | 逐筆查規格書 |
| G-11 | C64（P1） | 五組資產的外觀細節清單（依公開照片逐項列出可見細節，附照片網址） | 監督要先核對完整性才建模，適合獨立第二雙眼 |
| G-12 | C40、C62（P1） | 無標誌審查與發佈前來源稽核的獨立複核 | 稽核性質，不改程式 |

延後（不在第二批）：C120–C124 的照片比對獨立稽核，要等對應的 3D 資產完成後才能做。

### 第三批（已派發，2026-12-10，Nicholas 12/8 要求）

| 派工編號 | CH | 外包的部分 | 理由 |
| --- | --- | --- | --- |
| G-13 | C126（P1） | 地球外觀開源資料（NASA 地球 GLB、Blue Marble、Copernicus DEM、GEBCO、Black Marble）的授權、版本與規格查證，另找參考來源 | 純授權與來源查證；地球渲染與 WGS84 對齊由製作端做 |

### 第四批（已派發，2026-12-11）

| 派工編號 | CH | 外包的部分 | 理由 |
| --- | --- | --- | --- |
| G-14 | C104（P1） | WGS84、IERS 2010、EGM2008、日月星曆與太陽常數的原文摘錄與頁碼 | Duet 的環境讀不到這些一手文件（PR #9 問題 4）；純來源查證 |

### 第五批（已派發，2026-12-12）

| 派工編號 | CH | 外包的部分 | 理由 |
| --- | --- | --- | --- |
| G-15 | C108（P1） | Tauber & Sutton 1991 原文取得；Sutton & Hartung 1990（TM-102652）輻射加熱表的獨立轉錄 | 監督 D-13 審查 1：掃描文字的表格要由兩方獨立轉錄比對（Duet D-28 做另一份）；純來源查證 |

### 第六批（已派發，2026-12-18）

| 派工編號 | CH | 外包的部分 | 理由 |
| --- | --- | --- | --- |
| G-18 | C140（P2） | Taber 2911 規格書重讀，摘錄 static／total error band 原文 | 監督第 7 輪（D-83 問題 4） |
| G-19 | C105（P1） | NASA 1997 陣風模型原始文件，判定 k = 2.7 或 2.8 | 監督第 7 輪（D-85 問題 2） |
| G-20 | C105（P2，低優先） | MIL-F-8785C 副本與 SHA-256 | 監督第 7 輪 |
| G-17 | C101（P1） | JIANG2022（Entropy 24(6) 836）原文取得與數值轉錄 | 監督 test-review-2026-12-18-a：Duet 環境連不到 MDPI；純來源查證 |
| G-16 | C127（P1） | Crist, Sherman & Glass 1966 或 Ashkenas & Sherman 1966 原文與資料散布；γ ≠ 1.4 的馬赫盤數據 | 監督 D-36 審查 1 後續 (b)；Duet 環境讀不到原文；純來源查證 |

### 第七批（已派發，2026-12-19）

| 派工編號 | CH | 外包的部分 | 理由 |
| --- | --- | --- | --- |
| G-21 | C44（最後一組，優先序最低） | A 類來源與 FAA、NASA、NIST 網站政策的授權條款原文 | 監督 test-review-2026-12-19-c 第 3 節；純來源查證 |

### 第八批（已派發，2026-12-19；Nicholas：「把一些補全資料的CH派給Gemini」）

挑選原則：資料檔裡仍是 unverified、或 checkpoint 因缺來源而「待補依據」的項目，且只需要查證、不需要寫程式。與製作端進行中的程式工作不衝突；交件後由製作端整合進 `data/`。

| 派工編號 | CH | 外包的部分 | 理由 |
| --- | --- | --- | --- |
| G-22 | C34、C85、C87 | Ship 乾重、Block 2 推進劑質量矛盾、V4 高度 | vehicle.yaml unverified；可擴大到標【非正規】的來源 |
| G-23 | C77、C32 | 塔臂 13 個 unverified 值的專利、影片時間戳與手冊類比 | C32 待補依據（由 C77 補齊） |
| G-24 | C101 | Shuttle 稀薄流橋接常數 a1、a2；有絕對值的上升段氣動報告 | aero_analogs.yaml unverified |
| G-25 | C23、C57、C61 | Starship 推進劑過冷入口溫度 | C23、C57 待補依據的原因 |
| G-26 | C99、C75 | Raptor 3 海平面比衝、Pc、預燃室與渦輪入口溫度上限 | vehicle.yaml unverified；不重複 G-04 |

### 第九批（已派發，2026-12-19；Nicholas：「再給一批Gemini」）

挑選原則同第八批：只要查證、不寫程式，與 G-21 到 G-26 不重複。本批補的是最終驗收與進行中 CH 需要的外部資料。

| 派工編號 | CH | 外包的部分 | 理由 |
| --- | --- | --- | --- |
| G-27 | C31、C34、C35 | 各次飛行的直播事件時刻；Flight 14 構型 | 最終驗收的比對值；validation.yaml 寫 Flight 14 未確認 |
| G-28 | C132 | Starship 隔熱瓦結構與 Shuttle 瓦材溫變物性；公開熱滲入試驗 | C132 要「與公開試驗比對」 |
| G-29 | C133 | Raptor TVC 範圍與速率、EMA 類比、關機瞬態 | C133 的 TVC 與熄火部分 |
| G-30 | C127 | 發射噪音量測、甲烷火焰發光、結霜線依據 | C127 物理量部分要附公式來源 |
| G-31 | C126 | 大氣散射係數、氣溶膠光學厚度、太陽位置、海面反照率 | C126 每項要附來源與授權 |

### 第十批（已派發，2026-12-22）

| 派工編號 | CH | 外包的部分 | 理由 |
| --- | --- | --- | --- |
| G-32 | C132（P1） | TPSX 的 AETB-8 與 TUFI 導熱係數原始出處 | 監督第 9 輪第 7 節第 4 項；兩份 NASA 來源差約 2 倍，查明前 C132 不得使用 |
| G-33 | C46、C84 | RVac 2 噴嘴出口直徑的出處 | 監督裁定 27 第 3 節第 5 點；RVac 2 的面積比只用推力校準，推力 ±0.5 tf 就讓面積比在 112–124 之間變動 |

### 第十一批（2026-12-25 派發；七件都已通過，2026-12-28）

**main 的四項測試全綠、而且 Nicholas 啟動之後才開始。** 依表列順序做，G-40 最優先。每件只新增自己的一個交付檔，彼此不衝突。

| 派工編號 | CH | 外包的部分 | 理由 |
| --- | --- | --- | --- |
| G-40 | C107（P1） | 襟翼與鼻錐的直接量測，高超音速與低速段 | 三方搜尋裡的 Gemini 那一方；低速段的推論值要等它回來、監督端確認後才產生（監督裁定 83、88、91） |
| G-39 | C32、C77、C90 | 塔臂控制的三個類比：整套電動機構的反應時間、感測週期、角度感測誤差 | 監督裁定 34、35；三項合成一件 |
| G-34 | C111、C135 | 格柵翼鉸鏈力矩、跨音速阻塞 | Duet D-56 沒有讀到原始報告 |
| G-36 | C131 | 羽流誘導分離的飛行數據原始報告 | Duet D-53 只有轉引 |
| G-35 | C134 | LOX 或液態甲烷供應管的穩態摩擦壓降量測 | Duet D-55 只有曲線 |
| G-38 | C110 | SP-106 圖表轉引的原始晃動試驗報告 | Duet D-45 只有轉引 |
| G-37 | C106 | SLS 第一彎曲模態的絕對頻率與阻尼 | Duet D-75 有 Saturn V 可當類比，沒有也不擋 |

### 使用交件前必看：第 9 輪的數值更正（2026-12-22）

以監督審查為準，交件原文不改。詳見 `docs/reviews/review-2026-12-22-round9.md` 第 3 節與各自的審查檔。

| 交件 | CH | 更正 |
| --- | --- | --- |
| G-25 | C23、C57 | 「增密 10–12 %」不能套到甲烷（最多 6.9 %），只作定性佐證 |
| G-27 | C31、C34、C35 | `vehicle.yaml` 的 Flight 7 有 6 筆實測值誤標 `planned: true`，由製作端更正並加測試；計畫值不得當驗證目標 |
| G-28 | C132 | AETB-8、TUFI 導熱係數查明前不得使用，主類比用 LI-900 |
| G-29 | C133 | 致動器「ωn = 2π·f_bw」不成立，f_n 用 3.1–3.5 Hz |
| G-30 | C127 | SP-8072 的 0.005 是機械功率的 1.0 %，不是 0.5 %；103 MN 不是 V3 推力，V3 為 80.8 MN |
| G-31 | C126 | Mie 吸收用 0.444×10⁻⁶，不是 4.40×10⁻⁶；霾量由 AERONET 的光學厚度反推 |

### 不外包

- 核心程式與測試：C88–C95、C104–C107、C109–C113、C128、C129、C131–C139、C93。
- 3D 製作與渲染：C63、C72、C120–C127 的建模本身、C38、C39。
- 需要量測工具鏈的工作：C77（影片逐格量測）、C96 的時鐘偵測。
- 最終驗收：C31、C33–C36、C43、C115–C119。
- 規格、CHECKPOINTS.md 與打勾：由 Claude 與監督端負責。

## 派工表

| 派工編號 | CH | 派工內容 | 交付檔 | 狀態 | Gemini 回報 | 監督意見 |
| --- | --- | --- | --- | --- | --- | --- |
| G-01 | C97 | 讀 `data/vehicle.yaml` 中所有標 unofficial 的數值（約 20 筆），逐筆在 SpaceX 官方頁、FAA 2025/04 Tiered EA、2026/01 LC-39A EIS、2026/02 RTLS EA 查一手來源；另查 Raptor 最低節流 40% 的一手來源。通過條件：每筆是「找到一手（附頁碼）」或「找不到（附 search_log）」 | `docs/gemini/deliverables/G-01_C97_vehicle_sources.md` | 已整合 | [PR #2](https://github.com/shiropai/starship-sim/pull/2)（2 輪）：20 筆 unofficial 逐筆查證；Ship 推進劑 1,500 t 找到 2025-05-30 官網存檔直接值，Raptor 3 2024 目標值找到 @SpaceX 原貼文。已合併（90241e4）；整合中（Claude 2026-12-08：存檔三頁與貼文已在瀏覽器核對，ship.propellant_mass 與 raptor3_2024_target 改 sourced），CI 全綠於 42a2b2a（de05a54 起的整合）。 | docs/gemini-review/G-01-review-1.md、[G-01-review-2.md](docs/gemini-review/G-01-review-2.md)（通過） |
| G-02 | C130 | Flight 10、11、13、15 的 UTC 發射時刻，各以官方直播時戳、FAA NOTAM 或 Space-Track TLE 歷元確認；計畫時間軸標明是計畫值；Flight 11 軌道根數讀 JSR #850 並與 CelesTrak 比對；`data/ascent.yaml` 的 perigee_min、perigee_max 找一手來源。通過條件：每個值附一手來源或明確降級並寫理由 | `docs/gemini/deliverables/G-02_C130_launch_times.md` | 已整合 | [PR #4](https://github.com/shiropai/starship-sim/pull/4)：Flight 10、11、13 發射時刻一手、Flight 15 GCAT、Flight 11 軌道與 perigee 為 JSR #850 獨立估計、計畫時間軸標計畫值。整合（Claude，2026-12-06，c95d5ba）：已寫入 entry.yaml、vehicle.yaml、ascent.yaml；SpaceX 頁面已在瀏覽器核對；C130 打勾（f1ba884）。 | [G-02-review-1.md](docs/gemini-review/G-02-review-1.md)（通過） |
| G-03 | C96 | 發射台（Starbase Pad 1、Pad 2）的 WGS84 座標：查 FCC 實驗執照申請（ELS）的天線座標、FAA 空域公告或其他一手文件。FAA 2022 PEA、其附錄 B 與 2025 EA 附錄 B 已確認沒有座標，不必重查。通過條件：找到一手座標（附文件編號與頁碼），或寫完整 search_log | `docs/gemini/deliverables/G-03_C96_pad_coordinates.md` | 已整合 | [PR #3](https://github.com/shiropai/starship-sim/pull/3)：Pad 1 座標 FAA OE/AAA 2021-ASW-4185-OE，FCC、USACE 交叉吻合；Pad 2 找不到。整合（Claude，2026-12-06，c95d5ba）：已寫入 vehicle.yaml launch_site；OE/AAA 頁已在瀏覽器核對；C96 打勾（f1ba884）。 | [G-03-review-1.md](docs/gemini-review/G-03-review-1.md)（通過） |
| G-04 | C99 | 依 `docs/reviews/ruling-2026-12-05-s-c99-l1-rebuild.md` 第 2、3 點：SSME（RS-25）與 RD-170／RD-180 的泵出口壓力、Pc 與渦輪壓比（兩台泵、兩台渦輪各一），以及第 3 點各項類比（渦輪泵效率、過冷推進劑入口狀態、冷卻夾套壓降、噴注器壓降等）的文獻值。通過條件：每個值附文件、頁碼與原文摘錄；找不到的寫 search_log | `docs/gemini/deliverables/G-04_C99_reference_values.md` | 通過 | [PR #5](https://github.com/shiropai/starship-sim/pull/5)（2 輪）：SSME、RD-170／RD-180 泵出口壓力／Pc 與渦輪壓比的參考值及各項類比文獻。已合併（284eaac，Nicholas 2026-12-08 同意）；交付檔已依審查小修更正 #25 文件名稱並註明「~2.0」為模擬值。數值寫入 data／程式的部分屬 C99 的 L1 重建（目前暫停），恢復後整合；門檻：泵出口／Pc ≤ 3.04、渦輪壓比 ≤ 2.40。 | docs/gemini-review/G-04-review-1.md、[G-04-review-2.md](docs/gemini-review/G-04-review-2.md)（通過；C99 上限：泵出口／Pc ≤ 3.04、渦輪壓比 ≤ 2.40） |
| G-05 | C101 | 稀薄流氣動類比：Shuttle、X-38、Orion 的 DSMC 橋接論文；上升段：Ares I、SLS 的公開氣動數據。通過條件：每個來源附頁碼、適用範圍（馬赫數、Kn、攻角）與和 Starship 的相似性理由 | `docs/gemini/deliverables/G-05_C101_aero_analogs.md` | 已整合 | [PR #6](https://github.com/shiropai/starship-sim/pull/6)（2 輪）：Shuttle 法向／軸向分開橋接（指數 1.7128／1.8410）、Orion DSMC 20 點表（Moss 2006 原文）。已合併（364c462）；整合中（Claude 2026-12-08：20 點表逐格對 PDF 影像相符，TM 編號改 107698，C107 測試重算 Fig. 11 七點相符），CI 全綠於 42a2b2a（de05a54 起的整合）。 | docs/gemini-review/G-05-review-1.md、[G-05-review-2.md](docs/gemini-review/G-05-review-2.md)（通過） |
| G-06 | C102 | 找一份太空級 GNSS 接收機的公開規格書（無 COCOM 速度與高度限制），取代 `data/sensors.yaml` 的 OEM729。通過條件：所有 GNSS 參數（更新率、位置與速度精度、冷啟動時間、可用速度與高度）出自同一份文件，附頁碼 | `docs/gemini/deliverables/G-06_C102_space_gnss.md` | 已整合 | [PR #1](https://github.com/shiropai/starship-sim/pull/1)：L3Harris TruTrak-M HDA 規格書（10 Hz、< 20 m、< 0.9 m/s、> 10 km/s、8000 km）。整合（Claude，2026-12-06，c95d5ba）：已寫入 sensors.yaml（四個導航感測器與動壓預算）；σ = a 敏感度留給 C102。 | [G-06-review-1.md](docs/gemini-review/G-06-review-1.md)（通過） |
| G-07 | C100 | 讀 `data/entry.yaml` 中所有 `status: unverified` 的值（約 17 個，含攻角、再入質量、鼻錐半徑、壁焓、熱流與動壓上限、蒙地卡羅散布等），逐一查一手來源（SpaceX 官方頁與直播、FAA 文件、NTRS、AIAA）或可引用的推導依據（公式與輸入的來源）。通過條件：每個值是「找到一手或推導依據（附頁碼或時間戳與原文摘錄）」或「找不到（附 search_log）」；不得給沒有來源的數字 | `docs/gemini/deliverables/G-07_C100_entry_placeholders.md` | 通過 | | 審查 1：通過，12/18 已合併，待整合；後續項目見 docs/gemini-review/G-07-review-1.md |
| G-08 | C108 | 再入加熱的驗證資料：Berry & Horvath（JSR 2008）邊界層轉捩準則 Re_θ/M_e 的原式與 Shuttle 飛行資料、Tauber–Sutton 激波層輻射加熱關聯式與適用範圍、催化壁效應的公開飛試或電弧風洞比對數據。通過條件：每個關聯式附原文頁碼、係數、適用範圍（速度、高度、鼻錐半徑、壁溫）與原作者給的誤差帶；資料點附表號或圖號 | `docs/gemini/deliverables/G-08_C108_entry_heating_data.md` | 通過 | | 審查 1：通過，12/18 已合併，待整合；後續項目見 docs/gemini-review/G-08-review-1.md |
| G-09 | C98 | Starbase 大氣與風的資料來源規格：NOAA IGRA v2 站 USM00072250（Brownsville）的檔案格式、時段與下載網址；MERRA-2 或 ERA5 的變數、解析度與取用條件；HWM14 的版本與程式來源；MIL-HDBK-1797 或同級文件中 Dryden／von Kármán 陣風模型的參數表。通過條件：每個來源附正式名稱、版本、網址、授權或取用條件與頁碼；只蒐集規格，不下載大型資料 | `docs/gemini/deliverables/G-09_C98_atmosphere_wind_sources.md` | 通過 | | 審查 1：通過，12/18 已合併，待整合；後續項目見 docs/gemini-review/G-09-review-1.md |
| G-10 | C79、C140 | `data/sensors.yaml` 中仍是 unverified 或只有類比的感測器（IMU 加速度計白雜訊、熱電偶、液位計、壓力感測器的取樣率與量程等），逐筆找公開規格書（優先航太級，例如 SLS、Orion、Shuttle 的儀器文件），找不到的寫 search_log。通過條件：每筆附規格書名稱、文件編號、頁碼與原文摘錄，並寫明類比的性質（同級硬體，不代表 SpaceX 使用） | `docs/gemini/deliverables/G-10_C79_C140_sensor_specs.md` | 通過 | | 審查 1：通過，12/18 已合併，待整合；後續項目見 docs/gemini-review/G-10-review-1.md |
| G-11 | C64 | 五組 3D 資產（Super Heavy V3、Ship V3、Raptor 3 與 RVac 3、發射塔與發射台、捕捉臂與滑車）的外觀細節清單：依公開照片逐項列出看得到的細節（例如格柵翼、熱分離環開孔、管線槽、焊縫、隔熱瓦分區、襟翼鉸鏈、X 型斜撐），每項附照片網址、拍攝時間與照片中的位置。通過條件：每組資產至少 4 張參考照片（側面、底部或引擎艙、近景、官方直播），每個細節至少一張照片可見；repo 只存網址與文字，不存第三方照片（裁定 21 第 5 點） | `docs/gemini/deliverables/G-11_C64_detail_list.md` | 通過 | | 審查 1：通過，12/18 已合併，待整合；後續項目見 docs/gemini-review/G-11-review-1.md |
| G-12 | C40、C62 | 獨立複核：(1) 依規格 §8.5 與裁定 18、21 檢查目前的模型與頁面是否出現 SpaceX 標誌或商標；(2) 依 C62 抽查 `data/reports/secondary_only.json` 與 `flagged_values.json` 中的每一筆，確認標註與來源一致。通過條件：每個發現附檔案路徑與行號或頁面位置；只回報，不改檔案 | `docs/gemini/deliverables/G-12_C40_C62_audit.md` | 通過 | | 審查 1：通過，12/18 已合併，待整合；後續項目見 docs/gemini-review/G-12-review-1.md |
| G-13 | C126 | 地球外觀開源資料的授權與規格查證（Nicholas 12/8 要求用開源地球 3D 模型，規格 rev 365 C126）：(1) NASA「Earth 3D Model」Earth_1_12756.glb 與「Earth with Clouds」EarthClouds_1_12756.glb 的授權（NASA 媒體使用規範是否適用）、貼圖解析度與底圖來源；(2) NASA Blue Marble Next Generation 的使用條款與正式 credit 寫法；(3) Copernicus DEM GLO-30 授權條款原文與 Starbase（約 25.99°N, 97.15°W）所在圖塊是否在 Public 版；(4) GEBCO 最新網格、NASA Black Marble 夜間燈光、雲層圖的授權、版本與下載網址；(5) 另找至少兩個開源地球模型或貼圖作參考。通過條件：每項附授權原文摘錄與網址；授權不明的標【找不到】並寫 search_log | `docs/gemini/deliverables/G-13_C126_earth_sources.md` | 通過 | | 審查 1：通過，12/18 已合併，待整合；後續項目見 docs/gemini-review/G-13-review-1.md |
| G-14 | C104 | 為 Duet D-01（地球模型）提供原文摘錄，附頁碼或表號：(1) NGA TR8350.2（WGS84）的定義常數 a、1/f、GM、ω 與導出量 b、e² 的表值；(2) IERS Conventions 2010（TN36）的地球自轉角 ERA 公式與章節頁碼；(3) EGM2008 官方係數檔的正規化 C̄20、C̄30、C̄40 數值與其參考常數；(4) 低精度日月星曆（Meeus《Astronomical Algorithms》或 Montenbruck & Gill《Satellite Orbits》）的公式與係數表、版次與頁碼；(5) 太陽常數（TSI）的公開來源。通過條件：每項附原文摘錄、文件版本、頁碼與網址；讀不到的標【找不到】並寫 search_log | `docs/gemini/deliverables/G-14_C104_earth_constants.md` | 通過 | | 審查 1：通過，12/18 已合併，待整合；後續項目見 docs/gemini-review/G-14-review-1.md |
| G-15 | C108 | 為 Duet D-28（激波層輻射加熱）提供來源：(1) 設法取得 Tauber, M. E. & Sutton, K. (1991), "Stagnation-point radiative heating relations for Earth and Mars entries", Journal of Spacecraft and Rockets 28(1) 的原文，摘錄地球大氣的關聯式、係數表與原文寫的速度、密度、鼻半徑適用範圍（附頁碼）；(2) 獨立轉錄 Sutton & Hartung 1990（NASA TM-102652）中輻射加熱的係數表，逐格附頁碼與表號，不參考 Duet 的轉錄；(3) Apollo 4（Ried 1972）或 FIRE II 飛試輻射熱流數據的出處與頁碼。通過條件：每項附原文摘錄、版本、頁碼與網址；讀不到的標【找不到】並寫 search_log；轉錄表由監督與 Duet D-28 的轉錄逐格比對 | `docs/gemini/deliverables/G-15_C108_radiative_heating.md` | 通過 | | 審查 1：通過，12/18 已合併，待整合；後續項目見 docs/gemini-review/G-15-review-1.md |
| G-16 | C127 | 為 Duet D-36（噴流馬赫盤）與 D-89 提供來源：(1) 取得 Crist, S., Sherman, P. M. & Glass, D. R. (1966), "Study of the highly underexpanded sonic jet", AIAA Journal 4(1)，或 Ashkenas, H. & Sherman, F. S. (1966)（Rarefied Gas Dynamics 第 4 屆會議論文集）的原文，摘錄馬赫盤位置關聯式（常數是 0.67 或其他值）、適用的壓力比與 γ 範圍，以及作者自述的資料散布（附頁碼與圖號）；(2) 找燃氣 γ 不是 1.4（例如火箭排氣、γ 約 1.2）的欠膨脹噴流馬赫盤量測數據，附條件與頁碼。通過條件：每項附原文摘錄、版本、頁碼與網址；讀不到的標【找不到】並寫 search_log；不得把二手重述當原文 | `docs/gemini/deliverables/G-16_C127_mach_disk.md` | 通過 | | 審查 1：通過，12/18 已合併，待整合；第 5 項改標【二手】；D-36 改用一手 0.67。見 docs/gemini-review/G-16-review-1.md |
| G-17 | C101 | 取得 Jiang 等 2022（Entropy 24(6), 836，MDPI 開放取用）原文，摘錄與稀薄流到連續流橋接相關的係數、圖表與適用範圍（Kn、Ma、外形），附頁碼、圖號與作者自述的不確定度；說明它和 Starship 外形的相似性與差異。通過條件：每項附原文摘錄、DOI 與頁碼；讀不到的標【找不到】並寫 search_log | `docs/gemini/deliverables/G-17_C101_jiang2022.md` | 通過 | | 審查 1：通過，12/18 已合併，待整合；來源等級改 primary；式 (27) 的 M∞ 次方須對頁面影像確認。見 docs/gemini-review/G-17-review-1.md |
| G-18 | C140 | 重讀 Taber Industries Model 2911 壓力感測器規格書，逐字摘錄 static error band 與 total error band 的原文定義、數值、適用溫度範圍與頁碼，說明兩者是否包含偏差、溫度效應與非線性（供 D-83 拆分偏差與雜訊）。通過條件：原文摘錄、文件版次、頁碼與網址；讀不到的標【找不到】並寫 search_log | `docs/gemini/deliverables/G-18_C140_taber2911.md` | 通過 | | 審查 1：通過，12/19 已合併，待整合；據此 D-83 改正。見 docs/gemini-review/G-18-review-1.md |
| G-19 | C105 | 找 TM-2008-215633 引用的 NASA 1997 陣風（離散陣風或垂直飛行）模型原始文件，摘錄係數 k 的原文值（2.7 或 2.8）、式號與頁碼；若原始文件與 TM-2008 的印刷值不同，兩者都列出並說明差異。通過條件同上 | `docs/gemini/deliverables/G-19_C105_gust_k.md` | 通過 | | 審查 1：通過；「製表誤代 2.7」改稱推定；我方文字層核對 §6.2 未完成，依 Gemini 300 dpi 影像核對。12/19 已合併，待整合。見 docs/gemini-review/G-19-review-1.md |
| G-20 | C105 | 低優先：找 MIL-F-8785C 的公開副本（DTIC 或其他官方鏡像），記錄網址、版次、頁數與 PDF 的 SHA-256；不轉錄數值（監督第 7 輪：本派工不帶數值）。通過條件：網址與 SHA-256 可重現 | `docs/gemini/deliverables/G-20_C105_mil_f_8785c.md` | 通過 | | 審查 1：通過，12/19 已合併，待整合。見 docs/gemini-review/G-20-review-1.md |
| G-21 | C44 | C44 第 3 部分（授權條款）。優先序最低，排在其他派工之後。讀 A 類每個來源（repo 或網頁實際存放、轉發或渲染其檔案的來源，例如 DEM 柵格、AWS 開放資料、ICGEM 重力模型、PROJ 網格、NRLMSISE 輸出、IERS 與 CelesTrak 資料檔、NASA 地球模型、Flickr 與 CC 影像；完整清單以 D-107 的 licence_facts_scan 報告為準，報告未合併前先依 data/reference/licenses.yaml 的「待查證」條目判斷）的授權或使用條款頁，以及 FAA、NASA（含 4 筆沒有 determination 的 NTRS 紀錄）與 NIST 的網站政策。每筆記錄條款網址、相關條文原句、讀取日期、對本專案用途（公開網頁，存放或渲染該資料）的結論。只用一手頁面，憑記憶的授權不算；讀不到的標【找不到】並附 search_log；不得把第三方檔案放進 repo。通過條件：每個 A 類來源與三個機構政策都有條款網址、原句與日期，或【找不到】加 search_log | `docs/gemini/deliverables/G-21_C44_licence_terms.md` | 通過 | [PR #111](https://github.com/shiropai/starship-sim/pull/111) | 審查 1：條款查證齊全；CelesTrak 無再散布條款，建議改用 GFZ 合併檔（CC BY 4.0，不取太陽黑子數）；NRLMSISE 檔頭由製作端確認。12/22 已合併，待整合。見 docs/gemini-review/G-21-review-1.md |
| G-22 | C34、C85、C87 | 質量補全：`data/vehicle.yaml` 仍是 unverified 的 Ship 乾重（Block 2 與 V3）、Block 2 推進劑質量（Wikipedia 正文 3,650 t 與資訊框 3,400 t 互相矛盾，找出各自的原始出處）、V4 高度（Musk 約 70 m 的貼文是否指 Ship）。先讀各條目的 search_log，已查過的官方頁不必重查；這次可擴大到 SpaceX 簡報與直播口述、FAA 文件附錄、Musk 貼文與訪談。通過條件：每個值附文件或頁面網址、頁碼或時間戳、原文摘錄與讀取日期；非官方來源（Musk 貼文、訪談、媒體、愛好者量測）可以列，但必須標【非正規】並寫明出處；找不到的寫【找不到】與 search_log；不得給沒有來源的數字，不得把第三方檔案放進 repo | `docs/gemini/deliverables/G-22_C34_mass.md` | 通過 | [PR #112](https://github.com/shiropai/starship-sim/pull/112) | 審查 1：Block 2 推進劑 3,400 t 可改 sourced；V3 Ship 乾重仍找不到；論壇 161 t 與我方校準同源，不得當先驗或佐證。12/22 已合併，待整合。見 docs/gemini-review/G-22-review-1.md |
| G-23 | C77、C32 | 塔臂（筷子）資料補全：`data/tower.yaml` 13 個 unverified 值（張開角、最大偏航角速率、致動延遲、阻尼、合攏容差、逾時、commit margin、硬撞擊速度、接近時間、臂軌與承接銷摩擦係數）。查 SpaceX 與 Starbase 的專利（Google Patents、USPTO）、FAA 文件、官方影片與直播（只列影片網址與夾臂動作的時間戳，供製作端逐格量測，不自己量）；摩擦係數與液壓致動器反應時間可找工程手冊的類比值（附書名、版次、頁碼，標【類比】並寫相似性理由）。通過條件：每個值附文件或頁面網址、頁碼或時間戳、原文摘錄與讀取日期；非官方來源（Musk 貼文、訪談、媒體、愛好者量測）可以列，但必須標【非正規】並寫明出處；找不到的寫【找不到】與 search_log；不得給沒有來源的數字，不得把第三方檔案放進 repo | `docs/gemini/deliverables/G-23_C77_tower_arms.md` | 通過 | [PR #113](https://github.com/shiropai/starship-sim/pull/113) | 審查 1：11 項找不到成立；閥門響應只當下界；影片清單只有 Pad 1，C77 應優先量 Flight 15（Pad 2）〔監督 12/22-g 改為只量 Flight 5、7（Pad 1）〕。12/22 已合併，待整合。見 docs/gemini-review/G-23-review-1.md |
| G-24 | C101 | 氣動類比補全：(1) `data/aero_analogs.yaml` 稀薄流橋接式的 Shuttle 常數 a1、a2，原始文獻 Blanchard & Buck 1986（NTRS 19860039292 無 PDF），找引用並列出這兩個常數的其他論文（附頁碼與原文）；(2) 上升段絕對氣動係數：Ares I 與 SLS 的公開版已移除絕對值（G-05），改找 Saturn V、Saturn IB 或 Ares I-X 飛行後重建等公開了絕對 C_A、C_N 對馬赫數的 NASA 報告（附圖表號、頁碼、適用馬赫數與攻角）。不重查 G-05 與 G-17 已交的來源。通過條件：每個值附文件或頁面網址、頁碼或時間戳、原文摘錄與讀取日期；非官方來源（Musk 貼文、訪談、媒體、愛好者量測）可以列，但必須標【非正規】並寫明出處；找不到的寫【找不到】與 search_log；不得給沒有來源的數字，不得把第三方檔案放進 repo | `docs/gemini/deliverables/G-24_C101_aero_analogs.md` | 通過 | [PR #114](https://github.com/shiropai/starship-sim/pull/114) | 審查 1：a1、a2 兩端驗算相符；Saturn V 讀圖自洽，但入庫前要像素級數位化並對 57 % 檢查點；只用前體 C_Af。12/22 已合併，待整合。見 docs/gemini-review/G-24-review-1.md |
| G-25 | C23、C57、C61 | 推進劑入口溫度（C23、C57、C61 待補依據的原因）：Starship 加注時 LOX 與液態甲烷的過冷溫度或密度（SpaceX 官方說法、FAA 文件中的推進劑廠與過冷器描述、直播口述）。G-04 已交的是 SSME 與 RD-170 的類比值，本件只找 Starship 或 Raptor 本身的值；只找到類比時寫明，不重複 G-04。通過條件：每個值附文件或頁面網址、頁碼或時間戳、原文摘錄與讀取日期；非官方來源（Musk 貼文、訪談、媒體、愛好者量測）可以列，但必須標【非正規】並寫明出處；找不到的寫【找不到】與 search_log；不得給沒有來源的數字，不得把第三方檔案放進 repo | `docs/gemini/deliverables/G-25_C23_propellant_temperature.md` | 通過 | [PR #116](https://github.com/shiropai/starship-sim/pull/116) | 審查 1：找不到成立，維持 G-04 類比；CoolProp 核對：甲烷最多增密 6.9 %，「10–12 %」不能套到甲烷。12/22 已合併，待整合。見 docs/gemini-review/G-25-review-1.md |
| G-26 | C99、C75 | Raptor 3 未公開值：海平面比衝、燃燒室壓力，以及預燃室與渦輪入口溫度的上限（富燃與富氧兩側）。官方沒有的可以列 Musk 貼文與訪談（標【非正規】）；溫度上限可另列全流量分級燃燒或同類引擎（SSME 預燃室、RD-180 富氧渦輪）的文獻類比值，標【類比】。G-04 已交的泵出口壓力、Pc、渦輪壓比與效率不重查。通過條件：每個值附文件或頁面網址、頁碼或時間戳、原文摘錄與讀取日期；非官方來源（Musk 貼文、訪談、媒體、愛好者量測）可以列，但必須標【非正規】並寫明出處；找不到的寫【找不到】與 search_log；不得給沒有來源的數字，不得把第三方檔案放進 repo | `docs/gemini/deliverables/G-26_C99_raptor3_unpublished.md` | 通過 | [PR #115](https://github.com/shiropai/starship-sim/pull/115) | 審查 1：4 項找不到成立；350 bar 是 2023 試車值；溫度類比只列報告對照，不當門檻（裁定 26）。12/22 已合併，待整合。見 docs/gemini-review/G-26-review-1.md |
| G-27 | C31、C34、C35 | 驗證用事件時刻：Block 2（Flight 7、8、10、11）與 V3（Flight 12 到 15）各次飛行的官方直播與 SpaceX 飛行頁上的事件時刻，以 T+ 秒列出：MECO、熱分離、boostback 起訖、助推器著陸點火與捕捉或濺落、SECO、再入、翻轉、著陸點火（含 3 降 2）。每個時刻註明是實際讀數（直播畫面時戳，附影片網址與時間碼）或計畫值。另查 Flight 14 的構型（V3 或 Block 2；`data/validation.yaml` 目前寫未確認），附一手來源。G-02 已交的 UTC 發射時刻不重查。通過條件：每個值附文件或頁面網址、頁碼或時間戳、原文摘錄與讀取日期；非官方來源可以列，但必須標【非正規】並寫明出處；類比值標【類比】並寫相似性理由；找不到的寫【找不到】與 search_log；不得給沒有來源的數字，不得把第三方檔案放進 repo | `docs/gemini/deliverables/G-27_C31_event_times.md` | 通過 | [PR #118](https://github.com/shiropai/starship-sim/pull/118) | 審查 1：計畫值全部對過；F14 確認為 V3；F7 有 6 筆實測值誤標 planned: true，須更正；計畫值不得當驗證目標。12/22 已合併，待整合。見 docs/gemini-review/G-27-review-1.md |
| G-28 | C132 | TPS 物性與試驗資料：Starship 隔熱瓦的材料與結構（瓦片材質、厚度、塗層、背襯或燒蝕備援層、瓦縫寬度；SpaceX 官方說法或【非正規】），以及可當類比的 Shuttle 瓦材（LI-900、LI-2200、AETB、TUFI、RCG 塗層）的熱傳導率、比熱、密度、放射率隨溫度的表（NASA TPSX 或 NASA 報告，附表號、頁碼、溫度範圍）。另找可供 C132 比對的公開電弧風洞或飛行熱滲入試驗（附試驗條件與量測位置）。不重查 G-07、G-08、G-15 已交的加熱率來源。通過條件：每個值附文件或頁面網址、頁碼或時間戳、原文摘錄與讀取日期；非官方來源可以列，但必須標【非正規】並寫明出處；類比值標【類比】並寫相似性理由；找不到的寫【找不到】與 search_log；不得給沒有來源的數字，不得把第三方檔案放進 repo | `docs/gemini/deliverables/G-28_C132_tps_properties.md` | 通過 | [PR #119](https://github.com/shiropai/starship-sim/pull/119) | 審查 1：LI-900／LI-2200 可用；AETB-8 導熱係數兩份來源差 2.3 倍（0.284 對約 0.65），TUFI 差 2 倍，查明前不得使用。12/22 已合併，待整合。見 docs/gemini-review/G-28-review-1.md |
| G-29 | C133 | TVC 與熄火：Raptor 的擺動角範圍、擺動角速率與致動器形式（SpaceX 說法為電動 TVC，查一手或【非正規】來源）；可當類比、公開了頻寬與速率的電動機械 TVC 致動器規格（例如 Vega 或其他運載器的 EMA 論文，附頁碼）；引擎熄火時推力衰減的時間常數或曲線（同類液體引擎的公開關機瞬態，附圖號）。通過條件：每個值附文件或頁面網址、頁碼或時間戳、原文摘錄與讀取日期；非官方來源可以列，但必須標【非正規】並寫明出處；類比值標【類比】並寫相似性理由；找不到的寫【找不到】與 search_log；不得給沒有來源的數字，不得把第三方檔案放進 repo | `docs/gemini/deliverables/G-29_C133_tvc_shutdown.md` | 通過 | [PR #117](https://github.com/shiropai/starship-sim/pull/117) | 審查 1：C133 須用 f_n = 3.1–3.5 Hz（由 −3 dB 頻寬換算，重現 1 Hz 延遲 20–25°），不可直接用 4 Hz；熄火推力用查表。12/22 已合併，待整合。見 docs/gemini-review/G-29-review-1.md |
| G-30 | C127 | 特效與音效的物理依據：(1) Starship 發射噪音的公開量測或預測（FAA 環境評估附錄的噪音研究，各距離的 OASPL、最大聲壓與頻譜，附表號與頁碼），供音量校正；(2) 甲烷與液氧噴流的火焰顏色與發光來源（CH、C₂、OH 譜線、無煙灰）的文獻；(3) 貯箱外結霜線與推進劑液位關係的依據。不重查 G-16 的馬赫盤來源。通過條件：每個值附文件或頁面網址、頁碼或時間戳、原文摘錄與讀取日期；非官方來源可以列，但必須標【非正規】並寫明出處；類比值標【類比】並寫相似性理由；找不到的寫【找不到】與 search_log；不得給沒有來源的數字，不得把第三方檔案放進 repo | `docs/gemini/deliverables/G-30_C127_effects_audio.md` | 通過 | [PR #125](https://github.com/shiropai/starship-sim/pull/125) | 審查 1：Gee 式 (1) 重算相符；5 km 的 132.2 與公式不符，改用實測 131.5；η 定義差 4.6 dB 不可混用；103 MN 不是 V3（80.8 MN）。12/22 已合併，待整合。見 docs/gemini-review/G-30-review-1.md |
| G-31 | C126 | 環境渲染的物理參數：(1) 大氣散射的 Rayleigh 與 Mie 係數、尺度高度、臭氧吸收（一手來源如 Bruneton & Neyret 2008、Hillaire 2020，附式號與頁碼）；(2) Brownsville 或最近站點的氣溶膠光學厚度（AERONET 等公開資料，附站名、資料版本與授權條款）；(3) 太陽位置演算法（NREL SPA 文件與精度）；(4) 墨西哥灣海面反照率與粗糙度的文獻值。只交來源與數值，不下載柵格或影像進 repo；授權寫清楚，供 C44 的授權登記使用。通過條件：每個值附文件或頁面網址、頁碼或時間戳、原文摘錄與讀取日期；非官方來源可以列，但必須標【非正規】並寫明出處；類比值標【類比】並寫相似性理由；找不到的寫【找不到】與 search_log；不得給沒有來源的數字，不得把第三方檔案放進 repo | `docs/gemini/deliverables/G-31_C126_environment_rendering.md` | 通過 | [PR #126](https://github.com/shiropai/starship-sim/pull/126) | 審查 1：Hillaire 表 1 的 Mie 吸收 4.40e-6 不可用，依作者程式改 0.444e-6；霾量要由 AERONET 光學厚度反推；spa.c 不得入 repo。12/22 已合併，待整合。見 docs/gemini-review/G-31-review-1.md |
| G-32 | C132 | 查明 AETB-8 與 TUFI 導熱係數的原始出處。Myers 2000（表 22、24）與 TPSX（表 A-2）差約 2 倍：AETB-8 在 1783 K、1 atm 為 0.284 對約 0.65 W/(m·K)；TUFI 為 0.574 對 1.13–1.22 W/(m·K)，而且 TPSX 自標 predicted，數值又與 RCG 完全相同。找出 TPSX 這兩筆引用的原始文件、量測方法（方向、壓力、氣體、試片密度）與修訂紀錄，說明差異原因；另找第三份獨立來源比對。先讀 `docs/gemini-review/G-28-review-1.md`。通過條件：每個值附文件、表號、頁碼、原文摘錄、單位換算與讀取日期；查不到原因就寫【找不到】與 search_log，不得自行挑一組 | `docs/gemini/deliverables/G-32_C132_aetb8_tufi_conductivity.md` | 通過 | [PR #157](https://github.com/shiropai/starship-sim/pull/157)；經整合分支 [PR #164](https://github.com/shiropai/starship-sim/pull/164) 合併 | 審查 1：通過；兩組數值仍不得直接採用。12/25 已合併，待整合。見 docs/gemini-review/G-32-review-1.md |
| G-33 | C46、C84 | 找 RVac 2（Raptor 2 真空版，Block 2 Ship 使用，真空推力 258 tf）的噴嘴出口直徑或面積比。模型只用推力校準，隱含面積比 118.4、直徑 2.41 m，需要獨立出處核對。查 SpaceX 官方頁與歷史存檔（注意各版載具頁的日期，頁面標示的是哪一代）、官方影片與簡報、FAA 文件、Musk 貼文與訪談。官方現行載具頁的 2.3 m 沒有標版本，不得直接當成 RVac 2 的值；若找到能證明版本的證據（例如 V2 時期的頁面存檔），附存檔網址與日期。2.3 m 與 2.41 m 都不是要湊的目標，查到什麼寫什麼。照片估計要標【依照片估計】並附比例尺與不確定度。通過條件：每個值附頁面網址、頁碼或時間戳、原文摘錄、讀取日期與所屬引擎版本；非官方來源標【非正規】；找不到就寫【找不到】與 search_log | `docs/gemini/deliverables/G-33_C46_rvac2_exit_diameter.md` | 通過 | [PR #156](https://github.com/shiropai/starship-sim/pull/156)；經整合分支 [PR #164](https://github.com/shiropai/starship-sim/pull/164) 合併 | 審查 1：通過；2.3 m 使用前先看過存檔頁，面積比不改。12/25 已合併，待整合。見 docs/gemini-review/G-33-review-1.md |
| G-40 | C107 | **每份先只看封面與第 2 頁的散布聲明，寫限美國政府機構或列密等的，就關掉、只留標題，不要往下讀。DTIC 那三份不能先假設是公開的。** 襟翼與鼻錐的直接量測，高超音速與低速段（監督裁定 49 第 5、8 節；三方搜尋裡的 Gemini 那一方）：(1) 後襟翼或機身襟翼在馬赫 5 以上、攻角 30° 以上的力或力矩增量，要有轉角與外形尺寸，至少查太空梭襟副翼與機身襟翼、升力體（含 HL-20）、翼身組合體；(2) 鈍頭錐或尖拱加圓柱，馬赫 5 以上、攻角 30° 以上的俯仰力矩或壓力中心；(3) 馬赫 0.2–2.0、攻角 60–90°，長筒機身加襟翼或短翼的力與力矩增量（監督裁定 83、88；這是三方查找之一，低速段的推論值要等它回來、監督端確認後才產生）。每筆附報告編號、頁碼、馬赫、攻角、轉角、參考長度與力矩參考點，標 `analog`；CFD 結果另列，不算量測。每次搜尋寫日期、來源、關鍵字與結果；打不開的寫「未讀」，不算找不到。不得用 Flight 8、11、13、15、16 的資料。只記有沒有這份量測、在哪一頁、外形與條件、自述誤差，不要抄係數的數值，也不要寫計算和量測差多少（裁定 49：名單與點凍結後才讀數，由製作端讀）。不要搜尋 Starship 飛行新聞，只查風洞與太空梭類的報告。從一開始就記逐字的查詢字串與結果數。優先試這幾份前兩位打不開的：AEDC-TR-73-2 高超音速升力體（AD0756499）、AGARD Aerodynamic Characteristics of Controls（ADA079292）、鈍錐側面襟翼（Springer 10.1134/S0015462807010139）、圓柱自由飛（Seltner 等 2021，10.1007/s00348-021-03269-6）、AFATL 鼻錐加圓柱（AD0742232）、尖拱圓柱受力與力矩（ResearchGate 290548906）、AIAA 83-0213 全文、IXV 力與力矩試驗全文（10.1007/s00193-011-0326-y）。低速段另請試讀規格端打不開的四份（監督裁定 91），順序在上面幾份之後：ADA054349、ADA070250（AFFDL-TR-76-55）、ADA318705、DMS-DR-1177 第 1 冊（NTRS 19720005229）。仍打不開的逐份列「未讀」。封面標示限制散布的報告不要讀。先讀既有紀錄，不重查同一個來源：`docs/findings/C107_coefficient_tables_method.md` 第 7 節（製作端）與 `docs/findings/C107_second_search_log.md`（規格端）。用不同的來源或關鍵字；兩份紀錄裡註明「只留標題」的報告不要開。通過條件：每筆寫明有沒有這份量測、頁碼、外形、條件與讀取日期，**交付檔的「數值」欄一律寫「不抄」**；只看到摘要的寫「未讀」；search_log 記逐字的查詢字串、日期與結果數；不得把第三方檔案放進 repo | `docs/gemini/deliverables/G-40_C107_flap_nose_measurements.md` | 通過 | [PR #177](https://github.com/shiropai/starship-sim/pull/177) | 審查 1：通過，照更正入庫。見 docs/gemini-review/G-40-review-1.md |
| G-39 | C32、C77、C90 | 塔臂控制用的三個類比，併成一件（監督裁定 34、35）：(1) 電動整機的反應時間，含馬達、減速與大慣量負載，至少兩個系統；(2) 感測週期；(3) 角度感測誤差。每筆附頁碼、負載大小與量測條件，標 `analog`。只給電動的 Pad 2 用；單一閥門或馬達的時間、加速時間都不能當整機反應時間。側向間隙由我們的幾何模型算，不查。先讀既有紀錄，不重查同一個來源：`docs/gemini/deliverables/G-23_C77_tower_arms.md`、`data/reference/pad2_arms/`、裁定 34 與 35。已知：G-23 只有液壓閥本體 0.009–0.25 s，只給液壓的 Pad 1，而且是下界，整臂的反應時間沒有找到；土星五號擺臂與起重機的資料是整段轉動時間或加速時間，都不是反應時間，不要重查。通過條件：每個值附文件、頁碼（或表號、圖號）、原文摘錄與讀取日期；類比值標【類比】並寫相似性理由；非官方來源標【非正規】；只看到摘要或搜尋結果的寫「未讀」，不算讀過，也不算找不到；找不到的寫【找不到】與 search_log（逐字的查詢字串、日期、結果數）；不得給沒有來源的數字，不得把第三方檔案放進 repo | `docs/gemini/deliverables/G-39_C32_arm_control_analogs.md` | 通過 | [PR #176](https://github.com/shiropai/starship-sim/pull/176) | 審查 1：通過，照更正入庫。見 docs/gemini-review/G-39-review-1.md |
| G-34 | C111、C135 | 格柵翼鉸鏈力矩的量測值；跨音速阻塞的馬赫範圍與法向力損失。先開 OSTI 1146211 與 DTIC 報告（Duet 沒讀到）。先讀既有紀錄，不重查同一個來源：`data/reference/c111/`。通過條件：每個值附文件、頁碼（或表號、圖號）、原文摘錄與讀取日期；類比值標【類比】並寫相似性理由；非官方來源標【非正規】；只看到摘要或搜尋結果的寫「未讀」，不算讀過，也不算找不到；找不到的寫【找不到】與 search_log（逐字的查詢字串、日期、結果數）；不得給沒有來源的數字，不得把第三方檔案放進 repo | `docs/gemini/deliverables/G-34_C111_grid_fin_hinge.md` | 通過 | [PR #178](https://github.com/shiropai/starship-sim/pull/178) | 審查 1：通過，照更正入庫。見 docs/gemini-review/G-34-review-1.md |
| G-36 | C131 | Deere 2011 轉引的羽流誘導分離飛行數據原始報告（AS-506 飛行評估報告）。NTRS 三種查法都找不到，直接換來源找，不重查 NTRS。先讀既有紀錄，不重查同一個來源：`data/reference/c131/`。通過條件：每個值附文件、頁碼（或表號、圖號）、原文摘錄與讀取日期；類比值標【類比】並寫相似性理由；非官方來源標【非正規】；只看到摘要或搜尋結果的寫「未讀」，不算讀過，也不算找不到；找不到的寫【找不到】與 search_log（逐字的查詢字串、日期、結果數）；不得給沒有來源的數字，不得把第三方檔案放進 repo | `docs/gemini/deliverables/G-36_C131_plume_induced_separation.md` | 通過 | [PR #180](https://github.com/shiropai/starship-sim/pull/180) | 審查 1：通過，照更正入庫。見 docs/gemini-review/G-36-review-1.md |
| G-35 | C134 | LOX 或液態甲烷供應管的穩態摩擦壓降量測表（NBS 9264 只有曲線）。先讀既有紀錄，不重查同一個來源：`data/reference/c134/`。通過條件：每個值附文件、頁碼（或表號、圖號）、原文摘錄與讀取日期；類比值標【類比】並寫相似性理由；非官方來源標【非正規】；只看到摘要或搜尋結果的寫「未讀」，不算讀過，也不算找不到；找不到的寫【找不到】與 search_log（逐字的查詢字串、日期、結果數）；不得給沒有來源的數字，不得把第三方檔案放進 repo | `docs/gemini/deliverables/G-35_C134_feedline_pressure_drop.md` | 通過 | [PR #179](https://github.com/shiropai/starship-sim/pull/179) | 審查 1：通過，照更正入庫。見 docs/gemini-review/G-35-review-1.md |
| G-38 | C110 | 核對 SP-106 圖表轉引的原始晃動試驗報告。先讀既有紀錄，不重查同一個來源：`data/reference/slosh/`。通過條件：每個值附文件、頁碼（或表號、圖號）、原文摘錄與讀取日期；類比值標【類比】並寫相似性理由；非官方來源標【非正規】；只看到摘要或搜尋結果的寫「未讀」，不算讀過，也不算找不到；找不到的寫【找不到】與 search_log（逐字的查詢字串、日期、結果數）；不得給沒有來源的數字，不得把第三方檔案放進 repo | `docs/gemini/deliverables/G-38_C110_slosh_original_reports.md` | 通過 | [PR #182](https://github.com/shiropai/starship-sim/pull/182) | 審查 1：通過，照更正入庫。見 docs/gemini-review/G-38-review-1.md |
| G-37 | C106 | SLS 第一彎曲模態的絕對頻率與阻尼。已有 Saturn V AS-503 可當類比，沒有也不擋。先讀既有紀錄，不重查同一個來源：`data/reference/c106/`。通過條件：每個值附文件、頁碼（或表號、圖號）、原文摘錄與讀取日期；類比值標【類比】並寫相似性理由；非官方來源標【非正規】；只看到摘要或搜尋結果的寫「未讀」，不算讀過，也不算找不到；找不到的寫【找不到】與 search_log（逐字的查詢字串、日期、結果數）；不得給沒有來源的數字，不得把第三方檔案放進 repo | `docs/gemini/deliverables/G-37_C106_sls_bending_mode.md` | 通過 | [PR #181](https://github.com/shiropai/starship-sim/pull/181) | 審查 1：通過，照更正入庫。見 docs/gemini-review/G-37-review-1.md |
