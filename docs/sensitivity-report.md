# 設計參數敏感度報告（C61）

由 `tests/checkpoints/C61_sensitivity_report.test.ts` 產生，請勿手改。精度目標 ±3%；變動超過者標「需來源」。

| 參數 | 倍率 | 結果最大相對變化 | 判定 | 備註 |
|---|---|---|---|---|
| `inlet_temperature_CH4` | 0.8 | 0.06% | 在目標內 | −20% 低於流體有效範圍（甲烷三相點），改用 90.68 K |
| `inlet_temperature_CH4` | 1.2 | 0.07% | 在目標內 |  |
| `inlet_temperature_O2` | 0.8 | 0.09% | 在目標內 |  |
| `inlet_temperature_O2` | 1.2 | 0.10% | 在目標內 |  |
| `sim.settling_bond_threshold` | 0.8 | 19.51% | 需來源 |  |
| `sim.settling_bond_threshold` | 1.2 | 19.51% | 需來源 |  |
