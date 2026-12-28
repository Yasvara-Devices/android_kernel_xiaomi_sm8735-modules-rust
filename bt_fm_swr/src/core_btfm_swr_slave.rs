// ===========================================================================
// LAYER 1: Module Core Logic — btfm_swr_slave
// Source: qcom/opensource/bt-kernel/soundwire/btfm_swr_slave.c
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
    pub static mut slave_port: [soc_port_mapping; 2] = unsafe { { let mut __init: [soc_port_mapping; 2] = core::mem::zeroed();
__init[0].ea = (4430692896 as u64);
__init[0].port_info[0].dai_id = (0 as i32);
__init[0].port_info[0].port = (((5 as i32)) as u8);
__init[0].port_info[1].dai_id = (1 as i32);
__init[0].port_info[1].port = (((3 as i32)) as u8);
__init[0].port_info[2].dai_id = (2 as i32);
__init[0].port_info[2].port = (((1 as i32)) as u8);
__init[0].port_info[3].dai_id = (3 as i32);
__init[0].port_info[3].port = (((2 as i32)) as u8);
__init[0].port_info[4].dai_id = (4 as i32);
__init[0].port_info[4].port = (((4 as i32)) as u8);
__init[1].ea = (8725660192 as u64);
__init[1].port_info[0].dai_id = (0 as i32);
__init[1].port_info[0].port = (((255 as i32)) as u8);
__init[1].port_info[1].dai_id = (1 as i32);
__init[1].port_info[1].port = (((4 as i32)) as u8);
__init[1].port_info[2].dai_id = (2 as i32);
__init[1].port_info[2].port = (((1 as i32)) as u8);
__init[1].port_info[3].dai_id = (3 as i32);
__init[1].port_info[3].port = (((2 as i32)) as u8);
__init[1].port_info[4].dai_id = (4 as i32);
__init[1].port_info[4].port = (((5 as i32)) as u8);
__init } };
}
pub use __globals::slave_port;

