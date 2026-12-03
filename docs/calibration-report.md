# 校準報告（C47）

由 `tests/checkpoints/C47_calibration_report.rs` 產生，請勿手改。vehicle.yaml 任何引擎參數變動後，測試會重跑校準並比對本檔。

| 參數 | 校準目標（來源路徑） | 目標值 | 擬合值 | 單位 | 物理範圍（design） | 模型在擬合值的輸出 | 殘差 |
|---|---|---|---|---|---|---|---|
| `raptor.raptor3.l1.chamber_pressure_100` | `raptor.raptor3.thrust_sl` | 2.452000e6 | 3.569510511e7 | Pa | 1.000e7 – 5.000e7 | 2.452000e6 | -1.180e-10 |
| `raptor.rvac3.area_ratio` | `raptor.rvac3.thrust_vac` | 2.697000e6 | 8.157127675e1 | 1 | 3.434e1 – 2.000e2 | 2.697000e6 | -3.678e-14 |
| `raptor.raptor2.l1.chamber_pressure_100` | `raptor.raptor2.thrust_sl` | 2.256000e6 | 3.297798345e7 | Pa | 1.000e7 – 5.000e7 | 2.256000e6 | +1.286e-10 |
| `raptor.rvac2.area_ratio` | `raptor.rvac2.thrust_vac` | 2.530000e6 | 1.179750229e2 | 1 | 3.434e1 – 2.000e2 | 2.530000e6 | +1.124e-10 |
