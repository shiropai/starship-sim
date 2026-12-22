# 校準報告（C47）

由 `tests/checkpoints/C47_calibration_report.rs` 產生，請勿手改。vehicle.yaml 任何引擎參數變動後，測試會重跑校準並比對本檔。

| 參數 | 校準目標（來源路徑） | 目標值 | 擬合值 | 單位 | 物理範圍（design） | 模型在擬合值的輸出 | 殘差 |
|---|---|---|---|---|---|---|---|
| `raptor.raptor3.l1.chamber_pressure_100` | `raptor.raptor3.thrust_sl` | 2.452000e6 | 3.570362444e7 | Pa | 1.000e7 – 5.000e7 | 2.452000e6 | -2.793e-11 |
| `raptor.rvac3.chamber_pressure_100` | `raptor.rvac3.thrust_vac` | 2.697000e6 | 3.530508960e7 | Pa | 1.000e7 – 5.000e7 | 2.697000e6 | -1.278e-11 |
| `raptor.raptor2.l1.chamber_pressure_100` | `raptor.raptor2.thrust_sl` | 2.256000e6 | 3.298576254e7 | Pa | 1.000e7 – 5.000e7 | 2.256000e6 | -6.018e-11 |
| `raptor.rvac2.area_ratio` | `raptor.rvac2.thrust_vac` | 2.530000e6 | 1.183798671e2 | 1 | 3.434e1 – 2.000e2 | 2.530000e6 | -7.074e-11 |
