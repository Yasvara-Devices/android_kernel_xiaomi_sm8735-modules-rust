// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum AddrSize
pub const NO_ADDR: u32 = 0 as u32;
pub const BITS_8: u32 = 1 as u32;
pub const BITS_16: u32 = 2 as u32;
pub const BITS_24: u32 = 3 as u32;
pub const BITS_32: u32 = 4 as u32;
pub const BITS_40: u32 = 5 as u32;
pub const BITS_48: u32 = 6 as u32;
pub const BITS_56: u32 = 7 as u32;
pub const BITS_64: u32 = 8 as u32;

// enum ErasePage
pub const ERASE_ALL: u32 = 0 as u32;
pub const SKIP_PANEL_INIT: u32 = 1 as u32;
pub const SKIP_PANEL_CX_INIT: u32 = 2 as u32;

// enum MSFrameType
pub const MS_RAW: u32 = 0 as u32;
pub const MS_FILTER: u32 = 1 as u32;
pub const MS_STRENGTH: u32 = 2 as u32;
pub const MS_BASELINE: u32 = 3 as u32;
pub const MS_KEY_RAW: u32 = 4 as u32;
pub const MS_KEY_FILTER: u32 = 5 as u32;
pub const MS_KEY_STRENGTH: u32 = 6 as u32;
pub const MS_KEY_BASELINE: u32 = 7 as u32;
pub const FRC_RAW: u32 = 8 as u32;
pub const FRC_FILTER: u32 = 9 as u32;
pub const FRC_STRENGTH: u32 = 10 as u32;
pub const FRC_BASELINE: u32 = 11 as u32;

// enum SSFrameType
pub const SS_RAW: u32 = 0 as u32;
pub const SS_FILTER: u32 = 1 as u32;
pub const SS_STRENGTH: u32 = 2 as u32;
pub const SS_BASELINE: u32 = 3 as u32;
pub const SS_HVR_RAW: u32 = 4 as u32;
pub const SS_HVR_FILTER: u32 = 5 as u32;
pub const SS_HVR_STRENGTH: u32 = 6 as u32;
pub const SS_HVR_BASELINE: u32 = 7 as u32;
pub const SS_PRX_RAW: u32 = 8 as u32;
pub const SS_PRX_FILTER: u32 = 9 as u32;
pub const SS_PRX_STRENGTH: u32 = 10 as u32;
pub const SS_PRX_BASELINE: u32 = 11 as u32;
pub const SS_DETECT_RAW: u32 = 12 as u32;
pub const SS_DETECT_FILTER: u32 = 13 as u32;
pub const SS_DETECT_STRENGTH: u32 = 14 as u32;
pub const SS_DETECT_BASELINE: u32 = 15 as u32;

// enum irqreturn
pub const IRQ_NONE: u32 = 0 as u32;
pub const IRQ_HANDLED: u32 = 1 as u32;
pub const IRQ_WAKE_THREAD: u32 = 2 as u32;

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

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DataHeader {
    pub force_node: i32, // offset=0
    pub sense_node: i32, // offset=4
    pub r#type: i32, // offset=8
}
unsafe impl Sync for DataHeader {}
const _: [(); 12] = [(); core::mem::size_of::<DataHeader>()];
const _: [(); 4] = [(); core::mem::align_of::<DataHeader>()];
const _: [(); 0] = [(); core::mem::offset_of!(DataHeader, force_node)];
const _: [(); 4] = [(); core::mem::offset_of!(DataHeader, sense_node)];
const _: [(); 8] = [(); core::mem::offset_of!(DataHeader, r#type)];

// module-local | clang sizeof=264 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ErrorList {
    pub list: [u8; 256], // offset=0
    pub count: i32, // offset=256
    pub last_index: i32, // offset=260
}
unsafe impl Sync for ErrorList {}
const _: [(); 264] = [(); core::mem::size_of::<ErrorList>()];
const _: [(); 4] = [(); core::mem::align_of::<ErrorList>()];
const _: [(); 0] = [(); core::mem::offset_of!(ErrorList, list)];
const _: [(); 256] = [(); core::mem::offset_of!(ErrorList, count)];
const _: [(); 260] = [(); core::mem::offset_of!(ErrorList, last_index)];

// module-local | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct Firmware {
    pub data: *mut u8, // offset=0
    pub fw_ver: u16, // offset=8
    pub config_id: u16, // offset=10
    pub cx_ver: u16, // offset=12
    pub externalRelease: [u8; 8], // offset=14
    _pad_0: [u8; 2],
    pub data_size: i32, // offset=24
    pub sec0_size: u32, // offset=28
    pub sec1_size: u32, // offset=32
    pub sec2_size: u32, // offset=36
    pub sec3_size: u32, // offset=40
    pub fw_code_size: u8, // offset=44
    pub panel_config_size: u8, // offset=45
    pub cx_area_size: u8, // offset=46
    pub fw_config_size: u8, // offset=47
    pub code_start_addr: u32, // offset=48
    pub cx_start_addr: u32, // offset=52
    pub config_start_addr: u32, // offset=56
    _pad_1: [u8; 4],
}
unsafe impl Sync for Firmware {}
const _: [(); 64] = [(); core::mem::size_of::<Firmware>()];
const _: [(); 8] = [(); core::mem::align_of::<Firmware>()];
const _: [(); 0] = [(); core::mem::offset_of!(Firmware, data)];
const _: [(); 8] = [(); core::mem::offset_of!(Firmware, fw_ver)];
const _: [(); 10] = [(); core::mem::offset_of!(Firmware, config_id)];
const _: [(); 12] = [(); core::mem::offset_of!(Firmware, cx_ver)];
const _: [(); 14] = [(); core::mem::offset_of!(Firmware, externalRelease)];
const _: [(); 24] = [(); core::mem::offset_of!(Firmware, data_size)];
const _: [(); 28] = [(); core::mem::offset_of!(Firmware, sec0_size)];
const _: [(); 32] = [(); core::mem::offset_of!(Firmware, sec1_size)];
const _: [(); 36] = [(); core::mem::offset_of!(Firmware, sec2_size)];
const _: [(); 40] = [(); core::mem::offset_of!(Firmware, sec3_size)];
const _: [(); 44] = [(); core::mem::offset_of!(Firmware, fw_code_size)];
const _: [(); 45] = [(); core::mem::offset_of!(Firmware, panel_config_size)];
const _: [(); 46] = [(); core::mem::offset_of!(Firmware, cx_area_size)];
const _: [(); 47] = [(); core::mem::offset_of!(Firmware, fw_config_size)];
const _: [(); 48] = [(); core::mem::offset_of!(Firmware, code_start_addr)];
const _: [(); 52] = [(); core::mem::offset_of!(Firmware, cx_start_addr)];
const _: [(); 56] = [(); core::mem::offset_of!(Firmware, config_start_addr)];

// module-local | clang sizeof=112 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct LimitFile {
    pub data: *mut u8, // offset=0
    pub size: i32, // offset=8
    pub name: [u8; 100], // offset=12
}
unsafe impl Sync for LimitFile {}
const _: [(); 112] = [(); core::mem::size_of::<LimitFile>()];
const _: [(); 8] = [(); core::mem::align_of::<LimitFile>()];
const _: [(); 0] = [(); core::mem::offset_of!(LimitFile, data)];
const _: [(); 8] = [(); core::mem::offset_of!(LimitFile, size)];
const _: [(); 12] = [(); core::mem::offset_of!(LimitFile, name)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MutualSenseData {
    pub header: DataHeader, // offset=0
    pub cx1: i8, // offset=12
    _pad_0: [u8; 3],
    pub node_data: *mut i8, // offset=16
    pub node_data_size: i32, // offset=24
    _pad_1: [u8; 4],
}
unsafe impl Sync for MutualSenseData {}
const _: [(); 32] = [(); core::mem::size_of::<MutualSenseData>()];
const _: [(); 8] = [(); core::mem::align_of::<MutualSenseData>()];
const _: [(); 0] = [(); core::mem::offset_of!(MutualSenseData, header)];
const _: [(); 12] = [(); core::mem::offset_of!(MutualSenseData, cx1)];
const _: [(); 16] = [(); core::mem::offset_of!(MutualSenseData, node_data)];
const _: [(); 24] = [(); core::mem::offset_of!(MutualSenseData, node_data_size)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MutualSenseFrame {
    pub header: DataHeader, // offset=0
    _pad_0: [u8; 4],
    pub node_data: *mut i16, // offset=16
    pub node_data_size: i32, // offset=24
    _pad_1: [u8; 4],
}
unsafe impl Sync for MutualSenseFrame {}
const _: [(); 32] = [(); core::mem::size_of::<MutualSenseFrame>()];
const _: [(); 8] = [(); core::mem::align_of::<MutualSenseFrame>()];
const _: [(); 0] = [(); core::mem::offset_of!(MutualSenseFrame, header)];
const _: [(); 16] = [(); core::mem::offset_of!(MutualSenseFrame, node_data)];
const _: [(); 24] = [(); core::mem::offset_of!(MutualSenseFrame, node_data_size)];

// module-local | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SelfSenseData {
    pub header: DataHeader, // offset=0
    pub f_ix1: u8, // offset=12
    pub s_ix1: u8, // offset=13
    pub f_cx1: i8, // offset=14
    pub s_cx1: i8, // offset=15
    pub f_max_n: u8, // offset=16
    pub s_max_n: u8, // offset=17
    pub f_ix0: u8, // offset=18
    pub s_ix0: u8, // offset=19
    _pad_0: [u8; 4],
    pub ix2_fm: *mut u8, // offset=24
    pub ix2_sn: *mut u8, // offset=32
    pub cx2_fm: *mut i8, // offset=40
    pub cx2_sn: *mut i8, // offset=48
}
unsafe impl Sync for SelfSenseData {}
const _: [(); 56] = [(); core::mem::size_of::<SelfSenseData>()];
const _: [(); 8] = [(); core::mem::align_of::<SelfSenseData>()];
const _: [(); 0] = [(); core::mem::offset_of!(SelfSenseData, header)];
const _: [(); 12] = [(); core::mem::offset_of!(SelfSenseData, f_ix1)];
const _: [(); 13] = [(); core::mem::offset_of!(SelfSenseData, s_ix1)];
const _: [(); 14] = [(); core::mem::offset_of!(SelfSenseData, f_cx1)];
const _: [(); 15] = [(); core::mem::offset_of!(SelfSenseData, s_cx1)];
const _: [(); 16] = [(); core::mem::offset_of!(SelfSenseData, f_max_n)];
const _: [(); 17] = [(); core::mem::offset_of!(SelfSenseData, s_max_n)];
const _: [(); 18] = [(); core::mem::offset_of!(SelfSenseData, f_ix0)];
const _: [(); 19] = [(); core::mem::offset_of!(SelfSenseData, s_ix0)];
const _: [(); 24] = [(); core::mem::offset_of!(SelfSenseData, ix2_fm)];
const _: [(); 32] = [(); core::mem::offset_of!(SelfSenseData, ix2_sn)];
const _: [(); 40] = [(); core::mem::offset_of!(SelfSenseData, cx2_fm)];
const _: [(); 48] = [(); core::mem::offset_of!(SelfSenseData, cx2_sn)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SelfSenseFrame {
    pub header: DataHeader, // offset=0
    _pad_0: [u8; 4],
    pub force_data: *mut i16, // offset=16
    pub sense_data: *mut i16, // offset=24
}
unsafe impl Sync for SelfSenseFrame {}
const _: [(); 32] = [(); core::mem::size_of::<SelfSenseFrame>()];
const _: [(); 8] = [(); core::mem::align_of::<SelfSenseFrame>()];
const _: [(); 0] = [(); core::mem::offset_of!(SelfSenseFrame, header)];
const _: [(); 16] = [(); core::mem::offset_of!(SelfSenseFrame, force_data)];
const _: [(); 24] = [(); core::mem::offset_of!(SelfSenseFrame, sense_data)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct StopWatch {
    pub start: timespec64, // offset=0
    pub end: timespec64, // offset=16
}
unsafe impl Sync for StopWatch {}
const _: [(); 32] = [(); core::mem::size_of::<StopWatch>()];
const _: [(); 8] = [(); core::mem::align_of::<StopWatch>()];
const _: [(); 0] = [(); core::mem::offset_of!(StopWatch, start)];
const _: [(); 16] = [(); core::mem::offset_of!(StopWatch, end)];

// module-local | clang sizeof=160 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SysInfo {
    pub u16_apiVer_rev: u16, // offset=0
    pub u8_apiVer_minor: u8, // offset=2
    pub u8_apiVer_major: u8, // offset=3
    pub u16_chip0Ver: u16, // offset=4
    pub u16_chip0Id: u16, // offset=6
    pub u16_chip1Ver: u16, // offset=8
    pub u16_chip1Id: u16, // offset=10
    pub u16_fwVer: u16, // offset=12
    pub u16_svnRev: u16, // offset=14
    pub u16_cfgVer: u16, // offset=16
    pub u16_cfgProjectId: u16, // offset=18
    pub u16_cxVer: u16, // offset=20
    pub u16_cxProjectId: u16, // offset=22
    pub u8_cfgAfeVer: u8, // offset=24
    pub u8_cxAfeVer: u8, // offset=25
    pub u8_panelCfgAfeVer: u8, // offset=26
    pub u8_protocol: u8, // offset=27
    pub u8_dieInfo: [u8; 16], // offset=28
    pub u8_releaseInfo: [u8; 8], // offset=44
    pub u32_fwCrc: u32, // offset=52
    pub u32_cfgCrc: u32, // offset=56
    pub u8_mpFlag: u8, // offset=60
    pub u8_ssDetScanSet: u8, // offset=61
    pub u16_scrResX: u16, // offset=62
    pub u16_scrResY: u16, // offset=64
    pub u8_scrTxLen: u8, // offset=66
    pub u8_scrRxLen: u8, // offset=67
    pub u8_keyLen: u8, // offset=68
    pub u8_forceLen: u8, // offset=69
    _pad_0: [u8; 2],
    pub u32_productionTimestamp: u32, // offset=72
    pub u16_dbgInfoAddr: u16, // offset=76
    pub u16_msTchRawAddr: u16, // offset=78
    pub u16_msTchFilterAddr: u16, // offset=80
    pub u16_msTchStrenAddr: u16, // offset=82
    pub u16_msTchBaselineAddr: u16, // offset=84
    pub u16_ssTchTxRawAddr: u16, // offset=86
    pub u16_ssTchTxFilterAddr: u16, // offset=88
    pub u16_ssTchTxStrenAddr: u16, // offset=90
    pub u16_ssTchTxBaselineAddr: u16, // offset=92
    pub u16_ssTchRxRawAddr: u16, // offset=94
    pub u16_ssTchRxFilterAddr: u16, // offset=96
    pub u16_ssTchRxStrenAddr: u16, // offset=98
    pub u16_ssTchRxBaselineAddr: u16, // offset=100
    pub u16_keyRawAddr: u16, // offset=102
    pub u16_keyFilterAddr: u16, // offset=104
    pub u16_keyStrenAddr: u16, // offset=106
    pub u16_keyBaselineAddr: u16, // offset=108
    pub u16_frcRawAddr: u16, // offset=110
    pub u16_frcFilterAddr: u16, // offset=112
    pub u16_frcStrenAddr: u16, // offset=114
    pub u16_frcBaselineAddr: u16, // offset=116
    pub u16_ssHvrTxRawAddr: u16, // offset=118
    pub u16_ssHvrTxFilterAddr: u16, // offset=120
    pub u16_ssHvrTxStrenAddr: u16, // offset=122
    pub u16_ssHvrTxBaselineAddr: u16, // offset=124
    pub u16_ssHvrRxRawAddr: u16, // offset=126
    pub u16_ssHvrRxFilterAddr: u16, // offset=128
    pub u16_ssHvrRxStrenAddr: u16, // offset=130
    pub u16_ssHvrRxBaselineAddr: u16, // offset=132
    pub u16_ssPrxTxRawAddr: u16, // offset=134
    pub u16_ssPrxTxFilterAddr: u16, // offset=136
    pub u16_ssPrxTxStrenAddr: u16, // offset=138
    pub u16_ssPrxTxBaselineAddr: u16, // offset=140
    pub u16_ssPrxRxRawAddr: u16, // offset=142
    pub u16_ssPrxRxFilterAddr: u16, // offset=144
    pub u16_ssPrxRxStrenAddr: u16, // offset=146
    pub u16_ssPrxRxBaselineAddr: u16, // offset=148
    pub u16_ssDetRawAddr: u16, // offset=150
    pub u16_ssDetFilterAddr: u16, // offset=152
    pub u16_ssDetStrenAddr: u16, // offset=154
    pub u16_ssDetBaselineAddr: u16, // offset=156
    _pad_1: [u8; 2],
}
unsafe impl Sync for SysInfo {}
const _: [(); 160] = [(); core::mem::size_of::<SysInfo>()];
const _: [(); 4] = [(); core::mem::align_of::<SysInfo>()];
const _: [(); 0] = [(); core::mem::offset_of!(SysInfo, u16_apiVer_rev)];
const _: [(); 2] = [(); core::mem::offset_of!(SysInfo, u8_apiVer_minor)];
const _: [(); 3] = [(); core::mem::offset_of!(SysInfo, u8_apiVer_major)];
const _: [(); 4] = [(); core::mem::offset_of!(SysInfo, u16_chip0Ver)];
const _: [(); 6] = [(); core::mem::offset_of!(SysInfo, u16_chip0Id)];
const _: [(); 8] = [(); core::mem::offset_of!(SysInfo, u16_chip1Ver)];
const _: [(); 10] = [(); core::mem::offset_of!(SysInfo, u16_chip1Id)];
const _: [(); 12] = [(); core::mem::offset_of!(SysInfo, u16_fwVer)];
const _: [(); 14] = [(); core::mem::offset_of!(SysInfo, u16_svnRev)];
const _: [(); 16] = [(); core::mem::offset_of!(SysInfo, u16_cfgVer)];
const _: [(); 18] = [(); core::mem::offset_of!(SysInfo, u16_cfgProjectId)];
const _: [(); 20] = [(); core::mem::offset_of!(SysInfo, u16_cxVer)];
const _: [(); 22] = [(); core::mem::offset_of!(SysInfo, u16_cxProjectId)];
const _: [(); 24] = [(); core::mem::offset_of!(SysInfo, u8_cfgAfeVer)];
const _: [(); 25] = [(); core::mem::offset_of!(SysInfo, u8_cxAfeVer)];
const _: [(); 26] = [(); core::mem::offset_of!(SysInfo, u8_panelCfgAfeVer)];
const _: [(); 27] = [(); core::mem::offset_of!(SysInfo, u8_protocol)];
const _: [(); 28] = [(); core::mem::offset_of!(SysInfo, u8_dieInfo)];
const _: [(); 44] = [(); core::mem::offset_of!(SysInfo, u8_releaseInfo)];
const _: [(); 52] = [(); core::mem::offset_of!(SysInfo, u32_fwCrc)];
const _: [(); 56] = [(); core::mem::offset_of!(SysInfo, u32_cfgCrc)];
const _: [(); 60] = [(); core::mem::offset_of!(SysInfo, u8_mpFlag)];
const _: [(); 61] = [(); core::mem::offset_of!(SysInfo, u8_ssDetScanSet)];
const _: [(); 62] = [(); core::mem::offset_of!(SysInfo, u16_scrResX)];
const _: [(); 64] = [(); core::mem::offset_of!(SysInfo, u16_scrResY)];
const _: [(); 66] = [(); core::mem::offset_of!(SysInfo, u8_scrTxLen)];
const _: [(); 67] = [(); core::mem::offset_of!(SysInfo, u8_scrRxLen)];
const _: [(); 68] = [(); core::mem::offset_of!(SysInfo, u8_keyLen)];
const _: [(); 69] = [(); core::mem::offset_of!(SysInfo, u8_forceLen)];
const _: [(); 72] = [(); core::mem::offset_of!(SysInfo, u32_productionTimestamp)];
const _: [(); 76] = [(); core::mem::offset_of!(SysInfo, u16_dbgInfoAddr)];
const _: [(); 78] = [(); core::mem::offset_of!(SysInfo, u16_msTchRawAddr)];
const _: [(); 80] = [(); core::mem::offset_of!(SysInfo, u16_msTchFilterAddr)];
const _: [(); 82] = [(); core::mem::offset_of!(SysInfo, u16_msTchStrenAddr)];
const _: [(); 84] = [(); core::mem::offset_of!(SysInfo, u16_msTchBaselineAddr)];
const _: [(); 86] = [(); core::mem::offset_of!(SysInfo, u16_ssTchTxRawAddr)];
const _: [(); 88] = [(); core::mem::offset_of!(SysInfo, u16_ssTchTxFilterAddr)];
const _: [(); 90] = [(); core::mem::offset_of!(SysInfo, u16_ssTchTxStrenAddr)];
const _: [(); 92] = [(); core::mem::offset_of!(SysInfo, u16_ssTchTxBaselineAddr)];
const _: [(); 94] = [(); core::mem::offset_of!(SysInfo, u16_ssTchRxRawAddr)];
const _: [(); 96] = [(); core::mem::offset_of!(SysInfo, u16_ssTchRxFilterAddr)];
const _: [(); 98] = [(); core::mem::offset_of!(SysInfo, u16_ssTchRxStrenAddr)];
const _: [(); 100] = [(); core::mem::offset_of!(SysInfo, u16_ssTchRxBaselineAddr)];
const _: [(); 102] = [(); core::mem::offset_of!(SysInfo, u16_keyRawAddr)];
const _: [(); 104] = [(); core::mem::offset_of!(SysInfo, u16_keyFilterAddr)];
const _: [(); 106] = [(); core::mem::offset_of!(SysInfo, u16_keyStrenAddr)];
const _: [(); 108] = [(); core::mem::offset_of!(SysInfo, u16_keyBaselineAddr)];
const _: [(); 110] = [(); core::mem::offset_of!(SysInfo, u16_frcRawAddr)];
const _: [(); 112] = [(); core::mem::offset_of!(SysInfo, u16_frcFilterAddr)];
const _: [(); 114] = [(); core::mem::offset_of!(SysInfo, u16_frcStrenAddr)];
const _: [(); 116] = [(); core::mem::offset_of!(SysInfo, u16_frcBaselineAddr)];
const _: [(); 118] = [(); core::mem::offset_of!(SysInfo, u16_ssHvrTxRawAddr)];
const _: [(); 120] = [(); core::mem::offset_of!(SysInfo, u16_ssHvrTxFilterAddr)];
const _: [(); 122] = [(); core::mem::offset_of!(SysInfo, u16_ssHvrTxStrenAddr)];
const _: [(); 124] = [(); core::mem::offset_of!(SysInfo, u16_ssHvrTxBaselineAddr)];
const _: [(); 126] = [(); core::mem::offset_of!(SysInfo, u16_ssHvrRxRawAddr)];
const _: [(); 128] = [(); core::mem::offset_of!(SysInfo, u16_ssHvrRxFilterAddr)];
const _: [(); 130] = [(); core::mem::offset_of!(SysInfo, u16_ssHvrRxStrenAddr)];
const _: [(); 132] = [(); core::mem::offset_of!(SysInfo, u16_ssHvrRxBaselineAddr)];
const _: [(); 134] = [(); core::mem::offset_of!(SysInfo, u16_ssPrxTxRawAddr)];
const _: [(); 136] = [(); core::mem::offset_of!(SysInfo, u16_ssPrxTxFilterAddr)];
const _: [(); 138] = [(); core::mem::offset_of!(SysInfo, u16_ssPrxTxStrenAddr)];
const _: [(); 140] = [(); core::mem::offset_of!(SysInfo, u16_ssPrxTxBaselineAddr)];
const _: [(); 142] = [(); core::mem::offset_of!(SysInfo, u16_ssPrxRxRawAddr)];
const _: [(); 144] = [(); core::mem::offset_of!(SysInfo, u16_ssPrxRxFilterAddr)];
const _: [(); 146] = [(); core::mem::offset_of!(SysInfo, u16_ssPrxRxStrenAddr)];
const _: [(); 148] = [(); core::mem::offset_of!(SysInfo, u16_ssPrxRxBaselineAddr)];
const _: [(); 150] = [(); core::mem::offset_of!(SysInfo, u16_ssDetRawAddr)];
const _: [(); 152] = [(); core::mem::offset_of!(SysInfo, u16_ssDetFilterAddr)];
const _: [(); 154] = [(); core::mem::offset_of!(SysInfo, u16_ssDetStrenAddr)];
const _: [(); 156] = [(); core::mem::offset_of!(SysInfo, u16_ssDetBaselineAddr)];

// module-local | clang sizeof=308 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TestToDo {
    pub MutualRaw: i32, // offset=0
    pub MutualRawMap: i32, // offset=4
    pub MutualRawGap: i32, // offset=8
    pub MutualRawAdj: i32, // offset=12
    pub MutualRawAdjGap: i32, // offset=16
    pub MutualRawAdjPeak: i32, // offset=20
    pub MutualRawLP: i32, // offset=24
    pub MutualRawMapLP: i32, // offset=28
    pub MutualRawGapLP: i32, // offset=32
    pub MutualRawAdjLP: i32, // offset=36
    pub MutualRawAdjITO: i32, // offset=40
    pub MutualCx1: i32, // offset=44
    pub MutualCx2: i32, // offset=48
    pub MutualCx2Adj: i32, // offset=52
    pub MutualCxTotal: i32, // offset=56
    pub MutualCxTotalAdj: i32, // offset=60
    pub MutualCx1LP: i32, // offset=64
    pub MutualCx2LP: i32, // offset=68
    pub MutualCx2AdjLP: i32, // offset=72
    pub MutualCxTotalLP: i32, // offset=76
    pub MutualCxTotalAdjLP: i32, // offset=80
    pub MutualKeyRaw: i32, // offset=84
    pub MutualKeyCx1: i32, // offset=88
    pub MutualKeyCx2: i32, // offset=92
    pub MutualKeyCxTotal: i32, // offset=96
    pub SelfForceRaw: i32, // offset=100
    pub SelfForceRawGap: i32, // offset=104
    pub SelfForceRawMap: i32, // offset=108
    pub SelfForceRawLP: i32, // offset=112
    pub SelfForceRawGapLP: i32, // offset=116
    pub SelfForceRawMapLP: i32, // offset=120
    pub SelfForceIx1: i32, // offset=124
    pub SelfForceIx2: i32, // offset=128
    pub SelfForceIx2Adj: i32, // offset=132
    pub SelfForceIxTotal: i32, // offset=136
    pub SelfForceIxTotalAdj: i32, // offset=140
    pub SelfForceCx1: i32, // offset=144
    pub SelfForceCx2: i32, // offset=148
    pub SelfForceCx2Adj: i32, // offset=152
    pub SelfForceCxTotal: i32, // offset=156
    pub SelfForceCxTotalAdj: i32, // offset=160
    pub SelfForceIx1LP: i32, // offset=164
    pub SelfForceIx2LP: i32, // offset=168
    pub SelfForceIx2AdjLP: i32, // offset=172
    pub SelfForceIxTotalLP: i32, // offset=176
    pub SelfForceIxTotalAdjLP: i32, // offset=180
    pub SelfForceCx1LP: i32, // offset=184
    pub SelfForceCx2LP: i32, // offset=188
    pub SelfForceCx2AdjLP: i32, // offset=192
    pub SelfForceCxTotalLP: i32, // offset=196
    pub SelfForceCxTotalAdjLP: i32, // offset=200
    pub SelfSenseRaw: i32, // offset=204
    pub SelfSenseRawGap: i32, // offset=208
    pub SelfSenseRawMap: i32, // offset=212
    pub SelfSenseRawLP: i32, // offset=216
    pub SelfSenseRawGapLP: i32, // offset=220
    pub SelfSenseRawMapLP: i32, // offset=224
    pub SelfSenseIx1: i32, // offset=228
    pub SelfSenseIx2: i32, // offset=232
    pub SelfSenseIx2Adj: i32, // offset=236
    pub SelfSenseIxTotal: i32, // offset=240
    pub SelfSenseIxTotalAdj: i32, // offset=244
    pub SelfSenseCx1: i32, // offset=248
    pub SelfSenseCx2: i32, // offset=252
    pub SelfSenseCx2Adj: i32, // offset=256
    pub SelfSenseCxTotal: i32, // offset=260
    pub SelfSenseCxTotalAdj: i32, // offset=264
    pub SelfSenseIx1LP: i32, // offset=268
    pub SelfSenseIx2LP: i32, // offset=272
    pub SelfSenseIx2AdjLP: i32, // offset=276
    pub SelfSenseIxTotalLP: i32, // offset=280
    pub SelfSenseIxTotalAdjLP: i32, // offset=284
    pub SelfSenseCx1LP: i32, // offset=288
    pub SelfSenseCx2LP: i32, // offset=292
    pub SelfSenseCx2AdjLP: i32, // offset=296
    pub SelfSenseCxTotalLP: i32, // offset=300
    pub SelfSenseCxTotalAdjLP: i32, // offset=304
}
unsafe impl Sync for TestToDo {}
const _: [(); 308] = [(); core::mem::size_of::<TestToDo>()];
const _: [(); 4] = [(); core::mem::align_of::<TestToDo>()];
const _: [(); 0] = [(); core::mem::offset_of!(TestToDo, MutualRaw)];
const _: [(); 4] = [(); core::mem::offset_of!(TestToDo, MutualRawMap)];
const _: [(); 8] = [(); core::mem::offset_of!(TestToDo, MutualRawGap)];
const _: [(); 12] = [(); core::mem::offset_of!(TestToDo, MutualRawAdj)];
const _: [(); 16] = [(); core::mem::offset_of!(TestToDo, MutualRawAdjGap)];
const _: [(); 20] = [(); core::mem::offset_of!(TestToDo, MutualRawAdjPeak)];
const _: [(); 24] = [(); core::mem::offset_of!(TestToDo, MutualRawLP)];
const _: [(); 28] = [(); core::mem::offset_of!(TestToDo, MutualRawMapLP)];
const _: [(); 32] = [(); core::mem::offset_of!(TestToDo, MutualRawGapLP)];
const _: [(); 36] = [(); core::mem::offset_of!(TestToDo, MutualRawAdjLP)];
const _: [(); 40] = [(); core::mem::offset_of!(TestToDo, MutualRawAdjITO)];
const _: [(); 44] = [(); core::mem::offset_of!(TestToDo, MutualCx1)];
const _: [(); 48] = [(); core::mem::offset_of!(TestToDo, MutualCx2)];
const _: [(); 52] = [(); core::mem::offset_of!(TestToDo, MutualCx2Adj)];
const _: [(); 56] = [(); core::mem::offset_of!(TestToDo, MutualCxTotal)];
const _: [(); 60] = [(); core::mem::offset_of!(TestToDo, MutualCxTotalAdj)];
const _: [(); 64] = [(); core::mem::offset_of!(TestToDo, MutualCx1LP)];
const _: [(); 68] = [(); core::mem::offset_of!(TestToDo, MutualCx2LP)];
const _: [(); 72] = [(); core::mem::offset_of!(TestToDo, MutualCx2AdjLP)];
const _: [(); 76] = [(); core::mem::offset_of!(TestToDo, MutualCxTotalLP)];
const _: [(); 80] = [(); core::mem::offset_of!(TestToDo, MutualCxTotalAdjLP)];
const _: [(); 84] = [(); core::mem::offset_of!(TestToDo, MutualKeyRaw)];
const _: [(); 88] = [(); core::mem::offset_of!(TestToDo, MutualKeyCx1)];
const _: [(); 92] = [(); core::mem::offset_of!(TestToDo, MutualKeyCx2)];
const _: [(); 96] = [(); core::mem::offset_of!(TestToDo, MutualKeyCxTotal)];
const _: [(); 100] = [(); core::mem::offset_of!(TestToDo, SelfForceRaw)];
const _: [(); 104] = [(); core::mem::offset_of!(TestToDo, SelfForceRawGap)];
const _: [(); 108] = [(); core::mem::offset_of!(TestToDo, SelfForceRawMap)];
const _: [(); 112] = [(); core::mem::offset_of!(TestToDo, SelfForceRawLP)];
const _: [(); 116] = [(); core::mem::offset_of!(TestToDo, SelfForceRawGapLP)];
const _: [(); 120] = [(); core::mem::offset_of!(TestToDo, SelfForceRawMapLP)];
const _: [(); 124] = [(); core::mem::offset_of!(TestToDo, SelfForceIx1)];
const _: [(); 128] = [(); core::mem::offset_of!(TestToDo, SelfForceIx2)];
const _: [(); 132] = [(); core::mem::offset_of!(TestToDo, SelfForceIx2Adj)];
const _: [(); 136] = [(); core::mem::offset_of!(TestToDo, SelfForceIxTotal)];
const _: [(); 140] = [(); core::mem::offset_of!(TestToDo, SelfForceIxTotalAdj)];
const _: [(); 144] = [(); core::mem::offset_of!(TestToDo, SelfForceCx1)];
const _: [(); 148] = [(); core::mem::offset_of!(TestToDo, SelfForceCx2)];
const _: [(); 152] = [(); core::mem::offset_of!(TestToDo, SelfForceCx2Adj)];
const _: [(); 156] = [(); core::mem::offset_of!(TestToDo, SelfForceCxTotal)];
const _: [(); 160] = [(); core::mem::offset_of!(TestToDo, SelfForceCxTotalAdj)];
const _: [(); 164] = [(); core::mem::offset_of!(TestToDo, SelfForceIx1LP)];
const _: [(); 168] = [(); core::mem::offset_of!(TestToDo, SelfForceIx2LP)];
const _: [(); 172] = [(); core::mem::offset_of!(TestToDo, SelfForceIx2AdjLP)];
const _: [(); 176] = [(); core::mem::offset_of!(TestToDo, SelfForceIxTotalLP)];
const _: [(); 180] = [(); core::mem::offset_of!(TestToDo, SelfForceIxTotalAdjLP)];
const _: [(); 184] = [(); core::mem::offset_of!(TestToDo, SelfForceCx1LP)];
const _: [(); 188] = [(); core::mem::offset_of!(TestToDo, SelfForceCx2LP)];
const _: [(); 192] = [(); core::mem::offset_of!(TestToDo, SelfForceCx2AdjLP)];
const _: [(); 196] = [(); core::mem::offset_of!(TestToDo, SelfForceCxTotalLP)];
const _: [(); 200] = [(); core::mem::offset_of!(TestToDo, SelfForceCxTotalAdjLP)];
const _: [(); 204] = [(); core::mem::offset_of!(TestToDo, SelfSenseRaw)];
const _: [(); 208] = [(); core::mem::offset_of!(TestToDo, SelfSenseRawGap)];
const _: [(); 212] = [(); core::mem::offset_of!(TestToDo, SelfSenseRawMap)];
const _: [(); 216] = [(); core::mem::offset_of!(TestToDo, SelfSenseRawLP)];
const _: [(); 220] = [(); core::mem::offset_of!(TestToDo, SelfSenseRawGapLP)];
const _: [(); 224] = [(); core::mem::offset_of!(TestToDo, SelfSenseRawMapLP)];
const _: [(); 228] = [(); core::mem::offset_of!(TestToDo, SelfSenseIx1)];
const _: [(); 232] = [(); core::mem::offset_of!(TestToDo, SelfSenseIx2)];
const _: [(); 236] = [(); core::mem::offset_of!(TestToDo, SelfSenseIx2Adj)];
const _: [(); 240] = [(); core::mem::offset_of!(TestToDo, SelfSenseIxTotal)];
const _: [(); 244] = [(); core::mem::offset_of!(TestToDo, SelfSenseIxTotalAdj)];
const _: [(); 248] = [(); core::mem::offset_of!(TestToDo, SelfSenseCx1)];
const _: [(); 252] = [(); core::mem::offset_of!(TestToDo, SelfSenseCx2)];
const _: [(); 256] = [(); core::mem::offset_of!(TestToDo, SelfSenseCx2Adj)];
const _: [(); 260] = [(); core::mem::offset_of!(TestToDo, SelfSenseCxTotal)];
const _: [(); 264] = [(); core::mem::offset_of!(TestToDo, SelfSenseCxTotalAdj)];
const _: [(); 268] = [(); core::mem::offset_of!(TestToDo, SelfSenseIx1LP)];
const _: [(); 272] = [(); core::mem::offset_of!(TestToDo, SelfSenseIx2LP)];
const _: [(); 276] = [(); core::mem::offset_of!(TestToDo, SelfSenseIx2AdjLP)];
const _: [(); 280] = [(); core::mem::offset_of!(TestToDo, SelfSenseIxTotalLP)];
const _: [(); 284] = [(); core::mem::offset_of!(TestToDo, SelfSenseIxTotalAdjLP)];
const _: [(); 288] = [(); core::mem::offset_of!(TestToDo, SelfSenseCx1LP)];
const _: [(); 292] = [(); core::mem::offset_of!(TestToDo, SelfSenseCx2LP)];
const _: [(); 296] = [(); core::mem::offset_of!(TestToDo, SelfSenseCx2AdjLP)];
const _: [(); 300] = [(); core::mem::offset_of!(TestToDo, SelfSenseCxTotalLP)];
const _: [(); 304] = [(); core::mem::offset_of!(TestToDo, SelfSenseCxTotalAdjLP)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TotMutualSenseData {
    pub header: DataHeader, // offset=0
    _pad_0: [u8; 4],
    pub node_data: *mut i16, // offset=16
    pub node_data_size: i32, // offset=24
    _pad_1: [u8; 4],
}
unsafe impl Sync for TotMutualSenseData {}
const _: [(); 32] = [(); core::mem::size_of::<TotMutualSenseData>()];
const _: [(); 8] = [(); core::mem::align_of::<TotMutualSenseData>()];
const _: [(); 0] = [(); core::mem::offset_of!(TotMutualSenseData, header)];
const _: [(); 16] = [(); core::mem::offset_of!(TotMutualSenseData, node_data)];
const _: [(); 24] = [(); core::mem::offset_of!(TotMutualSenseData, node_data_size)];

// module-local | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TotSelfSenseData {
    pub header: DataHeader, // offset=0
    _pad_0: [u8; 4],
    pub ix_fm: *mut u16, // offset=16
    pub ix_sn: *mut u16, // offset=24
    pub cx_fm: *mut i16, // offset=32
    pub cx_sn: *mut i16, // offset=40
}
unsafe impl Sync for TotSelfSenseData {}
const _: [(); 48] = [(); core::mem::size_of::<TotSelfSenseData>()];
const _: [(); 8] = [(); core::mem::align_of::<TotSelfSenseData>()];
const _: [(); 0] = [(); core::mem::offset_of!(TotSelfSenseData, header)];
const _: [(); 16] = [(); core::mem::offset_of!(TotSelfSenseData, ix_fm)];
const _: [(); 24] = [(); core::mem::offset_of!(TotSelfSenseData, ix_sn)];
const _: [(); 32] = [(); core::mem::offset_of!(TotSelfSenseData, cx_fm)];
const _: [(); 40] = [(); core::mem::offset_of!(TotSelfSenseData, cx_sn)];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_0a11b4606eaa {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_0a11b4606eaa {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_0a11b4606eaa>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_0a11b4606eaa>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_e111af4805e5 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_e111af4805e5 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_e111af4805e5>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_e111af4805e5>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_e111af53c06a {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_e111af53c06a {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_e111af53c06a>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_e111af53c06a>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_e111af544341 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_e111af544341 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_e111af544341>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_e111af544341>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_e111af582c18 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_e111af582c18 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_e111af582c18>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_e111af582c18>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_e111af5c14ef {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_e111af5c14ef {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_e111af5c14ef>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_e111af5c14ef>()];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct __va_list {
    _pad_0: [u8; 32],
}
unsafe impl Sync for __va_list {}
const _: [(); 32] = [(); core::mem::size_of::<__va_list>()];
const _: [(); 8] = [(); core::mem::align_of::<__va_list>()];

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

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct client_info {
    pub client: *mut core::ffi::c_void, // offset=0
    pub dev: *mut device, // offset=8
    pub bus_type: u16, // offset=16
    _pad_0: [u8; 2],
    pub irq: i32, // offset=20
}
unsafe impl Sync for client_info {}
const _: [(); 24] = [(); core::mem::size_of::<client_info>()];
const _: [(); 8] = [(); core::mem::align_of::<client_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(client_info, client)];
const _: [(); 8] = [(); core::mem::offset_of!(client_info, dev)];
const _: [(); 16] = [(); core::mem::offset_of!(client_info, bus_type)];
const _: [(); 20] = [(); core::mem::offset_of!(client_info, irq)];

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

// kernel-abi | clang sizeof=824 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device {
    pub kobj: kobject, // offset=0
    pub parent: *mut device, // offset=64
    _pad_0: [u8; 640],
    pub of_node: *mut device_node, // offset=712
    _pad_1: [u8; 104],
}
unsafe impl Sync for device {}
const _: [(); 824] = [(); core::mem::size_of::<device>()];
const _: [(); 8] = [(); core::mem::align_of::<device>()];
const _: [(); 0] = [(); core::mem::offset_of!(device, kobj)];
const _: [(); 64] = [(); core::mem::offset_of!(device, parent)];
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
    _pad_0: [u8; 8],
    pub owner: *mut module, // offset=16
    _pad_1: [u8; 16],
    pub of_match_table: *const of_device_id, // offset=40
    _pad_2: [u8; 104],
}
unsafe impl Sync for device_driver {}
const _: [(); 152] = [(); core::mem::size_of::<device_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<device_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(device_driver, name)];
const _: [(); 16] = [(); core::mem::offset_of!(device_driver, owner)];
const _: [(); 40] = [(); core::mem::offset_of!(device_driver, of_match_table)];

// kernel-abi | clang sizeof=208 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device_node {
    _pad_0: [u8; 104],
    pub parent: *mut device_node, // offset=104
    _pad_1: [u8; 96],
}
unsafe impl Sync for device_node {}
const _: [(); 208] = [(); core::mem::size_of::<device_node>()];
const _: [(); 8] = [(); core::mem::align_of::<device_node>()];
const _: [(); 104] = [(); core::mem::offset_of!(device_node, parent)];

// kernel-abi | clang sizeof=2864 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct drm_panel {
    _pad_0: [u8; 2864],
}
unsafe impl Sync for drm_panel {}
const _: [(); 2864] = [(); core::mem::size_of::<drm_panel>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_panel>()];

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

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fts_hw_platform_data {
    pub power: Option<unsafe extern "C" fn(bool) -> i32>, // offset=0
    pub irq_gpio: i32, // offset=8
    pub irq_flags: u32, // offset=12
    pub reset_gpio: i32, // offset=16
    _pad_0: [u8; 4],
    pub vdd_reg_name: *const u8, // offset=24
    pub avdd_reg_name: *const u8, // offset=32
}
unsafe impl Sync for fts_hw_platform_data {}
const _: [(); 40] = [(); core::mem::size_of::<fts_hw_platform_data>()];
const _: [(); 8] = [(); core::mem::align_of::<fts_hw_platform_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(fts_hw_platform_data, power)];
const _: [(); 8] = [(); core::mem::offset_of!(fts_hw_platform_data, irq_gpio)];
const _: [(); 12] = [(); core::mem::offset_of!(fts_hw_platform_data, irq_flags)];
const _: [(); 16] = [(); core::mem::offset_of!(fts_hw_platform_data, reset_gpio)];
const _: [(); 24] = [(); core::mem::offset_of!(fts_hw_platform_data, vdd_reg_name)];
const _: [(); 32] = [(); core::mem::offset_of!(fts_hw_platform_data, avdd_reg_name)];

// module-local | clang sizeof=744 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fts_ts_info {
    pub dev: *mut device, // offset=0
    pub i2c_client: *mut i2c_client, // offset=8
    pub spi_client: *mut spi_device, // offset=16
    pub input_dev: *mut input_dev, // offset=24
    pub work: work_struct, // offset=32
    pub suspend_work: work_struct, // offset=64
    pub resume_work: work_struct, // offset=96
    pub event_wq: *mut workqueue_struct, // offset=128
    pub fwu_work: delayed_work, // offset=136
    pub fwu_workqueue: *mut workqueue_struct, // offset=224
    pub event_dispatch_table: *mut Option<unsafe extern "C" fn(*mut fts_ts_info, *mut u8)>, // offset=232
    pub attrs: attribute_group, // offset=240
    pub mode: u32, // offset=288
    _pad_0: [u8; 4],
    pub touch_id: u64, // offset=296
    pub board: *mut fts_hw_platform_data, // offset=304
    pub vdd_reg: *mut regulator, // offset=312
    pub avdd_reg: *mut regulator, // offset=320
    pub resume_bit: i32, // offset=328
    pub fwupdate_stat: i32, // offset=332
    pub fb_notifier: notifier_block, // offset=336
    pub notifier_cookie: *mut core::ffi::c_void, // offset=360
    pub sensor_sleep: bool, // offset=368
    _pad_1: [u8; 7],
    pub wakesrc: *mut wakeup_source, // offset=376
    pub input_report_mutex: mutex, // offset=384
    pub gesture_enabled: i32, // offset=408
    pub glove_enabled: i32, // offset=412
    pub charger_enabled: i32, // offset=416
    pub stylus_enabled: i32, // offset=420
    pub cover_enabled: i32, // offset=424
    pub grip_enabled: i32, // offset=428
    pub qts_en: bool, // offset=432
    _pad_2: [u8; 7],
    pub tui_transition_lock: mutex, // offset=440
    pub ready: bool, // offset=464
    _pad_3: [u8; 1],
    pub bus_type: u16, // offset=466
    pub is_primary: bool, // offset=468
    _pad_4: [u8; 3],
    pub irq: i32, // offset=472
    pub systemInfo: SysInfo, // offset=476
    pub reset_gpio: i32, // offset=636
    pub system_reseted_up: i32, // offset=640
    pub system_reseted_down: i32, // offset=644
    pub disable_irq_count: i32, // offset=648
    _pad_5: [u8; 4],
    pub fts_int: mutex, // offset=656
    pub pinctrl: *mut pinctrl, // offset=680
    pub pins_active: *mut pinctrl_state, // offset=688
    pub pins_suspend: *mut pinctrl_state, // offset=696
    pub io_tx: *mut u8, // offset=704
    pub io_rx: *mut u8, // offset=712
    pub io_lock: mutex, // offset=720
}
unsafe impl Sync for fts_ts_info {}
const _: [(); 744] = [(); core::mem::size_of::<fts_ts_info>()];
const _: [(); 8] = [(); core::mem::align_of::<fts_ts_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(fts_ts_info, dev)];
const _: [(); 8] = [(); core::mem::offset_of!(fts_ts_info, i2c_client)];
const _: [(); 16] = [(); core::mem::offset_of!(fts_ts_info, spi_client)];
const _: [(); 24] = [(); core::mem::offset_of!(fts_ts_info, input_dev)];
const _: [(); 32] = [(); core::mem::offset_of!(fts_ts_info, work)];
const _: [(); 64] = [(); core::mem::offset_of!(fts_ts_info, suspend_work)];
const _: [(); 96] = [(); core::mem::offset_of!(fts_ts_info, resume_work)];
const _: [(); 128] = [(); core::mem::offset_of!(fts_ts_info, event_wq)];
const _: [(); 136] = [(); core::mem::offset_of!(fts_ts_info, fwu_work)];
const _: [(); 224] = [(); core::mem::offset_of!(fts_ts_info, fwu_workqueue)];
const _: [(); 232] = [(); core::mem::offset_of!(fts_ts_info, event_dispatch_table)];
const _: [(); 240] = [(); core::mem::offset_of!(fts_ts_info, attrs)];
const _: [(); 288] = [(); core::mem::offset_of!(fts_ts_info, mode)];
const _: [(); 296] = [(); core::mem::offset_of!(fts_ts_info, touch_id)];
const _: [(); 304] = [(); core::mem::offset_of!(fts_ts_info, board)];
const _: [(); 312] = [(); core::mem::offset_of!(fts_ts_info, vdd_reg)];
const _: [(); 320] = [(); core::mem::offset_of!(fts_ts_info, avdd_reg)];
const _: [(); 328] = [(); core::mem::offset_of!(fts_ts_info, resume_bit)];
const _: [(); 332] = [(); core::mem::offset_of!(fts_ts_info, fwupdate_stat)];
const _: [(); 336] = [(); core::mem::offset_of!(fts_ts_info, fb_notifier)];
const _: [(); 360] = [(); core::mem::offset_of!(fts_ts_info, notifier_cookie)];
const _: [(); 368] = [(); core::mem::offset_of!(fts_ts_info, sensor_sleep)];
const _: [(); 376] = [(); core::mem::offset_of!(fts_ts_info, wakesrc)];
const _: [(); 384] = [(); core::mem::offset_of!(fts_ts_info, input_report_mutex)];
const _: [(); 408] = [(); core::mem::offset_of!(fts_ts_info, gesture_enabled)];
const _: [(); 412] = [(); core::mem::offset_of!(fts_ts_info, glove_enabled)];
const _: [(); 416] = [(); core::mem::offset_of!(fts_ts_info, charger_enabled)];
const _: [(); 420] = [(); core::mem::offset_of!(fts_ts_info, stylus_enabled)];
const _: [(); 424] = [(); core::mem::offset_of!(fts_ts_info, cover_enabled)];
const _: [(); 428] = [(); core::mem::offset_of!(fts_ts_info, grip_enabled)];
const _: [(); 432] = [(); core::mem::offset_of!(fts_ts_info, qts_en)];
const _: [(); 440] = [(); core::mem::offset_of!(fts_ts_info, tui_transition_lock)];
const _: [(); 464] = [(); core::mem::offset_of!(fts_ts_info, ready)];
const _: [(); 466] = [(); core::mem::offset_of!(fts_ts_info, bus_type)];
const _: [(); 468] = [(); core::mem::offset_of!(fts_ts_info, is_primary)];
const _: [(); 472] = [(); core::mem::offset_of!(fts_ts_info, irq)];
const _: [(); 476] = [(); core::mem::offset_of!(fts_ts_info, systemInfo)];
const _: [(); 636] = [(); core::mem::offset_of!(fts_ts_info, reset_gpio)];
const _: [(); 640] = [(); core::mem::offset_of!(fts_ts_info, system_reseted_up)];
const _: [(); 644] = [(); core::mem::offset_of!(fts_ts_info, system_reseted_down)];
const _: [(); 648] = [(); core::mem::offset_of!(fts_ts_info, disable_irq_count)];
const _: [(); 656] = [(); core::mem::offset_of!(fts_ts_info, fts_int)];
const _: [(); 680] = [(); core::mem::offset_of!(fts_ts_info, pinctrl)];
const _: [(); 688] = [(); core::mem::offset_of!(fts_ts_info, pins_active)];
const _: [(); 696] = [(); core::mem::offset_of!(fts_ts_info, pins_suspend)];
const _: [(); 704] = [(); core::mem::offset_of!(fts_ts_info, io_tx)];
const _: [(); 712] = [(); core::mem::offset_of!(fts_ts_info, io_rx)];
const _: [(); 720] = [(); core::mem::offset_of!(fts_ts_info, io_lock)];

// kernel-abi | clang sizeof=1128 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct i2c_adapter {
    _pad_0: [u8; 1128],
}
unsafe impl Sync for i2c_adapter {}
const _: [(); 1128] = [(); core::mem::size_of::<i2c_adapter>()];
const _: [(); 8] = [(); core::mem::align_of::<i2c_adapter>()];

// kernel-abi | clang sizeof=896 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct i2c_client {
    _pad_0: [u8; 2],
    pub addr: u16, // offset=2
    _pad_1: [u8; 20],
    pub adapter: *mut i2c_adapter, // offset=24
    pub dev: device, // offset=32
    _pad_2: [u8; 40],
}
unsafe impl Sync for i2c_client {}
const _: [(); 896] = [(); core::mem::size_of::<i2c_client>()];
const _: [(); 8] = [(); core::mem::align_of::<i2c_client>()];
const _: [(); 2] = [(); core::mem::offset_of!(i2c_client, addr)];
const _: [(); 24] = [(); core::mem::offset_of!(i2c_client, adapter)];
const _: [(); 32] = [(); core::mem::offset_of!(i2c_client, dev)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct i2c_device_id {
    pub name: [u8; 20], // offset=0
    _pad_0: [u8; 4],
    pub driver_data: u64, // offset=24
}
unsafe impl Sync for i2c_device_id {}
const _: [(); 32] = [(); core::mem::size_of::<i2c_device_id>()];
const _: [(); 8] = [(); core::mem::align_of::<i2c_device_id>()];
const _: [(); 0] = [(); core::mem::offset_of!(i2c_device_id, name)];
const _: [(); 24] = [(); core::mem::offset_of!(i2c_device_id, driver_data)];

// kernel-abi | clang sizeof=248 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct i2c_driver {
    _pad_0: [u8; 8],
    pub probe: Option<unsafe extern "C" fn(*mut i2c_client) -> i32>, // offset=8
    pub remove: Option<unsafe extern "C" fn(*mut i2c_client)>, // offset=16
    _pad_1: [u8; 24],
    pub driver: device_driver, // offset=48
    pub id_table: *const i2c_device_id, // offset=200
    _pad_2: [u8; 40],
}
unsafe impl Sync for i2c_driver {}
const _: [(); 248] = [(); core::mem::size_of::<i2c_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<i2c_driver>()];
const _: [(); 8] = [(); core::mem::offset_of!(i2c_driver, probe)];
const _: [(); 16] = [(); core::mem::offset_of!(i2c_driver, remove)];
const _: [(); 48] = [(); core::mem::offset_of!(i2c_driver, driver)];
const _: [(); 200] = [(); core::mem::offset_of!(i2c_driver, id_table)];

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

// kernel-abi | clang sizeof=1448 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct input_dev {
    pub name: *const u8, // offset=0
    pub phys: *const u8, // offset=8
    _pad_0: [u8; 8],
    pub id: input_id, // offset=24
    _pad_1: [u8; 8],
    pub evbit: [u64; 1], // offset=40
    pub keybit: [u64; 12], // offset=48
    _pad_2: [u8; 392],
    pub dev: device, // offset=536
    _pad_3: [u8; 88],
}
unsafe impl Sync for input_dev {}
const _: [(); 1448] = [(); core::mem::size_of::<input_dev>()];
const _: [(); 8] = [(); core::mem::align_of::<input_dev>()];
const _: [(); 0] = [(); core::mem::offset_of!(input_dev, name)];
const _: [(); 8] = [(); core::mem::offset_of!(input_dev, phys)];
const _: [(); 24] = [(); core::mem::offset_of!(input_dev, id)];
const _: [(); 40] = [(); core::mem::offset_of!(input_dev, evbit)];
const _: [(); 48] = [(); core::mem::offset_of!(input_dev, keybit)];
const _: [(); 536] = [(); core::mem::offset_of!(input_dev, dev)];

// kernel-abi | clang sizeof=8 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct input_id {
    pub bustype: u16, // offset=0
    pub vendor: u16, // offset=2
    pub product: u16, // offset=4
    pub version: u16, // offset=6
}
unsafe impl Sync for input_id {}
const _: [(); 8] = [(); core::mem::size_of::<input_id>()];
const _: [(); 2] = [(); core::mem::align_of::<input_id>()];
const _: [(); 0] = [(); core::mem::offset_of!(input_id, bustype)];
const _: [(); 2] = [(); core::mem::offset_of!(input_id, vendor)];
const _: [(); 4] = [(); core::mem::offset_of!(input_id, product)];
const _: [(); 6] = [(); core::mem::offset_of!(input_id, version)];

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
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct kobject {
    _pad_0: [u8; 64],
}
unsafe impl Sync for kobject {}
const _: [(); 64] = [(); core::mem::size_of::<kobject>()];
const _: [(); 8] = [(); core::mem::align_of::<kobject>()];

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

// kernel-abi | clang sizeof=112 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qts_vendor_callback_ops {
    pub suspend: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, // offset=0
    pub resume: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, // offset=8
    pub enable_touch_irq: Option<unsafe extern "C" fn(*mut core::ffi::c_void, bool) -> i32>, // offset=16
    pub irq_handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, // offset=24
    pub get_irq_num: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, // offset=32
    pub set_irq_num: Option<unsafe extern "C" fn(*mut core::ffi::c_void, i32) -> i32>, // offset=40
    pub pre_la_tui_enable: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, // offset=48
    pub post_la_tui_enable: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, // offset=56
    pub pre_la_tui_disable: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, // offset=64
    pub post_la_tui_disable: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, // offset=72
    pub pre_le_tui_enable: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, // offset=80
    pub post_le_tui_enable: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, // offset=88
    pub pre_le_tui_disable: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, // offset=96
    pub post_le_tui_disable: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, // offset=104
}
unsafe impl Sync for qts_vendor_callback_ops {}
const _: [(); 112] = [(); core::mem::size_of::<qts_vendor_callback_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<qts_vendor_callback_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(qts_vendor_callback_ops, suspend)];
const _: [(); 8] = [(); core::mem::offset_of!(qts_vendor_callback_ops, resume)];
const _: [(); 16] = [(); core::mem::offset_of!(qts_vendor_callback_ops, enable_touch_irq)];
const _: [(); 24] = [(); core::mem::offset_of!(qts_vendor_callback_ops, irq_handler)];
const _: [(); 32] = [(); core::mem::offset_of!(qts_vendor_callback_ops, get_irq_num)];
const _: [(); 40] = [(); core::mem::offset_of!(qts_vendor_callback_ops, set_irq_num)];
const _: [(); 48] = [(); core::mem::offset_of!(qts_vendor_callback_ops, pre_la_tui_enable)];
const _: [(); 56] = [(); core::mem::offset_of!(qts_vendor_callback_ops, post_la_tui_enable)];
const _: [(); 64] = [(); core::mem::offset_of!(qts_vendor_callback_ops, pre_la_tui_disable)];
const _: [(); 72] = [(); core::mem::offset_of!(qts_vendor_callback_ops, post_la_tui_disable)];
const _: [(); 80] = [(); core::mem::offset_of!(qts_vendor_callback_ops, pre_le_tui_enable)];
const _: [(); 88] = [(); core::mem::offset_of!(qts_vendor_callback_ops, post_le_tui_enable)];
const _: [(); 96] = [(); core::mem::offset_of!(qts_vendor_callback_ops, pre_le_tui_disable)];
const _: [(); 104] = [(); core::mem::offset_of!(qts_vendor_callback_ops, post_le_tui_disable)];

// kernel-abi | clang sizeof=168 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qts_vendor_data {
    pub client: *mut i2c_client, // offset=0
    pub spi: *mut spi_device, // offset=8
    pub vendor_data: *mut core::ffi::c_void, // offset=16
    pub notifier_cookie: *mut core::ffi::c_void, // offset=24
    pub qts_vendor_ops: qts_vendor_callback_ops, // offset=32
    pub client_type: u32, // offset=144
    pub bus_type: u32, // offset=148
    pub schedule_suspend: bool, // offset=152
    pub schedule_resume: bool, // offset=153
    _pad_0: [u8; 2],
    pub irq_gpio_flags: u32, // offset=156
    pub irq_gpio: u32, // offset=160
    pub reset_gpio: u32, // offset=164
}
unsafe impl Sync for qts_vendor_data {}
const _: [(); 168] = [(); core::mem::size_of::<qts_vendor_data>()];
const _: [(); 8] = [(); core::mem::align_of::<qts_vendor_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(qts_vendor_data, client)];
const _: [(); 8] = [(); core::mem::offset_of!(qts_vendor_data, spi)];
const _: [(); 16] = [(); core::mem::offset_of!(qts_vendor_data, vendor_data)];
const _: [(); 24] = [(); core::mem::offset_of!(qts_vendor_data, notifier_cookie)];
const _: [(); 32] = [(); core::mem::offset_of!(qts_vendor_data, qts_vendor_ops)];
const _: [(); 144] = [(); core::mem::offset_of!(qts_vendor_data, client_type)];
const _: [(); 148] = [(); core::mem::offset_of!(qts_vendor_data, bus_type)];
const _: [(); 152] = [(); core::mem::offset_of!(qts_vendor_data, schedule_suspend)];
const _: [(); 153] = [(); core::mem::offset_of!(qts_vendor_data, schedule_resume)];
const _: [(); 156] = [(); core::mem::offset_of!(qts_vendor_data, irq_gpio_flags)];
const _: [(); 160] = [(); core::mem::offset_of!(qts_vendor_data, irq_gpio)];
const _: [(); 164] = [(); core::mem::offset_of!(qts_vendor_data, reset_gpio)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct regulator { _opaque: [u8; 0] }
unsafe impl Sync for regulator {}

// kernel-abi | clang sizeof=1456 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct spi_controller {
    _pad_0: [u8; 868],
    pub flags: u16, // offset=868
    _pad_1: [u8; 586],
}
unsafe impl Sync for spi_controller {}
const _: [(); 1456] = [(); core::mem::size_of::<spi_controller>()];
const _: [(); 8] = [(); core::mem::align_of::<spi_controller>()];
const _: [(); 868] = [(); core::mem::offset_of!(spi_controller, flags)];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spi_delay {
    pub value: u16, // offset=0
    _pad_0: [u8; 2],
}
unsafe impl Sync for spi_delay {}
const _: [(); 4] = [(); core::mem::size_of::<spi_delay>()];
const _: [(); 2] = [(); core::mem::align_of::<spi_delay>()];
const _: [(); 0] = [(); core::mem::offset_of!(spi_delay, value)];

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
    _pad_1: [u8; 80],
    pub chip_select: [u8; 4], // offset=924
    _pad_2: [u8; 80],
}
unsafe impl Sync for spi_device {}
const _: [(); 1008] = [(); core::mem::size_of::<spi_device>()];
const _: [(); 8] = [(); core::mem::align_of::<spi_device>()];
const _: [(); 0] = [(); core::mem::offset_of!(spi_device, dev)];
const _: [(); 824] = [(); core::mem::offset_of!(spi_device, controller)];
const _: [(); 832] = [(); core::mem::offset_of!(spi_device, max_speed_hz)];
const _: [(); 836] = [(); core::mem::offset_of!(spi_device, bits_per_word)];
const _: [(); 840] = [(); core::mem::offset_of!(spi_device, mode)];
const _: [(); 924] = [(); core::mem::offset_of!(spi_device, chip_select)];

// kernel-abi | clang sizeof=184 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spi_driver {
    _pad_0: [u8; 8],
    pub probe: Option<unsafe extern "C" fn(*mut spi_device) -> i32>, // offset=8
    pub remove: Option<unsafe extern "C" fn(*mut spi_device)>, // offset=16
    _pad_1: [u8; 8],
    pub driver: device_driver, // offset=32
}
unsafe impl Sync for spi_driver {}
const _: [(); 184] = [(); core::mem::size_of::<spi_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<spi_driver>()];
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
    _pad_0: [u8; 56],
    pub delay: spi_delay, // offset=76
    _pad_1: [u8; 56],
}
unsafe impl Sync for spi_transfer {}
const _: [(); 136] = [(); core::mem::size_of::<spi_transfer>()];
const _: [(); 8] = [(); core::mem::align_of::<spi_transfer>()];
const _: [(); 0] = [(); core::mem::offset_of!(spi_transfer, tx_buf)];
const _: [(); 8] = [(); core::mem::offset_of!(spi_transfer, rx_buf)];
const _: [(); 16] = [(); core::mem::offset_of!(spi_transfer, len)];
const _: [(); 76] = [(); core::mem::offset_of!(spi_transfer, delay)];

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

