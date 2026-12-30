# 裁定 133：C111 選增益第一次正式計算（52640685314）

日期：2026-12-30。對象：執行 52640685314，提交 `893817b1add90abbf8b2e3469e8e3304782539d8`。

## 1. 結論

1. **這次的「208 格全部 0 分」作廢，不能解讀成「星艦找不到增益」。** 208 格每一格都在點 14059826 得 0 分，而那一點的側力斜率是程式算錯的，不是氣動力。執行紀錄保留，標「程式錯誤，作廢」。
2. **可以修正後從頭重跑。** 修法在第 5 節，只改斜率的算法和加一條測試。門檻、208 格、組合、時間點、攻角、氣動表、種子都不改。
3. **165124 與 2622596 兩點不改。** 那裡的斜率照氣動表算是對的，照原樣留著（第 4 節）。
4. 新提交符合第 6 節就可以直接起跑，不必再送審。修正後會不會有格子通過，我沒有算，現在不知道。

這不是合併 main 的放行，C111 不打勾。

## 2. 我核對了什麼

- `893817b1` 和審過的 `781181e8` 只差方法文件與 `C111_gains_run.rs`，後者就是裁定 132 給的檔（`b2972be0…`）。所有工作都成功。
- **結果檔我沒有下載到**（這裡連不到 GitHub 存放結果檔的主機），所以沒有核對它的 sha256。改用同一個提交自己重算這三點、208 格：

| 在哪幾點得 0 分 | 格數 |
|---|---|
| 只有 14059826 | 184 |
| 14059826 與 2622596 | 1 |
| 三點都是 | 23 |

208 格都有至少一點是 0 分，和製作端報的 184、23、1 相符。分數取最低的一點，所以「沒有一格通過」照舊程式是對的；錯在輸入的斜率。

## 3. 點 14059826：假的跳階

**原因。** 機身的零點偏差（±0.06）是一個固定的力。程式每次都挑「讓力矩更不利」的那個方向（`try_aero_at` 的 `side`）。機身力的作用點經過重心時，這個方向會反過來，力矩在那裡剛好是 0，所以連續；但側力一下子差 2 × 0.06 × 動壓 × 面積。

這一點的重心在 64.402 m，作用點在 10.10° 是 64.411 m、10.11° 是 64.388 m。±0.01° 的差分剛好跨過去，就把約 29 kN 除以 0.02°，變成 −8.04×10⁷ N/rad。跳階的來源是我們自己的選法，不是空氣的性質。製作端猜「跳階被差分放大」是對的。

**跳階處的斜率怎麼取**：先在中心攻角決定方向，差分的兩端用同一個方向。
- 固定的力沒有側力斜率；力矩斜率只剩「作用點隨攻角移動」那一項，裁定 128 要的就是它。
- **沒有放寬。** 換邊前後的兩個力矩斜率大小相同、正負相反，正好由「零點偏差取正」和「取負」兩種組合各算一次，都還在 49,152 組裡。
- 不用加大差分間距、平均、跳過這一點，或拿掉零點偏差。那些都會蓋掉別的東西。

**影響範圍。** 我把 96 種端點 × 4 條軌跡 × 2 種重心、每個時刻、4.9、5.1、9.9、10.1° 全部掃過（251,904 處，每處代表 64 組；0° 兩端對稱，不會跨）。會跨過去的只有 24 處，全在同一條軌跡的 106.6 秒、10.1°，也就是 1,536 組。其他地方不受這個錯影響。
改成 1 秒間距時會多出新的時刻，修法一樣管用。

## 4. 點 165124 與 2622596：保留

我用氣動表直接重算，4.9° 的斜率沒有算錯。它大，是因為表的「下限」在 5° 換了規則（`C107_2d_second_method.md`）：5° 以上只用逐點比值，0 到 5° 之間取「斜率比值」與「逐點比值」的外側。所以同一條下限曲線：

| 馬赫 1.16，機身下限 | 4° | 5° |
|---|---|---|
| C_N | 0.033 | 0.129 |
| 作用點 | 43.6 m | 93.6 m |

一度之內力變 3.9 倍、作用點移 50 m。範圍本身沒有錯，真值應在範圍裡；但**沒有一支箭身會照著下限曲線走**，所以這一段的斜率比任何量測都陡，偏嚴。

仍然不改，理由：
- 這是起跑前就定好的取法，現在看過結果才改，就是照結果調。
- 它只另外擋下 24 格，就是 0.05 到 0.07 Hz 的全部（3 × 8 格）。控制律給的力矩剛性（ω_c²I + 標稱 M_α）在 0.07 Hz 約 1.7×10⁹ N·m/rad，和這裡的 M_α 差不多，更低的頻率就不夠，擋下來在物理上說得通。
- 要在結論裡寫明：4.9° 的斜率含表的規則改變，偏嚴。

**先定好**：重跑後如果又是沒有一格通過，停下送審，並列出每一格死在哪些點。那時才可以討論 4 到 5° 的斜率上限，而且只能用有來源的量測斜率推，不能刪點、不能換攻角、不能看哪一種會過再選。

## 5. 修法

`git apply` 下面的差異檔。套完後 `git hash-object`：

| 檔案 | 應該是 |
|---|---|
| `core/src/mission/attitude_flight.rs` | `d760505ca919f0eb092fa6781b54292d2b54f079` |
| `core/src/mission/attitude_flight/linear.rs` | `59711784eff60c1e59007b813765a7a7ae302080` |
| `tests/checkpoints/C111_gains_run.rs` | `28fee870dc6813c2050e93488591d2c5cad7d8e7` |

新測試 `a_slope_keeps_one_side_of_the_offset`：找出作用點等於重心的攻角，在它的兩側、零點偏差的正負兩種，和用表直接算的斜率比，上限 1e-6。舊程式過不了（側力斜率 −1.45×10⁸ 對 4.8×10⁶ N/rad）。

套用後我跑了 13 個用到這段程式的測試檔：75 條通過、0 條沒過、2 條是正式執行用的，照設定略過。C73 與三個相關的檔案檢查 38 條通過。其餘測試沒有跑，由四項 CI 檢查。

```diff
diff --git a/core/src/mission/attitude_flight.rs b/core/src/mission/attitude_flight.rs
index ffcaace..d760505 100644
--- a/core/src/mission/attitude_flight.rs
+++ b/core/src/mission/attitude_flight.rs
@@ -346,6 +346,10 @@ impl Setup {
     }
 }
 
+fn on_side(plain: NormalForce, extra: Option<NormalForce>, side: f64) -> NormalForce {
+    extra.map_or(plain, |x| NormalForce { force: plain.force + x.force * side, moment: plain.moment + x.moment * side, ..plain })
+}
+
 /// Angle of attack [deg] (pitch, yaw) of a stream with these body components.
 fn angle_of_attack(v: &Vector3<f64>) -> Vector2<f64> {
     let across = Vector2::new(-v.y, -v.z);
@@ -462,15 +466,26 @@ impl AttitudeFlight {
     }
 
     fn try_aero_at(&self, mach: f64, alpha: &Vector2<f64>, centre: f64) -> Result<Option<NormalForce>, InputError> {
+        Ok(self.try_offset(mach, alpha)?.map(|(plain, extra)| on_side(plain, extra, self.offset_side(&extra, centre))))
+    }
+
+    /// The side on which the offset turns the vehicle the way it points itself, 1 or -1.
+    /// It changes where the force of the body passes the centre of mass, and the force
+    /// then jumps by twice the offset. That is our choice of the worst, no property of
+    /// the air: a slope is taken with one side at both ends (ruling 133).
+    fn offset_side(&self, extra: &Option<NormalForce>, centre: f64) -> f64 {
+        if extra.is_some_and(|x| x.about(centre).dot(&self.setup.truth.aero_offset) < 0.0) { -1.0 } else { 1.0 }
+    }
+
+    /// Without the constant offset of the body, and what the offset adds, if there is one.
+    fn try_offset(&self, mach: f64, alpha: &Vector2<f64>) -> Result<Option<(NormalForce, Option<NormalForce>)>, InputError> {
         let truth = &self.setup.truth;
         let Some(plain) = truth.aero.try_eval(mach, alpha, &Vector2::zeros())? else { return Ok(None) };
         if truth.aero_offset == Vector2::zeros() {
-            return Ok(Some(plain));
+            return Ok(Some((plain, None)));
         }
         let Some(with) = truth.aero.try_eval(mach, alpha, &truth.aero_offset)? else { return Ok(None) };
-        let extra = NormalForce { force: with.force - plain.force, moment: with.moment - plain.moment, ..plain };
-        let side = if extra.about(centre).dot(&truth.aero_offset) < 0.0 { -1.0 } else { 1.0 };
-        Ok(Some(NormalForce { force: plain.force + extra.force * side, moment: plain.moment + extra.moment * side, ..plain }))
+        Ok(Some((plain, Some(NormalForce { force: with.force - plain.force, moment: with.moment - plain.moment, ..plain }))))
     }
 
     /// Moments that act without any deflection, and the moment per radian of it.
diff --git a/core/src/mission/attitude_flight/linear.rs b/core/src/mission/attitude_flight/linear.rs
index 6716481..5971178 100644
--- a/core/src/mission/attitude_flight/linear.rs
+++ b/core/src/mission/attitude_flight/linear.rs
@@ -60,11 +60,13 @@ impl AttitudeFlight {
         let axial = thrust - setup.ascent.stage.try_axial_force(&air)?;
         let alpha = super::angle_of_attack(&(Self::rotation(s).transpose() * air.velocity_eci));
         let mach = speed / air.at.speed_of_sound;
+        let Some((_, extra)) = self.try_offset(mach, &alpha)? else { return Ok(None) };
+        let side = self.offset_side(&extra, centre);
         let mut out = Vec::with_capacity(2);
         for k in 0..2 {
-            let at = |side: f64| -> Result<Option<Pair>, InputError> {
-                let read = self.try_aero_at(mach, &(alpha + unit(k) * (side * ALPHA_STEP)), centre)?;
-                Ok(read.map(|f| [f.force[k] * scale, f.about(centre)[k] * scale]))
+            let at = |end: f64| -> Result<Option<Pair>, InputError> {
+                let read = self.try_offset(mach, &(alpha + unit(k) * (end * ALPHA_STEP)))?;
+                Ok(read.map(|(plain, extra)| super::on_side(plain, extra, side)).map(|f| [f.force[k] * scale, f.about(centre)[k] * scale]))
             };
             let (Some(up), Some(down)) = (at(1.0)?, at(-1.0)?) else { return Ok(None) };
             let [normal_force, aero_moment] = slope(up, down, ALPHA_STEP.to_radians());
diff --git a/tests/checkpoints/C111_gains_run.rs b/tests/checkpoints/C111_gains_run.rs
index b2972be..28fee87 100644
--- a/tests/checkpoints/C111_gains_run.rs
+++ b/tests/checkpoints/C111_gains_run.rs
@@ -18,7 +18,12 @@
 //!     Mach 0.3, at the largest dynamic pressure and on both sides of the cutoff; the
 //!     angle and the offset lie in the plane that is asked for; at every one of the
 //!     96 ends the turning is damped, or driven, and never neither, so that no pole of the attitude alone lies on
-//!     the imaginary axis, where the Nyquist count refuses.
+//!     the imaginary axis, where the Nyquist count refuses;
+//!  6. ruling 133: where the force of the body passes the centre of mass the offset
+//!     changes its side, which is our choice of the worst; on both sides of that
+//!     angle, for both signs, the slopes are those of the table with one side kept,
+//!     within 1e-6. The first formal run (52640685314) gave every cell the score 0 at
+//!     one such place.
 //! NOT covered: margins of Starship.
 
 #[path = "../support/ascent_cases.rs"]
@@ -261,6 +266,55 @@ fn everything_of_starship_is_listed() {
     assert_eq!(corners.len(), 8);
 }
 
+/// Slopes only. No margin is computed.
+#[test]
+fn a_slope_keeps_one_side_of_the_offset() {
+    let all = Combinations::try_load(2.0, &[]).unwrap();
+    let (step, mut seen) = (0.01, 0);
+    // both signs of the offset, in the yaw plane, of the place that stopped the run
+    for member in [429usize, 429 ^ 8] {
+        let c = all.at(member);
+        let (s, k) = (all.setup(&c), c.plane());
+        let mut f = all.flight(&c).unwrap();
+        for m in all.moments(&c).iter().filter(|m| (2.6..3.0).contains(&m.mach)) {
+            let table = &s.truth.aero.main;
+            ascent_looks::try_planes_at(&mut f, m, 10.1, k).unwrap().unwrap();
+            let centre = s.truth.mass.centre.try_eval(&[f.propellant()]).unwrap().unwrap();
+            let ahead = |a: f64| table.body_station.try_eval(&[m.mach, a]).unwrap().unwrap() - centre;
+            let (mut low, mut high) = (7.6, 12.4);
+            if ahead(low) * ahead(high) > 0.0 {
+                continue;
+            }
+            for _ in 0..60 {
+                let middle = 0.5 * (low + high);
+                if ahead(low) * ahead(middle) > 0.0 { low = middle } else { high = middle }
+            }
+            // not across a node of the table
+            if (low - 10.0).abs() < 0.05 {
+                continue;
+            }
+            for angle in [low - 0.5 * step, low + 0.5 * step] {
+                let plane = ascent_looks::try_planes_at(&mut f, m, angle, k).unwrap().unwrap()[k];
+                let cycle = f.try_cycle_step().unwrap().unwrap();
+                let (scale, turned) = (cycle.dynamic_pressure * s.ascent.stage.reference_area, 2.0 * f64::to_radians(step));
+                let read = |a: f64| {
+                    let mut alpha = cycle.alpha;
+                    alpha[k] += a;
+                    s.truth.aero.try_eval(cycle.mach, &alpha, &Default::default()).unwrap().unwrap()
+                };
+                let (up, down) = (read(step), read(-step));
+                let offset = s.truth.aero_offset[k] * ahead(angle).signum() * (ahead(angle + step) - ahead(angle - step));
+                let force = scale * (up.force[k] - down.force[k]) / turned;
+                let moment = scale * (up.about(centre)[k] - down.about(centre)[k] + offset) / turned;
+                assert!((plane.normal_force / force - 1.0).abs() < 1e-6, "{plane:?} {force}");
+                assert!((plane.aero_moment - moment).abs() < 1e-6 * plane.normal_force.abs() * 124.0, "{plane:?} {moment}");
+                seen += 1;
+            }
+        }
+    }
+    assert!(seen >= 8, "{seen}");
+}
+
 /// `try_harden` with every place opened once: to open one of Starship takes a quarter
 /// of a second, and there may be 208 places for 208 cells (ruling 132).
 fn harden_once(source: &dyn Source, bounds: &[Bound]) -> Vec<Bound> {
```

## 6. 可以起跑的提交

全部符合就可以推 `c111-gains`，不必再送審：
1. 內容是 `893817b1` 加上第 5 節三個檔（雜湊相同），另外只能動方法文件。
2. 這個提交四項 CI 全綠。不要併入新的 main。
3. 從頭跑，不接用 52640685314 的任何中途檔。

裁定 132 第 5 節全部照舊：起跑後不得改的、每種結果的下一步、可以改而不必送審的。結果先送我，審過才跑時域。
方法文件加一段：第一次執行作廢的原因、斜率的取法、4.9° 的說明（第 4 節）。

## 7. 時域之前要回答的一件事（不擋這次重跑）

飛行程式也用同一個選法，所以飛行中作用點經過重心時，側力會跳 2 × 0.06 × 動壓 × 面積。力矩連續，姿態不受影響；側移會。真的偏差方向固定，不會跳。
送時域結果時，請列出每次飛行換邊幾次，並用「方向固定、正負各一次」重跑側移最大的一組，列出差多少。
