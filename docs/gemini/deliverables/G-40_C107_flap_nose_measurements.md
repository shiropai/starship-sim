# G-40：C107 襟翼與鼻錐的直接量測（高超音速與低速段）

派工日期：2026-12-27　完成日期：2026-12-27

## 摘要

共 20 筆：找到一手直接量測 0 筆，【類比】8 筆（均為公開全文核對之風洞／自由飛試驗報告），未讀 10 筆（優先群組 1 中 7 筆、優先群組 2 中 3 筆，無法開啟全文或僅見摘要，不算找不到），已讀但不符條件 2 筆；另於「推導與類比說明」單獨列出 3 項 CFD 結果（不計入量測）。本交付檔依監督裁定 49，**全表「數值」欄一律填「不抄」**，不抄錄任何氣動係數數值，亦不寫計算與量測差異。

> **合規查核聲明**：
> 1. **散布聲明閘門**：每份下載之 PDF 均先僅讀取封面與第 2 頁（`pdftotext -f 1 -l 2`），確認為公開散布（NASA NTRS Public / Open Access / 公開會議論文 / 非機密美國原子能委員會報告）後始閱讀內文；未開啟既有紀錄註明「只留標題」之 4 份報告（`AEDC-TR-74-68`、`ADA051797`、`TM X-451`、`TM X-65`）。DTIC 報告均回傳 HTTP 403，未取得檔案，全數列為「未讀」。
> 2. **禁用來源**：完全未使用 Starship Flight 8、11、13、15、16 資料，亦未搜尋任何 Starship 飛行新聞。
> 3. **第三方檔案**：所有暫存於 `/tmp` 之 PDF 已於完成前全數刪除，未放入 repo。

## 結果

> 註：依監督裁定 49，所有列之「數值」欄一律寫「不抄」。「標註」欄依規則區分為 `【類比】`、`未讀`（打不開或僅見摘要，不算找不到）、`不符（已讀）`；尚未發現圓柱側面大片襟翼或鼻錐接圓柱於目標攻角／馬赫條件之直接量測，且因尚有 10 份「未讀」，依規則不得判定為「找不到」。

| # | 參數（repo 內路徑） | 構型 | 數值 | 單位 | 標註 | 來源等級 | 引用（標題、單位、日期、網址） | 頁碼／時間戳 | 原文摘錄 | 存取日期 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | `docs/findings/C107_coefficient_tables_method.md`（優先群組 1 #1：區段 1 高超音速升力體襟翼） | 升力體（條件未讀） | 不抄 | — | 未讀 | primary（未開） | *AEDC-TR-73-2*（DTIC `AD0756499`），AEDC，1973，https://apps.dtic.mil/sti/citations/AD0756499 | 未讀（無法開啟） | DTIC 直接下載回傳 HTTP 403，未查得公開鏡像，無法檢視封面散布聲明與內文。 | 2026-12-27 |
| 2 | `docs/findings/C107_coefficient_tables_method.md`（優先群組 1 #2：區段 1 控制面氣動特性） | 控制面論文集（條件未讀） | 不抄 | — | 未讀 | standard（未開） | *AGARD Aerodynamic Characteristics of Controls*（`AGARD-CP-262` / DTIC `ADA079292`），NATO AGARD，1979，https://apps.dtic.mil/sti/citations/ADA079292 | 未讀（無法開啟） | DTIC 回傳 HTTP 403，NATO STO 伺服器連線逾時，無法檢視封面散布聲明與內文。 | 2026-12-27 |
| 3 | `docs/findings/C107_coefficient_tables_method.md`（優先群組 1 #3：區段 1 鈍錐側面襟翼） | 鈍錐附側面襟翼（條件未讀） | 不抄 | — | 未讀 | secondary（未開） | *Study of the aerodynamic stability of a blunt cone with a side flap in a hypersonic flow*，*Fluid Dynamics* Vol. 42, No. 1，Springer，2007-02，https://doi.org/10.1134/S0015462807010139 | 未讀（付費牆） | Springer 付費期刊，未查得公開全文 PDF，僅由索引確認篇名與期別。 | 2026-12-27 |
| 4 | `docs/findings/C107_coefficient_tables_method.md`（優先群組 1 #4：區段 2 圓柱自由飛力與俯仰力矩） | 右圓柱（$d=0.05\text{ m}, l=0.10\text{ m}, L/D=2$，無鼻錐）及凹腰圓柱（dogbone，$d_c=0.02\text{ m}, l_c=0.06\text{ m}$） | 不抄 | 無因次係數（見原文圖表） | 【類比】 | primary | P. M. Seltner, S. Willems, A. Gülhan, E. C. Stern, J. M. Brock, M. J. Aftosmis，*Aerodynamics of inclined cylindrical bodies free-flying in a hypersonic flowfield*，*Experiments in Fluids* 62:182（Open Access），DLR / NASA Ames，2021-07，https://doi.org/10.1007/s00348-021-03269-6 ；全文：https://elib.dlr.de/143545/1/Seltner2021_Article_AerodynamicsOfInclinedCylindri.pdf | 外形 Fig. 1 (p. 3)；座標與 MRP Fig. 2 (p. 3)；試驗條件 Table 1 (p. 4)、Table 2 (p. 4)；參考量與誤差法 pp. 5–6；試驗 $C_D, C_L, C_M$ 圖 Fig. 12 (p. 12)、Fig. 13 (p. 14)、Fig. 14 (p. 15)、Fig. 15 (p. 16)；總不確定度 p. 13 | "A free-flight technique was employed in H2K, which enables a continuous rotation of the cylinder without any sting interferences in a broad angular range from $0^\circ$ to $90^\circ$." (p. 1)；"Ma$_\infty$ = 7.0, $p_0$ = 4.8 bar, $T_0$ = 600 K, Re$_\infty$ = $2.0 \times 10^6\text{ /m}$" (Table 1, p. 4)；"$S_{\text{ref}} = \pi d^2/4$... reference length is the cylinder's diameter" (p. 5)，MRP 為重心 CoG（對稱中心，p. 3）；自述總不確定度（3-$\sigma$ 迴歸加平滑）："2% in $C_D$, 11% in $C_L$ and 25% in $C_M$ referred to the peak value." (p. 13)。 | 2026-12-27 |
| 5 | `docs/findings/C107_coefficient_tables_method.md`（優先群組 1 #5：區段 2 AFATL 鼻錐加圓柱） | 鼻錐加圓柱（條件未讀） | 不抄 | — | 未讀 | primary（未開） | AFATL 技術報告（DTIC `AD0742232`），AFATL，https://apps.dtic.mil/sti/citations/AD0742232 | 未讀（無法開啟） | DTIC 回傳 HTTP 403，未查得公開鏡像，無法檢視封面散布聲明與內文。 | 2026-12-27 |
| 6 | `docs/findings/C107_coefficient_tables_method.md`（優先群組 1 #6：區段 2 尖拱圓柱受力與力矩） | 尖拱圓柱（僅見摘要，$\alpha = 30^\circ, 45^\circ, 50^\circ, 60^\circ$，馬赫數未明） | 不抄 | — | 未讀 | secondary（僅摘要） | *Aerodynamic forces and moments on an ogive cylinder at incidence*，*The Aeronautical Journal* Vol. 108, No. 1084（ResearchGate `290548906`），2004，https://www.researchgate.net/publication/290548906_Aerodynamic_forces_and_moments_on_an_ogive_cylinder_at_incidence | 未讀（僅摘要） | 摘要："In this note, the variations of three force and three moment components, acting on the ogive cylinder, with roll angle are measured simultaneously. The model was placed at four different angles-of-attack, namely $\alpha = 30^\circ, 45^\circ, 50^\circ$ and $60^\circ$"；期刊付費牆，無法開啟全文。 | 2026-12-27 |
| 7 | `docs/findings/C107_coefficient_tables_method.md`（優先群組 1 #7：區段 1 雙錐體底緣襟翼） | $13^\circ/7^\circ$ 鈍頭雙錐體（同軸與彎折）附底緣襟翼（僅見摘要，$M=6, 10$ 空氣、$M=6$ $\text{CF}_4$，$\alpha=0^\circ\text{–}40^\circ$） | 不抄 | — | 未讀 | primary（僅摘要） | C. G. Miller, T. A. Blackstock, V. T. Helms, R. E. Midden，*An experimental investigation of control surface effectiveness and real-gas simulation for biconics*，`AIAA Paper 83-0213`（NTRS `19830036694`），NASA LaRC，1983-01，https://ntrs.nasa.gov/citations/19830036694 | 未讀（僅摘要） | NTRS API 查核 `downloads: 0`（`There are no available downloads for this record.`）；摘要記載於 Mach 10 檢測底緣襟翼偏轉對氣動特性之影響，未查得公開全文 PDF。 | 2026-12-27 |
| 8 | `docs/findings/C107_coefficient_tables_method.md`（優先群組 1 #8：區段 1 IXV 升力體機身襟翼） | IXV 升力體附雙後機身襟翼（僅見摘要與片段，$M=6.0, 8.7$，$\alpha=20^\circ\text{–}55^\circ$） | 不抄 | — | 未讀 | secondary（僅摘要／片段） | T. Gawehn 等，*Experimental investigation of the influence of the flow structure on the aerodynamic coefficients of the IXV vehicle*，*Shock Waves* 21(3):253–266（DLR `elib.dlr.de/62930`），2011-05，https://doi.org/10.1007/s00193-011-0326-y | 未讀（付費牆） | Springer 付費期刊，DLR elib 頁面無公開 PDF 附件，ResearchGate 僅見零散片段（提及 DLR H2K $M=6.0, 8.7$、$\alpha=20^\circ\text{–}55^\circ$ 與天平誤差片段），無法核對全文與完整頁碼。 | 2026-12-27 |
| 9 | `docs/findings/C107_second_search_log.md`（優先群組 2 #9：區段 3 低速段，裁定 91） | 未讀 | 不抄 | — | 未讀 | primary（未開） | DTIC `ADA054349`，https://apps.dtic.mil/sti/citations/ADA054349 | 未讀（無法開啟） | DTIC 直接下載回傳 HTTP 403，未查得公開鏡像，無法檢視封面散布聲明與內文。 | 2026-12-27 |
| 10 | `docs/findings/C107_second_search_log.md`（優先群組 2 #10：區段 3 低速段，裁定 91） | 飛彈機身-尾翼／翼-尾翼經驗預測方法（僅見圖書館目錄摘要，$M=0.6\text{–}3.0$，$\alpha=0^\circ\text{–}180^\circ$） | 不抄 | — | 未讀 | primary（未開） | *Aerodynamic Stability Technology for Maneuverable Missiles. Volume I: Configuration Aerodynamic Characteristics*（`AFFDL-TR-76-55` / DTIC `ADA070250`），1976，https://apps.dtic.mil/sti/citations/ADA070250 | 未讀（無法開啟） | DTIC 回傳 HTTP 403，僅由大學圖書館目錄摘要得知為 $M=0.6\text{–}3.0$、$\alpha=0^\circ\text{–}180^\circ$ 之經驗方法報告，無法核對全文與散布聲明。 | 2026-12-27 |
| 11 | `docs/findings/C107_second_search_log.md`（優先群組 2 #11：區段 3 低速段，裁定 91） | 未讀 | 不抄 | — | 未讀 | primary（未開） | DTIC `ADA318705`，https://apps.dtic.mil/sti/citations/ADA318705 | 未讀（無法開啟） | DTIC 直接下載回傳 HTTP 403，未查得公開鏡像，無法檢視封面散布聲明與內文。 | 2026-12-27 |
| 12 | `docs/findings/C107_second_search_log.md`（優先群組 2 #12：區段 3 低速段，裁定 91） | 0.009 縮尺 Convair B-15B-2 助推器與 North American Rockwell 161B 軌道器 | 不抄 | — | 不符（已讀） | primary | J. D. Warmbrod, W. R. Martindale, R. K. Matthews，*Space Shuttle: Heat Transfer Rate Measurements on Convair Booster (B-15B-2) and North American Rockwell Orbiter (161B) at Nominal Mach Number of 8*，`DMS-DR-1177` Vol. I（`NASA-CR-120009` / NTRS `19720005229`），MSFC / AEDC / Chrysler，1971-11，https://ntrs.nasa.gov/citations/19720005229 | 封面 p. 1（Unclas）；測試說明 p. 3；摘要 p. 5；目錄 p. 7 | "TEST PURPOSE: Heat-Transfer Rate Measurements at a Nominal Mach Number of 8." (p. 3)；"Plotted and tabulated data from the thin-skin thermocouple phase of a Joint AEDC-MSFC experimental test program are presented herein." (p. 5)。已開啟全文確認為馬赫 8 薄壁熱電偶熱傳試驗，無低速力與力矩量測。 | 2026-12-27 |
| 13 | `docs/findings/C107_coefficient_tables_method.md`（優先群組 3：區段 1 升力體機身襟翼／升降副翼） | X-33（`604B0002G`）0.007 縮尺升力體（全尺寸 $L_{\text{ref}}=63.2\text{ ft}, B_{\text{ref}}=36.6\text{ ft}, S_{\text{ref}}=1608\text{ ft}^2$；模型 $L_{\text{ref}}=5.309\text{ in.}, B_{\text{ref}}=3.074\text{ in.}, S_{\text{ref}}=11.346\text{ in.}^2$），含雙迎風面機身襟翼、$20^\circ$ 上反斜翼升降副翼與雙垂尾，另含「僅機身」至完整構型之部件疊加（build-up）試驗 | 不抄 | 無因次係數（見原文圖表） | 【類比】 | primary | K. J. Murphy, R. J. Nowak, R. A. Thompson, B. R. Hollis, R. K. Prabhu，*X-33 Hypersonic Aerodynamic Characteristics*，`AIAA-99-4162`（NTRS `20040087108`），NASA LaRC，1999-08，https://ntrs.nasa.gov/citations/20040087108 | 外形與構型 p. 3、Fig. 1 (p. 10)；參考尺寸與 MRP Table 1 (p. 9)；試驗矩陣 Table 2 (p. 9)；風洞條件 Table 3 (p. 9)；天平誤差 Table 5 (p. 9)；機身襟翼與升降副翼控制效能 Fig. 6(a)–(b), Fig. 7(b) (p. 12)、Fig. 10(e) (p. 14)；部件疊加（僅機身 vs. 加襟翼／翼）Fig. 11 (p. 14, 內文 p. 8) | 涵蓋 NASA LaRC 20-Inch Mach 6 Air、31-Inch Mach 10 Air、20-Inch Mach 6 $\text{CF}_4$、22-Inch Mach 20 He（Table 3, p. 9）；部件疊加試驗於 Mach 6 與 10 涵蓋 $\alpha=20^\circ\text{–}50^\circ$（p. 8, Fig. 11）；MRP 位於 $66\% L_{\text{ref}}$（模型 $3.506\text{ in.}$，Table 1, p. 9）；自述誤差：Table 5 (p. 9) 列出各風洞 $\pm 0.5\%$ 滿刻度天平不確定度（Mach 6 Air：$C_N\ \pm 0.02203, C_A\ \pm 0.00441, C_m\ \pm 0.00291$；Mach 10 Air：$C_N\ \pm 0.02003, C_A\ \pm 0.00401, C_m\ \pm 0.00264$）。 | 2026-12-27 |
| 14 | `docs/findings/C107_coefficient_tables_method.md`（優先群組 3：區段 1 太空梭軌道器襟副翼與機身襟翼） | Rockwell 139-B 太空梭軌道器 0.010 縮尺模型（Model 32-0），含機翼、升降副翼、機身襟翼（F5）與減速板（$55^\circ$） | 不抄 | 無因次係數（見原文圖表與附錄） | 【類比】 | primary | P. T. Bernot，*Reynolds Number Effects on Hypersonic Characteristics of a 0.010-Scale Model of the 139-B Shuttle Orbiter (LA35)*，`DMS-DR-2127` / `NASA TM X-71954`（NTRS `19740020232`），NASA LaRC / JSC / Chrysler，1974-06/07，https://ntrs.nasa.gov/citations/19740020232 | 摘要與條件 p. 5、p. 9（報告頁 1、5）；參考尺寸與 MRP p. 9（報告頁 5）；模型各部件幾何表 Table I (pp. 11–19)；試驗計畫 Table II；縱向與橫向數據圖 Figs. 4–6（報告頁 6 起）及附錄係數表 | NASA LaRC CFHT Test 102 (LA35)，Mach 10.32 與 10.37（$\text{Re}_L = 1.04\times 10^6$ 與 $2.17\times 10^6$），$\alpha=12^\circ\text{–}36^\circ$，$\beta=0^\circ, -5^\circ$；升降副翼／機身襟翼轉角組合 $0^\circ/0^\circ$、$+15^\circ/+13.75^\circ$、$-40^\circ/-14.25^\circ$（p. 10）；六分量水冷應變規天平 HCF-09（$20^\circ$ 彎支桿）；$S=0.025\text{ m}^2\ (0.2690\text{ ft}^2)$、$\bar{c}=0.12\text{ m}\ (4.748\text{ in.})$、$b=0.238\text{ m}\ (9.367\text{ in.})$；MRP 位於名目 $65\%$ 重心（鼻端後方 $0.213\text{ m} / 8.417\text{ in.}$，p. 9）。原文未單獨列出係數誤差表。 | 2026-12-27 |
| 15 | `docs/findings/C107_coefficient_tables_method.md`（優先群組 3：區段 1 太空梭軌道器襟副翼與機身襟翼） | Rockwell 140A/B 太空梭軌道器 0.010 縮尺基準構型（`B1WVS0EF`）及前機身／翼根／鴨翼改型 | 不抄 | 無因次係數（見原文圖表與附錄） | 【類比】 | primary | W. P. Phillips，*Space Shuttle Orbiter Trimmed Center-of-Gravity Extension Study, Volume VIII - Effects of Configuration Modifications on the Aerodynamic Characteristics of the 140A/B Orbiter at a Mach Number of 5.97*，`NASA-TM-72661-VOL-8`（NTRS `19850004559`），NASA LaRC，https://ntrs.nasa.gov/citations/19850004559 | 參考點與基準 p. 4；構型代號 p. 6；模型與試驗條件 pp. 7–8；結果討論 pp. 9–11；幾何表 Table I (pp. 13–14)；試驗索引 Table II 及附錄係數表 | 平均馬赫數 $M=5.97$，$\alpha=15^\circ\text{–}35^\circ$，$\beta=0^\circ, -5^\circ$，六分量應變規天平（p. 8）；基準構型 `B1WVS0EF` 測試升降副翼轉角 $-40^\circ$ 至 $+10^\circ$ 與機身襟翼轉角 $-11.7^\circ$ 及 $+16.3^\circ$（Fig. 3, p. 9）；參考機翼面積 $0.02499\text{ m}^2\ (0.2690\text{ ft}^2)$、展長 $23.792\text{ cm}\ (9.367\text{ in.})$、升降副翼面積 $0.001951\text{ m}^2\ (0.0210\text{ ft}^2)$（Table I, p. 13）；MRP 位於機身長度 $65\%$（鼻端後方 $8.42\text{ in.}$，p. 4）。原文未見單獨誤差表。 | 2026-12-27 |
| 16 | `docs/findings/C107_coefficient_tables_method.md`（優先群組 3：區段 1 太空梭機身襟翼附偏航控制面） | 太空梭軌道器模型（含機身襟翼與裝於襟翼下表面之 $60^\circ$ 三角偏航控制翼，偏轉 $90^\circ$、斜鉸鏈 $30^\circ$） | 不抄 | 無因次係數（見原文圖表） | 【類比】 | primary | W. I. Scallion，*Performance of an Aerodynamic Yaw Controller Mounted on the Space Shuttle Orbiter Body Flap at Mach 10*，`NASA-TM-109179`（NTRS `19950017977`），NASA LaRC，1995，https://ntrs.nasa.gov/citations/19950017977 | 摘要 p. 1；參考量與 MRP pp. 3–4；控制面幾何 p. 5、Fig. 2；天平誤差表 p. 6；力與力矩及增量結果 Figs. 6–7 (pp. 6–7) | NASA LaRC 31-Inch Mach 10 Tunnel，$M=10$，$\alpha=20^\circ\text{–}40^\circ$，$\beta=0^\circ$，$\text{Re}_{\bar{c}}=0.66\times 10^6$（p. 1）；以機翼參考面積、平均氣動弦長 $\bar{c}$ 與翼展為基準，MRP 位於機身長度 $65\%$（p. 3）；自述天平不確定度（p. 6）：$C_N\ \pm 0.0095, C_A\ \pm 0.0019, C_Y\ \pm 0.00096, C_m\ \pm 0.0016, C_n\ \pm 0.00014, C_l\ \pm 0.00027$（含力矩轉換誤差，攻角已修正支桿與天平彈性變形）。 | 2026-12-27 |
| 17 | `docs/findings/C107_coefficient_tables_method.md`（優先群組 3：區段 1 翼身組合體升降副翼與機身襟翼） | X-34 翼身可重複使用運載器（全尺寸長 $58\text{ ft}$、翼展 $28\text{ ft}$、$80^\circ$ 前緣邊條、全展分體升降副翼與機身尾端機身襟翼） | 不抄 | 無因次係數（見原文圖表） | 【類比】 | primary | B. N. Pamadi, G. J. Brauckmann, M. J. Ruth, H. D. Fuhrmann，*Aerodynamic Characteristics, Database Development and Flight Simulation of the X-34 Vehicle*，`AIAA 2000-0900`，NASA LaRC / Orbital，2000-01，https://www.cs.odu.edu/~mln/ltrs-pdfs/NASA-aiaa-2000-0900.pdf | 外形 Fig. 2 (p. 3)；風洞設備 p. 5；天平、轉角與攻角範圍 p. 6；資料庫與 MRP p. 8；控制效能圖 Figs. 7–11 (pp. 9–10) | NASA LaRC 20-Inch Mach 6 Tunnel（$\alpha$ 達 $36^\circ$）與 31-Inch Mach 10 Tunnel，六分量水冷應變規天平（p. 6）；升降副翼 $-30^\circ\text{ 至 }+20^\circ$、機身襟翼 $-15^\circ\text{ 至 }+20^\circ$（pp. 6, 8）；MRP 位於全尺寸鼻端後方 $420\text{ in.}$（p. 8）；註：本會議論文內之圖 7–8 僅繪出 $\alpha=6^\circ$ 與 $20^\circ$ 之代表曲線，$\alpha$ 至 $36^\circ\text{–}40^\circ$ 之完整數據存於 X-34 氣動資料庫。原文未列具體係數誤差數值。 | 2026-12-27 |
| 18 | `docs/findings/C107_coefficient_tables_method.md`（優先群組 3：區段 2 鈍錐與錐柱俯仰力矩彙編；原規格端 OSTI 4653868 未讀項） | 尖頭與球頭鈍錐（含 $9^\circ, 10^\circ, 14.5^\circ, 30^\circ, 32^\circ, 35^\circ, 40^\circ$ 半錐角）及 $10^\circ$ 錐-圓柱／尖拱-圓柱（註：彙編多篇原始風洞與理論報告） | 不抄 | 無因次係數（見原文圖表） | 【類比】 | secondary（彙編專論） | A. D. Foster（編），*A Compilation of Longitudinal Aerodynamic Characteristics Including Pressure Information for Sharp- and Blunt-Nose Cones Having Flat and Modified Bases*，`SC-R-64-1311`（`OSTI 4653868`），Sandia Corporation（U.S. AEC 公開非機密專論），1965-01，https://digital.library.unt.edu/ark:/67531/metadc1032988/m2/1/high_res_d/4653868.pdf | 封面與聲明 pp. 1–4；目錄 pp. 6–25；$30^\circ/35^\circ/40^\circ$ 鈍錐大攻角（至 $\alpha\approx 40^\circ$）俯仰力矩討論 p. 68（Fig. 224，轉引 Ref. 102）；$9^\circ$ 鈍錐 $M=6.77$ Fig. 52 (p. 192)；$M=6.83$ 錐體數據 Figs. 230–234 (pp. 512–516)、Table XXI (p. 567) | 原規格端無法於 OSTI 開啟之 `4653868`，本輪於 UNT Digital Library 開啟全文並確認為公開非機密文件（機密附篇另為 `SC-R-64-1312`，未接觸）。內含多組 $M\ge 5$ 鈍錐大攻角俯仰力矩與壓力中心圖表（如 Fig. 224 達 $\alpha\approx 40^\circ$），但屬二次彙編，引用個別數據前須回溯各原始報告核對 $L_{\text{ref}}$、MRP 與誤差。 | 2026-12-27 |
| 19 | `docs/findings/C107_second_search_log.md`（優先群組 3：區段 3 低速／低超音速 $M=1.8\text{–}2.0, \alpha=60^\circ\text{–}90^\circ$ 控制面增量） | Space Shuttle Orbiter（OV-101 Enterprise）0.00986 縮尺鋁鑄模型，具三角翼、升降副翼與機身襟翼（背側垂尾處刀片支桿安裝） | 不抄 | 無因次係數（見原文圖表） | 【類比】 | primary | B. Spencer, Jr., R. L. Calloway，*Supersonic Aerodynamic Characteristics of a Space Shuttle Orbiter Model at Angles of Attack from $20^\circ$ to $90^\circ$*，`NASA-TM-89112`（NTRS `19870018194`），NASA LaRC，1987-07，https://ntrs.nasa.gov/citations/19870018194 | 封面 p. 1（Unclas）；試驗目的與條件 pp. 2–5（報告頁 1–4）；模型參考尺寸 Fig. 1 (p. 9)；壁面震波驗證 Fig. 6 (pp. 14–15)；力與俯仰力矩及控制面效能 Figs. 7–11 (pp. 6–7 討論)、配平彙總 Fig. 12 (p. 45) | NASA LaRC UPWT，有效馬赫數 $M=1.80, 2.00$（及 $2.40\text{–}4.60$；作者於 p. 6 明確標註 $M=1.60$ 於 $\alpha\ge 53^\circ\text{–}70^\circ$ 受風洞壁面反射震波干擾而無效），$\alpha=20^\circ\text{–}90^\circ$，$\beta=0^\circ$，$\text{Re}_L=2.15\times 10^6$ 與 $4.30\times 10^6$（pp. 3, 5）；升降副翼轉角 $0^\circ, -10^\circ, -20^\circ, -40^\circ$ 與機身襟翼轉角 $0^\circ, -12^\circ$（$M\ge 3.00$ 另測 $+6^\circ$）單獨與組合測試（p. 4）；六分量應變規天平，係數以參考機翼面積、平均氣動弦長與翼展無因次化（p. 3），攻角已修正天平／支桿變形與氣流偏角（p. 5）。原文未列係數誤差表。 | 2026-12-27 |
| 20 | `docs/findings/C107_second_search_log.md`（優先群組 3：區段 3 低速段細長圓柱附四片平面舵面，已讀不符） | CALLISTO `CAL1B` 1/35 縮尺可重複使用垂直起降第一級圓柱機身附 4 片可折疊平面控制翼（FFN 折疊／UFN 展開） | 不抄 | — | 不符（已讀） | primary | A. Marwege, J. Riehmer, J. Klevanski, A. Gülhan, T. Ecker, B. Reimann, E. Dumont，*First Wind Tunnel Data of CALLISTO Reusable VTVL Launcher First Stage Demonstrator*，`EUCASS2019-0350`（DOI: `10.13009/EUCASS2019-350`），DLR，2019，https://www.eucass.eu/doi/EUCASS2019-0350.pdf | 風洞與條件 p. 2、Table 2 (p. 7)；外形與座標 pp. 4–5；不確定度分析 §5 (p. 6)；數據圖 Figs. 13–22 (pp. 10–14) | DLR TMK 三音速風洞，$M=0.5\text{–}2.5$，測試舵面轉角 $\delta=0^\circ, \pm 10^\circ, \pm 20^\circ$（本文僅繪 $\delta=0^\circ$），惟受阻塞與天平負載限制，攻角僅涵蓋 $\alpha\le 20^\circ$（倒飛 UFN $\alpha\ge 160^\circ$；$M=1.1$ 限至 $15^\circ$），未涵蓋目標區段 $\alpha=60^\circ\text{–}90^\circ$。 | 2026-12-27 |

## search_log

搜尋日期均為 **2026-12-27**。本輪已先閱讀製作端（`docs/findings/C107_coefficient_tables_method.md` §7，NTRS 55 筆）與規格端（`docs/findings/C107_second_search_log.md`）既有紀錄，未重複完全相同之來源與查詢字串，亦未開啟任何標註「只留標題」之報告。

### A. 優先群組 1 與 2 直接存取測試（2026-12-27）

| 對象 | 來源／介面 | 存取方式 | 結果 |
| --- | --- | --- | --- |
| `AD0756499`、`ADA079292`、`AD0742232`、`ADA054349`、`ADA070250`、`ADA318705` | `apps.dtic.mil/sti/tr/pdf/<ID>.pdf` | HTTP GET（`curl`）與網頁瀏覽工具 | 6 份全數回傳 `HTTP 403`（檔案未取得，未讀封面與內文，列為「未讀」） |
| `19720005229`（`DMS-DR-1177` Vol. 1） | `ntrs.nasa.gov/api/citations/19720005229/downloads/19720005229.pdf` | HTTP GET（`curl`） | `HTTP 200`（13.3 MB, 180 pp.）；先讀 p. 1–2 確認 `Unclas`，再讀摘要與目錄確認為 Mach 8 熱傳試驗（不符） |
| `10.1007/s00348-021-03269-6`（Seltner 2021） | `elib.dlr.de/143545/1/Seltner2021_Article_AerodynamicsOfInclinedCylindri.pdf` | 經 Google 搜尋得 DLR Open Access 連結並下載 | `HTTP 200`（4.5 MB, 20 pp., Open Access）；完整閱讀（表 #4） |
| `AGARD-CP-262`（`ADA079292`） | `publications.sto.nato.int/publications/AGARD/AGARD-CP-262/AGARD-CP-262.pdf` | HTTP HEAD（`curl`） | 伺服器逾時無回應（列為「未讀」） |
| `19830036694`（`AIAA 83-0213`） | `ntrs.nasa.gov/api/citations/19830036694` | NTRS JSON API | `HTTP 200`，`distribution: PUBLIC`，`downloads: 0`（無全文檔，列為「未讀」） |
| `10.1007/s00193-011-0326-y`（Gawehn 2011 IXV） | `elib.dlr.de/62930/` 與 `link.springer.com` | HTTP GET / 網頁瀏覽 | `elib.dlr.de/62930/` 無 PDF 附件；Springer 付費牆阻擋（列為「未讀」） |
| `10.1134/S0015462807010139`（鈍錐側面襟翼） | `link.springer.com` | 網頁瀏覽 | Springer 付費牆阻擋（列為「未讀」） |

### B. Google Search 逐字查詢紀錄（2026-12-27）

| # | 區段／群組 | 引擎 | 逐字查詢字串 | 回傳結果數 | 備註 |
| --- | --- | --- | --- | --- | --- |
| 1 | 群組 1 (#3) | Google Search | `"10.1134/S0015462807010139" OR "hypersonic flow" "blunt cone" "flap" 2007 Fluid Dynamics` | 15 | 僅於 NDLI 索引見篇名，無公開全文 PDF |
| 2 | 群組 1 (#4) | Google Search | `"10.1007/s00348-021-03269-6" Seltner cylinder free-flight pdf` | 15 | 查獲 DLR `elib.dlr.de/143545` 公開全文 PDF（表 #4） |
| 3 | 群組 1 (#6) | Google Search | `"Aerodynamic forces and moments on an ogive cylinder at incidence" 290548906` | 0 | 改以不帶編號字串重查（見 #14） |
| 4 | 群組 1 (#7) | Google Search | `"AIAA 83-0213" OR "AIAA-83-0213" Miller biconic flap pdf` | 0 | 改查 NTRS（見 #12、#17） |
| 5 | 群組 1 (#8) | Google Search | `"10.1007/s00193-011-0326-y" Gawehn IXV pdf` | 15 | 僅見 ResearchGate 頁面與引用，無公開全文 PDF |
| 6 | 群組 1 (#1) | Google Search | `"AEDC-TR-73-2" OR "AD0756499" lifting body hypersonic` | 9 | 無公開 PDF 鏡像 |
| 7 | 群組 1 (#2) | Google Search | `"ADA079292" OR "Aerodynamic Characteristics of Controls" AGARD pdf` | 12 | 無 `AGARD-CP-262` 全文 PDF |
| 8 | 群組 1 (#5) | Google Search | `"AD0742232" AFATL nose cylinder` | 0 | 無公開鏡像 |
| 9 | 群組 2 (#9–11) | Google Search | `"ADA054349" OR "ADA070250" OR "AFFDL-TR-76-55" OR "ADA318705"` | 12 | 僅於威斯康辛大學圖書館目錄見 `AFFDL-TR-76-55` 摘要 |
| 10 | 群組 1 (#3) | Google Search | `"Study of the aerodynamic stability of a blunt cone with a side flap in a hypersonic flow"` | 12 | 僅見 NDLI 索引條目，無公開全文 |
| 11 | 群組 1 (#2) | Google Search | `"AGARD-CP-262" "Aerodynamic Characteristics of Controls" pdf OR ntrs OR sto.nato.int` | 13 | 未見 `AGARD-CP-262` 全文 |
| 12 | 群組 1 (#7) | Google Search | `"Miller" "83-0213" OR "biconic" "aft flap" OR "trailing-edge flap" Mach 6 10 CF4 NASA` | 5 | 未見 `AIAA 83-0213` 全文 |
| 13 | 群組 1 (#8) | Google Search | `"Gawehn" "IXV" "H2K" "Experimental investigation of the influence of the flow structure" pdf` | 13 | 僅見 ResearchGate 零散片段，無公開下載檔 |
| 14 | 群組 1 (#6) | Google Search | `"Aerodynamic forces and moments on an ogive cylinder at incidence"` | 12 | 確認刊於 *The Aeronautical Journal* Vol. 108 No. 1084，僅見摘要 |
| 15 | 群組 1/2 | Google Search | `site:ntrs.nasa.gov "AGARD-CP-262" OR "AEDC-TR-73-2" OR "AFFDL-TR-76-55"` | 2 | 僅見 `AGARD-CP-262` 中 1 篇二維跨音速分篇（`19810004507`），不符 |
| 16 | 群組 1 (#2) | Google Search | `site:publications.sto.nato.int "AGARD-CP-262" OR "Aerodynamic Characteristics of Controls"` | 9 | 僅回傳其他 AGARD 報告，無 `CP-262` |
| 17 | 群組 1 (#7) | Google Search | `site:ntrs.nasa.gov "biconic" "flap" "Miller" "Mach 6" "Mach 10"` | 4 | 確認 NTRS `19830036694` 無可下載檔案 |
| 18 | 群組 1 (#8) | Google Search | `site:elib.dlr.de "IXV" "Gawehn" "H2K"` | 10 | 未見 IXV 2011 全文 PDF |
| 19 | 群組 1/2 | Google Search | `site:archive.org "AD0756499" OR "ADA079292" OR "AD0742232" OR "ADA054349" OR "ADA070250" OR "ADA318705"` | 0 | Internet Archive 無上述 6 份 DTIC 報告 |
| 20 | 群組 3 (區段 1) | Google Search | `"HL-20" "body flap" OR "elevon" "Mach 6" OR "Mach 10" "angle of attack" wind tunnel site:ntrs.nasa.gov` | 1 | 僅目錄清單，改以 NTRS API 查短詞 |
| 21 | 群組 3 (區段 1) | Google Search | `"X-33" OR "X-34" "body flap" "Mach 6" OR "Mach 10" "angle of attack" wind tunnel site:ntrs.nasa.gov` | 0 | 改不限站重查（見 #27–28） |
| 22 | 群組 3 (區段 1) | Google Search | `"space shuttle" "body flap" "elevon" "Mach 6" OR "Mach 8" OR "Mach 10" "angle of attack" "40" OR "50" force moment site:ntrs.nasa.gov` | 18 | 查得太空梭飛行辨識與熱傳報告（飛行辨識非風洞量測） |
| 23 | 群組 3 (區段 2) | Google Search | `"blunt cone" OR "ogive-cylinder" "pitching moment" "Mach 6" OR "Mach 8" OR "Mach 10" "angle of attack" "60" OR "90" site:ntrs.nasa.gov` | 4 | 未見合體高攻角報告 |
| 24 | 群組 3 (區段 3) | Google Search | `"recoverable booster" OR "ballistic booster" "body alone" OR "component buildup" "angle of attack" "60" "90" wind tunnel site:ntrs.nasa.gov` | 0 | 改以 NTRS API 短查詢 |
| 25 | 群組 3 (區段 3) | Google Search | `"body-alone" "body-tail" OR "body-fin" "angle of attack" "90" "Mach" wind tunnel pitching moment pdf` | 9 | 多為 Missile DATCOM / M3HAX 方法驗證論文，無新公開風洞全文 |
| 26 | 群組 3 (區段 3) | Google Search | `"slender body" "fins" OR "wings" "angle of attack" "60" "90" "Mach 0." OR "Mach 1." wind tunnel normal force pitching moment pdf` | 9 | 多為 CFD 綜述或模型火箭手冊 |
| 27 | 群組 3 (區段 1) | Google Search | `"HL-20" "body flap" OR "elevon" "Mach 6" OR "Mach 10" NASA TM OR TP pdf` | 9 | 查獲 `AIAA 2000-0900`（X-34，表 #17）公開 PDF |
| 28 | 群組 3 (區段 1) | Google Search | `"X-33" "body flap" "Mach 6" OR "Mach 10" wind tunnel force moment NASA pdf` | 9 | 查獲 Murphy 等 1999 X-33（後於 NTRS `20040087108` 下載，表 #13） |
| 29 | 群組 3 (區段 1) | Google Search | `"Space Shuttle" "body flap" "elevon" "Mach 6" OR "Mach 8" OR "Mach 10" "NASA TN" OR "NASA TM" OR "NASA TP" wind tunnel` | 9 | 查獲 `DMS-DR-2127`（NTRS `19740020232`，表 #14） |
| 30 | 群組 3 (區段 2) | Google Search | `"spherically blunted cone" OR "blunt cone" "pitching moment" "Mach 6" OR "Mach 8" OR "Mach 10" "angle of attack" wind tunnel pdf` | 15 | 多為膠囊零攻角激波脫體或噴流干擾，不符 |
| 31 | 群組 3 (區段 2) | Google Search | `"ogive-cylinder" OR "cone-cylinder" "center of pressure" "Mach 5" OR "Mach 6" OR "Mach 8" "angle of attack" "40" OR "60" OR "90" pdf` | 15 | 查獲 UNT Digital Library 之 `SC-R-64-1311`（`OSTI 4653868`，表 #18）公開全文 PDF |
| 32 | 群組 3 (區段 3) | Google Search | `"CALLISTO" OR "RETALT" "wind tunnel" "fins" OR "flaps" "angle of attack" "Mach" force moment pdf` | 15 | 查獲 `EUCASS2019-0350`（表 #20，已讀確認攻角 $\le 20^\circ$ 不符） |
| 33 | 群組 3 (區段 3) | Google Search | `"DMS-DR-" "body alone" OR "body only" "fins" "angle of attack" "60" OR "80" OR "90" site:ntrs.nasa.gov` | 0 | 改以 NTRS API 查詢 |

### C. NASA NTRS API、OSTI API、OpenAlex API 逐字查詢紀錄（2026-12-27）

| # | 區段 | 來源／API | 逐字查詢字串 | 總結果數 | 備註 |
| --- | --- | --- | --- | --- | --- |
| 34 | 區段 1 | NTRS API | `HL-20 body flap Mach 6 Mach 10` | 0 | 長字串 0 筆，縮短重查（#45、#64） |
| 35 | 區段 1 | NTRS API | `X-33 body flap elevon Mach 6 Mach 10` | 0 | 縮短重查（#46、#63） |
| 36 | 區段 1 | NTRS API | `X-34 elevon body flap Mach 6` | 0 | 縮短重查（#47） |
| 37 | 區段 1 | NTRS API | `space shuttle orbiter body flap Mach 8 wind tunnel` | 9 | 查獲 `NASA-TM-109179`（`19950017977`，表 #16）等 |
| 38 | 區段 1 | NTRS API | `lifting body flap effectiveness Mach 6 Mach 10 angle of attack` | 1 | `AIAA 86-0271`（`19860035044`，`dl=0` 無下載檔） |
| 39 | 區段 2 | NTRS API | `spherically blunted cone pitching moment Mach 6 angle of attack` | 0 | 縮短重查（#50） |
| 40 | 區段 2 | NTRS API | `hemisphere cylinder pitching moment Mach 6 Mach 8 angle of attack` | 0 | — |
| 41 | 區段 2 | NTRS API | `ogive cylinder center of pressure Mach 6 Mach 8` | 2 | 1 筆為 CFD 計算（`AIAA 80-1410`）、1 筆為 Mach 1.61–2.01 粗糙度（不符） |
| 42 | 區段 3 | NTRS API | `ballistic recoverable booster body fins Mach 0.6 Mach 1.2` | 0 | 縮短重查（#53、#56） |
| 43 | 區段 3 | NTRS API | `cylindrical booster fins angle of attack 90 subsonic transonic` | 0 | — |
| 44 | 區段 3 | NTRS API | `body-tail missile angle of attack 90 Mach 0.6 Mach 1.2` | 0 | 縮短重查（#54） |
| 45 | 區段 1 | NTRS API | `HL-20 hypersonic flap` | 1 | `NASA/TM-1999-209357`（製作端 H 組已收錄） |
| 46 | 區段 1 | NTRS API | `X-33 body flap Mach` | 0 | 改查作者題名（#63） |
| 47 | 區段 1 | NTRS API | `X-34 elevon Mach 6` | 1 | `NASA-TM-X-3470`（`19770014424`，僅壓力分布，無力矩） |
| 48 | 區段 1 | NTRS API | `HL-10 hypersonic flap` | 1 | `NASA/TM-1999-209357`（已收錄） |
| 49 | 區段 1 | NTRS API | `X-24B hypersonic flap` | 0 | — |
| 50 | 區段 2 | NTRS API | `blunt cone pitching moment Mach 6` | 1 | `NASA-CR-187032`（純網格與 CFD 計算） |
| 51 | 區段 2 | NTRS API | `sphere-cone pitching moment Mach 10` | 0 | — |
| 52 | 區段 3 | NTRS API | `recoverable booster fins angle of attack` | 1 | `DMS-DR-1242`（製作端 2c Z 組與規格端已收錄） |
| 53 | 區段 3 | NTRS API | `body-tail angle of attack 90` | 10 | 查獲 `NASA-TM-89112`（`19870018194`，表 #19） |
| 54 | 區段 3 | NTRS API | `ogive cylinder fins angle of attack 90` | 0 | — |
| 55 | 區段 3 | NTRS API | `ballistic booster wind tunnel fins` | 0 | — |
| 56 | 區段 1 | OpenAlex API | `hypersonic body flap wind tunnel pitching moment angle of attack` | 失敗（HTTP 429） | API 限流，未取得結果 |
| 57 | 區段 1 | OpenAlex API | `HL-20 OR X-33 OR X-38 hypersonic flap wind tunnel force moment` | 失敗（HTTP 429） | API 限流，未取得結果 |
| 58 | 區段 2 | OpenAlex API | `blunt cone OR ogive cylinder hypersonic pitching moment high angle of attack` | 失敗（HTTP 429） | API 限流，未取得結果 |
| 59 | 區段 3 | OpenAlex API | `slender cylinder fins high angle of attack 90 subsonic transonic wind tunnel` | 失敗（HTTP 429） | API 限流，未取得結果 |
| 60 | 區段 1 | OSTI API | `hypersonic flap wind tunnel pitching moment` | 42 | 前 5 筆為 WMLES CFD 模擬與量測技術綜述，無新風洞力矩表 |
| 61 | 區段 2 | OSTI API | `blunt cone pitching moment hypersonic angle of attack` | 88 | 前 5 筆為感測器、代理模型與 CFD 模擬 |
| 62 | 區段 3 | OSTI API | `cylinder fins angle of attack 90 wind tunnel` | 2182 | 前 5 筆含 1 筆 CFD 代理模型（OSTI 2006275）及非氣動年報 |
| 63 | 區段 3/1 | NTRS API | `Space Shuttle Orbiter Angles of Attack 20 90` | 2 | 查獲 `NASA-TM-89112`（表 #19）與 `NASA-TM-72661-VOL-8`（`19850004559`，表 #15） |
| 64 | 區段 1 | NTRS API | `X-33 Hypersonic Aerodynamic Characteristics Murphy` | 5 | 查獲可下載全文 `20040087108`（`AIAA-99-4162`，表 #13） |
| 65 | 區段 1 | NTRS API | `HL-20 Mach 6 flap` | 1 | `NASA-TM-4697`（`19960013916`，馬赫數僅 1.6–4.5，未達馬赫 5） |

## 推導與類比說明

### 一、各【類比】項目之參考系統與相似性理由

1. **表 #4（Seltner 等 2021，`10.1007/s00348-021-03269-6`）— 區段 2 類比**：
   - **參考系統**：無支桿干擾之自由飛圓柱（$L/D=2$，平頭無鼻錐）與凹腰圓柱於 DLR H2K $M=7.0$、$\alpha=0^\circ\text{–}90^\circ$。
   - **相似性與限制**：涵蓋高超音速大攻角（含 $30^\circ\text{–}90^\circ$）圓柱之升力、阻力與俯仰力矩完整量測，可用以校核圓柱筒身於大攻角下之壓力中心與力矩行為；惟長徑比僅 $L/D=2$ 且無尖拱／鈍錐鼻段，非鼻錐加圓柱合體之直接量測。
2. **表 #13（`AIAA-99-4162`，X-33，NTRS `20040087108`）— 區段 1 類比**：
   - **參考系統**：X-33 升力體（0.007 縮尺），附雙迎風面機身襟翼與斜翼升降副翼，於 NASA LaRC Mach 6 Air、Mach 10 Air、Mach 6 $\text{CF}_4$、Mach 20 He 測試。
   - **相似性與限制**：包含「僅機身」對比「加襟翼／翼」之完整部件疊加（configuration build-up）俯仰力矩量測（$\alpha=20^\circ\text{–}50^\circ$，Fig. 11），且同時提供空氣與 $\text{CF}_4$（高密度比真實氣體模擬）之機身襟翼控制效能與明確天平誤差（Table 5）；惟機身為扁平升力體而非圓柱筒身，襟翼位於尾端而非圓柱側面。
3. **表 #14（`DMS-DR-2127` / `NASA TM X-71954`，NTRS `19740020232`）與表 #15（`NASA-TM-72661-VOL-8`，NTRS `19850004559`）— 區段 1 類比**：
   - **參考系統**：Rockwell 139-B 與 140A/B 0.010 縮尺太空梭軌道器，分別於 $M=10.32/10.37$（$\alpha=12^\circ\text{–}36^\circ$）與 $M=5.97$（$\alpha=15^\circ\text{–}35^\circ$）量測升降副翼與機身襟翼偏轉之六分量力與力矩（附完整附錄數值表與模型幾何表）。
   - **相似性與限制**：屬高超音速大攻角機身襟翼／後緣控制面之經典風洞資料，與製作端既有 I、J 組屬同系列構型；惟為有翼軌道器，非圓柱側面襟翼。
4. **表 #16（`NASA-TM-109179`，NTRS `19950017977`）— 區段 1 類比**：
   - **參考系統**：太空梭軌道器機身襟翼下表面加裝垂直偏航控制翼於 Mach 10、$\alpha=20^\circ\text{–}40^\circ$ 之六分量天平量測（含明確天平不確定度）。
   - **相似性與限制**：提供高超音速高攻角下迎風面機身襟翼區域之附加面增量力與力矩量測；惟為有翼軌道器構型，且主要量測偏航控制翼偏轉 $90^\circ$ 之增量。
5. **表 #17（`AIAA 2000-0900`，X-34）— 區段 1 類比**：
   - **參考系統**：X-34 翼身可重複使用運載器，於 NASA LaRC Mach 6（$\alpha$ 達 $36^\circ$）與 Mach 10 風洞測試升降副翼與機身襟翼偏轉。
   - **相似性與限制**：為翼身組合體尾端機身襟翼與升降副翼之高超音速風洞試驗；惟本論文僅繪出 $\alpha=6^\circ, 20^\circ$ 代表圖，完整高攻角表需查 X-34 氣動資料庫。
6. **表 #18（`SC-R-64-1311`，`OSTI 4653868`）— 區段 2 類比**：
   - **參考系統**：Sandia 公開彙編專論，收錄多種尖／鈍頭錐於 $M\ge 5$ 與大攻角（如 $30^\circ/35^\circ/40^\circ$ 鈍錐至 $\alpha\approx 40^\circ$）之俯仰力矩與壓力中心實驗數據。
   - **相似性與限制**：涵蓋高超音速鈍錐大攻角力矩，惟不含圓柱後段且為二次彙編，使用前須回查其所引原始報告。
7. **表 #19（`NASA-TM-89112`，NTRS `19870018194`）— 區段 3 類比**：
   - **參考系統**：0.00986 縮尺太空梭軌道器於 NASA LaRC UPWT 在有效馬赫數 $M=1.80, 2.00$（及 $2.40\text{–}4.60$）、$\alpha=20^\circ\text{–}90^\circ$ 之升降副翼與機身襟翼單獨／組合偏轉六分量量測。
   - **相似性與限制**：明確覆蓋區段 3 之 $\alpha=60^\circ\text{–}90^\circ$ 與 $M=1.80\text{–}2.00$（上緣），且提供多組襟翼／升降副翼單獨與組合偏轉之俯仰力矩與配平數據；惟構型為三角翼軌道器而非細長圓柱機身，且 $M=1.60$ 因風洞壁面反射震波干擾而無效，低於 $M=1.80$ 之跨／次音速段仍缺乏本報告數據。

### 二、CFD 計算結果（單獨列出，不計入直接量測）

| 編號 | 來源報告 | 構型與條件 | 求解器／方法 | 備註 |
| --- | --- | --- | --- | --- |
| CFD-1 | Seltner 等 2021（表 #4，`elib.dlr.de/143545`） | 圓柱與凹腰圓柱，$M=7.0$，$\alpha=0^\circ\text{–}90^\circ$ | NASA Cart3D（無黏）與 US3D（Navier–Stokes / DES97） | 僅作比較用途（Figs. 6–7, 13, 15），不計入量測。 |
| CFD-2 | Murphy 等 1999（表 #13，`AIAA-99-4162`） | X-33 升力體，$M=4.63, 6, 10$，$\alpha=20^\circ\text{–}50^\circ$ | NASA LAURA（層流／黏性）與 GASP | Figs. 4, 6(a), 8, 10(d)，不計入量測。 |
| CFD-3 | Marwege 等 2019（表 #20，`EUCASS2019-0350`） | CALLISTO `CAL1B`，$M=0.5\text{–}2.5$，$\alpha\le 20^\circ$ / $\ge 160^\circ$ | DLR-TAU | 與 TMK 風洞結果並列比較（Figs. 13–20），不計入量測。 |

## 給製作端的建議

1. **三方查找彙整狀態**：
   - **高超音速段（區段 1、2）**：本輪作為三方查找之第三份獨立報告，仍**未找到**「圓柱筒身側面大片襟翼於 $M\ge 5, \alpha\ge 30^\circ$」或「鼻錐加圓柱於 $M\ge 5, \alpha\ge 30^\circ$ 含俯仰力矩」之公開直接量測，但成功打開前兩輪未讀之 **Seltner 等 2021 圓柱自由飛全文**（DLR `elib.dlr.de/143545`）與 **Sandia `SC-R-64-1311`**（`OSTI 4653868`），並新增 X-33 部件疊加（`AIAA-99-4162`）及多份太空梭軌道器高超音速襟翼報告（`DMS-DR-2127`、`NASA-TM-72661-VOL-8`、`NASA-TM-109179`）作為類比候選。因優先群組 1 仍有 7 份（DTIC 3 份、付費期刊 3 份、AIAA 83-0213 1 份）為「未讀」，依規則標註為「沒有找到直接量測；有類比；另有未讀」。
   - **低速段（區段 3，$M=0.2\text{–}2.0, \alpha=60^\circ\text{–}90^\circ$，裁定 83、88、91）**：
     - 成功打開規格端先前轉址失敗之 `DMS-DR-1177` 第 1 冊（NTRS `19720005229`），**確認其為馬赫 8 熱傳試驗、無力／力矩量測**，可自低速段未讀清單移除。
     - 其餘 3 份 DTIC 報告（`ADA054349`、`ADA070250`、`ADA318705`）仍受 HTTP 403 限制而維持「未讀」。
     - 新增公開類比 `NASA-TM-89112`（NTRS `19870018194`），涵蓋 $M=1.80, 2.00$ 與 $\alpha=20^\circ\text{–}90^\circ$ 之升降副翼與機身襟翼控制面增量；並確認 `NASA-TM-89112` 參考文獻 3（`NASA TM-86303`）記載同系列次音速高攻角軌道器研究，製作端日後如需補查 $M<1.80$ 次音速類比可優先檢索該編號。
2. **讀數凍結原則**：本交付檔嚴格遵守裁定 49，未抄錄任何氣動係數數值；名單與比對點經監督端凍結後，再由製作端依原報告頁碼與附錄表自行讀數。

## 審查回覆

（待監督端審查後填寫。）
