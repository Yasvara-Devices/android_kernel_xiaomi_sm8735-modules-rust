// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum dc_feature_type
pub const TYPE_NONE: u32 = 0 as u32;
pub const TYPE_CRC_SKIP_BL: u32 = 1 as u32;

// enum dma_data_direction
pub const DMA_BIDIRECTIONAL: u32 = 0 as u32;
pub const DMA_TO_DEVICE: u32 = 1 as u32;
pub const DMA_FROM_DEVICE: u32 = 2 as u32;
pub const DMA_NONE: u32 = 3 as u32;

// enum dma_resv_usage
pub const DMA_RESV_USAGE_KERNEL: u32 = 0 as u32;
pub const DMA_RESV_USAGE_WRITE: u32 = 1 as u32;
pub const DMA_RESV_USAGE_READ: u32 = 2 as u32;
pub const DMA_RESV_USAGE_BOOKKEEP: u32 = 3 as u32;

// enum drm_bridge_attach_flags
pub const DRM_BRIDGE_ATTACH_NO_CONNECTOR: u32 = 1 as u32;

// enum drm_colorspace
pub const DRM_MODE_COLORIMETRY_DEFAULT: u32 = 0 as u32;
pub const DRM_MODE_COLORIMETRY_NO_DATA: u32 = 0 as u32;
pub const DRM_MODE_COLORIMETRY_SMPTE_170M_YCC: u32 = 1 as u32;
pub const DRM_MODE_COLORIMETRY_BT709_YCC: u32 = 2 as u32;
pub const DRM_MODE_COLORIMETRY_XVYCC_601: u32 = 3 as u32;
pub const DRM_MODE_COLORIMETRY_XVYCC_709: u32 = 4 as u32;
pub const DRM_MODE_COLORIMETRY_SYCC_601: u32 = 5 as u32;
pub const DRM_MODE_COLORIMETRY_OPYCC_601: u32 = 6 as u32;
pub const DRM_MODE_COLORIMETRY_OPRGB: u32 = 7 as u32;
pub const DRM_MODE_COLORIMETRY_BT2020_CYCC: u32 = 8 as u32;
pub const DRM_MODE_COLORIMETRY_BT2020_RGB: u32 = 9 as u32;
pub const DRM_MODE_COLORIMETRY_BT2020_YCC: u32 = 10 as u32;
pub const DRM_MODE_COLORIMETRY_DCI_P3_RGB_D65: u32 = 11 as u32;
pub const DRM_MODE_COLORIMETRY_DCI_P3_RGB_THEATER: u32 = 12 as u32;
pub const DRM_MODE_COLORIMETRY_RGB_WIDE_FIXED: u32 = 13 as u32;
pub const DRM_MODE_COLORIMETRY_RGB_WIDE_FLOAT: u32 = 14 as u32;
pub const DRM_MODE_COLORIMETRY_BT601_YCC: u32 = 15 as u32;
pub const DRM_MODE_COLORIMETRY_COUNT: u32 = 16 as u32;

// enum drm_connector_status
pub const connector_status_connected: u32 = 1 as u32;
pub const connector_status_disconnected: u32 = 2 as u32;
pub const connector_status_unknown: u32 = 3 as u32;

// enum drm_debug_category
pub const DRM_UT_CORE: u32 = 0 as u32;
pub const DRM_UT_DRIVER: u32 = 1 as u32;
pub const DRM_UT_KMS: u32 = 2 as u32;
pub const DRM_UT_PRIME: u32 = 3 as u32;
pub const DRM_UT_ATOMIC: u32 = 4 as u32;
pub const DRM_UT_VBL: u32 = 5 as u32;
pub const DRM_UT_STATE: u32 = 6 as u32;
pub const DRM_UT_LEASE: u32 = 7 as u32;
pub const DRM_UT_DP: u32 = 8 as u32;
pub const DRM_UT_DRMRES: u32 = 9 as u32;

// enum drm_driver_feature
pub const DRIVER_GEM: u32 = 1 as u32;
pub const DRIVER_MODESET: u32 = 2 as u32;
pub const DRIVER_RENDER: u32 = 8 as u32;
pub const DRIVER_ATOMIC: u32 = 16 as u32;
pub const DRIVER_SYNCOBJ: u32 = 32 as u32;
pub const DRIVER_SYNCOBJ_TIMELINE: u32 = 64 as u32;
pub const DRIVER_COMPUTE_ACCEL: u32 = 128 as u32;
pub const DRIVER_CURSOR_HOTSPOT: u32 = 512 as u32;
pub const DRIVER_USE_AGP: u32 = 33554432 as u32;
pub const DRIVER_LEGACY: u32 = 67108864 as u32;
pub const DRIVER_PCI_DMA: u32 = 134217728 as u32;
pub const DRIVER_SG: u32 = 268435456 as u32;
pub const DRIVER_HAVE_DMA: u32 = 536870912 as u32;
pub const DRIVER_HAVE_IRQ: u32 = 1073741824 as u32;

// enum drm_ioctl_flags
pub const DRM_AUTH: u32 = 1 as u32;
pub const DRM_MASTER: u32 = 2 as u32;
pub const DRM_ROOT_ONLY: u32 = 4 as u32;
pub const DRM_RENDER_ALLOW: u32 = 32 as u32;

// enum drm_mode_status
pub const MODE_OK: i32 = 0 as i32;
pub const MODE_HSYNC: i32 = 1 as i32;
pub const MODE_VSYNC: i32 = 2 as i32;
pub const MODE_H_ILLEGAL: i32 = 3 as i32;
pub const MODE_V_ILLEGAL: i32 = 4 as i32;
pub const MODE_BAD_WIDTH: i32 = 5 as i32;
pub const MODE_NOMODE: i32 = 6 as i32;
pub const MODE_NO_INTERLACE: i32 = 7 as i32;
pub const MODE_NO_DBLESCAN: i32 = 8 as i32;
pub const MODE_NO_VSCAN: i32 = 9 as i32;
pub const MODE_MEM: i32 = 10 as i32;
pub const MODE_VIRTUAL_X: i32 = 11 as i32;
pub const MODE_VIRTUAL_Y: i32 = 12 as i32;
pub const MODE_MEM_VIRT: i32 = 13 as i32;
pub const MODE_NOCLOCK: i32 = 14 as i32;
pub const MODE_CLOCK_HIGH: i32 = 15 as i32;
pub const MODE_CLOCK_LOW: i32 = 16 as i32;
pub const MODE_CLOCK_RANGE: i32 = 17 as i32;
pub const MODE_BAD_HVALUE: i32 = 18 as i32;
pub const MODE_BAD_VVALUE: i32 = 19 as i32;
pub const MODE_BAD_VSCAN: i32 = 20 as i32;
pub const MODE_HSYNC_NARROW: i32 = 21 as i32;
pub const MODE_HSYNC_WIDE: i32 = 22 as i32;
pub const MODE_HBLANK_NARROW: i32 = 23 as i32;
pub const MODE_HBLANK_WIDE: i32 = 24 as i32;
pub const MODE_VSYNC_NARROW: i32 = 25 as i32;
pub const MODE_VSYNC_WIDE: i32 = 26 as i32;
pub const MODE_VBLANK_NARROW: i32 = 27 as i32;
pub const MODE_VBLANK_WIDE: i32 = 28 as i32;
pub const MODE_PANEL: i32 = 29 as i32;
pub const MODE_INTERLACE_WIDTH: i32 = 30 as i32;
pub const MODE_ONE_WIDTH: i32 = 31 as i32;
pub const MODE_ONE_HEIGHT: i32 = 32 as i32;
pub const MODE_ONE_SIZE: i32 = 33 as i32;
pub const MODE_NO_REDUCED: i32 = 34 as i32;
pub const MODE_NO_STEREO: i32 = 35 as i32;
pub const MODE_NO_420: i32 = 36 as i32;
pub const MODE_STALE: i32 = -3 as i32;
pub const MODE_BAD: i32 = -2 as i32;
pub const MODE_ERROR: i32 = -1 as i32;

// enum dsi_cmd_set_state
pub const DSI_CMD_SET_STATE_LP: u32 = 0 as u32;
pub const DSI_CMD_SET_STATE_HS: u32 = 1 as u32;
pub const DSI_CMD_SET_STATE_MAX: u32 = 2 as u32;

// enum dsi_cmd_set_type
pub const DSI_CMD_SET_PRE_ON: u32 = 0 as u32;
pub const DSI_CMD_SET_ON: u32 = 1 as u32;
pub const DSI_CMD_SET_VID_ON: u32 = 2 as u32;
pub const DSI_CMD_SET_CMD_ON: u32 = 3 as u32;
pub const DSI_CMD_SET_POST_ON: u32 = 4 as u32;
pub const DSI_CMD_SET_PRE_OFF: u32 = 5 as u32;
pub const DSI_CMD_SET_OFF: u32 = 6 as u32;
pub const DSI_CMD_SET_POST_OFF: u32 = 7 as u32;
pub const DSI_CMD_SET_PRE_RES_SWITCH: u32 = 8 as u32;
pub const DSI_CMD_SET_RES_SWITCH: u32 = 9 as u32;
pub const DSI_CMD_SET_POST_RES_SWITCH: u32 = 10 as u32;
pub const DSI_CMD_SET_VID_SWITCH_IN: u32 = 11 as u32;
pub const DSI_CMD_SET_VID_SWITCH_OUT: u32 = 12 as u32;
pub const DSI_CMD_SET_CMD_SWITCH_IN: u32 = 13 as u32;
pub const DSI_CMD_SET_CMD_SWITCH_OUT: u32 = 14 as u32;
pub const DSI_CMD_SET_PANEL_STATUS: u32 = 15 as u32;
pub const DSI_CMD_SET_LP1: u32 = 16 as u32;
pub const DSI_CMD_SET_LP2: u32 = 17 as u32;
pub const DSI_CMD_SET_NOLP: u32 = 18 as u32;
pub const DSI_CMD_SET_PPS: u32 = 19 as u32;
pub const DSI_CMD_SET_ROI: u32 = 20 as u32;
pub const DSI_CMD_SET_TIMING_SWITCH: u32 = 21 as u32;
pub const DSI_CMD_SET_POST_TIMING_SWITCH: u32 = 22 as u32;
pub const DSI_CMD_SET_QSYNC_ON: u32 = 23 as u32;
pub const DSI_CMD_SET_QSYNC_OFF: u32 = 24 as u32;
pub const DSI_CMD_SET_ESYNC_POST_ON: u32 = 25 as u32;
pub const DSI_CMD_SET_ARP_MODE3_HW_TE_ON: u32 = 26 as u32;
pub const DSI_CMD_SET_ARP_MODE1_HW_TE_OFF: u32 = 27 as u32;
pub const DSI_CMD_SET_FI_PATTAREN1_CHANGE: u32 = 28 as u32;
pub const DSI_CMD_SET_FI_PATTAREN2_CHANGE: u32 = 29 as u32;
pub const DSI_CMD_SET_FI_PATTAREN3_CHANGE: u32 = 30 as u32;
pub const DSI_CMD_SET_FI_PATTAREN4_CHANGE: u32 = 31 as u32;
pub const DSI_CMD_SET_FI_PATTAREN5_CHANGE: u32 = 32 as u32;
pub const DSI_CMD_SET_FI_PATTAREN6_CHANGE: u32 = 33 as u32;
pub const DSI_CMD_SET_FI_PATTAREN7_CHANGE: u32 = 34 as u32;
pub const DSI_CMD_SET_FI_PATTAREN8_CHANGE: u32 = 35 as u32;
pub const DSI_CMD_SET_STICKY_STILL_EN: u32 = 36 as u32;
pub const DSI_CMD_SET_STICKY_STILL_DISABLE: u32 = 37 as u32;
pub const DSI_CMD_SET_STICKY_ON_FLY: u32 = 38 as u32;
pub const DSI_CMD_SET_TRIGGER_SELF_REFRESH: u32 = 39 as u32;
pub const DSI_CMD_SET_FPS_SWITCH: u32 = 40 as u32;
pub const DSI_CMD_SET_MI_DIMMINGON: u32 = 41 as u32;
pub const DSI_CMD_SET_MI_DIMMINGOFF: u32 = 42 as u32;
pub const DSI_CMD_SET_MI_HBM_ON: u32 = 43 as u32;
pub const DSI_CMD_SET_MI_HBM_OFF: u32 = 44 as u32;
pub const DSI_CMD_SET_MI_DOZE_HBM: u32 = 45 as u32;
pub const DSI_CMD_SET_MI_DOZE_LBM: u32 = 46 as u32;
pub const DSI_CMD_SET_MI_DOZE_HBM_NOLP: u32 = 47 as u32;
pub const DSI_CMD_SET_MI_DOZE_LBM_NOLP: u32 = 48 as u32;
pub const DSI_CMD_SET_MI_DOZE_SUSPEND_HBM: u32 = 49 as u32;
pub const DSI_CMD_SET_MI_DOZE_SUSPEND_LBM: u32 = 50 as u32;
pub const DSI_CMD_SET_MI_FLAT_MODE_ON: u32 = 51 as u32;
pub const DSI_CMD_SET_MI_FLAT_MODE_OFF: u32 = 52 as u32;
pub const DSI_CMD_SET_MI_FLAT_MODE_SEC_ON: u32 = 53 as u32;
pub const DSI_CMD_SET_MI_FLAT_MODE_SEC_OFF: u32 = 54 as u32;
pub const DSI_CMD_SET_MI_PREPARE_READ_FLAT: u32 = 55 as u32;
pub const DSI_CMD_SET_MI_PREPARE_READ_FLAT_OFF: u32 = 56 as u32;
pub const DSI_CMD_SET_MI_DC_ON: u32 = 57 as u32;
pub const DSI_CMD_SET_MI_DC_OFF: u32 = 58 as u32;
pub const DSI_CMD_SET_MI_SWITCH_PAGE: u32 = 59 as u32;
pub const DSI_CMD_SET_MI_ROUND_CORNER_ON: u32 = 60 as u32;
pub const DSI_CMD_SET_MI_ROUND_CORNER_OFF: u32 = 61 as u32;
pub const DSI_CMD_SET_MI_EXIT_90FPS_TIMING_SWITCH: u32 = 62 as u32;
pub const DSI_CMD_SET_MI_FRAME_SWITCH_MODE_SEC: u32 = 63 as u32;
pub const DSI_CMD_SET_MI_DOZE_TO_OFF: u32 = 64 as u32;
pub const DSI_CMD_SET_MI_PANEL_STATUS_OFFSET: u32 = 65 as u32;
pub const DSI_CMD_SET_MI_PANEL_STATUS_AFTER: u32 = 66 as u32;
pub const DSI_CMD_SET_MI_PANEL_BUILD_ID: u32 = 67 as u32;
pub const DSI_CMD_SET_MI_PANEL_BUILD_ID_SUB_WRITE_1: u32 = 68 as u32;
pub const DSI_CMD_SET_MI_PANEL_BUILD_ID_SUB_WRITE_2: u32 = 69 as u32;
pub const DSI_CMD_SET_MI_PANEL_BUILD_ID_SUB_READ: u32 = 70 as u32;
pub const DSI_CMD_SET_MI_PANEL_CELL_ID_READ: u32 = 71 as u32;
pub const DSI_CMD_SET_MI_PANEL_CELL_ID_READ_PRE_TX: u32 = 72 as u32;
pub const DSI_CMD_SET_MI_PANEL_CELL_ID_READ_AFTER_TX: u32 = 73 as u32;
pub const DSI_CMD_SET_MI_PANEL_WP_READ: u32 = 74 as u32;
pub const DSI_CMD_SET_MI_PANEL_WP_READ_PRE_TX: u32 = 75 as u32;
pub const DSI_CMD_SET_MI_FLATMODE_STATUS: u32 = 76 as u32;
pub const DSI_CMD_SET_MI_FLATMODE_STATUS_OFFSET: u32 = 77 as u32;
pub const DSI_CMD_SET_MI_FLATMODE_STATUS_OFFSET_END: u32 = 78 as u32;
pub const DSI_CMD_SET_MI_TIMING_SWITCH_FROM_AUTO: u32 = 79 as u32;
pub const DSI_CMD_SET_MI_TIMING_SWITCH_FROM_SKIP: u32 = 80 as u32;
pub const DSI_CMD_SET_MI_TIMING_SWITCH_FROM_NORMAL: u32 = 81 as u32;
pub const DSI_CMD_SET_MI_ENABLE_MAFR_MODE: u32 = 82 as u32;
pub const DSI_CMD_SET_MI_DISABLE_MAFR_MODE: u32 = 83 as u32;
pub const DSI_CMD_SET_MI_AUTO_LIMIT: u32 = 84 as u32;
pub const DSI_CMD_SET_MI_CSC_BY_TEMPER_COMP_OFF_MODE: u32 = 85 as u32;
pub const DSI_CMD_SET_MI_CSC_BY_TEMPER_COMP_28_32_MODE: u32 = 86 as u32;
pub const DSI_CMD_SET_MI_CSC_BY_TEMPER_COMP_32_36_MODE: u32 = 87 as u32;
pub const DSI_CMD_SET_MI_CSC_BY_TEMPER_COMP_36_40_MODE: u32 = 88 as u32;
pub const DSI_CMD_SET_MI_CSC_BY_TEMPER_COMP_40_MODE: u32 = 89 as u32;
pub const DSI_CMD_SET_MI_CSC_BY_TEMPER_COMP_45_MODE: u32 = 90 as u32;
pub const DSI_CMD_SET_MI_OSC_TRIM_ON: u32 = 91 as u32;
pub const DSI_CMD_SET_MI_OSC_TRIM_OFF: u32 = 92 as u32;
pub const DSI_CMD_SET_MI_OSC_TRIM_120: u32 = 93 as u32;
pub const DSI_CMD_SET_MI_OSC_TRIM_155: u32 = 94 as u32;
pub const DSI_CMD_SET_MI_OSC_TRIM_120_P1: u32 = 95 as u32;
pub const DSI_CMD_SET_MI_OSC_TRIM_155_P1: u32 = 96 as u32;
pub const DSI_CMD_SET_MI_VINT_OFF: u32 = 97 as u32;
pub const DSI_CMD_SET_MI_GAMMA_REG: u32 = 98 as u32;
pub const DSI_CMD_SET_MI_DBI_BWG_OFF_MODE: u32 = 99 as u32;
pub const DSI_CMD_SET_MI_DBI_BWG_30_MODE: u32 = 100 as u32;
pub const DSI_CMD_SET_MI_DBI_BWG_35_MODE: u32 = 101 as u32;
pub const DSI_CMD_SET_MI_DBI_BWG_45_MODE: u32 = 102 as u32;
pub const DSI_CMD_SET_MI_DBI_BWG_TEMPLW30_BL_MODE: u32 = 103 as u32;
pub const DSI_CMD_SET_MI_DBI_BWG_TEMP30_BL0F_MODE: u32 = 104 as u32;
pub const DSI_CMD_SET_MI_DBI_BWG_TEMP30_BL38_MODE: u32 = 105 as u32;
pub const DSI_CMD_SET_MI_DBI_BWG_TEMP30_BL7C_MODE: u32 = 106 as u32;
pub const DSI_CMD_SET_MI_DBI_BWG_TEMP30_BL105_MODE: u32 = 107 as u32;
pub const DSI_CMD_SET_MI_DBI_BWG_TEMP30_BL217_MODE: u32 = 108 as u32;
pub const DSI_CMD_SET_MI_DBI_BWG_TEMP30_BLEQ328_MODE: u32 = 109 as u32;
pub const DSI_CMD_SET_MI_DBI_BWG_TEMP30_BL328_MODE: u32 = 110 as u32;
pub const DSI_CMD_SET_MI_DBI_BWG_TEMP35_BL0F_MODE: u32 = 111 as u32;
pub const DSI_CMD_SET_MI_DBI_BWG_TEMP35_BL38_MODE: u32 = 112 as u32;
pub const DSI_CMD_SET_MI_DBI_BWG_TEMP35_BL7C_MODE: u32 = 113 as u32;
pub const DSI_CMD_SET_MI_DBI_BWG_TEMP35_BL105_MODE: u32 = 114 as u32;
pub const DSI_CMD_SET_MI_DBI_BWG_TEMP35_BL217_MODE: u32 = 115 as u32;
pub const DSI_CMD_SET_MI_DBI_BWG_TEMP35_BLEQ328_MODE: u32 = 116 as u32;
pub const DSI_CMD_SET_MI_DBI_BWG_TEMP35_BL328_MODE: u32 = 117 as u32;
pub const DSI_CMD_SET_MI_DBI_BWG_TEMP45_BL0F_MODE: u32 = 118 as u32;
pub const DSI_CMD_SET_MI_DBI_BWG_TEMP45_BL38_MODE: u32 = 119 as u32;
pub const DSI_CMD_SET_MI_DBI_BWG_TEMP45_BL7C_MODE: u32 = 120 as u32;
pub const DSI_CMD_SET_MI_DBI_BWG_TEMP45_BL105_MODE: u32 = 121 as u32;
pub const DSI_CMD_SET_MI_DBI_BWG_TEMP45_BL217_MODE: u32 = 122 as u32;
pub const DSI_CMD_SET_MI_DBI_BWG_TEMP45_BLEQ328_MODE: u32 = 123 as u32;
pub const DSI_CMD_SET_MI_DBI_BWG_TEMP45_BL328_MODE: u32 = 124 as u32;
pub const DSI_CMD_SET_MI_FPS_120_GAMMA: u32 = 125 as u32;
pub const DSI_CMD_SET_MI_FPS_90_GAMMA: u32 = 126 as u32;
pub const DSI_CMD_SET_MI_FPS_60_GAMMA: u32 = 127 as u32;
pub const DSI_CMD_SET_MI_AOD_ENTER: u32 = 128 as u32;
pub const DSI_CMD_SET_MI_AOD_EXIT: u32 = 129 as u32;
pub const DSI_CMD_SET_MI_LOCAL_HBM_NORMAL_WHITE_1000NIT: u32 = 130 as u32;
pub const DSI_CMD_SET_MI_LOCAL_HBM_HLPM_WHITE_1000NIT: u32 = 131 as u32;
pub const DSI_CMD_SET_MI_LOCAL_HBM_NORMAL_WHITE_110NIT: u32 = 132 as u32;
pub const DSI_CMD_SET_MI_LOCAL_HBM_HLPM_WHITE_110NIT: u32 = 133 as u32;
pub const DSI_CMD_SET_MI_LOCAL_HBM_NORMAL_GREEN_500NIT: u32 = 134 as u32;
pub const DSI_CMD_SET_MI_LOCAL_HBM_OFF_TO_NORMAL: u32 = 135 as u32;
pub const DSI_CMD_SET_MI_LOCAL_HBM_OFF_TO_HBM: u32 = 136 as u32;
pub const DSI_CMD_SET_MI_PWM_DEMURA_SWITCH: u32 = 137 as u32;
pub const DSI_CMD_SET_MI_DC_DEMURA_SWITCH: u32 = 138 as u32;
pub const DSI_CMD_SET_MI_GAMMA_BY_TEMPER_COMP_OFF_MODE: u32 = 139 as u32;
pub const DSI_CMD_SET_MI_GAMMA_BY_TEMPER_COMP_28_32_MODE: u32 = 140 as u32;
pub const DSI_CMD_SET_MI_GAMMA_BY_TEMPER_COMP_33_38_MODE: u32 = 141 as u32;
pub const DSI_CMD_SET_MI_GAMMA_BY_TEMPER_COMP_39_42_MODE: u32 = 142 as u32;
pub const DSI_CMD_SET_MI_GAMMA_BY_TEMPER_COMP_ABOVE_42_MODE: u32 = 143 as u32;
pub const DSI_CMD_SET_MI_CSC_BY_TEMPER_COMP_26_28_MODE: u32 = 144 as u32;
pub const DSI_CMD_SET_MI_CSC_BY_TEMPER_COMP_28_30_MODE: u32 = 145 as u32;
pub const DSI_CMD_SET_MI_CSC_BY_TEMPER_COMP_30_32_MODE: u32 = 146 as u32;
pub const DSI_CMD_SET_MI_CSC_BY_TEMPER_COMP_32_34_MODE: u32 = 147 as u32;
pub const DSI_CMD_SET_MI_CSC_BY_TEMPER_COMP_34_36_MODE: u32 = 148 as u32;
pub const DSI_CMD_SET_MI_CSC_BY_TEMPER_COMP_36_38_MODE: u32 = 149 as u32;
pub const DSI_CMD_SET_MI_CSC_BY_TEMPER_COMP_38_40_MODE: u32 = 150 as u32;
pub const DSI_CMD_SET_MAX: u32 = 151 as u32;

// enum dsi_op_mode
pub const DSI_OP_VIDEO_MODE: u32 = 1 as u32;
pub const DSI_OP_CMD_MODE: u32 = 2 as u32;
pub const DSI_OP_MODE_MAX: u32 = 4 as u32;

// enum dsi_parser_prop_type
pub const DSI_PROP_TYPE_STR: u32 = 0 as u32;
pub const DSI_PROP_TYPE_STR_ARRAY: u32 = 1 as u32;
pub const DSI_PROP_TYPE_INT_SET: u32 = 2 as u32;
pub const DSI_PROP_TYPE_INT_SET_ARRAY: u32 = 3 as u32;
pub const DSI_PROP_TYPE_INT_ARRAY: u32 = 4 as u32;

// enum dss_clk_type
pub const DSS_CLK_AHB: u32 = 0 as u32;
pub const DSS_CLK_PCLK: u32 = 1 as u32;
pub const DSS_CLK_MMRM: u32 = 2 as u32;
pub const DSS_CLK_OTHER: u32 = 3 as u32;

// enum enum__unnamed_at__home_ireddragonicy_Data_projects_onyx_los_workspace_src_kernel_xiaomi_sm8735_modules_qcom_opensource_display_drivers_msm_hdmi_hdmi_panel_c_77_1_
pub const HDMI_AVI_IFRAME_LINE_NUMBER: u32 = 1 as u32;
pub const HDMI_VENDOR_IFRAME_LINE_NUMBER: u32 = 3 as u32;

// enum enum__unnamed_at__home_ireddragonicy_Data_projects_onyx_los_workspace_src_kernel_xiaomi_sm8735_modules_qcom_opensource_display_drivers_msm_hdmi_hdmi_phy_snps_c_23_1_
pub const NO_ROM: u32 = 0 as u32;
pub const SRAM: u32 = 1 as u32;
pub const SET_BIT: u32 = 2 as u32;
pub const CLEAR_BIT: u32 = 3 as u32;
pub const ASSERT_RESET: u32 = 4 as u32;
pub const DEASSERT_RESET: u32 = 5 as u32;

// enum enum__unnamed_at__home_ireddragonicy_Data_projects_onyx_los_workspace_src_kernel_xiaomi_sm8735_modules_qcom_opensource_display_drivers_msm_hdmi_hdmi_pll_snps_c_52_1_

// enum hdmi_3d_structure
pub const HDMI_3D_STRUCTURE_INVALID: i32 = -1 as i32;
pub const HDMI_3D_STRUCTURE_FRAME_PACKING: i32 = 0 as i32;
pub const HDMI_3D_STRUCTURE_FIELD_ALTERNATIVE: i32 = 1 as i32;
pub const HDMI_3D_STRUCTURE_LINE_ALTERNATIVE: i32 = 2 as i32;
pub const HDMI_3D_STRUCTURE_SIDE_BY_SIDE_FULL: i32 = 3 as i32;
pub const HDMI_3D_STRUCTURE_L_DEPTH: i32 = 4 as i32;
pub const HDMI_3D_STRUCTURE_L_DEPTH_GFX_GFX_DEPTH: i32 = 5 as i32;
pub const HDMI_3D_STRUCTURE_TOP_AND_BOTTOM: i32 = 6 as i32;
pub const HDMI_3D_STRUCTURE_SIDE_BY_SIDE_HALF: i32 = 8 as i32;

// enum hdmi_audio_channels
pub const AUDIO_CHANNEL_2: u32 = 2 as u32;
pub const AUDIO_CHANNEL_3: u32 = 3 as u32;
pub const AUDIO_CHANNEL_4: u32 = 4 as u32;
pub const AUDIO_CHANNEL_5: u32 = 5 as u32;
pub const AUDIO_CHANNEL_6: u32 = 6 as u32;
pub const AUDIO_CHANNEL_7: u32 = 7 as u32;
pub const AUDIO_CHANNEL_8: u32 = 8 as u32;

// enum hdmi_audio_sample_rates
pub const AUDIO_SAMPLE_RATE_32KHZ: u32 = 0 as u32;
pub const AUDIO_SAMPLE_RATE_44_1KHZ: u32 = 1 as u32;
pub const AUDIO_SAMPLE_RATE_48KHZ: u32 = 2 as u32;
pub const AUDIO_SAMPLE_RATE_88_2KHZ: u32 = 3 as u32;
pub const AUDIO_SAMPLE_RATE_96KHZ: u32 = 4 as u32;
pub const AUDIO_SAMPLE_RATE_176_4KHZ: u32 = 5 as u32;
pub const AUDIO_SAMPLE_RATE_192KHZ: u32 = 6 as u32;
pub const AUDIO_SAMPLE_RATE_MAX: u32 = 7 as u32;

// enum hdmi_colorimetry
pub const HDMI_COLORIMETRY_NONE: u32 = 0 as u32;
pub const HDMI_COLORIMETRY_ITU_601: u32 = 1 as u32;
pub const HDMI_COLORIMETRY_ITU_709: u32 = 2 as u32;
pub const HDMI_COLORIMETRY_EXTENDED: u32 = 3 as u32;

// enum hdmi_ddc_read_write
pub const DDC_WRITE: u32 = 0 as u32;
pub const DDC_READ: u32 = 1 as u32;

// enum hdmi_display_states
pub const HDMI_STATE_DISCONNECTED: u32 = 0 as u32;
pub const HDMI_STATE_CONFIGURED: u32 = 1 as u32;
pub const HDMI_STATE_INITIALIZED: u32 = 2 as u32;
pub const HDMI_STATE_READY: u32 = 4 as u32;
pub const HDMI_STATE_CONNECTED: u32 = 8 as u32;
pub const HDMI_STATE_CONNECT_NOTIFIED: u32 = 16 as u32;
pub const HDMI_STATE_DISCONNECT_NOTIFIED: u32 = 32 as u32;
pub const HDMI_STATE_ENABLED: u32 = 64 as u32;
pub const HDMI_STATE_SUSPENDED: u32 = 128 as u32;
pub const HDMI_STATE_ABORTED: u32 = 256 as u32;
pub const HDMI_STATE_HDCP_ABORTED: u32 = 512 as u32;
pub const HDMI_STATE_SRC_PWRDN: u32 = 1024 as u32;
pub const HDMI_STATE_TUI_ACTIVE: u32 = 2048 as u32;

// enum hdmi_extended_colorimetry
pub const HDMI_EXTENDED_COLORIMETRY_XV_YCC_601: u32 = 0 as u32;
pub const HDMI_EXTENDED_COLORIMETRY_XV_YCC_709: u32 = 1 as u32;
pub const HDMI_EXTENDED_COLORIMETRY_S_YCC_601: u32 = 2 as u32;
pub const HDMI_EXTENDED_COLORIMETRY_OPYCC_601: u32 = 3 as u32;
pub const HDMI_EXTENDED_COLORIMETRY_OPRGB: u32 = 4 as u32;
pub const HDMI_EXTENDED_COLORIMETRY_BT2020_CONST_LUM: u32 = 5 as u32;
pub const HDMI_EXTENDED_COLORIMETRY_BT2020: u32 = 6 as u32;
pub const HDMI_EXTENDED_COLORIMETRY_RESERVED: u32 = 7 as u32;

// enum hdmi_panel_hdr_state
pub const HDR_DISABLED: u32 = 0 as u32;
pub const HDR_ENABLED: u32 = 1 as u32;

// enum hdmi_picture_aspect
pub const HDMI_PICTURE_ASPECT_NONE: u32 = 0 as u32;
pub const HDMI_PICTURE_ASPECT_4_3: u32 = 1 as u32;
pub const HDMI_PICTURE_ASPECT_16_9: u32 = 2 as u32;
pub const HDMI_PICTURE_ASPECT_64_27: u32 = 3 as u32;
pub const HDMI_PICTURE_ASPECT_256_135: u32 = 4 as u32;
pub const HDMI_PICTURE_ASPECT_RESERVED: u32 = 5 as u32;

// enum hdmi_pll_revision
pub const HDMI_PLL_UNKNOWN: u32 = 0 as u32;
pub const HDMI_PLL_SNPS_4NM: u32 = 1 as u32;

// enum hdmi_pm_type
pub const HDMI_CORE_PM: u32 = 0 as u32;
pub const HDMI_CTRL_PM: u32 = 1 as u32;
pub const HDMI_PHY_PM: u32 = 2 as u32;
pub const HDMI_PLL_PM: u32 = 3 as u32;
pub const HDMI_HPD_PM: u32 = 4 as u32;
pub const HDMI_PCLK_PM: u32 = 5 as u32;
pub const HDMI_MAX_PM: u32 = 6 as u32;

// enum hdmi_quantization_range
pub const HDMI_QUANTIZATION_RANGE_DEFAULT: u32 = 0 as u32;
pub const HDMI_QUANTIZATION_RANGE_LIMITED: u32 = 1 as u32;
pub const HDMI_QUANTIZATION_RANGE_FULL: u32 = 2 as u32;
pub const HDMI_QUANTIZATION_RANGE_RESERVED: u32 = 3 as u32;

// enum iommu_domain_cookie_type
pub const IOMMU_COOKIE_NONE: u32 = 0 as u32;
pub const IOMMU_COOKIE_DMA_IOVA: u32 = 1 as u32;
pub const IOMMU_COOKIE_DMA_MSI: u32 = 2 as u32;
pub const IOMMU_COOKIE_FAULT_HANDLER: u32 = 3 as u32;
pub const IOMMU_COOKIE_SVA: u32 = 4 as u32;
pub const IOMMU_COOKIE_IOMMUFD: u32 = 5 as u32;

// enum irqreturn
pub const IRQ_NONE: u32 = 0 as u32;
pub const IRQ_HANDLED: u32 = 1 as u32;
pub const IRQ_WAKE_THREAD: u32 = 2 as u32;

// enum mafr_area_index
pub const MAFR_FIRST_AREA: u32 = 1 as u32;
pub const MAFR_SECOND_AREA: u32 = 2 as u32;
pub const MAFR_THIRD_AREA: u32 = 4 as u32;
pub const MAFR_FULL_AREA: u32 = 255 as u32;

// enum mdss_bus_vote_type
pub const VOTE_INDEX_DISABLE: u32 = 0 as u32;
pub const VOTE_INDEX_LOW: u32 = 1 as u32;
pub const VOTE_INDEX_MEDIUM: u32 = 2 as u32;
pub const VOTE_INDEX_HIGH: u32 = 3 as u32;
pub const VOTE_INDEX_MAX: u32 = 4 as u32;

// enum mi_panel_build_id
pub const PANEL_P01: u32 = 1 as u32;
pub const PANEL_P10: u32 = 16 as u32;
pub const PANEL_P11: u32 = 17 as u32;
pub const PANEL_P12: u32 = 18 as u32;
pub const PANEL_P20: u32 = 32 as u32;
pub const PANEL_P21: u32 = 33 as u32;
pub const PANEL_MP: u32 = 170 as u32;
pub const PANEL_MAX: u32 = 255 as u32;

// enum mi_project_panel_id
pub const PANEL_ID_INVALID: u32 = 0 as u32;
pub const O1_PANEL_PA: u32 = 1 as u32;
pub const O1_PANEL_PB: u32 = 2 as u32;
pub const O2_PANEL_PA: u32 = 3 as u32;
pub const O3_PANEL_PA: u32 = 4 as u32;
pub const O3_PANEL_PB: u32 = 5 as u32;
pub const O11U_PANEL_PA: u32 = 6 as u32;
pub const O10U_PANEL_PA: u32 = 7 as u32;
pub const O10U_PANEL_PB: u32 = 8 as u32;
pub const PANEL_ID_MAX: u32 = 9 as u32;

// enum msm_component_event
pub const MSM_COMP_OBJECT_CREATED: u32 = 0 as u32;

// enum msm_event_wait
pub const MSM_ENC_COMMIT_DONE: u32 = 0 as u32;
pub const MSM_ENC_TX_COMPLETE: u32 = 1 as u32;
pub const MSM_ENC_VBLANK: u32 = 2 as u32;
pub const MSM_ENC_ACTIVE_REGION: u32 = 3 as u32;

// enum msm_ext_disp_cable_state
pub const EXT_DISPLAY_CABLE_DISCONNECT: u32 = 0 as u32;
pub const EXT_DISPLAY_CABLE_CONNECT: u32 = 1 as u32;
pub const EXT_DISPLAY_CABLE_STATE_MAX: u32 = 2 as u32;

// enum msm_ext_disp_type
pub const EXT_DISPLAY_TYPE_HDMI: u32 = 40 as u32;
pub const EXT_DISPLAY_TYPE_DP: u32 = 44 as u32;
pub const EXT_DISPLAY_TYPE_MAX: u32 = 4294967295 as u32;

// enum msm_gem_lock
pub const OBJ_LOCK_NORMAL: u32 = 0 as u32;
pub const OBJ_LOCK_SHRINKER: u32 = 1 as u32;

// enum msm_mdp_conn_property
pub const CONNECTOR_PROP_SDE_INFO: u32 = 0 as u32;
pub const CONNECTOR_PROP_MODE_INFO: u32 = 1 as u32;
pub const CONNECTOR_PROP_HDR_INFO: u32 = 2 as u32;
pub const CONNECTOR_PROP_EXT_HDR_INFO: u32 = 3 as u32;
pub const CONNECTOR_PROP_PP_DITHER: u32 = 4 as u32;
pub const CONNECTOR_PROP_PP_CWB_DITHER: u32 = 5 as u32;
pub const CONNECTOR_PROP_HDR_METADATA: u32 = 6 as u32;
pub const CONNECTOR_PROP_DEMURA_PANEL_ID: u32 = 7 as u32;
pub const CONNECTOR_PROP_DIMMING_BL_LUT: u32 = 8 as u32;
pub const CONNECTOR_PROP_DNSC_BLUR: u32 = 9 as u32;
pub const CONNECTOR_PROP_MI_MODE_INFO: u32 = 10 as u32;
pub const CONNECTOR_PROP_MI_MAFR_INFO: u32 = 11 as u32;
pub const CONNECTOR_PROP_BLOBCOUNT: u32 = 12 as u32;
pub const CONNECTOR_PROP_OUT_FB: u32 = 12 as u32;
pub const CONNECTOR_PROP_RETIRE_FENCE: u32 = 13 as u32;
pub const CONN_PROP_RETIRE_FENCE_OFFSET: u32 = 14 as u32;
pub const CONNECTOR_PROP_DST_X: u32 = 15 as u32;
pub const CONNECTOR_PROP_DST_Y: u32 = 16 as u32;
pub const CONNECTOR_PROP_DST_W: u32 = 17 as u32;
pub const CONNECTOR_PROP_DST_H: u32 = 18 as u32;
pub const CONNECTOR_PROP_ROI_V1: u32 = 19 as u32;
pub const CONNECTOR_PROP_BL_SCALE: u32 = 20 as u32;
pub const CONNECTOR_PROP_SV_BL_SCALE: u32 = 21 as u32;
pub const CONNECTOR_PROP_SUPPORTED_COLORSPACES: u32 = 22 as u32;
pub const CONNECTOR_PROP_DYN_BIT_CLK: u32 = 23 as u32;
pub const CONNECTOR_PROP_DIMMING_CTRL: u32 = 24 as u32;
pub const CONNECTOR_PROP_DIMMING_MIN_BL: u32 = 25 as u32;
pub const CONNECTOR_PROP_EARLY_FENCE_LINE: u32 = 26 as u32;
pub const CONNECTOR_PROP_DYN_TRANSFER_TIME: u32 = 27 as u32;
pub const CONNECTOR_PROP_BRIGHTNESS: u32 = 28 as u32;
pub const CONNECTOR_PROP_TOPOLOGY_NAME: u32 = 29 as u32;
pub const CONNECTOR_PROP_TOPOLOGY_CONTROL: u32 = 30 as u32;
pub const CONNECTOR_PROP_AUTOREFRESH: u32 = 31 as u32;
pub const CONNECTOR_PROP_LP: u32 = 32 as u32;
pub const CONNECTOR_PROP_FB_TRANSLATION_MODE: u32 = 33 as u32;
pub const CONNECTOR_PROP_QSYNC_MODE: u32 = 34 as u32;
pub const CONNECTOR_PROP_CMD_FRAME_TRIGGER_MODE: u32 = 35 as u32;
pub const CONNECTOR_PROP_SET_PANEL_MODE: u32 = 36 as u32;
pub const CONNECTOR_PROP_AVR_STEP_STATE: u32 = 37 as u32;
pub const CONNECTOR_PROP_EPT: u32 = 38 as u32;
pub const CONNECTOR_PROP_EPT_FPS: u32 = 39 as u32;
pub const CONNECTOR_PROP_FRAME_INTERVAL: u32 = 40 as u32;
pub const CONNECTOR_PROP_USECASE_IDX: u32 = 41 as u32;
pub const CONNECTOR_PROP_CACHE_STATE: u32 = 42 as u32;
pub const CONNECTOR_PROP_DSC_MODE: u32 = 43 as u32;
pub const CONNECTOR_PROP_WB_USAGE_TYPE: u32 = 44 as u32;
pub const CONNECTOR_PROP_WB_ROT_TYPE: u32 = 45 as u32;
pub const CONNECTOR_PROP_WB_ROT_BYTES_PER_CLK: u32 = 46 as u32;
pub const CONNECTOR_PROP_BPP_MODE: u32 = 47 as u32;
pub const CONNECTOR_PROP_WCM_MODE: u32 = 48 as u32;
pub const CONNECTOR_PROP_COUNT: u32 = 49 as u32;

// enum msm_mmu_domain_type
pub const MSM_SMMU_DOMAIN_UNSECURE: u32 = 0 as u32;
pub const MSM_SMMU_DOMAIN_NRT_UNSECURE: u32 = 1 as u32;
pub const MSM_SMMU_DOMAIN_SECURE: u32 = 2 as u32;
pub const MSM_SMMU_DOMAIN_NRT_SECURE: u32 = 3 as u32;
pub const MSM_SMMU_DOMAIN_MAX: u32 = 4 as u32;

// enum panel_event_notification_type
pub const DRM_PANEL_EVENT_NONE: u32 = 0 as u32;
pub const DRM_PANEL_EVENT_BLANK: u32 = 1 as u32;
pub const DRM_PANEL_EVENT_UNBLANK: u32 = 2 as u32;
pub const DRM_PANEL_EVENT_BLANK_LP: u32 = 3 as u32;
pub const DRM_PANEL_EVENT_FPS_CHANGE: u32 = 4 as u32;
pub const DRM_PANEL_EVENT_HBM_ON: u32 = 5 as u32;
pub const DRM_PANEL_EVENT_HBM_OFF: u32 = 6 as u32;
pub const DRM_PANEL_EVENT_MAX: u32 = 7 as u32;

// enum panel_event_notifier_tag
pub const PANEL_EVENT_NOTIFICATION_NONE: u32 = 0 as u32;
pub const PANEL_EVENT_NOTIFICATION_PRIMARY: u32 = 1 as u32;
pub const PANEL_EVENT_NOTIFICATION_SECONDARY: u32 = 2 as u32;
pub const PANEL_EVENT_NOTIFICATION_MAX: u32 = 3 as u32;

// enum panel_op_mode
pub const MSM_DISPLAY_VIDEO_MODE: u32 = 1 as u32;
pub const MSM_DISPLAY_CMD_MODE: u32 = 2 as u32;
pub const MSM_DISPLAY_MODE_MAX: u32 = 4 as u32;

// enum sde_hdcp_state
pub const HDCP_STATE_INACTIVE: u32 = 0 as u32;
pub const HDCP_STATE_AUTHENTICATING: u32 = 1 as u32;
pub const HDCP_STATE_AUTHENTICATED: u32 = 2 as u32;
pub const HDCP_STATE_AUTH_FAIL: u32 = 3 as u32;

// enum sde_hdcp_version
pub const HDCP_VERSION_NONE: u32 = 0 as u32;
pub const HDCP_VERSION_1X: u32 = 1 as u32;
pub const HDCP_VERSION_2P2: u32 = 2 as u32;
pub const HDCP_VERSION_MAX: u32 = 4 as u32;

// enum sid_switch_direction
pub const SID_ACQUIRE: u32 = 0 as u32;
pub const SID_RELEASE: u32 = 1 as u32;

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_0d538a804098 {
    pub arg: *mut core::ffi::c_void,
    pub str: *const kparam_string,
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for __anon_rec_0d538a804098 {}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_0d538a804098>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_0d538a804098>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_0dd951d79f1b {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_0dd951d79f1b {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_0dd951d79f1b>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_0dd951d79f1b>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_1b8d7bb6a32f {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_1b8d7bb6a32f {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_1b8d7bb6a32f>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_1b8d7bb6a32f>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_258d5df3bed6 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_258d5df3bed6 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_258d5df3bed6>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_258d5df3bed6>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_448d80d7e350 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_448d80d7e350 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_448d80d7e350>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_448d80d7e350>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_448d80f4c9b6 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_448d80f4c9b6 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_448d80f4c9b6>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_448d80f4c9b6>()];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_81c312f35e02 {
    pub vm_start: u64,
    pub _kforge_size_pad: [u8; 16],
}
unsafe impl Sync for __anon_rec_81c312f35e02 {}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_81c312f35e02>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_81c312f35e02>()];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_8edb91cd69fe {
    pub val: atomic_t,
    pub _kforge_size_pad: [u8; 4],
}
unsafe impl Sync for __anon_rec_8edb91cd69fe {}
const _: [(); 4] = [(); core::mem::size_of::<__anon_rec_8edb91cd69fe>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_8edb91cd69fe>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_92834df03a5d {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_92834df03a5d {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_92834df03a5d>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_92834df03a5d>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_92834df42334 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_92834df42334 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_92834df42334>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_92834df42334>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_92834df4a60b {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_92834df4a60b {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_92834df4a60b>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_92834df4a60b>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_92834df88ee2 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_92834df88ee2 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_92834df88ee2>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_92834df88ee2>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_92834dfc77b9 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_92834dfc77b9 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_92834dfc77b9>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_92834dfc77b9>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_92834dfcfa90 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_92834dfcfa90 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_92834dfcfa90>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_92834dfcfa90>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_92834e00e367 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_92834e00e367 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_92834e00e367>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_92834e00e367>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_92834e04cc3e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_92834e04cc3e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_92834e04cc3e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_92834e04cc3e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_92834e054f15 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_92834e054f15 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_92834e054f15>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_92834e054f15>()];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_978d034099df {
    pub framerate: u32, // offset=0
    pub cfg_index: i32, // offset=4
}
unsafe impl Sync for __anon_rec_978d034099df {}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_978d034099df>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_978d034099df>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_978d034099df, framerate)];
const _: [(); 4] = [(); core::mem::offset_of!(__anon_rec_978d034099df, cfg_index)];

// module-local | clang sizeof=264 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_9ef40947f0ee {
    pub size: u64, // offset=0
    pub paddr: u64, // offset=8
    pub mm: drm_mm, // offset=16
    pub lock: spinlock, // offset=256
    _pad_0: [u8; 4],
}
unsafe impl Sync for __anon_rec_9ef40947f0ee {}
const _: [(); 264] = [(); core::mem::size_of::<__anon_rec_9ef40947f0ee>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_9ef40947f0ee>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_9ef40947f0ee, size)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_9ef40947f0ee, paddr)];
const _: [(); 16] = [(); core::mem::offset_of!(__anon_rec_9ef40947f0ee, mm)];
const _: [(); 256] = [(); core::mem::offset_of!(__anon_rec_9ef40947f0ee, lock)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_af5425028a25 {
    pub framerate: u32, // offset=0
    pub cfg_index: i32, // offset=4
}
unsafe impl Sync for __anon_rec_af5425028a25 {}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_af5425028a25>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_af5425028a25>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_af5425028a25, framerate)];
const _: [(); 4] = [(); core::mem::offset_of!(__anon_rec_af5425028a25, cfg_index)];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_bb8351c6d3e9 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_bb8351c6d3e9 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_bb8351c6d3e9>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_bb8351c6d3e9>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_bb8351c756c0 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_bb8351c756c0 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_bb8351c756c0>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_bb8351c756c0>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_bb8351cb3f97 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_bb8351cb3f97 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_bb8351cb3f97>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_bb8351cb3f97>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_bb8351d77cf3 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_bb8351d77cf3 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_bb8351d77cf3>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_bb8351d77cf3>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_bb8351d7ffca {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_bb8351d7ffca {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_bb8351d7ffca>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_bb8351d7ffca>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_cb3025c1856d {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_cb3025c1856d {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_cb3025c1856d>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_cb3025c1856d>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_e54ad8216e1b {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_e54ad8216e1b {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_e54ad8216e1b>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_e54ad8216e1b>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_e54ad83682d3 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_e54ad83682d3 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_e54ad83682d3>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_e54ad83682d3>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_e54ad842c02f {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_e54ad842c02f {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_e54ad842c02f>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_e54ad842c02f>()];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_efd52644ded6 {
    pub rlock: raw_spinlock,
    pub _kforge_size_pad: [u8; 4],
}
unsafe impl Sync for __anon_rec_efd52644ded6 {}
const _: [(); 4] = [(); core::mem::size_of::<__anon_rec_efd52644ded6>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_efd52644ded6>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f28d7653c494 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_f28d7653c494 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_f28d7653c494>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_f28d7653c494>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f28d7667d39e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_f28d7667d39e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_f28d7667d39e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_f28d7667d39e>()];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __drm_connnectors_state {
    pub ptr: *mut drm_connector, // offset=0
    _pad_0: [u8; 8],
    pub old_state: *mut drm_connector_state, // offset=16
    pub new_state: *mut drm_connector_state, // offset=24
    _pad_1: [u8; 8],
}
unsafe impl Sync for __drm_connnectors_state {}
const _: [(); 40] = [(); core::mem::size_of::<__drm_connnectors_state>()];
const _: [(); 8] = [(); core::mem::align_of::<__drm_connnectors_state>()];
const _: [(); 0] = [(); core::mem::offset_of!(__drm_connnectors_state, ptr)];
const _: [(); 16] = [(); core::mem::offset_of!(__drm_connnectors_state, old_state)];
const _: [(); 24] = [(); core::mem::offset_of!(__drm_connnectors_state, new_state)];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __drm_crtcs_state {
    pub ptr: *mut drm_crtc, // offset=0
    _pad_0: [u8; 8],
    pub old_state: *mut drm_crtc_state, // offset=16
    pub new_state: *mut drm_crtc_state, // offset=24
    _pad_1: [u8; 24],
}
unsafe impl Sync for __drm_crtcs_state {}
const _: [(); 56] = [(); core::mem::size_of::<__drm_crtcs_state>()];
const _: [(); 8] = [(); core::mem::align_of::<__drm_crtcs_state>()];
const _: [(); 0] = [(); core::mem::offset_of!(__drm_crtcs_state, ptr)];
const _: [(); 16] = [(); core::mem::offset_of!(__drm_crtcs_state, old_state)];
const _: [(); 24] = [(); core::mem::offset_of!(__drm_crtcs_state, new_state)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __drm_planes_state {
    pub ptr: *mut drm_plane, // offset=0
    _pad_0: [u8; 8],
    pub old_state: *mut drm_plane_state, // offset=16
    pub new_state: *mut drm_plane_state, // offset=24
}
unsafe impl Sync for __drm_planes_state {}
const _: [(); 32] = [(); core::mem::size_of::<__drm_planes_state>()];
const _: [(); 8] = [(); core::mem::align_of::<__drm_planes_state>()];
const _: [(); 0] = [(); core::mem::offset_of!(__drm_planes_state, ptr)];
const _: [(); 16] = [(); core::mem::offset_of!(__drm_planes_state, old_state)];
const _: [(); 24] = [(); core::mem::offset_of!(__drm_planes_state, new_state)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct __va_list {
    _pad_0: [u8; 32],
}
unsafe impl Sync for __va_list {}
const _: [(); 32] = [(); core::mem::size_of::<__va_list>()];
const _: [(); 8] = [(); core::mem::align_of::<__va_list>()];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct _ddebug {
    _pad_0: [u8; 56],
}
unsafe impl Sync for _ddebug {}
const _: [(); 56] = [(); core::mem::size_of::<_ddebug>()];
const _: [(); 8] = [(); core::mem::align_of::<_ddebug>()];

// kernel-abi | clang sizeof=152 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct address_space {
    _pad_0: [u8; 152],
}
unsafe impl Sync for address_space {}
const _: [(); 152] = [(); core::mem::size_of::<address_space>()];
const _: [(); 8] = [(); core::mem::align_of::<address_space>()];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct alloc_tag {
    _pad_0: [u8; 40],
}
unsafe impl Sync for alloc_tag {}
const _: [(); 40] = [(); core::mem::size_of::<alloc_tag>()];
const _: [(); 8] = [(); core::mem::align_of::<alloc_tag>()];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct aspace_client {
    pub cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, bool)>, // offset=0
    pub cb_data: *mut core::ffi::c_void, // offset=8
    pub list: list_head, // offset=16
}
unsafe impl Sync for aspace_client {}
const _: [(); 32] = [(); core::mem::size_of::<aspace_client>()];
const _: [(); 8] = [(); core::mem::align_of::<aspace_client>()];
const _: [(); 0] = [(); core::mem::offset_of!(aspace_client, cb)];
const _: [(); 8] = [(); core::mem::offset_of!(aspace_client, cb_data)];
const _: [(); 16] = [(); core::mem::offset_of!(aspace_client, list)];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct atomic64_t {
    pub counter: i64, // offset=0
}
unsafe impl Sync for atomic64_t {}
const _: [(); 8] = [(); core::mem::size_of::<atomic64_t>()];
const _: [(); 8] = [(); core::mem::align_of::<atomic64_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(atomic64_t, counter)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct atomic_t {
    pub counter: i32, // offset=0
}
unsafe impl Sync for atomic_t {}
const _: [(); 4] = [(); core::mem::size_of::<atomic_t>()];
const _: [(); 4] = [(); core::mem::align_of::<atomic_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(atomic_t, counter)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct attribute {
    pub name: *const u8, // offset=0
    pub mode: u16, // offset=8
    _pad_0: [u8; 6],
}
unsafe impl Sync for attribute {}
const _: [(); 16] = [(); core::mem::size_of::<attribute>()];
const _: [(); 8] = [(); core::mem::align_of::<attribute>()];
const _: [(); 0] = [(); core::mem::offset_of!(attribute, name)];
const _: [(); 8] = [(); core::mem::offset_of!(attribute, mode)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct attribute_group {
    _pad_0: [u8; 32],
    pub attrs: *mut *mut attribute, // offset=32
    _pad_1: [u8; 8],
}
unsafe impl Sync for attribute_group {}
const _: [(); 48] = [(); core::mem::size_of::<attribute_group>()];
const _: [(); 8] = [(); core::mem::align_of::<attribute_group>()];
const _: [(); 32] = [(); core::mem::offset_of!(attribute_group, attrs)];

// kernel-abi | clang sizeof=928 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct backlight_device {
    pub props: backlight_properties, // offset=0
    _pad_0: [u8; 72],
    pub dev: device, // offset=96
    _pad_1: [u8; 8],
}
unsafe impl Sync for backlight_device {}
const _: [(); 928] = [(); core::mem::size_of::<backlight_device>()];
const _: [(); 8] = [(); core::mem::align_of::<backlight_device>()];
const _: [(); 0] = [(); core::mem::offset_of!(backlight_device, props)];
const _: [(); 96] = [(); core::mem::offset_of!(backlight_device, dev)];

// kernel-abi | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct backlight_properties {
    _pad_0: [u8; 4],
    pub max_brightness: i32, // offset=4
    _pad_1: [u8; 16],
}
unsafe impl Sync for backlight_properties {}
const _: [(); 24] = [(); core::mem::size_of::<backlight_properties>()];
const _: [(); 4] = [(); core::mem::align_of::<backlight_properties>()];
const _: [(); 4] = [(); core::mem::offset_of!(backlight_properties, max_brightness)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct blocking_notifier_head {
    pub rwsem: rw_semaphore, // offset=0
    pub head: *mut notifier_block, // offset=32
}
unsafe impl Sync for blocking_notifier_head {}
const _: [(); 40] = [(); core::mem::size_of::<blocking_notifier_head>()];
const _: [(); 8] = [(); core::mem::align_of::<blocking_notifier_head>()];
const _: [(); 0] = [(); core::mem::offset_of!(blocking_notifier_head, rwsem)];
const _: [(); 32] = [(); core::mem::offset_of!(blocking_notifier_head, head)];

// module-local | clang sizeof=4832 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct calc_hw_vsync {
    pub vsyc_info: [hw_vsync_info; 200], // offset=0
    pub vsync_count: i32, // offset=4800
    _pad_0: [u8; 4],
    pub last_timestamp: i64, // offset=4808
    pub measured_vsync_period_ns: u64, // offset=4816
    pub measured_fps_x1000: u64, // offset=4824
}
unsafe impl Sync for calc_hw_vsync {}
const _: [(); 4832] = [(); core::mem::size_of::<calc_hw_vsync>()];
const _: [(); 8] = [(); core::mem::align_of::<calc_hw_vsync>()];
const _: [(); 0] = [(); core::mem::offset_of!(calc_hw_vsync, vsyc_info)];
const _: [(); 4800] = [(); core::mem::offset_of!(calc_hw_vsync, vsync_count)];
const _: [(); 4808] = [(); core::mem::offset_of!(calc_hw_vsync, last_timestamp)];
const _: [(); 4816] = [(); core::mem::offset_of!(calc_hw_vsync, measured_vsync_period_ns)];
const _: [(); 4824] = [(); core::mem::offset_of!(calc_hw_vsync, measured_fps_x1000)];

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cdev {
    pub kobj: kobject, // offset=0
    pub owner: *mut module, // offset=64
    pub ops: *const file_operations, // offset=72
    _pad_0: [u8; 16],
    pub dev: u32, // offset=96
    _pad_1: [u8; 4],
}
unsafe impl Sync for cdev {}
const _: [(); 104] = [(); core::mem::size_of::<cdev>()];
const _: [(); 8] = [(); core::mem::align_of::<cdev>()];
const _: [(); 0] = [(); core::mem::offset_of!(cdev, kobj)];
const _: [(); 64] = [(); core::mem::offset_of!(cdev, owner)];
const _: [(); 72] = [(); core::mem::offset_of!(cdev, ops)];
const _: [(); 96] = [(); core::mem::offset_of!(cdev, dev)];

// kernel-abi | clang sizeof=96 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct class {
    _pad_0: [u8; 32],
    pub devnode: Option<unsafe extern "C" fn(*const device, *mut u16) -> *mut u8>, // offset=32
    _pad_1: [u8; 56],
}
unsafe impl Sync for class {}
const _: [(); 96] = [(); core::mem::size_of::<class>()];
const _: [(); 8] = [(); core::mem::align_of::<class>()];
const _: [(); 32] = [(); core::mem::offset_of!(class, devnode)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct clk { _opaque: [u8; 0] }
unsafe impl Sync for clk {}

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct clk_bulk_data {
    pub id: *const u8, // offset=0
    pub clk: *mut clk, // offset=8
}
unsafe impl Sync for clk_bulk_data {}
const _: [(); 16] = [(); core::mem::size_of::<clk_bulk_data>()];
const _: [(); 8] = [(); core::mem::align_of::<clk_bulk_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(clk_bulk_data, id)];
const _: [(); 8] = [(); core::mem::offset_of!(clk_bulk_data, clk)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct clk_hw {
    _pad_0: [u8; 16],
    pub init: *const clk_init_data, // offset=16
}
unsafe impl Sync for clk_hw {}
const _: [(); 24] = [(); core::mem::size_of::<clk_hw>()];
const _: [(); 8] = [(); core::mem::align_of::<clk_hw>()];
const _: [(); 16] = [(); core::mem::offset_of!(clk_hw, init)];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct clk_init_data {
    pub name: *const u8, // offset=0
    pub ops: *const clk_ops, // offset=8
    _pad_0: [u8; 40],
}
unsafe impl Sync for clk_init_data {}
const _: [(); 56] = [(); core::mem::size_of::<clk_init_data>()];
const _: [(); 8] = [(); core::mem::align_of::<clk_init_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(clk_init_data, name)];
const _: [(); 8] = [(); core::mem::offset_of!(clk_init_data, ops)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct clk_onecell_data {
    pub clks: *mut *mut clk, // offset=0
    pub clk_num: u32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for clk_onecell_data {}
const _: [(); 16] = [(); core::mem::size_of::<clk_onecell_data>()];
const _: [(); 8] = [(); core::mem::align_of::<clk_onecell_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(clk_onecell_data, clks)];
const _: [(); 8] = [(); core::mem::offset_of!(clk_onecell_data, clk_num)];

// kernel-abi | clang sizeof=216 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct clk_ops {
    _pad_0: [u8; 80],
    pub recalc_rate: Option<unsafe extern "C" fn(*mut clk_hw, u64) -> u64>, // offset=80
    pub determine_rate: Option<unsafe extern "C" fn(*mut clk_hw, *mut clk_rate_request) -> i32>, // offset=88
    _pad_1: [u8; 120],
}
unsafe impl Sync for clk_ops {}
const _: [(); 216] = [(); core::mem::size_of::<clk_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<clk_ops>()];
const _: [(); 80] = [(); core::mem::offset_of!(clk_ops, recalc_rate)];
const _: [(); 88] = [(); core::mem::offset_of!(clk_ops, determine_rate)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct clk_rate_request {
    _pad_0: [u8; 8],
    pub rate: u64, // offset=8
    _pad_1: [u8; 16],
    pub best_parent_rate: u64, // offset=32
    _pad_2: [u8; 8],
}
unsafe impl Sync for clk_rate_request {}
const _: [(); 48] = [(); core::mem::size_of::<clk_rate_request>()];
const _: [(); 8] = [(); core::mem::align_of::<clk_rate_request>()];
const _: [(); 8] = [(); core::mem::offset_of!(clk_rate_request, rate)];
const _: [(); 32] = [(); core::mem::offset_of!(clk_rate_request, best_parent_rate)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct completion {
    _pad_0: [u8; 32],
}
unsafe impl Sync for completion {}
const _: [(); 32] = [(); core::mem::size_of::<completion>()];
const _: [(); 8] = [(); core::mem::align_of::<completion>()];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct component_master_ops {
    pub bind: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=0
    pub unbind: Option<unsafe extern "C" fn(*mut device)>, // offset=8
}
unsafe impl Sync for component_master_ops {}
const _: [(); 16] = [(); core::mem::size_of::<component_master_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<component_master_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(component_master_ops, bind)];
const _: [(); 8] = [(); core::mem::offset_of!(component_master_ops, unbind)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct component_match { _opaque: [u8; 0] }
unsafe impl Sync for component_match {}

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct component_ops {
    pub bind: Option<unsafe extern "C" fn(*mut device, *mut device, *mut core::ffi::c_void) -> i32>, // offset=0
    pub unbind: Option<unsafe extern "C" fn(*mut device, *mut device, *mut core::ffi::c_void)>, // offset=8
}
unsafe impl Sync for component_ops {}
const _: [(); 16] = [(); core::mem::size_of::<component_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<component_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(component_ops, bind)];
const _: [(); 8] = [(); core::mem::offset_of!(component_ops, unbind)];

// module-local | clang sizeof=301 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dc_lut_cfg {
    pub update_done: bool, // offset=0
    pub enter_dc_lut: [[u8; 75]; 2], // offset=1
    pub exit_dc_lut: [[u8; 75]; 2], // offset=151
}
unsafe impl Sync for dc_lut_cfg {}
const _: [(); 301] = [(); core::mem::size_of::<dc_lut_cfg>()];
const _: [(); 1] = [(); core::mem::align_of::<dc_lut_cfg>()];
const _: [(); 0] = [(); core::mem::offset_of!(dc_lut_cfg, update_done)];
const _: [(); 1] = [(); core::mem::offset_of!(dc_lut_cfg, enter_dc_lut)];
const _: [(); 151] = [(); core::mem::offset_of!(dc_lut_cfg, exit_dc_lut)];

// kernel-abi | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct delayed_work {
    pub work: work_struct, // offset=0
    pub timer: timer_list, // offset=32
    _pad_0: [u8; 16],
}
unsafe impl Sync for delayed_work {}
const _: [(); 88] = [(); core::mem::size_of::<delayed_work>()];
const _: [(); 8] = [(); core::mem::align_of::<delayed_work>()];
const _: [(); 0] = [(); core::mem::offset_of!(delayed_work, work)];
const _: [(); 32] = [(); core::mem::offset_of!(delayed_work, timer)];

// kernel-abi | clang sizeof=192 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct dentry {
    _pad_0: [u8; 192],
}
unsafe impl Sync for dentry {}
const _: [(); 192] = [(); core::mem::size_of::<dentry>()];
const _: [(); 8] = [(); core::mem::align_of::<dentry>()];

// kernel-abi | clang sizeof=184 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dev_pm_ops {
    pub prepare: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=0
    pub complete: Option<unsafe extern "C" fn(*mut device)>, // offset=8
    pub suspend: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=16
    pub resume: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=24
    pub freeze: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=32
    pub thaw: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=40
    pub poweroff: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=48
    pub restore: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=56
    _pad_0: [u8; 96],
    pub runtime_suspend: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=160
    pub runtime_resume: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=168
    pub runtime_idle: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=176
}
unsafe impl Sync for dev_pm_ops {}
const _: [(); 184] = [(); core::mem::size_of::<dev_pm_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<dev_pm_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(dev_pm_ops, prepare)];
const _: [(); 8] = [(); core::mem::offset_of!(dev_pm_ops, complete)];
const _: [(); 16] = [(); core::mem::offset_of!(dev_pm_ops, suspend)];
const _: [(); 24] = [(); core::mem::offset_of!(dev_pm_ops, resume)];
const _: [(); 32] = [(); core::mem::offset_of!(dev_pm_ops, freeze)];
const _: [(); 40] = [(); core::mem::offset_of!(dev_pm_ops, thaw)];
const _: [(); 48] = [(); core::mem::offset_of!(dev_pm_ops, poweroff)];
const _: [(); 56] = [(); core::mem::offset_of!(dev_pm_ops, restore)];
const _: [(); 160] = [(); core::mem::offset_of!(dev_pm_ops, runtime_suspend)];
const _: [(); 168] = [(); core::mem::offset_of!(dev_pm_ops, runtime_resume)];
const _: [(); 176] = [(); core::mem::offset_of!(dev_pm_ops, runtime_idle)];

// kernel-abi | clang sizeof=72 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct dev_pm_qos_request {
    _pad_0: [u8; 72],
}
unsafe impl Sync for dev_pm_qos_request {}
const _: [(); 72] = [(); core::mem::size_of::<dev_pm_qos_request>()];
const _: [(); 8] = [(); core::mem::align_of::<dev_pm_qos_request>()];

// kernel-abi | clang sizeof=824 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device {
    pub kobj: kobject, // offset=0
    pub parent: *mut device, // offset=64
    _pad_0: [u8; 544],
    pub coherent_dma_mask: u64, // offset=616
    _pad_1: [u8; 16],
    pub dma_parms: *mut device_dma_parameters, // offset=640
    _pad_2: [u8; 64],
    pub of_node: *mut device_node, // offset=712
    _pad_3: [u8; 40],
    pub class: *const class, // offset=760
    _pad_4: [u8; 56],
}
unsafe impl Sync for device {}
const _: [(); 824] = [(); core::mem::size_of::<device>()];
const _: [(); 8] = [(); core::mem::align_of::<device>()];
const _: [(); 0] = [(); core::mem::offset_of!(device, kobj)];
const _: [(); 64] = [(); core::mem::offset_of!(device, parent)];
const _: [(); 616] = [(); core::mem::offset_of!(device, coherent_dma_mask)];
const _: [(); 640] = [(); core::mem::offset_of!(device, dma_parms)];
const _: [(); 712] = [(); core::mem::offset_of!(device, of_node)];
const _: [(); 760] = [(); core::mem::offset_of!(device, class)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device_attribute {
    pub attr: attribute, // offset=0
    pub show: Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *mut u8) -> i64>, // offset=16
    pub store: Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>, // offset=24
}
unsafe impl Sync for device_attribute {}
const _: [(); 32] = [(); core::mem::size_of::<device_attribute>()];
const _: [(); 8] = [(); core::mem::align_of::<device_attribute>()];
const _: [(); 0] = [(); core::mem::offset_of!(device_attribute, attr)];
const _: [(); 16] = [(); core::mem::offset_of!(device_attribute, show)];
const _: [(); 24] = [(); core::mem::offset_of!(device_attribute, store)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct device_dma_parameters {
    _pad_0: [u8; 16],
}
unsafe impl Sync for device_dma_parameters {}
const _: [(); 16] = [(); core::mem::size_of::<device_dma_parameters>()];
const _: [(); 8] = [(); core::mem::align_of::<device_dma_parameters>()];

// kernel-abi | clang sizeof=152 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device_driver {
    pub name: *const u8, // offset=0
    _pad_0: [u8; 24],
    pub suppress_bind_attrs: bool, // offset=32
    _pad_1: [u8; 7],
    pub of_match_table: *const of_device_id, // offset=40
    _pad_2: [u8; 72],
    pub pm: *const dev_pm_ops, // offset=120
    _pad_3: [u8; 24],
}
unsafe impl Sync for device_driver {}
const _: [(); 152] = [(); core::mem::size_of::<device_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<device_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(device_driver, name)];
const _: [(); 32] = [(); core::mem::offset_of!(device_driver, suppress_bind_attrs)];
const _: [(); 40] = [(); core::mem::offset_of!(device_driver, of_match_table)];
const _: [(); 120] = [(); core::mem::offset_of!(device_driver, pm)];

// kernel-abi | clang sizeof=208 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct device_node {
    _pad_0: [u8; 208],
}
unsafe impl Sync for device_node {}
const _: [(); 208] = [(); core::mem::size_of::<device_node>()];
const _: [(); 8] = [(); core::mem::align_of::<device_node>()];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct disp_base {
    pub flag: u32, // offset=0
    pub disp_id: u32, // offset=4
}
unsafe impl Sync for disp_base {}
const _: [(); 8] = [(); core::mem::size_of::<disp_base>()];
const _: [(); 4] = [(); core::mem::align_of::<disp_base>()];
const _: [(); 0] = [(); core::mem::offset_of!(disp_base, flag)];
const _: [(); 4] = [(); core::mem::offset_of!(disp_base, disp_id)];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct disp_brightness_req {
    pub base: disp_base, // offset=0
    pub brightness: u32, // offset=8
    pub brightness_clone: u32, // offset=12
}
unsafe impl Sync for disp_brightness_req {}
const _: [(); 16] = [(); core::mem::size_of::<disp_brightness_req>()];
const _: [(); 4] = [(); core::mem::align_of::<disp_brightness_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(disp_brightness_req, base)];
const _: [(); 8] = [(); core::mem::offset_of!(disp_brightness_req, brightness)];
const _: [(); 12] = [(); core::mem::offset_of!(disp_brightness_req, brightness_clone)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct disp_core {
    pub class: *mut class, // offset=0
    pub debugfs_dir: *mut dentry, // offset=8
    pub procfs_dir: *mut proc_dir_entry, // offset=16
}
unsafe impl Sync for disp_core {}
const _: [(); 24] = [(); core::mem::size_of::<disp_core>()];
const _: [(); 8] = [(); core::mem::align_of::<disp_core>()];
const _: [(); 0] = [(); core::mem::offset_of!(disp_core, class)];
const _: [(); 8] = [(); core::mem::offset_of!(disp_core, debugfs_dir)];
const _: [(); 16] = [(); core::mem::offset_of!(disp_core, procfs_dir)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct disp_count_info {
    pub count_info_type: u32, // offset=0
    pub count_info_val: i32, // offset=4
    pub tx_len: u32, // offset=8
    _pad_0: [u8; 4],
    pub tx_ptr: *mut u8, // offset=16
    pub rx_len: u32, // offset=24
    _pad_1: [u8; 4],
    pub rx_ptr: *mut u8, // offset=32
}
unsafe impl Sync for disp_count_info {}
const _: [(); 40] = [(); core::mem::size_of::<disp_count_info>()];
const _: [(); 8] = [(); core::mem::align_of::<disp_count_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(disp_count_info, count_info_type)];
const _: [(); 4] = [(); core::mem::offset_of!(disp_count_info, count_info_val)];
const _: [(); 8] = [(); core::mem::offset_of!(disp_count_info, tx_len)];
const _: [(); 16] = [(); core::mem::offset_of!(disp_count_info, tx_ptr)];
const _: [(); 24] = [(); core::mem::offset_of!(disp_count_info, rx_len)];
const _: [(); 32] = [(); core::mem::offset_of!(disp_count_info, rx_ptr)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct disp_count_info_req {
    pub base: disp_base, // offset=0
    pub count_info_type: u32, // offset=8
    pub count_info_val: i32, // offset=12
    pub tx_len: u32, // offset=16
    _pad_0: [u8; 4],
    pub tx_ptr: u64, // offset=24
    pub rx_len: u32, // offset=32
    _pad_1: [u8; 4],
    pub rx_ptr: u64, // offset=40
}
unsafe impl Sync for disp_count_info_req {}
const _: [(); 48] = [(); core::mem::size_of::<disp_count_info_req>()];
const _: [(); 8] = [(); core::mem::align_of::<disp_count_info_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(disp_count_info_req, base)];
const _: [(); 8] = [(); core::mem::offset_of!(disp_count_info_req, count_info_type)];
const _: [(); 12] = [(); core::mem::offset_of!(disp_count_info_req, count_info_val)];
const _: [(); 16] = [(); core::mem::offset_of!(disp_count_info_req, tx_len)];
const _: [(); 24] = [(); core::mem::offset_of!(disp_count_info_req, tx_ptr)];
const _: [(); 32] = [(); core::mem::offset_of!(disp_count_info_req, rx_len)];
const _: [(); 40] = [(); core::mem::offset_of!(disp_count_info_req, rx_ptr)];

// module-local | clang sizeof=104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct disp_delayed_work {
    pub delayed_work: kthread_delayed_work, // offset=0
    pub dd_ptr: *mut disp_display, // offset=80
    pub wq: *mut wait_queue_head, // offset=88
    pub data: *mut core::ffi::c_void, // offset=96
}
unsafe impl Sync for disp_delayed_work {}
const _: [(); 104] = [(); core::mem::size_of::<disp_delayed_work>()];
const _: [(); 8] = [(); core::mem::align_of::<disp_delayed_work>()];
const _: [(); 0] = [(); core::mem::offset_of!(disp_delayed_work, delayed_work)];
const _: [(); 80] = [(); core::mem::offset_of!(disp_delayed_work, dd_ptr)];
const _: [(); 88] = [(); core::mem::offset_of!(disp_delayed_work, wq)];
const _: [(); 96] = [(); core::mem::offset_of!(disp_delayed_work, data)];

// module-local | clang sizeof=96 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct disp_display {
    pub dev: *mut device, // offset=0
    pub display: *mut core::ffi::c_void, // offset=8
    pub disp_id: i32, // offset=16
    pub intf_type: i32, // offset=20
    pub mutex_lock: mutex, // offset=24
    pub worker: *mut kthread_worker, // offset=48
    pub pending_wq: wait_queue_head, // offset=56
    pub pending_doze_cnt: atomic_t, // offset=80
    _pad_0: [u8; 4],
    pub lhbm_fod_ptr: *mut disp_lhbm_fod, // offset=88
}
unsafe impl Sync for disp_display {}
const _: [(); 96] = [(); core::mem::size_of::<disp_display>()];
const _: [(); 8] = [(); core::mem::align_of::<disp_display>()];
const _: [(); 0] = [(); core::mem::offset_of!(disp_display, dev)];
const _: [(); 8] = [(); core::mem::offset_of!(disp_display, display)];
const _: [(); 16] = [(); core::mem::offset_of!(disp_display, disp_id)];
const _: [(); 20] = [(); core::mem::offset_of!(disp_display, intf_type)];
const _: [(); 24] = [(); core::mem::offset_of!(disp_display, mutex_lock)];
const _: [(); 48] = [(); core::mem::offset_of!(disp_display, worker)];
const _: [(); 56] = [(); core::mem::offset_of!(disp_display, pending_wq)];
const _: [(); 80] = [(); core::mem::offset_of!(disp_display, pending_doze_cnt)];
const _: [(); 88] = [(); core::mem::offset_of!(disp_display, lhbm_fod_ptr)];

// module-local | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct disp_display_client {
    pub evbit: [u64; 1], // offset=0
}
unsafe impl Sync for disp_display_client {}
const _: [(); 8] = [(); core::mem::size_of::<disp_display_client>()];
const _: [(); 8] = [(); core::mem::align_of::<disp_display_client>()];
const _: [(); 0] = [(); core::mem::offset_of!(disp_display_client, evbit)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct disp_doze_brightness_req {
    pub base: disp_base, // offset=0
    pub doze_brightness: u32, // offset=8
}
unsafe impl Sync for disp_doze_brightness_req {}
const _: [(); 12] = [(); core::mem::size_of::<disp_doze_brightness_req>()];
const _: [(); 4] = [(); core::mem::align_of::<disp_doze_brightness_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(disp_doze_brightness_req, base)];
const _: [(); 8] = [(); core::mem::offset_of!(disp_doze_brightness_req, doze_brightness)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct disp_dsi_cmd_req {
    pub base: disp_base, // offset=0
    pub tx_state: u8, // offset=8
    _pad_0: [u8; 3],
    pub tx_len: u32, // offset=12
    pub tx_ptr: u64, // offset=16
    _pad_1: [u8; 4],
    pub rx_len: u32, // offset=28
    pub rx_ptr: u64, // offset=32
}
unsafe impl Sync for disp_dsi_cmd_req {}
const _: [(); 40] = [(); core::mem::size_of::<disp_dsi_cmd_req>()];
const _: [(); 8] = [(); core::mem::align_of::<disp_dsi_cmd_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(disp_dsi_cmd_req, base)];
const _: [(); 8] = [(); core::mem::offset_of!(disp_dsi_cmd_req, tx_state)];
const _: [(); 12] = [(); core::mem::offset_of!(disp_dsi_cmd_req, tx_len)];
const _: [(); 16] = [(); core::mem::offset_of!(disp_dsi_cmd_req, tx_ptr)];
const _: [(); 28] = [(); core::mem::offset_of!(disp_dsi_cmd_req, rx_len)];
const _: [(); 32] = [(); core::mem::offset_of!(disp_dsi_cmd_req, rx_ptr)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct disp_event {
    pub disp_id: i32, // offset=0
    pub r#type: u32, // offset=4
    pub length: u32, // offset=8
}
unsafe impl Sync for disp_event {}
const _: [(); 12] = [(); core::mem::size_of::<disp_event>()];
const _: [(); 4] = [(); core::mem::align_of::<disp_event>()];
const _: [(); 0] = [(); core::mem::offset_of!(disp_event, disp_id)];
const _: [(); 4] = [(); core::mem::offset_of!(disp_event, r#type)];
const _: [(); 8] = [(); core::mem::offset_of!(disp_event, length)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct disp_event_req {
    pub base: disp_base, // offset=0
    pub r#type: u32, // offset=8
}
unsafe impl Sync for disp_event_req {}
const _: [(); 12] = [(); core::mem::size_of::<disp_event_req>()];
const _: [(); 4] = [(); core::mem::align_of::<disp_event_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(disp_event_req, base)];
const _: [(); 8] = [(); core::mem::offset_of!(disp_event_req, r#type)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct disp_event_resp {
    pub base: disp_event, // offset=0
    pub data: [u8; 0], // offset=12
}
unsafe impl Sync for disp_event_resp {}
const _: [(); 12] = [(); core::mem::size_of::<disp_event_resp>()];
const _: [(); 4] = [(); core::mem::align_of::<disp_event_resp>()];
const _: [(); 0] = [(); core::mem::offset_of!(disp_event_resp, base)];
const _: [(); 12] = [(); core::mem::offset_of!(disp_event_resp, data)];

// module-local | clang sizeof=296 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct disp_feature {
    pub version: u32, // offset=0
    pub dev_id: u32, // offset=4
    pub class: *mut class, // offset=8
    pub cdev: *mut cdev, // offset=16
    pub pdev: *mut device, // offset=24
    pub debug: *mut dentry, // offset=32
    pub d_display: [disp_display; 2], // offset=40
    pub thread_priority_work: kthread_work, // offset=232
    pub client_list: list_head, // offset=272
    pub client_spinlock: spinlock, // offset=288
    _pad_0: [u8; 4],
}
unsafe impl Sync for disp_feature {}
const _: [(); 296] = [(); core::mem::size_of::<disp_feature>()];
const _: [(); 8] = [(); core::mem::align_of::<disp_feature>()];
const _: [(); 0] = [(); core::mem::offset_of!(disp_feature, version)];
const _: [(); 4] = [(); core::mem::offset_of!(disp_feature, dev_id)];
const _: [(); 8] = [(); core::mem::offset_of!(disp_feature, class)];
const _: [(); 16] = [(); core::mem::offset_of!(disp_feature, cdev)];
const _: [(); 24] = [(); core::mem::offset_of!(disp_feature, pdev)];
const _: [(); 32] = [(); core::mem::offset_of!(disp_feature, debug)];
const _: [(); 40] = [(); core::mem::offset_of!(disp_feature, d_display)];
const _: [(); 232] = [(); core::mem::offset_of!(disp_feature, thread_priority_work)];
const _: [(); 272] = [(); core::mem::offset_of!(disp_feature, client_list)];
const _: [(); 288] = [(); core::mem::offset_of!(disp_feature, client_spinlock)];

// module-local | clang sizeof=136 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct disp_feature_client {
    pub df: *mut disp_feature, // offset=0
    pub link: list_head, // offset=8
    pub event_wait: wait_queue_head, // offset=24
    pub disp: [disp_display_client; 2], // offset=48
    pub event_list: list_head, // offset=64
    pub event_lock: mutex, // offset=80
    pub client_lock: mutex, // offset=104
    pub event_space: u32, // offset=128
    _pad_0: [u8; 4],
}
unsafe impl Sync for disp_feature_client {}
const _: [(); 136] = [(); core::mem::size_of::<disp_feature_client>()];
const _: [(); 8] = [(); core::mem::align_of::<disp_feature_client>()];
const _: [(); 0] = [(); core::mem::offset_of!(disp_feature_client, df)];
const _: [(); 8] = [(); core::mem::offset_of!(disp_feature_client, link)];
const _: [(); 24] = [(); core::mem::offset_of!(disp_feature_client, event_wait)];
const _: [(); 48] = [(); core::mem::offset_of!(disp_feature_client, disp)];
const _: [(); 64] = [(); core::mem::offset_of!(disp_feature_client, event_list)];
const _: [(); 80] = [(); core::mem::offset_of!(disp_feature_client, event_lock)];
const _: [(); 104] = [(); core::mem::offset_of!(disp_feature_client, client_lock)];
const _: [(); 128] = [(); core::mem::offset_of!(disp_feature_client, event_space)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct disp_feature_ctl {
    pub feature_id: u32, // offset=0
    pub feature_val: i32, // offset=4
    pub tx_len: u32, // offset=8
    _pad_0: [u8; 4],
    pub tx_ptr: *mut u8, // offset=16
    pub rx_len: u32, // offset=24
    _pad_1: [u8; 4],
    pub rx_ptr: *mut u8, // offset=32
}
unsafe impl Sync for disp_feature_ctl {}
const _: [(); 40] = [(); core::mem::size_of::<disp_feature_ctl>()];
const _: [(); 8] = [(); core::mem::align_of::<disp_feature_ctl>()];
const _: [(); 0] = [(); core::mem::offset_of!(disp_feature_ctl, feature_id)];
const _: [(); 4] = [(); core::mem::offset_of!(disp_feature_ctl, feature_val)];
const _: [(); 8] = [(); core::mem::offset_of!(disp_feature_ctl, tx_len)];
const _: [(); 16] = [(); core::mem::offset_of!(disp_feature_ctl, tx_ptr)];
const _: [(); 24] = [(); core::mem::offset_of!(disp_feature_ctl, rx_len)];
const _: [(); 32] = [(); core::mem::offset_of!(disp_feature_ctl, rx_ptr)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct disp_feature_req {
    pub base: disp_base, // offset=0
    pub feature_id: u32, // offset=8
    pub feature_val: i32, // offset=12
    pub tx_len: u32, // offset=16
    _pad_0: [u8; 4],
    pub tx_ptr: u64, // offset=24
    pub rx_len: u32, // offset=32
    _pad_1: [u8; 4],
    pub rx_ptr: u64, // offset=40
}
unsafe impl Sync for disp_feature_req {}
const _: [(); 48] = [(); core::mem::size_of::<disp_feature_req>()];
const _: [(); 8] = [(); core::mem::align_of::<disp_feature_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(disp_feature_req, base)];
const _: [(); 8] = [(); core::mem::offset_of!(disp_feature_req, feature_id)];
const _: [(); 12] = [(); core::mem::offset_of!(disp_feature_req, feature_val)];
const _: [(); 16] = [(); core::mem::offset_of!(disp_feature_req, tx_len)];
const _: [(); 24] = [(); core::mem::offset_of!(disp_feature_req, tx_ptr)];
const _: [(); 32] = [(); core::mem::offset_of!(disp_feature_req, rx_len)];
const _: [(); 40] = [(); core::mem::offset_of!(disp_feature_req, rx_ptr)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct disp_fingerprint_unlock_state {
    pub base: disp_base, // offset=0
    pub fp_unlock_value: u32, // offset=8
}
unsafe impl Sync for disp_fingerprint_unlock_state {}
const _: [(); 12] = [(); core::mem::size_of::<disp_fingerprint_unlock_state>()];
const _: [(); 4] = [(); core::mem::align_of::<disp_fingerprint_unlock_state>()];
const _: [(); 0] = [(); core::mem::offset_of!(disp_fingerprint_unlock_state, base)];
const _: [(); 8] = [(); core::mem::offset_of!(disp_fingerprint_unlock_state, fp_unlock_value)];

// kernel-abi | clang sizeof=28 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct disp_fps_info {
    pub base: disp_base, // offset=0
    pub fps: u32, // offset=8
    pub mode: mi_mode_info, // offset=12
}
unsafe impl Sync for disp_fps_info {}
const _: [(); 28] = [(); core::mem::size_of::<disp_fps_info>()];
const _: [(); 4] = [(); core::mem::align_of::<disp_fps_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(disp_fps_info, base)];
const _: [(); 8] = [(); core::mem::offset_of!(disp_fps_info, fps)];
const _: [(); 12] = [(); core::mem::offset_of!(disp_fps_info, mode)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct disp_ioctl_desc {
    pub cmd: u32, // offset=0
    _pad_0: [u8; 4],
    pub func: Option<unsafe extern "C" fn(*mut disp_feature_client, *mut core::ffi::c_void) -> i32>, // offset=8
    pub name: *const u8, // offset=16
}
unsafe impl Sync for disp_ioctl_desc {}
const _: [(); 24] = [(); core::mem::size_of::<disp_ioctl_desc>()];
const _: [(); 8] = [(); core::mem::align_of::<disp_ioctl_desc>()];
const _: [(); 0] = [(); core::mem::offset_of!(disp_ioctl_desc, cmd)];
const _: [(); 8] = [(); core::mem::offset_of!(disp_ioctl_desc, func)];
const _: [(); 16] = [(); core::mem::offset_of!(disp_ioctl_desc, name)];

// module-local | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct disp_lhbm_fod {
    pub display: *mut dsi_display, // offset=0
    pub fod_thread: *mut task_struct, // offset=8
    pub fod_pending_wq: wait_queue_head, // offset=16
    pub event_list: list_head, // offset=40
    pub spinlock: spinlock, // offset=56
    pub allow_tx_lhbm: atomic_t, // offset=60
    pub target_brightness: atomic_t, // offset=64
    pub disp_off_target_brightness: atomic_t, // offset=68
}
unsafe impl Sync for disp_lhbm_fod {}
const _: [(); 72] = [(); core::mem::size_of::<disp_lhbm_fod>()];
const _: [(); 8] = [(); core::mem::align_of::<disp_lhbm_fod>()];
const _: [(); 0] = [(); core::mem::offset_of!(disp_lhbm_fod, display)];
const _: [(); 8] = [(); core::mem::offset_of!(disp_lhbm_fod, fod_thread)];
const _: [(); 16] = [(); core::mem::offset_of!(disp_lhbm_fod, fod_pending_wq)];
const _: [(); 40] = [(); core::mem::offset_of!(disp_lhbm_fod, event_list)];
const _: [(); 56] = [(); core::mem::offset_of!(disp_lhbm_fod, spinlock)];
const _: [(); 60] = [(); core::mem::offset_of!(disp_lhbm_fod, allow_tx_lhbm)];
const _: [(); 64] = [(); core::mem::offset_of!(disp_lhbm_fod, target_brightness)];
const _: [(); 68] = [(); core::mem::offset_of!(disp_lhbm_fod, disp_off_target_brightness)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct disp_local_hbm_req {
    pub base: disp_base, // offset=0
    pub local_hbm_value: u32, // offset=8
}
unsafe impl Sync for disp_local_hbm_req {}
const _: [(); 12] = [(); core::mem::size_of::<disp_local_hbm_req>()];
const _: [(); 4] = [(); core::mem::align_of::<disp_local_hbm_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(disp_local_hbm_req, base)];
const _: [(); 8] = [(); core::mem::offset_of!(disp_local_hbm_req, local_hbm_value)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct disp_panel_info {
    pub base: disp_base, // offset=0
    pub info_len: u32, // offset=8
    _pad_0: [u8; 4],
    pub info: *mut u8, // offset=16
}
unsafe impl Sync for disp_panel_info {}
const _: [(); 24] = [(); core::mem::size_of::<disp_panel_info>()];
const _: [(); 8] = [(); core::mem::align_of::<disp_panel_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(disp_panel_info, base)];
const _: [(); 8] = [(); core::mem::offset_of!(disp_panel_info, info_len)];
const _: [(); 16] = [(); core::mem::offset_of!(disp_panel_info, info)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct disp_pending_event {
    pub link: list_head, // offset=0
    pub offset: i32, // offset=16
    pub event: disp_event_resp, // offset=20
    pub data: [u8; 0], // offset=32
}
unsafe impl Sync for disp_pending_event {}
const _: [(); 32] = [(); core::mem::size_of::<disp_pending_event>()];
const _: [(); 8] = [(); core::mem::align_of::<disp_pending_event>()];
const _: [(); 0] = [(); core::mem::offset_of!(disp_pending_event, link)];
const _: [(); 16] = [(); core::mem::offset_of!(disp_pending_event, offset)];
const _: [(); 20] = [(); core::mem::offset_of!(disp_pending_event, event)];
const _: [(); 32] = [(); core::mem::offset_of!(disp_pending_event, data)];

// module-local | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct disp_procfs {
    pub mipi_rw_proc: [*mut proc_dir_entry; 2], // offset=0
    pub tx_cmd_set: [*mut proc_dir_entry; 2], // offset=16
    pub dsi_phy_rw_proc: [*mut proc_dir_entry; 2], // offset=32
    pub dsi_porch_rw_proc: [*mut proc_dir_entry; 2], // offset=48
    pub pps_rw_proc: [*mut proc_dir_entry; 2], // offset=64
}
unsafe impl Sync for disp_procfs {}
const _: [(); 80] = [(); core::mem::size_of::<disp_procfs>()];
const _: [(); 8] = [(); core::mem::align_of::<disp_procfs>()];
const _: [(); 0] = [(); core::mem::offset_of!(disp_procfs, mipi_rw_proc)];
const _: [(); 16] = [(); core::mem::offset_of!(disp_procfs, tx_cmd_set)];
const _: [(); 32] = [(); core::mem::offset_of!(disp_procfs, dsi_phy_rw_proc)];
const _: [(); 48] = [(); core::mem::offset_of!(disp_procfs, dsi_porch_rw_proc)];
const _: [(); 64] = [(); core::mem::offset_of!(disp_procfs, pps_rw_proc)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct disp_version {
    _pad_0: [u8; 8],
    pub version: u32, // offset=8
}
unsafe impl Sync for disp_version {}
const _: [(); 12] = [(); core::mem::size_of::<disp_version>()];
const _: [(); 4] = [(); core::mem::align_of::<disp_version>()];
const _: [(); 8] = [(); core::mem::offset_of!(disp_version, version)];

// module-local | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct disp_work {
    pub work: kthread_work, // offset=0
    pub dd_ptr: *mut disp_display, // offset=40
    pub wq: *mut wait_queue_head, // offset=48
    pub data: *mut core::ffi::c_void, // offset=56
}
unsafe impl Sync for disp_work {}
const _: [(); 64] = [(); core::mem::size_of::<disp_work>()];
const _: [(); 8] = [(); core::mem::align_of::<disp_work>()];
const _: [(); 0] = [(); core::mem::offset_of!(disp_work, work)];
const _: [(); 40] = [(); core::mem::offset_of!(disp_work, dd_ptr)];
const _: [(); 48] = [(); core::mem::offset_of!(disp_work, wq)];
const _: [(); 56] = [(); core::mem::offset_of!(disp_work, data)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct disp_wp_info {
    pub base: disp_base, // offset=0
    pub info_len: u32, // offset=8
    _pad_0: [u8; 4],
    pub info: *mut u8, // offset=16
}
unsafe impl Sync for disp_wp_info {}
const _: [(); 24] = [(); core::mem::size_of::<disp_wp_info>()];
const _: [(); 8] = [(); core::mem::align_of::<disp_wp_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(disp_wp_info, base)];
const _: [(); 8] = [(); core::mem::offset_of!(disp_wp_info, info_len)];
const _: [(); 16] = [(); core::mem::offset_of!(disp_wp_info, info)];

// kernel-abi | clang sizeof=232 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dma_buf {
    pub size: u64, // offset=0
    _pad_0: [u8; 24],
    pub ops: *const dma_buf_ops, // offset=32
    _pad_1: [u8; 72],
    pub r#priv: *mut core::ffi::c_void, // offset=112
    pub resv: *mut dma_resv, // offset=120
    _pad_2: [u8; 104],
}
unsafe impl Sync for dma_buf {}
const _: [(); 232] = [(); core::mem::size_of::<dma_buf>()];
const _: [(); 8] = [(); core::mem::align_of::<dma_buf>()];
const _: [(); 0] = [(); core::mem::offset_of!(dma_buf, size)];
const _: [(); 32] = [(); core::mem::offset_of!(dma_buf, ops)];
const _: [(); 112] = [(); core::mem::offset_of!(dma_buf, r#priv)];
const _: [(); 120] = [(); core::mem::offset_of!(dma_buf, resv)];

// kernel-abi | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dma_buf_attachment {
    pub dmabuf: *mut dma_buf, // offset=0
    pub dev: *mut device, // offset=8
    _pad_0: [u8; 48],
    pub dma_map_attrs: u64, // offset=64
}
unsafe impl Sync for dma_buf_attachment {}
const _: [(); 72] = [(); core::mem::size_of::<dma_buf_attachment>()];
const _: [(); 8] = [(); core::mem::align_of::<dma_buf_attachment>()];
const _: [(); 0] = [(); core::mem::offset_of!(dma_buf_attachment, dmabuf)];
const _: [(); 8] = [(); core::mem::offset_of!(dma_buf_attachment, dev)];
const _: [(); 64] = [(); core::mem::offset_of!(dma_buf_attachment, dma_map_attrs)];

// kernel-abi | clang sizeof=120 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dma_buf_ops {
    _pad_0: [u8; 56],
    pub begin_cpu_access: Option<unsafe extern "C" fn(*mut dma_buf, u32) -> i32>, // offset=56
    _pad_1: [u8; 56],
}
unsafe impl Sync for dma_buf_ops {}
const _: [(); 120] = [(); core::mem::size_of::<dma_buf_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<dma_buf_ops>()];
const _: [(); 56] = [(); core::mem::offset_of!(dma_buf_ops, begin_cpu_access)];

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct dma_fence {
    _pad_0: [u8; 64],
}
unsafe impl Sync for dma_fence {}
const _: [(); 64] = [(); core::mem::size_of::<dma_fence>()];
const _: [(); 8] = [(); core::mem::align_of::<dma_fence>()];

// kernel-abi | clang sizeof=120 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dma_fence_chain {
    pub base: dma_fence, // offset=0
    _pad_0: [u8; 56],
}
unsafe impl Sync for dma_fence_chain {}
const _: [(); 120] = [(); core::mem::size_of::<dma_fence_chain>()];
const _: [(); 8] = [(); core::mem::align_of::<dma_fence_chain>()];
const _: [(); 0] = [(); core::mem::offset_of!(dma_fence_chain, base)];

// kernel-abi | clang sizeof=160 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct dma_map_ops {
    _pad_0: [u8; 160],
}
unsafe impl Sync for dma_map_ops {}
const _: [(); 160] = [(); core::mem::size_of::<dma_map_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<dma_map_ops>()];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct dma_resv {
    _pad_0: [u8; 40],
}
unsafe impl Sync for dma_resv {}
const _: [(); 40] = [(); core::mem::size_of::<dma_resv>()];
const _: [(); 8] = [(); core::mem::align_of::<dma_resv>()];

// kernel-abi | clang sizeof=128 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct drm_atomic_commit {
    _pad_0: [u8; 8],
    pub dev: *mut drm_device, // offset=8
    _pad_1: [u8; 16],
    pub planes: *mut __drm_planes_state, // offset=32
    pub crtcs: *mut __drm_crtcs_state, // offset=40
    pub num_connector: i32, // offset=48
    _pad_2: [u8; 4],
    pub connectors: *mut __drm_connnectors_state, // offset=56
    _pad_3: [u8; 16],
    pub acquire_ctx: *mut drm_modeset_acquire_ctx, // offset=80
    _pad_4: [u8; 40],
}
unsafe impl Sync for drm_atomic_commit {}
impl drm_atomic_commit {
    #[inline(always)]
    pub const unsafe fn __bf_get_legacy_cursor_update(this: *const Self) -> bool {
        let __p = (this as *const u8).add(16);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 1) & (((1u128 << 1) - 1))) as u64;
        __v != 0
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_legacy_cursor_update(this: *mut Self, __val: bool) {
        let __p = (this as *mut u8).add(16);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 1;
        __raw = (__raw & !__m) | (((__val as u8 as u128) & (((1u128 << 1) - 1))) << 1);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 128] = [(); core::mem::size_of::<drm_atomic_commit>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_atomic_commit>()];
const _: [(); 8] = [(); core::mem::offset_of!(drm_atomic_commit, dev)];
const _: [(); 32] = [(); core::mem::offset_of!(drm_atomic_commit, planes)];
const _: [(); 40] = [(); core::mem::offset_of!(drm_atomic_commit, crtcs)];
const _: [(); 48] = [(); core::mem::offset_of!(drm_atomic_commit, num_connector)];
const _: [(); 56] = [(); core::mem::offset_of!(drm_atomic_commit, connectors)];
const _: [(); 80] = [(); core::mem::offset_of!(drm_atomic_commit, acquire_ctx)];

// kernel-abi | clang sizeof=376 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct drm_bridge {
    _pad_0: [u8; 96],
    pub encoder: *mut drm_encoder, // offset=96
    _pad_1: [u8; 272],
}
unsafe impl Sync for drm_bridge {}
const _: [(); 376] = [(); core::mem::size_of::<drm_bridge>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_bridge>()];
const _: [(); 96] = [(); core::mem::offset_of!(drm_bridge, encoder)];

// kernel-abi | clang sizeof=384 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct drm_bridge_funcs {
    pub attach: Option<unsafe extern "C" fn(*mut drm_bridge, *mut drm_encoder, u32) -> i32>, // offset=0
    _pad_0: [u8; 24],
    pub mode_fixup: Option<unsafe extern "C" fn(*mut drm_bridge, *const drm_display_mode, *mut drm_display_mode) -> bool>, // offset=32
    pub mode_set: Option<unsafe extern "C" fn(*mut drm_bridge, *const drm_display_mode, *const drm_display_mode)>, // offset=40
    pub atomic_pre_enable: Option<unsafe extern "C" fn(*mut drm_bridge, *mut drm_atomic_commit)>, // offset=48
    pub atomic_enable: Option<unsafe extern "C" fn(*mut drm_bridge, *mut drm_atomic_commit)>, // offset=56
    pub atomic_disable: Option<unsafe extern "C" fn(*mut drm_bridge, *mut drm_atomic_commit)>, // offset=64
    pub atomic_post_disable: Option<unsafe extern "C" fn(*mut drm_bridge, *mut drm_atomic_commit)>, // offset=72
    pub atomic_duplicate_state: Option<unsafe extern "C" fn(*mut drm_bridge) -> *mut drm_bridge_state>, // offset=80
    pub atomic_destroy_state: Option<unsafe extern "C" fn(*mut drm_bridge, *mut drm_bridge_state)>, // offset=88
    _pad_1: [u8; 24],
    pub atomic_create_state: Option<unsafe extern "C" fn(*mut drm_bridge) -> *mut drm_bridge_state>, // offset=120
    _pad_2: [u8; 256],
}
unsafe impl Sync for drm_bridge_funcs {}
const _: [(); 384] = [(); core::mem::size_of::<drm_bridge_funcs>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_bridge_funcs>()];
const _: [(); 0] = [(); core::mem::offset_of!(drm_bridge_funcs, attach)];
const _: [(); 32] = [(); core::mem::offset_of!(drm_bridge_funcs, mode_fixup)];
const _: [(); 40] = [(); core::mem::offset_of!(drm_bridge_funcs, mode_set)];
const _: [(); 48] = [(); core::mem::offset_of!(drm_bridge_funcs, atomic_pre_enable)];
const _: [(); 56] = [(); core::mem::offset_of!(drm_bridge_funcs, atomic_enable)];
const _: [(); 64] = [(); core::mem::offset_of!(drm_bridge_funcs, atomic_disable)];
const _: [(); 72] = [(); core::mem::offset_of!(drm_bridge_funcs, atomic_post_disable)];
const _: [(); 80] = [(); core::mem::offset_of!(drm_bridge_funcs, atomic_duplicate_state)];
const _: [(); 88] = [(); core::mem::offset_of!(drm_bridge_funcs, atomic_destroy_state)];
const _: [(); 120] = [(); core::mem::offset_of!(drm_bridge_funcs, atomic_create_state)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct drm_bridge_state {
    _pad_0: [u8; 40],
}
unsafe impl Sync for drm_bridge_state {}
const _: [(); 40] = [(); core::mem::size_of::<drm_bridge_state>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_bridge_state>()];

// kernel-abi | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct drm_client_dev {
    pub dev: *mut drm_device, // offset=0
    _pad_0: [u8; 80],
}
unsafe impl Sync for drm_client_dev {}
const _: [(); 88] = [(); core::mem::size_of::<drm_client_dev>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_client_dev>()];
const _: [(); 0] = [(); core::mem::offset_of!(drm_client_dev, dev)];

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct drm_client_funcs {
    _pad_0: [u8; 64],
}
unsafe impl Sync for drm_client_funcs {}
const _: [(); 64] = [(); core::mem::size_of::<drm_client_funcs>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_client_funcs>()];

// kernel-abi | clang sizeof=8 align=2 packed=false
#[repr(C, align(2))]
#[derive(Copy, Clone)]
pub struct drm_clip_rect {
    _pad_0: [u8; 8],
}
unsafe impl Sync for drm_clip_rect {}
const _: [(); 8] = [(); core::mem::size_of::<drm_clip_rect>()];
const _: [(); 2] = [(); core::mem::align_of::<drm_clip_rect>()];

// kernel-abi | clang sizeof=2392 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct drm_connector {
    pub dev: *mut drm_device, // offset=0
    _pad_0: [u8; 56],
    pub base: drm_mode_object, // offset=64
    _pad_1: [u8; 36],
    pub connector_type: i32, // offset=132
    _pad_2: [u8; 16],
    pub modes: list_head, // offset=152
    _pad_3: [u8; 24],
    pub display_info: drm_display_info, // offset=192
    _pad_4: [u8; 1064],
    pub colorspace_property: *mut drm_property, // offset=1512
    _pad_5: [u8; 472],
    pub state: *mut drm_connector_state, // offset=1992
    _pad_6: [u8; 392],
}
unsafe impl Sync for drm_connector {}
const _: [(); 2392] = [(); core::mem::size_of::<drm_connector>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_connector>()];
const _: [(); 0] = [(); core::mem::offset_of!(drm_connector, dev)];
const _: [(); 64] = [(); core::mem::offset_of!(drm_connector, base)];
const _: [(); 132] = [(); core::mem::offset_of!(drm_connector, connector_type)];
const _: [(); 152] = [(); core::mem::offset_of!(drm_connector, modes)];
const _: [(); 192] = [(); core::mem::offset_of!(drm_connector, display_info)];
const _: [(); 1512] = [(); core::mem::offset_of!(drm_connector, colorspace_property)];
const _: [(); 1992] = [(); core::mem::offset_of!(drm_connector, state)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct drm_connector_list_iter {
    _pad_0: [u8; 16],
}
unsafe impl Sync for drm_connector_list_iter {}
const _: [(); 16] = [(); core::mem::size_of::<drm_connector_list_iter>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_connector_list_iter>()];

// kernel-abi | clang sizeof=448 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct drm_connector_state {
    pub connector: *mut drm_connector, // offset=0
    pub crtc: *mut drm_crtc, // offset=8
    pub best_encoder: *mut drm_encoder, // offset=16
    _pad_0: [u8; 24],
    pub tv: drm_tv_connector_state, // offset=48
    _pad_1: [u8; 24],
    pub colorspace: u32, // offset=128
    _pad_2: [u8; 316],
}
unsafe impl Sync for drm_connector_state {}
const _: [(); 448] = [(); core::mem::size_of::<drm_connector_state>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_connector_state>()];
const _: [(); 0] = [(); core::mem::offset_of!(drm_connector_state, connector)];
const _: [(); 8] = [(); core::mem::offset_of!(drm_connector_state, crtc)];
const _: [(); 16] = [(); core::mem::offset_of!(drm_connector_state, best_encoder)];
const _: [(); 48] = [(); core::mem::offset_of!(drm_connector_state, tv)];
const _: [(); 128] = [(); core::mem::offset_of!(drm_connector_state, colorspace)];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct drm_connector_tv_margins {
    pub bottom: u32, // offset=0
    pub left: u32, // offset=4
    pub right: u32, // offset=8
    pub top: u32, // offset=12
}
unsafe impl Sync for drm_connector_tv_margins {}
const _: [(); 16] = [(); core::mem::size_of::<drm_connector_tv_margins>()];
const _: [(); 4] = [(); core::mem::align_of::<drm_connector_tv_margins>()];
const _: [(); 0] = [(); core::mem::offset_of!(drm_connector_tv_margins, bottom)];
const _: [(); 4] = [(); core::mem::offset_of!(drm_connector_tv_margins, left)];
const _: [(); 8] = [(); core::mem::offset_of!(drm_connector_tv_margins, right)];
const _: [(); 12] = [(); core::mem::offset_of!(drm_connector_tv_margins, top)];

// kernel-abi | clang sizeof=1648 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct drm_crtc {
    pub dev: *mut drm_device, // offset=0
    _pad_0: [u8; 8],
    pub head: list_head, // offset=16
    _pad_1: [u8; 56],
    pub base: drm_mode_object, // offset=88
    _pad_2: [u8; 304],
    pub helper_private: *const drm_crtc_helper_funcs, // offset=424
    _pad_3: [u8; 1048],
    pub state: *mut drm_crtc_state, // offset=1480
    _pad_4: [u8; 160],
}
unsafe impl Sync for drm_crtc {}
const _: [(); 1648] = [(); core::mem::size_of::<drm_crtc>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_crtc>()];
const _: [(); 0] = [(); core::mem::offset_of!(drm_crtc, dev)];
const _: [(); 16] = [(); core::mem::offset_of!(drm_crtc, head)];
const _: [(); 88] = [(); core::mem::offset_of!(drm_crtc, base)];
const _: [(); 424] = [(); core::mem::offset_of!(drm_crtc, helper_private)];
const _: [(); 1480] = [(); core::mem::offset_of!(drm_crtc, state)];

// kernel-abi | clang sizeof=136 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct drm_crtc_helper_funcs {
    pub dpms: Option<unsafe extern "C" fn(*mut drm_crtc, i32)>, // offset=0
    pub prepare: Option<unsafe extern "C" fn(*mut drm_crtc)>, // offset=8
    pub commit: Option<unsafe extern "C" fn(*mut drm_crtc)>, // offset=16
    _pad_0: [u8; 24],
    pub mode_set_nofb: Option<unsafe extern "C" fn(*mut drm_crtc)>, // offset=48
    _pad_1: [u8; 8],
    pub disable: Option<unsafe extern "C" fn(*mut drm_crtc)>, // offset=64
    _pad_2: [u8; 32],
    pub atomic_enable: Option<unsafe extern "C" fn(*mut drm_crtc, *mut drm_atomic_commit)>, // offset=104
    _pad_3: [u8; 24],
}
unsafe impl Sync for drm_crtc_helper_funcs {}
const _: [(); 136] = [(); core::mem::size_of::<drm_crtc_helper_funcs>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_crtc_helper_funcs>()];
const _: [(); 0] = [(); core::mem::offset_of!(drm_crtc_helper_funcs, dpms)];
const _: [(); 8] = [(); core::mem::offset_of!(drm_crtc_helper_funcs, prepare)];
const _: [(); 16] = [(); core::mem::offset_of!(drm_crtc_helper_funcs, commit)];
const _: [(); 48] = [(); core::mem::offset_of!(drm_crtc_helper_funcs, mode_set_nofb)];
const _: [(); 64] = [(); core::mem::offset_of!(drm_crtc_helper_funcs, disable)];
const _: [(); 104] = [(); core::mem::offset_of!(drm_crtc_helper_funcs, atomic_enable)];

// kernel-abi | clang sizeof=344 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct drm_crtc_state {
    pub crtc: *mut drm_crtc, // offset=0
    pub enable: bool, // offset=8
    pub active: bool, // offset=9
    _pad_0: [u8; 6],
    pub connector_mask: u32, // offset=16
    _pad_1: [u8; 4],
    pub adjusted_mode: drm_display_mode, // offset=24
    pub mode: drm_display_mode, // offset=144
    _pad_2: [u8; 80],
}
unsafe impl Sync for drm_crtc_state {}
impl drm_crtc_state {
    #[inline(always)]
    pub const unsafe fn __bf_get_active_changed(this: *const Self) -> bool {
        let __p = (this as *const u8).add(10);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 2) & (((1u128 << 1) - 1))) as u64;
        __v != 0
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_active_changed(this: *mut Self, __val: bool) {
        let __p = (this as *mut u8).add(10);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 2;
        __raw = (__raw & !__m) | (((__val as u8 as u128) & (((1u128 << 1) - 1))) << 2);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_connectors_changed(this: *const Self) -> bool {
        let __p = (this as *const u8).add(10);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 3) & (((1u128 << 1) - 1))) as u64;
        __v != 0
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_connectors_changed(this: *mut Self, __val: bool) {
        let __p = (this as *mut u8).add(10);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 3;
        __raw = (__raw & !__m) | (((__val as u8 as u128) & (((1u128 << 1) - 1))) << 3);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_mode_changed(this: *const Self) -> bool {
        let __p = (this as *const u8).add(10);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 1) & (((1u128 << 1) - 1))) as u64;
        __v != 0
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_mode_changed(this: *mut Self, __val: bool) {
        let __p = (this as *mut u8).add(10);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 1;
        __raw = (__raw & !__m) | (((__val as u8 as u128) & (((1u128 << 1) - 1))) << 1);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 344] = [(); core::mem::size_of::<drm_crtc_state>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_crtc_state>()];
const _: [(); 0] = [(); core::mem::offset_of!(drm_crtc_state, crtc)];
const _: [(); 8] = [(); core::mem::offset_of!(drm_crtc_state, enable)];
const _: [(); 9] = [(); core::mem::offset_of!(drm_crtc_state, active)];
const _: [(); 16] = [(); core::mem::offset_of!(drm_crtc_state, connector_mask)];
const _: [(); 24] = [(); core::mem::offset_of!(drm_crtc_state, adjusted_mode)];
const _: [(); 144] = [(); core::mem::offset_of!(drm_crtc_state, mode)];

// kernel-abi | clang sizeof=1560 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct drm_device {
    _pad_0: [u8; 8],
    pub dev: *mut device, // offset=8
    _pad_1: [u8; 40],
    pub driver: *const drm_driver, // offset=56
    pub dev_private: *mut core::ffi::c_void, // offset=64
    pub primary: *mut drm_minor, // offset=72
    _pad_2: [u8; 216],
    pub vblank: *mut drm_vblank_crtc, // offset=296
    _pad_3: [u8; 32],
    pub event_lock: spinlock, // offset=336
    pub num_crtcs: u32, // offset=340
    pub mode_config: drm_mode_config, // offset=344
    _pad_4: [u8; 112],
}
unsafe impl Sync for drm_device {}
const _: [(); 1560] = [(); core::mem::size_of::<drm_device>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_device>()];
const _: [(); 8] = [(); core::mem::offset_of!(drm_device, dev)];
const _: [(); 56] = [(); core::mem::offset_of!(drm_device, driver)];
const _: [(); 64] = [(); core::mem::offset_of!(drm_device, dev_private)];
const _: [(); 72] = [(); core::mem::offset_of!(drm_device, primary)];
const _: [(); 296] = [(); core::mem::offset_of!(drm_device, vblank)];
const _: [(); 336] = [(); core::mem::offset_of!(drm_device, event_lock)];
const _: [(); 340] = [(); core::mem::offset_of!(drm_device, num_crtcs)];
const _: [(); 344] = [(); core::mem::offset_of!(drm_device, mode_config)];

// kernel-abi | clang sizeof=256 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct drm_display_info {
    pub width_mm: u32, // offset=0
    pub height_mm: u32, // offset=4
    pub bpc: u32, // offset=8
    _pad_0: [u8; 28],
    pub max_tmds_clock: i32, // offset=40
    _pad_1: [u8; 212],
}
unsafe impl Sync for drm_display_info {}
const _: [(); 256] = [(); core::mem::size_of::<drm_display_info>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_display_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(drm_display_info, width_mm)];
const _: [(); 4] = [(); core::mem::offset_of!(drm_display_info, height_mm)];
const _: [(); 8] = [(); core::mem::offset_of!(drm_display_info, bpc)];
const _: [(); 40] = [(); core::mem::offset_of!(drm_display_info, max_tmds_clock)];

// kernel-abi | clang sizeof=120 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct drm_display_mode {
    pub clock: i32, // offset=0
    pub hdisplay: u16, // offset=4
    pub hsync_start: u16, // offset=6
    pub hsync_end: u16, // offset=8
    pub htotal: u16, // offset=10
    pub hskew: u16, // offset=12
    pub vdisplay: u16, // offset=14
    pub vsync_start: u16, // offset=16
    pub vsync_end: u16, // offset=18
    pub vtotal: u16, // offset=20
    _pad_0: [u8; 2],
    pub flags: u32, // offset=24
    _pad_1: [u8; 34],
    pub r#type: u8, // offset=62
    _pad_2: [u8; 1],
    pub head: list_head, // offset=64
    pub name: [u8; 32], // offset=80
    _pad_3: [u8; 4],
    pub picture_aspect_ratio: u32, // offset=116
}
unsafe impl Sync for drm_display_mode {}
const _: [(); 120] = [(); core::mem::size_of::<drm_display_mode>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_display_mode>()];
const _: [(); 0] = [(); core::mem::offset_of!(drm_display_mode, clock)];
const _: [(); 4] = [(); core::mem::offset_of!(drm_display_mode, hdisplay)];
const _: [(); 6] = [(); core::mem::offset_of!(drm_display_mode, hsync_start)];
const _: [(); 8] = [(); core::mem::offset_of!(drm_display_mode, hsync_end)];
const _: [(); 10] = [(); core::mem::offset_of!(drm_display_mode, htotal)];
const _: [(); 12] = [(); core::mem::offset_of!(drm_display_mode, hskew)];
const _: [(); 14] = [(); core::mem::offset_of!(drm_display_mode, vdisplay)];
const _: [(); 16] = [(); core::mem::offset_of!(drm_display_mode, vsync_start)];
const _: [(); 18] = [(); core::mem::offset_of!(drm_display_mode, vsync_end)];
const _: [(); 20] = [(); core::mem::offset_of!(drm_display_mode, vtotal)];
const _: [(); 24] = [(); core::mem::offset_of!(drm_display_mode, flags)];
const _: [(); 62] = [(); core::mem::offset_of!(drm_display_mode, r#type)];
const _: [(); 64] = [(); core::mem::offset_of!(drm_display_mode, head)];
const _: [(); 80] = [(); core::mem::offset_of!(drm_display_mode, name)];
const _: [(); 116] = [(); core::mem::offset_of!(drm_display_mode, picture_aspect_ratio)];

// kernel-abi | clang sizeof=200 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct drm_driver {
    _pad_0: [u8; 8],
    pub open: Option<unsafe extern "C" fn(*mut drm_device, *mut drm_file) -> i32>, // offset=8
    pub postclose: Option<unsafe extern "C" fn(*mut drm_device, *mut drm_file)>, // offset=16
    _pad_1: [u8; 8],
    pub release: Option<unsafe extern "C" fn(*mut drm_device)>, // offset=32
    _pad_2: [u8; 48],
    pub gem_prime_import: Option<unsafe extern "C" fn(*mut drm_device, *mut dma_buf) -> *mut drm_gem_object>, // offset=88
    pub gem_prime_import_sg_table: Option<unsafe extern "C" fn(*mut drm_device, *mut dma_buf_attachment, *mut sg_table) -> *mut drm_gem_object>, // offset=96
    pub dumb_create: Option<unsafe extern "C" fn(*mut drm_file, *mut drm_device, *mut drm_mode_create_dumb) -> i32>, // offset=104
    pub dumb_map_offset: Option<unsafe extern "C" fn(*mut drm_file, *mut drm_device, u32, *mut u64) -> i32>, // offset=112
    _pad_3: [u8; 16],
    pub major: i32, // offset=136
    pub minor: i32, // offset=140
    pub patchlevel: i32, // offset=144
    _pad_4: [u8; 4],
    pub name: *mut u8, // offset=152
    pub desc: *mut u8, // offset=160
    pub driver_features: u32, // offset=168
    _pad_5: [u8; 4],
    pub ioctls: *const drm_ioctl_desc, // offset=176
    pub num_ioctls: i32, // offset=184
    _pad_6: [u8; 4],
    pub fops: *const file_operations, // offset=192
}
unsafe impl Sync for drm_driver {}
const _: [(); 200] = [(); core::mem::size_of::<drm_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_driver>()];
const _: [(); 8] = [(); core::mem::offset_of!(drm_driver, open)];
const _: [(); 16] = [(); core::mem::offset_of!(drm_driver, postclose)];
const _: [(); 32] = [(); core::mem::offset_of!(drm_driver, release)];
const _: [(); 88] = [(); core::mem::offset_of!(drm_driver, gem_prime_import)];
const _: [(); 96] = [(); core::mem::offset_of!(drm_driver, gem_prime_import_sg_table)];
const _: [(); 104] = [(); core::mem::offset_of!(drm_driver, dumb_create)];
const _: [(); 112] = [(); core::mem::offset_of!(drm_driver, dumb_map_offset)];
const _: [(); 136] = [(); core::mem::offset_of!(drm_driver, major)];
const _: [(); 140] = [(); core::mem::offset_of!(drm_driver, minor)];
const _: [(); 144] = [(); core::mem::offset_of!(drm_driver, patchlevel)];
const _: [(); 152] = [(); core::mem::offset_of!(drm_driver, name)];
const _: [(); 160] = [(); core::mem::offset_of!(drm_driver, desc)];
const _: [(); 168] = [(); core::mem::offset_of!(drm_driver, driver_features)];
const _: [(); 176] = [(); core::mem::offset_of!(drm_driver, ioctls)];
const _: [(); 184] = [(); core::mem::offset_of!(drm_driver, num_ioctls)];
const _: [(); 192] = [(); core::mem::offset_of!(drm_driver, fops)];

// kernel-abi | clang sizeof=152 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct drm_encoder {
    _pad_0: [u8; 24],
    pub base: drm_mode_object, // offset=24
    pub name: *mut u8, // offset=56
    _pad_1: [u8; 72],
    pub helper_private: *const drm_encoder_helper_funcs, // offset=136
    _pad_2: [u8; 8],
}
unsafe impl Sync for drm_encoder {}
const _: [(); 152] = [(); core::mem::size_of::<drm_encoder>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_encoder>()];
const _: [(); 24] = [(); core::mem::offset_of!(drm_encoder, base)];
const _: [(); 56] = [(); core::mem::offset_of!(drm_encoder, name)];
const _: [(); 136] = [(); core::mem::offset_of!(drm_encoder, helper_private)];

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct drm_encoder_helper_funcs {
    pub dpms: Option<unsafe extern "C" fn(*mut drm_encoder, i32)>, // offset=0
    _pad_0: [u8; 16],
    pub prepare: Option<unsafe extern "C" fn(*mut drm_encoder)>, // offset=24
    pub commit: Option<unsafe extern "C" fn(*mut drm_encoder)>, // offset=32
    pub mode_set: Option<unsafe extern "C" fn(*mut drm_encoder, *mut drm_display_mode, *mut drm_display_mode)>, // offset=40
    _pad_1: [u8; 32],
    pub disable: Option<unsafe extern "C" fn(*mut drm_encoder)>, // offset=80
    pub enable: Option<unsafe extern "C" fn(*mut drm_encoder)>, // offset=88
    _pad_2: [u8; 8],
}
unsafe impl Sync for drm_encoder_helper_funcs {}
const _: [(); 104] = [(); core::mem::size_of::<drm_encoder_helper_funcs>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_encoder_helper_funcs>()];
const _: [(); 0] = [(); core::mem::offset_of!(drm_encoder_helper_funcs, dpms)];
const _: [(); 24] = [(); core::mem::offset_of!(drm_encoder_helper_funcs, prepare)];
const _: [(); 32] = [(); core::mem::offset_of!(drm_encoder_helper_funcs, commit)];
const _: [(); 40] = [(); core::mem::offset_of!(drm_encoder_helper_funcs, mode_set)];
const _: [(); 80] = [(); core::mem::offset_of!(drm_encoder_helper_funcs, disable)];
const _: [(); 88] = [(); core::mem::offset_of!(drm_encoder_helper_funcs, enable)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct drm_event {
    pub r#type: u32, // offset=0
    pub length: u32, // offset=4
}
unsafe impl Sync for drm_event {}
const _: [(); 8] = [(); core::mem::size_of::<drm_event>()];
const _: [(); 4] = [(); core::mem::align_of::<drm_event>()];
const _: [(); 0] = [(); core::mem::offset_of!(drm_event, r#type)];
const _: [(); 4] = [(); core::mem::offset_of!(drm_event, length)];

// kernel-abi | clang sizeof=304 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct drm_fb_helper {
    _pad_0: [u8; 304],
}
unsafe impl Sync for drm_fb_helper {}
const _: [(); 304] = [(); core::mem::size_of::<drm_fb_helper>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_fb_helper>()];

// kernel-abi | clang sizeof=368 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct drm_file {
    _pad_0: [u8; 72],
    pub minor: *mut drm_minor, // offset=72
    _pad_1: [u8; 56],
    pub driver_priv: *mut core::ffi::c_void, // offset=136
    pub fbs: list_head, // offset=144
    pub fbs_lock: mutex, // offset=160
    _pad_2: [u8; 72],
    pub event_space: i32, // offset=256
    _pad_3: [u8; 108],
}
unsafe impl Sync for drm_file {}
const _: [(); 368] = [(); core::mem::size_of::<drm_file>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_file>()];
const _: [(); 72] = [(); core::mem::offset_of!(drm_file, minor)];
const _: [(); 136] = [(); core::mem::offset_of!(drm_file, driver_priv)];
const _: [(); 144] = [(); core::mem::offset_of!(drm_file, fbs)];
const _: [(); 160] = [(); core::mem::offset_of!(drm_file, fbs_lock)];
const _: [(); 256] = [(); core::mem::offset_of!(drm_file, event_space)];

// kernel-abi | clang sizeof=24 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct drm_format_info {
    _pad_0: [u8; 5],
    pub num_planes: u8, // offset=5
    pub cpp: [u8; 4], // offset=6
    _pad_1: [u8; 8],
    pub hsub: u8, // offset=18
    pub vsub: u8, // offset=19
    _pad_2: [u8; 4],
}
unsafe impl Sync for drm_format_info {}
const _: [(); 24] = [(); core::mem::size_of::<drm_format_info>()];
const _: [(); 4] = [(); core::mem::align_of::<drm_format_info>()];
const _: [(); 5] = [(); core::mem::offset_of!(drm_format_info, num_planes)];
const _: [(); 6] = [(); core::mem::offset_of!(drm_format_info, cpp)];
const _: [(); 18] = [(); core::mem::offset_of!(drm_format_info, hsub)];
const _: [(); 19] = [(); core::mem::offset_of!(drm_format_info, vsub)];

// kernel-abi | clang sizeof=192 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct drm_framebuffer {
    _pad_0: [u8; 24],
    pub base: drm_mode_object, // offset=24
    _pad_1: [u8; 16],
    pub format: *const drm_format_info, // offset=72
    _pad_2: [u8; 24],
    pub offsets: [u32; 4], // offset=104
    _pad_3: [u8; 24],
    pub filp_head: list_head, // offset=144
    pub obj: [*mut drm_gem_object; 4], // offset=160
}
unsafe impl Sync for drm_framebuffer {}
const _: [(); 192] = [(); core::mem::size_of::<drm_framebuffer>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_framebuffer>()];
const _: [(); 24] = [(); core::mem::offset_of!(drm_framebuffer, base)];
const _: [(); 72] = [(); core::mem::offset_of!(drm_framebuffer, format)];
const _: [(); 104] = [(); core::mem::offset_of!(drm_framebuffer, offsets)];
const _: [(); 144] = [(); core::mem::offset_of!(drm_framebuffer, filp_head)];
const _: [(); 160] = [(); core::mem::offset_of!(drm_framebuffer, obj)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct drm_framebuffer_funcs {
    pub destroy: Option<unsafe extern "C" fn(*mut drm_framebuffer)>, // offset=0
    pub create_handle: Option<unsafe extern "C" fn(*mut drm_framebuffer, *mut drm_file, *mut u32) -> i32>, // offset=8
    pub dirty: Option<unsafe extern "C" fn(*mut drm_framebuffer, *mut drm_file, u32, u32, *mut drm_clip_rect, u32) -> i32>, // offset=16
}
unsafe impl Sync for drm_framebuffer_funcs {}
const _: [(); 24] = [(); core::mem::size_of::<drm_framebuffer_funcs>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_framebuffer_funcs>()];
const _: [(); 0] = [(); core::mem::offset_of!(drm_framebuffer_funcs, destroy)];
const _: [(); 8] = [(); core::mem::offset_of!(drm_framebuffer_funcs, create_handle)];
const _: [(); 16] = [(); core::mem::offset_of!(drm_framebuffer_funcs, dirty)];

// kernel-abi | clang sizeof=368 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct drm_gem_object {
    _pad_0: [u8; 8],
    pub dev: *mut drm_device, // offset=8
    pub filp: *mut file, // offset=16
    pub vma_node: drm_vma_offset_node, // offset=24
    pub size: u64, // offset=216
    _pad_1: [u8; 16],
    pub import_attach: *mut dma_buf_attachment, // offset=240
    _pad_2: [u8; 88],
    pub funcs: *const drm_gem_object_funcs, // offset=336
    _pad_3: [u8; 24],
}
unsafe impl Sync for drm_gem_object {}
const _: [(); 368] = [(); core::mem::size_of::<drm_gem_object>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_gem_object>()];
const _: [(); 8] = [(); core::mem::offset_of!(drm_gem_object, dev)];
const _: [(); 16] = [(); core::mem::offset_of!(drm_gem_object, filp)];
const _: [(); 24] = [(); core::mem::offset_of!(drm_gem_object, vma_node)];
const _: [(); 216] = [(); core::mem::offset_of!(drm_gem_object, size)];
const _: [(); 240] = [(); core::mem::offset_of!(drm_gem_object, import_attach)];
const _: [(); 336] = [(); core::mem::offset_of!(drm_gem_object, funcs)];

// kernel-abi | clang sizeof=128 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct drm_gem_object_funcs {
    pub free: Option<unsafe extern "C" fn(*mut drm_gem_object)>, // offset=0
    _pad_0: [u8; 32],
    pub pin: Option<unsafe extern "C" fn(*mut drm_gem_object) -> i32>, // offset=40
    pub unpin: Option<unsafe extern "C" fn(*mut drm_gem_object)>, // offset=48
    pub get_sg_table: Option<unsafe extern "C" fn(*mut drm_gem_object) -> *mut sg_table>, // offset=56
    pub vmap: Option<unsafe extern "C" fn(*mut drm_gem_object, *mut iosys_map) -> i32>, // offset=64
    pub vunmap: Option<unsafe extern "C" fn(*mut drm_gem_object, *mut iosys_map)>, // offset=72
    _pad_1: [u8; 40],
    pub vm_ops: *const vm_operations_struct, // offset=120
}
unsafe impl Sync for drm_gem_object_funcs {}
const _: [(); 128] = [(); core::mem::size_of::<drm_gem_object_funcs>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_gem_object_funcs>()];
const _: [(); 0] = [(); core::mem::offset_of!(drm_gem_object_funcs, free)];
const _: [(); 40] = [(); core::mem::offset_of!(drm_gem_object_funcs, pin)];
const _: [(); 48] = [(); core::mem::offset_of!(drm_gem_object_funcs, unpin)];
const _: [(); 56] = [(); core::mem::offset_of!(drm_gem_object_funcs, get_sg_table)];
const _: [(); 64] = [(); core::mem::offset_of!(drm_gem_object_funcs, vmap)];
const _: [(); 72] = [(); core::mem::offset_of!(drm_gem_object_funcs, vunmap)];
const _: [(); 120] = [(); core::mem::offset_of!(drm_gem_object_funcs, vm_ops)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct drm_ioctl_desc {
    pub cmd: u32, // offset=0
    pub flags: u32, // offset=4
    pub func: Option<unsafe extern "C" fn(*mut drm_device, *mut core::ffi::c_void, *mut drm_file) -> i32>, // offset=8
    pub name: *const u8, // offset=16
}
unsafe impl Sync for drm_ioctl_desc {}
const _: [(); 24] = [(); core::mem::size_of::<drm_ioctl_desc>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_ioctl_desc>()];
const _: [(); 0] = [(); core::mem::offset_of!(drm_ioctl_desc, cmd)];
const _: [(); 4] = [(); core::mem::offset_of!(drm_ioctl_desc, flags)];
const _: [(); 8] = [(); core::mem::offset_of!(drm_ioctl_desc, func)];
const _: [(); 16] = [(); core::mem::offset_of!(drm_ioctl_desc, name)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct drm_minor {
    pub index: i32, // offset=0
    _pad_0: [u8; 12],
    pub dev: *mut drm_device, // offset=16
    _pad_1: [u8; 16],
}
unsafe impl Sync for drm_minor {}
const _: [(); 40] = [(); core::mem::size_of::<drm_minor>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_minor>()];
const _: [(); 0] = [(); core::mem::offset_of!(drm_minor, index)];
const _: [(); 16] = [(); core::mem::offset_of!(drm_minor, dev)];

// kernel-abi | clang sizeof=240 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct drm_mm {
    _pad_0: [u8; 240],
}
unsafe impl Sync for drm_mm {}
const _: [(); 240] = [(); core::mem::size_of::<drm_mm>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_mm>()];

// kernel-abi | clang sizeof=168 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct drm_mm_node {
    _pad_0: [u8; 8],
    pub start: u64, // offset=8
    pub size: u64, // offset=16
    _pad_1: [u8; 144],
}
unsafe impl Sync for drm_mm_node {}
const _: [(); 168] = [(); core::mem::size_of::<drm_mm_node>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_mm_node>()];
const _: [(); 8] = [(); core::mem::offset_of!(drm_mm_node, start)];
const _: [(); 16] = [(); core::mem::offset_of!(drm_mm_node, size)];

// kernel-abi | clang sizeof=1104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct drm_mode_config {
    pub mutex: mutex, // offset=0
    pub connection_mutex: drm_modeset_lock, // offset=24
    _pad_0: [u8; 232],
    pub num_total_plane: i32, // offset=304
    _pad_1: [u8; 44],
    pub num_crtc: i32, // offset=352
    _pad_2: [u8; 4],
    pub crtc_list: list_head, // offset=360
    _pad_3: [u8; 48],
    pub funcs: *const drm_mode_config_funcs, // offset=424
    _pad_4: [u8; 664],
    pub helper_private: *const drm_mode_config_helper_funcs, // offset=1096
}
unsafe impl Sync for drm_mode_config {}
const _: [(); 1104] = [(); core::mem::size_of::<drm_mode_config>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_mode_config>()];
const _: [(); 0] = [(); core::mem::offset_of!(drm_mode_config, mutex)];
const _: [(); 24] = [(); core::mem::offset_of!(drm_mode_config, connection_mutex)];
const _: [(); 304] = [(); core::mem::offset_of!(drm_mode_config, num_total_plane)];
const _: [(); 352] = [(); core::mem::offset_of!(drm_mode_config, num_crtc)];
const _: [(); 360] = [(); core::mem::offset_of!(drm_mode_config, crtc_list)];
const _: [(); 424] = [(); core::mem::offset_of!(drm_mode_config, funcs)];
const _: [(); 1096] = [(); core::mem::offset_of!(drm_mode_config, helper_private)];

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct drm_mode_config_funcs {
    pub fb_create: Option<unsafe extern "C" fn(*mut drm_device, *mut drm_file, *const drm_format_info, *const drm_mode_fb_cmd2) -> *mut drm_framebuffer>, // offset=0
    _pad_0: [u8; 16],
    pub atomic_check: Option<unsafe extern "C" fn(*mut drm_device, *mut drm_atomic_commit) -> i32>, // offset=24
    pub atomic_commit: Option<unsafe extern "C" fn(*mut drm_device, *mut drm_atomic_commit, bool) -> i32>, // offset=32
    pub atomic_state_alloc: Option<unsafe extern "C" fn(*mut drm_device) -> *mut drm_atomic_commit>, // offset=40
    pub atomic_state_clear: Option<unsafe extern "C" fn(*mut drm_atomic_commit)>, // offset=48
    pub atomic_state_free: Option<unsafe extern "C" fn(*mut drm_atomic_commit)>, // offset=56
}
unsafe impl Sync for drm_mode_config_funcs {}
const _: [(); 64] = [(); core::mem::size_of::<drm_mode_config_funcs>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_mode_config_funcs>()];
const _: [(); 0] = [(); core::mem::offset_of!(drm_mode_config_funcs, fb_create)];
const _: [(); 24] = [(); core::mem::offset_of!(drm_mode_config_funcs, atomic_check)];
const _: [(); 32] = [(); core::mem::offset_of!(drm_mode_config_funcs, atomic_commit)];
const _: [(); 40] = [(); core::mem::offset_of!(drm_mode_config_funcs, atomic_state_alloc)];
const _: [(); 48] = [(); core::mem::offset_of!(drm_mode_config_funcs, atomic_state_clear)];
const _: [(); 56] = [(); core::mem::offset_of!(drm_mode_config_funcs, atomic_state_free)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct drm_mode_config_helper_funcs {
    pub atomic_commit_tail: Option<unsafe extern "C" fn(*mut drm_atomic_commit)>, // offset=0
    _pad_0: [u8; 8],
}
unsafe impl Sync for drm_mode_config_helper_funcs {}
const _: [(); 16] = [(); core::mem::size_of::<drm_mode_config_helper_funcs>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_mode_config_helper_funcs>()];
const _: [(); 0] = [(); core::mem::offset_of!(drm_mode_config_helper_funcs, atomic_commit_tail)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct drm_mode_create_dumb {
    pub height: u32, // offset=0
    pub width: u32, // offset=4
    pub bpp: u32, // offset=8
    _pad_0: [u8; 4],
    pub handle: u32, // offset=16
    pub pitch: u32, // offset=20
    pub size: u64, // offset=24
}
unsafe impl Sync for drm_mode_create_dumb {}
const _: [(); 32] = [(); core::mem::size_of::<drm_mode_create_dumb>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_mode_create_dumb>()];
const _: [(); 0] = [(); core::mem::offset_of!(drm_mode_create_dumb, height)];
const _: [(); 4] = [(); core::mem::offset_of!(drm_mode_create_dumb, width)];
const _: [(); 8] = [(); core::mem::offset_of!(drm_mode_create_dumb, bpp)];
const _: [(); 16] = [(); core::mem::offset_of!(drm_mode_create_dumb, handle)];
const _: [(); 20] = [(); core::mem::offset_of!(drm_mode_create_dumb, pitch)];
const _: [(); 24] = [(); core::mem::offset_of!(drm_mode_create_dumb, size)];

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct drm_mode_fb_cmd2 {
    _pad_0: [u8; 4],
    pub width: u32, // offset=4
    pub height: u32, // offset=8
    pub pixel_format: u32, // offset=12
    pub flags: u32, // offset=16
    pub handles: [u32; 4], // offset=20
    pub pitches: [u32; 4], // offset=36
    pub offsets: [u32; 4], // offset=52
    _pad_1: [u8; 4],
    pub modifier: [u64; 4], // offset=72
}
unsafe impl Sync for drm_mode_fb_cmd2 {}
const _: [(); 104] = [(); core::mem::size_of::<drm_mode_fb_cmd2>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_mode_fb_cmd2>()];
const _: [(); 4] = [(); core::mem::offset_of!(drm_mode_fb_cmd2, width)];
const _: [(); 8] = [(); core::mem::offset_of!(drm_mode_fb_cmd2, height)];
const _: [(); 12] = [(); core::mem::offset_of!(drm_mode_fb_cmd2, pixel_format)];
const _: [(); 16] = [(); core::mem::offset_of!(drm_mode_fb_cmd2, flags)];
const _: [(); 20] = [(); core::mem::offset_of!(drm_mode_fb_cmd2, handles)];
const _: [(); 36] = [(); core::mem::offset_of!(drm_mode_fb_cmd2, pitches)];
const _: [(); 52] = [(); core::mem::offset_of!(drm_mode_fb_cmd2, offsets)];
const _: [(); 72] = [(); core::mem::offset_of!(drm_mode_fb_cmd2, modifier)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct drm_mode_object {
    pub id: u32, // offset=0
    pub r#type: u32, // offset=4
    _pad_0: [u8; 24],
}
unsafe impl Sync for drm_mode_object {}
const _: [(); 32] = [(); core::mem::size_of::<drm_mode_object>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_mode_object>()];
const _: [(); 0] = [(); core::mem::offset_of!(drm_mode_object, id)];
const _: [(); 4] = [(); core::mem::offset_of!(drm_mode_object, r#type)];

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct drm_modeset_acquire_ctx {
    _pad_0: [u8; 64],
}
unsafe impl Sync for drm_modeset_acquire_ctx {}
const _: [(); 64] = [(); core::mem::size_of::<drm_modeset_acquire_ctx>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_modeset_acquire_ctx>()];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct drm_modeset_lock {
    _pad_0: [u8; 48],
}
unsafe impl Sync for drm_modeset_lock {}
const _: [(); 48] = [(); core::mem::size_of::<drm_modeset_lock>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_modeset_lock>()];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct drm_msm_display_early_ept {
    pub ept_ns: u64, // offset=0
    pub frame_interval: u64, // offset=8
    pub connector_id: u32, // offset=16
    _pad_0: [u8; 4],
}
unsafe impl Sync for drm_msm_display_early_ept {}
const _: [(); 24] = [(); core::mem::size_of::<drm_msm_display_early_ept>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_msm_display_early_ept>()];
const _: [(); 0] = [(); core::mem::offset_of!(drm_msm_display_early_ept, ept_ns)];
const _: [(); 8] = [(); core::mem::offset_of!(drm_msm_display_early_ept, frame_interval)];
const _: [(); 16] = [(); core::mem::offset_of!(drm_msm_display_early_ept, connector_id)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct drm_msm_display_hint {
    pub data: u64, // offset=0
    pub hint_flags: u32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for drm_msm_display_hint {}
const _: [(); 16] = [(); core::mem::size_of::<drm_msm_display_hint>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_msm_display_hint>()];
const _: [(); 0] = [(); core::mem::offset_of!(drm_msm_display_hint, data)];
const _: [(); 8] = [(); core::mem::offset_of!(drm_msm_display_hint, hint_flags)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct drm_msm_early_wakeup {
    pub wakeup_hint: u32, // offset=0
    pub connector_id: u32, // offset=4
}
unsafe impl Sync for drm_msm_early_wakeup {}
const _: [(); 8] = [(); core::mem::size_of::<drm_msm_early_wakeup>()];
const _: [(); 4] = [(); core::mem::align_of::<drm_msm_early_wakeup>()];
const _: [(); 0] = [(); core::mem::offset_of!(drm_msm_early_wakeup, wakeup_hint)];
const _: [(); 4] = [(); core::mem::offset_of!(drm_msm_early_wakeup, connector_id)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct drm_msm_event_req {
    pub object_id: u32, // offset=0
    pub object_type: u32, // offset=4
    pub event: u32, // offset=8
    _pad_0: [u8; 20],
}
unsafe impl Sync for drm_msm_event_req {}
const _: [(); 32] = [(); core::mem::size_of::<drm_msm_event_req>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_msm_event_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(drm_msm_event_req, object_id)];
const _: [(); 4] = [(); core::mem::offset_of!(drm_msm_event_req, object_type)];
const _: [(); 8] = [(); core::mem::offset_of!(drm_msm_event_req, event)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct drm_msm_event_resp {
    pub base: drm_event, // offset=0
    pub info: drm_msm_event_req, // offset=8
    pub data: [u8; 0], // offset=40
}
unsafe impl Sync for drm_msm_event_resp {}
const _: [(); 40] = [(); core::mem::size_of::<drm_msm_event_resp>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_msm_event_resp>()];
const _: [(); 0] = [(); core::mem::offset_of!(drm_msm_event_resp, base)];
const _: [(); 8] = [(); core::mem::offset_of!(drm_msm_event_resp, info)];
const _: [(); 40] = [(); core::mem::offset_of!(drm_msm_event_resp, data)];

// kernel-abi | clang sizeof=80 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct drm_msm_ext_hdr_metadata {
    pub hdr_state: u32, // offset=0
    pub eotf: u32, // offset=4
    _pad_0: [u8; 4],
    pub display_primaries_x: [u32; 3], // offset=12
    pub display_primaries_y: [u32; 3], // offset=24
    pub white_point_x: u32, // offset=36
    pub white_point_y: u32, // offset=40
    pub max_luminance: u32, // offset=44
    pub min_luminance: u32, // offset=48
    pub max_content_light_level: u32, // offset=52
    pub max_average_light_level: u32, // offset=56
    _pad_1: [u8; 20],
}
unsafe impl Sync for drm_msm_ext_hdr_metadata {}
const _: [(); 80] = [(); core::mem::size_of::<drm_msm_ext_hdr_metadata>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_msm_ext_hdr_metadata>()];
const _: [(); 0] = [(); core::mem::offset_of!(drm_msm_ext_hdr_metadata, hdr_state)];
const _: [(); 4] = [(); core::mem::offset_of!(drm_msm_ext_hdr_metadata, eotf)];
const _: [(); 12] = [(); core::mem::offset_of!(drm_msm_ext_hdr_metadata, display_primaries_x)];
const _: [(); 24] = [(); core::mem::offset_of!(drm_msm_ext_hdr_metadata, display_primaries_y)];
const _: [(); 36] = [(); core::mem::offset_of!(drm_msm_ext_hdr_metadata, white_point_x)];
const _: [(); 40] = [(); core::mem::offset_of!(drm_msm_ext_hdr_metadata, white_point_y)];
const _: [(); 44] = [(); core::mem::offset_of!(drm_msm_ext_hdr_metadata, max_luminance)];
const _: [(); 48] = [(); core::mem::offset_of!(drm_msm_ext_hdr_metadata, min_luminance)];
const _: [(); 52] = [(); core::mem::offset_of!(drm_msm_ext_hdr_metadata, max_content_light_level)];
const _: [(); 56] = [(); core::mem::offset_of!(drm_msm_ext_hdr_metadata, max_average_light_level)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct drm_msm_gem_cpu_fini {
    pub handle: u32, // offset=0
}
unsafe impl Sync for drm_msm_gem_cpu_fini {}
const _: [(); 4] = [(); core::mem::size_of::<drm_msm_gem_cpu_fini>()];
const _: [(); 4] = [(); core::mem::align_of::<drm_msm_gem_cpu_fini>()];
const _: [(); 0] = [(); core::mem::offset_of!(drm_msm_gem_cpu_fini, handle)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct drm_msm_gem_cpu_prep {
    pub handle: u32, // offset=0
    pub op: u32, // offset=4
    pub timeout: drm_msm_timespec, // offset=8
}
unsafe impl Sync for drm_msm_gem_cpu_prep {}
const _: [(); 24] = [(); core::mem::size_of::<drm_msm_gem_cpu_prep>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_msm_gem_cpu_prep>()];
const _: [(); 0] = [(); core::mem::offset_of!(drm_msm_gem_cpu_prep, handle)];
const _: [(); 4] = [(); core::mem::offset_of!(drm_msm_gem_cpu_prep, op)];
const _: [(); 8] = [(); core::mem::offset_of!(drm_msm_gem_cpu_prep, timeout)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct drm_msm_gem_madvise {
    pub handle: u32, // offset=0
    pub madv: u32, // offset=4
    pub retained: u32, // offset=8
}
unsafe impl Sync for drm_msm_gem_madvise {}
const _: [(); 12] = [(); core::mem::size_of::<drm_msm_gem_madvise>()];
const _: [(); 4] = [(); core::mem::align_of::<drm_msm_gem_madvise>()];
const _: [(); 0] = [(); core::mem::offset_of!(drm_msm_gem_madvise, handle)];
const _: [(); 4] = [(); core::mem::offset_of!(drm_msm_gem_madvise, madv)];
const _: [(); 8] = [(); core::mem::offset_of!(drm_msm_gem_madvise, retained)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct drm_msm_gem_new {
    pub size: u64, // offset=0
    pub flags: u32, // offset=8
    pub handle: u32, // offset=12
}
unsafe impl Sync for drm_msm_gem_new {}
const _: [(); 16] = [(); core::mem::size_of::<drm_msm_gem_new>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_msm_gem_new>()];
const _: [(); 0] = [(); core::mem::offset_of!(drm_msm_gem_new, size)];
const _: [(); 8] = [(); core::mem::offset_of!(drm_msm_gem_new, flags)];
const _: [(); 12] = [(); core::mem::offset_of!(drm_msm_gem_new, handle)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct drm_msm_power_ctrl {
    pub enable: u32, // offset=0
    _pad_0: [u8; 4],
}
unsafe impl Sync for drm_msm_power_ctrl {}
const _: [(); 8] = [(); core::mem::size_of::<drm_msm_power_ctrl>()];
const _: [(); 4] = [(); core::mem::align_of::<drm_msm_power_ctrl>()];
const _: [(); 0] = [(); core::mem::offset_of!(drm_msm_power_ctrl, enable)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct drm_msm_timespec {
    pub tv_sec: i64, // offset=0
    pub tv_nsec: i64, // offset=8
}
unsafe impl Sync for drm_msm_timespec {}
const _: [(); 16] = [(); core::mem::size_of::<drm_msm_timespec>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_msm_timespec>()];
const _: [(); 0] = [(); core::mem::offset_of!(drm_msm_timespec, tv_sec)];
const _: [(); 8] = [(); core::mem::offset_of!(drm_msm_timespec, tv_nsec)];

// kernel-abi | clang sizeof=2864 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct drm_panel {
    _pad_0: [u8; 2864],
}
unsafe impl Sync for drm_panel {}
const _: [(); 2864] = [(); core::mem::size_of::<drm_panel>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_panel>()];

// module-local | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct drm_panel_build_id_config {
    pub id_cmd: dsi_panel_cmd_set, // offset=0
    pub sub_id_cmd: dsi_panel_cmd_set, // offset=24
    pub id_cmds_rlen: u32, // offset=48
    pub build_id: u8, // offset=52
    _pad_0: [u8; 3],
}
unsafe impl Sync for drm_panel_build_id_config {}
const _: [(); 56] = [(); core::mem::size_of::<drm_panel_build_id_config>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_panel_build_id_config>()];
const _: [(); 0] = [(); core::mem::offset_of!(drm_panel_build_id_config, id_cmd)];
const _: [(); 24] = [(); core::mem::offset_of!(drm_panel_build_id_config, sub_id_cmd)];
const _: [(); 48] = [(); core::mem::offset_of!(drm_panel_build_id_config, id_cmds_rlen)];
const _: [(); 52] = [(); core::mem::offset_of!(drm_panel_build_id_config, build_id)];

// module-local | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct drm_panel_cell_id_config {
    pub pre_tx_cmd: dsi_panel_cmd_set, // offset=0
    pub cell_id_cmd: dsi_panel_cmd_set, // offset=24
    pub after_tx_cmd: dsi_panel_cmd_set, // offset=48
    pub cell_id_read_info_index: u32, // offset=72
    pub cell_id_cmds_rlen: u32, // offset=76
    pub return_buf: *mut u8, // offset=80
}
unsafe impl Sync for drm_panel_cell_id_config {}
const _: [(); 88] = [(); core::mem::size_of::<drm_panel_cell_id_config>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_panel_cell_id_config>()];
const _: [(); 0] = [(); core::mem::offset_of!(drm_panel_cell_id_config, pre_tx_cmd)];
const _: [(); 24] = [(); core::mem::offset_of!(drm_panel_cell_id_config, cell_id_cmd)];
const _: [(); 48] = [(); core::mem::offset_of!(drm_panel_cell_id_config, after_tx_cmd)];
const _: [(); 72] = [(); core::mem::offset_of!(drm_panel_cell_id_config, cell_id_read_info_index)];
const _: [(); 76] = [(); core::mem::offset_of!(drm_panel_cell_id_config, cell_id_cmds_rlen)];
const _: [(); 80] = [(); core::mem::offset_of!(drm_panel_cell_id_config, return_buf)];

// module-local | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct drm_panel_wp_config {
    pub pre_tx_cmd: dsi_panel_cmd_set, // offset=0
    pub wp_cmd: dsi_panel_cmd_set, // offset=24
    pub wp_read_info_index: u32, // offset=48
    pub wp_cmds_rlen: u32, // offset=52
    pub return_buf: *mut u8, // offset=56
}
unsafe impl Sync for drm_panel_wp_config {}
const _: [(); 64] = [(); core::mem::size_of::<drm_panel_wp_config>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_panel_wp_config>()];
const _: [(); 0] = [(); core::mem::offset_of!(drm_panel_wp_config, pre_tx_cmd)];
const _: [(); 24] = [(); core::mem::offset_of!(drm_panel_wp_config, wp_cmd)];
const _: [(); 48] = [(); core::mem::offset_of!(drm_panel_wp_config, wp_read_info_index)];
const _: [(); 52] = [(); core::mem::offset_of!(drm_panel_wp_config, wp_cmds_rlen)];
const _: [(); 56] = [(); core::mem::offset_of!(drm_panel_wp_config, return_buf)];

// kernel-abi | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct drm_pending_event {
    _pad_0: [u8; 16],
    pub event: *mut drm_event, // offset=16
    _pad_1: [u8; 8],
    pub file_priv: *mut drm_file, // offset=32
    pub link: list_head, // offset=40
    _pad_2: [u8; 16],
}
unsafe impl Sync for drm_pending_event {}
const _: [(); 72] = [(); core::mem::size_of::<drm_pending_event>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_pending_event>()];
const _: [(); 16] = [(); core::mem::offset_of!(drm_pending_event, event)];
const _: [(); 32] = [(); core::mem::offset_of!(drm_pending_event, file_priv)];
const _: [(); 40] = [(); core::mem::offset_of!(drm_pending_event, link)];

// kernel-abi | clang sizeof=1352 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct drm_plane {
    pub dev: *mut drm_device, // offset=0
    _pad_0: [u8; 1344],
}
unsafe impl Sync for drm_plane {}
const _: [(); 1352] = [(); core::mem::size_of::<drm_plane>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_plane>()];
const _: [(); 0] = [(); core::mem::offset_of!(drm_plane, dev)];

// kernel-abi | clang sizeof=184 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct drm_plane_state {
    _pad_0: [u8; 16],
    pub fb: *mut drm_framebuffer, // offset=16
    pub fence: *mut dma_fence, // offset=24
    _pad_1: [u8; 152],
}
unsafe impl Sync for drm_plane_state {}
const _: [(); 184] = [(); core::mem::size_of::<drm_plane_state>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_plane_state>()];
const _: [(); 16] = [(); core::mem::offset_of!(drm_plane_state, fb)];
const _: [(); 24] = [(); core::mem::offset_of!(drm_plane_state, fence)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct drm_prop_enum_list {
    pub r#type: i32, // offset=0
    _pad_0: [u8; 12],
}
unsafe impl Sync for drm_prop_enum_list {}
const _: [(); 16] = [(); core::mem::size_of::<drm_prop_enum_list>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_prop_enum_list>()];
const _: [(); 0] = [(); core::mem::offset_of!(drm_prop_enum_list, r#type)];

// kernel-abi | clang sizeof=120 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct drm_property {
    _pad_0: [u8; 48],
    pub flags: u32, // offset=48
    pub name: [u8; 32], // offset=52
    _pad_1: [u8; 36],
}
unsafe impl Sync for drm_property {}
const _: [(); 120] = [(); core::mem::size_of::<drm_property>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_property>()];
const _: [(); 48] = [(); core::mem::offset_of!(drm_property, flags)];
const _: [(); 52] = [(); core::mem::offset_of!(drm_property, name)];

// kernel-abi | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct drm_property_blob {
    pub base: drm_mode_object, // offset=0
    _pad_0: [u8; 40],
    pub length: u64, // offset=72
    pub data: *mut core::ffi::c_void, // offset=80
}
unsafe impl Sync for drm_property_blob {}
const _: [(); 88] = [(); core::mem::size_of::<drm_property_blob>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_property_blob>()];
const _: [(); 0] = [(); core::mem::offset_of!(drm_property_blob, base)];
const _: [(); 72] = [(); core::mem::offset_of!(drm_property_blob, length)];
const _: [(); 80] = [(); core::mem::offset_of!(drm_property_blob, data)];

// kernel-abi | clang sizeof=56 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct drm_tv_connector_state {
    _pad_0: [u8; 8],
    pub margins: drm_connector_tv_margins, // offset=8
    _pad_1: [u8; 32],
}
unsafe impl Sync for drm_tv_connector_state {}
const _: [(); 56] = [(); core::mem::size_of::<drm_tv_connector_state>()];
const _: [(); 4] = [(); core::mem::align_of::<drm_tv_connector_state>()];
const _: [(); 8] = [(); core::mem::offset_of!(drm_tv_connector_state, margins)];

// kernel-abi | clang sizeof=416 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct drm_vblank_crtc {
    _pad_0: [u8; 32],
    pub disable_timer: timer_list, // offset=32
    _pad_1: [u8; 344],
}
unsafe impl Sync for drm_vblank_crtc {}
const _: [(); 416] = [(); core::mem::size_of::<drm_vblank_crtc>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_vblank_crtc>()];
const _: [(); 32] = [(); core::mem::offset_of!(drm_vblank_crtc, disable_timer)];

// kernel-abi | clang sizeof=192 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct drm_vma_offset_node {
    _pad_0: [u8; 192],
}
unsafe impl Sync for drm_vma_offset_node {}
const _: [(); 192] = [(); core::mem::size_of::<drm_vma_offset_node>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_vma_offset_node>()];

// kernel-abi | clang sizeof=120 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct dsi_backlight_config {
    _pad_0: [u8; 12],
    pub bl_max_level: u32, // offset=12
    _pad_1: [u8; 4],
    pub bl_normal_max: u32, // offset=20
    _pad_2: [u8; 24],
    pub bl_inverted_dbv: bool, // offset=48
    _pad_3: [u8; 71],
}
unsafe impl Sync for dsi_backlight_config {}
const _: [(); 120] = [(); core::mem::size_of::<dsi_backlight_config>()];
const _: [(); 8] = [(); core::mem::align_of::<dsi_backlight_config>()];
const _: [(); 12] = [(); core::mem::offset_of!(dsi_backlight_config, bl_max_level)];
const _: [(); 20] = [(); core::mem::offset_of!(dsi_backlight_config, bl_normal_max)];
const _: [(); 48] = [(); core::mem::offset_of!(dsi_backlight_config, bl_inverted_dbv)];

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dsi_cmd_desc {
    pub msg: mipi_dsi_msg, // offset=0
    _pad_0: [u8; 4],
    pub post_wait_ms: u32, // offset=44
    _pad_1: [u8; 4],
    pub ctrl_flags: u32, // offset=52
    _pad_2: [u8; 8],
}
unsafe impl Sync for dsi_cmd_desc {}
const _: [(); 64] = [(); core::mem::size_of::<dsi_cmd_desc>()];
const _: [(); 8] = [(); core::mem::align_of::<dsi_cmd_desc>()];
const _: [(); 0] = [(); core::mem::offset_of!(dsi_cmd_desc, msg)];
const _: [(); 44] = [(); core::mem::offset_of!(dsi_cmd_desc, post_wait_ms)];
const _: [(); 52] = [(); core::mem::offset_of!(dsi_cmd_desc, ctrl_flags)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dsi_cmd_rw_ctl {
    pub tx_state: u8, // offset=0
    _pad_0: [u8; 3],
    pub tx_len: u32, // offset=4
    pub tx_ptr: *mut u8, // offset=8
    pub rx_state: u8, // offset=16
    _pad_1: [u8; 3],
    pub rx_len: u32, // offset=20
    pub rx_ptr: *mut u8, // offset=24
}
unsafe impl Sync for dsi_cmd_rw_ctl {}
const _: [(); 32] = [(); core::mem::size_of::<dsi_cmd_rw_ctl>()];
const _: [(); 8] = [(); core::mem::align_of::<dsi_cmd_rw_ctl>()];
const _: [(); 0] = [(); core::mem::offset_of!(dsi_cmd_rw_ctl, tx_state)];
const _: [(); 4] = [(); core::mem::offset_of!(dsi_cmd_rw_ctl, tx_len)];
const _: [(); 8] = [(); core::mem::offset_of!(dsi_cmd_rw_ctl, tx_ptr)];
const _: [(); 16] = [(); core::mem::offset_of!(dsi_cmd_rw_ctl, rx_state)];
const _: [(); 20] = [(); core::mem::offset_of!(dsi_cmd_rw_ctl, rx_len)];
const _: [(); 24] = [(); core::mem::offset_of!(dsi_cmd_rw_ctl, rx_ptr)];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dsi_cmd_update_info {
    pub r#type: u32, // offset=0
    pub mipi_address: u32, // offset=4
    pub index: u32, // offset=8
    pub length: u32, // offset=12
}
unsafe impl Sync for dsi_cmd_update_info {}
const _: [(); 16] = [(); core::mem::size_of::<dsi_cmd_update_info>()];
const _: [(); 4] = [(); core::mem::align_of::<dsi_cmd_update_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(dsi_cmd_update_info, r#type)];
const _: [(); 4] = [(); core::mem::offset_of!(dsi_cmd_update_info, mipi_address)];
const _: [(); 8] = [(); core::mem::offset_of!(dsi_cmd_update_info, index)];
const _: [(); 12] = [(); core::mem::offset_of!(dsi_cmd_update_info, length)];

// kernel-abi | clang sizeof=1976 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dsi_ctrl {
    _pad_0: [u8; 32],
    pub ctrl_lock: mutex, // offset=32
    _pad_1: [u8; 16],
    pub hw: dsi_ctrl_hw, // offset=72
    _pad_2: [u8; 824],
    pub host_config: dsi_host_config, // offset=1472
    _pad_3: [u8; 8],
    pub roi: dsi_rect, // offset=1800
    _pad_4: [u8; 168],
}
unsafe impl Sync for dsi_ctrl {}
const _: [(); 1976] = [(); core::mem::size_of::<dsi_ctrl>()];
const _: [(); 8] = [(); core::mem::align_of::<dsi_ctrl>()];
const _: [(); 32] = [(); core::mem::offset_of!(dsi_ctrl, ctrl_lock)];
const _: [(); 72] = [(); core::mem::offset_of!(dsi_ctrl, hw)];
const _: [(); 1472] = [(); core::mem::offset_of!(dsi_ctrl, host_config)];
const _: [(); 1800] = [(); core::mem::offset_of!(dsi_ctrl, roi)];

// kernel-abi | clang sizeof=576 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dsi_ctrl_hw {
    _pad_0: [u8; 72],
    pub ops: dsi_ctrl_hw_ops, // offset=72
    _pad_1: [u8; 24],
}
unsafe impl Sync for dsi_ctrl_hw {}
const _: [(); 576] = [(); core::mem::size_of::<dsi_ctrl_hw>()];
const _: [(); 8] = [(); core::mem::align_of::<dsi_ctrl_hw>()];
const _: [(); 72] = [(); core::mem::offset_of!(dsi_ctrl_hw, ops)];

// kernel-abi | clang sizeof=480 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dsi_ctrl_hw_ops {
    _pad_0: [u8; 32],
    pub set_video_timing: Option<unsafe extern "C" fn(*mut dsi_ctrl_hw, *mut dsi_host_config)>, // offset=32
    pub get_video_timing: Option<unsafe extern "C" fn(*mut dsi_ctrl_hw, *const u8) -> u32>, // offset=40
    _pad_1: [u8; 8],
    pub setup_cmd_stream: Option<unsafe extern "C" fn(*mut dsi_ctrl_hw, *mut dsi_mode_info, *mut dsi_host_common_cfg, u32, *mut dsi_rect)>, // offset=56
    _pad_2: [u8; 416],
}
unsafe impl Sync for dsi_ctrl_hw_ops {}
const _: [(); 480] = [(); core::mem::size_of::<dsi_ctrl_hw_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<dsi_ctrl_hw_ops>()];
const _: [(); 32] = [(); core::mem::offset_of!(dsi_ctrl_hw_ops, set_video_timing)];
const _: [(); 40] = [(); core::mem::offset_of!(dsi_ctrl_hw_ops, get_video_timing)];
const _: [(); 56] = [(); core::mem::offset_of!(dsi_ctrl_hw_ops, setup_cmd_stream)];

// kernel-abi | clang sizeof=1936 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dsi_display {
    _pad_0: [u8; 8],
    pub drm_dev: *mut drm_device, // offset=8
    _pad_1: [u8; 16],
    pub name: *const u8, // offset=32
    pub display_type: *const u8, // offset=40
    _pad_2: [u8; 24],
    pub display_lock: mutex, // offset=72
    _pad_3: [u8; 40],
    pub ctrl_count: u32, // offset=136
    _pad_4: [u8; 4],
    pub ctrl: [dsi_display_ctrl; 2], // offset=144
    pub panel: *mut dsi_panel, // offset=240
    _pad_5: [u8; 1688],
}
unsafe impl Sync for dsi_display {}
const _: [(); 1936] = [(); core::mem::size_of::<dsi_display>()];
const _: [(); 8] = [(); core::mem::align_of::<dsi_display>()];
const _: [(); 8] = [(); core::mem::offset_of!(dsi_display, drm_dev)];
const _: [(); 32] = [(); core::mem::offset_of!(dsi_display, name)];
const _: [(); 40] = [(); core::mem::offset_of!(dsi_display, display_type)];
const _: [(); 72] = [(); core::mem::offset_of!(dsi_display, display_lock)];
const _: [(); 136] = [(); core::mem::offset_of!(dsi_display, ctrl_count)];
const _: [(); 144] = [(); core::mem::offset_of!(dsi_display, ctrl)];
const _: [(); 240] = [(); core::mem::offset_of!(dsi_display, panel)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dsi_display_ctrl {
    pub ctrl: *mut dsi_ctrl, // offset=0
    _pad_0: [u8; 16],
    pub phy: *mut msm_dsi_phy, // offset=24
    _pad_1: [u8; 16],
}
unsafe impl Sync for dsi_display_ctrl {}
const _: [(); 48] = [(); core::mem::size_of::<dsi_display_ctrl>()];
const _: [(); 8] = [(); core::mem::align_of::<dsi_display_ctrl>()];
const _: [(); 0] = [(); core::mem::offset_of!(dsi_display_ctrl, ctrl)];
const _: [(); 24] = [(); core::mem::offset_of!(dsi_display_ctrl, phy)];

// kernel-abi | clang sizeof=208 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dsi_display_mode {
    pub timing: dsi_mode_info, // offset=0
    pub mi_timing: mi_mode_info, // offset=152
    _pad_0: [u8; 32],
    pub priv_info: *mut dsi_display_mode_priv_info, // offset=200
}
unsafe impl Sync for dsi_display_mode {}
const _: [(); 208] = [(); core::mem::size_of::<dsi_display_mode>()];
const _: [(); 8] = [(); core::mem::align_of::<dsi_display_mode>()];
const _: [(); 0] = [(); core::mem::offset_of!(dsi_display_mode, timing)];
const _: [(); 152] = [(); core::mem::offset_of!(dsi_display_mode, mi_timing)];
const _: [(); 200] = [(); core::mem::offset_of!(dsi_display_mode, priv_info)];

// kernel-abi | clang sizeof=5016 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dsi_display_mode_priv_info {
    pub cmd_sets: [dsi_panel_cmd_set; 151], // offset=0
    pub phy_timing_val: *mut u32, // offset=3624
    pub phy_timing_len: u32, // offset=3632
    _pad_0: [u8; 1084],
    pub cmd_update: [*mut dsi_cmd_update_info; 24], // offset=4720
    pub cmd_update_count: [u32; 24], // offset=4912
    pub dc_on_6Creg: u32, // offset=5008
    pub dc_off_6Creg: u32, // offset=5012
}
unsafe impl Sync for dsi_display_mode_priv_info {}
const _: [(); 5016] = [(); core::mem::size_of::<dsi_display_mode_priv_info>()];
const _: [(); 8] = [(); core::mem::align_of::<dsi_display_mode_priv_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(dsi_display_mode_priv_info, cmd_sets)];
const _: [(); 3624] = [(); core::mem::offset_of!(dsi_display_mode_priv_info, phy_timing_val)];
const _: [(); 3632] = [(); core::mem::offset_of!(dsi_display_mode_priv_info, phy_timing_len)];
const _: [(); 4720] = [(); core::mem::offset_of!(dsi_display_mode_priv_info, cmd_update)];
const _: [(); 4912] = [(); core::mem::offset_of!(dsi_display_mode_priv_info, cmd_update_count)];
const _: [(); 5008] = [(); core::mem::offset_of!(dsi_display_mode_priv_info, dc_on_6Creg)];
const _: [(); 5012] = [(); core::mem::offset_of!(dsi_display_mode_priv_info, dc_off_6Creg)];

// kernel-abi | clang sizeof=100 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct dsi_host_common_cfg {
    _pad_0: [u8; 100],
}
unsafe impl Sync for dsi_host_common_cfg {}
const _: [(); 100] = [(); core::mem::size_of::<dsi_host_common_cfg>()];
const _: [(); 4] = [(); core::mem::align_of::<dsi_host_common_cfg>()];

// kernel-abi | clang sizeof=320 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dsi_host_config {
    pub panel_mode: u32, // offset=0
    pub common_config: dsi_host_common_cfg, // offset=4
    _pad_0: [u8; 56],
    pub video_timing: dsi_mode_info, // offset=160
    _pad_1: [u8; 8],
}
unsafe impl Sync for dsi_host_config {}
const _: [(); 320] = [(); core::mem::size_of::<dsi_host_config>()];
const _: [(); 8] = [(); core::mem::align_of::<dsi_host_config>()];
const _: [(); 0] = [(); core::mem::offset_of!(dsi_host_config, panel_mode)];
const _: [(); 4] = [(); core::mem::offset_of!(dsi_host_config, common_config)];
const _: [(); 160] = [(); core::mem::offset_of!(dsi_host_config, video_timing)];

// kernel-abi | clang sizeof=152 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct dsi_mode_info {
    pub h_active: u32, // offset=0
    pub h_back_porch: u32, // offset=4
    pub h_sync_width: u32, // offset=8
    pub h_front_porch: u32, // offset=12
    _pad_0: [u8; 8],
    pub v_active: u32, // offset=24
    pub v_back_porch: u32, // offset=28
    pub v_sync_width: u32, // offset=32
    pub v_front_porch: u32, // offset=36
    _pad_1: [u8; 4],
    pub refresh_rate: u32, // offset=44
    _pad_2: [u8; 104],
}
unsafe impl Sync for dsi_mode_info {}
const _: [(); 152] = [(); core::mem::size_of::<dsi_mode_info>()];
const _: [(); 8] = [(); core::mem::align_of::<dsi_mode_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(dsi_mode_info, h_active)];
const _: [(); 4] = [(); core::mem::offset_of!(dsi_mode_info, h_back_porch)];
const _: [(); 8] = [(); core::mem::offset_of!(dsi_mode_info, h_sync_width)];
const _: [(); 12] = [(); core::mem::offset_of!(dsi_mode_info, h_front_porch)];
const _: [(); 24] = [(); core::mem::offset_of!(dsi_mode_info, v_active)];
const _: [(); 28] = [(); core::mem::offset_of!(dsi_mode_info, v_back_porch)];
const _: [(); 32] = [(); core::mem::offset_of!(dsi_mode_info, v_sync_width)];
const _: [(); 36] = [(); core::mem::offset_of!(dsi_mode_info, v_front_porch)];
const _: [(); 44] = [(); core::mem::offset_of!(dsi_mode_info, refresh_rate)];

// kernel-abi | clang sizeof=5936 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dsi_panel {
    pub name: *const u8, // offset=0
    pub r#type: *const u8, // offset=8
    _pad_0: [u8; 8],
    pub mipi_device: mipi_dsi_device, // offset=24
    _pad_1: [u8; 8],
    pub panel_lock: mutex, // offset=936
    pub drm_panel: drm_panel, // offset=960
    pub host: *mut mipi_dsi_host, // offset=3824
    _pad_2: [u8; 144],
    pub panel_mode: u32, // offset=3976
    _pad_3: [u8; 68],
    pub cur_mode: *mut dsi_display_mode, // offset=4048
    _pad_4: [u8; 24],
    pub bl_config: dsi_backlight_config, // offset=4080
    _pad_5: [u8; 256],
    pub id_config: drm_panel_build_id_config, // offset=4456
    pub wp_config: drm_panel_wp_config, // offset=4512
    pub cell_id_config: drm_panel_cell_id_config, // offset=4576
    pub utils: dsi_parser_utils, // offset=4664
    _pad_6: [u8; 8],
    pub esd_recovery_pending: atomic_t, // offset=4816
    _pad_7: [u8; 1],
    pub panel_initialized: bool, // offset=4821
    _pad_8: [u8; 75],
    pub dce_pps_cmd: [u8; 135], // offset=4897
    _pad_9: [u8; 36],
    pub power_mode: i32, // offset=5068
    _pad_10: [u8; 88],
    pub mi_cfg: mi_dsi_panel_cfg, // offset=5160
    _pad_11: [u8; 8],
}
unsafe impl Sync for dsi_panel {}
const _: [(); 5936] = [(); core::mem::size_of::<dsi_panel>()];
const _: [(); 8] = [(); core::mem::align_of::<dsi_panel>()];
const _: [(); 0] = [(); core::mem::offset_of!(dsi_panel, name)];
const _: [(); 8] = [(); core::mem::offset_of!(dsi_panel, r#type)];
const _: [(); 24] = [(); core::mem::offset_of!(dsi_panel, mipi_device)];
const _: [(); 936] = [(); core::mem::offset_of!(dsi_panel, panel_lock)];
const _: [(); 960] = [(); core::mem::offset_of!(dsi_panel, drm_panel)];
const _: [(); 3824] = [(); core::mem::offset_of!(dsi_panel, host)];
const _: [(); 3976] = [(); core::mem::offset_of!(dsi_panel, panel_mode)];
const _: [(); 4048] = [(); core::mem::offset_of!(dsi_panel, cur_mode)];
const _: [(); 4080] = [(); core::mem::offset_of!(dsi_panel, bl_config)];
const _: [(); 4456] = [(); core::mem::offset_of!(dsi_panel, id_config)];
const _: [(); 4512] = [(); core::mem::offset_of!(dsi_panel, wp_config)];
const _: [(); 4576] = [(); core::mem::offset_of!(dsi_panel, cell_id_config)];
const _: [(); 4664] = [(); core::mem::offset_of!(dsi_panel, utils)];
const _: [(); 4816] = [(); core::mem::offset_of!(dsi_panel, esd_recovery_pending)];
const _: [(); 4821] = [(); core::mem::offset_of!(dsi_panel, panel_initialized)];
const _: [(); 4897] = [(); core::mem::offset_of!(dsi_panel, dce_pps_cmd)];
const _: [(); 5068] = [(); core::mem::offset_of!(dsi_panel, power_mode)];
const _: [(); 5160] = [(); core::mem::offset_of!(dsi_panel, mi_cfg)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dsi_panel_cmd_set {
    pub r#type: u32, // offset=0
    pub state: u32, // offset=4
    pub count: u32, // offset=8
    _pad_0: [u8; 4],
    pub cmds: *mut dsi_cmd_desc, // offset=16
}
unsafe impl Sync for dsi_panel_cmd_set {}
const _: [(); 24] = [(); core::mem::size_of::<dsi_panel_cmd_set>()];
const _: [(); 8] = [(); core::mem::align_of::<dsi_panel_cmd_set>()];
const _: [(); 0] = [(); core::mem::offset_of!(dsi_panel_cmd_set, r#type)];
const _: [(); 4] = [(); core::mem::offset_of!(dsi_panel_cmd_set, state)];
const _: [(); 8] = [(); core::mem::offset_of!(dsi_panel_cmd_set, count)];
const _: [(); 16] = [(); core::mem::offset_of!(dsi_panel_cmd_set, cmds)];

// module-local | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dsi_parser {
    pub fw: *const firmware, // offset=0
    pub head_node: *mut dsi_parser_node, // offset=8
    pub current_node: *mut dsi_parser_node, // offset=16
    pub dev: *mut device, // offset=24
    pub buf: *mut u8, // offset=32
    pub file_name: [u8; 32], // offset=40
}
unsafe impl Sync for dsi_parser {}
const _: [(); 72] = [(); core::mem::size_of::<dsi_parser>()];
const _: [(); 8] = [(); core::mem::align_of::<dsi_parser>()];
const _: [(); 0] = [(); core::mem::offset_of!(dsi_parser, fw)];
const _: [(); 8] = [(); core::mem::offset_of!(dsi_parser, head_node)];
const _: [(); 16] = [(); core::mem::offset_of!(dsi_parser, current_node)];
const _: [(); 24] = [(); core::mem::offset_of!(dsi_parser, dev)];
const _: [(); 32] = [(); core::mem::offset_of!(dsi_parser, buf)];
const _: [(); 40] = [(); core::mem::offset_of!(dsi_parser, file_name)];

// module-local | clang sizeof=200 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dsi_parser_node {
    pub name: *mut u8, // offset=0
    pub data: *mut u8, // offset=8
    pub prop: *mut dsi_parser_prop, // offset=16
    pub prop_count: i32, // offset=24
    _pad_0: [u8; 4],
    pub child: [*mut dsi_parser_node; 20], // offset=32
    pub children_count: i32, // offset=192
    _pad_1: [u8; 4],
}
unsafe impl Sync for dsi_parser_node {}
const _: [(); 200] = [(); core::mem::size_of::<dsi_parser_node>()];
const _: [(); 8] = [(); core::mem::align_of::<dsi_parser_node>()];
const _: [(); 0] = [(); core::mem::offset_of!(dsi_parser_node, name)];
const _: [(); 8] = [(); core::mem::offset_of!(dsi_parser_node, data)];
const _: [(); 16] = [(); core::mem::offset_of!(dsi_parser_node, prop)];
const _: [(); 24] = [(); core::mem::offset_of!(dsi_parser_node, prop_count)];
const _: [(); 32] = [(); core::mem::offset_of!(dsi_parser_node, child)];
const _: [(); 192] = [(); core::mem::offset_of!(dsi_parser_node, children_count)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dsi_parser_prop {
    pub name: *mut u8, // offset=0
    pub raw: *mut u8, // offset=8
    pub value: *mut u8, // offset=16
    pub items: *mut *mut u8, // offset=24
    pub r#type: u32, // offset=32
    pub len: i32, // offset=36
}
unsafe impl Sync for dsi_parser_prop {}
const _: [(); 40] = [(); core::mem::size_of::<dsi_parser_prop>()];
const _: [(); 8] = [(); core::mem::align_of::<dsi_parser_prop>()];
const _: [(); 0] = [(); core::mem::offset_of!(dsi_parser_prop, name)];
const _: [(); 8] = [(); core::mem::offset_of!(dsi_parser_prop, raw)];
const _: [(); 16] = [(); core::mem::offset_of!(dsi_parser_prop, value)];
const _: [(); 24] = [(); core::mem::offset_of!(dsi_parser_prop, items)];
const _: [(); 32] = [(); core::mem::offset_of!(dsi_parser_prop, r#type)];
const _: [(); 36] = [(); core::mem::offset_of!(dsi_parser_prop, len)];

// kernel-abi | clang sizeof=144 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dsi_parser_utils {
    pub data: *mut core::ffi::c_void, // offset=0
    _pad_0: [u8; 8],
    pub get_property: Option<unsafe extern "C" fn(*const device_node, *const u8, *mut i32) -> *const core::ffi::c_void>, // offset=16
    pub read_u64: Option<unsafe extern "C" fn(*const device_node, *const u8, *mut u64) -> i32>, // offset=24
    pub read_u32: Option<unsafe extern "C" fn(*const device_node, *const u8, *mut u32) -> i32>, // offset=32
    _pad_1: [u8; 8],
    pub read_bool: Option<unsafe extern "C" fn(*const device_node, *const u8) -> bool>, // offset=48
    pub read_u32_array: Option<unsafe extern "C" fn(*const device_node, *const u8, *mut u32, u64) -> i32>, // offset=56
    pub read_string: Option<unsafe extern "C" fn(*const device_node, *const u8, *mut *const u8) -> i32>, // offset=64
    _pad_2: [u8; 24],
    pub find_property: Option<unsafe extern "C" fn(*const device_node, *const u8, *mut i32) -> *mut property>, // offset=96
    _pad_3: [u8; 40],
}
unsafe impl Sync for dsi_parser_utils {}
const _: [(); 144] = [(); core::mem::size_of::<dsi_parser_utils>()];
const _: [(); 8] = [(); core::mem::align_of::<dsi_parser_utils>()];
const _: [(); 0] = [(); core::mem::offset_of!(dsi_parser_utils, data)];
const _: [(); 16] = [(); core::mem::offset_of!(dsi_parser_utils, get_property)];
const _: [(); 24] = [(); core::mem::offset_of!(dsi_parser_utils, read_u64)];
const _: [(); 32] = [(); core::mem::offset_of!(dsi_parser_utils, read_u32)];
const _: [(); 48] = [(); core::mem::offset_of!(dsi_parser_utils, read_bool)];
const _: [(); 56] = [(); core::mem::offset_of!(dsi_parser_utils, read_u32_array)];
const _: [(); 64] = [(); core::mem::offset_of!(dsi_parser_utils, read_string)];
const _: [(); 96] = [(); core::mem::offset_of!(dsi_parser_utils, find_property)];

// kernel-abi | clang sizeof=280 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dsi_phy_hw {
    _pad_0: [u8; 56],
    pub ops: dsi_phy_hw_ops, // offset=56
}
unsafe impl Sync for dsi_phy_hw {}
const _: [(); 280] = [(); core::mem::size_of::<dsi_phy_hw>()];
const _: [(); 8] = [(); core::mem::align_of::<dsi_phy_hw>()];
const _: [(); 56] = [(); core::mem::offset_of!(dsi_phy_hw, ops)];

// kernel-abi | clang sizeof=224 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dsi_phy_hw_ops {
    _pad_0: [u8; 216],
    pub get_phy_timing: Option<unsafe extern "C" fn(*mut dsi_phy_hw, *mut u32, u32)>, // offset=216
}
unsafe impl Sync for dsi_phy_hw_ops {}
const _: [(); 224] = [(); core::mem::size_of::<dsi_phy_hw_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<dsi_phy_hw_ops>()];
const _: [(); 216] = [(); core::mem::offset_of!(dsi_phy_hw_ops, get_phy_timing)];

// module-local | clang sizeof=264 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dsi_read_info {
    pub is_read_sucess: bool, // offset=0
    _pad_0: [u8; 3],
    pub rx_len: u32, // offset=4
    pub rx_buf: [u8; 256], // offset=8
}
unsafe impl Sync for dsi_read_info {}
const _: [(); 264] = [(); core::mem::size_of::<dsi_read_info>()];
const _: [(); 4] = [(); core::mem::align_of::<dsi_read_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(dsi_read_info, is_read_sucess)];
const _: [(); 4] = [(); core::mem::offset_of!(dsi_read_info, rx_len)];
const _: [(); 8] = [(); core::mem::offset_of!(dsi_read_info, rx_buf)];

// kernel-abi | clang sizeof=8 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dsi_rect {
    pub x: u16, // offset=0
    pub y: u16, // offset=2
    pub w: u16, // offset=4
    pub h: u16, // offset=6
}
unsafe impl Sync for dsi_rect {}
const _: [(); 8] = [(); core::mem::size_of::<dsi_rect>()];
const _: [(); 2] = [(); core::mem::align_of::<dsi_rect>()];
const _: [(); 0] = [(); core::mem::offset_of!(dsi_rect, x)];
const _: [(); 2] = [(); core::mem::offset_of!(dsi_rect, y)];
const _: [(); 4] = [(); core::mem::offset_of!(dsi_rect, w)];
const _: [(); 6] = [(); core::mem::offset_of!(dsi_rect, h)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dsi_regulator_info {
    pub vregs: *mut dsi_vreg, // offset=0
    _pad_0: [u8; 8],
}
unsafe impl Sync for dsi_regulator_info {}
const _: [(); 16] = [(); core::mem::size_of::<dsi_regulator_info>()];
const _: [(); 8] = [(); core::mem::align_of::<dsi_regulator_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(dsi_regulator_info, vregs)];

// kernel-abi | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dsi_vreg {
    pub vreg: *mut regulator, // offset=0
    pub vreg_name: [u8; 32], // offset=8
    pub min_voltage: u32, // offset=40
    pub max_voltage: u32, // offset=44
    pub enable_load: u32, // offset=48
    pub disable_load: u32, // offset=52
    _pad_0: [u8; 4],
    pub off_min_voltage: u32, // offset=60
    pub pre_on_sleep: u32, // offset=64
    pub post_on_sleep: u32, // offset=68
    pub pre_off_sleep: u32, // offset=72
    pub post_off_sleep: u32, // offset=76
}
unsafe impl Sync for dsi_vreg {}
const _: [(); 80] = [(); core::mem::size_of::<dsi_vreg>()];
const _: [(); 8] = [(); core::mem::align_of::<dsi_vreg>()];
const _: [(); 0] = [(); core::mem::offset_of!(dsi_vreg, vreg)];
const _: [(); 8] = [(); core::mem::offset_of!(dsi_vreg, vreg_name)];
const _: [(); 40] = [(); core::mem::offset_of!(dsi_vreg, min_voltage)];
const _: [(); 44] = [(); core::mem::offset_of!(dsi_vreg, max_voltage)];
const _: [(); 48] = [(); core::mem::offset_of!(dsi_vreg, enable_load)];
const _: [(); 52] = [(); core::mem::offset_of!(dsi_vreg, disable_load)];
const _: [(); 60] = [(); core::mem::offset_of!(dsi_vreg, off_min_voltage)];
const _: [(); 64] = [(); core::mem::offset_of!(dsi_vreg, pre_on_sleep)];
const _: [(); 68] = [(); core::mem::offset_of!(dsi_vreg, post_on_sleep)];
const _: [(); 72] = [(); core::mem::offset_of!(dsi_vreg, pre_off_sleep)];
const _: [(); 76] = [(); core::mem::offset_of!(dsi_vreg, post_off_sleep)];

// kernel-abi | clang sizeof=120 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dss_clk {
    pub clk: *mut clk, // offset=0
    pub clk_name: [u8; 32], // offset=8
    pub r#type: u32, // offset=40
    _pad_0: [u8; 4],
    pub rate: u64, // offset=48
    _pad_1: [u8; 64],
}
unsafe impl Sync for dss_clk {}
const _: [(); 120] = [(); core::mem::size_of::<dss_clk>()];
const _: [(); 8] = [(); core::mem::align_of::<dss_clk>()];
const _: [(); 0] = [(); core::mem::offset_of!(dss_clk, clk)];
const _: [(); 8] = [(); core::mem::offset_of!(dss_clk, clk_name)];
const _: [(); 40] = [(); core::mem::offset_of!(dss_clk, r#type)];
const _: [(); 48] = [(); core::mem::offset_of!(dss_clk, rate)];

// kernel-abi | clang sizeof=40 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dss_gpio {
    pub gpio: u32, // offset=0
    pub value: u32, // offset=4
    pub gpio_name: [u8; 32], // offset=8
}
unsafe impl Sync for dss_gpio {}
const _: [(); 40] = [(); core::mem::size_of::<dss_gpio>()];
const _: [(); 4] = [(); core::mem::align_of::<dss_gpio>()];
const _: [(); 0] = [(); core::mem::offset_of!(dss_gpio, gpio)];
const _: [(); 4] = [(); core::mem::offset_of!(dss_gpio, value)];
const _: [(); 8] = [(); core::mem::offset_of!(dss_gpio, gpio_name)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dss_io_data {
    pub len: u32, // offset=0
    _pad_0: [u8; 4],
    pub base: *mut core::ffi::c_void, // offset=8
}
unsafe impl Sync for dss_io_data {}
const _: [(); 16] = [(); core::mem::size_of::<dss_io_data>()];
const _: [(); 8] = [(); core::mem::align_of::<dss_io_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(dss_io_data, len)];
const _: [(); 8] = [(); core::mem::offset_of!(dss_io_data, base)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dss_module_power {
    pub num_vreg: u32, // offset=0
    _pad_0: [u8; 4],
    pub vreg_config: *mut dss_vreg, // offset=8
    pub num_gpio: u32, // offset=16
    _pad_1: [u8; 4],
    pub gpio_config: *mut dss_gpio, // offset=24
    pub num_clk: u32, // offset=32
    _pad_2: [u8; 4],
    pub clk_config: *mut dss_clk, // offset=40
}
unsafe impl Sync for dss_module_power {}
const _: [(); 48] = [(); core::mem::size_of::<dss_module_power>()];
const _: [(); 8] = [(); core::mem::align_of::<dss_module_power>()];
const _: [(); 0] = [(); core::mem::offset_of!(dss_module_power, num_vreg)];
const _: [(); 8] = [(); core::mem::offset_of!(dss_module_power, vreg_config)];
const _: [(); 16] = [(); core::mem::offset_of!(dss_module_power, num_gpio)];
const _: [(); 24] = [(); core::mem::offset_of!(dss_module_power, gpio_config)];
const _: [(); 32] = [(); core::mem::offset_of!(dss_module_power, num_clk)];
const _: [(); 40] = [(); core::mem::offset_of!(dss_module_power, clk_config)];

// kernel-abi | clang sizeof=72 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct dss_vreg {
    _pad_0: [u8; 8],
    pub vreg_name: [u8; 32], // offset=8
    pub min_voltage: i32, // offset=40
    pub max_voltage: i32, // offset=44
    pub enable_load: i32, // offset=48
    pub disable_load: i32, // offset=52
    _pad_1: [u8; 16],
}
unsafe impl Sync for dss_vreg {}
const _: [(); 72] = [(); core::mem::size_of::<dss_vreg>()];
const _: [(); 8] = [(); core::mem::align_of::<dss_vreg>()];
const _: [(); 8] = [(); core::mem::offset_of!(dss_vreg, vreg_name)];
const _: [(); 40] = [(); core::mem::offset_of!(dss_vreg, min_voltage)];
const _: [(); 44] = [(); core::mem::offset_of!(dss_vreg, max_voltage)];
const _: [(); 48] = [(); core::mem::offset_of!(dss_vreg, enable_load)];
const _: [(); 52] = [(); core::mem::offset_of!(dss_vreg, disable_load)];

// kernel-abi | clang sizeof=128 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct edid {
    _pad_0: [u8; 128],
}
unsafe impl Sync for edid {}
const _: [(); 128] = [(); core::mem::size_of::<edid>()];
const _: [(); 1] = [(); core::mem::align_of::<edid>()];

// kernel-abi | clang sizeof=176 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct file {
    _pad_0: [u8; 16],
    pub f_mapping: *mut address_space, // offset=16
    pub private_data: *mut core::ffi::c_void, // offset=24
    _pad_1: [u8; 8],
    pub f_flags: u32, // offset=40
    _pad_2: [u8; 132],
}
unsafe impl Sync for file {}
const _: [(); 176] = [(); core::mem::size_of::<file>()];
const _: [(); 8] = [(); core::mem::align_of::<file>()];
const _: [(); 16] = [(); core::mem::offset_of!(file, f_mapping)];
const _: [(); 24] = [(); core::mem::offset_of!(file, private_data)];
const _: [(); 40] = [(); core::mem::offset_of!(file, f_flags)];

// kernel-abi | clang sizeof=280 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct file_operations {
    pub owner: *mut module, // offset=0
    pub fop_flags: u32, // offset=8
    _pad_0: [u8; 12],
    pub read: Option<unsafe extern "C" fn(*mut file, *mut u8, u64, *mut i64) -> i64>, // offset=24
    pub write: Option<unsafe extern "C" fn(*mut file, *const u8, u64, *mut i64) -> i64>, // offset=32
    _pad_1: [u8; 32],
    pub poll: Option<unsafe extern "C" fn(*mut file, *mut poll_table_struct) -> u32>, // offset=72
    pub unlocked_ioctl: Option<unsafe extern "C" fn(*mut file, u32, u64) -> i64>, // offset=80
    pub compat_ioctl: Option<unsafe extern "C" fn(*mut file, u32, u64) -> i64>, // offset=88
    pub mmap: Option<unsafe extern "C" fn(*mut file, *mut vm_area_struct) -> i32>, // offset=96
    pub open: Option<unsafe extern "C" fn(*mut inode, *mut file) -> i32>, // offset=104
    _pad_2: [u8; 8],
    pub release: Option<unsafe extern "C" fn(*mut inode, *mut file) -> i32>, // offset=120
    _pad_3: [u8; 152],
}
unsafe impl Sync for file_operations {}
const _: [(); 280] = [(); core::mem::size_of::<file_operations>()];
const _: [(); 8] = [(); core::mem::align_of::<file_operations>()];
const _: [(); 0] = [(); core::mem::offset_of!(file_operations, owner)];
const _: [(); 8] = [(); core::mem::offset_of!(file_operations, fop_flags)];
const _: [(); 24] = [(); core::mem::offset_of!(file_operations, read)];
const _: [(); 32] = [(); core::mem::offset_of!(file_operations, write)];
const _: [(); 72] = [(); core::mem::offset_of!(file_operations, poll)];
const _: [(); 80] = [(); core::mem::offset_of!(file_operations, unlocked_ioctl)];
const _: [(); 88] = [(); core::mem::offset_of!(file_operations, compat_ioctl)];
const _: [(); 96] = [(); core::mem::offset_of!(file_operations, mmap)];
const _: [(); 104] = [(); core::mem::offset_of!(file_operations, open)];
const _: [(); 120] = [(); core::mem::offset_of!(file_operations, release)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct firmware {
    pub size: u64, // offset=0
    pub data: *const u8, // offset=8
    _pad_0: [u8; 8],
}
unsafe impl Sync for firmware {}
const _: [(); 24] = [(); core::mem::size_of::<firmware>()];
const _: [(); 8] = [(); core::mem::align_of::<firmware>()];
const _: [(); 0] = [(); core::mem::offset_of!(firmware, size)];
const _: [(); 8] = [(); core::mem::offset_of!(firmware, data)];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct flat_mode_cfg {
    pub update_done: bool, // offset=0
    _pad_0: [u8; 3],
    pub cur_flat_state: i32, // offset=4
    pub flat_on_data: [u8; 4], // offset=8
    pub flat_off_data: [u8; 4], // offset=12
}
unsafe impl Sync for flat_mode_cfg {}
const _: [(); 16] = [(); core::mem::size_of::<flat_mode_cfg>()];
const _: [(); 4] = [(); core::mem::align_of::<flat_mode_cfg>()];
const _: [(); 0] = [(); core::mem::offset_of!(flat_mode_cfg, update_done)];
const _: [(); 4] = [(); core::mem::offset_of!(flat_mode_cfg, cur_flat_state)];
const _: [(); 8] = [(); core::mem::offset_of!(flat_mode_cfg, flat_on_data)];
const _: [(); 12] = [(); core::mem::offset_of!(flat_mode_cfg, flat_off_data)];

// module-local | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hdmi { _opaque: [u8; 0] }
unsafe impl Sync for hdmi {}

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hdmi_audio {
    pub lane_count: u32, // offset=0
    pub bw_code: u32, // offset=4
    pub pixclk: u32, // offset=8
    pub tui_active: bool, // offset=12
    _pad_0: [u8; 3],
    pub display: *mut hdmi_display, // offset=16
    pub on: Option<unsafe extern "C" fn(*mut hdmi_audio) -> i32>, // offset=24
    pub off: Option<unsafe extern "C" fn(*mut hdmi_audio, bool) -> i32>, // offset=32
}
unsafe impl Sync for hdmi_audio {}
const _: [(); 40] = [(); core::mem::size_of::<hdmi_audio>()];
const _: [(); 8] = [(); core::mem::align_of::<hdmi_audio>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdmi_audio, lane_count)];
const _: [(); 4] = [(); core::mem::offset_of!(hdmi_audio, bw_code)];
const _: [(); 8] = [(); core::mem::offset_of!(hdmi_audio, pixclk)];
const _: [(); 12] = [(); core::mem::offset_of!(hdmi_audio, tui_active)];
const _: [(); 16] = [(); core::mem::offset_of!(hdmi_audio, display)];
const _: [(); 24] = [(); core::mem::offset_of!(hdmi_audio, on)];
const _: [(); 32] = [(); core::mem::offset_of!(hdmi_audio, off)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hdmi_audio_acr {
    pub n: u32, // offset=0
    pub cts: u32, // offset=4
}
unsafe impl Sync for hdmi_audio_acr {}
const _: [(); 8] = [(); core::mem::size_of::<hdmi_audio_acr>()];
const _: [(); 4] = [(); core::mem::align_of::<hdmi_audio_acr>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdmi_audio_acr, n)];
const _: [(); 4] = [(); core::mem::offset_of!(hdmi_audio_acr, cts)];

// module-local | clang sizeof=376 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hdmi_audio_private {
    pub ext_pdev: *mut platform_device, // offset=0
    pub pdev: *mut platform_device, // offset=8
    pub ext_audio_data: msm_ext_disp_init_data, // offset=16
    pub panel: *mut hdmi_panel, // offset=128
    pub params: *mut msm_ext_disp_audio_setup_params, // offset=136
    pub io_data: *mut hdmi_io_data, // offset=144
    pub ack_enabled: bool, // offset=152
    _pad_0: [u8; 3],
    pub session_on: atomic_t, // offset=156
    pub engine_on: bool, // offset=160
    _pad_1: [u8; 3],
    pub channels: u32, // offset=164
    pub max_pclk_khz: u32, // offset=168
    _pad_2: [u8; 4],
    pub hpd_comp: completion, // offset=176
    pub notify_workqueue: *mut workqueue_struct, // offset=208
    pub notify_delayed_work: delayed_work, // offset=216
    pub ops_lock: mutex, // offset=304
    pub hdmi_audio: hdmi_audio, // offset=328
    pub acked: atomic_t, // offset=368
    _pad_3: [u8; 4],
}
unsafe impl Sync for hdmi_audio_private {}
const _: [(); 376] = [(); core::mem::size_of::<hdmi_audio_private>()];
const _: [(); 8] = [(); core::mem::align_of::<hdmi_audio_private>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdmi_audio_private, ext_pdev)];
const _: [(); 8] = [(); core::mem::offset_of!(hdmi_audio_private, pdev)];
const _: [(); 16] = [(); core::mem::offset_of!(hdmi_audio_private, ext_audio_data)];
const _: [(); 128] = [(); core::mem::offset_of!(hdmi_audio_private, panel)];
const _: [(); 136] = [(); core::mem::offset_of!(hdmi_audio_private, params)];
const _: [(); 144] = [(); core::mem::offset_of!(hdmi_audio_private, io_data)];
const _: [(); 152] = [(); core::mem::offset_of!(hdmi_audio_private, ack_enabled)];
const _: [(); 156] = [(); core::mem::offset_of!(hdmi_audio_private, session_on)];
const _: [(); 160] = [(); core::mem::offset_of!(hdmi_audio_private, engine_on)];
const _: [(); 164] = [(); core::mem::offset_of!(hdmi_audio_private, channels)];
const _: [(); 168] = [(); core::mem::offset_of!(hdmi_audio_private, max_pclk_khz)];
const _: [(); 176] = [(); core::mem::offset_of!(hdmi_audio_private, hpd_comp)];
const _: [(); 208] = [(); core::mem::offset_of!(hdmi_audio_private, notify_workqueue)];
const _: [(); 216] = [(); core::mem::offset_of!(hdmi_audio_private, notify_delayed_work)];
const _: [(); 304] = [(); core::mem::offset_of!(hdmi_audio_private, ops_lock)];
const _: [(); 328] = [(); core::mem::offset_of!(hdmi_audio_private, hdmi_audio)];
const _: [(); 368] = [(); core::mem::offset_of!(hdmi_audio_private, acked)];

// kernel-abi | clang sizeof=60 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hdmi_avi_infoframe {
    _pad_0: [u8; 16],
    pub colorimetry: u32, // offset=16
    _pad_1: [u8; 8],
    pub extended_colorimetry: u32, // offset=28
    _pad_2: [u8; 20],
    pub top_bar: u16, // offset=52
    pub bottom_bar: u16, // offset=54
    pub left_bar: u16, // offset=56
    pub right_bar: u16, // offset=58
}
unsafe impl Sync for hdmi_avi_infoframe {}
const _: [(); 60] = [(); core::mem::size_of::<hdmi_avi_infoframe>()];
const _: [(); 4] = [(); core::mem::align_of::<hdmi_avi_infoframe>()];
const _: [(); 16] = [(); core::mem::offset_of!(hdmi_avi_infoframe, colorimetry)];
const _: [(); 28] = [(); core::mem::offset_of!(hdmi_avi_infoframe, extended_colorimetry)];
const _: [(); 52] = [(); core::mem::offset_of!(hdmi_avi_infoframe, top_bar)];
const _: [(); 54] = [(); core::mem::offset_of!(hdmi_avi_infoframe, bottom_bar)];
const _: [(); 56] = [(); core::mem::offset_of!(hdmi_avi_infoframe, left_bar)];
const _: [(); 58] = [(); core::mem::offset_of!(hdmi_avi_infoframe, right_bar)];

// module-local | clang sizeof=528 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hdmi_bridge {
    pub base: drm_bridge, // offset=0
    pub id: u32, // offset=376
    _pad_0: [u8; 4],
    pub connector: *mut drm_connector, // offset=384
    pub display: *mut hdmi_display, // offset=392
    pub hdmi_panel: *mut core::ffi::c_void, // offset=400
    pub mode: drm_display_mode, // offset=408
}
unsafe impl Sync for hdmi_bridge {}
const _: [(); 528] = [(); core::mem::size_of::<hdmi_bridge>()];
const _: [(); 8] = [(); core::mem::align_of::<hdmi_bridge>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdmi_bridge, base)];
const _: [(); 376] = [(); core::mem::offset_of!(hdmi_bridge, id)];
const _: [(); 384] = [(); core::mem::offset_of!(hdmi_bridge, connector)];
const _: [(); 392] = [(); core::mem::offset_of!(hdmi_bridge, display)];
const _: [(); 400] = [(); core::mem::offset_of!(hdmi_bridge, hdmi_panel)];
const _: [(); 408] = [(); core::mem::offset_of!(hdmi_bridge, mode)];

// module-local | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hdmi_clk_info {
    pub core_clks: hdmi_core_clk_info, // offset=0
}
unsafe impl Sync for hdmi_clk_info {}
const _: [(); 80] = [(); core::mem::size_of::<hdmi_clk_info>()];
const _: [(); 8] = [(); core::mem::align_of::<hdmi_clk_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdmi_clk_info, core_clks)];

// module-local | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hdmi_core_clk_info {
    pub hdmi_core_clk: *mut clk, // offset=0
    pub mdp_core_clk: *mut clk, // offset=8
    pub iface_clk: *mut clk, // offset=16
    pub alt_iface_clk: *mut clk, // offset=24
    pub extp_clk: *mut clk, // offset=32
    pub core_mmss_clk: *mut clk, // offset=40
    pub bus_clk: *mut clk, // offset=48
    pub misc_bus_clk: *mut clk, // offset=56
    pub mnoc_clk: *mut clk, // offset=64
    pub drm: *mut drm_device, // offset=72
}
unsafe impl Sync for hdmi_core_clk_info {}
const _: [(); 80] = [(); core::mem::size_of::<hdmi_core_clk_info>()];
const _: [(); 8] = [(); core::mem::align_of::<hdmi_core_clk_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdmi_core_clk_info, hdmi_core_clk)];
const _: [(); 8] = [(); core::mem::offset_of!(hdmi_core_clk_info, mdp_core_clk)];
const _: [(); 16] = [(); core::mem::offset_of!(hdmi_core_clk_info, iface_clk)];
const _: [(); 24] = [(); core::mem::offset_of!(hdmi_core_clk_info, alt_iface_clk)];
const _: [(); 32] = [(); core::mem::offset_of!(hdmi_core_clk_info, extp_clk)];
const _: [(); 40] = [(); core::mem::offset_of!(hdmi_core_clk_info, core_mmss_clk)];
const _: [(); 48] = [(); core::mem::offset_of!(hdmi_core_clk_info, bus_clk)];
const _: [(); 56] = [(); core::mem::offset_of!(hdmi_core_clk_info, misc_bus_clk)];
const _: [(); 64] = [(); core::mem::offset_of!(hdmi_core_clk_info, mnoc_clk)];
const _: [(); 72] = [(); core::mem::offset_of!(hdmi_core_clk_info, drm)];

// module-local | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hdmi_ddc {
    pub dev: *mut device, // offset=0
    pub io_data: *mut hdmi_io_data, // offset=8
    pub use_hard_timeout: bool, // offset=16
    _pad_0: [u8; 3],
    pub timeout_count: u32, // offset=20
    pub i2c: *mut i2c_adapter, // offset=24
    pub isr: Option<unsafe extern "C" fn(*mut i2c_adapter)>, // offset=32
    pub scrambling_isr: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, // offset=40
    pub reg_lock: spinlock, // offset=48
    _pad_1: [u8; 4],
}
unsafe impl Sync for hdmi_ddc {}
const _: [(); 56] = [(); core::mem::size_of::<hdmi_ddc>()];
const _: [(); 8] = [(); core::mem::align_of::<hdmi_ddc>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdmi_ddc, dev)];
const _: [(); 8] = [(); core::mem::offset_of!(hdmi_ddc, io_data)];
const _: [(); 16] = [(); core::mem::offset_of!(hdmi_ddc, use_hard_timeout)];
const _: [(); 20] = [(); core::mem::offset_of!(hdmi_ddc, timeout_count)];
const _: [(); 24] = [(); core::mem::offset_of!(hdmi_ddc, i2c)];
const _: [(); 32] = [(); core::mem::offset_of!(hdmi_ddc, isr)];
const _: [(); 40] = [(); core::mem::offset_of!(hdmi_ddc, scrambling_isr)];
const _: [(); 48] = [(); core::mem::offset_of!(hdmi_ddc, reg_lock)];

// module-local | clang sizeof=184 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hdmi_debug {
    pub sim_mode: bool, // offset=0
    pub psm_enabled: bool, // offset=1
    pub hdcp_disabled: bool, // offset=2
    pub hdcp_wait_sink_sync: bool, // offset=3
    pub tpg_pattern: u32, // offset=4
    pub max_pclk_khz: u32, // offset=8
    pub force_encryption: bool, // offset=12
    pub skip_uevent: bool, // offset=13
    pub hdcp_status: [u8; 128], // offset=14
    pub mst_sim_add_con: bool, // offset=142
    pub mst_sim_remove_con: bool, // offset=143
    pub mst_sim_remove_con_id: i32, // offset=144
    _pad_0: [u8; 4],
    pub connect_notification_delay_ms: u64, // offset=152
    pub disconnect_delay_ms: u32, // offset=160
    _pad_1: [u8; 4],
    pub abort: Option<unsafe extern "C" fn(*mut hdmi_debug)>, // offset=168
    pub set_mst_con: Option<unsafe extern "C" fn(*mut hdmi_debug, i32)>, // offset=176
}
unsafe impl Sync for hdmi_debug {}
const _: [(); 184] = [(); core::mem::size_of::<hdmi_debug>()];
const _: [(); 8] = [(); core::mem::align_of::<hdmi_debug>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdmi_debug, sim_mode)];
const _: [(); 1] = [(); core::mem::offset_of!(hdmi_debug, psm_enabled)];
const _: [(); 2] = [(); core::mem::offset_of!(hdmi_debug, hdcp_disabled)];
const _: [(); 3] = [(); core::mem::offset_of!(hdmi_debug, hdcp_wait_sink_sync)];
const _: [(); 4] = [(); core::mem::offset_of!(hdmi_debug, tpg_pattern)];
const _: [(); 8] = [(); core::mem::offset_of!(hdmi_debug, max_pclk_khz)];
const _: [(); 12] = [(); core::mem::offset_of!(hdmi_debug, force_encryption)];
const _: [(); 13] = [(); core::mem::offset_of!(hdmi_debug, skip_uevent)];
const _: [(); 14] = [(); core::mem::offset_of!(hdmi_debug, hdcp_status)];
const _: [(); 142] = [(); core::mem::offset_of!(hdmi_debug, mst_sim_add_con)];
const _: [(); 143] = [(); core::mem::offset_of!(hdmi_debug, mst_sim_remove_con)];
const _: [(); 144] = [(); core::mem::offset_of!(hdmi_debug, mst_sim_remove_con_id)];
const _: [(); 152] = [(); core::mem::offset_of!(hdmi_debug, connect_notification_delay_ms)];
const _: [(); 160] = [(); core::mem::offset_of!(hdmi_debug, disconnect_delay_ms)];
const _: [(); 168] = [(); core::mem::offset_of!(hdmi_debug, abort)];
const _: [(); 176] = [(); core::mem::offset_of!(hdmi_debug, set_mst_con)];

// module-local | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hdmi_debug_in {
    pub dev: *mut device, // offset=0
    pub panel: *mut hdmi_panel, // offset=8
    pub connector: *mut drm_connector, // offset=16
    pub parser: *mut hdmi_parser, // offset=24
    pub pll: *mut hdmi_pll, // offset=32
    pub display: *mut hdmi_display, // offset=40
}
unsafe impl Sync for hdmi_debug_in {}
const _: [(); 48] = [(); core::mem::size_of::<hdmi_debug_in>()];
const _: [(); 8] = [(); core::mem::align_of::<hdmi_debug_in>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdmi_debug_in, dev)];
const _: [(); 8] = [(); core::mem::offset_of!(hdmi_debug_in, panel)];
const _: [(); 16] = [(); core::mem::offset_of!(hdmi_debug_in, connector)];
const _: [(); 24] = [(); core::mem::offset_of!(hdmi_debug_in, parser)];
const _: [(); 32] = [(); core::mem::offset_of!(hdmi_debug_in, pll)];
const _: [(); 40] = [(); core::mem::offset_of!(hdmi_debug_in, display)];

// module-local | clang sizeof=352 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hdmi_debug_private {
    pub root: *mut dentry, // offset=0
    pub hotplug: bool, // offset=8
    pub exe_mode: [u8; 32], // offset=9
    pub reg_dump: [u8; 32], // offset=41
    _pad_0: [u8; 7],
    pub name: *const u8, // offset=80
    pub hdcp_status: u32, // offset=88
    _pad_1: [u8; 4],
    pub panel: *mut hdmi_panel, // offset=96
    pub connector: *mut drm_connector, // offset=104
    pub dev: *mut device, // offset=112
    pub hdmi_debug: hdmi_debug, // offset=120
    pub parser: *mut hdmi_parser, // offset=304
    pub pll: *mut hdmi_pll, // offset=312
    pub display: *mut hdmi_display, // offset=320
    pub lock: mutex, // offset=328
}
unsafe impl Sync for hdmi_debug_private {}
const _: [(); 352] = [(); core::mem::size_of::<hdmi_debug_private>()];
const _: [(); 8] = [(); core::mem::align_of::<hdmi_debug_private>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdmi_debug_private, root)];
const _: [(); 8] = [(); core::mem::offset_of!(hdmi_debug_private, hotplug)];
const _: [(); 9] = [(); core::mem::offset_of!(hdmi_debug_private, exe_mode)];
const _: [(); 41] = [(); core::mem::offset_of!(hdmi_debug_private, reg_dump)];
const _: [(); 80] = [(); core::mem::offset_of!(hdmi_debug_private, name)];
const _: [(); 88] = [(); core::mem::offset_of!(hdmi_debug_private, hdcp_status)];
const _: [(); 96] = [(); core::mem::offset_of!(hdmi_debug_private, panel)];
const _: [(); 104] = [(); core::mem::offset_of!(hdmi_debug_private, connector)];
const _: [(); 112] = [(); core::mem::offset_of!(hdmi_debug_private, dev)];
const _: [(); 120] = [(); core::mem::offset_of!(hdmi_debug_private, hdmi_debug)];
const _: [(); 304] = [(); core::mem::offset_of!(hdmi_debug_private, parser)];
const _: [(); 312] = [(); core::mem::offset_of!(hdmi_debug_private, pll)];
const _: [(); 320] = [(); core::mem::offset_of!(hdmi_debug_private, display)];
const _: [(); 328] = [(); core::mem::offset_of!(hdmi_debug_private, lock)];

// module-local | clang sizeof=200 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hdmi_display {
    pub drm_dev: *mut drm_device, // offset=0
    pub bridge: *mut hdmi_bridge, // offset=8
    pub base_connector: *mut drm_connector, // offset=16
    pub name: *const u8, // offset=24
    pub non_pluggable: bool, // offset=32
    pub dsc_cont_pps: bool, // offset=33
    pub connected: bool, // offset=34
    _pad_0: [u8; 1],
    pub pixclk: u32, // offset=36
    pub max_pclk_khz: u32, // offset=40
    pub max_mixer_count: u32, // offset=44
    pub max_dsc_count: u32, // offset=48
    _pad_1: [u8; 4],
    pub enable: Option<unsafe extern "C" fn(*mut hdmi_display, *mut core::ffi::c_void) -> i32>, // offset=56
    pub post_enable: Option<unsafe extern "C" fn(*mut hdmi_display, *mut core::ffi::c_void) -> i32>, // offset=64
    pub pre_disable: Option<unsafe extern "C" fn(*mut hdmi_display, *mut core::ffi::c_void) -> i32>, // offset=72
    pub disable: Option<unsafe extern "C" fn(*mut hdmi_display, *mut core::ffi::c_void) -> i32>, // offset=80
    pub set_mode: Option<unsafe extern "C" fn(*mut hdmi_display, *mut core::ffi::c_void, *const drm_display_mode) -> i32>, // offset=88
    pub validate_mode: Option<unsafe extern "C" fn(*mut hdmi_display, *mut core::ffi::c_void, *mut drm_display_mode, *const msm_resource_caps_info) -> i32>, // offset=96
    pub get_modes: Option<unsafe extern "C" fn(*mut hdmi_display, *mut core::ffi::c_void) -> i32>, // offset=104
    pub prepare: Option<unsafe extern "C" fn(*mut hdmi_display, *mut core::ffi::c_void) -> i32>, // offset=112
    pub unprepare: Option<unsafe extern "C" fn(*mut hdmi_display, *mut core::ffi::c_void) -> i32>, // offset=120
    pub request_irq: Option<unsafe extern "C" fn(*mut hdmi_display) -> i32>, // offset=128
    pub get_debug: Option<unsafe extern "C" fn(*mut hdmi_display) -> *mut hdmi_debug>, // offset=136
    pub post_open: Option<unsafe extern "C" fn(*mut hdmi_display)>, // offset=144
    pub config_hdr: Option<unsafe extern "C" fn(*mut hdmi_display, *mut core::ffi::c_void, *mut drm_msm_ext_hdr_metadata, bool) -> i32>, // offset=152
    pub set_colorspace: Option<unsafe extern "C" fn(*mut hdmi_display, *mut core::ffi::c_void, u32) -> i32>, // offset=160
    pub post_init: Option<unsafe extern "C" fn(*mut hdmi_display) -> i32>, // offset=168
    pub update_pps: Option<unsafe extern "C" fn(*mut hdmi_display, *mut drm_connector, *mut u8) -> i32>, // offset=176
    pub get_available_hdmi_resources: Option<unsafe extern "C" fn(*mut hdmi_display, *const msm_resource_caps_info, *mut msm_resource_caps_info) -> i32>, // offset=184
    pub get_display_type: Option<unsafe extern "C" fn(*mut hdmi_display, *mut *const u8) -> i32>, // offset=192
}
unsafe impl Sync for hdmi_display {}
const _: [(); 200] = [(); core::mem::size_of::<hdmi_display>()];
const _: [(); 8] = [(); core::mem::align_of::<hdmi_display>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdmi_display, drm_dev)];
const _: [(); 8] = [(); core::mem::offset_of!(hdmi_display, bridge)];
const _: [(); 16] = [(); core::mem::offset_of!(hdmi_display, base_connector)];
const _: [(); 24] = [(); core::mem::offset_of!(hdmi_display, name)];
const _: [(); 32] = [(); core::mem::offset_of!(hdmi_display, non_pluggable)];
const _: [(); 33] = [(); core::mem::offset_of!(hdmi_display, dsc_cont_pps)];
const _: [(); 34] = [(); core::mem::offset_of!(hdmi_display, connected)];
const _: [(); 36] = [(); core::mem::offset_of!(hdmi_display, pixclk)];
const _: [(); 40] = [(); core::mem::offset_of!(hdmi_display, max_pclk_khz)];
const _: [(); 44] = [(); core::mem::offset_of!(hdmi_display, max_mixer_count)];
const _: [(); 48] = [(); core::mem::offset_of!(hdmi_display, max_dsc_count)];
const _: [(); 56] = [(); core::mem::offset_of!(hdmi_display, enable)];
const _: [(); 64] = [(); core::mem::offset_of!(hdmi_display, post_enable)];
const _: [(); 72] = [(); core::mem::offset_of!(hdmi_display, pre_disable)];
const _: [(); 80] = [(); core::mem::offset_of!(hdmi_display, disable)];
const _: [(); 88] = [(); core::mem::offset_of!(hdmi_display, set_mode)];
const _: [(); 96] = [(); core::mem::offset_of!(hdmi_display, validate_mode)];
const _: [(); 104] = [(); core::mem::offset_of!(hdmi_display, get_modes)];
const _: [(); 112] = [(); core::mem::offset_of!(hdmi_display, prepare)];
const _: [(); 120] = [(); core::mem::offset_of!(hdmi_display, unprepare)];
const _: [(); 128] = [(); core::mem::offset_of!(hdmi_display, request_irq)];
const _: [(); 136] = [(); core::mem::offset_of!(hdmi_display, get_debug)];
const _: [(); 144] = [(); core::mem::offset_of!(hdmi_display, post_open)];
const _: [(); 152] = [(); core::mem::offset_of!(hdmi_display, config_hdr)];
const _: [(); 160] = [(); core::mem::offset_of!(hdmi_display, set_colorspace)];
const _: [(); 168] = [(); core::mem::offset_of!(hdmi_display, post_init)];
const _: [(); 176] = [(); core::mem::offset_of!(hdmi_display, update_pps)];
const _: [(); 184] = [(); core::mem::offset_of!(hdmi_display, get_available_hdmi_resources)];
const _: [(); 192] = [(); core::mem::offset_of!(hdmi_display, get_display_type)];

// module-local | clang sizeof=2856 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hdmi_display_private {
    pub name: *mut u8, // offset=0
    pub irq: i32, // offset=8
    pub state: u32, // offset=12
    pub pdev: *mut platform_device, // offset=16
    pub parser: *mut hdmi_parser, // offset=24
    pub power: *mut hdmi_power, // offset=32
    pub panel: *mut hdmi_panel, // offset=40
    pub debug: *mut hdmi_debug, // offset=48
    pub pll: *mut hdmi_pll, // offset=56
    pub phy: *mut hdmi_phy, // offset=64
    pub ddc: *mut hdmi_ddc, // offset=72
    pub audio: *mut hdmi_audio, // offset=80
    pub io_data: *mut hdmi_io_data, // offset=88
    pub hdmi_mode: bool, // offset=96
    _pad_0: [u8; 7],
    pub hdcp: hdmi_hdcp, // offset=104
    pub hdmi_display: hdmi_display, // offset=224
    pub r#priv: *mut msm_drm_private, // offset=424
    pub wq: *mut workqueue_struct, // offset=432
    pub hpd_work: work_struct, // offset=440
    pub session_lock: mutex, // offset=472
    pub accounting_lock: mutex, // offset=496
    pub tot_dsc_blks_in_use: u32, // offset=520
    pub tot_lm_blks_in_use: u32, // offset=524
    pub cont_splash_enabled: bool, // offset=528
    pub process_hpd_connect: bool, // offset=529
    _pad_1: [u8; 6],
    pub pm_qos_req: [dev_pm_qos_request; 32], // offset=536
    pub pm_qos_requested: bool, // offset=2840
    _pad_2: [u8; 3],
    pub cell_idx: u32, // offset=2844
    pub phy_idx: u32, // offset=2848
    pub reg_lock: spinlock, // offset=2852
}
unsafe impl Sync for hdmi_display_private {}
const _: [(); 2856] = [(); core::mem::size_of::<hdmi_display_private>()];
const _: [(); 8] = [(); core::mem::align_of::<hdmi_display_private>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdmi_display_private, name)];
const _: [(); 8] = [(); core::mem::offset_of!(hdmi_display_private, irq)];
const _: [(); 12] = [(); core::mem::offset_of!(hdmi_display_private, state)];
const _: [(); 16] = [(); core::mem::offset_of!(hdmi_display_private, pdev)];
const _: [(); 24] = [(); core::mem::offset_of!(hdmi_display_private, parser)];
const _: [(); 32] = [(); core::mem::offset_of!(hdmi_display_private, power)];
const _: [(); 40] = [(); core::mem::offset_of!(hdmi_display_private, panel)];
const _: [(); 48] = [(); core::mem::offset_of!(hdmi_display_private, debug)];
const _: [(); 56] = [(); core::mem::offset_of!(hdmi_display_private, pll)];
const _: [(); 64] = [(); core::mem::offset_of!(hdmi_display_private, phy)];
const _: [(); 72] = [(); core::mem::offset_of!(hdmi_display_private, ddc)];
const _: [(); 80] = [(); core::mem::offset_of!(hdmi_display_private, audio)];
const _: [(); 88] = [(); core::mem::offset_of!(hdmi_display_private, io_data)];
const _: [(); 96] = [(); core::mem::offset_of!(hdmi_display_private, hdmi_mode)];
const _: [(); 104] = [(); core::mem::offset_of!(hdmi_display_private, hdcp)];
const _: [(); 224] = [(); core::mem::offset_of!(hdmi_display_private, hdmi_display)];
const _: [(); 424] = [(); core::mem::offset_of!(hdmi_display_private, r#priv)];
const _: [(); 432] = [(); core::mem::offset_of!(hdmi_display_private, wq)];
const _: [(); 440] = [(); core::mem::offset_of!(hdmi_display_private, hpd_work)];
const _: [(); 472] = [(); core::mem::offset_of!(hdmi_display_private, session_lock)];
const _: [(); 496] = [(); core::mem::offset_of!(hdmi_display_private, accounting_lock)];
const _: [(); 520] = [(); core::mem::offset_of!(hdmi_display_private, tot_dsc_blks_in_use)];
const _: [(); 524] = [(); core::mem::offset_of!(hdmi_display_private, tot_lm_blks_in_use)];
const _: [(); 528] = [(); core::mem::offset_of!(hdmi_display_private, cont_splash_enabled)];
const _: [(); 529] = [(); core::mem::offset_of!(hdmi_display_private, process_hpd_connect)];
const _: [(); 536] = [(); core::mem::offset_of!(hdmi_display_private, pm_qos_req)];
const _: [(); 2840] = [(); core::mem::offset_of!(hdmi_display_private, pm_qos_requested)];
const _: [(); 2844] = [(); core::mem::offset_of!(hdmi_display_private, cell_idx)];
const _: [(); 2848] = [(); core::mem::offset_of!(hdmi_display_private, phy_idx)];
const _: [(); 2852] = [(); core::mem::offset_of!(hdmi_display_private, reg_lock)];

// module-local | clang sizeof=120 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hdmi_hdcp {
    pub data: *mut core::ffi::c_void, // offset=0
    pub ops: *mut sde_hdcp_ops, // offset=8
    pub source_cap: u32, // offset=16
    _pad_0: [u8; 4],
    pub dev: [hdmi_hdcp_dev; 4], // offset=24
}
unsafe impl Sync for hdmi_hdcp {}
const _: [(); 120] = [(); core::mem::size_of::<hdmi_hdcp>()];
const _: [(); 8] = [(); core::mem::align_of::<hdmi_hdcp>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdmi_hdcp, data)];
const _: [(); 8] = [(); core::mem::offset_of!(hdmi_hdcp, ops)];
const _: [(); 16] = [(); core::mem::offset_of!(hdmi_hdcp, source_cap)];
const _: [(); 24] = [(); core::mem::offset_of!(hdmi_hdcp, dev)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hdmi_hdcp_dev {
    pub fd: *mut core::ffi::c_void, // offset=0
    pub ops: *mut sde_hdcp_ops, // offset=8
    pub ver: u32, // offset=16
    _pad_0: [u8; 4],
}
unsafe impl Sync for hdmi_hdcp_dev {}
const _: [(); 24] = [(); core::mem::size_of::<hdmi_hdcp_dev>()];
const _: [(); 8] = [(); core::mem::align_of::<hdmi_hdcp_dev>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdmi_hdcp_dev, fd)];
const _: [(); 8] = [(); core::mem::offset_of!(hdmi_hdcp_dev, ops)];
const _: [(); 16] = [(); core::mem::offset_of!(hdmi_hdcp_dev, ver)];

// module-local | clang sizeof=1168 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hdmi_i2c_adapter {
    pub base: i2c_adapter, // offset=0
    pub ddc: *mut hdmi_ddc, // offset=1128
    pub sw_done: bool, // offset=1136
    _pad_0: [u8; 7],
    pub ddc_event: wait_queue_head, // offset=1144
}
unsafe impl Sync for hdmi_i2c_adapter {}
const _: [(); 1168] = [(); core::mem::size_of::<hdmi_i2c_adapter>()];
const _: [(); 8] = [(); core::mem::align_of::<hdmi_i2c_adapter>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdmi_i2c_adapter, base)];
const _: [(); 1128] = [(); core::mem::offset_of!(hdmi_i2c_adapter, ddc)];
const _: [(); 1136] = [(); core::mem::offset_of!(hdmi_i2c_adapter, sw_done)];
const _: [(); 1144] = [(); core::mem::offset_of!(hdmi_i2c_adapter, ddc_event)];

// kernel-abi | clang sizeof=60 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union hdmi_infoframe {
    pub avi: hdmi_avi_infoframe,
    pub _kforge_size_pad: [u8; 60],
}
unsafe impl Sync for hdmi_infoframe {}
const _: [(); 60] = [(); core::mem::size_of::<hdmi_infoframe>()];
const _: [(); 4] = [(); core::mem::align_of::<hdmi_infoframe>()];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hdmi_io {
    pub len: u32, // offset=0
    _pad_0: [u8; 4],
    pub data: *mut hdmi_io_data, // offset=8
}
unsafe impl Sync for hdmi_io {}
const _: [(); 16] = [(); core::mem::size_of::<hdmi_io>()];
const _: [(); 8] = [(); core::mem::align_of::<hdmi_io>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdmi_io, len)];
const _: [(); 8] = [(); core::mem::offset_of!(hdmi_io, data)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hdmi_io_data {
    pub name: *const u8, // offset=0
    pub buf: *mut u8, // offset=8
    pub io: dss_io_data, // offset=16
}
unsafe impl Sync for hdmi_io_data {}
const _: [(); 32] = [(); core::mem::size_of::<hdmi_io_data>()];
const _: [(); 8] = [(); core::mem::align_of::<hdmi_io_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdmi_io_data, name)];
const _: [(); 8] = [(); core::mem::offset_of!(hdmi_io_data, buf)];
const _: [(); 16] = [(); core::mem::offset_of!(hdmi_io_data, io)];

// module-local | clang sizeof=904 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hdmi_panel {
    pub stream_id: i32, // offset=0
    _pad_0: [u8; 4],
    pub pinfo: hdmi_panel_info, // offset=8
    pub edid_ctrl: *mut sde_edid_ctrl, // offset=784
    pub pclk_factor: u32, // offset=792
    pub max_lm: u32, // offset=796
    pub mode_override: bool, // offset=800
    pub dc_enable: bool, // offset=801
    _pad_1: [u8; 2],
    pub hdisplay: i32, // offset=804
    pub vdisplay: i32, // offset=808
    pub vrefresh: i32, // offset=812
    pub aspect_ratio: i32, // offset=816
    _pad_2: [u8; 4],
    pub connector: *mut drm_connector, // offset=824
    pub validate_mode: Option<unsafe extern "C" fn(*mut hdmi_panel, *const drm_display_mode) -> i32>, // offset=832
    pub set_mode: Option<unsafe extern "C" fn(*mut hdmi_panel, *const drm_display_mode) -> i32>, // offset=840
    pub get_modes: Option<unsafe extern "C" fn(*mut hdmi_panel, *mut drm_connector) -> i32>, // offset=848
    pub enable: Option<unsafe extern "C" fn(*mut hdmi_panel) -> i32>, // offset=856
    pub disable: Option<unsafe extern "C" fn(*mut hdmi_panel) -> i32>, // offset=864
    pub get_panel_on: Option<unsafe extern "C" fn(*mut hdmi_panel) -> i32>, // offset=872
    pub setup_hdr: Option<unsafe extern "C" fn(*mut hdmi_panel, *mut drm_msm_ext_hdr_metadata, bool, u64, bool) -> i32>, // offset=880
    pub update_pps: Option<unsafe extern "C" fn(*mut hdmi_panel, *mut u8)>, // offset=888
    pub set_colorspace: Option<unsafe extern "C" fn(*mut hdmi_panel, u32) -> i32>, // offset=896
}
unsafe impl Sync for hdmi_panel {}
const _: [(); 904] = [(); core::mem::size_of::<hdmi_panel>()];
const _: [(); 8] = [(); core::mem::align_of::<hdmi_panel>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdmi_panel, stream_id)];
const _: [(); 8] = [(); core::mem::offset_of!(hdmi_panel, pinfo)];
const _: [(); 784] = [(); core::mem::offset_of!(hdmi_panel, edid_ctrl)];
const _: [(); 792] = [(); core::mem::offset_of!(hdmi_panel, pclk_factor)];
const _: [(); 796] = [(); core::mem::offset_of!(hdmi_panel, max_lm)];
const _: [(); 800] = [(); core::mem::offset_of!(hdmi_panel, mode_override)];
const _: [(); 801] = [(); core::mem::offset_of!(hdmi_panel, dc_enable)];
const _: [(); 804] = [(); core::mem::offset_of!(hdmi_panel, hdisplay)];
const _: [(); 808] = [(); core::mem::offset_of!(hdmi_panel, vdisplay)];
const _: [(); 812] = [(); core::mem::offset_of!(hdmi_panel, vrefresh)];
const _: [(); 816] = [(); core::mem::offset_of!(hdmi_panel, aspect_ratio)];
const _: [(); 824] = [(); core::mem::offset_of!(hdmi_panel, connector)];
const _: [(); 832] = [(); core::mem::offset_of!(hdmi_panel, validate_mode)];
const _: [(); 840] = [(); core::mem::offset_of!(hdmi_panel, set_mode)];
const _: [(); 848] = [(); core::mem::offset_of!(hdmi_panel, get_modes)];
const _: [(); 856] = [(); core::mem::offset_of!(hdmi_panel, enable)];
const _: [(); 864] = [(); core::mem::offset_of!(hdmi_panel, disable)];
const _: [(); 872] = [(); core::mem::offset_of!(hdmi_panel, get_panel_on)];
const _: [(); 880] = [(); core::mem::offset_of!(hdmi_panel, setup_hdr)];
const _: [(); 888] = [(); core::mem::offset_of!(hdmi_panel, update_pps)];
const _: [(); 896] = [(); core::mem::offset_of!(hdmi_panel, set_colorspace)];

// module-local | clang sizeof=776 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hdmi_panel_info {
    pub htotal: u32, // offset=0
    pub vtotal: u32, // offset=4
    pub h_active: u32, // offset=8
    pub v_active: u32, // offset=12
    pub h_start: u32, // offset=16
    pub h_end: u32, // offset=20
    pub v_start: u32, // offset=24
    pub v_end: u32, // offset=28
    pub h_back_porch: u32, // offset=32
    pub h_front_porch: u32, // offset=36
    pub h_sync_width: u32, // offset=40
    pub h_active_low: u32, // offset=44
    pub v_back_porch: u32, // offset=48
    pub v_front_porch: u32, // offset=52
    pub v_sync_width: u32, // offset=56
    pub v_active_low: u32, // offset=60
    pub h_skew: u32, // offset=64
    pub refresh_rate: u32, // offset=68
    pub pixel_clk_khz: u32, // offset=72
    pub bpp: u32, // offset=76
    pub interlace: bool, // offset=80
    _pad_0: [u8; 7],
    pub comp_info: msm_compression_info, // offset=88
}
unsafe impl Sync for hdmi_panel_info {}
const _: [(); 776] = [(); core::mem::size_of::<hdmi_panel_info>()];
const _: [(); 8] = [(); core::mem::align_of::<hdmi_panel_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdmi_panel_info, htotal)];
const _: [(); 4] = [(); core::mem::offset_of!(hdmi_panel_info, vtotal)];
const _: [(); 8] = [(); core::mem::offset_of!(hdmi_panel_info, h_active)];
const _: [(); 12] = [(); core::mem::offset_of!(hdmi_panel_info, v_active)];
const _: [(); 16] = [(); core::mem::offset_of!(hdmi_panel_info, h_start)];
const _: [(); 20] = [(); core::mem::offset_of!(hdmi_panel_info, h_end)];
const _: [(); 24] = [(); core::mem::offset_of!(hdmi_panel_info, v_start)];
const _: [(); 28] = [(); core::mem::offset_of!(hdmi_panel_info, v_end)];
const _: [(); 32] = [(); core::mem::offset_of!(hdmi_panel_info, h_back_porch)];
const _: [(); 36] = [(); core::mem::offset_of!(hdmi_panel_info, h_front_porch)];
const _: [(); 40] = [(); core::mem::offset_of!(hdmi_panel_info, h_sync_width)];
const _: [(); 44] = [(); core::mem::offset_of!(hdmi_panel_info, h_active_low)];
const _: [(); 48] = [(); core::mem::offset_of!(hdmi_panel_info, v_back_porch)];
const _: [(); 52] = [(); core::mem::offset_of!(hdmi_panel_info, v_front_porch)];
const _: [(); 56] = [(); core::mem::offset_of!(hdmi_panel_info, v_sync_width)];
const _: [(); 60] = [(); core::mem::offset_of!(hdmi_panel_info, v_active_low)];
const _: [(); 64] = [(); core::mem::offset_of!(hdmi_panel_info, h_skew)];
const _: [(); 68] = [(); core::mem::offset_of!(hdmi_panel_info, refresh_rate)];
const _: [(); 72] = [(); core::mem::offset_of!(hdmi_panel_info, pixel_clk_khz)];
const _: [(); 76] = [(); core::mem::offset_of!(hdmi_panel_info, bpp)];
const _: [(); 80] = [(); core::mem::offset_of!(hdmi_panel_info, interlace)];
const _: [(); 88] = [(); core::mem::offset_of!(hdmi_panel_info, comp_info)];

// module-local | clang sizeof=944 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hdmi_panel_private {
    pub is_hdmi_mode: bool, // offset=0
    _pad_0: [u8; 7],
    pub dev: *mut device, // offset=8
    pub hdmi_panel: hdmi_panel, // offset=16
    pub io_data: *mut hdmi_io_data, // offset=920
    pub hdr_state: u32, // offset=928
    _pad_1: [u8; 4],
    pub connector: *mut drm_connector, // offset=936
}
unsafe impl Sync for hdmi_panel_private {}
const _: [(); 944] = [(); core::mem::size_of::<hdmi_panel_private>()];
const _: [(); 8] = [(); core::mem::align_of::<hdmi_panel_private>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdmi_panel_private, is_hdmi_mode)];
const _: [(); 8] = [(); core::mem::offset_of!(hdmi_panel_private, dev)];
const _: [(); 16] = [(); core::mem::offset_of!(hdmi_panel_private, hdmi_panel)];
const _: [(); 920] = [(); core::mem::offset_of!(hdmi_panel_private, io_data)];
const _: [(); 928] = [(); core::mem::offset_of!(hdmi_panel_private, hdr_state)];
const _: [(); 936] = [(); core::mem::offset_of!(hdmi_panel_private, connector)];

// module-local | clang sizeof=544 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hdmi_parser {
    pub pdev: *mut platform_device, // offset=0
    pub msm_hdcp_dev: *mut device, // offset=8
    pub mp: [dss_module_power; 6], // offset=16
    pub clk_info: hdmi_clk_info, // offset=304
    pub pinctrl: hdmi_pinctrl, // offset=384
    pub io: hdmi_io, // offset=432
    pub max_pclk_khz: u32, // offset=448
    pub alternate_pll: bool, // offset=452
    _pad_0: [u8; 3],
    pub display_type: *const u8, // offset=456
    pub non_pluggable: bool, // offset=464
    _pad_1: [u8; 3],
    pub display_topology: u32, // offset=468
    pub skip_ddc: bool, // offset=472
    _pad_2: [u8; 3],
    pub num_of_modes: u32, // offset=476
    pub phy_version: i32, // offset=480
    pub ddc_clk_gpio: i32, // offset=484
    pub ddc_data_gpio: i32, // offset=488
    pub hpd_gpio: i32, // offset=492
    pub mux_en_gpio: i32, // offset=496
    pub mux_sel_gpio: i32, // offset=500
    pub hpd5v_gpio: i32, // offset=504
    pub mux_lpm_gpio: i32, // offset=508
    pub parse: Option<unsafe extern "C" fn(*mut hdmi_parser) -> i32>, // offset=512
    pub get_io: Option<unsafe extern "C" fn(*mut hdmi_parser, *mut u8) -> *mut hdmi_io_data>, // offset=520
    pub get_io_buf: Option<unsafe extern "C" fn(*mut hdmi_parser, *mut u8)>, // offset=528
    pub clear_io_buf: Option<unsafe extern "C" fn(*mut hdmi_parser)>, // offset=536
}
unsafe impl Sync for hdmi_parser {}
const _: [(); 544] = [(); core::mem::size_of::<hdmi_parser>()];
const _: [(); 8] = [(); core::mem::align_of::<hdmi_parser>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdmi_parser, pdev)];
const _: [(); 8] = [(); core::mem::offset_of!(hdmi_parser, msm_hdcp_dev)];
const _: [(); 16] = [(); core::mem::offset_of!(hdmi_parser, mp)];
const _: [(); 304] = [(); core::mem::offset_of!(hdmi_parser, clk_info)];
const _: [(); 384] = [(); core::mem::offset_of!(hdmi_parser, pinctrl)];
const _: [(); 432] = [(); core::mem::offset_of!(hdmi_parser, io)];
const _: [(); 448] = [(); core::mem::offset_of!(hdmi_parser, max_pclk_khz)];
const _: [(); 452] = [(); core::mem::offset_of!(hdmi_parser, alternate_pll)];
const _: [(); 456] = [(); core::mem::offset_of!(hdmi_parser, display_type)];
const _: [(); 464] = [(); core::mem::offset_of!(hdmi_parser, non_pluggable)];
const _: [(); 468] = [(); core::mem::offset_of!(hdmi_parser, display_topology)];
const _: [(); 472] = [(); core::mem::offset_of!(hdmi_parser, skip_ddc)];
const _: [(); 476] = [(); core::mem::offset_of!(hdmi_parser, num_of_modes)];
const _: [(); 480] = [(); core::mem::offset_of!(hdmi_parser, phy_version)];
const _: [(); 484] = [(); core::mem::offset_of!(hdmi_parser, ddc_clk_gpio)];
const _: [(); 488] = [(); core::mem::offset_of!(hdmi_parser, ddc_data_gpio)];
const _: [(); 492] = [(); core::mem::offset_of!(hdmi_parser, hpd_gpio)];
const _: [(); 496] = [(); core::mem::offset_of!(hdmi_parser, mux_en_gpio)];
const _: [(); 500] = [(); core::mem::offset_of!(hdmi_parser, mux_sel_gpio)];
const _: [(); 504] = [(); core::mem::offset_of!(hdmi_parser, hpd5v_gpio)];
const _: [(); 508] = [(); core::mem::offset_of!(hdmi_parser, mux_lpm_gpio)];
const _: [(); 512] = [(); core::mem::offset_of!(hdmi_parser, parse)];
const _: [(); 520] = [(); core::mem::offset_of!(hdmi_parser, get_io)];
const _: [(); 528] = [(); core::mem::offset_of!(hdmi_parser, get_io_buf)];
const _: [(); 536] = [(); core::mem::offset_of!(hdmi_parser, clear_io_buf)];

// module-local | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hdmi_phy {
    pub version: u32, // offset=0
    pub tmds_clk: u32, // offset=4
    pub parser: *mut hdmi_parser, // offset=8
    pub io_data: *mut hdmi_io_data, // offset=16
    pub init: Option<unsafe extern "C" fn(*mut hdmi_phy) -> i32>, // offset=24
    pub config: Option<unsafe extern "C" fn(*mut hdmi_phy, u32) -> i32>, // offset=32
    pub pre_enable: Option<unsafe extern "C" fn(*mut hdmi_phy) -> i32>, // offset=40
    pub enable: Option<unsafe extern "C" fn(*mut hdmi_phy) -> i32>, // offset=48
    pub pre_disable: Option<unsafe extern "C" fn(*mut hdmi_phy) -> i32>, // offset=56
    pub disable: Option<unsafe extern "C" fn(*mut hdmi_phy) -> i32>, // offset=64
}
unsafe impl Sync for hdmi_phy {}
const _: [(); 72] = [(); core::mem::size_of::<hdmi_phy>()];
const _: [(); 8] = [(); core::mem::align_of::<hdmi_phy>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdmi_phy, version)];
const _: [(); 4] = [(); core::mem::offset_of!(hdmi_phy, tmds_clk)];
const _: [(); 8] = [(); core::mem::offset_of!(hdmi_phy, parser)];
const _: [(); 16] = [(); core::mem::offset_of!(hdmi_phy, io_data)];
const _: [(); 24] = [(); core::mem::offset_of!(hdmi_phy, init)];
const _: [(); 32] = [(); core::mem::offset_of!(hdmi_phy, config)];
const _: [(); 40] = [(); core::mem::offset_of!(hdmi_phy, pre_enable)];
const _: [(); 48] = [(); core::mem::offset_of!(hdmi_phy, enable)];
const _: [(); 56] = [(); core::mem::offset_of!(hdmi_phy, pre_disable)];
const _: [(); 64] = [(); core::mem::offset_of!(hdmi_phy, disable)];

// module-local | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hdmi_phy_verspec_info {
    pub version: i32, // offset=0
}
unsafe impl Sync for hdmi_phy_verspec_info {}
const _: [(); 4] = [(); core::mem::size_of::<hdmi_phy_verspec_info>()];
const _: [(); 4] = [(); core::mem::align_of::<hdmi_phy_verspec_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdmi_phy_verspec_info, version)];

// module-local | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hdmi_pinctrl {
    pub pin: *mut pinctrl, // offset=0
    pub state_active: *mut pinctrl_state, // offset=8
    pub state_hpd_active: *mut pinctrl_state, // offset=16
    pub state_hpd_tlmm: *mut pinctrl_state, // offset=24
    pub state_hpd_ctrl: *mut pinctrl_state, // offset=32
    pub state_suspend: *mut pinctrl_state, // offset=40
}
unsafe impl Sync for hdmi_pinctrl {}
const _: [(); 48] = [(); core::mem::size_of::<hdmi_pinctrl>()];
const _: [(); 8] = [(); core::mem::align_of::<hdmi_pinctrl>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdmi_pinctrl, pin)];
const _: [(); 8] = [(); core::mem::offset_of!(hdmi_pinctrl, state_active)];
const _: [(); 16] = [(); core::mem::offset_of!(hdmi_pinctrl, state_hpd_active)];
const _: [(); 24] = [(); core::mem::offset_of!(hdmi_pinctrl, state_hpd_tlmm)];
const _: [(); 32] = [(); core::mem::offset_of!(hdmi_pinctrl, state_hpd_ctrl)];
const _: [(); 40] = [(); core::mem::offset_of!(hdmi_pinctrl, state_suspend)];

// module-local | clang sizeof=232 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hdmi_pll {
    pub revision: u32, // offset=0
    _pad_0: [u8; 4],
    pub mpll: *mut core::ffi::c_void, // offset=8
    pub clk_factor: i32, // offset=16
    _pad_1: [u8; 4],
    pub vco_rate: u64, // offset=24
    pub index: u32, // offset=32
    _pad_2: [u8; 4],
    pub clk_data: *mut clk_onecell_data, // offset=40
    pub pll_clks: [hdmi_pll_vco_clk; 1], // offset=48
    pub name: *const u8, // offset=168
    pub pdev: *mut platform_device, // offset=176
    pub fops: *const hdmi_pll_fops, // offset=184
    pub parser: *mut hdmi_parser, // offset=192
    pub io_data: *mut hdmi_io_data, // offset=200
    pub config: Option<unsafe extern "C" fn(*mut hdmi_pll, u32, u32) -> i32>, // offset=208
    pub prepare: Option<unsafe extern "C" fn(*mut hdmi_pll) -> i32>, // offset=216
    pub unprepare: Option<unsafe extern "C" fn(*mut hdmi_pll) -> i32>, // offset=224
}
unsafe impl Sync for hdmi_pll {}
const _: [(); 232] = [(); core::mem::size_of::<hdmi_pll>()];
const _: [(); 8] = [(); core::mem::align_of::<hdmi_pll>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdmi_pll, revision)];
const _: [(); 8] = [(); core::mem::offset_of!(hdmi_pll, mpll)];
const _: [(); 16] = [(); core::mem::offset_of!(hdmi_pll, clk_factor)];
const _: [(); 24] = [(); core::mem::offset_of!(hdmi_pll, vco_rate)];
const _: [(); 32] = [(); core::mem::offset_of!(hdmi_pll, index)];
const _: [(); 40] = [(); core::mem::offset_of!(hdmi_pll, clk_data)];
const _: [(); 48] = [(); core::mem::offset_of!(hdmi_pll, pll_clks)];
const _: [(); 168] = [(); core::mem::offset_of!(hdmi_pll, name)];
const _: [(); 176] = [(); core::mem::offset_of!(hdmi_pll, pdev)];
const _: [(); 184] = [(); core::mem::offset_of!(hdmi_pll, fops)];
const _: [(); 192] = [(); core::mem::offset_of!(hdmi_pll, parser)];
const _: [(); 200] = [(); core::mem::offset_of!(hdmi_pll, io_data)];
const _: [(); 208] = [(); core::mem::offset_of!(hdmi_pll, config)];
const _: [(); 216] = [(); core::mem::offset_of!(hdmi_pll, prepare)];
const _: [(); 224] = [(); core::mem::offset_of!(hdmi_pll, unprepare)];

// module-local | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hdmi_pll_fops { _opaque: [u8; 0] }
unsafe impl Sync for hdmi_pll_fops {}

// module-local | clang sizeof=40 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hdmi_pll_snps_mpll {
    pub vco_freq: u32, // offset=0
    pub rxvcosel: u32, // offset=4
    pub tx_clk_div: u32, // offset=8
    pub cp_int_holder: u32, // offset=12
    pub cp_prop_holder: u32, // offset=16
    pub quotient: u32, // offset=20
    pub remainder: u32, // offset=24
    pub multiplier: u32, // offset=28
    pub denominator: u32, // offset=32
    pub clk_pat: u32, // offset=36
}
unsafe impl Sync for hdmi_pll_snps_mpll {}
const _: [(); 40] = [(); core::mem::size_of::<hdmi_pll_snps_mpll>()];
const _: [(); 4] = [(); core::mem::align_of::<hdmi_pll_snps_mpll>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdmi_pll_snps_mpll, vco_freq)];
const _: [(); 4] = [(); core::mem::offset_of!(hdmi_pll_snps_mpll, rxvcosel)];
const _: [(); 8] = [(); core::mem::offset_of!(hdmi_pll_snps_mpll, tx_clk_div)];
const _: [(); 12] = [(); core::mem::offset_of!(hdmi_pll_snps_mpll, cp_int_holder)];
const _: [(); 16] = [(); core::mem::offset_of!(hdmi_pll_snps_mpll, cp_prop_holder)];
const _: [(); 20] = [(); core::mem::offset_of!(hdmi_pll_snps_mpll, quotient)];
const _: [(); 24] = [(); core::mem::offset_of!(hdmi_pll_snps_mpll, remainder)];
const _: [(); 28] = [(); core::mem::offset_of!(hdmi_pll_snps_mpll, multiplier)];
const _: [(); 32] = [(); core::mem::offset_of!(hdmi_pll_snps_mpll, denominator)];
const _: [(); 36] = [(); core::mem::offset_of!(hdmi_pll_snps_mpll, clk_pat)];

// module-local | clang sizeof=44 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hdmi_pll_snps_mpll_wrapper {
    pub clk: u32, // offset=0
    pub mpll: hdmi_pll_snps_mpll, // offset=4
}
unsafe impl Sync for hdmi_pll_snps_mpll_wrapper {}
const _: [(); 44] = [(); core::mem::size_of::<hdmi_pll_snps_mpll_wrapper>()];
const _: [(); 4] = [(); core::mem::align_of::<hdmi_pll_snps_mpll_wrapper>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdmi_pll_snps_mpll_wrapper, clk)];
const _: [(); 4] = [(); core::mem::offset_of!(hdmi_pll_snps_mpll_wrapper, mpll)];

// module-local | clang sizeof=120 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hdmi_pll_vco_clk {
    pub r#priv: *mut core::ffi::c_void, // offset=0
    pub hw: clk_hw, // offset=8
    pub init_data: clk_init_data, // offset=32
    pub name: [u8; 32], // offset=88
}
unsafe impl Sync for hdmi_pll_vco_clk {}
const _: [(); 120] = [(); core::mem::size_of::<hdmi_pll_vco_clk>()];
const _: [(); 8] = [(); core::mem::align_of::<hdmi_pll_vco_clk>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdmi_pll_vco_clk, r#priv)];
const _: [(); 8] = [(); core::mem::offset_of!(hdmi_pll_vco_clk, hw)];
const _: [(); 32] = [(); core::mem::offset_of!(hdmi_pll_vco_clk, init_data)];
const _: [(); 88] = [(); core::mem::offset_of!(hdmi_pll_vco_clk, name)];

// module-local | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hdmi_pll_verspec_info {
    pub revision: u32, // offset=0
}
unsafe impl Sync for hdmi_pll_verspec_info {}
const _: [(); 4] = [(); core::mem::size_of::<hdmi_pll_verspec_info>()];
const _: [(); 4] = [(); core::mem::align_of::<hdmi_pll_verspec_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdmi_pll_verspec_info, revision)];

// module-local | clang sizeof=104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hdmi_power {
    pub drm_dev: *mut drm_device, // offset=0
    pub phandle: *mut sde_power_handle, // offset=8
    pub hdmi_phy_gdsc: *mut regulator, // offset=16
    pub init: Option<unsafe extern "C" fn(*mut hdmi_power) -> i32>, // offset=24
    pub deinit: Option<unsafe extern "C" fn(*mut hdmi_power) -> i32>, // offset=32
    pub clk_enable: Option<unsafe extern "C" fn(*mut hdmi_power, u32, bool) -> i32>, // offset=40
    pub clk_status: Option<unsafe extern "C" fn(*mut hdmi_power, u32) -> bool>, // offset=48
    pub set_pixel_clk_parent: Option<unsafe extern "C" fn(*mut hdmi_power) -> i32>, // offset=56
    pub park_clocks: Option<unsafe extern "C" fn(*mut hdmi_power) -> i32>, // offset=64
    pub clk_get_rate: Option<unsafe extern "C" fn(*mut hdmi_power, *mut u8) -> u64>, // offset=72
    pub power_client_init: Option<unsafe extern "C" fn(*mut hdmi_power, *mut sde_power_handle, *mut drm_device) -> i32>, // offset=80
    pub power_client_deinit: Option<unsafe extern "C" fn(*mut hdmi_power)>, // offset=88
    pub power_mmrm_init: Option<unsafe extern "C" fn(*mut hdmi_power, *mut sde_power_handle, *mut core::ffi::c_void, Option<unsafe extern "C" fn(*mut mmrm_client_notifier_data) -> i32>) -> i32>, // offset=96
}
unsafe impl Sync for hdmi_power {}
const _: [(); 104] = [(); core::mem::size_of::<hdmi_power>()];
const _: [(); 8] = [(); core::mem::align_of::<hdmi_power>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdmi_power, drm_dev)];
const _: [(); 8] = [(); core::mem::offset_of!(hdmi_power, phandle)];
const _: [(); 16] = [(); core::mem::offset_of!(hdmi_power, hdmi_phy_gdsc)];
const _: [(); 24] = [(); core::mem::offset_of!(hdmi_power, init)];
const _: [(); 32] = [(); core::mem::offset_of!(hdmi_power, deinit)];
const _: [(); 40] = [(); core::mem::offset_of!(hdmi_power, clk_enable)];
const _: [(); 48] = [(); core::mem::offset_of!(hdmi_power, clk_status)];
const _: [(); 56] = [(); core::mem::offset_of!(hdmi_power, set_pixel_clk_parent)];
const _: [(); 64] = [(); core::mem::offset_of!(hdmi_power, park_clocks)];
const _: [(); 72] = [(); core::mem::offset_of!(hdmi_power, clk_get_rate)];
const _: [(); 80] = [(); core::mem::offset_of!(hdmi_power, power_client_init)];
const _: [(); 88] = [(); core::mem::offset_of!(hdmi_power, power_client_deinit)];
const _: [(); 96] = [(); core::mem::offset_of!(hdmi_power, power_mmrm_init)];

// module-local | clang sizeof=160 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hdmi_power_private {
    pub parser: *mut hdmi_parser, // offset=0
    pub pll: *mut hdmi_pll, // offset=8
    pub pdev: *mut platform_device, // offset=16
    pub pixel_clk_rcg: *mut clk, // offset=24
    pub pixel_parent: *mut clk, // offset=32
    pub xo_clk: *mut clk, // offset=40
    pub hdmi_power: hdmi_power, // offset=48
    pub core_clks_on: bool, // offset=152
    pub pclk_clks_on: bool, // offset=153
    pub pclk_clks_parked: bool, // offset=154
    _pad_0: [u8; 5],
}
unsafe impl Sync for hdmi_power_private {}
const _: [(); 160] = [(); core::mem::size_of::<hdmi_power_private>()];
const _: [(); 8] = [(); core::mem::align_of::<hdmi_power_private>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdmi_power_private, parser)];
const _: [(); 8] = [(); core::mem::offset_of!(hdmi_power_private, pll)];
const _: [(); 16] = [(); core::mem::offset_of!(hdmi_power_private, pdev)];
const _: [(); 24] = [(); core::mem::offset_of!(hdmi_power_private, pixel_clk_rcg)];
const _: [(); 32] = [(); core::mem::offset_of!(hdmi_power_private, pixel_parent)];
const _: [(); 40] = [(); core::mem::offset_of!(hdmi_power_private, xo_clk)];
const _: [(); 48] = [(); core::mem::offset_of!(hdmi_power_private, hdmi_power)];
const _: [(); 152] = [(); core::mem::offset_of!(hdmi_power_private, core_clks_on)];
const _: [(); 153] = [(); core::mem::offset_of!(hdmi_power_private, pclk_clks_on)];
const _: [(); 154] = [(); core::mem::offset_of!(hdmi_power_private, pclk_clks_parked)];

// kernel-abi | clang sizeof=36 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct hdmi_spd_infoframe {
    _pad_0: [u8; 36],
}
unsafe impl Sync for hdmi_spd_infoframe {}
const _: [(); 36] = [(); core::mem::size_of::<hdmi_spd_infoframe>()];
const _: [(); 4] = [(); core::mem::align_of::<hdmi_spd_infoframe>()];

// kernel-abi | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hdmi_vendor_infoframe {
    _pad_0: [u8; 12],
    pub vic: u8, // offset=12
    _pad_1: [u8; 3],
    pub s3d_struct: i32, // offset=16
    _pad_2: [u8; 4],
}
unsafe impl Sync for hdmi_vendor_infoframe {}
const _: [(); 24] = [(); core::mem::size_of::<hdmi_vendor_infoframe>()];
const _: [(); 4] = [(); core::mem::align_of::<hdmi_vendor_infoframe>()];
const _: [(); 12] = [(); core::mem::offset_of!(hdmi_vendor_infoframe, vic)];
const _: [(); 16] = [(); core::mem::offset_of!(hdmi_vendor_infoframe, s3d_struct)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hw_vsync_info {
    pub config_fps: u32, // offset=0
    _pad_0: [u8; 4],
    pub timestamp: i64, // offset=8
    pub real_vsync_period_ns: u64, // offset=16
}
unsafe impl Sync for hw_vsync_info {}
const _: [(); 24] = [(); core::mem::size_of::<hw_vsync_info>()];
const _: [(); 8] = [(); core::mem::align_of::<hw_vsync_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(hw_vsync_info, config_fps)];
const _: [(); 8] = [(); core::mem::offset_of!(hw_vsync_info, timestamp)];
const _: [(); 16] = [(); core::mem::offset_of!(hw_vsync_info, real_vsync_period_ns)];

// kernel-abi | clang sizeof=1128 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct i2c_adapter {
    pub owner: *mut module, // offset=0
    _pad_0: [u8; 8],
    pub algo: *const i2c_algorithm, // offset=16
    _pad_1: [u8; 88],
    pub dev: device, // offset=112
    _pad_2: [u8; 12],
    pub name: [u8; 48], // offset=948
    _pad_3: [u8; 132],
}
unsafe impl Sync for i2c_adapter {}
const _: [(); 1128] = [(); core::mem::size_of::<i2c_adapter>()];
const _: [(); 8] = [(); core::mem::align_of::<i2c_adapter>()];
const _: [(); 0] = [(); core::mem::offset_of!(i2c_adapter, owner)];
const _: [(); 16] = [(); core::mem::offset_of!(i2c_adapter, algo)];
const _: [(); 112] = [(); core::mem::offset_of!(i2c_adapter, dev)];
const _: [(); 948] = [(); core::mem::offset_of!(i2c_adapter, name)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct i2c_algorithm {
    pub master_xfer: Option<unsafe extern "C" fn(*mut i2c_adapter, *mut i2c_msg, i32) -> i32>, // offset=0
    _pad_0: [u8; 24],
    pub functionality: Option<unsafe extern "C" fn(*mut i2c_adapter) -> u32>, // offset=32
}
unsafe impl Sync for i2c_algorithm {}
const _: [(); 40] = [(); core::mem::size_of::<i2c_algorithm>()];
const _: [(); 8] = [(); core::mem::align_of::<i2c_algorithm>()];
const _: [(); 0] = [(); core::mem::offset_of!(i2c_algorithm, master_xfer)];
const _: [(); 32] = [(); core::mem::offset_of!(i2c_algorithm, functionality)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct i2c_msg {
    pub addr: u16, // offset=0
    pub flags: u16, // offset=2
    pub len: u16, // offset=4
    _pad_0: [u8; 2],
    pub buf: *mut u8, // offset=8
}
unsafe impl Sync for i2c_msg {}
const _: [(); 16] = [(); core::mem::size_of::<i2c_msg>()];
const _: [(); 8] = [(); core::mem::align_of::<i2c_msg>()];
const _: [(); 0] = [(); core::mem::offset_of!(i2c_msg, addr)];
const _: [(); 2] = [(); core::mem::offset_of!(i2c_msg, flags)];
const _: [(); 4] = [(); core::mem::offset_of!(i2c_msg, len)];
const _: [(); 8] = [(); core::mem::offset_of!(i2c_msg, buf)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct icc_path { _opaque: [u8; 0] }
unsafe impl Sync for icc_path {}

// kernel-abi | clang sizeof=560 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct inode {
    _pad_0: [u8; 560],
}
unsafe impl Sync for inode {}
const _: [(); 560] = [(); core::mem::size_of::<inode>()];
const _: [(); 8] = [(); core::mem::align_of::<inode>()];

// kernel-abi | clang sizeof=112 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct iommu_domain {
    _pad_0: [u8; 4],
    pub cookie_type: u32, // offset=4
    _pad_1: [u8; 104],
}
unsafe impl Sync for iommu_domain {}
const _: [(); 112] = [(); core::mem::size_of::<iommu_domain>()];
const _: [(); 8] = [(); core::mem::align_of::<iommu_domain>()];
const _: [(); 4] = [(); core::mem::offset_of!(iommu_domain, cookie_type)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct iosys_map {
    pub vaddr: *mut core::ffi::c_void, // offset=0
    pub is_iomem: bool, // offset=8
    _pad_0: [u8; 7],
}
unsafe impl Sync for iosys_map {}
const _: [(); 16] = [(); core::mem::size_of::<iosys_map>()];
const _: [(); 8] = [(); core::mem::align_of::<iosys_map>()];
const _: [(); 0] = [(); core::mem::offset_of!(iosys_map, vaddr)];
const _: [(); 8] = [(); core::mem::offset_of!(iosys_map, is_iomem)];

// kernel-abi | clang sizeof=512 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct irq_desc {
    _pad_0: [u8; 132],
    pub core_internal_state__do_not_mess_with_it: u32, // offset=132
    _pad_1: [u8; 376],
}
unsafe impl Sync for irq_desc {}
const _: [(); 512] = [(); core::mem::size_of::<irq_desc>()];
const _: [(); 64] = [(); core::mem::align_of::<irq_desc>()];
const _: [(); 132] = [(); core::mem::offset_of!(irq_desc, core_internal_state__do_not_mess_with_it)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kernel_param {
    pub name: *const u8, // offset=0
    pub r#mod: *mut module, // offset=8
    pub ops: *const kernel_param_ops, // offset=16
    pub perm: u16, // offset=24
    pub level: i8, // offset=26
    pub flags: u8, // offset=27
    _pad_0: [u8; 4],
    pub arg: *mut core::ffi::c_void, // offset=32
}
unsafe impl Sync for kernel_param {}
impl kernel_param {
    #[inline(always)]
    pub const unsafe fn __fld_ptr_str(this: *mut Self) -> *mut *const kparam_string {
        (this as *mut u8).add(32) as *mut *const kparam_string
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_str(this: *const Self) -> *const kparam_string {
        core::ptr::read_unaligned((this as *const u8).add(32) as *const *const kparam_string)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_str(this: *mut Self, __val: *const kparam_string) {
        core::ptr::write_unaligned((this as *mut u8).add(32) as *mut *const kparam_string, __val);
    }
}
const _: [(); 40] = [(); core::mem::size_of::<kernel_param>()];
const _: [(); 8] = [(); core::mem::align_of::<kernel_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(kernel_param, name)];
const _: [(); 8] = [(); core::mem::offset_of!(kernel_param, r#mod)];
const _: [(); 16] = [(); core::mem::offset_of!(kernel_param, ops)];
const _: [(); 24] = [(); core::mem::offset_of!(kernel_param, perm)];
const _: [(); 26] = [(); core::mem::offset_of!(kernel_param, level)];
const _: [(); 27] = [(); core::mem::offset_of!(kernel_param, flags)];
const _: [(); 32] = [(); core::mem::offset_of!(kernel_param, arg)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct kernel_param_ops {
    _pad_0: [u8; 32],
}
unsafe impl Sync for kernel_param_ops {}
const _: [(); 32] = [(); core::mem::size_of::<kernel_param_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<kernel_param_ops>()];

// kernel-abi | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kmalloc_token_t {
    _empty: [u8; 0],
}
unsafe impl Sync for kmalloc_token_t {}
const _: [(); 0] = [(); core::mem::size_of::<kmalloc_token_t>()];
const _: [(); 1] = [(); core::mem::align_of::<kmalloc_token_t>()];

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kobject {
    pub name: *const u8, // offset=0
    _pad_0: [u8; 56],
}
unsafe impl Sync for kobject {}
const _: [(); 64] = [(); core::mem::size_of::<kobject>()];
const _: [(); 8] = [(); core::mem::align_of::<kobject>()];
const _: [(); 0] = [(); core::mem::offset_of!(kobject, name)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kparam_string {
    pub maxlen: u32, // offset=0
    _pad_0: [u8; 4],
    pub string: *mut u8, // offset=8
}
unsafe impl Sync for kparam_string {}
const _: [(); 16] = [(); core::mem::size_of::<kparam_string>()];
const _: [(); 8] = [(); core::mem::align_of::<kparam_string>()];
const _: [(); 0] = [(); core::mem::offset_of!(kparam_string, maxlen)];
const _: [(); 8] = [(); core::mem::offset_of!(kparam_string, string)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct kref {
    _pad_0: [u8; 4],
}
unsafe impl Sync for kref {}
const _: [(); 4] = [(); core::mem::size_of::<kref>()];
const _: [(); 4] = [(); core::mem::align_of::<kref>()];

// kernel-abi | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kthread_delayed_work {
    pub work: kthread_work, // offset=0
    pub timer: timer_list, // offset=40
}
unsafe impl Sync for kthread_delayed_work {}
const _: [(); 80] = [(); core::mem::size_of::<kthread_delayed_work>()];
const _: [(); 8] = [(); core::mem::align_of::<kthread_delayed_work>()];
const _: [(); 0] = [(); core::mem::offset_of!(kthread_delayed_work, work)];
const _: [(); 40] = [(); core::mem::offset_of!(kthread_delayed_work, timer)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kthread_work {
    pub node: list_head, // offset=0
    pub func: Option<unsafe extern "C" fn(*mut kthread_work)>, // offset=16
    _pad_0: [u8; 16],
}
unsafe impl Sync for kthread_work {}
const _: [(); 40] = [(); core::mem::size_of::<kthread_work>()];
const _: [(); 8] = [(); core::mem::align_of::<kthread_work>()];
const _: [(); 0] = [(); core::mem::offset_of!(kthread_work, node)];
const _: [(); 16] = [(); core::mem::offset_of!(kthread_work, func)];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kthread_worker {
    _pad_0: [u8; 40],
    pub task: *mut task_struct, // offset=40
    _pad_1: [u8; 8],
}
unsafe impl Sync for kthread_worker {}
const _: [(); 56] = [(); core::mem::size_of::<kthread_worker>()];
const _: [(); 8] = [(); core::mem::align_of::<kthread_worker>()];
const _: [(); 40] = [(); core::mem::offset_of!(kthread_worker, task)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct lhbm_setting {
    pub lhbm_value: i32, // offset=0
    _pad_0: [u8; 4],
    pub link: list_head, // offset=8
}
unsafe impl Sync for lhbm_setting {}
const _: [(); 24] = [(); core::mem::size_of::<lhbm_setting>()];
const _: [(); 8] = [(); core::mem::align_of::<lhbm_setting>()];
const _: [(); 0] = [(); core::mem::offset_of!(lhbm_setting, lhbm_value)];
const _: [(); 8] = [(); core::mem::offset_of!(lhbm_setting, link)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct list_head {
    pub next: *mut list_head, // offset=0
    pub prev: *mut list_head, // offset=8
}
unsafe impl Sync for list_head {}
const _: [(); 16] = [(); core::mem::size_of::<list_head>()];
const _: [(); 8] = [(); core::mem::align_of::<list_head>()];
const _: [(); 0] = [(); core::mem::offset_of!(list_head, next)];
const _: [(); 8] = [(); core::mem::offset_of!(list_head, prev)];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct llist_node {
    _pad_0: [u8; 8],
}
unsafe impl Sync for llist_node {}
const _: [(); 8] = [(); core::mem::size_of::<llist_node>()];
const _: [(); 8] = [(); core::mem::align_of::<llist_node>()];

// kernel-abi | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct lock_class_key {
    _empty: [u8; 0],
}
unsafe impl Sync for lock_class_key {}
const _: [(); 0] = [(); core::mem::size_of::<lock_class_key>()];
const _: [(); 1] = [(); core::mem::align_of::<lock_class_key>()];

// module-local | clang sizeof=768 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mi_dsi_panel_cfg {
    pub dsi_panel: *mut dsi_panel, // offset=0
    pub mi_panel_id: u64, // offset=8
    pub is_tddi_flag: bool, // offset=16
    pub tddi_gesture_flag: bool, // offset=17
    pub tddi_rails_kept: bool, // offset=18
    pub panel_dead_flag: bool, // offset=19
    pub feature_val: [i32; 36], // offset=20
    pub esd_err_irq_gpio: i32, // offset=164
    pub esd_err_irq: i32, // offset=168
    pub esd_err_irq_flags: i32, // offset=172
    pub esd_err_enabled: bool, // offset=176
    pub panel_build_id_read_needed: bool, // offset=177
    _pad_0: [u8; 2],
    pub last_bl_level: u32, // offset=180
    pub last_no_zero_bl_level: u32, // offset=184
    pub brightness_clone: atomic_t, // offset=188
    pub max_brightness_clone: u32, // offset=192
    pub doze_brightness: u32, // offset=196
    pub last_doze_brightness: u32, // offset=200
    pub fullscreen_aod_status: u32, // offset=204
    pub doze_lock: mutex, // offset=208
    pub disp_wakelock: *mut wakeup_source, // offset=232
    pub doze_hbm_dbv_level: i32, // offset=240
    pub doze_lbm_dbv_level: i32, // offset=244
    pub aod_status: bool, // offset=248
    pub sf_set_doze_brightness: bool, // offset=249
    pub ddic_round_corner_enabled: bool, // offset=250
    pub dc_feature_enable: bool, // offset=251
    pub dc_update_flag: bool, // offset=252
    _pad_1: [u8; 3],
    pub dc_type: u32, // offset=256
    pub dc_threshold: u32, // offset=260
    pub dc_cfg: dc_lut_cfg, // offset=264
    _pad_2: [u8; 3],
    pub real_dc_state: u32, // offset=568
    pub real_dbi_state: i32, // offset=572
    pub flatmode_default_on_enabled: bool, // offset=576
    pub flat_sync_te: bool, // offset=577
    pub flat_update_flag: bool, // offset=578
    _pad_3: [u8; 1],
    pub flat_cfg: flat_mode_cfg, // offset=580
    pub is_peak_hdr: bool, // offset=596
    pub gamma_rgb_param: [u8; 6], // offset=597
    pub read_gamma_success: bool, // offset=603
    pub last_refresh_rate: u32, // offset=604
    pub last_fps_mode: u32, // offset=608
    pub panel_on_dimming_delay: u32, // offset=612
    pub dimming_state: u32, // offset=616
    pub disable_ic_dimming: bool, // offset=620
    _pad_4: [u8; 3],
    pub ic_dimming_by_feature: u32, // offset=624
    pub panel_state: i32, // offset=628
    pub panel_batch_number: u8, // offset=632
    pub panel_batch_number_read_done: bool, // offset=633
    _pad_5: [u8; 2],
    pub hbm_backlight_threshold: u32, // offset=636
    pub count_hbm_by_backlight: bool, // offset=640
    _pad_6: [u8; 3],
    pub pmic_pwrkey_status: i32, // offset=644
    pub skip_source_type: u32, // offset=648
    pub dbi_bwg_type: u32, // offset=652
    pub aod_enter_flags: bool, // offset=656
    pub aod_exit_flags: bool, // offset=657
    pub mafr_enable_flag_: bool, // offset=658
    pub last_mafr_enable_flag_: bool, // offset=659
    pub surface_view_roi: dsi_rect, // offset=660
    pub last_surface_view_roi: dsi_rect, // offset=668
    pub mafr_debug_switch: bool, // offset=676
    pub mafr_debug_feature_enable: bool, // offset=677
    _pad_7: [u8; 2],
    pub first_mafr_framerate: u32, // offset=680
    pub second_mafr_framerate: u32, // offset=684
    pub third_mafr_framerate: u32, // offset=688
    _pad_8: [u8; 4],
    pub timestamp_panelon: u64, // offset=696
    pub timestamp_backlight_zero: u64, // offset=704
    pub whether_backlight_zero: bool, // offset=712
    pub local_hbm_enabled: bool, // offset=713
    _pad_9: [u8; 2],
    pub lhbm_ui_ready_delay_frame: u32, // offset=716
    pub lhbm_lbl_mode_threshold: u32, // offset=720
    pub lhbm_hbm_mode_threshold: u32, // offset=724
    pub need_fod_animal_in_normal: bool, // offset=728
    pub aod_to_normal_statue: bool, // offset=729
    pub in_fod_calibration: bool, // offset=730
    pub lhbm_off_sync_te: bool, // offset=731
    pub lhbm_rgb_param: [u8; 18], // offset=732
    pub read_lhbm_gamma_success: bool, // offset=750
    pub demura_switch_enabled: bool, // offset=751
    pub mi_display_gesture_cb: Option<unsafe extern "C" fn()>, // offset=752
    pub fp_unlock_success: bool, // offset=760
    pub o3_dbv_param: [u8; 2], // offset=761
    _pad_10: [u8; 5],
}
unsafe impl Sync for mi_dsi_panel_cfg {}
const _: [(); 768] = [(); core::mem::size_of::<mi_dsi_panel_cfg>()];
const _: [(); 8] = [(); core::mem::align_of::<mi_dsi_panel_cfg>()];
const _: [(); 0] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, dsi_panel)];
const _: [(); 8] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, mi_panel_id)];
const _: [(); 16] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, is_tddi_flag)];
const _: [(); 17] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, tddi_gesture_flag)];
const _: [(); 18] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, tddi_rails_kept)];
const _: [(); 19] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, panel_dead_flag)];
const _: [(); 20] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, feature_val)];
const _: [(); 164] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, esd_err_irq_gpio)];
const _: [(); 168] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, esd_err_irq)];
const _: [(); 172] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, esd_err_irq_flags)];
const _: [(); 176] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, esd_err_enabled)];
const _: [(); 177] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, panel_build_id_read_needed)];
const _: [(); 180] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, last_bl_level)];
const _: [(); 184] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, last_no_zero_bl_level)];
const _: [(); 188] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, brightness_clone)];
const _: [(); 192] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, max_brightness_clone)];
const _: [(); 196] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, doze_brightness)];
const _: [(); 200] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, last_doze_brightness)];
const _: [(); 204] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, fullscreen_aod_status)];
const _: [(); 208] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, doze_lock)];
const _: [(); 232] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, disp_wakelock)];
const _: [(); 240] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, doze_hbm_dbv_level)];
const _: [(); 244] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, doze_lbm_dbv_level)];
const _: [(); 248] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, aod_status)];
const _: [(); 249] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, sf_set_doze_brightness)];
const _: [(); 250] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, ddic_round_corner_enabled)];
const _: [(); 251] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, dc_feature_enable)];
const _: [(); 252] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, dc_update_flag)];
const _: [(); 256] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, dc_type)];
const _: [(); 260] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, dc_threshold)];
const _: [(); 264] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, dc_cfg)];
const _: [(); 568] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, real_dc_state)];
const _: [(); 572] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, real_dbi_state)];
const _: [(); 576] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, flatmode_default_on_enabled)];
const _: [(); 577] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, flat_sync_te)];
const _: [(); 578] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, flat_update_flag)];
const _: [(); 580] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, flat_cfg)];
const _: [(); 596] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, is_peak_hdr)];
const _: [(); 597] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, gamma_rgb_param)];
const _: [(); 603] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, read_gamma_success)];
const _: [(); 604] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, last_refresh_rate)];
const _: [(); 608] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, last_fps_mode)];
const _: [(); 612] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, panel_on_dimming_delay)];
const _: [(); 616] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, dimming_state)];
const _: [(); 620] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, disable_ic_dimming)];
const _: [(); 624] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, ic_dimming_by_feature)];
const _: [(); 628] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, panel_state)];
const _: [(); 632] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, panel_batch_number)];
const _: [(); 633] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, panel_batch_number_read_done)];
const _: [(); 636] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, hbm_backlight_threshold)];
const _: [(); 640] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, count_hbm_by_backlight)];
const _: [(); 644] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, pmic_pwrkey_status)];
const _: [(); 648] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, skip_source_type)];
const _: [(); 652] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, dbi_bwg_type)];
const _: [(); 656] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, aod_enter_flags)];
const _: [(); 657] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, aod_exit_flags)];
const _: [(); 658] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, mafr_enable_flag_)];
const _: [(); 659] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, last_mafr_enable_flag_)];
const _: [(); 660] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, surface_view_roi)];
const _: [(); 668] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, last_surface_view_roi)];
const _: [(); 676] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, mafr_debug_switch)];
const _: [(); 677] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, mafr_debug_feature_enable)];
const _: [(); 680] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, first_mafr_framerate)];
const _: [(); 684] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, second_mafr_framerate)];
const _: [(); 688] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, third_mafr_framerate)];
const _: [(); 696] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, timestamp_panelon)];
const _: [(); 704] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, timestamp_backlight_zero)];
const _: [(); 712] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, whether_backlight_zero)];
const _: [(); 713] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, local_hbm_enabled)];
const _: [(); 716] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, lhbm_ui_ready_delay_frame)];
const _: [(); 720] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, lhbm_lbl_mode_threshold)];
const _: [(); 724] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, lhbm_hbm_mode_threshold)];
const _: [(); 728] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, need_fod_animal_in_normal)];
const _: [(); 729] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, aod_to_normal_statue)];
const _: [(); 730] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, in_fod_calibration)];
const _: [(); 731] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, lhbm_off_sync_te)];
const _: [(); 732] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, lhbm_rgb_param)];
const _: [(); 750] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, read_lhbm_gamma_success)];
const _: [(); 751] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, demura_switch_enabled)];
const _: [(); 752] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, mi_display_gesture_cb)];
const _: [(); 760] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, fp_unlock_success)];
const _: [(); 761] = [(); core::mem::offset_of!(mi_dsi_panel_cfg, o3_dbv_param)];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mi_mode_info {
    pub ddic_mode: u32, // offset=0
    pub timing_refresh_rate: u32, // offset=4
    pub sf_refresh_rate: u32, // offset=8
    pub ddic_min_refresh_rate: u32, // offset=12
}
unsafe impl Sync for mi_mode_info {}
const _: [(); 16] = [(); core::mem::size_of::<mi_mode_info>()];
const _: [(); 4] = [(); core::mem::align_of::<mi_mode_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(mi_mode_info, ddic_mode)];
const _: [(); 4] = [(); core::mem::offset_of!(mi_mode_info, timing_refresh_rate)];
const _: [(); 8] = [(); core::mem::offset_of!(mi_mode_info, sf_refresh_rate)];
const _: [(); 12] = [(); core::mem::offset_of!(mi_mode_info, ddic_min_refresh_rate)];

// module-local | clang sizeof=112 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mi_panel_flatmode_config {
    pub flatmode_check_enabled: bool, // offset=0
    _pad_0: [u8; 7],
    pub offset_cmd: dsi_panel_cmd_set, // offset=8
    pub status_cmd: dsi_panel_cmd_set, // offset=32
    pub offset_end_cmd: dsi_panel_cmd_set, // offset=56
    pub status_cmds_rlen: *mut u32, // offset=80
    pub status_value: *mut u32, // offset=88
    pub return_buf: *mut u8, // offset=96
    pub status_buf: *mut u8, // offset=104
}
unsafe impl Sync for mi_panel_flatmode_config {}
const _: [(); 112] = [(); core::mem::size_of::<mi_panel_flatmode_config>()];
const _: [(); 8] = [(); core::mem::align_of::<mi_panel_flatmode_config>()];
const _: [(); 0] = [(); core::mem::offset_of!(mi_panel_flatmode_config, flatmode_check_enabled)];
const _: [(); 8] = [(); core::mem::offset_of!(mi_panel_flatmode_config, offset_cmd)];
const _: [(); 32] = [(); core::mem::offset_of!(mi_panel_flatmode_config, status_cmd)];
const _: [(); 56] = [(); core::mem::offset_of!(mi_panel_flatmode_config, offset_end_cmd)];
const _: [(); 80] = [(); core::mem::offset_of!(mi_panel_flatmode_config, status_cmds_rlen)];
const _: [(); 88] = [(); core::mem::offset_of!(mi_panel_flatmode_config, status_value)];
const _: [(); 96] = [(); core::mem::offset_of!(mi_panel_flatmode_config, return_buf)];
const _: [(); 104] = [(); core::mem::offset_of!(mi_panel_flatmode_config, status_buf)];

// kernel-abi | clang sizeof=904 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mipi_dsi_device {
    _pad_0: [u8; 872],
    pub mode_flags: u64, // offset=872
    _pad_1: [u8; 24],
}
unsafe impl Sync for mipi_dsi_device {}
const _: [(); 904] = [(); core::mem::size_of::<mipi_dsi_device>()];
const _: [(); 8] = [(); core::mem::align_of::<mipi_dsi_device>()];
const _: [(); 872] = [(); core::mem::offset_of!(mipi_dsi_device, mode_flags)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct mipi_dsi_host {
    _pad_0: [u8; 32],
}
unsafe impl Sync for mipi_dsi_host {}
const _: [(); 32] = [(); core::mem::size_of::<mipi_dsi_host>()];
const _: [(); 8] = [(); core::mem::align_of::<mipi_dsi_host>()];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mipi_dsi_msg {
    _pad_0: [u8; 2],
    pub flags: u16, // offset=2
    _pad_1: [u8; 4],
    pub tx_len: u64, // offset=8
    pub tx_buf: *const core::ffi::c_void, // offset=16
    pub rx_len: u64, // offset=24
    pub rx_buf: *mut core::ffi::c_void, // offset=32
}
unsafe impl Sync for mipi_dsi_msg {}
const _: [(); 40] = [(); core::mem::size_of::<mipi_dsi_msg>()];
const _: [(); 8] = [(); core::mem::align_of::<mipi_dsi_msg>()];
const _: [(); 2] = [(); core::mem::offset_of!(mipi_dsi_msg, flags)];
const _: [(); 8] = [(); core::mem::offset_of!(mipi_dsi_msg, tx_len)];
const _: [(); 16] = [(); core::mem::offset_of!(mipi_dsi_msg, tx_buf)];
const _: [(); 24] = [(); core::mem::offset_of!(mipi_dsi_msg, rx_len)];
const _: [(); 32] = [(); core::mem::offset_of!(mipi_dsi_msg, rx_buf)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct mmrm_client_notifier_data {
    _pad_0: [u8; 32],
}
unsafe impl Sync for mmrm_client_notifier_data {}
const _: [(); 32] = [(); core::mem::size_of::<mmrm_client_notifier_data>()];
const _: [(); 8] = [(); core::mem::align_of::<mmrm_client_notifier_data>()];

// kernel-abi | clang sizeof=1216 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct module {
    _pad_0: [u8; 1216],
}
unsafe impl Sync for module {}
const _: [(); 1216] = [(); core::mem::size_of::<module>()];
const _: [(); 64] = [(); core::mem::align_of::<module>()];

// module-local | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_commit {
    pub dev: *mut drm_device, // offset=0
    pub state: *mut drm_atomic_commit, // offset=8
    pub crtc_mask: u32, // offset=16
    pub plane_mask: u32, // offset=20
    pub nonblock: bool, // offset=24
    _pad_0: [u8; 7],
    pub commit_work: kthread_work, // offset=32
}
unsafe impl Sync for msm_commit {}
const _: [(); 72] = [(); core::mem::size_of::<msm_commit>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_commit>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_commit, dev)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_commit, state)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_commit, crtc_mask)];
const _: [(); 20] = [(); core::mem::offset_of!(msm_commit, plane_mask)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_commit, nonblock)];
const _: [(); 32] = [(); core::mem::offset_of!(msm_commit, commit_work)];

// kernel-abi | clang sizeof=688 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct msm_compression_info {
    _pad_0: [u8; 688],
}
unsafe impl Sync for msm_compression_info {}
const _: [(); 688] = [(); core::mem::size_of::<msm_compression_info>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_compression_info>()];

// kernel-abi | clang sizeof=152 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct msm_display_info {
    pub intf_type: i32, // offset=0
    pub capabilities: u32, // offset=4
    pub curr_panel_mode: u32, // offset=8
    pub num_of_h_tiles: u32, // offset=12
    pub h_tile_instance: [u32; 2], // offset=16
    pub is_connected: bool, // offset=24
    _pad_0: [u8; 3],
    pub width_mm: u32, // offset=28
    pub height_mm: u32, // offset=32
    pub max_width: u32, // offset=36
    pub max_height: u32, // offset=40
    _pad_1: [u8; 12],
    pub display_type: u32, // offset=56
    _pad_2: [u8; 92],
}
unsafe impl Sync for msm_display_info {}
const _: [(); 152] = [(); core::mem::size_of::<msm_display_info>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_display_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_display_info, intf_type)];
const _: [(); 4] = [(); core::mem::offset_of!(msm_display_info, capabilities)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_display_info, curr_panel_mode)];
const _: [(); 12] = [(); core::mem::offset_of!(msm_display_info, num_of_h_tiles)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_display_info, h_tile_instance)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_display_info, is_connected)];
const _: [(); 28] = [(); core::mem::offset_of!(msm_display_info, width_mm)];
const _: [(); 32] = [(); core::mem::offset_of!(msm_display_info, height_mm)];
const _: [(); 36] = [(); core::mem::offset_of!(msm_display_info, max_width)];
const _: [(); 40] = [(); core::mem::offset_of!(msm_display_info, max_height)];
const _: [(); 56] = [(); core::mem::offset_of!(msm_display_info, display_type)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_display_mode {
    pub base: *mut drm_display_mode, // offset=0
    pub private_flags: u32, // offset=8
    _pad_0: [u8; 4],
    pub private: *mut u32, // offset=16
}
unsafe impl Sync for msm_display_mode {}
const _: [(); 24] = [(); core::mem::size_of::<msm_display_mode>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_display_mode>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_display_mode, base)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_display_mode, private_flags)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_display_mode, private)];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_display_topology {
    pub num_lm: u32, // offset=0
    pub num_enc: u32, // offset=4
    pub num_intf: u32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for msm_display_topology {}
const _: [(); 16] = [(); core::mem::size_of::<msm_display_topology>()];
const _: [(); 4] = [(); core::mem::align_of::<msm_display_topology>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_display_topology, num_lm)];
const _: [(); 4] = [(); core::mem::offset_of!(msm_display_topology, num_enc)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_display_topology, num_intf)];

// module-local | clang sizeof=112 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_drm_event {
    pub base: drm_pending_event, // offset=0
    pub event: drm_msm_event_resp, // offset=72
}
unsafe impl Sync for msm_drm_event {}
const _: [(); 112] = [(); core::mem::size_of::<msm_drm_event>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_drm_event>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_drm_event, base)];
const _: [(); 72] = [(); core::mem::offset_of!(msm_drm_event, event)];

// kernel-abi | clang sizeof=5760 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_drm_private {
    pub dev: *mut drm_device, // offset=0
    pub kms: *mut msm_kms, // offset=8
    pub phandle: sde_power_handle, // offset=16
    pub gpu_pdev: *mut platform_device, // offset=464
    pub mdss: *mut msm_mdss, // offset=472
    pub hdmi: *mut hdmi, // offset=480
    pub edp: *mut msm_edp, // offset=488
    pub dsi: [*mut msm_dsi; 2], // offset=496
    pub gpu: *mut msm_gpu, // offset=512
    pub lastctx: *mut msm_file_private, // offset=520
    pub fbdev: *mut drm_fb_helper, // offset=528
    pub rd: *mut msm_rd_state, // offset=536
    pub hangrd: *mut msm_rd_state, // offset=544
    pub perf: *mut msm_perf_state, // offset=552
    pub inactive_list: list_head, // offset=560
    pub mm_lock: mutex, // offset=576
    pub wq: *mut workqueue_struct, // offset=600
    pub pending_crtcs: u32, // offset=608
    pub pending_planes: u32, // offset=612
    pub pending_crtcs_event: wait_queue_head, // offset=616
    pub num_planes: u32, // offset=640
    _pad_0: [u8; 4],
    pub planes: [*mut drm_plane; 32], // offset=648
    pub num_crtcs: u32, // offset=904
    _pad_1: [u8; 4],
    pub crtcs: [*mut drm_crtc; 16], // offset=912
    pub disp_thread: [msm_drm_thread; 16], // offset=1040
    pub event_thread: [msm_drm_thread; 16], // offset=2320
    pub pp_event_thread: *mut task_struct, // offset=3600
    pub pp_event_worker: kthread_worker, // offset=3608
    pub thread_priority_work: kthread_work, // offset=3664
    pub num_encoders: u32, // offset=3704
    _pad_2: [u8; 4],
    pub encoders: [*mut drm_encoder; 16], // offset=3712
    pub num_bridges: u32, // offset=3840
    _pad_3: [u8; 4],
    pub bridges: [*mut drm_bridge; 16], // offset=3848
    pub num_connectors: u32, // offset=3976
    _pad_4: [u8; 4],
    pub connectors: [*mut drm_connector; 16], // offset=3984
    pub plane_property: [*mut drm_property; 49], // offset=4112
    pub crtc_property: [*mut drm_property; 30], // offset=4504
    pub conn_property: [*mut drm_property; 49], // offset=4744
    pub cp_property: *mut *mut drm_property, // offset=5136
    pub vram: __anon_rec_9ef40947f0ee, // offset=5144
    pub vmap_notifier: notifier_block, // offset=5408
    pub shrinker: shrinker, // offset=5432
    pub pm_state: *mut drm_atomic_commit, // offset=5560
    pub struct_mutex: mutex, // offset=5568
    pub struct_mutex_task: *mut task_struct, // offset=5592
    pub client_event_list: list_head, // offset=5600
    pub registered: bool, // offset=5616
    _pad_5: [u8; 7],
    pub debug_root: *mut dentry, // offset=5624
    pub shutdown_in_progress: bool, // offset=5632
    _pad_6: [u8; 7],
    pub vm_client_lock: mutex, // offset=5640
    pub vm_client_list: list_head, // offset=5664
    pub fence_error_client_lock: mutex, // offset=5680
    pub fence_error_client_list: list_head, // offset=5704
    pub component_notifier_list: blocking_notifier_head, // offset=5720
}
unsafe impl Sync for msm_drm_private {}
const _: [(); 5760] = [(); core::mem::size_of::<msm_drm_private>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_drm_private>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_drm_private, dev)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_drm_private, kms)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_drm_private, phandle)];
const _: [(); 464] = [(); core::mem::offset_of!(msm_drm_private, gpu_pdev)];
const _: [(); 472] = [(); core::mem::offset_of!(msm_drm_private, mdss)];
const _: [(); 480] = [(); core::mem::offset_of!(msm_drm_private, hdmi)];
const _: [(); 488] = [(); core::mem::offset_of!(msm_drm_private, edp)];
const _: [(); 496] = [(); core::mem::offset_of!(msm_drm_private, dsi)];
const _: [(); 512] = [(); core::mem::offset_of!(msm_drm_private, gpu)];
const _: [(); 520] = [(); core::mem::offset_of!(msm_drm_private, lastctx)];
const _: [(); 528] = [(); core::mem::offset_of!(msm_drm_private, fbdev)];
const _: [(); 536] = [(); core::mem::offset_of!(msm_drm_private, rd)];
const _: [(); 544] = [(); core::mem::offset_of!(msm_drm_private, hangrd)];
const _: [(); 552] = [(); core::mem::offset_of!(msm_drm_private, perf)];
const _: [(); 560] = [(); core::mem::offset_of!(msm_drm_private, inactive_list)];
const _: [(); 576] = [(); core::mem::offset_of!(msm_drm_private, mm_lock)];
const _: [(); 600] = [(); core::mem::offset_of!(msm_drm_private, wq)];
const _: [(); 608] = [(); core::mem::offset_of!(msm_drm_private, pending_crtcs)];
const _: [(); 612] = [(); core::mem::offset_of!(msm_drm_private, pending_planes)];
const _: [(); 616] = [(); core::mem::offset_of!(msm_drm_private, pending_crtcs_event)];
const _: [(); 640] = [(); core::mem::offset_of!(msm_drm_private, num_planes)];
const _: [(); 648] = [(); core::mem::offset_of!(msm_drm_private, planes)];
const _: [(); 904] = [(); core::mem::offset_of!(msm_drm_private, num_crtcs)];
const _: [(); 912] = [(); core::mem::offset_of!(msm_drm_private, crtcs)];
const _: [(); 1040] = [(); core::mem::offset_of!(msm_drm_private, disp_thread)];
const _: [(); 2320] = [(); core::mem::offset_of!(msm_drm_private, event_thread)];
const _: [(); 3600] = [(); core::mem::offset_of!(msm_drm_private, pp_event_thread)];
const _: [(); 3608] = [(); core::mem::offset_of!(msm_drm_private, pp_event_worker)];
const _: [(); 3664] = [(); core::mem::offset_of!(msm_drm_private, thread_priority_work)];
const _: [(); 3704] = [(); core::mem::offset_of!(msm_drm_private, num_encoders)];
const _: [(); 3712] = [(); core::mem::offset_of!(msm_drm_private, encoders)];
const _: [(); 3840] = [(); core::mem::offset_of!(msm_drm_private, num_bridges)];
const _: [(); 3848] = [(); core::mem::offset_of!(msm_drm_private, bridges)];
const _: [(); 3976] = [(); core::mem::offset_of!(msm_drm_private, num_connectors)];
const _: [(); 3984] = [(); core::mem::offset_of!(msm_drm_private, connectors)];
const _: [(); 4112] = [(); core::mem::offset_of!(msm_drm_private, plane_property)];
const _: [(); 4504] = [(); core::mem::offset_of!(msm_drm_private, crtc_property)];
const _: [(); 4744] = [(); core::mem::offset_of!(msm_drm_private, conn_property)];
const _: [(); 5136] = [(); core::mem::offset_of!(msm_drm_private, cp_property)];
const _: [(); 5144] = [(); core::mem::offset_of!(msm_drm_private, vram)];
const _: [(); 5408] = [(); core::mem::offset_of!(msm_drm_private, vmap_notifier)];
const _: [(); 5432] = [(); core::mem::offset_of!(msm_drm_private, shrinker)];
const _: [(); 5560] = [(); core::mem::offset_of!(msm_drm_private, pm_state)];
const _: [(); 5568] = [(); core::mem::offset_of!(msm_drm_private, struct_mutex)];
const _: [(); 5592] = [(); core::mem::offset_of!(msm_drm_private, struct_mutex_task)];
const _: [(); 5600] = [(); core::mem::offset_of!(msm_drm_private, client_event_list)];
const _: [(); 5616] = [(); core::mem::offset_of!(msm_drm_private, registered)];
const _: [(); 5624] = [(); core::mem::offset_of!(msm_drm_private, debug_root)];
const _: [(); 5632] = [(); core::mem::offset_of!(msm_drm_private, shutdown_in_progress)];
const _: [(); 5640] = [(); core::mem::offset_of!(msm_drm_private, vm_client_lock)];
const _: [(); 5664] = [(); core::mem::offset_of!(msm_drm_private, vm_client_list)];
const _: [(); 5680] = [(); core::mem::offset_of!(msm_drm_private, fence_error_client_lock)];
const _: [(); 5704] = [(); core::mem::offset_of!(msm_drm_private, fence_error_client_list)];
const _: [(); 5720] = [(); core::mem::offset_of!(msm_drm_private, component_notifier_list)];

// module-local | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_drm_thread {
    pub dev: *mut drm_device, // offset=0
    pub thread: *mut task_struct, // offset=8
    pub crtc_id: u32, // offset=16
    _pad_0: [u8; 4],
    pub worker: kthread_worker, // offset=24
}
unsafe impl Sync for msm_drm_thread {}
const _: [(); 80] = [(); core::mem::size_of::<msm_drm_thread>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_drm_thread>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_drm_thread, dev)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_drm_thread, thread)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_drm_thread, crtc_id)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_drm_thread, worker)];

// module-local | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_dsi { _opaque: [u8; 0] }
unsafe impl Sync for msm_dsi {}

// kernel-abi | clang sizeof=944 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_dsi_phy {
    _pad_0: [u8; 64],
    pub hw: dsi_phy_hw, // offset=64
    _pad_1: [u8; 600],
}
unsafe impl Sync for msm_dsi_phy {}
const _: [(); 944] = [(); core::mem::size_of::<msm_dsi_phy>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_dsi_phy>()];
const _: [(); 64] = [(); core::mem::offset_of!(msm_dsi_phy, hw)];

// module-local | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_edp { _opaque: [u8; 0] }
unsafe impl Sync for msm_edp {}

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_ext_disp_audio_codec_ops {
    pub audio_info_setup: Option<unsafe extern "C" fn(*mut platform_device, *mut msm_ext_disp_audio_setup_params) -> i32>, // offset=0
    pub get_audio_edid_blk: Option<unsafe extern "C" fn(*mut platform_device, *mut msm_ext_disp_audio_edid_blk) -> i32>, // offset=8
    pub cable_status: Option<unsafe extern "C" fn(*mut platform_device, u32) -> i32>, // offset=16
    pub get_intf_id: Option<unsafe extern "C" fn(*mut platform_device) -> i32>, // offset=24
    pub teardown_done: Option<unsafe extern "C" fn(*mut platform_device)>, // offset=32
    pub acknowledge: Option<unsafe extern "C" fn(*mut platform_device, u32) -> i32>, // offset=40
    pub ready: Option<unsafe extern "C" fn(*mut platform_device) -> i32>, // offset=48
}
unsafe impl Sync for msm_ext_disp_audio_codec_ops {}
const _: [(); 56] = [(); core::mem::size_of::<msm_ext_disp_audio_codec_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_ext_disp_audio_codec_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_ext_disp_audio_codec_ops, audio_info_setup)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_ext_disp_audio_codec_ops, get_audio_edid_blk)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_ext_disp_audio_codec_ops, cable_status)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_ext_disp_audio_codec_ops, get_intf_id)];
const _: [(); 32] = [(); core::mem::offset_of!(msm_ext_disp_audio_codec_ops, teardown_done)];
const _: [(); 40] = [(); core::mem::offset_of!(msm_ext_disp_audio_codec_ops, acknowledge)];
const _: [(); 48] = [(); core::mem::offset_of!(msm_ext_disp_audio_codec_ops, ready)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_ext_disp_audio_edid_blk {
    pub audio_data_blk: *mut u8, // offset=0
    pub audio_data_blk_size: u32, // offset=8
    _pad_0: [u8; 4],
    pub spk_alloc_data_blk: *mut u8, // offset=16
    pub spk_alloc_data_blk_size: u32, // offset=24
    _pad_1: [u8; 4],
}
unsafe impl Sync for msm_ext_disp_audio_edid_blk {}
const _: [(); 32] = [(); core::mem::size_of::<msm_ext_disp_audio_edid_blk>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_ext_disp_audio_edid_blk>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_ext_disp_audio_edid_blk, audio_data_blk)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_ext_disp_audio_edid_blk, audio_data_blk_size)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_ext_disp_audio_edid_blk, spk_alloc_data_blk)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_ext_disp_audio_edid_blk, spk_alloc_data_blk_size)];

// kernel-abi | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_ext_disp_audio_setup_params {
    pub sample_rate_hz: u32, // offset=0
    pub num_of_channels: u32, // offset=4
    pub channel_allocation: u32, // offset=8
    pub level_shift: u32, // offset=12
    pub down_mix: bool, // offset=16
    _pad_0: [u8; 3],
    pub sample_present: u32, // offset=20
}
unsafe impl Sync for msm_ext_disp_audio_setup_params {}
const _: [(); 24] = [(); core::mem::size_of::<msm_ext_disp_audio_setup_params>()];
const _: [(); 4] = [(); core::mem::align_of::<msm_ext_disp_audio_setup_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_ext_disp_audio_setup_params, sample_rate_hz)];
const _: [(); 4] = [(); core::mem::offset_of!(msm_ext_disp_audio_setup_params, num_of_channels)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_ext_disp_audio_setup_params, channel_allocation)];
const _: [(); 12] = [(); core::mem::offset_of!(msm_ext_disp_audio_setup_params, level_shift)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_ext_disp_audio_setup_params, down_mix)];
const _: [(); 20] = [(); core::mem::offset_of!(msm_ext_disp_audio_setup_params, sample_present)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_ext_disp_codec_id {
    pub r#type: u32, // offset=0
    pub ctrl_id: i32, // offset=4
    pub stream_id: i32, // offset=8
}
unsafe impl Sync for msm_ext_disp_codec_id {}
const _: [(); 12] = [(); core::mem::size_of::<msm_ext_disp_codec_id>()];
const _: [(); 4] = [(); core::mem::align_of::<msm_ext_disp_codec_id>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_ext_disp_codec_id, r#type)];
const _: [(); 4] = [(); core::mem::offset_of!(msm_ext_disp_codec_id, ctrl_id)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_ext_disp_codec_id, stream_id)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_ext_disp_data {
    _pad_0: [u8; 8],
    pub intf_data: *mut core::ffi::c_void, // offset=8
}
unsafe impl Sync for msm_ext_disp_data {}
const _: [(); 16] = [(); core::mem::size_of::<msm_ext_disp_data>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_ext_disp_data>()];
const _: [(); 8] = [(); core::mem::offset_of!(msm_ext_disp_data, intf_data)];

// kernel-abi | clang sizeof=112 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_ext_disp_init_data {
    pub codec: msm_ext_disp_codec_id, // offset=0
    _pad_0: [u8; 4],
    pub intf_ops: msm_ext_disp_intf_ops, // offset=16
    pub codec_ops: msm_ext_disp_audio_codec_ops, // offset=40
    pub pdev: *mut platform_device, // offset=96
    pub intf_data: *mut core::ffi::c_void, // offset=104
}
unsafe impl Sync for msm_ext_disp_init_data {}
const _: [(); 112] = [(); core::mem::size_of::<msm_ext_disp_init_data>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_ext_disp_init_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_ext_disp_init_data, codec)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_ext_disp_init_data, intf_ops)];
const _: [(); 40] = [(); core::mem::offset_of!(msm_ext_disp_init_data, codec_ops)];
const _: [(); 96] = [(); core::mem::offset_of!(msm_ext_disp_init_data, pdev)];
const _: [(); 104] = [(); core::mem::offset_of!(msm_ext_disp_init_data, intf_data)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_ext_disp_intf_ops {
    pub audio_config: Option<unsafe extern "C" fn(*mut platform_device, *mut msm_ext_disp_codec_id, u32) -> i32>, // offset=0
    pub audio_notify: Option<unsafe extern "C" fn(*mut platform_device, *mut msm_ext_disp_codec_id, u32) -> i32>, // offset=8
    _pad_0: [u8; 8],
}
unsafe impl Sync for msm_ext_disp_intf_ops {}
const _: [(); 24] = [(); core::mem::size_of::<msm_ext_disp_intf_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_ext_disp_intf_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_ext_disp_intf_ops, audio_config)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_ext_disp_intf_ops, audio_notify)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_fence_error_client_entry {
    pub ops: msm_fence_error_ops, // offset=0
    pub dev: *mut device, // offset=8
    pub data: *mut core::ffi::c_void, // offset=16
    pub list: list_head, // offset=24
}
unsafe impl Sync for msm_fence_error_client_entry {}
const _: [(); 40] = [(); core::mem::size_of::<msm_fence_error_client_entry>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_fence_error_client_entry>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_fence_error_client_entry, ops)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_fence_error_client_entry, dev)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_fence_error_client_entry, data)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_fence_error_client_entry, list)];

// module-local | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_fence_error_ops {
    pub fence_error_handle_submodule: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> i32>, // offset=0
}
unsafe impl Sync for msm_fence_error_ops {}
const _: [(); 8] = [(); core::mem::size_of::<msm_fence_error_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_fence_error_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_fence_error_ops, fence_error_handle_submodule)];

// module-local | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_file_private {
    pub queuelock: rwlock, // offset=0
    pub submitqueues: list_head, // offset=8
    pub queueid: i32, // offset=24
    pub enable_refcnt: u16, // offset=28
    _pad_0: [u8; 2],
    pub power_lock: mutex, // offset=32
}
unsafe impl Sync for msm_file_private {}
const _: [(); 56] = [(); core::mem::size_of::<msm_file_private>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_file_private>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_file_private, queuelock)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_file_private, submitqueues)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_file_private, queueid)];
const _: [(); 28] = [(); core::mem::offset_of!(msm_file_private, enable_refcnt)];
const _: [(); 32] = [(); core::mem::offset_of!(msm_file_private, power_lock)];

// module-local | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_format {
    pub pixel_format: u32, // offset=0
}
unsafe impl Sync for msm_format {}
const _: [(); 4] = [(); core::mem::size_of::<msm_format>()];
const _: [(); 4] = [(); core::mem::align_of::<msm_format>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_format, pixel_format)];

// module-local | clang sizeof=216 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_framebuffer {
    pub base: drm_framebuffer, // offset=0
    pub format: *const msm_format, // offset=192
    pub cache_flags: u32, // offset=200
    pub cache_rd_type: u32, // offset=204
    pub cache_wr_type: u32, // offset=208
    _pad_0: [u8; 4],
}
unsafe impl Sync for msm_framebuffer {}
const _: [(); 216] = [(); core::mem::size_of::<msm_framebuffer>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_framebuffer>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_framebuffer, base)];
const _: [(); 192] = [(); core::mem::offset_of!(msm_framebuffer, format)];
const _: [(); 200] = [(); core::mem::offset_of!(msm_framebuffer, cache_flags)];
const _: [(); 204] = [(); core::mem::offset_of!(msm_framebuffer, cache_rd_type)];
const _: [(); 208] = [(); core::mem::offset_of!(msm_framebuffer, cache_wr_type)];

// module-local | clang sizeof=344 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_gem_address_space {
    pub name: *const u8, // offset=0
    pub mm: drm_mm, // offset=8
    pub lock: spinlock, // offset=248
    _pad_0: [u8; 4],
    pub mmu: *mut msm_mmu, // offset=256
    pub kref: kref, // offset=264
    pub domain_attached: bool, // offset=268
    _pad_1: [u8; 3],
    pub ops: *const msm_gem_aspace_ops, // offset=272
    pub dev: *mut drm_device, // offset=280
    pub active_list: list_head, // offset=288
    pub clients: list_head, // offset=304
    pub list_lock: mutex, // offset=320
}
unsafe impl Sync for msm_gem_address_space {}
const _: [(); 344] = [(); core::mem::size_of::<msm_gem_address_space>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_gem_address_space>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_gem_address_space, name)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_gem_address_space, mm)];
const _: [(); 248] = [(); core::mem::offset_of!(msm_gem_address_space, lock)];
const _: [(); 256] = [(); core::mem::offset_of!(msm_gem_address_space, mmu)];
const _: [(); 264] = [(); core::mem::offset_of!(msm_gem_address_space, kref)];
const _: [(); 268] = [(); core::mem::offset_of!(msm_gem_address_space, domain_attached)];
const _: [(); 272] = [(); core::mem::offset_of!(msm_gem_address_space, ops)];
const _: [(); 280] = [(); core::mem::offset_of!(msm_gem_address_space, dev)];
const _: [(); 288] = [(); core::mem::offset_of!(msm_gem_address_space, active_list)];
const _: [(); 304] = [(); core::mem::offset_of!(msm_gem_address_space, clients)];
const _: [(); 320] = [(); core::mem::offset_of!(msm_gem_address_space, list_lock)];

// module-local | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_gem_aspace_ops {
    pub map: Option<unsafe extern "C" fn(*mut msm_gem_address_space, *mut msm_gem_vma, *mut sg_table, i32, u32) -> i32>, // offset=0
    pub unmap: Option<unsafe extern "C" fn(*mut msm_gem_address_space, *mut msm_gem_vma, *mut sg_table, u32)>, // offset=8
    pub destroy: Option<unsafe extern "C" fn(*mut msm_gem_address_space)>, // offset=16
    pub add_to_active: Option<unsafe extern "C" fn(*mut msm_gem_address_space, *mut msm_gem_object)>, // offset=24
    pub remove_from_active: Option<unsafe extern "C" fn(*mut msm_gem_address_space, *mut msm_gem_object)>, // offset=32
    pub register_cb: Option<unsafe extern "C" fn(*mut msm_gem_address_space, Option<unsafe extern "C" fn(*mut core::ffi::c_void, bool)>, *mut core::ffi::c_void) -> i32>, // offset=40
    pub unregister_cb: Option<unsafe extern "C" fn(*mut msm_gem_address_space, Option<unsafe extern "C" fn(*mut core::ffi::c_void, bool)>, *mut core::ffi::c_void) -> i32>, // offset=48
}
unsafe impl Sync for msm_gem_aspace_ops {}
const _: [(); 56] = [(); core::mem::size_of::<msm_gem_aspace_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_gem_aspace_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_gem_aspace_ops, map)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_gem_aspace_ops, unmap)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_gem_aspace_ops, destroy)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_gem_aspace_ops, add_to_active)];
const _: [(); 32] = [(); core::mem::offset_of!(msm_gem_aspace_ops, remove_from_active)];
const _: [(); 40] = [(); core::mem::offset_of!(msm_gem_aspace_ops, register_cb)];
const _: [(); 48] = [(); core::mem::offset_of!(msm_gem_aspace_ops, unregister_cb)];

// module-local | clang sizeof=624 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_gem_object {
    pub base: drm_gem_object, // offset=0
    pub flags: u32, // offset=368
    pub madv: u8, // offset=372
    pub vmap_count: u8, // offset=373
    _pad_0: [u8; 2],
    pub mm_list: list_head, // offset=376
    pub gpu: *mut msm_gpu, // offset=392
    pub submit_entry: list_head, // offset=400
    pub pages: *mut *mut page, // offset=416
    pub sgt: *mut sg_table, // offset=424
    pub vaddr: *mut core::ffi::c_void, // offset=432
    pub vmas: list_head, // offset=440
    pub freed: llist_node, // offset=456
    pub resv: *mut dma_resv, // offset=464
    pub _resv: dma_resv, // offset=472
    pub vram_node: *mut drm_mm_node, // offset=512
    pub lock: mutex, // offset=520
    pub iova_list: list_head, // offset=544
    pub aspace: *mut msm_gem_address_space, // offset=560
    pub in_active_list: bool, // offset=568
    pub name: [u8; 32], // offset=569
    pub obj_dirty: bool, // offset=601
    _pad_1: [u8; 6],
    pub iova: u64, // offset=608
    pub offset: u32, // offset=616
    _pad_2: [u8; 4],
}
unsafe impl Sync for msm_gem_object {}
const _: [(); 624] = [(); core::mem::size_of::<msm_gem_object>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_gem_object>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_gem_object, base)];
const _: [(); 368] = [(); core::mem::offset_of!(msm_gem_object, flags)];
const _: [(); 372] = [(); core::mem::offset_of!(msm_gem_object, madv)];
const _: [(); 373] = [(); core::mem::offset_of!(msm_gem_object, vmap_count)];
const _: [(); 376] = [(); core::mem::offset_of!(msm_gem_object, mm_list)];
const _: [(); 392] = [(); core::mem::offset_of!(msm_gem_object, gpu)];
const _: [(); 400] = [(); core::mem::offset_of!(msm_gem_object, submit_entry)];
const _: [(); 416] = [(); core::mem::offset_of!(msm_gem_object, pages)];
const _: [(); 424] = [(); core::mem::offset_of!(msm_gem_object, sgt)];
const _: [(); 432] = [(); core::mem::offset_of!(msm_gem_object, vaddr)];
const _: [(); 440] = [(); core::mem::offset_of!(msm_gem_object, vmas)];
const _: [(); 456] = [(); core::mem::offset_of!(msm_gem_object, freed)];
const _: [(); 464] = [(); core::mem::offset_of!(msm_gem_object, resv)];
const _: [(); 472] = [(); core::mem::offset_of!(msm_gem_object, _resv)];
const _: [(); 512] = [(); core::mem::offset_of!(msm_gem_object, vram_node)];
const _: [(); 520] = [(); core::mem::offset_of!(msm_gem_object, lock)];
const _: [(); 544] = [(); core::mem::offset_of!(msm_gem_object, iova_list)];
const _: [(); 560] = [(); core::mem::offset_of!(msm_gem_object, aspace)];
const _: [(); 568] = [(); core::mem::offset_of!(msm_gem_object, in_active_list)];
const _: [(); 569] = [(); core::mem::offset_of!(msm_gem_object, name)];
const _: [(); 601] = [(); core::mem::offset_of!(msm_gem_object, obj_dirty)];
const _: [(); 608] = [(); core::mem::offset_of!(msm_gem_object, iova)];
const _: [(); 616] = [(); core::mem::offset_of!(msm_gem_object, offset)];

// module-local | clang sizeof=4 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_gem_prime_vmid_flags {
    pub is_tvm: bool, // offset=0
    pub is_cp_pixel: bool, // offset=1
    pub is_sec_display: bool, // offset=2
    pub is_cam_preview: bool, // offset=3
}
unsafe impl Sync for msm_gem_prime_vmid_flags {}
const _: [(); 4] = [(); core::mem::size_of::<msm_gem_prime_vmid_flags>()];
const _: [(); 1] = [(); core::mem::align_of::<msm_gem_prime_vmid_flags>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_gem_prime_vmid_flags, is_tvm)];
const _: [(); 1] = [(); core::mem::offset_of!(msm_gem_prime_vmid_flags, is_cp_pixel)];
const _: [(); 2] = [(); core::mem::offset_of!(msm_gem_prime_vmid_flags, is_sec_display)];
const _: [(); 3] = [(); core::mem::offset_of!(msm_gem_prime_vmid_flags, is_cam_preview)];

// module-local | clang sizeof=208 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_gem_vma {
    pub node: drm_mm_node, // offset=0
    pub iova: u64, // offset=168
    pub aspace: *mut msm_gem_address_space, // offset=176
    pub list: list_head, // offset=184
    pub mapped: bool, // offset=200
    _pad_0: [u8; 3],
    pub inuse: i32, // offset=204
}
unsafe impl Sync for msm_gem_vma {}
const _: [(); 208] = [(); core::mem::size_of::<msm_gem_vma>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_gem_vma>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_gem_vma, node)];
const _: [(); 168] = [(); core::mem::offset_of!(msm_gem_vma, iova)];
const _: [(); 176] = [(); core::mem::offset_of!(msm_gem_vma, aspace)];
const _: [(); 184] = [(); core::mem::offset_of!(msm_gem_vma, list)];
const _: [(); 200] = [(); core::mem::offset_of!(msm_gem_vma, mapped)];
const _: [(); 204] = [(); core::mem::offset_of!(msm_gem_vma, inuse)];

// module-local | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_gpu { _opaque: [u8; 0] }
unsafe impl Sync for msm_gpu {}

// module-local | clang sizeof=112 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_kms {
    pub funcs: *const msm_kms_funcs, // offset=0
    pub irq: i32, // offset=8
    _pad_0: [u8; 4],
    pub aspace: *mut msm_gem_address_space, // offset=16
    pub client: drm_client_dev, // offset=24
}
unsafe impl Sync for msm_kms {}
const _: [(); 112] = [(); core::mem::size_of::<msm_kms>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_kms>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_kms, funcs)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_kms, irq)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_kms, aspace)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_kms, client)];

// module-local | clang sizeof=320 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_kms_funcs {
    pub hw_init: Option<unsafe extern "C" fn(*mut msm_kms) -> i32>, // offset=0
    pub postinit: Option<unsafe extern "C" fn(*mut msm_kms) -> i32>, // offset=8
    pub irq_preinstall: Option<unsafe extern "C" fn(*mut msm_kms)>, // offset=16
    pub irq_postinstall: Option<unsafe extern "C" fn(*mut msm_kms) -> i32>, // offset=24
    pub irq_uninstall: Option<unsafe extern "C" fn(*mut msm_kms)>, // offset=32
    pub irq: Option<unsafe extern "C" fn(*mut msm_kms) -> u32>, // offset=40
    pub prepare_fence: Option<unsafe extern "C" fn(*mut msm_kms, *mut drm_atomic_commit)>, // offset=48
    pub prepare_commit: Option<unsafe extern "C" fn(*mut msm_kms, *mut drm_atomic_commit)>, // offset=56
    pub commit: Option<unsafe extern "C" fn(*mut msm_kms, *mut drm_atomic_commit)>, // offset=64
    pub complete_commit: Option<unsafe extern "C" fn(*mut msm_kms, *mut drm_atomic_commit)>, // offset=72
    pub get_msm_mode: Option<unsafe extern "C" fn(*mut drm_connector_state) -> *mut msm_display_mode>, // offset=80
    pub wait_for_crtc_commit_done: Option<unsafe extern "C" fn(*mut msm_kms, *mut drm_crtc)>, // offset=88
    pub wait_for_tx_complete: Option<unsafe extern "C" fn(*mut msm_kms, *mut drm_crtc)>, // offset=96
    pub get_format: Option<unsafe extern "C" fn(*mut msm_kms, u32, u64) -> *const msm_format>, // offset=104
    pub check_modified_format: Option<unsafe extern "C" fn(*const msm_kms, *const msm_format, *const drm_mode_fb_cmd2, *mut *mut drm_gem_object) -> i32>, // offset=112
    pub atomic_check: Option<unsafe extern "C" fn(*mut msm_kms, *mut drm_atomic_commit) -> i32>, // offset=120
    pub round_pixclk: Option<unsafe extern "C" fn(*mut msm_kms, u64, *mut drm_encoder) -> i64>, // offset=128
    pub set_split_display: Option<unsafe extern "C" fn(*mut msm_kms, *mut drm_encoder, *mut drm_encoder, bool) -> i32>, // offset=136
    pub postopen: Option<unsafe extern "C" fn(*mut msm_kms, *mut drm_file)>, // offset=144
    pub preclose: Option<unsafe extern "C" fn(*mut msm_kms, *mut drm_file)>, // offset=152
    pub postclose: Option<unsafe extern "C" fn(*mut msm_kms, *mut drm_file)>, // offset=160
    pub lastclose: Option<unsafe extern "C" fn(*mut msm_kms)>, // offset=168
    pub register_events: Option<unsafe extern "C" fn(*mut msm_kms, *mut drm_mode_object, u32, bool) -> i32>, // offset=176
    pub set_encoder_mode: Option<unsafe extern "C" fn(*mut msm_kms, *mut drm_encoder, bool)>, // offset=184
    pub display_early_wakeup: Option<unsafe extern "C" fn(*mut drm_device, i32)>, // offset=192
    pub display_early_ept_hint: Option<unsafe extern "C" fn(*mut drm_device, i32, u64, u64)>, // offset=200
    pub pm_suspend: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=208
    pub pm_resume: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=216
    pub destroy: Option<unsafe extern "C" fn(*mut msm_kms)>, // offset=224
    pub get_address_space: Option<unsafe extern "C" fn(*mut msm_kms, u32) -> *mut msm_gem_address_space>, // offset=232
    pub get_address_space_device: Option<unsafe extern "C" fn(*mut msm_kms, u32) -> *mut device>, // offset=240
    pub debugfs_init: Option<unsafe extern "C" fn(*mut msm_kms, *mut drm_minor) -> i32>, // offset=248
    pub debugfs_destroy: Option<unsafe extern "C" fn(*mut msm_kms)>, // offset=256
    pub cont_splash_config: Option<unsafe extern "C" fn(*mut msm_kms, *mut drm_atomic_commit) -> i32>, // offset=264
    pub check_for_splash: Option<unsafe extern "C" fn(*mut msm_kms) -> bool>, // offset=272
    pub trigger_null_flush: Option<unsafe extern "C" fn(*mut msm_kms) -> i32>, // offset=280
    pub get_mixer_count: Option<unsafe extern "C" fn(*const msm_kms, *const drm_display_mode, *const msm_resource_caps_info, *mut u32) -> i32>, // offset=288
    pub get_dsc_count: Option<unsafe extern "C" fn(*const msm_kms, u32, *mut u32) -> i32>, // offset=296
    pub in_trusted_vm: Option<unsafe extern "C" fn(*const msm_kms) -> bool>, // offset=304
    pub in_loopback_mode: Option<unsafe extern "C" fn(*mut drm_crtc_state) -> bool>, // offset=312
}
unsafe impl Sync for msm_kms_funcs {}
const _: [(); 320] = [(); core::mem::size_of::<msm_kms_funcs>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_kms_funcs>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_kms_funcs, hw_init)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_kms_funcs, postinit)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_kms_funcs, irq_preinstall)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_kms_funcs, irq_postinstall)];
const _: [(); 32] = [(); core::mem::offset_of!(msm_kms_funcs, irq_uninstall)];
const _: [(); 40] = [(); core::mem::offset_of!(msm_kms_funcs, irq)];
const _: [(); 48] = [(); core::mem::offset_of!(msm_kms_funcs, prepare_fence)];
const _: [(); 56] = [(); core::mem::offset_of!(msm_kms_funcs, prepare_commit)];
const _: [(); 64] = [(); core::mem::offset_of!(msm_kms_funcs, commit)];
const _: [(); 72] = [(); core::mem::offset_of!(msm_kms_funcs, complete_commit)];
const _: [(); 80] = [(); core::mem::offset_of!(msm_kms_funcs, get_msm_mode)];
const _: [(); 88] = [(); core::mem::offset_of!(msm_kms_funcs, wait_for_crtc_commit_done)];
const _: [(); 96] = [(); core::mem::offset_of!(msm_kms_funcs, wait_for_tx_complete)];
const _: [(); 104] = [(); core::mem::offset_of!(msm_kms_funcs, get_format)];
const _: [(); 112] = [(); core::mem::offset_of!(msm_kms_funcs, check_modified_format)];
const _: [(); 120] = [(); core::mem::offset_of!(msm_kms_funcs, atomic_check)];
const _: [(); 128] = [(); core::mem::offset_of!(msm_kms_funcs, round_pixclk)];
const _: [(); 136] = [(); core::mem::offset_of!(msm_kms_funcs, set_split_display)];
const _: [(); 144] = [(); core::mem::offset_of!(msm_kms_funcs, postopen)];
const _: [(); 152] = [(); core::mem::offset_of!(msm_kms_funcs, preclose)];
const _: [(); 160] = [(); core::mem::offset_of!(msm_kms_funcs, postclose)];
const _: [(); 168] = [(); core::mem::offset_of!(msm_kms_funcs, lastclose)];
const _: [(); 176] = [(); core::mem::offset_of!(msm_kms_funcs, register_events)];
const _: [(); 184] = [(); core::mem::offset_of!(msm_kms_funcs, set_encoder_mode)];
const _: [(); 192] = [(); core::mem::offset_of!(msm_kms_funcs, display_early_wakeup)];
const _: [(); 200] = [(); core::mem::offset_of!(msm_kms_funcs, display_early_ept_hint)];
const _: [(); 208] = [(); core::mem::offset_of!(msm_kms_funcs, pm_suspend)];
const _: [(); 216] = [(); core::mem::offset_of!(msm_kms_funcs, pm_resume)];
const _: [(); 224] = [(); core::mem::offset_of!(msm_kms_funcs, destroy)];
const _: [(); 232] = [(); core::mem::offset_of!(msm_kms_funcs, get_address_space)];
const _: [(); 240] = [(); core::mem::offset_of!(msm_kms_funcs, get_address_space_device)];
const _: [(); 248] = [(); core::mem::offset_of!(msm_kms_funcs, debugfs_init)];
const _: [(); 256] = [(); core::mem::offset_of!(msm_kms_funcs, debugfs_destroy)];
const _: [(); 264] = [(); core::mem::offset_of!(msm_kms_funcs, cont_splash_config)];
const _: [(); 272] = [(); core::mem::offset_of!(msm_kms_funcs, check_for_splash)];
const _: [(); 280] = [(); core::mem::offset_of!(msm_kms_funcs, trigger_null_flush)];
const _: [(); 288] = [(); core::mem::offset_of!(msm_kms_funcs, get_mixer_count)];
const _: [(); 296] = [(); core::mem::offset_of!(msm_kms_funcs, get_dsc_count)];
const _: [(); 304] = [(); core::mem::offset_of!(msm_kms_funcs, in_trusted_vm)];
const _: [(); 312] = [(); core::mem::offset_of!(msm_kms_funcs, in_loopback_mode)];

// module-local | clang sizeof=136 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_kms_state {
    pub base: drm_atomic_commit, // offset=0
    pub state: *mut core::ffi::c_void, // offset=128
}
unsafe impl Sync for msm_kms_state {}
const _: [(); 136] = [(); core::mem::size_of::<msm_kms_state>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_kms_state>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_kms_state, base)];
const _: [(); 128] = [(); core::mem::offset_of!(msm_kms_state, state)];

// module-local | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_mdss { _opaque: [u8; 0] }
unsafe impl Sync for msm_mdss {}

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_mmu {
    pub funcs: *const msm_mmu_funcs, // offset=0
    pub dev: *mut device, // offset=8
    pub handler: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u64, i32) -> i32>, // offset=16
    pub arg: *mut core::ffi::c_void, // offset=24
}
unsafe impl Sync for msm_mmu {}
const _: [(); 32] = [(); core::mem::size_of::<msm_mmu>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_mmu>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_mmu, funcs)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_mmu, dev)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_mmu, handler)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_mmu, arg)];

// module-local | clang sizeof=112 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_mmu_funcs {
    pub attach: Option<unsafe extern "C" fn(*mut msm_mmu, *const *const u8, i32) -> i32>, // offset=0
    pub detach: Option<unsafe extern "C" fn(*mut msm_mmu, *const *const u8, i32)>, // offset=8
    pub map: Option<unsafe extern "C" fn(*mut msm_mmu, u64, *mut sg_table, u32, i32) -> i32>, // offset=16
    pub unmap: Option<unsafe extern "C" fn(*mut msm_mmu, u64, *mut sg_table, u32) -> i32>, // offset=24
    pub map_sg: Option<unsafe extern "C" fn(*mut msm_mmu, *mut sg_table, u32) -> i32>, // offset=32
    pub unmap_sg: Option<unsafe extern "C" fn(*mut msm_mmu, *mut sg_table, u32)>, // offset=40
    pub map_dma_buf: Option<unsafe extern "C" fn(*mut msm_mmu, *mut sg_table, i32, u32) -> i32>, // offset=48
    pub unmap_dma_buf: Option<unsafe extern "C" fn(*mut msm_mmu, *mut sg_table, i32, u32)>, // offset=56
    pub destroy: Option<unsafe extern "C" fn(*mut msm_mmu)>, // offset=64
    pub is_domain_secure: Option<unsafe extern "C" fn(*mut msm_mmu) -> bool>, // offset=72
    pub enable_smmu_translations: Option<unsafe extern "C" fn(*mut msm_mmu) -> i32>, // offset=80
    pub one_to_one_map: Option<unsafe extern "C" fn(*mut msm_mmu, u32, u32, u32, i32) -> i32>, // offset=88
    pub one_to_one_unmap: Option<unsafe extern "C" fn(*mut msm_mmu, u32, u32) -> i32>, // offset=96
    pub get_dev: Option<unsafe extern "C" fn(*mut msm_mmu) -> *mut device>, // offset=104
}
unsafe impl Sync for msm_mmu_funcs {}
const _: [(); 112] = [(); core::mem::size_of::<msm_mmu_funcs>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_mmu_funcs>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_mmu_funcs, attach)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_mmu_funcs, detach)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_mmu_funcs, map)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_mmu_funcs, unmap)];
const _: [(); 32] = [(); core::mem::offset_of!(msm_mmu_funcs, map_sg)];
const _: [(); 40] = [(); core::mem::offset_of!(msm_mmu_funcs, unmap_sg)];
const _: [(); 48] = [(); core::mem::offset_of!(msm_mmu_funcs, map_dma_buf)];
const _: [(); 56] = [(); core::mem::offset_of!(msm_mmu_funcs, unmap_dma_buf)];
const _: [(); 64] = [(); core::mem::offset_of!(msm_mmu_funcs, destroy)];
const _: [(); 72] = [(); core::mem::offset_of!(msm_mmu_funcs, is_domain_secure)];
const _: [(); 80] = [(); core::mem::offset_of!(msm_mmu_funcs, enable_smmu_translations)];
const _: [(); 88] = [(); core::mem::offset_of!(msm_mmu_funcs, one_to_one_map)];
const _: [(); 96] = [(); core::mem::offset_of!(msm_mmu_funcs, one_to_one_unmap)];
const _: [(); 104] = [(); core::mem::offset_of!(msm_mmu_funcs, get_dev)];

// kernel-abi | clang sizeof=928 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct msm_mode_info {
    pub frame_rate: u32, // offset=0
    pub vtotal: u32, // offset=4
    _pad_0: [u8; 28],
    pub topology: msm_display_topology, // offset=36
    _pad_1: [u8; 728],
    pub pclk_factor: u32, // offset=780
    _pad_2: [u8; 120],
    pub mi_mode_info: mi_mode_info, // offset=904
    _pad_3: [u8; 8],
}
unsafe impl Sync for msm_mode_info {}
const _: [(); 928] = [(); core::mem::size_of::<msm_mode_info>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_mode_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_mode_info, frame_rate)];
const _: [(); 4] = [(); core::mem::offset_of!(msm_mode_info, vtotal)];
const _: [(); 36] = [(); core::mem::offset_of!(msm_mode_info, topology)];
const _: [(); 780] = [(); core::mem::offset_of!(msm_mode_info, pclk_factor)];
const _: [(); 904] = [(); core::mem::offset_of!(msm_mode_info, mi_mode_info)];

// module-local | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_perf_state { _opaque: [u8; 0] }
unsafe impl Sync for msm_perf_state {}

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_property_data {
    pub default_value: u64, // offset=0
    pub force_dirty: bool, // offset=8
    _pad_0: [u8; 7],
}
unsafe impl Sync for msm_property_data {}
const _: [(); 16] = [(); core::mem::size_of::<msm_property_data>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_property_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_property_data, default_value)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_property_data, force_dirty)];

// module-local | clang sizeof=104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_property_info {
    pub base: *mut drm_mode_object, // offset=0
    pub dev: *mut drm_device, // offset=8
    pub property_array: *mut *mut drm_property, // offset=16
    pub property_data: *mut msm_property_data, // offset=24
    pub property_count: u32, // offset=32
    pub blob_count: u32, // offset=36
    pub install_request: u32, // offset=40
    pub install_count: u32, // offset=44
    pub recent_idx: i32, // offset=48
    pub is_active: bool, // offset=52
    _pad_0: [u8; 3],
    pub state_cache: [*mut core::ffi::c_void; 2], // offset=56
    pub state_size: u32, // offset=72
    pub state_cache_size: i32, // offset=76
    pub property_lock: mutex, // offset=80
}
unsafe impl Sync for msm_property_info {}
const _: [(); 104] = [(); core::mem::size_of::<msm_property_info>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_property_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_property_info, base)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_property_info, dev)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_property_info, property_array)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_property_info, property_data)];
const _: [(); 32] = [(); core::mem::offset_of!(msm_property_info, property_count)];
const _: [(); 36] = [(); core::mem::offset_of!(msm_property_info, blob_count)];
const _: [(); 40] = [(); core::mem::offset_of!(msm_property_info, install_request)];
const _: [(); 44] = [(); core::mem::offset_of!(msm_property_info, install_count)];
const _: [(); 48] = [(); core::mem::offset_of!(msm_property_info, recent_idx)];
const _: [(); 52] = [(); core::mem::offset_of!(msm_property_info, is_active)];
const _: [(); 56] = [(); core::mem::offset_of!(msm_property_info, state_cache)];
const _: [(); 72] = [(); core::mem::offset_of!(msm_property_info, state_size)];
const _: [(); 76] = [(); core::mem::offset_of!(msm_property_info, state_cache_size)];
const _: [(); 80] = [(); core::mem::offset_of!(msm_property_info, property_lock)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_property_state {
    pub property_count: u32, // offset=0
    _pad_0: [u8; 4],
    pub values: *mut msm_property_value, // offset=8
    pub dirty_list: list_head, // offset=16
}
unsafe impl Sync for msm_property_state {}
const _: [(); 32] = [(); core::mem::size_of::<msm_property_state>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_property_state>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_property_state, property_count)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_property_state, values)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_property_state, dirty_list)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_property_value {
    pub value: u64, // offset=0
    pub blob: *mut drm_property_blob, // offset=8
    pub dirty_node: list_head, // offset=16
}
unsafe impl Sync for msm_property_value {}
const _: [(); 32] = [(); core::mem::size_of::<msm_property_value>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_property_value>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_property_value, value)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_property_value, blob)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_property_value, dirty_node)];

// module-local | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_rd_state { _opaque: [u8; 0] }
unsafe impl Sync for msm_rd_state {}

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_resource_caps_info {
    pub num_lm_in_use: u32, // offset=0
    pub num_lm: u32, // offset=4
    pub num_dsc: u32, // offset=8
    pub num_vdc: u32, // offset=12
    pub num_ctl: u32, // offset=16
    pub num_3dmux: u32, // offset=20
    pub max_mixer_width: u32, // offset=24
    _pad_0: [u8; 4],
    pub merge_3d_mask: u64, // offset=32
}
unsafe impl Sync for msm_resource_caps_info {}
const _: [(); 40] = [(); core::mem::size_of::<msm_resource_caps_info>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_resource_caps_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_resource_caps_info, num_lm_in_use)];
const _: [(); 4] = [(); core::mem::offset_of!(msm_resource_caps_info, num_lm)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_resource_caps_info, num_dsc)];
const _: [(); 12] = [(); core::mem::offset_of!(msm_resource_caps_info, num_vdc)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_resource_caps_info, num_ctl)];
const _: [(); 20] = [(); core::mem::offset_of!(msm_resource_caps_info, num_3dmux)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_resource_caps_info, max_mixer_width)];
const _: [(); 32] = [(); core::mem::offset_of!(msm_resource_caps_info, merge_3d_mask)];

// module-local | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_smmu {
    pub base: msm_mmu, // offset=0
    pub client_dev: *mut device, // offset=32
    pub client: *mut msm_smmu_client, // offset=40
}
unsafe impl Sync for msm_smmu {}
const _: [(); 48] = [(); core::mem::size_of::<msm_smmu>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_smmu>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_smmu, base)];
const _: [(); 32] = [(); core::mem::offset_of!(msm_smmu, client_dev)];
const _: [(); 40] = [(); core::mem::offset_of!(msm_smmu, client)];

// module-local | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_smmu_client {
    pub dev: *mut device, // offset=0
    pub host_dev: *mut device, // offset=8
    pub compat: *const u8, // offset=16
    pub domain: *mut iommu_domain, // offset=24
    pub dma_ops: *const dma_map_ops, // offset=32
    pub domain_attached: bool, // offset=40
    pub secure: bool, // offset=41
    _pad_0: [u8; 6],
    pub smmu_list: list_head, // offset=48
}
unsafe impl Sync for msm_smmu_client {}
const _: [(); 64] = [(); core::mem::size_of::<msm_smmu_client>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_smmu_client>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_smmu_client, dev)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_smmu_client, host_dev)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_smmu_client, compat)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_smmu_client, domain)];
const _: [(); 32] = [(); core::mem::offset_of!(msm_smmu_client, dma_ops)];
const _: [(); 40] = [(); core::mem::offset_of!(msm_smmu_client, domain_attached)];
const _: [(); 41] = [(); core::mem::offset_of!(msm_smmu_client, secure)];
const _: [(); 48] = [(); core::mem::offset_of!(msm_smmu_client, smmu_list)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_smmu_domain {
    pub label: *const u8, // offset=0
    pub secure: bool, // offset=8
    _pad_0: [u8; 7],
}
unsafe impl Sync for msm_smmu_domain {}
const _: [(); 16] = [(); core::mem::size_of::<msm_smmu_domain>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_smmu_domain>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_smmu_domain, label)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_smmu_domain, secure)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct msm_sub_mode {
    _pad_0: [u8; 8],
}
unsafe impl Sync for msm_sub_mode {}
const _: [(); 8] = [(); core::mem::size_of::<msm_sub_mode>()];
const _: [(); 4] = [(); core::mem::align_of::<msm_sub_mode>()];

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vm_client_entry {
    _pad_0: [u8; 48],
    pub list: list_head, // offset=48
}
unsafe impl Sync for msm_vm_client_entry {}
const _: [(); 64] = [(); core::mem::size_of::<msm_vm_client_entry>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_vm_client_entry>()];
const _: [(); 48] = [(); core::mem::offset_of!(msm_vm_client_entry, list)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mutex {
    pub owner: atomic64_t, // offset=0
    pub wait_lock: raw_spinlock, // offset=8
    _pad_0: [u8; 4],
    pub first_waiter: *mut mutex_waiter, // offset=16
}
unsafe impl Sync for mutex {}
const _: [(); 24] = [(); core::mem::size_of::<mutex>()];
const _: [(); 8] = [(); core::mem::align_of::<mutex>()];
const _: [(); 0] = [(); core::mem::offset_of!(mutex, owner)];
const _: [(); 8] = [(); core::mem::offset_of!(mutex, wait_lock)];
const _: [(); 16] = [(); core::mem::offset_of!(mutex, first_waiter)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mutex_waiter { _opaque: [u8; 0] }
unsafe impl Sync for mutex_waiter {}

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct notifier_block {
    _pad_0: [u8; 24],
}
unsafe impl Sync for notifier_block {}
const _: [(); 24] = [(); core::mem::size_of::<notifier_block>()];
const _: [(); 8] = [(); core::mem::align_of::<notifier_block>()];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct of_dev_auxdata {
    _pad_0: [u8; 32],
}
unsafe impl Sync for of_dev_auxdata {}
const _: [(); 32] = [(); core::mem::size_of::<of_dev_auxdata>()];
const _: [(); 8] = [(); core::mem::align_of::<of_dev_auxdata>()];

// kernel-abi | clang sizeof=200 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct of_device_id {
    _pad_0: [u8; 64],
    pub compatible: [u8; 128], // offset=64
    pub data: *const core::ffi::c_void, // offset=192
}
unsafe impl Sync for of_device_id {}
const _: [(); 200] = [(); core::mem::size_of::<of_device_id>()];
const _: [(); 8] = [(); core::mem::align_of::<of_device_id>()];
const _: [(); 64] = [(); core::mem::offset_of!(of_device_id, compatible)];
const _: [(); 192] = [(); core::mem::offset_of!(of_device_id, data)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct of_endpoint {
    pub port: u32, // offset=0
    _pad_0: [u8; 12],
}
unsafe impl Sync for of_endpoint {}
const _: [(); 16] = [(); core::mem::size_of::<of_endpoint>()];
const _: [(); 8] = [(); core::mem::align_of::<of_endpoint>()];
const _: [(); 0] = [(); core::mem::offset_of!(of_endpoint, port)];

// kernel-abi | clang sizeof=80 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct of_phandle_args {
    _pad_0: [u8; 80],
}
unsafe impl Sync for of_phandle_args {}
const _: [(); 80] = [(); core::mem::size_of::<of_phandle_args>()];
const _: [(); 8] = [(); core::mem::align_of::<of_phandle_args>()];

// kernel-abi | clang sizeof=64 align=16 packed=false
#[repr(C, align(16))]
#[derive(Copy, Clone)]
pub struct page {
    _pad_0: [u8; 64],
}
unsafe impl Sync for page {}
const _: [(); 64] = [(); core::mem::size_of::<page>()];
const _: [(); 16] = [(); core::mem::align_of::<page>()];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct panel_event_notification {
    pub notif_type: u32, // offset=0
    pub notif_data: panel_event_notification_data, // offset=4
    pub panel: *mut drm_panel, // offset=16
}
unsafe impl Sync for panel_event_notification {}
const _: [(); 24] = [(); core::mem::size_of::<panel_event_notification>()];
const _: [(); 8] = [(); core::mem::align_of::<panel_event_notification>()];
const _: [(); 0] = [(); core::mem::offset_of!(panel_event_notification, notif_type)];
const _: [(); 4] = [(); core::mem::offset_of!(panel_event_notification, notif_data)];
const _: [(); 16] = [(); core::mem::offset_of!(panel_event_notification, panel)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct panel_event_notification_data {
    pub old_fps: u32, // offset=0
    pub new_fps: u32, // offset=4
    pub early_trigger: bool, // offset=8
    _pad_0: [u8; 3],
}
unsafe impl Sync for panel_event_notification_data {}
const _: [(); 12] = [(); core::mem::size_of::<panel_event_notification_data>()];
const _: [(); 4] = [(); core::mem::align_of::<panel_event_notification_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(panel_event_notification_data, old_fps)];
const _: [(); 4] = [(); core::mem::offset_of!(panel_event_notification_data, new_fps)];
const _: [(); 8] = [(); core::mem::offset_of!(panel_event_notification_data, early_trigger)];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pgprot_t {
    pub pgprot: u64, // offset=0
}
unsafe impl Sync for pgprot_t {}
const _: [(); 8] = [(); core::mem::size_of::<pgprot_t>()];
const _: [(); 8] = [(); core::mem::align_of::<pgprot_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(pgprot_t, pgprot)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pinctrl { _opaque: [u8; 0] }
unsafe impl Sync for pinctrl {}

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pinctrl_state { _opaque: [u8; 0] }
unsafe impl Sync for pinctrl_state {}

// kernel-abi | clang sizeof=896 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct platform_device {
    _pad_0: [u8; 16],
    pub dev: device, // offset=16
    _pad_1: [u8; 56],
}
unsafe impl Sync for platform_device {}
const _: [(); 896] = [(); core::mem::size_of::<platform_device>()];
const _: [(); 8] = [(); core::mem::align_of::<platform_device>()];
const _: [(); 16] = [(); core::mem::offset_of!(platform_device, dev)];

// kernel-abi | clang sizeof=208 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct platform_driver {
    pub probe: Option<unsafe extern "C" fn(*mut platform_device) -> i32>, // offset=0
    pub remove: Option<unsafe extern "C" fn(*mut platform_device)>, // offset=8
    pub shutdown: Option<unsafe extern "C" fn(*mut platform_device)>, // offset=16
    _pad_0: [u8; 16],
    pub driver: device_driver, // offset=40
    _pad_1: [u8; 16],
}
unsafe impl Sync for platform_driver {}
const _: [(); 208] = [(); core::mem::size_of::<platform_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<platform_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(platform_driver, probe)];
const _: [(); 8] = [(); core::mem::offset_of!(platform_driver, remove)];
const _: [(); 16] = [(); core::mem::offset_of!(platform_driver, shutdown)];
const _: [(); 40] = [(); core::mem::offset_of!(platform_driver, driver)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct poll_table_struct {
    _pad_0: [u8; 16],
}
unsafe impl Sync for poll_table_struct {}
const _: [(); 16] = [(); core::mem::size_of::<poll_table_struct>()];
const _: [(); 8] = [(); core::mem::align_of::<poll_table_struct>()];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct proc_dir_entry { _opaque: [u8; 0] }
unsafe impl Sync for proc_dir_entry {}

// kernel-abi | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct proc_ops {
    _pad_0: [u8; 8],
    pub proc_open: Option<unsafe extern "C" fn(*mut inode, *mut file) -> i32>, // offset=8
    pub proc_read: Option<unsafe extern "C" fn(*mut file, *mut u8, u64, *mut i64) -> i64>, // offset=16
    _pad_1: [u8; 8],
    pub proc_write: Option<unsafe extern "C" fn(*mut file, *const u8, u64, *mut i64) -> i64>, // offset=32
    pub proc_lseek: Option<unsafe extern "C" fn(*mut file, i64, i32) -> i64>, // offset=40
    pub proc_release: Option<unsafe extern "C" fn(*mut inode, *mut file) -> i32>, // offset=48
    _pad_2: [u8; 32],
}
unsafe impl Sync for proc_ops {}
const _: [(); 88] = [(); core::mem::size_of::<proc_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<proc_ops>()];
const _: [(); 8] = [(); core::mem::offset_of!(proc_ops, proc_open)];
const _: [(); 16] = [(); core::mem::offset_of!(proc_ops, proc_read)];
const _: [(); 32] = [(); core::mem::offset_of!(proc_ops, proc_write)];
const _: [(); 40] = [(); core::mem::offset_of!(proc_ops, proc_lseek)];
const _: [(); 48] = [(); core::mem::offset_of!(proc_ops, proc_release)];

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct property {
    _pad_0: [u8; 104],
}
unsafe impl Sync for property {}
const _: [(); 104] = [(); core::mem::size_of::<property>()];
const _: [(); 8] = [(); core::mem::align_of::<property>()];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qspinlock {
    pub val: atomic_t, // offset=0
}
unsafe impl Sync for qspinlock {}
const _: [(); 4] = [(); core::mem::size_of::<qspinlock>()];
const _: [(); 4] = [(); core::mem::align_of::<qspinlock>()];
const _: [(); 0] = [(); core::mem::offset_of!(qspinlock, val)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct raw_spinlock {
    pub raw_lock: qspinlock, // offset=0
}
unsafe impl Sync for raw_spinlock {}
const _: [(); 4] = [(); core::mem::size_of::<raw_spinlock>()];
const _: [(); 4] = [(); core::mem::align_of::<raw_spinlock>()];
const _: [(); 0] = [(); core::mem::offset_of!(raw_spinlock, raw_lock)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct regulator { _opaque: [u8; 0] }
unsafe impl Sync for regulator {}

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct resource {
    pub start: u64, // offset=0
    pub end: u64, // offset=8
    _pad_0: [u8; 48],
}
unsafe impl Sync for resource {}
const _: [(); 64] = [(); core::mem::size_of::<resource>()];
const _: [(); 8] = [(); core::mem::align_of::<resource>()];
const _: [(); 0] = [(); core::mem::offset_of!(resource, start)];
const _: [(); 8] = [(); core::mem::offset_of!(resource, end)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct rw_semaphore {
    _pad_0: [u8; 32],
}
unsafe impl Sync for rw_semaphore {}
const _: [(); 32] = [(); core::mem::size_of::<rw_semaphore>()];
const _: [(); 8] = [(); core::mem::align_of::<rw_semaphore>()];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct rwlock {
    _pad_0: [u8; 8],
}
unsafe impl Sync for rwlock {}
const _: [(); 8] = [(); core::mem::size_of::<rwlock>()];
const _: [(); 4] = [(); core::mem::align_of::<rwlock>()];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct scatterlist {
    _pad_0: [u8; 16],
    pub dma_address: u64, // offset=16
    pub dma_length: u32, // offset=24
    _pad_1: [u8; 4],
}
unsafe impl Sync for scatterlist {}
const _: [(); 32] = [(); core::mem::size_of::<scatterlist>()];
const _: [(); 8] = [(); core::mem::align_of::<scatterlist>()];
const _: [(); 16] = [(); core::mem::offset_of!(scatterlist, dma_address)];
const _: [(); 24] = [(); core::mem::offset_of!(scatterlist, dma_length)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sched_param {
    pub sched_priority: i32, // offset=0
}
unsafe impl Sync for sched_param {}
const _: [(); 4] = [(); core::mem::size_of::<sched_param>()];
const _: [(); 4] = [(); core::mem::align_of::<sched_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(sched_param, sched_priority)];

// module-local | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sde_cdev {
    pub notifier_head: blocking_notifier_head, // offset=0
    pub cdev: *mut thermal_cooling_device, // offset=40
    pub bd: *mut backlight_device, // offset=48
    pub thermal_state: u64, // offset=56
    pub cdev_sf: u32, // offset=64
    _pad_0: [u8; 4],
}
unsafe impl Sync for sde_cdev {}
const _: [(); 72] = [(); core::mem::size_of::<sde_cdev>()];
const _: [(); 8] = [(); core::mem::align_of::<sde_cdev>()];
const _: [(); 0] = [(); core::mem::offset_of!(sde_cdev, notifier_head)];
const _: [(); 40] = [(); core::mem::offset_of!(sde_cdev, cdev)];
const _: [(); 48] = [(); core::mem::offset_of!(sde_cdev, bd)];
const _: [(); 56] = [(); core::mem::offset_of!(sde_cdev, thermal_state)];
const _: [(); 64] = [(); core::mem::offset_of!(sde_cdev, cdev_sf)];

// kernel-abi | clang sizeof=4664 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sde_connector {
    pub base: drm_connector, // offset=0
    pub connector_type: i32, // offset=2392
    _pad_0: [u8; 4],
    pub encoder: *mut drm_encoder, // offset=2400
    _pad_1: [u8; 8],
    pub display: *mut core::ffi::c_void, // offset=2416
    pub drv_panel: *mut core::ffi::c_void, // offset=2424
    _pad_2: [u8; 72],
    pub ops: sde_connector_ops, // offset=2504
    _pad_3: [u8; 24],
    pub property_info: msm_property_info, // offset=2912
    _pad_4: [u8; 832],
    pub blob_mi_mode_info: *mut drm_property_blob, // offset=3848
    _pad_5: [u8; 228],
    pub panel_dead: bool, // offset=4084
    _pad_6: [u8; 119],
    pub lm_mask: u32, // offset=4204
    _pad_7: [u8; 64],
    pub colorspace_updated: bool, // offset=4272
    _pad_8: [u8; 391],
}
unsafe impl Sync for sde_connector {}
const _: [(); 4664] = [(); core::mem::size_of::<sde_connector>()];
const _: [(); 8] = [(); core::mem::align_of::<sde_connector>()];
const _: [(); 0] = [(); core::mem::offset_of!(sde_connector, base)];
const _: [(); 2392] = [(); core::mem::offset_of!(sde_connector, connector_type)];
const _: [(); 2400] = [(); core::mem::offset_of!(sde_connector, encoder)];
const _: [(); 2416] = [(); core::mem::offset_of!(sde_connector, display)];
const _: [(); 2424] = [(); core::mem::offset_of!(sde_connector, drv_panel)];
const _: [(); 2504] = [(); core::mem::offset_of!(sde_connector, ops)];
const _: [(); 2912] = [(); core::mem::offset_of!(sde_connector, property_info)];
const _: [(); 3848] = [(); core::mem::offset_of!(sde_connector, blob_mi_mode_info)];
const _: [(); 4084] = [(); core::mem::offset_of!(sde_connector, panel_dead)];
const _: [(); 4204] = [(); core::mem::offset_of!(sde_connector, lm_mask)];
const _: [(); 4272] = [(); core::mem::offset_of!(sde_connector, colorspace_updated)];

// kernel-abi | clang sizeof=40 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct sde_connector_dyn_hdr_metadata {
    _pad_0: [u8; 36],
    pub dynamic_hdr_update: bool, // offset=36
    _pad_1: [u8; 3],
}
unsafe impl Sync for sde_connector_dyn_hdr_metadata {}
const _: [(); 40] = [(); core::mem::size_of::<sde_connector_dyn_hdr_metadata>()];
const _: [(); 4] = [(); core::mem::align_of::<sde_connector_dyn_hdr_metadata>()];
const _: [(); 36] = [(); core::mem::offset_of!(sde_connector_dyn_hdr_metadata, dynamic_hdr_update)];

// kernel-abi | clang sizeof=384 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sde_connector_ops {
    _pad_0: [u8; 40],
    pub update_pps: Option<unsafe extern "C" fn(*mut drm_connector, *mut u8, *mut core::ffi::c_void) -> i32>, // offset=40
    _pad_1: [u8; 32],
    pub get_mode_info: Option<unsafe extern "C" fn(*mut drm_connector, *const drm_display_mode, *mut msm_sub_mode, *mut msm_mode_info, *mut core::ffi::c_void, *const msm_resource_caps_info) -> i32>, // offset=80
    _pad_2: [u8; 296],
}
unsafe impl Sync for sde_connector_ops {}
const _: [(); 384] = [(); core::mem::size_of::<sde_connector_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<sde_connector_ops>()];
const _: [(); 40] = [(); core::mem::offset_of!(sde_connector_ops, update_pps)];
const _: [(); 80] = [(); core::mem::offset_of!(sde_connector_ops, get_mode_info)];

// kernel-abi | clang sizeof=4000 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sde_connector_state {
    _pad_0: [u8; 2224],
    pub mode_info: msm_mode_info, // offset=2224
    pub hdr_meta: drm_msm_ext_hdr_metadata, // offset=3152
    pub dyn_hdr_meta: sde_connector_dyn_hdr_metadata, // offset=3232
    _pad_1: [u8; 728],
}
unsafe impl Sync for sde_connector_state {}
const _: [(); 4000] = [(); core::mem::size_of::<sde_connector_state>()];
const _: [(); 8] = [(); core::mem::align_of::<sde_connector_state>()];
const _: [(); 2224] = [(); core::mem::offset_of!(sde_connector_state, mode_info)];
const _: [(); 3152] = [(); core::mem::offset_of!(sde_connector_state, hdr_meta)];
const _: [(); 3232] = [(); core::mem::offset_of!(sde_connector_state, dyn_hdr_meta)];

// module-local | clang sizeof=786496 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sde_dbg_evtlog {
    pub logs: [sde_dbg_evtlog_log; 8192], // offset=0
    pub first: u32, // offset=786432
    pub last: atomic_t, // offset=786436
    pub last_dump: u32, // offset=786440
    pub curr: atomic_t, // offset=786444
    pub next: u32, // offset=786448
    pub enable: u32, // offset=786452
    pub dump_mode: u32, // offset=786456
    _pad_0: [u8; 4],
    pub dumped_evtlog: *mut u8, // offset=786464
    pub log_size: u32, // offset=786472
    pub spin_lock: spinlock, // offset=786476
    pub filter_list: list_head, // offset=786480
}
unsafe impl Sync for sde_dbg_evtlog {}
const _: [(); 786496] = [(); core::mem::size_of::<sde_dbg_evtlog>()];
const _: [(); 8] = [(); core::mem::align_of::<sde_dbg_evtlog>()];
const _: [(); 0] = [(); core::mem::offset_of!(sde_dbg_evtlog, logs)];
const _: [(); 786432] = [(); core::mem::offset_of!(sde_dbg_evtlog, first)];
const _: [(); 786436] = [(); core::mem::offset_of!(sde_dbg_evtlog, last)];
const _: [(); 786440] = [(); core::mem::offset_of!(sde_dbg_evtlog, last_dump)];
const _: [(); 786444] = [(); core::mem::offset_of!(sde_dbg_evtlog, curr)];
const _: [(); 786448] = [(); core::mem::offset_of!(sde_dbg_evtlog, next)];
const _: [(); 786452] = [(); core::mem::offset_of!(sde_dbg_evtlog, enable)];
const _: [(); 786456] = [(); core::mem::offset_of!(sde_dbg_evtlog, dump_mode)];
const _: [(); 786464] = [(); core::mem::offset_of!(sde_dbg_evtlog, dumped_evtlog)];
const _: [(); 786472] = [(); core::mem::offset_of!(sde_dbg_evtlog, log_size)];
const _: [(); 786476] = [(); core::mem::offset_of!(sde_dbg_evtlog, spin_lock)];
const _: [(); 786480] = [(); core::mem::offset_of!(sde_dbg_evtlog, filter_list)];

// module-local | clang sizeof=96 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sde_dbg_evtlog_log {
    pub time: i64, // offset=0
    pub name: *const u8, // offset=8
    pub line: i32, // offset=16
    pub data: [u32; 15], // offset=20
    pub data_cnt: u32, // offset=80
    pub pid: i32, // offset=84
    pub cpu: u8, // offset=88
    _pad_0: [u8; 7],
}
unsafe impl Sync for sde_dbg_evtlog_log {}
const _: [(); 96] = [(); core::mem::size_of::<sde_dbg_evtlog_log>()];
const _: [(); 8] = [(); core::mem::align_of::<sde_dbg_evtlog_log>()];
const _: [(); 0] = [(); core::mem::offset_of!(sde_dbg_evtlog_log, time)];
const _: [(); 8] = [(); core::mem::offset_of!(sde_dbg_evtlog_log, name)];
const _: [(); 16] = [(); core::mem::offset_of!(sde_dbg_evtlog_log, line)];
const _: [(); 20] = [(); core::mem::offset_of!(sde_dbg_evtlog_log, data)];
const _: [(); 80] = [(); core::mem::offset_of!(sde_dbg_evtlog_log, data_cnt)];
const _: [(); 84] = [(); core::mem::offset_of!(sde_dbg_evtlog_log, pid)];
const _: [(); 88] = [(); core::mem::offset_of!(sde_dbg_evtlog_log, cpu)];

// kernel-abi | clang sizeof=216 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sde_edid_ctrl {
    pub edid: *mut edid, // offset=0
    _pad_0: [u8; 3],
    pub audio_data_block: [u8; 150], // offset=11
    _pad_1: [u8; 3],
    pub adb_size: i32, // offset=164
    pub spkr_alloc_data_block: [u8; 3], // offset=168
    _pad_2: [u8; 1],
    pub sadb_size: i32, // offset=172
    _pad_3: [u8; 40],
}
unsafe impl Sync for sde_edid_ctrl {}
const _: [(); 216] = [(); core::mem::size_of::<sde_edid_ctrl>()];
const _: [(); 8] = [(); core::mem::align_of::<sde_edid_ctrl>()];
const _: [(); 0] = [(); core::mem::offset_of!(sde_edid_ctrl, edid)];
const _: [(); 11] = [(); core::mem::offset_of!(sde_edid_ctrl, audio_data_block)];
const _: [(); 164] = [(); core::mem::offset_of!(sde_edid_ctrl, adb_size)];
const _: [(); 168] = [(); core::mem::offset_of!(sde_edid_ctrl, spkr_alloc_data_block)];
const _: [(); 172] = [(); core::mem::offset_of!(sde_edid_ctrl, sadb_size)];

// kernel-abi | clang sizeof=2888 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sde_encoder_phys {
    pub parent: *mut drm_encoder, // offset=0
    _pad_0: [u8; 2880],
}
unsafe impl Sync for sde_encoder_phys {}
const _: [(); 2888] = [(); core::mem::size_of::<sde_encoder_phys>()];
const _: [(); 8] = [(); core::mem::align_of::<sde_encoder_phys>()];
const _: [(); 0] = [(); core::mem::offset_of!(sde_encoder_phys, parent)];

// kernel-abi | clang sizeof=4616 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sde_encoder_virt {
    _pad_0: [u8; 608],
    pub disp_info: msm_display_info, // offset=608
    _pad_1: [u8; 2800],
    pub mode_info: msm_mode_info, // offset=3560
    _pad_2: [u8; 128],
}
unsafe impl Sync for sde_encoder_virt {}
const _: [(); 4616] = [(); core::mem::size_of::<sde_encoder_virt>()];
const _: [(); 8] = [(); core::mem::align_of::<sde_encoder_virt>()];
const _: [(); 608] = [(); core::mem::offset_of!(sde_encoder_virt, disp_info)];
const _: [(); 3560] = [(); core::mem::offset_of!(sde_encoder_virt, mode_info)];

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct sde_hdcp_ops {
    _pad_0: [u8; 104],
}
unsafe impl Sync for sde_hdcp_ops {}
const _: [(); 104] = [(); core::mem::size_of::<sde_hdcp_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<sde_hdcp_ops>()];

// kernel-abi | clang sizeof=5976 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct sde_kms {
    _pad_0: [u8; 5976],
}
unsafe impl Sync for sde_kms {}
const _: [(); 5976] = [(); core::mem::size_of::<sde_kms>()];
const _: [(); 8] = [(); core::mem::align_of::<sde_kms>()];

// kernel-abi | clang sizeof=16396 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sde_kms_info {
    pub data: [u8; 16384], // offset=0
    pub len: u32, // offset=16384
    _pad_0: [u8; 8],
}
unsafe impl Sync for sde_kms_info {}
const _: [(); 16396] = [(); core::mem::size_of::<sde_kms_info>()];
const _: [(); 4] = [(); core::mem::align_of::<sde_kms_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(sde_kms_info, data)];
const _: [(); 16384] = [(); core::mem::offset_of!(sde_kms_info, len)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sde_power_bus_scaling_data {
    pub ab: u64, // offset=0
    pub ib: u64, // offset=8
}
unsafe impl Sync for sde_power_bus_scaling_data {}
const _: [(); 16] = [(); core::mem::size_of::<sde_power_bus_scaling_data>()];
const _: [(); 8] = [(); core::mem::align_of::<sde_power_bus_scaling_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(sde_power_bus_scaling_data, ab)];
const _: [(); 8] = [(); core::mem::offset_of!(sde_power_bus_scaling_data, ib)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sde_power_data_bus_handle {
    pub data_bus_hdl: [*mut icc_path; 2], // offset=0
    pub curr_val: sde_power_bus_scaling_data, // offset=16
    pub data_paths_cnt: u32, // offset=32
    pub bus_active_only: bool, // offset=36
    _pad_0: [u8; 3],
}
unsafe impl Sync for sde_power_data_bus_handle {}
const _: [(); 40] = [(); core::mem::size_of::<sde_power_data_bus_handle>()];
const _: [(); 8] = [(); core::mem::align_of::<sde_power_data_bus_handle>()];
const _: [(); 0] = [(); core::mem::offset_of!(sde_power_data_bus_handle, data_bus_hdl)];
const _: [(); 16] = [(); core::mem::offset_of!(sde_power_data_bus_handle, curr_val)];
const _: [(); 32] = [(); core::mem::offset_of!(sde_power_data_bus_handle, data_paths_cnt)];
const _: [(); 36] = [(); core::mem::offset_of!(sde_power_data_bus_handle, bus_active_only)];

// kernel-abi | clang sizeof=448 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sde_power_handle {
    pub mp: dss_module_power, // offset=0
    pub phandle_lock: mutex, // offset=48
    pub dev: *mut device, // offset=72
    pub reg_bus_handle: sde_power_reg_bus_handle, // offset=80
    pub data_bus_handle: [sde_power_data_bus_handle; 4], // offset=160
    pub event_list: list_head, // offset=320
    pub last_event_handled: u32, // offset=336
    _pad_0: [u8; 4],
    pub rsc_client: *mut sde_rsc_client, // offset=344
    pub rsc_client_init: bool, // offset=352
    pub mmrm_enable: bool, // offset=353
    _pad_1: [u8; 6],
    pub ib_quota: [u64; 4], // offset=360
    pub hw_fence_enable: bool, // offset=392
    _pad_2: [u8; 7],
    pub mmrm_reserve: sde_power_mmrm_reserve, // offset=400
    pub wakelock_count: atomic_t, // offset=440
    _pad_3: [u8; 4],
}
unsafe impl Sync for sde_power_handle {}
const _: [(); 448] = [(); core::mem::size_of::<sde_power_handle>()];
const _: [(); 8] = [(); core::mem::align_of::<sde_power_handle>()];
const _: [(); 0] = [(); core::mem::offset_of!(sde_power_handle, mp)];
const _: [(); 48] = [(); core::mem::offset_of!(sde_power_handle, phandle_lock)];
const _: [(); 72] = [(); core::mem::offset_of!(sde_power_handle, dev)];
const _: [(); 80] = [(); core::mem::offset_of!(sde_power_handle, reg_bus_handle)];
const _: [(); 160] = [(); core::mem::offset_of!(sde_power_handle, data_bus_handle)];
const _: [(); 320] = [(); core::mem::offset_of!(sde_power_handle, event_list)];
const _: [(); 336] = [(); core::mem::offset_of!(sde_power_handle, last_event_handled)];
const _: [(); 344] = [(); core::mem::offset_of!(sde_power_handle, rsc_client)];
const _: [(); 352] = [(); core::mem::offset_of!(sde_power_handle, rsc_client_init)];
const _: [(); 353] = [(); core::mem::offset_of!(sde_power_handle, mmrm_enable)];
const _: [(); 360] = [(); core::mem::offset_of!(sde_power_handle, ib_quota)];
const _: [(); 392] = [(); core::mem::offset_of!(sde_power_handle, hw_fence_enable)];
const _: [(); 400] = [(); core::mem::offset_of!(sde_power_handle, mmrm_reserve)];
const _: [(); 440] = [(); core::mem::offset_of!(sde_power_handle, wakelock_count)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sde_power_mmrm_reserve {
    pub clk_name: [u8; 32], // offset=0
    pub clk_rate: u64, // offset=32
}
unsafe impl Sync for sde_power_mmrm_reserve {}
const _: [(); 40] = [(); core::mem::size_of::<sde_power_mmrm_reserve>()];
const _: [(); 8] = [(); core::mem::align_of::<sde_power_mmrm_reserve>()];
const _: [(); 0] = [(); core::mem::offset_of!(sde_power_mmrm_reserve, clk_name)];
const _: [(); 32] = [(); core::mem::offset_of!(sde_power_mmrm_reserve, clk_rate)];

// module-local | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sde_power_reg_bus_handle {
    pub reg_bus_hdl: *mut icc_path, // offset=0
    pub curr_idx: u32, // offset=8
    _pad_0: [u8; 4],
    pub scale_table: [sde_power_bus_scaling_data; 4], // offset=16
}
unsafe impl Sync for sde_power_reg_bus_handle {}
const _: [(); 80] = [(); core::mem::size_of::<sde_power_reg_bus_handle>()];
const _: [(); 8] = [(); core::mem::align_of::<sde_power_reg_bus_handle>()];
const _: [(); 0] = [(); core::mem::offset_of!(sde_power_reg_bus_handle, reg_bus_hdl)];
const _: [(); 8] = [(); core::mem::offset_of!(sde_power_reg_bus_handle, curr_idx)];
const _: [(); 16] = [(); core::mem::offset_of!(sde_power_reg_bus_handle, scale_table)];

// module-local | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sde_rsc_client { _opaque: [u8; 0] }
unsafe impl Sync for sde_rsc_client {}

// kernel-abi | clang sizeof=112 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct seq_file {
    _pad_0: [u8; 104],
    pub private: *mut core::ffi::c_void, // offset=104
}
unsafe impl Sync for seq_file {}
const _: [(); 112] = [(); core::mem::size_of::<seq_file>()];
const _: [(); 8] = [(); core::mem::align_of::<seq_file>()];
const _: [(); 104] = [(); core::mem::offset_of!(seq_file, private)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sg_table {
    pub sgl: *mut scatterlist, // offset=0
    pub nents: u32, // offset=8
    pub orig_nents: u32, // offset=12
}
unsafe impl Sync for sg_table {}
const _: [(); 16] = [(); core::mem::size_of::<sg_table>()];
const _: [(); 8] = [(); core::mem::align_of::<sg_table>()];
const _: [(); 0] = [(); core::mem::offset_of!(sg_table, sgl)];
const _: [(); 8] = [(); core::mem::offset_of!(sg_table, nents)];
const _: [(); 12] = [(); core::mem::offset_of!(sg_table, orig_nents)];

// kernel-abi | clang sizeof=128 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct shrinker {
    _pad_0: [u8; 128],
}
unsafe impl Sync for shrinker {}
const _: [(); 128] = [(); core::mem::size_of::<shrinker>()];
const _: [(); 8] = [(); core::mem::align_of::<shrinker>()];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spinlock {
    pub rlock: raw_spinlock, // offset=0
}
unsafe impl Sync for spinlock {}
const _: [(); 4] = [(); core::mem::size_of::<spinlock>()];
const _: [(); 4] = [(); core::mem::align_of::<spinlock>()];
const _: [(); 0] = [(); core::mem::offset_of!(spinlock, rlock)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct static_key {
    _pad_0: [u8; 16],
}
unsafe impl Sync for static_key {}
const _: [(); 16] = [(); core::mem::size_of::<static_key>()];
const _: [(); 8] = [(); core::mem::align_of::<static_key>()];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct static_key_false {
    pub key: static_key, // offset=0
}
unsafe impl Sync for static_key_false {}
const _: [(); 16] = [(); core::mem::size_of::<static_key_false>()];
const _: [(); 8] = [(); core::mem::align_of::<static_key_false>()];
const _: [(); 0] = [(); core::mem::offset_of!(static_key_false, key)];

// kernel-abi | clang sizeof=3968 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct task_struct {
    _pad_0: [u8; 24],
    pub __state: u32, // offset=24
    _pad_1: [u8; 1316],
    pub pid: i32, // offset=1344
    pub tgid: i32, // offset=1348
    _pad_2: [u8; 48],
    pub group_leader: *mut task_struct, // offset=1400
    _pad_3: [u8; 408],
    pub comm: [u8; 16], // offset=1816
    _pad_4: [u8; 2136],
}
unsafe impl Sync for task_struct {}
const _: [(); 3968] = [(); core::mem::size_of::<task_struct>()];
const _: [(); 64] = [(); core::mem::align_of::<task_struct>()];
const _: [(); 24] = [(); core::mem::offset_of!(task_struct, __state)];
const _: [(); 1344] = [(); core::mem::offset_of!(task_struct, pid)];
const _: [(); 1348] = [(); core::mem::offset_of!(task_struct, tgid)];
const _: [(); 1400] = [(); core::mem::offset_of!(task_struct, group_leader)];
const _: [(); 1816] = [(); core::mem::offset_of!(task_struct, comm)];

// kernel-abi | clang sizeof=952 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct thermal_cooling_device {
    _pad_0: [u8; 848],
    pub devdata: *mut core::ffi::c_void, // offset=848
    _pad_1: [u8; 96],
}
unsafe impl Sync for thermal_cooling_device {}
const _: [(); 952] = [(); core::mem::size_of::<thermal_cooling_device>()];
const _: [(); 8] = [(); core::mem::align_of::<thermal_cooling_device>()];
const _: [(); 848] = [(); core::mem::offset_of!(thermal_cooling_device, devdata)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct thermal_cooling_device_ops {
    pub get_max_state: Option<unsafe extern "C" fn(*mut thermal_cooling_device, *mut u64) -> i32>, // offset=0
    pub get_cur_state: Option<unsafe extern "C" fn(*mut thermal_cooling_device, *mut u64) -> i32>, // offset=8
    pub set_cur_state: Option<unsafe extern "C" fn(*mut thermal_cooling_device, u64) -> i32>, // offset=16
    _pad_0: [u8; 24],
}
unsafe impl Sync for thermal_cooling_device_ops {}
const _: [(); 48] = [(); core::mem::size_of::<thermal_cooling_device_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<thermal_cooling_device_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(thermal_cooling_device_ops, get_max_state)];
const _: [(); 8] = [(); core::mem::offset_of!(thermal_cooling_device_ops, get_cur_state)];
const _: [(); 16] = [(); core::mem::offset_of!(thermal_cooling_device_ops, set_cur_state)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct timer_list {
    _pad_0: [u8; 24],
    pub function: Option<unsafe extern "C" fn(*mut timer_list)>, // offset=24
    _pad_1: [u8; 8],
}
unsafe impl Sync for timer_list {}
const _: [(); 40] = [(); core::mem::size_of::<timer_list>()];
const _: [(); 8] = [(); core::mem::align_of::<timer_list>()];
const _: [(); 24] = [(); core::mem::offset_of!(timer_list, function)];

// kernel-abi | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct tracepoint {
    _pad_0: [u8; 8],
    pub key: static_key_false, // offset=8
    _pad_1: [u8; 48],
}
unsafe impl Sync for tracepoint {}
const _: [(); 72] = [(); core::mem::size_of::<tracepoint>()];
const _: [(); 8] = [(); core::mem::align_of::<tracepoint>()];
const _: [(); 8] = [(); core::mem::offset_of!(tracepoint, key)];

// kernel-abi | clang sizeof=192 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct vm_area_struct {
    pub vm_start: u64, // offset=0
    _pad_0: [u8; 16],
    pub vm_page_prot: pgprot_t, // offset=24
    pub vm_flags: u64, // offset=32
    _pad_1: [u8; 40],
    pub vm_pgoff: u64, // offset=80
    _pad_2: [u8; 8],
    pub vm_private_data: *mut core::ffi::c_void, // offset=96
    _pad_3: [u8; 88],
}
unsafe impl Sync for vm_area_struct {}
const _: [(); 192] = [(); core::mem::size_of::<vm_area_struct>()];
const _: [(); 64] = [(); core::mem::align_of::<vm_area_struct>()];
const _: [(); 0] = [(); core::mem::offset_of!(vm_area_struct, vm_start)];
const _: [(); 24] = [(); core::mem::offset_of!(vm_area_struct, vm_page_prot)];
const _: [(); 32] = [(); core::mem::offset_of!(vm_area_struct, vm_flags)];
const _: [(); 80] = [(); core::mem::offset_of!(vm_area_struct, vm_pgoff)];
const _: [(); 96] = [(); core::mem::offset_of!(vm_area_struct, vm_private_data)];

// kernel-abi | clang sizeof=112 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct vm_fault {
    pub vma: *mut vm_area_struct, // offset=0
    _pad_0: [u8; 16],
    pub address: u64, // offset=24
    _pad_1: [u8; 80],
}
unsafe impl Sync for vm_fault {}
const _: [(); 112] = [(); core::mem::size_of::<vm_fault>()];
const _: [(); 8] = [(); core::mem::align_of::<vm_fault>()];
const _: [(); 0] = [(); core::mem::offset_of!(vm_fault, vma)];
const _: [(); 24] = [(); core::mem::offset_of!(vm_fault, address)];

// kernel-abi | clang sizeof=120 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct vm_operations_struct {
    pub open: Option<unsafe extern "C" fn(*mut vm_area_struct)>, // offset=0
    pub close: Option<unsafe extern "C" fn(*mut vm_area_struct)>, // offset=8
    _pad_0: [u8; 32],
    pub fault: Option<unsafe extern "C" fn(*mut vm_fault) -> u32>, // offset=48
    _pad_1: [u8; 64],
}
unsafe impl Sync for vm_operations_struct {}
const _: [(); 120] = [(); core::mem::size_of::<vm_operations_struct>()];
const _: [(); 8] = [(); core::mem::align_of::<vm_operations_struct>()];
const _: [(); 0] = [(); core::mem::offset_of!(vm_operations_struct, open)];
const _: [(); 8] = [(); core::mem::offset_of!(vm_operations_struct, close)];
const _: [(); 48] = [(); core::mem::offset_of!(vm_operations_struct, fault)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wait_queue_entry {
    pub flags: u32, // offset=0
    _pad_0: [u8; 4],
    pub private: *mut core::ffi::c_void, // offset=8
    pub func: Option<unsafe extern "C" fn(*mut wait_queue_entry, u32, i32, *mut core::ffi::c_void) -> i32>, // offset=16
    pub entry: list_head, // offset=24
}
unsafe impl Sync for wait_queue_entry {}
const _: [(); 40] = [(); core::mem::size_of::<wait_queue_entry>()];
const _: [(); 8] = [(); core::mem::align_of::<wait_queue_entry>()];
const _: [(); 0] = [(); core::mem::offset_of!(wait_queue_entry, flags)];
const _: [(); 8] = [(); core::mem::offset_of!(wait_queue_entry, private)];
const _: [(); 16] = [(); core::mem::offset_of!(wait_queue_entry, func)];
const _: [(); 24] = [(); core::mem::offset_of!(wait_queue_entry, entry)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct wait_queue_head {
    pub lock: spinlock, // offset=0
    _pad_0: [u8; 20],
}
unsafe impl Sync for wait_queue_head {}
const _: [(); 24] = [(); core::mem::size_of::<wait_queue_head>()];
const _: [(); 8] = [(); core::mem::align_of::<wait_queue_head>()];
const _: [(); 0] = [(); core::mem::offset_of!(wait_queue_head, lock)];

// kernel-abi | clang sizeof=192 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct wakeup_source {
    _pad_0: [u8; 192],
}
unsafe impl Sync for wakeup_source {}
const _: [(); 192] = [(); core::mem::size_of::<wakeup_source>()];
const _: [(); 8] = [(); core::mem::align_of::<wakeup_source>()];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct work_struct {
    pub data: atomic64_t, // offset=0
    pub entry: list_head, // offset=8
    pub func: Option<unsafe extern "C" fn(*mut work_struct)>, // offset=24
}
unsafe impl Sync for work_struct {}
const _: [(); 32] = [(); core::mem::size_of::<work_struct>()];
const _: [(); 8] = [(); core::mem::align_of::<work_struct>()];
const _: [(); 0] = [(); core::mem::offset_of!(work_struct, data)];
const _: [(); 8] = [(); core::mem::offset_of!(work_struct, entry)];
const _: [(); 24] = [(); core::mem::offset_of!(work_struct, func)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct workqueue_struct { _opaque: [u8; 0] }
unsafe impl Sync for workqueue_struct {}

pub type mi_display_pwrkey_callback = Option<unsafe extern "C" fn(i32) -> i32>;
