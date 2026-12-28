// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum MI_TP_LOG_LEVEL
pub const MI_TP_LOG_ALWAYS: u32 = 0 as u32;
pub const MI_TP_LOG_ERROR: u32 = 1 as u32;
pub const MI_TP_LOG_WARNING: u32 = 2 as u32;
pub const MI_TP_LOG_INFO: u32 = 3 as u32;
pub const MI_TP_LOG_DEBUG: u32 = 4 as u32;
pub const MI_TP_LOG_VERBOSE: u32 = 5 as u32;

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

// enum finger_point_prop_t
pub const FINGER_SLOT: u32 = 0 as u32;
pub const FINGER_MAJOR: u32 = 1 as u32;
pub const FINGER_MINOR: u32 = 2 as u32;
pub const MAX_FINGER_POINT_PROP: u32 = 10 as u32;

// enum freq_qos_req_type
pub const FREQ_QOS_MIN: u32 = 1 as u32;
pub const FREQ_QOS_MAX: u32 = 2 as u32;

// enum gamespace_reject_reason
pub const GAMESPACE_REJECT_NONE: u32 = 0 as u32;
pub const GAMESPACE_REJECT_EDGE: u32 = 1 as u32;
pub const GAMESPACE_REJECT_GRIP: u32 = 2 as u32;

// enum ic_product_code
pub const ST_PRI: u32 = 16 as u32;
pub const ST_SEC: u32 = 17 as u32;
pub const FOCAL_PRI: u32 = 32 as u32;
pub const FOCAL_SEC: u32 = 33 as u32;
pub const GOODIX_PRI: u32 = 48 as u32;
pub const GOODIX_SEC: u32 = 49 as u32;
pub const SYNA_PRI: u32 = 64 as u32;
pub const SYNA_SEC: u32 = 65 as u32;
pub const NVT_PRI: u32 = 80 as u32;
pub const HIMAX_PRI: u32 = 96 as u32;

// enum input_style_t
pub const INPUT_STYLE_FINGER: u32 = 0 as u32;
pub const INPUT_STYLE_STYLUS: u32 = 1 as u32;
pub const INPUT_STYLE_INVALID: u32 = 2 as u32;

// enum panel_event_notification_type
pub const DRM_PANEL_EVENT_NONE: u32 = 0 as u32;
pub const DRM_PANEL_EVENT_BLANK: u32 = 1 as u32;
pub const DRM_PANEL_EVENT_UNBLANK: u32 = 2 as u32;
pub const DRM_PANEL_EVENT_BLANK_LP: u32 = 3 as u32;
pub const DRM_PANEL_EVENT_FPS_CHANGE: u32 = 4 as u32;
pub const DRM_PANEL_EVENT_HBM_ON: u32 = 5 as u32;
pub const DRM_PANEL_EVENT_HBM_OFF: u32 = 6 as u32;
pub const DRM_PANEL_EVENT_MAX: u32 = 7 as u32;

// enum panel_event_notifier_client
pub const PANEL_EVENT_NOTIFIER_CLIENT_PRIMARY_TOUCH: u32 = 0 as u32;
pub const PANEL_EVENT_NOTIFIER_CLIENT_SECONDARY_TOUCH: u32 = 1 as u32;
pub const PANEL_EVENT_NOTIFIER_CLIENT_ECM: u32 = 2 as u32;
pub const PANEL_EVENT_NOTIFIER_CLIENT_BATTERY_CHARGER: u32 = 3 as u32;
pub const PANEL_EVENT_NOTIFIER_CLIENT_FINGERPRINT: u32 = 4 as u32;
pub const PANEL_EVENT_NOTIFIER_CLIENT_FINGERPRINT_SECOND: u32 = 5 as u32;
pub const PANEL_EVENT_NOTIFIER_CLIENT_THERMAL: u32 = 6 as u32;
pub const PANEL_EVENT_NOTIFIER_CLIENT_THERMAL_SECOND: u32 = 7 as u32;
pub const PANEL_EVENT_NOTIFIER_CLIENT_MAX: u32 = 8 as u32;

// enum panel_event_notifier_tag
pub const PANEL_EVENT_NOTIFICATION_NONE: u32 = 0 as u32;
pub const PANEL_EVENT_NOTIFICATION_PRIMARY: u32 = 1 as u32;
pub const PANEL_EVENT_NOTIFICATION_SECONDARY: u32 = 2 as u32;
pub const PANEL_EVENT_NOTIFICATION_MAX: u32 = 3 as u32;

// enum point_action_t
pub const ACTION_DOWN: u32 = 0 as u32;
pub const ACTION_MOVE: u32 = 1 as u32;
pub const ACTION_UP: u32 = 2 as u32;
pub const ACTION_HOVER: u32 = 3 as u32;

// enum poll_notify_type
pub const COMMON_DATA_NOTIFY: u32 = 0 as u32;
pub const FRAME_DATA_NOTIFY: u32 = 1 as u32;
pub const RAW_DATA_NOTIFY: u32 = 2 as u32;

// enum power_supply_property
pub const POWER_SUPPLY_PROP_STATUS: u32 = 0 as u32;
pub const POWER_SUPPLY_PROP_CHARGE_TYPE: u32 = 1 as u32;
pub const POWER_SUPPLY_PROP_CHARGE_TYPES: u32 = 2 as u32;
pub const POWER_SUPPLY_PROP_HEALTH: u32 = 3 as u32;
pub const POWER_SUPPLY_PROP_PRESENT: u32 = 4 as u32;
pub const POWER_SUPPLY_PROP_ONLINE: u32 = 5 as u32;
pub const POWER_SUPPLY_PROP_AUTHENTIC: u32 = 6 as u32;
pub const POWER_SUPPLY_PROP_TECHNOLOGY: u32 = 7 as u32;
pub const POWER_SUPPLY_PROP_CYCLE_COUNT: u32 = 8 as u32;
pub const POWER_SUPPLY_PROP_VOLTAGE_MAX: u32 = 9 as u32;
pub const POWER_SUPPLY_PROP_VOLTAGE_MIN: u32 = 10 as u32;
pub const POWER_SUPPLY_PROP_VOLTAGE_MAX_DESIGN: u32 = 11 as u32;
pub const POWER_SUPPLY_PROP_VOLTAGE_MIN_DESIGN: u32 = 12 as u32;
pub const POWER_SUPPLY_PROP_VOLTAGE_NOW: u32 = 13 as u32;
pub const POWER_SUPPLY_PROP_VOLTAGE_AVG: u32 = 14 as u32;
pub const POWER_SUPPLY_PROP_VOLTAGE_OCV: u32 = 15 as u32;
pub const POWER_SUPPLY_PROP_VOLTAGE_BOOT: u32 = 16 as u32;
pub const POWER_SUPPLY_PROP_CURRENT_MAX: u32 = 17 as u32;
pub const POWER_SUPPLY_PROP_CURRENT_NOW: u32 = 18 as u32;
pub const POWER_SUPPLY_PROP_CURRENT_AVG: u32 = 19 as u32;
pub const POWER_SUPPLY_PROP_CURRENT_BOOT: u32 = 20 as u32;
pub const POWER_SUPPLY_PROP_POWER_NOW: u32 = 21 as u32;
pub const POWER_SUPPLY_PROP_POWER_AVG: u32 = 22 as u32;
pub const POWER_SUPPLY_PROP_CHARGE_FULL_DESIGN: u32 = 23 as u32;
pub const POWER_SUPPLY_PROP_CHARGE_EMPTY_DESIGN: u32 = 24 as u32;
pub const POWER_SUPPLY_PROP_CHARGE_FULL: u32 = 25 as u32;
pub const POWER_SUPPLY_PROP_CHARGE_EMPTY: u32 = 26 as u32;
pub const POWER_SUPPLY_PROP_CHARGE_NOW: u32 = 27 as u32;
pub const POWER_SUPPLY_PROP_CHARGE_AVG: u32 = 28 as u32;
pub const POWER_SUPPLY_PROP_CHARGE_COUNTER: u32 = 29 as u32;
pub const POWER_SUPPLY_PROP_CONSTANT_CHARGE_CURRENT: u32 = 30 as u32;
pub const POWER_SUPPLY_PROP_CONSTANT_CHARGE_CURRENT_MAX: u32 = 31 as u32;
pub const POWER_SUPPLY_PROP_CONSTANT_CHARGE_VOLTAGE: u32 = 32 as u32;
pub const POWER_SUPPLY_PROP_CONSTANT_CHARGE_VOLTAGE_MAX: u32 = 33 as u32;
pub const POWER_SUPPLY_PROP_CHARGE_CONTROL_LIMIT: u32 = 34 as u32;
pub const POWER_SUPPLY_PROP_CHARGE_CONTROL_LIMIT_MAX: u32 = 35 as u32;
pub const POWER_SUPPLY_PROP_CHARGE_CONTROL_START_THRESHOLD: u32 = 36 as u32;
pub const POWER_SUPPLY_PROP_CHARGE_CONTROL_END_THRESHOLD: u32 = 37 as u32;
pub const POWER_SUPPLY_PROP_CHARGE_BEHAVIOUR: u32 = 38 as u32;
pub const POWER_SUPPLY_PROP_INPUT_CURRENT_LIMIT: u32 = 39 as u32;
pub const POWER_SUPPLY_PROP_INPUT_VOLTAGE_LIMIT: u32 = 40 as u32;
pub const POWER_SUPPLY_PROP_INPUT_POWER_LIMIT: u32 = 41 as u32;
pub const POWER_SUPPLY_PROP_ENERGY_FULL_DESIGN: u32 = 42 as u32;
pub const POWER_SUPPLY_PROP_ENERGY_EMPTY_DESIGN: u32 = 43 as u32;
pub const POWER_SUPPLY_PROP_ENERGY_FULL: u32 = 44 as u32;
pub const POWER_SUPPLY_PROP_ENERGY_EMPTY: u32 = 45 as u32;
pub const POWER_SUPPLY_PROP_ENERGY_NOW: u32 = 46 as u32;
pub const POWER_SUPPLY_PROP_ENERGY_AVG: u32 = 47 as u32;
pub const POWER_SUPPLY_PROP_CAPACITY: u32 = 48 as u32;
pub const POWER_SUPPLY_PROP_CAPACITY_ALERT_MIN: u32 = 49 as u32;
pub const POWER_SUPPLY_PROP_CAPACITY_ALERT_MAX: u32 = 50 as u32;
pub const POWER_SUPPLY_PROP_CAPACITY_ERROR_MARGIN: u32 = 51 as u32;
pub const POWER_SUPPLY_PROP_CAPACITY_LEVEL: u32 = 52 as u32;
pub const POWER_SUPPLY_PROP_TEMP: u32 = 53 as u32;
pub const POWER_SUPPLY_PROP_TEMP_MAX: u32 = 54 as u32;
pub const POWER_SUPPLY_PROP_TEMP_MIN: u32 = 55 as u32;
pub const POWER_SUPPLY_PROP_TEMP_ALERT_MIN: u32 = 56 as u32;
pub const POWER_SUPPLY_PROP_TEMP_ALERT_MAX: u32 = 57 as u32;
pub const POWER_SUPPLY_PROP_TEMP_AMBIENT: u32 = 58 as u32;
pub const POWER_SUPPLY_PROP_TEMP_AMBIENT_ALERT_MIN: u32 = 59 as u32;
pub const POWER_SUPPLY_PROP_TEMP_AMBIENT_ALERT_MAX: u32 = 60 as u32;
pub const POWER_SUPPLY_PROP_TIME_TO_EMPTY_NOW: u32 = 61 as u32;
pub const POWER_SUPPLY_PROP_TIME_TO_EMPTY_AVG: u32 = 62 as u32;
pub const POWER_SUPPLY_PROP_TIME_TO_FULL_NOW: u32 = 63 as u32;
pub const POWER_SUPPLY_PROP_TIME_TO_FULL_AVG: u32 = 64 as u32;
pub const POWER_SUPPLY_PROP_TYPE: u32 = 65 as u32;
pub const POWER_SUPPLY_PROP_USB_TYPE: u32 = 66 as u32;
pub const POWER_SUPPLY_PROP_SCOPE: u32 = 67 as u32;
pub const POWER_SUPPLY_PROP_PRECHARGE_CURRENT: u32 = 68 as u32;
pub const POWER_SUPPLY_PROP_CHARGE_TERM_CURRENT: u32 = 69 as u32;
pub const POWER_SUPPLY_PROP_CALIBRATE: u32 = 70 as u32;
pub const POWER_SUPPLY_PROP_MANUFACTURE_YEAR: u32 = 71 as u32;
pub const POWER_SUPPLY_PROP_MANUFACTURE_MONTH: u32 = 72 as u32;
pub const POWER_SUPPLY_PROP_MANUFACTURE_DAY: u32 = 73 as u32;
pub const POWER_SUPPLY_PROP_INTERNAL_RESISTANCE: u32 = 74 as u32;
pub const POWER_SUPPLY_PROP_STATE_OF_HEALTH: u32 = 75 as u32;
pub const POWER_SUPPLY_PROP_LOAD_SWITCH: u32 = 76 as u32;
pub const POWER_SUPPLY_PROP_MODEL_NAME: u32 = 77 as u32;
pub const POWER_SUPPLY_PROP_MANUFACTURER: u32 = 78 as u32;
pub const POWER_SUPPLY_PROP_SERIAL_NUMBER: u32 = 79 as u32;

// enum stylus_point_prop_t
pub const STYLUS_SLOT: u32 = 0 as u32;
pub const STYLUS_TILT_X: u32 = 1 as u32;
pub const STYLUS_TILT_Y: u32 = 2 as u32;
pub const STYLUS_DISTANCE: u32 = 3 as u32;
pub const STYLUS_PRESSURE: u32 = 4 as u32;
pub const MAX_STYLUS_POINT_PROP: u32 = 10 as u32;

// enum touch_state
pub const EVENT_INIT: u32 = 0 as u32;
pub const EVENT_DOWN: u32 = 1 as u32;
pub const EVENT_UP: u32 = 2 as u32;

// enum xiaomi_touch_mode_dts_index
pub const MI_DTS_GET_MAX_INDEX: u32 = 0 as u32;
pub const MI_DTS_GET_MIN_INDEX: u32 = 1 as u32;
pub const MI_DTS_GET_DEF_INDEX: u32 = 2 as u32;
pub const MI_DTS_SET_CUR_INDEX: u32 = 3 as u32;
pub const MI_DTS_GET_CUR_INDEX: u32 = 4 as u32;

// module-local | clang sizeof=52 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_0065574a4db3 {
    pub x: i32, // offset=0
    pub y: i32, // offset=4
    pub prop: [i32; 10], // offset=8
    pub point_action: u32, // offset=48
}
unsafe impl Sync for __anon_rec_0065574a4db3 {}
const _: [(); 52] = [(); core::mem::size_of::<__anon_rec_0065574a4db3>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_0065574a4db3>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_0065574a4db3, x)];
const _: [(); 4] = [(); core::mem::offset_of!(__anon_rec_0065574a4db3, y)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_0065574a4db3, prop)];
const _: [(); 48] = [(); core::mem::offset_of!(__anon_rec_0065574a4db3, point_action)];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_1876d37c87ce {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_1876d37c87ce {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_1876d37c87ce>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_1876d37c87ce>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_236584b8403a {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_236584b8403a {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_236584b8403a>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_236584b8403a>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_4c8f42e4e3a0 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_4c8f42e4e3a0 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_4c8f42e4e3a0>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_4c8f42e4e3a0>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_515ca4e18f05 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_515ca4e18f05 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_515ca4e18f05>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_515ca4e18f05>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_6a76dc8de1e1 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_6a76dc8de1e1 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_6a76dc8de1e1>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_6a76dc8de1e1>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_7044baa14465 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_7044baa14465 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_7044baa14465>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_7044baa14465>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_753bd5b5906b {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_753bd5b5906b {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_753bd5b5906b>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_753bd5b5906b>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_75658f06fdd8 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_75658f06fdd8 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_75658f06fdd8>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_75658f06fdd8>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_758f481f2150 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_758f481f2150 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_758f481f2150>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_758f481f2150>()];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_81c312f35e02 {
    pub vm_start: u64,
    pub vm_end: u64,
    pub _kforge_size_pad: [u8; 16],
}
unsafe impl Sync for __anon_rec_81c312f35e02 {}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_81c312f35e02>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_81c312f35e02>()];

// module-local | clang sizeof=72 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_8c6e447b85bd {
    pub top: i32, // offset=0
    pub bottom: i32, // offset=4
    pub full_flag: bool, // offset=8
    _pad_0: [u8; 1],
    pub abnormal_event: [abnormal_event; 10], // offset=10
    _pad_1: [u8; 2],
}
unsafe impl Sync for __anon_rec_8c6e447b85bd {}
const _: [(); 72] = [(); core::mem::size_of::<__anon_rec_8c6e447b85bd>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_8c6e447b85bd>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_8c6e447b85bd, top)];
const _: [(); 4] = [(); core::mem::offset_of!(__anon_rec_8c6e447b85bd, bottom)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_8c6e447b85bd, full_flag)];
const _: [(); 10] = [(); core::mem::offset_of!(__anon_rec_8c6e447b85bd, abnormal_event)];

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
pub struct __anon_rec_9944bfd32d90 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_9944bfd32d90 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_9944bfd32d90>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_9944bfd32d90>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_9e6594283df9 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_9e6594283df9 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_9e6594283df9>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_9e6594283df9>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_a35caf4d3309 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_a35caf4d3309 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_a35caf4d3309>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_a35caf4d3309>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_bc76e6f51a37 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_bc76e6f51a37 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_bc76e6f51a37>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_bc76e6f51a37>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_c73be03a31fe {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_c73be03a31fe {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_c73be03a31fe>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_c73be03a31fe>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d1657babd4ac {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d1657babd4ac {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d1657babd4ac>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d1657babd4ac>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d18f33692b5c {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d18f33692b5c {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d18f33692b5c>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d18f33692b5c>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d18f337568b8 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d18f337568b8 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d18f337568b8>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d18f337568b8>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d65c96bbb504 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d65c96bbb504 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d65c96bbb504>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d65c96bbb504>()];

// module-local | clang sizeof=52 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_daee7bb0289b {
    pub x: i32, // offset=0
    pub y: i32, // offset=4
    pub prop: [i32; 10], // offset=8
    pub point_action: u32, // offset=48
}
unsafe impl Sync for __anon_rec_daee7bb0289b {}
const _: [(); 52] = [(); core::mem::size_of::<__anon_rec_daee7bb0289b>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_daee7bb0289b>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_daee7bb0289b, x)];
const _: [(); 4] = [(); core::mem::offset_of!(__anon_rec_daee7bb0289b, y)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_daee7bb0289b, prop)];
const _: [(); 48] = [(); core::mem::offset_of!(__anon_rec_daee7bb0289b, point_action)];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_db8f171a115a {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_db8f171a115a {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_db8f171a115a>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_db8f171a115a>()];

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
pub struct __anon_rec_f03be3fbb6d2 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_f03be3fbb6d2 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_f03be3fbb6d2>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_f03be3fbb6d2>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f03be41d08e6 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_f03be41d08e6 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_f03be41d08e6>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_f03be41d08e6>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f0659d3d80e3 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_f0659d3d80e3 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_f0659d3d80e3>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_f0659d3d80e3>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f544ab25094a {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_f544ab25094a {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_f544ab25094a>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_f544ab25094a>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f56e6461e4d6 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_f56e6461e4d6 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_f56e6461e4d6>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_f56e6461e4d6>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f5981d7a084e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_f5981d7a084e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_f5981d7a084e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_f5981d7a084e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f5981d825cd3 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_f5981d825cd3 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_f5981d825cd3>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_f5981d825cd3>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_fa8f38ab3aba {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_fa8f38ab3aba {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_fa8f38ab3aba>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_fa8f38ab3aba>()];

// module-local | clang sizeof=6 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct abnormal_event {
    pub r#type: u16, // offset=0
    pub code: u16, // offset=2
    pub value: u16, // offset=4
}
unsafe impl Sync for abnormal_event {}
const _: [(); 6] = [(); core::mem::size_of::<abnormal_event>()];
const _: [(); 2] = [(); core::mem::align_of::<abnormal_event>()];
const _: [(); 0] = [(); core::mem::offset_of!(abnormal_event, r#type)];
const _: [(); 2] = [(); core::mem::offset_of!(abnormal_event, code)];
const _: [(); 4] = [(); core::mem::offset_of!(abnormal_event, value)];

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

// kernel-abi | clang sizeof=96 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct class {
    _pad_0: [u8; 96],
}
unsafe impl Sync for class {}
const _: [(); 96] = [(); core::mem::size_of::<class>()];
const _: [(); 8] = [(); core::mem::align_of::<class>()];

// kernel-abi | clang sizeof=1032 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct common_data {
    pub touch_id: i8, // offset=0
    pub cmd: u8, // offset=1
    pub mode: u16, // offset=2
    pub data_len: u16, // offset=4
    _pad_0: [u8; 2],
    pub data_buf: [i32; 256], // offset=8
}
unsafe impl Sync for common_data {}
const _: [(); 1032] = [(); core::mem::size_of::<common_data>()];
const _: [(); 4] = [(); core::mem::align_of::<common_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(common_data, touch_id)];
const _: [(); 1] = [(); core::mem::offset_of!(common_data, cmd)];
const _: [(); 2] = [(); core::mem::offset_of!(common_data, mode)];
const _: [(); 4] = [(); core::mem::offset_of!(common_data, data_len)];
const _: [(); 8] = [(); core::mem::offset_of!(common_data, data_buf)];

// kernel-abi | clang sizeof=768 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cpufreq_policy {
    _pad_0: [u8; 144],
    pub constraints: freq_constraints, // offset=144
    _pad_1: [u8; 464],
}
unsafe impl Sync for cpufreq_policy {}
const _: [(); 768] = [(); core::mem::size_of::<cpufreq_policy>()];
const _: [(); 8] = [(); core::mem::align_of::<cpufreq_policy>()];
const _: [(); 144] = [(); core::mem::offset_of!(cpufreq_policy, constraints)];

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
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dentry {
    _pad_0: [u8; 56],
    pub d_shortname: shortname_store, // offset=56
    _pad_1: [u8; 96],
}
unsafe impl Sync for dentry {}
const _: [(); 192] = [(); core::mem::size_of::<dentry>()];
const _: [(); 8] = [(); core::mem::align_of::<dentry>()];
const _: [(); 56] = [(); core::mem::offset_of!(dentry, d_shortname)];

// kernel-abi | clang sizeof=824 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device {
    pub kobj: kobject, // offset=0
    _pad_0: [u8; 648],
    pub of_node: *mut device_node, // offset=712
    _pad_1: [u8; 104],
}
unsafe impl Sync for device {}
const _: [(); 824] = [(); core::mem::size_of::<device>()];
const _: [(); 8] = [(); core::mem::align_of::<device>()];
const _: [(); 0] = [(); core::mem::offset_of!(device, kobj)];
const _: [(); 712] = [(); core::mem::offset_of!(device, of_node)];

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

// kernel-abi | clang sizeof=152 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device_driver {
    pub name: *const u8, // offset=0
    _pad_0: [u8; 32],
    pub of_match_table: *const of_device_id, // offset=40
    _pad_1: [u8; 104],
}
unsafe impl Sync for device_driver {}
const _: [(); 152] = [(); core::mem::size_of::<device_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<device_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(device_driver, name)];
const _: [(); 40] = [(); core::mem::offset_of!(device_driver, of_match_table)];

// kernel-abi | clang sizeof=208 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct device_node {
    _pad_0: [u8; 208],
}
unsafe impl Sync for device_node {}
const _: [(); 208] = [(); core::mem::size_of::<device_node>()];
const _: [(); 8] = [(); core::mem::align_of::<device_node>()];

// kernel-abi | clang sizeof=2864 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct drm_panel {
    _pad_0: [u8; 2864],
}
unsafe impl Sync for drm_panel {}
const _: [(); 2864] = [(); core::mem::size_of::<drm_panel>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_panel>()];

// kernel-abi | clang sizeof=176 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct file {
    _pad_0: [u8; 24],
    pub private_data: *mut core::ffi::c_void, // offset=24
    _pad_1: [u8; 32],
    pub f_path: path, // offset=64
    _pad_2: [u8; 96],
}
unsafe impl Sync for file {}
const _: [(); 176] = [(); core::mem::size_of::<file>()];
const _: [(); 8] = [(); core::mem::align_of::<file>()];
const _: [(); 24] = [(); core::mem::offset_of!(file, private_data)];
const _: [(); 64] = [(); core::mem::offset_of!(file, f_path)];

// kernel-abi | clang sizeof=280 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct file_operations {
    pub owner: *mut module, // offset=0
    _pad_0: [u8; 16],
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
const _: [(); 24] = [(); core::mem::offset_of!(file_operations, read)];
const _: [(); 32] = [(); core::mem::offset_of!(file_operations, write)];
const _: [(); 72] = [(); core::mem::offset_of!(file_operations, poll)];
const _: [(); 80] = [(); core::mem::offset_of!(file_operations, unlocked_ioctl)];
const _: [(); 88] = [(); core::mem::offset_of!(file_operations, compat_ioctl)];
const _: [(); 96] = [(); core::mem::offset_of!(file_operations, mmap)];
const _: [(); 104] = [(); core::mem::offset_of!(file_operations, open)];
const _: [(); 120] = [(); core::mem::offset_of!(file_operations, release)];

// kernel-abi | clang sizeof=160 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct freq_constraints {
    _pad_0: [u8; 160],
}
unsafe impl Sync for freq_constraints {}
const _: [(); 160] = [(); core::mem::size_of::<freq_constraints>()];
const _: [(); 8] = [(); core::mem::align_of::<freq_constraints>()];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct freq_qos_request {
    _pad_0: [u8; 56],
}
unsafe impl Sync for freq_qos_request {}
const _: [(); 56] = [(); core::mem::size_of::<freq_qos_request>()];
const _: [(); 8] = [(); core::mem::align_of::<freq_qos_request>()];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gamespace_touch_filter_state {
    pub edge_filter: u8, // offset=0
    pub grip_suppression: u8, // offset=1
    pub orientation: u8, // offset=2
    _pad_0: [u8; 5],
    pub reported_slots: u64, // offset=8
    pub suppressed_slots: u64, // offset=16
    pub edge_rejected: u64, // offset=24
    pub grip_rejected: u64, // offset=32
}
unsafe impl Sync for gamespace_touch_filter_state {}
const _: [(); 40] = [(); core::mem::size_of::<gamespace_touch_filter_state>()];
const _: [(); 8] = [(); core::mem::align_of::<gamespace_touch_filter_state>()];
const _: [(); 0] = [(); core::mem::offset_of!(gamespace_touch_filter_state, edge_filter)];
const _: [(); 1] = [(); core::mem::offset_of!(gamespace_touch_filter_state, grip_suppression)];
const _: [(); 2] = [(); core::mem::offset_of!(gamespace_touch_filter_state, orientation)];
const _: [(); 8] = [(); core::mem::offset_of!(gamespace_touch_filter_state, reported_slots)];
const _: [(); 16] = [(); core::mem::offset_of!(gamespace_touch_filter_state, suppressed_slots)];
const _: [(); 24] = [(); core::mem::offset_of!(gamespace_touch_filter_state, edge_rejected)];
const _: [(); 32] = [(); core::mem::offset_of!(gamespace_touch_filter_state, grip_rejected)];

// module-local | clang sizeof=56 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hal_report_piont {
    pub input_style: u32, // offset=0
    pub finger: __anon_rec_daee7bb0289b, // offset=4
}
unsafe impl Sync for hal_report_piont {}
impl hal_report_piont {
    #[inline(always)]
    pub const unsafe fn __fld_ptr_stylus(this: *mut Self) -> *mut __anon_rec_0065574a4db3 {
        (this as *mut u8).add(4) as *mut __anon_rec_0065574a4db3
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_stylus(this: *const Self) -> __anon_rec_0065574a4db3 {
        core::ptr::read_unaligned((this as *const u8).add(4) as *const __anon_rec_0065574a4db3)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_stylus(this: *mut Self, __val: __anon_rec_0065574a4db3) {
        core::ptr::write_unaligned((this as *mut u8).add(4) as *mut __anon_rec_0065574a4db3, __val);
    }
}
const _: [(); 56] = [(); core::mem::size_of::<hal_report_piont>()];
const _: [(); 4] = [(); core::mem::align_of::<hal_report_piont>()];
const _: [(); 0] = [(); core::mem::offset_of!(hal_report_piont, input_style)];
const _: [(); 4] = [(); core::mem::offset_of!(hal_report_piont, finger)];

// module-local | clang sizeof=264 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hardware_operation {
    pub ic_self_test: Option<unsafe extern "C" fn(*mut u8, *mut i32) -> i32>, // offset=0
    pub ic_data_collect: Option<unsafe extern "C" fn(*mut u8, *mut i32) -> i32>, // offset=8
    pub ic_get_lockdown_info: Option<unsafe extern "C" fn(*mut u8) -> i32>, // offset=16
    pub ic_get_fw_version: Option<unsafe extern "C" fn(*mut u8) -> i32>, // offset=24
    pub set_mode_value: Option<unsafe extern "C" fn(i32, *mut i32)>, // offset=32
    pub get_mode_value: Option<unsafe extern "C" fn(*mut common_data)>, // offset=40
    pub get_mode_all: Option<unsafe extern "C" fn(*mut common_data)>, // offset=48
    pub reset_mode: Option<unsafe extern "C" fn(*mut common_data)>, // offset=56
    pub ic_switch_mode: Option<unsafe extern "C" fn(u8)>, // offset=64
    pub ic_enable_irq: Option<unsafe extern "C" fn(bool)>, // offset=72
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
    pub touch_log_level_control: Option<unsafe extern "C" fn(bool) -> i32>, // offset=160
    pub touch_log_level_control_v2: Option<unsafe extern "C" fn(i32) -> i32>, // offset=168
    pub set_nfc_to_touch_event: Option<unsafe extern "C" fn(u8)>, // offset=176
    pub display_suspend_ready: Option<unsafe extern "C" fn()>, // offset=184
    pub htc_ic_setModeValue: Option<unsafe extern "C" fn(*mut common_data) -> i32>, // offset=192
    pub htc_ic_getModeValue: Option<unsafe extern "C" fn(*mut common_data) -> i32>, // offset=200
    pub ic_resume_suspend: Option<unsafe extern "C" fn(bool, u8) -> i32>, // offset=208
    pub ic_gesture_rearm: Option<unsafe extern "C" fn() -> i32>, // offset=216
    pub ic_set_charge_state: Option<unsafe extern "C" fn(i32)>, // offset=224
    pub ic_set_fod_value: Option<unsafe extern "C" fn(*mut i32, i32)>, // offset=232
    pub xiaomi_touch_fod_test: Option<unsafe extern "C" fn(i32)>, // offset=240
    pub set_thermal_temp: Option<unsafe extern "C" fn(i32, bool) -> i32>, // offset=248
    pub touch_dfs_test: Option<unsafe extern "C" fn(i32)>, // offset=256
}
unsafe impl Sync for hardware_operation {}
const _: [(); 264] = [(); core::mem::size_of::<hardware_operation>()];
const _: [(); 8] = [(); core::mem::align_of::<hardware_operation>()];
const _: [(); 0] = [(); core::mem::offset_of!(hardware_operation, ic_self_test)];
const _: [(); 8] = [(); core::mem::offset_of!(hardware_operation, ic_data_collect)];
const _: [(); 16] = [(); core::mem::offset_of!(hardware_operation, ic_get_lockdown_info)];
const _: [(); 24] = [(); core::mem::offset_of!(hardware_operation, ic_get_fw_version)];
const _: [(); 32] = [(); core::mem::offset_of!(hardware_operation, set_mode_value)];
const _: [(); 40] = [(); core::mem::offset_of!(hardware_operation, get_mode_value)];
const _: [(); 48] = [(); core::mem::offset_of!(hardware_operation, get_mode_all)];
const _: [(); 56] = [(); core::mem::offset_of!(hardware_operation, reset_mode)];
const _: [(); 64] = [(); core::mem::offset_of!(hardware_operation, ic_switch_mode)];
const _: [(); 72] = [(); core::mem::offset_of!(hardware_operation, ic_enable_irq)];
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
const _: [(); 160] = [(); core::mem::offset_of!(hardware_operation, touch_log_level_control)];
const _: [(); 168] = [(); core::mem::offset_of!(hardware_operation, touch_log_level_control_v2)];
const _: [(); 176] = [(); core::mem::offset_of!(hardware_operation, set_nfc_to_touch_event)];
const _: [(); 184] = [(); core::mem::offset_of!(hardware_operation, display_suspend_ready)];
const _: [(); 192] = [(); core::mem::offset_of!(hardware_operation, htc_ic_setModeValue)];
const _: [(); 200] = [(); core::mem::offset_of!(hardware_operation, htc_ic_getModeValue)];
const _: [(); 208] = [(); core::mem::offset_of!(hardware_operation, ic_resume_suspend)];
const _: [(); 216] = [(); core::mem::offset_of!(hardware_operation, ic_gesture_rearm)];
const _: [(); 224] = [(); core::mem::offset_of!(hardware_operation, ic_set_charge_state)];
const _: [(); 232] = [(); core::mem::offset_of!(hardware_operation, ic_set_fod_value)];
const _: [(); 240] = [(); core::mem::offset_of!(hardware_operation, xiaomi_touch_fod_test)];
const _: [(); 248] = [(); core::mem::offset_of!(hardware_operation, set_thermal_temp)];
const _: [(); 256] = [(); core::mem::offset_of!(hardware_operation, touch_dfs_test)];

// module-local | clang sizeof=214 align=2 packed=false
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
    pub fw_version: [u8; 64], // offset=149
    pub temp_change_value: u8, // offset=213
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
const _: [(); 149] = [(); core::mem::offset_of!(hardware_param, fw_version)];
const _: [(); 213] = [(); core::mem::offset_of!(hardware_param, temp_change_value)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hlist_node {
    pub next: *mut hlist_node, // offset=0
    _pad_0: [u8; 8],
}
unsafe impl Sync for hlist_node {}
const _: [(); 16] = [(); core::mem::size_of::<hlist_node>()];
const _: [(); 8] = [(); core::mem::align_of::<hlist_node>()];
const _: [(); 0] = [(); core::mem::offset_of!(hlist_node, next)];

// module-local | clang sizeof=39 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct htc_ic_polldata {
    _pad_0: [u8; 12],
    pub pitch_size_y: u8, // offset=12
    pub pitch_size_x: u8, // offset=13
    pub numCol: u8, // offset=14
    pub numRow: u8, // offset=15
    _pad_1: [u8; 16],
    pub frame_data_type: u8, // offset=32
    _pad_2: [u8; 6],
}
unsafe impl Sync for htc_ic_polldata {}
impl htc_ic_polldata {
    #[inline(always)]
    pub const unsafe fn __fld_ptr_frame_len(this: *mut Self) -> *mut u16 {
        (this as *mut u8).add(2) as *mut u16
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_frame_len(this: *const Self) -> u16 {
        core::ptr::read_unaligned((this as *const u8).add(2) as *const u16)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_frame_len(this: *mut Self, __val: u16) {
        core::ptr::write_unaligned((this as *mut u8).add(2) as *mut u16, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_ic_fw_v(this: *mut Self) -> *mut u16 {
        (this as *mut u8).add(4) as *mut u16
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_ic_fw_v(this: *const Self) -> u16 {
        core::ptr::read_unaligned((this as *const u8).add(4) as *const u16)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_ic_fw_v(this: *mut Self, __val: u16) {
        core::ptr::write_unaligned((this as *mut u8).add(4) as *mut u16, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_ic_name(this: *mut Self) -> *mut u16 {
        (this as *mut u8).add(6) as *mut u16
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_ic_name(this: *const Self) -> u16 {
        core::ptr::read_unaligned((this as *const u8).add(6) as *const u16)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_ic_name(this: *mut Self, __val: u16) {
        core::ptr::write_unaligned((this as *mut u8).add(6) as *mut u16, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_ic_project_name(this: *mut Self) -> *mut u16 {
        (this as *mut u8).add(8) as *mut u16
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_ic_project_name(this: *const Self) -> u16 {
        core::ptr::read_unaligned((this as *const u8).add(8) as *const u16)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_ic_project_name(this: *mut Self, __val: u16) {
        core::ptr::write_unaligned((this as *mut u8).add(8) as *mut u16, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_ic_supplier_name(this: *mut Self) -> *mut u16 {
        (this as *mut u8).add(10) as *mut u16
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_ic_supplier_name(this: *const Self) -> u16 {
        core::ptr::read_unaligned((this as *const u8).add(10) as *const u16)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_ic_supplier_name(this: *mut Self, __val: u16) {
        core::ptr::write_unaligned((this as *mut u8).add(10) as *mut u16, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_lockdown_info(this: *mut Self) -> *mut u64 {
        (this as *mut u8).add(24) as *mut u64
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_lockdown_info(this: *const Self) -> u64 {
        core::ptr::read_unaligned((this as *const u8).add(24) as *const u64)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_lockdown_info(this: *mut Self, __val: u64) {
        core::ptr::write_unaligned((this as *mut u8).add(24) as *mut u64, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_mutual_len(this: *mut Self) -> *mut u16 {
        (this as *mut u8).add(33) as *mut u16
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_mutual_len(this: *const Self) -> u16 {
        core::ptr::read_unaligned((this as *const u8).add(33) as *const u16)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_mutual_len(this: *mut Self, __val: u16) {
        core::ptr::write_unaligned((this as *mut u8).add(33) as *mut u16, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_packaging_factory(this: *mut Self) -> *mut u16 {
        (this as *mut u8).add(16) as *mut u16
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_packaging_factory(this: *const Self) -> u16 {
        core::ptr::read_unaligned((this as *const u8).add(16) as *const u16)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_packaging_factory(this: *mut Self, __val: u16) {
        core::ptr::write_unaligned((this as *mut u8).add(16) as *mut u16, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_protocol_version(this: *mut Self) -> *mut u16 {
        (this as *mut u8).add(0) as *mut u16
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_protocol_version(this: *const Self) -> u16 {
        core::ptr::read_unaligned((this as *const u8).add(0) as *const u16)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_protocol_version(this: *mut Self, __val: u16) {
        core::ptr::write_unaligned((this as *mut u8).add(0) as *mut u16, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_slef1_len(this: *mut Self) -> *mut u16 {
        (this as *mut u8).add(35) as *mut u16
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_slef1_len(this: *const Self) -> u16 {
        core::ptr::read_unaligned((this as *const u8).add(35) as *const u16)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_slef1_len(this: *mut Self, __val: u16) {
        core::ptr::write_unaligned((this as *mut u8).add(35) as *mut u16, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_slef2_len(this: *mut Self) -> *mut u16 {
        (this as *mut u8).add(37) as *mut u16
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_slef2_len(this: *const Self) -> u16 {
        core::ptr::read_unaligned((this as *const u8).add(37) as *const u16)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_slef2_len(this: *mut Self, __val: u16) {
        core::ptr::write_unaligned((this as *mut u8).add(37) as *mut u16, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_wafe_factory(this: *mut Self) -> *mut u16 {
        (this as *mut u8).add(18) as *mut u16
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_wafe_factory(this: *const Self) -> u16 {
        core::ptr::read_unaligned((this as *const u8).add(18) as *const u16)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_wafe_factory(this: *mut Self, __val: u16) {
        core::ptr::write_unaligned((this as *mut u8).add(18) as *mut u16, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_x_resolution(this: *mut Self) -> *mut u16 {
        (this as *mut u8).add(20) as *mut u16
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_x_resolution(this: *const Self) -> u16 {
        core::ptr::read_unaligned((this as *const u8).add(20) as *const u16)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_x_resolution(this: *mut Self, __val: u16) {
        core::ptr::write_unaligned((this as *mut u8).add(20) as *mut u16, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_y_resolution(this: *mut Self) -> *mut u16 {
        (this as *mut u8).add(22) as *mut u16
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_y_resolution(this: *const Self) -> u16 {
        core::ptr::read_unaligned((this as *const u8).add(22) as *const u16)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_y_resolution(this: *mut Self, __val: u16) {
        core::ptr::write_unaligned((this as *mut u8).add(22) as *mut u16, __val);
    }
}
const _: [(); 39] = [(); core::mem::size_of::<htc_ic_polldata>()];
const _: [(); 1] = [(); core::mem::align_of::<htc_ic_polldata>()];
const _: [(); 12] = [(); core::mem::offset_of!(htc_ic_polldata, pitch_size_y)];
const _: [(); 13] = [(); core::mem::offset_of!(htc_ic_polldata, pitch_size_x)];
const _: [(); 14] = [(); core::mem::offset_of!(htc_ic_polldata, numCol)];
const _: [(); 15] = [(); core::mem::offset_of!(htc_ic_polldata, numRow)];
const _: [(); 32] = [(); core::mem::offset_of!(htc_ic_polldata, frame_data_type)];

// kernel-abi | clang sizeof=560 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct inode {
    _pad_0: [u8; 560],
}
unsafe impl Sync for inode {}
const _: [(); 560] = [(); core::mem::size_of::<inode>()];
const _: [(); 8] = [(); core::mem::align_of::<inode>()];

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
    _pad_1: [u8; 1272],
    pub timestamp: [i64; 3], // offset=1416
    _pad_2: [u8; 8],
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
const _: [(); 1416] = [(); core::mem::offset_of!(input_dev, timestamp)];

// kernel-abi | clang sizeof=200 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct input_device_id {
    pub flags: u64, // offset=0
    _pad_0: [u8; 8],
    pub evbit: [u64; 1], // offset=16
    pub keybit: [u64; 12], // offset=24
    _pad_1: [u8; 8],
    pub absbit: [u64; 1], // offset=128
    _pad_2: [u8; 64],
}
unsafe impl Sync for input_device_id {}
const _: [(); 200] = [(); core::mem::size_of::<input_device_id>()];
const _: [(); 8] = [(); core::mem::align_of::<input_device_id>()];
const _: [(); 0] = [(); core::mem::offset_of!(input_device_id, flags)];
const _: [(); 16] = [(); core::mem::offset_of!(input_device_id, evbit)];
const _: [(); 24] = [(); core::mem::offset_of!(input_device_id, keybit)];
const _: [(); 128] = [(); core::mem::offset_of!(input_device_id, absbit)];

// module-local | clang sizeof=1495 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct input_event_time_line {
    pub noEventTimeCount: i8, // offset=0
    _pad_0: [u8; 676],
    pub appCount: i8, // offset=677
    pub appNeedCount: i8, // offset=678
    pub appPackageName: [[u8; 64]; 10], // offset=679
    _pad_1: [u8; 176],
}
unsafe impl Sync for input_event_time_line {}
impl input_event_time_line {
    #[inline(always)]
    pub const unsafe fn __fld_ptr_deliveryTime(this: *mut Self) -> *mut i64 {
        (this as *mut u8).add(669) as *mut i64
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_deliveryTime(this: *const Self) -> i64 {
        core::ptr::read_unaligned((this as *const u8).add(669) as *const i64)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_deliveryTime(this: *mut Self, __val: i64) {
        core::ptr::write_unaligned((this as *mut u8).add(669) as *mut i64, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_endAppTime(this: *mut Self) -> *mut [i64; 10] {
        (this as *mut u8).add(1399) as *mut [i64; 10]
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_endAppTime(this: *const Self) -> [i64; 10] {
        core::ptr::read_unaligned((this as *const u8).add(1399) as *const [i64; 10])
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_endAppTime(this: *mut Self, __val: [i64; 10]) {
        core::ptr::write_unaligned((this as *mut u8).add(1399) as *mut [i64; 10], __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_endInterruptTime(this: *mut Self) -> *mut [i64; 20] {
        (this as *mut u8).add(161) as *mut [i64; 20]
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_endInterruptTime(this: *const Self) -> [i64; 20] {
        core::ptr::read_unaligned((this as *const u8).add(161) as *const [i64; 20])
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_endInterruptTime(this: *mut Self, __val: [i64; 20]) {
        core::ptr::write_unaligned((this as *mut u8).add(161) as *mut [i64; 20], __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_endThpTime(this: *mut Self) -> *mut [i64; 20] {
        (this as *mut u8).add(481) as *mut [i64; 20]
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_endThpTime(this: *const Self) -> [i64; 20] {
        core::ptr::read_unaligned((this as *const u8).add(481) as *const [i64; 20])
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_endThpTime(this: *mut Self, __val: [i64; 20]) {
        core::ptr::write_unaligned((this as *mut u8).add(481) as *mut [i64; 20], __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_enterIqTime(this: *mut Self) -> *mut i64 {
        (this as *mut u8).add(661) as *mut i64
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_enterIqTime(this: *const Self) -> i64 {
        core::ptr::read_unaligned((this as *const u8).add(661) as *const i64)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_enterIqTime(this: *mut Self, __val: i64) {
        core::ptr::write_unaligned((this as *mut u8).add(661) as *mut i64, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_eventId(this: *mut Self) -> *mut i32 {
        (this as *mut u8).add(649) as *mut i32
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_eventId(this: *const Self) -> i32 {
        core::ptr::read_unaligned((this as *const u8).add(649) as *const i32)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_eventId(this: *mut Self, __val: i32) {
        core::ptr::write_unaligned((this as *mut u8).add(649) as *mut i32, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_eventTime(this: *mut Self) -> *mut i64 {
        (this as *mut u8).add(641) as *mut i64
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_eventTime(this: *const Self) -> i64 {
        core::ptr::read_unaligned((this as *const u8).add(641) as *const i64)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_eventTime(this: *mut Self, __val: i64) {
        core::ptr::write_unaligned((this as *mut u8).add(641) as *mut i64, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_gpuCompletedTime(this: *mut Self) -> *mut i64 {
        (this as *mut u8).add(1479) as *mut i64
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_gpuCompletedTime(this: *const Self) -> i64 {
        core::ptr::read_unaligned((this as *const u8).add(1479) as *const i64)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_gpuCompletedTime(this: *mut Self, __val: i64) {
        core::ptr::write_unaligned((this as *mut u8).add(1479) as *mut i64, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_presentTime(this: *mut Self) -> *mut i64 {
        (this as *mut u8).add(1487) as *mut i64
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_presentTime(this: *const Self) -> i64 {
        core::ptr::read_unaligned((this as *const u8).add(1487) as *const i64)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_presentTime(this: *mut Self, __val: i64) {
        core::ptr::write_unaligned((this as *mut u8).add(1487) as *mut i64, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_readTime(this: *mut Self) -> *mut i64 {
        (this as *mut u8).add(653) as *mut i64
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_readTime(this: *const Self) -> i64 {
        core::ptr::read_unaligned((this as *const u8).add(653) as *const i64)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_readTime(this: *mut Self, __val: i64) {
        core::ptr::write_unaligned((this as *mut u8).add(653) as *mut i64, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_startAppTime(this: *mut Self) -> *mut [i64; 10] {
        (this as *mut u8).add(1319) as *mut [i64; 10]
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_startAppTime(this: *const Self) -> [i64; 10] {
        core::ptr::read_unaligned((this as *const u8).add(1319) as *const [i64; 10])
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_startAppTime(this: *mut Self, __val: [i64; 10]) {
        core::ptr::write_unaligned((this as *mut u8).add(1319) as *mut [i64; 10], __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_startInterruptTime(this: *mut Self) -> *mut [i64; 20] {
        (this as *mut u8).add(1) as *mut [i64; 20]
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_startInterruptTime(this: *const Self) -> [i64; 20] {
        core::ptr::read_unaligned((this as *const u8).add(1) as *const [i64; 20])
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_startInterruptTime(this: *mut Self, __val: [i64; 20]) {
        core::ptr::write_unaligned((this as *mut u8).add(1) as *mut [i64; 20], __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_startThpTime(this: *mut Self) -> *mut [i64; 20] {
        (this as *mut u8).add(321) as *mut [i64; 20]
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_startThpTime(this: *const Self) -> [i64; 20] {
        core::ptr::read_unaligned((this as *const u8).add(321) as *const [i64; 20])
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_startThpTime(this: *mut Self, __val: [i64; 20]) {
        core::ptr::write_unaligned((this as *mut u8).add(321) as *mut [i64; 20], __val);
    }
}
const _: [(); 1495] = [(); core::mem::size_of::<input_event_time_line>()];
const _: [(); 1] = [(); core::mem::align_of::<input_event_time_line>()];
const _: [(); 0] = [(); core::mem::offset_of!(input_event_time_line, noEventTimeCount)];
const _: [(); 677] = [(); core::mem::offset_of!(input_event_time_line, appCount)];
const _: [(); 678] = [(); core::mem::offset_of!(input_event_time_line, appNeedCount)];
const _: [(); 679] = [(); core::mem::offset_of!(input_event_time_line, appPackageName)];

// kernel-abi | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct input_handle {
    _pad_0: [u8; 16],
    pub name: *const u8, // offset=16
    pub dev: *mut input_dev, // offset=24
    pub handler: *mut input_handler, // offset=32
    _pad_1: [u8; 40],
}
unsafe impl Sync for input_handle {}
const _: [(); 80] = [(); core::mem::size_of::<input_handle>()];
const _: [(); 8] = [(); core::mem::align_of::<input_handle>()];
const _: [(); 16] = [(); core::mem::offset_of!(input_handle, name)];
const _: [(); 24] = [(); core::mem::offset_of!(input_handle, dev)];
const _: [(); 32] = [(); core::mem::offset_of!(input_handle, handler)];

// kernel-abi | clang sizeof=120 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct input_handler {
    _pad_0: [u8; 8],
    pub event: Option<unsafe extern "C" fn(*mut input_handle, u32, u32, i32)>, // offset=8
    _pad_1: [u8; 24],
    pub connect: Option<unsafe extern "C" fn(*mut input_handler, *mut input_dev, *const input_device_id) -> i32>, // offset=40
    pub disconnect: Option<unsafe extern "C" fn(*mut input_handle)>, // offset=48
    _pad_2: [u8; 16],
    pub name: *const u8, // offset=72
    pub id_table: *const input_device_id, // offset=80
    _pad_3: [u8; 32],
}
unsafe impl Sync for input_handler {}
const _: [(); 120] = [(); core::mem::size_of::<input_handler>()];
const _: [(); 8] = [(); core::mem::align_of::<input_handler>()];
const _: [(); 8] = [(); core::mem::offset_of!(input_handler, event)];
const _: [(); 40] = [(); core::mem::offset_of!(input_handler, connect)];
const _: [(); 48] = [(); core::mem::offset_of!(input_handler, disconnect)];
const _: [(); 72] = [(); core::mem::offset_of!(input_handler, name)];
const _: [(); 80] = [(); core::mem::offset_of!(input_handler, id_table)];

// kernel-abi | clang sizeof=8 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct input_id {
    _pad_0: [u8; 2],
    pub vendor: u16, // offset=2
    pub product: u16, // offset=4
    _pad_1: [u8; 2],
}
unsafe impl Sync for input_id {}
const _: [(); 8] = [(); core::mem::size_of::<input_id>()];
const _: [(); 2] = [(); core::mem::align_of::<input_id>()];
const _: [(); 2] = [(); core::mem::offset_of!(input_id, vendor)];
const _: [(); 4] = [(); core::mem::offset_of!(input_id, product)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgid_t {
    pub val: u32, // offset=0
}
unsafe impl Sync for kgid_t {}
const _: [(); 4] = [(); core::mem::size_of::<kgid_t>()];
const _: [(); 4] = [(); core::mem::align_of::<kgid_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgid_t, val)];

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

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct kobject {
    _pad_0: [u8; 64],
}
unsafe impl Sync for kobject {}
const _: [(); 64] = [(); core::mem::size_of::<kobject>()];
const _: [(); 8] = [(); core::mem::align_of::<kobject>()];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kuid_t {
    pub val: u32, // offset=0
}
unsafe impl Sync for kuid_t {}
const _: [(); 4] = [(); core::mem::size_of::<kuid_t>()];
const _: [(); 4] = [(); core::mem::align_of::<kuid_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(kuid_t, val)];

// module-local | clang sizeof=28680 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct last_touch_event {
    pub head: i32, // offset=0
    _pad_0: [u8; 4],
    pub touch_event_buf: [touch_event; 512], // offset=8
}
unsafe impl Sync for last_touch_event {}
const _: [(); 28680] = [(); core::mem::size_of::<last_touch_event>()];
const _: [(); 8] = [(); core::mem::align_of::<last_touch_event>()];
const _: [(); 0] = [(); core::mem::offset_of!(last_touch_event, head)];
const _: [(); 8] = [(); core::mem::offset_of!(last_touch_event, touch_event_buf)];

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

// kernel-abi | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct lock_class_key {
    _empty: [u8; 0],
}
unsafe impl Sync for lock_class_key {}
const _: [(); 0] = [(); core::mem::size_of::<lock_class_key>()];
const _: [(); 1] = [(); core::mem::align_of::<lock_class_key>()];

// kernel-abi | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct miscdevice {
    pub minor: i32, // offset=0
    _pad_0: [u8; 4],
    pub name: *const u8, // offset=8
    pub fops: *const file_operations, // offset=16
    _pad_1: [u8; 16],
    pub parent: *mut device, // offset=40
    _pad_2: [u8; 32],
}
unsafe impl Sync for miscdevice {}
const _: [(); 80] = [(); core::mem::size_of::<miscdevice>()];
const _: [(); 8] = [(); core::mem::align_of::<miscdevice>()];
const _: [(); 0] = [(); core::mem::offset_of!(miscdevice, minor)];
const _: [(); 8] = [(); core::mem::offset_of!(miscdevice, name)];
const _: [(); 16] = [(); core::mem::offset_of!(miscdevice, fops)];
const _: [(); 40] = [(); core::mem::offset_of!(miscdevice, parent)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct misight_mievent {
    _pad_0: [u8; 24],
}
unsafe impl Sync for misight_mievent {}
const _: [(); 24] = [(); core::mem::size_of::<misight_mievent>()];
const _: [(); 8] = [(); core::mem::align_of::<misight_mievent>()];

// kernel-abi | clang sizeof=1216 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct module {
    _pad_0: [u8; 1216],
}
unsafe impl Sync for module {}
const _: [(); 1216] = [(); core::mem::size_of::<module>()];
const _: [(); 64] = [(); core::mem::align_of::<module>()];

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

// kernel-abi | clang sizeof=4544 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct net {
    _pad_0: [u8; 4544],
}
unsafe impl Sync for net {}
const _: [(); 4544] = [(); core::mem::size_of::<net>()];
const _: [(); 64] = [(); core::mem::align_of::<net>()];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct netlink_kernel_cfg {
    pub groups: u32, // offset=0
    pub flags: u32, // offset=4
    pub input: Option<unsafe extern "C" fn(*mut sk_buff)>, // offset=8
    _pad_0: [u8; 24],
}
unsafe impl Sync for netlink_kernel_cfg {}
const _: [(); 40] = [(); core::mem::size_of::<netlink_kernel_cfg>()];
const _: [(); 8] = [(); core::mem::align_of::<netlink_kernel_cfg>()];
const _: [(); 0] = [(); core::mem::offset_of!(netlink_kernel_cfg, groups)];
const _: [(); 4] = [(); core::mem::offset_of!(netlink_kernel_cfg, flags)];
const _: [(); 8] = [(); core::mem::offset_of!(netlink_kernel_cfg, input)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct netlink_skb_parms {
    _pad_0: [u8; 12],
    pub portid: u32, // offset=12
    pub dst_group: u32, // offset=16
    _pad_1: [u8; 20],
}
unsafe impl Sync for netlink_skb_parms {}
const _: [(); 40] = [(); core::mem::size_of::<netlink_skb_parms>()];
const _: [(); 8] = [(); core::mem::align_of::<netlink_skb_parms>()];
const _: [(); 12] = [(); core::mem::offset_of!(netlink_skb_parms, portid)];
const _: [(); 16] = [(); core::mem::offset_of!(netlink_skb_parms, dst_group)];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nlmsghdr {
    _pad_0: [u8; 12],
    pub nlmsg_pid: u32, // offset=12
}
unsafe impl Sync for nlmsghdr {}
const _: [(); 16] = [(); core::mem::size_of::<nlmsghdr>()];
const _: [(); 4] = [(); core::mem::align_of::<nlmsghdr>()];
const _: [(); 12] = [(); core::mem::offset_of!(nlmsghdr, nlmsg_pid)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct notifier_block {
    pub notifier_call: Option<unsafe extern "C" fn(*mut notifier_block, u64, *mut core::ffi::c_void) -> i32>, // offset=0
    _pad_0: [u8; 16],
}
unsafe impl Sync for notifier_block {}
const _: [(); 24] = [(); core::mem::size_of::<notifier_block>()];
const _: [(); 8] = [(); core::mem::align_of::<notifier_block>()];
const _: [(); 0] = [(); core::mem::offset_of!(notifier_block, notifier_call)];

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

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct panel_event_notification {
    pub notif_type: u32, // offset=0
    pub notif_data: panel_event_notification_data, // offset=4
    _pad_0: [u8; 8],
}
unsafe impl Sync for panel_event_notification {}
const _: [(); 24] = [(); core::mem::size_of::<panel_event_notification>()];
const _: [(); 8] = [(); core::mem::align_of::<panel_event_notification>()];
const _: [(); 0] = [(); core::mem::offset_of!(panel_event_notification, notif_type)];
const _: [(); 4] = [(); core::mem::offset_of!(panel_event_notification, notif_data)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct panel_event_notification_data {
    _pad_0: [u8; 8],
    pub early_trigger: bool, // offset=8
    _pad_1: [u8; 3],
}
unsafe impl Sync for panel_event_notification_data {}
const _: [(); 12] = [(); core::mem::size_of::<panel_event_notification_data>()];
const _: [(); 4] = [(); core::mem::align_of::<panel_event_notification_data>()];
const _: [(); 8] = [(); core::mem::offset_of!(panel_event_notification_data, early_trigger)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct path {
    _pad_0: [u8; 8],
    pub dentry: *mut dentry, // offset=8
}
unsafe impl Sync for path {}
const _: [(); 16] = [(); core::mem::size_of::<path>()];
const _: [(); 8] = [(); core::mem::align_of::<path>()];
const _: [(); 8] = [(); core::mem::offset_of!(path, dentry)];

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

// kernel-abi | clang sizeof=896 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct platform_device {
    _pad_0: [u8; 896],
}
unsafe impl Sync for platform_device {}
const _: [(); 896] = [(); core::mem::size_of::<platform_device>()];
const _: [(); 8] = [(); core::mem::align_of::<platform_device>()];

// kernel-abi | clang sizeof=208 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct platform_driver {
    pub probe: Option<unsafe extern "C" fn(*mut platform_device) -> i32>, // offset=0
    pub remove: Option<unsafe extern "C" fn(*mut platform_device)>, // offset=8
    _pad_0: [u8; 24],
    pub driver: device_driver, // offset=40
    _pad_1: [u8; 16],
}
unsafe impl Sync for platform_driver {}
const _: [(); 208] = [(); core::mem::size_of::<platform_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<platform_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(platform_driver, probe)];
const _: [(); 8] = [(); core::mem::offset_of!(platform_driver, remove)];
const _: [(); 40] = [(); core::mem::offset_of!(platform_driver, driver)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct pm_qos_request {
    _pad_0: [u8; 48],
}
unsafe impl Sync for pm_qos_request {}
const _: [(); 48] = [(); core::mem::size_of::<pm_qos_request>()];
const _: [(); 8] = [(); core::mem::align_of::<pm_qos_request>()];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct poll_table_struct {
    _pad_0: [u8; 8],
    pub _key: u32, // offset=8
    _pad_1: [u8; 4],
}
unsafe impl Sync for poll_table_struct {}
const _: [(); 16] = [(); core::mem::size_of::<poll_table_struct>()];
const _: [(); 8] = [(); core::mem::align_of::<poll_table_struct>()];
const _: [(); 8] = [(); core::mem::offset_of!(poll_table_struct, _key)];

// kernel-abi | clang sizeof=1160 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct power_supply {
    _pad_0: [u8; 1160],
}
unsafe impl Sync for power_supply {}
const _: [(); 1160] = [(); core::mem::size_of::<power_supply>()];
const _: [(); 8] = [(); core::mem::align_of::<power_supply>()];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub union power_supply_propval {
    pub intval: i32,
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for power_supply_propval {}
const _: [(); 8] = [(); core::mem::size_of::<power_supply_propval>()];
const _: [(); 8] = [(); core::mem::align_of::<power_supply_propval>()];

// module-local | clang sizeof=136 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct private_data {
    pub node: list_head, // offset=0
    pub mmap_area: u8, // offset=16
    pub touch_id: i8, // offset=17
    _pad_0: [u8; 6],
    pub poll_wait_queue_head: wait_queue_head, // offset=24
    pub poll_wait_queue_head_for_cmd: wait_queue_head, // offset=48
    pub poll_wait_queue_head_for_frame: wait_queue_head, // offset=72
    pub poll_wait_queue_head_for_raw: wait_queue_head, // offset=96
    pub common_data_index: atomic_t, // offset=120
    pub frame_data_index: atomic_t, // offset=124
    pub raw_data_index: atomic_t, // offset=128
    _pad_1: [u8; 4],
}
unsafe impl Sync for private_data {}
const _: [(); 136] = [(); core::mem::size_of::<private_data>()];
const _: [(); 8] = [(); core::mem::align_of::<private_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(private_data, node)];
const _: [(); 16] = [(); core::mem::offset_of!(private_data, mmap_area)];
const _: [(); 17] = [(); core::mem::offset_of!(private_data, touch_id)];
const _: [(); 24] = [(); core::mem::offset_of!(private_data, poll_wait_queue_head)];
const _: [(); 48] = [(); core::mem::offset_of!(private_data, poll_wait_queue_head_for_cmd)];
const _: [(); 72] = [(); core::mem::offset_of!(private_data, poll_wait_queue_head_for_frame)];
const _: [(); 96] = [(); core::mem::offset_of!(private_data, poll_wait_queue_head_for_raw)];
const _: [(); 120] = [(); core::mem::offset_of!(private_data, common_data_index)];
const _: [(); 124] = [(); core::mem::offset_of!(private_data, frame_data_index)];
const _: [(); 128] = [(); core::mem::offset_of!(private_data, raw_data_index)];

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
    _pad_0: [u8; 8],
    pub length: i32, // offset=8
    _pad_1: [u8; 92],
}
unsafe impl Sync for property {}
const _: [(); 104] = [(); core::mem::size_of::<property>()];
const _: [(); 8] = [(); core::mem::align_of::<property>()];
const _: [(); 8] = [(); core::mem::offset_of!(property, length)];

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

// kernel-abi | clang sizeof=36 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rtc_time {
    pub tm_sec: i32, // offset=0
    pub tm_min: i32, // offset=4
    pub tm_hour: i32, // offset=8
    pub tm_mday: i32, // offset=12
    pub tm_mon: i32, // offset=16
    pub tm_year: i32, // offset=20
    _pad_0: [u8; 12],
}
unsafe impl Sync for rtc_time {}
const _: [(); 36] = [(); core::mem::size_of::<rtc_time>()];
const _: [(); 4] = [(); core::mem::align_of::<rtc_time>()];
const _: [(); 0] = [(); core::mem::offset_of!(rtc_time, tm_sec)];
const _: [(); 4] = [(); core::mem::offset_of!(rtc_time, tm_min)];
const _: [(); 8] = [(); core::mem::offset_of!(rtc_time, tm_hour)];
const _: [(); 12] = [(); core::mem::offset_of!(rtc_time, tm_mday)];
const _: [(); 16] = [(); core::mem::offset_of!(rtc_time, tm_mon)];
const _: [(); 20] = [(); core::mem::offset_of!(rtc_time, tm_year)];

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

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub union shortname_store {
    pub string: [u8; 40],
    pub _kforge_size_pad: [u8; 40],
}
unsafe impl Sync for shortname_store {}
const _: [(); 40] = [(); core::mem::size_of::<shortname_store>()];
const _: [(); 8] = [(); core::mem::align_of::<shortname_store>()];

// kernel-abi | clang sizeof=232 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct sk_buff {
    _pad_0: [u8; 40],
    pub cb: [u8; 48], // offset=40
    _pad_1: [u8; 24],
    pub len: u32, // offset=112
    _pad_2: [u8; 116],
}
unsafe impl Sync for sk_buff {}
const _: [(); 232] = [(); core::mem::size_of::<sk_buff>()];
const _: [(); 8] = [(); core::mem::align_of::<sk_buff>()];
const _: [(); 40] = [(); core::mem::offset_of!(sk_buff, cb)];
const _: [(); 112] = [(); core::mem::offset_of!(sk_buff, len)];

// kernel-abi | clang sizeof=800 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct sock {
    _pad_0: [u8; 800],
}
unsafe impl Sync for sock {}
const _: [(); 800] = [(); core::mem::size_of::<sock>()];
const _: [(); 8] = [(); core::mem::align_of::<sock>()];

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
#[repr(C)]
#[derive(Copy, Clone)]
pub struct timer_list {
    pub entry: hlist_node, // offset=0
    _pad_0: [u8; 8],
    pub function: Option<unsafe extern "C" fn(*mut timer_list)>, // offset=24
    pub flags: u32, // offset=32
    _pad_1: [u8; 4],
}
unsafe impl Sync for timer_list {}
const _: [(); 40] = [(); core::mem::size_of::<timer_list>()];
const _: [(); 8] = [(); core::mem::align_of::<timer_list>()];
const _: [(); 0] = [(); core::mem::offset_of!(timer_list, entry)];
const _: [(); 24] = [(); core::mem::offset_of!(timer_list, function)];
const _: [(); 32] = [(); core::mem::offset_of!(timer_list, flags)];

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

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct tm {
    pub tm_sec: i32, // offset=0
    pub tm_min: i32, // offset=4
    pub tm_hour: i32, // offset=8
    pub tm_mday: i32, // offset=12
    pub tm_mon: i32, // offset=16
    _pad_0: [u8; 4],
    pub tm_year: i64, // offset=24
    _pad_1: [u8; 8],
}
unsafe impl Sync for tm {}
const _: [(); 40] = [(); core::mem::size_of::<tm>()];
const _: [(); 8] = [(); core::mem::align_of::<tm>()];
const _: [(); 0] = [(); core::mem::offset_of!(tm, tm_sec)];
const _: [(); 4] = [(); core::mem::offset_of!(tm, tm_min)];
const _: [(); 8] = [(); core::mem::offset_of!(tm, tm_hour)];
const _: [(); 12] = [(); core::mem::offset_of!(tm, tm_mday)];
const _: [(); 16] = [(); core::mem::offset_of!(tm, tm_mon)];
const _: [(); 24] = [(); core::mem::offset_of!(tm, tm_year)];

// module-local | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct touch_event {
    pub slot: u32, // offset=0
    pub name: [u8; 32], // offset=4
    pub state: u32, // offset=36
    pub touch_time: timespec64, // offset=40
}
unsafe impl Sync for touch_event {}
const _: [(); 56] = [(); core::mem::size_of::<touch_event>()];
const _: [(); 8] = [(); core::mem::align_of::<touch_event>()];
const _: [(); 0] = [(); core::mem::offset_of!(touch_event, slot)];
const _: [(); 4] = [(); core::mem::offset_of!(touch_event, name)];
const _: [(); 36] = [(); core::mem::offset_of!(touch_event, state)];
const _: [(); 40] = [(); core::mem::offset_of!(touch_event, touch_time)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct user_namespace { _opaque: [u8; 0] }
unsafe impl Sync for user_namespace {}

// kernel-abi | clang sizeof=192 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct vm_area_struct {
    pub vm_start: u64, // offset=0
    pub vm_end: u64, // offset=8
    _pad_0: [u8; 64],
    pub vm_pgoff: u64, // offset=80
    _pad_1: [u8; 104],
}
unsafe impl Sync for vm_area_struct {}
const _: [(); 192] = [(); core::mem::size_of::<vm_area_struct>()];
const _: [(); 64] = [(); core::mem::align_of::<vm_area_struct>()];
const _: [(); 0] = [(); core::mem::offset_of!(vm_area_struct, vm_start)];
const _: [(); 8] = [(); core::mem::offset_of!(vm_area_struct, vm_end)];
const _: [(); 80] = [(); core::mem::offset_of!(vm_area_struct, vm_pgoff)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct wait_queue_entry {
    _pad_0: [u8; 40],
}
unsafe impl Sync for wait_queue_entry {}
const _: [(); 40] = [(); core::mem::size_of::<wait_queue_entry>()];
const _: [(); 8] = [(); core::mem::align_of::<wait_queue_entry>()];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct wait_queue_head {
    _pad_0: [u8; 24],
}
unsafe impl Sync for wait_queue_head {}
const _: [(); 24] = [(); core::mem::size_of::<wait_queue_head>()];
const _: [(); 8] = [(); core::mem::align_of::<wait_queue_head>()];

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

// module-local | clang sizeof=1112 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct xiaomi_game_mode_board_data_t {
    pub game_mode: [u32; 5], // offset=0
    pub active_mode: [u32; 5], // offset=20
    pub up_threshold: [u32; 5], // offset=40
    pub tolerance: [u32; 5], // offset=60
    pub aim_sensitivity: [u32; 5], // offset=80
    pub tap_stability: [u32; 5], // offset=100
    pub edge_filter: [u32; 5], // offset=120
    pub panel_orien: [u32; 5], // offset=140
    pub report_rate: [u32; 5], // offset=160
    pub expert_mode: [u32; 5], // offset=180
    pub cornerfilter_area_step: [u32; 4], // offset=200
    pub cornerzone_filter_hor1: [u32; 32], // offset=216
    pub cornerzone_filter_hor2: [u32; 32], // offset=344
    pub cornerzone_filter_ver: [u32; 32], // offset=472
    pub deadzone_filter_hor: [u32; 32], // offset=600
    pub deadzone_filter_ver: [u32; 32], // offset=728
    pub edgezone_filter_hor: [u32; 32], // offset=856
    pub edgezone_filter_ver: [u32; 32], // offset=984
}
unsafe impl Sync for xiaomi_game_mode_board_data_t {}
const _: [(); 1112] = [(); core::mem::size_of::<xiaomi_game_mode_board_data_t>()];
const _: [(); 4] = [(); core::mem::align_of::<xiaomi_game_mode_board_data_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(xiaomi_game_mode_board_data_t, game_mode)];
const _: [(); 20] = [(); core::mem::offset_of!(xiaomi_game_mode_board_data_t, active_mode)];
const _: [(); 40] = [(); core::mem::offset_of!(xiaomi_game_mode_board_data_t, up_threshold)];
const _: [(); 60] = [(); core::mem::offset_of!(xiaomi_game_mode_board_data_t, tolerance)];
const _: [(); 80] = [(); core::mem::offset_of!(xiaomi_game_mode_board_data_t, aim_sensitivity)];
const _: [(); 100] = [(); core::mem::offset_of!(xiaomi_game_mode_board_data_t, tap_stability)];
const _: [(); 120] = [(); core::mem::offset_of!(xiaomi_game_mode_board_data_t, edge_filter)];
const _: [(); 140] = [(); core::mem::offset_of!(xiaomi_game_mode_board_data_t, panel_orien)];
const _: [(); 160] = [(); core::mem::offset_of!(xiaomi_game_mode_board_data_t, report_rate)];
const _: [(); 180] = [(); core::mem::offset_of!(xiaomi_game_mode_board_data_t, expert_mode)];
const _: [(); 200] = [(); core::mem::offset_of!(xiaomi_game_mode_board_data_t, cornerfilter_area_step)];
const _: [(); 216] = [(); core::mem::offset_of!(xiaomi_game_mode_board_data_t, cornerzone_filter_hor1)];
const _: [(); 344] = [(); core::mem::offset_of!(xiaomi_game_mode_board_data_t, cornerzone_filter_hor2)];
const _: [(); 472] = [(); core::mem::offset_of!(xiaomi_game_mode_board_data_t, cornerzone_filter_ver)];
const _: [(); 600] = [(); core::mem::offset_of!(xiaomi_game_mode_board_data_t, deadzone_filter_hor)];
const _: [(); 728] = [(); core::mem::offset_of!(xiaomi_game_mode_board_data_t, deadzone_filter_ver)];
const _: [(); 856] = [(); core::mem::offset_of!(xiaomi_game_mode_board_data_t, edgezone_filter_hor)];
const _: [(); 984] = [(); core::mem::offset_of!(xiaomi_game_mode_board_data_t, edgezone_filter_ver)];

// module-local | clang sizeof=22632 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct xiaomi_touch {
    pub use_count: u16, // offset=0
    pub panel_register_mask: u8, // offset=2
    _pad_0: [u8; 5],
    pub xiaomi_touch_data: [xiaomi_touch_data; 2], // offset=8
    pub xiaomi_touch_driver_param: [xiaomi_touch_driver_param; 2], // offset=21336
    pub charging_status: i32, // offset=22552
    _pad_1: [u8; 4],
    pub power_supply_notifier: notifier_block, // offset=22560
    pub power_supply_work: work_struct, // offset=22584
    pub input_event_time_line_mmap_base: *mut core::ffi::c_void, // offset=22616
    pub input_event_time_line_phy_base: u64, // offset=22624
}
unsafe impl Sync for xiaomi_touch {}
const _: [(); 22632] = [(); core::mem::size_of::<xiaomi_touch>()];
const _: [(); 8] = [(); core::mem::align_of::<xiaomi_touch>()];
const _: [(); 0] = [(); core::mem::offset_of!(xiaomi_touch, use_count)];
const _: [(); 2] = [(); core::mem::offset_of!(xiaomi_touch, panel_register_mask)];
const _: [(); 8] = [(); core::mem::offset_of!(xiaomi_touch, xiaomi_touch_data)];
const _: [(); 21336] = [(); core::mem::offset_of!(xiaomi_touch, xiaomi_touch_driver_param)];
const _: [(); 22552] = [(); core::mem::offset_of!(xiaomi_touch, charging_status)];
const _: [(); 22560] = [(); core::mem::offset_of!(xiaomi_touch, power_supply_notifier)];
const _: [(); 22584] = [(); core::mem::offset_of!(xiaomi_touch, power_supply_work)];
const _: [(); 22616] = [(); core::mem::offset_of!(xiaomi_touch, input_event_time_line_mmap_base)];
const _: [(); 22624] = [(); core::mem::offset_of!(xiaomi_touch, input_event_time_line_phy_base)];

// module-local | clang sizeof=10664 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct xiaomi_touch_data {
    pub touch_id: i8, // offset=0
    _pad_0: [u8; 3],
    pub frame_data_buf_index: atomic_t, // offset=4
    pub frame_data_size: u32, // offset=8
    pub frame_data_buf_size: u8, // offset=12
    _pad_1: [u8; 3],
    pub frame_data_mmap_base: *mut core::ffi::c_void, // offset=16
    pub frame_data_mmap_phy_base: u64, // offset=24
    pub raw_data_buf_index: atomic_t, // offset=32
    pub raw_data_size: u32, // offset=36
    pub raw_data_buf_size: u8, // offset=40
    _pad_2: [u8; 7],
    pub raw_data_mmap_base: *mut core::ffi::c_void, // offset=48
    pub raw_data_mmap_phy_base: u64, // offset=56
    pub private_data_list: list_head, // offset=64
    pub private_data_lock: spinlock, // offset=80
    pub common_data_buf_index: atomic_t, // offset=84
    pub common_data_buf: [common_data; 10], // offset=88
    pub common_data_buf_lock: mutex, // offset=10408
    pub poll_data: *mut htc_ic_polldata, // offset=10432
    pub event_wq: *mut workqueue_struct, // offset=10440
    pub is_suspend: bool, // offset=10448
    _pad_3: [u8; 7],
    pub suspend_work: work_struct, // offset=10456
    pub resume_work: work_struct, // offset=10488
    pub panel_notifier_register_work: delayed_work, // offset=10520
    pub dev: *mut device, // offset=10608
    pub notifier_cookie: *mut core::ffi::c_void, // offset=10616
    pub panel_event_notifier_tag: i32, // offset=10624
    pub panel_event_notifier_client: i32, // offset=10628
    pub temp_detect_wait_queue: wait_queue_head, // offset=10632
    pub temp_detect_ready: atomic_t, // offset=10656
    _pad_4: [u8; 4],
}
unsafe impl Sync for xiaomi_touch_data {}
const _: [(); 10664] = [(); core::mem::size_of::<xiaomi_touch_data>()];
const _: [(); 8] = [(); core::mem::align_of::<xiaomi_touch_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(xiaomi_touch_data, touch_id)];
const _: [(); 4] = [(); core::mem::offset_of!(xiaomi_touch_data, frame_data_buf_index)];
const _: [(); 8] = [(); core::mem::offset_of!(xiaomi_touch_data, frame_data_size)];
const _: [(); 12] = [(); core::mem::offset_of!(xiaomi_touch_data, frame_data_buf_size)];
const _: [(); 16] = [(); core::mem::offset_of!(xiaomi_touch_data, frame_data_mmap_base)];
const _: [(); 24] = [(); core::mem::offset_of!(xiaomi_touch_data, frame_data_mmap_phy_base)];
const _: [(); 32] = [(); core::mem::offset_of!(xiaomi_touch_data, raw_data_buf_index)];
const _: [(); 36] = [(); core::mem::offset_of!(xiaomi_touch_data, raw_data_size)];
const _: [(); 40] = [(); core::mem::offset_of!(xiaomi_touch_data, raw_data_buf_size)];
const _: [(); 48] = [(); core::mem::offset_of!(xiaomi_touch_data, raw_data_mmap_base)];
const _: [(); 56] = [(); core::mem::offset_of!(xiaomi_touch_data, raw_data_mmap_phy_base)];
const _: [(); 64] = [(); core::mem::offset_of!(xiaomi_touch_data, private_data_list)];
const _: [(); 80] = [(); core::mem::offset_of!(xiaomi_touch_data, private_data_lock)];
const _: [(); 84] = [(); core::mem::offset_of!(xiaomi_touch_data, common_data_buf_index)];
const _: [(); 88] = [(); core::mem::offset_of!(xiaomi_touch_data, common_data_buf)];
const _: [(); 10408] = [(); core::mem::offset_of!(xiaomi_touch_data, common_data_buf_lock)];
const _: [(); 10432] = [(); core::mem::offset_of!(xiaomi_touch_data, poll_data)];
const _: [(); 10440] = [(); core::mem::offset_of!(xiaomi_touch_data, event_wq)];
const _: [(); 10448] = [(); core::mem::offset_of!(xiaomi_touch_data, is_suspend)];
const _: [(); 10456] = [(); core::mem::offset_of!(xiaomi_touch_data, suspend_work)];
const _: [(); 10488] = [(); core::mem::offset_of!(xiaomi_touch_data, resume_work)];
const _: [(); 10520] = [(); core::mem::offset_of!(xiaomi_touch_data, panel_notifier_register_work)];
const _: [(); 10608] = [(); core::mem::offset_of!(xiaomi_touch_data, dev)];
const _: [(); 10616] = [(); core::mem::offset_of!(xiaomi_touch_data, notifier_cookie)];
const _: [(); 10624] = [(); core::mem::offset_of!(xiaomi_touch_data, panel_event_notifier_tag)];
const _: [(); 10628] = [(); core::mem::offset_of!(xiaomi_touch_data, panel_event_notifier_client)];
const _: [(); 10632] = [(); core::mem::offset_of!(xiaomi_touch_data, temp_detect_wait_queue)];
const _: [(); 10656] = [(); core::mem::offset_of!(xiaomi_touch_data, temp_detect_ready)];

// module-local | clang sizeof=608 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct xiaomi_touch_driver_param {
    pub touch_id: i8, // offset=0
    pub hal_version: [u8; 128], // offset=1
    _pad_0: [u8; 1],
    pub hardware_param: hardware_param, // offset=130
    pub hardware_operation: hardware_operation, // offset=344
}
unsafe impl Sync for xiaomi_touch_driver_param {}
const _: [(); 608] = [(); core::mem::size_of::<xiaomi_touch_driver_param>()];
const _: [(); 8] = [(); core::mem::align_of::<xiaomi_touch_driver_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(xiaomi_touch_driver_param, touch_id)];
const _: [(); 1] = [(); core::mem::offset_of!(xiaomi_touch_driver_param, hal_version)];
const _: [(); 130] = [(); core::mem::offset_of!(xiaomi_touch_driver_param, hardware_param)];
const _: [(); 344] = [(); core::mem::offset_of!(xiaomi_touch_driver_param, hardware_operation)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct xiaomi_touch_proc_data {
    pub xiaomi_touch_driver_param: *mut xiaomi_touch_driver_param, // offset=0
    pub tp_proc_result_length: i64, // offset=8
    pub tp_proc_result_buf: *mut u8, // offset=16
}
unsafe impl Sync for xiaomi_touch_proc_data {}
const _: [(); 24] = [(); core::mem::size_of::<xiaomi_touch_proc_data>()];
const _: [(); 8] = [(); core::mem::align_of::<xiaomi_touch_proc_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(xiaomi_touch_proc_data, xiaomi_touch_driver_param)];
const _: [(); 8] = [(); core::mem::offset_of!(xiaomi_touch_proc_data, tp_proc_result_length)];
const _: [(); 16] = [(); core::mem::offset_of!(xiaomi_touch_proc_data, tp_proc_result_buf)];

pub type abnormal_event_t = abnormal_event;
pub type finger_point_prop_t = u32;
pub type hal_report_piont_t = hal_report_piont;
pub type input_event_time_line_t = input_event_time_line;
pub type input_style_t = u32;
pub type point_action_t = u32;
pub type stylus_point_prop_t = u32;
pub type xiaomi_touch_proc_data_t = xiaomi_touch_proc_data;
