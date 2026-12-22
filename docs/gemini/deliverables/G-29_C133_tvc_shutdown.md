# G-29：C133 TVC 與引擎關機瞬態

派工日期：2026-12-19　完成日期：2026-12-19

## 摘要
共 21 筆：找到一手 3 筆，非正規 1 筆，類比 13 筆，推導 1 筆，找不到 3 筆。

## 結果

| # | 參數（repo 內路徑） | 構型 | 數值 | 單位 | 標註 | 來源等級 | 引用（標題、單位、日期、網址） | 頁碼／時間戳 | 原文摘錄 | 存取日期 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | `data/vehicle.yaml` `booster.gimballed_engine_count` | Super Heavy（V3 現行構型，33 顆 Raptor 3） | `13`（內圈可擺動；外圈 `20` 顆固定） | `1` | 一手 | primary | *Starship* 車輛規格頁，Space Exploration Technologies Corp. (SpaceX)，現行頁，`https://www.spacex.com/vehicles/starship`；另見 *Updates — Starship V3 Change Highlights*，SpaceX，2026-05-12，`https://www.spacex.com/updates#starship-v3` | Raptor Engines 節；Starship V3 Change Highlights 段 | `"Super Heavy is powered by 33 Raptor engines, with 13 maneuverable engines in the center and the remaining 20 around the perimeter of the booster's aft end."`；V3 更新：`"Large individual engine shrouds have been eliminated, and shielding has been added to the surface area between engines and around the thrust vector control hardware on the inner 13 engines."` | 2026-12-19 |
| 2 | `data/vehicle.yaml` `tvc.actuator_type`（建議新增） | Super Heavy（Block 1 Flight 2 / Booster 9 起導入；Block 2 與 V3 沿用） | `electric`（全電動馬達致動器） | `—`（類別） | 一手 | primary | *Updates*（Starship 第一次試飛後系統改進聲明），Space Exploration Technologies Corp. (SpaceX)，2023-09-08，`https://www.spacex.com/updates` | 2023-09-08 更新正文（Super Heavy TVC 升級段） | `"Additionally, SpaceX has engineered a new electronic Thrust Vector Control (TVC) system for Super Heavy Raptor engines. Using fully electric motors, the new system has fewer potential points of failure and is significantly more energy efficient than traditional hydraulic systems."` | 2026-12-19 |
| 3 | `data/vehicle.yaml` `tvc.gimbal_angle_test_demo`（參考示範值，非 Raptor 3 飛行上限） | Raptor（Raptor 2 時期，McGregor 試車台單側靜態點火示範） | `15` | `deg` | 一手 | primary | SpaceX 官方 X 帳號（`@SpaceX`）貼文，Space Exploration Technologies Corp. (SpaceX)，2023-08-17，`https://x.com/SpaceX/status/1692260577866092863`（經 X 官方 oEmbed 端點 `https://publish.x.com/oembed?url=https://x.com/SpaceX/status/1692260577866092863` 直接讀取驗證） | 2023-08-17 貼文正文 | `"Long duration test fire of Raptor while gimbaled 15 degrees"` | 2026-12-19 |
| 4 | `data/vehicle.yaml` `tvc.gimbal_limit_raptor2_unofficial`（非正規參考） | Raptor 2（海平面版；航太分析媒體報導，非 SpaceX 官方規格） | `±15`（Y、Z 軸各 `15`°） | `deg` | 【非正規】 | unofficial | *Raptor 1 vs Raptor 2: What did SpaceX change?*，Everyday Astronaut（航太分析網站），2022-07-14，`https://everydayastronaut.com/spacex-raptor-engine-comparison/` | 正文 Raptor 2 擺動角比較段 | `"One of Raptor's most impressive specs is its gimbaling range: the engine is able to gimbal 15 degrees on the Y and Z axes, which is needed for the 'flip and burn' landing that Starship does."` | 2026-12-19 |
| 5 | `data/vehicle.yaml` `tvc.gimbal_limit` | Starship V3 / Raptor 3（Super Heavy 內圈 13 顆與 Ship 海平面 3 顆之飛行擺動角上限） | `—`（repo 現值為 SSME 類比 `10.5`） | `deg` | 【找不到】 | — | —（SpaceX 官網、Updates、FAA 環評與官方 X 帳號均未公開 Raptor 3 飛行構型之最大擺動角上限；詳見 search_log） | — | — | 2026-12-19 |
| 6 | `data/vehicle.yaml` `tvc.gimbal_rate_limit`（建議新增） | Starship V3 / Raptor 3（及 Raptor 2） | `—` | `deg/s` | 【找不到】 | — | —（SpaceX 未公開 Raptor 任一版本之擺動角速率上限；詳見 search_log） | — | — | 2026-12-19 |
| 7 | `data/vehicle.yaml` `tvc.actuator_bandwidth`（建議新增） | Starship V3 / Raptor 3（及 Raptor 2） | `—` | `Hz` | 【找不到】 | — | —（SpaceX 未公開 Raptor 電動 TVC 之閉迴路頻寬；詳見 search_log） | — | — | 2026-12-19 |
| 8 | `data/vehicle.yaml` `tvc.analog_msfc_ema.bandwidth`（建議新增類比欄位） | 類比：NASA MSFC 重型運載器／SSME 級 EMTVC（1st Gen 實測；2nd Gen 45 hp 設計需求 `≥ 4.2 Hz`） | `4.0`（`1 Hz` 相位延遲 `20–25 deg`，阻尼比 `0.5–0.6`） | `Hz` | 【類比】 | primary | J. R. Cowan & Rae Ann Weir，*Design and Test of Electromechanical Actuators for Thrust Vector Control*，NASA Marshall Space Flight Center，27th Aerospace Mechanisms Symposium，1993-05-01，NTRS `19940025147`，`https://ntrs.nasa.gov/api/citations/19940025147/downloads/19940025147.pdf` | p. 7（PDF p. 7，Figure 7）& p. 8（PDF p. 8） | `"The bandwidth is 4 Hz with 20-25 degrees of phase lag at 1 Hz (an SSME requirement). Resonance with the load structure occurs between 8 and 9 Hz. The peak in response magnitude corresponds to a critical damping ratio between 0.5 and 0.6."`；p. 8（2nd Gen）：`"Bandwidth: >= 4.2 Hz"`（OCR 掃描字形作 `9 4.2 Hz`） | 2026-12-19 |
| 9 | `data/vehicle.yaml` `tvc.analog_msfc_ema.linear_velocity`（建議新增類比欄位） | 類比：NASA MSFC 重型運載器／SSME 級 EMTVC（1st Gen 與 2nd Gen） | `127`（設計需求 `5 in/sec`；慣性負載 `5.0 in` 大步階實測 `6.8 in/sec` = `172.7 mm/s`） | `mm/s` | 【類比】 | primary | 同 #8（Cowan & Weir，NASA MSFC，1993-05-01，NTRS `19940025147`，`https://ntrs.nasa.gov/api/citations/19940025147/downloads/19940025147.pdf`） | p. 2（Table 1）、p. 7（Figure 8）& p. 8 | `"Table 1. Basic Design Requirements ... Linear Velocity: 5 in/sec"`；p. 7：`"Data from the large step (5.0 inches) demonstrates that the actuator exceeds the design requirement velocity of 5 in/sec, and is actually capable of 6.8 in/sec under inertia load."` | 2026-12-19 |
| 10 | `data/vehicle.yaml` `tvc.analog_msfc_ema.max_stroke`（建議新增類比欄位） | 類比：NASA MSFC 重型運載器／SSME 級 EMTVC（1st Gen 與 2nd Gen） | `±152.4`（`±6 in`） | `mm` | 【類比】 | primary | 同 #8（Cowan & Weir，NASA MSFC，1993-05-01，NTRS `19940025147`，`https://ntrs.nasa.gov/api/citations/19940025147/downloads/19940025147.pdf`） | p. 2（Table 1）& p. 8 | `"Table 1. Basic Design Requirements ... Maximum Stroke: +/- 6 in"`；p. 8（2nd Gen）：`"Maximum Stroke: +/- 6 in"` | 2026-12-19 |
| 11 | `data/vehicle.yaml` `tvc.analog_msfc_ema.dynamic_load`（建議新增類比欄位） | 類比：NASA MSFC 重型運載器／SSME 級 EMTVC（1st Gen `35,000 lb`；2nd Gen `45,000 lb`） | `155.7`（2nd Gen `200.2`） | `kN` | 【類比】 | primary | 同 #8（Cowan & Weir，NASA MSFC，1993-05-01，NTRS `19940025147`，`https://ntrs.nasa.gov/api/citations/19940025147/downloads/19940025147.pdf`） | p. 2（Table 1）& p. 8 | `"Table 1. Basic Design Requirements ... Dynamic Load Capacity: 35,000 lb"`；p. 8（2nd Gen）：`"Dynamic Load Capacity: 45,000 lb"` | 2026-12-19 |
| 12 | `data/vehicle.yaml` `tvc.analog_vegac_p120.bandwidth_3db`（建議新增類比欄位） | 類比：ESA / SABCA / Avio Vega-C P120C 第一節 EMA TVC（同表 Z40 第二節為 `7 Hz`） | `8` | `Hz` | 【類比】 | secondary | Gaël Dée, Tillo Vanthuyne (SABCA), Alessandro Potini (Avio), Ignasi Pardos (ESA/ESRIN), Guerric De Crombrugghe (SABCA)，*Electromechanical Thrust Vector Control Systems for the Vega-C launcher*，8th European Conference for Aeronautics and Space Sciences (EUCASS)，2019-07，DOI `10.13009/EUCASS2019-186`，`https://www.eucass.eu/doi/EUCASS2019-0186.pdf` | p. 5，Table 1 | `"Table 1: EMAs main characteristics and performances \| Positioning bandwidth at -3dB [Hz] \| P120: 8 \| Z40: 7"` | 2026-12-19 |
| 13 | `data/vehicle.yaml` `tvc.analog_vegac_p120.max_linear_speed`（建議新增類比欄位） | 類比：Vega-C P120C 第一節 EMA TVC（同表 Z40 亦為 `380 mm/s`） | `380` | `mm/s` | 【類比】 | secondary | 同 #12（Dée et al.，8th EUCASS，2019-07，`https://www.eucass.eu/doi/EUCASS2019-0186.pdf`） | p. 5，Table 1 | `"Table 1: EMAs main characteristics and performances \| Maximum linear speed [mm/s] \| P120: 380 \| Z40: 380"` | 2026-12-19 |
| 14 | `data/vehicle.yaml` `tvc.analog_vegac_p120.operational_stroke`（建議新增類比欄位） | 類比：Vega-C P120C 第一節 EMA TVC（同表 Z40 為 `-120/+120 mm`） | `-167/+195` | `mm` | 【類比】 | secondary | 同 #12（Dée et al.，8th EUCASS，2019-07，`https://www.eucass.eu/doi/EUCASS2019-0186.pdf`） | p. 5，Table 1 | `"Table 1: EMAs main characteristics and performances \| Operational stroke [mm] \| P120: -167/+195 \| Z40: -120/+120"` | 2026-12-19 |
| 15 | `data/vehicle.yaml` `tvc.analog_vegac_p120.stall_load`（建議新增類比欄位） | 類比：Vega-C P120C 第一節 EMA TVC（同表 Z40 為 `55 kN`；輸出功率 P120 `30 kW`、Z40 `10 kW`） | `135` | `kN` | 【類比】 | secondary | 同 #12（Dée et al.，8th EUCASS，2019-07，`https://www.eucass.eu/doi/EUCASS2019-0186.pdf`） | p. 5，Table 1 | `"Table 1: EMAs main characteristics and performances \| Stall load [kN] \| P120: 135 \| Z40: 55 \| Output power [kW] \| P120: 30 \| Z40: 10"` | 2026-12-19 |
| 16 | `data/vehicle.yaml` `tvc.analog_vega_p80.specs`（建議新增類比欄位） | 類比：SABCA Vega P80 第一節 EMA TVC（同表附 Z23、Z9 與 AVUM 液體第四節） | 頻寬 `8` Hz、無負載速率 `400` mm/s、堵轉力 `100` kN、全行程 `340` mm | `Hz / mm/s / kN / mm` | 【類比】 | secondary | Tillo Vanthuyne (SABCA)，*An Electrical Thrust Vector Control System for the Vega Launcher*，Proceedings of the 13th European Space Mechanisms and Tribology Symposium (ESMATS 2009 / ESA SP-670)，2009-09-23–25，`https://esmats.eu/esmatspapers/pastpapers/pdfs/2009/vanthuyne.pdf` | p. 2，Table 1 | `"Table 1: TVC performances \| 1st stage [P80]: Stall force 100 kN, No-load speed 400 mm/s, Bandwidth 8 Hz, Full stroke 340 mm; 2nd stage [Z23]: 30 kN, 275 mm/s, 8 Hz, 225 mm; 3rd stage [Z9]: 20 kN, 125 mm/s, 3.5 Hz, 225 mm; 4th stage [AVUM]: 2.5 kN, 80 mm/s, 3.5 Hz, 72 mm."` | 2026-12-19 |
| 17 | `data/vehicle.yaml` `engine.shutdown_analog_ssme.thrust_decay_curve`（建議新增類比欄位） | 類比：SSME / RS-25（高壓分級燃燒液體引擎，自 100% RPL 關機瞬態曲線） | 關機指令後：`0.5 s` 約 `57%`、`1.0 s` 約 `28%`、`1.5 s` 約 `11%`、`2.0 s` 約 `6%`、`3.0 s` 約 `1.5%`、`3.5–3.75 s` 趨近 `0%` | `s / %` | 【類比】 | primary | Paul E. George II，*Investigation and Modeling of Space Shuttle Main Engine Shutdown Transient Chugging*，NASA/ASEE Summer Faculty Research Fellowship Program，NASA Marshall Space Flight Center，1985-09-06，N86-24524 (NTRS `19860015053`)，`https://ntrs.nasa.gov/api/citations/19860015053/downloads/19860015053.pdf` | p. XVII-6–XVII-7（PDF p. 6–7），Figure 2 | `"Figure 2 shows the valve sequence for a typical shutdown from near 100% of rated power. The oxidizer preburner oxidizer valve (OPOV) is ramped closed first followed shortly by the fuel preburner oxidizer valve (FPOV)."`（Figure 2 `Typical SSME Shutdown Valve Sequence` 繪出 `THRUST LEVEL` 隨 `TIME FROM SHUTDOWN SIGNAL (SECONDS)` 自 `0 s` 之 `100%` 衰減至 `3.5–3.75 s` 趨近 `0%`） | 2026-12-19 |
| 18 | `data/vehicle.yaml` `engine.shutdown_analog_ssme.tau_eff`（建議新增推導欄位） | 推導自類比系統 SSME / RS-25（主衰減段 `0.5–1.5 s` 一階指數擬合） | `0.68–0.89`（`1.0 s` 處對應 `0.79`） | `s` | 【推導】 | primary | 由 #17（NTRS `19860015053` p. XVII-7 Figure 2 讀數）以單指數衰減式推導，詳見「推導與類比說明」 | 見 #17 | 見 #17（圖面讀數推導，無原文單一 $\tau$ 數值） | 2026-12-19 |
| 19 | `data/vehicle.yaml` `engine.shutdown_analog_ssme.max_thrust_decay_rate`（建議新增類比欄位） | 類比：SSME / RS-25（ICD 結構限制之最大推力衰減率與閥門關速） | `3.114`（`700,000 lbf/s`；OPOV 初始關速 `45 %/s`、MOV 關速 `40 %/s`） | `MN/s` | 【類比】 | secondary | Bob Biggs (Rocketdyne Division, Rockwell International)，*Space Shuttle Main Engine — The First Ten Years*，American Astronautical Society National Conference & Annual Meeting，1989-11-02，`https://archive.org/download/GandalfDDI-SpaceShuttleDocuments/SSME_MPS_Info/Bob%20Biggs%20-%20Space%20Shuttle%20Main%20Engine%20-%20The%20First%2010%20years%2019891102.pdf` | p. 26 & p. 27（Figure 10） | `"The initial OPOV closing rate is limited to 45 percent per second because a faster rate would violate the ICD requirement for a maximum thrust decay rate of 700,000 pounds per second, the orbiter structural limit. ... The MOV is scheduled to close as quickly as possible to terminate all LOX flow. The closing rate, however, is limited to 40 percent per second..."` | 2026-12-19 |
| 20 | `data/vehicle.yaml` `engine.shutdown_analog_ssme.valve_sequence`（建議新增類比欄位） | 類比：SSME / RS-25（主級關機開迴路閥門速率與預燃室吹除時序） | FPOV `18 %/s`（比較位 `40%`）；OPOV `30 %/s`（關機 `+1.42 s` 改 `200 %/s`）；預燃室吹除開啟 `1.8 s` | `%/s / s` | 【類比】 | primary | Ed Nemeth, Ron Anderson, Joe Ols, Mark Olsasky (Rocketdyne)，*Reusable Rocket Engine Intelligent Control System Framework Design, Phase 2*，NASA Lewis Research Center，NASA CR-187043 (NTRS `19910021905`)，1991-09-01，`https://ntrs.nasa.gov/api/citations/19910021905/downloads/19910021905.pdf` | p. 188（PDF p. 188，Appendix 4） | `"Set Sequence for Shutdown from Mainstage: (a) Set FPOV Shutdown compare position No. 3 to 40% open. (b) Set FPOV Shutdown actuator rate No. 2 to 18%/second. (c) Set OPOV Shutdown actuator rate No. 3 to 30%/second. (d) Set OPOV Shutdown actuator rate (effective at Shutdown + 1.42 sec) to 200%/second. (e) Set Preburner Shutdown Purge ON time equation to accommodate time = 1.8 sec at RPL and at 65% RPL (i.e., zero slope)."` | 2026-12-19 |
| 21 | `data/vehicle.yaml` `engine.shutdown_analog_lox_rp.thrust_decay_curve`（建議新增類比欄位） | 類比：NASA SP-8030 典型液氧／煤油（LOX/RP）助推級液體引擎（快動閥關閉） | `0.06 s` 起急降、`0.10 s` 約 `35%`、`0.13 s` 約 `20%`、`0.20–0.35 s` 尾段平台 `13–16%`、`0.52 s` 歸零 | `s / %` | 【類比】 | standard | NASA Space Vehicle Design Criteria (Structures)，*Transient Loads from Thrust Excitation*，NASA SP-8030 (NTRS `19710014805`)，NASA Langley Research Center，1969-02，`https://ntrs.nasa.gov/api/citations/19710014805/downloads/19710014805.pdf` | p. 5（PDF p. 9，Figure 3）& p. 6（PDF p. 10） | `"Typical thrust-decay curves from static firings of liquid- and solid-propellant engines are shown in figures 3 and 4. ... It should be noted that in liquid systems thrust decays rapidly because the propellant flow is closed by quick-acting shutdown valves."`（Figure 3 `Sample thrust-decay curves for liquid-propellant engines` 繪出 LOX/RP 引擎自 `0` 至 `0.52 s` 歸零之歸一化推力曲線） | 2026-12-19 |

---

## search_log

### #4（`tvc.gimbal_limit_raptor2_unofficial`，【非正規】）
- **查過的來源**：SpaceX 官網 Starship 車輛頁（`https://www.spacex.com/vehicles/starship`）、SpaceX Updates（`https://www.spacex.com/updates`）、`@SpaceX` X 貼文（`1692260577866092863`）、Everyday Astronaut 網站（`https://everydayastronaut.com/spacex-raptor-engine-comparison/`）。
- **關鍵字**：`"Raptor" "gimbal" degrees "15 degrees" OR "gimbal range" "Elon Musk" OR "SpaceX"`、`site:spacex.com "gimbal" starship`。
- **結果**：SpaceX 官方 X 貼文（#3）僅證實單次靜態試車偏轉 `15 deg`，未說明雙軸對稱上限或飛行軟體限幅；Everyday Astronaut（2022-07-14）明確記載 Raptor 2 於 Y、Z 軸各可擺動 `15 deg`，但屬非官方航太分析媒體，故標記【非正規】（`unofficial`）。

### #5（`tvc.gimbal_limit` — Starship V3 / Raptor 3 飛行擺動角上限，【找不到】）
- **查過的來源**：
  1. SpaceX 官網 Starship 車輛頁（`https://www.spacex.com/vehicles/starship`）：僅載明直徑、高度、推力與 Super Heavy 內圈 13 顆可擺動，未公開擺動角上限。
  2. SpaceX Updates（`https://www.spacex.com/updates`，含 2026-05-12 *Starship V3 Change Highlights* 與 2023-09-08 更新）：僅提及內圈 13 顆 TVC 硬體加裝熱防護罩與電動馬達致動，無擺動角度數。
  3. SpaceX Flight 2 / Flight 3 官方飛行頁（`https://www.spacex.com/launches/starship-flight-2`、`starship-flight-3`）：無 TVC 角度規格。
  4. FAA 公開文件（`site:faa.gov "electric" "TVC" "Starship" filetype:pdf`）：無 Starship TVC 擺動角規格。
  5. SpaceX 官方 X 貼文（#3，2023-08-17）：僅屬 Raptor 2 時期 McGregor 試車台單次 `15 deg` 靜態試車示範，不能直接等同 Starship V3 / Raptor 3 飛行構型（尤其 Super Heavy 內圈 13 顆受相鄰引擎間距約束）之最大擺動角上限。
- **結論**：Raptor 3 飛行構型（Super Heavy 內圈 13 顆與 Ship 海平面 3 顆）之正式擺動角上限未公開，標記【找不到】。

### #6（`tvc.gimbal_rate_limit` — Raptor 擺動角速率上限，【找不到】）
- **查過的來源**：SpaceX 官網（`site:spacex.com`）、X 貼文與新聞報導、FAA 文件、NASA NTRS、公開學術論文（arXiv / Digital Commons / ResearchGate）。
- **關鍵字**：`"Raptor" "slew rate" OR "gimbal rate" "SpaceX"`、`"Raptor" "gimbal" "slew" OR "deg/s" OR "degrees per second" "SpaceX"`、`site:spacex.com "electric" "TVC" OR "thrust vector control" OR "gimbal" starship`。
- **結果**：所有官方與非官方公開來源均無 Raptor（含 Raptor 1 / 2 / 3）之擺動角速率（`deg/s`）或線性致動速率（`mm/s`）數值；僅見業餘討論與無根據估測，未予採信，標記【找不到】。

### #7（`tvc.actuator_bandwidth` — Raptor 電動 TVC 閉迴路頻寬，【找不到】）
- **查過的來源**：同 #6（SpaceX 官網、Updates、飛行頁、FAA 文件、NASA NTRS、公開論文）。
- **關鍵字**：同 #6，另加 `"Raptor" "TVC" "bandwidth" "Hz"`、`"Starship" "electric TVC" "bandwidth"`。
- **結果**：SpaceX 未曾公開 Starship / Super Heavy 電動 TVC 致動器之閉迴路頻寬、步階響應時間或阻尼比，標記【找不到】；C133 模擬請改採 #8–#16 之航太 EMA TVC 類比規格。

---

## 推導與類比說明

### 1. 航太電動機械致動器（EMA）TVC 類比（#8–#16）
- **參考系統 A：NASA MSFC 重型運載器／SSME 級 EMTVC（#8–#11，NTRS `19940025147`，`primary`）**
  - **相似性理由**：此系統專為取代太空梭主引擎（SSME / RS-25，大型高壓分級燃燒液體引擎，與 Raptor 同級）及重型運載器液壓 TVC 而設計與實測，具備雙通道／四通道冗餘無刷電動馬達、滾柱螺桿線性致動器，並直接以 SSME 頻寬與相位延遲規範包絡（`4.0 Hz`、`1 Hz` 相位延遲 `20–25 deg`、阻尼比 `0.5–0.6`；第二代 45 hp 設計需求 `≥ 4.2 Hz`、`200.2 kN` 動態負載）進行慣性負載台測試。其推力等級、引擎轉動慣量與動態頻寬需求最接近 Starship / Super Heavy 之大型液體引擎電動 TVC。
- **參考系統 B：ESA / SABCA / Avio Vega-C P120C（與 Z40）及 Vega P80 EMA TVC（#12–#16，EUCASS 2019 & ESMATS 2009，`secondary`）**
  - **相似性理由**：Vega / Vega-C 是目前全球少數已投入軌道飛行並公開完整工程規格表的全電動高推力運載火箭 TVC 系統（無刷永磁同步馬達驅動行星滾柱螺桿，Vega-C P120C 更採無齒輪箱直驅架構、30 kW 輸出功率、135 kN 堵轉推力、380 mm/s 線性速率、8 Hz -3 dB 頻寬；Vega P80 為 100 kN、400 mm/s、8 Hz；液體第四節 AVUM 為 3.5 Hz、80 mm/s）。雖然 P120C / P80 屬固體助推器噴管擺動，但與 Super Heavy 內圈 13 顆 Raptor 電動 TVC 同為數十 kW 級、百 kN 負載級航太高功率 EMA，可用以界定現代直驅航太 EMA 頻寬上限（`7–8 Hz`）與線性速率量級（`380–400 mm/s`），與 NASA MSFC SSME 級 EMA（`4.0–4.2 Hz`、`127–172.7 mm/s`）共同構成合理的類比區間。

### 2. 液體火箭引擎關機推力衰減瞬態類比與推導（#17–#21）
- **參考系統 A：SSME / RS-25 關機關斷瞬態（#17、#19、#20，NTRS `19860015053`、Biggs 1989、NTRS `19910021905`）**
  - **相似性理由**：SSME / RS-25 與 Raptor 同為高室壓、高功率／低轉動慣量、具雙預燃室之封閉式分級燃燒（staged-combustion）大型可重複使用液體火箭引擎。這類引擎關機時無法像簡單氣體發生器或擠壓式引擎瞬間截斷推力，必須依序關閉預燃室氧化劑閥（OPOV、FPOV）與主氧化劑閥（MOV）並延後關閉主燃料閥（MFV）同時注入氦氣吹除，以避免渦輪超速、富氧燒蝕或箭體結構過載。因此 SSME 實測之關機曲線（#17：`0.5 s` 降至約 `57%`、`1.0 s` 降至約 `28%`、`1.5 s` 降至約 `11%`、`3.5–3.75 s` 歸零）與最大推力衰減率上限（#19：`3.114 MN/s`）是 Raptor 分級燃燒關機瞬態最貼近之公開同級硬體類比。
- **推導項 #18（SSME 主衰減段等價一階時間常數 $\tau_{\text{eff}}$）**：
  - **公式**：假設主衰減段以一階指數衰減模型 $F(t) = F_0 e^{-t/\tau}$ 近似，則 $\tau = -t / \ln(F(t)/F_0)$。
  - **輸入來源（均取自 #17，NTRS `19860015053` p. XVII-7 Figure 2）**：
    - $t = 0.5\text{ s}$、$F/F_0 \approx 0.57 \implies \tau = -0.5 / \ln(0.57) \approx 0.89\text{ s}$
    - $t = 1.0\text{ s}$、$F/F_0 \approx 0.28 \implies \tau = -1.0 / \ln(0.28) \approx 0.79\text{ s}$
    - $t = 1.5\text{ s}$、$F/F_0 \approx 0.11 \implies \tau = -1.5 / \ln(0.11) \approx 0.68\text{ s}$
  - **說明**：因 SSME 實際關機採開迴路多段閥門斜坡（#20），衰減並非嚴格單一指數；若 C133 採用一階指數模型近似分級燃燒引擎熄火推力衰減，建議以 $\tau \in [0.68, 0.89]\text{ s}$（中位數 `0.79 s`）作為 SSME 類比值，並可與分段查表曲線（#17）交叉驗證。
- **參考系統 B：NASA SP-8030 典型 LOX/RP 液體助推引擎關機曲線（#21，NTRS `19710014805`，`standard`）**
  - **相似性理由**：代表快動閥關閉之傳統液氧／碳氫（LOX/RP）助推級液體引擎（主衰減於 `0.06–0.13 s` 完成，殘餘尾段於 `0.52 s` 歸零），可作為 C133「快速截斷（如緊急關機或低室壓快速關閥）」之下界敏感度對照；相較之下，分級燃燒引擎（SSME，#17）因需有序降載雙預燃室與吹除，關機尾段顯著較長（`1.5 s` 降至約 `11%`、`3.5–3.75 s` 歸零）。

---

## 給製作端的建議

1. **`data/vehicle.yaml` 現有 `tvc.gimbal_limit`（`10.5 deg`，SSME 類比）**：建議保留現有 SSME `10.5 deg` 類比作為預設或保守基準，同時可在說明中補註 SpaceX 官方 X 貼文（#3，2023-08-17）已實證 Raptor 2 於試車台以 `15 deg` 偏轉長時間點火，與現有 `gimbal_limit_sensitivity_high: 15.75 deg`（裁定 15 敏感度上界）高度吻合。
2. **C133 TVC 致動器動態模型參數選取**：因 Raptor TVC 頻寬與角速率均屬【找不到】（#6、#7），建議 C133 採二階致動器動態模型（$\omega_n = 2\pi f_{\text{bw}}$、阻尼比 $\zeta$），以 NASA MSFC SSME 級 EMTVC 實測值（#8：`f_bw = 4.0 Hz`、$\zeta = 0.5\text{–}0.6$）為基準，並以 Vega-C P120C 直驅 EMA（#12：`f_bw = 8.0 Hz`）作為高頻寬敏感度上界；致動器形式欄位建議新增 `tvc.actuator_type: electric`（一手來源 #2），並於 `booster.gimballed_engine_count: 13` 補註 V3 官網更新（#1）。
3. **C133 引擎熄火推力衰減模型**：建議以 SSME 分級燃燒關機曲線（#17）或推導等價時間常數 $\tau \approx 0.79\text{ s}$（區間 `0.68–0.89 s`，#18）作為分級燃燒引擎（Raptor）之基準類比，並以 NASA SP-8030 LOX/RP 快動閥曲線（#21，主衰減 `0.06–0.13 s`、歸零 `0.52 s`）作為快速截斷敏感度對照，測試不對稱推力下 TVC 補償能力。

---

## 審查回覆
（初次交付，尚無審查意見。）
