# 49 個 `unverified` 數值的分類（2026-12-22，製作端）

**已依監督端裁定 34（審查 2026-12-22-j）更正。** 依據 main 9574f03。這份只整理現況，沒有新做搜尋，也沒有改任何數值。4 個已在 PR #146 處理（還沒合併），合併後剩 45 個。

分類：
1. 之後由模型或別的 checkpoint 算出
2. 已被取代或沒有用到
3. 可以自己量（照片、直播；不用留出航次 Flight 8、11、13、15、16）
4. 沒有找到來源

「誰查過」欄：製＝製作端、D＝Duet、G＝Gemini。「資料檔有紀錄」指 `data/*.yaml` 該筆本身有 `search_log`；沒有的，紀錄多半在 `data/reference/`。規格 §16.1 規則 10 要求至少三方查過、其中一方是 Gemini，由監督端確認才算「找不到」。規格端查過哪些我沒有紀錄，表裡不列。

## 摘要

| 類 | 個數 | 說明 |
|---|---|---|
| 已在 PR #146 處理 | 4 | 再入散布四項 |
| 1 | 5 | 等 C34、C136 等 |
| 2 | 25 | 其中 7 個有候選值，條件見表 |
| 3 | 5 | 塔臂開角、塔臂轉速、接近時間、再入攻角、翻轉高度 |
| 4 | 10 | 多數是塔臂控制設定與渦輪溫度上限 |

## 已在 PR #146 處理（4）

| 數值 | 用到的 CH | 處理 |
|---|---|---|
| entry `monte_carlo.sigma_fpa` | C50 | 類比（G-07 #13） |
| entry `monte_carlo.sigma_speed` | C50 | 類比（G-07 #14） |
| entry `monte_carlo.aero_scale` | C50 | 類比（G-07 #16），升力無來源 |
| entry `monte_carlo.density_scale` | C50 | 移除，改用 C76 的表 |

## 第 1 類：之後會算出來（5）

| 數值 | 用到的 CH | 資料檔有紀錄 | 誰查過 | 由誰算出 |
|---|---|---|---|---|
| entry `vehicle.entry_mass` | C50 | 無 | D-21、G-07 | 乾重＋頭部貯箱＋主貯箱殘量，不再是單一值（裁定 31、33）；V3 由 C136 |
| entry `entry.target_range` | C50 | 有 | D-21、G-07 | 由 Flight 10 直播從進入積分到翻轉，和進入狀態、地球自轉一起換（裁定 34 第 1 節） |
| entry `limits.flip_miss` | C50 | 無 | D-21、G-07 | C136 算出可修正範圍 |
| vehicle `ship.dry_mass_block2` | C34 | 有 | 製（C87）、D-40、G-22 | C34；G-22 只有網友估計 161 t，非正規 |
| vehicle `ship.dry_mass_block3` | C112、C138 | 有 | 製（C85）、D-40、G-22 | C34 之後依 V2 推算；現在用兩端加 DLR 類比 |

## 第 2 類：已被取代或沒有用到（25）

**有候選值（7）。** 進入高度、速度、角度要和地球自轉、目標航程同時換，另開 PR，排在 #146 之後。Flight 15 是 V3 留出航次，不得使用。

| 數值 | 用到的 CH | 誰查過 | 候選值 |
|---|---|---|---|
| entry `vehicle.reference_area` | C50 | D-21、G-07 | 可以換：52 m × 9 m = 468.0 m²，面元模型的長度同時改成 52 m |
| entry `vehicle.nose_radius` | C50 | D-21、G-07 | 可以換：D/2 = 4.5 m（把後掠圓柱當成球） |
| entry `vehicle.wall_enthalpy` | C50 | D-21、G-07 | 不用 1,640 K 熱壁（非保守）；改用輻射平衡壁溫（C132）或冷壁 |
| entry `entry.interface_altitude` | C50 | D-21、G-07 | 121.92 km（`interface_states`） |
| entry `entry.interface_speed` | C50 | D-21、G-07 | Flight 10 實測 7,415.5 m/s |
| entry `entry.interface_fpa` | C50 | D-21、G-07 | Flight 10 實測 −0.780° |
| vehicle `super_heavy.propellant_mass_block2` | C28 | 製（C87）、D-40、G-22 | G-22 引 SpaceX 官網 2025-05-30 快照：3,400 t（一手）；製作端記下快照原文後改 sourced，和 C28 改用當地重力同一個 PR |

**沒有用到，或只留作紀錄（18）**

| 數值 | 相關 CH | 資料檔有紀錄 | 原因 |
|---|---|---|---|
| aero `rarefied.shuttle_sin2.a1`、`a2`（2 個） | C101 | 有 | 橋接改用 Wilmoth erf-log |
| aero `rarefied.x38.bridge_kn_m` | C101、C15、C81 | 有 | 同上，只作比較紀錄 |
| aero 三個 `absolute_coefficients`（Ares I、SLS、Shea 2020） | C101 | 有 | 原文件依法規刪去絕對值，查不到 |
| vehicle `ship.height_v4` | 無 | 無 | V4 不在產品範圍 |
| vehicle `raptor.raptor3.isp_sl` | C58、C99 的頁面標示 | 無 | 由引擎模型算；官方值查無（G-26） |
| vehicle `raptor.raptor3.chamber_pressure` | 無 | 無 | 改用 `l1.chamber_pressure_100`；官方值查無（G-26） |
| vehicle `raptor.raptor3.l1.fuel_rich_gas_model` | 無 | 無 | 是模型說明，不是數值 |
| vehicle `raptor.raptor3.l1.shaft_inertia_ox`、`_fuel`（2 個） | 無 | 無 | 穩定性結論對任何正值都成立 |
| vehicle `raptor.rvac3.thrust_vac_target` | 無 | 無 | 2024 年目標值，不是量測 |
| vehicle `raptor.raptor2.isp_unlabelled` | 無 | 無 | 沒寫海平面或真空，不可用 |
| tower `arms.damper_nominal` | 無（監控設定沒有讀它） | 無 | 改寫成定義值 1：無單位的正規化定義，不是阻尼器特性 |
| entry `limits.dynamic_pressure` | C50 | 有 | 裁定 33：不再判定，只報告 |
| tower `supervisor.hard_impact_speed` | C32、C90 | 有 | 沒有程式讀它；製（C90）、D-41、G-23 都沒找到，認定為【找不到】，不推論 |
| sensors `ss_dynamic_pressure.range_max` | C53 | 無 | 由導航速度與大氣算出的訊號，沒有硬體量程，改成「不適用」 |

## 第 3 類：可以自己量（5）

| 數值 | 用到的 CH | 資料檔有紀錄 | 誰查過 | 怎麼量 |
|---|---|---|---|---|
| tower `arms.open_angle` | C32、C90 | 無 | D-41、G-23 | 塔臂全開的俯視照片；Pad 1 與 Pad 2 要分開 |
| tower `arms.max_yaw_rate` | C32、C90 | 無 | D-41、G-23 | Pad 2 改電動後的非飛行測試影片；目前沒找到可用的 |
| entry `vehicle.angle_of_attack` | C50 | 無 | D-21、G-07 | Flight 10 再入直播；規格 §16.6 A4。Flight 7 的 Ship 沒有再入 |
| entry `entry.flip_altitude` | C50 | 無 | D-21、G-07 | Flight 10 直播高度讀數 |
| tower `scenario.approach_time` | C32、C90 | 無 | D-41、G-23 | Flight 5、7 直播 |

## 第 4 類：沒有找到來源（10）

「性質」依監督審查 12/22-f 裁定 B：硬體要先找類比；控制設定是本模擬器的選擇，可推出可行範圍後兩端都跑。

| 數值 | 用到的 CH | 資料檔有紀錄 | 誰查過 | 性質與下一步 |
|---|---|---|---|---|
| tower `arms.actuator_lag` | C32、C90 | 無 | D-41、G-23 | 硬體。G-23 是液壓閥，只屬 Pad 1；Pad 2 需要兩個以上電動整機類比 |
| tower `arms.damper_min_healthy` | C32、C90 | 無 | D-41、G-23 | 控制設定（門檻）；已認定【找不到】，範圍由 C32 的需求推，和另外五個控制設定一起送確認 |
| tower `arms.closed_tolerance` | C32、C90 | 有 | 製（C90）、D-41、G-23 | 控制設定；已認定【找不到】，先推範圍送監督端確認，再兩端都跑 |
| tower `supervisor.tracking_error_limit` | C32、C90 | 無 | D-41、G-23 | 控制設定；已認定【找不到】，先推範圍送監督端確認，再兩端都跑 |
| tower `supervisor.sensor_timeout` | C32、C90 | 無 | D-41、G-23 | 控制設定；已認定【找不到】，先推範圍送監督端確認，再兩端都跑 |
| tower `supervisor.comm_timeout` | C32、C90 | 無 | D-41、G-23 | 控制設定；已認定【找不到】，先推範圍送監督端確認，再兩端都跑 |
| tower `supervisor.commit_margin` | C32、C90 | 無 | D-41、G-23、規格端 | 控制設定；已認定【找不到】，先推範圍，不必等 C136 |
| tower `contact.friction_coefficient` | C77 | 有 | 製（C77）、D-41、G-23 | 硬體。用類比範圍：乾式（TN D-5916、RP-1228）與潤滑（RP-1228）都跑 |
| vehicle `l1.turbine_inlet_temperature_limit_fuel_rich` | C45 | 有 | 製（R9-2）、G-26 | 只報告。G-26 有文獻類比 |
| vehicle `l1.turbine_inlet_temperature_limit_ox_rich` | C45 | 有 | 製（R9-2）、G-26 | 只報告。G-26 有文獻類比 |

## 裁定結果

全文見監督審查 2026-12-22-j（裁定 34）。範圍的規矩：兩端各寫推導式與輸入，監督端確認後才跑，不得用測試結果回頭調範圍，C32、C90 兩端都要通過。塔臂檔的 `search_log` 改為引用 D-41、G-23 與規格端紀錄的路徑與日期。
