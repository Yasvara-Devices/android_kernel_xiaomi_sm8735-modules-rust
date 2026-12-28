// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum AVAIL_ADDR
pub const EVENT_BUF_ADDR: u32 = 1164288 as u32;
pub const RAW_PIPE0_ADDR: u32 = 1094144 as u32;
pub const RAW_PIPE1_ADDR: u32 = 1094144 as u32;
pub const BASELINE_ADDR: u32 = 1089024 as u32;
pub const BASELINE_BTN_ADDR: u32 = 0 as u32;
pub const DIFF_PIPE0_ADDR: u32 = 1212736 as u32;
pub const DIFF_PIPE1_ADDR: u32 = 1217856 as u32;
pub const RAW_BTN_PIPE0_ADDR: u32 = 0 as u32;
pub const RAW_BTN_PIPE1_ADDR: u32 = 0 as u32;
pub const DIFF_BTN_PIPE0_ADDR: u32 = 0 as u32;
pub const DIFF_BTN_PIPE1_ADDR: u32 = 0 as u32;
pub const PEN_2D_BL_TIP_X_ADDR: u32 = 1112384 as u32;
pub const PEN_2D_BL_TIP_Y_ADDR: u32 = 1113408 as u32;
pub const PEN_2D_BL_RING_X_ADDR: u32 = 1114432 as u32;
pub const PEN_2D_BL_RING_Y_ADDR: u32 = 1115456 as u32;
pub const PEN_2D_DIFF_TIP_X_ADDR: u32 = 1118528 as u32;
pub const PEN_2D_DIFF_TIP_Y_ADDR: u32 = 1119552 as u32;
pub const PEN_2D_DIFF_RING_X_ADDR: u32 = 1120576 as u32;
pub const PEN_2D_DIFF_RING_Y_ADDR: u32 = 1121600 as u32;
pub const PEN_2D_RAW_TIP_X_ADDR: u32 = 1207808 as u32;
pub const PEN_2D_RAW_TIP_Y_ADDR: u32 = 1208848 as u32;
pub const PEN_2D_RAW_RING_X_ADDR: u32 = 1209888 as u32;
pub const PEN_2D_RAW_RING_Y_ADDR: u32 = 1210928 as u32;
pub const PEN_1D_DIFF_TIP_X_ADDR: u32 = 1211968 as u32;
pub const PEN_1D_DIFF_TIP_Y_ADDR: u32 = 1212096 as u32;
pub const PEN_1D_DIFF_RING_X_ADDR: u32 = 1212224 as u32;
pub const PEN_1D_DIFF_RING_Y_ADDR: u32 = 1212352 as u32;
pub const ENB_CASC_REG_ADDR: u32 = 2076972 as u32;
pub const MMAP_HISTORY_EVENT0: u32 = 1186556 as u32;
pub const MMAP_HISTORY_EVENT1: u32 = 1186620 as u32;
pub const MMAP_HISTORY_EVENT0_ICS: u32 = 1186688 as u32;
pub const MMAP_HISTORY_EVENT1_ICS: u32 = 1186752 as u32;
pub const BOOT_RDY_ADDR: u32 = 2077965 as u32;
pub const ACI_ERR_CLR_ADDR: u32 = 2078213 as u32;
pub const TX_AUTO_COPY_EN: u32 = 2083109 as u32;
pub const SPI_DMA_TX_INFO: u32 = 2083092 as u32;
pub const BLD_LENGTH_ADDR: u32 = 2078008 as u32;
pub const ILM_LENGTH_ADDR: u32 = 2077976 as u32;
pub const DLM_LENGTH_ADDR: u32 = 2078000 as u32;
pub const BLD_DES_ADDR: u32 = 2077972 as u32;
pub const ILM_DES_ADDR: u32 = 2077992 as u32;
pub const DLM_DES_ADDR: u32 = 2077996 as u32;
pub const G_ILM_CHECKSUM_ADDR: u32 = 2077952 as u32;
pub const G_DLM_CHECKSUM_ADDR: u32 = 2077956 as u32;
pub const R_ILM_CHECKSUM_ADDR: u32 = 2077984 as u32;
pub const R_DLM_CHECKSUM_ADDR: u32 = 2077988 as u32;
pub const DMA_CRC_EN_ADDR: u32 = 2078006 as u32;
pub const BLD_ILM_DLM_CRC_ADDR: u32 = 2078003 as u32;
pub const DMA_CRC_FLAG_ADDR: u32 = 2078004 as u32;
pub const XM_HTC_POLL_INFO_ADDR: u32 = 1086424 as u32;

// enum NVT_SPI_RW
pub const NVTWRITE: u32 = 0 as u32;
pub const NVTREAD: u32 = 1 as u32;

// enum RST_COMPLETE_STATE
pub const RESET_STATE_INIT: u32 = 160 as u32;
pub const RESET_STATE_REK: u32 = 161 as u32;
pub const RESET_STATE_REK_FINISH: u32 = 162 as u32;
pub const RESET_STATE_NORMAL_RUN: u32 = 163 as u32;
pub const RESET_STATE_MAX: u32 = 175 as u32;

// enum common_data_cmd
pub const SET_CUR_VALUE: u32 = 0 as u32;
pub const GET_CUR_VALUE: u32 = 1 as u32;
pub const GET_DEF_VALUE: u32 = 2 as u32;
pub const GET_MIN_VALUE: u32 = 3 as u32;
pub const GET_MAX_VALUE: u32 = 4 as u32;
pub const GET_MODE_VALUE: u32 = 5 as u32;
pub const RESET_MODE: u32 = 6 as u32;
pub const SET_LONG_VALUE: u32 = 7 as u32;
pub const SET_THP_IC_CUR_VALUE: u32 = 8 as u32;
pub const GET_THP_IC_CUR_VALUE: u32 = 9 as u32;
pub const SET_CMD_FOR_THP: u32 = 10 as u32;
pub const SET_CMD_FOR_DRIVER: u32 = 11 as u32;

// enum common_data_mode
pub const Touch_Game_Mode: u32 = 0 as u32;
pub const Touch_Active_MODE: u32 = 1 as u32;
pub const Touch_UP_THRESHOLD: u32 = 2 as u32;
pub const Touch_Tolerance: u32 = 3 as u32;
pub const Touch_Aim_Sensitivity: u32 = 4 as u32;
pub const Touch_Tap_Stability: u32 = 5 as u32;
pub const Touch_Expert_Mode: u32 = 6 as u32;
pub const Touch_Edge_Filter: u32 = 7 as u32;
pub const Touch_Panel_Orientation: u32 = 8 as u32;
pub const Touch_Report_Rate: u32 = 9 as u32;
pub const Touch_Fod_Enable: u32 = 10 as u32;
pub const Touch_Aod_Enable: u32 = 11 as u32;
pub const Touch_Resist_RF: u32 = 12 as u32;
pub const Touch_Idle_Time: u32 = 13 as u32;
pub const Touch_Doubletap_Mode: u32 = 14 as u32;
pub const Touch_Grip_Mode: u32 = 15 as u32;
pub const Touch_FodIcon_Enable: u32 = 16 as u32;
pub const Touch_Nonui_Mode: u32 = 17 as u32;
pub const Touch_Debug_Level: u32 = 18 as u32;
pub const Touch_Power_Status: u32 = 19 as u32;
pub const Touch_Stylus_Enable: u32 = 20 as u32;
pub const Touch_Performance_Mode: u32 = 21 as u32;
pub const Touch_Stylus_Hopping_Mode: u32 = 22 as u32;
pub const Touch_Passive_Pen_Mode: u32 = 23 as u32;
pub const Touch_Stylus_Quick_Note_Mode: u32 = 24 as u32;
pub const Touch_Is_In_Input_Method: u32 = 25 as u32;
pub const Touch_Palm_Sensor: u32 = 26 as u32;
pub const Touch_Suspend: u32 = 27 as u32;
pub const Touch_Hand_Detect_Result: u32 = 28 as u32;
pub const Touch_Stylus_Sleep_Status: u32 = 29 as u32;
pub const Touch_Wakeup_Enable: u32 = 30 as u32;
pub const TOUCH_SENSOR_ENABLE: u32 = 31 as u32;
pub const Touch_Thp_Gesture_Type: u32 = 32 as u32;
pub const Touch_Stylus_Gamemode_Enable: u32 = 33 as u32;
pub const TOUCH_POWER_SAVE_MODE: u32 = 34 as u32;
pub const Touch_Fod_Setting: u32 = 35 as u32;
pub const TOUCH_STYLUS_PAINTAPP_ENABLE: u32 = 36 as u32;
pub const Touch_Fod_Longpress_Gesture: u32 = 37 as u32;
pub const Touch_Mode_NUM: u32 = 38 as u32;
pub const TOUCH_CLOUD_MODE_WATER_PROOF: u32 = 100 as u32;
pub const TOUCH_CLOUD_MODE_GLOVE_STATUS: u32 = 101 as u32;
pub const TOUCH_CLOUD_MODE_FILM_STATUS: u32 = 102 as u32;
pub const TOUCH_CLOUD_MODE_CLOSE_SCP_TP_MISTOUCH: u32 = 103 as u32;
pub const TOUCH_CLOUD_MODE_NUM: u32 = 104 as u32;
pub const TOUCH_MOTION_BASE: u32 = 200 as u32;
pub const Touch_Boost_EN: u32 = 200 as u32;
pub const Touch_Empty_Int: u32 = 201 as u32;
pub const Touch_Super_Report: u32 = 202 as u32;
pub const Touch_Idle_Scan_Rate: u32 = 203 as u32;
pub const Touch_Idle_THD: u32 = 204 as u32;
pub const Touch_Resolution: u32 = 205 as u32;
pub const Touch_Move_Jitter: u32 = 206 as u32;
pub const THP_Coor_Ai_Predict: u32 = 207 as u32;
pub const THP_Hot_Area_Type: u32 = 220 as u32;
pub const THP_Hot_Area_EN: u32 = 221 as u32;
pub const THP_CMD_BASE: u32 = 1000 as u32;
pub const THP_LOCK_SCAN_MODE: u32 = 1000 as u32;
pub const THP_FOD_DOWNUP_CTL: u32 = 1001 as u32;
pub const THP_SELF_CAP_SCAN: u32 = 1002 as u32;
pub const THP_REPORT_POINT_SWITCH: u32 = 1003 as u32;
pub const THP_HAL_INIT_READY: u32 = 1004 as u32;
pub const THP_HAL_BUILD_VERSION: u32 = 1005 as u32;
pub const THP_HAL_SAVE_DUMP: u32 = 1006 as u32;
pub const THP_HAL_MEMORY_DUMP: u32 = 1007 as u32;
pub const THP_PRINT_EN_VALUE: u32 = 1008 as u32;
pub const THP_HAL_VSYNC_MODE: u32 = 1009 as u32;
pub const THP_HAL_CHARGING_STATUS: u32 = 1010 as u32;
pub const THP_HAL_REPORT_RATE: u32 = 1011 as u32;
pub const THP_HAL_DISPLAY_FPS: u32 = 1012 as u32;
pub const THP_KNOCK_FRAME_COUNT: u32 = 1013 as u32;
pub const THP_HAL_DEBUG_LEVEL: u32 = 1014 as u32;
pub const THP_HAL_TOUCH_SENSOR: u32 = 1015 as u32;
pub const THP_CALIBRATION_EN: u32 = 1016 as u32;
pub const THP_SCAN_EN: u32 = 1017 as u32;
pub const THP_PRINT_RUN_INFOR: u32 = 1018 as u32;
pub const THP_BASE_TRACK_EN: u32 = 1019 as u32;
pub const THP_BASE_REFRESH_EN: u32 = 1020 as u32;
pub const THP_DIF_FILTER1_EN: u32 = 1021 as u32;
pub const THP_DIF_FILTER2_EN: u32 = 1022 as u32;
pub const THP_PALM_EN: u32 = 1023 as u32;
pub const THP_INTERRUPT_EN: u32 = 1024 as u32;
pub const THP_PEAK_MERGE_EN: u32 = 1025 as u32;
pub const THP_ALL_LOG_EN: u32 = 1026 as u32;
pub const THP_NEW_AGREEMENT_KEY: u32 = 1027 as u32;
pub const THP_ACTIVE_FLG: u32 = 1028 as u32;
pub const THP_SET_PARAMETER_FLG: u32 = 1029 as u32;
pub const THP_ARGUMENT_STRUCT_V: u32 = 1030 as u32;
pub const THP_PROJECT_NAME: u32 = 1031 as u32;
pub const THP_DRIVE_V: u32 = 1032 as u32;
pub const THP_ARGUMENT_V: u32 = 1033 as u32;
pub const THP_FW_V: u32 = 1034 as u32;
pub const THP_PRINT_RAW_EN: u32 = 1035 as u32;
pub const THP_IC_NAME: u32 = 1036 as u32;
pub const THP_X_RES: u32 = 1037 as u32;
pub const THP_Y_RES: u32 = 1038 as u32;
pub const THP_TX_NUM: u32 = 1039 as u32;
pub const THP_RX_NUM: u32 = 1040 as u32;
pub const THP_PRINT_DIF1_EN: u32 = 1041 as u32;
pub const THP_STANDARDT_RAW: u32 = 1042 as u32;
pub const THP_STANDARDT_DIF1: u32 = 1043 as u32;
pub const THP_STANDARDT_DIF2: u32 = 1044 as u32;
pub const THP_STANDARDT_BASE: u32 = 1045 as u32;
pub const THP_EXTEND_DATA_EN: u32 = 1046 as u32;
pub const THP_SCAN_VOLTAGE: u32 = 1047 as u32;
pub const THP_STANDARDT_COORDINATES: u32 = 1048 as u32;
pub const THP_BATCH_GET_PARAMETERS: u32 = 1049 as u32;
pub const THP_PRINT_COORDINATES_EN: u32 = 1050 as u32;
pub const THP_SMOOTH: u32 = 1051 as u32;
pub const THP_FIRST_JITTER: u32 = 1052 as u32;
pub const THP_MOVE_JITTER: u32 = 1053 as u32;
pub const THP_FIRST_THD: u32 = 1054 as u32;
pub const THP_UP_THD: u32 = 1055 as u32;
pub const THP_PRINT_DIF2_EN: u32 = 1056 as u32;
pub const THP_PRINT_BASE_EN: u32 = 1057 as u32;
pub const THP_SMOOTH_EN: u32 = 1058 as u32;
pub const THP_MOVE_JITTER_EN: u32 = 1059 as u32;
pub const THP_PROJECT_ID: u32 = 1060 as u32;
pub const THP_LANDLOCK_EN: u32 = 1061 as u32;
pub const THP_FW_REST: u32 = 1062 as u32;
pub const THP_TOUCH_IC_REST: u32 = 1063 as u32;
pub const THP_PRINT_DATA: u32 = 1064 as u32;
pub const THP_REPORT_CLOSE_EN: u32 = 1065 as u32;
pub const THP_SAVE_RAW_EN: u32 = 1066 as u32;
pub const THP_SAVE_DIF_EN: u32 = 1067 as u32;
pub const THP_NORMALIZE_STUDY_SCAN: u32 = 1068 as u32;
pub const THP_NORMALIZE_K_REQUEST: u32 = 1069 as u32;
pub const THP_NORMALIZE_B_REQUEST: u32 = 1070 as u32;
pub const THP_IDLE_BASALINE_UPDATE: u32 = 1071 as u32;
pub const THP_TOUCH_SENSOR_CTRL: u32 = 1072 as u32;
pub const Touch_Test_Preset_Point: u32 = 1073 as u32;
pub const Touch_Test_Test_Mode: u32 = 1074 as u32;
pub const Touch_Test_Result: u32 = 1075 as u32;
pub const Touch_THP_Dump: u32 = 1076 as u32;
pub const THP_IC_FRAME_LOG_LEVE: u32 = 1077 as u32;
pub const THP_GET_FRAME_DATA_B: u32 = 1078 as u32;
pub const Touch_THP_Breakline_Mode: u32 = 1079 as u32;
pub const Touch_THP_Breakline_Result: u32 = 1080 as u32;
pub const Touch_THP_Super_Resolution: u32 = 1081 as u32;
pub const Touch_THP_Dump_Size: u32 = 1082 as u32;
pub const Touch_Disconnect_Detect: u32 = 1083 as u32;
pub const THP_IDLE_THD: u32 = 1084 as u32;
pub const THP_Dynamic_Report_Rate: u32 = 1085 as u32;
pub const THP_Input_Vsync_Time: u32 = 1086 as u32;
pub const THP_BREAK_LINE_DATA_RENAME_EN: u32 = 1087 as u32;
pub const THP_HAL_STYLUS_PRESSURE: u32 = 1088 as u32;
pub const THP_HAL_STYLUS_ACTIVE: u32 = 1089 as u32;
pub const THP_ENABLE_WRITE_THP_TIME: u32 = 1090 as u32;
pub const THP_BASE_STATUS: u32 = 1091 as u32;
pub const THP_GLOVE_STATUS: u32 = 1092 as u32;
pub const THP_BETA_USER_FLAG: u32 = 1093 as u32;
pub const THP_TEMPERATURE_STATUS: u32 = 1094 as u32;
pub const THP_GLOVE_TEST_MODE: u32 = 1095 as u32;
pub const THP_CALLBACK_PROCESS: u32 = 1096 as u32;
pub const Touch_APP_AREA_INFO: u32 = 1097 as u32;
pub const THP_IC_FREQ_HOPPING: u32 = 1098 as u32;
pub const THP_IC_CALIBRATION: u32 = 1099 as u32;
pub const THP_IC_SOFT_RESET: u32 = 1100 as u32;
pub const THP_IC_DOUBLE_SCAN: u32 = 1101 as u32;
pub const THP_IC_NORMALIZE_STUDY: u32 = 1102 as u32;
pub const THP_IC_GESTRUE_FEEDBACK: u32 = 1103 as u32;
pub const THP_HAL_ATTITUDE_DETECT: u32 = 1104 as u32;
pub const THP_TRACE_LEVEL: u32 = 1105 as u32;
pub const Touch_Proximity_Mode: u32 = 1106 as u32;
pub const Touch_Gesture_Type: u32 = 1107 as u32;
pub const THP_LOOPBACK_MODE: u32 = 1108 as u32;
pub const TOUCH_GAME_FREEFORM_INFO: u32 = 1109 as u32;
pub const THP_AREA_ALG_PARAM_STEP: u32 = 1110 as u32;
pub const THP_HAL_IDLE_RATE: u32 = 1111 as u32;
pub const Touch_GAMETURBOTOOL_BASE: u32 = 10000 as u32;
pub const Touch_GAMETURBOTOOL_FOLLOWUP: u32 = 10001 as u32;
pub const Touch_GAMETURBOTOOL_RESPONSE: u32 = 10002 as u32;
pub const Touch_GAMETURBOTOOL_SHAKING: u32 = 10003 as u32;
pub const Touch_GAMETURBOTOOL_MISTOUCH: u32 = 10004 as u32;
pub const Touch_GAMETURBOTOOL_HOTAREA: u32 = 10005 as u32;
pub const Touch_GAMETURBOTOOL_NUM: u32 = 10006 as u32;
pub const Touch_GAMETURBOTOOL_PACKAGE: u32 = 10100 as u32;
pub const Touch_GAMETURBOTOOL_GAME_START: u32 = 10101 as u32;
pub const Touch_GAMETURBOTOOL_FOLLOWUP_LEVEL: u32 = 10102 as u32;
pub const Touch_GAMETURBOTOOL_CMD_NUM: u32 = 10103 as u32;

// enum edge_filter_type
pub const ZONE_TYPE_CORNER_ZONE: u32 = 0 as u32;
pub const ZONE_TYPE_EDGE_ZONE: u32 = 1 as u32;
pub const ZONE_TYPE_GAME_CORNER: u32 = 2 as u32;
pub const ZONE_TYPE_DEAD_ZONE: u32 = 3 as u32;
pub const ZONE_TYPE_BIG_AREA_EDGE: u32 = 4 as u32;
pub const ZONE_TYPE_BUFFER_FEATURE: u32 = 5 as u32;
pub const ZONE_TYPE_GESTURE: u32 = 6 as u32;
pub const ZONE_TYPE_NORMAL: u32 = 7 as u32;

// enum irqreturn
pub const IRQ_NONE: u32 = 0 as u32;
pub const IRQ_HANDLED: u32 = 1 as u32;
pub const IRQ_WAKE_THREAD: u32 = 2 as u32;

// enum mp_criteria_type
pub const TYPE_ITEM: u32 = 0 as u32;
pub const TYPE_AIN: u32 = 1 as u32;
pub const TYPE_ARRAY: u32 = 2 as u32;
pub const TYPE_ARRAY_PEN_X: u32 = 3 as u32;
pub const TYPE_ARRAY_PEN_Y: u32 = 4 as u32;

// enum screen_orientation
pub const PANEL_ORIENTATION_DEGREE_0: u32 = 0 as u32;
pub const PANEL_ORIENTATION_DEGREE_90: u32 = 1 as u32;
pub const PANEL_ORIENTATION_DEGREE_180: u32 = 2 as u32;
pub const PANEL_ORIENTATION_DEGREE_270: u32 = 3 as u32;

// enum suspend_state
pub const XIAOMI_TOUCH_RESUME: u32 = 0 as u32;
pub const XIAOMI_TOUCH_SUSPEND: u32 = 1 as u32;
pub const XIAOMI_TOUCH_LP1: u32 = 2 as u32;
pub const XIAOMI_TOUCH_LP2: u32 = 3 as u32;
pub const XIAOMI_TOUCH_SENSORHUB_ENABLE: u32 = 4 as u32;
pub const XIAOMI_TOUCH_SENSORHUB_DISABLE: u32 = 5 as u32;
pub const XIAOMI_TOUCH_SENSORHUB_NONUIENABLE: u32 = 6 as u32;
pub const XIAOMI_TOUCH_ENABLE_SENSOR: u32 = 100 as u32;
pub const XIAOMI_TOUCH_DISABLE_SENSOR: u32 = 101 as u32;

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_2c174160e6f2 {
    pub cnts: atomic_t,
    pub _kforge_size_pad: [u8; 4],
}
unsafe impl Sync for __anon_rec_2c174160e6f2 {}
const _: [(); 4] = [(); core::mem::size_of::<__anon_rec_2c174160e6f2>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_2c174160e6f2>()];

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

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct alloc_tag {
    _pad_0: [u8; 40],
}
unsafe impl Sync for alloc_tag {}
const _: [(); 40] = [(); core::mem::size_of::<alloc_tag>()];
const _: [(); 8] = [(); core::mem::align_of::<alloc_tag>()];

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

// kernel-abi | clang sizeof=1032 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct common_data {
    _pad_0: [u8; 2],
    pub mode: u16, // offset=2
    pub data_len: u16, // offset=4
    _pad_1: [u8; 2],
    pub data_buf: [i32; 256], // offset=8
}
unsafe impl Sync for common_data {}
const _: [(); 1032] = [(); core::mem::size_of::<common_data>()];
const _: [(); 4] = [(); core::mem::align_of::<common_data>()];
const _: [(); 2] = [(); core::mem::offset_of!(common_data, mode)];
const _: [(); 4] = [(); core::mem::offset_of!(common_data, data_len)];
const _: [(); 8] = [(); core::mem::offset_of!(common_data, data_buf)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct completion {
    _pad_0: [u8; 32],
}
unsafe impl Sync for completion {}
const _: [(); 32] = [(); core::mem::size_of::<completion>()];
const _: [(); 8] = [(); core::mem::align_of::<completion>()];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cpumask {
    pub bits: [u64; 1], // offset=0
}
unsafe impl Sync for cpumask {}
const _: [(); 8] = [(); core::mem::size_of::<cpumask>()];
const _: [(); 8] = [(); core::mem::align_of::<cpumask>()];
const _: [(); 0] = [(); core::mem::offset_of!(cpumask, bits)];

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
    _pad_0: [u8; 16],
    pub suspend: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=16
    pub resume: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=24
    _pad_1: [u8; 152],
}
unsafe impl Sync for dev_pm_ops {}
const _: [(); 184] = [(); core::mem::size_of::<dev_pm_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<dev_pm_ops>()];
const _: [(); 16] = [(); core::mem::offset_of!(dev_pm_ops, suspend)];
const _: [(); 24] = [(); core::mem::offset_of!(dev_pm_ops, resume)];

// kernel-abi | clang sizeof=824 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device {
    _pad_0: [u8; 712],
    pub of_node: *mut device_node, // offset=712
    _pad_1: [u8; 104],
}
unsafe impl Sync for device {}
const _: [(); 824] = [(); core::mem::size_of::<device>()];
const _: [(); 8] = [(); core::mem::align_of::<device>()];
const _: [(); 712] = [(); core::mem::offset_of!(device, of_node)];

// kernel-abi | clang sizeof=152 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device_driver {
    pub name: *const u8, // offset=0
    _pad_0: [u8; 8],
    pub owner: *mut module, // offset=16
    _pad_1: [u8; 16],
    pub of_match_table: *const of_device_id, // offset=40
    _pad_2: [u8; 72],
    pub pm: *const dev_pm_ops, // offset=120
    _pad_3: [u8; 24],
}
unsafe impl Sync for device_driver {}
const _: [(); 152] = [(); core::mem::size_of::<device_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<device_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(device_driver, name)];
const _: [(); 16] = [(); core::mem::offset_of!(device_driver, owner)];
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

// kernel-abi | clang sizeof=176 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct file {
    _pad_0: [u8; 24],
    pub private_data: *mut core::ffi::c_void, // offset=24
    _pad_1: [u8; 144],
}
unsafe impl Sync for file {}
const _: [(); 176] = [(); core::mem::size_of::<file>()];
const _: [(); 8] = [(); core::mem::align_of::<file>()];
const _: [(); 24] = [(); core::mem::offset_of!(file, private_data)];

// kernel-abi | clang sizeof=280 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct file_operations {
    pub owner: *mut module, // offset=0
    _pad_0: [u8; 16],
    pub read: Option<unsafe extern "C" fn(*mut file, *mut u8, u64, *mut i64) -> i64>, // offset=24
    pub write: Option<unsafe extern "C" fn(*mut file, *const u8, u64, *mut i64) -> i64>, // offset=32
    _pad_1: [u8; 64],
    pub open: Option<unsafe extern "C" fn(*mut inode, *mut file) -> i32>, // offset=104
    _pad_2: [u8; 8],
    pub release: Option<unsafe extern "C" fn(*mut inode, *mut file) -> i32>, // offset=120
    _pad_3: [u8; 152],
}
unsafe impl Sync for file_operations {}
const _: [(); 280] = [(); core::mem::size_of::<file_operations>()];
const _: [(); 8] = [(); core::mem::align_of::<file_operations>()];
const _: [(); 0] = [(); core::mem::offset_of!(file_operations, owner)];
const _: [(); 24] = [(); core::mem::offset_of!(file_operations, read)];
const _: [(); 32] = [(); core::mem::offset_of!(file_operations, write)];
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

// kernel-abi | clang sizeof=264 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hardware_operation {
    pub ic_self_test: Option<unsafe extern "C" fn(*mut u8, *mut i32) -> i32>, // offset=0
    pub ic_data_collect: Option<unsafe extern "C" fn(*mut u8, *mut i32) -> i32>, // offset=8
    pub ic_get_lockdown_info: Option<unsafe extern "C" fn(*mut u8) -> i32>, // offset=16
    pub ic_get_fw_version: Option<unsafe extern "C" fn(*mut u8) -> i32>, // offset=24
    pub set_mode_value: Option<unsafe extern "C" fn(i32, *mut i32)>, // offset=32
    _pad_0: [u8; 24],
    pub ic_switch_mode: Option<unsafe extern "C" fn(u8)>, // offset=64
    _pad_1: [u8; 8],
    pub cmd_update_func: Option<unsafe extern "C" fn(i64, *mut i32)>, // offset=80
    pub set_mode_long_value: Option<unsafe extern "C" fn(*mut i32, i32)>, // offset=88
    pub palm_sensor_write: Option<unsafe extern "C" fn(i32) -> i32>, // offset=96
    pub enable_touch_raw: Option<unsafe extern "C" fn(i32) -> i32>, // offset=104
    pub panel_vendor_read: Option<unsafe extern "C" fn() -> u8>, // offset=112
    pub panel_color_read: Option<unsafe extern "C" fn() -> u8>, // offset=120
    pub panel_display_read: Option<unsafe extern "C" fn() -> u8>, // offset=128
    pub touch_vendor_read: Option<unsafe extern "C" fn() -> u8>, // offset=136
    pub get_touch_ic_buffer: Option<unsafe extern "C" fn(u64, *mut u8)>, // offset=144
    pub touch_doze_analysis: Option<unsafe extern "C" fn(i32) -> i32>, // offset=152
    _pad_2: [u8; 32],
    pub htc_ic_setModeValue: Option<unsafe extern "C" fn(*mut common_data) -> i32>, // offset=192
    pub htc_ic_getModeValue: Option<unsafe extern "C" fn(*mut common_data) -> i32>, // offset=200
    pub ic_resume_suspend: Option<unsafe extern "C" fn(bool, u8) -> i32>, // offset=208
    pub ic_gesture_rearm: Option<unsafe extern "C" fn() -> i32>, // offset=216
    pub ic_set_charge_state: Option<unsafe extern "C" fn(i32)>, // offset=224
    _pad_3: [u8; 32],
}
unsafe impl Sync for hardware_operation {}
const _: [(); 264] = [(); core::mem::size_of::<hardware_operation>()];
const _: [(); 8] = [(); core::mem::align_of::<hardware_operation>()];
const _: [(); 0] = [(); core::mem::offset_of!(hardware_operation, ic_self_test)];
const _: [(); 8] = [(); core::mem::offset_of!(hardware_operation, ic_data_collect)];
const _: [(); 16] = [(); core::mem::offset_of!(hardware_operation, ic_get_lockdown_info)];
const _: [(); 24] = [(); core::mem::offset_of!(hardware_operation, ic_get_fw_version)];
const _: [(); 32] = [(); core::mem::offset_of!(hardware_operation, set_mode_value)];
const _: [(); 64] = [(); core::mem::offset_of!(hardware_operation, ic_switch_mode)];
const _: [(); 80] = [(); core::mem::offset_of!(hardware_operation, cmd_update_func)];
const _: [(); 88] = [(); core::mem::offset_of!(hardware_operation, set_mode_long_value)];
const _: [(); 96] = [(); core::mem::offset_of!(hardware_operation, palm_sensor_write)];
const _: [(); 104] = [(); core::mem::offset_of!(hardware_operation, enable_touch_raw)];
const _: [(); 112] = [(); core::mem::offset_of!(hardware_operation, panel_vendor_read)];
const _: [(); 120] = [(); core::mem::offset_of!(hardware_operation, panel_color_read)];
const _: [(); 128] = [(); core::mem::offset_of!(hardware_operation, panel_display_read)];
const _: [(); 136] = [(); core::mem::offset_of!(hardware_operation, touch_vendor_read)];
const _: [(); 144] = [(); core::mem::offset_of!(hardware_operation, get_touch_ic_buffer)];
const _: [(); 152] = [(); core::mem::offset_of!(hardware_operation, touch_doze_analysis)];
const _: [(); 192] = [(); core::mem::offset_of!(hardware_operation, htc_ic_setModeValue)];
const _: [(); 200] = [(); core::mem::offset_of!(hardware_operation, htc_ic_getModeValue)];
const _: [(); 208] = [(); core::mem::offset_of!(hardware_operation, ic_resume_suspend)];
const _: [(); 216] = [(); core::mem::offset_of!(hardware_operation, ic_gesture_rearm)];
const _: [(); 224] = [(); core::mem::offset_of!(hardware_operation, ic_set_charge_state)];

// kernel-abi | clang sizeof=214 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hardware_param {
    pub x_resolution: u16, // offset=0
    pub y_resolution: u16, // offset=2
    pub rx_num: u16, // offset=4
    pub tx_num: u16, // offset=6
    pub super_resolution_factor: u8, // offset=8
    pub frame_data_page_size: u8, // offset=9
    pub frame_data_buf_size: u8, // offset=10
    pub raw_data_page_size: u8, // offset=11
    pub raw_data_buf_size: u8, // offset=12
    pub lockdown_info: [u8; 8], // offset=13
    pub config_file_name: [u8; 64], // offset=21
    pub driver_version: [u8; 64], // offset=85
    _pad_0: [u8; 65],
}
unsafe impl Sync for hardware_param {}
const _: [(); 214] = [(); core::mem::size_of::<hardware_param>()];
const _: [(); 2] = [(); core::mem::align_of::<hardware_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(hardware_param, x_resolution)];
const _: [(); 2] = [(); core::mem::offset_of!(hardware_param, y_resolution)];
const _: [(); 4] = [(); core::mem::offset_of!(hardware_param, rx_num)];
const _: [(); 6] = [(); core::mem::offset_of!(hardware_param, tx_num)];
const _: [(); 8] = [(); core::mem::offset_of!(hardware_param, super_resolution_factor)];
const _: [(); 9] = [(); core::mem::offset_of!(hardware_param, frame_data_page_size)];
const _: [(); 10] = [(); core::mem::offset_of!(hardware_param, frame_data_buf_size)];
const _: [(); 11] = [(); core::mem::offset_of!(hardware_param, raw_data_page_size)];
const _: [(); 12] = [(); core::mem::offset_of!(hardware_param, raw_data_buf_size)];
const _: [(); 13] = [(); core::mem::offset_of!(hardware_param, lockdown_info)];
const _: [(); 21] = [(); core::mem::offset_of!(hardware_param, config_file_name)];
const _: [(); 85] = [(); core::mem::offset_of!(hardware_param, driver_version)];

// kernel-abi | clang sizeof=560 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct inode {
    _pad_0: [u8; 552],
    pub i_private: *mut core::ffi::c_void, // offset=552
}
unsafe impl Sync for inode {}
const _: [(); 560] = [(); core::mem::size_of::<inode>()];
const _: [(); 8] = [(); core::mem::align_of::<inode>()];
const _: [(); 552] = [(); core::mem::offset_of!(inode, i_private)];

// kernel-abi | clang sizeof=1448 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct input_dev {
    pub name: *const u8, // offset=0
    pub phys: *const u8, // offset=8
    _pad_0: [u8; 8],
    pub id: input_id, // offset=24
    pub propbit: [u64; 1], // offset=32
    pub evbit: [u64; 1], // offset=40
    pub keybit: [u64; 12], // offset=48
    _pad_1: [u8; 1304],
}
unsafe impl Sync for input_dev {}
const _: [(); 1448] = [(); core::mem::size_of::<input_dev>()];
const _: [(); 8] = [(); core::mem::align_of::<input_dev>()];
const _: [(); 0] = [(); core::mem::offset_of!(input_dev, name)];
const _: [(); 8] = [(); core::mem::offset_of!(input_dev, phys)];
const _: [(); 24] = [(); core::mem::offset_of!(input_dev, id)];
const _: [(); 32] = [(); core::mem::offset_of!(input_dev, propbit)];
const _: [(); 40] = [(); core::mem::offset_of!(input_dev, evbit)];
const _: [(); 48] = [(); core::mem::offset_of!(input_dev, keybit)];

// kernel-abi | clang sizeof=8 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct input_id {
    pub bustype: u16, // offset=0
    _pad_0: [u8; 6],
}
unsafe impl Sync for input_id {}
const _: [(); 8] = [(); core::mem::size_of::<input_id>()];
const _: [(); 2] = [(); core::mem::align_of::<input_id>()];
const _: [(); 0] = [(); core::mem::offset_of!(input_id, bustype)];

// kernel-abi | clang sizeof=512 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct irq_desc {
    _pad_0: [u8; 512],
}
unsafe impl Sync for irq_desc {}
const _: [(); 512] = [(); core::mem::size_of::<irq_desc>()];
const _: [(); 64] = [(); core::mem::align_of::<irq_desc>()];

// kernel-abi | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kmalloc_token_t {
    _empty: [u8; 0],
}
unsafe impl Sync for kmalloc_token_t {}
const _: [(); 0] = [(); core::mem::size_of::<kmalloc_token_t>()];
const _: [(); 1] = [(); core::mem::align_of::<kmalloc_token_t>()];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kmem_cache { _opaque: [u8; 0] }
unsafe impl Sync for kmem_cache {}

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

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct list_head {
    _pad_0: [u8; 16],
}
unsafe impl Sync for list_head {}
const _: [(); 16] = [(); core::mem::size_of::<list_head>()];
const _: [(); 8] = [(); core::mem::align_of::<list_head>()];

// kernel-abi | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct lock_class_key {
    _empty: [u8; 0],
}
unsafe impl Sync for lock_class_key {}
const _: [(); 0] = [(); core::mem::size_of::<lock_class_key>()];
const _: [(); 1] = [(); core::mem::align_of::<lock_class_key>()];

// kernel-abi | clang sizeof=1216 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct module {
    _pad_0: [u8; 1216],
}
unsafe impl Sync for module {}
const _: [(); 1216] = [(); core::mem::size_of::<module>()];
const _: [(); 64] = [(); core::mem::align_of::<module>()];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mp_criteria_item {
    pub name: *const u8, // offset=0
    pub data: *mut core::ffi::c_void, // offset=8
    pub r#type: u8, // offset=16
    _pad_0: [u8; 7],
}
unsafe impl Sync for mp_criteria_item {}
const _: [(); 24] = [(); core::mem::size_of::<mp_criteria_item>()];
const _: [(); 8] = [(); core::mem::align_of::<mp_criteria_item>()];
const _: [(); 0] = [(); core::mem::offset_of!(mp_criteria_item, name)];
const _: [(); 8] = [(); core::mem::offset_of!(mp_criteria_item, data)];
const _: [(); 16] = [(); core::mem::offset_of!(mp_criteria_item, r#type)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct mutex {
    _pad_0: [u8; 24],
}
unsafe impl Sync for mutex {}
const _: [(); 24] = [(); core::mem::size_of::<mutex>()];
const _: [(); 8] = [(); core::mem::align_of::<mutex>()];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct notifier_block {
    _pad_0: [u8; 24],
}
unsafe impl Sync for notifier_block {}
const _: [(); 24] = [(); core::mem::size_of::<notifier_block>()];
const _: [(); 8] = [(); core::mem::align_of::<notifier_block>()];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nvt_flash_data {
    pub lock: rwlock, // offset=0
}
unsafe impl Sync for nvt_flash_data {}
const _: [(); 8] = [(); core::mem::size_of::<nvt_flash_data>()];
const _: [(); 4] = [(); core::mem::align_of::<nvt_flash_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(nvt_flash_data, lock)];

// module-local | clang sizeof=28 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nvt_ts_bin_map {
    pub name: [u8; 12], // offset=0
    pub BIN_addr: u32, // offset=12
    pub SRAM_addr: u32, // offset=16
    pub size: u32, // offset=20
    pub crc: u32, // offset=24
}
unsafe impl Sync for nvt_ts_bin_map {}
const _: [(); 28] = [(); core::mem::size_of::<nvt_ts_bin_map>()];
const _: [(); 4] = [(); core::mem::align_of::<nvt_ts_bin_map>()];
const _: [(); 0] = [(); core::mem::offset_of!(nvt_ts_bin_map, name)];
const _: [(); 12] = [(); core::mem::offset_of!(nvt_ts_bin_map, BIN_addr)];
const _: [(); 16] = [(); core::mem::offset_of!(nvt_ts_bin_map, SRAM_addr)];
const _: [(); 20] = [(); core::mem::offset_of!(nvt_ts_bin_map, size)];
const _: [(); 24] = [(); core::mem::offset_of!(nvt_ts_bin_map, crc)];

// module-local | clang sizeof=5880 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nvt_ts_data {
    pub client: *mut spi_device, // offset=0
    pub input_dev: *mut input_dev, // offset=8
    pub nvt_fwu_work: delayed_work, // offset=16
    pub addr: u16, // offset=104
    pub phys: [i8; 32], // offset=106
    pub fw_ver: u8, // offset=138
    pub fw_type: u8, // offset=139
    pub x_num: u8, // offset=140
    pub y_num: u8, // offset=141
    pub max_touch_num: u8, // offset=142
    pub max_button_num: u8, // offset=143
    pub int_trigger_type: u32, // offset=144
    pub lkdown_readed: bool, // offset=148
    pub lockdown_info: [u8; 8], // offset=149
    _pad_0: [u8; 3],
    pub pm_qos_req_irq: pm_qos_request, // offset=160
    pub event_wq: *mut workqueue_struct, // offset=208
    pub power_supply_work: work_struct, // offset=216
    pub power_supply_notifier: notifier_block, // offset=248
    pub is_usb_exist: i32, // offset=272
    pub result_type: i32, // offset=276
    pub pen_support: bool, // offset=280
    pub gamemode_enable: bool, // offset=281
    pub game_in_whitelist: bool, // offset=282
    pub game_in_whitelist_bak: bool, // offset=283
    pub gamemode_config: [[u32; 5]; 3], // offset=284
    pub need_send_hopping_ack: bool, // offset=344
    _pad_1: [u8; 7],
    pub dev: *mut device, // offset=352
    pub ic_state: i32, // offset=360
    pub gesture_command: i32, // offset=364
    pub gesture_command_delayed: i32, // offset=368
    pub gesture_state: bool, // offset=372
    pub ic_deep_sleep: bool, // offset=373
    pub irq_wake_armed: bool, // offset=374
    pub fod_finger: bool, // offset=375
    pub dev_pm_suspend: bool, // offset=376
    _pad_2: [u8; 7],
    pub dev_pm_suspend_completion: completion, // offset=384
    pub resume_work: work_struct, // offset=416
    pub ts_pinctrl: *mut pinctrl, // offset=448
    pub pinctrl_state_active: *mut pinctrl_state, // offset=456
    pub pinctrl_state_suspend: *mut pinctrl_state, // offset=464
    pub debugfs: *mut dentry, // offset=472
    pub debug_flag: u8, // offset=480
    pub fw_debug: bool, // offset=481
    _pad_3: [u8; 2],
    pub lcd_id_gpio: i32, // offset=484
    pub lcd_id_gpio2: i32, // offset=488
    pub lcd_id_value: i32, // offset=492
    pub irq_gpio: i32, // offset=496
    pub reset_gpio: i32, // offset=500
    pub lock: mutex, // offset=504
    pub mmap: *const nvt_ts_mem_map, // offset=528
    pub hw_crc: u8, // offset=536
    pub auto_copy: u8, // offset=537
    pub bld_multi_header: u8, // offset=538
    _pad_4: [u8; 1],
    pub nvt_pid: u16, // offset=540
    _pad_5: [u8; 2],
    pub rbuf: *mut u8, // offset=544
    pub xbuf: *mut u8, // offset=552
    pub xbuf_lock: mutex, // offset=560
    pub irq_enabled: bool, // offset=584
    pub is_cascade: bool, // offset=585
    pub x_gang_num: u8, // offset=586
    pub y_gang_num: u8, // offset=587
    pub chip_ver_trim_addr: u32, // offset=588
    pub swrst_sif_addr: u32, // offset=592
    pub bld_spe_pups_addr: u32, // offset=596
    pub frame_len: u16, // offset=600
    _pad_6: [u8; 6],
    pub data_buf: *mut u8, // offset=608
    pub thp_frame: tp_frame, // offset=616
    pub xm_htc_sw_reset: bool, // offset=5832
    pub xm_htc_report_coordinate: bool, // offset=5833
    pub report_rate: i16, // offset=5834
    _pad_7: [u8; 4],
    pub eventbuf_debug: *mut u8, // offset=5840
    pub enable_touch_raw: bool, // offset=5848
    pub xm_htc_polled: bool, // offset=5849
    pub frame_crc32_en: u8, // offset=5850
    pub ts_probe_start: bool, // offset=5851
    pub ts_selftest_process: bool, // offset=5852
    pub ts_selftest_process_cmd: bool, // offset=5853
    pub doze_test: bool, // offset=5854
    pub nvt_tool_in_use: bool, // offset=5855
    pub irq_thread_tuned: bool, // offset=5856
    pub irq_affinity_valid: bool, // offset=5857
    _pad_8: [u8; 6],
    pub irq_affinity: cpumask, // offset=5864
    pub mdata_reading: bool, // offset=5872
    _pad_9: [u8; 3],
    pub limit_version: u32, // offset=5876
}
unsafe impl Sync for nvt_ts_data {}
const _: [(); 5880] = [(); core::mem::size_of::<nvt_ts_data>()];
const _: [(); 8] = [(); core::mem::align_of::<nvt_ts_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(nvt_ts_data, client)];
const _: [(); 8] = [(); core::mem::offset_of!(nvt_ts_data, input_dev)];
const _: [(); 16] = [(); core::mem::offset_of!(nvt_ts_data, nvt_fwu_work)];
const _: [(); 104] = [(); core::mem::offset_of!(nvt_ts_data, addr)];
const _: [(); 106] = [(); core::mem::offset_of!(nvt_ts_data, phys)];
const _: [(); 138] = [(); core::mem::offset_of!(nvt_ts_data, fw_ver)];
const _: [(); 139] = [(); core::mem::offset_of!(nvt_ts_data, fw_type)];
const _: [(); 140] = [(); core::mem::offset_of!(nvt_ts_data, x_num)];
const _: [(); 141] = [(); core::mem::offset_of!(nvt_ts_data, y_num)];
const _: [(); 142] = [(); core::mem::offset_of!(nvt_ts_data, max_touch_num)];
const _: [(); 143] = [(); core::mem::offset_of!(nvt_ts_data, max_button_num)];
const _: [(); 144] = [(); core::mem::offset_of!(nvt_ts_data, int_trigger_type)];
const _: [(); 148] = [(); core::mem::offset_of!(nvt_ts_data, lkdown_readed)];
const _: [(); 149] = [(); core::mem::offset_of!(nvt_ts_data, lockdown_info)];
const _: [(); 160] = [(); core::mem::offset_of!(nvt_ts_data, pm_qos_req_irq)];
const _: [(); 208] = [(); core::mem::offset_of!(nvt_ts_data, event_wq)];
const _: [(); 216] = [(); core::mem::offset_of!(nvt_ts_data, power_supply_work)];
const _: [(); 248] = [(); core::mem::offset_of!(nvt_ts_data, power_supply_notifier)];
const _: [(); 272] = [(); core::mem::offset_of!(nvt_ts_data, is_usb_exist)];
const _: [(); 276] = [(); core::mem::offset_of!(nvt_ts_data, result_type)];
const _: [(); 280] = [(); core::mem::offset_of!(nvt_ts_data, pen_support)];
const _: [(); 281] = [(); core::mem::offset_of!(nvt_ts_data, gamemode_enable)];
const _: [(); 282] = [(); core::mem::offset_of!(nvt_ts_data, game_in_whitelist)];
const _: [(); 283] = [(); core::mem::offset_of!(nvt_ts_data, game_in_whitelist_bak)];
const _: [(); 284] = [(); core::mem::offset_of!(nvt_ts_data, gamemode_config)];
const _: [(); 344] = [(); core::mem::offset_of!(nvt_ts_data, need_send_hopping_ack)];
const _: [(); 352] = [(); core::mem::offset_of!(nvt_ts_data, dev)];
const _: [(); 360] = [(); core::mem::offset_of!(nvt_ts_data, ic_state)];
const _: [(); 364] = [(); core::mem::offset_of!(nvt_ts_data, gesture_command)];
const _: [(); 368] = [(); core::mem::offset_of!(nvt_ts_data, gesture_command_delayed)];
const _: [(); 372] = [(); core::mem::offset_of!(nvt_ts_data, gesture_state)];
const _: [(); 373] = [(); core::mem::offset_of!(nvt_ts_data, ic_deep_sleep)];
const _: [(); 374] = [(); core::mem::offset_of!(nvt_ts_data, irq_wake_armed)];
const _: [(); 375] = [(); core::mem::offset_of!(nvt_ts_data, fod_finger)];
const _: [(); 376] = [(); core::mem::offset_of!(nvt_ts_data, dev_pm_suspend)];
const _: [(); 384] = [(); core::mem::offset_of!(nvt_ts_data, dev_pm_suspend_completion)];
const _: [(); 416] = [(); core::mem::offset_of!(nvt_ts_data, resume_work)];
const _: [(); 448] = [(); core::mem::offset_of!(nvt_ts_data, ts_pinctrl)];
const _: [(); 456] = [(); core::mem::offset_of!(nvt_ts_data, pinctrl_state_active)];
const _: [(); 464] = [(); core::mem::offset_of!(nvt_ts_data, pinctrl_state_suspend)];
const _: [(); 472] = [(); core::mem::offset_of!(nvt_ts_data, debugfs)];
const _: [(); 480] = [(); core::mem::offset_of!(nvt_ts_data, debug_flag)];
const _: [(); 481] = [(); core::mem::offset_of!(nvt_ts_data, fw_debug)];
const _: [(); 484] = [(); core::mem::offset_of!(nvt_ts_data, lcd_id_gpio)];
const _: [(); 488] = [(); core::mem::offset_of!(nvt_ts_data, lcd_id_gpio2)];
const _: [(); 492] = [(); core::mem::offset_of!(nvt_ts_data, lcd_id_value)];
const _: [(); 496] = [(); core::mem::offset_of!(nvt_ts_data, irq_gpio)];
const _: [(); 500] = [(); core::mem::offset_of!(nvt_ts_data, reset_gpio)];
const _: [(); 504] = [(); core::mem::offset_of!(nvt_ts_data, lock)];
const _: [(); 528] = [(); core::mem::offset_of!(nvt_ts_data, mmap)];
const _: [(); 536] = [(); core::mem::offset_of!(nvt_ts_data, hw_crc)];
const _: [(); 537] = [(); core::mem::offset_of!(nvt_ts_data, auto_copy)];
const _: [(); 538] = [(); core::mem::offset_of!(nvt_ts_data, bld_multi_header)];
const _: [(); 540] = [(); core::mem::offset_of!(nvt_ts_data, nvt_pid)];
const _: [(); 544] = [(); core::mem::offset_of!(nvt_ts_data, rbuf)];
const _: [(); 552] = [(); core::mem::offset_of!(nvt_ts_data, xbuf)];
const _: [(); 560] = [(); core::mem::offset_of!(nvt_ts_data, xbuf_lock)];
const _: [(); 584] = [(); core::mem::offset_of!(nvt_ts_data, irq_enabled)];
const _: [(); 585] = [(); core::mem::offset_of!(nvt_ts_data, is_cascade)];
const _: [(); 586] = [(); core::mem::offset_of!(nvt_ts_data, x_gang_num)];
const _: [(); 587] = [(); core::mem::offset_of!(nvt_ts_data, y_gang_num)];
const _: [(); 588] = [(); core::mem::offset_of!(nvt_ts_data, chip_ver_trim_addr)];
const _: [(); 592] = [(); core::mem::offset_of!(nvt_ts_data, swrst_sif_addr)];
const _: [(); 596] = [(); core::mem::offset_of!(nvt_ts_data, bld_spe_pups_addr)];
const _: [(); 600] = [(); core::mem::offset_of!(nvt_ts_data, frame_len)];
const _: [(); 608] = [(); core::mem::offset_of!(nvt_ts_data, data_buf)];
const _: [(); 616] = [(); core::mem::offset_of!(nvt_ts_data, thp_frame)];
const _: [(); 5832] = [(); core::mem::offset_of!(nvt_ts_data, xm_htc_sw_reset)];
const _: [(); 5833] = [(); core::mem::offset_of!(nvt_ts_data, xm_htc_report_coordinate)];
const _: [(); 5834] = [(); core::mem::offset_of!(nvt_ts_data, report_rate)];
const _: [(); 5840] = [(); core::mem::offset_of!(nvt_ts_data, eventbuf_debug)];
const _: [(); 5848] = [(); core::mem::offset_of!(nvt_ts_data, enable_touch_raw)];
const _: [(); 5849] = [(); core::mem::offset_of!(nvt_ts_data, xm_htc_polled)];
const _: [(); 5850] = [(); core::mem::offset_of!(nvt_ts_data, frame_crc32_en)];
const _: [(); 5851] = [(); core::mem::offset_of!(nvt_ts_data, ts_probe_start)];
const _: [(); 5852] = [(); core::mem::offset_of!(nvt_ts_data, ts_selftest_process)];
const _: [(); 5853] = [(); core::mem::offset_of!(nvt_ts_data, ts_selftest_process_cmd)];
const _: [(); 5854] = [(); core::mem::offset_of!(nvt_ts_data, doze_test)];
const _: [(); 5855] = [(); core::mem::offset_of!(nvt_ts_data, nvt_tool_in_use)];
const _: [(); 5856] = [(); core::mem::offset_of!(nvt_ts_data, irq_thread_tuned)];
const _: [(); 5857] = [(); core::mem::offset_of!(nvt_ts_data, irq_affinity_valid)];
const _: [(); 5864] = [(); core::mem::offset_of!(nvt_ts_data, irq_affinity)];
const _: [(); 5872] = [(); core::mem::offset_of!(nvt_ts_data, mdata_reading)];
const _: [(); 5876] = [(); core::mem::offset_of!(nvt_ts_data, limit_version)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nvt_ts_hw_info {
    pub hw_crc: u8, // offset=0
    pub auto_copy: u8, // offset=1
    pub bld_multi_header: u8, // offset=2
    pub use_gcm: bool, // offset=3
    _pad_0: [u8; 4],
    pub hw_regs: *const nvt_ts_hw_reg_addr_info, // offset=8
}
unsafe impl Sync for nvt_ts_hw_info {}
const _: [(); 16] = [(); core::mem::size_of::<nvt_ts_hw_info>()];
const _: [(); 8] = [(); core::mem::align_of::<nvt_ts_hw_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(nvt_ts_hw_info, hw_crc)];
const _: [(); 1] = [(); core::mem::offset_of!(nvt_ts_hw_info, auto_copy)];
const _: [(); 2] = [(); core::mem::offset_of!(nvt_ts_hw_info, bld_multi_header)];
const _: [(); 3] = [(); core::mem::offset_of!(nvt_ts_hw_info, use_gcm)];
const _: [(); 8] = [(); core::mem::offset_of!(nvt_ts_hw_info, hw_regs)];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nvt_ts_hw_reg_addr_info {
    pub chip_ver_trim_addr: u32, // offset=0
    pub swrst_sif_addr: u32, // offset=4
    pub bld_spe_pups_addr: u32, // offset=8
}
unsafe impl Sync for nvt_ts_hw_reg_addr_info {}
const _: [(); 12] = [(); core::mem::size_of::<nvt_ts_hw_reg_addr_info>()];
const _: [(); 4] = [(); core::mem::align_of::<nvt_ts_hw_reg_addr_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(nvt_ts_hw_reg_addr_info, chip_ver_trim_addr)];
const _: [(); 4] = [(); core::mem::offset_of!(nvt_ts_hw_reg_addr_info, swrst_sif_addr)];
const _: [(); 8] = [(); core::mem::offset_of!(nvt_ts_hw_reg_addr_info, bld_spe_pups_addr)];

// module-local | clang sizeof=224 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nvt_ts_mem_map {
    pub EVENT_BUF_ADDR: u32, // offset=0
    pub RAW_PIPE0_ADDR: u32, // offset=4
    pub RAW_PIPE1_ADDR: u32, // offset=8
    pub BASELINE_ADDR: u32, // offset=12
    pub BASELINE_BTN_ADDR: u32, // offset=16
    pub DIFF_PIPE0_ADDR: u32, // offset=20
    pub DIFF_PIPE1_ADDR: u32, // offset=24
    pub RAW_BTN_PIPE0_ADDR: u32, // offset=28
    pub RAW_BTN_PIPE1_ADDR: u32, // offset=32
    pub DIFF_BTN_PIPE0_ADDR: u32, // offset=36
    pub DIFF_BTN_PIPE1_ADDR: u32, // offset=40
    pub PEN_2D_BL_TIP_X_ADDR: u32, // offset=44
    pub PEN_2D_BL_TIP_Y_ADDR: u32, // offset=48
    pub PEN_2D_BL_RING_X_ADDR: u32, // offset=52
    pub PEN_2D_BL_RING_Y_ADDR: u32, // offset=56
    pub PEN_2D_DIFF_TIP_X_ADDR: u32, // offset=60
    pub PEN_2D_DIFF_TIP_Y_ADDR: u32, // offset=64
    pub PEN_2D_DIFF_RING_X_ADDR: u32, // offset=68
    pub PEN_2D_DIFF_RING_Y_ADDR: u32, // offset=72
    pub PEN_2D_RAW_TIP_X_ADDR: u32, // offset=76
    pub PEN_2D_RAW_TIP_Y_ADDR: u32, // offset=80
    pub PEN_2D_RAW_RING_X_ADDR: u32, // offset=84
    pub PEN_2D_RAW_RING_Y_ADDR: u32, // offset=88
    pub PEN_1D_DIFF_TIP_X_ADDR: u32, // offset=92
    pub PEN_1D_DIFF_TIP_Y_ADDR: u32, // offset=96
    pub PEN_1D_DIFF_RING_X_ADDR: u32, // offset=100
    pub PEN_1D_DIFF_RING_Y_ADDR: u32, // offset=104
    pub ENB_CASC_REG: nvt_ts_reg, // offset=108
    pub MMAP_HISTORY_EVENT0: u32, // offset=116
    pub MMAP_HISTORY_EVENT1: u32, // offset=120
    pub MMAP_HISTORY_EVENT0_ICS: u32, // offset=124
    pub MMAP_HISTORY_EVENT1_ICS: u32, // offset=128
    pub FW_FLOW_DEBUG_MESSAGE_ADDR: u32, // offset=132
    pub READ_FLASH_CHECKSUM_ADDR: u32, // offset=136
    pub RW_FLASH_DATA_ADDR: u32, // offset=140
    pub BOOT_RDY_ADDR: u32, // offset=144
    pub ACI_ERR_CLR_ADDR: u32, // offset=148
    pub POR_CD_ADDR: u32, // offset=152
    pub TX_AUTO_COPY_EN: u32, // offset=156
    pub SPI_DMA_TX_INFO: u32, // offset=160
    pub BLD_LENGTH_ADDR: u32, // offset=164
    pub ILM_LENGTH_ADDR: u32, // offset=168
    pub DLM_LENGTH_ADDR: u32, // offset=172
    pub BLD_DES_ADDR: u32, // offset=176
    pub ILM_DES_ADDR: u32, // offset=180
    pub DLM_DES_ADDR: u32, // offset=184
    pub G_ILM_CHECKSUM_ADDR: u32, // offset=188
    pub G_DLM_CHECKSUM_ADDR: u32, // offset=192
    pub R_ILM_CHECKSUM_ADDR: u32, // offset=196
    pub R_DLM_CHECKSUM_ADDR: u32, // offset=200
    pub DMA_CRC_EN_ADDR: u32, // offset=204
    pub BLD_ILM_DLM_CRC_ADDR: u32, // offset=208
    pub DMA_CRC_FLAG_ADDR: u32, // offset=212
    pub SPI_DMA_VAL_ADDR: u32, // offset=216
    pub XM_HTC_POLL_INFO_ADDR: u32, // offset=220
}
unsafe impl Sync for nvt_ts_mem_map {}
const _: [(); 224] = [(); core::mem::size_of::<nvt_ts_mem_map>()];
const _: [(); 4] = [(); core::mem::align_of::<nvt_ts_mem_map>()];
const _: [(); 0] = [(); core::mem::offset_of!(nvt_ts_mem_map, EVENT_BUF_ADDR)];
const _: [(); 4] = [(); core::mem::offset_of!(nvt_ts_mem_map, RAW_PIPE0_ADDR)];
const _: [(); 8] = [(); core::mem::offset_of!(nvt_ts_mem_map, RAW_PIPE1_ADDR)];
const _: [(); 12] = [(); core::mem::offset_of!(nvt_ts_mem_map, BASELINE_ADDR)];
const _: [(); 16] = [(); core::mem::offset_of!(nvt_ts_mem_map, BASELINE_BTN_ADDR)];
const _: [(); 20] = [(); core::mem::offset_of!(nvt_ts_mem_map, DIFF_PIPE0_ADDR)];
const _: [(); 24] = [(); core::mem::offset_of!(nvt_ts_mem_map, DIFF_PIPE1_ADDR)];
const _: [(); 28] = [(); core::mem::offset_of!(nvt_ts_mem_map, RAW_BTN_PIPE0_ADDR)];
const _: [(); 32] = [(); core::mem::offset_of!(nvt_ts_mem_map, RAW_BTN_PIPE1_ADDR)];
const _: [(); 36] = [(); core::mem::offset_of!(nvt_ts_mem_map, DIFF_BTN_PIPE0_ADDR)];
const _: [(); 40] = [(); core::mem::offset_of!(nvt_ts_mem_map, DIFF_BTN_PIPE1_ADDR)];
const _: [(); 44] = [(); core::mem::offset_of!(nvt_ts_mem_map, PEN_2D_BL_TIP_X_ADDR)];
const _: [(); 48] = [(); core::mem::offset_of!(nvt_ts_mem_map, PEN_2D_BL_TIP_Y_ADDR)];
const _: [(); 52] = [(); core::mem::offset_of!(nvt_ts_mem_map, PEN_2D_BL_RING_X_ADDR)];
const _: [(); 56] = [(); core::mem::offset_of!(nvt_ts_mem_map, PEN_2D_BL_RING_Y_ADDR)];
const _: [(); 60] = [(); core::mem::offset_of!(nvt_ts_mem_map, PEN_2D_DIFF_TIP_X_ADDR)];
const _: [(); 64] = [(); core::mem::offset_of!(nvt_ts_mem_map, PEN_2D_DIFF_TIP_Y_ADDR)];
const _: [(); 68] = [(); core::mem::offset_of!(nvt_ts_mem_map, PEN_2D_DIFF_RING_X_ADDR)];
const _: [(); 72] = [(); core::mem::offset_of!(nvt_ts_mem_map, PEN_2D_DIFF_RING_Y_ADDR)];
const _: [(); 76] = [(); core::mem::offset_of!(nvt_ts_mem_map, PEN_2D_RAW_TIP_X_ADDR)];
const _: [(); 80] = [(); core::mem::offset_of!(nvt_ts_mem_map, PEN_2D_RAW_TIP_Y_ADDR)];
const _: [(); 84] = [(); core::mem::offset_of!(nvt_ts_mem_map, PEN_2D_RAW_RING_X_ADDR)];
const _: [(); 88] = [(); core::mem::offset_of!(nvt_ts_mem_map, PEN_2D_RAW_RING_Y_ADDR)];
const _: [(); 92] = [(); core::mem::offset_of!(nvt_ts_mem_map, PEN_1D_DIFF_TIP_X_ADDR)];
const _: [(); 96] = [(); core::mem::offset_of!(nvt_ts_mem_map, PEN_1D_DIFF_TIP_Y_ADDR)];
const _: [(); 100] = [(); core::mem::offset_of!(nvt_ts_mem_map, PEN_1D_DIFF_RING_X_ADDR)];
const _: [(); 104] = [(); core::mem::offset_of!(nvt_ts_mem_map, PEN_1D_DIFF_RING_Y_ADDR)];
const _: [(); 108] = [(); core::mem::offset_of!(nvt_ts_mem_map, ENB_CASC_REG)];
const _: [(); 116] = [(); core::mem::offset_of!(nvt_ts_mem_map, MMAP_HISTORY_EVENT0)];
const _: [(); 120] = [(); core::mem::offset_of!(nvt_ts_mem_map, MMAP_HISTORY_EVENT1)];
const _: [(); 124] = [(); core::mem::offset_of!(nvt_ts_mem_map, MMAP_HISTORY_EVENT0_ICS)];
const _: [(); 128] = [(); core::mem::offset_of!(nvt_ts_mem_map, MMAP_HISTORY_EVENT1_ICS)];
const _: [(); 132] = [(); core::mem::offset_of!(nvt_ts_mem_map, FW_FLOW_DEBUG_MESSAGE_ADDR)];
const _: [(); 136] = [(); core::mem::offset_of!(nvt_ts_mem_map, READ_FLASH_CHECKSUM_ADDR)];
const _: [(); 140] = [(); core::mem::offset_of!(nvt_ts_mem_map, RW_FLASH_DATA_ADDR)];
const _: [(); 144] = [(); core::mem::offset_of!(nvt_ts_mem_map, BOOT_RDY_ADDR)];
const _: [(); 148] = [(); core::mem::offset_of!(nvt_ts_mem_map, ACI_ERR_CLR_ADDR)];
const _: [(); 152] = [(); core::mem::offset_of!(nvt_ts_mem_map, POR_CD_ADDR)];
const _: [(); 156] = [(); core::mem::offset_of!(nvt_ts_mem_map, TX_AUTO_COPY_EN)];
const _: [(); 160] = [(); core::mem::offset_of!(nvt_ts_mem_map, SPI_DMA_TX_INFO)];
const _: [(); 164] = [(); core::mem::offset_of!(nvt_ts_mem_map, BLD_LENGTH_ADDR)];
const _: [(); 168] = [(); core::mem::offset_of!(nvt_ts_mem_map, ILM_LENGTH_ADDR)];
const _: [(); 172] = [(); core::mem::offset_of!(nvt_ts_mem_map, DLM_LENGTH_ADDR)];
const _: [(); 176] = [(); core::mem::offset_of!(nvt_ts_mem_map, BLD_DES_ADDR)];
const _: [(); 180] = [(); core::mem::offset_of!(nvt_ts_mem_map, ILM_DES_ADDR)];
const _: [(); 184] = [(); core::mem::offset_of!(nvt_ts_mem_map, DLM_DES_ADDR)];
const _: [(); 188] = [(); core::mem::offset_of!(nvt_ts_mem_map, G_ILM_CHECKSUM_ADDR)];
const _: [(); 192] = [(); core::mem::offset_of!(nvt_ts_mem_map, G_DLM_CHECKSUM_ADDR)];
const _: [(); 196] = [(); core::mem::offset_of!(nvt_ts_mem_map, R_ILM_CHECKSUM_ADDR)];
const _: [(); 200] = [(); core::mem::offset_of!(nvt_ts_mem_map, R_DLM_CHECKSUM_ADDR)];
const _: [(); 204] = [(); core::mem::offset_of!(nvt_ts_mem_map, DMA_CRC_EN_ADDR)];
const _: [(); 208] = [(); core::mem::offset_of!(nvt_ts_mem_map, BLD_ILM_DLM_CRC_ADDR)];
const _: [(); 212] = [(); core::mem::offset_of!(nvt_ts_mem_map, DMA_CRC_FLAG_ADDR)];
const _: [(); 216] = [(); core::mem::offset_of!(nvt_ts_mem_map, SPI_DMA_VAL_ADDR)];
const _: [(); 220] = [(); core::mem::offset_of!(nvt_ts_mem_map, XM_HTC_POLL_INFO_ADDR)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nvt_ts_reg {
    pub addr: u32, // offset=0
    pub mask: u8, // offset=4
    _pad_0: [u8; 3],
}
unsafe impl Sync for nvt_ts_reg {}
const _: [(); 8] = [(); core::mem::size_of::<nvt_ts_reg>()];
const _: [(); 4] = [(); core::mem::align_of::<nvt_ts_reg>()];
const _: [(); 0] = [(); core::mem::offset_of!(nvt_ts_reg, addr)];
const _: [(); 4] = [(); core::mem::offset_of!(nvt_ts_reg, mask)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nvt_ts_trim_id_table {
    pub id: [u8; 6], // offset=0
    pub mask: [u8; 6], // offset=6
    _pad_0: [u8; 4],
    pub mmap: *const nvt_ts_mem_map, // offset=16
    pub mmap_casc: *const nvt_ts_mem_map, // offset=24
    pub hwinfo: *const nvt_ts_hw_info, // offset=32
}
unsafe impl Sync for nvt_ts_trim_id_table {}
const _: [(); 40] = [(); core::mem::size_of::<nvt_ts_trim_id_table>()];
const _: [(); 8] = [(); core::mem::align_of::<nvt_ts_trim_id_table>()];
const _: [(); 0] = [(); core::mem::offset_of!(nvt_ts_trim_id_table, id)];
const _: [(); 6] = [(); core::mem::offset_of!(nvt_ts_trim_id_table, mask)];
const _: [(); 16] = [(); core::mem::offset_of!(nvt_ts_trim_id_table, mmap)];
const _: [(); 24] = [(); core::mem::offset_of!(nvt_ts_trim_id_table, mmap_casc)];
const _: [(); 32] = [(); core::mem::offset_of!(nvt_ts_trim_id_table, hwinfo)];

// kernel-abi | clang sizeof=200 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct of_device_id {
    _pad_0: [u8; 64],
    pub compatible: [u8; 128], // offset=64
    _pad_1: [u8; 8],
}
unsafe impl Sync for of_device_id {}
const _: [(); 200] = [(); core::mem::size_of::<of_device_id>()];
const _: [(); 8] = [(); core::mem::align_of::<of_device_id>()];
const _: [(); 64] = [(); core::mem::offset_of!(of_device_id, compatible)];

// module-local | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pinctrl { _opaque: [u8; 0] }
unsafe impl Sync for pinctrl {}

// module-local | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pinctrl_state { _opaque: [u8; 0] }
unsafe impl Sync for pinctrl_state {}

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct pm_qos_request {
    _pad_0: [u8; 48],
}
unsafe impl Sync for pm_qos_request {}
const _: [(); 48] = [(); core::mem::size_of::<pm_qos_request>()];
const _: [(); 8] = [(); core::mem::align_of::<pm_qos_request>()];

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

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qrwlock {
    pub cnts: atomic_t, // offset=0
    pub wait_lock: qspinlock, // offset=4
}
unsafe impl Sync for qrwlock {}
const _: [(); 8] = [(); core::mem::size_of::<qrwlock>()];
const _: [(); 4] = [(); core::mem::align_of::<qrwlock>()];
const _: [(); 0] = [(); core::mem::offset_of!(qrwlock, cnts)];
const _: [(); 4] = [(); core::mem::offset_of!(qrwlock, wait_lock)];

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

// kernel-abi | clang sizeof=36 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rtc_time {
    pub tm_sec: i32, // offset=0
    pub tm_min: i32, // offset=4
    pub tm_hour: i32, // offset=8
    _pad_0: [u8; 24],
}
unsafe impl Sync for rtc_time {}
const _: [(); 36] = [(); core::mem::size_of::<rtc_time>()];
const _: [(); 4] = [(); core::mem::align_of::<rtc_time>()];
const _: [(); 0] = [(); core::mem::offset_of!(rtc_time, tm_sec)];
const _: [(); 4] = [(); core::mem::offset_of!(rtc_time, tm_min)];
const _: [(); 8] = [(); core::mem::offset_of!(rtc_time, tm_hour)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rwlock {
    pub raw_lock: qrwlock, // offset=0
}
unsafe impl Sync for rwlock {}
const _: [(); 8] = [(); core::mem::size_of::<rwlock>()];
const _: [(); 4] = [(); core::mem::align_of::<rwlock>()];
const _: [(); 0] = [(); core::mem::offset_of!(rwlock, raw_lock)];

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

// kernel-abi | clang sizeof=112 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct seq_file {
    _pad_0: [u8; 112],
}
unsafe impl Sync for seq_file {}
const _: [(); 112] = [(); core::mem::size_of::<seq_file>()];
const _: [(); 8] = [(); core::mem::align_of::<seq_file>()];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct seq_operations {
    pub start: Option<unsafe extern "C" fn(*mut seq_file, *mut i64) -> *mut core::ffi::c_void>, // offset=0
    pub stop: Option<unsafe extern "C" fn(*mut seq_file, *mut core::ffi::c_void)>, // offset=8
    pub next: Option<unsafe extern "C" fn(*mut seq_file, *mut core::ffi::c_void, *mut i64) -> *mut core::ffi::c_void>, // offset=16
    pub show: Option<unsafe extern "C" fn(*mut seq_file, *mut core::ffi::c_void) -> i32>, // offset=24
}
unsafe impl Sync for seq_operations {}
const _: [(); 32] = [(); core::mem::size_of::<seq_operations>()];
const _: [(); 8] = [(); core::mem::align_of::<seq_operations>()];
const _: [(); 0] = [(); core::mem::offset_of!(seq_operations, start)];
const _: [(); 8] = [(); core::mem::offset_of!(seq_operations, stop)];
const _: [(); 16] = [(); core::mem::offset_of!(seq_operations, next)];
const _: [(); 24] = [(); core::mem::offset_of!(seq_operations, show)];

// kernel-abi | clang sizeof=1456 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spi_controller {
    _pad_0: [u8; 868],
    pub flags: u16, // offset=868
    _pad_1: [u8; 178],
    pub kworker: *mut kthread_worker, // offset=1048
    _pad_2: [u8; 400],
}
unsafe impl Sync for spi_controller {}
const _: [(); 1456] = [(); core::mem::size_of::<spi_controller>()];
const _: [(); 8] = [(); core::mem::align_of::<spi_controller>()];
const _: [(); 868] = [(); core::mem::offset_of!(spi_controller, flags)];
const _: [(); 1048] = [(); core::mem::offset_of!(spi_controller, kworker)];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spi_delay {
    pub value: u16, // offset=0
    pub unit: u8, // offset=2
    _pad_0: [u8; 1],
}
unsafe impl Sync for spi_delay {}
const _: [(); 4] = [(); core::mem::size_of::<spi_delay>()];
const _: [(); 2] = [(); core::mem::align_of::<spi_delay>()];
const _: [(); 0] = [(); core::mem::offset_of!(spi_delay, value)];
const _: [(); 2] = [(); core::mem::offset_of!(spi_delay, unit)];

// kernel-abi | clang sizeof=1008 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spi_device {
    pub dev: device, // offset=0
    pub controller: *mut spi_controller, // offset=824
    pub max_speed_hz: u32, // offset=832
    pub bits_per_word: u8, // offset=836
    _pad_0: [u8; 3],
    pub mode: u32, // offset=840
    pub irq: i32, // offset=844
    _pad_1: [u8; 60],
    pub cs_setup: spi_delay, // offset=908
    pub cs_hold: spi_delay, // offset=912
    _pad_2: [u8; 92],
}
unsafe impl Sync for spi_device {}
const _: [(); 1008] = [(); core::mem::size_of::<spi_device>()];
const _: [(); 8] = [(); core::mem::align_of::<spi_device>()];
const _: [(); 0] = [(); core::mem::offset_of!(spi_device, dev)];
const _: [(); 824] = [(); core::mem::offset_of!(spi_device, controller)];
const _: [(); 832] = [(); core::mem::offset_of!(spi_device, max_speed_hz)];
const _: [(); 836] = [(); core::mem::offset_of!(spi_device, bits_per_word)];
const _: [(); 840] = [(); core::mem::offset_of!(spi_device, mode)];
const _: [(); 844] = [(); core::mem::offset_of!(spi_device, irq)];
const _: [(); 908] = [(); core::mem::offset_of!(spi_device, cs_setup)];
const _: [(); 912] = [(); core::mem::offset_of!(spi_device, cs_hold)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spi_device_id {
    pub name: [u8; 32], // offset=0
    pub driver_data: u64, // offset=32
}
unsafe impl Sync for spi_device_id {}
const _: [(); 40] = [(); core::mem::size_of::<spi_device_id>()];
const _: [(); 8] = [(); core::mem::align_of::<spi_device_id>()];
const _: [(); 0] = [(); core::mem::offset_of!(spi_device_id, name)];
const _: [(); 32] = [(); core::mem::offset_of!(spi_device_id, driver_data)];

// kernel-abi | clang sizeof=184 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spi_driver {
    pub id_table: *const spi_device_id, // offset=0
    pub probe: Option<unsafe extern "C" fn(*mut spi_device) -> i32>, // offset=8
    pub remove: Option<unsafe extern "C" fn(*mut spi_device)>, // offset=16
    _pad_0: [u8; 8],
    pub driver: device_driver, // offset=32
}
unsafe impl Sync for spi_driver {}
const _: [(); 184] = [(); core::mem::size_of::<spi_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<spi_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(spi_driver, id_table)];
const _: [(); 8] = [(); core::mem::offset_of!(spi_driver, probe)];
const _: [(); 16] = [(); core::mem::offset_of!(spi_driver, remove)];
const _: [(); 32] = [(); core::mem::offset_of!(spi_driver, driver)];

// kernel-abi | clang sizeof=112 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct spi_message {
    _pad_0: [u8; 112],
}
unsafe impl Sync for spi_message {}
const _: [(); 112] = [(); core::mem::size_of::<spi_message>()];
const _: [(); 8] = [(); core::mem::align_of::<spi_message>()];

// kernel-abi | clang sizeof=136 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spi_transfer {
    pub tx_buf: *const core::ffi::c_void, // offset=0
    pub rx_buf: *mut core::ffi::c_void, // offset=8
    pub len: u32, // offset=16
    _pad_0: [u8; 116],
}
unsafe impl Sync for spi_transfer {}
const _: [(); 136] = [(); core::mem::size_of::<spi_transfer>()];
const _: [(); 8] = [(); core::mem::align_of::<spi_transfer>()];
const _: [(); 0] = [(); core::mem::offset_of!(spi_transfer, tx_buf)];
const _: [(); 8] = [(); core::mem::offset_of!(spi_transfer, rx_buf)];
const _: [(); 16] = [(); core::mem::offset_of!(spi_transfer, len)];

// kernel-abi | clang sizeof=3968 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct task_struct {
    _pad_0: [u8; 3968],
}
unsafe impl Sync for task_struct {}
const _: [(); 3968] = [(); core::mem::size_of::<task_struct>()];
const _: [(); 64] = [(); core::mem::align_of::<task_struct>()];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct timer_list {
    _pad_0: [u8; 40],
}
unsafe impl Sync for timer_list {}
const _: [(); 40] = [(); core::mem::size_of::<timer_list>()];
const _: [(); 8] = [(); core::mem::align_of::<timer_list>()];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct timespec64 {
    pub tv_sec: i64, // offset=0
    pub tv_nsec: i64, // offset=8
}
unsafe impl Sync for timespec64 {}
const _: [(); 16] = [(); core::mem::size_of::<timespec64>()];
const _: [(); 8] = [(); core::mem::align_of::<timespec64>()];
const _: [(); 0] = [(); core::mem::offset_of!(timespec64, tv_sec)];
const _: [(); 8] = [(); core::mem::offset_of!(timespec64, tv_nsec)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct timezone {
    pub tz_minuteswest: i32, // offset=0
    _pad_0: [u8; 4],
}
unsafe impl Sync for timezone {}
const _: [(); 8] = [(); core::mem::size_of::<timezone>()];
const _: [(); 4] = [(); core::mem::align_of::<timezone>()];
const _: [(); 0] = [(); core::mem::offset_of!(timezone, tz_minuteswest)];

// module-local | clang sizeof=5216 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct tp_frame {
    pub time_ns: i64, // offset=0
    pub frame_cnt: u64, // offset=8
    pub fod_pressed: i32, // offset=16
    pub fod_trackingId: i32, // offset=20
    pub tp_raw: [u8; 5192], // offset=24
}
unsafe impl Sync for tp_frame {}
const _: [(); 5216] = [(); core::mem::size_of::<tp_frame>()];
const _: [(); 8] = [(); core::mem::align_of::<tp_frame>()];
const _: [(); 0] = [(); core::mem::offset_of!(tp_frame, time_ns)];
const _: [(); 8] = [(); core::mem::offset_of!(tp_frame, frame_cnt)];
const _: [(); 16] = [(); core::mem::offset_of!(tp_frame, fod_pressed)];
const _: [(); 20] = [(); core::mem::offset_of!(tp_frame, fod_trackingId)];
const _: [(); 24] = [(); core::mem::offset_of!(tp_frame, tp_raw)];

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

