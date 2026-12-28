// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum gh_dbl_label
pub const GH_DBL_TUI_LABEL: u32 = 0 as u32;
pub const GH_DBL_TUI_NEURON_BLK0: u32 = 1 as u32;
pub const GH_DBL_TUI_NEURON_BLK1: u32 = 2 as u32;
pub const GH_DBL_TUI_QRTR: u32 = 3 as u32;
pub const GH_DBL_TEST_TUIVM: u32 = 4 as u32;
pub const GH_DBL_TEST_OEMVM: u32 = 5 as u32;
pub const GH_DBL_HW_FENCE: u32 = 6 as u32;
pub const GH_DBL_TUI_DDUMP: u32 = 7 as u32;
pub const GH_DBL_OEMVM_QRTR: u32 = 8 as u32;
pub const GH_DBL_VM_PANIC_NOTIFY: u32 = 9 as u32;
pub const GH_DBL_LABEL_MAX: u32 = 10 as u32;

// enum gh_vm_names
pub const GH_SELF_VM: u32 = 0 as u32;
pub const GH_PRIMARY_VM: u32 = 1 as u32;
pub const GH_TRUSTED_VM: u32 = 2 as u32;
pub const GH_CPUSYS_VM: u32 = 3 as u32;
pub const GH_OEM_VM: u32 = 4 as u32;
pub const GH_VM_MAX: u32 = 5 as u32;

// enum hw_fence_client_data_id
pub const HW_FENCE_CLIENT_DATA_ID_CTX0: u32 = 0 as u32;
pub const HW_FENCE_MAX_CLIENTS_WITH_DATA: u32 = 1 as u32;

// enum hw_fence_client_id
pub const HW_FENCE_CLIENT_ID_CTX0: u32 = 1 as u32;
pub const HW_FENCE_CLIENT_ID_CTL0: u32 = 2 as u32;
pub const HW_FENCE_CLIENT_ID_CTL1: u32 = 3 as u32;
pub const HW_FENCE_CLIENT_ID_CTL2: u32 = 4 as u32;
pub const HW_FENCE_CLIENT_ID_CTL3: u32 = 5 as u32;
pub const HW_FENCE_CLIENT_ID_CTL4: u32 = 6 as u32;
pub const HW_FENCE_CLIENT_ID_CTL5: u32 = 7 as u32;
pub const HW_FENCE_CLIENT_ID_VAL0: u32 = 8 as u32;
pub const HW_FENCE_CLIENT_ID_VAL1: u32 = 9 as u32;
pub const HW_FENCE_CLIENT_ID_VAL2: u32 = 10 as u32;
pub const HW_FENCE_CLIENT_ID_VAL3: u32 = 11 as u32;
pub const HW_FENCE_CLIENT_ID_VAL4: u32 = 12 as u32;
pub const HW_FENCE_CLIENT_ID_VAL5: u32 = 13 as u32;
pub const HW_FENCE_CLIENT_ID_VAL6: u32 = 14 as u32;
pub const HW_FENCE_CLIENT_ID_IPE: u32 = 15 as u32;
pub const HW_FENCE_CLIENT_ID_VPU: u32 = 79 as u32;
pub const HW_FENCE_CLIENT_ID_IPA: u32 = 143 as u32;
pub const HW_FENCE_CLIENT_ID_IFE0: u32 = 207 as u32;
pub const HW_FENCE_CLIENT_ID_IFE1: u32 = 271 as u32;
pub const HW_FENCE_CLIENT_ID_IFE2: u32 = 335 as u32;
pub const HW_FENCE_CLIENT_ID_IFE3: u32 = 399 as u32;
pub const HW_FENCE_CLIENT_ID_IFE4: u32 = 463 as u32;
pub const HW_FENCE_CLIENT_ID_IFE5: u32 = 527 as u32;
pub const HW_FENCE_CLIENT_ID_IFE6: u32 = 591 as u32;
pub const HW_FENCE_CLIENT_ID_IFE7: u32 = 655 as u32;
pub const HW_FENCE_CLIENT_ID_IFE8: u32 = 719 as u32;
pub const HW_FENCE_CLIENT_ID_IFE9: u32 = 783 as u32;
pub const HW_FENCE_CLIENT_ID_IFE10: u32 = 847 as u32;
pub const HW_FENCE_CLIENT_ID_IFE11: u32 = 911 as u32;
pub const HW_FENCE_CLIENT_MAX: u32 = 975 as u32;

// enum hw_fence_drv_prio
pub const HW_FENCE_HIGH: u32 = 1 as u32;
pub const HW_FENCE_LOW: u32 = 2 as u32;
pub const HW_FENCE_INFO: u32 = 4 as u32;
pub const HW_FENCE_INIT: u32 = 8 as u32;
pub const HW_FENCE_QUEUE: u32 = 16 as u32;
pub const HW_FENCE_LUT: u32 = 32 as u32;
pub const HW_FENCE_IRQ: u32 = 64 as u32;
pub const HW_FENCE_LOCK: u32 = 128 as u32;
pub const HW_FENCE_SSR: u32 = 256 as u32;
pub const HW_FENCE_PRINTK: u32 = 65536 as u32;

// enum hw_fence_mem_reserve
pub const HW_FENCE_MEM_RESERVE_CTRL_QUEUE: u32 = 0 as u32;
pub const HW_FENCE_MEM_RESERVE_LOCKS_REGION: u32 = 1 as u32;
pub const HW_FENCE_MEM_RESERVE_TABLE: u32 = 2 as u32;
pub const HW_FENCE_MEM_RESERVE_CLIENT_QUEUE: u32 = 3 as u32;
pub const HW_FENCE_MEM_RESERVE_EVENTS_BUFF: u32 = 4 as u32;

// enum irqreturn
pub const IRQ_NONE: u32 = 0 as u32;
pub const IRQ_HANDLED: u32 = 1 as u32;
pub const IRQ_WAKE_THREAD: u32 = 2 as u32;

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

// enum synx_resource_type
pub const SYNX_RESOURCE_SOCCP: u32 = 1 as u32;

// enum synx_signal_status
pub const SYNX_STATE_SIGNALED_SUCCESS: u32 = 2 as u32;
pub const SYNX_STATE_SIGNALED_CANCEL: u32 = 4 as u32;
pub const SYNX_STATE_SIGNALED_MAX: u32 = 64 as u32;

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
pub struct __anon_rec_7d11e9f37965 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_7d11e9f37965 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_7d11e9f37965>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_7d11e9f37965>()];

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

// module-local | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct client_data {
    pub client_id: i32, // offset=0
    _pad_0: [u8; 4],
    pub dma_context: u64, // offset=8
    pub seqno_cnt: u64, // offset=16
    pub client_handle: *mut core::ffi::c_void, // offset=24
    pub mem_descriptor: msm_hw_fence_mem_addr, // offset=32
    pub list: list_head, // offset=64
}
unsafe impl Sync for client_data {}
const _: [(); 80] = [(); core::mem::size_of::<client_data>()];
const _: [(); 8] = [(); core::mem::align_of::<client_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(client_data, client_id)];
const _: [(); 8] = [(); core::mem::offset_of!(client_data, dma_context)];
const _: [(); 16] = [(); core::mem::offset_of!(client_data, seqno_cnt)];
const _: [(); 24] = [(); core::mem::offset_of!(client_data, client_handle)];
const _: [(); 32] = [(); core::mem::offset_of!(client_data, mem_descriptor)];
const _: [(); 64] = [(); core::mem::offset_of!(client_data, list)];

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

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dma_fence {
    _pad_0: [u8; 32],
    pub context: u64, // offset=32
    pub seqno: u64, // offset=40
    pub flags: u64, // offset=48
    pub refcount: kref, // offset=56
    pub error: i32, // offset=60
}
unsafe impl Sync for dma_fence {}
const _: [(); 64] = [(); core::mem::size_of::<dma_fence>()];
const _: [(); 8] = [(); core::mem::align_of::<dma_fence>()];
const _: [(); 32] = [(); core::mem::offset_of!(dma_fence, context)];
const _: [(); 40] = [(); core::mem::offset_of!(dma_fence, seqno)];
const _: [(); 48] = [(); core::mem::offset_of!(dma_fence, flags)];
const _: [(); 56] = [(); core::mem::offset_of!(dma_fence, refcount)];
const _: [(); 60] = [(); core::mem::offset_of!(dma_fence, error)];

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

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct dma_fence_cb {
    _pad_0: [u8; 24],
}
unsafe impl Sync for dma_fence_cb {}
const _: [(); 24] = [(); core::mem::size_of::<dma_fence_cb>()];
const _: [(); 8] = [(); core::mem::align_of::<dma_fence_cb>()];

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
    _pad_1: [u8; 40],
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
const _: [(); 24] = [(); core::mem::offset_of!(file_operations, read)];
const _: [(); 32] = [(); core::mem::offset_of!(file_operations, write)];
const _: [(); 80] = [(); core::mem::offset_of!(file_operations, unlocked_ioctl)];
const _: [(); 104] = [(); core::mem::offset_of!(file_operations, open)];
const _: [(); 120] = [(); core::mem::offset_of!(file_operations, release)];

// kernel-abi | clang sizeof=4 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct gh_acl_desc {
    pub n_acl_entries: u32, // offset=0
    pub acl_entries: [gh_acl_entry; 0], // offset=4
}
unsafe impl Sync for gh_acl_desc {}
const _: [(); 4] = [(); core::mem::size_of::<gh_acl_desc>()];
const _: [(); 1] = [(); core::mem::align_of::<gh_acl_desc>()];
const _: [(); 0] = [(); core::mem::offset_of!(gh_acl_desc, n_acl_entries)];
const _: [(); 4] = [(); core::mem::offset_of!(gh_acl_desc, acl_entries)];

// kernel-abi | clang sizeof=4 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct gh_acl_entry {
    pub vmid: u16, // offset=0
    pub perms: u8, // offset=2
    _pad_0: [u8; 1],
}
unsafe impl Sync for gh_acl_entry {}
const _: [(); 4] = [(); core::mem::size_of::<gh_acl_entry>()];
const _: [(); 1] = [(); core::mem::align_of::<gh_acl_entry>()];
const _: [(); 0] = [(); core::mem::offset_of!(gh_acl_entry, vmid)];
const _: [(); 2] = [(); core::mem::offset_of!(gh_acl_entry, perms)];

// kernel-abi | clang sizeof=4 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct gh_mem_attr_desc {
    _pad_0: [u8; 4],
}
unsafe impl Sync for gh_mem_attr_desc {}
const _: [(); 4] = [(); core::mem::size_of::<gh_mem_attr_desc>()];
const _: [(); 1] = [(); core::mem::align_of::<gh_mem_attr_desc>()];

// kernel-abi | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct gh_rm_notif_vm_status_payload {
    pub vmid: u16, // offset=0
    _pad_0: [u8; 2],
    pub vm_status: u8, // offset=4
    _pad_1: [u8; 3],
}
unsafe impl Sync for gh_rm_notif_vm_status_payload {}
const _: [(); 8] = [(); core::mem::size_of::<gh_rm_notif_vm_status_payload>()];
const _: [(); 1] = [(); core::mem::align_of::<gh_rm_notif_vm_status_payload>()];
const _: [(); 0] = [(); core::mem::offset_of!(gh_rm_notif_vm_status_payload, vmid)];
const _: [(); 4] = [(); core::mem::offset_of!(gh_rm_notif_vm_status_payload, vm_status)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gh_sgl_desc {
    pub n_sgl_entries: u32, // offset=0
    _pad_0: [u8; 2],
    pub sgl_entries: [gh_sgl_entry; 0], // offset=6
    _pad_1: [u8; 2],
}
unsafe impl Sync for gh_sgl_desc {}
const _: [(); 8] = [(); core::mem::size_of::<gh_sgl_desc>()];
const _: [(); 4] = [(); core::mem::align_of::<gh_sgl_desc>()];
const _: [(); 0] = [(); core::mem::offset_of!(gh_sgl_desc, n_sgl_entries)];
const _: [(); 6] = [(); core::mem::offset_of!(gh_sgl_desc, sgl_entries)];

// kernel-abi | clang sizeof=16 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct gh_sgl_entry {
    pub ipa_base: u64, // offset=0
    pub size: u64, // offset=8
}
unsafe impl Sync for gh_sgl_entry {}
const _: [(); 16] = [(); core::mem::size_of::<gh_sgl_entry>()];
const _: [(); 1] = [(); core::mem::align_of::<gh_sgl_entry>()];
const _: [(); 0] = [(); core::mem::offset_of!(gh_sgl_entry, ipa_base)];
const _: [(); 8] = [(); core::mem::offset_of!(gh_sgl_entry, size)];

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

// kernel-abi | clang sizeof=200 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hw_dma_fence {
    pub base: dma_fence, // offset=0
    pub name: [u8; 64], // offset=64
    pub client_handle: *mut core::ffi::c_void, // offset=128
    pub dma_fence_key: u32, // offset=136
    pub is_internal: bool, // offset=140
    _pad_0: [u8; 3],
    pub signal_cb: hw_fence_signal_cb, // offset=144
    pub node: hlist_node, // offset=184
}
unsafe impl Sync for hw_dma_fence {}
const _: [(); 200] = [(); core::mem::size_of::<hw_dma_fence>()];
const _: [(); 8] = [(); core::mem::align_of::<hw_dma_fence>()];
const _: [(); 0] = [(); core::mem::offset_of!(hw_dma_fence, base)];
const _: [(); 64] = [(); core::mem::offset_of!(hw_dma_fence, name)];
const _: [(); 128] = [(); core::mem::offset_of!(hw_dma_fence, client_handle)];
const _: [(); 136] = [(); core::mem::offset_of!(hw_dma_fence, dma_fence_key)];
const _: [(); 140] = [(); core::mem::offset_of!(hw_dma_fence, is_internal)];
const _: [(); 144] = [(); core::mem::offset_of!(hw_dma_fence, signal_cb)];
const _: [(); 184] = [(); core::mem::offset_of!(hw_dma_fence, node)];

// module-local | clang sizeof=104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hw_fence_array_sync_create_data {
    pub seqno: u64, // offset=0
    pub num_fences: i32, // offset=8
    _pad_0: [u8; 4],
    pub fences: [u64; 10], // offset=16
    pub fence_array_fd: i32, // offset=96
    _pad_1: [u8; 4],
}
unsafe impl Sync for hw_fence_array_sync_create_data {}
const _: [(); 104] = [(); core::mem::size_of::<hw_fence_array_sync_create_data>()];
const _: [(); 8] = [(); core::mem::align_of::<hw_fence_array_sync_create_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(hw_fence_array_sync_create_data, seqno)];
const _: [(); 8] = [(); core::mem::offset_of!(hw_fence_array_sync_create_data, num_fences)];
const _: [(); 16] = [(); core::mem::offset_of!(hw_fence_array_sync_create_data, fences)];
const _: [(); 96] = [(); core::mem::offset_of!(hw_fence_array_sync_create_data, fence_array_fd)];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hw_fence_client_ipc_map {
    pub ipc_client_id_virt: i32, // offset=0
    pub ipc_client_id_phys: i32, // offset=4
    pub ipc_signal_id: i32, // offset=8
    pub update_rxq: bool, // offset=12
    pub signaled_update_rxq: bool, // offset=13
    pub signaled_send_ipc: bool, // offset=14
    pub txq_update_send_ipc: bool, // offset=15
}
unsafe impl Sync for hw_fence_client_ipc_map {}
const _: [(); 16] = [(); core::mem::size_of::<hw_fence_client_ipc_map>()];
const _: [(); 4] = [(); core::mem::align_of::<hw_fence_client_ipc_map>()];
const _: [(); 0] = [(); core::mem::offset_of!(hw_fence_client_ipc_map, ipc_client_id_virt)];
const _: [(); 4] = [(); core::mem::offset_of!(hw_fence_client_ipc_map, ipc_client_id_phys)];
const _: [(); 8] = [(); core::mem::offset_of!(hw_fence_client_ipc_map, ipc_signal_id)];
const _: [(); 12] = [(); core::mem::offset_of!(hw_fence_client_ipc_map, update_rxq)];
const _: [(); 13] = [(); core::mem::offset_of!(hw_fence_client_ipc_map, signaled_update_rxq)];
const _: [(); 14] = [(); core::mem::offset_of!(hw_fence_client_ipc_map, signaled_send_ipc)];
const _: [(); 15] = [(); core::mem::offset_of!(hw_fence_client_ipc_map, txq_update_send_ipc)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hw_fence_client_queue_desc {
    pub r#type: *mut hw_fence_client_type_desc, // offset=0
    pub start_offset: u32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for hw_fence_client_queue_desc {}
const _: [(); 16] = [(); core::mem::size_of::<hw_fence_client_queue_desc>()];
const _: [(); 8] = [(); core::mem::align_of::<hw_fence_client_queue_desc>()];
const _: [(); 0] = [(); core::mem::offset_of!(hw_fence_client_queue_desc, r#type)];
const _: [(); 8] = [(); core::mem::offset_of!(hw_fence_client_queue_desc, start_offset)];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hw_fence_client_type_desc {
    pub name: *mut u8, // offset=0
    pub init_id: u32, // offset=8
    pub max_clients_num: u32, // offset=12
    pub clients_num: u32, // offset=16
    pub queues_num: u32, // offset=20
    pub queue_entries: u32, // offset=24
    pub start_padding: u32, // offset=28
    pub end_padding: u32, // offset=32
    pub mem_size: u32, // offset=36
    pub txq_idx_start: u32, // offset=40
    pub txq_idx_factor: u32, // offset=44
    pub skip_txq_wr_idx: bool, // offset=48
    pub skip_fctl_ref: bool, // offset=49
    _pad_0: [u8; 6],
}
unsafe impl Sync for hw_fence_client_type_desc {}
const _: [(); 56] = [(); core::mem::size_of::<hw_fence_client_type_desc>()];
const _: [(); 8] = [(); core::mem::align_of::<hw_fence_client_type_desc>()];
const _: [(); 0] = [(); core::mem::offset_of!(hw_fence_client_type_desc, name)];
const _: [(); 8] = [(); core::mem::offset_of!(hw_fence_client_type_desc, init_id)];
const _: [(); 12] = [(); core::mem::offset_of!(hw_fence_client_type_desc, max_clients_num)];
const _: [(); 16] = [(); core::mem::offset_of!(hw_fence_client_type_desc, clients_num)];
const _: [(); 20] = [(); core::mem::offset_of!(hw_fence_client_type_desc, queues_num)];
const _: [(); 24] = [(); core::mem::offset_of!(hw_fence_client_type_desc, queue_entries)];
const _: [(); 28] = [(); core::mem::offset_of!(hw_fence_client_type_desc, start_padding)];
const _: [(); 32] = [(); core::mem::offset_of!(hw_fence_client_type_desc, end_padding)];
const _: [(); 36] = [(); core::mem::offset_of!(hw_fence_client_type_desc, mem_size)];
const _: [(); 40] = [(); core::mem::offset_of!(hw_fence_client_type_desc, txq_idx_start)];
const _: [(); 44] = [(); core::mem::offset_of!(hw_fence_client_type_desc, txq_idx_factor)];
const _: [(); 48] = [(); core::mem::offset_of!(hw_fence_client_type_desc, skip_txq_wr_idx)];
const _: [(); 49] = [(); core::mem::offset_of!(hw_fence_client_type_desc, skip_fctl_ref)];

// kernel-abi | clang sizeof=33584 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hw_fence_driver_data {
    pub dev: *mut device, // offset=0
    pub resources_ready: bool, // offset=8
    _pad_0: [u8; 3],
    pub hw_fence_table_entries: u32, // offset=12
    pub hw_fence_mem_fences_table_size: u32, // offset=16
    pub hw_fence_queue_entries: u32, // offset=20
    pub hw_fence_ctrl_queue_size: u32, // offset=24
    pub hw_fence_mem_ctrl_queues_size: u32, // offset=28
    pub hw_fence_client_queue_size: *mut hw_fence_client_queue_desc, // offset=32
    pub hw_fence_client_types: *mut hw_fence_client_type_desc, // offset=40
    pub rxq_clients_num: u32, // offset=48
    pub clients_num: u32, // offset=52
    pub hw_fences_tbl: *mut msm_hw_fence, // offset=56
    pub hlos_key_tbl: *mut u64, // offset=64
    pub hw_fences_tbl_cnt: u32, // offset=72
    _pad_1: [u8; 4],
    pub events: *mut msm_hw_fence_event, // offset=80
    pub total_events: u32, // offset=88
    _pad_2: [u8; 4],
    pub client_lock_tbl: *mut u64, // offset=96
    pub client_lock_tbl_cnt: u32, // offset=104
    _pad_3: [u8; 4],
    pub hw_fences_mem_desc: msm_hw_fence_mem_addr, // offset=112
    pub clients_locks_mem_desc: msm_hw_fence_mem_addr, // offset=144
    pub ctrl_queue_mem_desc: msm_hw_fence_mem_addr, // offset=176
    pub ctrl_queues: [msm_hw_fence_queue; 2], // offset=208
    pub io_mem_base: *mut core::ffi::c_void, // offset=304
    pub res: resource, // offset=312
    pub size: u64, // offset=376
    pub label: u32, // offset=384
    pub peer_name: u32, // offset=388
    pub rm_nb: notifier_block, // offset=392
    pub memparcel: u32, // offset=416
    pub used_mem_size: u32, // offset=420
    pub cpu_addr_cookie: *mut core::ffi::c_void, // offset=424
    pub db_label: u32, // offset=432
    _pad_4: [u8; 4],
    pub rx_dbl: *mut core::ffi::c_void, // offset=440
    pub debugfs_data: msm_hw_fence_dbg_data, // offset=448
    pub ipcc_reg_base: u64, // offset=544
    pub ipcc_io_mem: *mut core::ffi::c_void, // offset=552
    pub ipcc_size: u32, // offset=560
    pub protocol_id: u32, // offset=564
    pub ipcc_client_vid: u32, // offset=568
    pub ipcc_client_pid: u32, // offset=572
    pub ipcc_fctl_vid: u32, // offset=576
    pub ipcc_fctl_pid: u32, // offset=580
    pub ipc_clients_table: *mut hw_fence_client_ipc_map, // offset=584
    pub qtime_reg_base: u64, // offset=592
    pub qtime_io_mem: *mut core::ffi::c_void, // offset=600
    pub qtime_size: u32, // offset=608
    _pad_5: [u8; 4],
    pub clients_register_lock: mutex, // offset=616
    pub clients: *mut *mut msm_hw_fence_client, // offset=640
    pub fctl_ready: bool, // offset=648
    pub ipcc_dpu_initialized: bool, // offset=649
    pub ipcc_val_initialized: bool, // offset=650
    _pad_6: [u8; 1],
    pub dma_fence_table_lock: spinlock, // offset=652
    pub dma_fence_table: [hlist_head; 4096], // offset=656
    pub has_soccp: bool, // offset=33424
    _pad_7: [u8; 7],
    pub soccp_listener_thread: *mut task_struct, // offset=33432
    pub soccp_wait_queue: wait_queue_head, // offset=33440
    pub signaled_clients_mask: atomic_t, // offset=33464
    _pad_8: [u8; 4],
    pub soccp_props: hw_fence_soccp, // offset=33472
}
unsafe impl Sync for hw_fence_driver_data {}
const _: [(); 33584] = [(); core::mem::size_of::<hw_fence_driver_data>()];
const _: [(); 8] = [(); core::mem::align_of::<hw_fence_driver_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(hw_fence_driver_data, dev)];
const _: [(); 8] = [(); core::mem::offset_of!(hw_fence_driver_data, resources_ready)];
const _: [(); 12] = [(); core::mem::offset_of!(hw_fence_driver_data, hw_fence_table_entries)];
const _: [(); 16] = [(); core::mem::offset_of!(hw_fence_driver_data, hw_fence_mem_fences_table_size)];
const _: [(); 20] = [(); core::mem::offset_of!(hw_fence_driver_data, hw_fence_queue_entries)];
const _: [(); 24] = [(); core::mem::offset_of!(hw_fence_driver_data, hw_fence_ctrl_queue_size)];
const _: [(); 28] = [(); core::mem::offset_of!(hw_fence_driver_data, hw_fence_mem_ctrl_queues_size)];
const _: [(); 32] = [(); core::mem::offset_of!(hw_fence_driver_data, hw_fence_client_queue_size)];
const _: [(); 40] = [(); core::mem::offset_of!(hw_fence_driver_data, hw_fence_client_types)];
const _: [(); 48] = [(); core::mem::offset_of!(hw_fence_driver_data, rxq_clients_num)];
const _: [(); 52] = [(); core::mem::offset_of!(hw_fence_driver_data, clients_num)];
const _: [(); 56] = [(); core::mem::offset_of!(hw_fence_driver_data, hw_fences_tbl)];
const _: [(); 64] = [(); core::mem::offset_of!(hw_fence_driver_data, hlos_key_tbl)];
const _: [(); 72] = [(); core::mem::offset_of!(hw_fence_driver_data, hw_fences_tbl_cnt)];
const _: [(); 80] = [(); core::mem::offset_of!(hw_fence_driver_data, events)];
const _: [(); 88] = [(); core::mem::offset_of!(hw_fence_driver_data, total_events)];
const _: [(); 96] = [(); core::mem::offset_of!(hw_fence_driver_data, client_lock_tbl)];
const _: [(); 104] = [(); core::mem::offset_of!(hw_fence_driver_data, client_lock_tbl_cnt)];
const _: [(); 112] = [(); core::mem::offset_of!(hw_fence_driver_data, hw_fences_mem_desc)];
const _: [(); 144] = [(); core::mem::offset_of!(hw_fence_driver_data, clients_locks_mem_desc)];
const _: [(); 176] = [(); core::mem::offset_of!(hw_fence_driver_data, ctrl_queue_mem_desc)];
const _: [(); 208] = [(); core::mem::offset_of!(hw_fence_driver_data, ctrl_queues)];
const _: [(); 304] = [(); core::mem::offset_of!(hw_fence_driver_data, io_mem_base)];
const _: [(); 312] = [(); core::mem::offset_of!(hw_fence_driver_data, res)];
const _: [(); 376] = [(); core::mem::offset_of!(hw_fence_driver_data, size)];
const _: [(); 384] = [(); core::mem::offset_of!(hw_fence_driver_data, label)];
const _: [(); 388] = [(); core::mem::offset_of!(hw_fence_driver_data, peer_name)];
const _: [(); 392] = [(); core::mem::offset_of!(hw_fence_driver_data, rm_nb)];
const _: [(); 416] = [(); core::mem::offset_of!(hw_fence_driver_data, memparcel)];
const _: [(); 420] = [(); core::mem::offset_of!(hw_fence_driver_data, used_mem_size)];
const _: [(); 424] = [(); core::mem::offset_of!(hw_fence_driver_data, cpu_addr_cookie)];
const _: [(); 432] = [(); core::mem::offset_of!(hw_fence_driver_data, db_label)];
const _: [(); 440] = [(); core::mem::offset_of!(hw_fence_driver_data, rx_dbl)];
const _: [(); 448] = [(); core::mem::offset_of!(hw_fence_driver_data, debugfs_data)];
const _: [(); 544] = [(); core::mem::offset_of!(hw_fence_driver_data, ipcc_reg_base)];
const _: [(); 552] = [(); core::mem::offset_of!(hw_fence_driver_data, ipcc_io_mem)];
const _: [(); 560] = [(); core::mem::offset_of!(hw_fence_driver_data, ipcc_size)];
const _: [(); 564] = [(); core::mem::offset_of!(hw_fence_driver_data, protocol_id)];
const _: [(); 568] = [(); core::mem::offset_of!(hw_fence_driver_data, ipcc_client_vid)];
const _: [(); 572] = [(); core::mem::offset_of!(hw_fence_driver_data, ipcc_client_pid)];
const _: [(); 576] = [(); core::mem::offset_of!(hw_fence_driver_data, ipcc_fctl_vid)];
const _: [(); 580] = [(); core::mem::offset_of!(hw_fence_driver_data, ipcc_fctl_pid)];
const _: [(); 584] = [(); core::mem::offset_of!(hw_fence_driver_data, ipc_clients_table)];
const _: [(); 592] = [(); core::mem::offset_of!(hw_fence_driver_data, qtime_reg_base)];
const _: [(); 600] = [(); core::mem::offset_of!(hw_fence_driver_data, qtime_io_mem)];
const _: [(); 608] = [(); core::mem::offset_of!(hw_fence_driver_data, qtime_size)];
const _: [(); 616] = [(); core::mem::offset_of!(hw_fence_driver_data, clients_register_lock)];
const _: [(); 640] = [(); core::mem::offset_of!(hw_fence_driver_data, clients)];
const _: [(); 648] = [(); core::mem::offset_of!(hw_fence_driver_data, fctl_ready)];
const _: [(); 649] = [(); core::mem::offset_of!(hw_fence_driver_data, ipcc_dpu_initialized)];
const _: [(); 650] = [(); core::mem::offset_of!(hw_fence_driver_data, ipcc_val_initialized)];
const _: [(); 652] = [(); core::mem::offset_of!(hw_fence_driver_data, dma_fence_table_lock)];
const _: [(); 656] = [(); core::mem::offset_of!(hw_fence_driver_data, dma_fence_table)];
const _: [(); 33424] = [(); core::mem::offset_of!(hw_fence_driver_data, has_soccp)];
const _: [(); 33432] = [(); core::mem::offset_of!(hw_fence_driver_data, soccp_listener_thread)];
const _: [(); 33440] = [(); core::mem::offset_of!(hw_fence_driver_data, soccp_wait_queue)];
const _: [(); 33464] = [(); core::mem::offset_of!(hw_fence_driver_data, signaled_clients_mask)];
const _: [(); 33472] = [(); core::mem::offset_of!(hw_fence_driver_data, soccp_props)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hw_fence_out_clients_map {
    pub ipc_client_id_vid: i32, // offset=0
    pub ipc_client_id_pid: i32, // offset=4
    pub ipc_signal_id: i32, // offset=8
}
unsafe impl Sync for hw_fence_out_clients_map {}
const _: [(); 12] = [(); core::mem::size_of::<hw_fence_out_clients_map>()];
const _: [(); 4] = [(); core::mem::align_of::<hw_fence_out_clients_map>()];
const _: [(); 0] = [(); core::mem::offset_of!(hw_fence_out_clients_map, ipc_client_id_vid)];
const _: [(); 4] = [(); core::mem::offset_of!(hw_fence_out_clients_map, ipc_client_id_pid)];
const _: [(); 8] = [(); core::mem::offset_of!(hw_fence_out_clients_map, ipc_signal_id)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hw_fence_signal_cb {
    pub fence_cb: dma_fence_cb, // offset=0
    pub drv_data: *mut hw_fence_driver_data, // offset=24
    pub hash: u64, // offset=32
}
unsafe impl Sync for hw_fence_signal_cb {}
const _: [(); 40] = [(); core::mem::size_of::<hw_fence_signal_cb>()];
const _: [(); 8] = [(); core::mem::align_of::<hw_fence_signal_cb>()];
const _: [(); 0] = [(); core::mem::offset_of!(hw_fence_signal_cb, fence_cb)];
const _: [(); 24] = [(); core::mem::offset_of!(hw_fence_signal_cb, drv_data)];
const _: [(); 32] = [(); core::mem::offset_of!(hw_fence_signal_cb, hash)];

// kernel-abi | clang sizeof=112 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hw_fence_soccp {
    pub rproc_ph: u32, // offset=0
    _pad_0: [u8; 4],
    pub rproc: *mut rproc, // offset=8
    pub rproc_lock: mutex, // offset=16
    pub is_awake: bool, // offset=40
    _pad_1: [u8; 3],
    pub usage_cnt: refcount_struct, // offset=44
    pub ssr_nb: notifier_block, // offset=48
    pub ssr_notifier: *mut core::ffi::c_void, // offset=72
    pub ssr_wait_queue: wait_queue_head, // offset=80
    pub ssr_cnt: u32, // offset=104
    _pad_2: [u8; 4],
}
unsafe impl Sync for hw_fence_soccp {}
const _: [(); 112] = [(); core::mem::size_of::<hw_fence_soccp>()];
const _: [(); 8] = [(); core::mem::align_of::<hw_fence_soccp>()];
const _: [(); 0] = [(); core::mem::offset_of!(hw_fence_soccp, rproc_ph)];
const _: [(); 8] = [(); core::mem::offset_of!(hw_fence_soccp, rproc)];
const _: [(); 16] = [(); core::mem::offset_of!(hw_fence_soccp, rproc_lock)];
const _: [(); 40] = [(); core::mem::offset_of!(hw_fence_soccp, is_awake)];
const _: [(); 44] = [(); core::mem::offset_of!(hw_fence_soccp, usage_cnt)];
const _: [(); 48] = [(); core::mem::offset_of!(hw_fence_soccp, ssr_nb)];
const _: [(); 72] = [(); core::mem::offset_of!(hw_fence_soccp, ssr_notifier)];
const _: [(); 80] = [(); core::mem::offset_of!(hw_fence_soccp, ssr_wait_queue)];
const _: [(); 104] = [(); core::mem::offset_of!(hw_fence_soccp, ssr_cnt)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hw_fence_sync_create_data {
    pub seqno: u64, // offset=0
    pub incr_context: bool, // offset=8
    _pad_0: [u8; 3],
    pub fence: i32, // offset=12
    pub hash: u64, // offset=16
}
unsafe impl Sync for hw_fence_sync_create_data {}
const _: [(); 24] = [(); core::mem::size_of::<hw_fence_sync_create_data>()];
const _: [(); 8] = [(); core::mem::align_of::<hw_fence_sync_create_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(hw_fence_sync_create_data, seqno)];
const _: [(); 8] = [(); core::mem::offset_of!(hw_fence_sync_create_data, incr_context)];
const _: [(); 12] = [(); core::mem::offset_of!(hw_fence_sync_create_data, fence)];
const _: [(); 16] = [(); core::mem::offset_of!(hw_fence_sync_create_data, hash)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hw_fence_sync_reset_data {
    pub client_id: i32, // offset=0
    pub reset_flag: u32, // offset=4
}
unsafe impl Sync for hw_fence_sync_reset_data {}
const _: [(); 8] = [(); core::mem::size_of::<hw_fence_sync_reset_data>()];
const _: [(); 4] = [(); core::mem::align_of::<hw_fence_sync_reset_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(hw_fence_sync_reset_data, client_id)];
const _: [(); 4] = [(); core::mem::offset_of!(hw_fence_sync_reset_data, reset_flag)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hw_fence_sync_signal_data {
    pub hash: u64, // offset=0
    pub error_flag: u32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for hw_fence_sync_signal_data {}
const _: [(); 16] = [(); core::mem::size_of::<hw_fence_sync_signal_data>()];
const _: [(); 8] = [(); core::mem::align_of::<hw_fence_sync_signal_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(hw_fence_sync_signal_data, hash)];
const _: [(); 8] = [(); core::mem::offset_of!(hw_fence_sync_signal_data, error_flag)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hw_fence_sync_wait_data {
    pub fence: i32, // offset=0
    _pad_0: [u8; 4],
    pub timeout_ms: u64, // offset=8
}
unsafe impl Sync for hw_fence_sync_wait_data {}
const _: [(); 16] = [(); core::mem::size_of::<hw_fence_sync_wait_data>()];
const _: [(); 8] = [(); core::mem::align_of::<hw_fence_sync_wait_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(hw_fence_sync_wait_data, fence)];
const _: [(); 8] = [(); core::mem::offset_of!(hw_fence_sync_wait_data, timeout_ms)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hw_sync_ioctl_def {
    pub cmd: u32, // offset=0
    _pad_0: [u8; 4],
    pub func: Option<unsafe extern "C" fn(*mut hw_sync_obj, u64) -> i64>, // offset=8
    pub name: *const u8, // offset=16
}
unsafe impl Sync for hw_sync_ioctl_def {}
const _: [(); 24] = [(); core::mem::size_of::<hw_sync_ioctl_def>()];
const _: [(); 8] = [(); core::mem::align_of::<hw_sync_ioctl_def>()];
const _: [(); 0] = [(); core::mem::offset_of!(hw_sync_ioctl_def, cmd)];
const _: [(); 8] = [(); core::mem::offset_of!(hw_sync_ioctl_def, func)];
const _: [(); 16] = [(); core::mem::offset_of!(hw_sync_ioctl_def, name)];

// module-local | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hw_sync_obj {
    pub context: u64, // offset=0
    pub client_id: i32, // offset=8
    _pad_0: [u8; 4],
    pub client_handle: *mut core::ffi::c_void, // offset=16
    pub mem_descriptor: msm_hw_fence_mem_addr, // offset=24
}
unsafe impl Sync for hw_sync_obj {}
const _: [(); 56] = [(); core::mem::size_of::<hw_sync_obj>()];
const _: [(); 8] = [(); core::mem::align_of::<hw_sync_obj>()];
const _: [(); 0] = [(); core::mem::offset_of!(hw_sync_obj, context)];
const _: [(); 8] = [(); core::mem::offset_of!(hw_sync_obj, client_id)];
const _: [(); 16] = [(); core::mem::offset_of!(hw_sync_obj, client_handle)];
const _: [(); 24] = [(); core::mem::offset_of!(hw_sync_obj, mem_descriptor)];

// kernel-abi | clang sizeof=560 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct inode {
    _pad_0: [u8; 560],
}
unsafe impl Sync for inode {}
const _: [(); 560] = [(); core::mem::size_of::<inode>()];
const _: [(); 8] = [(); core::mem::align_of::<inode>()];

// kernel-abi | clang sizeof=112 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct iommu_domain {
    _pad_0: [u8; 112],
}
unsafe impl Sync for iommu_domain {}
const _: [(); 112] = [(); core::mem::size_of::<iommu_domain>()];
const _: [(); 8] = [(); core::mem::align_of::<iommu_domain>()];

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

// kernel-abi | clang sizeof=128 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_hw_fence {
    pub valid: u32, // offset=0
    pub error: u32, // offset=4
    pub ctx_id: u64, // offset=8
    pub seq_id: u64, // offset=16
    pub wait_client_mask: u64, // offset=24
    pub fence_allocator: u32, // offset=32
    pub fence_signal_client: u32, // offset=36
    pub lock: u64, // offset=40
    pub flags: u64, // offset=48
    pub parent_list: [u64; 3], // offset=56
    pub parents_cnt: u32, // offset=80
    pub pending_child_cnt: u32, // offset=84
    pub fence_create_time: u64, // offset=88
    pub fence_trigger_time: u64, // offset=96
    pub fence_wait_time: u64, // offset=104
    pub refcount: u32, // offset=112
    pub h_synx: u32, // offset=116
    pub client_data: [u64; 1], // offset=120
}
unsafe impl Sync for msm_hw_fence {}
const _: [(); 128] = [(); core::mem::size_of::<msm_hw_fence>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_hw_fence>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_hw_fence, valid)];
const _: [(); 4] = [(); core::mem::offset_of!(msm_hw_fence, error)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_hw_fence, ctx_id)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_hw_fence, seq_id)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_hw_fence, wait_client_mask)];
const _: [(); 32] = [(); core::mem::offset_of!(msm_hw_fence, fence_allocator)];
const _: [(); 36] = [(); core::mem::offset_of!(msm_hw_fence, fence_signal_client)];
const _: [(); 40] = [(); core::mem::offset_of!(msm_hw_fence, lock)];
const _: [(); 48] = [(); core::mem::offset_of!(msm_hw_fence, flags)];
const _: [(); 56] = [(); core::mem::offset_of!(msm_hw_fence, parent_list)];
const _: [(); 80] = [(); core::mem::offset_of!(msm_hw_fence, parents_cnt)];
const _: [(); 84] = [(); core::mem::offset_of!(msm_hw_fence, pending_child_cnt)];
const _: [(); 88] = [(); core::mem::offset_of!(msm_hw_fence, fence_create_time)];
const _: [(); 96] = [(); core::mem::offset_of!(msm_hw_fence, fence_trigger_time)];
const _: [(); 104] = [(); core::mem::offset_of!(msm_hw_fence, fence_wait_time)];
const _: [(); 112] = [(); core::mem::offset_of!(msm_hw_fence, refcount)];
const _: [(); 116] = [(); core::mem::offset_of!(msm_hw_fence, h_synx)];
const _: [(); 120] = [(); core::mem::offset_of!(msm_hw_fence, client_data)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_hw_fence_cb_data {
    pub data: *mut core::ffi::c_void, // offset=0
    pub fence: *mut dma_fence, // offset=8
}
unsafe impl Sync for msm_hw_fence_cb_data {}
const _: [(); 16] = [(); core::mem::size_of::<msm_hw_fence_cb_data>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_hw_fence_cb_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_hw_fence_cb_data, data)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_hw_fence_cb_data, fence)];

// kernel-abi | clang sizeof=256 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_hw_fence_client {
    pub client_id: u32, // offset=0
    pub client_id_ext: u32, // offset=4
    pub mem_descriptor: msm_hw_fence_mem_addr, // offset=8
    pub queues: [msm_hw_fence_queue; 2], // offset=40
    pub queues_num: i32, // offset=136
    _pad_0: [u8; 4],
    pub fence_error_cb: Option<unsafe extern "C" fn(u32, i32, *mut core::ffi::c_void)>, // offset=144
    pub fence_error_cb_userdata: *mut core::ffi::c_void, // offset=152
    pub error_cb_lock: mutex, // offset=160
    pub ipc_signal_id: i32, // offset=184
    pub ipc_client_vid: i32, // offset=188
    pub ipc_client_pid: i32, // offset=192
    pub update_rxq: bool, // offset=196
    pub signaled_update_rxq: bool, // offset=197
    pub signaled_send_ipc: bool, // offset=198
    pub txq_update_send_ipc: bool, // offset=199
    pub skip_fctl_ref: bool, // offset=200
    _pad_1: [u8; 7],
    pub context_id: u64, // offset=208
    pub seqno: atomic_t, // offset=216
    pub kref: kref, // offset=220
    pub wait_queue: wait_queue_head, // offset=224
    pub val_signal: atomic_t, // offset=248
    _pad_2: [u8; 4],
}
unsafe impl Sync for msm_hw_fence_client {}
const _: [(); 256] = [(); core::mem::size_of::<msm_hw_fence_client>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_hw_fence_client>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_hw_fence_client, client_id)];
const _: [(); 4] = [(); core::mem::offset_of!(msm_hw_fence_client, client_id_ext)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_hw_fence_client, mem_descriptor)];
const _: [(); 40] = [(); core::mem::offset_of!(msm_hw_fence_client, queues)];
const _: [(); 136] = [(); core::mem::offset_of!(msm_hw_fence_client, queues_num)];
const _: [(); 144] = [(); core::mem::offset_of!(msm_hw_fence_client, fence_error_cb)];
const _: [(); 152] = [(); core::mem::offset_of!(msm_hw_fence_client, fence_error_cb_userdata)];
const _: [(); 160] = [(); core::mem::offset_of!(msm_hw_fence_client, error_cb_lock)];
const _: [(); 184] = [(); core::mem::offset_of!(msm_hw_fence_client, ipc_signal_id)];
const _: [(); 188] = [(); core::mem::offset_of!(msm_hw_fence_client, ipc_client_vid)];
const _: [(); 192] = [(); core::mem::offset_of!(msm_hw_fence_client, ipc_client_pid)];
const _: [(); 196] = [(); core::mem::offset_of!(msm_hw_fence_client, update_rxq)];
const _: [(); 197] = [(); core::mem::offset_of!(msm_hw_fence_client, signaled_update_rxq)];
const _: [(); 198] = [(); core::mem::offset_of!(msm_hw_fence_client, signaled_send_ipc)];
const _: [(); 199] = [(); core::mem::offset_of!(msm_hw_fence_client, txq_update_send_ipc)];
const _: [(); 200] = [(); core::mem::offset_of!(msm_hw_fence_client, skip_fctl_ref)];
const _: [(); 208] = [(); core::mem::offset_of!(msm_hw_fence_client, context_id)];
const _: [(); 216] = [(); core::mem::offset_of!(msm_hw_fence_client, seqno)];
const _: [(); 220] = [(); core::mem::offset_of!(msm_hw_fence_client, kref)];
const _: [(); 224] = [(); core::mem::offset_of!(msm_hw_fence_client, wait_queue)];
const _: [(); 248] = [(); core::mem::offset_of!(msm_hw_fence_client, val_signal)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_hw_fence_create_params {
    _pad_0: [u8; 8],
    pub handle: *mut u64, // offset=8
    pub fence: *mut core::ffi::c_void, // offset=16
    _pad_1: [u8; 8],
}
unsafe impl Sync for msm_hw_fence_create_params {}
const _: [(); 32] = [(); core::mem::size_of::<msm_hw_fence_create_params>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_hw_fence_create_params>()];
const _: [(); 8] = [(); core::mem::offset_of!(msm_hw_fence_create_params, handle)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_hw_fence_create_params, fence)];

// kernel-abi | clang sizeof=96 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_hw_fence_dbg_data {
    pub root: *mut dentry, // offset=0
    pub entry_rd: bool, // offset=8
    _pad_0: [u8; 7],
    pub context_rd: u64, // offset=16
    pub seqno_rd: u64, // offset=24
    pub client_id_rd: u32, // offset=32
    pub hw_fence_sim_release_delay: u32, // offset=36
    pub create_hw_fences: bool, // offset=40
    _pad_1: [u8; 7],
    pub clients_list: list_head, // offset=48
    pub clients_list_lock: mutex, // offset=64
    pub lock_wake_cnt: u64, // offset=88
}
unsafe impl Sync for msm_hw_fence_dbg_data {}
const _: [(); 96] = [(); core::mem::size_of::<msm_hw_fence_dbg_data>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_hw_fence_dbg_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_hw_fence_dbg_data, root)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_hw_fence_dbg_data, entry_rd)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_hw_fence_dbg_data, context_rd)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_hw_fence_dbg_data, seqno_rd)];
const _: [(); 32] = [(); core::mem::offset_of!(msm_hw_fence_dbg_data, client_id_rd)];
const _: [(); 36] = [(); core::mem::offset_of!(msm_hw_fence_dbg_data, hw_fence_sim_release_delay)];
const _: [(); 40] = [(); core::mem::offset_of!(msm_hw_fence_dbg_data, create_hw_fences)];
const _: [(); 48] = [(); core::mem::offset_of!(msm_hw_fence_dbg_data, clients_list)];
const _: [(); 64] = [(); core::mem::offset_of!(msm_hw_fence_dbg_data, clients_list_lock)];
const _: [(); 88] = [(); core::mem::offset_of!(msm_hw_fence_dbg_data, lock_wake_cnt)];

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_hw_fence_event {
    pub time: u64, // offset=0
    pub cpu: u32, // offset=8
    pub data_cnt: u32, // offset=12
    pub data: [u32; 12], // offset=16
}
unsafe impl Sync for msm_hw_fence_event {}
const _: [(); 64] = [(); core::mem::size_of::<msm_hw_fence_event>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_hw_fence_event>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_hw_fence_event, time)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_hw_fence_event, cpu)];
const _: [(); 12] = [(); core::mem::offset_of!(msm_hw_fence_event, data_cnt)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_hw_fence_event, data)];

// kernel-abi | clang sizeof=56 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_hw_fence_hfi_queue_header {
    _pad_0: [u8; 4],
    pub start_addr: u32, // offset=4
    pub r#type: u32, // offset=8
    pub queue_size: u32, // offset=12
    pub pkt_size: u32, // offset=16
    _pad_1: [u8; 8],
    pub tx_wm: u32, // offset=28
    _pad_2: [u8; 16],
    pub read_index: u32, // offset=48
    pub write_index: u32, // offset=52
}
unsafe impl Sync for msm_hw_fence_hfi_queue_header {}
const _: [(); 56] = [(); core::mem::size_of::<msm_hw_fence_hfi_queue_header>()];
const _: [(); 4] = [(); core::mem::align_of::<msm_hw_fence_hfi_queue_header>()];
const _: [(); 4] = [(); core::mem::offset_of!(msm_hw_fence_hfi_queue_header, start_addr)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_hw_fence_hfi_queue_header, r#type)];
const _: [(); 12] = [(); core::mem::offset_of!(msm_hw_fence_hfi_queue_header, queue_size)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_hw_fence_hfi_queue_header, pkt_size)];
const _: [(); 28] = [(); core::mem::offset_of!(msm_hw_fence_hfi_queue_header, tx_wm)];
const _: [(); 48] = [(); core::mem::offset_of!(msm_hw_fence_hfi_queue_header, read_index)];
const _: [(); 52] = [(); core::mem::offset_of!(msm_hw_fence_hfi_queue_header, write_index)];

// kernel-abi | clang sizeof=192 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_hw_fence_hfi_queue_header_v2 {
    _pad_0: [u8; 28],
    pub tx_wm: u32, // offset=28
    _pad_1: [u8; 32],
    pub read_index: u32, // offset=64
    _pad_2: [u8; 60],
    pub write_index: u32, // offset=128
    _pad_3: [u8; 60],
}
unsafe impl Sync for msm_hw_fence_hfi_queue_header_v2 {}
const _: [(); 192] = [(); core::mem::size_of::<msm_hw_fence_hfi_queue_header_v2>()];
const _: [(); 4] = [(); core::mem::align_of::<msm_hw_fence_hfi_queue_header_v2>()];
const _: [(); 28] = [(); core::mem::offset_of!(msm_hw_fence_hfi_queue_header_v2, tx_wm)];
const _: [(); 64] = [(); core::mem::offset_of!(msm_hw_fence_hfi_queue_header_v2, read_index)];
const _: [(); 128] = [(); core::mem::offset_of!(msm_hw_fence_hfi_queue_header_v2, write_index)];

// kernel-abi | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_hw_fence_hfi_queue_table_header {
    pub version: u32, // offset=0
    pub size: u32, // offset=4
    pub qhdr0_offset: u32, // offset=8
    pub qhdr_size: u32, // offset=12
    pub num_q: u32, // offset=16
    pub num_active_q: u32, // offset=20
}
unsafe impl Sync for msm_hw_fence_hfi_queue_table_header {}
const _: [(); 24] = [(); core::mem::size_of::<msm_hw_fence_hfi_queue_table_header>()];
const _: [(); 4] = [(); core::mem::align_of::<msm_hw_fence_hfi_queue_table_header>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_hw_fence_hfi_queue_table_header, version)];
const _: [(); 4] = [(); core::mem::offset_of!(msm_hw_fence_hfi_queue_table_header, size)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_hw_fence_hfi_queue_table_header, qhdr0_offset)];
const _: [(); 12] = [(); core::mem::offset_of!(msm_hw_fence_hfi_queue_table_header, qhdr_size)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_hw_fence_hfi_queue_table_header, num_q)];
const _: [(); 20] = [(); core::mem::offset_of!(msm_hw_fence_hfi_queue_table_header, num_active_q)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_hw_fence_mem_addr {
    pub virtual_addr: *mut core::ffi::c_void, // offset=0
    pub device_addr: u64, // offset=8
    pub size: u64, // offset=16
    pub mem_data: *mut core::ffi::c_void, // offset=24
}
unsafe impl Sync for msm_hw_fence_mem_addr {}
const _: [(); 32] = [(); core::mem::size_of::<msm_hw_fence_mem_addr>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_hw_fence_mem_addr>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_hw_fence_mem_addr, virtual_addr)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_hw_fence_mem_addr, device_addr)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_hw_fence_mem_addr, size)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_hw_fence_mem_addr, mem_data)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_hw_fence_queue {
    pub va_queue: *mut core::ffi::c_void, // offset=0
    pub q_size_bytes: u32, // offset=8
    _pad_0: [u8; 4],
    pub va_header: *mut core::ffi::c_void, // offset=16
    pub pa_queue: u64, // offset=24
    pub rd_wr_idx_start: u32, // offset=32
    pub rd_wr_idx_factor: u32, // offset=36
    pub skip_wr_idx: bool, // offset=40
    _pad_1: [u8; 7],
}
unsafe impl Sync for msm_hw_fence_queue {}
const _: [(); 48] = [(); core::mem::size_of::<msm_hw_fence_queue>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_hw_fence_queue>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_hw_fence_queue, va_queue)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_hw_fence_queue, q_size_bytes)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_hw_fence_queue, va_header)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_hw_fence_queue, pa_queue)];
const _: [(); 32] = [(); core::mem::offset_of!(msm_hw_fence_queue, rd_wr_idx_start)];
const _: [(); 36] = [(); core::mem::offset_of!(msm_hw_fence_queue, rd_wr_idx_factor)];
const _: [(); 40] = [(); core::mem::offset_of!(msm_hw_fence_queue, skip_wr_idx)];

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_hw_fence_queue_payload {
    pub size: u32, // offset=0
    pub r#type: u16, // offset=4
    pub version: u16, // offset=6
    pub ctxt_id: u64, // offset=8
    pub seqno: u64, // offset=16
    pub hash: u64, // offset=24
    pub flags: u64, // offset=32
    pub client_data: u64, // offset=40
    pub error: u32, // offset=48
    pub timestamp_lo: u32, // offset=52
    pub timestamp_hi: u32, // offset=56
    _pad_0: [u8; 4],
}
unsafe impl Sync for msm_hw_fence_queue_payload {}
const _: [(); 64] = [(); core::mem::size_of::<msm_hw_fence_queue_payload>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_hw_fence_queue_payload>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_hw_fence_queue_payload, size)];
const _: [(); 4] = [(); core::mem::offset_of!(msm_hw_fence_queue_payload, r#type)];
const _: [(); 6] = [(); core::mem::offset_of!(msm_hw_fence_queue_payload, version)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_hw_fence_queue_payload, ctxt_id)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_hw_fence_queue_payload, seqno)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_hw_fence_queue_payload, hash)];
const _: [(); 32] = [(); core::mem::offset_of!(msm_hw_fence_queue_payload, flags)];
const _: [(); 40] = [(); core::mem::offset_of!(msm_hw_fence_queue_payload, client_data)];
const _: [(); 48] = [(); core::mem::offset_of!(msm_hw_fence_queue_payload, error)];
const _: [(); 52] = [(); core::mem::offset_of!(msm_hw_fence_queue_payload, timestamp_lo)];
const _: [(); 56] = [(); core::mem::offset_of!(msm_hw_fence_queue_payload, timestamp_hi)];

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
    _pad_0: [u8; 8],
    pub priority: i32, // offset=16
    _pad_1: [u8; 4],
}
unsafe impl Sync for notifier_block {}
const _: [(); 24] = [(); core::mem::size_of::<notifier_block>()];
const _: [(); 8] = [(); core::mem::align_of::<notifier_block>()];
const _: [(); 0] = [(); core::mem::offset_of!(notifier_block, notifier_call)];
const _: [(); 16] = [(); core::mem::offset_of!(notifier_block, priority)];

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

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct qcom_ssr_notify_data {
    _pad_0: [u8; 8],
    pub crashed: bool, // offset=8
    _pad_1: [u8; 7],
}
unsafe impl Sync for qcom_ssr_notify_data {}
const _: [(); 16] = [(); core::mem::size_of::<qcom_ssr_notify_data>()];
const _: [(); 8] = [(); core::mem::align_of::<qcom_ssr_notify_data>()];
const _: [(); 8] = [(); core::mem::offset_of!(qcom_ssr_notify_data, crashed)];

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

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct resource {
    pub start: u64, // offset=0
    pub end: u64, // offset=8
    pub name: *const u8, // offset=16
    _pad_0: [u8; 40],
}
unsafe impl Sync for resource {}
const _: [(); 64] = [(); core::mem::size_of::<resource>()];
const _: [(); 8] = [(); core::mem::align_of::<resource>()];
const _: [(); 0] = [(); core::mem::offset_of!(resource, start)];
const _: [(); 8] = [(); core::mem::offset_of!(resource, end)];
const _: [(); 16] = [(); core::mem::offset_of!(resource, name)];

// kernel-abi | clang sizeof=1360 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct rproc {
    _pad_0: [u8; 1360],
}
unsafe impl Sync for rproc {}
const _: [(); 1360] = [(); core::mem::size_of::<rproc>()];
const _: [(); 8] = [(); core::mem::align_of::<rproc>()];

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

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_create_params {
    _pad_0: [u8; 8],
    pub h_synx: *mut u32, // offset=8
    pub fence: *mut core::ffi::c_void, // offset=16
    pub flags: u32, // offset=24
    _pad_1: [u8; 4],
}
unsafe impl Sync for synx_create_params {}
const _: [(); 32] = [(); core::mem::size_of::<synx_create_params>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_create_params>()];
const _: [(); 8] = [(); core::mem::offset_of!(synx_create_params, h_synx)];
const _: [(); 16] = [(); core::mem::offset_of!(synx_create_params, fence)];
const _: [(); 24] = [(); core::mem::offset_of!(synx_create_params, flags)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_hwfence_interops {
    pub share_handle_status: Option<unsafe extern "C" fn(*mut synx_import_indv_params, u32, *mut u32) -> i32>, // offset=0
    pub get_fence: Option<unsafe extern "C" fn(u32) -> *mut core::ffi::c_void>, // offset=8
    pub notify_recover: Option<unsafe extern "C" fn(u32) -> i32>, // offset=16
    _pad_0: [u8; 16],
}
unsafe impl Sync for synx_hwfence_interops {}
const _: [(); 40] = [(); core::mem::size_of::<synx_hwfence_interops>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_hwfence_interops>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_hwfence_interops, share_handle_status)];
const _: [(); 8] = [(); core::mem::offset_of!(synx_hwfence_interops, get_fence)];
const _: [(); 16] = [(); core::mem::offset_of!(synx_hwfence_interops, notify_recover)];

// kernel-abi | clang sizeof=16 align=8 packed=false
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

// kernel-abi | clang sizeof=24 align=8 packed=false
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

// kernel-abi | clang sizeof=48 align=8 packed=false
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

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_initialization_params {
    _pad_0: [u8; 8],
    pub ptr: *mut synx_queue_desc, // offset=8
    pub id: u32, // offset=16
    _pad_1: [u8; 4],
}
unsafe impl Sync for synx_initialization_params {}
const _: [(); 24] = [(); core::mem::size_of::<synx_initialization_params>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_initialization_params>()];
const _: [(); 8] = [(); core::mem::offset_of!(synx_initialization_params, ptr)];
const _: [(); 16] = [(); core::mem::offset_of!(synx_initialization_params, id)];

// kernel-abi | clang sizeof=128 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_ops {
    pub uninitialize: Option<unsafe extern "C" fn(*mut synx_session) -> i32>, // offset=0
    pub create: Option<unsafe extern "C" fn(*mut synx_session, *mut synx_create_params) -> i32>, // offset=8
    _pad_0: [u8; 16],
    pub signal: Option<unsafe extern "C" fn(*mut synx_session, u32, u32) -> i32>, // offset=32
    _pad_1: [u8; 16],
    pub wait: Option<unsafe extern "C" fn(*mut synx_session, u32, u64) -> i32>, // offset=56
    _pad_2: [u8; 8],
    pub get_status: Option<unsafe extern "C" fn(*mut synx_session, u32) -> i32>, // offset=72
    pub import: Option<unsafe extern "C" fn(*mut synx_session, *mut synx_import_params) -> i32>, // offset=80
    pub get_fence: Option<unsafe extern "C" fn(*mut synx_session, u32) -> *mut core::ffi::c_void>, // offset=88
    pub release: Option<unsafe extern "C" fn(*mut synx_session, u32) -> i32>, // offset=96
    _pad_3: [u8; 24],
}
unsafe impl Sync for synx_ops {}
const _: [(); 128] = [(); core::mem::size_of::<synx_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_ops, uninitialize)];
const _: [(); 8] = [(); core::mem::offset_of!(synx_ops, create)];
const _: [(); 32] = [(); core::mem::offset_of!(synx_ops, signal)];
const _: [(); 56] = [(); core::mem::offset_of!(synx_ops, wait)];
const _: [(); 72] = [(); core::mem::offset_of!(synx_ops, get_status)];
const _: [(); 80] = [(); core::mem::offset_of!(synx_ops, import)];
const _: [(); 88] = [(); core::mem::offset_of!(synx_ops, get_fence)];
const _: [(); 96] = [(); core::mem::offset_of!(synx_ops, release)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct synx_queue_desc {
    _pad_0: [u8; 32],
}
unsafe impl Sync for synx_queue_desc {}
const _: [(); 32] = [(); core::mem::size_of::<synx_queue_desc>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_queue_desc>()];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_session {
    pub r#type: u32, // offset=0
    _pad_0: [u8; 4],
    pub client: *mut core::ffi::c_void, // offset=8
    _pad_1: [u8; 8],
}
unsafe impl Sync for synx_session {}
const _: [(); 24] = [(); core::mem::size_of::<synx_session>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_session>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_session, r#type)];
const _: [(); 8] = [(); core::mem::offset_of!(synx_session, client)];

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

pub type hw_fence_ioctl_t = Option<unsafe extern "C" fn(*mut hw_sync_obj, u64) -> i64>;
