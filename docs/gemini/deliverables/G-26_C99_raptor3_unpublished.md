# G-26：C99、C75 Raptor 3 未公開參數（海平面比衝、燃燒室壓力、預燃室與渦輪入口溫度上限）

派工日期：2026-12-19　完成日期：2026-12-19

## 摘要
共 12 筆：找到一手 0 筆，非正規 4 筆，類比 4 筆，推導 0 筆，找不到 4 筆。

## 結果

| # | 參數（repo 內路徑） | 構型 | 數值 | 單位 | 標註 | 來源等級 | 引用（標題、單位、日期、網址） | 頁碼／時間戳 | 原文摘錄 | 存取日期 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | `raptor.raptor3.isp_sl`（海平面比衝，SpaceX 官方一手值） | Raptor 3（2026 飛行版 `250 tf`） | — | `s` | 【找不到】 | — | 見 `search_log`（SpaceX 官網、`Introducing Starship V3` 2026-05-12 更新、FAA 環評與 `@SpaceX` 2024-08-03 貼文均未公開 Raptor 3 海平面比衝） | — | — | 2026-12-19 |
| 2 | `raptor.raptor3.isp_sl`（歷史背景對照：海平面版 Raptor 之真空比衝 vs 真空版比衝） | Raptor 1（2019-09，非 Raptor 3） | `~350`（海平面版之真空比衝）；`~380`（真空噴嘴版） | `s` | 【非正規】 | unofficial | Elon Musk 個人 X 貼文（`@elonmusk`）, 2019-09-09, https://x.com/elonmusk/status/1171118891671490560 （經 X 官方 oEmbed API `https://publish.x.com/oembed?url=https://x.com/i/status/1171118891671490560` 直接驗證） | 貼文正文（2019-09-09） | "Sea level Raptor’s vacuum Isp is ~350 sec, but ~380 sec with larger vacuum-optimized nozzle" | 2026-12-19 |
| 3 | `raptor.raptor3.isp_sl`（跨代非官方對照：Raptor 2 海平面比衝） | Raptor 2（2022，非 Raptor 3；對照 Raptor 1） | `327`（Raptor 2）；`~330`（Raptor 1） | `s` | 【非正規】 | unofficial | *Raptor 1 vs Raptor 2: What did SpaceX change?*, Everyday Astronaut, 2022-07-14, https://everydayastronaut.com/spacex-raptor-engine-comparison/ | §Comparing Raptor 1 and Raptor 2 | "The downside, though, of opening the throat is a ~1% decrease in ISP: Raptor 1 hit roughly 330 seconds of ISP while Raptor 2 reaches 327 seconds." | 2026-12-19 |
| 4 | `raptor.raptor3.chamber_pressure`（名目飛行版燃燒室壓力，SpaceX 官方一手值） | Raptor 3（2026 飛行版 `250 tf`） | — | `Pa` | 【找不到】 | — | 見 `search_log`（SpaceX 官網、`Introducing Starship V3` 2026-05-12 更新與 FAA 文件均未公開飛行版 `250 tf` Raptor 3 之名目室壓） | — | — | 2026-12-19 |
| 5 | `raptor.raptor3.chamber_pressure`（早期試車台峰值室壓） | Raptor V3 早期試車版（2023-05，推力 `269 tf`，非 2026 飛行版 `250 tf`） | `350`（`3.50e7 Pa`） | `bar` | 【非正規】 | unofficial | Elon Musk 個人 X 貼文（`@elonmusk`）, 2023-05-13, https://x.com/elonmusk/status/1657249739925258240 （經 X 官方 oEmbed API `https://publish.x.com/oembed?url=https://x.com/i/status/1657249739925258240` 直接驗證） | 貼文正文（2023-05-13） | "Raptor V3 just achieved 350 bar chamber pressure (269 tons of thrust). Congrats to @SpaceX propulsion team! Starship Super Heavy Booster has 33 Raptors, so total thrust of 8877 tons or 19.5 million pounds." | 2026-12-19 |
| 6 | `raptor.raptor3.chamber_pressure`（跨代非官方對照：Raptor 2 常態燃燒室壓力） | Raptor 2（2022，非 Raptor 3；對照 Raptor 1） | `300`（`3.00e7 Pa`，較 Raptor 1 增 `50 bar`） | `bar` | 【非正規】 | unofficial | *Raptor 1 vs Raptor 2: What did SpaceX change?*, Everyday Astronaut, 2022-07-14, https://everydayastronaut.com/spacex-raptor-engine-comparison/ | §Comparing Raptor 1 and Raptor 2 | "Raptor 2's MCC pressure is an astounding 300 bar, up 50 bar from Raptor 1 — the highest MCC pressure of any rocket engine ever." | 2026-12-19 |
| 7 | `raptor.raptor3.l1.turbine_inlet_temperature_limit_fuel_rich`（Raptor 3 富燃預燃室／渦輪入口溫度上限，本體數據） | Raptor 3（及 Raptor 全系列） | — | `K` | 【找不到】 | — | 見 `search_log`（SpaceX 官方文件、Musk 貼文與訪談均未公開 Raptor 富燃預燃室或渦輪入口溫度及上限） | — | — | 2026-12-19 |
| 8 | `raptor.raptor3.l1.turbine_inlet_temperature_limit_fuel_rich`（文獻類比：LOX/CH4 富燃分級燃燒渦輪入口設計約束區間） | Raptor 3 L1（類比：EADS-ST / DLR 2006 LOX/CH4 富燃分級燃燒，`400–650 bar` 預燃室） | `900–950`（設計約束區間；`190 bar` 參考循環主室噴注溫 `~880`） | `K` | 【類比】 | secondary | *Investigation on the Reusability Potential of Today's Rocket Engines for First Generation Reusable Systems — Final Report* (EADS-ST Proposal No. 05.2.22.0098 / DLR FKZ 50JR0502), D. Preclik et al., EADS Space Transportation GmbH, 2006-04, https://edocs.tib.eu/files/e01fb08/565308254.pdf | §2.4.8.1 printed p. 57–58 (PDF p. 61–62, Fig. 2-28); printed p. 48 (PDF p. 52) | "for fuel-rich pre-combustion, the turbine inlet temperature will range within 900 K to 950 K." / "The respective cycle analysis delivers a temperature of roughly 880 K for the preburner gas." | 2026-12-19 |
| 9 | `raptor.raptor3.l1.turbine_inlet_temperature_limit_fuel_rich`（文獻類比：SSME / RS-25 HPFTP 富燃渦輪入口工況溫度） | Raptor 3 L1（類比：SSME Block IIA 104.5% RPL 與 SSME 109% FPL，LOX/LH2 富燃分級燃燒） | `994.3`（`1,330 °F`，104.5% RPL）；`1,059.2`（`786 °C`，109% FPL 第一級轉子總溫） | `K` | 【類比】 | primary | *Space Shuttle Main Engine Orientation* (BC98-04), Rocketdyne Propulsion & Power (Boeing), 1998-06, http://large.stanford.edu/courses/2011/ph240/nguyen1/docs/SSME_PRESENTATION.pdf ；*Thermal Finite-Element Analysis of Space Shuttle Main Engine Turbine Blade* (NASA TM-100117 / NTRS 19880004363), A. Abdul-Aziz, M. T. Tong & A. Kaufman, NASA Lewis Research Center, 1987-10, https://ntrs.nasa.gov/api/citations/19880004363/downloads/19880004363.pdf | BC98-04 printed Slide 67 (PDF p. 73); NTRS 19880004363 Table 1 printed p. 4 (PDF p. 6) | "Turbine inlet temp (°F) 1,330"（BC98-04 Slide 67）；"TABLE 1.-ROCKWELL INTERNATIONAL SSME HPFTP TURBINE GAS-PATH CONDITIONS [Reference, 12-7-83 balance at full power level...] Temperature, °C: Total 786"（NASA TM-100117 Table 1） | 2026-12-19 |
| 10 | `raptor.raptor3.l1.turbine_inlet_temperature_limit_ox_rich`（Raptor 3 富氧預燃室／渦輪入口溫度上限與 SX500 合金限溫，本體數據） | Raptor 3（及 Raptor 全系列） | — | `K` | 【找不到】 | — | 見 `search_log`（SpaceX 官方與 Musk 均未公開 Raptor 富氧預燃室／渦輪入口溫度或 SX500 合金最高容許溫度） | — | — | 2026-12-19 |
| 11 | `raptor.raptor3.l1.turbine_inlet_temperature_limit_ox_rich`（文獻類比：LOX/CH4 與 LOX/RP-1 富氧分級燃燒最高容許渦輪入口溫） | Raptor 3 L1（類比：EADS-ST / DLR 2006 LOX/CH4 富氧預燃室 `400–650 bar` 與 LOX/RP-1 ORSC） | `700–750`（LOX/CH4 富氧預燃室設計區間）；`700`（LOX/RP-1 ORSC 最高容許溫，`O/F = 55`） | `K` | 【類比】 | secondary | *Investigation on the Reusability Potential of Today's Rocket Engines for First Generation Reusable Systems — Final Report* (EADS-ST Proposal No. 05.2.22.0098 / DLR FKZ 50JR0502), D. Preclik et al., EADS Space Transportation GmbH, 2006-04, https://edocs.tib.eu/files/e01fb08/565308254.pdf | §2.4.8.1 printed p. 58 (PDF p. 62); printed p. 32 (PDF p. 36) | "In regard to oxidizer-rich pre-combustion, a lower turbine inlet temperature of 700 K to 750 K is envisaged in order to be compatible with the harsh corrosive environment." / "operated in an oxidizer-rich mode at a mixture ratio of 55 in order not to exceed the maximum tolerable turbine inlet temperature of 700 K." | 2026-12-19 |
| 12 | `raptor.raptor3.l1.turbine_inlet_temperature_limit_ox_rich`（文獻類比：NASA 高壓 LOX/碳氫 雙預燃室計畫渦輪驅動氣溫目標區間） | Raptor 3 L1（類比：NASA CR-165404 高壓 LOX/HC 富燃與富氧雙預燃室計畫，`27.6–48.3 MPa`） | `889–944`（`1,600–1,700 °R`，富燃 `O/F ≈ 0.25` 與富氧 `O/F ≈ 40` 材料限制下之渦輪驅動氣溫目標區間） | `K` | 【類比】 | primary | *Fuel/Oxidizer-Rich High-Pressure Preburners* (NASA CR-165404 / NTRS 19820002372), L. Schoenman, Aerojet Liquid Rocket Company for NASA Lewis Research Center, 1981-10, https://ntrs.nasa.gov/api/citations/19820002372/downloads/19820002372.pdf | §I Introduction, printed p. 1 (PDF p. 19) | "These preburners must operate at pressures of 27576 to 48258 kPa (4000 to 7000 psia) and at extremely fuel-rich (O/F~0.25:1) and oxidizer-rich (O/F~40:1) mixture ratios in order to provide turbine drive gases having temperatures in the 889-944°K (1600-1700°R) range." | 2026-12-19 |

## search_log

### #1、#2、#3 `raptor.raptor3.isp_sl`（【找不到】官方 Raptor 3 海平面比衝；附 #2、#3【非正規】歷史對照）
- **查過的來源**：
  1. SpaceX 官方 CMS API `https://content.spacex.com/api/spacex-website/updates` 中 2026-05-12 *Introducing Starship V3*（`updateId: "starship-v3"`，§Raptor 3 Change Highlights）；
  2. `@SpaceX` 2024-08-03 X 官方貼文 `https://x.com/SpaceX/status/1819772716339339664`（經 `https://publish.x.com/oembed?url=https://x.com/i/status/1819772716339339664` 再次直接驗證）；
  3. Elon Musk 個人 X 貼文 `https://x.com/elonmusk/status/1171118891671490560`（2019-09-09，經 X oEmbed API 直接驗證）；
  4. SpaceX Starship 官網頁（`spacex.com/vehicles/starship`）、Everyday Astronaut（2022-07-14）、NASASpaceFlight、SpaceNews、Teslarati。
- **關鍵字**：`"Raptor 3" "specific impulse" OR "Isp" "sea level" OR "vacuum" SpaceX OR Musk`；`"Raptor 3" "327" OR "330" OR "350" "sea level" "Isp" OR "specific impulse" SpaceX OR Musk`；`"SpaceX" "Raptor 3" "250 tf" "275 tf" "specific impulse" OR "chamber pressure" 2026`；`"Raptor 2" "327" "Isp" OR "specific impulse" "Musk" OR "SpaceX"`。
- **結果**：
  - SpaceX 2026-05-12 *Introducing Starship V3* 官方更新僅載明飛行版 Raptor 3 海平面推力 `250 tf (551,000 lbf)`（自 Raptor 2 之 `230 tf` 提升）、真空版 `275 tf (606,000 lbf)`（自 `258 tf` 提升）與海平面版引擎質量 `1,525 kg`（自 `1,630 kg` 降低），**全文隻字未提比衝（$I_{sp}$）或室壓（$P_c$）**。
  - `@SpaceX` 2024-08-03 貼文（`1819772716339339664`，repo 已收錄於 `raptor.raptor3_2024_target.isp_unlabelled`）逐字載為 `"Raptor 3 (sea level variant) Thrust: 280tf Specific impulse: 350s Engine mass: 1525kg Engine + vehicle-side commodities and hardware mass : 1720kg"`，未標明 `350 s` 為海平面或真空比衝，且對應 2024 年 `280 tf` 目標規格而非 2026 飛行版 `250 tf`；後續無任何 SpaceX 官方貼文或 Musk 訪談澄清 Raptor 3 之海平面比衝。
  - #2（Musk 2019-09-09 貼文 `1171118891671490560`）明確區分 `"Sea level Raptor’s vacuum Isp is ~350 sec, but ~380 sec with larger vacuum-optimized nozzle"`，顯示海平面構型 Raptor 之 `~350 s` 歷史上即指其**真空比衝**而非海平面比衝；#3（Everyday Astronaut 2022-07-14）則記錄 Raptor 1 約 `330 s`、Raptor 2 為 `327 s`。兩者皆屬非官方跨代歷史對照（【非正規】、`unofficial`），不可充作 Raptor 3 `isp_sl`。

### #4、#5、#6 `raptor.raptor3.chamber_pressure`（【找不到】官方飛行版名目室壓；附 #5、#6【非正規】試車峰值與 Raptor 2 對照）
- **查過的來源**：
  1. SpaceX 官方 2026-05-12 *Introducing Starship V3*（CMS API）；
  2. Elon Musk 個人 X 貼文 `https://x.com/elonmusk/status/1657249739925258240`（2023-05-13，經 X oEmbed API 直接驗證）；
  3. Everyday Astronaut（2022-07-14）、Teslarati（2022-01-04）。
- **關鍵字**：`"Raptor 3" "350 bar" SpaceX May 2023 OR 2024 OR 2025 OR 2026`；`"Raptor V3 just achieved 350 bar" "status/" OR "twitter.com" OR "x.com"`；`"Raptor 3" "chamber pressure" "350 bar" OR "300 bar" "250" OR "280" SpaceX OR Musk 2024 OR 2025 OR 2026`；`"Raptor 2 now operates routinely at 300 bar" "status"`。
- **結果**：
  - SpaceX 官方 2026-05-12 *Introducing Starship V3* 與官網載具頁均未公開 2026 飛行版 `250 tf` Raptor 3 之名目燃燒室壓力，故 #4 標【找不到】。
  - 公開唯一具名來源為 #5 Elon Musk 2023-05-13 個人 X 貼文（`1657249739925258240`，【非正規】、`unofficial`），記載早期試車台 Raptor V3 達成 `350 bar` 室壓與 `269 tf` 推力——須嚴格區分此為**2023 年試車台峰值（`269 tf`）**，而非 2026 年飛行版（`250 tf`）之名目飛行室壓。
  - #6 列出 Raptor 2 常態室壓 `300 bar`（Everyday Astronaut 2022-07-14，【非正規】、`unofficial`）以資跨代區分。

### #7 `raptor.raptor3.l1.turbine_inlet_temperature_limit_fuel_rich`（【找不到】Raptor 本體數值）
- **查過的來源**：SpaceX 官網與 2026-05-12 *Introducing Starship V3*、Elon Musk 公開貼文與訪談、NASA NTRS、DLR elib、TIB Hannover、AIAA ARC。
- **關鍵字**：`"Raptor" "preburner" OR "turbine" "temperature" SpaceX OR Musk OR "SX500"`；`"SSME" "HPFTP" "turbine" "redline" OR "maximum" "temperature" site:ntrs.nasa.gov`；`"HPFTP" "turbine discharge temperature" "redline" "°R" OR "R" site:ntrs.nasa.gov`；`"Fuel Preburner" "redline" "°R" OR "R" "SSME" site:ntrs.nasa.gov`。
- **結果**：SpaceX 與 Musk 從未公開 Raptor（1、2 或 3）富燃預燃室或渦輪入口之運作溫度或材料上限（#7 標【找不到】）。於公開技術文獻查得兩項可直接驗證 PDF 原文之【類比】基準（#8 EADS-ST / DLR 2006 LOX/CH4 富燃設計區間 `900–950 K`；#9 Rocketdyne BC98-04 104.5% RPL `994.3 K` 與 NASA TM-100117 109% FPL `1,059.2 K`）。另查得 SSME Phase II 試驗之 HPOTP 渦輪出口紅線為 `1,760 °R`（`977.8 K`，NTRS 19970028361 PDF p. 5，該側亦為富燃 H2/O2 預燃室；BC98-04 Slide 59 入口工況 `870 °F = 738.7 K`），惟 HPFTP 入口紅線確切數字未見於已下載之 NTRS 19910021905 或 BC98-04 全文。

### #10 `raptor.raptor3.l1.turbine_inlet_temperature_limit_ox_rich`（【找不到】Raptor 本體數值與 SX500 限溫）
- **查過的來源**：SpaceX 官網與 2026-05-12 *Introducing Starship V3*、Elon Musk 公開貼文與媒體報導（含 SX500 合金）、NASA NTRS、ULA RD-180 技術論文（2011）、DLR elib（2026 SLME FFSC）、TIB Hannover（DLR FKZ 50JR0502 2006）、AIAA ARC（IPD AIAA-1996-4264）。
- **關鍵字**：`"SX500" "temperature" OR "preburner" OR "turbine" SpaceX OR Musk`；`"RD-180" "turbine" "inlet temperature" OR "preburner" site:ntrs.nasa.gov OR filetype:pdf`；`"Integrated Powerhead Demonstrator" "preburner" "temperature" site:ntrs.nasa.gov`；`"oxygen-rich" "staged combustion" "turbine" "temperature" "limit" site:ntrs.nasa.gov`。
- **結果**：
  - SpaceX 與 Musk 僅提及開發專有超合金 SX500 用於高壓富氧環境，從未公開 SX500 最高容許溫度或 Raptor 富氧渦輪入口溫度（#10 標【找不到】）。
  - ULA 兩份公開 RD-180 論文（`incorporation-of-rd-180-failure-response-2011.pdf` 與 `rd-180-engine-an-established-record-of-performance-and-reliability-on-atlas-launch-vehicles.pdf`）均僅討論 Hot Gas Duct 溫度感測器監測架構，未列 RD-180 渦輪入口溫度數值；DLR 2026 SLME FFSC 論文（`elib.dlr.de/224883`）Table 6／Table 8 僅列流量與功率，未列 TET 數值。AIAA-1996-4264（IPD，付費牆僅摘要可見）於搜尋摘要提及氫富預燃室 `1,400 °R`（`778 K`）與混合預燃室驅動氣 `1,250 °R`（`694 K`），因無法取得全文 PDF 核對頁碼與前後文，依規範不列為獨立表列值。
  - 本次已下載並全文核對兩份新文獻類比（不重複 G-04 之 RD-170 `770 K`／泵壓／壓比／效率）：#11 EADS-ST / DLR 2006（LOX/CH4 富氧 `700–750 K`、LOX/RP-1 ORSC 最高容許 `700 K`）與 #12 NASA CR-165404（LOX/HC 高壓雙預燃室 `889–944 K`）。

## 推導與類比說明

### 【類比】項目
- **#8（`turbine_inlet_temperature_limit_fuel_rich`：`900–950 K`）**：參考系統為 **EADS-ST / DLR 2006 可重複使用一級引擎研究（FKZ 50JR0502）之 LOX/CH4 富燃分級燃燒預燃室**（預燃室壓力 `400–650 bar`，Fig. 2-28）。相似性理由：與 Raptor 3 同採 **LOX/CH4 推進劑**、同屬高壓分級燃燒且預燃室壓力涵蓋 `400–650 bar` 級距，並直接以可重複使用渦輪安全運作設定富燃入口溫度設計約束區間（`900–950 K`）。差異在於該研究為 2006 年歐洲 RLV 概念設計約束，並非單晶超合金實測破壞極限，亦低於 Raptor 3 可能採用之現代先進合金上限。
- **#9（`turbine_inlet_temperature_limit_fuel_rich`：`994.3 K` @ 104.5% RPL；`1,059.2 K` @ 109% FPL）**：參考系統為 **SSME / RS-25 高壓燃料渦輪泵（HPFTP）富燃分級燃燒渦輪**（Rocketdyne BC98-04 1998 Slide 67：`1,330 °F = 994.3 K`；NASA TM-100117 1987 Table 1：`786 °C = 1,059.2 K`）。相似性理由：同為實際飛行驗證、可重複使用之高壓富燃分級燃燒渦輪，提供 `104.5%` 與 `109%` 功率點之實機一手入口溫度基準（較 `data/vehicle.yaml` 現行 1973 年 SP-8107 早期 EPL 資料 `1,028.15 K` 補齊 1987–1998 年實飛 Block IIA 與 109% FPL 數據）。差異在於 SSME 為 LOX/LH2 工質，且兩值均為**實機運作點溫度**而非材料破壞上限。
- **#11（`turbine_inlet_temperature_limit_ox_rich`：`700–750 K` LOX/CH4；`700 K` LOX/RP-1）**：參考系統為 **EADS-ST / DLR 2006 可重複使用引擎研究之 LOX/CH4 富氧預燃室（`400–650 bar`）與 LOX/RP-1 ORSC 引擎（`O/F = 55`）**。相似性理由：LOX/CH4 富氧預燃室與 Raptor 3 富氧側推進劑、預燃室壓力級距（`400–650 bar`）及可重複使用壽命目標高度對應，直接給出高腐蝕富氧環境之保守設計上限 `700–750 K`。差異在於其為傳統耐氧化材料之歐洲保守設計準則，未計入 SpaceX 專有 SX500 超合金可能帶來之更高耐溫能力。
- **#12（`turbine_inlet_temperature_limit_ox_rich`：`889–944 K` / `1,600–1,700 °R`）**：參考系統為 **NASA CR-165404（Aerojet / NASA LeRC 1981）高壓 LOX/碳氫 富燃與富氧雙預燃室計畫**（室壓 `27.6 MPa / 4,000 psia` 級，預燃室 `27.6–48.3 MPa / 4,000–7,000 psia`，雙預燃室全流量架構：富燃 `O/F ≈ 0.25`、富氧 `O/F ≈ 40`）。相似性理由：與 Raptor 3 同採 **LOX/碳氫、獨立富燃與富氧雙預燃室**架構，壓力達 `483 bar` 級距，且該區間（`889–944 K`）涵蓋 repo 既有 ARES 實測值 `932 K`（NTRS 19810014653 p. 129），可作為高壓富氧碳氫預燃室之文獻參考上界區間；差異在於該計畫燃料為 RP-1 而非 CH4，且屬 1981 年預研計畫目標區間。

## 給製作端的建議

1. **`raptor.raptor3.isp_sl` 維持 `unverified`（由引擎模型推導），切勿誤用 `350 s`**：SpaceX 2026-05-12 *Introducing Starship V3* 未公開任何比衝，且 #2（Musk 2019-09-09 貼文 `1171118891671490560`）印證海平面版 Raptor 之 `~350 s` 指的是其**真空比衝**而非海平面比衝。建議維持 `data/vehicle.yaml` 現行做法：`raptor.raptor3.isp_sl` 保持 `value: null, status: unverified`，`raptor.raptor3_2024_target.isp_unlabelled = 350.0 s` 僅作報告交叉比對、絕不作為海平面比衝驗證門檻。
2. **`raptor.raptor3.chamber_pressure` 維持 `unverified`，並於註記明確區分 2023 試車峰值與 2026 飛行版**：#5（Musk 2023-05-13 貼文 `1657249739925258240`，【非正規】）之 `350 bar` 對應早期試車台 `269 tf` 推力，非 2026 飛行版 `250 tf` 名目室壓；建議維持 `raptor.raptor3.chamber_pressure` 為 `unverified`（L1 仍以 `l1.chamber_pressure_100` 對 `250 tf` 校準），僅可將 `350 bar @ 269 tf (2023-05 test, unofficial)` 附記於 `search_log` 供參考。
3. **預燃室／渦輪入口溫度上限維持「只報告（report-only）」定位，不得用於判定不可運作**：Raptor 3 富燃與富氧兩側均無本體公開上限（#7、#10 皆【找不到】），且公開文獻類比橫跨 `900–1,059 K`（富燃側 #8、#9）與 `700–944 K`（富氧側 #11、#12），均屬傳統合金設計準則或他型引擎運作點，不足以判定採用 SX500 等現代超合金之 Raptor 3 的材料破壞界線。建議維持 `turbine_inlet_temperature_limit_fuel_rich` 與 `turbine_inlet_temperature_limit_ox_rich` 為 `unverified`，僅將本次查得之 #8、#9、#11、#12 補入 `search_log` 作為 C99／C75 報告對照區間。

## 審查回覆
（初版交付，尚未退回。）
