# Gemini 派工封存

從 [Gemini.md](../../Gemini.md) 原樣搬來的歷史，內文的相對路徑以儲存庫根目錄為準。派工表只留已整合的 20 件；交付檔已合併、但還沒寫進資料、程式或測試的 20 件仍是「通過」，在 Gemini.md 的派工表。使用前先看 Gemini.md 的「第 9 輪的數值更正」。

2026-12-29 逐件核對（監督審查 12/29-b 第 3 節）。已整合只表示下面這些部分寫進去了，不表示交付檔的每一項都用了：

| 派工編號 | 用在哪裡 |
| --- | --- |
| G-04 | `data/reference/raptor/c99_reference_engines.yaml` 的參考值，`data/vehicle.yaml` 的泵與渦輪效率、噴注器壓降 |
| G-07 | `data/entry.yaml` 的進入點散布（第 13、14 列） |
| G-08 | `data/reference/c108_catalysis/brackets.yaml` 的催化壁三檔（第 10、11 列），由 `C108_catalytic_brackets.rs` 讀 |
| G-09 | `data/reference/licenses.yaml` 的 ERA5 授權依據（第 9 項） |
| G-10 | `data/sensors.yaml` 與 `data/reference/sensors/c79_c140_records.yaml`：IMU 改用 STIM377H |
| G-12 | `data/sensors.yaml` 的標註更正，`C62_scan_scope.test.ts`、`C94_auditor_gaps.test.ts` |
| G-14 | `data/earth.yaml` 與 `core/src/env/earth.rs` 的常數核對 |
| G-15 | `data/reference/c108/tm102652_capture.md`：624 列逐格比對 |
| G-17 | `data/reference/aero_analogs/jiang2022/`，由 `C101_jiang2022.test.ts` 讀 |
| G-18 | `data/sensors.yaml` 的壓力感測器白雜訊（第 8、10 列） |
| G-19 | `data/reference/tm2008_table2_70_71.yaml` 與 `C105_wind_turbulence.rs` 的陣風 k 值判定 |
| G-20 | `data/reference/mil_f_8785c.yaml` 的來源與 SHA-256 |
| G-22 | `data/vehicle.yaml` 的 Block 2 助推器推進劑 3,400 t |
| G-27 | `data/validation.yaml` 的 Flight 14 構型；`planned` 標示的更正由 `C130_launch_times_and_orbit.test.ts` 檢查 |
| G-30 | `data/reference/c127_starship_noise/measurements.yaml`：噪音部分；火焰與結霜還沒用 |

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

## 派工表

| 派工編號 | CH | 派工內容 | 交付檔 | 狀態 | Gemini 回報 | 監督意見 |
| --- | --- | --- | --- | --- | --- | --- |
| G-01 | C97 | 讀 `data/vehicle.yaml` 中所有標 unofficial 的數值（約 20 筆），逐筆在 SpaceX 官方頁、FAA 2025/04 Tiered EA、2026/01 LC-39A EIS、2026/02 RTLS EA 查一手來源；另查 Raptor 最低節流 40% 的一手來源。通過條件：每筆是「找到一手（附頁碼）」或「找不到（附 search_log）」 | `docs/gemini/deliverables/G-01_C97_vehicle_sources.md` | 已整合 | [PR #2](https://github.com/shiropai/starship-sim/pull/2)（2 輪）：20 筆 unofficial 逐筆查證；Ship 推進劑 1,500 t 找到 2025-05-30 官網存檔直接值，Raptor 3 2024 目標值找到 @SpaceX 原貼文。已合併（90241e4）；整合中（Claude 2026-12-08：存檔三頁與貼文已在瀏覽器核對，ship.propellant_mass 與 raptor3_2024_target 改 sourced），CI 全綠於 42a2b2a（de05a54 起的整合）。 | docs/gemini-review/G-01-review-1.md、[G-01-review-2.md](docs/gemini-review/G-01-review-2.md)（通過） |
| G-02 | C130 | Flight 10、11、13、15 的 UTC 發射時刻，各以官方直播時戳、FAA NOTAM 或 Space-Track TLE 歷元確認；計畫時間軸標明是計畫值；Flight 11 軌道根數讀 JSR #850 並與 CelesTrak 比對；`data/ascent.yaml` 的 perigee_min、perigee_max 找一手來源。通過條件：每個值附一手來源或明確降級並寫理由 | `docs/gemini/deliverables/G-02_C130_launch_times.md` | 已整合 | [PR #4](https://github.com/shiropai/starship-sim/pull/4)：Flight 10、11、13 發射時刻一手、Flight 15 GCAT、Flight 11 軌道與 perigee 為 JSR #850 獨立估計、計畫時間軸標計畫值。整合（Claude，2026-12-06，c95d5ba）：已寫入 entry.yaml、vehicle.yaml、ascent.yaml；SpaceX 頁面已在瀏覽器核對；C130 打勾（f1ba884）。 | [G-02-review-1.md](docs/gemini-review/G-02-review-1.md)（通過） |
| G-03 | C96 | 發射台（Starbase Pad 1、Pad 2）的 WGS84 座標：查 FCC 實驗執照申請（ELS）的天線座標、FAA 空域公告或其他一手文件。FAA 2022 PEA、其附錄 B 與 2025 EA 附錄 B 已確認沒有座標，不必重查。通過條件：找到一手座標（附文件編號與頁碼），或寫完整 search_log | `docs/gemini/deliverables/G-03_C96_pad_coordinates.md` | 已整合 | [PR #3](https://github.com/shiropai/starship-sim/pull/3)：Pad 1 座標 FAA OE/AAA 2021-ASW-4185-OE，FCC、USACE 交叉吻合；Pad 2 找不到。整合（Claude，2026-12-06，c95d5ba）：已寫入 vehicle.yaml launch_site；OE/AAA 頁已在瀏覽器核對；C96 打勾（f1ba884）。 | [G-03-review-1.md](docs/gemini-review/G-03-review-1.md)（通過） |
| G-04 | C99 | 依 `docs/reviews/ruling-2026-12-05-s-c99-l1-rebuild.md` 第 2、3 點：SSME（RS-25）與 RD-170／RD-180 的泵出口壓力、Pc 與渦輪壓比（兩台泵、兩台渦輪各一），以及第 3 點各項類比（渦輪泵效率、過冷推進劑入口狀態、冷卻夾套壓降、噴注器壓降等）的文獻值。通過條件：每個值附文件、頁碼與原文摘錄；找不到的寫 search_log | `docs/gemini/deliverables/G-04_C99_reference_values.md` | 已整合 | [PR #5](https://github.com/shiropai/starship-sim/pull/5)（2 輪）：SSME、RD-170／RD-180 泵出口壓力／Pc 與渦輪壓比的參考值及各項類比文獻。已合併（284eaac，Nicholas 2026-12-08 同意）；交付檔已依審查小修更正 #25 文件名稱並註明「~2.0」為模擬值。數值寫入 data／程式的部分屬 C99 的 L1 重建（目前暫停），恢復後整合；門檻：泵出口／Pc ≤ 3.04、渦輪壓比 ≤ 2.40。 | docs/gemini-review/G-04-review-1.md、[G-04-review-2.md](docs/gemini-review/G-04-review-2.md)（通過；C99 上限：泵出口／Pc ≤ 3.04、渦輪壓比 ≤ 2.40） |
| G-05 | C101 | 稀薄流氣動類比：Shuttle、X-38、Orion 的 DSMC 橋接論文；上升段：Ares I、SLS 的公開氣動數據。通過條件：每個來源附頁碼、適用範圍（馬赫數、Kn、攻角）與和 Starship 的相似性理由 | `docs/gemini/deliverables/G-05_C101_aero_analogs.md` | 已整合 | [PR #6](https://github.com/shiropai/starship-sim/pull/6)（2 輪）：Shuttle 法向／軸向分開橋接（指數 1.7128／1.8410）、Orion DSMC 20 點表（Moss 2006 原文）。已合併（364c462）；整合中（Claude 2026-12-08：20 點表逐格對 PDF 影像相符，TM 編號改 107698，C107 測試重算 Fig. 11 七點相符），CI 全綠於 42a2b2a（de05a54 起的整合）。 | docs/gemini-review/G-05-review-1.md、[G-05-review-2.md](docs/gemini-review/G-05-review-2.md)（通過） |
| G-06 | C102 | 找一份太空級 GNSS 接收機的公開規格書（無 COCOM 速度與高度限制），取代 `data/sensors.yaml` 的 OEM729。通過條件：所有 GNSS 參數（更新率、位置與速度精度、冷啟動時間、可用速度與高度）出自同一份文件，附頁碼 | `docs/gemini/deliverables/G-06_C102_space_gnss.md` | 已整合 | [PR #1](https://github.com/shiropai/starship-sim/pull/1)：L3Harris TruTrak-M HDA 規格書（10 Hz、< 20 m、< 0.9 m/s、> 10 km/s、8000 km）。整合（Claude，2026-12-06，c95d5ba）：已寫入 sensors.yaml（四個導航感測器與動壓預算）；σ = a 敏感度留給 C102。 | [G-06-review-1.md](docs/gemini-review/G-06-review-1.md)（通過） |
| G-07 | C100 | 讀 `data/entry.yaml` 中所有 `status: unverified` 的值（約 17 個，含攻角、再入質量、鼻錐半徑、壁焓、熱流與動壓上限、蒙地卡羅散布等），逐一查一手來源（SpaceX 官方頁與直播、FAA 文件、NTRS、AIAA）或可引用的推導依據（公式與輸入的來源）。通過條件：每個值是「找到一手或推導依據（附頁碼或時間戳與原文摘錄）」或「找不到（附 search_log）」；不得給沒有來源的數字 | `docs/gemini/deliverables/G-07_C100_entry_placeholders.md` | 已整合 | | 審查 1：通過，12/18 已合併，待整合；後續項目見 docs/gemini-review/G-07-review-1.md |
| G-08 | C108 | 再入加熱的驗證資料：Berry & Horvath（JSR 2008）邊界層轉捩準則 Re_θ/M_e 的原式與 Shuttle 飛行資料、Tauber–Sutton 激波層輻射加熱關聯式與適用範圍、催化壁效應的公開飛試或電弧風洞比對數據。通過條件：每個關聯式附原文頁碼、係數、適用範圍（速度、高度、鼻錐半徑、壁溫）與原作者給的誤差帶；資料點附表號或圖號 | `docs/gemini/deliverables/G-08_C108_entry_heating_data.md` | 已整合 | | 審查 1：通過，12/18 已合併，待整合；後續項目見 docs/gemini-review/G-08-review-1.md |
| G-09 | C98 | Starbase 大氣與風的資料來源規格：NOAA IGRA v2 站 USM00072250（Brownsville）的檔案格式、時段與下載網址；MERRA-2 或 ERA5 的變數、解析度與取用條件；HWM14 的版本與程式來源；MIL-HDBK-1797 或同級文件中 Dryden／von Kármán 陣風模型的參數表。通過條件：每個來源附正式名稱、版本、網址、授權或取用條件與頁碼；只蒐集規格，不下載大型資料 | `docs/gemini/deliverables/G-09_C98_atmosphere_wind_sources.md` | 已整合 | | 審查 1：通過，12/18 已合併，待整合；後續項目見 docs/gemini-review/G-09-review-1.md |
| G-10 | C79、C140 | `data/sensors.yaml` 中仍是 unverified 或只有類比的感測器（IMU 加速度計白雜訊、熱電偶、液位計、壓力感測器的取樣率與量程等），逐筆找公開規格書（優先航太級，例如 SLS、Orion、Shuttle 的儀器文件），找不到的寫 search_log。通過條件：每筆附規格書名稱、文件編號、頁碼與原文摘錄，並寫明類比的性質（同級硬體，不代表 SpaceX 使用） | `docs/gemini/deliverables/G-10_C79_C140_sensor_specs.md` | 已整合 | | 審查 1：通過，12/18 已合併，待整合；後續項目見 docs/gemini-review/G-10-review-1.md |
| G-12 | C40、C62 | 獨立複核：(1) 依規格 §8.5 與裁定 18、21 檢查目前的模型與頁面是否出現 SpaceX 標誌或商標；(2) 依 C62 抽查 `data/reports/secondary_only.json` 與 `flagged_values.json` 中的每一筆，確認標註與來源一致。通過條件：每個發現附檔案路徑與行號或頁面位置；只回報，不改檔案 | `docs/gemini/deliverables/G-12_C40_C62_audit.md` | 已整合 | | 審查 1：通過，12/18 已合併，待整合；後續項目見 docs/gemini-review/G-12-review-1.md |
| G-14 | C104 | 為 Duet D-01（地球模型）提供原文摘錄，附頁碼或表號：(1) NGA TR8350.2（WGS84）的定義常數 a、1/f、GM、ω 與導出量 b、e² 的表值；(2) IERS Conventions 2010（TN36）的地球自轉角 ERA 公式與章節頁碼；(3) EGM2008 官方係數檔的正規化 C̄20、C̄30、C̄40 數值與其參考常數；(4) 低精度日月星曆（Meeus《Astronomical Algorithms》或 Montenbruck & Gill《Satellite Orbits》）的公式與係數表、版次與頁碼；(5) 太陽常數（TSI）的公開來源。通過條件：每項附原文摘錄、文件版本、頁碼與網址；讀不到的標【找不到】並寫 search_log | `docs/gemini/deliverables/G-14_C104_earth_constants.md` | 已整合 | | 審查 1：通過，12/18 已合併，待整合；後續項目見 docs/gemini-review/G-14-review-1.md |
| G-15 | C108 | 為 Duet D-28（激波層輻射加熱）提供來源：(1) 設法取得 Tauber, M. E. & Sutton, K. (1991), "Stagnation-point radiative heating relations for Earth and Mars entries", Journal of Spacecraft and Rockets 28(1) 的原文，摘錄地球大氣的關聯式、係數表與原文寫的速度、密度、鼻半徑適用範圍（附頁碼）；(2) 獨立轉錄 Sutton & Hartung 1990（NASA TM-102652）中輻射加熱的係數表，逐格附頁碼與表號，不參考 Duet 的轉錄；(3) Apollo 4（Ried 1972）或 FIRE II 飛試輻射熱流數據的出處與頁碼。通過條件：每項附原文摘錄、版本、頁碼與網址；讀不到的標【找不到】並寫 search_log；轉錄表由監督與 Duet D-28 的轉錄逐格比對 | `docs/gemini/deliverables/G-15_C108_radiative_heating.md` | 已整合 | | 審查 1：通過，12/18 已合併，待整合；後續項目見 docs/gemini-review/G-15-review-1.md |
| G-17 | C101 | 取得 Jiang 等 2022（Entropy 24(6), 836，MDPI 開放取用）原文，摘錄與稀薄流到連續流橋接相關的係數、圖表與適用範圍（Kn、Ma、外形），附頁碼、圖號與作者自述的不確定度；說明它和 Starship 外形的相似性與差異。通過條件：每項附原文摘錄、DOI 與頁碼；讀不到的標【找不到】並寫 search_log | `docs/gemini/deliverables/G-17_C101_jiang2022.md` | 已整合 | | 審查 1：通過，12/18 已合併，待整合；來源等級改 primary；式 (27) 的 M∞ 次方須對頁面影像確認。見 docs/gemini-review/G-17-review-1.md |
| G-18 | C140 | 重讀 Taber Industries Model 2911 壓力感測器規格書，逐字摘錄 static error band 與 total error band 的原文定義、數值、適用溫度範圍與頁碼，說明兩者是否包含偏差、溫度效應與非線性（供 D-83 拆分偏差與雜訊）。通過條件：原文摘錄、文件版次、頁碼與網址；讀不到的標【找不到】並寫 search_log | `docs/gemini/deliverables/G-18_C140_taber2911.md` | 已整合 | | 審查 1：通過，12/19 已合併，待整合；據此 D-83 改正。見 docs/gemini-review/G-18-review-1.md |
| G-19 | C105 | 找 TM-2008-215633 引用的 NASA 1997 陣風（離散陣風或垂直飛行）模型原始文件，摘錄係數 k 的原文值（2.7 或 2.8）、式號與頁碼；若原始文件與 TM-2008 的印刷值不同，兩者都列出並說明差異。通過條件同上 | `docs/gemini/deliverables/G-19_C105_gust_k.md` | 已整合 | | 審查 1：通過；「製表誤代 2.7」改稱推定；我方文字層核對 §6.2 未完成，依 Gemini 300 dpi 影像核對。12/19 已合併，待整合。見 docs/gemini-review/G-19-review-1.md |
| G-20 | C105 | 低優先：找 MIL-F-8785C 的公開副本（DTIC 或其他官方鏡像），記錄網址、版次、頁數與 PDF 的 SHA-256；不轉錄數值（監督第 7 輪：本派工不帶數值）。通過條件：網址與 SHA-256 可重現 | `docs/gemini/deliverables/G-20_C105_mil_f_8785c.md` | 已整合 | | 審查 1：通過，12/19 已合併，待整合。見 docs/gemini-review/G-20-review-1.md |
| G-22 | C34、C85、C87 | 質量補全：`data/vehicle.yaml` 仍是 unverified 的 Ship 乾重（Block 2 與 V3）、Block 2 推進劑質量（Wikipedia 正文 3,650 t 與資訊框 3,400 t 互相矛盾，找出各自的原始出處）、V4 高度（Musk 約 70 m 的貼文是否指 Ship）。先讀各條目的 search_log，已查過的官方頁不必重查；這次可擴大到 SpaceX 簡報與直播口述、FAA 文件附錄、Musk 貼文與訪談。通過條件：每個值附文件或頁面網址、頁碼或時間戳、原文摘錄與讀取日期；非官方來源（Musk 貼文、訪談、媒體、愛好者量測）可以列，但必須標【非正規】並寫明出處；找不到的寫【找不到】與 search_log；不得給沒有來源的數字，不得把第三方檔案放進 repo | `docs/gemini/deliverables/G-22_C34_mass.md` | 已整合 | [PR #112](https://github.com/shiropai/starship-sim/pull/112) | 審查 1：Block 2 推進劑 3,400 t 可改 sourced；V3 Ship 乾重仍找不到；論壇 161 t 與我方校準同源，不得當先驗或佐證。12/22 已合併，待整合。見 docs/gemini-review/G-22-review-1.md |
| G-27 | C31、C34、C35 | 驗證用事件時刻：Block 2（Flight 7、8、10、11）與 V3（Flight 12 到 15）各次飛行的官方直播與 SpaceX 飛行頁上的事件時刻，以 T+ 秒列出：MECO、熱分離、boostback 起訖、助推器著陸點火與捕捉或濺落、SECO、再入、翻轉、著陸點火（含 3 降 2）。每個時刻註明是實際讀數（直播畫面時戳，附影片網址與時間碼）或計畫值。另查 Flight 14 的構型（V3 或 Block 2；`data/validation.yaml` 目前寫未確認），附一手來源。G-02 已交的 UTC 發射時刻不重查。通過條件：每個值附文件或頁面網址、頁碼或時間戳、原文摘錄與讀取日期；非官方來源可以列，但必須標【非正規】並寫明出處；類比值標【類比】並寫相似性理由；找不到的寫【找不到】與 search_log；不得給沒有來源的數字，不得把第三方檔案放進 repo | `docs/gemini/deliverables/G-27_C31_event_times.md` | 已整合 | [PR #118](https://github.com/shiropai/starship-sim/pull/118) | 審查 1：計畫值全部對過；F14 確認為 V3；F7 有 6 筆實測值誤標 planned: true，須更正；計畫值不得當驗證目標。12/22 已合併，待整合。見 docs/gemini-review/G-27-review-1.md |
| G-30 | C127 | 特效與音效的物理依據：(1) Starship 發射噪音的公開量測或預測（FAA 環境評估附錄的噪音研究，各距離的 OASPL、最大聲壓與頻譜，附表號與頁碼），供音量校正；(2) 甲烷與液氧噴流的火焰顏色與發光來源（CH、C₂、OH 譜線、無煙灰）的文獻；(3) 貯箱外結霜線與推進劑液位關係的依據。不重查 G-16 的馬赫盤來源。通過條件：每個值附文件或頁面網址、頁碼或時間戳、原文摘錄與讀取日期；非官方來源可以列，但必須標【非正規】並寫明出處；類比值標【類比】並寫相似性理由；找不到的寫【找不到】與 search_log；不得給沒有來源的數字，不得把第三方檔案放進 repo | `docs/gemini/deliverables/G-30_C127_effects_audio.md` | 已整合 | [PR #125](https://github.com/shiropai/starship-sim/pull/125) | 審查 1：Gee 式 (1) 重算相符；5 km 的 132.2 與公式不符，改用實測 131.5；η 定義差 4.6 dB 不可混用；103 MN 不是 V3（80.8 MN）。12/22 已合併，待整合。見 docs/gemini-review/G-30-review-1.md |
