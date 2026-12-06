# G-03：C96 Starbase 發射台（Pad 1、Pad 2）WGS84 座標一手來源查證

派工日期：2026-12-05　完成日期：2026-12-06

## 摘要

共 6 筆（Starbase Pad 1／Launch Tower 1 經緯度 2 筆、Starbase TX Orbital Pad 2026 執照經緯度 2 筆、Starbase Pad 2／OLP-B 獨立經緯度 2 筆），找到一手 4 筆，非正規 0 筆，類比 0 筆，推導 0 筆，找不到 2 筆。

## 結果

| # | 參數（repo 內路徑） | 構型 | 數值 | 單位 | 標註 | 來源等級 | 引用（標題、單位、日期、網址） | 頁碼／時間戳 | 原文摘錄 | 存取日期 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | `data/vehicle.yaml` `launch_site.starbase_latitude` | Starbase Pad 1（OLP-A／Launch Tower 1，Flight 1–11 發射台） | `25.996097`（原文 `25°59' 45.95" N`，NAD83） | `deg` | 一手 | primary | *Notice of Proposed Construction or Alteration — Aeronautical Study Number 2021-ASW-4185-OE*（FAA Form 7460-1），U.S. Department of Transportation, Federal Aviation Administration (FAA) OE/AAA，核定日 2021-03-18（`03/18/2021 - DET`），`https://oeaaa.faa.gov/oeaaa/asn-display/asn-case-display-page.html?asn=2021-ASW-4185-OE` | Item 9（Latitude）& Item 21（Description of Proposal） | `"9. Latitude: 25°59' 45.95\" N"`；`"21. Description of Proposal: SpaceX is proposing a 469' tall launch tower with 10' lightning rod to lift its new rocket and booster on the launch mount, and to catch the super-heavy booster upon return from launch."` | 2026-12-06 |
| 2 | `data/vehicle.yaml` `launch_site.starbase_longitude` | Starbase Pad 1（OLP-A／Launch Tower 1，Flight 1–11 發射台） | `-97.154706`（原文 `97°9' 16.94" W`，NAD83） | `deg` | 一手 | primary | *Notice of Proposed Construction or Alteration — Aeronautical Study Number 2021-ASW-4185-OE*（FAA Form 7460-1），U.S. Department of Transportation, Federal Aviation Administration (FAA) OE/AAA，核定日 2021-03-18（`03/18/2021 - DET`），`https://oeaaa.faa.gov/oeaaa/asn-display/asn-case-display-page.html?asn=2021-ASW-4185-OE` | Item 10（Longitude）& Item 16–18（Elevation/Height） | `"10. Longitude: 97°9' 16.94\" W"`；`"16. Site Elevation (SE): 9 ft"`；`"17. Structure Height (AGL): 479 ft"` | 2026-12-06 |
| 3 | `data/vehicle.yaml` `launch_site.starbase_latitude`（軌道發射區通用點） | Starbase TX Orbital Pad（2026 年 Starship Orbital Return Demo／Flight 15 通訊執照，未區分 Pad 1／Pad 2） | `25.996667`（原文 `North 25 59 48`） | `deg` | 一手 | primary | *Experimental Licensing System (ELS) STA Filing 1174-EX-ST-2026*（Call Sign `WA8XDI`，申請日 2026-06-15，核准日 2026-07-29，有效 2026-07-29 至 2026-12-28）與 *1679-EX-ST-2026*（Call Sign `WA8XLZ`，Starship Flight 15，申請日 2026-08-25），Federal Communications Commission (FCC) OET ELS（經公開政府檔案索引 `fcc.report` 查驗：`https://fcc.report/ELS/space-exploration-technologies-corp-spacex/1174-EX-ST-2026`、`https://fcc.report/ELS/space-exploration-technologies-corp-spacex/1679-EX-ST-2026`；另 `1143-EX-ST-2026`、`1597-EX-ST-2026` 座標完全一致） | Sites 表（Location / Coordinates / Operating area）& Explanation 欄 | `"Location: Boca Chica, Texas \| Coordinates: North 25 59 48 West 97 9 18 \| Operating area: Starbase TX Orbital Pad; Starshi"`；`"This STA is necessary to authorize Starship Orbital Return Demo vehicle communications launching from Starbase TX."`（`1174-EX-ST-2026`） | 2026-12-06 |
| 4 | `data/vehicle.yaml` `launch_site.starbase_longitude`（軌道發射區通用點） | Starbase TX Orbital Pad（2026 年 Starship Orbital Return Demo／Flight 15 通訊執照，未區分 Pad 1／Pad 2） | `-97.155000`（原文 `West 97 9 18`） | `deg` | 一手 | primary | 同 #3：FCC OET ELS STA `1174-EX-ST-2026`（Call Sign `WA8XDI`，2026-07-29 核准）與 `1679-EX-ST-2026`（Call Sign `WA8XLZ`，Starship Flight 15），`https://fcc.report/ELS/space-exploration-technologies-corp-spacex/1174-EX-ST-2026`、`https://fcc.report/ELS/space-exploration-technologies-corp-spacex/1679-EX-ST-2026` | Sites 表（Location / Coordinates / Operating area）& Explanation 欄 | `"Location: Boca Chica, Texas \| Coordinates: North 25 59 48 West 97 9 18 \| Operating area: Starbase TX Orbital Pad; Starshi"`；`"This STA is necessary to authorize Starship Flight 15 vehicle communications launching from Starbase TX"`（`1679-EX-ST-2026`） | 2026-12-06 |
| 5 | Starbase Pad 2 獨立緯度（repo 目前無獨立欄位，僅共用 `launch_site.starbase_latitude`） | Starbase Pad 2（OLP-B／OLM-2／Tower 2，Flight 12–15 發射台） | — | `deg` | 【找不到】 | — | —（已查 FAA OE/AAA、FCC ELS 2026 年 Flight 12–15 申請、USACE `SWG-2013-00381`、TCEQ `WQ0005462000`、EPA ECHO/CAFO、FAA TFR `FDC 6/7129`、USCG Federal Register；均未公開列出 Pad 2 獨立點座標，詳見 `search_log`） | — | — | 2026-12-06 |
| 6 | Starbase Pad 2 獨立經度（repo 目前無獨立欄位，僅共用 `launch_site.starbase_longitude`） | Starbase Pad 2（OLP-B／OLM-2／Tower 2，Flight 12–15 發射台） | — | `deg` | 【找不到】 | — | —（同 #5，詳見 `search_log`） | — | — | 2026-12-06 |

---

## search_log

> **已排除不重查之文件**（依 `Gemini.md` 與 `data/vehicle.yaml` 既有紀錄）：FAA 2022 Final PEA 正文、其 Appendix B（KBR TN 20-02）及 FAA 2025/04 Tiered EA Appendix B 已確認不含發射台座標，本次不重複檢索。

### 項目 #5、#6：Starbase Pad 2（OLP-B / OLM-2 / Tower 2）獨立 WGS84 座標【找不到】

以下為本次針對 Starbase Pad 1 與 Pad 2 查核之全部官方一手登記庫、檢索關鍵字與結果：

1. **FAA Obstruction Evaluation / Airport Airspace Analysis (OE/AAA)**（`oeaaa.faa.gov`）
   - 關鍵字：`site:oeaaa.faa.gov "SpaceX" "brownsville" OR "Starbase" OR "Boca Chica"`、`site:oeaaa.faa.gov "25°59'" "97°09'"`、`site:oeaaa.faa.gov "launch tower" "SpaceX"`、`"2023-ASW-" OR "2024-ASW-" OR "2025-ASW-" "OE" "SpaceX" "Starbase" OR "Pad 2" OR "Tower 2"`、`"Determination of No Hazard to Air Navigation" "SpaceX" "479" OR "480" OR "490"`。
   - 結果：成功直接開啟並驗證 **Pad 1 / Launch Tower 1** 之官方 Form 7460-1 紀錄 `2021-ASW-4185-OE`（`25°59' 45.95" N, 97°9' 16.94" W`，塔高 479 ft AGL，2021-03-18 核定，見表列 #1、#2）。然而 `oeaaa.faa.gov` 屬於動態查詢系統，除已被外部連結索引之 `2021-ASW-4185-OE` 外，公開搜尋未能檢索出 Pad 2 / Tower 2 對應之 2023–2025 年 `ASW-*-OE` 案號，無法直接調閱 Tower 2 紀錄頁。

2. **FCC Experimental Licensing System (ELS)**（`apps.fcc.gov/els` 及其公開檔案索引 `fcc.report/ELS/space-exploration-technologies-corp-spacex/`）
   - 關鍵字：`"Space Exploration Technologies" "Boca Chica" "25-59-" OR "25° 59'" FCC ELS`、`"North 25 59" "West 97 9" "Space Exploration Technologies" site:fcc.report`、`"Starbase TX Orbital Pad" OR "Pad 2" OR "Pad B" OR "OLP" site:fcc.report/ELS/space-exploration-technologies-corp-spacex`、`site:apps.fcc.gov "1174-EX-ST-2026" OR "1679-EX-ST-2026"`。
   - 結果：直接瀏覽並核對多份 2026 年 Starship 軌道任務 STA 執照申請（`1174-EX-ST-2026` Call Sign `WA8XDI`、`1679-EX-ST-2026` Call Sign `WA8XLZ` 用於 Flight 15、`1143-EX-ST-2026` Call Sign `WV9XYG`、`1597-EX-ST-2026` Call Sign `WA8XHK`）。所有 2026 年軌道任務申請（包含實際自 Pad 2 發射之 Flight 15）均填報同一組整數角秒座標 **`North 25 59 48, West 97 9 18`**（`25.996667° N, -97.155000° W`，操作區標註為 `Starbase TX Orbital Pad; Starshi`），**未依 Pad 1 與 Pad 2 分列不同天線座標**。（另早期 2019–2021 年亞軌道測試執照如 `1631-EX-ST-2019`、`0150-EX-ST-2020`、`1401-EX-ST-2020`、`0748-EX-ST-2021` 填報 `North 25 59 50, West 97 9 25`，為早期亞軌道測試台位置；`1287-EX-ST-2021` 之 `North 25 59 27, West 97 10 55` 位於西側生產區。）

3. **U.S. Army Corps of Engineers (USACE) Galveston District Section 10/404 Permit Public Notice**（`swg.usace.army.mil`）
   - 關鍵字：`"SWG-2013-00381" OR "SWG-2023" OR "SWG-2024" "SpaceX" "Boca Chica" OR "Starbase" "25." OR "25°"`。
   - 結果：直接開啟並核對 **Public Notice `SWG-2013-00381`**（核發日 `4 March 2021`，`https://www.swg.usace.army.mil/Portals/26/docs/regulatory/PN%20March/PN_201300381.pdf?ver=6MX8YmX4FM43lVrgFQ7WgA%3D%3D`）。Page 1 列出垂直發射場（Vertical Launch Facility）全場代表座標：`"LATITUDE & LONGITUDE (NAD 83): Latitude: 25.996 North; Longitude: -97.154 West"`（精度 0.001° ≈ 111 m，與 FAA `2021-ASW-4185-OE` 相距 71.3 m），但屬場址層級，未區分 Pad 1 與 Pad 2。

4. **Texas Commission on Environmental Quality (TCEQ) TPDES Permit `WQ0005462000`（EPA ID `TX0146251`，Regulated Entity `RN111606745`）**（`tceq.texas.gov`）
   - 關鍵字：`"WQ0005462000" site:tceq.texas.gov`、`"2024-1821-iwd" site:tceq.texas.gov`、`"WQ0005462000" "Outfall 001" "Outfall 002" "latitude" OR "25°"`、`"RN111606745" OR "TX0146251" "25." OR "25°"`。
   - 結果：直接開啟 `wq0005462000-spaceexplorationtechnologiescorp-starbaselaunchpadsite-cameron-tpdes-adminpackage-corrected2-081424.pdf`（NORI 核發日 `July 8, 2024`）。Page 3 提供官方地圖連結 `https://gisweb.tceq.texas.gov/LocationMapper/?marker=-97.156388,25.996944&level=18`（`25.996944° N, -97.156388° W`，距 FAA Tower 1 約 192.7 m），惟公文內文明確聲明：`"This link to an electronic map of the site or facility's general location is provided as a public courtesy and not part of the application or notice. For the exact location, refer to the application."` 該 PDF 後段附件（Core Data Form 與 Technical Report 中 Outfall 001／002 精確座標）因檔案過大於網頁擷取時截斷，且 TCEQ 議程備檔（Docket `2024-1821-IWD`）中僅 `index.pdf` 與 `picr.pdf` 被公開索引，未見可公開檢索之 Draft Permit 座標頁。

5. **EPA ECHO / Enforcement CAFO**（`echo.epa.gov`、`epa.gov`）
   - 關鍵字：`site:echo.epa.gov "TX0146251" OR "STARBASE LAUNCH PAD"`、`"TX0146251" OR "WQ0005462000" "Outfall" OR "Latitude" OR "Longitude"`。
   - 結果：`echo.epa.gov` 搜尋無索引結果；EPA CAFO（Docket `CWA-06-2024-1768`，2024-09-06）無法經瀏覽工具直接下載，搜尋摘錄僅含裁罰金額與許可案號，未含發射台座標。

6. **FAA Airspace Notices / Graphic TFRs / NOTAMs**（`tfr.faa.gov`）
   - 關鍵字：`"tfr.faa.gov" OR "NOTAM" "Boca Chica" OR "Starbase" "2559" OR "25°59"`、`"6/7129" OR "6/7130" "STARBASE"`。
   - 結果：直接開啟 Starship Flight 15 之官方 FAA TFR **`FDC 6/7129`**（核發日 `November 11, 2026 at 1650 UTC`，`https://tfr.faa.gov/tfr3/?page=detail_6_7129`）。該 TFR 僅列出 6 頂點禁航空域多邊形（`25°56'00"N 97°10'00"W` 至 `26°06'00"N 96°55'00"W` 等，涵蓋整個 Starbase 沿岸與外海），**不包含發射台中心點座標**。

7. **U.S. Coast Guard (USCG) Safety Zone / Federal Register**（`federalregister.gov`、`navcen.uscg.gov`）
   - 關鍵字：`"Boca Chica" "SpaceX" "Safety Zone" "25°" "97°" site:federalregister.gov OR site:navcen.uscg.gov`。
   - 結果：查得 33 CFR 165 暫時安全區規則（如 `91 FR 58377` / `USCG-2026-1159`，2026-09-15；`91 FR 2708` / `USCG-2025-1125`，2026-01-22），惟其座標 `25°57'09.0" N, 97°14'50.0" W` 係 **Massey's 測試場（Rio Grande River 旁）**，非 Starbase 軌道發射台（Pad 1 / Pad 2）。

8. **FAA 2014 Final EIS（SpaceX Texas Launch Site）**（`faa.gov`）
   - 關鍵字：`"SpaceX Texas Launch Site" "25°" "97°" OR "25.99" site:faa.gov`。
   - 結果：2014 FEIS Vol. I 僅就原始 Falcon 9／Falcon Heavy 單一發射場址作環境評估，不涵蓋 2021 年後興建之 Starship Pad 1／Pad 2。

---

## 推導與類比說明

本次結果均無【類比】項目。表列 #1–#4 之十進位度數係由一手官方文件之度分秒（DMS）直接換算，公式為 $\text{deg} = \pm\left(D + \frac{M}{60} + \frac{S}{3600}\right)$：

- **#1、#2（FAA OE/AAA `2021-ASW-4185-OE`，Pad 1 / Launch Tower 1）**：
  - 緯度：$25 + \frac{59}{60} + \frac{45.95}{3600} = 25.9960972\dots^\circ \approx 25.996097^\circ\text{ N}$
  - 經度：$-\left(97 + \frac{9}{60} + \frac{16.94}{3600}\right) = -97.1547055\dots^\circ \approx -97.154706^\circ\text{ W}$
  - **大地基準註記**：FAA Form 7460-1 採用 **NAD83** 基準。在德州南部地區，NAD83 與 WGS84 之水平偏移約 1–2 m（$< 0.00002^\circ$），遠小於發射塔中心至 OLM-1 發射座中心之水平距離（約 20–30 m，約 $0.0002^\circ$），對軌道與上升段模擬可完全視為等價。
- **#3、#4（FCC ELS `1174-EX-ST-2026` / `1679-EX-ST-2026`，Starbase TX Orbital Pad）**：
  - 緯度：$25 + \frac{59}{60} + \frac{48}{3600} = 25.9966667\dots^\circ \approx 25.996667^\circ\text{ N}$
  - 經度：$-\left(97 + \frac{9}{60} + \frac{18}{3600}\right) = -97.155000^\circ\text{ W}$
  - 整數角秒解析度約 31 m（緯度）× 28 m（經度），距 FAA Tower 1（#1、#2）之球面距離為 **69.8 m**。

---

## 給製作端的建議

1. **`data/vehicle.yaml` 應將 `launch_site.starbase_latitude` 與 `starbase_longitude` 升級為 `status: sourced`**：
   - Repo 現值為 `25.997, -97.157`（`status: unofficial`，取自 Wikipedia `SpaceX Starbase` rev. 1389610862），與真實發射台位置相距約 **250.3 m**（偏西北西）。另查現行 Wikipedia `SpaceX Starbase` 條目資訊框已改為生產區座標 `25°59′15″N 97°11′11″W`（距發射台近 3 km），更不宜作為發射台依據。
   - **建議優先採用 FAA OE/AAA `2021-ASW-4185-OE`（`25.996097, -97.154706`）** 作為 `launch_site.starbase_latitude` 與 `launch_site.starbase_longitude` 之主要一手來源：
     - 係直接取自 `.gov` 聯邦政府網域（`oeaaa.faa.gov`）之原始施工核定紀錄，精確至 0.01 角秒（約 0.3 m），且明確指向 479 ft 之軌道發射／捕捉塔（Pad 1 / OLP-A）；
     - 同時可於 `sources` 併列 **FCC ELS `1174-EX-ST-2026` / `1679-EX-ST-2026`**（`25.996667, -97.155000`，距 FAA 僅 69.8 m）與 **USACE `SWG-2013-00381`**（`25.996, -97.154`，距 FAA 僅 71.3 m）作為多機構獨立交叉驗證。
   - 另可參考 G-01 交付檔收錄之 SpaceX *Starship Users Guide* Rev. 1.0（2020-03，`25.9971° N, -97.1554° W`），與上述三份聯邦機構一手來源全部集中在 130 m 範圍內：

   | 一手來源 | 文件編號／日期 | 緯度（deg） | 經度（deg） | 距 FAA Tower 1 距離 | 定位標的 |
   | --- | --- | --- | --- | --- | --- |
   | **FAA OE/AAA** | `2021-ASW-4185-OE`（2021-03-18） | `25.996097` | `-97.154706` | 0 m（基準） | Pad 1 479 ft 發射／捕捉塔（NAD83，0.01"） |
   | **FCC ELS** | `1174-EX-ST-2026` / `1679-EX-ST-2026`（2026-07／08） | `25.996667` | `-97.155000` | 69.8 m | Starbase TX Orbital Pad（1" 精度，含 Flight 15） |
   | **USACE** | `SWG-2013-00381`（2021-03-04） | `25.996` | `-97.154` | 71.3 m | SpaceX Vertical Launch Facility（NAD83，0.001°） |
   | **TCEQ NORI（參考）** | `WQ0005462000`（2024-07-08） | `25.996944` | `-97.156388` | 192.7 m | 場址一般位置地圖標記（公文明註非精確申請座標） |
   | Repo 現值（非一手） | `WIKI_STARBASE` rev. 1389610862 | `25.997` | `-97.157` | 250.3 m | Wikipedia 舊版頁面座標（`unofficial`） |

2. **`data/ascent.yaml` 連鎖影響**：`data/ascent.yaml` 第 26 行之分離點緯度（`latitude: 26.056`）係由 `launch_site.starbase_latitude` 推導而來；改為 `25.996097` 後僅移動約 `-0.0009°`（約 100 m），遠小於其不確定度 `±0.06°`，但製作端在更新 `data/vehicle.yaml` 後可一併檢視 `data/ascent.yaml` 之 `derived_from` 註記（移除 `unofficial` 字樣）。
3. **Pad 2 座標後續補強路徑**：若未來需要 Pad 2（OLP-B）與 Pad 1（OLP-A）之間約 200 m 級別的獨立高精度座標（例如 3D 場景雙塔擺放或精確著陸捕捉點），可於具直接瀏覽器互動能力之環境登入 FAA OE/AAA 公開查詢頁（依機場 `PIL` 半徑 20 NM 篩選 2023–2025 年 `ASW` 案件），或下載完整 TCEQ `WQ0005462000` Technical Report / Draft Permit PDF 讀取 Outfall 001 與 Outfall 002 座標。

## 審查回覆

（初次交付，尚無退回意見。）
