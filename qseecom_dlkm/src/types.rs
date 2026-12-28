// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum dma_data_direction
pub const DMA_BIDIRECTIONAL: u32 = 0 as u32;
pub const DMA_TO_DEVICE: u32 = 1 as u32;
pub const DMA_FROM_DEVICE: u32 = 2 as u32;
pub const DMA_NONE: u32 = 3 as u32;

// enum qseecom_bandwidth_request_mode
pub const INACTIVE: u32 = 0 as u32;
pub const LOW: u32 = 1 as u32;
pub const MEDIUM: u32 = 2 as u32;
pub const HIGH: u32 = 3 as u32;

// enum qseecom_cache_ops
pub const QSEECOM_CACHE_CLEAN: u32 = 0 as u32;
pub const QSEECOM_CACHE_INVALIDATE: u32 = 1 as u32;

// enum qseecom_ce_hw_instance
pub const CLK_QSEE: u32 = 0 as u32;
pub const CLK_CE_DRV: u32 = 1 as u32;
pub const CLK_INVALID: u32 = 2 as u32;

// enum qseecom_client_handle_type
pub const QSEECOM_CLIENT_APP: u32 = 1 as u32;
pub const QSEECOM_LISTENER_SERVICE: u32 = 2 as u32;
pub const QSEECOM_SECURE_SERVICE: u32 = 3 as u32;
pub const QSEECOM_GENERIC: u32 = 4 as u32;
pub const QSEECOM_UNAVAILABLE_CLIENT_APP: u32 = 5 as u32;

// enum qseecom_clk_definitions
pub const CLK_DFAB: u32 = 0 as u32;
pub const CLK_SFPB: u32 = 1 as u32;

// enum qseecom_command_scm_resp_type
pub const QSEOS_APP_ID: u32 = 60929 as u32;
pub const QSEOS_LISTENER_ID: u32 = 60930 as u32;

// enum qseecom_ice_key_size_type
pub const QSEECOM_ICE_FDE_KEY_SIZE_16_BYTE: u32 = 0 as u32;
pub const QSEECOM_ICE_FDE_KEY_SIZE_32_BYTE: u32 = 4 as u32;
pub const QSEE_ICE_FDE_KEY_SIZE_UNDEFINED: u32 = 60 as u32;

// enum qseecom_key_management_usage_type
pub const QSEOS_KM_USAGE_DISK_ENCRYPTION: u32 = 1 as u32;
pub const QSEOS_KM_USAGE_FILE_ENCRYPTION: u32 = 2 as u32;
pub const QSEOS_KM_USAGE_UFS_ICE_DISK_ENCRYPTION: u32 = 3 as u32;
pub const QSEOS_KM_USAGE_SDCC_ICE_DISK_ENCRYPTION: u32 = 4 as u32;
pub const QSEOS_KM_USAGE_MAX: u32 = 5 as u32;

// enum qseecom_listener_unregister_kthread_state
pub const LSNR_UNREG_KT_SLEEP: u32 = 0 as u32;
pub const LSNR_UNREG_KT_WAKEUP: u32 = 1 as u32;

// enum qseecom_unload_app_kthread_state
pub const UNLOAD_APP_KT_SLEEP: u32 = 0 as u32;
pub const UNLOAD_APP_KT_WAKEUP: u32 = 1 as u32;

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

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ce_hw_usage_info {
    pub qsee_ce_hw_instance: u32, // offset=0
    pub num_fde: u32, // offset=4
    pub fde: *mut qseecom_ce_info_use, // offset=8
    pub num_pfe: u32, // offset=16
    _pad_0: [u8; 4],
    pub pfe: *mut qseecom_ce_info_use, // offset=24
}
unsafe impl Sync for ce_hw_usage_info {}
const _: [(); 32] = [(); core::mem::size_of::<ce_hw_usage_info>()];
const _: [(); 8] = [(); core::mem::align_of::<ce_hw_usage_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(ce_hw_usage_info, qsee_ce_hw_instance)];
const _: [(); 4] = [(); core::mem::offset_of!(ce_hw_usage_info, num_fde)];
const _: [(); 8] = [(); core::mem::offset_of!(ce_hw_usage_info, fde)];
const _: [(); 16] = [(); core::mem::offset_of!(ce_hw_usage_info, num_pfe)];
const _: [(); 24] = [(); core::mem::offset_of!(ce_hw_usage_info, pfe)];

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
    _pad_0: [u8; 80],
    pub init_name: *const u8, // offset=80
    _pad_1: [u8; 552],
    pub dma_parms: *mut device_dma_parameters, // offset=640
    _pad_2: [u8; 64],
    pub of_node: *mut device_node, // offset=712
    _pad_3: [u8; 104],
}
unsafe impl Sync for device {}
const _: [(); 824] = [(); core::mem::size_of::<device>()];
const _: [(); 8] = [(); core::mem::align_of::<device>()];
const _: [(); 80] = [(); core::mem::offset_of!(device, init_name)];
const _: [(); 640] = [(); core::mem::offset_of!(device, dma_parms)];
const _: [(); 712] = [(); core::mem::offset_of!(device, of_node)];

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

// kernel-abi | clang sizeof=232 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct dma_buf {
    _pad_0: [u8; 232],
}
unsafe impl Sync for dma_buf {}
const _: [(); 232] = [(); core::mem::size_of::<dma_buf>()];
const _: [(); 8] = [(); core::mem::align_of::<dma_buf>()];

// kernel-abi | clang sizeof=72 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct dma_buf_attachment {
    _pad_0: [u8; 72],
}
unsafe impl Sync for dma_buf_attachment {}
const _: [(); 72] = [(); core::mem::size_of::<dma_buf_attachment>()];
const _: [(); 8] = [(); core::mem::align_of::<dma_buf_attachment>()];

// kernel-abi | clang sizeof=52 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct elf32_hdr {
    pub e_ident: [u8; 16], // offset=0
    _pad_0: [u8; 28],
    pub e_phnum: u16, // offset=44
    _pad_1: [u8; 6],
}
unsafe impl Sync for elf32_hdr {}
const _: [(); 52] = [(); core::mem::size_of::<elf32_hdr>()];
const _: [(); 4] = [(); core::mem::align_of::<elf32_hdr>()];
const _: [(); 0] = [(); core::mem::offset_of!(elf32_hdr, e_ident)];
const _: [(); 44] = [(); core::mem::offset_of!(elf32_hdr, e_phnum)];

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct elf64_hdr {
    pub e_ident: [u8; 16], // offset=0
    _pad_0: [u8; 40],
    pub e_phnum: u16, // offset=56
    _pad_1: [u8; 6],
}
unsafe impl Sync for elf64_hdr {}
const _: [(); 64] = [(); core::mem::size_of::<elf64_hdr>()];
const _: [(); 8] = [(); core::mem::align_of::<elf64_hdr>()];
const _: [(); 0] = [(); core::mem::offset_of!(elf64_hdr, e_ident)];
const _: [(); 56] = [(); core::mem::offset_of!(elf64_hdr, e_phnum)];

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
    _pad_0: [u8; 72],
    pub unlocked_ioctl: Option<unsafe extern "C" fn(*mut file, u32, u64) -> i64>, // offset=80
    _pad_1: [u8; 16],
    pub open: Option<unsafe extern "C" fn(*mut inode, *mut file) -> i32>, // offset=104
    _pad_2: [u8; 8],
    pub release: Option<unsafe extern "C" fn(*mut inode, *mut file) -> i32>, // offset=120
    _pad_3: [u8; 152],
}
unsafe impl Sync for file_operations {}
const _: [(); 280] = [(); core::mem::size_of::<file_operations>()];
const _: [(); 8] = [(); core::mem::align_of::<file_operations>()];
const _: [(); 0] = [(); core::mem::offset_of!(file_operations, owner)];
const _: [(); 80] = [(); core::mem::offset_of!(file_operations, unlocked_ioctl)];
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
    _pad_0: [u8; 8],
    pub suspend: Option<unsafe extern "C" fn(*mut platform_device, pm_message) -> i32>, // offset=24
    pub resume: Option<unsafe extern "C" fn(*mut platform_device) -> i32>, // offset=32
    pub driver: device_driver, // offset=40
    _pad_1: [u8; 16],
}
unsafe impl Sync for platform_driver {}
const _: [(); 208] = [(); core::mem::size_of::<platform_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<platform_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(platform_driver, probe)];
const _: [(); 8] = [(); core::mem::offset_of!(platform_driver, remove)];
const _: [(); 24] = [(); core::mem::offset_of!(platform_driver, suspend)];
const _: [(); 32] = [(); core::mem::offset_of!(platform_driver, resume)];
const _: [(); 40] = [(); core::mem::offset_of!(platform_driver, driver)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct pm_message {
    _pad_0: [u8; 4],
}
unsafe impl Sync for pm_message {}
const _: [(); 4] = [(); core::mem::size_of::<pm_message>()];
const _: [(); 4] = [(); core::mem::align_of::<pm_message>()];

// kernel-abi | clang sizeof=16 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct qsee_apps_region_info_64bit_ireq {
    pub qsee_cmd_id: u32, // offset=0
    pub addr: u64, // offset=4
    pub size: u32, // offset=12
}
unsafe impl Sync for qsee_apps_region_info_64bit_ireq {}
const _: [(); 16] = [(); core::mem::size_of::<qsee_apps_region_info_64bit_ireq>()];
const _: [(); 1] = [(); core::mem::align_of::<qsee_apps_region_info_64bit_ireq>()];
const _: [(); 0] = [(); core::mem::offset_of!(qsee_apps_region_info_64bit_ireq, qsee_cmd_id)];
const _: [(); 4] = [(); core::mem::offset_of!(qsee_apps_region_info_64bit_ireq, addr)];
const _: [(); 12] = [(); core::mem::offset_of!(qsee_apps_region_info_64bit_ireq, size)];

// kernel-abi | clang sizeof=12 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct qsee_apps_region_info_ireq {
    _pad_0: [u8; 4],
    pub addr: u32, // offset=4
    pub size: u32, // offset=8
}
unsafe impl Sync for qsee_apps_region_info_ireq {}
const _: [(); 12] = [(); core::mem::size_of::<qsee_apps_region_info_ireq>()];
const _: [(); 1] = [(); core::mem::align_of::<qsee_apps_region_info_ireq>()];
const _: [(); 4] = [(); core::mem::offset_of!(qsee_apps_region_info_ireq, addr)];
const _: [(); 8] = [(); core::mem::offset_of!(qsee_apps_region_info_ireq, size)];

// kernel-abi | clang sizeof=80 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qseecom_ce_info_req {
    pub handle: [u8; 32], // offset=0
    pub usage: u32, // offset=32
    pub unit_num: u32, // offset=36
    pub num_ce_pipe_entries: u32, // offset=40
    pub ce_pipe_entry: [qseecom_ce_pipe_entry; 3], // offset=44
}
unsafe impl Sync for qseecom_ce_info_req {}
const _: [(); 80] = [(); core::mem::size_of::<qseecom_ce_info_req>()];
const _: [(); 4] = [(); core::mem::align_of::<qseecom_ce_info_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_ce_info_req, handle)];
const _: [(); 32] = [(); core::mem::offset_of!(qseecom_ce_info_req, usage)];
const _: [(); 36] = [(); core::mem::offset_of!(qseecom_ce_info_req, unit_num)];
const _: [(); 40] = [(); core::mem::offset_of!(qseecom_ce_info_req, num_ce_pipe_entries)];
const _: [(); 44] = [(); core::mem::offset_of!(qseecom_ce_info_req, ce_pipe_entry)];

// module-local | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qseecom_ce_info_use {
    pub handle: [u8; 32], // offset=0
    pub unit_num: u32, // offset=32
    pub num_ce_pipe_entries: u32, // offset=36
    pub ce_pipe_entry: *mut qseecom_ce_pipe_entry, // offset=40
    pub alloc: bool, // offset=48
    _pad_0: [u8; 3],
    pub r#type: u32, // offset=52
}
unsafe impl Sync for qseecom_ce_info_use {}
const _: [(); 56] = [(); core::mem::size_of::<qseecom_ce_info_use>()];
const _: [(); 8] = [(); core::mem::align_of::<qseecom_ce_info_use>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_ce_info_use, handle)];
const _: [(); 32] = [(); core::mem::offset_of!(qseecom_ce_info_use, unit_num)];
const _: [(); 36] = [(); core::mem::offset_of!(qseecom_ce_info_use, num_ce_pipe_entries)];
const _: [(); 40] = [(); core::mem::offset_of!(qseecom_ce_info_use, ce_pipe_entry)];
const _: [(); 48] = [(); core::mem::offset_of!(qseecom_ce_info_use, alloc)];
const _: [(); 52] = [(); core::mem::offset_of!(qseecom_ce_info_use, r#type)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qseecom_ce_pipe_entry {
    pub valid: i32, // offset=0
    pub ce_num: u32, // offset=4
    pub ce_pipe_pair: u32, // offset=8
}
unsafe impl Sync for qseecom_ce_pipe_entry {}
const _: [(); 12] = [(); core::mem::size_of::<qseecom_ce_pipe_entry>()];
const _: [(); 4] = [(); core::mem::align_of::<qseecom_ce_pipe_entry>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_ce_pipe_entry, valid)];
const _: [(); 4] = [(); core::mem::offset_of!(qseecom_ce_pipe_entry, ce_num)];
const _: [(); 8] = [(); core::mem::offset_of!(qseecom_ce_pipe_entry, ce_pipe_pair)];

// kernel-abi | clang sizeof=68 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct qseecom_check_app_ireq {
    pub qsee_cmd_id: u32, // offset=0
    pub app_name: [u8; 64], // offset=4
}
unsafe impl Sync for qseecom_check_app_ireq {}
const _: [(); 68] = [(); core::mem::size_of::<qseecom_check_app_ireq>()];
const _: [(); 1] = [(); core::mem::align_of::<qseecom_check_app_ireq>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_check_app_ireq, qsee_cmd_id)];
const _: [(); 4] = [(); core::mem::offset_of!(qseecom_check_app_ireq, app_name)];

// module-local | clang sizeof=400 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qseecom_client_handle {
    pub app_id: u32, // offset=0
    _pad_0: [u8; 4],
    pub dmabuf: *mut dma_buf, // offset=8
    pub attach: *mut dma_buf_attachment, // offset=16
    pub sgt: *mut sg_table, // offset=24
    pub sb_virt: *mut u8, // offset=32
    pub sb_phys: u64, // offset=40
    pub sb_length: u64, // offset=48
    pub user_virt_sb_base: u64, // offset=56
    pub app_name: [u8; 64], // offset=64
    pub app_arch: u32, // offset=128
    _pad_1: [u8; 4],
    pub sec_buf_fd: [qseecom_sec_buf_fd_info; 4], // offset=136
    pub from_smcinvoke: bool, // offset=360
    _pad_2: [u8; 7],
    pub shm: qtee_shm, // offset=368
    pub unload_pending: bool, // offset=392
    pub from_loadapp: bool, // offset=393
    _pad_3: [u8; 6],
}
unsafe impl Sync for qseecom_client_handle {}
const _: [(); 400] = [(); core::mem::size_of::<qseecom_client_handle>()];
const _: [(); 8] = [(); core::mem::align_of::<qseecom_client_handle>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_client_handle, app_id)];
const _: [(); 8] = [(); core::mem::offset_of!(qseecom_client_handle, dmabuf)];
const _: [(); 16] = [(); core::mem::offset_of!(qseecom_client_handle, attach)];
const _: [(); 24] = [(); core::mem::offset_of!(qseecom_client_handle, sgt)];
const _: [(); 32] = [(); core::mem::offset_of!(qseecom_client_handle, sb_virt)];
const _: [(); 40] = [(); core::mem::offset_of!(qseecom_client_handle, sb_phys)];
const _: [(); 48] = [(); core::mem::offset_of!(qseecom_client_handle, sb_length)];
const _: [(); 56] = [(); core::mem::offset_of!(qseecom_client_handle, user_virt_sb_base)];
const _: [(); 64] = [(); core::mem::offset_of!(qseecom_client_handle, app_name)];
const _: [(); 128] = [(); core::mem::offset_of!(qseecom_client_handle, app_arch)];
const _: [(); 136] = [(); core::mem::offset_of!(qseecom_client_handle, sec_buf_fd)];
const _: [(); 360] = [(); core::mem::offset_of!(qseecom_client_handle, from_smcinvoke)];
const _: [(); 368] = [(); core::mem::offset_of!(qseecom_client_handle, shm)];
const _: [(); 392] = [(); core::mem::offset_of!(qseecom_client_handle, unload_pending)];
const _: [(); 393] = [(); core::mem::offset_of!(qseecom_client_handle, from_loadapp)];

// kernel-abi | clang sizeof=24 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct qseecom_client_listener_data_64bit_irsp {
    pub qsee_cmd_id: u32, // offset=0
    pub listener_id: u32, // offset=4
    pub status: u32, // offset=8
    pub sglistinfo_ptr: u64, // offset=12
    pub sglistinfo_len: u32, // offset=20
}
unsafe impl Sync for qseecom_client_listener_data_64bit_irsp {}
const _: [(); 24] = [(); core::mem::size_of::<qseecom_client_listener_data_64bit_irsp>()];
const _: [(); 1] = [(); core::mem::align_of::<qseecom_client_listener_data_64bit_irsp>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_client_listener_data_64bit_irsp, qsee_cmd_id)];
const _: [(); 4] = [(); core::mem::offset_of!(qseecom_client_listener_data_64bit_irsp, listener_id)];
const _: [(); 8] = [(); core::mem::offset_of!(qseecom_client_listener_data_64bit_irsp, status)];
const _: [(); 12] = [(); core::mem::offset_of!(qseecom_client_listener_data_64bit_irsp, sglistinfo_ptr)];
const _: [(); 20] = [(); core::mem::offset_of!(qseecom_client_listener_data_64bit_irsp, sglistinfo_len)];

// kernel-abi | clang sizeof=20 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct qseecom_client_listener_data_irsp {
    pub qsee_cmd_id: u32, // offset=0
    pub listener_id: u32, // offset=4
    pub status: u32, // offset=8
    pub sglistinfo_ptr: u32, // offset=12
    pub sglistinfo_len: u32, // offset=16
}
unsafe impl Sync for qseecom_client_listener_data_irsp {}
const _: [(); 20] = [(); core::mem::size_of::<qseecom_client_listener_data_irsp>()];
const _: [(); 1] = [(); core::mem::align_of::<qseecom_client_listener_data_irsp>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_client_listener_data_irsp, qsee_cmd_id)];
const _: [(); 4] = [(); core::mem::offset_of!(qseecom_client_listener_data_irsp, listener_id)];
const _: [(); 8] = [(); core::mem::offset_of!(qseecom_client_listener_data_irsp, status)];
const _: [(); 12] = [(); core::mem::offset_of!(qseecom_client_listener_data_irsp, sglistinfo_ptr)];
const _: [(); 16] = [(); core::mem::offset_of!(qseecom_client_listener_data_irsp, sglistinfo_len)];

// kernel-abi | clang sizeof=44 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct qseecom_client_send_data_64bit_ireq {
    pub qsee_cmd_id: u32, // offset=0
    pub app_id: u32, // offset=4
    pub req_ptr: u64, // offset=8
    pub req_len: u32, // offset=16
    pub rsp_ptr: u64, // offset=20
    pub rsp_len: u32, // offset=28
    pub sglistinfo_ptr: u64, // offset=32
    pub sglistinfo_len: u32, // offset=40
}
unsafe impl Sync for qseecom_client_send_data_64bit_ireq {}
const _: [(); 44] = [(); core::mem::size_of::<qseecom_client_send_data_64bit_ireq>()];
const _: [(); 1] = [(); core::mem::align_of::<qseecom_client_send_data_64bit_ireq>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_client_send_data_64bit_ireq, qsee_cmd_id)];
const _: [(); 4] = [(); core::mem::offset_of!(qseecom_client_send_data_64bit_ireq, app_id)];
const _: [(); 8] = [(); core::mem::offset_of!(qseecom_client_send_data_64bit_ireq, req_ptr)];
const _: [(); 16] = [(); core::mem::offset_of!(qseecom_client_send_data_64bit_ireq, req_len)];
const _: [(); 20] = [(); core::mem::offset_of!(qseecom_client_send_data_64bit_ireq, rsp_ptr)];
const _: [(); 28] = [(); core::mem::offset_of!(qseecom_client_send_data_64bit_ireq, rsp_len)];
const _: [(); 32] = [(); core::mem::offset_of!(qseecom_client_send_data_64bit_ireq, sglistinfo_ptr)];
const _: [(); 40] = [(); core::mem::offset_of!(qseecom_client_send_data_64bit_ireq, sglistinfo_len)];

// kernel-abi | clang sizeof=32 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct qseecom_client_send_data_ireq {
    pub qsee_cmd_id: u32, // offset=0
    pub app_id: u32, // offset=4
    pub req_ptr: u32, // offset=8
    pub req_len: u32, // offset=12
    pub rsp_ptr: u32, // offset=16
    pub rsp_len: u32, // offset=20
    pub sglistinfo_ptr: u32, // offset=24
    pub sglistinfo_len: u32, // offset=28
}
unsafe impl Sync for qseecom_client_send_data_ireq {}
const _: [(); 32] = [(); core::mem::size_of::<qseecom_client_send_data_ireq>()];
const _: [(); 1] = [(); core::mem::align_of::<qseecom_client_send_data_ireq>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_client_send_data_ireq, qsee_cmd_id)];
const _: [(); 4] = [(); core::mem::offset_of!(qseecom_client_send_data_ireq, app_id)];
const _: [(); 8] = [(); core::mem::offset_of!(qseecom_client_send_data_ireq, req_ptr)];
const _: [(); 12] = [(); core::mem::offset_of!(qseecom_client_send_data_ireq, req_len)];
const _: [(); 16] = [(); core::mem::offset_of!(qseecom_client_send_data_ireq, rsp_ptr)];
const _: [(); 20] = [(); core::mem::offset_of!(qseecom_client_send_data_ireq, rsp_len)];
const _: [(); 24] = [(); core::mem::offset_of!(qseecom_client_send_data_ireq, sglistinfo_ptr)];
const _: [(); 28] = [(); core::mem::offset_of!(qseecom_client_send_data_ireq, sglistinfo_len)];

// kernel-abi | clang sizeof=20 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct qseecom_client_send_fsm_diag_req {
    pub qsee_cmd_id: u32, // offset=0
    pub req_ptr: u32, // offset=4
    pub req_len: u32, // offset=8
    pub rsp_ptr: u32, // offset=12
    pub rsp_len: u32, // offset=16
}
unsafe impl Sync for qseecom_client_send_fsm_diag_req {}
const _: [(); 20] = [(); core::mem::size_of::<qseecom_client_send_fsm_diag_req>()];
const _: [(); 1] = [(); core::mem::align_of::<qseecom_client_send_fsm_diag_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_client_send_fsm_diag_req, qsee_cmd_id)];
const _: [(); 4] = [(); core::mem::offset_of!(qseecom_client_send_fsm_diag_req, req_ptr)];
const _: [(); 8] = [(); core::mem::offset_of!(qseecom_client_send_fsm_diag_req, req_len)];
const _: [(); 12] = [(); core::mem::offset_of!(qseecom_client_send_fsm_diag_req, rsp_ptr)];
const _: [(); 16] = [(); core::mem::offset_of!(qseecom_client_send_fsm_diag_req, rsp_len)];

// kernel-abi | clang sizeof=20 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct qseecom_client_send_service_ireq {
    pub qsee_cmd_id: u32, // offset=0
    pub key_type: u32, // offset=4
    pub req_len: u32, // offset=8
    pub rsp_ptr: u32, // offset=12
    pub rsp_len: u32, // offset=16
}
unsafe impl Sync for qseecom_client_send_service_ireq {}
const _: [(); 20] = [(); core::mem::size_of::<qseecom_client_send_service_ireq>()];
const _: [(); 1] = [(); core::mem::align_of::<qseecom_client_send_service_ireq>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_client_send_service_ireq, qsee_cmd_id)];
const _: [(); 4] = [(); core::mem::offset_of!(qseecom_client_send_service_ireq, key_type)];
const _: [(); 8] = [(); core::mem::offset_of!(qseecom_client_send_service_ireq, req_len)];
const _: [(); 12] = [(); core::mem::offset_of!(qseecom_client_send_service_ireq, rsp_ptr)];
const _: [(); 16] = [(); core::mem::offset_of!(qseecom_client_send_service_ireq, rsp_len)];

// module-local | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qseecom_clk {
    pub instance: u32, // offset=0
    _pad_0: [u8; 4],
    pub ce_core_clk: *mut clk, // offset=8
    pub ce_clk: *mut clk, // offset=16
    pub ce_core_src_clk: *mut clk, // offset=24
    pub ce_bus_clk: *mut clk, // offset=32
    pub clk_access_cnt: u32, // offset=40
    _pad_1: [u8; 4],
}
unsafe impl Sync for qseecom_clk {}
const _: [(); 48] = [(); core::mem::size_of::<qseecom_clk>()];
const _: [(); 8] = [(); core::mem::align_of::<qseecom_clk>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_clk, instance)];
const _: [(); 8] = [(); core::mem::offset_of!(qseecom_clk, ce_core_clk)];
const _: [(); 16] = [(); core::mem::offset_of!(qseecom_clk, ce_clk)];
const _: [(); 24] = [(); core::mem::offset_of!(qseecom_clk, ce_core_src_clk)];
const _: [(); 32] = [(); core::mem::offset_of!(qseecom_clk, ce_bus_clk)];
const _: [(); 40] = [(); core::mem::offset_of!(qseecom_clk, clk_access_cnt)];

// kernel-abi | clang sizeof=12 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct qseecom_command_scm_resp {
    pub result: u32, // offset=0
    pub resp_type: u32, // offset=4
    pub data: u32, // offset=8
}
unsafe impl Sync for qseecom_command_scm_resp {}
const _: [(); 12] = [(); core::mem::size_of::<qseecom_command_scm_resp>()];
const _: [(); 1] = [(); core::mem::align_of::<qseecom_command_scm_resp>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_command_scm_resp, result)];
const _: [(); 4] = [(); core::mem::offset_of!(qseecom_command_scm_resp, resp_type)];
const _: [(); 8] = [(); core::mem::offset_of!(qseecom_command_scm_resp, data)];

// kernel-abi | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct qseecom_continue_blocked_request_ireq {
    pub qsee_cmd_id: u32, // offset=0
    pub app_or_session_id: u32, // offset=4
}
unsafe impl Sync for qseecom_continue_blocked_request_ireq {}
const _: [(); 8] = [(); core::mem::size_of::<qseecom_continue_blocked_request_ireq>()];
const _: [(); 1] = [(); core::mem::align_of::<qseecom_continue_blocked_request_ireq>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_continue_blocked_request_ireq, qsee_cmd_id)];
const _: [(); 4] = [(); core::mem::offset_of!(qseecom_continue_blocked_request_ireq, app_or_session_id)];

// module-local | clang sizeof=736 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qseecom_control {
    pub registered_listener_list_head: list_head, // offset=0
    pub registered_app_list_head: list_head, // offset=16
    pub registered_app_list_lock: spinlock, // offset=32
    _pad_0: [u8; 4],
    pub registered_kclient_list_head: list_head, // offset=40
    pub registered_kclient_list_lock: spinlock, // offset=56
    _pad_1: [u8; 4],
    pub send_resp_wq: wait_queue_head, // offset=64
    pub send_resp_flag: i32, // offset=88
    pub qseos_version: u32, // offset=92
    pub qsee_version: u32, // offset=96
    _pad_2: [u8; 4],
    pub pdev: *mut device, // offset=104
    pub dev: *mut device, // offset=112
    pub driver_class: *mut class, // offset=120
    pub qseecom_device_no: u32, // offset=128
    pub whitelist_support: bool, // offset=132
    pub commonlib_loaded: bool, // offset=133
    pub commonlib64_loaded: bool, // offset=134
    pub commonlib_loaded_by_hostvm: bool, // offset=135
    pub ce_info: ce_hw_usage_info, // offset=136
    pub qsee_bw_count: i32, // offset=168
    pub qsee_sfpb_bw_count: i32, // offset=172
    pub qsee_perf_client: u32, // offset=176
    _pad_3: [u8; 4],
    pub icc_path: *mut icc_path, // offset=184
    pub avg_bw: u32, // offset=192
    pub peak_bw: u32, // offset=196
    pub qsee: qseecom_clk, // offset=200
    pub ce_drv: qseecom_clk, // offset=248
    pub support_bus_scaling: bool, // offset=296
    pub support_fde: bool, // offset=297
    pub support_pfe: bool, // offset=298
    pub fde_key_size: bool, // offset=299
    pub cumulative_mode: u32, // offset=300
    pub current_mode: u32, // offset=304
    _pad_4: [u8; 4],
    pub bw_scale_down_timer: timer_list, // offset=312
    pub bw_inactive_req_ws: work_struct, // offset=352
    pub cdev: cdev, // offset=384
    pub timer_running: bool, // offset=488
    pub no_clock_support: bool, // offset=489
    _pad_5: [u8; 2],
    pub ce_opp_freq_hz: u32, // offset=492
    pub appsbl_qseecom_support: bool, // offset=496
    _pad_6: [u8; 3],
    pub qsee_reentrancy_support: u32, // offset=500
    pub enable_key_wrap_in_ks: bool, // offset=504
    _pad_7: [u8; 3],
    pub app_block_ref_cnt: u32, // offset=508
    pub app_block_wq: wait_queue_head, // offset=512
    pub qseecom_state: atomic_t, // offset=536
    pub is_apps_region_protected: i32, // offset=540
    pub smcinvoke_support: bool, // offset=544
    _pad_8: [u8; 7],
    pub qseecom_bridge_handle: u64, // offset=552
    pub ta_bridge_handle: u64, // offset=560
    pub user_contig_bridge_handle: u64, // offset=568
    pub unregister_lsnr_pending_list_head: list_head, // offset=576
    pub register_lsnr_pending_wq: wait_queue_head, // offset=592
    pub unregister_lsnr_kthread_task: *mut task_struct, // offset=616
    pub unregister_lsnr_kthread_wq: wait_queue_head, // offset=624
    pub unregister_lsnr_kthread_work_pending: atomic_t, // offset=648
    _pad_9: [u8; 4],
    pub unload_app_pending_list_head: list_head, // offset=656
    pub unload_app_kthread_task: *mut task_struct, // offset=672
    pub reboot_nb: notifier_block, // offset=680
    pub unload_app_kthread_wq: wait_queue_head, // offset=704
    pub unload_app_kthread_state: atomic_t, // offset=728
    pub no_user_contig_mem_support: bool, // offset=732
    _pad_10: [u8; 3],
}
unsafe impl Sync for qseecom_control {}
const _: [(); 736] = [(); core::mem::size_of::<qseecom_control>()];
const _: [(); 8] = [(); core::mem::align_of::<qseecom_control>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_control, registered_listener_list_head)];
const _: [(); 16] = [(); core::mem::offset_of!(qseecom_control, registered_app_list_head)];
const _: [(); 32] = [(); core::mem::offset_of!(qseecom_control, registered_app_list_lock)];
const _: [(); 40] = [(); core::mem::offset_of!(qseecom_control, registered_kclient_list_head)];
const _: [(); 56] = [(); core::mem::offset_of!(qseecom_control, registered_kclient_list_lock)];
const _: [(); 64] = [(); core::mem::offset_of!(qseecom_control, send_resp_wq)];
const _: [(); 88] = [(); core::mem::offset_of!(qseecom_control, send_resp_flag)];
const _: [(); 92] = [(); core::mem::offset_of!(qseecom_control, qseos_version)];
const _: [(); 96] = [(); core::mem::offset_of!(qseecom_control, qsee_version)];
const _: [(); 104] = [(); core::mem::offset_of!(qseecom_control, pdev)];
const _: [(); 112] = [(); core::mem::offset_of!(qseecom_control, dev)];
const _: [(); 120] = [(); core::mem::offset_of!(qseecom_control, driver_class)];
const _: [(); 128] = [(); core::mem::offset_of!(qseecom_control, qseecom_device_no)];
const _: [(); 132] = [(); core::mem::offset_of!(qseecom_control, whitelist_support)];
const _: [(); 133] = [(); core::mem::offset_of!(qseecom_control, commonlib_loaded)];
const _: [(); 134] = [(); core::mem::offset_of!(qseecom_control, commonlib64_loaded)];
const _: [(); 135] = [(); core::mem::offset_of!(qseecom_control, commonlib_loaded_by_hostvm)];
const _: [(); 136] = [(); core::mem::offset_of!(qseecom_control, ce_info)];
const _: [(); 168] = [(); core::mem::offset_of!(qseecom_control, qsee_bw_count)];
const _: [(); 172] = [(); core::mem::offset_of!(qseecom_control, qsee_sfpb_bw_count)];
const _: [(); 176] = [(); core::mem::offset_of!(qseecom_control, qsee_perf_client)];
const _: [(); 184] = [(); core::mem::offset_of!(qseecom_control, icc_path)];
const _: [(); 192] = [(); core::mem::offset_of!(qseecom_control, avg_bw)];
const _: [(); 196] = [(); core::mem::offset_of!(qseecom_control, peak_bw)];
const _: [(); 200] = [(); core::mem::offset_of!(qseecom_control, qsee)];
const _: [(); 248] = [(); core::mem::offset_of!(qseecom_control, ce_drv)];
const _: [(); 296] = [(); core::mem::offset_of!(qseecom_control, support_bus_scaling)];
const _: [(); 297] = [(); core::mem::offset_of!(qseecom_control, support_fde)];
const _: [(); 298] = [(); core::mem::offset_of!(qseecom_control, support_pfe)];
const _: [(); 299] = [(); core::mem::offset_of!(qseecom_control, fde_key_size)];
const _: [(); 300] = [(); core::mem::offset_of!(qseecom_control, cumulative_mode)];
const _: [(); 304] = [(); core::mem::offset_of!(qseecom_control, current_mode)];
const _: [(); 312] = [(); core::mem::offset_of!(qseecom_control, bw_scale_down_timer)];
const _: [(); 352] = [(); core::mem::offset_of!(qseecom_control, bw_inactive_req_ws)];
const _: [(); 384] = [(); core::mem::offset_of!(qseecom_control, cdev)];
const _: [(); 488] = [(); core::mem::offset_of!(qseecom_control, timer_running)];
const _: [(); 489] = [(); core::mem::offset_of!(qseecom_control, no_clock_support)];
const _: [(); 492] = [(); core::mem::offset_of!(qseecom_control, ce_opp_freq_hz)];
const _: [(); 496] = [(); core::mem::offset_of!(qseecom_control, appsbl_qseecom_support)];
const _: [(); 500] = [(); core::mem::offset_of!(qseecom_control, qsee_reentrancy_support)];
const _: [(); 504] = [(); core::mem::offset_of!(qseecom_control, enable_key_wrap_in_ks)];
const _: [(); 508] = [(); core::mem::offset_of!(qseecom_control, app_block_ref_cnt)];
const _: [(); 512] = [(); core::mem::offset_of!(qseecom_control, app_block_wq)];
const _: [(); 536] = [(); core::mem::offset_of!(qseecom_control, qseecom_state)];
const _: [(); 540] = [(); core::mem::offset_of!(qseecom_control, is_apps_region_protected)];
const _: [(); 544] = [(); core::mem::offset_of!(qseecom_control, smcinvoke_support)];
const _: [(); 552] = [(); core::mem::offset_of!(qseecom_control, qseecom_bridge_handle)];
const _: [(); 560] = [(); core::mem::offset_of!(qseecom_control, ta_bridge_handle)];
const _: [(); 568] = [(); core::mem::offset_of!(qseecom_control, user_contig_bridge_handle)];
const _: [(); 576] = [(); core::mem::offset_of!(qseecom_control, unregister_lsnr_pending_list_head)];
const _: [(); 592] = [(); core::mem::offset_of!(qseecom_control, register_lsnr_pending_wq)];
const _: [(); 616] = [(); core::mem::offset_of!(qseecom_control, unregister_lsnr_kthread_task)];
const _: [(); 624] = [(); core::mem::offset_of!(qseecom_control, unregister_lsnr_kthread_wq)];
const _: [(); 648] = [(); core::mem::offset_of!(qseecom_control, unregister_lsnr_kthread_work_pending)];
const _: [(); 656] = [(); core::mem::offset_of!(qseecom_control, unload_app_pending_list_head)];
const _: [(); 672] = [(); core::mem::offset_of!(qseecom_control, unload_app_kthread_task)];
const _: [(); 680] = [(); core::mem::offset_of!(qseecom_control, reboot_nb)];
const _: [(); 704] = [(); core::mem::offset_of!(qseecom_control, unload_app_kthread_wq)];
const _: [(); 728] = [(); core::mem::offset_of!(qseecom_control, unload_app_kthread_state)];
const _: [(); 732] = [(); core::mem::offset_of!(qseecom_control, no_user_contig_mem_support)];

// kernel-abi | clang sizeof=36 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qseecom_create_key_req {
    pub hash32: [u8; 32], // offset=0
    pub usage: u32, // offset=32
}
unsafe impl Sync for qseecom_create_key_req {}
const _: [(); 36] = [(); core::mem::size_of::<qseecom_create_key_req>()];
const _: [(); 4] = [(); core::mem::align_of::<qseecom_create_key_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_create_key_req, hash32)];
const _: [(); 32] = [(); core::mem::offset_of!(qseecom_create_key_req, usage)];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qseecom_crypto_info {
    pub unit_num: u32, // offset=0
    pub ce: u32, // offset=4
    pub pipe_pair: u32, // offset=8
}
unsafe impl Sync for qseecom_crypto_info {}
const _: [(); 12] = [(); core::mem::size_of::<qseecom_crypto_info>()];
const _: [(); 4] = [(); core::mem::align_of::<qseecom_crypto_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_crypto_info, unit_num)];
const _: [(); 4] = [(); core::mem::offset_of!(qseecom_crypto_info, ce)];
const _: [(); 8] = [(); core::mem::offset_of!(qseecom_crypto_info, pipe_pair)];

// module-local | clang sizeof=496 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qseecom_dev_handle {
    pub r#type: u32, // offset=0
    _pad_0: [u8; 4],
    pub listener: qseecom_listener_handle, // offset=8
    _pad_1: [u8; 392],
    pub released: bool, // offset=408
    _pad_2: [u8; 3],
    pub abort: i32, // offset=412
    pub abort_wq: wait_queue_head, // offset=416
    pub ioctl_count: atomic_t, // offset=440
    pub perf_enabled: bool, // offset=444
    pub fast_load_enabled: bool, // offset=445
    _pad_3: [u8; 2],
    pub mode: u32, // offset=448
    _pad_4: [u8; 4],
    pub sglistinfo_ptr: *mut sglist_info, // offset=456
    pub sglistinfo_shm: qtee_shm, // offset=464
    pub sglist_cnt: u32, // offset=488
    pub use_legacy_cmd: bool, // offset=492
    _pad_5: [u8; 3],
}
unsafe impl Sync for qseecom_dev_handle {}
impl qseecom_dev_handle {
    #[inline(always)]
    pub const unsafe fn __fld_ptr_client(this: *mut Self) -> *mut qseecom_client_handle {
        (this as *mut u8).add(8) as *mut qseecom_client_handle
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_client(this: *const Self) -> qseecom_client_handle {
        core::ptr::read_unaligned((this as *const u8).add(8) as *const qseecom_client_handle)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_client(this: *mut Self, __val: qseecom_client_handle) {
        core::ptr::write_unaligned((this as *mut u8).add(8) as *mut qseecom_client_handle, __val);
    }
}
const _: [(); 496] = [(); core::mem::size_of::<qseecom_dev_handle>()];
const _: [(); 8] = [(); core::mem::align_of::<qseecom_dev_handle>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_dev_handle, r#type)];
const _: [(); 8] = [(); core::mem::offset_of!(qseecom_dev_handle, listener)];
const _: [(); 408] = [(); core::mem::offset_of!(qseecom_dev_handle, released)];
const _: [(); 412] = [(); core::mem::offset_of!(qseecom_dev_handle, abort)];
const _: [(); 416] = [(); core::mem::offset_of!(qseecom_dev_handle, abort_wq)];
const _: [(); 440] = [(); core::mem::offset_of!(qseecom_dev_handle, ioctl_count)];
const _: [(); 444] = [(); core::mem::offset_of!(qseecom_dev_handle, perf_enabled)];
const _: [(); 445] = [(); core::mem::offset_of!(qseecom_dev_handle, fast_load_enabled)];
const _: [(); 448] = [(); core::mem::offset_of!(qseecom_dev_handle, mode)];
const _: [(); 456] = [(); core::mem::offset_of!(qseecom_dev_handle, sglistinfo_ptr)];
const _: [(); 464] = [(); core::mem::offset_of!(qseecom_dev_handle, sglistinfo_shm)];
const _: [(); 488] = [(); core::mem::offset_of!(qseecom_dev_handle, sglist_cnt)];
const _: [(); 492] = [(); core::mem::offset_of!(qseecom_dev_handle, use_legacy_cmd)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qseecom_dma_buf_vmap_data {
    pub map: iosys_map, // offset=0
    pub vaddr: *mut core::ffi::c_void, // offset=16
}
unsafe impl Sync for qseecom_dma_buf_vmap_data {}
const _: [(); 24] = [(); core::mem::size_of::<qseecom_dma_buf_vmap_data>()];
const _: [(); 8] = [(); core::mem::align_of::<qseecom_dma_buf_vmap_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_dma_buf_vmap_data, map)];
const _: [(); 16] = [(); core::mem::offset_of!(qseecom_dma_buf_vmap_data, vaddr)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qseecom_handle {
    pub dev: *mut core::ffi::c_void, // offset=0
    _pad_0: [u8; 16],
}
unsafe impl Sync for qseecom_handle {}
const _: [(); 24] = [(); core::mem::size_of::<qseecom_handle>()];
const _: [(); 8] = [(); core::mem::align_of::<qseecom_handle>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_handle, dev)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qseecom_ice_data_t {
    pub flag: i32, // offset=0
}
unsafe impl Sync for qseecom_ice_data_t {}
const _: [(); 4] = [(); core::mem::size_of::<qseecom_ice_data_t>()];
const _: [(); 4] = [(); core::mem::align_of::<qseecom_ice_data_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_ice_data_t, flag)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qseecom_ion_fd_info {
    pub fd: i32, // offset=0
    pub cmd_buf_offset: u32, // offset=4
}
unsafe impl Sync for qseecom_ion_fd_info {}
const _: [(); 8] = [(); core::mem::size_of::<qseecom_ion_fd_info>()];
const _: [(); 4] = [(); core::mem::align_of::<qseecom_ion_fd_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_ion_fd_info, fd)];
const _: [(); 4] = [(); core::mem::offset_of!(qseecom_ion_fd_info, cmd_buf_offset)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qseecom_is_es_activated_req {
    pub is_activated: i32, // offset=0
}
unsafe impl Sync for qseecom_is_es_activated_req {}
const _: [(); 4] = [(); core::mem::size_of::<qseecom_is_es_activated_req>()];
const _: [(); 4] = [(); core::mem::align_of::<qseecom_is_es_activated_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_is_es_activated_req, is_activated)];

// kernel-abi | clang sizeof=72 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct qseecom_key_delete_ireq {
    pub qsee_command_id: u32, // offset=0
    pub flags: u32, // offset=4
    pub key_id: [u8; 32], // offset=8
    pub hash32: [u8; 32], // offset=40
}
unsafe impl Sync for qseecom_key_delete_ireq {}
const _: [(); 72] = [(); core::mem::size_of::<qseecom_key_delete_ireq>()];
const _: [(); 1] = [(); core::mem::align_of::<qseecom_key_delete_ireq>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_key_delete_ireq, qsee_command_id)];
const _: [(); 4] = [(); core::mem::offset_of!(qseecom_key_delete_ireq, flags)];
const _: [(); 8] = [(); core::mem::offset_of!(qseecom_key_delete_ireq, key_id)];
const _: [(); 40] = [(); core::mem::offset_of!(qseecom_key_delete_ireq, hash32)];

// kernel-abi | clang sizeof=72 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct qseecom_key_generate_ireq {
    pub qsee_command_id: u32, // offset=0
    pub flags: u32, // offset=4
    pub key_id: [u8; 32], // offset=8
    pub hash32: [u8; 32], // offset=40
}
unsafe impl Sync for qseecom_key_generate_ireq {}
const _: [(); 72] = [(); core::mem::size_of::<qseecom_key_generate_ireq>()];
const _: [(); 1] = [(); core::mem::align_of::<qseecom_key_generate_ireq>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_key_generate_ireq, qsee_command_id)];
const _: [(); 4] = [(); core::mem::offset_of!(qseecom_key_generate_ireq, flags)];
const _: [(); 8] = [(); core::mem::offset_of!(qseecom_key_generate_ireq, key_id)];
const _: [(); 40] = [(); core::mem::offset_of!(qseecom_key_generate_ireq, hash32)];

// module-local | clang sizeof=32 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qseecom_key_id_usage_desc {
    pub desc: [u8; 32], // offset=0
}
unsafe impl Sync for qseecom_key_id_usage_desc {}
const _: [(); 32] = [(); core::mem::size_of::<qseecom_key_id_usage_desc>()];
const _: [(); 1] = [(); core::mem::align_of::<qseecom_key_id_usage_desc>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_key_id_usage_desc, desc)];

// kernel-abi | clang sizeof=84 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct qseecom_key_select_ireq {
    pub qsee_command_id: u32, // offset=0
    pub ce: u32, // offset=4
    pub pipe: u32, // offset=8
    pub pipe_type: u32, // offset=12
    pub flags: u32, // offset=16
    pub key_id: [u8; 32], // offset=20
    pub hash32: [u8; 32], // offset=52
}
unsafe impl Sync for qseecom_key_select_ireq {}
const _: [(); 84] = [(); core::mem::size_of::<qseecom_key_select_ireq>()];
const _: [(); 1] = [(); core::mem::align_of::<qseecom_key_select_ireq>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_key_select_ireq, qsee_command_id)];
const _: [(); 4] = [(); core::mem::offset_of!(qseecom_key_select_ireq, ce)];
const _: [(); 8] = [(); core::mem::offset_of!(qseecom_key_select_ireq, pipe)];
const _: [(); 12] = [(); core::mem::offset_of!(qseecom_key_select_ireq, pipe_type)];
const _: [(); 16] = [(); core::mem::offset_of!(qseecom_key_select_ireq, flags)];
const _: [(); 20] = [(); core::mem::offset_of!(qseecom_key_select_ireq, key_id)];
const _: [(); 52] = [(); core::mem::offset_of!(qseecom_key_select_ireq, hash32)];

// kernel-abi | clang sizeof=104 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct qseecom_key_userinfo_update_ireq {
    pub qsee_command_id: u32, // offset=0
    pub flags: u32, // offset=4
    pub key_id: [u8; 32], // offset=8
    pub current_hash32: [u8; 32], // offset=40
    pub new_hash32: [u8; 32], // offset=72
}
unsafe impl Sync for qseecom_key_userinfo_update_ireq {}
const _: [(); 104] = [(); core::mem::size_of::<qseecom_key_userinfo_update_ireq>()];
const _: [(); 1] = [(); core::mem::align_of::<qseecom_key_userinfo_update_ireq>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_key_userinfo_update_ireq, qsee_command_id)];
const _: [(); 4] = [(); core::mem::offset_of!(qseecom_key_userinfo_update_ireq, flags)];
const _: [(); 8] = [(); core::mem::offset_of!(qseecom_key_userinfo_update_ireq, key_id)];
const _: [(); 40] = [(); core::mem::offset_of!(qseecom_key_userinfo_update_ireq, current_hash32)];
const _: [(); 72] = [(); core::mem::offset_of!(qseecom_key_userinfo_update_ireq, new_hash32)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qseecom_listener_handle {
    pub id: u32, // offset=0
    pub register_pending: bool, // offset=4
    pub release_called: bool, // offset=5
    _pad_0: [u8; 2],
}
unsafe impl Sync for qseecom_listener_handle {}
const _: [(); 8] = [(); core::mem::size_of::<qseecom_listener_handle>()];
const _: [(); 4] = [(); core::mem::align_of::<qseecom_listener_handle>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_listener_handle, id)];
const _: [(); 4] = [(); core::mem::offset_of!(qseecom_listener_handle, register_pending)];
const _: [(); 5] = [(); core::mem::offset_of!(qseecom_listener_handle, release_called)];

// kernel-abi | clang sizeof=84 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct qseecom_load_app_64bit_ireq {
    pub qsee_cmd_id: u32, // offset=0
    pub mdt_len: u32, // offset=4
    pub img_len: u32, // offset=8
    pub phy_addr: u64, // offset=12
    pub app_name: [u8; 64], // offset=20
}
unsafe impl Sync for qseecom_load_app_64bit_ireq {}
const _: [(); 84] = [(); core::mem::size_of::<qseecom_load_app_64bit_ireq>()];
const _: [(); 1] = [(); core::mem::align_of::<qseecom_load_app_64bit_ireq>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_load_app_64bit_ireq, qsee_cmd_id)];
const _: [(); 4] = [(); core::mem::offset_of!(qseecom_load_app_64bit_ireq, mdt_len)];
const _: [(); 8] = [(); core::mem::offset_of!(qseecom_load_app_64bit_ireq, img_len)];
const _: [(); 12] = [(); core::mem::offset_of!(qseecom_load_app_64bit_ireq, phy_addr)];
const _: [(); 20] = [(); core::mem::offset_of!(qseecom_load_app_64bit_ireq, app_name)];

// kernel-abi | clang sizeof=80 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct qseecom_load_app_ireq {
    pub qsee_cmd_id: u32, // offset=0
    pub mdt_len: u32, // offset=4
    pub img_len: u32, // offset=8
    pub phy_addr: u32, // offset=12
    pub app_name: [u8; 64], // offset=16
}
unsafe impl Sync for qseecom_load_app_ireq {}
const _: [(); 80] = [(); core::mem::size_of::<qseecom_load_app_ireq>()];
const _: [(); 1] = [(); core::mem::align_of::<qseecom_load_app_ireq>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_load_app_ireq, qsee_cmd_id)];
const _: [(); 4] = [(); core::mem::offset_of!(qseecom_load_app_ireq, mdt_len)];
const _: [(); 8] = [(); core::mem::offset_of!(qseecom_load_app_ireq, img_len)];
const _: [(); 12] = [(); core::mem::offset_of!(qseecom_load_app_ireq, phy_addr)];
const _: [(); 16] = [(); core::mem::offset_of!(qseecom_load_app_ireq, app_name)];

// kernel-abi | clang sizeof=84 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qseecom_load_img_req {
    pub mdt_len: u32, // offset=0
    pub img_len: u32, // offset=4
    pub ifd_data_fd: i32, // offset=8
    pub img_name: [u8; 64], // offset=12
    pub app_arch: u32, // offset=76
    pub app_id: u32, // offset=80
}
unsafe impl Sync for qseecom_load_img_req {}
const _: [(); 84] = [(); core::mem::size_of::<qseecom_load_img_req>()];
const _: [(); 4] = [(); core::mem::align_of::<qseecom_load_img_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_load_img_req, mdt_len)];
const _: [(); 4] = [(); core::mem::offset_of!(qseecom_load_img_req, img_len)];
const _: [(); 8] = [(); core::mem::offset_of!(qseecom_load_img_req, ifd_data_fd)];
const _: [(); 12] = [(); core::mem::offset_of!(qseecom_load_img_req, img_name)];
const _: [(); 76] = [(); core::mem::offset_of!(qseecom_load_img_req, app_arch)];
const _: [(); 80] = [(); core::mem::offset_of!(qseecom_load_img_req, app_id)];

// kernel-abi | clang sizeof=20 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct qseecom_load_lib_image_64bit_ireq {
    _pad_0: [u8; 4],
    pub mdt_len: u32, // offset=4
    pub img_len: u32, // offset=8
    pub phy_addr: u64, // offset=12
}
unsafe impl Sync for qseecom_load_lib_image_64bit_ireq {}
const _: [(); 20] = [(); core::mem::size_of::<qseecom_load_lib_image_64bit_ireq>()];
const _: [(); 1] = [(); core::mem::align_of::<qseecom_load_lib_image_64bit_ireq>()];
const _: [(); 4] = [(); core::mem::offset_of!(qseecom_load_lib_image_64bit_ireq, mdt_len)];
const _: [(); 8] = [(); core::mem::offset_of!(qseecom_load_lib_image_64bit_ireq, img_len)];
const _: [(); 12] = [(); core::mem::offset_of!(qseecom_load_lib_image_64bit_ireq, phy_addr)];

// kernel-abi | clang sizeof=16 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct qseecom_load_lib_image_ireq {
    _pad_0: [u8; 4],
    pub mdt_len: u32, // offset=4
    pub img_len: u32, // offset=8
    pub phy_addr: u32, // offset=12
}
unsafe impl Sync for qseecom_load_lib_image_ireq {}
const _: [(); 16] = [(); core::mem::size_of::<qseecom_load_lib_image_ireq>()];
const _: [(); 1] = [(); core::mem::align_of::<qseecom_load_lib_image_ireq>()];
const _: [(); 4] = [(); core::mem::offset_of!(qseecom_load_lib_image_ireq, mdt_len)];
const _: [(); 8] = [(); core::mem::offset_of!(qseecom_load_lib_image_ireq, img_len)];
const _: [(); 12] = [(); core::mem::offset_of!(qseecom_load_lib_image_ireq, phy_addr)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qseecom_mdtp_cipher_dip_req {
    pub in_buf: *mut u8, // offset=0
    pub in_buf_size: u32, // offset=8
    _pad_0: [u8; 4],
    pub out_buf: *mut u8, // offset=16
    pub out_buf_size: u32, // offset=24
    pub direction: u32, // offset=28
}
unsafe impl Sync for qseecom_mdtp_cipher_dip_req {}
const _: [(); 32] = [(); core::mem::size_of::<qseecom_mdtp_cipher_dip_req>()];
const _: [(); 8] = [(); core::mem::align_of::<qseecom_mdtp_cipher_dip_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_mdtp_cipher_dip_req, in_buf)];
const _: [(); 8] = [(); core::mem::offset_of!(qseecom_mdtp_cipher_dip_req, in_buf_size)];
const _: [(); 16] = [(); core::mem::offset_of!(qseecom_mdtp_cipher_dip_req, out_buf)];
const _: [(); 24] = [(); core::mem::offset_of!(qseecom_mdtp_cipher_dip_req, out_buf_size)];
const _: [(); 28] = [(); core::mem::offset_of!(qseecom_mdtp_cipher_dip_req, direction)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qseecom_param_memref {
    pub buffer: u32, // offset=0
    pub size: u32, // offset=4
}
unsafe impl Sync for qseecom_param_memref {}
const _: [(); 8] = [(); core::mem::size_of::<qseecom_param_memref>()];
const _: [(); 4] = [(); core::mem::align_of::<qseecom_param_memref>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_param_memref, buffer)];
const _: [(); 4] = [(); core::mem::offset_of!(qseecom_param_memref, size)];

// kernel-abi | clang sizeof=72 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qseecom_qseos_app_load_query {
    pub app_name: [u8; 64], // offset=0
    pub app_id: u32, // offset=64
    pub app_arch: u32, // offset=68
}
unsafe impl Sync for qseecom_qseos_app_load_query {}
const _: [(); 72] = [(); core::mem::size_of::<qseecom_qseos_app_load_query>()];
const _: [(); 4] = [(); core::mem::align_of::<qseecom_qseos_app_load_query>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_qseos_app_load_query, app_name)];
const _: [(); 64] = [(); core::mem::offset_of!(qseecom_qseos_app_load_query, app_id)];
const _: [(); 68] = [(); core::mem::offset_of!(qseecom_qseos_app_load_query, app_arch)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qseecom_qseos_version_req {
    pub qseos_version: u32, // offset=0
}
unsafe impl Sync for qseecom_qseos_version_req {}
const _: [(); 4] = [(); core::mem::size_of::<qseecom_qseos_version_req>()];
const _: [(); 4] = [(); core::mem::align_of::<qseecom_qseos_version_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_qseos_version_req, qseos_version)];

// kernel-abi | clang sizeof=44 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct qseecom_qteec_64bit_ireq {
    _pad_0: [u8; 4],
    pub app_id: u32, // offset=4
    pub req_ptr: u64, // offset=8
    pub req_len: u32, // offset=16
    pub resp_ptr: u64, // offset=20
    pub resp_len: u32, // offset=28
    pub sglistinfo_ptr: u64, // offset=32
    pub sglistinfo_len: u32, // offset=40
}
unsafe impl Sync for qseecom_qteec_64bit_ireq {}
const _: [(); 44] = [(); core::mem::size_of::<qseecom_qteec_64bit_ireq>()];
const _: [(); 1] = [(); core::mem::align_of::<qseecom_qteec_64bit_ireq>()];
const _: [(); 4] = [(); core::mem::offset_of!(qseecom_qteec_64bit_ireq, app_id)];
const _: [(); 8] = [(); core::mem::offset_of!(qseecom_qteec_64bit_ireq, req_ptr)];
const _: [(); 16] = [(); core::mem::offset_of!(qseecom_qteec_64bit_ireq, req_len)];
const _: [(); 20] = [(); core::mem::offset_of!(qseecom_qteec_64bit_ireq, resp_ptr)];
const _: [(); 28] = [(); core::mem::offset_of!(qseecom_qteec_64bit_ireq, resp_len)];
const _: [(); 32] = [(); core::mem::offset_of!(qseecom_qteec_64bit_ireq, sglistinfo_ptr)];
const _: [(); 40] = [(); core::mem::offset_of!(qseecom_qteec_64bit_ireq, sglistinfo_len)];

// kernel-abi | clang sizeof=32 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct qseecom_qteec_ireq {
    _pad_0: [u8; 4],
    pub app_id: u32, // offset=4
    pub req_ptr: u32, // offset=8
    pub req_len: u32, // offset=12
    pub resp_ptr: u32, // offset=16
    pub resp_len: u32, // offset=20
    pub sglistinfo_ptr: u32, // offset=24
    pub sglistinfo_len: u32, // offset=28
}
unsafe impl Sync for qseecom_qteec_ireq {}
const _: [(); 32] = [(); core::mem::size_of::<qseecom_qteec_ireq>()];
const _: [(); 1] = [(); core::mem::align_of::<qseecom_qteec_ireq>()];
const _: [(); 4] = [(); core::mem::offset_of!(qseecom_qteec_ireq, app_id)];
const _: [(); 8] = [(); core::mem::offset_of!(qseecom_qteec_ireq, req_ptr)];
const _: [(); 12] = [(); core::mem::offset_of!(qseecom_qteec_ireq, req_len)];
const _: [(); 16] = [(); core::mem::offset_of!(qseecom_qteec_ireq, resp_ptr)];
const _: [(); 20] = [(); core::mem::offset_of!(qseecom_qteec_ireq, resp_len)];
const _: [(); 24] = [(); core::mem::offset_of!(qseecom_qteec_ireq, sglistinfo_ptr)];
const _: [(); 28] = [(); core::mem::offset_of!(qseecom_qteec_ireq, sglistinfo_len)];

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qseecom_qteec_modfd_req {
    pub req_ptr: *mut core::ffi::c_void, // offset=0
    pub req_len: u32, // offset=8
    _pad_0: [u8; 4],
    pub resp_ptr: *mut core::ffi::c_void, // offset=16
    pub resp_len: u32, // offset=24
    pub ifd_data: [qseecom_ion_fd_info; 4], // offset=28
    _pad_1: [u8; 4],
}
unsafe impl Sync for qseecom_qteec_modfd_req {}
const _: [(); 64] = [(); core::mem::size_of::<qseecom_qteec_modfd_req>()];
const _: [(); 8] = [(); core::mem::align_of::<qseecom_qteec_modfd_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_qteec_modfd_req, req_ptr)];
const _: [(); 8] = [(); core::mem::offset_of!(qseecom_qteec_modfd_req, req_len)];
const _: [(); 16] = [(); core::mem::offset_of!(qseecom_qteec_modfd_req, resp_ptr)];
const _: [(); 24] = [(); core::mem::offset_of!(qseecom_qteec_modfd_req, resp_len)];
const _: [(); 28] = [(); core::mem::offset_of!(qseecom_qteec_modfd_req, ifd_data)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qseecom_qteec_req {
    pub req_ptr: *mut core::ffi::c_void, // offset=0
    pub req_len: u32, // offset=8
    _pad_0: [u8; 4],
    pub resp_ptr: *mut core::ffi::c_void, // offset=16
    pub resp_len: u32, // offset=24
    _pad_1: [u8; 4],
}
unsafe impl Sync for qseecom_qteec_req {}
const _: [(); 32] = [(); core::mem::size_of::<qseecom_qteec_req>()];
const _: [(); 8] = [(); core::mem::align_of::<qseecom_qteec_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_qteec_req, req_ptr)];
const _: [(); 8] = [(); core::mem::offset_of!(qseecom_qteec_req, req_len)];
const _: [(); 16] = [(); core::mem::offset_of!(qseecom_qteec_req, resp_ptr)];
const _: [(); 24] = [(); core::mem::offset_of!(qseecom_qteec_req, resp_len)];

// kernel-abi | clang sizeof=20 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct qseecom_register_listener_64bit_ireq {
    pub qsee_cmd_id: u32, // offset=0
    pub listener_id: u32, // offset=4
    pub sb_ptr: u64, // offset=8
    pub sb_len: u32, // offset=16
}
unsafe impl Sync for qseecom_register_listener_64bit_ireq {}
const _: [(); 20] = [(); core::mem::size_of::<qseecom_register_listener_64bit_ireq>()];
const _: [(); 1] = [(); core::mem::align_of::<qseecom_register_listener_64bit_ireq>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_register_listener_64bit_ireq, qsee_cmd_id)];
const _: [(); 4] = [(); core::mem::offset_of!(qseecom_register_listener_64bit_ireq, listener_id)];
const _: [(); 8] = [(); core::mem::offset_of!(qseecom_register_listener_64bit_ireq, sb_ptr)];
const _: [(); 16] = [(); core::mem::offset_of!(qseecom_register_listener_64bit_ireq, sb_len)];

// kernel-abi | clang sizeof=16 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct qseecom_register_listener_ireq {
    pub qsee_cmd_id: u32, // offset=0
    pub listener_id: u32, // offset=4
    pub sb_ptr: u32, // offset=8
    pub sb_len: u32, // offset=12
}
unsafe impl Sync for qseecom_register_listener_ireq {}
const _: [(); 16] = [(); core::mem::size_of::<qseecom_register_listener_ireq>()];
const _: [(); 1] = [(); core::mem::align_of::<qseecom_register_listener_ireq>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_register_listener_ireq, qsee_cmd_id)];
const _: [(); 4] = [(); core::mem::offset_of!(qseecom_register_listener_ireq, listener_id)];
const _: [(); 8] = [(); core::mem::offset_of!(qseecom_register_listener_ireq, sb_ptr)];
const _: [(); 12] = [(); core::mem::offset_of!(qseecom_register_listener_ireq, sb_len)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qseecom_register_listener_req {
    pub listener_id: u32, // offset=0
    pub ifd_data_fd: i32, // offset=4
    pub virt_sb_base: *mut core::ffi::c_void, // offset=8
    pub sb_size: u32, // offset=16
    _pad_0: [u8; 4],
}
unsafe impl Sync for qseecom_register_listener_req {}
const _: [(); 24] = [(); core::mem::size_of::<qseecom_register_listener_req>()];
const _: [(); 8] = [(); core::mem::align_of::<qseecom_register_listener_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_register_listener_req, listener_id)];
const _: [(); 4] = [(); core::mem::offset_of!(qseecom_register_listener_req, ifd_data_fd)];
const _: [(); 8] = [(); core::mem::offset_of!(qseecom_register_listener_req, virt_sb_base)];
const _: [(); 16] = [(); core::mem::offset_of!(qseecom_register_listener_req, sb_size)];

// module-local | clang sizeof=104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qseecom_registered_app_list {
    pub list: list_head, // offset=0
    pub app_id: u32, // offset=16
    pub ref_cnt: u32, // offset=20
    pub app_name: [u8; 64], // offset=24
    pub app_arch: u32, // offset=88
    pub app_blocked: bool, // offset=92
    _pad_0: [u8; 3],
    pub check_block: u32, // offset=96
    pub blocked_on_listener_id: u32, // offset=100
}
unsafe impl Sync for qseecom_registered_app_list {}
const _: [(); 104] = [(); core::mem::size_of::<qseecom_registered_app_list>()];
const _: [(); 8] = [(); core::mem::align_of::<qseecom_registered_app_list>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_registered_app_list, list)];
const _: [(); 16] = [(); core::mem::offset_of!(qseecom_registered_app_list, app_id)];
const _: [(); 20] = [(); core::mem::offset_of!(qseecom_registered_app_list, ref_cnt)];
const _: [(); 24] = [(); core::mem::offset_of!(qseecom_registered_app_list, app_name)];
const _: [(); 88] = [(); core::mem::offset_of!(qseecom_registered_app_list, app_arch)];
const _: [(); 92] = [(); core::mem::offset_of!(qseecom_registered_app_list, app_blocked)];
const _: [(); 96] = [(); core::mem::offset_of!(qseecom_registered_app_list, check_block)];
const _: [(); 100] = [(); core::mem::offset_of!(qseecom_registered_app_list, blocked_on_listener_id)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qseecom_registered_kclient_list {
    pub list: list_head, // offset=0
    pub handle: *mut qseecom_handle, // offset=16
}
unsafe impl Sync for qseecom_registered_kclient_list {}
const _: [(); 24] = [(); core::mem::size_of::<qseecom_registered_kclient_list>()];
const _: [(); 8] = [(); core::mem::align_of::<qseecom_registered_kclient_list>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_registered_kclient_list, list)];
const _: [(); 16] = [(); core::mem::offset_of!(qseecom_registered_kclient_list, handle)];

// module-local | clang sizeof=208 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qseecom_registered_listener_list {
    pub list: list_head, // offset=0
    pub svc: qseecom_register_listener_req, // offset=16
    pub user_virt_sb_base: *mut core::ffi::c_void, // offset=40
    pub dmabuf: *mut dma_buf, // offset=48
    pub attach: *mut dma_buf_attachment, // offset=56
    pub sgt: *mut sg_table, // offset=64
    pub sb_virt: *mut u8, // offset=72
    pub sb_phys: u64, // offset=80
    pub sb_length: u64, // offset=88
    pub rcv_req_wq: wait_queue_head, // offset=96
    pub rcv_req_flag: i32, // offset=120
    pub send_resp_flag: i32, // offset=124
    pub listener_in_use: bool, // offset=128
    _pad_0: [u8; 7],
    pub listener_block_app_wq: wait_queue_head, // offset=136
    pub sglistinfo_ptr: *mut sglist_info, // offset=160
    pub sglistinfo_shm: qtee_shm, // offset=168
    pub sglist_cnt: u32, // offset=192
    pub abort: i32, // offset=196
    pub unregister_pending: bool, // offset=200
    _pad_1: [u8; 7],
}
unsafe impl Sync for qseecom_registered_listener_list {}
const _: [(); 208] = [(); core::mem::size_of::<qseecom_registered_listener_list>()];
const _: [(); 8] = [(); core::mem::align_of::<qseecom_registered_listener_list>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_registered_listener_list, list)];
const _: [(); 16] = [(); core::mem::offset_of!(qseecom_registered_listener_list, svc)];
const _: [(); 40] = [(); core::mem::offset_of!(qseecom_registered_listener_list, user_virt_sb_base)];
const _: [(); 48] = [(); core::mem::offset_of!(qseecom_registered_listener_list, dmabuf)];
const _: [(); 56] = [(); core::mem::offset_of!(qseecom_registered_listener_list, attach)];
const _: [(); 64] = [(); core::mem::offset_of!(qseecom_registered_listener_list, sgt)];
const _: [(); 72] = [(); core::mem::offset_of!(qseecom_registered_listener_list, sb_virt)];
const _: [(); 80] = [(); core::mem::offset_of!(qseecom_registered_listener_list, sb_phys)];
const _: [(); 88] = [(); core::mem::offset_of!(qseecom_registered_listener_list, sb_length)];
const _: [(); 96] = [(); core::mem::offset_of!(qseecom_registered_listener_list, rcv_req_wq)];
const _: [(); 120] = [(); core::mem::offset_of!(qseecom_registered_listener_list, rcv_req_flag)];
const _: [(); 124] = [(); core::mem::offset_of!(qseecom_registered_listener_list, send_resp_flag)];
const _: [(); 128] = [(); core::mem::offset_of!(qseecom_registered_listener_list, listener_in_use)];
const _: [(); 136] = [(); core::mem::offset_of!(qseecom_registered_listener_list, listener_block_app_wq)];
const _: [(); 160] = [(); core::mem::offset_of!(qseecom_registered_listener_list, sglistinfo_ptr)];
const _: [(); 168] = [(); core::mem::offset_of!(qseecom_registered_listener_list, sglistinfo_shm)];
const _: [(); 192] = [(); core::mem::offset_of!(qseecom_registered_listener_list, sglist_cnt)];
const _: [(); 196] = [(); core::mem::offset_of!(qseecom_registered_listener_list, abort)];
const _: [(); 200] = [(); core::mem::offset_of!(qseecom_registered_listener_list, unregister_pending)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qseecom_rpmb_provision_key {
    pub key_type: u32, // offset=0
}
unsafe impl Sync for qseecom_rpmb_provision_key {}
const _: [(); 4] = [(); core::mem::size_of::<qseecom_rpmb_provision_key>()];
const _: [(); 4] = [(); core::mem::align_of::<qseecom_rpmb_provision_key>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_rpmb_provision_key, key_type)];

// kernel-abi | clang sizeof=36 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qseecom_save_partition_hash_req {
    pub partition_id: i32, // offset=0
    pub digest: [u8; 32], // offset=4
}
unsafe impl Sync for qseecom_save_partition_hash_req {}
const _: [(); 36] = [(); core::mem::size_of::<qseecom_save_partition_hash_req>()];
const _: [(); 4] = [(); core::mem::align_of::<qseecom_save_partition_hash_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_save_partition_hash_req, partition_id)];
const _: [(); 4] = [(); core::mem::offset_of!(qseecom_save_partition_hash_req, digest)];

// kernel-abi | clang sizeof=112 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qseecom_scm_desc {
    pub arginfo: u32, // offset=0
    _pad_0: [u8; 4],
    pub args: [u64; 10], // offset=8
    pub ret: [u64; 3], // offset=88
}
unsafe impl Sync for qseecom_scm_desc {}
const _: [(); 112] = [(); core::mem::size_of::<qseecom_scm_desc>()];
const _: [(); 8] = [(); core::mem::align_of::<qseecom_scm_desc>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_scm_desc, arginfo)];
const _: [(); 8] = [(); core::mem::offset_of!(qseecom_scm_desc, args)];
const _: [(); 88] = [(); core::mem::offset_of!(qseecom_scm_desc, ret)];

// module-local | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qseecom_sec_buf_fd_info {
    pub is_sec_buf_fd: bool, // offset=0
    _pad_0: [u8; 7],
    pub size: u64, // offset=8
    pub vbase: *mut core::ffi::c_void, // offset=16
    pub pbase: u64, // offset=24
    pub shm: qtee_shm, // offset=32
}
unsafe impl Sync for qseecom_sec_buf_fd_info {}
const _: [(); 56] = [(); core::mem::size_of::<qseecom_sec_buf_fd_info>()];
const _: [(); 8] = [(); core::mem::align_of::<qseecom_sec_buf_fd_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_sec_buf_fd_info, is_sec_buf_fd)];
const _: [(); 8] = [(); core::mem::offset_of!(qseecom_sec_buf_fd_info, size)];
const _: [(); 16] = [(); core::mem::offset_of!(qseecom_sec_buf_fd_info, vbase)];
const _: [(); 24] = [(); core::mem::offset_of!(qseecom_sec_buf_fd_info, pbase)];
const _: [(); 32] = [(); core::mem::offset_of!(qseecom_sec_buf_fd_info, shm)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qseecom_send_cmd_req {
    pub cmd_req_buf: *mut core::ffi::c_void, // offset=0
    pub cmd_req_len: u32, // offset=8
    _pad_0: [u8; 4],
    pub resp_buf: *mut core::ffi::c_void, // offset=16
    pub resp_len: u32, // offset=24
    _pad_1: [u8; 4],
}
unsafe impl Sync for qseecom_send_cmd_req {}
const _: [(); 32] = [(); core::mem::size_of::<qseecom_send_cmd_req>()];
const _: [(); 8] = [(); core::mem::align_of::<qseecom_send_cmd_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_send_cmd_req, cmd_req_buf)];
const _: [(); 8] = [(); core::mem::offset_of!(qseecom_send_cmd_req, cmd_req_len)];
const _: [(); 16] = [(); core::mem::offset_of!(qseecom_send_cmd_req, resp_buf)];
const _: [(); 24] = [(); core::mem::offset_of!(qseecom_send_cmd_req, resp_len)];

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qseecom_send_modfd_cmd_req {
    pub cmd_req_buf: *mut core::ffi::c_void, // offset=0
    pub cmd_req_len: u32, // offset=8
    _pad_0: [u8; 4],
    pub resp_buf: *mut core::ffi::c_void, // offset=16
    pub resp_len: u32, // offset=24
    pub ifd_data: [qseecom_ion_fd_info; 4], // offset=28
    _pad_1: [u8; 4],
}
unsafe impl Sync for qseecom_send_modfd_cmd_req {}
const _: [(); 64] = [(); core::mem::size_of::<qseecom_send_modfd_cmd_req>()];
const _: [(); 8] = [(); core::mem::align_of::<qseecom_send_modfd_cmd_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_send_modfd_cmd_req, cmd_req_buf)];
const _: [(); 8] = [(); core::mem::offset_of!(qseecom_send_modfd_cmd_req, cmd_req_len)];
const _: [(); 16] = [(); core::mem::offset_of!(qseecom_send_modfd_cmd_req, resp_buf)];
const _: [(); 24] = [(); core::mem::offset_of!(qseecom_send_modfd_cmd_req, resp_len)];
const _: [(); 28] = [(); core::mem::offset_of!(qseecom_send_modfd_cmd_req, ifd_data)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qseecom_send_modfd_listener_resp {
    pub resp_buf_ptr: *mut core::ffi::c_void, // offset=0
    pub resp_len: u32, // offset=8
    pub ifd_data: [qseecom_ion_fd_info; 4], // offset=12
    _pad_0: [u8; 4],
}
unsafe impl Sync for qseecom_send_modfd_listener_resp {}
const _: [(); 48] = [(); core::mem::size_of::<qseecom_send_modfd_listener_resp>()];
const _: [(); 8] = [(); core::mem::align_of::<qseecom_send_modfd_listener_resp>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_send_modfd_listener_resp, resp_buf_ptr)];
const _: [(); 8] = [(); core::mem::offset_of!(qseecom_send_modfd_listener_resp, resp_len)];
const _: [(); 12] = [(); core::mem::offset_of!(qseecom_send_modfd_listener_resp, ifd_data)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qseecom_send_svc_cmd_req {
    pub cmd_id: u32, // offset=0
    _pad_0: [u8; 4],
    pub cmd_req_buf: *mut core::ffi::c_void, // offset=8
    pub cmd_req_len: u32, // offset=16
    _pad_1: [u8; 4],
    pub resp_buf: *mut core::ffi::c_void, // offset=24
    pub resp_len: u32, // offset=32
    _pad_2: [u8; 4],
}
unsafe impl Sync for qseecom_send_svc_cmd_req {}
const _: [(); 40] = [(); core::mem::size_of::<qseecom_send_svc_cmd_req>()];
const _: [(); 8] = [(); core::mem::align_of::<qseecom_send_svc_cmd_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_send_svc_cmd_req, cmd_id)];
const _: [(); 8] = [(); core::mem::offset_of!(qseecom_send_svc_cmd_req, cmd_req_buf)];
const _: [(); 16] = [(); core::mem::offset_of!(qseecom_send_svc_cmd_req, cmd_req_len)];
const _: [(); 24] = [(); core::mem::offset_of!(qseecom_send_svc_cmd_req, resp_buf)];
const _: [(); 32] = [(); core::mem::offset_of!(qseecom_send_svc_cmd_req, resp_len)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qseecom_set_sb_mem_param_req {
    pub ifd_data_fd: i32, // offset=0
    _pad_0: [u8; 4],
    pub virt_sb_base: *mut core::ffi::c_void, // offset=8
    pub sb_len: u32, // offset=16
    _pad_1: [u8; 4],
}
unsafe impl Sync for qseecom_set_sb_mem_param_req {}
const _: [(); 24] = [(); core::mem::size_of::<qseecom_set_sb_mem_param_req>()];
const _: [(); 8] = [(); core::mem::align_of::<qseecom_set_sb_mem_param_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_set_sb_mem_param_req, ifd_data_fd)];
const _: [(); 8] = [(); core::mem::offset_of!(qseecom_set_sb_mem_param_req, virt_sb_base)];
const _: [(); 16] = [(); core::mem::offset_of!(qseecom_set_sb_mem_param_req, sb_len)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qseecom_sg_entry {
    pub phys_addr: u32, // offset=0
    pub len: u32, // offset=4
}
unsafe impl Sync for qseecom_sg_entry {}
const _: [(); 8] = [(); core::mem::size_of::<qseecom_sg_entry>()];
const _: [(); 4] = [(); core::mem::align_of::<qseecom_sg_entry>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_sg_entry, phys_addr)];
const _: [(); 4] = [(); core::mem::offset_of!(qseecom_sg_entry, len)];

// kernel-abi | clang sizeof=12 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct qseecom_sg_entry_64bit {
    pub phys_addr: u64, // offset=0
    pub len: u32, // offset=8
}
unsafe impl Sync for qseecom_sg_entry_64bit {}
const _: [(); 12] = [(); core::mem::size_of::<qseecom_sg_entry_64bit>()];
const _: [(); 1] = [(); core::mem::align_of::<qseecom_sg_entry_64bit>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_sg_entry_64bit, phys_addr)];
const _: [(); 8] = [(); core::mem::offset_of!(qseecom_sg_entry_64bit, len)];

// module-local | clang sizeof=28 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct qseecom_sg_list_buf_hdr_64bit {
    pub blank_entry: qseecom_sg_entry_64bit, // offset=0
    pub version: u32, // offset=12
    pub new_buf_phys_addr: u64, // offset=16
    pub nents_total: u32, // offset=24
}
unsafe impl Sync for qseecom_sg_list_buf_hdr_64bit {}
const _: [(); 28] = [(); core::mem::size_of::<qseecom_sg_list_buf_hdr_64bit>()];
const _: [(); 1] = [(); core::mem::align_of::<qseecom_sg_list_buf_hdr_64bit>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_sg_list_buf_hdr_64bit, blank_entry)];
const _: [(); 12] = [(); core::mem::offset_of!(qseecom_sg_list_buf_hdr_64bit, version)];
const _: [(); 16] = [(); core::mem::offset_of!(qseecom_sg_list_buf_hdr_64bit, new_buf_phys_addr)];
const _: [(); 24] = [(); core::mem::offset_of!(qseecom_sg_list_buf_hdr_64bit, nents_total)];

// kernel-abi | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct qseecom_unload_app_ireq {
    pub qsee_cmd_id: u32, // offset=0
    pub app_id: u32, // offset=4
}
unsafe impl Sync for qseecom_unload_app_ireq {}
const _: [(); 8] = [(); core::mem::size_of::<qseecom_unload_app_ireq>()];
const _: [(); 1] = [(); core::mem::align_of::<qseecom_unload_app_ireq>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_unload_app_ireq, qsee_cmd_id)];
const _: [(); 4] = [(); core::mem::offset_of!(qseecom_unload_app_ireq, app_id)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qseecom_unload_app_pending_list {
    pub list: list_head, // offset=0
    pub data: *mut qseecom_dev_handle, // offset=16
}
unsafe impl Sync for qseecom_unload_app_pending_list {}
const _: [(); 24] = [(); core::mem::size_of::<qseecom_unload_app_pending_list>()];
const _: [(); 8] = [(); core::mem::align_of::<qseecom_unload_app_pending_list>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_unload_app_pending_list, list)];
const _: [(); 16] = [(); core::mem::offset_of!(qseecom_unload_app_pending_list, data)];

// kernel-abi | clang sizeof=4 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct qseecom_unload_lib_image_ireq {
    pub qsee_cmd_id: u32, // offset=0
}
unsafe impl Sync for qseecom_unload_lib_image_ireq {}
const _: [(); 4] = [(); core::mem::size_of::<qseecom_unload_lib_image_ireq>()];
const _: [(); 1] = [(); core::mem::align_of::<qseecom_unload_lib_image_ireq>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_unload_lib_image_ireq, qsee_cmd_id)];

// kernel-abi | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct qseecom_unregister_listener_ireq {
    _pad_0: [u8; 4],
    pub listener_id: u32, // offset=4
}
unsafe impl Sync for qseecom_unregister_listener_ireq {}
const _: [(); 8] = [(); core::mem::size_of::<qseecom_unregister_listener_ireq>()];
const _: [(); 1] = [(); core::mem::align_of::<qseecom_unregister_listener_ireq>()];
const _: [(); 4] = [(); core::mem::offset_of!(qseecom_unregister_listener_ireq, listener_id)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qseecom_unregister_pending_list {
    pub list: list_head, // offset=0
    pub data: *mut qseecom_dev_handle, // offset=16
}
unsafe impl Sync for qseecom_unregister_pending_list {}
const _: [(); 24] = [(); core::mem::size_of::<qseecom_unregister_pending_list>()];
const _: [(); 8] = [(); core::mem::align_of::<qseecom_unregister_pending_list>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_unregister_pending_list, list)];
const _: [(); 16] = [(); core::mem::offset_of!(qseecom_unregister_pending_list, data)];

// kernel-abi | clang sizeof=68 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qseecom_update_key_userinfo_req {
    pub current_hash32: [u8; 32], // offset=0
    pub new_hash32: [u8; 32], // offset=32
    pub usage: u32, // offset=64
}
unsafe impl Sync for qseecom_update_key_userinfo_req {}
const _: [(); 68] = [(); core::mem::size_of::<qseecom_update_key_userinfo_req>()];
const _: [(); 4] = [(); core::mem::align_of::<qseecom_update_key_userinfo_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_update_key_userinfo_req, current_hash32)];
const _: [(); 32] = [(); core::mem::offset_of!(qseecom_update_key_userinfo_req, new_hash32)];
const _: [(); 64] = [(); core::mem::offset_of!(qseecom_update_key_userinfo_req, usage)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qseecom_wipe_key_req {
    pub usage: u32, // offset=0
    pub wipe_key_flag: i32, // offset=4
}
unsafe impl Sync for qseecom_wipe_key_req {}
const _: [(); 8] = [(); core::mem::size_of::<qseecom_wipe_key_req>()];
const _: [(); 4] = [(); core::mem::align_of::<qseecom_wipe_key_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_wipe_key_req, usage)];
const _: [(); 4] = [(); core::mem::offset_of!(qseecom_wipe_key_req, wipe_key_flag)];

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

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qtee_shm {
    pub paddr: u64, // offset=0
    pub vaddr: *mut core::ffi::c_void, // offset=8
    _pad_0: [u8; 8],
}
unsafe impl Sync for qtee_shm {}
const _: [(); 24] = [(); core::mem::size_of::<qtee_shm>()];
const _: [(); 8] = [(); core::mem::align_of::<qtee_shm>()];
const _: [(); 0] = [(); core::mem::offset_of!(qtee_shm, paddr)];
const _: [(); 8] = [(); core::mem::offset_of!(qtee_shm, vaddr)];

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

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct reserved_mem {
    _pad_0: [u8; 16],
    pub base: u64, // offset=16
    pub size: u64, // offset=24
    _pad_1: [u8; 8],
}
unsafe impl Sync for reserved_mem {}
const _: [(); 40] = [(); core::mem::size_of::<reserved_mem>()];
const _: [(); 8] = [(); core::mem::align_of::<reserved_mem>()];
const _: [(); 16] = [(); core::mem::offset_of!(reserved_mem, base)];
const _: [(); 24] = [(); core::mem::offset_of!(reserved_mem, size)];

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct resource {
    pub start: u64, // offset=0
    _pad_0: [u8; 56],
}
unsafe impl Sync for resource {}
const _: [(); 64] = [(); core::mem::size_of::<resource>()];
const _: [(); 8] = [(); core::mem::align_of::<resource>()];
const _: [(); 0] = [(); core::mem::offset_of!(resource, start)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct scatterlist {
    _pad_0: [u8; 12],
    pub length: u32, // offset=12
    pub dma_address: u64, // offset=16
    _pad_1: [u8; 8],
}
unsafe impl Sync for scatterlist {}
const _: [(); 32] = [(); core::mem::size_of::<scatterlist>()];
const _: [(); 8] = [(); core::mem::align_of::<scatterlist>()];
const _: [(); 12] = [(); core::mem::offset_of!(scatterlist, length)];
const _: [(); 16] = [(); core::mem::offset_of!(scatterlist, dma_address)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sg_table {
    pub sgl: *mut scatterlist, // offset=0
    pub nents: u32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for sg_table {}
const _: [(); 16] = [(); core::mem::size_of::<sg_table>()];
const _: [(); 8] = [(); core::mem::align_of::<sg_table>()];
const _: [(); 0] = [(); core::mem::offset_of!(sg_table, sgl)];
const _: [(); 8] = [(); core::mem::offset_of!(sg_table, nents)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sglist_info {
    pub indexAndFlags: u32, // offset=0
    pub sizeOrCount: u32, // offset=4
}
unsafe impl Sync for sglist_info {}
const _: [(); 8] = [(); core::mem::size_of::<sglist_info>()];
const _: [(); 4] = [(); core::mem::align_of::<sglist_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(sglist_info, indexAndFlags)];
const _: [(); 4] = [(); core::mem::offset_of!(sglist_info, sizeOrCount)];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct sigset_t {
    _pad_0: [u8; 8],
}
unsafe impl Sync for sigset_t {}
const _: [(); 8] = [(); core::mem::size_of::<sigset_t>()];
const _: [(); 8] = [(); core::mem::align_of::<sigset_t>()];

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
    _pad_0: [u8; 16],
    pub expires: u64, // offset=16
    _pad_1: [u8; 16],
}
unsafe impl Sync for timer_list {}
const _: [(); 40] = [(); core::mem::size_of::<timer_list>()];
const _: [(); 8] = [(); core::mem::align_of::<timer_list>()];
const _: [(); 16] = [(); core::mem::offset_of!(timer_list, expires)];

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

