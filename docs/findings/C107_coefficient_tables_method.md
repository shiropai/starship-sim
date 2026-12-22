# C107 全速域係數表：做法（依裁定 49、50 改寫；還沒有讀任何係數，也沒有算任何係數）

2026-12-23，製作端。規格：§3.5、§3.9 A、§16.9 C107「亞、跨、超、高超音速，含 α、β 與阻尼導數，襟翼與格柵翼力矩；
每個表附來源；表外回報錯誤」。

## 1. 現況
- 有：多維插值表（C16，表外不外插）、修正牛頓面元法（C14）、稀薄流橋接（C81、C107 第 1 部分）、
  SU2 v8.6（C12、C13 驗證過）、全堆疊零攻角阻力（C28，軸對稱 Euler）。
- 沒有：任何含攻角的係數表、力矩、襟翼、格柵翼、阻尼導數。
- 外形全部是近似：直徑與長度有來源，襟翼與格柵翼尺寸是照片估計（`data/models/dimensions.yaml`，非正規），
  所以係數一律標 `simulated`，註明「近似外形」。

## 2. 分段（各自一個 PR）
| 段 | 內容 | 方法 | 給誰用 |
|---|---|---|---|
| 2a | Ship 馬赫 5 以上：機身加四片襟翼，α 0–90°、β、襟翼角 | 修正牛頓面元，各片分開 | C111、C136、C50 配平 |
| 2b | Ship 馬赫 5 以下腹部朝下，到翻轉前 | 三維 SU2 Euler；大攻角分離流 Euler 算不出來，需要量測類比 | C136 |
| 2c | 助推器尾部朝前，格柵翼 | 高超音速用面元；其餘用機身 SU2 加格柵翼量測類比（`data/reference/c111/sources.yaml`） | C135 |
| 2d | 全堆疊上升，小攻角 | 細長體加橫流（TR R-474）與 SU2 比對 | C111 |
| 2e | 阻尼導數 | 牛頓法的準定常旋轉項；馬赫 5 以下先找量測類比 | C111 |

先做 2a：它不需要新的 CFD。它很可能無法縮小 C50 的攻角範圍，不當成 C50 的解法（裁定 49）。
C101 未完成不擋開始與合併，只擋 C107 打勾；2b 到 2e 各自先送做法。

## 3. 2a 的內容（裁定 49 第 3 節）

1. **表存 C_p,max = 1 的值**：力與力矩只和外形、α、β、襟翼角有關，沒有馬赫軸。C_p,max 由當時狀態另算。
2. **C_p,max 用平衡空氣正激波**（`data/reference/c76/equilibrium_air.csv`），γ = 1.4 並列。高馬赫時 C_p,max ≈ 2 − ρ∞/ρ₂【推導】：
   密度比 14 得 1.929，18 得 1.944，和監督端的 1.93–1.94 相同；γ = 1.4、馬赫 20 是 1.837。和風洞比對時用風洞的馬赫數與 γ = 1.4。
3. **力矩對固定的機身站位**，不對重心。另外輸出每片襟翼對自己鉸鏈軸的力矩。
4. **機身與四片襟翼分開存**。測試證明各自相加（含遮蔽）等於整體一起算；不相等就改存整體。
5. **襟翼轉角是表的軸**，用全範圍，不選值。尺寸用 `dimensions.yaml`，配平連尺寸的兩端一起跑。
   缺口：該檔只有襟翼的根部、尖端、展長與厚度，沒有鉸鏈的站位與方向。做法見 `C107_flap_hinge_method.md`。

**忽略項（都寫進表的說明）**

| 忽略 | 大小 |
|---|---|
| 背風面壓力取 0 | 真空極限 C_p = −2/(γM²)：馬赫 5 是 −0.057，6.86 是 −0.030，10.46 是 −0.013 |
| 摩擦力 | 風洞：層流平板上界 π·1.328/√Re，2–8 吋模型是 0.003–0.008。Ship：每個狀態並列估算 |
| 真實氣體與馬赫數對力矩 | 牛頓法算不出來。太空梭首飛的俯仰力矩比飛行前預測多約 +0.03，機身襟翼轉角約為預期的兩倍（NASA-TM-112155）。列為配平的主要不確定度 |
| 襟翼與機身的激波交會、鉸鏈前分離、縫隙流 | 沒有數值；襟翼標未驗證的理由之一 |
| 稀薄流 | 不混進表；由第 1 部分的橋接處理 |

**軸向力**：α < 15° 一律只報告。α ≥ 15° 時，D-840 的摩擦上界（0.003–0.006）小於它自述的阻力誤差 0.012，所以風洞比對不必再加界線。

## 4. 量測組與點（讀數前凍結）

找的條件：鈍頭錐或尖拱加圓柱、馬赫 5 以上、攻角 30° 以上、有力矩。只找一輪，**沒有找到同時符合全部條件的報告**。
找到的是可以分部件比的：錐加圓柱只有力（D-840），圓錐有力矩（D-1606）。
裁定 50 後用同一標準重查：HL-20 與兩份太空梭報告都符合五項條件（襟翼尺寸、鉸鏈位置、轉角、力矩參考點與長度、馬赫 5 以上且攻角 30° 以上），
加入為 H、I、J，**共十組**。

| 代號 | 報告 | 外形與條件 | 用來定誤差範圍 | 只報告 |
|---|---|---|---|---|
| A | NACA TN 3861 | 直徑 0.5 吋圓柱，馬赫 6.86 | C_N（由 C_L、C_D 換算） | C_A；直徑 5/16、5/8 吋的長徑比測試；壓力分布 |
| B | NASA TM X-1487 | 長徑比 2 圓柱，馬赫 10.46 | 前端蓋平板的 C_N、壓力中心 | 前端內凹的結果；C_A |
| C | NASA TN D-840 | 半角 5、10、15、20° 尖錐加長徑比 6 圓柱，馬赫 6.83 | C_N、C_A（由 C_L、C_D 換算） | 單獨的圓錐 |
| D | NASA TN D-1606 | 9° 圓錐，鈍度 h/R 0、0.32、0.65，不含球形後體，馬赫 6.77 | C_N、壓力中心 | C_A（天平罩內壓力未修正）；含後體者；α > 90° |
| E | NASA TM X-65 | 圓形平板翼加後緣襟翼（45°、90°）；鈍錐體加兩片後緣襟翼，馬赫 6.8 | 襟翼增量：圓翼的 C_m；鈍錐體的 C_L、C_D、C_m | 凸面體的襟翼（在前端面上）；無襟翼的平板翼 |
| F | NASA TM X-2611 | 三角翼機體的升降副翼，馬赫 6 空氣，α 0–55°，圖 9 與圖 11 的兩種構型 | 相對 δe = −10° 的增量 C_N、C_A、C_m | 全機係數（機身曲面無法精確重建）；馬赫 20 氦氣 |
| G | AIAA 2002-4408 | 火星著陸器加襟翼 1、2、3，馬赫 5.8–5.9 空氣 | 襟翼增量 C_N、C_A、C_m | CF₄ |
| H | NASA/TM-1999-209357，HL-20 | 升力體，馬赫 9.94 空氣，α 20–41°；只動左側 | 下表面襟翼（直鉸鏈 10°、20°；斜鉸鏈 15°、30°）與尾翼升降副翼的增量 C_N、C_A、C_m | 偏航控制板（與機腹齊平、立起的三角板，不是後緣襟翼）；全機係數 |
| I | NASA-CR-128798，太空梭 2A，0.015 縮尺 | 馬赫 5.3、7.3、10.3 空氣，α 到約 53° | 兩側同角的升降副翼、機身襟翼的增量 C_N、C_A、C_m，取自數據表 | 全機係數；差動升降副翼；有側滑的；鉸鏈力矩（原文說未修正溫度影響） |
| J | NASA-CR-134423，太空梭 140A/B，0.010 縮尺 | 馬赫 16 氮氣，α 20–35° | 升降副翼、機身襟翼的增量 C_N、C_A、C_m | 馬赫 20（原文做了氣流汙染的經驗修正）；全機係數 |

**點**：用來定範圍的項目，取該圖中 α 在 15–90° 之間的**全部**量測點，一點都不挑。上表就是全部名單，提交後不增減。
E 的鈍錐體用該圖列出的全部襟翼角。同一個 α（相差不超過原文的攻角誤差）沒有對應的基準點時，不內插，該點不用並列出。
I、J 的配對規則：同一馬赫數、雷諾數與側滑 0，**只差一種控制面角度**的所有兩組，全部都用；基準取角度最小的那一組。
α < 15° 只報告。圖讀不出來的點列出編號與原因，不補。

**量測誤差**（只用來註記每一點「在不在量測誤差內」）

| 組 | 原文 | 換成係數 |
|---|---|---|
| A | 升力 0.1 lb、阻力 0.05 lb（第 5 頁） | 動壓由總壓 25.7 atm、馬赫 6.86 得 3.416 psi；面積 = d × 長度；再換到 C_N、C_A。見下表 |
| B | C_N、C_A ±0.04，C_m ±0.005 | 壓力中心位移誤差 ÷ 全長 = (0.005 + 0.04·\|x\|)/C_N，x 是到力矩參考點的距離 ÷ 全長 |
| C | C_L ±0.016、C_D ±0.012，α ±0.1° | 換到 C_N、C_A，見下表 |
| D | **沒有寫力與力矩的誤差**；α ±0.2°，動壓變化約 2 %（已修正） | 不註記「在不在內」，只寫「原文未給」 |
| E | C_L ±0.026、C_D ±0.008、C_m ±0.004，α ±0.1° | 增量是兩次量測相減，取 2 倍 |
| F | C_N ±0.007、C_A ±0.001、C_m ±0.0006，α ±0.1° | 增量取 2 倍 |
| G | C_N ±0.008、C_A ±0.015、C_m ±0.003 | 增量取 2 倍 |
| H | C_N ±0.00352、C_A ±0.000264、C_m ±0.00090 | 增量取 2 倍。原文的縱向效果是單側增量乘 2；若圖上是乘過 2 的，誤差也再乘 2 |
| I | 法向力每個天平計 500 lb、軸向力 300 lb，都是 ±0.5 %（第 16 頁） | 兩個計相加 5 lb；C_N：馬赫 5.3 是 0.016、7.3 是 0.0156、10.3 是 0.025；C_A：0.0048、0.0047、0.0075。增量取 2 倍。C_m 原文未給可換算的值 |
| J | 第 19 頁：C_N 6 %、C_A 7 %；C_m 在 20°、25°、30°、35° 是 ±0.0088、0.0125、0.0163、0.0200 | C_N、C_A 乘上量測值；增量是兩次的和。原文另做了錐形噴管的源流修正，並說同一條件不同時刻有明顯散布 |

換算：C_N = C_L cos α + C_D sin α，C_A = C_D cos α − C_L sin α，誤差取平方和開根號。C_L、C_D 的比值並列，只報告。

| α | 15° | 30° | 45° | 60° | 75° | 90° |
|---|---|---|---|---|---|---|
| A：C_N | 0.0037 | 0.0066 | 0.0082 | 0.0084 | 0.0077 | 0.0073 |
| A：C_A | 0.0021 | 0.0048 | 0.0082 | 0.0114 | 0.0138 | 0.0146 |
| C：C_N | 0.0158 | 0.0151 | 0.0141 | 0.0131 | 0.0123 | 0.0120 |
| C：C_A | 0.0123 | 0.0131 | 0.0141 | 0.0151 | 0.0158 | 0.0160 |

（A 的模型投影長 4 吋，實長 4/sin α。A 是兩端平行來流的圓柱，牛頓法的 C_A 是 0，沒有比值，所以 A 的 C_A 只報告。）

每一點的誤差 = 原文誤差、讀數誤差、「α 誤差 × 計算曲線斜率」三者的平方和開根號，三項也分開列。

**襟翼增量換成襟翼自己的壓力係數**（裁定 50）：
- 力：ΔC × S_ref ÷ S_襟翼；力矩：ΔC_m × S_ref × c ÷（S_襟翼 × 力臂），力臂是襟翼受力面的面積中心到力矩參考點。
- 比的是 C_p,max × (sin²θ₁ − sin²θ₂)。**補一點**：轉角大時襟翼面的法向也轉了，C_N 增量看的是法向分量，所以計算端實際用
  C_p,max × (sin²θ₁ cos δ₁ − sin²θ₂ cos δ₂)，C_A 用 sin δ，力矩用兩個轉角各自的力臂。δ 小時和裁定的式子相同。
- 被遮住的部分，兩邊都用幾何有效面積。
- I 的升降副翼鉸鏈站位由原文表 3 的翼面尺寸推得 X₀ 1386–1390 吋【推導】；表上寫鉸鏈後掠 0°，但兩端算出來差 4 吋，原因未查，兩個值都跑。

**各組說明什麼**：A、B、C 說明筒身與合體的力；B、D 說明圓柱與圓錐各自的壓力中心；E 到 J 說明襟翼。
**合體（鼻錐加筒身）的力矩沒有直接量測，標「未驗證」**，理由是合體的錐柱接合處互相影響，分部件比不到。
C 是尖錐，Ship 是鈍的尖拱，也要寫明。H、I、J 也只說明襟翼。

## 5. 比對的目的與處理（監督裁定 49，讀數後不得改）

這一段是**量出模型誤差有多大**，不是驗證。沒有合格線，結果只叫「模型誤差範圍」，不寫「通過」也不寫「沒通過」。
每一點都列出差多少、在不在量測誤差內，摘要寫明有幾點不在內。（裁定提到的 ASME V&V 20，我只在 NASA-STD-7009 的參考
文件清單看到標題，NASA 標準與手冊內沒有查到可引用的定義，所以依裁定不引用。）

**停止線（監督裁定，工程判斷，沒有來源）**：任一組、任一項的平均

| 平均比值（計算 ÷ 量測） | 處理 |
|---|---|
| 0.75–1.33 | 帶誤差範圍使用 |
| 0.5–0.75 或 1.33–2 | 先停，查程式與外形，送監督端同意才能用 |
| 超出 0.5–2，或力矩增量正負號相反 | 不能用，這一段不算完成，換方法 |

| 壓力中心：每組平均的位移 ÷ 全長 | 處理 |
|---|---|
| 不超過 0.03 | 帶誤差範圍使用 |
| 0.03–0.10 | 先停，送監督端同意 |
| 超過 0.10 | 不能用 |

單點的量測誤差本身大於 0.03 時，該點只報告。

**襟翼的「換方法」先寫定**：用 SU2 三維 Euler 先算出問題的那一組，對得上再算 Ship 的代表狀態。開始前把網格與狀態數送監督端。
在那之前襟翼力矩只報告，C107 不算完成。

**誤差範圍**
- 機身用攻角 α 分三段：15–30°、30–60°、60–90°（邊界點兩段都算）。
- 襟翼用氣流與襟翼面的夾角 θ 分段，sin θ = −n̂·v̂，取未受擾動的來流，界線相同；兩個轉角相減時用較大的 θ。θ < 15° 或襟翼在背風面的點只報告。
- 每段取**逐點**的最大與最小比值，往外進位到 5 %，不含 1 時延伸到 1。
- 某一段沒有點，用相鄰段中較寬的。
- 力矩用壓力中心位移 ÷ 全長，不用係數差；逐點最大與最小，往外進位到 0.005，不含 0 時延伸到 0。
- 量測值的絕對值小於其誤差 **4 倍**的點只報告，不進入平均與極值，逐點列出。理由：誤差超過 25 % 的點，分不出是否越過 0.75–1.33。
- 一組完全沒有點留下，那一組只報告。
- 襟翼（E 到 J）的力矩增量用比值。

**下游**：跑名目值、兩端，再加「低角取下端、高角取上端」與相反的兩個組合，共五種（機身的角是 α，襟翼的角是 θ）。結論不同就寫「數據不能決定」。
有自己通過條件的項目，五種都要滿足。

**其他**：力、力矩、襟翼分開判，不互相抵消；不調面元法常數；比對後才發現的程式錯誤要監督端確認才可重跑，舊結果保留。

## 6. 程式的檢查與反例（比對之前先通過並提交）

- 解析解：球、圓柱、圓錐的力與力矩，面元加密後收斂；α 與 β 的對稱；左右襟翼交換；各部件相加等於整體；表外回報錯誤。
- 反例都要被抓到：sin 與 sin² 互換、沒有遮蔽、力矩取錯站位、左右襟翼對調、C_p,max 固定為 2。
- E 組的鈍錐體襟翼有一半被機身擋住（原文：平面面積約 18 %，有效約 9 %），用來檢查遮蔽的幾何。

## 7. 襟翼標未驗證的條件，與搜尋紀錄

- 大攻角、筒身側面的大襟翼沒有直接量測。E、F、G 是【類比】，外形不同；F 最接近（空氣、到 55°），但襟翼在三角翼後緣。
- 未驗證的襟翼力矩**不得用來排除 C50 的任何攻角**。2a 不是 C50 的解法。
- 襟翼的打勾標法要先由三個不同的搜尋者各自查過，再問 Nicholas；在那之前 C107 不打勾。以下是第一份（製作端）。

**2026-12-23，製作端，只查 NTRS（ntrs.nasa.gov 的搜尋介面），55 個查詢，全部列在下面，冒號後是結果總數。**
NTRS 的長查詢常得 0 筆，0 筆不代表沒有。

### 題目一：襟翼（馬赫 5 以上、大攻角的力矩）
- `Mach 10 biconic flap aerodynamic characteristics`：1
- `hypersonic high angle of attack cylindrical body flaps wind tunnel`：0
- `Newtonian theory comparison body flap hypersonic high angle of attack`：0
- `X-38 hypersonic aerodynamic flap`：3
- `orbiter hypersonic trim angle of attack 60 degrees straight wing`：0
- `sphere cone cylinder trailing edge flap Mach 20 helium high angle of attack`：0
- `biconic hypersonic flap`：0
- `hypersonic lifting body flap effectiveness`：3
- `flap effectiveness high angle of attack hypersonic`：2
- `straight wing orbiter hypersonic`：3
- `orbiter body flap effectiveness hypersonic`：2
- `elevon effectiveness hypersonic high angle of attack orbiter`：1
- `hypersonic trailing edge flap high angle of attack wing body`：0
- `fin body combination hypersonic angle of attack 90`：0
- `STS-1 hypersonic trim body flap real gas pitching moment`：0
- `straight wing orbiter Mach 10`：4
- `wing-body hypersonic angle of attack 60`：5
- `delta wing trailing-edge flap Mach 6.8 high angle of attack`：0
- `lifting body trailing-edge flap Mach 20`：0
- `elevon hinge moment hypersonic`：2
- `flap hinge moment Mach 6 angle of attack`：3
- `Flight Mach 10 aerodynamic characteristics space shuttle orbiter angle of attack 50`：3

結論：找到類比 E、F、G、H、I、J。**沒有找到「圓筒側面的大襟翼」的直接量測。**

### 題目二：鼻錐加圓柱的力矩（馬赫 5 以上、攻角 30° 以上）
- `hypersonic aerodynamic characteristics cylinder angles of attack 90 degrees`：2
- `reusable booster entry angle of attack 60 degrees hypersonic`：0
- `ogive cylinder hypersonic angle of attack 0 to 180`：0
- `bent biconic aerodynamic Mach 10`：4
- `hypersonic angles of attack to 90`：21
- `Newtonian impact theory high angles of attack`：0
- `delta wing 90 degrees angle of attack hypersonic`：0
- `cylinder flare hypersonic angle of attack`：6
- `reentry vehicle angles of attack 0 to 180`：1
- `ogive cylinder hypersonic`：10
- `cone-cylinder hypersonic angle of attack`：6
- `blunt cone cylinder Mach 10 aerodynamic characteristics`：1
- `bodies of revolution hypersonic high angles of attack`：0
- `hemisphere cylinder hypersonic aerodynamic`：6
- `missile hypersonic angle of attack pitching moment`：0
- `fineness ratio bodies of revolution Mach 6.86`：0
- `nose fineness ratio cylinder hypersonic`：0
- `solid rocket booster reentry hypersonic aerodynamic`：0
- `booster static stability angles of attack 180`：1
- `ogive-cylinder Mach 6.8 angles of attack`：0
- `blunt-nosed cylinder hypersonic normal force pitching moment`：0
- `center of pressure cone-cylinder hypersonic`：10
- `body of revolution Mach 10 angle of attack stability`：3
- `launch vehicle booster hypersonic high angle of attack static stability`：0
- `reusable first stage Mach 6 angle of attack 90`：0
- `bodies alone high angle of attack Mach 5`：1
- `cylindrical body with flares hypersonic pitching moment`：0
- `Saturn booster recovery reentry hypersonic angles of attack`：0

結論：找到 A 到 D。**沒有找到合體的力矩。** 通用飛彈 NASA-TM-109110 的外形齊全（長徑比 10，鈍尖拱加圓柱，有座標表），
但文字說單純機身的圖最高到馬赫 4.65；馬赫 6.8 只有帶翼或帶裙、有控制面的構型，所以不列入。
**它在馬赫 6.8 的攻角上限沒有查清**：文字沒寫，圖上刻度看得到的至少到 16°。

### 不是上面兩題的（找模型誤差的標準）
- `validation numerical error experimental uncertainty model error standard`：5
- `validation uncertainty ASME V&V 20`：1
- `model form error validation comparison error uncertainty`：5
- `verification and validation CFD validation metric`：0
- `credibility models simulations standard 7009`：9

### 不採用、未讀、沒查
| 狀態 | 報告或來源 | 理由 |
|---|---|---|
| 不採用 | NASA-TM-112155（太空梭首飛配平） | 沒有新的襟翼量測表；只引用飛行與預測的差 |
| 不採用 | DMS-DR-2334（固體火箭助推器） | 最高馬赫 2.0 |
| 不採用 | X-38 三份（AIAA 2000-2685、97-2475、2001-2828） | 題目是氣動加熱，沒有打開內文 |
| 未讀 | AIAA 83-0213（雙錐體控制面） | NTRS 只有摘要。請第二位搜尋者找其他來源 |
| 沒查 | DTIC、AIAA、ESA、期刊、大學典藏 | 留給另外兩位 |

## 8. 揭露：讀數之前已經看到的東西

A–J 都不能稱為盲測。找外形與誤差時看到這些結論片段：
- TN 3861 摘要：修正牛頓法足以算出整體係數。D-840：同一方法準確度「足夠」，長徑比高的外形較準。
- TM X-1487：90° 時端部半個直徑內壓力就到理論值 1.83。AIAA 2002-4408：作者的 CFD 比量測低 1–4 %，以及 C_A 圖的刻度。
- D-1606、D-840 與 TM X-65 的圖說文字帶出部分座標刻度與紋影照片的攻角；沒有看任何數據圖，也沒有讀任何數據點。
- HL-20（H）：配平與滾轉效果的結論，「增量很小，天平誤差可能和增量一樣大」；圖頁文字帶出 C_L、C_N、L/D 的座標刻度。
- 太空梭：CR-128798（I）沒有看數據頁；CR-134423（J）摘要只有試驗範圍。
- 飛彈 TM-109110（不採用）：為了查攻角上限裁切圖的邊緣，**裁到了一些數據點**，多數是馬赫 2–4.65，有幾點是馬赫 6.8 的 C_m 與 C_N。
  沒有記下數值，這份不用，所以不影響名單。
其他看過圖面的只有外形圖與試驗表：D-840 圖 4，TM X-65 圖 2，TM X-2611 圖 1、2、4，HL-20 圖 2，CR-128798 表 1 到 3。

## 9. 限制
- 配平需要重心；重心取決於殘量，乾重又是範圍，所以配平是範圍，不是一個值。
- 不得用 C50 的熱流結果、也不得用 Flight 11、13、15、16 選任何外形或係數。
- 風洞是馬赫 5.8–10.5 的冷空氣；Ship 在馬赫 10 以上的真實氣體是外推。

## 10. 裁定 50 的答覆，與請監督端對的差異
1. 名單與點的規則同意；θ 分段同意；D-1606 可用，註明原文未給誤差，實際更大；合體力矩和襟翼一起三方查、一起問 Nicholas。
2. 新增 H、I、J 三組（裁定 50 第 3 節：符合就加入）。I 的 C_m 沒有可換算的誤差，和 D-1606 一樣處理。
   J 的誤差很大（C_N 6 %、C_m 到 ±0.02），依 4 倍規則預期大部分點會變成只報告。
3. 襟翼的計算式多了 cos δ、sin δ（第 4 節）。這是我加的，請同意。
4. 鉸鏈的做法在 `C107_flap_hinge_method.md`。

## 來源（NTRS 編號、PDF SHA-256；全部標為可公開使用）
- NACA TN 3861，19930084664：4b3884fdbd75781c8707748aa906af00974f5e1a995d056c550f64f6c41f5957
- NASA TM X-1487，19680002490：c49ae88242c65ffb42c42934dd1cd2ede0d26695c5144093e7c1d05c642724b4
- NASA TN D-840，20040047231：23507942bc3d878a9aabf7de0066b8a2ee6c7dca4b8a0626019fb210f2a1aae1
- NASA TN D-1606，19630003686：fb17ce5b4c9f7f6728f193b8d8d09a995a6395d8cbba64d7e48a394488674e7d
- NASA TM X-65，19630002677：e96ca14763454c080f2bec358e4b39fe6af71110fd4b9452b2f93d799919eb69
- NASA TM X-2611，19720022344：e270bdc113896e2e224c69661c41fc8057686d9b6a0474661cbdcc7f1587e08c
- AIAA 2002-4408，20030005447：336849e966bee210a6bcb088519c7f8992dcc05b0494bd4ec9c61bc859f5134a
- NASA-TM-112155，19970009643：06455fd5b32a3a26135685ac59a6d1488b0db2162b29cb07aec503f967679c32
- NASA/TM-1999-209357，19990117251：6a4a7e47f1f5933c7860794757fb67f9a3d73eaab223cae1519ffbd32071d827
- NASA-CR-128798，19740021174：8e37b760f5d2b0b594e4e917c2323d60aea763bbb69f751d925ca5f964eb5ab2
- NASA-CR-134423，19760009061：2675cc9c9f5f9ed4894c4bd0153f96b3034f784c1a28341218e8ed89991247e7
- NASA-TM-109110（不採用），19940024970：31aae82899323974711154ffc1c3a0bb88f77e1c9ab2f71b9ad716a777b34dbe
