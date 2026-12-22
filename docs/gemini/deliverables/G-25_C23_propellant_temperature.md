# G-25：C23、C57、C61 Starship 推進劑過冷入口溫度

派工日期：2026-12-19　完成日期：2026-12-19

## 摘要

共 8 筆：找到一手 4 筆（皆為定性確認或相對沸點之密度提升百分比，不含精確入口溫度），非正規 1 筆，類比 1 筆，推導 0 筆，找不到 2 筆（Starship / Raptor 過冷液氧與液態甲烷之精確加注／入口溫度均未公開）。

## 結果

| # | 參數（repo 內路徑） | 構型 | 數值 | 單位 | 標註 | 來源等級 | 引用（標題、單位、日期、網址） | 頁碼／時間戳 | 原文摘錄 | 存取日期 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | `data/vehicle.yaml` → `raptor.family.propellant_inlet_temperature_ox`（Starship / Raptor 過冷液氧 LOX 精確加注／入口溫度） | Starship / Super Heavy（Block 1 / Block 2 / V3；Raptor 1 / 2 / 3） | — | K | 【找不到】 | — | 見 `search_log`（SpaceX 官網與歷史簡報、FAA 2022–2026 四份環評與 2019 Appendix G、NASA 2019 LC-39A EA、NASA NTRS 20250003325、DLR IAC-18-D2.4.4 均未公開精確數值） | — | — | 2026-12-19 |
| 2 | `data/vehicle.yaml` → `raptor.family.propellant_inlet_temperature_fuel`（Starship / Raptor 過冷液態甲烷 LCH4 精確加注／入口溫度） | Starship / Super Heavy（Block 1 / Block 2 / V3；Raptor 1 / 2 / 3） | — | K | 【找不到】 | — | 見 `search_log`（同 #1，SpaceX 與聯邦監管文件均未公開精確數值） | — | — | 2026-12-19 |
| 3 | `data/vehicle.yaml` → `raptor.family.propellant_inlet_temperature_ox` & `raptor.family.propellant_inlet_temperature_fuel`（官方定性確認使用過冷液態甲烷與液氧） | Starship / Super Heavy（V3，官網現行規格頁） | 定性（sub-cooled CH4 / LOX；未給溫度） | — | 一手 | primary | *Starship*, SpaceX, 2026, https://www.spacex.com/vehicles/starship | Super Heavy 段落 | "Powered by 33 Raptor engines using sub-cooled liquid methane (CH4) and liquid oxygen (LOX), Super Heavy is designed to be fully reusable by returning back to the launch site to be caught by the launch tower and then rapidly reused." | 2026-12-19 |
| 4 | `data/vehicle.yaml` → `raptor.family.propellant_inlet_temperature_ox` & `raptor.family.propellant_inlet_temperature_fuel`（BFR 過冷液態甲烷與液氧相較沸點之密度提升幅度） | BFR（2017 IAC 構型，Starship 前身；早期 Raptor） | 10–12 | %（相對沸點密度增幅） | 一手 | primary | *Making Life Multiplanetary (Abridged Transcript)*, Elon Musk / SpaceX, 2017-09-28, https://newspaceeconomy.ca/wp-content/uploads/2023/03/making_life_multiplanetary_transcript_2017.pdf （原發佈於 spacex.com/mars，頁尾標註 `© SpaceX 2017`） | p. 5（BFR MAIN BODY） | "In the center body of the vehicle, this is where the propellant is located—sub-cooled methane and oxygen. As you chill the methane and oxygen below its liquid point you get a fairly meaningful density increase. You get on the order of 10 to 12 percent density increase, which makes quite a big difference for the propellant load." | 2026-12-19 |
| 5 | `data/vehicle.yaml` → `raptor.family.propellant_inlet_temperature_ox` & `raptor.family.propellant_inlet_temperature_fuel`（ITS / 早期 Raptor 過冷至接近凝固點與密度提升幅度） | ITS（2016 IAC 構型，Starship 早期前身；早期 Raptor） | 10–12 | %（相對沸點密度增幅） | 一手 | primary | *Making Humans a Multi-Planetary Species*, Elon Musk, *New Space* Vol. 5 No. 2, 2017-06, DOI: https://doi.org/10.1089/space.2017.29009.emu （全文副本：http://nalfl.com/wp-content/uploads/2017/06/Musk-space.2017.29009.emu_.pdf ） | p. 52 (PDF p. 7) Fig. 10；p. 53 (PDF p. 8) | "We subcool the oxygen and methane to densify it. Compared with when used close to their boiling points in most rockets, in our case, we load the propellants close to their freezing point. That can result in a density improvement of around 10%–12%, which makes an enormous difference in the actual result of the rocket." | 2026-12-19 |
| 6 | `data/vehicle.yaml` → `raptor.family.propellant_inlet_temperature_fuel`（LC-39A 甲烷儲槽場以液態氮 LN2 冷卻甲烷之地面設施記載） | Starship / Super Heavy（LC-39A 地面推進劑場，2019 規劃） | 定性（約 1.5 × 10⁶ kg LN2 用於冷卻甲烷；未給目標溫度） | kg（LN2 儲量） | 一手 | primary | *Final Environmental Assessment for the SpaceX Starship and Super Heavy Launch Vehicle at Kennedy Space Center*, NASA, 2019-09-19, https://netspublic.grc.nasa.gov/main/20190919_Final_EA_SpaceX_Starship.pdf | §2, p. 11 (PDF p. 30) | "The new methane farm would accommodate a total capacity of approximately 2 million kg. Approximately 1.5 million kg of liquid nitrogen would also be stored in the methane farm. The liquid nitrogen is a cryogenic and would be used to cool the methane." | 2026-12-19 |
| 7 | `data/vehicle.yaml` → `raptor.family.propellant_inlet_temperature_ox` & `raptor.family.propellant_inlet_temperature_fuel`（Raptor 1 試車「warm propellant」對比「deep cryo」之推力／室壓預期增幅） | Raptor 1 開發型（2019-02 McGregor 地面試車） | 10–20 | %（推力／室壓增幅） | 【非正規】 | unofficial | Elon Musk (`@elonmusk`) X 貼文, 2019-02-07, https://x.com/elonmusk/status/1093424663269523456 （經 `publish.twitter.com/oembed` 驗證原文） | 貼文全文（2019-02-07） | "Design requires at least 170 metric tons of force. Engine reached 172 mT & 257 bar chamber pressure with warm propellant, which means 10% to 20% more with deep cryo." | 2026-12-19 |
| 8 | `data/vehicle.yaml` → `raptor.family.propellant_inlet_temperature_ox`（SpaceX 同廠 Falcon 9 過冷液氧操作溫度類比） | Falcon 9 Full Thrust（SpaceX 既有過冷 LOX 運載火箭，非 Starship / Raptor 實機值） | −340 °F（換算 66.48 K / −206.67 °C） | °F（K） | 【類比】 | unofficial | Elon Musk (`@elonmusk`) X 貼文, 2015-12-18, https://x.com/elonmusk/status/677663227271118848 （經 `publish.twitter.com/oembed` 驗證原文） | 貼文全文（2015-12-18） | "@PaigeANjax -340 F in this case. Deep cryo increases density and amplifies rocket performance. First time anyone has gone this low for O2." | 2026-12-19 |

## search_log

- **#1、#2（Starship / Raptor 過冷 LOX 與 LCH4 精確入口／加注溫度，【找不到】）**：2026-12-19 針對 SpaceX 官方、聯邦監管文件與技術文獻執行全面檢索並下載全文核對，結果如下：
  1. **SpaceX 官方網站與簡報**：讀取 `https://www.spacex.com/vehicles/starship` 與 `https://www.spacex.com/updates`（2026-12-19），僅於 Super Heavy 段落定性記載 `sub-cooled liquid methane (CH4) and liquid oxygen (LOX)`（見 #3），未列任何溫度或密度值。下載並全文檢索 Elon Musk 2017 年 *Making Life Multiplanetary* 官方摘要逐字稿（11 頁，見 #4）與 2017 年 *New Space* 論文（16 頁，見 #5），僅記載 `close to their freezing point` 與 `10%–12%` 密度提升，未給具體溫度。SpaceX *Starship Users Guide* v1.0（2020）網址 `spacex.com/media/starship_users_guide_v1.pdf` 已回傳 HTML 重導向頁（且 G-04 #19 已確認該指南 p. 1 僅定性記載 `sub-cooled methane and oxygen`）。
  2. **FAA 環評與附錄全文檢索**：下載並以 `pdftotext` 全文檢索以下五份官方 PDF（關鍵字：`subcool`, `sub-cool`, `subcooler`, `densif`, `deep cryo`, `freezing`, `temperature`, `kelvin`, `LN2`, `liquid nitrogen`）：
     - FAA 2022 Boca Chica *Final PEA*（`PEA_for_SpaceX_Starship_Super_Heavy_at_Boca_Chica_FINAL.pdf`，184 頁）：僅列出地上儲槽儲存 LOX、LCH4、LN2（p. 25, 43, 170–171），**0 筆**提及 subcooling、subcooler 或推進劑溫度／密度。
     - FAA 2025-04 Boca Chica *Final Tiered EA*（`faa.gov/media/94346`，91 頁）：僅於 p. 68 提及 LOX、methane、liquid nitrogen 槽車運輸量，**0 筆**提及過冷溫度或密度。
     - FAA 2026-01 *Starship-Super Heavy LC-39A Final EIS Volume I*（`SpaceX-SSH-LC-39A-Final-EIS-Volume-I.pdf`，445 頁）：詳述 LOX Farm、Methane Farm、LN2 Farm、ASU 與液化廠主熱交換器（PDF p. 27, 29–30, 89–90, 111–112），**0 筆**提及過冷溫度、subcooler 目標溫度或推進劑密度。
     - FAA 2026-02 Boca Chica *Final Tiered EA (Additional Launch Trajectories and Starship RTLS)*（33 頁）：**0 筆**相關記載。
     - FAA Draft PEA Appendix G（Sierra Engineering 2019-06 *Exhaust Plume Calculations for SpaceX Raptor Booster Engine*，11 頁）：僅給出噴嘴出口羽流溫度分佈與混合比 `3.60`、室壓 `3669.5 psia`，未記載推進劑入口溫度。
  3. **NASA 環評與 NTRS 報告全文檢索**：
     - NASA 2019-09-19 *Final EA for SpaceX Starship and Super Heavy at KSC*（261 頁）：§2 p. 11（PDF p. 30）明確記載甲烷場儲存約 150 萬 kg 液態氮用於冷卻甲烷（見 #6），但未公開過冷目標溫度。
     - NASA NTRS `20250003325`（Hauser et al., 2025-05, *Modeling and Validation of Two-Phase Flow Dynamics in Low-Gravity*，Starship IFT-3 軌道 LOX 轉移報告，21 頁）：全文以歸一化座標與定性描述 `subcooled`／`saturated` 呈現，未揭露 Starship 實測絕對溫度。
  4. **獨立航太機構建模文獻交叉查證**：下載並全文檢索德國航太中心（DLR）兩篇論文：`IAC-18-D2.4.4`（*Assessment of Multiple Mission Reusable Launch Vehicles*, 2018，p. 4）明確佐證 SpaceX 未公開目標溫度（原文：`"While Elon Musk is mentioning 'deep cryo' cooled propellants [1], he is not specific on the average target fluid temperature inside the tanks. As the storage temperatures are unknown, the lowest possible temperatures very close to the respective freezing points were assumed in the DLR simulation..."`）；DLR 2025 年 CEAS 論文（`s12567-025-00625-8.pdf`，25 頁）亦未引用任何 SpaceX 官方過冷溫度。
  5. **公開網路與直播／訪談檢索**：檢索關鍵字 `"Starship" "subcooled" OR "sub-cooled" "methane" "oxygen" temperature OR kelvin OR fahrenheit OR celsius`、`"Starship" webcast "subcooled" OR "sub-cooled" "degrees" OR "kelvin" OR "fahrenheit"`、`"Everyday Astronaut" "Elon Musk" "subcooled" OR "liquid nitrogen" methane oxygen temperature`、`"Starbase" "subcooler" "LOX" OR "methane" "FAA" OR "SpaceX"`；結果均僅見一般沸點常識、非官方社群推估或地面過冷器定性說明，未見 SpaceX 官方直播口述、新聞稿或訪談公開 Starship / Raptor 實機過冷溫度。

- **#7（Elon Musk 2019-02-07 X 貼文「10% to 20% more with deep cryo」，【非正規】）**：查證 SpaceX 官方文件無 Raptor 過冷對推力／室壓增益之量化公開數據，改由社群存檔回溯至 Elon Musk 個人 X 帳號貼文 `1093424663269523456`，並經 `https://publish.twitter.com/oembed?url=https://twitter.com/elonmusk/status/1093424663269523456` 確認原文與日期。屬個人社群貼文（`unofficial`），且僅為早期 Raptor 1 開發試車之性能增幅估計，未提供具體入口溫度。

## 推導與類比說明

- **#8（SpaceX Falcon 9 Full Thrust 過冷 LOX 溫度 `−340 °F` = `66.48 K`，【類比】）**：
  - **參考系統**：SpaceX **Falcon 9 Full Thrust**（LOX / RP-1，Merlin 1D 引擎）。原始來源為 Elon Musk 於 2015-12-18 個人 X 貼文（`https://x.com/elonmusk/status/677663227271118848`，經 `publish.twitter.com/oembed` 驗證原文），故來源等級標為 `unofficial`。
  - **單位換算**：依標準溫標換算公式 \(T\,[\text{K}] = (T\,[^\circ\text{F}] + 459.67) \times \frac{5}{9}\)，將 `−340 °F` 換算為 `66.48 K`（`−206.67 °C`）。
  - **相似性理由**：同為 SpaceX 自主設計並投入常態化發射操作之深過冷（deep cryo）液氧增密技術；SpaceX 隨後於 BFR / Starship 延續相同過冷液氧工程路線（亦為 DLR `IAC-18-D2.4.4` p. 4 與 p. 6 建模所引用之同廠經驗基礎）。本筆為 SpaceX 內部系統類比，與 G-04 #20 所交之 NASA GRC X-33 RLV 類比（`66.67 K` / `120 °R`）來源完全獨立且不重複；兩者相差僅 `0.19 K`，互相印證深過冷液氧操作溫區落於約 `66.5–66.7 K`。
  - **限制**：Falcon 9 燃料為 RP-1，無液態甲烷（LCH4）對應值，且 Starship / Super Heavy 並未公開其 LOX 過冷設定點是否與 Falcon 9 完全一致。

## 給製作端的建議

1. **維持 G-04 的 NASA GRC 過冷類比值（`66.67 K` LOX / `92.5 K` LCH4），並以本件補齊 Starship / Raptor 專屬 `search_log`**：本次已針對 SpaceX 官網與歷史簡報（#3–#5）、FAA 2022–2026 全系列 Starbase／LC-39A 環評與 Appendix G、NASA 2019 LC-39A EA（#6）及 NASA NTRS 20250003325 完成全文查核，確認 **Starship / Raptor 本身的精確過冷 LOX 與 LCH4 入口溫度確實未公開**（#1、#2）。建議在 `data/vehicle.yaml` 的 `raptor.family.propellant_inlet_temperature_ox` 與 `raptor.family.propellant_inlet_temperature_fuel` 依裁定 19 與 G-04 #20/#21 升級為 NASA GRC 過冷類比（取代現行 1981 年常壓沸點類比 `90.0 K` / `112.0 K`）時，將本件 #1–#6 之查核紀錄納入 `search_log`，並加註：SpaceX 官方已確認使用過冷 CH4/LOX（#3）、目標較沸點增密約 `10%–12%`（#4、#5）並以 LN2 冷卻甲烷（#6），且 SpaceX 同廠 Falcon 9 過冷 LOX 操作溫度為 `−340 °F`（`66.48 K`，#8，非正規類比），與 G-04 之 NASA GRC X-33 類比（`66.67 K`）高度一致。
2. **對 C23 / C57 / C61 之影響**：`data/vehicle.yaml` 既已註記（引 `data/reports/subcooling_cstar.json`）在常壓沸點至三相點整段溫區內理想 `c*` 變化僅 `−0.20 %`，故採用 G-04 之過冷類比並附上本件完整 `search_log` 足以解除 C23 / C57 的依據缺口，同時滿足 C61 敏感度分析的物性邊界說明。

## 審查回覆

（尚無審查紀錄。）
