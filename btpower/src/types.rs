// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum FmdOperation
pub const ENABLE_FMD: u32 = 0 as u32;
pub const DISABLE_FMD: u32 = 1 as u32;
pub const UPDATE_SOC_VER: u32 = 2 as u32;

// enum SubSystem
pub const BLUETOOTH: u32 = 1 as u32;
pub const UWB: u32 = 2 as u32;

// enum UwbPrimaryReasonCode
pub const UWB_HOST_REASON_DEFAULT_NONE: u32 = 0 as u32;
pub const UWB_HOST_REASON_PERI_SOC_CRASHED: u32 = 1 as u32;
pub const UWB_HOST_REASON_PERI_SOC_CRASHED_DIAG_SSR: u32 = 2 as u32;
pub const UWB_HOST_REASON_INIT_FAILED: u32 = 3 as u32;
pub const UWB_HOST_REASON_CLOSE_RCVD_DURING_INIT: u32 = 4 as u32;
pub const UWB_HOST_REASON_ERROR_READING_DATA_FROM_Q2SPI: u32 = 5 as u32;
pub const UWB_HOST_REASON_WRITE_FAIL_SPCL_BUFF_CRASH_SOC: u32 = 6 as u32;
pub const UWB_HOST_REASON_RX_THREAD_STUCK: u32 = 7 as u32;
pub const UWB_HOST_REASON_SSR_CMD_TIMEDOUT: u32 = 8 as u32;
pub const UWB_HOST_REASON_SSR_INVALID_BYTES_RCVD: u32 = 10 as u32;
pub const UWB_HOST_REASON_SSR_RCVD_LARGE_PKT_FROM_SOC: u32 = 11 as u32;
pub const UWB_HOST_REASON_SSR_UNABLE_TO_WAKEUP_SOC: u32 = 12 as u32;
pub const UWB_HOST_REASON_CMD_TIMEDOUT_SOC_WAIT_TIMEOUT: u32 = 13 as u32;
pub const UWB_HOST_REASON_INV_BYTES_SOC_WAIT_TIMEOUT: u32 = 15 as u32;
pub const UWB_HOST_REASON_SOC_WAKEUP_FAILED_SOC_WAIT_TIMEOUT: u32 = 16 as u32;
pub const UWB_HOST_REASON_SOC_CRASHED_DIAG_SSR_SOC_WAIT_TIMEOUT: u32 = 17 as u32;
pub const UWB_HOST_REASON_NONE_SOC_WAIT_TIMEOUT: u32 = 18 as u32;
pub const UWB_HOST_REASON_SOC_DEINIT_STUCK: u32 = 19 as u32;
pub const UWB_HOST_REASON_SSR_INTERNAL_CMD_TIMEDOUT: u32 = 20 as u32;
pub const UWB_HOST_REASON_FAILED_TO_SEND_INTERNAL_CMD: u32 = 21 as u32;
pub const UWB_HOST_REASON_SSR_SLEEP_IND_NOT_RCVD: u32 = 22 as u32;
pub const UWB_HOST_REASON_UWB_SOC_CRASHED: u32 = 193 as u32;
pub const UWB_HOST_REASON_UWB_SOC_CRASHED_DIAG_SSR: u32 = 194 as u32;
pub const UWB_HOST_REASON_DIAG_LOG_API_STUCK: u32 = 57 as u32;
pub const UWB_HOST_REASON_PERI_CRASH_ON_OTHER_SS: u32 = 58 as u32;
pub const UWB_HOST_REASON_CRASH_EVT_INDUCED: u32 = 96 as u32;

// enum UwbSecondaryReasonCode
pub const UWB_SOC_REASON_DEFAULT: u32 = 0 as u32;
pub const UWB_SOC_REASON_TX_RX_INVALID_PKT: u32 = 64 as u32;
pub const UWB_SOC_REASON_TX_RX_INVALID_PKT_LENE: u32 = 65 as u32;
pub const UWB_SOC_REASON_TX_RX_OVERFLOW_BUFF: u32 = 66 as u32;
pub const UWB_SOC_REASON_UNKNOWN: u32 = 129 as u32;
pub const UWB_SOC_REASON_SW_REQUESTED: u32 = 130 as u32;
pub const UWB_SOC_REASON_STACK_OVERFLOW: u32 = 131 as u32;
pub const UWB_SOC_REASON_EXCEPTION: u32 = 132 as u32;
pub const UWB_SOC_REASON_ASSERT: u32 = 133 as u32;
pub const UWB_SOC_REASON_TRAP: u32 = 134 as u32;
pub const UWB_SOC_REASON_OS_FATAL: u32 = 135 as u32;
pub const UWB_SOC_REASON_HCI_RESET: u32 = 136 as u32;
pub const UWB_SOC_REASON_PATCH_RESET: u32 = 137 as u32;
pub const UWB_SOC_REASON_ABT: u32 = 138 as u32;
pub const UWB_SOC_REASON_RAMMASK: u32 = 139 as u32;
pub const UWB_SOC_REASON_PREBARK: u32 = 140 as u32;
pub const UWB_SOC_REASON_BUSERROR: u32 = 141 as u32;
pub const UWB_SOC_REASON_IO_FATAL: u32 = 142 as u32;
pub const UWB_SOC_REASON_SSR_CMD: u32 = 143 as u32;
pub const UWB_SOC_REASON_POWERON: u32 = 144 as u32;
pub const UWB_SOC_REASON_WATCHDOG: u32 = 145 as u32;
pub const UWB_SOC_REASON_RAMMASK_RGN1: u32 = 146 as u32;
pub const UWB_SOC_REASON_RAMMASK_RGN0: u32 = 147 as u32;
pub const UWB_SOC_REASON_Q6_WATCHDOG: u32 = 148 as u32;
pub const UWB_SOC_REASON_ZEALIS_RAM_MASK_RGN0: u32 = 149 as u32;
pub const UWB_SOC_REASON_ZEALIS_RAM_MASK_RGN1: u32 = 150 as u32;
pub const UWB_SOC_REASON_APSS_RESET: u32 = 151 as u32;
pub const UWB_SOC_REASON_TIME_RESET: u32 = 152 as u32;
pub const UWB_SOC_REASON_AUDIOSS_RESET: u32 = 153 as u32;
pub const UWB_SOC_REASON_HOST_WARMRESET: u32 = 154 as u32;
pub const UWB_SOC_REASON_HOST_NMI_INIT: u32 = 155 as u32;
pub const UWB_SOC_REASON_PANIC_FAULT: u32 = 156 as u32;
pub const UWB_SOC_REASON_EARLY_TRAP: u32 = 157 as u32;
pub const UWB_SOC_REASON_INSTR_ADDR_MISALGIN: u32 = 158 as u32;
pub const UWB_SOC_REASON_INSTR_ACCESS_FAULT: u32 = 159 as u32;
pub const UWB_SOC_REASON_ILLEGAL_INSTR: u32 = 160 as u32;
pub const UWB_SOC_REASON_BREAKPOINT_EXCEPTION: u32 = 161 as u32;
pub const UWB_SOC_REASON_LOAD_ADDR_MISALIGN: u32 = 162 as u32;
pub const UWB_SOC_REASON_LOAD_ACCESS_FAULT: u32 = 163 as u32;
pub const UWB_SOC_REASON_STORE_ADDR_MISALGN: u32 = 164 as u32;
pub const UWB_SOC_REASON_STORE_ACCESS_FAULT: u32 = 165 as u32;
pub const UWB_SOC_REASON_ECALL_UMODE: u32 = 166 as u32;
pub const UWB_SOC_REASON_ECALL_MMODE: u32 = 167 as u32;
pub const UWB_SOC_REASON_STACK_UNDERFLOW: u32 = 168 as u32;
pub const UWB_SOC_REASON_MACHINE_EXIT_INT: u32 = 169 as u32;
pub const UWB_SOC_REASON_PERF_MONITOR_OVERFLOW: u32 = 170 as u32;
pub const UWB_SOC_REASON_EXT_SUBSYS_RESET: u32 = 171 as u32;
pub const UWB_SOC_REASON_IPC_STALL: u32 = 172 as u32;
pub const UWB_SOC_REASON_PEER_CPU0_NMI: u32 = 173 as u32;
pub const UWB_SOC_REASON_PEER_CPU1_NMI: u32 = 174 as u32;
pub const UWB_SOC_REASON_PEER_CPU2_NMI: u32 = 175 as u32;
pub const UWB_SOC_REASON_TX_RX_INVALID_PKT_FATAL: u32 = 192 as u32;
pub const UWB_SOC_REASON_TX_RX_INVALID_LEN_FATAL: u32 = 193 as u32;
pub const UWB_SOC_REASON_TX_RX_OVERFLOW_FATAL: u32 = 194 as u32;
pub const UWB_SOC_REASON_INVALID_STACK: u32 = 240 as u32;
pub const UWB_SOC_REASON_INVALID_MCI_MSG_RCVD: u32 = 241 as u32;
pub const UWB_HOST_REASON_PERI_GETVER_SEND_STUCK: u32 = 24 as u32;
pub const UWB_HOST_REASON_PERI_GETVER_NO_RSP_RCVD: u32 = 25 as u32;
pub const UWB_HOST_REASON_PERI_PATCH_DNLD_STUCK: u32 = 27 as u32;
pub const UWB_HOST_REASON_PERI_GETBOARDID_CMD_STUCK: u32 = 28 as u32;
pub const UWB_HOST_REASON_PERI_NVM_DNLD_STUCK: u32 = 29 as u32;
pub const UWB_HOST_REASON_PERI_RESET_STUCK: u32 = 30 as u32;
pub const UWB_HOST_REASON_PERI_GETBLDINFO_CMD_STUCK: u32 = 31 as u32;
pub const UWB_HOST_REASON_PERI_ENHLOG_CMD_STUCK: u32 = 33 as u32;
pub const UWB_HOST_REASON_DIAGINIT_STUCK: u32 = 34 as u32;
pub const UWB_HOST_REASON_DIAGDEINIT_STUCK: u32 = 35 as u32;
pub const UWB_HOST_REASON_SECURE_BRIDGE_CMD_STUCK: u32 = 38 as u32;
pub const UWB_HOST_REASON_FAILED_TO_SEND_CMD: u32 = 39 as u32;
pub const UWB_HOST_REASON_PERI_RESET_CC_NOT_RCVD: u32 = 40 as u32;
pub const UWB_HOST_REASON_HCI_PRE_SHUTDOWN_CC_NOT_RCVD: u32 = 41 as u32;
pub const UWB_HOST_REASON_FAILED_TO_RECEIVE_SLEEP_IND: u32 = 43 as u32;
pub const UWB_HOST_REASON_POWER_ON_REGS_STUCK: u32 = 44 as u32;
pub const UWB_HOST_REASON_RX_THREAD_START_STUCK: u32 = 45 as u32;
pub const UWB_HOST_REASON_GET_LOCALADDR_STUCK: u32 = 46 as u32;
pub const UWB_HOST_REASON_OTP_INFO_GET_CMD_STUCK: u32 = 47 as u32;
pub const UWB_HOST_REASON_FILE_SYSTEM_CALL_STUCK: u32 = 48 as u32;
pub const UWB_HOST_REASON_PROPERTY_GET_STUCK: u32 = 49 as u32;
pub const UWB_HOST_REASON_PROPERTY_SET_STUCK: u32 = 50 as u32;
pub const UWB_HOST_REASON_PERI_RAM_PATCH_READ_STUCK: u32 = 51 as u32;
pub const UWB_HOST_REASON_PERI_NVM_PATCH_READ_STUCK: u32 = 52 as u32;
pub const UWB_HOST_REASON_POWER_IOCTL_STUCK: u32 = 54 as u32;
pub const UWB_HOST_REASON_PERI_PATCH_CONFIG_CMD_STUCK: u32 = 55 as u32;
pub const UWB_HOST_REASON_PERI_PATCH_CONFIG_FAILED: u32 = 56 as u32;
pub const UWB_HOST_REASON_UWB_GETVER_SEND_STUCK: u32 = 57 as u32;
pub const UWB_HOST_REASON_UWB_GETVER_NO_RSP_RCVD: u32 = 58 as u32;
pub const UWB_HOST_REASON_SOC_NAME_UNKOWN: u32 = 59 as u32;
pub const UWB_HOST_REASON_PERI_GETVER_CMD_FAILED: u32 = 60 as u32;
pub const UWB_HOST_REASON_BAUDRATE_CHANGE_FAILED: u32 = 61 as u32;
pub const UWB_HOST_REASON_PERI_TLV_DOWNLOAD_FAILED: u32 = 62 as u32;
pub const UWB_HOST_REASON_PERI_GETBLDINFO_CMD_FAILED: u32 = 63 as u32;
pub const UWB_HOST_REASON_PERI_RESET_CMD_FAILED: u32 = 64 as u32;
pub const UWB_HOST_REASON_MEMORY_ALLOCATION_FAILED: u32 = 66 as u32;
pub const UWB_HOST_REASON_READ_THREAD_START_FAILED: u32 = 67 as u32;
pub const UWB_HOST_REASON_HW_FLOW_ON_FAILED: u32 = 68 as u32;
pub const UWB_HOST_REASON_PERI_NVM_FILE_NOT_FOUND: u32 = 69 as u32;
pub const UWB_HOST_REASON_UWB_RAM_PATCH_READ_STUCK: u32 = 72 as u32;
pub const UWB_HOST_REASON_UWB_NVM_PATCH_READ_STUCK: u32 = 73 as u32;
pub const UWB_HOST_REASON_UWB_NVM_FILE_NOT_FOUND: u32 = 74 as u32;
pub const UWB_HOST_REASON_UWB_GETBLDINFO_CMD_FAILED: u32 = 75 as u32;
pub const UWB_HOST_REASON_UWB_PATCH_DNLD_STUCK: u32 = 76 as u32;
pub const UWB_HOST_REASON_UWB_NVM_DNLD_STUCK: u32 = 77 as u32;
pub const UWB_HOST_REASON_UWB_GETBLDINFO_CMD_STUCK: u32 = 78 as u32;
pub const UWB_HOST_REASON_PERI_ACTIVATE_CMD_STUCK: u32 = 79 as u32;
pub const UWB_HOST_REASON_PERI_ARBITRATION_CMD_STUCK: u32 = 80 as u32;
pub const UWB_HOST_REASON_PERI_ARBITRATION_NTF_STUCK: u32 = 81 as u32;
pub const UWB_HOST_REASON_INITIALIZATION_FAILED: u32 = 82 as u32;
pub const UWB_HOST_REASON_UWB_RESET_CC_NOT_RCVD: u32 = 83 as u32;
pub const UWB_HOST_REASON_UWB_ACTIVATE_CC_NOT_RCVD: u32 = 84 as u32;
pub const UWB_HOST_REASON_TME_ACTIVATE_CC_NOT_RCVD: u32 = 85 as u32;
pub const UWB_HOST_REASON_Q2SPI_INIT_STUCK: u32 = 86 as u32;
pub const UWB_HOST_REASON_Q2SPI_INIT_FAILED: u32 = 87 as u32;
pub const UWB_HOST_REASON_UWB_TLV_DOWNLOAD_FAILED: u32 = 88 as u32;
pub const UWB_HOST_REASON_UWB_ENHLOG_CMD_STUCK: u32 = 89 as u32;
pub const UWB_HOST_REASON_UWB_GETVER_CMD_FAILED: u32 = 90 as u32;
pub const UWB_HOST_REASON_UWB_PATCH_CONFIG_CMD_STUCK: u32 = 91 as u32;
pub const UWB_HOST_REASON_UWB_PATCH_CONFIG_CMD_FAILED: u32 = 92 as u32;
pub const UWB_HOST_REASON_UWB_RESET_STUCK: u32 = 93 as u32;
pub const UWB_HOST_REASON_PERI_ACTIVATE_NTF_STUCK: u32 = 94 as u32;
pub const UWB_HOST_REASON_UWB_CORE_RESET_CMD_FAILED: u32 = 95 as u32;
pub const UWB_HOST_REASON_TME_ARBITRATION_CMD_STUCK: u32 = 96 as u32;
pub const UWB_HOST_REASON_TME_ARBITRATION_NTF_STUCK: u32 = 97 as u32;
pub const UWB_HOST_REASON_TME_GETVER_SEND_STUCK: u32 = 98 as u32;
pub const UWB_HOST_REASON_TME_GETVER_NO_RSP_RCVD: u32 = 99 as u32;
pub const UWB_HOST_REASON_TME_GETVER_CMD_FAILED: u32 = 100 as u32;
pub const UWB_HOST_REASON_TME_PATCH_DNLD_STUCK: u32 = 101 as u32;
pub const UWB_HOST_REASON_TME_RESET_STUCK: u32 = 102 as u32;
pub const UWB_HOST_REASON_TME_GETBLDINFO_CMD_STUCK: u32 = 103 as u32;
pub const UWB_HOST_REASON_TME_GETBLDINFO_CMD_FAILED: u32 = 104 as u32;
pub const UWB_HOST_REASON_TME_RAM_PATCH_READ_STUCK: u32 = 105 as u32;
pub const Q2SPI_REASON_DEFAULT: u32 = 255 as u32;

// enum btpower_tcs_seq
pub const BTPOWER_TCS_UP_SEQ: u32 = 0 as u32;
pub const BTPOWER_TCS_DOWN_SEQ: u32 = 1 as u32;
pub const BTPOWER_TCS_ALL_SEQ: u32 = 2 as u32;

// enum btpower_vreg_param
pub const BTPOWER_VREG_VOLTAGE: u32 = 0 as u32;
pub const BTPOWER_VREG_MODE: u32 = 1 as u32;
pub const BTPOWER_VREG_ENABLE: u32 = 2 as u32;

// enum grant_return_values
pub const ACCESS_GRANTED: i32 = 0 as i32;
pub const ACCESS_DENIED: i32 = 1 as i32;
pub const ACCESS_RELEASED: i32 = 2 as i32;
pub const ACCESS_DISALLOWED: i32 = -1 as i32;

// enum grant_states
pub const NO_GRANT_FOR_ANY_SS: u32 = 0 as u32;
pub const NO_OTHER_CLIENT_WAITING_FOR_GRANT: u32 = 1 as u32;
pub const BT_HAS_GRANT: u32 = 2 as u32;
pub const UWB_HAS_GRANT: u32 = 3 as u32;
pub const BT_WAITING_FOR_GRANT: u32 = 4 as u32;
pub const UWB_WAITING_FOR_GRANT: u32 = 5 as u32;

// enum plt_pwr_state
pub const POWER_ON_BT: u32 = 0 as u32;
pub const POWER_OFF_BT: u32 = 1 as u32;
pub const POWER_ON_UWB: u32 = 2 as u32;
pub const POWER_OFF_UWB: u32 = 3 as u32;
pub const POWER_ON_BT_RETENION: u32 = 4 as u32;
pub const POWER_ON_UWB_RETENION: u32 = 5 as u32;
pub const BT_ACCESS_REQ: u32 = 6 as u32;
pub const UWB_ACCESS_REQ: u32 = 7 as u32;
pub const BT_RELEASE_ACCESS: u32 = 8 as u32;
pub const UWB_RELEASE_ACCESS: u32 = 9 as u32;
pub const BT_MAX_PWR_STATE: u32 = 10 as u32;

// enum power_src_pos
pub const BT_RESET_GPIO: u32 = 0 as u32;
pub const BT_SW_CTRL_GPIO: u32 = 1 as u32;
pub const BT_VDD_AON_LDO: u32 = 2 as u32;
pub const BT_VDD_DIG_LDO: u32 = 3 as u32;
pub const BT_VDD_RFA1_LDO: u32 = 4 as u32;
pub const BT_VDD_RFA2_LDO: u32 = 5 as u32;
pub const BT_VDD_ASD_LDO: u32 = 6 as u32;
pub const BT_VDD_XTAL_LDO: u32 = 7 as u32;
pub const BT_VDD_PA_LDO: u32 = 8 as u32;
pub const BT_VDD_CORE_LDO: u32 = 9 as u32;
pub const BT_VDD_IO_LDO: u32 = 10 as u32;
pub const BT_VDD_LDO: u32 = 11 as u32;
pub const BT_VDD_RFA_0p8: u32 = 12 as u32;
pub const BT_VDD_RFACMN: u32 = 13 as u32;
pub const BT_VDD_ANT_LDO: u32 = 14 as u32;
pub const BT_VDD_WLAN_AON_LDO: u32 = 15 as u32;
pub const BT_RESET_GPIO_CURRENT: u32 = 16 as u32;
pub const BT_SW_CTRL_GPIO_CURRENT: u32 = 17 as u32;
pub const BT_VDD_AON_LDO_CURRENT: u32 = 18 as u32;
pub const BT_VDD_DIG_LDO_CURRENT: u32 = 19 as u32;
pub const BT_VDD_RFA1_LDO_CURRENT: u32 = 20 as u32;
pub const BT_VDD_RFA2_LDO_CURRENT: u32 = 21 as u32;
pub const BT_VDD_ASD_LDO_CURRENT: u32 = 22 as u32;
pub const BT_VDD_XTAL_LDO_CURRENT: u32 = 23 as u32;
pub const BT_VDD_PA_LDO_CURRENT: u32 = 24 as u32;
pub const BT_VDD_CORE_LDO_CURRENT: u32 = 25 as u32;
pub const BT_VDD_IO_LDO_CURRENT: u32 = 26 as u32;
pub const BT_VDD_LDO_CURRENT: u32 = 27 as u32;
pub const BT_VDD_RFA_0p8_CURRENT: u32 = 28 as u32;
pub const BT_VDD_RFACMN_CURRENT: u32 = 29 as u32;
pub const BT_VDD_IPA_2p2: u32 = 30 as u32;
pub const BT_VDD_IPA_2p2_CURRENT: u32 = 31 as u32;
pub const BT_VDD_ANT_LDO_CURRENT: u32 = 32 as u32;
pub const BT_VDD_WLAN_AON_LDO_CURRENT: u32 = 33 as u32;
pub const BT_VDD_SMPS: u32 = 34 as u32;
pub const BT_VDD_SMPS_CURRENT: u32 = 35 as u32;
pub const BT_POWER_SRC_SIZE: u32 = 36 as u32;

// enum power_states
pub const IDLE: u32 = 0 as u32;
pub const BT_ON: u32 = 1 as u32;
pub const UWB_ON: u32 = 2 as u32;
pub const ALL_CLIENTS_ON: u32 = 3 as u32;

// enum retention_states
pub const RETENTION_IDLE: u32 = 0 as u32;
pub const BT_IN_RETENTION: u32 = 1 as u32;
pub const BT_OUT_OF_RETENTION: u32 = 2 as u32;
pub const UWB_IN_RETENTION: u32 = 3 as u32;
pub const UWB_OUT_OF_RETENTION: u32 = 4 as u32;
pub const BOTH_CLIENTS_IN_RETENTION: u32 = 5 as u32;

// enum rfkill_type
pub const RFKILL_TYPE_ALL: u32 = 0 as u32;
pub const RFKILL_TYPE_WLAN: u32 = 1 as u32;
pub const RFKILL_TYPE_BLUETOOTH: u32 = 2 as u32;
pub const RFKILL_TYPE_UWB: u32 = 3 as u32;
pub const RFKILL_TYPE_WIMAX: u32 = 4 as u32;
pub const RFKILL_TYPE_WWAN: u32 = 5 as u32;
pub const RFKILL_TYPE_GPS: u32 = 6 as u32;
pub const RFKILL_TYPE_FM: u32 = 7 as u32;
pub const RFKILL_TYPE_NFC: u32 = 8 as u32;
pub const NUM_RFKILL_TYPES: u32 = 9 as u32;

// enum ssr_states
pub const SUB_STATE_IDLE: u32 = 0 as u32;
pub const SSR_ON_BT: u32 = 1 as u32;
pub const BT_SSR_COMPLETED: u32 = 2 as u32;
pub const SSR_ON_UWB: u32 = 3 as u32;
pub const UWB_SSR_COMPLETED: u32 = 4 as u32;
pub const REG_BT_PID: u32 = 5 as u32;
pub const REG_UWB_PID: u32 = 6 as u32;

// module-local | clang sizeof=150 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct Crash_struct {
    pub PrimaryReason: [u8; 50], // offset=0
    pub SecondaryReason: [u8; 100], // offset=50
}
unsafe impl Sync for Crash_struct {}
const _: [(); 150] = [(); core::mem::size_of::<Crash_struct>()];
const _: [(); 1] = [(); core::mem::align_of::<Crash_struct>()];
const _: [(); 0] = [(); core::mem::offset_of!(Crash_struct, PrimaryReason)];
const _: [(); 50] = [(); core::mem::offset_of!(Crash_struct, SecondaryReason)];

// kernel-abi | clang sizeof=104 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct UwbPrimaryReasonMap {
    pub reason: u32, // offset=0
    pub reasonstr: [u8; 100], // offset=4
}
unsafe impl Sync for UwbPrimaryReasonMap {}
const _: [(); 104] = [(); core::mem::size_of::<UwbPrimaryReasonMap>()];
const _: [(); 4] = [(); core::mem::align_of::<UwbPrimaryReasonMap>()];
const _: [(); 0] = [(); core::mem::offset_of!(UwbPrimaryReasonMap, reason)];
const _: [(); 4] = [(); core::mem::offset_of!(UwbPrimaryReasonMap, reasonstr)];

// kernel-abi | clang sizeof=56 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct UwbSecondaryReasonMap {
    pub reason: u32, // offset=0
    pub reasonstr: [u8; 50], // offset=4
    _pad_0: [u8; 2],
}
unsafe impl Sync for UwbSecondaryReasonMap {}
const _: [(); 56] = [(); core::mem::size_of::<UwbSecondaryReasonMap>()];
const _: [(); 4] = [(); core::mem::align_of::<UwbSecondaryReasonMap>()];
const _: [(); 0] = [(); core::mem::offset_of!(UwbSecondaryReasonMap, reason)];
const _: [(); 4] = [(); core::mem::offset_of!(UwbSecondaryReasonMap, reasonstr)];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_033348800172 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_033348800172 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_033348800172>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_033348800172>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_03334890aa7c {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_03334890aa7c {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_03334890aa7c>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_03334890aa7c>()];

// module-local | clang sizeof=432 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_0914d32bcbf8 {
    pub platform_state: [i32; 36], // offset=0
    pub bt_state: [i32; 36], // offset=144
    pub uwb_state: [i32; 36], // offset=288
}
unsafe impl Sync for __anon_rec_0914d32bcbf8 {}
const _: [(); 432] = [(); core::mem::size_of::<__anon_rec_0914d32bcbf8>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_0914d32bcbf8>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_0914d32bcbf8, platform_state)];
const _: [(); 144] = [(); core::mem::offset_of!(__anon_rec_0914d32bcbf8, bt_state)];
const _: [(); 288] = [(); core::mem::offset_of!(__anon_rec_0914d32bcbf8, uwb_state)];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_2c334db6564b {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_2c334db6564b {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_2c334db6564b>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_2c334db6564b>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_2c334dbe27f9 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_2c334dbe27f9 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_2c334dbe27f9>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_2c334dbe27f9>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_41338d3304ef {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_41338d3304ef {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_41338d3304ef>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_41338d3304ef>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_44a50fb0e642 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_44a50fb0e642 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_44a50fb0e642>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_44a50fb0e642>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_553351849b52 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_553351849b52 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_553351849b52>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_553351849b52>()];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_6803a31fc95e {
    _pad_0: [u8; 8],
    pub _sigval: sigval, // offset=8
}
unsafe impl Sync for __anon_rec_6803a31fc95e {}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_6803a31fc95e>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_6803a31fc95e>()];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_6803a31fc95e, _sigval)];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_6a3392544510 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_6a3392544510 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_6a3392544510>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_6a3392544510>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_7e3356b6847d {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_7e3356b6847d {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_7e3356b6847d>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_7e3356b6847d>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_7e3356d36ae3 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_7e3356d36ae3 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_7e3356d36ae3>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_7e3356d36ae3>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_a7335c14f76a {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_a7335c14f76a {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_a7335c14f76a>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_a7335c14f76a>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_a7335c196318 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_a7335c196318 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_a7335c196318>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_a7335c196318>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d033614b4c43 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d033614b4c43 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d033614b4c43>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d033614b4c43>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_e0192d7592f3 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_e0192d7592f3 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_e0192d7592f3>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_e0192d7592f3>()];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __sifields {
    pub _rt: __anon_rec_6803a31fc95e,
    pub _kforge_size_pad: [u8; 32],
}
unsafe impl Sync for __sifields {}
const _: [(); 32] = [(); core::mem::size_of::<__sifields>()];
const _: [(); 8] = [(); core::mem::align_of::<__sifields>()];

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

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct bt_power_clk_data {
    pub clk: *mut clk, // offset=0
    pub name: *const u8, // offset=8
    pub is_enabled: bool, // offset=16
    _pad_0: [u8; 7],
}
unsafe impl Sync for bt_power_clk_data {}
const _: [(); 24] = [(); core::mem::size_of::<bt_power_clk_data>()];
const _: [(); 8] = [(); core::mem::align_of::<bt_power_clk_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(bt_power_clk_data, clk)];
const _: [(); 8] = [(); core::mem::offset_of!(bt_power_clk_data, name)];
const _: [(); 16] = [(); core::mem::offset_of!(bt_power_clk_data, is_enabled)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct btpower_state_machine {
    pub state_machine_lock: mutex, // offset=0
    pub power_state: u32, // offset=24
    pub retention_mode: u32, // offset=28
    pub grant_state: u32, // offset=32
    pub grant_pending: u32, // offset=36
}
unsafe impl Sync for btpower_state_machine {}
const _: [(); 40] = [(); core::mem::size_of::<btpower_state_machine>()];
const _: [(); 8] = [(); core::mem::align_of::<btpower_state_machine>()];
const _: [(); 0] = [(); core::mem::offset_of!(btpower_state_machine, state_machine_lock)];
const _: [(); 24] = [(); core::mem::offset_of!(btpower_state_machine, power_state)];
const _: [(); 28] = [(); core::mem::offset_of!(btpower_state_machine, retention_mode)];
const _: [(); 32] = [(); core::mem::offset_of!(btpower_state_machine, grant_state)];
const _: [(); 36] = [(); core::mem::offset_of!(btpower_state_machine, grant_pending)];

// kernel-abi | clang sizeof=96 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct class {
    _pad_0: [u8; 96],
}
unsafe impl Sync for class {}
const _: [(); 96] = [(); core::mem::size_of::<class>()];
const _: [(); 8] = [(); core::mem::align_of::<class>()];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct clk { _opaque: [u8; 0] }
unsafe impl Sync for clk {}

// kernel-abi | clang sizeof=824 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device {
    _pad_0: [u8; 112],
    pub platform_data: *mut core::ffi::c_void, // offset=112
    _pad_1: [u8; 592],
    pub of_node: *mut device_node, // offset=712
    _pad_2: [u8; 104],
}
unsafe impl Sync for device {}
const _: [(); 824] = [(); core::mem::size_of::<device>()];
const _: [(); 8] = [(); core::mem::align_of::<device>()];
const _: [(); 112] = [(); core::mem::offset_of!(device, platform_data)];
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
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device_node {
    pub name: *const u8, // offset=0
    _pad_0: [u8; 200],
}
unsafe impl Sync for device_node {}
const _: [(); 208] = [(); core::mem::size_of::<device_node>()];
const _: [(); 8] = [(); core::mem::align_of::<device_node>()];
const _: [(); 0] = [(); core::mem::offset_of!(device_node, name)];

// kernel-abi | clang sizeof=176 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct file {
    _pad_0: [u8; 176],
}
unsafe impl Sync for file {}
const _: [(); 176] = [(); core::mem::size_of::<file>()];
const _: [(); 8] = [(); core::mem::align_of::<file>()];

// kernel-abi | clang sizeof=280 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct file_operations {
    _pad_0: [u8; 80],
    pub unlocked_ioctl: Option<unsafe extern "C" fn(*mut file, u32, u64) -> i64>, // offset=80
    pub compat_ioctl: Option<unsafe extern "C" fn(*mut file, u32, u64) -> i64>, // offset=88
    _pad_1: [u8; 184],
}
unsafe impl Sync for file_operations {}
const _: [(); 280] = [(); core::mem::size_of::<file_operations>()];
const _: [(); 8] = [(); core::mem::align_of::<file_operations>()];
const _: [(); 80] = [(); core::mem::offset_of!(file_operations, unlocked_ioctl)];
const _: [(); 88] = [(); core::mem::offset_of!(file_operations, compat_ioctl)];

// kernel-abi | clang sizeof=6 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fmdOperationStruct {
    pub fmdOperation: u8, // offset=0
    pub socFwVer: u8, // offset=1
    pub rebootStatus: i16, // offset=2
    pub fmdCycles: i16, // offset=4
}
unsafe impl Sync for fmdOperationStruct {}
const _: [(); 6] = [(); core::mem::size_of::<fmdOperationStruct>()];
const _: [(); 2] = [(); core::mem::align_of::<fmdOperationStruct>()];
const _: [(); 0] = [(); core::mem::offset_of!(fmdOperationStruct, fmdOperation)];
const _: [(); 1] = [(); core::mem::offset_of!(fmdOperationStruct, socFwVer)];
const _: [(); 2] = [(); core::mem::offset_of!(fmdOperationStruct, rebootStatus)];
const _: [(); 4] = [(); core::mem::offset_of!(fmdOperationStruct, fmdCycles)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kernel_siginfo {
    pub si_signo: i32, // offset=0
    _pad_0: [u8; 4],
    pub si_code: i32, // offset=8
    _pad_1: [u8; 4],
    pub _sifields: __sifields, // offset=16
}
unsafe impl Sync for kernel_siginfo {}
const _: [(); 48] = [(); core::mem::size_of::<kernel_siginfo>()];
const _: [(); 8] = [(); core::mem::align_of::<kernel_siginfo>()];
const _: [(); 0] = [(); core::mem::offset_of!(kernel_siginfo, si_signo)];
const _: [(); 8] = [(); core::mem::offset_of!(kernel_siginfo, si_code)];
const _: [(); 16] = [(); core::mem::offset_of!(kernel_siginfo, _sifields)];

// kernel-abi | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kmalloc_token_t {
    _empty: [u8; 0],
}
unsafe impl Sync for kmalloc_token_t {}
const _: [(); 0] = [(); core::mem::size_of::<kmalloc_token_t>()];
const _: [(); 1] = [(); core::mem::align_of::<kmalloc_token_t>()];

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

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct log_index {
    pub init: i32, // offset=0
    pub crash: i32, // offset=4
}
unsafe impl Sync for log_index {}
const _: [(); 8] = [(); core::mem::size_of::<log_index>()];
const _: [(); 4] = [(); core::mem::align_of::<log_index>()];
const _: [(); 0] = [(); core::mem::offset_of!(log_index, init)];
const _: [(); 4] = [(); core::mem::offset_of!(log_index, crash)];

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

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nvmem_cell { _opaque: [u8; 0] }
unsafe impl Sync for nvmem_cell {}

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

// kernel-abi | clang sizeof=760 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct platform_pwr_data {
    pub pdev: *mut platform_device, // offset=0
    pub bt_gpio_sys_rst: i32, // offset=8
    pub wl_gpio_sys_rst: i32, // offset=12
    pub bt_gpio_sw_ctrl: i32, // offset=16
    pub bt_gpio_fmd_clk_ctrl: i32, // offset=20
    pub bt_gpio_debug: i32, // offset=24
    _pad_0: [u8; 4],
    pub bt_gpio_resetb: i32, // offset=32
    pub sw_cntrl_gpio: i32, // offset=36
    pub xo_gpio_clk: i32, // offset=40
    _pad_1: [u8; 4],
    pub slim_dev: *mut device, // offset=48
    pub bt_vregs: *mut vreg_data, // offset=56
    pub uwb_vregs: *mut vreg_data, // offset=64
    pub wlan_vregs: *mut vreg_data, // offset=72
    pub platform_vregs: *mut vreg_data, // offset=80
    pub bt_chip_clk: *mut bt_power_clk_data, // offset=88
    pub power_setup: Option<unsafe extern "C" fn(i32, i32) -> i32>, // offset=96
    pub compatible: [u8; 32], // offset=104
    pub bt_num_vregs: i32, // offset=136
    pub uwb_num_vregs: i32, // offset=140
    pub platform_num_vregs: i32, // offset=144
    _pad_2: [u8; 4],
    pub qmp: *mut qmp, // offset=152
    _pad_3: [u8; 8],
    pub vreg_ipa: *const u8, // offset=168
    pub is_ganges_dt: bool, // offset=176
    _pad_4: [u8; 3],
    pub pdc_init_table_len: i32, // offset=180
    pub pdc_init_table: *mut *const u8, // offset=184
    _pad_5: [u8; 8],
    pub bt_sec_hw_disable: i32, // offset=200
    _pad_6: [u8; 4],
    pub reftask_bt: *mut task_struct, // offset=208
    pub reftask_uwb: *mut task_struct, // offset=216
    pub btpower_state: btpower_state_machine, // offset=224
    pub sub_state: u32, // offset=264
    pub wrkq_signal_state: u32, // offset=268
    pub workq: *mut workqueue_struct, // offset=272
    pub bt_of_node: *mut device_node, // offset=280
    pub uwb_of_node: *mut device_node, // offset=288
    pub bt_wq: work_struct, // offset=296
    pub uwb_wq: work_struct, // offset=328
    pub rsp_wait_q: [wait_queue_head; 10], // offset=360
    pub wait_status: [i32; 10], // offset=600
    pub wq_pwr_voting: work_struct, // offset=640
    pub rxq: sk_buff_head, // offset=672
    pub pwr_mtx: mutex, // offset=696
    pub is_fmd_mode_enable: bool, // offset=720
    _pad_7: [u8; 7],
    pub nvmem_cell_fmd_set: *mut nvmem_cell, // offset=728
    pub nvmem_cell_fmd_chg_pon: *mut nvmem_cell, // offset=736
    pub nvmem_cell_fmd_cnt2_stop: *mut nvmem_cell, // offset=744
    _pad_8: [u8; 8],
}
unsafe impl Sync for platform_pwr_data {}
const _: [(); 760] = [(); core::mem::size_of::<platform_pwr_data>()];
const _: [(); 8] = [(); core::mem::align_of::<platform_pwr_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(platform_pwr_data, pdev)];
const _: [(); 8] = [(); core::mem::offset_of!(platform_pwr_data, bt_gpio_sys_rst)];
const _: [(); 12] = [(); core::mem::offset_of!(platform_pwr_data, wl_gpio_sys_rst)];
const _: [(); 16] = [(); core::mem::offset_of!(platform_pwr_data, bt_gpio_sw_ctrl)];
const _: [(); 20] = [(); core::mem::offset_of!(platform_pwr_data, bt_gpio_fmd_clk_ctrl)];
const _: [(); 24] = [(); core::mem::offset_of!(platform_pwr_data, bt_gpio_debug)];
const _: [(); 32] = [(); core::mem::offset_of!(platform_pwr_data, bt_gpio_resetb)];
const _: [(); 36] = [(); core::mem::offset_of!(platform_pwr_data, sw_cntrl_gpio)];
const _: [(); 40] = [(); core::mem::offset_of!(platform_pwr_data, xo_gpio_clk)];
const _: [(); 48] = [(); core::mem::offset_of!(platform_pwr_data, slim_dev)];
const _: [(); 56] = [(); core::mem::offset_of!(platform_pwr_data, bt_vregs)];
const _: [(); 64] = [(); core::mem::offset_of!(platform_pwr_data, uwb_vregs)];
const _: [(); 72] = [(); core::mem::offset_of!(platform_pwr_data, wlan_vregs)];
const _: [(); 80] = [(); core::mem::offset_of!(platform_pwr_data, platform_vregs)];
const _: [(); 88] = [(); core::mem::offset_of!(platform_pwr_data, bt_chip_clk)];
const _: [(); 96] = [(); core::mem::offset_of!(platform_pwr_data, power_setup)];
const _: [(); 104] = [(); core::mem::offset_of!(platform_pwr_data, compatible)];
const _: [(); 136] = [(); core::mem::offset_of!(platform_pwr_data, bt_num_vregs)];
const _: [(); 140] = [(); core::mem::offset_of!(platform_pwr_data, uwb_num_vregs)];
const _: [(); 144] = [(); core::mem::offset_of!(platform_pwr_data, platform_num_vregs)];
const _: [(); 152] = [(); core::mem::offset_of!(platform_pwr_data, qmp)];
const _: [(); 168] = [(); core::mem::offset_of!(platform_pwr_data, vreg_ipa)];
const _: [(); 176] = [(); core::mem::offset_of!(platform_pwr_data, is_ganges_dt)];
const _: [(); 180] = [(); core::mem::offset_of!(platform_pwr_data, pdc_init_table_len)];
const _: [(); 184] = [(); core::mem::offset_of!(platform_pwr_data, pdc_init_table)];
const _: [(); 200] = [(); core::mem::offset_of!(platform_pwr_data, bt_sec_hw_disable)];
const _: [(); 208] = [(); core::mem::offset_of!(platform_pwr_data, reftask_bt)];
const _: [(); 216] = [(); core::mem::offset_of!(platform_pwr_data, reftask_uwb)];
const _: [(); 224] = [(); core::mem::offset_of!(platform_pwr_data, btpower_state)];
const _: [(); 264] = [(); core::mem::offset_of!(platform_pwr_data, sub_state)];
const _: [(); 268] = [(); core::mem::offset_of!(platform_pwr_data, wrkq_signal_state)];
const _: [(); 272] = [(); core::mem::offset_of!(platform_pwr_data, workq)];
const _: [(); 280] = [(); core::mem::offset_of!(platform_pwr_data, bt_of_node)];
const _: [(); 288] = [(); core::mem::offset_of!(platform_pwr_data, uwb_of_node)];
const _: [(); 296] = [(); core::mem::offset_of!(platform_pwr_data, bt_wq)];
const _: [(); 328] = [(); core::mem::offset_of!(platform_pwr_data, uwb_wq)];
const _: [(); 360] = [(); core::mem::offset_of!(platform_pwr_data, rsp_wait_q)];
const _: [(); 600] = [(); core::mem::offset_of!(platform_pwr_data, wait_status)];
const _: [(); 640] = [(); core::mem::offset_of!(platform_pwr_data, wq_pwr_voting)];
const _: [(); 672] = [(); core::mem::offset_of!(platform_pwr_data, rxq)];
const _: [(); 696] = [(); core::mem::offset_of!(platform_pwr_data, pwr_mtx)];
const _: [(); 720] = [(); core::mem::offset_of!(platform_pwr_data, is_fmd_mode_enable)];
const _: [(); 728] = [(); core::mem::offset_of!(platform_pwr_data, nvmem_cell_fmd_set)];
const _: [(); 736] = [(); core::mem::offset_of!(platform_pwr_data, nvmem_cell_fmd_chg_pon)];
const _: [(); 744] = [(); core::mem::offset_of!(platform_pwr_data, nvmem_cell_fmd_cnt2_stop)];

// kernel-abi | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pwr_data {
    pub compatible: [u8; 32], // offset=0
    pub bt_vregs: *mut vreg_data, // offset=32
    pub bt_num_vregs: i32, // offset=40
    _pad_0: [u8; 4],
    pub uwb_vregs: *mut vreg_data, // offset=48
    pub uwb_num_vregs: i32, // offset=56
    _pad_1: [u8; 4],
    pub platform_vregs: *mut vreg_data, // offset=64
    pub platform_num_vregs: i32, // offset=72
    _pad_2: [u8; 4],
}
unsafe impl Sync for pwr_data {}
const _: [(); 80] = [(); core::mem::size_of::<pwr_data>()];
const _: [(); 8] = [(); core::mem::align_of::<pwr_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(pwr_data, compatible)];
const _: [(); 32] = [(); core::mem::offset_of!(pwr_data, bt_vregs)];
const _: [(); 40] = [(); core::mem::offset_of!(pwr_data, bt_num_vregs)];
const _: [(); 48] = [(); core::mem::offset_of!(pwr_data, uwb_vregs)];
const _: [(); 56] = [(); core::mem::offset_of!(pwr_data, uwb_num_vregs)];
const _: [(); 64] = [(); core::mem::offset_of!(pwr_data, platform_vregs)];
const _: [(); 72] = [(); core::mem::offset_of!(pwr_data, platform_num_vregs)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qmp { _opaque: [u8; 0] }
unsafe impl Sync for qmp {}

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct regulator { _opaque: [u8; 0] }
unsafe impl Sync for regulator {}

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rfkill { _opaque: [u8; 0] }
unsafe impl Sync for rfkill {}

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rfkill_ops {
    _pad_0: [u8; 16],
    pub set_block: Option<unsafe extern "C" fn(*mut core::ffi::c_void, bool) -> i32>, // offset=16
}
unsafe impl Sync for rfkill_ops {}
const _: [(); 24] = [(); core::mem::size_of::<rfkill_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<rfkill_ops>()];
const _: [(); 16] = [(); core::mem::offset_of!(rfkill_ops, set_block)];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub union sigval {
    pub sival_int: i32,
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for sigval {}
const _: [(); 8] = [(); core::mem::size_of::<sigval>()];
const _: [(); 8] = [(); core::mem::align_of::<sigval>()];

// kernel-abi | clang sizeof=232 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sk_buff {
    _pad_0: [u8; 208],
    pub data: *mut u8, // offset=208
    _pad_1: [u8; 16],
}
unsafe impl Sync for sk_buff {}
const _: [(); 232] = [(); core::mem::size_of::<sk_buff>()];
const _: [(); 8] = [(); core::mem::align_of::<sk_buff>()];
const _: [(); 208] = [(); core::mem::offset_of!(sk_buff, data)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct sk_buff_head {
    _pad_0: [u8; 24],
}
unsafe impl Sync for sk_buff_head {}
const _: [(); 24] = [(); core::mem::size_of::<sk_buff_head>()];
const _: [(); 8] = [(); core::mem::align_of::<sk_buff_head>()];

// kernel-abi | clang sizeof=3968 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct task_struct {
    _pad_0: [u8; 1344],
    pub pid: i32, // offset=1344
    pub tgid: i32, // offset=1348
    _pad_1: [u8; 2616],
}
unsafe impl Sync for task_struct {}
const _: [(); 3968] = [(); core::mem::size_of::<task_struct>()];
const _: [(); 64] = [(); core::mem::align_of::<task_struct>()];
const _: [(); 1344] = [(); core::mem::offset_of!(task_struct, pid)];
const _: [(); 1348] = [(); core::mem::offset_of!(task_struct, tgid)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct vreg_data {
    pub reg: *mut regulator, // offset=0
    pub name: *const u8, // offset=8
    pub min_vol: u32, // offset=16
    pub max_vol: u32, // offset=20
    pub load_curr: u32, // offset=24
    pub is_enabled: bool, // offset=28
    pub is_retention_supp: bool, // offset=29
    _pad_0: [u8; 2],
    pub indx: log_index, // offset=32
    pub fmd_mode_set: bool, // offset=40
    _pad_1: [u8; 7],
}
unsafe impl Sync for vreg_data {}
const _: [(); 48] = [(); core::mem::size_of::<vreg_data>()];
const _: [(); 8] = [(); core::mem::align_of::<vreg_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(vreg_data, reg)];
const _: [(); 8] = [(); core::mem::offset_of!(vreg_data, name)];
const _: [(); 16] = [(); core::mem::offset_of!(vreg_data, min_vol)];
const _: [(); 20] = [(); core::mem::offset_of!(vreg_data, max_vol)];
const _: [(); 24] = [(); core::mem::offset_of!(vreg_data, load_curr)];
const _: [(); 28] = [(); core::mem::offset_of!(vreg_data, is_enabled)];
const _: [(); 29] = [(); core::mem::offset_of!(vreg_data, is_retention_supp)];
const _: [(); 32] = [(); core::mem::offset_of!(vreg_data, indx)];
const _: [(); 40] = [(); core::mem::offset_of!(vreg_data, fmd_mode_set)];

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

