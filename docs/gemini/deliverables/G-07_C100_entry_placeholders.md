# G-07：C100 `data/entry.yaml` 佔位值來源與推導依據查證

派工日期：2026-12-08　完成日期：2026-12-13

## 摘要
共 16 筆，找到一手 1 筆，推導 4 筆，類比 7 筆，非正規 0 筆，找不到 4 筆。（註：`Gemini.md` 與 `docs/SPEC.md` §16.9 原載「約 17 個」佔位值，其中第 17 筆 `limits.heat_flux`（原佔位值 `1,000 kW/m²`）已於 C95 移除並由 `limits.heat_flux_tps`（`358,000 W/m²`，`status: analog`，來源 `TPSX_RCG`）取代，故現行 `data/entry.yaml` 中實際標為 `status: unverified` 者共 16 筆，以下逐筆完整查證。）

## 結果

| # | 參數（repo 內路徑） | 構型 | 數值 | 單位 | 標註 | 來源等級 | 引用（標題、單位、日期、網址） | 頁碼／時間戳 | 原文摘錄 | 存取日期 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | `data/entry.yaml:vehicle.entry_mass` | Block 2／V3 | —（原佔位值 `120000` 無法查證） | kg | 【找不到】 | — | 詳見 `search_log` #1（SpaceX 官方頁與任務頁、FAA 2022 PEA／2025 Tiered EA／2026 LC-39A EIS／2026 RTLS EA、NASA NTRS 均未公開 Ship 乾重或著陸推進劑質量） | — | — | 2026-12-13 |
| 2 | `data/entry.yaml:vehicle.reference_area` | V3（Block 2 同為 `52 m × 9.0 m`） | 468.0（$52 \times 9.0$；原佔位值 `468.9` 係以非正規 `52.1 m` 計算） | m^2 | 【推導】 | primary | *Starship*，SpaceX，現行頁面（V3）https://www.spacex.com/vehicles/starship/ 與 2025-05-30 存檔（Block 2）https://web.archive.org/web/20250530161342/https://www.spacex.com/vehicles/starship/ ；*Final Tiered Environmental Assessment for SpaceX Starship/Super Heavy Vehicle Increased Cadence at the Boca Chica Launch Site*，FAA，2025-04，https://www.faa.gov/media/94346 | SpaceX 規格表（V3 與 2025-05-30 存檔）；FAA 2025 EA Table 2 p. 10 | `"HEIGHT 52 m / 171 ft"`、`"DIAMETER 9 m / 29.5 ft"`（SpaceX）；FAA 2025 EA Table 2 載直徑 `9 m` | 2026-12-13 |
| 3 | `data/entry.yaml:vehicle.angle_of_attack` | Block 2／V3 | —（原佔位值 `60` 無法查證） | deg | 【找不到】 | — | 詳見 `search_log` #3（SpaceX 官方頁、FAA 文件、NASA NTRS 均未公布 Block 2／V3 再入攻角數值；Flight 11 官網僅稱沿用前次測試攻角，實際飛試量測屬監督裁定 16 範疇） | — | `"Under the same angle of attack tested on the previous flight"`（SpaceX Flight 11 頁，未載度數） | 2026-12-13 |
| 4 | `data/entry.yaml:vehicle.nose_radius` | Block 2／V3 | 4.5（圓柱機身半徑 $D/2 = 9.0/2$） | m | 【推導】 | primary | 輸入直徑：*Starship*，SpaceX，https://www.spacex.com/vehicles/starship/ 與 FAA 2025/04 Final Tiered EA，https://www.faa.gov/media/94346 ；柱面駐點加熱理論：M. E. Tauber，*A Review of High-Speed, Convective, Heat-Transfer Computation Methods*，NASA TP-2914，1989-07，https://ntrs.nasa.gov/api/citations/19890017745/downloads/19890017745.pdf | SpaceX 規格表；FAA EA Table 2 p. 10；NASA TP-2914 doc pp. 7–9（PDF pp. 9–11），eqs. (36a), (40), (41) | `"DIAMETER 9 m / 29.5 ft"`；NASA TP-2914 p. 7 (PDF p. 9): `"the ratio of equation (32) to equation (36a) disagrees by only 5% from the theoretical value of 2^-0.5, which relates the stagnation heating rates on an axisymmetric body and a cylinder."` | 2026-12-13 |
| 5 | `data/entry.yaml:vehicle.wall_enthalpy` | Block 2／V3（壁溫採 `limits.tile_temperature_limit = 1640 K` 類比輸入） | 1806866（相對 0 K 顯焓 `1.807 MJ/kg`；相對 298.15 K 為 `1508256 J/kg`） | J/kg | 【推導】 | primary | 熱力學係數：B. J. McBride, M. J. Zehe & S. Gordon，*NASA Glenn Coefficients for Calculating Thermodynamic Properties of Individual Species*，NASA/TP-2002-211556，2002-09，https://ntrs.nasa.gov/api/citations/20020085330/downloads/20020085330.pdf ；壁溫輸入（`analog`）：NASA Ames TPSX RCG Coating（Material id 7），https://tpsx.arc.nasa.gov/Material?id=7 | NASA/TP-2002-211556 doc p. 2 eq. (2)（PDF p. 10）、Appendix A p. 7（PDF p. 15）、Appendix D `Air`（PDF p. 284）；TPSX RCG `Multiple Use Temperature Limit = 1.64e+03 K` | `"Ho(T)/RT = -a1T^-2 + a2lnT/T + a3 + a4T/2 + a5T^2/3 + a6T^3/4 + a7T^4/5 + b1/T (2)"`；Appendix D `Air`：`MW = 28.9651159`, `H0(298.15)-H0(0) = 8649.264 J/mol`, `Hf(298.15) = -125.530 J/mol` | 2026-12-13 |
| 6 | `data/entry.yaml:entry.interface_altitude` | 通用升力再入載具類比（Space Shuttle 慣例） | 121920（400,000 ft 精確換算） | m | 【類比】 | primary | B. K. Joosten，*Descent Guidance and Mission Planning for Space Shuttle*，NASA JSC，1985-01，https://ntrs.nasa.gov/api/citations/19850008593/downloads/19850008593.pdf （同見 Lu & Rao，AIAA 2004-0702，NTRS 20040035911，p. 7 與 Table 1 p. 9） | doc p. 114（PDF p. 2） | `"Both are defined by the flightpath angle and the inertial velocity at entry interface (400 000 feet altitude)."` | 2026-12-13 |
| 7 | `data/entry.yaml:entry.interface_speed` | V3（Flight 15，首趟入軌返回；次軌道 F13 為 `7413.6`，Block 2 F10／F11 為 `7415.5 / 7417.0`） | 7453.5（121.92 km 處地球相對速度，1σ = 0.01 m/s） | m/s | 一手 | primary | *Starship Flight 15* 官方直播重播，SpaceX，2026-11-14，https://x.com/i/broadcasts/2brajgZlOKRMka （已由 repo `tools/entry_interface.py` 擷取並驗證，登錄於 `data/entry.yaml:interface_states.flight15.speed` 與 `data/reference/webcast/f15_entry_overlay.json`） | 廣播秒 `81904–82414 s`（720p，T+79300.3 s 穿越 121.92 km 處前後 ±30 s 線性擬合） | `f15_entry_overlay.json` 疊字讀數於 T+79300.3 s（121.92 km 穿越點）對應 `7453.5 m/s`（`26833 km/h`，地球相對速度） | 2026-12-13 |
| 8 | `data/entry.yaml:entry.interface_fpa` | V3（Flight 15，首趟入軌返回；次軌道 F13 為 `-0.903`，Block 2 F10／F11 為 `-0.78 / -0.775`） | -0.707（121.92 km 處地球相對航跡角，1σ = 0.0019 deg） | deg | 【推導】 | primary | *Starship Flight 15* 官方直播重播，SpaceX，2026-11-14，https://x.com/i/broadcasts/2brajgZlOKRMka （輸入 `altitude_rate = -91.9 m/s` 與 `speed = 7453.5 m/s`，已登錄於 `data/entry.yaml:interface_states.flight15.flight_path_angle`） | 廣播秒 `81904–82414 s`（110–135 km 高度二次擬合斜率與穿越點速度） | 由 `data/entry.yaml:interface_states.flight15` 實測 `altitude_rate = -91.9 m/s`（1σ = 0.25 m/s）與 `speed = 7453.5 m/s` 依 $\gamma = \arcsin(\dot{h}/V)$ 推得 | 2026-12-13 |
| 9 | `data/entry.yaml:entry.target_range` | 通用低軌返回升力載具類比（ISS 軌道返回 RLV） | 6519000–8715000（`6,519–8,715 km`；輔證：FAA 2026 RTLS EA 載 Starship RTLS AHA 走廊約 `3,700 nmi ≈ 6,852 km`） | m | 【類比】 | primary | P. Lu & P. P. Rao，*An Integrated Approach for Entry Mission Design and Flight Simulations*，AIAA Paper 2004-0702，NASA MSFC／Iowa State／Lockheed Martin，2004-01，https://ntrs.nasa.gov/api/citations/20040035911/downloads/20040035911.pdf （輔證：FAA *Final Tiered EA for Updates to Airspace Closures for Additional Launch Trajectories and Starship Boca Chica Landings*，2026-02-12，https://www.faa.gov/space/stakeholder_engagement/spacex_starship/Final_Tiered_EA_Additional_Launch_Trajectories_Starship_RTLS_mission_profiles_SpaceX_Starship-Super_Heavy_Boca_Chica.pdf ） | Lu & Rao 2004 p. 9 Table 1（121.92 km EI 下程）；FAA 2026 RTLS EA p. 8 | Lu & Rao Table 1: `"Entry conditions at the altitude of 121.92 km (400,000 ft) ... downrange (km): 8160, 8715, 8197, 6519, 6554, 6589"`；FAA 2026 EA p. 8: `"Starship Return to Launch Site operations would impact air routes extending westward from the Boca Chica launch site ... covering approximately 3,700 nautical miles."` | 2026-12-13 |
| 10 | `data/entry.yaml:entry.flip_altitude` | Block 2／V3 | —（原佔位值 `1000` 無法查證） | m | 【找不到】 | — | 詳見 `search_log` #10（SpaceX 官方頁與任務時間軸僅載翻轉計畫時刻未載高度；FAA 各份 EA/EIS 無翻轉高度；第三方 2021 年 SN15 報導約 `500 m` 屬舊原型非官方估計） | — | `"Shortly before reaching the tower, Starship will ignite its three sea-level Raptor engines and flip itself vertical while stowing its flaps."`（SpaceX Updates 頁，未載高度） | 2026-12-13 |
| 11 | `data/entry.yaml:limits.flip_miss` | Block 2／V3 | —（原佔位值 `1000` 無法查證） | m | 【找不到】 | — | 詳見 `search_log` #11（SpaceX 官方頁、FAA 文件與 NASA NTRS 均未公開 Starship 著陸翻轉可修正之水平航程誤差能力） | — | — | 2026-12-13 |
| 12 | `data/entry.yaml:limits.dynamic_pressure` | 通用升力再入載具類比（Space Shuttle／NASA RLV 約束） | 14364（`300 psf`） | Pa | 【類比】 | primary | P. Lu & P. P. Rao，*An Integrated Approach for Entry Mission Design and Flight Simulations*，AIAA Paper 2004-0702，NASA MSFC／Iowa State／Lockheed Martin，2004-01，https://ntrs.nasa.gov/api/citations/20040035911/downloads/20040035911.pdf | p. 7 eq. (36) | `"In addition, the trajectory is further constrained by ... q <= 14364 N/m2 (300 psf) (36)"` | 2026-12-13 |
| 13 | `data/entry.yaml:monte_carlo.sigma_fpa` | 通用軌道再入載具類比（Orion ANTARES 6-DOF） | 0.0333（1σ；來源高斯 3σ = `0.1 deg`） | deg | 【類比】 | primary | J. R. Rea & Z. R. Putnam，*A Comparison of Two Skip Entry Guidance Algorithms*，NASA JSC／Draper Laboratory，2007-08-20，https://ntrs.nasa.gov/api/citations/20070023643/downloads/20070023643.pdf | p. 8 Table 1（`Monte Carlo Dispersions`） | `"Table 1. Monte Carlo Dispersions. ... EI Flight Path Angle | Gaussian | Varies | 0.1°"`（欄位標題為 `3-Sigma or Min/Max`） | 2026-12-13 |
| 14 | `data/entry.yaml:monte_carlo.sigma_speed` | 通用軌道再入載具類比（Orion ANTARES 6-DOF） | 9.144（1σ = `30 ft/s`；來源高斯 3σ = `90 ft/sec = 27.432 m/s`） | m/s | 【類比】 | primary | J. R. Rea & Z. R. Putnam，*A Comparison of Two Skip Entry Guidance Algorithms*，NASA JSC／Draper Laboratory，2007-08-20，https://ntrs.nasa.gov/api/citations/20070023643/downloads/20070023643.pdf | p. 8 Table 1（`Monte Carlo Dispersions`） | `"Table 1. Monte Carlo Dispersions. ... EI Velocity | Gaussian | 36,046 ft/sec | 90 ft/sec"`（欄位標題為 `3-Sigma or Min/Max`） | 2026-12-13 |
| 15 | `data/entry.yaml:monte_carlo.density_scale` | 通用大氣環境類比（KSC PRA-63 類比 Starbase；另附 LifeSat 參考） | 0.0847（60 km 處 1σ = `25.4% / 3`；0–90 km 範圍 1σ 為 `1.33%–8.47%`；LifeSat 3σ = `15%–30%`） | 1 | 【類比】 | primary | *Terrestrial Environment (Climatic) Criteria Guidelines for Use in Aerospace Vehicle Development, 2008 Revision*，NASA/TM-2008-215633，2008，https://ntrs.nasa.gov/citations/20090022159 （已轉錄於 `data/reference/tm2008_ksc_density_extremes.yaml`；輔證：Rao & Chen，NASA CR-185706，1992-11-03，https://ntrs.nasa.gov/api/citations/19960002740/downloads/19960002740.pdf ） | NASA/TM-2008-215633 Table 3-14 p. 3-15（PDF p. 240）；NASA CR-185706 pp. 13–15（PDF pp. 14–16） | TM-2008-215633 Table 3-14（KSC 60 km）：`max_percent = +19.4%`, `min_percent = -25.4%`（70 km：`+23.6% / -25.1%`）；NASA CR-185706 p. 14–15: `"Disperse rho normally by 30 % (3 sigma)"` / `"Disperse rho normally by 15 % (3 sigma)"` | 2026-12-13 |
| 16 | `data/entry.yaml:monte_carlo.aero_scale` | 通用地球再入載具類比（NASA JSC LifeSat 散布模型） | 0.05（高斯 3σ = `±5%`，對應 1σ = `0.0167`） | 1 | 【類比】 | primary | J. R. Jagannatha Rao & Y.-C. Chen，*An Analytic Model for Footprint Dispersions and its Application to Mission Design*，NASA CR-185706，NASA JSC／University of Houston，1992-11-03，https://ntrs.nasa.gov/api/citations/19960002740/downloads/19960002740.pdf | doc pp. 13–15（PDF pp. 14–16），Section 7 & Results | `"The ranges of the parameters are chosen according to their dispersion values: 30% for rho, 5% for Cd, and +/- 30 mph for w."` / `"Case 1: Disperse rho normally by 30 % (3 sigma), Cd normally by 5 % (3 sigma)"` | 2026-12-13 |

## search_log

### #1：`data/entry.yaml:vehicle.entry_mass`（【找不到】）
- **查過的來源**：
  1. SpaceX 官方載具頁（`https://www.spacex.com/vehicles/starship/`）與更新頁（`https://www.spacex.com/updates`），以及任務頁（`starship-flight-10/11/12/13/15`、`starship-sn8`）：僅提供推進劑總容量（Block 2 存檔 `1,500 t`、V3 `1,600 t`）與引擎質量（Raptor 3 海平面 `1,525 kg`），**完全未公布** Ship 乾重、頭部貯箱（header tank）容量或再入質量。
  2. FAA 官方環境評估文件：2022 PEA、2023-04-14 Written Re-Evaluation（`20230414_Starship_ReEvaluationEA.pdf`）、2025-04 Final Tiered EA（`https://www.faa.gov/media/94346`）、2026-01 LC-39A Final EIS Vol. I、2026-02-12 Final Tiered EA for Additional Launch Trajectories and Starship Boca Chica Landings（`Final_Tiered_EA_Additional_Launch_Trajectories_Starship_RTLS_mission_profiles_SpaceX_Starship-Super_Heavy_Boca_Chica.pdf`）：全文檢索 `mass`、`dry mass`、`header tank`、`entry mass`，僅給推進劑上限包絡，無 Ship 乾重或著陸殘餘推進劑質量。
  3. 網頁與 NASA NTRS 檢索（關鍵字：`"Starship" "header tank" OR "dry mass" OR "entry mass" site:spacex.com OR site:faa.gov`、`"Starship" "Users Guide" 2020 "entry" OR "angle of attack" OR "heat" OR "mass"`）：NTRS 無 Starship 載具質量規格；第三方與 Wikipedia 轉述 2021 年 Elon Musk 提及早期 V1 乾重約 100 t（並標 `better source needed`），既非一手亦不適用於 Block 2／V3。
- **結論**：`ship.dry_mass_block2` 與 `ship.dry_mass_block3` 於 `data/vehicle.yaml` 皆已確認無公開一手來源（由 C34 透過飛試推演），且著陸頭部貯箱推進劑質量亦無一手資料，故 `vehicle.entry_mass` 標為【找不到】。

### #3：`data/entry.yaml:vehicle.angle_of_attack`（【找不到】）
- **查過的來源**：
  1. SpaceX 官方網站（關鍵字：`"Starship" "angle of attack" "60 degrees" OR "70 degrees" site:spacex.com OR site:faa.gov OR site:ntrs.nasa.gov`、`"Starship" "entry" "angle of attack" "Flight 4" OR "Flight 5" OR "Flight 10" OR "Flight 11" OR "Flight 13" OR "Flight 15" site:ntrs.nasa.gov OR site:spacex.com`）：SpaceX Flight 11 頁面（`https://www.spacex.com/launches/starship-flight-11`）僅載 `"Under the same angle of attack tested on the previous flight"`，未寫出任何角度數值；`Updates` 與 Flight 12／13／15 頁面均未載攻角數值。
  2. FAA 官方文件（含 2026-02-12 RTLS Final Tiered EA 全文檢索 `angle of attack`）：0 筆符合。
  3. NASA NTRS（關鍵字：`"Starship" "SCIFLI" OR "reentry" "angle of attack" OR "entry interface" site:ntrs.nasa.gov`）：未檢出已公開之 Starship SCIFLI 再入攻角數值報告。
  4. 公開網路搜尋（關鍵字：`"SpaceX" "Starship" "60 degrees" OR "70 degrees" "angle of attack" OR "belly" reentry OR entry`）：僅見 2020-11 Reddit 轉述 Elon Musk 針對「行星際返回（interplanetary Earth return）」早期構型所稱 `"hypersonic angle of attack is ~70 degrees"`，屬非官方二手轉述且非 Block 2／V3 低軌返回規格，不可採信。
- **結論**：無 Block 2／V3 一手再入攻角數值，標為【找不到】。製作端後續可依監督裁定 16（`docs/reviews/ruling-2026-12-05-p-aoa-icon.md`）由官方直播 3D 姿態球反解量測並標 `unofficial`。

### #10：`data/entry.yaml:entry.flip_altitude`（【找不到】）
- **查過的來源**：
  1. SpaceX 官方頁（關鍵字：`"Starship" "belly flop" OR "landing flip" altitude "1 km" OR "500 m" OR "1000 m" site:spacex.com OR site:faa.gov`、`"Starship" "entry" "dynamic pressure" OR "flip" "altitude" site:spacex.com OR site:faa.gov`）：SpaceX `Updates` 頁僅描述 `"Shortly before reaching the tower, Starship will ignite its three sea-level Raptor engines and flip itself vertical while stowing its flaps"`；Flight 11／12／13／15 任務頁時間軸僅列出 `Landing flip` 計畫時刻，**完全未載高度**。
  2. FAA 2026-02-12 RTLS Final Tiered EA PDF 全文檢索 `flip`、`altitude`：僅記載空域管制與地面混和層高度（3,000 ft），無 Starship 翻轉起始高度。
  3. 公開網路搜尋（關鍵字：`"Starship" "flip" "altitude" "500 m" OR "1 km" OR "1,000 m" OR "meters" SpaceX OR Musk OR SN15 OR "Flight 15"`）：僅見 Everyday Astronaut 2021 年文章稱舊型亞軌道原型 SN15 於 `"approximately 500 meters (~1,600 feet)"` 啟動翻轉，屬非官方媒體對舊原型之估計，不適用於 Block 2／V3 軌道返回。
  4. 核對 repo 既有直播疊字資料（`data/reference/webcast/f10/f11/f13/f15_entry_overlay.json`）：四檔僅擷取 `92.5–159.0 km` 高空再入介面段，未涵蓋末段翻轉著陸畫面。
- **結論**：無 Block 2／V3 翻轉高度一手文獻來源，標為【找不到】。

### #11：`data/entry.yaml:limits.flip_miss`（【找不到】）
- **查過的來源**：
  1. SpaceX 官方頁（`Updates`、Flight 10–15 任務頁）：僅定性描述 `"reach its intended landing location"` 與 `"maneuver between the tower's mechanical arms"`，無可修正水平距離數值。
  2. FAA 2022 PEA、2025 Tiered EA、2026-02-12 RTLS Final Tiered EA（關鍵字：`"Starship" "entry" "crossrange" OR "downrange" OR "target range" OR "flip" site:faa.gov OR site:ntrs.nasa.gov`）：僅討論空域危害區（AHA）與音爆足跡，未公開著陸翻轉段之水平修正能力。
  3. 核對 `data/entry.yaml` 第 75 行註記（Review 4 R4-3）：該項屬載具動力與氣動物理能力，須由著陸燃燒推力、質量、推進劑與氣動模型推導，目前因 Ship 乾重與著陸推進劑量未定（#1）而無法推導。
- **結論**：無公開一手來源且暫無可引用之推導輸入，標為【找不到】。

## 推導與類比說明

### 【推導】項目
1. **#2 `data/entry.yaml:vehicle.reference_area`（`468.0 m²`）**：
   - 公式：$S_{\text{ref}} = L \times D$（圓柱機身大攻角平腹再入之投影包絡參考面積慣例）。
   - 輸入來源：
     - 船體高度 $L = 52\ \text{m}$：SpaceX Starship 官方頁（現行 V3：`"HEIGHT 52 m / 171 ft"`；2025-05-30 Wayback 存檔 Block 2：`"HEIGHT 52 m"`，`primary`）。
     - 船體直徑 $D = 9.0\ \text{m}$：SpaceX Starship 官方頁（`"DIAMETER 9 m / 29.5 ft"`）與 FAA 2025-04 Final Tiered EA Table 2 p. 10（`primary`）。
   - 計算：$S_{\text{ref}} = 52\ \text{m} \times 9.0\ \text{m} = 468.0\ \text{m}^2$。
   - 備註：此為矩形投影包絡，未扣除鼻錐收縮面積、亦未計入四片襟翼面積；氣動係數 $C_L, C_D$ 必須以同一 $S_{\text{ref}}$ 正規化。原佔位值 `468.9 m²` 係使用 Wikipedia 非正規高度 `52.1 m` 算得，應修正。

2. **#4 `data/entry.yaml:vehicle.nose_radius`（`4.5 m`）**：
   - 公式：$r_{\text{cyl}} = D / 2$。
   - 輸入來源：船體直徑 $D = 9.0\ \text{m}$（SpaceX Starship 官方頁與 FAA 2025-04 Final Tiered EA Table 2 p. 10，`primary`）。
   - 計算：$r_{\text{cyl}} = 9.0\ \text{m} / 2 = 4.5\ \text{m}$。
   - 理論依據（NASA TP-2914，Tauber 1989，NTRS 19890017745，doc pp. 7–9 / PDF pp. 9–11）：大攻角平腹再入時，迎風主駐點線位於直徑 9 m 圓柱機身迎風側，曲率半徑為 $r_{\text{cyl}} = 4.5\ \text{m}$。TP-2914 eq. (40)（軸對稱球面駐點，係數 $1.83\times 10^{-4}$）與 eq. (41)（後掠無限圓柱駐點線，係數 $1.29\times 10^{-4}\cos\Lambda$）之比為 $2^{-0.5} \approx 0.707$；將 $4.5\ \text{m}$ 直接代入 `core/src/gnc/entry.rs` 現有之球形 Sutton–Graves 公式係保守上限。

3. **#5 `data/entry.yaml:vehicle.wall_enthalpy`（`1,806,866 J/kg` 相對 0 K；`1,508,256 J/kg` 相對 298.15 K）**：
   - 公式：NASA Glenn 9 係數標準態莫耳焓多項式（NASA/TP-2002-211556，p. 2 eq. (2)）：
     $$\frac{H^\circ(T)}{RT} = -a_1 T^{-2} + a_2 \frac{\ln T}{T} + a_3 + \frac{a_4 T}{2} + \frac{a_5 T^2}{3} + \frac{a_6 T^3}{4} + \frac{a_7 T^4}{5} + \frac{b_1}{T}$$
     相對 0 K 之比顯焓：$h(T) - h(0) = \frac{H^\circ(T) - \Delta_f H^\circ(298.15) + [H^\circ(298.15) - H^\circ(0)]}{M_{\text{air}}}$；相對 298.15 K 之比顯焓：$h(T) - h(298.15) = \frac{H^\circ(T) - \Delta_f H^\circ(298.15)}{M_{\text{air}}}$。
   - 輸入來源：
     - 壁溫 $T_w = 1640\ \text{K}$：`data/entry.yaml:limits.tile_temperature_limit`（NASA Ames TPSX RCG Coating，`status: analog`，1σ = 82.2 K）。
     - 標準乾燥空氣（`Air`，莫耳分率 N₂ 78.084%、O₂ 20.9476%、Ar 0.9365%、CO₂ 0.0319）`1000–6000 K` 係數（NASA/TP-2002-211556，Appendix D PDF p. 284 與 Appendix A PDF p. 15，`primary`）：
       - $R = 8.314510\ \text{J/(mol}\cdot\text{K)}$，$M_{\text{air}} = 28.9651159\times 10^{-3}\ \text{kg/mol}$
       - $H^\circ(298.15) - H^\circ(0) = 8649.264\ \text{J/mol}$，$\Delta_f H^\circ(298.15) = -125.530\ \text{J/mol}$
       - $a_1 = 2.415214430\times 10^5$，$a_2 = -1.257874600\times 10^3$，$a_3 = 5.144558670$，$a_4 = -2.138541790\times 10^{-4}$，$a_5 = 7.065227840\times 10^{-8}$，$a_6 = -1.071483490\times 10^{-11}$，$a_7 = 6.577800150\times 10^{-16}$，$b_1 = 6.462263190\times 10^3$。
   - 計算：$H^\circ(1640\ \text{K}) = 43561.28\ \text{J/mol}$，故：
     - 相對 0 K 顯焓：$h_w = (43561.28 + 125.530 + 8649.264) / 0.0289651159 = \mathbf{1,806,866\ \text{J/kg}}$（`1.807 MJ/kg`）。
     - 相對 298.15 K 顯焓：$h_w = (43561.28 + 125.530) / 0.0289651159 = \mathbf{1,508,256\ \text{J/kg}}$（`1.508 MJ/kg`）。
   - 備註：因輸入壁溫 $1640\ \text{K}$ 來自 Shuttle RCG 瓦類比，本推導值具類比相依性；另 `core/src/gnc/entry.rs` 第 78 行以 $h_0 \approx \frac{1}{2}V^2$（未加自由流顯焓 $h_\infty$），採相對 298.15 K（`1.508 MJ/kg`）或相對 0 K（`1.807 MJ/kg`）之差異約 `0.3 MJ/kg`，對 $h_0 \approx 27\ \text{MJ/kg}$ 影響約 1%，但應於程式註明基準溫度。

4. **#8 `data/entry.yaml:entry.interface_fpa`（`-0.707 deg`，V3 Flight 15）**：
   - 公式：$\gamma = \arcsin(\dot{h} / V)$。
   - 輸入來源：`data/entry.yaml:interface_states.flight15.altitude_rate = -91.9 m/s`（1σ = 0.25 m/s）與 `speed = 7453.5 m/s`（1σ = 0.01 m/s），均來自 SpaceX Flight 15 官方直播重播 `F15_WEBCAST`（`primary`）。
   - 計算：$\gamma = \arcsin(-91.9 / 7453.5) = -0.7065^\circ \approx \mathbf{-0.707^\circ}$（1σ = `0.0019 deg`，地球固定座標系相對當地水平面）。（Block 2 次軌道 Flight 10／11 同式得 `-0.78°`／`-0.775°`，V3 次軌道 Flight 13 得 `-0.903°`。）

### 【類比】項目
1. **#6 `data/entry.yaml:entry.interface_altitude`（`121,920 m`）**：
   - 參考系統：Space Shuttle 軌道器再入介面（Joosten 1985，NTRS 19850008593，p. 114；同為 NASA Orion 與 RLV 研究共通標準，見 Lu & Rao 2004 p. 7、Rea & Putnam 2007 Table 1）。
   - 相似性理由：同屬低軌返回之升力再入載具，400,000 ft（121.92 km 精確值）為航太界定義氣動力開始顯著之標準再入介面高度，且 repo 同檔 `interface_states.interface_altitude` 已採用此值。

2. **#9 `data/entry.yaml:entry.target_range`（`6,519,000–8,715,000 m`）**：
   - 參考系統：NASA MSFC MAVERIC II 中等升阻比可重複使用升力再入載具（自 ISS 軌道、121.92 km EI 返回 KSC，Lu & Rao 2004，AIAA 2004-0702，NTRS 20040035911，Table 1 p. 9）。
   - 相似性理由：同為低地球軌道返回、於 121.92 km EI 進場之升力再入載具；其下程 `6,519–8,715 km` 與 FAA 2026-02-12 RTLS Final Tiered EA（p. 8）所載 Starship RTLS 空域危害區走廊約 `3,700 nmi`（`6,852 km`）同屬一個量級。差異：Starship 升阻比與傾角可能不同，僅作暫行量級類比。

3. **#12 `data/entry.yaml:limits.dynamic_pressure`（`14,364 Pa` = `300 psf`）**：
   - 參考系統：NASA MSFC MAVERIC II 可重複使用升力再入載具（沿襲 Space Shuttle 軌道器再入動壓約束 `300 psf = 14,364 N/m²`，Lu & Rao 2004，NTRS 20040035911，p. 7 eq. (36)）。
   - 相似性理由：同為低軌返回、具可重複使用隔熱系統與主動氣動舵面之升力再入飛行器。差異：Starship 採不鏽鋼機身與四片大型襟翼，結構動壓上限可能與鋁合金 Shuttle／RLV 不同，但 SpaceX 未公開上限，故以此作為保守之同級航太標準約束類比。

4. **#13 `data/entry.yaml:monte_carlo.sigma_fpa`（`0.0333 deg` 1σ，源自 3σ = `0.1 deg`）與 #14 `monte_carlo.sigma_speed`（`9.144 m/s` 1σ，源自 3σ = `90 ft/s`）**：
   - 參考系統：NASA Orion（CEV）ANTARES 6-DOF 再入導引蒙地卡羅散布設定（Rea & Putnam 2007，NASA JSC／Draper，NTRS 20070023643，p. 8 Table 1）。
   - 相似性理由：同為於 400,000 ft（121.92 km）EI 處啟動閉迴路再入導引之現代軌道載具蒙地卡羅散布基準。差異：Orion Table 1 係針對月球返回（36,046 ft/s），低軌離軌燃燒後之 EI 速度與航跡角散布可能略小，故屬偏保守類比；另須特別注意原表數值為 **3σ**，換算 1σ 須除以 3。

5. **#15 `data/entry.yaml:monte_carlo.density_scale`（`0.0847` 1σ，60 km 處）**：
   - 參考系統：NASA/TM-2008-215633 Table 3-14（p. 3-15，PDF p. 240）Cape Canaveral / KSC（28.5°N）PRA-63 大氣密度極值（近似 ±3σ），以 KSC 類比 Starbase（26.0°N，同屬副熱帶墨西哥灣／大西洋沿岸低緯度發射場）。另以 NASA CR-185706（LifeSat 地球再入，3σ = 15%–30%，即 1σ = 5%–10%）交叉佐證。
   - 相似性理由：大氣密度氣候變異度屬地球環境性質，受緯度與高度支配而非載具構型；repo 同檔 `dispersions` 已於 C76 採用同一表。

6. **#16 `data/entry.yaml:monte_carlo.aero_scale`（`0.05` 3σ，對應 1σ = `0.0167`）**：
   - 參考系統：NASA JSC LifeSat 地球再入軌跡散布模型（Rao & Chen，NASA CR-185706，1992，NTRS 19960002740，pp. 13–15），對阻力係數 $C_D$ 施加 3σ = `5%` 高斯散布。
   - 相似性理由：同為地球大氣再入載具之高超音速氣動係數不確定度建模。差異：該文僅列 $C_D$ 之 3σ = `5%` 高斯分布，未分別給出 $C_L$ 散布，且為高斯 3σ 而非現行 `entry.yaml` 註記之均勻 ±5%。

## 給製作端的建議
1. **既有佔位值與實測／文獻值之顯著落差**：
   - `vehicle.reference_area`：現行 `entry.yaml` 註記稱 `"52.1 m × 9 m, both sourced in vehicle.yaml"` **與事實不符**——`data/vehicle.yaml` 中 `ship.height_block2 = 52.1 m` 實為 `status: unofficial`（Wikipedia `S2`），而 SpaceX 官網（V3 現行頁與 2025-05-30 Block 2 存檔）皆載 `52 m`，故推導值應為 `468.0 m²`（而非 `468.9 m²`）。
   - `vehicle.wall_enthalpy`：依 NASA/TP-2002-211556 與 RCG 瓦上限 `1640 K` 算得為 `1.807 MJ/kg`（相對 0 K）或 `1.508 MJ/kg`（相對 298.15 K），明顯高於原佔位值 `1.0 MJ/kg`；整合時須註明輸入 `1640 K` 屬 `analog`，並於 `core/src/gnc/entry.rs` 第 78 行明確對齊 $h_0$ 與 $h_w$ 之參考溫度基準。
   - `vehicle.nose_radius`：`4.5 m`（$D/2$）代入球形 Sutton–Graves 屬保守上限；依 NASA TP-2914 eq. (41)，圓柱迎風駐點線具 $2^{-0.5} \approx 0.707$ 與 $\cos\Lambda$ 因子，建議於 C108 加熱模型整合時一併處理。
   - `entry.interface_altitude / speed / fpa`：`entry.yaml` 同檔 `interface_states` 已有 `121920 m`（`analog`）與四趟航次之官方直播實測值（V3 軌道返回 Flight 15：`7453.5 m/s`、`-0.707°`），可直接取代 `120000 m`、`7300 m/s`、`-1.5°` 三個佔位值（原 `-1.5°` 比實際飛試陡約一倍）。
   - `entry.target_range`：原佔位值 `2,200 km` 遠小於低軌升力再入實際下程（Lu & Rao 2004：`6,519–8,715 km`；FAA 2026 RTLS EA AHA 走廊約 `3,700 nmi ≈ 6,852 km`）。
   - `limits.dynamic_pressure`：原佔位值 `30,000 Pa`（約 627 psf）高於 NASA 升力再入載具約束 `14,364 Pa`（300 psf）一倍以上。
   - `monte_carlo.sigma_fpa / sigma_speed / aero_scale`：Orion（Rea & Putnam 2007）之 `0.1°` 與 `90 ft/s`、LifeSat（NASA CR-185706）之 `5%` 均為 **3σ**，整合時切勿誤作 1σ（`sigma_fpa` 1σ 應為 `0.0333°`、`sigma_speed` 1σ 應為 `9.144 m/s`、`aero_scale` 1σ 應為 `0.0167`）。
   - `monte_carlo.density_scale`：`entry.yaml` 既有 `dispersions` 區段已採用 `NASA/TM-2008-215633` Table 3-14 之高度相依模型（0–90 km），建議 C100 直接以高度相依散布取代單一常數 `density_scale`，並保留「90 km 以上無資料（unverified）」之既有註記待 C98 補齊。
2. **剩餘 4 筆【找不到】之補齊路徑**：
   - `vehicle.entry_mass`：待 C34 完成 Ship 乾重校準並補齊著陸推進劑量後推導。
   - `vehicle.angle_of_attack`：依監督裁定 16，由製作端對 Flight 10／11／13／15 直播 3D 姿態球執行透視反解量測（標 `unofficial`）。
   - `entry.flip_altitude`：目前 `data/reference/webcast/f*_entry_overlay.json` 僅擷取高空段（92.5–159 km）；若製作端將 `tools/webcast_overlay.py` 延伸至 Flight 11／13／15 直播末段著陸畫面，即可直接由官方直播讀出翻轉高度（一手來源）。
   - `limits.flip_miss`：依 Review 4 R4-3，待著陸燃燒動力與氣動模型就緒後由模擬能力推導。
3. **16 筆 vs 17 筆之帳目說明**：
   - `data/entry.yaml` 現行僅存 16 筆 `status: unverified`（原第 17 筆 `limits.heat_flux` 已於 C95 移除並改用 `limits.heat_flux_tps`），建議製作端於 C100 整合時同步更新註記以免混淆。

## 審查回覆
（初次交付，尚無退回紀錄。）
