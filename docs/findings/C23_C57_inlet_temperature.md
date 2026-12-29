# C23、C57：燃燒表用的推進劑入口溫度（2026-12-28，送審用）

**結論：是 C99 的過冷類比值，不是沸點。** 液氧 66.67 K、液態甲烷 92.5 K（`data/vehicle.yaml` 的 `raptor.family.propellant_inlet_temperature_*`，狀態 `analog`；不是 Raptor 的公開數據）。

1. **程式**：`tools/combustion_table.py` 的焓來自 `tools/propellant_state.py` 的 `reactant_enthalpy`，它讀上面兩個值，把 CEA 在沸點的液體焓加上 NIST 狀態方程的液體焓差。
2. **表裡的數字**：O/F 3.6、253 bar 那一格存的反應物焓是 −1,571,940.3264 J/kg，和過冷值算出來的相同；用沸點會是 −1,526,629.1 J/kg。
3. **重做一次**：在本機重跑產生器，70 列和儲存庫逐位相同。Cantera 與 CEA 的最大差是溫度 0.124 %、分子量 0.044 %（門檻 1 %）。
4. **C57**：由表重產生的 `core/src/raptor/chamber_gamma.rs` 和儲存庫逐位相同，所以 γ 也是過冷狀態的。
5. **歷史**：兩個檔都在 `4ddd052`（C99 第 2 步，裁定 19 §3.2）重產生過。
6. **影響大小**：從沸點換成過冷值，燃氣溫度最多變 0.42 %，γ_s 最多變 0.06 %。

**找到一個錯的說明，已改**：表的 `reactants.note` 還寫「沸點」。改成過冷類比，加上 `inlet_temperature_K` 欄位；C23 的測試多一項，檢查它等於 `vehicle.yaml` 的值。70 列數字沒有變。`reactants.status` 仍是 `design`（既有測試要求），沒有動。

打勾時請保留「類比」的標示：入口溫度是其他系統的值。
