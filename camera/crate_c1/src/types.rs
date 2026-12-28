// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum cam_actuator_apply_state_t
pub const ACT_APPLY_SETTINGS_NOW: u32 = 0 as u32;
pub const ACT_APPLY_SETTINGS_LATER: u32 = 1 as u32;

// enum cam_actuator_state
pub const CAM_ACTUATOR_INIT: u32 = 0 as u32;
pub const CAM_ACTUATOR_ACQUIRE: u32 = 1 as u32;
pub const CAM_ACTUATOR_CONFIG: u32 = 2 as u32;
pub const CAM_ACTUATOR_START: u32 = 3 as u32;
pub const CAM_ACTUATOR_PARKLENS: u32 = 4 as u32;

// enum cam_cci_cmd_type
pub const MSM_CCI_INIT: u32 = 0 as u32;
pub const MSM_CCI_RELEASE: u32 = 1 as u32;
pub const MSM_CCI_SET_SID: u32 = 2 as u32;
pub const MSM_CCI_SET_FREQ: u32 = 3 as u32;
pub const MSM_CCI_SET_SYNC_CID: u32 = 4 as u32;
pub const MSM_CCI_I2C_READ: u32 = 5 as u32;
pub const MSM_CCI_I2C_WRITE: u32 = 6 as u32;
pub const MSM_CCI_I2C_WRITE_SEQ: u32 = 7 as u32;
pub const MSM_CCI_I2C_WRITE_BURST: u32 = 8 as u32;
pub const MSM_CCI_I2C_WRITE_ASYNC: u32 = 9 as u32;
pub const MSM_CCI_GPIO_WRITE: u32 = 10 as u32;
pub const MSM_CCI_I2C_WRITE_SYNC: u32 = 11 as u32;
pub const MSM_CCI_I2C_WRITE_SYNC_BLOCK: u32 = 12 as u32;

// enum cam_cpas_regbase_types
pub const CAM_CPAS_REGBASE_CPASTOP: u32 = 0 as u32;
pub const CAM_CPAS_REGBASE_MAX: u32 = 1 as u32;

// enum cam_csiphy_common_reg_program
pub const CAM_CSIPHY_PRGM_ALL: u32 = 0 as u32;
pub const CAM_CSIPHY_PRGM_INDVDL: u32 = 1 as u32;

// enum cam_csiphy_state
pub const CAM_CSIPHY_INIT: u32 = 0 as u32;
pub const CAM_CSIPHY_ACQUIRE: u32 = 1 as u32;
pub const CAM_CSIPHY_START: u32 = 2 as u32;

// enum cam_eeprom_state
pub const CAM_EEPROM_INIT: u32 = 0 as u32;
pub const CAM_EEPROM_ACQUIRE: u32 = 1 as u32;
pub const CAM_EEPROM_CONFIG: u32 = 2 as u32;

// enum cam_endianness_type
pub const CAM_ENDIANNESS_BIG: u32 = 0 as u32;
pub const CAM_ENDIANNESS_LITTLE: u32 = 1 as u32;

// enum cam_flash_flush_type
pub const FLUSH_ALL: u32 = 0 as u32;
pub const FLUSH_REQ: u32 = 1 as u32;
pub const FLUSH_MAX: u32 = 2 as u32;

// enum cam_flash_state
pub const CAM_FLASH_STATE_INIT: u32 = 0 as u32;
pub const CAM_FLASH_STATE_ACQUIRE: u32 = 1 as u32;
pub const CAM_FLASH_STATE_CONFIG: u32 = 2 as u32;
pub const CAM_FLASH_STATE_START: u32 = 3 as u32;

// enum cam_modeswitch_delay
pub const CAM_MODESWITCH_DELAY_0: u32 = 0 as u32;
pub const CAM_MODESWITCH_DELAY_1: u32 = 1 as u32;
pub const CAM_MODESWITCH_DELAY_2: u32 = 2 as u32;
pub const CAM_MODESWITCH_DELAY_MAX: u32 = 3 as u32;

// enum cam_ois_state
pub const CAM_OIS_INIT: u32 = 0 as u32;
pub const CAM_OIS_ACQUIRE: u32 = 1 as u32;
pub const CAM_OIS_CONFIG: u32 = 2 as u32;
pub const CAM_OIS_START: u32 = 3 as u32;

// enum cam_pipeline_delay
pub const CAM_PIPELINE_DELAY_0: u32 = 0 as u32;
pub const CAM_PIPELINE_DELAY_1: u32 = 1 as u32;
pub const CAM_PIPELINE_DELAY_2: u32 = 2 as u32;
pub const CAM_PIPELINE_DELAY_MAX: u32 = 3 as u32;

// enum cam_req_mgr_device_id
pub const CAM_REQ_MGR_DEVICE: u32 = 0 as u32;
pub const CAM_REQ_MGR_DEVICE_SENSOR: u32 = 1 as u32;
pub const CAM_REQ_MGR_DEVICE_FLASH: u32 = 2 as u32;
pub const CAM_REQ_MGR_DEVICE_ACTUATOR: u32 = 3 as u32;
pub const CAM_REQ_MGR_DEVICE_IFE: u32 = 4 as u32;
pub const CAM_REQ_MGR_DEVICE_CUSTOM_HW: u32 = 5 as u32;
pub const CAM_REQ_MGR_DEVICE_EXTERNAL_1: u32 = 6 as u32;
pub const CAM_REQ_MGR_DEVICE_EXTERNAL_2: u32 = 7 as u32;
pub const CAM_REQ_MGR_DEVICE_EXTERNAL_3: u32 = 8 as u32;
pub const CAM_REQ_MGR_DEVICE_TPG: u32 = 9 as u32;
pub const CAM_REQ_MGR_DEVICE_ID_MAX: u32 = 10 as u32;

// enum cam_req_mgr_link_evt_type
pub const CAM_REQ_MGR_LINK_EVT_ERR: u32 = 0 as u32;
pub const CAM_REQ_MGR_LINK_EVT_PAUSE: u32 = 1 as u32;
pub const CAM_REQ_MGR_LINK_EVT_RESUME: u32 = 2 as u32;
pub const CAM_REQ_MGR_LINK_EVT_RESUME_HW: u32 = 3 as u32;
pub const CAM_REQ_MGR_LINK_EVT_SOF_FREEZE: u32 = 4 as u32;
pub const CAM_REQ_MGR_LINK_EVT_STALLED: u32 = 5 as u32;
pub const CAM_REQ_MGR_LINK_EVT_EOF: u32 = 6 as u32;
pub const CAM_REQ_MGR_LINK_EVT_UPDATE_PROPERTIES: u32 = 7 as u32;
pub const CAM_REQ_MGR_LINK_EVT_SENSOR_FRAME_INFO: u32 = 8 as u32;
pub const CAM_REQ_MGR_LINK_EVT_FRAME_DURATION_CHANGING: u32 = 9 as u32;
pub const CAM_REQ_MGR_LINK_EVT_MAX: u32 = 10 as u32;

// enum cam_req_mgr_msg_type
pub const CAM_REQ_MGR_MSG_SENSOR_FRAME_INFO: u32 = 0 as u32;
pub const CAM_REQ_MGR_MSG_UPDATE_DEVICE_INFO: u32 = 1 as u32;
pub const CAM_REQ_MGR_MSG_NOTIFY_FOR_SYNCED_RESUME: u32 = 2 as u32;
pub const CAM_REQ_MGR_MSG_MAX: u32 = 3 as u32;

// enum cam_sensor_i2c_cmd_type
pub const CAM_SENSOR_I2C_WRITE_RANDOM: u32 = 0 as u32;
pub const CAM_SENSOR_I2C_WRITE_BURST: u32 = 1 as u32;
pub const CAM_SENSOR_I2C_WRITE_SEQ: u32 = 2 as u32;
pub const CAM_SENSOR_I2C_READ_RANDOM: u32 = 3 as u32;
pub const CAM_SENSOR_I2C_READ_SEQ: u32 = 4 as u32;
pub const CAM_SENSOR_I2C_POLL: u32 = 5 as u32;

// enum cam_sensor_packet_opcodes
pub const CAM_SENSOR_PACKET_OPCODE_SENSOR_STREAMON: u32 = 0 as u32;
pub const CAM_SENSOR_PACKET_OPCODE_SENSOR_UPDATE: u32 = 1 as u32;
pub const CAM_SENSOR_PACKET_OPCODE_SENSOR_INITIAL_CONFIG: u32 = 2 as u32;
pub const CAM_SENSOR_PACKET_OPCODE_SENSOR_PROBE: u32 = 3 as u32;
pub const CAM_SENSOR_PACKET_OPCODE_SENSOR_CONFIG: u32 = 4 as u32;
pub const CAM_SENSOR_PACKET_OPCODE_SENSOR_STREAMOFF: u32 = 5 as u32;
pub const CAM_SENSOR_PACKET_OPCODE_SENSOR_READ: u32 = 6 as u32;
pub const CAM_SENSOR_PACKET_OPCODE_SENSOR_FRAME_SKIP_UPDATE: u32 = 7 as u32;
pub const CAM_SENSOR_PACKET_OPCODE_SENSOR_PROBE_V2: u32 = 8 as u32;
pub const CAM_SENSOR_PACKET_OPCODE_SENSOR_REG_BANK_UNLOCK: u32 = 9 as u32;
pub const CAM_SENSOR_PACKET_OPCODE_SENSOR_REG_BANK_LOCK: u32 = 10 as u32;
pub const CAM_SENSOR_PACKET_OPCODE_SENSOR_BUBBLE_UPDATE: u32 = 11 as u32;
pub const CAM_SENSOR_PACKET_OPCODE_SENSOR_DEFERRED_META: u32 = 12 as u32;
pub const CAM_SENSOR_PACKET_OPCODE_SENSOR_NOP: u32 = 127 as u32;

// enum cam_sensor_state_t
pub const CAM_SENSOR_INIT: u32 = 0 as u32;
pub const CAM_SENSOR_ACQUIRE: u32 = 1 as u32;
pub const CAM_SENSOR_STANDBY: u32 = 2 as u32;
pub const CAM_SENSOR_CONFIG: u32 = 3 as u32;
pub const CAM_SENSOR_START: u32 = 4 as u32;

// enum cam_subdev_close_seq_priority
pub const CAM_SD_CLOSE_HIGH_PRIORITY: u32 = 0 as u32;
pub const CAM_SD_CLOSE_MEDIUM_PRIORITY: u32 = 1 as u32;
pub const CAM_SD_CLOSE_MEDIUM_LOW_PRIORITY: u32 = 2 as u32;
pub const CAM_SD_CLOSE_LOW_PRIORITY: u32 = 3 as u32;

// enum cam_subdev_message_type_t
pub const CAM_SUBDEV_MESSAGE_REG_DUMP: u32 = 1 as u32;
pub const CAM_SUBDEV_MESSAGE_APPLY_CSIPHY_AUX: u32 = 2 as u32;
pub const CAM_SUBDEV_MESSAGE_DOMAIN_ID_SECURE_PARAMS: u32 = 3 as u32;
pub const CAM_SUBDEV_MESSAGE_CONN_CSID_INFO: u32 = 4 as u32;
pub const CAM_SUBDEV_MESSAGE_DRV_INFO: u32 = 5 as u32;
pub const CAM_SUBDEV_MESSAGE_NOTIFY_HALT_RESUME: u32 = 6 as u32;
pub const CAM_SUBDEV_MESSAGE_CLOCK_UPDATE: u32 = 7 as u32;
pub const CAM_SUBDEV_MESSAGE_CDR_SWEEP: u32 = 8 as u32;

// enum cam_subdev_phy_csid_state
pub const CAM_SUBDEV_PHY_CSID_HALT: u32 = 1 as u32;
pub const CAM_SUBDEV_PHY_CSID_RESUME: u32 = 2 as u32;

// enum cam_vote_level
pub const CAM_SUSPEND_VOTE: u32 = 0 as u32;
pub const CAM_MINSVS_VOTE: u32 = 1 as u32;
pub const CAM_LOWSVS_D1_VOTE: u32 = 2 as u32;
pub const CAM_LOWSVS_VOTE: u32 = 3 as u32;
pub const CAM_SVS_VOTE: u32 = 4 as u32;
pub const CAM_SVSL1_VOTE: u32 = 5 as u32;
pub const CAM_NOMINAL_VOTE: u32 = 6 as u32;
pub const CAM_NOMINALL1_VOTE: u32 = 7 as u32;
pub const CAM_TURBO_VOTE: u32 = 8 as u32;
pub const CAM_MAX_VOTE: u32 = 9 as u32;

// enum cam_vote_type
pub const CAM_VOTE_ABSOLUTE: u32 = 0 as u32;
pub const CAM_VOTE_DYNAMIC: u32 = 1 as u32;

// enum camera_flash_opcode
pub const CAMERA_SENSOR_FLASH_OP_INVALID: u32 = 0 as u32;
pub const CAMERA_SENSOR_FLASH_OP_OFF: u32 = 1 as u32;
pub const CAMERA_SENSOR_FLASH_OP_FIRELOW: u32 = 2 as u32;
pub const CAMERA_SENSOR_FLASH_OP_FIREHIGH: u32 = 3 as u32;
pub const CAMERA_SENSOR_FLASH_OP_FIREDURATION: u32 = 4 as u32;
pub const CAMERA_SENSOR_FLASH_OP_LOW_FIREDURATION: u32 = 5 as u32;
pub const CAMERA_SENSOR_FLASH_OP_MAX: u32 = 6 as u32;

// enum camera_sensor_i2c_type
pub const CAMERA_SENSOR_I2C_TYPE_INVALID: u32 = 0 as u32;
pub const CAMERA_SENSOR_I2C_TYPE_BYTE: u32 = 1 as u32;
pub const CAMERA_SENSOR_I2C_TYPE_WORD: u32 = 2 as u32;
pub const CAMERA_SENSOR_I2C_TYPE_3B: u32 = 3 as u32;
pub const CAMERA_SENSOR_I2C_TYPE_DWORD: u32 = 4 as u32;
pub const CAMERA_SENSOR_I2C_TYPE_MAX: u32 = 5 as u32;

// enum cci_device_num
pub const CCI_DEVICE_0: u32 = 0 as u32;
pub const CCI_DEVICE_1: u32 = 1 as u32;
pub const CCI_DEVICE_MAX: u32 = 2 as u32;

// enum cci_i2c_master_t
pub const MASTER_0: u32 = 0 as u32;
pub const MASTER_1: u32 = 1 as u32;
pub const MASTER_MAX: u32 = 2 as u32;

// enum i2c_freq_mode
pub const I2C_STANDARD_MODE: u32 = 0 as u32;
pub const I2C_FAST_MODE: u32 = 1 as u32;
pub const I2C_CUSTOM_MODE: u32 = 2 as u32;
pub const I2C_FAST_PLUS_MODE: u32 = 3 as u32;
pub const I2C_MAX_MODES: u32 = 4 as u32;

// enum i3c_xfer_mode
pub const I3C_HDR_DDR: u32 = 0 as u32;
pub const I3C_HDR_TSP: u32 = 1 as u32;
pub const I3C_HDR_TSL: u32 = 2 as u32;
pub const I3C_SDR: u32 = 31 as u32;

// enum irqreturn
pub const IRQ_NONE: u32 = 0 as u32;
pub const IRQ_HANDLED: u32 = 1 as u32;
pub const IRQ_WAKE_THREAD: u32 = 2 as u32;

// enum kobject_action
pub const KOBJ_ADD: u32 = 0 as u32;
pub const KOBJ_REMOVE: u32 = 1 as u32;
pub const KOBJ_CHANGE: u32 = 2 as u32;
pub const KOBJ_MOVE: u32 = 3 as u32;
pub const KOBJ_ONLINE: u32 = 4 as u32;
pub const KOBJ_OFFLINE: u32 = 5 as u32;
pub const KOBJ_BIND: u32 = 6 as u32;
pub const KOBJ_UNBIND: u32 = 7 as u32;

// enum led_brightness
pub const LED_OFF: u32 = 0 as u32;
pub const LED_ON: u32 = 1 as u32;
pub const LED_HALF: u32 = 127 as u32;
pub const LED_FULL: u32 = 255 as u32;

// enum msm_camera_device_type_t
pub const MSM_CAMERA_I2C_DEVICE: u32 = 0 as u32;
pub const MSM_CAMERA_PLATFORM_DEVICE: u32 = 1 as u32;
pub const MSM_CAMERA_SPI_DEVICE: u32 = 2 as u32;

// enum msm_camera_power_seq_type
pub const SENSOR_MCLK: u32 = 0 as u32;
pub const SENSOR_VANA: u32 = 1 as u32;
pub const SENSOR_VDIG: u32 = 2 as u32;
pub const SENSOR_VIO: u32 = 3 as u32;
pub const SENSOR_VAF: u32 = 4 as u32;
pub const SENSOR_VAF_PWDM: u32 = 5 as u32;
pub const SENSOR_CUSTOM_REG1: u32 = 6 as u32;
pub const SENSOR_CUSTOM_REG2: u32 = 7 as u32;
pub const SENSOR_RESET: u32 = 8 as u32;
pub const SENSOR_STANDBY: u32 = 9 as u32;
pub const SENSOR_CUSTOM_GPIO1: u32 = 10 as u32;
pub const SENSOR_CUSTOM_GPIO2: u32 = 11 as u32;
pub const SENSOR_VANA1: u32 = 12 as u32;
pub const SENSOR_BOB: u32 = 13 as u32;
pub const SENSOR_BOB2: u32 = 14 as u32;
pub const SENSOR_SEQ_TYPE_MAX: u32 = 15 as u32;

// enum parklens_opcodes
pub const ENTER_PARKLENS_WITH_POWERDOWN: u32 = 0 as u32;
pub const ENTER_PARKLENS_WITHOUT_POWERDOWN: u32 = 1 as u32;
pub const EXIT_PARKLENS_WITH_POWERDOWN: u32 = 2 as u32;
pub const EXIT_PARKLENS_WITHOUT_POWERDOWN: u32 = 3 as u32;

// enum pinctrl_status
pub const PINCTRL_STATUS_GOT: u32 = 0 as u32;
pub const PINCTRL_STATUS_ACTIVE: u32 = 1 as u32;
pub const PINCTRL_STATUS_SUSPEND: u32 = 2 as u32;
pub const PINCTRL_STATUS_PUT: u32 = 3 as u32;

// enum tpg_color_bar_mode_t
pub const TPG_COLOR_BAR_MODE_INVALID: u32 = 0 as u32;
pub const TPG_COLOR_BAR_MODE_NORMAL: u32 = 1 as u32;
pub const TPG_COLOR_BAR_MODE_SPLIT: u32 = 2 as u32;
pub const TPG_COLOR_BAR_MODE_ROTATING: u32 = 3 as u32;
pub const TPG_COLOR_BAR_MODE_MAX: u32 = 4 as u32;

// enum tpg_hw_v_1_3_encode_fomat_t
pub const RAW_8_BIT: u32 = 1 as u32;
pub const RAW_10_BIT: u32 = 2 as u32;
pub const RAW_12_BIT: u32 = 3 as u32;
pub const RAW_14_BIT: u32 = 4 as u32;
pub const RAW_16_BIT: u32 = 5 as u32;

// enum tpg_hw_v_1_4_encode_fomat_t

// enum tpg_image_format_t
pub const TPG_IMAGE_FORMAT_INVALID: u32 = 0 as u32;
pub const TPG_IMAGE_FORMAT_BAYER: u32 = 1 as u32;
pub const TPG_IMAGE_FORMAT_QCFA: u32 = 2 as u32;
pub const TPG_IMAGE_FORMAT_YUV: u32 = 3 as u32;
pub const TPG_IMAGE_FORMAT_JPEG: u32 = 4 as u32;
pub const TPG_IMAGE_FORMAT_MAX: u32 = 5 as u32;

// enum tpg_interleaving_format_t
pub const TPG_INTERLEAVING_FORMAT_INVALID: u32 = 0 as u32;
pub const TPG_INTERLEAVING_FORMAT_FRAME: u32 = 1 as u32;
pub const TPG_INTERLEAVING_FORMAT_LINE: u32 = 2 as u32;
pub const TPG_INTERLEAVING_FORMAT_SHDR: u32 = 3 as u32;
pub const TPG_INTERLEAVING_FORMAT_SPARSE_PD: u32 = 4 as u32;
pub const TPG_INTERLEAVING_FORMAT_SHDR_SPARSE_PD: u32 = 5 as u32;
pub const TPG_INTERLEAVING_FORMAT_MAX: u32 = 6 as u32;

// enum tpg_pattern_t
pub const TPG_PATTERN_INVALID: u32 = 0 as u32;
pub const TPG_PATTERN_REAL_IMAGE: u32 = 1 as u32;
pub const TPG_PATTERN_RANDOM_PIXL: u32 = 2 as u32;
pub const TPG_PATTERN_RANDOM_INCREMENTING_PIXEL: u32 = 3 as u32;
pub const TPG_PATTERN_COLOR_BAR: u32 = 4 as u32;
pub const TPG_PATTERN_ALTERNATING_55_AA: u32 = 5 as u32;
pub const TPG_PATTERN_ALTERNATING_USER_DEFINED: u32 = 6 as u32;
pub const TPG_PATTERN_MAX: u32 = 7 as u32;

// enum tpg_phy_type_t
pub const TPG_PHY_TYPE_INVALID: u32 = 0 as u32;
pub const TPG_PHY_TYPE_DPHY: u32 = 1 as u32;
pub const TPG_PHY_TYPE_CPHY: u32 = 2 as u32;
pub const TPG_PHY_TYPE_MAX: u32 = 3 as u32;

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_09f9ac1a3efb {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_09f9ac1a3efb {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_09f9ac1a3efb>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_09f9ac1a3efb>()];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub union __anon_rec_0a29d00dbb32 {
    pub properties_mask: u32,
    pub frame_duration_changing: bool,
    pub is_recovery: bool,
    pub _kforge_size_pad: [u8; 32],
}
unsafe impl Sync for __anon_rec_0a29d00dbb32 {}
const _: [(); 32] = [(); core::mem::size_of::<__anon_rec_0a29d00dbb32>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_0a29d00dbb32>()];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_0d538a804098 {
    pub arg: *mut core::ffi::c_void,
    pub arr: *const kparam_array,
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for __anon_rec_0d538a804098 {}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_0d538a804098>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_0d538a804098>()];

// kernel-abi | clang sizeof=12 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_1dd16b31575e {
    pub power_settings_flex: [cam_power_settings; 0],
    pub _kforge_size_pad: [u8; 12],
}
unsafe impl Sync for __anon_rec_1dd16b31575e {}
const _: [(); 12] = [(); core::mem::size_of::<__anon_rec_1dd16b31575e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_1dd16b31575e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_233a03269934 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_233a03269934 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_233a03269934>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_233a03269934>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_233a032eedb9 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_233a032eedb9 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_233a032eedb9>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_233a032eedb9>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_25578e140fe2 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_25578e140fe2 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_25578e140fe2>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_25578e140fe2>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_312fe028ba92 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_312fe028ba92 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_312fe028ba92>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_312fe028ba92>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_3343276f3243 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_3343276f3243 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_3343276f3243>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_3343276f3243>()];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_37a162f651ba {
    pub out: *const core::ffi::c_void,
    pub r#in: *mut core::ffi::c_void,
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for __anon_rec_37a162f651ba {}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_37a162f651ba>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_37a162f651ba>()];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub union __anon_rec_492f311e05ca {
    pub err_msg: cam_req_mgr_error_msg,
    pub _kforge_size_pad: [u8; 56],
}
unsafe impl Sync for __anon_rec_492f311e05ca {}
const _: [(); 56] = [(); core::mem::size_of::<__anon_rec_492f311e05ca>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_492f311e05ca>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_4c3a070a75ca {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_4c3a070a75ca {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_4c3a070a75ca>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_4c3a070a75ca>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_4c3a0716304f {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_4c3a0716304f {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_4c3a0716304f>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_4c3a0716304f>()];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub union __anon_rec_4db9484ea78a {
    pub level: u32,
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for __anon_rec_4db9484ea78a {}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_4db9484ea78a>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_4db9484ea78a>()];

// kernel-abi | clang sizeof=8 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_5ff9879a1500 {
    pub random_wr_payload_flex: [i2c_random_wr_payload; 0],
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for __anon_rec_5ff9879a1500 {}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_5ff9879a1500>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_5ff9879a1500>()];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_6168a6012232 {
    pub frame_info: cam_req_mgr_sensor_frame_info,
    pub _kforge_size_pad: [u8; 32],
}
unsafe impl Sync for __anon_rec_6168a6012232 {}
const _: [(); 32] = [(); core::mem::size_of::<__anon_rec_6168a6012232>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_6168a6012232>()];

// kernel-abi | clang sizeof=8 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_6969746b0536 {
    pub data_read_flex: [cam_cmd_read; 0],
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for __anon_rec_6969746b0536 {}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_6969746b0536>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_6969746b0536>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_6df3eb57d5f0 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_6df3eb57d5f0 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_6df3eb57d5f0>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_6df3eb57d5f0>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_77f0a9213bef {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_77f0a9213bef {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_77f0a9213bef>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_77f0a9213bef>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_7cd19ea22dfd {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_7cd19ea22dfd {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_7cd19ea22dfd>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_7cd19ea22dfd>()];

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
pub struct __anon_rec_98f2bcab00ed {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_98f2bcab00ed {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_98f2bcab00ed>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_98f2bcab00ed>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_98f2bcbba9f7 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_98f2bcbba9f7 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_98f2bcbba9f7>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_98f2bcbba9f7>()];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_abe2a8ce322e {
    pub cci_i2c_read_cfg: cam_cci_read_cfg,
    pub cci_i2c_write_cfg: cam_sensor_i2c_reg_setting,
    pub _kforge_size_pad: [u8; 40],
}
unsafe impl Sync for __anon_rec_abe2a8ce322e {}
const _: [(); 40] = [(); core::mem::size_of::<__anon_rec_abe2a8ce322e>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_abe2a8ce322e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_adc44adfc9de {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_adc44adfc9de {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_adc44adfc9de>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_adc44adfc9de>()];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_b177c8d20698 {
    pub payload_flex: [u64; 0],
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for __anon_rec_b177c8d20698 {}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_b177c8d20698>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_b177c8d20698>()];

// kernel-abi | clang sizeof=8 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_b9aed4d9fea6 {
    pub data_read_flex: [cam_cmd_read; 0],
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for __anon_rec_b9aed4d9fea6 {}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_b9aed4d9fea6>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_b9aed4d9fea6>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_c73a16719c2d {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_c73a16719c2d {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_c73a16719c2d>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_c73a16719c2d>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d139f8af3aab {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d139f8af3aab {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d139f8af3aab>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d139f8af3aab>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d139f8bf60de {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d139f8bf60de {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d139f8bf60de>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d139f8bf60de>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f03a1bb3ab8b {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_f03a1bb3ab8b {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_f03a1bb3ab8b>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_f03a1bb3ab8b>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f03a1bc06bbe {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_f03a1bc06bbe {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_f03a1bc06bbe>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_f03a1bc06bbe>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_fa39fde8f584 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_fa39fde8f584 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_fa39fde8f584>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_fa39fde8f584>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_fa39fdf14a09 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_fa39fdf14a09 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_fa39fdf14a09>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_fa39fdf14a09>()];

// kernel-abi | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct actuator_intf_params {
    pub device_hdl: i32, // offset=0
    pub session_hdl: i32, // offset=4
    pub link_hdl: i32, // offset=8
    _pad_0: [u8; 4],
    pub ops: cam_req_mgr_kmd_ops, // offset=16
    pub crm_cb: *mut cam_req_mgr_crm_cb, // offset=72
}
unsafe impl Sync for actuator_intf_params {}
const _: [(); 80] = [(); core::mem::size_of::<actuator_intf_params>()];
const _: [(); 8] = [(); core::mem::align_of::<actuator_intf_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(actuator_intf_params, device_hdl)];
const _: [(); 4] = [(); core::mem::offset_of!(actuator_intf_params, session_hdl)];
const _: [(); 8] = [(); core::mem::offset_of!(actuator_intf_params, link_hdl)];
const _: [(); 16] = [(); core::mem::offset_of!(actuator_intf_params, ops)];
const _: [(); 72] = [(); core::mem::offset_of!(actuator_intf_params, crm_cb)];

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

// module-local | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct bist_reg_settings_t {
    pub error_status_val_3ph: u32, // offset=0
    pub error_status_val_2ph: u32, // offset=4
    pub set_status_update_3ph_base_offset: u32, // offset=8
    pub set_status_update_2ph_base_offset: u32, // offset=12
    pub bist_status_3ph_base_offset: u32, // offset=16
    pub bist_status_2ph_base_offset: u32, // offset=20
    pub bist_sensor_data_3ph_status_base_offset: u32, // offset=24
    pub bist_counter_3ph_base_offset: u32, // offset=28
    pub bist_counter_2ph_base_offset: u32, // offset=32
    pub number_of_counters: u32, // offset=36
    pub num_status_reg: i64, // offset=40
    pub num_3ph_bist_settings: i64, // offset=48
    pub bist_3ph_settings_arry: *mut csiphy_reg_t, // offset=56
    pub num_2ph_bist_settings: i64, // offset=64
    pub bist_2ph_settings_arry: *mut csiphy_reg_t, // offset=72
    pub bist_status_arr: *mut csiphy_reg_t, // offset=80
}
unsafe impl Sync for bist_reg_settings_t {}
const _: [(); 88] = [(); core::mem::size_of::<bist_reg_settings_t>()];
const _: [(); 8] = [(); core::mem::align_of::<bist_reg_settings_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(bist_reg_settings_t, error_status_val_3ph)];
const _: [(); 4] = [(); core::mem::offset_of!(bist_reg_settings_t, error_status_val_2ph)];
const _: [(); 8] = [(); core::mem::offset_of!(bist_reg_settings_t, set_status_update_3ph_base_offset)];
const _: [(); 12] = [(); core::mem::offset_of!(bist_reg_settings_t, set_status_update_2ph_base_offset)];
const _: [(); 16] = [(); core::mem::offset_of!(bist_reg_settings_t, bist_status_3ph_base_offset)];
const _: [(); 20] = [(); core::mem::offset_of!(bist_reg_settings_t, bist_status_2ph_base_offset)];
const _: [(); 24] = [(); core::mem::offset_of!(bist_reg_settings_t, bist_sensor_data_3ph_status_base_offset)];
const _: [(); 28] = [(); core::mem::offset_of!(bist_reg_settings_t, bist_counter_3ph_base_offset)];
const _: [(); 32] = [(); core::mem::offset_of!(bist_reg_settings_t, bist_counter_2ph_base_offset)];
const _: [(); 36] = [(); core::mem::offset_of!(bist_reg_settings_t, number_of_counters)];
const _: [(); 40] = [(); core::mem::offset_of!(bist_reg_settings_t, num_status_reg)];
const _: [(); 48] = [(); core::mem::offset_of!(bist_reg_settings_t, num_3ph_bist_settings)];
const _: [(); 56] = [(); core::mem::offset_of!(bist_reg_settings_t, bist_3ph_settings_arry)];
const _: [(); 64] = [(); core::mem::offset_of!(bist_reg_settings_t, num_2ph_bist_settings)];
const _: [(); 72] = [(); core::mem::offset_of!(bist_reg_settings_t, bist_2ph_settings_arry)];
const _: [(); 80] = [(); core::mem::offset_of!(bist_reg_settings_t, bist_status_arr)];

// kernel-abi | clang sizeof=4632 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_actuator_ctrl_t {
    pub device_name: [u8; 20], // offset=0
    _pad_0: [u8; 4],
    pub i2c_driver: *mut i2c_driver, // offset=24
    pub cci_i2c_master: u32, // offset=32
    pub cci_num: u32, // offset=36
    pub io_master_info: camera_io_master, // offset=40
    pub soc_info: cam_hw_soc_info, // offset=104
    pub actuator_mutex: mutex, // offset=3424
    pub is_i3c_device: bool, // offset=3448
    _pad_1: [u8; 3],
    pub id: u32, // offset=3452
    pub setting_apply_state: u32, // offset=3456
    pub cam_act_state: u32, // offset=3460
    pub cam_pinctrl_status: u8, // offset=3464
    _pad_2: [u8; 7],
    pub v4l2_dev_str: cam_subdev, // offset=3472
    pub i2c_data: i2c_data_settings, // offset=3944
    pub act_info: cam_actuator_query_cap, // offset=4360
    pub bridge_intf: actuator_intf_params, // offset=4368
    pub last_flush_req: u32, // offset=4448
    _pad_3: [u8; 4],
    pub cci_debug: *mut core::ffi::c_void, // offset=4456
    pub parklens_ctrl: cam_actuator_parklens_ctrl_t, // offset=4464
    pub read_buf_list: list_head, // offset=4592
    pub read_buf_lock: mutex, // offset=4608
}
unsafe impl Sync for cam_actuator_ctrl_t {}
const _: [(); 4632] = [(); core::mem::size_of::<cam_actuator_ctrl_t>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_actuator_ctrl_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_actuator_ctrl_t, device_name)];
const _: [(); 24] = [(); core::mem::offset_of!(cam_actuator_ctrl_t, i2c_driver)];
const _: [(); 32] = [(); core::mem::offset_of!(cam_actuator_ctrl_t, cci_i2c_master)];
const _: [(); 36] = [(); core::mem::offset_of!(cam_actuator_ctrl_t, cci_num)];
const _: [(); 40] = [(); core::mem::offset_of!(cam_actuator_ctrl_t, io_master_info)];
const _: [(); 104] = [(); core::mem::offset_of!(cam_actuator_ctrl_t, soc_info)];
const _: [(); 3424] = [(); core::mem::offset_of!(cam_actuator_ctrl_t, actuator_mutex)];
const _: [(); 3448] = [(); core::mem::offset_of!(cam_actuator_ctrl_t, is_i3c_device)];
const _: [(); 3452] = [(); core::mem::offset_of!(cam_actuator_ctrl_t, id)];
const _: [(); 3456] = [(); core::mem::offset_of!(cam_actuator_ctrl_t, setting_apply_state)];
const _: [(); 3460] = [(); core::mem::offset_of!(cam_actuator_ctrl_t, cam_act_state)];
const _: [(); 3464] = [(); core::mem::offset_of!(cam_actuator_ctrl_t, cam_pinctrl_status)];
const _: [(); 3472] = [(); core::mem::offset_of!(cam_actuator_ctrl_t, v4l2_dev_str)];
const _: [(); 3944] = [(); core::mem::offset_of!(cam_actuator_ctrl_t, i2c_data)];
const _: [(); 4360] = [(); core::mem::offset_of!(cam_actuator_ctrl_t, act_info)];
const _: [(); 4368] = [(); core::mem::offset_of!(cam_actuator_ctrl_t, bridge_intf)];
const _: [(); 4448] = [(); core::mem::offset_of!(cam_actuator_ctrl_t, last_flush_req)];
const _: [(); 4456] = [(); core::mem::offset_of!(cam_actuator_ctrl_t, cci_debug)];
const _: [(); 4464] = [(); core::mem::offset_of!(cam_actuator_ctrl_t, parklens_ctrl)];
const _: [(); 4592] = [(); core::mem::offset_of!(cam_actuator_ctrl_t, read_buf_list)];
const _: [(); 4608] = [(); core::mem::offset_of!(cam_actuator_ctrl_t, read_buf_lock)];

// module-local | clang sizeof=128 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_actuator_parklens_ctrl_t {
    pub parklens_thread: *mut task_struct, // offset=0
    pub parklens_wait_queue: wait_queue_head, // offset=8
    pub start_event: parklens_event, // offset=32
    pub shutdown_event: parklens_event, // offset=72
    pub parklens_opcode: atomic_t, // offset=112
    pub exit_result: atomic_t, // offset=116
    pub parklens_state: atomic_t, // offset=120
    _pad_0: [u8; 4],
}
unsafe impl Sync for cam_actuator_parklens_ctrl_t {}
const _: [(); 128] = [(); core::mem::size_of::<cam_actuator_parklens_ctrl_t>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_actuator_parklens_ctrl_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_actuator_parklens_ctrl_t, parklens_thread)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_actuator_parklens_ctrl_t, parklens_wait_queue)];
const _: [(); 32] = [(); core::mem::offset_of!(cam_actuator_parklens_ctrl_t, start_event)];
const _: [(); 72] = [(); core::mem::offset_of!(cam_actuator_parklens_ctrl_t, shutdown_event)];
const _: [(); 112] = [(); core::mem::offset_of!(cam_actuator_parklens_ctrl_t, parklens_opcode)];
const _: [(); 116] = [(); core::mem::offset_of!(cam_actuator_parklens_ctrl_t, exit_result)];
const _: [(); 120] = [(); core::mem::offset_of!(cam_actuator_parklens_ctrl_t, parklens_state)];

// kernel-abi | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cam_actuator_query_cap {
    _pad_0: [u8; 8],
}
unsafe impl Sync for cam_actuator_query_cap {}
const _: [(); 8] = [(); core::mem::size_of::<cam_actuator_query_cap>()];
const _: [(); 1] = [(); core::mem::align_of::<cam_actuator_query_cap>()];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_ahb_vote {
    pub r#type: u32, // offset=0
    _pad_0: [u8; 4],
    pub vote: __anon_rec_4db9484ea78a, // offset=8
}
unsafe impl Sync for cam_ahb_vote {}
const _: [(); 16] = [(); core::mem::size_of::<cam_ahb_vote>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_ahb_vote>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_ahb_vote, r#type)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_ahb_vote, vote)];

// kernel-abi | clang sizeof=608 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_axi_vote {
    pub num_paths: u32, // offset=0
    _pad_0: [u8; 4],
    pub axi_path: [cam_cpas_axi_per_path_bw_vote; 15], // offset=8
}
unsafe impl Sync for cam_axi_vote {}
const _: [(); 608] = [(); core::mem::size_of::<cam_axi_vote>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_axi_vote>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_axi_vote, num_paths)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_axi_vote, axi_path)];

// kernel-abi | clang sizeof=256 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_buf_io_cfg {
    pub mem_handle: [i32; 3], // offset=0
    pub offsets: [u32; 3], // offset=12
    _pad_0: [u8; 200],
    pub direction: u32, // offset=224
    _pad_1: [u8; 28],
}
unsafe impl Sync for cam_buf_io_cfg {}
const _: [(); 256] = [(); core::mem::size_of::<cam_buf_io_cfg>()];
const _: [(); 4] = [(); core::mem::align_of::<cam_buf_io_cfg>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_buf_io_cfg, mem_handle)];
const _: [(); 12] = [(); core::mem::offset_of!(cam_buf_io_cfg, offsets)];
const _: [(); 224] = [(); core::mem::offset_of!(cam_buf_io_cfg, direction)];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_camera_slave_info {
    pub sensor_slave_addr: u32, // offset=0
    pub sensor_id_reg_addr: u32, // offset=4
    pub sensor_id: u32, // offset=8
    pub sensor_id_mask: u32, // offset=12
}
unsafe impl Sync for cam_camera_slave_info {}
const _: [(); 16] = [(); core::mem::size_of::<cam_camera_slave_info>()];
const _: [(); 4] = [(); core::mem::align_of::<cam_camera_slave_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_camera_slave_info, sensor_slave_addr)];
const _: [(); 4] = [(); core::mem::offset_of!(cam_camera_slave_info, sensor_id_reg_addr)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_camera_slave_info, sensor_id)];
const _: [(); 12] = [(); core::mem::offset_of!(cam_camera_slave_info, sensor_id_mask)];

// kernel-abi | clang sizeof=5 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_camera_spi_inst {
    pub opcode: u8, // offset=0
    pub addr_len: u8, // offset=1
    pub dummy_len: u8, // offset=2
    pub delay_intv: u8, // offset=3
    pub delay_count: u8, // offset=4
}
unsafe impl Sync for cam_camera_spi_inst {}
const _: [(); 5] = [(); core::mem::size_of::<cam_camera_spi_inst>()];
const _: [(); 1] = [(); core::mem::align_of::<cam_camera_spi_inst>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_camera_spi_inst, opcode)];
const _: [(); 1] = [(); core::mem::offset_of!(cam_camera_spi_inst, addr_len)];
const _: [(); 2] = [(); core::mem::offset_of!(cam_camera_spi_inst, dummy_len)];
const _: [(); 3] = [(); core::mem::offset_of!(cam_camera_spi_inst, delay_intv)];
const _: [(); 4] = [(); core::mem::offset_of!(cam_camera_spi_inst, delay_count)];

// kernel-abi | clang sizeof=35 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_camera_spi_inst_tbl {
    pub read: cam_camera_spi_inst, // offset=0
    pub read_seq: cam_camera_spi_inst, // offset=5
    pub query_id: cam_camera_spi_inst, // offset=10
    pub page_program: cam_camera_spi_inst, // offset=15
    pub write_enable: cam_camera_spi_inst, // offset=20
    pub read_status: cam_camera_spi_inst, // offset=25
    pub erase: cam_camera_spi_inst, // offset=30
}
unsafe impl Sync for cam_camera_spi_inst_tbl {}
const _: [(); 35] = [(); core::mem::size_of::<cam_camera_spi_inst_tbl>()];
const _: [(); 1] = [(); core::mem::align_of::<cam_camera_spi_inst_tbl>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_camera_spi_inst_tbl, read)];
const _: [(); 5] = [(); core::mem::offset_of!(cam_camera_spi_inst_tbl, read_seq)];
const _: [(); 10] = [(); core::mem::offset_of!(cam_camera_spi_inst_tbl, query_id)];
const _: [(); 15] = [(); core::mem::offset_of!(cam_camera_spi_inst_tbl, page_program)];
const _: [(); 20] = [(); core::mem::offset_of!(cam_camera_spi_inst_tbl, write_enable)];
const _: [(); 25] = [(); core::mem::offset_of!(cam_camera_spi_inst_tbl, read_status)];
const _: [(); 30] = [(); core::mem::offset_of!(cam_camera_spi_inst_tbl, erase)];

// kernel-abi | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_cci_ctrl {
    pub status: i32, // offset=0
    _pad_0: [u8; 4],
    pub cci_info: *mut cam_sensor_cci_client, // offset=8
    pub cmd: u32, // offset=16
    _pad_1: [u8; 4],
    pub cfg: __anon_rec_abe2a8ce322e, // offset=24
    pub is_probing: bool, // offset=64
    _pad_2: [u8; 7],
}
unsafe impl Sync for cam_cci_ctrl {}
const _: [(); 72] = [(); core::mem::size_of::<cam_cci_ctrl>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_cci_ctrl>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_cci_ctrl, status)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_cci_ctrl, cci_info)];
const _: [(); 16] = [(); core::mem::offset_of!(cam_cci_ctrl, cmd)];
const _: [(); 24] = [(); core::mem::offset_of!(cam_cci_ctrl, cfg)];
const _: [(); 64] = [(); core::mem::offset_of!(cam_cci_ctrl, is_probing)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_cci_read_cfg {
    pub addr: u32, // offset=0
    pub addr_type: u16, // offset=4
    _pad_0: [u8; 2],
    pub data: *mut u8, // offset=8
    pub num_byte: u16, // offset=16
    pub data_type: u16, // offset=18
    _pad_1: [u8; 4],
}
unsafe impl Sync for cam_cci_read_cfg {}
const _: [(); 24] = [(); core::mem::size_of::<cam_cci_read_cfg>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_cci_read_cfg>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_cci_read_cfg, addr)];
const _: [(); 4] = [(); core::mem::offset_of!(cam_cci_read_cfg, addr_type)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_cci_read_cfg, data)];
const _: [(); 16] = [(); core::mem::offset_of!(cam_cci_read_cfg, num_byte)];
const _: [(); 18] = [(); core::mem::offset_of!(cam_cci_read_cfg, data_type)];

// kernel-abi | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_cmd_buf_desc {
    pub mem_handle: i32, // offset=0
    pub offset: u32, // offset=4
    _pad_0: [u8; 4],
    pub length: u32, // offset=12
    _pad_1: [u8; 4],
    pub meta_data: u32, // offset=20
}
unsafe impl Sync for cam_cmd_buf_desc {}
const _: [(); 24] = [(); core::mem::size_of::<cam_cmd_buf_desc>()];
const _: [(); 4] = [(); core::mem::align_of::<cam_cmd_buf_desc>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_cmd_buf_desc, mem_handle)];
const _: [(); 4] = [(); core::mem::offset_of!(cam_cmd_buf_desc, offset)];
const _: [(); 12] = [(); core::mem::offset_of!(cam_cmd_buf_desc, length)];
const _: [(); 20] = [(); core::mem::offset_of!(cam_cmd_buf_desc, meta_data)];

// kernel-abi | clang sizeof=20 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cam_cmd_conditional_wait {
    pub data_type: u8, // offset=0
    pub addr_type: u8, // offset=1
    _pad_0: [u8; 4],
    pub timeout: u16, // offset=6
    pub reg_addr: u32, // offset=8
    pub reg_data: u32, // offset=12
    _pad_1: [u8; 4],
}
unsafe impl Sync for cam_cmd_conditional_wait {}
const _: [(); 20] = [(); core::mem::size_of::<cam_cmd_conditional_wait>()];
const _: [(); 1] = [(); core::mem::align_of::<cam_cmd_conditional_wait>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_cmd_conditional_wait, data_type)];
const _: [(); 1] = [(); core::mem::offset_of!(cam_cmd_conditional_wait, addr_type)];
const _: [(); 6] = [(); core::mem::offset_of!(cam_cmd_conditional_wait, timeout)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_cmd_conditional_wait, reg_addr)];
const _: [(); 12] = [(); core::mem::offset_of!(cam_cmd_conditional_wait, reg_data)];

// kernel-abi | clang sizeof=12 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cam_cmd_i2c_continuous_rd {
    pub header: i2c_rdwr_header, // offset=0
    pub reg_addr: u32, // offset=8
}
unsafe impl Sync for cam_cmd_i2c_continuous_rd {}
const _: [(); 12] = [(); core::mem::size_of::<cam_cmd_i2c_continuous_rd>()];
const _: [(); 1] = [(); core::mem::align_of::<cam_cmd_i2c_continuous_rd>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_cmd_i2c_continuous_rd, header)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_cmd_i2c_continuous_rd, reg_addr)];

// kernel-abi | clang sizeof=20 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cam_cmd_i2c_continuous_wr {
    pub header: i2c_rdwr_header, // offset=0
    pub reg_addr: u32, // offset=8
    pub data_read_flex: [cam_cmd_read; 0], // offset=12
    _pad_0: [u8; 8],
}
unsafe impl Sync for cam_cmd_i2c_continuous_wr {}
const _: [(); 20] = [(); core::mem::size_of::<cam_cmd_i2c_continuous_wr>()];
const _: [(); 1] = [(); core::mem::align_of::<cam_cmd_i2c_continuous_wr>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_cmd_i2c_continuous_wr, header)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_cmd_i2c_continuous_wr, reg_addr)];
const _: [(); 12] = [(); core::mem::offset_of!(cam_cmd_i2c_continuous_wr, data_read_flex)];

// kernel-abi | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cam_cmd_i2c_info {
    pub slave_addr: u32, // offset=0
    pub i2c_freq_mode: u8, // offset=4
    _pad_0: [u8; 3],
}
unsafe impl Sync for cam_cmd_i2c_info {}
const _: [(); 8] = [(); core::mem::size_of::<cam_cmd_i2c_info>()];
const _: [(); 1] = [(); core::mem::align_of::<cam_cmd_i2c_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_cmd_i2c_info, slave_addr)];
const _: [(); 4] = [(); core::mem::offset_of!(cam_cmd_i2c_info, i2c_freq_mode)];

// kernel-abi | clang sizeof=16 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cam_cmd_i2c_random_rd {
    pub header: i2c_rdwr_header, // offset=0
    pub data_read_flex: [cam_cmd_read; 0], // offset=8
    _pad_0: [u8; 8],
}
unsafe impl Sync for cam_cmd_i2c_random_rd {}
const _: [(); 16] = [(); core::mem::size_of::<cam_cmd_i2c_random_rd>()];
const _: [(); 1] = [(); core::mem::align_of::<cam_cmd_i2c_random_rd>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_cmd_i2c_random_rd, header)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_cmd_i2c_random_rd, data_read_flex)];

// kernel-abi | clang sizeof=16 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cam_cmd_i2c_random_wr {
    pub header: i2c_rdwr_header, // offset=0
    pub random_wr_payload_flex: [i2c_random_wr_payload; 0], // offset=8
    _pad_0: [u8; 8],
}
unsafe impl Sync for cam_cmd_i2c_random_wr {}
const _: [(); 16] = [(); core::mem::size_of::<cam_cmd_i2c_random_wr>()];
const _: [(); 1] = [(); core::mem::align_of::<cam_cmd_i2c_random_wr>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_cmd_i2c_random_wr, header)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_cmd_i2c_random_wr, random_wr_payload_flex)];

// kernel-abi | clang sizeof=224 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cam_cmd_ois_fw_info {
    _pad_0: [u8; 6],
    pub fw_count: u8, // offset=6
    pub endianness: u8, // offset=7
    pub fw_param: [cam_cmd_ois_fw_param; 2], // offset=8
    _pad_1: [u8; 4],
    pub param_mask: u32, // offset=204
    pub params: [u32; 4], // offset=208
}
unsafe impl Sync for cam_cmd_ois_fw_info {}
const _: [(); 224] = [(); core::mem::size_of::<cam_cmd_ois_fw_info>()];
const _: [(); 1] = [(); core::mem::align_of::<cam_cmd_ois_fw_info>()];
const _: [(); 6] = [(); core::mem::offset_of!(cam_cmd_ois_fw_info, fw_count)];
const _: [(); 7] = [(); core::mem::offset_of!(cam_cmd_ois_fw_info, endianness)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_cmd_ois_fw_info, fw_param)];
const _: [(); 204] = [(); core::mem::offset_of!(cam_cmd_ois_fw_info, param_mask)];
const _: [(); 208] = [(); core::mem::offset_of!(cam_cmd_ois_fw_info, params)];

// kernel-abi | clang sizeof=96 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cam_cmd_ois_fw_param {
    pub fw_name: [u8; 64], // offset=0
    pub fw_start_pos: u32, // offset=64
    pub fw_size: u32, // offset=68
    pub fw_len_per_write: u32, // offset=72
    pub fw_addr_type: u8, // offset=76
    pub fw_data_type: u8, // offset=77
    pub fw_operation: u8, // offset=78
    _pad_0: [u8; 1],
    pub fw_delayUs: u32, // offset=80
    pub fw_reg_addr: u32, // offset=84
    pub fw_init_size: u32, // offset=88
    pub fw_finalize_size: u32, // offset=92
}
unsafe impl Sync for cam_cmd_ois_fw_param {}
const _: [(); 96] = [(); core::mem::size_of::<cam_cmd_ois_fw_param>()];
const _: [(); 1] = [(); core::mem::align_of::<cam_cmd_ois_fw_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_cmd_ois_fw_param, fw_name)];
const _: [(); 64] = [(); core::mem::offset_of!(cam_cmd_ois_fw_param, fw_start_pos)];
const _: [(); 68] = [(); core::mem::offset_of!(cam_cmd_ois_fw_param, fw_size)];
const _: [(); 72] = [(); core::mem::offset_of!(cam_cmd_ois_fw_param, fw_len_per_write)];
const _: [(); 76] = [(); core::mem::offset_of!(cam_cmd_ois_fw_param, fw_addr_type)];
const _: [(); 77] = [(); core::mem::offset_of!(cam_cmd_ois_fw_param, fw_data_type)];
const _: [(); 78] = [(); core::mem::offset_of!(cam_cmd_ois_fw_param, fw_operation)];
const _: [(); 80] = [(); core::mem::offset_of!(cam_cmd_ois_fw_param, fw_delayUs)];
const _: [(); 84] = [(); core::mem::offset_of!(cam_cmd_ois_fw_param, fw_reg_addr)];
const _: [(); 88] = [(); core::mem::offset_of!(cam_cmd_ois_fw_param, fw_init_size)];
const _: [(); 92] = [(); core::mem::offset_of!(cam_cmd_ois_fw_param, fw_finalize_size)];

// kernel-abi | clang sizeof=102 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cam_cmd_ois_info {
    pub slave_addr: u32, // offset=0
    pub i2c_freq_mode: u8, // offset=4
    _pad_0: [u8; 1],
    pub ois_fw_flag: u8, // offset=6
    pub is_ois_calib: u8, // offset=7
    pub ois_name: [u8; 64], // offset=8
    pub opcode: cam_ois_opcode, // offset=72
}
unsafe impl Sync for cam_cmd_ois_info {}
const _: [(); 102] = [(); core::mem::size_of::<cam_cmd_ois_info>()];
const _: [(); 1] = [(); core::mem::align_of::<cam_cmd_ois_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_cmd_ois_info, slave_addr)];
const _: [(); 4] = [(); core::mem::offset_of!(cam_cmd_ois_info, i2c_freq_mode)];
const _: [(); 6] = [(); core::mem::offset_of!(cam_cmd_ois_info, ois_fw_flag)];
const _: [(); 7] = [(); core::mem::offset_of!(cam_cmd_ois_info, is_ois_calib)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_cmd_ois_info, ois_name)];
const _: [(); 72] = [(); core::mem::offset_of!(cam_cmd_ois_info, opcode)];

// kernel-abi | clang sizeof=20 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cam_cmd_power {
    pub count: u32, // offset=0
    _pad_0: [u8; 4],
    pub power_settings_flex: [cam_power_settings; 0], // offset=8
    _pad_1: [u8; 12],
}
unsafe impl Sync for cam_cmd_power {}
const _: [(); 20] = [(); core::mem::size_of::<cam_cmd_power>()];
const _: [(); 1] = [(); core::mem::align_of::<cam_cmd_power>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_cmd_power, count)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_cmd_power, power_settings_flex)];

// kernel-abi | clang sizeof=20 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cam_cmd_probe {
    pub data_type: u8, // offset=0
    pub addr_type: u8, // offset=1
    _pad_0: [u8; 2],
    pub reg_addr: u32, // offset=4
    pub expected_data: u32, // offset=8
    pub data_mask: u32, // offset=12
    _pad_1: [u8; 2],
    pub reserved: u16, // offset=18
}
unsafe impl Sync for cam_cmd_probe {}
const _: [(); 20] = [(); core::mem::size_of::<cam_cmd_probe>()];
const _: [(); 1] = [(); core::mem::align_of::<cam_cmd_probe>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_cmd_probe, data_type)];
const _: [(); 1] = [(); core::mem::offset_of!(cam_cmd_probe, addr_type)];
const _: [(); 4] = [(); core::mem::offset_of!(cam_cmd_probe, reg_addr)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_cmd_probe, expected_data)];
const _: [(); 12] = [(); core::mem::offset_of!(cam_cmd_probe, data_mask)];
const _: [(); 18] = [(); core::mem::offset_of!(cam_cmd_probe, reserved)];

// kernel-abi | clang sizeof=72 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cam_cmd_probe_v2 {
    pub data_type: u8, // offset=0
    pub addr_type: u8, // offset=1
    _pad_0: [u8; 2],
    pub reg_addr: u32, // offset=4
    pub expected_data: u32, // offset=8
    pub data_mask: u32, // offset=12
    _pad_1: [u8; 2],
    pub pipeline_delay: u16, // offset=18
    _pad_2: [u8; 4],
    pub sensor_name: [u8; 32], // offset=24
    pub reserved: [u32; 4], // offset=56
}
unsafe impl Sync for cam_cmd_probe_v2 {}
const _: [(); 72] = [(); core::mem::size_of::<cam_cmd_probe_v2>()];
const _: [(); 1] = [(); core::mem::align_of::<cam_cmd_probe_v2>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_cmd_probe_v2, data_type)];
const _: [(); 1] = [(); core::mem::offset_of!(cam_cmd_probe_v2, addr_type)];
const _: [(); 4] = [(); core::mem::offset_of!(cam_cmd_probe_v2, reg_addr)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_cmd_probe_v2, expected_data)];
const _: [(); 12] = [(); core::mem::offset_of!(cam_cmd_probe_v2, data_mask)];
const _: [(); 18] = [(); core::mem::offset_of!(cam_cmd_probe_v2, pipeline_delay)];
const _: [(); 24] = [(); core::mem::offset_of!(cam_cmd_probe_v2, sensor_name)];
const _: [(); 56] = [(); core::mem::offset_of!(cam_cmd_probe_v2, reserved)];

// kernel-abi | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cam_cmd_read {
    pub reg_data: u32, // offset=0
    _pad_0: [u8; 4],
}
unsafe impl Sync for cam_cmd_read {}
const _: [(); 8] = [(); core::mem::size_of::<cam_cmd_read>()];
const _: [(); 1] = [(); core::mem::align_of::<cam_cmd_read>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_cmd_read, reg_data)];

// kernel-abi | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cam_cmd_unconditional_wait {
    pub delay: i16, // offset=0
    _pad_0: [u8; 2],
    pub op_code: u8, // offset=4
    _pad_1: [u8; 3],
}
unsafe impl Sync for cam_cmd_unconditional_wait {}
const _: [(); 8] = [(); core::mem::size_of::<cam_cmd_unconditional_wait>()];
const _: [(); 1] = [(); core::mem::align_of::<cam_cmd_unconditional_wait>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_cmd_unconditional_wait, delay)];
const _: [(); 4] = [(); core::mem::offset_of!(cam_cmd_unconditional_wait, op_code)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_config_dev_cmd {
    _pad_0: [u8; 4],
    pub dev_handle: i32, // offset=4
    pub offset: u64, // offset=8
    pub packet_handle: u64, // offset=16
}
unsafe impl Sync for cam_config_dev_cmd {}
const _: [(); 24] = [(); core::mem::size_of::<cam_config_dev_cmd>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_config_dev_cmd>()];
const _: [(); 4] = [(); core::mem::offset_of!(cam_config_dev_cmd, dev_handle)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_config_dev_cmd, offset)];
const _: [(); 16] = [(); core::mem::offset_of!(cam_config_dev_cmd, packet_handle)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_control {
    pub op_code: u32, // offset=0
    pub size: u32, // offset=4
    pub handle_type: u32, // offset=8
    _pad_0: [u8; 4],
    pub handle: u64, // offset=16
}
unsafe impl Sync for cam_control {}
const _: [(); 24] = [(); core::mem::size_of::<cam_control>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_control>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_control, op_code)];
const _: [(); 4] = [(); core::mem::offset_of!(cam_control, size)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_control, handle_type)];
const _: [(); 16] = [(); core::mem::offset_of!(cam_control, handle)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_cpas_axi_per_path_bw_vote {
    _pad_0: [u8; 4],
    pub transac_type: u32, // offset=4
    pub path_data_type: u32, // offset=8
    _pad_1: [u8; 4],
    pub camnoc_bw: u64, // offset=16
    pub mnoc_ab_bw: u64, // offset=24
    pub mnoc_ib_bw: u64, // offset=32
}
unsafe impl Sync for cam_cpas_axi_per_path_bw_vote {}
const _: [(); 40] = [(); core::mem::size_of::<cam_cpas_axi_per_path_bw_vote>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_cpas_axi_per_path_bw_vote>()];
const _: [(); 4] = [(); core::mem::offset_of!(cam_cpas_axi_per_path_bw_vote, transac_type)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_cpas_axi_per_path_bw_vote, path_data_type)];
const _: [(); 16] = [(); core::mem::offset_of!(cam_cpas_axi_per_path_bw_vote, camnoc_bw)];
const _: [(); 24] = [(); core::mem::offset_of!(cam_cpas_axi_per_path_bw_vote, mnoc_ab_bw)];
const _: [(); 32] = [(); core::mem::offset_of!(cam_cpas_axi_per_path_bw_vote, mnoc_ib_bw)];

// kernel-abi | clang sizeof=44 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct cam_cpas_irq_data {
    _pad_0: [u8; 44],
}
unsafe impl Sync for cam_cpas_irq_data {}
const _: [(); 44] = [(); core::mem::size_of::<cam_cpas_irq_data>()];
const _: [(); 4] = [(); core::mem::align_of::<cam_cpas_irq_data>()];

// kernel-abi | clang sizeof=168 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_cpas_register_params {
    pub identifier: [u8; 128], // offset=0
    pub cell_index: u32, // offset=128
    _pad_0: [u8; 4],
    pub dev: *mut device, // offset=136
    pub userdata: *mut core::ffi::c_void, // offset=144
    pub cam_cpas_client_cb: Option<unsafe extern "C" fn(u32, *mut core::ffi::c_void, *mut cam_cpas_irq_data) -> bool>, // offset=152
    pub client_handle: u32, // offset=160
    _pad_1: [u8; 4],
}
unsafe impl Sync for cam_cpas_register_params {}
const _: [(); 168] = [(); core::mem::size_of::<cam_cpas_register_params>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_cpas_register_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_cpas_register_params, identifier)];
const _: [(); 128] = [(); core::mem::offset_of!(cam_cpas_register_params, cell_index)];
const _: [(); 136] = [(); core::mem::offset_of!(cam_cpas_register_params, dev)];
const _: [(); 144] = [(); core::mem::offset_of!(cam_cpas_register_params, userdata)];
const _: [(); 152] = [(); core::mem::offset_of!(cam_cpas_register_params, cam_cpas_client_cb)];
const _: [(); 160] = [(); core::mem::offset_of!(cam_cpas_register_params, client_handle)];

// module-local | clang sizeof=28 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_cphy_dphy_status_reg_params_t {
    pub csiphy_3ph_status0_offset: u32, // offset=0
    pub csiphy_2ph_status0_offset: u32, // offset=4
    pub refgen_status_offset: u32, // offset=8
    pub cphy_lane_status: [u32; 3], // offset=12
    pub csiphy_3ph_status_size: u16, // offset=24
    pub csiphy_2ph_status_size: u16, // offset=26
}
unsafe impl Sync for cam_cphy_dphy_status_reg_params_t {}
const _: [(); 28] = [(); core::mem::size_of::<cam_cphy_dphy_status_reg_params_t>()];
const _: [(); 4] = [(); core::mem::align_of::<cam_cphy_dphy_status_reg_params_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_cphy_dphy_status_reg_params_t, csiphy_3ph_status0_offset)];
const _: [(); 4] = [(); core::mem::offset_of!(cam_cphy_dphy_status_reg_params_t, csiphy_2ph_status0_offset)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_cphy_dphy_status_reg_params_t, refgen_status_offset)];
const _: [(); 12] = [(); core::mem::offset_of!(cam_cphy_dphy_status_reg_params_t, cphy_lane_status)];
const _: [(); 24] = [(); core::mem::offset_of!(cam_cphy_dphy_status_reg_params_t, csiphy_3ph_status_size)];
const _: [(); 26] = [(); core::mem::offset_of!(cam_cphy_dphy_status_reg_params_t, csiphy_2ph_status_size)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_create_dev_hdl {
    pub session_hdl: i32, // offset=0
    pub v4l2_sub_dev_flag: i32, // offset=4
    pub media_entity_flag: i32, // offset=8
    _pad_0: [u8; 4],
    pub dev_id: u64, // offset=16
    pub ops: *mut core::ffi::c_void, // offset=24
    pub r#priv: *mut core::ffi::c_void, // offset=32
}
unsafe impl Sync for cam_create_dev_hdl {}
const _: [(); 40] = [(); core::mem::size_of::<cam_create_dev_hdl>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_create_dev_hdl>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_create_dev_hdl, session_hdl)];
const _: [(); 4] = [(); core::mem::offset_of!(cam_create_dev_hdl, v4l2_sub_dev_flag)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_create_dev_hdl, media_entity_flag)];
const _: [(); 16] = [(); core::mem::offset_of!(cam_create_dev_hdl, dev_id)];
const _: [(); 24] = [(); core::mem::offset_of!(cam_create_dev_hdl, ops)];
const _: [(); 32] = [(); core::mem::offset_of!(cam_create_dev_hdl, r#priv)];

// kernel-abi | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cam_csiphy_acquire_dev_info {
    pub combo_mode: u32, // offset=0
    pub cphy_dphy_combo_mode: u16, // offset=4
    pub csiphy_3phase: u8, // offset=6
    _pad_0: [u8; 1],
}
unsafe impl Sync for cam_csiphy_acquire_dev_info {}
const _: [(); 8] = [(); core::mem::size_of::<cam_csiphy_acquire_dev_info>()];
const _: [(); 1] = [(); core::mem::align_of::<cam_csiphy_acquire_dev_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_csiphy_acquire_dev_info, combo_mode)];
const _: [(); 4] = [(); core::mem::offset_of!(cam_csiphy_acquire_dev_info, cphy_dphy_combo_mode)];
const _: [(); 6] = [(); core::mem::offset_of!(cam_csiphy_acquire_dev_info, csiphy_3phase)];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_csiphy_aon_sel_params_t {
    pub aon_cam_sel_offset: [u32; 2], // offset=0
    pub cam_sel_mask: u32, // offset=8
    pub mclk_sel_mask: u32, // offset=12
}
unsafe impl Sync for cam_csiphy_aon_sel_params_t {}
const _: [(); 16] = [(); core::mem::size_of::<cam_csiphy_aon_sel_params_t>()];
const _: [(); 4] = [(); core::mem::align_of::<cam_csiphy_aon_sel_params_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_csiphy_aon_sel_params_t, aon_cam_sel_offset)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_csiphy_aon_sel_params_t, cam_sel_mask)];
const _: [(); 12] = [(); core::mem::offset_of!(cam_csiphy_aon_sel_params_t, mclk_sel_mask)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_csiphy_aux_settings_params {
    pub data_rate_aux_mask: u64, // offset=0
    _pad_0: [u8; 16],
}
unsafe impl Sync for cam_csiphy_aux_settings_params {}
const _: [(); 24] = [(); core::mem::size_of::<cam_csiphy_aux_settings_params>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_csiphy_aux_settings_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_csiphy_aux_settings_params, data_rate_aux_mask)];

// kernel-abi | clang sizeof=32 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_csiphy_cdr_sweep_params {
    pub cdr_tolerance: u32, // offset=0
    pub tolerance_op_type: u32, // offset=4
    pub configured_cdr: u32, // offset=8
    _pad_0: [u8; 20],
}
unsafe impl Sync for cam_csiphy_cdr_sweep_params {}
const _: [(); 32] = [(); core::mem::size_of::<cam_csiphy_cdr_sweep_params>()];
const _: [(); 4] = [(); core::mem::align_of::<cam_csiphy_cdr_sweep_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_csiphy_cdr_sweep_params, cdr_tolerance)];
const _: [(); 4] = [(); core::mem::offset_of!(cam_csiphy_cdr_sweep_params, tolerance_op_type)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_csiphy_cdr_sweep_params, configured_cdr)];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_csiphy_dev_cdr_sweep_params {
    pub cdr_tolerance: u32, // offset=0
    pub tolerance_op_type: u32, // offset=4
    pub cdr_sweep_enabled: bool, // offset=8
    _pad_0: [u8; 3],
}
unsafe impl Sync for cam_csiphy_dev_cdr_sweep_params {}
const _: [(); 12] = [(); core::mem::size_of::<cam_csiphy_dev_cdr_sweep_params>()];
const _: [(); 4] = [(); core::mem::align_of::<cam_csiphy_dev_cdr_sweep_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_csiphy_dev_cdr_sweep_params, cdr_tolerance)];
const _: [(); 4] = [(); core::mem::offset_of!(cam_csiphy_dev_cdr_sweep_params, tolerance_op_type)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_csiphy_dev_cdr_sweep_params, cdr_sweep_enabled)];

// kernel-abi | clang sizeof=24 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cam_csiphy_info {
    _pad_0: [u8; 2],
    pub lane_assign: u16, // offset=2
    pub mipi_flags: u16, // offset=4
    pub lane_cnt: u8, // offset=6
    pub secure_mode: u8, // offset=7
    pub settle_time: u64, // offset=8
    pub data_rate: u64, // offset=16
}
unsafe impl Sync for cam_csiphy_info {}
const _: [(); 24] = [(); core::mem::size_of::<cam_csiphy_info>()];
const _: [(); 1] = [(); core::mem::align_of::<cam_csiphy_info>()];
const _: [(); 2] = [(); core::mem::offset_of!(cam_csiphy_info, lane_assign)];
const _: [(); 4] = [(); core::mem::offset_of!(cam_csiphy_info, mipi_flags)];
const _: [(); 6] = [(); core::mem::offset_of!(cam_csiphy_info, lane_cnt)];
const _: [(); 7] = [(); core::mem::offset_of!(cam_csiphy_info, secure_mode)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_csiphy_info, settle_time)];
const _: [(); 16] = [(); core::mem::offset_of!(cam_csiphy_info, data_rate)];

// kernel-abi | clang sizeof=56 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cam_csiphy_info_v2 {
    _pad_0: [u8; 2],
    pub lane_assign: u16, // offset=2
    pub mipi_flags: u16, // offset=4
    pub lane_cnt: u8, // offset=6
    pub secure_mode: u8, // offset=7
    pub settle_time: u64, // offset=8
    pub data_rate: u64, // offset=16
    pub channel_type: u32, // offset=24
    pub num_valid_params: u32, // offset=28
    pub param_mask: u32, // offset=32
    pub params: [u32; 5], // offset=36
}
unsafe impl Sync for cam_csiphy_info_v2 {}
const _: [(); 56] = [(); core::mem::size_of::<cam_csiphy_info_v2>()];
const _: [(); 1] = [(); core::mem::align_of::<cam_csiphy_info_v2>()];
const _: [(); 2] = [(); core::mem::offset_of!(cam_csiphy_info_v2, lane_assign)];
const _: [(); 4] = [(); core::mem::offset_of!(cam_csiphy_info_v2, mipi_flags)];
const _: [(); 6] = [(); core::mem::offset_of!(cam_csiphy_info_v2, lane_cnt)];
const _: [(); 7] = [(); core::mem::offset_of!(cam_csiphy_info_v2, secure_mode)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_csiphy_info_v2, settle_time)];
const _: [(); 16] = [(); core::mem::offset_of!(cam_csiphy_info_v2, data_rate)];
const _: [(); 24] = [(); core::mem::offset_of!(cam_csiphy_info_v2, channel_type)];
const _: [(); 28] = [(); core::mem::offset_of!(cam_csiphy_info_v2, num_valid_params)];
const _: [(); 32] = [(); core::mem::offset_of!(cam_csiphy_info_v2, param_mask)];
const _: [(); 36] = [(); core::mem::offset_of!(cam_csiphy_info_v2, params)];

// module-local | clang sizeof=104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_csiphy_param {
    pub lane_assign: u16, // offset=0
    pub lane_cnt: u8, // offset=2
    pub secure_mode: u8, // offset=3
    pub lane_enable: u32, // offset=4
    pub settle_time: u64, // offset=8
    pub data_rate: u64, // offset=16
    pub csiphy_3phase: i32, // offset=24
    pub mipi_flags: u16, // offset=28
    _pad_0: [u8; 2],
    pub csiphy_cpas_cp_reg_mask: u64, // offset=32
    pub csiphy_phy_lane_sel_mask: u64, // offset=40
    pub hdl_data: csiphy_hdl_tbl, // offset=48
    pub secure_info: cam_csiphy_secure_info, // offset=56
    pub secure_info_updated: bool, // offset=80
    _pad_1: [u8; 3],
    pub conn_csid_idx: i32, // offset=84
    pub use_hw_client_voting: bool, // offset=88
    pub is_drv_config_en: bool, // offset=89
    _pad_2: [u8; 2],
    pub channel_type: u32, // offset=92
    pub t3_prepare: u32, // offset=96
    pub t3_preamble: u32, // offset=100
}
unsafe impl Sync for cam_csiphy_param {}
const _: [(); 104] = [(); core::mem::size_of::<cam_csiphy_param>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_csiphy_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_csiphy_param, lane_assign)];
const _: [(); 2] = [(); core::mem::offset_of!(cam_csiphy_param, lane_cnt)];
const _: [(); 3] = [(); core::mem::offset_of!(cam_csiphy_param, secure_mode)];
const _: [(); 4] = [(); core::mem::offset_of!(cam_csiphy_param, lane_enable)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_csiphy_param, settle_time)];
const _: [(); 16] = [(); core::mem::offset_of!(cam_csiphy_param, data_rate)];
const _: [(); 24] = [(); core::mem::offset_of!(cam_csiphy_param, csiphy_3phase)];
const _: [(); 28] = [(); core::mem::offset_of!(cam_csiphy_param, mipi_flags)];
const _: [(); 32] = [(); core::mem::offset_of!(cam_csiphy_param, csiphy_cpas_cp_reg_mask)];
const _: [(); 40] = [(); core::mem::offset_of!(cam_csiphy_param, csiphy_phy_lane_sel_mask)];
const _: [(); 48] = [(); core::mem::offset_of!(cam_csiphy_param, hdl_data)];
const _: [(); 56] = [(); core::mem::offset_of!(cam_csiphy_param, secure_info)];
const _: [(); 80] = [(); core::mem::offset_of!(cam_csiphy_param, secure_info_updated)];
const _: [(); 84] = [(); core::mem::offset_of!(cam_csiphy_param, conn_csid_idx)];
const _: [(); 88] = [(); core::mem::offset_of!(cam_csiphy_param, use_hw_client_voting)];
const _: [(); 89] = [(); core::mem::offset_of!(cam_csiphy_param, is_drv_config_en)];
const _: [(); 92] = [(); core::mem::offset_of!(cam_csiphy_param, channel_type)];
const _: [(); 96] = [(); core::mem::offset_of!(cam_csiphy_param, t3_prepare)];
const _: [(); 100] = [(); core::mem::offset_of!(cam_csiphy_param, t3_preamble)];

// kernel-abi | clang sizeof=16 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cam_csiphy_query_cap {
    pub slot_info: u32, // offset=0
    pub version: u32, // offset=4
    pub clk_lane: u32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for cam_csiphy_query_cap {}
const _: [(); 16] = [(); core::mem::size_of::<cam_csiphy_query_cap>()];
const _: [(); 1] = [(); core::mem::align_of::<cam_csiphy_query_cap>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_csiphy_query_cap, slot_info)];
const _: [(); 4] = [(); core::mem::offset_of!(cam_csiphy_query_cap, version)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_csiphy_query_cap, clk_lane)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_csiphy_secure_info {
    pub phy_lane_sel_mask: u32, // offset=0
    pub lane_assign: u32, // offset=4
    pub vc_mask: u64, // offset=8
    pub csid_hw_idx_mask: u32, // offset=16
    pub cdm_hw_idx_mask: u32, // offset=20
}
unsafe impl Sync for cam_csiphy_secure_info {}
const _: [(); 24] = [(); core::mem::size_of::<cam_csiphy_secure_info>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_csiphy_secure_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_csiphy_secure_info, phy_lane_sel_mask)];
const _: [(); 4] = [(); core::mem::offset_of!(cam_csiphy_secure_info, lane_assign)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_csiphy_secure_info, vc_mask)];
const _: [(); 16] = [(); core::mem::offset_of!(cam_csiphy_secure_info, csid_hw_idx_mask)];
const _: [(); 20] = [(); core::mem::offset_of!(cam_csiphy_secure_info, cdm_hw_idx_mask)];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_csiphy_xm_data_t {
    pub crc_threshold_divisor: u32, // offset=0
    pub crc_force_full_recovery: u32, // offset=4
    _pad_0: [u8; 4],
    pub auto_eq_enable: u32, // offset=12
}
unsafe impl Sync for cam_csiphy_xm_data_t {}
const _: [(); 16] = [(); core::mem::size_of::<cam_csiphy_xm_data_t>()];
const _: [(); 4] = [(); core::mem::align_of::<cam_csiphy_xm_data_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_csiphy_xm_data_t, crc_threshold_divisor)];
const _: [(); 4] = [(); core::mem::offset_of!(cam_csiphy_xm_data_t, crc_force_full_recovery)];
const _: [(); 12] = [(); core::mem::offset_of!(cam_csiphy_xm_data_t, auto_eq_enable)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_dev_res {
    pub list: list_head, // offset=0
    pub dev: *mut device, // offset=16
}
unsafe impl Sync for cam_dev_res {}
const _: [(); 24] = [(); core::mem::size_of::<cam_dev_res>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_dev_res>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_dev_res, list)];
const _: [(); 16] = [(); core::mem::offset_of!(cam_dev_res, dev)];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_eeprom_cmm_t {
    pub cmm_support: u32, // offset=0
    pub cmm_compression: u32, // offset=4
    pub cmm_offset: u32, // offset=8
    pub cmm_size: u32, // offset=12
}
unsafe impl Sync for cam_eeprom_cmm_t {}
const _: [(); 16] = [(); core::mem::size_of::<cam_eeprom_cmm_t>()];
const _: [(); 4] = [(); core::mem::align_of::<cam_eeprom_cmm_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_eeprom_cmm_t, cmm_support)];
const _: [(); 4] = [(); core::mem::offset_of!(cam_eeprom_cmm_t, cmm_compression)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_eeprom_cmm_t, cmm_offset)];
const _: [(); 12] = [(); core::mem::offset_of!(cam_eeprom_cmm_t, cmm_size)];

// module-local | clang sizeof=4152 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_eeprom_ctrl_t {
    pub device_name: [u8; 20], // offset=0
    _pad_0: [u8; 4],
    pub pdev: *mut platform_device, // offset=24
    pub spi: *mut spi_device, // offset=32
    pub eeprom_mutex: mutex, // offset=40
    pub soc_info: cam_hw_soc_info, // offset=64
    pub io_master_info: camera_io_master, // offset=3384
    pub gpio_num_info: *mut msm_camera_gpio_num_info, // offset=3448
    pub cci_i2c_master: u32, // offset=3456
    pub cci_num: u32, // offset=3460
    pub v4l2_dev_str: cam_subdev, // offset=3464
    pub is_i3c_device: bool, // offset=3936
    _pad_1: [u8; 7],
    pub bridge_intf: cam_eeprom_intf_params, // offset=3944
    pub eeprom_device_type: u32, // offset=4024
    pub cam_eeprom_state: u32, // offset=4028
    pub userspace_probe: bool, // offset=4032
    _pad_2: [u8; 7],
    pub cal_data: cam_eeprom_memory_block_t, // offset=4040
    pub is_multimodule_mode: u16, // offset=4072
    _pad_3: [u8; 6],
    pub wr_settings: i2c_settings_array, // offset=4080
    pub eebin_info: eebin_info, // offset=4128
    _pad_4: [u8; 4],
    pub cci_debug: *mut core::ffi::c_void, // offset=4144
}
unsafe impl Sync for cam_eeprom_ctrl_t {}
const _: [(); 4152] = [(); core::mem::size_of::<cam_eeprom_ctrl_t>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_eeprom_ctrl_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_eeprom_ctrl_t, device_name)];
const _: [(); 24] = [(); core::mem::offset_of!(cam_eeprom_ctrl_t, pdev)];
const _: [(); 32] = [(); core::mem::offset_of!(cam_eeprom_ctrl_t, spi)];
const _: [(); 40] = [(); core::mem::offset_of!(cam_eeprom_ctrl_t, eeprom_mutex)];
const _: [(); 64] = [(); core::mem::offset_of!(cam_eeprom_ctrl_t, soc_info)];
const _: [(); 3384] = [(); core::mem::offset_of!(cam_eeprom_ctrl_t, io_master_info)];
const _: [(); 3448] = [(); core::mem::offset_of!(cam_eeprom_ctrl_t, gpio_num_info)];
const _: [(); 3456] = [(); core::mem::offset_of!(cam_eeprom_ctrl_t, cci_i2c_master)];
const _: [(); 3460] = [(); core::mem::offset_of!(cam_eeprom_ctrl_t, cci_num)];
const _: [(); 3464] = [(); core::mem::offset_of!(cam_eeprom_ctrl_t, v4l2_dev_str)];
const _: [(); 3936] = [(); core::mem::offset_of!(cam_eeprom_ctrl_t, is_i3c_device)];
const _: [(); 3944] = [(); core::mem::offset_of!(cam_eeprom_ctrl_t, bridge_intf)];
const _: [(); 4024] = [(); core::mem::offset_of!(cam_eeprom_ctrl_t, eeprom_device_type)];
const _: [(); 4028] = [(); core::mem::offset_of!(cam_eeprom_ctrl_t, cam_eeprom_state)];
const _: [(); 4032] = [(); core::mem::offset_of!(cam_eeprom_ctrl_t, userspace_probe)];
const _: [(); 4040] = [(); core::mem::offset_of!(cam_eeprom_ctrl_t, cal_data)];
const _: [(); 4072] = [(); core::mem::offset_of!(cam_eeprom_ctrl_t, is_multimodule_mode)];
const _: [(); 4080] = [(); core::mem::offset_of!(cam_eeprom_ctrl_t, wr_settings)];
const _: [(); 4128] = [(); core::mem::offset_of!(cam_eeprom_ctrl_t, eebin_info)];
const _: [(); 4144] = [(); core::mem::offset_of!(cam_eeprom_ctrl_t, cci_debug)];

// module-local | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_eeprom_i2c_info_t {
    pub slave_addr: u16, // offset=0
    pub i2c_freq_mode: u8, // offset=2
    _pad_0: [u8; 1],
}
unsafe impl Sync for cam_eeprom_i2c_info_t {}
const _: [(); 4] = [(); core::mem::size_of::<cam_eeprom_i2c_info_t>()];
const _: [(); 2] = [(); core::mem::align_of::<cam_eeprom_i2c_info_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_eeprom_i2c_info_t, slave_addr)];
const _: [(); 2] = [(); core::mem::offset_of!(cam_eeprom_i2c_info_t, i2c_freq_mode)];

// module-local | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_eeprom_intf_params {
    pub device_hdl: i32, // offset=0
    pub session_hdl: i32, // offset=4
    pub link_hdl: i32, // offset=8
    _pad_0: [u8; 4],
    pub ops: cam_req_mgr_kmd_ops, // offset=16
    pub crm_cb: *mut cam_req_mgr_crm_cb, // offset=72
}
unsafe impl Sync for cam_eeprom_intf_params {}
const _: [(); 80] = [(); core::mem::size_of::<cam_eeprom_intf_params>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_eeprom_intf_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_eeprom_intf_params, device_hdl)];
const _: [(); 4] = [(); core::mem::offset_of!(cam_eeprom_intf_params, session_hdl)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_eeprom_intf_params, link_hdl)];
const _: [(); 16] = [(); core::mem::offset_of!(cam_eeprom_intf_params, ops)];
const _: [(); 72] = [(); core::mem::offset_of!(cam_eeprom_intf_params, crm_cb)];

// module-local | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_eeprom_map_t {
    pub valid_size: u32, // offset=0
    pub addr: u32, // offset=4
    pub addr_type: u32, // offset=8
    pub data: u32, // offset=12
    pub data_type: u32, // offset=16
    pub delay: u32, // offset=20
}
unsafe impl Sync for cam_eeprom_map_t {}
const _: [(); 24] = [(); core::mem::size_of::<cam_eeprom_map_t>()];
const _: [(); 4] = [(); core::mem::align_of::<cam_eeprom_map_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_eeprom_map_t, valid_size)];
const _: [(); 4] = [(); core::mem::offset_of!(cam_eeprom_map_t, addr)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_eeprom_map_t, addr_type)];
const _: [(); 12] = [(); core::mem::offset_of!(cam_eeprom_map_t, data)];
const _: [(); 16] = [(); core::mem::offset_of!(cam_eeprom_map_t, data_type)];
const _: [(); 20] = [(); core::mem::offset_of!(cam_eeprom_map_t, delay)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_eeprom_memory_block_t {
    pub map: *mut cam_eeprom_memory_map_t, // offset=0
    pub num_map: u32, // offset=8
    _pad_0: [u8; 4],
    pub mapdata: *mut u8, // offset=16
    pub num_data: u32, // offset=24
    _pad_1: [u8; 4],
}
unsafe impl Sync for cam_eeprom_memory_block_t {}
const _: [(); 32] = [(); core::mem::size_of::<cam_eeprom_memory_block_t>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_eeprom_memory_block_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_eeprom_memory_block_t, map)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_eeprom_memory_block_t, num_map)];
const _: [(); 16] = [(); core::mem::offset_of!(cam_eeprom_memory_block_t, mapdata)];
const _: [(); 24] = [(); core::mem::offset_of!(cam_eeprom_memory_block_t, num_data)];

// module-local | clang sizeof=100 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_eeprom_memory_map_t {
    pub page: cam_eeprom_map_t, // offset=0
    pub pageen: cam_eeprom_map_t, // offset=24
    pub poll: cam_eeprom_map_t, // offset=48
    pub mem: cam_eeprom_map_t, // offset=72
    pub saddr: u32, // offset=96
}
unsafe impl Sync for cam_eeprom_memory_map_t {}
const _: [(); 100] = [(); core::mem::size_of::<cam_eeprom_memory_map_t>()];
const _: [(); 4] = [(); core::mem::align_of::<cam_eeprom_memory_map_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_eeprom_memory_map_t, page)];
const _: [(); 24] = [(); core::mem::offset_of!(cam_eeprom_memory_map_t, pageen)];
const _: [(); 48] = [(); core::mem::offset_of!(cam_eeprom_memory_map_t, poll)];
const _: [(); 72] = [(); core::mem::offset_of!(cam_eeprom_memory_map_t, mem)];
const _: [(); 96] = [(); core::mem::offset_of!(cam_eeprom_memory_map_t, saddr)];

// kernel-abi | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cam_eeprom_query_cap_t {
    pub slot_info: u32, // offset=0
    pub eeprom_kernel_probe: u16, // offset=4
    pub is_multimodule_mode: u16, // offset=6
}
unsafe impl Sync for cam_eeprom_query_cap_t {}
const _: [(); 8] = [(); core::mem::size_of::<cam_eeprom_query_cap_t>()];
const _: [(); 1] = [(); core::mem::align_of::<cam_eeprom_query_cap_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_eeprom_query_cap_t, slot_info)];
const _: [(); 4] = [(); core::mem::offset_of!(cam_eeprom_query_cap_t, eeprom_kernel_probe)];
const _: [(); 6] = [(); core::mem::offset_of!(cam_eeprom_query_cap_t, is_multimodule_mode)];

// module-local | clang sizeof=120 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_eeprom_soc_private {
    pub eeprom_name: *const u8, // offset=0
    pub i2c_info: cam_eeprom_i2c_info_t, // offset=8
    _pad_0: [u8; 4],
    pub power_info: cam_sensor_power_ctrl_t, // offset=16
    pub cmm_data: cam_eeprom_cmm_t, // offset=104
}
unsafe impl Sync for cam_eeprom_soc_private {}
const _: [(); 120] = [(); core::mem::size_of::<cam_eeprom_soc_private>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_eeprom_soc_private>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_eeprom_soc_private, eeprom_name)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_eeprom_soc_private, i2c_info)];
const _: [(); 16] = [(); core::mem::offset_of!(cam_eeprom_soc_private, power_info)];
const _: [(); 104] = [(); core::mem::offset_of!(cam_eeprom_soc_private, cmm_data)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_flash_common_attr {
    pub is_settings_valid: bool, // offset=0
    _pad_0: [u8; 7],
    pub request_id: u64, // offset=8
    pub count: u32, // offset=16
    pub cmd_type: u8, // offset=20
    _pad_1: [u8; 3],
}
unsafe impl Sync for cam_flash_common_attr {}
const _: [(); 24] = [(); core::mem::size_of::<cam_flash_common_attr>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_flash_common_attr>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_flash_common_attr, is_settings_valid)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_flash_common_attr, request_id)];
const _: [(); 16] = [(); core::mem::offset_of!(cam_flash_common_attr, count)];
const _: [(); 20] = [(); core::mem::offset_of!(cam_flash_common_attr, cmd_type)];

// module-local | clang sizeof=6488 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_flash_ctrl {
    pub device_name: [u8; 20], // offset=0
    _pad_0: [u8; 4],
    pub soc_info: cam_hw_soc_info, // offset=24
    pub pdev: *mut platform_device, // offset=3344
    pub power_info: cam_sensor_power_ctrl_t, // offset=3352
    pub per_frame: [cam_flash_frame_setting; 32], // offset=3440
    pub nrt_info: cam_flash_frame_setting, // offset=5232
    pub of_node: *mut device_node, // offset=5288
    pub v4l2_dev_str: cam_subdev, // offset=5296
    pub bridge_intf: cam_flash_intf_params, // offset=5768
    pub flash_init_setting: cam_flash_init_packet, // offset=5848
    pub switch_trigger: *mut led_trigger, // offset=5880
    pub flash_num_sources: u32, // offset=5888
    pub torch_num_sources: u32, // offset=5892
    pub flash_mutex: mutex, // offset=5896
    pub flash_state: u32, // offset=5920
    pub flash_type: u8, // offset=5924
    pub is_regulator_enabled: bool, // offset=5925
    _pad_1: [u8; 2],
    pub func_tbl: cam_flash_func_tbl, // offset=5928
    pub flash_trigger: [*mut led_trigger; 2], // offset=5960
    pub torch_trigger: [*mut led_trigger; 2], // offset=5976
    pub cci_i2c_master: u32, // offset=5992
    pub cci_num: u32, // offset=5996
    pub io_master_info: camera_io_master, // offset=6000
    pub i2c_data: i2c_data_settings, // offset=6064
    pub last_flush_req: u32, // offset=6480
    _pad_2: [u8; 4],
}
unsafe impl Sync for cam_flash_ctrl {}
const _: [(); 6488] = [(); core::mem::size_of::<cam_flash_ctrl>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_flash_ctrl>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_flash_ctrl, device_name)];
const _: [(); 24] = [(); core::mem::offset_of!(cam_flash_ctrl, soc_info)];
const _: [(); 3344] = [(); core::mem::offset_of!(cam_flash_ctrl, pdev)];
const _: [(); 3352] = [(); core::mem::offset_of!(cam_flash_ctrl, power_info)];
const _: [(); 3440] = [(); core::mem::offset_of!(cam_flash_ctrl, per_frame)];
const _: [(); 5232] = [(); core::mem::offset_of!(cam_flash_ctrl, nrt_info)];
const _: [(); 5288] = [(); core::mem::offset_of!(cam_flash_ctrl, of_node)];
const _: [(); 5296] = [(); core::mem::offset_of!(cam_flash_ctrl, v4l2_dev_str)];
const _: [(); 5768] = [(); core::mem::offset_of!(cam_flash_ctrl, bridge_intf)];
const _: [(); 5848] = [(); core::mem::offset_of!(cam_flash_ctrl, flash_init_setting)];
const _: [(); 5880] = [(); core::mem::offset_of!(cam_flash_ctrl, switch_trigger)];
const _: [(); 5888] = [(); core::mem::offset_of!(cam_flash_ctrl, flash_num_sources)];
const _: [(); 5892] = [(); core::mem::offset_of!(cam_flash_ctrl, torch_num_sources)];
const _: [(); 5896] = [(); core::mem::offset_of!(cam_flash_ctrl, flash_mutex)];
const _: [(); 5920] = [(); core::mem::offset_of!(cam_flash_ctrl, flash_state)];
const _: [(); 5924] = [(); core::mem::offset_of!(cam_flash_ctrl, flash_type)];
const _: [(); 5925] = [(); core::mem::offset_of!(cam_flash_ctrl, is_regulator_enabled)];
const _: [(); 5928] = [(); core::mem::offset_of!(cam_flash_ctrl, func_tbl)];
const _: [(); 5960] = [(); core::mem::offset_of!(cam_flash_ctrl, flash_trigger)];
const _: [(); 5976] = [(); core::mem::offset_of!(cam_flash_ctrl, torch_trigger)];
const _: [(); 5992] = [(); core::mem::offset_of!(cam_flash_ctrl, cci_i2c_master)];
const _: [(); 5996] = [(); core::mem::offset_of!(cam_flash_ctrl, cci_num)];
const _: [(); 6000] = [(); core::mem::offset_of!(cam_flash_ctrl, io_master_info)];
const _: [(); 6064] = [(); core::mem::offset_of!(cam_flash_ctrl, i2c_data)];
const _: [(); 6480] = [(); core::mem::offset_of!(cam_flash_ctrl, last_flush_req)];

// module-local | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_flash_frame_setting {
    pub cmn_attr: cam_flash_common_attr, // offset=0
    pub num_iterations: u16, // offset=24
    pub led_on_delay_ms: u16, // offset=26
    pub led_off_delay_ms: u16, // offset=28
    pub opcode: i8, // offset=30
    _pad_0: [u8; 1],
    pub led_current_ma: [u32; 2], // offset=32
    pub flash_active_time_ms: u64, // offset=40
    pub flash_on_wait_time_ms: u64, // offset=48
}
unsafe impl Sync for cam_flash_frame_setting {}
const _: [(); 56] = [(); core::mem::size_of::<cam_flash_frame_setting>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_flash_frame_setting>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_flash_frame_setting, cmn_attr)];
const _: [(); 24] = [(); core::mem::offset_of!(cam_flash_frame_setting, num_iterations)];
const _: [(); 26] = [(); core::mem::offset_of!(cam_flash_frame_setting, led_on_delay_ms)];
const _: [(); 28] = [(); core::mem::offset_of!(cam_flash_frame_setting, led_off_delay_ms)];
const _: [(); 30] = [(); core::mem::offset_of!(cam_flash_frame_setting, opcode)];
const _: [(); 32] = [(); core::mem::offset_of!(cam_flash_frame_setting, led_current_ma)];
const _: [(); 40] = [(); core::mem::offset_of!(cam_flash_frame_setting, flash_active_time_ms)];
const _: [(); 48] = [(); core::mem::offset_of!(cam_flash_frame_setting, flash_on_wait_time_ms)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_flash_func_tbl {
    pub parser: Option<unsafe extern "C" fn(*mut cam_flash_ctrl, *mut core::ffi::c_void) -> i32>, // offset=0
    pub apply_setting: Option<unsafe extern "C" fn(*mut cam_flash_ctrl, u64) -> i32>, // offset=8
    pub power_ops: Option<unsafe extern "C" fn(*mut cam_flash_ctrl, bool) -> i32>, // offset=16
    pub flush_req: Option<unsafe extern "C" fn(*mut cam_flash_ctrl, u32, u64) -> i32>, // offset=24
}
unsafe impl Sync for cam_flash_func_tbl {}
const _: [(); 32] = [(); core::mem::size_of::<cam_flash_func_tbl>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_flash_func_tbl>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_flash_func_tbl, parser)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_flash_func_tbl, apply_setting)];
const _: [(); 16] = [(); core::mem::offset_of!(cam_flash_func_tbl, power_ops)];
const _: [(); 24] = [(); core::mem::offset_of!(cam_flash_func_tbl, flush_req)];

// kernel-abi | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cam_flash_init {
    pub flash_type: u32, // offset=0
    _pad_0: [u8; 1],
    pub cmd_type: u8, // offset=5
    _pad_1: [u8; 2],
}
unsafe impl Sync for cam_flash_init {}
const _: [(); 8] = [(); core::mem::size_of::<cam_flash_init>()];
const _: [(); 1] = [(); core::mem::align_of::<cam_flash_init>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_flash_init, flash_type)];
const _: [(); 5] = [(); core::mem::offset_of!(cam_flash_init, cmd_type)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_flash_init_packet {
    pub cmn_attr: cam_flash_common_attr, // offset=0
    pub flash_type: u32, // offset=24
    _pad_0: [u8; 4],
}
unsafe impl Sync for cam_flash_init_packet {}
const _: [(); 32] = [(); core::mem::size_of::<cam_flash_init_packet>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_flash_init_packet>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_flash_init_packet, cmn_attr)];
const _: [(); 24] = [(); core::mem::offset_of!(cam_flash_init_packet, flash_type)];

// module-local | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_flash_intf_params {
    pub device_hdl: i32, // offset=0
    pub session_hdl: i32, // offset=4
    pub link_hdl: i32, // offset=8
    _pad_0: [u8; 4],
    pub ops: cam_req_mgr_kmd_ops, // offset=16
    pub crm_cb: *mut cam_req_mgr_crm_cb, // offset=72
}
unsafe impl Sync for cam_flash_intf_params {}
const _: [(); 80] = [(); core::mem::size_of::<cam_flash_intf_params>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_flash_intf_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_flash_intf_params, device_hdl)];
const _: [(); 4] = [(); core::mem::offset_of!(cam_flash_intf_params, session_hdl)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_flash_intf_params, link_hdl)];
const _: [(); 16] = [(); core::mem::offset_of!(cam_flash_intf_params, ops)];
const _: [(); 72] = [(); core::mem::offset_of!(cam_flash_intf_params, crm_cb)];

// module-local | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_flash_private_soc {
    pub switch_trigger_name: *const u8, // offset=0
    pub flash_trigger_name: [*const u8; 2], // offset=8
    pub flash_op_current: [u32; 2], // offset=24
    pub flash_max_current: [u32; 2], // offset=32
    pub flash_max_duration: [u32; 2], // offset=40
    pub torch_trigger_name: [*const u8; 2], // offset=48
    pub torch_op_current: [u32; 2], // offset=64
    pub torch_max_current: [u32; 2], // offset=72
    pub is_wled_flash: bool, // offset=80
    _pad_0: [u8; 7],
}
unsafe impl Sync for cam_flash_private_soc {}
const _: [(); 88] = [(); core::mem::size_of::<cam_flash_private_soc>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_flash_private_soc>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_flash_private_soc, switch_trigger_name)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_flash_private_soc, flash_trigger_name)];
const _: [(); 24] = [(); core::mem::offset_of!(cam_flash_private_soc, flash_op_current)];
const _: [(); 32] = [(); core::mem::offset_of!(cam_flash_private_soc, flash_max_current)];
const _: [(); 40] = [(); core::mem::offset_of!(cam_flash_private_soc, flash_max_duration)];
const _: [(); 48] = [(); core::mem::offset_of!(cam_flash_private_soc, torch_trigger_name)];
const _: [(); 64] = [(); core::mem::offset_of!(cam_flash_private_soc, torch_op_current)];
const _: [(); 72] = [(); core::mem::offset_of!(cam_flash_private_soc, torch_max_current)];
const _: [(); 80] = [(); core::mem::offset_of!(cam_flash_private_soc, is_wled_flash)];

// kernel-abi | clang sizeof=28 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cam_flash_query_cap_info {
    pub slot_info: u32, // offset=0
    pub max_current_flash: [u32; 2], // offset=4
    pub max_duration_flash: [u32; 2], // offset=12
    pub max_current_torch: [u32; 2], // offset=20
}
unsafe impl Sync for cam_flash_query_cap_info {}
const _: [(); 28] = [(); core::mem::size_of::<cam_flash_query_cap_info>()];
const _: [(); 1] = [(); core::mem::align_of::<cam_flash_query_cap_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_flash_query_cap_info, slot_info)];
const _: [(); 4] = [(); core::mem::offset_of!(cam_flash_query_cap_info, max_current_flash)];
const _: [(); 12] = [(); core::mem::offset_of!(cam_flash_query_cap_info, max_duration_flash)];
const _: [(); 20] = [(); core::mem::offset_of!(cam_flash_query_cap_info, max_current_torch)];

// kernel-abi | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cam_flash_query_curr {
    _pad_0: [u8; 4],
    pub query_current_ma: u32, // offset=4
}
unsafe impl Sync for cam_flash_query_curr {}
const _: [(); 8] = [(); core::mem::size_of::<cam_flash_query_curr>()];
const _: [(); 1] = [(); core::mem::align_of::<cam_flash_query_curr>()];
const _: [(); 4] = [(); core::mem::offset_of!(cam_flash_query_curr, query_current_ma)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_flash_res {
    pub list: list_head, // offset=0
    pub name: *const u8, // offset=16
    pub trigger: *mut led_trigger, // offset=24
}
unsafe impl Sync for cam_flash_res {}
const _: [(); 32] = [(); core::mem::size_of::<cam_flash_res>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_flash_res>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_flash_res, list)];
const _: [(); 16] = [(); core::mem::offset_of!(cam_flash_res, name)];
const _: [(); 24] = [(); core::mem::offset_of!(cam_flash_res, trigger)];

// kernel-abi | clang sizeof=32 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cam_flash_set_on_off {
    pub count: u32, // offset=0
    pub opcode: u8, // offset=4
    _pad_0: [u8; 3],
    pub led_current_ma: [u32; 2], // offset=8
    pub time_on_duration_ns: u64, // offset=16
    pub led_on_wait_time_ns: u64, // offset=24
}
unsafe impl Sync for cam_flash_set_on_off {}
const _: [(); 32] = [(); core::mem::size_of::<cam_flash_set_on_off>()];
const _: [(); 1] = [(); core::mem::align_of::<cam_flash_set_on_off>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_flash_set_on_off, count)];
const _: [(); 4] = [(); core::mem::offset_of!(cam_flash_set_on_off, opcode)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_flash_set_on_off, led_current_ma)];
const _: [(); 16] = [(); core::mem::offset_of!(cam_flash_set_on_off, time_on_duration_ns)];
const _: [(); 24] = [(); core::mem::offset_of!(cam_flash_set_on_off, led_on_wait_time_ns)];

// kernel-abi | clang sizeof=24 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cam_flash_set_rer {
    pub count: u32, // offset=0
    pub opcode: u8, // offset=4
    _pad_0: [u8; 1],
    pub num_iteration: u16, // offset=6
    pub led_on_delay_ms: u32, // offset=8
    pub led_off_delay_ms: u32, // offset=12
    pub led_current_ma: [u32; 2], // offset=16
}
unsafe impl Sync for cam_flash_set_rer {}
const _: [(); 24] = [(); core::mem::size_of::<cam_flash_set_rer>()];
const _: [(); 1] = [(); core::mem::align_of::<cam_flash_set_rer>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_flash_set_rer, count)];
const _: [(); 4] = [(); core::mem::offset_of!(cam_flash_set_rer, opcode)];
const _: [(); 6] = [(); core::mem::offset_of!(cam_flash_set_rer, num_iteration)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_flash_set_rer, led_on_delay_ms)];
const _: [(); 12] = [(); core::mem::offset_of!(cam_flash_set_rer, led_off_delay_ms)];
const _: [(); 16] = [(); core::mem::offset_of!(cam_flash_set_rer, led_current_ma)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_gpio_res {
    pub list: list_head, // offset=0
    pub dev_list: list_head, // offset=16
    pub gpio: u32, // offset=32
    pub power_on_count: i32, // offset=36
}
unsafe impl Sync for cam_gpio_res {}
const _: [(); 40] = [(); core::mem::size_of::<cam_gpio_res>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_gpio_res>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_gpio_res, list)];
const _: [(); 16] = [(); core::mem::offset_of!(cam_gpio_res, dev_list)];
const _: [(); 32] = [(); core::mem::offset_of!(cam_gpio_res, gpio)];
const _: [(); 36] = [(); core::mem::offset_of!(cam_gpio_res, power_on_count)];

// kernel-abi | clang sizeof=3320 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_hw_soc_info {
    pub pdev: *mut platform_device, // offset=0
    pub dev: *mut device, // offset=8
    _pad_0: [u8; 4],
    pub index: u32, // offset=20
    pub dev_name: *const u8, // offset=24
    _pad_1: [u8; 72],
    pub irq_count: u32, // offset=104
    _pad_2: [u8; 116],
    pub mem_block: [*mut resource; 8], // offset=224
    pub reg_map: [cam_soc_reg_map; 8], // offset=288
    _pad_3: [u8; 8],
    pub num_rgltr: u32, // offset=488
    _pad_4: [u8; 4],
    pub rgltr_name: [*const u8; 10], // offset=496
    _pad_5: [u8; 4],
    pub rgltr_min_volt: [u32; 10], // offset=580
    pub rgltr_max_volt: [u32; 10], // offset=620
    pub rgltr_op_mode: [u32; 10], // offset=660
    _pad_6: [u8; 44],
    pub rgltr: [*mut regulator; 10], // offset=744
    pub rgltr_delay: [u32; 10], // offset=824
    _pad_7: [u8; 4],
    pub num_clk: u32, // offset=868
    pub clk_name: [*const u8; 32], // offset=872
    pub clk: [*mut clk; 32], // offset=1128
    pub clk_rate: [[i32; 32]; 9], // offset=1384
    _pad_8: [u8; 136],
    pub src_clk_idx: i32, // offset=2672
    _pad_9: [u8; 4],
    pub applied_src_clk_rates: cam_soc_util_clk_rates, // offset=2680
    pub clk_level_valid: [bool; 9], // offset=2736
    _pad_10: [u8; 3],
    pub lowest_clk_level: u32, // offset=2748
    _pad_11: [u8; 320],
    pub is_clk_drv_en: bool, // offset=3072
    _pad_12: [u8; 7],
    pub gpio_data: *mut cam_soc_gpio_data, // offset=3080
    _pad_13: [u8; 80],
    pub soc_private: *mut core::ffi::c_void, // offset=3168
    _pad_14: [u8; 144],
}
unsafe impl Sync for cam_hw_soc_info {}
const _: [(); 3320] = [(); core::mem::size_of::<cam_hw_soc_info>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_hw_soc_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_hw_soc_info, pdev)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_hw_soc_info, dev)];
const _: [(); 20] = [(); core::mem::offset_of!(cam_hw_soc_info, index)];
const _: [(); 24] = [(); core::mem::offset_of!(cam_hw_soc_info, dev_name)];
const _: [(); 104] = [(); core::mem::offset_of!(cam_hw_soc_info, irq_count)];
const _: [(); 224] = [(); core::mem::offset_of!(cam_hw_soc_info, mem_block)];
const _: [(); 288] = [(); core::mem::offset_of!(cam_hw_soc_info, reg_map)];
const _: [(); 488] = [(); core::mem::offset_of!(cam_hw_soc_info, num_rgltr)];
const _: [(); 496] = [(); core::mem::offset_of!(cam_hw_soc_info, rgltr_name)];
const _: [(); 580] = [(); core::mem::offset_of!(cam_hw_soc_info, rgltr_min_volt)];
const _: [(); 620] = [(); core::mem::offset_of!(cam_hw_soc_info, rgltr_max_volt)];
const _: [(); 660] = [(); core::mem::offset_of!(cam_hw_soc_info, rgltr_op_mode)];
const _: [(); 744] = [(); core::mem::offset_of!(cam_hw_soc_info, rgltr)];
const _: [(); 824] = [(); core::mem::offset_of!(cam_hw_soc_info, rgltr_delay)];
const _: [(); 868] = [(); core::mem::offset_of!(cam_hw_soc_info, num_clk)];
const _: [(); 872] = [(); core::mem::offset_of!(cam_hw_soc_info, clk_name)];
const _: [(); 1128] = [(); core::mem::offset_of!(cam_hw_soc_info, clk)];
const _: [(); 1384] = [(); core::mem::offset_of!(cam_hw_soc_info, clk_rate)];
const _: [(); 2672] = [(); core::mem::offset_of!(cam_hw_soc_info, src_clk_idx)];
const _: [(); 2680] = [(); core::mem::offset_of!(cam_hw_soc_info, applied_src_clk_rates)];
const _: [(); 2736] = [(); core::mem::offset_of!(cam_hw_soc_info, clk_level_valid)];
const _: [(); 2748] = [(); core::mem::offset_of!(cam_hw_soc_info, lowest_clk_level)];
const _: [(); 3072] = [(); core::mem::offset_of!(cam_hw_soc_info, is_clk_drv_en)];
const _: [(); 3080] = [(); core::mem::offset_of!(cam_hw_soc_info, gpio_data)];
const _: [(); 3168] = [(); core::mem::offset_of!(cam_hw_soc_info, soc_private)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_i3c_eeprom_data {
    pub e_ctrl: *mut cam_eeprom_ctrl_t, // offset=0
    pub probe_complete: completion, // offset=8
}
unsafe impl Sync for cam_i3c_eeprom_data {}
const _: [(); 40] = [(); core::mem::size_of::<cam_i3c_eeprom_data>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_i3c_eeprom_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_i3c_eeprom_data, e_ctrl)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_i3c_eeprom_data, probe_complete)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_i3c_ois_data {
    pub o_ctrl: *mut cam_ois_ctrl_t, // offset=0
    pub probe_complete: completion, // offset=8
}
unsafe impl Sync for cam_i3c_ois_data {}
const _: [(); 40] = [(); core::mem::size_of::<cam_i3c_ois_data>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_i3c_ois_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_i3c_ois_data, o_ctrl)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_i3c_ois_data, probe_complete)];

// module-local | clang sizeof=5136 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_ois_ctrl_t {
    pub device_name: [u8; 20], // offset=0
    _pad_0: [u8; 4],
    pub pdev: *mut platform_device, // offset=24
    pub ois_mutex: mutex, // offset=32
    pub soc_info: cam_hw_soc_info, // offset=56
    pub io_master_info: camera_io_master, // offset=3376
    pub cci_i2c_master: u32, // offset=3440
    pub cci_num: u32, // offset=3444
    pub v4l2_dev_str: cam_subdev, // offset=3448
    pub is_i3c_device: bool, // offset=3920
    _pad_1: [u8; 7],
    pub bridge_intf: cam_ois_intf_params, // offset=3928
    pub i2c_fwinit_data: i2c_settings_array, // offset=4008
    pub i2c_init_data: i2c_settings_array, // offset=4056
    pub i2c_calib_data: i2c_settings_array, // offset=4104
    pub i2c_postinit_data: i2c_settings_array, // offset=4152
    pub i2c_mode_data: i2c_settings_array, // offset=4200
    pub i2c_time_data: i2c_settings_array, // offset=4248
    pub ois_device_type: u32, // offset=4296
    pub cam_ois_state: u32, // offset=4300
    pub ois_name: [u8; 64], // offset=4304
    pub ois_fw_flag: u8, // offset=4368
    pub is_ois_calib: u8, // offset=4369
    pub opcode: cam_ois_opcode, // offset=4370
    pub fw_info: cam_cmd_ois_fw_info, // offset=4400
    pub i2c_fw_init_data: [i2c_settings_array; 2], // offset=4624
    pub i2c_fw_finalize_data: [i2c_settings_array; 2], // offset=4720
    pub i2c_fw_version_data: i2c_settings_array, // offset=4816
    pub fw_store: fw_store_info, // offset=4864
    pub cci_debug: *mut core::ffi::c_void, // offset=4936
    pub parklens_ctrl: cam_ois_parklens_ctrl_t, // offset=4944
    pub i2c_parklens_data: i2c_settings_array, // offset=5048
    pub read_buf_list: list_head, // offset=5096
    pub read_buf_lock: mutex, // offset=5112
}
unsafe impl Sync for cam_ois_ctrl_t {}
const _: [(); 5136] = [(); core::mem::size_of::<cam_ois_ctrl_t>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_ois_ctrl_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_ois_ctrl_t, device_name)];
const _: [(); 24] = [(); core::mem::offset_of!(cam_ois_ctrl_t, pdev)];
const _: [(); 32] = [(); core::mem::offset_of!(cam_ois_ctrl_t, ois_mutex)];
const _: [(); 56] = [(); core::mem::offset_of!(cam_ois_ctrl_t, soc_info)];
const _: [(); 3376] = [(); core::mem::offset_of!(cam_ois_ctrl_t, io_master_info)];
const _: [(); 3440] = [(); core::mem::offset_of!(cam_ois_ctrl_t, cci_i2c_master)];
const _: [(); 3444] = [(); core::mem::offset_of!(cam_ois_ctrl_t, cci_num)];
const _: [(); 3448] = [(); core::mem::offset_of!(cam_ois_ctrl_t, v4l2_dev_str)];
const _: [(); 3920] = [(); core::mem::offset_of!(cam_ois_ctrl_t, is_i3c_device)];
const _: [(); 3928] = [(); core::mem::offset_of!(cam_ois_ctrl_t, bridge_intf)];
const _: [(); 4008] = [(); core::mem::offset_of!(cam_ois_ctrl_t, i2c_fwinit_data)];
const _: [(); 4056] = [(); core::mem::offset_of!(cam_ois_ctrl_t, i2c_init_data)];
const _: [(); 4104] = [(); core::mem::offset_of!(cam_ois_ctrl_t, i2c_calib_data)];
const _: [(); 4152] = [(); core::mem::offset_of!(cam_ois_ctrl_t, i2c_postinit_data)];
const _: [(); 4200] = [(); core::mem::offset_of!(cam_ois_ctrl_t, i2c_mode_data)];
const _: [(); 4248] = [(); core::mem::offset_of!(cam_ois_ctrl_t, i2c_time_data)];
const _: [(); 4296] = [(); core::mem::offset_of!(cam_ois_ctrl_t, ois_device_type)];
const _: [(); 4300] = [(); core::mem::offset_of!(cam_ois_ctrl_t, cam_ois_state)];
const _: [(); 4304] = [(); core::mem::offset_of!(cam_ois_ctrl_t, ois_name)];
const _: [(); 4368] = [(); core::mem::offset_of!(cam_ois_ctrl_t, ois_fw_flag)];
const _: [(); 4369] = [(); core::mem::offset_of!(cam_ois_ctrl_t, is_ois_calib)];
const _: [(); 4370] = [(); core::mem::offset_of!(cam_ois_ctrl_t, opcode)];
const _: [(); 4400] = [(); core::mem::offset_of!(cam_ois_ctrl_t, fw_info)];
const _: [(); 4624] = [(); core::mem::offset_of!(cam_ois_ctrl_t, i2c_fw_init_data)];
const _: [(); 4720] = [(); core::mem::offset_of!(cam_ois_ctrl_t, i2c_fw_finalize_data)];
const _: [(); 4816] = [(); core::mem::offset_of!(cam_ois_ctrl_t, i2c_fw_version_data)];
const _: [(); 4864] = [(); core::mem::offset_of!(cam_ois_ctrl_t, fw_store)];
const _: [(); 4936] = [(); core::mem::offset_of!(cam_ois_ctrl_t, cci_debug)];
const _: [(); 4944] = [(); core::mem::offset_of!(cam_ois_ctrl_t, parklens_ctrl)];
const _: [(); 5048] = [(); core::mem::offset_of!(cam_ois_ctrl_t, i2c_parklens_data)];
const _: [(); 5096] = [(); core::mem::offset_of!(cam_ois_ctrl_t, read_buf_list)];
const _: [(); 5112] = [(); core::mem::offset_of!(cam_ois_ctrl_t, read_buf_lock)];

// module-local | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_ois_i2c_info_t {
    pub slave_addr: u16, // offset=0
    pub i2c_freq_mode: u8, // offset=2
    _pad_0: [u8; 1],
}
unsafe impl Sync for cam_ois_i2c_info_t {}
const _: [(); 4] = [(); core::mem::size_of::<cam_ois_i2c_info_t>()];
const _: [(); 2] = [(); core::mem::align_of::<cam_ois_i2c_info_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_ois_i2c_info_t, slave_addr)];
const _: [(); 2] = [(); core::mem::offset_of!(cam_ois_i2c_info_t, i2c_freq_mode)];

// module-local | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_ois_intf_params {
    pub device_hdl: i32, // offset=0
    pub session_hdl: i32, // offset=4
    pub link_hdl: i32, // offset=8
    _pad_0: [u8; 4],
    pub ops: cam_req_mgr_kmd_ops, // offset=16
    pub crm_cb: *mut cam_req_mgr_crm_cb, // offset=72
}
unsafe impl Sync for cam_ois_intf_params {}
const _: [(); 80] = [(); core::mem::size_of::<cam_ois_intf_params>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_ois_intf_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_ois_intf_params, device_hdl)];
const _: [(); 4] = [(); core::mem::offset_of!(cam_ois_intf_params, session_hdl)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_ois_intf_params, link_hdl)];
const _: [(); 16] = [(); core::mem::offset_of!(cam_ois_intf_params, ops)];
const _: [(); 72] = [(); core::mem::offset_of!(cam_ois_intf_params, crm_cb)];

// kernel-abi | clang sizeof=30 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cam_ois_opcode {
    pub prog: u32, // offset=0
    pub coeff: u32, // offset=4
    pub pheripheral: u32, // offset=8
    pub memory: u32, // offset=12
    _pad_0: [u8; 4],
    pub fw_addr_type: u8, // offset=20
    pub is_addr_increase: u8, // offset=21
    pub customized_ois_flag: u8, // offset=22
    _pad_1: [u8; 1],
    pub fw_addr: u32, // offset=24
    pub fw_mem_store: bool, // offset=28
    pub noUpdateForOisWithFlash: bool, // offset=29
}
unsafe impl Sync for cam_ois_opcode {}
const _: [(); 30] = [(); core::mem::size_of::<cam_ois_opcode>()];
const _: [(); 1] = [(); core::mem::align_of::<cam_ois_opcode>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_ois_opcode, prog)];
const _: [(); 4] = [(); core::mem::offset_of!(cam_ois_opcode, coeff)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_ois_opcode, pheripheral)];
const _: [(); 12] = [(); core::mem::offset_of!(cam_ois_opcode, memory)];
const _: [(); 20] = [(); core::mem::offset_of!(cam_ois_opcode, fw_addr_type)];
const _: [(); 21] = [(); core::mem::offset_of!(cam_ois_opcode, is_addr_increase)];
const _: [(); 22] = [(); core::mem::offset_of!(cam_ois_opcode, customized_ois_flag)];
const _: [(); 24] = [(); core::mem::offset_of!(cam_ois_opcode, fw_addr)];
const _: [(); 28] = [(); core::mem::offset_of!(cam_ois_opcode, fw_mem_store)];
const _: [(); 29] = [(); core::mem::offset_of!(cam_ois_opcode, noUpdateForOisWithFlash)];

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_ois_parklens_ctrl_t {
    pub parklens_thread: *mut task_struct, // offset=0
    pub start_event: parklens_event, // offset=8
    pub shutdown_event: parklens_event, // offset=48
    pub parklens_opcode: atomic_t, // offset=88
    pub exit_result: atomic_t, // offset=92
    pub parklens_state: atomic_t, // offset=96
    _pad_0: [u8; 4],
}
unsafe impl Sync for cam_ois_parklens_ctrl_t {}
const _: [(); 104] = [(); core::mem::size_of::<cam_ois_parklens_ctrl_t>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_ois_parklens_ctrl_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_ois_parklens_ctrl_t, parklens_thread)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_ois_parklens_ctrl_t, start_event)];
const _: [(); 48] = [(); core::mem::offset_of!(cam_ois_parklens_ctrl_t, shutdown_event)];
const _: [(); 88] = [(); core::mem::offset_of!(cam_ois_parklens_ctrl_t, parklens_opcode)];
const _: [(); 92] = [(); core::mem::offset_of!(cam_ois_parklens_ctrl_t, exit_result)];
const _: [(); 96] = [(); core::mem::offset_of!(cam_ois_parklens_ctrl_t, parklens_state)];

// kernel-abi | clang sizeof=6 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cam_ois_query_cap_t {
    pub slot_info: u32, // offset=0
    _pad_0: [u8; 2],
}
unsafe impl Sync for cam_ois_query_cap_t {}
const _: [(); 6] = [(); core::mem::size_of::<cam_ois_query_cap_t>()];
const _: [(); 1] = [(); core::mem::align_of::<cam_ois_query_cap_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_ois_query_cap_t, slot_info)];

// module-local | clang sizeof=104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_ois_soc_private {
    pub ois_name: *const u8, // offset=0
    pub i2c_info: cam_ois_i2c_info_t, // offset=8
    _pad_0: [u8; 4],
    pub power_info: cam_sensor_power_ctrl_t, // offset=16
}
unsafe impl Sync for cam_ois_soc_private {}
const _: [(); 104] = [(); core::mem::size_of::<cam_ois_soc_private>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_ois_soc_private>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_ois_soc_private, ois_name)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_ois_soc_private, i2c_info)];
const _: [(); 16] = [(); core::mem::offset_of!(cam_ois_soc_private, power_info)];

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_packet {
    pub header: cam_packet_header, // offset=0
    pub cmd_buf_offset: u32, // offset=24
    pub num_cmd_buf: u32, // offset=28
    pub io_configs_offset: u32, // offset=32
    pub num_io_configs: u32, // offset=36
    _pad_0: [u8; 16],
    pub payload: [u64; 1], // offset=56
}
unsafe impl Sync for cam_packet {}
impl cam_packet {
    #[inline(always)]
    pub const unsafe fn __fld_ptr_payload_flex(this: *mut Self) -> *mut [u64; 0] {
        (this as *mut u8).add(56) as *mut [u64; 0]
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_payload_flex(this: *const Self) -> [u64; 0] {
        core::ptr::read_unaligned((this as *const u8).add(56) as *const [u64; 0])
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_payload_flex(this: *mut Self, __val: [u64; 0]) {
        core::ptr::write_unaligned((this as *mut u8).add(56) as *mut [u64; 0], __val);
    }
}
const _: [(); 64] = [(); core::mem::size_of::<cam_packet>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_packet>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_packet, header)];
const _: [(); 24] = [(); core::mem::offset_of!(cam_packet, cmd_buf_offset)];
const _: [(); 28] = [(); core::mem::offset_of!(cam_packet, num_cmd_buf)];
const _: [(); 32] = [(); core::mem::offset_of!(cam_packet, io_configs_offset)];
const _: [(); 36] = [(); core::mem::offset_of!(cam_packet, num_io_configs)];
const _: [(); 56] = [(); core::mem::offset_of!(cam_packet, payload)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_packet_header {
    pub op_code: u32, // offset=0
    _pad_0: [u8; 4],
    pub request_id: u64, // offset=8
    _pad_1: [u8; 8],
}
unsafe impl Sync for cam_packet_header {}
const _: [(); 24] = [(); core::mem::size_of::<cam_packet_header>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_packet_header>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_packet_header, op_code)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_packet_header, request_id)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_pinctrl_res {
    pub active: *mut pinctrl_state, // offset=0
    pub suspend: *mut pinctrl_state, // offset=8
    pub pstatus: u32, // offset=16
    _pad_0: [u8; 4],
}
unsafe impl Sync for cam_pinctrl_res {}
const _: [(); 24] = [(); core::mem::size_of::<cam_pinctrl_res>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_pinctrl_res>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_pinctrl_res, active)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_pinctrl_res, suspend)];
const _: [(); 16] = [(); core::mem::offset_of!(cam_pinctrl_res, pstatus)];

// kernel-abi | clang sizeof=12 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cam_power_settings {
    pub power_seq_type: u16, // offset=0
    _pad_0: [u8; 2],
    pub config_val_low: u32, // offset=4
    _pad_1: [u8; 4],
}
unsafe impl Sync for cam_power_settings {}
const _: [(); 12] = [(); core::mem::size_of::<cam_power_settings>()];
const _: [(); 1] = [(); core::mem::align_of::<cam_power_settings>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_power_settings, power_seq_type)];
const _: [(); 4] = [(); core::mem::offset_of!(cam_power_settings, config_val_low)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_release_dev_cmd {
    _pad_0: [u8; 4],
    pub dev_handle: i32, // offset=4
}
unsafe impl Sync for cam_release_dev_cmd {}
const _: [(); 8] = [(); core::mem::size_of::<cam_release_dev_cmd>()];
const _: [(); 4] = [(); core::mem::align_of::<cam_release_dev_cmd>()];
const _: [(); 4] = [(); core::mem::offset_of!(cam_release_dev_cmd, dev_handle)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_req_mgr_add_request {
    pub link_hdl: i32, // offset=0
    pub dev_hdl: i32, // offset=4
    pub req_id: u64, // offset=8
    pub skip_at_sof: u32, // offset=16
    pub skip_at_eof: u32, // offset=20
    pub trigger_eof: bool, // offset=24
    _pad_0: [u8; 7],
}
unsafe impl Sync for cam_req_mgr_add_request {}
const _: [(); 32] = [(); core::mem::size_of::<cam_req_mgr_add_request>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_req_mgr_add_request>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_req_mgr_add_request, link_hdl)];
const _: [(); 4] = [(); core::mem::offset_of!(cam_req_mgr_add_request, dev_hdl)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_req_mgr_add_request, req_id)];
const _: [(); 16] = [(); core::mem::offset_of!(cam_req_mgr_add_request, skip_at_sof)];
const _: [(); 20] = [(); core::mem::offset_of!(cam_req_mgr_add_request, skip_at_eof)];
const _: [(); 24] = [(); core::mem::offset_of!(cam_req_mgr_add_request, trigger_eof)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_req_mgr_apply_request {
    pub link_hdl: i32, // offset=0
    pub dev_hdl: i32, // offset=4
    pub request_id: u64, // offset=8
    _pad_0: [u8; 16],
    pub last_applied_done_timestamp: u64, // offset=32
    _pad_1: [u8; 1],
    pub recovery: bool, // offset=41
    pub no_further_requests: bool, // offset=42
    _pad_2: [u8; 5],
}
unsafe impl Sync for cam_req_mgr_apply_request {}
const _: [(); 48] = [(); core::mem::size_of::<cam_req_mgr_apply_request>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_req_mgr_apply_request>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_req_mgr_apply_request, link_hdl)];
const _: [(); 4] = [(); core::mem::offset_of!(cam_req_mgr_apply_request, dev_hdl)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_req_mgr_apply_request, request_id)];
const _: [(); 32] = [(); core::mem::offset_of!(cam_req_mgr_apply_request, last_applied_done_timestamp)];
const _: [(); 41] = [(); core::mem::offset_of!(cam_req_mgr_apply_request, recovery)];
const _: [(); 42] = [(); core::mem::offset_of!(cam_req_mgr_apply_request, no_further_requests)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_req_mgr_core_dev_link_setup {
    pub link_enable: i32, // offset=0
    pub link_hdl: i32, // offset=4
    pub dev_hdl: i32, // offset=8
    _pad_0: [u8; 12],
    pub crm_cb: *mut cam_req_mgr_crm_cb, // offset=24
    _pad_1: [u8; 8],
}
unsafe impl Sync for cam_req_mgr_core_dev_link_setup {}
const _: [(); 40] = [(); core::mem::size_of::<cam_req_mgr_core_dev_link_setup>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_req_mgr_core_dev_link_setup>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_req_mgr_core_dev_link_setup, link_enable)];
const _: [(); 4] = [(); core::mem::offset_of!(cam_req_mgr_core_dev_link_setup, link_hdl)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_req_mgr_core_dev_link_setup, dev_hdl)];
const _: [(); 24] = [(); core::mem::offset_of!(cam_req_mgr_core_dev_link_setup, crm_cb)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_req_mgr_crm_cb {
    _pad_0: [u8; 16],
    pub add_req: Option<unsafe extern "C" fn(*mut cam_req_mgr_add_request) -> i32>, // offset=16
    pub notify_timer: Option<unsafe extern "C" fn(*mut cam_req_mgr_timer_notify) -> i32>, // offset=24
    _pad_1: [u8; 8],
    pub notify_msg: Option<unsafe extern "C" fn(*mut cam_req_mgr_notify_msg) -> i32>, // offset=40
}
unsafe impl Sync for cam_req_mgr_crm_cb {}
const _: [(); 48] = [(); core::mem::size_of::<cam_req_mgr_crm_cb>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_req_mgr_crm_cb>()];
const _: [(); 16] = [(); core::mem::offset_of!(cam_req_mgr_crm_cb, add_req)];
const _: [(); 24] = [(); core::mem::offset_of!(cam_req_mgr_crm_cb, notify_timer)];
const _: [(); 40] = [(); core::mem::offset_of!(cam_req_mgr_crm_cb, notify_msg)];

// kernel-abi | clang sizeof=280 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_req_mgr_device_info {
    pub dev_hdl: i32, // offset=0
    pub name: [u8; 256], // offset=4
    pub dev_id: u32, // offset=260
    pub p_delay: u32, // offset=264
    pub m_delay: u32, // offset=268
    pub trigger: u32, // offset=272
    _pad_0: [u8; 1],
    pub resume_sync_on: bool, // offset=277
    _pad_1: [u8; 2],
}
unsafe impl Sync for cam_req_mgr_device_info {}
const _: [(); 280] = [(); core::mem::size_of::<cam_req_mgr_device_info>()];
const _: [(); 4] = [(); core::mem::align_of::<cam_req_mgr_device_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_req_mgr_device_info, dev_hdl)];
const _: [(); 4] = [(); core::mem::offset_of!(cam_req_mgr_device_info, name)];
const _: [(); 260] = [(); core::mem::offset_of!(cam_req_mgr_device_info, dev_id)];
const _: [(); 264] = [(); core::mem::offset_of!(cam_req_mgr_device_info, p_delay)];
const _: [(); 268] = [(); core::mem::offset_of!(cam_req_mgr_device_info, m_delay)];
const _: [(); 272] = [(); core::mem::offset_of!(cam_req_mgr_device_info, trigger)];
const _: [(); 277] = [(); core::mem::offset_of!(cam_req_mgr_device_info, resume_sync_on)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_req_mgr_dump_info {
    pub req_id: u64, // offset=0
    _pad_0: [u8; 20],
    pub dev_hdl: i32, // offset=28
}
unsafe impl Sync for cam_req_mgr_dump_info {}
const _: [(); 32] = [(); core::mem::size_of::<cam_req_mgr_dump_info>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_req_mgr_dump_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_req_mgr_dump_info, req_id)];
const _: [(); 28] = [(); core::mem::offset_of!(cam_req_mgr_dump_info, dev_hdl)];

// kernel-abi | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_req_mgr_error_msg {
    pub error_type: u32, // offset=0
    pub request_id: u32, // offset=4
    pub device_hdl: i32, // offset=8
    pub link_hdl: i32, // offset=12
    pub resource_size: u32, // offset=16
    pub error_code: u32, // offset=20
}
unsafe impl Sync for cam_req_mgr_error_msg {}
const _: [(); 24] = [(); core::mem::size_of::<cam_req_mgr_error_msg>()];
const _: [(); 4] = [(); core::mem::align_of::<cam_req_mgr_error_msg>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_req_mgr_error_msg, error_type)];
const _: [(); 4] = [(); core::mem::offset_of!(cam_req_mgr_error_msg, request_id)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_req_mgr_error_msg, device_hdl)];
const _: [(); 12] = [(); core::mem::offset_of!(cam_req_mgr_error_msg, link_hdl)];
const _: [(); 16] = [(); core::mem::offset_of!(cam_req_mgr_error_msg, resource_size)];
const _: [(); 20] = [(); core::mem::offset_of!(cam_req_mgr_error_msg, error_code)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_req_mgr_flush_request {
    _pad_0: [u8; 4],
    pub dev_hdl: i32, // offset=4
    pub r#type: u32, // offset=8
    _pad_1: [u8; 4],
    pub req_id: u64, // offset=16
    pub enable_sensor_standby: bool, // offset=24
    _pad_2: [u8; 7],
}
unsafe impl Sync for cam_req_mgr_flush_request {}
const _: [(); 32] = [(); core::mem::size_of::<cam_req_mgr_flush_request>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_req_mgr_flush_request>()];
const _: [(); 4] = [(); core::mem::offset_of!(cam_req_mgr_flush_request, dev_hdl)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_req_mgr_flush_request, r#type)];
const _: [(); 16] = [(); core::mem::offset_of!(cam_req_mgr_flush_request, req_id)];
const _: [(); 24] = [(); core::mem::offset_of!(cam_req_mgr_flush_request, enable_sensor_standby)];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_req_mgr_kmd_ops {
    pub get_dev_info: Option<unsafe extern "C" fn(*mut cam_req_mgr_device_info) -> i32>, // offset=0
    pub link_setup: Option<unsafe extern "C" fn(*mut cam_req_mgr_core_dev_link_setup) -> i32>, // offset=8
    pub apply_req: Option<unsafe extern "C" fn(*mut cam_req_mgr_apply_request) -> i32>, // offset=16
    pub notify_frame_skip: Option<unsafe extern "C" fn(*mut cam_req_mgr_apply_request) -> i32>, // offset=24
    pub flush_req: Option<unsafe extern "C" fn(*mut cam_req_mgr_flush_request) -> i32>, // offset=32
    pub process_evt: Option<unsafe extern "C" fn(*mut cam_req_mgr_link_evt_data) -> i32>, // offset=40
    pub dump_req: Option<unsafe extern "C" fn(*mut cam_req_mgr_dump_info) -> i32>, // offset=48
}
unsafe impl Sync for cam_req_mgr_kmd_ops {}
const _: [(); 56] = [(); core::mem::size_of::<cam_req_mgr_kmd_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_req_mgr_kmd_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_req_mgr_kmd_ops, get_dev_info)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_req_mgr_kmd_ops, link_setup)];
const _: [(); 16] = [(); core::mem::offset_of!(cam_req_mgr_kmd_ops, apply_req)];
const _: [(); 24] = [(); core::mem::offset_of!(cam_req_mgr_kmd_ops, notify_frame_skip)];
const _: [(); 32] = [(); core::mem::offset_of!(cam_req_mgr_kmd_ops, flush_req)];
const _: [(); 40] = [(); core::mem::offset_of!(cam_req_mgr_kmd_ops, process_evt)];
const _: [(); 48] = [(); core::mem::offset_of!(cam_req_mgr_kmd_ops, dump_req)];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_req_mgr_link_evt_data {
    _pad_0: [u8; 4],
    pub dev_hdl: i32, // offset=4
    pub req_id: u64, // offset=8
    _pad_1: [u8; 4],
    pub evt_type: u32, // offset=20
    pub u: __anon_rec_0a29d00dbb32, // offset=24
}
unsafe impl Sync for cam_req_mgr_link_evt_data {}
const _: [(); 56] = [(); core::mem::size_of::<cam_req_mgr_link_evt_data>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_req_mgr_link_evt_data>()];
const _: [(); 4] = [(); core::mem::offset_of!(cam_req_mgr_link_evt_data, dev_hdl)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_req_mgr_link_evt_data, req_id)];
const _: [(); 20] = [(); core::mem::offset_of!(cam_req_mgr_link_evt_data, evt_type)];
const _: [(); 24] = [(); core::mem::offset_of!(cam_req_mgr_link_evt_data, u)];

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_req_mgr_message {
    pub session_hdl: i32, // offset=0
    _pad_0: [u8; 4],
    pub u: __anon_rec_492f311e05ca, // offset=8
}
unsafe impl Sync for cam_req_mgr_message {}
const _: [(); 64] = [(); core::mem::size_of::<cam_req_mgr_message>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_req_mgr_message>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_req_mgr_message, session_hdl)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_req_mgr_message, u)];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_req_mgr_notify_msg {
    pub link_hdl: i32, // offset=0
    pub dev_hdl: i32, // offset=4
    pub req_id: u64, // offset=8
    pub msg_type: u32, // offset=16
    _pad_0: [u8; 4],
    pub u: __anon_rec_6168a6012232, // offset=24
}
unsafe impl Sync for cam_req_mgr_notify_msg {}
const _: [(); 56] = [(); core::mem::size_of::<cam_req_mgr_notify_msg>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_req_mgr_notify_msg>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_req_mgr_notify_msg, link_hdl)];
const _: [(); 4] = [(); core::mem::offset_of!(cam_req_mgr_notify_msg, dev_hdl)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_req_mgr_notify_msg, req_id)];
const _: [(); 16] = [(); core::mem::offset_of!(cam_req_mgr_notify_msg, msg_type)];
const _: [(); 24] = [(); core::mem::offset_of!(cam_req_mgr_notify_msg, u)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_req_mgr_sensor_frame_info {
    pub frame_sync_shift: u64, // offset=0
    pub frame_duration: u64, // offset=8
    pub blanking_duration: u64, // offset=16
    pub use_for_wd: bool, // offset=24
    _pad_0: [u8; 7],
}
unsafe impl Sync for cam_req_mgr_sensor_frame_info {}
const _: [(); 32] = [(); core::mem::size_of::<cam_req_mgr_sensor_frame_info>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_req_mgr_sensor_frame_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_req_mgr_sensor_frame_info, frame_sync_shift)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_req_mgr_sensor_frame_info, frame_duration)];
const _: [(); 16] = [(); core::mem::offset_of!(cam_req_mgr_sensor_frame_info, blanking_duration)];
const _: [(); 24] = [(); core::mem::offset_of!(cam_req_mgr_sensor_frame_info, use_for_wd)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_req_mgr_timer_notify {
    pub link_hdl: i32, // offset=0
    pub dev_hdl: i32, // offset=4
    pub state: bool, // offset=8
    _pad_0: [u8; 3],
}
unsafe impl Sync for cam_req_mgr_timer_notify {}
const _: [(); 12] = [(); core::mem::size_of::<cam_req_mgr_timer_notify>()];
const _: [(); 4] = [(); core::mem::align_of::<cam_req_mgr_timer_notify>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_req_mgr_timer_notify, link_hdl)];
const _: [(); 4] = [(); core::mem::offset_of!(cam_req_mgr_timer_notify, dev_hdl)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_req_mgr_timer_notify, state)];

// module-local | clang sizeof=536 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_res_mgr {
    pub dev: *mut device, // offset=0
    pub dt: cam_res_mgr_dt, // offset=8
    pub shared_gpio_enabled: bool, // offset=200
    _pad_0: [u8; 3],
    pub pstatus: u32, // offset=204
    pub pinctrl: *mut pinctrl, // offset=208
    pub pctrl_res: [cam_pinctrl_res; 10], // offset=216
    pub gpio_res_list: list_head, // offset=456
    pub flash_res_list: list_head, // offset=472
    pub gpio_res_lock: mutex, // offset=488
    pub flash_res_lock: mutex, // offset=512
}
unsafe impl Sync for cam_res_mgr {}
const _: [(); 536] = [(); core::mem::size_of::<cam_res_mgr>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_res_mgr>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_res_mgr, dev)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_res_mgr, dt)];
const _: [(); 200] = [(); core::mem::offset_of!(cam_res_mgr, shared_gpio_enabled)];
const _: [(); 204] = [(); core::mem::offset_of!(cam_res_mgr, pstatus)];
const _: [(); 208] = [(); core::mem::offset_of!(cam_res_mgr, pinctrl)];
const _: [(); 216] = [(); core::mem::offset_of!(cam_res_mgr, pctrl_res)];
const _: [(); 456] = [(); core::mem::offset_of!(cam_res_mgr, gpio_res_list)];
const _: [(); 472] = [(); core::mem::offset_of!(cam_res_mgr, flash_res_list)];
const _: [(); 488] = [(); core::mem::offset_of!(cam_res_mgr, gpio_res_lock)];
const _: [(); 512] = [(); core::mem::offset_of!(cam_res_mgr, flash_res_lock)];

// module-local | clang sizeof=192 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_res_mgr_dt {
    pub shared_gpio: [u32; 16], // offset=0
    pub shared_pctrl_gpio: [u32; 10], // offset=64
    pub num_shared_gpio: i32, // offset=104
    pub num_shared_pctrl_gpio: i32, // offset=108
    pub pctrl_name: [*const u8; 10], // offset=112
}
unsafe impl Sync for cam_res_mgr_dt {}
const _: [(); 192] = [(); core::mem::size_of::<cam_res_mgr_dt>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_res_mgr_dt>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_res_mgr_dt, shared_gpio)];
const _: [(); 64] = [(); core::mem::offset_of!(cam_res_mgr_dt, shared_pctrl_gpio)];
const _: [(); 104] = [(); core::mem::offset_of!(cam_res_mgr_dt, num_shared_gpio)];
const _: [(); 108] = [(); core::mem::offset_of!(cam_res_mgr_dt, num_shared_pctrl_gpio)];
const _: [(); 112] = [(); core::mem::offset_of!(cam_res_mgr_dt, pctrl_name)];

// kernel-abi | clang sizeof=24 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cam_sensor_acquire_dev {
    pub session_handle: u32, // offset=0
    pub device_handle: u32, // offset=4
    _pad_0: [u8; 8],
    pub info_handle: u64, // offset=16
}
unsafe impl Sync for cam_sensor_acquire_dev {}
const _: [(); 24] = [(); core::mem::size_of::<cam_sensor_acquire_dev>()];
const _: [(); 1] = [(); core::mem::align_of::<cam_sensor_acquire_dev>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_sensor_acquire_dev, session_handle)];
const _: [(); 4] = [(); core::mem::offset_of!(cam_sensor_acquire_dev, device_handle)];
const _: [(); 16] = [(); core::mem::offset_of!(cam_sensor_acquire_dev, info_handle)];

// module-local | clang sizeof=200 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_sensor_board_info {
    pub slave_info: cam_camera_slave_info, // offset=0
    pub sensor_mount_angle: i32, // offset=16
    pub secure_mode: i32, // offset=20
    pub modes_supported: i32, // offset=24
    pub pos_roll: i32, // offset=28
    pub pos_yaw: i32, // offset=32
    pub pos_pitch: i32, // offset=36
    pub subdev_id: [i32; 8], // offset=40
    pub subdev_intf: [i32; 8], // offset=72
    pub misc_regulator: *const u8, // offset=104
    pub power_info: cam_sensor_power_ctrl_t, // offset=112
}
unsafe impl Sync for cam_sensor_board_info {}
const _: [(); 200] = [(); core::mem::size_of::<cam_sensor_board_info>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_sensor_board_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_sensor_board_info, slave_info)];
const _: [(); 16] = [(); core::mem::offset_of!(cam_sensor_board_info, sensor_mount_angle)];
const _: [(); 20] = [(); core::mem::offset_of!(cam_sensor_board_info, secure_mode)];
const _: [(); 24] = [(); core::mem::offset_of!(cam_sensor_board_info, modes_supported)];
const _: [(); 28] = [(); core::mem::offset_of!(cam_sensor_board_info, pos_roll)];
const _: [(); 32] = [(); core::mem::offset_of!(cam_sensor_board_info, pos_yaw)];
const _: [(); 36] = [(); core::mem::offset_of!(cam_sensor_board_info, pos_pitch)];
const _: [(); 40] = [(); core::mem::offset_of!(cam_sensor_board_info, subdev_id)];
const _: [(); 72] = [(); core::mem::offset_of!(cam_sensor_board_info, subdev_intf)];
const _: [(); 104] = [(); core::mem::offset_of!(cam_sensor_board_info, misc_regulator)];
const _: [(); 112] = [(); core::mem::offset_of!(cam_sensor_board_info, power_info)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_sensor_cci_client {
    pub cci_subdev: *mut v4l2_subdev, // offset=0
    pub freq: u32, // offset=8
    pub i2c_freq_mode: u32, // offset=12
    pub cci_i2c_master: u32, // offset=16
    pub sid: u16, // offset=20
    pub cid: u16, // offset=22
    pub timeout: u32, // offset=24
    pub retries: u16, // offset=28
    pub id_map: u16, // offset=30
    pub cci_device: u16, // offset=32
    pub is_probing: bool, // offset=34
    _pad_0: [u8; 5],
}
unsafe impl Sync for cam_sensor_cci_client {}
const _: [(); 40] = [(); core::mem::size_of::<cam_sensor_cci_client>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_sensor_cci_client>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_sensor_cci_client, cci_subdev)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_sensor_cci_client, freq)];
const _: [(); 12] = [(); core::mem::offset_of!(cam_sensor_cci_client, i2c_freq_mode)];
const _: [(); 16] = [(); core::mem::offset_of!(cam_sensor_cci_client, cci_i2c_master)];
const _: [(); 20] = [(); core::mem::offset_of!(cam_sensor_cci_client, sid)];
const _: [(); 22] = [(); core::mem::offset_of!(cam_sensor_cci_client, cid)];
const _: [(); 24] = [(); core::mem::offset_of!(cam_sensor_cci_client, timeout)];
const _: [(); 28] = [(); core::mem::offset_of!(cam_sensor_cci_client, retries)];
const _: [(); 30] = [(); core::mem::offset_of!(cam_sensor_cci_client, id_map)];
const _: [(); 32] = [(); core::mem::offset_of!(cam_sensor_cci_client, cci_device)];
const _: [(); 34] = [(); core::mem::offset_of!(cam_sensor_cci_client, is_probing)];

// module-local | clang sizeof=7472 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_sensor_ctrl_t {
    pub device_name: [u8; 20], // offset=0
    _pad_0: [u8; 4],
    pub pdev: *mut platform_device, // offset=24
    pub soc_info: cam_hw_soc_info, // offset=32
    pub cam_sensor_mutex: mutex, // offset=3352
    pub sensordata: *mut cam_sensor_board_info, // offset=3376
    pub sensor_res: [cam_sensor_dev_res_info; 32], // offset=3384
    pub cci_i2c_master: u32, // offset=6200
    pub cci_num: u32, // offset=6204
    pub io_master_info: camera_io_master, // offset=6208
    pub sensor_state: u32, // offset=6272
    pub is_probe_succeed: u8, // offset=6276
    _pad_1: [u8; 3],
    pub id: u32, // offset=6280
    pub is_i3c_device: bool, // offset=6284
    _pad_2: [u8; 3],
    pub of_node: *mut device_node, // offset=6288
    pub v4l2_dev_str: cam_subdev, // offset=6296
    pub sensor_probe_addr_type: u8, // offset=6768
    pub sensor_probe_data_type: u8, // offset=6769
    _pad_3: [u8; 6],
    pub i2c_data: i2c_data_settings, // offset=6776
    pub sensor_info: cam_sensor_query_cap, // offset=7192
    pub bridge_intf: sensor_intf_params, // offset=7232
    pub streamon_count: u32, // offset=7312
    pub streamoff_count: u32, // offset=7316
    pub bob_reg_index: i32, // offset=7320
    pub bob_pwm_switch: bool, // offset=7324
    _pad_4: [u8; 3],
    pub last_flush_req: u32, // offset=7328
    pub pipeline_delay: u16, // offset=7332
    pub modeswitch_delay: u16, // offset=7334
    pub sensor_name: [u8; 32], // offset=7336
    pub probe_sensor_slave_addr: u32, // offset=7368
    pub aon_camera_id: u32, // offset=7372
    pub last_updated_req: i64, // offset=7376
    pub last_applied_req: i64, // offset=7384
    pub num_batched_frames: u32, // offset=7392
    pub is_stopped_by_user: bool, // offset=7396
    pub stream_off_after_eof: bool, // offset=7397
    pub stream_off_on_flush: bool, // offset=7398
    pub is_res_info_updated: bool, // offset=7399
    pub last_applied_done_timestamp: u64, // offset=7400
    pub hw_no_ops: bool, // offset=7408
    _pad_5: [u8; 7],
    pub cci_debug: *mut core::ffi::c_void, // offset=7416
    pub vc_switch_delay: u16, // offset=7424
    _pad_6: [u8; 6],
    pub read_buf_list: list_head, // offset=7432
    pub read_buf_lock: mutex, // offset=7448
}
unsafe impl Sync for cam_sensor_ctrl_t {}
const _: [(); 7472] = [(); core::mem::size_of::<cam_sensor_ctrl_t>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_sensor_ctrl_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_sensor_ctrl_t, device_name)];
const _: [(); 24] = [(); core::mem::offset_of!(cam_sensor_ctrl_t, pdev)];
const _: [(); 32] = [(); core::mem::offset_of!(cam_sensor_ctrl_t, soc_info)];
const _: [(); 3352] = [(); core::mem::offset_of!(cam_sensor_ctrl_t, cam_sensor_mutex)];
const _: [(); 3376] = [(); core::mem::offset_of!(cam_sensor_ctrl_t, sensordata)];
const _: [(); 3384] = [(); core::mem::offset_of!(cam_sensor_ctrl_t, sensor_res)];
const _: [(); 6200] = [(); core::mem::offset_of!(cam_sensor_ctrl_t, cci_i2c_master)];
const _: [(); 6204] = [(); core::mem::offset_of!(cam_sensor_ctrl_t, cci_num)];
const _: [(); 6208] = [(); core::mem::offset_of!(cam_sensor_ctrl_t, io_master_info)];
const _: [(); 6272] = [(); core::mem::offset_of!(cam_sensor_ctrl_t, sensor_state)];
const _: [(); 6276] = [(); core::mem::offset_of!(cam_sensor_ctrl_t, is_probe_succeed)];
const _: [(); 6280] = [(); core::mem::offset_of!(cam_sensor_ctrl_t, id)];
const _: [(); 6284] = [(); core::mem::offset_of!(cam_sensor_ctrl_t, is_i3c_device)];
const _: [(); 6288] = [(); core::mem::offset_of!(cam_sensor_ctrl_t, of_node)];
const _: [(); 6296] = [(); core::mem::offset_of!(cam_sensor_ctrl_t, v4l2_dev_str)];
const _: [(); 6768] = [(); core::mem::offset_of!(cam_sensor_ctrl_t, sensor_probe_addr_type)];
const _: [(); 6769] = [(); core::mem::offset_of!(cam_sensor_ctrl_t, sensor_probe_data_type)];
const _: [(); 6776] = [(); core::mem::offset_of!(cam_sensor_ctrl_t, i2c_data)];
const _: [(); 7192] = [(); core::mem::offset_of!(cam_sensor_ctrl_t, sensor_info)];
const _: [(); 7232] = [(); core::mem::offset_of!(cam_sensor_ctrl_t, bridge_intf)];
const _: [(); 7312] = [(); core::mem::offset_of!(cam_sensor_ctrl_t, streamon_count)];
const _: [(); 7316] = [(); core::mem::offset_of!(cam_sensor_ctrl_t, streamoff_count)];
const _: [(); 7320] = [(); core::mem::offset_of!(cam_sensor_ctrl_t, bob_reg_index)];
const _: [(); 7324] = [(); core::mem::offset_of!(cam_sensor_ctrl_t, bob_pwm_switch)];
const _: [(); 7328] = [(); core::mem::offset_of!(cam_sensor_ctrl_t, last_flush_req)];
const _: [(); 7332] = [(); core::mem::offset_of!(cam_sensor_ctrl_t, pipeline_delay)];
const _: [(); 7334] = [(); core::mem::offset_of!(cam_sensor_ctrl_t, modeswitch_delay)];
const _: [(); 7336] = [(); core::mem::offset_of!(cam_sensor_ctrl_t, sensor_name)];
const _: [(); 7368] = [(); core::mem::offset_of!(cam_sensor_ctrl_t, probe_sensor_slave_addr)];
const _: [(); 7372] = [(); core::mem::offset_of!(cam_sensor_ctrl_t, aon_camera_id)];
const _: [(); 7376] = [(); core::mem::offset_of!(cam_sensor_ctrl_t, last_updated_req)];
const _: [(); 7384] = [(); core::mem::offset_of!(cam_sensor_ctrl_t, last_applied_req)];
const _: [(); 7392] = [(); core::mem::offset_of!(cam_sensor_ctrl_t, num_batched_frames)];
const _: [(); 7396] = [(); core::mem::offset_of!(cam_sensor_ctrl_t, is_stopped_by_user)];
const _: [(); 7397] = [(); core::mem::offset_of!(cam_sensor_ctrl_t, stream_off_after_eof)];
const _: [(); 7398] = [(); core::mem::offset_of!(cam_sensor_ctrl_t, stream_off_on_flush)];
const _: [(); 7399] = [(); core::mem::offset_of!(cam_sensor_ctrl_t, is_res_info_updated)];
const _: [(); 7400] = [(); core::mem::offset_of!(cam_sensor_ctrl_t, last_applied_done_timestamp)];
const _: [(); 7408] = [(); core::mem::offset_of!(cam_sensor_ctrl_t, hw_no_ops)];
const _: [(); 7416] = [(); core::mem::offset_of!(cam_sensor_ctrl_t, cci_debug)];
const _: [(); 7424] = [(); core::mem::offset_of!(cam_sensor_ctrl_t, vc_switch_delay)];
const _: [(); 7432] = [(); core::mem::offset_of!(cam_sensor_ctrl_t, read_buf_list)];
const _: [(); 7448] = [(); core::mem::offset_of!(cam_sensor_ctrl_t, read_buf_lock)];

// module-local | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_sensor_dev_res_info {
    pub res_index: u16, // offset=0
    pub feature_mask: u16, // offset=2
    pub fps: u32, // offset=4
    pub width: u32, // offset=8
    pub height: u32, // offset=12
    pub request_id: i64, // offset=16
    pub caps: [u8; 64], // offset=24
}
unsafe impl Sync for cam_sensor_dev_res_info {}
const _: [(); 88] = [(); core::mem::size_of::<cam_sensor_dev_res_info>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_sensor_dev_res_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_sensor_dev_res_info, res_index)];
const _: [(); 2] = [(); core::mem::offset_of!(cam_sensor_dev_res_info, feature_mask)];
const _: [(); 4] = [(); core::mem::offset_of!(cam_sensor_dev_res_info, fps)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_sensor_dev_res_info, width)];
const _: [(); 12] = [(); core::mem::offset_of!(cam_sensor_dev_res_info, height)];
const _: [(); 16] = [(); core::mem::offset_of!(cam_sensor_dev_res_info, request_id)];
const _: [(); 24] = [(); core::mem::offset_of!(cam_sensor_dev_res_info, caps)];

// kernel-abi | clang sizeof=64 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cam_sensor_frame_info {
    pub frame_sync_shift: u64, // offset=0
    pub frame_duration: u64, // offset=8
    pub blanking_duration: u64, // offset=16
    _pad_0: [u8; 40],
}
unsafe impl Sync for cam_sensor_frame_info {}
const _: [(); 64] = [(); core::mem::size_of::<cam_sensor_frame_info>()];
const _: [(); 1] = [(); core::mem::align_of::<cam_sensor_frame_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_sensor_frame_info, frame_sync_shift)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_sensor_frame_info, frame_duration)];
const _: [(); 16] = [(); core::mem::offset_of!(cam_sensor_frame_info, blanking_duration)];

// module-local | clang sizeof=664 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_sensor_i2c_devices {
    pub actuator: [*mut cam_actuator_ctrl_t; 16], // offset=0
    pub eeprom: [*mut cam_eeprom_ctrl_t; 16], // offset=128
    pub flash: [*mut cam_flash_ctrl; 16], // offset=256
    pub ois: [*mut cam_ois_ctrl_t; 16], // offset=384
    pub sensor: [*mut cam_sensor_ctrl_t; 16], // offset=512
    pub num_actuator: i32, // offset=640
    pub num_eeprom: i32, // offset=644
    pub num_flash: i32, // offset=648
    pub num_ois: i32, // offset=652
    pub num_sensor: i32, // offset=656
    _pad_0: [u8; 4],
}
unsafe impl Sync for cam_sensor_i2c_devices {}
const _: [(); 664] = [(); core::mem::size_of::<cam_sensor_i2c_devices>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_sensor_i2c_devices>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_sensor_i2c_devices, actuator)];
const _: [(); 128] = [(); core::mem::offset_of!(cam_sensor_i2c_devices, eeprom)];
const _: [(); 256] = [(); core::mem::offset_of!(cam_sensor_i2c_devices, flash)];
const _: [(); 384] = [(); core::mem::offset_of!(cam_sensor_i2c_devices, ois)];
const _: [(); 512] = [(); core::mem::offset_of!(cam_sensor_i2c_devices, sensor)];
const _: [(); 640] = [(); core::mem::offset_of!(cam_sensor_i2c_devices, num_actuator)];
const _: [(); 644] = [(); core::mem::offset_of!(cam_sensor_i2c_devices, num_eeprom)];
const _: [(); 648] = [(); core::mem::offset_of!(cam_sensor_i2c_devices, num_flash)];
const _: [(); 652] = [(); core::mem::offset_of!(cam_sensor_i2c_devices, num_ois)];
const _: [(); 656] = [(); core::mem::offset_of!(cam_sensor_i2c_devices, num_sensor)];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_sensor_i2c_reg_array {
    pub reg_addr: u32, // offset=0
    pub reg_data: u32, // offset=4
    pub delay: u32, // offset=8
    pub data_mask: u32, // offset=12
}
unsafe impl Sync for cam_sensor_i2c_reg_array {}
const _: [(); 16] = [(); core::mem::size_of::<cam_sensor_i2c_reg_array>()];
const _: [(); 4] = [(); core::mem::align_of::<cam_sensor_i2c_reg_array>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_sensor_i2c_reg_array, reg_addr)];
const _: [(); 4] = [(); core::mem::offset_of!(cam_sensor_i2c_reg_array, reg_data)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_sensor_i2c_reg_array, delay)];
const _: [(); 12] = [(); core::mem::offset_of!(cam_sensor_i2c_reg_array, data_mask)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_sensor_i2c_reg_setting {
    pub reg_setting: *mut cam_sensor_i2c_reg_array, // offset=0
    pub size: u32, // offset=8
    pub addr_type: u32, // offset=12
    pub data_type: u32, // offset=16
    pub delay: u16, // offset=20
    _pad_0: [u8; 2],
    pub read_buff: *mut u8, // offset=24
    pub read_buff_len: u32, // offset=32
    _pad_1: [u8; 4],
}
unsafe impl Sync for cam_sensor_i2c_reg_setting {}
const _: [(); 40] = [(); core::mem::size_of::<cam_sensor_i2c_reg_setting>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_sensor_i2c_reg_setting>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_sensor_i2c_reg_setting, reg_setting)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_sensor_i2c_reg_setting, size)];
const _: [(); 12] = [(); core::mem::offset_of!(cam_sensor_i2c_reg_setting, addr_type)];
const _: [(); 16] = [(); core::mem::offset_of!(cam_sensor_i2c_reg_setting, data_type)];
const _: [(); 20] = [(); core::mem::offset_of!(cam_sensor_i2c_reg_setting, delay)];
const _: [(); 24] = [(); core::mem::offset_of!(cam_sensor_i2c_reg_setting, read_buff)];
const _: [(); 32] = [(); core::mem::offset_of!(cam_sensor_i2c_reg_setting, read_buff_len)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_sensor_i2c_seq_reg {
    pub reg_addr: u32, // offset=0
    _pad_0: [u8; 4],
    pub reg_data: *mut u8, // offset=8
    pub size: u32, // offset=16
    pub addr_type: u32, // offset=20
}
unsafe impl Sync for cam_sensor_i2c_seq_reg {}
const _: [(); 24] = [(); core::mem::size_of::<cam_sensor_i2c_seq_reg>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_sensor_i2c_seq_reg>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_sensor_i2c_seq_reg, reg_addr)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_sensor_i2c_seq_reg, reg_data)];
const _: [(); 16] = [(); core::mem::offset_of!(cam_sensor_i2c_seq_reg, size)];
const _: [(); 20] = [(); core::mem::offset_of!(cam_sensor_i2c_seq_reg, addr_type)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_sensor_i3c_sensor_data {
    pub s_ctrl: *mut cam_sensor_ctrl_t, // offset=0
    pub probe_complete: completion, // offset=8
}
unsafe impl Sync for cam_sensor_i3c_sensor_data {}
const _: [(); 40] = [(); core::mem::size_of::<cam_sensor_i3c_sensor_data>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_sensor_i3c_sensor_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_sensor_i3c_sensor_data, s_ctrl)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_sensor_i3c_sensor_data, probe_complete)];

// kernel-abi | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_sensor_power_ctrl_t {
    pub dev: *mut device, // offset=0
    pub power_setting: *mut cam_sensor_power_setting, // offset=8
    pub power_setting_size: u16, // offset=16
    _pad_0: [u8; 6],
    pub power_down_setting: *mut cam_sensor_power_setting, // offset=24
    pub power_down_setting_size: u16, // offset=32
    _pad_1: [u8; 6],
    pub gpio_num_info: *mut msm_camera_gpio_num_info, // offset=40
    pub pinctrl_info: msm_pinctrl_info, // offset=48
    pub cam_pinctrl_status: u8, // offset=80
    _pad_2: [u8; 3],
    pub fail_type: u32, // offset=84
}
unsafe impl Sync for cam_sensor_power_ctrl_t {}
const _: [(); 88] = [(); core::mem::size_of::<cam_sensor_power_ctrl_t>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_sensor_power_ctrl_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_sensor_power_ctrl_t, dev)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_sensor_power_ctrl_t, power_setting)];
const _: [(); 16] = [(); core::mem::offset_of!(cam_sensor_power_ctrl_t, power_setting_size)];
const _: [(); 24] = [(); core::mem::offset_of!(cam_sensor_power_ctrl_t, power_down_setting)];
const _: [(); 32] = [(); core::mem::offset_of!(cam_sensor_power_ctrl_t, power_down_setting_size)];
const _: [(); 40] = [(); core::mem::offset_of!(cam_sensor_power_ctrl_t, gpio_num_info)];
const _: [(); 48] = [(); core::mem::offset_of!(cam_sensor_power_ctrl_t, pinctrl_info)];
const _: [(); 80] = [(); core::mem::offset_of!(cam_sensor_power_ctrl_t, cam_pinctrl_status)];
const _: [(); 84] = [(); core::mem::offset_of!(cam_sensor_power_ctrl_t, fail_type)];

// kernel-abi | clang sizeof=112 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_sensor_power_setting {
    pub seq_type: u32, // offset=0
    pub seq_val: u16, // offset=4
    _pad_0: [u8; 2],
    pub config_val: i64, // offset=8
    pub delay: u16, // offset=16
    _pad_1: [u8; 6],
    pub data: [*mut core::ffi::c_void; 10], // offset=24
    pub valid_config: bool, // offset=104
    _pad_2: [u8; 7],
}
unsafe impl Sync for cam_sensor_power_setting {}
const _: [(); 112] = [(); core::mem::size_of::<cam_sensor_power_setting>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_sensor_power_setting>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_sensor_power_setting, seq_type)];
const _: [(); 4] = [(); core::mem::offset_of!(cam_sensor_power_setting, seq_val)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_sensor_power_setting, config_val)];
const _: [(); 16] = [(); core::mem::offset_of!(cam_sensor_power_setting, delay)];
const _: [(); 24] = [(); core::mem::offset_of!(cam_sensor_power_setting, data)];
const _: [(); 104] = [(); core::mem::offset_of!(cam_sensor_power_setting, valid_config)];

// kernel-abi | clang sizeof=40 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cam_sensor_query_cap {
    pub slot_info: u32, // offset=0
    pub secure_camera: u32, // offset=4
    pub pos_pitch: u32, // offset=8
    pub pos_roll: u32, // offset=12
    pub pos_yaw: u32, // offset=16
    pub actuator_slot_id: u32, // offset=20
    pub eeprom_slot_id: u32, // offset=24
    pub ois_slot_id: u32, // offset=28
    pub flash_slot_id: u32, // offset=32
    pub csiphy_slot_id: u32, // offset=36
}
unsafe impl Sync for cam_sensor_query_cap {}
const _: [(); 40] = [(); core::mem::size_of::<cam_sensor_query_cap>()];
const _: [(); 1] = [(); core::mem::align_of::<cam_sensor_query_cap>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_sensor_query_cap, slot_info)];
const _: [(); 4] = [(); core::mem::offset_of!(cam_sensor_query_cap, secure_camera)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_sensor_query_cap, pos_pitch)];
const _: [(); 12] = [(); core::mem::offset_of!(cam_sensor_query_cap, pos_roll)];
const _: [(); 16] = [(); core::mem::offset_of!(cam_sensor_query_cap, pos_yaw)];
const _: [(); 20] = [(); core::mem::offset_of!(cam_sensor_query_cap, actuator_slot_id)];
const _: [(); 24] = [(); core::mem::offset_of!(cam_sensor_query_cap, eeprom_slot_id)];
const _: [(); 28] = [(); core::mem::offset_of!(cam_sensor_query_cap, ois_slot_id)];
const _: [(); 32] = [(); core::mem::offset_of!(cam_sensor_query_cap, flash_slot_id)];
const _: [(); 36] = [(); core::mem::offset_of!(cam_sensor_query_cap, csiphy_slot_id)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_sensor_qup_client {
    pub i2c_client: *mut i2c_client, // offset=0
    pub i3c_client: *mut i3c_device, // offset=8
    pub pm_ctrl_client_enable: bool, // offset=16
    pub i3c_wait_for_hotjoin: bool, // offset=17
    _pad_0: [u8; 6],
}
unsafe impl Sync for cam_sensor_qup_client {}
const _: [(); 24] = [(); core::mem::size_of::<cam_sensor_qup_client>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_sensor_qup_client>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_sensor_qup_client, i2c_client)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_sensor_qup_client, i3c_client)];
const _: [(); 16] = [(); core::mem::offset_of!(cam_sensor_qup_client, pm_ctrl_client_enable)];
const _: [(); 17] = [(); core::mem::offset_of!(cam_sensor_qup_client, i3c_wait_for_hotjoin)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_sensor_read_buf_list {
    pub read_buf_handle: i32, // offset=0
    _pad_0: [u8; 4],
    pub list: list_head, // offset=8
}
unsafe impl Sync for cam_sensor_read_buf_list {}
const _: [(); 24] = [(); core::mem::size_of::<cam_sensor_read_buf_list>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_sensor_read_buf_list>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_sensor_read_buf_list, read_buf_handle)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_sensor_read_buf_list, list)];

// kernel-abi | clang sizeof=92 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cam_sensor_res_info {
    pub res_index: u16, // offset=0
    pub fps: u32, // offset=2
    pub width: u32, // offset=6
    pub height: u32, // offset=10
    pub caps: [u8; 64], // offset=14
    pub num_valid_params: u32, // offset=78
    pub valid_param_mask: u32, // offset=82
    pub params: [u16; 3], // offset=86
}
unsafe impl Sync for cam_sensor_res_info {}
const _: [(); 92] = [(); core::mem::size_of::<cam_sensor_res_info>()];
const _: [(); 1] = [(); core::mem::align_of::<cam_sensor_res_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_sensor_res_info, res_index)];
const _: [(); 2] = [(); core::mem::offset_of!(cam_sensor_res_info, fps)];
const _: [(); 6] = [(); core::mem::offset_of!(cam_sensor_res_info, width)];
const _: [(); 10] = [(); core::mem::offset_of!(cam_sensor_res_info, height)];
const _: [(); 14] = [(); core::mem::offset_of!(cam_sensor_res_info, caps)];
const _: [(); 78] = [(); core::mem::offset_of!(cam_sensor_res_info, num_valid_params)];
const _: [(); 82] = [(); core::mem::offset_of!(cam_sensor_res_info, valid_param_mask)];
const _: [(); 86] = [(); core::mem::offset_of!(cam_sensor_res_info, params)];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_sensor_spi_client {
    pub spi_master: *mut spi_device, // offset=0
    pub cmd_tbl: cam_camera_spi_inst_tbl, // offset=8
    pub device_id0: u8, // offset=43
    pub device_id1: u8, // offset=44
    pub mfr_id0: u8, // offset=45
    pub mfr_id1: u8, // offset=46
    pub retry_delay: u8, // offset=47
    pub retries: u8, // offset=48
    pub busy_mask: u8, // offset=49
    pub page_size: u16, // offset=50
    pub erase_size: u32, // offset=52
}
unsafe impl Sync for cam_sensor_spi_client {}
const _: [(); 56] = [(); core::mem::size_of::<cam_sensor_spi_client>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_sensor_spi_client>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_sensor_spi_client, spi_master)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_sensor_spi_client, cmd_tbl)];
const _: [(); 43] = [(); core::mem::offset_of!(cam_sensor_spi_client, device_id0)];
const _: [(); 44] = [(); core::mem::offset_of!(cam_sensor_spi_client, device_id1)];
const _: [(); 45] = [(); core::mem::offset_of!(cam_sensor_spi_client, mfr_id0)];
const _: [(); 46] = [(); core::mem::offset_of!(cam_sensor_spi_client, mfr_id1)];
const _: [(); 47] = [(); core::mem::offset_of!(cam_sensor_spi_client, retry_delay)];
const _: [(); 48] = [(); core::mem::offset_of!(cam_sensor_spi_client, retries)];
const _: [(); 49] = [(); core::mem::offset_of!(cam_sensor_spi_client, busy_mask)];
const _: [(); 50] = [(); core::mem::offset_of!(cam_sensor_spi_client, page_size)];
const _: [(); 52] = [(); core::mem::offset_of!(cam_sensor_spi_client, erase_size)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_soc_gpio_data {
    pub cam_gpio_common_tbl: *mut gpio, // offset=0
    pub cam_gpio_common_tbl_size: u8, // offset=8
    _pad_0: [u8; 7],
    pub cam_gpio_req_tbl: *mut gpio, // offset=16
    pub cam_gpio_req_tbl_size: u8, // offset=24
    _pad_1: [u8; 7],
}
unsafe impl Sync for cam_soc_gpio_data {}
const _: [(); 32] = [(); core::mem::size_of::<cam_soc_gpio_data>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_soc_gpio_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_soc_gpio_data, cam_gpio_common_tbl)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_soc_gpio_data, cam_gpio_common_tbl_size)];
const _: [(); 16] = [(); core::mem::offset_of!(cam_soc_gpio_data, cam_gpio_req_tbl)];
const _: [(); 24] = [(); core::mem::offset_of!(cam_soc_gpio_data, cam_gpio_req_tbl_size)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_soc_reg_map {
    pub mem_base: *mut core::ffi::c_void, // offset=0
    _pad_0: [u8; 16],
}
unsafe impl Sync for cam_soc_reg_map {}
const _: [(); 24] = [(); core::mem::size_of::<cam_soc_reg_map>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_soc_reg_map>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_soc_reg_map, mem_base)];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_soc_util_clk_rates {
    _pad_0: [u8; 8],
    pub hw_client: [cam_soc_util_hw_client_clk_rates; 3], // offset=8
}
unsafe impl Sync for cam_soc_util_clk_rates {}
const _: [(); 56] = [(); core::mem::size_of::<cam_soc_util_clk_rates>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_soc_util_clk_rates>()];
const _: [(); 8] = [(); core::mem::offset_of!(cam_soc_util_clk_rates, hw_client)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_soc_util_hw_client_clk_rates {
    pub high: u64, // offset=0
    _pad_0: [u8; 8],
}
unsafe impl Sync for cam_soc_util_hw_client_clk_rates {}
const _: [(); 16] = [(); core::mem::size_of::<cam_soc_util_hw_client_clk_rates>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_soc_util_hw_client_clk_rates>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_soc_util_hw_client_clk_rates, high)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_start_stop_dev_cmd {
    _pad_0: [u8; 4],
    pub dev_handle: i32, // offset=4
}
unsafe impl Sync for cam_start_stop_dev_cmd {}
const _: [(); 8] = [(); core::mem::size_of::<cam_start_stop_dev_cmd>()];
const _: [(); 4] = [(); core::mem::align_of::<cam_start_stop_dev_cmd>()];
const _: [(); 4] = [(); core::mem::offset_of!(cam_start_stop_dev_cmd, dev_handle)];

// kernel-abi | clang sizeof=472 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_subdev {
    pub pdev: *mut platform_device, // offset=0
    pub sd: v4l2_subdev, // offset=8
    pub ops: *const v4l2_subdev_ops, // offset=392
    pub internal_ops: *const v4l2_subdev_internal_ops, // offset=400
    pub name: *mut u8, // offset=408
    pub sd_flags: u32, // offset=416
    _pad_0: [u8; 4],
    pub token: *mut core::ffi::c_void, // offset=424
    pub ent_function: u32, // offset=432
    _pad_1: [u8; 4],
    pub msg_cb: Option<unsafe extern "C" fn(*mut v4l2_subdev, u32, *mut core::ffi::c_void)>, // offset=440
    _pad_2: [u8; 16],
    pub close_seq_prior: u32, // offset=464
    _pad_3: [u8; 4],
}
unsafe impl Sync for cam_subdev {}
const _: [(); 472] = [(); core::mem::size_of::<cam_subdev>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_subdev>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_subdev, pdev)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_subdev, sd)];
const _: [(); 392] = [(); core::mem::offset_of!(cam_subdev, ops)];
const _: [(); 400] = [(); core::mem::offset_of!(cam_subdev, internal_ops)];
const _: [(); 408] = [(); core::mem::offset_of!(cam_subdev, name)];
const _: [(); 416] = [(); core::mem::offset_of!(cam_subdev, sd_flags)];
const _: [(); 424] = [(); core::mem::offset_of!(cam_subdev, token)];
const _: [(); 432] = [(); core::mem::offset_of!(cam_subdev, ent_function)];
const _: [(); 440] = [(); core::mem::offset_of!(cam_subdev, msg_cb)];
const _: [(); 464] = [(); core::mem::offset_of!(cam_subdev, close_seq_prior)];

// kernel-abi | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_subdev_msg_cdr_sweep_info {
    _pad_0: [u8; 8],
    pub csi2_rx_status: u32, // offset=8
    pub csi2_rx_total_crc_err: u32, // offset=12
    pub csi2_rx_total_pkts_rcvd: u32, // offset=16
    pub csi2_err_seen: bool, // offset=20
    pub epd_enabled: bool, // offset=21
    _pad_1: [u8; 2],
}
unsafe impl Sync for cam_subdev_msg_cdr_sweep_info {}
const _: [(); 24] = [(); core::mem::size_of::<cam_subdev_msg_cdr_sweep_info>()];
const _: [(); 4] = [(); core::mem::align_of::<cam_subdev_msg_cdr_sweep_info>()];
const _: [(); 8] = [(); core::mem::offset_of!(cam_subdev_msg_cdr_sweep_info, csi2_rx_status)];
const _: [(); 12] = [(); core::mem::offset_of!(cam_subdev_msg_cdr_sweep_info, csi2_rx_total_crc_err)];
const _: [(); 16] = [(); core::mem::offset_of!(cam_subdev_msg_cdr_sweep_info, csi2_rx_total_pkts_rcvd)];
const _: [(); 20] = [(); core::mem::offset_of!(cam_subdev_msg_cdr_sweep_info, csi2_err_seen)];
const _: [(); 21] = [(); core::mem::offset_of!(cam_subdev_msg_cdr_sweep_info, epd_enabled)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_subdev_msg_phy_conn_csid_info {
    _pad_0: [u8; 4],
    pub lane_cfg: u32, // offset=4
    pub core_idx: i32, // offset=8
}
unsafe impl Sync for cam_subdev_msg_phy_conn_csid_info {}
const _: [(); 12] = [(); core::mem::size_of::<cam_subdev_msg_phy_conn_csid_info>()];
const _: [(); 4] = [(); core::mem::align_of::<cam_subdev_msg_phy_conn_csid_info>()];
const _: [(); 4] = [(); core::mem::offset_of!(cam_subdev_msg_phy_conn_csid_info, lane_cfg)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_subdev_msg_phy_conn_csid_info, core_idx)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_subdev_msg_phy_drv_info {
    _pad_0: [u8; 4],
    pub lane_cfg: u32, // offset=4
    pub use_hw_client_voting: bool, // offset=8
    pub is_drv_config_en: bool, // offset=9
    _pad_1: [u8; 2],
}
unsafe impl Sync for cam_subdev_msg_phy_drv_info {}
const _: [(); 12] = [(); core::mem::size_of::<cam_subdev_msg_phy_drv_info>()];
const _: [(); 4] = [(); core::mem::align_of::<cam_subdev_msg_phy_drv_info>()];
const _: [(); 4] = [(); core::mem::offset_of!(cam_subdev_msg_phy_drv_info, lane_cfg)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_subdev_msg_phy_drv_info, use_hw_client_voting)];
const _: [(); 9] = [(); core::mem::offset_of!(cam_subdev_msg_phy_drv_info, is_drv_config_en)];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_subdev_msg_phy_halt_resume_info {
    _pad_0: [u8; 4],
    pub lane_cfg: u32, // offset=4
    pub csid_state: u32, // offset=8
    pub do_drv_ops: bool, // offset=12
    pub reset_resume_phy: bool, // offset=13
    _pad_1: [u8; 2],
}
unsafe impl Sync for cam_subdev_msg_phy_halt_resume_info {}
const _: [(); 16] = [(); core::mem::size_of::<cam_subdev_msg_phy_halt_resume_info>()];
const _: [(); 4] = [(); core::mem::align_of::<cam_subdev_msg_phy_halt_resume_info>()];
const _: [(); 4] = [(); core::mem::offset_of!(cam_subdev_msg_phy_halt_resume_info, lane_cfg)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_subdev_msg_phy_halt_resume_info, csid_state)];
const _: [(); 12] = [(); core::mem::offset_of!(cam_subdev_msg_phy_halt_resume_info, do_drv_ops)];
const _: [(); 13] = [(); core::mem::offset_of!(cam_subdev_msg_phy_halt_resume_info, reset_resume_phy)];

// module-local | clang sizeof=532 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_tpg_ver_1_3_reg_offset {
    pub tpg_hw_version: u32, // offset=0
    pub tpg_hw_status: u32, // offset=4
    pub tpg_ctrl: u32, // offset=8
    pub tpg_vc0_gain_cfg: u32, // offset=12
    pub tpg_vc0_cfg0: u32, // offset=16
    pub tpg_vc0_lfsr_seed: u32, // offset=20
    pub tpg_vc0_hbi_cfg: u32, // offset=24
    pub tpg_vc0_vbi_cfg: u32, // offset=28
    pub tpg_vc0_color_bar_cfg: u32, // offset=32
    pub tpg_vc0_dt_0_cfg_0: u32, // offset=36
    pub tpg_vc0_dt_0_cfg_1: u32, // offset=40
    pub tpg_vc0_dt_0_cfg_2: u32, // offset=44
    pub tpg_vc0_dt_1_cfg_0: u32, // offset=48
    pub tpg_vc0_dt_1_cfg_1: u32, // offset=52
    pub tpg_vc0_dt_1_cfg_2: u32, // offset=56
    pub tpg_vc0_dt_2_cfg_0: u32, // offset=60
    pub tpg_vc0_dt_2_cfg_1: u32, // offset=64
    pub tpg_vc0_dt_2_cfg_2: u32, // offset=68
    pub tpg_vc0_dt_3_cfg_0: u32, // offset=72
    pub tpg_vc0_dt_3_cfg_1: u32, // offset=76
    pub tpg_vc0_dt_3_cfg_2: u32, // offset=80
    pub tpg_vc0_color_bar_cfa_color0: u32, // offset=84
    pub tpg_vc0_color_bar_cfa_color1: u32, // offset=88
    pub tpg_vc0_color_bar_cfa_color2: u32, // offset=92
    pub tpg_vc0_color_bar_cfa_color3: u32, // offset=96
    pub tpg_vc1_gain_cfg: u32, // offset=100
    pub tpg_vc1_shdr_cfg: u32, // offset=104
    pub tpg_vc1_cfg0: u32, // offset=108
    pub tpg_vc1_lfsr_seed: u32, // offset=112
    pub tpg_vc1_hbi_cfg: u32, // offset=116
    pub tpg_vc1_vbi_cfg: u32, // offset=120
    pub tpg_vc1_color_bar_cfg: u32, // offset=124
    pub tpg_vc1_dt_0_cfg_0: u32, // offset=128
    pub tpg_vc1_dt_0_cfg_1: u32, // offset=132
    pub tpg_vc1_dt_0_cfg_2: u32, // offset=136
    pub tpg_vc1_dt_1_cfg_0: u32, // offset=140
    pub tpg_vc1_dt_1_cfg_1: u32, // offset=144
    pub tpg_vc1_dt_1_cfg_2: u32, // offset=148
    pub tpg_vc1_dt_2_cfg_0: u32, // offset=152
    pub tpg_vc1_dt_2_cfg_1: u32, // offset=156
    pub tpg_vc1_dt_2_cfg_2: u32, // offset=160
    pub tpg_vc1_dt_3_cfg_0: u32, // offset=164
    pub tpg_vc1_dt_3_cfg_1: u32, // offset=168
    pub tpg_vc1_dt_3_cfg_2: u32, // offset=172
    pub tpg_vc1_color_bar_cfa_color0: u32, // offset=176
    pub tpg_vc1_color_bar_cfa_color1: u32, // offset=180
    pub tpg_vc1_color_bar_cfa_color2: u32, // offset=184
    pub tpg_vc1_color_bar_cfa_color3: u32, // offset=188
    pub tpg_vc2_gain_cfg: u32, // offset=192
    pub tpg_vc2_shdr_cfg: u32, // offset=196
    pub tpg_vc2_cfg0: u32, // offset=200
    pub tpg_vc2_lfsr_seed: u32, // offset=204
    pub tpg_vc2_hbi_cfg: u32, // offset=208
    pub tpg_vc2_vbi_cfg: u32, // offset=212
    pub tpg_vc2_color_bar_cfg: u32, // offset=216
    pub tpg_vc2_dt_0_cfg_0: u32, // offset=220
    pub tpg_vc2_dt_0_cfg_1: u32, // offset=224
    pub tpg_vc2_dt_0_cfg_2: u32, // offset=228
    pub tpg_vc2_dt_1_cfg_0: u32, // offset=232
    pub tpg_vc2_dt_1_cfg_1: u32, // offset=236
    pub tpg_vc2_dt_1_cfg_2: u32, // offset=240
    pub tpg_vc2_dt_2_cfg_0: u32, // offset=244
    pub tpg_vc2_dt_2_cfg_1: u32, // offset=248
    pub tpg_vc2_dt_2_cfg_2: u32, // offset=252
    pub tpg_vc2_dt_3_cfg_0: u32, // offset=256
    pub tpg_vc2_dt_3_cfg_1: u32, // offset=260
    pub tpg_vc2_dt_3_cfg_2: u32, // offset=264
    pub tpg_vc2_color_bar_cfa_color0: u32, // offset=268
    pub tpg_vc2_color_bar_cfa_color1: u32, // offset=272
    pub tpg_vc2_color_bar_cfa_color2: u32, // offset=276
    pub tpg_vc2_color_bar_cfa_color3: u32, // offset=280
    pub tpg_vc3_gain_cfg: u32, // offset=284
    pub tpg_vc3_shdr_cfg: u32, // offset=288
    pub tpg_vc3_cfg0: u32, // offset=292
    pub tpg_vc3_lfsr_seed: u32, // offset=296
    pub tpg_vc3_hbi_cfg: u32, // offset=300
    pub tpg_vc3_vbi_cfg: u32, // offset=304
    pub tpg_vc3_color_bar_cfg: u32, // offset=308
    pub tpg_vc3_dt_0_cfg_0: u32, // offset=312
    pub tpg_vc3_dt_0_cfg_1: u32, // offset=316
    pub tpg_vc3_dt_0_cfg_2: u32, // offset=320
    pub tpg_vc3_dt_1_cfg_0: u32, // offset=324
    pub tpg_vc3_dt_1_cfg_1: u32, // offset=328
    pub tpg_vc3_dt_1_cfg_2: u32, // offset=332
    pub tpg_vc3_dt_2_cfg_0: u32, // offset=336
    pub tpg_vc3_dt_2_cfg_1: u32, // offset=340
    pub tpg_vc3_dt_2_cfg_2: u32, // offset=344
    pub tpg_vc3_dt_3_cfg_0: u32, // offset=348
    pub tpg_vc3_dt_3_cfg_1: u32, // offset=352
    pub tpg_vc3_dt_3_cfg_2: u32, // offset=356
    pub tpg_vc3_color_bar_cfa_color0: u32, // offset=360
    pub tpg_vc3_color_bar_cfa_color1: u32, // offset=364
    pub tpg_vc3_color_bar_cfa_color2: u32, // offset=368
    pub tpg_vc3_color_bar_cfa_color3: u32, // offset=372
    pub tpg_throttle: u32, // offset=376
    pub tpg_top_irq_status: u32, // offset=380
    pub tpg_top_irq_mask: u32, // offset=384
    pub tpg_top_irq_clear: u32, // offset=388
    pub tpg_top_irq_set: u32, // offset=392
    pub tpg_top_irq_cmd: u32, // offset=396
    pub tpg_top_clear: u32, // offset=400
    pub tpg_test_bus_crtl: u32, // offset=404
    pub tpg_spare: u32, // offset=408
    pub major_version: u32, // offset=412
    pub minor_version: u32, // offset=416
    pub version_incr: u32, // offset=420
    pub tpg_en_shift_val: u32, // offset=424
    pub tpg_cphy_dphy_sel_shift_val: u32, // offset=428
    pub tpg_num_active_lanes_shift: u32, // offset=432
    pub tpg_fe_pkt_en_shift: u32, // offset=436
    pub tpg_fs_pkt_en_shift: u32, // offset=440
    pub tpg_line_interleaving_mode_shift: u32, // offset=444
    pub tpg_num_frames_shift_val: u32, // offset=448
    pub tpg_num_dts_shift_val: u32, // offset=452
    pub tpg_v_blank_cnt_shift: u32, // offset=456
    pub tpg_dt_encode_format_shift: u32, // offset=460
    pub tpg_payload_mode_color: u32, // offset=464
    pub tpg_split_en_shift: u32, // offset=468
    pub top_mux_reg_offset: u32, // offset=472
    pub tpg_vc_dt_pattern_id_shift: u32, // offset=476
    pub tpg_num_active_vcs_shift: u32, // offset=480
    pub tpg_color_bar_qcfa_en_shift: u32, // offset=484
    pub tpg_color_bar_qcfa_rotate_period_shift: u32, // offset=488
    pub tpg_overlap_shdr_en_shift: u32, // offset=492
    pub tpg_num_batch_shift: u32, // offset=496
    pub tpg_xcfa_en_shift: u32, // offset=500
    pub tpg_noise_en_shift: u32, // offset=504
    pub tpg_size_x_shift: u32, // offset=508
    pub tpg_size_y_shift: u32, // offset=512
    pub tpg_gain_shift: u32, // offset=516
    pub tpg_shdr_offset_num_batch_shift: u32, // offset=520
    pub tpg_shdr_line_offset0_shift: u32, // offset=524
    pub tpg_shdr_line_offset1_shift: u32, // offset=528
}
unsafe impl Sync for cam_tpg_ver_1_3_reg_offset {}
const _: [(); 532] = [(); core::mem::size_of::<cam_tpg_ver_1_3_reg_offset>()];
const _: [(); 4] = [(); core::mem::align_of::<cam_tpg_ver_1_3_reg_offset>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_hw_version)];
const _: [(); 4] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_hw_status)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_ctrl)];
const _: [(); 12] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc0_gain_cfg)];
const _: [(); 16] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc0_cfg0)];
const _: [(); 20] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc0_lfsr_seed)];
const _: [(); 24] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc0_hbi_cfg)];
const _: [(); 28] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc0_vbi_cfg)];
const _: [(); 32] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc0_color_bar_cfg)];
const _: [(); 36] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc0_dt_0_cfg_0)];
const _: [(); 40] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc0_dt_0_cfg_1)];
const _: [(); 44] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc0_dt_0_cfg_2)];
const _: [(); 48] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc0_dt_1_cfg_0)];
const _: [(); 52] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc0_dt_1_cfg_1)];
const _: [(); 56] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc0_dt_1_cfg_2)];
const _: [(); 60] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc0_dt_2_cfg_0)];
const _: [(); 64] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc0_dt_2_cfg_1)];
const _: [(); 68] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc0_dt_2_cfg_2)];
const _: [(); 72] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc0_dt_3_cfg_0)];
const _: [(); 76] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc0_dt_3_cfg_1)];
const _: [(); 80] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc0_dt_3_cfg_2)];
const _: [(); 84] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc0_color_bar_cfa_color0)];
const _: [(); 88] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc0_color_bar_cfa_color1)];
const _: [(); 92] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc0_color_bar_cfa_color2)];
const _: [(); 96] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc0_color_bar_cfa_color3)];
const _: [(); 100] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc1_gain_cfg)];
const _: [(); 104] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc1_shdr_cfg)];
const _: [(); 108] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc1_cfg0)];
const _: [(); 112] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc1_lfsr_seed)];
const _: [(); 116] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc1_hbi_cfg)];
const _: [(); 120] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc1_vbi_cfg)];
const _: [(); 124] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc1_color_bar_cfg)];
const _: [(); 128] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc1_dt_0_cfg_0)];
const _: [(); 132] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc1_dt_0_cfg_1)];
const _: [(); 136] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc1_dt_0_cfg_2)];
const _: [(); 140] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc1_dt_1_cfg_0)];
const _: [(); 144] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc1_dt_1_cfg_1)];
const _: [(); 148] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc1_dt_1_cfg_2)];
const _: [(); 152] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc1_dt_2_cfg_0)];
const _: [(); 156] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc1_dt_2_cfg_1)];
const _: [(); 160] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc1_dt_2_cfg_2)];
const _: [(); 164] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc1_dt_3_cfg_0)];
const _: [(); 168] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc1_dt_3_cfg_1)];
const _: [(); 172] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc1_dt_3_cfg_2)];
const _: [(); 176] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc1_color_bar_cfa_color0)];
const _: [(); 180] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc1_color_bar_cfa_color1)];
const _: [(); 184] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc1_color_bar_cfa_color2)];
const _: [(); 188] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc1_color_bar_cfa_color3)];
const _: [(); 192] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc2_gain_cfg)];
const _: [(); 196] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc2_shdr_cfg)];
const _: [(); 200] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc2_cfg0)];
const _: [(); 204] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc2_lfsr_seed)];
const _: [(); 208] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc2_hbi_cfg)];
const _: [(); 212] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc2_vbi_cfg)];
const _: [(); 216] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc2_color_bar_cfg)];
const _: [(); 220] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc2_dt_0_cfg_0)];
const _: [(); 224] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc2_dt_0_cfg_1)];
const _: [(); 228] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc2_dt_0_cfg_2)];
const _: [(); 232] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc2_dt_1_cfg_0)];
const _: [(); 236] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc2_dt_1_cfg_1)];
const _: [(); 240] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc2_dt_1_cfg_2)];
const _: [(); 244] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc2_dt_2_cfg_0)];
const _: [(); 248] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc2_dt_2_cfg_1)];
const _: [(); 252] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc2_dt_2_cfg_2)];
const _: [(); 256] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc2_dt_3_cfg_0)];
const _: [(); 260] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc2_dt_3_cfg_1)];
const _: [(); 264] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc2_dt_3_cfg_2)];
const _: [(); 268] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc2_color_bar_cfa_color0)];
const _: [(); 272] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc2_color_bar_cfa_color1)];
const _: [(); 276] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc2_color_bar_cfa_color2)];
const _: [(); 280] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc2_color_bar_cfa_color3)];
const _: [(); 284] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc3_gain_cfg)];
const _: [(); 288] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc3_shdr_cfg)];
const _: [(); 292] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc3_cfg0)];
const _: [(); 296] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc3_lfsr_seed)];
const _: [(); 300] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc3_hbi_cfg)];
const _: [(); 304] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc3_vbi_cfg)];
const _: [(); 308] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc3_color_bar_cfg)];
const _: [(); 312] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc3_dt_0_cfg_0)];
const _: [(); 316] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc3_dt_0_cfg_1)];
const _: [(); 320] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc3_dt_0_cfg_2)];
const _: [(); 324] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc3_dt_1_cfg_0)];
const _: [(); 328] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc3_dt_1_cfg_1)];
const _: [(); 332] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc3_dt_1_cfg_2)];
const _: [(); 336] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc3_dt_2_cfg_0)];
const _: [(); 340] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc3_dt_2_cfg_1)];
const _: [(); 344] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc3_dt_2_cfg_2)];
const _: [(); 348] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc3_dt_3_cfg_0)];
const _: [(); 352] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc3_dt_3_cfg_1)];
const _: [(); 356] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc3_dt_3_cfg_2)];
const _: [(); 360] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc3_color_bar_cfa_color0)];
const _: [(); 364] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc3_color_bar_cfa_color1)];
const _: [(); 368] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc3_color_bar_cfa_color2)];
const _: [(); 372] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc3_color_bar_cfa_color3)];
const _: [(); 376] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_throttle)];
const _: [(); 380] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_top_irq_status)];
const _: [(); 384] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_top_irq_mask)];
const _: [(); 388] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_top_irq_clear)];
const _: [(); 392] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_top_irq_set)];
const _: [(); 396] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_top_irq_cmd)];
const _: [(); 400] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_top_clear)];
const _: [(); 404] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_test_bus_crtl)];
const _: [(); 408] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_spare)];
const _: [(); 412] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, major_version)];
const _: [(); 416] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, minor_version)];
const _: [(); 420] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, version_incr)];
const _: [(); 424] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_en_shift_val)];
const _: [(); 428] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_cphy_dphy_sel_shift_val)];
const _: [(); 432] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_num_active_lanes_shift)];
const _: [(); 436] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_fe_pkt_en_shift)];
const _: [(); 440] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_fs_pkt_en_shift)];
const _: [(); 444] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_line_interleaving_mode_shift)];
const _: [(); 448] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_num_frames_shift_val)];
const _: [(); 452] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_num_dts_shift_val)];
const _: [(); 456] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_v_blank_cnt_shift)];
const _: [(); 460] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_dt_encode_format_shift)];
const _: [(); 464] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_payload_mode_color)];
const _: [(); 468] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_split_en_shift)];
const _: [(); 472] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, top_mux_reg_offset)];
const _: [(); 476] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_vc_dt_pattern_id_shift)];
const _: [(); 480] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_num_active_vcs_shift)];
const _: [(); 484] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_color_bar_qcfa_en_shift)];
const _: [(); 488] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_color_bar_qcfa_rotate_period_shift)];
const _: [(); 492] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_overlap_shdr_en_shift)];
const _: [(); 496] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_num_batch_shift)];
const _: [(); 500] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_xcfa_en_shift)];
const _: [(); 504] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_noise_en_shift)];
const _: [(); 508] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_size_x_shift)];
const _: [(); 512] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_size_y_shift)];
const _: [(); 516] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_gain_shift)];
const _: [(); 520] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_shdr_offset_num_batch_shift)];
const _: [(); 524] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_shdr_line_offset0_shift)];
const _: [(); 528] = [(); core::mem::offset_of!(cam_tpg_ver_1_3_reg_offset, tpg_shdr_line_offset1_shift)];

// module-local | clang sizeof=1036 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_tpg_ver_1_4_reg_offset {
    pub hw_version: i32, // offset=0
    pub hw_status: i32, // offset=4
    pub dmi_cfg: i32, // offset=8
    pub dmi_lut_cfg: i32, // offset=12
    pub dmi_data: i32, // offset=16
    pub dmi_data_1: i32, // offset=20
    pub dmi_data_2: i32, // offset=24
    pub dmi_data_3: i32, // offset=28
    pub dmi_data_4: i32, // offset=32
    pub dmi_data_5: i32, // offset=36
    pub dmi_data_6: i32, // offset=40
    pub dmi_data_7: i32, // offset=44
    pub dmi_data_8: i32, // offset=48
    pub dmi_data_9: i32, // offset=52
    pub dmi_data_10: i32, // offset=56
    pub dmi_data_11: i32, // offset=60
    pub dmi_data_12: i32, // offset=64
    pub dmi_data_13: i32, // offset=68
    pub dmi_data_14: i32, // offset=72
    pub dmi_data_15: i32, // offset=76
    pub dmi_cmd: i32, // offset=80
    pub dmi_status: i32, // offset=84
    pub dmi_lut_bank_cfg: i32, // offset=88
    pub module_lut_bank_cfg: i32, // offset=92
    pub tpg_vc0_gain_cfg: i32, // offset=96
    pub tpg_ctrl: i32, // offset=100
    pub tpg_vc0_cfg0: i32, // offset=104
    pub tpg_vc0_lfsr_seed: i32, // offset=108
    pub tpg_vc0_hbi_cfg: i32, // offset=112
    pub tpg_vc0_vbi_cfg: i32, // offset=116
    pub tpg_vc0_color_bars_cfg: i32, // offset=120
    pub tpg_vc0_dt_0_cfg_0: i32, // offset=124
    pub tpg_vc0_dt_0_cfg_1: i32, // offset=128
    pub tpg_vc0_dt_0_cfg_2: i32, // offset=132
    pub tpg_vc0_dt_1_cfg_0: i32, // offset=136
    pub tpg_vc0_dt_1_cfg_1: i32, // offset=140
    pub tpg_vc0_dt_1_cfg_2: i32, // offset=144
    pub tpg_vc0_dt_2_cfg_0: i32, // offset=148
    pub tpg_vc0_dt_2_cfg_1: i32, // offset=152
    pub tpg_vc0_dt_2_cfg_2: i32, // offset=156
    pub tpg_vc0_dt_3_cfg_0: i32, // offset=160
    pub tpg_vc0_dt_3_cfg_1: i32, // offset=164
    pub tpg_vc0_dt_3_cfg_2: i32, // offset=168
    pub tpg_vc0_throttle: i32, // offset=172
    pub tpg_vc0_color_bar_cfa_color0: i32, // offset=176
    pub tpg_vc0_color_bar_cfa_color1: i32, // offset=180
    pub tpg_vc0_color_bar_cfa_color2: i32, // offset=184
    pub tpg_vc0_color_bar_cfa_color3: i32, // offset=188
    pub tpg_vc1_gain_cfg: i32, // offset=192
    pub tpg_vc1_shdr_cfg: i32, // offset=196
    pub tpg_vc1_cfg0: i32, // offset=200
    pub tpg_vc1_lfsr_seed: i32, // offset=204
    pub tpg_vc1_hbi_cfg: i32, // offset=208
    pub tpg_vc1_vbi_cfg: i32, // offset=212
    pub tpg_vc1_color_bars_cfg: i32, // offset=216
    pub tpg_vc1_dt_0_cfg_0: i32, // offset=220
    pub tpg_vc1_dt_0_cfg_1: i32, // offset=224
    pub tpg_vc1_dt_0_cfg_2: i32, // offset=228
    pub tpg_vc1_dt_1_cfg_0: i32, // offset=232
    pub tpg_vc1_dt_1_cfg_1: i32, // offset=236
    pub tpg_vc1_dt_1_cfg_2: i32, // offset=240
    pub tpg_vc1_dt_2_cfg_0: i32, // offset=244
    pub tpg_vc1_dt_2_cfg_1: i32, // offset=248
    pub tpg_vc1_dt_2_cfg_2: i32, // offset=252
    pub tpg_vc1_dt_3_cfg_0: i32, // offset=256
    pub tpg_vc1_dt_3_cfg_1: i32, // offset=260
    pub tpg_vc1_dt_3_cfg_2: i32, // offset=264
    pub tpg_vc1_throttle: i32, // offset=268
    pub tpg_vc1_color_bar_cfa_color0: i32, // offset=272
    pub tpg_vc1_color_bar_cfa_color1: i32, // offset=276
    pub tpg_vc1_color_bar_cfa_color2: i32, // offset=280
    pub tpg_vc1_color_bar_cfa_color3: i32, // offset=284
    pub tpg_vc2_gain_cfg: i32, // offset=288
    pub tpg_vc2_shdr_cfg: i32, // offset=292
    pub tpg_vc2_cfg0: i32, // offset=296
    pub tpg_vc2_lfsr_seed: i32, // offset=300
    pub tpg_vc2_hbi_cfg: i32, // offset=304
    pub tpg_vc2_vbi_cfg: i32, // offset=308
    pub tpg_vc2_color_bars_cfg: i32, // offset=312
    pub tpg_vc2_dt_0_cfg_0: i32, // offset=316
    pub tpg_vc2_dt_0_cfg_1: i32, // offset=320
    pub tpg_vc2_dt_0_cfg_2: i32, // offset=324
    pub tpg_vc2_dt_1_cfg_0: i32, // offset=328
    pub tpg_vc2_dt_1_cfg_1: i32, // offset=332
    pub tpg_vc2_dt_1_cfg_2: i32, // offset=336
    pub tpg_vc2_dt_2_cfg_0: i32, // offset=340
    pub tpg_vc2_dt_2_cfg_1: i32, // offset=344
    pub tpg_vc2_dt_2_cfg_2: i32, // offset=348
    pub tpg_vc2_dt_3_cfg_0: i32, // offset=352
    pub tpg_vc2_dt_3_cfg_1: i32, // offset=356
    pub tpg_vc2_dt_3_cfg_2: i32, // offset=360
    pub tpg_vc2_throttle: i32, // offset=364
    pub tpg_vc2_color_bar_cfa_color0: i32, // offset=368
    pub tpg_vc2_color_bar_cfa_color1: i32, // offset=372
    pub tpg_vc2_color_bar_cfa_color2: i32, // offset=376
    pub tpg_vc2_color_bar_cfa_color3: i32, // offset=380
    pub tpg_vc3_gain_cfg: i32, // offset=384
    pub tpg_vc3_shdr_cfg: i32, // offset=388
    pub tpg_vc3_cfg0: i32, // offset=392
    pub tpg_vc3_lfsr_seed: i32, // offset=396
    pub tpg_vc3_hbi_cfg: i32, // offset=400
    pub tpg_vc3_vbi_cfg: i32, // offset=404
    pub tpg_vc3_color_bars_cfg: i32, // offset=408
    pub tpg_vc3_dt_0_cfg_0: i32, // offset=412
    pub tpg_vc3_dt_0_cfg_1: i32, // offset=416
    pub tpg_vc3_dt_0_cfg_2: i32, // offset=420
    pub tpg_vc3_dt_1_cfg_0: i32, // offset=424
    pub tpg_vc3_dt_1_cfg_1: i32, // offset=428
    pub tpg_vc3_dt_1_cfg_2: i32, // offset=432
    pub tpg_vc3_dt_2_cfg_0: i32, // offset=436
    pub tpg_vc3_dt_2_cfg_1: i32, // offset=440
    pub tpg_vc3_dt_2_cfg_2: i32, // offset=444
    pub tpg_vc3_dt_3_cfg_0: i32, // offset=448
    pub tpg_vc3_dt_3_cfg_1: i32, // offset=452
    pub tpg_vc3_dt_3_cfg_2: i32, // offset=456
    pub tpg_vc3_throttle: i32, // offset=460
    pub tpg_vc3_color_bar_cfa_color0: i32, // offset=464
    pub tpg_vc3_color_bar_cfa_color1: i32, // offset=468
    pub tpg_vc3_color_bar_cfa_color2: i32, // offset=472
    pub tpg_vc3_color_bar_cfa_color3: i32, // offset=476
    pub top_irq_status: i32, // offset=480
    pub top_irq_mask: i32, // offset=484
    pub top_irq_clear: i32, // offset=488
    pub top_irq_set: i32, // offset=492
    pub irq_cmd: i32, // offset=496
    pub tpg_ctrl_cmd: i32, // offset=500
    pub test_bus_ctrl: i32, // offset=504
    pub spare: i32, // offset=508
    pub gen_shift: i32, // offset=512
    pub rev_shift: i32, // offset=516
    pub step_shift: i32, // offset=520
    pub violation_shift: i32, // offset=524
    pub auto_load_pattern_shift: i32, // offset=528
    pub auto_load_en_shift: i32, // offset=532
    pub addr_shift: i32, // offset=536
    pub lut_sel_shift: i32, // offset=540
    pub data_shift: i32, // offset=544
    pub auto_load_status_clr_shift: i32, // offset=548
    pub auto_load_cmd_shift: i32, // offset=552
    pub auto_load_done_shift: i32, // offset=556
    pub bank_sel_shift: i32, // offset=560
    pub gain_shift: i32, // offset=564
    pub num_active_vc_shift: i32, // offset=568
    pub overlap_shdr_en_shift: i32, // offset=572
    pub vc_dt_pattern_id_shift: i32, // offset=576
    pub num_active_lanes_shift: i32, // offset=580
    pub phy_sel_shift: i32, // offset=584
    pub num_frames_shift: i32, // offset=588
    pub num_batch_shift: i32, // offset=592
    pub num_active_dt_shift: i32, // offset=596
    pub fe_dis_shift: i32, // offset=600
    pub fs_dis_shift: i32, // offset=604
    pub vc_num_shift: i32, // offset=608
    pub seed_shift: i32, // offset=612
    pub hbi_clk_cnt_shift: i32, // offset=616
    pub vbi_line_cnt_shift: i32, // offset=620
    pub size_y_shift: i32, // offset=624
    pub size_x_shift: i32, // offset=628
    pub xcfa_en_shift: i32, // offset=632
    pub rotate_period_shift: i32, // offset=636
    pub pix_intl_hdr_mode_shift: i32, // offset=640
    pub noise_en_shift: i32, // offset=644
    pub split_en_shift: i32, // offset=648
    pub qcfa_en_shift: i32, // offset=652
    pub pix_pattern_shift: i32, // offset=656
    pub frame_width_shift: i32, // offset=660
    pub frame_height_shift: i32, // offset=664
    pub crc_xor_mask_shift: i32, // offset=668
    pub ecc_xor_mask_shift: i32, // offset=672
    pub nfi_ssm_mode_en_shift: i32, // offset=676
    pub data_type_shift: i32, // offset=680
    pub encode_format_shift: i32, // offset=684
    pub user_specified_payload_shift: i32, // offset=688
    pub payload_mode_shift: i32, // offset=692
    pub pattern_shift: i32, // offset=696
    pub array15_shift: i32, // offset=700
    pub array14_shift: i32, // offset=704
    pub array13_shift: i32, // offset=708
    pub array12_shift: i32, // offset=712
    pub array11_shift: i32, // offset=716
    pub array10_shift: i32, // offset=720
    pub array9_shift: i32, // offset=724
    pub array8_shift: i32, // offset=728
    pub array7_shift: i32, // offset=732
    pub array6_shift: i32, // offset=736
    pub array5_shift: i32, // offset=740
    pub array4_shift: i32, // offset=744
    pub array3_shift: i32, // offset=748
    pub array2_shift: i32, // offset=752
    pub array1_shift: i32, // offset=756
    pub array0_shift: i32, // offset=760
    pub array31_shift: i32, // offset=764
    pub array30_shift: i32, // offset=768
    pub array29_shift: i32, // offset=772
    pub array28_shift: i32, // offset=776
    pub array27_shift: i32, // offset=780
    pub array26_shift: i32, // offset=784
    pub array25_shift: i32, // offset=788
    pub array24_shift: i32, // offset=792
    pub array23_shift: i32, // offset=796
    pub array22_shift: i32, // offset=800
    pub array21_shift: i32, // offset=804
    pub array20_shift: i32, // offset=808
    pub array19_shift: i32, // offset=812
    pub array18_shift: i32, // offset=816
    pub array17_shift: i32, // offset=820
    pub array16_shift: i32, // offset=824
    pub array47_shift: i32, // offset=828
    pub array46_shift: i32, // offset=832
    pub array45_shift: i32, // offset=836
    pub array44_shift: i32, // offset=840
    pub array43_shift: i32, // offset=844
    pub array42_shift: i32, // offset=848
    pub array41_shift: i32, // offset=852
    pub array40_shift: i32, // offset=856
    pub array39_shift: i32, // offset=860
    pub array38_shift: i32, // offset=864
    pub array37_shift: i32, // offset=868
    pub array36_shift: i32, // offset=872
    pub array35_shift: i32, // offset=876
    pub array34_shift: i32, // offset=880
    pub array33_shift: i32, // offset=884
    pub array32_shift: i32, // offset=888
    pub array63_shift: i32, // offset=892
    pub array62_shift: i32, // offset=896
    pub array61_shift: i32, // offset=900
    pub array60_shift: i32, // offset=904
    pub array59_shift: i32, // offset=908
    pub array58_shift: i32, // offset=912
    pub array57_shift: i32, // offset=916
    pub array56_shift: i32, // offset=920
    pub array55_shift: i32, // offset=924
    pub array54_shift: i32, // offset=928
    pub array53_shift: i32, // offset=932
    pub array52_shift: i32, // offset=936
    pub array51_shift: i32, // offset=940
    pub array50_shift: i32, // offset=944
    pub array49_shift: i32, // offset=948
    pub array48_shift: i32, // offset=952
    pub shdr_offset_num_batch_shift: i32, // offset=956
    pub shdr_line_offset1_shift: i32, // offset=960
    pub shdr_line_offset0_shift: i32, // offset=964
    pub tpg_done_status_shift: i32, // offset=968
    pub rup_done_status_shift: i32, // offset=972
    pub status_vec_shift: i32, // offset=976
    pub rup_done_mask_vec_shift: i32, // offset=980
    pub tpg_done_mask_vec_shift: i32, // offset=984
    pub rup_done_clear_vec_shift: i32, // offset=988
    pub tpg_done_clear_vec_shift: i32, // offset=992
    pub set_vec_shift: i32, // offset=996
    pub set_shift: i32, // offset=1000
    pub clear_shift: i32, // offset=1004
    pub test_en_cmd_shift: i32, // offset=1008
    pub hw_reset_shift: i32, // offset=1012
    pub test_bus_en_shift: i32, // offset=1016
    pub test_bus_sel_shift: i32, // offset=1020
    pub spare_shift: i32, // offset=1024
    pub async_mode_min_hbi: i32, // offset=1028
    pub async_mode_min_hbi_shift: i32, // offset=1032
}
unsafe impl Sync for cam_tpg_ver_1_4_reg_offset {}
const _: [(); 1036] = [(); core::mem::size_of::<cam_tpg_ver_1_4_reg_offset>()];
const _: [(); 4] = [(); core::mem::align_of::<cam_tpg_ver_1_4_reg_offset>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, hw_version)];
const _: [(); 4] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, hw_status)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, dmi_cfg)];
const _: [(); 12] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, dmi_lut_cfg)];
const _: [(); 16] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, dmi_data)];
const _: [(); 20] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, dmi_data_1)];
const _: [(); 24] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, dmi_data_2)];
const _: [(); 28] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, dmi_data_3)];
const _: [(); 32] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, dmi_data_4)];
const _: [(); 36] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, dmi_data_5)];
const _: [(); 40] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, dmi_data_6)];
const _: [(); 44] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, dmi_data_7)];
const _: [(); 48] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, dmi_data_8)];
const _: [(); 52] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, dmi_data_9)];
const _: [(); 56] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, dmi_data_10)];
const _: [(); 60] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, dmi_data_11)];
const _: [(); 64] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, dmi_data_12)];
const _: [(); 68] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, dmi_data_13)];
const _: [(); 72] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, dmi_data_14)];
const _: [(); 76] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, dmi_data_15)];
const _: [(); 80] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, dmi_cmd)];
const _: [(); 84] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, dmi_status)];
const _: [(); 88] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, dmi_lut_bank_cfg)];
const _: [(); 92] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, module_lut_bank_cfg)];
const _: [(); 96] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc0_gain_cfg)];
const _: [(); 100] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_ctrl)];
const _: [(); 104] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc0_cfg0)];
const _: [(); 108] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc0_lfsr_seed)];
const _: [(); 112] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc0_hbi_cfg)];
const _: [(); 116] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc0_vbi_cfg)];
const _: [(); 120] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc0_color_bars_cfg)];
const _: [(); 124] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc0_dt_0_cfg_0)];
const _: [(); 128] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc0_dt_0_cfg_1)];
const _: [(); 132] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc0_dt_0_cfg_2)];
const _: [(); 136] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc0_dt_1_cfg_0)];
const _: [(); 140] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc0_dt_1_cfg_1)];
const _: [(); 144] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc0_dt_1_cfg_2)];
const _: [(); 148] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc0_dt_2_cfg_0)];
const _: [(); 152] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc0_dt_2_cfg_1)];
const _: [(); 156] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc0_dt_2_cfg_2)];
const _: [(); 160] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc0_dt_3_cfg_0)];
const _: [(); 164] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc0_dt_3_cfg_1)];
const _: [(); 168] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc0_dt_3_cfg_2)];
const _: [(); 172] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc0_throttle)];
const _: [(); 176] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc0_color_bar_cfa_color0)];
const _: [(); 180] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc0_color_bar_cfa_color1)];
const _: [(); 184] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc0_color_bar_cfa_color2)];
const _: [(); 188] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc0_color_bar_cfa_color3)];
const _: [(); 192] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc1_gain_cfg)];
const _: [(); 196] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc1_shdr_cfg)];
const _: [(); 200] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc1_cfg0)];
const _: [(); 204] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc1_lfsr_seed)];
const _: [(); 208] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc1_hbi_cfg)];
const _: [(); 212] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc1_vbi_cfg)];
const _: [(); 216] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc1_color_bars_cfg)];
const _: [(); 220] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc1_dt_0_cfg_0)];
const _: [(); 224] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc1_dt_0_cfg_1)];
const _: [(); 228] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc1_dt_0_cfg_2)];
const _: [(); 232] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc1_dt_1_cfg_0)];
const _: [(); 236] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc1_dt_1_cfg_1)];
const _: [(); 240] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc1_dt_1_cfg_2)];
const _: [(); 244] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc1_dt_2_cfg_0)];
const _: [(); 248] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc1_dt_2_cfg_1)];
const _: [(); 252] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc1_dt_2_cfg_2)];
const _: [(); 256] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc1_dt_3_cfg_0)];
const _: [(); 260] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc1_dt_3_cfg_1)];
const _: [(); 264] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc1_dt_3_cfg_2)];
const _: [(); 268] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc1_throttle)];
const _: [(); 272] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc1_color_bar_cfa_color0)];
const _: [(); 276] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc1_color_bar_cfa_color1)];
const _: [(); 280] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc1_color_bar_cfa_color2)];
const _: [(); 284] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc1_color_bar_cfa_color3)];
const _: [(); 288] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc2_gain_cfg)];
const _: [(); 292] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc2_shdr_cfg)];
const _: [(); 296] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc2_cfg0)];
const _: [(); 300] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc2_lfsr_seed)];
const _: [(); 304] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc2_hbi_cfg)];
const _: [(); 308] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc2_vbi_cfg)];
const _: [(); 312] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc2_color_bars_cfg)];
const _: [(); 316] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc2_dt_0_cfg_0)];
const _: [(); 320] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc2_dt_0_cfg_1)];
const _: [(); 324] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc2_dt_0_cfg_2)];
const _: [(); 328] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc2_dt_1_cfg_0)];
const _: [(); 332] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc2_dt_1_cfg_1)];
const _: [(); 336] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc2_dt_1_cfg_2)];
const _: [(); 340] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc2_dt_2_cfg_0)];
const _: [(); 344] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc2_dt_2_cfg_1)];
const _: [(); 348] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc2_dt_2_cfg_2)];
const _: [(); 352] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc2_dt_3_cfg_0)];
const _: [(); 356] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc2_dt_3_cfg_1)];
const _: [(); 360] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc2_dt_3_cfg_2)];
const _: [(); 364] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc2_throttle)];
const _: [(); 368] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc2_color_bar_cfa_color0)];
const _: [(); 372] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc2_color_bar_cfa_color1)];
const _: [(); 376] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc2_color_bar_cfa_color2)];
const _: [(); 380] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc2_color_bar_cfa_color3)];
const _: [(); 384] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc3_gain_cfg)];
const _: [(); 388] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc3_shdr_cfg)];
const _: [(); 392] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc3_cfg0)];
const _: [(); 396] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc3_lfsr_seed)];
const _: [(); 400] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc3_hbi_cfg)];
const _: [(); 404] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc3_vbi_cfg)];
const _: [(); 408] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc3_color_bars_cfg)];
const _: [(); 412] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc3_dt_0_cfg_0)];
const _: [(); 416] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc3_dt_0_cfg_1)];
const _: [(); 420] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc3_dt_0_cfg_2)];
const _: [(); 424] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc3_dt_1_cfg_0)];
const _: [(); 428] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc3_dt_1_cfg_1)];
const _: [(); 432] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc3_dt_1_cfg_2)];
const _: [(); 436] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc3_dt_2_cfg_0)];
const _: [(); 440] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc3_dt_2_cfg_1)];
const _: [(); 444] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc3_dt_2_cfg_2)];
const _: [(); 448] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc3_dt_3_cfg_0)];
const _: [(); 452] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc3_dt_3_cfg_1)];
const _: [(); 456] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc3_dt_3_cfg_2)];
const _: [(); 460] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc3_throttle)];
const _: [(); 464] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc3_color_bar_cfa_color0)];
const _: [(); 468] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc3_color_bar_cfa_color1)];
const _: [(); 472] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc3_color_bar_cfa_color2)];
const _: [(); 476] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_vc3_color_bar_cfa_color3)];
const _: [(); 480] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, top_irq_status)];
const _: [(); 484] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, top_irq_mask)];
const _: [(); 488] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, top_irq_clear)];
const _: [(); 492] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, top_irq_set)];
const _: [(); 496] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, irq_cmd)];
const _: [(); 500] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_ctrl_cmd)];
const _: [(); 504] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, test_bus_ctrl)];
const _: [(); 508] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, spare)];
const _: [(); 512] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, gen_shift)];
const _: [(); 516] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, rev_shift)];
const _: [(); 520] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, step_shift)];
const _: [(); 524] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, violation_shift)];
const _: [(); 528] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, auto_load_pattern_shift)];
const _: [(); 532] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, auto_load_en_shift)];
const _: [(); 536] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, addr_shift)];
const _: [(); 540] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, lut_sel_shift)];
const _: [(); 544] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, data_shift)];
const _: [(); 548] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, auto_load_status_clr_shift)];
const _: [(); 552] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, auto_load_cmd_shift)];
const _: [(); 556] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, auto_load_done_shift)];
const _: [(); 560] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, bank_sel_shift)];
const _: [(); 564] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, gain_shift)];
const _: [(); 568] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, num_active_vc_shift)];
const _: [(); 572] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, overlap_shdr_en_shift)];
const _: [(); 576] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, vc_dt_pattern_id_shift)];
const _: [(); 580] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, num_active_lanes_shift)];
const _: [(); 584] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, phy_sel_shift)];
const _: [(); 588] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, num_frames_shift)];
const _: [(); 592] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, num_batch_shift)];
const _: [(); 596] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, num_active_dt_shift)];
const _: [(); 600] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, fe_dis_shift)];
const _: [(); 604] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, fs_dis_shift)];
const _: [(); 608] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, vc_num_shift)];
const _: [(); 612] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, seed_shift)];
const _: [(); 616] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, hbi_clk_cnt_shift)];
const _: [(); 620] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, vbi_line_cnt_shift)];
const _: [(); 624] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, size_y_shift)];
const _: [(); 628] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, size_x_shift)];
const _: [(); 632] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, xcfa_en_shift)];
const _: [(); 636] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, rotate_period_shift)];
const _: [(); 640] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, pix_intl_hdr_mode_shift)];
const _: [(); 644] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, noise_en_shift)];
const _: [(); 648] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, split_en_shift)];
const _: [(); 652] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, qcfa_en_shift)];
const _: [(); 656] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, pix_pattern_shift)];
const _: [(); 660] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, frame_width_shift)];
const _: [(); 664] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, frame_height_shift)];
const _: [(); 668] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, crc_xor_mask_shift)];
const _: [(); 672] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, ecc_xor_mask_shift)];
const _: [(); 676] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, nfi_ssm_mode_en_shift)];
const _: [(); 680] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, data_type_shift)];
const _: [(); 684] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, encode_format_shift)];
const _: [(); 688] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, user_specified_payload_shift)];
const _: [(); 692] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, payload_mode_shift)];
const _: [(); 696] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, pattern_shift)];
const _: [(); 700] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array15_shift)];
const _: [(); 704] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array14_shift)];
const _: [(); 708] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array13_shift)];
const _: [(); 712] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array12_shift)];
const _: [(); 716] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array11_shift)];
const _: [(); 720] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array10_shift)];
const _: [(); 724] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array9_shift)];
const _: [(); 728] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array8_shift)];
const _: [(); 732] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array7_shift)];
const _: [(); 736] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array6_shift)];
const _: [(); 740] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array5_shift)];
const _: [(); 744] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array4_shift)];
const _: [(); 748] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array3_shift)];
const _: [(); 752] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array2_shift)];
const _: [(); 756] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array1_shift)];
const _: [(); 760] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array0_shift)];
const _: [(); 764] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array31_shift)];
const _: [(); 768] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array30_shift)];
const _: [(); 772] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array29_shift)];
const _: [(); 776] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array28_shift)];
const _: [(); 780] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array27_shift)];
const _: [(); 784] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array26_shift)];
const _: [(); 788] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array25_shift)];
const _: [(); 792] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array24_shift)];
const _: [(); 796] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array23_shift)];
const _: [(); 800] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array22_shift)];
const _: [(); 804] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array21_shift)];
const _: [(); 808] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array20_shift)];
const _: [(); 812] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array19_shift)];
const _: [(); 816] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array18_shift)];
const _: [(); 820] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array17_shift)];
const _: [(); 824] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array16_shift)];
const _: [(); 828] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array47_shift)];
const _: [(); 832] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array46_shift)];
const _: [(); 836] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array45_shift)];
const _: [(); 840] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array44_shift)];
const _: [(); 844] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array43_shift)];
const _: [(); 848] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array42_shift)];
const _: [(); 852] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array41_shift)];
const _: [(); 856] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array40_shift)];
const _: [(); 860] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array39_shift)];
const _: [(); 864] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array38_shift)];
const _: [(); 868] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array37_shift)];
const _: [(); 872] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array36_shift)];
const _: [(); 876] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array35_shift)];
const _: [(); 880] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array34_shift)];
const _: [(); 884] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array33_shift)];
const _: [(); 888] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array32_shift)];
const _: [(); 892] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array63_shift)];
const _: [(); 896] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array62_shift)];
const _: [(); 900] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array61_shift)];
const _: [(); 904] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array60_shift)];
const _: [(); 908] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array59_shift)];
const _: [(); 912] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array58_shift)];
const _: [(); 916] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array57_shift)];
const _: [(); 920] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array56_shift)];
const _: [(); 924] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array55_shift)];
const _: [(); 928] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array54_shift)];
const _: [(); 932] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array53_shift)];
const _: [(); 936] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array52_shift)];
const _: [(); 940] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array51_shift)];
const _: [(); 944] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array50_shift)];
const _: [(); 948] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array49_shift)];
const _: [(); 952] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, array48_shift)];
const _: [(); 956] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, shdr_offset_num_batch_shift)];
const _: [(); 960] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, shdr_line_offset1_shift)];
const _: [(); 964] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, shdr_line_offset0_shift)];
const _: [(); 968] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_done_status_shift)];
const _: [(); 972] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, rup_done_status_shift)];
const _: [(); 976] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, status_vec_shift)];
const _: [(); 980] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, rup_done_mask_vec_shift)];
const _: [(); 984] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_done_mask_vec_shift)];
const _: [(); 988] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, rup_done_clear_vec_shift)];
const _: [(); 992] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, tpg_done_clear_vec_shift)];
const _: [(); 996] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, set_vec_shift)];
const _: [(); 1000] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, set_shift)];
const _: [(); 1004] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, clear_shift)];
const _: [(); 1008] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, test_en_cmd_shift)];
const _: [(); 1012] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, hw_reset_shift)];
const _: [(); 1016] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, test_bus_en_shift)];
const _: [(); 1020] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, test_bus_sel_shift)];
const _: [(); 1024] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, spare_shift)];
const _: [(); 1028] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, async_mode_min_hbi)];
const _: [(); 1032] = [(); core::mem::offset_of!(cam_tpg_ver_1_4_reg_offset, async_mode_min_hbi_shift)];

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct camera_io_master {
    pub master_type: i32, // offset=0
    _pad_0: [u8; 4],
    pub qup_client: *mut cam_sensor_qup_client, // offset=8
    pub cci_client: *mut cam_sensor_cci_client, // offset=16
    pub spi_client: *mut cam_sensor_spi_client, // offset=24
    pub sensor_name: [u8; 32], // offset=32
}
unsafe impl Sync for camera_io_master {}
const _: [(); 64] = [(); core::mem::size_of::<camera_io_master>()];
const _: [(); 8] = [(); core::mem::align_of::<camera_io_master>()];
const _: [(); 0] = [(); core::mem::offset_of!(camera_io_master, master_type)];
const _: [(); 8] = [(); core::mem::offset_of!(camera_io_master, qup_client)];
const _: [(); 16] = [(); core::mem::offset_of!(camera_io_master, cci_client)];
const _: [(); 24] = [(); core::mem::offset_of!(camera_io_master, spi_client)];
const _: [(); 32] = [(); core::mem::offset_of!(camera_io_master, sensor_name)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct camera_submodule {
    pub name: *mut u8, // offset=0
    pub num_component: u32, // offset=8
    _pad_0: [u8; 4],
    pub component: *const camera_submodule_component, // offset=16
}
unsafe impl Sync for camera_submodule {}
const _: [(); 24] = [(); core::mem::size_of::<camera_submodule>()];
const _: [(); 8] = [(); core::mem::align_of::<camera_submodule>()];
const _: [(); 0] = [(); core::mem::offset_of!(camera_submodule, name)];
const _: [(); 8] = [(); core::mem::offset_of!(camera_submodule, num_component)];
const _: [(); 16] = [(); core::mem::offset_of!(camera_submodule, component)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct camera_submodule_component {
    pub init: Option<unsafe extern "C" fn() -> i32>, // offset=0
    pub exit: Option<unsafe extern "C" fn()>, // offset=8
}
unsafe impl Sync for camera_submodule_component {}
const _: [(); 16] = [(); core::mem::size_of::<camera_submodule_component>()];
const _: [(); 8] = [(); core::mem::align_of::<camera_submodule_component>()];
const _: [(); 0] = [(); core::mem::offset_of!(camera_submodule_component, init)];
const _: [(); 8] = [(); core::mem::offset_of!(camera_submodule_component, exit)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct clk { _opaque: [u8; 0] }
unsafe impl Sync for clk {}

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct common_header {
    pub first_word: u32, // offset=0
    pub fifth_byte: u8, // offset=4
    pub cmd_type: u8, // offset=5
    pub reserved: u16, // offset=6
}
unsafe impl Sync for common_header {}
const _: [(); 8] = [(); core::mem::size_of::<common_header>()];
const _: [(); 4] = [(); core::mem::align_of::<common_header>()];
const _: [(); 0] = [(); core::mem::offset_of!(common_header, first_word)];
const _: [(); 4] = [(); core::mem::offset_of!(common_header, fifth_byte)];
const _: [(); 5] = [(); core::mem::offset_of!(common_header, cmd_type)];
const _: [(); 6] = [(); core::mem::offset_of!(common_header, reserved)];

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
pub struct component_ops {
    pub bind: Option<unsafe extern "C" fn(*mut device, *mut device, *mut core::ffi::c_void) -> i32>, // offset=0
    pub unbind: Option<unsafe extern "C" fn(*mut device, *mut device, *mut core::ffi::c_void)>, // offset=8
}
unsafe impl Sync for component_ops {}
const _: [(); 16] = [(); core::mem::size_of::<component_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<component_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(component_ops, bind)];
const _: [(); 8] = [(); core::mem::offset_of!(component_ops, unbind)];

// module-local | clang sizeof=112 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct csiphy_ctrl_t {
    pub csiphy_reg: *mut csiphy_reg_parms_t, // offset=0
    pub csiphy_common_reg: *mut csiphy_reg_t, // offset=8
    pub csiphy_irq_reg: *mut csiphy_reg_t, // offset=16
    pub csiphy_reset_enter_regs: *mut csiphy_reg_t, // offset=24
    pub csiphy_reset_exit_regs: *mut csiphy_reg_t, // offset=32
    pub csiphy_lane_config_reg: *mut csiphy_reg_t, // offset=40
    pub csiphy_bist_reg: *mut bist_reg_settings_t, // offset=48
    pub csiphy_2ph_reg: *mut csiphy_reg_t, // offset=56
    pub csiphy_2ph_combo_mode_reg: *mut csiphy_reg_t, // offset=64
    pub csiphy_3ph_reg: *mut csiphy_reg_t, // offset=72
    pub csiphy_3ph_combo_reg: *mut csiphy_reg_t, // offset=80
    pub csiphy_2ph_3ph_mode_reg: *mut csiphy_reg_t, // offset=88
    pub getclockvoting: Option<unsafe extern "C" fn(*mut csiphy_device, i32) -> u32>, // offset=96
    pub data_rates_settings_table: *mut data_rate_settings_t, // offset=104
}
unsafe impl Sync for csiphy_ctrl_t {}
const _: [(); 112] = [(); core::mem::size_of::<csiphy_ctrl_t>()];
const _: [(); 8] = [(); core::mem::align_of::<csiphy_ctrl_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(csiphy_ctrl_t, csiphy_reg)];
const _: [(); 8] = [(); core::mem::offset_of!(csiphy_ctrl_t, csiphy_common_reg)];
const _: [(); 16] = [(); core::mem::offset_of!(csiphy_ctrl_t, csiphy_irq_reg)];
const _: [(); 24] = [(); core::mem::offset_of!(csiphy_ctrl_t, csiphy_reset_enter_regs)];
const _: [(); 32] = [(); core::mem::offset_of!(csiphy_ctrl_t, csiphy_reset_exit_regs)];
const _: [(); 40] = [(); core::mem::offset_of!(csiphy_ctrl_t, csiphy_lane_config_reg)];
const _: [(); 48] = [(); core::mem::offset_of!(csiphy_ctrl_t, csiphy_bist_reg)];
const _: [(); 56] = [(); core::mem::offset_of!(csiphy_ctrl_t, csiphy_2ph_reg)];
const _: [(); 64] = [(); core::mem::offset_of!(csiphy_ctrl_t, csiphy_2ph_combo_mode_reg)];
const _: [(); 72] = [(); core::mem::offset_of!(csiphy_ctrl_t, csiphy_3ph_reg)];
const _: [(); 80] = [(); core::mem::offset_of!(csiphy_ctrl_t, csiphy_3ph_combo_reg)];
const _: [(); 88] = [(); core::mem::offset_of!(csiphy_ctrl_t, csiphy_2ph_3ph_mode_reg)];
const _: [(); 96] = [(); core::mem::offset_of!(csiphy_ctrl_t, getclockvoting)];
const _: [(); 104] = [(); core::mem::offset_of!(csiphy_ctrl_t, data_rates_settings_table)];

// module-local | clang sizeof=4504 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct csiphy_device {
    pub device_name: [u8; 20], // offset=0
    _pad_0: [u8; 4],
    pub mutex: mutex, // offset=24
    pub hw_version: u32, // offset=48
    pub clk_lane: u32, // offset=52
    pub acquire_count: u32, // offset=56
    pub start_dev_count: u32, // offset=60
    pub cpas_handle: u32, // offset=64
    pub session_max_device_support: u8, // offset=68
    pub combo_mode: u8, // offset=69
    pub cphy_dphy_combo_mode: u8, // offset=70
    pub rx_clk_src_idx: u8, // offset=71
    pub timer_clk_src_idx: u8, // offset=72
    pub is_divisor_32_comp: u8, // offset=73
    pub curr_data_rate_idx: u8, // offset=74
    _pad_1: [u8; 1],
    pub csiphy_state: u32, // offset=76
    pub ctrl_reg: *mut csiphy_ctrl_t, // offset=80
    pub ref_count: i32, // offset=88
    _pad_2: [u8; 4],
    pub v4l2_dev_str: cam_subdev, // offset=96
    pub csiphy_info: [cam_csiphy_param; 3], // offset=568
    pub soc_info: cam_hw_soc_info, // offset=880
    pub current_data_rate: u64, // offset=4200
    pub curr_clk_vote_level: u32, // offset=4208
    _pad_3: [u8; 4],
    pub csiphy_cpas_cp_reg_mask: [u64; 3], // offset=4216
    pub ops: cam_req_mgr_kmd_ops, // offset=4240
    pub crm_cb: *mut cam_req_mgr_crm_cb, // offset=4296
    pub cdr_params: cam_csiphy_dev_cdr_sweep_params, // offset=4304
    _pad_4: [u8; 4],
    pub qmargin_data: csiphy_qmargin_sweep_data, // offset=4320
    pub prgm_cmn_reg_across_csiphy: bool, // offset=4440
    pub en_common_status_reg_dump: bool, // offset=4441
    pub en_lane_status_reg_dump: bool, // offset=4442
    pub en_full_phy_reg_dump: bool, // offset=4443
    pub skip_aux_settings: bool, // offset=4444
    pub domain_id_security: bool, // offset=4445
    pub preamble_enable: u16, // offset=4446
    pub phy_dts_name: [u8; 50], // offset=4448
    pub device_has_customized: u8, // offset=4498
    _pad_5: [u8; 5],
}
unsafe impl Sync for csiphy_device {}
const _: [(); 4504] = [(); core::mem::size_of::<csiphy_device>()];
const _: [(); 8] = [(); core::mem::align_of::<csiphy_device>()];
const _: [(); 0] = [(); core::mem::offset_of!(csiphy_device, device_name)];
const _: [(); 24] = [(); core::mem::offset_of!(csiphy_device, mutex)];
const _: [(); 48] = [(); core::mem::offset_of!(csiphy_device, hw_version)];
const _: [(); 52] = [(); core::mem::offset_of!(csiphy_device, clk_lane)];
const _: [(); 56] = [(); core::mem::offset_of!(csiphy_device, acquire_count)];
const _: [(); 60] = [(); core::mem::offset_of!(csiphy_device, start_dev_count)];
const _: [(); 64] = [(); core::mem::offset_of!(csiphy_device, cpas_handle)];
const _: [(); 68] = [(); core::mem::offset_of!(csiphy_device, session_max_device_support)];
const _: [(); 69] = [(); core::mem::offset_of!(csiphy_device, combo_mode)];
const _: [(); 70] = [(); core::mem::offset_of!(csiphy_device, cphy_dphy_combo_mode)];
const _: [(); 71] = [(); core::mem::offset_of!(csiphy_device, rx_clk_src_idx)];
const _: [(); 72] = [(); core::mem::offset_of!(csiphy_device, timer_clk_src_idx)];
const _: [(); 73] = [(); core::mem::offset_of!(csiphy_device, is_divisor_32_comp)];
const _: [(); 74] = [(); core::mem::offset_of!(csiphy_device, curr_data_rate_idx)];
const _: [(); 76] = [(); core::mem::offset_of!(csiphy_device, csiphy_state)];
const _: [(); 80] = [(); core::mem::offset_of!(csiphy_device, ctrl_reg)];
const _: [(); 88] = [(); core::mem::offset_of!(csiphy_device, ref_count)];
const _: [(); 96] = [(); core::mem::offset_of!(csiphy_device, v4l2_dev_str)];
const _: [(); 568] = [(); core::mem::offset_of!(csiphy_device, csiphy_info)];
const _: [(); 880] = [(); core::mem::offset_of!(csiphy_device, soc_info)];
const _: [(); 4200] = [(); core::mem::offset_of!(csiphy_device, current_data_rate)];
const _: [(); 4208] = [(); core::mem::offset_of!(csiphy_device, curr_clk_vote_level)];
const _: [(); 4216] = [(); core::mem::offset_of!(csiphy_device, csiphy_cpas_cp_reg_mask)];
const _: [(); 4240] = [(); core::mem::offset_of!(csiphy_device, ops)];
const _: [(); 4296] = [(); core::mem::offset_of!(csiphy_device, crm_cb)];
const _: [(); 4304] = [(); core::mem::offset_of!(csiphy_device, cdr_params)];
const _: [(); 4320] = [(); core::mem::offset_of!(csiphy_device, qmargin_data)];
const _: [(); 4440] = [(); core::mem::offset_of!(csiphy_device, prgm_cmn_reg_across_csiphy)];
const _: [(); 4441] = [(); core::mem::offset_of!(csiphy_device, en_common_status_reg_dump)];
const _: [(); 4442] = [(); core::mem::offset_of!(csiphy_device, en_lane_status_reg_dump)];
const _: [(); 4443] = [(); core::mem::offset_of!(csiphy_device, en_full_phy_reg_dump)];
const _: [(); 4444] = [(); core::mem::offset_of!(csiphy_device, skip_aux_settings)];
const _: [(); 4445] = [(); core::mem::offset_of!(csiphy_device, domain_id_security)];
const _: [(); 4446] = [(); core::mem::offset_of!(csiphy_device, preamble_enable)];
const _: [(); 4448] = [(); core::mem::offset_of!(csiphy_device, phy_dts_name)];
const _: [(); 4498] = [(); core::mem::offset_of!(csiphy_device, device_has_customized)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct csiphy_hdl_tbl {
    pub device_hdl: i32, // offset=0
    pub session_hdl: i32, // offset=4
}
unsafe impl Sync for csiphy_hdl_tbl {}
const _: [(); 8] = [(); core::mem::size_of::<csiphy_hdl_tbl>()];
const _: [(); 4] = [(); core::mem::align_of::<csiphy_hdl_tbl>()];
const _: [(); 0] = [(); core::mem::offset_of!(csiphy_hdl_tbl, device_hdl)];
const _: [(); 4] = [(); core::mem::offset_of!(csiphy_hdl_tbl, session_hdl)];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct csiphy_qmargin_csid_output {
    pub csi2_rx_status: u32, // offset=0
    pub csi2_total_crc_err: u32, // offset=4
    pub csi2_total_pkts_rcvd: u32, // offset=8
    pub csi2_err_seen: bool, // offset=12
    pub epd_enabled: bool, // offset=13
    _pad_0: [u8; 2],
}
unsafe impl Sync for csiphy_qmargin_csid_output {}
const _: [(); 16] = [(); core::mem::size_of::<csiphy_qmargin_csid_output>()];
const _: [(); 4] = [(); core::mem::align_of::<csiphy_qmargin_csid_output>()];
const _: [(); 0] = [(); core::mem::offset_of!(csiphy_qmargin_csid_output, csi2_rx_status)];
const _: [(); 4] = [(); core::mem::offset_of!(csiphy_qmargin_csid_output, csi2_total_crc_err)];
const _: [(); 8] = [(); core::mem::offset_of!(csiphy_qmargin_csid_output, csi2_total_pkts_rcvd)];
const _: [(); 12] = [(); core::mem::offset_of!(csiphy_qmargin_csid_output, csi2_err_seen)];
const _: [(); 13] = [(); core::mem::offset_of!(csiphy_qmargin_csid_output, epd_enabled)];

// module-local | clang sizeof=120 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct csiphy_qmargin_sweep_data {
    pub qmargin_csid_output: csiphy_qmargin_csid_output, // offset=0
    pub cdr_regs: [csiphy_reg_t; 3], // offset=16
    pub csiphy_qmargin_output_regs: [u32; 11], // offset=64
    _pad_0: [u8; 4],
    pub bw: u64, // offset=112
}
unsafe impl Sync for csiphy_qmargin_sweep_data {}
const _: [(); 120] = [(); core::mem::size_of::<csiphy_qmargin_sweep_data>()];
const _: [(); 8] = [(); core::mem::align_of::<csiphy_qmargin_sweep_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(csiphy_qmargin_sweep_data, qmargin_csid_output)];
const _: [(); 16] = [(); core::mem::offset_of!(csiphy_qmargin_sweep_data, cdr_regs)];
const _: [(); 64] = [(); core::mem::offset_of!(csiphy_qmargin_sweep_data, csiphy_qmargin_output_regs)];
const _: [(); 112] = [(); core::mem::offset_of!(csiphy_qmargin_sweep_data, bw)];

// module-local | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct csiphy_reg_parms_t {
    pub mipi_csiphy_glbl_irq_cmd_addr: u32, // offset=0
    pub mipi_csiphy_interrupt_status0_addr: u32, // offset=4
    pub mipi_csiphy_interrupt_clear0_addr: u32, // offset=8
    _pad_0: [u8; 4],
    pub status_reg_params: *mut cam_cphy_dphy_status_reg_params_t, // offset=16
    pub size_offset_betn_lanes: u32, // offset=24
    pub csiphy_interrupt_status_size: u32, // offset=28
    pub csiphy_num_common_status_regs: u32, // offset=32
    pub csiphy_common_reg_array_size: u32, // offset=36
    pub csiphy_reset_enter_array_size: u32, // offset=40
    pub csiphy_reset_exit_array_size: u32, // offset=44
    pub csiphy_2ph_config_array_size: u32, // offset=48
    pub csiphy_3ph_config_array_size: u32, // offset=52
    pub csiphy_2ph_3ph_config_array_size: u32, // offset=56
    pub csiphy_2ph_combo_config_array_size: u32, // offset=60
    pub csiphy_3ph_combo_config_array_size: u32, // offset=64
    _pad_1: [u8; 4],
    pub aon_sel_params: *mut cam_csiphy_aon_sel_params_t, // offset=72
}
unsafe impl Sync for csiphy_reg_parms_t {}
const _: [(); 80] = [(); core::mem::size_of::<csiphy_reg_parms_t>()];
const _: [(); 8] = [(); core::mem::align_of::<csiphy_reg_parms_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(csiphy_reg_parms_t, mipi_csiphy_glbl_irq_cmd_addr)];
const _: [(); 4] = [(); core::mem::offset_of!(csiphy_reg_parms_t, mipi_csiphy_interrupt_status0_addr)];
const _: [(); 8] = [(); core::mem::offset_of!(csiphy_reg_parms_t, mipi_csiphy_interrupt_clear0_addr)];
const _: [(); 16] = [(); core::mem::offset_of!(csiphy_reg_parms_t, status_reg_params)];
const _: [(); 24] = [(); core::mem::offset_of!(csiphy_reg_parms_t, size_offset_betn_lanes)];
const _: [(); 28] = [(); core::mem::offset_of!(csiphy_reg_parms_t, csiphy_interrupt_status_size)];
const _: [(); 32] = [(); core::mem::offset_of!(csiphy_reg_parms_t, csiphy_num_common_status_regs)];
const _: [(); 36] = [(); core::mem::offset_of!(csiphy_reg_parms_t, csiphy_common_reg_array_size)];
const _: [(); 40] = [(); core::mem::offset_of!(csiphy_reg_parms_t, csiphy_reset_enter_array_size)];
const _: [(); 44] = [(); core::mem::offset_of!(csiphy_reg_parms_t, csiphy_reset_exit_array_size)];
const _: [(); 48] = [(); core::mem::offset_of!(csiphy_reg_parms_t, csiphy_2ph_config_array_size)];
const _: [(); 52] = [(); core::mem::offset_of!(csiphy_reg_parms_t, csiphy_3ph_config_array_size)];
const _: [(); 56] = [(); core::mem::offset_of!(csiphy_reg_parms_t, csiphy_2ph_3ph_config_array_size)];
const _: [(); 60] = [(); core::mem::offset_of!(csiphy_reg_parms_t, csiphy_2ph_combo_config_array_size)];
const _: [(); 64] = [(); core::mem::offset_of!(csiphy_reg_parms_t, csiphy_3ph_combo_config_array_size)];
const _: [(); 72] = [(); core::mem::offset_of!(csiphy_reg_parms_t, aon_sel_params)];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct csiphy_reg_t {
    pub reg_addr: i32, // offset=0
    pub reg_data: i32, // offset=4
    pub delay: i32, // offset=8
    pub csiphy_param_type: u32, // offset=12
}
unsafe impl Sync for csiphy_reg_t {}
const _: [(); 16] = [(); core::mem::size_of::<csiphy_reg_t>()];
const _: [(); 4] = [(); core::mem::align_of::<csiphy_reg_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(csiphy_reg_t, reg_addr)];
const _: [(); 4] = [(); core::mem::offset_of!(csiphy_reg_t, reg_data)];
const _: [(); 8] = [(); core::mem::offset_of!(csiphy_reg_t, delay)];
const _: [(); 12] = [(); core::mem::offset_of!(csiphy_reg_t, csiphy_param_type)];

// module-local | clang sizeof=216 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct data_rate_reg_info_t {
    pub this_setting_max_choice: u8, // offset=0
    pub this_setting_current_choice: u8, // offset=1
    _pad_0: [u8; 6],
    pub bandwidth: u64, // offset=8
    pub data_rate_reg_array_size: i64, // offset=16
    pub data_rate_reg_array: [[*mut csiphy_reg_t; 3]; 8], // offset=24
}
unsafe impl Sync for data_rate_reg_info_t {}
const _: [(); 216] = [(); core::mem::size_of::<data_rate_reg_info_t>()];
const _: [(); 8] = [(); core::mem::align_of::<data_rate_reg_info_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(data_rate_reg_info_t, this_setting_max_choice)];
const _: [(); 1] = [(); core::mem::offset_of!(data_rate_reg_info_t, this_setting_current_choice)];
const _: [(); 8] = [(); core::mem::offset_of!(data_rate_reg_info_t, bandwidth)];
const _: [(); 16] = [(); core::mem::offset_of!(data_rate_reg_info_t, data_rate_reg_array_size)];
const _: [(); 24] = [(); core::mem::offset_of!(data_rate_reg_info_t, data_rate_reg_array)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct data_rate_settings_t {
    pub num_data_rate_settings: i64, // offset=0
    pub data_rate_settings: *mut data_rate_reg_info_t, // offset=8
}
unsafe impl Sync for data_rate_settings_t {}
const _: [(); 16] = [(); core::mem::size_of::<data_rate_settings_t>()];
const _: [(); 8] = [(); core::mem::align_of::<data_rate_settings_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(data_rate_settings_t, num_data_rate_settings)];
const _: [(); 8] = [(); core::mem::offset_of!(data_rate_settings_t, data_rate_settings)];

// kernel-abi | clang sizeof=192 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct dentry {
    _pad_0: [u8; 192],
}
unsafe impl Sync for dentry {}
const _: [(); 192] = [(); core::mem::size_of::<dentry>()];
const _: [(); 8] = [(); core::mem::align_of::<dentry>()];

// kernel-abi | clang sizeof=824 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device {
    _pad_0: [u8; 64],
    pub parent: *mut device, // offset=64
    _pad_1: [u8; 48],
    pub driver_data: *mut core::ffi::c_void, // offset=120
    _pad_2: [u8; 584],
    pub of_node: *mut device_node, // offset=712
    _pad_3: [u8; 104],
}
unsafe impl Sync for device {}
const _: [(); 824] = [(); core::mem::size_of::<device>()];
const _: [(); 8] = [(); core::mem::align_of::<device>()];
const _: [(); 64] = [(); core::mem::offset_of!(device, parent)];
const _: [(); 120] = [(); core::mem::offset_of!(device, driver_data)];
const _: [(); 712] = [(); core::mem::offset_of!(device, of_node)];

// kernel-abi | clang sizeof=152 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device_driver {
    pub name: *const u8, // offset=0
    _pad_0: [u8; 8],
    pub owner: *mut module, // offset=16
    _pad_1: [u8; 8],
    pub suppress_bind_attrs: bool, // offset=32
    _pad_2: [u8; 7],
    pub of_match_table: *const of_device_id, // offset=40
    _pad_3: [u8; 104],
}
unsafe impl Sync for device_driver {}
const _: [(); 152] = [(); core::mem::size_of::<device_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<device_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(device_driver, name)];
const _: [(); 16] = [(); core::mem::offset_of!(device_driver, owner)];
const _: [(); 32] = [(); core::mem::offset_of!(device_driver, suppress_bind_attrs)];
const _: [(); 40] = [(); core::mem::offset_of!(device_driver, of_match_table)];

// kernel-abi | clang sizeof=208 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device_node {
    _pad_0: [u8; 16],
    pub full_name: *const u8, // offset=16
    _pad_1: [u8; 176],
    pub data: *mut core::ffi::c_void, // offset=200
}
unsafe impl Sync for device_node {}
const _: [(); 208] = [(); core::mem::size_of::<device_node>()];
const _: [(); 8] = [(); core::mem::align_of::<device_node>()];
const _: [(); 16] = [(); core::mem::offset_of!(device_node, full_name)];
const _: [(); 200] = [(); core::mem::offset_of!(device_node, data)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dt_config_args {
    pub vc_slot: u32, // offset=0
    pub dt_slot: u32, // offset=4
    pub stream: *mut tpg_stream_config_t, // offset=8
}
unsafe impl Sync for dt_config_args {}
const _: [(); 16] = [(); core::mem::size_of::<dt_config_args>()];
const _: [(); 8] = [(); core::mem::align_of::<dt_config_args>()];
const _: [(); 0] = [(); core::mem::offset_of!(dt_config_args, vc_slot)];
const _: [(); 4] = [(); core::mem::offset_of!(dt_config_args, dt_slot)];
const _: [(); 8] = [(); core::mem::offset_of!(dt_config_args, stream)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dt_config_args_v3 {
    pub vc_slot: u32, // offset=0
    pub dt_slot: u32, // offset=4
    pub stream: *mut tpg_stream_config_v3_t, // offset=8
}
unsafe impl Sync for dt_config_args_v3 {}
const _: [(); 16] = [(); core::mem::size_of::<dt_config_args_v3>()];
const _: [(); 8] = [(); core::mem::align_of::<dt_config_args_v3>()];
const _: [(); 0] = [(); core::mem::offset_of!(dt_config_args_v3, vc_slot)];
const _: [(); 4] = [(); core::mem::offset_of!(dt_config_args_v3, dt_slot)];
const _: [(); 8] = [(); core::mem::offset_of!(dt_config_args_v3, stream)];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct eebin_info {
    pub start_address: u32, // offset=0
    pub size: u32, // offset=4
    pub is_valid: u32, // offset=8
}
unsafe impl Sync for eebin_info {}
const _: [(); 12] = [(); core::mem::size_of::<eebin_info>()];
const _: [(); 4] = [(); core::mem::align_of::<eebin_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(eebin_info, start_address)];
const _: [(); 4] = [(); core::mem::offset_of!(eebin_info, size)];
const _: [(); 8] = [(); core::mem::offset_of!(eebin_info, is_valid)];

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
    pub owner: *mut module, // offset=0
    _pad_0: [u8; 8],
    pub llseek: Option<unsafe extern "C" fn(*mut file, i64, i32) -> i64>, // offset=16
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
const _: [(); 16] = [(); core::mem::offset_of!(file_operations, llseek)];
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

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct flash_led_param {
    pub on_time_ms: u64, // offset=0
    pub off_time_ms: u64, // offset=8
}
unsafe impl Sync for flash_led_param {}
const _: [(); 16] = [(); core::mem::size_of::<flash_led_param>()];
const _: [(); 8] = [(); core::mem::align_of::<flash_led_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(flash_led_param, on_time_ms)];
const _: [(); 8] = [(); core::mem::offset_of!(flash_led_param, off_time_ms)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct flash_ois_function {
    pub flag: u8, // offset=0
    _pad_0: [u8; 7],
    pub mi_ois_pkt_download: Option<unsafe extern "C" fn(*mut cam_ois_ctrl_t) -> i32>, // offset=8
}
unsafe impl Sync for flash_ois_function {}
const _: [(); 16] = [(); core::mem::size_of::<flash_ois_function>()];
const _: [(); 8] = [(); core::mem::align_of::<flash_ois_function>()];
const _: [(); 0] = [(); core::mem::offset_of!(flash_ois_function, flag)];
const _: [(); 8] = [(); core::mem::offset_of!(flash_ois_function, mi_ois_pkt_download)];

// module-local | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fw_store_info {
    pub fw_count: i32, // offset=0
    _pad_0: [u8; 4],
    pub fw_name: [*mut u8; 4], // offset=8
    pub fw: [*mut firmware; 4], // offset=40
}
unsafe impl Sync for fw_store_info {}
const _: [(); 72] = [(); core::mem::size_of::<fw_store_info>()];
const _: [(); 8] = [(); core::mem::align_of::<fw_store_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(fw_store_info, fw_count)];
const _: [(); 8] = [(); core::mem::offset_of!(fw_store_info, fw_name)];
const _: [(); 40] = [(); core::mem::offset_of!(fw_store_info, fw)];

// module-local | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct g_csiphy_data {
    pub base_address: *mut core::ffi::c_void, // offset=0
    pub is_3phase: u8, // offset=8
    _pad_0: [u8; 3],
    pub cpas_handle: u32, // offset=12
    pub is_configured_for_main: bool, // offset=16
    _pad_1: [u8; 7],
    pub data_rate_aux_mask: u64, // offset=24
    pub computed_cdr_value: u32, // offset=32
    pub aon_cam_id: u32, // offset=36
    pub aon_sel_param: *mut cam_csiphy_aon_sel_params_t, // offset=40
    pub qmargin_data: *mut csiphy_qmargin_sweep_data, // offset=48
}
unsafe impl Sync for g_csiphy_data {}
const _: [(); 56] = [(); core::mem::size_of::<g_csiphy_data>()];
const _: [(); 8] = [(); core::mem::align_of::<g_csiphy_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(g_csiphy_data, base_address)];
const _: [(); 8] = [(); core::mem::offset_of!(g_csiphy_data, is_3phase)];
const _: [(); 12] = [(); core::mem::offset_of!(g_csiphy_data, cpas_handle)];
const _: [(); 16] = [(); core::mem::offset_of!(g_csiphy_data, is_configured_for_main)];
const _: [(); 24] = [(); core::mem::offset_of!(g_csiphy_data, data_rate_aux_mask)];
const _: [(); 32] = [(); core::mem::offset_of!(g_csiphy_data, computed_cdr_value)];
const _: [(); 36] = [(); core::mem::offset_of!(g_csiphy_data, aon_cam_id)];
const _: [(); 40] = [(); core::mem::offset_of!(g_csiphy_data, aon_sel_param)];
const _: [(); 48] = [(); core::mem::offset_of!(g_csiphy_data, qmargin_data)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct global_config_args {
    pub num_vcs: u32, // offset=0
    _pad_0: [u8; 4],
    pub globalconfig: *mut tpg_global_config_t, // offset=8
}
unsafe impl Sync for global_config_args {}
const _: [(); 16] = [(); core::mem::size_of::<global_config_args>()];
const _: [(); 8] = [(); core::mem::align_of::<global_config_args>()];
const _: [(); 0] = [(); core::mem::offset_of!(global_config_args, num_vcs)];
const _: [(); 8] = [(); core::mem::offset_of!(global_config_args, globalconfig)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gpio {
    pub gpio: u32, // offset=0
    _pad_0: [u8; 4],
    pub flags: u64, // offset=8
    pub label: *const u8, // offset=16
}
unsafe impl Sync for gpio {}
const _: [(); 24] = [(); core::mem::size_of::<gpio>()];
const _: [(); 8] = [(); core::mem::align_of::<gpio>()];
const _: [(); 0] = [(); core::mem::offset_of!(gpio, gpio)];
const _: [(); 8] = [(); core::mem::offset_of!(gpio, flags)];
const _: [(); 16] = [(); core::mem::offset_of!(gpio, label)];

// kernel-abi | clang sizeof=1128 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct i2c_adapter {
    _pad_0: [u8; 112],
    pub dev: device, // offset=112
    _pad_1: [u8; 192],
}
unsafe impl Sync for i2c_adapter {}
const _: [(); 1128] = [(); core::mem::size_of::<i2c_adapter>()];
const _: [(); 8] = [(); core::mem::align_of::<i2c_adapter>()];
const _: [(); 112] = [(); core::mem::offset_of!(i2c_adapter, dev)];

// kernel-abi | clang sizeof=896 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct i2c_client {
    _pad_0: [u8; 2],
    pub addr: u16, // offset=2
    pub name: [u8; 20], // offset=4
    pub adapter: *mut i2c_adapter, // offset=24
    pub dev: device, // offset=32
    _pad_1: [u8; 40],
}
unsafe impl Sync for i2c_client {}
const _: [(); 896] = [(); core::mem::size_of::<i2c_client>()];
const _: [(); 8] = [(); core::mem::align_of::<i2c_client>()];
const _: [(); 2] = [(); core::mem::offset_of!(i2c_client, addr)];
const _: [(); 4] = [(); core::mem::offset_of!(i2c_client, name)];
const _: [(); 24] = [(); core::mem::offset_of!(i2c_client, adapter)];
const _: [(); 32] = [(); core::mem::offset_of!(i2c_client, dev)];

// module-local | clang sizeof=416 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct i2c_data_settings {
    pub init_settings: i2c_settings_array, // offset=0
    pub config_settings: i2c_settings_array, // offset=48
    pub streamon_settings: i2c_settings_array, // offset=96
    pub streamoff_settings: i2c_settings_array, // offset=144
    pub read_settings: i2c_settings_array, // offset=192
    pub per_frame: *mut i2c_settings_array, // offset=240
    pub deferred_frame_update: *mut i2c_settings_array, // offset=248
    pub frame_skip: *mut i2c_settings_array, // offset=256
    pub bubble_update: *mut i2c_settings_array, // offset=264
    pub reg_bank_unlock_settings: i2c_settings_array, // offset=272
    pub reg_bank_lock_settings: i2c_settings_array, // offset=320
    pub parklens_settings: i2c_settings_array, // offset=368
}
unsafe impl Sync for i2c_data_settings {}
const _: [(); 416] = [(); core::mem::size_of::<i2c_data_settings>()];
const _: [(); 8] = [(); core::mem::align_of::<i2c_data_settings>()];
const _: [(); 0] = [(); core::mem::offset_of!(i2c_data_settings, init_settings)];
const _: [(); 48] = [(); core::mem::offset_of!(i2c_data_settings, config_settings)];
const _: [(); 96] = [(); core::mem::offset_of!(i2c_data_settings, streamon_settings)];
const _: [(); 144] = [(); core::mem::offset_of!(i2c_data_settings, streamoff_settings)];
const _: [(); 192] = [(); core::mem::offset_of!(i2c_data_settings, read_settings)];
const _: [(); 240] = [(); core::mem::offset_of!(i2c_data_settings, per_frame)];
const _: [(); 248] = [(); core::mem::offset_of!(i2c_data_settings, deferred_frame_update)];
const _: [(); 256] = [(); core::mem::offset_of!(i2c_data_settings, frame_skip)];
const _: [(); 264] = [(); core::mem::offset_of!(i2c_data_settings, bubble_update)];
const _: [(); 272] = [(); core::mem::offset_of!(i2c_data_settings, reg_bank_unlock_settings)];
const _: [(); 320] = [(); core::mem::offset_of!(i2c_data_settings, reg_bank_lock_settings)];
const _: [(); 368] = [(); core::mem::offset_of!(i2c_data_settings, parklens_settings)];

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

// kernel-abi | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct i2c_random_wr_payload {
    pub reg_addr: u32, // offset=0
    pub reg_data: u32, // offset=4
}
unsafe impl Sync for i2c_random_wr_payload {}
const _: [(); 8] = [(); core::mem::size_of::<i2c_random_wr_payload>()];
const _: [(); 1] = [(); core::mem::align_of::<i2c_random_wr_payload>()];
const _: [(); 0] = [(); core::mem::offset_of!(i2c_random_wr_payload, reg_addr)];
const _: [(); 4] = [(); core::mem::offset_of!(i2c_random_wr_payload, reg_data)];

// kernel-abi | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct i2c_rdwr_header {
    pub count: u32, // offset=0
    pub op_code: u8, // offset=4
    _pad_0: [u8; 1],
    pub data_type: u8, // offset=6
    pub addr_type: u8, // offset=7
}
unsafe impl Sync for i2c_rdwr_header {}
const _: [(); 8] = [(); core::mem::size_of::<i2c_rdwr_header>()];
const _: [(); 1] = [(); core::mem::align_of::<i2c_rdwr_header>()];
const _: [(); 0] = [(); core::mem::offset_of!(i2c_rdwr_header, count)];
const _: [(); 4] = [(); core::mem::offset_of!(i2c_rdwr_header, op_code)];
const _: [(); 6] = [(); core::mem::offset_of!(i2c_rdwr_header, data_type)];
const _: [(); 7] = [(); core::mem::offset_of!(i2c_rdwr_header, addr_type)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct i2c_settings_array {
    pub list_head: list_head, // offset=0
    pub is_settings_valid: i32, // offset=16
    _pad_0: [u8; 4],
    pub request_id: i64, // offset=24
    pub applied_timestamp: timespec64, // offset=32
}
unsafe impl Sync for i2c_settings_array {}
const _: [(); 48] = [(); core::mem::size_of::<i2c_settings_array>()];
const _: [(); 8] = [(); core::mem::align_of::<i2c_settings_array>()];
const _: [(); 0] = [(); core::mem::offset_of!(i2c_settings_array, list_head)];
const _: [(); 16] = [(); core::mem::offset_of!(i2c_settings_array, is_settings_valid)];
const _: [(); 24] = [(); core::mem::offset_of!(i2c_settings_array, request_id)];
const _: [(); 32] = [(); core::mem::offset_of!(i2c_settings_array, applied_timestamp)];

// kernel-abi | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct i2c_settings_list {
    pub i2c_settings: cam_sensor_i2c_reg_setting, // offset=0
    pub seq_settings: cam_sensor_i2c_seq_reg, // offset=40
    pub op_code: u32, // offset=64
    _pad_0: [u8; 4],
    pub list: list_head, // offset=72
}
unsafe impl Sync for i2c_settings_list {}
const _: [(); 88] = [(); core::mem::size_of::<i2c_settings_list>()];
const _: [(); 8] = [(); core::mem::align_of::<i2c_settings_list>()];
const _: [(); 0] = [(); core::mem::offset_of!(i2c_settings_list, i2c_settings)];
const _: [(); 40] = [(); core::mem::offset_of!(i2c_settings_list, seq_settings)];
const _: [(); 64] = [(); core::mem::offset_of!(i2c_settings_list, op_code)];
const _: [(); 72] = [(); core::mem::offset_of!(i2c_settings_list, list)];

// kernel-abi | clang sizeof=856 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct i3c_device {
    pub dev: device, // offset=0
    _pad_0: [u8; 32],
}
unsafe impl Sync for i3c_device {}
const _: [(); 856] = [(); core::mem::size_of::<i3c_device>()];
const _: [(); 8] = [(); core::mem::align_of::<i3c_device>()];
const _: [(); 0] = [(); core::mem::offset_of!(i3c_device, dev)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct i3c_device_id {
    pub match_flags: u8, // offset=0
    _pad_0: [u8; 1],
    pub manuf_id: u16, // offset=2
    pub part_id: u16, // offset=4
    _pad_1: [u8; 2],
    pub data: *const core::ffi::c_void, // offset=8
}
unsafe impl Sync for i3c_device_id {}
const _: [(); 16] = [(); core::mem::size_of::<i3c_device_id>()];
const _: [(); 8] = [(); core::mem::align_of::<i3c_device_id>()];
const _: [(); 0] = [(); core::mem::offset_of!(i3c_device_id, match_flags)];
const _: [(); 2] = [(); core::mem::offset_of!(i3c_device_id, manuf_id)];
const _: [(); 4] = [(); core::mem::offset_of!(i3c_device_id, part_id)];
const _: [(); 8] = [(); core::mem::offset_of!(i3c_device_id, data)];

// kernel-abi | clang sizeof=176 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct i3c_driver {
    pub driver: device_driver, // offset=0
    pub probe: Option<unsafe extern "C" fn(*mut i3c_device) -> i32>, // offset=152
    pub remove: Option<unsafe extern "C" fn(*mut i3c_device)>, // offset=160
    pub id_table: *const i3c_device_id, // offset=168
}
unsafe impl Sync for i3c_driver {}
const _: [(); 176] = [(); core::mem::size_of::<i3c_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<i3c_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(i3c_driver, driver)];
const _: [(); 152] = [(); core::mem::offset_of!(i3c_driver, probe)];
const _: [(); 160] = [(); core::mem::offset_of!(i3c_driver, remove)];
const _: [(); 168] = [(); core::mem::offset_of!(i3c_driver, id_table)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct i3c_xfer {
    pub rnw: u8, // offset=0
    _pad_0: [u8; 1],
    pub len: u16, // offset=2
    _pad_1: [u8; 4],
    pub data: __anon_rec_37a162f651ba, // offset=8
    _pad_2: [u8; 8],
}
unsafe impl Sync for i3c_xfer {}
const _: [(); 24] = [(); core::mem::size_of::<i3c_xfer>()];
const _: [(); 8] = [(); core::mem::align_of::<i3c_xfer>()];
const _: [(); 0] = [(); core::mem::offset_of!(i3c_xfer, rnw)];
const _: [(); 2] = [(); core::mem::offset_of!(i3c_xfer, len)];
const _: [(); 8] = [(); core::mem::offset_of!(i3c_xfer, data)];

// kernel-abi | clang sizeof=560 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct inode {
    _pad_0: [u8; 560],
}
unsafe impl Sync for inode {}
const _: [(); 560] = [(); core::mem::size_of::<inode>()];
const _: [(); 8] = [(); core::mem::align_of::<inode>()];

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
    pub const unsafe fn __fld_ptr_arr(this: *mut Self) -> *mut *const kparam_array {
        (this as *mut u8).add(32) as *mut *const kparam_array
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_arr(this: *const Self) -> *const kparam_array {
        core::ptr::read_unaligned((this as *const u8).add(32) as *const *const kparam_array)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_arr(this: *mut Self, __val: *const kparam_array) {
        core::ptr::write_unaligned((this as *mut u8).add(32) as *mut *const kparam_array, __val);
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
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kernel_param_ops {
    _pad_0: [u8; 8],
    pub set: Option<unsafe extern "C" fn(*const u8, *const kernel_param) -> i32>, // offset=8
    pub get: Option<unsafe extern "C" fn(*mut u8, *const kernel_param) -> i32>, // offset=16
    _pad_1: [u8; 8],
}
unsafe impl Sync for kernel_param_ops {}
const _: [(); 32] = [(); core::mem::size_of::<kernel_param_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<kernel_param_ops>()];
const _: [(); 8] = [(); core::mem::offset_of!(kernel_param_ops, set)];
const _: [(); 16] = [(); core::mem::offset_of!(kernel_param_ops, get)];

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

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kobj_attribute {
    pub attr: attribute, // offset=0
    pub show: Option<unsafe extern "C" fn(*mut kobject, *mut kobj_attribute, *mut u8) -> i64>, // offset=16
    pub store: Option<unsafe extern "C" fn(*mut kobject, *mut kobj_attribute, *const u8, u64) -> i64>, // offset=24
}
unsafe impl Sync for kobj_attribute {}
const _: [(); 32] = [(); core::mem::size_of::<kobj_attribute>()];
const _: [(); 8] = [(); core::mem::align_of::<kobj_attribute>()];
const _: [(); 0] = [(); core::mem::offset_of!(kobj_attribute, attr)];
const _: [(); 16] = [(); core::mem::offset_of!(kobj_attribute, show)];
const _: [(); 24] = [(); core::mem::offset_of!(kobj_attribute, store)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kobj_type {
    pub release: Option<unsafe extern "C" fn(*mut kobject)>, // offset=0
    pub sysfs_ops: *const sysfs_ops, // offset=8
    _pad_0: [u8; 32],
}
unsafe impl Sync for kobj_type {}
const _: [(); 48] = [(); core::mem::size_of::<kobj_type>()];
const _: [(); 8] = [(); core::mem::align_of::<kobj_type>()];
const _: [(); 0] = [(); core::mem::offset_of!(kobj_type, release)];
const _: [(); 8] = [(); core::mem::offset_of!(kobj_type, sysfs_ops)];

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct kobject {
    _pad_0: [u8; 64],
}
unsafe impl Sync for kobject {}
const _: [(); 64] = [(); core::mem::size_of::<kobject>()];
const _: [(); 8] = [(); core::mem::align_of::<kobject>()];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kparam_array {
    pub max: u32, // offset=0
    pub elemsize: u32, // offset=4
    pub num: *mut u32, // offset=8
    pub ops: *const kernel_param_ops, // offset=16
    pub elem: *mut core::ffi::c_void, // offset=24
}
unsafe impl Sync for kparam_array {}
const _: [(); 32] = [(); core::mem::size_of::<kparam_array>()];
const _: [(); 8] = [(); core::mem::align_of::<kparam_array>()];
const _: [(); 0] = [(); core::mem::offset_of!(kparam_array, max)];
const _: [(); 4] = [(); core::mem::offset_of!(kparam_array, elemsize)];
const _: [(); 8] = [(); core::mem::offset_of!(kparam_array, num)];
const _: [(); 16] = [(); core::mem::offset_of!(kparam_array, ops)];
const _: [(); 24] = [(); core::mem::offset_of!(kparam_array, elem)];

// kernel-abi | clang sizeof=96 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct led_trigger {
    _pad_0: [u8; 96],
}
unsafe impl Sync for led_trigger {}
const _: [(); 96] = [(); core::mem::size_of::<led_trigger>()];
const _: [(); 8] = [(); core::mem::align_of::<led_trigger>()];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct list_head {
    pub next: *mut list_head, // offset=0
    _pad_0: [u8; 8],
}
unsafe impl Sync for list_head {}
const _: [(); 16] = [(); core::mem::size_of::<list_head>()];
const _: [(); 8] = [(); core::mem::align_of::<list_head>()];
const _: [(); 0] = [(); core::mem::offset_of!(list_head, next)];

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

// module-local | clang sizeof=46 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_camera_gpio_num_info {
    pub gpio_num: [u16; 15], // offset=0
    pub valid: [u8; 15], // offset=30
    _pad_0: [u8; 1],
}
unsafe impl Sync for msm_camera_gpio_num_info {}
const _: [(); 46] = [(); core::mem::size_of::<msm_camera_gpio_num_info>()];
const _: [(); 2] = [(); core::mem::align_of::<msm_camera_gpio_num_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_camera_gpio_num_info, gpio_num)];
const _: [(); 30] = [(); core::mem::offset_of!(msm_camera_gpio_num_info, valid)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_pinctrl_info {
    pub pinctrl: *mut pinctrl, // offset=0
    pub gpio_state_active: *mut pinctrl_state, // offset=8
    pub gpio_state_suspend: *mut pinctrl_state, // offset=16
    pub use_pinctrl: bool, // offset=24
    _pad_0: [u8; 7],
}
unsafe impl Sync for msm_pinctrl_info {}
const _: [(); 32] = [(); core::mem::size_of::<msm_pinctrl_info>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_pinctrl_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_pinctrl_info, pinctrl)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_pinctrl_info, gpio_state_active)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_pinctrl_info, gpio_state_suspend)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_pinctrl_info, use_pinctrl)];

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

// module-local | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ois_firmware_info {
    pub name: [u8; 64], // offset=0
    pub fw_version: u64, // offset=64
    pub is_valid: bool, // offset=72
    _pad_0: [u8; 7],
}
unsafe impl Sync for ois_firmware_info {}
const _: [(); 80] = [(); core::mem::size_of::<ois_firmware_info>()];
const _: [(); 8] = [(); core::mem::align_of::<ois_firmware_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(ois_firmware_info, name)];
const _: [(); 64] = [(); core::mem::offset_of!(ois_firmware_info, fw_version)];
const _: [(); 72] = [(); core::mem::offset_of!(ois_firmware_info, is_valid)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct parklens_event {
    pub complete: completion, // offset=0
    pub cookie: u32, // offset=32
    pub done: bool, // offset=36
    pub force_set: bool, // offset=37
    _pad_0: [u8; 2],
}
unsafe impl Sync for parklens_event {}
const _: [(); 40] = [(); core::mem::size_of::<parklens_event>()];
const _: [(); 8] = [(); core::mem::align_of::<parklens_event>()];
const _: [(); 0] = [(); core::mem::offset_of!(parklens_event, complete)];
const _: [(); 32] = [(); core::mem::offset_of!(parklens_event, cookie)];
const _: [(); 36] = [(); core::mem::offset_of!(parklens_event, done)];
const _: [(); 37] = [(); core::mem::offset_of!(parklens_event, force_set)];

// module-local | clang sizeof=200 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct parklens_wake_lock {
    pub lock: wakeup_source, // offset=0
    pub r#priv: *mut wakeup_source, // offset=192
}
unsafe impl Sync for parklens_wake_lock {}
const _: [(); 200] = [(); core::mem::size_of::<parklens_wake_lock>()];
const _: [(); 8] = [(); core::mem::align_of::<parklens_wake_lock>()];
const _: [(); 0] = [(); core::mem::offset_of!(parklens_wake_lock, lock)];
const _: [(); 192] = [(); core::mem::offset_of!(parklens_wake_lock, r#priv)];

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
    pub name: *const u8, // offset=0
    pub id: i32, // offset=8
    _pad_0: [u8; 4],
    pub dev: device, // offset=16
    _pad_1: [u8; 56],
}
unsafe impl Sync for platform_device {}
const _: [(); 896] = [(); core::mem::size_of::<platform_device>()];
const _: [(); 8] = [(); core::mem::align_of::<platform_device>()];
const _: [(); 0] = [(); core::mem::offset_of!(platform_device, name)];
const _: [(); 8] = [(); core::mem::offset_of!(platform_device, id)];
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

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct ratelimit_state {
    pub lock: raw_spinlock, // offset=0
    pub interval: i32, // offset=4
    pub burst: i32, // offset=8
    _pad_0: [u8; 8],
    pub flags: u32, // offset=20
    _pad_1: [u8; 8],
}
unsafe impl Sync for ratelimit_state {}
const _: [(); 32] = [(); core::mem::size_of::<ratelimit_state>()];
const _: [(); 8] = [(); core::mem::align_of::<ratelimit_state>()];
const _: [(); 0] = [(); core::mem::offset_of!(ratelimit_state, lock)];
const _: [(); 4] = [(); core::mem::offset_of!(ratelimit_state, interval)];
const _: [(); 8] = [(); core::mem::offset_of!(ratelimit_state, burst)];
const _: [(); 20] = [(); core::mem::offset_of!(ratelimit_state, flags)];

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
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct resource {
    _pad_0: [u8; 64],
}
unsafe impl Sync for resource {}
const _: [(); 64] = [(); core::mem::size_of::<resource>()];
const _: [(); 8] = [(); core::mem::align_of::<resource>()];

// module-local | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sensor_intf_params {
    pub device_hdl: i32, // offset=0
    pub session_hdl: i32, // offset=4
    pub link_hdl: i32, // offset=8
    _pad_0: [u8; 4],
    pub ops: cam_req_mgr_kmd_ops, // offset=16
    pub crm_cb: *mut cam_req_mgr_crm_cb, // offset=72
}
unsafe impl Sync for sensor_intf_params {}
const _: [(); 80] = [(); core::mem::size_of::<sensor_intf_params>()];
const _: [(); 8] = [(); core::mem::align_of::<sensor_intf_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(sensor_intf_params, device_hdl)];
const _: [(); 4] = [(); core::mem::offset_of!(sensor_intf_params, session_hdl)];
const _: [(); 8] = [(); core::mem::offset_of!(sensor_intf_params, link_hdl)];
const _: [(); 16] = [(); core::mem::offset_of!(sensor_intf_params, ops)];
const _: [(); 72] = [(); core::mem::offset_of!(sensor_intf_params, crm_cb)];

// kernel-abi | clang sizeof=1008 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spi_device {
    pub dev: device, // offset=0
    _pad_0: [u8; 8],
    pub max_speed_hz: u32, // offset=832
    pub bits_per_word: u8, // offset=836
    _pad_1: [u8; 3],
    pub mode: u32, // offset=840
    pub irq: i32, // offset=844
    _pad_2: [u8; 16],
    pub modalias: [u8; 32], // offset=864
    _pad_3: [u8; 28],
    pub chip_select: [u8; 4], // offset=924
    _pad_4: [u8; 80],
}
unsafe impl Sync for spi_device {}
const _: [(); 1008] = [(); core::mem::size_of::<spi_device>()];
const _: [(); 8] = [(); core::mem::align_of::<spi_device>()];
const _: [(); 0] = [(); core::mem::offset_of!(spi_device, dev)];
const _: [(); 832] = [(); core::mem::offset_of!(spi_device, max_speed_hz)];
const _: [(); 836] = [(); core::mem::offset_of!(spi_device, bits_per_word)];
const _: [(); 840] = [(); core::mem::offset_of!(spi_device, mode)];
const _: [(); 844] = [(); core::mem::offset_of!(spi_device, irq)];
const _: [(); 864] = [(); core::mem::offset_of!(spi_device, modalias)];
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
    _pad_0: [u8; 116],
}
unsafe impl Sync for spi_transfer {}
const _: [(); 136] = [(); core::mem::size_of::<spi_transfer>()];
const _: [(); 8] = [(); core::mem::align_of::<spi_transfer>()];
const _: [(); 0] = [(); core::mem::offset_of!(spi_transfer, tx_buf)];
const _: [(); 8] = [(); core::mem::offset_of!(spi_transfer, rx_buf)];
const _: [(); 16] = [(); core::mem::offset_of!(spi_transfer, len)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct spinlock {
    _pad_0: [u8; 4],
}
unsafe impl Sync for spinlock {}
const _: [(); 4] = [(); core::mem::size_of::<spinlock>()];
const _: [(); 4] = [(); core::mem::align_of::<spinlock>()];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct stream_dimension {
    _pad_0: [u8; 8],
    pub width: u32, // offset=8
    pub height: u32, // offset=12
}
unsafe impl Sync for stream_dimension {}
const _: [(); 16] = [(); core::mem::size_of::<stream_dimension>()];
const _: [(); 4] = [(); core::mem::align_of::<stream_dimension>()];
const _: [(); 8] = [(); core::mem::offset_of!(stream_dimension, width)];
const _: [(); 12] = [(); core::mem::offset_of!(stream_dimension, height)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sysfs_ops {
    pub show: Option<unsafe extern "C" fn(*mut kobject, *mut attribute, *mut u8) -> i64>, // offset=0
    pub store: Option<unsafe extern "C" fn(*mut kobject, *mut attribute, *const u8, u64) -> i64>, // offset=8
}
unsafe impl Sync for sysfs_ops {}
const _: [(); 16] = [(); core::mem::size_of::<sysfs_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<sysfs_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(sysfs_ops, show)];
const _: [(); 8] = [(); core::mem::offset_of!(sysfs_ops, store)];

// kernel-abi | clang sizeof=3968 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct task_struct {
    _pad_0: [u8; 3968],
}
unsafe impl Sync for task_struct {}
const _: [(); 3968] = [(); core::mem::size_of::<task_struct>()];
const _: [(); 64] = [(); core::mem::align_of::<task_struct>()];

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

// kernel-abi | clang sizeof=1040 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct tpg_cfa_information_t {
    _pad_0: [u8; 4],
    pub pattern_width: u32, // offset=4
    pub pattern_height: u32, // offset=8
    _pad_1: [u8; 4],
    pub pixel_coordinate: [tpg_pixel_coordinate_t; 64], // offset=16
}
unsafe impl Sync for tpg_cfa_information_t {}
const _: [(); 1040] = [(); core::mem::size_of::<tpg_cfa_information_t>()];
const _: [(); 1] = [(); core::mem::align_of::<tpg_cfa_information_t>()];
const _: [(); 4] = [(); core::mem::offset_of!(tpg_cfa_information_t, pattern_width)];
const _: [(); 8] = [(); core::mem::offset_of!(tpg_cfa_information_t, pattern_height)];
const _: [(); 16] = [(); core::mem::offset_of!(tpg_cfa_information_t, pixel_coordinate)];

// kernel-abi | clang sizeof=70 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct tpg_global_config_t {
    _pad_0: [u8; 16],
    pub phy_type: u32, // offset=16
    pub lane_count: u8, // offset=20
    pub interleaving_format: u32, // offset=21
    _pad_1: [u8; 17],
    pub skip_pattern: u32, // offset=42
    _pad_2: [u8; 24],
}
unsafe impl Sync for tpg_global_config_t {}
const _: [(); 70] = [(); core::mem::size_of::<tpg_global_config_t>()];
const _: [(); 1] = [(); core::mem::align_of::<tpg_global_config_t>()];
const _: [(); 16] = [(); core::mem::offset_of!(tpg_global_config_t, phy_type)];
const _: [(); 20] = [(); core::mem::offset_of!(tpg_global_config_t, lane_count)];
const _: [(); 21] = [(); core::mem::offset_of!(tpg_global_config_t, interleaving_format)];
const _: [(); 42] = [(); core::mem::offset_of!(tpg_global_config_t, skip_pattern)];

// kernel-abi | clang sizeof=240 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct tpg_hw {
    pub hw_idx: u32, // offset=0
    pub stream_version: u32, // offset=4
    pub state: u32, // offset=8
    _pad_0: [u8; 20],
    pub hw_info: *mut tpg_hw_info, // offset=32
    pub soc_info: *mut cam_hw_soc_info, // offset=40
    _pad_1: [u8; 24],
    pub hw_state_lock: spinlock, // offset=72
    _pad_2: [u8; 4],
    pub complete_rup: completion, // offset=80
    _pad_3: [u8; 112],
    pub settings_update: u32, // offset=224
    _pad_4: [u8; 12],
}
unsafe impl Sync for tpg_hw {}
const _: [(); 240] = [(); core::mem::size_of::<tpg_hw>()];
const _: [(); 8] = [(); core::mem::align_of::<tpg_hw>()];
const _: [(); 0] = [(); core::mem::offset_of!(tpg_hw, hw_idx)];
const _: [(); 4] = [(); core::mem::offset_of!(tpg_hw, stream_version)];
const _: [(); 8] = [(); core::mem::offset_of!(tpg_hw, state)];
const _: [(); 32] = [(); core::mem::offset_of!(tpg_hw, hw_info)];
const _: [(); 40] = [(); core::mem::offset_of!(tpg_hw, soc_info)];
const _: [(); 72] = [(); core::mem::offset_of!(tpg_hw, hw_state_lock)];
const _: [(); 80] = [(); core::mem::offset_of!(tpg_hw, complete_rup)];
const _: [(); 224] = [(); core::mem::offset_of!(tpg_hw, settings_update)];

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct tpg_hw_info {
    _pad_0: [u8; 24],
    pub hw_data: *mut core::ffi::c_void, // offset=24
    _pad_1: [u8; 8],
    pub xcfa_debug: i32, // offset=40
    pub shdr_overlap: i32, // offset=44
    pub shdr_offset_num_batch: i32, // offset=48
    pub shdr_line_offset0: i32, // offset=52
    pub shdr_line_offset1: i32, // offset=56
    _pad_2: [u8; 4],
}
unsafe impl Sync for tpg_hw_info {}
const _: [(); 64] = [(); core::mem::size_of::<tpg_hw_info>()];
const _: [(); 8] = [(); core::mem::align_of::<tpg_hw_info>()];
const _: [(); 24] = [(); core::mem::offset_of!(tpg_hw_info, hw_data)];
const _: [(); 40] = [(); core::mem::offset_of!(tpg_hw_info, xcfa_debug)];
const _: [(); 44] = [(); core::mem::offset_of!(tpg_hw_info, shdr_overlap)];
const _: [(); 48] = [(); core::mem::offset_of!(tpg_hw_info, shdr_offset_num_batch)];
const _: [(); 52] = [(); core::mem::offset_of!(tpg_hw_info, shdr_line_offset0)];
const _: [(); 56] = [(); core::mem::offset_of!(tpg_hw_info, shdr_line_offset1)];

// kernel-abi | clang sizeof=16 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct tpg_pixel_coordinate_t {
    _pad_0: [u8; 12],
    pub pixel_type: u32, // offset=12
}
unsafe impl Sync for tpg_pixel_coordinate_t {}
const _: [(); 16] = [(); core::mem::size_of::<tpg_pixel_coordinate_t>()];
const _: [(); 1] = [(); core::mem::align_of::<tpg_pixel_coordinate_t>()];
const _: [(); 12] = [(); core::mem::offset_of!(tpg_pixel_coordinate_t, pixel_type)];

// kernel-abi | clang sizeof=105 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct tpg_stream_config_t {
    _pad_0: [u8; 16],
    pub pattern_type: u32, // offset=16
    pub cb_mode: u32, // offset=20
    pub frame_count: u32, // offset=24
    _pad_1: [u8; 4],
    pub stream_dimension: stream_dimension, // offset=32
    pub pixel_depth: u8, // offset=48
    _pad_2: [u8; 4],
    pub output_format: u32, // offset=53
    pub hbi: u32, // offset=57
    pub vbi: u32, // offset=61
    pub vc: u16, // offset=65
    pub dt: u16, // offset=67
    pub skip_pattern: u32, // offset=69
    pub rotate_period: u32, // offset=73
    pub xcfa_debug: u32, // offset=77
    pub shdr_line_offset0: u32, // offset=81
    pub shdr_line_offset1: u32, // offset=85
    _pad_3: [u8; 16],
}
unsafe impl Sync for tpg_stream_config_t {}
const _: [(); 105] = [(); core::mem::size_of::<tpg_stream_config_t>()];
const _: [(); 1] = [(); core::mem::align_of::<tpg_stream_config_t>()];
const _: [(); 16] = [(); core::mem::offset_of!(tpg_stream_config_t, pattern_type)];
const _: [(); 20] = [(); core::mem::offset_of!(tpg_stream_config_t, cb_mode)];
const _: [(); 24] = [(); core::mem::offset_of!(tpg_stream_config_t, frame_count)];
const _: [(); 32] = [(); core::mem::offset_of!(tpg_stream_config_t, stream_dimension)];
const _: [(); 48] = [(); core::mem::offset_of!(tpg_stream_config_t, pixel_depth)];
const _: [(); 53] = [(); core::mem::offset_of!(tpg_stream_config_t, output_format)];
const _: [(); 57] = [(); core::mem::offset_of!(tpg_stream_config_t, hbi)];
const _: [(); 61] = [(); core::mem::offset_of!(tpg_stream_config_t, vbi)];
const _: [(); 65] = [(); core::mem::offset_of!(tpg_stream_config_t, vc)];
const _: [(); 67] = [(); core::mem::offset_of!(tpg_stream_config_t, dt)];
const _: [(); 69] = [(); core::mem::offset_of!(tpg_stream_config_t, skip_pattern)];
const _: [(); 73] = [(); core::mem::offset_of!(tpg_stream_config_t, rotate_period)];
const _: [(); 77] = [(); core::mem::offset_of!(tpg_stream_config_t, xcfa_debug)];
const _: [(); 81] = [(); core::mem::offset_of!(tpg_stream_config_t, shdr_line_offset0)];
const _: [(); 85] = [(); core::mem::offset_of!(tpg_stream_config_t, shdr_line_offset1)];

// kernel-abi | clang sizeof=1160 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct tpg_stream_config_v3_t {
    _pad_0: [u8; 16],
    pub pattern_type: u32, // offset=16
    pub cb_mode: u32, // offset=20
    pub frame_count: u32, // offset=24
    _pad_1: [u8; 4],
    pub stream_dimension: stream_dimension, // offset=32
    pub pixel_depth: u32, // offset=48
    _pad_2: [u8; 4],
    pub output_format: u32, // offset=56
    pub hbi: u32, // offset=60
    pub vbi: u32, // offset=64
    pub vc: u16, // offset=68
    pub dt: u16, // offset=70
    pub skip_pattern: u32, // offset=72
    pub rotate_period: u32, // offset=76
    _pad_3: [u8; 4],
    pub shdr_line_offset0: u32, // offset=84
    pub shdr_line_offset1: u32, // offset=88
    pub cfa_info_exist: u32, // offset=92
    pub cfa_info: tpg_cfa_information_t, // offset=96
    pub xcfa_type: u32, // offset=1136
    _pad_4: [u8; 20],
}
unsafe impl Sync for tpg_stream_config_v3_t {}
const _: [(); 1160] = [(); core::mem::size_of::<tpg_stream_config_v3_t>()];
const _: [(); 1] = [(); core::mem::align_of::<tpg_stream_config_v3_t>()];
const _: [(); 16] = [(); core::mem::offset_of!(tpg_stream_config_v3_t, pattern_type)];
const _: [(); 20] = [(); core::mem::offset_of!(tpg_stream_config_v3_t, cb_mode)];
const _: [(); 24] = [(); core::mem::offset_of!(tpg_stream_config_v3_t, frame_count)];
const _: [(); 32] = [(); core::mem::offset_of!(tpg_stream_config_v3_t, stream_dimension)];
const _: [(); 48] = [(); core::mem::offset_of!(tpg_stream_config_v3_t, pixel_depth)];
const _: [(); 56] = [(); core::mem::offset_of!(tpg_stream_config_v3_t, output_format)];
const _: [(); 60] = [(); core::mem::offset_of!(tpg_stream_config_v3_t, hbi)];
const _: [(); 64] = [(); core::mem::offset_of!(tpg_stream_config_v3_t, vbi)];
const _: [(); 68] = [(); core::mem::offset_of!(tpg_stream_config_v3_t, vc)];
const _: [(); 70] = [(); core::mem::offset_of!(tpg_stream_config_v3_t, dt)];
const _: [(); 72] = [(); core::mem::offset_of!(tpg_stream_config_v3_t, skip_pattern)];
const _: [(); 76] = [(); core::mem::offset_of!(tpg_stream_config_v3_t, rotate_period)];
const _: [(); 84] = [(); core::mem::offset_of!(tpg_stream_config_v3_t, shdr_line_offset0)];
const _: [(); 88] = [(); core::mem::offset_of!(tpg_stream_config_v3_t, shdr_line_offset1)];
const _: [(); 92] = [(); core::mem::offset_of!(tpg_stream_config_v3_t, cfa_info_exist)];
const _: [(); 96] = [(); core::mem::offset_of!(tpg_stream_config_v3_t, cfa_info)];
const _: [(); 1136] = [(); core::mem::offset_of!(tpg_stream_config_v3_t, xcfa_type)];

// kernel-abi | clang sizeof=384 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct v4l2_subdev {
    _pad_0: [u8; 384],
}
unsafe impl Sync for v4l2_subdev {}
const _: [(); 384] = [(); core::mem::size_of::<v4l2_subdev>()];
const _: [(); 8] = [(); core::mem::align_of::<v4l2_subdev>()];

// kernel-abi | clang sizeof=96 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct v4l2_subdev_core_ops {
    _pad_0: [u8; 56],
    pub ioctl: Option<unsafe extern "C" fn(*mut v4l2_subdev, u32, *mut core::ffi::c_void) -> i64>, // offset=56
    pub s_power: Option<unsafe extern "C" fn(*mut v4l2_subdev, i32) -> i32>, // offset=64
    _pad_1: [u8; 24],
}
unsafe impl Sync for v4l2_subdev_core_ops {}
const _: [(); 96] = [(); core::mem::size_of::<v4l2_subdev_core_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<v4l2_subdev_core_ops>()];
const _: [(); 56] = [(); core::mem::offset_of!(v4l2_subdev_core_ops, ioctl)];
const _: [(); 64] = [(); core::mem::offset_of!(v4l2_subdev_core_ops, s_power)];

// kernel-abi | clang sizeof=160 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct v4l2_subdev_fh {
    _pad_0: [u8; 160],
}
unsafe impl Sync for v4l2_subdev_fh {}
const _: [(); 160] = [(); core::mem::size_of::<v4l2_subdev_fh>()];
const _: [(); 8] = [(); core::mem::align_of::<v4l2_subdev_fh>()];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct v4l2_subdev_internal_ops {
    _pad_0: [u8; 32],
    pub close: Option<unsafe extern "C" fn(*mut v4l2_subdev, *mut v4l2_subdev_fh) -> i32>, // offset=32
    _pad_1: [u8; 8],
}
unsafe impl Sync for v4l2_subdev_internal_ops {}
const _: [(); 48] = [(); core::mem::size_of::<v4l2_subdev_internal_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<v4l2_subdev_internal_ops>()];
const _: [(); 32] = [(); core::mem::offset_of!(v4l2_subdev_internal_ops, close)];

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct v4l2_subdev_ops {
    pub core: *const v4l2_subdev_core_ops, // offset=0
    _pad_0: [u8; 56],
}
unsafe impl Sync for v4l2_subdev_ops {}
const _: [(); 64] = [(); core::mem::size_of::<v4l2_subdev_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<v4l2_subdev_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(v4l2_subdev_ops, core)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct vc_config_args {
    pub vc_slot: u32, // offset=0
    pub num_dts: u32, // offset=4
    pub stream: *mut tpg_stream_config_t, // offset=8
}
unsafe impl Sync for vc_config_args {}
const _: [(); 16] = [(); core::mem::size_of::<vc_config_args>()];
const _: [(); 8] = [(); core::mem::align_of::<vc_config_args>()];
const _: [(); 0] = [(); core::mem::offset_of!(vc_config_args, vc_slot)];
const _: [(); 4] = [(); core::mem::offset_of!(vc_config_args, num_dts)];
const _: [(); 8] = [(); core::mem::offset_of!(vc_config_args, stream)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct vc_config_args_v3 {
    pub vc_slot: u32, // offset=0
    pub num_dts: u32, // offset=4
    pub stream: *mut tpg_stream_config_v3_t, // offset=8
}
unsafe impl Sync for vc_config_args_v3 {}
const _: [(); 16] = [(); core::mem::size_of::<vc_config_args_v3>()];
const _: [(); 8] = [(); core::mem::align_of::<vc_config_args_v3>()];
const _: [(); 0] = [(); core::mem::offset_of!(vc_config_args_v3, vc_slot)];
const _: [(); 4] = [(); core::mem::offset_of!(vc_config_args_v3, num_dts)];
const _: [(); 8] = [(); core::mem::offset_of!(vc_config_args_v3, stream)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct wait_queue_head {
    _pad_0: [u8; 24],
}
unsafe impl Sync for wait_queue_head {}
const _: [(); 24] = [(); core::mem::size_of::<wait_queue_head>()];
const _: [(); 8] = [(); core::mem::align_of::<wait_queue_head>()];

// kernel-abi | clang sizeof=192 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wakeup_source {
    _pad_0: [u8; 176],
    pub dev: *mut device, // offset=176
    _pad_1: [u8; 8],
}
unsafe impl Sync for wakeup_source {}
const _: [(); 192] = [(); core::mem::size_of::<wakeup_source>()];
const _: [(); 8] = [(); core::mem::align_of::<wakeup_source>()];
const _: [(); 176] = [(); core::mem::offset_of!(wakeup_source, dev)];

