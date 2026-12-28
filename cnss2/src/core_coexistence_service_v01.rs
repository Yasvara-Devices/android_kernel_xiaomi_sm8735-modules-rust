// ===========================================================================
// LAYER 1: Module Core Logic — coexistence_service_v01
// Source: qcom/opensource/wlan/platform/cnss2/coexistence_service_v01.c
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
    pub static mut coex_antenna_switch_to_wlan_req_msg_v01_ei: [qmi_elem_info; 2] = unsafe { { let mut __init: [qmi_elem_info; 2] = core::mem::zeroed();
__init[0].data_type = (((6 as i32)) as u32);
__init[0].elem_len = (((1 as i32)) as u32);
__init[0].elem_size = (((8u64)) as u32);
__init[0].array_type = (0 as u32);
__init[0].tlv_type = (((1 as i32)) as u8);
__init[0].offset = (0 as u32);
__init[1].data_type = (0 as u32);
__init[1].array_type = (0 as u32);
__init[1].tlv_type = (0 as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut coex_antenna_switch_to_wlan_resp_msg_v01_ei: [qmi_elem_info; 4] = unsafe { { let mut __init: [qmi_elem_info; 4] = core::mem::zeroed();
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
__init[2].data_type = (((6 as i32)) as u32);
__init[2].elem_len = (((1 as i32)) as u32);
__init[2].elem_size = (((8u64)) as u32);
__init[2].array_type = (0 as u32);
__init[2].tlv_type = (((16 as i32)) as u8);
__init[2].offset = (((8 as u64)) as u32);
__init[3].data_type = (0 as u32);
__init[3].array_type = (0 as u32);
__init[3].tlv_type = (0 as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut coex_antenna_switch_to_mdm_req_msg_v01_ei: [qmi_elem_info; 2] = unsafe { { let mut __init: [qmi_elem_info; 2] = core::mem::zeroed();
__init[0].data_type = (((6 as i32)) as u32);
__init[0].elem_len = (((1 as i32)) as u32);
__init[0].elem_size = (((8u64)) as u32);
__init[0].array_type = (0 as u32);
__init[0].tlv_type = (((1 as i32)) as u8);
__init[0].offset = (0 as u32);
__init[1].data_type = (0 as u32);
__init[1].array_type = (0 as u32);
__init[1].tlv_type = (0 as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut coex_antenna_switch_to_mdm_resp_msg_v01_ei: [qmi_elem_info; 2] = unsafe { { let mut __init: [qmi_elem_info; 2] = core::mem::zeroed();
__init[0].data_type = (((9 as i32)) as u32);
__init[0].elem_len = (((1 as i32)) as u32);
__init[0].elem_size = (((4u64)) as u32);
__init[0].array_type = (0 as u32);
__init[0].tlv_type = (((2 as i32)) as u8);
__init[0].offset = (0 as u32);
__init[0].ei_array = (((&raw const (qmi_response_type_v01_ei))) as *const qmi_elem_info);
__init[1].data_type = (0 as u32);
__init[1].array_type = (0 as u32);
__init[1].tlv_type = (0 as u8);
__init } };
}
pub use __globals::coex_antenna_switch_to_wlan_req_msg_v01_ei;
pub use __globals::coex_antenna_switch_to_wlan_resp_msg_v01_ei;
pub use __globals::coex_antenna_switch_to_mdm_req_msg_v01_ei;
pub use __globals::coex_antenna_switch_to_mdm_resp_msg_v01_ei;

