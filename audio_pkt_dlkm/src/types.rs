// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum audio_pkt_state
pub const AUDIO_PKT_INIT: u32 = 0 as u32;
pub const AUDIO_PKT_PROBED: u32 = 1 as u32;
pub const AUDIO_PKT_REMOVED: u32 = 2 as u32;
pub const AUDIO_PKT_DEINIT: u32 = 3 as u32;

// enum enum__unnamed_at__home_ireddragonicy_Data_projects_onyx_los_workspace_src_kernel_xiaomi_sm8735_modules_qcom_opensource_audio_kernel_ipc_audio_pkt_c_53_1_
pub const AUDIO_PKT_INFO: u32 = 1 as u32;

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_0d538a804098 {
    pub arg: *mut core::ffi::c_void,
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for __anon_rec_0d538a804098 {}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_0d538a804098>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_0d538a804098>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_62349919e204 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_62349919e204 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_62349919e204>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_62349919e204>()];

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

// module-local | clang sizeof=44 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct audio_gpr_pkt {
    pub audpkt_hdr: gpr_hdr, // offset=0
    pub audpkt_mem_map: audio_pkt_apm_mem_map, // offset=24
}
unsafe impl Sync for audio_gpr_pkt {}
const _: [(); 44] = [(); core::mem::size_of::<audio_gpr_pkt>()];
const _: [(); 4] = [(); core::mem::align_of::<audio_gpr_pkt>()];
const _: [(); 0] = [(); core::mem::offset_of!(audio_gpr_pkt, audpkt_hdr)];
const _: [(); 24] = [(); core::mem::offset_of!(audio_gpr_pkt, audpkt_mem_map)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct audio_pkt_apm_cmd_shared_mem_map_regions_t {
    pub mem_pool_id: u16, // offset=0
    pub num_regions: u16, // offset=2
    pub property_flag: u32, // offset=4
}
unsafe impl Sync for audio_pkt_apm_cmd_shared_mem_map_regions_t {}
const _: [(); 8] = [(); core::mem::size_of::<audio_pkt_apm_cmd_shared_mem_map_regions_t>()];
const _: [(); 4] = [(); core::mem::align_of::<audio_pkt_apm_cmd_shared_mem_map_regions_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(audio_pkt_apm_cmd_shared_mem_map_regions_t, mem_pool_id)];
const _: [(); 2] = [(); core::mem::offset_of!(audio_pkt_apm_cmd_shared_mem_map_regions_t, num_regions)];
const _: [(); 4] = [(); core::mem::offset_of!(audio_pkt_apm_cmd_shared_mem_map_regions_t, property_flag)];

// module-local | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct audio_pkt_apm_mem_map {
    pub mmap_header: audio_pkt_apm_cmd_shared_mem_map_regions_t, // offset=0
    pub mmap_payload: audio_pkt_apm_shared_map_region_payload_t, // offset=8
}
unsafe impl Sync for audio_pkt_apm_mem_map {}
const _: [(); 20] = [(); core::mem::size_of::<audio_pkt_apm_mem_map>()];
const _: [(); 4] = [(); core::mem::align_of::<audio_pkt_apm_mem_map>()];
const _: [(); 0] = [(); core::mem::offset_of!(audio_pkt_apm_mem_map, mmap_header)];
const _: [(); 8] = [(); core::mem::offset_of!(audio_pkt_apm_mem_map, mmap_payload)];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct audio_pkt_apm_shared_map_region_payload_t {
    pub shm_addr_lsw: u32, // offset=0
    pub shm_addr_msw: u32, // offset=4
    pub mem_size_bytes: u32, // offset=8
}
unsafe impl Sync for audio_pkt_apm_shared_map_region_payload_t {}
const _: [(); 12] = [(); core::mem::size_of::<audio_pkt_apm_shared_map_region_payload_t>()];
const _: [(); 4] = [(); core::mem::align_of::<audio_pkt_apm_shared_map_region_payload_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(audio_pkt_apm_shared_map_region_payload_t, shm_addr_lsw)];
const _: [(); 4] = [(); core::mem::offset_of!(audio_pkt_apm_shared_map_region_payload_t, shm_addr_msw)];
const _: [(); 8] = [(); core::mem::offset_of!(audio_pkt_apm_shared_map_region_payload_t, mem_size_bytes)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct audio_pkt_clnt_ch {
    pub client_id: i32, // offset=0
    _pad_0: [u8; 4],
    pub func: Option<unsafe extern "C" fn(*mut core::ffi::c_void, i32, *mut core::ffi::c_void)>, // offset=8
}
unsafe impl Sync for audio_pkt_clnt_ch {}
const _: [(); 16] = [(); core::mem::size_of::<audio_pkt_clnt_ch>()];
const _: [(); 8] = [(); core::mem::align_of::<audio_pkt_clnt_ch>()];
const _: [(); 0] = [(); core::mem::offset_of!(audio_pkt_clnt_ch, client_id)];
const _: [(); 8] = [(); core::mem::offset_of!(audio_pkt_clnt_ch, func)];

// module-local | clang sizeof=248 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct audio_pkt_device {
    pub dev: *mut device, // offset=0
    pub cdev: cdev, // offset=8
    pub lock: mutex, // offset=112
    pub queue_lock: spinlock, // offset=136
    _pad_0: [u8; 4],
    pub queue: sk_buff_head, // offset=144
    pub readq: wait_queue_head, // offset=168
    pub dev_name: [u8; 20], // offset=192
    pub ch_name: [u8; 20], // offset=212
    pub audio_pkt_major: u32, // offset=232
    _pad_1: [u8; 4],
    pub audio_pkt_class: *mut class, // offset=240
}
unsafe impl Sync for audio_pkt_device {}
const _: [(); 248] = [(); core::mem::size_of::<audio_pkt_device>()];
const _: [(); 8] = [(); core::mem::align_of::<audio_pkt_device>()];
const _: [(); 0] = [(); core::mem::offset_of!(audio_pkt_device, dev)];
const _: [(); 8] = [(); core::mem::offset_of!(audio_pkt_device, cdev)];
const _: [(); 112] = [(); core::mem::offset_of!(audio_pkt_device, lock)];
const _: [(); 136] = [(); core::mem::offset_of!(audio_pkt_device, queue_lock)];
const _: [(); 144] = [(); core::mem::offset_of!(audio_pkt_device, queue)];
const _: [(); 168] = [(); core::mem::offset_of!(audio_pkt_device, readq)];
const _: [(); 192] = [(); core::mem::offset_of!(audio_pkt_device, dev_name)];
const _: [(); 212] = [(); core::mem::offset_of!(audio_pkt_device, ch_name)];
const _: [(); 232] = [(); core::mem::offset_of!(audio_pkt_device, audio_pkt_major)];
const _: [(); 240] = [(); core::mem::offset_of!(audio_pkt_device, audio_pkt_class)];

// module-local | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct audio_pkt_priv {
    pub adev: *mut gpr_device, // offset=0
    pub dev: *mut device, // offset=8
    pub ap_dev: *mut audio_pkt_device, // offset=16
    pub lock: mutex, // offset=24
    pub status: u32, // offset=48
    _pad_0: [u8; 4],
}
unsafe impl Sync for audio_pkt_priv {}
const _: [(); 56] = [(); core::mem::size_of::<audio_pkt_priv>()];
const _: [(); 8] = [(); core::mem::align_of::<audio_pkt_priv>()];
const _: [(); 0] = [(); core::mem::offset_of!(audio_pkt_priv, adev)];
const _: [(); 8] = [(); core::mem::offset_of!(audio_pkt_priv, dev)];
const _: [(); 16] = [(); core::mem::offset_of!(audio_pkt_priv, ap_dev)];
const _: [(); 24] = [(); core::mem::offset_of!(audio_pkt_priv, lock)];
const _: [(); 48] = [(); core::mem::offset_of!(audio_pkt_priv, status)];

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
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct device {
    _pad_0: [u8; 824],
}
unsafe impl Sync for device {}
const _: [(); 824] = [(); core::mem::size_of::<device>()];
const _: [(); 8] = [(); core::mem::align_of::<device>()];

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
    _pad_2: [u8; 24],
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
const _: [(); 104] = [(); core::mem::offset_of!(file_operations, open)];
const _: [(); 120] = [(); core::mem::offset_of!(file_operations, release)];

// kernel-abi | clang sizeof=888 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gpr_device {
    pub dev: device, // offset=0
    _pad_0: [u8; 8],
    pub name: [u8; 32], // offset=832
    _pad_1: [u8; 24],
}
unsafe impl Sync for gpr_device {}
const _: [(); 888] = [(); core::mem::size_of::<gpr_device>()];
const _: [(); 8] = [(); core::mem::align_of::<gpr_device>()];
const _: [(); 0] = [(); core::mem::offset_of!(gpr_device, dev)];
const _: [(); 832] = [(); core::mem::offset_of!(gpr_device, name)];

// kernel-abi | clang sizeof=184 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gpr_driver {
    pub probe: Option<unsafe extern "C" fn(*mut gpr_device) -> i32>, // offset=0
    pub remove: Option<unsafe extern "C" fn(*mut gpr_device) -> i32>, // offset=8
    pub callback: Option<unsafe extern "C" fn(*mut gpr_device, *mut core::ffi::c_void) -> i32>, // offset=16
    pub driver: device_driver, // offset=24
    _pad_0: [u8; 8],
}
unsafe impl Sync for gpr_driver {}
const _: [(); 184] = [(); core::mem::size_of::<gpr_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<gpr_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(gpr_driver, probe)];
const _: [(); 8] = [(); core::mem::offset_of!(gpr_driver, remove)];
const _: [(); 16] = [(); core::mem::offset_of!(gpr_driver, callback)];
const _: [(); 24] = [(); core::mem::offset_of!(gpr_driver, driver)];

// kernel-abi | clang sizeof=24 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct gpr_hdr {
    pub header: u32, // offset=0
    _pad_0: [u8; 12],
    pub token: u32, // offset=16
    pub opcode: u32, // offset=20
}
unsafe impl Sync for gpr_hdr {}
const _: [(); 24] = [(); core::mem::size_of::<gpr_hdr>()];
const _: [(); 1] = [(); core::mem::align_of::<gpr_hdr>()];
const _: [(); 0] = [(); core::mem::offset_of!(gpr_hdr, header)];
const _: [(); 16] = [(); core::mem::offset_of!(gpr_hdr, token)];
const _: [(); 20] = [(); core::mem::offset_of!(gpr_hdr, opcode)];

// kernel-abi | clang sizeof=24 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gpr_pkt {
    _pad_0: [u8; 24],
}
unsafe impl Sync for gpr_pkt {}
const _: [(); 24] = [(); core::mem::size_of::<gpr_pkt>()];
const _: [(); 1] = [(); core::mem::align_of::<gpr_pkt>()];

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

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spf_cmd_basic_rsp {
    pub opcode: u32, // offset=0
    pub status: i32, // offset=4
}
unsafe impl Sync for spf_cmd_basic_rsp {}
const _: [(); 8] = [(); core::mem::size_of::<spf_cmd_basic_rsp>()];
const _: [(); 4] = [(); core::mem::align_of::<spf_cmd_basic_rsp>()];
const _: [(); 0] = [(); core::mem::offset_of!(spf_cmd_basic_rsp, opcode)];
const _: [(); 4] = [(); core::mem::offset_of!(spf_cmd_basic_rsp, status)];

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

pub type audio_pkt_clnt_cb_fn = Option<unsafe extern "C" fn(*mut core::ffi::c_void, i32, *mut core::ffi::c_void)>;
