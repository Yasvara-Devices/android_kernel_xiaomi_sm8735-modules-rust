// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum dma_data_direction
pub const DMA_BIDIRECTIONAL: u32 = 0 as u32;
pub const DMA_TO_DEVICE: u32 = 1 as u32;
pub const DMA_FROM_DEVICE: u32 = 2 as u32;
pub const DMA_NONE: u32 = 3 as u32;

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct alloc_tag {
    _pad_0: [u8; 40],
}
unsafe impl Sync for alloc_tag {}
const _: [(); 40] = [(); core::mem::size_of::<alloc_tag>()];
const _: [(); 8] = [(); core::mem::align_of::<alloc_tag>()];

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct cdev {
    _pad_0: [u8; 104],
}
unsafe impl Sync for cdev {}
const _: [(); 104] = [(); core::mem::size_of::<cdev>()];
const _: [(); 8] = [(); core::mem::align_of::<cdev>()];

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
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct device_node {
    _pad_0: [u8; 208],
}
unsafe impl Sync for device_node {}
const _: [(); 208] = [(); core::mem::size_of::<device_node>()];
const _: [(); 8] = [(); core::mem::align_of::<device_node>()];

// kernel-abi | clang sizeof=232 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dma_buf {
    pub size: u64, // offset=0
    _pad_0: [u8; 224],
}
unsafe impl Sync for dma_buf {}
const _: [(); 232] = [(); core::mem::size_of::<dma_buf>()];
const _: [(); 8] = [(); core::mem::align_of::<dma_buf>()];
const _: [(); 0] = [(); core::mem::offset_of!(dma_buf, size)];

// kernel-abi | clang sizeof=72 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct dma_buf_attachment {
    _pad_0: [u8; 72],
}
unsafe impl Sync for dma_buf_attachment {}
const _: [(); 72] = [(); core::mem::size_of::<dma_buf_attachment>()];
const _: [(); 8] = [(); core::mem::align_of::<dma_buf_attachment>()];

// kernel-abi | clang sizeof=176 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct file {
    _pad_0: [u8; 32],
    pub f_inode: *mut inode, // offset=32
    _pad_1: [u8; 136],
}
unsafe impl Sync for file {}
const _: [(); 176] = [(); core::mem::size_of::<file>()];
const _: [(); 8] = [(); core::mem::align_of::<file>()];
const _: [(); 32] = [(); core::mem::offset_of!(file, f_inode)];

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

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct iosys_map {
    _pad_0: [u8; 16],
}
unsafe impl Sync for iosys_map {}
const _: [(); 16] = [(); core::mem::size_of::<iosys_map>()];
const _: [(); 8] = [(); core::mem::align_of::<iosys_map>()];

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

// kernel-abi | clang sizeof=1216 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct module {
    _pad_0: [u8; 1216],
}
unsafe impl Sync for module {}
const _: [(); 1216] = [(); core::mem::size_of::<module>()];
const _: [(); 64] = [(); core::mem::align_of::<module>()];

// module-local | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_audio_alloc_data {
    pub len: u64, // offset=0
    pub vmap: *mut iosys_map, // offset=8
    pub dma_buf: *mut dma_buf, // offset=16
    pub attach: *mut dma_buf_attachment, // offset=24
    pub table: *mut sg_table, // offset=32
    pub list: list_head, // offset=40
}
unsafe impl Sync for msm_audio_alloc_data {}
const _: [(); 56] = [(); core::mem::size_of::<msm_audio_alloc_data>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_audio_alloc_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_audio_alloc_data, len)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_audio_alloc_data, vmap)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_audio_alloc_data, dma_buf)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_audio_alloc_data, attach)];
const _: [(); 32] = [(); core::mem::offset_of!(msm_audio_alloc_data, table)];
const _: [(); 40] = [(); core::mem::offset_of!(msm_audio_alloc_data, list)];

// module-local | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_audio_fd_data {
    pub fd: i32, // offset=0
    _pad_0: [u8; 4],
    pub plen: u64, // offset=8
    pub handle: *mut core::ffi::c_void, // offset=16
    pub paddr: u64, // offset=24
    pub dev: *mut device, // offset=32
    pub list: list_head, // offset=40
    pub hyp_assign: bool, // offset=56
    _pad_1: [u8; 7],
}
unsafe impl Sync for msm_audio_fd_data {}
const _: [(); 64] = [(); core::mem::size_of::<msm_audio_fd_data>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_audio_fd_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_audio_fd_data, fd)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_audio_fd_data, plen)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_audio_fd_data, handle)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_audio_fd_data, paddr)];
const _: [(); 32] = [(); core::mem::offset_of!(msm_audio_fd_data, dev)];
const _: [(); 40] = [(); core::mem::offset_of!(msm_audio_fd_data, list)];
const _: [(); 56] = [(); core::mem::offset_of!(msm_audio_fd_data, hyp_assign)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_audio_ion_fd_list_private {
    pub list_mutex: mutex, // offset=0
    pub fd_list: list_head, // offset=24
}
unsafe impl Sync for msm_audio_ion_fd_list_private {}
const _: [(); 40] = [(); core::mem::size_of::<msm_audio_ion_fd_list_private>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_audio_ion_fd_list_private>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_audio_ion_fd_list_private, list_mutex)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_audio_ion_fd_list_private, fd_list)];

// module-local | clang sizeof=216 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_audio_ion_private {
    pub smmu_enabled: bool, // offset=0
    _pad_0: [u8; 7],
    pub cb_dev: *mut device, // offset=8
    pub device_status: u8, // offset=16
    _pad_1: [u8; 7],
    pub alloc_list: list_head, // offset=24
    pub list_mutex: mutex, // offset=40
    pub smmu_sid_bits: u64, // offset=64
    pub smmu_version: u32, // offset=72
    pub is_non_hypervisor: bool, // offset=76
    _pad_2: [u8; 3],
    pub driver_name: *mut u8, // offset=80
    pub ion_major: u32, // offset=88
    _pad_3: [u8; 4],
    pub ion_class: *mut class, // offset=96
    pub chardev: *mut device, // offset=104
    pub cdev: cdev, // offset=112
}
unsafe impl Sync for msm_audio_ion_private {}
const _: [(); 216] = [(); core::mem::size_of::<msm_audio_ion_private>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_audio_ion_private>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_audio_ion_private, smmu_enabled)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_audio_ion_private, cb_dev)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_audio_ion_private, device_status)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_audio_ion_private, alloc_list)];
const _: [(); 40] = [(); core::mem::offset_of!(msm_audio_ion_private, list_mutex)];
const _: [(); 64] = [(); core::mem::offset_of!(msm_audio_ion_private, smmu_sid_bits)];
const _: [(); 72] = [(); core::mem::offset_of!(msm_audio_ion_private, smmu_version)];
const _: [(); 76] = [(); core::mem::offset_of!(msm_audio_ion_private, is_non_hypervisor)];
const _: [(); 80] = [(); core::mem::offset_of!(msm_audio_ion_private, driver_name)];
const _: [(); 88] = [(); core::mem::offset_of!(msm_audio_ion_private, ion_major)];
const _: [(); 96] = [(); core::mem::offset_of!(msm_audio_ion_private, ion_class)];
const _: [(); 104] = [(); core::mem::offset_of!(msm_audio_ion_private, chardev)];
const _: [(); 112] = [(); core::mem::offset_of!(msm_audio_ion_private, cdev)];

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

// kernel-abi | clang sizeof=80 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct of_phandle_args {
    _pad_0: [u8; 12],
    pub args: [u32; 16], // offset=12
    _pad_1: [u8; 4],
}
unsafe impl Sync for of_phandle_args {}
const _: [(); 80] = [(); core::mem::size_of::<of_phandle_args>()];
const _: [(); 8] = [(); core::mem::align_of::<of_phandle_args>()];
const _: [(); 12] = [(); core::mem::offset_of!(of_phandle_args, args)];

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

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qcom_scm_vmperm {
    pub vmid: i32, // offset=0
    pub perm: i32, // offset=4
}
unsafe impl Sync for qcom_scm_vmperm {}
const _: [(); 8] = [(); core::mem::size_of::<qcom_scm_vmperm>()];
const _: [(); 4] = [(); core::mem::align_of::<qcom_scm_vmperm>()];
const _: [(); 0] = [(); core::mem::offset_of!(qcom_scm_vmperm, vmid)];
const _: [(); 4] = [(); core::mem::offset_of!(qcom_scm_vmperm, perm)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct scatterlist {
    _pad_0: [u8; 16],
    pub dma_address: u64, // offset=16
    _pad_1: [u8; 8],
}
unsafe impl Sync for scatterlist {}
const _: [(); 32] = [(); core::mem::size_of::<scatterlist>()];
const _: [(); 8] = [(); core::mem::align_of::<scatterlist>()];
const _: [(); 16] = [(); core::mem::offset_of!(scatterlist, dma_address)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sg_table {
    pub sgl: *mut scatterlist, // offset=0
    _pad_0: [u8; 8],
}
unsafe impl Sync for sg_table {}
const _: [(); 16] = [(); core::mem::size_of::<sg_table>()];
const _: [(); 8] = [(); core::mem::align_of::<sg_table>()];
const _: [(); 0] = [(); core::mem::offset_of!(sg_table, sgl)];

