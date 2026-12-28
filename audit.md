# `kawal forge build-ko` — 12-Gate Binary Safety & Parity Audit

- **Built**: 107/107 `.ko` modules (0 build failures)
- **All 12 Safety Gates Passed (G1–G12)**: 107/107
- **Total Global `zeroed()` Fallbacks (G9)**: 0
- **Total Wall Time**: 669.68s

## Subsystem Summary

| Subsystem | Built | 12/12 Gates | TUs | ABI✓ | `fp_neon` | Non-K UND | ZeroFB | Rust `.text` | Ref C `.text` | `.text` Δ | Rust `.rodata` | Ref C `.rodata` |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `nxp/opensource/driver` | 1/1 | 1/1 | 5 | 177 | 0 | 0 | 0 | 13769 B | 11973 B | +15.0% | 5808 B | 5872 B |
| `qcom/opensource/audio-kernel` | 42/42 | 42/42 | 86 | 9358 | 0 | 0 | 0 | 624666 B | 531154 B | +17.6% | 964070 B | 970551 B |
| `qcom/opensource/bt-kernel` | 5/5 | 5/5 | 13 | 1173 | 0 | 0 | 0 | 87577 B | 71005 B | +23.3% | 37513 B | 37606 B |
| `qcom/opensource/camera-kernel` | 4/4 | 4/4 | 155 | 13208 | 0 | 0 | 0 | 2145088 B | 1711412 B | +25.3% | 551321 B | 556390 B |
| `qcom/opensource/data-kernel` | 1/1 | 1/1 | 1 | 61 | 0 | 0 | 0 | 3809 B | 3465 B | +9.9% | 1816 B | 1816 B |
| `qcom/opensource/dataipa` | 4/4 | 4/4 | 61 | 10511 | 0 | 0 | 0 | 1596832 B | 1402752 B | +13.8% | 685681 B | 688393 B |
| `qcom/opensource/datarmnet` | 2/2 | 2/2 | 18 | 1178 | 0 | 0 | 0 | 124498 B | 108274 B | +15.0% | 8834 B | 8844 B |
| `qcom/opensource/datarmnet-ext` | 8/8 | 8/8 | 31 | 2452 | 0 | 0 | 0 | 194884 B | 137616 B | +41.6% | 13839 B | 14194 B |
| `qcom/opensource/display-drivers` | 1/1 | 1/1 | 159 | 11024 | 0 | 0 | 0 | 1897561 B | 1587397 B | +19.5% | 533388 B | 540260 B |
| `qcom/opensource/dsp-kernel` | 1/1 | 1/1 | 2 | 707 | 0 | 0 | 0 | 74145 B | 70421 B | +5.3% | 11352 B | 11440 B |
| `qcom/opensource/eva-kernel` | 1/1 | 1/1 | 24 | 1621 | 0 | 0 | 0 | 264345 B | 225909 B | +17.0% | 108384 B | 109180 B |
| `qcom/opensource/graphics-kernel` | 1/1 | 1/1 | 75 | 4902 | 0 | 0 | 0 | 1165497 B | 728133 B | +60.1% | 215356 B | 216396 B |
| `qcom/opensource/mm-drivers` | 3/3 | 3/3 | 10 | 668 | 0 | 0 | 0 | 91647 B | 82911 B | +10.5% | 50320 B | 50312 B |
| `qcom/opensource/mmrm-driver` | 1/1 | 1/1 | 6 | 259 | 0 | 0 | 0 | 20629 B | 18893 B | +9.2% | 10232 B | 10296 B |
| `qcom/opensource/securemsm-kernel` | 9/9 | 9/9 | 15 | 2943 | 0 | 0 | 0 | 245457 B | 213785 B | +14.8% | 62304 B | 62577 B |
| `qcom/opensource/spu-kernel` | 2/2 | 2/2 | 2 | 376 | 0 | 0 | 0 | 56434 B | 39626 B | +42.4% | 23248 B | 23440 B |
| `qcom/opensource/synx-kernel` | 3/3 | 3/3 | 8 | 800 | 0 | 0 | 0 | 127179 B | 107031 B | +18.8% | 36256 B | 36242 B |
| `qcom/opensource/touch-drivers` | 8/8 | 8/8 | 49 | 3145 | 0 | 0 | 0 | 509240 B | 448200 B | +13.6% | 198759 B | 199668 B |
| `qcom/opensource/video-driver` | 2/2 | 2/2 | 73 | 3737 | 0 | 0 | 0 | 858170 B | 642178 B | +33.6% | 231694 B | 233278 B |
| `qcom/opensource/wlan` | 8/8 | 8/8 | 781 | 67429 | 0 | 0 | 0 | 7826624 B | 5307708 B | +47.5% | 1646602 B | 1672958 B |
| **TOTAL** | **107/107** | **107/107** | **1574** | **135729** | **0** | **0** | **0** | **17928051 B** | **13449843 B** | **+33.3%** | **5396777 B** | **5449713 B** |

## Per-Module Audit Table (107 modules)

| Module | Subsystem | TUs | Chunks | ABI✓ | `fp_neon` | Non-K UND | Dup/Tag/ZeroFB | `alloc_tags` (R/C) | `__ex_table` (R/C, ex/ua) | `.init`/`.exit` (R/C) | Exports (R/C) | Aliases (R/C) | Rust `.text` | Ref C `.text` | Δ | Verdict |
|---|---|---:|---:|---:|---:|---:|---|---|---|---|---|---|---:|---:|---:|---|
| `nxp-nci` | `nxp/opensource/driver` | 5 | 1 | 177 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 0/0 | 2/2 | 13769 B | 11973 B | +15.0% | PASS (12/12) |
| `adsp_loader_dlkm` | `qcom/opensource/audio-kernel` | 1 | 1 | 67 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 0/0 | 2/2 | 2173 B | 2113 B | +2.8% | PASS (12/12) |
| `audio_pkt_dlkm` | `qcom/opensource/audio-kernel` | 1 | 1 | 163 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 0/0 | 4/4 | 5065 B | 4821 B | +5.1% | PASS (12/12) |
| `audio_prm_dlkm` | `qcom/opensource/audio-kernel` | 1 | 1 | 149 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 5/5 | 2/2 | 2893 B | 2677 B | +8.1% | PASS (12/12) |
| `audpkt_ion_dlkm` | `qcom/opensource/audio-kernel` | 1 | 1 | 107 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/N vs Y/N | 2/2 | 4/4 | 5053 B | 4589 B | +10.1% | PASS (12/12) |
| `aw882xx_dlkm` | `qcom/opensource/audio-kernel` | 8 | 1 | 777 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 0/0 | 1/1 | 83249 B | 66429 B | +25.3% | PASS (12/12) |
| `gpr_dlkm` | `qcom/opensource/audio-kernel` | 1 | 1 | 142 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 8/8 | 2/2 | 4501 B | 3741 B | +20.3% | PASS (12/12) |
| `hdmi_dlkm` | `qcom/opensource/audio-kernel` | 1 | 1 | 194 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 0/0 | 2/2 | 4633 B | 4317 B | +7.3% | PASS (12/12) |
| `lpass_bt_swr_dlkm` | `qcom/opensource/audio-kernel` | 1 | 1 | 119 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 0/0 | 2/2 | 3665 B | 3445 B | +6.4% | PASS (12/12) |
| `lpass_cdc_dlkm` | `qcom/opensource/audio-kernel` | 6 | 1 | 245 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 26/26 | 4/4 | 21165 B | 17701 B | +19.6% | PASS (12/12) |
| `lpass_cdc_rx_macro_dlkm` | `qcom/opensource/audio-kernel` | 1 | 1 | 382 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 1/1 | 0/0 | 29905 B | 21669 B | +38.0% | PASS (12/12) |
| `lpass_cdc_tx_macro_dlkm` | `qcom/opensource/audio-kernel` | 1 | 1 | 341 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 1/1 | 0/0 | 15753 B | 10889 B | +44.7% | PASS (12/12) |
| `lpass_cdc_va_macro_dlkm` | `qcom/opensource/audio-kernel` | 1 | 1 | 331 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 0/0 | 0/0 | 17229 B | 15865 B | +8.6% | PASS (12/12) |
| `lpass_cdc_wsa2_macro_dlkm` | `qcom/opensource/audio-kernel` | 1 | 1 | 304 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 0/0 | 0/0 | 27545 B | 25825 B | +6.7% | PASS (12/12) |
| `lpass_cdc_wsa_macro_dlkm` | `qcom/opensource/audio-kernel` | 1 | 1 | 313 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 0/0 | 0/0 | 26817 B | 25009 B | +7.2% | PASS (12/12) |
| `machine_dlkm` | `qcom/opensource/audio-kernel` | 2 | 1 | 522 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 4/4 | 5/5 | 21061 B | 19913 B | +5.8% | PASS (12/12) |
| `mbhc_dlkm` | `qcom/opensource/audio-kernel` | 2 | 1 | 229 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 15/15 | 0/0 | 35405 B | 30545 B | +15.9% | PASS (12/12) |
| `pinctrl_lpi_dlkm` | `qcom/opensource/audio-kernel` | 1 | 1 | 179 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 0/0 | 2/2 | 5917 B | 5357 B | +10.5% | PASS (12/12) |
| `q6_dlkm` | `qcom/opensource/audio-kernel` | 2 | 1 | 39 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 6/6 | 0/0 | 225 B | 213 B | +5.6% | PASS (12/12) |
| `q6_notifier_dlkm` | `qcom/opensource/audio-kernel` | 2 | 1 | 91 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 5/5 | 2/2 | 3761 B | 3021 B | +24.5% | PASS (12/12) |
| `q6_pdr_dlkm` | `qcom/opensource/audio-kernel` | 1 | 1 | 5 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 2/2 | 0/0 | 201 B | 177 B | +13.6% | PASS (12/12) |
| `qmp_dlkm` | `qcom/opensource/audio-kernel` | 2 | 1 | 291 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 4/4 | 0/0 | 10465 B | 8689 B | +20.4% | PASS (12/12) |
| `sdca_registers_dlkm` | `qcom/opensource/audio-kernel` | 1 | 1 | 29 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | N/N vs N/N | 2/2 | 0/0 | 1857 B | 1721 B | +7.9% | PASS (12/12) |
| `sia91xx_dlkm` | `qcom/opensource/audio-kernel` | 5 | 1 | 438 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 17/17 | 24/24 | 36885 B | 28329 B | +30.2% | PASS (12/12) |
| `sia91xx_tuning_dlkm` | `qcom/opensource/audio-kernel` | 2 | 1 | 55 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 0/0 | 0/0 | 3405 B | 3189 B | +6.8% | PASS (12/12) |
| `snd_event_dlkm` | `qcom/opensource/audio-kernel` | 1 | 1 | 66 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | N/N vs N/N | 6/6 | 0/0 | 3177 B | 2929 B | +8.5% | PASS (12/12) |
| `spf_core_dlkm` | `qcom/opensource/audio-kernel` | 2 | 1 | 105 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 5/5 | 2/2 | 3277 B | 3105 B | +5.5% | PASS (12/12) |
| `stub_dlkm` | `qcom/opensource/audio-kernel` | 1 | 1 | 36 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 0/0 | 0/0 | 137 B | 145 B | -5.5% | PASS (12/12) |
| `swr_ctrl_dlkm` | `qcom/opensource/audio-kernel` | 1 | 1 | 328 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 1/1 | 1/1 | 42577 B | 33537 B | +27.0% | PASS (12/12) |
| `swr_dlkm` | `qcom/opensource/audio-kernel` | 2 | 1 | 176 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 28/28 | 1/1 | 8537 B | 7553 B | +13.0% | PASS (12/12) |
| `swr_dmic_dlkm` | `qcom/opensource/audio-kernel` | 1 | 1 | 191 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 0/0 | 0/0 | 4897 B | 4561 B | +7.4% | PASS (12/12) |
| `swr_haptics_dlkm` | `qcom/opensource/audio-kernel` | 1 | 1 | 198 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 0/0 | 0/0 | 6553 B | 6209 B | +5.5% | PASS (12/12) |
| `typec_analog_acc_dlkm` | `qcom/opensource/audio-kernel` | 1 | 1 | 27 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 1/1 | 0/0 | 637 B | 661 B | -3.6% | PASS (12/12) |
| `wcd9378_dlkm` | `qcom/opensource/audio-kernel` | 4 | 1 | 518 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 14/14 | 0/0 | 34705 B | 30273 B | +14.6% | PASS (12/12) |
| `wcd9378_slave_dlkm` | `qcom/opensource/audio-kernel` | 1 | 1 | 51 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 0/0 | 0/0 | 2805 B | 2353 B | +19.2% | PASS (12/12) |
| `wcd938x_dlkm` | `qcom/opensource/audio-kernel` | 4 | 1 | 509 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 16/16 | 0/0 | 36577 B | 31949 B | +14.5% | PASS (12/12) |
| `wcd938x_slave_dlkm` | `qcom/opensource/audio-kernel` | 1 | 1 | 69 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 0/0 | 0/0 | 2677 B | 2461 B | +8.8% | PASS (12/12) |
| `wcd939x_dlkm` | `qcom/opensource/audio-kernel` | 5 | 1 | 621 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 16/16 | 0/0 | 54929 B | 47189 B | +16.4% | PASS (12/12) |
| `wcd939x_slave_dlkm` | `qcom/opensource/audio-kernel` | 1 | 1 | 72 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 1/1 | 0/0 | 3021 B | 2545 B | +18.7% | PASS (12/12) |
| `wcd9xxx_dlkm` | `qcom/opensource/audio-kernel` | 4 | 1 | 115 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 5/5 | 2/2 | 8937 B | 7029 B | +27.1% | PASS (12/12) |
| `wcd_core_dlkm` | `qcom/opensource/audio-kernel` | 4 | 1 | 109 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 27/27 | 0/0 | 10353 B | 9161 B | +13.0% | PASS (12/12) |
| `wsa883x_dlkm` | `qcom/opensource/audio-kernel` | 3 | 1 | 317 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 3/3 | 0/0 | 13581 B | 12337 B | +10.1% | PASS (12/12) |
| `wsa884x_dlkm` | `qcom/opensource/audio-kernel` | 3 | 1 | 338 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 3/3 | 0/0 | 18461 B | 16913 B | +9.2% | PASS (12/12) |
| `bt_fm_swr` | `qcom/opensource/bt-kernel` | 3 | 1 | 142 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 0/0 | 0/0 | 5477 B | 3913 B | +40.0% | PASS (12/12) |
| `btfm_slim_codec` | `qcom/opensource/bt-kernel` | 3 | 1 | 178 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 0/0 | 2/2 | 8917 B | 7873 B | +13.3% | PASS (12/12) |
| `btfmcodec` | `qcom/opensource/bt-kernel` | 4 | 1 | 338 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 3/3 | 0/0 | 21661 B | 18061 B | +19.9% | PASS (12/12) |
| `btpower` | `qcom/opensource/bt-kernel` | 1 | 1 | 222 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 2/2 | 0/0 | 25193 B | 21809 B | +15.5% | PASS (12/12) |
| `radio-i2c-rtc6226-qca` | `qcom/opensource/bt-kernel` | 2 | 1 | 293 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 0/0 | 1/1 | 26329 B | 19349 B | +36.1% | PASS (12/12) |
| `camera` | `qcom/opensource/camera-kernel` | 148 | 2 | 12946 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | N/N vs N/N | 105/105 | 108/108 | 2122705 B | 1691649 B | +25.5% | PASS (12/12) |
| `cameralog` | `qcom/opensource/camera-kernel` | 1 | 1 | 50 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 1/1 | 0/0 | 2821 B | 2733 B | +3.2% | PASS (12/12) |
| `cameramsger` | `qcom/opensource/camera-kernel` | 5 | 1 | 114 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/N vs Y/N | 0/0 | 0/0 | 15305 B | 13041 B | +17.4% | PASS (12/12) |
| `mi_cam` | `qcom/opensource/camera-kernel` | 1 | 1 | 98 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 1/1 | 0/0 | 4257 B | 3989 B | +6.7% | PASS (12/12) |
| `smem-mailbox` | `qcom/opensource/data-kernel` | 1 | 1 | 61 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 4/4 | 2/2 | 3809 B | 3465 B | +9.9% | PASS (12/12) |
| `gsim` | `qcom/opensource/dataipa` | 4 | 1 | 663 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 82/82 | 0/0 | 102473 B | 96669 B | +6.0% | PASS (12/12) |
| `ipam` | `qcom/opensource/dataipa` | 54 | 1 | 8350 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 293/293 | 3/3 | 1458821 B | 1273569 B | +14.5% | PASS (12/12) |
| `ipanetm` | `qcom/opensource/dataipa` | 1 | 1 | 1144 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 0/0 | 0/0 | 505 B | 517 B | -2.3% | PASS (12/12) |
| `ipatestm` | `qcom/opensource/dataipa` | 2 | 1 | 354 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 0/0 | 0/0 | 35033 B | 31997 B | +9.5% | PASS (12/12) |
| `rmnet_core` | `qcom/opensource/datarmnet` | 16 | 1 | 1110 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 139/139 | 0/0 | 122141 B | 106245 B | +15.0% | PASS (12/12) |
| `rmnet_ctl` | `qcom/opensource/datarmnet` | 2 | 1 | 68 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 6/6 | 0/0 | 2357 B | 2029 B | +16.2% | PASS (12/12) |
| `rmnet_aps` | `qcom/opensource/datarmnet-ext` | 2 | 1 | 310 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 0/0 | 0/0 | 10541 B | 9681 B | +8.9% | PASS (12/12) |
| `rmnet_mem` | `qcom/opensource/datarmnet-ext` | 3 | 1 | 151 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 8/8 | 0/0 | 8121 B | 5369 B | +51.3% | PASS (12/12) |
| `rmnet_offload` | `qcom/opensource/datarmnet-ext` | 7 | 1 | 218 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 0/0 | 0/0 | 17101 B | 7465 B | +129.1% | PASS (12/12) |
| `rmnet_perf` | `qcom/opensource/datarmnet-ext` | 3 | 1 | 314 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 0/0 | 0/0 | 10645 B | 9437 B | +12.8% | PASS (12/12) |
| `rmnet_perf_tether` | `qcom/opensource/datarmnet-ext` | 1 | 1 | 134 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 0/0 | 0/0 | 4505 B | 3593 B | +25.4% | PASS (12/12) |
| `rmnet_sch` | `qcom/opensource/datarmnet-ext` | 1 | 1 | 71 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 0/0 | 0/0 | 2449 B | 2429 B | +0.8% | PASS (12/12) |
| `rmnet_shs` | `qcom/opensource/datarmnet-ext` | 9 | 1 | 943 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 0/0 | 0/0 | 112789 B | 78281 B | +44.1% | PASS (12/12) |
| `rmnet_wlan` | `qcom/opensource/datarmnet-ext` | 5 | 1 | 311 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 0/0 | 0/0 | 28733 B | 21361 B | +34.5% | PASS (12/12) |
| `msm_drm` | `qcom/opensource/display-drivers` | 159 | 2 | 11024 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 37/37 | 16/16 | 1897561 B | 1587397 B | +19.5% | PASS (12/12) |
| `frpc-adsprpc` | `qcom/opensource/dsp-kernel` | 2 | 1 | 707 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | N/N vs N/N | 3/3 | 2/2 | 74145 B | 70421 B | +5.3% | PASS (12/12) |
| `msm-eva` | `qcom/opensource/eva-kernel` | 24 | 1 | 1621 | 0 | 0 | 0/0/0 | 0/0 | 888/1092 (74/74) | Y/Y vs Y/Y | 8/8 | 20/20 | 264345 B | 225909 B | +17.0% | PASS (12/12) |
| `msm_kgsl` | `qcom/opensource/graphics-kernel` | 75 | 1 | 4902 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 5/5 | 2/2 | 1165497 B | 728133 B | +60.1% | PASS (12/12) |
| `msm_ext_display` | `qcom/opensource/mm-drivers` | 1 | 1 | 81 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/N vs Y/N | 4/4 | 2/2 | 3609 B | 3301 B | +9.3% | PASS (12/12) |
| `msm_hw_fence` | `qcom/opensource/mm-drivers` | 8 | 1 | 483 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 22/22 | 0/0 | 82469 B | 75129 B | +9.8% | PASS (12/12) |
| `sync_fence` | `qcom/opensource/mm-drivers` | 1 | 1 | 104 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 1/1 | 0/0 | 5569 B | 4481 B | +24.3% | PASS (12/12) |
| `msm-mmrm` | `qcom/opensource/mmrm-driver` | 6 | 1 | 259 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 7/7 | 2/2 | 20629 B | 18893 B | +9.2% | PASS (12/12) |
| `hdcp_qseecom_dlkm` | `qcom/opensource/securemsm-kernel` | 3 | 1 | 334 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 16/16 | 0/0 | 19877 B | 16005 B | +24.2% | PASS (12/12) |
| `qce50_dlkm` | `qcom/opensource/securemsm-kernel` | 1 | 1 | 481 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | N/N vs N/N | 18/18 | 0/0 | 67457 B | 55453 B | +21.6% | PASS (12/12) |
| `qcedev-mod_dlkm` | `qcom/opensource/securemsm-kernel` | 2 | 1 | 370 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | N/N vs N/N | 0/0 | 4/4 | 22905 B | 19929 B | +14.9% | PASS (12/12) |
| `qcrypto-msm_dlkm` | `qcom/opensource/securemsm-kernel` | 1 | 1 | 486 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 12/12 | 0/0 | 35413 B | 31597 B | +12.1% | PASS (12/12) |
| `qrng_dlkm` | `qcom/opensource/securemsm-kernel` | 1 | 1 | 85 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 0/0 | 0/0 | 2497 B | 2329 B | +7.2% | PASS (12/12) |
| `qseecom_dlkm` | `qcom/opensource/securemsm-kernel` | 1 | 1 | 634 | 0 | 0 | 0/0/0 | 0/0 | 12/12 (1/1) | N/N vs N/N | 0/0 | 0/0 | 67465 B | 61781 B | +9.2% | PASS (12/12) |
| `smcinvoke_dlkm` | `qcom/opensource/securemsm-kernel` | 3 | 1 | 203 | 0 | 0 | 0/0/0 | 0/0 | 12/12 (1/1) | Y/Y vs Y/Y | 2/2 | 0/0 | 16021 B | 13365 B | +19.9% | PASS (12/12) |
| `smmu_proxy_dlkm` | `qcom/opensource/securemsm-kernel` | 2 | 1 | 144 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/N vs Y/N | 2/2 | 0/0 | 4829 B | 4513 B | +7.0% | PASS (12/12) |
| `tz_log_dlkm` | `qcom/opensource/securemsm-kernel` | 1 | 1 | 206 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 0/0 | 0/0 | 8993 B | 8813 B | +2.0% | PASS (12/12) |
| `spcom` | `qcom/opensource/spu-kernel` | 1 | 1 | 274 | 0 | 0 | 0/0/0 | 0/0 | 48/48 (4/4) | Y/Y vs Y/Y | 0/0 | 2/2 | 48017 B | 30329 B | +58.3% | PASS (12/12) |
| `spss_utils` | `qcom/opensource/spu-kernel` | 1 | 1 | 102 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 0/0 | 0/0 | 8417 B | 9297 B | -9.5% | PASS (12/12) |
| `ipclite` | `qcom/opensource/synx-kernel` | 1 | 1 | 240 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 18/18 | 2/2 | 23025 B | 22617 B | +1.8% | PASS (12/12) |
| `ipclite_test` | `qcom/opensource/synx-kernel` | 1 | 1 | 100 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 0/0 | 0/0 | 16569 B | 16089 B | +3.0% | PASS (12/12) |
| `synx-driver` | `qcom/opensource/synx-kernel` | 6 | 1 | 460 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 25/25 | 0/0 | 87585 B | 68325 B | +28.2% | PASS (12/12) |
| `atmel_mxt_ts` | `qcom/opensource/touch-drivers` | 1 | 1 | 263 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 0/0 | 15/15 | 20485 B | 18337 B | +11.7% | PASS (12/12) |
| `focaltech_fts` | `qcom/opensource/touch-drivers` | 9 | 1 | 385 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 0/0 | 2/2 | 46221 B | 38689 B | +19.5% | PASS (12/12) |
| `goodix_ts` | `qcom/opensource/touch-drivers` | 10 | 1 | 703 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 0/0 | 9/9 | 81477 B | 70073 B | +16.3% | PASS (12/12) |
| `nt36532_touch` | `qcom/opensource/touch-drivers` | 4 | 1 | 402 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 0/0 | 0/0 | 133309 B | 117345 B | +13.6% | PASS (12/12) |
| `nt36xxx-i2c` | `qcom/opensource/touch-drivers` | 4 | 1 | 190 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 0/0 | 0/0 | 42557 B | 35133 B | +21.1% | PASS (12/12) |
| `qts` | `qcom/opensource/touch-drivers` | 1 | 1 | 202 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | N/N vs N/N | 2/2 | 0/0 | 7581 B | 7049 B | +7.5% | PASS (12/12) |
| `st_fts` | `qcom/opensource/touch-drivers` | 11 | 1 | 484 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 0/0 | 0/0 | 124805 B | 117097 B | +6.6% | PASS (12/12) |
| `xiaomi_touch` | `qcom/opensource/touch-drivers` | 9 | 1 | 516 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 30/30 | 0/0 | 52805 B | 44477 B | +18.7% | PASS (12/12) |
| `msm_video` | `qcom/opensource/video-driver` | 38 | 1 | 2017 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 4/4 | 36/36 | 436981 B | 327233 B | +33.5% | PASS (12/12) |
| `video` | `qcom/opensource/video-driver` | 35 | 1 | 1720 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 4/4 | 36/36 | 421189 B | 314945 B | +33.7% | PASS (12/12) |
| `cnss2` | `qcom/opensource/wlan` | 9 | 1 | 1750 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 83/83 | 34/34 | 275377 B | 238429 B | +15.5% | PASS (12/12) |
| `cnss_nl` | `qcom/opensource/wlan` | 1 | 1 | 53 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 3/3 | 0/0 | 1261 B | 621 B | +103.1% | PASS (12/12) |
| `cnss_plat_ipc_qmi_svc` | `qcom/opensource/wlan` | 2 | 1 | 152 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 15/15 | 0/0 | 9257 B | 8465 B | +9.4% | PASS (12/12) |
| `cnss_prealloc` | `qcom/opensource/wlan` | 1 | 1 | 101 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 7/7 | 0/0 | 5437 B | 5093 B | +6.8% | PASS (12/12) |
| `cnss_utils` | `qcom/opensource/wlan` | 1 | 1 | 82 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 16/16 | 0/0 | 3669 B | 3249 B | +12.9% | PASS (12/12) |
| `icnss2` | `qcom/opensource/wlan` | 5 | 1 | 1464 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/Y vs Y/Y | 62/62 | 14/14 | 119425 B | 109265 B | +9.3% | PASS (12/12) |
| `qca_cld3_wcn7750` | `qcom/opensource/wlan` | 759 | 7 | 63816 | 0 | 0 | 0/0/0 | 0/0 | 36/24 (3/3) | N/Y vs N/Y | 943/943 | 0/0 | 7412073 B | 4942485 B | +50.0% | PASS (12/12) |
| `wlan_firmware_service` | `qcom/opensource/wlan` | 3 | 1 | 11 | 0 | 0 | 0/0/0 | 0/0 | 0/0 | Y/N vs Y/N | 132/132 | 0/0 | 125 B | 101 B | +23.8% | PASS (12/12) |
