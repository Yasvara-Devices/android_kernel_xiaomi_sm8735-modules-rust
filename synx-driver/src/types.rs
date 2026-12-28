// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum ipcmem_host_type
pub const IPCMEM_APPS: u32 = 0 as u32;
pub const IPCMEM_CAM1: u32 = 1 as u32;
pub const IPCMEM_LPASS: u32 = 2 as u32;
pub const IPCMEM_SLPI: u32 = 3 as u32;
pub const IPCMEM_SOCCP: u32 = 4 as u32;
pub const IPCMEM_CDSP: u32 = 5 as u32;
pub const IPCMEM_CVP: u32 = 6 as u32;
pub const IPCMEM_CAM: u32 = 7 as u32;
pub const IPCMEM_VPU: u32 = 8 as u32;
pub const IPCMEM_NUM_HOSTS: u32 = 9 as u32;
pub const IPCMEM_GLOBAL_HOST: u32 = 254 as u32;
pub const IPCMEM_INVALID_HOST: u32 = 255 as u32;

// enum synx_bind_client_type
pub const SYNX_TYPE_CSL: u32 = 0 as u32;
pub const SYNX_MAX_BIND_TYPES: u32 = 1 as u32;

// enum synx_client_id
pub const SYNX_CLIENT_NATIVE: u32 = 0 as u32;
pub const SYNX_CLIENT_GFX_CTX0: u32 = 1 as u32;
pub const SYNX_CLIENT_DPU_CTL0: u32 = 2 as u32;
pub const SYNX_CLIENT_DPU_CTL1: u32 = 3 as u32;
pub const SYNX_CLIENT_DPU_CTL2: u32 = 4 as u32;
pub const SYNX_CLIENT_DPU_CTL3: u32 = 5 as u32;
pub const SYNX_CLIENT_DPU_CTL4: u32 = 6 as u32;
pub const SYNX_CLIENT_DPU_CTL5: u32 = 7 as u32;
pub const SYNX_CLIENT_EVA_CTX0: u32 = 8 as u32;
pub const SYNX_CLIENT_VID_CTX0: u32 = 9 as u32;
pub const SYNX_CLIENT_NSP_CTX0: u32 = 10 as u32;
pub const SYNX_CLIENT_IFE_CTX0: u32 = 11 as u32;
pub const SYNX_CLIENT_ICP_CTX0: u32 = 12 as u32;
pub const SYNX_CLIENT_END: u32 = 13 as u32;
pub const SYNX_CLIENT_HW_FENCE_GFX_CTX0: u32 = 1024 as u32;
pub const SYNX_CLIENT_HW_FENCE_IPE_CTX0: u32 = 1088 as u32;
pub const SYNX_CLIENT_HW_FENCE_VID_CTX0: u32 = 1152 as u32;
pub const SYNX_CLIENT_HW_FENCE_DPU0_CTL0: u32 = 1216 as u32;
pub const SYNX_CLIENT_HW_FENCE_DPU1_CTL0: u32 = 1280 as u32;
pub const SYNX_CLIENT_HW_FENCE_IFE0_CTX0: u32 = 1344 as u32;
pub const SYNX_CLIENT_HW_FENCE_IFE1_CTX0: u32 = 1408 as u32;
pub const SYNX_CLIENT_HW_FENCE_IFE2_CTX0: u32 = 1472 as u32;
pub const SYNX_CLIENT_HW_FENCE_IFE3_CTX0: u32 = 1536 as u32;
pub const SYNX_CLIENT_HW_FENCE_IFE4_CTX0: u32 = 1600 as u32;
pub const SYNX_CLIENT_HW_FENCE_IFE5_CTX0: u32 = 1664 as u32;
pub const SYNX_CLIENT_HW_FENCE_IFE6_CTX0: u32 = 1728 as u32;
pub const SYNX_CLIENT_HW_FENCE_IFE7_CTX0: u32 = 1792 as u32;
pub const SYNX_CLIENT_HW_FENCE_IFE8_CTX0: u32 = 1856 as u32;
pub const SYNX_CLIENT_HW_FENCE_IFE9_CTX0: u32 = 1920 as u32;
pub const SYNX_CLIENT_HW_FENCE_IFE10_CTX0: u32 = 1984 as u32;
pub const SYNX_CLIENT_HW_FENCE_IFE11_CTX0: u32 = 2048 as u32;
pub const SYNX_CLIENT_HW_FENCE_IFE12_CTX0: u32 = 2112 as u32;
pub const SYNX_CLIENT_HW_FENCE_IFE13_CTX0: u32 = 2176 as u32;
pub const SYNX_CLIENT_HW_FENCE_IFE14_CTX0: u32 = 2240 as u32;
pub const SYNX_CLIENT_HW_FENCE_IFE15_CTX0: u32 = 2304 as u32;
pub const SYNX_CLIENT_HW_FENCE_TEST_CTX0: u32 = 2368 as u32;
pub const SYNX_CLIENT_HW_FENCE_IPA_CTX0: u32 = 2432 as u32;
pub const SYNX_CLIENT_HW_FENCE_LSR0_CTX0: u32 = 2496 as u32;
pub const SYNX_CLIENT_HW_FENCE_LSR1_CTX0: u32 = 2560 as u32;
pub const SYNX_CLIENT_HW_FENCE_DCP0_CTX0: u32 = 2624 as u32;
pub const SYNX_CLIENT_HW_FENCE_DCP1_CTX0: u32 = 2688 as u32;
pub const SYNX_CLIENT_HW_FENCE_GFX1_CTX0: u32 = 2752 as u32;
pub const SYNX_CLIENT_HW_FENCE_VID1_CTX0: u32 = 2816 as u32;
pub const SYNX_CLIENT_HW_FENCE_IPA1_CTX0: u32 = 2880 as u32;
pub const SYNX_CLIENT_HW_FENCE_TEST1_CTX0: u32 = 2944 as u32;
pub const SYNX_CLIENT_HW_FENCE_TEST2_CTX0: u32 = 3008 as u32;
pub const SYNX_CLIENT_HW_FENCE_TEST3_CTX0: u32 = 3072 as u32;
pub const SYNX_CLIENT_HW_FENCE_TEST4_CTX0: u32 = 3136 as u32;
pub const SYNX_CLIENT_MAX: u32 = 4096 as u32;

// enum synx_core_id
pub const SYNX_CORE_APSS: u32 = 0 as u32;
pub const SYNX_CORE_NSP: u32 = 1 as u32;
pub const SYNX_CORE_EVA: u32 = 2 as u32;
pub const SYNX_CORE_IRIS: u32 = 3 as u32;
pub const SYNX_CORE_ICP: u32 = 4 as u32;
pub const SYNX_CORE_SOCCP: u32 = 5 as u32;
pub const SYNX_CORE_MAX: u32 = 6 as u32;

// enum synx_create_flags
pub const SYNX_CREATE_LOCAL_FENCE: u32 = 1 as u32;
pub const SYNX_CREATE_GLOBAL_FENCE: u32 = 2 as u32;
pub const SYNX_CREATE_DMA_FENCE: u32 = 4 as u32;
pub const SYNX_CREATE_CSL_FENCE: u32 = 8 as u32;
pub const SYNX_CREATE_MAX_FLAGS: u32 = 16 as u32;

// enum synx_get_type
pub const SYNX_GET_STATUS_PARAMS: u32 = 1 as u32;
pub const SYNX_GET_FENCE_PARAMS: u32 = 2 as u32;
pub const SYNX_GET_CLIENT_DATA: u32 = 3 as u32;
pub const SYNX_GET_MAX_GLOBAL_FENCES: u32 = 4 as u32;

// enum synx_import_flags
pub const SYNX_IMPORT_LOCAL_FENCE: u32 = 1 as u32;
pub const SYNX_IMPORT_GLOBAL_FENCE: u32 = 2 as u32;
pub const SYNX_IMPORT_SYNX_FENCE: u32 = 4 as u32;
pub const SYNX_IMPORT_DMA_FENCE: u32 = 8 as u32;
pub const SYNX_IMPORT_EX_RELEASE: u32 = 16 as u32;
pub const SYNX_IMPORT_REUSABLE: u32 = 32 as u32;

// enum synx_import_type
pub const SYNX_IMPORT_INDV_PARAMS: u32 = 1 as u32;
pub const SYNX_IMPORT_ARR_PARAMS: u32 = 2 as u32;
pub const SYNX_IMPORT_INDV_PARAMS_V2: u32 = 3 as u32;
pub const SYNX_IMPORT_ARR_PARAMS_V2: u32 = 4 as u32;

// enum synx_init_flags
pub const SYNX_INIT_DEFAULT: u32 = 0 as u32;
pub const SYNX_INIT_MAX: u32 = 1 as u32;

// enum synx_merge_flags
pub const SYNX_MERGE_LOCAL_FENCE: u32 = 1 as u32;
pub const SYNX_MERGE_GLOBAL_FENCE: u32 = 2 as u32;
pub const SYNX_MERGE_NOTIFY_ON_ALL: u32 = 4 as u32;
pub const SYNX_MERGE_NOTIFY_ON_ANY: u32 = 8 as u32;

// enum synx_merge_type
pub const SYNX_MERGE_INDV_PARAMS: u32 = 1 as u32;

// enum synx_read_type
pub const SYNX_READ_INDV_PARAMS: u32 = 1 as u32;
pub const SYNX_READ_ARR_PARAMS: u32 = 2 as u32;

// enum synx_release_type
pub const SYNX_RELEASE_INDV_PARAMS: u32 = 1 as u32;
pub const SYNX_RELEASE_ARR_PARAMS: u32 = 2 as u32;

// enum synx_resource_type
pub const SYNX_RESOURCE_SOCCP: u32 = 1 as u32;

// enum synx_signal_handler
pub const SYNX_SIGNAL_FROM_CLIENT: u32 = 1 as u32;
pub const SYNX_SIGNAL_FROM_FENCE: u32 = 2 as u32;
pub const SYNX_SIGNAL_FROM_IPC: u32 = 4 as u32;
pub const SYNX_SIGNAL_FROM_CALLBACK: u32 = 8 as u32;

// enum synx_signal_status
pub const SYNX_STATE_SIGNALED_SUCCESS: u32 = 2 as u32;
pub const SYNX_STATE_SIGNALED_CANCEL: u32 = 4 as u32;
pub const SYNX_STATE_SIGNALED_MAX: u32 = 64 as u32;

// enum synx_signal_type
pub const SYNX_SIGNAL_INDV_PARAMS: u32 = 1 as u32;
pub const SYNX_SIGNAL_ARR_PARAMS: u32 = 2 as u32;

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

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct bind_operations {
    pub register_callback: Option<unsafe extern "C" fn(Option<unsafe extern "C" fn(i32, i32, *mut core::ffi::c_void)>, *mut core::ffi::c_void, i32) -> i32>, // offset=0
    pub deregister_callback: Option<unsafe extern "C" fn(Option<unsafe extern "C" fn(i32, i32, *mut core::ffi::c_void)>, *mut core::ffi::c_void, i32) -> i32>, // offset=8
    pub enable_signaling: Option<unsafe extern "C" fn(i32) -> i32>, // offset=16
    pub signal: Option<unsafe extern "C" fn(i32, u32) -> i32>, // offset=24
}
unsafe impl Sync for bind_operations {}
const _: [(); 32] = [(); core::mem::size_of::<bind_operations>()];
const _: [(); 8] = [(); core::mem::align_of::<bind_operations>()];
const _: [(); 0] = [(); core::mem::offset_of!(bind_operations, register_callback)];
const _: [(); 8] = [(); core::mem::offset_of!(bind_operations, deregister_callback)];
const _: [(); 16] = [(); core::mem::offset_of!(bind_operations, enable_signaling)];
const _: [(); 24] = [(); core::mem::offset_of!(bind_operations, signal)];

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

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dma_fence {
    pub extern_lock: *mut spinlock, // offset=0
    _pad_0: [u8; 8],
    pub cb_list: list_head, // offset=16
    _pad_1: [u8; 16],
    pub flags: u64, // offset=48
    pub refcount: kref, // offset=56
    _pad_2: [u8; 4],
}
unsafe impl Sync for dma_fence {}
const _: [(); 64] = [(); core::mem::size_of::<dma_fence>()];
const _: [(); 8] = [(); core::mem::align_of::<dma_fence>()];
const _: [(); 0] = [(); core::mem::offset_of!(dma_fence, extern_lock)];
const _: [(); 16] = [(); core::mem::offset_of!(dma_fence, cb_list)];
const _: [(); 48] = [(); core::mem::offset_of!(dma_fence, flags)];
const _: [(); 56] = [(); core::mem::offset_of!(dma_fence, refcount)];

// kernel-abi | clang sizeof=112 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dma_fence_array {
    pub base: dma_fence, // offset=0
    pub num_fences: u32, // offset=64
    _pad_0: [u8; 4],
    pub fences: *mut *mut dma_fence, // offset=72
    _pad_1: [u8; 32],
}
unsafe impl Sync for dma_fence_array {}
const _: [(); 112] = [(); core::mem::size_of::<dma_fence_array>()];
const _: [(); 8] = [(); core::mem::align_of::<dma_fence_array>()];
const _: [(); 0] = [(); core::mem::offset_of!(dma_fence_array, base)];
const _: [(); 64] = [(); core::mem::offset_of!(dma_fence_array, num_fences)];
const _: [(); 72] = [(); core::mem::offset_of!(dma_fence_array, fences)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dma_fence_array_cb {
    _pad_0: [u8; 24],
    pub array: *mut dma_fence_array, // offset=24
}
unsafe impl Sync for dma_fence_array_cb {}
const _: [(); 32] = [(); core::mem::size_of::<dma_fence_array_cb>()];
const _: [(); 8] = [(); core::mem::align_of::<dma_fence_array_cb>()];
const _: [(); 24] = [(); core::mem::offset_of!(dma_fence_array_cb, array)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dma_fence_cb {
    pub node: list_head, // offset=0
    _pad_0: [u8; 8],
}
unsafe impl Sync for dma_fence_cb {}
const _: [(); 24] = [(); core::mem::size_of::<dma_fence_cb>()];
const _: [(); 8] = [(); core::mem::align_of::<dma_fence_cb>()];
const _: [(); 0] = [(); core::mem::offset_of!(dma_fence_cb, node)];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dma_fence_ops {
    pub get_driver_name: Option<unsafe extern "C" fn(*mut dma_fence) -> *const u8>, // offset=0
    pub get_timeline_name: Option<unsafe extern "C" fn(*mut dma_fence) -> *const u8>, // offset=8
    pub enable_signaling: Option<unsafe extern "C" fn(*mut dma_fence) -> bool>, // offset=16
    _pad_0: [u8; 8],
    pub wait: Option<unsafe extern "C" fn(*mut dma_fence, bool, i64) -> i64>, // offset=32
    pub release: Option<unsafe extern "C" fn(*mut dma_fence)>, // offset=40
    _pad_1: [u8; 8],
}
unsafe impl Sync for dma_fence_ops {}
const _: [(); 56] = [(); core::mem::size_of::<dma_fence_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<dma_fence_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(dma_fence_ops, get_driver_name)];
const _: [(); 8] = [(); core::mem::offset_of!(dma_fence_ops, get_timeline_name)];
const _: [(); 16] = [(); core::mem::offset_of!(dma_fence_ops, enable_signaling)];
const _: [(); 32] = [(); core::mem::offset_of!(dma_fence_ops, wait)];
const _: [(); 40] = [(); core::mem::offset_of!(dma_fence_ops, release)];

// module-local | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct error_node {
    pub timestamp: [u8; 32], // offset=0
    pub session: u64, // offset=32
    pub client_id: u32, // offset=40
    pub h_synx: u32, // offset=44
    pub error_code: i32, // offset=48
    _pad_0: [u8; 4],
    pub node: list_head, // offset=56
}
unsafe impl Sync for error_node {}
const _: [(); 72] = [(); core::mem::size_of::<error_node>()];
const _: [(); 8] = [(); core::mem::align_of::<error_node>()];
const _: [(); 0] = [(); core::mem::offset_of!(error_node, timestamp)];
const _: [(); 32] = [(); core::mem::offset_of!(error_node, session)];
const _: [(); 40] = [(); core::mem::offset_of!(error_node, client_id)];
const _: [(); 44] = [(); core::mem::offset_of!(error_node, h_synx)];
const _: [(); 48] = [(); core::mem::offset_of!(error_node, error_code)];
const _: [(); 56] = [(); core::mem::offset_of!(error_node, node)];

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
    _pad_0: [u8; 16],
    pub read: Option<unsafe extern "C" fn(*mut file, *mut u8, u64, *mut i64) -> i64>, // offset=24
    pub write: Option<unsafe extern "C" fn(*mut file, *const u8, u64, *mut i64) -> i64>, // offset=32
    _pad_1: [u8; 32],
    pub poll: Option<unsafe extern "C" fn(*mut file, *mut poll_table_struct) -> u32>, // offset=72
    pub unlocked_ioctl: Option<unsafe extern "C" fn(*mut file, u32, u64) -> i64>, // offset=80
    _pad_2: [u8; 16],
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
const _: [(); 104] = [(); core::mem::offset_of!(file_operations, open)];
const _: [(); 120] = [(); core::mem::offset_of!(file_operations, release)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct global_region_info {
    pub virt_base: *mut core::ffi::c_void, // offset=0
    pub size: u32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for global_region_info {}
const _: [(); 16] = [(); core::mem::size_of::<global_region_info>()];
const _: [(); 8] = [(); core::mem::align_of::<global_region_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(global_region_info, virt_base)];
const _: [(); 8] = [(); core::mem::offset_of!(global_region_info, size)];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hlist_head {
    pub first: *mut hlist_node, // offset=0
}
unsafe impl Sync for hlist_head {}
const _: [(); 8] = [(); core::mem::size_of::<hlist_head>()];
const _: [(); 8] = [(); core::mem::align_of::<hlist_head>()];
const _: [(); 0] = [(); core::mem::offset_of!(hlist_head, first)];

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

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hwspinlock { _opaque: [u8; 0] }
unsafe impl Sync for hwspinlock {}

// kernel-abi | clang sizeof=560 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct inode {
    _pad_0: [u8; 560],
}
unsafe impl Sync for inode {}
const _: [(); 560] = [(); core::mem::size_of::<inode>()];
const _: [(); 8] = [(); core::mem::align_of::<inode>()];

// kernel-abi | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kmalloc_token_t {
    _empty: [u8; 0],
}
unsafe impl Sync for kmalloc_token_t {}
const _: [(); 0] = [(); core::mem::size_of::<kmalloc_token_t>()];
const _: [(); 1] = [(); core::mem::align_of::<kmalloc_token_t>()];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct kref {
    _pad_0: [u8; 4],
}
unsafe impl Sync for kref {}
const _: [(); 4] = [(); core::mem::size_of::<kref>()];
const _: [(); 4] = [(); core::mem::align_of::<kref>()];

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

// kernel-abi | clang sizeof=120 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sync_file {
    pub file: *mut file, // offset=0
    _pad_0: [u8; 112],
}
unsafe impl Sync for sync_file {}
const _: [(); 120] = [(); core::mem::size_of::<sync_file>()];
const _: [(); 8] = [(); core::mem::align_of::<sync_file>()];
const _: [(); 0] = [(); core::mem::offset_of!(sync_file, file)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_bind_desc {
    pub external_desc: synx_external_desc_v2, // offset=0
    pub external_data: *mut core::ffi::c_void, // offset=16
}
unsafe impl Sync for synx_bind_desc {}
const _: [(); 24] = [(); core::mem::size_of::<synx_bind_desc>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_bind_desc>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_bind_desc, external_desc)];
const _: [(); 16] = [(); core::mem::offset_of!(synx_bind_desc, external_data)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_bind_v2 {
    pub synx_obj: u32, // offset=0
    _pad_0: [u8; 4],
    pub ext_sync_desc: synx_external_desc_v2, // offset=8
}
unsafe impl Sync for synx_bind_v2 {}
const _: [(); 24] = [(); core::mem::size_of::<synx_bind_v2>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_bind_v2>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_bind_v2, synx_obj)];
const _: [(); 8] = [(); core::mem::offset_of!(synx_bind_v2, ext_sync_desc)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_callback_params {
    pub h_synx: u32, // offset=0
    _pad_0: [u8; 4],
    pub cb_func: Option<unsafe extern "C" fn(u32, i32, *mut core::ffi::c_void)>, // offset=8
    pub userdata: *mut core::ffi::c_void, // offset=16
    pub cancel_cb_func: Option<unsafe extern "C" fn(u32, i32, *mut core::ffi::c_void)>, // offset=24
    pub timeout_ms: u64, // offset=32
}
unsafe impl Sync for synx_callback_params {}
const _: [(); 40] = [(); core::mem::size_of::<synx_callback_params>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_callback_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_callback_params, h_synx)];
const _: [(); 8] = [(); core::mem::offset_of!(synx_callback_params, cb_func)];
const _: [(); 16] = [(); core::mem::offset_of!(synx_callback_params, userdata)];
const _: [(); 24] = [(); core::mem::offset_of!(synx_callback_params, cancel_cb_func)];
const _: [(); 32] = [(); core::mem::offset_of!(synx_callback_params, timeout_ms)];

// module-local | clang sizeof=120 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_cb_data {
    pub session: *mut synx_session, // offset=0
    pub idx: u32, // offset=8
    pub h_synx: u32, // offset=12
    pub status: u32, // offset=16
    _pad_0: [u8; 4],
    pub synx_timer: timer_list, // offset=24
    pub timeout: u64, // offset=64
    pub cb_dispatch: work_struct, // offset=72
    pub node: list_head, // offset=104
}
unsafe impl Sync for synx_cb_data {}
const _: [(); 120] = [(); core::mem::size_of::<synx_cb_data>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_cb_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_cb_data, session)];
const _: [(); 8] = [(); core::mem::offset_of!(synx_cb_data, idx)];
const _: [(); 12] = [(); core::mem::offset_of!(synx_cb_data, h_synx)];
const _: [(); 16] = [(); core::mem::offset_of!(synx_cb_data, status)];
const _: [(); 24] = [(); core::mem::offset_of!(synx_cb_data, synx_timer)];
const _: [(); 64] = [(); core::mem::offset_of!(synx_cb_data, timeout)];
const _: [(); 72] = [(); core::mem::offset_of!(synx_cb_data, cb_dispatch)];
const _: [(); 104] = [(); core::mem::offset_of!(synx_cb_data, node)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_cdsp_ssr {
    pub ssrcnt: u64, // offset=0
    pub handle: *mut core::ffi::c_void, // offset=8
    pub nb: notifier_block, // offset=16
}
unsafe impl Sync for synx_cdsp_ssr {}
const _: [(); 40] = [(); core::mem::size_of::<synx_cdsp_ssr>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_cdsp_ssr>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_cdsp_ssr, ssrcnt)];
const _: [(); 8] = [(); core::mem::offset_of!(synx_cdsp_ssr, handle)];
const _: [(); 16] = [(); core::mem::offset_of!(synx_cdsp_ssr, nb)];

// module-local | clang sizeof=264928 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_client {
    pub r#type: u32, // offset=0
    pub active: bool, // offset=4
    _pad_0: [u8; 3],
    pub device: *mut synx_device, // offset=8
    pub name: [u8; 64], // offset=16
    pub id: u64, // offset=80
    pub dma_context: u64, // offset=88
    pub refcount: kref, // offset=96
    _pad_1: [u8; 4],
    pub event_q_lock: mutex, // offset=104
    pub event_q: list_head, // offset=128
    pub event_wq: wait_queue_head, // offset=144
    pub cb_bitmap: [u64; 64], // offset=168
    pub cb_table: [synx_client_cb; 4096], // offset=680
    pub handle_map: [hlist_head; 256], // offset=262824
    pub handle_map_lock: spinlock, // offset=264872
    _pad_2: [u8; 4],
    pub dispatch: work_struct, // offset=264880
    pub node: hlist_node, // offset=264912
}
unsafe impl Sync for synx_client {}
const _: [(); 264928] = [(); core::mem::size_of::<synx_client>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_client>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_client, r#type)];
const _: [(); 4] = [(); core::mem::offset_of!(synx_client, active)];
const _: [(); 8] = [(); core::mem::offset_of!(synx_client, device)];
const _: [(); 16] = [(); core::mem::offset_of!(synx_client, name)];
const _: [(); 80] = [(); core::mem::offset_of!(synx_client, id)];
const _: [(); 88] = [(); core::mem::offset_of!(synx_client, dma_context)];
const _: [(); 96] = [(); core::mem::offset_of!(synx_client, refcount)];
const _: [(); 104] = [(); core::mem::offset_of!(synx_client, event_q_lock)];
const _: [(); 128] = [(); core::mem::offset_of!(synx_client, event_q)];
const _: [(); 144] = [(); core::mem::offset_of!(synx_client, event_wq)];
const _: [(); 168] = [(); core::mem::offset_of!(synx_client, cb_bitmap)];
const _: [(); 680] = [(); core::mem::offset_of!(synx_client, cb_table)];
const _: [(); 262824] = [(); core::mem::offset_of!(synx_client, handle_map)];
const _: [(); 264872] = [(); core::mem::offset_of!(synx_client, handle_map_lock)];
const _: [(); 264880] = [(); core::mem::offset_of!(synx_client, dispatch)];
const _: [(); 264912] = [(); core::mem::offset_of!(synx_client, node)];

// module-local | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_client_cb {
    pub is_valid: bool, // offset=0
    _pad_0: [u8; 3],
    pub idx: u32, // offset=4
    pub client: *mut synx_client, // offset=8
    pub kernel_cb: synx_kernel_payload, // offset=16
    pub node: list_head, // offset=48
}
unsafe impl Sync for synx_client_cb {}
const _: [(); 64] = [(); core::mem::size_of::<synx_client_cb>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_client_cb>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_client_cb, is_valid)];
const _: [(); 4] = [(); core::mem::offset_of!(synx_client_cb, idx)];
const _: [(); 8] = [(); core::mem::offset_of!(synx_client_cb, client)];
const _: [(); 16] = [(); core::mem::offset_of!(synx_client_cb, kernel_cb)];
const _: [(); 48] = [(); core::mem::offset_of!(synx_client_cb, node)];

// module-local | clang sizeof=336 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_coredata {
    pub name: [u8; 64], // offset=0
    pub fence: *mut dma_fence, // offset=64
    pub obj_lock: mutex, // offset=72
    pub refcount: kref, // offset=96
    pub r#type: u32, // offset=100
    pub status: u32, // offset=104
    pub num_bound_synxs: u32, // offset=108
    pub bound_synxs: [synx_bind_desc; 8], // offset=112
    pub reg_cbs_list: list_head, // offset=304
    pub global_idx: u32, // offset=320
    pub map_count: u32, // offset=324
    pub signal_cb: *mut synx_signal_cb, // offset=328
}
unsafe impl Sync for synx_coredata {}
const _: [(); 336] = [(); core::mem::size_of::<synx_coredata>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_coredata>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_coredata, name)];
const _: [(); 64] = [(); core::mem::offset_of!(synx_coredata, fence)];
const _: [(); 72] = [(); core::mem::offset_of!(synx_coredata, obj_lock)];
const _: [(); 96] = [(); core::mem::offset_of!(synx_coredata, refcount)];
const _: [(); 100] = [(); core::mem::offset_of!(synx_coredata, r#type)];
const _: [(); 104] = [(); core::mem::offset_of!(synx_coredata, status)];
const _: [(); 108] = [(); core::mem::offset_of!(synx_coredata, num_bound_synxs)];
const _: [(); 112] = [(); core::mem::offset_of!(synx_coredata, bound_synxs)];
const _: [(); 304] = [(); core::mem::offset_of!(synx_coredata, reg_cbs_list)];
const _: [(); 320] = [(); core::mem::offset_of!(synx_coredata, global_idx)];
const _: [(); 324] = [(); core::mem::offset_of!(synx_coredata, map_count)];
const _: [(); 328] = [(); core::mem::offset_of!(synx_coredata, signal_cb)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_create_params {
    pub name: *const u8, // offset=0
    pub h_synx: *mut u32, // offset=8
    pub fence: *mut core::ffi::c_void, // offset=16
    pub flags: u32, // offset=24
    _pad_0: [u8; 4],
}
unsafe impl Sync for synx_create_params {}
const _: [(); 32] = [(); core::mem::size_of::<synx_create_params>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_create_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_create_params, name)];
const _: [(); 8] = [(); core::mem::offset_of!(synx_create_params, h_synx)];
const _: [(); 16] = [(); core::mem::offset_of!(synx_create_params, fence)];
const _: [(); 24] = [(); core::mem::offset_of!(synx_create_params, flags)];

// kernel-abi | clang sizeof=88 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_create_v2 {
    pub name: [u8; 64], // offset=0
    pub synx_obj: u32, // offset=64
    pub flags: u32, // offset=68
    pub desc: synx_fence_desc, // offset=72
}
unsafe impl Sync for synx_create_v2 {}
const _: [(); 88] = [(); core::mem::size_of::<synx_create_v2>()];
const _: [(); 4] = [(); core::mem::align_of::<synx_create_v2>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_create_v2, name)];
const _: [(); 64] = [(); core::mem::offset_of!(synx_create_v2, synx_obj)];
const _: [(); 68] = [(); core::mem::offset_of!(synx_create_v2, flags)];
const _: [(); 72] = [(); core::mem::offset_of!(synx_create_v2, desc)];

// module-local | clang sizeof=360 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_device {
    pub cdev: cdev, // offset=0
    pub dev: u32, // offset=104
    _pad_0: [u8; 4],
    pub class: *mut class, // offset=112
    pub native: *mut synx_native, // offset=120
    pub wq_cb: *mut workqueue_struct, // offset=128
    pub wq_cleanup: *mut workqueue_struct, // offset=136
    pub vtbl_lock: mutex, // offset=144
    pub bind_vtbl: [synx_registered_ops; 1], // offset=168
    pub debugfs_root: *mut dentry, // offset=272
    pub error_list: list_head, // offset=280
    pub error_lock: mutex, // offset=296
    pub cdsp_ssr: synx_cdsp_ssr, // offset=320
}
unsafe impl Sync for synx_device {}
const _: [(); 360] = [(); core::mem::size_of::<synx_device>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_device>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_device, cdev)];
const _: [(); 104] = [(); core::mem::offset_of!(synx_device, dev)];
const _: [(); 112] = [(); core::mem::offset_of!(synx_device, class)];
const _: [(); 120] = [(); core::mem::offset_of!(synx_device, native)];
const _: [(); 128] = [(); core::mem::offset_of!(synx_device, wq_cb)];
const _: [(); 136] = [(); core::mem::offset_of!(synx_device, wq_cleanup)];
const _: [(); 144] = [(); core::mem::offset_of!(synx_device, vtbl_lock)];
const _: [(); 168] = [(); core::mem::offset_of!(synx_device, bind_vtbl)];
const _: [(); 272] = [(); core::mem::offset_of!(synx_device, debugfs_root)];
const _: [(); 280] = [(); core::mem::offset_of!(synx_device, error_list)];
const _: [(); 296] = [(); core::mem::offset_of!(synx_device, error_lock)];
const _: [(); 320] = [(); core::mem::offset_of!(synx_device, cdsp_ssr)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_entry_64 {
    pub key: u64, // offset=0
    pub data: [u32; 2], // offset=8
    pub refcount: kref, // offset=16
    _pad_0: [u8; 4],
    pub node: hlist_node, // offset=24
}
unsafe impl Sync for synx_entry_64 {}
const _: [(); 40] = [(); core::mem::size_of::<synx_entry_64>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_entry_64>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_entry_64, key)];
const _: [(); 8] = [(); core::mem::offset_of!(synx_entry_64, data)];
const _: [(); 16] = [(); core::mem::offset_of!(synx_entry_64, refcount)];
const _: [(); 24] = [(); core::mem::offset_of!(synx_entry_64, node)];

// module-local | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_external_data { _opaque: [u8; 0] }
unsafe impl Sync for synx_external_data {}

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_external_desc_v2 {
    pub id: u64, // offset=0
    pub r#type: u32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for synx_external_desc_v2 {}
const _: [(); 16] = [(); core::mem::size_of::<synx_external_desc_v2>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_external_desc_v2>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_external_desc_v2, id)];
const _: [(); 8] = [(); core::mem::offset_of!(synx_external_desc_v2, r#type)];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_fence_desc {
    _pad_0: [u8; 8],
    pub id: [i32; 2], // offset=8
}
unsafe impl Sync for synx_fence_desc {}
const _: [(); 16] = [(); core::mem::size_of::<synx_fence_desc>()];
const _: [(); 4] = [(); core::mem::align_of::<synx_fence_desc>()];
const _: [(); 8] = [(); core::mem::offset_of!(synx_fence_desc, id)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_fence_entry {
    pub g_handle: u32, // offset=0
    pub l_handle: u32, // offset=4
    pub key: u64, // offset=8
    pub node: hlist_node, // offset=16
}
unsafe impl Sync for synx_fence_entry {}
const _: [(); 32] = [(); core::mem::size_of::<synx_fence_entry>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_fence_entry>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_fence_entry, g_handle)];
const _: [(); 4] = [(); core::mem::offset_of!(synx_fence_entry, l_handle)];
const _: [(); 8] = [(); core::mem::offset_of!(synx_fence_entry, key)];
const _: [(); 16] = [(); core::mem::offset_of!(synx_fence_entry, node)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_fence_fd {
    pub synx_obj: u32, // offset=0
    pub fd: i32, // offset=4
}
unsafe impl Sync for synx_fence_fd {}
const _: [(); 8] = [(); core::mem::size_of::<synx_fence_fd>()];
const _: [(); 4] = [(); core::mem::align_of::<synx_fence_fd>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_fence_fd, synx_obj)];
const _: [(); 4] = [(); core::mem::offset_of!(synx_fence_fd, fd)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct synx_get_params {
    pub r#type: u32, // offset=0
    pub h_synx: u32, // offset=4
    _pad_0: [u8; 8],
}
unsafe impl Sync for synx_get_params {}
const _: [(); 16] = [(); core::mem::size_of::<synx_get_params>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_get_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_get_params, r#type)];
const _: [(); 4] = [(); core::mem::offset_of!(synx_get_params, h_synx)];

// module-local | clang sizeof=28 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_global_coredata {
    pub status: u32, // offset=0
    pub handle: u32, // offset=4
    pub refcount: u16, // offset=8
    pub num_child: u16, // offset=10
    pub subscribers: u16, // offset=12
    pub waiters: u16, // offset=14
    pub parents: [u16; 4], // offset=16
    pub h_hwfence: u32, // offset=24
}
unsafe impl Sync for synx_global_coredata {}
const _: [(); 28] = [(); core::mem::size_of::<synx_global_coredata>()];
const _: [(); 4] = [(); core::mem::align_of::<synx_global_coredata>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_global_coredata, status)];
const _: [(); 4] = [(); core::mem::offset_of!(synx_global_coredata, handle)];
const _: [(); 8] = [(); core::mem::offset_of!(synx_global_coredata, refcount)];
const _: [(); 10] = [(); core::mem::offset_of!(synx_global_coredata, num_child)];
const _: [(); 12] = [(); core::mem::offset_of!(synx_global_coredata, subscribers)];
const _: [(); 14] = [(); core::mem::offset_of!(synx_global_coredata, waiters)];
const _: [(); 16] = [(); core::mem::offset_of!(synx_global_coredata, parents)];
const _: [(); 24] = [(); core::mem::offset_of!(synx_global_coredata, h_hwfence)];

// module-local | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_handle_coredata {
    pub client: *mut synx_client, // offset=0
    pub synx_obj: *mut synx_coredata, // offset=8
    pub map_entry: *mut core::ffi::c_void, // offset=16
    pub refcount: kref, // offset=24
    pub key: u32, // offset=28
    pub rel_count: u32, // offset=32
    _pad_0: [u8; 4],
    pub dispatch: work_struct, // offset=40
    pub node: hlist_node, // offset=72
}
unsafe impl Sync for synx_handle_coredata {}
const _: [(); 88] = [(); core::mem::size_of::<synx_handle_coredata>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_handle_coredata>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_handle_coredata, client)];
const _: [(); 8] = [(); core::mem::offset_of!(synx_handle_coredata, synx_obj)];
const _: [(); 16] = [(); core::mem::offset_of!(synx_handle_coredata, map_entry)];
const _: [(); 24] = [(); core::mem::offset_of!(synx_handle_coredata, refcount)];
const _: [(); 28] = [(); core::mem::offset_of!(synx_handle_coredata, key)];
const _: [(); 32] = [(); core::mem::offset_of!(synx_handle_coredata, rel_count)];
const _: [(); 40] = [(); core::mem::offset_of!(synx_handle_coredata, dispatch)];
const _: [(); 72] = [(); core::mem::offset_of!(synx_handle_coredata, node)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_hwfence_interops {
    pub share_handle_status: Option<unsafe extern "C" fn(*mut synx_import_indv_params, u32, *mut u32) -> i32>, // offset=0
    pub get_fence: Option<unsafe extern "C" fn(u32) -> *mut core::ffi::c_void>, // offset=8
    pub notify_recover: Option<unsafe extern "C" fn(u32) -> i32>, // offset=16
    pub signal_fence: Option<unsafe extern "C" fn(u32, bool, u32, u32) -> i32>, // offset=24
    pub dma_add_cb_no_enable_sig: Option<unsafe extern "C" fn(*mut dma_fence, *mut dma_fence_cb, Option<unsafe extern "C" fn(*mut dma_fence, *mut dma_fence_cb)>) -> i32>, // offset=32
}
unsafe impl Sync for synx_hwfence_interops {}
const _: [(); 40] = [(); core::mem::size_of::<synx_hwfence_interops>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_hwfence_interops>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_hwfence_interops, share_handle_status)];
const _: [(); 8] = [(); core::mem::offset_of!(synx_hwfence_interops, get_fence)];
const _: [(); 16] = [(); core::mem::offset_of!(synx_hwfence_interops, notify_recover)];
const _: [(); 24] = [(); core::mem::offset_of!(synx_hwfence_interops, signal_fence)];
const _: [(); 32] = [(); core::mem::offset_of!(synx_hwfence_interops, dma_add_cb_no_enable_sig)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_import_arr_info {
    pub list: u64, // offset=0
    pub num_objs: u32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for synx_import_arr_info {}
const _: [(); 16] = [(); core::mem::size_of::<synx_import_arr_info>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_import_arr_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_import_arr_info, list)];
const _: [(); 8] = [(); core::mem::offset_of!(synx_import_arr_info, num_objs)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_import_arr_params {
    pub list: *mut synx_import_indv_params, // offset=0
    pub num_fences: u32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for synx_import_arr_params {}
const _: [(); 16] = [(); core::mem::size_of::<synx_import_arr_params>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_import_arr_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_import_arr_params, list)];
const _: [(); 8] = [(); core::mem::offset_of!(synx_import_arr_params, num_fences)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_import_indv_params {
    pub new_h_synx: *mut u32, // offset=0
    pub flags: u32, // offset=8
    _pad_0: [u8; 4],
    pub fence: *mut core::ffi::c_void, // offset=16
}
unsafe impl Sync for synx_import_indv_params {}
const _: [(); 24] = [(); core::mem::size_of::<synx_import_indv_params>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_import_indv_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_import_indv_params, new_h_synx)];
const _: [(); 8] = [(); core::mem::offset_of!(synx_import_indv_params, flags)];
const _: [(); 16] = [(); core::mem::offset_of!(synx_import_indv_params, fence)];

// kernel-abi | clang sizeof=32 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_import_info {
    pub synx_obj: u32, // offset=0
    pub flags: u32, // offset=4
    pub new_synx_obj: u32, // offset=8
    _pad_0: [u8; 4],
    pub desc: synx_fence_desc, // offset=16
}
unsafe impl Sync for synx_import_info {}
const _: [(); 32] = [(); core::mem::size_of::<synx_import_info>()];
const _: [(); 4] = [(); core::mem::align_of::<synx_import_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_import_info, synx_obj)];
const _: [(); 4] = [(); core::mem::offset_of!(synx_import_info, flags)];
const _: [(); 8] = [(); core::mem::offset_of!(synx_import_info, new_synx_obj)];
const _: [(); 16] = [(); core::mem::offset_of!(synx_import_info, desc)];

// module-local | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_import_params {
    pub r#type: u32, // offset=0
    _pad_0: [u8; 4],
    pub arr: synx_import_arr_params, // offset=8
    _pad_1: [u8; 24],
}
unsafe impl Sync for synx_import_params {}
impl synx_import_params {
    #[inline(always)]
    pub const unsafe fn __fld_ptr_indv(this: *mut Self) -> *mut synx_import_indv_params {
        (this as *mut u8).add(8) as *mut synx_import_indv_params
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_indv(this: *const Self) -> synx_import_indv_params {
        core::ptr::read_unaligned((this as *const u8).add(8) as *const synx_import_indv_params)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_indv(this: *mut Self, __val: synx_import_indv_params) {
        core::ptr::write_unaligned((this as *mut u8).add(8) as *mut synx_import_indv_params, __val);
    }
}
const _: [(); 48] = [(); core::mem::size_of::<synx_import_params>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_import_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_import_params, r#type)];
const _: [(); 8] = [(); core::mem::offset_of!(synx_import_params, arr)];

// kernel-abi | clang sizeof=68 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_info {
    _pad_0: [u8; 64],
    pub synx_obj: i32, // offset=64
}
unsafe impl Sync for synx_info {}
const _: [(); 68] = [(); core::mem::size_of::<synx_info>()];
const _: [(); 4] = [(); core::mem::align_of::<synx_info>()];
const _: [(); 64] = [(); core::mem::offset_of!(synx_info, synx_obj)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_initialization_params {
    pub name: *const u8, // offset=0
    pub ptr: *mut synx_queue_desc, // offset=8
    pub id: u32, // offset=16
    pub flags: u32, // offset=20
}
unsafe impl Sync for synx_initialization_params {}
const _: [(); 24] = [(); core::mem::size_of::<synx_initialization_params>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_initialization_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_initialization_params, name)];
const _: [(); 8] = [(); core::mem::offset_of!(synx_initialization_params, ptr)];
const _: [(); 16] = [(); core::mem::offset_of!(synx_initialization_params, id)];
const _: [(); 20] = [(); core::mem::offset_of!(synx_initialization_params, flags)];

// kernel-abi | clang sizeof=76 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_initialize_v2 {
    pub name: [u8; 64], // offset=0
    pub id: u32, // offset=64
    pub flags: u32, // offset=68
    _pad_0: [u8; 4],
}
unsafe impl Sync for synx_initialize_v2 {}
const _: [(); 76] = [(); core::mem::size_of::<synx_initialize_v2>()];
const _: [(); 4] = [(); core::mem::align_of::<synx_initialize_v2>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_initialize_v2, name)];
const _: [(); 64] = [(); core::mem::offset_of!(synx_initialize_v2, id)];
const _: [(); 68] = [(); core::mem::offset_of!(synx_initialize_v2, flags)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_kernel_payload {
    pub h_synx: u32, // offset=0
    pub status: u32, // offset=4
    pub data: *mut core::ffi::c_void, // offset=8
    pub cb_func: Option<unsafe extern "C" fn(u32, i32, *mut core::ffi::c_void)>, // offset=16
    pub cancel_cb_func: Option<unsafe extern "C" fn(u32, i32, *mut core::ffi::c_void)>, // offset=24
}
unsafe impl Sync for synx_kernel_payload {}
const _: [(); 32] = [(); core::mem::size_of::<synx_kernel_payload>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_kernel_payload>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_kernel_payload, h_synx)];
const _: [(); 4] = [(); core::mem::offset_of!(synx_kernel_payload, status)];
const _: [(); 8] = [(); core::mem::offset_of!(synx_kernel_payload, data)];
const _: [(); 16] = [(); core::mem::offset_of!(synx_kernel_payload, cb_func)];
const _: [(); 24] = [(); core::mem::offset_of!(synx_kernel_payload, cancel_cb_func)];

// module-local | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_map_entry {
    pub synx_obj: *mut synx_coredata, // offset=0
    pub refcount: kref, // offset=8
    pub flags: u32, // offset=12
    pub key: u32, // offset=16
    _pad_0: [u8; 4],
    pub dispatch: work_struct, // offset=24
    pub node: hlist_node, // offset=56
}
unsafe impl Sync for synx_map_entry {}
const _: [(); 72] = [(); core::mem::size_of::<synx_map_entry>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_map_entry>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_map_entry, synx_obj)];
const _: [(); 8] = [(); core::mem::offset_of!(synx_map_entry, refcount)];
const _: [(); 12] = [(); core::mem::offset_of!(synx_map_entry, flags)];
const _: [(); 16] = [(); core::mem::offset_of!(synx_map_entry, key)];
const _: [(); 24] = [(); core::mem::offset_of!(synx_map_entry, dispatch)];
const _: [(); 56] = [(); core::mem::offset_of!(synx_map_entry, node)];

// module-local | clang sizeof=48 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct synx_merge_n_params {
    pub r#type: u32, // offset=0
    _pad_0: [u8; 44],
}
unsafe impl Sync for synx_merge_n_params {}
const _: [(); 48] = [(); core::mem::size_of::<synx_merge_n_params>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_merge_n_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_merge_n_params, r#type)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_merge_params {
    pub h_synxs: *mut u32, // offset=0
    pub flags: u32, // offset=8
    pub num_objs: u32, // offset=12
    pub h_merged_obj: *mut u32, // offset=16
}
unsafe impl Sync for synx_merge_params {}
const _: [(); 24] = [(); core::mem::size_of::<synx_merge_params>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_merge_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_merge_params, h_synxs)];
const _: [(); 8] = [(); core::mem::offset_of!(synx_merge_params, flags)];
const _: [(); 12] = [(); core::mem::offset_of!(synx_merge_params, num_objs)];
const _: [(); 16] = [(); core::mem::offset_of!(synx_merge_params, h_merged_obj)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_merge_v2 {
    pub synx_objs: u64, // offset=0
    pub num_objs: u32, // offset=8
    pub merged: u32, // offset=12
    pub flags: u32, // offset=16
    _pad_0: [u8; 4],
}
unsafe impl Sync for synx_merge_v2 {}
const _: [(); 24] = [(); core::mem::size_of::<synx_merge_v2>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_merge_v2>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_merge_v2, synx_objs)];
const _: [(); 8] = [(); core::mem::offset_of!(synx_merge_v2, num_objs)];
const _: [(); 12] = [(); core::mem::offset_of!(synx_merge_v2, merged)];
const _: [(); 16] = [(); core::mem::offset_of!(synx_merge_v2, flags)];

// module-local | clang sizeof=23080 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_native {
    pub metadata_map_lock: spinlock, // offset=0
    _pad_0: [u8; 4],
    pub client_metadata_map: [hlist_head; 256], // offset=8
    pub fence_map_lock: spinlock, // offset=2056
    _pad_1: [u8; 4],
    pub fence_map: [hlist_head; 1024], // offset=2064
    pub global_map_lock: spinlock, // offset=10256
    _pad_2: [u8; 4],
    pub global_map: [hlist_head; 1024], // offset=10264
    pub local_map_lock: spinlock, // offset=18456
    _pad_3: [u8; 4],
    pub local_map: [hlist_head; 256], // offset=18464
    pub csl_map_lock: spinlock, // offset=20512
    _pad_4: [u8; 4],
    pub csl_fence_map: [hlist_head; 256], // offset=20520
    pub bitmap: [u64; 64], // offset=22568
}
unsafe impl Sync for synx_native {}
const _: [(); 23080] = [(); core::mem::size_of::<synx_native>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_native>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_native, metadata_map_lock)];
const _: [(); 8] = [(); core::mem::offset_of!(synx_native, client_metadata_map)];
const _: [(); 2056] = [(); core::mem::offset_of!(synx_native, fence_map_lock)];
const _: [(); 2064] = [(); core::mem::offset_of!(synx_native, fence_map)];
const _: [(); 10256] = [(); core::mem::offset_of!(synx_native, global_map_lock)];
const _: [(); 10264] = [(); core::mem::offset_of!(synx_native, global_map)];
const _: [(); 18456] = [(); core::mem::offset_of!(synx_native, local_map_lock)];
const _: [(); 18464] = [(); core::mem::offset_of!(synx_native, local_map)];
const _: [(); 20512] = [(); core::mem::offset_of!(synx_native, csl_map_lock)];
const _: [(); 20520] = [(); core::mem::offset_of!(synx_native, csl_fence_map)];
const _: [(); 22568] = [(); core::mem::offset_of!(synx_native, bitmap)];

// module-local | clang sizeof=128 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_ops {
    pub uninitialize: Option<unsafe extern "C" fn(*mut synx_session) -> i32>, // offset=0
    pub create: Option<unsafe extern "C" fn(*mut synx_session, *mut synx_create_params) -> i32>, // offset=8
    pub async_wait: Option<unsafe extern "C" fn(*mut synx_session, *mut synx_callback_params) -> i32>, // offset=16
    pub cancel_async_wait: Option<unsafe extern "C" fn(*mut synx_session, *mut synx_callback_params) -> i32>, // offset=24
    pub signal: Option<unsafe extern "C" fn(*mut synx_session, u32, u32) -> i32>, // offset=32
    pub signal_n: Option<unsafe extern "C" fn(*mut synx_session, *mut synx_signal_n_params) -> i32>, // offset=40
    pub merge: Option<unsafe extern "C" fn(*mut synx_session, *mut synx_merge_params) -> i32>, // offset=48
    pub wait: Option<unsafe extern "C" fn(*mut synx_session, u32, u64) -> i32>, // offset=56
    pub read_n: Option<unsafe extern "C" fn(*mut synx_session, *mut synx_read_n_params) -> i32>, // offset=64
    pub get_status: Option<unsafe extern "C" fn(*mut synx_session, u32) -> i32>, // offset=72
    pub import: Option<unsafe extern "C" fn(*mut synx_session, *mut synx_import_params) -> i32>, // offset=80
    pub get_fence: Option<unsafe extern "C" fn(*mut synx_session, u32) -> *mut core::ffi::c_void>, // offset=88
    pub release: Option<unsafe extern "C" fn(*mut synx_session, u32) -> i32>, // offset=96
    pub get: Option<unsafe extern "C" fn(*mut synx_session, *mut synx_get_params) -> i32>, // offset=104
    pub release_n: Option<unsafe extern "C" fn(*mut synx_session, *mut synx_release_n_params) -> i32>, // offset=112
    pub merge_n: Option<unsafe extern "C" fn(*mut synx_session, *mut synx_merge_n_params) -> i32>, // offset=120
}
unsafe impl Sync for synx_ops {}
const _: [(); 128] = [(); core::mem::size_of::<synx_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_ops, uninitialize)];
const _: [(); 8] = [(); core::mem::offset_of!(synx_ops, create)];
const _: [(); 16] = [(); core::mem::offset_of!(synx_ops, async_wait)];
const _: [(); 24] = [(); core::mem::offset_of!(synx_ops, cancel_async_wait)];
const _: [(); 32] = [(); core::mem::offset_of!(synx_ops, signal)];
const _: [(); 40] = [(); core::mem::offset_of!(synx_ops, signal_n)];
const _: [(); 48] = [(); core::mem::offset_of!(synx_ops, merge)];
const _: [(); 56] = [(); core::mem::offset_of!(synx_ops, wait)];
const _: [(); 64] = [(); core::mem::offset_of!(synx_ops, read_n)];
const _: [(); 72] = [(); core::mem::offset_of!(synx_ops, get_status)];
const _: [(); 80] = [(); core::mem::offset_of!(synx_ops, import)];
const _: [(); 88] = [(); core::mem::offset_of!(synx_ops, get_fence)];
const _: [(); 96] = [(); core::mem::offset_of!(synx_ops, release)];
const _: [(); 104] = [(); core::mem::offset_of!(synx_ops, get)];
const _: [(); 112] = [(); core::mem::offset_of!(synx_ops, release_n)];
const _: [(); 120] = [(); core::mem::offset_of!(synx_ops, merge_n)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_private_ioctl_arg {
    pub id: u32, // offset=0
    pub size: u32, // offset=4
    pub result: u32, // offset=8
    _pad_0: [u8; 4],
    pub ioctl_ptr: u64, // offset=16
}
unsafe impl Sync for synx_private_ioctl_arg {}
const _: [(); 24] = [(); core::mem::size_of::<synx_private_ioctl_arg>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_private_ioctl_arg>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_private_ioctl_arg, id)];
const _: [(); 4] = [(); core::mem::offset_of!(synx_private_ioctl_arg, size)];
const _: [(); 8] = [(); core::mem::offset_of!(synx_private_ioctl_arg, result)];
const _: [(); 16] = [(); core::mem::offset_of!(synx_private_ioctl_arg, ioctl_ptr)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_queue_desc {
    pub vaddr: *mut core::ffi::c_void, // offset=0
    pub dev_addr: u64, // offset=8
    pub size: u64, // offset=16
    pub mem_data: *mut core::ffi::c_void, // offset=24
}
unsafe impl Sync for synx_queue_desc {}
const _: [(); 32] = [(); core::mem::size_of::<synx_queue_desc>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_queue_desc>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_queue_desc, vaddr)];
const _: [(); 8] = [(); core::mem::offset_of!(synx_queue_desc, dev_addr)];
const _: [(); 16] = [(); core::mem::offset_of!(synx_queue_desc, size)];
const _: [(); 24] = [(); core::mem::offset_of!(synx_queue_desc, mem_data)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct synx_read_n_params {
    pub r#type: u32, // offset=0
    _pad_0: [u8; 36],
}
unsafe impl Sync for synx_read_n_params {}
const _: [(); 40] = [(); core::mem::size_of::<synx_read_n_params>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_read_n_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_read_n_params, r#type)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct synx_recover_info {
    _pad_0: [u8; 8],
}
unsafe impl Sync for synx_recover_info {}
const _: [(); 8] = [(); core::mem::size_of::<synx_recover_info>()];
const _: [(); 4] = [(); core::mem::align_of::<synx_recover_info>()];

// module-local | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_register_params {
    pub ops: bind_operations, // offset=0
    pub name: *mut u8, // offset=32
    pub r#type: u32, // offset=40
    _pad_0: [u8; 4],
}
unsafe impl Sync for synx_register_params {}
const _: [(); 48] = [(); core::mem::size_of::<synx_register_params>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_register_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_register_params, ops)];
const _: [(); 32] = [(); core::mem::offset_of!(synx_register_params, name)];
const _: [(); 40] = [(); core::mem::offset_of!(synx_register_params, r#type)];

// module-local | clang sizeof=104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_registered_ops {
    pub name: [u8; 64], // offset=0
    pub ops: bind_operations, // offset=64
    pub r#type: u32, // offset=96
    pub valid: bool, // offset=100
    _pad_0: [u8; 3],
}
unsafe impl Sync for synx_registered_ops {}
const _: [(); 104] = [(); core::mem::size_of::<synx_registered_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_registered_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_registered_ops, name)];
const _: [(); 64] = [(); core::mem::offset_of!(synx_registered_ops, ops)];
const _: [(); 96] = [(); core::mem::offset_of!(synx_registered_ops, r#type)];
const _: [(); 100] = [(); core::mem::offset_of!(synx_registered_ops, valid)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct synx_release_n_params {
    pub r#type: u32, // offset=0
    _pad_0: [u8; 20],
}
unsafe impl Sync for synx_release_n_params {}
const _: [(); 24] = [(); core::mem::size_of::<synx_release_n_params>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_release_n_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_release_n_params, r#type)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_session {
    pub r#type: u32, // offset=0
    _pad_0: [u8; 4],
    pub client: *mut core::ffi::c_void, // offset=8
    pub ops: *const synx_ops, // offset=16
}
unsafe impl Sync for synx_session {}
const _: [(); 24] = [(); core::mem::size_of::<synx_session>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_session>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_session, r#type)];
const _: [(); 8] = [(); core::mem::offset_of!(synx_session, client)];
const _: [(); 16] = [(); core::mem::offset_of!(synx_session, ops)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_shared_mem {
    pub bitmap: *mut u32, // offset=0
    pub locks: *mut u32, // offset=8
    pub table: *mut synx_global_coredata, // offset=16
}
unsafe impl Sync for synx_shared_mem {}
const _: [(); 24] = [(); core::mem::size_of::<synx_shared_mem>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_shared_mem>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_shared_mem, bitmap)];
const _: [(); 8] = [(); core::mem::offset_of!(synx_shared_mem, locks)];
const _: [(); 16] = [(); core::mem::offset_of!(synx_shared_mem, table)];

// module-local | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_signal_cb {
    pub handle: u32, // offset=0
    pub status: u32, // offset=4
    pub ext_sync_id: u64, // offset=8
    pub synx_obj: *mut synx_coredata, // offset=16
    pub flag: u32, // offset=24
    _pad_0: [u8; 4],
    pub fence_cb: dma_fence_cb, // offset=32
    pub cb_dispatch: work_struct, // offset=56
}
unsafe impl Sync for synx_signal_cb {}
const _: [(); 88] = [(); core::mem::size_of::<synx_signal_cb>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_signal_cb>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_signal_cb, handle)];
const _: [(); 4] = [(); core::mem::offset_of!(synx_signal_cb, status)];
const _: [(); 8] = [(); core::mem::offset_of!(synx_signal_cb, ext_sync_id)];
const _: [(); 16] = [(); core::mem::offset_of!(synx_signal_cb, synx_obj)];
const _: [(); 24] = [(); core::mem::offset_of!(synx_signal_cb, flag)];
const _: [(); 32] = [(); core::mem::offset_of!(synx_signal_cb, fence_cb)];
const _: [(); 56] = [(); core::mem::offset_of!(synx_signal_cb, cb_dispatch)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct synx_signal_n_params {
    pub r#type: u32, // offset=0
    _pad_0: [u8; 36],
}
unsafe impl Sync for synx_signal_n_params {}
const _: [(); 40] = [(); core::mem::size_of::<synx_signal_n_params>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_signal_n_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_signal_n_params, r#type)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct synx_signal_v2 {
    pub synx_obj: u32, // offset=0
    pub synx_state: u32, // offset=4
    _pad_0: [u8; 8],
}
unsafe impl Sync for synx_signal_v2 {}
const _: [(); 16] = [(); core::mem::size_of::<synx_signal_v2>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_signal_v2>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_signal_v2, synx_obj)];
const _: [(); 4] = [(); core::mem::offset_of!(synx_signal_v2, synx_state)];

// module-local | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_timer_cb_data {
    pub session: *mut synx_session, // offset=0
    pub synx_cb: *mut synx_cb_data, // offset=8
    pub h_synx: u32, // offset=16
    _pad_0: [u8; 4],
    pub cb_dispatch: work_struct, // offset=24
}
unsafe impl Sync for synx_timer_cb_data {}
const _: [(); 56] = [(); core::mem::size_of::<synx_timer_cb_data>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_timer_cb_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_timer_cb_data, session)];
const _: [(); 8] = [(); core::mem::offset_of!(synx_timer_cb_data, synx_cb)];
const _: [(); 16] = [(); core::mem::offset_of!(synx_timer_cb_data, h_synx)];
const _: [(); 24] = [(); core::mem::offset_of!(synx_timer_cb_data, cb_dispatch)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_userpayload_info_v2 {
    pub synx_obj: u32, // offset=0
    pub reserved: u32, // offset=4
    pub payload: [u64; 4], // offset=8
}
unsafe impl Sync for synx_userpayload_info_v2 {}
const _: [(); 40] = [(); core::mem::size_of::<synx_userpayload_info_v2>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_userpayload_info_v2>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_userpayload_info_v2, synx_obj)];
const _: [(); 4] = [(); core::mem::offset_of!(synx_userpayload_info_v2, reserved)];
const _: [(); 8] = [(); core::mem::offset_of!(synx_userpayload_info_v2, payload)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_wait_v2 {
    pub synx_obj: u32, // offset=0
    _pad_0: [u8; 4],
    pub timeout_ms: u64, // offset=8
}
unsafe impl Sync for synx_wait_v2 {}
const _: [(); 16] = [(); core::mem::size_of::<synx_wait_v2>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_wait_v2>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_wait_v2, synx_obj)];
const _: [(); 8] = [(); core::mem::offset_of!(synx_wait_v2, timeout_ms)];

// kernel-abi | clang sizeof=3968 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct task_struct {
    _pad_0: [u8; 1344],
    pub pid: i32, // offset=1344
    _pad_1: [u8; 2620],
}
unsafe impl Sync for task_struct {}
const _: [(); 3968] = [(); core::mem::size_of::<task_struct>()];
const _: [(); 64] = [(); core::mem::align_of::<task_struct>()];
const _: [(); 1344] = [(); core::mem::offset_of!(task_struct, pid)];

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
    _pad_0: [u8; 8],
}
unsafe impl Sync for timespec64 {}
const _: [(); 16] = [(); core::mem::size_of::<timespec64>()];
const _: [(); 8] = [(); core::mem::align_of::<timespec64>()];
const _: [(); 0] = [(); core::mem::offset_of!(timespec64, tv_sec)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct tm {
    pub tm_sec: i32, // offset=0
    pub tm_min: i32, // offset=4
    pub tm_hour: i32, // offset=8
    pub tm_mday: i32, // offset=12
    pub tm_mon: i32, // offset=16
    _pad_0: [u8; 20],
}
unsafe impl Sync for tm {}
const _: [(); 40] = [(); core::mem::size_of::<tm>()];
const _: [(); 8] = [(); core::mem::align_of::<tm>()];
const _: [(); 0] = [(); core::mem::offset_of!(tm, tm_sec)];
const _: [(); 4] = [(); core::mem::offset_of!(tm, tm_min)];
const _: [(); 8] = [(); core::mem::offset_of!(tm, tm_hour)];
const _: [(); 12] = [(); core::mem::offset_of!(tm, tm_mday)];
const _: [(); 16] = [(); core::mem::offset_of!(tm, tm_mon)];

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

