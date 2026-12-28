// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum spss_firmware_type
pub const SPSS_FW_TYPE_DEV: u32 = 100 as u32;
pub const SPSS_FW_TYPE_TEST: u32 = 116 as u32;
pub const SPSS_FW_TYPE_PROD: u32 = 112 as u32;
pub const SPSS_FW_TYPE_NONE: u32 = 122 as u32;

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_1d2e772cd623 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_1d2e772cd623 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_1d2e772cd623>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_1d2e772cd623>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_652e9f1da8dd {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_652e9f1da8dd {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_652e9f1da8dd>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_652e9f1da8dd>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_8446ce08a275 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_8446ce08a275 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_8446ce08a275>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_8446ce08a275>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_93376a10d4ae {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_93376a10d4ae {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_93376a10d4ae>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_93376a10d4ae>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_cb2e6e104462 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_cb2e6e104462 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_cb2e6e104462>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_cb2e6e104462>()];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct alloc_tag {
    _pad_0: [u8; 40],
}
unsafe impl Sync for alloc_tag {}
const _: [(); 40] = [(); core::mem::size_of::<alloc_tag>()];
const _: [(); 8] = [(); core::mem::align_of::<alloc_tag>()];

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

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct completion {
    _pad_0: [u8; 32],
}
unsafe impl Sync for completion {}
const _: [(); 32] = [(); core::mem::size_of::<completion>()];
const _: [(); 8] = [(); core::mem::align_of::<completion>()];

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
    _pad_0: [u8; 72],
    pub unlocked_ioctl: Option<unsafe extern "C" fn(*mut file, u32, u64) -> i64>, // offset=80
    pub compat_ioctl: Option<unsafe extern "C" fn(*mut file, u32, u64) -> i64>, // offset=88
    _pad_1: [u8; 184],
}
unsafe impl Sync for file_operations {}
const _: [(); 280] = [(); core::mem::size_of::<file_operations>()];
const _: [(); 8] = [(); core::mem::align_of::<file_operations>()];
const _: [(); 0] = [(); core::mem::offset_of!(file_operations, owner)];
const _: [(); 80] = [(); core::mem::offset_of!(file_operations, unlocked_ioctl)];
const _: [(); 88] = [(); core::mem::offset_of!(file_operations, compat_ioctl)];

// kernel-abi | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kmalloc_token_t {
    _empty: [u8; 0],
}
unsafe impl Sync for kmalloc_token_t {}
const _: [(); 0] = [(); core::mem::size_of::<kmalloc_token_t>()];
const _: [(); 1] = [(); core::mem::align_of::<kmalloc_token_t>()];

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

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct property {
    _pad_0: [u8; 16],
    pub value: *mut core::ffi::c_void, // offset=16
    _pad_1: [u8; 80],
}
unsafe impl Sync for property {}
const _: [(); 104] = [(); core::mem::size_of::<property>()];
const _: [(); 8] = [(); core::mem::align_of::<property>()];
const _: [(); 16] = [(); core::mem::offset_of!(property, value)];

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

// kernel-abi | clang sizeof=1360 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct rproc {
    _pad_0: [u8; 1360],
}
unsafe impl Sync for rproc {}
const _: [(); 1360] = [(); core::mem::size_of::<rproc>()];
const _: [(); 8] = [(); core::mem::align_of::<rproc>()];

// kernel-abi | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct spss_ioc_is_signaled {
    pub event_id: u32, // offset=0
    pub status: u32, // offset=4
}
unsafe impl Sync for spss_ioc_is_signaled {}
const _: [(); 8] = [(); core::mem::size_of::<spss_ioc_is_signaled>()];
const _: [(); 1] = [(); core::mem::align_of::<spss_ioc_is_signaled>()];
const _: [(); 0] = [(); core::mem::offset_of!(spss_ioc_is_signaled, event_id)];
const _: [(); 4] = [(); core::mem::offset_of!(spss_ioc_is_signaled, status)];

// kernel-abi | clang sizeof=16 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct spss_ioc_set_fw_and_apps_cmac {
    pub cmac_buf_ptr: u64, // offset=0
    pub cmac_buf_size: u32, // offset=8
    pub num_of_cmacs: u32, // offset=12
}
unsafe impl Sync for spss_ioc_set_fw_and_apps_cmac {}
const _: [(); 16] = [(); core::mem::size_of::<spss_ioc_set_fw_and_apps_cmac>()];
const _: [(); 1] = [(); core::mem::align_of::<spss_ioc_set_fw_and_apps_cmac>()];
const _: [(); 0] = [(); core::mem::offset_of!(spss_ioc_set_fw_and_apps_cmac, cmac_buf_ptr)];
const _: [(); 8] = [(); core::mem::offset_of!(spss_ioc_set_fw_and_apps_cmac, cmac_buf_size)];
const _: [(); 12] = [(); core::mem::offset_of!(spss_ioc_set_fw_and_apps_cmac, num_of_cmacs)];

// kernel-abi | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct spss_ioc_signal_event {
    pub event_id: u32, // offset=0
    pub status: u32, // offset=4
}
unsafe impl Sync for spss_ioc_signal_event {}
const _: [(); 8] = [(); core::mem::size_of::<spss_ioc_signal_event>()];
const _: [(); 1] = [(); core::mem::align_of::<spss_ioc_signal_event>()];
const _: [(); 0] = [(); core::mem::offset_of!(spss_ioc_signal_event, event_id)];
const _: [(); 4] = [(); core::mem::offset_of!(spss_ioc_signal_event, status)];

// kernel-abi | clang sizeof=12 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct spss_ioc_wait_for_event {
    pub event_id: u32, // offset=0
    pub timeout_sec: u32, // offset=4
    pub status: u32, // offset=8
}
unsafe impl Sync for spss_ioc_wait_for_event {}
const _: [(); 12] = [(); core::mem::size_of::<spss_ioc_wait_for_event>()];
const _: [(); 1] = [(); core::mem::align_of::<spss_ioc_wait_for_event>()];
const _: [(); 0] = [(); core::mem::offset_of!(spss_ioc_wait_for_event, event_id)];
const _: [(); 4] = [(); core::mem::offset_of!(spss_ioc_wait_for_event, timeout_sec)];
const _: [(); 8] = [(); core::mem::offset_of!(spss_ioc_wait_for_event, status)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spss_utils_device {
    pub cdev: *mut cdev, // offset=0
    pub device_no: u32, // offset=8
    _pad_0: [u8; 4],
    pub driver_class: *mut class, // offset=16
    pub class_dev: *mut device, // offset=24
    pub pdev: *mut platform_device, // offset=32
}
unsafe impl Sync for spss_utils_device {}
const _: [(); 40] = [(); core::mem::size_of::<spss_utils_device>()];
const _: [(); 8] = [(); core::mem::align_of::<spss_utils_device>()];
const _: [(); 0] = [(); core::mem::offset_of!(spss_utils_device, cdev)];
const _: [(); 8] = [(); core::mem::offset_of!(spss_utils_device, device_no)];
const _: [(); 16] = [(); core::mem::offset_of!(spss_utils_device, driver_class)];
const _: [(); 24] = [(); core::mem::offset_of!(spss_utils_device, class_dev)];
const _: [(); 32] = [(); core::mem::offset_of!(spss_utils_device, pdev)];

