// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum qmi_array_type
pub const NO_ARRAY: u32 = 0 as u32;
pub const STATIC_ARRAY: u32 = 1 as u32;
pub const VAR_LEN_ARRAY: u32 = 2 as u32;

// enum qmi_elem_type
pub const QMI_EOTI: u32 = 0 as u32;
pub const QMI_OPT_FLAG: u32 = 1 as u32;
pub const QMI_DATA_LEN: u32 = 2 as u32;
pub const QMI_UNSIGNED_1_BYTE: u32 = 3 as u32;
pub const QMI_UNSIGNED_2_BYTE: u32 = 4 as u32;
pub const QMI_UNSIGNED_4_BYTE: u32 = 5 as u32;
pub const QMI_UNSIGNED_8_BYTE: u32 = 6 as u32;
pub const QMI_SIGNED_2_BYTE_ENUM: u32 = 7 as u32;
pub const QMI_SIGNED_4_BYTE_ENUM: u32 = 8 as u32;
pub const QMI_STRUCT: u32 = 9 as u32;
pub const QMI_STRING: u32 = 10 as u32;

// kernel-abi | clang sizeof=208 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct device_node {
    _pad_0: [u8; 208],
}
unsafe impl Sync for device_node {}
const _: [(); 208] = [(); core::mem::size_of::<device_node>()];
const _: [(); 8] = [(); core::mem::align_of::<device_node>()];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qmi_elem_info {
    pub data_type: u32, // offset=0
    pub elem_len: u32, // offset=4
    pub elem_size: u32, // offset=8
    pub array_type: u32, // offset=12
    pub tlv_type: u8, // offset=16
    _pad_0: [u8; 3],
    pub offset: u32, // offset=20
    pub ei_array: *const qmi_elem_info, // offset=24
}
unsafe impl Sync for qmi_elem_info {}
const _: [(); 32] = [(); core::mem::size_of::<qmi_elem_info>()];
const _: [(); 8] = [(); core::mem::align_of::<qmi_elem_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(qmi_elem_info, data_type)];
const _: [(); 4] = [(); core::mem::offset_of!(qmi_elem_info, elem_len)];
const _: [(); 8] = [(); core::mem::offset_of!(qmi_elem_info, elem_size)];
const _: [(); 12] = [(); core::mem::offset_of!(qmi_elem_info, array_type)];
const _: [(); 16] = [(); core::mem::offset_of!(qmi_elem_info, tlv_type)];
const _: [(); 20] = [(); core::mem::offset_of!(qmi_elem_info, offset)];
const _: [(); 24] = [(); core::mem::offset_of!(qmi_elem_info, ei_array)];

