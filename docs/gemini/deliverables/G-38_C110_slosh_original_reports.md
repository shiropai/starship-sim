# G-38：C110 核對 SP-106 圖表轉引的原始晃動試驗報告

派工日期：2026-12-27　完成日期：2026-12-27

## 摘要
共 12 筆：找到一手 8 筆，未讀 2 筆，非正規 0 筆，類比 0 筆，推導 0 筆，找不到 2 筆。

## 結果

| # | 參數（repo 內路徑） | 構型 | 數值 | 單位 | 標註 | 來源等級 | 引用（標題、單位、日期、網址） | 頁碼／時間戳 | 原文摘錄 | 存取日期 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | `data/reference/slosh/sp106_table4_1.yaml`、`data/reference/slosh/sp106_fig4_2.yaml`（SP-106 Ref. 4.6：環形擋板阻尼比 $\gamma$ 與波幅比 $\bar z/R$ 原始表圖） | 圓柱儲箱＋環形擋板（$R = 15.1\text{ cm}$、$(h-d_s)/R = 2.11$、$C = 0.235$、水） | 未讀（原文無法取得） | — | 未讀 | — | J. P. O'Neill, *Final Report on an Experimental Investigation of Sloshing*, STL/TR-59-0000-09960, Space Technology Laboratories, Inc., March 1960, DDC AD-238107（嘗試存取 https://apps.dtic.mil/sti/citations/AD0238107 及 https://apps.dtic.mil/sti/tr/pdf/AD0238107.pdf 均回傳 HTTP 403；未取得封面／第 2 頁散布聲明與正文） | — | 未取得原文（見 search_log） | 2026-12-27 |
| 2 | `data/reference/slosh/sp106_fig2_22.yaml`（SP-106 Ref. 2.43／4.15：球底圓柱儲箱第一模態頻率參數 $\lambda_1$ 與液深 $h/a$ 原始試驗） | 球形底圓柱儲箱（未取得原文，SP-106 圖 2.22 未記載液體與尺寸） | 找不到 | — | 【找不到】 | — | G. N. Mikishev & N. Ya. Dorozhkin, *An Experimental Investigation of Free Oscillations of a Liquid in Containers*（俄文原題：*Izv. Akad. Nauk SSSR, Otd. Tekh. Nauk, Mekh. i Mashinostr.*, No. 4, pp. 48–53, July/Aug. 1961；D. Kana 英譯本, Southwest Research Institute, 30 June 1963） | — | 未找到可公開存取之俄文原文或 SwRI 英譯本全文（見 search_log） | 2026-12-27 |
| 3 | `data/reference/slosh/sp106_fig4_2.yaml`（`miles_equation` Eq. 4.16，SP-106 Ref. 4.2：Miles 環形擋板阻尼理論原始論文） | 圓柱儲箱＋平環形擋板（Miles 1958 理論推導） | 未讀（付費牆僅見摘要） | — | 未讀 | — | J. W. Miles, *Ring Damping of Free Surface Oscillations in a Circular Tank*, ASME *Journal of Applied Mechanics*, Vol. 25, No. 2, June 1958, pp. 274–276, https://asmedigitalcollection.asme.org/appliedmechanics/article/25/2/274/1111318/Ring-Damping-of-Free-Surface-Oscillations-in-a | 網頁摘要頁（PDF 需付費） | "A rough analysis of the effect of an annular ring on the sloshing oscillations of liquid in a cylindrical tank is carried out. The damping per cycle (logarithmic decrement) for moderate amplitudes is predicted as proportional to the square root of the amplitude and the three-halves power of the ring area. ... This content is only available via PDF." | 2026-12-27 |
| 4 | `data/reference/slosh/sp106_cylinder_theory.yaml`（`equivalent_depth_hemisphere` 註記引用 SP-106 p. 47, Ref. 2.12：錐底等效液深法則原始論文） | 錐底與平底圓柱儲箱比對（Abramson & Ransleben 1961） | 找不到 | — | 【找不到】 | — | H. N. Abramson & G. E. Ransleben, Jr., *Some Comparisons of Sloshing Behavior in Cylindrical Tanks With Flat and Conical Bottoms*, *ARS Journal*, Vol. 31, No. 4, April 1961, pp. 542–544 | — | 未找到可公開存取之原文 PDF（見 search_log） | 2026-12-27 |
| 5 | `data/reference/slosh/`（核對 SP-106 Ref. 4.13、Eq. 4.10a–b p. 110–111：光滑壁圓柱儲箱黏性阻尼經驗式與常數 $K$） | 平底直圓柱儲箱、無擋板、一階反對稱模態（12 in 與 36 in 壓克力筒） | $K = 5.23$；完整式 $\delta = 5.23\nu^{1/2}R^{-3/4}g^{-1/4}[1+2(1-h/R)\text{csch}(3.68h/R)][\tanh^{-1/4}(1.84h/R)]$（SP-106 Eq. 4.10a 漏印 $\tanh$ 的 $-1/4$ 次方） | 無因次 | 一手 | primary | D. G. Stephens, H. W. Leonard, & T. W. Perry, Jr., *Investigation of the Damping of Liquids in Right-Circular Cylindrical Tanks, Including the Effects of a Time-Variant Liquid Depth*, NASA TN D-1367, Langley Research Center, July 1962, NTRS 19620004069（封面／第 2 頁無散布限制，公開發行）, https://ntrs.nasa.gov/api/citations/19620004069/downloads/19620004069.pdf | 報告 p. 1（PDF p. 3）、p. 14 Eq. (14)（PDF p. 16） | "However, the constant K was experimentally found in this investigation to have the value 5.23, which is 50 percent higher than the theoretically predicted value."；"the damping of the fundamental antisymmetric mode of liquids contained in upright circular cylinders is specified by δ = 5.23 ν^{1/2} R^{-3/4} g^{-1/4} [1 + 2(1 - h/R) csch(3.68 h/R)] [tanh^{-1/4}(1.84 h/R)]" | 2026-12-27 |
| 6 | `data/reference/slosh/`（核對 SP-106 Ref. 4.13、Fig. 4.6：12 in 圓柱儲箱水晃動自然頻率與對數衰減率） | 平底直圓柱儲箱（內徑 $12.0\text{ in}$、$R = 6.0\text{ in}$、高 $52.0\text{ in}$、壓克力壁、水、$h/R \ge 1.33$） | $f = 1.73$；$\delta = 0.0128$（1.0 in 排液孔） | cps（Hz）；無因次（對數衰減率） | 一手 | primary | D. G. Stephens, H. W. Leonard, & T. W. Perry, Jr., *Investigation of the Damping of Liquids in Right-Circular Cylindrical Tanks, Including the Effects of a Time-Variant Liquid Depth*, NASA TN D-1367, July 1962, NTRS 19620004069, https://ntrs.nasa.gov/api/citations/19620004069/downloads/19620004069.pdf | 報告 p. 4（PDF p. 6）、p. 10–11（PDF p. 12–13）、Fig. 4(b) p. 24（PDF p. 26） | "The smaller tank, having an inside diameter of 12.0 inches and a height of 52.0 inches was constructed of 1/8-inch-thick plexiglass"；"The decay or damping of the free-surface oscillations (f = 1.73 cps) in the 12-inch-diameter cylinder are shown in figure 4"；Fig. 4(b) 標示 "δ = 0.0128"、"(b) Orifice diameter, 1.0 inch." | 2026-12-27 |
| 7 | `data/reference/slosh/`（核對 SP-106 Ref. 4.13、Fig. 4.6：36 in 圓柱儲箱水晃動自然頻率與對數衰減率） | 平底直圓柱儲箱（內徑 $36.0\text{ in}$、$R = 18.0\text{ in}$、高 $72.0\text{ in}$、壓克力壁、水、$0.44 < h/R < 3.3$） | $f = 0.999$；深液段 $\delta = 0.00375\text{–}0.00417$（三組初始波幅：0.5、1.0、1.5 in） | cps（Hz）；無因次（對數衰減率） | 一手 | primary | D. G. Stephens, H. W. Leonard, & T. W. Perry, Jr., *Investigation of the Damping of Liquids in Right-Circular Cylindrical Tanks, Including the Effects of a Time-Variant Liquid Depth*, NASA TN D-1367, July 1962, NTRS 19620004069, https://ntrs.nasa.gov/api/citations/19620004069/downloads/19620004069.pdf | 報告 p. 4（PDF p. 6）、p. 11（PDF p. 13）、Fig. 5 p. 28（PDF p. 30） | "The larger tank, having an inside diameter of 36.0 inches and a height of 72.0 inches, was constructed of 3/8-inch-thick plexiglass"；"for the 36-inch-diameter cylinder (f = 0.999 cps)"；Fig. 5 標示 "δ = 0.00417"、"δ = 0.00375"、"δ = 0.00390"、"(Orifice diameter, 3.5 inches; f = 0.999 cps.)" | 2026-12-27 |
| 8 | `data/reference/slosh/`（核對 SP-106 Ref. 4.13、Fig. 4.6 p. 111 表格與座標軸：9 組深液阻尼點原始條件與勘誤） | 直圓柱儲箱（$R = 0.125\text{–}5.0\text{ ft}$、SAE 10-W 油／煤油／水、$\nu = 1\times 10^{-5}\text{–}90\times 10^{-5}\text{ ft}^2/\text{s}$） | 9 點原始表（點 3 煤油 $R=0.5\text{ ft}$ 屬 TN D-1367 本身，SP-106 誤標為 `[4.4]`；點 9 $R=5.0\text{ ft}=152.4\text{ cm}$，SP-106 印 `152.5 cm`；SP-106 縱軸誤加 `× 10⁻²`） | $\text{ft}$；$\text{ft}^2/\text{s}$；無因次 | 一手 | primary | D. G. Stephens, H. W. Leonard, & T. W. Perry, Jr., *Investigation of the Damping of Liquids in Right-Circular Cylindrical Tanks, Including the Effects of a Time-Variant Liquid Depth*, NASA TN D-1367, July 1962（含 1963-12-27 勘誤頁）, NTRS 19620004069, https://ntrs.nasa.gov/api/citations/19620004069/downloads/19620004069.pdf | 勘誤頁（PDF p. 2）、報告 p. 13（PDF p. 15）、Fig. 6 p. 29（PDF p. 31） | "Points 1, 3, and 5 were obtained with SAE 10-W oil, kerosene, and water, respectively, in the 12-inch-diameter tank."；勘誤頁（Issued 12-27-63）："Page 30: Figure 7 is in error to the extent that its validity and usefulness is negated." | 2026-12-27 |
| 9 | `data/reference/slosh/`（核對 SP-106 Fig. 4.3 p. 110／Ref. 4.11 前身 SwRI 技術報告：平實心環形擋板阻尼比與 Miles 理論比對） | 剛壁直圓柱儲箱＋平實心環形擋板（$W/R = 0.157$、厚 $0.018\text{–}0.030\text{ in}$、$h = 2R$、$X_0/d = 0.00417$） | $d_s/R \ge 0.125$ 時實驗值與 Miles 理論吻合（$\gamma_s \approx 0.08$ 降至 $d_s/R \approx 0.37$ 之 $\approx 0.04$）；$0 < d_s/R < 0.125$ 實驗值高於 Miles（峰值 $\gamma_s \approx 0.168$）；$d_s/R = 0$ 時 $\gamma_s \approx 0.10$（低於 Miles $\approx 0.14$） | 無因次（阻尼比 $\gamma_s$） | 一手 | primary | L. R. Garza & H. N. Abramson, *Measurements of Liquid Damping Provided by Ring Baffles in Cylindrical Tanks*, NASA CR-52070（SwRI Technical Report No. 5, Contract NAS8-1555）, April 1963, NTRS 19630013631（封面／第 2 頁無散布限制，公開發行）, https://ntrs.nasa.gov/api/citations/19630013631/downloads/19630013631.pdf | 報告 p. 2（PDF p. 7）、p. 5（PDF p. 10）、Fig. 5（PDF p. 20） | "The ring baffles investigated were of relatively thin stock varying from 0.018\" to 0.030\" in thickness, the width to radius ratio being held fixed at W/R = 0.157."；"The experimental and theoretical damping values show close agreement for baffle locations well below the liquid free surface. For ring baffle depths less than ds/R = 0.125, however, the experimental values are considerably greater than those predicted by Miles' equation, except for the case where the ring baffle is located at the free surface (ds/R = 0)." | 2026-12-27 |
| 10 | `data/reference/slosh/`（核對 SP-106 Ref. 4.23、Fig. 4.23 p. 122：圓柱儲箱環形擋板 3D 試驗阻尼比驗證） | 直圓柱儲箱（直徑 $3\text{ ft}$、$a = 1.5\text{ ft}$、$\omega_n = 6.3\text{ rad/s}$；及 $8.75\text{ ft}$、$a = 4.38\text{ ft}$、$\omega_n = 3.6\text{ rad/s}$）＋實心／45°穿孔環形擋板 | 3 ft 箱 3 in 實心環（$w=0.25\text{ ft}$、$d=0.625\text{ ft}$、$2y_s=0.25\text{ ft}$）：$\zeta_\text{pred} = 0.027$、$\zeta_\text{pred}/\zeta_\text{meas} \approx 1.21$；8.75 ft 箱 45°穿孔環：$w=0.58\text{ ft}$、$d=0.25\text{ ft}$、$\zeta_\text{pred} = 0.16$、$\zeta_\text{pred}/\zeta_\text{meas} \approx 1.10$ | 無因次（阻尼比 $\zeta$） | 一手 | primary | H. A. Cole, Jr. & B. J. Gambucci, *Measured Two-Dimensional Damping Effectiveness of Fuel-Sloshing Baffles Applied to Ring Baffles in Cylindrical Tanks*, NASA TN D-694, Ames Research Center, February 1961, NTRS 20040008210（封面／第 2 頁無散布限制，公開發行）, https://ntrs.nasa.gov/api/citations/20040008210/downloads/20040008210.pdf | 報告 p. 13–14（PDF p. 14–15）、Fig. 12 p. 34（PDF p. 35） | "The tank diameters were 3 and 8.75 feet which correspond to natural frequencies of 6.3 and 3.6 radians per second, respectively."；"Then from equation (13) ζ = 0.13 and since the test tank had a measured 0.03 damping ratio due to tank formers, ζ_pred = 0.13 + 0.03 = 0.16"；"Then from equation (13) ζ_pred = 0.027." | 2026-12-27 |
| 11 | `data/reference/slosh/sp106_fig4_2.yaml`（核對 SP-106 Ref. 4.37、Eq. 4.16 p. 123 與 Figs. 4.24–4.26：Miles 環形擋板阻尼式係數與 Bauer 淺浸修正） | 圓柱儲箱＋平環形擋板（全浸沒 Miles 式與部分露出液面 Bauer 有效面積修正） | $\gamma_s = C e^{-4.6 d/a}\alpha^{3/2}\sqrt{\zeta_w/a}$，其中 $C = 2.83$、$\alpha = (w/a)(2 - w/a)$；確認 SP-106 Eq. (4.16) 係數無誤，且 SP-106 Fig. 4.2 上未解釋之 `0.080 sqrt(z/R)` 曲線亦非出自 Bauer 修正式 | 無因次 | 一手 | primary | H. F. Bauer, *The Damping Factor Provided by Flat Annular Ring Baffles for Free Fluid Surface Oscillations*, NASA TM X-50183 / MSFC MTP-AERO-62-81, Marshall Space Flight Center, November 13, 1962, NTRS 19630034299（封面／第 2 頁無散布限制，公開發行）, https://ntrs.nasa.gov/api/citations/19630034299/downloads/19630034299.pdf | 報告 p. 3 Eq. (1)（PDF p. 7）、p. 4 Eq. (2)–(3)（PDF p. 8） | "The damping ratio γ_s obtained for a single annular ring baffle fixed to the inner tank wall of a circular cylindrical tank was obtained [5] as γ_s = C e^{-4.6 d/a} α^{3/2} sqrt(ζ_w/a) ... The constant C is obtained from experimental drag measurements of flat plates in an oscillating fluid and has approximately the value 2.83." | 2026-12-27 |
| 12 | `data/reference/slosh/`（核對 SP-106 Ref. 2.45 p. 47，緊接 Fig. 2.22 下方引用之曲面儲箱頻率試驗） | 扁橢球儲箱（長軸 $6$、$13$、$26\text{ in}$；短長軸比 $0.5$、$0.75$、$1.0$；三種擺向、空箱至滿箱） | 實驗量測最低三至四階反對稱模態無因次自然頻率（具公開 NTRS 全文，可作為曲面底／橢球儲箱頻率一手驗證來源） | in；無因次 | 一手 | primary | H. W. Leonard & W. C. Walton, Jr., *An Investigation of the Natural Frequencies and Mode Shapes of Liquids in Oblate Spheroidal Tanks*, NASA TN D-904, Langley Research Center, June 1961, NTRS 19980227857（封面／第 2 頁無散布限制，公開發行）, https://ntrs.nasa.gov/api/citations/19980227857/downloads/19980227857.pdf | 報告 p. 1（PDF p. 3）、p. 2（PDF p. 4） | "Measured natural frequencies were obtained for the lowest three or four antisymmetric modes of oscillation as a function of the liquid depth for three orientations of each of several such tanks of different size and oblateness."；"for tanks having major axes of 6, 13, and 26 inches, ratios of minor to major axes of 0.5, 0.75, and 1.0, liquid depths ranging from empty to full" | 2026-12-27 |

## search_log

### #1：J. P. O'Neill (1960), STL/TR-59-0000-09960 / DDC AD-238107（標註：未讀）
- **2026-12-27｜DTIC 直接存取**（`curl -sI -L` 與瀏覽器擷取）：
  - `https://apps.dtic.mil/sti/citations/AD0238107` → HTTP 403（Azure WAF 拒絕存取，無法開啟）。
  - `https://apps.dtic.mil/sti/pdfs/AD0238107.pdf` → HTTP 403。
  - `https://apps.dtic.mil/sti/tr/pdf/AD0238107.pdf` → 無法開啟（存取受限）。
- **2026-12-27｜NASA NTRS API**（`https://ntrs.nasa.gov/api/citations/search`）：
  - 查詢字串 `O'Neill sloshing` → 0 筆。
  - 查詢字串 `59-0000-09960` → 0 筆。
  - 查詢字串 `AD-238107` → 0 筆。
- **2026-12-27｜Google Search**：
  - `site:apps.dtic.mil "AD0238107" OR "0238107" OR "238107" sloshing` → 0 筆。
  - `site:apps.dtic.mil "O'Neill" "Experimental Investigation of Sloshing"` → 0 筆。
  - `site:archive.org "AD0238107" OR "AD238107" OR "09960" sloshing` → 0 筆。
  - `site:osti.gov "O'Neill" "sloshing" OR "Mikishev" "Dorozhkin"` → 0 筆。
  - `"AD 238107" OR "AD238107" OR "AD-238107" worldcat OR hathitrust OR dtic` → 0 筆。
  - `"AD0238107" OR "AD-238107" OR "AD 238107" "O'Neill" sloshing` → 15 筆（均為 NASA SP-106 副本，無 O'Neill 原文）。
  - `"STL/TR-59-0000-09960" OR "59-0000-09960" sloshing` → 15 筆（Dodge 2000 更新版與現代 AIAA CFD 論文之二手引用，無原文）。
  - `"Final Report on an Experimental Investigation of Sloshing" "O'Neill"` → 15 筆（全為二手引用，無原文 PDF）。
  - `"Experimental Investigation of Sloshing" "Space Technology Laboratories" 1960` → 20 筆（全為 SP-106 與 Dodge 2000 二手引用）。
  - `"O'Neill" "0.235" "2.11" sloshing OR "ring"` → 11 筆（無相關結果）。
- **結論**：此報告有明確 DDC 登錄號 `AD-238107`，但 DTIC 網站全面回傳 HTTP 403 且各公開典藏庫無鏡像，未取得封面散布聲明與正文，故標註「未讀」。

### #2：G. N. Mikishev & N. Ya. Dorozhkin (1961) / D. Kana (1963) 英譯本（標註：【找不到】）
- **2026-12-27｜NASA NTRS API**（`https://ntrs.nasa.gov/api/citations/search`）：
  - 查詢字串 `Mikishev` → 1 筆（NTRS `19680028329`，非本篇，且無 PDF）。
  - 查詢字串 `Dorozhkin` → 0 筆。
- **2026-12-27｜Google Search**：
  - `site:ntrs.nasa.gov "Mikishev" "Dorozhkin"` → 0 筆。
  - `site:apps.dtic.mil "Mikishev" "Dorozhkin"` → 0 筆。
  - `site:osti.gov "O'Neill" "sloshing" OR "Mikishev" "Dorozhkin"` → 0 筆。
  - `"Микишев" "Дорожкин" "Экспериментальное исследование свободных колебаний жидкости"` → 0 筆。
  - `"Известия АН СССР" "Микишев" "Дорожкин" 1961` → 0 筆。
  - `"Микишев" "Дорожкин" 1961 "колебаний жидкости"` → 0 筆。
  - `"Eksperimental'noe issledovanie svobodnykh kolebanii zhidkosti" Mikishev` → 0 筆。
  - `"Mikishev" "Dorozhkin" "Free Oscillations of a Liquid in Containers"` → 15 筆（全為二手引用，無 1961 原文或 1963 英譯本）。
  - `"D. Kana" "Mikishev" "Southwest Research Institute" 1963` → 11 筆（全為 SP-106 與 Dodge 2000，無譯本全文）。
  - `"Mikishev" "Dorozhkin" "48-53" OR "48–53" 1961 pdf` → 11 筆（全為二手引用論文，無原文）。
  - `"Mikishev" "1961" "48-53" "hemispherical" OR "spherical bottom"` → 12 筆（全為二手引用，無原文）。
- **結論**：1961 年蘇聯期刊原文與 1963 年 SwRI D. Kana 英譯本在所有公開網路資料庫皆無可存取全文，故標註「【找不到】」。

### #3：J. W. Miles (1958), *J. Appl. Mech.* 25(2):274–276（標註：未讀）
- **2026-12-27｜Google Search**：
  - `"Miles" "Ring Damping of Free Surface Oscillations in a Circular Tank" 1958 pdf` → 11 筆；命中 ASME Digital Collection 官方頁面 `https://asmedigitalcollection.asme.org/appliedmechanics/article/25/2/274/1111318/Ring-Damping-of-Free-Surface-Oscillations-in-a`（僅公開摘要，標示 `"This content is only available via PDF"`，屬付費牆）。
  - `"Miles" "Ring Damping of Free Surface Oscillations" "Ramo-Wooldridge" OR "GM-TR" OR "AM"` → 23 筆（僅找到 1959 年 ASME Discussion 頁面與二手引用，未找到 Ramo-Wooldridge 原始技術報告之公開全文）。
- **結論**：僅見官方摘要頁且全文受付費牆限制，依規範標註「未讀」。

### #4：H. N. Abramson & G. E. Ransleben, Jr. (1961), *ARS J.* 31(4):542–544（標註：【找不到】）
- **2026-12-27｜Google Search**：
  - `"Some Comparisons of Sloshing Behavior in Cylindrical Tanks With Flat and Conical Bottoms" pdf` → 11 筆（全為 SP-106、Dodge 2000 與其他論文，無本篇原文 PDF）。
  - `"Abramson" "Ransleben" "Flat and Conical Bottoms" "Southwest Research Institute" OR "TR"` → 20 筆（全為二手引用，無原文或 SwRI TR 全文）。
- **結論**：未找到可公開存取之原文 PDF，標註「【找不到】」。

## 推導與類比說明
本次交付之 12 筆紀錄均為原始文獻直接核對（8 筆一手 primary NASA 報告、2 筆未讀、2 筆找不到），無【推導】或【類比】項目。

## 給製作端的建議

1. **NASA SP-106 Eq. (4.10a) 重大印刷錯誤（一手核對 NASA TN D-1367 發現）**：
   - NASA SP-106 p. 110（PDF p. 116）將 Stephens, Leonard, & Perry (1962)（Ref. 4.13，NASA TN D-1367）之光滑壁圓柱儲箱黏性阻尼公式印為 $\delta = K\nu^{1/2}R^{-3/4}g^{-1/4}\tanh(1.84 h/R)[1 + 2(1 - h/R)\text{csch}(3.68 h/R)]$，**遺漏了 $\tanh$ 上的 $-1/4$ 次方**。
   - 核對原始報告 NASA TN D-1367 Eq. (14)（報告 p. 14，PDF p. 16），正確公式為 $\delta = 5.23\nu^{1/2}R^{-3/4}g^{-1/4}[1 + 2(1 - h/R)\text{csch}(3.68 h/R)][\tanh^{-1/4}(1.84 h/R)]$。若在 C110 程式中實作光滑壁黏性阻尼，**切勿直接採用 SP-106 Eq. (4.10a)**（否則在淺液 $h/R \to 0$ 時阻尼會錯誤趨近於 0），應直接引用 NASA TN D-1367 Eq. (14)。
2. **NASA SP-106 Fig. 4.6（p. 111）與 NASA TN D-1367 Fig. 6（p. 29）三處差異**：
   - **出處誤植**：SP-106 Fig. 4.6 表格中 Data point 3（$R = 15.2\text{ cm}$、Kerosene）誤標為 `[4.4]`（Case & Parkinson 1957），但 TN D-1367 p. 13 原文明確指出 Point 1、3、5 皆為 TN D-1367（Ref. 4.13）本身在 12 in 圓柱箱所測。
   - **座標軸與係數誤標**：TN D-1367 Fig. 6 橫軸 $\nu^{1/2}R^{-3/4}g^{-1/4}$ 繪圖時實際已乘以 $10^2$ 卻未標註比例因子；SP-106 轉繪時反在縱軸誤加 `δ × 10⁻²` 並在曲線標為 `0.0523 × 10²`，造成閱讀混淆。實際無因次式即為 $\delta = 5.23\nu^{1/2}R^{-3/4}g^{-1/4}$。
   - **單位換算捨入**：TN D-1367 Fig. 6 Point 9 之 $R = 5.0\text{ ft}$（$= 152.4\text{ cm}$）在 SP-106 表格中印成 `152.5 cm`。另 TN D-1367 附 1963-12-27 勘誤頁宣告原報告 Fig. 7（感測器電路圖）作廢。
3. **`data/reference/slosh/` 現有兩份 `primary_cited_not_yet_read` 原始報告之處置建議**：
   - **O'Neill (1960) `AD-238107`（SP-106 Table 4.1 與 Fig. 4.2）**：DTIC 無法公開存取（HTTP 403），仍維持 `primary_cited_not_yet_read`（未讀）。註：SwRI 更新版手冊 F. T. Dodge (2000), *The New "Dynamic Behavior of Liquids in Moving Containers"*（`secondary`，https://www2.swri.org/www2/fluid-slosh/dodge-sp-106-update.pdf ，p. 32 Fig. 2.7）重繪 O'Neill 數據時標示的擋板浸沒深度為 `hs/R = 0.164, 0.252, 0.506`（與 SP-106 Table 4.1 的 `ds/R = 0.168, 0.253, 0.505` 有微幅差異），但 Dodge 2000 亦屬二手轉述，不能取代 O'Neill 原文。同時，已由一手 NASA TM X-50183（Bauer 1962，#11）確認 SP-106 Fig. 4.2 上未解釋的 `0.080 sqrt(z/R)` 曲線並非來自 Miles Eq. (4.16) 或 Bauer 修正式。建議 C110 環形擋板阻尼比驗證可補充採用本次已核對之一手公開 NASA 報告 **NASA CR-52070**（#9，直接驗證 SP-106 Fig. 4.3）與 **NASA TN D-694**（#10，3 ft 與 8.75 ft 圓柱箱環形擋板試驗）。
   - **Mikishev & Dorozhkin (1961)（SP-106 Fig. 2.22）**：1961 俄文原文與 1963 Kana 英譯本在公開網路均找不到。另附帶指出 SP-106 本身參考文獻頁碼不一致：Ref. 2.43（p. 67）印 `pp. 48-53`，Ref. 4.15（p. 141）誤印為 `pp. 48-83`；此外 SP-106 p. 110 雖有提及 Ref. 4.15 使用過直徑 `20 cm` 與 `51.8 cm` 兩種圓柱儲箱做表面張力阻尼試驗，但仍未說明 Fig. 2.22 球底試驗所使用的箱徑與液體，故 `sp106_fig2_22.yaml` 應維持 `primary_cited_not_yet_read`。

## 審查回覆
（尚無退回審查紀錄。）
