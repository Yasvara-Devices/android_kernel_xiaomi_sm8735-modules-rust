// ===========================================================================
// LAYER 1: Module Core Logic — main
// Source: qcom/opensource/wlan/platform/cnss2/main.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_cnss2_t0_init_completion"]
    fn init_completion(x: *mut completion);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut plat_env: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    pub static mut cnss_allow_driver_loading: bool = false;
    pub static mut FW_FILES_QCA6174_FW_3_0: cnss_fw_files = unsafe { { let mut __init: cnss_fw_files = core::mem::zeroed();
__init.image_file[0] = 113u8;
__init.image_file[1] = 119u8;
__init.image_file[2] = 108u8;
__init.image_file[3] = 97u8;
__init.image_file[4] = 110u8;
__init.image_file[5] = 51u8;
__init.image_file[6] = 48u8;
__init.image_file[7] = 46u8;
__init.image_file[8] = 98u8;
__init.image_file[9] = 105u8;
__init.image_file[10] = 110u8;
__init.board_data[0] = 98u8;
__init.board_data[1] = 100u8;
__init.board_data[2] = 119u8;
__init.board_data[3] = 108u8;
__init.board_data[4] = 97u8;
__init.board_data[5] = 110u8;
__init.board_data[6] = 51u8;
__init.board_data[7] = 48u8;
__init.board_data[8] = 46u8;
__init.board_data[9] = 98u8;
__init.board_data[10] = 105u8;
__init.board_data[11] = 110u8;
__init.otp_data[0] = 111u8;
__init.otp_data[1] = 116u8;
__init.otp_data[2] = 112u8;
__init.otp_data[3] = 51u8;
__init.otp_data[4] = 48u8;
__init.otp_data[5] = 46u8;
__init.otp_data[6] = 98u8;
__init.otp_data[7] = 105u8;
__init.otp_data[8] = 110u8;
__init.utf_file[0] = 117u8;
__init.utf_file[1] = 116u8;
__init.utf_file[2] = 102u8;
__init.utf_file[3] = 51u8;
__init.utf_file[4] = 48u8;
__init.utf_file[5] = 46u8;
__init.utf_file[6] = 98u8;
__init.utf_file[7] = 105u8;
__init.utf_file[8] = 110u8;
__init.utf_board_data[0] = 117u8;
__init.utf_board_data[1] = 116u8;
__init.utf_board_data[2] = 102u8;
__init.utf_board_data[3] = 98u8;
__init.utf_board_data[4] = 100u8;
__init.utf_board_data[5] = 51u8;
__init.utf_board_data[6] = 48u8;
__init.utf_board_data[7] = 46u8;
__init.utf_board_data[8] = 98u8;
__init.utf_board_data[9] = 105u8;
__init.utf_board_data[10] = 110u8;
__init.epping_file[0] = 101u8;
__init.epping_file[1] = 112u8;
__init.epping_file[2] = 112u8;
__init.epping_file[3] = 105u8;
__init.epping_file[4] = 110u8;
__init.epping_file[5] = 103u8;
__init.epping_file[6] = 51u8;
__init.epping_file[7] = 48u8;
__init.epping_file[8] = 46u8;
__init.epping_file[9] = 98u8;
__init.epping_file[10] = 105u8;
__init.epping_file[11] = 110u8;
__init.evicted_data[0] = 101u8;
__init.evicted_data[1] = 118u8;
__init.evicted_data[2] = 105u8;
__init.evicted_data[3] = 99u8;
__init.evicted_data[4] = 116u8;
__init.evicted_data[5] = 101u8;
__init.evicted_data[6] = 100u8;
__init.evicted_data[7] = 51u8;
__init.evicted_data[8] = 48u8;
__init.evicted_data[9] = 46u8;
__init.evicted_data[10] = 98u8;
__init.evicted_data[11] = 105u8;
__init.evicted_data[12] = 110u8;
__init } };
    pub static mut FW_FILES_DEFAULT: cnss_fw_files = unsafe { { let mut __init: cnss_fw_files = core::mem::zeroed();
__init.image_file[0] = 113u8;
__init.image_file[1] = 119u8;
__init.image_file[2] = 108u8;
__init.image_file[3] = 97u8;
__init.image_file[4] = 110u8;
__init.image_file[5] = 46u8;
__init.image_file[6] = 98u8;
__init.image_file[7] = 105u8;
__init.image_file[8] = 110u8;
__init.board_data[0] = 98u8;
__init.board_data[1] = 100u8;
__init.board_data[2] = 119u8;
__init.board_data[3] = 108u8;
__init.board_data[4] = 97u8;
__init.board_data[5] = 110u8;
__init.board_data[6] = 46u8;
__init.board_data[7] = 98u8;
__init.board_data[8] = 105u8;
__init.board_data[9] = 110u8;
__init.otp_data[0] = 111u8;
__init.otp_data[1] = 116u8;
__init.otp_data[2] = 112u8;
__init.otp_data[3] = 46u8;
__init.otp_data[4] = 98u8;
__init.otp_data[5] = 105u8;
__init.otp_data[6] = 110u8;
__init.utf_file[0] = 117u8;
__init.utf_file[1] = 116u8;
__init.utf_file[2] = 102u8;
__init.utf_file[3] = 46u8;
__init.utf_file[4] = 98u8;
__init.utf_file[5] = 105u8;
__init.utf_file[6] = 110u8;
__init.utf_board_data[0] = 117u8;
__init.utf_board_data[1] = 116u8;
__init.utf_board_data[2] = 102u8;
__init.utf_board_data[3] = 98u8;
__init.utf_board_data[4] = 100u8;
__init.utf_board_data[5] = 46u8;
__init.utf_board_data[6] = 98u8;
__init.utf_board_data[7] = 105u8;
__init.utf_board_data[8] = 110u8;
__init.epping_file[0] = 101u8;
__init.epping_file[1] = 112u8;
__init.epping_file[2] = 112u8;
__init.epping_file[3] = 105u8;
__init.epping_file[4] = 110u8;
__init.epping_file[5] = 103u8;
__init.epping_file[6] = 46u8;
__init.epping_file[7] = 98u8;
__init.epping_file[8] = 105u8;
__init.epping_file[9] = 110u8;
__init.evicted_data[0] = 101u8;
__init.evicted_data[1] = 118u8;
__init.evicted_data[2] = 105u8;
__init.evicted_data[3] = 99u8;
__init.evicted_data[4] = 116u8;
__init.evicted_data[5] = 101u8;
__init.evicted_data[6] = 100u8;
__init.evicted_data[7] = 46u8;
__init.evicted_data[8] = 98u8;
__init.evicted_data[9] = 105u8;
__init.evicted_data[10] = 110u8;
__init } };
    pub static mut dev_attr_fs_ready: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"fs_ready\0".as_ptr()) as *const u8);
__init.attr.mode = (((128 as i32)) as u16);
__init.show = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *mut u8) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init.store = Some(fs_ready_store);
__init } };
    pub static mut dev_attr_shutdown: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"shutdown\0".as_ptr()) as *const u8);
__init.attr.mode = (((128 as i32)) as u16);
__init.show = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *mut u8) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init.store = Some(shutdown_store);
__init } };
    pub static mut dev_attr_recovery: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"recovery\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(recovery_show);
__init.store = Some(recovery_store);
__init } };
    pub static mut dev_attr_enable_hds: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"enable_hds\0".as_ptr()) as *const u8);
__init.attr.mode = (((128 as i32)) as u16);
__init.show = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *mut u8) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init.store = Some(enable_hds_store);
__init } };
    pub static mut dev_attr_qdss_trace_start: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"qdss_trace_start\0".as_ptr()) as *const u8);
__init.attr.mode = (((128 as i32)) as u16);
__init.show = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *mut u8) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init.store = Some(qdss_trace_start_store);
__init } };
    pub static mut dev_attr_qdss_trace_stop: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"qdss_trace_stop\0".as_ptr()) as *const u8);
__init.attr.mode = (((128 as i32)) as u16);
__init.show = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *mut u8) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init.store = Some(qdss_trace_stop_store);
__init } };
    pub static mut dev_attr_qdss_conf_download: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"qdss_conf_download\0".as_ptr()) as *const u8);
__init.attr.mode = (((128 as i32)) as u16);
__init.show = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *mut u8) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init.store = Some(qdss_conf_download_store);
__init } };
    pub static mut dev_attr_tme_opt_file_download: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"tme_opt_file_download\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(tme_opt_file_download_show);
__init.store = Some(tme_opt_file_download_store);
__init } };
    pub static mut dev_attr_hw_trace_override: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"hw_trace_override\0".as_ptr()) as *const u8);
__init.attr.mode = (((128 as i32)) as u16);
__init.show = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *mut u8) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init.store = Some(hw_trace_override_store);
__init } };
    pub static mut dev_attr_charger_mode: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"charger_mode\0".as_ptr()) as *const u8);
__init.attr.mode = (((128 as i32)) as u16);
__init.show = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *mut u8) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init.store = Some(charger_mode_store);
__init } };
    pub static mut dev_attr_time_sync_period: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"time_sync_period\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(time_sync_period_show);
__init.store = Some(time_sync_period_store);
__init } };
    pub static mut dev_attr_user_config: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"user_config\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(user_config_show);
__init.store = Some(user_config_store);
__init } };
    pub static mut dev_attr_wcn_name: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"wcn_name\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(wcn_name_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut cnss_attrs: [*mut attribute; 14] = unsafe { { let mut __init: [*mut attribute; 14] = core::mem::zeroed();
__init[0] = (((&raw mut (dev_attr_fs_ready).attr)) as *mut attribute);
__init[1] = (((&raw mut (dev_attr_shutdown).attr)) as *mut attribute);
__init[2] = (((&raw mut (dev_attr_recovery).attr)) as *mut attribute);
__init[3] = (((&raw mut (dev_attr_enable_hds).attr)) as *mut attribute);
__init[4] = (((&raw mut (dev_attr_qdss_trace_start).attr)) as *mut attribute);
__init[5] = (((&raw mut (dev_attr_qdss_trace_stop).attr)) as *mut attribute);
__init[6] = (((&raw mut (dev_attr_qdss_conf_download).attr)) as *mut attribute);
__init[7] = (((&raw mut (dev_attr_tme_opt_file_download).attr)) as *mut attribute);
__init[8] = (((&raw mut (dev_attr_hw_trace_override).attr)) as *mut attribute);
__init[9] = (((&raw mut (dev_attr_charger_mode).attr)) as *mut attribute);
__init[10] = (((&raw mut (dev_attr_time_sync_period).attr)) as *mut attribute);
__init[11] = (((&raw mut (dev_attr_user_config).attr)) as *mut attribute);
__init[12] = (((&raw mut (dev_attr_wcn_name).attr)) as *mut attribute);
__init[13] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut attribute);
__init } };
    pub static mut cnss_attr_group: attribute_group = unsafe { { let mut __init: attribute_group = core::mem::zeroed();
__init.attrs = (((&raw mut (cnss_attrs))) as *mut *mut attribute);
__init } };
    pub static cnss_platform_id_table: [platform_device_id; 13] = unsafe { { let mut __init: [platform_device_id; 13] = core::mem::zeroed();
__init[0].name[0] = 113u8;
__init[0].name[1] = 99u8;
__init[0].name[2] = 97u8;
__init[0].name[3] = 54u8;
__init[0].name[4] = 49u8;
__init[0].name[5] = 55u8;
__init[0].name[6] = 52u8;
__init[0].driver_data = (((62 as i32)) as u64);
__init[1].name[0] = 113u8;
__init[1].name[1] = 99u8;
__init[1].name[2] = 97u8;
__init[1].name[3] = 54u8;
__init[1].name[4] = 50u8;
__init[1].name[5] = 57u8;
__init[1].name[6] = 48u8;
__init[1].driver_data = (((4352 as i32)) as u64);
__init[2].name[0] = 113u8;
__init[2].name[1] = 99u8;
__init[2].name[2] = 97u8;
__init[2].name[3] = 54u8;
__init[2].name[4] = 51u8;
__init[2].name[5] = 57u8;
__init[2].name[6] = 48u8;
__init[2].driver_data = (((4353 as i32)) as u64);
__init[3].name[0] = 113u8;
__init[3].name[1] = 99u8;
__init[3].name[2] = 97u8;
__init[3].name[3] = 54u8;
__init[3].name[4] = 52u8;
__init[3].name[5] = 57u8;
__init[3].name[6] = 48u8;
__init[3].driver_data = (((4355 as i32)) as u64);
__init[4].name[0] = 107u8;
__init[4].name[1] = 105u8;
__init[4].name[2] = 119u8;
__init[4].name[3] = 105u8;
__init[4].driver_data = (((4359 as i32)) as u64);
__init[5].name[0] = 109u8;
__init[5].name[1] = 97u8;
__init[5].name[2] = 110u8;
__init[5].name[3] = 103u8;
__init[5].name[4] = 111u8;
__init[5].driver_data = (((4362 as i32)) as u64);
__init[6].name[0] = 112u8;
__init[6].name[1] = 101u8;
__init[6].name[2] = 97u8;
__init[6].name[3] = 99u8;
__init[6].name[4] = 104u8;
__init[6].driver_data = (((4366 as i32)) as u64);
__init[7].name[0] = 99u8;
__init[7].name[1] = 111u8;
__init[7].name[2] = 108u8;
__init[7].name[3] = 111u8;
__init[7].name[4] = 103u8;
__init[7].name[5] = 110u8;
__init[7].name[6] = 101u8;
__init[7].driver_data = (((4370 as i32)) as u64);
__init[8].name[0] = 113u8;
__init[8].name[1] = 99u8;
__init[8].name[2] = 97u8;
__init[8].name[3] = 99u8;
__init[8].name[4] = 111u8;
__init[8].name[5] = 110u8;
__init[8].name[6] = 118u8;
__init[8].driver_data = (0 as u64);
__init[9].name[0] = 100u8;
__init[9].name[1] = 105u8;
__init[9].name[2] = 114u8;
__init[9].name[3] = 101u8;
__init[9].name[4] = 99u8;
__init[9].name[5] = 116u8;
__init[9].name[6] = 45u8;
__init[9].name[7] = 108u8;
__init[9].name[8] = 105u8;
__init[9].name[9] = 110u8;
__init[9].name[10] = 107u8;
__init[9].driver_data = (((65535 as i32)) as u64);
__init[10].name[0] = 102u8;
__init[10].name[1] = 105u8;
__init[10].name[2] = 103u8;
__init[10].driver_data = (((4369 as i32)) as u64);
__init[11].name[0] = 118u8;
__init[11].name[1] = 101u8;
__init[11].name[2] = 110u8;
__init[11].name[3] = 100u8;
__init[11].name[4] = 111u8;
__init[11].name[5] = 114u8;
__init[11].name[6] = 45u8;
__init[11].name[7] = 119u8;
__init[11].name[8] = 108u8;
__init[11].name[9] = 97u8;
__init[11].name[10] = 110u8;
__init[11].name[11] = 45u8;
__init[11].name[12] = 119u8;
__init[11].name[13] = 111u8;
__init[11].name[14] = 110u8;
__init[11].name[15] = 100u8;
__init[11].name[16] = 101u8;
__init[11].name[17] = 114u8;
__init[11].driver_data = (((65534 as i32)) as u64);
__init } };
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static cnss_of_match_table: [of_device_id; 13] = unsafe { { let mut __init: [of_device_id; 13] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 99u8;
__init[0].compatible[6] = 110u8;
__init[0].compatible[7] = 115u8;
__init[0].compatible[8] = 115u8;
__init[0].data = (((((((((((&raw const (cnss_platform_id_table))) as *const platform_device_id)).wrapping_offset(((0 as i32)) as isize))) as *const platform_device_id)) as *mut core::ffi::c_void)) as *const core::ffi::c_void);
__init[1].compatible[0] = 113u8;
__init[1].compatible[1] = 99u8;
__init[1].compatible[2] = 111u8;
__init[1].compatible[3] = 109u8;
__init[1].compatible[4] = 44u8;
__init[1].compatible[5] = 99u8;
__init[1].compatible[6] = 110u8;
__init[1].compatible[7] = 115u8;
__init[1].compatible[8] = 115u8;
__init[1].compatible[9] = 45u8;
__init[1].compatible[10] = 113u8;
__init[1].compatible[11] = 99u8;
__init[1].compatible[12] = 97u8;
__init[1].compatible[13] = 54u8;
__init[1].compatible[14] = 50u8;
__init[1].compatible[15] = 57u8;
__init[1].compatible[16] = 48u8;
__init[1].data = (((((((((((&raw const (cnss_platform_id_table))) as *const platform_device_id)).wrapping_offset(((1 as i32)) as isize))) as *const platform_device_id)) as *mut core::ffi::c_void)) as *const core::ffi::c_void);
__init[2].compatible[0] = 113u8;
__init[2].compatible[1] = 99u8;
__init[2].compatible[2] = 111u8;
__init[2].compatible[3] = 109u8;
__init[2].compatible[4] = 44u8;
__init[2].compatible[5] = 99u8;
__init[2].compatible[6] = 110u8;
__init[2].compatible[7] = 115u8;
__init[2].compatible[8] = 115u8;
__init[2].compatible[9] = 45u8;
__init[2].compatible[10] = 113u8;
__init[2].compatible[11] = 99u8;
__init[2].compatible[12] = 97u8;
__init[2].compatible[13] = 54u8;
__init[2].compatible[14] = 51u8;
__init[2].compatible[15] = 57u8;
__init[2].compatible[16] = 48u8;
__init[2].data = (((((((((((&raw const (cnss_platform_id_table))) as *const platform_device_id)).wrapping_offset(((2 as i32)) as isize))) as *const platform_device_id)) as *mut core::ffi::c_void)) as *const core::ffi::c_void);
__init[3].compatible[0] = 113u8;
__init[3].compatible[1] = 99u8;
__init[3].compatible[2] = 111u8;
__init[3].compatible[3] = 109u8;
__init[3].compatible[4] = 44u8;
__init[3].compatible[5] = 99u8;
__init[3].compatible[6] = 110u8;
__init[3].compatible[7] = 115u8;
__init[3].compatible[8] = 115u8;
__init[3].compatible[9] = 45u8;
__init[3].compatible[10] = 113u8;
__init[3].compatible[11] = 99u8;
__init[3].compatible[12] = 97u8;
__init[3].compatible[13] = 54u8;
__init[3].compatible[14] = 52u8;
__init[3].compatible[15] = 57u8;
__init[3].compatible[16] = 48u8;
__init[3].data = (((((((((((&raw const (cnss_platform_id_table))) as *const platform_device_id)).wrapping_offset(((3 as i32)) as isize))) as *const platform_device_id)) as *mut core::ffi::c_void)) as *const core::ffi::c_void);
__init[4].compatible[0] = 113u8;
__init[4].compatible[1] = 99u8;
__init[4].compatible[2] = 111u8;
__init[4].compatible[3] = 109u8;
__init[4].compatible[4] = 44u8;
__init[4].compatible[5] = 99u8;
__init[4].compatible[6] = 110u8;
__init[4].compatible[7] = 115u8;
__init[4].compatible[8] = 115u8;
__init[4].compatible[9] = 45u8;
__init[4].compatible[10] = 107u8;
__init[4].compatible[11] = 105u8;
__init[4].compatible[12] = 119u8;
__init[4].compatible[13] = 105u8;
__init[4].data = (((((((((((&raw const (cnss_platform_id_table))) as *const platform_device_id)).wrapping_offset(((4 as i32)) as isize))) as *const platform_device_id)) as *mut core::ffi::c_void)) as *const core::ffi::c_void);
__init[5].compatible[0] = 113u8;
__init[5].compatible[1] = 99u8;
__init[5].compatible[2] = 111u8;
__init[5].compatible[3] = 109u8;
__init[5].compatible[4] = 44u8;
__init[5].compatible[5] = 99u8;
__init[5].compatible[6] = 110u8;
__init[5].compatible[7] = 115u8;
__init[5].compatible[8] = 115u8;
__init[5].compatible[9] = 45u8;
__init[5].compatible[10] = 109u8;
__init[5].compatible[11] = 97u8;
__init[5].compatible[12] = 110u8;
__init[5].compatible[13] = 103u8;
__init[5].compatible[14] = 111u8;
__init[5].data = (((((((((((&raw const (cnss_platform_id_table))) as *const platform_device_id)).wrapping_offset(((5 as i32)) as isize))) as *const platform_device_id)) as *mut core::ffi::c_void)) as *const core::ffi::c_void);
__init[6].compatible[0] = 113u8;
__init[6].compatible[1] = 99u8;
__init[6].compatible[2] = 111u8;
__init[6].compatible[3] = 109u8;
__init[6].compatible[4] = 44u8;
__init[6].compatible[5] = 99u8;
__init[6].compatible[6] = 110u8;
__init[6].compatible[7] = 115u8;
__init[6].compatible[8] = 115u8;
__init[6].compatible[9] = 45u8;
__init[6].compatible[10] = 112u8;
__init[6].compatible[11] = 101u8;
__init[6].compatible[12] = 97u8;
__init[6].compatible[13] = 99u8;
__init[6].compatible[14] = 104u8;
__init[6].data = (((((((((((&raw const (cnss_platform_id_table))) as *const platform_device_id)).wrapping_offset(((6 as i32)) as isize))) as *const platform_device_id)) as *mut core::ffi::c_void)) as *const core::ffi::c_void);
__init[7].compatible[0] = 113u8;
__init[7].compatible[1] = 99u8;
__init[7].compatible[2] = 111u8;
__init[7].compatible[3] = 109u8;
__init[7].compatible[4] = 44u8;
__init[7].compatible[5] = 99u8;
__init[7].compatible[6] = 110u8;
__init[7].compatible[7] = 115u8;
__init[7].compatible[8] = 115u8;
__init[7].compatible[9] = 45u8;
__init[7].compatible[10] = 99u8;
__init[7].compatible[11] = 111u8;
__init[7].compatible[12] = 108u8;
__init[7].compatible[13] = 111u8;
__init[7].compatible[14] = 103u8;
__init[7].compatible[15] = 110u8;
__init[7].compatible[16] = 101u8;
__init[7].data = (((((((((((&raw const (cnss_platform_id_table))) as *const platform_device_id)).wrapping_offset(((7 as i32)) as isize))) as *const platform_device_id)) as *mut core::ffi::c_void)) as *const core::ffi::c_void);
__init[8].compatible[0] = 113u8;
__init[8].compatible[1] = 99u8;
__init[8].compatible[2] = 111u8;
__init[8].compatible[3] = 109u8;
__init[8].compatible[4] = 44u8;
__init[8].compatible[5] = 99u8;
__init[8].compatible[6] = 110u8;
__init[8].compatible[7] = 115u8;
__init[8].compatible[8] = 115u8;
__init[8].compatible[9] = 45u8;
__init[8].compatible[10] = 113u8;
__init[8].compatible[11] = 99u8;
__init[8].compatible[12] = 97u8;
__init[8].compatible[13] = 45u8;
__init[8].compatible[14] = 99u8;
__init[8].compatible[15] = 111u8;
__init[8].compatible[16] = 110u8;
__init[8].compatible[17] = 118u8;
__init[8].compatible[18] = 101u8;
__init[8].compatible[19] = 114u8;
__init[8].compatible[20] = 103u8;
__init[8].compatible[21] = 101u8;
__init[8].compatible[22] = 100u8;
__init[8].data = (((((((((((&raw const (cnss_platform_id_table))) as *const platform_device_id)).wrapping_offset(((8 as i32)) as isize))) as *const platform_device_id)) as *mut core::ffi::c_void)) as *const core::ffi::c_void);
__init[9].compatible[0] = 113u8;
__init[9].compatible[1] = 99u8;
__init[9].compatible[2] = 111u8;
__init[9].compatible[3] = 109u8;
__init[9].compatible[4] = 44u8;
__init[9].compatible[5] = 99u8;
__init[9].compatible[6] = 110u8;
__init[9].compatible[7] = 115u8;
__init[9].compatible[8] = 115u8;
__init[9].compatible[9] = 45u8;
__init[9].compatible[10] = 100u8;
__init[9].compatible[11] = 105u8;
__init[9].compatible[12] = 114u8;
__init[9].compatible[13] = 101u8;
__init[9].compatible[14] = 99u8;
__init[9].compatible[15] = 116u8;
__init[9].compatible[16] = 45u8;
__init[9].compatible[17] = 108u8;
__init[9].compatible[18] = 105u8;
__init[9].compatible[19] = 110u8;
__init[9].compatible[20] = 107u8;
__init[9].data = (((((((((((&raw const (cnss_platform_id_table))) as *const platform_device_id)).wrapping_offset(((9 as i32)) as isize))) as *const platform_device_id)) as *mut core::ffi::c_void)) as *const core::ffi::c_void);
__init[10].compatible[0] = 113u8;
__init[10].compatible[1] = 99u8;
__init[10].compatible[2] = 111u8;
__init[10].compatible[3] = 109u8;
__init[10].compatible[4] = 44u8;
__init[10].compatible[5] = 99u8;
__init[10].compatible[6] = 110u8;
__init[10].compatible[7] = 115u8;
__init[10].compatible[8] = 115u8;
__init[10].compatible[9] = 45u8;
__init[10].compatible[10] = 102u8;
__init[10].compatible[11] = 105u8;
__init[10].compatible[12] = 103u8;
__init[10].data = (((((((((((&raw const (cnss_platform_id_table))) as *const platform_device_id)).wrapping_offset(((10 as i32)) as isize))) as *const platform_device_id)) as *mut core::ffi::c_void)) as *const core::ffi::c_void);
__init[11].compatible[0] = 113u8;
__init[11].compatible[1] = 99u8;
__init[11].compatible[2] = 111u8;
__init[11].compatible[3] = 109u8;
__init[11].compatible[4] = 44u8;
__init[11].compatible[5] = 99u8;
__init[11].compatible[6] = 110u8;
__init[11].compatible[7] = 115u8;
__init[11].compatible[8] = 115u8;
__init[11].compatible[9] = 45u8;
__init[11].compatible[10] = 118u8;
__init[11].compatible[11] = 101u8;
__init[11].compatible[12] = 110u8;
__init[11].compatible[13] = 100u8;
__init[11].compatible[14] = 111u8;
__init[11].compatible[15] = 114u8;
__init[11].compatible[16] = 45u8;
__init[11].compatible[17] = 119u8;
__init[11].compatible[18] = 108u8;
__init[11].compatible[19] = 97u8;
__init[11].compatible[20] = 110u8;
__init[11].compatible[21] = 45u8;
__init[11].compatible[22] = 119u8;
__init[11].compatible[23] = 111u8;
__init[11].compatible[24] = 110u8;
__init[11].compatible[25] = 100u8;
__init[11].compatible[26] = 101u8;
__init[11].compatible[27] = 114u8;
__init[11].data = (((((((((((&raw const (cnss_platform_id_table))) as *const platform_device_id)).wrapping_offset(((11 as i32)) as isize))) as *const platform_device_id)) as *mut core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut cnss_cooling_ops: thermal_cooling_device_ops = unsafe { { let mut __init: thermal_cooling_device_ops = core::mem::zeroed();
__init.get_max_state = Some(cnss_tcdev_get_max_state);
__init.get_cur_state = Some(cnss_tcdev_get_cur_state);
__init.set_cur_state = Some(cnss_tcdev_set_cur_state);
__init } };
    pub static mut wonder_plat_dev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    pub static mut wonder_priv_data: *const core::ffi::c_void = (core::ptr::null::<core::ffi::c_void>() as *const core::ffi::c_void);
    pub static wonder_comp_ops: component_ops = unsafe { { let mut __init: component_ops = core::mem::zeroed();
__init.bind = Some(cnss_vendor_wonder_comp_bind);
__init.unbind = Some(cnss_vendor_wonder_comp_unbind);
__init } };
    pub static mut cnss_platform_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(cnss_probe);
__init.remove = Some(cnss_remove);
__init.shutdown = Some(cnss_shutdown);
__init.driver.name = ((b"cnss2\0".as_ptr()) as *const u8);
__init.driver.of_match_table = (((&raw const (cnss_of_match_table))) as *const of_device_id);
__init } };
}
use __globals::plat_env;
use __globals::cnss_allow_driver_loading;
use __globals::FW_FILES_QCA6174_FW_3_0;
use __globals::FW_FILES_DEFAULT;
use __globals::dev_attr_fs_ready;
use __globals::dev_attr_shutdown;
use __globals::dev_attr_recovery;
use __globals::dev_attr_enable_hds;
use __globals::dev_attr_qdss_trace_start;
use __globals::dev_attr_qdss_trace_stop;
use __globals::dev_attr_qdss_conf_download;
use __globals::dev_attr_tme_opt_file_download;
use __globals::dev_attr_hw_trace_override;
use __globals::dev_attr_charger_mode;
use __globals::dev_attr_time_sync_period;
use __globals::dev_attr_user_config;
use __globals::dev_attr_wcn_name;
use __globals::cnss_attrs;
use __globals::cnss_attr_group;
use __globals::cnss_platform_id_table;
use __globals::cnss_of_match_table;
use __globals::cnss_cooling_ops;
use __globals::wonder_plat_dev;
use __globals::wonder_priv_data;
use __globals::wonder_comp_ops;
use __globals::cnss_platform_driver;

core::arch::global_asm!(".globl __mod_device_table__kmod_cnss2__of__cnss_of_match_table\n.set __mod_device_table__kmod_cnss2__of__cnss_of_match_table, cnss_of_match_table\n.type __mod_device_table__kmod_cnss2__of__cnss_of_match_table, %object\n.size __mod_device_table__kmod_cnss2__of__cnss_of_match_table, 2600");
core::arch::global_asm!(".globl init_module\n.set init_module, cnss_initialize");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, cnss_exit");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_get_mem_seg_count: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_get_mem_seg_count ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_get_wifi_kobj: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_get_wifi_kobj ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_get_mem_segment_info: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_get_mem_segment_info ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_get_audio_shared_iommu_group_cap: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_get_audio_shared_iommu_group_cap ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_get_direct_link_sid: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_get_direct_link_sid ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_get_fw_files_for_target: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_get_fw_files_for_target ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_get_platform_cap: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_get_platform_cap ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_get_fw_cap: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_get_fw_cap ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_audio_is_direct_link_supported: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_audio_is_direct_link_supported ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_ipa_wlan_shared_smmu_supported: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_ipa_wlan_shared_smmu_supported ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_request_pm_qos: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_request_pm_qos ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_remove_pm_qos: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_remove_pm_qos ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_set_host_param: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_set_host_param ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_wlan_enable: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_wlan_enable ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_wlan_disable: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_wlan_disable ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_audio_smmu_map: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_audio_smmu_map ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_audio_smmu_unmap: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_audio_smmu_unmap ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_get_fw_lpass_shared_mem: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_get_fw_lpass_shared_mem ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_athdiag_read: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_athdiag_read ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_athdiag_write: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_athdiag_write ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_set_fw_log_mode: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_set_fw_log_mode ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_set_pcie_gen_speed: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_set_pcie_gen_speed ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_get_boot_timeout: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_get_boot_timeout ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_power_up: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_power_up ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_power_down: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_power_down ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_set_bmps: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_set_bmps ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_idle_restart: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_idle_restart ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_idle_shutdown: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_idle_shutdown ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_set_cxpc: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_set_cxpc ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_device_crashed: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_device_crashed ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_get_virt_ramdump_mem: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_get_virt_ramdump_mem ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_self_recovery: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_self_recovery ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_schedule_recovery: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_schedule_recovery ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_force_fw_assert: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_force_fw_assert ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_force_collect_rddm: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_force_collect_rddm ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_qmi_send_get: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_qmi_send_get ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_qmi_send_put: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_qmi_send_put ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_qmi_send: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_qmi_send ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_register_driver_async_data_cb: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_register_driver_async_data_cb ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_update_time_sync_period: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_update_time_sync_period ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_reset_time_sync_period: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_reset_time_sync_period ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_register_tsf_captured_handler: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_register_tsf_captured_handler ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_unregister_tsf_captured_handler: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_unregister_tsf_captured_handler ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_wlan_hw_enable: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_wlan_hw_enable ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_set_wfc_mode: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_set_wfc_mode ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_thermal_cdev_register: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_thermal_cdev_register ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_thermal_cdev_unregister: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_thermal_cdev_unregister ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_get_curr_therm_cdev_state: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_get_curr_therm_cdev_state ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_get_cpumask_for_wlan_rx_interrupts: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_get_cpumask_for_wlan_rx_interrupts ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_get_cpumask_for_wlan_tx_comp_interrupts: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_get_cpumask_for_wlan_tx_comp_interrupts ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_get_napi_ipi_redirect_enabled: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_get_napi_ipi_redirect_enabled ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_set_vendor_wonder_priv_data: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_set_vendor_wonder_priv_data ; .previous");

// source line 178
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_check_driver_loading_allowed() -> bool {
    return cnss_allow_driver_loading;
}

// source line 344
unsafe extern "C" fn cnss_init_plat_env_count() {
}

// source line 348
unsafe extern "C" fn cnss_set_plat_priv(mut plat_dev: *mut platform_device, mut plat_priv: *mut cnss_plat_data) {
    plat_env = plat_priv;
}

// source line 354
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_get_plat_priv(mut plat_dev: *mut platform_device) -> *mut cnss_plat_data {
    return plat_env;
}

// source line 359
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_get_first_plat_priv() -> *mut cnss_plat_data {
    return plat_env;
}

// source line 364
unsafe extern "C" fn cnss_clear_plat_priv(mut plat_priv: *mut cnss_plat_data) {
    plat_env = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
}

// source line 369
unsafe extern "C" fn cnss_set_device_name(mut plat_priv: *mut cnss_plat_data) -> i32 {
    snprintf((((&raw mut (*(plat_priv)).device_name)) as *mut u8), (16u64), ((b"wlan\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 376
unsafe extern "C" fn cnss_plat_env_available() -> i32 {
    return (0 as i32);
}

// source line 381
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_get_plat_priv_by_rc_num(mut rc_num: i32) -> *mut cnss_plat_data {
    return cnss_bus_dev_to_plat_priv((core::ptr::null_mut::<core::ffi::c_void>() as *mut device));
}

// source line 386
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_get_qrtr_info(mut plat_priv: *mut cnss_plat_data) {
}

// source line 391
unsafe extern "C" fn cnss_get_pld_bus_ops_name(mut plat_priv: *mut cnss_plat_data) -> i32 {
    return (0 as i32);
}

// source line 397
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_get_sleep_clk_supported(mut plat_priv: *mut cnss_plat_data) {
    (*(plat_priv)).sleep_clk = of_property_read_bool(((((*((*(plat_priv)).plat_dev)).dev).of_node) as *const device_node), ((b"qcom,sleep-clk-support\0".as_ptr()) as *const u8));
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_sleep_clk_supported\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"qcom,sleep-clk-support is %d\n\0".as_ptr()) as *mut u8), (((*(plat_priv)).sleep_clk) as i32));
}

// source line 405
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_get_bwscal_info(mut plat_priv: *mut cnss_plat_data) {
    (*(plat_priv)).no_bwscale = of_property_read_bool((((*(plat_priv)).dev_node) as *const device_node), ((b"qcom,no-bwscale\0".as_ptr()) as *const u8));
}

// source line 411
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_get_caldb_rddm_reuse_info(mut plat_priv: *mut cnss_plat_data) {
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((16 as i32)) as u64), (((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((16 as i32)) as u64), (((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        cnss_clear_feature_list(plat_priv, (8 as i32));
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_caldb_rddm_reuse_info\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"caldb_rddm_reuse feature disabled by quirk\n\0".as_ptr()) as *mut u8));
        return;
    }
    if of_property_read_bool(((((*((*(plat_priv)).plat_dev)).dev).of_node) as *const device_node), ((b"caldb-rddm-reuse-supported\0".as_ptr()) as *const u8)) {
        cnss_set_feature_list(plat_priv, (8 as i32));
    }
}

// source line 427
#[inline(always)]
unsafe extern "C" fn cnss_get_rc_num(mut plat_priv: *mut cnss_plat_data) -> i32 {
    return of_property_read_u32(((((*((*(plat_priv)).plat_dev)).dev).of_node) as *const device_node), ((b"qcom,wlan-rc-num\0".as_ptr()) as *const u8), (((&raw mut (*(plat_priv)).rc_num)) as *mut u32));
}

// source line 433
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_is_dual_wlan_enabled() -> bool {
    return ((0 as i32)) != 0;
}

// source line 445
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_get_mem_seg_count(mut r#type: u32, mut seg: *mut u32) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = cnss_get_plat_priv((core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device));
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            (*(seg)) = (*(plat_priv)).fw_mem_seg_len;
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (*(seg)) = (*(plat_priv)).qdss_mem_seg_len;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return ((22 as i32)).wrapping_neg();
        },
    }
    return (0 as i32);
}

// source line 472
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_get_wifi_kobj(mut dev: *mut device) -> *mut kobject {
    let mut plat_priv: *mut cnss_plat_data = cnss_get_plat_priv((core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device));
    if (!(!(plat_priv).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut kobject);
    }
    return (*(plat_priv)).wifi_kobj;
}

// source line 492
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_get_mem_segment_info(mut r#type: u32, mut segment: *mut cnss_mem_segment, mut segment_count: u32) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    let mut i: u32 = 0 as u32;
    plat_priv = cnss_get_plat_priv((core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device));
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            if ((segment_count) > ((*(plat_priv)).fw_mem_seg_len)) {
                segment_count = (*(plat_priv)).fw_mem_seg_len;
            }
            {
                i = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (segment_count))) { break '__kf_loop_2; }
                    ((*(segment).wrapping_offset((i) as isize))).size = ((*((((&raw mut (*(plat_priv)).fw_mem)) as *mut cnss_fw_mem)).wrapping_offset((i) as isize))).size;
                    ((*(segment).wrapping_offset((i) as isize))).va = ((*((((&raw mut (*(plat_priv)).fw_mem)) as *mut cnss_fw_mem)).wrapping_offset((i) as isize))).va;
                    ((*(segment).wrapping_offset((i) as isize))).pa = ((*((((&raw mut (*(plat_priv)).fw_mem)) as *mut cnss_fw_mem)).wrapping_offset((i) as isize))).pa;
                }
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if ((segment_count) > ((*(plat_priv)).qdss_mem_seg_len)) {
                segment_count = (*(plat_priv)).qdss_mem_seg_len;
            }
            {
                i = (0 as u32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (segment_count))) { break '__kf_loop_3; }
                    ((*(segment).wrapping_offset((i) as isize))).size = ((*((((&raw mut (*(plat_priv)).qdss_mem)) as *mut cnss_fw_mem)).wrapping_offset((i) as isize))).size;
                    ((*(segment).wrapping_offset((i) as isize))).va = ((*((((&raw mut (*(plat_priv)).qdss_mem)) as *mut cnss_fw_mem)).wrapping_offset((i) as isize))).va;
                    ((*(segment).wrapping_offset((i) as isize))).pa = ((*((((&raw mut (*(plat_priv)).qdss_mem)) as *mut cnss_fw_mem)).wrapping_offset((i) as isize))).pa;
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return ((22 as i32)).wrapping_neg();
        },
    }
    return (0 as i32);
}

// source line 530
unsafe extern "C" fn cnss_get_audio_iommu_domain(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut audio_ion_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut audio_ion_pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    audio_ion_node = of_find_compatible_node((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), ((b"qcom,msm-audio-ion\0".as_ptr()) as *const u8));
    if (!(!(audio_ion_node).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_audio_iommu_domain\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unable to get Audio ion node\0".as_ptr()) as *mut u8));
        return ((22 as i32)).wrapping_neg();
    }
    audio_ion_pdev = of_find_device_by_node(audio_ion_node);
    of_node_put(audio_ion_node);
    if (!(!(audio_ion_pdev).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_audio_iommu_domain\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unable to get Audio ion platform device\0".as_ptr()) as *mut u8));
        return ((22 as i32)).wrapping_neg();
    }
    (*(plat_priv)).audio_iommu_domain = iommu_get_domain_for_dev((((&raw mut (*(audio_ion_pdev)).dev)) as *mut device));
    put_device((((&raw mut (*(audio_ion_pdev)).dev)) as *mut device));
    if (!(!((*(plat_priv)).audio_iommu_domain).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_audio_iommu_domain\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unable to get Audio ion iommu domain\0".as_ptr()) as *mut u8));
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 560
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_get_audio_shared_iommu_group_cap(mut dev: *mut device) -> bool {
    let mut plat_priv: *mut cnss_plat_data = cnss_bus_dev_to_plat_priv(dev);
    let mut direct_link_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut cnss_iommu_group_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut direct_link_iommu_group_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    if (!(!(plat_priv).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_audio_shared_iommu_group_cap\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"plat priv is not available\0".as_ptr()) as *mut u8));
        return ((0 as i32)) != 0;
    }
    direct_link_node = of_find_compatible_node((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), ((b"qcom,cnss-direct-link\0".as_ptr()) as *const u8));
    if (!(!(direct_link_node).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_audio_shared_iommu_group_cap\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unable to get direct link node\0".as_ptr()) as *mut u8));
        return ((0 as i32)) != 0;
    }
    direct_link_iommu_group_node = of_parse_phandle(((direct_link_node) as *const device_node), ((b"qcom,iommu-group\0".as_ptr()) as *const u8), (0 as i32));
    of_node_put(direct_link_node);
    if (!(!(direct_link_iommu_group_node).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_audio_shared_iommu_group_cap\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unable to get direct link iommu group phandle\0".as_ptr()) as *mut u8));
        return ((0 as i32)) != 0;
    }
    of_node_put(direct_link_iommu_group_node);
    cnss_iommu_group_node = of_parse_phandle((((*(dev)).of_node) as *const device_node), ((b"qcom,iommu-group\0".as_ptr()) as *const u8), (0 as i32));
    if (!(!(cnss_iommu_group_node).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_audio_shared_iommu_group_cap\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unable to get cnss iommu group phandle\0".as_ptr()) as *mut u8));
        return ((0 as i32)) != 0;
    }
    of_node_put(cnss_iommu_group_node);
    if ((cnss_iommu_group_node) == (direct_link_iommu_group_node)) {
        (*(plat_priv)).is_audio_shared_iommu_group = ((1 as i32)) != 0;
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_audio_shared_iommu_group_cap\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"CNSS and direct link share IOMMU group\0".as_ptr()) as *mut u8));
    } else {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_audio_shared_iommu_group_cap\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"CNSS and direct link do not share IOMMU group\0".as_ptr()) as *mut u8));
    }
    return (*(plat_priv)).is_audio_shared_iommu_group;
}

// source line 608
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_get_direct_link_sid(mut dev: *mut device, mut sid: *mut u16) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = cnss_bus_dev_to_plat_priv(dev);
    let mut direct_link_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut iommu_spec: of_phandle_args = { let mut __init: of_phandle_args = core::mem::zeroed();
__init.args_count = (1 as i32);
__init };
    if (!(!(plat_priv).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_direct_link_sid\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"plat priv is not available\0".as_ptr()) as *mut u8));
        return ((19 as i32)).wrapping_neg();
    }
    direct_link_node = of_find_compatible_node((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), ((b"qcom,cnss-direct-link\0".as_ptr()) as *const u8));
    if (!(!(direct_link_node).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_direct_link_sid\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unable to get direct link node\0".as_ptr()) as *mut u8));
        return ((19 as i32)).wrapping_neg();
    }
    if (of_parse_phandle_with_args(((direct_link_node) as *const device_node), ((b"iommus\0".as_ptr()) as *const u8), ((b"#iommu-cells\0".as_ptr()) as *const u8), (0 as i32), (((&raw mut (iommu_spec))) as *mut of_phandle_args))) != 0 {
        of_node_put(direct_link_node);
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_direct_link_sid\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unable to parse iommus property\0".as_ptr()) as *mut u8));
        return ((19 as i32)).wrapping_neg();
    }
    of_node_put(direct_link_node);
    of_node_put((iommu_spec).np);
    (*(sid)) = (((((*((((&raw mut (iommu_spec).args)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((31 as i32)) as u32)))) as u16);
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_direct_link_sid\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Direct link SID value:%u\0".as_ptr()) as *mut u8), (((*(sid))) as i32));
    return (0 as i32);
}

// source line 641
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_set_feature_list(mut plat_priv: *mut cnss_plat_data, mut feature: i32) -> i32 {
    if core::hint::unlikely((((!(!(plat_priv).is_null()))) || (((feature) >= ((64 as i32)))))) {
        return ((22 as i32)).wrapping_neg();
    }
    { let __lp = ((&raw mut (*(plat_priv)).feature_list)) as *mut u64; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((feature) as u32))) as u64))); *__lp = __nv; __nv };
    return (0 as i32);
}

// source line 651
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_clear_feature_list(mut plat_priv: *mut cnss_plat_data, mut feature: i32) -> i32 {
    if core::hint::unlikely((((!(!(plat_priv).is_null()))) || (((feature) >= ((64 as i32)))))) {
        return ((22 as i32)).wrapping_neg();
    }
    { let __lp = ((&raw mut (*(plat_priv)).feature_list)) as *mut u64; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((feature) as u32))))) as u64))); *__lp = __nv; __nv };
    return (0 as i32);
}

// source line 661
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_get_feature_list(mut plat_priv: *mut cnss_plat_data, mut feature_list: *mut u64) -> i32 {
    if core::hint::unlikely((!(!(plat_priv).is_null()))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(feature_list)) = (*(plat_priv)).feature_list;
    return (0 as i32);
}

// source line 671
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_get_platform_name(mut plat_priv: *mut cnss_plat_data, mut buf: *mut u8, mut buf_len: u64) -> u64 {
    if core::hint::unlikely((((((!(!(plat_priv).is_null()))) || ((!(!(buf).is_null()))))) || ((!((buf_len) != 0))))) {
        return (0 as u64);
    }
    if of_property_read_bool(((((*((*(plat_priv)).plat_dev)).dev).of_node) as *const device_node), ((b"platform-name-required\0".as_ptr()) as *const u8)) {
        let mut root: *mut device_node = of_find_node_by_path(((b"/\0".as_ptr()) as *const u8));
        if !(root).is_null() {
            let mut model: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
            let mut model_len: u64 = 0 as u64;
            model = ((of_get_property(((root) as *const device_node), ((b"model\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) as *const u8);
            if !(model).is_null() {
                model_len = ((sized_strscpy(buf, model, buf_len)) as u64);
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_platform_name\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Platform name: %s (%zu)\n\0".as_ptr()) as *mut u8), buf, model_len);
                return model_len;
            }
        }
    }
    return (0 as u64);
}

// source line 700
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pm_stay_awake(mut plat_priv: *mut cnss_plat_data) {
    if ((atomic_inc_return((((&raw mut (*(plat_priv)).pm_count)) as *mut atomic_t))) != ((1 as i32))) {
        return;
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pm_stay_awake\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"PM stay awake, state: 0x%lx, count: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).driver_state, atomic_read((((((&raw mut (*(plat_priv)).pm_count)) as *mut atomic_t)) as *const atomic_t)));
    pm_stay_awake((((&raw mut (*((*(plat_priv)).plat_dev)).dev)) as *mut device));
}

// source line 711
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pm_relax(mut plat_priv: *mut cnss_plat_data) {
    let mut r: i32 = atomic_dec_return((((&raw mut (*(plat_priv)).pm_count)) as *mut atomic_t));
    { let mut __ret_warn_on: i32 = (((!((!(((r) < ((0 as i32)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_cnss2_main_1();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    if ((r) != ((0 as i32))) {
        return;
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pm_relax\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"PM relax, state: 0x%lx, count: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).driver_state, atomic_read((((((&raw mut (*(plat_priv)).pm_count)) as *mut atomic_t)) as *const atomic_t)));
    pm_relax((((&raw mut (*((*(plat_priv)).plat_dev)).dev)) as *mut device));
}

// source line 726
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_get_fw_files_for_target(mut dev: *mut device, mut pfw_files: *mut cnss_fw_files, mut target_type: u32, mut target_version: u32) -> i32 {
    if (!(!(pfw_files).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    match ((target_version) as i128) {
        84017152 | 84082688 => '__kf_sw_1: {
            memcpy(((pfw_files) as *mut core::ffi::c_void), (((((&raw mut (FW_FILES_QCA6174_FW_3_0))) as *mut cnss_fw_files)) as *const core::ffi::c_void), (140u64));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            memcpy(((pfw_files) as *mut core::ffi::c_void), (((((&raw mut (FW_FILES_DEFAULT))) as *mut cnss_fw_files)) as *const core::ffi::c_void), (140u64));
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_fw_files_for_target\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unknown target version, type: 0x%X, version: 0x%X\0".as_ptr()) as *mut u8), target_type, target_version);
            break '__kf_sw_1;
        },
    }
    return (0 as i32);
}

// source line 749
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_get_platform_cap(mut dev: *mut device, mut cap: *mut cnss_platform_cap) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = cnss_bus_dev_to_plat_priv(dev);
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    if (!(!(cap).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(cap)) = (*(plat_priv)).cap;
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_platform_cap\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Platform cap_flag is 0x%x\n\0".as_ptr()) as *mut u8), (*(cap)).cap_flag);
    return (0 as i32);
}

// source line 773
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_get_fw_cap(mut dev: *mut device, mut fw_cap: u32) -> bool {
    let mut plat_priv: *mut cnss_plat_data = cnss_bus_dev_to_plat_priv(dev);
    let mut is_supported: bool = ((0 as i32)) != 0;
    if (!(!(plat_priv).is_null())) {
        return is_supported;
    }
    if (!(((*(plat_priv)).fw_caps) != 0)) {
        return is_supported;
    }
    match ((fw_cap) as i128) {
        0 => '__kf_sw_1: {
            is_supported = (!((!(((((*(plat_priv)).sku_features) & ((1 as u64)))) != 0))));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            is_supported = (!((!(((((*(plat_priv)).fw_caps) & ((8 as u64)))) != 0))));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            is_supported = (!((!(((((*(plat_priv)).fw_caps) & ((32 as u64)))) != 0))));
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            is_supported = (!((!(((((*(plat_priv)).fw_caps) & ((64 as u64)))) != 0))));
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            is_supported = (!((!(((((*(plat_priv)).fw_caps) & ((128 as u64)))) != 0))));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_fw_cap\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Invalid FW Capability: 0x%x\n\0".as_ptr()) as *mut u8), fw_cap);
        },
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_fw_cap\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"FW Capability 0x%x is %s\n\0".as_ptr()) as *mut u8), fw_cap, (if (((is_supported) as i32)) != 0 { ((b"supported\0".as_ptr()) as *mut u8) } else { ((b"not supported\0".as_ptr()) as *mut u8) }));
    return is_supported;
}

// source line 821
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_audio_is_direct_link_supported(mut dev: *mut device) -> bool {
    let mut plat_priv: *mut cnss_plat_data = cnss_bus_dev_to_plat_priv(dev);
    let mut is_supported: bool = ((0 as i32)) != 0;
    if (!(!(plat_priv).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_audio_is_direct_link_supported\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"plat_priv not available to check audio direct link cap\n\0".as_ptr()) as *mut u8));
        return is_supported;
    }
    if ((cnss_get_audio_iommu_domain(plat_priv)) == ((0 as i32))) {
        is_supported = ((1 as i32)) != 0;
    }
    return is_supported;
}

// source line 845
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_ipa_wlan_shared_smmu_supported(mut dev: *mut device) -> bool {
    let mut plat_priv: *mut cnss_plat_data = cnss_bus_dev_to_plat_priv(dev);
    let mut ipa_wlan_smmu_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut cnss_iommu_group_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut ipa_iommu_group_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    if (!(!(plat_priv).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_ipa_wlan_shared_smmu_supported\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"plat_priv not available for IPA Shared CB cap\n\0".as_ptr()) as *mut u8));
        return ((0 as i32)) != 0;
    }
    ipa_wlan_smmu_node = of_find_compatible_node((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), ((b"qcom,ipa-smmu-wlan-cb\0".as_ptr()) as *const u8));
    if (!(!(ipa_wlan_smmu_node).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_ipa_wlan_shared_smmu_supported\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"ipa-smmu-wlan-cb not enabled\0".as_ptr()) as *mut u8));
        return ((0 as i32)) != 0;
    }
    ipa_iommu_group_node = of_parse_phandle(((ipa_wlan_smmu_node) as *const device_node), ((b"qcom,iommu-group\0".as_ptr()) as *const u8), (0 as i32));
    of_node_put(ipa_wlan_smmu_node);
    if (!(!(ipa_iommu_group_node).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_ipa_wlan_shared_smmu_supported\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unable to get ipa iommu group phandle\0".as_ptr()) as *mut u8));
        return ((0 as i32)) != 0;
    }
    of_node_put(ipa_iommu_group_node);
    cnss_iommu_group_node = of_parse_phandle((((*(dev)).of_node) as *const device_node), ((b"qcom,iommu-group\0".as_ptr()) as *const u8), (0 as i32));
    if (!(!(cnss_iommu_group_node).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_ipa_wlan_shared_smmu_supported\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unable to get cnss iommu group phandle\0".as_ptr()) as *mut u8));
        return ((0 as i32)) != 0;
    }
    of_node_put(cnss_iommu_group_node);
    if ((cnss_iommu_group_node) == (ipa_iommu_group_node)) {
        (*(plat_priv)).ipa_shared_cb_enable = ((1 as i32)) != 0;
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_ipa_wlan_shared_smmu_supported\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"CNSS and IPA share IOMMU group\0".as_ptr()) as *mut u8));
    } else {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_ipa_wlan_shared_smmu_supported\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"CNSS and IPA do not share IOMMU group\0".as_ptr()) as *mut u8));
    }
    return (*(plat_priv)).ipa_shared_cb_enable;
}

// source line 893
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_request_pm_qos(mut dev: *mut device, mut qos_val: u32) {
    let mut plat_priv: *mut cnss_plat_data = cnss_bus_dev_to_plat_priv(dev);
    if (!(!(plat_priv).is_null())) {
        return;
    }
    cpu_latency_qos_add_request((((&raw mut (*(plat_priv)).qos_request)) as *mut pm_qos_request), ((qos_val) as i32));
}

// source line 904
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_remove_pm_qos(mut dev: *mut device) {
    let mut plat_priv: *mut cnss_plat_data = cnss_bus_dev_to_plat_priv(dev);
    if (!(!(plat_priv).is_null())) {
        return;
    }
    cpu_latency_qos_remove_request((((&raw mut (*(plat_priv)).qos_request)) as *mut pm_qos_request));
}

// source line 915
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_set_host_param(mut dev: *mut device, mut param: *mut cnss_wlan_host_param) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    let mut data: *mut cnss_wlan_host_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_wlan_host_param);
    if (!(!(dev).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_host_param\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Invalid dev pointer\n\0".as_ptr()) as *mut u8));
        return ((22 as i32)).wrapping_neg();
    }
    plat_priv = cnss_bus_dev_to_plat_priv(dev);
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    if (!(!(param).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_host_param\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Invalid host_param pointer\n\0".as_ptr()) as *mut u8));
        return ((22 as i32)).wrapping_neg();
    }
    data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof((8u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof((8u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut cnss_wlan_host_param);
    if (!(!(data).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_host_param\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to allocate memory for host_param\n\0".as_ptr()) as *mut u8));
        return ((12 as i32)).wrapping_neg();
    }
    (*(data)).chip_name = ((kstrdup((*(param)).chip_name, (3264 as u32))) as *const u8);
    if (!(!((*(data)).chip_name).is_null())) {
        kfree(((data) as *const core::ffi::c_void));
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_host_param\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to allocate memory for chip_name\n\0".as_ptr()) as *mut u8));
        return ((12 as i32)).wrapping_neg();
    }
    if !((*(plat_priv)).host_param).is_null() {
        kfree((((*((*(plat_priv)).host_param)).chip_name) as *const core::ffi::c_void));
        kfree((((*(plat_priv)).host_param) as *const core::ffi::c_void));
    }
    (*(plat_priv)).host_param = data;
    return (0 as i32);
}

// source line 959
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_wlan_enable(mut dev: *mut device, mut config: *mut cnss_wlan_enable_cfg, mut mode: u32, mut host_version: *const u8) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    '__lbl_out: {
        '__lbl_skip_cfg: {
            ret = (0 as i32);
            if (!(!(dev).is_null())) {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlan_enable\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Invalid dev pointer\n\0".as_ptr()) as *mut u8));
                return ((22 as i32)).wrapping_neg();
            }
            plat_priv = cnss_bus_dev_to_plat_priv(dev);
            if (!(!(plat_priv).is_null())) {
                return ((19 as i32)).wrapping_neg();
            }
            if (((*(plat_priv)).device_id) == ((((62 as i32)) as u64))) {
                return (0 as i32);
            }
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                return (0 as i32);
            }
            if (((!(!(config).is_null()))) || ((!(!(host_version).is_null())))) {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlan_enable\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Invalid config or host_version pointer\n\0".as_ptr()) as *mut u8));
                return ((22 as i32)).wrapping_neg();
            }
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlan_enable\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Mode: %d, config: %pK, host_version: %s\n\0".as_ptr()) as *mut u8), mode, config, host_version);
            if ((((mode) == ((((3 as i32)) as u32)))) || (((mode) == ((((5 as i32)) as u32))))) {
                break '__lbl_skip_cfg;
            }
            if (((*(plat_priv)).device_id) == ((((4354 as i32)) as u64))) {
                (*(config)).send_msi_ce = ((1 as i32)) != 0;
            }
            ret = cnss_wlfw_wlan_cfg_send_sync(plat_priv, config, host_version);
            if (ret) != 0 {
                break '__lbl_out;
            }
        } // label: skip_cfg
        (*(plat_priv)).driver_mode = mode;
        if ((mode) == ((0 as u32))) {
            (*(plat_priv)).wlan_on_time_usec = cnss_get_monotonic_boottime_us();
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlan_enable\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Marked wlan_on_time_usec: %llu\n\0".as_ptr()) as *mut u8), (*(plat_priv)).wlan_on_time_usec);
        }
        ret = cnss_wlfw_wlan_mode_send_sync(plat_priv, mode);
    } // label: out
    return ret;
    0 as i32
}

// source line 1014
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_wlan_disable(mut dev: *mut device, mut mode: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    if (!(!(dev).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlan_disable\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Invalid dev pointer\n\0".as_ptr()) as *mut u8));
        return ((22 as i32)).wrapping_neg();
    }
    plat_priv = cnss_bus_dev_to_plat_priv(dev);
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    if (((*(plat_priv)).device_id) == ((((62 as i32)) as u64))) {
        return (0 as i32);
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        return (0 as i32);
    }
    if (((*(plat_priv)).driver_mode) == ((0 as u32))) {
        (*(plat_priv)).wlan_off_time_usec = cnss_get_monotonic_boottime_us();
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlan_disable\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Marked wlan_off_time_usec: %llu\n\0".as_ptr()) as *mut u8), (*(plat_priv)).wlan_off_time_usec);
    } else {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlan_disable\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Skip wlan_off_time_usec marking, driver_mode: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).driver_mode);
    }
    ret = cnss_wlfw_wlan_mode_send_sync(plat_priv, (((4 as i32)) as u32));
    cnss_bus_free_qdss_mem(plat_priv);
    return ret;
}

// source line 1057
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_iommu_map(mut domain: *mut iommu_domain, mut iova: u64, mut paddr: u64, mut size: u64, mut prot: i32) -> i32 {
    let mut gfp: u32 = (3264 as u32);
    if (((((((((preempt_count()) as u64)) & ((4278255360 as u64)))) != 0) || ((!(((((preempt_count()) == ((0 as i32)))) && ((!({ let mut _flags: u64 = 0 as u64;
{
    (1 as i32);
    _flags = arch_local_save_flags();
}
{ (1 as i32);
arch_irqs_disabled_flags(_flags) } }))))))))) || (({ {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(get_current())).rcu_read_lock_nesting)) as *mut i32)) as *const i32)) as *const i32) }) != 0)) {
        gfp = (2080 as u32);
    }
    return iommu_map(domain, iova, paddr, size, prot, gfp);
}

// source line 1069
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_audio_smmu_map(mut dev: *mut device, mut paddr: u64, mut iova: u64, mut size: u64) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = cnss_bus_dev_to_plat_priv(dev);
    let mut page_offset: u32 = 0 as u32;
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    if (!(!((*(plat_priv)).audio_iommu_domain).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (*(plat_priv)).is_audio_shared_iommu_group {
        return (0 as i32);
    }
    page_offset = ((((iova) & ((4095 as u64)))) as u32);
    if ((((((page_offset) as u64)).wrapping_add(size))) > ((4096 as u64))) {
        { let __old = size; let __nv = __old.wrapping_add((4096 as u64)); size = __nv; __nv };
    }
    { let __old = iova; let __nv = __old.wrapping_sub(((page_offset) as u64)); iova = __nv; __nv };
    { let __old = paddr; let __nv = __old.wrapping_sub(((page_offset) as u64)); paddr = __nv; __nv };
    return cnss_iommu_map((*(plat_priv)).audio_iommu_domain, iova, paddr, { let mut __y: u64 = (4096 as u64);
(({ let __a: u64 = ((size).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) }, (7 as i32));
}

// source line 1097
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_audio_smmu_unmap(mut dev: *mut device, mut iova: u64, mut size: u64) {
    let mut plat_priv: *mut cnss_plat_data = cnss_bus_dev_to_plat_priv(dev);
    let mut page_offset: u32 = 0 as u32;
    if (((((!(!(plat_priv).is_null()))) || ((!(!((*(plat_priv)).audio_iommu_domain).is_null()))))) || (((((*(plat_priv)).is_audio_shared_iommu_group) as i32)) != 0)) {
        return;
    }
    page_offset = ((((iova) & ((4095 as u64)))) as u32);
    if ((((((page_offset) as u64)).wrapping_add(size))) > ((4096 as u64))) {
        { let __old = size; let __nv = __old.wrapping_add((4096 as u64)); size = __nv; __nv };
    }
    { let __old = iova; let __nv = __old.wrapping_sub(((page_offset) as u64)); iova = __nv; __nv };
    iommu_unmap((*(plat_priv)).audio_iommu_domain, iova, { let mut __y: u64 = (4096 as u64);
(({ let __a: u64 = ((size).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) });
}

// source line 1117
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_get_fw_lpass_shared_mem(mut dev: *mut device, mut iova: *mut u64, mut size: *mut u64) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = cnss_bus_dev_to_plat_priv(dev);
    let mut i: u8 = 0 as u8;
    if (!(!(plat_priv).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(plat_priv)).fw_mem_seg_len))) { break '__kf_loop_1; }
            if ((((*((((&raw mut (*(plat_priv)).fw_mem)) as *mut cnss_fw_mem)).wrapping_offset((i) as isize))).r#type) == ((((11 as i32)) as u32))) {
                (*(iova)) = ((*((((&raw mut (*(plat_priv)).fw_mem)) as *mut cnss_fw_mem)).wrapping_offset((i) as isize))).pa;
                (*(size)) = ((*((((&raw mut (*(plat_priv)).fw_mem)) as *mut cnss_fw_mem)).wrapping_offset((i) as isize))).size;
                return (0 as i32);
            }
        }
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 1139
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_athdiag_read(mut dev: *mut device, mut offset: u32, mut mem_type: u32, mut data_len: u32, mut output: *mut u8) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        plat_priv = cnss_bus_dev_to_plat_priv(dev);
        ret = (0 as i32);
        if (!(!(plat_priv).is_null())) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_athdiag_read\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"plat_priv is NULL!\n\0".as_ptr()) as *mut u8));
            return ((22 as i32)).wrapping_neg();
        }
        if (((*(plat_priv)).device_id) == ((((62 as i32)) as u64))) {
            return (0 as i32);
        }
        if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_athdiag_read\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Invalid state for athdiag read: 0x%lx\n\0".as_ptr()) as *mut u8), (*(plat_priv)).driver_state);
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        ret = cnss_wlfw_athdiag_read_send_sync(plat_priv, offset, mem_type, data_len, output);
    } // label: out
    return ret;
    0 as i32
}

// source line 1168
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_athdiag_write(mut dev: *mut device, mut offset: u32, mut mem_type: u32, mut data_len: u32, mut input: *mut u8) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        plat_priv = cnss_bus_dev_to_plat_priv(dev);
        ret = (0 as i32);
        if (!(!(plat_priv).is_null())) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_athdiag_write\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"plat_priv is NULL!\n\0".as_ptr()) as *mut u8));
            return ((22 as i32)).wrapping_neg();
        }
        if (((*(plat_priv)).device_id) == ((((62 as i32)) as u64))) {
            return (0 as i32);
        }
        if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_athdiag_write\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Invalid state for athdiag write: 0x%lx\n\0".as_ptr()) as *mut u8), (*(plat_priv)).driver_state);
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        ret = cnss_wlfw_athdiag_write_send_sync(plat_priv, offset, mem_type, data_len, input);
    } // label: out
    return ret;
    0 as i32
}

// source line 1197
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_set_fw_log_mode(mut dev: *mut device, mut fw_log_mode: u8) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    if (!(!(dev).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_fw_log_mode\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Invalid dev pointer\n\0".as_ptr()) as *mut u8));
        return ((22 as i32)).wrapping_neg();
    }
    plat_priv = cnss_bus_dev_to_plat_priv(dev);
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    if (((*(plat_priv)).device_id) == ((((62 as i32)) as u64))) {
        return (0 as i32);
    }
    return cnss_wlfw_ini_send_sync(plat_priv, fw_log_mode);
}

// source line 1217
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_set_pcie_gen_speed(mut dev: *mut device, mut pcie_gen_speed: u8) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = cnss_bus_dev_to_plat_priv(dev);
    if (!(!(plat_priv).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!((*(plat_priv)).fw_pcie_gen_switch)) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_pcie_gen_speed\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Firmware does not support PCIe gen switch\n\0".as_ptr()) as *mut u8));
        return ((95 as i32)).wrapping_neg();
    }
    if ((((((pcie_gen_speed) as i32)) < ((1 as i32)))) || (((((pcie_gen_speed) as i32)) > ((3 as i32))))) {
        return ((22 as i32)).wrapping_neg();
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_pcie_gen_speed\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"WLAN provided PCIE gen speed: %d\n\0".as_ptr()) as *mut u8), ((pcie_gen_speed) as i32));
    (*(plat_priv)).pcie_gen_speed = pcie_gen_speed;
    return (0 as i32);
}

// source line 1239
unsafe extern "C" fn cnss_is_aux_support_enabled(mut plat_priv: *mut cnss_plat_data) -> bool {
    match (((*(plat_priv)).device_id) as i128) {
        4366 | 4370 | 4369 => '__kf_sw_1: {
            if (!((*(plat_priv)).fw_aux_uc_support)) {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_is_aux_support_enabled\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"FW does not support aux uc capability\n\0".as_ptr()) as *mut u8));
                return ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_is_aux_support_enabled\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Host does not support aux uc capability\n\0".as_ptr()) as *mut u8));
            return ((0 as i32)) != 0;
        },
    }
    return ((1 as i32)) != 0;
}

// source line 1258
unsafe extern "C" fn cnss_fw_mem_ready_hdlr(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut board_id: u32 = 0 as u32;
    '__lbl_out: {
        ret = (0 as i32);
        if (!(!(plat_priv).is_null())) {
            return ((19 as i32)).wrapping_neg();
        }
        set_bit((((1 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
        ret = cnss_wlfw_tgt_cap_send_sync(plat_priv);
        if (ret) != 0 {
            break '__lbl_out;
        }
        if (((*(plat_priv)).board_id_src) == ((((1 as i32)) as u32))) {
            if (!((cnss_bus_lookup_board_id(plat_priv, (((&raw mut (board_id))) as *mut u32))) != 0)) {
                ((*(plat_priv)).board_info).board_id = board_id;
            } else {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_fw_mem_ready_hdlr\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to get board-id from PCIe config space\n\0".as_ptr()) as *mut u8));
            }
        }
        if (((*(plat_priv)).device_id) == ((((4369 as i32)) as u64))) {
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((31 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((31 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                cnss_bus_load_tme_opt_file(plat_priv, (1 as i32));
                cnss_wlfw_tme_opt_file_dnld_send_sync(plat_priv, (1 as i32));
                clear_bit((((31 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
            }
            ret = cnss_bus_load_sku_license(plat_priv);
            if (!((ret) != 0)) {
                cnss_wlfw_soft_sku_dnld_send_sync(plat_priv);
            }
        }
        if ((*(plat_priv)).hds_enabled) != 0 {
            ret = cnss_wlfw_bdf_dnld_send_sync(plat_priv, (((6 as i32)) as u32));
            if ((ret) == (((112 as i32)).wrapping_neg())) {
                break '__lbl_out;
            }
        }
        cnss_wlfw_bdf_dnld_send_sync(plat_priv, (((4 as i32)) as u32));
        if (((*(plat_priv)).device_id) == ((((4354 as i32)) as u64))) {
            ((*(plat_priv)).ctrl_params).bdf_type = (0 as u32);
        }
        ret = cnss_wlfw_bdf_dnld_send_sync(plat_priv, ((*(plat_priv)).ctrl_params).bdf_type);
        if (ret) != 0 {
            break '__lbl_out;
        }
        (*(plat_priv)).bdf_dnld_fail_count = (0 as u32);
        if (((*(plat_priv)).device_id) == ((((4354 as i32)) as u64))) {
            return (0 as i32);
        }
        ret = cnss_bus_load_m3(plat_priv);
        if (ret) != 0 {
            break '__lbl_out;
        }
        ret = cnss_wlfw_m3_dnld_send_sync(plat_priv);
        if (ret) != 0 {
            break '__lbl_out;
        }
        if cnss_is_aux_support_enabled(plat_priv) {
            ret = cnss_bus_load_aux(plat_priv);
            if (ret) != 0 {
                break '__lbl_out;
            }
            ret = cnss_wlfw_aux_dnld_send_sync(plat_priv);
            if (ret) != 0 {
                break '__lbl_out;
            }
        }
        cnss_wlfw_qdss_dnld_send_sync(plat_priv);
        clear_bit((((30 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
        return (0 as i32);
    } // label: out
    return ret;
    0 as i32
}

// source line 1344
unsafe extern "C" fn cnss_request_antenna_sharing(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        ret = (0 as i32);
        if (!(((*(plat_priv)).antenna) != 0)) {
            ret = cnss_wlfw_antenna_switch_send_sync(plat_priv);
            if (ret) != 0 {
                break '__lbl_out;
            }
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((13 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((13 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            ret = coex_antenna_switch_to_wlan_send_sync_msg(plat_priv);
            if (ret) != 0 {
                break '__lbl_out;
            }
        }
        ret = cnss_wlfw_antenna_grant_send_sync(plat_priv);
        if (ret) != 0 {
            break '__lbl_out;
        }
        return (0 as i32);
    } // label: out
    return ret;
    0 as i32
}

// source line 1370
unsafe extern "C" fn cnss_release_antenna_sharing(mut plat_priv: *mut cnss_plat_data) {
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((13 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((13 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        coex_antenna_switch_to_mdm_send_sync_msg(plat_priv);
    }
}

// source line 1376
unsafe extern "C" fn cnss_setup_dms_mac(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut i: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut cfg: *mut cnss_plat_ipc_daemon_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_ipc_daemon_config);
    let mut __ret_warn_on: i32 = 0 as i32;
    let mut __ret_warn_on__1: i32 = 0 as i32;
    '__lbl_qmi_send: {
        ret = (0 as i32);
        ret = cnss_qmi_get_dms_mac(plat_priv);
        if ((((ret) == ((0 as i32)))) && ((((*(plat_priv)).dms).mac_valid) != 0)) {
            break '__lbl_qmi_send;
        }
        if ((*(plat_priv)).use_nv_mac) != 0 {
            cfg = cnss_plat_ipc_qmi_daemon_config();
            if !(cfg).is_null() {
                if (!(((*(cfg)).dms_mac_addr_supported) != 0)) {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_setup_dms_mac\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"DMS MAC address not supported\n\0".as_ptr()) as *mut u8));
                    {
                        {
                            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_setup_dms_mac\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"ASSERT at line %d\n\0".as_ptr()) as *mut u8), (1395 as i32));
                            { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_cnss2_main_2();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                }
            }
            {
                i = (0 as u32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((((200 as i32)) as u32)))) { break '__kf_loop_1; }
                    if (((*(plat_priv)).dms).mac_valid) != 0 {
                        break '__kf_loop_1;
                    }
                    ret = cnss_qmi_get_dms_mac(plat_priv);
                    if ((ret) == ((0 as i32))) {
                        break '__kf_loop_1;
                    }
                    msleep((((50 as i32)) as u32));
                }
            }
            if (!((((*(plat_priv)).dms).mac_valid) != 0)) {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_setup_dms_mac\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unable to get MAC from DMS after retries\n\0".as_ptr()) as *mut u8));
                {
                    {
                        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_setup_dms_mac\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"ASSERT at line %d\n\0".as_ptr()) as *mut u8), (1410 as i32));
                        { let mut __ret_warn_on__1: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on__1) != 0) {
    __kabi_asm_cnss2_main_3();
}
((core::hint::unlikely((__ret_warn_on__1) != 0)) as i64) };
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
        }
    } // label: qmi_send
    if (((*(plat_priv)).dms).mac_valid) != 0 {
        ret = cnss_wlfw_wlan_mac_req_send_sync(plat_priv, (((&raw mut ((*(plat_priv)).dms).mac)) as *mut u8), (((6 as u64)) as u32));
    }
    return ret;
    0 as i32
}

// source line 1423
unsafe extern "C" fn cnss_cal_db_mem_update(mut plat_priv: *mut cnss_plat_data, mut op: u32, mut size: *mut u32, mut rddm_seg: *mut *mut u8, mut rddm_entries: u32, mut rddm_seg_len: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut timeout: u32 = cnss_get_timeout(plat_priv, (((7 as i32)) as u32));
    let mut client_id: i32 = (1 as i32);
    if ((((op) == ((((1 as i32)) as u32)))) || (((op) == ((0 as u32))))) {
        if (!((*(plat_priv)).cbc_file_download)) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_cal_db_mem_update\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"CAL DB file not required as per BDF\n\0".as_ptr()) as *mut u8));
            return (0 as i32);
        }
        if (((!(!((*(plat_priv)).cal_mem).is_null()))) || ((!(!((*((*(plat_priv)).cal_mem)).va).is_null())))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_cal_db_mem_update\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"CAL DB Memory not setup for FW\n\0".as_ptr()) as *mut u8));
            return ((22 as i32)).wrapping_neg();
        }
    }
    if (((*(size))) == ((0 as u32))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_cal_db_mem_update\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Invalid cal file size\n\0".as_ptr()) as *mut u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((21 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((21 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_cal_db_mem_update\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Waiting for CNSS Daemon connection\n\0".as_ptr()) as *mut u8));
        ret = ((wait_for_completion_timeout((((&raw mut (*(plat_priv)).daemon_connected)) as *mut completion), msecs_to_jiffies(timeout))) as i32);
        if (!((ret) != 0)) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_cal_db_mem_update\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Daemon not yet connected\n\0".as_ptr()) as *mut u8));
            {
                {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_cal_db_mem_update\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"ASSERT at line %d\n\0".as_ptr()) as *mut u8), (1455 as i32));
                    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_cnss2_main_4();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                }
            }
            return ret;
        }
    }
    match ((op) as i128) {
        1 => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_cal_db_mem_update\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Initiating Calibration file download to mem\n\0".as_ptr()) as *mut u8));
            ret = cnss_plat_ipc_qmi_file_download(client_id, ((b"wlfw_cal_db.bin\0".as_ptr()) as *mut u8), (((*((*(plat_priv)).cal_mem)).va) as *mut u8), size, rddm_seg, rddm_entries, rddm_seg_len);
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_cal_db_mem_update\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Initiating Calibration mem upload to file\n\0".as_ptr()) as *mut u8));
            ret = cnss_plat_ipc_qmi_file_upload(client_id, ((b"wlfw_cal_db.bin\0".as_ptr()) as *mut u8), (((*((*(plat_priv)).cal_mem)).va) as *mut u8), (*(size)), rddm_seg, rddm_entries, rddm_seg_len);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_cal_db_mem_update\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Download CalDB/RDDM reuse data to mem\n\0".as_ptr()) as *mut u8));
            ret = cnss_plat_ipc_qmi_file_download(client_id, ((b"caldb_rddm_reuse.bin\0".as_ptr()) as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), size, rddm_seg, rddm_entries, rddm_seg_len);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_cal_db_mem_update\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Upload CalDB/RDDM reuse data to file\n\0".as_ptr()) as *mut u8));
            ret = cnss_plat_ipc_qmi_file_upload(client_id, ((b"caldb_rddm_reuse.bin\0".as_ptr()) as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (*(size)), rddm_seg, rddm_entries, rddm_seg_len);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return ((22 as i32)).wrapping_neg();
        },
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_cal_db_mem_update\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Op %d with size %d, ret = %d\n\0".as_ptr()) as *mut u8), op, (*(size)), ret);
    return ret;
}

// source line 1511
unsafe extern "C" fn cnss_cal_mem_upload_to_file(mut plat_priv: *mut cnss_plat_data) -> i32 {
    if (!(!((*(plat_priv)).cal_mem).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_cal_mem_upload_to_file\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"CAL DB Memory not setup for FW\n\0".as_ptr()) as *mut u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(plat_priv)).cal_file_size) as u64)) > ((*((*(plat_priv)).cal_mem)).size)) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_cal_mem_upload_to_file\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Cal file size is larger than Cal DB Mem size\n\0".as_ptr()) as *mut u8));
        return ((22 as i32)).wrapping_neg();
    }
    return cnss_cal_db_mem_update(plat_priv, (0 as u32), (((&raw mut (*(plat_priv)).cal_file_size)) as *mut u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut u8), (0 as u32), (0 as u32));
}

// source line 1526
#[inline(always)]
unsafe extern "C" fn cnss_is_caldb_present(mut plat_priv: *mut cnss_plat_data) -> bool {
    let mut fw_mem: *mut cnss_fw_mem = (((&raw mut (*(plat_priv)).fw_mem)) as *mut cnss_fw_mem);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(plat_priv)).fw_mem_seg_len))) { break '__kf_loop_1; }
            if ((((((*(fw_mem).wrapping_offset((i) as isize))).r#type) == ((((4 as i32)) as u32)))) || (((((*(fw_mem).wrapping_offset((i) as isize))).r#type) == ((((12 as i32)) as u32))))) {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_is_caldb_present\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"CalDB memory present\n\0".as_ptr()) as *mut u8));
                return ((1 as i32)) != 0;
            }
        }
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_is_caldb_present\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"CalDB memory not present\n\0".as_ptr()) as *mut u8));
    return ((0 as i32)) != 0;
}

// source line 1544
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_caldb_rddm_reuse(mut plat_priv: *mut cnss_plat_data, mut save: bool) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((!(cnss_is_caldb_present(plat_priv)))) && (((((*(plat_priv)).recovery_enabled) as i32)) != 0)) {
        let mut rddm_seg: *mut *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut u8);
        let mut rddm_entries: u32 = (0 as u32);
        let mut rddm_seg_len: u32 = (0 as u32);
        let mut caldb_len: u32 = (*(plat_priv)).cal_file_size;
        let mut remaining: u32 = 0 as u32;
        let mut clear_len: u32 = 0 as u32;
        let mut i: i32 = 0 as i32;
        rddm_seg = cnss_bus_collect_rddm_seg_info(plat_priv, (((&raw mut (rddm_entries))) as *mut u32), (((&raw mut (rddm_seg_len))) as *mut u32));
        if (!(!(rddm_seg).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (rddm_entries))) { break '__kf_loop_1; }
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_caldb_rddm_reuse\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"[%d] 0x%p - 0x%x\n\0".as_ptr()) as *mut u8), i, (*(rddm_seg).wrapping_offset((i) as isize)), rddm_seg_len);
            }
        }
        if (!((caldb_len) != 0)) {
            caldb_len = ((rddm_seg_len).wrapping_mul(rddm_entries));
        }
        ret = cnss_cal_db_mem_update(plat_priv, (((if (((save) as i32)) != 0 { (2 as i32) } else { (3 as i32) })) as u32), (((&raw mut (caldb_len))) as *mut u32), rddm_seg, rddm_entries, rddm_seg_len);
        if (((!(save))) && (((ret) != ((0 as i32))))) {
            remaining = (*(plat_priv)).cal_file_size;
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((((i) as u32)) < (rddm_entries))) && (((remaining) > ((0 as u32)))))) { break '__kf_loop_2; }
                    if (!(!((*(rddm_seg).wrapping_offset((i) as isize))).is_null())) {
                        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_caldb_rddm_reuse\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"rddm_seg[%d] NULL, stop clearing, remaining=%u\n\0".as_ptr()) as *mut u8), i, remaining);
                        break '__kf_loop_2;
                    }
                    clear_len = { let mut __UNIQUE_ID_x__791: u32 = remaining;
let mut __UNIQUE_ID_y__792: u32 = rddm_seg_len;
{
    {
    }
}
(if ((__UNIQUE_ID_x__791) < (__UNIQUE_ID_y__792)) { __UNIQUE_ID_x__791 } else { __UNIQUE_ID_y__792 }) };
                    memset((((*(rddm_seg).wrapping_offset((i) as isize))) as *mut core::ffi::c_void), (0 as i32), ((clear_len) as u64));
                    { let __old = remaining; let __nv = __old.wrapping_sub(clear_len); remaining = __nv; __nv };
                }
            }
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_caldb_rddm_reuse\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"CalDB RDDM reuse DL incomplete, ret=%d, cal_file_size=%d\n\0".as_ptr()) as *mut u8), ret, (*(plat_priv)).cal_file_size);
        }
        vfree(((rddm_seg) as *const core::ffi::c_void));
    }
    return ret;
}

// source line 1608
unsafe extern "C" fn cnss_cal_file_download_to_mem(mut plat_priv: *mut cnss_plat_data, mut cal_file_size: *mut u32) -> i32 {
    if (!(!((*(plat_priv)).cal_mem).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_cal_file_download_to_mem\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"CAL DB Memory not setup for FW\n\0".as_ptr()) as *mut u8));
        return ((22 as i32)).wrapping_neg();
    }
    (*(cal_file_size)) = (((*((*(plat_priv)).cal_mem)).size) as u32);
    return cnss_cal_db_mem_update(plat_priv, (((1 as i32)) as u32), cal_file_size, (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut u8), (0 as u32), (0 as u32));
}

// source line 1625
unsafe extern "C" fn cnss_fw_ready_hdlr(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut cal_file_size: u32 = 0 as u32;
    '__lbl_out: {
        '__lbl_shutdown: {
            ret = (0 as i32);
            cal_file_size = (0 as u32);
            if (!(!(plat_priv).is_null())) {
                return ((19 as i32)).wrapping_neg();
            }
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((16 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((16 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_fw_ready_hdlr\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Reboot is in progress, ignore FW ready\n\0".as_ptr()) as *mut u8));
                return ((22 as i32)).wrapping_neg();
            }
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_fw_ready_hdlr\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Processing FW Init Done..\n\0".as_ptr()) as *mut u8));
            cnss_timer_delete((((&raw mut (*(plat_priv)).fw_boot_timer)) as *mut timer_list));
            set_bit((((2 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
            clear_bit((((11 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
            cnss_wlfw_send_pcie_gen_speed_sync(plat_priv);
            cnss_send_subsys_restart_level_msg(plat_priv);
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((10 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((10 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                clear_bit((((10 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
                clear_bit((((9 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
            }
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((5 as i32)) as u64), (((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((5 as i32)) as u64), (((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                ret = cnss_wlfw_wlan_mode_send_sync(plat_priv, (((3 as i32)) as u32));
            } else {
                if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                    cnss_request_antenna_sharing(plat_priv);
                    cnss_cal_file_download_to_mem(plat_priv, (((&raw mut (cal_file_size))) as *mut u32));
                    cnss_wlfw_cal_report_req_send_sync(plat_priv, cal_file_size);
                    (*(plat_priv)).cal_time = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
                    ret = cnss_wlfw_wlan_mode_send_sync(plat_priv, (((7 as i32)) as u32));
                } else {
                    ret = cnss_setup_dms_mac(plat_priv);
                    ret = cnss_bus_call_driver_probe(plat_priv);
                }
            }
            if (((ret) != 0) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((11 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((11 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                break '__lbl_out;
            } else {
                if (ret) != 0 {
                    break '__lbl_shutdown;
                }
            }
            cnss_vreg_unvote_type(plat_priv, (0 as u32));
            return (0 as i32);
        } // label: shutdown
        cnss_bus_dev_shutdown(plat_priv);
        clear_bit((((2 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
        clear_bit((((1 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
    } // label: out
    return ret;
    0 as i32
}

// source line 1685
unsafe extern "C" fn cnss_driver_event_to_str(mut r#type: u32) -> *mut u8 {
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            return ((b"SERVER_ARRIVE\0".as_ptr()) as *mut u8);
        },
        1 => '__kf_sw_1: {
            return ((b"SERVER_EXIT\0".as_ptr()) as *mut u8);
        },
        2 => '__kf_sw_1: {
            return ((b"REQUEST_MEM\0".as_ptr()) as *mut u8);
        },
        3 => '__kf_sw_1: {
            return ((b"FW_MEM_READY\0".as_ptr()) as *mut u8);
        },
        4 => '__kf_sw_1: {
            return ((b"FW_READY\0".as_ptr()) as *mut u8);
        },
        5 => '__kf_sw_1: {
            return ((b"COLD_BOOT_CAL_START\0".as_ptr()) as *mut u8);
        },
        6 => '__kf_sw_1: {
            return ((b"COLD_BOOT_CAL_DONE\0".as_ptr()) as *mut u8);
        },
        7 => '__kf_sw_1: {
            return ((b"REGISTER_DRIVER\0".as_ptr()) as *mut u8);
        },
        8 => '__kf_sw_1: {
            return ((b"UNREGISTER_DRIVER\0".as_ptr()) as *mut u8);
        },
        9 => '__kf_sw_1: {
            return ((b"RECOVERY\0".as_ptr()) as *mut u8);
        },
        10 => '__kf_sw_1: {
            return ((b"FORCE_FW_ASSERT\0".as_ptr()) as *mut u8);
        },
        11 => '__kf_sw_1: {
            return ((b"POWER_UP\0".as_ptr()) as *mut u8);
        },
        12 => '__kf_sw_1: {
            return ((b"POWER_DOWN\0".as_ptr()) as *mut u8);
        },
        13 => '__kf_sw_1: {
            return ((b"IDLE_RESTART\0".as_ptr()) as *mut u8);
        },
        14 => '__kf_sw_1: {
            return ((b"IDLE_SHUTDOWN\0".as_ptr()) as *mut u8);
        },
        15 => '__kf_sw_1: {
            return ((b"IMS_WFC_CALL_IND\0".as_ptr()) as *mut u8);
        },
        16 => '__kf_sw_1: {
            return ((b"WLFW_TWC_CFG_IND\0".as_ptr()) as *mut u8);
        },
        17 => '__kf_sw_1: {
            return ((b"QDSS_TRACE_REQ_MEM\0".as_ptr()) as *mut u8);
        },
        18 => '__kf_sw_1: {
            return ((b"FW_MEM_FILE_SAVE\0".as_ptr()) as *mut u8);
        },
        19 => '__kf_sw_1: {
            return ((b"QDSS_TRACE_FREE\0".as_ptr()) as *mut u8);
        },
        20 => '__kf_sw_1: {
            return ((b"QDSS_TRACE_REQ_DATA\0".as_ptr()) as *mut u8);
        },
        21 => '__kf_sw_1: {
            return ((b"RESUME_POST_SOL\0".as_ptr()) as *mut u8);
        },
        22 => '__kf_sw_1: {
            return ((b"XO_TRIM_IND\0".as_ptr()) as *mut u8);
        },
        23 => '__kf_sw_1: {
            return ((b"XDUMP_BT_ARRIVAL\0".as_ptr()) as *mut u8);
        },
        24 => '__kf_sw_1: {
            return ((b"XDUMP_BT_OVER_WL_REQ\0".as_ptr()) as *mut u8);
        },
        25 => '__kf_sw_1: {
            return ((b"CALDB_RDDM_SAVE\0".as_ptr()) as *mut u8);
        },
        26 => '__kf_sw_1: {
            return ((b"CALDB_RDDM_RESTORE\0".as_ptr()) as *mut u8);
        },
        27 => '__kf_sw_1: {
            return ((b"EVENT_MAX\0".as_ptr()) as *mut u8);
        },
        _ => {}
    }
    return ((b"UNKNOWN\0".as_ptr()) as *mut u8);
}

// source line 1749
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_driver_event_post(mut plat_priv: *mut cnss_plat_data, mut r#type: u32, mut flags: u32, mut data: *mut core::ffi::c_void) -> i32 {
    let mut event: *mut cnss_driver_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_driver_event);
    let mut irq_flags: u64 = 0 as u64;
    let mut gfp: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut _flags: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        gfp = (((3264 as u32)) as i32);
        ret = (0 as i32);
        if (!(!(plat_priv).is_null())) {
            return ((19 as i32)).wrapping_neg();
        }
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_driver_event_post\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Posting event: %s(%d)%s, state: 0x%lx flags: 0x%0x\n\0".as_ptr()) as *mut u8), cnss_driver_event_to_str(r#type), r#type, (if (flags) != 0 { ((b"-sync\0".as_ptr()) as *mut u8) } else { ((b"\0".as_ptr()) as *mut u8) }), (*(plat_priv)).driver_state, flags);
        if ((r#type) >= ((((27 as i32)) as u32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_driver_event_post\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Invalid Event type: %d, can't post\0".as_ptr()) as *mut u8), r#type);
            return ((22 as i32)).wrapping_neg();
        }
        if (((((((preempt_count()) as u64)) & ((4278255360 as u64)))) != 0) || (((({ let mut _flags: u64 = 0 as u64;
{
    (1 as i32);
    _flags = arch_local_save_flags();
}
{ (1 as i32);
arch_irqs_disabled_flags(_flags) } }) as i32)) != 0)) {
            gfp = (((2080 as u32)) as i32);
        }
        event = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((72u64), ((gfp) as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((72u64), ((gfp) as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut cnss_driver_event);
        if (!(!(event).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        cnss_pm_stay_awake(plat_priv);
        (*(event)).r#type = r#type;
        (*(event)).data = data;
        init_completion((((&raw mut (*(event)).complete)) as *mut completion));
        (*(event)).ret = (2989 as i32);
        (*(event)).sync = (!((!((((((flags) as u64)) & ((1 as u64)))) != 0))));
        {
            {
                (1 as i32);
                irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(plat_priv)).event_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        list_add_tail((((&raw mut (*(event)).list)) as *mut list_head), (((&raw mut (*(plat_priv)).event_list)) as *mut list_head));
        spin_unlock_irqrestore((((&raw mut (*(plat_priv)).event_lock)) as *mut spinlock), irq_flags);
        queue_work((*(plat_priv)).event_wq, (((&raw mut (*(plat_priv)).event_work)) as *mut work_struct));
        if (!((((((flags) as u64)) & ((1 as u64)))) != 0)) {
            break '__lbl_out;
        }
        if (((((flags) as u64)) & ((4 as u64)))) != 0 {
            wait_for_completion((((&raw mut (*(event)).complete)) as *mut completion));
        } else {
            if (((((flags) as u64)) & ((2 as u64)))) != 0 {
                ret = wait_for_completion_killable((((&raw mut (*(event)).complete)) as *mut completion));
            } else {
                ret = wait_for_completion_interruptible((((&raw mut (*(event)).complete)) as *mut completion));
            }
        }
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_driver_event_post\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Completed event: %s(%d), state: 0x%lx, ret: %d/%d\n\0".as_ptr()) as *mut u8), cnss_driver_event_to_str(r#type), r#type, (*(plat_priv)).driver_state, ret, (*(event)).ret);
        {
            {
                (1 as i32);
                irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(plat_priv)).event_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        if ((((ret) == (((512 as i32)).wrapping_neg()))) && ((((*(event)).ret) == ((2989 as i32))))) {
            (*(event)).sync = ((0 as i32)) != 0;
            spin_unlock_irqrestore((((&raw mut (*(plat_priv)).event_lock)) as *mut spinlock), irq_flags);
            ret = ((4 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        spin_unlock_irqrestore((((&raw mut (*(plat_priv)).event_lock)) as *mut spinlock), irq_flags);
        ret = (*(event)).ret;
        kfree(((event) as *const core::ffi::c_void));
    } // label: out
    cnss_pm_relax(plat_priv);
    return ret;
    0 as i32
}

// source line 1828
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_get_timeout(mut plat_priv: *mut cnss_plat_data, mut timeout_type: u32) -> u32 {
    let mut qmi_timeout: u32 = cnss_get_qmi_timeout(plat_priv);
    match ((timeout_type) as i128) {
        0 => '__kf_sw_1: {
            return qmi_timeout;
        },
        1 => '__kf_sw_1: {
            return ((qmi_timeout) << (((2 as i32)) as u32));
        },
        2 => '__kf_sw_1: {
            return ((((qmi_timeout).wrapping_add((((90000 as i32)) as u32)))).wrapping_mul((((5 as i32)) as u32)));
        },
        3 => '__kf_sw_1: {
            return ((qmi_timeout).wrapping_add((((120000 as i32)) as u32)));
        },
        4 => '__kf_sw_1: {
            return ((((qmi_timeout) << (((1 as i32)) as u32))).wrapping_add((((60000 as i32)) as u32)));
        },
        5 => '__kf_sw_1: {
            return (((20000 as i32)) as u32);
        },
        6 => '__kf_sw_1: {
            return (((60000 as i32)) as u32);
        },
        7 => '__kf_sw_1: {
            return ((qmi_timeout).wrapping_add((((30000 as i32)) as u32)));
        },
        8 => '__kf_sw_1: {
            return ((qmi_timeout).wrapping_add((((65000 as i32)) as u32)));
        },
        _ => '__kf_sw_1: {
            return qmi_timeout;
        },
    }
    0 as u32
}

// source line 1871
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_get_boot_timeout(mut dev: *mut device) -> u32 {
    let mut plat_priv: *mut cnss_plat_data = cnss_bus_dev_to_plat_priv(dev);
    if (!(!(plat_priv).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_boot_timeout\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"plat_priv is NULL\n\0".as_ptr()) as *mut u8));
        return (0 as u32);
    }
    return cnss_get_timeout(plat_priv, (0 as u32));
}

// source line 1884
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_power_up(mut dev: *mut device) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    let mut timeout: u32 = 0 as u32;
    '__lbl_out: {
        ret = (0 as i32);
        plat_priv = cnss_bus_dev_to_plat_priv(dev);
        if (!(!(plat_priv).is_null())) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_power_up\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"plat_priv is NULL\n\0".as_ptr()) as *mut u8));
            return ((19 as i32)).wrapping_neg();
        }
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_power_up\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Powering up device\n\0".as_ptr()) as *mut u8));
        ret = cnss_driver_event_post(plat_priv, (((11 as i32)) as u32), (((1 as u64)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        if (ret) != 0 {
            break '__lbl_out;
        }
        if (((*(plat_priv)).device_id) == ((((62 as i32)) as u64))) {
            break '__lbl_out;
        }
        timeout = cnss_get_timeout(plat_priv, (((1 as i32)) as u32));
        reinit_completion((((&raw mut (*(plat_priv)).power_up_complete)) as *mut completion));
        ret = ((wait_for_completion_timeout((((&raw mut (*(plat_priv)).power_up_complete)) as *mut completion), msecs_to_jiffies(timeout))) as i32);
        if (!((ret) != 0)) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_power_up\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Timeout (%ums) waiting for power up to complete\n\0".as_ptr()) as *mut u8), timeout);
            ret = ((11 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        return (0 as i32);
    } // label: out
    return ret;
    0 as i32
}

// source line 1925
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_power_down(mut dev: *mut device) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = cnss_bus_dev_to_plat_priv(dev);
    if (!(!(plat_priv).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_power_down\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"plat_priv is NULL\n\0".as_ptr()) as *mut u8));
        return ((19 as i32)).wrapping_neg();
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_power_down\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Powering down device\n\0".as_ptr()) as *mut u8));
    return cnss_driver_event_post(plat_priv, (((12 as i32)) as u32), (((1 as u64)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 1942
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_set_bmps(mut dev: *mut device, mut disable: bool) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = cnss_bus_dev_to_plat_priv(dev);
    if (!(!(plat_priv).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_bmps\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"plat_priv is NULL\n\0".as_ptr()) as *mut u8));
        return ((19 as i32)).wrapping_neg();
    }
    return cnss_wlfw_bmps_ctrl_send_sync(plat_priv, disable);
}

// source line 1955
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_idle_restart(mut dev: *mut device) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    let mut timeout: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut __ret_warn_on: i32 = 0 as i32;
    '__lbl_out: {
        plat_priv = cnss_bus_dev_to_plat_priv(dev);
        ret = (0 as i32);
        if (!(!(plat_priv).is_null())) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_idle_restart\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"plat_priv is NULL\n\0".as_ptr()) as *mut u8));
            return ((19 as i32)).wrapping_neg();
        }
        if (!((mutex_trylock((((&raw mut (*(plat_priv)).driver_ops_lock)) as *mut mutex))) != 0)) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_idle_restart\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Another driver operation is in progress, ignore idle restart\n\0".as_ptr()) as *mut u8));
            return ((16 as i32)).wrapping_neg();
        }
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_idle_restart\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Doing idle restart\n\0".as_ptr()) as *mut u8));
        reinit_completion((((&raw mut (*(plat_priv)).power_up_complete)) as *mut completion));
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((16 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((16 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_idle_restart\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Reboot or shutdown is in progress, ignore idle restart\n\0".as_ptr()) as *mut u8));
            ret = ((108 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        ret = cnss_driver_event_post(plat_priv, (((13 as i32)) as u32), (((3 as u64)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        if ((((ret) == (((4 as i32)).wrapping_neg()))) && ((((*(plat_priv)).device_id) != ((((62 as i32)) as u64))))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_idle_restart\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Idle restart has been interrupted but device power up is still in progress\0".as_ptr()) as *mut u8));
        } else {
            if (ret) != 0 {
                break '__lbl_out;
            }
        }
        if (((*(plat_priv)).device_id) == ((((62 as i32)) as u64))) {
            ret = cnss_bus_call_driver_probe(plat_priv);
            break '__lbl_out;
        }
        timeout = cnss_get_timeout(plat_priv, (((2 as i32)) as u32));
        ret = ((wait_for_completion_timeout((((&raw mut (*(plat_priv)).power_up_complete)) as *mut completion), msecs_to_jiffies(timeout))) as i32);
        if ((*(plat_priv)).power_up_error) != 0 {
            ret = (*(plat_priv)).power_up_error;
            clear_bit((((6 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_idle_restart\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Power up error:%d, exiting\n\0".as_ptr()) as *mut u8), (*(plat_priv)).power_up_error);
            break '__lbl_out;
        }
        if (!((ret) != 0)) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_idle_restart\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"fatal: Timeout (%ums) waiting for idle restart to complete\n\0".as_ptr()) as *mut u8), timeout);
            ret = ((110 as i32)).wrapping_neg();
            cnss_power_down(dev);
            {
                {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_idle_restart\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"ASSERT at line %d\n\0".as_ptr()) as *mut u8), (2013 as i32));
                    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_cnss2_main_5();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                }
            }
            break '__lbl_out;
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((16 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((16 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_idle_restart\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Reboot or shutdown is in progress, ignore idle restart\n\0".as_ptr()) as *mut u8));
            cnss_timer_delete((((&raw mut (*(plat_priv)).fw_boot_timer)) as *mut timer_list));
            ret = ((108 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((9 as i32)) as u64), (((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((9 as i32)) as u64), (((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_idle_restart\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"DRV is disabled\n\0".as_ptr()) as *mut u8));
            cnss_bus_disable_mhi_satellite_cfg(plat_priv);
        }
        mutex_unlock((((&raw mut (*(plat_priv)).driver_ops_lock)) as *mut mutex));
        return (0 as i32);
    } // label: out
    mutex_unlock((((&raw mut (*(plat_priv)).driver_ops_lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 2043
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_idle_shutdown(mut dev: *mut device) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = cnss_bus_dev_to_plat_priv(dev);
    if (!(!(plat_priv).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_idle_shutdown\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"plat_priv is NULL\n\0".as_ptr()) as *mut u8));
        return ((19 as i32)).wrapping_neg();
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((15 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((15 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_idle_shutdown\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"System suspend or resume in progress, ignore idle shutdown\n\0".as_ptr()) as *mut u8));
        return ((11 as i32)).wrapping_neg();
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_idle_shutdown\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Doing idle shutdown\n\0".as_ptr()) as *mut u8));
    if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((9 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((9 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((11 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((11 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_idle_shutdown\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Recovery in progress. Ignore IDLE Shutdown\n\0".as_ptr()) as *mut u8));
        return ((16 as i32)).wrapping_neg();
    }
    return cnss_driver_event_post(plat_priv, (((14 as i32)) as u32), (((3 as u64)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 2080
unsafe extern "C" fn cnss_xo_trim_init(mut plat_priv: *mut cnss_plat_data) {
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut xo_trim_conf: *mut cnss_xo_trim_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_xo_trim_config);
    dev = (((&raw mut (*((*(plat_priv)).plat_dev)).dev)) as *mut device);
    xo_trim_conf = (((&raw mut (*(plat_priv)).xo_trim_conf)) as *mut cnss_xo_trim_config);
    (*(xo_trim_conf)).xo_calib_reg = devm_nvmem_cell_get(dev, ((b"xo_calib_reg\0".as_ptr()) as *const u8));
    if __kforge_is_err((((*(xo_trim_conf)).xo_calib_reg) as *const core::ffi::c_void)) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_xo_trim_init\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Invalid xo_calib_reg: %ld\n\0".as_ptr()) as *mut u8), __kforge_ptr_err((((*(xo_trim_conf)).xo_calib_reg) as *const core::ffi::c_void)));
        return;
    }
    (*(xo_trim_conf)).wcal_pbs = devm_regulator_get_optional(dev, ((b"wcal-pbs\0".as_ptr()) as *const u8));
    if __kforge_is_err((((*(xo_trim_conf)).wcal_pbs) as *const core::ffi::c_void)) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_xo_trim_init\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Invalid wcal_pbs: %ld\n\0".as_ptr()) as *mut u8), __kforge_ptr_err((((*(xo_trim_conf)).wcal_pbs) as *const core::ffi::c_void)));
        return;
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_xo_trim_init\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"XO trim initialized\n\0".as_ptr()) as *mut u8));
}

// source line 2111
unsafe extern "C" fn cnss_xo_trim_deinit(mut plat_priv: *mut cnss_plat_data) {
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_xo_trim_deinit\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"XO trim de-initialized\n\0".as_ptr()) as *mut u8));
}

// source line 2131
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_xo_trim_perform(mut xo_trim_conf: *mut cnss_xo_trim_config) -> i32 {
    let mut ret: i32 = 0 as i32;
    if (((((IS_ERR_OR_NULL((((*(xo_trim_conf)).xo_calib_reg) as *const core::ffi::c_void))) as i32)) != 0) || ((((IS_ERR_OR_NULL((((*(xo_trim_conf)).wcal_pbs) as *const core::ffi::c_void))) as i32)) != 0)) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_xo_trim_perform\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Invalid xo trim config\n\0".as_ptr()) as *mut u8));
        return ((22 as i32)).wrapping_neg();
    }
    ret = nvmem_cell_write((*(xo_trim_conf)).xo_calib_reg, (((((&raw mut (*(xo_trim_conf)).trim_val)) as *mut u8)) as *mut core::ffi::c_void), (1u64));
    if ((ret) < ((0 as i32))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_xo_trim_perform\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Fail to write xo_calib_reg, ret = %d\n\0".as_ptr()) as *mut u8), ret);
        return ret;
    }
    ret = regulator_enable((*(xo_trim_conf)).wcal_pbs);
    if (ret) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_xo_trim_perform\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Fail to enable wcal_pbs: %d\n\0".as_ptr()) as *mut u8), ret);
        return ret;
    }
    ret = regulator_disable((*(xo_trim_conf)).wcal_pbs);
    if (ret) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_xo_trim_perform\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Fail to disable wcal_pbs: %d\n\0".as_ptr()) as *mut u8), ret);
        return ret;
    }
    return (0 as i32);
}

// source line 2165
unsafe extern "C" fn cnss_get_resources(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        '__lbl_put_vreg: {
            '__lbl_put_clk: {
                ret = (0 as i32);
                if (((*(plat_priv)).pwr_ctrl_mode) == ((((2 as i32)) as u32))) {
                    break '__lbl_out;
                } else {
                    if (((*(plat_priv)).pwr_ctrl_mode) == ((((1 as i32)) as u32))) {
                        ret = cnss_fw_managed_domain_attach(plat_priv);
                        break '__lbl_out;
                    }
                }
                ret = cnss_get_vreg_type(plat_priv, (0 as u32));
                if ((ret) < ((0 as i32))) {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_resources\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to get vreg, err = %d\n\0".as_ptr()) as *mut u8), ret);
                    break '__lbl_out;
                }
                ret = cnss_get_clk(plat_priv);
                if (ret) != 0 {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_resources\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to get clocks, err = %d\n\0".as_ptr()) as *mut u8), ret);
                    break '__lbl_put_vreg;
                }
                ret = cnss_get_pinctrl(plat_priv);
                if (ret) != 0 {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_resources\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to get pinctrl, err = %d\n\0".as_ptr()) as *mut u8), ret);
                    break '__lbl_put_clk;
                }
                cnss_xo_trim_init(plat_priv);
                return (0 as i32);
            } // label: put_clk
            cnss_put_clk(plat_priv);
        } // label: put_vreg
        cnss_put_vreg_type(plat_priv, (0 as u32));
    } // label: out
    return ret;
    0 as i32
}

// source line 2206
unsafe extern "C" fn cnss_put_resources(mut plat_priv: *mut cnss_plat_data) {
    cnss_xo_trim_deinit(plat_priv);
    if (((*(plat_priv)).pwr_ctrl_mode) == ((((2 as i32)) as u32))) {
        return;
    } else {
        if (((*(plat_priv)).pwr_ctrl_mode) == ((((1 as i32)) as u32))) {
            if ((*(plat_priv)).powered_on) != 0 {
                cnss_fw_managed_power_gpio(plat_priv, ((0 as i32)) != 0);
                cnss_fw_managed_power_regulator(plat_priv, ((0 as i32)) != 0);
            }
            cnss_fw_managed_domain_detach(plat_priv);
            return;
        }
    }
    cnss_put_clk(plat_priv);
    cnss_put_vreg_type(plat_priv, (0 as u32));
}

// source line 2226
unsafe extern "C" fn cnss_host_param_deinit(mut plat_priv: *mut cnss_plat_data) {
    if ((!(plat_priv).is_null()) && (!((*(plat_priv)).host_param).is_null())) {
        if !((*((*(plat_priv)).host_param)).chip_name).is_null() {
            kfree((((*((*(plat_priv)).host_param)).chip_name) as *const core::ffi::c_void));
        }
        kfree((((*(plat_priv)).host_param) as *const core::ffi::c_void));
    }
}

// source line 2335
#[inline(always)]
unsafe extern "C" fn cnss_register_esoc(mut plat_priv: *mut cnss_plat_data) -> i32 {
    return (0 as i32);
}

// source line 2340
#[inline(always)]
unsafe extern "C" fn cnss_unregister_esoc(mut plat_priv: *mut cnss_plat_data) {
}

// source line 2343
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_enable_dev_sol_irq(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut sol_gpio: *mut cnss_sol_gpio = (((&raw mut (*(plat_priv)).sol_gpio)) as *mut cnss_sol_gpio);
    let mut ret: i32 = (0 as i32);
    if (((((*(sol_gpio)).dev_sol_gpio) < ((0 as i32)))) || ((((*(sol_gpio)).dev_sol_irq) <= ((0 as i32))))) {
        return (0 as i32);
    }
    enable_irq((((*(sol_gpio)).dev_sol_irq) as u32));
    ret = enable_irq_wake((((*(sol_gpio)).dev_sol_irq) as u32));
    if (ret) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_enable_dev_sol_irq\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to enable device SOL as wake IRQ, err = %d\n\0".as_ptr()) as *mut u8), ret);
    }
    return ret;
}

// source line 2361
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_disable_dev_sol_irq(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut sol_gpio: *mut cnss_sol_gpio = (((&raw mut (*(plat_priv)).sol_gpio)) as *mut cnss_sol_gpio);
    let mut ret: i32 = (0 as i32);
    if (((((*(sol_gpio)).dev_sol_gpio) < ((0 as i32)))) || ((((*(sol_gpio)).dev_sol_irq) <= ((0 as i32))))) {
        return (0 as i32);
    }
    ret = disable_irq_wake((((*(sol_gpio)).dev_sol_irq) as u32));
    if (ret) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_disable_dev_sol_irq\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to disable device SOL as wake IRQ, err = %d\n\0".as_ptr()) as *mut u8), ret);
    }
    disable_irq((((*(sol_gpio)).dev_sol_irq) as u32));
    return ret;
}

// source line 2379
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_get_dev_sol_value(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut sol_gpio: *mut cnss_sol_gpio = (((&raw mut (*(plat_priv)).sol_gpio)) as *mut cnss_sol_gpio);
    if (((*(sol_gpio)).dev_sol_gpio) < ((0 as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    return gpio_get_value((((*(sol_gpio)).dev_sol_gpio) as u32));
}

// source line 2389
unsafe extern "C" fn cnss_dev_sol_handler(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    let mut plat_priv: *mut cnss_plat_data = ((data) as *mut cnss_plat_data);
    let mut sol_gpio: *mut cnss_sol_gpio = (((&raw mut (*(plat_priv)).sol_gpio)) as *mut cnss_sol_gpio);
    let mut sol_gpio_value: i32 = 0 as i32;
    if (((*(plat_priv)).device_id) == ((((4369 as i32)) as u64))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_dev_sol_handler\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Dev sol received for fig\n\0".as_ptr()) as *mut u8));
        return (((1 as i32)) as u32);
    }
    sol_gpio_value = cnss_get_dev_sol_value(plat_priv);
    if ((((((((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((28 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((28 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((30 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((30 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0))) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((16 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((16 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0))) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((29 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((29 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0))) || (((sol_gpio_value) == ((1 as i32))))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_dev_sol_handler\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Ignore Dev SOL IRQ (%u) with driver state 0x%lx, dev_sol_val: %d\n\0".as_ptr()) as *mut u8), irq, (*(plat_priv)).driver_state, sol_gpio_value);
        return (((1 as i32)) as u32);
    }
    { let __lp = ((&raw mut (*(sol_gpio)).dev_sol_counter)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_dev_sol_handler\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Dev SOL IRQ (%u) is asserted #%u with driver state 0x%lx, dev_sol_val: %d\n\0".as_ptr()) as *mut u8), irq, (*(sol_gpio)).dev_sol_counter, (*(plat_priv)).driver_state, sol_gpio_value);
    cnss_pm_stay_awake(plat_priv);
    cnss_pm_relax(plat_priv);
    pm_system_wakeup();
    cnss_bus_handle_dev_sol_irq(plat_priv);
    return (((1 as i32)) as u32);
}

// source line 2427
unsafe extern "C" fn cnss_init_dev_sol_gpio(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut sol_gpio: *mut cnss_sol_gpio = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_sol_gpio);
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        '__lbl_free_gpio: {
            dev = (((&raw mut (*((*(plat_priv)).plat_dev)).dev)) as *mut device);
            sol_gpio = (((&raw mut (*(plat_priv)).sol_gpio)) as *mut cnss_sol_gpio);
            ret = (0 as i32);
            (*(sol_gpio)).dev_sol_gpio = of_get_named_gpio((((*(dev)).of_node) as *const device_node), ((b"wlan-dev-sol-gpio\0".as_ptr()) as *const u8), (0 as i32));
            if (((*(sol_gpio)).dev_sol_gpio) < ((0 as i32))) {
                break '__lbl_out;
            }
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_init_dev_sol_gpio\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Get device SOL GPIO (%d) from device node\n\0".as_ptr()) as *mut u8), (*(sol_gpio)).dev_sol_gpio);
            ret = gpio_request((((*(sol_gpio)).dev_sol_gpio) as u32), ((b"wlan_dev_sol_gpio\0".as_ptr()) as *const u8));
            if (ret) != 0 {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_init_dev_sol_gpio\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to request device SOL GPIO, err = %d\n\0".as_ptr()) as *mut u8), ret);
                (*(sol_gpio)).dev_sol_gpio = ((22 as i32)).wrapping_neg();
                break '__lbl_out;
            }
            gpio_direction_input((((*(sol_gpio)).dev_sol_gpio) as u32));
            (*(sol_gpio)).dev_sol_irq = gpio_to_irq((((*(sol_gpio)).dev_sol_gpio) as u32));
            ret = request_irq((((*(sol_gpio)).dev_sol_irq) as u32), Some(cnss_dev_sol_handler), (((2 as i32)) as u64), ((b"wlan_dev_sol_irq\0".as_ptr()) as *const u8), ((plat_priv) as *mut core::ffi::c_void));
            if (ret) != 0 {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_init_dev_sol_gpio\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to request device SOL IRQ, err = %d\n\0".as_ptr()) as *mut u8), ret);
                break '__lbl_free_gpio;
            }
            disable_irq((((*(sol_gpio)).dev_sol_irq) as u32));
            return (0 as i32);
        } // label: free_gpio
        gpio_free((((*(sol_gpio)).dev_sol_gpio) as u32));
        (*(sol_gpio)).dev_sol_gpio = ((22 as i32)).wrapping_neg();
    } // label: out
    return ret;
    0 as i32
}

// source line 2471
unsafe extern "C" fn cnss_deinit_dev_sol_gpio(mut plat_priv: *mut cnss_plat_data) {
    let mut sol_gpio: *mut cnss_sol_gpio = (((&raw mut (*(plat_priv)).sol_gpio)) as *mut cnss_sol_gpio);
    if (((*(sol_gpio)).dev_sol_gpio) < ((0 as i32))) {
        return;
    }
    free_irq((((*(sol_gpio)).dev_sol_irq) as u32), ((plat_priv) as *mut core::ffi::c_void));
    gpio_free((((*(sol_gpio)).dev_sol_gpio) as u32));
    (*(sol_gpio)).dev_sol_gpio = ((22 as i32)).wrapping_neg();
}

// source line 2483
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_set_host_sol_value(mut plat_priv: *mut cnss_plat_data, mut value: i32) -> i32 {
    let mut sol_gpio: *mut cnss_sol_gpio = (((&raw mut (*(plat_priv)).sol_gpio)) as *mut cnss_sol_gpio);
    if (((*(plat_priv)).device_id) == ((((4369 as i32)) as u64))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_host_sol_value\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Normal host sol not supported for: 0x%lx\n\0".as_ptr()) as *mut u8), (*(plat_priv)).device_id);
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(sol_gpio)).host_sol_gpio) < ((0 as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (value) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_host_sol_value\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Assert host SOL GPIO\n\0".as_ptr()) as *mut u8));
    }
    gpio_set_value((((*(sol_gpio)).host_sol_gpio) as u32), value);
    return (0 as i32);
}

// source line 2503
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_get_host_sol_value(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut sol_gpio: *mut cnss_sol_gpio = (((&raw mut (*(plat_priv)).sol_gpio)) as *mut cnss_sol_gpio);
    if (((*(plat_priv)).device_id) == ((((4369 as i32)) as u64))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_host_sol_value\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Reject setting normal host sol for: 0x%lx\n\0".as_ptr()) as *mut u8), (*(plat_priv)).device_id);
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(sol_gpio)).host_sol_gpio) < ((0 as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    return gpio_get_value((((*(sol_gpio)).host_sol_gpio) as u32));
}

// source line 2519
unsafe extern "C" fn cnss_init_host_sol_gpio(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut sol_gpio: *mut cnss_sol_gpio = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_sol_gpio);
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        dev = (((&raw mut (*((*(plat_priv)).plat_dev)).dev)) as *mut device);
        sol_gpio = (((&raw mut (*(plat_priv)).sol_gpio)) as *mut cnss_sol_gpio);
        ret = (0 as i32);
        if (((*(plat_priv)).device_id) == ((((4369 as i32)) as u64))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_init_host_sol_gpio\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Reject normal host sol for: 0x%lx\n\0".as_ptr()) as *mut u8), (*(plat_priv)).device_id);
            return (0 as i32);
        }
        (*(sol_gpio)).host_sol_gpio = of_get_named_gpio((((*(dev)).of_node) as *const device_node), ((b"wlan-host-sol-gpio\0".as_ptr()) as *const u8), (0 as i32));
        if (((*(sol_gpio)).host_sol_gpio) < ((0 as i32))) {
            break '__lbl_out;
        }
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_init_host_sol_gpio\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Get host SOL GPIO (%d) from device node\n\0".as_ptr()) as *mut u8), (*(sol_gpio)).host_sol_gpio);
        ret = gpio_request((((*(sol_gpio)).host_sol_gpio) as u32), ((b"wlan_host_sol_gpio\0".as_ptr()) as *const u8));
        if (ret) != 0 {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_init_host_sol_gpio\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to request host SOL GPIO, err = %d\n\0".as_ptr()) as *mut u8), ret);
            (*(sol_gpio)).host_sol_gpio = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        gpio_direction_output((((*(sol_gpio)).host_sol_gpio) as u32), (0 as i32));
        return (0 as i32);
    } // label: out
    return ret;
    0 as i32
}

// source line 2555
unsafe extern "C" fn cnss_deinit_host_sol_gpio(mut plat_priv: *mut cnss_plat_data) {
    let mut sol_gpio: *mut cnss_sol_gpio = (((&raw mut (*(plat_priv)).sol_gpio)) as *mut cnss_sol_gpio);
    if (((*(sol_gpio)).host_sol_gpio) < ((0 as i32))) {
        return;
    }
    gpio_free((((*(sol_gpio)).host_sol_gpio) as u32));
    (*(sol_gpio)).host_sol_gpio = ((22 as i32)).wrapping_neg();
}

// source line 2566
unsafe extern "C" fn cnss_init_sol_gpio(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        '__lbl_deinit_dev_sol: {
            if (((*(plat_priv)).device_id) == ((((4369 as i32)) as u64))) {
                ret = cnss_init_direct_cx_host_sol_gpio(plat_priv);
                if (ret) != 0 {
                    break '__lbl_out;
                }
            }
            ret = cnss_init_dev_sol_gpio(plat_priv);
            if (ret) != 0 {
                break '__lbl_out;
            }
            ret = cnss_init_host_sol_gpio(plat_priv);
            if (ret) != 0 {
                break '__lbl_deinit_dev_sol;
            }
            return (0 as i32);
        } // label: deinit_dev_sol
        cnss_deinit_dev_sol_gpio(plat_priv);
    } // label: out
    return ret;
    0 as i32
}

// source line 2657
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_set_direct_cx_host_sol_value(mut plat_priv: *mut cnss_plat_data, mut value: i32) -> i32 {
    return (0 as i32);
}

// source line 2662
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_get_direct_cx_host_sol_value(mut plat_priv: *mut cnss_plat_data) -> i32 {
    return ((22 as i32)).wrapping_neg();
}

// source line 2667
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_init_direct_cx_host_sol_gpio(mut plat_priv: *mut cnss_plat_data) -> i32 {
    return (0 as i32);
}

// source line 2672
unsafe extern "C" fn cnss_deinit_direct_cx_host_sol_gpio(mut plat_priv: *mut cnss_plat_data) {
}

// source line 2677
unsafe extern "C" fn cnss_get_cx_voltage_corner(mut vc: u32) -> *mut u8 {
    match ((vc) as i128) {
        0 => '__kf_sw_1: {
            return ((b"RET\0".as_ptr()) as *mut u8);
        },
        1 => '__kf_sw_1: {
            return ((b"SVS\0".as_ptr()) as *mut u8);
        },
        2 => '__kf_sw_1: {
            return ((b"SVSL1\0".as_ptr()) as *mut u8);
        },
        3 => '__kf_sw_1: {
            return ((b"NOM\0".as_ptr()) as *mut u8);
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return ((b"Invalid\0".as_ptr()) as *mut u8);
}

// source line 3066
unsafe extern "C" fn cnss_set_cx_mode_sdam(mut plat_priv: *mut cnss_plat_data, mut arg: u32) -> i32 {
    return (0 as i32);
}

// source line 3072
unsafe extern "C" fn cnss_get_cx_mode_sdam(mut plat_priv: *mut cnss_plat_data) -> i32 {
    return (0 as i32);
}

// source line 3077
unsafe extern "C" fn cnss_set_cxpc_sdam(mut plat_priv: *mut cnss_plat_data, mut arg: u32) -> i32 {
    return (0 as i32);
}

// source line 3083
unsafe extern "C" fn cnss_get_cxpc_sdam(mut plat_priv: *mut cnss_plat_data) -> i32 {
    return (0 as i32);
}

// source line 3088
unsafe extern "C" fn cnss_set_cx_voltage_corner_sdam(mut plat_priv: *mut cnss_plat_data, mut vc: u32, mut arg: u16) -> i32 {
    return (0 as i32);
}

// source line 3095
unsafe extern "C" fn cnss_read_debug_register(mut plat_priv: *mut cnss_plat_data) -> *mut u8 {
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_read_debug_register\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Entering negative cnss_read_debug_register function\n\0".as_ptr()) as *mut u8));
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
}

// source line 3101
unsafe extern "C" fn cnss_enable_direct_cx_pmic_pbs(mut plat_priv: *mut cnss_plat_data) -> i32 {
    return (0 as i32);
}

// source line 3106
unsafe extern "C" fn cnss_get_nvmem_cells(mut plat_priv: *mut cnss_plat_data) -> i32 {
    return (0 as i32);
}

// source line 3111
unsafe extern "C" fn cnss_get_cx_nom_voltage(mut plat_priv: *mut cnss_plat_data) -> i32 {
    return (892 as i32);
}

// source line 3116
unsafe extern "C" fn cnss_set_cx_mode_pdc(mut plat_priv: *mut cnss_plat_data, mut arg: u32) -> i32 {
    let mut pdc_mode: [u8; 64] = { let mut __init: [u8; 64] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut ret: i32 = (0 as i32);
    let mut enable_scaling: i32 = (0 as i32);
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_cx_mode_pdc\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Entering cnss_set_cx_mode_pdc\n\0".as_ptr()) as *mut u8));
    match ((arg) as i128) {
        0 => '__kf_sw_1: {
            enable_scaling = (0 as i32);
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_cx_mode_pdc\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"CX Legacy mode - disabling scaling\n\0".as_ptr()) as *mut u8));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            enable_scaling = (1 as i32);
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_cx_mode_pdc\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"CX Data pin mode - enabling scaling\n\0".as_ptr()) as *mut u8));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_cx_mode_pdc\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Invalid CX mode: %d\n\0".as_ptr()) as *mut u8), arg);
            return ((22 as i32)).wrapping_neg();
        },
    }
    if (((*(plat_priv)).device_id) == ((((4369 as i32)) as u64))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_cx_mode_pdc\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"%s PDC scaling for WLAN CX on device: %d, mode: %d\n\0".as_ptr()) as *mut u8), (if (enable_scaling) != 0 { ((b"Enabling\0".as_ptr()) as *mut u8) } else { ((b"Disabling\0".as_ptr()) as *mut u8) }), (*(plat_priv)).device_id, arg);
        snprintf((((&raw mut (pdc_mode))) as *mut u8), (((64 as i32)) as u64), ((b"{class: wlan_pdc, ss: bb, res: scaling, enable: %d}\0".as_ptr()) as *const u8), enable_scaling);
        ret = cnss_aop_send_msg(plat_priv, (((&raw mut (pdc_mode))) as *mut u8));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_cx_mode_pdc\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to send PDC mode message: %d\n\0".as_ptr()) as *mut u8), ret);
            return ret;
        }
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_cx_mode_pdc\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"PDC scaling %s successfully for mode %d\n\0".as_ptr()) as *mut u8), (if (enable_scaling) != 0 { ((b"enabled\0".as_ptr()) as *mut u8) } else { ((b"disabled\0".as_ptr()) as *mut u8) }), arg);
    } else {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_cx_mode_pdc\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"PDC scaling control not supported for device: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).device_id);
    }
    return (0 as i32);
}

// source line 3166
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_set_cx_mode(mut plat_priv: *mut cnss_plat_data, mut arg: u32) -> i32 {
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_cx_mode\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Entering cnss_set_cx_mode\n\0".as_ptr()) as *mut u8));
    if (!(!(plat_priv).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_cx_mode\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"plat priv is null\n\0".as_ptr()) as *mut u8));
        return ((19 as i32)).wrapping_neg();
    }
    if (((*(plat_priv)).cx_mode) == ((((3 as i32)) as u32))) {
        return cnss_set_cx_mode_sdam(plat_priv, arg);
    } else {
        if (((*(plat_priv)).cx_mode) == ((((2 as i32)) as u32))) {
            return cnss_set_cx_mode_pdc(plat_priv, arg);
        }
    }
    return (0 as i32);
}

// source line 3184
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_get_cx_mode(mut plat_priv: *mut cnss_plat_data) -> i32 {
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_cx_mode\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Entering cnss_get_cx_mode\n\0".as_ptr()) as *mut u8));
    if (!(!(plat_priv).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_cx_mode\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"plat priv is null\n\0".as_ptr()) as *mut u8));
        return ((19 as i32)).wrapping_neg();
    }
    if (((*(plat_priv)).cx_mode) == ((((3 as i32)) as u32))) {
        return cnss_get_cx_mode_sdam(plat_priv);
    } else {
        if (((*(plat_priv)).cx_mode) == ((((2 as i32)) as u32))) {
            return ((95 as i32)).wrapping_neg();
        }
    }
    return (0 as i32);
}

// source line 3202
unsafe extern "C" fn cnss_set_cxpc_pdc(mut plat_priv: *mut cnss_plat_data, mut arg: u32) -> i32 {
    let mut pdc_mode: [u8; 64] = { let mut __init: [u8; 64] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut ret: i32 = (0 as i32);
    let mut enable_collapse: i32 = (0 as i32);
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_cxpc_pdc\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Entering cnss_set_cxpc_pdc\n\0".as_ptr()) as *mut u8));
    match ((arg) as i128) {
        0 => '__kf_sw_1: {
            enable_collapse = (0 as i32);
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_cxpc_pdc\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"CX Active mode - disabling collapse\n\0".as_ptr()) as *mut u8));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            enable_collapse = (1 as i32);
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_cxpc_pdc\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"CX Suspend mode - enabling collapse\n\0".as_ptr()) as *mut u8));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_cxpc_pdc\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Invalid CX Power mode: %d\n\0".as_ptr()) as *mut u8), arg);
            return ((22 as i32)).wrapping_neg();
        },
    }
    if (((*(plat_priv)).device_id) == ((((4369 as i32)) as u64))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_cxpc_pdc\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Enabling %s for WLAN CX on device: %d, mode: %d\n\0".as_ptr()) as *mut u8), (if (enable_collapse) != 0 { ((b"collapse\0".as_ptr()) as *mut u8) } else { ((b"retention\0".as_ptr()) as *mut u8) }), (*(plat_priv)).device_id, arg);
        snprintf((((&raw mut (pdc_mode))) as *mut u8), (((64 as i32)) as u64), ((b"{class: wlan_pdc, ss: bb, res: %s.e, enable: %d, vlvl: %d}\0".as_ptr()) as *const u8), (*(plat_priv)).cx_reg_name, enable_collapse, (16 as i32));
        cnss_debug_ipc_log_print(cnss_ipc_log_long_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_cxpc_pdc\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"PDC command: %s\n\0".as_ptr()) as *mut u8), (((&raw mut (pdc_mode))) as *mut u8));
        ret = cnss_aop_send_msg(plat_priv, (((&raw mut (pdc_mode))) as *mut u8));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_cxpc_pdc\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to send PDC mode message: %d\n\0".as_ptr()) as *mut u8), ret);
            return ret;
        }
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_cxpc_pdc\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"%s enabled successfully for mode %d\n\0".as_ptr()) as *mut u8), (if (enable_collapse) != 0 { ((b"Collapse\0".as_ptr()) as *mut u8) } else { ((b"Retention\0".as_ptr()) as *mut u8) }), arg);
    } else {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_cxpc_pdc\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"CXPC/ret control not supported for device: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).device_id);
    }
    return (0 as i32);
}

// source line 3257
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_set_cxpc_power_on_off(mut plat_priv: *mut cnss_plat_data, mut arg: u32) -> i32 {
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_cxpc_power_on_off\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Entering cnss_set_cxpc_power_on_off\n\0".as_ptr()) as *mut u8));
    if (!(!(plat_priv).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_cxpc_power_on_off\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"plat priv is null\n\0".as_ptr()) as *mut u8));
        return ((19 as i32)).wrapping_neg();
    }
    if (((*(plat_priv)).cx_mode) == ((((3 as i32)) as u32))) {
        return cnss_set_cxpc_sdam(plat_priv, arg);
    } else {
        if (((*(plat_priv)).cx_mode) == ((((2 as i32)) as u32))) {
            return cnss_set_cxpc_pdc(plat_priv, arg);
        }
    }
    return (0 as i32);
}

// source line 3276
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_set_cxpc(mut dev: *mut device, mut arg: u32) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = cnss_bus_dev_to_plat_priv(dev);
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_cxpc\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Entering cnss_set_cxpc\n\0".as_ptr()) as *mut u8));
    if (!(!(plat_priv).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_cxpc\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"plat priv is null\n\0".as_ptr()) as *mut u8));
        return ((19 as i32)).wrapping_neg();
    }
    if (((*(plat_priv)).cx_mode) == ((((3 as i32)) as u32))) {
        return cnss_set_cxpc_sdam(plat_priv, arg);
    } else {
        if (((*(plat_priv)).cx_mode) == ((((2 as i32)) as u32))) {
            return cnss_set_cxpc_pdc(plat_priv, arg);
        }
    }
    return (0 as i32);
}

// source line 3297
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_get_cxpc(mut plat_priv: *mut cnss_plat_data) -> i32 {
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_cxpc\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Entering cnss_get_cxpc\n\0".as_ptr()) as *mut u8));
    if (!(!(plat_priv).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_cxpc\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"plat priv is null\n\0".as_ptr()) as *mut u8));
        return ((19 as i32)).wrapping_neg();
    }
    if (((*(plat_priv)).cx_mode) == ((((3 as i32)) as u32))) {
        return cnss_get_cxpc_sdam(plat_priv);
    } else {
        if (((*(plat_priv)).cx_mode) == ((((2 as i32)) as u32))) {
            return ((95 as i32)).wrapping_neg();
        }
    }
    return (0 as i32);
}

// source line 3315
unsafe extern "C" fn cnss_set_cx_voltage_corner_pdc(mut plat_priv: *mut cnss_plat_data, mut vc: u32, mut arg: u16) -> i32 {
    let mut pdc_voltage: [u8; 64] = { let mut __init: [u8; 64] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut ret: i32 = (0 as i32);
    let mut voltage_level: i32 = (0 as i32);
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_cx_voltage_corner_pdc\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Entering cnss_set_cx_voltage_corner_pdc\n\0".as_ptr()) as *mut u8));
    match ((vc) as i128) {
        3 => '__kf_sw_1: {
            voltage_level = (256 as i32);
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_cx_voltage_corner_pdc\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"CX Active mode - disabling collapse\n\0".as_ptr()) as *mut u8));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            voltage_level = (192 as i32);
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_cx_voltage_corner_pdc\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"CX Suspend mode - enabling collapse\n\0".as_ptr()) as *mut u8));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            voltage_level = (128 as i32);
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_cx_voltage_corner_pdc\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"CX Active mode - disabling collapse\n\0".as_ptr()) as *mut u8));
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            voltage_level = (16 as i32);
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_cx_voltage_corner_pdc\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"CX Suspend mode - enabling collapse\n\0".as_ptr()) as *mut u8));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_cx_voltage_corner_pdc\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Invalid CX voltage corner: %d\n\0".as_ptr()) as *mut u8), vc);
            return ((22 as i32)).wrapping_neg();
        },
    }
    if (((*(plat_priv)).device_id) == ((((4369 as i32)) as u64))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_cx_voltage_corner_pdc\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Updating CX %s voltage corner to 0.%dV\n\0".as_ptr()) as *mut u8), cnss_get_cx_voltage_corner(vc), ((arg) as i32));
        snprintf((((&raw mut (pdc_voltage))) as *mut u8), (((64 as i32)) as u64), ((b"{class: wlan_pdc, ss: bb, res: %s.v, upval: %d, vlvl: %d}\0".as_ptr()) as *const u8), (*(plat_priv)).cx_reg_name, ((arg) as i32), voltage_level);
        cnss_debug_ipc_log_print(cnss_ipc_log_long_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_cx_voltage_corner_pdc\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"PDC command: %s\n\0".as_ptr()) as *mut u8), (((&raw mut (pdc_voltage))) as *mut u8));
        ret = cnss_aop_send_msg(plat_priv, (((&raw mut (pdc_voltage))) as *mut u8));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_cx_voltage_corner_pdc\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to send PDC mode message: %d\n\0".as_ptr()) as *mut u8), ret);
            return ret;
        }
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_cx_voltage_corner_pdc\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Successfully wrote val 0.%dV into %s voltage corners\n\0".as_ptr()) as *mut u8), ((arg) as i32), cnss_get_cx_voltage_corner(vc));
    } else {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_cx_voltage_corner_pdc\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"CX voltage corner control not supported for device: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).device_id);
    }
    return (0 as i32);
}

// source line 3377
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_set_bidirectional_ack_pdc(mut plat_priv: *mut cnss_plat_data, mut arg: u32) -> i32 {
    let mut pdc_mode: [u8; 64] = { let mut __init: [u8; 64] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut ret: i32 = (0 as i32);
    let mut enable_ack: i32 = (0 as i32);
    if (((*(plat_priv)).cx_mode) != ((((2 as i32)) as u32))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_bidirectional_ack_pdc\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Bi-directional ACK not supported for mode %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).cx_mode);
        return ((22 as i32)).wrapping_neg();
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_bidirectional_ack_pdc\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Entering cnss_set_gen_ack_pdc\n\0".as_ptr()) as *mut u8));
    match ((arg) as i128) {
        0 => '__kf_sw_1: {
            enable_ack = (0 as i32);
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_bidirectional_ack_pdc\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Non-ACK Gen Mode - disabling ack generation\n\0".as_ptr()) as *mut u8));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            enable_ack = (1 as i32);
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_bidirectional_ack_pdc\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"ACK Gen Mode - enabling ack generation\n\0".as_ptr()) as *mut u8));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_bidirectional_ack_pdc\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Invalid ACK Gen mode: %d\n\0".as_ptr()) as *mut u8), arg);
            return ((22 as i32)).wrapping_neg();
        },
    }
    if (((*(plat_priv)).device_id) == ((((4369 as i32)) as u64))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_bidirectional_ack_pdc\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"%s Bi-Directional ACK on device: %d, mode: %d\n\0".as_ptr()) as *mut u8), (if (enable_ack) != 0 { ((b"Enabling\0".as_ptr()) as *mut u8) } else { ((b"Disabling\0".as_ptr()) as *mut u8) }), (*(plat_priv)).device_id, arg);
        snprintf((((&raw mut (pdc_mode))) as *mut u8), (((64 as i32)) as u64), ((b"{class: wlan_pdc, ss: bb, res: gen_ack, enable: %d}\0".as_ptr()) as *const u8), enable_ack);
        ret = cnss_aop_send_msg(plat_priv, (((&raw mut (pdc_mode))) as *mut u8));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_bidirectional_ack_pdc\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to send PDC mode message: %d\n\0".as_ptr()) as *mut u8), ret);
            return ret;
        }
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_bidirectional_ack_pdc\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Bi-Directional ACK %s successfully for mode %d\n\0".as_ptr()) as *mut u8), (if (enable_ack) != 0 { ((b"enabled\0".as_ptr()) as *mut u8) } else { ((b"disabled\0".as_ptr()) as *mut u8) }), arg);
    } else {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_bidirectional_ack_pdc\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Bi-Directional ACK not supported for device: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).device_id);
    }
    return (0 as i32);
}

// source line 3435
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_set_cx_voltage_corner(mut plat_priv: *mut cnss_plat_data, mut vc: u32, mut arg: u16) -> i32 {
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_cx_voltage_corner\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Entering cnss_set_cx_voltage_corner\n\0".as_ptr()) as *mut u8));
    if (!(!(plat_priv).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_cx_voltage_corner\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"plat_priv is null\n\0".as_ptr()) as *mut u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(plat_priv)).cx_mode) == ((((3 as i32)) as u32))) {
        return cnss_set_cx_voltage_corner_sdam(plat_priv, vc, arg);
    } else {
        if (((*(plat_priv)).cx_mode) == ((((2 as i32)) as u32))) {
            return cnss_set_cx_voltage_corner_pdc(plat_priv, vc, arg);
        }
    }
    return (0 as i32);
}

// source line 3454
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_debug_direct_cx(mut plat_priv: *mut cnss_plat_data) -> *mut u8 {
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_debug_direct_cx\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Entering cnss_debug_direct_cx\n\0".as_ptr()) as *mut u8));
    if (!(!(plat_priv).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_debug_direct_cx\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"plat_priv is null\n\0".as_ptr()) as *mut u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    if (((*(plat_priv)).cx_mode) == ((((3 as i32)) as u32))) {
        return cnss_read_debug_register(plat_priv);
    } else {
        if (((*(plat_priv)).cx_mode) == ((((2 as i32)) as u32))) {
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
}

// source line 3472
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_cx_voltage_corners_init(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut nom_voltage: i32 = 0 as i32;
    '__lbl_out: {
        ret = (0 as i32);
        nom_voltage = (892 as i32);
        nom_voltage = cnss_get_cx_nom_voltage(plat_priv);
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_cx_voltage_corners_init\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"CX NOM voltage: 0.%dV\n\0".as_ptr()) as *mut u8), nom_voltage);
        ret = cnss_set_cx_voltage_corner(plat_priv, (((3 as i32)) as u32), ((nom_voltage) as u16));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_cx_voltage_corners_init\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to write to NOM voltage corner\n\0".as_ptr()) as *mut u8));
            break '__lbl_out;
        }
        ret = cnss_set_cx_voltage_corner(plat_priv, (0 as u32), (((412 as i32)) as u16));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_cx_voltage_corners_init\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to write to RET voltage corner\n\0".as_ptr()) as *mut u8));
            break '__lbl_out;
        }
        ret = cnss_set_cx_voltage_corner(plat_priv, (((1 as i32)) as u32), (((692 as i32)) as u16));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_cx_voltage_corners_init\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to write to SVS voltage corner\n\0".as_ptr()) as *mut u8));
            break '__lbl_out;
        }
        ret = cnss_set_cx_voltage_corner(plat_priv, (((2 as i32)) as u32), (((792 as i32)) as u16));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_cx_voltage_corners_init\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to write to SVSL1 voltage corner\n\0".as_ptr()) as *mut u8));
            break '__lbl_out;
        }
    } // label: out
    return ret;
    0 as i32
}

// source line 3517
unsafe extern "C" fn cnss_deinit_sol_gpio(mut plat_priv: *mut cnss_plat_data) {
    cnss_deinit_host_sol_gpio(plat_priv);
    cnss_deinit_dev_sol_gpio(plat_priv);
}

// source line 3533
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_xdump_wl_over_bt_req(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut xdump_helper: *mut cnss_xdump_helper = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_xdump_helper);
    '__lbl_out: {
        xdump_helper = (((&raw mut (*(plat_priv)).xdump_helper)) as *mut cnss_xdump_helper);
        if (!(((*(xdump_helper)).wl_over_bt_enabled) != 0)) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_xdump_wl_over_bt_req\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"XDUMP: wl_over_bt NOT enabled, bt_cap(%d: %d) wl_cap(%d: %d) user_config(%d: %d)\n\0".as_ptr()) as *mut u8), ((cnss_xdump_cap::__bf_get_indicated((((&raw mut ((*(plat_priv)).xdump_helper).bt_cap)) as *const cnss_xdump_cap))) as i32), ((cnss_xdump_cap::__bf_get_wl_over_bt((((&raw mut ((*(plat_priv)).xdump_helper).bt_cap)) as *const cnss_xdump_cap))) as i32), ((cnss_xdump_cap::__bf_get_indicated((((&raw mut ((*(plat_priv)).xdump_helper).wl_cap)) as *const cnss_xdump_cap))) as i32), ((cnss_xdump_cap::__bf_get_wl_over_bt((((&raw mut ((*(plat_priv)).xdump_helper).wl_cap)) as *const cnss_xdump_cap))) as i32), ((cnss_xdump_cap::__bf_get_indicated((((&raw mut ((*(plat_priv)).xdump_helper).user_cap)) as *const cnss_xdump_cap))) as i32), ((cnss_xdump_cap::__bf_get_wl_over_bt((((&raw mut ((*(plat_priv)).xdump_helper).user_cap)) as *const cnss_xdump_cap))) as i32));
            return ((95 as i32)).wrapping_neg();
        }
        if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((16 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((16 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((18 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((18 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_xdump_wl_over_bt_req\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Skip in reboot/panic\n\0".as_ptr()) as *mut u8));
            return ((16 as i32)).wrapping_neg();
        }
        if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_xdump_wl_over_bt_req\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"FW not ready\n\0".as_ptr()) as *mut u8));
            return ((19 as i32)).wrapping_neg();
        }
        if ((*(xdump_helper)).dumping_bt_over_wl) != 0 {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_xdump_wl_over_bt_req\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Collect BT dump over WLAN is in progress\n\0".as_ptr()) as *mut u8));
            return ((22 as i32)).wrapping_neg();
        }
        if ((*(xdump_helper)).dumping_wl_over_bt) != 0 {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_xdump_wl_over_bt_req\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Collect WLAN dump over BT is in progress\n\0".as_ptr()) as *mut u8));
            return ((114 as i32)).wrapping_neg();
        }
        reinit_completion((((&raw mut (*(xdump_helper)).wl_over_bt_complete)) as *mut completion));
        (*(xdump_helper)).dumping_wl_over_bt = (((1 as i32)) as u8);
        ret = cnss_genl_send_xdump_wl_over_bt_req();
        if (ret) != 0 {
            break '__lbl_out;
        }
        ret = ((wait_for_completion_timeout((((&raw mut (*(xdump_helper)).wl_over_bt_complete)) as *mut completion), msecs_to_jiffies((((40000 as i32)) as u32)))) as i32);
        if (!((ret) != 0)) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_xdump_wl_over_bt_req\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Timeout waiting for xdump complete\n\0".as_ptr()) as *mut u8));
        }
    } // label: out
    (*(xdump_helper)).dumping_wl_over_bt = (0 as u8);
    return ret;
    0 as i32
}

// source line 3596
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_xdump_wl_over_bt_complete(mut plat_priv: *mut cnss_plat_data, mut result: i32) {
    if (!((((*(plat_priv)).xdump_helper).dumping_wl_over_bt) != 0)) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_xdump_wl_over_bt_complete\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Collect WLAN dump over BT is NOT in progress\n\0".as_ptr()) as *mut u8));
        return;
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_xdump_wl_over_bt_complete\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Collect WLAN dump over BT completed with result %d\n\0".as_ptr()) as *mut u8), result);
    complete((((&raw mut ((*(plat_priv)).xdump_helper).wl_over_bt_complete)) as *mut completion));
}

// source line 3710
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_recovery_handler(mut plat_priv: *mut cnss_plat_data) {
    let mut ret: i32 = 0 as i32;
    set_bit((((9 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
    if (!(((*(plat_priv)).recovery_enabled) != 0)) {
        panic(((b"subsys-restart: Resetting the SoC wlan crashed\n\0".as_ptr()) as *const u8));
    }
    cnss_bus_dev_shutdown(plat_priv);
    cnss_bus_dev_ramdump(plat_priv);
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((15 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((15 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        clear_bit((((15 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
    }
    if (((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((23 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((23 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0))) || ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((26 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((26 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_recovery_handler\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Host driver not registered yet, ignore Device Power Up, 0x%lx\n\0".as_ptr()) as *mut u8), (*(plat_priv)).driver_state);
        return;
    }
    msleep((((100 as i32)) as u32));
    ret = cnss_bus_dev_powerup(plat_priv);
    if (ret) != 0 {
        __pm_relax((*(plat_priv)).recovery_ws);
        clear_bit((((9 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
    }
    return;
}

// source line 3747
unsafe extern "C" fn cnss_recovery_work_handler(mut work: *mut work_struct) {
    let mut plat_priv: *mut cnss_plat_data = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((688 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_plat_data) };
    cnss_recovery_handler(plat_priv);
}

// source line 3755
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_device_crashed(mut dev: *mut device) {
    let mut plat_priv: *mut cnss_plat_data = cnss_bus_dev_to_plat_priv(dev);
    if (!(!(plat_priv).is_null())) {
        return;
    }
    set_bit((((9 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
    schedule_work((((&raw mut (*(plat_priv)).recovery_work)) as *mut work_struct));
}

// source line 3768
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_get_virt_ramdump_mem(mut dev: *mut device, mut size: *mut u64) -> *mut core::ffi::c_void {
    let mut plat_priv: *mut cnss_plat_data = cnss_bus_dev_to_plat_priv(dev);
    let mut ramdump_info: *mut cnss_ramdump_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_ramdump_info);
    if (!(!(plat_priv).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    ramdump_info = (((&raw mut (*(plat_priv)).ramdump_info)) as *mut cnss_ramdump_info);
    (*(size)) = (*(ramdump_info)).ramdump_size;
    return (*(ramdump_info)).ramdump_va;
}

// source line 3783
unsafe extern "C" fn cnss_recovery_reason_to_str(mut reason: u32) -> *const u8 {
    match ((reason) as i128) {
        0 => '__kf_sw_1: {
            return ((b"DEFAULT\0".as_ptr()) as *const u8);
        },
        1 => '__kf_sw_1: {
            return ((b"LINK_DOWN\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"RDDM\0".as_ptr()) as *const u8);
        },
        3 => '__kf_sw_1: {
            return ((b"TIMEOUT\0".as_ptr()) as *const u8);
        },
        4 => '__kf_sw_1: {
            return ((b"FW_ASSERTION_FAIL\0".as_ptr()) as *const u8);
        },
        5 => '__kf_sw_1: {
            return ((b"FATAL_ERROR\0".as_ptr()) as *const u8);
        },
        _ => {}
    }
    return ((b"UNKNOWN\0".as_ptr()) as *const u8);
}

// source line 3803
unsafe extern "C" fn cnss_do_recovery(mut plat_priv: *mut cnss_plat_data, mut reason: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut collect_wl_dump_over_bt: bool = false;
    '__lbl_self_recovery: {
        collect_wl_dump_over_bt = ((0 as i32)) != 0;
        { let __lp = ((&raw mut (*(plat_priv)).recovery_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        if (((*(plat_priv)).device_id) == ((((62 as i32)) as u64))) {
            break '__lbl_self_recovery;
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_do_recovery\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Skip device recovery\n\0".as_ptr()) as *mut u8));
            return (0 as i32);
        }
        pm_wakeup_ws_event((*(plat_priv)).recovery_ws, cnss_get_timeout(plat_priv, (((6 as i32)) as u32)), ((1 as i32)) != 0);
        match ((reason) as i128) {
            1 => '__kf_sw_1: {
                if (!((cnss_bus_check_link_status(plat_priv)) != 0)) {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_do_recovery\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Skip link down recovery as link is already up\n\0".as_ptr()) as *mut u8));
                    return (0 as i32);
                }
                cnss_bus_notify_mhi_error(plat_priv);
                if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                    break '__lbl_self_recovery;
                }
                if (!((cnss_bus_recover_link_down(plat_priv)) != 0)) {
                    clear_bit((((9 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
                    return (0 as i32);
                }
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_do_recovery\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Link recovery fail\n\0".as_ptr()) as *mut u8));
                collect_wl_dump_over_bt = ((1 as i32)) != 0;
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                ret = cnss_bus_collect_dump_info(plat_priv, ((0 as i32)) != 0);
                if ((ret) == (((11 as i32)).wrapping_neg())) {
                    return (0 as i32);
                }
                if (ret) != 0 {
                    collect_wl_dump_over_bt = ((1 as i32)) != 0;
                }
                break '__kf_sw_1;
            },
            5 => '__kf_sw_1: {
                cnss_bus_soc_reset_cause_reg_dump(plat_priv);
                break '__kf_sw_1;
            },
            0 => '__kf_sw_1: {
                break '__kf_sw_1;
            },
            3 => '__kf_sw_1: {
                collect_wl_dump_over_bt = ((1 as i32)) != 0;
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_do_recovery\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unsupported recovery reason: %s(%d)\n\0".as_ptr()) as *mut u8), cnss_recovery_reason_to_str(reason), reason);
                break '__kf_sw_1;
            },
        }
        if collect_wl_dump_over_bt {
            cnss_xdump_wl_over_bt_req(plat_priv);
        }
        cnss_bus_device_crashed(plat_priv);
        return (0 as i32);
    } // label: self_recovery
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_do_recovery\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Going for self recovery\n\0".as_ptr()) as *mut u8));
    cnss_bus_dev_shutdown(plat_priv);
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((15 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((15 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        clear_bit((((15 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        clear_bit((0 as i64), (((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as *mut u64));
    }
    if (((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((23 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((23 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0))) || ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((26 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((26 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_do_recovery\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Host driver not registered yet, ignore Device Power Up, 0x%lx\n\0".as_ptr()) as *mut u8), (*(plat_priv)).driver_state);
        return (0 as i32);
    }
    ret = cnss_bus_dev_powerup(plat_priv);
    if (ret) != 0 {
        clear_bit((((9 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
    }
    return (0 as i32);
    0 as i32
}

// source line 3917
unsafe extern "C" fn cnss_driver_recovery_hdlr(mut plat_priv: *mut cnss_plat_data, mut data: *mut core::ffi::c_void) -> i32 {
    let mut recovery_data: *mut cnss_recovery_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_recovery_data);
    let mut ret: i32 = 0 as i32;
    let mut __ret_warn_on: i32 = 0 as i32;
    '__lbl_out: {
        recovery_data = ((data) as *mut cnss_recovery_data);
        ret = (0 as i32);
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_driver_recovery_hdlr\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Driver recovery is triggered with reason: %s(%d)\n\0".as_ptr()) as *mut u8), cnss_recovery_reason_to_str((*(recovery_data)).reason), (*(recovery_data)).reason);
        if (!(((*(plat_priv)).driver_state) != 0)) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_driver_recovery_hdlr\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Improper driver state, ignore recovery\n\0".as_ptr()) as *mut u8));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((16 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((16 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_driver_recovery_hdlr\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Reboot is in progress, ignore recovery\n\0".as_ptr()) as *mut u8));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((9 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((9 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_driver_recovery_hdlr\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Recovery is already in progress, driver state 0x%lx\n\0".as_ptr()) as *mut u8), (*(plat_priv)).driver_state);
            if (((*(recovery_data)).reason) != ((((1 as i32)) as u32))) {
                {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_driver_recovery_hdlr\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"ASSERT at line %d\n\0".as_ptr()) as *mut u8), (3944 as i32));
                    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_cnss2_main_6();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                }
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((5 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((5 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((7 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((7 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_driver_recovery_hdlr\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Driver unload or idle shutdown is in progress, ignore recovery\n\0".as_ptr()) as *mut u8));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        match (((*(plat_priv)).device_id) as i128) {
            62 => '__kf_sw_1: {
                if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((6 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((6 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_driver_recovery_hdlr\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Driver load or idle restart is in progress, ignore recovery\n\0".as_ptr()) as *mut u8));
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_out;
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                    set_bit((((10 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
                }
                break '__kf_sw_1;
            },
        }
        set_bit((((9 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
        ret = cnss_do_recovery(plat_priv, (*(recovery_data)).reason);
    } // label: out
    kfree(((data) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 3983
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_self_recovery(mut dev: *mut device, mut reason: u32) -> i32 {
    cnss_schedule_recovery(dev, reason);
    return (0 as i32);
}

// source line 3991
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_schedule_recovery(mut dev: *mut device, mut reason: u32) {
    let mut plat_priv: *mut cnss_plat_data = cnss_bus_dev_to_plat_priv(dev);
    let mut data: *mut cnss_recovery_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_recovery_data);
    let mut gfp: i32 = (((3264 as u32)) as i32);
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((11 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((11 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        cnss_bus_update_status(plat_priv, (((4 as i32)) as u32));
    }
    if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((5 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((5 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((7 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((7 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_schedule_recovery\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Driver unload or idle shutdown is in progress, ignore schedule recovery\n\0".as_ptr()) as *mut u8));
        return;
    }
    if (((((((preempt_count()) as u64)) & ((4278255360 as u64)))) != 0) || (((({ let mut _flags: u64 = 0 as u64;
{
    (1 as i32);
    _flags = arch_local_save_flags();
}
{ (1 as i32);
arch_irqs_disabled_flags(_flags) } }) as i32)) != 0)) {
        gfp = (((2080 as u32)) as i32);
    }
    data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((4u64), ((gfp) as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((4u64), ((gfp) as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut cnss_recovery_data);
    if (!(!(data).is_null())) {
        return;
    }
    (*(data)).reason = reason;
    cnss_driver_event_post(plat_priv, (((9 as i32)) as u32), (0 as u32), ((data) as *mut core::ffi::c_void));
}

// source line 4021
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_force_fw_assert(mut dev: *mut device) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = cnss_bus_dev_to_plat_priv(dev);
    if (!(!(plat_priv).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_force_fw_assert\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"plat_priv is NULL\n\0".as_ptr()) as *mut u8));
        return ((19 as i32)).wrapping_neg();
    }
    if (((*(plat_priv)).device_id) == ((((62 as i32)) as u64))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_force_fw_assert\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Forced FW assert is not supported\n\0".as_ptr()) as *mut u8));
        return ((95 as i32)).wrapping_neg();
    }
    if (cnss_bus_is_device_down(plat_priv)) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_force_fw_assert\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Device is already in bad state, ignore force assert\n\0".as_ptr()) as *mut u8));
        return (0 as i32);
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((9 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((9 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_force_fw_assert\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Recovery is already in progress, ignore forced FW assert\n\0".as_ptr()) as *mut u8));
        return (0 as i32);
    }
    if (((((((preempt_count()) as u64)) & ((4278255360 as u64)))) != 0) || (((({ let mut _flags: u64 = 0 as u64;
{
    (1 as i32);
    _flags = arch_local_save_flags();
}
{ (1 as i32);
arch_irqs_disabled_flags(_flags) } }) as i32)) != 0)) {
        cnss_driver_event_post(plat_priv, (((10 as i32)) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    } else {
        cnss_bus_force_fw_assert_hdlr(plat_priv);
    }
    return (0 as i32);
}

// source line 4056
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_force_collect_rddm(mut dev: *mut device) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    let mut timeout: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    '__lbl_wait_rddm: {
        plat_priv = cnss_bus_dev_to_plat_priv(dev);
        ret = (0 as i32);
        if (!(!(plat_priv).is_null())) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_force_collect_rddm\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"plat_priv is NULL\n\0".as_ptr()) as *mut u8));
            return ((19 as i32)).wrapping_neg();
        }
        if (((*(plat_priv)).device_id) == ((((62 as i32)) as u64))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_force_collect_rddm\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Force collect rddm is not supported\n\0".as_ptr()) as *mut u8));
            return ((95 as i32)).wrapping_neg();
        }
        if (cnss_bus_is_device_down(plat_priv)) != 0 {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_force_collect_rddm\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Device is already in bad state, wait to collect rddm\n\0".as_ptr()) as *mut u8));
            break '__lbl_wait_rddm;
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((9 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((9 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_force_collect_rddm\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Recovery is already in progress, wait to collect rddm\n\0".as_ptr()) as *mut u8));
            break '__lbl_wait_rddm;
        }
        if ((((((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((5 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((5 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0))) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((6 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((6 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0))) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((7 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((7 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_force_collect_rddm\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Loading/Unloading/idle restart/shutdown is in progress, ignore forced collect rddm\n\0".as_ptr()) as *mut u8));
            return (0 as i32);
        }
        ret = cnss_bus_force_fw_assert_hdlr(plat_priv);
        if (ret) != 0 {
            return ret;
        }
    } // label: wait_rddm
    reinit_completion((((&raw mut (*(plat_priv)).rddm_complete)) as *mut completion));
    timeout = cnss_get_timeout(plat_priv, (((5 as i32)) as u32));
    ret = ((wait_for_completion_timeout((((&raw mut (*(plat_priv)).rddm_complete)) as *mut completion), msecs_to_jiffies(timeout))) as i32);
    if (!((ret) != 0)) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_force_collect_rddm\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Timeout (%ums) waiting for RDDM to complete\n\0".as_ptr()) as *mut u8), timeout);
        ret = ((110 as i32)).wrapping_neg();
    } else {
        if ((ret) > ((0 as i32))) {
            ret = (0 as i32);
        }
    }
    return ret;
    0 as i32
}

// source line 4111
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_qmi_send_get(mut dev: *mut device) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = cnss_bus_dev_to_plat_priv(dev);
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        return (0 as i32);
    }
    return cnss_bus_qmi_send_get(plat_priv);
}

// source line 4122
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_qmi_send_put(mut dev: *mut device) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = cnss_bus_dev_to_plat_priv(dev);
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        return (0 as i32);
    }
    return cnss_bus_qmi_send_put(plat_priv);
}

// source line 4133
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_qmi_send(mut dev: *mut device, mut r#type: i32, mut cmd: *mut core::ffi::c_void, mut cmd_len: i32, mut cb_ctx: *mut core::ffi::c_void, mut cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, i32) -> i32>) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = cnss_bus_dev_to_plat_priv(dev);
    let mut ret: i32 = 0 as i32;
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(plat_priv)).get_info_cb = cb;
    (*(plat_priv)).get_info_cb_ctx = cb_ctx;
    ret = cnss_wlfw_get_info_send_sync(plat_priv, r#type, cmd, cmd_len);
    if (ret) != 0 {
        (*(plat_priv)).get_info_cb = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, i32) -> i32>::None);
        (*(plat_priv)).get_info_cb_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    return ret;
}

// source line 4159
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_register_driver_async_data_cb(mut dev: *mut device, mut cb_ctx: *mut core::ffi::c_void, mut cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u16, *mut core::ffi::c_void, i32) -> i32>) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = cnss_bus_dev_to_plat_priv(dev);
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(plat_priv)).get_driver_async_data_cb = cb;
    (*(plat_priv)).get_driver_async_data_ctx = cb_ctx;
    return (0 as i32);
}

// source line 4178
unsafe extern "C" fn cnss_cold_boot_cal_start_hdlr(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut retry: u32 = 0 as u32;
    let mut timeout: u32 = 0 as u32;
    let mut __ret_warn_on: i32 = 0 as i32;
    let mut __ret_warn_on__1: i32 = 0 as i32;
    '__lbl_out: {
        '__lbl_mark_cal_fail: {
            ret = (0 as i32);
            retry = (0 as u32);
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((17 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((17 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_cold_boot_cal_start_hdlr\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Calibration complete. Ignore calibration req\n\0".as_ptr()) as *mut u8));
                break '__lbl_out;
            } else {
                if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_cold_boot_cal_start_hdlr\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Calibration in progress. Ignore new calibration req\n\0".as_ptr()) as *mut u8));
                    break '__lbl_out;
                } else {
                    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((24 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((24 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_cold_boot_cal_start_hdlr\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Calibration deferred as WLAN device disabled\n\0".as_ptr()) as *mut u8));
                        break '__lbl_out;
                    }
                }
            }
            if ((((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((8 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((8 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0))) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_cold_boot_cal_start_hdlr\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"WLAN in mission mode before cold boot calibration\n\0".as_ptr()) as *mut u8));
                {
                    {
                        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_cold_boot_cal_start_hdlr\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"ASSERT at line %d\n\0".as_ptr()) as *mut u8), (4198 as i32));
                        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_cnss2_main_7();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            '__kf_loop_1: while (({ let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __old }) < ((((100 as i32)) as u32))) {
                if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((22 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((22 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                    break '__kf_loop_1;
                }
                msleep((((500 as i32)) as u32));
                if ((retry) == ((((100 as i32)) as u32))) {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_cold_boot_cal_start_hdlr\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Calibration start failed as PCI probe not complete\n\0".as_ptr()) as *mut u8));
                    {
                        {
                            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_cold_boot_cal_start_hdlr\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"ASSERT at line %d\n\0".as_ptr()) as *mut u8), (4209 as i32));
                            { let mut __ret_warn_on__1: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on__1) != 0) {
    __kabi_asm_cnss2_main_8();
}
((core::hint::unlikely((__ret_warn_on__1) != 0)) as i64) };
                        }
                    }
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_mark_cal_fail;
                }
            }
            match (((*(plat_priv)).device_id) as i128) {
                4352 | 4353 | 4355 | 4359 | 4362 | 4366 | 4370 | 4369 => '__kf_sw_2: {
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_cold_boot_cal_start_hdlr\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Not supported for device ID 0x%lx\n\0".as_ptr()) as *mut u8), (*(plat_priv)).device_id);
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_mark_cal_fail;
                },
            }
            set_bit((((3 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((23 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((23 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                timeout = cnss_get_timeout(plat_priv, (((3 as i32)) as u32));
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_cold_boot_cal_start_hdlr\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Restarting calibration %ds timeout\n\0".as_ptr()) as *mut u8), { let __a: u32 = timeout; let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b });
                if cancel_delayed_work_sync((((&raw mut (*(plat_priv)).wlan_reg_driver_work)) as *mut delayed_work)) {
                    schedule_delayed_work((((&raw mut (*(plat_priv)).wlan_reg_driver_work)) as *mut delayed_work), msecs_to_jiffies(timeout));
                }
            }
            reinit_completion((((&raw mut (*(plat_priv)).cal_complete)) as *mut completion));
            ret = cnss_bus_dev_powerup(plat_priv);
        } // label: mark_cal_fail
        if (ret) != 0 {
            complete((((&raw mut (*(plat_priv)).cal_complete)) as *mut completion));
            clear_bit((((3 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
            (*(plat_priv)).cal_done = (((2 as i32)) as u8);
            set_bit((((17 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
            if (((((*(plat_priv)).device_id) == ((((62 as i32)) as u64)))) || ((((*(plat_priv)).device_id) == ((((4354 as i32)) as u64))))) {
                if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((23 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((23 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                    break '__lbl_out;
                }
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_cold_boot_cal_start_hdlr\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Schedule WLAN driver load\n\0".as_ptr()) as *mut u8));
                if cancel_delayed_work_sync((((&raw mut (*(plat_priv)).wlan_reg_driver_work)) as *mut delayed_work)) {
                    schedule_delayed_work((((&raw mut (*(plat_priv)).wlan_reg_driver_work)) as *mut delayed_work), (0 as u64));
                }
            }
        }
    } // label: out
    return ret;
    0 as i32
}

// source line 4271
unsafe extern "C" fn cnss_cold_boot_cal_done_hdlr(mut plat_priv: *mut cnss_plat_data, mut data: *mut core::ffi::c_void) -> i32 {
    let mut cal_info: *mut cnss_cal_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_cal_info);
    '__lbl_out: {
        '__lbl_skip_shutdown: {
            cal_info = ((data) as *mut cnss_cal_info);
            if (((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0))) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((17 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((17 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                break '__lbl_out;
            }
            match (((*(cal_info)).cal_status) as i128) {
                0 => '__kf_sw_1: {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_cold_boot_cal_done_hdlr\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Calibration completed successfully\n\0".as_ptr()) as *mut u8));
                    (*(plat_priv)).cal_done = (((1 as i32)) as u8);
                    break '__kf_sw_1;
                },
                1 | 2 => '__kf_sw_1: {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_cold_boot_cal_done_hdlr\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Calibration failed. Status: %d, force shutdown\n\0".as_ptr()) as *mut u8), (*(cal_info)).cal_status);
                    break '__kf_sw_1;
                },
                _ => '__kf_sw_1: {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_cold_boot_cal_done_hdlr\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unknown calibration status: %u\n\0".as_ptr()) as *mut u8), (*(cal_info)).cal_status);
                    break '__kf_sw_1;
                },
            }
            cnss_wlfw_wlan_mode_send_sync(plat_priv, (((4 as i32)) as u32));
            cnss_bus_free_qdss_mem(plat_priv);
            cnss_release_antenna_sharing(plat_priv);
            if (((*(plat_priv)).device_id) == ((((4354 as i32)) as u64))) {
                break '__lbl_skip_shutdown;
            }
            cnss_bus_dev_shutdown(plat_priv);
            msleep((((100 as i32)) as u32));
        } // label: skip_shutdown
        complete((((&raw mut (*(plat_priv)).cal_complete)) as *mut completion));
        clear_bit((((3 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
        set_bit((((17 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
        if (((*(cal_info)).cal_status) == ((0 as u32))) {
            cnss_cal_mem_upload_to_file(plat_priv);
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((21 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((21 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                cnss_driver_event_post(plat_priv, (((25 as i32)) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            }
            if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((23 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((23 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                break '__lbl_out;
            }
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_cold_boot_cal_done_hdlr\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Schedule WLAN driver load\n\0".as_ptr()) as *mut u8));
            if cancel_delayed_work_sync((((&raw mut (*(plat_priv)).wlan_reg_driver_work)) as *mut delayed_work)) {
                schedule_delayed_work((((&raw mut (*(plat_priv)).wlan_reg_driver_work)) as *mut delayed_work), (0 as u64));
            }
        }
    } // label: out
    kfree(((data) as *const core::ffi::c_void));
    return (0 as i32);
    0 as i32
}

// source line 4333
unsafe extern "C" fn cnss_power_up_hdlr(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut ret: i32 = cnss_bus_dev_powerup(plat_priv);
    if (ret) != 0 {
        clear_bit((((6 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
    }
    return ret;
}

// source line 4344
unsafe extern "C" fn cnss_power_down_hdlr(mut plat_priv: *mut cnss_plat_data) -> i32 {
    cnss_bus_dev_shutdown(plat_priv);
    return (0 as i32);
}

// source line 4351
unsafe extern "C" fn cnss_qdss_trace_req_mem_hdlr(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut ret: i32 = (0 as i32);
    ret = cnss_bus_alloc_qdss_mem(plat_priv);
    if ((ret) < ((0 as i32))) {
        return ret;
    }
    return cnss_wlfw_qdss_trace_mem_info_send_sync(plat_priv);
}

// source line 4362
unsafe extern "C" fn cnss_get_fw_mem_pa_to_va(mut fw_mem: *mut cnss_fw_mem, mut mem_seg_len: u32, mut pa: u64, mut size: u32) -> *mut core::ffi::c_void {
    let mut i: i32 = (0 as i32);
    let mut offset: u64 = (0 as u64);
    let mut va: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut local_pa: u64 = 0 as u64;
    let mut local_size: u32 = 0 as u32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (mem_seg_len))) { break '__kf_loop_1; }
            if ((i) == ((11 as i32))) {
                continue '__kf_loop_1;
            }
            local_pa = ((*(fw_mem).wrapping_offset((i) as isize))).pa;
            local_size = ((((*(fw_mem).wrapping_offset((i) as isize))).size) as u32);
            if ((((pa) == (local_pa))) && (((size) <= (local_size)))) {
                va = ((*(fw_mem).wrapping_offset((i) as isize))).va;
                break '__kf_loop_1;
            }
            if ((((((pa) > (local_pa))) && (((pa) < (((local_pa).wrapping_add(((local_size) as u64)))))))) && (((((pa).wrapping_add(((size) as u64)))) <= (((local_pa).wrapping_add(((local_size) as u64))))))) {
                offset = ((pa).wrapping_sub(local_pa));
                va = (((((*(fw_mem).wrapping_offset((i) as isize))).va) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void);
                break '__kf_loop_1;
            }
        }
    }
    return va;
}

// source line 4392
unsafe extern "C" fn cnss_fw_mem_file_save_hdlr(mut plat_priv: *mut cnss_plat_data, mut data: *mut core::ffi::c_void) -> i32 {
    let mut event_data: *mut cnss_qmi_event_fw_mem_file_save_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_qmi_event_fw_mem_file_save_data);
    let mut fw_mem_seg: *mut cnss_fw_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_fw_mem);
    let mut ret: i32 = 0 as i32;
    let mut va: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut i: u32 = 0 as u32;
    let mut fw_mem_seg_len: u32 = 0 as u32;
    '__lbl_invalid_mem_save: {
        event_data = ((data) as *mut cnss_qmi_event_fw_mem_file_save_data);
        ret = (0 as i32);
        va = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        match (((*(event_data)).mem_type) as i128) {
            1 => '__kf_sw_1: {
                if (!(((*(plat_priv)).fw_mem_seg_len) != 0)) {
                    break '__lbl_invalid_mem_save;
                }
                fw_mem_seg = (((&raw mut (*(plat_priv)).fw_mem)) as *mut cnss_fw_mem);
                fw_mem_seg_len = (*(plat_priv)).fw_mem_seg_len;
                break '__kf_sw_1;
            },
            6 => '__kf_sw_1: {
                if (!(((*(plat_priv)).qdss_mem_seg_len) != 0)) {
                    break '__lbl_invalid_mem_save;
                }
                fw_mem_seg = (((&raw mut (*(plat_priv)).qdss_mem)) as *mut cnss_fw_mem);
                fw_mem_seg_len = (*(plat_priv)).qdss_mem_seg_len;
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                break '__lbl_invalid_mem_save;
            },
        }
        {
            i = (0 as u32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(event_data)).mem_seg_len))) { break '__kf_loop_2; }
                va = cnss_get_fw_mem_pa_to_va(fw_mem_seg, fw_mem_seg_len, ((*((((&raw mut (*(event_data)).mem_seg)) as *mut cnss_mem_seg)).wrapping_offset((i) as isize))).addr, ((*((((&raw mut (*(event_data)).mem_seg)) as *mut cnss_mem_seg)).wrapping_offset((i) as isize))).size);
                if (!(!(va).is_null())) {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_fw_mem_file_save_hdlr\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Fail to find matching va of pa %pa for mem type: %d\n\0".as_ptr()) as *mut u8), (((&raw mut ((*((((&raw mut (*(event_data)).mem_seg)) as *mut cnss_mem_seg)).wrapping_offset((i) as isize))).addr)) as *mut u64), (*(event_data)).mem_type);
                    ret = ((22 as i32)).wrapping_neg();
                    break '__kf_loop_2;
                }
                ret = cnss_genl_send_msg(va, (((1 as i32)) as u8), (((&raw mut (*(event_data)).file_name)) as *mut u8), ((*((((&raw mut (*(event_data)).mem_seg)) as *mut cnss_mem_seg)).wrapping_offset((i) as isize))).size);
                if ((ret) < ((0 as i32))) {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_fw_mem_file_save_hdlr\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Fail to save fw mem data: %d\n\0".as_ptr()) as *mut u8), ret);
                    break '__kf_loop_2;
                }
            }
        }
        kfree(((data) as *const core::ffi::c_void));
        return ret;
    } // label: invalid_mem_save
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_fw_mem_file_save_hdlr\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"FW Mem type %d not allocated. Invalid save request\n\0".as_ptr()) as *mut u8), (*(event_data)).mem_type);
    kfree(((data) as *const core::ffi::c_void));
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 4450
unsafe extern "C" fn cnss_qdss_trace_free_hdlr(mut plat_priv: *mut cnss_plat_data) -> i32 {
    cnss_bus_free_qdss_mem(plat_priv);
    return (0 as i32);
}

// source line 4457
unsafe extern "C" fn cnss_qdss_trace_req_data_hdlr(mut plat_priv: *mut cnss_plat_data, mut data: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut event_data: *mut cnss_qmi_event_fw_mem_file_save_data = ((data) as *mut cnss_qmi_event_fw_mem_file_save_data);
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    ret = cnss_wlfw_qdss_data_send_sync(plat_priv, (((&raw mut (*(event_data)).file_name)) as *mut u8), (*(event_data)).total_size);
    kfree(((data) as *const core::ffi::c_void));
    return ret;
}

// source line 4473
unsafe extern "C" fn cnss_resume_post_sol_hdlr(mut plat_priv: *mut cnss_plat_data, mut data: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    cnss_bus_recover_link_post_sol(plat_priv);
    kfree(((data) as *const core::ffi::c_void));
    return ret;
}

// source line 4496
unsafe extern "C" fn cnss_xo_trim_ind_hdlr(mut plat_priv: *mut cnss_plat_data, mut data: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        ret = ((22 as i32)).wrapping_neg();
        if (!(!(data).is_null())) {
            break '__lbl_out;
        }
        ((*(plat_priv)).xo_trim_conf).trim_val = (*(((data) as *mut u8)));
        kfree(((data) as *const core::ffi::c_void));
        ret = cnss_xo_trim_perform((((&raw mut (*(plat_priv)).xo_trim_conf)) as *mut cnss_xo_trim_config));
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_xo_trim_ind_hdlr\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"XO trim result with value(%u): %d\n\0".as_ptr()) as *mut u8), ((((*(plat_priv)).xo_trim_conf).trim_val) as i32), ret);
    } // label: out
    return cnss_wlfw_xo_trim_result_send_sync(plat_priv, ret);
    0 as i32
}

// source line 4524
unsafe extern "C" fn cnss_xdump_update_config(mut plat_priv: *mut cnss_plat_data) {
    let mut xdump_helper: *mut cnss_xdump_helper = (((&raw mut (*(plat_priv)).xdump_helper)) as *mut cnss_xdump_helper);
    let mut user_cap: *mut cnss_xdump_cap = (((&raw mut (*(xdump_helper)).user_cap)) as *mut cnss_xdump_cap);
    let mut wl_cap: *mut cnss_xdump_cap = (((&raw mut (*(xdump_helper)).wl_cap)) as *mut cnss_xdump_cap);
    let mut bt_cap: *mut cnss_xdump_cap = (((&raw mut (*(xdump_helper)).bt_cap)) as *mut cnss_xdump_cap);
    (*(xdump_helper)).wl_over_bt_enabled = (((if (((((((((((cnss_xdump_cap::__bf_get_wl_over_bt(((user_cap) as *const cnss_xdump_cap))) as i32)) != 0) && ((((cnss_xdump_cap::__bf_get_indicated(((bt_cap) as *const cnss_xdump_cap))) as i32)) != 0))) && ((((cnss_xdump_cap::__bf_get_wl_over_bt(((bt_cap) as *const cnss_xdump_cap))) as i32)) != 0))) && ((((cnss_xdump_cap::__bf_get_indicated(((wl_cap) as *const cnss_xdump_cap))) as i32)) != 0))) && ((((cnss_xdump_cap::__bf_get_wl_over_bt(((wl_cap) as *const cnss_xdump_cap))) as i32)) != 0)) { (1 as i32) } else { (0 as i32) })) as u8);
    (*(xdump_helper)).bt_over_wlan_enabled = (((if (((((((((((cnss_xdump_cap::__bf_get_bt_over_wl(((user_cap) as *const cnss_xdump_cap))) as i32)) != 0) && ((((cnss_xdump_cap::__bf_get_indicated(((bt_cap) as *const cnss_xdump_cap))) as i32)) != 0))) && ((((cnss_xdump_cap::__bf_get_bt_over_wl(((bt_cap) as *const cnss_xdump_cap))) as i32)) != 0))) && ((((cnss_xdump_cap::__bf_get_indicated(((wl_cap) as *const cnss_xdump_cap))) as i32)) != 0))) && ((((cnss_xdump_cap::__bf_get_bt_over_wl(((wl_cap) as *const cnss_xdump_cap))) as i32)) != 0)) { (1 as i32) } else { (0 as i32) })) as u8);
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_xdump_update_config\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"XDUMP(%d - %d): wl_cap(%d: %d - %d) bt_cap(%d: %d - %d) user_cap(%d: %d - %d)\n\0".as_ptr()) as *mut u8), (((*(xdump_helper)).wl_over_bt_enabled) as i32), (((*(xdump_helper)).bt_over_wlan_enabled) as i32), ((cnss_xdump_cap::__bf_get_indicated(((wl_cap) as *const cnss_xdump_cap))) as i32), ((cnss_xdump_cap::__bf_get_wl_over_bt(((wl_cap) as *const cnss_xdump_cap))) as i32), ((cnss_xdump_cap::__bf_get_bt_over_wl(((wl_cap) as *const cnss_xdump_cap))) as i32), ((cnss_xdump_cap::__bf_get_indicated(((bt_cap) as *const cnss_xdump_cap))) as i32), ((cnss_xdump_cap::__bf_get_wl_over_bt(((bt_cap) as *const cnss_xdump_cap))) as i32), ((cnss_xdump_cap::__bf_get_bt_over_wl(((bt_cap) as *const cnss_xdump_cap))) as i32), ((cnss_xdump_cap::__bf_get_indicated(((user_cap) as *const cnss_xdump_cap))) as i32), ((cnss_xdump_cap::__bf_get_wl_over_bt(((user_cap) as *const cnss_xdump_cap))) as i32), ((cnss_xdump_cap::__bf_get_bt_over_wl(((user_cap) as *const cnss_xdump_cap))) as i32));
}

// source line 4557
unsafe extern "C" fn cnss_xdump_update_user_cap(mut plat_priv: *mut cnss_plat_data, mut wl_over_bt: u8, mut bt_over_wl: u8) {
    let mut user_cap: *mut cnss_xdump_cap = (((&raw mut ((*(plat_priv)).xdump_helper).user_cap)) as *mut cnss_xdump_cap);
    let mut changed: bool = false;
    cnss_xdump_cap::__bf_set_indicated(((user_cap) as *mut cnss_xdump_cap), (((1 as i32)) as u8));
    changed = ((((((cnss_xdump_cap::__bf_get_wl_over_bt(((user_cap) as *const cnss_xdump_cap))) as i32)) != (((wl_over_bt) as i32)))) || (((((cnss_xdump_cap::__bf_get_bt_over_wl(((user_cap) as *const cnss_xdump_cap))) as i32)) != (((bt_over_wl) as i32)))));
    if (!(changed)) {
        return;
    }
    cnss_xdump_cap::__bf_set_wl_over_bt(((user_cap) as *mut cnss_xdump_cap), wl_over_bt);
    cnss_xdump_cap::__bf_set_bt_over_wl(((user_cap) as *mut cnss_xdump_cap), bt_over_wl);
    cnss_xdump_update_config(plat_priv);
}

// source line 4587
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_xdump_update_wl_cap(mut plat_priv: *mut cnss_plat_data, mut wl_over_bt: u8, mut bt_over_wl: u8) -> i32 {
    let mut wl_cap: *mut cnss_xdump_cap = (((&raw mut ((*(plat_priv)).xdump_helper).wl_cap)) as *mut cnss_xdump_cap);
    let mut sram_size: u32 = (*(plat_priv)).sram_dump_size;
    let mut send_arrival: bool = (((((!((cnss_xdump_cap::__bf_get_indicated(((wl_cap) as *const cnss_xdump_cap))) != 0))) || (((((cnss_xdump_cap::__bf_get_wl_over_bt(((wl_cap) as *const cnss_xdump_cap))) as i32)) != (((wl_over_bt) as i32)))))) || (((((cnss_xdump_cap::__bf_get_bt_over_wl(((wl_cap) as *const cnss_xdump_cap))) as i32)) != (((bt_over_wl) as i32)))));
    if (!(send_arrival)) {
        return (0 as i32);
    }
    cnss_xdump_cap::__bf_set_indicated(((wl_cap) as *mut cnss_xdump_cap), (((1 as i32)) as u8));
    cnss_xdump_cap::__bf_set_wl_over_bt(((wl_cap) as *mut cnss_xdump_cap), wl_over_bt);
    cnss_xdump_cap::__bf_set_bt_over_wl(((wl_cap) as *mut cnss_xdump_cap), bt_over_wl);
    cnss_xdump_update_config(plat_priv);
    return cnss_genl_send_xdump_wlan_arrival(cnss_xdump_cap::__bf_get_wl_over_bt(((wl_cap) as *const cnss_xdump_cap)), cnss_xdump_cap::__bf_get_bt_over_wl(((wl_cap) as *const cnss_xdump_cap)), (0 as u32), sram_size);
}

// source line 4626
unsafe extern "C" fn cnss_xdump_update_bt_cap(mut plat_priv: *mut cnss_plat_data, mut wl_over_bt: u8, mut bt_over_wl: u8) -> i32 {
    let mut wl_cap: *mut cnss_xdump_cap = (((&raw mut ((*(plat_priv)).xdump_helper).wl_cap)) as *mut cnss_xdump_cap);
    let mut bt_cap: *mut cnss_xdump_cap = (((&raw mut ((*(plat_priv)).xdump_helper).bt_cap)) as *mut cnss_xdump_cap);
    cnss_xdump_cap::__bf_set_indicated(((bt_cap) as *mut cnss_xdump_cap), (((1 as i32)) as u8));
    cnss_xdump_cap::__bf_set_wl_over_bt(((bt_cap) as *mut cnss_xdump_cap), wl_over_bt);
    cnss_xdump_cap::__bf_set_bt_over_wl(((bt_cap) as *mut cnss_xdump_cap), bt_over_wl);
    cnss_xdump_update_config(plat_priv);
    return cnss_genl_send_xdump_wlan_arrival(cnss_xdump_cap::__bf_get_wl_over_bt(((wl_cap) as *const cnss_xdump_cap)), cnss_xdump_cap::__bf_get_bt_over_wl(((wl_cap) as *const cnss_xdump_cap)), (0 as u32), (*(plat_priv)).sram_dump_size);
}

// source line 4650
unsafe extern "C" fn cnss_xdump_bt_arrival_hdlr(mut plat_priv: *mut cnss_plat_data, mut data: *mut core::ffi::c_void) -> i32 {
    let mut bt_cap: *mut cnss_xdump_cap = ((data) as *mut cnss_xdump_cap);
    let mut wl_over_bt: u8 = 0 as u8;
    let mut bt_over_wl: u8 = 0 as u8;
    if (!(!(plat_priv).is_null())) {
        kfree(((data) as *const core::ffi::c_void));
        return ((19 as i32)).wrapping_neg();
    }
    wl_over_bt = cnss_xdump_cap::__bf_get_wl_over_bt(((bt_cap) as *const cnss_xdump_cap));
    bt_over_wl = cnss_xdump_cap::__bf_get_bt_over_wl(((bt_cap) as *const cnss_xdump_cap));
    kfree(((data) as *const core::ffi::c_void));
    return cnss_xdump_update_bt_cap(plat_priv, wl_over_bt, bt_over_wl);
}

// source line 4679
unsafe extern "C" fn cnss_xdump_bt_over_wl_req_hdlr(mut plat_priv: *mut cnss_plat_data, mut data: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_ignore: {
        if (!(!(plat_priv).is_null())) {
            ret = ((19 as i32)).wrapping_neg();
            break '__lbl_ignore;
        }
        if (!((((*(plat_priv)).xdump_helper).bt_over_wlan_enabled) != 0)) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_xdump_bt_over_wl_req_hdlr\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"XDUMP: bt_over_wlan NOT enabled, bt_cap(%d: %d) wl_cap(%d: %d) user_config(%d: %d)\n\0".as_ptr()) as *mut u8), ((cnss_xdump_cap::__bf_get_indicated((((&raw mut ((*(plat_priv)).xdump_helper).bt_cap)) as *const cnss_xdump_cap))) as i32), ((cnss_xdump_cap::__bf_get_bt_over_wl((((&raw mut ((*(plat_priv)).xdump_helper).bt_cap)) as *const cnss_xdump_cap))) as i32), ((cnss_xdump_cap::__bf_get_indicated((((&raw mut ((*(plat_priv)).xdump_helper).wl_cap)) as *const cnss_xdump_cap))) as i32), ((cnss_xdump_cap::__bf_get_bt_over_wl((((&raw mut ((*(plat_priv)).xdump_helper).wl_cap)) as *const cnss_xdump_cap))) as i32), ((cnss_xdump_cap::__bf_get_indicated((((&raw mut ((*(plat_priv)).xdump_helper).user_cap)) as *const cnss_xdump_cap))) as i32), ((cnss_xdump_cap::__bf_get_bt_over_wl((((&raw mut ((*(plat_priv)).xdump_helper).user_cap)) as *const cnss_xdump_cap))) as i32));
            ret = ((95 as i32)).wrapping_neg();
            break '__lbl_ignore;
        }
        if (((*(plat_priv)).xdump_helper).dumping_wl_over_bt) != 0 {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_xdump_bt_over_wl_req_hdlr\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Collect WLAN dump over BT is in progress\n\0".as_ptr()) as *mut u8));
            return ((22 as i32)).wrapping_neg();
        }
        if (((*(plat_priv)).xdump_helper).dumping_bt_over_wl) != 0 {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_xdump_bt_over_wl_req_hdlr\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Collect BT dump over WLAN is in progress\n\0".as_ptr()) as *mut u8));
            ret = ((114 as i32)).wrapping_neg();
            break '__lbl_ignore;
        }
        if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_xdump_bt_over_wl_req_hdlr\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"FW not ready\n\0".as_ptr()) as *mut u8));
            ret = ((13 as i32)).wrapping_neg();
            break '__lbl_ignore;
        }
        if ((((((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((9 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((9 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((11 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((11 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0))) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((5 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((5 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0))) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((7 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((7 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_xdump_bt_over_wl_req_hdlr\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Ignore BT dump request\n\0".as_ptr()) as *mut u8));
            ret = ((16 as i32)).wrapping_neg();
            break '__lbl_ignore;
        }
        ((*(plat_priv)).xdump_helper).dumping_bt_over_wl = (((1 as i32)) as u8);
        ret = cnss_wlfw_req_bt_dump_send_sync(plat_priv);
        if (ret) != 0 {
            ((*(plat_priv)).xdump_helper).dumping_bt_over_wl = (0 as u8);
            break '__lbl_ignore;
        }
        cnss_bus_start_xdump_timer(plat_priv);
        return (0 as i32);
    } // label: ignore
    return cnss_genl_send_xdump_bt_over_wl_resp(ret);
    0 as i32
}

// source line 4741
unsafe extern "C" fn cnss_driver_event_work(mut work: *mut work_struct) {
    let mut plat_priv: *mut cnss_plat_data = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((648 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_plat_data) };
    let mut event: *mut cnss_driver_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_driver_event);
    let mut flags: u64 = 0 as u64;
    let mut ret: i32 = (0 as i32);
    if (!(!(plat_priv).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_driver_event_work\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"plat_priv is NULL!\n\0".as_ptr()) as *mut u8));
        return;
    }
    cnss_pm_stay_awake(plat_priv);
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(plat_priv)).event_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    (*(plat_priv)).cnss_event_work_task = get_current();
    '__kf_loop_1: while (!((list_empty((((((&raw mut (*(plat_priv)).event_list)) as *mut list_head)) as *const list_head))) != 0)) {
        event = { {
}
((((((((*((((&raw mut (*(plat_priv)).event_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_driver_event) };
        list_del((((&raw mut (*(event)).list)) as *mut list_head));
        spin_unlock_irqrestore((((&raw mut (*(plat_priv)).event_lock)) as *mut spinlock), flags);
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_driver_event_work\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Processing driver event: %s%s(%d), state: 0x%lx\n\0".as_ptr()) as *mut u8), cnss_driver_event_to_str((*(event)).r#type), (if ((((*(event)).sync) as i32)) != 0 { ((b"-sync\0".as_ptr()) as *mut u8) } else { ((b"\0".as_ptr()) as *mut u8) }), (*(event)).r#type, (*(plat_priv)).driver_state);
        let __kf_sw_s_2: usize = match (((*(event)).r#type) as i128) {
            0 => 0,
            1 => 1,
            2 => 2,
            3 => 3,
            4 => 4,
            5 => 5,
            6 => 6,
            7 => 7,
            8 => 8,
            9 => 9,
            10 => 10,
            13 => 11,
            11 => 12,
            14 => 13,
            12 => 14,
            15 => 15,
            16 => 16,
            17 => 17,
            18 => 18,
            19 => 19,
            20 => 20,
            21 => 21,
            22 => 22,
            23 => 23,
            24 => 24,
            25 => 25,
            26 => 26,
            _ => 27,
        };
        '__kf_sw_2: {
            if __kf_sw_s_2 <= 0 {
                ret = cnss_wlfw_server_arrive(plat_priv, (*(event)).data);
                break '__kf_sw_2;
            }
            if __kf_sw_s_2 <= 1 {
                ret = cnss_wlfw_server_exit(plat_priv);
                break '__kf_sw_2;
            }
            if __kf_sw_s_2 <= 2 {
                ret = cnss_bus_alloc_fw_mem(plat_priv);
                if (ret) != 0 {
                    break '__kf_sw_2;
                }
                ret = cnss_wlfw_respond_mem_send_sync(plat_priv);
                break '__kf_sw_2;
            }
            if __kf_sw_s_2 <= 3 {
                ret = cnss_fw_mem_ready_hdlr(plat_priv);
                break '__kf_sw_2;
            }
            if __kf_sw_s_2 <= 4 {
                ret = cnss_fw_ready_hdlr(plat_priv);
                break '__kf_sw_2;
            }
            if __kf_sw_s_2 <= 5 {
                ret = cnss_cold_boot_cal_start_hdlr(plat_priv);
                break '__kf_sw_2;
            }
            if __kf_sw_s_2 <= 6 {
                ret = cnss_cold_boot_cal_done_hdlr(plat_priv, (*(event)).data);
                break '__kf_sw_2;
            }
            if __kf_sw_s_2 <= 7 {
                ret = cnss_bus_register_driver_hdlr(plat_priv, (*(event)).data);
                break '__kf_sw_2;
            }
            if __kf_sw_s_2 <= 8 {
                ret = cnss_bus_unregister_driver_hdlr(plat_priv);
                break '__kf_sw_2;
            }
            if __kf_sw_s_2 <= 9 {
                ret = cnss_driver_recovery_hdlr(plat_priv, (*(event)).data);
                break '__kf_sw_2;
            }
            if __kf_sw_s_2 <= 10 {
                ret = cnss_bus_force_fw_assert_hdlr(plat_priv);
                break '__kf_sw_2;
            }
            if __kf_sw_s_2 <= 11 {
                set_bit((((6 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
            }
            if __kf_sw_s_2 <= 12 {
                ret = cnss_power_up_hdlr(plat_priv);
                break '__kf_sw_2;
            }
            if __kf_sw_s_2 <= 13 {
                set_bit((((7 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
            }
            if __kf_sw_s_2 <= 14 {
                ret = cnss_power_down_hdlr(plat_priv);
                break '__kf_sw_2;
            }
            if __kf_sw_s_2 <= 15 {
                ret = cnss_process_wfc_call_ind_event(plat_priv, (*(event)).data);
                break '__kf_sw_2;
            }
            if __kf_sw_s_2 <= 16 {
                ret = cnss_process_twt_cfg_ind_event(plat_priv, (*(event)).data);
                break '__kf_sw_2;
            }
            if __kf_sw_s_2 <= 17 {
                ret = cnss_qdss_trace_req_mem_hdlr(plat_priv);
                break '__kf_sw_2;
            }
            if __kf_sw_s_2 <= 18 {
                ret = cnss_fw_mem_file_save_hdlr(plat_priv, (*(event)).data);
                break '__kf_sw_2;
            }
            if __kf_sw_s_2 <= 19 {
                ret = cnss_qdss_trace_free_hdlr(plat_priv);
                break '__kf_sw_2;
            }
            if __kf_sw_s_2 <= 20 {
                ret = cnss_qdss_trace_req_data_hdlr(plat_priv, (*(event)).data);
                break '__kf_sw_2;
            }
            if __kf_sw_s_2 <= 21 {
                ret = cnss_resume_post_sol_hdlr(plat_priv, (*(event)).data);
                break '__kf_sw_2;
            }
            if __kf_sw_s_2 <= 22 {
                ret = cnss_xo_trim_ind_hdlr(plat_priv, (*(event)).data);
                break '__kf_sw_2;
            }
            if __kf_sw_s_2 <= 23 {
                ret = cnss_xdump_bt_arrival_hdlr(plat_priv, (*(event)).data);
                break '__kf_sw_2;
            }
            if __kf_sw_s_2 <= 24 {
                ret = cnss_xdump_bt_over_wl_req_hdlr(plat_priv, (*(event)).data);
                break '__kf_sw_2;
            }
            if __kf_sw_s_2 <= 25 {
                ret = cnss_caldb_rddm_reuse(plat_priv, ((1 as i32)) != 0);
                break '__kf_sw_2;
            }
            if __kf_sw_s_2 <= 26 {
                ret = cnss_caldb_rddm_reuse(plat_priv, ((0 as i32)) != 0);
                break '__kf_sw_2;
            }
            if __kf_sw_s_2 <= 27 {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_driver_event_work\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Invalid driver event type: %d\0".as_ptr()) as *mut u8), (*(event)).r#type);
                kfree(((event) as *const core::ffi::c_void));
                {
                    {
                        (1 as i32);
                        flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(plat_priv)).event_lock)) as *mut spinlock)));
                    }
                    {
                    }
                    {
                    }
                }
                continue '__kf_loop_1;
            }
        }
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(plat_priv)).event_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        if (*(event)).sync {
            (*(event)).ret = ret;
            complete((((&raw mut (*(event)).complete)) as *mut completion));
            continue '__kf_loop_1;
        }
        spin_unlock_irqrestore((((&raw mut (*(plat_priv)).event_lock)) as *mut spinlock), flags);
        kfree(((event) as *const core::ffi::c_void));
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(plat_priv)).event_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
    }
    spin_unlock_irqrestore((((&raw mut (*(plat_priv)).event_lock)) as *mut spinlock), flags);
    cnss_pm_relax(plat_priv);
}

// source line 5022
unsafe extern "C" fn cnss_panic_handler(mut nb: *mut notifier_block, mut action: u64, mut data: *mut core::ffi::c_void) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = { {
}
(((((((nb) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((448 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_plat_data) };
    cnss_bus_dev_crash_shutdown(plat_priv);
    return (0 as i32);
}

// source line 5033
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_register_subsys(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    ((*(plat_priv)).panic_nb).notifier_call = Some(cnss_panic_handler);
    ret = atomic_notifier_chain_register((((&raw mut (panic_notifier_list))) as *mut atomic_notifier_head), (((&raw mut (*(plat_priv)).panic_nb)) as *mut notifier_block));
    if (ret) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_register_subsys\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to register panic handler\n\0".as_ptr()) as *mut u8));
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 5051
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_unregister_subsys(mut plat_priv: *mut cnss_plat_data) {
    let mut ret: i32 = atomic_notifier_chain_unregister((((&raw mut (panic_notifier_list))) as *mut atomic_notifier_head), (((&raw mut (*(plat_priv)).panic_nb)) as *mut notifier_block));
    if (ret) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_unregister_subsys\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to unregister panic handler\n\0".as_ptr()) as *mut u8));
    }
}

// source line 5062
unsafe extern "C" fn cnss_create_ramdump_device(mut plat_priv: *mut cnss_plat_data) -> *mut core::ffi::c_void {
    return (((((&raw mut (*((*(plat_priv)).plat_dev)).dev)) as *mut device)) as *mut core::ffi::c_void);
}

// source line 5067
unsafe extern "C" fn cnss_destroy_ramdump_device(mut plat_priv: *mut cnss_plat_data, mut ramdump_dev: *mut core::ffi::c_void) {
}

// source line 5080
unsafe extern "C" fn cnss_dump_enabled() -> bool {
    return dump_enabled();
}

// source line 5094
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_do_ramdump(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut ramdump_info: *mut cnss_ramdump_info = (((&raw mut (*(plat_priv)).ramdump_info)) as *mut cnss_ramdump_info);
    let mut segment: qcom_dump_segment = core::mem::zeroed::<qcom_dump_segment>();
    let mut head: list_head = core::mem::zeroed::<list_head>();
    if (!(cnss_dump_enabled())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_do_ramdump\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Dump collection is not enabled\n\0".as_ptr()) as *mut u8));
        return (0 as i32);
    }
    INIT_LIST_HEAD((((&raw mut (head))) as *mut list_head));
    memset((((((&raw mut (segment))) as *mut qcom_dump_segment)) as *mut core::ffi::c_void), (0 as i32), (48u64));
    (segment).va = (*(ramdump_info)).ramdump_va;
    (segment).size = (*(ramdump_info)).ramdump_size;
    list_add((((&raw mut (segment).node)) as *mut list_head), (((&raw mut (head))) as *mut list_head));
    return qcom_dump((((&raw mut (head))) as *mut list_head), (((*(ramdump_info)).ramdump_dev) as *mut device));
}

// source line 5298
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_do_elf_ramdump(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut info_v2: *mut cnss_ramdump_info_v2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_ramdump_info_v2);
    let mut dump_data: *mut cnss_dump_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_dump_data);
    let mut dump_seg: *mut cnss_dump_seg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_dump_seg);
    let mut seg: *mut qcom_dump_segment = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcom_dump_segment);
    let mut meta_info: cnss_dump_meta_info = core::mem::zeroed::<cnss_dump_meta_info>();
    let mut head: list_head = core::mem::zeroed::<list_head>();
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_skip_elf_dump: {
        info_v2 = (((&raw mut (*(plat_priv)).ramdump_info_v2)) as *mut cnss_ramdump_info_v2);
        dump_data = (((&raw mut (*(info_v2)).dump_data)) as *mut cnss_dump_data);
        dump_seg = (((*(info_v2)).dump_data_vaddr) as *mut cnss_dump_seg);
        meta_info = { let mut __init: cnss_dump_meta_info = core::mem::zeroed();
__init.magic = (0 as u32);
__init };
        ret = (0 as i32);
        if (!(cnss_dump_enabled())) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_do_elf_ramdump\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Dump collection is not enabled\n\0".as_ptr()) as *mut u8));
            return ret;
        }
        INIT_LIST_HEAD((((&raw mut (head))) as *mut list_head));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(dump_data)).nentries))) { break '__kf_loop_1; }
                if (((*(dump_seg)).r#type) >= ((((4 as i32)) as u32))) {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_do_elf_ramdump\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unsupported dump type: %d\0".as_ptr()) as *mut u8), (*(dump_seg)).r#type);
                    continue '__kf_loop_1;
                }
                seg = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof((((1 as i32)) as u64), (48u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof((((1 as i32)) as u64), (48u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut qcom_dump_segment);
                if (!(!(seg).is_null())) {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_do_elf_ramdump\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Failed to allocate mem for seg %d\n\0".as_ptr()) as *mut u8), ((b"cnss_do_elf_ramdump\0".as_ptr()) as *const u8), i);
                    continue '__kf_loop_1;
                }
                if ((((*((((&raw mut (meta_info).entry)) as *mut cnss_dump_entry)).wrapping_offset(((*(dump_seg)).r#type) as isize))).entry_start) == ((0 as u32))) {
                    ((*((((&raw mut (meta_info).entry)) as *mut cnss_dump_entry)).wrapping_offset(((*(dump_seg)).r#type) as isize))).r#type = (((*(dump_seg)).r#type) as i32);
                    ((*((((&raw mut (meta_info).entry)) as *mut cnss_dump_entry)).wrapping_offset(((*(dump_seg)).r#type) as isize))).entry_start = ((((i).wrapping_add((1 as i32)))) as u32);
                }
                { let __lp = ((&raw mut ((*((((&raw mut (meta_info).entry)) as *mut cnss_dump_entry)).wrapping_offset(((*(dump_seg)).r#type) as isize))).entry_num)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                (*(seg)).da = (*(dump_seg)).address;
                (*(seg)).va = (*(dump_seg)).v_address;
                (*(seg)).size = (*(dump_seg)).size;
                list_add_tail((((&raw mut (*(seg)).node)) as *mut list_head), (((&raw mut (head))) as *mut list_head));
                { let __old = dump_seg; let __nv = (__old).wrapping_offset(1); dump_seg = __nv; __old };
            }
        }
        seg = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kmalloc_array_noprof((((1 as i32)) as u64), (48u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kmalloc_array_noprof((((1 as i32)) as u64), (48u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut qcom_dump_segment);
        if (!(!(seg).is_null())) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_do_elf_ramdump\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Failed to allocate mem for elf ramdump seg\n\0".as_ptr()) as *mut u8), ((b"cnss_do_elf_ramdump\0".as_ptr()) as *const u8));
            break '__lbl_skip_elf_dump;
        }
        (meta_info).magic = (((1464615246 as i32)) as u32);
        (meta_info).version = (0 as u32);
        (meta_info).chipset = (((*(plat_priv)).device_id) as u32);
        (meta_info).total_entries = (((4 as i32)) as u32);
        (*(seg)).va = (((((&raw mut (meta_info))) as *mut cnss_dump_meta_info)) as *mut core::ffi::c_void);
        (*(seg)).size = (64u64);
        list_add((((&raw mut (*(seg)).node)) as *mut list_head), (((&raw mut (head))) as *mut list_head));
        ret = qcom_elf_dump((((&raw mut (head))) as *mut list_head), (((*(info_v2)).ramdump_dev) as *mut device), (((2 as i32)) as u8));
    } // label: skip_elf_dump
    '__kf_loop_2: while (!((list_empty((((((&raw mut (head))) as *mut list_head)) as *const list_head))) != 0)) {
        seg = { {
}
((((((((*((((&raw mut (head))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qcom_dump_segment) };
        list_del((((&raw mut (*(seg)).node)) as *mut list_head));
        kfree(((seg) as *const core::ffi::c_void));
    }
    return ret;
    0 as i32
}

// source line 5374
unsafe extern "C" fn cnss_host_ramdump_dev_release(mut dev: *mut device) {
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_host_ramdump_dev_release\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"free host ramdump device\n\0".as_ptr()) as *mut u8));
    kfree(((dev) as *const core::ffi::c_void));
}

// source line 5380
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_do_host_ramdump(mut plat_priv: *mut cnss_plat_data, mut ssr_entry: *mut cnss_ssr_driver_dump_entry, mut num_entries_loaded: u64) -> i32 {
    let mut seg: *mut qcom_dump_segment = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcom_dump_segment);
    let mut meta_info: cnss_host_dump_meta_info = core::mem::zeroed::<cnss_host_dump_meta_info>();
    let mut head: list_head = core::mem::zeroed::<list_head>();
    let mut dev_ret: i32 = 0 as i32;
    let mut new_device: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut j: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut wlan_str: [*const u8; 114] = unsafe { { let mut __init: [*const u8; 114] = core::mem::zeroed();
__init[0] = ((b"wlan_logs\0".as_ptr()) as *const u8);
__init[1] = ((b"htc_credit\0".as_ptr()) as *const u8);
__init[2] = ((b"wmi_tx_cmp\0".as_ptr()) as *const u8);
__init[3] = ((b"wmi_command_log\0".as_ptr()) as *const u8);
__init[4] = ((b"wmi_event_log\0".as_ptr()) as *const u8);
__init[5] = ((b"wmi_rx_event\0".as_ptr()) as *const u8);
__init[6] = ((b"hal_soc\0".as_ptr()) as *const u8);
__init[7] = ((b"gwlan_logging\0".as_ptr()) as *const u8);
__init[8] = ((b"wmi_debug_log_info\0".as_ptr()) as *const u8);
__init[9] = ((b"htc_credit_history_idx\0".as_ptr()) as *const u8);
__init[10] = ((b"htc_credit_history_length\0".as_ptr()) as *const u8);
__init[11] = ((b"wmi_tx_cmp_idx\0".as_ptr()) as *const u8);
__init[12] = ((b"wmi_command_log_idx\0".as_ptr()) as *const u8);
__init[13] = ((b"wmi_event_log_idx\0".as_ptr()) as *const u8);
__init[14] = ((b"wmi_rx_event_idx\0".as_ptr()) as *const u8);
__init[15] = ((b"hif_ce_desc_history_buff\0".as_ptr()) as *const u8);
__init[16] = ((b"hang_event_data\0".as_ptr()) as *const u8);
__init[17] = ((b"hif_ce_desc_hist\0".as_ptr()) as *const u8);
__init[18] = ((b"hif_ce_count_max\0".as_ptr()) as *const u8);
__init[19] = ((b"hif_ce_history_max\0".as_ptr()) as *const u8);
__init[20] = ((b"hif_ce_only_for_crit\0".as_ptr()) as *const u8);
__init[21] = ((b"hif_event_history\0".as_ptr()) as *const u8);
__init[22] = ((b"hif_event_hist_max\0".as_ptr()) as *const u8);
__init[23] = ((b"wbm_desc_rel_ring\0".as_ptr()) as *const u8);
__init[24] = ((b"wbm_desc_rel_ring_handle\0".as_ptr()) as *const u8);
__init[25] = ((b"tcl_cmd_ring\0".as_ptr()) as *const u8);
__init[26] = ((b"tcl_cmd_ring_handle\0".as_ptr()) as *const u8);
__init[27] = ((b"tcl_status_ring\0".as_ptr()) as *const u8);
__init[28] = ((b"tcl_status_ring_handle\0".as_ptr()) as *const u8);
__init[29] = ((b"reo_reinject_ring\0".as_ptr()) as *const u8);
__init[30] = ((b"reo_reinject_ring_handle\0".as_ptr()) as *const u8);
__init[31] = ((b"rx_rel_ring\0".as_ptr()) as *const u8);
__init[32] = ((b"rx_rel_ring_handle\0".as_ptr()) as *const u8);
__init[33] = ((b"reo_exception_ring\0".as_ptr()) as *const u8);
__init[34] = ((b"reo_exception_ring_handle\0".as_ptr()) as *const u8);
__init[35] = ((b"reo_cmd_ring\0".as_ptr()) as *const u8);
__init[36] = ((b"reo_cmd_ring_handle\0".as_ptr()) as *const u8);
__init[37] = ((b"reo_status_ring\0".as_ptr()) as *const u8);
__init[38] = ((b"reo_status_ring_handle\0".as_ptr()) as *const u8);
__init[39] = ((b"tcl_data_ring_0\0".as_ptr()) as *const u8);
__init[40] = ((b"tcl_data_ring_0_handle\0".as_ptr()) as *const u8);
__init[41] = ((b"tx_comp_ring_0\0".as_ptr()) as *const u8);
__init[42] = ((b"tx_comp_ring_0_handle\0".as_ptr()) as *const u8);
__init[43] = ((b"tcl_data_ring_1\0".as_ptr()) as *const u8);
__init[44] = ((b"tcl_data_ring_1_handle\0".as_ptr()) as *const u8);
__init[45] = ((b"tx_comp_ring_1\0".as_ptr()) as *const u8);
__init[46] = ((b"tx_comp_ring_1_handle\0".as_ptr()) as *const u8);
__init[47] = ((b"tcl_data_ring_2\0".as_ptr()) as *const u8);
__init[48] = ((b"tcl_data_ring_2_handle\0".as_ptr()) as *const u8);
__init[49] = ((b"tx_comp_ring_2\0".as_ptr()) as *const u8);
__init[50] = ((b"tx_comp_ring_2_handle\0".as_ptr()) as *const u8);
__init[51] = ((b"reo_dest_ring_0\0".as_ptr()) as *const u8);
__init[52] = ((b"reo_dest_ring_0_handle\0".as_ptr()) as *const u8);
__init[53] = ((b"reo_dest_ring_1\0".as_ptr()) as *const u8);
__init[54] = ((b"reo_dest_ring_1_handle\0".as_ptr()) as *const u8);
__init[55] = ((b"reo_dest_ring_2\0".as_ptr()) as *const u8);
__init[56] = ((b"reo_dest_ring_2_handle\0".as_ptr()) as *const u8);
__init[57] = ((b"reo_dest_ring_3\0".as_ptr()) as *const u8);
__init[58] = ((b"reo_dest_ring_3_handle\0".as_ptr()) as *const u8);
__init[59] = ((b"reo_dest_ring_4\0".as_ptr()) as *const u8);
__init[60] = ((b"reo_dest_ring_4_handle\0".as_ptr()) as *const u8);
__init[61] = ((b"reo_dest_ring_5\0".as_ptr()) as *const u8);
__init[62] = ((b"reo_dest_ring_5_handle\0".as_ptr()) as *const u8);
__init[63] = ((b"reo_dest_ring_6\0".as_ptr()) as *const u8);
__init[64] = ((b"reo_dest_ring_6_handle\0".as_ptr()) as *const u8);
__init[65] = ((b"reo_dest_ring_7\0".as_ptr()) as *const u8);
__init[66] = ((b"reo_dest_ring_7_handle\0".as_ptr()) as *const u8);
__init[67] = ((b"dp_pdev_0\0".as_ptr()) as *const u8);
__init[68] = ((b"wlan_cfg_ctx\0".as_ptr()) as *const u8);
__init[69] = ((b"dp_soc\0".as_ptr()) as *const u8);
__init[70] = ((b"hal_rx_fst\0".as_ptr()) as *const u8);
__init[71] = ((b"dp_fisa\0".as_ptr()) as *const u8);
__init[72] = ((b"dp_fisa_hw_fse_table\0".as_ptr()) as *const u8);
__init[73] = ((b"dp_fisa_sw_fse_table\0".as_ptr()) as *const u8);
__init[74] = ((b"hif\0".as_ptr()) as *const u8);
__init[75] = ((b"qdf_nbuf_history\0".as_ptr()) as *const u8);
__init[76] = ((b"tcl_wbm_map_array\0".as_ptr()) as *const u8);
__init[77] = ((b"rx_mac_buf_ring_0\0".as_ptr()) as *const u8);
__init[78] = ((b"rx_mac_buf_ring_0_handle\0".as_ptr()) as *const u8);
__init[79] = ((b"rx_mac_buf_ring_1\0".as_ptr()) as *const u8);
__init[80] = ((b"rx_mac_buf_ring_1_handle\0".as_ptr()) as *const u8);
__init[81] = ((b"rx_refill_buf_ring_0\0".as_ptr()) as *const u8);
__init[82] = ((b"rx_refill_buf_ring_0_handle\0".as_ptr()) as *const u8);
__init[83] = ((b"ce_0\0".as_ptr()) as *const u8);
__init[84] = ((b"ce_0_src_ring\0".as_ptr()) as *const u8);
__init[85] = ((b"ce_0_src_ring_ctx\0".as_ptr()) as *const u8);
__init[86] = ((b"ce_1\0".as_ptr()) as *const u8);
__init[87] = ((b"ce_1_status_ring\0".as_ptr()) as *const u8);
__init[88] = ((b"ce_1_status_ring_ctx\0".as_ptr()) as *const u8);
__init[89] = ((b"ce_1_dest_ring\0".as_ptr()) as *const u8);
__init[90] = ((b"ce_1_dest_ring_ctx\0".as_ptr()) as *const u8);
__init[91] = ((b"ce_2\0".as_ptr()) as *const u8);
__init[92] = ((b"ce_2_status_ring\0".as_ptr()) as *const u8);
__init[93] = ((b"ce_2_status_ring_ctx\0".as_ptr()) as *const u8);
__init[94] = ((b"ce_2_dest_ring\0".as_ptr()) as *const u8);
__init[95] = ((b"ce_2_dest_ring_ctx\0".as_ptr()) as *const u8);
__init[96] = ((b"ce_3\0".as_ptr()) as *const u8);
__init[97] = ((b"ce_3_src_ring\0".as_ptr()) as *const u8);
__init[98] = ((b"ce_3_src_ring_ctx\0".as_ptr()) as *const u8);
__init[99] = ((b"ce_4\0".as_ptr()) as *const u8);
__init[100] = ((b"ce_4_src_ring\0".as_ptr()) as *const u8);
__init[101] = ((b"ce_4_src_ring_ctx\0".as_ptr()) as *const u8);
__init[102] = ((b"ce_5\0".as_ptr()) as *const u8);
__init[103] = ((b"ce_6\0".as_ptr()) as *const u8);
__init[104] = ((b"ce_7\0".as_ptr()) as *const u8);
__init[105] = ((b"ce_7_status_ring\0".as_ptr()) as *const u8);
__init[106] = ((b"ce_7_status_ring_ctx\0".as_ptr()) as *const u8);
__init[107] = ((b"ce_7_dest_ring\0".as_ptr()) as *const u8);
__init[108] = ((b"ce_7_dest_ring_ctx\0".as_ptr()) as *const u8);
__init[109] = ((b"ce_8\0".as_ptr()) as *const u8);
__init[110] = ((b"tcl_data_ring_3\0".as_ptr()) as *const u8);
__init[111] = ((b"tcl_data_ring_3_handle\0".as_ptr()) as *const u8);
__init[112] = ((b"tx_comp_ring_3\0".as_ptr()) as *const u8);
__init[113] = ((b"tx_comp_ring_3_handle\0".as_ptr()) as *const u8);
__init } };
    '__lbl_put_device: {
        '__lbl_skip_host_dump: {
            meta_info = { let mut __init: cnss_host_dump_meta_info = core::mem::zeroed();
__init.magic = (0 as u32);
__init };
            dev_ret = (0 as i32);
            ret = (0 as i32);
            if (!(cnss_dump_enabled())) {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_do_host_ramdump\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Dump collection is not enabled\n\0".as_ptr()) as *mut u8));
                return ret;
            }
            new_device = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof((((1 as i32)) as u64), (824u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof((((1 as i32)) as u64), (824u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut device);
            if (!(!(new_device).is_null())) {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_do_host_ramdump\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to alloc device mem\n\0".as_ptr()) as *mut u8));
                return ((12 as i32)).wrapping_neg();
            }
            (*(new_device)).release = Some(cnss_host_ramdump_dev_release);
            device_initialize(new_device);
            dev_set_name(new_device, ((b"wlan_driver\0".as_ptr()) as *const u8));
            dev_ret = device_add(new_device);
            if (dev_ret) != 0 {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_do_host_ramdump\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to add new device\n\0".as_ptr()) as *mut u8));
                break '__lbl_put_device;
            }
            INIT_LIST_HEAD((((&raw mut (head))) as *mut list_head));
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u64)) < (num_entries_loaded))) { break '__kf_loop_1; }
                    ((*((((&raw mut (meta_info).entry)) as *mut cnss_dump_entry)).wrapping_offset((i) as isize))).r#type = ((1 as i32)).wrapping_neg();
                    seg = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kmalloc_array_noprof((((1 as i32)) as u64), (48u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kmalloc_array_noprof((((1 as i32)) as u64), (48u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut qcom_dump_segment);
                    if (!(!(seg).is_null())) {
                        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_do_host_ramdump\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to alloc seg entry %d\n\0".as_ptr()) as *mut u8), i);
                        continue '__kf_loop_1;
                    }
                    (*(seg)).va = ((*(ssr_entry).wrapping_offset((i) as isize))).buffer_pointer;
                    (*(seg)).da = ((((*(ssr_entry).wrapping_offset((i) as isize))).buffer_pointer) as u64);
                    (*(seg)).size = ((*(ssr_entry).wrapping_offset((i) as isize))).buffer_size;
                    {
                        j = (0 as u32);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                            if !(((j) < ((((114 as i32)) as u32)))) { break '__kf_loop_2; }
                            if ((strcmp((((((&raw mut ((*(ssr_entry).wrapping_offset((i) as isize))).region_name)) as *mut u8)) as *const u8), (*((((&raw mut (wlan_str))) as *const *const u8)).wrapping_offset((j) as isize)))) == ((0 as i32))) {
                                ((*((((&raw mut (meta_info).entry)) as *mut cnss_dump_entry)).wrapping_offset((i) as isize))).r#type = ((j) as i32);
                            }
                        }
                    }
                    ((*((((&raw mut (meta_info).entry)) as *mut cnss_dump_entry)).wrapping_offset((i) as isize))).entry_start = ((((i).wrapping_add((1 as i32)))) as u32);
                    { let __lp = ((&raw mut ((*((((&raw mut (meta_info).entry)) as *mut cnss_dump_entry)).wrapping_offset((i) as isize))).entry_num)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    list_add_tail((((&raw mut (*(seg)).node)) as *mut list_head), (((&raw mut (head))) as *mut list_head));
                }
            }
            seg = (({ { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = _kmalloc_array_noprof((((1 as i32)) as u64), (48u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__3 = _kmalloc_array_noprof((((1 as i32)) as u64), (48u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__3 } }) as *mut qcom_dump_segment);
            if (!(!(seg).is_null())) {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_do_host_ramdump\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Failed to allocate mem for host dump seg\n\0".as_ptr()) as *mut u8), ((b"cnss_do_host_ramdump\0".as_ptr()) as *const u8));
                break '__lbl_skip_host_dump;
            }
            (meta_info).magic = (((1464615246 as i32)) as u32);
            (meta_info).version = (0 as u32);
            (meta_info).chipset = (((*(plat_priv)).device_id) as u32);
            (meta_info).total_entries = ((num_entries_loaded) as u32);
            (*(seg)).va = (((((&raw mut (meta_info))) as *mut cnss_host_dump_meta_info)) as *mut core::ffi::c_void);
            (*(seg)).da = (((((&raw mut (meta_info))) as *mut cnss_host_dump_meta_info)) as u64);
            (*(seg)).size = (1384u64);
            list_add((((&raw mut (*(seg)).node)) as *mut list_head), (((&raw mut (head))) as *mut list_head));
            ret = qcom_elf_dump((((&raw mut (head))) as *mut list_head), new_device, (((2 as i32)) as u8));
        } // label: skip_host_dump
        '__kf_loop_3: while (!((list_empty((((((&raw mut (head))) as *mut list_head)) as *const list_head))) != 0)) {
            seg = { {
}
((((((((*((((&raw mut (head))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qcom_dump_segment) };
            list_del((((&raw mut (*(seg)).node)) as *mut list_head));
            kfree(((seg) as *const core::ffi::c_void));
        }
        device_del(new_device);
    } // label: put_device
    put_device(new_device);
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_do_host_ramdump\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"host ramdump result %d\n\0".as_ptr()) as *mut u8), ret);
    return ret;
    0 as i32
}

// source line 5595
unsafe extern "C" fn cnss_init_dump_entry(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut ramdump_info: *mut cnss_ramdump_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_ramdump_info);
    let mut dump_entry: msm_dump_entry = core::mem::zeroed::<msm_dump_entry>();
    ramdump_info = (((&raw mut (*(plat_priv)).ramdump_info)) as *mut cnss_ramdump_info);
    ((*(ramdump_info)).dump_data).addr = (*(ramdump_info)).ramdump_pa;
    ((*(ramdump_info)).dump_data).len = (*(ramdump_info)).ramdump_size;
    ((*(ramdump_info)).dump_data).version = (((17 as i32)) as u32);
    ((*(ramdump_info)).dump_data).magic = (((1111775571 as i32)) as u32);
    sized_strscpy((((&raw mut ((*(ramdump_info)).dump_data).name)) as *mut u8), ((b"CNSS_WLAN\0".as_ptr()) as *const u8), (32 as u64));
    (dump_entry).id = (((225 as i32)) as u32);
    (dump_entry).addr = virt_to_phys((((((&raw mut (*(ramdump_info)).dump_data)) as *mut msm_dump_data)) as *const core::ffi::c_void));
    return msm_dump_data_register_nominidump((0 as u32), (((&raw mut (dump_entry))) as *mut msm_dump_entry));
}

// source line 5614
unsafe extern "C" fn cnss_register_ramdump_v1(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut ramdump_info: *mut cnss_ramdump_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_ramdump_info);
    let mut ramdump_size: u32 = 0 as u32;
    '__lbl_out: {
        '__lbl_free_ramdump: {
            ret = (0 as i32);
            ramdump_size = (0 as u32);
            dev = (((&raw mut (*((*(plat_priv)).plat_dev)).dev)) as *mut device);
            ramdump_info = (((&raw mut (*(plat_priv)).ramdump_info)) as *mut cnss_ramdump_info);
            if (((*(plat_priv)).dt_type) != ((((2 as i32)) as u32))) {
                ret = of_property_read_u32((((*(dev)).of_node) as *const device_node), ((b"qcom,wlan-ramdump-dynamic\0".as_ptr()) as *const u8), (((&raw mut (ramdump_size))) as *mut u32));
            } else {
                ret = of_property_read_u32((((*(plat_priv)).dev_node) as *const device_node), ((b"qcom,wlan-ramdump-dynamic\0".as_ptr()) as *const u8), (((&raw mut (ramdump_size))) as *mut u32));
            }
            if ((ret) == ((0 as i32))) {
                (*(ramdump_info)).ramdump_va = dma_alloc_coherent(dev, ((ramdump_size) as u64), (((&raw mut (*(ramdump_info)).ramdump_pa)) as *mut u64), (3264 as u32));
                if !((*(ramdump_info)).ramdump_va).is_null() {
                    (*(ramdump_info)).ramdump_size = ((ramdump_size) as u64);
                }
            }
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_register_ramdump_v1\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"ramdump va: %pK, pa: %pa\n\0".as_ptr()) as *mut u8), (*(ramdump_info)).ramdump_va, (((&raw mut (*(ramdump_info)).ramdump_pa)) as *mut u64));
            if (((*(ramdump_info)).ramdump_size) == ((0 as u64))) {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_register_ramdump_v1\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Ramdump will not be collected\0".as_ptr()) as *mut u8));
                break '__lbl_out;
            }
            ret = cnss_init_dump_entry(plat_priv);
            if (ret) != 0 {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_register_ramdump_v1\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to setup dump table, err = %d\n\0".as_ptr()) as *mut u8), ret);
                break '__lbl_free_ramdump;
            }
            (*(ramdump_info)).ramdump_dev = cnss_create_ramdump_device(plat_priv);
            if (!(!((*(ramdump_info)).ramdump_dev).is_null())) {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_register_ramdump_v1\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to create ramdump device!\0".as_ptr()) as *mut u8));
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_free_ramdump;
            }
            return (0 as i32);
        } // label: free_ramdump
        dma_free_coherent(dev, (*(ramdump_info)).ramdump_size, (*(ramdump_info)).ramdump_va, (*(ramdump_info)).ramdump_pa);
    } // label: out
    return ret;
    0 as i32
}

// source line 5673
unsafe extern "C" fn cnss_unregister_ramdump_v1(mut plat_priv: *mut cnss_plat_data) {
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut ramdump_info: *mut cnss_ramdump_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_ramdump_info);
    dev = (((&raw mut (*((*(plat_priv)).plat_dev)).dev)) as *mut device);
    ramdump_info = (((&raw mut (*(plat_priv)).ramdump_info)) as *mut cnss_ramdump_info);
    if !((*(ramdump_info)).ramdump_dev).is_null() {
        cnss_destroy_ramdump_device(plat_priv, (*(ramdump_info)).ramdump_dev);
    }
    if !((*(ramdump_info)).ramdump_va).is_null() {
        dma_free_coherent(dev, (*(ramdump_info)).ramdump_size, (*(ramdump_info)).ramdump_va, (*(ramdump_info)).ramdump_pa);
    }
}

// source line 5700
unsafe extern "C" fn cnss_ignore_dump_data_reg_fail(mut ret: i32) -> i32 {
    return ret;
}

// source line 5705
unsafe extern "C" fn cnss_register_ramdump_v2(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut info_v2: *mut cnss_ramdump_info_v2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_ramdump_info_v2);
    let mut dump_data: *mut cnss_dump_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_dump_data);
    let mut dump_entry: msm_dump_entry = core::mem::zeroed::<msm_dump_entry>();
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut ramdump_size: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_free_ramdump: {
        ret = (0 as i32);
        dev = (((&raw mut (*((*(plat_priv)).plat_dev)).dev)) as *mut device);
        ramdump_size = (0 as u32);
        info_v2 = (((&raw mut (*(plat_priv)).ramdump_info_v2)) as *mut cnss_ramdump_info_v2);
        dump_data = (((&raw mut (*(info_v2)).dump_data)) as *mut cnss_dump_data);
        if (((*(plat_priv)).dt_type) != ((((2 as i32)) as u32))) {
            ret = of_property_read_u32((((*(dev)).of_node) as *const device_node), ((b"qcom,wlan-ramdump-dynamic\0".as_ptr()) as *const u8), (((&raw mut (ramdump_size))) as *mut u32));
        } else {
            ret = of_property_read_u32((((*(plat_priv)).dev_node) as *const device_node), ((b"qcom,wlan-ramdump-dynamic\0".as_ptr()) as *const u8), (((&raw mut (ramdump_size))) as *mut u32));
        }
        if ((ret) == ((0 as i32))) {
            (*(info_v2)).ramdump_size = ((ramdump_size) as u64);
        }
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_register_ramdump_v2\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Ramdump size 0x%lx\n\0".as_ptr()) as *mut u8), (*(info_v2)).ramdump_size);
        (*(info_v2)).dump_data_vaddr = { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((4096 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((4096 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } };
        if (!(!((*(info_v2)).dump_data_vaddr).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        (*(dump_data)).paddr = virt_to_phys((((*(info_v2)).dump_data_vaddr) as *const core::ffi::c_void));
        (*(dump_data)).version = (((34 as i32)) as u32);
        (*(dump_data)).magic = (((1111775571 as i32)) as u32);
        (*(dump_data)).seg_version = (((1 as i32)) as u32);
        sized_strscpy((((&raw mut (*(dump_data)).name)) as *mut u8), ((b"CNSS_WLAN\0".as_ptr()) as *const u8), (32 as u64));
        (dump_entry).id = (((225 as i32)) as u32);
        (dump_entry).addr = virt_to_phys(((dump_data) as *const core::ffi::c_void));
        ret = msm_dump_data_register_nominidump((0 as u32), (((&raw mut (dump_entry))) as *mut msm_dump_entry));
        if (ret) != 0 {
            ret = cnss_ignore_dump_data_reg_fail(ret);
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_register_ramdump_v2\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to setup dump table, %s (%d)\n\0".as_ptr()) as *mut u8), (if (ret) != 0 { ((b"Error\0".as_ptr()) as *mut u8) } else { ((b"Ignoring\0".as_ptr()) as *mut u8) }), ret);
            break '__lbl_free_ramdump;
        }
        (*(info_v2)).ramdump_dev = cnss_create_ramdump_device(plat_priv);
        if (!(!((*(info_v2)).ramdump_dev).is_null())) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_register_ramdump_v2\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to create ramdump device!\n\0".as_ptr()) as *mut u8));
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_free_ramdump;
        }
        return (0 as i32);
    } // label: free_ramdump
    kfree((((*(info_v2)).dump_data_vaddr) as *const core::ffi::c_void));
    (*(info_v2)).dump_data_vaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    return ret;
    0 as i32
}

// source line 5769
unsafe extern "C" fn cnss_unregister_ramdump_v2(mut plat_priv: *mut cnss_plat_data) {
    let mut info_v2: *mut cnss_ramdump_info_v2 = (((&raw mut (*(plat_priv)).ramdump_info_v2)) as *mut cnss_ramdump_info_v2);
    if !((*(info_v2)).ramdump_dev).is_null() {
        cnss_destroy_ramdump_device(plat_priv, (*(info_v2)).ramdump_dev);
    }
    kfree((((*(info_v2)).dump_data_vaddr) as *const core::ffi::c_void));
    (*(info_v2)).dump_data_vaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (*(info_v2)).dump_data_valid = (0 as u8);
}

// source line 5783
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_register_ramdump(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut ret: i32 = (0 as i32);
    match (((*(plat_priv)).device_id) as i128) {
        62 => '__kf_sw_1: {
            ret = cnss_register_ramdump_v1(plat_priv);
            break '__kf_sw_1;
        },
        4352 | 4353 | 4354 | 4355 | 4359 | 4362 | 4366 | 4370 | 4369 => '__kf_sw_1: {
            ret = cnss_register_ramdump_v2(plat_priv);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_register_ramdump\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unknown device ID: 0x%lx\n\0".as_ptr()) as *mut u8), (*(plat_priv)).device_id);
            ret = ((19 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 5810
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_unregister_ramdump(mut plat_priv: *mut cnss_plat_data) {
    match (((*(plat_priv)).device_id) as i128) {
        62 => '__kf_sw_1: {
            cnss_unregister_ramdump_v1(plat_priv);
            break '__kf_sw_1;
        },
        4352 | 4353 | 4354 | 4355 | 4359 | 4362 | 4366 | 4370 | 4369 => '__kf_sw_1: {
            cnss_unregister_ramdump_v2(plat_priv);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_unregister_ramdump\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unknown device ID: 0x%lx\n\0".as_ptr()) as *mut u8), (*(plat_priv)).device_id);
            break '__kf_sw_1;
        },
    }
}

// source line 5873
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_va_to_pa(mut dev: *mut device, mut size: u64, mut va: *mut core::ffi::c_void, mut dma: u64, mut pa: *mut u64, mut attrs: u64) -> i32 {
    let mut sgt: sg_table = core::mem::zeroed::<sg_table>();
    let mut ret: i32 = dma_get_sgtable_attrs(dev, (((&raw mut (sgt))) as *mut sg_table), va, dma, size, attrs);
    if (ret) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_va_to_pa\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to get sgtable for va: 0x%pK, dma: %pa, size: 0x%zx, attrs: 0x%x\n\0".as_ptr()) as *mut u8), va, (((&raw mut (dma))) as *mut u64), size, attrs);
        return ((22 as i32)).wrapping_neg();
    }
    (*(pa)) = ((((((((((sg_page((sgt).sgl)) as usize as isize).wrapping_sub((((((18446744068340842496 as u64)) as *mut page)).wrapping_offset(((((memstart_addr) >> (((12 as i32)) as u32))) as isize).wrapping_neg())) as usize as isize)) / (core::mem::size_of::<page>().max(1) as isize))) as i64)) as u64)) << (((12 as i32)) as u32));
    sg_free_table((((&raw mut (sgt))) as *mut sg_table));
    return (0 as i32);
}

// source line 5893
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_minidump_add_region(mut plat_priv: *mut cnss_plat_data, mut r#type: u32, mut seg_no: i32, mut va: *mut core::ffi::c_void, mut pa: u64, mut size: u64) -> i32 {
    let mut md_entry: md_region = core::mem::zeroed::<md_region>();
    let mut ret: i32 = 0 as i32;
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            snprintf((((&raw mut (md_entry).name)) as *mut u8), (13u64), ((b"FBC_%X\0".as_ptr()) as *const u8), seg_no);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            snprintf((((&raw mut (md_entry).name)) as *mut u8), (13u64), ((b"RDDM_%X\0".as_ptr()) as *const u8), seg_no);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            snprintf((((&raw mut (md_entry).name)) as *mut u8), (13u64), ((b"RHEAP_%X\0".as_ptr()) as *const u8), seg_no);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_minidump_add_region\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unknown dump type ID: %d\n\0".as_ptr()) as *mut u8), r#type);
            return ((22 as i32)).wrapping_neg();
        },
    }
    (md_entry).phys_addr = pa;
    (md_entry).virt_addr = ((va) as u64);
    (md_entry).size = size;
    (md_entry).id = (((225 as i32)) as u32);
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_minidump_add_region\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Mini dump region: %s, va: %pK, pa: %pa, size: 0x%zx\n\0".as_ptr()) as *mut u8), (((&raw mut (md_entry).name)) as *mut u8), va, (((&raw mut (pa))) as *mut u64), size);
    ret = msm_minidump_add_region((((((&raw mut (md_entry))) as *mut md_region)) as *const md_region));
    if ((ret) < ((0 as i32))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_minidump_add_region\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to add mini dump region, err = %d\n\0".as_ptr()) as *mut u8), ret);
    }
    return ret;
}

// source line 5933
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_minidump_remove_region(mut plat_priv: *mut cnss_plat_data, mut r#type: u32, mut seg_no: i32, mut va: *mut core::ffi::c_void, mut pa: u64, mut size: u64) -> i32 {
    let mut md_entry: md_region = core::mem::zeroed::<md_region>();
    let mut ret: i32 = 0 as i32;
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            snprintf((((&raw mut (md_entry).name)) as *mut u8), (13u64), ((b"FBC_%X\0".as_ptr()) as *const u8), seg_no);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            snprintf((((&raw mut (md_entry).name)) as *mut u8), (13u64), ((b"RDDM_%X\0".as_ptr()) as *const u8), seg_no);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            snprintf((((&raw mut (md_entry).name)) as *mut u8), (13u64), ((b"RHEAP_%X\0".as_ptr()) as *const u8), seg_no);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_minidump_remove_region\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unknown dump type ID: %d\n\0".as_ptr()) as *mut u8), r#type);
            return ((22 as i32)).wrapping_neg();
        },
    }
    (md_entry).phys_addr = pa;
    (md_entry).virt_addr = ((va) as u64);
    (md_entry).size = size;
    (md_entry).id = (((225 as i32)) as u32);
    cnss_debug_ipc_log_print(cnss_ipc_log_long_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_minidump_remove_region\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Remove mini dump region: %s, va: %pK, pa: %pa, size: 0x%zx\n\0".as_ptr()) as *mut u8), (((&raw mut (md_entry).name)) as *mut u8), va, (((&raw mut (pa))) as *mut u64), size);
    ret = msm_minidump_remove_region((((((&raw mut (md_entry))) as *mut md_region)) as *const md_region));
    if (ret) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_minidump_remove_region\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to remove mini dump region, err = %d\n\0".as_ptr()) as *mut u8), ret);
    }
    return ret;
}

// source line 6009
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_request_firmware_update_timer(mut plat_priv: *mut cnss_plat_data, mut fw_entry: *mut *const firmware, mut filename: *const u8) -> i32 {
    let mut timeout: u32 = cnss_get_timeout(plat_priv, (((8 as i32)) as u32));
    mod_timer((((&raw mut (*(plat_priv)).fw_boot_timer)) as *mut timer_list), ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(msecs_to_jiffies(timeout))));
    return firmware_request_nowarn(fw_entry, filename, (((&raw mut (*((*(plat_priv)).plat_dev)).dev)) as *mut device));
}

// source line 6021
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_request_firmware_direct(mut plat_priv: *mut cnss_plat_data, mut fw_entry: *mut *const firmware, mut filename: *const u8) -> i32 {
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_request_firmware_direct\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Invoke firmware_request_nowarn for %s\n\0".as_ptr()) as *mut u8), filename);
    return cnss_request_firmware_update_timer(plat_priv, fw_entry, filename);
}

// source line 6045
unsafe extern "C" fn cnss_register_bus_scale(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut idx: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut cfg_arr_size: u32 = 0 as u32;
    let mut cfg_arr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut bus_bw_info: *mut cnss_bus_bw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_bus_bw_info);
    let mut tmp: *mut cnss_bus_bw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_bus_bw_info);
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_cleanup: {
        '__lbl_out: {
            ret = ((22 as i32)).wrapping_neg();
            cfg_arr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
            dev = (((&raw mut (*((*(plat_priv)).plat_dev)).dev)) as *mut device);
            INIT_LIST_HEAD((((&raw mut ((*(plat_priv)).icc).list_head)) as *mut list_head));
            ret = of_property_read_u32((((*(dev)).of_node) as *const device_node), ((b"qcom,icc-path-count\0".as_ptr()) as *const u8), (((&raw mut ((*(plat_priv)).icc).path_count)) as *mut u32));
            if (ret) != 0 {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_register_bus_scale\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Platform Bus Interconnect path not configured\n\0".as_ptr()) as *mut u8));
                return (0 as i32);
            }
            ret = of_property_read_u32(((((*((*(plat_priv)).plat_dev)).dev).of_node) as *const device_node), ((b"qcom,bus-bw-cfg-count\0".as_ptr()) as *const u8), (((&raw mut ((*(plat_priv)).icc).bus_bw_cfg_count)) as *mut u32));
            if (ret) != 0 {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_register_bus_scale\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to get Bus BW Config table size\n\0".as_ptr()) as *mut u8));
                break '__lbl_cleanup;
            }
            cfg_arr_size = ((((((*(plat_priv)).icc).path_count).wrapping_mul(((*(plat_priv)).icc).bus_bw_cfg_count))).wrapping_mul((((2 as i32)) as u32)));
            cfg_arr = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(((cfg_arr_size) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(((cfg_arr_size) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u32);
            if (!(!(cfg_arr).is_null())) {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_register_bus_scale\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to alloc cfg table mem\n\0".as_ptr()) as *mut u8));
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_cleanup;
            }
            ret = of_property_read_u32_array(((((*((*(plat_priv)).plat_dev)).dev).of_node) as *const device_node), ((b"qcom,bus-bw-cfg\0".as_ptr()) as *const u8), cfg_arr, ((cfg_arr_size) as u64));
            if (ret) != 0 {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_register_bus_scale\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Invalid Bus BW Config Table\n\0".as_ptr()) as *mut u8));
                break '__lbl_cleanup;
            }
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_register_bus_scale\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"ICC Path_Count: %d BW_CFG_Count: %d\n\0".as_ptr()) as *mut u8), ((*(plat_priv)).icc).path_count, ((*(plat_priv)).icc).bus_bw_cfg_count);
            {
                idx = (0 as u32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                    if !(((idx) < (((*(plat_priv)).icc).path_count))) { break '__kf_loop_1; }
                    bus_bw_info = ((devm_kzalloc(dev, (40u64), (3264 as u32))) as *mut cnss_bus_bw_info);
                    if (!(!(bus_bw_info).is_null())) {
                        ret = ((12 as i32)).wrapping_neg();
                        break '__lbl_out;
                    }
                    ret = of_property_read_string_index((((*(dev)).of_node) as *const device_node), ((b"interconnect-names\0".as_ptr()) as *const u8), ((idx) as i32), (((&raw mut (*(bus_bw_info)).icc_name)) as *mut *const u8));
                    if (ret) != 0 {
                        break '__lbl_out;
                    }
                    (*(bus_bw_info)).icc_path = of_icc_get((((&raw mut (*((*(plat_priv)).plat_dev)).dev)) as *mut device), (*(bus_bw_info)).icc_name);
                    if __kforge_is_err((((*(bus_bw_info)).icc_path) as *const core::ffi::c_void)) {
                        ret = ((__kforge_ptr_err((((*(bus_bw_info)).icc_path) as *const core::ffi::c_void))) as i32);
                        if ((ret) != (((517 as i32)).wrapping_neg())) {
                            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_register_bus_scale\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to get Interconnect path for %s. Err: %d\n\0".as_ptr()) as *mut u8), (*(bus_bw_info)).icc_name, ret);
                            break '__lbl_out;
                        }
                    }
                    (*(bus_bw_info)).cfg_table = ((devm_kcalloc(dev, ((((*(plat_priv)).icc).bus_bw_cfg_count) as u64), (8u64), (3264 as u32))) as *mut cnss_bus_bw_cfg);
                    if (!(!((*(bus_bw_info)).cfg_table).is_null())) {
                        ret = ((12 as i32)).wrapping_neg();
                        break '__lbl_out;
                    }
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_register_bus_scale\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"ICC Vote CFG for path: %s\n\0".as_ptr()) as *mut u8), (*(bus_bw_info)).icc_name);
                    {
                        { { let __v: u32 = (0 as u32); i = __v; __v }; { let __v: u32 = ((((idx).wrapping_mul(((*(plat_priv)).icc).bus_bw_cfg_count))).wrapping_mul((((2 as i32)) as u32))); j = __v; __v } };
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = j; let __nv = __old.wrapping_add((((2 as i32)) as u32)); j = __nv; __nv } }; }
                            if !(((i) < (((*(plat_priv)).icc).bus_bw_cfg_count))) { break '__kf_loop_2; }
                            ((*((*(bus_bw_info)).cfg_table).wrapping_offset((i) as isize))).avg_bw = (*(cfg_arr).wrapping_offset((j) as isize));
                            ((*((*(bus_bw_info)).cfg_table).wrapping_offset((i) as isize))).peak_bw = (*(cfg_arr).wrapping_offset((((j).wrapping_add((((1 as i32)) as u32)))) as isize));
                            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_register_bus_scale\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"ICC Vote BW: %d avg: %d peak: %d\n\0".as_ptr()) as *mut u8), i, ((*((*(bus_bw_info)).cfg_table).wrapping_offset((i) as isize))).avg_bw, ((*((*(bus_bw_info)).cfg_table).wrapping_offset((i) as isize))).peak_bw);
                        }
                    }
                    list_add_tail((((&raw mut (*(bus_bw_info)).list)) as *mut list_head), (((&raw mut ((*(plat_priv)).icc).list_head)) as *mut list_head));
                }
            }
            kfree(((cfg_arr) as *const core::ffi::c_void));
            return (0 as i32);
        } // label: out
        {
            { { let __v: *mut cnss_bus_bw_info = { {
}
((((((((*((((&raw mut ((*(plat_priv)).icc).list_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_bus_bw_info) }; bus_bw_info = __v; __v }; { let __v: *mut cnss_bus_bw_info = { {
}
(((((((((*(bus_bw_info)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_bus_bw_info) }; tmp = __v; __v } };
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { { let __v: *mut cnss_bus_bw_info = tmp; bus_bw_info = __v; __v }; { let __v: *mut cnss_bus_bw_info = { {
}
(((((((((*(tmp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_bus_bw_info) }; tmp = __v; __v } }; }
                if !((!((list_is_head((((((&raw mut (*(bus_bw_info)).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(plat_priv)).icc).list_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
                list_del((((&raw mut (*(bus_bw_info)).list)) as *mut list_head));
            }
        }
    } // label: cleanup
    kfree(((cfg_arr) as *const core::ffi::c_void));
    memset((((((&raw mut (*(plat_priv)).icc)) as *mut cnss_interconnect_cfg)) as *mut core::ffi::c_void), (0 as i32), (32u64));
    return ret;
    0 as i32
}

// source line 6149
unsafe extern "C" fn cnss_unregister_bus_scale(mut plat_priv: *mut cnss_plat_data) {
    let mut bus_bw_info: *mut cnss_bus_bw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_bus_bw_info);
    let mut tmp: *mut cnss_bus_bw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_bus_bw_info);
    {
        { { let __v: *mut cnss_bus_bw_info = { {
}
((((((((*((((&raw mut ((*(plat_priv)).icc).list_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_bus_bw_info) }; bus_bw_info = __v; __v }; { let __v: *mut cnss_bus_bw_info = { {
}
(((((((((*(bus_bw_info)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_bus_bw_info) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut cnss_bus_bw_info = tmp; bus_bw_info = __v; __v }; { let __v: *mut cnss_bus_bw_info = { {
}
(((((((((*(tmp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_bus_bw_info) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(bus_bw_info)).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(plat_priv)).icc).list_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            list_del((((&raw mut (*(bus_bw_info)).list)) as *mut list_head));
            if !((*(bus_bw_info)).icc_path).is_null() {
                icc_put((*(bus_bw_info)).icc_path);
            }
        }
    }
    memset((((((&raw mut (*(plat_priv)).icc)) as *mut cnss_interconnect_cfg)) as *mut core::ffi::c_void), (0 as i32), (32u64));
}

// source line 6170
unsafe extern "C" fn cnss_daemon_connection_update_cb(mut cb_ctx: *mut core::ffi::c_void, mut status: bool) {
    let mut plat_priv: *mut cnss_plat_data = ((cb_ctx) as *mut cnss_plat_data);
    if (!(!(plat_priv).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_daemon_connection_update_cb\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Invalid context\n\0".as_ptr()) as *mut u8), ((b"cnss_daemon_connection_update_cb\0".as_ptr()) as *const u8));
        return;
    }
    if status {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_daemon_connection_update_cb\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"CNSS Daemon connected\n\0".as_ptr()) as *mut u8));
        set_bit((((21 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
        complete((((&raw mut (*(plat_priv)).daemon_connected)) as *mut completion));
        if (((!((*(plat_priv)).cbc_enabled))) || (((((((*(plat_priv)).cbc_enabled) as i32)) != 0) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((17 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((17 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
            cnss_driver_event_post(plat_priv, (((25 as i32)) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        }
    } else {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_daemon_connection_update_cb\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"CNSS Daemon disconnected\n\0".as_ptr()) as *mut u8));
        reinit_completion((((&raw mut (*(plat_priv)).daemon_connected)) as *mut completion));
        clear_bit((((21 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
    }
}

// source line 6198
unsafe extern "C" fn enable_hds_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut plat_priv: *mut cnss_plat_data = ((dev_get_drvdata(((dev) as *const device))) as *mut cnss_plat_data);
    let mut enable_hds: u32 = (0 as u32);
    if (!(!(plat_priv).is_null())) {
        return ((((19 as i32)).wrapping_neg()) as i64);
    }
    if ((sscanf(buf, ((b"%du\0".as_ptr()) as *const u8), (((&raw mut (enable_hds))) as *mut u32))) != ((1 as i32))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"enable_hds_store\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Invalid enable_hds sysfs command\n\0".as_ptr()) as *mut u8));
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (enable_hds) != 0 {
        (*(plat_priv)).hds_enabled = (((1 as i32)) as u8);
    } else {
        (*(plat_priv)).hds_enabled = (0 as u8);
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"enable_hds_store\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"%s HDS file download, count is %zu\n\0".as_ptr()) as *mut u8), (if ((((*(plat_priv)).hds_enabled) as i32)) != 0 { ((b"Enable\0".as_ptr()) as *mut u8) } else { ((b"Disable\0".as_ptr()) as *mut u8) }), count);
    return ((count) as i64);
}

// source line 6224
unsafe extern "C" fn recovery_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut plat_priv: *mut cnss_plat_data = ((dev_get_drvdata(((dev) as *const device))) as *mut cnss_plat_data);
    let mut buf_size: u32 = (((4096 as u64)) as u32);
    let mut curr_len: u32 = (0 as u32);
    let mut buf_written: u32 = (0 as u32);
    if (!(!(plat_priv).is_null())) {
        return ((((19 as i32)).wrapping_neg()) as i64);
    }
    buf_written = ((scnprintf(buf, ((buf_size) as u64), ((b"Usage: echo [recovery_bitmap] > /sys/kernel/cnss/recovery\nBIT0 -- wlan fw recovery\nBIT1 -- wlan pcss recovery\n---------------------------------\n\0".as_ptr()) as *const u8))) as u32);
    { let __old = curr_len; let __nv = __old.wrapping_add(buf_written); curr_len = __nv; __nv };
    buf_written = ((scnprintf((buf).wrapping_offset((curr_len) as isize), ((((buf_size).wrapping_sub(curr_len))) as u64), ((b"WLAN recovery %s[%d]\n\0".as_ptr()) as *const u8), (if ((((*(plat_priv)).recovery_enabled) as i32)) != 0 { ((b"Enabled\0".as_ptr()) as *mut u8) } else { ((b"Disabled\0".as_ptr()) as *mut u8) }), (((*(plat_priv)).recovery_enabled) as i32))) as u32);
    { let __old = curr_len; let __nv = __old.wrapping_add(buf_written); curr_len = __nv; __nv };
    buf_written = ((scnprintf((buf).wrapping_offset((curr_len) as isize), ((((buf_size).wrapping_sub(curr_len))) as u64), ((b"WLAN PCSS recovery %s[%d]\n\0".as_ptr()) as *const u8), (if ((((*(plat_priv)).recovery_pcss_enabled) as i32)) != 0 { ((b"Enabled\0".as_ptr()) as *mut u8) } else { ((b"Disabled\0".as_ptr()) as *mut u8) }), (((*(plat_priv)).recovery_pcss_enabled) as i32))) as u32);
    { let __old = curr_len; let __nv = __old.wrapping_add(buf_written); curr_len = __nv; __nv };
    return ((curr_len) as i64);
}

// source line 6263
unsafe extern "C" fn tme_opt_file_download_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut buf_size: u32 = (((4096 as u64)) as u32);
    let mut curr_len: u32 = (0 as u32);
    let mut buf_written: u32 = (0 as u32);
    buf_written = ((scnprintf(buf, ((buf_size) as u64), ((b"Usage: echo [file_type] > /sys/kernel/cnss/tme_opt_file_download\nfile_type = sec -- For OEM_FUSE file\nfile_type = rpr -- For RPR file\nfile_type = dpr -- For DPR file\n\0".as_ptr()) as *const u8))) as u32);
    { let __old = curr_len; let __nv = __old.wrapping_add(buf_written); curr_len = __nv; __nv };
    return ((curr_len) as i64);
}

// source line 6280
unsafe extern "C" fn time_sync_period_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut plat_priv: *mut cnss_plat_data = ((dev_get_drvdata(((dev) as *const device))) as *mut cnss_plat_data);
    return ((scnprintf(buf, (4096 as u64), ((b"%u ms\n\0".as_ptr()) as *const u8), ((*(plat_priv)).ctrl_params).time_sync_period)) as i64);
}

// source line 6296
unsafe extern "C" fn cnss_get_min_time_sync_period_by_vote(mut plat_priv: *mut cnss_plat_data) -> u32 {
    let mut i: u32 = 0 as u32;
    let mut min_time_sync_period: u32 = (4294967295 as u32);
    let mut time_sync_period: u32 = 0 as u32;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((2 as i32)) as u32)))) { break '__kf_loop_1; }
            time_sync_period = (*((((&raw mut ((*(plat_priv)).ctrl_params).time_sync_period_vote)) as *mut u32)).wrapping_offset((i) as isize));
            if ((min_time_sync_period) > (time_sync_period)) {
                min_time_sync_period = time_sync_period;
            }
        }
    }
    return min_time_sync_period;
}

// source line 6310
unsafe extern "C" fn time_sync_period_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut plat_priv: *mut cnss_plat_data = ((dev_get_drvdata(((dev) as *const device))) as *mut cnss_plat_data);
    let mut time_sync_period: u32 = (0 as u32);
    if (!(!(plat_priv).is_null())) {
        return ((((19 as i32)).wrapping_neg()) as i64);
    }
    if ((sscanf(buf, ((b"%du\0".as_ptr()) as *const u8), (((&raw mut (time_sync_period))) as *mut u32))) != ((1 as i32))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"time_sync_period_store\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Invalid time sync sysfs command\n\0".as_ptr()) as *mut u8));
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if ((time_sync_period) < ((((2000 as i32)) as u32))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"time_sync_period_store\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Invalid time sync value\n\0".as_ptr()) as *mut u8));
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    (*((((&raw mut ((*(plat_priv)).ctrl_params).time_sync_period_vote)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = time_sync_period;
    time_sync_period = cnss_get_min_time_sync_period_by_vote(plat_priv);
    if ((time_sync_period) == ((4294967295 as u32))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"time_sync_period_store\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Invalid min time sync value\n\0".as_ptr()) as *mut u8));
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    cnss_bus_update_time_sync_period(plat_priv, time_sync_period);
    return ((count) as i64);
}

// source line 6352
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_update_time_sync_period(mut dev: *mut device, mut time_sync_period: u32) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = cnss_bus_dev_to_plat_priv(dev);
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    if ((time_sync_period) < ((((2000 as i32)) as u32))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_update_time_sync_period\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Invalid time sync value\n\0".as_ptr()) as *mut u8));
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut ((*(plat_priv)).ctrl_params).time_sync_period_vote)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = time_sync_period;
    time_sync_period = cnss_get_min_time_sync_period_by_vote(plat_priv);
    if ((time_sync_period) == ((4294967295 as u32))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_update_time_sync_period\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Invalid min time sync value\n\0".as_ptr()) as *mut u8));
        return ((22 as i32)).wrapping_neg();
    }
    cnss_bus_update_time_sync_period(plat_priv, time_sync_period);
    return (0 as i32);
}

// source line 6387
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_reset_time_sync_period(mut dev: *mut device) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = cnss_bus_dev_to_plat_priv(dev);
    let mut time_sync_period: u32 = (0 as u32);
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    (*((((&raw mut ((*(plat_priv)).ctrl_params).time_sync_period_vote)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (4294967295 as u32);
    time_sync_period = cnss_get_min_time_sync_period_by_vote(plat_priv);
    if ((time_sync_period) == ((4294967295 as u32))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_reset_time_sync_period\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Invalid min time sync value\n\0".as_ptr()) as *mut u8));
        return ((22 as i32)).wrapping_neg();
    }
    cnss_bus_update_time_sync_period(plat_priv, time_sync_period);
    return (0 as i32);
}

// source line 6413
unsafe extern "C" fn recovery_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut plat_priv: *mut cnss_plat_data = ((dev_get_drvdata(((dev) as *const device))) as *mut cnss_plat_data);
    let mut recovery: u32 = (0 as u32);
    if (!(!(plat_priv).is_null())) {
        return ((((19 as i32)).wrapping_neg()) as i64);
    }
    if ((sscanf(buf, ((b"%du\0".as_ptr()) as *const u8), (((&raw mut (recovery))) as *mut u32))) != ((1 as i32))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"recovery_store\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Invalid recovery sysfs command\n\0".as_ptr()) as *mut u8));
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    (*(plat_priv)).recovery_enabled = (((!((!((((recovery) & ((((1 as i32)) as u32)))) != 0))))) as u8);
    (*(plat_priv)).recovery_pcss_enabled = (((!((!((((recovery) & ((((2 as i32)) as u32)))) != 0))))) as u8);
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"recovery_store\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"%s WLAN recovery, count is %zu\n\0".as_ptr()) as *mut u8), (if ((((*(plat_priv)).recovery_enabled) as i32)) != 0 { ((b"Enable\0".as_ptr()) as *mut u8) } else { ((b"Disable\0".as_ptr()) as *mut u8) }), count);
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"recovery_store\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"%s PCSS recovery, count is %zu\n\0".as_ptr()) as *mut u8), (if ((((*(plat_priv)).recovery_pcss_enabled) as i32)) != 0 { ((b"Enable\0".as_ptr()) as *mut u8) } else { ((b"Disable\0".as_ptr()) as *mut u8) }), count);
    cnss_send_subsys_restart_level_msg(plat_priv);
    return ((count) as i64);
}

// source line 6440
unsafe extern "C" fn shutdown_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut plat_priv: *mut cnss_plat_data = ((dev_get_drvdata(((dev) as *const device))) as *mut cnss_plat_data);
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"shutdown_store\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Received shutdown notification\n\0".as_ptr()) as *mut u8));
    if !(plat_priv).is_null() {
        set_bit((((16 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
        cnss_bus_update_status(plat_priv, (((7 as i32)) as u32));
        cnss_timer_delete((((&raw mut (*(plat_priv)).fw_boot_timer)) as *mut timer_list));
        complete_all((((&raw mut (*(plat_priv)).power_up_complete)) as *mut completion));
        complete_all((((&raw mut (*(plat_priv)).cal_complete)) as *mut completion));
        complete_all((((&raw mut ((*(plat_priv)).xdump_helper).wl_over_bt_complete)) as *mut completion));
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"shutdown_store\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Shutdown notification handled\n\0".as_ptr()) as *mut u8));
    }
    return ((count) as i64);
}

// source line 6460
unsafe extern "C" fn fs_ready_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut fs_ready: i32 = (0 as i32);
    let mut plat_priv: *mut cnss_plat_data = ((dev_get_drvdata(((dev) as *const device))) as *mut cnss_plat_data);
    if ((sscanf(buf, ((b"%du\0".as_ptr()) as *const u8), (((&raw mut (fs_ready))) as *mut i32))) != ((1 as i32))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"fs_ready_store\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to parse fs_ready from buf=%s\n\0".as_ptr()) as *mut u8), buf);
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"fs_ready_store\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"File system is ready, fs_ready is %d, count is %zu\n\0".as_ptr()) as *mut u8), fs_ready, count);
    if (!(!(plat_priv).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"fs_ready_store\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"plat_priv is NULL\n\0".as_ptr()) as *mut u8));
        return ((count) as i64);
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"fs_ready_store\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"QMI is bypassed\n\0".as_ptr()) as *mut u8));
        return ((count) as i64);
    }
    set_bit((((25 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
    if ((((fs_ready) == ((1 as i32)))) && (((((*(plat_priv)).cbc_enabled) as i32)) != 0)) {
        cnss_driver_event_post(plat_priv, (((5 as i32)) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    }
    return ((count) as i64);
}

// source line 6495
unsafe extern "C" fn qdss_trace_start_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut plat_priv: *mut cnss_plat_data = ((dev_get_drvdata(((dev) as *const device))) as *mut cnss_plat_data);
    wlfw_qdss_trace_start(plat_priv);
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"qdss_trace_start_store\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Received QDSS start command\n\0".as_ptr()) as *mut u8));
    return ((count) as i64);
}

// source line 6506
unsafe extern "C" fn qdss_trace_stop_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut plat_priv: *mut cnss_plat_data = ((dev_get_drvdata(((dev) as *const device))) as *mut cnss_plat_data);
    let mut option: u32 = (0 as u32);
    if ((sscanf(buf, ((b"%du\0".as_ptr()) as *const u8), (((&raw mut (option))) as *mut u32))) != ((1 as i32))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    wlfw_qdss_trace_stop(plat_priv, ((option) as u64));
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"qdss_trace_stop_store\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Received QDSS stop command\n\0".as_ptr()) as *mut u8));
    return ((count) as i64);
}

// source line 6521
unsafe extern "C" fn qdss_conf_download_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut plat_priv: *mut cnss_plat_data = ((dev_get_drvdata(((dev) as *const device))) as *mut cnss_plat_data);
    cnss_wlfw_qdss_dnld_send_sync(plat_priv);
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"qdss_conf_download_store\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Received QDSS download config command\n\0".as_ptr()) as *mut u8));
    return ((count) as i64);
}

// source line 6531
unsafe extern "C" fn tme_opt_file_download_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    let mut cmd: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    '__lbl_runtime_pm_put: {
        plat_priv = ((dev_get_drvdata(((dev) as *const device))) as *mut cnss_plat_data);
        if ((count) > ((((5 as i32)) as u64))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"tme_opt_file_download_store\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Cmd length is larger than %zu bytes, count: %zu \0".as_ptr()) as *mut u8), (5 as i32), count);
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        if ((sscanf(buf, ((b"%5s\0".as_ptr()) as *const u8), (((&raw mut (cmd))) as *mut u8))) != ((1 as i32))) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"tme_opt_file_download_store\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Firmware is not ready yet\n\0".as_ptr()) as *mut u8));
            return ((count) as i64);
        }
        if (((((((((*(plat_priv)).device_id) == ((((4366 as i32)) as u64)))) || ((((*(plat_priv)).device_id) == ((((4369 as i32)) as u64)))))) || ((((*(plat_priv)).device_id) == ((((4370 as i32)) as u64)))))) && (((cnss_bus_runtime_pm_get_sync(plat_priv)) < ((0 as i32))))) {
            break '__lbl_runtime_pm_put;
        }
        if ((strcmp((((((&raw mut (cmd))) as *mut u8)) as *const u8), ((b"sec\0".as_ptr()) as *const u8))) == ((0 as i32))) {
            set_bit((((31 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
        } else {
            if ((strcmp((((((&raw mut (cmd))) as *mut u8)) as *const u8), ((b"rpr\0".as_ptr()) as *const u8))) == ((0 as i32))) {
                cnss_bus_load_tme_opt_file(plat_priv, (2 as i32));
                cnss_wlfw_tme_opt_file_dnld_send_sync(plat_priv, (2 as i32));
            } else {
                if ((strcmp((((((&raw mut (cmd))) as *mut u8)) as *const u8), ((b"dpr\0".as_ptr()) as *const u8))) == ((0 as i32))) {
                    cnss_bus_load_tme_opt_file(plat_priv, (3 as i32));
                    cnss_wlfw_tme_opt_file_dnld_send_sync(plat_priv, (3 as i32));
                }
            }
        }
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"tme_opt_file_download_store\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Received tme_opt_file_download indication cmd: %s\n\0".as_ptr()) as *mut u8), (((&raw mut (cmd))) as *mut u8));
    } // label: runtime_pm_put
    if (((((((*(plat_priv)).device_id) == ((((4366 as i32)) as u64)))) || ((((*(plat_priv)).device_id) == ((((4369 as i32)) as u64)))))) || ((((*(plat_priv)).device_id) == ((((4370 as i32)) as u64))))) {
        cnss_bus_runtime_pm_put(plat_priv);
    }
    return ((count) as i64);
    0 as i64
}

// source line 6578
unsafe extern "C" fn hw_trace_override_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut plat_priv: *mut cnss_plat_data = ((dev_get_drvdata(((dev) as *const device))) as *mut cnss_plat_data);
    let mut tmp: i32 = (0 as i32);
    if ((sscanf(buf, ((b"%du\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut i32))) != ((1 as i32))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    (*(plat_priv)).hw_trc_override = ((tmp) as u32);
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"hw_trace_override_store\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Received QDSS hw_trc_override indication\n\0".as_ptr()) as *mut u8));
    return ((count) as i64);
}

// source line 6593
unsafe extern "C" fn charger_mode_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut plat_priv: *mut cnss_plat_data = ((dev_get_drvdata(((dev) as *const device))) as *mut cnss_plat_data);
    let mut tmp: i32 = (0 as i32);
    if ((sscanf(buf, ((b"%du\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut i32))) != ((1 as i32))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    (*(plat_priv)).charger_mode = ((tmp) as u8);
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"charger_mode_store\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Received Charger Mode: %d\n\0".as_ptr()) as *mut u8), tmp);
    return ((count) as i64);
}

// source line 6608
unsafe extern "C" fn user_config_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut plat_priv: *mut cnss_plat_data = ((dev_get_drvdata(((dev) as *const device))) as *mut cnss_plat_data);
    let mut config: u64 = (0 as u64);
    let mut wl_over_bt: u8 = 0 as u8;
    let mut bt_over_wl: u8 = 0 as u8;
    if (!(!(plat_priv).is_null())) {
        return ((((19 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtoul(buf, (((10 as i32)) as u32), (((&raw mut (config))) as *mut u64))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"user_config_store\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Received User Config: %lu\n\0".as_ptr()) as *mut u8), config);
    wl_over_bt = (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (config))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (config))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (config))) as *mut u64)) as *const u64))) as i32) })) as u8);
    bt_over_wl = (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (config))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (config))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (config))) as *mut u64)) as *const u64))) as i32) })) as u8);
    cnss_xdump_update_user_cap(plat_priv, wl_over_bt, bt_over_wl);
    return ((count) as i64);
}

// source line 6629
unsafe extern "C" fn user_config_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut plat_priv: *mut cnss_plat_data = ((dev_get_drvdata(((dev) as *const device))) as *mut cnss_plat_data);
    let mut buf_size: u32 = (((4096 as u64)) as u32);
    let mut curr_len: u32 = (0 as u32);
    let mut buf_written: u32 = (0 as u32);
    if (!(!(plat_priv).is_null())) {
        return ((((19 as i32)).wrapping_neg()) as i64);
    }
    buf_written = ((scnprintf(buf, ((buf_size) as u64), ((b"Usage: echo [config_bitmap(in decimal format)] > /sys/kernel/cnss/user_config\nBIT0 -- XDUMP: Collect WLAN dump over BT\nBIT1 -- XDUMP: Collect BT dump over WLAN\n---------------------------------\n\0".as_ptr()) as *const u8))) as u32);
    { let __old = curr_len; let __nv = __old.wrapping_add(buf_written); curr_len = __nv; __nv };
    buf_written = ((scnprintf((buf).wrapping_offset((curr_len) as isize), ((((buf_size).wrapping_sub(curr_len))) as u64), ((b"XDUMP: User specified: %s\n\0".as_ptr()) as *const u8), (if (((cnss_xdump_cap::__bf_get_indicated((((&raw mut ((*(plat_priv)).xdump_helper).user_cap)) as *const cnss_xdump_cap))) as i32)) != 0 { ((b"Yes\0".as_ptr()) as *mut u8) } else { ((b"No\0".as_ptr()) as *mut u8) }))) as u32);
    { let __old = curr_len; let __nv = __old.wrapping_add(buf_written); curr_len = __nv; __nv };
    buf_written = ((scnprintf((buf).wrapping_offset((curr_len) as isize), ((((buf_size).wrapping_sub(curr_len))) as u64), ((b"XDUMP: Collect WLAN dump over BT: %s\n\0".as_ptr()) as *const u8), (if (((cnss_xdump_cap::__bf_get_wl_over_bt((((&raw mut ((*(plat_priv)).xdump_helper).user_cap)) as *const cnss_xdump_cap))) as i32)) != 0 { ((b"Enabled\0".as_ptr()) as *mut u8) } else { ((b"Disabled\0".as_ptr()) as *mut u8) }))) as u32);
    { let __old = curr_len; let __nv = __old.wrapping_add(buf_written); curr_len = __nv; __nv };
    buf_written = ((scnprintf((buf).wrapping_offset((curr_len) as isize), ((((buf_size).wrapping_sub(curr_len))) as u64), ((b"XDUMP: Collect BT dump over WLAN: %s\n\0".as_ptr()) as *const u8), (if (((cnss_xdump_cap::__bf_get_bt_over_wl((((&raw mut ((*(plat_priv)).xdump_helper).user_cap)) as *const cnss_xdump_cap))) as i32)) != 0 { ((b"Enabled\0".as_ptr()) as *mut u8) } else { ((b"Disabled\0".as_ptr()) as *mut u8) }))) as u32);
    { let __old = curr_len; let __nv = __old.wrapping_add(buf_written); curr_len = __nv; __nv };
    return ((curr_len) as i64);
}

// source line 6674
unsafe extern "C" fn wcn_name_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut plat_priv: *mut cnss_plat_data = ((dev_get_drvdata(((dev) as *const device))) as *mut cnss_plat_data);
    let mut device_name: [u8; 40] = core::mem::zeroed::<[u8; 40]>();
    let mut i: i32 = 0 as i32;
    let mut j: i32 = (0 as i32);
    if (!(!(plat_priv).is_null())) {
        return ((((19 as i32)).wrapping_neg()) as i64);
    }
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((22 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((22 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"wcn_name_show\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"PCI probe not complete, cannot get device name\n\0".as_ptr()) as *mut u8));
        return ((((11 as i32)).wrapping_neg()) as i64);
    }
    memset((((((&raw mut (device_name))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (40u64));
    cnss_bus_add_fw_prefix_name(plat_priv, (((&raw mut (device_name))) as *mut u8), ((b"\0".as_ptr()) as *mut u8));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !((((((*((((&raw mut (device_name))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) != ((0 as i32)))) { break '__kf_loop_1; }
            if (((((*((((&raw mut (device_name))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) != ((47 as i32))) {
                (*((((&raw mut (device_name))) as *mut u8)).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*((((&raw mut (device_name))) as *mut u8)).wrapping_offset((i) as isize));
            }
        }
    }
    (*((((&raw mut (device_name))) as *mut u8)).wrapping_offset((j) as isize)) = (0 as u8);
    if (!(((*((((&raw mut (device_name))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) != 0)) {
        return ((((19 as i32)).wrapping_neg()) as i64);
    }
    return ((scnprintf(buf, (((40 as i32)) as u64), ((b"%s\n\0".as_ptr()) as *const u8), (((&raw mut (device_name))) as *mut u8))) as i64);
}

// source line 6744
unsafe extern "C" fn cnss_create_sysfs_link(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut ret: i32 = 0 as i32;
    let mut cnss_name: [u8; 15] = core::mem::zeroed::<[u8; 15]>();
    let mut shutdown_name: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    '__lbl_out: {
        '__lbl_rm_cnss_link: {
            dev = (((&raw mut (*((*(plat_priv)).plat_dev)).dev)) as *mut device);
            if cnss_is_dual_wlan_enabled() {
                snprintf((((&raw mut (cnss_name))) as *mut u8), (((15 as i32)) as u64), ((b"cnss_%d\0".as_ptr()) as *const u8), (*(plat_priv)).plat_idx);
                snprintf((((&raw mut (shutdown_name))) as *mut u8), (32u64), ((b"shutdown_wlan_%d\0".as_ptr()) as *const u8), (*(plat_priv)).plat_idx);
            } else {
                snprintf((((&raw mut (cnss_name))) as *mut u8), (((15 as i32)) as u64), ((b"cnss\0".as_ptr()) as *const u8));
                snprintf((((&raw mut (shutdown_name))) as *mut u8), (32u64), ((b"shutdown_wlan\0".as_ptr()) as *const u8));
            }
            ret = sysfs_create_link(kernel_kobj, (((&raw mut (*(dev)).kobj)) as *mut kobject), (((((&raw mut (cnss_name))) as *mut u8)) as *const u8));
            if (ret) != 0 {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_create_sysfs_link\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to create cnss link, err = %d\n\0".as_ptr()) as *mut u8), ret);
                break '__lbl_out;
            }
            ret = sysfs_create_link(kernel_kobj, (((&raw mut (*(dev)).kobj)) as *mut kobject), (((((&raw mut (shutdown_name))) as *mut u8)) as *const u8));
            if (ret) != 0 {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_create_sysfs_link\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to create shutdown_wlan link, err = %d\n\0".as_ptr()) as *mut u8), ret);
                break '__lbl_rm_cnss_link;
            }
            return (0 as i32);
        } // label: rm_cnss_link
        sysfs_remove_link(kernel_kobj, (((((&raw mut (cnss_name))) as *mut u8)) as *const u8));
    } // label: out
    return ret;
    0 as i32
}

// source line 6785
unsafe extern "C" fn cnss_remove_sysfs_link(mut plat_priv: *mut cnss_plat_data) {
    let mut cnss_name: [u8; 15] = core::mem::zeroed::<[u8; 15]>();
    let mut shutdown_name: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    if cnss_is_dual_wlan_enabled() {
        snprintf((((&raw mut (cnss_name))) as *mut u8), (((15 as i32)) as u64), ((b"cnss_%d\0".as_ptr()) as *const u8), (*(plat_priv)).plat_idx);
        snprintf((((&raw mut (shutdown_name))) as *mut u8), (32u64), ((b"shutdown_wlan_%d\0".as_ptr()) as *const u8), (*(plat_priv)).plat_idx);
    } else {
        snprintf((((&raw mut (cnss_name))) as *mut u8), (((15 as i32)) as u64), ((b"cnss\0".as_ptr()) as *const u8));
        snprintf((((&raw mut (shutdown_name))) as *mut u8), (32u64), ((b"shutdown_wlan\0".as_ptr()) as *const u8));
    }
    sysfs_remove_link(kernel_kobj, (((((&raw mut (shutdown_name))) as *mut u8)) as *const u8));
    sysfs_remove_link(kernel_kobj, (((((&raw mut (cnss_name))) as *mut u8)) as *const u8));
}

// source line 6805
unsafe extern "C" fn cnss_create_sysfs(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        ret = (0 as i32);
        ret = devm_device_add_group((((&raw mut (*((*(plat_priv)).plat_dev)).dev)) as *mut device), (((((&raw mut (cnss_attr_group))) as *mut attribute_group)) as *const attribute_group));
        if (ret) != 0 {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_create_sysfs\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to create cnss device group, err = %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        cnss_create_sysfs_link(plat_priv);
        return (0 as i32);
    } // label: out
    return ret;
    0 as i32
}

// source line 6824
unsafe extern "C" fn cnss_remove_sysfs(mut plat_priv: *mut cnss_plat_data) {
    cnss_remove_sysfs_link(plat_priv);
}

// source line 6829
unsafe extern "C" fn cnss_event_work_init(mut plat_priv: *mut cnss_plat_data) -> i32 {
    {
        spinlock_check((((&raw mut (*(plat_priv)).event_lock)) as *mut spinlock));
        (*((((&raw mut (*(plat_priv)).event_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    (*(plat_priv)).event_wq = { { let mut _res: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = alloc_workqueue_noprof(((b"cnss_driver_event\0".as_ptr()) as *const u8), (((2 as i32)) as u32), (1 as i32));
    {
    }
} else {
    _res = alloc_workqueue_noprof(((b"cnss_driver_event\0".as_ptr()) as *const u8), (((2 as i32)) as u32), (1 as i32));
}
_res } };
    if (!(!((*(plat_priv)).event_wq).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_event_work_init\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to create event workqueue!\n\0".as_ptr()) as *mut u8));
        return ((14 as i32)).wrapping_neg();
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(plat_priv)).event_work)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(plat_priv)).event_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(plat_priv)).event_work)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(plat_priv)).event_work)) as *mut work_struct))).func = Some(cnss_driver_event_work);
        }
    }
    INIT_LIST_HEAD((((&raw mut (*(plat_priv)).event_list)) as *mut list_head));
    return (0 as i32);
}

// source line 6845
unsafe extern "C" fn cnss_event_work_deinit(mut plat_priv: *mut cnss_plat_data) {
    destroy_workqueue((*(plat_priv)).event_wq);
}

// source line 6850
unsafe extern "C" fn cnss_reboot_notifier(mut nb: *mut notifier_block, mut action: u64, mut data: *mut core::ffi::c_void) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = { {
}
(((((((nb) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((424 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_plat_data) };
    set_bit((((16 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
    cnss_bus_update_status(plat_priv, (((7 as i32)) as u32));
    cnss_timer_delete((((&raw mut (*(plat_priv)).fw_boot_timer)) as *mut timer_list));
    complete_all((((&raw mut (*(plat_priv)).power_up_complete)) as *mut completion));
    complete_all((((&raw mut (*(plat_priv)).cal_complete)) as *mut completion));
    complete_all((((&raw mut ((*(plat_priv)).xdump_helper).wl_over_bt_complete)) as *mut completion));
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_reboot_notifier\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Reboot is in progress with action %d\n\0".as_ptr()) as *mut u8), action);
    return (0 as i32);
}

// source line 6870
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_wlan_hw_disable_check(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut peripheralStateInfo: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut size: u64 = (0 as u64);
    if (*(plat_priv)).sec_peri_feature_disable {
        return (0 as i32);
    }
    peripheralStateInfo = ((qcom_smem_get(((((1 as i32)).wrapping_neg()) as u32), (((651 as i32)) as u32), (((&raw mut (size))) as *mut u64))) as *mut u32);
    if IS_ERR_OR_NULL(((peripheralStateInfo) as *const core::ffi::c_void)) {
        if ((((__kforge_ptr_err(((peripheralStateInfo) as *const core::ffi::c_void))) != (((((2 as i32)).wrapping_neg()) as i64)))) && (((__kforge_ptr_err(((peripheralStateInfo) as *const core::ffi::c_void))) != (((((19 as i32)).wrapping_neg()) as i64))))) {
            {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlan_hw_disable_check\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"ASSERT at line %d\n\0".as_ptr()) as *mut u8), (6885 as i32));
                { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_cnss2_main_9();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
            }
        }
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlan_hw_disable_check\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Secure HW feature not enabled. ret = %d\n\0".as_ptr()) as *mut u8), __kforge_ptr_err(((peripheralStateInfo) as *const core::ffi::c_void)));
        (*(plat_priv)).sec_peri_feature_disable = ((1 as i32)) != 0;
        return (0 as i32);
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlan_hw_disable_check\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Secure HW state: %d\n\0".as_ptr()) as *mut u8), (*(peripheralStateInfo)));
    if ((((((*(peripheralStateInfo))) >> (((8 as i32)) as u32))) & ((((1 as i32)) as u32)))) != 0 {
        set_bit((((24 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
    } else {
        clear_bit((((24 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
    }
    return (0 as i32);
}

// source line 6982
unsafe extern "C" fn cnss_sram_dump_init(mut plat_priv: *mut cnss_plat_data) {
    if (((((*(plat_priv)).device_id) == ((((4355 as i32)) as u64)))) && (((cnss_get_host_build_type()) == ((((1 as i32)) as u32))))) {
        (*(plat_priv)).sram_dump_start_addr = (((20971520 as i32)) as u32);
        (*(plat_priv)).sram_dump_size = (((4194304 as i32)) as u32);
    } else {
        if (((*(plat_priv)).device_id) == ((((4366 as i32)) as u64))) {
            (*(plat_priv)).sram_dump_start_addr = (((20971520 as i32)) as u32);
            (*(plat_priv)).sram_dump_size = (((4620288 as i32)) as u32);
        } else {
            if (((*(plat_priv)).device_id) == ((((4370 as i32)) as u64))) {
                (*(plat_priv)).sram_dump_start_addr = (((20971520 as i32)) as u32);
                (*(plat_priv)).sram_dump_size = (((5242880 as i32)) as u32);
            } else {
                if (((*(plat_priv)).device_id) == ((((4369 as i32)) as u64))) {
                    (*(plat_priv)).sram_dump_start_addr = (((20971520 as i32)) as u32);
                    (*(plat_priv)).sram_dump_size = (((4884480 as i32)) as u32);
                }
            }
        }
    }
}

// source line 7008
unsafe extern "C" fn cnss_initialize_mem_pool(mut device_id: u64) {
    cnss_initialize_prealloc_pool(device_id);
}

// source line 7012
unsafe extern "C" fn cnss_deinitialize_mem_pool() {
    cnss_deinitialize_prealloc_pool();
}

// source line 7025
unsafe extern "C" fn cnss_fmd_status_update_cb(mut cb_ctx: *mut core::ffi::c_void, mut status: bool) {
    let mut plat_priv: *mut cnss_plat_data = ((cb_ctx) as *mut cnss_plat_data);
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_fmd_status_update_cb\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"FMD status update: %d\n\0".as_ptr()) as *mut u8), ((status) as i32));
    if status {
        set_bit((((16 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
        cnss_bus_update_status(plat_priv, (((6 as i32)) as u32));
        cnss_bus_fmd_status(plat_priv, ((status) as i32));
    }
}

// source line 7037
unsafe extern "C" fn cnss_get_wlan_tsf_gpio_info(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut dev: *mut device = (((&raw mut (*((*(plat_priv)).plat_dev)).dev)) as *mut device);
    let mut tsf_info: *mut cnss_wlan_tsf_info = (((&raw mut (*(plat_priv)).tsf_info)) as *mut cnss_wlan_tsf_info);
    (*(tsf_info)).wlan_tsf_gpio = ((22 as i32)).wrapping_neg();
    (*(tsf_info)).irq_num = ((22 as i32)).wrapping_neg();
    if (!(!(of_find_property((((*(dev)).of_node) as *const device_node), ((b"qcom,wlan-tsf-gpio\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(tsf_info)).wlan_tsf_gpio = of_get_named_gpio((((*(dev)).of_node) as *const device_node), ((b"qcom,wlan-tsf-gpio\0".as_ptr()) as *const u8), (0 as i32));
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_wlan_tsf_gpio_info\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"WLAN TSF GPIO: %d\n\0".as_ptr()) as *mut u8), (*(tsf_info)).wlan_tsf_gpio);
    if (((*(tsf_info)).wlan_tsf_gpio) < ((0 as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 7057
unsafe extern "C" fn cnss_get_tsf_ts_info(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut plat_dev: *mut platform_device = (*(plat_priv)).plat_dev;
    let mut dev: *mut device = (((&raw mut (*(plat_dev)).dev)) as *mut device);
    let mut res: *mut resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut resource);
    let mut addr_len: u64 = 0 as u64;
    let mut base_addr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    res = platform_get_resource_byname(plat_dev, (((512 as i32)) as u32), ((b"tsf_irq_ts\0".as_ptr()) as *const u8));
    if (!(!(res).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_tsf_ts_info\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"TSF_IRQ_TS address is not present\n\0".as_ptr()) as *mut u8));
        return ((12 as i32)).wrapping_neg();
    }
    addr_len = resource_size(((res) as *const resource));
    base_addr = devm_ioremap(dev, (*(res)).start, addr_len);
    if (!(!(base_addr).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_tsf_ts_info\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Failed to get ts base address\n\0".as_ptr()) as *mut u8));
        return ((12 as i32)).wrapping_neg();
    }
    (((*(plat_priv)).tsf_info).irq_ts_info).cmd_ts_addr = (*(res)).start;
    (((*(plat_priv)).tsf_info).irq_ts_info).cmd_ts_addr_io = base_addr;
    (((*(plat_priv)).tsf_info).irq_ts_info).is_valid_addr = ((1 as i32)) != 0;
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_tsf_ts_info\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"TSF_IRQ_TS base address is %pa with length %pa base_addr %pa\n\0".as_ptr()) as *mut u8), (((&raw mut (((*(plat_priv)).tsf_info).irq_ts_info).cmd_ts_addr)) as *mut u64), (((&raw mut (addr_len))) as *mut u64), (((&raw mut (((*(plat_priv)).tsf_info).irq_ts_info).cmd_ts_addr_io)) as *mut *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 7089
unsafe extern "C" fn cnss_read_tsf_irq_ts(mut tsf_info: *mut cnss_wlan_tsf_info) {
    let mut data_val: u64 = 0 as u64;
    let mut tsf_cmd: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!(((*(tsf_info)).irq_ts_info).is_valid_addr)) {
        return;
    }
    tsf_cmd = ((*(tsf_info)).irq_ts_info).cmd_ts_addr_io;
    data_val = ((readl_relaxed((((((tsf_cmd) as *mut u8).wrapping_offset(((0 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void))) as u64);
    if (!((((data_val) & ((1 as u64)))) != 0)) {
        return;
    }
    if (((data_val) & ((256 as u64)))) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_read_tsf_irq_ts\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"tsf irq timestamp overflow detected\n\0".as_ptr()) as *mut u8));
    }
    data_val = ((readl_relaxed((((((tsf_cmd) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void))) as u64);
    { let __old = data_val; let __nv = (__old | (((((readl_relaxed((((((tsf_cmd) as *mut u8).wrapping_offset(((8 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void))) as u64)) << (((32 as i32)) as u32)))); data_val = __nv; __nv };
    if (!((data_val) != 0)) {
        return;
    }
    if ((((data_val).wrapping_mul((((10 as i32)) as u64)))) < (data_val)) {
        { let mut __base: u32 = (((192 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = data_val; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
data_val = { let __a: u64 = data_val; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
        (*(tsf_info)).host_time_us = ((data_val).wrapping_mul((((10 as i32)) as u64)));
        return;
    }
    data_val = ((data_val).wrapping_mul((((10 as i32)) as u64)));
    { let mut __base: u32 = (((192 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = data_val; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
data_val = { let __a: u64 = data_val; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
    (*(tsf_info)).host_time_us = data_val;
}

// source line 7120
unsafe extern "C" fn cnss_wlan_tsf_capture_threaded_handler(mut irq: i32, mut ctx: *mut core::ffi::c_void) -> u32 {
    let mut tsf_info: *mut cnss_wlan_tsf_info = ((ctx) as *mut cnss_wlan_tsf_info);
    if (!(!(tsf_info).is_null())) {
        return (((1 as i32)) as u32);
    }
    if (((((((((*(tsf_info)).irq_num) < ((0 as i32)))) || ((((*(tsf_info)).irq_num) != (irq))))) || ((!(((*(tsf_info)).wlan_tsf_handler).is_some()))))) || ((!(!((*(tsf_info)).context).is_null())))) {
        return (((1 as i32)) as u32);
    }
    cnss_read_tsf_irq_ts(tsf_info);
    (((*(tsf_info)).wlan_tsf_handler).unwrap_unchecked())((*(tsf_info)).context, (*(tsf_info)).host_time_us);
    return (((1 as i32)) as u32);
}

// source line 7137
unsafe extern "C" fn cnss_wlan_tsf_capture_irq_handler(mut irq: i32, mut ctx: *mut core::ffi::c_void) -> u32 {
    let mut tsf_info: *mut cnss_wlan_tsf_info = ((ctx) as *mut cnss_wlan_tsf_info);
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    if (!(!(tsf_info).is_null())) {
        return (((1 as i32)) as u32);
    }
    plat_priv = { {
}
(((((((tsf_info) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((7832 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_plat_data) };
    (*(tsf_info)).host_time_us = cnss_get_host_timestamp(plat_priv);
    return (((2 as i32)) as u32);
}

// source line 7151
unsafe extern "C" fn cnss_wlan_tsf_init(mut tsf_info: *mut cnss_wlan_tsf_info) -> i32 {
    let mut ret: i32 = 0 as i32;
    if (((*(tsf_info)).wlan_tsf_gpio) < ((0 as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    ret = gpio_request((((*(tsf_info)).wlan_tsf_gpio) as u32), ((b"wlan_tsf_gpio\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlan_tsf_init\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to request TSF GPIO %d, err = %d\n\0".as_ptr()) as *mut u8), (*(tsf_info)).wlan_tsf_gpio, ret);
        return ret;
    }
    gpio_direction_input((((*(tsf_info)).wlan_tsf_gpio) as u32));
    (*(tsf_info)).irq_num = gpio_to_irq((((*(tsf_info)).wlan_tsf_gpio) as u32));
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlan_tsf_init\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"WLAN TSF IRQ: %d\n\0".as_ptr()) as *mut u8), (*(tsf_info)).irq_num);
    if (((*(tsf_info)).irq_num) < ((0 as i32))) {
        gpio_free((((*(tsf_info)).wlan_tsf_gpio) as u32));
        (*(tsf_info)).wlan_tsf_gpio = ((22 as i32)).wrapping_neg();
        return ((22 as i32)).wrapping_neg();
    }
    ret = request_threaded_irq((((*(tsf_info)).irq_num) as u32), Some(cnss_wlan_tsf_capture_irq_handler), Some(cnss_wlan_tsf_capture_threaded_handler), (((129 as i32)) as u64), ((b"wlan_tsf\0".as_ptr()) as *const u8), ((tsf_info) as *mut core::ffi::c_void));
    if (ret) != 0 {
        gpio_free((((*(tsf_info)).wlan_tsf_gpio) as u32));
        (*(tsf_info)).wlan_tsf_gpio = ((22 as i32)).wrapping_neg();
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlan_tsf_init\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to request TSF IRQ, err = %d\n\0".as_ptr()) as *mut u8), ret);
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlan_tsf_init\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"request irq[%d], result: %d\n\0".as_ptr()) as *mut u8), (*(tsf_info)).irq_num, ret);
    return ret;
}

// source line 7189
unsafe extern "C" fn cnss_wlan_tsf_deinit(mut tsf_info: *mut cnss_wlan_tsf_info) {
    if (((*(tsf_info)).irq_num) >= ((0 as i32))) {
        free_irq((((*(tsf_info)).irq_num) as u32), ((tsf_info) as *mut core::ffi::c_void));
    }
    if (((*(tsf_info)).wlan_tsf_gpio) >= ((0 as i32))) {
        gpio_free((((*(tsf_info)).wlan_tsf_gpio) as u32));
        (*(tsf_info)).wlan_tsf_gpio = ((22 as i32)).wrapping_neg();
    }
    (*(tsf_info)).irq_num = ((22 as i32)).wrapping_neg();
    (*(tsf_info)).wlan_tsf_handler = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u64)>::None);
    (*(tsf_info)).context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
}

// source line 7204
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_register_tsf_captured_handler(mut dev: *mut device, mut handler: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u64)>, mut ctx: *mut core::ffi::c_void) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = cnss_bus_dev_to_plat_priv(dev);
    let mut tsf_info: *mut cnss_wlan_tsf_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_wlan_tsf_info);
    let mut ret: i32 = 0 as i32;
    if (!(!(plat_priv).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_register_tsf_captured_handler\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"plat_priv is NULL!\n\0".as_ptr()) as *mut u8));
        return ((22 as i32)).wrapping_neg();
    }
    tsf_info = (((&raw mut (*(plat_priv)).tsf_info)) as *mut cnss_wlan_tsf_info);
    ret = cnss_wlan_tsf_init(tsf_info);
    if (ret) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_register_tsf_captured_handler\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"wlan tsf irq is not initialized\n\0".as_ptr()) as *mut u8));
        return ((22 as i32)).wrapping_neg();
    }
    (*(tsf_info)).wlan_tsf_handler = handler;
    (*(tsf_info)).context = ctx;
    return (0 as i32);
}

// source line 7230
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_unregister_tsf_captured_handler(mut dev: *mut device, mut ctx: *mut core::ffi::c_void) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = cnss_bus_dev_to_plat_priv(dev);
    let mut tsf_info: *mut cnss_wlan_tsf_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_wlan_tsf_info);
    if (!(!(plat_priv).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_unregister_tsf_captured_handler\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"plat_priv is NULL!\n\0".as_ptr()) as *mut u8));
        return ((22 as i32)).wrapping_neg();
    }
    tsf_info = (((&raw mut (*(plat_priv)).tsf_info)) as *mut cnss_wlan_tsf_info);
    cnss_wlan_tsf_deinit(tsf_info);
    (*(tsf_info)).wlan_tsf_handler = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u64)>::None);
    (*(tsf_info)).context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    return (0 as i32);
}

// source line 7248
unsafe extern "C" fn cnss_misc_init(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut ret: i32 = cnss_init_sol_gpio(plat_priv);
    if (ret) != 0 {
        return ret;
    }
    timer_init_key((((&raw mut (*(plat_priv)).fw_boot_timer)) as *mut timer_list), Some(cnss_bus_fw_boot_timeout_hdlr), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
    ret = device_init_wakeup((((&raw mut (*((*(plat_priv)).plat_dev)).dev)) as *mut device), ((1 as i32)) != 0);
    if (ret) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_misc_init\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to init platform device wakeup source, err = %d\n\0".as_ptr()) as *mut u8), ret);
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(plat_priv)).recovery_work)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(plat_priv)).recovery_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(plat_priv)).recovery_work)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(plat_priv)).recovery_work)) as *mut work_struct))).func = Some(cnss_recovery_work_handler);
        }
    }
    init_completion((((&raw mut (*(plat_priv)).power_up_complete)) as *mut completion));
    init_completion((((&raw mut (*(plat_priv)).cal_complete)) as *mut completion));
    init_completion((((&raw mut (*(plat_priv)).rddm_complete)) as *mut completion));
    init_completion((((&raw mut (*(plat_priv)).recovery_complete)) as *mut completion));
    init_completion((((&raw mut (*(plat_priv)).daemon_connected)) as *mut completion));
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(plat_priv)).dev_lock)) as *mut mutex), ((b"&plat_priv->dev_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(plat_priv)).driver_ops_lock)) as *mut mutex), ((b"&plat_priv->driver_ops_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    ((*(plat_priv)).reboot_nb).notifier_call = Some(cnss_reboot_notifier);
    ret = register_reboot_notifier((((&raw mut (*(plat_priv)).reboot_nb)) as *mut notifier_block));
    if (ret) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_misc_init\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to register reboot notifier, err = %d\n\0".as_ptr()) as *mut u8), ret);
    }
    (*(plat_priv)).recovery_ws = wakeup_source_register((((&raw mut (*((*(plat_priv)).plat_dev)).dev)) as *mut device), ((b"CNSS_FW_RECOVERY\0".as_ptr()) as *const u8));
    if (!(!((*(plat_priv)).recovery_ws).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_misc_init\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to setup FW recovery wake source\n\0".as_ptr()) as *mut u8));
    }
    ret = cnss_plat_ipc_register((1 as i32), Some(cnss_daemon_connection_update_cb), ((plat_priv) as *mut core::ffi::c_void));
    if (ret) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_misc_init\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"QMI IPC connection call back register failed, err = %d\n\0".as_ptr()) as *mut u8), ret);
    }
    cnss_utils_register_status_notifier((0 as u32), Some(cnss_fmd_status_update_cb), ((plat_priv) as *mut core::ffi::c_void));
    cnss_sram_dump_init(plat_priv);
    if of_property_read_bool(((((*((*(plat_priv)).plat_dev)).dev).of_node) as *const device_node), ((b"qcom,rc-ep-short-channel\0".as_ptr()) as *const u8)) {
        cnss_set_feature_list(plat_priv, (5 as i32));
    }
    if (((((((*(plat_priv)).device_id) == ((((4366 as i32)) as u64)))) || ((((*(plat_priv)).device_id) == ((((4370 as i32)) as u64)))))) || ((((*(plat_priv)).device_id) == ((((4369 as i32)) as u64))))) {
        cnss_set_feature_list(plat_priv, (6 as i32));
    }
    ret = cnss_get_bdf_filename_from_dt(plat_priv);
    if (ret) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_misc_init\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Customer bdf filename prop not present in DT\n\0".as_ptr()) as *mut u8));
    }
    return (0 as i32);
}

// source line 7317
unsafe extern "C" fn cnss_sram_dump_deinit(mut plat_priv: *mut cnss_plat_data) {
    if !((*(plat_priv)).sram_dump).is_null() {
        vfree((((*(plat_priv)).sram_dump) as *const core::ffi::c_void));
        (*(plat_priv)).sram_dump = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
}

// source line 7327
unsafe extern "C" fn cnss_misc_deinit(mut plat_priv: *mut cnss_plat_data) {
    cnss_plat_ipc_unregister((1 as i32), ((plat_priv) as *mut core::ffi::c_void));
    complete_all((((&raw mut (*(plat_priv)).recovery_complete)) as *mut completion));
    complete_all((((&raw mut (*(plat_priv)).rddm_complete)) as *mut completion));
    complete_all((((&raw mut (*(plat_priv)).cal_complete)) as *mut completion));
    complete_all((((&raw mut (*(plat_priv)).power_up_complete)) as *mut completion));
    complete_all((((&raw mut (*(plat_priv)).daemon_connected)) as *mut completion));
    device_init_wakeup((((&raw mut (*((*(plat_priv)).plat_dev)).dev)) as *mut device), ((0 as i32)) != 0);
    unregister_reboot_notifier((((&raw mut (*(plat_priv)).reboot_nb)) as *mut notifier_block));
    cnss_timer_delete((((&raw mut (*(plat_priv)).fw_boot_timer)) as *mut timer_list));
    wakeup_source_unregister((*(plat_priv)).recovery_ws);
    cnss_deinit_direct_cx_host_sol_gpio(plat_priv);
    cnss_deinit_sol_gpio(plat_priv);
    cnss_sram_dump_deinit(plat_priv);
    kfree((((*(plat_priv)).on_chip_pmic_board_ids) as *const core::ffi::c_void));
}

// source line 7346
unsafe extern "C" fn cnss_init_time_sync_period_default(mut plat_priv: *mut cnss_plat_data) {
    (*((((&raw mut ((*(plat_priv)).ctrl_params).time_sync_period_vote)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (4294967295 as u32);
    (*((((&raw mut ((*(plat_priv)).ctrl_params).time_sync_period_vote)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((900000 as i32)) as u32);
}

// source line 7355
unsafe extern "C" fn cnss_init_board_id_src(mut plat_priv: *mut cnss_plat_data) {
    let mut val: u32 = (0 as u32);
    of_property_read_u32(((((*((*(plat_priv)).plat_dev)).dev).of_node) as *const device_node), ((b"qcom,board-id-src\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
    if ((val) >= ((((2 as i32)) as u32))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_init_board_id_src\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Invalid qcom,board-id-src=%u, using FW default\n\0".as_ptr()) as *mut u8), val);
        val = (0 as u32);
    }
    (*(plat_priv)).board_id_src = val;
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_init_board_id_src\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"board_id_src: %s (%u)\n\0".as_ptr()) as *mut u8), (if ((val) == ((0 as u32))) { ((b"FW-QMI\0".as_ptr()) as *mut u8) } else { ((b"PCIe-map\0".as_ptr()) as *mut u8) }), val);
}

// source line 7375
unsafe extern "C" fn cnss_init_control_params(mut plat_priv: *mut cnss_plat_data) {
    ((*(plat_priv)).ctrl_params).quirks = (0 as u64);
    (*(plat_priv)).cbc_enabled = ((true) && ((((of_property_read_bool(((((*((*(plat_priv)).plat_dev)).dev).of_node) as *const device_node), ((b"qcom,wlan-cbc-enabled\0".as_ptr()) as *const u8))) as i32)) != 0));
    ((*(plat_priv)).ctrl_params).mhi_timeout = (0 as u32);
    ((*(plat_priv)).ctrl_params).mhi_m2_timeout = (((25 as i32)) as u32);
    ((*(plat_priv)).ctrl_params).qmi_timeout = (((10000 as i32)) as u32);
    ((*(plat_priv)).ctrl_params).bdf_type = (((1 as i32)) as u32);
    ((*(plat_priv)).ctrl_params).time_sync_period = (((900000 as i32)) as u32);
    cnss_init_time_sync_period_default(plat_priv);
    (*(plat_priv)).adsp_pc_enabled = ((1 as i32)) != 0;
    cnss_init_board_id_src(plat_priv);
}

// source line 7396
unsafe extern "C" fn cnss_get_pm_domain_info(mut plat_priv: *mut cnss_plat_data) {
    let mut dev: *mut device = (((&raw mut (*((*(plat_priv)).plat_dev)).dev)) as *mut device);
    (*(plat_priv)).use_pm_domain = ((of_property_read_bool((((*(dev)).of_node) as *const device_node), ((b"use-pm-domain\0".as_ptr()) as *const u8))) as u8);
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_pm_domain_info\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"use-pm-domain is %d\n\0".as_ptr()) as *mut u8), (((*(plat_priv)).use_pm_domain) as i32));
}

// source line 7406
unsafe extern "C" fn cnss_use_fw_path_with_prefix(mut plat_priv: *mut cnss_plat_data) -> bool {
    return (((((((of_property_read_bool(((((*((*(plat_priv)).plat_dev)).dev).of_node) as *const device_node), ((b"qcom,converged-dt\0".as_ptr()) as *const u8))) as i32)) != 0) || ((((of_property_read_bool(((((*((*(plat_priv)).plat_dev)).dev).of_node) as *const device_node), ((b"qcom,same-dt-multi-dev\0".as_ptr()) as *const u8))) as i32)) != 0))) || ((((of_property_read_bool(((((*((*(plat_priv)).plat_dev)).dev).of_node) as *const device_node), ((b"qcom,multi-wlan-exchg\0".as_ptr()) as *const u8))) as i32)) != 0));
}

// source line 7475
#[inline(always)]
unsafe extern "C" fn cnss_use_nv_mac(mut plat_priv: *mut cnss_plat_data) -> bool {
    return of_property_read_bool(((((*((*(plat_priv)).plat_dev)).dev).of_node) as *const device_node), ((b"use-nv-mac\0".as_ptr()) as *const u8));
}

// source line 7481
unsafe extern "C" fn cnss_get_rc_pm_control_info(mut plat_priv: *mut cnss_plat_data) {
    (*(plat_priv)).rc_pm_control = of_property_read_bool(((((*((*(plat_priv)).plat_dev)).dev).of_node) as *const device_node), ((b"wlan-rc-pm-control\0".as_ptr()) as *const u8));
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_rc_pm_control_info\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"rc_pm_control: %d\n\0".as_ptr()) as *mut u8), (((*(plat_priv)).rc_pm_control) as i32));
}

// source line 7489
unsafe extern "C" fn cnss_get_cx_mode_from_dt(mut plat_priv: *mut cnss_plat_data) {
    let mut cx_mode_dt: u32 = 0 as u32;
    if (of_property_read_u32(((((*((*(plat_priv)).plat_dev)).dev).of_node) as *const device_node), ((b"cx-mode\0".as_ptr()) as *const u8), (((&raw mut (cx_mode_dt))) as *mut u32))) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_cx_mode_from_dt\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"cx-mode not found in DT, defaulting to CX_LEGACY\n\0".as_ptr()) as *mut u8));
        (*(plat_priv)).cx_mode = (0 as u32);
        return;
    }
    match ((cx_mode_dt) as i128) {
        0 | 1 | 2 | 3 => '__kf_sw_1: {
            (*(plat_priv)).cx_mode = cx_mode_dt;
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_cx_mode_from_dt\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"CX mode set to %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).cx_mode);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_cx_mode_from_dt\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Invalid cx-mode value %d, defaulting to CX_LEGACY\n\0".as_ptr()) as *mut u8), cx_mode_dt);
            (*(plat_priv)).cx_mode = (0 as u32);
            break '__kf_sw_1;
        },
    }
}

// source line 7516
unsafe extern "C" fn cnss_get_dev_cfg_node(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut child: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut id: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut id_n: i32 = 0 as i32;
    let mut device_identifier_gpio: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut gpio_value: u8 = 0 as u8;
    if (((*(plat_priv)).dt_type) != ((((1 as i32)) as u32))) {
        return (0 as i32);
    }
    ret = cnss_get_wlan_sw_ctrl(plat_priv);
    if (ret) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_dev_cfg_node\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Failed to parse wlan_sw_ctrl gpio, error:%d\0".as_ptr()) as *mut u8), ret);
        return ret;
    }
    device_identifier_gpio = ((*(plat_priv)).pinctrl_info).wlan_sw_ctrl_gpio;
    gpio_value = ((gpio_get_value(((device_identifier_gpio) as u32))) as u8);
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_dev_cfg_node\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Value of Device Identifier GPIO: %d\n\0".as_ptr()) as *mut u8), ((gpio_value) as i32));
    {
        child = of_get_next_available_child(((((*((*(plat_priv)).plat_dev)).dev).of_node) as *const device_node), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node));
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut device_node = of_get_next_available_child(((((*((*(plat_priv)).plat_dev)).dev).of_node) as *const device_node), child); child = __v; __v }; }
            if !(((child) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node)))) { break '__kf_loop_1; }
            if (strcmp((*(child)).name, ((b"chip_cfg\0".as_ptr()) as *const u8))) != 0 {
                continue '__kf_loop_1;
            }
            id_n = of_property_count_u32_elems(((child) as *const device_node), ((b"supported-ids\0".as_ptr()) as *const u8));
            if ((id_n) <= ((0 as i32))) {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_dev_cfg_node\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Device id is NOT set\n\0".as_ptr()) as *mut u8));
                return ((22 as i32)).wrapping_neg();
            }
            {
                i = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (((id_n) as u32)))) { break '__kf_loop_2; }
                    ret = of_property_read_u32_index(((child) as *const device_node), ((b"supported-ids\0".as_ptr()) as *const u8), i, (((&raw mut (id))) as *mut u32));
                    if (ret) != 0 {
                        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_dev_cfg_node\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to read supported ids\n\0".as_ptr()) as *mut u8));
                        return ((22 as i32)).wrapping_neg();
                    }
                    if (((((gpio_value) as i32)) != 0) && (((id) == ((((4355 as i32)) as u32))))) {
                        ((*((*(plat_priv)).plat_dev)).dev).of_node = child;
                        (*(plat_priv)).device_id = (((4355 as i32)) as u64);
                        cnss_utils_update_device_type((1 as i32));
                        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_dev_cfg_node\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"got node[%s@%d] for device[0x%x]\n\0".as_ptr()) as *mut u8), (*(child)).name, i, id);
                        return (0 as i32);
                    } else {
                        if (((!((gpio_value) != 0))) && (((id) == ((((4359 as i32)) as u32))))) {
                            ((*((*(plat_priv)).plat_dev)).dev).of_node = child;
                            (*(plat_priv)).device_id = (((4359 as i32)) as u64);
                            cnss_utils_update_device_type((0 as i32));
                            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_dev_cfg_node\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"got node[%s@%d] for device[0x%x]\n\0".as_ptr()) as *mut u8), (*(child)).name, i, id);
                            return (0 as i32);
                        }
                    }
                }
            }
        }
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 7581
#[inline(always)]
unsafe extern "C" fn cnss_dt_type(mut plat_priv: *mut cnss_plat_data) -> u32 {
    let mut is_converged_dt: bool = of_property_read_bool(((((*((*(plat_priv)).plat_dev)).dev).of_node) as *const device_node), ((b"qcom,converged-dt\0".as_ptr()) as *const u8));
    let mut is_multi_wlan_xchg: bool = false;
    if is_converged_dt {
        return (((1 as i32)) as u32);
    }
    is_multi_wlan_xchg = of_property_read_bool(((((*((*(plat_priv)).plat_dev)).dev).of_node) as *const device_node), ((b"qcom,multi-wlan-exchg\0".as_ptr()) as *const u8));
    if is_multi_wlan_xchg {
        return (((2 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 7598
unsafe extern "C" fn cnss_wlan_device_init(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut retry: i32 = 0 as i32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                ret = (0 as i32);
                retry = (0 as i32);
                if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                    return (0 as i32);
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: retry
            1 => {
                ret = cnss_power_on_device(plat_priv, ((1 as i32)) != 0);
                if (ret) != 0 {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                ret = cnss_bus_init(plat_priv);
                if (ret) != 0 {
                    if ((((ret) != (((517 as i32)).wrapping_neg()))) && ((({ let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __old }) < ((4 as i32))))) {
                        cnss_power_off_device(plat_priv);
                        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlan_device_init\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Retry cnss_bus_init #%d\n\0".as_ptr()) as *mut u8), retry);
                        msleep((((((500 as i32)).wrapping_mul(retry))) as u32));
                        __kforge_lbl = 1; continue '__kforge_sm;
                    }
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                return (0 as i32);
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: power_off
            2 => {
                cnss_power_off_device(plat_priv);
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: end
            3 => {
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 7630
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_wlan_hw_enable() -> i32 {
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    let mut ret: i32 = 0 as i32;
    let mut __ret_warn_on: i32 = 0 as i32;
    '__lbl_register_driver: {
        ret = (0 as i32);
        plat_priv = cnss_get_first_plat_priv();
        if (!(!(plat_priv).is_null())) {
            return ((19 as i32)).wrapping_neg();
        }
        clear_bit((((24 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((22 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((22 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            break '__lbl_register_driver;
        }
        ret = cnss_wlan_device_init(plat_priv);
        if (ret) != 0 {
            if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((24 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((24 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlan_hw_enable\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"ASSERT at line %d\n\0".as_ptr()) as *mut u8), (7646 as i32));
                    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_cnss2_main_10();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                }
            }
            return ret;
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((25 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((25 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            cnss_driver_event_post(plat_priv, (((5 as i32)) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        }
    } // label: register_driver
    if !((*(plat_priv)).driver_ops).is_null() {
        ret = cnss_wlan_register_driver((*(plat_priv)).driver_ops);
    }
    return ret;
    0 as i32
}

// source line 7663
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_set_wfc_mode(mut dev: *mut device, mut cfg: cnss_wfc_cfg) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = cnss_bus_dev_to_plat_priv(dev);
    let mut ret: i32 = (0 as i32);
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((14 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((14 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_wfc_mode\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Ignore host request as IMS server is connected\0".as_ptr()) as *mut u8));
        return ret;
    }
    ret = cnss_wlfw_send_host_wfc_call_status(plat_priv, cfg);
    return ret;
}

// source line 7683
unsafe extern "C" fn cnss_tcdev_get_max_state(mut tcdev: *mut thermal_cooling_device, mut thermal_state: *mut u64) -> i32 {
    let mut cnss_tcdev: *mut cnss_thermal_cdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_thermal_cdev);
    if (((!(!(tcdev).is_null()))) || ((!(!((*(tcdev)).devdata).is_null())))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_tcdev_get_max_state\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"tcdev or tcdev->devdata is null!\n\0".as_ptr()) as *mut u8));
        return ((22 as i32)).wrapping_neg();
    }
    cnss_tcdev = (((*(tcdev)).devdata) as *mut cnss_thermal_cdev);
    (*(thermal_state)) = (*(cnss_tcdev)).max_thermal_state;
    return (0 as i32);
}

// source line 7699
unsafe extern "C" fn cnss_tcdev_get_cur_state(mut tcdev: *mut thermal_cooling_device, mut thermal_state: *mut u64) -> i32 {
    let mut cnss_tcdev: *mut cnss_thermal_cdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_thermal_cdev);
    if (((!(!(tcdev).is_null()))) || ((!(!((*(tcdev)).devdata).is_null())))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_tcdev_get_cur_state\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"tcdev or tcdev->devdata is null!\n\0".as_ptr()) as *mut u8));
        return ((22 as i32)).wrapping_neg();
    }
    cnss_tcdev = (((*(tcdev)).devdata) as *mut cnss_thermal_cdev);
    (*(thermal_state)) = (*(cnss_tcdev)).curr_thermal_state;
    return (0 as i32);
}

// source line 7715
unsafe extern "C" fn cnss_tcdev_set_cur_state(mut tcdev: *mut thermal_cooling_device, mut thermal_state: u64) -> i32 {
    let mut cnss_tcdev: *mut cnss_thermal_cdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_thermal_cdev);
    let mut plat_priv: *mut cnss_plat_data = cnss_get_plat_priv((core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device));
    let mut ret: i32 = (0 as i32);
    if (((!(!(tcdev).is_null()))) || ((!(!((*(tcdev)).devdata).is_null())))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_tcdev_set_cur_state\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"tcdev or tcdev->devdata is null!\n\0".as_ptr()) as *mut u8));
        return ((22 as i32)).wrapping_neg();
    }
    cnss_tcdev = (((*(tcdev)).devdata) as *mut cnss_thermal_cdev);
    if ((thermal_state) > ((*(cnss_tcdev)).max_thermal_state)) {
        return ((22 as i32)).wrapping_neg();
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_long_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_tcdev_set_cur_state\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Cooling device set current state: %ld,for cdev id %d\0".as_ptr()) as *mut u8), thermal_state, (*(cnss_tcdev)).tcdev_id);
    mutex_lock((((&raw mut (*(plat_priv)).tcdev_lock)) as *mut mutex));
    ret = cnss_bus_set_therm_cdev_state(plat_priv, thermal_state, (*(cnss_tcdev)).tcdev_id);
    if (!((ret) != 0)) {
        (*(cnss_tcdev)).curr_thermal_state = thermal_state;
    }
    mutex_unlock((((&raw mut (*(plat_priv)).tcdev_lock)) as *mut mutex));
    if (ret) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_tcdev_set_cur_state\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Setting Current Thermal State Failed: %d,for cdev id %d\0".as_ptr()) as *mut u8), ret, (*(cnss_tcdev)).tcdev_id);
        return ret;
    }
    return (0 as i32);
}

// source line 7757
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_thermal_cdev_register(mut dev: *mut device, mut max_state: u64, mut tcdev_id: i32) -> i32 {
    let mut r#priv: *mut cnss_plat_data = cnss_get_plat_priv((core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device));
    let mut cnss_tcdev: *mut cnss_thermal_cdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_thermal_cdev);
    let mut cdev_node_name: [u8; 20] = [0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8];
    let mut dev_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut ret: i32 = (0 as i32);
    if (!(!(r#priv).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_thermal_cdev_register\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Platform driver is not initialized!\n\0".as_ptr()) as *mut u8));
        return ((19 as i32)).wrapping_neg();
    }
    cnss_tcdev = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((56u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((56u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut cnss_thermal_cdev);
    if (!(!(cnss_tcdev).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_thermal_cdev_register\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to allocate cnss_tcdev object!\n\0".as_ptr()) as *mut u8));
        return ((12 as i32)).wrapping_neg();
    }
    (*(cnss_tcdev)).tcdev_id = tcdev_id;
    (*(cnss_tcdev)).max_thermal_state = max_state;
    snprintf((((&raw mut (cdev_node_name))) as *mut u8), (((20 as i32)) as u64), ((b"qcom,cnss_cdev%d\0".as_ptr()) as *const u8), tcdev_id);
    dev_node = of_find_node_by_name((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node), (((((&raw mut (cdev_node_name))) as *mut u8)) as *const u8));
    if (!(!(dev_node).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_thermal_cdev_register\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to get cooling device node\n\0".as_ptr()) as *mut u8));
        kfree(((cnss_tcdev) as *const core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_thermal_cdev_register\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"tcdev node->name=%s\n\0".as_ptr()) as *mut u8), (*(dev_node)).name);
    if !(of_find_property(((dev_node) as *const device_node), ((b"#cooling-cells\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null() {
        (*(cnss_tcdev)).tcdev = thermal_of_cooling_device_register(dev_node, (0 as u32), (((((&raw mut (cdev_node_name))) as *mut u8)) as *const u8), ((cnss_tcdev) as *mut core::ffi::c_void), (((((&raw mut (cnss_cooling_ops))) as *mut thermal_cooling_device_ops)) as *const thermal_cooling_device_ops));
        if IS_ERR_OR_NULL((((*(cnss_tcdev)).tcdev) as *const core::ffi::c_void)) {
            ret = ((__kforge_ptr_err((((*(cnss_tcdev)).tcdev) as *const core::ffi::c_void))) as i32);
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_thermal_cdev_register\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Cooling device register failed: %d, for cdev id %d\n\0".as_ptr()) as *mut u8), ret, (*(cnss_tcdev)).tcdev_id);
            kfree(((cnss_tcdev) as *const core::ffi::c_void));
        } else {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_thermal_cdev_register\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Cooling device registered for cdev id %d\0".as_ptr()) as *mut u8), (*(cnss_tcdev)).tcdev_id);
            mutex_lock((((&raw mut (*(r#priv)).tcdev_lock)) as *mut mutex));
            list_add((((&raw mut (*(cnss_tcdev)).tcdev_list)) as *mut list_head), (((&raw mut (*(r#priv)).cnss_tcdev_list)) as *mut list_head));
            mutex_unlock((((&raw mut (*(r#priv)).tcdev_lock)) as *mut mutex));
        }
    } else {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_thermal_cdev_register\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Cooling device registration not supported\0".as_ptr()) as *mut u8));
        kfree(((cnss_tcdev) as *const core::ffi::c_void));
        ret = ((95 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 7821
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_thermal_cdev_unregister(mut dev: *mut device, mut tcdev_id: i32) {
    let mut r#priv: *mut cnss_plat_data = cnss_get_plat_priv((core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device));
    let mut cnss_tcdev: *mut cnss_thermal_cdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_thermal_cdev);
    if (!(!(r#priv).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_thermal_cdev_unregister\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Platform driver is not initialized!\n\0".as_ptr()) as *mut u8));
        return;
    }
    mutex_lock((((&raw mut (*(r#priv)).tcdev_lock)) as *mut mutex));
    '__kf_loop_1: while (!((list_empty((((((&raw mut (*(r#priv)).cnss_tcdev_list)) as *mut list_head)) as *const list_head))) != 0)) {
        cnss_tcdev = { {
}
((((((((*((((&raw mut (*(r#priv)).cnss_tcdev_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_thermal_cdev) };
        thermal_cooling_device_unregister((*(cnss_tcdev)).tcdev);
        list_del((((&raw mut (*(cnss_tcdev)).tcdev_list)) as *mut list_head));
        kfree(((cnss_tcdev) as *const core::ffi::c_void));
    }
    mutex_unlock((((&raw mut (*(r#priv)).tcdev_lock)) as *mut mutex));
}

// source line 7844
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_get_curr_therm_cdev_state(mut dev: *mut device, mut thermal_state: *mut u64, mut tcdev_id: i32) -> i32 {
    let mut r#priv: *mut cnss_plat_data = cnss_get_plat_priv((core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device));
    let mut cnss_tcdev: *mut cnss_thermal_cdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_thermal_cdev);
    if (!(!(r#priv).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_curr_therm_cdev_state\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Platform driver is not initialized!\n\0".as_ptr()) as *mut u8));
        return ((19 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(r#priv)).tcdev_lock)) as *mut mutex));
    {
        cnss_tcdev = { {
}
((((((((*((((&raw mut (*(r#priv)).cnss_tcdev_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_thermal_cdev) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cnss_thermal_cdev = { {
}
(((((((((*(cnss_tcdev)).tcdev_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_thermal_cdev) }; cnss_tcdev = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(cnss_tcdev)).tcdev_list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(r#priv)).cnss_tcdev_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(cnss_tcdev)).tcdev_id) != (tcdev_id)) {
                continue '__kf_loop_1;
            }
            (*(thermal_state)) = (*(cnss_tcdev)).curr_thermal_state;
            mutex_unlock((((&raw mut (*(r#priv)).tcdev_lock)) as *mut mutex));
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_curr_therm_cdev_state\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Cooling device current state: %ld, for cdev id %d\0".as_ptr()) as *mut u8), (*(cnss_tcdev)).curr_thermal_state, tcdev_id);
            return (0 as i32);
        }
    }
    mutex_unlock((((&raw mut (*(r#priv)).tcdev_lock)) as *mut mutex));
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_curr_therm_cdev_state\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Cooling device ID not found: %d\0".as_ptr()) as *mut u8), tcdev_id);
    return ((22 as i32)).wrapping_neg();
}

// source line 7873
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_get_cpumask_for_wlan_rx_interrupts(mut dev: *mut device, mut cpu_mask: *mut u32) {
    let mut r#priv: *mut cnss_plat_data = cnss_get_plat_priv((core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device));
    (*(cpu_mask)) = (*(r#priv)).cpumask_for_rx_intrs;
}

// source line 7882
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_get_cpumask_for_wlan_tx_comp_interrupts(mut dev: *mut device, mut cpu_mask: *mut u32) {
    let mut r#priv: *mut cnss_plat_data = cnss_get_plat_priv((core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device));
    (*(cpu_mask)) = (*(r#priv)).cpumask_for_tx_comp_intrs;
}

// source line 7891
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_get_napi_ipi_redirect_enabled(mut dev: *mut device) -> bool {
    let mut r#priv: *mut cnss_plat_data = cnss_get_plat_priv((core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device));
    if (!(!(r#priv).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_napi_ipi_redirect_enabled\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Platform driver is not initialized!\n\0".as_ptr()) as *mut u8));
        return ((0 as i32)) != 0;
    }
    return (*(r#priv)).napi_ipi_redirect_enable;
}

// source line 7905
unsafe extern "C" fn cnss_get_cpumask_for_wlan_txrx_intr(mut plat_priv: *mut cnss_plat_data) {
    let mut dev: *mut device = (((&raw mut (*((*(plat_priv)).plat_dev)).dev)) as *mut device);
    let mut cpumask: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    let mut ret: i32 = of_property_read_u32_array((((*(dev)).of_node) as *const device_node), ((b"wlan-txrx-intr-cpumask\0".as_ptr()) as *const u8), (((&raw mut (cpumask))) as *mut u32), (((2 as i32)) as u64));
    if (ret) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_cpumask_for_wlan_txrx_intr\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"irq affinity not defined in DT, applying default affinity\0".as_ptr()) as *mut u8));
        return;
    }
    (*(plat_priv)).cpumask_for_rx_intrs = (*((((&raw mut (cpumask))) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    (*(plat_priv)).cpumask_for_tx_comp_intrs = (*((((&raw mut (cpumask))) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
}

// source line 7929
unsafe extern "C" fn cnss_xdump_init(mut plat_priv: *mut cnss_plat_data) {
    cnss_xdump_cap::__bf_set_bt_over_wl((((&raw mut ((*(plat_priv)).xdump_helper).wl_cap)) as *mut cnss_xdump_cap), (((1 as i32)) as u8));
    cnss_xdump_cap::__bf_set_wl_over_bt((((&raw mut ((*(plat_priv)).xdump_helper).wl_cap)) as *mut cnss_xdump_cap), (((1 as i32)) as u8));
    init_completion((((&raw mut ((*(plat_priv)).xdump_helper).wl_over_bt_complete)) as *mut completion));
}

// source line 7952
unsafe extern "C" fn cnss_vendor_wonder_comp_bind(mut comp: *mut device, mut master: *mut device, mut master_data: *mut core::ffi::c_void) -> i32 {
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_vendor_wonder_comp_bind\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"vendor wonder bound to master device %s\n\0".as_ptr()) as *mut u8), dev_name(((master) as *const device)));
    return (0 as i32);
}

// source line 7970
unsafe extern "C" fn cnss_vendor_wonder_comp_unbind(mut comp: *mut device, mut master: *mut device, mut master_data: *mut core::ffi::c_void) {
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_vendor_wonder_comp_unbind\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"vendor wonder unbound to master device\n\0".as_ptr()) as *mut u8));
}

// source line 7984
#[inline(always)]
unsafe extern "C" fn cnss_add_vendor_wonder_component() -> i32 {
    platform_set_drvdata(wonder_plat_dev, ((wonder_priv_data) as *mut core::ffi::c_void));
    return component_add((((&raw mut (*(wonder_plat_dev)).dev)) as *mut device), (((&raw const (wonder_comp_ops))) as *const component_ops));
}

// source line 7991
#[inline(always)]
unsafe extern "C" fn cnss_del_vendor_wonder_component() {
    component_del((((&raw mut (*(wonder_plat_dev)).dev)) as *mut device), (((&raw const (wonder_comp_ops))) as *const component_ops));
    platform_set_drvdata(wonder_plat_dev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 7997
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_set_vendor_wonder_priv_data(mut priv_data: *const core::ffi::c_void) -> i32 {
    wonder_priv_data = priv_data;
    if (!(!(wonder_plat_dev).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_vendor_wonder_priv_data\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"vendor wonder plat device not available\n\0".as_ptr()) as *mut u8));
        return (0 as i32);
    }
    if !(wonder_priv_data).is_null() {
        cnss_add_vendor_wonder_component();
    } else {
        cnss_del_vendor_wonder_component();
    }
    return (0 as i32);
}

// source line 8015
unsafe extern "C" fn cnss_vendor_wonder_dev_probe(mut plat_dev: *mut platform_device) -> i32 {
    if (!(!(wonder_plat_dev).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_vendor_wonder_dev_probe\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"wlan vendor wonder device probed!\n\0".as_ptr()) as *mut u8));
        wonder_plat_dev = plat_dev;
        if !(wonder_priv_data).is_null() {
            return cnss_add_vendor_wonder_component();
        }
        return (0 as i32);
    } else {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_vendor_wonder_dev_probe\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"wlan vendor wonder device already exists!\n\0".as_ptr()) as *mut u8));
        return ((17 as i32)).wrapping_neg();
    }
    0 as i32
}

// source line 8031
unsafe extern "C" fn cnss_vendor_wonder_dev_remove() {
    if ((!(wonder_plat_dev).is_null()) && (!(wonder_priv_data).is_null())) {
        cnss_del_vendor_wonder_component();
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_vendor_wonder_dev_remove\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"wlan vendor wonder device removed!\n\0".as_ptr()) as *mut u8));
    wonder_plat_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    wonder_priv_data = (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void);
}

// source line 8041
unsafe extern "C" fn cnss_get_bdf_filename_from_dt(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut tmp_str: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut ret: i32 = (0 as i32);
    let mut bdf_len: u64 = 0 as u64;
    if (((!(!(plat_priv).is_null()))) || ((!(!((*(plat_priv)).plat_dev).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    memset((((((&raw mut (*(plat_priv)).bdfname_dt)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (40u64));
    ret = of_property_read_string_index(((((*((*(plat_priv)).plat_dev)).dev).of_node) as *const device_node), ((b"bdf-names\0".as_ptr()) as *const u8), (0 as i32), (((&raw mut (tmp_str))) as *mut *const u8));
    if ((((ret) == ((0 as i32)))) && (!(tmp_str).is_null())) {
        bdf_len = strnlen(tmp_str, (((41 as i32)) as u64));
        if ((((bdf_len) == ((0 as u64)))) || (((bdf_len) >= ((((40 as i32)) as u64))))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_bdf_filename_from_dt\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"BDF filename too long (%zu bytes), truncated to %zu\n\0".as_ptr()) as *mut u8), bdf_len, (39 as u64));
            return ((22 as i32)).wrapping_neg();
        }
        sized_strscpy((((&raw mut (*(plat_priv)).bdfname_dt)) as *mut u8), tmp_str, (40 as u64));
    }
    return ret;
}

// source line 8067
unsafe extern "C" fn cnss_get_napi_ipi_redirect_info(mut plat_priv: *mut cnss_plat_data) {
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    if (((!(!(plat_priv).is_null()))) || ((!(!((*(plat_priv)).plat_dev).is_null())))) {
        return;
    }
    dev = (((&raw mut (*((*(plat_priv)).plat_dev)).dev)) as *mut device);
    (*(plat_priv)).napi_ipi_redirect_enable = of_property_read_bool((((*(dev)).of_node) as *const device_node), ((b"qcom,napi-ipi-redirect-enable\0".as_ptr()) as *const u8));
}

// source line 8081
unsafe extern "C" fn cnss_probe(mut plat_dev: *mut platform_device) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    let mut of_id: *const of_device_id = (core::ptr::null_mut::<core::ffi::c_void>() as *const of_device_id);
    let mut device_id: *const platform_device_id = (core::ptr::null_mut::<core::ffi::c_void>() as *const platform_device_id);
    let mut bt_en_gpio: i32 = 0 as i32;
    static mut prealloc_initialized: bool = false;
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_out: {
        '__lbl_reset_plat_dev: {
            '__lbl_out_unset_drvdata: {
                '__lbl_deinit_event_work: {
                    '__lbl_remove_sysfs: {
                        '__lbl_free_res: {
                            '__lbl_unreg_esoc: {
                                '__lbl_unreg_bus_scale: {
                                    '__lbl_deinit_dms: {
                                        '__lbl_destroy_debugfs: {
                                            '__lbl_deinit_misc: {
                                                ret = (0 as i32);
                                                of_id = of_match_device((((&raw const (cnss_of_match_table))) as *const of_device_id), (((((&raw mut (*(plat_dev)).dev)) as *mut device)) as *const device));
                                                if (((!(!(of_id).is_null()))) || ((!(!((*(of_id)).data).is_null())))) {
                                                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_probe\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to find of match device!\n\0".as_ptr()) as *mut u8));
                                                    ret = ((19 as i32)).wrapping_neg();
                                                    break '__lbl_out;
                                                }
                                                device_id = (((*(of_id)).data) as *const platform_device_id);
                                                if (((*(device_id)).driver_data) == ((((65535 as i32)) as u64))) {
                                                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_probe\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"cnss direct link device probed!\n\0".as_ptr()) as *mut u8));
                                                    return (0 as i32);
                                                } else {
                                                    if (((*(device_id)).driver_data) == ((((65534 as i32)) as u64))) {
                                                        return cnss_vendor_wonder_dev_probe(plat_dev);
                                                    }
                                                }
                                                if !(cnss_get_plat_priv(plat_dev)).is_null() {
                                                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_probe\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Driver is already initialized!\n\0".as_ptr()) as *mut u8));
                                                    ret = ((17 as i32)).wrapping_neg();
                                                    break '__lbl_out;
                                                }
                                                ret = cnss_plat_env_available();
                                                if (ret) != 0 {
                                                    break '__lbl_out;
                                                }
                                                plat_priv = ((devm_kzalloc((((&raw mut (*(plat_dev)).dev)) as *mut device), (7920u64), (3264 as u32))) as *mut cnss_plat_data);
                                                if (!(!(plat_priv).is_null())) {
                                                    ret = ((12 as i32)).wrapping_neg();
                                                    break '__lbl_out;
                                                }
                                                ((*(plat_priv)).sol_gpio).dev_sol_gpio = ((22 as i32)).wrapping_neg();
                                                ((*(plat_priv)).sol_gpio).host_sol_gpio = ((22 as i32)).wrapping_neg();
                                                (*(plat_priv)).direct_cx_host_sol_gpio = ((22 as i32)).wrapping_neg();
                                                (*(plat_priv)).plat_dev = plat_dev;
                                                (*(plat_priv)).dev_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
                                                (*(plat_priv)).device_id = (*(device_id)).driver_data;
                                                (*(plat_priv)).dt_type = cnss_dt_type(plat_priv);
                                                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_probe\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Device id: 0x%lx\n\0".as_ptr()) as *mut u8), (*(plat_priv)).device_id);
                                                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_probe\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Probing platform driver from dt type: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).dt_type);
                                                cnss_get_cx_mode_from_dt(plat_priv);
                                                cnss_xdump_init(plat_priv);
                                                (*(plat_priv)).use_fw_path_with_prefix = ((cnss_use_fw_path_with_prefix(plat_priv)) as u8);
                                                ret = cnss_get_dev_cfg_node(plat_priv);
                                                if (ret) != 0 {
                                                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_probe\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to get device cfg node, err = %d\n\0".as_ptr()) as *mut u8), ret);
                                                    break '__lbl_reset_plat_dev;
                                                }
                                                if (!(prealloc_initialized)) {
                                                    cnss_initialize_mem_pool((*(plat_priv)).device_id);
                                                    prealloc_initialized = ((1 as i32)) != 0;
                                                }
                                                ret = cnss_get_pld_bus_ops_name(plat_priv);
                                                if (ret) != 0 {
                                                    cnss_debug_ipc_log_print(cnss_ipc_log_long_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_probe\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Failed to find bus ops name, err = %d\n\0".as_ptr()) as *mut u8), ret);
                                                }
                                                ret = cnss_get_rc_num(plat_priv);
                                                if (ret) != 0 {
                                                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_probe\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to find PCIe RC number, err = %d\n\0".as_ptr()) as *mut u8), ret);
                                                }
                                                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_probe\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"rc_num=%d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).rc_num);
                                                (*(plat_priv)).bus_type = cnss_get_bus_type(plat_priv);
                                                (*(plat_priv)).use_nv_mac = ((cnss_use_nv_mac(plat_priv)) as u8);
                                                cnss_get_rc_pm_control_info(plat_priv);
                                                cnss_set_plat_priv(plat_dev, plat_priv);
                                                cnss_set_device_name(plat_priv);
                                                platform_set_drvdata(plat_dev, ((plat_priv) as *mut core::ffi::c_void));
                                                INIT_LIST_HEAD((((&raw mut (*(plat_priv)).vreg_list)) as *mut list_head));
                                                INIT_LIST_HEAD((((&raw mut (*(plat_priv)).clk_list)) as *mut list_head));
                                                cnss_init_control_params(plat_priv);
                                                ret = cnss_event_work_init(plat_priv);
                                                if (ret) != 0 {
                                                    break '__lbl_out_unset_drvdata;
                                                }
                                                ret = cnss_create_sysfs(plat_priv);
                                                if (ret) != 0 {
                                                    break '__lbl_deinit_event_work;
                                                }
                                                cnss_power_ctrl_mode_init(plat_priv);
                                                cnss_enable_direct_cx_pmic_pbs(plat_priv);
                                                cnss_get_nvmem_cells(plat_priv);
                                                cnss_get_pm_domain_info(plat_priv);
                                                cnss_power_misc_params_init(plat_priv);
                                                cnss_get_tcs_info(plat_priv);
                                                cnss_get_cpr_info(plat_priv);
                                                ret = cnss_get_wlan_tsf_gpio_info(plat_priv);
                                                if (!((ret) != 0)) {
                                                    cnss_get_tsf_ts_info(plat_priv);
                                                }
                                                cnss_aop_interface_init(plat_priv);
                                                cnss_get_cpumask_for_wlan_txrx_intr(plat_priv);
                                                cnss_get_napi_ipi_redirect_info(plat_priv);
                                                cnss_pm_notifier_init(plat_priv);
                                                ret = cnss_get_resources(plat_priv);
                                                if (ret) != 0 {
                                                    break '__lbl_remove_sysfs;
                                                }
                                                if ((!(plat_priv).is_null()) && ((((((*(plat_priv)).device_id) == ((((4366 as i32)) as u64)))) || ((((*(plat_priv)).device_id) == ((((4369 as i32)) as u64))))))) {
                                                    bt_en_gpio = ((*(plat_priv)).pinctrl_info).bt_en_gpio;
                                                    if ((bt_en_gpio) > ((0 as i32))) {
                                                        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_probe\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Disabling BT_EN\0".as_ptr()) as *mut u8));
                                                        gpio_direction_output(((bt_en_gpio) as u32), (0 as i32));
                                                    }
                                                }
                                                ret = cnss_register_esoc(plat_priv);
                                                if (ret) != 0 {
                                                    break '__lbl_free_res;
                                                }
                                                ret = cnss_register_bus_scale(plat_priv);
                                                if (ret) != 0 {
                                                    break '__lbl_unreg_esoc;
                                                }
                                                ret = cnss_dms_init(plat_priv);
                                                if (ret) != 0 {
                                                    break '__lbl_unreg_bus_scale;
                                                }
                                                ret = cnss_debugfs_create(plat_priv);
                                                if (ret) != 0 {
                                                    break '__lbl_deinit_dms;
                                                }
                                                ret = cnss_misc_init(plat_priv);
                                                if (ret) != 0 {
                                                    break '__lbl_destroy_debugfs;
                                                }
                                                ret = cnss_wlan_hw_disable_check(plat_priv);
                                                if (ret) != 0 {
                                                    break '__lbl_deinit_misc;
                                                }
                                                if (((*(plat_priv)).device_id) == ((((4369 as i32)) as u64))) {
                                                    ret = cnss_cx_voltage_corners_init(plat_priv);
                                                    if (ret) != 0 {
                                                        break '__lbl_deinit_misc;
                                                    }
                                                }
                                                if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((24 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((24 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                                                    ret = cnss_wlan_device_init(plat_priv);
                                                    if (ret) != 0 {
                                                        break '__lbl_deinit_misc;
                                                    }
                                                } else {
                                                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_probe\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"WLAN HW Disabled. Defer PCI enumeration\n\0".as_ptr()) as *mut u8));
                                                }
                                                cnss_register_coex_service(plat_priv);
                                                cnss_register_ims_service(plat_priv);
                                                {
                                                    __mutex_init((((&raw mut (*(plat_priv)).tcdev_lock)) as *mut mutex), ((b"&plat_priv->tcdev_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                                                }
                                                INIT_LIST_HEAD((((&raw mut (*(plat_priv)).cnss_tcdev_list)) as *mut list_head));
                                                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_probe\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Platform driver probed successfully.\n\0".as_ptr()) as *mut u8));
                                                return (0 as i32);
                                            } // label: deinit_misc
                                            cnss_misc_deinit(plat_priv);
                                        } // label: destroy_debugfs
                                        cnss_debugfs_destroy(plat_priv);
                                    } // label: deinit_dms
                                    cnss_cancel_dms_work(plat_priv);
                                    cnss_dms_deinit(plat_priv);
                                } // label: unreg_bus_scale
                                cnss_unregister_bus_scale(plat_priv);
                            } // label: unreg_esoc
                            cnss_unregister_esoc(plat_priv);
                        } // label: free_res
                        cnss_put_resources(plat_priv);
                    } // label: remove_sysfs
                    cnss_remove_sysfs(plat_priv);
                    cnss_pm_notifier_deinit(plat_priv);
                    cnss_aop_interface_deinit(plat_priv);
                } // label: deinit_event_work
                cnss_event_work_deinit(plat_priv);
            } // label: out_unset_drvdata
            platform_set_drvdata(plat_dev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        } // label: reset_plat_dev
        cnss_clear_plat_priv(plat_priv);
    } // label: out
    return ret;
    0 as i32
}

// source line 8293
unsafe extern "C" fn cnss_remove(mut plat_dev: *mut platform_device) {
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    let mut of_id: *const of_device_id = (core::ptr::null_mut::<core::ffi::c_void>() as *const of_device_id);
    let mut device_id: *const platform_device_id = (core::ptr::null_mut::<core::ffi::c_void>() as *const platform_device_id);
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        plat_priv = ((platform_get_drvdata(((plat_dev) as *const platform_device))) as *mut cnss_plat_data);
        ret = (0 as i32);
        if (!(!(plat_priv).is_null())) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_remove\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"plat priv is null\n\0".as_ptr()) as *mut u8));
            break '__lbl_out;
        }
        of_id = of_match_device((((&raw const (cnss_of_match_table))) as *const of_device_id), (((((&raw mut (*(plat_dev)).dev)) as *mut device)) as *const device));
        if (((!(!(of_id).is_null()))) || ((!(!((*(of_id)).data).is_null())))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_remove\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"cnss remove failed to find of match device!\n\0".as_ptr()) as *mut u8));
            ret = ((19 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        device_id = (((*(of_id)).data) as *const platform_device_id);
        if (((*(device_id)).driver_data) == ((((65535 as i32)) as u64))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_remove\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"cnss direct link device removed!\n\0".as_ptr()) as *mut u8));
            break '__lbl_out;
        } else {
            if (((*(device_id)).driver_data) == ((((65534 as i32)) as u64))) {
                cnss_vendor_wonder_dev_remove();
                break '__lbl_out;
            }
        }
        (*(plat_priv)).audio_iommu_domain = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iommu_domain);
        cnss_genl_exit();
        cnss_pm_notifier_deinit(plat_priv);
        cnss_unregister_ims_service(plat_priv);
        cnss_unregister_coex_service(plat_priv);
        cnss_bus_deinit(plat_priv);
        cnss_misc_deinit(plat_priv);
        cnss_debugfs_destroy(plat_priv);
        cnss_cancel_dms_work(plat_priv);
        cnss_dms_deinit(plat_priv);
        cnss_qmi_deinit(plat_priv);
        cnss_event_work_deinit(plat_priv);
        cnss_remove_sysfs(plat_priv);
        cnss_unregister_bus_scale(plat_priv);
        cnss_unregister_esoc(plat_priv);
        cnss_put_resources(plat_priv);
        cnss_aop_interface_deinit(plat_priv);
        cnss_host_param_deinit(plat_priv);
        cnss_deinitialize_mem_pool();
        platform_set_drvdata(plat_dev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        cnss_clear_plat_priv(plat_priv);
    } // label: out
    return;
}

// source line 8358
unsafe extern "C" fn cnss_shutdown(mut plat_dev: *mut platform_device) {
    let mut plat_priv: *mut cnss_plat_data = ((platform_get_drvdata(((plat_dev) as *const platform_device))) as *mut cnss_plat_data);
    let mut of_id: *const of_device_id = (core::ptr::null_mut::<core::ffi::c_void>() as *const of_device_id);
    let mut device_id: *const platform_device_id = (core::ptr::null_mut::<core::ffi::c_void>() as *const platform_device_id);
    if (!(!(plat_priv).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_shutdown\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"plat priv is null\n\0".as_ptr()) as *mut u8));
        return;
    }
    of_id = of_match_device((((&raw const (cnss_of_match_table))) as *const of_device_id), (((((&raw mut (*(plat_dev)).dev)) as *mut device)) as *const device));
    if (((!(!(of_id).is_null()))) || ((!(!((*(of_id)).data).is_null())))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_shutdown\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"cnss shutdown failed to find of match device!\n\0".as_ptr()) as *mut u8));
        return;
    }
    device_id = (((*(of_id)).data) as *const platform_device_id);
    if (((*(device_id)).driver_data) == ((((65534 as i32)) as u64))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_shutdown\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"wlan vendor wonder device shutdown!\n\0".as_ptr()) as *mut u8));
        return;
    }
    if (((*(plat_priv)).pwr_ctrl_mode) == ((((1 as i32)) as u32))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_shutdown\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"wlan cnss do shutdown\n\0".as_ptr()) as *mut u8));
        cnss_power_off_device(plat_priv);
    }
}

// source line 8401
unsafe extern "C" fn cnss_check_compatible_node() -> bool {
    let mut dn: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    {
        dn = of_find_matching_node((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node), (((&raw const (cnss_of_match_table))) as *const of_device_id));
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut device_node = of_find_matching_node(dn, (((&raw const (cnss_of_match_table))) as *const of_device_id)); dn = __v; __v }; }
            if !(!(dn).is_null()) { break '__kf_loop_1; }
            if of_device_is_available(((dn) as *const device_node)) {
                cnss_allow_driver_loading = ((1 as i32)) != 0;
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 8423
unsafe extern "C" fn cnss_is_valid_dt_node_found() -> bool {
    let mut dn: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    {
        dn = of_find_matching_node((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node), (((&raw const (cnss_of_match_table))) as *const of_device_id));
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut device_node = of_find_matching_node(dn, (((&raw const (cnss_of_match_table))) as *const of_device_id)); dn = __v; __v }; }
            if !(!(dn).is_null()) { break '__kf_loop_1; }
            if of_device_is_available(((dn) as *const device_node)) {
                break '__kf_loop_1;
            }
        }
    }
    if !(dn).is_null() {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 8438
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn cnss_initialize() -> i32 {
    let mut ret: i32 = (0 as i32);
    if (!(cnss_is_valid_dt_node_found())) {
        return ((19 as i32)).wrapping_neg();
    }
    if (!(cnss_check_compatible_node())) {
        return ret;
    }
    cnss_debug_init();
    ret = __platform_driver_register((((&raw mut (cnss_platform_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"cnss2\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        cnss_debug_deinit();
    }
    ret = cnss_genl_init();
    if ((ret) < ((0 as i32))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_initialize\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"CNSS genl init failed %d\n\0".as_ptr()) as *mut u8), ret);
    }
    cnss_init_plat_env_count();
    return ret;
}

// source line 8461
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn cnss_exit() {
    cnss_genl_exit();
    platform_driver_unregister((((&raw mut (cnss_platform_driver))) as *mut platform_driver));
    cnss_debug_deinit();
}

