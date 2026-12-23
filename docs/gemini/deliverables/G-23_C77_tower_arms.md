# G-23：C77、C32 塔臂（筷子）13 項 unverified 參數查證與工程類比

派工日期：2026-12-19　完成日期：2026-12-19

## 摘要
共 15 筆（涵蓋 `data/tower.yaml` 全部 13 項 `unverified` 參數，其中 `arms.actuator_lag` 與 `contact.friction_coefficient` 各附 2 筆不同工況之工程手冊／製造商規格類比），找到一手 0 筆，非正規 0 筆，類比 4 筆，推導 0 筆，找不到 11 筆；另彙整 SpaceX 官方 Flight 5／7／8 捕捉影片網址與已驗證時間戳於「給製作端的建議」，供 C77 逐格量測使用。

## 結果

| # | 參數（repo 內路徑） | 構型 | 數值 | 單位 | 標註 | 來源等級 | 引用（標題、單位、日期、網址） | 頁碼／時間戳 | 原文摘錄 | 存取日期 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | `arms.open_angle` | Starbase Pad 1 塔臂（Flight 5／7／8） | — | deg | 【找不到】 | — | 見 `search_log`（SpaceX 官網、Google Patents／USPTO、FAA Starbase PEA／Tiered EA 均無公開數值；官方影片見「給製作端的建議」） | — | — | 2026-12-19 |
| 2 | `arms.max_yaw_rate` | Starbase Pad 1 塔臂（Flight 5／7／8） | — | deg/s | 【找不到】 | — | 見 `search_log`（SpaceX 官網、Google Patents／USPTO、FAA 文件均無公開數值；官方影片見「給製作端的建議」） | — | — | 2026-12-19 |
| 3 | `arms.actuator_lag`（高動態先導式伺服比例方向閥階躍響應類比） | 大型工業液壓系統類比（非 SpaceX 實測） | 0.009–0.048（D665 NG32：0.010–0.035；D664 NG25+：0.017–0.048） | s | 【類比】 | primary | Moog Inc., *Series D66x - Pilot Operated Proportional Valves for flow control with analog interface (D661–D665)*, Moog 官方產品規格頁, https://www.moog.com/products/servovalves-servo-proportional-valves/industrial/servo-and-proportional-valves-with-electronics/pilot-operated-proportional-valves-for-analog-signals-d660-series.html | Specifications 表（Hydraulic Data） | "Step Response Time for 0 to 100% Step: D661 18 to 28 ms, D662 9 to 44 ms, D663 13 to 37 ms, D664 17 to 48 ms, D665 10 to 35 ms"; "Maximum Flow: ... D665 3,600 l/min (951 gpm)"; "Maximum Operating Pressure: Port P, A, B - 350 bar (5,000 psi)" | 2026-12-19 |
| 4 | `arms.actuator_lag`（先導式工業比例閥 10%→90% 階躍響應類比） | 大型工業液壓系統類比（非 SpaceX 實測） | 0.085–0.250 | s | 【類比】 | primary | Bosch Rexroth AG, *Proportional pressure reducing valve, pilot-operated, with or without integrated electronics (RE 29283)*, edition 2023-01, https://www.boschrexroth.com/media/0803abb4-7ff2-4955-a355-06cd9c9497f8 | p. 8（Technical data 表，Step response Tu + Tg） | "Step response Tu + Tg: 10% → 90% ms: 150, 250, 85, 85"（Bosch Rexroth AG, RE 29283, edition: 2023-01） | 2026-12-19 |
| 5 | `arms.damper_nominal` | Starbase Pad 1 塔臂（Flight 5／7／8） | — | 1 | 【找不到】 | — | 見 `search_log`（SpaceX 未公開塔臂阻尼設計值或著陸前阻尼健檢基準） | — | — | 2026-12-19 |
| 6 | `arms.closed_tolerance` | Starbase Pad 1 塔臂（Flight 5／7／8） | — | deg | 【找不到】 | — | 見 `search_log`（SpaceX 未公開合攏判定容差角；沿用 C90 查證結論並擴大檢索專利與 FAA 文件後仍無公開值） | — | — | 2026-12-19 |
| 7 | `arms.damper_min_healthy` | Starbase Pad 1 塔臂（Flight 5／7／8） | — | 1 | 【找不到】 | — | 見 `search_log`（SpaceX 未公開阻尼器最小健康門檻值） | — | — | 2026-12-19 |
| 8 | `supervisor.tracking_error_limit` | Starbase Pad 1 塔臂控制系統 | — | deg | 【找不到】 | — | 見 `search_log`（SpaceX 未公開塔臂角度追蹤誤差故障門檻） | — | — | 2026-12-19 |
| 9 | `supervisor.sensor_timeout` | Starbase Pad 1 塔臂控制系統 | — | s | 【找不到】 | — | 見 `search_log`（SpaceX 未公開塔臂感測器逾時門檻） | — | — | 2026-12-19 |
| 10 | `supervisor.comm_timeout` | Starbase Pad 1 塔臂控制系統 | — | s | 【找不到】 | — | 見 `search_log`（SpaceX 官網僅定性提及通訊喪失為中止條件，未公開數值門檻） | — | — | 2026-12-19 |
| 11 | `supervisor.commit_margin` | Starbase Pad 1 塔臂控制系統 | — | s | 【找不到】 | — | 見 `search_log`（SpaceX 未公開夾臂啟動前中止決策裕度；Flight 5 傳出的「1 秒」係助推器自旋氣體中止門檻而非塔臂 `commit_margin`） | — | — | 2026-12-19 |
| 12 | `supervisor.hard_impact_speed` | Starbase Pad 1 塔臂（Flight 5／7／8） | — | m/s | 【找不到】 | — | 見 `search_log`（SpaceX 未公開結構硬撞擊速度上限；`data/tower.yaml` 既有 Flight 7 實測接觸速度 0.53 m/s 僅為成功捕捉之下界） | — | — | 2026-12-19 |
| 13 | `scenario.approach_time` | Starbase Pad 1 測試接近情境 | — | s | 【找不到】 | — | 見 `search_log`（SpaceX 未公開塔臂開始追蹤至抵達捕捉點之時間；Flight 5／8 助推器著陸燃燒總時長見 `search_log` 註記） | — | — | 2026-12-19 |
| 14 | `contact.friction_coefficient`（乾式鋼對鋼靜／動摩擦係數類比） | 鋼對鋼乾式接觸類比（非 SpaceX 實測） | 硬鋼對硬鋼：靜 0.78、動 0.42；軟鋼對軟鋼：靜 0.74、動 0.57 | 1 | 【類比】 | standard | Richard T. Barrett, *Fastener Design Manual*, NASA Reference Publication 1228 (NTRS 19900009424), March 1990（轉引自 Baumeister et al., *Marks' Standard Handbook for Mechanical Engineers*, 8th ed., McGraw-Hill, 1978）, https://ntrs.nasa.gov/api/citations/19900009424/downloads/19900009424.pdf | p. 16（PDF p. 20）, Table IV | "Table IV: Coefficients of Static and Sliding Friction — Hard steel on hard steel: Static Dry 0.78, Sliding Dry 0.42; Mild steel on mild steel: Static Dry 0.74, Sliding Dry 0.57" | 2026-12-19 |
| 15 | `contact.friction_coefficient`（潤滑鋼對鋼靜／動摩擦係數類比） | 鋼對鋼邊界潤滑接觸類比（非 SpaceX 實測） | 硬鋼對硬鋼油脂潤滑：靜 0.11–0.23、動 0.029–0.12；軟鋼對軟鋼油脂潤滑：動 0.09–0.19 | 1 | 【類比】 | standard | Richard T. Barrett, *Fastener Design Manual*, NASA Reference Publication 1228 (NTRS 19900009424), March 1990（轉引自 Baumeister et al., *Marks' Standard Handbook for Mechanical Engineers*, 8th ed., McGraw-Hill, 1978）, https://ntrs.nasa.gov/api/citations/19900009424/downloads/19900009424.pdf | p. 16（PDF p. 20）, Table IV | "Hard steel on hard steel: Static Greasy 0.11 (a), 0.23 (b), 0.15 (c), 0.11 (d) ... Sliding Greasy 0.029 (k), 0.081 (e), 0.080 (i), 0.058 (j), 0.084 (d), 0.105 (k), 0.096 (l), 0.108 (m), 0.12 (a); Mild steel on mild steel: Sliding Greasy 0.09 (a), 0.19 (u)" | 2026-12-19 |

## search_log

- **專利總檢索（適用 #1、#2、#5–#13）**：
  - 查過來源：Google Patents / USPTO（`site:patents.google.com`）。
  - 關鍵字：`SpaceX "launch tower" OR "catch" OR "chopsticks" OR "mechanical arms"`、`"Space Exploration Technologies" "booster" "arms" OR "capture" OR "tower"`、`"Space Exploration Technologies Corp" "tower" OR "catch" OR "arm" OR "damper"`、`SpaceX patent "chopsticks" OR "catch arms" OR "mechazilla" launch tower`。
  - 結果：查無任何由 Space Exploration Technologies Corp. 申請或持有之發射塔捕捉臂（chopsticks / Mechazilla）專利或專利公開案。檢索到與 SpaceX 相關之火箭回收／固定專利僅有 `US8678321B2`（*Sea landing of space launch vehicles*，海上無人船著陸，無塔臂）與 `US12103716B2`（*Systems and methods for securing an upright rocket*，使用伸縮桿與纜索於平台固定直立火箭，無塔臂）；另檢索到 `US20220135259A1`（*Rocket landing systems*，2022-05-05 公開，記載以直立結構與穩定夾爪捕捉火箭掛鉤），但經查該案申請人為個人發明人 N. Eric Knudsen（優先權日 2015-04-27），並非 SpaceX，且內文亦無任何數值化張角、角速率、阻尼或容差規格。SpaceX 公開獲證專利主要集中於衛星天線、星鏈通訊與太陽能陣列展開機構（如 `US11958638B1`、`US12381315B1`）。

- **FAA 文件總檢索（適用 #1、#2、#5–#13）**：
  - 查過來源：FAA 官網（`site:faa.gov`），包含 2022 年 Starbase Final PEA（`https://www.faa.gov/sites/faa.gov/files/2022-06/PEA_for_SpaceX_Starship_Super_Heavy_at_Boca_Chica_FINAL.pdf`）、2023/2024 年 Written Re-Evaluations（`https://www.faa.gov/space/stakeholder_engagement/spacex_starship/activity_archive`）、2025 年 4 月 24 日 Final Tiered EA for Increased Cadence（`https://www.faa.gov/media/94346`）、2026 年 2 月 12 日 Final Tiered EA for Additional Trajectories and Starship RTLS（`https://www.faa.gov/space/stakeholder_engagement/spacex_starship/Final_Tiered_EA_Additional_Launch_Trajectories_Starship_RTLS_mission_profiles_SpaceX_Starship-Super_Heavy_Boca_Chica.pdf`）及 2026 年 1 月 LC-39A Final EIS（`https://www.faa.gov/space/stakeholder_engagement/spacex_starship_ksc/SpaceX-SSH-LC-39A-Final-EIS_Executive-Summary.pdf`）。
  - 關鍵字：`site:faa.gov "Starbase" "catch" "tower" "arms" OR "chopsticks"`、`site:faa.gov "SpaceX" "Super Heavy" "catch" "abort" OR "tower" "PEA" OR "EIS"`。
  - 結果：上述 FAA 環評文件僅描述年度發射／著陸次數、發射台配置、音爆與環境影響，僅定性提及「burn and tower catch」，完全未記載塔臂張角、偏航角速率、致動延遲、阻尼、容差、逾時、中止裕度或硬撞擊速度等工程控制參數。

- **#1 `arms.open_angle` 與 #2 `arms.max_yaw_rate`**：
  - 查過來源：SpaceX 官網 Flight 5／7／8 任務頁（`spacex.com/launches/starship-flight-5`、`starship-flight-7`、`starship-flight-8`）、SpaceX Updates（`spacex.com/updates`）、Google Patents、FAA 文件、Elon Musk 貼文與訪談報導（關鍵字：`"Elon Musk" chopsticks "arms" speed OR angle OR seconds OR hydraulic OR "catch" Starship`）。
  - 結果：均無公開之張開角（deg）或最大偏航角速率（deg/s）數值。官方多視角捕捉影片（包含塔架俯視／側視與第二座塔頂視角）已彙整於「給製作端的建議」，供製作端於 C77 執行逐格幾何量測（本交付檔不自行量測像素角度或角速率）。

- **#5 `arms.damper_nominal`、#6 `arms.closed_tolerance`、#7 `arms.damper_min_healthy`**：
  - 查過來源：SpaceX 官網、Google Patents、FAA 文件、NASA-STD-5017A（`https://standards.nasa.gov/sites/default/files/standards/NASA/w/CHANGE-1/1/Historical/nasa-std-5017a.pdf`）、媒體與工程分析文章（關鍵字：`"SpaceX" "Mechazilla" OR "chopsticks" "hydraulic" OR "actuators" OR "damping" OR "shock" OR "tolerance"`）。
  - 結果：無任何公開之阻尼名義值、阻尼健康下限或合攏角度容差數值。承接 `data/tower.yaml` 中 C90 之 search_log，擴大檢索專利與後續航次資料後仍【找不到】。

- **#8 `supervisor.tracking_error_limit`、#9 `supervisor.sensor_timeout`、#10 `supervisor.comm_timeout`**：
  - 查過來源：SpaceX 官網（`spacex.com/updates`、`spacex.com/launches/starship-flight-5`）、Google Patents、FAA 文件。
  - 結果：SpaceX 官網 Flight 5 任務頁僅定性記載 `"Thousands of distinct vehicle and pad criteria had to be met prior to the catch attempt"`；`spacex.com/updates` 僅定性列出中止判據涵蓋通訊或電力喪失（`"signs of any common mode failures like loss of power or comms"`），均未公開任何追蹤誤差角度門檻、感測器逾時或通訊逾時之數值。

- **#11 `supervisor.commit_margin`**：
  - 查過來源：SpaceX 官網、FAA 文件、Space.com（2024-10-28，`https://www.space.com/spacex-starship-super-heavy-chopsticks-catch-near-abort`）與 Teslarati（2024-10-29，`https://www.teslarati.com/spacex-almost-ditched-insane-starship-booster-catch-last-second/`）關於 Flight 5 事後簡報錄音之報導（關鍵字：`"one second" "abort" "Flight 5" SpaceX booster catch "Elon Musk"`）。
  - 結果：未找到塔臂啟動合攏前之 `commit_margin` 公開數值。報導引述 SpaceX 工程師向 Elon Musk 簡報原話為 `"We had a misconfigured spin gas abort that didn't have quite the right ramp-up time for bringing up spin pressure, and we were one second away from that tripping and telling the rocket to abort..."`，此「1 秒」係 Flight 5 助推器引擎自旋啟動氣壓中止條件差點觸發之剩餘時間，並非模擬器中定義之塔臂 `commit_margin` 參數，故不得混用，維持【找不到】。

- **#12 `supervisor.hard_impact_speed`**：
  - 查過來源：SpaceX 官網 Flight 5／7／8 任務頁、Google Patents、FAA 文件、工程媒體報導。
  - 結果：未找到 SpaceX 公開之承接銷／臂軌結構硬撞擊速度上限。承接 `data/tower.yaml` 中 C90 之 search_log 與監督裁定 20，Flight 7 官方直播量測得成功捕捉接觸速度約 `0.53 m/s`（`measured.observed_successful_contact_speed`），僅代表 Pad 1 塔臂可安全承受之下界，而非結構上限值。

- **#13 `scenario.approach_time`**：
  - 查過來源：SpaceX 官網 Flight 5／7／8 任務頁、Starship SpaceX Wiki 轉錄之 SpaceX 飛行前預計時間軸（`https://starship-spacex.fandom.com/wiki/Starship_Flight_Test_5`、`Starship_Flight_Test_8`）、FAA 文件。
  - 結果：未找到塔臂開始追蹤至抵達捕捉點之時間定義或公開數值。僅供情境參考：轉錄之 SpaceX 飛行前預計時間軸顯示 Super Heavy 著陸燃燒開始至關機捕捉為 Flight 5 `00:06:33 → 00:06:56`（23 s）、Flight 8 `00:06:37 → 00:06:57`（20 s），但此為助推器著陸燃燒總時長，並不等同塔臂開始追蹤至抵達捕捉點之 `approach_time`，故維持【找不到】。

## 推導與類比說明

- **#3、#4 `arms.actuator_lag`（液壓致動響應時間常數【類比】）**：
  - **參考系統**：
    1. **Moog Inc. D660 系列（D661–D665）先導式比例方向控制閥**（ISO 4401 NG10–NG32，工作壓力 350 bar / 5,000 psi，最大流量最高達 3,600 l/min），廣泛應用於金屬鍛壓、大型鋼鐵機械與重型工業液壓缸閉迴路流量／位置控制。其 0→100% 閥芯階躍響應時間為 **9–48 ms**（`0.009–0.048 s`，大口徑 D665 NG32 為 `10–35 ms`，D664 NG25+ 為 `17–48 ms`）。另 Moog 三級高速先導式伺服閥 D791／D792（最大流量 1,100 l/min，350 bar，https://www.moog.com/products/servovalves-servo-proportional-valves/industrial/servo-and-proportional-valves-with-electronics/pilot-operated-servovalves-for-analog-signals-d791-and-d792-series.html ）0→100% 階躍響應為 `3–12 ms`。
    2. **Bosch Rexroth AG RE 29283（2023-01 版）先導式比例壓力控制閥**：工業液壓系統常用先導式比例閥，10%→90% 階躍響應 `Tu + Tg` 為 **85–250 ms**（`0.085–0.250 s`）。
  - **相似性理由**：Starbase Pad 1 塔臂（Flight 5／7／8）採用大型高壓液壓缸驅動重型鋼構臂進行開合定位，與大型重工業液壓伺服／比例控制系統屬同級液壓動力元件（350 bar 等級、大流量先導式比例閥）。
  - **重要限制與使用注意**：上述數值均為**液壓閥門本體（valve stage）之階躍響應時間**，而非整個「閥門＋液壓油可壓縮性＋大缸容積＋百噸級塔臂轉動慣量」閉迴路之一階等效時間常數。因此 `0.009–0.048 s`（伺服比例方向閥）可視為系統響應延遲之**物理下界**，`0.085–0.250 s`（先導式比例閥）則對應較重型比例閥之典型響應量級；實際整臂等效 `actuator_lag` 仍受液壓蓄能器壓力、管路容積與閉迴路增益影響，無法僅由閥門規格唯一確定。

- **#14、#15 `contact.friction_coefficient`（臂軌與承接銷摩擦係數【類比】）**：
  - **參考系統**：**NASA RP-1228（1990）Table IV（p. 16，PDF p. 20）**（轉引自 *Marks' Standard Handbook for Mechanical Engineers*, 8th ed., 1978）：標準工程手冊之硬鋼對硬鋼（Hard steel on hard steel）與軟鋼對軟鋼（Mild steel on mild steel）在乾式（Dry）與油脂潤滑（Greasy）條件下之靜摩擦與滑動（動）摩擦係數。
  - **相似性理由**：Super Heavy 承接銷與塔臂承接軌均屬高強度鋼構接觸副，與上述標準手冊之鋼對鋼材料配對屬同級真實材料。相較 `data/tower.yaml` 既有之 `NASA TN D-5916`（僅涵蓋空氣中乾式滑動摩擦上下界 0.5–0.97），NASA RP-1228 Table IV 補齊了**乾式靜摩擦（0.74–0.78）**、**乾式動摩擦（0.42–0.57）**以及**油脂潤滑條件（靜 0.11–0.23、動 0.029–0.19）**之完整工程類比區間。
  - **重要限制與使用注意**：SpaceX 未公開臂軌表面是否塗覆潤滑劑、耐磨襯墊或表面硬化處理，亦未公開接觸面在高溫尾焰沖刷與水冷降噪系統噴淋後之表面狀態，故單一真實值仍無法確定，建議製作端持續以敏度分析區間（乾式 vs 潤滑）處理。

## 給製作端的建議

1. **供 C77 逐格量測之官方 SpaceX 捕捉影片清單（已驗證網址；本交付檔不自行量測像素角度或角速率）**：
   - `docs/findings/C77_tower_catch.md` 指出過去僅取得側面無人機與直播視角，無法解析塔臂偏航角。以下為本次檢索確認之 **SpaceX 官方多角度捕捉影片**（特別包含**塔架視角**、**承接銷接觸箭載視角**與**第二座塔頂俯視視角**）：
     - **Flight 5（Booster 12，2024-10-13，Pad 1）— SpaceX 官方 X 發布之多角度原始短片（2024-10-14／15 發布）**：
       - 塔架視角捕捉（最利於量測夾臂張開與閉合偏航運動）：`https://x.com/spacex/status/1845922924315938922`（原標題："Tower view of the first Super Heavy booster catch"）
       - 著陸燃燒與捕捉全景：`https://x.com/spacex/status/1845924467966726229`（原標題："Super Heavy landing burn and catch"）
       - 末段三引擎精準導引進入捕捉位置：`https://x.com/spacex/status/1845958325948895425`（原標題："The final phase of Super Heavy's landing burn used the three center Raptor engines to precisely steer into catch position"）
       - 箭載視角承接銷接觸臂軌瞬間（可檢視接觸與滑移行為）：`https://x.com/spacex/status/1845966756579627167`（原標題："Onboard view showing a catch fitting on Super Heavy as it contacts a chopstick catch beam"）
       - 第二座發射捕捉塔頂部高角度視角：`https://x.com/spacex/status/1845977050592723312`（原標題："Liftoff and the final phases of booster catch as seen from the top of our second Starship launch and catch tower at Starbase"）
       - SpaceX 官方 YouTube 回顧影片（`03:29`，2024-11-06 發布）：`https://www.youtube.com/watch?v=hI9HQfCAw64`（"Starship's Fifth Flight Test"）
     - **Flight 7（Booster 14，2025-01-16，Pad 1）**：
       - SpaceX 官方 X 完整直播重播：`https://x.com/SpaceX/status/1879288668101497144`（已驗證捕捉段時間戳：`46:07–47:37`，即 `data/tower.yaml` 既有紀錄之 `2767–2857 s`，1080p 30 fps）
       - SpaceX 官方 YouTube 4K 60 fps 回顧影片（2025-02-25 發布）：`https://www.youtube.com/watch?v=Pn6e1O5bEyA`（"Starship's Seventh Flight Test"）
     - **Flight 8（Booster 15，2025-03-06，Pad 1）**：
       - SpaceX 官方 X 完整直播重播：`https://x.com/SpaceX/status/1896909928381768044`（"Watch Starship's eighth flight test"）
   - **時間戳備註**：本檢索環境無法直接播放影片串流，除 Flight 7 官方 X 直播重播已於 repo 核對之 `46:07–47:37` 外，上述 X 獨立短片皆為單段捕捉剪輯，建議製作端下載後直接以 `ffmpeg` 拆格確認精確 `MM:SS` 起迄並執行相機標定與偏航角量測。

2. **構型演進提醒（Pad 1 vs 後續構型）**：
   - `data/tower.yaml` 中 `arms.actuator_lag` 之註解寫為「First-order hydraulic response time constant」，與 Pad 1（Flight 5／7／8）採用液壓致動器一致；若後續版本模擬 Pad 2 或升級後塔臂，請留意網傳後續塔臂改採機電致動器（EMA）之設計變更（屬非正規消息，待官方確認後再決定是否分構型建模）。

3. **摩擦係數敏度分析建議**：
   - `data/tower.yaml` 目前僅列出 `NASA TN D-5916` 乾式空氣滑動摩擦上下界（`0.5` 與 `0.97`）。本次補入 `NASA RP-1228` Table IV（p. 16，PDF p. 20：乾式硬鋼滑動 `0.42`、軟鋼滑動 `0.57`、乾式靜摩擦 `0.74–0.78`，以及油脂潤滑靜 `0.11–0.23`、動 `0.029–0.19`），建議製作端評估是否在 `contact` 區塊補入潤滑下界作為敏度測試邊界，同時維持 `contact.friction_coefficient` 本身為 `unverified`。

## 審查回覆
（初稿，尚未經監督端審查。）
