# 監督審查第 6 輪（2026-12-17）：開著的 Duet／Gemini PR

審查者：監督（測試品質）｜範圍：62 個開著的 PR（Duet 53、Gemini 9），main 119c412
CI：16 個 PR 的 offline（C74）工作因 spdf.gsfc.nasa.gov 下載逾時（curl 28）變紅，與 PR 無關，已重跑；重跑後除 D-30（#36，自身測試紅）外全綠。

## 結論
- **通過、可合併（合併等 Nicholas 本人同意）：** Gemini G-07～G-15（9 個）；Duet D-14、D-17、D-18、D-20、D-23、D-24、D-31、D-32、D-38、D-40～D-48、D-51～D-56、D-58～D-65、D-67～D-69、D-71～D-73、D-75～D-80（44 個）。
- **轉正式且 CI 綠即通過：** D-28（#23；G-15 逐格比對 624 列 1,248 格 0 差異）、D-66（#60）。
- **退回：** D-70（#68）：容差看過數值後才定；格線內插未處理約 0.6° 傾斜；h/a 1.80 與 D-45 差 0.0052 > D-45 的 u 0.0045 → 改用 D-45 的 yaml 與 u。
- **草稿已裁決（狀態維持進行中）：** D-01（#9，依 G-14：EGM2008 tide-free C̄n0 配其 GM/a、幾何用 WGS84、ERA eq. 5.15 + UT1≈UTC 誤差界 13.5″、容差依各來源精度、IAU 1361 W/m²）、D-25（#33，選 (a) STS-1 BP1801）、D-30（#36，Pr0.7 測試先改 report-only）、D-36（#37，0.645 二手保留、±15% 改回歸檢查）、D-39（#35，選 (a)，著陸區用各次飛行有來源的區域）、D-49（#57，選 1 Kenny 2009 RSRM，判準先定再算）。

## 合併順序注意
- D-17 與 D-23 都動 C137 報告：第二個合併後以 UPDATE_C137=1 重產。
- D-45 先於 D-70 修正版合併。
- Cargo.toml `[[test]]` 附加衝突：兩段都保留。
- D-24 的 gnc::check 相容層在依賴 PR 都合併後移除。

## 可派出的後續工作（給 spec 登記並派工）
1. C76：TP-2914 eq. (36b) 大後掠角模型，完成後恢復 Pr0.7 閘門（D-30 後續）。
2. C76：sigma_rel 改用 TM-2008 Table 3-15（D-30 後續）。
3. IMU 改 STIM377H，±1% FSO 拆成偏差與雜訊欄位，接 D-17 BiasedSensor（G-10 後續）。
4. G-12 稽核修正：kind 欄位、audit.ts 標旗、移除 S3、ascent.yaml 文字、C62 掃描 dimensions.yaml。
5. C99（build）：RVac 3 出口直徑由類比喉徑 0.1108 m 與 ε 81.55 算得 2.00 m，SpaceX 公布 2.3 m（D-63）→ 以 MA 旗標調和，不得調參遷就。
6. C126（spec）：GLB 並非完美球體（扁率約 0.00335），修正文字並更新授權狀態（G-13）。
7. C105 風場整合：§2.3.15 垂直模型；表格移到 data/reference；IGRA 以上用 ERA5（G-09；HWM14 無授權不得放進 repo；MIL-F-8785C 記 SHA；補 1000–2000 ft 缺口）。
8. 真值大氣改用 ERA5：D-72 發現對流層比 US1976 暖 9–14 K。
9. C74 offline（build）：NRL 鏡像備援並記 SHA；Rust 對官方 Fortran 17 個案例比對。
10. C73 規則：參數 yaml 必須列入 DATA_FILES；排除 `#[cfg(test)] mod` 檔。
11. 單位與來源欄位：D-59 `kg m2`、D-61 source 欄位。
12. 底視角改用官方 webcast 畫面（Flickr 被擋）。
13. TR R-6 Figs 8(b)–(e) 超音速數位化（D-36 後續）；Gemini 取得 Crist／Ashkenas & Sherman 1966。
14. 催化三層測試（G-08 後續）。
15. TP-1207 獨立資料（D-36／D-49 相關）。
16. G-11：Pad 2 手臂長度不得沿用 Pad 1（36.8 m），需另找來源。
17. G-07：壁面焓統一用 D-21 的 1.519 MJ/kg（N2/O2）；target_range 與 300 psf q 限制類比不接受，維持 unverified，C76 報告實測峰值 q。

各 PR 詳見 docs/duet-review/ 與 docs/gemini-review/ 的審查檔。
