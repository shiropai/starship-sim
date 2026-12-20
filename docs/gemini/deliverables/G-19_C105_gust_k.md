# G-19：C105 NASA 1997 離散陣風模型係數 k（2.7 vs 2.8）原始文件查證

派工日期：2026-12-18　完成日期：2026-12-18

## 摘要
共 8 筆，找到一手 4 筆、推導 1 筆、非正規 0 筆、類比 0 筆、找不到 3 筆（未公開之 1997 內部白皮書與 MSFC 備忘錄及付費牆 AIAA 98-0747 無法公開取得，但已取得同作者 O.E. Smith 與 S.I. Adelfang 公開發表並整合該 1997 報告之 `NASA/CR-1998-208859` 一手 PDF，證實原始公式係數為 `k = 2.8`，而 `NASA/TM-2008-215633` Table 2-63 之 `k = 2.7` 係該 2008 修訂版重新製表時引入之未記載勘誤）。

## 結果

| # | 參數（repo 內路徑） | 構型 | 數值 | 單位 | 標註 | 來源等級 | 引用（標題、單位、日期、網址） | 頁碼／時間戳 | 原文摘錄 | 存取日期 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | NASA 1997 離散陣風模型閉式 Dryden 公式係數 `k`（`NASA/TM-2008-215633` 印出值；`core/src/env/wind.rs`） | 通用大氣環境（C105 垂直上升離散陣風模型） | `2.8` | 無因次 | 一手 | primary | *Terrestrial Environment (Climatic) Criteria Guidelines for Use in Aerospace Vehicle Development, 2008 Revision*（NASA/TM-2008-215633，D. L. Johnson，NASA Marshall Space Flight Center，2008-12，NTRS ID 20090022159），https://ntrs.nasa.gov/citations/20090022159 （PDF：https://ntrs.nasa.gov/api/citations/20090022159/downloads/20090022159.pdf ） | §2.3.7.3，p. 2-80（PDF p. 144），假設 (1) 與 Eq. (2.82)；Figure 2-20 見 p. 2-81（PDF p. 145）；已以 300 DPI PNG 目視核驗 | "(1) The magnitude of the discrete gust is 2.8 times the fractional standard deviation." / "Consequently, the nondimensional gust magnitude, $V_m/\sigma$, as a function of $d_m/L$ is $V_m/\sigma = 2.8\sqrt{1 - \frac{2}{\pi}\tan^{-1}\left(\frac{1}{\pi d_m/L}\right)}$. (2.82)" | 2026-12-18 |
| 2 | `NASA/TM-2008-215633` Table 2-63 數值表與正文算例反推之實際製表係數 `k`（`core/src/env/wind.rs`） | 通用大氣環境（C105 嚴重亂流 Table 2-63 全 90 格） | `2.7`（全 90 格吻合至小數第 2 位；6 km、$d_m = 30\text{ m}$ 印出 `4.64 m/s`） | 無因次（表內值為 m/s） | 【推導】 | primary | *Terrestrial Environment (Climatic) Criteria Guidelines for Use in Aerospace Vehicle Development, 2008 Revision*（NASA/TM-2008-215633，D. L. Johnson，NASA MSFC，2008-12，NTRS ID 20090022159），https://ntrs.nasa.gov/api/citations/20090022159/downloads/20090022159.pdf | §2.3.7.3，p. 2-79（Table 2-62，PDF p. 143）、p. 2-80（正文算例，PDF p. 144）、p. 2-81（Table 2-63，PDF p. 145）；已以 300 DPI PNG 目視核驗 | "At 6 km, the risk for severe turbulence is 0.56 percent; therefore, from tables 2-62 and 2-63, for $d_m = 30$ m, there is a 0.56-percent risk that a gust magnitude of 4.64 m/s will be exceeded." / Table 2-63（6 km 列、30 m 欄）印出 `4.64`（詳見「推導與類比說明」） | 2026-12-18 |
| 3 | NASA 1997 離散陣風模型閉式 Dryden 公式係數 `k`（原著作者 O. E. Smith & S. I. Adelfang 公開報告 `NASA/CR-1998-208859` 印出值；`core/src/env/wind.rs`） | 通用大氣環境（C105 縱向與側向離散陣風模型） | `2.8` | 無因次 | 一手 | primary | *A Compendium of Wind Statistics and Models for the NASA Space Shuttle and Other Aerospace Vehicle Programs*（NASA/CR-1998-208859，O. E. Smith & S. I. Adelfang，Computer Sciences Corporation / NASA Marshall Space Flight Center，Contract NAS8-60000，1998-10，NTRS ID 19990008476），https://ntrs.nasa.gov/citations/19990008476 （PDF：https://ntrs.nasa.gov/api/citations/19990008476/downloads/19990008476.pdf ） | §6.2，p. 86（PDF p. 102），假設 1、Eq. (6.6)（縱向）與 Eq. (6.7)（側向）、Figure 6.4；已以 300 DPI PNG 目視核驗 | "1. The magnitude of the discrete gust is 2.8 times the fractional standard deviation." / "$y_1 = 2.8\sqrt{1 - \frac{2}{\pi}\tan^{-1}(L\Omega_i)}$ (6.6)" / "$y_2 = 2.8\sqrt{1 - \left[\frac{2}{\pi}\tan^{-1}(L\Omega_i) - \frac{L\Omega_i}{\pi(1+(L\Omega_i)^2)}\right]}$ (6.7)" | 2026-12-18 |
| 4 | MIL-F-8785B 經驗擬合第二段（$5 \le d_m/L \le 10$）無因次陣風幅值漸近平台 $V_m/\sigma$（`k = 2.8` 之經驗基準；`core/src/env/wind.rs`） | 通用大氣環境（C105 縱向離散陣風模型） | `2.80247` | 無因次 | 一手 | primary | *A Compendium of Wind Statistics and Models for the NASA Space Shuttle and Other Aerospace Vehicle Programs*（NASA/CR-1998-208859，O. E. Smith & S. I. Adelfang，NASA MSFC，1998-10，NTRS ID 19990008476），https://ntrs.nasa.gov/api/citations/19990008476/downloads/19990008476.pdf | §6.2，p. 85（PDF p. 101），Eq. (6.1) 說明文；已以 300 DPI PNG 目視核驗 | "For the second segment ($5 \le d_m/L \le 10$), $V_m/\sigma = 2.80247$" | 2026-12-18 |
| 5 | `NASA/CR-1998-208859` 嚴重亂流離散陣風表代表值（6 km、$d_m = 30\text{ m}$；由經驗四次多項式 Eq. (6.1) 計算，對照 TM-2008 Table 2-63 之 `4.64 m/s`；`core/src/env/wind.rs`） | 通用大氣環境（C105 嚴重亂流 Table 6.5c） | `4.31` | m/s | 一手 | primary | *A Compendium of Wind Statistics and Models for the NASA Space Shuttle and Other Aerospace Vehicle Programs*（NASA/CR-1998-208859，O. E. Smith & S. I. Adelfang，NASA MSFC，1998-10，NTRS ID 19990008476），https://ntrs.nasa.gov/api/citations/19990008476/downloads/19990008476.pdf | §6.2，p. 87（PDF p. 103）正文與 p. 88（PDF p. 104）Table 6.5c；已以 300 DPI PNG 目視核驗 | "At 6 km the risk for severe turbulence is 0.56 percent; therefore, from Fig. 6.5 (or Table 6.5) and Table 6.6, for $d_m$ equal 30 meters there is a 0.56 percent risk that a gust magnitude of 4.31 m/s will be exceeded." | 2026-12-18 |
| 6 | 1997 原始未公開白皮書 *Wind Gust for Shuttle Ascent, Part II*（Adelfang & Smith，1997-03-25；`TM-2008` Ref. 2-54 / `CR-1998` Ref. 6.1）中之係數 `k`（`core/src/env/wind.rs`） | 通用大氣環境（Space Shuttle 上升段陣風模型） | — | — | 【找不到】 | — | 僅見於 `NASA/TM-2008-215633` Ref. 2-54（p. 2-148，PDF p. 212）與 `NASA/CR-1998-208859` Ref. 6.1（p. 90，PDF p. 106）引錄；原文未公開於 NTRS、DTIC 或 Internet Archive | 參見 `NASA/TM-2008-215633` p. 2-148；`NASA/CR-1998-208859` p. 90 | （引錄書目）`2-54. Adelfang, S.I.; and Smith, O.E.: “Wind Gust for Shuttle Ascent, Part II,” White Paper prepared for Electromagnetics and Aerospace Environments Branch, NASA Marshall Space Flight Center, in support of Shuttle Systems Integration Office, March 25, 1997.` | 2026-12-18 |
| 7 | 1997 NASA MSFC 內部備忘錄 *Wind Gust Procedure for Shuttle Ascent*（D. Johnson，Memo EL23 (13-97)，1997-03-25；`TM-2008` Ref. 2-51）中之係數 `k`（`core/src/env/wind.rs`） | 通用大氣環境（Space Shuttle 上升段陣風程序） | — | — | 【找不到】 | — | 僅見於 `NASA/TM-2008-215633` Ref. 2-51（p. 2-148，PDF p. 212）引錄；原文未公開於 NTRS、DTIC 或 Internet Archive | 參見 `NASA/TM-2008-215633` p. 2-148 | （引錄書目）`2-51. Johnson, D.: “Wind Gust Procedure for Shuttle Ascent,” NASA MSFC Memorandum EL23 (13–97), March 25, 1997.` | 2026-12-18 |
| 8 | 1998 研討會論文 *Gust Models for Launch Vehicle Ascent*（Adelfang & Smith，AIAA 98-0747，1998-01；`TM-2008` Ref. 2-53 / `CR-1998` Ref. 6.11）全文中之係數 `k`（`core/src/env/wind.rs`） | 通用大氣環境（運載火箭上升段陣風模型） | — | — | 【找不到】 | — | AIAA Aerospace Research Central，https://arc.aiaa.org/doi/10.2514/6.1998-747 （PDF 端點回傳 HTTP 403 / Cloudflare 驗證且屬付費牆，未公開）；惟同作者於 `NASA/CR-1998-208859` §6.5（p. 90）明載該章內容亦發表於 Ref. 6.11 | 參見 `NASA/CR-1998-208859` §6.5 p. 90（PDF p. 106）與 Ref. 6.11 p. 91（PDF p. 107） | "The material in this section has also been published in Reference 6.11." / `6.11 Adelfang, S. I. And Smith, O. E.: "Gust Models for Launch Vehicle Ascent." AIAA paper 98-0747, 36th Aerospace Sciences Meeting, January 1998, Reno, NV.` | 2026-12-18 |

## search_log

### #6：Adelfang & Smith (1997-03-25) 白皮書 *"Wind Gust for Shuttle Ascent, Part II"*（Ref. 2-54 / Ref. 6.1）
- **NASA NTRS API**（`https://ntrs.nasa.gov/api/citations/search`）：
  - 查詢 `Wind Gust for Shuttle Ascent`（回傳 8 筆，含 1978–1983 年舊報告與 `19990008476` `NASA/CR-1998-208859`，無 1997 白皮書獨立條目）。
  - 查詢 `Adelfang discrete gust`（1 筆，1984 報告）、`Smith Adelfang gust`（5 筆，含 `19990008476`，無 1997 白皮書）。
- **Google 網頁檢索**：
  - `"Wind Gust for Shuttle Ascent" Adelfang OR Smith OR Johnson`、`"Wind Gust for Shuttle Ascent, Part II"`、`"Adelfang" "Smith" "Wind Gust for Shuttle Ascent"`：全部僅命中文獻引錄（`NASA/CR-1998-208859` Ref. 6.1 與 `NASA/TM-2008-215633` Ref. 2-54），無獨立公開檔。
- **DTIC 與 Internet Archive**：
  - `site:dtic.mil "Wind Gust for Shuttle Ascent" OR "Adelfang" "Smith" "gust"`：0 筆。
  - `site:archive.org "Wind Gust for Shuttle Ascent" OR "EL23 (13-97)"`：僅命中 `NASA_NTRS_Archive_20090022159`（即 `TM-2008-215633` 鏡像）。
- **結論**：此白皮書為 1997 年 3 月 25 日呈交 NASA MSFC EL23 分部與 Shuttle Systems Integration Office 之未公開內部技術白皮書；同兩位作者於 1998 年 10 月將其完整技術內容收錄並公開發表於 `NASA/CR-1998-208859` §6.0（#3–#5）。

### #7：D. Johnson (1997-03-25) NASA MSFC 備忘錄 `EL23 (13-97)` *"Wind Gust Procedure for Shuttle Ascent"*（Ref. 2-51）
- **NASA NTRS API**：查詢 `EL23 13-97`，回傳 0 筆。
- **Google 網頁檢索**：查詢 `"Wind Gust Procedure for Shuttle Ascent" OR "EL23 (13-97)"` 與 `"EL23 (13-97)" OR "EL23(13-97)" NASA`，僅命中 `TM-2008-215633` 參考文獻列表（Ref. 2-51），無公開 PDF。
- **Internet Archive**：`site:archive.org "Wind Gust for Shuttle Ascent" OR "EL23 (13-97)"`，僅命中 `TM-2008-215633`。
- **結論**：屬 NASA MSFC 內部備忘錄，未對外公開入藏 NTRS 或 DTIC。

### #8：Adelfang & Smith (1998-01) `AIAA 98-0747` *"Gust Models for Launch Vehicle Ascent"*（Ref. 2-53 / Ref. 6.11）
- **NASA NTRS API**：查詢 `Gust Models for Launch Vehicle Ascent`，回傳 4 筆（含 `19990008476` `NASA/CR-1998-208859` 等，無 AIAA 98-0747 預印本）。
- **Google 網頁檢索**：查詢 `"AIAA 98-0747" OR "AIAA-98-0747" "Gust Models for Launch Vehicle Ascent"` 與 `"Gust Models for Launch Vehicle Ascent" Adelfang Smith 1998`，確認官方頁面為 AIAA ARC（`https://arc.aiaa.org/doi/10.2514/6.1998-747`）。
- **AIAA PDF 端點檢查**：`curl -sI "https://arc.aiaa.org/doi/pdf/10.2514/6.1998-747"` 回傳 `HTTP/2 403`（`cf-mitigated: challenge`），屬受保護之付費牆期刊／會議論文，不予繞過。
- **替代一手佐證**：同作者於 `NASA/CR-1998-208859` §6.5（p. 90，PDF p. 106）明確註記 `"The material in this section has also been published in Reference 6.11."`，確認 §6.2 內容（含 `k = 2.8`）與 AIAA 98-0747 一致。

### 中間及後續 NASA 文件鏈補充查證紀錄
- **`NASA-HDBK-1001`（2000-08-11 發布、2009-09-25 廢止，*Terrestrial Environment (Climatic) Criteria Handbook for Use in Aerospace Vehicle Development*）**：查 `https://standards.nasa.gov/standard/NASA/NASA-HDBK-1001` 及下載 `NASA-HDBK-1001.pdf`（6 KB），檔案僅 1 頁文字 `"Document is not available."`（已廢止並由 `NASA/TM-2008-215633` 取代）。NTRS 摘要（`20040171417`）與 EverySpec 摘要確認 2000 年版係直接併入 `NASA/CR-1998-208859` 作為 `NASA TM-4511`（1993）之更新。
- **`NASA/TM-2016-218229`（NEDD，2016-10，NTRS `20170003920`）** 與 **`SLS-SPEC-159`（DSNE，NTRS `20200000867`）**：全文下載檢索，均未收錄 `NASA 1997` 閉式 Dryden 係數 `2.7`/`2.8` 推導公式。
- **Frank B. Leahy（2008-01，NASA MSFC Natural Environments Branch，NTRS `20080014847`，*Discrete Gust Model for Launch Vehicle Assessments*，https://ntrs.nasa.gov/api/citations/20080014847/downloads/20080014847.pdf ）**：下載全文核對，該文回顧 Adelfang & Smith (1998) 對 MIL-STD 離散陣風曲線的擬合，指出該曲線原代表 1% 雙尾風險（`P = 1 - 0.01/2 = 0.995`），並由 Dryden 自相關函數改以條件常態反函數直接推導；該文亦未提及 `k = 2.7`。

## 推導與類比說明

### #2：`NASA/TM-2008-215633` Table 2-63（全 90 格）反推係數 `k = 2.7` 之數值驗證
- **輸入來源**：
  1. 亂流標準差 $\sigma_h$（m/s）與尺度長度 $L_h$（km，代入時為 $L = 10^3 L_h$ m）：`NASA/TM-2008-215633` Table 2-62（p. 2-79，PDF p. 143），共 9 個高度列（1、2、4、6、8、10、12、14、16 km）：
     - 1 km：$\sigma_h = 5.70$ m/s，$L_h = 0.832$ km
     - 2 km：$\sigma_h = 5.80$ m/s，$L_h = 0.902$ km
     - 4 km：$\sigma_h = 6.24$ m/s，$L_h = 1.040$ km
     - 6 km：$\sigma_h = 7.16$ m/s，$L_h = 1.040$ km
     - 8 km：$\sigma_h = 7.59$ m/s，$L_h = 1.040$ km
     - 10 km：$\sigma_h = 7.72$ m/s，$L_h = 1.230$ km
     - 12 km：$\sigma_h = 7.89$ m/s，$L_h = 1.800$ km
     - 14 km：$\sigma_h = 6.93$ m/s，$L_h = 2.820$ km
     - 16 km：$\sigma_h = 5.00$ m/s，$L_h = 3.400$ km
  2. 閉式公式：`NASA/TM-2008-215633` Eq. (2.82)（p. 2-80，PDF p. 144），令前置係數為待驗參數 $k$：
     $$V_m(h, d_m) = k \, \sigma_h \sqrt{1 - \frac{2}{\pi}\tan^{-1}\!\left(\frac{1}{\pi \, d_m / L}\right)}$$
  3. 觀測值：`NASA/TM-2008-215633` Table 2-63（p. 2-81，PDF p. 145），9 個高度 × 10 個陣風半寬（$d_m = 30, 60, \dots, 300\text{ m}$），共 90 格（已以 300 DPI PNG 逐格目視核對）。
- **檢驗結果**：
  - 代入 $k = 2.7$：**90 / 90 格完全吻合**至小數第 2 位捨入，最大絕對誤差 $|V_{m,\text{pred}} - V_{m,\text{obs}}| = 0.0049\text{ m/s}$；由全 90 格反推之隱含係數 $k_{\text{implied}} = V_{m,\text{obs}} / (\sigma_h \sqrt{\cdots})$ 平均值為 `2.70006`（範圍 `2.69477`–`2.70252`）。以 6 km、$d_m = 30\text{ m}$ 為例：$2.7 \times 7.16 \times \sqrt{1 - \frac{2}{\pi}\tan^{-1}\!\left(\frac{1}{\pi \times 30 / 1040}\right)} = 4.6371 \approx 4.64\text{ m/s}$，與 Table 2-63 及 p. 2-80 正文所載 `4.64 m/s` 完全一致。
  - 代入 $k = 2.8$：**0 / 90 格吻合**，最大誤差達 `0.5196 m/s`（6 km、$d_m = 30\text{ m}$ 算得 `4.8088` ≈ `4.81 m/s`）。
- **對照 `NASA/CR-1998-208859` Table 6.5c（8 個高度 1–14 km × 10 個 $d_m$，共 80 格）**：
  - `CR-1998-208859` Table 6.5c（p. 88，PDF p. 104）**並非**由閉式公式 Eq. (6.6) 產製，而是由同節 Eq. (6.1)（p. 85）對 MIL-F-8785B 曲線之四次對數多項式經驗擬合計算（$x = \log_{10}(d_m/L)$，$c_0 = 2.473886$、$c_1 = 0.9290348$、$c_2 = -0.54107229$、$c_3 = -0.18495605$、$c_4 = 0.0300112814$；$d_m/L < 0.01$ 時取常數 `0.40776`），與 80 格表值最大差僅 `0.0210 m/s`（6 km、$d_m = 30\text{ m}$ 表值與 p. 87 正文皆印 `4.31 m/s`）。
  - 另查 `NASA/TM-2008-215633` Figure 2-20（p. 2-81，PDF p. 145）圖線於 $d_m/L = 10$ 處接近 `2.77`（$2.8\sqrt{1 - \frac{2}{\pi}\tan^{-1}(1/(10\pi))} = 2.771$，而 $k = 2.7$ 僅 `2.672`），顯示 Figure 2-20 亦維持 `k = 2.8`，與 `CR-1998-208859` Figure 6.4 一致。

## 給製作端的建議

1. **D-85 問題 2 判定結論（`k = 2.8` 為正確之原始模型係數）**：
   - 雖然 1997 年 3 月 25 日的兩份內部文件（Adelfang & Smith 白皮書 Ref. 2-54；Johnson MSFC 備忘錄 Ref. 2-51）未對外公開，但同兩位原始作者 O. E. Smith 與 S. I. Adelfang 於 1998 年 10 月公開出版並整合該 1997 模型的 NASA 正式報告 **`NASA/CR-1998-208859`（§6.2，p. 86）** 在文字假設 1、縱向公式 Eq. (6.6)、側向公式 Eq. (6.7) 及 Figure 6.4 中**全部明確印出 `k = 2.8`**，且於 p. 85 給出其物理／經驗依據：MIL-F-8785B 曲線在 $5 \le d_m/L \le 10$ 之漸近平台為 `2.80247`（當 $d_m/L \to \infty$ 時閉式公式趨近 $k = 2.8$）。
   - **`NASA/TM-2008-215633`（§2.3.7.3）** 在假設 (1)、Eq. (2.82)（p. 2-80）與 Figure 2-20（p. 2-81）皆完整承襲 `k = 2.8`；惟該 2008 修訂版以閉式公式 Eq. (2.82) 重新計算 Table 2-63（取代 `CR-1998-208859` 原先以四次經驗多項式 Eq. (6.1) 算出的 Table 6.5c）時，製表計算誤代 `k = 2.7`，連帶使 p. 2-80 引述 Table 2-63 的算例文字改寫為 `4.64 m/s`。這是 `TM-2008-215633` 製表時的內部未記載勘誤，並非模型改版。
2. **對 `core/src/env/wind.rs` 與測試檔的具體建議**：
   - **名目係數維持 `k = 2.8`**，來源註記建議並列引用 `NASA/CR-1998-208859`（1998-10，§6.2 Eq. 6.6，p. 86，原著作者公開報告）與 `NASA/TM-2008-215633`（2008-12，§2.3.7.3 Eq. 2.82，p. 2-80）。
   - 可將 D-85 原先的「來源內部不一致（未解釋系統差）」旗標更新為已查明成因之勘誤註記，並保留「`TM-2008-215633` Table 2-63 全 90 格實以 `k = 2.7` 產製（相對 Eq. 2.82 系統偏低 3.57%）」之測試事實紀錄，避免日後誤以 Table 2-63 反改 `k` 值。

## 審查回覆
（初次交付，尚無審查退回項目。）
