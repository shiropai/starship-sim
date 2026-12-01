# 0004 Raptor L1 0D 網路與 C25 校準

日期：2026-12-01

## 決定

- L1 是通用全流量分級燃燒模型（規格 §7.1）：泵、富氧預燃室 + LOX 渦輪、富燃預燃室 + CH₄ 渦輪、再生冷卻、主燃燒室、噴嘴。穩態解是兩根軸的渦輪功率等於泵功率、每個節點質量守恆的點（`core/src/raptor/l1.rs`）。
- 氣體性質只來自產生的表（`tools/raptor_l1_tables.py` → `data/combustion/raptor_l1_tables.json`、`core/src/raptor/l1_tables.rs`）：主燃燒室 c*、CF_vac、溫度用 NASA CEA v3（shifting equilibrium，ε = 34.34）；預燃室用 Cantera gri30 HP 平衡；液體密度用 Cantera PureFluid。
- 幾何沿用 2019 年助推器引擎（FAA Draft PEA Appendix G，Sierra Engineering 報告 2019-001b）：喉部半徑 4.362 in（Table 1，p.2）、擴張比 34.34（p.2 正文；Table 1 尺寸算出 34.48，報告說明那是計算用出口面）、c* 效率 98.6%、薄膜冷卻 1.2%（p.4）。Raptor 3 的這些值未公開，沿用是設計假設。
- 燃燒室壓力是唯一的 `calibrated` 參數：使有來源的海平面推力 2,452 kN（S3）成立，得 344.19 bar。穩態推力只由 Pc、喉部與 CF 決定，所以 C25 的推力吻合是校正的結果，不是驗證（規格 §13.3 已註明）。C25 實質檢查的是：在這個 Pc 下網路能否閉合。
- 校準只用推力室關係（`thrust_chamber`），網路（`solve`）再檢查該 Pc 是否可持續。

## 預燃室混合比的選擇

第一次設定 OPB O/F 60（700 K）、FPB O/F 0.25（870 K），泵效率 0.75、渦輪效率 0.80、各壓降 15%。在 344 bar 下兩根軸的迴路增益都超過 1，沒有功率平衡點（預燃室壓力一路升到表外）。掃描後改為 OPB O/F 40（約 1,040 K）、FPB O/F 0.35（約 1,040 K），效率與壓降不變，網路在 OPB 670 bar、FPB 772 bar 閉合。兩者都遠低於主燃燒室 3,781 K（規格 §7.2）。這些都是 `design`，不是 SpaceX 數值；C46 校準時可再調整。C25 測試保留一個反例：舊設定必須回報錯誤，不能回傳數字。

## 補充對照（不是通過標準）

同一模型套 2019 年工況（Pc 3669.5 psia = 253 bar）：質量流率 535.5 kg/s，FAA 報告隱含 525.0 kg/s（13.89 lb/s ÷ 1.2%），差 +2.0%。FAA 的 349.6 s「engine specific impulse」未標明海平面或真空；本模型 2019 年海平面理想值約 337 s，所以不把它當海平面 Isp 使用。

## 限制

- 穩態模型：泵只用水力效率，沒有揚程–流量曲線與轉速；這些屬於暫態模型（C37、C45）。
- 富燃預燃室實際上受化學動力學限制，平衡計算會高估反應程度。
- CF 效率暫取 1（理想 shifting equilibrium），C46 擬合噴嘴效率。
