# 49 個 `unverified` 數值的分類（2026-12-22，製作端）

依據 main 9574f03。這份只整理現況，沒有新做搜尋，也沒有改任何數值。4 個已在 PR #146 處理（還沒合併），合併後剩 45 個。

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
| 1 | 7 | 等 C34、C136 等 |
| 2 | 23 | 其中 7 個已有可用的候選值，換掉即可 |
| 3 | 4 | 塔臂開角、塔臂轉速、再入攻角、翻轉高度 |
| 4 | 11 | 多數是塔臂控制設定與渦輪溫度上限 |

## 已在 PR #146 處理（4）

| 數值 | 用到的 CH | 處理 |
|---|---|---|
| entry `monte_carlo.sigma_fpa` | C50 | 類比（G-07 #13） |
| entry `monte_carlo.sigma_speed` | C50 | 類比（G-07 #14） |
| entry `monte_carlo.aero_scale` | C50 | 類比（G-07 #16），升力無來源 |
| entry `monte_carlo.density_scale` | C50 | 移除，改用 C76 的表 |

## 第 1 類：之後會算出來（7）

| 數值 | 用到的 CH | 資料檔有紀錄 | 誰查過 | 由誰算出 |
|---|---|---|---|---|
| entry `vehicle.entry_mass` | C50 | 無 | D-21、G-07 | 乾重＋頭部貯箱＋主貯箱殘量，不再是單一值（裁定 31、33）；V3 由 C136 |
| entry `entry.target_range` | C50 | 有 | D-21、G-07 | 進入點與落點決定；G-07 有其他載具的類比範圍 |
| entry `limits.flip_miss` | C50 | 無 | D-21、G-07 | C136 算出可修正範圍 |
| tower `supervisor.commit_margin` | C32、C90 | 無 | D-41、G-23 | 中止機動需要的時間（C136）；也可算控制設定 |
| tower `scenario.approach_time` | C32、C90 | 無 | D-41、G-23 | 助推器返回軌跡；Flight 7 直播也可量 |
| vehicle `ship.dry_mass_block2` | C34 | 有 | 製（C87）、D-40、G-22 | C34；G-22 只有網友估計 161 t，非正規 |
| vehicle `ship.dry_mass_block3` | C112、C138 | 見 D-40 | 製（C85）、D-40、G-22 | C34 之後依 V2 推算；現在用兩端加 DLR 類比 |

## 第 2 類：已被取代或沒有用到（23）

**已有候選值，換掉即可（7）。** 換掉會改變 C50 的結果，要先送監督端。

| 數值 | 用到的 CH | 誰查過 | 候選值 |
|---|---|---|---|
| entry `vehicle.reference_area` | C50 | D-21、G-07 | 推導：長 × 直徑（V3 為 468.0 m²；Block 2 要用同一構型的長度） |
| entry `vehicle.nose_radius` | C50 | D-21、G-07 | 推導：D/2 = 4.5 m，與佔位值相同 |
| entry `vehicle.wall_enthalpy` | C50 | D-21、G-07 | 推導：在 `data/reference/c100/entry_placeholders.yaml` |
| entry `entry.interface_altitude` | C50 | D-21、G-07 | 121.92 km（`interface_states`） |
| entry `entry.interface_speed` | C50 | D-21、G-07 | Flight 10 實測 7,415.5 m/s |
| entry `entry.interface_fpa` | C50 | D-21、G-07 | Flight 10 實測 −0.780° |
| vehicle `super_heavy.propellant_mass_block2` | C28 | 製（C87）、D-40、G-22 | G-22 引 SpaceX 官網 2025-05-30 快照：3,400 t（一手）；我還沒對過原文 |

**沒有用到，或只留作紀錄（16）**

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
| tower `arms.damper_nominal` | 無（監控設定沒有讀它） | 無 | 「相對於標稱值」依定義是 1；建議改寫成定義，請監督端定 |
| entry `limits.dynamic_pressure` | C50 | 有 | 裁定 33：不再判定，只報告 |

## 第 3 類：可以自己量（4）

| 數值 | 用到的 CH | 資料檔有紀錄 | 誰查過 | 怎麼量 |
|---|---|---|---|---|
| tower `arms.open_angle` | C32、C90 | 無 | D-41、G-23 | 塔臂全開的俯視照片；Pad 1 與 Pad 2 要分開 |
| tower `arms.max_yaw_rate` | C32、C90 | 無 | D-41、G-23 | Pad 2 改電動後的非飛行測試影片；目前沒找到可用的 |
| entry `vehicle.angle_of_attack` | C50 | 無 | D-21、G-07 | 再入直播（Flight 7、10 等非留出航次）；規格 §16.6 A4 |
| entry `entry.flip_altitude` | C50 | 無 | D-21、G-07 | 直播高度讀數（例如 Flight 10） |

## 第 4 類：沒有找到來源（11）

「性質」依監督審查 12/22-f 裁定 B：硬體要先找類比；控制設定是本模擬器的選擇，可推出可行範圍後兩端都跑。

| 數值 | 用到的 CH | 資料檔有紀錄 | 誰查過 | 性質與下一步 |
|---|---|---|---|---|
| tower `arms.actuator_lag` | C32、C90 | 無 | D-41、G-23 | 硬體。G-23 是液壓閥，只屬 Pad 1；Pad 2 需要兩個以上電動整機類比 |
| tower `arms.damper_min_healthy` | C32、C90 | 無 | D-41、G-23 | 硬體健檢門檻 |
| tower `arms.closed_tolerance` | C32、C90 | 有 | 製（C90）、D-41、G-23 | 控制設定 |
| tower `supervisor.tracking_error_limit` | C32、C90 | 無 | D-41、G-23 | 控制設定 |
| tower `supervisor.sensor_timeout` | C32、C90 | 無 | D-41、G-23 | 控制設定 |
| tower `supervisor.comm_timeout` | C32、C90 | 無 | D-41、G-23 | 控制設定 |
| tower `supervisor.hard_impact_speed` | C32、C90（目前沒有程式讀它） | 有 | 製（C90）、D-41、G-23 | 硬體。只知道 Flight 7 約 0.53 m/s 成功 |
| tower `contact.friction_coefficient` | C77 | 有 | 製（C77）、D-41、G-23 | 硬體。G-23 有乾式與潤滑類比，缺的是實際表面狀態 |
| sensors `ss_dynamic_pressure.range_max` | C53 | 無 | D-22；Gemini 是否查過我沒有找到紀錄 | 感測器量程 |
| vehicle `l1.turbine_inlet_temperature_limit_fuel_rich` | C45 | 有 | 製（R9-2）、G-26 | 只報告。G-26 有文獻類比 |
| vehicle `l1.turbine_inlet_temperature_limit_ox_rich` | C45 | 有 | 製（R9-2）、G-26 | 只報告。G-26 有文獻類比 |

## 要監督端看的三件事

1. 第 2 類的 7 個候選值是否可以換掉。最值得先做的是進入高度、速度與角度：現在的佔位角 −1.5° 約是實測的兩倍，直接影響 C50 的熱流與動壓。
2. 塔臂的 11 個設定中，資料檔本身大多沒有 `search_log`，但 D-41 與 G-23 都查過。是否要把那兩份紀錄引用進資料檔。
3. 第 4 類有些已有三方紀錄（例如 `closed_tolerance`、`hard_impact_speed`、摩擦係數），是否符合規則 10 的「找不到」由監督端確認。
