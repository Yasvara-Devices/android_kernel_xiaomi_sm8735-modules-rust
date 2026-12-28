// ===========================================================================
// LAYER 1: Module Core Logic — qdf_trace
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/qdf/linux/src/qdf_trace.c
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
    pub static mut qdf_pidx: i32 = ((1 as i32)).wrapping_neg();
    pub static mut qdf_log_dump_at_kernel_enable: bool = ((1 as i32)) != 0;
    pub static __param_str_qdf_log_dump_at_kernel_enable: [u8; 30] = [113u8, 100u8, 102u8, 95u8, 108u8, 111u8, 103u8, 95u8, 100u8, 117u8, 109u8, 112u8, 95u8, 97u8, 116u8, 95u8, 107u8, 101u8, 114u8, 110u8, 101u8, 108u8, 95u8, 101u8, 110u8, 97u8, 98u8, 108u8, 101u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_qdf_log_dump_at_kernel_enable: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_qdf_log_dump_at_kernel_enable))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_ops_bool))) as *const kernel_param_ops);
__init.perm = (((384 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arg = (((((&raw mut (qdf_log_dump_at_kernel_enable))) as *mut bool)) as *mut core::ffi::c_void);
__init } };
    pub static mut qdf_log_flush_timer_period: u32 = 0 as u32;
    pub static __param_str_qdf_log_flush_timer_period: [u8; 27] = [113u8, 100u8, 102u8, 95u8, 108u8, 111u8, 103u8, 95u8, 102u8, 108u8, 117u8, 115u8, 104u8, 95u8, 116u8, 105u8, 109u8, 101u8, 114u8, 95u8, 112u8, 101u8, 114u8, 105u8, 111u8, 100u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_qdf_log_flush_timer_period: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_qdf_log_flush_timer_period))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
__init.perm = (((384 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arg = (((((&raw mut (qdf_log_flush_timer_period))) as *mut u32)) as *mut core::ffi::c_void);
__init } };
    #[unsafe(no_mangle)]
    pub static mut qdf_log_timestamp_type: u32 = (((1 as i32)) as u32);
    pub static mut qdf_state_info_table: [Option<unsafe extern "C" fn(*mut *mut u8, *mut u16)>; 167] = [None; 167];
    #[unsafe(no_mangle)]
    pub static mut print_ctrl_obj: [qdf_print_ctrl; 32] = [unsafe { core::mem::zeroed() }; 32];
    #[unsafe(no_mangle)]
    pub static mut g_qdf_category_name: [category_name_info; 167] = unsafe { { let mut __init: [category_name_info; 167] = core::mem::zeroed();
__init[0].category_name_str[0] = 116u8;
__init[0].category_name_str[1] = 100u8;
__init[0].category_name_str[2] = 108u8;
__init[0].category_name_str[3] = 115u8;
__init[1].category_name_str[0] = 65u8;
__init[1].category_name_str[1] = 67u8;
__init[1].category_name_str[2] = 83u8;
__init[2].category_name_str[0] = 115u8;
__init[2].category_name_str[1] = 99u8;
__init[2].category_name_str[2] = 97u8;
__init[2].category_name_str[3] = 110u8;
__init[2].category_name_str[4] = 32u8;
__init[2].category_name_str[5] = 115u8;
__init[2].category_name_str[6] = 116u8;
__init[2].category_name_str[7] = 97u8;
__init[2].category_name_str[8] = 116u8;
__init[2].category_name_str[9] = 101u8;
__init[2].category_name_str[10] = 32u8;
__init[2].category_name_str[11] = 109u8;
__init[2].category_name_str[12] = 97u8;
__init[2].category_name_str[13] = 99u8;
__init[2].category_name_str[14] = 104u8;
__init[2].category_name_str[15] = 105u8;
__init[2].category_name_str[16] = 110u8;
__init[2].category_name_str[17] = 101u8;
__init[3].category_name_str[0] = 115u8;
__init[3].category_name_str[1] = 99u8;
__init[3].category_name_str[2] = 97u8;
__init[3].category_name_str[3] = 110u8;
__init[3].category_name_str[4] = 32u8;
__init[3].category_name_str[5] = 101u8;
__init[3].category_name_str[6] = 110u8;
__init[3].category_name_str[7] = 116u8;
__init[3].category_name_str[8] = 114u8;
__init[3].category_name_str[9] = 121u8;
__init[4].category_name_str[0] = 87u8;
__init[4].category_name_str[1] = 68u8;
__init[4].category_name_str[2] = 83u8;
__init[5].category_name_str[0] = 97u8;
__init[5].category_name_str[1] = 99u8;
__init[5].category_name_str[2] = 116u8;
__init[5].category_name_str[3] = 105u8;
__init[5].category_name_str[4] = 111u8;
__init[5].category_name_str[5] = 110u8;
__init[6].category_name_str[0] = 83u8;
__init[6].category_name_str[1] = 84u8;
__init[6].category_name_str[2] = 65u8;
__init[6].category_name_str[3] = 32u8;
__init[6].category_name_str[4] = 114u8;
__init[6].category_name_str[5] = 111u8;
__init[6].category_name_str[6] = 97u8;
__init[6].category_name_str[7] = 109u8;
__init[6].category_name_str[8] = 105u8;
__init[6].category_name_str[9] = 110u8;
__init[6].category_name_str[10] = 103u8;
__init[7].category_name_str[0] = 105u8;
__init[7].category_name_str[1] = 110u8;
__init[7].category_name_str[2] = 97u8;
__init[7].category_name_str[3] = 99u8;
__init[7].category_name_str[4] = 116u8;
__init[7].category_name_str[5] = 105u8;
__init[7].category_name_str[6] = 118u8;
__init[7].category_name_str[7] = 105u8;
__init[7].category_name_str[8] = 116u8;
__init[7].category_name_str[9] = 121u8;
__init[8].category_name_str[0] = 49u8;
__init[8].category_name_str[1] = 49u8;
__init[8].category_name_str[2] = 104u8;
__init[9].category_name_str[0] = 73u8;
__init[9].category_name_str[1] = 81u8;
__init[9].category_name_str[2] = 85u8;
__init[9].category_name_str[3] = 69u8;
__init[10].category_name_str[0] = 87u8;
__init[10].category_name_str[1] = 77u8;
__init[10].category_name_str[2] = 69u8;
__init[11].category_name_str[0] = 65u8;
__init[11].category_name_str[1] = 67u8;
__init[11].category_name_str[2] = 76u8;
__init[12].category_name_str[0] = 87u8;
__init[12].category_name_str[1] = 80u8;
__init[12].category_name_str[2] = 65u8;
__init[12].category_name_str[3] = 47u8;
__init[12].category_name_str[4] = 82u8;
__init[12].category_name_str[5] = 83u8;
__init[12].category_name_str[6] = 78u8;
__init[13].category_name_str[0] = 100u8;
__init[13].category_name_str[1] = 117u8;
__init[13].category_name_str[2] = 109u8;
__init[13].category_name_str[3] = 112u8;
__init[13].category_name_str[4] = 32u8;
__init[13].category_name_str[5] = 56u8;
__init[13].category_name_str[6] = 48u8;
__init[13].category_name_str[7] = 50u8;
__init[13].category_name_str[8] = 46u8;
__init[13].category_name_str[9] = 49u8;
__init[13].category_name_str[10] = 120u8;
__init[13].category_name_str[11] = 32u8;
__init[13].category_name_str[12] = 107u8;
__init[13].category_name_str[13] = 101u8;
__init[13].category_name_str[14] = 121u8;
__init[13].category_name_str[15] = 115u8;
__init[14].category_name_str[0] = 100u8;
__init[14].category_name_str[1] = 117u8;
__init[14].category_name_str[2] = 109u8;
__init[14].category_name_str[3] = 112u8;
__init[14].category_name_str[4] = 32u8;
__init[14].category_name_str[5] = 114u8;
__init[14].category_name_str[6] = 97u8;
__init[14].category_name_str[7] = 100u8;
__init[14].category_name_str[8] = 105u8;
__init[14].category_name_str[9] = 117u8;
__init[14].category_name_str[10] = 115u8;
__init[14].category_name_str[11] = 32u8;
__init[14].category_name_str[12] = 112u8;
__init[14].category_name_str[13] = 97u8;
__init[14].category_name_str[14] = 99u8;
__init[14].category_name_str[15] = 107u8;
__init[14].category_name_str[16] = 101u8;
__init[14].category_name_str[17] = 116u8;
__init[15].category_name_str[0] = 56u8;
__init[15].category_name_str[1] = 48u8;
__init[15].category_name_str[2] = 50u8;
__init[15].category_name_str[3] = 46u8;
__init[15].category_name_str[4] = 49u8;
__init[15].category_name_str[5] = 120u8;
__init[15].category_name_str[6] = 32u8;
__init[15].category_name_str[7] = 114u8;
__init[15].category_name_str[8] = 97u8;
__init[15].category_name_str[9] = 100u8;
__init[15].category_name_str[10] = 105u8;
__init[15].category_name_str[11] = 117u8;
__init[15].category_name_str[12] = 115u8;
__init[15].category_name_str[13] = 32u8;
__init[15].category_name_str[14] = 99u8;
__init[15].category_name_str[15] = 108u8;
__init[15].category_name_str[16] = 105u8;
__init[15].category_name_str[17] = 101u8;
__init[15].category_name_str[18] = 110u8;
__init[15].category_name_str[19] = 116u8;
__init[16].category_name_str[0] = 56u8;
__init[16].category_name_str[1] = 48u8;
__init[16].category_name_str[2] = 50u8;
__init[16].category_name_str[3] = 46u8;
__init[16].category_name_str[4] = 49u8;
__init[16].category_name_str[5] = 120u8;
__init[16].category_name_str[6] = 32u8;
__init[16].category_name_str[7] = 115u8;
__init[16].category_name_str[8] = 116u8;
__init[16].category_name_str[9] = 97u8;
__init[16].category_name_str[10] = 116u8;
__init[16].category_name_str[11] = 101u8;
__init[16].category_name_str[12] = 32u8;
__init[16].category_name_str[13] = 109u8;
__init[16].category_name_str[14] = 97u8;
__init[16].category_name_str[15] = 99u8;
__init[16].category_name_str[16] = 104u8;
__init[16].category_name_str[17] = 105u8;
__init[16].category_name_str[18] = 110u8;
__init[16].category_name_str[19] = 101u8;
__init[17].category_name_str[0] = 56u8;
__init[17].category_name_str[1] = 48u8;
__init[17].category_name_str[2] = 50u8;
__init[17].category_name_str[3] = 46u8;
__init[17].category_name_str[4] = 49u8;
__init[17].category_name_str[5] = 120u8;
__init[17].category_name_str[6] = 32u8;
__init[17].category_name_str[7] = 97u8;
__init[17].category_name_str[8] = 117u8;
__init[17].category_name_str[9] = 116u8;
__init[17].category_name_str[10] = 104u8;
__init[17].category_name_str[11] = 101u8;
__init[17].category_name_str[12] = 110u8;
__init[17].category_name_str[13] = 116u8;
__init[17].category_name_str[14] = 105u8;
__init[17].category_name_str[15] = 99u8;
__init[17].category_name_str[16] = 97u8;
__init[17].category_name_str[17] = 116u8;
__init[17].category_name_str[18] = 111u8;
__init[17].category_name_str[19] = 114u8;
__init[18].category_name_str[0] = 112u8;
__init[18].category_name_str[1] = 111u8;
__init[18].category_name_str[2] = 119u8;
__init[18].category_name_str[3] = 101u8;
__init[18].category_name_str[4] = 114u8;
__init[18].category_name_str[5] = 32u8;
__init[18].category_name_str[6] = 115u8;
__init[18].category_name_str[7] = 97u8;
__init[18].category_name_str[8] = 118u8;
__init[18].category_name_str[9] = 101u8;
__init[19].category_name_str[0] = 115u8;
__init[19].category_name_str[1] = 116u8;
__init[19].category_name_str[2] = 97u8;
__init[19].category_name_str[3] = 116u8;
__init[19].category_name_str[4] = 101u8;
__init[20].category_name_str[0] = 111u8;
__init[20].category_name_str[1] = 117u8;
__init[20].category_name_str[2] = 116u8;
__init[20].category_name_str[3] = 112u8;
__init[20].category_name_str[4] = 117u8;
__init[20].category_name_str[5] = 116u8;
__init[21].category_name_str[0] = 115u8;
__init[21].category_name_str[1] = 99u8;
__init[21].category_name_str[2] = 97u8;
__init[21].category_name_str[3] = 110u8;
__init[22].category_name_str[0] = 97u8;
__init[22].category_name_str[1] = 117u8;
__init[22].category_name_str[2] = 116u8;
__init[22].category_name_str[3] = 104u8;
__init[22].category_name_str[4] = 101u8;
__init[22].category_name_str[5] = 110u8;
__init[22].category_name_str[6] = 116u8;
__init[22].category_name_str[7] = 105u8;
__init[22].category_name_str[8] = 99u8;
__init[22].category_name_str[9] = 97u8;
__init[22].category_name_str[10] = 116u8;
__init[22].category_name_str[11] = 105u8;
__init[22].category_name_str[12] = 111u8;
__init[22].category_name_str[13] = 110u8;
__init[23].category_name_str[0] = 97u8;
__init[23].category_name_str[1] = 115u8;
__init[23].category_name_str[2] = 115u8;
__init[23].category_name_str[3] = 111u8;
__init[23].category_name_str[4] = 99u8;
__init[23].category_name_str[5] = 105u8;
__init[23].category_name_str[6] = 97u8;
__init[23].category_name_str[7] = 116u8;
__init[23].category_name_str[8] = 105u8;
__init[23].category_name_str[9] = 111u8;
__init[23].category_name_str[10] = 110u8;
__init[24].category_name_str[0] = 110u8;
__init[24].category_name_str[1] = 111u8;
__init[24].category_name_str[2] = 100u8;
__init[24].category_name_str[3] = 101u8;
__init[25].category_name_str[0] = 101u8;
__init[25].category_name_str[1] = 108u8;
__init[25].category_name_str[2] = 101u8;
__init[25].category_name_str[3] = 109u8;
__init[25].category_name_str[4] = 101u8;
__init[25].category_name_str[5] = 110u8;
__init[25].category_name_str[6] = 116u8;
__init[25].category_name_str[7] = 32u8;
__init[25].category_name_str[8] = 73u8;
__init[25].category_name_str[9] = 68u8;
__init[26].category_name_str[0] = 114u8;
__init[26].category_name_str[1] = 97u8;
__init[26].category_name_str[2] = 116u8;
__init[26].category_name_str[3] = 101u8;
__init[27].category_name_str[0] = 105u8;
__init[27].category_name_str[1] = 110u8;
__init[27].category_name_str[2] = 112u8;
__init[27].category_name_str[3] = 117u8;
__init[27].category_name_str[4] = 116u8;
__init[28].category_name_str[0] = 99u8;
__init[28].category_name_str[1] = 114u8;
__init[28].category_name_str[2] = 121u8;
__init[28].category_name_str[3] = 112u8;
__init[28].category_name_str[4] = 116u8;
__init[28].category_name_str[5] = 111u8;
__init[29].category_name_str[0] = 100u8;
__init[29].category_name_str[1] = 117u8;
__init[29].category_name_str[2] = 109u8;
__init[29].category_name_str[3] = 112u8;
__init[29].category_name_str[4] = 32u8;
__init[29].category_name_str[5] = 112u8;
__init[29].category_name_str[6] = 97u8;
__init[29].category_name_str[7] = 99u8;
__init[29].category_name_str[8] = 107u8;
__init[29].category_name_str[9] = 101u8;
__init[29].category_name_str[10] = 116u8;
__init[30].category_name_str[0] = 100u8;
__init[30].category_name_str[1] = 101u8;
__init[30].category_name_str[2] = 98u8;
__init[30].category_name_str[3] = 117u8;
__init[30].category_name_str[4] = 103u8;
__init[31].category_name_str[0] = 109u8;
__init[31].category_name_str[1] = 108u8;
__init[31].category_name_str[2] = 109u8;
__init[31].category_name_str[3] = 101u8;
__init[32].category_name_str[0] = 114u8;
__init[32].category_name_str[1] = 114u8;
__init[32].category_name_str[2] = 109u8;
__init[33].category_name_str[0] = 119u8;
__init[33].category_name_str[1] = 110u8;
__init[33].category_name_str[2] = 109u8;
__init[34].category_name_str[0] = 112u8;
__init[34].category_name_str[1] = 50u8;
__init[34].category_name_str[2] = 112u8;
__init[34].category_name_str[3] = 95u8;
__init[34].category_name_str[4] = 112u8;
__init[34].category_name_str[5] = 114u8;
__init[34].category_name_str[6] = 111u8;
__init[34].category_name_str[7] = 116u8;
__init[35].category_name_str[0] = 112u8;
__init[35].category_name_str[1] = 114u8;
__init[35].category_name_str[2] = 111u8;
__init[35].category_name_str[3] = 120u8;
__init[35].category_name_str[4] = 121u8;
__init[35].category_name_str[5] = 97u8;
__init[35].category_name_str[6] = 114u8;
__init[35].category_name_str[7] = 112u8;
__init[36].category_name_str[0] = 108u8;
__init[36].category_name_str[1] = 50u8;
__init[36].category_name_str[2] = 116u8;
__init[36].category_name_str[3] = 105u8;
__init[36].category_name_str[4] = 102u8;
__init[37].category_name_str[0] = 119u8;
__init[37].category_name_str[1] = 105u8;
__init[37].category_name_str[2] = 102u8;
__init[37].category_name_str[3] = 105u8;
__init[37].category_name_str[4] = 112u8;
__init[37].category_name_str[5] = 111u8;
__init[37].category_name_str[6] = 115u8;
__init[38].category_name_str[0] = 119u8;
__init[38].category_name_str[1] = 114u8;
__init[38].category_name_str[2] = 97u8;
__init[38].category_name_str[3] = 112u8;
__init[39].category_name_str[0] = 100u8;
__init[39].category_name_str[1] = 102u8;
__init[39].category_name_str[2] = 115u8;
__init[40].category_name_str[0] = 97u8;
__init[40].category_name_str[1] = 116u8;
__init[40].category_name_str[2] = 102u8;
__init[41].category_name_str[0] = 115u8;
__init[41].category_name_str[1] = 112u8;
__init[41].category_name_str[2] = 108u8;
__init[41].category_name_str[3] = 105u8;
__init[41].category_name_str[4] = 116u8;
__init[41].category_name_str[5] = 109u8;
__init[41].category_name_str[6] = 97u8;
__init[41].category_name_str[7] = 99u8;
__init[42].category_name_str[0] = 105u8;
__init[42].category_name_str[1] = 111u8;
__init[42].category_name_str[2] = 99u8;
__init[42].category_name_str[3] = 116u8;
__init[42].category_name_str[4] = 108u8;
__init[43].category_name_str[0] = 110u8;
__init[43].category_name_str[1] = 97u8;
__init[43].category_name_str[2] = 99u8;
__init[44].category_name_str[0] = 109u8;
__init[44].category_name_str[1] = 101u8;
__init[44].category_name_str[2] = 115u8;
__init[44].category_name_str[3] = 104u8;
__init[45].category_name_str[0] = 109u8;
__init[45].category_name_str[1] = 98u8;
__init[45].category_name_str[2] = 111u8;
__init[46].category_name_str[0] = 101u8;
__init[46].category_name_str[1] = 120u8;
__init[46].category_name_str[2] = 116u8;
__init[46].category_name_str[3] = 99u8;
__init[46].category_name_str[4] = 104u8;
__init[46].category_name_str[5] = 97u8;
__init[46].category_name_str[6] = 110u8;
__init[46].category_name_str[7] = 115u8;
__init[46].category_name_str[8] = 119u8;
__init[46].category_name_str[9] = 105u8;
__init[46].category_name_str[10] = 116u8;
__init[46].category_name_str[11] = 99u8;
__init[46].category_name_str[12] = 104u8;
__init[47].category_name_str[0] = 101u8;
__init[47].category_name_str[1] = 120u8;
__init[47].category_name_str[2] = 116u8;
__init[47].category_name_str[3] = 99u8;
__init[47].category_name_str[4] = 104u8;
__init[47].category_name_str[5] = 97u8;
__init[47].category_name_str[6] = 110u8;
__init[47].category_name_str[7] = 115u8;
__init[47].category_name_str[8] = 99u8;
__init[47].category_name_str[9] = 97u8;
__init[47].category_name_str[10] = 110u8;
__init[48].category_name_str[0] = 116u8;
__init[48].category_name_str[1] = 108u8;
__init[48].category_name_str[2] = 115u8;
__init[48].category_name_str[3] = 104u8;
__init[48].category_name_str[4] = 105u8;
__init[48].category_name_str[5] = 109u8;
__init[49].category_name_str[0] = 87u8;
__init[49].category_name_str[1] = 77u8;
__init[49].category_name_str[2] = 73u8;
__init[50].category_name_str[0] = 72u8;
__init[50].category_name_str[1] = 84u8;
__init[50].category_name_str[2] = 84u8;
__init[51].category_name_str[0] = 72u8;
__init[51].category_name_str[1] = 68u8;
__init[51].category_name_str[2] = 68u8;
__init[52].category_name_str[0] = 83u8;
__init[52].category_name_str[1] = 77u8;
__init[52].category_name_str[2] = 69u8;
__init[53].category_name_str[0] = 80u8;
__init[53].category_name_str[1] = 69u8;
__init[54].category_name_str[0] = 87u8;
__init[54].category_name_str[1] = 77u8;
__init[54].category_name_str[2] = 65u8;
__init[55].category_name_str[0] = 83u8;
__init[55].category_name_str[1] = 89u8;
__init[55].category_name_str[2] = 83u8;
__init[56].category_name_str[0] = 81u8;
__init[56].category_name_str[1] = 68u8;
__init[56].category_name_str[2] = 70u8;
__init[57].category_name_str[0] = 83u8;
__init[57].category_name_str[1] = 65u8;
__init[57].category_name_str[2] = 80u8;
__init[58].category_name_str[0] = 72u8;
__init[58].category_name_str[1] = 68u8;
__init[58].category_name_str[2] = 68u8;
__init[58].category_name_str[3] = 95u8;
__init[58].category_name_str[4] = 83u8;
__init[58].category_name_str[5] = 65u8;
__init[58].category_name_str[6] = 80u8;
__init[59].category_name_str[0] = 68u8;
__init[59].category_name_str[1] = 65u8;
__init[59].category_name_str[2] = 84u8;
__init[59].category_name_str[3] = 65u8;
__init[60].category_name_str[0] = 83u8;
__init[60].category_name_str[1] = 65u8;
__init[60].category_name_str[2] = 80u8;
__init[60].category_name_str[3] = 95u8;
__init[60].category_name_str[4] = 68u8;
__init[60].category_name_str[5] = 65u8;
__init[60].category_name_str[6] = 84u8;
__init[60].category_name_str[7] = 65u8;
__init[61].category_name_str[0] = 72u8;
__init[61].category_name_str[1] = 73u8;
__init[61].category_name_str[2] = 70u8;
__init[62].category_name_str[0] = 72u8;
__init[62].category_name_str[1] = 84u8;
__init[62].category_name_str[2] = 67u8;
__init[63].category_name_str[0] = 84u8;
__init[63].category_name_str[1] = 88u8;
__init[63].category_name_str[2] = 82u8;
__init[63].category_name_str[3] = 88u8;
__init[64].category_name_str[0] = 81u8;
__init[64].category_name_str[1] = 68u8;
__init[64].category_name_str[2] = 70u8;
__init[64].category_name_str[3] = 95u8;
__init[64].category_name_str[4] = 68u8;
__init[64].category_name_str[5] = 69u8;
__init[64].category_name_str[6] = 86u8;
__init[65].category_name_str[0] = 67u8;
__init[65].category_name_str[1] = 70u8;
__init[65].category_name_str[2] = 71u8;
__init[66].category_name_str[0] = 66u8;
__init[66].category_name_str[1] = 77u8;
__init[66].category_name_str[2] = 73u8;
__init[67].category_name_str[0] = 69u8;
__init[67].category_name_str[1] = 80u8;
__init[67].category_name_str[2] = 80u8;
__init[67].category_name_str[3] = 73u8;
__init[67].category_name_str[4] = 78u8;
__init[67].category_name_str[5] = 71u8;
__init[68].category_name_str[0] = 81u8;
__init[68].category_name_str[1] = 86u8;
__init[68].category_name_str[2] = 73u8;
__init[68].category_name_str[3] = 84u8;
__init[69].category_name_str[0] = 68u8;
__init[69].category_name_str[1] = 80u8;
__init[70].category_name_str[0] = 72u8;
__init[70].category_name_str[1] = 65u8;
__init[70].category_name_str[2] = 76u8;
__init[71].category_name_str[0] = 83u8;
__init[71].category_name_str[1] = 79u8;
__init[71].category_name_str[2] = 67u8;
__init[72].category_name_str[0] = 79u8;
__init[72].category_name_str[1] = 83u8;
__init[72].category_name_str[2] = 73u8;
__init[72].category_name_str[3] = 70u8;
__init[73].category_name_str[0] = 84u8;
__init[73].category_name_str[1] = 73u8;
__init[73].category_name_str[2] = 70u8;
__init[74].category_name_str[0] = 83u8;
__init[74].category_name_str[1] = 67u8;
__init[74].category_name_str[2] = 72u8;
__init[75].category_name_str[0] = 77u8;
__init[75].category_name_str[1] = 71u8;
__init[75].category_name_str[2] = 77u8;
__init[75].category_name_str[3] = 84u8;
__init[75].category_name_str[4] = 95u8;
__init[75].category_name_str[5] = 84u8;
__init[75].category_name_str[6] = 88u8;
__init[75].category_name_str[7] = 82u8;
__init[75].category_name_str[8] = 88u8;
__init[77].category_name_str[0] = 80u8;
__init[77].category_name_str[1] = 77u8;
__init[77].category_name_str[2] = 79u8;
__init[79].category_name_str[0] = 80u8;
__init[79].category_name_str[1] = 79u8;
__init[79].category_name_str[2] = 76u8;
__init[79].category_name_str[3] = 73u8;
__init[79].category_name_str[4] = 67u8;
__init[79].category_name_str[5] = 89u8;
__init[79].category_name_str[6] = 95u8;
__init[79].category_name_str[7] = 77u8;
__init[79].category_name_str[8] = 71u8;
__init[79].category_name_str[9] = 82u8;
__init[82].category_name_str[0] = 83u8;
__init[82].category_name_str[1] = 65u8;
__init[82].category_name_str[2] = 95u8;
__init[82].category_name_str[3] = 65u8;
__init[82].category_name_str[4] = 80u8;
__init[82].category_name_str[5] = 73u8;
__init[83].category_name_str[0] = 78u8;
__init[83].category_name_str[1] = 65u8;
__init[83].category_name_str[2] = 78u8;
__init[86].category_name_str[0] = 83u8;
__init[86].category_name_str[1] = 80u8;
__init[86].category_name_str[2] = 69u8;
__init[86].category_name_str[3] = 67u8;
__init[86].category_name_str[4] = 84u8;
__init[86].category_name_str[5] = 82u8;
__init[86].category_name_str[6] = 65u8;
__init[86].category_name_str[7] = 76u8;
__init[78].category_name_str[0] = 80u8;
__init[78].category_name_str[1] = 50u8;
__init[78].category_name_str[2] = 80u8;
__init[84].category_name_str[0] = 79u8;
__init[84].category_name_str[1] = 70u8;
__init[84].category_name_str[2] = 70u8;
__init[84].category_name_str[3] = 67u8;
__init[84].category_name_str[4] = 72u8;
__init[84].category_name_str[5] = 65u8;
__init[84].category_name_str[6] = 78u8;
__init[81].category_name_str[0] = 82u8;
__init[81].category_name_str[1] = 69u8;
__init[81].category_name_str[2] = 71u8;
__init[81].category_name_str[3] = 85u8;
__init[81].category_name_str[4] = 76u8;
__init[81].category_name_str[5] = 65u8;
__init[81].category_name_str[6] = 84u8;
__init[81].category_name_str[7] = 79u8;
__init[81].category_name_str[8] = 82u8;
__init[81].category_name_str[9] = 89u8;
__init[87].category_name_str[0] = 79u8;
__init[87].category_name_str[1] = 66u8;
__init[87].category_name_str[2] = 74u8;
__init[87].category_name_str[3] = 77u8;
__init[87].category_name_str[4] = 71u8;
__init[87].category_name_str[5] = 82u8;
__init[76].category_name_str[0] = 83u8;
__init[76].category_name_str[1] = 69u8;
__init[76].category_name_str[2] = 82u8;
__init[88].category_name_str[0] = 78u8;
__init[88].category_name_str[1] = 83u8;
__init[88].category_name_str[2] = 83u8;
__init[89].category_name_str[0] = 114u8;
__init[89].category_name_str[1] = 111u8;
__init[89].category_name_str[2] = 97u8;
__init[89].category_name_str[3] = 109u8;
__init[89].category_name_str[4] = 32u8;
__init[89].category_name_str[5] = 100u8;
__init[89].category_name_str[6] = 101u8;
__init[89].category_name_str[7] = 98u8;
__init[89].category_name_str[8] = 117u8;
__init[89].category_name_str[9] = 103u8;
__init[91].category_name_str[0] = 68u8;
__init[91].category_name_str[1] = 73u8;
__init[91].category_name_str[2] = 82u8;
__init[91].category_name_str[3] = 69u8;
__init[91].category_name_str[4] = 67u8;
__init[91].category_name_str[5] = 84u8;
__init[91].category_name_str[6] = 95u8;
__init[91].category_name_str[7] = 66u8;
__init[91].category_name_str[8] = 85u8;
__init[91].category_name_str[9] = 70u8;
__init[91].category_name_str[10] = 95u8;
__init[91].category_name_str[11] = 82u8;
__init[91].category_name_str[12] = 88u8;
__init[92].category_name_str[0] = 100u8;
__init[92].category_name_str[1] = 105u8;
__init[92].category_name_str[2] = 115u8;
__init[92].category_name_str[3] = 97u8;
__init[93].category_name_str[0] = 71u8;
__init[93].category_name_str[1] = 82u8;
__init[93].category_name_str[2] = 69u8;
__init[93].category_name_str[3] = 69u8;
__init[93].category_name_str[4] = 78u8;
__init[93].category_name_str[5] = 95u8;
__init[93].category_name_str[6] = 65u8;
__init[93].category_name_str[7] = 80u8;
__init[95].category_name_str[0] = 70u8;
__init[95].category_name_str[1] = 73u8;
__init[95].category_name_str[2] = 76u8;
__init[95].category_name_str[3] = 83u8;
__init[95].category_name_str[4] = 32u8;
__init[95].category_name_str[5] = 100u8;
__init[95].category_name_str[6] = 105u8;
__init[95].category_name_str[7] = 115u8;
__init[95].category_name_str[8] = 99u8;
__init[95].category_name_str[9] = 111u8;
__init[95].category_name_str[10] = 118u8;
__init[95].category_name_str[11] = 101u8;
__init[95].category_name_str[12] = 114u8;
__init[95].category_name_str[13] = 121u8;
__init[94].category_name_str[0] = 70u8;
__init[94].category_name_str[1] = 84u8;
__init[94].category_name_str[2] = 77u8;
__init[96].category_name_str[0] = 79u8;
__init[96].category_name_str[1] = 67u8;
__init[96].category_name_str[2] = 66u8;
__init[80].category_name_str[0] = 67u8;
__init[80].category_name_str[1] = 79u8;
__init[80].category_name_str[2] = 78u8;
__init[80].category_name_str[3] = 70u8;
__init[80].category_name_str[4] = 73u8;
__init[80].category_name_str[5] = 71u8;
__init[97].category_name_str[0] = 73u8;
__init[97].category_name_str[1] = 80u8;
__init[97].category_name_str[2] = 65u8;
__init[98].category_name_str[0] = 67u8;
__init[98].category_name_str[1] = 80u8;
__init[98].category_name_str[2] = 95u8;
__init[98].category_name_str[3] = 83u8;
__init[98].category_name_str[4] = 84u8;
__init[98].category_name_str[5] = 65u8;
__init[98].category_name_str[6] = 84u8;
__init[98].category_name_str[7] = 83u8;
__init[116].category_name_str[0] = 68u8;
__init[116].category_name_str[1] = 67u8;
__init[116].category_name_str[2] = 83u8;
__init[99].category_name_str[0] = 97u8;
__init[99].category_name_str[1] = 99u8;
__init[99].category_name_str[2] = 116u8;
__init[99].category_name_str[3] = 105u8;
__init[99].category_name_str[4] = 111u8;
__init[99].category_name_str[5] = 110u8;
__init[99].category_name_str[6] = 95u8;
__init[99].category_name_str[7] = 111u8;
__init[99].category_name_str[8] = 117u8;
__init[99].category_name_str[9] = 105u8;
__init[100].category_name_str[0] = 84u8;
__init[100].category_name_str[1] = 65u8;
__init[100].category_name_str[2] = 82u8;
__init[100].category_name_str[3] = 71u8;
__init[100].category_name_str[4] = 69u8;
__init[100].category_name_str[5] = 84u8;
__init[101].category_name_str[0] = 77u8;
__init[101].category_name_str[1] = 66u8;
__init[101].category_name_str[2] = 83u8;
__init[101].category_name_str[3] = 83u8;
__init[101].category_name_str[4] = 73u8;
__init[101].category_name_str[5] = 69u8;
__init[102].category_name_str[0] = 102u8;
__init[102].category_name_str[1] = 119u8;
__init[102].category_name_str[2] = 111u8;
__init[102].category_name_str[3] = 108u8;
__init[103].category_name_str[0] = 83u8;
__init[103].category_name_str[1] = 77u8;
__init[103].category_name_str[2] = 95u8;
__init[103].category_name_str[3] = 69u8;
__init[103].category_name_str[4] = 78u8;
__init[103].category_name_str[5] = 71u8;
__init[104].category_name_str[0] = 67u8;
__init[104].category_name_str[1] = 77u8;
__init[104].category_name_str[2] = 78u8;
__init[104].category_name_str[3] = 95u8;
__init[104].category_name_str[4] = 77u8;
__init[104].category_name_str[5] = 76u8;
__init[104].category_name_str[6] = 77u8;
__init[104].category_name_str[7] = 69u8;
__init[105].category_name_str[0] = 66u8;
__init[105].category_name_str[1] = 83u8;
__init[105].category_name_str[2] = 83u8;
__init[105].category_name_str[3] = 67u8;
__init[105].category_name_str[4] = 79u8;
__init[105].category_name_str[5] = 76u8;
__init[105].category_name_str[6] = 79u8;
__init[105].category_name_str[7] = 82u8;
__init[106].category_name_str[0] = 67u8;
__init[106].category_name_str[1] = 70u8;
__init[106].category_name_str[2] = 82u8;
__init[107].category_name_str[0] = 84u8;
__init[107].category_name_str[1] = 88u8;
__init[107].category_name_str[2] = 95u8;
__init[107].category_name_str[3] = 67u8;
__init[107].category_name_str[4] = 65u8;
__init[107].category_name_str[5] = 80u8;
__init[107].category_name_str[6] = 84u8;
__init[107].category_name_str[7] = 85u8;
__init[107].category_name_str[8] = 82u8;
__init[107].category_name_str[9] = 69u8;
__init[107].category_name_str[10] = 95u8;
__init[107].category_name_str[11] = 69u8;
__init[107].category_name_str[12] = 78u8;
__init[107].category_name_str[13] = 72u8;
__init[107].category_name_str[14] = 65u8;
__init[107].category_name_str[15] = 78u8;
__init[107].category_name_str[16] = 67u8;
__init[107].category_name_str[17] = 69u8;
__init[108].category_name_str[0] = 73u8;
__init[108].category_name_str[1] = 78u8;
__init[108].category_name_str[2] = 84u8;
__init[108].category_name_str[3] = 69u8;
__init[108].category_name_str[4] = 82u8;
__init[108].category_name_str[5] = 79u8;
__init[108].category_name_str[6] = 80u8;
__init[108].category_name_str[7] = 95u8;
__init[108].category_name_str[8] = 73u8;
__init[108].category_name_str[9] = 83u8;
__init[108].category_name_str[10] = 83u8;
__init[108].category_name_str[11] = 85u8;
__init[108].category_name_str[12] = 69u8;
__init[108].category_name_str[13] = 83u8;
__init[108].category_name_str[14] = 95u8;
__init[108].category_name_str[15] = 65u8;
__init[108].category_name_str[16] = 80u8;
__init[109].category_name_str[0] = 100u8;
__init[109].category_name_str[1] = 108u8;
__init[109].category_name_str[2] = 109u8;
__init[110].category_name_str[0] = 81u8;
__init[110].category_name_str[1] = 76u8;
__init[110].category_name_str[2] = 68u8;
__init[111].category_name_str[0] = 68u8;
__init[111].category_name_str[1] = 121u8;
__init[111].category_name_str[2] = 110u8;
__init[111].category_name_str[3] = 97u8;
__init[111].category_name_str[4] = 109u8;
__init[111].category_name_str[5] = 105u8;
__init[111].category_name_str[6] = 99u8;
__init[111].category_name_str[7] = 32u8;
__init[111].category_name_str[8] = 77u8;
__init[111].category_name_str[9] = 111u8;
__init[111].category_name_str[10] = 100u8;
__init[111].category_name_str[11] = 101u8;
__init[111].category_name_str[12] = 32u8;
__init[111].category_name_str[13] = 67u8;
__init[111].category_name_str[14] = 104u8;
__init[111].category_name_str[15] = 97u8;
__init[111].category_name_str[16] = 110u8;
__init[111].category_name_str[17] = 103u8;
__init[111].category_name_str[18] = 101u8;
__init[112].category_name_str[0] = 67u8;
__init[112].category_name_str[1] = 79u8;
__init[112].category_name_str[2] = 69u8;
__init[112].category_name_str[3] = 88u8;
__init[115].category_name_str[0] = 77u8;
__init[115].category_name_str[1] = 111u8;
__init[115].category_name_str[2] = 110u8;
__init[115].category_name_str[3] = 105u8;
__init[115].category_name_str[4] = 116u8;
__init[115].category_name_str[5] = 111u8;
__init[115].category_name_str[6] = 114u8;
__init[115].category_name_str[7] = 32u8;
__init[115].category_name_str[8] = 70u8;
__init[115].category_name_str[9] = 105u8;
__init[115].category_name_str[10] = 108u8;
__init[115].category_name_str[11] = 116u8;
__init[115].category_name_str[12] = 101u8;
__init[115].category_name_str[13] = 114u8;
__init[114].category_name_str[0] = 112u8;
__init[114].category_name_str[1] = 107u8;
__init[114].category_name_str[2] = 116u8;
__init[114].category_name_str[3] = 95u8;
__init[114].category_name_str[4] = 99u8;
__init[114].category_name_str[5] = 97u8;
__init[114].category_name_str[6] = 112u8;
__init[114].category_name_str[7] = 116u8;
__init[114].category_name_str[8] = 117u8;
__init[114].category_name_str[9] = 114u8;
__init[114].category_name_str[10] = 101u8;
__init[117].category_name_str[0] = 82u8;
__init[117].category_name_str[1] = 80u8;
__init[117].category_name_str[2] = 84u8;
__init[117].category_name_str[3] = 82u8;
__init[118].category_name_str[0] = 54u8;
__init[118].category_name_str[1] = 71u8;
__init[118].category_name_str[2] = 72u8;
__init[118].category_name_str[3] = 90u8;
__init[119].category_name_str[0] = 73u8;
__init[119].category_name_str[1] = 79u8;
__init[119].category_name_str[2] = 84u8;
__init[119].category_name_str[3] = 95u8;
__init[119].category_name_str[4] = 83u8;
__init[119].category_name_str[5] = 73u8;
__init[119].category_name_str[6] = 77u8;
__init[121].category_name_str[0] = 77u8;
__init[121].category_name_str[1] = 83u8;
__init[121].category_name_str[2] = 67u8;
__init[121].category_name_str[3] = 83u8;
__init[122].category_name_str[0] = 71u8;
__init[122].category_name_str[1] = 80u8;
__init[122].category_name_str[2] = 73u8;
__init[122].category_name_str[3] = 79u8;
__init[122].category_name_str[4] = 95u8;
__init[122].category_name_str[5] = 67u8;
__init[122].category_name_str[6] = 70u8;
__init[122].category_name_str[7] = 71u8;
__init[120].category_name_str[0] = 73u8;
__init[120].category_name_str[1] = 70u8;
__init[120].category_name_str[2] = 95u8;
__init[120].category_name_str[3] = 77u8;
__init[120].category_name_str[4] = 71u8;
__init[120].category_name_str[5] = 82u8;
__init[123].category_name_str[0] = 68u8;
__init[123].category_name_str[1] = 73u8;
__init[123].category_name_str[2] = 65u8;
__init[123].category_name_str[3] = 71u8;
__init[124].category_name_str[0] = 68u8;
__init[124].category_name_str[1] = 80u8;
__init[124].category_name_str[2] = 95u8;
__init[124].category_name_str[3] = 73u8;
__init[124].category_name_str[4] = 78u8;
__init[124].category_name_str[5] = 73u8;
__init[124].category_name_str[6] = 84u8;
__init[125].category_name_str[0] = 68u8;
__init[125].category_name_str[1] = 80u8;
__init[125].category_name_str[2] = 95u8;
__init[125].category_name_str[3] = 84u8;
__init[125].category_name_str[4] = 88u8;
__init[126].category_name_str[0] = 68u8;
__init[126].category_name_str[1] = 80u8;
__init[126].category_name_str[2] = 95u8;
__init[126].category_name_str[3] = 82u8;
__init[126].category_name_str[4] = 88u8;
__init[127].category_name_str[0] = 68u8;
__init[127].category_name_str[1] = 80u8;
__init[127].category_name_str[2] = 95u8;
__init[127].category_name_str[3] = 83u8;
__init[127].category_name_str[4] = 84u8;
__init[127].category_name_str[5] = 65u8;
__init[127].category_name_str[6] = 84u8;
__init[127].category_name_str[7] = 83u8;
__init[128].category_name_str[0] = 68u8;
__init[128].category_name_str[1] = 80u8;
__init[128].category_name_str[2] = 95u8;
__init[128].category_name_str[3] = 72u8;
__init[128].category_name_str[4] = 84u8;
__init[128].category_name_str[5] = 84u8;
__init[129].category_name_str[0] = 68u8;
__init[129].category_name_str[1] = 80u8;
__init[129].category_name_str[2] = 95u8;
__init[129].category_name_str[3] = 80u8;
__init[129].category_name_str[4] = 69u8;
__init[129].category_name_str[5] = 69u8;
__init[129].category_name_str[6] = 82u8;
__init[130].category_name_str[0] = 68u8;
__init[130].category_name_str[1] = 80u8;
__init[130].category_name_str[2] = 95u8;
__init[130].category_name_str[3] = 82u8;
__init[130].category_name_str[4] = 88u8;
__init[130].category_name_str[5] = 95u8;
__init[130].category_name_str[6] = 69u8;
__init[130].category_name_str[7] = 82u8;
__init[130].category_name_str[8] = 82u8;
__init[130].category_name_str[9] = 79u8;
__init[130].category_name_str[10] = 82u8;
__init[131].category_name_str[0] = 68u8;
__init[131].category_name_str[1] = 80u8;
__init[131].category_name_str[2] = 95u8;
__init[131].category_name_str[3] = 72u8;
__init[131].category_name_str[4] = 84u8;
__init[131].category_name_str[5] = 84u8;
__init[131].category_name_str[6] = 95u8;
__init[131].category_name_str[7] = 84u8;
__init[131].category_name_str[8] = 88u8;
__init[131].category_name_str[9] = 95u8;
__init[131].category_name_str[10] = 83u8;
__init[131].category_name_str[11] = 84u8;
__init[131].category_name_str[12] = 65u8;
__init[131].category_name_str[13] = 84u8;
__init[131].category_name_str[14] = 83u8;
__init[132].category_name_str[0] = 68u8;
__init[132].category_name_str[1] = 80u8;
__init[132].category_name_str[2] = 95u8;
__init[132].category_name_str[3] = 82u8;
__init[132].category_name_str[4] = 88u8;
__init[132].category_name_str[5] = 95u8;
__init[132].category_name_str[6] = 77u8;
__init[132].category_name_str[7] = 79u8;
__init[132].category_name_str[8] = 78u8;
__init[132].category_name_str[9] = 95u8;
__init[132].category_name_str[10] = 83u8;
__init[132].category_name_str[11] = 84u8;
__init[132].category_name_str[12] = 65u8;
__init[132].category_name_str[13] = 84u8;
__init[132].category_name_str[14] = 85u8;
__init[132].category_name_str[15] = 83u8;
__init[133].category_name_str[0] = 68u8;
__init[133].category_name_str[1] = 80u8;
__init[133].category_name_str[2] = 95u8;
__init[133].category_name_str[3] = 82u8;
__init[133].category_name_str[4] = 88u8;
__init[133].category_name_str[5] = 95u8;
__init[133].category_name_str[6] = 77u8;
__init[133].category_name_str[7] = 79u8;
__init[133].category_name_str[8] = 78u8;
__init[133].category_name_str[9] = 95u8;
__init[133].category_name_str[10] = 68u8;
__init[133].category_name_str[11] = 69u8;
__init[133].category_name_str[12] = 83u8;
__init[133].category_name_str[13] = 84u8;
__init[134].category_name_str[0] = 68u8;
__init[134].category_name_str[1] = 80u8;
__init[134].category_name_str[2] = 95u8;
__init[134].category_name_str[3] = 82u8;
__init[134].category_name_str[4] = 69u8;
__init[134].category_name_str[5] = 79u8;
__init[135].category_name_str[0] = 68u8;
__init[135].category_name_str[1] = 80u8;
__init[135].category_name_str[2] = 95u8;
__init[135].category_name_str[3] = 84u8;
__init[135].category_name_str[4] = 88u8;
__init[135].category_name_str[5] = 95u8;
__init[135].category_name_str[6] = 67u8;
__init[135].category_name_str[7] = 79u8;
__init[135].category_name_str[8] = 77u8;
__init[135].category_name_str[9] = 80u8;
__init[136].category_name_str[0] = 68u8;
__init[136].category_name_str[1] = 80u8;
__init[136].category_name_str[2] = 95u8;
__init[136].category_name_str[3] = 86u8;
__init[136].category_name_str[4] = 68u8;
__init[136].category_name_str[5] = 69u8;
__init[136].category_name_str[6] = 86u8;
__init[137].category_name_str[0] = 68u8;
__init[137].category_name_str[1] = 80u8;
__init[137].category_name_str[2] = 95u8;
__init[137].category_name_str[3] = 67u8;
__init[137].category_name_str[4] = 68u8;
__init[137].category_name_str[5] = 80u8;
__init[138].category_name_str[0] = 84u8;
__init[138].category_name_str[1] = 83u8;
__init[138].category_name_str[2] = 79u8;
__init[139].category_name_str[0] = 77u8;
__init[139].category_name_str[1] = 69u8;
__init[140].category_name_str[0] = 81u8;
__init[140].category_name_str[1] = 87u8;
__init[140].category_name_str[2] = 82u8;
__init[140].category_name_str[3] = 65u8;
__init[140].category_name_str[4] = 80u8;
__init[141].category_name_str[0] = 68u8;
__init[141].category_name_str[1] = 66u8;
__init[141].category_name_str[2] = 68u8;
__init[141].category_name_str[3] = 67u8;
__init[141].category_name_str[4] = 95u8;
__init[141].category_name_str[5] = 82u8;
__init[141].category_name_str[6] = 69u8;
__init[141].category_name_str[7] = 80u8;
__init[142].category_name_str[0] = 69u8;
__init[142].category_name_str[1] = 88u8;
__init[142].category_name_str[2] = 84u8;
__init[142].category_name_str[3] = 95u8;
__init[142].category_name_str[4] = 65u8;
__init[142].category_name_str[5] = 80u8;
__init[143].category_name_str[0] = 77u8;
__init[143].category_name_str[1] = 76u8;
__init[143].category_name_str[2] = 79u8;
__init[143].category_name_str[3] = 95u8;
__init[143].category_name_str[4] = 77u8;
__init[143].category_name_str[5] = 71u8;
__init[143].category_name_str[6] = 82u8;
__init[147].category_name_str[0] = 77u8;
__init[147].category_name_str[1] = 71u8;
__init[147].category_name_str[2] = 77u8;
__init[147].category_name_str[3] = 84u8;
__init[147].category_name_str[4] = 95u8;
__init[147].category_name_str[5] = 82u8;
__init[147].category_name_str[6] = 88u8;
__init[147].category_name_str[7] = 95u8;
__init[147].category_name_str[8] = 82u8;
__init[147].category_name_str[9] = 69u8;
__init[147].category_name_str[10] = 79u8;
__init[144].category_name_str[0] = 77u8;
__init[144].category_name_str[1] = 76u8;
__init[144].category_name_str[2] = 79u8;
__init[144].category_name_str[3] = 73u8;
__init[144].category_name_str[4] = 69u8;
__init[145].category_name_str[0] = 77u8;
__init[145].category_name_str[1] = 66u8;
__init[145].category_name_str[2] = 83u8;
__init[145].category_name_str[3] = 83u8;
__init[146].category_name_str[0] = 77u8;
__init[146].category_name_str[1] = 79u8;
__init[146].category_name_str[2] = 78u8;
__init[146].category_name_str[3] = 73u8;
__init[146].category_name_str[4] = 84u8;
__init[146].category_name_str[5] = 79u8;
__init[146].category_name_str[6] = 82u8;
__init[148].category_name_str[0] = 65u8;
__init[148].category_name_str[1] = 70u8;
__init[148].category_name_str[2] = 67u8;
__init[150].category_name_str[0] = 84u8;
__init[150].category_name_str[1] = 87u8;
__init[150].category_name_str[2] = 84u8;
__init[85].category_name_str[0] = 83u8;
__init[85].category_name_str[1] = 79u8;
__init[85].category_name_str[2] = 78u8;
__init[152].category_name_str[0] = 80u8;
__init[152].category_name_str[1] = 82u8;
__init[152].category_name_str[2] = 69u8;
__init[152].category_name_str[3] = 95u8;
__init[152].category_name_str[4] = 67u8;
__init[152].category_name_str[5] = 65u8;
__init[152].category_name_str[6] = 67u8;
__init[153].category_name_str[0] = 84u8;
__init[153].category_name_str[1] = 50u8;
__init[153].category_name_str[2] = 76u8;
__init[153].category_name_str[3] = 77u8;
__init[154].category_name_str[0] = 68u8;
__init[154].category_name_str[1] = 80u8;
__init[154].category_name_str[2] = 95u8;
__init[154].category_name_str[3] = 83u8;
__init[154].category_name_str[4] = 65u8;
__init[154].category_name_str[5] = 87u8;
__init[154].category_name_str[6] = 70u8;
__init[155].category_name_str[0] = 83u8;
__init[155].category_name_str[1] = 67u8;
__init[155].category_name_str[2] = 83u8;
__init[151].category_name_str[0] = 85u8;
__init[151].category_name_str[1] = 77u8;
__init[151].category_name_str[2] = 65u8;
__init[151].category_name_str[3] = 67u8;
__init[151].category_name_str[4] = 95u8;
__init[151].category_name_str[5] = 72u8;
__init[151].category_name_str[6] = 87u8;
__init[151].category_name_str[7] = 95u8;
__init[151].category_name_str[8] = 82u8;
__init[151].category_name_str[9] = 69u8;
__init[151].category_name_str[10] = 83u8;
__init[151].category_name_str[11] = 69u8;
__init[151].category_name_str[12] = 84u8;
__init[156].category_name_str[0] = 67u8;
__init[156].category_name_str[1] = 79u8;
__init[156].category_name_str[2] = 65u8;
__init[156].category_name_str[3] = 80u8;
__init[113].category_name_str[0] = 84u8;
__init[113].category_name_str[1] = 105u8;
__init[113].category_name_str[2] = 109u8;
__init[113].category_name_str[3] = 101u8;
__init[113].category_name_str[4] = 32u8;
__init[113].category_name_str[5] = 83u8;
__init[113].category_name_str[6] = 121u8;
__init[113].category_name_str[7] = 110u8;
__init[113].category_name_str[8] = 99u8;
__init[149].category_name_str[0] = 87u8;
__init[149].category_name_str[1] = 73u8;
__init[149].category_name_str[2] = 70u8;
__init[149].category_name_str[3] = 73u8;
__init[149].category_name_str[4] = 32u8;
__init[149].category_name_str[5] = 82u8;
__init[149].category_name_str[6] = 65u8;
__init[149].category_name_str[7] = 68u8;
__init[149].category_name_str[8] = 65u8;
__init[149].category_name_str[9] = 82u8;
__init[90].category_name_str[0] = 67u8;
__init[90].category_name_str[1] = 68u8;
__init[90].category_name_str[2] = 80u8;
__init[157].category_name_str[0] = 81u8;
__init[157].category_name_str[1] = 77u8;
__init[157].category_name_str[2] = 73u8;
__init[158].category_name_str[0] = 83u8;
__init[158].category_name_str[1] = 79u8;
__init[158].category_name_str[2] = 85u8;
__init[158].category_name_str[3] = 78u8;
__init[158].category_name_str[4] = 68u8;
__init[158].category_name_str[5] = 73u8;
__init[158].category_name_str[6] = 78u8;
__init[158].category_name_str[7] = 71u8;
__init[159].category_name_str[0] = 83u8;
__init[159].category_name_str[1] = 65u8;
__init[159].category_name_str[2] = 87u8;
__init[159].category_name_str[3] = 70u8;
__init[160].category_name_str[0] = 69u8;
__init[160].category_name_str[1] = 80u8;
__init[160].category_name_str[2] = 67u8;
__init[160].category_name_str[3] = 83u8;
__init[161].category_name_str[0] = 76u8;
__init[161].category_name_str[1] = 76u8;
__init[161].category_name_str[2] = 95u8;
__init[161].category_name_str[3] = 83u8;
__init[161].category_name_str[4] = 65u8;
__init[161].category_name_str[5] = 80u8;
__init[162].category_name_str[0] = 67u8;
__init[162].category_name_str[1] = 79u8;
__init[162].category_name_str[2] = 72u8;
__init[162].category_name_str[3] = 79u8;
__init[162].category_name_str[4] = 83u8;
__init[162].category_name_str[5] = 84u8;
__init[162].category_name_str[6] = 69u8;
__init[162].category_name_str[7] = 68u8;
__init[162].category_name_str[8] = 95u8;
__init[162].category_name_str[9] = 66u8;
__init[162].category_name_str[10] = 83u8;
__init[162].category_name_str[11] = 83u8;
__init[163].category_name_str[0] = 84u8;
__init[163].category_name_str[1] = 69u8;
__init[163].category_name_str[2] = 76u8;
__init[163].category_name_str[3] = 69u8;
__init[163].category_name_str[4] = 77u8;
__init[163].category_name_str[5] = 69u8;
__init[163].category_name_str[6] = 84u8;
__init[163].category_name_str[7] = 82u8;
__init[163].category_name_str[8] = 89u8;
__init[163].category_name_str[9] = 95u8;
__init[163].category_name_str[10] = 65u8;
__init[163].category_name_str[11] = 71u8;
__init[163].category_name_str[12] = 69u8;
__init[163].category_name_str[13] = 78u8;
__init[163].category_name_str[14] = 84u8;
__init[164].category_name_str[0] = 68u8;
__init[164].category_name_str[1] = 121u8;
__init[164].category_name_str[2] = 110u8;
__init[164].category_name_str[3] = 97u8;
__init[164].category_name_str[4] = 109u8;
__init[164].category_name_str[5] = 105u8;
__init[164].category_name_str[6] = 99u8;
__init[164].category_name_str[7] = 32u8;
__init[164].category_name_str[8] = 82u8;
__init[164].category_name_str[9] = 70u8;
__init[164].category_name_str[10] = 32u8;
__init[164].category_name_str[11] = 80u8;
__init[164].category_name_str[12] = 97u8;
__init[164].category_name_str[13] = 116u8;
__init[164].category_name_str[14] = 104u8;
__init[164].category_name_str[15] = 32u8;
__init[164].category_name_str[16] = 83u8;
__init[164].category_name_str[17] = 119u8;
__init[164].category_name_str[18] = 105u8;
__init[164].category_name_str[19] = 116u8;
__init[164].category_name_str[20] = 99u8;
__init[164].category_name_str[21] = 104u8;
__init[165].category_name_str[0] = 77u8;
__init[165].category_name_str[1] = 71u8;
__init[165].category_name_str[2] = 77u8;
__init[165].category_name_str[3] = 84u8;
__init[165].category_name_str[4] = 95u8;
__init[165].category_name_str[5] = 82u8;
__init[165].category_name_str[6] = 88u8;
__init[165].category_name_str[7] = 95u8;
__init[165].category_name_str[8] = 83u8;
__init[165].category_name_str[9] = 82u8;
__init[165].category_name_str[10] = 78u8;
__init[165].category_name_str[11] = 71u8;
__init[166].category_name_str[0] = 65u8;
__init[166].category_name_str[1] = 78u8;
__init[166].category_name_str[2] = 89u8;
__init } };
    pub static mut qdf_va_md_initialized: bool = false;
    pub static mut qdf_va_md_list: qdf_list_s = unsafe { core::mem::zeroed() };
    pub static mut qdf_va_md_list_lock: qdf_spinlock = unsafe { core::mem::zeroed() };
    pub static mut qdf_va_md_notif_blk: notifier_block = unsafe { { let mut __init: notifier_block = core::mem::zeroed();
__init.notifier_call = Some(qdf_va_md_notif_handler);
__init.priority = (((2147483647 as u32)) as i32);
__init } };
}
use __globals::qdf_pidx;
use __globals::qdf_log_dump_at_kernel_enable;
use __globals::__param_str_qdf_log_dump_at_kernel_enable;
use __globals::__param_qdf_log_dump_at_kernel_enable;
use __globals::qdf_log_flush_timer_period;
use __globals::__param_str_qdf_log_flush_timer_period;
use __globals::__param_qdf_log_flush_timer_period;
pub use __globals::qdf_log_timestamp_type;
use __globals::qdf_state_info_table;
pub use __globals::print_ctrl_obj;
pub use __globals::g_qdf_category_name;
use __globals::qdf_va_md_initialized;
use __globals::qdf_va_md_list;
use __globals::qdf_va_md_list_lock;
use __globals::qdf_va_md_notif_blk;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_snprintf: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_snprintf ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_trace_msg: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_trace_msg ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_vtrace_msg: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_vtrace_msg ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_trace_hex_dump: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_trace_hex_dump ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_trace_hex_ascii_dump: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_trace_hex_ascii_dump ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_register_debugcb_init: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_register_debugcb_init ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_register_debug_callback: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_register_debug_callback ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_state_info_dump_all: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_state_info_dump_all ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_g_qdf_category_name: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad g_qdf_category_name ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_trace_display: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_trace_display ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_trace_msg_cmn: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_trace_msg_cmn ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_print_setup: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_print_setup ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_print_ctrl_cleanup: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_print_ctrl_cleanup ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_print_ctrl_register: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_print_ctrl_register ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_print_set_category_verbose: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_print_set_category_verbose ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_log_dump_at_kernel_level: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_log_dump_at_kernel_level ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_print_get_category_verbose: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_print_get_category_verbose ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_print_is_category_enabled: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_print_is_category_enabled ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_print_is_verbose_enabled: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_print_is_verbose_enabled ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_QDF_PRINT_INFO: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad QDF_PRINT_INFO ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_logging_set_flush_timer: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_logging_set_flush_timer ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_logging_flush_logs: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_logging_flush_logs ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_sprint_symbol: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_sprint_symbol ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_set_pidx: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_set_pidx ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_get_pidx: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_get_pidx ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_minidump_init: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_minidump_init ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_minidump_deinit: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_minidump_deinit ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_minidump_log: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_minidump_log ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_minidump_remove: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_minidump_remove ; .previous");

// source line 141
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_snprintf(mut str_buffer: *mut u8, mut size: u32, mut str_format: *mut u8, mut __kforge_va: ...) -> i32 {
    let mut args: __va_list = core::mem::zeroed::<__va_list>();
    let mut i: i32 = 0 as i32;
    { let __dst = ((&raw mut (args))) as *mut u8; let __sz = core::mem::size_of::<__va_list>(); if core::mem::size_of_val(&__kforge_va) == __sz { core::ptr::copy_nonoverlapping((&raw const __kforge_va) as *const u8, __dst, __sz); } else { let __src = *((&raw const __kforge_va) as *const *const u8); core::ptr::copy_nonoverlapping(__src, __dst, __sz); } };
    i = vsnprintf(str_buffer, ((size) as u64), ((str_format) as *const u8), args);
    ();
    return i;
}

// source line 156
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_trace_msg(mut module: u32, mut level: u32, mut str_format: *const u8, mut __kforge_va: ...) {
    let mut val: __va_list = core::mem::zeroed::<__va_list>();
    { let __dst = ((&raw mut (val))) as *mut u8; let __sz = core::mem::size_of::<__va_list>(); if core::mem::size_of_val(&__kforge_va) == __sz { core::ptr::copy_nonoverlapping((&raw const __kforge_va) as *const u8, __dst, __sz); } else { let __src = *((&raw const __kforge_va) as *const *const u8); core::ptr::copy_nonoverlapping(__src, __dst, __sz); } };
    qdf_trace_msg_cmn(((qdf_pidx) as u32), module, level, str_format, val);
    ();
}

// source line 167
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_vtrace_msg(mut module: u32, mut level: u32, mut str_format: *const u8, mut val: __va_list) {
    qdf_trace_msg_cmn(((qdf_pidx) as u32), module, level, str_format, val);
}

// source line 178
unsafe extern "C" fn __qdf_trace_hex_dump(mut module: u32, mut level: u32, mut data: *mut core::ffi::c_void, mut buf_len: i32, mut print_ascii: bool) {
    let mut ptr: *const u8 = ((data) as *const u8);
    let mut i: i32 = (0 as i32);
    if (!(qdf_print_is_verbose_enabled(((qdf_pidx) as u32), module, level))) {
        return;
    }
    '__kf_loop_1: while ((buf_len) > ((0 as i32))) {
        let mut linebuf: [u8; 199] = { let mut __init: [u8; 199] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        let mut linelen: i32 = { let mut __UNIQUE_ID_x__1171: i32 = buf_len;
let mut __UNIQUE_ID_y__1172: i32 = (16 as i32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__1171) < (__UNIQUE_ID_y__1172)) { __UNIQUE_ID_x__1171 } else { __UNIQUE_ID_y__1172 }) };
        { let __old = buf_len; let __nv = __old.wrapping_sub((16 as i32)); buf_len = __nv; __nv };
        hex_dump_to_buffer(((ptr) as *const core::ffi::c_void), ((linelen) as u64), (16 as i32), (1 as i32), (((&raw mut (linebuf))) as *mut u8), (199u64), print_ascii);
        qdf_trace_msg(module, level, ((b"%.8x: %s\0".as_ptr()) as *const u8), i, (((&raw mut (linebuf))) as *mut u8));
        { let __old = ptr; let __nv = __old.wrapping_offset(((16 as i32)) as isize); ptr = __nv; __nv };
        { let __old = i; let __nv = __old.wrapping_add((16 as i32)); i = __nv; __nv };
    }
}

// source line 202
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_trace_hex_dump(mut module: u32, mut level: u32, mut data: *mut core::ffi::c_void, mut buf_len: i32) {
    __qdf_trace_hex_dump(module, level, data, buf_len, ((0 as i32)) != 0);
}

// source line 210
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_trace_hex_ascii_dump(mut module: u32, mut level: u32, mut data: *mut core::ffi::c_void, mut buf_len: i32) {
    __qdf_trace_hex_dump(module, level, data, buf_len, ((1 as i32)) != 0);
}

// source line 507
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_register_debugcb_init() {
    let mut i: u8 = 0 as u8;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((167 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (qdf_state_info_table))) as *mut Option<unsafe extern "C" fn(*mut *mut u8, *mut u16)>)).wrapping_offset((i) as isize)) = (Option::<unsafe extern "C" fn(*mut *mut u8, *mut u16)>::None);
        }
    }
}

// source line 516
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_register_debug_callback(mut module_id: u32, mut qdf_state_infocb: Option<unsafe extern "C" fn(*mut *mut u8, *mut u16)>) {
    (*((((&raw mut (qdf_state_info_table))) as *mut Option<unsafe extern "C" fn(*mut *mut u8, *mut u16)>)).wrapping_offset((module_id) as isize)) = qdf_state_infocb;
}

// source line 523
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_state_info_dump_all(mut buf: *mut u8, mut size: u16, mut driver_dump_size: *mut u16) -> u32 {
    let mut module: u8 = 0 as u8;
    let mut ret: u8 = (0 as u8);
    let mut buf_len: u16 = size;
    let mut buf_ptr: *mut u8 = buf;
    {
        module = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = module; let __nv = (__old).wrapping_add(1); module = __nv; __old }; }
            if !(((((module) as i32)) < ((167 as i32)))) { break '__kf_loop_1; }
            if ((*((((&raw mut (qdf_state_info_table))) as *mut Option<unsafe extern "C" fn(*mut *mut u8, *mut u16)>)).wrapping_offset((module) as isize))).is_some() {
                (((*((((&raw mut (qdf_state_info_table))) as *mut Option<unsafe extern "C" fn(*mut *mut u8, *mut u16)>)).wrapping_offset((module) as isize))).unwrap_unchecked())((((&raw mut (buf_ptr))) as *mut *mut u8), (((&raw mut (buf_len))) as *mut u16));
                if (!((buf_len) != 0)) {
                    ret = (((2 as i32)) as u8);
                    break '__kf_loop_1;
                }
            }
        }
    }
    (*(driver_dump_size)) = ((((((size) as i32)).wrapping_sub(((buf_len) as i32)))) as u16);
    return ((ret) as u32);
}

// source line 547
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_get_diag_tx_status(mut tx_status: u32) -> u32 {
    match ((tx_status) as i128) {
        3 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        1 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
    }
    return (((1 as i32)) as u32);
}

// source line 3409
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_trace_display() {
    let mut module_id: u32 = 0 as u32;
    { {
}
_printk(((b"\x013     1)FATAL  2)ERROR  3)WARN  4)INFO  5)INFO_H  6)INFO_M  7)INFO_L 8)DEBUG\n\0".as_ptr()) as *const u8)) };
    {
        module_id = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = module_id; let __nv = (__old).wrapping_add(1); module_id = __nv; __nv }; }
            if !(((module_id) < ((((167 as i32)) as u32)))) { break '__kf_loop_1; }
            { {
}
_printk(((b"\x013%2d)%s    %s        %s       %s       %s        %s         %s         %s        %s\n\0".as_ptr()) as *const u8), ((module_id) as i32), (((&raw mut ((*((((&raw mut (g_qdf_category_name))) as *mut category_name_info)).wrapping_offset((module_id) as isize))).category_name_str)) as *mut u8), (if (((qdf_print_is_verbose_enabled(((qdf_pidx) as u32), module_id, (((1 as i32)) as u32))) as i32)) != 0 { ((b"X\0".as_ptr()) as *mut u8) } else { ((b" \0".as_ptr()) as *mut u8) }), (if (((qdf_print_is_verbose_enabled(((qdf_pidx) as u32), module_id, (((2 as i32)) as u32))) as i32)) != 0 { ((b"X\0".as_ptr()) as *mut u8) } else { ((b" \0".as_ptr()) as *mut u8) }), (if (((qdf_print_is_verbose_enabled(((qdf_pidx) as u32), module_id, (((3 as i32)) as u32))) as i32)) != 0 { ((b"X\0".as_ptr()) as *mut u8) } else { ((b" \0".as_ptr()) as *mut u8) }), (if (((qdf_print_is_verbose_enabled(((qdf_pidx) as u32), module_id, (((4 as i32)) as u32))) as i32)) != 0 { ((b"X\0".as_ptr()) as *mut u8) } else { ((b" \0".as_ptr()) as *mut u8) }), (if (((qdf_print_is_verbose_enabled(((qdf_pidx) as u32), module_id, (((5 as i32)) as u32))) as i32)) != 0 { ((b"X\0".as_ptr()) as *mut u8) } else { ((b" \0".as_ptr()) as *mut u8) }), (if (((qdf_print_is_verbose_enabled(((qdf_pidx) as u32), module_id, (((6 as i32)) as u32))) as i32)) != 0 { ((b"X\0".as_ptr()) as *mut u8) } else { ((b" \0".as_ptr()) as *mut u8) }), (if (((qdf_print_is_verbose_enabled(((qdf_pidx) as u32), module_id, (((7 as i32)) as u32))) as i32)) != 0 { ((b"X\0".as_ptr()) as *mut u8) } else { ((b" \0".as_ptr()) as *mut u8) }), (if (((qdf_print_is_verbose_enabled(((qdf_pidx) as u32), module_id, (((8 as i32)) as u32))) as i32)) != 0 { ((b"X\0".as_ptr()) as *mut u8) } else { ((b" \0".as_ptr()) as *mut u8) })) };
        }
    }
}

// source line 3517
unsafe extern "C" fn qdf_trace_wlan_modname() -> *const u8 {
    return ((b"wcn7750\0".as_ptr()) as *const u8);
}

// source line 3528
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_trace_msg_cmn(mut idx: u32, mut category: u32, mut verbose: u32, mut str_format: *const u8, mut val: __va_list) {
    let mut str_buffer: [u8; 512] = core::mem::zeroed::<[u8; 512]>();
    let mut n: i32 = 0 as i32;
    if ((((idx) < ((0 as u32)))) || (((idx) >= ((((32 as i32)) as u32))))) {
        { {
}
_printk(((b"\x016%s: Invalid index - %d\n\0".as_ptr()) as *const u8), ((b"qdf_trace_msg_cmn\0".as_ptr()) as *const u8), idx) };
        return;
    }
    if (!(((*((((&raw mut (print_ctrl_obj))) as *mut qdf_print_ctrl)).wrapping_offset((idx) as isize))).in_use)) {
        { {
}
_printk(((b"\x016%s: Invalid print control object\n\0".as_ptr()) as *const u8), ((b"qdf_trace_msg_cmn\0".as_ptr()) as *const u8)) };
        return;
    }
    if ((((category) < ((0 as u32)))) || (((category) >= ((((167 as i32)) as u32))))) {
        vscnprintf((((&raw mut (str_buffer))) as *mut u8), (((512 as i32)) as u64), str_format, val);
        { {
}
_printk(((b"\x016%s: Invalid category: %d, log: %s\n\0".as_ptr()) as *const u8), ((b"qdf_trace_msg_cmn\0".as_ptr()) as *const u8), category, (((&raw mut (str_buffer))) as *mut u8)) };
        return;
    }
    if ((((verbose) < ((0 as u32)))) || (((verbose) >= ((((11 as i32)) as u32))))) {
        vscnprintf((((&raw mut (str_buffer))) as *mut u8), (((512 as i32)) as u64), str_format, val);
        { {
}
_printk(((b"\x016%s: Invalid verbose level %d, log: %s\n\0".as_ptr()) as *const u8), ((b"qdf_trace_msg_cmn\0".as_ptr()) as *const u8), verbose, (((&raw mut (str_buffer))) as *mut u8)) };
        return;
    }
    if (((((((*((((&raw mut ((*((((&raw mut (print_ctrl_obj))) as *mut qdf_print_ctrl)).wrapping_offset((idx) as isize))).cat_info)) as *mut category_info)).wrapping_offset((category) as isize))).category_verbose_mask) as i32)) & ((((1 as i32)) << ((verbose) as u32))))) != 0 {
        static mut VERBOSE_STR: [*const u8; 11] = unsafe { { let mut __init: [*const u8; 11] = core::mem::zeroed();
__init[0] = ((b"\0".as_ptr()) as *const u8);
__init[1] = ((b"F\0".as_ptr()) as *const u8);
__init[2] = ((b"E\0".as_ptr()) as *const u8);
__init[3] = ((b"W\0".as_ptr()) as *const u8);
__init[4] = ((b"I\0".as_ptr()) as *const u8);
__init[5] = ((b"IH\0".as_ptr()) as *const u8);
__init[6] = ((b"IM\0".as_ptr()) as *const u8);
__init[7] = ((b"IL\0".as_ptr()) as *const u8);
__init[8] = ((b"D\0".as_ptr()) as *const u8);
__init[9] = ((b"T\0".as_ptr()) as *const u8);
__init[10] = ((b"\0".as_ptr()) as *const u8);
__init } };
        n = scnprintf((((&raw mut (str_buffer))) as *mut u8), (((512 as i32)) as u64), ((b"%s: [%d:%s:%s] \0".as_ptr()) as *const u8), qdf_trace_wlan_modname(), (if (((((preempt_count()) as u64)) & ((4278255360 as u64)))) != 0 { (0 as i32) } else { (*(get_current())).pid }), (*((((&raw mut (VERBOSE_STR))) as *const *const u8)).wrapping_offset((verbose) as isize)), (((&raw mut ((*((((&raw mut (g_qdf_category_name))) as *mut category_name_info)).wrapping_offset((category) as isize))).category_name_str)) as *mut u8));
        vscnprintf(((((&raw mut (str_buffer))) as *mut u8)).wrapping_offset((n) as isize), (((((512 as i32)).wrapping_sub(n))) as u64), str_format, val);
        wlan_log_to_user(verbose, (((&raw mut (str_buffer))) as *mut u8), ((strlen((((((&raw mut (str_buffer))) as *mut u8)) as *const u8))) as i32));
        if core::hint::unlikely(qdf_log_dump_at_kernel_enable) {
        }
    }
}

// source line 3605
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_print_setup() -> u32 {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((32 as i32)))) { break '__kf_loop_1; }
            if (qdf_print_ctrl_cleanup(((i) as u32))) != 0 {
                return (((16 as i32)) as u32);
            }
        }
    }
    return (0 as u32);
}

// source line 3618
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_print_ctrl_cleanup(mut idx: u32) -> u32 {
    let mut i: i32 = (0 as i32);
    if ((((idx) < ((0 as u32)))) || (((idx) >= ((((32 as i32)) as u32))))) {
        { {
}
_printk(((b"\x016%s: Invalid index - %d\n\0".as_ptr()) as *const u8), ((b"qdf_print_ctrl_cleanup\0".as_ptr()) as *const u8), idx) };
        return (((16 as i32)) as u32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((167 as i32)))) { break '__kf_loop_1; }
            ((*((((&raw mut ((*((((&raw mut (print_ctrl_obj))) as *mut qdf_print_ctrl)).wrapping_offset((idx) as isize))).cat_info)) as *mut category_info)).wrapping_offset((i) as isize))).category_verbose_mask = (0 as u16);
        }
    }
    ((*((((&raw mut (print_ctrl_obj))) as *mut qdf_print_ctrl)).wrapping_offset((idx) as isize))).custom_print = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *const u8, __va_list)>::None);
    ((*((((&raw mut (print_ctrl_obj))) as *mut qdf_print_ctrl)).wrapping_offset((idx) as isize))).custom_ctxt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    qdf_print_clean_node_flag(idx);
    ((*((((&raw mut (print_ctrl_obj))) as *mut qdf_print_ctrl)).wrapping_offset((idx) as isize))).in_use = ((0 as i32)) != 0;
    return (0 as u32);
}

// source line 3644
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_print_ctrl_register(mut cinfo: *const category_info, mut custom_print_handler: *mut core::ffi::c_void, mut custom_ctx: *mut core::ffi::c_void, mut pctrl_name: *const u8) -> i32 {
    let mut idx: i32 = ((1 as i32)).wrapping_neg();
    let mut i: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((32 as i32)))) { break '__kf_loop_1; }
            if (!(((*((((&raw mut (print_ctrl_obj))) as *mut qdf_print_ctrl)).wrapping_offset((i) as isize))).in_use)) {
                idx = i;
                break '__kf_loop_1;
            }
        }
    }
    if ((idx) == (((1 as i32)).wrapping_neg())) {
        { {
}
_printk(((b"\x016%s: Allocation failed! No print control object free\n\0".as_ptr()) as *const u8), ((b"qdf_print_ctrl_register\0".as_ptr()) as *const u8)) };
        return idx;
    }
    ((*((((&raw mut (print_ctrl_obj))) as *mut qdf_print_ctrl)).wrapping_offset((idx) as isize))).in_use = ((1 as i32)) != 0;
    if !(pctrl_name).is_null() {
        qdf_str_lcopy((((&raw mut ((*((((&raw mut (print_ctrl_obj))) as *mut qdf_print_ctrl)).wrapping_offset((idx) as isize))).name)) as *mut u8), pctrl_name, (((32u64)) as u32));
    }
    if !(custom_print_handler).is_null() {
        ((*((((&raw mut (print_ctrl_obj))) as *mut qdf_print_ctrl)).wrapping_offset((idx) as isize))).custom_print = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut core::ffi::c_void, *const u8, __va_list)>>((custom_print_handler) as *const ());
    }
    if !(custom_ctx).is_null() {
        ((*((((&raw mut (print_ctrl_obj))) as *mut qdf_print_ctrl)).wrapping_offset((idx) as isize))).custom_ctxt = custom_ctx;
    }
    if !(cinfo).is_null() {
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((167 as i32)))) { break '__kf_loop_2; }
                if ((((((*(cinfo).wrapping_offset((i) as isize))).category_verbose_mask) as i32)) == ((10 as i32))) {
                    ((*((((&raw mut ((*((((&raw mut (print_ctrl_obj))) as *mut qdf_print_ctrl)).wrapping_offset((idx) as isize))).cat_info)) as *mut category_info)).wrapping_offset((i) as isize))).category_verbose_mask = (((65535 as i32)) as u16);
                } else {
                    if ((((((((*(cinfo).wrapping_offset((i) as isize))).category_verbose_mask) as i32)) == ((0 as i32)))) || (((((((*(cinfo).wrapping_offset((i) as isize))).category_verbose_mask) as i32)) == ((1 as i32))))) {
                        ((*((((&raw mut ((*((((&raw mut (print_ctrl_obj))) as *mut qdf_print_ctrl)).wrapping_offset((idx) as isize))).cat_info)) as *mut category_info)).wrapping_offset((i) as isize))).category_verbose_mask = (0 as u16);
                    } else {
                        ((*((((&raw mut ((*((((&raw mut (print_ctrl_obj))) as *mut qdf_print_ctrl)).wrapping_offset((idx) as isize))).cat_info)) as *mut category_info)).wrapping_offset((i) as isize))).category_verbose_mask = ((*(cinfo).wrapping_offset((i) as isize))).category_verbose_mask;
                    }
                }
            }
        }
    }
    return idx;
}

// source line 4086
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_print_set_category_verbose(mut idx: u32, mut category: u32, mut verbose: u32, mut is_set: bool) -> u32 {
    if ((((idx) < ((0 as u32)))) || (((idx) >= ((((32 as i32)) as u32))))) {
        { {
}
_printk(((b"\x013%s: Invalid index - %d\n\0".as_ptr()) as *const u8), ((b"qdf_print_set_category_verbose\0".as_ptr()) as *const u8), idx) };
        return (((16 as i32)) as u32);
    }
    if (!(((*((((&raw mut (print_ctrl_obj))) as *mut qdf_print_ctrl)).wrapping_offset((idx) as isize))).in_use)) {
        { {
}
_printk(((b"\x013%s: Invalid print control object\n\0".as_ptr()) as *const u8), ((b"qdf_print_set_category_verbose\0".as_ptr()) as *const u8)) };
        return (((16 as i32)) as u32);
    }
    if ((((category) < ((0 as u32)))) || (((category) >= ((((167 as i32)) as u32))))) {
        { {
}
_printk(((b"\x013%s: Invalid category: %d\n\0".as_ptr()) as *const u8), ((b"qdf_print_set_category_verbose\0".as_ptr()) as *const u8), category) };
        return (((16 as i32)) as u32);
    }
    if ((((verbose) < ((0 as u32)))) || (((verbose) >= ((((11 as i32)) as u32))))) {
        { {
}
_printk(((b"\x013%s: Invalid verbose level %d\n\0".as_ptr()) as *const u8), ((b"qdf_print_set_category_verbose\0".as_ptr()) as *const u8), verbose) };
        return (((16 as i32)) as u32);
    }
    if ((verbose) == ((((10 as i32)) as u32))) {
        ((*((((&raw mut ((*((((&raw mut (print_ctrl_obj))) as *mut qdf_print_ctrl)).wrapping_offset((idx) as isize))).cat_info)) as *mut category_info)).wrapping_offset((category) as isize))).category_verbose_mask = (((65535 as i32)) as u16);
        return (0 as u32);
    }
    if ((verbose) == ((0 as u32))) {
        ((*((((&raw mut ((*((((&raw mut (print_ctrl_obj))) as *mut qdf_print_ctrl)).wrapping_offset((idx) as isize))).cat_info)) as *mut category_info)).wrapping_offset((category) as isize))).category_verbose_mask = (0 as u16);
        return (0 as u32);
    }
    if (!(is_set)) {
        if (((((((*((((&raw mut ((*((((&raw mut (print_ctrl_obj))) as *mut qdf_print_ctrl)).wrapping_offset((idx) as isize))).cat_info)) as *mut category_info)).wrapping_offset((category) as isize))).category_verbose_mask) as i32)) & ((((1 as i32)) << ((verbose) as u32))))) != 0 {
            { let __lp = ((&raw mut ((*((((&raw mut ((*((((&raw mut (print_ctrl_obj))) as *mut qdf_print_ctrl)).wrapping_offset((idx) as isize))).cat_info)) as *mut category_info)).wrapping_offset((category) as isize))).category_verbose_mask)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((verbose) as u32))))) as u16))); *__lp = __nv; __nv };
        }
    } else {
        { let __lp = ((&raw mut ((*((((&raw mut ((*((((&raw mut (print_ctrl_obj))) as *mut qdf_print_ctrl)).wrapping_offset((idx) as isize))).cat_info)) as *mut category_info)).wrapping_offset((category) as isize))).category_verbose_mask)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((verbose) as u32))) as u16))); *__lp = __nv; __nv };
    }
    (0 as i32);
    return (0 as u32);
}

// source line 4149
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_log_dump_at_kernel_level(mut enable: bool) {
    if ((((qdf_log_dump_at_kernel_enable) as i32)) == (((enable) as i32))) {
        qdf_trace_msg((((56 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: qdf_log_dump_at_kernel_enable is already %d\n\0".as_ptr()) as *const u8), ((b"qdf_log_dump_at_kernel_level\0".as_ptr()) as *const u8), ((enable) as i32));
    }
    qdf_log_dump_at_kernel_enable = enable;
}

// source line 4161
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_print_get_category_verbose(mut idx: u32, mut category: u32) -> u32 {
    if ((((idx) < ((0 as u32)))) || (((idx) >= ((((32 as i32)) as u32))))) {
        { {
}
_printk(((b"\x016%s: Invalid index - %d\n\0".as_ptr()) as *const u8), ((b"qdf_print_get_category_verbose\0".as_ptr()) as *const u8), idx) };
        return (0 as u32);
    }
    if (!(((*((((&raw mut (print_ctrl_obj))) as *mut qdf_print_ctrl)).wrapping_offset((idx) as isize))).in_use)) {
        { {
}
_printk(((b"\x016%s: Invalid print control object\n\0".as_ptr()) as *const u8), ((b"qdf_print_get_category_verbose\0".as_ptr()) as *const u8)) };
        return (0 as u32);
    }
    if ((((category) < ((0 as u32)))) || (((category) >= ((((167 as i32)) as u32))))) {
        { {
}
_printk(((b"\x016%s: Invalid category: %d\n\0".as_ptr()) as *const u8), ((b"qdf_print_get_category_verbose\0".as_ptr()) as *const u8), category) };
        return (0 as u32);
    }
    return ((((*((((&raw mut ((*((((&raw mut (print_ctrl_obj))) as *mut qdf_print_ctrl)).wrapping_offset((idx) as isize))).cat_info)) as *mut category_info)).wrapping_offset((category) as isize))).category_verbose_mask) as u32);
}

// source line 4187
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_print_is_category_enabled(mut idx: u32, mut category: u32) -> bool {
    let mut verbose_mask: u32 = qdf_print_get_category_verbose(idx, category);
    if ((verbose_mask) == ((0 as u32))) {
        return ((0 as i32)) != 0;
    } else {
        return ((1 as i32)) != 0;
    }
    false
}

// source line 4201
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_print_is_verbose_enabled(mut idx: u32, mut category: u32, mut verbose: u32) -> bool {
    let mut verbose_enabled: bool = ((0 as i32)) != 0;
    if ((((idx) < ((0 as u32)))) || (((idx) >= ((((32 as i32)) as u32))))) {
        { {
}
_printk(((b"\x016%s: Invalid index - %d\n\0".as_ptr()) as *const u8), ((b"qdf_print_is_verbose_enabled\0".as_ptr()) as *const u8), idx) };
        return verbose_enabled;
    }
    if (!(((*((((&raw mut (print_ctrl_obj))) as *mut qdf_print_ctrl)).wrapping_offset((idx) as isize))).in_use)) {
        { {
}
_printk(((b"\x016%s: Invalid print control object\n\0".as_ptr()) as *const u8), ((b"qdf_print_is_verbose_enabled\0".as_ptr()) as *const u8)) };
        return verbose_enabled;
    }
    if ((((category) < ((0 as u32)))) || (((category) >= ((((167 as i32)) as u32))))) {
        { {
}
_printk(((b"\x016%s: Invalid category: %d\n\0".as_ptr()) as *const u8), ((b"qdf_print_is_verbose_enabled\0".as_ptr()) as *const u8), category) };
        return verbose_enabled;
    }
    if ((((verbose) == ((0 as u32)))) || (((verbose) >= ((((11 as i32)) as u32))))) {
        verbose_enabled = ((0 as i32)) != 0;
    } else {
        if ((verbose) == ((((10 as i32)) as u32))) {
            if ((((((*((((&raw mut ((*((((&raw mut (print_ctrl_obj))) as *mut qdf_print_ctrl)).wrapping_offset((idx) as isize))).cat_info)) as *mut category_info)).wrapping_offset((category) as isize))).category_verbose_mask) as i32)) == ((65535 as i32))) {
                verbose_enabled = ((1 as i32)) != 0;
            }
        } else {
            verbose_enabled = ((if (((((((*((((&raw mut ((*((((&raw mut (print_ctrl_obj))) as *mut qdf_print_ctrl)).wrapping_offset((idx) as isize))).cat_info)) as *mut category_info)).wrapping_offset((category) as isize))).category_verbose_mask) as i32)) & ((((1 as i32)) << ((verbose) as u32))))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
        }
    }
    return verbose_enabled;
}

// source line 4303
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_print_clean_node_flag(mut idx: u32) {
    return;
}

// source line 4310
#[unsafe(no_mangle)]
pub unsafe extern "C" fn QDF_PRINT_INFO(mut idx: u32, mut module: u32, mut level: u32, mut str_format: *mut u8, mut __kforge_va: ...) {
    let mut args: __va_list = core::mem::zeroed::<__va_list>();
    { let __dst = ((&raw mut (args))) as *mut u8; let __sz = core::mem::size_of::<__va_list>(); if core::mem::size_of_val(&__kforge_va) == __sz { core::ptr::copy_nonoverlapping((&raw const __kforge_va) as *const u8, __dst, __sz); } else { let __src = *((&raw const __kforge_va) as *const *const u8); core::ptr::copy_nonoverlapping(__src, __dst, __sz); } };
    qdf_vprint(((str_format) as *const u8), args);
    ();
}

// source line 4328
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_logging_init() {
    wlan_logging_sock_init_svc();
    nl_srv_init((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (2 as i32));
    wlan_logging_notifier_init(qdf_log_dump_at_kernel_enable);
    wlan_logging_set_flush_timer(qdf_log_flush_timer_period);
}

// source line 4336
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_logging_exit() {
    wlan_logging_notifier_deinit(qdf_log_dump_at_kernel_enable);
    nl_srv_exit();
    wlan_logging_sock_deinit_svc();
}

// source line 4343
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_logging_set_flush_timer(mut milliseconds: u32) -> i32 {
    if ((wlan_logging_set_flush_timer(milliseconds)) == ((0 as i32))) {
        return (0 as i32);
    } else {
        return (16 as i32);
    }
    0 as i32
}

// source line 4351
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_logging_flush_logs() {
    wlan_flush_host_logs_for_fatal();
}

// source line 4381
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_sprint_symbol(mut buffer: *mut u8, mut addr: *mut core::ffi::c_void) -> i32 {
    return sprint_symbol(buffer, ((addr) as u64));
}

// source line 4397
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_set_pidx(mut pidx: i32) {
    qdf_pidx = pidx;
}

// source line 4403
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_get_pidx() -> i32 {
    return qdf_pidx;
}

// source line 4430
unsafe extern "C" fn qdf_va_md_notif_handler(mut this: *mut notifier_block, mut event: u64, mut ptr: *mut core::ffi::c_void) -> i32 {
    let mut entry: *mut qdf_va_md_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_va_md_entry);
    let mut next: *mut qdf_va_md_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_va_md_entry);
    qdf_spin_lock_irqsave((((&raw mut (qdf_va_md_list_lock))) as *mut qdf_spinlock), ((b"qdf_va_md_notif_handler\0".as_ptr()) as *const u8));
    {
        { { let __v: *mut qdf_va_md_entry = { {
}
((((((((*((((&raw mut (*((((&raw mut (qdf_va_md_list))) as *mut qdf_list_s))).anchor)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qdf_va_md_entry) }; entry = __v; __v }; { let __v: *mut qdf_va_md_entry = { {
}
(((((((((*(entry)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qdf_va_md_entry) }; next = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut qdf_va_md_entry = next; entry = __v; __v }; { let __v: *mut qdf_va_md_entry = { {
}
(((((((((*(next)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qdf_va_md_entry) }; next = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*((((&raw mut (qdf_va_md_list))) as *mut qdf_list_s))).anchor)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            qcom_va_md_add_region((((&raw mut (*(entry)).data)) as *mut va_md_entry));
        }
    }
    qdf_spin_unlock_irqrestore((((&raw mut (qdf_va_md_list_lock))) as *mut qdf_spinlock));
    return (1 as i32);
}

// source line 4450
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_minidump_init() {
    let mut ret: i32 = 0 as i32;
    if qdf_va_md_initialized {
        return;
    }
    qdf_spinlock_create((((&raw mut (qdf_va_md_list_lock))) as *mut qdf_spinlock), ((b"__qdf_minidump_init\0".as_ptr()) as *const u8), (4457 as i32));
    qdf_list_create((((&raw mut (qdf_va_md_list))) as *mut qdf_list_s), (((128 as i32)) as u32));
    ret = qcom_va_md_register(qdf_trace_wlan_modname(), (((&raw mut (qdf_va_md_notif_blk))) as *mut notifier_block));
    qdf_va_md_initialized = (!((ret) != 0));
}

// source line 4466
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_minidump_deinit() {
    let mut entry: *mut qdf_va_md_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_va_md_entry);
    let mut next: *mut qdf_va_md_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_va_md_entry);
    if (!(qdf_va_md_initialized)) {
        return;
    }
    qdf_va_md_initialized = ((0 as i32)) != 0;
    qcom_va_md_unregister(qdf_trace_wlan_modname(), (((&raw mut (qdf_va_md_notif_blk))) as *mut notifier_block));
    qdf_spin_lock_irqsave((((&raw mut (qdf_va_md_list_lock))) as *mut qdf_spinlock), ((b"__qdf_minidump_deinit\0".as_ptr()) as *const u8));
    {
        { { let __v: *mut qdf_va_md_entry = { {
}
((((((((*((((&raw mut (*((((&raw mut (qdf_va_md_list))) as *mut qdf_list_s))).anchor)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qdf_va_md_entry) }; entry = __v; __v }; { let __v: *mut qdf_va_md_entry = { {
}
(((((((((*(entry)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qdf_va_md_entry) }; next = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut qdf_va_md_entry = next; entry = __v; __v }; { let __v: *mut qdf_va_md_entry = { {
}
(((((((((*(next)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qdf_va_md_entry) }; next = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*((((&raw mut (qdf_va_md_list))) as *mut qdf_list_s))).anchor)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            qdf_list_remove_node((((&raw mut (qdf_va_md_list))) as *mut qdf_list_s), (((&raw mut (*(entry)).node)) as *mut list_head));
            __qdf_mem_free(((entry) as *mut core::ffi::c_void));
        }
    }
    qdf_list_destroy((((&raw mut (qdf_va_md_list))) as *mut qdf_list_s));
    qdf_spin_unlock_irqrestore((((&raw mut (qdf_va_md_list_lock))) as *mut qdf_spinlock));
    qdf_spinlock_destroy((((&raw mut (qdf_va_md_list_lock))) as *mut qdf_spinlock));
}

// source line 4490
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_minidump_log(mut start_addr: *mut core::ffi::c_void, mut size: u64, mut name: *const u8) {
    let mut entry: *mut qdf_va_md_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_va_md_entry);
    let mut status: u32 = 0 as u32;
    if (!(qdf_va_md_initialized)) {
        return;
    }
    entry = ((__qdf_mem_malloc((72u64), ((b"__qdf_minidump_log\0".as_ptr()) as *const u8), (((4498 as i32)) as u32))) as *mut qdf_va_md_entry);
    if (!(!(entry).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: malloc failed for %s: %pK, %zu\0".as_ptr()) as *const u8), ((b"__qdf_minidump_log\0".as_ptr()) as *const u8), name, start_addr, size);
        return;
    }
    qdf_str_lcopy((((&raw mut ((*(entry)).data).owner)) as *mut u8), name, (((32u64)) as u32));
    ((*(entry)).data).vaddr = ((start_addr) as u64);
    ((*(entry)).data).size = ((size) as u32);
    qdf_spin_lock_irqsave((((&raw mut (qdf_va_md_list_lock))) as *mut qdf_spinlock), ((b"__qdf_minidump_log\0".as_ptr()) as *const u8));
    status = qdf_list_insert_front((((&raw mut (qdf_va_md_list))) as *mut qdf_list_s), (((&raw mut (*(entry)).node)) as *mut list_head));
    qdf_spin_unlock_irqrestore((((&raw mut (qdf_va_md_list_lock))) as *mut qdf_spinlock));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to insert qdf va md entry, status %d\0".as_ptr()) as *const u8), ((b"__qdf_minidump_log\0".as_ptr()) as *const u8), status);
        __qdf_mem_free(((entry) as *mut core::ffi::c_void));
    }
}

// source line 4520
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_minidump_remove(mut addr: *mut core::ffi::c_void, mut size: u64, mut name: *const u8) {
    let mut entry: *mut qdf_va_md_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_va_md_entry);
    let mut next: *mut qdf_va_md_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_va_md_entry);
    if (!(qdf_va_md_initialized)) {
        return;
    }
    qdf_spin_lock_irqsave((((&raw mut (qdf_va_md_list_lock))) as *mut qdf_spinlock), ((b"__qdf_minidump_remove\0".as_ptr()) as *const u8));
    {
        { { let __v: *mut qdf_va_md_entry = { {
}
((((((((*((((&raw mut (*((((&raw mut (qdf_va_md_list))) as *mut qdf_list_s))).anchor)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qdf_va_md_entry) }; entry = __v; __v }; { let __v: *mut qdf_va_md_entry = { {
}
(((((((((*(entry)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qdf_va_md_entry) }; next = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut qdf_va_md_entry = next; entry = __v; __v }; { let __v: *mut qdf_va_md_entry = { {
}
(((((((((*(next)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qdf_va_md_entry) }; next = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*((((&raw mut (qdf_va_md_list))) as *mut qdf_list_s))).anchor)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((((((((*(entry)).data).vaddr) == (((addr) as u64)))) && (((((((*(entry)).data).size) as u64)) == (size))))) && ((!((qdf_str_cmp((((((&raw mut ((*(entry)).data).owner)) as *mut u8)) as *const u8), name)) != 0)))) {
                qdf_list_remove_node((((&raw mut (qdf_va_md_list))) as *mut qdf_list_s), (((&raw mut (*(entry)).node)) as *mut list_head));
                __qdf_mem_free(((entry) as *mut core::ffi::c_void));
                break '__kf_loop_1;
            }
        }
    }
    qdf_spin_unlock_irqrestore((((&raw mut (qdf_va_md_list_lock))) as *mut qdf_spinlock));
}

