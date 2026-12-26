# C107 搜尋紀錄：三方中的第二份（規格端）

- 日期：2026-12-23（台北），06:42 到約 07:05，兩輪。第二輪依監督裁定 51 找 AIAA 83-0213 全文與 X-38 機身襟翼。
- 監督裁定 51：量測名單已凍結為十組，這裡找到的只當「有沒有直接量測」的證據，不加進名單。
- 工具：網頁搜尋（多數查詢限定網站）與網頁讀取代理。部分內容由代理讀掃描 PDF 後摘要，標「部分讀過」的沒有逐頁看完。
- 規則：只記有沒有這份量測、頁碼、外形與條件、自述誤差。沒有抄係數值，也沒有寫計算和量測的差別。沒有查星艦飛行新聞，沒有碰 Flight 16。
- 製作端的紀錄（NTRS，55 個查詢）在 `c107-method` 分支的 `docs/findings/C107_coefficient_tables_method.md` 第 7 節。這份優先查 DTIC、AIAA、ESA、DLR 與期刊。

## 結論

**目前沒有找到直接量測，但這一份還不能算「找不到」**，因為有幾份看起來有關的報告打不開（見第 4 節）。依 §16.1 規則 10，打不開不算找不到。

| 題目 | 條件 | 結果 |
|---|---|---|
| 1. 襟翼 | 圓柱機身側面的大片襟翼，馬赫 5 以上、高攻角，力矩或鉸鏈力矩 | 沒有找到。最接近的是X-38、IXV 升力體與太空梭的機身襟翼 |
| 2. 鼻錐加筒身 | 鼻錐接圓柱，馬赫 5 以上、攻角 30° 以上，含俯仰力矩 | 沒有找到。最接近的是平頭圓柱艙體與細長錐 |

## 1. 襟翼：讀到的資料

| 報告 | 外形與條件 | 量了什麼、頁碼 | 自述誤差 | 判斷 |
|---|---|---|---|---|
| NASA TM X-71956（ADA279440，Stone 1974），部分讀過 | 兩種太空梭軌道器，升降副翼與機身襟翼；馬赫 1.6–4.63 與 10.3；馬赫 10.3 時直支桿攻角 0–35°、彎支桿 20–50° | 六分量天平的力與力矩；外形表 Table I p.10 | 讀到的部分沒有寫 | 有翼機，不是圓柱。馬赫與攻角符合，**可當襟翼增量的類比候選** |
| AFFDL-TR-64-174（AD0611272，Kaufman 等 1965），部分讀過、掃描不清 | 平板、三角翼加機身、角錐體，附襟翼；馬赫 5、8、13、19；翼身組合的攻角範圍沒有確認 | 壓力、熱傳，兩種外形另有力、力矩與襟翼負載；圖 p.50、53、60 | 有誤差表，沒有讀出 | 不是圓柱。**有襟翼負載，值得細查** |
| NASA TM X-162（19660024050，McDevitt 與 Rakich 1959），部分讀過 | 厚三角翼與橢圓錐，後緣控制面；馬赫 0.6–6，高速段攻角 0–50° | 力、俯仰力矩、壓力中心 | 有誤差表，數字看不清 | 不是圓柱。**可當類比候選** |
| EUCASS id=5333 | ARES-H 有翼體（攻角 20–40°，馬赫 12 到 50°）；EXPERT 錐體附固定 15/20° 襟翼（馬赫 10–18，攻角 0–6°） | 天平的力與力矩，沒有鉸鏈力矩 | 未記錄 | 前者沒有量襟翼，後者攻角太小 |
| AEDC-TR-73-40（AD0759578，1973），部分讀過 | 平板與 B-9U 助推器鼻段，馬赫 8 | 只有壓力與熱傳，沒有襟翼；圖 p.3、6 | 有 | 不符 |

AEDC-TR-74-68（AD0921329）：封面標示限美國政府機關，馬赫也不符，依監督裁定 51 只留標題，不引用、不存檔，也不請 Gemini 讀。

**X-38（第二輪）：高超音速的襟翼力與力矩有量，鉸鏈力矩沒有找到。**

| 報告 | 外形與條件 | 量了什麼、頁碼 | 自述誤差 |
|---|---|---|---|
| AIAA 2000-2685（ntrs.nasa.gov/citations/20000063489，Horvath 等 2000），部分讀過 | X-38 Rev 3.1 與 8.3；空氣馬赫 6、10，CF4 馬赫 6，氦氣馬赫 20；攻角 0–50°；機身襟翼 0–30° | 六分量天平的力與力矩；馬赫 6 襟翼 25° 在 Fig. 7（約 p.7）；沒有鉸鏈力矩 | 圖上有誤差棒，讀到的文字沒有數字 |
| AIAA 97-0567（NTRS 20040100807，Campbell 等 1997），全文 | X-38 外形 0.021 縮尺；馬赫 6（空氣、CF4）與 20（氦氣）；攻角 0–50°；控制面（原文稱 elevon）0 與 25° | 六分量天平的力與力矩；外形 p.2，條件 pp.2–3；沒有鉸鏈力矩 | p.3 |
| AIAA 97-2475（20040105562）、AIAA 2001-2828 | X-38，馬赫 6 與 10，攻角 40° | 只有加熱 | 不符 |

X-38 是升力體，襟翼裝在機身尾端，不是圓柱側面，所以仍是類比，不是直接量測。

只看到摘要，全文沒讀：

- **IXV 力與力矩試驗**（Gawehn 等，DLR H2K，elib.dlr.de/62930；期刊版 10.1007/s00193-011-0326-y）：馬赫 6.0 與 8.7，攻角 20–55°，多個襟翼轉角。升力體，沒有提到鉸鏈力矩。**條件最接近的襟翼類比候選。**
- **AIAA 83-0213**（Miller 等 1983，ntrs.nasa.gov/citations/19830036694）：雙錐體附底部襟翼，空氣馬赫 6 與 10、CF4 馬赫 6，攻角 0–40°，有氣動係數。NTRS 只有摘要，沒有檔案。第二輪再找，**仍沒有找到全文**，維持「未讀」。
- Stollery 1996（Aeronautical Journal 100 卷 197–208 頁）：平板襟翼，馬赫 8.2，攻角 0–10°，只量壓力與熱傳。不符。
- EXPERT 襟翼 SCIROCCO 試驗（elib.dlr.de/78501）：只有壓力與溫度。不符。
- NAL 升力體 TR 2003（NTIS PB2005101940）：升降副翼，馬赫到約 10，摘要沒有寫攻角。

## 2. 鼻錐加筒身：讀到的資料

| 報告 | 外形與條件 | 量了什麼、頁碼 | 自述誤差 | 判斷 |
|---|---|---|---|---|
| AEDC-TR-66-162（AD0489258，Boylan 1966），部分讀過 | 平頭、圓柱身的艙體；馬赫約 9.37，低密度流；攻角 0–90° | 升力、阻力、俯仰力矩（三分量天平）；圖 pp.13–14；條件 pp.2、4 | pp.2、4、32 | **最接近**，但沒有鼻錐，而且是低密度流 |
| NOLTR 68-52（AD0832027，Feldhuhn 與 Pasiuk 1968），部分讀過 | 5° 鈍頭細長錐、2/3 次方體、兩個有內流道的錐；馬赫 6；攻角到約 54° | 天平；俯仰力矩 p.5；條件 pp.8–9、13 | p.14（攻角 ±0.30°，另有係數誤差表） | 沒有圓柱段 |
| AEDC-TDR-64-137（AD0602769），部分讀過 | HB-1、HB-2 鈍錐加圓柱；馬赫約 1.5–20；攻角只到約 21° | 俯仰力矩；外形 p.11，Table 1 p.9 | p.3 說精度引述參考價值不大 | 外形最像，攻角不夠 |
| NASA TN D-3201（19660006768） | 尖錐，氦氣馬赫 20.3，攻角 0–110° | 俯仰力矩；Table I p.16，條件 p.5 | Table II p.17 | 沒有圓柱，氣體不同 |
| AEDC-TR-76-58（ADA027027），部分讀過 | 錐加圓柱（帶尾翼），攻角 −5–90°，馬赫 0.22–2.5 | 俯仰力矩 | 未記錄 | 馬赫不符，**2b 到 2e 的低速段可能用得上** |
| 19660005467（Intrieri 1966），部分讀過 | 30° 半角尖錐與鈍錐自由飛，馬赫 11.5–34，攻角到約 44°（攻角未核對） | 阻力、俯仰力矩、動態穩定 | 係數約 ±10%，攻角約 ±0.5° | 沒有圓柱 |
| NASA TN D-5608（19700008008），部分讀過 | 球錐，馬赫 10，攻角約 15° | — | — | 不符 |

只看到摘要：**圓柱自由飛試驗**（Seltner、Willems、Gülhan 2018，elib.dlr.de/124113；期刊版 Experiments in Fluids 2021，10.1007/s00348-021-03269-6，打不開）：馬赫 7.0，量了圓柱的升力、阻力與俯仰力矩隨俯仰角的變化，摘要沒有寫攻角範圍。只有圓柱，沒有鼻錐，所以不是合體力矩的直接量測。

NASA TN D-2853（19650017042，1965）：鼻錐加圓柱加裙的多節飛彈，馬赫 6，天平量軸向力、法向力與俯仰力矩（外形 p.3，條件與誤差 p.4），攻角只到約 14.5°。攻角不夠。

NASA TN D-2854（19650017043，Ashby 與 Cary 1965），部分讀過：圓錐或半球鼻加圓柱（長 1 或 4 倍直徑）加 0–30° 裙，馬赫 6.0，六分量天平量俯仰力矩（外形 p.3，條件 p.3，誤差 p.4）。內文沒有寫攻角範圍，圖的橫軸約 −4 到 16°（掃描文字判讀，沒有看圖）。攻角不夠，**不是直接量測**。

不符、不再查：AEDC-TR-66-16（AD0631149，只有理論）、AEDC-TR-73-60（AD0762286，馬赫 2.5–4）、19670013966（馬赫 4.63 以下）。

## 3. 沒有風洞量測的論文

EUCASS2025-588、SpaceLiner MDO（Acta Astronautica 224）、CEAS 2023 Wilken、AIAA-2009-7427、EUCASS2019-630（IXV 飛行）、EUCASS2022-7249、EUCASS 2011 id=4668（資料庫說明）、DATCOM 使用手冊 AFFDL-TR-79-3032（ADA086557，方法手冊）。

第二輪另外排除：ADA339502（5° 錐附擾流片，馬赫 12，攻角 0°）、M2-F2 的 TM X-2511（馬赫 2 以下）、elib.dlr.de/187128（太空艙，攻角 10° 以下）、elib.dlr.de/204221（球與方塊）、ESA Bulletin 105（X-38 襟翼只有加熱）。

## 4. 未讀（不能算找不到）

**看起來有關，請下一位搜尋者優先試：**

- AEDC-TR-73-2 高超音速升力體（AD0756499）
- AGARD Aerodynamic Characteristics of Controls（ADA079292）
- 鈍錐側面單片襟翼的高超音速流（Springer 10.1134/S0015462807010139）
- IXV 試驗全文、AIAA 83-0213 全文（第 1 節）
- AFATL 鼻錐加圓柱（AD0742232）：依監督裁定 51 補開，網站回傳錯誤，馬赫與攻角不明
- 圓柱自由飛試驗的期刊版全文（第 2 節）
- 「Aerodynamic forces and moments on an ogive cylinder at incidence」（ResearchGate 290548906，馬赫數不明）
- NAVWEPS 1488 第 3 冊（AD0613056，飛彈空氣動力手冊）
- X-38 整合氣動力（Aerospace Science and Technology 1999，Labbe 等，只有摘要）、X-38 氣動資料庫 JSC-28854（由代理摘要提到，沒有核對）
- AIAA 10.2514/3.11172、ESA 2009ESASP.659E..71T、雙錐襟翼論文（Semantic Scholar）

**其他打不開的：** DTIC AD0864331、ADA009865、AD0868237、AD0300229、AD0460154、AD0849011、ADA058141、ADA284057；Cranfield ARC-CP-657；OSTI 4653868（只有錐體）。

**搜尋結果看到、沒有開的：** AD0386573、ADB012970、ADA101210、ADA455599（NASA CR-362）、AD0807311（Saturn V 與 IB 力試驗）、AD0680396、AD0448220、AD0474776、AD0848796、ADA375056；Springer 10.1007/s11431-012-4760-6（高超音速飛行器高攻角特性）；北航學報 10.7527/S1000-6893.2020.24058（標題是數值模擬）。

原因：DTIC 有些檔案對自動讀取回傳錯誤，AIAA 與 Springer 要付費，OSTI 與 Cranfield 讀不到存取規則。

## 5. 搜尋範圍與關鍵字主題

**限制：這份只有主題，沒有逐字的查詢字串與結果數**（監督裁定 51 第 6 節同意不重跑）。之後的搜尋一開始就要記逐字字串與結果數。

**頁碼限制**：標「部分讀過」的頁碼來自讀取代理的摘要，引用前要核對原頁。

- 網站：dtic.mil、arc.aiaa.org、elib.dlr.de、eucass.eu、esa.int、adsabs、link.springer.com、sciencedirect.com、mdpi.com、arxiv.org、cambridge.org、osti.gov、aerade（Cranfield）、semanticscholar、JAXA 與 J-STAGE、NATO STO、NTRS；另有兩次沒有限定網站。
- 襟翼：機身側襟翼與鉸鏈力矩、高攻角圓柱；腹部朝下再入的上面級襟翼；EXPERT 與 IXV 襟翼天平；太空梭升降副翼與機身襟翼鉸鏈力矩（AEDC）；AGARD 控制面；HYFLEX、HOPE-X；類似星艦外形的襟翼風洞試驗。
- 鼻錐加筒身：鈍錐加圓柱、尖拱加圓柱在馬赫 8 到 90° 的靜態穩定；半球加圓柱高攻角；錐加圓柱加裙的高攻角力矩（NOLTR）；可回收助推器再入；Allen–Perkins 橫流；CALLISTO、RETALT；翻滾中的廢棄級圓柱；ARC、RAE；AEDC-TR-66-16。
- 第二輪：AIAA 83-0213 題名；X-38 機身襟翼的力、力矩、鉸鏈力矩（Langley、ONERA S4、DLR H2K、HEG）；X-24A、SV-5、PRIME 襟翼鉸鏈力矩；鼻錐圓柱馬赫 6–10 攻角 30–90°；圓柱自由飛；大學典藏（MIT、TU Delft、TUM、Southampton、Glasgow、Cranfield、NPS、Maryland、Virginia Tech、AFIT、RWTH）。大學典藏那一次沒有相關結果。
- 沒有查：付費資料庫內的全文、俄文與中文期刊的原文檢索。

---

# 第三輪：低速段（馬赫 0.2–2.0，監督裁定 83、88）

- 日期：2026-12-24（台北），22:20 到約 22:35。
- 前兩輪只查馬赫 5 以上，**馬赫 0.2–1.2 與 1.2–2.0 都沒有查過**，所以這輪整段一起查。
- 題目：馬赫 0.2–2.0、攻角 60–90°，長筒機身加襟翼或短翼的力與力矩增量（要同時有「只有機身」與「加翼」兩種）。
- 工具：網頁搜尋（全部限定網站）與網頁讀取代理。內容由代理讀掃描 PDF 後摘要，**沒有逐頁核對，引用前要看原頁**。
- 沒有抄係數值，沒有查星艦飛行新聞，沒有碰 Flight 16。

## 結論

**沒有找到圓柱側面大襟翼的直接量測。但找到一份很接近的類比，而且條件落在這個範圍裡，所以不能寫「找不到」。** 監督裁定 91（12/24）：機身加進 2b 比對；翼只用來放寬低速段推論值，不能放行。三方查完後寫「沒有找到直接量測；有類比，已用來放寬；另有 n 份未讀」。規格端這一方的查找算完成。

DMS-DR-1228（NASA CR-120069，1972 年 6 月，ntrs.nasa.gov/citations/19720019153），波音 979-145 彈道式回收助推器，比例 0.008899：
- 測試組合表列有只有機身（B1）與加翼（B1V2、B1S1V1），所以可能可以相減得到翼的增量。V1、V2 是兩種面積的翼。
- 摘要寫馬赫 0.6–4.0；圖上標 0.60、0.80、0.90、0.95、1.05、1.10、2.00、2.70、3.51、3.98。**1.10 與 2.00 之間沒有點。**
- 攻角 50–85°（側滑 0）。六分量天平，有俯仰力矩。條件表 p.12，外形 p.6，尺寸 pp.15–20，圖 pp.25–29。
- 自述誤差：Table I 掃描看不清。
- 還沒確認：每一組在哪些馬赫數真的測過、翼在機身的哪個位置、只有機身那一組的底部條件是否相同。
- 製作端在 2c 的紀錄提過這一份（`C107_2c_booster_method.md` 第 373 行，因為攻角只有 50–85° 而沒有用），2b 襟翼的做法裡沒有看到它。

## 其他讀到的

| 報告 | 外形與條件 | 判斷 |
|---|---|---|
| DMS-DR-1242（NASA CR-120042，19720019151） | 錐、圓柱、裙、尾翼的參數模型，有翼與無翼都測；馬赫 1.96、2.74、4.96；攻角 50–90°；天平；條件與誤差 p.11，外形 p.6 | 有增量，但最低是馬赫 1.96，只碰到上緣。製作端 2c 已列為 Z 組 |
| AEDC-TR-76-58（ADA027027） | 兩種細長飛彈，都有四片尾翼；馬赫 0.22–2.5；攻角 −5 到 90°；天平；誤差 pp.6、12、13 | 馬赫與攻角都符合，但沒有看到只有機身的組合，不能相減 |
| NASA TM X-3130（19750011109） | 長徑比 7 圓柱加全長側板；馬赫 0.6–2.0；攻角 0–58°；天平 | 攻角不到 60° |
| NASA TM X-3309（19760007992） | 圓柱加薄翼；馬赫 0.6–2.0；攻角 0–58° | 攻角不到 60°；製作端已列為 O 組 |
| DMS-DR-1213（CR-120031，19720013173） | 有翼助推器；馬赫 0.6–4.96；攻角約 −10 到 60°（文字辨識，不確定） | 攻角不到 60° 以上 |
| NASA TM X-168（19650003093） | 三角翼加機身；馬赫 0.4–0.9；攻角約 −2 到 93° | 不是長筒機身，沒有看到只有機身的組合 |
| NASA TM X-3437、TM X-3438 | 鼻錐前段，馬赫 0.1–0.7，攻角 0–88° | 沒有翼（只有鼻端小條板） |
| NASA CR-124090（19730010135），部分讀過 | 太空梭助推器與軌道器的整理；助推器馬赫 0.4–1.2 | 讀到的部分攻角最大 50° |
| NASA TR R-474、TN D-7228 | 計算方法 | 不是新的量測 |
| NASA CR-134402、CR-147645 | 固體助推器，沒有翼 | 不能相減 |
| DMS-DR-1254、TM X-491 | 軌道器；水星太空艙 | 外形不符 |

## 未讀（不算找不到）

- DTIC：ADA054349、ADA070250（AFFDL-TR-76-55）、ADA318705，讀取工具回傳錯誤。
- ADA051797：依監督裁定只留標題，不讀、不引用，也不請 Gemini 讀（這輪有試開，失敗，沒有讀到內容）。
- DMS-DR-1177 第 1 冊（19720005229），轉址太長讀不到。
- 封面標機密字樣，依規則只留標題：TM X-451（19630004032）、TM X-65（19630002677，馬赫 6.8）。
- 搜尋結果看到、沒有開：DMS-DR-1079、1029、1030、1035、1055、1126，19720020276，19710022735，19660024033，ADA336653、ADA422334、ADA212522，以及其他只看標題判斷不符的。
- 德文、俄文、中文期刊與付費資料庫沒有查。

## 逐字查詢字串與結果數（每次最多顯示 10 筆）

| # | 限定網站 | 查詢字串 | 結果 |
|---|---|---|---|
| 1 | ntrs.nasa.gov | wind tunnel fin-body normal force pitching moment increments angle of attack 60 to 90 degrees Mach 0.2 to 2.0 cylindrical body low aspect ratio fins | 10 |
| 2 | ntrs.nasa.gov | shuttle booster reentry configuration high angle of attack 60 to 90 degrees transonic wind tunnel body with fins or strakes force moment Mach 0.6 to 2.0 | 10 |
| 3 | dtic.mil | missile body-tail configuration angles of attack to 90 degrees transonic aerodynamic forces moments wind tunnel component buildup AEDC | 10 |
| 4 | ntrs.nasa.gov | ogive-cylinder with wings and tails angle of attack 0 to 90 degrees Mach 0.6 to 2.0 experimental aerodynamic characteristics Jorgensen | 10 |
| 5 | arc.aiaa.org | cylindrical body with side-mounted flaps broadside flow normal force pitching moment wind tunnel Mach 1.2 to 2.0 high incidence missile fins 90 degrees | 10 |
| 6 | ntrs.nasa.gov | solid rocket booster reentry static stability wind tunnel angles of attack to 180 degrees with fins strakes drag brakes transonic | 10 |
| 7 | dtic.mil、elib.dlr.de、cranfield.ac.uk、sto.nato.int | body fin interference high angle of attack up to 90 degrees supersonic Mach 1.5 2.0 fin loads body carryover experiment | 10 |
| 8 | ntrs.nasa.gov | DMS-DR space shuttle flyback booster aerodynamic characteristics angle of attack 90 degrees canard wing tail component buildup transonic supersonic Mach 1.2 1.46 1.96 | 10 |
| 9 | ntrs.nasa.gov、dtic.mil | expendable booster recovery fins drag flaps cylinder broadside entry 90 degrees angle of attack wind tunnel test static stability subsonic | 10 |
| 10 | elib.dlr.de、arc.aiaa.org、eucass.eu、sciencedirect.com、mdpi.com、link.springer.com | belly-flop reentry vehicle cylindrical body fore and aft flaps wind tunnel subsonic transonic force moment measurement angle of attack 90 degrees flap deflection | 10 |
| 11 | ntrs.nasa.gov | Boeing ballistic recoverable booster model 979-145 wind tunnel re-entry stability body fins angle of attack subsonic transonic space shuttle DMS-DR | 10 |
| 12 | ntrs.nasa.gov | pressure-fed ballistic recoverable booster fins flare high angle of attack 50 to 90 degrees static stability MSFC 14 inch trisonic wind tunnel Mach 1.2 1.46 parametric | 10 |
| 13 | ntrs.nasa.gov、cranfield.ac.uk、dtic.mil | cylinder with fins or flat plates low speed wind tunnel angle of attack 0 to 90 degrees normal force pitching moment finned body subsonic incompressible missile tail | 10 |

第 5、10 筆的結果只看標題，沒有逐篇開啟。
