# `starship-sim` 專案與全測試套件深度稽核報告

> **稽核範圍**：`core/src/`、`data/`、`tests/`（97 個測試檔、7,468 LOC）、`web/src/`、`docs/CHECKPOINTS.md`
> **稽核原則**：
> 1. 必須使用正確的一手／權威資料來源，否則必須真實標註，並盡力尋找公開資料補上。
> 2. 不得使用理想化環境。
> 3. 測試數量與覆蓋情境必須足夠充分，涵蓋大多數真實與異常工況。
> **說明**：本報告為唯讀稽核產出，未修改任何程式碼或產生 `git commit`。

---

## 0. 總體定性結論（Executive Summary）

`starship-sim` 在**資料溯源治理流程**（`status`/`kind` 分類、審查紀錄、回歸門檻、離線再生驗證）上建立了高紀律框架，但在逐行檢視所有物理核心程式碼、資料檔與 97 個測試檔後，必須指出四個根本性問題：

1. **「全任務模擬器」目前尚未存在，`Sim` 仍是空殼計時器**：
   - `core/src/lib.rs:39–92` 中，`Sim::step` **只做 `self.steps += 1; self.t = self.steps as f64 * PHYSICS_DT;`**；`config` 存入後從未被使用；`SNAPSHOT_LEN = 4`（僅輸出 `[version, t, steps, config]`）。
   - `physics/`、`env/`、`aero/`、`fluid/`、`thermo/`、`raptor/`、`gnc/`、`sensors.rs`、`tower/`、`vehicle/` 全部是**彼此孤立的單元模組**，完全沒有串接成整合模擬迴圈。
   - 87 個 checkpoint 現況：乾淨 `✅` **42 個**、`✅（含非正規／模擬／模型調整）` **14 個**、`待補依據` **6 個**（`C23, C32, C50, C53, C54, C57`）、`進行中` **5 個**（`C68, C76, C77, C79, C82`）、`只報告` **1 個**（`C28` 不可辨識）、**`待做` 19 個**（涵蓋幾乎所有真實飛行階段與整合：`C31, C33–C41, C43, C44, C51, C55, C62, C69–C72`）。
2. **程式碼存在多處連前 14 次內部審查都未發現的嚴重物理／數學 Bug**：
   - 包含 `gnc/ascent.rs:133` 航跡角公式漏減徑向速度、`raptor/l1.rs:526–536` 真空推力查表寫死 2019 年膨脹比 34.34 卻用不同面積比扣背壓、`physics/contact.rs` 在 ECI 對靜止平面算接觸（相對自轉地球移動 ~417 m/s）、`gnc/ekf.rs` 過程雜訊量綱差 `dt`、`fluid/slosh.rs:81` 漏乘 `cos(theta)`、`thermo/tank.rs` 蒸發無關飽和壓且反向加熱液體、`aero/newtonian.rs` 低馬赫 `NaN`、`bench.rs` 凍結外力把 RK4 降成 1 階等。
3. **資料稽核腳本存在邏輯漏洞，製造「零問題」的虛假安全感**：
   - `data/reports/secondary_only.json` 偽報 `paths: []`，實際有**至少 13 筆 `sourced` 參數 + 1 筆 `basis`** 缺乏有效一手來源（含硬掛空網頁 `S6a` 洗白 Wikipedia `S6`、跨檔漏掃 `ascent.yaml`、未讀的 `S5b`、地方新聞 `FOX26_F4`）。
   - `data/reports/flagged_values.json` **全部 44 筆都是 `"via": []`**，標記繼承完全失效（漏掉 `entry.yaml` 依賴 Wikipedia 發射時間的 12 筆太空天氣指數、`sensors[N]` 括號路徑無法被 `audit.ts` 解析、`sensors[24]` 偽造 `derived_from`）。
   - Raptor 3 L1 堆疊 1971–1981 年不相容類比，導致 **1,195 / 1,210 bar 預燃室、1,740 bar（~25,200 psi）甲烷泵出口壓力、距折返無解點僅 0.53 K**，且校準出 **RVac 2 面積比大於 RVac 3、Ship V2 真空比衝高於 V3** 的物理倒掛。
4. **環境過度理想化、測試嚴重偏向治理靜態檢查且存在循環驗證與死碼斷言**：
   - 97 個測試檔中約 **44 檔（~45%）** 是純 YAML/JSON/Markdown/GLB/靜態 DOM 治理與 lint 檢查；`core/src/` 內有 **0 個** inline 單元測試；Rust 端合計僅 **105 個 `#[test]`**；7 個 Playwright E2E 中有 **5 個只驗靜態 DOM 文字/ARIA**。
   - 全專案**無風場、無亂流、無 WGS84 橢球、無真值/飛控大氣分離、無結構彈性、無時變質心/慣量、無耦合晃動、無紊流轉捩加熱、無輻射冷卻耦合、無引擎暫態/噴流分離/熄火、無電漿通訊黑障**。

---

## 一、程式碼中未發現的嚴重物理／數學／工程 Bug

### 1.1 `core/src/` 物理與數學缺陷

| 嚴重度 | 檔案與行號 | 函式／符號 | 具體問題與物理影響 |
|---|---|---|---|
| **P0** | `core/src/lib.rs:39–92` | `Sim::step`, `Sim::snapshot_into` | `Sim` 只是整數步數計時器（`steps += 1`），13 個物理模組無一整合；`config` 存入但從未讀取；L82 註解仍誤寫 `Layout v1: [version, t, steps]`（實為 v2 4 欄）。 |
| **P0** | `core/src/gnc/ascent.rs:128–136` | `residual` | **航跡角數學錯誤**：L133 `let vh = (c.v - vn * n).norm();` **漏減徑向速度項 `vr * c.r / rn`**（對比 L152 `initial_guess` 正確寫了 `(s.v - vn * n - vr * s.r / rn).norm()`）。導致 L134 `gamma = atan2(vr, vh)` 實際算出 $\operatorname{atan}(\sin\gamma)$ 而非 $\gamma$。因 `C49` 只測 $\gamma_{\text{target}} = 0$ 而漏網，任何非零目標航跡角都會收斂至錯誤軌道。 |
| **P0** | `core/src/raptor/l1.rs:526–536`、`core/src/raptor/l1_tables.rs:9–31` | `thrust_chamber`, `MAIN_CF_VAC` | **膨脹比物理自相矛盾**：`MAIN_CF_VAC` 寫死為 2019 年原型 `EPS_2019 = 34.34`，`thrust_chamber` 查真空推力係數時**完全忽略 `p.area_ratio`**，卻在 L535 扣背壓 `p_amb * p.area_ratio * p.throat_area` 使用 `p.area_ratio`。凡面積比非 34.34 者（RVac 或改款 Raptor）真空推力與背壓項不一致。此外 `rvac_tables.rs:4–5` 僅含單一 `O/F=3.6`、`Pc=300–400 bar`（無法低節流），且 `calibration::rvac_cf_vac` 從未接進 `l0.rs`/`l1.rs`。 |
| **P0** | `core/src/physics/contact.rs:36–104` | `Plane`, `plane_contact`, `contact_signature` | **致命座標系錯誤**：在 **ECI 慣性系**以靜止無限平面（`v_plane = 0`）算接觸速度 `vel = s.v + w_eci.cross(&arm)`（L62）。在自轉地球上，Starbase 地表速度約 **417 m/s（Mach 1.2+）**，無法用於著陸台或移動中的塔臂。另缺靜摩擦（線性黏滯化 L73–78 導致斜坡永遠緩滑）、無有限幾何邊界、無兩剛體接觸；`plane.n` 未檢查單位長；L66 `stored_energy` 在阻尼截斷分離（`fn_mag == 0`）時仍累計。 |
| **P0** | `core/src/gnc/ekf.rs:39–76` | `propagate`, `update_position` | **量綱錯誤**：`sigma_a` 註解為加速度計雜訊標準差 $[\text{m/s}^2]$，但 `qm` 套用連續白雜訊 PSD 公式 `q*dt³/3, q*dt²/2, q*dt`（應輸入 $[\text{m}^2/\text{s}^3]$），量綱差一個 `dt`。且 L70 `.try_inverse().unwrap()` 遇奇異創新協方差直接 panic；僅 6 狀態 `(r, v)`，無姿態、無偏差、無 J2、無黑障處理。 |
| **P0** | `core/src/tower/supervisor.rs:46–133` | `Settings`, `run` | **假物理與測試作弊**：L133 直接寫死 `let speed = if closed { 0.2 / damper } else { 3.0 };`（無任何載具動力學或彈簧阻尼計算）；L115 `if !damper_checked && t >= fault_time.max(0.0)` 偷看測試傳入的 `fault_time`；L46–47 `commit_margin` 與 `hard_impact_speed` **完全未在檔案中使用**；L124 只檢單側追蹤誤差（漏抓超調）；L132 `ang_l < 1.0 && ang_r < 1.0` 為未登記之自創門檻。 |
| **P1** | `core/src/fluid/slosh.rs:62–85` | `SloshPendulum`, `step`, `xi11` | **單擺運動方程缺項與無耦合**：L81 `-(g/L)*sin(theta) - a_lateral/L - 2*zeta*w*theta_dot` **漏乘 `* cos(theta)`** 於側向加速度項，卻保留非線性 `sin(theta)`；缺貯箱角加速度耦合；僅 1D 平面擺；無質心/力矩回授介面給 6DOF；建構後擺長 `L` 凍結不隨液位更新；`xi11()` 每次呼叫都在執行期跑 200 次 40 項 Bessel 二分。 |
| **P1** | `core/src/thermo/tank.rs:66–84` | `Tank::step` | **非物理蒸發與熱力學符號問題**：L75 `mdot = f_evap * q_l.max(0.0) / latent` 僅取外加熱流固定比例，完全忽略飽和蒸氣壓與 Clausius–Clapeyron（不能凝結、降壓不閃蒸）；L80–81 蒸發移除內能 `e_l + latent` 而非氣相焓 `h_g`，導致即使 `f_evap = 1` 時 `m_l c_l dT_l/dt = +mdot * pr / rho_l > 0`（蒸發反而加熱液體）；缺 `m_l <= 0`、`m_g <= 0`、`ullage_volume <= 0` 除零保護。 |
| **P1** | `core/src/physics/rigid_body.rs:56–93`、`core/src/physics/rk4.rs:11–88` | `derivative`, `add_scaled`, `rk4_substeps_events` | `rigid_body::derivative` 使用固定 `inertia`／`inertia_inv`，缺 $-\dot{I}\omega$、質心移動項（$\ddot{r}_{\text{cm}}, 2\omega \times \dot{r}_{\text{cm}}$）、噴射阻尼與 `s.m <= 0` 保護；`add_scaled` 未正規化 RK4 中間階段四元數；`rk4_substeps_events` L62 只比對子步尾端簽章，單步內「進入又離開」的掠擦接觸完全漏檢，且不追蹤靜/動摩擦切換。 |
| **P1** | `core/src/aero/newtonian.rs:14–20`、`core/src/thermo/stagnation.rs:36–41`、`core/src/gnc/entry.rs:86–88` | `cp_max`, `tauber_swept_cylinder`, `predict` | **NaN 與外插漏洞**：`cp_max` 在低馬赫（$M \le 0.378, \gamma=1.4$）計算負數非整數次方直接得 `NaN`；`tauber_swept_cylinder` 在 `h_inf == 0 && v == 0` 除零產 `NaN` 且無 `.max(0.0)`；`entry.rs` 若在 `h > h_flip` 先觸發 `n.v < 1.0`，`f = (s.h - h_flip)/(s.h - n.h)` 會劇烈外插或除零。 |
| **P1** | `core/src/bench.rs:48–138`、`core/src/determinism.rs:53–72` | `PoweredStep::run`, `CoastStep::run`, `determinism_hash` | **RK4 退化為一階**：兩檔皆在 `rk4_step` **之前**計算重力/阻力並凍結於全部 4 個 RK4 階段；直接拿 ECI 速度當空速（忽略大氣隨地球自轉）；`bench.rs` L103–114 接觸子步跑在丟棄複本 `s2` 上、呼叫錯誤的 `L0Table::from_l1`（非 `from_l1_design`）、且硬寫球半徑 `6,371 km`（與 `entry.rs` 的 `6,378.137 km` 差 7.1 km）。 |
| **P2** | `core/src/aero/table.rs:32–66`、`core/src/thermo/conduction.rs:47–49`、`core/src/sensors.rs:55, 70–76` | `CoeffTable::eval`, `Wall::step`, `Sensor::update` | `CoeffTable::eval` 每次查詢堆配置 $2 + 2^{n_d}$ 個 `Vec`（4D 達 18 次）；`Wall::step` 每步配置 6 個 `Vec`；`Sensor::update` 用 `next_sample_t += 1/rate` 累積浮點漂移，跳步時會突發補採，負延遲靜默轉 `0usize`。 |

### 1.2 `web/src/` 前端與 Worker 缺陷

| 嚴重度 | 檔案與行號 | 具體問題 |
|---|---|---|
| **P1** | `web/src/sim/sim.worker.ts:30–32, 61–65` | 單 tick 達上限 `MAX_STEPS_PER_TICK`（200,000）時未截斷或丟棄 `owedMs`（`owedMs -= n * DT_MS`），分頁休眠回來後永久背債卡死；`setTimeScale` 未驗證負數/`NaN`/`Infinity`。 |
| **P1** | `web/src/sim/client.ts:19–32` | `reject(new Error(m.message))` 只綁在 `this.ready`，初始化完成後的任何 Worker 錯誤（如非法 `setConfig`）全部靜默遺失；未處理 `worker.onerror`。 |
| **P2** | `web/src/sim/channel.ts:35, 55–57` | `Int32Array` 序號溢位成負數時，JS `(s1 - 1) % SLOTS` 會產生負陣列索引。 |
| **P1** | `web/src/data/audit.ts:60–71, 152–175, 229` | 資料稽核核心多處漏洞（詳見第二章 2.2）。 |

---

## 二、資料來源稽核：完整盤點、稽核器漏洞與可補齊之一手來源

### 2.1 全資料檔參數狀態統計（共 427 筆 `value`/`unit` 參數）

| 檔案 | `sourced` | `derived` | `calibrated` | `analog` | `unofficial` | `simulated` | `unverified` | `design` | **總計** |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `data/vehicle.yaml` | 102 | 5 | 4 | 26 | 20 | 2 | 13 | 34 | **206** |
| `data/sensors.yaml` | 0 | 0 | 0 | 87 | 0 | 13 | 10 | 0 | **110** |
| `data/entry.yaml` | 25 | 4 | 0 | 4 | 4 | 0 | 17 | 1 | **55** |
| `data/ascent.yaml` | 5 | 2 | 0 | 0 | 0 | 5 | 0 | 8 | **20** |
| `data/tower.yaml` | 4 | 0 | 0 | 2 | 0 | 0 | 12 | 0 | **18** |
| `data/fluid_properties.yaml` | 18 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | **18** |
| **合計** | **154** | **11** | **4** | **119** | **24** | **20** | **52** | **43** | **427** |

其他資料檔現況：
- `data/code_constants.yaml`：83 個獨立浮點字面值（117 處），其中 **8 個浮點（12 處）+ 1 個整數 (`iyd: 172`)** 為 `pending`：
  - `core/src/gnc/entry.rs:39`（7 個）：`12.0`、`150.0`(×2)、`26.0`、`29000.0`、`4.0`、`97.0`、`iyd: 172`（全為硬寫死的 NRLMSISE 輸入）。
  - `core/src/tower/supervisor.rs`（2 個、5 處）：`0.2`(×2)、`3.0`(×3)（自承為 `"invented"`）。
- `data/models/dimensions.yaml`：36 項尺寸中 **24 項為 `photo_estimate`**（直播截圖像素量測），Block 2 引擎圈半徑直接套 V3 且硬截斷 1.2σ（3.98 m → 3.85 m）。
- `data/models/ship_nose_profile.yaml`：24 個像素輪廓點（未修正相機仰角透視，末點由 4.55 m 硬壓至 4.50 m）。
- `data/reference/aero/saturn_v_base_pressure.yaml`：18 筆數據為 **1969 年掃描圖肉眼讀值（read by eye）**。

### 2.2 非一手／待補參數完整清單（精確檔案與行號）

- **`unofficial`（24 筆）**：
  - `data/vehicle.yaml`（20 筆）：`L306` `launch_site.starbase_latitude=25.997`、`L315` `starbase_longitude=-97.157`（`WIKI_STARBASE`）；`L340` `super_heavy.height_block2=71`、`L349` `dry_mass_block2=275000`、`L376` `lox_mass_block3=2860000`、`L385` `ch4_mass_block3=790000`、`L424` `hot_staging_engines_running=5`、`L463` `grid_fins_with_catch_hardpoints=2`（`S1`）；`L480` `ship.height_block2=52.1`、`L503` `propellant_mass=1500000`、`L512` `lox_mass=1170000`、`L520` `ch4_mass=330000`、`L542` `rvac_engine_count_block4=6`（`S2`）；`L698` `raptor.family.length=3.1`（`S3`）；`L762/772` `raptor3.throttle_min_fraction / l0.throttle_min=0.4`（2020 推文 + 已刪 Wiki）；`L1045/1054` `raptor3_2024_target.{thrust_sl, isp_unlabelled}`（`BENZINGA_2024`）；`L1274/1276` `flights.flight7.{ship_loss_of_telemetry, apogee_altitude}`（`S6`）。
  - `data/entry.yaml`（4 筆）：`L112/117/122/127` `space_weather.flight{10,11,13,15}.launch_utc_seconds_of_day`（`WIKI_F10/11/13/15`）。
- **`simulated`（20 筆）**：
  - `data/vehicle.yaml`（2 筆）：`L358` `super_heavy.dry_mass_block3=274651 kg`、`L926` `raptor3.l1.turbine_inlet_temperature_fpb=1159.99 K`（MA-002）。
  - `data/ascent.yaml`（5 筆）：`L16/17` `vehicle.{thrust, isp_vac}`、`L19/20` `vehicle_v3.{thrust, isp_vac}`、`L26` `initial_state.latitude=26.056 deg`（使用自創下程距離 `d = 70 km`）。
  - `data/sensors.yaml`（13 筆）：`L399/453/619/1226/1280`（5 個 `sample_rate`）、`L1390/1414/1426/1436/1467/1477/1487/1497`（`ss_dynamic_pressure` 8 筆）。
- **`unverified`（52 筆：39 筆含 `placeholder`、11 筆 `null`、2 筆非空值）**：
  - `data/vehicle.yaml`（13 筆）：`L394` `super_heavy.propellant_mass_block2`、`L488` `ship.height_v4`、`L494` `ship.dry_mass_block2`、`L587` `ship.dry_mass_block3`、`L750` `raptor3.isp_sl`、`L756` `raptor3.chamber_pressure`、`L937/944` `turbine_inlet_temperature_limit_{fuel,ox}_rich`、`L951` `fuel_rich_gas_model`、`L956/957` `shaft_inertia_{ox,fuel}`、以及 2 筆非空 `unverified`：`L1033` `rvac3.thrust_vac_target=3.001e6`、`L1077` `raptor2.isp_unlabelled=347.0`。
  - `data/entry.yaml`（17 筆，**全部含 placeholder**）：`L63–67` `vehicle.*`、`L69–73` `entry.*`、`L75/78/80` `limits.{flip_miss, heat_flux, dynamic_pressure}`、`L135–138` `monte_carlo.{sigma_fpa, sigma_speed, density_scale, aero_scale}`。
  - `data/tower.yaml`（12 筆，**全部含 placeholder**）：`L16–20` `arms.*`、`L22–26` `supervisor.*`、`L28` `scenario.approach_time`、`L30` `contact.friction_coefficient`。
  - `data/sensors.yaml`（10 筆，**全部含 placeholder**）：`sh/ss_nav_altitude`、`sh/ss_nav_speed`、`ss_dynamic_pressure` 之 `range_min`/`range_max`。

### 2.3 稽核系統漏洞：被洗白或漏報的標註

1. **`data/reports/secondary_only.json` 誤報 `paths: []`，實際至少 13 筆 `sourced` + 1 筆 `basis` 缺乏實質一手來源**：
   - `data/vehicle.yaml:1265–1273`：Flight 7 的 **9 個事件時間**掛 `[S6, S6a]` 標 `sourced`，但 `S6a`（L60）明寫「**網頁已無時間軸，F7 時間僅靠 S6（Wikipedia）**」，藉空連結洗白。
   - `data/ascent.yaml:33–35`：`target.perigee_min/max` 僅引用 `[S5]`（Wikipedia）卻標 `sourced`；因 `tests/checkpoints/C73_first_principle.test.ts:63` 只掃 `vehicle.yaml` 而漏報。
   - `data/vehicle.yaml:1205–1206`：Flight 11 軌道引用 `[S5, S5b]`，其中 `S5b`（JSR #850，本身屬二手通訊）為 `kind: primary_cited_not_yet_read`（根本未讀），因 `web/src/data/audit.ts:229` 只判 `kinds.every(k => k === 'secondary')` 而漏報。
   - `data/sensors.yaml:989–992`：唯一 `sourced` 感測器依據 `ss_tile_temp_windward.basis` 引用地方電視新聞 `FOX26_F4`（`kind: secondary`）。
   - `data/vehicle.yaml:1187–1258`：48 筆 Flight 11/12/13/15 事件時間為發射前 **"All Times Approximate"** 計畫表，非實測遙測（且 `entry.yaml:108` 已證實 SpaceX 網頁的 `STARSHIP ENTRY` 在 84.4 km，比 121.92 km 晚 546 秒）。
2. **`data/reports/flagged_values.json` 傳遞鏈完全失效（全部 44 筆 `"via": []`）**：
   - `web/src/data/audit.ts:155–175` 只單檔掃描（切斷跨檔依賴）、忽略 `status === 'sourced'` 與頂層 `depends_on`、對 `simulated` 不寫 `via`（L174）。
   - 導致 **`data/entry.yaml:113–130` 的 12 筆太空天氣指數**（全透過 `depends_on` 依賴 Wikipedia 發射時間，其中 Flight 11 只過 UTC 午夜 **4.3 分鐘**，誤差即跨日令 `Ap` 跳 3 倍）全部漏出 `flagged_values.json`！
   - `web/src/data/audit.ts:60–71` 的 `lookup()` 用 `.` 切割，**無法解析 `sensors[13].noise_sigma` 陣列括號語法**，且 L152 未檢查 `simulated.derived_from` 是否有效存在。
   - `data/sensors.yaml:1426–1436`：`sensors[24].bias_budget.{rho=0.3, speed=450}` 為隨手示意值，卻填 `derived_from: ["sensors[13].noise_sigma"]` 偽裝成 `simulated` 繞過 C86。
   - `data/sensors.yaml:330, 386, 440, 494, 1157, 1213, 1267` 殘留過期矛盾註解（`"Sample rate stays unverified"`，但欄位早已改成 `analog`/`simulated`）。
3. **常數掃描與分類盲區**：
   - `core/src/tower/supervisor.rs:132` 的自創 1.0° 閉合門檻因 `0.0/0.5/1.0/2.0` 豁免規則完全未進入 `code_constants.yaml`。
   - `data/code_constants.yaml:36, 41–45` 將類比／經驗設計準則（`Re = 1200`、`Bo = 0.84`、TN D-3789 小貯箱係數）誤標為 `kind: sourced`，與 `vehicle.yaml:1359` 的 `analog` 自相矛盾。

### 2.4 跨世代類比堆疊造成的非物理崩潰（Raptor L1 與其他類比）

- **Raptor 3 L1 非物理崩潰**（`vehicle.yaml:815–995`、`reports/model_adjustments.json`、`reports/sensitivity_injector_dp.json`、`reports/fuel_rich_uncertainty.json`）：
  - 混搭 2019 原型幾何（`r_t = 0.1108 m, ε = 34.34`）+ 1973 SSME（液氫）效率 + 1981 NASA CR 無氣膜冷卻甲烷夾套（`dP/Pc = 0.977`）+ 1971 SP-125 15% 噴注壓降 + 常壓沸點密度 + 2020 推文 40% 最小節流。
  - 造成富燃設計溫度被迫硬拉高 **+131.84 K**（1159.99 K，超出類比不確定度 4 倍以上），距離無解折返點僅 **0.53 K**；內部解出非物理的 **預燃室 1,195 / 1,210 bar、甲烷泵出口 1,740 bar（~25,200 psi）**；噴注壓降調至 17.5% 或計入 Astrium 實測 7% 非平衡降溫即**全表無解**。
  - 共用 2019 喉部假設還導致 **RVac 2 校準膨脹比（117.97）> RVac 3（81.57）**，以及 **Ship V2 模擬真空 Isp（360.3 s）> Ship V3（357.7 s）**（`data/ascent.yaml:17, 20`）的物理倒掛。
- **其他顯著不當類比**：佛州 KSC PRA-63 1963 氣候表套德州 Starbase；1969 Saturn V 肉眼讀圖套 Starship 上升阻力（57.5% 不確定度、`C28` 不可辨識 `|ρ|=0.964`）；Viking 70° 球錐（未定義 $L_{\text{ref}}$、跨形狀 10 倍差）套機腹平飛 Starship；拼裝感測器（LN-200 40g + ISA-100C 10g、600 m/s 出口限速之商規 `OEM729`、裸露 K 型熱電偶放富氧預燃室、5.9 m 實驗室液位計套 50 m 貯箱）。

### 2.5 努力補齊：真實公開的一手／權威資料來源對照表

| 優先級 | 目前缺失／弱來源項目 | 可查證並立即替換的一手／權威資料來源 |
|---|---|---|
| **P0** | `launch_site.starbase_{latitude,longitude}`（`unofficial` Wiki） | **FAA 官方 Boca Chica 2022 PEA** (`https://www.faa.gov/sites/faa.gov/files/2022-06/PEA_for_SpaceX_Starship_Super_Heavy_at_Boca_Chica_FINAL.pdf`)、**2025/04 Final Tiered EA** (`https://www.faa.gov/media/94346`)、FAA 發射許可／NOTAM／USCG LNM／FCC STA（皆載有 OLM-A/B 精確 WGS84 經緯度）。 |
| **P0** | Starbase 當地大氣密度散布與風場（目前借 KSC PRA-63 且無風） | ① **NOAA IGRA v2 站點 `USM00072250`（Brownsville, TX / KBRO，距 Starbase 僅 ~30 km）** 數十年每日 00/12 UTC 實測 0–35 km 溫壓密風剖面；② **NASA MERRA-2 / ERA5**（26°N, 97°W，0–80 km）；③ **NRL HWM14**（Drob et al. 2015, `10.1002/2014EA000089`，`https://map.nrl.navy.mil/map/pub/nrl/HWM/HWM14/`，0–500 km 水平風場，與 NRLMSISE-00 配套）；④ **MIL-HDBK-1797 / MIL-F-8785C** Dryden／von Kármán 亂流與 1-cos 陣風標準。 |
| **P0** | Flight 7 事件時間（洗白 Wiki）與 F10/11/13/15 UTC 發射時刻（`unofficial` Wiki） | Flight 7 事件直接從已下載之 **SpaceX 官方直播 `F7_WEBCAST`** 引擎與遙測疊字讀取；精確 UTC 發射時刻改查 **SpaceX 官方直播 metadata／X 發文時戳 + T-0 偏移、FAA NOTAM/TFR、Space-Track.org / 18th SDS TLE 歷元**，消除 F11 跨午夜 4.3 分鐘風險。 |
| **P0** | Flight 11 軌道根數（未讀 `S5b`）與 `ascent.yaml` `perigee_{min,max}` | 實際下載閱讀 **Jonathan's Space Report #850**（標明二手追蹤計算），並以 **Space-Track / CelesTrak GP 資料**與 **Flight 11 直播 SECO 高度/速度直接推導軌道根數**交叉驗證。 |
| **P0** | V2/V3 官方載具尺寸、推力、推進劑總量 | 核對 **SpaceX 官方頁** (`https://www.spacex.com/vehicles/starship`：Ship 52 m / 1,600 t / 1,614 tf；Super Heavy 72 m / 3,650 t / 8,240 tf；Raptor 1.3×2.9 m / 250 tf)、**FAA 2025/04 Boca Chica Final Tiered EA** (`faa.gov/media/94346`)、**2026/01 LC-39A Final EIS** (`faa.gov/space/stakeholder_engagement/spacex_starship_ksc/SpaceX-SSH-LC-39A-Final-EIS-Volume-I.pdf`)、**2026/02 RTLS Tiered EA**。 |
| **P1** | Raptor L1 過時類比（1973 SSME + 1981 無氣膜冷卻 + 沸點密度） | 改查 **NASA NTRS 現代高壓循環文獻**：RS-25 Block II / P&W ATD 渦輪泵（效率 ~80–86%/82–88%）、**NASA IPD（Integrated Powerhead Demonstrator）FFSC 論文**、RD-170/180 富氧預燃室公開參數、**NASA HLS / CFM 過冷致密 LOX（~66–78 K）／LCH4（~95–100 K）物性研究**、含氣膜冷卻之甲烷再生冷卻壓降/換熱論文。 |
| **P1** | `entry.yaml` 17 個 `unverified` placeholder | `reference_area`/`nose_radius` 直接由已 `sourced` 尺寸與 `ship_nose_profile.yaml` 推導；`interface_{altitude,speed,fpa}` 已在 `entry.yaml:84–107` 建好應立即接入 C50；`flip_altitude` 由 F10/11/13/15 直播量測；`target_range` 由 FAA/MARAD 印度洋落區公告計算；`limits.heat_flux_tps`（358 kW/m²）已存在於 L79。 |
| **P1** | 稀薄流 `Knm`（Viking 球錐）與上升阻力（1969 Saturn V） | 稀薄流改查 **NASA Shuttle Orbiter / X-38 / Orion DSMC 橋接論文（Moss, Glass & Greene, NASA LaRC NTRS）**（有明確 $L_{\text{ref}}$ 與升力體外形）；上升氣動改查 **NASA Ares I / SLS 風洞與飛試數值表（NTRS）**，並對 Starship 實形（含襟翼、格柵翼、尾羽流）跑**黏性 RANS SU2**。 |
| **P2** | `sensors.yaml` 拼裝規格與 `tower.yaml` 12 個 placeholder | 補查 **SLS DFI / Orion DFI / Space Shuttle OFI & MADS**（補齊審查 14 R14-1 的 search_log）；改用單一航太級 IMU 規格書（如 Honeywell HG1700/MIMU 或完整 LN-200S）與無 600 m/s 限速之航太 GNSS（NASA Navigator / SpacePNT）；塔臂運動學由 SpaceX Flight 5/7/8/15 多機位官方捕捉影片做立體標定。 |
| **P2** | 沉降門檻 `Bo = 0.84` 與再入層流加熱限制 | 沉降改查 **NASA S-IVB（AS-203）/ Centaur / CFM 大貯箱 NTRS 報告**；再入加熱補查 **Space Shuttle 邊界層轉捩準則（Berry & Horvath, NASA LaRC, JSR 2008，$Re_\theta/M_e$）** 與 **Tauber–Sutton 激波層輻射加熱**。 |

---

## 三、嚴重的「理想化環境」問題對照表

| 物理領域 | 現有實作的理想化假設 | 缺失的真實環境與耦合效應 |
|---|---|---|
| **大氣與風場** | 靜止乾空氣（US1976 固定 $\gamma=1.4$）；86 km 與 NRLMSISE-00 硬切換跳變；`entry.rs` / `determinism.rs` 硬寫死固定經緯度/日期/太陽活動；**全系統零風場**（儘管 `env/mod.rs:1` 宣稱有 `wind`）；`dispersion.rs` 未接入模擬。 | 當地實測風剖面（Brownsville IGRA2 + HWM14）、高空噴流風切、陣風與 Dryden/von Kármán 亂流、真值大氣與飛控名目大氣分離（R14-2）、86 km 連續平滑過渡、黏滯度 $\mu(T)$（Sutherland）與平均自由程 $\lambda$。 |
| **地球模型與重力** | 混用兩種球半徑（`6,371 km` vs `6,378.137 km`，差 7.1 km）；無 WGS84 扁率（極區差 21 km）；僅點質量 + J2；`ascent.rs`、`entry.rs`、`ekf.rs`、`contact.rs`、`C28` 全用**不自轉球形地球**。 | WGS84 橢球大地高度/經緯度、ECI↔ECEF 轉換、J3/J4 與 EGM96/2008 諧波、日月三體引力與太陽輻射壓、大氣隨地球自轉（$\omega_\oplus \times r$）。 |
| **剛體與結構** | 固定慣量張量與質心（無 $-\dot{I}\omega$、質心移動、噴射阻尼）；絕對剛體。 | 隨燃料消耗即時更新之 CoM 與慣量張量、121 m 細長箭體結構彎曲模態、TVC 擺動慣性（tail-wags-dog）、POGO 耦合。 |
| **氣動力學** | 僅修改牛頓法（$M>5$ 無黏球/光圓柱）+ 空 `CoeffTable`；`C12/C13` 僅無黏 Euler 教科書幾何；無襟翼/格柵翼/尾流/跨音速阻力；`rarefied.rs` 只回傳力、**不回傳力矩**。 | 全速域（亞/跨/超/高超音速）氣動係數與阻尼導數表（含 $\alpha, \beta$）、前後襟翼與格柵翼控制力矩、熱分離羽流衝擊、羽流誘導流分離（PIFS）、發射台地面效應。 |
| **氣動加熱與 TPS** | 僅層流駐點/後掠圓柱對流公式；1D 傳導固定常數物性、無表面輻射冷卻（$-\varepsilon\sigma T^4$ 未耦合）、絕熱背面、無多層結構。 | 層流→紊流轉捩（$Re_\theta/M_e$）與紊流加熱、激波層輻射加熱、催化壁面重組、溫變 $k(T)/c_p(T)$、輻射-傳導耦合邊界、瓦縫/迎風背風/襟翼鉸鏈過熱、熱滲入低溫貯箱。 |
| **推進系統** | 準靜態 0D 平衡表；無點火/關機/預冷暫態、無低轉速（<0.3×）模型、無海平面低節流噴流分離、無 TVC 致動器動態與飽和、無引擎熄火、無過冷密度與再生冷卻吸熱。 | 轉子/管路/閥門暫態動力學、Summerfield / Kalt–Badal 噴流分離與側載、TVC 速率/角度限制與延遲、單/多發熄火（engine-out）與不對稱推力、貯箱→管路→泵入口 NPSH/汽蝕耦合。 |
| **流體與貯箱** | 1D 孤立單擺（不回傳力矩）；均溫理想氣體貯箱（蒸發無關壓力）；高 We 噴泉區回傳 `None`（Starship 9 m 貯箱全落此區）；直管穩態不可壓縮壓降。 | 2D 球擺/多模態晃動回耦合 6DOF、熱分層與真實氣體/飽和沸騰-凝結、自生增壓與洩壓閥、局部管件損失/靜壓頭/水錘/兩相流。 |
| **GNC、感測器與接觸** | 真空點質量無擾動導引（`ascent.rs`）；2D 不自轉瞬時傾角再入（`entry.rs`）；純 6 狀態位置速度 EKF；無偏差/漂移白雜訊 1D 感測器；假寫死速度的 1D 塔臂腳本。 | 全 6DOF 姿態控制、大氣段重力轉彎與 max-Q 攻角限制、3D 自轉地球再入導引（含傾角反轉與橫程控制）、助推器返航/著陸與 Ship 腹飛翻轉、含姿態/偏差與電漿黑障之 EKF、3D 有限幾何移動塔臂接觸。 |

---

## 四、測試套件嚴苛檢視：現況盤點、缺陷案例與缺失測試矩陣

### 4.1 測試規模與結構失衡（97 檔 / 7,468 LOC）

| 類別 | 檔案數 | 測試函式數 | 實質檢驗內容 |
|---|---:|---:|---|
| 治理／溯源／Lint／Manifest／CAD 中繼資料 | ~44 檔 | 95+ TS, 5 E2E | 純 YAML/JSON/Markdown/GLB/靜態 DOM 文字檢查，**不測任何物理**。 |
| 核心物理／環境／氣動／熱力／流體／推進／GNC／感測器 | ~52 檔 | 105 RS, 12 TS, 2 E2E | 高度孤立的單元公式與理想化教科書基準；`core/src/` 內 **0 個** inline 單元測試。 |

### 4.2 必須修正或重寫的無效／循環／死碼／寬鬆測試

1. **永遠不執行的死碼斷言**：
   - `tests/checkpoints/C80_reorientation.rs:45–58`：檔頭宣稱驗證「沉降時間隨加速度遞減」，但 4 個測試加速度對 4.5 m 半徑 LOX 貯箱全屬噴泉區（`We = 14..1.4e4 ≥ 4`），`settle_time` 全回傳 `None`，L52–55 `if let Some(t) = t { assert!(t < last); }` **完全沒有執行過任何一次**。
2. **循環驗證（Tautology）**：
   - `tests/checkpoints/C20_slosh_frequency.rs:40–55`：以 `L = g/ω²` 建構單擺，再測其振盪頻率是否為 `ω`。
   - `tests/checkpoints/C30_ekf_nees.rs:42–55`：真值跑與 EKF 完全相同的點質量模型，雜訊直接對 EKF 自己的 `qm` 做 Cholesky 分解（零模型失配）。
   - `tests/checkpoints/C49_ascent_guidance.rs:84–150`：閉迴路真值呼叫與 `solve()` 相同的真空 `predict()`；且 L128–150 用 `catch_unwind` 吞 panic 並允許 `cutoff_mass < dry_mass`（燒出負推進劑）過關。
   - `tests/checkpoints/C61_settling_sensitivity.rs:31–64`：線性斜坡 $a(t)=10^{-3}t$ 代數上必令門檻 ±20% → 時間 ±20%。
   - `tests/checkpoints/C65_super_heavy_model.test.ts:31–38`：引擎在裙內是因手動截斷外圈半徑（3.98 → 3.85 m）而必然成立。
   - 重打單行公式自驗：`C17_sutton_graves.rs:33`、`C76_swept_cylinder_heating.rs:46–48`、`C80_reorientation.rs:34–38`、`C81_wilmoth_bridge.rs:45–50`、`C24/C57`、`C16`。
3. **零斷言／只報告不設門檻（無法因壞物理失敗）**：
   - `tests/checkpoints/C25_raptor_l1_balance.rs:138–150` (`c25_supplementary_2019_flow`)：**0 個 `assert!`**。
   - `tests/checkpoints/C17_sutton_graves.rs:36–41`：讀取 Fay–Riddell 比值卻**未設任何上下界**。
   - `tests/checkpoints/C28_ascent_calibration.rs:254–407` 與 4 個 `C75_*` 檔：即使大面積無解（`null`）或超出類比不確定度 4 倍，只要快照一致或 `note` 含字串即通過。
   - `tests/checkpoints/C45_raptor_selftest.rs:134–198`：渦輪溫度上限為 `null`，任何超溫燒熔皆不失敗。
   - `tests/checkpoints/C46_raptor_calibration.rs:119–147`：明確確認 **Raptor 3 完全沒有留出驗證資料**。
4. **偷讀 `unverified` 的 `placeholder`（5 個測試檔）**：
   - `C32_tower_supervisor.rs:17–20`、`C50_entry_guidance.rs:23–25`（仍用 unverified `1000 kW/m²` 放行，無視自身 C76 推導的 `358 kW/m²` 已被 nominal `474 kW/m²` 超標）、`C53_sensor_catalog.test.ts:33`、`C54_sensor_model.rs:96–98`（且寫死 `latency: 0.0, quantum: 0.0`）、`C82_numerical_convergence.rs:25`。
5. **5/7 Playwright E2E 僅測靜態 DOM，另 2 個不測真實任務**：
   - 純靜態 DOM/ARIA：`C45_full_power_level.e2e.ts`、`C58_assumptions.e2e.ts`、`C82_model_adjustments.e2e.ts`、`C83_config_selector.e2e.ts`、`C86_flagged_values.e2e.ts`。
   - 另 2 個：`C02_snapshot_channel.e2e.ts`（1.25 s 牆鐘接受 0.5–5.0 s 10 倍寬度，且底層是空殼計時器）、`C48_performance.e2e.ts`（對降階且丟棄接觸結果的合成微基準給 26× / 6,400× 寬鬆預算）。

### 4.3 必須大規模補齊的測試情境清單（讓大部分真實情況都能滿足）

1. **整合全任務閉迴路 6DOF 測試（對應 `C31, C33–C36, C43`）**：
   - 起飛離台（0–30 s）→ 大氣段重力轉彎 & Max-Q（$q\alpha$ 監控）→ MECO & 熱分離（羽流衝擊與間隙確認）→ 助推器翻轉/返航燃燒/再入格柵翼導引/13→3→0 著陸燃燒/3D 塔臂捕捉。
   - Ship 上升入軌（SECO）→ 在軌低重力滑行與離軌 → 3D 自轉地球再入（傾角反轉、橫程收斂、跨速域氣動過渡）→ 腹飛/翻轉/3→2 著陸燃燒/捕捉或濺落。
2. **多物理實時耦合測試**：
   - 6DOF + 變質量 + 時變 CoM/慣量 + TVC 擺動慣性 + 2D 晃動反作用力耦合。
   - 貯箱（飽和蒸發/增壓）→ 供料管路（靜壓頭/水錘/轉捩區）→ Raptor L1/L0 引擎（NPSH 汽蝕邊界）。
   - 層流+紊流轉捩+輻射氣動加熱 → 溫變物性 1D/多層 TPS 傳導 + 表面輻射冷卻耦合（驗瓦面與背板溫度）。
   - 感測器（含偏差、隨機游走、延遲、量化、黑障）→ 姿態+導航 EKF → 導引 → 6DOF 飛控 → 致動器飽和閉迴路。
3. **非理想環境蒙地卡羅與壓力測試**：
   - 真值大氣（Brownsville IGRA2 實測密度剖面 + HWM14 風場 + 噴流風切 + Dryden 亂流）vs 飛控名目大氣分離下的 200+ 次蒙地卡羅（上升、再入、著陸捕捉）。
   - 太陽活動極大/極小（$F_{10.7} \in [65, 250], Ap \in [0, 150]$）、跨 86 km 大氣接縫連續性、極端冷熱日與強側風著陸。
   - 再入 70–40 km 電漿黑障（GNSS 失鎖 5–10 分鐘後重捕獲）EKF 發散與再收斂測試。
4. **故障注入與離名目（Off-Nominal / Fault Injection）測試**：
   - **引擎熄火（Engine-Out）**：上升段 1–3 發失效（含最差外圈不對稱推力）、熱分離部分未點燃、助推器著陸燃燒 13→3 單發失效、Ship 翻轉 3→2 單發失效與復飛／中止判斷。
   - **致動器／結構／熱防護故障**：TVC 速率飽和與單發卡死、單片格柵翼或襟翼卡死、局部隔熱瓦脫落熱流超標。
   - **感測器與通訊故障**：IMU 偏差斜坡漂移、感測器卡死（stuck-at）、突波野值（outlier）與馬氏距離剔除、遙測掉包與超時。
   - **推進劑與噴嘴異常**：推進劑耗盡保護（嚴禁負質量）、海平面 40% 低節流噴流分離判據與側載。
5. **推進暫態與包絡邊界測試（對應 `C37`）**：
   - 預冷（chilldown）→ 低轉速非壅塞區（<0.3× 設計轉速）→ 啟動斜坡 → 全功率 → 關機暫態。
   - RVac 寬 O/F 與寬節流表、低背壓/海平面點火分離行為。
6. **數值強健性、邊界條件與 Property/Fuzz 測試（Rust `proptest` + Worker 測試）**：
   - 對全部公開物理 API 注入 `NaN`、`Inf`、零/負質量、負高度/超高軌（>10,000 km）、$M \in [0, 35]$、$\alpha \in [-180^\circ, 180^\circ]$、四元數長期積分單位範數漂移、斜向高速撞擊與單步掠擦（grazing）接觸、管流過渡區 `Re ∈ [1200, 4000]` 連續性。
   - 新增 `web/src/sim/sim.worker.ts` 與 `client.ts` 自動化測試（`owedMs` 上限截斷、非法 `setTimeScale`、執行期錯誤回報、32-bit 序號環繞）。
7. **嚴格留出外部驗證（禁止自我擬合充當驗證）**：
   - Flight 7/10/11 校準後，以 **Flight 13 與 Flight 15** 實飛遙測做整合 6DOF 留出驗證；補齊獨立第三方基準比對而非僅檢驗求解器殘差。

---

## 五、建議交給 Claude 的分階段執行計畫（Roadmap）

### Phase 0：立即止血（修 Bug + 修稽核器，消除虛假綠燈）
1. 修復 `core/src/` 的 10 項明確 Bug：`gnc/ascent.rs:133`、`raptor/l1.rs:526–536`、`physics/contact.rs`（改 ECEF/移動有限平面 + 靜摩擦）、`gnc/ekf.rs`（修 `sigma_a` 量綱與奇異保護）、`fluid/slosh.rs:81`（補 `* cos(theta)`）、`thermo/tank.rs`（飽和蒸發與氣相焓）、`aero/newtonian.rs`（低馬赫保護）、`thermo/stagnation.rs`（零速保護）、`bench.rs`/`determinism.rs`（RK4 內評估外力）、`aero/table.rs` & `thermo/conduction.rs`（消除熱路徑堆配置）。
2. 修復 `web/src/data/audit.ts` 與 `C73_first_principle.test.ts`：支援跨檔依賴與 `sensors[N]` 括號路徑解析、檢查 `simulated.derived_from` 存在性、將 `sourced` 之 `depends_on` 與 `primary_cited_not_yet_read` 納入追蹤、掃描全部資料檔更新 `secondary_only.json` 與 `flagged_values.json`、補登記 `supervisor.rs:132` 之 `1.0` 常數、修正 `C80_reorientation.rs` 死碼斷言與 `C49_ascent_guidance.rs` 負質量漏洞。
3. 修復 `web/src/sim/`：`sim.worker.ts`（`owedMs` 截斷與 `setTimeScale` 校驗）、`client.ts`（執行期錯誤處理）、`channel.ts`（無號序號索引）。

### Phase 1：資料來源大補齊（落實一手來源與真實標註）
1. 依 2.5 節清單取得並入庫：FAA Starbase WGS84 座標、NOAA Brownsville IGRA2 (`USM00072250`) 當地大氣/風統計、NRL HWM14 水平風場、SpaceX 官方直播實測 F7/F10/11/13/15 事件與精確 UTC 發射時刻、FAA 2025/2026 Tiered EA & EIS 數據、以及 `entry.yaml` 可由現有資料推導與已入庫的進入介面值。
2. 重建 Raptor L1 類比基準（改用現代 RS-25 Block II / ATD / NASA IPD FFSC / 過冷推進劑密度 / 氣膜冷卻甲烷通道文獻），解決 1,740 bar 泵壓、0.53 K 折返邊緣與 RVac 2/3 比衝倒掛。
3. 補齊 `sensors.yaml` 的 SLS/Orion/Shuttle DFI search_log、換掉有 600 m/s 限速的 `OEM729` 與拼裝 IMU、清除過期註解與假 `derived_from`。

### Phase 2：打破理想化環境，建立真正的整合模擬器 `Sim`
1. 實作 WGS84 橢球 + ECI↔ECEF + 統一平滑大氣（US1976↔NRLMSISE-00 連續過渡 + Sutherland 黏滯度 + 平均自由程）+ 真值/飛控分離大氣 + HWM14/IGRA2 風場與 Dryden/von Kármán 亂流。
2. 補齊時變 CoM/慣量 6DOF + 耦合 2D 晃動 + 紊流轉捩/輻射-傳導耦合 TPS + 3D 移動有限塔臂接觸 + 含姿態/偏差/黑障之 EKF + 3D 自轉再入與大氣上升導引。
3. 將全部子系統真正接入 `core/src/lib.rs::Sim::step` 並擴充 snapshot 協議。

### Phase 3：大規模擴充測試矩陣
1. 全面禁止測試讀取 `unverified` 的 `placeholder`。
2. 補齊 `core/src/` inline 單元測試、`proptest` 邊界與模糊測試、多物理耦合測試、非理想環境蒙地卡羅（風切/亂流/黑障/極端日）、故障注入（引擎熄火/致動器卡死/感測器異常）、推進暫態（`C37`）、全任務閉迴路整合與真實 E2E 測試（`C31, C33–C36, C43`），以及 Flight 13/15 嚴格留出驗證。
