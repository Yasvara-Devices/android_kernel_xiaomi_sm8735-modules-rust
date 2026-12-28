// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum btfmcodec_states
pub const IDLE: u32 = 0 as u32;
pub const BT_Connecting: u32 = 1 as u32;
pub const BT_Connected: u32 = 2 as u32;
pub const BTADV_AUDIO_Connecting: u32 = 3 as u32;
pub const BTADV_AUDIO_Connected: u32 = 4 as u32;

// enum transport_type
pub const BT: u32 = 1 as u32;
pub const BTADV: u32 = 2 as u32;
pub const NONE: u32 = 3 as u32;

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_1012e502965d {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_1012e502965d {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_1012e502965d>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_1012e502965d>()];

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

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct adsp_notifier {
    pub notifier: *mut core::ffi::c_void, // offset=0
    pub nb: notifier_block, // offset=8
}
unsafe impl Sync for adsp_notifier {}
const _: [(); 32] = [(); core::mem::size_of::<adsp_notifier>()];
const _: [(); 8] = [(); core::mem::align_of::<adsp_notifier>()];
const _: [(); 0] = [(); core::mem::offset_of!(adsp_notifier, notifier)];
const _: [(); 8] = [(); core::mem::offset_of!(adsp_notifier, nb)];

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

// module-local | clang sizeof=712 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct btfmcodec_char_device {
    pub cdev: cdev, // offset=0
    pub active_clients: refcount_struct, // offset=104
    _pad_0: [u8; 4],
    pub lock: mutex, // offset=112
    pub trans_lock: mutex, // offset=136
    pub reuse_minor: i32, // offset=160
    pub dev_name: [u8; 64], // offset=164
    _pad_1: [u8; 4],
    pub workqueue: *mut workqueue_struct, // offset=232
    pub rxq: sk_buff_head, // offset=240
    pub trans_rxq: sk_buff_head, // offset=264
    pub rx_work: work_struct, // offset=288
    pub wq_hwep_shutdown: work_struct, // offset=320
    pub wq_prepare_bearer: work_struct, // offset=352
    pub wq_hwep_configure: work_struct, // offset=384
    pub readq: wait_queue_head, // offset=416
    pub tx_queue_lock: spinlock, // offset=440
    _pad_2: [u8; 4],
    pub txq: sk_buff_head, // offset=448
    pub rsp_wait_q: [wait_queue_head; 9], // offset=472
    pub status: [u8; 9], // offset=688
    _pad_3: [u8; 7],
    pub btfmcodec: *mut core::ffi::c_void, // offset=704
}
unsafe impl Sync for btfmcodec_char_device {}
const _: [(); 712] = [(); core::mem::size_of::<btfmcodec_char_device>()];
const _: [(); 8] = [(); core::mem::align_of::<btfmcodec_char_device>()];
const _: [(); 0] = [(); core::mem::offset_of!(btfmcodec_char_device, cdev)];
const _: [(); 104] = [(); core::mem::offset_of!(btfmcodec_char_device, active_clients)];
const _: [(); 112] = [(); core::mem::offset_of!(btfmcodec_char_device, lock)];
const _: [(); 136] = [(); core::mem::offset_of!(btfmcodec_char_device, trans_lock)];
const _: [(); 160] = [(); core::mem::offset_of!(btfmcodec_char_device, reuse_minor)];
const _: [(); 164] = [(); core::mem::offset_of!(btfmcodec_char_device, dev_name)];
const _: [(); 232] = [(); core::mem::offset_of!(btfmcodec_char_device, workqueue)];
const _: [(); 240] = [(); core::mem::offset_of!(btfmcodec_char_device, rxq)];
const _: [(); 264] = [(); core::mem::offset_of!(btfmcodec_char_device, trans_rxq)];
const _: [(); 288] = [(); core::mem::offset_of!(btfmcodec_char_device, rx_work)];
const _: [(); 320] = [(); core::mem::offset_of!(btfmcodec_char_device, wq_hwep_shutdown)];
const _: [(); 352] = [(); core::mem::offset_of!(btfmcodec_char_device, wq_prepare_bearer)];
const _: [(); 384] = [(); core::mem::offset_of!(btfmcodec_char_device, wq_hwep_configure)];
const _: [(); 416] = [(); core::mem::offset_of!(btfmcodec_char_device, readq)];
const _: [(); 440] = [(); core::mem::offset_of!(btfmcodec_char_device, tx_queue_lock)];
const _: [(); 448] = [(); core::mem::offset_of!(btfmcodec_char_device, txq)];
const _: [(); 472] = [(); core::mem::offset_of!(btfmcodec_char_device, rsp_wait_q)];
const _: [(); 688] = [(); core::mem::offset_of!(btfmcodec_char_device, status)];
const _: [(); 704] = [(); core::mem::offset_of!(btfmcodec_char_device, btfmcodec)];

// module-local | clang sizeof=952 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct btfmcodec_data {
    pub dev: device, // offset=0
    pub states: btfmcodec_state_machine, // offset=824
    pub btfmcodec_dev: *mut btfmcodec_char_device, // offset=864
    pub hwep_info: *mut hwep_data, // offset=872
    pub config_head: list_head, // offset=880
    pub notifier: adsp_notifier, // offset=896
    pub hwep_drv_lock: mutex, // offset=928
}
unsafe impl Sync for btfmcodec_data {}
const _: [(); 952] = [(); core::mem::size_of::<btfmcodec_data>()];
const _: [(); 8] = [(); core::mem::align_of::<btfmcodec_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(btfmcodec_data, dev)];
const _: [(); 824] = [(); core::mem::offset_of!(btfmcodec_data, states)];
const _: [(); 864] = [(); core::mem::offset_of!(btfmcodec_data, btfmcodec_dev)];
const _: [(); 872] = [(); core::mem::offset_of!(btfmcodec_data, hwep_info)];
const _: [(); 880] = [(); core::mem::offset_of!(btfmcodec_data, config_head)];
const _: [(); 896] = [(); core::mem::offset_of!(btfmcodec_data, notifier)];
const _: [(); 928] = [(); core::mem::offset_of!(btfmcodec_data, hwep_drv_lock)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct btfmcodec_state_machine {
    pub state_machine_lock: mutex, // offset=0
    pub prev_state: u32, // offset=24
    pub current_state: u32, // offset=28
    pub next_state: u32, // offset=32
    _pad_0: [u8; 4],
}
unsafe impl Sync for btfmcodec_state_machine {}
const _: [(); 40] = [(); core::mem::size_of::<btfmcodec_state_machine>()];
const _: [(); 8] = [(); core::mem::align_of::<btfmcodec_state_machine>()];
const _: [(); 0] = [(); core::mem::offset_of!(btfmcodec_state_machine, state_machine_lock)];
const _: [(); 24] = [(); core::mem::offset_of!(btfmcodec_state_machine, prev_state)];
const _: [(); 28] = [(); core::mem::offset_of!(btfmcodec_state_machine, current_state)];
const _: [(); 32] = [(); core::mem::offset_of!(btfmcodec_state_machine, next_state)];

// module-local | clang sizeof=12 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct btm_adsp_state_ind {
    pub opcode: u32, // offset=0
    pub len: u32, // offset=4
    pub action: u32, // offset=8
}
unsafe impl Sync for btm_adsp_state_ind {}
const _: [(); 12] = [(); core::mem::size_of::<btm_adsp_state_ind>()];
const _: [(); 1] = [(); core::mem::align_of::<btm_adsp_state_ind>()];
const _: [(); 0] = [(); core::mem::offset_of!(btm_adsp_state_ind, opcode)];
const _: [(); 4] = [(); core::mem::offset_of!(btm_adsp_state_ind, len)];
const _: [(); 8] = [(); core::mem::offset_of!(btm_adsp_state_ind, action)];

// module-local | clang sizeof=10 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct btm_ctrl_pkt {
    pub opcode: u32, // offset=0
    pub len: u32, // offset=4
    pub active_transport: u8, // offset=8
    pub status: u8, // offset=9
}
unsafe impl Sync for btm_ctrl_pkt {}
const _: [(); 10] = [(); core::mem::size_of::<btm_ctrl_pkt>()];
const _: [(); 1] = [(); core::mem::align_of::<btm_ctrl_pkt>()];
const _: [(); 0] = [(); core::mem::offset_of!(btm_ctrl_pkt, opcode)];
const _: [(); 4] = [(); core::mem::offset_of!(btm_ctrl_pkt, len)];
const _: [(); 8] = [(); core::mem::offset_of!(btm_ctrl_pkt, active_transport)];
const _: [(); 9] = [(); core::mem::offset_of!(btm_ctrl_pkt, status)];

// module-local | clang sizeof=19 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct btm_dma_config_req {
    pub opcode: u32, // offset=0
    pub len: u32, // offset=4
    pub stream_id: u8, // offset=8
    pub sample_rate: u32, // offset=9
    pub bit_width: u8, // offset=13
    pub num_channels: u8, // offset=14
    pub codec_id: u8, // offset=15
    pub lpaif: u8, // offset=16
    pub inf_index: u8, // offset=17
    pub active_channel_mask: u8, // offset=18
}
unsafe impl Sync for btm_dma_config_req {}
const _: [(); 19] = [(); core::mem::size_of::<btm_dma_config_req>()];
const _: [(); 1] = [(); core::mem::align_of::<btm_dma_config_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(btm_dma_config_req, opcode)];
const _: [(); 4] = [(); core::mem::offset_of!(btm_dma_config_req, len)];
const _: [(); 8] = [(); core::mem::offset_of!(btm_dma_config_req, stream_id)];
const _: [(); 9] = [(); core::mem::offset_of!(btm_dma_config_req, sample_rate)];
const _: [(); 13] = [(); core::mem::offset_of!(btm_dma_config_req, bit_width)];
const _: [(); 14] = [(); core::mem::offset_of!(btm_dma_config_req, num_channels)];
const _: [(); 15] = [(); core::mem::offset_of!(btm_dma_config_req, codec_id)];
const _: [(); 16] = [(); core::mem::offset_of!(btm_dma_config_req, lpaif)];
const _: [(); 17] = [(); core::mem::offset_of!(btm_dma_config_req, inf_index)];
const _: [(); 18] = [(); core::mem::offset_of!(btm_dma_config_req, active_channel_mask)];

// module-local | clang sizeof=20 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct btm_i2s_config_req {
    pub opcode: u32, // offset=0
    pub len: u32, // offset=4
    pub stream_id: u8, // offset=8
    pub sample_rate: u32, // offset=9
    pub bit_width: u8, // offset=13
    pub num_channels: u8, // offset=14
    pub channel_mode: u8, // offset=15
    pub channel_mask: u8, // offset=16
    pub codec_id: u8, // offset=17
    pub lpaif_type: u8, // offset=18
    pub intf_idx: u8, // offset=19
}
unsafe impl Sync for btm_i2s_config_req {}
const _: [(); 20] = [(); core::mem::size_of::<btm_i2s_config_req>()];
const _: [(); 1] = [(); core::mem::align_of::<btm_i2s_config_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(btm_i2s_config_req, opcode)];
const _: [(); 4] = [(); core::mem::offset_of!(btm_i2s_config_req, len)];
const _: [(); 8] = [(); core::mem::offset_of!(btm_i2s_config_req, stream_id)];
const _: [(); 9] = [(); core::mem::offset_of!(btm_i2s_config_req, sample_rate)];
const _: [(); 13] = [(); core::mem::offset_of!(btm_i2s_config_req, bit_width)];
const _: [(); 14] = [(); core::mem::offset_of!(btm_i2s_config_req, num_channels)];
const _: [(); 15] = [(); core::mem::offset_of!(btm_i2s_config_req, channel_mode)];
const _: [(); 16] = [(); core::mem::offset_of!(btm_i2s_config_req, channel_mask)];
const _: [(); 17] = [(); core::mem::offset_of!(btm_i2s_config_req, codec_id)];
const _: [(); 18] = [(); core::mem::offset_of!(btm_i2s_config_req, lpaif_type)];
const _: [(); 19] = [(); core::mem::offset_of!(btm_i2s_config_req, intf_idx)];

// module-local | clang sizeof=21 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct btm_master_config_req {
    pub opcode: u32, // offset=0
    pub len: u32, // offset=4
    pub stream_id: u8, // offset=8
    pub device_id: u32, // offset=9
    pub sample_rate: u32, // offset=13
    pub bit_width: u8, // offset=17
    pub num_channels: u8, // offset=18
    pub channel_num: u8, // offset=19
    pub codec_id: u8, // offset=20
}
unsafe impl Sync for btm_master_config_req {}
const _: [(); 21] = [(); core::mem::size_of::<btm_master_config_req>()];
const _: [(); 1] = [(); core::mem::align_of::<btm_master_config_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(btm_master_config_req, opcode)];
const _: [(); 4] = [(); core::mem::offset_of!(btm_master_config_req, len)];
const _: [(); 8] = [(); core::mem::offset_of!(btm_master_config_req, stream_id)];
const _: [(); 9] = [(); core::mem::offset_of!(btm_master_config_req, device_id)];
const _: [(); 13] = [(); core::mem::offset_of!(btm_master_config_req, sample_rate)];
const _: [(); 17] = [(); core::mem::offset_of!(btm_master_config_req, bit_width)];
const _: [(); 18] = [(); core::mem::offset_of!(btm_master_config_req, num_channels)];
const _: [(); 19] = [(); core::mem::offset_of!(btm_master_config_req, channel_num)];
const _: [(); 20] = [(); core::mem::offset_of!(btm_master_config_req, codec_id)];

// module-local | clang sizeof=9 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct btm_master_shutdown_req {
    pub opcode: u32, // offset=0
    pub len: u32, // offset=4
    pub stream_id: u8, // offset=8
}
unsafe impl Sync for btm_master_shutdown_req {}
const _: [(); 9] = [(); core::mem::size_of::<btm_master_shutdown_req>()];
const _: [(); 1] = [(); core::mem::align_of::<btm_master_shutdown_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(btm_master_shutdown_req, opcode)];
const _: [(); 4] = [(); core::mem::offset_of!(btm_master_shutdown_req, len)];
const _: [(); 8] = [(); core::mem::offset_of!(btm_master_shutdown_req, stream_id)];

// module-local | clang sizeof=9 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct btm_port_state_ind {
    pub opcode: u32, // offset=0
    pub len: u32, // offset=4
    pub port_state: u8, // offset=8
}
unsafe impl Sync for btm_port_state_ind {}
const _: [(); 9] = [(); core::mem::size_of::<btm_port_state_ind>()];
const _: [(); 1] = [(); core::mem::align_of::<btm_port_state_ind>()];
const _: [(); 0] = [(); core::mem::offset_of!(btm_port_state_ind, opcode)];
const _: [(); 4] = [(); core::mem::offset_of!(btm_port_state_ind, len)];
const _: [(); 8] = [(); core::mem::offset_of!(btm_port_state_ind, port_state)];

// module-local | clang sizeof=10 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct btm_usecase_start_ind {
    pub opcode: u32, // offset=0
    pub len: u32, // offset=4
    pub transport: u8, // offset=8
    pub stream_id: u8, // offset=9
}
unsafe impl Sync for btm_usecase_start_ind {}
const _: [(); 10] = [(); core::mem::size_of::<btm_usecase_start_ind>()];
const _: [(); 1] = [(); core::mem::align_of::<btm_usecase_start_ind>()];
const _: [(); 0] = [(); core::mem::offset_of!(btm_usecase_start_ind, opcode)];
const _: [(); 4] = [(); core::mem::offset_of!(btm_usecase_start_ind, len)];
const _: [(); 8] = [(); core::mem::offset_of!(btm_usecase_start_ind, transport)];
const _: [(); 9] = [(); core::mem::offset_of!(btm_usecase_start_ind, stream_id)];

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cdev {
    _pad_0: [u8; 64],
    pub owner: *mut module, // offset=64
    _pad_1: [u8; 32],
}
unsafe impl Sync for cdev {}
const _: [(); 104] = [(); core::mem::size_of::<cdev>()];
const _: [(); 8] = [(); core::mem::align_of::<cdev>()];
const _: [(); 64] = [(); core::mem::offset_of!(cdev, owner)];

// kernel-abi | clang sizeof=96 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct class {
    _pad_0: [u8; 96],
}
unsafe impl Sync for class {}
const _: [(); 96] = [(); core::mem::size_of::<class>()];
const _: [(); 8] = [(); core::mem::align_of::<class>()];

// kernel-abi | clang sizeof=824 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device {
    _pad_0: [u8; 104],
    pub driver: *mut device_driver, // offset=104
    _pad_1: [u8; 616],
    pub devt: u32, // offset=728
    _pad_2: [u8; 28],
    pub class: *const class, // offset=760
    _pad_3: [u8; 8],
    pub release: Option<unsafe extern "C" fn(*mut device)>, // offset=776
    _pad_4: [u8; 40],
}
unsafe impl Sync for device {}
const _: [(); 824] = [(); core::mem::size_of::<device>()];
const _: [(); 8] = [(); core::mem::align_of::<device>()];
const _: [(); 104] = [(); core::mem::offset_of!(device, driver)];
const _: [(); 728] = [(); core::mem::offset_of!(device, devt)];
const _: [(); 760] = [(); core::mem::offset_of!(device, class)];
const _: [(); 776] = [(); core::mem::offset_of!(device, release)];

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
    _pad_1: [u8; 128],
}
unsafe impl Sync for device_driver {}
const _: [(); 152] = [(); core::mem::size_of::<device_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<device_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(device_driver, name)];
const _: [(); 16] = [(); core::mem::offset_of!(device_driver, owner)];

// kernel-abi | clang sizeof=176 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct file {
    _pad_0: [u8; 24],
    pub private_data: *mut core::ffi::c_void, // offset=24
    _pad_1: [u8; 8],
    pub f_flags: u32, // offset=40
    _pad_2: [u8; 132],
}
unsafe impl Sync for file {}
const _: [(); 176] = [(); core::mem::size_of::<file>()];
const _: [(); 8] = [(); core::mem::align_of::<file>()];
const _: [(); 24] = [(); core::mem::offset_of!(file, private_data)];
const _: [(); 40] = [(); core::mem::offset_of!(file, f_flags)];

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
    _pad_2: [u8; 8],
    pub open: Option<unsafe extern "C" fn(*mut inode, *mut file) -> i32>, // offset=104
    _pad_3: [u8; 8],
    pub release: Option<unsafe extern "C" fn(*mut inode, *mut file) -> i32>, // offset=120
    _pad_4: [u8; 152],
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
const _: [(); 104] = [(); core::mem::offset_of!(file_operations, open)];
const _: [(); 120] = [(); core::mem::offset_of!(file_operations, release)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hwep_comp_drv {
    pub hwep_probe: Option<unsafe extern "C" fn(*mut snd_soc_component) -> i32>, // offset=0
    pub hwep_remove: Option<unsafe extern "C" fn(*mut snd_soc_component)>, // offset=8
    pub hwep_read: Option<unsafe extern "C" fn(*mut snd_soc_component, u32) -> u32>, // offset=16
    pub hwep_write: Option<unsafe extern "C" fn(*mut snd_soc_component, u32, u32) -> i32>, // offset=24
}
unsafe impl Sync for hwep_comp_drv {}
const _: [(); 32] = [(); core::mem::size_of::<hwep_comp_drv>()];
const _: [(); 8] = [(); core::mem::align_of::<hwep_comp_drv>()];
const _: [(); 0] = [(); core::mem::offset_of!(hwep_comp_drv, hwep_probe)];
const _: [(); 8] = [(); core::mem::offset_of!(hwep_comp_drv, hwep_remove)];
const _: [(); 16] = [(); core::mem::offset_of!(hwep_comp_drv, hwep_read)];
const _: [(); 24] = [(); core::mem::offset_of!(hwep_comp_drv, hwep_write)];

// module-local | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hwep_configurations {
    pub btfmcodec: *mut core::ffi::c_void, // offset=0
    pub stream_id: u8, // offset=8
    _pad_0: [u8; 3],
    pub sample_rate: u32, // offset=12
    pub bit_width: u8, // offset=16
    pub codectype: u8, // offset=17
    _pad_1: [u8; 2],
    pub direction: u32, // offset=20
    pub num_channels: u8, // offset=24
    pub is_port_opened: u8, // offset=25
    _pad_2: [u8; 6],
    pub dai_list: list_head, // offset=32
}
unsafe impl Sync for hwep_configurations {}
const _: [(); 48] = [(); core::mem::size_of::<hwep_configurations>()];
const _: [(); 8] = [(); core::mem::align_of::<hwep_configurations>()];
const _: [(); 0] = [(); core::mem::offset_of!(hwep_configurations, btfmcodec)];
const _: [(); 8] = [(); core::mem::offset_of!(hwep_configurations, stream_id)];
const _: [(); 12] = [(); core::mem::offset_of!(hwep_configurations, sample_rate)];
const _: [(); 16] = [(); core::mem::offset_of!(hwep_configurations, bit_width)];
const _: [(); 17] = [(); core::mem::offset_of!(hwep_configurations, codectype)];
const _: [(); 20] = [(); core::mem::offset_of!(hwep_configurations, direction)];
const _: [(); 24] = [(); core::mem::offset_of!(hwep_configurations, num_channels)];
const _: [(); 25] = [(); core::mem::offset_of!(hwep_configurations, is_port_opened)];
const _: [(); 32] = [(); core::mem::offset_of!(hwep_configurations, dai_list)];

// module-local | clang sizeof=120 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hwep_dai_driver {
    pub dai_name: *const u8, // offset=0
    pub id: u32, // offset=8
    _pad_0: [u8; 4],
    pub capture: snd_soc_pcm_stream, // offset=16
    pub playback: snd_soc_pcm_stream, // offset=64
    pub dai_ops: *mut hwep_dai_ops, // offset=112
}
unsafe impl Sync for hwep_dai_driver {}
const _: [(); 120] = [(); core::mem::size_of::<hwep_dai_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<hwep_dai_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(hwep_dai_driver, dai_name)];
const _: [(); 8] = [(); core::mem::offset_of!(hwep_dai_driver, id)];
const _: [(); 16] = [(); core::mem::offset_of!(hwep_dai_driver, capture)];
const _: [(); 64] = [(); core::mem::offset_of!(hwep_dai_driver, playback)];
const _: [(); 112] = [(); core::mem::offset_of!(hwep_dai_driver, dai_ops)];

// module-local | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hwep_dai_ops {
    pub hwep_startup: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, // offset=0
    pub hwep_shutdown: Option<unsafe extern "C" fn(*mut core::ffi::c_void, i32)>, // offset=8
    pub hwep_hw_params: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32, u32, u8) -> i32>, // offset=16
    pub hwep_prepare: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32, u32, i32) -> i32>, // offset=24
    pub hwep_set_channel_map: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut u32, u32, *mut u32) -> i32>, // offset=32
    pub hwep_get_channel_map: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u32, *mut u32, *mut u32, *mut u32, i32) -> i32>, // offset=40
    pub hwep_get_configs: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, u8) -> i32>, // offset=48
    pub hwep_codectype: *mut u8, // offset=56
}
unsafe impl Sync for hwep_dai_ops {}
const _: [(); 64] = [(); core::mem::size_of::<hwep_dai_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<hwep_dai_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(hwep_dai_ops, hwep_startup)];
const _: [(); 8] = [(); core::mem::offset_of!(hwep_dai_ops, hwep_shutdown)];
const _: [(); 16] = [(); core::mem::offset_of!(hwep_dai_ops, hwep_hw_params)];
const _: [(); 24] = [(); core::mem::offset_of!(hwep_dai_ops, hwep_prepare)];
const _: [(); 32] = [(); core::mem::offset_of!(hwep_dai_ops, hwep_set_channel_map)];
const _: [(); 40] = [(); core::mem::offset_of!(hwep_dai_ops, hwep_get_channel_map)];
const _: [(); 48] = [(); core::mem::offset_of!(hwep_dai_ops, hwep_get_configs)];
const _: [(); 56] = [(); core::mem::offset_of!(hwep_dai_ops, hwep_codectype)];

// module-local | clang sizeof=112 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hwep_data {
    pub dev: *mut device, // offset=0
    pub driver_name: [u8; 64], // offset=8
    pub drv: *mut hwep_comp_drv, // offset=72
    pub dai_drv: *mut hwep_dai_driver, // offset=80
    pub mixer_ctrl: *mut snd_kcontrol_new, // offset=88
    pub num_dai: i32, // offset=96
    pub num_mixer_ctrl: i32, // offset=100
    pub flags: u64, // offset=104
}
unsafe impl Sync for hwep_data {}
const _: [(); 112] = [(); core::mem::size_of::<hwep_data>()];
const _: [(); 8] = [(); core::mem::align_of::<hwep_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(hwep_data, dev)];
const _: [(); 8] = [(); core::mem::offset_of!(hwep_data, driver_name)];
const _: [(); 72] = [(); core::mem::offset_of!(hwep_data, drv)];
const _: [(); 80] = [(); core::mem::offset_of!(hwep_data, dai_drv)];
const _: [(); 88] = [(); core::mem::offset_of!(hwep_data, mixer_ctrl)];
const _: [(); 96] = [(); core::mem::offset_of!(hwep_data, num_dai)];
const _: [(); 100] = [(); core::mem::offset_of!(hwep_data, num_mixer_ctrl)];
const _: [(); 104] = [(); core::mem::offset_of!(hwep_data, flags)];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hwep_dma_configurations {
    pub stream_id: u8, // offset=0
    _pad_0: [u8; 3],
    pub sample_rate: u32, // offset=4
    pub bit_width: u8, // offset=8
    pub num_channels: u8, // offset=9
    pub codectype: u8, // offset=10
    pub lpaif: u8, // offset=11
    pub inf_index: u8, // offset=12
    pub active_channel_mask: u8, // offset=13
    _pad_1: [u8; 2],
}
unsafe impl Sync for hwep_dma_configurations {}
const _: [(); 16] = [(); core::mem::size_of::<hwep_dma_configurations>()];
const _: [(); 4] = [(); core::mem::align_of::<hwep_dma_configurations>()];
const _: [(); 0] = [(); core::mem::offset_of!(hwep_dma_configurations, stream_id)];
const _: [(); 4] = [(); core::mem::offset_of!(hwep_dma_configurations, sample_rate)];
const _: [(); 8] = [(); core::mem::offset_of!(hwep_dma_configurations, bit_width)];
const _: [(); 9] = [(); core::mem::offset_of!(hwep_dma_configurations, num_channels)];
const _: [(); 10] = [(); core::mem::offset_of!(hwep_dma_configurations, codectype)];
const _: [(); 11] = [(); core::mem::offset_of!(hwep_dma_configurations, lpaif)];
const _: [(); 12] = [(); core::mem::offset_of!(hwep_dma_configurations, inf_index)];
const _: [(); 13] = [(); core::mem::offset_of!(hwep_dma_configurations, active_channel_mask)];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hwep_i2s_configurations {
    pub stream_id: u8, // offset=0
    _pad_0: [u8; 3],
    pub sample_rate: u32, // offset=4
    pub bit_width: u8, // offset=8
    pub num_channels: u8, // offset=9
    pub channel_mode: u8, // offset=10
    pub channel_mask: u8, // offset=11
    pub codec_id: u8, // offset=12
    pub lpaif_type: u8, // offset=13
    pub intf_idx: u8, // offset=14
    _pad_1: [u8; 1],
}
unsafe impl Sync for hwep_i2s_configurations {}
const _: [(); 16] = [(); core::mem::size_of::<hwep_i2s_configurations>()];
const _: [(); 4] = [(); core::mem::align_of::<hwep_i2s_configurations>()];
const _: [(); 0] = [(); core::mem::offset_of!(hwep_i2s_configurations, stream_id)];
const _: [(); 4] = [(); core::mem::offset_of!(hwep_i2s_configurations, sample_rate)];
const _: [(); 8] = [(); core::mem::offset_of!(hwep_i2s_configurations, bit_width)];
const _: [(); 9] = [(); core::mem::offset_of!(hwep_i2s_configurations, num_channels)];
const _: [(); 10] = [(); core::mem::offset_of!(hwep_i2s_configurations, channel_mode)];
const _: [(); 11] = [(); core::mem::offset_of!(hwep_i2s_configurations, channel_mask)];
const _: [(); 12] = [(); core::mem::offset_of!(hwep_i2s_configurations, codec_id)];
const _: [(); 13] = [(); core::mem::offset_of!(hwep_i2s_configurations, lpaif_type)];
const _: [(); 14] = [(); core::mem::offset_of!(hwep_i2s_configurations, intf_idx)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct idr {
    pub idr_rt: xarray, // offset=0
    pub idr_base: u32, // offset=16
    pub idr_next: u32, // offset=20
}
unsafe impl Sync for idr {}
const _: [(); 24] = [(); core::mem::size_of::<idr>()];
const _: [(); 8] = [(); core::mem::align_of::<idr>()];
const _: [(); 0] = [(); core::mem::offset_of!(idr, idr_rt)];
const _: [(); 16] = [(); core::mem::offset_of!(idr, idr_base)];
const _: [(); 20] = [(); core::mem::offset_of!(idr, idr_next)];

// kernel-abi | clang sizeof=560 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct inode {
    _pad_0: [u8; 528],
    pub i_cdev: *mut cdev, // offset=528
    _pad_1: [u8; 24],
}
unsafe impl Sync for inode {}
const _: [(); 560] = [(); core::mem::size_of::<inode>()];
const _: [(); 8] = [(); core::mem::align_of::<inode>()];
const _: [(); 528] = [(); core::mem::offset_of!(inode, i_cdev)];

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

// module-local | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct master_hwep_configurations {
    pub stream_id: u8, // offset=0
    _pad_0: [u8; 3],
    pub device_id: u32, // offset=4
    pub sample_rate: u32, // offset=8
    pub bit_width: u8, // offset=12
    pub num_channels: u8, // offset=13
    pub chan_num: u8, // offset=14
    pub codectype: u8, // offset=15
    pub direction: u16, // offset=16
    _pad_1: [u8; 2],
}
unsafe impl Sync for master_hwep_configurations {}
const _: [(); 20] = [(); core::mem::size_of::<master_hwep_configurations>()];
const _: [(); 4] = [(); core::mem::align_of::<master_hwep_configurations>()];
const _: [(); 0] = [(); core::mem::offset_of!(master_hwep_configurations, stream_id)];
const _: [(); 4] = [(); core::mem::offset_of!(master_hwep_configurations, device_id)];
const _: [(); 8] = [(); core::mem::offset_of!(master_hwep_configurations, sample_rate)];
const _: [(); 12] = [(); core::mem::offset_of!(master_hwep_configurations, bit_width)];
const _: [(); 13] = [(); core::mem::offset_of!(master_hwep_configurations, num_channels)];
const _: [(); 14] = [(); core::mem::offset_of!(master_hwep_configurations, chan_num)];
const _: [(); 15] = [(); core::mem::offset_of!(master_hwep_configurations, codectype)];
const _: [(); 16] = [(); core::mem::offset_of!(master_hwep_configurations, direction)];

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

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct poll_table_struct {
    _pad_0: [u8; 16],
}
unsafe impl Sync for poll_table_struct {}
const _: [(); 16] = [(); core::mem::size_of::<poll_table_struct>()];
const _: [(); 8] = [(); core::mem::align_of::<poll_table_struct>()];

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

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct refcount_struct {
    _pad_0: [u8; 4],
}
unsafe impl Sync for refcount_struct {}
const _: [(); 4] = [(); core::mem::size_of::<refcount_struct>()];
const _: [(); 4] = [(); core::mem::align_of::<refcount_struct>()];

// kernel-abi | clang sizeof=232 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sk_buff {
    _pad_0: [u8; 112],
    pub len: u32, // offset=112
    _pad_1: [u8; 92],
    pub data: *mut u8, // offset=208
    _pad_2: [u8; 16],
}
unsafe impl Sync for sk_buff {}
const _: [(); 232] = [(); core::mem::size_of::<sk_buff>()];
const _: [(); 8] = [(); core::mem::align_of::<sk_buff>()];
const _: [(); 112] = [(); core::mem::offset_of!(sk_buff, len)];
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

// kernel-abi | clang sizeof=64 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct snd_ctl_elem_id {
    _pad_0: [u8; 16],
    pub name: [u8; 44], // offset=16
    _pad_1: [u8; 4],
}
unsafe impl Sync for snd_ctl_elem_id {}
const _: [(); 64] = [(); core::mem::size_of::<snd_ctl_elem_id>()];
const _: [(); 4] = [(); core::mem::align_of::<snd_ctl_elem_id>()];
const _: [(); 16] = [(); core::mem::offset_of!(snd_ctl_elem_id, name)];

// kernel-abi | clang sizeof=1224 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct snd_ctl_elem_value {
    _pad_0: [u8; 1224],
}
unsafe impl Sync for snd_ctl_elem_value {}
const _: [(); 1224] = [(); core::mem::size_of::<snd_ctl_elem_value>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_ctl_elem_value>()];

// kernel-abi | clang sizeof=144 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_kcontrol {
    _pad_0: [u8; 16],
    pub id: snd_ctl_elem_id, // offset=16
    _pad_1: [u8; 48],
    pub private_data: *mut core::ffi::c_void, // offset=128
    _pad_2: [u8; 8],
}
unsafe impl Sync for snd_kcontrol {}
const _: [(); 144] = [(); core::mem::size_of::<snd_kcontrol>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_kcontrol>()];
const _: [(); 16] = [(); core::mem::offset_of!(snd_kcontrol, id)];
const _: [(); 128] = [(); core::mem::offset_of!(snd_kcontrol, private_data)];

// kernel-abi | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_kcontrol_new {
    _pad_0: [u8; 16],
    pub name: *const u8, // offset=16
    _pad_1: [u8; 24],
    pub get: Option<unsafe extern "C" fn(*mut snd_kcontrol, *mut snd_ctl_elem_value) -> i32>, // offset=48
    pub put: Option<unsafe extern "C" fn(*mut snd_kcontrol, *mut snd_ctl_elem_value) -> i32>, // offset=56
    _pad_2: [u8; 16],
}
unsafe impl Sync for snd_kcontrol_new {}
const _: [(); 80] = [(); core::mem::size_of::<snd_kcontrol_new>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_kcontrol_new>()];
const _: [(); 16] = [(); core::mem::offset_of!(snd_kcontrol_new, name)];
const _: [(); 48] = [(); core::mem::offset_of!(snd_kcontrol_new, get)];
const _: [(); 56] = [(); core::mem::offset_of!(snd_kcontrol_new, put)];

// kernel-abi | clang sizeof=608 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct snd_pcm_hw_params {
    _pad_0: [u8; 608],
}
unsafe impl Sync for snd_pcm_hw_params {}
const _: [(); 608] = [(); core::mem::size_of::<snd_pcm_hw_params>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_pcm_hw_params>()];

// kernel-abi | clang sizeof=352 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct snd_pcm_substream {
    _pad_0: [u8; 28],
    pub name: [u8; 32], // offset=28
    pub stream: i32, // offset=60
    _pad_1: [u8; 288],
}
unsafe impl Sync for snd_pcm_substream {}
const _: [(); 352] = [(); core::mem::size_of::<snd_pcm_substream>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_pcm_substream>()];
const _: [(); 28] = [(); core::mem::offset_of!(snd_pcm_substream, name)];
const _: [(); 60] = [(); core::mem::offset_of!(snd_pcm_substream, stream)];

// kernel-abi | clang sizeof=256 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct snd_soc_component {
    _pad_0: [u8; 256],
}
unsafe impl Sync for snd_soc_component {}
const _: [(); 256] = [(); core::mem::size_of::<snd_soc_component>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_component>()];

// kernel-abi | clang sizeof=392 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_component_driver {
    _pad_0: [u8; 56],
    pub probe: Option<unsafe extern "C" fn(*mut snd_soc_component) -> i32>, // offset=56
    _pad_1: [u8; 8],
    pub remove: Option<unsafe extern "C" fn(*mut snd_soc_component)>, // offset=72
    _pad_2: [u8; 16],
    pub read: Option<unsafe extern "C" fn(*mut snd_soc_component, u32) -> u32>, // offset=96
    pub write: Option<unsafe extern "C" fn(*mut snd_soc_component, u32, u32) -> i32>, // offset=104
    _pad_3: [u8; 280],
}
unsafe impl Sync for snd_soc_component_driver {}
const _: [(); 392] = [(); core::mem::size_of::<snd_soc_component_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_component_driver>()];
const _: [(); 56] = [(); core::mem::offset_of!(snd_soc_component_driver, probe)];
const _: [(); 72] = [(); core::mem::offset_of!(snd_soc_component_driver, remove)];
const _: [(); 96] = [(); core::mem::offset_of!(snd_soc_component_driver, read)];
const _: [(); 104] = [(); core::mem::offset_of!(snd_soc_component_driver, write)];

// kernel-abi | clang sizeof=184 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_dai {
    pub name: *const u8, // offset=0
    pub id: i32, // offset=8
    _pad_0: [u8; 100],
    pub component: *mut snd_soc_component, // offset=112
    _pad_1: [u8; 64],
}
unsafe impl Sync for snd_soc_dai {}
const _: [(); 184] = [(); core::mem::size_of::<snd_soc_dai>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_dai>()];
const _: [(); 0] = [(); core::mem::offset_of!(snd_soc_dai, name)];
const _: [(); 8] = [(); core::mem::offset_of!(snd_soc_dai, id)];
const _: [(); 112] = [(); core::mem::offset_of!(snd_soc_dai, component)];

// kernel-abi | clang sizeof=208 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_dai_driver {
    pub name: *const u8, // offset=0
    pub id: u32, // offset=8
    _pad_0: [u8; 76],
    pub ops: *const snd_soc_dai_ops, // offset=88
    _pad_1: [u8; 8],
    pub capture: snd_soc_pcm_stream, // offset=104
    pub playback: snd_soc_pcm_stream, // offset=152
    _pad_2: [u8; 8],
}
unsafe impl Sync for snd_soc_dai_driver {}
const _: [(); 208] = [(); core::mem::size_of::<snd_soc_dai_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_dai_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(snd_soc_dai_driver, name)];
const _: [(); 8] = [(); core::mem::offset_of!(snd_soc_dai_driver, id)];
const _: [(); 88] = [(); core::mem::offset_of!(snd_soc_dai_driver, ops)];
const _: [(); 104] = [(); core::mem::offset_of!(snd_soc_dai_driver, capture)];
const _: [(); 152] = [(); core::mem::offset_of!(snd_soc_dai_driver, playback)];

// kernel-abi | clang sizeof=224 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_dai_ops {
    _pad_0: [u8; 96],
    pub set_channel_map: Option<unsafe extern "C" fn(*mut snd_soc_dai, u32, *const u32, u32, *const u32) -> i32>, // offset=96
    pub get_channel_map: Option<unsafe extern "C" fn(*const snd_soc_dai, *mut u32, *mut u32, *mut u32, *mut u32) -> i32>, // offset=104
    _pad_1: [u8; 32],
    pub startup: Option<unsafe extern "C" fn(*mut snd_pcm_substream, *mut snd_soc_dai) -> i32>, // offset=144
    pub shutdown: Option<unsafe extern "C" fn(*mut snd_pcm_substream, *mut snd_soc_dai)>, // offset=152
    pub hw_params: Option<unsafe extern "C" fn(*mut snd_pcm_substream, *mut snd_pcm_hw_params, *mut snd_soc_dai) -> i32>, // offset=160
    _pad_2: [u8; 8],
    pub prepare: Option<unsafe extern "C" fn(*mut snd_pcm_substream, *mut snd_soc_dai) -> i32>, // offset=176
    _pad_3: [u8; 40],
}
unsafe impl Sync for snd_soc_dai_ops {}
const _: [(); 224] = [(); core::mem::size_of::<snd_soc_dai_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_dai_ops>()];
const _: [(); 96] = [(); core::mem::offset_of!(snd_soc_dai_ops, set_channel_map)];
const _: [(); 104] = [(); core::mem::offset_of!(snd_soc_dai_ops, get_channel_map)];
const _: [(); 144] = [(); core::mem::offset_of!(snd_soc_dai_ops, startup)];
const _: [(); 152] = [(); core::mem::offset_of!(snd_soc_dai_ops, shutdown)];
const _: [(); 160] = [(); core::mem::offset_of!(snd_soc_dai_ops, hw_params)];
const _: [(); 176] = [(); core::mem::offset_of!(snd_soc_dai_ops, prepare)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct snd_soc_pcm_stream {
    _pad_0: [u8; 48],
}
unsafe impl Sync for snd_soc_pcm_stream {}
const _: [(); 48] = [(); core::mem::size_of::<snd_soc_pcm_stream>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_pcm_stream>()];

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
    _pad_0: [u8; 1816],
    pub comm: [u8; 16], // offset=1816
    _pad_1: [u8; 2136],
}
unsafe impl Sync for task_struct {}
const _: [(); 3968] = [(); core::mem::size_of::<task_struct>()];
const _: [(); 64] = [(); core::mem::align_of::<task_struct>()];
const _: [(); 1816] = [(); core::mem::offset_of!(task_struct, comm)];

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

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct xarray {
    pub xa_lock: spinlock, // offset=0
    pub xa_flags: u32, // offset=4
    pub xa_head: *mut core::ffi::c_void, // offset=8
}
unsafe impl Sync for xarray {}
const _: [(); 16] = [(); core::mem::size_of::<xarray>()];
const _: [(); 8] = [(); core::mem::align_of::<xarray>()];
const _: [(); 0] = [(); core::mem::offset_of!(xarray, xa_lock)];
const _: [(); 4] = [(); core::mem::offset_of!(xarray, xa_flags)];
const _: [(); 8] = [(); core::mem::offset_of!(xarray, xa_head)];

