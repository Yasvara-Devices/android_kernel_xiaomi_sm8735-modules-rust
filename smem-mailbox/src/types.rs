// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum irqreturn
pub const IRQ_NONE: u32 = 0 as u32;
pub const IRQ_HANDLED: u32 = 1 as u32;
pub const IRQ_WAKE_THREAD: u32 = 2 as u32;

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct alloc_tag {
    _pad_0: [u8; 40],
}
unsafe impl Sync for alloc_tag {}
const _: [(); 40] = [(); core::mem::size_of::<alloc_tag>()];
const _: [(); 8] = [(); core::mem::align_of::<alloc_tag>()];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct client_info {
    pub id: u32, // offset=0
    pub start_loc: u32, // offset=4
    pub read_size: u32, // offset=8
    pub write_size: u32, // offset=12
}
unsafe impl Sync for client_info {}
const _: [(); 16] = [(); core::mem::size_of::<client_info>()];
const _: [(); 4] = [(); core::mem::align_of::<client_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(client_info, id)];
const _: [(); 4] = [(); core::mem::offset_of!(client_info, start_loc)];
const _: [(); 8] = [(); core::mem::offset_of!(client_info, read_size)];
const _: [(); 12] = [(); core::mem::offset_of!(client_info, write_size)];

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

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mailbox_smp2p {
    pub smem_state: *mut qcom_smem_state, // offset=0
    pub smem_bit: u32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for mailbox_smp2p {}
const _: [(); 16] = [(); core::mem::size_of::<mailbox_smp2p>()];
const _: [(); 8] = [(); core::mem::align_of::<mailbox_smp2p>()];
const _: [(); 0] = [(); core::mem::offset_of!(mailbox_smp2p, smem_state)];
const _: [(); 8] = [(); core::mem::offset_of!(mailbox_smp2p, smem_bit)];

// kernel-abi | clang sizeof=1216 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct module {
    _pad_0: [u8; 1216],
}
unsafe impl Sync for module {}
const _: [(); 1216] = [(); core::mem::size_of::<module>()];
const _: [(); 64] = [(); core::mem::align_of::<module>()];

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

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qcom_smem_state { _opaque: [u8; 0] }
unsafe impl Sync for qcom_smem_state {}

// module-local | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct smem_client_channel {
    pub list: list_head, // offset=0
    pub id: u32, // offset=16
    pub start_loc: u32, // offset=20
    pub read_size: u32, // offset=24
    pub write_size: u32, // offset=28
    pub client_connected: bool, // offset=32
    pub irq_name: [u8; 24], // offset=33
    _pad_0: [u8; 7],
    pub urgent_cb: Option<unsafe extern "C" fn(u16)>, // offset=64
}
unsafe impl Sync for smem_client_channel {}
const _: [(); 72] = [(); core::mem::size_of::<smem_client_channel>()];
const _: [(); 8] = [(); core::mem::align_of::<smem_client_channel>()];
const _: [(); 0] = [(); core::mem::offset_of!(smem_client_channel, list)];
const _: [(); 16] = [(); core::mem::offset_of!(smem_client_channel, id)];
const _: [(); 20] = [(); core::mem::offset_of!(smem_client_channel, start_loc)];
const _: [(); 24] = [(); core::mem::offset_of!(smem_client_channel, read_size)];
const _: [(); 28] = [(); core::mem::offset_of!(smem_client_channel, write_size)];
const _: [(); 32] = [(); core::mem::offset_of!(smem_client_channel, client_connected)];
const _: [(); 33] = [(); core::mem::offset_of!(smem_client_channel, irq_name)];
const _: [(); 64] = [(); core::mem::offset_of!(smem_client_channel, urgent_cb)];

// module-local | clang sizeof=80 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct smem_info {
    pub start_cookie: u32, // offset=0
    pub version: u32, // offset=4
    pub num_of_clients: u32, // offset=8
    pub clients: [client_info; 4], // offset=12
    pub end_cookie: u32, // offset=76
}
unsafe impl Sync for smem_info {}
const _: [(); 80] = [(); core::mem::size_of::<smem_info>()];
const _: [(); 4] = [(); core::mem::align_of::<smem_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(smem_info, start_cookie)];
const _: [(); 4] = [(); core::mem::offset_of!(smem_info, version)];
const _: [(); 8] = [(); core::mem::offset_of!(smem_info, num_of_clients)];
const _: [(); 12] = [(); core::mem::offset_of!(smem_info, clients)];
const _: [(); 76] = [(); core::mem::offset_of!(smem_info, end_cookie)];

// module-local | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct tlv {
    pub r#type: u16, // offset=0
    pub length: u16, // offset=2
}
unsafe impl Sync for tlv {}
const _: [(); 4] = [(); core::mem::size_of::<tlv>()];
const _: [(); 2] = [(); core::mem::align_of::<tlv>()];
const _: [(); 0] = [(); core::mem::offset_of!(tlv, r#type)];
const _: [(); 2] = [(); core::mem::offset_of!(tlv, length)];

