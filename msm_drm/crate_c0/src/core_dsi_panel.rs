// ===========================================================================
// LAYER 1: Module Core Logic — dsi_panel
// Source: qcom/opensource/display-drivers/msm/dsi/dsi_panel.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_drm_c0_t117_dsi_parser_get_of_utils"]
    fn dsi_parser_get_of_utils() -> *mut dsi_parser_utils;
    #[link_name = "__kabi_wrap_msm_drm_c0_t117_dsi_parser_get_parser_utils"]
    fn dsi_parser_get_parser_utils() -> *mut dsi_parser_utils;
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    #[unsafe(no_mangle)]
    pub static mut cmd_set_prop_map: [*const u8; 151] = unsafe { { let mut __init: [*const u8; 151] = core::mem::zeroed();
__init[0] = ((b"qcom,mdss-dsi-pre-on-command\0".as_ptr()) as *const u8);
__init[1] = ((b"qcom,mdss-dsi-on-command\0".as_ptr()) as *const u8);
__init[2] = ((b"qcom,vid-on-commands\0".as_ptr()) as *const u8);
__init[3] = ((b"qcom,cmd-on-commands\0".as_ptr()) as *const u8);
__init[4] = ((b"qcom,mdss-dsi-post-panel-on-command\0".as_ptr()) as *const u8);
__init[5] = ((b"qcom,mdss-dsi-pre-off-command\0".as_ptr()) as *const u8);
__init[6] = ((b"qcom,mdss-dsi-off-command\0".as_ptr()) as *const u8);
__init[7] = ((b"qcom,mdss-dsi-post-off-command\0".as_ptr()) as *const u8);
__init[8] = ((b"qcom,mdss-dsi-pre-res-switch\0".as_ptr()) as *const u8);
__init[9] = ((b"qcom,mdss-dsi-res-switch\0".as_ptr()) as *const u8);
__init[10] = ((b"qcom,mdss-dsi-post-res-switch\0".as_ptr()) as *const u8);
__init[11] = ((b"qcom,video-mode-switch-in-commands\0".as_ptr()) as *const u8);
__init[12] = ((b"qcom,video-mode-switch-out-commands\0".as_ptr()) as *const u8);
__init[13] = ((b"qcom,cmd-mode-switch-in-commands\0".as_ptr()) as *const u8);
__init[14] = ((b"qcom,cmd-mode-switch-out-commands\0".as_ptr()) as *const u8);
__init[15] = ((b"qcom,mdss-dsi-panel-status-command\0".as_ptr()) as *const u8);
__init[16] = ((b"qcom,mdss-dsi-lp1-command\0".as_ptr()) as *const u8);
__init[17] = ((b"qcom,mdss-dsi-lp2-command\0".as_ptr()) as *const u8);
__init[18] = ((b"qcom,mdss-dsi-nolp-command\0".as_ptr()) as *const u8);
__init[19] = ((b"PPS not parsed from DTSI, generated dynamically\0".as_ptr()) as *const u8);
__init[20] = ((b"ROI not parsed from DTSI, generated dynamically\0".as_ptr()) as *const u8);
__init[21] = ((b"qcom,mdss-dsi-timing-switch-command\0".as_ptr()) as *const u8);
__init[22] = ((b"qcom,mdss-dsi-post-mode-switch-on-command\0".as_ptr()) as *const u8);
__init[23] = ((b"qcom,mdss-dsi-qsync-on-commands\0".as_ptr()) as *const u8);
__init[24] = ((b"qcom,mdss-dsi-qsync-off-commands\0".as_ptr()) as *const u8);
__init[25] = ((b"qcom,mdss-dsi-esync-post-on-commands\0".as_ptr()) as *const u8);
__init[26] = ((b"qcom,mdss-dsi-arp_mode3_hw_te_on-command\0".as_ptr()) as *const u8);
__init[27] = ((b"qcom,mdss-dsi-arp_mode1_hw_te_off-command\0".as_ptr()) as *const u8);
__init[28] = ((b"qcom,mdss-dsi-freq-step-pattern1-command\0".as_ptr()) as *const u8);
__init[29] = ((b"qcom,mdss-dsi-freq-step-pattern2-command\0".as_ptr()) as *const u8);
__init[30] = ((b"qcom,mdss-dsi-freq-step-pattern3-command\0".as_ptr()) as *const u8);
__init[31] = ((b"qcom,mdss-dsi-freq-step-pattern4-command\0".as_ptr()) as *const u8);
__init[32] = ((b"qcom,mdss-dsi-freq-step-pattern5-command\0".as_ptr()) as *const u8);
__init[33] = ((b"qcom,mdss-dsi-freq-step-pattern6-command\0".as_ptr()) as *const u8);
__init[34] = ((b"qcom,mdss-dsi-freq-step-pattern7-command\0".as_ptr()) as *const u8);
__init[35] = ((b"qcom,mdss-dsi-freq-step-pattern8-command\0".as_ptr()) as *const u8);
__init[36] = ((b"qcom,mdss-dsi-sticky_still_en-command\0".as_ptr()) as *const u8);
__init[37] = ((b"qcom,mdss-dsi-sticky_still_disable-command\0".as_ptr()) as *const u8);
__init[38] = ((b"qcom,mdss-dsi-sticky_on_fly-command\0".as_ptr()) as *const u8);
__init[39] = ((b"qcom,mdss-dsi-trigger_self_refresh-command\0".as_ptr()) as *const u8);
__init[40] = ((b"qcom,mdss-dsi-fps-switch-command\0".as_ptr()) as *const u8);
__init[41] = ((b"mi,mdss-dsi-dimmingon-command\0".as_ptr()) as *const u8);
__init[42] = ((b"mi,mdss-dsi-dimmingoff-command\0".as_ptr()) as *const u8);
__init[43] = ((b"mi,mdss-dsi-hbm-on-command\0".as_ptr()) as *const u8);
__init[44] = ((b"mi,mdss-dsi-hbm-off-command\0".as_ptr()) as *const u8);
__init[45] = ((b"mi,mdss-dsi-doze-hbm-command\0".as_ptr()) as *const u8);
__init[46] = ((b"mi,mdss-dsi-doze-lbm-command\0".as_ptr()) as *const u8);
__init[47] = ((b"mi,mdss-dsi-doze-hbm-nolp-command\0".as_ptr()) as *const u8);
__init[48] = ((b"mi,mdss-dsi-doze-lbm-nolp-command\0".as_ptr()) as *const u8);
__init[49] = ((b"mi,mdss-dsi-doze-suspend-hbm-command\0".as_ptr()) as *const u8);
__init[50] = ((b"mi,mdss-dsi-doze-suspend-lbm-command\0".as_ptr()) as *const u8);
__init[51] = ((b"mi,mdss-dsi-flat-mode-on-command\0".as_ptr()) as *const u8);
__init[52] = ((b"mi,mdss-dsi-flat-mode-off-command\0".as_ptr()) as *const u8);
__init[53] = ((b"mi,mdss-dsi-flat-mode-on-sec-command\0".as_ptr()) as *const u8);
__init[54] = ((b"mi,mdss-dsi-flat-mode-off-sec-command\0".as_ptr()) as *const u8);
__init[55] = ((b"mi,mdss-dsi-flat-mode-read-pre-command\0".as_ptr()) as *const u8);
__init[56] = ((b"mi,mdss-dsi-flat-mode-off-read-pre-command\0".as_ptr()) as *const u8);
__init[57] = ((b"mi,mdss-dsi-dc-on-command\0".as_ptr()) as *const u8);
__init[58] = ((b"mi,mdss-dsi-dc-off-command\0".as_ptr()) as *const u8);
__init[59] = ((b"mi,mdss-dsi-switch-page-command\0".as_ptr()) as *const u8);
__init[60] = ((b"mi,mdss-dsi-round-corner-on-command\0".as_ptr()) as *const u8);
__init[61] = ((b"mi,mdss-dsi-round-corner-off-command\0".as_ptr()) as *const u8);
__init[62] = ((b"mi,mdss-dsi-exit-90fps-timing-switch-command\0".as_ptr()) as *const u8);
__init[63] = ((b"mi,mdss-dsi-timing-switch-sec-command\0".as_ptr()) as *const u8);
__init[64] = ((b"mi,mdss-dsi-doze-to-off-command\0".as_ptr()) as *const u8);
__init[65] = ((b"mi,mdss-dsi-panel-status-offset-command\0".as_ptr()) as *const u8);
__init[66] = ((b"mi,mdss-dsi-panel-status-after-command\0".as_ptr()) as *const u8);
__init[67] = ((b"mi,mdss-dsi-panel-build-id-read-command\0".as_ptr()) as *const u8);
__init[68] = ((b"mi,mdss-dsi-panel-build-id-sub-write1-command\0".as_ptr()) as *const u8);
__init[69] = ((b"mi,mdss-dsi-panel-build-id-sub-write2-command\0".as_ptr()) as *const u8);
__init[70] = ((b"mi,mdss-dsi-panel-build-id-sub-read-command\0".as_ptr()) as *const u8);
__init[71] = ((b"mi,mdss-dsi-panel-cell-id-read-command\0".as_ptr()) as *const u8);
__init[72] = ((b"mi,mdss-dsi-panel-cell-id-read-pre-tx-command\0".as_ptr()) as *const u8);
__init[73] = ((b"mi,mdss-dsi-panel-cell-id-read-after-tx-command\0".as_ptr()) as *const u8);
__init[74] = ((b"mi,mdss-dsi-panel-wp-read-command\0".as_ptr()) as *const u8);
__init[75] = ((b"mi,mdss-dsi-panel-wp-read-pre-tx-command\0".as_ptr()) as *const u8);
__init[76] = ((b"mi,mdss-dsi-panel-flatmode-status-command\0".as_ptr()) as *const u8);
__init[77] = ((b"mi,mdss-dsi-panel-flatmode-status-offset-command\0".as_ptr()) as *const u8);
__init[78] = ((b"mi,mdss-dsi-panel-flatmode-status-offset-end-command\0".as_ptr()) as *const u8);
__init[79] = ((b"mi,mdss-dsi-timing-switch-from-auto-mode-command\0".as_ptr()) as *const u8);
__init[80] = ((b"mi,mdss-dsi-timing-switch-from-skip-mode-command\0".as_ptr()) as *const u8);
__init[81] = ((b"mi,mdss-dsi-timing-switch-from-normal-mode-command\0".as_ptr()) as *const u8);
__init[82] = ((b"mi,mdss-dsi-enable-mafr-mode-command\0".as_ptr()) as *const u8);
__init[83] = ((b"mi,mdss-dsi-disable-mafr-mode-command\0".as_ptr()) as *const u8);
__init[84] = ((b"mi,mdss-dsi-auto-current-limit-command\0".as_ptr()) as *const u8);
__init[85] = ((b"mi,mdss-dsi-csc-by-temper-comp-off-mode-command\0".as_ptr()) as *const u8);
__init[86] = ((b"mi,mdss-dsi-csc-by-temper-comp-28-32-mode-command\0".as_ptr()) as *const u8);
__init[87] = ((b"mi,mdss-dsi-csc-by-temper-comp-32-36-mode-command\0".as_ptr()) as *const u8);
__init[88] = ((b"mi,mdss-dsi-csc-by-temper-comp-36-40-mode-command\0".as_ptr()) as *const u8);
__init[89] = ((b"mi,mdss-dsi-csc-by-temper-comp-40-mode-command\0".as_ptr()) as *const u8);
__init[90] = ((b"mi,mdss-dsi-csc-by-temper-comp-45-mode-command\0".as_ptr()) as *const u8);
__init[91] = ((b"mi,mdss-dsi-osc-trim-on-command\0".as_ptr()) as *const u8);
__init[92] = ((b"mi,mdss-dsi-osc-trim-off-command\0".as_ptr()) as *const u8);
__init[93] = ((b"mi,mdss-dsi-osc-trim-120-command\0".as_ptr()) as *const u8);
__init[94] = ((b"mi,mdss-dsi-osc-trim-155-command\0".as_ptr()) as *const u8);
__init[95] = ((b"mi,mdss-dsi-osc-trim-120-P1-command\0".as_ptr()) as *const u8);
__init[96] = ((b"mi,mdss-dsi-osc-trim-155-P1-command\0".as_ptr()) as *const u8);
__init[97] = ((b"mi,mdss-dsi-vint-off-command\0".as_ptr()) as *const u8);
__init[98] = ((b"mi,mdss-dsi-gamma-reg-command\0".as_ptr()) as *const u8);
__init[99] = ((b"mi,mdss-dsi-dbi-bwg-off-mode-command\0".as_ptr()) as *const u8);
__init[100] = ((b"mi,mdss-dsi-dbi-bwg-30-mode-command\0".as_ptr()) as *const u8);
__init[101] = ((b"mi,mdss-dsi-dbi-bwg-35-mode-command\0".as_ptr()) as *const u8);
__init[102] = ((b"mi,mdss-dsi-dbi-bwg-45-mode-command\0".as_ptr()) as *const u8);
__init[103] = ((b"mi,mdss-dsi-dbi-bwg-templw30-bl-mode-command\0".as_ptr()) as *const u8);
__init[104] = ((b"mi,mdss-dsi-dbi-bwg-temp30-bl0F-mode-command\0".as_ptr()) as *const u8);
__init[105] = ((b"mi,mdss-dsi-dbi-bwg-temp30-bl38-mode-command\0".as_ptr()) as *const u8);
__init[106] = ((b"mi,mdss-dsi-dbi-bwg-temp30-bl7C-mode-command\0".as_ptr()) as *const u8);
__init[107] = ((b"mi,mdss-dsi-dbi-bwg-temp30-bl105-mode-command\0".as_ptr()) as *const u8);
__init[108] = ((b"mi,mdss-dsi-dbi-bwg-temp30-bl217-mode-command\0".as_ptr()) as *const u8);
__init[109] = ((b"mi,mdss-dsi-dbi-bwg-temp30-bleq328-mode-command\0".as_ptr()) as *const u8);
__init[110] = ((b"mi,mdss-dsi-dbi-bwg-temp30-bl328-mode-command\0".as_ptr()) as *const u8);
__init[111] = ((b"mi,mdss-dsi-dbi-bwg-temp35-bl0F-mode-command\0".as_ptr()) as *const u8);
__init[112] = ((b"mi,mdss-dsi-dbi-bwg-temp35-bl38-mode-command\0".as_ptr()) as *const u8);
__init[113] = ((b"mi,mdss-dsi-dbi-bwg-temp35-bl7C-mode-command\0".as_ptr()) as *const u8);
__init[114] = ((b"mi,mdss-dsi-dbi-bwg-temp35-bl105-mode-command\0".as_ptr()) as *const u8);
__init[115] = ((b"mi,mdss-dsi-dbi-bwg-temp35-bl217-mode-command\0".as_ptr()) as *const u8);
__init[116] = ((b"mi,mdss-dsi-dbi-bwg-temp35-bleq328-mode-command\0".as_ptr()) as *const u8);
__init[117] = ((b"mi,mdss-dsi-dbi-bwg-temp35-bl328-mode-command\0".as_ptr()) as *const u8);
__init[118] = ((b"mi,mdss-dsi-dbi-bwg-temp45-bl0F-mode-command\0".as_ptr()) as *const u8);
__init[119] = ((b"mi,mdss-dsi-dbi-bwg-temp45-bl38-mode-command\0".as_ptr()) as *const u8);
__init[120] = ((b"mi,mdss-dsi-dbi-bwg-temp45-bl7C-mode-command\0".as_ptr()) as *const u8);
__init[121] = ((b"mi,mdss-dsi-dbi-bwg-temp45-bl105-mode-command\0".as_ptr()) as *const u8);
__init[122] = ((b"mi,mdss-dsi-dbi-bwg-temp45-bl217-mode-command\0".as_ptr()) as *const u8);
__init[123] = ((b"mi,mdss-dsi-dbi-bwg-temp45-bleq328-mode-command\0".as_ptr()) as *const u8);
__init[124] = ((b"mi,mdss-dsi-dbi-bwg-temp45-bl328-mode-command\0".as_ptr()) as *const u8);
__init[125] = ((b"mi,mdss-dsi-fps-120-gamma-command\0".as_ptr()) as *const u8);
__init[126] = ((b"mi,mdss-dsi-fps-90-gamma-command\0".as_ptr()) as *const u8);
__init[127] = ((b"mi,mdss-dsi-fps-60-gamma-command\0".as_ptr()) as *const u8);
__init[128] = ((b"mi,mdss-dsi-aod-enter-command\0".as_ptr()) as *const u8);
__init[129] = ((b"mi,mdss-dsi-aod-exit-command\0".as_ptr()) as *const u8);
__init[130] = ((b"mi,mdss-dsi-local-hbm-normal-white-1000nit-command\0".as_ptr()) as *const u8);
__init[131] = ((b"mi,mdss-dsi-local-hbm-hlpm-white-1000nit-command\0".as_ptr()) as *const u8);
__init[132] = ((b"mi,mdss-dsi-local-hbm-normal-white-110nit-command\0".as_ptr()) as *const u8);
__init[133] = ((b"mi,mdss-dsi-local-hbm-hlpm-white-110nit-command\0".as_ptr()) as *const u8);
__init[134] = ((b"mi,mdss-dsi-local-hbm-normal-green-500nit-command\0".as_ptr()) as *const u8);
__init[135] = ((b"mi,mdss-dsi-local-hbm-off-to-normal-command\0".as_ptr()) as *const u8);
__init[136] = ((b"mi,mdss-dsi-local-hbm-off-to-hbm-command\0".as_ptr()) as *const u8);
__init[137] = ((b"mi,mdss-dsi-pwm-demura-switch-command\0".as_ptr()) as *const u8);
__init[138] = ((b"mi,mdss-dsi-dc-demura-switch-command\0".as_ptr()) as *const u8);
__init[139] = ((b"mi,mdss-dsi-gamma-by-temper-comp-off-mode-command\0".as_ptr()) as *const u8);
__init[140] = ((b"mi,mdss-dsi-gamma-by-temper-comp-28-32-mode-command\0".as_ptr()) as *const u8);
__init[141] = ((b"mi,mdss-dsi-gamma-by-temper-comp-33-38-mode-command\0".as_ptr()) as *const u8);
__init[142] = ((b"mi,mdss-dsi-gamma-by-temper-comp-39-42-mode-command\0".as_ptr()) as *const u8);
__init[143] = ((b"mi,mdss-dsi-gamma-by-temper-comp-above-42-mode-command\0".as_ptr()) as *const u8);
__init[144] = ((b"mi,mdss-dsi-csc-by-temper-comp-26-28-mode-command\0".as_ptr()) as *const u8);
__init[145] = ((b"mi,mdss-dsi-csc-by-temper-comp-28-30-mode-command\0".as_ptr()) as *const u8);
__init[146] = ((b"mi,mdss-dsi-csc-by-temper-comp-30-32-mode-command\0".as_ptr()) as *const u8);
__init[147] = ((b"mi,mdss-dsi-csc-by-temper-comp-32-34-mode-command\0".as_ptr()) as *const u8);
__init[148] = ((b"mi,mdss-dsi-csc-by-temper-comp-34-36-mode-command\0".as_ptr()) as *const u8);
__init[149] = ((b"mi,mdss-dsi-csc-by-temper-comp-36-38-mode-command\0".as_ptr()) as *const u8);
__init[150] = ((b"mi,mdss-dsi-csc-by-temper-comp-38-40-mode-command\0".as_ptr()) as *const u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut cmd_set_state_map: [*const u8; 151] = unsafe { { let mut __init: [*const u8; 151] = core::mem::zeroed();
__init[0] = ((b"qcom,mdss-dsi-pre-on-command-state\0".as_ptr()) as *const u8);
__init[1] = ((b"qcom,mdss-dsi-on-command-state\0".as_ptr()) as *const u8);
__init[2] = ((b"qcom,vid-on-commands-state\0".as_ptr()) as *const u8);
__init[3] = ((b"qcom,cmd-on-commands-state\0".as_ptr()) as *const u8);
__init[4] = ((b"qcom,mdss-dsi-post-on-command-state\0".as_ptr()) as *const u8);
__init[5] = ((b"qcom,mdss-dsi-pre-off-command-state\0".as_ptr()) as *const u8);
__init[6] = ((b"qcom,mdss-dsi-off-command-state\0".as_ptr()) as *const u8);
__init[7] = ((b"qcom,mdss-dsi-post-off-command-state\0".as_ptr()) as *const u8);
__init[8] = ((b"qcom,mdss-dsi-pre-res-switch-state\0".as_ptr()) as *const u8);
__init[9] = ((b"qcom,mdss-dsi-res-switch-state\0".as_ptr()) as *const u8);
__init[10] = ((b"qcom,mdss-dsi-post-res-switch-state\0".as_ptr()) as *const u8);
__init[11] = ((b"qcom,video-mode-switch-in-commands-state\0".as_ptr()) as *const u8);
__init[12] = ((b"qcom,video-mode-switch-out-commands-state\0".as_ptr()) as *const u8);
__init[13] = ((b"qcom,cmd-mode-switch-in-commands-state\0".as_ptr()) as *const u8);
__init[14] = ((b"qcom,cmd-mode-switch-out-commands-state\0".as_ptr()) as *const u8);
__init[15] = ((b"qcom,mdss-dsi-panel-status-command-state\0".as_ptr()) as *const u8);
__init[16] = ((b"qcom,mdss-dsi-lp1-command-state\0".as_ptr()) as *const u8);
__init[17] = ((b"qcom,mdss-dsi-lp2-command-state\0".as_ptr()) as *const u8);
__init[18] = ((b"qcom,mdss-dsi-nolp-command-state\0".as_ptr()) as *const u8);
__init[19] = ((b"PPS not parsed from DTSI, generated dynamically\0".as_ptr()) as *const u8);
__init[20] = ((b"ROI not parsed from DTSI, generated dynamically\0".as_ptr()) as *const u8);
__init[21] = ((b"qcom,mdss-dsi-timing-switch-command-state\0".as_ptr()) as *const u8);
__init[22] = ((b"qcom,mdss-dsi-post-mode-switch-on-command-state\0".as_ptr()) as *const u8);
__init[23] = ((b"qcom,mdss-dsi-qsync-on-commands-state\0".as_ptr()) as *const u8);
__init[24] = ((b"qcom,mdss-dsi-qsync-off-commands-state\0".as_ptr()) as *const u8);
__init[25] = ((b"qcom,mdss-dsi-esync-post-on-commands-state\0".as_ptr()) as *const u8);
__init[26] = ((b"qcom,mdss-dsi-arp_mode3_hw_te_on-command-state\0".as_ptr()) as *const u8);
__init[27] = ((b"qcom,mdss-dsi-arp_mode1_hw_te_off-command-state\0".as_ptr()) as *const u8);
__init[28] = ((b"qcom,mdss-dsi-freq-step-pattern1-command-state\0".as_ptr()) as *const u8);
__init[29] = ((b"qcom,mdss-dsi-freq-step-pattern2-command-state\0".as_ptr()) as *const u8);
__init[30] = ((b"qcom,mdss-dsi-freq-step-pattern3-command-state\0".as_ptr()) as *const u8);
__init[31] = ((b"qcom,mdss-dsi-freq-step-pattern4-command-state\0".as_ptr()) as *const u8);
__init[32] = ((b"qcom,mdss-dsi-freq-step-pattern5-command-state\0".as_ptr()) as *const u8);
__init[33] = ((b"qcom,mdss-dsi-freq-step-pattern6-command-state\0".as_ptr()) as *const u8);
__init[34] = ((b"qcom,mdss-dsi-freq-step-pattern7-command-state\0".as_ptr()) as *const u8);
__init[35] = ((b"qcom,mdss-dsi-freq-step-pattern8-command-state\0".as_ptr()) as *const u8);
__init[36] = ((b"qcom,mdss-dsi-sticky_still_en-command-state\0".as_ptr()) as *const u8);
__init[37] = ((b"qcom,mdss-dsi-sticky_still_disable-command-state\0".as_ptr()) as *const u8);
__init[38] = ((b"qcom,mdss-dsi-sticky_on_fly-command-state\0".as_ptr()) as *const u8);
__init[39] = ((b"qcom,mdss-dsi-trigger_self_refresh-command-state\0".as_ptr()) as *const u8);
__init[40] = ((b"qcom,mdss-dsi-fps-switch-command-state\0".as_ptr()) as *const u8);
__init[41] = ((b"mi,mdss-dsi-dimmingon-command-state\0".as_ptr()) as *const u8);
__init[42] = ((b"mi,mdss-dsi-dimmingoff-command-state\0".as_ptr()) as *const u8);
__init[43] = ((b"mi,mdss-dsi-hbm-on-command-state\0".as_ptr()) as *const u8);
__init[44] = ((b"mi,mdss-dsi-hbm-off-command-state\0".as_ptr()) as *const u8);
__init[45] = ((b"mi,mdss-dsi-doze-hbm-command-state\0".as_ptr()) as *const u8);
__init[46] = ((b"mi,mdss-dsi-doze-lbm-command-state\0".as_ptr()) as *const u8);
__init[47] = ((b"mi,mdss-dsi-doze-hbm-nolp-command-state\0".as_ptr()) as *const u8);
__init[48] = ((b"mi,mdss-dsi-doze-lbm-nolp-command-state\0".as_ptr()) as *const u8);
__init[49] = ((b"mi,mdss-dsi-doze-suspend-hbm-command-state\0".as_ptr()) as *const u8);
__init[50] = ((b"mi,mdss-dsi-doze-suspend-lbm-command-state\0".as_ptr()) as *const u8);
__init[51] = ((b"mi,mdss-dsi-flat-mode-on-command-state\0".as_ptr()) as *const u8);
__init[52] = ((b"mi,mdss-dsi-flat-mode-off-command-state\0".as_ptr()) as *const u8);
__init[53] = ((b"mi,mdss-dsi-flat-mode-on-sec-command-state\0".as_ptr()) as *const u8);
__init[54] = ((b"mi,mdss-dsi-flat-mode-off-sec-command-state\0".as_ptr()) as *const u8);
__init[55] = ((b"mi,mdss-dsi-flat-mode-read-pre-command-state\0".as_ptr()) as *const u8);
__init[56] = ((b"mi,mdss-dsi-flat-mode-off-read-pre-command-state\0".as_ptr()) as *const u8);
__init[57] = ((b"mi,mdss-dsi-dc-on-command-state\0".as_ptr()) as *const u8);
__init[58] = ((b"mi,mdss-dsi-dc-off-command-state\0".as_ptr()) as *const u8);
__init[59] = ((b"mi,mdss-dsi-switch-page-command-state\0".as_ptr()) as *const u8);
__init[60] = ((b"mi,mdss-dsi-round-corner-on-command-state\0".as_ptr()) as *const u8);
__init[61] = ((b"mi,mdss-dsi-round-corner-off-command-state\0".as_ptr()) as *const u8);
__init[62] = ((b"mi,mdss-dsi-exit-90fps-timing-switch-command-state\0".as_ptr()) as *const u8);
__init[63] = ((b"mi,mdss-dsi-timing-switch-sec-command-state\0".as_ptr()) as *const u8);
__init[64] = ((b"mi,mdss-dsi-doze-to-off-command-state\0".as_ptr()) as *const u8);
__init[65] = ((b"mi,mdss-dsi-panel-status-offset-command-state\0".as_ptr()) as *const u8);
__init[66] = ((b"mi,mdss-dsi-panel-status-after-command-state\0".as_ptr()) as *const u8);
__init[67] = ((b"mi,mdss-dsi-panel-build-id-read-command-state\0".as_ptr()) as *const u8);
__init[68] = ((b"mi,mdss-dsi-panel-build-id-sub-write1-command-state\0".as_ptr()) as *const u8);
__init[69] = ((b"mi,mdss-dsi-panel-build-id-sub-write2-command-state\0".as_ptr()) as *const u8);
__init[70] = ((b"mi,mdss-dsi-panel-build-id-sub-read-command-state\0".as_ptr()) as *const u8);
__init[71] = ((b"mi,mdss-dsi-panel-cell-id-read-command-state\0".as_ptr()) as *const u8);
__init[72] = ((b"mi,mdss-dsi-panel-cell-id-read-pre-tx-command-state\0".as_ptr()) as *const u8);
__init[73] = ((b"mi,mdss-dsi-panel-cell-id-read-after-tx-command-state\0".as_ptr()) as *const u8);
__init[74] = ((b"mi,mdss-dsi-panel-wp-read-command-state\0".as_ptr()) as *const u8);
__init[75] = ((b"mi,mdss-dsi-panel-wp-read-pre-tx-command-state\0".as_ptr()) as *const u8);
__init[76] = ((b"mi,mdss-dsi-panel-flatmode-status-command-state\0".as_ptr()) as *const u8);
__init[77] = ((b"mi,mdss-dsi-panel-flatmode-status-offset-command-state\0".as_ptr()) as *const u8);
__init[78] = ((b"mi,mdss-dsi-panel-flatmode-status-offset-end-command-state\0".as_ptr()) as *const u8);
__init[79] = ((b"mi,mdss-dsi-timing-switch-from-auto-mode-command-state\0".as_ptr()) as *const u8);
__init[80] = ((b"mi,mdss-dsi-timing-switch-from-skip-mode-command-state\0".as_ptr()) as *const u8);
__init[81] = ((b"mi,mdss-dsi-timing-switch-from-normal-mode-command-state\0".as_ptr()) as *const u8);
__init[82] = ((b"mi,mdss-dsi-enable-mafr-mode-command-state\0".as_ptr()) as *const u8);
__init[83] = ((b"mi,mdss-dsi-disable-mafr-mode-command-state\0".as_ptr()) as *const u8);
__init[84] = ((b"mi,mdss-dsi-auto-current-limit-command-state\0".as_ptr()) as *const u8);
__init[85] = ((b"mi,mdss-dsi-csc-by-temper-comp-off-mode-command-state\0".as_ptr()) as *const u8);
__init[86] = ((b"mi,mdss-dsi-csc-by-temper-comp-28-32-mode-command-state\0".as_ptr()) as *const u8);
__init[87] = ((b"mi,mdss-dsi-csc-by-temper-comp-32-36-mode-command-state\0".as_ptr()) as *const u8);
__init[88] = ((b"mi,mdss-dsi-csc-by-temper-comp-36-40-mode-command-state\0".as_ptr()) as *const u8);
__init[89] = ((b"mi,mdss-dsi-csc-by-temper-comp-40-mode-command-state\0".as_ptr()) as *const u8);
__init[90] = ((b"mi,mdss-dsi-csc-by-temper-comp-45-mode-command-state\0".as_ptr()) as *const u8);
__init[91] = ((b"mi,mdss-dsi-osc-trim-on-command-state\0".as_ptr()) as *const u8);
__init[92] = ((b"mi,mdss-dsi-osc-trim-off-command-state\0".as_ptr()) as *const u8);
__init[93] = ((b"mi,mdss-dsi-osc-trim-120-command-state\0".as_ptr()) as *const u8);
__init[94] = ((b"mi,mdss-dsi-osc-trim-155-command-state\0".as_ptr()) as *const u8);
__init[95] = ((b"mi,mdss-dsi-osc-trim-120-P1-command-state\0".as_ptr()) as *const u8);
__init[96] = ((b"mi,mdss-dsi-osc-trim-155-P1-command-state\0".as_ptr()) as *const u8);
__init[97] = ((b"mi,mdss-dsi-vint-off-command-state\0".as_ptr()) as *const u8);
__init[98] = ((b"mi,mdss-dsi-gamma-reg-command-state\0".as_ptr()) as *const u8);
__init[99] = ((b"mi,mdss-dsi-dbi-bwg-off-mode-command-state\0".as_ptr()) as *const u8);
__init[100] = ((b"mi,mdss-dsi-dbi-bwg-30-mode-command-state\0".as_ptr()) as *const u8);
__init[101] = ((b"mi,mdss-dsi-dbi-bwg-35-mode-command-state\0".as_ptr()) as *const u8);
__init[102] = ((b"mi,mdss-dsi-dbi-bwg-45-mode-command-state\0".as_ptr()) as *const u8);
__init[103] = ((b"mi,mdss-dsi-dbi-bwg-templw30-bl-mode-command-state\0".as_ptr()) as *const u8);
__init[104] = ((b"mi,mdss-dsi-dbi-bwg-temp30-bl0F-mode-command-state\0".as_ptr()) as *const u8);
__init[105] = ((b"mi,mdss-dsi-dbi-bwg-temp30-bl38-mode-command-state\0".as_ptr()) as *const u8);
__init[106] = ((b"mi,mdss-dsi-dbi-bwg-temp30-bl7C-mode-command-state\0".as_ptr()) as *const u8);
__init[107] = ((b"mi,mdss-dsi-dbi-bwg-temp30-bl105-mode-command-state\0".as_ptr()) as *const u8);
__init[108] = ((b"mi,mdss-dsi-dbi-bwg-temp30-bl217-mode-command-state\0".as_ptr()) as *const u8);
__init[109] = ((b"mi,mdss-dsi-dbi-bwg-temp30-bleq328-mode-command-state\0".as_ptr()) as *const u8);
__init[110] = ((b"mi,mdss-dsi-dbi-bwg-temp30-bl328-mode-command-state\0".as_ptr()) as *const u8);
__init[111] = ((b"mi,mdss-dsi-dbi-bwg-temp35-bl0F-mode-command-state\0".as_ptr()) as *const u8);
__init[112] = ((b"mi,mdss-dsi-dbi-bwg-temp35-bl38-mode-command-state\0".as_ptr()) as *const u8);
__init[113] = ((b"mi,mdss-dsi-dbi-bwg-temp35-bl7C-mode-command-state\0".as_ptr()) as *const u8);
__init[114] = ((b"mi,mdss-dsi-dbi-bwg-temp35-bl105-mode-command-state\0".as_ptr()) as *const u8);
__init[115] = ((b"mi,mdss-dsi-dbi-bwg-temp35-bl217-mode-command-state\0".as_ptr()) as *const u8);
__init[116] = ((b"mi,mdss-dsi-dbi-bwg-temp35-bleq328-mode-command-state\0".as_ptr()) as *const u8);
__init[117] = ((b"mi,mdss-dsi-dbi-bwg-temp35-bl328-mode-command-state\0".as_ptr()) as *const u8);
__init[118] = ((b"mi,mdss-dsi-dbi-bwg-temp45-bl0F-mode-command-state\0".as_ptr()) as *const u8);
__init[119] = ((b"mi,mdss-dsi-dbi-bwg-temp45-bl38-mode-command-state\0".as_ptr()) as *const u8);
__init[120] = ((b"mi,mdss-dsi-dbi-bwg-temp45-bl7C-mode-command-state\0".as_ptr()) as *const u8);
__init[121] = ((b"mi,mdss-dsi-dbi-bwg-temp45-bl105-mode-command-state\0".as_ptr()) as *const u8);
__init[122] = ((b"mi,mdss-dsi-dbi-bwg-temp45-bl217-mode-command-state\0".as_ptr()) as *const u8);
__init[123] = ((b"mi,mdss-dsi-dbi-bwg-temp45-bleq328-mode-command-state\0".as_ptr()) as *const u8);
__init[124] = ((b"mi,mdss-dsi-dbi-bwg-temp45-bl328-mode-command-state\0".as_ptr()) as *const u8);
__init[125] = ((b"mi,mdss-dsi-fps-120-gamma-command-state\0".as_ptr()) as *const u8);
__init[126] = ((b"mi,mdss-dsi-fps-90-gamma-command-state\0".as_ptr()) as *const u8);
__init[127] = ((b"mi,mdss-dsi-fps-60-gamma-command-state\0".as_ptr()) as *const u8);
__init[128] = ((b"mi,mdss-dsi-aod-enter-command-state\0".as_ptr()) as *const u8);
__init[129] = ((b"mi,mdss-dsi-aod-exit-command-state\0".as_ptr()) as *const u8);
__init[130] = ((b"mi,mdss-dsi-local-hbm-normal-white-1000nit-command-state\0".as_ptr()) as *const u8);
__init[131] = ((b"mi,mdss-dsi-local-hbm-hlpm-white-1000nit-command-state\0".as_ptr()) as *const u8);
__init[132] = ((b"mi,mdss-dsi-local-hbm-normal-white-110nit-command-state\0".as_ptr()) as *const u8);
__init[133] = ((b"mi,mdss-dsi-local-hbm-hlpm-white-110nit-command-state\0".as_ptr()) as *const u8);
__init[134] = ((b"mi,mdss-dsi-local-hbm-normal-green-500nit-command-state\0".as_ptr()) as *const u8);
__init[135] = ((b"mi,mdss-dsi-local-hbm-off-to-normal-command-state\0".as_ptr()) as *const u8);
__init[136] = ((b"mi,mdss-dsi-local-hbm-off-to-hbm-command-state\0".as_ptr()) as *const u8);
__init[137] = ((b"mi,mdss-dsi-pwm-demura-switch-command-state\0".as_ptr()) as *const u8);
__init[138] = ((b"mi,mdss-dsi-dc-demura-switch-command-state\0".as_ptr()) as *const u8);
__init[139] = ((b"mi,mdss-dsi-gamma-by-temper-comp-off-mode-command-state\0".as_ptr()) as *const u8);
__init[140] = ((b"mi,mdss-dsi-gamma-by-temper-comp-28-32-mode-command-state\0".as_ptr()) as *const u8);
__init[141] = ((b"mi,mdss-dsi-gamma-by-temper-comp-33-38-mode-command-state\0".as_ptr()) as *const u8);
__init[142] = ((b"mi,mdss-dsi-gamma-by-temper-comp-39-42-mode-command-state\0".as_ptr()) as *const u8);
__init[143] = ((b"mi,mdss-dsi-gamma-by-temper-comp-above-42-mode-command-state\0".as_ptr()) as *const u8);
__init[144] = ((b"mi,mdss-dsi-csc-by-temper-comp-26-28-mode-command-state\0".as_ptr()) as *const u8);
__init[145] = ((b"mi,mdss-dsi-csc-by-temper-comp-28-30-mode-command-state\0".as_ptr()) as *const u8);
__init[146] = ((b"mi,mdss-dsi-csc-by-temper-comp-30-32-mode-command-state\0".as_ptr()) as *const u8);
__init[147] = ((b"mi,mdss-dsi-csc-by-temper-comp-32-34-mode-command-state\0".as_ptr()) as *const u8);
__init[148] = ((b"mi,mdss-dsi-csc-by-temper-comp-34-36-mode-command-state\0".as_ptr()) as *const u8);
__init[149] = ((b"mi,mdss-dsi-csc-by-temper-comp-36-38-mode-command-state\0".as_ptr()) as *const u8);
__init[150] = ((b"mi,mdss-dsi-csc-by-temper-comp-38-40-mode-command-state\0".as_ptr()) as *const u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut cmd_set_update_map: [*const u8; 24] = unsafe { { let mut __init: [*const u8; 24] = core::mem::zeroed();
__init[0] = ((b"qcom,mdss-dsi-on-command-update\0".as_ptr()) as *const u8);
__init[1] = ((b"qcom,mdss-dsi-nolp-command-update\0".as_ptr()) as *const u8);
__init[2] = ((b"qcom,mdss-dsi-timing-switch-command-update\0".as_ptr()) as *const u8);
__init[3] = ((b"qcom,mdss-dsi-qsync-on-commands-update\0".as_ptr()) as *const u8);
__init[4] = ((b"qcom,mdss-dsi-qsync-off-commands-update\0".as_ptr()) as *const u8);
__init[5] = ((b"mi,mdss-dsi-hbm-on-command-update\0".as_ptr()) as *const u8);
__init[6] = ((b"mi,mdss-dsi-hbm-off-command-update\0".as_ptr()) as *const u8);
__init[7] = ((b"mi,mdss-dsi-doze-hbm-command-update\0".as_ptr()) as *const u8);
__init[8] = ((b"mi,mdss-dsi-doze-lbm-command-update\0".as_ptr()) as *const u8);
__init[9] = ((b"mi,mdss-dsi-flat-mode-on-command-update\0".as_ptr()) as *const u8);
__init[10] = ((b"mi,mdss-dsi-flat-mode-off-command-update\0".as_ptr()) as *const u8);
__init[11] = ((b"mi,mdss-dsi-dc-on-command-update\0".as_ptr()) as *const u8);
__init[12] = ((b"mi,mdss-dsi-dc-off-command-update\0".as_ptr()) as *const u8);
__init[13] = ((b"mi,mdss-dsi-timing-switch-from-auto-mode-command-update\0".as_ptr()) as *const u8);
__init[14] = ((b"mi,mdss-dsi-timing-switch-from-skip-mode-command-update\0".as_ptr()) as *const u8);
__init[15] = ((b"mi,mdss-dsi-timing-switch-from-normal-mode-command-update\0".as_ptr()) as *const u8);
__init[16] = ((b"mi,mdss-dsi-enable-mafr-mode-command-update\0".as_ptr()) as *const u8);
__init[17] = ((b"mi,mdss-dsi-auto-current-limit-command-update\0".as_ptr()) as *const u8);
__init[18] = ((b"mi,mdss-dsi-gamma-reg-command-update\0".as_ptr()) as *const u8);
__init[19] = ((b"mi,mdss-dsi-local-hbm-normal-white-1000nit-command-update\0".as_ptr()) as *const u8);
__init[20] = ((b"mi,mdss-dsi-local-hbm-hlpm-white-1000nit-command-update\0".as_ptr()) as *const u8);
__init[21] = ((b"mi,mdss-dsi-local-hbm-normal-white-110nit-command-update\0".as_ptr()) as *const u8);
__init[22] = ((b"mi,mdss-dsi-local-hbm-hlpm-white-110nit-command-update\0".as_ptr()) as *const u8);
__init[23] = ((b"mi,mdss-dsi-local-hbm-normal-green-500nit-command-update\0".as_ptr()) as *const u8);
__init } };
    pub static mut msm_spr_pack_type_str: [*const u8; 5] = unsafe { { let mut __init: [*const u8; 5] = core::mem::zeroed();
__init[0] = ((b"\0".as_ptr()) as *const u8);
__init[1] = ((b"pentile\0".as_ptr()) as *const u8);
__init[2] = ((b"rgbw\0".as_ptr()) as *const u8);
__init[3] = ((b"yygm\0".as_ptr()) as *const u8);
__init[4] = ((b"yygw\0".as_ptr()) as *const u8);
__init } };
    pub static mut msm_spr_pack_type_mode_str: [*const u8; 9] = unsafe { { let mut __init: [*const u8; 9] = core::mem::zeroed();
__init[0] = ((b"None\0".as_ptr()) as *const u8);
__init[1] = ((b"RG-BG Type A\0".as_ptr()) as *const u8);
__init[2] = ((b"BG-RG Type A\0".as_ptr()) as *const u8);
__init[3] = ((b"GR-GB Type A\0".as_ptr()) as *const u8);
__init[4] = ((b"GB-GR Type A\0".as_ptr()) as *const u8);
__init[5] = ((b"RG-BG Type B\0".as_ptr()) as *const u8);
__init[6] = ((b"BG-RG Type B\0".as_ptr()) as *const u8);
__init[7] = ((b"GR-GB Type B\0".as_ptr()) as *const u8);
__init[8] = ((b"GB-GR Type B\0".as_ptr()) as *const u8);
__init } };
    pub static dsi_panel_dummy_funcs: drm_panel_funcs = unsafe { unsafe { core::mem::zeroed() } };
}
pub use __globals::cmd_set_prop_map;
pub use __globals::cmd_set_state_map;
pub use __globals::cmd_set_update_map;
use __globals::msm_spr_pack_type_str;
use __globals::msm_spr_pack_type_mode_str;
use __globals::dsi_panel_dummy_funcs;

// source line 63
unsafe extern "C" fn dsi_dce_prepare_pps_header(mut buf: *mut u8, mut pps_delay_ms: u32) {
    let mut bp: *mut u8 = buf;
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (((10 as i32)) as u8);
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (((1 as i32)) as u8);
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (0 as u8);
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (0 as u8);
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = ((pps_delay_ms) as u8);
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (0 as u8);
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (((128 as i32)) as u8);
}

// source line 78
unsafe extern "C" fn dsi_dsc_create_pps_buf_cmd(mut dsc: *mut msm_display_dsc_info, mut buf: *mut u8, mut pps_id: i32, mut size: u32) -> i32 {
    dsi_dce_prepare_pps_header(buf, (*(dsc)).pps_delay_ms);
    { let __old = buf; let __nv = __old.wrapping_offset(((7 as i32)) as isize); buf = __nv; __nv };
    return sde_dsc_create_pps_buf_cmd(dsc, buf, pps_id, size);
}

// source line 87
unsafe extern "C" fn dsi_vdc_create_pps_buf_cmd(mut vdc: *mut msm_display_vdc_info, mut buf: *mut u8, mut pps_id: i32, mut size: u32) -> i32 {
    dsi_dce_prepare_pps_header(buf, (*(vdc)).pps_delay_ms);
    { let __old = buf; let __nv = __old.wrapping_offset(((7 as i32)) as isize); buf = __nv; __nv };
    return sde_vdc_create_pps_buf_cmd(vdc, buf, pps_id, size);
}

// source line 96
unsafe extern "C" fn dsi_panel_vreg_get(mut panel: *mut dsi_panel) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut vreg: *mut regulator = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
    '__lbl_error_put: {
        rc = (0 as i32);
        vreg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (((*(panel)).power_info).count))) { break '__kf_loop_1; }
                vreg = devm_regulator_get((*(panel)).parent, (((((&raw mut ((*(((*(panel)).power_info).vregs).wrapping_offset((i) as isize))).vreg_name)) as *mut u8)) as *const u8));
                rc = PTR_ERR_OR_ZERO(((vreg) as *const core::ffi::c_void));
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to get %s regulator\n\0".as_ptr()) as *const u8), (((&raw mut ((*(((*(panel)).power_info).vregs).wrapping_offset((i) as isize))).vreg_name)) as *mut u8));
                    break '__lbl_error_put;
                }
                ((*(((*(panel)).power_info).vregs).wrapping_offset((i) as isize))).vreg = vreg;
            }
        }
        return rc;
    } // label: error_put
    {
        i = ((i).wrapping_sub((1 as i32)));
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
            if !(((i) >= ((0 as i32)))) { break '__kf_loop_2; }
            devm_regulator_put(((*(((*(panel)).power_info).vregs).wrapping_offset((i) as isize))).vreg);
            ((*(((*(panel)).power_info).vregs).wrapping_offset((i) as isize))).vreg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
        }
    }
    return rc;
    0 as i32
}

// source line 123
unsafe extern "C" fn dsi_panel_vreg_put(mut panel: *mut dsi_panel) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    {
        i = ((((((*(panel)).power_info).count).wrapping_sub((((1 as i32)) as u32)))) as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
            if !(((i) >= ((0 as i32)))) { break '__kf_loop_1; }
            devm_regulator_put(((*(((*(panel)).power_info).vregs).wrapping_offset((i) as isize))).vreg);
        }
    }
    return rc;
}

// source line 134
unsafe extern "C" fn dsi_panel_gpio_request(mut panel: *mut dsi_panel) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut r_config: *mut dsi_panel_reset_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_panel_reset_config);
    '__lbl_error: {
        '__lbl_error_release_reset: {
            '__lbl_error_release_disp_en: {
                '__lbl_error_release_mode_sel: {
                    rc = (0 as i32);
                    r_config = (((&raw mut (*(panel)).reset_config)) as *mut dsi_panel_reset_config);
                    if gpio_is_valid((*(r_config)).reset_gpio) {
                        rc = gpio_request((((*(r_config)).reset_gpio) as u32), ((b"reset_gpio\0".as_ptr()) as *const u8));
                        if (rc) != 0 {
                            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: request for reset_gpio failed, rc=%d\n\0".as_ptr()) as *const u8), rc);
                            break '__lbl_error;
                        }
                    }
                    if gpio_is_valid((*(r_config)).disp_en_gpio) {
                        rc = gpio_request((((*(r_config)).disp_en_gpio) as u32), ((b"disp_en_gpio\0".as_ptr()) as *const u8));
                        if (rc) != 0 {
                            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: request for disp_en_gpio failed, rc=%d\n\0".as_ptr()) as *const u8), rc);
                            break '__lbl_error_release_reset;
                        }
                    }
                    if gpio_is_valid(((*(panel)).bl_config).en_gpio) {
                        rc = gpio_request(((((*(panel)).bl_config).en_gpio) as u32), ((b"bklt_en_gpio\0".as_ptr()) as *const u8));
                        if (rc) != 0 {
                            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: request for bklt_en_gpio failed, rc=%d\n\0".as_ptr()) as *const u8), rc);
                            break '__lbl_error_release_disp_en;
                        }
                    }
                    if gpio_is_valid((*(r_config)).lcd_mode_sel_gpio) {
                        rc = gpio_request((((*(r_config)).lcd_mode_sel_gpio) as u32), ((b"mode_gpio\0".as_ptr()) as *const u8));
                        if (rc) != 0 {
                            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: request for mode_gpio failed, rc=%d\n\0".as_ptr()) as *const u8), rc);
                            break '__lbl_error_release_mode_sel;
                        }
                    }
                    if gpio_is_valid((*(panel)).panel_test_gpio) {
                        rc = gpio_request((((*(panel)).panel_test_gpio) as u32), ((b"panel_test_gpio\0".as_ptr()) as *const u8));
                        if (rc) != 0 {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-warn]: request for panel_test_gpio failed, rc=%d\n\0".as_ptr()) as *const u8), rc);
                            (*(panel)).panel_test_gpio = ((1 as i32)).wrapping_neg();
                            rc = (0 as i32);
                        }
                    }
                    break '__lbl_error;
                } // label: error_release_mode_sel
                if gpio_is_valid(((*(panel)).bl_config).en_gpio) {
                    gpio_free(((((*(panel)).bl_config).en_gpio) as u32));
                }
            } // label: error_release_disp_en
            if gpio_is_valid((*(r_config)).disp_en_gpio) {
                gpio_free((((*(r_config)).disp_en_gpio) as u32));
            }
        } // label: error_release_reset
        if gpio_is_valid((*(r_config)).reset_gpio) {
            gpio_free((((*(r_config)).reset_gpio) as u32));
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 195
unsafe extern "C" fn dsi_panel_gpio_release(mut panel: *mut dsi_panel) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut r_config: *mut dsi_panel_reset_config = (((&raw mut (*(panel)).reset_config)) as *mut dsi_panel_reset_config);
    if gpio_is_valid((*(r_config)).reset_gpio) {
        gpio_free((((*(r_config)).reset_gpio) as u32));
    }
    if gpio_is_valid((*(r_config)).disp_en_gpio) {
        gpio_free((((*(r_config)).disp_en_gpio) as u32));
    }
    if gpio_is_valid(((*(panel)).bl_config).en_gpio) {
        gpio_free(((((*(panel)).bl_config).en_gpio) as u32));
    }
    if gpio_is_valid(((*(panel)).reset_config).lcd_mode_sel_gpio) {
        gpio_free(((((*(panel)).reset_config).lcd_mode_sel_gpio) as u32));
    }
    if gpio_is_valid((*(panel)).panel_test_gpio) {
        gpio_free((((*(panel)).panel_test_gpio) as u32));
    }
    return rc;
}

// source line 218
unsafe extern "C" fn dsi_panel_trigger_esd_attack_sub(mut reset_gpio: i32) -> i32 {
    if (!(gpio_is_valid(reset_gpio))) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-info]: failed to pull down the reset gpio\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    gpio_set_value(((reset_gpio) as u32), (0 as i32));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_panel_trigger_esd_attack_sub\0".as_ptr()) as *const u8), (227 as i32), ((-1i128) as i32), (13107 as i32), (3235823343 as u32));
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-info]: GPIO pulled low to simulate ESD\n\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 233
unsafe extern "C" fn dsi_panel_vm_trigger_esd_attack(mut panel: *mut dsi_panel) -> i32 {
    let mut utils: *mut dsi_parser_utils = (((&raw mut (*(panel)).utils)) as *mut dsi_parser_utils);
    let mut reset_gpio: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    reset_gpio = (((*(utils)).get_named_gpio).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,platform-reset-gpio\0".as_ptr()) as *const u8), (0 as i32));
    if (!(gpio_is_valid(reset_gpio))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] reset gpio not provided\n\0".as_ptr()) as *const u8), (*(panel)).name);
        return ((22 as i32)).wrapping_neg();
    }
    rc = gpio_request(((reset_gpio) as u32), ((b"reset_gpio\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: request for reset_gpio failed, rc=%d\n\0".as_ptr()) as *const u8), rc);
        return rc;
    }
    rc = dsi_panel_trigger_esd_attack_sub(reset_gpio);
    gpio_free(((reset_gpio) as u32));
    return rc;
}

// source line 259
unsafe extern "C" fn dsi_panel_trigger_esd_attack(mut panel: *mut dsi_panel) -> i32 {
    let mut utils: *mut dsi_parser_utils = (((&raw mut (*(panel)).utils)) as *mut dsi_parser_utils);
    let mut r_config: *mut dsi_panel_reset_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_panel_reset_config);
    let mut reset_gpio: i32 = 0 as i32;
    if (!(!(panel).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid panel param\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    r_config = (((&raw mut (*(panel)).reset_config)) as *mut dsi_panel_reset_config);
    if (!(!(r_config).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid panel reset configuration\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    reset_gpio = (*(r_config)).reset_gpio;
    if (((!((strcmp((*(panel)).r#type, ((b"secondary\0".as_ptr()) as *const u8))) != 0))) && ((!(gpio_is_valid(reset_gpio))))) {
        reset_gpio = (((*(utils)).get_named_gpio).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,platform-reset-gpio\0".as_ptr()) as *const u8), (0 as i32));
    }
    return dsi_panel_trigger_esd_attack_sub(reset_gpio);
}

// source line 285
unsafe extern "C" fn dsi_panel_reset(mut panel: *mut dsi_panel) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut r_config: *mut dsi_panel_reset_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_panel_reset_config);
    let mut i: i32 = 0 as i32;
    let mut out: bool = false;
    '__lbl_exit: {
        '__lbl_skip_reset_gpio: {
            rc = (0 as i32);
            r_config = (((&raw mut (*(panel)).reset_config)) as *mut dsi_panel_reset_config);
            if (!(gpio_is_valid((*(r_config)).reset_gpio))) {
                break '__lbl_skip_reset_gpio;
            }
            if gpio_is_valid(((*(panel)).reset_config).disp_en_gpio) {
                rc = gpio_direction_output(((((*(panel)).reset_config).disp_en_gpio) as u32), (1 as i32));
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: unable to set dir for disp gpio rc=%d\n\0".as_ptr()) as *const u8), rc);
                    break '__lbl_exit;
                }
            }
            if ((*(r_config)).count) != 0 {
                rc = gpio_direction_output((((*(r_config)).reset_gpio) as u32), ((((*((*(r_config)).sequence).wrapping_offset(((0 as i32)) as isize))).level) as i32));
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: unable to set dir for rst gpio rc=%d\n\0".as_ptr()) as *const u8), rc);
                    break '__lbl_exit;
                }
            }
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(r_config)).count))) { break '__kf_loop_1; }
                    gpio_set_value((((*(r_config)).reset_gpio) as u32), ((((*((*(r_config)).sequence).wrapping_offset((i) as isize))).level) as i32));
                    if (((*((*(r_config)).sequence).wrapping_offset((i) as isize))).sleep_ms) != 0 {
                        usleep_range(((((((*((*(r_config)).sequence).wrapping_offset((i) as isize))).sleep_ms).wrapping_mul((((1000 as i32)) as u32)))) as u64), ((((((((*((*(r_config)).sequence).wrapping_offset((i) as isize))).sleep_ms).wrapping_mul((((1000 as i32)) as u32)))).wrapping_add((((100 as i32)) as u32)))) as u64));
                    }
                }
            }
            if ((((mi_get_panel_id_by_dsi_panel(panel)) == ((((7 as i32)) as u32)))) || (((mi_get_panel_id_by_dsi_panel(panel)) == ((((8 as i32)) as u32))))) {
                if ((((match (((*(panel)).mi_cfg).mi_display_gesture_cb) { Some(__f) => __f as usize, None => 0usize }) as u64)) != ((0 as u64))) {
                    ((((*(panel)).mi_cfg).mi_display_gesture_cb).unwrap_unchecked())();
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-info]: mi_display_gesture_cb call\n\0".as_ptr()) as *const u8));
                }
            }
        } // label: skip_reset_gpio
        if gpio_is_valid(((*(panel)).bl_config).en_gpio) {
            rc = gpio_direction_output(((((*(panel)).bl_config).en_gpio) as u32), (1 as i32));
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: unable to set dir for bklt gpio rc=%d\n\0".as_ptr()) as *const u8), rc);
            }
        }
        if gpio_is_valid(((*(panel)).reset_config).lcd_mode_sel_gpio) {
            out = ((1 as i32)) != 0;
            if ((((((*(panel)).reset_config).mode_sel_state) == ((((1 as i32)) as u32)))) || (((((*(panel)).reset_config).mode_sel_state) == ((((4 as i32)) as u32))))) {
                out = ((0 as i32)) != 0;
            } else {
                if ((((((*(panel)).reset_config).mode_sel_state) == ((((2 as i32)) as u32)))) || (((((*(panel)).reset_config).mode_sel_state) == ((((3 as i32)) as u32))))) {
                    out = ((1 as i32)) != 0;
                }
            }
            rc = gpio_direction_output(((((*(panel)).reset_config).lcd_mode_sel_gpio) as u32), ((out) as i32));
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: unable to set dir for mode gpio rc=%d\n\0".as_ptr()) as *const u8), rc);
            }
        }
        if gpio_is_valid((*(panel)).panel_test_gpio) {
            rc = gpio_direction_input((((*(panel)).panel_test_gpio) as u32));
            if (rc) != 0 {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-warn]: unable to set dir for panel test gpio rc=%d\n\0".as_ptr()) as *const u8), rc);
            }
        }
    } // label: exit
    return rc;
    0 as i32
}

// source line 369
unsafe extern "C" fn dsi_panel_set_pinctrl_state(mut panel: *mut dsi_panel, mut enable: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut state: *mut pinctrl_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl_state);
    if ((*(panel)).host_config).ext_bridge_mode {
        return (0 as i32);
    }
    if IS_ERR_OR_NULL(((((*(panel)).pinctrl).pinctrl) as *const core::ffi::c_void)) {
        return (0 as i32);
    }
    if enable {
        if ((*(panel)).esync_caps).esync_support {
            state = ((*(panel)).pinctrl).active_with_esync;
        } else {
            state = ((*(panel)).pinctrl).active;
        }
    } else {
        state = ((*(panel)).pinctrl).suspend;
    }
    rc = pinctrl_select_state(((*(panel)).pinctrl).pinctrl, state);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to set pin state, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
    }
    return rc;
}

// source line 400
unsafe extern "C" fn mi_tddi_keep_rails(mut panel: *mut dsi_panel) -> bool {
    return (((((((((*(panel)).mi_cfg).tddi_gesture_flag) as i32)) != 0) && ((!(((*(panel)).mi_cfg).panel_dead_flag))))) && (((((mi_get_panel_id_by_dsi_panel(panel)) == ((((7 as i32)) as u32)))) || (((mi_get_panel_id_by_dsi_panel(panel)) == ((((8 as i32)) as u32)))))));
}

// source line 408
unsafe extern "C" fn dsi_panel_power_on(mut panel: *mut dsi_panel) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_exit: {
        '__lbl_error_disable_vregs: {
            '__lbl_error_disable_gpio: {
                rc = (0 as i32);
                if ((*(panel)).mi_cfg).is_tddi_flag {
                    if ((*(panel)).mi_cfg).tddi_rails_kept {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-info]: mi_dsi_pwr_enable_vregs for TP gesture mode\n\0".as_ptr()) as *const u8));
                        rc = mi_dsi_pwr_enable_vregs((((&raw mut (*(panel)).power_info)) as *mut dsi_regulator_info), ((1 as i32)) != 0, (2 as i32));
                    } else {
                        rc = dsi_pwr_enable_regulator((((&raw mut (*(panel)).power_info)) as *mut dsi_regulator_info), ((1 as i32)) != 0);
                    }
                    if (!((rc) != 0)) {
                        ((*(panel)).mi_cfg).tddi_rails_kept = ((0 as i32)) != 0;
                    }
                    ((*(panel)).mi_cfg).panel_dead_flag = ((0 as i32)) != 0;
                } else {
                    rc = dsi_pwr_enable_regulator((((&raw mut (*(panel)).power_info)) as *mut dsi_regulator_info), ((1 as i32)) != 0);
                }
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to enable vregs, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
                    break '__lbl_exit;
                }
                rc = dsi_panel_set_pinctrl_state(panel, ((1 as i32)) != 0);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to set pinctrl, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
                    break '__lbl_error_disable_vregs;
                }
                if (*(panel)).lp11_init {
                    break '__lbl_exit;
                }
                rc = dsi_panel_reset(panel);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to reset panel, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
                    break '__lbl_error_disable_gpio;
                }
                break '__lbl_exit;
            } // label: error_disable_gpio
            if gpio_is_valid(((*(panel)).reset_config).disp_en_gpio) {
                gpio_set_value(((((*(panel)).reset_config).disp_en_gpio) as u32), (0 as i32));
            }
            if gpio_is_valid(((*(panel)).bl_config).en_gpio) {
                gpio_set_value(((((*(panel)).bl_config).en_gpio) as u32), (0 as i32));
            }
            dsi_panel_set_pinctrl_state(panel, ((0 as i32)) != 0);
        } // label: error_disable_vregs
        dsi_pwr_enable_regulator((((&raw mut (*(panel)).power_info)) as *mut dsi_regulator_info), ((0 as i32)) != 0);
    } // label: exit
    return rc;
    0 as i32
}

// source line 480
unsafe extern "C" fn dsi_panel_power_off(mut panel: *mut dsi_panel) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (*(panel)).skip_panel_off {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: skip panel power off\n\0".as_ptr()) as *const u8));
        return rc;
    }
    if gpio_is_valid(((*(panel)).reset_config).disp_en_gpio) {
        gpio_set_value(((((*(panel)).reset_config).disp_en_gpio) as u32), (0 as i32));
    }
    if ((*(panel)).mi_cfg).is_tddi_flag {
        ((*(panel)).mi_cfg).tddi_rails_kept = mi_tddi_keep_rails(panel);
    }
    if ((*(panel)).mi_cfg).is_tddi_flag {
        if (!(((*(panel)).mi_cfg).tddi_rails_kept)) {
            if (((((gpio_is_valid(((*(panel)).reset_config).reset_gpio)) as i32)) != 0) && ((!((*(panel)).reset_gpio_always_on)))) {
                gpio_set_value(((((*(panel)).reset_config).reset_gpio) as u32), (0 as i32));
            }
        } else {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-info]: mi tddi tddi_gesture_flag power off dont need reset_gpio!!\n\0".as_ptr()) as *const u8));
        }
    } else {
        if (((((gpio_is_valid(((*(panel)).reset_config).reset_gpio)) as i32)) != 0) && ((!((*(panel)).reset_gpio_always_on)))) {
            gpio_set_value(((((*(panel)).reset_config).reset_gpio) as u32), (0 as i32));
        }
    }
    if gpio_is_valid(((*(panel)).reset_config).lcd_mode_sel_gpio) {
        gpio_set_value(((((*(panel)).reset_config).lcd_mode_sel_gpio) as u32), (0 as i32));
    }
    if gpio_is_valid((*(panel)).panel_test_gpio) {
        rc = gpio_direction_input((((*(panel)).panel_test_gpio) as u32));
        if (rc) != 0 {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-warn]: set dir for panel test gpio failed rc=%d\n\0".as_ptr()) as *const u8), rc);
        }
    }
    rc = dsi_panel_set_pinctrl_state(panel, ((0 as i32)) != 0);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed set pinctrl state, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
    }
    if ((*(panel)).mi_cfg).is_tddi_flag {
        if ((*(panel)).mi_cfg).tddi_rails_kept {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-info]: mi_dsi_pwr_enable_vregs for TP gesture mode\n\0".as_ptr()) as *const u8));
            mi_dsi_pwr_enable_vregs((((&raw mut (*(panel)).power_info)) as *mut dsi_regulator_info), ((0 as i32)) != 0, (2 as i32));
        } else {
            rc = dsi_pwr_enable_regulator((((&raw mut (*(panel)).power_info)) as *mut dsi_regulator_info), ((0 as i32)) != 0);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to disable vregs, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
            }
        }
    } else {
        rc = dsi_pwr_enable_regulator((((&raw mut (*(panel)).power_info)) as *mut dsi_regulator_info), ((0 as i32)) != 0);
    }
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to enable vregs, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
    }
    return rc;
}

// source line 558
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_tx_cmd_set(mut panel: *mut dsi_panel, mut r#type: u32, mut do_peripheral_flush: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut len: i64 = 0 as i64;
    let mut cmds: *mut dsi_cmd_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_cmd_desc);
    let mut count: u32 = 0 as u32;
    let mut state: u32 = 0 as u32;
    let mut mode: *mut dsi_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode);
    '__lbl_error: {
        rc = (0 as i32);
        i = (0 as i32);
        if (((!(!(panel).is_null()))) || ((!(!((*(panel)).cur_mode).is_null())))) {
            return ((22 as i32)).wrapping_neg();
        }
        mode = (*(panel)).cur_mode;
        cmds = ((*((((&raw mut (*((*(mode)).priv_info)).cmd_sets)) as *mut dsi_panel_cmd_set)).wrapping_offset((r#type) as isize))).cmds;
        count = ((*((((&raw mut (*((*(mode)).priv_info)).cmd_sets)) as *mut dsi_panel_cmd_set)).wrapping_offset((r#type) as isize))).count;
        state = ((*((((&raw mut (*((*(mode)).priv_info)).cmd_sets)) as *mut dsi_panel_cmd_set)).wrapping_offset((r#type) as isize))).state;
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_panel_tx_cmd_set\0".as_ptr()) as *const u8), (580 as i32), ((-1i128) as i32), r#type, state, count, (3235823343 as u32));
        if ((count) == ((0 as u32))) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%s] No commands to be sent for state(%d)\n\0".as_ptr()) as *const u8), (*(panel)).name, r#type);
            break '__lbl_error;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (count))) { break '__kf_loop_1; }
                (*(cmds)).ctrl_flags = (0 as u32);
                if ((state) == ((0 as u32))) {
                    { let __lp = ((&raw mut ((*(cmds)).msg).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((2 as u64)) as u16))); *__lp = __nv; __nv };
                }
                if (((((do_peripheral_flush) as i32)) != 0) || (((r#type) == ((((12 as i32)) as u32))))) {
                    { let __lp = ((&raw mut ((*(cmds)).msg).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((16 as u64)) as u16))); *__lp = __nv; __nv };
                }
                len = ((dsi_host_transfer_sub((*(panel)).host, cmds, do_peripheral_flush)) as i64);
                if ((len) < ((0 as i64))) {
                    rc = ((len) as i32);
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to set cmds(%d), rc=%d\n\0".as_ptr()) as *const u8), r#type, rc);
                    break '__lbl_error;
                }
                if ((*(cmds)).post_wait_ms) != 0 {
                    usleep_range((((((*(cmds)).post_wait_ms).wrapping_mul((((1000 as i32)) as u32)))) as u64), (((((((*(cmds)).post_wait_ms).wrapping_mul((((1000 as i32)) as u32)))).wrapping_add((((10 as i32)) as u32)))) as u64));
                }
                { let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old };
            }
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 612
unsafe extern "C" fn dsi_panel_pinctrl_deinit(mut panel: *mut dsi_panel) -> i32 {
    let mut rc: i32 = (0 as i32);
    if ((*(panel)).host_config).ext_bridge_mode {
        return (0 as i32);
    }
    devm_pinctrl_put(((*(panel)).pinctrl).pinctrl);
    return rc;
}

// source line 624
unsafe extern "C" fn dsi_panel_pinctrl_init(mut panel: *mut dsi_panel) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        if ((*(panel)).host_config).ext_bridge_mode {
            return (0 as i32);
        }
        if ((((((*(panel)).ctl_op_sync) as i32)) != 0) && ((!((strcmp((*(panel)).r#type, ((b"secondary\0".as_ptr()) as *const u8))) != 0)))) {
            return (0 as i32);
        }
        ((*(panel)).pinctrl).pinctrl = devm_pinctrl_get((*(panel)).parent);
        if IS_ERR_OR_NULL(((((*(panel)).pinctrl).pinctrl) as *const core::ffi::c_void)) {
            rc = ((__kforge_ptr_err(((((*(panel)).pinctrl).pinctrl) as *const core::ffi::c_void))) as i32);
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to get pinctrl, rc=%d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_error;
        }
        ((*(panel)).pinctrl).active = pinctrl_lookup_state(((*(panel)).pinctrl).pinctrl, ((b"panel_active\0".as_ptr()) as *const u8));
        if IS_ERR_OR_NULL(((((*(panel)).pinctrl).active) as *const core::ffi::c_void)) {
            rc = ((__kforge_ptr_err(((((*(panel)).pinctrl).active) as *const core::ffi::c_void))) as i32);
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to get pinctrl active state, rc=%d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_error;
        }
        ((*(panel)).pinctrl).active_with_esync = pinctrl_lookup_state(((*(panel)).pinctrl).pinctrl, ((b"panel_active_with_esync\0".as_ptr()) as *const u8));
        if IS_ERR_OR_NULL(((((*(panel)).pinctrl).active_with_esync) as *const core::ffi::c_void)) {
            ((*(panel)).pinctrl).active_with_esync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl_state);
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: failed to get pinctrl active with esync state\n\0".as_ptr()) as *const u8));
        }
        ((*(panel)).pinctrl).suspend = pinctrl_lookup_state(((*(panel)).pinctrl).pinctrl, ((b"panel_suspend\0".as_ptr()) as *const u8));
        if IS_ERR_OR_NULL(((((*(panel)).pinctrl).suspend) as *const core::ffi::c_void)) {
            rc = ((__kforge_ptr_err(((((*(panel)).pinctrl).suspend) as *const core::ffi::c_void))) as i32);
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to get pinctrl suspend state, rc=%d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_error;
        }
        ((*(panel)).pinctrl).pwm_pin = pinctrl_lookup_state(((*(panel)).pinctrl).pinctrl, ((b"pwm_pin\0".as_ptr()) as *const u8));
        if IS_ERR_OR_NULL(((((*(panel)).pinctrl).pwm_pin) as *const core::ffi::c_void)) {
            ((*(panel)).pinctrl).pwm_pin = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl_state);
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: failed to get pinctrl pwm_pin\0".as_ptr()) as *const u8));
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 678
unsafe extern "C" fn dsi_panel_wled_register(mut panel: *mut dsi_panel, mut bl: *mut dsi_backlight_config) -> i32 {
    let mut bd: *mut backlight_device = backlight_device_get_by_type((((1 as i32)) as u32));
    if (!(!(bd).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] fail raw backlight register rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, ((517 as i32)).wrapping_neg());
        return ((517 as i32)).wrapping_neg();
    }
    (*(bl)).raw_bd = bd;
    return (0 as i32);
}

// source line 694
unsafe extern "C" fn mipi_dsi_dcs_subtype_set_display_brightness(mut dsi: *mut mipi_dsi_device, mut bl_lvl: u32, mut bl_dcs_subtype: u32) -> i32 {
    let mut brightness: u16 = ((bl_lvl) as u16);
    let mut first_byte: u8 = ((((((brightness) as i32)) & ((255 as i32)))) as u8);
    let mut second_byte: u8 = ((((((brightness) as i32)) >> (((8 as i32)) as u32))) as u8);
    let mut payload: [u8; 8] = { let mut __init: [u8; 8] = core::mem::zeroed();
__init[0] = second_byte;
__init[1] = first_byte;
__init[2] = second_byte;
__init[3] = first_byte;
__init[4] = second_byte;
__init[5] = first_byte;
__init[6] = second_byte;
__init[7] = first_byte;
__init };
    return ((mipi_dsi_dcs_write(dsi, ((bl_dcs_subtype) as u8), (((((&raw mut (payload))) as *mut u8)) as *const core::ffi::c_void), (8u64))) as i32);
}

// source line 709
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_update_backlight(mut panel: *mut dsi_panel, mut bl_lvl: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut mode_flags: u64 = 0 as u64;
    let mut dsi: *mut mipi_dsi_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mipi_dsi_device);
    let mut bl_inverted_dbv: u32 = 0 as u32;
    let mut mi_cfg: *mut mi_dsi_panel_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mi_dsi_panel_cfg);
    '__lbl_skip_update_bl: {
        rc = (0 as i32);
        mode_flags = (0 as u64);
        dsi = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mipi_dsi_device);
        bl_inverted_dbv = (0 as u32);
        mi_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mi_dsi_panel_cfg);
        if (((!(!(panel).is_null()))) || (((bl_lvl) > ((((65535 as i32)) as u32))))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid params\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        mi_cfg = (((&raw mut (*(panel)).mi_cfg)) as *mut mi_dsi_panel_cfg);
        dsi = (((&raw mut (*(panel)).mipi_device)) as *mut mipi_dsi_device);
        (*(panel)).pending_backlight_by_qsync = ((0 as i32)) != 0;
        if core::hint::unlikely(((*(panel)).bl_config).lp_mode) {
            mode_flags = (*(dsi)).mode_flags;
            { let __lp = ((&raw mut (*(dsi)).mode_flags)) as *mut u64; let __old = *__lp; let __nv = (__old | ((2048 as u64))); *__lp = __nv; __nv };
        }
        if ((((((bl_lvl) != ((0 as u32)))) && (((mi_get_panel_id_by_dsi_panel(panel)) == ((((4 as i32)) as u32)))))) && (((((*(panel)).qsync_enable) as i32)) != 0)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-info]: qsync is enabled, do not allow set backlight!\0".as_ptr()) as *const u8));
            (*(panel)).pending_backlight_by_qsync = ((1 as i32)) != 0;
            break '__lbl_skip_update_bl;
        }
        match ((mi_get_panel_id_by_dsi_panel(panel)) as i128) {
            4 => '__kf_sw_1: {
                mi_dsi_panel_auto_limit_by_dbv(panel, bl_lvl);
                break '__kf_sw_1;
            },
            5 => '__kf_sw_1: {
                mi_dsi_panel_dvb_demura_compensate(panel, bl_lvl);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                break '__kf_sw_1;
            },
        }
        if ((*(panel)).bl_config).bl_inverted_dbv {
            bl_inverted_dbv = ((((((bl_lvl) & ((((255 as i32)) as u32)))) << (((8 as i32)) as u32))) | (((bl_lvl) >> (((8 as i32)) as u32))));
        }
        if (((*(panel)).bl_config).bl_dcs_subtype) != 0 {
            rc = mipi_dsi_dcs_subtype_set_display_brightness(dsi, bl_inverted_dbv, ((*(panel)).bl_config).bl_dcs_subtype);
        } else {
            rc = mipi_dsi_dcs_set_display_brightness(dsi, ((bl_inverted_dbv) as u16));
        }
        if ((rc) < ((0 as i32))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to update dcs backlight:%d\n\0".as_ptr()) as *const u8), bl_lvl);
        }
    } // label: skip_update_bl
    if core::hint::unlikely(((*(panel)).bl_config).lp_mode) {
        (*(dsi)).mode_flags = mode_flags;
    }
    mi_disp_feature_event_notify_by_type(mi_get_disp_id((*(panel)).r#type), (((6 as i32)) as u32), (((4u64)) as u32), ((bl_lvl) as u64));
    return rc;
    0 as i32
}

// source line 806
unsafe extern "C" fn dsi_panel_update_pwm_backlight(mut panel: *mut dsi_panel, mut bl_lvl: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut duty: u32 = 0 as u32;
    let mut period_ns: u32 = 0 as u32;
    let mut bl: *mut dsi_backlight_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_backlight_config);
    '__lbl_error: {
        rc = (0 as i32);
        duty = (0 as u32);
        period_ns = (0 as u32);
        if (!(!(panel).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid Params\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        bl = (((&raw mut (*(panel)).bl_config)) as *mut dsi_backlight_config);
        if (!(!((*(bl)).pwm_bl).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: pwm device not found\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        period_ns = (((((((*(bl)).pwm_period_usecs) as i64)).wrapping_mul((1000 as i64)))) as u32);
        duty = ((bl_lvl).wrapping_mul(period_ns));
        { let __old = duty; let __nv = { let __b: u32 = (*(bl)).bl_max_level; if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; duty = __nv; __nv };
        rc = pwm_config((*(bl)).pwm_bl, ((duty) as i32), ((period_ns) as i32));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to change pwm config, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
            break '__lbl_error;
        }
        if ((((bl_lvl) == ((0 as u32)))) && (((((*(bl)).pwm_enabled) as i32)) != 0)) {
            pwm_disable((*(bl)).pwm_bl);
            (*(bl)).pwm_enabled = ((0 as i32)) != 0;
            return (0 as i32);
        }
        if ((((bl_lvl) != ((0 as u32)))) && ((!((*(bl)).pwm_enabled)))) {
            rc = pwm_enable((*(bl)).pwm_bl);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to enable pwm, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
                break '__lbl_error;
            }
            (*(bl)).pwm_enabled = ((1 as i32)) != 0;
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 857
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_set_backlight(mut panel: *mut dsi_panel, mut bl_lvl: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut bl: *mut dsi_backlight_config = (((&raw mut (*(panel)).bl_config)) as *mut dsi_backlight_config);
    if ((*(panel)).host_config).ext_bridge_mode {
        return (0 as i32);
    }
    if ((bl_lvl) == ((0 as u32))) {
        if (!(((*(panel)).mi_cfg).whether_backlight_zero)) {
            ((*(panel)).mi_cfg).timestamp_backlight_zero = get_jiffies_64();
            if (((((*(panel)).power_mode) == ((0 as i32)))) && (((((((*(panel)).mi_cfg).timestamp_backlight_zero).wrapping_sub(((*(panel)).mi_cfg).timestamp_panelon))) > ((((300 as i32)) as u64))))) {
                ((*(panel)).mi_cfg).whether_backlight_zero = ((1 as i32)) != 0;
            }
        }
    }
    if is_backlight_set_skip(panel, bl_lvl) {
        mi_dsi_panel_update_last_bl_level(panel, ((bl_lvl) as i32));
        return (0 as i32);
    }
    mi_dsi_panel_update_ic_dimming_by_bl(panel, bl_lvl);
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: backlight type:%d lvl:%d\n\0".as_ptr()) as *const u8), (*(bl)).r#type, bl_lvl);
    match (((*(bl)).r#type) as i128) {
        1 => '__kf_sw_1: {
            rc = backlight_device_set_brightness((*(bl)).raw_bd, ((bl_lvl) as u64));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            rc = dsi_panel_update_backlight(panel, bl_lvl);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            rc = dsi_panel_update_pwm_backlight(panel, bl_lvl);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Backlight type(%d) not supported\n\0".as_ptr()) as *const u8), (*(bl)).r#type);
            rc = ((524 as i32)).wrapping_neg();
        },
    }
    mi_dsi_panel_update_last_bl_level(panel, ((bl_lvl) as i32));
    return rc;
}

// source line 905
unsafe extern "C" fn dsi_panel_get_brightness(mut bl: *mut dsi_backlight_config) -> u32 {
    let mut cur_bl_level: u32 = 0 as u32;
    let mut bd: *mut backlight_device = (*(bl)).raw_bd;
    cur_bl_level = (((*(bl)).bl_max_level) >> (((1 as i32)) as u32));
    match (((*(bl)).r#type) as i128) {
        1 => '__kf_sw_1: {
            if ((((!(bd).is_null()) && (!((*(bd)).ops).is_null()))) && (((*((*(bd)).ops)).get_brightness).is_some())) {
                cur_bl_level = (((((*((*(bd)).ops)).get_brightness).unwrap_unchecked())(bd)) as u32);
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: cur_bl_level=%d\n\0".as_ptr()) as *const u8), cur_bl_level);
    return cur_bl_level;
}

// source line 934
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_bl_handoff(mut panel: *mut dsi_panel) {
    let mut bl: *mut dsi_backlight_config = (((&raw mut (*(panel)).bl_config)) as *mut dsi_backlight_config);
    (*(bl)).bl_level = dsi_panel_get_brightness(bl);
}

// source line 941
unsafe extern "C" fn dsi_panel_pwm_register(mut panel: *mut dsi_panel) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut bl: *mut dsi_backlight_config = (((&raw mut (*(panel)).bl_config)) as *mut dsi_backlight_config);
    (*(bl)).pwm_bl = devm_pwm_get((*(panel)).parent, (core::ptr::null_mut::<core::ffi::c_void>() as *const u8));
    if IS_ERR_OR_NULL((((*(bl)).pwm_bl) as *const core::ffi::c_void)) {
        rc = ((__kforge_ptr_err((((*(bl)).pwm_bl) as *const core::ffi::c_void))) as i32);
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to request pwm, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
        return rc;
    }
    if !(((*(panel)).pinctrl).pwm_pin).is_null() {
        rc = pinctrl_select_state(((*(panel)).pinctrl).pinctrl, ((*(panel)).pinctrl).pwm_pin);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to set pwm pinctrl, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
        }
    }
    return (0 as i32);
}

// source line 969
unsafe extern "C" fn dsi_panel_bl_register(mut panel: *mut dsi_panel) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut bl: *mut dsi_backlight_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_backlight_config);
    '__lbl_error: {
        rc = (0 as i32);
        bl = (((&raw mut (*(panel)).bl_config)) as *mut dsi_backlight_config);
        if ((*(panel)).host_config).ext_bridge_mode {
            return (0 as i32);
        }
        match (((*(bl)).r#type) as i128) {
            1 => '__kf_sw_1: {
                rc = dsi_panel_wled_register(panel, bl);
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                break '__kf_sw_1;
            },
            3 => '__kf_sw_1: {
                break '__kf_sw_1;
            },
            0 => '__kf_sw_1: {
                rc = dsi_panel_pwm_register(panel);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Backlight type(%d) not supported\n\0".as_ptr()) as *const u8), (*(bl)).r#type);
                rc = ((524 as i32)).wrapping_neg();
                break '__lbl_error;
            },
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 998
unsafe extern "C" fn dsi_panel_bl_unregister(mut panel: *mut dsi_panel) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut bl: *mut dsi_backlight_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_backlight_config);
    '__lbl_error: {
        rc = (0 as i32);
        bl = (((&raw mut (*(panel)).bl_config)) as *mut dsi_backlight_config);
        if ((*(panel)).host_config).ext_bridge_mode {
            return (0 as i32);
        }
        match (((*(bl)).r#type) as i128) {
            1 => '__kf_sw_1: {
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                break '__kf_sw_1;
            },
            3 => '__kf_sw_1: {
                break '__kf_sw_1;
            },
            0 => '__kf_sw_1: {
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Backlight type(%d) not supported\n\0".as_ptr()) as *const u8), (*(bl)).r#type);
                rc = ((524 as i32)).wrapping_neg();
                break '__lbl_error;
            },
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 1025
unsafe extern "C" fn dsi_panel_parse_timing(mut mode: *mut dsi_mode_info, mut utils: *mut dsi_parser_utils) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut tmp64: u64 = 0 as u64;
    let mut display_mode: *mut dsi_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode);
    let mut priv_info: *mut dsi_display_mode_priv_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode_priv_info);
    let mut usecs_fps: u32 = 0 as u32;
    '__lbl_error: {
        rc = (0 as i32);
        tmp64 = (0 as u64);
        usecs_fps = (0 as u32);
        display_mode = { {
}
(((((((mode) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsi_display_mode) };
        priv_info = (*(display_mode)).priv_info;
        rc = (((*(utils)).read_u64).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-panel-clockrate\0".as_ptr()) as *const u8), (((&raw mut (tmp64))) as *mut u64));
        if ((rc) == (((75 as i32)).wrapping_neg())) {
            tmp64 = (0 as u64);
            rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-panel-clockrate\0".as_ptr()) as *const u8), (((((&raw mut (tmp64))) as *mut u64)) as *mut u32));
        }
        (*(mode)).clk_rate_hz = (if (!((rc) != 0)) { tmp64 } else { (0 as u64) });
        (*((*(display_mode)).priv_info)).clk_rate_hz = (*(mode)).clk_rate_hz;
        ((*(mode)).pclk_scale).numer = (((1 as i32)) as u32);
        ((*(mode)).pclk_scale).denom = (((1 as i32)) as u32);
        (*((*(display_mode)).priv_info)).pclk_scale = (*(mode)).pclk_scale;
        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-mdp-transfer-time-us\0".as_ptr()) as *const u8), (((&raw mut (*(mode)).mdp_transfer_time_us)) as *mut u32));
        if (rc) != 0 {
            (*(mode)).mdp_transfer_time_us = (0 as u32);
        }
        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-mdp-transfer-time-us-min\0".as_ptr()) as *const u8), (((&raw mut (*(priv_info)).mdp_transfer_time_us_min)) as *mut u32));
        if (rc) != 0 {
            (*(priv_info)).mdp_transfer_time_us_min = (0 as u32);
        } else {
            if (((!((rc) != 0))) && ((((*(mode)).mdp_transfer_time_us) < ((*(priv_info)).mdp_transfer_time_us_min)))) {
                (*(mode)).mdp_transfer_time_us = (*(priv_info)).mdp_transfer_time_us_min;
            }
        }
        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-mdp-transfer-time-us-max\0".as_ptr()) as *const u8), (((&raw mut (*(priv_info)).mdp_transfer_time_us_max)) as *mut u32));
        if (rc) != 0 {
            (*(priv_info)).mdp_transfer_time_us_max = (0 as u32);
        } else {
            if (((!((rc) != 0))) && ((((*(mode)).mdp_transfer_time_us) > ((*(priv_info)).mdp_transfer_time_us_max)))) {
                (*(mode)).mdp_transfer_time_us = (*(priv_info)).mdp_transfer_time_us_max;
            }
        }
        (*(priv_info)).disable_rsc_solver = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,disable-rsc-solver\0".as_ptr()) as *const u8));
        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-panel-framerate\0".as_ptr()) as *const u8), (((&raw mut (*(mode)).refresh_rate)) as *mut u32));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to read qcom,mdss-dsi-panel-framerate, rc=%d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_error;
        }
        usecs_fps = { let __a: u32 = (((((((1000000 as i32)) as u32)).wrapping_add((*(mode)).refresh_rate))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (*(mode)).refresh_rate; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        if (((*(mode)).mdp_transfer_time_us) > (usecs_fps)) {
            (*(mode)).mdp_transfer_time_us = (0 as u32);
        }
        (*(priv_info)).mdp_transfer_time_us = (*(mode)).mdp_transfer_time_us;
        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-panel-width\0".as_ptr()) as *const u8), (((&raw mut (*(mode)).h_active)) as *mut u32));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to read qcom,mdss-dsi-panel-width, rc=%d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_error;
        }
        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-h-front-porch\0".as_ptr()) as *const u8), (((&raw mut (*(mode)).h_front_porch)) as *mut u32));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to read qcom,mdss-dsi-h-front-porch, rc=%d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_error;
        }
        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-h-back-porch\0".as_ptr()) as *const u8), (((&raw mut (*(mode)).h_back_porch)) as *mut u32));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to read qcom,mdss-dsi-h-back-porch, rc=%d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_error;
        }
        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-h-pulse-width\0".as_ptr()) as *const u8), (((&raw mut (*(mode)).h_sync_width)) as *mut u32));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to read qcom,mdss-dsi-h-pulse-width, rc=%d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_error;
        }
        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-h-sync-skew\0".as_ptr()) as *const u8), (((&raw mut (*(mode)).h_skew)) as *mut u32));
        if (rc) != 0 {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: qcom,mdss-dsi-h-sync-skew is not defined, rc=%d\n\0".as_ptr()) as *const u8), rc);
        }
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: panel horz active:%d front_portch:%d back_porch:%d sync_skew:%d\n\0".as_ptr()) as *const u8), (*(mode)).h_active, (*(mode)).h_front_porch, (*(mode)).h_back_porch, (*(mode)).h_sync_width);
        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-panel-height\0".as_ptr()) as *const u8), (((&raw mut (*(mode)).v_active)) as *mut u32));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to read qcom,mdss-dsi-panel-height, rc=%d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_error;
        }
        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-v-back-porch\0".as_ptr()) as *const u8), (((&raw mut (*(mode)).v_back_porch)) as *mut u32));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to read qcom,mdss-dsi-v-back-porch, rc=%d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_error;
        }
        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-v-front-porch\0".as_ptr()) as *const u8), (((&raw mut (*(mode)).v_front_porch)) as *mut u32));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to read qcom,mdss-dsi-v-back-porch, rc=%d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_error;
        }
        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-v-pulse-width\0".as_ptr()) as *const u8), (((&raw mut (*(mode)).v_sync_width)) as *mut u32));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to read qcom,mdss-dsi-v-pulse-width, rc=%d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_error;
        }
        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,qsync-mode-min-refresh-rate\0".as_ptr()) as *const u8), (((&raw mut (*(mode)).qsync_min_fps)) as *mut u32));
        if (rc) != 0 {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: qsync min fps not defined in timing node\n\0".as_ptr()) as *const u8));
            rc = (0 as i32);
        }
        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,dsi-qsync-mode-avr-step-fps\0".as_ptr()) as *const u8), (((&raw mut (*(mode)).avr_step_fps)) as *mut u32));
        if (rc) != 0 {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: avr step fps not defined in timing node\n\0".as_ptr()) as *const u8));
            rc = (0 as i32);
        }
        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,dsi-mode-te-width-us\0".as_ptr()) as *const u8), (((&raw mut (*(mode)).te_pulse_width_us)) as *mut u32));
        if (rc) != 0 {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: mode te-width not defined in timing node\n\0".as_ptr()) as *const u8));
            rc = (0 as i32);
        }
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: panel vert active:%d front_portch:%d back_porch:%d pulse_width:%d\n\0".as_ptr()) as *const u8), (*(mode)).v_active, (*(mode)).v_front_porch, (*(mode)).v_back_porch, (*(mode)).v_sync_width);
    } // label: error
    return rc;
    0 as i32
}

// source line 1191
unsafe extern "C" fn dsi_panel_parse_pixel_format(mut host: *mut dsi_host_common_cfg, mut utils: *mut dsi_parser_utils, mut name: *const u8) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut bpp: u32 = (0 as u32);
    let mut fmt: u32 = 0 as u32;
    let mut packing: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut bpp_switch_enabled: bool = false;
    rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-bpp\0".as_ptr()) as *const u8), (((&raw mut (bpp))) as *mut u32));
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to read qcom,mdss-dsi-bpp, rc=%d\n\0".as_ptr()) as *const u8), name, rc);
        return rc;
    }
    (*(host)).bpp = ((bpp) as u8);
    match ((bpp) as i128) {
        3 => '__kf_sw_1: {
            fmt = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            fmt = (((5 as i32)) as u32);
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            fmt = (((6 as i32)) as u32);
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            fmt = (0 as u32);
            break '__kf_sw_1;
        },
        18 => '__kf_sw_1: {
            fmt = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        30 => '__kf_sw_1: {
            fmt = (((7 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            fmt = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
    }
    if ((fmt) == ((((1 as i32)) as u32))) {
        packing = (((((*(utils)).get_property).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-pixel-packing\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) as *const u8);
        if ((!(packing).is_null()) && ((!((strcmp(packing, ((b"loose\0".as_ptr()) as *const u8))) != 0)))) {
            fmt = (((2 as i32)) as u32);
        }
    }
    (*(host)).dst_format = fmt;
    bpp_switch_enabled = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-bpp-switch\0".as_ptr()) as *const u8));
    (*(host)).bpp_switch_enabled = bpp_switch_enabled;
    return rc;
}

// source line 1251
unsafe extern "C" fn dsi_panel_parse_lane_states(mut host: *mut dsi_host_common_cfg, mut utils: *mut dsi_parser_utils, mut name: *const u8) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut lane_enabled: bool = false;
    let mut num_of_lanes: u32 = (0 as u32);
    lane_enabled = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-lane-0-state\0".as_ptr()) as *const u8));
    { let __lp = ((&raw mut (*(host)).data_lanes)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((if (((lane_enabled) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u32))); *__lp = __nv; __nv };
    lane_enabled = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-lane-1-state\0".as_ptr()) as *const u8));
    { let __lp = ((&raw mut (*(host)).data_lanes)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((if (((lane_enabled) as i32)) != 0 { (2 as i32) } else { (0 as i32) })) as u32))); *__lp = __nv; __nv };
    lane_enabled = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-lane-2-state\0".as_ptr()) as *const u8));
    { let __lp = ((&raw mut (*(host)).data_lanes)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((if (((lane_enabled) as i32)) != 0 { (4 as i32) } else { (0 as i32) })) as u32))); *__lp = __nv; __nv };
    lane_enabled = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-lane-3-state\0".as_ptr()) as *const u8));
    { let __lp = ((&raw mut (*(host)).data_lanes)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((if (((lane_enabled) as i32)) != 0 { (8 as i32) } else { (0 as i32) })) as u32))); *__lp = __nv; __nv };
    if ((((*(host)).data_lanes) & ((((1 as i32)) as u32)))) != 0 {
        { let __old = num_of_lanes; let __nv = (__old).wrapping_add(1); num_of_lanes = __nv; __old };
    }
    if ((((*(host)).data_lanes) & ((((2 as i32)) as u32)))) != 0 {
        { let __old = num_of_lanes; let __nv = (__old).wrapping_add(1); num_of_lanes = __nv; __old };
    }
    if ((((*(host)).data_lanes) & ((((4 as i32)) as u32)))) != 0 {
        { let __old = num_of_lanes; let __nv = (__old).wrapping_add(1); num_of_lanes = __nv; __old };
    }
    if ((((*(host)).data_lanes) & ((((8 as i32)) as u32)))) != 0 {
        { let __old = num_of_lanes; let __nv = (__old).wrapping_add(1); num_of_lanes = __nv; __old };
    }
    (*(host)).num_data_lanes = ((num_of_lanes) as u8);
    if (((*(host)).data_lanes) == ((0 as u32))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] No data lanes are enabled, rc=%d\n\0".as_ptr()) as *const u8), name, rc);
        rc = ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 1294
unsafe extern "C" fn dsi_panel_parse_color_swap(mut host: *mut dsi_host_common_cfg, mut utils: *mut dsi_parser_utils, mut name: *const u8) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut swap_mode: *const u8 = (((((*(utils)).get_property).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-color-order\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) as *const u8);
    if !(swap_mode).is_null() {
        if (!((strcmp(swap_mode, ((b"rgb_swap_rgb\0".as_ptr()) as *const u8))) != 0)) {
            (*(host)).swap_mode = (0 as u32);
        } else {
            if (!((strcmp(swap_mode, ((b"rgb_swap_rbg\0".as_ptr()) as *const u8))) != 0)) {
                (*(host)).swap_mode = (((1 as i32)) as u32);
            } else {
                if (!((strcmp(swap_mode, ((b"rgb_swap_brg\0".as_ptr()) as *const u8))) != 0)) {
                    (*(host)).swap_mode = (((3 as i32)) as u32);
                } else {
                    if (!((strcmp(swap_mode, ((b"rgb_swap_grb\0".as_ptr()) as *const u8))) != 0)) {
                        (*(host)).swap_mode = (((4 as i32)) as u32);
                    } else {
                        if (!((strcmp(swap_mode, ((b"rgb_swap_gbr\0".as_ptr()) as *const u8))) != 0)) {
                            (*(host)).swap_mode = (((5 as i32)) as u32);
                        } else {
                            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] Unrecognized color order-%s\n\0".as_ptr()) as *const u8), name, swap_mode);
                            rc = ((22 as i32)).wrapping_neg();
                        }
                    }
                }
            }
        }
    } else {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%s] Falling back to default color order\n\0".as_ptr()) as *const u8), name);
        (*(host)).swap_mode = (0 as u32);
    }
    (*(host)).bit_swap_red = ((0 as i32)) != 0;
    (*(host)).bit_swap_green = ((0 as i32)) != 0;
    (*(host)).bit_swap_blue = ((0 as i32)) != 0;
    return rc;
}

// source line 1331
unsafe extern "C" fn dsi_panel_parse_triggers(mut host: *mut dsi_host_common_cfg, mut utils: *mut dsi_parser_utils, mut name: *const u8) -> i32 {
    let mut trig: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut rc: i32 = (0 as i32);
    trig = (((((*(utils)).get_property).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-mdp-trigger\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) as *const u8);
    if !(trig).is_null() {
        if (!((strcmp(trig, ((b"none\0".as_ptr()) as *const u8))) != 0)) {
            (*(host)).mdp_cmd_trigger = (0 as u32);
        } else {
            if (!((strcmp(trig, ((b"trigger_te\0".as_ptr()) as *const u8))) != 0)) {
                (*(host)).mdp_cmd_trigger = (((1 as i32)) as u32);
            } else {
                if (!((strcmp(trig, ((b"trigger_sw\0".as_ptr()) as *const u8))) != 0)) {
                    (*(host)).mdp_cmd_trigger = (((3 as i32)) as u32);
                } else {
                    if (!((strcmp(trig, ((b"trigger_sw_te\0".as_ptr()) as *const u8))) != 0)) {
                        (*(host)).mdp_cmd_trigger = (((5 as i32)) as u32);
                    } else {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] Unrecognized mdp trigger type (%s)\n\0".as_ptr()) as *const u8), name, trig);
                        rc = ((22 as i32)).wrapping_neg();
                    }
                }
            }
        }
    } else {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%s] Falling back to default MDP trigger\n\0".as_ptr()) as *const u8), name);
        (*(host)).mdp_cmd_trigger = (((3 as i32)) as u32);
    }
    trig = (((((*(utils)).get_property).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-dma-trigger\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) as *const u8);
    if !(trig).is_null() {
        if (!((strcmp(trig, ((b"none\0".as_ptr()) as *const u8))) != 0)) {
            (*(host)).dma_cmd_trigger = (0 as u32);
        } else {
            if (!((strcmp(trig, ((b"trigger_te\0".as_ptr()) as *const u8))) != 0)) {
                (*(host)).dma_cmd_trigger = (((1 as i32)) as u32);
            } else {
                if (!((strcmp(trig, ((b"trigger_sw\0".as_ptr()) as *const u8))) != 0)) {
                    (*(host)).dma_cmd_trigger = (((3 as i32)) as u32);
                } else {
                    if (!((strcmp(trig, ((b"trigger_sw_seof\0".as_ptr()) as *const u8))) != 0)) {
                        (*(host)).dma_cmd_trigger = (((4 as i32)) as u32);
                    } else {
                        if (!((strcmp(trig, ((b"trigger_sw_te\0".as_ptr()) as *const u8))) != 0)) {
                            (*(host)).dma_cmd_trigger = (((5 as i32)) as u32);
                        } else {
                            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] Unrecognized mdp trigger type (%s)\n\0".as_ptr()) as *const u8), name, trig);
                            rc = ((22 as i32)).wrapping_neg();
                        }
                    }
                }
            }
        }
    } else {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%s] Falling back to default MDP trigger\n\0".as_ptr()) as *const u8), name);
        (*(host)).dma_cmd_trigger = (((3 as i32)) as u32);
    }
    rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-te-pin-select\0".as_ptr()) as *const u8), (((&raw mut (*(host)).te_mode)) as *mut u32));
    if (rc) != 0 {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-warn]: [%s] fallback to default te-pin-select\n\0".as_ptr()) as *const u8), name);
        (*(host)).te_mode = (((1 as i32)) as u32);
        rc = (0 as i32);
    }
    return rc;
}

// source line 1396
unsafe extern "C" fn dsi_panel_parse_misc_host_config(mut host: *mut dsi_host_common_cfg, mut utils: *mut dsi_parser_utils, mut name: *const u8) -> i32 {
    let mut val: u32 = (0 as u32);
    let mut line_no: u32 = (0 as u32);
    let mut window: u32 = (0 as u32);
    let mut rc: i32 = (0 as i32);
    let mut panel_cphy_mode: bool = ((0 as i32)) != 0;
    rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-t-clk-post\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
    if (!((rc) != 0)) {
        (*(host)).t_clk_post = val;
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%s] t_clk_post = %d\n\0".as_ptr()) as *const u8), name, val);
    }
    val = (0 as u32);
    rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-t-clk-pre\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
    if (!((rc) != 0)) {
        (*(host)).t_clk_pre = val;
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%s] t_clk_pre = %d\n\0".as_ptr()) as *const u8), name, val);
    }
    (*(host)).ignore_rx_eot = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-rx-eot-ignore\0".as_ptr()) as *const u8));
    (*(host)).append_tx_eot = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-tx-eot-append\0".as_ptr()) as *const u8));
    (*(host)).ext_bridge_mode = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-ext-bridge-mode\0".as_ptr()) as *const u8));
    (*(host)).force_hs_clk_lane = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-force-clock-lane-hs\0".as_ptr()) as *const u8));
    panel_cphy_mode = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,panel-cphy-mode\0".as_ptr()) as *const u8));
    (*(host)).phy_type = (((if (((panel_cphy_mode) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u32);
    rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-dma-schedule-line\0".as_ptr()) as *const u8), (((&raw mut (line_no))) as *mut u32));
    if (rc) != 0 {
        (*(host)).dma_sched_line = (0 as u32);
    } else {
        (*(host)).dma_sched_line = line_no;
    }
    rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-dma-schedule-window\0".as_ptr()) as *const u8), (((&raw mut (window))) as *mut u32));
    if (rc) != 0 {
        (*(host)).dma_sched_window = (0 as u32);
    } else {
        (*(host)).dma_sched_window = window;
    }
    rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-clk-strength\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
    if (!((rc) != 0)) {
        (*(host)).clk_strength = val;
        { {
}
_printk(((b"\x016[%s] clk_strength = %d\n\0".as_ptr()) as *const u8), name, val) };
    } else {
        (*(host)).clk_strength = (0 as u32);
        { {
}
_printk(((b"\x016[%s] clk_strength default value = %d\n\0".as_ptr()) as *const u8), name, val) };
    }
    rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-deemph-eq-strength\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
    if (!((rc) != 0)) {
        (*(host)).deemph_eq_strength = val;
        { {
}
_printk(((b"\x016[%s] deemph eq_strength = %d\n\0".as_ptr()) as *const u8), name, (*(host)).deemph_eq_strength) };
    } else {
        (*(host)).deemph_eq_strength = (0 as u32);
        { {
}
_printk(((b"\x016[%s] deemph eq_strength default value = %d\n\0".as_ptr()) as *const u8), name, (*(host)).deemph_eq_strength) };
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%s] DMA scheduling parameters Line: %d Window: %d\n\0".as_ptr()) as *const u8), name, (*(host)).dma_sched_line, (*(host)).dma_sched_window);
    (*(host)).skip_pps_update = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-panel-skip-pps-update\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 1473
unsafe extern "C" fn dsi_panel_parse_split_link_config(mut host: *mut dsi_host_common_cfg, mut utils: *mut dsi_parser_utils, mut name: *const u8) {
    let mut rc: i32 = (0 as i32);
    let mut val: u32 = (0 as u32);
    let mut supported: bool = ((0 as i32)) != 0;
    let mut split_link: *mut dsi_split_link_config = (((&raw mut (*(host)).split_link)) as *mut dsi_split_link_config);
    supported = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,split-link-enabled\0".as_ptr()) as *const u8));
    if (!(supported)) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%s] Split link is not supported\n\0".as_ptr()) as *const u8), name);
        (*(split_link)).enabled = ((0 as i32)) != 0;
        return;
    }
    rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,sublinks-count\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
    if (((rc) != 0) || (((val) < ((((1 as i32)) as u32))))) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%s] Using default sublinks count\n\0".as_ptr()) as *const u8), name);
        (*(split_link)).num_sublinks = (((2 as i32)) as u32);
    } else {
        (*(split_link)).num_sublinks = val;
    }
    rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,lanes-per-sublink\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
    if (((rc) != 0) || (((val) < ((((1 as i32)) as u32))))) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%s] Using default lanes per sublink\n\0".as_ptr()) as *const u8), name);
        (*(split_link)).lanes_per_sublink = (((2 as i32)) as u32);
    } else {
        (*(split_link)).lanes_per_sublink = val;
    }
    supported = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,split-link-sublink-swap\0".as_ptr()) as *const u8));
    if (!(supported)) {
        (*(split_link)).sublink_swap = ((0 as i32)) != 0;
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%s] Split link is supported %d-%d\n\0".as_ptr()) as *const u8), name, (*(split_link)).num_sublinks, (*(split_link)).lanes_per_sublink);
    (*(split_link)).enabled = ((1 as i32)) != 0;
}

// source line 1516
unsafe extern "C" fn dsi_panel_parse_host_config(mut panel: *mut dsi_panel) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut utils: *mut dsi_parser_utils = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_utils);
    '__lbl_error: {
        rc = (0 as i32);
        utils = (((&raw mut (*(panel)).utils)) as *mut dsi_parser_utils);
        rc = dsi_panel_parse_pixel_format((((&raw mut (*(panel)).host_config)) as *mut dsi_host_common_cfg), utils, (*(panel)).name);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to get pixel format, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
            break '__lbl_error;
        }
        rc = dsi_panel_parse_lane_states((((&raw mut (*(panel)).host_config)) as *mut dsi_host_common_cfg), utils, (*(panel)).name);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to parse lane states, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
            break '__lbl_error;
        }
        rc = dsi_panel_parse_color_swap((((&raw mut (*(panel)).host_config)) as *mut dsi_host_common_cfg), utils, (*(panel)).name);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to parse color swap config, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
            break '__lbl_error;
        }
        rc = dsi_panel_parse_triggers((((&raw mut (*(panel)).host_config)) as *mut dsi_host_common_cfg), utils, (*(panel)).name);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to parse triggers, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
            break '__lbl_error;
        }
        rc = dsi_panel_parse_misc_host_config((((&raw mut (*(panel)).host_config)) as *mut dsi_host_common_cfg), utils, (*(panel)).name);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to parse misc host config, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
            break '__lbl_error;
        }
        dsi_panel_parse_split_link_config((((&raw mut (*(panel)).host_config)) as *mut dsi_host_common_cfg), utils, (*(panel)).name);
    } // label: error
    return rc;
    0 as i32
}

// source line 1568
unsafe extern "C" fn dsi_panel_parse_esync_caps(mut panel: *mut dsi_panel, mut of_node: *mut device_node) -> i32 {
    let mut esync_caps: *mut dsi_esync_capabilities = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_esync_capabilities);
    let mut utils: *mut dsi_parser_utils = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_utils);
    let mut val: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        esync_caps = (((&raw mut (*(panel)).esync_caps)) as *mut dsi_esync_capabilities);
        utils = (((&raw mut (*(panel)).utils)) as *mut dsi_parser_utils);
        rc = (0 as i32);
        val = (((((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-esync\0".as_ptr()) as *const u8))) as i32);
        (*(esync_caps)).esync_support = (val) != 0;
        if (!((val) != 0)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%s] esync not enabled\n\0".as_ptr()) as *const u8), (*(panel)).name);
            return (0 as i32);
        }
        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-esync-milli-skew\0".as_ptr()) as *const u8), (((((&raw mut (val))) as *mut i32)) as *mut u32));
        if (rc) != 0 {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%s] esync skew fallback on default\n\0".as_ptr()) as *const u8), (*(panel)).name);
            val = (0 as i32);
        }
        (*(esync_caps)).milli_skew = ((val) as u32);
        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-esync-hsync-milli-pulse-width\0".as_ptr()) as *const u8), (((((&raw mut (val))) as *mut i32)) as *mut u32));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] esync enabled but hsync pulse width not defined\n\0".as_ptr()) as *const u8), (*(panel)).name);
            break '__lbl_error;
        }
        (*(esync_caps)).hsync_milli_pulse_width = ((val) as u32);
        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-esync-emsync-fps\0".as_ptr()) as *const u8), (((((&raw mut (val))) as *mut i32)) as *mut u32));
        if (rc) != 0 {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%s] esync EM pulse not enabled\n\0".as_ptr()) as *const u8), (*(panel)).name);
            (*(esync_caps)).emsync_fps = (0 as u32);
            return (0 as i32);
        }
        (*(esync_caps)).emsync_fps = ((val) as u32);
        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-esync-emsync-milli-pulse-width\0".as_ptr()) as *const u8), (((((&raw mut (val))) as *mut i32)) as *mut u32));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] esync EM pulse enabled but pulse width not defined\n\0".as_ptr()) as *const u8), (*(panel)).name);
            break '__lbl_error;
        }
        (*(esync_caps)).emsync_milli_pulse_width = ((val) as u32);
        return (0 as i32);
    } // label: error
    (*(esync_caps)).esync_support = ((0 as i32)) != 0;
    return rc;
    0 as i32
}

// source line 1618
unsafe extern "C" fn dsi_panel_parse_avr_caps(mut panel: *mut dsi_panel, mut of_node: *mut device_node) -> i32 {
    let mut avr_caps: *mut dsi_avr_capabilities = (((&raw mut (*(panel)).avr_caps)) as *mut dsi_avr_capabilities);
    let mut utils: *mut dsi_parser_utils = (((&raw mut (*(panel)).utils)) as *mut dsi_parser_utils);
    let mut val: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,dsi-qsync-avr-step-fps\0".as_ptr()) as *const u8), (((((&raw mut (val))) as *mut i32)) as *mut u32));
    if (rc) != 0 {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%s] avr step fps not defined dt%d rc:%d\n\0".as_ptr()) as *const u8), (*(panel)).name, (((!(!(of_node).is_null()))) as i32), rc);
    }
    (*(avr_caps)).avr_step_fps = (((if (rc) != 0 { (0 as i32) } else { val })) as u32);
    val = (((*(utils)).count_u32_elems).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,dsi-qsync-avr-step-list\0".as_ptr()) as *const u8));
    if ((val) <= ((0 as i32))) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%s] optional avr step list not defined, val:%d\n\0".as_ptr()) as *const u8), (*(panel)).name, val);
        return (0 as i32);
    } else {
        if ((((val) > ((1 as i32)))) && (((((val) as u32)) != (((*(panel)).dfps_caps).dfps_list_len)))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] avr step list size %d not same as dfps list %d\n\0".as_ptr()) as *const u8), (*(panel)).name, val, ((*(panel)).dfps_caps).dfps_list_len);
            return ((22 as i32)).wrapping_neg();
        } else {
            if ((((val) > ((0 as i32)))) && (((*(avr_caps)).avr_step_fps) != 0)) {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] both modes of avr-steps are defined\n\0".as_ptr()) as *const u8), (*(panel)).name);
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    (*(avr_caps)).avr_step_fps_list = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(((val) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(((val) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u32);
    if (!(!((*(avr_caps)).avr_step_fps_list).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    rc = (((*(utils)).read_u32_array).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,dsi-qsync-avr-step-list\0".as_ptr()) as *const u8), (*(avr_caps)).avr_step_fps_list, ((val) as u64));
    if (rc) != 0 {
        kfree((((*(avr_caps)).avr_step_fps_list) as *const core::ffi::c_void));
        return rc;
    }
    (*(avr_caps)).avr_step_fps_list_len = ((val) as u32);
    return rc;
}

// source line 1658
unsafe extern "C" fn dsi_panel_parse_qsync_caps(mut panel: *mut dsi_panel, mut of_node: *mut device_node) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut val: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut qsync_caps: *mut dsi_qsync_capabilities = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_qsync_capabilities);
    let mut utils: *mut dsi_parser_utils = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_utils);
    let mut name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_error: {
        '__lbl_qsync_support: {
            rc = (0 as i32);
            val = (0 as u32);
            qsync_caps = (((&raw mut (*(panel)).qsync_caps)) as *mut dsi_qsync_capabilities);
            utils = (((&raw mut (*(panel)).utils)) as *mut dsi_parser_utils);
            name = (*(panel)).name;
            (*(qsync_caps)).hwfence_sw_override_always = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,hwfence_sw_override_always\0".as_ptr()) as *const u8));
            (*(qsync_caps)).qsync_support = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,qsync-enable\0".as_ptr()) as *const u8));
            if (!((*(qsync_caps)).qsync_support)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: qsync feature not enabled\n\0".as_ptr()) as *const u8));
                break '__lbl_error;
            }
            ((*(panel)).vrr_caps).video_mrr_support = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,video-mrr-enable\0".as_ptr()) as *const u8));
            rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-qsync-min-refresh-rate\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
            if (rc) != 0 {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%s] qsync min fps not defined dt%d rc:%d\n\0".as_ptr()) as *const u8), (*(panel)).name, (((!(!(of_node).is_null()))) as i32), rc);
            }
            (*(qsync_caps)).qsync_min_fps = val;
            (*(qsync_caps)).qsync_min_fps_list_len = (((*(utils)).count_u32_elems).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,dsi-supported-qsync-min-fps-list\0".as_ptr()) as *const u8));
            if (((*(qsync_caps)).qsync_min_fps_list_len) < ((1 as i32))) {
                (*(qsync_caps)).qsync_min_fps_list_len = (0 as i32);
                break '__lbl_qsync_support;
            }
            if (((((*(qsync_caps)).qsync_min_fps_list_len) >= ((1 as i32)))) && (((*(qsync_caps)).qsync_min_fps) != 0)) {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] Both qsync nodes are defined\n\0".as_ptr()) as *const u8), name);
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_error;
            }
            if ((((*(panel)).dfps_caps).dfps_list_len) != ((((*(qsync_caps)).qsync_min_fps_list_len) as u32))) {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] Qsync min fps list mismatch with dfps\n\0".as_ptr()) as *const u8), name);
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_error;
            }
            (*(qsync_caps)).qsync_min_fps_list = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof((((*(qsync_caps)).qsync_min_fps_list_len) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof((((*(qsync_caps)).qsync_min_fps_list_len) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u32);
            if (!(!((*(qsync_caps)).qsync_min_fps_list).is_null())) {
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_error;
            }
            rc = (((*(utils)).read_u32_array).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,dsi-supported-qsync-min-fps-list\0".as_ptr()) as *const u8), (*(qsync_caps)).qsync_min_fps_list, (((*(qsync_caps)).qsync_min_fps_list_len) as u64));
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] Qsync min fps list parse failed\n\0".as_ptr()) as *const u8), name);
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_error;
            }
            (*(qsync_caps)).qsync_min_fps = (*((*(qsync_caps)).qsync_min_fps_list).wrapping_offset(((0 as i32)) as isize));
            {
                i = (((1 as i32)) as u32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((((*(qsync_caps)).qsync_min_fps_list_len) as u32)))) { break '__kf_loop_1; }
                    if (((*((*(qsync_caps)).qsync_min_fps_list).wrapping_offset((i) as isize))) < ((*(qsync_caps)).qsync_min_fps)) {
                        (*(qsync_caps)).qsync_min_fps = (*((*(qsync_caps)).qsync_min_fps_list).wrapping_offset((i) as isize));
                    }
                }
            }
        } // label: qsync_support
        if (((((((*(panel)).dfps_caps).dfps_support) as i32)) != 0) && ((!(((((*(panel)).dfps_caps).r#type) == ((((4 as i32)) as u32))))))) {
            (*(qsync_caps)).qsync_support = ((0 as i32)) != 0;
            (*(qsync_caps)).qsync_min_fps = (0 as u32);
        }
    } // label: error
    if ((rc) < ((0 as i32))) {
        (*(qsync_caps)).qsync_min_fps = (0 as u32);
        (*(qsync_caps)).qsync_min_fps_list_len = (0 as i32);
    }
    return rc;
    0 as i32
}

// source line 1766
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_parse_freq_step_table(mut mode: *mut dsi_display_mode, mut utils: *mut dsi_parser_utils) -> i32 {
    let mut freq_patterrn_arr32: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut freq_interval_arr32: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut freq_stepping_seq: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut arr: *const u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u32);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut k: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut length: u32 = 0 as u32;
    let mut size: u32 = 0 as u32;
    let mut prop_length: u32 = 0 as u32;
    let mut freq_pattern_count: u32 = 0 as u32;
    let mut freq_pattern_length: u32 = 0 as u32;
    let mut freq_interval_length: u32 = 0 as u32;
    let mut freq_pattern: *mut msm_freq_step_pattern = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_freq_step_pattern);
    let mut freq_step_list: *mut msm_freq_step_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_freq_step_list);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_error: {
        '__lbl_error_free: {
            '__lbl_error_free_frame_interval: {
                rc = (0 as i32);
                prop_length = (0 as u32);
                freq_pattern_count = (0 as u32);
                if (((!(!(mode).is_null()))) || ((!(!((*(mode)).priv_info).is_null())))) {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid arguments\n\0".as_ptr()) as *const u8));
                    return ((22 as i32)).wrapping_neg();
                }
                freq_step_list = (((&raw mut (*((*(mode)).priv_info)).freq_step_list)) as *mut msm_freq_step_list);
                arr = (((((*(utils)).get_property).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-qsync-freq-step-sequence\0".as_ptr()) as *const u8), (((((&raw mut (freq_pattern_length))) as *mut u32)) as *mut i32))) as *const u32);
                if (((!(!(arr).is_null()))) || ((((freq_pattern_length) & ((((1 as i32)) as u32)))) != 0)) {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: qsync-freq-step-sequence error data %d length\n\0".as_ptr()) as *const u8), freq_pattern_length);
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_error;
                }
                freq_pattern_length = (({ let __a: u64 = ((freq_pattern_length) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
                size = ((((((freq_pattern_length) as u64)).wrapping_mul((4u64)))) as u32);
                freq_patterrn_arr32 = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u32);
                if (!(!(freq_patterrn_arr32).is_null())) {
                    rc = ((12 as i32)).wrapping_neg();
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Error allocating memory for freq_patterrn_arr32\n\0".as_ptr()) as *const u8));
                    break '__lbl_error;
                }
                rc = (((*(utils)).read_u32_array).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-qsync-freq-step-sequence\0".as_ptr()) as *const u8), freq_patterrn_arr32, ((freq_pattern_length) as u64));
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: cannot read dsi freq steps %d\n\0".as_ptr()) as *const u8), rc);
                    break '__lbl_error_free;
                }
                arr = (((((*(utils)).get_property).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-qsync-freq-step-sequence-interval\0".as_ptr()) as *const u8), (((((&raw mut (freq_interval_length))) as *mut u32)) as *mut i32))) as *const u32);
                if (((!(!(arr).is_null()))) || ((((freq_interval_length) & ((((1 as i32)) as u32)))) != 0)) {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: qsync-freq-step-sequence-interval error data %d length\n\0".as_ptr()) as *const u8), freq_interval_length);
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_error;
                }
                freq_interval_length = (({ let __a: u64 = ((freq_interval_length) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
                size = ((((((freq_interval_length) as u64)).wrapping_mul((4u64)))) as u32);
                freq_interval_arr32 = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut u32);
                if (!(!(freq_interval_arr32).is_null())) {
                    rc = ((12 as i32)).wrapping_neg();
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Error allocating memory for property\n\0".as_ptr()) as *const u8));
                    break '__lbl_error;
                }
                rc = (((*(utils)).read_u32_array).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-qsync-freq-step-sequence-interval\0".as_ptr()) as *const u8), freq_interval_arr32, ((freq_interval_length) as u64));
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: cannot read dsi freq steps %d\n\0".as_ptr()) as *const u8), rc);
                    break '__lbl_error_free_frame_interval;
                }
                if ({ let __a: u32 = freq_interval_length; let __b: u32 = (((3 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Frame interval length mismatch %d\n\0".as_ptr()) as *const u8), freq_interval_length);
                    break '__lbl_error_free;
                }
                freq_interval_length = { let __a: u32 = freq_interval_length; let __b: u32 = (((3 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                (*(freq_step_list)).count = freq_interval_length;
                freq_pattern = (({ { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = _kmalloc_array_noprof((((*(freq_step_list)).count) as u64), (32u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__3 = _kmalloc_array_noprof((((*(freq_step_list)).count) as u64), (32u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__3 } }) as *mut msm_freq_step_pattern);
                if (!(!(freq_pattern).is_null())) {
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_error_free_frame_interval;
                }
                (*(freq_step_list)).freq_pattern = freq_pattern;
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < (freq_interval_length))) { break '__kf_loop_1; }
                        { let __old = freq_pattern_count; let __nv = __old.wrapping_add((*(freq_interval_arr32).wrapping_offset((((((i).wrapping_mul((3 as i32)))).wrapping_add((2 as i32)))) as isize))); freq_pattern_count = __nv; __nv };
                    }
                }
                if ((freq_pattern_count) != ({ let __a: u32 = freq_pattern_length; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Mismatch detected in pattern count %d From step seq:%d.\n\0".as_ptr()) as *const u8), freq_pattern_count, { let __a: u32 = freq_pattern_length; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b });
                    break '__lbl_error_free_frame_interval;
                }
                prop_length = (0 as u32);
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < (freq_interval_length))) { break '__kf_loop_2; }
                        ((*(freq_pattern).wrapping_offset((i) as isize))).frame_interval = (*(freq_interval_arr32).wrapping_offset((((((i).wrapping_mul((3 as i32)))).wrapping_add((1 as i32)))) as isize));
                        ((*(freq_pattern).wrapping_offset((i) as isize))).num_freq_steps = (*(freq_interval_arr32).wrapping_offset((((((i).wrapping_mul((3 as i32)))).wrapping_add((2 as i32)))) as isize));
                        ((*(freq_pattern).wrapping_offset((i) as isize))).usecase_idx = (*(freq_interval_arr32).wrapping_offset((((i).wrapping_mul((3 as i32)))) as isize));
                        ((*(freq_pattern).wrapping_offset((i) as isize))).frame_pattern_seq_idx = ((i) as u32);
                        length = (0 as u32);
                        {
                            j = (0 as i32);
                            let mut __kf_first_3: bool = true;
                            '__kf_loop_3: loop {
                                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                if !(((((j) as u32)) < (((*(freq_pattern).wrapping_offset((i) as isize))).num_freq_steps))) { break '__kf_loop_3; }
                                { let __old = length; let __nv = __old.wrapping_add((*(freq_patterrn_arr32).wrapping_offset((((((prop_length).wrapping_add(((((j).wrapping_mul((2 as i32)))) as u32)))).wrapping_add((((1 as i32)) as u32)))) as isize))); length = __nv; __nv };
                            }
                        }
                        ((*(freq_pattern).wrapping_offset((i) as isize))).length = length;
                        freq_stepping_seq = (({ { let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__5 = _kmalloc_array_noprof(((length) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__5 = _kmalloc_array_noprof(((length) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__5 } }) as *mut u32);
                        if (!(!(freq_stepping_seq).is_null())) {
                            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Failed to create frequency stepping array.\n\0".as_ptr()) as *const u8));
                            rc = ((12 as i32)).wrapping_neg();
                            break '__lbl_error_free_frame_interval;
                        }
                        length = (0 as u32);
                        {
                            j = (0 as i32);
                            let mut __kf_first_4: bool = true;
                            '__kf_loop_4: loop {
                                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                if !(((((j) as u32)) < (((*(freq_pattern).wrapping_offset((i) as isize))).num_freq_steps))) { break '__kf_loop_4; }
                                {
                                    k = (0 as i32);
                                    let mut __kf_first_5: bool = true;
                                    '__kf_loop_5: loop {
                                        if __kf_first_5 { __kf_first_5 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
                                        if !(((((k) as u32)) < ((*(freq_patterrn_arr32).wrapping_offset((((((prop_length).wrapping_add(((((j).wrapping_mul((2 as i32)))) as u32)))).wrapping_add((((1 as i32)) as u32)))) as isize))))) { break '__kf_loop_5; }
                                        (*(freq_stepping_seq).wrapping_offset((length) as isize)) = (*(freq_patterrn_arr32).wrapping_offset((((prop_length).wrapping_add(((((j).wrapping_mul((2 as i32)))) as u32)))) as isize));
                                        { let __old = length; let __nv = (__old).wrapping_add(1); length = __nv; __old };
                                    }
                                }
                            }
                        }
                        { let __old = prop_length; let __nv = __old.wrapping_add(((((*(freq_pattern).wrapping_offset((i) as isize))).num_freq_steps).wrapping_mul((((2 as i32)) as u32)))); prop_length = __nv; __nv };
                        ((*(freq_pattern).wrapping_offset((i) as isize))).freq_stepping_seq = freq_stepping_seq;
                        if ((((*(freq_pattern).wrapping_offset((i) as isize))).frame_interval) >= ((*(((*(freq_pattern).wrapping_offset((i) as isize))).freq_stepping_seq).wrapping_offset(((0 as i32)) as isize)))) {
                            ((*(freq_pattern).wrapping_offset((i) as isize))).needs_ap_refresh = ((1 as i32)) != 0;
                        }
                    }
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_6: bool = true;
                    '__kf_loop_6: loop {
                        if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < ((*(freq_step_list)).count))) { break '__kf_loop_6; }
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: usecaseIdx:%d FrameInterval:%d, Num freq steps:%d Total steps:%d %p\n\0".as_ptr()) as *const u8), ((*((*(freq_step_list)).freq_pattern).wrapping_offset((i) as isize))).usecase_idx, ((*((*(freq_step_list)).freq_pattern).wrapping_offset((i) as isize))).frame_interval, ((*((*(freq_step_list)).freq_pattern).wrapping_offset((i) as isize))).num_freq_steps, ((*((*(freq_step_list)).freq_pattern).wrapping_offset((i) as isize))).length, (((((*(freq_step_list)).freq_pattern).wrapping_offset((i) as isize))) as *mut msm_freq_step_pattern));
                        {
                            j = (0 as i32);
                            let mut __kf_first_7: bool = true;
                            '__kf_loop_7: loop {
                                if __kf_first_7 { __kf_first_7 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                if !(((((j) as u32)) < (((*((*(freq_step_list)).freq_pattern).wrapping_offset((i) as isize))).length))) { break '__kf_loop_7; }
                                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]:  %d\n\0".as_ptr()) as *const u8), (*(((*((*(freq_step_list)).freq_pattern).wrapping_offset((i) as isize))).freq_stepping_seq).wrapping_offset((j) as isize)));
                            }
                        }
                    }
                }
            } // label: error_free_frame_interval
            kfree(((freq_interval_arr32) as *const core::ffi::c_void));
        } // label: error_free
        kfree(((freq_patterrn_arr32) as *const core::ffi::c_void));
    } // label: error
    return rc;
    0 as i32
}

// source line 1924
unsafe extern "C" fn dsi_panel_parse_vrr_caps(mut panel: *mut dsi_panel, mut of_node: *mut device_node) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut utils: *mut dsi_parser_utils = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_utils);
    '__lbl_error: {
        rc = (0 as i32);
        utils = (((&raw mut (*(panel)).utils)) as *mut dsi_parser_utils);
        ((*(panel)).vrr_caps).vrr_support = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,vrr-enable\0".as_ptr()) as *const u8));
        if (!(((*(panel)).vrr_caps).vrr_support)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: VRR feature not enabled\n\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        ((*(panel)).vrr_caps).arp_support = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,arp-enable\0".as_ptr()) as *const u8));
        ((*(panel)).vrr_caps).video_psr_support = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,video-psr-enable\0".as_ptr()) as *const u8));
        if (((((((((*(panel)).vrr_caps).arp_support) as i32)) != 0) || ((((((*(panel)).vrr_caps).video_psr_support) as i32)) != 0))) && ((((!(((*(panel)).qsync_caps).qsync_support))) || ((!((((*(panel)).qsync_caps).qsync_min_fps) != 0)))))) {
            rc = ((22 as i32)).wrapping_neg();
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: ARP/Video PSR can't be supported without qsync\n\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        if (((((((((((*(panel)).vrr_caps).arp_support) as i32)) != 0) || ((((((*(panel)).vrr_caps).video_psr_support) as i32)) != 0))) && ((((((*(panel)).dfps_caps).dfps_support) as i32)) != 0))) && ((!(((*(panel)).vrr_caps).video_mrr_support)))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: disabling dfps as it can't be supported with ARP/Video PSR\n\0".as_ptr()) as *const u8));
            ((*(panel)).dfps_caps).dfps_support = ((0 as i32)) != 0;
        }
        if (((((((((*(panel)).vrr_caps).arp_support) as i32)) != 0) || ((((((*(panel)).vrr_caps).video_psr_support) as i32)) != 0))) && (((((*(panel)).panel_mode_switch_enabled) as i32)) != 0)) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: disabling poms as it can't be supported with ARP/Video PSR\n\0".as_ptr()) as *const u8));
            (*(panel)).panel_mode_switch_enabled = ((0 as i32)) != 0;
        }
    } // label: error
    if ((rc) < ((0 as i32))) {
        ((*(panel)).vrr_caps).arp_support = ((0 as i32)) != 0;
        ((*(panel)).vrr_caps).video_psr_support = ((0 as i32)) != 0;
    }
    return rc;
    0 as i32
}

// source line 1971
unsafe extern "C" fn dsi_panel_parse_dyn_clk_list(mut mode: *mut dsi_display_mode, mut utils: *mut dsi_parser_utils, mut r#type: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut bit_clk_list: *mut msm_dyn_clk_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_dyn_clk_list);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_error: {
        rc = (0 as i32);
        if (((!(!(mode).is_null()))) || ((!(!((*(mode)).priv_info).is_null())))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid arguments\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        bit_clk_list = (((&raw mut (*((*(mode)).priv_info)).bit_clk_list)) as *mut msm_dyn_clk_list);
        (*(bit_clk_list)).count = (((((*(utils)).count_u32_elems).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,dsi-dyn-clk-list\0".as_ptr()) as *const u8))) as u32);
        if (((((*(bit_clk_list)).count) < ((((1 as i32)) as u32)))) || ((((*(bit_clk_list)).count) > ((((100 as i32)) as u32))))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid number of bit clock values, must be between 1 and 100\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        (*(bit_clk_list)).rates = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof((((*(bit_clk_list)).count) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof((((*(bit_clk_list)).count) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u32);
        if (!(!((*(bit_clk_list)).rates).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to allocate space for bit clock list\n\0".as_ptr()) as *const u8));
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        (*(bit_clk_list)).front_porches = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kmalloc_array_noprof((((*(bit_clk_list)).count) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kmalloc_array_noprof((((*(bit_clk_list)).count) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut u32);
        if (!(!((*(bit_clk_list)).front_porches).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to allocate space for front porch list\n\0".as_ptr()) as *const u8));
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        (*(bit_clk_list)).pixel_clks_khz = (({ { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = _kmalloc_array_noprof((((*(bit_clk_list)).count) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__3 = _kmalloc_array_noprof((((*(bit_clk_list)).count) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__3 } }) as *mut u32);
        if (!(!((*(bit_clk_list)).pixel_clks_khz).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to allocate space for pclk list\n\0".as_ptr()) as *const u8));
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        rc = (((*(utils)).read_u32_array).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,dsi-dyn-clk-list\0".as_ptr()) as *const u8), (*(bit_clk_list)).rates, (((*(bit_clk_list)).count) as u64));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to parse supported bit clk list values, rc=%d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_error;
        }
        if ((r#type) == ((((3 as i32)) as u32))) {
            rc = (((*(utils)).read_u32_array).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,dsi-dyn-clk-hfp-list\0".as_ptr()) as *const u8), (*(bit_clk_list)).front_porches, (((*(bit_clk_list)).count) as u64));
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to parse hfp list values, rc = %d\n\0".as_ptr()) as *const u8), rc);
                break '__lbl_error;
            }
        }
        if ((r#type) == ((((4 as i32)) as u32))) {
            rc = (((*(utils)).read_u32_array).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,dsi-dyn-clk-vfp-list\0".as_ptr()) as *const u8), (*(bit_clk_list)).front_porches, (((*(bit_clk_list)).count) as u64));
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to parse vfp list values, rc = %d\n\0".as_ptr()) as *const u8), rc);
                break '__lbl_error;
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(bit_clk_list)).count))) { break '__kf_loop_1; }
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: bit clk rate[%d]:%d, front porch[%d]:%d\n\0".as_ptr()) as *const u8), i, (*((*(bit_clk_list)).rates).wrapping_offset((i) as isize)), i, (*((*(bit_clk_list)).front_porches).wrapping_offset((i) as isize)));
            }
        }
        return (0 as i32);
    } // label: error
    (*(bit_clk_list)).count = (0 as u32);
    kfree((((*(bit_clk_list)).rates) as *const core::ffi::c_void));
    kfree((((*(bit_clk_list)).front_porches) as *const core::ffi::c_void));
    kfree((((*(bit_clk_list)).pixel_clks_khz) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 2051
unsafe extern "C" fn dsi_panel_parse_dyn_clk_caps(mut panel: *mut dsi_panel) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut supported: bool = ((0 as i32)) != 0;
    let mut dyn_clk_caps: *mut dsi_dyn_clk_caps = (((&raw mut (*(panel)).dyn_clk_caps)) as *mut dsi_dyn_clk_caps);
    let mut utils: *mut dsi_parser_utils = (((&raw mut (*(panel)).utils)) as *mut dsi_parser_utils);
    let mut r#type: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    supported = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,dsi-dyn-clk-enable\0".as_ptr()) as *const u8));
    if (!(supported)) {
        (*(dyn_clk_caps)).dyn_clk_support = ((0 as i32)) != 0;
        return rc;
    }
    (*(dyn_clk_caps)).dyn_clk_support = ((1 as i32)) != 0;
    r#type = (((((*(utils)).get_property).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,dsi-dyn-clk-type\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) as *const u8);
    if (!(!(r#type).is_null())) {
        (*(dyn_clk_caps)).r#type = (0 as u32);
        (*(dyn_clk_caps)).maintain_const_fps = ((0 as i32)) != 0;
        return (0 as i32);
    }
    if (!((strcmp(r#type, ((b"constant-fps-adjust-hfp\0".as_ptr()) as *const u8))) != 0)) {
        (*(dyn_clk_caps)).r#type = (((1 as i32)) as u32);
        (*(dyn_clk_caps)).maintain_const_fps = ((1 as i32)) != 0;
    } else {
        if (!((strcmp(r#type, ((b"constant-fps-adjust-vfp\0".as_ptr()) as *const u8))) != 0)) {
            (*(dyn_clk_caps)).r#type = (((2 as i32)) as u32);
            (*(dyn_clk_caps)).maintain_const_fps = ((1 as i32)) != 0;
        } else {
            if (!((strcmp(r#type, ((b"adjust-hfp\0".as_ptr()) as *const u8))) != 0)) {
                (*(dyn_clk_caps)).r#type = (((3 as i32)) as u32);
                (*(dyn_clk_caps)).maintain_const_fps = ((1 as i32)) != 0;
            } else {
                if (!((strcmp(r#type, ((b"adjust-vfp\0".as_ptr()) as *const u8))) != 0)) {
                    (*(dyn_clk_caps)).r#type = (((4 as i32)) as u32);
                    (*(dyn_clk_caps)).maintain_const_fps = ((1 as i32)) != 0;
                } else {
                    (*(dyn_clk_caps)).r#type = (0 as u32);
                    (*(dyn_clk_caps)).maintain_const_fps = ((0 as i32)) != 0;
                }
            }
        }
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: Dynamic clock type is [%s]\n\0".as_ptr()) as *const u8), r#type);
    return (0 as i32);
}

// source line 2095
unsafe extern "C" fn dsi_panel_parse_dfps_caps(mut panel: *mut dsi_panel) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut supported: bool = false;
    let mut dfps_caps: *mut dsi_dfps_capabilities = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_dfps_capabilities);
    let mut utils: *mut dsi_parser_utils = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_utils);
    let mut name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut r#type: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut i: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_error: {
        rc = (0 as i32);
        supported = ((0 as i32)) != 0;
        dfps_caps = (((&raw mut (*(panel)).dfps_caps)) as *mut dsi_dfps_capabilities);
        utils = (((&raw mut (*(panel)).utils)) as *mut dsi_parser_utils);
        name = (*(panel)).name;
        supported = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-pan-enable-dynamic-fps\0".as_ptr()) as *const u8));
        if (!(supported)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%s] DFPS is not supported\n\0".as_ptr()) as *const u8), name);
            (*(dfps_caps)).dfps_support = ((0 as i32)) != 0;
            return rc;
        }
        r#type = (((((*(utils)).get_property).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-pan-fps-update\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) as *const u8);
        if (!(!(r#type).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] dfps type not defined\n\0".as_ptr()) as *const u8), name);
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        } else {
            if (!((strcmp(r#type, ((b"dfps_suspend_resume_mode\0".as_ptr()) as *const u8))) != 0)) {
                (*(dfps_caps)).r#type = (((1 as i32)) as u32);
            } else {
                if (!((strcmp(r#type, ((b"dfps_immediate_clk_mode\0".as_ptr()) as *const u8))) != 0)) {
                    (*(dfps_caps)).r#type = (((2 as i32)) as u32);
                } else {
                    if (!((strcmp(r#type, ((b"dfps_immediate_porch_mode_hfp\0".as_ptr()) as *const u8))) != 0)) {
                        (*(dfps_caps)).r#type = (((3 as i32)) as u32);
                    } else {
                        if (!((strcmp(r#type, ((b"dfps_immediate_porch_mode_vfp\0".as_ptr()) as *const u8))) != 0)) {
                            (*(dfps_caps)).r#type = (((4 as i32)) as u32);
                        } else {
                            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] dfps type is not recognized\n\0".as_ptr()) as *const u8), name);
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_error;
                        }
                    }
                }
            }
        }
        (*(dfps_caps)).dfps_list_len = (((((*(utils)).count_u32_elems).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,dsi-supported-dfps-list\0".as_ptr()) as *const u8))) as u32);
        if (((*(dfps_caps)).dfps_list_len) < ((((1 as i32)) as u32))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] dfps refresh list not present\n\0".as_ptr()) as *const u8), name);
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        (*(dfps_caps)).dfps_list = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof((((*(dfps_caps)).dfps_list_len) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof((((*(dfps_caps)).dfps_list_len) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u32);
        if (!(!((*(dfps_caps)).dfps_list).is_null())) {
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        rc = (((*(utils)).read_u32_array).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,dsi-supported-dfps-list\0".as_ptr()) as *const u8), (*(dfps_caps)).dfps_list, (((*(dfps_caps)).dfps_list_len) as u64));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] dfps refresh rate list parse failed\n\0".as_ptr()) as *const u8), name);
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        (*(dfps_caps)).dfps_support = ((1 as i32)) != 0;
        (*(dfps_caps)).max_refresh_rate = (*((*(dfps_caps)).dfps_list).wrapping_offset(((0 as i32)) as isize));
        (*(dfps_caps)).min_refresh_rate = (*((*(dfps_caps)).dfps_list).wrapping_offset(((0 as i32)) as isize));
        {
            i = (((1 as i32)) as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(dfps_caps)).dfps_list_len))) { break '__kf_loop_1; }
                if (((*((*(dfps_caps)).dfps_list).wrapping_offset((i) as isize))) < ((*(dfps_caps)).min_refresh_rate)) {
                    (*(dfps_caps)).min_refresh_rate = (*((*(dfps_caps)).dfps_list).wrapping_offset((i) as isize));
                } else {
                    if (((*((*(dfps_caps)).dfps_list).wrapping_offset((i) as isize))) > ((*(dfps_caps)).max_refresh_rate)) {
                        (*(dfps_caps)).max_refresh_rate = (*((*(dfps_caps)).dfps_list).wrapping_offset((i) as isize));
                    }
                }
            }
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 2175
unsafe extern "C" fn dsi_panel_parse_video_host_config(mut cfg: *mut dsi_video_engine_cfg, mut utils: *mut dsi_parser_utils, mut name: *const u8) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut traffic_mode: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut vc_id: u32 = 0 as u32;
    let mut val: u32 = 0 as u32;
    '__lbl_error: {
        rc = (0 as i32);
        vc_id = (0 as u32);
        val = (0 as u32);
        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-h-sync-pulse\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
        if (rc) != 0 {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%s] fallback to default h-sync-pulse\n\0".as_ptr()) as *const u8), name);
            (*(cfg)).pulse_mode_hsa_he = ((0 as i32)) != 0;
        } else {
            if ((val) == ((((1 as i32)) as u32))) {
                (*(cfg)).pulse_mode_hsa_he = ((1 as i32)) != 0;
            } else {
                if ((val) == ((0 as u32))) {
                    (*(cfg)).pulse_mode_hsa_he = ((0 as i32)) != 0;
                } else {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] Unrecognized value for mdss-dsi-h-sync-pulse\n\0".as_ptr()) as *const u8), name);
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_error;
                }
            }
        }
        (*(cfg)).hfp_lp11_en = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-hfp-power-mode\0".as_ptr()) as *const u8));
        (*(cfg)).hbp_lp11_en = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-hbp-power-mode\0".as_ptr()) as *const u8));
        (*(cfg)).hsa_lp11_en = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-hsa-power-mode\0".as_ptr()) as *const u8));
        (*(cfg)).last_line_interleave_en = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-last-line-interleave\0".as_ptr()) as *const u8));
        (*(cfg)).eof_bllp_lp11_en = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-bllp-eof-power-mode\0".as_ptr()) as *const u8));
        (*(cfg)).bllp_lp11_en = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-bllp-power-mode\0".as_ptr()) as *const u8));
        traffic_mode = (((((*(utils)).get_property).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-traffic-mode\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) as *const u8);
        if (!(!(traffic_mode).is_null())) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%s] Falling back to default traffic mode\n\0".as_ptr()) as *const u8), name);
            (*(cfg)).traffic_mode = (0 as u32);
        } else {
            if (!((strcmp(traffic_mode, ((b"non_burst_sync_pulse\0".as_ptr()) as *const u8))) != 0)) {
                (*(cfg)).traffic_mode = (0 as u32);
            } else {
                if (!((strcmp(traffic_mode, ((b"non_burst_sync_event\0".as_ptr()) as *const u8))) != 0)) {
                    (*(cfg)).traffic_mode = (((1 as i32)) as u32);
                } else {
                    if (!((strcmp(traffic_mode, ((b"burst_mode\0".as_ptr()) as *const u8))) != 0)) {
                        (*(cfg)).traffic_mode = (((2 as i32)) as u32);
                    } else {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] Unrecognized traffic mode-%s\n\0".as_ptr()) as *const u8), name, traffic_mode);
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_error;
                    }
                }
            }
        }
        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-virtual-channel-id\0".as_ptr()) as *const u8), (((&raw mut (vc_id))) as *mut u32));
        if (rc) != 0 {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%s] Fallback to default vc id\n\0".as_ptr()) as *const u8), name);
            (*(cfg)).vc_id = (0 as u32);
        } else {
            (*(cfg)).vc_id = vc_id;
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 2249
unsafe extern "C" fn dsi_panel_parse_cmd_host_config(mut cfg: *mut dsi_cmd_engine_cfg, mut utils: *mut dsi_parser_utils, mut name: *const u8) -> i32 {
    let mut val: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        val = (0 as u32);
        rc = (0 as i32);
        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-wr-mem-start\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
        if (rc) != 0 {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%s] Fallback to default wr-mem-start\n\0".as_ptr()) as *const u8), name);
            (*(cfg)).wr_mem_start = (((44 as i32)) as u32);
        } else {
            (*(cfg)).wr_mem_start = val;
        }
        val = (0 as u32);
        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-wr-mem-continue\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
        if (rc) != 0 {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%s] Fallback to default wr-mem-continue\n\0".as_ptr()) as *const u8), name);
            (*(cfg)).wr_mem_continue = (((60 as i32)) as u32);
        } else {
            (*(cfg)).wr_mem_continue = val;
        }
        (*(cfg)).max_cmd_packets_interleave = (0 as u32);
        val = (0 as u32);
        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-te-dcs-command\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
        if (rc) != 0 {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%s] fallback to default te-dcs-cmd\n\0".as_ptr()) as *const u8), name);
            (*(cfg)).insert_dcs_command = ((1 as i32)) != 0;
        } else {
            if ((val) == ((((1 as i32)) as u32))) {
                (*(cfg)).insert_dcs_command = ((1 as i32)) != 0;
            } else {
                if ((val) == ((0 as u32))) {
                    (*(cfg)).insert_dcs_command = ((0 as i32)) != 0;
                } else {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] Unrecognized value for mdss-dsi-te-dcs-command\n\0".as_ptr()) as *const u8), name);
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_error;
                }
            }
        }
        (*(cfg)).mdp_idle_ctrl_en = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-mdp-idle-ctrl-en\0".as_ptr()) as *const u8));
        if (*(cfg)).mdp_idle_ctrl_en {
            val = (0 as u32);
            rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-mdp-idle-ctrl-len\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
            if (rc) != 0 {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%s] mdp idle ctrl len is not defined\n\0".as_ptr()) as *const u8), name);
                (*(cfg)).mdp_idle_ctrl_len = (0 as u32);
                (*(cfg)).mdp_idle_ctrl_en = ((0 as i32)) != 0;
                rc = (0 as i32);
            } else {
                (*(cfg)).mdp_idle_ctrl_len = val;
            }
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 2313
unsafe extern "C" fn dsi_panel_parse_panel_mode(mut panel: *mut dsi_panel) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut utils: *mut dsi_parser_utils = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_utils);
    let mut panel_mode_switch_enabled: bool = false;
    let mut panel_mode: u32 = 0 as u32;
    let mut mode: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    '__lbl_error: {
        rc = (0 as i32);
        utils = (((&raw mut (*(panel)).utils)) as *mut dsi_parser_utils);
        mode = (((((*(utils)).get_property).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-panel-type\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) as *const u8);
        if (!(!(mode).is_null())) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%s] Fallback to default panel mode\n\0".as_ptr()) as *const u8), (*(panel)).name);
            panel_mode = (((1 as i32)) as u32);
        } else {
            if (!((strcmp(mode, ((b"dsi_video_mode\0".as_ptr()) as *const u8))) != 0)) {
                panel_mode = (((1 as i32)) as u32);
            } else {
                if (!((strcmp(mode, ((b"dsi_cmd_mode\0".as_ptr()) as *const u8))) != 0)) {
                    panel_mode = (((2 as i32)) as u32);
                } else {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] Unrecognized panel type-%s\n\0".as_ptr()) as *const u8), (*(panel)).name, mode);
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_error;
                }
            }
        }
        panel_mode_switch_enabled = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-panel-mode-switch\0".as_ptr()) as *const u8));
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s: panel operating mode switch feature %s\n\0".as_ptr()) as *const u8), ((b"dsi_panel_parse_panel_mode\0".as_ptr()) as *const u8), (if (((panel_mode_switch_enabled) as i32)) != 0 { ((b"enabled\0".as_ptr()) as *mut u8) } else { ((b"disabled\0".as_ptr()) as *mut u8) }));
        if ((((panel_mode) == ((((1 as i32)) as u32)))) || ((((panel_mode_switch_enabled) as i32)) != 0)) {
            rc = dsi_panel_parse_video_host_config((((&raw mut (*(panel)).video_config)) as *mut dsi_video_engine_cfg), utils, (*(panel)).name);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] Failed to parse video host cfg, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
                break '__lbl_error;
            }
        }
        if ((((panel_mode) == ((((2 as i32)) as u32)))) || ((((panel_mode_switch_enabled) as i32)) != 0)) {
            rc = dsi_panel_parse_cmd_host_config((((&raw mut (*(panel)).cmd_config)) as *mut dsi_cmd_engine_cfg), utils, (*(panel)).name);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] Failed to parse cmd host config, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
                break '__lbl_error;
            }
        }
        (*(panel)).poms_align_vsync = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,poms-align-panel-vsync\0".as_ptr()) as *const u8));
        (*(panel)).panel_mode = panel_mode;
        (*(panel)).panel_mode_switch_enabled = panel_mode_switch_enabled;
        (*(panel)).panel_ack_disabled = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,panel-ack-disabled\0".as_ptr()) as *const u8));
    } // label: error
    return rc;
    0 as i32
}

// source line 2375
unsafe extern "C" fn dsi_panel_parse_phy_props(mut panel: *mut dsi_panel) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut val: u32 = 0 as u32;
    let mut str: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut props: *mut dsi_panel_phy_props = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_panel_phy_props);
    let mut utils: *mut dsi_parser_utils = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_utils);
    let mut name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    '__lbl_error: {
        rc = (0 as i32);
        val = (0 as u32);
        props = (((&raw mut (*(panel)).phy_props)) as *mut dsi_panel_phy_props);
        utils = (((&raw mut (*(panel)).utils)) as *mut dsi_parser_utils);
        name = (*(panel)).name;
        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-pan-physical-width-dimension\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
        if (rc) != 0 {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%s] Physical panel width is not defined\n\0".as_ptr()) as *const u8), name);
            (*(props)).panel_width_mm = (0 as u32);
            rc = (0 as i32);
        } else {
            (*(props)).panel_width_mm = val;
        }
        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-pan-physical-height-dimension\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
        if (rc) != 0 {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%s] Physical panel height is not defined\n\0".as_ptr()) as *const u8), name);
            (*(props)).panel_height_mm = (0 as u32);
            rc = (0 as i32);
        } else {
            (*(props)).panel_height_mm = val;
        }
        str = (((((*(utils)).get_property).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-panel-orientation\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) as *const u8);
        if (!(!(str).is_null())) {
            (*(props)).rotation = (0 as u32);
        } else {
            if (!((strcmp(str, ((b"180\0".as_ptr()) as *const u8))) != 0)) {
                (*(props)).rotation = (((1 as i32)) as u32);
            } else {
                if (!((strcmp(str, ((b"hflip\0".as_ptr()) as *const u8))) != 0)) {
                    (*(props)).rotation = (((2 as i32)) as u32);
                } else {
                    if (!((strcmp(str, ((b"vflip\0".as_ptr()) as *const u8))) != 0)) {
                        (*(props)).rotation = (((3 as i32)) as u32);
                    } else {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] Unrecognized panel rotation-%s\n\0".as_ptr()) as *const u8), name, str);
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_error;
                    }
                }
            }
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 2762
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_get_cmd_pkt_count(mut data: *const u8, mut length: u32, mut cnt: *mut u32) -> i32 {
    let mut cmd_set_min_size: u32 = (((7 as i32)) as u32);
    let mut count: u32 = (0 as u32);
    let mut packet_length: u32 = 0 as u32;
    let mut tmp: u32 = 0 as u32;
    '__kf_loop_1: while ((length) >= (cmd_set_min_size)) {
        packet_length = cmd_set_min_size;
        tmp = (((((((((*(data).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))) | ((((*(data).wrapping_offset(((6 as i32)) as isize))) as i32)))) as u32);
        { let __old = packet_length; let __nv = __old.wrapping_add(tmp); packet_length = __nv; __nv };
        if ((packet_length) > (length)) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: format error\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        { let __old = length; let __nv = __old.wrapping_sub(packet_length); length = __nv; __nv };
        { let __old = data; let __nv = __old.wrapping_offset((packet_length) as isize); data = __nv; __nv };
        { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
    }
    (*(cnt)) = count;
    return (0 as i32);
}

// source line 2786
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_create_cmd_packets(mut data: *const u8, mut length: u32, mut count: u32, mut cmd: *mut dsi_cmd_desc) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut payload: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut size: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_error_free_payloads: {
        rc = (0 as i32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (count))) { break '__kf_loop_1; }
                (((*(cmd).wrapping_offset((i) as isize))).msg).r#type = (*(data).wrapping_offset(((0 as i32)) as isize));
                (((*(cmd).wrapping_offset((i) as isize))).msg).channel = (*(data).wrapping_offset(((2 as i32)) as isize));
                { let __lp = ((&raw mut (((*(cmd).wrapping_offset((i) as isize))).msg).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((*(data).wrapping_offset(((3 as i32)) as isize))) as i32)) as u16))); *__lp = __nv; __nv };
                ((*(cmd).wrapping_offset((i) as isize))).ctrl = (0 as u32);
                ((*(cmd).wrapping_offset((i) as isize))).post_wait_ms = (((*(data).wrapping_offset(((4 as i32)) as isize))) as u32);
                (((*(cmd).wrapping_offset((i) as isize))).msg).tx_len = (((((((((*(data).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))) | ((((*(data).wrapping_offset(((6 as i32)) as isize))) as i32)))) as u64);
                if ((((((((*(cmd).wrapping_offset((i) as isize))).msg).flags) as u64)) & ((64 as u64)))) != 0 {
                    ((*(cmd).wrapping_offset((i) as isize))).last_command = ((0 as i32)) != 0;
                } else {
                    ((*(cmd).wrapping_offset((i) as isize))).last_command = ((1 as i32)) != 0;
                }
                size = (((((*(cmd).wrapping_offset((i) as isize))).msg).tx_len) as u32);
                payload = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
                if (!(!(payload).is_null())) {
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_error_free_payloads;
                }
                {
                    j = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as u64)) < ((((*(cmd).wrapping_offset((i) as isize))).msg).tx_len))) { break '__kf_loop_2; }
                        (*(payload).wrapping_offset((j) as isize)) = (*(data).wrapping_offset(((((7 as i32)).wrapping_add(j))) as isize));
                    }
                }
                (((*(cmd).wrapping_offset((i) as isize))).msg).tx_buf = ((payload) as *const core::ffi::c_void);
                { let __old = data; let __nv = __old.wrapping_offset(((((((7 as i32)) as u64)).wrapping_add((((*(cmd).wrapping_offset((i) as isize))).msg).tx_len))) as isize); data = __nv; __nv };
            }
        }
        return rc;
    } // label: error_free_payloads
    {
        i = ((i).wrapping_sub((1 as i32)));
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
            if !(((i) >= ((0 as i32)))) { break '__kf_loop_3; }
            { let __old = cmd; let __nv = (__old).wrapping_offset(-1); cmd = __nv; __old };
            kfree(((*(cmd)).msg).tx_buf);
        }
    }
    return rc;
    0 as i32
}

// source line 2835
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_destroy_cmd_packets(mut set: *mut dsi_panel_cmd_set) {
    let mut i: u32 = (0 as u32);
    let mut cmd: *mut dsi_cmd_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_cmd_desc);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(set)).count))) { break '__kf_loop_1; }
            cmd = (((((*(set)).cmds).wrapping_offset((i) as isize))) as *mut dsi_cmd_desc);
            kfree(((*(cmd)).msg).tx_buf);
        }
    }
}

// source line 2846
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_dealloc_cmd_packets(mut set: *mut dsi_panel_cmd_set) {
    if !((*(set)).cmds).is_null() {
        kfree((((*(set)).cmds) as *const core::ffi::c_void));
    }
}

// source line 2856
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_alloc_cmd_packets(mut cmd: *mut dsi_panel_cmd_set, mut packet_count: u32) -> i32 {
    let mut size: u32 = ((((((packet_count) as u64)).wrapping_mul((64u64)))) as u32);
    (*(cmd)).cmds = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut dsi_cmd_desc);
    if (!(!((*(cmd)).cmds).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(cmd)).count = packet_count;
    return (0 as i32);
}

// source line 2871
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_parse_cmd_sets_sub(mut cmd: *mut dsi_panel_cmd_set, mut r#type: u32, mut utils: *mut dsi_parser_utils) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut length: u32 = 0 as u32;
    let mut data: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut state: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut packet_count: u32 = 0 as u32;
    '__lbl_error: {
        '__lbl_error_free_mem: {
            rc = (0 as i32);
            length = (0 as u32);
            packet_count = (0 as u32);
            data = (((((*(utils)).get_property).unwrap_unchecked())((((*(utils)).data) as *const device_node), (*((((&raw mut (cmd_set_prop_map))) as *mut *const u8)).wrapping_offset((r#type) as isize)), (((((&raw mut (length))) as *mut u32)) as *mut i32))) as *const u8);
            if (!(!(data).is_null())) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s commands not defined\n\0".as_ptr()) as *const u8), (*((((&raw mut (cmd_set_prop_map))) as *mut *const u8)).wrapping_offset((r#type) as isize)));
                rc = ((524 as i32)).wrapping_neg();
                break '__lbl_error;
            }
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: type=%d, name=%s, length=%d\n\0".as_ptr()) as *const u8), r#type, (*((((&raw mut (cmd_set_prop_map))) as *mut *const u8)).wrapping_offset((r#type) as isize)), length);
            print_hex_dump_debug(((b"\0".as_ptr()) as *const u8), (0 as i32), (8 as i32), (1 as i32), ((data) as *const core::ffi::c_void), ((length) as u64), ((0 as i32)) != 0);
            rc = dsi_panel_get_cmd_pkt_count(data, length, (((&raw mut (packet_count))) as *mut u32));
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: commands failed, rc=%d\n\0".as_ptr()) as *const u8), rc);
                break '__lbl_error;
            }
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%s] packet-count=%d, %d\n\0".as_ptr()) as *const u8), (*((((&raw mut (cmd_set_prop_map))) as *mut *const u8)).wrapping_offset((r#type) as isize)), packet_count, length);
            rc = dsi_panel_alloc_cmd_packets(cmd, packet_count);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to allocate cmd packets, rc=%d\n\0".as_ptr()) as *const u8), rc);
                break '__lbl_error;
            }
            rc = dsi_panel_create_cmd_packets(data, length, packet_count, (*(cmd)).cmds);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to create cmd packets, rc=%d\n\0".as_ptr()) as *const u8), rc);
                break '__lbl_error_free_mem;
            }
            state = (((((*(utils)).get_property).unwrap_unchecked())((((*(utils)).data) as *const device_node), (*((((&raw mut (cmd_set_state_map))) as *mut *const u8)).wrapping_offset((r#type) as isize)), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) as *const u8);
            if (((!(!(state).is_null()))) || ((!((strcmp(state, ((b"dsi_lp_mode\0".as_ptr()) as *const u8))) != 0)))) {
                (*(cmd)).state = (0 as u32);
            } else {
                if (!((strcmp(state, ((b"dsi_hs_mode\0".as_ptr()) as *const u8))) != 0)) {
                    (*(cmd)).state = (((1 as i32)) as u32);
                } else {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] command state unrecognized-%s\n\0".as_ptr()) as *const u8), (*((((&raw mut (cmd_set_state_map))) as *mut *const u8)).wrapping_offset((r#type) as isize)), state);
                    break '__lbl_error_free_mem;
                }
            }
            return rc;
        } // label: error_free_mem
        kfree((((*(cmd)).cmds) as *const core::ffi::c_void));
        (*(cmd)).cmds = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_cmd_desc);
    } // label: error
    return rc;
    0 as i32
}

// source line 2937
unsafe extern "C" fn dsi_panel_parse_cmd_sets(mut priv_info: *mut dsi_display_mode_priv_info, mut utils: *mut dsi_parser_utils) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut set: *mut dsi_panel_cmd_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_panel_cmd_set);
    let mut i: u32 = 0 as u32;
    if (!(!(priv_info).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid mode priv info\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((151 as i32)) as u32)))) { break '__kf_loop_1; }
            set = (((((((&raw mut (*(priv_info)).cmd_sets)) as *mut dsi_panel_cmd_set)).wrapping_offset((i) as isize))) as *mut dsi_panel_cmd_set);
            (*(set)).r#type = i;
            (*(set)).count = (0 as u32);
            if ((i) == ((((19 as i32)) as u32))) {
                rc = dsi_panel_alloc_cmd_packets(set, (((1 as i32)) as u32));
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to allocate cmd set %d, rc = %d\n\0".as_ptr()) as *const u8), i, rc);
                }
                (*(set)).state = (0 as u32);
            } else {
                rc = dsi_panel_parse_cmd_sets_sub(set, i, utils);
                if (rc) != 0 {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: failed to parse set %d\n\0".as_ptr()) as *const u8), i);
                }
            }
        }
    }
    rc = (0 as i32);
    return rc;
}

// source line 2972
unsafe extern "C" fn dsi_panel_parse_reset_sequence(mut panel: *mut dsi_panel) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut length: u32 = 0 as u32;
    let mut count: u32 = 0 as u32;
    let mut size: u32 = 0 as u32;
    let mut arr_32: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut arr: *const u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u32);
    let mut utils: *mut dsi_parser_utils = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_utils);
    let mut seq: *mut dsi_reset_seq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_reset_seq);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_error: {
        '__lbl_error_free_arr_32: {
            rc = (0 as i32);
            length = (0 as u32);
            count = (0 as u32);
            size = (0 as u32);
            arr_32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
            utils = (((&raw mut (*(panel)).utils)) as *mut dsi_parser_utils);
            if ((*(panel)).host_config).ext_bridge_mode {
                return (0 as i32);
            }
            arr = (((((*(utils)).get_property).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-reset-sequence\0".as_ptr()) as *const u8), (((((&raw mut (length))) as *mut u32)) as *mut i32))) as *const u32);
            if (!(!(arr).is_null())) {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] dsi-reset-sequence not found\n\0".as_ptr()) as *const u8), (*(panel)).name);
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_error;
            }
            if (((length) & ((((1 as i32)) as u32)))) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] syntax error for dsi-reset-sequence\n\0".as_ptr()) as *const u8), (*(panel)).name);
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_error;
            }
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: RESET SEQ LENGTH = %d\n\0".as_ptr()) as *const u8), length);
            length = (({ let __a: u64 = ((length) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
            size = ((((((length) as u64)).wrapping_mul((4u64)))) as u32);
            arr_32 = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u32);
            if (!(!(arr_32).is_null())) {
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_error;
            }
            rc = (((*(utils)).read_u32_array).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-reset-sequence\0".as_ptr()) as *const u8), arr_32, ((length) as u64));
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] cannot read dso-reset-seqience\n\0".as_ptr()) as *const u8), (*(panel)).name);
                break '__lbl_error_free_arr_32;
            }
            count = { let __a: u32 = length; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            size = ((((((count) as u64)).wrapping_mul((8u64)))) as u32);
            seq = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut dsi_reset_seq);
            if (!(!(seq).is_null())) {
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_error_free_arr_32;
            }
            ((*(panel)).reset_config).sequence = seq;
            ((*(panel)).reset_config).count = count;
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = __old.wrapping_add((2 as i32)); i = __nv; __nv }; }
                    if !(((((i) as u32)) < (length))) { break '__kf_loop_1; }
                    (*(seq)).level = (*(arr_32).wrapping_offset((i) as isize));
                    (*(seq)).sleep_ms = (*(arr_32).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize));
                    { let __old = seq; let __nv = (__old).wrapping_offset(1); seq = __nv; __old };
                }
            }
        } // label: error_free_arr_32
        kfree(((arr_32) as *const core::ffi::c_void));
    } // label: error
    return rc;
    0 as i32
}

// source line 3043
unsafe extern "C" fn dsi_panel_parse_misc_features(mut panel: *mut dsi_panel) -> i32 {
    let mut utils: *mut dsi_parser_utils = (((&raw mut (*(panel)).utils)) as *mut dsi_parser_utils);
    let mut string: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    (*(panel)).ulps_feature_enabled = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,ulps-enabled\0".as_ptr()) as *const u8));
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s: ulps feature %s\n\0".as_ptr()) as *const u8), ((b"dsi_panel_parse_misc_features\0".as_ptr()) as *const u8), (if ((((*(panel)).ulps_feature_enabled) as i32)) != 0 { ((b"enabled\0".as_ptr()) as *mut u8) } else { ((b"disabled\0".as_ptr()) as *mut u8) }));
    (*(panel)).ulps_suspend_enabled = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,suspend-ulps-enabled\0".as_ptr()) as *const u8));
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s: ulps during suspend feature %s\n\0".as_ptr()) as *const u8), ((b"dsi_panel_parse_misc_features\0".as_ptr()) as *const u8), (if ((((*(panel)).ulps_suspend_enabled) as i32)) != 0 { ((b"enabled\0".as_ptr()) as *mut u8) } else { ((b"disabled\0".as_ptr()) as *mut u8) }));
    (*(panel)).te_using_watchdog_timer = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-te-using-wd\0".as_ptr()) as *const u8));
    (*(panel)).sync_broadcast_en = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,cmd-sync-wait-broadcast\0".as_ptr()) as *const u8));
    (*(panel)).lp11_init = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-lp11-init\0".as_ptr()) as *const u8));
    (*(panel)).reset_gpio_always_on = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,platform-reset-gpio-always-on\0".as_ptr()) as *const u8));
    (*(panel)).event_notification_disabled = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,event-notification-disabled\0".as_ptr()) as *const u8));
    (*(panel)).skip_panel_off = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,skip-panel-power-off\0".as_ptr()) as *const u8));
    ((*(panel)).spr_info).enable = ((0 as i32)) != 0;
    ((*(panel)).spr_info).pack_type = (((5 as i32)) as u32);
    rc = (((*(utils)).read_string).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,spr-pack-type\0".as_ptr()) as *const u8), (((&raw mut (string))) as *mut *const u8));
    if (!((rc) != 0)) {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((5 as i32)))) { break '__kf_loop_1; }
                if ((!((*((((&raw mut (msm_spr_pack_type_str))) as *mut *const u8)).wrapping_offset((i) as isize))).is_null()) && ((!((strcmp(string, (*((((&raw mut (msm_spr_pack_type_str))) as *mut *const u8)).wrapping_offset((i) as isize)))) != 0)))) {
                    ((*(panel)).spr_info).enable = ((1 as i32)) != 0;
                    ((*(panel)).spr_info).pack_type = ((i) as u32);
                    break '__kf_loop_1;
                }
            }
        }
    }
    if ((((*(panel)).spr_info).pack_type) == ((((1 as i32)) as u32))) {
        rc = (((*(utils)).read_string).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,spr-pentile-pack-type\0".as_ptr()) as *const u8), (((&raw mut (string))) as *mut *const u8));
        if (!((rc) != 0)) {
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((9 as i32)))) { break '__kf_loop_2; }
                    if ((!((*((((&raw mut (msm_spr_pack_type_mode_str))) as *mut *const u8)).wrapping_offset((i) as isize))).is_null()) && ((!((strcmp(string, (*((((&raw mut (msm_spr_pack_type_mode_str))) as *mut *const u8)).wrapping_offset((i) as isize)))) != 0)))) {
                        ((*(panel)).spr_info).pack_type_mode = ((i) as u32);
                        break '__kf_loop_2;
                    }
                }
            }
        }
    }
    (0 as i32);
    return (0 as i32);
}

// source line 3119
unsafe extern "C" fn dsi_panel_parse_wd_jitter_config(mut priv_info: *mut dsi_display_mode_priv_info, mut utils: *mut dsi_parser_utils, mut jitter: *mut u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut wd_jitter: *mut msm_display_wd_jitter_config = (((&raw mut (*(priv_info)).wd_jitter)) as *mut msm_display_wd_jitter_config);
    let mut ltj: [u32; 2] = { let mut __init: [u32; 2] = core::mem::zeroed();
__init[0] = (0 as u32);
__init[1] = (((1 as i32)) as u32);
__init };
    let mut ltj_time: u32 = (0 as u32);
    let mut max_ltj: u32 = (((10 as i32)) as u32);
    if (!((((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,dsi-wd-jitter-enable\0".as_ptr()) as *const u8)))) {
        (*(priv_info)).panel_jitter_numer = (((2 as i32)) as u32);
        (*(priv_info)).panel_jitter_denom = (((1 as i32)) as u32);
        return (0 as i32);
    }
    rc = (((*(utils)).read_u32_array).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,dsi-wd-ltj-max-jitter\0".as_ptr()) as *const u8), (((&raw mut (ltj))) as *mut u32), (((2 as i32)) as u64));
    { let __old = rc; let __nv = (__old | ((((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,dsi-wd-ltj-time-sec\0".as_ptr()) as *const u8), (((&raw mut (ltj_time))) as *mut u32)))); rc = __nv; __nv };
    if (((((((rc) != 0) || ((!(((*((((&raw mut (ltj))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) != 0))))) || ((!((ltj_time) != 0))))) || ((({ let __a: u32 = (*((((&raw mut (ltj))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)); let __b: u32 = (*((((&raw mut (ltj))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) >= (max_ltj)))) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: No valid long term jitter defined\n\0".as_ptr()) as *const u8));
        (*(priv_info)).panel_jitter_numer = (((2 as i32)) as u32);
        (*(priv_info)).panel_jitter_denom = (((1 as i32)) as u32);
        rc = ((22 as i32)).wrapping_neg();
    } else {
        (*(wd_jitter)).ltj_max_numer = (*((((&raw mut (ltj))) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
        (*(wd_jitter)).ltj_max_denom = (*((((&raw mut (ltj))) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
        (*(wd_jitter)).ltj_time_sec = ltj_time;
        (*(wd_jitter)).jitter_type = (((4 as i32)) as u32);
    }
    if ((((*(jitter).wrapping_offset(((0 as i32)) as isize))) != 0) && (((*(jitter).wrapping_offset(((1 as i32)) as isize))) != 0)) {
        if (({ let __a: u32 = (*(jitter).wrapping_offset(((0 as i32)) as isize)); let __b: u32 = (*(jitter).wrapping_offset(((1 as i32)) as isize)); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) > ((((10 as i32)) as u32))) {
            (*(wd_jitter)).inst_jitter_numer = (((2 as i32)) as u32);
            (*(wd_jitter)).inst_jitter_denom = (((1 as i32)) as u32);
        } else {
            (*(wd_jitter)).inst_jitter_numer = (*(jitter).wrapping_offset(((0 as i32)) as isize));
            (*(wd_jitter)).inst_jitter_denom = (*(jitter).wrapping_offset(((1 as i32)) as isize));
        }
        { let __lp = ((&raw mut (*(wd_jitter)).jitter_type)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
    } else {
        if (rc) != 0 {
            (*(wd_jitter)).inst_jitter_numer = (((2 as i32)) as u32);
            (*(wd_jitter)).inst_jitter_denom = (((1 as i32)) as u32);
            { let __lp = ((&raw mut (*(wd_jitter)).jitter_type)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
        }
    }
    (*(priv_info)).panel_jitter_numer = (if (rc) != 0 { (*(wd_jitter)).inst_jitter_numer } else { (*(wd_jitter)).ltj_max_numer });
    (*(priv_info)).panel_jitter_denom = (if (rc) != 0 { (*(wd_jitter)).inst_jitter_denom } else { (*(wd_jitter)).ltj_max_denom });
    return (0 as i32);
}

// source line 3172
unsafe extern "C" fn dsi_panel_parse_jitter_config(mut mode: *mut dsi_display_mode, mut utils: *mut dsi_parser_utils) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut priv_info: *mut dsi_display_mode_priv_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode_priv_info);
    let mut panel: *mut dsi_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_panel);
    let mut jitter: [u32; 2] = { let mut __init: [u32; 2] = core::mem::zeroed();
__init[0] = (0 as u32);
__init[1] = (0 as u32);
__init };
    let mut jitter_val: u64 = (0 as u64);
    priv_info = (*(mode)).priv_info;
    panel = { {
}
(((((((utils) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((4664 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsi_panel) };
    rc = (((*(utils)).read_u32_array).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-panel-jitter\0".as_ptr()) as *const u8), (((&raw mut (jitter))) as *mut u32), (((2 as i32)) as u64));
    if (rc) != 0 {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: panel jitter not defined rc=%d\n\0".as_ptr()) as *const u8), rc);
    } else {
        jitter_val = (((*((((&raw mut (jitter))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u64);
        jitter_val = div_u64(jitter_val, (*((((&raw mut (jitter))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
    }
    if (*(panel)).te_using_watchdog_timer {
        dsi_panel_parse_wd_jitter_config(priv_info, utils, (((&raw mut (jitter))) as *mut u32));
    } else {
        if (((((rc) != 0) || ((!((jitter_val) != 0))))) || (((jitter_val) > ((((10 as i32)) as u64))))) {
            (*(priv_info)).panel_jitter_numer = (((2 as i32)) as u32);
            (*(priv_info)).panel_jitter_denom = (((1 as i32)) as u32);
        } else {
            (*(priv_info)).panel_jitter_numer = (*((((&raw mut (jitter))) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
            (*(priv_info)).panel_jitter_denom = (*((((&raw mut (jitter))) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
        }
    }
    rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-panel-prefill-lines\0".as_ptr()) as *const u8), (((&raw mut (*(priv_info)).panel_prefill_lines)) as *mut u32));
    if (rc) != 0 {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: panel prefill lines are not defined rc=%d\n\0".as_ptr()) as *const u8), rc);
        (*(priv_info)).panel_prefill_lines = ((((((*(mode)).timing).v_back_porch).wrapping_add(((*(mode)).timing).v_sync_width))).wrapping_add(((*(mode)).timing).v_front_porch));
    } else {
        if (((*(priv_info)).panel_prefill_lines) >= ((((((((*((((&raw mut (*(mode)).timing)) as *mut dsi_mode_info))).v_active).wrapping_add((*((((&raw mut (*(mode)).timing)) as *mut dsi_mode_info))).v_back_porch))).wrapping_add((*((((&raw mut (*(mode)).timing)) as *mut dsi_mode_info))).v_sync_width))).wrapping_add((*((((&raw mut (*(mode)).timing)) as *mut dsi_mode_info))).v_front_porch)))) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: invalid prefill lines config=%d setting to:%d\n\0".as_ptr()) as *const u8), (*(priv_info)).panel_prefill_lines, (25 as i32));
            (*(priv_info)).panel_prefill_lines = (((25 as i32)) as u32);
        }
    }
    return (0 as i32);
}

// source line 3221
unsafe extern "C" fn dsi_panel_parse_power_cfg(mut panel: *mut dsi_panel) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut supply_name: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut hw_country_ver: u32 = 0 as u32;
    '__lbl_error: {
        rc = (0 as i32);
        if ((*(panel)).host_config).ext_bridge_mode {
            return (0 as i32);
        }
        if ((((*(panel)).utils).read_bool).unwrap_unchecked())(((((*(panel)).utils).data) as *const device_node), ((b"mi,panel-supply-different-by-country\0".as_ptr()) as *const u8)) {
            hw_country_ver = get_hw_country_version();
            if (!((strcmp((*(panel)).r#type, ((b"primary\0".as_ptr()) as *const u8))) != 0)) {
                if ((hw_country_ver) == ((0 as u32))) {
                    supply_name = ((b"qcom,panel-supply-entries\0".as_ptr()) as *mut u8);
                } else {
                    supply_name = ((b"qcom,panel-global-supply-entries\0".as_ptr()) as *mut u8);
                }
            } else {
                if ((hw_country_ver) == ((0 as u32))) {
                    supply_name = ((b"qcom,panel-sec-supply-entries\0".as_ptr()) as *mut u8);
                } else {
                    supply_name = ((b"qcom,panel-sec-global-supply-entries\0".as_ptr()) as *mut u8);
                }
            }
        } else {
            if (!((strcmp((*(panel)).r#type, ((b"primary\0".as_ptr()) as *const u8))) != 0)) {
                supply_name = ((b"qcom,panel-supply-entries\0".as_ptr()) as *mut u8);
            } else {
                supply_name = ((b"qcom,panel-sec-supply-entries\0".as_ptr()) as *mut u8);
            }
        }
        rc = dsi_pwr_of_get_vreg_data((((&raw mut (*(panel)).utils)) as *mut dsi_parser_utils), (((&raw mut (*(panel)).power_info)) as *mut dsi_regulator_info), supply_name);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to parse vregs\n\0".as_ptr()) as *const u8), (*(panel)).name);
            break '__lbl_error;
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 3269
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_get_io_resources(mut panel: *mut dsi_panel, mut io_res: *mut msm_io_res) -> i32 {
    let mut utils: *mut dsi_parser_utils = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_utils);
    let mut mem_list: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut reset_gpio: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        utils = (((&raw mut (*(panel)).utils)) as *mut dsi_parser_utils);
        mem_list = (((&raw mut (*(io_res)).mem)) as *mut list_head);
        rc = (0 as i32);
        reset_gpio = (((*(utils)).get_named_gpio).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,platform-reset-gpio\0".as_ptr()) as *const u8), (0 as i32));
        if gpio_is_valid(reset_gpio) {
            rc = msm_dss_get_gpio_io_mem(reset_gpio, mem_list);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to retrieve the reset gpio address\n\0".as_ptr()) as *const u8), (*(panel)).name);
                break '__lbl_end;
            }
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 3291
unsafe extern "C" fn dsi_panel_parse_gpios(mut panel: *mut dsi_panel) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut data: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut utils: *mut dsi_parser_utils = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_utils);
    let mut reset_gpio_name: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut mode_set_gpio_name: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    '__lbl_error: {
        rc = (0 as i32);
        utils = (((&raw mut (*(panel)).utils)) as *mut dsi_parser_utils);
        if (!((strcmp((*(panel)).r#type, ((b"primary\0".as_ptr()) as *const u8))) != 0)) {
            reset_gpio_name = ((b"qcom,platform-reset-gpio\0".as_ptr()) as *mut u8);
            mode_set_gpio_name = ((b"qcom,panel-mode-gpio\0".as_ptr()) as *mut u8);
        } else {
            reset_gpio_name = ((b"qcom,platform-sec-reset-gpio\0".as_ptr()) as *mut u8);
            mode_set_gpio_name = ((b"qcom,panel-sec-mode-gpio\0".as_ptr()) as *mut u8);
        }
        ((*(panel)).reset_config).reset_gpio = (((*(utils)).get_named_gpio).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((reset_gpio_name) as *const u8), (0 as i32));
        if (((!(gpio_is_valid(((*(panel)).reset_config).reset_gpio)))) && ((!(((*(panel)).host_config).ext_bridge_mode)))) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%s] reset gpio not set, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, ((*(panel)).reset_config).reset_gpio);
        }
        ((*(panel)).reset_config).disp_en_gpio = (((*(utils)).get_named_gpio).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,5v-boost-gpio\0".as_ptr()) as *const u8), (0 as i32));
        if (!(gpio_is_valid(((*(panel)).reset_config).disp_en_gpio))) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%s] 5v-boot-gpio is not set, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
            ((*(panel)).reset_config).disp_en_gpio = (((*(utils)).get_named_gpio).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,platform-en-gpio\0".as_ptr()) as *const u8), (0 as i32));
            if (!(gpio_is_valid(((*(panel)).reset_config).disp_en_gpio))) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%s] platform-en-gpio is not set, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
            }
        }
        ((*(panel)).reset_config).lcd_mode_sel_gpio = (((*(utils)).get_named_gpio).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((mode_set_gpio_name) as *const u8), (0 as i32));
        if (!(gpio_is_valid(((*(panel)).reset_config).lcd_mode_sel_gpio))) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: mode gpio not specified\n\0".as_ptr()) as *const u8));
        }
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: mode gpio=%d\n\0".as_ptr()) as *const u8), ((*(panel)).reset_config).lcd_mode_sel_gpio);
        data = (((((*(utils)).get_property).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-mode-sel-gpio-state\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) as *const u8);
        if !(data).is_null() {
            if (!((strcmp(data, ((b"single_port\0".as_ptr()) as *const u8))) != 0)) {
                ((*(panel)).reset_config).mode_sel_state = (((2 as i32)) as u32);
            } else {
                if (!((strcmp(data, ((b"dual_port\0".as_ptr()) as *const u8))) != 0)) {
                    ((*(panel)).reset_config).mode_sel_state = (((1 as i32)) as u32);
                } else {
                    if (!((strcmp(data, ((b"high\0".as_ptr()) as *const u8))) != 0)) {
                        ((*(panel)).reset_config).mode_sel_state = (((3 as i32)) as u32);
                    } else {
                        if (!((strcmp(data, ((b"low\0".as_ptr()) as *const u8))) != 0)) {
                            ((*(panel)).reset_config).mode_sel_state = (((4 as i32)) as u32);
                        }
                    }
                }
            }
        } else {
            ((*(panel)).reset_config).mode_sel_state = (((1 as i32)) as u32);
        }
        rc = dsi_panel_parse_reset_sequence(panel);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to parse reset sequence, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
            break '__lbl_error;
        }
        (*(panel)).panel_test_gpio = (((*(utils)).get_named_gpio).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-panel-test-pin\0".as_ptr()) as *const u8), (0 as i32));
        if (!(gpio_is_valid((*(panel)).panel_test_gpio))) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s:%d panel test gpio not specified\n\0".as_ptr()) as *const u8), ((b"dsi_panel_parse_gpios\0".as_ptr()) as *const u8), (3369 as i32));
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 3375
unsafe extern "C" fn dsi_panel_parse_bl_pwm_config(mut panel: *mut dsi_panel) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut val: u32 = 0 as u32;
    let mut config: *mut dsi_backlight_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_backlight_config);
    let mut utils: *mut dsi_parser_utils = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_utils);
    '__lbl_error: {
        rc = (0 as i32);
        config = (((&raw mut (*(panel)).bl_config)) as *mut dsi_backlight_config);
        utils = (((&raw mut (*(panel)).utils)) as *mut dsi_parser_utils);
        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,bl-pmic-pwm-period-usecs\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: bl-pmic-pwm-period-usecs is not defined, rc=%d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_error;
        }
        (*(config)).pwm_period_usecs = val;
    } // label: error
    return rc;
    0 as i32
}

// source line 3394
unsafe extern "C" fn dsi_panel_parse_bl_config(mut panel: *mut dsi_panel) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut val: u32 = 0 as u32;
    let mut bl_type: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut data: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut state: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut utils: *mut dsi_parser_utils = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_utils);
    let mut bl_name: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    '__lbl_error: {
        rc = (0 as i32);
        val = (0 as u32);
        bl_type = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
        data = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
        state = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
        utils = (((&raw mut (*(panel)).utils)) as *mut dsi_parser_utils);
        bl_name = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        if (!((strcmp((*(panel)).r#type, ((b"primary\0".as_ptr()) as *const u8))) != 0)) {
            bl_name = ((b"qcom,mdss-dsi-bl-pmic-control-type\0".as_ptr()) as *mut u8);
        } else {
            bl_name = ((b"qcom,mdss-dsi-sec-bl-pmic-control-type\0".as_ptr()) as *mut u8);
        }
        bl_type = (((((*(utils)).get_property).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((bl_name) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) as *const u8);
        if (!(!(bl_type).is_null())) {
            ((*(panel)).bl_config).r#type = (((4 as i32)) as u32);
        } else {
            if (!((strcmp(bl_type, ((b"bl_ctrl_pwm\0".as_ptr()) as *const u8))) != 0)) {
                ((*(panel)).bl_config).r#type = (0 as u32);
            } else {
                if (!((strcmp(bl_type, ((b"bl_ctrl_wled\0".as_ptr()) as *const u8))) != 0)) {
                    ((*(panel)).bl_config).r#type = (((1 as i32)) as u32);
                } else {
                    if (!((strcmp(bl_type, ((b"bl_ctrl_dcs\0".as_ptr()) as *const u8))) != 0)) {
                        ((*(panel)).bl_config).r#type = (((2 as i32)) as u32);
                    } else {
                        if (!((strcmp(bl_type, ((b"bl_ctrl_external\0".as_ptr()) as *const u8))) != 0)) {
                            ((*(panel)).bl_config).r#type = (((3 as i32)) as u32);
                        } else {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%s] bl-pmic-control-type unknown-%s\n\0".as_ptr()) as *const u8), (*(panel)).name, bl_type);
                            ((*(panel)).bl_config).r#type = (((4 as i32)) as u32);
                        }
                    }
                }
            }
        }
        data = (((((*(utils)).get_property).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,bl-update-flag\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) as *const u8);
        if (!(!(data).is_null())) {
            ((*(panel)).bl_config).bl_update = (((1 as i32)) as u32);
        } else {
            if (!((strcmp(data, ((b"delay_until_first_frame\0".as_ptr()) as *const u8))) != 0)) {
                ((*(panel)).bl_config).bl_update = (0 as u32);
            } else {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%s] No valid bl-update-flag: %s\n\0".as_ptr()) as *const u8), (*(panel)).name, data);
                ((*(panel)).bl_config).bl_update = (((1 as i32)) as u32);
            }
        }
        ((*(panel)).bl_config).bl_scale = (((1024 as i32)) as u32);
        ((*(panel)).bl_config).bl_scale_sv = (((65535 as i32)) as u32);
        ((*(panel)).bl_config).dimming_min_bl = (0 as u32);
        ((*(panel)).bl_config).dimming_status = (((1 as i32)) as u32);
        ((*(panel)).bl_config).user_disable_notification = ((0 as i32)) != 0;
        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-bl-min-level\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
        if (rc) != 0 {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%s] bl-min-level unspecified, defaulting to zero\n\0".as_ptr()) as *const u8), (*(panel)).name);
            ((*(panel)).bl_config).bl_min_level = (0 as u32);
        } else {
            ((*(panel)).bl_config).bl_min_level = val;
        }
        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-bl-max-level\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
        if (rc) != 0 {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%s] bl-max-level unspecified, defaulting to max level\n\0".as_ptr()) as *const u8), (*(panel)).name);
            ((*(panel)).bl_config).bl_max_level = (((4096 as i32)) as u32);
        } else {
            ((*(panel)).bl_config).bl_max_level = val;
        }
        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-brightness-max-level\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
        if (rc) != 0 {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%s] brigheness-max-level unspecified, defaulting to 255\n\0".as_ptr()) as *const u8), (*(panel)).name);
            ((*(panel)).bl_config).brightness_max_level = (((255 as i32)) as u32);
            rc = (0 as i32);
        } else {
            ((*(panel)).bl_config).brightness_max_level = val;
        }
        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-brightness-init-level\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
        if (rc) != 0 {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%s] brigheness-init-level unspecified, defaulting to 15% max level\n\0".as_ptr()) as *const u8), (*(panel)).name);
            ((*(panel)).bl_config).brightness_init_level = { let __a: u32 = ((((*(panel)).bl_config).brightness_max_level).wrapping_mul((((15 as i32)) as u32))); let __b: u32 = (((100 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        } else {
            ((*(panel)).bl_config).brightness_init_level = val;
        }
        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-bl-ctrl-dcs-subtype\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
        if (rc) != 0 {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%s] bl-ctrl-dcs-subtype, defautling to zero\n\0".as_ptr()) as *const u8), (*(panel)).name);
            ((*(panel)).bl_config).bl_dcs_subtype = (0 as u32);
            rc = (0 as i32);
        } else {
            ((*(panel)).bl_config).bl_dcs_subtype = val;
        }
        ((*(panel)).bl_config).bl_inverted_dbv = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-bl-inverted-dbv\0".as_ptr()) as *const u8));
        state = (((((*(utils)).get_property).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,bl-dsc-cmd-state\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) as *const u8);
        if (((!(!(state).is_null()))) || ((!((strcmp(state, ((b"dsi_hs_mode\0".as_ptr()) as *const u8))) != 0)))) {
            ((*(panel)).bl_config).lp_mode = ((0 as i32)) != 0;
        } else {
            if (!((strcmp(state, ((b"dsi_lp_mode\0".as_ptr()) as *const u8))) != 0)) {
                ((*(panel)).bl_config).lp_mode = ((1 as i32)) != 0;
            } else {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: bl-dsc-cmd-state command state unrecognized-%s\n\0".as_ptr()) as *const u8), state);
            }
        }
        if ((((*(panel)).bl_config).r#type) == ((0 as u32))) {
            rc = dsi_panel_parse_bl_pwm_config(panel);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to parse pwm config, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
                break '__lbl_error;
            }
        }
        ((*(panel)).bl_config).en_gpio = (((*(utils)).get_named_gpio).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,platform-bklight-en-gpio\0".as_ptr()) as *const u8), (0 as i32));
        if (!(gpio_is_valid(((*(panel)).bl_config).en_gpio))) {
            if ((((*(panel)).bl_config).en_gpio) == (((517 as i32)).wrapping_neg())) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%s] failed to get bklt gpio, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
                rc = ((517 as i32)).wrapping_neg();
                break '__lbl_error;
            } else {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%s] failed to get bklt gpio, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
                rc = (0 as i32);
                break '__lbl_error;
            }
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 3537
unsafe extern "C" fn dsi_panel_parse_phy_timing(mut mode: *mut dsi_display_mode, mut utils: *mut dsi_parser_utils) -> i32 {
    let mut data: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut len: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut rc: i32 = (0 as i32);
    let mut priv_info: *mut dsi_display_mode_priv_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode_priv_info);
    let mut pixel_clk_khz: u64 = 0 as u64;
    if (((!(!(mode).is_null()))) || ((!(!((*(mode)).priv_info).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    priv_info = (*(mode)).priv_info;
    data = (((((*(utils)).get_property).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-panel-phy-timings\0".as_ptr()) as *const u8), (((((&raw mut (len))) as *mut u32)) as *mut i32))) as *const u8);
    if (!(!(data).is_null())) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: Unable to read Phy timing settings\n\0".as_ptr()) as *const u8));
    } else {
        (*(priv_info)).phy_timing_val = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((4u64)).wrapping_mul(((len) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((4u64)).wrapping_mul(((len) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u32);
        if (!(!((*(priv_info)).phy_timing_val).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (len))) { break '__kf_loop_1; }
                (*((*(priv_info)).phy_timing_val).wrapping_offset((i) as isize)) = (((*(data).wrapping_offset((i) as isize))) as u32);
            }
        }
        (*(priv_info)).phy_timing_len = len;
    }
    if ((((*(mode)).panel_mode_caps) & ((((1 as i32)) as u32)))) != 0 {
        pixel_clk_khz = ((((dsi_h_total_dce((((&raw mut (*(mode)).timing)) as *mut dsi_mode_info))).wrapping_mul((((((((((*((((&raw mut (*(mode)).timing)) as *mut dsi_mode_info))).v_active).wrapping_add((*((((&raw mut (*(mode)).timing)) as *mut dsi_mode_info))).v_back_porch))).wrapping_add((*((((&raw mut (*(mode)).timing)) as *mut dsi_mode_info))).v_sync_width))).wrapping_add((*((((&raw mut (*(mode)).timing)) as *mut dsi_mode_info))).v_front_porch))) as u64)))).wrapping_mul(((((*(mode)).timing).refresh_rate) as u64)));
        { let mut __base: u32 = (((1000 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = pixel_clk_khz; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
pixel_clk_khz = { let __a: u64 = pixel_clk_khz; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
        (*(mode)).pixel_clk_khz = ((pixel_clk_khz) as u32);
    }
    return rc;
}

// source line 3584
unsafe extern "C" fn dsi_panel_parse_dsc_params(mut panel: *mut dsi_panel, mut mode: *mut dsi_display_mode, mut utils: *mut dsi_parser_utils) -> i32 {
    let mut data: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut intf_width: i32 = 0 as i32;
    let mut compression: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut priv_info: *mut dsi_display_mode_priv_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode_priv_info);
    '__lbl_error: {
        rc = ((22 as i32)).wrapping_neg();
        if (((((!(!(panel).is_null()))) || ((!(!(mode).is_null()))))) || ((!(!((*(mode)).priv_info).is_null())))) {
            return ((22 as i32)).wrapping_neg();
        }
        priv_info = (*(mode)).priv_info;
        (*(priv_info)).dsc_enabled = ((0 as i32)) != 0;
        compression = (((((*(utils)).get_property).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,compression-mode\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) as *const u8);
        if ((!(compression).is_null()) && ((!((strcmp(compression, ((b"dsc\0".as_ptr()) as *const u8))) != 0)))) {
            (*(priv_info)).dsc_enabled = ((1 as i32)) != 0;
        }
        if (!((*(priv_info)).dsc_enabled)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: dsc compression is not enabled for the mode\n\0".as_ptr()) as *const u8));
            return (0 as i32);
        }
        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsc-version\0".as_ptr()) as *const u8), (((&raw mut (data))) as *mut u32));
        if (rc) != 0 {
            (((*(priv_info)).dsc).config).dsc_version_major = (((1 as i32)) as u8);
            (((*(priv_info)).dsc).config).dsc_version_minor = (((1 as i32)) as u8);
            rc = (0 as i32);
        } else {
            (((*(priv_info)).dsc).config).dsc_version_major = ((((((data) >> (((4 as i32)) as u32))) & ((((15 as i32)) as u32)))) as u8);
            (((*(priv_info)).dsc).config).dsc_version_minor = ((((data) & ((((15 as i32)) as u32)))) as u8);
            if (((((((((*(priv_info)).dsc).config).dsc_version_major) as i32)) != ((1 as i32)))) || ((((((((((*(priv_info)).dsc).config).dsc_version_minor) as i32)) != ((1 as i32)))) && ((((((((*(priv_info)).dsc).config).dsc_version_minor) as i32)) != ((2 as i32))))))) {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s:unsupported major:%d minor:%d version\n\0".as_ptr()) as *const u8), ((b"dsi_panel_parse_dsc_params\0".as_ptr()) as *const u8), (((((*(priv_info)).dsc).config).dsc_version_major) as i32), (((((*(priv_info)).dsc).config).dsc_version_minor) as i32));
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_error;
            }
        }
        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsc-scr-version\0".as_ptr()) as *const u8), (((&raw mut (data))) as *mut u32));
        if (rc) != 0 {
            ((*(priv_info)).dsc).scr_rev = (0 as u8);
            rc = (0 as i32);
        } else {
            ((*(priv_info)).dsc).scr_rev = ((((data) & ((((255 as i32)) as u32)))) as u8);
            if ((((((*(priv_info)).dsc).scr_rev) as i32)) > ((1 as i32))) {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: DSC scr version:%d not supported\n\0".as_ptr()) as *const u8), ((b"dsi_panel_parse_dsc_params\0".as_ptr()) as *const u8), ((((*(priv_info)).dsc).scr_rev) as i32));
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_error;
            }
        }
        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsc-slice-height\0".as_ptr()) as *const u8), (((&raw mut (data))) as *mut u32));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to parse qcom,mdss-dsc-slice-height\n\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        (((*(priv_info)).dsc).config).slice_height = ((data) as u16);
        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsc-slice-width\0".as_ptr()) as *const u8), (((&raw mut (data))) as *mut u32));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to parse qcom,mdss-dsc-slice-width\n\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        (((*(priv_info)).dsc).config).slice_width = ((data) as u16);
        intf_width = ((((*(mode)).timing).h_active) as i32);
        if ({ let __a: i32 = intf_width; let __b: i32 = (((((*(priv_info)).dsc).config).slice_width) as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid slice width for the intf width:%d slice width:%d\n\0".as_ptr()) as *const u8), intf_width, (((((*(priv_info)).dsc).config).slice_width) as i32));
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        (((*(priv_info)).dsc).config).pic_width = ((((*(mode)).timing).h_active) as u16);
        (((*(priv_info)).dsc).config).pic_height = ((((*(mode)).timing).v_active) as u16);
        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsc-slice-per-pkt\0".as_ptr()) as *const u8), (((&raw mut (data))) as *mut u32));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to parse qcom,mdss-dsc-slice-per-pkt\n\0".as_ptr()) as *const u8));
            break '__lbl_error;
        } else {
            if (((!((data) != 0))) || (((data) > ((((2 as i32)) as u32))))) {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid dsc slice-per-pkt:%d\n\0".as_ptr()) as *const u8), data);
                break '__lbl_error;
            }
        }
        ((*(priv_info)).dsc).slice_per_pkt = ((data) as i32);
        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsc-bit-per-component\0".as_ptr()) as *const u8), (((&raw mut (data))) as *mut u32));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to parse qcom,mdss-dsc-bit-per-component\n\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        (((*(priv_info)).dsc).config).bits_per_component = ((data) as u8);
        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-pps-delay-ms\0".as_ptr()) as *const u8), (((&raw mut (data))) as *mut u32));
        if (rc) != 0 {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: pps-delay-ms not specified, defaulting to 0\n\0".as_ptr()) as *const u8));
            data = (0 as u32);
        }
        ((*(priv_info)).dsc).pps_delay_ms = data;
        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsc-bit-per-pixel\0".as_ptr()) as *const u8), (((&raw mut (data))) as *mut u32));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to parse qcom,mdss-dsc-bit-per-pixel\n\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        (((*(priv_info)).dsc).config).bits_per_pixel = ((((data) << (((4 as i32)) as u32))) as u16);
        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,src-chroma-format\0".as_ptr()) as *const u8), (((&raw mut (data))) as *mut u32));
        if (rc) != 0 {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: failed to parse qcom,src-chroma-format\n\0".as_ptr()) as *const u8));
            rc = (0 as i32);
            data = (0 as u32);
        } else {
            if ((data) == ((((1 as i32)) as u32))) {
                (((*(priv_info)).dsc).config).native_422 = ((1 as i32)) != 0;
            } else {
                if ((data) == ((((2 as i32)) as u32))) {
                    (((*(priv_info)).dsc).config).native_420 = ((1 as i32)) != 0;
                }
            }
        }
        ((*(priv_info)).dsc).chroma_format = ((data) as i32);
        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,src-color-space\0".as_ptr()) as *const u8), (((&raw mut (data))) as *mut u32));
        if (rc) != 0 {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: failed to parse qcom,src-color-space\n\0".as_ptr()) as *const u8));
            rc = (0 as i32);
            data = (0 as u32);
        }
        ((*(priv_info)).dsc).source_color_space = ((data) as i32);
        (((*(priv_info)).dsc).config).block_pred_enable = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsc-block-prediction-enable\0".as_ptr()) as *const u8));
        (((*(priv_info)).dsc).config).slice_count = (({ let __a: i32 = ((((intf_width).wrapping_add((((((*(priv_info)).dsc).config).slice_width) as i32)))).wrapping_sub((1 as i32))); let __b: i32 = (((((*(priv_info)).dsc).config).slice_width) as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u8);
        rc = sde_dsc_populate_dsc_config((((&raw mut ((*(priv_info)).dsc).config)) as *mut drm_dsc_config), ((((*(priv_info)).dsc).scr_rev) as i32), ((*(panel)).mi_cfg).mi_panel_id);
        if (rc) != 0 {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: failed populating dsc params\n\0".as_ptr()) as *const u8));
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        ((*(priv_info)).dsc).rc_override_v1 = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsc-rc-override_v1\0".as_ptr()) as *const u8));
        rc = sde_dsc_populate_dsc_private_params((((&raw mut (*(priv_info)).dsc)) as *mut msm_display_dsc_info), intf_width, (*(priv_info)).widebus_support);
        if (rc) != 0 {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: failed populating other dsc params\n\0".as_ptr()) as *const u8));
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        ((*(priv_info)).pclk_scale).numer = (((((((((*(priv_info)).dsc).config).bits_per_pixel) as i32)) >> (((4 as i32)) as u32))) as u32);
        ((*(priv_info)).pclk_scale).denom = ((msm_get_src_bpc(((*(priv_info)).dsc).chroma_format, (((((*(priv_info)).dsc).config).bits_per_component) as i32))) as u32);
        ((*(mode)).timing).dsc_enabled = ((1 as i32)) != 0;
        ((*(mode)).timing).dsc = (((&raw mut (*(priv_info)).dsc)) as *mut msm_display_dsc_info);
        ((*(mode)).timing).pclk_scale = (*(priv_info)).pclk_scale;
    } // label: error
    return rc;
    0 as i32
}

// source line 3783
unsafe extern "C" fn dsi_panel_parse_vdc_params(mut mode: *mut dsi_display_mode, mut utils: *mut dsi_parser_utils, mut traffic_mode: i32) -> i32 {
    let mut data: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut compression: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut priv_info: *mut dsi_display_mode_priv_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode_priv_info);
    let mut intf_width: i32 = 0 as i32;
    '__lbl_error: {
        rc = ((22 as i32)).wrapping_neg();
        if (((!(!(mode).is_null()))) || ((!(!((*(mode)).priv_info).is_null())))) {
            return ((22 as i32)).wrapping_neg();
        }
        priv_info = (*(mode)).priv_info;
        (*(priv_info)).vdc_enabled = ((0 as i32)) != 0;
        compression = (((((*(utils)).get_property).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,compression-mode\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) as *const u8);
        if ((!(compression).is_null()) && ((!((strcmp(compression, ((b"vdc\0".as_ptr()) as *const u8))) != 0)))) {
            (*(priv_info)).vdc_enabled = ((1 as i32)) != 0;
        }
        if (!((*(priv_info)).vdc_enabled)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: vdc compression is not enabled for the mode\n\0".as_ptr()) as *const u8));
            return (0 as i32);
        }
        ((*(priv_info)).vdc).traffic_mode = ((traffic_mode) as u8);
        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,vdc-version\0".as_ptr()) as *const u8), (((&raw mut (data))) as *mut u32));
        if (rc) != 0 {
            ((*(priv_info)).vdc).version_major = (((1 as i32)) as u8);
            ((*(priv_info)).vdc).version_minor = (((2 as i32)) as u8);
            ((*(priv_info)).vdc).version_release = (0 as u32);
            rc = (0 as i32);
        } else {
            ((*(priv_info)).vdc).version_major = ((((((data) >> (((4 as i32)) as u32))) & ((((15 as i32)) as u32)))) as u8);
            ((*(priv_info)).vdc).version_minor = ((((data) & ((((15 as i32)) as u32)))) as u8);
            if ((((((((*(priv_info)).vdc).version_major) as i32)) != ((1 as i32)))) && (((((((*(priv_info)).vdc).version_minor) as i32)) != ((2 as i32))))) {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s:unsupported major:%d minor:%d version\n\0".as_ptr()) as *const u8), ((b"dsi_panel_parse_vdc_params\0".as_ptr()) as *const u8), ((((*(priv_info)).vdc).version_major) as i32), ((((*(priv_info)).vdc).version_minor) as i32));
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_error;
            }
        }
        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,vdc-version-release\0".as_ptr()) as *const u8), (((&raw mut (data))) as *mut u32));
        if (rc) != 0 {
            ((*(priv_info)).vdc).version_release = (0 as u32);
            rc = (0 as i32);
        } else {
            ((*(priv_info)).vdc).version_release = ((data) & ((((255 as i32)) as u32)));
            if ((((*(priv_info)).vdc).version_release) != ((0 as u32))) {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: unsupported vdc release version %d\n\0".as_ptr()) as *const u8), ((*(priv_info)).vdc).version_release);
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_error;
            }
        }
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-info]: vdc major: 0x%x minor : 0x%x release : 0x%x\n\0".as_ptr()) as *const u8), ((((*(priv_info)).vdc).version_major) as i32), ((((*(priv_info)).vdc).version_minor) as i32), ((*(priv_info)).vdc).version_release);
        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,vdc-slice-height\0".as_ptr()) as *const u8), (((&raw mut (data))) as *mut u32));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to parse qcom,vdc-slice-height\n\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        ((*(priv_info)).vdc).slice_height = ((data) as i32);
        if ((((*(priv_info)).vdc).slice_height) < ((16 as i32))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid slice height %d\n\0".as_ptr()) as *const u8), ((*(priv_info)).vdc).slice_height);
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,vdc-slice-width\0".as_ptr()) as *const u8), (((&raw mut (data))) as *mut u32));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to parse qcom,vdc-slice-width\n\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        ((*(priv_info)).vdc).slice_width = ((data) as i32);
        if (((((((*(priv_info)).vdc).slice_width) & ((7 as i32)))) != 0) || (((((*(priv_info)).vdc).slice_width) < ((64 as i32))))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid slice width:%d\n\0".as_ptr()) as *const u8), ((*(priv_info)).vdc).slice_width);
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,vdc-slice-per-pkt\0".as_ptr()) as *const u8), (((&raw mut (data))) as *mut u32));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to parse qcom,vdc-slice-per-pkt\n\0".as_ptr()) as *const u8));
            break '__lbl_error;
        } else {
            if (((!((data) != 0))) || (((data) > ((((2 as i32)) as u32))))) {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid vdc slice-per-pkt:%d\n\0".as_ptr()) as *const u8), data);
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_error;
            }
        }
        intf_width = ((((*(mode)).timing).h_active) as i32);
        ((*(priv_info)).vdc).slice_per_pkt = ((data) as i32);
        ((*(priv_info)).vdc).frame_width = ((((*(mode)).timing).h_active) as i32);
        ((*(priv_info)).vdc).frame_height = ((((*(mode)).timing).v_active) as i32);
        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,vdc-bit-per-component\0".as_ptr()) as *const u8), (((&raw mut (data))) as *mut u32));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to parse qcom,vdc-bit-per-component\n\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        ((*(priv_info)).vdc).bits_per_component = ((data) as u8);
        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-pps-delay-ms\0".as_ptr()) as *const u8), (((&raw mut (data))) as *mut u32));
        if (rc) != 0 {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: pps-delay-ms not specified, defaulting to 0\n\0".as_ptr()) as *const u8));
            data = (0 as u32);
        }
        ((*(priv_info)).vdc).pps_delay_ms = data;
        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,vdc-bit-per-pixel\0".as_ptr()) as *const u8), (((&raw mut (data))) as *mut u32));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to parse qcom,vdc-bit-per-pixel\n\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        ((*(priv_info)).vdc).bits_per_pixel = ((((data) << (((4 as i32)) as u32))) as u16);
        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,src-chroma-format\0".as_ptr()) as *const u8), (((&raw mut (data))) as *mut u32));
        if (rc) != 0 {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: failed to parse qcom,src-chroma-format\n\0".as_ptr()) as *const u8));
            rc = (0 as i32);
            data = (0 as u32);
        }
        ((*(priv_info)).vdc).chroma_format = ((data) as u8);
        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,src-color-space\0".as_ptr()) as *const u8), (((&raw mut (data))) as *mut u32));
        if (rc) != 0 {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: failed to parse qcom,src-color-space\n\0".as_ptr()) as *const u8));
            rc = (0 as i32);
            data = (0 as u32);
        }
        ((*(priv_info)).vdc).source_color_space = ((data) as u8);
        rc = sde_vdc_populate_config((((&raw mut (*(priv_info)).vdc)) as *mut msm_display_vdc_info), intf_width, traffic_mode);
        if (rc) != 0 {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: failed populating vdc config\n\0".as_ptr()) as *const u8));
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        ((*(priv_info)).pclk_scale).numer = ((((((((*(priv_info)).vdc).bits_per_pixel) as i32)) >> (((4 as i32)) as u32))) as u32);
        ((*(priv_info)).pclk_scale).denom = ((msm_get_src_bpc(((((*(priv_info)).vdc).chroma_format) as i32), ((((*(priv_info)).vdc).bits_per_component) as i32))) as u32);
        ((*(mode)).timing).vdc_enabled = ((1 as i32)) != 0;
        ((*(mode)).timing).vdc = (((&raw mut (*(priv_info)).vdc)) as *mut msm_display_vdc_info);
        ((*(mode)).timing).pclk_scale = (*(priv_info)).pclk_scale;
    } // label: error
    return rc;
    0 as i32
}

// source line 3968
unsafe extern "C" fn dsi_panel_parse_hdr_config(mut panel: *mut dsi_panel) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut hdr_prop: *mut drm_panel_hdr_properties = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_panel_hdr_properties);
    let mut utils: *mut dsi_parser_utils = (((&raw mut (*(panel)).utils)) as *mut dsi_parser_utils);
    hdr_prop = (((&raw mut (*(panel)).hdr_props)) as *mut drm_panel_hdr_properties);
    (*(hdr_prop)).hdr_enabled = (((((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-panel-hdr-enabled\0".as_ptr()) as *const u8))) as u32);
    if ((*(hdr_prop)).hdr_enabled) != 0 {
        rc = (((*(utils)).read_u32_array).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-panel-hdr-color-primaries\0".as_ptr()) as *const u8), (((&raw mut (*(hdr_prop)).display_primaries)) as *mut u32), (((8 as i32)) as u64));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s:%d, Unable to read color primaries,rc:%u\n\0".as_ptr()) as *const u8), ((b"dsi_panel_parse_hdr_config\0".as_ptr()) as *const u8), (3985 as i32), rc);
            (*(hdr_prop)).hdr_enabled = (0 as u32);
            return rc;
        }
        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-panel-peak-brightness\0".as_ptr()) as *const u8), (((&raw mut (*(hdr_prop)).peak_brightness)) as *mut u32));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s:%d, Unable to read hdr brightness, rc:%u\n\0".as_ptr()) as *const u8), ((b"dsi_panel_parse_hdr_config\0".as_ptr()) as *const u8), (3995 as i32), rc);
            (*(hdr_prop)).hdr_enabled = (0 as u32);
            return rc;
        }
        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-panel-blackness-level\0".as_ptr()) as *const u8), (((&raw mut (*(hdr_prop)).blackness_level)) as *mut u32));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s:%d, Unable to read hdr brightness, rc:%u\n\0".as_ptr()) as *const u8), ((b"dsi_panel_parse_hdr_config\0".as_ptr()) as *const u8), (4005 as i32), rc);
            (*(hdr_prop)).hdr_enabled = (0 as u32);
            return rc;
        }
    }
    return (0 as i32);
}

// source line 4013
unsafe extern "C" fn dsi_panel_parse_topology(mut priv_info: *mut dsi_display_mode_priv_info, mut utils: *mut dsi_parser_utils, mut topology_override: i32) -> i32 {
    let mut topology: *mut msm_display_topology = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_display_topology);
    let mut top_count: u32 = 0 as u32;
    let mut top_sel: u32 = 0 as u32;
    let mut array: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut i: i32 = 0 as i32;
    let mut len: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut top: *mut msm_display_topology = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_display_topology);
    '__lbl_read_fail: {
        '__lbl_parse_fail: {
            '__lbl_parse_done: {
                array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
                len = (0 as i32);
                rc = ((22 as i32)).wrapping_neg();
                len = (((*(utils)).count_u32_elems).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,display-topology\0".as_ptr()) as *const u8));
                if ((((((len) <= ((0 as i32)))) || (({ let __a: i32 = len; let __b: i32 = (3 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) != 0))) || (((len) > ((15 as i32))))) {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid topology list for the panel, rc = %d\n\0".as_ptr()) as *const u8), rc);
                    return rc;
                }
                top_count = (({ let __a: i32 = len; let __b: i32 = (3 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32);
                array = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(((len) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(((len) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u32);
                if (!(!(array).is_null())) {
                    return ((12 as i32)).wrapping_neg();
                }
                rc = (((*(utils)).read_u32_array).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,display-topology\0".as_ptr()) as *const u8), array, ((len) as u64));
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: unable to read the display topologies, rc = %d\n\0".as_ptr()) as *const u8), rc);
                    break '__lbl_read_fail;
                }
                topology = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kmalloc_array_noprof(((top_count) as u64), (16u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kmalloc_array_noprof(((top_count) as u64), (16u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut msm_display_topology);
                if (!(!(topology).is_null())) {
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_read_fail;
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < (top_count))) { break '__kf_loop_1; }
                        top = ((((topology).wrapping_offset((i) as isize))) as *mut msm_display_topology);
                        (*(top)).num_lm = (*(array).wrapping_offset((((i).wrapping_mul((3 as i32)))) as isize));
                        (*(top)).num_enc = (*(array).wrapping_offset((((((i).wrapping_mul((3 as i32)))).wrapping_add((1 as i32)))) as isize));
                        (*(top)).num_intf = (*(array).wrapping_offset((((((i).wrapping_mul((3 as i32)))).wrapping_add((2 as i32)))) as isize));
                    }
                }
                if ((((topology_override) >= ((0 as i32)))) && (((((topology_override) as u32)) < (top_count)))) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-info]: override topology: cfg:%d lm:%d comp_enc:%d intf:%d\n\0".as_ptr()) as *const u8), topology_override, ((*(topology).wrapping_offset((topology_override) as isize))).num_lm, ((*(topology).wrapping_offset((topology_override) as isize))).num_enc, ((*(topology).wrapping_offset((topology_override) as isize))).num_intf);
                    top_sel = ((topology_override) as u32);
                    break '__lbl_parse_done;
                }
                rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,default-topology-index\0".as_ptr()) as *const u8), (((&raw mut (top_sel))) as *mut u32));
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: no default topology selected, rc = %d\n\0".as_ptr()) as *const u8), rc);
                    break '__lbl_parse_fail;
                }
                if ((top_sel) >= (top_count)) {
                    rc = ((22 as i32)).wrapping_neg();
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: default topology is specified is not valid, rc = %d\n\0".as_ptr()) as *const u8), rc);
                    break '__lbl_parse_fail;
                }
            } // label: parse_done
            if (((!(((((((*(priv_info)).dsc_enabled) as i32)) != 0) || (((((*(priv_info)).vdc_enabled) as i32)) != 0))))) != ((!((((*(topology).wrapping_offset((top_sel) as isize))).num_enc) != 0)))) {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: topology and compression info mismatch dsc:%d vdc:%d num_enc:%d\n\0".as_ptr()) as *const u8), (((*(priv_info)).dsc_enabled) as i32), (((*(priv_info)).vdc_enabled) as i32), ((*(topology).wrapping_offset((top_sel) as isize))).num_enc);
                break '__lbl_parse_fail;
            }
            if (*(priv_info)).dsc_enabled {
                ((*(topology).wrapping_offset((top_sel) as isize))).comp_type = (((1 as i32)) as u32);
            } else {
                if (*(priv_info)).vdc_enabled {
                    ((*(topology).wrapping_offset((top_sel) as isize))).comp_type = (((2 as i32)) as u32);
                }
            }
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-info]: default topology: lm: %d comp_enc:%d intf: %d\n\0".as_ptr()) as *const u8), ((*(topology).wrapping_offset((top_sel) as isize))).num_lm, ((*(topology).wrapping_offset((top_sel) as isize))).num_enc, ((*(topology).wrapping_offset((top_sel) as isize))).num_intf);
            memcpy((((((&raw mut (*(priv_info)).topology)) as *mut msm_display_topology)) as *mut core::ffi::c_void), ((((((topology).wrapping_offset((top_sel) as isize))) as *mut msm_display_topology)) as *const core::ffi::c_void), (16u64));
        } // label: parse_fail
        kfree(((topology) as *const core::ffi::c_void));
    } // label: read_fail
    kfree(((array) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 4110
unsafe extern "C" fn dsi_panel_parse_roi_alignment(mut utils: *mut dsi_parser_utils, mut align: *mut msm_roi_alignment) -> i32 {
    let mut len: i32 = (0 as i32);
    let mut rc: i32 = (0 as i32);
    let mut value: [u32; 6] = core::mem::zeroed::<[u32; 6]>();
    let mut data: *mut property = (core::ptr::null_mut::<core::ffi::c_void>() as *mut property);
    if (!(!(align).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    memset(((align) as *mut core::ffi::c_void), (0 as i32), (24u64));
    data = (((*(utils)).find_property).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,panel-roi-alignment\0".as_ptr()) as *const u8), (((&raw mut (len))) as *mut i32));
    { let __old = len; let __nv = { let __b: i32 = (((4u64)) as i32); if __b == 0 || (__old == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __old / __b }; len = __nv; __nv };
    if (!(!(data).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: panel roi alignment not found\n\0".as_ptr()) as *const u8));
        rc = ((22 as i32)).wrapping_neg();
    } else {
        if ((len) != ((6 as i32))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: incorrect roi alignment len %d\n\0".as_ptr()) as *const u8), len);
            rc = ((22 as i32)).wrapping_neg();
        } else {
            rc = (((*(utils)).read_u32_array).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,panel-roi-alignment\0".as_ptr()) as *const u8), (((&raw mut (value))) as *mut u32), ((len) as u64));
            if (rc) != 0 {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: error reading panel roi alignment values\n\0".as_ptr()) as *const u8));
            } else {
                (*(align)).xstart_pix_align = (*((((&raw mut (value))) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                (*(align)).ystart_pix_align = (*((((&raw mut (value))) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
                (*(align)).width_pix_align = (*((((&raw mut (value))) as *mut u32)).wrapping_offset(((2 as i32)) as isize));
                (*(align)).height_pix_align = (*((((&raw mut (value))) as *mut u32)).wrapping_offset(((3 as i32)) as isize));
                (*(align)).min_width = (*((((&raw mut (value))) as *mut u32)).wrapping_offset(((4 as i32)) as isize));
                (*(align)).min_height = (*((((&raw mut (value))) as *mut u32)).wrapping_offset(((5 as i32)) as isize));
            }
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-info]: roi alignment: [%d, %d, %d, %d, %d, %d]\n\0".as_ptr()) as *const u8), (*(align)).xstart_pix_align, (*(align)).width_pix_align, (*(align)).ystart_pix_align, (*(align)).height_pix_align, (*(align)).min_width, (*(align)).min_height);
        }
    }
    return rc;
}

// source line 4157
unsafe extern "C" fn dsi_panel_parse_partial_update_caps(mut mode: *mut dsi_display_mode, mut utils: *mut dsi_parser_utils) -> i32 {
    let mut roi_caps: *mut msm_roi_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_roi_caps);
    let mut data: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut rc: i32 = (0 as i32);
    if (((!(!(mode).is_null()))) || ((!(!((*(mode)).priv_info).is_null())))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid arguments\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    roi_caps = (((&raw mut (*((*(mode)).priv_info)).roi_caps)) as *mut msm_roi_caps);
    memset(((roi_caps) as *mut core::ffi::c_void), (0 as i32), (32u64));
    data = (((((*(utils)).get_property).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,partial-update-enabled\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) as *const u8);
    if !(data).is_null() {
        if (!((strcmp(data, ((b"dual_roi\0".as_ptr()) as *const u8))) != 0)) {
            (*(roi_caps)).num_roi = (((2 as i32)) as u32);
        } else {
            if (!((strcmp(data, ((b"single_roi\0".as_ptr()) as *const u8))) != 0)) {
                (*(roi_caps)).num_roi = (((1 as i32)) as u32);
            } else {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-info]: invalid value for qcom,partial-update-enabled: %s\n\0".as_ptr()) as *const u8), data);
                return (0 as i32);
            }
        }
    } else {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: partial update disabled as the property is not set\n\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    (*(roi_caps)).merge_rois = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,partial-update-roi-merge\0".as_ptr()) as *const u8));
    (*(roi_caps)).enabled = (((*(roi_caps)).num_roi) > ((0 as u32)));
    if (*(roi_caps)).enabled {
        rc = dsi_panel_parse_roi_alignment(utils, (((&raw mut (*(roi_caps)).align)) as *mut msm_roi_alignment));
    }
    if (rc) != 0 {
        memset(((roi_caps) as *mut core::ffi::c_void), (0 as i32), (32u64));
    } else {
        if ((((((*((*(mode)).priv_info)).dsc_enabled) as i32)) != 0) && (((({ let __a: u32 = ((*(roi_caps)).align).min_width; let __b: u32 = (((((*((*(mode)).priv_info)).dsc).config).slice_width) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0) || (({ let __a: u32 = ((*(roi_caps)).align).min_height; let __b: u32 = (((((*((*(mode)).priv_info)).dsc).config).slice_height) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0)))) {
            memset(((roi_caps) as *mut core::ffi::c_void), (0 as i32), (32u64));
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: panel roi can't match DSC slice settings,disable partial update\n\0".as_ptr()) as *const u8));
        }
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: partial update num_rois=%d enabled=%d\n\0".as_ptr()) as *const u8), (*(roi_caps)).num_roi, (((*(roi_caps)).enabled) as i32));
    return rc;
}

// source line 4215
unsafe extern "C" fn dsi_panel_parse_panel_mode_caps(mut mode: *mut dsi_display_mode, mut utils: *mut dsi_parser_utils) -> bool {
    if (((!(!(mode).is_null()))) || ((!(!((*(mode)).priv_info).is_null())))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid arguments\n\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-video-mode\0".as_ptr()) as *const u8)) {
        { let __lp = ((&raw mut (*(mode)).panel_mode_caps)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-cmd-mode\0".as_ptr()) as *const u8)) {
        { let __lp = ((&raw mut (*(mode)).panel_mode_caps)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if (!(((*(mode)).panel_mode_caps) != 0)) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 4235
unsafe extern "C" fn dsi_panel_parse_bpp_mode_caps(mut mode: *mut dsi_display_mode, mut utils: *mut dsi_parser_utils) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut bpp: u32 = (0 as u32);
    if (((!(!(mode).is_null()))) || ((!(!((*(mode)).priv_info).is_null())))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid arguments\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-bpp-mode\0".as_ptr()) as *const u8), (((&raw mut (bpp))) as *mut u32));
    if (rc) != 0 {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: bpp mode not defined in timing node, setting default 24bpp\n\0".as_ptr()) as *const u8));
        (*(mode)).pixel_format_caps = (((3 as i32)) as u32);
        return (0 as i32);
    }
    match ((bpp) as i128) {
        30 => '__kf_sw_1: {
            (*(mode)).pixel_format_caps = (((7 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            (*(mode)).pixel_format_caps = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 4266
unsafe extern "C" fn dsi_panel_parse_dms_info(mut panel: *mut dsi_panel) -> i32 {
    let mut dms_enabled: i32 = 0 as i32;
    let mut data: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut utils: *mut dsi_parser_utils = (((&raw mut (*(panel)).utils)) as *mut dsi_parser_utils);
    (*(panel)).dms_mode = (0 as u32);
    dms_enabled = (((((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,dynamic-mode-switch-enabled\0".as_ptr()) as *const u8))) as i32);
    if (!((dms_enabled) != 0)) {
        return (0 as i32);
    }
    data = (((((*(utils)).get_property).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,dynamic-mode-switch-type\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) as *const u8);
    if ((!(data).is_null()) && ((!((strcmp(data, ((b"dynamic-resolution-switch-immediate\0".as_ptr()) as *const u8))) != 0)))) {
        (*(panel)).dms_mode = (((1 as i32)) as u32);
    } else {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] unsupported dynamic switch mode: %s\n\0".as_ptr()) as *const u8), (*(panel)).name, data);
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 4296
unsafe extern "C" fn dsi_panel_parse_esd_check_valid_params(mut panel: *mut dsi_panel, mut count: u32) -> bool {
    let mut i: i32 = 0 as i32;
    let mut config: *mut drm_panel_esd_config = (((&raw mut (*(panel)).esd_config)) as *mut drm_panel_esd_config);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((((i) as u32)) < (count))) { break '__kf_loop_1; }
            if (((*((*(config)).status_valid_params).wrapping_offset((i) as isize))) > ((*((*(config)).status_cmds_rlen).wrapping_offset((i) as isize)))) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: ignore valid params\n\0".as_ptr()) as *const u8));
                return ((0 as i32)) != 0;
            }
        }
    }
    return ((1 as i32)) != 0;
}

// source line 4312
unsafe extern "C" fn dsi_panel_parse_esd_status_len(mut utils: *mut dsi_parser_utils, mut prop_key: *mut u8, mut target: *mut *mut u32, mut cmd_cnt: u32) -> bool {
    let mut tmp: i32 = 0 as i32;
    if (!(!((((*(utils)).find_property).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((prop_key) as *const u8), (((&raw mut (tmp))) as *mut i32))).is_null())) {
        return ((0 as i32)) != 0;
    }
    { let __old = tmp; let __nv = { let __b: i32 = (((4u64)) as i32); if __b == 0 || (__old == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __old / __b }; tmp = __nv; __nv };
    if ((((tmp) as u32)) != (cmd_cnt)) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: request property(%d) do not match cmd count(%d)\n\0".as_ptr()) as *const u8), tmp, cmd_cnt);
        return ((0 as i32)) != 0;
    }
    (*(target)) = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(((tmp) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(((tmp) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u32);
    if IS_ERR_OR_NULL((((*(target))) as *const core::ffi::c_void)) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Error allocating memory for property\n\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if ((((*(utils)).read_u32_array).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((prop_key) as *const u8), (*(target)), ((tmp) as u64))) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: cannot get values from dts\n\0".as_ptr()) as *const u8));
        kfree((((*(target))) as *const core::ffi::c_void));
        (*(target)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 4343
unsafe extern "C" fn dsi_panel_esd_config_deinit(mut esd_config: *mut drm_panel_esd_config) {
    kfree((((*(esd_config)).status_buf) as *const core::ffi::c_void));
    kfree((((*(esd_config)).return_buf) as *const core::ffi::c_void));
    kfree((((*(esd_config)).status_value) as *const core::ffi::c_void));
    kfree((((*(esd_config)).status_valid_params) as *const core::ffi::c_void));
    kfree((((*(esd_config)).status_cmds_rlen) as *const core::ffi::c_void));
    kfree(((((*(esd_config)).status_cmd).cmds) as *const core::ffi::c_void));
}

// source line 4353
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_parse_esd_reg_read_configs(mut panel: *mut dsi_panel) -> i32 {
    let mut esd_config: *mut drm_panel_esd_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_panel_esd_config);
    let mut rc: i32 = 0 as i32;
    let mut tmp: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut status_len: u32 = 0 as u32;
    let mut lenp: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut data: *mut property = (core::ptr::null_mut::<core::ffi::c_void>() as *mut property);
    let mut utils: *mut dsi_parser_utils = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_utils);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_error: {
        '__lbl_error1: {
            '__lbl_error2: {
                '__lbl_error3: {
                    '__lbl_error4: {
                        rc = (0 as i32);
                        utils = (((&raw mut (*(panel)).utils)) as *mut dsi_parser_utils);
                        if (!(!(panel).is_null())) {
                            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid Params\n\0".as_ptr()) as *const u8));
                            return ((22 as i32)).wrapping_neg();
                        }
                        esd_config = (((&raw mut (*(panel)).esd_config)) as *mut drm_panel_esd_config);
                        if (!(!(esd_config).is_null())) {
                            return ((22 as i32)).wrapping_neg();
                        }
                        dsi_panel_parse_cmd_sets_sub((((&raw mut (*(esd_config)).offset_cmd)) as *mut dsi_panel_cmd_set), (((65 as i32)) as u32), utils);
                        if (!((((*(esd_config)).offset_cmd).count) != 0)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: panel status offset command parsing failed\n\0".as_ptr()) as *const u8));
                        }
                        dsi_panel_parse_cmd_sets_sub((((&raw mut (*(esd_config)).after_cmd)) as *mut dsi_panel_cmd_set), (((66 as i32)) as u32), utils);
                        if (!((((*(esd_config)).after_cmd).count) != 0)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: panel status after command parsing failed\n\0".as_ptr()) as *const u8));
                        }
                        dsi_panel_parse_cmd_sets_sub((((&raw mut (*(esd_config)).status_cmd)) as *mut dsi_panel_cmd_set), (((15 as i32)) as u32), utils);
                        if (!((((*(esd_config)).status_cmd).count) != 0)) {
                            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: panel status command parsing failed\n\0".as_ptr()) as *const u8));
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_error;
                        }
                        if (!(dsi_panel_parse_esd_status_len(utils, ((b"qcom,mdss-dsi-panel-status-read-length\0".as_ptr()) as *mut u8), (((&raw mut ((*(panel)).esd_config).status_cmds_rlen)) as *mut *mut u32), ((*(esd_config)).status_cmd).count))) {
                            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid status read length\n\0".as_ptr()) as *const u8));
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_error1;
                        }
                        if dsi_panel_parse_esd_status_len(utils, ((b"qcom,mdss-dsi-panel-status-valid-params\0".as_ptr()) as *mut u8), (((&raw mut ((*(panel)).esd_config).status_valid_params)) as *mut *mut u32), ((*(esd_config)).status_cmd).count) {
                            if (!(dsi_panel_parse_esd_check_valid_params(panel, ((*(esd_config)).status_cmd).count))) {
                                rc = ((22 as i32)).wrapping_neg();
                                break '__lbl_error2;
                            }
                        }
                        status_len = (0 as u32);
                        lenp = { let __kf_elvis = (*(esd_config)).status_valid_params; if !(__kf_elvis).is_null() { __kf_elvis } else { (*(esd_config)).status_cmds_rlen } };
                        {
                            i = (0 as u32);
                            let mut __kf_first_1: bool = true;
                            '__kf_loop_1: loop {
                                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
                                if !(((i) < (((*(esd_config)).status_cmd).count))) { break '__kf_loop_1; }
                                { let __old = status_len; let __nv = __old.wrapping_add((*(lenp).wrapping_offset((i) as isize))); status_len = __nv; __nv };
                            }
                        }
                        if (!((status_len) != 0)) {
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_error2;
                        }
                        data = (((*(utils)).find_property).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-panel-status-value\0".as_ptr()) as *const u8), (((((&raw mut (tmp))) as *mut u32)) as *mut i32));
                        { let __old = tmp; let __nv = { let __b: u32 = (((4u64)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; tmp = __nv; __nv };
                        if (((((!(IS_ERR_OR_NULL(((data) as *const core::ffi::c_void))))) && (((tmp) != ((0 as u32)))))) && ((({ let __a: u32 = tmp; let __b: u32 = status_len; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as u32))))) {
                            (*(esd_config)).groups = { let __a: u32 = tmp; let __b: u32 = status_len; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                        } else {
                            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: error parse panel-status-value\n\0".as_ptr()) as *const u8));
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_error2;
                        }
                        (*(esd_config)).status_value = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((((4u64)).wrapping_mul(((status_len) as u64)))).wrapping_mul((((*(esd_config)).groups) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((((4u64)).wrapping_mul(((status_len) as u64)))).wrapping_mul((((*(esd_config)).groups) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u32);
                        if (!(!((*(esd_config)).status_value).is_null())) {
                            rc = ((12 as i32)).wrapping_neg();
                            break '__lbl_error2;
                        }
                        (*(esd_config)).return_buf = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kmalloc_array_noprof(((((status_len).wrapping_mul((*(esd_config)).groups))) as u64), (1u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kmalloc_array_noprof(((((status_len).wrapping_mul((*(esd_config)).groups))) as u64), (1u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut u8);
                        if (!(!((*(esd_config)).return_buf).is_null())) {
                            rc = ((12 as i32)).wrapping_neg();
                            break '__lbl_error3;
                        }
                        (*(esd_config)).status_buf = (({ { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = _kzalloc_noprof((((4096 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__3 = _kzalloc_noprof((((4096 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__3 } }) as *mut u8);
                        if (!(!((*(esd_config)).status_buf).is_null())) {
                            rc = ((12 as i32)).wrapping_neg();
                            break '__lbl_error4;
                        }
                        rc = (((*(utils)).read_u32_array).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-panel-status-value\0".as_ptr()) as *const u8), (*(esd_config)).status_value, (((((*(esd_config)).groups).wrapping_mul(status_len))) as u64));
                        if (rc) != 0 {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: error reading panel status values\n\0".as_ptr()) as *const u8));
                            memset((((*(esd_config)).status_value) as *mut core::ffi::c_void), (0 as i32), (((((*(esd_config)).groups).wrapping_mul(status_len))) as u64));
                        }
                        return (0 as i32);
                    } // label: error4
                    kfree((((*(esd_config)).return_buf) as *const core::ffi::c_void));
                } // label: error3
                kfree((((*(esd_config)).status_value) as *const core::ffi::c_void));
            } // label: error2
            kfree((((*(esd_config)).status_valid_params) as *const core::ffi::c_void));
            kfree((((*(esd_config)).status_cmds_rlen) as *const core::ffi::c_void));
        } // label: error1
        kfree(((((*(esd_config)).status_cmd).cmds) as *const core::ffi::c_void));
    } // label: error
    return rc;
    0 as i32
}

// source line 4485
unsafe extern "C" fn dsi_panel_parse_esd_config(mut panel: *mut dsi_panel) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut string: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut esd_config: *mut drm_panel_esd_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_panel_esd_config);
    let mut utils: *mut dsi_parser_utils = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_utils);
    let mut esd_mode: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    '__lbl_error: {
        rc = (0 as i32);
        utils = (((&raw mut (*(panel)).utils)) as *mut dsi_parser_utils);
        esd_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        esd_config = (((&raw mut (*(panel)).esd_config)) as *mut drm_panel_esd_config);
        (*(esd_config)).status_mode = (((5 as i32)) as u32);
        rc = mi_dsi_panel_parse_esd_gpio_config(panel);
        (*(esd_config)).esd_enabled = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,esd-check-enabled\0".as_ptr()) as *const u8));
        (*(esd_config)).esd_aod_enabled = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,esd-aod-check-enabled\0".as_ptr()) as *const u8));
        if (!((*(esd_config)).esd_enabled)) {
            return (0 as i32);
        }
        rc = (((*(utils)).read_string).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-panel-status-check-mode\0".as_ptr()) as *const u8), (((&raw mut (string))) as *mut *const u8));
        if (!((rc) != 0)) {
            if (!((strcmp(string, ((b"bta_check\0".as_ptr()) as *const u8))) != 0)) {
                (*(esd_config)).status_mode = (((1 as i32)) as u32);
            } else {
                if (!((strcmp(string, ((b"reg_read\0".as_ptr()) as *const u8))) != 0)) {
                    (*(esd_config)).status_mode = (0 as u32);
                    rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"mi,mdss-dsi-panel-status-check-interval\0".as_ptr()) as *const u8), (((&raw mut (*(esd_config)).esd_status_interval)) as *mut u32));
                } else {
                    if (!((strcmp(string, ((b"te_signal_check\0".as_ptr()) as *const u8))) != 0)) {
                        if (((*(panel)).panel_mode) == ((((2 as i32)) as u32))) {
                            (*(esd_config)).status_mode = (((2 as i32)) as u32);
                        } else {
                            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: TE-ESD not valid for video mode\n\0".as_ptr()) as *const u8));
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_error;
                        }
                    } else {
                        if (!((strcmp(string, ((b"esd_sw_sim_success\0".as_ptr()) as *const u8))) != 0)) {
                            (*(esd_config)).status_mode = (((3 as i32)) as u32);
                        } else {
                            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: No valid panel-status-check-mode string\n\0".as_ptr()) as *const u8));
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_error;
                        }
                    }
                }
            }
        } else {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: status check method not defined!\n\0".as_ptr()) as *const u8));
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        if ((((*(panel)).esd_config).status_mode) == ((0 as u32))) {
            rc = dsi_panel_parse_esd_reg_read_configs(panel);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to parse esd reg read mode params, rc=%d\n\0".as_ptr()) as *const u8), rc);
                break '__lbl_error;
            }
            esd_mode = ((b"register_read\0".as_ptr()) as *mut u8);
        } else {
            if ((((*(panel)).esd_config).status_mode) == ((((1 as i32)) as u32))) {
                esd_mode = ((b"bta_trigger\0".as_ptr()) as *mut u8);
            } else {
                if ((((*(panel)).esd_config).status_mode) == ((((2 as i32)) as u32))) {
                    esd_mode = ((b"te_check\0".as_ptr()) as *mut u8);
                } else {
                    if ((((*(panel)).esd_config).status_mode) == ((((3 as i32)) as u32))) {
                        esd_mode = ((b"sim_success\0".as_ptr()) as *mut u8);
                    }
                }
            }
        }
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: ESD enabled with mode: %s\n\0".as_ptr()) as *const u8), esd_mode);
        return (0 as i32);
    } // label: error
    ((*(panel)).esd_config).esd_enabled = ((0 as i32)) != 0;
    return rc;
    0 as i32
}

// source line 4567
unsafe extern "C" fn dsi_panel_update_util(mut panel: *mut dsi_panel, mut parser_node: *mut device_node) {
    let mut utils: *mut dsi_parser_utils = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_utils);
    '__lbl_end: {
        utils = (((&raw mut (*(panel)).utils)) as *mut dsi_parser_utils);
        if !(parser_node).is_null() {
            (*(utils)) = (*(dsi_parser_get_parser_utils()));
            (*(utils)).data = ((parser_node) as *mut core::ffi::c_void);
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: switching to parser APIs\n\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        (*(utils)) = (*(dsi_parser_get_of_utils()));
        (*(utils)).data = (((*(panel)).panel_of_node) as *mut core::ffi::c_void);
    } // label: end
    (*(utils)).node = (*(panel)).panel_of_node;
}

// source line 4587
unsafe extern "C" fn dsi_panel_vm_stub(mut panel: *mut dsi_panel) -> i32 {
    return (0 as i32);
}

// source line 4592
unsafe extern "C" fn dsi_panel_setup_vm_ops(mut panel: *mut dsi_panel, mut trusted_vm_env: bool) {
    if trusted_vm_env {
        ((*(panel)).panel_ops).pinctrl_init = Some(dsi_panel_vm_stub);
        ((*(panel)).panel_ops).gpio_request = Some(dsi_panel_vm_stub);
        ((*(panel)).panel_ops).pinctrl_deinit = Some(dsi_panel_vm_stub);
        ((*(panel)).panel_ops).gpio_release = Some(dsi_panel_vm_stub);
        ((*(panel)).panel_ops).bl_register = Some(dsi_panel_vm_stub);
        ((*(panel)).panel_ops).bl_unregister = Some(dsi_panel_vm_stub);
        ((*(panel)).panel_ops).parse_gpios = Some(dsi_panel_vm_stub);
        ((*(panel)).panel_ops).parse_power_cfg = Some(dsi_panel_vm_stub);
        ((*(panel)).panel_ops).trigger_esd_attack = Some(dsi_panel_vm_trigger_esd_attack);
    } else {
        ((*(panel)).panel_ops).pinctrl_init = Some(dsi_panel_pinctrl_init);
        ((*(panel)).panel_ops).gpio_request = Some(dsi_panel_gpio_request);
        ((*(panel)).panel_ops).pinctrl_deinit = Some(dsi_panel_pinctrl_deinit);
        ((*(panel)).panel_ops).gpio_release = Some(dsi_panel_gpio_release);
        ((*(panel)).panel_ops).bl_register = Some(dsi_panel_bl_register);
        ((*(panel)).panel_ops).bl_unregister = Some(dsi_panel_bl_unregister);
        ((*(panel)).panel_ops).parse_gpios = Some(dsi_panel_parse_gpios);
        ((*(panel)).panel_ops).parse_power_cfg = Some(dsi_panel_parse_power_cfg);
        ((*(panel)).panel_ops).trigger_esd_attack = Some(dsi_panel_trigger_esd_attack);
    }
}

// source line 4619
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_get(mut parent: *mut device, mut of_node: *mut device_node, mut parser_node: *mut device_node, mut r#type: *const u8, mut topology_override: i32, mut trusted_vm_env: bool) -> *mut dsi_panel {
    let mut panel: *mut dsi_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_panel);
    let mut utils: *mut dsi_parser_utils = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_utils);
    let mut panel_physical_type: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut rc: i32 = 0 as i32;
    let mut size: i32 = 0 as i32;
    let mut new_panel_name: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut panel_type: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut is_panel_xr: bool = false;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_error: {
        rc = (0 as i32);
        new_panel_name = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        panel = ((__devm_drm_panel_alloc(parent, (5936u64), (960 as u64), (((&raw const (dsi_panel_dummy_funcs))) as *const drm_panel_funcs), (16 as i32))) as *mut dsi_panel);
        if __kforge_is_err(((panel) as *const core::ffi::c_void)) {
            return panel;
        }
        dsi_panel_setup_vm_ops(panel, trusted_vm_env);
        (*(panel)).panel_of_node = of_node;
        (*(panel)).parent = parent;
        (*(panel)).r#type = r#type;
        if (!((strcmp((*(panel)).r#type, ((b"primary\0".as_ptr()) as *const u8))) != 0)) {
            (*(panel)).disp_id = (0 as u32);
        } else {
            (*(panel)).disp_id = (((1 as i32)) as u32);
        }
        dsi_panel_update_util(panel, parser_node);
        utils = (((&raw mut (*(panel)).utils)) as *mut dsi_parser_utils);
        rc = mi_dsi_panel_pre_init(panel);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: mi_dsi_panel_pre_init failed, rc=%d\n\0".as_ptr()) as *const u8), rc);
        }
        (*(panel)).name = (((((*(utils)).get_property).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-panel-name\0".as_ptr()) as *const u8), (((&raw mut (size))) as *mut i32))) as *const u8);
        is_panel_xr = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-panel-xr\0".as_ptr()) as *const u8));
        if is_panel_xr {
            panel_type = (if (!((strcmp((*(panel)).r#type, ((b"primary\0".as_ptr()) as *const u8))) != 0)) { ((b" left\0".as_ptr()) as *mut u8) } else { ((b" right\0".as_ptr()) as *mut u8) });
            { let __old = size; let __nv = __old.wrapping_add(((strlen(((panel_type) as *const u8))) as i32)); size = __nv; __nv };
            new_panel_name = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
            if (!(!(new_panel_name).is_null())) {
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_error;
            }
            sized_strscpy(new_panel_name, (*(panel)).name, ((size) as u64));
            strlcat(new_panel_name, ((panel_type) as *const u8), ((size) as u64));
            (*(panel)).name = ((new_panel_name) as *const u8);
        } else {
            if (!((strcmp((*(panel)).r#type, ((b"secondary\0".as_ptr()) as *const u8))) != 0)) {
                panel_type = ((b"_secondary\0".as_ptr()) as *mut u8);
                { let __old = size; let __nv = __old.wrapping_add(((strlen(((panel_type) as *const u8))) as i32)); size = __nv; __nv };
                new_panel_name = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut u8);
                if (!(!(new_panel_name).is_null())) {
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_error;
                }
                sized_strscpy(new_panel_name, (*(panel)).name, ((size) as u64));
                strlcat(new_panel_name, ((panel_type) as *const u8), ((size) as u64));
                (*(panel)).name = ((new_panel_name) as *const u8);
            }
        }
        if (!(!((*(panel)).name).is_null())) {
            (*(panel)).name = ((b"Default dsi panel\0".as_ptr()) as *const u8);
        }
        (*(panel)).panel_type = (0 as u32);
        panel_physical_type = (((((*(utils)).get_property).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-panel-physical-type\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) as *const u8);
        if ((!(panel_physical_type).is_null()) && ((!((strcmp(panel_physical_type, ((b"oled\0".as_ptr()) as *const u8))) != 0)))) {
            (*(panel)).panel_type = (((1 as i32)) as u32);
        }
        (*(panel)).disable_cesta_hw_sleep = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-disable-cesta-hw-sleep\0".as_ptr()) as *const u8));
        rc = dsi_panel_parse_host_config(panel);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to parse host configuration, rc=%d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_error;
        }
        rc = dsi_panel_parse_panel_mode(panel);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to parse panel mode configuration, rc=%d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_error;
        }
        rc = dsi_panel_parse_dfps_caps(panel);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to parse dfps configuration, rc=%d\n\0".as_ptr()) as *const u8), rc);
        }
        rc = dsi_panel_parse_qsync_caps(panel, of_node);
        if (rc) != 0 {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: failed to parse qsync features, rc=%d\n\0".as_ptr()) as *const u8), rc);
        }
        rc = dsi_panel_parse_avr_caps(panel, of_node);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to parse AVR features, rc=%d\n\0".as_ptr()) as *const u8), rc);
        }
        rc = dsi_panel_parse_esync_caps(panel, of_node);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to parse esync features, rc=%d\n\0".as_ptr()) as *const u8), rc);
        }
        rc = dsi_panel_parse_vrr_caps(panel, of_node);
        if (rc) != 0 {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: failed to parse VRR features, rc=%d\n\0".as_ptr()) as *const u8), rc);
        }
        rc = dsi_panel_parse_dyn_clk_caps(panel);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to parse dynamic clk config, rc=%d\n\0".as_ptr()) as *const u8), rc);
        }
        rc = dsi_panel_parse_phy_props(panel);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to parse panel physical dimension, rc=%d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_error;
        }
        rc = ((((*(panel)).panel_ops).parse_gpios).unwrap_unchecked())(panel);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to parse panel gpios, rc=%d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_error;
        }
        rc = ((((*(panel)).panel_ops).parse_power_cfg).unwrap_unchecked())(panel);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to parse power config, rc=%d\n\0".as_ptr()) as *const u8), rc);
        }
        rc = dsi_panel_parse_bl_config(panel);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to parse backlight config, rc=%d\n\0".as_ptr()) as *const u8), rc);
            if ((rc) == (((517 as i32)).wrapping_neg())) {
                break '__lbl_error;
            }
        }
        rc = dsi_panel_parse_misc_features(panel);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to parse misc features, rc=%d\n\0".as_ptr()) as *const u8), rc);
        }
        rc = dsi_panel_parse_hdr_config(panel);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to parse hdr config, rc=%d\n\0".as_ptr()) as *const u8), rc);
        }
        rc = dsi_panel_get_mode_count(panel);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to get mode count, rc=%d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_error;
        }
        rc = dsi_panel_parse_dms_info(panel);
        if (rc) != 0 {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: failed to get dms info, rc=%d\n\0".as_ptr()) as *const u8), rc);
        }
        rc = dsi_panel_parse_esd_config(panel);
        if (rc) != 0 {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: failed to parse esd config, rc=%d\n\0".as_ptr()) as *const u8), rc);
        }
        rc = dsi_panel_vreg_get(panel);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to get panel regulators, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
            break '__lbl_error;
        }
        (*(panel)).power_mode = (5 as i32);
        (((*(panel)).mipi_device).dev).of_node = of_node;
        ((*(panel)).drm_panel).dev = (((&raw mut ((*(panel)).mipi_device).dev)) as *mut device);
        drm_panel_add((((&raw mut (*(panel)).drm_panel)) as *mut drm_panel));
        {
            __mutex_init((((&raw mut (*(panel)).panel_lock)) as *mut mutex), ((b"&panel->panel_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
        }
        mi_dsi_panel_init(panel);
        return panel;
    } // label: error
    kfree(((new_panel_name) as *const core::ffi::c_void));
    return ((__kforge_err_ptr((((rc) as i64)) as i64)) as *mut dsi_panel);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_panel)
}

// source line 4818
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_put(mut panel: *mut dsi_panel) {
    drm_panel_remove((((&raw mut (*(panel)).drm_panel)) as *mut drm_panel));
    dsi_panel_esd_config_deinit((((&raw mut (*(panel)).esd_config)) as *mut drm_panel_esd_config));
    kfree(((((*(panel)).avr_caps).avr_step_fps_list) as *const core::ffi::c_void));
}

// source line 4828
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_drv_init(mut panel: *mut dsi_panel, mut host: *mut mipi_dsi_host) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut dev: *mut mipi_dsi_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mipi_dsi_device);
    '__lbl_exit: {
        '__lbl_error_pinctrl_deinit: {
            '__lbl_error_gpio_release: {
                rc = (0 as i32);
                if (((!(!(panel).is_null()))) || ((!(!(host).is_null())))) {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid params\n\0".as_ptr()) as *const u8));
                    return ((22 as i32)).wrapping_neg();
                }
                mutex_lock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
                dev = (((&raw mut (*(panel)).mipi_device)) as *mut mipi_dsi_device);
                (*(dev)).host = host;
                (*(dev)).channel = (0 as u32);
                (*(dev)).lanes = (((4 as i32)) as u32);
                (*(panel)).host = host;
                rc = ((((*(panel)).panel_ops).pinctrl_init).unwrap_unchecked())(panel);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to init pinctrl, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
                    break '__lbl_exit;
                }
                rc = ((((*(panel)).panel_ops).gpio_request).unwrap_unchecked())(panel);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to request gpios, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
                    break '__lbl_error_pinctrl_deinit;
                }
                rc = ((((*(panel)).panel_ops).bl_register).unwrap_unchecked())(panel);
                if (rc) != 0 {
                    if ((rc) != (((517 as i32)).wrapping_neg())) {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to register backlight, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
                    }
                    break '__lbl_error_gpio_release;
                }
                break '__lbl_exit;
            } // label: error_gpio_release
            dsi_panel_gpio_release(panel);
        } // label: error_pinctrl_deinit
        dsi_panel_pinctrl_deinit(panel);
    } // label: exit
    mutex_unlock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 4896
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_drv_deinit(mut panel: *mut dsi_panel) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(panel).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid params\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    rc = ((((*(panel)).panel_ops).bl_unregister).unwrap_unchecked())(panel);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to unregister backlight, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
    }
    rc = ((((*(panel)).panel_ops).gpio_release).unwrap_unchecked())(panel);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to release gpios, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
    }
    rc = ((((*(panel)).panel_ops).pinctrl_deinit).unwrap_unchecked())(panel);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to deinit gpios, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
    }
    rc = dsi_panel_vreg_put(panel);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to put regs, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
    }
    (*(panel)).host = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mipi_dsi_host);
    memset((((((&raw mut (*(panel)).mipi_device)) as *mut mipi_dsi_device)) as *mut core::ffi::c_void), (0 as i32), (904u64));
    mutex_unlock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    return rc;
}

// source line 4933
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_validate_mode(mut panel: *mut dsi_panel, mut mode: *mut dsi_display_mode) -> i32 {
    return (0 as i32);
}

// source line 4939
unsafe extern "C" fn dsi_panel_get_max_res_count(mut utils: *mut dsi_parser_utils, mut node: *mut device_node, mut dsc_count: *mut u32, mut lm_count: *mut u32) -> i32 {
    let mut compression: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut array: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut top_count: u32 = 0 as u32;
    let mut len: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut dsc_enable: bool = false;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut __UNIQUE_ID_x__720: u32 = 0 as u32;
    let mut __UNIQUE_ID_y__721: u32 = 0 as u32;
    let mut __UNIQUE_ID_x__723: u32 = 0 as u32;
    let mut __UNIQUE_ID_y__724: u32 = 0 as u32;
    '__lbl_read_fail: {
        array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        rc = ((22 as i32)).wrapping_neg();
        dsc_enable = ((0 as i32)) != 0;
        (*(dsc_count)) = (0 as u32);
        (*(lm_count)) = (0 as u32);
        compression = (((((*(utils)).get_property).unwrap_unchecked())(((node) as *const device_node), ((b"qcom,compression-mode\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) as *const u8);
        if ((!(compression).is_null()) && ((!((strcmp(compression, ((b"dsc\0".as_ptr()) as *const u8))) != 0)))) {
            dsc_enable = ((1 as i32)) != 0;
        }
        len = (((((*(utils)).count_u32_elems).unwrap_unchecked())(((node) as *const device_node), ((b"qcom,display-topology\0".as_ptr()) as *const u8))) as u32);
        if ((((((len) <= ((0 as u32)))) || (({ let __a: u32 = len; let __b: u32 = (((3 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0))) || (((len) > ((((15 as i32)) as u32))))) {
            return rc;
        }
        top_count = { let __a: u32 = len; let __b: u32 = (((3 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        array = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(((len) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(((len) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u32);
        if (!(!(array).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        rc = (((*(utils)).read_u32_array).unwrap_unchecked())(((node) as *const device_node), ((b"qcom,display-topology\0".as_ptr()) as *const u8), array, ((len) as u64));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: unable to read the display topologies, rc = %d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_read_fail;
        }
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (top_count))) { break '__kf_loop_1; }
                (*(lm_count)) = { let mut __UNIQUE_ID_x__720: u32 = (*(lm_count));
let mut __UNIQUE_ID_y__721: u32 = (*(array).wrapping_offset((((i).wrapping_mul((((3 as i32)) as u32)))) as isize));
{
    {
    }
}
(if ((__UNIQUE_ID_x__720) > (__UNIQUE_ID_y__721)) { __UNIQUE_ID_x__720 } else { __UNIQUE_ID_y__721 }) };
                if dsc_enable {
                    (*(dsc_count)) = { let mut __UNIQUE_ID_x__723: u32 = (*(dsc_count));
let mut __UNIQUE_ID_y__724: u32 = (*(array).wrapping_offset((((((i).wrapping_mul((((3 as i32)) as u32)))).wrapping_add((((1 as i32)) as u32)))) as isize));
{
    {
    }
}
(if ((__UNIQUE_ID_x__723) > (__UNIQUE_ID_y__724)) { __UNIQUE_ID_x__723 } else { __UNIQUE_ID_y__724 }) };
                }
            }
        }
    } // label: read_fail
    kfree(((array) as *const core::ffi::c_void));
    return (0 as i32);
    0 as i32
}

// source line 4982
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_get_mode_count(mut panel: *mut dsi_panel) -> i32 {
    let mut SINGLE_MODE_SUPPORT: u32 = 0 as u32;
    let mut utils: *mut dsi_parser_utils = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_utils);
    let mut timings_np: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut child_np: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut num_dfps_rates: i32 = 0 as i32;
    let mut num_video_modes: i32 = 0 as i32;
    let mut num_cmd_modes: i32 = 0 as i32;
    let mut count: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut dsc_count: u32 = 0 as u32;
    let mut lm_count: u32 = 0 as u32;
    let mut __UNIQUE_ID_x__726: u32 = 0 as u32;
    let mut __UNIQUE_ID_y__727: u32 = 0 as u32;
    let mut __UNIQUE_ID_x__729: u32 = 0 as u32;
    let mut __UNIQUE_ID_y__730: u32 = 0 as u32;
    '__lbl_error: {
        SINGLE_MODE_SUPPORT = (((1 as i32)) as u32);
        num_video_modes = (0 as i32);
        num_cmd_modes = (0 as i32);
        rc = (0 as i32);
        dsc_count = (0 as u32);
        lm_count = (0 as u32);
        if (!(!(panel).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid params\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        utils = (((&raw mut (*(panel)).utils)) as *mut dsi_parser_utils);
        (*(panel)).num_timing_nodes = (0 as u32);
        timings_np = (((*(utils)).get_child_by_name).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-display-timings\0".as_ptr()) as *const u8));
        if (((!(!(timings_np).is_null()))) && ((!(((*(panel)).host_config).ext_bridge_mode)))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: no display timing nodes defined\n\0".as_ptr()) as *const u8));
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        count = (((*(utils)).get_child_count).unwrap_unchecked())(((timings_np) as *const device_node));
        if (((((!((count) != 0))) && ((!(((*(panel)).host_config).ext_bridge_mode))))) || (((count) > ((32 as i32))))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid count of timing nodes: %d\n\0".as_ptr()) as *const u8), count);
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        if (((((((*(panel)).panel_mode) != ((((2 as i32)) as u32)))) && ((!(((*(panel)).host_config).ext_bridge_mode))))) && ((!((*(panel)).panel_mode_switch_enabled)))) {
            count = ((SINGLE_MODE_SUPPORT) as i32);
        }
        (*(panel)).num_timing_nodes = ((count) as u32);
        {
            child_np = (((*(utils)).get_next_child).unwrap_unchecked())(((timings_np) as *const device_node), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node));
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut device_node = (((*(utils)).get_next_child).unwrap_unchecked())(((timings_np) as *const device_node), child_np); child_np = __v; __v }; }
                if !(((child_np) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node)))) { break '__kf_loop_1; }
                if (((*(utils)).read_bool).unwrap_unchecked())(((child_np) as *const device_node), ((b"qcom,mdss-dsi-video-mode\0".as_ptr()) as *const u8)) {
                    { let __old = num_video_modes; let __nv = (__old).wrapping_add(1); num_video_modes = __nv; __old };
                } else {
                    if (((*(utils)).read_bool).unwrap_unchecked())(((child_np) as *const device_node), ((b"qcom,mdss-dsi-cmd-mode\0".as_ptr()) as *const u8)) {
                        { let __old = num_cmd_modes; let __nv = (__old).wrapping_add(1); num_cmd_modes = __nv; __old };
                    } else {
                        if (((*(panel)).panel_mode) == ((((1 as i32)) as u32))) {
                            { let __old = num_video_modes; let __nv = (__old).wrapping_add(1); num_video_modes = __nv; __old };
                        } else {
                            if (((*(panel)).panel_mode) == ((((2 as i32)) as u32))) {
                                { let __old = num_cmd_modes; let __nv = (__old).wrapping_add(1); num_cmd_modes = __nv; __old };
                            }
                        }
                    }
                }
                dsi_panel_get_max_res_count(utils, child_np, (((&raw mut (dsc_count))) as *mut u32), (((&raw mut (lm_count))) as *mut u32));
                (*(panel)).dsc_count = { let mut __UNIQUE_ID_x__726: u32 = dsc_count;
let mut __UNIQUE_ID_y__727: u32 = (*(panel)).dsc_count;
{
    {
    }
}
(if ((__UNIQUE_ID_x__726) > (__UNIQUE_ID_y__727)) { __UNIQUE_ID_x__726 } else { __UNIQUE_ID_y__727 }) };
                (*(panel)).lm_count = { let mut __UNIQUE_ID_x__729: u32 = lm_count;
let mut __UNIQUE_ID_y__730: u32 = (*(panel)).lm_count;
{
    {
    }
}
(if ((__UNIQUE_ID_x__729) > (__UNIQUE_ID_y__730)) { __UNIQUE_ID_x__729 } else { __UNIQUE_ID_y__730 }) };
            }
        }
        num_dfps_rates = (((if (!(((*(panel)).dfps_caps).dfps_support)) { (((1 as i32)) as u32) } else { ((*(panel)).dfps_caps).dfps_list_len })) as i32);
        num_video_modes = ((num_video_modes).wrapping_mul(num_dfps_rates));
        if (((((*(panel)).panel_mode) == ((((1 as i32)) as u32)))) && (((((*(panel)).panel_mode_switch_enabled) as i32)) != 0)) {
            num_cmd_modes = (1 as i32);
        }
        (*(panel)).num_display_modes = ((((num_video_modes).wrapping_add(num_cmd_modes))) as u32);
    } // label: error
    return rc;
    0 as i32
}

// source line 5063
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_get_phy_props(mut panel: *mut dsi_panel, mut phy_props: *mut dsi_panel_phy_props) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((!(!(panel).is_null()))) || ((!(!(phy_props).is_null())))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid params\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    memcpy(((phy_props) as *mut core::ffi::c_void), (((((&raw mut (*(panel)).phy_props)) as *mut dsi_panel_phy_props)) as *const core::ffi::c_void), (12u64));
    return rc;
}

// source line 5077
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_get_dfps_caps(mut panel: *mut dsi_panel, mut dfps_caps: *mut dsi_dfps_capabilities) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((!(!(panel).is_null()))) || ((!(!(dfps_caps).is_null())))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid params\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    memcpy(((dfps_caps) as *mut core::ffi::c_void), (((((&raw mut (*(panel)).dfps_caps)) as *mut dsi_dfps_capabilities)) as *const core::ffi::c_void), (32u64));
    return rc;
}

// source line 5091
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_put_mode(mut mode: *mut dsi_display_mode) {
    let mut i: i32 = 0 as i32;
    if (!(!((*(mode)).priv_info).is_null())) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((151 as i32)))) { break '__kf_loop_1; }
            dsi_panel_destroy_cmd_packets((((((((&raw mut (*((*(mode)).priv_info)).cmd_sets)) as *mut dsi_panel_cmd_set)).wrapping_offset((i) as isize))) as *mut dsi_panel_cmd_set));
            dsi_panel_dealloc_cmd_packets((((((((&raw mut (*((*(mode)).priv_info)).cmd_sets)) as *mut dsi_panel_cmd_set)).wrapping_offset((i) as isize))) as *mut dsi_panel_cmd_set));
        }
    }
    kfree((((*(mode)).priv_info) as *const core::ffi::c_void));
}

// source line 5106
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_calc_dsi_transfer_time(mut config: *mut dsi_host_common_cfg, mut mode: *mut dsi_display_mode, mut frame_threshold_us: u32) {
    let mut frame_time_us: u32 = 0 as u32;
    let mut nslices: u32 = 0 as u32;
    let mut min_bitclk_hz: u64 = 0 as u64;
    let mut total_active_pixels: u64 = 0 as u64;
    let mut bits_per_line: u64 = 0 as u64;
    let mut pclk_rate_hz: u64 = 0 as u64;
    let mut dsi_transfer_time_us: u64 = 0 as u64;
    let mut pixel_clk_khz: u64 = 0 as u64;
    let mut dsc: *mut msm_display_dsc_info = ((*(mode)).timing).dsc;
    let mut timing: *mut dsi_mode_info = (((&raw mut (*(mode)).timing)) as *mut dsi_mode_info);
    let mut display_mode: *mut dsi_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode);
    let mut jitter_numer: u32 = 0 as u32;
    let mut jitter_denom: u32 = 0 as u32;
    let mut prefill_lines: u32 = 0 as u32;
    let mut default_prefill_lines: u32 = 0 as u32;
    let mut actual_prefill_lines: u32 = 0 as u32;
    let mut vtotal: u32 = 0 as u32;
    let mut min_threshold_us: u32 = 0 as u32;
    let mut prefill_time_us: u32 = 0 as u32;
    let mut max_transfer_us: u32 = 0 as u32;
    let mut packet_overhead: u32 = 0 as u32;
    let mut bits_per_symbol: u32 = (((16 as i32)) as u32);
    let mut num_of_symbols: u32 = (((7 as i32)) as u32);
    let mut bpp: u16 = 0 as u16;
    if ((((*(config)).phy_type) & ((((1 as i32)) as u32)))) != 0 {
        packet_overhead = (((120 as i32)) as u32);
    } else {
        packet_overhead = (((56 as i32)) as u32);
    }
    display_mode = { {
}
(((((((timing) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsi_display_mode) };
    jitter_numer = (*((*(display_mode)).priv_info)).panel_jitter_numer;
    jitter_denom = (*((*(display_mode)).priv_info)).panel_jitter_denom;
    frame_time_us = { let mut x_: i32 = (1000 as i32);
let mut n_: i32 = (1000 as i32);
let mut d_: u32 = (*(timing)).refresh_rate;
let mut q: i32 = (({ let __a: u32 = ((x_) as u32); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
let mut r: i32 = (({ let __a: u32 = ((x_) as u32); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as i32);
((((((q).wrapping_mul(n_))) as u32)).wrapping_add({ let __a: u32 = ((((r).wrapping_mul(n_))) as u32); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) };
    if (((*(timing)).refresh_rate) >= ((((120 as i32)) as u32))) {
        frame_threshold_us = (((500 as i32)) as u32);
    }
    if (*(timing)).dsc_enabled {
        nslices = { let __a: u32 = (*(timing)).h_active; let __b: u32 = ((((*(dsc)).config).slice_width) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        bpp = ((((((((*(dsc)).config).bits_per_pixel) as i32)) >> (((4 as i32)) as u32))) as u16);
        bits_per_line = ((((((((((((((*(dsc)).config).slice_width) as i32)).wrapping_mul(((bpp) as i32)))) as u32)).wrapping_add(packet_overhead))).wrapping_mul(nslices))) as u64);
        bits_per_line = { let __a: u64 = bits_per_line; let __b: u64 = (((*(config)).num_data_lanes) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        min_bitclk_hz = ((((bits_per_line).wrapping_mul((((*(timing)).v_active) as u64)))).wrapping_mul((((*(timing)).refresh_rate) as u64)));
    } else {
        total_active_pixels = ((dsi_h_active_dce(timing)).wrapping_mul((((*(timing)).v_active) as u64)));
        min_bitclk_hz = ((((total_active_pixels).wrapping_mul((((*(timing)).refresh_rate) as u64)))).wrapping_mul((((*(mode)).bpp) as u64)));
        { let mut __base: u32 = (((*(config)).num_data_lanes) as u32);
let mut __rem: u32 = (({ let __a: u64 = min_bitclk_hz; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
min_bitclk_hz = { let __a: u64 = min_bitclk_hz; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
    }
    (*(timing)).min_dsi_clk_hz = min_bitclk_hz;
    if (((*(config)).phy_type) == ((((1 as i32)) as u32))) {
        { let mut __base: u32 = bits_per_symbol;
let mut __rem: u32 = (({ let __a: u64 = (*(timing)).min_dsi_clk_hz; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
(*(timing)).min_dsi_clk_hz = { let __a: u64 = (*(timing)).min_dsi_clk_hz; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
        { let __lp = ((&raw mut (*(timing)).min_dsi_clk_hz)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_mul(((num_of_symbols) as u64)); *__lp = __nv; __nv };
    }
    if (*((*(mode)).priv_info)).disable_rsc_solver {
        min_threshold_us = (((40 as i32)) as u32);
    } else {
        min_threshold_us = { let mut x_: u32 = frame_time_us;
let mut n_: u32 = jitter_numer;
let mut d_: u32 = ((jitter_denom).wrapping_mul((((100 as i32)) as u32)));
let mut q: u32 = { let __a: u32 = x_; let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
let mut r: u32 = { let __a: u32 = x_; let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
((((q).wrapping_mul(n_))).wrapping_add({ let __a: u32 = ((r).wrapping_mul(n_)); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) };
        { let __old = min_threshold_us; let __nv = __old.wrapping_add((((40 as i32)) as u32)); min_threshold_us = __nv; __nv };
    }
    default_prefill_lines = { let mut x_: i32 = (40 as i32);
let mut n_: u32 = (*(timing)).refresh_rate;
let mut d_: i32 = (60 as i32);
let mut q: i32 = { let __a: i32 = x_; let __b: i32 = d_; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
let mut r: i32 = { let __a: i32 = x_; let __b: i32 = d_; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b };
((((((q) as u32)).wrapping_mul(n_))).wrapping_add({ let __a: u32 = ((((r) as u32)).wrapping_mul(n_)); let __b: u32 = ((d_) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) };
    actual_prefill_lines = (((((*(timing)).v_back_porch).wrapping_add((*(timing)).v_front_porch))).wrapping_add((*(timing)).v_sync_width));
    vtotal = ((actual_prefill_lines).wrapping_add((*(timing)).v_active));
    prefill_lines = { let mut __UNIQUE_ID_x__732: u32 = actual_prefill_lines;
let mut __UNIQUE_ID_y__733: u32 = default_prefill_lines;
{
    {
    }
}
(if ((__UNIQUE_ID_x__732) > (__UNIQUE_ID_y__733)) { __UNIQUE_ID_x__732 } else { __UNIQUE_ID_y__733 }) };
    prefill_time_us = { let mut x_: u32 = frame_time_us;
let mut n_: u32 = prefill_lines;
let mut d_: u32 = vtotal;
let mut q: u32 = { let __a: u32 = x_; let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
let mut r: u32 = { let __a: u32 = x_; let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
((((q).wrapping_mul(n_))).wrapping_add({ let __a: u32 = ((r).wrapping_mul(n_)); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) };
    min_threshold_us = ((min_threshold_us).wrapping_add(prefill_time_us));
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: min threshold time=%d\n\0".as_ptr()) as *const u8), min_threshold_us);
    if ((*(timing)).clk_rate_hz) != 0 {
        dsi_transfer_time_us = ((((frame_time_us) as u64)).wrapping_mul((*(timing)).min_dsi_clk_hz));
        { let mut __base: u32 = (((*(timing)).clk_rate_hz) as u32);
let mut __rem: u32 = (({ let __a: u64 = dsi_transfer_time_us; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
dsi_transfer_time_us = { let __a: u64 = dsi_transfer_time_us; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
        (*(timing)).dsi_transfer_time_us = ((dsi_transfer_time_us) as u32);
    } else {
        if ((*((*(mode)).priv_info)).mdp_transfer_time_us) != 0 {
            max_transfer_us = ((frame_time_us).wrapping_sub(min_threshold_us));
            (*((*(mode)).priv_info)).mdp_transfer_time_us = { let mut __UNIQUE_ID_x__735: u32 = (*((*(mode)).priv_info)).mdp_transfer_time_us;
let mut __UNIQUE_ID_y__736: u32 = max_transfer_us;
{
    {
    }
}
(if ((__UNIQUE_ID_x__735) < (__UNIQUE_ID_y__736)) { __UNIQUE_ID_x__735 } else { __UNIQUE_ID_y__736 }) };
            (*(timing)).dsi_transfer_time_us = (*((*(mode)).priv_info)).mdp_transfer_time_us;
        } else {
            if ((((min_threshold_us) > (frame_threshold_us))) || (((((*((*(mode)).priv_info)).disable_rsc_solver) as i32)) != 0)) {
                frame_threshold_us = min_threshold_us;
            }
            (*(timing)).dsi_transfer_time_us = ((frame_time_us).wrapping_sub(frame_threshold_us));
        }
    }
    (*(timing)).mdp_transfer_time_us = (*(timing)).dsi_transfer_time_us;
    if ((((*((*(mode)).priv_info)).mdp_transfer_time_us) != 0) && (((*(timing)).clk_rate_hz) != 0)) {
        (*(timing)).mdp_transfer_time_us = (*((*(mode)).priv_info)).mdp_transfer_time_us;
    }
    pclk_rate_hz = (((*(timing)).min_dsi_clk_hz).wrapping_mul(((frame_time_us) as u64)));
    { let mut __base: u32 = (*(timing)).dsi_transfer_time_us;
let mut __rem: u32 = (({ let __a: u64 = pclk_rate_hz; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
pclk_rate_hz = { let __a: u64 = pclk_rate_hz; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
    pixel_clk_khz = ((pclk_rate_hz).wrapping_mul((((*(config)).num_data_lanes) as u64)));
    { let mut __base: u32 = (*(mode)).bpp;
let mut __rem: u32 = (({ let __a: u64 = pixel_clk_khz; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
pixel_clk_khz = { let __a: u64 = pixel_clk_khz; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
    (*(display_mode)).pixel_clk_khz = ((pixel_clk_khz) as u32);
    (*(display_mode)).pixel_clk_khz = { let __a: u32 = (*(display_mode)).pixel_clk_khz; let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
}

// source line 5242
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_get_mode(mut panel: *mut dsi_panel, mut index: u32, mut mode: *mut dsi_display_mode, mut topology_override: i32) -> i32 {
    let mut timings_np: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut child_np: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut utils: *mut dsi_parser_utils = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_utils);
    let mut prv_info: *mut dsi_display_mode_priv_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode_priv_info);
    let mut child_idx: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut num_timings: i32 = 0 as i32;
    let mut traffic_mode: i32 = 0 as i32;
    let mut utils_data: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_parse_fail: {
        child_idx = (0 as u32);
        rc = (0 as i32);
        utils_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        if (((!(!(panel).is_null()))) || ((!(!(mode).is_null())))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid params\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
        utils = (((&raw mut (*(panel)).utils)) as *mut dsi_parser_utils);
        prv_info = (*(mode)).priv_info;
        timings_np = (((*(utils)).get_child_by_name).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-display-timings\0".as_ptr()) as *const u8));
        if (!(!(timings_np).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: no display timing nodes defined\n\0".as_ptr()) as *const u8));
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_parse_fail;
        }
        num_timings = (((*(utils)).get_child_count).unwrap_unchecked())(((timings_np) as *const device_node));
        if (((!((num_timings) != 0))) || (((num_timings) > ((32 as i32))))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid count of timing nodes: %d\n\0".as_ptr()) as *const u8), num_timings);
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_parse_fail;
        }
        utils_data = (*(utils)).data;
        traffic_mode = ((((*(panel)).video_config).traffic_mode) as i32);
        {
            child_np = (((*(utils)).get_next_child).unwrap_unchecked())(((timings_np) as *const device_node), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node));
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut device_node = (((*(utils)).get_next_child).unwrap_unchecked())(((timings_np) as *const device_node), child_np); child_np = __v; __v }; }
                if !(((child_np) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node)))) { break '__kf_loop_1; }
                if ((index) != ({ let __old = child_idx; let __nv = (__old).wrapping_add(1); child_idx = __nv; __old })) {
                    continue '__kf_loop_1;
                }
                (*(utils)).data = ((child_np) as *mut core::ffi::c_void);
                if (*(panel)).panel_mode_switch_enabled {
                    if (!(dsi_panel_parse_panel_mode_caps(mode, utils))) {
                        (*(mode)).panel_mode_caps = (*(panel)).panel_mode;
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-info]: panel mode isn't specified in timing[%d]\n\0".as_ptr()) as *const u8), child_idx);
                    }
                } else {
                    (*(mode)).panel_mode_caps = (*(panel)).panel_mode;
                }
                if ((*(panel)).host_config).bpp_switch_enabled {
                    rc = dsi_panel_parse_bpp_mode_caps(mode, utils);
                    if (rc) != 0 {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to parse bpp mode caps, rc=%d\n\0".as_ptr()) as *const u8), rc);
                        break '__lbl_parse_fail;
                    }
                } else {
                    (*(mode)).pixel_format_caps = ((*(panel)).host_config).dst_format;
                }
                (*(mode)).bpp = ((dsi_pixel_format_to_bpp((*(mode)).pixel_format_caps)) as u32);
                rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"cell-index\0".as_ptr()) as *const u8), (((&raw mut (*(mode)).mode_idx)) as *mut u32));
                if (rc) != 0 {
                    (*(mode)).mode_idx = index;
                }
                rc = dsi_panel_parse_timing((((&raw mut (*(mode)).timing)) as *mut dsi_mode_info), utils);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to parse panel timing, rc=%d\n\0".as_ptr()) as *const u8), rc);
                    break '__lbl_parse_fail;
                }
                if ((*(panel)).dyn_clk_caps).dyn_clk_support {
                    rc = dsi_panel_parse_dyn_clk_list(mode, utils, ((*(panel)).dyn_clk_caps).r#type);
                    if (rc) != 0 {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to parse dynamic clk rates, rc=%d\n\0".as_ptr()) as *const u8), rc);
                    }
                }
                rc = dsi_panel_parse_dsc_params(panel, mode, utils);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to parse dsc params, rc=%d\n\0".as_ptr()) as *const u8), rc);
                    break '__lbl_parse_fail;
                }
                rc = dsi_panel_parse_vdc_params(mode, utils, traffic_mode);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to parse vdc params, rc=%d\n\0".as_ptr()) as *const u8), rc);
                    break '__lbl_parse_fail;
                }
                rc = dsi_panel_parse_topology(prv_info, utils, topology_override);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to parse panel topology, rc=%d\n\0".as_ptr()) as *const u8), rc);
                    break '__lbl_parse_fail;
                }
                rc = dsi_panel_parse_cmd_sets(prv_info, utils);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to parse command sets, rc=%d\n\0".as_ptr()) as *const u8), rc);
                    break '__lbl_parse_fail;
                }
                rc = dsi_panel_parse_jitter_config(mode, utils);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to parse panel jitter config, rc=%d\n\0".as_ptr()) as *const u8), rc);
                }
                rc = dsi_panel_parse_phy_timing(mode, utils);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to parse panel phy timings, rc=%d\n\0".as_ptr()) as *const u8), rc);
                    break '__lbl_parse_fail;
                }
                if ((*(panel)).vrr_caps).vrr_support {
                    rc = dsi_panel_parse_freq_step_table(mode, utils);
                    if (rc) != 0 {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Frequency stepping parsing failed, rc=%d\n\0".as_ptr()) as *const u8), rc);
                    }
                }
                rc = dsi_panel_parse_partial_update_caps(mode, utils);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to partial update caps, rc=%d\n\0".as_ptr()) as *const u8), rc);
                }
                rc = mi_dsi_panel_parse_sub_timing((((&raw mut (*(mode)).mi_timing)) as *mut mi_mode_info), utils);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to parse panel mi timing, rc=%d\n\0".as_ptr()) as *const u8), rc);
                }
                rc = mi_dsi_panel_parse_cmd_sets_update(panel, mode);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to parse command sets update, rc=%d\n\0".as_ptr()) as *const u8), rc);
                }
                rc = mi_dsi_panel_parse_dc_fps_config(panel, mode);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to parse dc fps config, rc=%d\n\0".as_ptr()) as *const u8), rc);
                }
            }
        }
    } // label: parse_fail
    (*(utils)).data = utils_data;
    mutex_unlock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 5397
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_get_fps_switch_cmd(mut panel: *mut dsi_panel, mut mode: *mut dsi_display_mode, mut refresh_rate: u32) {
    let mut fps_np: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut timing_np: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut child_np: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut sub_child_np: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut utils: *mut dsi_parser_utils = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_utils);
    let mut fps: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut utils_data: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut set: *mut dsi_panel_cmd_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_panel_cmd_set);
    let mut prv_info: *mut dsi_display_mode_priv_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode_priv_info);
    '__lbl_error: {
        fps = (0 as u32);
        rc = (0 as i32);
        utils_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        if (((!(!(panel).is_null()))) || ((!(!(mode).is_null())))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid params\n\0".as_ptr()) as *const u8));
            return;
        }
        mutex_lock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
        utils = (((&raw mut (*(panel)).utils)) as *mut dsi_parser_utils);
        prv_info = (*(mode)).priv_info;
        utils_data = (*(utils)).data;
        timing_np = (((*(utils)).get_child_by_name).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-display-timings\0".as_ptr()) as *const u8));
        if (!(!(timing_np).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: no display timing_np nodes defined\n\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        {
            child_np = (((*(utils)).get_next_child).unwrap_unchecked())(((timing_np) as *const device_node), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node));
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut device_node = (((*(utils)).get_next_child).unwrap_unchecked())(((timing_np) as *const device_node), child_np); child_np = __v; __v }; }
                if !(((child_np) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node)))) { break '__kf_loop_1; }
                (*(utils)).data = ((child_np) as *mut core::ffi::c_void);
                fps_np = (((*(utils)).get_child_by_name).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-dfps-commands\0".as_ptr()) as *const u8));
                if (!(!(fps_np).is_null())) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: no display fps nodes defined\n\0".as_ptr()) as *const u8));
                    break '__lbl_error;
                }
                {
                    sub_child_np = (((*(utils)).get_next_child).unwrap_unchecked())(((fps_np) as *const device_node), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node));
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut device_node = (((*(utils)).get_next_child).unwrap_unchecked())(((fps_np) as *const device_node), sub_child_np); sub_child_np = __v; __v }; }
                        if !(((sub_child_np) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node)))) { break '__kf_loop_2; }
                        (*(utils)).data = ((sub_child_np) as *mut core::ffi::c_void);
                        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,dsi-fps-value\0".as_ptr()) as *const u8), (((&raw mut (fps))) as *mut u32));
                        if (rc) != 0 {
                            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to read qcom,dsi-fps-value, rc=%d\n\0".as_ptr()) as *const u8), rc);
                            break '__lbl_error;
                        }
                        if ((fps) != (refresh_rate)) {
                            continue '__kf_loop_2;
                        }
                        set = (((((((&raw mut (*(prv_info)).cmd_sets)) as *mut dsi_panel_cmd_set)).wrapping_offset(((40 as i32)) as isize))) as *mut dsi_panel_cmd_set);
                        rc = dsi_panel_parse_cmd_sets_sub(set, (((40 as i32)) as u32), utils);
                        if (rc) != 0 {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: failed to parse fps switch command %d\n\0".as_ptr()) as *const u8), rc);
                        }
                        set = (((((((&raw mut (*(prv_info)).cmd_sets)) as *mut dsi_panel_cmd_set)).wrapping_offset(((4 as i32)) as isize))) as *mut dsi_panel_cmd_set);
                        rc = dsi_panel_parse_cmd_sets_sub(set, (((4 as i32)) as u32), utils);
                        if (rc) != 0 {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: failed to parse post panel on command %d\n\0".as_ptr()) as *const u8), rc);
                        }
                    }
                }
            }
        }
    } // label: error
    (*(utils)).data = utils_data;
    mutex_unlock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
}

// source line 5475
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_get_host_cfg_for_mode(mut panel: *mut dsi_panel, mut mode: *mut dsi_display_mode, mut config: *mut dsi_host_config) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut dyn_clk_caps: *mut dsi_dyn_clk_caps = (((&raw mut (*(panel)).dyn_clk_caps)) as *mut dsi_dyn_clk_caps);
    if (((((!(!(panel).is_null()))) || ((!(!(mode).is_null()))))) || ((!(!(config).is_null())))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid params\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    (*(config)).panel_mode = (*(panel)).panel_mode;
    memcpy((((((&raw mut (*(config)).common_config)) as *mut dsi_host_common_cfg)) as *mut core::ffi::c_void), (((((&raw mut (*(panel)).host_config)) as *mut dsi_host_common_cfg)) as *const core::ffi::c_void), (100u64));
    if (((*(panel)).panel_mode) == ((((1 as i32)) as u32))) {
        memcpy((((((&raw mut ((*(config)).u).video_engine)) as *mut dsi_video_engine_cfg)) as *mut core::ffi::c_void), (((((&raw mut (*(panel)).video_config)) as *mut dsi_video_engine_cfg)) as *const core::ffi::c_void), (16u64));
    } else {
        memcpy((((((&raw mut ((*(config)).u).cmd_engine)) as *mut dsi_cmd_engine_cfg)) as *mut core::ffi::c_void), (((((&raw mut (*(panel)).cmd_config)) as *mut dsi_cmd_engine_cfg)) as *const core::ffi::c_void), (20u64));
    }
    memcpy((((((&raw mut (*(config)).video_timing)) as *mut dsi_mode_info)) as *mut core::ffi::c_void), (((((&raw mut (*(mode)).timing)) as *mut dsi_mode_info)) as *const core::ffi::c_void), (152u64));
    ((*(config)).video_timing).mdp_transfer_time_us = (*((*(mode)).priv_info)).mdp_transfer_time_us;
    ((*(config)).video_timing).dsc_enabled = (*((*(mode)).priv_info)).dsc_enabled;
    ((*(config)).video_timing).dsc = (((&raw mut (*((*(mode)).priv_info)).dsc)) as *mut msm_display_dsc_info);
    ((*(config)).video_timing).vdc_enabled = (*((*(mode)).priv_info)).vdc_enabled;
    ((*(config)).video_timing).vdc = (((&raw mut (*((*(mode)).priv_info)).vdc)) as *mut msm_display_vdc_info);
    (*(config)).esync_enabled = ((*(panel)).esync_caps).esync_support;
    if (*(dyn_clk_caps)).dyn_clk_support {
        (*(config)).bit_clk_rate_hz_override = ((*(mode)).timing).clk_rate_hz;
    } else {
        (*(config)).bit_clk_rate_hz_override = (*((*(mode)).priv_info)).clk_rate_hz;
    }
    (*(config)).esc_clk_rate_hz = (((19200000 as i32)) as u64);
    mutex_unlock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    return rc;
}

// source line 5522
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_pre_prepare(mut panel: *mut dsi_panel) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        if (!(!(panel).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid params\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
        rc = dsi_panel_power_on(panel);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] panel power on failed, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
            break '__lbl_error;
        }
    } // label: error
    mutex_unlock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 5550
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_update_pps(mut panel: *mut dsi_panel) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut set: *mut dsi_panel_cmd_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_panel_cmd_set);
    let mut priv_info: *mut dsi_display_mode_priv_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode_priv_info);
    '__lbl_error: {
        rc = (0 as i32);
        set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_panel_cmd_set);
        priv_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode_priv_info);
        if (((!(!(panel).is_null()))) || ((!(!((*(panel)).cur_mode).is_null())))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid params\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
        priv_info = (*((*(panel)).cur_mode)).priv_info;
        set = (((((((&raw mut (*(priv_info)).cmd_sets)) as *mut dsi_panel_cmd_set)).wrapping_offset(((19 as i32)) as isize))) as *mut dsi_panel_cmd_set);
        if (*(priv_info)).dsc_enabled {
            dsi_dsc_create_pps_buf_cmd((((&raw mut (*(priv_info)).dsc)) as *mut msm_display_dsc_info), (((&raw mut (*(panel)).dce_pps_cmd)) as *mut u8), (0 as i32), (((128 as i32)) as u32));
        } else {
            if (*(priv_info)).vdc_enabled {
                dsi_vdc_create_pps_buf_cmd((((&raw mut (*(priv_info)).vdc)) as *mut msm_display_vdc_info), (((&raw mut (*(panel)).dce_pps_cmd)) as *mut u8), (0 as i32), (((128 as i32)) as u32));
            }
        }
        if ((((((*(priv_info)).dsc_enabled) as i32)) != 0) || (((((*(priv_info)).vdc_enabled) as i32)) != 0)) {
            rc = dsi_panel_create_cmd_packets((((((&raw mut (*(panel)).dce_pps_cmd)) as *mut u8)) as *const u8), (((135 as i32)) as u32), (((1 as i32)) as u32), (*(set)).cmds);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to create cmd packets, rc=%d\n\0".as_ptr()) as *const u8), rc);
                break '__lbl_error;
            }
        }
        rc = dsi_panel_tx_cmd_set(panel, (((19 as i32)) as u32), ((0 as i32)) != 0);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to send DSI_CMD_SET_PPS cmds, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
        }
        dsi_panel_destroy_cmd_packets(set);
    } // label: error
    mutex_unlock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 5597
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_set_lp1(mut panel: *mut dsi_panel) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut mi_cfg: *mut mi_dsi_panel_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mi_dsi_panel_cfg);
    '__lbl_exit: {
        rc = (0 as i32);
        display = mi_get_primary_dsi_display();
        if (!(!(panel).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid params\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        mi_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mi_dsi_panel_cfg);
        mi_cfg = (((&raw mut (*(panel)).mi_cfg)) as *mut mi_dsi_panel_cfg);
        mutex_lock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
        if (!((*(panel)).panel_initialized)) {
            break '__lbl_exit;
        }
        if (((((dsi_panel_is_type_oled(panel)) as i32)) != 0) && ((((*(panel)).power_mode) != ((2 as i32))))) {
            dsi_pwr_panel_regulator_mode_set((((&raw mut (*(panel)).power_info)) as *mut dsi_regulator_info), ((b"ibb\0".as_ptr()) as *const u8), (4 as i32));
        }
        rc = dsi_panel_tx_cmd_set(panel, (((16 as i32)) as u32), ((0 as i32)) != 0);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to send DSI_CMD_SET_LP1 cmd, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
        }
        if ((mi_get_panel_id_by_dsi_panel(panel)) == ((((6 as i32)) as u32))) {
            if ((((*(panel)).mi_cfg).panel_state) == ((2 as i32))) {
                rc = dsi_panel_tx_cmd_set(panel, (((47 as i32)) as u32), ((0 as i32)) != 0);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to send DSI_CMD_SET_MI_DOZE_HBM_NOLP cmd, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
                }
            } else {
                if ((((*(panel)).mi_cfg).panel_state) == ((3 as i32))) {
                    rc = dsi_panel_tx_cmd_set(panel, (((48 as i32)) as u32), ((0 as i32)) != 0);
                    if (rc) != 0 {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to send DSI_CMD_SET_MI_DOZE_LBM_NOLP cmd, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
                    }
                }
            }
        }
        if ((*((((&raw mut (*(mi_cfg)).feature_val)) as *mut i32)).wrapping_offset(((35 as i32)) as isize))) != 0 {
            if ((((mi_get_panel_id(((*(panel)).mi_cfg).mi_panel_id)) == ((((3 as i32)) as u32)))) || (((mi_get_panel_id(((*(panel)).mi_cfg).mi_panel_id)) == ((((1 as i32)) as u32))))) {
                rc = dsi_panel_tx_cmd_set(panel, (((41 as i32)) as u32), ((0 as i32)) != 0);
                (*((((&raw mut ((*(panel)).mi_cfg).feature_val)) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (1 as i32);
            }
        }
    } // label: exit
    mutex_unlock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    (0 as i32);
    mi_dsi_display_wakeup_pending_doze_work(display);
    return rc;
    0 as i32
}

// source line 5665
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_set_lp2(mut panel: *mut dsi_panel) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut need_set_doze: bool = false;
    '__lbl_exit: {
        rc = (0 as i32);
        need_set_doze = ((0 as i32)) != 0;
        if (!(!(panel).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid params\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
        if (!((*(panel)).panel_initialized)) {
            break '__lbl_exit;
        }
        if ((((((*(panel)).mi_cfg).panel_state) == ((2 as i32)))) || (((((*(panel)).mi_cfg).panel_state) == ((3 as i32))))) {
            if ((mi_get_panel_id_by_dsi_panel(panel)) == ((((6 as i32)) as u32))) {
                if ((((*(panel)).mi_cfg).panel_state) == ((2 as i32))) {
                    rc = dsi_panel_tx_cmd_set(panel, (((49 as i32)) as u32), ((0 as i32)) != 0);
                    if (rc) != 0 {
                        { {
}
_printk(((b"\x013[%s] failed to send DSI_CMD_SET_MI_DOZE_SUSPEND_HBM cmd, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).r#type, rc) };
                    } else {
                        (0 as i32);
                    }
                } else {
                    if ((((*(panel)).mi_cfg).panel_state) == ((3 as i32))) {
                        rc = dsi_panel_tx_cmd_set(panel, (((50 as i32)) as u32), ((0 as i32)) != 0);
                        if (rc) != 0 {
                            { {
}
_printk(((b"\x013[%s] failed to send DSI_CMD_SET_MI_DOZE_SUSPEND_LBM cmd, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).r#type, rc) };
                        } else {
                            (0 as i32);
                        }
                    }
                }
            } else {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-info]: panel already in aod mode, skip set DSI_CMD_SET_LP2\n\0".as_ptr()) as *const u8));
                break '__lbl_exit;
            }
        } else {
            if (!((((*(panel)).mi_cfg).fullscreen_aod_status) != 0)) {
                need_set_doze = ((1 as i32)) != 0;
            }
        }
        rc = dsi_panel_tx_cmd_set(panel, (((17 as i32)) as u32), ((0 as i32)) != 0);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to send DSI_CMD_SET_LP2 cmd, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
        }
    } // label: exit
    mutex_unlock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    if need_set_doze {
        mi_dsi_panel_set_doze_brightness(panel, ((*(panel)).mi_cfg).doze_brightness);
    }
    (0 as i32);
    return rc;
    0 as i32
}

// source line 5724
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_set_lp2_load(mut panel: *mut dsi_panel, mut enable: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_exit: {
        rc = (0 as i32);
        if (!(!(panel).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid params\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
        if (!((*(panel)).panel_initialized)) {
            break '__lbl_exit;
        }
        rc = dsi_pwr_set_lp2_load((((&raw mut (*(panel)).power_info)) as *mut dsi_regulator_info), enable);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to set panel lp2 vreg, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
        }
    } // label: exit
    mutex_unlock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 5747
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_set_nolp(mut panel: *mut dsi_panel) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut mi_cfg: *mut mi_dsi_panel_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mi_dsi_panel_cfg);
    '__lbl_exit: {
        rc = (0 as i32);
        if (!(!(panel).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid params\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        mi_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mi_dsi_panel_cfg);
        mi_cfg = (((&raw mut (*(panel)).mi_cfg)) as *mut mi_dsi_panel_cfg);
        mutex_lock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
        if (!((*(panel)).panel_initialized)) {
            break '__lbl_exit;
        }
        if (((((dsi_panel_is_type_oled(panel)) as i32)) != 0) && ((((((*(panel)).power_mode) == ((1 as i32)))) || ((((*(panel)).power_mode) == ((2 as i32))))))) {
            dsi_pwr_panel_regulator_mode_set((((&raw mut (*(panel)).power_info)) as *mut dsi_regulator_info), ((b"ibb\0".as_ptr()) as *const u8), (2 as i32));
        }
        match ((mi_get_panel_id(((*(panel)).mi_cfg).mi_panel_id)) as i128) {
            1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 => '__kf_sw_1: {
                rc = mi_dsi_panel_set_nolp_locked(panel);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                rc = dsi_panel_tx_cmd_set(panel, (((18 as i32)) as u32), ((0 as i32)) != 0);
                break '__kf_sw_1;
            },
        }
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to send DSI_CMD_SET_NOLP cmd, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
        }
        if ((*((((&raw mut (*(mi_cfg)).feature_val)) as *mut i32)).wrapping_offset(((35 as i32)) as isize))) != 0 {
            if ((((mi_get_panel_id(((*(panel)).mi_cfg).mi_panel_id)) == ((((3 as i32)) as u32)))) || (((mi_get_panel_id(((*(panel)).mi_cfg).mi_panel_id)) == ((((1 as i32)) as u32))))) {
                rc = dsi_panel_tx_cmd_set(panel, (((42 as i32)) as u32), ((0 as i32)) != 0);
                (*((((&raw mut ((*(panel)).mi_cfg).feature_val)) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (0 as i32);
            }
        }
    } // label: exit
    ((*(panel)).mi_cfg).panel_state = (1 as i32);
    ((*(panel)).mi_cfg).doze_brightness = (0 as u32);
    ((*(panel)).mi_cfg).aod_enter_flags = ((0 as i32)) != 0;
    ((*(panel)).mi_cfg).aod_exit_flags = ((0 as i32)) != 0;
    mutex_unlock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    (0 as i32);
    return rc;
    0 as i32
}

// source line 5817
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_prepare(mut panel: *mut dsi_panel) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        if (!(!(panel).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid params\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
        if (*(panel)).lp11_init {
            rc = dsi_panel_reset(panel);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] panel reset failed, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
                break '__lbl_error;
            }
        }
        rc = dsi_panel_tx_cmd_set(panel, (0 as u32), ((0 as i32)) != 0);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to send DSI_CMD_SET_PRE_ON cmds, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
            break '__lbl_error;
        }
    } // label: error
    mutex_unlock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 5858
unsafe extern "C" fn dsi_panel_roi_prepare_dcs_cmds(mut set: *mut dsi_panel_cmd_set, mut roi: *mut dsi_rect, mut ctrl_idx: i32, mut unicast: i32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut caset: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut paset: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static ROI_CMD_LEN: i32 = (5 as i32);
    '__lbl_exit: {
        '__lbl_error_free_mem: {
            rc = (0 as i32);
            (*(set)).cmds = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_cmd_desc);
            caset = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((ROI_CMD_LEN) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((ROI_CMD_LEN) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
            if (!(!(caset).is_null())) {
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_exit;
            }
            (*(caset).wrapping_offset(((0 as i32)) as isize)) = (((42 as i32)) as u8);
            (*(caset).wrapping_offset(((1 as i32)) as isize)) = (((((((((*(roi)).x) as i32)) & ((65280 as i32)))) >> (((8 as i32)) as u32))) as u8);
            (*(caset).wrapping_offset(((2 as i32)) as isize)) = (((((((*(roi)).x) as i32)) & ((255 as i32)))) as u8);
            (*(caset).wrapping_offset(((3 as i32)) as isize)) = (((((((((((((*(roi)).x) as i32)).wrapping_sub((1 as i32)))).wrapping_add((((*(roi)).w) as i32)))) & ((65280 as i32)))) >> (((8 as i32)) as u32))) as u8);
            (*(caset).wrapping_offset(((4 as i32)) as isize)) = (((((((((((*(roi)).x) as i32)).wrapping_sub((1 as i32)))).wrapping_add((((*(roi)).w) as i32)))) & ((255 as i32)))) as u8);
            paset = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof(((ROI_CMD_LEN) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof(((ROI_CMD_LEN) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut u8);
            if (!(!(paset).is_null())) {
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_error_free_mem;
            }
            (*(paset).wrapping_offset(((0 as i32)) as isize)) = (((43 as i32)) as u8);
            (*(paset).wrapping_offset(((1 as i32)) as isize)) = (((((((((*(roi)).y) as i32)) & ((65280 as i32)))) >> (((8 as i32)) as u32))) as u8);
            (*(paset).wrapping_offset(((2 as i32)) as isize)) = (((((((*(roi)).y) as i32)) & ((255 as i32)))) as u8);
            (*(paset).wrapping_offset(((3 as i32)) as isize)) = (((((((((((((*(roi)).y) as i32)).wrapping_sub((1 as i32)))).wrapping_add((((*(roi)).h) as i32)))) & ((65280 as i32)))) >> (((8 as i32)) as u32))) as u8);
            (*(paset).wrapping_offset(((4 as i32)) as isize)) = (((((((((((*(roi)).y) as i32)).wrapping_sub((1 as i32)))).wrapping_add((((*(roi)).h) as i32)))) & ((255 as i32)))) as u8);
            (*(set)).r#type = (((20 as i32)) as u32);
            (*(set)).state = (0 as u32);
            (*(set)).count = (((2 as i32)) as u32);
            (*(set)).cmds = (({ { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = _kmalloc_array_noprof((((*(set)).count) as u64), (64u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__3 = _kmalloc_array_noprof((((*(set)).count) as u64), (64u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__3 } }) as *mut dsi_cmd_desc);
            if (!(!((*(set)).cmds).is_null())) {
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_error_free_mem;
            }
            (((*((*(set)).cmds).wrapping_offset(((0 as i32)) as isize))).msg).channel = (0 as u8);
            (((*((*(set)).cmds).wrapping_offset(((0 as i32)) as isize))).msg).r#type = (((57 as i32)) as u8);
            (((*((*(set)).cmds).wrapping_offset(((0 as i32)) as isize))).msg).flags = (((if (unicast) != 0 { (128 as u64) } else { (0 as u64) })) as u16);
            { let __lp = ((&raw mut (((*((*(set)).cmds).wrapping_offset(((0 as i32)) as isize))).msg).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((64 as u64)) as u16))); *__lp = __nv; __nv };
            (((*((*(set)).cmds).wrapping_offset(((0 as i32)) as isize))).msg).tx_len = ((ROI_CMD_LEN) as u64);
            (((*((*(set)).cmds).wrapping_offset(((0 as i32)) as isize))).msg).tx_buf = ((caset) as *const core::ffi::c_void);
            (((*((*(set)).cmds).wrapping_offset(((0 as i32)) as isize))).msg).rx_len = (0 as u64);
            (((*((*(set)).cmds).wrapping_offset(((0 as i32)) as isize))).msg).rx_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            ((*((*(set)).cmds).wrapping_offset(((0 as i32)) as isize))).last_command = ((0 as i32)) != 0;
            ((*((*(set)).cmds).wrapping_offset(((0 as i32)) as isize))).post_wait_ms = (0 as u32);
            ((*((*(set)).cmds).wrapping_offset(((0 as i32)) as isize))).ctrl = (((if (unicast) != 0 { ctrl_idx } else { (0 as i32) })) as u32);
            (((*((*(set)).cmds).wrapping_offset(((1 as i32)) as isize))).msg).channel = (0 as u8);
            (((*((*(set)).cmds).wrapping_offset(((1 as i32)) as isize))).msg).r#type = (((57 as i32)) as u8);
            (((*((*(set)).cmds).wrapping_offset(((1 as i32)) as isize))).msg).flags = (((if (unicast) != 0 { (128 as u64) } else { (0 as u64) })) as u16);
            (((*((*(set)).cmds).wrapping_offset(((1 as i32)) as isize))).msg).tx_len = ((ROI_CMD_LEN) as u64);
            (((*((*(set)).cmds).wrapping_offset(((1 as i32)) as isize))).msg).tx_buf = ((paset) as *const core::ffi::c_void);
            (((*((*(set)).cmds).wrapping_offset(((1 as i32)) as isize))).msg).rx_len = (0 as u64);
            (((*((*(set)).cmds).wrapping_offset(((1 as i32)) as isize))).msg).rx_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            ((*((*(set)).cmds).wrapping_offset(((1 as i32)) as isize))).last_command = ((1 as i32)) != 0;
            ((*((*(set)).cmds).wrapping_offset(((1 as i32)) as isize))).post_wait_ms = (0 as u32);
            ((*((*(set)).cmds).wrapping_offset(((1 as i32)) as isize))).ctrl = (((if (unicast) != 0 { ctrl_idx } else { (0 as i32) })) as u32);
            break '__lbl_exit;
        } // label: error_free_mem
        kfree(((caset) as *const core::ffi::c_void));
        kfree(((paset) as *const core::ffi::c_void));
        kfree((((*(set)).cmds) as *const core::ffi::c_void));
    } // label: exit
    return rc;
    0 as i32
}

// source line 5934
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_send_qsync_on_dcs(mut panel: *mut dsi_panel, mut ctrl_idx: i32) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(panel).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid params\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: ctrl:%d qsync on\n\0".as_ptr()) as *const u8), ctrl_idx);
    if ((mi_get_panel_id(((*(panel)).mi_cfg).mi_panel_id)) == ((((4 as i32)) as u32))) {
        mi_dsi_update_switch_cmd_O3(panel, (((3 as i32)) as u32), (((23 as i32)) as u32));
    }
    rc = dsi_panel_tx_cmd_set(panel, (((23 as i32)) as u32), ((0 as i32)) != 0);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to send DSI_CMD_SET_QSYNC_ON cmds rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
    }
    (*(panel)).qsync_enable = ((1 as i32)) != 0;
    mutex_unlock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    return rc;
}

// source line 5967
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_send_qsync_off_dcs(mut panel: *mut dsi_panel, mut ctrl_idx: i32) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(panel).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid params\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: ctrl:%d qsync off\n\0".as_ptr()) as *const u8), ctrl_idx);
    rc = dsi_panel_tx_cmd_set(panel, (((24 as i32)) as u32), ((0 as i32)) != 0);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to send DSI_CMD_SET_QSYNC_OFF cmds rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
    }
    (*(panel)).qsync_enable = ((0 as i32)) != 0;
    if (*(panel)).pending_backlight_by_qsync {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-info]: ctrl:%d qsync off, restore the skip bl!\n\0".as_ptr()) as *const u8), ctrl_idx);
        dsi_panel_update_backlight(panel, ((*(panel)).mi_cfg).last_bl_level);
        (*(panel)).pending_backlight_by_qsync = ((0 as i32)) != 0;
    }
    mutex_unlock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    return rc;
}

// source line 5998
unsafe extern "C" fn dsi_panel_prepare_cmd(mut panel: *mut dsi_panel, mut params: *mut msm_display_conn_params, mut r#type: u32, mut last_command: bool) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut set: *mut dsi_panel_cmd_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_panel_cmd_set);
    let mut priv_info: *mut dsi_display_mode_priv_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode_priv_info);
    if (((!(!(panel).is_null()))) || ((!(!((*(panel)).cur_mode).is_null())))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    priv_info = (*((*(panel)).cur_mode)).priv_info;
    set = (((((((&raw mut (*(priv_info)).cmd_sets)) as *mut dsi_panel_cmd_set)).wrapping_offset((r#type) as isize))) as *mut dsi_panel_cmd_set);
    if (!(!((*(set)).cmds).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_panel_prepare_cmd\0".as_ptr()) as *const u8), (6020 as i32), ((-1i128) as i32), (*(set)).count, r#type, ((last_command) as i32), (3235823343 as u32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(set)).count))) { break '__kf_loop_1; }
            ((*((*(set)).cmds).wrapping_offset((i) as isize))).last_command = last_command;
            if (((!(last_command))) || (((((i) as u32)) < ((((*(set)).count).wrapping_sub((((1 as i32)) as u32))))))) {
                { let __lp = ((&raw mut (((*((*(set)).cmds).wrapping_offset((i) as isize))).msg).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((64 as u64)) as u16))); *__lp = __nv; __nv };
            } else {
                { let __lp = ((&raw mut (((*((*(set)).cmds).wrapping_offset((i) as isize))).msg).flags)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((64 as u64)))) as u16))); *__lp = __nv; __nv };
            }
        }
    }
    return (0 as i32);
}

// source line 6033
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_send_cmd(mut panel: *mut dsi_panel, mut params: *mut msm_display_conn_params, mut r#type: u32, mut last_command: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut peripheral_flush: bool = ((0 as i32)) != 0;
    if (!(!(panel).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid params panel NULL\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: Send command %x\n\0".as_ptr()) as *const u8), r#type);
    mutex_lock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    if ((!(params).is_null()) && (((((*(params)).peripheral_flush) as i32)) != 0)) {
        peripheral_flush = ((1 as i32)) != 0;
    }
    dsi_panel_prepare_cmd(panel, params, r#type, last_command);
    rc = dsi_panel_tx_cmd_set(panel, r#type, peripheral_flush);
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_panel_send_cmd\0".as_ptr()) as *const u8), (6055 as i32), ((-1i128) as i32), ((peripheral_flush) as i32), r#type, rc, (3235823343 as u32));
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to send cmd type %x rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, r#type, rc);
    }
    mutex_unlock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    return rc;
}

// source line 6065
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_send_roi_dcs(mut panel: *mut dsi_panel, mut ctrl_idx: i32, mut roi: *mut dsi_rect) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut set: *mut dsi_panel_cmd_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_panel_cmd_set);
    let mut priv_info: *mut dsi_display_mode_priv_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode_priv_info);
    if (((!(!(panel).is_null()))) || ((!(!((*(panel)).cur_mode).is_null())))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    priv_info = (*((*(panel)).cur_mode)).priv_info;
    set = (((((((&raw mut (*(priv_info)).cmd_sets)) as *mut dsi_panel_cmd_set)).wrapping_offset(((20 as i32)) as isize))) as *mut dsi_panel_cmd_set);
    rc = dsi_panel_roi_prepare_dcs_cmds(set, roi, ctrl_idx, (1 as i32));
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to prepare DSI_CMD_SET_ROI cmds, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
        return rc;
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%s] send roi x %d y %d w %d h %d\n\0".as_ptr()) as *const u8), (*(panel)).name, (((*(roi)).x) as i32), (((*(roi)).y) as i32), (((*(roi)).w) as i32), (((*(roi)).h) as i32));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_panel_send_roi_dcs\0".as_ptr()) as *const u8), (6088 as i32), ((-1i128) as i32), (((*(roi)).x) as i32), (((*(roi)).y) as i32), (((*(roi)).w) as i32), (((*(roi)).h) as i32), (3235823343 as u32));
    mutex_lock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    rc = dsi_panel_tx_cmd_set(panel, (((20 as i32)) as u32), ((0 as i32)) != 0);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to send DSI_CMD_SET_ROI cmds, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
    }
    mutex_unlock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    dsi_panel_destroy_cmd_packets(set);
    dsi_panel_dealloc_cmd_packets(set);
    return rc;
}

// source line 6105
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_dcs_cmd_tx(mut panel: *mut dsi_panel, mut cmd: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(panel).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    rc = dsi_panel_tx_cmd_set(panel, cmd, ((0 as i32)) != 0);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to send cmds %d, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, cmd, rc);
    }
    mutex_unlock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    return rc;
}

// source line 6191
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_switch_cmd_mode_out(mut panel: *mut dsi_panel) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(panel).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    rc = dsi_panel_tx_cmd_set(panel, (((14 as i32)) as u32), ((0 as i32)) != 0);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to send DSI_CMD_SET_CMD_SWITCH_OUT cmds, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
    }
    mutex_unlock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    return rc;
}

// source line 6211
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_switch_video_mode_out(mut panel: *mut dsi_panel) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(panel).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    rc = dsi_panel_tx_cmd_set(panel, (((12 as i32)) as u32), ((0 as i32)) != 0);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to send DSI_CMD_SET_VID_SWITCH_OUT cmds, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
    }
    mutex_unlock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    return rc;
}

// source line 6231
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_switch_video_mode_in(mut panel: *mut dsi_panel) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(panel).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    rc = dsi_panel_tx_cmd_set(panel, (((11 as i32)) as u32), ((0 as i32)) != 0);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to send DSI_CMD_SET_VID_SWITCH_IN cmds, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
    }
    mutex_unlock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    return rc;
}

// source line 6251
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_switch_cmd_mode_in(mut panel: *mut dsi_panel) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(panel).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    rc = dsi_panel_tx_cmd_set(panel, (((13 as i32)) as u32), ((0 as i32)) != 0);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to send DSI_CMD_SET_CMD_SWITCH_IN cmds, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
    }
    mutex_unlock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    return rc;
}

// source line 6271
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_switch(mut panel: *mut dsi_panel) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut mi_cfg: *mut mi_dsi_panel_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mi_dsi_panel_cfg);
    let mut mi_timing: *mut mi_mode_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mi_mode_info);
    if (!(!(panel).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    mi_cfg = (((&raw mut (*(panel)).mi_cfg)) as *mut mi_dsi_panel_cfg);
    mi_timing = (((&raw mut (*((*(panel)).cur_mode)).mi_timing)) as *mut mi_mode_info);
    if ((mi_get_panel_id((*(mi_cfg)).mi_panel_id)) == ((((4 as i32)) as u32))) {
        mi_dsi_set_switch_cmd_before(panel, (((*(mi_timing)).ddic_mode) as i32));
        mi_dsi_update_switch_cmd_O3(panel, (((2 as i32)) as u32), (((21 as i32)) as u32));
    }
    if ((((mi_get_panel_id((*(mi_cfg)).mi_panel_id)) == ((((4 as i32)) as u32)))) && ((((((((*(mi_cfg)).last_refresh_rate) == ((((1 as i32)) as u32)))) && ((((*(mi_timing)).ddic_mode) == ((((2 as i32)) as u32)))))) || ((((((((*(mi_timing)).ddic_mode) == ((((1 as i32)) as u32)))) && ((((*(mi_timing)).ddic_min_refresh_rate) == ((((1 as i32)) as u32)))))) && ((((*(mi_cfg)).last_fps_mode) == ((((2 as i32)) as u32))))))))) {
        (0 as i32);
    } else {
        rc = dsi_panel_tx_cmd_set(panel, (((21 as i32)) as u32), ((0 as i32)) != 0);
    }
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to send DSI_CMD_SET_TIMING_SWITCH cmds, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
    }
    if (((*(mi_timing)).ddic_mode) == ((0 as u32))) {
        (*(mi_cfg)).last_refresh_rate = ((*((*(panel)).cur_mode)).timing).refresh_rate;
    } else {
        if (((*(mi_timing)).ddic_mode) == ((((1 as i32)) as u32))) {
            (*(mi_cfg)).last_refresh_rate = (*(mi_timing)).ddic_min_refresh_rate;
        } else {
            if (((((*(mi_timing)).ddic_mode) == ((((2 as i32)) as u32)))) || ((((*(mi_timing)).ddic_mode) == ((((3 as i32)) as u32))))) {
                (*(mi_cfg)).last_refresh_rate = (*(mi_timing)).sf_refresh_rate;
            }
        }
    }
    (*(mi_cfg)).last_fps_mode = (*(mi_timing)).ddic_mode;
    mutex_unlock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    (0 as i32);
    return rc;
}

// source line 6325
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_post_switch(mut panel: *mut dsi_panel) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(panel).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    rc = dsi_panel_tx_cmd_set(panel, (((22 as i32)) as u32), ((0 as i32)) != 0);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to send DSI_CMD_SET_POST_TIMING_SWITCH cmds, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
    }
    mutex_unlock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    return rc;
}

// source line 6345
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_enable(mut panel: *mut dsi_panel) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        if (!(!(panel).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
        if ((*(panel)).mi_cfg).ddic_round_corner_enabled {
            rc = mi_dsi_panel_set_round_corner_locked(panel, ((1 as i32)) != 0);
            (0 as i32);
            if (rc) != 0 {
                { {
}
_printk(((b"\x013[%s] failed to send ROUND_CORNER cmds, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).r#type, rc) };
            }
        } else {
            (0 as i32);
        }
        rc = dsi_panel_tx_cmd_set(panel, (((1 as i32)) as u32), ((0 as i32)) != 0);
        if (((((((*(panel)).mi_cfg).read_gamma_success) as i32)) != 0) && (((((mi_get_panel_id_by_dsi_panel(panel)) == ((((3 as i32)) as u32)))) || (((mi_get_panel_id_by_dsi_panel(panel)) == ((((1 as i32)) as u32))))))) {
            mi_dsi_panel_update_gamma_param(panel, (((18 as i32)) as u32), (((98 as i32)) as u32));
            { let __old = rc; let __nv = (__old | (dsi_panel_tx_cmd_set(panel, (((98 as i32)) as u32), ((0 as i32)) != 0))); rc = __nv; __nv };
        }
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to send DSI_CMD_SET_ON cmds, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
            break '__lbl_error;
        }
        if (((*(panel)).panel_mode) == ((((2 as i32)) as u32))) {
            rc = dsi_panel_tx_cmd_set(panel, (((3 as i32)) as u32), ((0 as i32)) != 0);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to send DSI_CMD_SET_CMD_ON cmds, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
                break '__lbl_error;
            }
        } else {
            if (((*(panel)).panel_mode) == ((((1 as i32)) as u32))) {
                rc = dsi_panel_tx_cmd_set(panel, (((2 as i32)) as u32), ((0 as i32)) != 0);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to send DSI_CMD_SET_VID_ON cmds, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
                    break '__lbl_error;
                }
            }
        }
        (*(panel)).panel_initialized = ((1 as i32)) != 0;
        ((*(panel)).mi_cfg).timestamp_panelon = get_jiffies_64();
        ((*(panel)).mi_cfg).panel_state = (1 as i32);
        if ((*(panel)).mi_cfg).flatmode_default_on_enabled {
            (*((((&raw mut ((*(panel)).mi_cfg).feature_val)) as *mut i32)).wrapping_offset(((6 as i32)) as isize)) = (1 as i32);
            (((*(panel)).mi_cfg).flat_cfg).cur_flat_state = (1 as i32);
        }
        if ((mi_get_panel_id(((*(panel)).mi_cfg).mi_panel_id)) == ((((4 as i32)) as u32))) {
            (*((((&raw mut ((*(panel)).mi_cfg).feature_val)) as *mut i32)).wrapping_offset(((8 as i32)) as isize)) = (1 as i32);
            mi_disp_feature_event_notify_by_type(mi_get_disp_id((*(panel)).r#type), (((8 as i32)) as u32), (((4u64)) as u32), (((*((((&raw mut ((*(panel)).mi_cfg).feature_val)) as *mut i32)).wrapping_offset(((8 as i32)) as isize))) as u64));
        }
        if (((((((*(panel)).mi_cfg).dc_feature_enable) as i32)) != 0) && ((((*((((&raw mut ((*(panel)).mi_cfg).feature_val)) as *mut i32)).wrapping_offset(((8 as i32)) as isize))) == ((1 as i32))))) {
            mi_dsi_panel_set_dc_mode_locked(panel, ((1 as i32)) != 0);
        }
        if ((((((((mi_get_panel_id_by_dsi_panel(panel)) == ((((3 as i32)) as u32)))) || (((mi_get_panel_id_by_dsi_panel(panel)) == ((((6 as i32)) as u32)))))) || (((mi_get_panel_id_by_dsi_panel(panel)) == ((((1 as i32)) as u32)))))) && (((((((*(panel)).id_config).build_id) as i32)) < ((32 as i32))))) {
            rc = mi_dsi_panel_csc_by_temper_comp_locked(panel, (0 as i32));
        }
        if ((*((((&raw mut ((*(panel)).mi_cfg).feature_val)) as *mut i32)).wrapping_offset(((20 as i32)) as isize))) != 0 {
            if ((((((((mi_get_panel_id_by_dsi_panel(panel)) == ((((3 as i32)) as u32)))) || (((mi_get_panel_id_by_dsi_panel(panel)) == ((((6 as i32)) as u32)))))) || (((mi_get_panel_id_by_dsi_panel(panel)) == ((((1 as i32)) as u32)))))) && (((((((*(panel)).id_config).build_id) as i32)) >= ((32 as i32))))) {
                rc = mi_dsi_panel_csc_by_temper_comp_locked(panel, (*((((&raw mut ((*(panel)).mi_cfg).feature_val)) as *mut i32)).wrapping_offset(((20 as i32)) as isize)));
                (0 as i32);
            } else {
                if ((mi_get_panel_id_by_dsi_panel(panel)) == ((((5 as i32)) as u32))) {
                    rc = mi_dsi_panel_gamma_by_temper_comp_locked(panel, (*((((&raw mut ((*(panel)).mi_cfg).feature_val)) as *mut i32)).wrapping_offset(((20 as i32)) as isize)));
                    (0 as i32);
                }
            }
            if ((mi_get_panel_id_by_dsi_panel(panel)) == ((((7 as i32)) as u32))) {
                rc = mi_dsi_panel_nova_csc_by_temper_comp_locked(panel, (*((((&raw mut ((*(panel)).mi_cfg).feature_val)) as *mut i32)).wrapping_offset(((20 as i32)) as isize)));
                (0 as i32);
            }
        }
        (0 as i32);
    } // label: error
    ((*(panel)).mi_cfg).in_fod_calibration = ((0 as i32)) != 0;
    mutex_unlock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 6453
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_post_enable(mut panel: *mut dsi_panel) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        if (!(!(panel).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid params\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
        rc = dsi_panel_tx_cmd_set(panel, (((4 as i32)) as u32), ((0 as i32)) != 0);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to send DSI_CMD_SET_POST_ON cmds, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
            break '__lbl_error;
        }
        if ((((mi_get_panel_id_by_dsi_panel(panel)) == ((((7 as i32)) as u32)))) || (((mi_get_panel_id_by_dsi_panel(panel)) == ((((8 as i32)) as u32))))) {
            rc = dsi_panel_gamma_switch_locked(panel);
        }
    } // label: error
    mutex_unlock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 6481
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_pre_disable(mut panel: *mut dsi_panel) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        if (!(!(panel).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid params\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
        if gpio_is_valid(((*(panel)).bl_config).en_gpio) {
            gpio_set_value(((((*(panel)).bl_config).en_gpio) as u32), (0 as i32));
        }
        rc = dsi_panel_tx_cmd_set(panel, (((5 as i32)) as u32), ((0 as i32)) != 0);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to send DSI_CMD_SET_PRE_OFF cmds, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
            break '__lbl_error;
        }
    } // label: error
    mutex_unlock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 6507
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_disable(mut panel: *mut dsi_panel) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut mi_cfg: *mut mi_dsi_panel_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mi_dsi_panel_cfg);
    if (!(!(panel).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid params\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    mi_cfg = (((&raw mut (*(panel)).mi_cfg)) as *mut mi_dsi_panel_cfg);
    if (!((atomic_read((((((&raw mut (*(panel)).esd_recovery_pending)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
        if (((((dsi_panel_is_type_oled(panel)) as i32)) != 0) && ((((((*(panel)).power_mode) == ((1 as i32)))) || ((((*(panel)).power_mode) == ((2 as i32))))))) {
            dsi_pwr_panel_regulator_mode_set((((&raw mut (*(panel)).power_info)) as *mut dsi_regulator_info), ((b"ibb\0".as_ptr()) as *const u8), (8 as i32));
        }
        dsi_panel_update_backlight(panel, (0 as u32));
        if ((mi_get_panel_id(((*(panel)).mi_cfg).mi_panel_id)) == ((((4 as i32)) as u32))) {
            dsi_panel_tx_cmd_set(panel, (((97 as i32)) as u32), ((0 as i32)) != 0);
        }
        rc = dsi_panel_tx_cmd_set(panel, (((6 as i32)) as u32), ((0 as i32)) != 0);
        if (rc) != 0 {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"dsi_panel_disable\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x014[%s] failed to send DSI_CMD_SET_OFF cmds, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc) };
}
 };
            rc = (0 as i32);
        }
    }
    (*(panel)).panel_initialized = ((0 as i32)) != 0;
    (*(panel)).power_mode = (5 as i32);
    (*((((&raw mut (*(mi_cfg)).feature_val)) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = (0 as i32);
    (*((((&raw mut (*(mi_cfg)).feature_val)) as *mut i32)).wrapping_offset(((6 as i32)) as isize)) = (0 as i32);
    (*((((&raw mut (*(mi_cfg)).feature_val)) as *mut i32)).wrapping_offset(((2 as i32)) as isize)) = (0 as i32);
    (*((((&raw mut (*(mi_cfg)).feature_val)) as *mut i32)).wrapping_offset(((9 as i32)) as isize)) = (0 as i32);
    (*(mi_cfg)).dimming_state = (0 as u32);
    (*(mi_cfg)).fp_unlock_success = ((0 as i32)) != 0;
    ((*(panel)).mi_cfg).panel_state = (0 as i32);
    (*(mi_cfg)).doze_brightness = (0 as u32);
    (*(mi_cfg)).aod_enter_flags = ((0 as i32)) != 0;
    (*(mi_cfg)).aod_exit_flags = ((0 as i32)) != 0;
    (*(mi_cfg)).is_peak_hdr = ((0 as i32)) != 0;
    ((*(panel)).mi_cfg).mafr_enable_flag_ = ((0 as i32)) != 0;
    ((*(panel)).mi_cfg).mafr_debug_switch = ((0 as i32)) != 0;
    (*(mi_cfg)).in_fod_calibration = ((0 as i32)) != 0;
    (0 as i32);
    mutex_unlock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    return rc;
}

// source line 6579
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_unprepare(mut panel: *mut dsi_panel) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        if (!(!(panel).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid params\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
        rc = dsi_panel_tx_cmd_set(panel, (((7 as i32)) as u32), ((0 as i32)) != 0);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to send DSI_CMD_SET_POST_OFF cmds, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
            break '__lbl_error;
        }
    } // label: error
    mutex_unlock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 6602
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_post_unprepare(mut panel: *mut dsi_panel) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        if (!(!(panel).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid params\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
        rc = dsi_panel_power_off(panel);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] panel power_Off failed, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
            break '__lbl_error;
        }
    } // label: error
    mutex_unlock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 6625
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_gamma_switch_locked(mut panel: *mut dsi_panel) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(panel).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!((*(panel)).panel_initialized)) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: panel_initialized fail\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if ((((*((*(panel)).cur_mode)).timing).refresh_rate) == ((((120 as i32)) as u32))) {
        rc = dsi_panel_tx_cmd_set(panel, (((125 as i32)) as u32), ((0 as i32)) != 0);
    } else {
        if ((((*((*(panel)).cur_mode)).timing).refresh_rate) == ((((90 as i32)) as u32))) {
            rc = dsi_panel_tx_cmd_set(panel, (((126 as i32)) as u32), ((0 as i32)) != 0);
        } else {
            if ((((*((*(panel)).cur_mode)).timing).refresh_rate) == ((((60 as i32)) as u32))) {
                rc = dsi_panel_tx_cmd_set(panel, (((127 as i32)) as u32), ((0 as i32)) != 0);
            } else {
                if ((((*((*(panel)).cur_mode)).timing).refresh_rate) == ((((30 as i32)) as u32))) {
                    ((*(panel)).mi_cfg).aod_enter_flags = ((1 as i32)) != 0;
                }
            }
        }
    }
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to send DSI_CMD_SET_MI_FPS_GAMMA cmds, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
    }
    (0 as i32);
    ((*(panel)).mi_cfg).last_refresh_rate = ((*((*(panel)).cur_mode)).timing).refresh_rate;
    return rc;
}

// source line 6661
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_video_mode_pre_aod_locked(mut panel: *mut dsi_panel) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((!(!(panel).is_null()))) || ((!(!((*(panel)).cur_mode).is_null())))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params or no valid mode set for the display\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if ((((((*((*(panel)).cur_mode)).timing).refresh_rate) != ((((30 as i32)) as u32)))) && (((((*(panel)).mi_cfg).last_refresh_rate) == ((((30 as i32)) as u32))))) {
        rc = dsi_panel_tx_cmd_set(panel, (((129 as i32)) as u32), ((0 as i32)) != 0);
        ((*(panel)).mi_cfg).aod_exit_flags = ((1 as i32)) != 0;
        (0 as i32);
    }
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to send %s cmds, rc=%d\n\0".as_ptr()) as *const u8), ((b"dsi_panel_video_mode_pre_aod_locked\0".as_ptr()) as *const u8), (*(panel)).name, rc);
    }
    return rc;
}

// source line 6688
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_video_mode_post_aod_locked(mut panel: *mut dsi_panel) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((!(!(panel).is_null()))) || ((!(!((*(panel)).cur_mode).is_null())))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params or no valid mode set for the display\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!((*(panel)).panel_initialized)) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-warn]: panel_initialized has not done\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if is_hbm_fod_on(panel) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: Fod on, exit!\0".as_ptr()) as *const u8));
        return rc;
    }
    if ((((((((*((*(panel)).cur_mode)).timing).refresh_rate) == ((((30 as i32)) as u32)))) && ((((((*(panel)).mi_cfg).aod_enter_flags) as i32)) != 0))) && ((((((*(panel)).power_mode) == ((1 as i32)))) || ((((*(panel)).power_mode) == ((2 as i32))))))) {
        if (((!((((*(panel)).mi_cfg).fullscreen_aod_status) != 0))) && (((((*(panel)).mi_cfg).panel_state) == ((1 as i32))))) {
            let mut doze_bl: u32 = ((*(panel)).mi_cfg).doze_brightness;
            if ((doze_bl) == ((0 as u32))) {
                if (((((((*(panel)).mi_cfg).sf_set_doze_brightness) as i32)) != 0) && (((((*(panel)).mi_cfg).last_bl_level) > ((((150 as i32)) as u32))))) {
                    doze_bl = (((1 as i32)) as u32);
                } else {
                    doze_bl = (((2 as i32)) as u32);
                }
            }
            if ((doze_bl) == ((((1 as i32)) as u32))) {
                ((*(panel)).mi_cfg).panel_state = (2 as i32);
                dsi_panel_tx_cmd_set(panel, (((45 as i32)) as u32), ((0 as i32)) != 0);
            } else {
                ((*(panel)).mi_cfg).panel_state = (3 as i32);
                dsi_panel_tx_cmd_set(panel, (((46 as i32)) as u32), ((0 as i32)) != 0);
            }
            ((*(panel)).mi_cfg).last_doze_brightness = ((*(panel)).mi_cfg).doze_brightness;
            ((*(panel)).mi_cfg).doze_brightness = doze_bl;
        }
        rc = dsi_panel_tx_cmd_set(panel, (((128 as i32)) as u32), ((0 as i32)) != 0);
        ((*(panel)).mi_cfg).aod_enter_flags = ((0 as i32)) != 0;
        (0 as i32);
    }
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s:] failed to send %s cmds, rc=%d\n\0".as_ptr()) as *const u8), ((b"dsi_panel_video_mode_post_aod_locked\0".as_ptr()) as *const u8), (*(panel)).name, rc);
    }
    return rc;
}

