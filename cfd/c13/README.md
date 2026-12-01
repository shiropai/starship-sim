# C13 ONERA M6 驗證案例

- 網格與設定：SU2 官方教學 `compressible_flow/Inviscid_ONERAM6`（https://github.com/su2code/Tutorials），`mesh_ONERAM6_inv_ffd.su2` 26.6 MB 不放進 repo，用下行指令重新下載：
  `curl -L -o cfd/c13/mesh_ONERAM6_inv_ffd.su2 https://raw.githubusercontent.com/su2code/Tutorials/master/compressible_flow/Inviscid_ONERAM6/mesh_ONERAM6_inv_ffd.su2`
- `inv_ONERAM6.cfg`：官方設定原檔（只在執行目錄改 MESH_FILENAME 與輸出欄位）。
- `exp/cp{1..7}{u,l}.ex`：Schmitt & Charpin (1979) 風洞數據，Test 2308（M 0.8395、α 3.06°），來自 NASA NPARC 驗證檔案庫 https://www.grc.nasa.gov/WWW/wind/valid/m6wing/m6wing.html 。第 1 欄 x/c，第 2 欄 −Cp（由符號判斷，網頁未標示），量測精度 ±0.02。站位 y/b = 0.20, 0.44, 0.65, 0.80, 0.90, 0.95, 0.99（同頁 Table 3），半翼展 1.1963 m（Table 2）。
- `compare.py`：讀 SU2 表面解，用網格本身擬合前後緣線求 x/c，翼型對稱且無扭轉，所以 z>0 為上表面。
