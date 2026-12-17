# G-15：C108 激波層輻射加熱獨立來源與係數表轉錄

派工日期：2026-12-12　完成日期：2026-12-13

## 摘要
共 22 筆：找到一手 17 筆，非正規 0 筆，類比 4 筆（NASA TM-103954 二手順位轉錄 Tauber & Sutton 1991，來源等級 `secondary`），推導 0 筆，找不到 1 筆（Tauber & Sutton 1991 JSR 28(1) 原文 PDF 受 AIAA 付費牆保護）。

## 結果

| # | 參數（repo 內路徑） | 構型 | 數值 | 單位 | 標註 | 來源等級 | 引用（標題、單位、日期、網址） | 頁碼／時間戳 | 原文摘錄 | 存取日期 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | `C108` Tauber & Sutton (1991) JSR 28(1) 原文 PDF（地球大氣輻射關聯式、係數表與適用範圍） | Earth / Mars 鈍體駐點 | 【找不到】 | — | 【找不到】 | — | Tauber, M. E. & Sutton, K., *Stagnation-Point Radiative Heating Relations for Earth and Mars Entries*, *Journal of Spacecraft and Rockets*, Vol. 28, No. 1, Jan.–Feb. 1991, pp. 40–42, DOI: `10.2514/3.26206`, https://arc.aiaa.org/doi/10.2514/3.26206 ；NTRS 索引頁 https://ntrs.nasa.gov/citations/19910048758 | pp. 40–42（無法取得公開全文 PDF） | NTRS 19910048758 僅公開摘要：`"Stagnation-point radiative heating rate expressions are presented for use in air and an approximate Martian atmosphere consisting of 97 percent CO2 and 3 percent N2. Thermochemical equilibrium is assumed throughout."`（全文 PDF 付費牆，詳見 `search_log`） | 2026-12-13 |
| 2 | `C108` Tauber–Sutton 駐點輻射熱流關聯式主方程（二手順位轉錄） | Earth 鈍體駐點（平衡、冷壁） | `q_r = C_3 (r_n)^a ρ^b f(V)` | `q_r`: W/cm²；`r_n`: m；`ρ`: kg/m³；`V`: m/s | 【類比】 | secondary | Lyne, J. E., *Physiologically Constrained Aerocapture for Manned Mars Missions*, NASA TM-103954, NASA Ames Research Center, Aug. 1992, https://ntrs.nasa.gov/api/citations/19930003532/downloads/19930003532.pdf （引自 Ref. 55: Tauber & Sutton, JSR 28(1), 1991, pp. 40–42） | p. 23 (Eq. 9), p. xii (Nomenclature), p. 68 (Ref. 55) | `"Because of the complex nature of complete radiative heating calculations, Tauber and Sutton (Ref. 55) developed a simple correlation expression which is applicable under certain circumstances for entries at Earth and Mars. This equation gives stagnation-point radiative heating as: 9) q_r = C_3 (r_n)^a ρ^b f(V)"`；p. xii: `"q_r  stagnation-point radiative heat transfer rate, W/cm^2"` | 2026-12-13 |
| 3 | `C108` Tauber–Sutton 地球大氣係數 `C_3`、`a`、`b`（二手順位轉錄） | Earth 鈍體駐點 | `C_3 = 4.736 × 10^4`；`a = 1.072 × 10^6 V^-1.88 ρ^-0.325`（若 `1 < r_n < 2`，`a < 0.6`；若 `2 < r_n < 3`，`a < 0.5`）；`b = 1.22` | 無因次係數與指數（輸入 `V` 為 m/s、`ρ` 為 kg/m³、`r_n` 為 m） | 【類比】 | secondary | Lyne, J. E., *Physiologically Constrained Aerocapture for Manned Mars Missions*, NASA TM-103954, NASA Ames Research Center, Aug. 1992, https://ntrs.nasa.gov/api/citations/19930003532/downloads/19930003532.pdf | p. 77, Table 3（PDF p. 93） | `"TABLE 3 CONSTANTS FOR RADIATIVE HEATING EQUATION — EARTH: C_3 = 4.736 X 10^4, a = 1.072 X 10^6 V^-1.88 ρ^-0.325, if 1 < r_n < 2, a < 0.6, if 2 < r_n < 3, a < 0.5, b = 1.22"` | 2026-12-13 |
| 4 | `C108` Tauber–Sutton 地球速度函數表 `f_E(V)`（二手順位轉錄，共 19 點） | Earth 鈍體駐點 | `V = 9000–16000 m/s`：`f_E(9000)=1.5` 至 `f_E(16000)=2040`（完整 19 點見附錄 A） | `V`: m/sec；`f_E(V)`: 無因次 | 【類比】 | secondary | Lyne, J. E., *Physiologically Constrained Aerocapture for Manned Mars Missions*, NASA TM-103954, NASA Ames Research Center, Aug. 1992, https://ntrs.nasa.gov/api/citations/19930003532/downloads/19930003532.pdf | p. 78, Table 4（PDF p. 94） | `"TABLE 4 RADIATIVE HEATING VELOCITY FUNCTIONS FOR EARTH AND MARS"`（逐格轉錄見附錄 A：`9000: 1.5`, `9250: 4.3`, ..., `16000: 2040`） | 2026-12-13 |
| 5 | `C108` Tauber–Sutton 地球大氣適用範圍與偏差帶（二手順位轉錄） | Earth 鈍體駐點 | 速度 `10` 至 `16 km/s`；高度 `54` 至 `72 km`；鼻半徑 `0.3` 至 `3.0 m`；相對其他計算法偏差 `-12%` 至 `+30%` | km/s；km；m；% | 【類比】 | secondary | Lyne, J. E., *Physiologically Constrained Aerocapture for Manned Mars Missions*, NASA TM-103954, NASA Ames Research Center, Aug. 1992, https://ntrs.nasa.gov/api/citations/19930003532/downloads/19930003532.pdf | p. 24（PDF p. 40） | `"At Earth, this expression is valid for velocities from 10 to 16 km/s, at altitudes from 54 to 72 km, and for vehicles with nose radii between 0.3 and 3.0 m."`；`"The discrepancies reportedly ranged from -12 to +30 percent."` | 2026-12-13 |
| 6 | `C108` Sutton & Hartung (1990) 平衡輻射加熱表方法與輸入矩陣範圍 | Earth 半球駐點（非黏性、平衡輻射耦合 RIFSP） | 高度 `30–84 km`（10 層，以 `ρ_∞` 插值）；速度 `8.0–18.0 km/s`；鼻半徑 `R_n = 0.05, 0.10, 0.23, 0.50, 1.00, 2.30, 5.00, 10.00 m`；輸出 `Q_r` (MW/m²) 與激波脫體距離 `δ` (cm) | km；kg/m³；km/s；m；MW/m²；cm | 一手 | primary | Sutton, K. & Hartung, L. C., *Equilibrium Radiative Heating Tables for Earth Entry*, NASA TM-102652, NASA Langley Research Center, May 1990, https://ntrs.nasa.gov/api/citations/19900014359/downloads/19900014359.pdf | pp. 1–3, Fig. 1 (p. 15)（PDF pp. 2–4, 16） | `"The method used is the Radiating, Inviscid Flow, Stagnation Point (RIFSP) code."`（p. 1）；`"The equilibrium radiative heating results obtained for the Earth entry matrix are given in Tables 1-10 for altitudes ranging from 30 to 84 km. For interpolation, the freestream density ρ_∞ (kg/m^3), not the altitude, should be used as the independent variable."`（p. 2）；`"Note that this is strictly an equilibrium method. Nonequilibrium effects, which may be important particularly for the higher altitude cases, have been completely ignored."`（p. 3） | 2026-12-13 |
| 7 | `C108` Sutton & Hartung (1990) Table 1（30 km 高度） | Earth 半球駐點 | `ρ_∞ = 1.8410E-2 kg/m³`，`V = 8.0–12.0 km/s`（7 速 × 8 鼻半徑 = 56 列，完整見附錄 B.1） | `Q_r`: MW/m²；`δ`: cm | 一手 | primary | Sutton, K. & Hartung, L. C., *Equilibrium Radiative Heating Tables for Earth Entry*, NASA TM-102652, NASA Langley Research Center, May 1990, https://ntrs.nasa.gov/api/citations/19900014359/downloads/19900014359.pdf | p. 5, Table 1（PDF p. 6） | `"Table 1. Radiative Heating Prediction at 30 km Altitude. (ρ_∞ = 1.8410E-2 kg/m^3)"`（以 350 DPI 影像逐格核對轉錄，見附錄 B.1） | 2026-12-13 |
| 8 | `C108` Sutton & Hartung (1990) Table 2（36 km 高度） | Earth 半球駐點 | `ρ_∞ = 7.2579E-3 kg/m³`，`V = 8.0–14.0 km/s`（8 速 × 8 鼻半徑 = 64 列，完整見附錄 B.2） | `Q_r`: MW/m²；`δ`: cm | 一手 | primary | Sutton, K. & Hartung, L. C., *Equilibrium Radiative Heating Tables for Earth Entry*, NASA TM-102652, NASA Langley Research Center, May 1990, https://ntrs.nasa.gov/api/citations/19900014359/downloads/19900014359.pdf | p. 6, Table 2（PDF p. 7） | `"Table 2. Radiative Heating Prediction at 36 km Altitude. (ρ_∞ = 7.2579E-3 kg/m^3)"`（以 350 DPI 影像逐格核對轉錄，見附錄 B.2） | 2026-12-13 |
| 9 | `C108` Sutton & Hartung (1990) Table 3（42 km 高度） | Earth 半球駐點 | `ρ_∞ = 2.9948E-3 kg/m³`，`V = 8.0–14.0 km/s`（8 速 × 8 鼻半徑 = 64 列，完整見附錄 B.3） | `Q_r`: MW/m²；`δ`: cm | 一手 | primary | Sutton, K. & Hartung, L. C., *Equilibrium Radiative Heating Tables for Earth Entry*, NASA TM-102652, NASA Langley Research Center, May 1990, https://ntrs.nasa.gov/api/citations/19900014359/downloads/19900014359.pdf | p. 7, Table 3（PDF p. 8） | `"Table 3. Radiative Heating Prediction at 42 km Altitude. (ρ_∞ = 2.9948E-3 kg/m^3)"`（以 350 DPI 影像逐格核對轉錄，見附錄 B.3） | 2026-12-13 |
| 10 | `C108` Sutton & Hartung (1990) Table 4（48 km 高度） | Earth 半球駐點 | `ρ_∞ = 1.3167E-3 kg/m³`，`V = 9.0–16.0 km/s`（7 速 × 8 鼻半徑 = 56 列，完整見附錄 B.4） | `Q_r`: MW/m²；`δ`: cm | 一手 | primary | Sutton, K. & Hartung, L. C., *Equilibrium Radiative Heating Tables for Earth Entry*, NASA TM-102652, NASA Langley Research Center, May 1990, https://ntrs.nasa.gov/api/citations/19900014359/downloads/19900014359.pdf | p. 8, Table 4（PDF p. 9） | `"Table 4. Radiative Heating Prediction at 48 km Altitude. (ρ_∞ = 1.3167E-3 kg/m^3)"`（以 350 DPI 影像逐格核對轉錄，見附錄 B.4） | 2026-12-13 |
| 11 | `C108` Sutton & Hartung (1990) Table 5（54 km 高度） | Earth 半球駐點 | `ρ_∞ = 6.3137E-4 kg/m³`，`V = 9.0–18.0 km/s`（8 速 × 8 鼻半徑 = 64 列，完整見附錄 B.5） | `Q_r`: MW/m²；`δ`: cm | 一手 | primary | Sutton, K. & Hartung, L. C., *Equilibrium Radiative Heating Tables for Earth Entry*, NASA TM-102652, NASA Langley Research Center, May 1990, https://ntrs.nasa.gov/api/citations/19900014359/downloads/19900014359.pdf | p. 9, Table 5（PDF p. 10） | `"Table 5. Radiative Heating Prediction at 54 km Altitude. (ρ_∞ = 6.3137E-4 kg/m^3)"`（以 350 DPI 影像逐格核對轉錄，見附錄 B.5） | 2026-12-13 |
| 12 | `C108` Sutton & Hartung (1990) Table 6（60 km 高度） | Earth 半球駐點 | `ρ_∞ = 3.0592E-4 kg/m³`，`V = 9.0–18.0 km/s`（8 速 × 8 鼻半徑 = 64 列，完整見附錄 B.6） | `Q_r`: MW/m²；`δ`: cm | 一手 | primary | Sutton, K. & Hartung, L. C., *Equilibrium Radiative Heating Tables for Earth Entry*, NASA TM-102652, NASA Langley Research Center, May 1990, https://ntrs.nasa.gov/api/citations/19900014359/downloads/19900014359.pdf | p. 10, Table 6（PDF p. 11） | `"Table 6. Radiative Heating Prediction at 60 km Altitude. (ρ_∞ = 3.0592E-4 kg/m^3)"`（以 350 DPI 影像逐格核對轉錄，見附錄 B.6） | 2026-12-13 |
| 13 | `C108` Sutton & Hartung (1990) Table 7（66 km 高度） | Earth 半球駐點 | `ρ_∞ = 1.4713E-4 kg/m³`，`V = 9.0–18.0 km/s`（8 速 × 8 鼻半徑 = 64 列，完整見附錄 B.7） | `Q_r`: MW/m²；`δ`: cm | 一手 | primary | Sutton, K. & Hartung, L. C., *Equilibrium Radiative Heating Tables for Earth Entry*, NASA TM-102652, NASA Langley Research Center, May 1990, https://ntrs.nasa.gov/api/citations/19900014359/downloads/19900014359.pdf | p. 11, Table 7（PDF p. 12） | `"Table 7. Radiative Heating Prediction at 66 km Altitude. (ρ_∞ = 1.4713E-4 kg/m^3)"`（以 350 DPI 影像逐格核對轉錄，見附錄 B.7） | 2026-12-13 |
| 14 | `C108` Sutton & Hartung (1990) Table 8（72 km 高度） | Earth 半球駐點 | `ρ_∞ = 6.6593E-5 kg/m³`，`V = 9.0–18.0 km/s`（8 速 × 8 鼻半徑 = 64 列，完整見附錄 B.8） | `Q_r`: MW/m²；`δ`: cm | 一手 | primary | Sutton, K. & Hartung, L. C., *Equilibrium Radiative Heating Tables for Earth Entry*, NASA TM-102652, NASA Langley Research Center, May 1990, https://ntrs.nasa.gov/api/citations/19900014359/downloads/19900014359.pdf | p. 12, Table 8（PDF p. 13） | `"Table 8. Radiative Heating Prediction at 72 km Altitude. (ρ_∞ = 6.6593E-5 kg/m^3)"`（以 350 DPI 影像逐格核對轉錄，見附錄 B.8） | 2026-12-13 |
| 15 | `C108` Sutton & Hartung (1990) Table 9（78 km 高度） | Earth 半球駐點 | `ρ_∞ = 2.5239E-5 kg/m³`，`V = 9.0–18.0 km/s`（8 速 × 8 鼻半徑 = 64 列，完整見附錄 B.9） | `Q_r`: MW/m²；`δ`: cm | 一手 | primary | Sutton, K. & Hartung, L. C., *Equilibrium Radiative Heating Tables for Earth Entry*, NASA TM-102652, NASA Langley Research Center, May 1990, https://ntrs.nasa.gov/api/citations/19900014359/downloads/19900014359.pdf | p. 13, Table 9（PDF p. 14） | `"Table 9. Radiative Heating Prediction at 78 km Altitude. (ρ_∞ = 2.5239E-5 kg/m^3)"`（以 350 DPI 影像逐格核對轉錄，見附錄 B.9） | 2026-12-13 |
| 16 | `C108` Sutton & Hartung (1990) Table 10（84 km 高度） | Earth 半球駐點 | `ρ_∞ = 9.6940E-6 kg/m³`，`V = 9.0–18.0 km/s`（8 速 × 8 鼻半徑 = 64 列；16 與 18 km/s 採 5 物種化學 N, O, N+, O+, e-，完整見附錄 B.10） | `Q_r`: MW/m²；`δ`: cm | 一手 | primary | Sutton, K. & Hartung, L. C., *Equilibrium Radiative Heating Tables for Earth Entry*, NASA TM-102652, NASA Langley Research Center, May 1990, https://ntrs.nasa.gov/api/citations/19900014359/downloads/19900014359.pdf | p. 3, p. 14, Table 10（PDF p. 4, 15） | `"Table 10. Radiative Heating Prediction at 84 km Altitude. (ρ_∞ = 9.6940E-6 kg/m^3)"`；p. 3: `"In addition, the high velocity cases (16 and 18 km/s) at the highest altitude (84 km) were run with only five species in the chemistry: N, O, N+, O+, and e-."` | 2026-12-13 |
| 17 | `C108` Apollo 4 飛試駐點區輻射計規格（CA3363K） | Apollo 4 CM（等效球半徑 `10 ft`，攻角 `24.4°`） | 石英窗＋熱電堆感測器；視角 `9°`；最大孔徑 `1.00 in`；系統總雜訊 `3 W/cm²-sr`；地面校正精度 `±11%`；波段為可見光與紅外線（`λ > 0.2 μm`，約佔顯著輻射加熱之半） | deg；in；W/cm²-sr；% | 一手 | primary | Ried, R. C. Jr., Rochelle, W. C. & Milhoan, J. D., *Radiative Heating to the Apollo Command Module: Engineering Prediction and Flight Measurement*, NASA TM X-58091 (MSC-06834), NASA Manned Spacecraft Center, Apr. 1972, https://ntrs.nasa.gov/api/citations/19720017314/downloads/19720017314.pdf | pp. 4, 8–9, Fig. 19 (p. 35)（PDF pp. 14, 18–19, 45） | `"The radiometers mounted in the heat shield consisted of a viewing port with a thermopile mounted behind a quartz window. ... Because of the quartz window, the radiometers measured only the visible and infrared radiation, which amounts to roughly half of the significant radiation heating."`（p. 8）；`"The overall noise level of 3 W/cm^2-sr for the entire measurement and recording system is consistent with the Apollo 6 instrument response. ... the data shown in figure 22 are within 11 percent of the actual intensity."`（p. 9） | 2026-12-13 |
| 18 | `C108` Apollo 4 飛試峰值輻射加熱軌跡條件與量測結果 | Apollo 4 CM（彈道係數 `78 lb/ft²`，測點 `S/R = 0.732`） | 峰值輻射區約 `t = 30 030–30 034 s`：`H = 199 638–193 029 ft`，`V = 33 848–33 304 ft/sec`，`P_st ≈ 0.5 atm`（`4.60–5.76 psia`），`T_st ≈ 10 500° K`；Fig. 21 預測總輻射峰值約 `190 Btu/ft²-sec`（圖讀值），Fig. 22 實測可見＋紅外輻射強度帶峰值約 `24–26.5 W/cm²-sr`（圖讀值，對照預測約 `30.2 W/cm²-sr`；軌跡詳表見附錄 C.1） | s；ft；ft/sec；psia；W/cm²-sr；Btu/ft²-sec | 一手 | primary | Ried, R. C. Jr., Rochelle, W. C. & Milhoan, J. D., *Radiative Heating to the Apollo Command Module: Engineering Prediction and Flight Measurement*, NASA TM X-58091 (MSC-06834), NASA Manned Spacecraft Center, Apr. 1972, https://ntrs.nasa.gov/api/citations/19720017314/downloads/19720017314.pdf | p. 9, Table I (p. 13), Fig. 21–22 (pp. 36–37)（PDF pp. 19, 23, 46–47） | `"The small discrepancy at peak radiative heating (where the stagnation pressure was approximately 0.5 atmosphere and the stagnation temperature approximately 10 500° K) may either be caused by the inaccuracy of the nonadiabatic treatment or, more probably, by the self-absorption of the radiation by air or ablation products in the radiometer cavity."`（p. 9） | 2026-12-13 |
| 19 | `C108` Project FIRE II 飛試載具幾何、總輻射計規格與換算式 | Project FIRE II（84 kg Apollo 形載具，三層鈹熱量計） | 鼻半徑 `r_n = 0.935 m`（第 1 層）、`0.805 m`（第 2 層）、`0.702 m`（第 3 層）；熔融石英窗波段 `0.2–4.0 μm`；視場角 `10°`；動態範圍 `0.1–100 W/cm²-sr`；輻射熱流換算 `q̇_r = 2π k I_r`（`k = 0.84`）；前體輻射計精度 `20–35%` | m；μm；deg；W/cm²-sr；% | 一手 | primary | Cauchon, D. L., *Radiative Heating Results from the Fire II Flight Experiment at a Reentry Velocity of 11.4 Kilometers Per Second*, NASA TM X-1402, NASA Langley Research Center, July 1967, https://ntrs.nasa.gov/api/citations/19720063676/downloads/19720063676_Redacted.pdf | pp. 6–7, 10, Fig. 1 (p. 52)（PDF pp. 9–10, 13, 55） | `"the wavelength range covered by each of these instruments was from 0.2 μ to 4.0 μ."`（p. 6）；`"The three total radiometers used in the experiment exhibited a dynamic response of approximately 3 decades of intensity (0.1 to 100 W/cm^2-sr) without instrument saturation. The field of view of these instruments was about 10° (total included angle)."`（p. 7）；`"The accuracy of the data from the three forebody radiometers is estimated to be between 20 and 35 percent."`、`"q̇_r = 2πkI_r where k, a geometric factor to account for the curved shape of the shock front, was chosen, as in reference 1, to be 0.84"`（p. 10） | 2026-12-13 |
| 20 | `C108` Project FIRE II 第二資料段（峰值加熱平衡區）駐點輻射熱流實測值 | Project FIRE II（第 2 層鈹熱量計，`r_n = 0.805 m`） | `t = 1642.47–1642.90 s`；`h = 54.34–53.23 km`（`178 200–174 700 ft`）；`V = 10.61–10.50 km/s`（`34 815–34 460 fps`）；`ρ_∞/ρ_std = 5.42×10^-4` 至 `6.18×10^-4`；實測駐點總輻射熱流（`0.2–4.0 μm`）`= 325` 至 `335 W/cm²` | s；km；km/s；W/cm² | 一手 | primary | Cauchon, D. L., *Radiative Heating Results from the Fire II Flight Experiment at a Reentry Velocity of 11.4 Kilometers Per Second*, NASA TM X-1402, NASA Langley Research Center, July 1967, https://ntrs.nasa.gov/api/citations/19720063676/downloads/19720063676_Redacted.pdf | p. 21, Table I (pp. 48–50), Fig. 5 (p. 57)（PDF pp. 24, 51–53, 60） | `"The Fire II stagnation radiative heating rates deduced from the total radiometer at that position are shown in figure 6. The levels range from about 325 W/cm^2 to 335 W/cm^2 over this experimental period."`（p. 21） | 2026-12-13 |
| 21 | `C108` Project FIRE II 第三資料段（減速平衡區）駐點輻射熱流實測值 | Project FIRE II（第 3 層鈹熱量計，`r_n = 0.702 m`） | `t = 1648.16–1648.50 s`；`h = 41.80–41.19 km`（`137 100–135 100 ft`）；`V = 8.20–7.96 km/s`（`26 910–26 185 fps`）；`ρ_∞/ρ_std = 2.54×10^-3` 至 `2.78×10^-3`；實測駐點總輻射熱流（`0.2–4.0 μm`）`= 31` 至 `22 W/cm²` | s；km；km/s；W/cm² | 一手 | primary | Cauchon, D. L., *Radiative Heating Results from the Fire II Flight Experiment at a Reentry Velocity of 11.4 Kilometers Per Second*, NASA TM X-1402, NASA Langley Research Center, July 1967, https://ntrs.nasa.gov/api/citations/19720063676/downloads/19720063676_Redacted.pdf | pp. 25, 27, Table I (pp. 48–50), Fig. 5 (p. 57)（PDF pp. 28, 30, 51–53, 60） | `"The Fire II total radiative heating rates are indicated in figure 5 to range from about 31 W/cm^2 to 22 W/cm^2 over this experimental period."`（p. 27） | 2026-12-13 |
| 22 | `C108` Project FIRE II 第一資料段（早期非平衡至平衡過渡區）飛試條件 | Project FIRE II（第 1 層鈹熱量計，`r_n = 0.935 m`） | `t = 1631.30–1636.47 s`；`h = 83.75–69.80 km`（`274 800–229 000 ft`）；`V = 11.37–11.30 km/s`（`37 312–37 060 fps`）；`ρ_∞/ρ_std = 8.52×10^-6` 至 `8.25×10^-5`；`t < 1634 s` 為純非平衡，至 `1636 s` 平衡輻射約佔 `λ > 0.2 μm` 總駐點輻射之 `70%` | s；km；km/s；% | 一手 | primary | Cauchon, D. L., *Radiative Heating Results from the Fire II Flight Experiment at a Reentry Velocity of 11.4 Kilometers Per Second*, NASA TM X-1402, NASA Langley Research Center, July 1967, https://ntrs.nasa.gov/api/citations/19720063676/downloads/19720063676_Redacted.pdf | p. 14, Table I (pp. 48–50), Fig. 5 (p. 57)（PDF pp. 17, 51–53, 60） | `"Prior to t = 1634 seconds, the stagnation flow field and the radiation therefrom were estimated to be in a wholly nonequilibrium state. ... By 1636 seconds, the equilibrium radiation was indicated by the theory to be contributing about 70 percent of the total stagnation radiative heating at wavelengths longer than 0.2 μ."`（p. 14） | 2026-12-13 |

---

## 附錄 A：Tauber & Sutton (1991) 地球速度函數表轉錄（secondary：NASA TM-103954 Table 4, p. 78）

來源：Lyne, J. E., NASA TM-103954 (Aug. 1992), Table 4, printed p. 78 (PDF p. 94)，轉錄自 Tauber & Sutton (1991) JSR 28(1):40–42（屬 `secondary`，非一手）。以下逐格由 350 DPI PNG 影像目視核對：

| `V`, m/sec | `f_E(V)` |
| --- | --- |
| 9000 | 1.5 |
| 9250 | 4.3 |
| 9500 | 9.7 |
| 9750 | 19.5 |
| 10000 | 35 |
| 10250 | 55 |
| 10500 | 81 |
| 10750 | 115 |
| 11000 | 151 |
| 11500 | 238 |
| 12000 | 359 |
| 12500 | 495 |
| 13000 | 660 |
| 13500 | 850 |
| 14000 | 1065 |
| 14500 | 1313 |
| 15000 | 1550 |
| 15500 | 1780 |
| 16000 | 2040 |

---

## 附錄 B：Sutton & Hartung (1990) NASA TM-102652 平衡輻射加熱完整獨立轉錄表（Tables 1–10，共 624 列）

來源：Sutton, K. & Hartung, L. C., *Equilibrium Radiative Heating Tables for Earth Entry*, NASA TM-102652, May 1990, NTRS `19900014359`（https://ntrs.nasa.gov/api/citations/19900014359/downloads/19900014359.pdf ，`primary` 一手）。

- 轉錄方式：直接以 `pdftoppm -png -r 350` 轉出印刷頁 pp. 5–14（PDF pp. 6–15）之 350 DPI 影像，逐表逐格目視辨讀並保留原文印刷格式（含 Table 9 `18.0 km/s` 與 Table 10 `16.0–18.0 km/s` 原文不帶前導零或小寫 `e` 之寫法），完全獨立於任何其他轉錄。
- 欄位與單位：`V` (km/s)、`R_n` (m)、`Q_r` (MW/m²；換算 `1 MW/m² = 100 W/cm²`)、`δ` (cm)。依原文 p. 2 指示，內插時應以自由流密度 `ρ_∞` (kg/m³) 而非高度為自變數。

### B.1 Table 1 — 30 km Altitude（`ρ_∞ = 1.8410E-2 kg/m³`，印刷頁 p. 5／PDF p. 6，共 56 列）

| V, km/s | R_n, m | Q_r, MW/m² | δ, cm |
| --- | --- | --- | --- |
| 8.0 | 0.05 | 1.332 | 2.655E-01 |
| 8.0 | 0.10 | 2.410 | 5.310E-01 |
| 8.0 | 0.23 | 4.884 | 1.221 |
| 8.0 | 0.50 | 9.482 | 2.655 |
| 8.0 | 1.00 | 1.664E+01 | 5.290 |
| 8.0 | 2.30 | 3.074E+01 | 1.210E+01 |
| 8.0 | 5.00 | 5.155E+01 | 2.610E+01 |
| 8.0 | 10.00 | 7.685E+01 | 5.150E+01 |
| 8.5 | 0.05 | 2.208 | 2.620E-01 |
| 8.5 | 0.10 | 3.815 | 5.240E-01 |
| 8.5 | 0.23 | 7.609 | 1.205 |
| 8.5 | 0.50 | 1.460E+01 | 2.620 |
| 8.5 | 1.00 | 2.531E+01 | 5.220 |
| 8.5 | 2.30 | 4.682E+01 | 1.189E+01 |
| 8.5 | 5.00 | 7.750E+01 | 2.560E+01 |
| 8.5 | 10.00 | 1.123E+02 | 5.040E+01 |
| 9.0 | 0.05 | 4.006 | 2.625E-01 |
| 9.0 | 0.10 | 6.676 | 5.250E-01 |
| 9.0 | 0.23 | 1.283E+01 | 1.205 |
| 9.0 | 0.50 | 2.389E+01 | 2.610 |
| 9.0 | 1.00 | 4.093E+01 | 5.190 |
| 9.0 | 2.30 | 7.386E+01 | 1.180E+01 |
| 9.0 | 5.00 | 1.184E+02 | 2.525E+01 |
| 9.0 | 10.00 | 1.649E+02 | 4.950E+01 |
| 9.5 | 0.05 | 9.316 | 2.675E-01 |
| 9.5 | 0.10 | 1.442E+01 | 5.350E-01 |
| 9.5 | 0.23 | 2.578E+01 | 1.224 |
| 9.5 | 0.50 | 4.517E+01 | 2.645 |
| 9.5 | 1.00 | 7.376E+01 | 5.240 |
| 9.5 | 2.30 | 1.259E+02 | 1.184E+01 |
| 9.5 | 5.00 | 1.911E+02 | 2.515E+01 |
| 9.5 | 10.00 | 2.514E+02 | 4.910E+01 |
| 10.0 | 0.05 | 2.668E+01 | 2.740E-01 |
| 10.0 | 0.10 | 3.868E+01 | 5.460E-01 |
| 10.0 | 0.23 | 6.305E+01 | 1.247 |
| 10.0 | 0.50 | 1.011E+02 | 2.675 |
| 10.0 | 1.00 | 1.508E+02 | 5.270 |
| 10.0 | 2.30 | 2.325E+02 | 1.180E+01 |
| 10.0 | 5.00 | 3.201E+02 | 2.490E+01 |
| 10.0 | 10.00 | 3.861E+02 | 4.830E+01 |
| 11.0 | 0.05 | 1.269E+02 | 2.765E-01 |
| 11.0 | 0.10 | 1.703E+02 | 5.480E-01 |
| 11.0 | 0.23 | 2.468E+02 | 1.240 |
| 11.0 | 0.50 | 3.460E+02 | 2.635 |
| 11.0 | 1.00 | 4.550E+02 | 5.140 |
| 11.0 | 2.30 | 5.962E+02 | 1.138E+01 |
| 11.0 | 5.00 | 7.013E+02 | 2.385E+01 |
| 11.0 | 10.00 | 7.709E+02 | 4.590E+01 |
| 12.0 | 0.05 | 3.097E+02 | 2.700E-01 |
| 12.0 | 0.10 | 3.961E+02 | 5.330E-01 |
| 12.0 | 0.23 | 5.421E+02 | 1.196 |
| 12.0 | 0.50 | 7.171E+02 | 2.525 |
| 12.0 | 1.00 | 8.923E+02 | 4.890 |
| 12.0 | 2.30 | 1.077E+03 | 1.079E+01 |
| 12.0 | 5.00 | 1.215E+03 | 2.230E+01 |
| 12.0 | 10.00 | 1.171E+03 | 4.360E+01 |

### B.2 Table 2 — 36 km Altitude（`ρ_∞ = 7.2579E-3 kg/m³`，印刷頁 p. 6／PDF p. 7，共 64 列）

| V, km/s | R_n, m | Q_r, MW/m² | δ, cm |
| --- | --- | --- | --- |
| 8.0 | 0.05 | 2.493E-01 | 2.550E-01 |
| 8.0 | 0.10 | 4.548E-01 | 5.100E-01 |
| 8.0 | 0.23 | 9.506E-01 | 1.173 |
| 8.0 | 0.50 | 1.871 | 2.550 |
| 8.0 | 1.00 | 3.482 | 5.100 |
| 8.0 | 2.30 | 7.120 | 1.168E+01 |
| 8.0 | 5.00 | 1.317E+01 | 2.525E+01 |
| 8.0 | 10.00 | 2.194E+01 | 4.990E+01 |
| 8.5 | 0.05 | 4.345E-01 | 2.520E-01 |
| 8.5 | 0.10 | 7.658E-01 | 5.040E-01 |
| 8.5 | 0.23 | 1.517 | 1.159 |
| 8.5 | 0.50 | 2.931 | 2.520 |
| 8.5 | 1.00 | 5.358 | 5.030 |
| 8.5 | 2.30 | 1.084E+01 | 1.152E+01 |
| 8.5 | 5.00 | 1.994E+01 | 2.485E+01 |
| 8.5 | 10.00 | 3.286E+01 | 4.900E+01 |
| 9.0 | 0.05 | 9.116E-01 | 2.530E-01 |
| 9.0 | 0.10 | 1.476 | 5.060E-01 |
| 9.0 | 0.23 | 2.711 | 1.164 |
| 9.0 | 0.50 | 5.032 | 2.525 |
| 9.0 | 1.00 | 8.889 | 5.040 |
| 9.0 | 2.30 | 1.749E+01 | 1.150E+01 |
| 9.0 | 5.00 | 3.151E+01 | 2.470E+01 |
| 9.0 | 10.00 | 5.016E+01 | 4.850E+01 |
| 9.5 | 0.05 | 2.659 | 2.600E-01 |
| 9.5 | 0.10 | 3.963 | 5.190E-01 |
| 9.5 | 0.23 | 6.640 | 1.191 |
| 9.5 | 0.50 | 1.115E+01 | 2.580 |
| 9.5 | 1.00 | 1.824E+01 | 5.130 |
| 9.5 | 2.30 | 3.312E+01 | 1.166E+01 |
| 9.5 | 5.00 | 5.572E+01 | 2.480E+01 |
| 9.5 | 10.00 | 8.326E+01 | 4.820E+01 |
| 10.0 | 0.05 | 9.384 | 2.670E-01 |
| 10.0 | 0.10 | 1.296E+01 | 5.330E-01 |
| 10.0 | 0.23 | 1.963E+01 | 1.219 |
| 10.0 | 0.50 | 3.010E+01 | 2.625 |
| 10.0 | 1.00 | 4.492E+01 | 5.190 |
| 10.0 | 2.30 | 7.213E+01 | 1.168E+01 |
| 10.0 | 5.00 | 1.082E+02 | 2.460E+01 |
| 10.0 | 10.00 | 1.470E+02 | 4.750E+01 |
| 11.0 | 0.05 | 4.716E+01 | 2.680E-01 |
| 11.0 | 0.10 | 6.065E+01 | 5.320E-01 |
| 11.0 | 0.23 | 8.480E+01 | 1.207 |
| 11.0 | 0.50 | 1.188E+02 | 2.575 |
| 11.0 | 1.00 | 1.604E+02 | 5.030 |
| 11.0 | 2.30 | 2.232E+02 | 1.115E+01 |
| 11.0 | 5.00 | 2.887E+02 | 2.315E+01 |
| 11.0 | 10.00 | 3.574E+02 | 4.370E+01 |
| 12.0 | 0.05 | 1.178E+02 | 2.605E-01 |
| 12.0 | 0.10 | 1.459E+02 | 5.150E-01 |
| 12.0 | 0.23 | 1.951E+02 | 1.159 |
| 12.0 | 0.50 | 2.611E+02 | 2.450 |
| 12.0 | 1.00 | 3.361E+02 | 4.720 |
| 12.0 | 2.30 | 4.368E+02 | 1.042E+01 |
| 12.0 | 5.00 | 5.264E+02 | 2.150E+01 |
| 12.0 | 10.00 | 6.196E+02 | 4.020E+01 |
| 14.0 | 0.05 | 3.569E+02 | 2.435E-01 |
| 14.0 | 0.10 | 4.168E+02 | 4.770E-01 |
| 14.0 | 0.23 | 5.242E+02 | 1.060 |
| 14.0 | 0.50 | 6.666E+02 | 2.210 |
| 14.0 | 1.00 | 8.209E+02 | 4.230 |
| 14.0 | 2.30 | 1.001E+03 | 9.108 |
| 14.0 | 5.00 | 1.189E+03 | 1.820E+01 |
| 14.0 | 10.00 | 1.234E+03 | 3.480E+01 |

### B.3 Table 3 — 42 km Altitude（`ρ_∞ = 2.9948E-3 kg/m³`，印刷頁 p. 7／PDF p. 8，共 64 列）

| V, km/s | R_n, m | Q_r, MW/m² | δ, cm |
| --- | --- | --- | --- |
| 8.0 | 0.05 | 5.083E-02 | 2.455E-01 |
| 8.0 | 0.10 | 9.289E-02 | 4.910E-01 |
| 8.0 | 0.23 | 1.946E-01 | 1.129 |
| 8.0 | 0.50 | 3.918E-01 | 2.455 |
| 8.0 | 1.00 | 7.251E-01 | 4.910 |
| 8.0 | 2.30 | 1.550 | 1.129E+01 |
| 8.0 | 5.00 | 3.090 | 2.450E+01 |
| 8.0 | 10.00 | 5.603 | 4.850E+01 |
| 8.5 | 0.05 | 9.308E-02 | 2.430E-01 |
| 8.5 | 0.10 | 1.633E-01 | 4.860E-01 |
| 8.5 | 0.23 | 3.268E-01 | 1.118 |
| 8.5 | 0.50 | 6.296E-01 | 2.430 |
| 8.5 | 1.00 | 1.136 | 4.860 |
| 8.5 | 2.30 | 2.380 | 1.113E+01 |
| 8.5 | 5.00 | 4.701 | 2.410E+01 |
| 8.5 | 10.00 | 8.361 | 4.780E+01 |
| 9.0 | 0.05 | 2.124E-01 | 2.450E-01 |
| 9.0 | 0.10 | 3.515E-01 | 4.900E-01 |
| 9.0 | 0.23 | 6.467E-01 | 1.125 |
| 9.0 | 0.50 | 1.153 | 2.445 |
| 9.0 | 1.00 | 2.008 | 4.890 |
| 9.0 | 2.30 | 4.008 | 1.120E+01 |
| 9.0 | 5.00 | 7.657 | 2.415E+01 |
| 9.0 | 10.00 | 1.313E+01 | 4.770E+01 |
| 9.5 | 0.05 | 8.145E-01 | 2.535E-01 |
| 9.5 | 0.10 | 1.231 | 5.060E-01 |
| 9.5 | 0.23 | 2.002 | 1.164 |
| 9.5 | 0.50 | 3.212 | 2.525 |
| 9.5 | 1.00 | 5.012 | 5.020 |
| 9.5 | 2.30 | 8.851 | 1.145E+01 |
| 9.5 | 5.00 | 1.528E+01 | 2.450E+01 |
| 9.5 | 10.00 | 2.415E+01 | 4.790E+01 |
| 10.0 | 0.05 | 3.336 | 2.610E-01 |
| 10.0 | 0.10 | 4.720 | 5.200E-01 |
| 10.0 | 0.23 | 7.026 | 1.191 |
| 10.0 | 0.50 | 1.018E+01 | 2.570 |
| 10.0 | 1.00 | 1.446E+01 | 5.100 |
| 10.0 | 2.30 | 2.266E+01 | 1.152E+01 |
| 10.0 | 5.00 | 3.471E+01 | 2.450E+01 |
| 10.0 | 10.00 | 4.914E+01 | 4.740E+01 |
| 11.0 | 0.05 | 1.767E+01 | 2.600E-01 |
| 11.0 | 0.10 | 2.315E+01 | 5.160E-01 |
| 11.0 | 0.23 | 3.135E+01 | 1.175 |
| 11.0 | 0.50 | 4.201E+01 | 2.520 |
| 11.0 | 1.00 | 5.557E+01 | 4.940 |
| 11.0 | 2.30 | 7.849E+01 | 1.102E+01 |
| 11.0 | 5.00 | 1.056E+02 | 2.300E+01 |
| 11.0 | 10.00 | 1.316E+02 | 4.400E+01 |
| 12.0 | 0.05 | 4.535E+01 | 2.525E-01 |
| 12.0 | 0.10 | 5.667E+01 | 4.990E-01 |
| 12.0 | 0.23 | 7.286E+01 | 1.127 |
| 12.0 | 0.50 | 9.429E+01 | 2.395 |
| 12.0 | 1.00 | 1.208E+02 | 4.660 |
| 12.0 | 2.30 | 1.618E+02 | 1.026E+01 |
| 12.0 | 5.00 | 2.047E+02 | 2.120E+01 |
| 12.0 | 10.00 | 2.553E+02 | 3.950E+01 |
| 14.0 | 0.05 | 1.437E+02 | 2.355E-01 |
| 14.0 | 0.10 | 1.689E+02 | 4.600E-01 |
| 14.0 | 0.23 | 2.044E+02 | 1.028 |
| 14.0 | 0.50 | 2.518E+02 | 2.150 |
| 14.0 | 1.00 | 3.090E+02 | 4.120 |
| 14.0 | 2.30 | 4.105E+02 | 8.740 |
| 14.0 | 5.00 | 4.945E+02 | 1.765E+01 |
| 14.0 | 10.00 | 5.560E+02 | 3.330E+01 |

### B.4 Table 4 — 48 km Altitude（`ρ_∞ = 1.3167E-3 kg/m³`，印刷頁 p. 8／PDF p. 9，共 56 列）

| V, km/s | R_n, m | Q_r, MW/m² | δ, cm |
| --- | --- | --- | --- |
| 9.0 | 0.05 | 5.477E-02 | 2.380E-01 |
| 9.0 | 0.10 | 9.356E-02 | 4.750E-01 |
| 9.0 | 0.23 | 1.741E-01 | 1.093 |
| 9.0 | 0.50 | 3.077E-01 | 2.375 |
| 9.0 | 1.00 | 5.193E-01 | 4.750 |
| 9.0 | 2.30 | 1.012 | 1.090E+01 |
| 9.0 | 5.00 | 1.936 | 2.360E+01 |
| 9.0 | 10.00 | 3.435 | 4.660E+01 |
| 9.5 | 0.05 | 2.660E-01 | 2.480E-01 |
| 9.5 | 0.10 | 4.080E-01 | 4.960E-01 |
| 9.5 | 0.23 | 6.803E-01 | 1.139 |
| 9.5 | 0.50 | 1.084 | 2.470 |
| 9.5 | 1.00 | 1.644 | 4.930 |
| 9.5 | 2.30 | 2.758 | 1.127E+01 |
| 9.5 | 5.00 | 4.588 | 2.425E+01 |
| 9.5 | 10.00 | 7.275 | 4.770E+01 |
| 10.0 | 0.05 | 1.174 | 2.550E-01 |
| 10.0 | 0.10 | 1.734 | 5.080E-01 |
| 10.0 | 0.23 | 2.674 | 1.166 |
| 10.0 | 0.50 | 3.882 | 2.520 |
| 10.0 | 1.00 | 5.377 | 5.010 |
| 10.0 | 2.30 | 8.017 | 1.207E+01 |
| 10.0 | 5.00 | 1.185E+01 | 2.425E+01 |
| 10.0 | 10.00 | 1.688E+01 | 4.740E+01 |
| 11.0 | 0.05 | 6.404 | 2.535E-01 |
| 11.0 | 0.10 | 8.824 | 5.030E-01 |
| 11.0 | 0.23 | 1.239E+01 | 1.145 |
| 11.0 | 0.50 | 1.650E+01 | 2.460 |
| 11.0 | 1.00 | 2.119E+01 | 4.840 |
| 11.0 | 2.30 | 2.897E+01 | 1.088E+01 |
| 11.0 | 5.00 | 3.905E+01 | 2.290E+01 |
| 11.0 | 10.00 | 4.996E+01 | 4.400E+01 |
| 12.0 | 0.05 | 1.684E+01 | 2.455E-01 |
| 12.0 | 0.10 | 2.227E+01 | 4.860E-01 |
| 12.0 | 0.23 | 2.958E+01 | 1.099 |
| 12.0 | 0.50 | 3.745E+01 | 2.340 |
| 12.0 | 1.00 | 4.639E+01 | 4.580 |
| 12.0 | 2.30 | 6.098E+01 | 1.017E+01 |
| 12.0 | 5.00 | 7.856E+01 | 2.115E+01 |
| 12.0 | 10.00 | 1.015E+02 | 3.950E+01 |
| 14.0 | 0.05 | 5.597E+01 | 2.300E-01 |
| 14.0 | 0.10 | 7.013E+01 | 4.490E-01 |
| 14.0 | 0.23 | 8.603E+01 | 1.003 |
| 14.0 | 0.50 | 1.025E+02 | 2.110 |
| 14.0 | 1.00 | 1.278E+02 | 4.010 |
| 14.0 | 2.30 | 1.617E+02 | 8.671 |
| 14.0 | 5.00 | 1.992E+02 | 1.755E+01 |
| 14.0 | 10.00 | 2.324E+02 | 3.280E+01 |
| 16.0 | 0.05 | 1.229E+02 | 2.175E-01 |
| 16.0 | 0.10 | 1.486E+02 | 4.190E-01 |
| 16.0 | 0.23 | 1.726E+02 | 9.223E-01 |
| 16.0 | 0.50 | 1.960E+02 | 1.915 |
| 16.0 | 1.00 | 2.400E+02 | 3.570 |
| 16.0 | 2.30 | 2.953E+02 | 7.544 |
| 16.0 | 5.00 | 3.522E+02 | 1.505E+01 |
| 16.0 | 10.00 | 3.973E+02 | 2.760E+01 |

### B.5 Table 5 — 54 km Altitude（`ρ_∞ = 6.3137E-4 kg/m³`，印刷頁 p. 9／PDF p. 10，共 64 列）

| V, km/s | R_n, m | Q_r, MW/m² | δ, cm |
| --- | --- | --- | --- |
| 9.0 | 0.05 | 1.526E-02 | 2.325E-01 |
| 9.0 | 0.10 | 2.710E-02 | 4.650E-01 |
| 9.0 | 0.23 | 5.316E-02 | 1.067 |
| 9.0 | 0.50 | 9.716E-02 | 2.320 |
| 9.0 | 1.00 | 1.632E-01 | 4.640 |
| 9.0 | 2.30 | 3.062E-01 | 1.065E+01 |
| 9.0 | 5.00 | 5.744E-01 | 2.310E+01 |
| 9.0 | 10.00 | 1.021 | 4.590E+01 |
| 9.5 | 0.05 | 9.657E-02 | 2.435E-01 |
| 9.5 | 0.10 | 1.521E-01 | 4.870E-01 |
| 9.5 | 0.23 | 2.582E-01 | 1.118 |
| 9.5 | 0.50 | 4.147E-01 | 2.425 |
| 9.5 | 1.00 | 6.268E-01 | 4.840 |
| 9.5 | 2.30 | 1.029 | 1.109E+01 |
| 9.5 | 5.00 | 1.651 | 2.390E+01 |
| 9.5 | 10.00 | 2.549 | 4.730E+01 |
| 10.0 | 0.05 | 4.329E-01 | 2.495E-01 |
| 10.0 | 0.10 | 6.610E-01 | 4.980E-01 |
| 10.0 | 0.23 | 1.064 | 1.143 |
| 10.0 | 0.50 | 1.598 | 2.470 |
| 10.0 | 1.00 | 2.239 | 4.910 |
| 10.0 | 2.30 | 3.293 | 1.118E+01 |
| 10.0 | 5.00 | 4.707 | 2.400E+01 |
| 10.0 | 10.00 | 6.547 | 4.720E+01 |
| 11.0 | 0.05 | 2.355 | 2.475E-01 |
| 11.0 | 0.10 | 3.438 | 4.920E-01 |
| 11.0 | 0.23 | 5.090 | 1.122 |
| 11.0 | 0.50 | 7.006 | 2.410 |
| 11.0 | 1.00 | 9.059 | 4.760 |
| 11.0 | 2.30 | 1.215E+01 | 1.072E+01 |
| 11.0 | 5.00 | 1.598E+01 | 2.270E+01 |
| 11.0 | 10.00 | 2.045E+01 | 4.410E+01 |
| 12.0 | 0.05 | 6.297 | 2.400E-01 |
| 12.0 | 0.10 | 8.886 | 4.750E-01 |
| 12.0 | 0.23 | 1.250E+01 | 1.074 |
| 12.0 | 0.50 | 1.635E+01 | 2.295 |
| 12.0 | 1.00 | 2.024E+01 | 4.500 |
| 12.0 | 2.30 | 2.592E+01 | 1.003E+01 |
| 12.0 | 5.00 | 3.270E+01 | 2.105E+01 |
| 12.0 | 10.00 | 4.253E+01 | 3.970E+01 |
| 14.0 | 0.05 | 2.148E+01 | 2.255E-01 |
| 14.0 | 0.10 | 2.923E+01 | 4.410E-01 |
| 14.0 | 0.23 | 3.839E+01 | 9.844E-01 |
| 14.0 | 0.50 | 4.669E+01 | 2.070 |
| 14.0 | 1.00 | 5.447E+01 | 4.010 |
| 14.0 | 2.30 | 6.961E+01 | 8.625 |
| 14.0 | 5.00 | 8.532E+01 | 1.760E+01 |
| 14.0 | 10.00 | 1.015E+02 | 3.290E+01 |
| 16.0 | 0.05 | 4.784E+01 | 2.155E-01 |
| 16.0 | 0.10 | 6.393E+01 | 4.150E-01 |
| 16.0 | 0.23 | 8.004E+01 | 9.085E-01 |
| 16.0 | 0.50 | 9.217E+01 | 1.885 |
| 16.0 | 1.00 | 1.083E+02 | 3.540 |
| 16.0 | 2.30 | 1.291E+02 | 7.567 |
| 16.0 | 5.00 | 1.541E+02 | 1.515E+01 |
| 16.0 | 10.00 | 1.774E+02 | 2.790E+01 |
| 18.0 | 0.05 | 8.421E+01 | 2.115E-01 |
| 18.0 | 0.10 | 1.127E+02 | 4.000E-01 |
| 18.0 | 0.23 | 1.370E+02 | 8.556E-01 |
| 18.0 | 0.50 | 1.509E+02 | 1.740 |
| 18.0 | 1.00 | 1.646E+02 | 3.250 |
| 18.0 | 2.30 | 2.000E+02 | 6.670 |
| 18.0 | 5.00 | 2.344E+02 | 1.310E+01 |
| 18.0 | 10.00 | 2.575E+02 | 2.420E+01 |

### B.6 Table 6 — 60 km Altitude（`ρ_∞ = 3.0592E-4 kg/m³`，印刷頁 p. 10／PDF p. 11，共 64 列）

| V, km/s | R_n, m | Q_r, MW/m² | δ, cm |
| --- | --- | --- | --- |
| 9.0 | 0.05 | 4.066E-03 | 2.275E-01 |
| 9.0 | 0.10 | 7.402E-03 | 4.550E-01 |
| 9.0 | 0.23 | 1.518E-02 | 1.046 |
| 9.0 | 0.50 | 2.926E-02 | 2.270 |
| 9.0 | 1.00 | 5.156E-02 | 4.540 |
| 9.0 | 2.30 | 9.884E-02 | 1.042E+01 |
| 9.0 | 5.00 | 1.822E-01 | 2.265E+01 |
| 9.0 | 10.00 | 3.223E-01 | 4.500E+01 |
| 9.5 | 0.05 | 3.462E-02 | 2.395E-01 |
| 9.5 | 0.10 | 5.639E-02 | 4.790E-01 |
| 9.5 | 0.23 | 9.802E-02 | 1.099 |
| 9.5 | 0.50 | 1.618E-01 | 2.385 |
| 9.5 | 1.00 | 2.470E-01 | 4.770 |
| 9.5 | 2.30 | 4.021E-01 | 1.092E+01 |
| 9.5 | 5.00 | 6.324E-01 | 2.360E+01 |
| 9.5 | 10.00 | 9.508E-01 | 4.680E+01 |
| 10.0 | 0.05 | 1.539E-01 | 2.445E-01 |
| 10.0 | 0.10 | 2.391E-01 | 4.880E-01 |
| 10.0 | 0.23 | 4.020E-01 | 1.120 |
| 10.0 | 0.50 | 6.277E-01 | 2.425 |
| 10.0 | 1.00 | 9.077E-01 | 4.830 |
| 10.0 | 2.30 | 1.360 | 1.102E+01 |
| 10.0 | 5.00 | 1.940 | 2.365E+01 |
| 10.0 | 10.00 | 2.644 | 4.660E+01 |
| 11.0 | 0.05 | 8.078E-01 | 2.415E-01 |
| 11.0 | 0.10 | 1.246 | 4.810E-01 |
| 11.0 | 0.23 | 1.974 | 1.097 |
| 11.0 | 0.50 | 2.860 | 2.360 |
| 11.0 | 1.00 | 3.822 | 4.670 |
| 11.0 | 2.30 | 5.196 | 1.056E+01 |
| 11.0 | 5.00 | 6.784 | 2.250E+01 |
| 11.0 | 10.00 | 8.543 | 4.370E+01 |
| 12.0 | 0.05 | 2.174 | 2.345E-01 |
| 12.0 | 0.10 | 3.281 | 4.650E-01 |
| 12.0 | 0.23 | 4.996 | 1.053 |
| 12.0 | 0.50 | 6.872 | 2.250 |
| 12.0 | 1.00 | 8.765 | 4.430 |
| 12.0 | 2.30 | 1.130E+01 | 9.913 |
| 12.0 | 5.00 | 1.411E+01 | 2.085E+01 |
| 12.0 | 10.00 | 1.701E+01 | 4.010E+01 |
| 14.0 | 0.05 | 7.540 | 2.215E-01 |
| 14.0 | 0.10 | 1.112E+01 | 4.340E-01 |
| 14.0 | 0.23 | 1.607E+01 | 9.706E-01 |
| 14.0 | 0.50 | 2.065E+01 | 2.040 |
| 14.0 | 1.00 | 2.472E+01 | 3.960 |
| 14.0 | 2.30 | 2.969E+01 | 8.694 |
| 14.0 | 5.00 | 3.720E+01 | 1.765E+01 |
| 14.0 | 10.00 | 4.383E+01 | 3.330E+01 |
| 16.0 | 0.05 | 1.688E+01 | 2.135E-01 |
| 16.0 | 0.10 | 2.480E+01 | 4.130E-01 |
| 16.0 | 0.23 | 3.478E+01 | 9.039E-01 |
| 16.0 | 0.50 | 4.258E+01 | 1.870 |
| 16.0 | 1.00 | 4.854E+01 | 3.570 |
| 16.0 | 2.30 | 5.510E+01 | 7.774 |
| 16.0 | 5.00 | 6.810E+01 | 1.525E+01 |
| 16.0 | 10.00 | 7.830E+01 | 2.830E+01 |
| 18.0 | 0.05 | 2.924E+01 | 2.130E-01 |
| 18.0 | 0.10 | 4.355E+01 | 4.040E-01 |
| 18.0 | 0.23 | 6.087E+01 | 8.625E-01 |
| 18.0 | 0.50 | 7.203E+01 | 1.740 |
| 18.0 | 1.00 | 7.927E+01 | 3.250 |
| 18.0 | 2.30 | 9.170E+01 | 6.693 |
| 18.0 | 5.00 | 1.045E+02 | 1.325E+01 |
| 18.0 | 10.00 | 1.174E+02 | 2.430E+01 |

### B.7 Table 7 — 66 km Altitude（`ρ_∞ = 1.4713E-4 kg/m³`，印刷頁 p. 11／PDF p. 12，共 64 列）

| V, km/s | R_n, m | Q_r, MW/m² | δ, cm |
| --- | --- | --- | --- |
| 9.0 | 0.05 | 1.066E-03 | 2.225E-01 |
| 9.0 | 0.10 | 1.954E-03 | 4.450E-01 |
| 9.0 | 0.23 | 4.083E-03 | 1.023 |
| 9.0 | 0.50 | 8.107E-03 | 2.225 |
| 9.0 | 1.00 | 1.484E-02 | 4.440 |
| 9.0 | 2.30 | 3.010E-02 | 1.021E+01 |
| 9.0 | 5.00 | 5.611E-02 | 2.215E+01 |
| 9.0 | 10.00 | 9.815E-02 | 4.430E+01 |
| 9.5 | 0.05 | 1.192E-02 | 2.350E-01 |
| 9.5 | 0.10 | 1.980E-02 | 4.700E-01 |
| 9.5 | 0.23 | 3.567E-02 | 1.081 |
| 9.5 | 0.50 | 6.070E-02 | 2.345 |
| 9.5 | 1.00 | 9.651E-02 | 4.690 |
| 9.5 | 2.30 | 1.612E-01 | 1.074E+01 |
| 9.5 | 5.00 | 2.503E-01 | 2.325E+01 |
| 9.5 | 10.00 | 3.696E-01 | 4.620E+01 |
| 10.0 | 0.05 | 5.211E-02 | 2.390E-01 |
| 10.0 | 0.10 | 8.288E-02 | 4.780E-01 |
| 10.0 | 0.23 | 1.442E-01 | 1.097 |
| 10.0 | 0.50 | 2.347E-01 | 2.380 |
| 10.0 | 1.00 | 3.497E-01 | 4.740 |
| 10.0 | 2.30 | 5.428E-01 | 1.081E+01 |
| 10.0 | 5.00 | 7.805E-01 | 2.325E+01 |
| 10.0 | 10.00 | 1.069 | 4.600E+01 |
| 11.0 | 0.05 | 2.591E-01 | 2.355E-01 |
| 11.0 | 0.10 | 4.116E-01 | 4.700E-01 |
| 11.0 | 0.23 | 6.968E-01 | 1.074 |
| 11.0 | 0.50 | 1.074 | 2.315 |
| 11.0 | 1.00 | 1.511 | 4.590 |
| 11.0 | 2.30 | 2.148 | 1.037E+01 |
| 11.0 | 5.00 | 2.845 | 2.215E+01 |
| 11.0 | 10.00 | 3.590 | 4.320E+01 |
| 12.0 | 0.05 | 6.892E-01 | 2.285E-01 |
| 12.0 | 0.10 | 1.089 | 4.550E-01 |
| 12.0 | 0.23 | 1.800 | 1.035 |
| 12.0 | 0.50 | 2.672 | 2.215 |
| 12.0 | 1.00 | 3.585 | 4.360 |
| 12.0 | 2.30 | 4.810 | 9.775 |
| 12.0 | 5.00 | 6.056 | 2.065E+01 |
| 12.0 | 10.00 | 7.340 | 4.000E+01 |
| 14.0 | 0.05 | 2.405 | 2.170E-01 |
| 14.0 | 0.10 | 3.773 | 4.280E-01 |
| 14.0 | 0.23 | 6.020 | 9.591E-01 |
| 14.0 | 0.50 | 8.454 | 2.020 |
| 14.0 | 1.00 | 1.065E+01 | 3.920 |
| 14.0 | 2.30 | 1.323E+01 | 8.648 |
| 14.0 | 5.00 | 1.560E+01 | 1.800E+01 |
| 14.0 | 10.00 | 1.907E+01 | 3.360E+01 |
| 16.0 | 0.05 | 5.401 | 2.105E-01 |
| 16.0 | 0.10 | 8.473 | 4.110E-01 |
| 16.0 | 0.23 | 1.335E+01 | 9.062E-01 |
| 16.0 | 0.50 | 1.814E+01 | 1.870 |
| 16.0 | 1.00 | 2.181E+01 | 3.570 |
| 16.0 | 2.30 | 2.559E+01 | 7.728 |
| 16.0 | 5.00 | 3.050E+01 | 1.540E+01 |
| 16.0 | 10.00 | 3.470E+01 | 2.870E+01 |
| 18.0 | 0.05 | 9.138 | 2.135E-01 |
| 18.0 | 0.10 | 1.465E+01 | 4.100E-01 |
| 18.0 | 0.23 | 2.343E+01 | 8.809E-01 |
| 18.0 | 0.50 | 3.145E+01 | 1.775 |
| 18.0 | 1.00 | 3.667E+01 | 3.300 |
| 18.0 | 2.30 | 4.125E+01 | 6.946 |
| 18.0 | 5.00 | 4.760E+01 | 1.350E+01 |
| 18.0 | 10.00 | 5.260E+01 | 2.460E+01 |

### B.8 Table 8 — 72 km Altitude（`ρ_∞ = 6.6593E-5 kg/m³`，印刷頁 p. 12／PDF p. 13，共 64 列）

| V, km/s | R_n, m | Q_r, MW/m² | δ, cm |
| --- | --- | --- | --- |
| 9.0 | 0.05 | 2.619E-04 | 2.180E-01 |
| 9.0 | 0.10 | 4.789E-04 | 4.360E-01 |
| 9.0 | 0.23 | 1.004E-03 | 1.003 |
| 9.0 | 0.50 | 2.016E-03 | 2.180 |
| 9.0 | 1.00 | 3.759E-03 | 4.360 |
| 9.0 | 2.30 | 7.889E-03 | 1.003E+01 |
| 9.0 | 5.00 | 1.550E-02 | 2.175E+01 |
| 9.0 | 10.00 | 2.731E-02 | 4.340E+01 |
| 9.5 | 0.05 | 3.420E-03 | 2.305E-01 |
| 9.5 | 0.10 | 5.749E-03 | 4.610E-01 |
| 9.5 | 0.23 | 1.076E-02 | 1.060 |
| 9.5 | 0.50 | 1.891E-02 | 2.300 |
| 9.5 | 1.00 | 3.176E-02 | 4.600 |
| 9.5 | 2.30 | 5.744E-02 | 1.056E+01 |
| 9.5 | 5.00 | 9.484E-02 | 2.285E+01 |
| 9.5 | 10.00 | 1.424E-01 | 4.540E+01 |
| 10.0 | 0.05 | 1.576E-02 | 2.330E-01 |
| 10.0 | 0.10 | 2.512E-02 | 4.660E-01 |
| 10.0 | 0.23 | 4.497E-02 | 1.072 |
| 10.0 | 0.50 | 7.685E-02 | 2.325 |
| 10.0 | 1.00 | 1.207E-01 | 4.630 |
| 10.0 | 2.30 | 1.965E-01 | 1.060E+01 |
| 10.0 | 5.00 | 2.939E-01 | 2.285E+01 |
| 10.0 | 10.00 | 4.052E-01 | 4.530E+01 |
| 11.0 | 0.05 | 7.573E-02 | 2.290E-01 |
| 11.0 | 0.10 | 1.204E-01 | 4.580E-01 |
| 11.0 | 0.23 | 2.109E-01 | 1.049 |
| 11.0 | 0.50 | 3.463E-01 | 2.260 |
| 11.0 | 1.00 | 5.131E-01 | 4.490 |
| 11.0 | 2.30 | 7.794E-01 | 1.019E+01 |
| 11.0 | 5.00 | 1.082 | 2.180E+01 |
| 11.0 | 10.00 | 1.389 | 4.270E+01 |
| 12.0 | 0.05 | 1.995E-01 | 2.220E-01 |
| 12.0 | 0.10 | 3.145E-01 | 4.430E-01 |
| 12.0 | 0.23 | 5.414E-01 | 1.010 |
| 12.0 | 0.50 | 8.674E-01 | 2.175 |
| 12.0 | 1.00 | 1.252 | 4.290 |
| 12.0 | 2.30 | 1.804 | 9.637 |
| 12.0 | 5.00 | 2.382 | 2.040E+01 |
| 12.0 | 10.00 | 2.918 | 3.960E+01 |
| 14.0 | 0.05 | 6.750E-01 | 2.115E-01 |
| 14.0 | 0.10 | 1.079 | 4.190E-01 |
| 14.0 | 0.23 | 1.847 | 9.476E-01 |
| 14.0 | 0.50 | 2.867 | 2.005 |
| 14.0 | 1.00 | 3.947 | 3.900 |
| 14.0 | 2.30 | 5.270 | 8.602 |
| 14.0 | 5.00 | 6.465 | 1.790E+01 |
| 14.0 | 10.00 | 7.443 | 3.410E+01 |
| 16.0 | 0.05 | 1.491 | 2.065E-01 |
| 16.0 | 0.10 | 2.418 | 4.060E-01 |
| 16.0 | 0.23 | 4.146 | 9.039E-01 |
| 16.0 | 0.50 | 6.342 | 1.885 |
| 16.0 | 1.00 | 8.453 | 3.600 |
| 16.0 | 2.30 | 1.066E+01 | 7.751 |
| 16.0 | 5.00 | 1.239E+01 | 1.590E+01 |
| 16.0 | 10.00 | 1.452E+01 | 2.920E+01 |
| 18.0 | 0.05 | 2.501 | 2.110E-01 |
| 18.0 | 0.10 | 4.074 | 4.110E-01 |
| 18.0 | 0.23 | 7.169 | 8.993E-01 |
| 18.0 | 0.50 | 1.107E+01 | 1.830 |
| 18.0 | 1.00 | 1.459E+01 | 3.400 |
| 18.0 | 2.30 | 1.773E+01 | 7.130 |
| 18.0 | 5.00 | 2.048E+01 | 1.415E+01 |
| 18.0 | 10.00 | 2.234E+01 | 2.560E+01 |

### B.9 Table 9 — 78 km Altitude（`ρ_∞ = 2.5239E-5 kg/m³`，印刷頁 p. 13／PDF p. 14，共 64 列）

| V, km/s | R_n, m | Q_r, MW/m² | δ, cm |
| --- | --- | --- | --- |
| 9.0 | 0.05 | 4.728E-05 | 2.130E-01 |
| 9.0 | 0.10 | 8.719E-05 | 4.260E-01 |
| 9.0 | 0.23 | 1.833E-04 | 9.820E-01 |
| 9.0 | 0.50 | 3.698E-04 | 2.130 |
| 9.0 | 1.00 | 6.922E-04 | 4.260 |
| 9.0 | 2.30 | 1.476E-03 | 9.798 |
| 9.0 | 5.00 | 2.983E-03 | 2.125E+01 |
| 9.0 | 10.00 | 5.630E-03 | 4.250E+01 |
| 9.5 | 0.05 | 6.853E-04 | 2.250E-01 |
| 9.5 | 0.10 | 1.154E-03 | 4.500E-01 |
| 9.5 | 0.23 | 2.193E-03 | 1.033 |
| 9.5 | 0.50 | 4.055E-03 | 2.245 |
| 9.5 | 1.00 | 6.975E-03 | 4.480 |
| 9.5 | 2.30 | 1.317E-02 | 1.033E+01 |
| 9.5 | 5.00 | 2.356E-02 | 2.240E+01 |
| 9.5 | 10.00 | 3.891E-02 | 4.460E+01 |
| 10.0 | 0.05 | 3.168E-03 | 2.265E-01 |
| 10.0 | 0.10 | 5.248E-03 | 4.530E-01 |
| 10.0 | 0.23 | 9.373E-03 | 1.040 |
| 10.0 | 0.50 | 1.667E-02 | 2.260 |
| 10.0 | 1.00 | 2.793E-02 | 4.510 |
| 10.0 | 2.30 | 5.058E-02 | 1.033E+01 |
| 10.0 | 5.00 | 8.350E-02 | 2.230E+01 |
| 10.0 | 10.00 | 1.251E-01 | 4.430E+01 |
| 11.0 | 0.05 | 1.640E-02 | 2.215E-01 |
| 11.0 | 0.10 | 2.590E-02 | 4.420E-01 |
| 11.0 | 0.23 | 4.585E-02 | 1.012 |
| 11.0 | 0.50 | 7.863E-02 | 2.195 |
| 11.0 | 1.00 | 1.250E-01 | 4.370 |
| 11.0 | 2.30 | 2.068E-01 | 9.959 |
| 11.0 | 5.00 | 3.096E-01 | 2.140E+01 |
| 11.0 | 10.00 | 4.250E-01 | 4.190E+01 |
| 12.0 | 0.05 | 4.333E-02 | 2.140E-01 |
| 12.0 | 0.10 | 6.752E-02 | 4.280E-01 |
| 12.0 | 0.23 | 1.168E-01 | 9.798E-01 |
| 12.0 | 0.50 | 1.951E-01 | 2.110 |
| 12.0 | 1.00 | 3.027E-01 | 4.190 |
| 12.0 | 2.30 | 4.817E-01 | 9.453 |
| 12.0 | 5.00 | 6.938E-01 | 2.015E+01 |
| 12.0 | 10.00 | 9.172E-01 | 3.930E+01 |
| 14.0 | 0.05 | 1.435E-01 | 2.035E-01 |
| 14.0 | 0.10 | 2.247E-01 | 4.060E-01 |
| 14.0 | 0.23 | 3.873E-01 | 9.223E-01 |
| 14.0 | 0.50 | 6.393E-01 | 1.975 |
| 14.0 | 1.00 | 9.707E-01 | 3.870 |
| 14.0 | 2.30 | 1.478 | 8.579 |
| 14.0 | 5.00 | 2.009 | 1.790E+01 |
| 14.0 | 10.00 | 2.493 | 3.430E+01 |
| 16.0 | 0.05 | 3.153E-01 | 1.990E-01 |
| 16.0 | 0.10 | 4.969E-01 | 3.950E-01 |
| 16.0 | 0.23 | 8.626E-01 | 8.924E-01 |
| 16.0 | 0.50 | 1.419 | 1.890 |
| 16.0 | 1.00 | 2.120 | 3.650 |
| 16.0 | 2.30 | 3.245 | 7.889 |
| 16.0 | 5.00 | 4.141 | 1.610E+01 |
| 16.0 | 10.00 | 4.840 | 3.030E+01 |
| 18.0 | 0.05 | .5798 | .2055 |
| 18.0 | 0.10 | .9102 | .404 |
| 18.0 | 0.23 | 1.529 | .9039 |
| 18.0 | 0.50 | 2.558 | 1.880 |
| 18.0 | 1.00 | 3.773 | 3.550 |
| 18.0 | 2.30 | 5.593 | 7.406 |
| 18.0 | 5.00 | 6.986 | 1.465E+01 |
| 18.0 | 10.00 | 7.984 | 2.660E+01 |

### B.10 Table 10 — 84 km Altitude（`ρ_∞ = 9.6940E-6 kg/m³`，印刷頁 p. 14／PDF p. 15，共 64 列）

| V, km/s | R_n, m | Q_r, MW/m² | δ, cm |
| --- | --- | --- | --- |
| 9.0 | 0.05 | 9.285E-06 | 2.090E-01 |
| 9.0 | 0.10 | 1.749E-05 | 4.180E-01 |
| 9.0 | 0.23 | 3.748E-05 | 9.614E-01 |
| 9.0 | 0.50 | 7.665E-05 | 2.090 |
| 9.0 | 1.00 | 1.455E-04 | 4.180 |
| 9.0 | 2.30 | 3.138E-04 | 9.614 |
| 9.0 | 5.00 | 6.390E-04 | 2.090E+01 |
| 9.0 | 10.00 | 1.199E-03 | 4.170E+01 |
| 9.5 | 0.05 | 1.423E-04 | 2.195E-01 |
| 9.5 | 0.10 | 2.442E-04 | 4.390E-01 |
| 9.5 | 0.23 | 4.653E-04 | 1.010 |
| 9.5 | 0.50 | 8.583E-04 | 2.190 |
| 9.5 | 1.00 | 1.497E-03 | 4.380 |
| 9.5 | 2.30 | 2.927E-03 | 1.007E+01 |
| 9.5 | 5.00 | 5.296E-03 | 2.180E+01 |
| 9.5 | 10.00 | 8.960E-03 | 4.350E+01 |
| 10.0 | 0.05 | 6.142E-04 | 2.195E-01 |
| 10.0 | 0.10 | 1.032E-03 | 4.390E-01 |
| 10.0 | 0.23 | 1.929E-03 | 1.010 |
| 10.0 | 0.50 | 3.406E-03 | 2.195 |
| 10.0 | 1.00 | 5.746E-03 | 4.390 |
| 10.0 | 2.30 | 1.090E-02 | 1.007E+01 |
| 10.0 | 5.00 | 1.945E-02 | 2.180E+01 |
| 10.0 | 10.00 | 3.146E-02 | 4.340E+01 |
| 11.0 | 0.05 | 3.181E-03 | 2.135E-01 |
| 11.0 | 0.10 | 5.120E-03 | 4.270E-01 |
| 11.0 | 0.23 | 9.155E-03 | 9.821E-01 |
| 11.0 | 0.50 | 1.611E-02 | 2.130 |
| 11.0 | 1.00 | 2.704E-02 | 4.250 |
| 11.0 | 2.30 | 4.958E-02 | 9.706 |
| 11.0 | 5.00 | 8.296E-02 | 2.090E+01 |
| 11.0 | 10.00 | 1.233E-01 | 4.130E+01 |
| 12.0 | 0.05 | 8.620E-03 | 2.065E-01 |
| 12.0 | 0.10 | 1.385E-02 | 4.130E-01 |
| 12.0 | 0.23 | 2.462E-02 | 9.476E-01 |
| 12.0 | 0.50 | 4.281E-02 | 2.055 |
| 12.0 | 1.00 | 7.001E-02 | 4.080 |
| 12.0 | 2.30 | 1.230E-01 | 9.269 |
| 12.0 | 5.00 | 1.943E-01 | 2.075E+01 |
| 12.0 | 10.00 | 2.724E-01 | 3.870E+01 |
| 14.0 | 0.05 | 3.181E-02 | 1.965E-01 |
| 14.0 | 0.10 | 5.057E-02 | 3.910E-01 |
| 14.0 | 0.23 | 8.757E-02 | 8.947E-01 |
| 14.0 | 0.50 | 1.464E-01 | 1.930 |
| 14.0 | 1.00 | 2.310E-01 | 3.800 |
| 14.0 | 2.30 | 3.682E-01 | 8.533 |
| 14.0 | 5.00 | 5.810E-01 | 1.795E+01 |
| 14.0 | 10.00 | 7.695E-01 | 3.450E+01 |
| 16.0 | 0.05 | 7.707E-02 | .1915 |
| 16.0 | 0.10 | 1.164E-01 | 3.820E-01 |
| 16.0 | 0.23 | .2049 | .8671 |
| 16.0 | 0.50 | .3306 | 1.855 |
| 16.0 | 1.00 | 0.5035 | 3.630 |
| 16.0 | 2.30 | .8223 | 8.004 |
| 16.0 | 5.00 | 1.214 | 1.65e1 |
| 16.0 | 10.00 | 1.572 | 3.120E+01 |
| 18.0 | 0.05 | .1245 | .201 |
| 18.0 | 0.10 | .2062 | .397 |
| 18.0 | 0.23 | .3536 | .8924 |
| 18.0 | 0.50 | .585 | 1.885 |
| 18.0 | 1.00 | .8757 | 3.630 |
| 18.0 | 2.30 | 1.434 | 7.797 |
| 18.0 | 5.00 | 2.096 | 15.55 |
| 18.0 | 10.00 | 2.649 | 28.4 |

---

## 附錄 C：Apollo 4 與 Project FIRE II 飛試峰值區關鍵軌跡摘錄

### C.1 Apollo 4 峰值加熱段軌跡（NASA TM X-58091, Table I, p. 13／PDF p. 23）

| Time, sec | Altitude, ft | Relative velocity, ft/sec | Measured stagnation pressure, psia | Calculated free-stream density, lb/ft³ | Nonadiabatic factor at S/R = 0.732 | Calculated cold-wall convective heating at S/R = 0.732, Btu/ft²-sec |
| --- | --- | --- | --- | --- | --- | --- |
| 30 020 | 221 358 | 34 909 | 1.85 | 7.08 × 10^-6 | .80 | 129 |
| 30 026 | 207 440 | 34 273 | 3.41 | 1.30 × 10^-5 | .758 | 162 |
| 30 030 | 199 638 | 33 848 | 4.60 | 1.87 × 10^-5 | .755 | 191 |
| 30 032 | 196 169 | 33 636 | 5.12 | 2.13 × 10^-5 | .756 | 200 |
| 30 034 | 193 029 | 33 304 | 5.76 | 2.46 × 10^-5 | .758 | 209 |
| 30 036 | 190 275 | 32 946 | 6.14 | 2.69 × 10^-5 | .760 | 212 |
| 30 038 | 187 921 | 32 560 | 6.70 | 2.91 × 10^-5 | .765 | 213 |
| 30 040 | 185 985 | 32 146 | 6.96 | 3.13 × 10^-5 | .771 | 214 |
| 30 044 | 183 379 | 31 280 | 7.25 | 3.44 × 10^-5 | .824 | 206 |
| 30 052 | 183 008 | 29 583 | 6.68 | 3.50 × 10^-5 | .907 | 175 |

### C.2 Project FIRE II 三段飛試起訖條件與總輻射計實測區間（NASA TM X-1402, pp. 14, 21, 25, 27, Fig. 1 p. 52）

| 資料段 | 鈹熱量計層／`r_n` (m) | 起訖時間 `t` (sec) | 高度 `h` (km) | 速度 `V` (km/sec) | `ρ_∞/ρ_std`（`ρ_std = 1.225 kg/m³`, p. 5） | 實測駐點輻射熱流 `q̇_r`（`0.2–4.0 μm`, W/cm²） |
| --- | --- | --- | --- | --- | --- | --- |
| First-Data-Period（p. 14） | Layer 1 / 0.935 | 1631.30 → 1636.47 | 83.75 → 69.80 | 11.37 → 11.30 | 8.52×10^-6 → 8.25×10^-5 | 繪於 Fig. 5（p. 57）；`t < 1634 s` 純非平衡，至 `1636 s` 平衡佔約 `70%` |
| Second-Data-Period（p. 21） | Layer 2 / 0.805 | 1642.47 → 1642.90 | 54.34 → 53.23 | 10.61 → 10.50 | 5.42×10^-4 → 6.18×10^-4 | 約 `325` 至 `335`（正文 p. 21 明文） |
| Third-Data-Period（pp. 25, 27） | Layer 3 / 0.702 | 1648.16 → 1648.50 | 41.80 → 41.19 | 8.20 → 7.96 | 2.54×10^-3 → 2.78×10^-3 | 約 `31` 至 `22`（正文 p. 27 明文） |

---

## search_log

- **#1 Tauber, M. E. & Sutton, K. (1991), "Stagnation-point radiative heating relations for Earth and Mars entries", *Journal of Spacecraft and Rockets* 28(1):40–42（DOI: `10.2514/3.26206`）**：
  1. **NASA NTRS API**：以 `Stagnation-point radiative heating relations for Earth and Mars entries` 查詢 `https://ntrs.nasa.gov/api/citations/search`，命中紀錄 `ID=19910048758`（`stiType: REPRINT`，`ISSN: 0022-4650`）；檢視 `https://ntrs.nasa.gov/api/citations/19910048758`，僅含書目與摘要，`downloads: []`，無公開全文 PDF。
  2. **AIAA ARC 官方頁**：以 `curl -sI -L "https://arc.aiaa.org/doi/pdf/10.2514/3.26206"` 測試，回傳 `HTTP/2 403`（AIAA 付費牆＋Cloudflare 驗證），無法取得公開全文。
  3. **OpenAlex API**：查詢 `https://api.openalex.org/works/https://doi.org/10.2514/3.26206`，回傳 `open_access.is_oa: false`、`oa_status: "closed"`、`any_repository_has_fulltext: false`、`pdf_url: null`。
  4. **Google 公開 PDF 與 Wayback / 學術庫搜尋**：分別以 `"Stagnation-point radiative heating relations for earth and Mars entries" filetype:pdf`、`"10.2514/3.26206" pdf`、`"4.736" "1.22" "Tauber" "Sutton" filetype:pdf`、`site:archive.org "Stagnation-point radiative heating relations for Earth and Mars entries"` 搜尋，均無任何機構典藏或公開存檔託管 JSR 28(1):40–42 原文 PDF。
  5. **結果與替代方案**：原文 JSR 28(1) PDF 標註為【找不到】；另於 NASA NTRS 取得 NASA Ames Research Center 官方技術備忘錄 `NASA TM-103954`（Lyne, Aug. 1992, NTRS `19930003532`），內含 Tauber & Sutton (1991) 完整方程（p. 23 Eq. 9）、常數表（Table 3, p. 77）、19 點地球速度函數表（Table 4, p. 78）與適用範圍（p. 24），並明確標註為 `secondary`（非一手）。

## 推導與類比說明
- **#2–#5（【類比】／`secondary`）**：Tauber & Sutton (1991) JSR 28(1):40–42 原文 PDF 因受 AIAA 付費牆保護無法取得一手（見 #1 `search_log`），故改採 NASA Ames Research Center 官方技術備忘錄 `NASA TM-103954`（Lyne, Aug. 1992, NTRS `19930003532`）對 Ref. 55（Tauber & Sutton 1991）之完整二手轉錄（含 Eq. 9、Table 3、Table 4 與適用範圍）。依 `PROMPT.md` 規定，二手轉錄不可標為 `一手`，因此比照專案慣例標註為 `【類比】`、`來源等級` 為 `secondary`。本交付檔不含【推導】項目；其餘 17 筆（#6–#22）均直接由 NASA NTRS 官方 PDF 一手原文與 350 DPI 影像目視轉錄。

## 給製作端的建議
1. **單位換算注意**：Tauber–Sutton（TM-103954）輸出 `q_r` 單位為 `W/cm²`；Sutton & Hartung (1990)（TM-102652）輸出 `Q_r` 單位為 `MW/m²`（`1 MW/m² = 100 W/cm²`）；Apollo 4（TM X-58091）之 Fig. 21 為 `Btu/ft²-sec`、Fig. 22 為輻射強度 `W/cm²-sr`；FIRE II（TM X-1402）為 `W/cm²`。C108 實作與驗證測試務必統一單位並顯式標註。
2. **Sutton & Hartung (1990) 內插自變數**：原文 p. 2 明言應以自由流密度 `ρ_∞` (kg/m³) 而非高度進行內插（`For interpolation, the freestream density ρ_∞ (kg/m^3), not the altitude, should be used as the independent variable.`）。另 Table 1 (`V = 12 km/s, R_n = 10 m`) 出現 `Q_r = 1.171E+03` 略低於 `R_n = 5 m` 之 `1.215E+03`，係原文強輻射冷卻／網格效應之原始表值，屬正版數據非轉錄錯誤。
3. **Tauber–Sutton 速度適用下限**：適用範圍始於 `10 km/s`（`f_E(V)` 表最低至 `9.0 km/s`），針對低於適用下限 `10 km/s` 或表列下界 `9.0 km/s` 的近地軌道再入已落在關聯式下界之外，C108 模組應依規格於表外／範圍外明確回報或處理，不可無警告外插。
4. **飛試驗證之波段差異**：Apollo 4（CA3363K）與 FIRE II 總輻射計皆使用石英窗，僅量測 `λ > 0.2 μm`（可見光＋紅外線，FIRE II 為 `0.2–4.0 μm`），不包含真空紫外（`λ < 0.2 μm`）分量；而 TM-102652 與 Tauber–Sutton 給出的是全波段平衡輻射（含 VUV）。以飛試資料做 C108 驗證比對時須計入波段差異（Apollo 4 原文 p. 8 指出石英窗波段約佔總輻射加熱之半；FIRE II p. 22 表列 `λ > 0.2 μm` 約佔 Allen 理論總輻射之 `60%`）。

## 審查回覆
（待監督審查後填寫。）
