// ===========================================================================
// LAYER 1: Module Core Logic — device_management_service_v01
// Source: qcom/opensource/wlan/platform/cnss_utils/device_management_service_v01.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    #[unsafe(no_mangle)]
    pub static mut dms_get_mac_address_req_msg_v01_ei: [qmi_elem_info; 2] = unsafe { { let mut __init: [qmi_elem_info; 2] = core::mem::zeroed();
__init[0].data_type = (((8 as i32)) as u32);
__init[0].elem_len = (((1 as i32)) as u32);
__init[0].elem_size = (((4u64)) as u32);
__init[0].array_type = (0 as u32);
__init[0].tlv_type = (((1 as i32)) as u8);
__init[0].offset = (0 as u32);
__init[1].data_type = (0 as u32);
__init[1].array_type = (0 as u32);
__init[1].tlv_type = (0 as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut dms_get_mac_address_resp_msg_v01_ei: [qmi_elem_info; 5] = unsafe { { let mut __init: [qmi_elem_info; 5] = core::mem::zeroed();
__init[0].data_type = (((9 as i32)) as u32);
__init[0].elem_len = (((1 as i32)) as u32);
__init[0].elem_size = (((4u64)) as u32);
__init[0].array_type = (0 as u32);
__init[0].tlv_type = (((2 as i32)) as u8);
__init[0].offset = (0 as u32);
__init[0].ei_array = (((&raw const (qmi_response_type_v01_ei))) as *const qmi_elem_info);
__init[1].data_type = (((1 as i32)) as u32);
__init[1].elem_len = (((1 as i32)) as u32);
__init[1].elem_size = (((1u64)) as u32);
__init[1].array_type = (0 as u32);
__init[1].tlv_type = (((16 as i32)) as u8);
__init[1].offset = (((4 as u64)) as u32);
__init[2].data_type = (((2 as i32)) as u32);
__init[2].elem_len = (((1 as i32)) as u32);
__init[2].elem_size = (((1u64)) as u32);
__init[2].array_type = (0 as u32);
__init[2].tlv_type = (((16 as i32)) as u8);
__init[2].offset = (((8 as u64)) as u32);
__init[3].data_type = (((3 as i32)) as u32);
__init[3].elem_len = (((8 as i32)) as u32);
__init[3].elem_size = (((1u64)) as u32);
__init[3].array_type = (((2 as i32)) as u32);
__init[3].tlv_type = (((16 as i32)) as u8);
__init[3].offset = (((12 as u64)) as u32);
__init[4].data_type = (0 as u32);
__init[4].array_type = (0 as u32);
__init[4].tlv_type = (0 as u8);
__init } };
}
pub use __globals::dms_get_mac_address_req_msg_v01_ei;
pub use __globals::dms_get_mac_address_resp_msg_v01_ei;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_dms_get_mac_address_req_msg_v01_ei: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad dms_get_mac_address_req_msg_v01_ei ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_dms_get_mac_address_resp_msg_v01_ei: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad dms_get_mac_address_resp_msg_v01_ei ; .previous");

