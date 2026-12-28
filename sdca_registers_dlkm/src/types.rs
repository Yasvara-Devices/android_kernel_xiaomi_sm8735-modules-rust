// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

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
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct device {
    _pad_0: [u8; 824],
}
unsafe impl Sync for device {}
const _: [(); 824] = [(); core::mem::size_of::<device>()];
const _: [(); 8] = [(); core::mem::align_of::<device>()];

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
    _pad_0: [u8; 24],
    pub read: Option<unsafe extern "C" fn(*mut file, *mut u8, u64, *mut i64) -> i64>, // offset=24
    pub write: Option<unsafe extern "C" fn(*mut file, *const u8, u64, *mut i64) -> i64>, // offset=32
    _pad_1: [u8; 64],
    pub open: Option<unsafe extern "C" fn(*mut inode, *mut file) -> i32>, // offset=104
    _pad_2: [u8; 168],
}
unsafe impl Sync for file_operations {}
const _: [(); 280] = [(); core::mem::size_of::<file_operations>()];
const _: [(); 8] = [(); core::mem::align_of::<file_operations>()];
const _: [(); 24] = [(); core::mem::offset_of!(file_operations, read)];
const _: [(); 32] = [(); core::mem::offset_of!(file_operations, write)];
const _: [(); 104] = [(); core::mem::offset_of!(file_operations, open)];

// kernel-abi | clang sizeof=560 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct inode {
    _pad_0: [u8; 560],
}
unsafe impl Sync for inode {}
const _: [(); 560] = [(); core::mem::size_of::<inode>()];
const _: [(); 8] = [(); core::mem::align_of::<inode>()];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sdca_debugfs_info {
    pub sdca_dentry: *mut dentry, // offset=0
    pub registers: *mut dentry, // offset=8
    pub address: *mut dentry, // offset=16
    pub data: *mut dentry, // offset=24
}
unsafe impl Sync for sdca_debugfs_info {}
const _: [(); 32] = [(); core::mem::size_of::<sdca_debugfs_info>()];
const _: [(); 8] = [(); core::mem::align_of::<sdca_debugfs_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(sdca_debugfs_info, sdca_dentry)];
const _: [(); 8] = [(); core::mem::offset_of!(sdca_debugfs_info, registers)];
const _: [(); 16] = [(); core::mem::offset_of!(sdca_debugfs_info, address)];
const _: [(); 24] = [(); core::mem::offset_of!(sdca_debugfs_info, data)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sdca_regdump_info {
    pub component: *mut snd_soc_component, // offset=0
    pub reg_array: *const u32, // offset=8
    pub reg_address: u32, // offset=16
    pub reg_num: i32, // offset=20
}
unsafe impl Sync for sdca_regdump_info {}
const _: [(); 24] = [(); core::mem::size_of::<sdca_regdump_info>()];
const _: [(); 8] = [(); core::mem::align_of::<sdca_regdump_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(sdca_regdump_info, component)];
const _: [(); 8] = [(); core::mem::offset_of!(sdca_regdump_info, reg_array)];
const _: [(); 16] = [(); core::mem::offset_of!(sdca_regdump_info, reg_address)];
const _: [(); 20] = [(); core::mem::offset_of!(sdca_regdump_info, reg_num)];

// kernel-abi | clang sizeof=256 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_component {
    _pad_0: [u8; 16],
    pub dev: *mut device, // offset=16
    _pad_1: [u8; 232],
}
unsafe impl Sync for snd_soc_component {}
const _: [(); 256] = [(); core::mem::size_of::<snd_soc_component>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_component>()];
const _: [(); 16] = [(); core::mem::offset_of!(snd_soc_component, dev)];

