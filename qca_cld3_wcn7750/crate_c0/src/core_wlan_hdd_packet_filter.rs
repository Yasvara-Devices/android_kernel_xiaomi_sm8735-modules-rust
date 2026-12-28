// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_packet_filter
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_packet_filter.c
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
    pub static mut packet_filter_default_rules: [pkt_filter_cfg; 6] = unsafe { { let mut __init: [pkt_filter_cfg; 6] = core::mem::zeroed();
__init[0].filter_action = (((1 as i32)) as u8);
__init[0].filter_id = (0 as u8);
__init[0].num_params = (((3 as i32)) as u8);
__init[0].params_data[0].protocol_layer = (((1 as i32)) as u8);
__init[0].params_data[0].compare_flag = (((5 as i32)) as u8);
__init[0].params_data[0].data_offset = (0 as u8);
__init[0].params_data[0].data_length = (((1 as i32)) as u8);
__init[0].params_data[0].compare_data[0] = (((1 as i32)) as u8);
__init[0].params_data[0].compare_data[1] = (0 as u8);
__init[0].params_data[0].compare_data[2] = (0 as u8);
__init[0].params_data[0].compare_data[3] = (0 as u8);
__init[0].params_data[0].compare_data[4] = (0 as u8);
__init[0].params_data[0].compare_data[5] = (0 as u8);
__init[0].params_data[0].compare_data[6] = (0 as u8);
__init[0].params_data[0].compare_data[7] = (0 as u8);
__init[0].params_data[0].data_mask[0] = (0 as u8);
__init[0].params_data[0].data_mask[1] = (0 as u8);
__init[0].params_data[0].data_mask[2] = (0 as u8);
__init[0].params_data[0].data_mask[3] = (0 as u8);
__init[0].params_data[0].data_mask[4] = (0 as u8);
__init[0].params_data[0].data_mask[5] = (0 as u8);
__init[0].params_data[0].data_mask[6] = (0 as u8);
__init[0].params_data[0].data_mask[7] = (0 as u8);
__init[0].params_data[1].protocol_layer = (((2 as i32)) as u8);
__init[0].params_data[1].compare_flag = (((3 as i32)) as u8);
__init[0].params_data[1].data_offset = (((6 as i32)) as u8);
__init[0].params_data[1].data_length = (((2 as i32)) as u8);
__init[0].params_data[1].compare_data[0] = (((134 as i32)) as u8);
__init[0].params_data[1].compare_data[1] = (((221 as i32)) as u8);
__init[0].params_data[1].compare_data[2] = (0 as u8);
__init[0].params_data[1].compare_data[3] = (0 as u8);
__init[0].params_data[1].compare_data[4] = (0 as u8);
__init[0].params_data[1].compare_data[5] = (0 as u8);
__init[0].params_data[1].compare_data[6] = (0 as u8);
__init[0].params_data[1].compare_data[7] = (0 as u8);
__init[0].params_data[1].data_mask[0] = (0 as u8);
__init[0].params_data[1].data_mask[1] = (0 as u8);
__init[0].params_data[1].data_mask[2] = (0 as u8);
__init[0].params_data[1].data_mask[3] = (0 as u8);
__init[0].params_data[1].data_mask[4] = (0 as u8);
__init[0].params_data[1].data_mask[5] = (0 as u8);
__init[0].params_data[1].data_mask[6] = (0 as u8);
__init[0].params_data[1].data_mask[7] = (0 as u8);
__init[0].params_data[2].protocol_layer = (((3 as i32)) as u8);
__init[0].params_data[2].compare_flag = (((4 as i32)) as u8);
__init[0].params_data[2].data_offset = (((24 as i32)) as u8);
__init[0].params_data[2].data_length = (((2 as i32)) as u8);
__init[0].params_data[2].compare_data[0] = (((255 as i32)) as u8);
__init[0].params_data[2].compare_data[1] = (0 as u8);
__init[0].params_data[2].compare_data[2] = (0 as u8);
__init[0].params_data[2].compare_data[3] = (0 as u8);
__init[0].params_data[2].compare_data[4] = (0 as u8);
__init[0].params_data[2].compare_data[5] = (0 as u8);
__init[0].params_data[2].compare_data[6] = (0 as u8);
__init[0].params_data[2].compare_data[7] = (0 as u8);
__init[0].params_data[2].data_mask[0] = (((255 as i32)) as u8);
__init[0].params_data[2].data_mask[1] = (0 as u8);
__init[0].params_data[2].data_mask[2] = (0 as u8);
__init[0].params_data[2].data_mask[3] = (0 as u8);
__init[0].params_data[2].data_mask[4] = (0 as u8);
__init[0].params_data[2].data_mask[5] = (0 as u8);
__init[0].params_data[2].data_mask[6] = (0 as u8);
__init[0].params_data[2].data_mask[7] = (0 as u8);
__init[1].filter_action = (((1 as i32)) as u8);
__init[1].filter_id = (0 as u8);
__init[1].num_params = (((3 as i32)) as u8);
__init[1].params_data[0].protocol_layer = (((1 as i32)) as u8);
__init[1].params_data[0].compare_flag = (((5 as i32)) as u8);
__init[1].params_data[0].data_offset = (0 as u8);
__init[1].params_data[0].data_length = (((1 as i32)) as u8);
__init[1].params_data[0].compare_data[0] = (((1 as i32)) as u8);
__init[1].params_data[0].compare_data[1] = (0 as u8);
__init[1].params_data[0].compare_data[2] = (0 as u8);
__init[1].params_data[0].compare_data[3] = (0 as u8);
__init[1].params_data[0].compare_data[4] = (0 as u8);
__init[1].params_data[0].compare_data[5] = (0 as u8);
__init[1].params_data[0].compare_data[6] = (0 as u8);
__init[1].params_data[0].compare_data[7] = (0 as u8);
__init[1].params_data[0].data_mask[0] = (0 as u8);
__init[1].params_data[0].data_mask[1] = (0 as u8);
__init[1].params_data[0].data_mask[2] = (0 as u8);
__init[1].params_data[0].data_mask[3] = (0 as u8);
__init[1].params_data[0].data_mask[4] = (0 as u8);
__init[1].params_data[0].data_mask[5] = (0 as u8);
__init[1].params_data[0].data_mask[6] = (0 as u8);
__init[1].params_data[0].data_mask[7] = (0 as u8);
__init[1].params_data[1].protocol_layer = (((2 as i32)) as u8);
__init[1].params_data[1].compare_flag = (((3 as i32)) as u8);
__init[1].params_data[1].data_offset = (((6 as i32)) as u8);
__init[1].params_data[1].data_length = (((2 as i32)) as u8);
__init[1].params_data[1].compare_data[0] = (((8 as i32)) as u8);
__init[1].params_data[1].compare_data[1] = (0 as u8);
__init[1].params_data[1].compare_data[2] = (0 as u8);
__init[1].params_data[1].compare_data[3] = (0 as u8);
__init[1].params_data[1].compare_data[4] = (0 as u8);
__init[1].params_data[1].compare_data[5] = (0 as u8);
__init[1].params_data[1].compare_data[6] = (0 as u8);
__init[1].params_data[1].compare_data[7] = (0 as u8);
__init[1].params_data[1].data_mask[0] = (0 as u8);
__init[1].params_data[1].data_mask[1] = (0 as u8);
__init[1].params_data[1].data_mask[2] = (0 as u8);
__init[1].params_data[1].data_mask[3] = (0 as u8);
__init[1].params_data[1].data_mask[4] = (0 as u8);
__init[1].params_data[1].data_mask[5] = (0 as u8);
__init[1].params_data[1].data_mask[6] = (0 as u8);
__init[1].params_data[1].data_mask[7] = (0 as u8);
__init[1].params_data[2].protocol_layer = (((3 as i32)) as u8);
__init[1].params_data[2].compare_flag = (((4 as i32)) as u8);
__init[1].params_data[2].data_offset = (((16 as i32)) as u8);
__init[1].params_data[2].data_length = (((1 as i32)) as u8);
__init[1].params_data[2].compare_data[0] = (((224 as i32)) as u8);
__init[1].params_data[2].compare_data[1] = (0 as u8);
__init[1].params_data[2].compare_data[2] = (0 as u8);
__init[1].params_data[2].compare_data[3] = (0 as u8);
__init[1].params_data[2].compare_data[4] = (0 as u8);
__init[1].params_data[2].compare_data[5] = (0 as u8);
__init[1].params_data[2].compare_data[6] = (0 as u8);
__init[1].params_data[2].compare_data[7] = (0 as u8);
__init[1].params_data[2].data_mask[0] = (((240 as i32)) as u8);
__init[1].params_data[2].data_mask[1] = (0 as u8);
__init[1].params_data[2].data_mask[2] = (0 as u8);
__init[1].params_data[2].data_mask[3] = (0 as u8);
__init[1].params_data[2].data_mask[4] = (0 as u8);
__init[1].params_data[2].data_mask[5] = (0 as u8);
__init[1].params_data[2].data_mask[6] = (0 as u8);
__init[1].params_data[2].data_mask[7] = (0 as u8);
__init[2].filter_action = (((1 as i32)) as u8);
__init[2].filter_id = (0 as u8);
__init[2].num_params = (((3 as i32)) as u8);
__init[2].params_data[0].protocol_layer = (((1 as i32)) as u8);
__init[2].params_data[0].compare_flag = (((5 as i32)) as u8);
__init[2].params_data[0].data_offset = (0 as u8);
__init[2].params_data[0].data_length = (((1 as i32)) as u8);
__init[2].params_data[0].compare_data[0] = (((1 as i32)) as u8);
__init[2].params_data[0].compare_data[1] = (0 as u8);
__init[2].params_data[0].compare_data[2] = (0 as u8);
__init[2].params_data[0].compare_data[3] = (0 as u8);
__init[2].params_data[0].compare_data[4] = (0 as u8);
__init[2].params_data[0].compare_data[5] = (0 as u8);
__init[2].params_data[0].compare_data[6] = (0 as u8);
__init[2].params_data[0].compare_data[7] = (0 as u8);
__init[2].params_data[0].data_mask[0] = (0 as u8);
__init[2].params_data[0].data_mask[1] = (0 as u8);
__init[2].params_data[0].data_mask[2] = (0 as u8);
__init[2].params_data[0].data_mask[3] = (0 as u8);
__init[2].params_data[0].data_mask[4] = (0 as u8);
__init[2].params_data[0].data_mask[5] = (0 as u8);
__init[2].params_data[0].data_mask[6] = (0 as u8);
__init[2].params_data[0].data_mask[7] = (0 as u8);
__init[2].params_data[1].protocol_layer = (((2 as i32)) as u8);
__init[2].params_data[1].compare_flag = (((3 as i32)) as u8);
__init[2].params_data[1].data_offset = (((6 as i32)) as u8);
__init[2].params_data[1].data_length = (((2 as i32)) as u8);
__init[2].params_data[1].compare_data[0] = (((8 as i32)) as u8);
__init[2].params_data[1].compare_data[1] = (0 as u8);
__init[2].params_data[1].compare_data[2] = (0 as u8);
__init[2].params_data[1].compare_data[3] = (0 as u8);
__init[2].params_data[1].compare_data[4] = (0 as u8);
__init[2].params_data[1].compare_data[5] = (0 as u8);
__init[2].params_data[1].compare_data[6] = (0 as u8);
__init[2].params_data[1].compare_data[7] = (0 as u8);
__init[2].params_data[1].data_mask[0] = (0 as u8);
__init[2].params_data[1].data_mask[1] = (0 as u8);
__init[2].params_data[1].data_mask[2] = (0 as u8);
__init[2].params_data[1].data_mask[3] = (0 as u8);
__init[2].params_data[1].data_mask[4] = (0 as u8);
__init[2].params_data[1].data_mask[5] = (0 as u8);
__init[2].params_data[1].data_mask[6] = (0 as u8);
__init[2].params_data[1].data_mask[7] = (0 as u8);
__init[2].params_data[2].protocol_layer = (((3 as i32)) as u8);
__init[2].params_data[2].compare_flag = (((4 as i32)) as u8);
__init[2].params_data[2].data_offset = (((18 as i32)) as u8);
__init[2].params_data[2].data_length = (((2 as i32)) as u8);
__init[2].params_data[2].compare_data[0] = (0 as u8);
__init[2].params_data[2].compare_data[1] = (((255 as i32)) as u8);
__init[2].params_data[2].compare_data[2] = (0 as u8);
__init[2].params_data[2].compare_data[3] = (0 as u8);
__init[2].params_data[2].compare_data[4] = (0 as u8);
__init[2].params_data[2].compare_data[5] = (0 as u8);
__init[2].params_data[2].compare_data[6] = (0 as u8);
__init[2].params_data[2].compare_data[7] = (0 as u8);
__init[2].params_data[2].data_mask[0] = (0 as u8);
__init[2].params_data[2].data_mask[1] = (((255 as i32)) as u8);
__init[2].params_data[2].data_mask[2] = (0 as u8);
__init[2].params_data[2].data_mask[3] = (0 as u8);
__init[2].params_data[2].data_mask[4] = (0 as u8);
__init[2].params_data[2].data_mask[5] = (0 as u8);
__init[2].params_data[2].data_mask[6] = (0 as u8);
__init[2].params_data[2].data_mask[7] = (0 as u8);
__init[3].filter_action = (((1 as i32)) as u8);
__init[3].filter_id = (0 as u8);
__init[3].num_params = (((2 as i32)) as u8);
__init[3].params_data[0].protocol_layer = (((1 as i32)) as u8);
__init[3].params_data[0].compare_flag = (((5 as i32)) as u8);
__init[3].params_data[0].data_offset = (0 as u8);
__init[3].params_data[0].data_length = (((1 as i32)) as u8);
__init[3].params_data[0].compare_data[0] = (((1 as i32)) as u8);
__init[3].params_data[0].compare_data[1] = (0 as u8);
__init[3].params_data[0].compare_data[2] = (0 as u8);
__init[3].params_data[0].compare_data[3] = (0 as u8);
__init[3].params_data[0].compare_data[4] = (0 as u8);
__init[3].params_data[0].compare_data[5] = (0 as u8);
__init[3].params_data[0].compare_data[6] = (0 as u8);
__init[3].params_data[0].compare_data[7] = (0 as u8);
__init[3].params_data[0].data_mask[0] = (0 as u8);
__init[3].params_data[0].data_mask[1] = (0 as u8);
__init[3].params_data[0].data_mask[2] = (0 as u8);
__init[3].params_data[0].data_mask[3] = (0 as u8);
__init[3].params_data[0].data_mask[4] = (0 as u8);
__init[3].params_data[0].data_mask[5] = (0 as u8);
__init[3].params_data[0].data_mask[6] = (0 as u8);
__init[3].params_data[0].data_mask[7] = (0 as u8);
__init[3].params_data[1].protocol_layer = (((2 as i32)) as u8);
__init[3].params_data[1].compare_flag = (((3 as i32)) as u8);
__init[3].params_data[1].data_offset = (((8 as i32)) as u8);
__init[3].params_data[1].data_length = (((4 as i32)) as u8);
__init[3].params_data[1].compare_data[0] = (0 as u8);
__init[3].params_data[1].compare_data[1] = (((1 as i32)) as u8);
__init[3].params_data[1].compare_data[2] = (((175 as i32)) as u8);
__init[3].params_data[1].compare_data[3] = (((129 as i32)) as u8);
__init[3].params_data[1].compare_data[4] = (0 as u8);
__init[3].params_data[1].compare_data[5] = (0 as u8);
__init[3].params_data[1].compare_data[6] = (0 as u8);
__init[3].params_data[1].compare_data[7] = (0 as u8);
__init[3].params_data[1].data_mask[0] = (0 as u8);
__init[3].params_data[1].data_mask[1] = (0 as u8);
__init[3].params_data[1].data_mask[2] = (0 as u8);
__init[3].params_data[1].data_mask[3] = (0 as u8);
__init[3].params_data[1].data_mask[4] = (0 as u8);
__init[3].params_data[1].data_mask[5] = (0 as u8);
__init[3].params_data[1].data_mask[6] = (0 as u8);
__init[3].params_data[1].data_mask[7] = (0 as u8);
__init[4].filter_action = (((1 as i32)) as u8);
__init[4].filter_id = (0 as u8);
__init[4].num_params = (((2 as i32)) as u8);
__init[4].params_data[0].protocol_layer = (((1 as i32)) as u8);
__init[4].params_data[0].compare_flag = (((5 as i32)) as u8);
__init[4].params_data[0].data_offset = (0 as u8);
__init[4].params_data[0].data_length = (((1 as i32)) as u8);
__init[4].params_data[0].compare_data[0] = (((1 as i32)) as u8);
__init[4].params_data[0].compare_data[1] = (0 as u8);
__init[4].params_data[0].compare_data[2] = (0 as u8);
__init[4].params_data[0].compare_data[3] = (0 as u8);
__init[4].params_data[0].compare_data[4] = (0 as u8);
__init[4].params_data[0].compare_data[5] = (0 as u8);
__init[4].params_data[0].compare_data[6] = (0 as u8);
__init[4].params_data[0].compare_data[7] = (0 as u8);
__init[4].params_data[0].data_mask[0] = (0 as u8);
__init[4].params_data[0].data_mask[1] = (0 as u8);
__init[4].params_data[0].data_mask[2] = (0 as u8);
__init[4].params_data[0].data_mask[3] = (0 as u8);
__init[4].params_data[0].data_mask[4] = (0 as u8);
__init[4].params_data[0].data_mask[5] = (0 as u8);
__init[4].params_data[0].data_mask[6] = (0 as u8);
__init[4].params_data[0].data_mask[7] = (0 as u8);
__init[4].params_data[1].protocol_layer = (((2 as i32)) as u8);
__init[4].params_data[1].compare_flag = (((3 as i32)) as u8);
__init[4].params_data[1].data_offset = (((6 as i32)) as u8);
__init[4].params_data[1].data_length = (((2 as i32)) as u8);
__init[4].params_data[1].compare_data[0] = (0 as u8);
__init[4].params_data[1].compare_data[1] = (((39 as i32)) as u8);
__init[4].params_data[1].compare_data[2] = (0 as u8);
__init[4].params_data[1].compare_data[3] = (0 as u8);
__init[4].params_data[1].compare_data[4] = (0 as u8);
__init[4].params_data[1].compare_data[5] = (0 as u8);
__init[4].params_data[1].compare_data[6] = (0 as u8);
__init[4].params_data[1].compare_data[7] = (0 as u8);
__init[4].params_data[1].data_mask[0] = (0 as u8);
__init[4].params_data[1].data_mask[1] = (0 as u8);
__init[4].params_data[1].data_mask[2] = (0 as u8);
__init[4].params_data[1].data_mask[3] = (0 as u8);
__init[4].params_data[1].data_mask[4] = (0 as u8);
__init[4].params_data[1].data_mask[5] = (0 as u8);
__init[4].params_data[1].data_mask[6] = (0 as u8);
__init[4].params_data[1].data_mask[7] = (0 as u8);
__init[5].filter_action = (((1 as i32)) as u8);
__init[5].filter_id = (0 as u8);
__init[5].num_params = (((2 as i32)) as u8);
__init[5].params_data[0].protocol_layer = (((1 as i32)) as u8);
__init[5].params_data[0].compare_flag = (((5 as i32)) as u8);
__init[5].params_data[0].data_offset = (0 as u8);
__init[5].params_data[0].data_length = (((1 as i32)) as u8);
__init[5].params_data[0].compare_data[0] = (((1 as i32)) as u8);
__init[5].params_data[0].compare_data[1] = (0 as u8);
__init[5].params_data[0].compare_data[2] = (0 as u8);
__init[5].params_data[0].compare_data[3] = (0 as u8);
__init[5].params_data[0].compare_data[4] = (0 as u8);
__init[5].params_data[0].compare_data[5] = (0 as u8);
__init[5].params_data[0].compare_data[6] = (0 as u8);
__init[5].params_data[0].compare_data[7] = (0 as u8);
__init[5].params_data[0].data_mask[0] = (0 as u8);
__init[5].params_data[0].data_mask[1] = (0 as u8);
__init[5].params_data[0].data_mask[2] = (0 as u8);
__init[5].params_data[0].data_mask[3] = (0 as u8);
__init[5].params_data[0].data_mask[4] = (0 as u8);
__init[5].params_data[0].data_mask[5] = (0 as u8);
__init[5].params_data[0].data_mask[6] = (0 as u8);
__init[5].params_data[0].data_mask[7] = (0 as u8);
__init[5].params_data[1].protocol_layer = (((2 as i32)) as u8);
__init[5].params_data[1].compare_flag = (((3 as i32)) as u8);
__init[5].params_data[1].data_offset = (((4 as i32)) as u8);
__init[5].params_data[1].data_length = (((2 as i32)) as u8);
__init[5].params_data[1].compare_data[0] = (0 as u8);
__init[5].params_data[1].compare_data[1] = (((12 as i32)) as u8);
__init[5].params_data[1].compare_data[2] = (0 as u8);
__init[5].params_data[1].compare_data[3] = (0 as u8);
__init[5].params_data[1].compare_data[4] = (0 as u8);
__init[5].params_data[1].compare_data[5] = (0 as u8);
__init[5].params_data[1].compare_data[6] = (0 as u8);
__init[5].params_data[1].compare_data[7] = (0 as u8);
__init[5].params_data[1].data_mask[0] = (0 as u8);
__init[5].params_data[1].data_mask[1] = (0 as u8);
__init[5].params_data[1].data_mask[2] = (0 as u8);
__init[5].params_data[1].data_mask[3] = (0 as u8);
__init[5].params_data[1].data_mask[4] = (0 as u8);
__init[5].params_data[1].data_mask[5] = (0 as u8);
__init[5].params_data[1].data_mask[6] = (0 as u8);
__init[5].params_data[1].data_mask[7] = (0 as u8);
__init } };
}
use __globals::packet_filter_default_rules;

// source line 32
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_enable_default_pkt_filters(mut hdd_ctx: *mut hdd_context, mut vdev_id: u8) -> i32 {
    let mut filters: u8 = (0 as u8);
    let mut i: u8 = (0 as u8);
    let mut filter_id: u8 = (((1 as i32)) as u8);
    if ((*(hdd_ctx)).user_configured_pkt_filter_rules) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: user has defined pkt filter run hence skipping default packet filter rule\0".as_ptr()) as *const u8), ((b"hdd_enable_default_pkt_filters\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    filters = ucfg_pmo_get_pkt_filter_bitmap((*(hdd_ctx)).psoc);
    '__kf_loop_1: while ((((filters) as i32)) != ((0 as i32))) {
        if (((((filters) as i32)) & ((1 as i32)))) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: setting filter[%d], of id = %d\0".as_ptr()) as *const u8), ((b"hdd_enable_default_pkt_filters\0".as_ptr()) as *const u8), ((((i) as i32)).wrapping_add((1 as i32))), ((filter_id) as i32));
            ((*((((&raw mut (packet_filter_default_rules))) as *mut pkt_filter_cfg)).wrapping_offset((i) as isize))).filter_id = filter_id;
            wlan_hdd_set_filter(hdd_ctx, (((((((&raw mut (packet_filter_default_rules))) as *mut pkt_filter_cfg)).wrapping_offset((i) as isize))) as *mut pkt_filter_cfg), vdev_id);
            { let __old = filter_id; let __nv = (__old).wrapping_add(1); filter_id = __nv; __old };
        }
        filters = ((((((filters) as i32)) >> (((1 as i32)) as u32))) as u8);
        { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
    }
    return (0 as i32);
}

// source line 61
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_disable_default_pkt_filters(mut hdd_ctx: *mut hdd_context, mut vdev_id: u8) -> i32 {
    let mut filters: u8 = (0 as u8);
    let mut i: u8 = (0 as u8);
    let mut filter_id: u8 = (((1 as i32)) as u8);
    let mut __loc_packet_filter_default_rules: pkt_filter_cfg = { let mut __init: pkt_filter_cfg = core::mem::zeroed();
__init.filter_action = (0 as u8);
__init };
    if ((*(hdd_ctx)).user_configured_pkt_filter_rules) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: user has defined pkt filter run hence skipping default packet filter rule\0".as_ptr()) as *const u8), ((b"hdd_disable_default_pkt_filters\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    filters = ucfg_pmo_get_pkt_filter_bitmap((*(hdd_ctx)).psoc);
    '__kf_loop_1: while ((((filters) as i32)) != ((0 as i32))) {
        if (((((filters) as i32)) & ((1 as i32)))) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Clearing filter[%d], of id = %d\0".as_ptr()) as *const u8), ((b"hdd_disable_default_pkt_filters\0".as_ptr()) as *const u8), ((((i) as i32)).wrapping_add((1 as i32))), ((filter_id) as i32));
            (__loc_packet_filter_default_rules).filter_action = (((2 as i32)) as u8);
            (__loc_packet_filter_default_rules).filter_id = filter_id;
            wlan_hdd_set_filter(hdd_ctx, (((&raw mut (__loc_packet_filter_default_rules))) as *mut pkt_filter_cfg), vdev_id);
            { let __old = filter_id; let __nv = (__old).wrapping_add(1); filter_id = __nv; __old };
        }
        filters = ((((((filters) as i32)) >> (((1 as i32)) as u32))) as u8);
        { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
    }
    return (0 as i32);
}

// source line 92
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_set_filter(mut hdd_ctx: *mut hdd_context, mut request: *mut pkt_filter_cfg, mut vdev_id: u8) -> i32 {
    let mut pmo_set_pkt_fltr_req: *mut pmo_rcv_pkt_fltr_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_rcv_pkt_fltr_cfg);
    let mut pmo_clr_pkt_fltr_param: *mut pmo_rcv_pkt_fltr_clear_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_rcv_pkt_fltr_clear_param);
    let mut i: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    '__lbl_out: {
        pmo_set_pkt_fltr_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_rcv_pkt_fltr_cfg);
        pmo_clr_pkt_fltr_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_rcv_pkt_fltr_clear_param);
        i = (0 as i32);
        status = (0 as u32);
        if (((!(ucfg_pmo_is_pkt_filter_enabled((*(hdd_ctx)).psoc)))) && (((hdd_get_device_mode(((vdev_id) as u32))) != ((((17 as i32)) as u32))))) {
            qdf_trace_msg((((51 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Packet filtering disabled in ini\0".as_ptr()) as *const u8), ((b"wlan_hdd_set_filter\0".as_ptr()) as *const u8));
            return (0 as i32);
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Packet Filter Request : FA %d params %d\0".as_ptr()) as *const u8), (((*(request)).filter_action) as i32), (((*(request)).num_params) as i32));
        match (((((*(request)).filter_action) as i32)) as i128) {
            1 => '__kf_sw_1: {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"Set Packet Filter Request for Id: %d\0".as_ptr()) as *const u8), (((*(request)).filter_id) as i32));
                pmo_set_pkt_fltr_req = ((__qdf_mem_malloc((308u64), ((b"wlan_hdd_set_filter\0".as_ptr()) as *const u8), (((117 as i32)) as u32))) as *mut pmo_rcv_pkt_fltr_cfg);
                if (!(!(pmo_set_pkt_fltr_req).is_null())) {
                    return (2 as i32);
                }
                (*(pmo_set_pkt_fltr_req)).filter_id = (*(request)).filter_id;
                if (((((*(request)).num_params) as i32)) >= ((5 as i32))) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Number of Params exceed Max limit %d\0".as_ptr()) as *const u8), ((b"wlan_hdd_set_filter\0".as_ptr()) as *const u8), (((*(request)).num_params) as i32));
                    status = (((4 as i32)) as u32);
                    break '__lbl_out;
                }
                (*(pmo_set_pkt_fltr_req)).num_params = (((*(request)).num_params) as u32);
                (*(pmo_set_pkt_fltr_req)).coalesce_time = (0 as u32);
                (*(pmo_set_pkt_fltr_req)).filter_type = (((1 as i32)) as u32);
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((((*(request)).num_params) as i32)))) { break '__kf_loop_2; }
                        ((*((((&raw mut (*(pmo_set_pkt_fltr_req)).params_data)) as *mut pmo_rcv_pkt_fltr_field_params)).wrapping_offset((i) as isize))).protocol_layer = ((((*((((&raw mut (*(request)).params_data)) as *mut pkt_filter_param_cfg)).wrapping_offset((i) as isize))).protocol_layer) as u32);
                        ((*((((&raw mut (*(pmo_set_pkt_fltr_req)).params_data)) as *mut pmo_rcv_pkt_fltr_field_params)).wrapping_offset((i) as isize))).compare_flag = ((((*((((&raw mut (*(request)).params_data)) as *mut pkt_filter_param_cfg)).wrapping_offset((i) as isize))).compare_flag) as u32);
                        ((*((((&raw mut (*(pmo_set_pkt_fltr_req)).params_data)) as *mut pmo_rcv_pkt_fltr_field_params)).wrapping_offset((i) as isize))).data_offset = ((*((((&raw mut (*(request)).params_data)) as *mut pkt_filter_param_cfg)).wrapping_offset((i) as isize))).data_offset;
                        ((*((((&raw mut (*(pmo_set_pkt_fltr_req)).params_data)) as *mut pmo_rcv_pkt_fltr_field_params)).wrapping_offset((i) as isize))).data_length = ((((*((((&raw mut (*(request)).params_data)) as *mut pkt_filter_param_cfg)).wrapping_offset((i) as isize))).data_length) as u16);
                        ((*((((&raw mut (*(pmo_set_pkt_fltr_req)).params_data)) as *mut pmo_rcv_pkt_fltr_field_params)).wrapping_offset((i) as isize))).reserved = (0 as u8);
                        if ((((((*((((&raw mut (*(request)).params_data)) as *mut pkt_filter_param_cfg)).wrapping_offset((i) as isize))).data_offset) as i32)) > ((200 as i32))) {
                            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid data offset %u for param %d (max = %d)\0".as_ptr()) as *const u8), ((b"wlan_hdd_set_filter\0".as_ptr()) as *const u8), ((((*((((&raw mut (*(request)).params_data)) as *mut pkt_filter_param_cfg)).wrapping_offset((i) as isize))).data_offset) as i32), i, (200 as i32));
                            status = (((4 as i32)) as u32);
                            break '__lbl_out;
                        }
                        if ((((((*((((&raw mut (*(request)).params_data)) as *mut pkt_filter_param_cfg)).wrapping_offset((i) as isize))).data_length) as i32)) > ((8 as i32))) {
                            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error invalid data length %d\0".as_ptr()) as *const u8), ((b"wlan_hdd_set_filter\0".as_ptr()) as *const u8), ((((*((((&raw mut (*(request)).params_data)) as *mut pkt_filter_param_cfg)).wrapping_offset((i) as isize))).data_length) as i32));
                            status = (((4 as i32)) as u32);
                            break '__lbl_out;
                        }
                        __qdf_trace_noop((((51 as i32)) as u32), ((b"Proto %d Comp Flag %d Filter Type %d\0".as_ptr()) as *const u8), ((((*((((&raw mut (*(request)).params_data)) as *mut pkt_filter_param_cfg)).wrapping_offset((i) as isize))).protocol_layer) as i32), ((((*((((&raw mut (*(request)).params_data)) as *mut pkt_filter_param_cfg)).wrapping_offset((i) as isize))).compare_flag) as i32), (*(pmo_set_pkt_fltr_req)).filter_type);
                        __qdf_trace_noop((((51 as i32)) as u32), ((b"Data Offset %d Data Len %d\0".as_ptr()) as *const u8), ((((*((((&raw mut (*(request)).params_data)) as *mut pkt_filter_param_cfg)).wrapping_offset((i) as isize))).data_offset) as i32), ((((*((((&raw mut (*(request)).params_data)) as *mut pkt_filter_param_cfg)).wrapping_offset((i) as isize))).data_length) as i32));
                        if (((8u64)) < (((((*((((&raw mut (*(request)).params_data)) as *mut pkt_filter_param_cfg)).wrapping_offset((i) as isize))).data_length) as u64))) {
                            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error invalid data length %d\0".as_ptr()) as *const u8), ((b"wlan_hdd_set_filter\0".as_ptr()) as *const u8), ((((*((((&raw mut (*(request)).params_data)) as *mut pkt_filter_param_cfg)).wrapping_offset((i) as isize))).data_length) as i32));
                            status = (((4 as i32)) as u32);
                            break '__lbl_out;
                        }
                        memcpy((((((&raw mut ((*((((&raw mut (*(pmo_set_pkt_fltr_req)).params_data)) as *mut pmo_rcv_pkt_fltr_field_params)).wrapping_offset((i) as isize))).compare_data)) as *mut [u8; 8])) as *mut core::ffi::c_void), (((((&raw mut ((*((((&raw mut (*(request)).params_data)) as *mut pkt_filter_param_cfg)).wrapping_offset((i) as isize))).compare_data)) as *mut u8)) as *const core::ffi::c_void), ((((*((((&raw mut (*(request)).params_data)) as *mut pkt_filter_param_cfg)).wrapping_offset((i) as isize))).data_length) as u64));
                        memcpy((((((&raw mut ((*((((&raw mut (*(pmo_set_pkt_fltr_req)).params_data)) as *mut pmo_rcv_pkt_fltr_field_params)).wrapping_offset((i) as isize))).data_mask)) as *mut [u8; 8])) as *mut core::ffi::c_void), (((((&raw mut ((*((((&raw mut (*(request)).params_data)) as *mut pkt_filter_param_cfg)).wrapping_offset((i) as isize))).data_mask)) as *mut u8)) as *const core::ffi::c_void), ((((*((((&raw mut (*(request)).params_data)) as *mut pkt_filter_param_cfg)).wrapping_offset((i) as isize))).data_length) as u64));
                        __qdf_trace_noop((((51 as i32)) as u32), ((b"CData %d CData %d CData %d CData %d CData %d CData %d\0".as_ptr()) as *const u8), (((*((((&raw mut ((*((((&raw mut (*(request)).params_data)) as *mut pkt_filter_param_cfg)).wrapping_offset((i) as isize))).compare_data)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut ((*((((&raw mut (*(request)).params_data)) as *mut pkt_filter_param_cfg)).wrapping_offset((i) as isize))).compare_data)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut ((*((((&raw mut (*(request)).params_data)) as *mut pkt_filter_param_cfg)).wrapping_offset((i) as isize))).compare_data)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32), (((*((((&raw mut ((*((((&raw mut (*(request)).params_data)) as *mut pkt_filter_param_cfg)).wrapping_offset((i) as isize))).compare_data)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32), (((*((((&raw mut ((*((((&raw mut (*(request)).params_data)) as *mut pkt_filter_param_cfg)).wrapping_offset((i) as isize))).compare_data)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32), (((*((((&raw mut ((*((((&raw mut (*(request)).params_data)) as *mut pkt_filter_param_cfg)).wrapping_offset((i) as isize))).compare_data)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32));
                        __qdf_trace_noop((((51 as i32)) as u32), ((b"MData %d MData %d MData %d MData %d MData %d MData %d\0".as_ptr()) as *const u8), (((*((((&raw mut ((*((((&raw mut (*(request)).params_data)) as *mut pkt_filter_param_cfg)).wrapping_offset((i) as isize))).data_mask)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut ((*((((&raw mut (*(request)).params_data)) as *mut pkt_filter_param_cfg)).wrapping_offset((i) as isize))).data_mask)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut ((*((((&raw mut (*(request)).params_data)) as *mut pkt_filter_param_cfg)).wrapping_offset((i) as isize))).data_mask)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32), (((*((((&raw mut ((*((((&raw mut (*(request)).params_data)) as *mut pkt_filter_param_cfg)).wrapping_offset((i) as isize))).data_mask)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32), (((*((((&raw mut ((*((((&raw mut (*(request)).params_data)) as *mut pkt_filter_param_cfg)).wrapping_offset((i) as isize))).data_mask)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32), (((*((((&raw mut ((*((((&raw mut (*(request)).params_data)) as *mut pkt_filter_param_cfg)).wrapping_offset((i) as isize))).data_mask)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32));
                    }
                }
                status = ucfg_pmo_set_pkt_filter((*(hdd_ctx)).psoc, pmo_set_pkt_fltr_req, vdev_id);
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failure to execute Set Filter\0".as_ptr()) as *const u8), ((b"wlan_hdd_set_filter\0".as_ptr()) as *const u8));
                    status = (((4 as i32)) as u32);
                    break '__lbl_out;
                }
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"Clear Packet Filter Request for Id: %d\0".as_ptr()) as *const u8), (((*(request)).filter_id) as i32));
                pmo_clr_pkt_fltr_param = ((__qdf_mem_malloc((20u64), ((b"wlan_hdd_set_filter\0".as_ptr()) as *const u8), (((220 as i32)) as u32))) as *mut pmo_rcv_pkt_fltr_clear_param);
                if (!(!(pmo_clr_pkt_fltr_param).is_null())) {
                    return (2 as i32);
                }
                (*(pmo_clr_pkt_fltr_param)).filter_id = (*(request)).filter_id;
                status = ucfg_pmo_clear_pkt_filter((*(hdd_ctx)).psoc, pmo_clr_pkt_fltr_param, vdev_id);
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failure to execute Clear Filter\0".as_ptr()) as *const u8), ((b"wlan_hdd_set_filter\0".as_ptr()) as *const u8));
                    status = (((4 as i32)) as u32);
                    break '__lbl_out;
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Packet Filter Request: Invalid %d\0".as_ptr()) as *const u8), ((b"wlan_hdd_set_filter\0".as_ptr()) as *const u8), (((*(request)).filter_action) as i32));
                return ((22 as i32)).wrapping_neg();
            },
        }
    } // label: out
    if !(pmo_set_pkt_fltr_req).is_null() {
        __qdf_mem_free(((pmo_set_pkt_fltr_req) as *mut core::ffi::c_void));
    }
    if !(pmo_clr_pkt_fltr_param).is_null() {
        __qdf_mem_free(((pmo_clr_pkt_fltr_param) as *mut core::ffi::c_void));
    }
    return ((status) as i32);
    0 as i32
}

