// ===========================================================================
// LAYER 1: Module Core Logic — main
// Source: qcom/opensource/wlan/platform/icnss2/main.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_icnss2_t0_init_completion"]
    fn init_completion(x: *mut completion);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut qmi_timeout: u64 = (((3000 as i32)) as u64);
    pub static __param_str_qmi_timeout: [u8; 12] = [113u8, 109u8, 105u8, 95u8, 116u8, 105u8, 109u8, 101u8, 111u8, 117u8, 116u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_qmi_timeout: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_qmi_timeout))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_ops_ulong))) as *const kernel_param_ops);
__init.perm = (((384 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arg = (((((&raw mut (qmi_timeout))) as *mut u64)) as *mut core::ffi::c_void);
__init } };
    pub static mut penv: *mut icnss_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_priv);
    pub static mut wpss_loader: work_struct = unsafe { core::mem::zeroed() };
    pub static mut wpss_ssr_work: work_struct = unsafe { core::mem::zeroed() };
    #[unsafe(no_mangle)]
    pub static mut dynamic_feature_mask: u64 = (((1 as i32)) as u64);
    pub static mut rd_minor_id: ida = unsafe { { let mut __init: ida = core::mem::zeroed();
__init.xa.xa_lock.rlock.raw_lock.val.counter = (0 as i32);
__init.xa.xa_flags = (16777221 as u32);
__init.xa.xa_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init } };
    pub static mut print_optimize: icnss_print_optimize = unsafe { core::mem::zeroed() };
    pub static mut icnss_pdr_cause: [*const u8; 4] = unsafe { { let mut __init: [*const u8; 4] = core::mem::zeroed();
__init[0] = ((b"FW crash\0".as_ptr()) as *const u8);
__init[1] = ((b"Root PD crashed\0".as_ptr()) as *const u8);
__init[2] = ((b"Root PD shutdown\0".as_ptr()) as *const u8);
__init[3] = ((b"Host error\0".as_ptr()) as *const u8);
__init } };
    pub static mut icnss_sysfs_attribute: kobj_attribute = unsafe { { let mut __init: kobj_attribute = core::mem::zeroed();
__init.attr.name = ((b"shutdown\0".as_ptr()) as *const u8);
__init.attr.mode = (((432 as i32)) as u16);
__init.show = (Option::<unsafe extern "C" fn(*mut kobject, *mut kobj_attribute, *mut u8) -> i64>::None);
__init.store = Some(icnss_sysfs_store);
__init } };
    pub static mut icnss_smp2p_str: [*const u8; 3] = unsafe { { let mut __init: [*const u8; 3] = core::mem::zeroed();
__init[0] = ((b"wlan-smp2p-out\0".as_ptr()) as *const u8);
__init[1] = ((b"wlan-soc-wake-smp2p-out\0".as_ptr()) as *const u8);
__init[2] = ((b"wlan-ep-powersave-smp2p-out\0".as_ptr()) as *const u8);
__init } };
    pub static mut icnss_cooling_ops: thermal_cooling_device_ops = unsafe { { let mut __init: thermal_cooling_device_ops = core::mem::zeroed();
__init.get_max_state = Some(icnss_tcdev_get_max_state);
__init.get_cur_state = Some(icnss_tcdev_get_cur_state);
__init.set_cur_state = Some(icnss_tcdev_set_cur_state);
__init } };
    pub static mut __kforge_cl_0: [icnss_msi_user; 2] = unsafe { { let mut __init: [icnss_msi_user; 2] = core::mem::zeroed();
__init[0].name = ((b"CE\0".as_ptr()) as *mut u8);
__init[0].num_vectors = (10 as i32);
__init[0].base_vector = (0 as u32);
__init[1].name = ((b"DP\0".as_ptr()) as *mut u8);
__init[1].num_vectors = (18 as i32);
__init[1].base_vector = (((10 as i32)) as u32);
__init } };
    pub static mut msi_config_wcn6750: icnss_msi_config = unsafe { { let mut __init: icnss_msi_config = core::mem::zeroed();
__init.total_vectors = (28 as i32);
__init.total_users = (2 as i32);
__init.users = (((&raw mut (__kforge_cl_0))) as *mut icnss_msi_user);
__init } };
    pub static mut __kforge_cl_1: [icnss_msi_user; 2] = unsafe { { let mut __init: [icnss_msi_user; 2] = core::mem::zeroed();
__init[0].name = ((b"CE\0".as_ptr()) as *mut u8);
__init[0].num_vectors = (10 as i32);
__init[0].base_vector = (0 as u32);
__init[1].name = ((b"DP\0".as_ptr()) as *mut u8);
__init[1].num_vectors = (18 as i32);
__init[1].base_vector = (((10 as i32)) as u32);
__init } };
    pub static mut msi_config_wcn7750: icnss_msi_config = unsafe { { let mut __init: icnss_msi_config = core::mem::zeroed();
__init.total_vectors = (28 as i32);
__init.total_users = (2 as i32);
__init.users = (((&raw mut (__kforge_cl_1))) as *mut icnss_msi_user);
__init } };
    pub static mut __kforge_cl_2: [icnss_msi_user; 2] = unsafe { { let mut __init: [icnss_msi_user; 2] = core::mem::zeroed();
__init[0].name = ((b"CE\0".as_ptr()) as *mut u8);
__init[0].num_vectors = (10 as i32);
__init[0].base_vector = (0 as u32);
__init[1].name = ((b"DP\0".as_ptr()) as *mut u8);
__init[1].num_vectors = (18 as i32);
__init[1].base_vector = (((10 as i32)) as u32);
__init } };
    pub static mut msi_config_wcn8750: icnss_msi_config = unsafe { { let mut __init: icnss_msi_config = core::mem::zeroed();
__init.total_vectors = (28 as i32);
__init.total_users = (2 as i32);
__init.users = (((&raw mut (__kforge_cl_2))) as *mut icnss_msi_user);
__init } };
    pub static mut __kforge_cl_3: [icnss_msi_user; 2] = unsafe { { let mut __init: [icnss_msi_user; 2] = core::mem::zeroed();
__init[0].name = ((b"CE\0".as_ptr()) as *mut u8);
__init[0].num_vectors = (12 as i32);
__init[0].base_vector = (0 as u32);
__init[1].name = ((b"DP\0".as_ptr()) as *mut u8);
__init[1].num_vectors = (2 as i32);
__init[1].base_vector = (((12 as i32)) as u32);
__init } };
    pub static mut msi_config_wcn6450: icnss_msi_config = unsafe { { let mut __init: icnss_msi_config = core::mem::zeroed();
__init.total_vectors = (14 as i32);
__init.total_users = (2 as i32);
__init.users = (((&raw mut (__kforge_cl_3))) as *mut icnss_msi_user);
__init } };
    pub static mut dev_attr_qdss_tr_start: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"qdss_tr_start\0".as_ptr()) as *const u8);
__init.attr.mode = (((128 as i32)) as u16);
__init.show = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *mut u8) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init.store = Some(qdss_tr_start_store);
__init } };
    pub static mut dev_attr_qdss_tr_stop: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"qdss_tr_stop\0".as_ptr()) as *const u8);
__init.attr.mode = (((128 as i32)) as u16);
__init.show = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *mut u8) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init.store = Some(qdss_tr_stop_store);
__init } };
    pub static mut dev_attr_qdss_conf_download: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"qdss_conf_download\0".as_ptr()) as *const u8);
__init.attr.mode = (((128 as i32)) as u16);
__init.show = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *mut u8) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init.store = Some(qdss_conf_download_store);
__init } };
    pub static mut dev_attr_hw_trc_override: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"hw_trc_override\0".as_ptr()) as *const u8);
__init.attr.mode = (((128 as i32)) as u16);
__init.show = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *mut u8) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init.store = Some(hw_trc_override_store);
__init } };
    pub static mut dev_attr_wpss_boot: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"wpss_boot\0".as_ptr()) as *const u8);
__init.attr.mode = (((128 as i32)) as u16);
__init.show = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *mut u8) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init.store = Some(wpss_boot_store);
__init } };
    pub static mut dev_attr_wlan_en_delay: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"wlan_en_delay\0".as_ptr()) as *const u8);
__init.attr.mode = (((128 as i32)) as u16);
__init.show = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *mut u8) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init.store = Some(wlan_en_delay_store);
__init } };
    pub static mut dev_attr_wcn_name: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"wcn_name\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(wcn_name_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut icnss_attrs: [*mut attribute; 8] = unsafe { { let mut __init: [*mut attribute; 8] = core::mem::zeroed();
__init[0] = (((&raw mut (dev_attr_qdss_tr_start).attr)) as *mut attribute);
__init[1] = (((&raw mut (dev_attr_qdss_tr_stop).attr)) as *mut attribute);
__init[2] = (((&raw mut (dev_attr_qdss_conf_download).attr)) as *mut attribute);
__init[3] = (((&raw mut (dev_attr_hw_trc_override).attr)) as *mut attribute);
__init[4] = (((&raw mut (dev_attr_wpss_boot).attr)) as *mut attribute);
__init[5] = (((&raw mut (dev_attr_wlan_en_delay).attr)) as *mut attribute);
__init[6] = (((&raw mut (dev_attr_wcn_name).attr)) as *mut attribute);
__init[7] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut attribute);
__init } };
    pub static mut icnss_attr_group: attribute_group = unsafe { { let mut __init: attribute_group = core::mem::zeroed();
__init.attrs = (((&raw mut (icnss_attrs))) as *mut *mut attribute);
__init } };
    pub static icnss_platform_id_table: [platform_device_id; 6] = unsafe { { let mut __init: [platform_device_id; 6] = core::mem::zeroed();
__init[0].name[0] = 119u8;
__init[0].name[1] = 99u8;
__init[0].name[2] = 110u8;
__init[0].name[3] = 54u8;
__init[0].name[4] = 55u8;
__init[0].name[5] = 53u8;
__init[0].name[6] = 48u8;
__init[0].driver_data = (((26448 as i32)) as u64);
__init[1].name[0] = 97u8;
__init[1].name[1] = 100u8;
__init[1].name[2] = 114u8;
__init[1].name[3] = 97u8;
__init[1].name[4] = 115u8;
__init[1].name[5] = 116u8;
__init[1].name[6] = 101u8;
__init[1].name[7] = 97u8;
__init[1].driver_data = (((43981 as i32)) as u64);
__init[2].name[0] = 119u8;
__init[2].name[1] = 99u8;
__init[2].name[2] = 110u8;
__init[2].name[3] = 54u8;
__init[2].name[4] = 52u8;
__init[2].name[5] = 53u8;
__init[2].name[6] = 48u8;
__init[2].driver_data = (((25680 as i32)) as u64);
__init[3].name[0] = 119u8;
__init[3].name[1] = 99u8;
__init[3].name[2] = 110u8;
__init[3].name[3] = 55u8;
__init[3].name[4] = 55u8;
__init[3].name[5] = 53u8;
__init[3].name[6] = 48u8;
__init[3].driver_data = (((30544 as i32)) as u64);
__init[4].name[0] = 119u8;
__init[4].name[1] = 99u8;
__init[4].name[2] = 110u8;
__init[4].name[3] = 56u8;
__init[4].name[4] = 55u8;
__init[4].name[5] = 53u8;
__init[4].name[6] = 48u8;
__init[4].driver_data = (((34640 as i32)) as u64);
__init } };
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static icnss_dt_match: [of_device_id; 6] = unsafe { { let mut __init: [of_device_id; 6] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 119u8;
__init[0].compatible[6] = 99u8;
__init[0].compatible[7] = 110u8;
__init[0].compatible[8] = 54u8;
__init[0].compatible[9] = 55u8;
__init[0].compatible[10] = 53u8;
__init[0].compatible[11] = 48u8;
__init[0].data = (((((((((((&raw const (icnss_platform_id_table))) as *const platform_device_id)).wrapping_offset(((0 as i32)) as isize))) as *const platform_device_id)) as *mut core::ffi::c_void)) as *const core::ffi::c_void);
__init[1].compatible[0] = 113u8;
__init[1].compatible[1] = 99u8;
__init[1].compatible[2] = 111u8;
__init[1].compatible[3] = 109u8;
__init[1].compatible[4] = 44u8;
__init[1].compatible[5] = 105u8;
__init[1].compatible[6] = 99u8;
__init[1].compatible[7] = 110u8;
__init[1].compatible[8] = 115u8;
__init[1].compatible[9] = 115u8;
__init[1].data = (((((((((((&raw const (icnss_platform_id_table))) as *const platform_device_id)).wrapping_offset(((1 as i32)) as isize))) as *const platform_device_id)) as *mut core::ffi::c_void)) as *const core::ffi::c_void);
__init[2].compatible[0] = 113u8;
__init[2].compatible[1] = 99u8;
__init[2].compatible[2] = 111u8;
__init[2].compatible[3] = 109u8;
__init[2].compatible[4] = 44u8;
__init[2].compatible[5] = 119u8;
__init[2].compatible[6] = 99u8;
__init[2].compatible[7] = 110u8;
__init[2].compatible[8] = 54u8;
__init[2].compatible[9] = 52u8;
__init[2].compatible[10] = 53u8;
__init[2].compatible[11] = 48u8;
__init[2].data = (((((((((((&raw const (icnss_platform_id_table))) as *const platform_device_id)).wrapping_offset(((2 as i32)) as isize))) as *const platform_device_id)) as *mut core::ffi::c_void)) as *const core::ffi::c_void);
__init[3].compatible[0] = 113u8;
__init[3].compatible[1] = 99u8;
__init[3].compatible[2] = 111u8;
__init[3].compatible[3] = 109u8;
__init[3].compatible[4] = 44u8;
__init[3].compatible[5] = 119u8;
__init[3].compatible[6] = 99u8;
__init[3].compatible[7] = 110u8;
__init[3].compatible[8] = 55u8;
__init[3].compatible[9] = 55u8;
__init[3].compatible[10] = 53u8;
__init[3].compatible[11] = 48u8;
__init[3].data = (((((((((((&raw const (icnss_platform_id_table))) as *const platform_device_id)).wrapping_offset(((3 as i32)) as isize))) as *const platform_device_id)) as *mut core::ffi::c_void)) as *const core::ffi::c_void);
__init[4].compatible[0] = 113u8;
__init[4].compatible[1] = 99u8;
__init[4].compatible[2] = 111u8;
__init[4].compatible[3] = 109u8;
__init[4].compatible[4] = 44u8;
__init[4].compatible[5] = 119u8;
__init[4].compatible[6] = 99u8;
__init[4].compatible[7] = 110u8;
__init[4].compatible[8] = 56u8;
__init[4].compatible[9] = 55u8;
__init[4].compatible[10] = 53u8;
__init[4].compatible[11] = 48u8;
__init[4].data = (((((((((((&raw const (icnss_platform_id_table))) as *const platform_device_id)).wrapping_offset(((4 as i32)) as isize))) as *const platform_device_id)) as *mut core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static icnss_direct_link_platform_id_table: [platform_device_id; 2] = unsafe { { let mut __init: [platform_device_id; 2] = core::mem::zeroed();
__init[0].name[0] = 100u8;
__init[0].name[1] = 105u8;
__init[0].name[2] = 114u8;
__init[0].name[3] = 101u8;
__init[0].name[4] = 99u8;
__init[0].name[5] = 116u8;
__init[0].name[6] = 45u8;
__init[0].name[7] = 108u8;
__init[0].name[8] = 105u8;
__init[0].name[9] = 110u8;
__init[0].name[10] = 107u8;
__init[0].driver_data = (((65535 as i32)) as u64);
__init } };
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static icnss_direct_link_dt_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 105u8;
__init[0].compatible[6] = 99u8;
__init[0].compatible[7] = 110u8;
__init[0].compatible[8] = 115u8;
__init[0].compatible[9] = 115u8;
__init[0].compatible[10] = 45u8;
__init[0].compatible[11] = 100u8;
__init[0].compatible[12] = 105u8;
__init[0].compatible[13] = 114u8;
__init[0].compatible[14] = 101u8;
__init[0].compatible[15] = 99u8;
__init[0].compatible[16] = 116u8;
__init[0].compatible[17] = 45u8;
__init[0].compatible[18] = 108u8;
__init[0].compatible[19] = 105u8;
__init[0].compatible[20] = 110u8;
__init[0].compatible[21] = 107u8;
__init[0].data = (((((((((((&raw const (icnss_direct_link_platform_id_table))) as *const platform_device_id)).wrapping_offset(((0 as i32)) as isize))) as *const platform_device_id)) as *mut core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static icnss_wonder_platform_id_table: [platform_device_id; 2] = unsafe { { let mut __init: [platform_device_id; 2] = core::mem::zeroed();
__init[0].name[0] = 118u8;
__init[0].name[1] = 101u8;
__init[0].name[2] = 110u8;
__init[0].name[3] = 100u8;
__init[0].name[4] = 111u8;
__init[0].name[5] = 114u8;
__init[0].name[6] = 45u8;
__init[0].name[7] = 119u8;
__init[0].name[8] = 108u8;
__init[0].name[9] = 97u8;
__init[0].name[10] = 110u8;
__init[0].name[11] = 45u8;
__init[0].name[12] = 119u8;
__init[0].name[13] = 111u8;
__init[0].name[14] = 110u8;
__init[0].name[15] = 100u8;
__init[0].name[16] = 101u8;
__init[0].name[17] = 114u8;
__init[0].driver_data = (((65534 as i32)) as u64);
__init } };
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static icnss_wonder_dt_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 105u8;
__init[0].compatible[6] = 99u8;
__init[0].compatible[7] = 110u8;
__init[0].compatible[8] = 115u8;
__init[0].compatible[9] = 115u8;
__init[0].compatible[10] = 45u8;
__init[0].compatible[11] = 118u8;
__init[0].compatible[12] = 101u8;
__init[0].compatible[13] = 110u8;
__init[0].compatible[14] = 100u8;
__init[0].compatible[15] = 111u8;
__init[0].compatible[16] = 114u8;
__init[0].compatible[17] = 45u8;
__init[0].compatible[18] = 119u8;
__init[0].compatible[19] = 108u8;
__init[0].compatible[20] = 97u8;
__init[0].compatible[21] = 110u8;
__init[0].compatible[22] = 45u8;
__init[0].compatible[23] = 119u8;
__init[0].compatible[24] = 111u8;
__init[0].compatible[25] = 110u8;
__init[0].compatible[26] = 100u8;
__init[0].compatible[27] = 101u8;
__init[0].compatible[28] = 114u8;
__init[0].data = (((((((((((&raw const (icnss_wonder_platform_id_table))) as *const platform_device_id)).wrapping_offset(((0 as i32)) as isize))) as *const platform_device_id)) as *mut core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut wonder_plat_dev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    pub static mut wonder_priv_data: *const core::ffi::c_void = (core::ptr::null::<core::ffi::c_void>() as *const core::ffi::c_void);
    pub static wonder_comp_ops: component_ops = unsafe { { let mut __init: component_ops = core::mem::zeroed();
__init.bind = Some(icnss_vendor_wonder_comp_bind);
__init.unbind = Some(icnss_vendor_wonder_comp_unbind);
__init } };
    pub static icnss_pm_ops: dev_pm_ops = unsafe { { let mut __init: dev_pm_ops = core::mem::zeroed();
__init.suspend = Some(icnss_pm_suspend);
__init.resume = Some(icnss_pm_resume);
__init.freeze = Some(icnss_pm_suspend);
__init.thaw = Some(icnss_pm_resume);
__init.poweroff = Some(icnss_pm_suspend);
__init.restore = Some(icnss_pm_resume);
__init.suspend_noirq = Some(icnss_pm_suspend_noirq);
__init.resume_noirq = Some(icnss_pm_resume_noirq);
__init.freeze_noirq = Some(icnss_pm_suspend_noirq);
__init.thaw_noirq = Some(icnss_pm_resume_noirq);
__init.poweroff_noirq = Some(icnss_pm_suspend_noirq);
__init.restore_noirq = Some(icnss_pm_resume_noirq);
__init.runtime_suspend = Some(icnss_pm_runtime_suspend);
__init.runtime_resume = Some(icnss_pm_runtime_resume);
__init.runtime_idle = Some(icnss_pm_runtime_idle);
__init } };
    pub static mut icnss_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(icnss_probe);
__init.remove = Some(icnss_remove);
__init.driver.name = ((b"icnss2\0".as_ptr()) as *const u8);
__init.driver.pm = (((&raw const (icnss_pm_ops))) as *const dev_pm_ops);
__init.driver.of_match_table = (((&raw const (icnss_dt_match))) as *const of_device_id);
__init } };
    pub static mut icnss_direct_link_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(icnss_direct_link_probe);
__init.remove = Some(icnss_direct_link_remove);
__init.driver.name = ((b"icnss2_direct_link\0".as_ptr()) as *const u8);
__init.driver.of_match_table = (((&raw const (icnss_direct_link_dt_match))) as *const of_device_id);
__init } };
    pub static mut icnss_wonder_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(icnss_wonder_probe);
__init.remove = Some(icnss_wonder_remove);
__init.driver.name = ((b"icnss2_vendor_wlan_wonder\0".as_ptr()) as *const u8);
__init.driver.of_match_table = (((&raw const (icnss_wonder_dt_match))) as *const of_device_id);
__init } };
}
use __globals::qmi_timeout;
use __globals::__param_str_qmi_timeout;
use __globals::__param_qmi_timeout;
use __globals::penv;
use __globals::wpss_loader;
use __globals::wpss_ssr_work;
pub use __globals::dynamic_feature_mask;
use __globals::rd_minor_id;
use __globals::print_optimize;
use __globals::icnss_pdr_cause;
use __globals::icnss_sysfs_attribute;
use __globals::icnss_smp2p_str;
use __globals::icnss_cooling_ops;
use __globals::__kforge_cl_0;
use __globals::msi_config_wcn6750;
use __globals::__kforge_cl_1;
use __globals::msi_config_wcn7750;
use __globals::__kforge_cl_2;
use __globals::msi_config_wcn8750;
use __globals::__kforge_cl_3;
use __globals::msi_config_wcn6450;
use __globals::dev_attr_qdss_tr_start;
use __globals::dev_attr_qdss_tr_stop;
use __globals::dev_attr_qdss_conf_download;
use __globals::dev_attr_hw_trc_override;
use __globals::dev_attr_wpss_boot;
use __globals::dev_attr_wlan_en_delay;
use __globals::dev_attr_wcn_name;
use __globals::icnss_attrs;
use __globals::icnss_attr_group;
use __globals::icnss_platform_id_table;
use __globals::icnss_dt_match;
use __globals::icnss_direct_link_platform_id_table;
use __globals::icnss_direct_link_dt_match;
use __globals::icnss_wonder_platform_id_table;
use __globals::icnss_wonder_dt_match;
use __globals::wonder_plat_dev;
use __globals::wonder_priv_data;
use __globals::wonder_comp_ops;
use __globals::icnss_pm_ops;
use __globals::icnss_driver;
use __globals::icnss_direct_link_driver;
use __globals::icnss_wonder_driver;

core::arch::global_asm!(".globl __mod_device_table__kmod_icnss2__of__icnss_dt_match\n.set __mod_device_table__kmod_icnss2__of__icnss_dt_match, icnss_dt_match\n.type __mod_device_table__kmod_icnss2__of__icnss_dt_match, %object\n.size __mod_device_table__kmod_icnss2__of__icnss_dt_match, 1200");
core::arch::global_asm!(".globl __mod_device_table__kmod_icnss2__of__icnss_direct_link_dt_match\n.set __mod_device_table__kmod_icnss2__of__icnss_direct_link_dt_match, icnss_direct_link_dt_match\n.type __mod_device_table__kmod_icnss2__of__icnss_direct_link_dt_match, %object\n.size __mod_device_table__kmod_icnss2__of__icnss_direct_link_dt_match, 400");
core::arch::global_asm!(".globl __mod_device_table__kmod_icnss2__of__icnss_wonder_dt_match\n.set __mod_device_table__kmod_icnss2__of__icnss_wonder_dt_match, icnss_wonder_dt_match\n.type __mod_device_table__kmod_icnss2__of__icnss_wonder_dt_match, %object\n.size __mod_device_table__kmod_icnss2__of__icnss_wonder_dt_match, 400");
core::arch::global_asm!(".globl init_module\n.set init_module, icnss_initialize");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, icnss_exit");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_get_fw_cap: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_get_fw_cap ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_is_fw_ready: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_is_fw_ready ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_request_bus_bandwidth: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_request_bus_bandwidth ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_block_shutdown: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_block_shutdown ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_is_fw_down: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_is_fw_down ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_get_device_config: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_get_device_config ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_is_rejuvenate: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_is_rejuvenate ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_is_pdr: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_is_pdr ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_is_low_power: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_is_low_power ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_thermal_cdev_register: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_thermal_cdev_register ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_thermal_cdev_unregister: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_thermal_cdev_unregister ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_get_curr_therm_cdev_state: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_get_curr_therm_cdev_state ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_qmi_send: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_qmi_send ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_register_driver_async_data_cb: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_register_driver_async_data_cb ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___icnss_register_driver: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __icnss_register_driver ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_unregister_driver: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_unregister_driver ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_get_user_msi_assignment: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_get_user_msi_assignment ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_get_msi_irq: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_get_msi_irq ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_get_msi_address: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_get_msi_address ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_ce_request_irq: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_ce_request_irq ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_ce_free_irq: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_ce_free_irq ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_enable_irq: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_enable_irq ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_disable_irq: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_disable_irq ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_get_soc_info: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_get_soc_info ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_get_mhi_state: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_get_mhi_state ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_set_fw_log_mode: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_set_fw_log_mode ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_force_wake_request: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_force_wake_request ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_force_wake_release: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_force_wake_release ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_is_device_awake: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_is_device_awake ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_is_pci_ep_awake: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_is_pci_ep_awake ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_athdiag_read: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_athdiag_read ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_athdiag_write: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_athdiag_write ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_wlan_enable: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_wlan_enable ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_wlan_disable: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_wlan_disable ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_is_qmi_disable: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_is_qmi_disable ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_get_ce_id: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_get_ce_id ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_get_irq: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_get_irq ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_get_audio_shared_iommu_group_cap: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_get_audio_shared_iommu_group_cap ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_get_direct_link_sid: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_get_direct_link_sid ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_get_fw_direct_link_cap: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_get_fw_direct_link_cap ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_audio_is_direct_link_supported: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_audio_is_direct_link_supported ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_smmu_get_domain: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_smmu_get_domain ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_get_wifi_kobj: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_get_wifi_kobj ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_audio_smmu_map: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_audio_smmu_map ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_audio_smmu_unmap: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_audio_smmu_unmap ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_get_fw_lpass_shared_mem: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_get_fw_lpass_shared_mem ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_smmu_map: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_smmu_map ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_smmu_unmap: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_smmu_unmap ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_socinfo_get_serial_number: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_socinfo_get_serial_number ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_trigger_recovery: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_trigger_recovery ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_idle_shutdown: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_idle_shutdown ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_idle_restart: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_idle_restart ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_exit_power_save: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_exit_power_save ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_set_bmps: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_set_bmps ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_prevent_l1: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_prevent_l1 ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_allow_l1: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_allow_l1 ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_get_iova_info: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_get_iova_info ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_get_cpumask_for_wlan_rx_interrupts: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_get_cpumask_for_wlan_rx_interrupts ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_get_cpumask_for_wlan_tx_comp_interrupts: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_get_cpumask_for_wlan_tx_comp_interrupts ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_set_vendor_wonder_priv_data: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_set_vendor_wonder_priv_data ; .previous");

// source line 158
unsafe extern "C" fn icnss_set_plat_priv(mut r#priv: *mut icnss_priv) {
    penv = r#priv;
}

// source line 163
unsafe extern "C" fn icnss_get_plat_priv() -> *mut icnss_priv {
    return penv;
}

// source line 168
#[inline(always)]
unsafe extern "C" fn icnss_wpss_unload(mut r#priv: *mut icnss_priv) {
    if (!(!(r#priv).is_null())) {
        return;
    }
    mutex_lock((((&raw mut (*(r#priv)).wpss_lock)) as *mut mutex));
    if !((*(r#priv)).rproc).is_null() {
        rproc_shutdown((*(r#priv)).rproc);
        rproc_put((*(r#priv)).rproc);
        (*(r#priv)).rproc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rproc);
    }
    mutex_unlock((((&raw mut (*(r#priv)).wpss_lock)) as *mut mutex));
}

// source line 182
unsafe extern "C" fn icnss_sysfs_store(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut r#priv: *mut icnss_priv = icnss_get_plat_priv();
    if (!(!(r#priv).is_null())) {
        return ((count) as i64);
    }
    {
        { {
}
_printk(((b"%sicnss2: Received shutdown indication\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8)) };
        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Received shutdown indication\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
    }
    atomic_set((((&raw mut (*(r#priv)).is_shutdown)) as *mut atomic_t), (1 as i32));
    if ((((((((((((((*(r#priv)).wpss_supported) as i32)) != 0) || (((((*(r#priv)).rproc_fw_download) as i32)) != 0))) && ((((*(r#priv)).device_id) == ((((43981 as i32)) as u64)))))) || ((((*(r#priv)).device_id) == ((((30544 as i32)) as u64)))))) || ((((*(r#priv)).device_id) == ((((25680 as i32)) as u64)))))) || ((((*(r#priv)).device_id) == ((((34640 as i32)) as u64))))) {
        icnss_wpss_unload(r#priv);
    }
    return ((count) as i64);
}

// source line 206
unsafe extern "C" fn icnss_pm_stay_awake(mut r#priv: *mut icnss_priv) {
    if ((atomic_inc_return((((&raw mut (*(r#priv)).pm_count)) as *mut atomic_t))) != ((1 as i32))) {
        return;
    }
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_long_context, ((b"icnss2: PM stay awake, state: 0x%lx, count: %d\n\0".as_ptr()) as *const u8), (*(r#priv)).state, atomic_read((((((&raw mut (*(r#priv)).pm_count)) as *mut atomic_t)) as *const atomic_t)));
    }
    pm_stay_awake((((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device));
    { let __lp = ((&raw mut ((*(r#priv)).stats).pm_stay_awake)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
}

// source line 219
unsafe extern "C" fn icnss_pm_relax(mut r#priv: *mut icnss_priv) {
    let mut r: i32 = atomic_dec_return((((&raw mut (*(r#priv)).pm_count)) as *mut atomic_t));
    { let mut __ret_warn_on: i32 = (((!((!(((r) < ((0 as i32)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_icnss2_main_1();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    if ((r) != ((0 as i32))) {
        return;
    }
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_long_context, ((b"icnss2: PM relax, state: 0x%lx, count: %d\n\0".as_ptr()) as *const u8), (*(r#priv)).state, atomic_read((((((&raw mut (*(r#priv)).pm_count)) as *mut atomic_t)) as *const atomic_t)));
    }
    pm_relax((((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device));
    { let __lp = ((&raw mut ((*(r#priv)).stats).pm_relax)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
}

// source line 242
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_get_fw_cap(mut dev: *mut device, mut fw_cap: u32) -> bool {
    let mut r#priv: *mut icnss_priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
    let mut is_supported: bool = ((0 as i32)) != 0;
    if (((!(!(r#priv).is_null()))) || ((!(((*(r#priv)).fw_caps) != 0)))) {
        return is_supported;
    }
    match ((fw_cap) as i128) {
        0 => '__kf_sw_1: {
            is_supported = (!((!(((((*(r#priv)).fw_caps) & ((16 as u64)))) != 0))));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            is_supported = (!((!(((((*(r#priv)).fw_caps) & ((128 as u64)))) != 0))));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"%sicnss2: Invalid FW Capability: 0x%x\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), fw_cap) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Invalid FW Capability: 0x%x\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), fw_cap);
            }
        },
    }
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"icnss2: FW Capability 0x%x is %s\n\0".as_ptr()) as *const u8), fw_cap, (if (((is_supported) as i32)) != 0 { ((b"supported\0".as_ptr()) as *mut u8) } else { ((b"not supported\0".as_ptr()) as *mut u8) }));
    }
    return is_supported;
}

// source line 270
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_driver_event_to_str(mut r#type: u32) -> *mut u8 {
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            return ((b"SERVER_ARRIVE\0".as_ptr()) as *mut u8);
        },
        1 => '__kf_sw_1: {
            return ((b"SERVER_EXIT\0".as_ptr()) as *mut u8);
        },
        2 => '__kf_sw_1: {
            return ((b"FW_READY\0".as_ptr()) as *mut u8);
        },
        3 => '__kf_sw_1: {
            return ((b"REGISTER_DRIVER\0".as_ptr()) as *mut u8);
        },
        4 => '__kf_sw_1: {
            return ((b"UNREGISTER_DRIVER\0".as_ptr()) as *mut u8);
        },
        5 => '__kf_sw_1: {
            return ((b"PD_SERVICE_DOWN\0".as_ptr()) as *mut u8);
        },
        6 => '__kf_sw_1: {
            return ((b"FW_EARLY_CRASH_IND\0".as_ptr()) as *mut u8);
        },
        7 => '__kf_sw_1: {
            return ((b"IDLE_SHUTDOWN\0".as_ptr()) as *mut u8);
        },
        8 => '__kf_sw_1: {
            return ((b"IDLE_RESTART\0".as_ptr()) as *mut u8);
        },
        9 => '__kf_sw_1: {
            return ((b"FW_INIT_DONE\0".as_ptr()) as *mut u8);
        },
        10 => '__kf_sw_1: {
            return ((b"QDSS_TRACE_REQ_MEM\0".as_ptr()) as *mut u8);
        },
        11 => '__kf_sw_1: {
            return ((b"QDSS_TRACE_SAVE\0".as_ptr()) as *mut u8);
        },
        12 => '__kf_sw_1: {
            return ((b"QDSS_TRACE_FREE\0".as_ptr()) as *mut u8);
        },
        13 => '__kf_sw_1: {
            return ((b"M3_DUMP_UPLOAD\0".as_ptr()) as *mut u8);
        },
        14 => '__kf_sw_1: {
            return ((b"IMS_WFC_CALL_IND\0".as_ptr()) as *mut u8);
        },
        15 => '__kf_sw_1: {
            return ((b"WLFW_TWC_CFG_IND\0".as_ptr()) as *mut u8);
        },
        16 => '__kf_sw_1: {
            return ((b"QDSS_TRACE_REQ_DATA\0".as_ptr()) as *mut u8);
        },
        17 => '__kf_sw_1: {
            return ((b"SUBSYS_RESTART_LEVEL\0".as_ptr()) as *mut u8);
        },
        18 => '__kf_sw_1: {
            return ((b"XO_TRIM_IND\0".as_ptr()) as *mut u8);
        },
        19 => '__kf_sw_1: {
            return ((b"EVENT_MAX\0".as_ptr()) as *mut u8);
        },
        _ => {}
    }
    return ((b"UNKNOWN\0".as_ptr()) as *mut u8);
}

// source line 318
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_soc_wake_event_to_str(mut r#type: u32) -> *mut u8 {
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            return ((b"SOC_WAKE_REQUEST\0".as_ptr()) as *mut u8);
        },
        1 => '__kf_sw_1: {
            return ((b"SOC_WAKE_RELEASE\0".as_ptr()) as *mut u8);
        },
        2 => '__kf_sw_1: {
            return ((b"SOC_EVENT_MAX\0".as_ptr()) as *mut u8);
        },
        _ => {}
    }
    return ((b"UNKNOWN\0".as_ptr()) as *mut u8);
}

// source line 332
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_driver_event_post(mut r#priv: *mut icnss_priv, mut r#type: u32, mut flags: u32, mut data: *mut core::ffi::c_void) -> i32 {
    let mut event: *mut icnss_driver_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_driver_event);
    let mut irq_flags: u64 = 0 as u64;
    let mut gfp: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut _flags: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        gfp = (((3264 as u32)) as i32);
        ret = (0 as i32);
        if (!(!(r#priv).is_null())) {
            return ((19 as i32)).wrapping_neg();
        }
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2: Posting event: %s(%d), %s, flags: 0x%x, state: 0x%lx\n\0".as_ptr()) as *const u8), icnss_driver_event_to_str(r#type), r#type, (((&raw mut (*(get_current())).comm)) as *mut u8), flags, (*(r#priv)).state);
        }
        if ((r#type) >= ((((19 as i32)) as u32))) {
            {
                { {
}
_printk(((b"%sicnss2: Invalid Event type: %d, can't post\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), r#type) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Invalid Event type: %d, can't post\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), r#type);
            }
            return ((22 as i32)).wrapping_neg();
        }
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
_res } }) as *mut icnss_driver_event);
        if ((event) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_driver_event))) {
            return ((12 as i32)).wrapping_neg();
        }
        icnss_pm_stay_awake(r#priv);
        (*(event)).r#type = r#type;
        (*(event)).data = data;
        init_completion((((&raw mut (*(event)).complete)) as *mut completion));
        (*(event)).ret = (2989 as i32);
        (*(event)).sync = (!((!((((((flags) as u64)) & ((1 as u64)))) != 0))));
        {
            {
                (1 as i32);
                irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(r#priv)).event_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        list_add_tail((((&raw mut (*(event)).list)) as *mut list_head), (((&raw mut (*(r#priv)).event_list)) as *mut list_head));
        spin_unlock_irqrestore((((&raw mut (*(r#priv)).event_lock)) as *mut spinlock), irq_flags);
        { let __lp = ((&raw mut ((*((((&raw mut ((*(r#priv)).stats).events)) as *mut __anon_rec_451d66722a8a)).wrapping_offset((r#type) as isize))).posted)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        queue_work((*(r#priv)).event_wq, (((&raw mut (*(r#priv)).event_work)) as *mut work_struct));
        if (!((((((flags) as u64)) & ((1 as u64)))) != 0)) {
            break '__lbl_out;
        }
        if (((((flags) as u64)) & ((2 as u64)))) != 0 {
            wait_for_completion((((&raw mut (*(event)).complete)) as *mut completion));
        } else {
            ret = wait_for_completion_interruptible((((&raw mut (*(event)).complete)) as *mut completion));
        }
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2: Completed event: %s(%d), state: 0x%lx, ret: %d/%d\n\0".as_ptr()) as *const u8), icnss_driver_event_to_str(r#type), r#type, (*(r#priv)).state, ret, (*(event)).ret);
        }
        {
            {
                (1 as i32);
                irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(r#priv)).event_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        if ((((ret) == (((512 as i32)).wrapping_neg()))) && ((((*(event)).ret) == ((2989 as i32))))) {
            (*(event)).sync = ((0 as i32)) != 0;
            spin_unlock_irqrestore((((&raw mut (*(r#priv)).event_lock)) as *mut spinlock), irq_flags);
            ret = ((4 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        spin_unlock_irqrestore((((&raw mut (*(r#priv)).event_lock)) as *mut spinlock), irq_flags);
        ret = (*(event)).ret;
        kfree(((event) as *const core::ffi::c_void));
    } // label: out
    icnss_pm_relax(r#priv);
    return ret;
    0 as i32
}

// source line 404
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_soc_wake_event_post(mut r#priv: *mut icnss_priv, mut r#type: u32, mut flags: u32, mut data: *mut core::ffi::c_void) -> i32 {
    let mut event: *mut icnss_soc_wake_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_soc_wake_event);
    let mut irq_flags: u64 = 0 as u64;
    let mut gfp: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut _flags: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        gfp = (((3264 as u32)) as i32);
        ret = (0 as i32);
        if (!(!(r#priv).is_null())) {
            return ((19 as i32)).wrapping_neg();
        }
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_soc_wake_context, ((b"icnss2: Posting event: %s(%d), %s, flags: 0x%x, state: 0x%lx\n\0".as_ptr()) as *const u8), icnss_soc_wake_event_to_str(r#type), r#type, (((&raw mut (*(get_current())).comm)) as *mut u8), flags, (*(r#priv)).state);
        }
        if ((r#type) >= ((((2 as i32)) as u32))) {
            {
                { {
}
_printk(((b"%sicnss2: Invalid Event type: %d, can't post\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), r#type) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Invalid Event type: %d, can't post\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), r#type);
            }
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
_res } }) as *mut icnss_soc_wake_event);
        if (!(!(event).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        icnss_pm_stay_awake(r#priv);
        (*(event)).r#type = r#type;
        (*(event)).data = data;
        init_completion((((&raw mut (*(event)).complete)) as *mut completion));
        (*(event)).ret = (2989 as i32);
        (*(event)).sync = (!((!((((((flags) as u64)) & ((1 as u64)))) != 0))));
        {
            {
                (1 as i32);
                irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(r#priv)).soc_wake_msg_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        list_add_tail((((&raw mut (*(event)).list)) as *mut list_head), (((&raw mut (*(r#priv)).soc_wake_msg_list)) as *mut list_head));
        spin_unlock_irqrestore((((&raw mut (*(r#priv)).soc_wake_msg_lock)) as *mut spinlock), irq_flags);
        { let __lp = ((&raw mut ((*((((&raw mut ((*(r#priv)).stats).soc_wake_events)) as *mut __anon_rec_29b4da7dcf86)).wrapping_offset((r#type) as isize))).posted)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        queue_work((*(r#priv)).soc_wake_wq, (((&raw mut (*(r#priv)).soc_wake_msg_work)) as *mut work_struct));
        if (!((((((flags) as u64)) & ((1 as u64)))) != 0)) {
            break '__lbl_out;
        }
        if (((((flags) as u64)) & ((2 as u64)))) != 0 {
            wait_for_completion((((&raw mut (*(event)).complete)) as *mut completion));
        } else {
            ret = wait_for_completion_interruptible((((&raw mut (*(event)).complete)) as *mut completion));
        }
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_soc_wake_context, ((b"icnss2: Completed event: %s(%d), state: 0x%lx, ret: %d/%d\n\0".as_ptr()) as *const u8), icnss_soc_wake_event_to_str(r#type), r#type, (*(r#priv)).state, ret, (*(event)).ret);
        }
        {
            {
                (1 as i32);
                irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(r#priv)).soc_wake_msg_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        if ((((ret) == (((512 as i32)).wrapping_neg()))) && ((((*(event)).ret) == ((2989 as i32))))) {
            (*(event)).sync = ((0 as i32)) != 0;
            spin_unlock_irqrestore((((&raw mut (*(r#priv)).soc_wake_msg_lock)) as *mut spinlock), irq_flags);
            ret = ((4 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        spin_unlock_irqrestore((((&raw mut (*(r#priv)).soc_wake_msg_lock)) as *mut spinlock), irq_flags);
        ret = (*(event)).ret;
        kfree(((event) as *const core::ffi::c_void));
    } // label: out
    icnss_pm_relax(r#priv);
    return ret;
    0 as i32
}

// source line 476
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_is_fw_ready() -> bool {
    if (!(!(penv).is_null())) {
        return ((0 as i32)) != 0;
    } else {
        return ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(penv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(penv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(penv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0;
    }
    false
}

// source line 495
unsafe extern "C" fn icnss_register_bus_scale(mut plat_priv: *mut icnss_priv) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut idx: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut cfg_arr_size: u32 = 0 as u32;
    let mut cfg_arr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut ddr: u32 = 0 as u32;
    let mut bus_bw_info: *mut icnss_bus_bw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_bus_bw_info);
    let mut tmp: *mut icnss_bus_bw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_bus_bw_info);
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut child: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut ddr_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_cleanup: {
        '__lbl_out: {
            ret = ((22 as i32)).wrapping_neg();
            cfg_arr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
            ddr = (0 as u32);
            dev = (((&raw mut (*((*(plat_priv)).pdev)).dev)) as *mut device);
            ddr_node = ((*((*(plat_priv)).pdev)).dev).of_node;
            INIT_LIST_HEAD((((&raw mut ((*(plat_priv)).icc).list_head)) as *mut list_head));
            ret = of_property_read_u32((((*(dev)).of_node) as *const device_node), ((b"qcom,icc-path-count\0".as_ptr()) as *const u8), (((&raw mut ((*(plat_priv)).icc).path_count)) as *mut u32));
            if (ret) != 0 {
                {
                    (0 as i32);
                    ipc_log_string(icnss_ipc_log_context, ((b"icnss2: Platform Bus Interconnect path not configured\n\0".as_ptr()) as *const u8));
                }
                return (0 as i32);
            }
            ret = of_property_read_u32(((((*((*(plat_priv)).pdev)).dev).of_node) as *const device_node), ((b"qcom,bus-bw-cfg-count\0".as_ptr()) as *const u8), (((&raw mut ((*(plat_priv)).icc).bus_bw_cfg_count)) as *mut u32));
            if (ret) != 0 {
                {
                    { {
}
_printk(((b"%sicnss2: Failed to get Bus BW Config table size\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Failed to get Bus BW Config table size\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
                }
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
                {
                    { {
}
_printk(((b"%sicnss2: Failed to alloc cfg table mem\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Failed to alloc cfg table mem\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
                }
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_cleanup;
            }
            {
                child = of_get_next_available_child(((((*((*(plat_priv)).pdev)).dev).of_node) as *const device_node), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node));
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut device_node = of_get_next_available_child(((((*((*(plat_priv)).pdev)).dev).of_node) as *const device_node), child); child = __v; __v }; }
                    if !(((child) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node)))) { break '__kf_loop_1; }
                    if (strcmp((*(child)).name, ((b"ddr_cfg\0".as_ptr()) as *const u8))) != 0 {
                        continue '__kf_loop_1;
                    }
                    ret = of_property_read_u32(((child) as *const device_node), ((b"ddr_type\0".as_ptr()) as *const u8), (((&raw mut (ddr))) as *mut u32));
                    if (!((ret) != 0)) {
                        if ((ddr) == ((*(plat_priv)).ddr_type)) {
                            ddr_node = child;
                            {
                                { {
}
_printk(((b"%sicnss2: child node set for DDR type %d\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8), ddr) };
                                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: child node set for DDR type %d\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ddr);
                            }
                        }
                    } else {
                        {
                            { {
}
_printk(((b"%sicnss2: DDR type: %d is not found in dt\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (*(plat_priv)).ddr_type) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: DDR type: %d is not found in dt\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(plat_priv)).ddr_type);
                        }
                        break '__lbl_cleanup;
                    }
                }
            }
            ret = of_property_read_u32_array(((ddr_node) as *const device_node), ((b"qcom,bus-bw-cfg\0".as_ptr()) as *const u8), cfg_arr, ((cfg_arr_size) as u64));
            if (ret) != 0 {
                {
                    { {
}
_printk(((b"%sicnss2: Invalid Bus BW Config Table\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Invalid Bus BW Config Table\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
                }
                break '__lbl_cleanup;
            }
            {
                (0 as i32);
                ipc_log_string(icnss_ipc_log_context, ((b"icnss2: ICC Path_Count: %d BW_CFG_Count: %d\n\0".as_ptr()) as *const u8), ((*(plat_priv)).icc).path_count, ((*(plat_priv)).icc).bus_bw_cfg_count);
            }
            {
                idx = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                    if !(((idx) < (((*(plat_priv)).icc).path_count))) { break '__kf_loop_2; }
                    bus_bw_info = ((devm_kzalloc(dev, (40u64), (3264 as u32))) as *mut icnss_bus_bw_info);
                    if (!(!(bus_bw_info).is_null())) {
                        ret = ((12 as i32)).wrapping_neg();
                        break '__lbl_out;
                    }
                    ret = of_property_read_string_index((((*(dev)).of_node) as *const device_node), ((b"interconnect-names\0".as_ptr()) as *const u8), ((idx) as i32), (((&raw mut (*(bus_bw_info)).icc_name)) as *mut *const u8));
                    if (ret) != 0 {
                        break '__lbl_out;
                    }
                    (*(bus_bw_info)).icc_path = of_icc_get((((&raw mut (*((*(plat_priv)).pdev)).dev)) as *mut device), (*(bus_bw_info)).icc_name);
                    if __kforge_is_err((((*(bus_bw_info)).icc_path) as *const core::ffi::c_void)) {
                        ret = ((__kforge_ptr_err((((*(bus_bw_info)).icc_path) as *const core::ffi::c_void))) as i32);
                        if ((ret) != (((517 as i32)).wrapping_neg())) {
                            {
                                { {
}
_printk(((b"%sicnss2: Failed to get Interconnect path for %s. Err: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (*(bus_bw_info)).icc_name, ret) };
                                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Failed to get Interconnect path for %s. Err: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(bus_bw_info)).icc_name, ret);
                            }
                            break '__lbl_out;
                        }
                    }
                    (*(bus_bw_info)).cfg_table = ((devm_kcalloc(dev, ((((*(plat_priv)).icc).bus_bw_cfg_count) as u64), (8u64), (3264 as u32))) as *mut icnss_bus_bw_cfg);
                    if (!(!((*(bus_bw_info)).cfg_table).is_null())) {
                        ret = ((12 as i32)).wrapping_neg();
                        break '__lbl_out;
                    }
                    {
                        (0 as i32);
                        ipc_log_string(icnss_ipc_log_context, ((b"icnss2: ICC Vote CFG for path: %s\n\0".as_ptr()) as *const u8), (*(bus_bw_info)).icc_name);
                    }
                    {
                        { { let __v: u32 = (0 as u32); i = __v; __v }; { let __v: u32 = ((((idx).wrapping_mul(((*(plat_priv)).icc).bus_bw_cfg_count))).wrapping_mul((((2 as i32)) as u32))); j = __v; __v } };
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = j; let __nv = __old.wrapping_add((((2 as i32)) as u32)); j = __nv; __nv } }; }
                            if !(((i) < (((*(plat_priv)).icc).bus_bw_cfg_count))) { break '__kf_loop_3; }
                            ((*((*(bus_bw_info)).cfg_table).wrapping_offset((i) as isize))).avg_bw = (*(cfg_arr).wrapping_offset((j) as isize));
                            ((*((*(bus_bw_info)).cfg_table).wrapping_offset((i) as isize))).peak_bw = (*(cfg_arr).wrapping_offset((((j).wrapping_add((((1 as i32)) as u32)))) as isize));
                            {
                                (0 as i32);
                                ipc_log_string(icnss_ipc_log_context, ((b"icnss2: ICC Vote BW: %d avg: %d peak: %d\n\0".as_ptr()) as *const u8), i, ((*((*(bus_bw_info)).cfg_table).wrapping_offset((i) as isize))).avg_bw, ((*((*(bus_bw_info)).cfg_table).wrapping_offset((i) as isize))).peak_bw);
                            }
                        }
                    }
                    list_add_tail((((&raw mut (*(bus_bw_info)).list)) as *mut list_head), (((&raw mut ((*(plat_priv)).icc).list_head)) as *mut list_head));
                }
            }
            kfree(((cfg_arr) as *const core::ffi::c_void));
            return (0 as i32);
        } // label: out
        {
            { { let __v: *mut icnss_bus_bw_info = { {
}
((((((((*((((&raw mut ((*(plat_priv)).icc).list_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_bus_bw_info) }; bus_bw_info = __v; __v }; { let __v: *mut icnss_bus_bw_info = { {
}
(((((((((*(bus_bw_info)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_bus_bw_info) }; tmp = __v; __v } };
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { { let __v: *mut icnss_bus_bw_info = tmp; bus_bw_info = __v; __v }; { let __v: *mut icnss_bus_bw_info = { {
}
(((((((((*(tmp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_bus_bw_info) }; tmp = __v; __v } }; }
                if !((!((list_is_head((((((&raw mut (*(bus_bw_info)).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(plat_priv)).icc).list_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_4; }
                list_del((((&raw mut (*(bus_bw_info)).list)) as *mut list_head));
            }
        }
    } // label: cleanup
    kfree(((cfg_arr) as *const core::ffi::c_void));
    memset((((((&raw mut (*(plat_priv)).icc)) as *mut icnss_interconnect_cfg)) as *mut core::ffi::c_void), (0 as i32), (32u64));
    return ret;
    0 as i32
}

// source line 620
unsafe extern "C" fn icnss_unregister_bus_scale(mut plat_priv: *mut icnss_priv) {
    let mut bus_bw_info: *mut icnss_bus_bw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_bus_bw_info);
    let mut tmp: *mut icnss_bus_bw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_bus_bw_info);
    {
        { { let __v: *mut icnss_bus_bw_info = { {
}
((((((((*((((&raw mut ((*(plat_priv)).icc).list_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_bus_bw_info) }; bus_bw_info = __v; __v }; { let __v: *mut icnss_bus_bw_info = { {
}
(((((((((*(bus_bw_info)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_bus_bw_info) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut icnss_bus_bw_info = tmp; bus_bw_info = __v; __v }; { let __v: *mut icnss_bus_bw_info = { {
}
(((((((((*(tmp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_bus_bw_info) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(bus_bw_info)).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(plat_priv)).icc).list_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            list_del((((&raw mut (*(bus_bw_info)).list)) as *mut list_head));
            if !((*(bus_bw_info)).icc_path).is_null() {
                icc_put((*(bus_bw_info)).icc_path);
            }
        }
    }
    memset((((((&raw mut (*(plat_priv)).icc)) as *mut icnss_interconnect_cfg)) as *mut core::ffi::c_void), (0 as i32), (32u64));
}

// source line 643
unsafe extern "C" fn icnss_setup_bus_bandwidth(mut plat_priv: *mut icnss_priv, mut bw: u32, mut save: bool) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut bus_bw_info: *mut icnss_bus_bw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_bus_bw_info);
    if (!((((*(plat_priv)).icc).path_count) != 0)) {
        return ((95 as i32)).wrapping_neg();
    }
    if ((bw) >= (((*(plat_priv)).icc).bus_bw_cfg_count)) {
        {
            { {
}
_printk(((b"%sicnss2: Invalid bus bandwidth Type: %d\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), bw) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Invalid bus bandwidth Type: %d\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), bw);
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        bus_bw_info = { {
}
((((((((*((((&raw mut ((*(plat_priv)).icc).list_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_bus_bw_info) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut icnss_bus_bw_info = { {
}
(((((((((*(bus_bw_info)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_bus_bw_info) }; bus_bw_info = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(bus_bw_info)).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(plat_priv)).icc).list_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            ret = icc_set_bw((*(bus_bw_info)).icc_path, ((*((*(bus_bw_info)).cfg_table).wrapping_offset((bw) as isize))).avg_bw, ((*((*(bus_bw_info)).cfg_table).wrapping_offset((bw) as isize))).peak_bw);
            if (ret) != 0 {
                {
                    { {
}
_printk(((b"%sicnss2: Could not set BW Cfg: %d, err = %d ICC Path: %s Val: %d %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), bw, ret, (*(bus_bw_info)).icc_name, ((*((*(bus_bw_info)).cfg_table).wrapping_offset((bw) as isize))).avg_bw, ((*((*(bus_bw_info)).cfg_table).wrapping_offset((bw) as isize))).peak_bw) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Could not set BW Cfg: %d, err = %d ICC Path: %s Val: %d %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), bw, ret, (*(bus_bw_info)).icc_name, ((*((*(bus_bw_info)).cfg_table).wrapping_offset((bw) as isize))).avg_bw, ((*((*(bus_bw_info)).cfg_table).wrapping_offset((bw) as isize))).peak_bw);
                }
                break '__kf_loop_1;
            }
        }
    }
    if ((((ret) == ((0 as i32)))) && ((((save) as i32)) != 0)) {
        ((*(plat_priv)).icc).current_bw_vote = ((bw) as i32);
    }
    return ret;
}

// source line 676
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_request_bus_bandwidth(mut dev: *mut device, mut bandwidth: i32) -> i32 {
    let mut plat_priv: *mut icnss_priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    if ((bandwidth) < ((0 as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    return icnss_setup_bus_bandwidth(plat_priv, ((bandwidth) as u32), ((1 as i32)) != 0);
}

// source line 710
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_block_shutdown(mut status: bool) {
    if (!(!(penv).is_null())) {
        return;
    }
    if status {
        set_bit((((17 as i32)) as i64), (((((&raw mut (*(penv)).state)) as *mut u64)) as *mut u64));
        reinit_completion((((&raw mut (*(penv)).unblock_shutdown)) as *mut completion));
    } else {
        clear_bit((((17 as i32)) as i64), (((((&raw mut (*(penv)).state)) as *mut u64)) as *mut u64));
        complete((((&raw mut (*(penv)).unblock_shutdown)) as *mut completion));
    }
}

// source line 725
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_is_fw_down() -> bool {
    let mut r#priv: *mut icnss_priv = icnss_get_plat_priv();
    if (!(!(r#priv).is_null())) {
        return ((0 as i32)) != 0;
    }
    return ((((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((13 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((13 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((9 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((9 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0))) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((15 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((15 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0));
}

// source line 739
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_get_device_config() -> u64 {
    let mut r#priv: *mut icnss_priv = icnss_get_plat_priv();
    if (!(!(r#priv).is_null())) {
        return (0 as u64);
    }
    return (*(r#priv)).device_config;
}

// source line 750
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_is_rejuvenate() -> bool {
    if (!(!(penv).is_null())) {
        return ((0 as i32)) != 0;
    } else {
        return ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(penv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((15 as i32)) as u64), (((((&raw mut (*(penv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((15 as i32)) as u64), (((((&raw mut (*(penv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0;
    }
    false
}

// source line 759
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_is_pdr() -> bool {
    if (!(!(penv).is_null())) {
        return ((0 as i32)) != 0;
    } else {
        return ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(penv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((18 as i32)) as u64), (((((&raw mut (*(penv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((18 as i32)) as u64), (((((&raw mut (*(penv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0;
    }
    false
}

// source line 768
unsafe extern "C" fn icnss_is_smp2p_valid(mut r#priv: *mut icnss_priv, mut smp2p_entry: u32) -> bool {
    if (((((((((((*(r#priv)).device_id) == ((((26448 as i32)) as u64)))) || ((((*(r#priv)).device_id) == ((((25680 as i32)) as u64)))))) || ((((*(r#priv)).device_id) == ((((30544 as i32)) as u64)))))) || ((((*(r#priv)).device_id) == ((((34640 as i32)) as u64)))))) || (((((*(r#priv)).wpss_supported) as i32)) != 0)) {
        return IS_ERR_OR_NULL(((((*((((&raw mut (*(r#priv)).smp2p_info)) as *mut smp2p_out_info)).wrapping_offset((smp2p_entry) as isize))).smem_state) as *const core::ffi::c_void));
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 781
unsafe extern "C" fn icnss_send_smp2p(mut r#priv: *mut icnss_priv, mut msg_id: u32, mut smp2p_entry: u32) -> i32 {
    let mut value: u32 = (0 as u32);
    let mut ret: i32 = 0 as i32;
    if (((!(!(r#priv).is_null()))) || ((((icnss_is_smp2p_valid(r#priv, smp2p_entry)) as i32)) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((msg_id) == ((0 as u32))) {
        ((*((((&raw mut (*(r#priv)).smp2p_info)) as *mut smp2p_out_info)).wrapping_offset((smp2p_entry) as isize))).seq = (0 as u16);
        ret = qcom_smem_state_update_bits(((*((((&raw mut (*(r#priv)).smp2p_info)) as *mut smp2p_out_info)).wrapping_offset((smp2p_entry) as isize))).smem_state, (4294967295 as u32), (0 as u32));
        if (ret) != 0 {
            { {
}
_printk(((b"%sicnss2: Error in SMP2P sent. ret: %d, %s\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret, (*((((&raw mut (icnss_smp2p_str))) as *const *const u8)).wrapping_offset((smp2p_entry) as isize))) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Error in SMP2P sent. ret: %d, %s\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret, (*((((&raw mut (icnss_smp2p_str))) as *const *const u8)).wrapping_offset((smp2p_entry) as isize)));
        }
        return ret;
    }
    if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((13 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((13 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0) || ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_smp2p_context, ((b"icnss2: FW down, ignoring sending SMP2P state: 0x%lx\n\0".as_ptr()) as *const u8), (*(r#priv)).state);
        }
        return ((22 as i32)).wrapping_neg();
    }
    { let __old = value; let __nv = (__old | ((({ let __lp = ((&raw mut ((*((((&raw mut (*(r#priv)).smp2p_info)) as *mut smp2p_out_info)).wrapping_offset((smp2p_entry) as isize))).seq)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as u32))); value = __nv; __nv };
    { let __old = value; let __nv = (__old << (((16 as i32)) as u32)); value = __nv; __nv };
    { let __old = value; let __nv = (__old | (msg_id)); value = __nv; __nv };
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_smp2p_context, ((b"icnss2: Sending SMP2P value: 0x%X, Ref count: %d\n\0".as_ptr()) as *const u8), value, atomic_read((((((&raw mut (*(r#priv)).soc_wake_ref_count)) as *mut atomic_t)) as *const atomic_t)));
    }
    if ((((msg_id) == ((((4 as i32)) as u32)))) || (((msg_id) == ((((5 as i32)) as u32))))) {
        clear_bit((((27 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
        reinit_completion((((&raw mut (*(penv)).smp2p_soc_wake_wait)) as *mut completion));
    }
    ret = qcom_smem_state_update_bits(((*((((&raw mut (*(r#priv)).smp2p_info)) as *mut smp2p_out_info)).wrapping_offset((smp2p_entry) as isize))).smem_state, (4294967295 as u32), value);
    if (ret) != 0 {
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_smp2p_context, ((b"icnss2: Error in SMP2P send ret: %d, %s\n\0".as_ptr()) as *const u8), ret, (*((((&raw mut (icnss_smp2p_str))) as *const *const u8)).wrapping_offset((smp2p_entry) as isize)));
        }
    } else {
        if ((((msg_id) == ((((4 as i32)) as u32)))) || (((msg_id) == ((((5 as i32)) as u32))))) {
            if (!((wait_for_completion_timeout((((&raw mut (*(r#priv)).smp2p_soc_wake_wait)) as *mut completion), msecs_to_jiffies((((500 as i32)) as u32)))) != 0)) {
                {
                    { {
}
_printk(((b"%sicnss2: SMP2P Soc Wake timeout msg %d, %s, Ref count: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), msg_id, (*((((&raw mut (icnss_smp2p_str))) as *const *const u8)).wrapping_offset((smp2p_entry) as isize)), atomic_read((((((&raw mut (*(r#priv)).soc_wake_ref_count)) as *mut atomic_t)) as *const atomic_t))) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: SMP2P Soc Wake timeout msg %d, %s, Ref count: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), msg_id, (*((((&raw mut (icnss_smp2p_str))) as *const *const u8)).wrapping_offset((smp2p_entry) as isize)), atomic_read((((((&raw mut (*(r#priv)).soc_wake_ref_count)) as *mut atomic_t)) as *const atomic_t)));
                }
                if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((13 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((13 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                    {
                        {
                            { {
}
_printk(((b"%sicnss2: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (841 as i32)) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (841 as i32));
                        }
                        {
                            __kabi_asm_icnss2_main_2();
                            {
                                {
                                }
                                core::hint::unreachable_unchecked();
                            }
                        }
                    }
                }
            }
            if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((27 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((27 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                {
                    { {
}
_printk(((b"%sicnss2: SMP2P Soc Wake timeout msg %d, %s, Ref count: %d, state: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), msg_id, (*((((&raw mut (icnss_smp2p_str))) as *const *const u8)).wrapping_offset((smp2p_entry) as isize)), atomic_read((((((&raw mut (*(r#priv)).soc_wake_ref_count)) as *mut atomic_t)) as *const atomic_t)), (*(r#priv)).state) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: SMP2P Soc Wake timeout msg %d, %s, Ref count: %d, state: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), msg_id, (*((((&raw mut (icnss_smp2p_str))) as *const *const u8)).wrapping_offset((smp2p_entry) as isize)), atomic_read((((((&raw mut (*(r#priv)).soc_wake_ref_count)) as *mut atomic_t)) as *const atomic_t)), (*(r#priv)).state);
                }
                ret = ((110 as i32)).wrapping_neg();
            }
        }
    }
    return ret;
}

// source line 861
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_is_low_power() -> bool {
    if (!(!(penv).is_null())) {
        return ((0 as i32)) != 0;
    } else {
        return ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(penv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((26 as i32)) as u64), (((((&raw mut (*(penv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((26 as i32)) as u64), (((((&raw mut (*(penv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0;
    }
    false
}

// source line 870
unsafe extern "C" fn fw_error_fatal_handler(mut irq: i32, mut ctx: *mut core::ffi::c_void) -> u32 {
    let mut r#priv: *mut icnss_priv = ((ctx) as *mut icnss_priv);
    if !(r#priv).is_null() {
        (*(r#priv)).force_err_fatal = ((1 as i32)) != 0;
    }
    {
        { {
}
_printk(((b"%sicnss2: Received force error fatal request from FW\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Received force error fatal request from FW\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
    }
    return (((1 as i32)) as u32);
}

// source line 882
unsafe extern "C" fn fw_crash_indication_handler(mut irq: i32, mut ctx: *mut core::ffi::c_void) -> u32 {
    let mut r#priv: *mut icnss_priv = ((ctx) as *mut icnss_priv);
    let mut fw_down_data: icnss_uevent_fw_down_data = { let mut __init: icnss_uevent_fw_down_data = core::mem::zeroed();
__init.crashed = ((0 as i32)) != 0;
__init };
    {
        { {
}
_printk(((b"%sicnss2: Received early crash indication from FW\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Received early crash indication from FW\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
    }
    if !(r#priv).is_null() {
        if (*(r#priv)).wpss_self_recovery_enabled {
            mod_timer((((&raw mut (*(r#priv)).wpss_ssr_timer)) as *mut timer_list), ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(msecs_to_jiffies((((5000 as i32)) as u32)))));
        }
        set_bit((((13 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
        icnss_ignore_fw_timeout(((1 as i32)) != 0);
        if (((((((((*(r#priv)).device_id) == ((((26448 as i32)) as u64)))) || ((((*(r#priv)).device_id) == ((((30544 as i32)) as u64)))))) || ((((*(r#priv)).device_id) == ((((34640 as i32)) as u64)))))) || ((((*(r#priv)).device_id) == ((((25680 as i32)) as u64))))) {
            clear_bit((((27 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
            complete((((&raw mut (*(r#priv)).smp2p_soc_wake_wait)) as *mut completion));
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            clear_bit((((2 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
            (fw_down_data).crashed = ((1 as i32)) != 0;
            icnss_call_driver_uevent(r#priv, (((1 as i32)) as u32), (((((&raw mut (fw_down_data))) as *mut icnss_uevent_fw_down_data)) as *mut core::ffi::c_void));
        }
    }
    icnss_driver_event_post(r#priv, (((6 as i32)) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return (((1 as i32)) as u32);
}

// source line 918
unsafe extern "C" fn register_fw_error_notifications(mut dev: *mut device) {
    let mut r#priv: *mut icnss_priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
    let mut dev_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut irq: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    if (!(!(r#priv).is_null())) {
        return;
    }
    dev_node = of_find_node_by_name((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node), ((b"qcom,smp2p_map_wlan_1_in\0".as_ptr()) as *const u8));
    if (!(!(dev_node).is_null())) {
        {
            { {
}
_printk(((b"%sicnss2: Failed to get smp2p node for force-fatal-error\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Failed to get smp2p node for force-fatal-error\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return;
    }
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"icnss2: smp2p node->name=%s\n\0".as_ptr()) as *const u8), (*(dev_node)).name);
    }
    if ((strcmp(((b"qcom,smp2p_map_wlan_1_in\0".as_ptr()) as *const u8), (*(dev_node)).name)) == ((0 as i32))) {
        ret = { let __v: i32 = of_irq_get_byname(dev_node, ((b"qcom,smp2p-force-fatal-error\0".as_ptr()) as *const u8)); irq = __v; __v };
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"%sicnss2: Unable to get force-fatal-error irq %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), irq) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Unable to get force-fatal-error irq %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), irq);
            }
            return;
        }
    }
    ret = devm_request_threaded_irq(dev, ((irq) as u32), (Option::<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>::None), Some(fw_error_fatal_handler), (((8193 as i32)) as u64), ((b"wlanfw-err\0".as_ptr()) as *const u8), ((r#priv) as *mut core::ffi::c_void));
    if ((ret) < ((0 as i32))) {
        {
            { {
}
_printk(((b"%sicnss2: Unable to register for error fatal IRQ handler %d ret = %d\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), irq, ret) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Unable to register for error fatal IRQ handler %d ret = %d\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), irq, ret);
        }
        return;
    }
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"icnss2: FW force error fatal handler registered irq = %d\n\0".as_ptr()) as *const u8), irq);
    }
    (*(r#priv)).fw_error_fatal_irq = ((irq) as u32);
}

// source line 957
unsafe extern "C" fn register_early_crash_notifications(mut dev: *mut device) {
    let mut r#priv: *mut icnss_priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
    let mut dev_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut irq: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    if (!(!(r#priv).is_null())) {
        return;
    }
    dev_node = of_find_node_by_name((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node), ((b"qcom,smp2p_map_wlan_1_in\0".as_ptr()) as *const u8));
    if (!(!(dev_node).is_null())) {
        {
            { {
}
_printk(((b"%sicnss2: Failed to get smp2p node for early-crash-ind\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Failed to get smp2p node for early-crash-ind\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return;
    }
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"icnss2: smp2p node->name=%s\n\0".as_ptr()) as *const u8), (*(dev_node)).name);
    }
    if ((strcmp(((b"qcom,smp2p_map_wlan_1_in\0".as_ptr()) as *const u8), (*(dev_node)).name)) == ((0 as i32))) {
        ret = { let __v: i32 = of_irq_get_byname(dev_node, ((b"qcom,smp2p-early-crash-ind\0".as_ptr()) as *const u8)); irq = __v; __v };
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"%sicnss2: Unable to get early-crash-ind irq %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), irq) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Unable to get early-crash-ind irq %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), irq);
            }
            return;
        }
    }
    ret = devm_request_threaded_irq(dev, ((irq) as u32), (Option::<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>::None), Some(fw_crash_indication_handler), (((8193 as i32)) as u64), ((b"wlanfw-early-crash-ind\0".as_ptr()) as *const u8), ((r#priv) as *mut core::ffi::c_void));
    if ((ret) < ((0 as i32))) {
        {
            { {
}
_printk(((b"%sicnss2: Unable to register for early crash indication IRQ handler %d ret = %d\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), irq, ret) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Unable to register for early crash indication IRQ handler %d ret = %d\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), irq, ret);
        }
        return;
    }
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"icnss2: FW crash indication handler registered irq = %d\n\0".as_ptr()) as *const u8), irq);
    }
    (*(r#priv)).fw_early_crash_irq = ((irq) as u32);
}

// source line 997
unsafe extern "C" fn icnss_get_temperature(mut r#priv: *mut icnss_priv, mut temp: *mut i32) -> i32 {
    let mut thermal_dev: *mut thermal_zone_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut thermal_zone_device);
    let mut tsens: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut ret: i32 = of_property_read_string(((((*((*(r#priv)).pdev)).dev).of_node) as *const device_node), ((b"tsens\0".as_ptr()) as *const u8), (((&raw mut (tsens))) as *mut *const u8));
    if (ret) != 0 {
        return ret;
    }
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"icnss2: Thermal Sensor is %s\n\0".as_ptr()) as *const u8), tsens);
    }
    thermal_dev = thermal_zone_get_zone_by_name(tsens);
    if IS_ERR_OR_NULL(((thermal_dev) as *const core::ffi::c_void)) {
        {
            { {
}
_printk(((b"%sicnss2: Fail to get thermal zone. ret: %ld\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), __kforge_ptr_err(((thermal_dev) as *const core::ffi::c_void))) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Fail to get thermal zone. ret: %ld\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), __kforge_ptr_err(((thermal_dev) as *const core::ffi::c_void)));
        }
        return ((__kforge_ptr_err(((thermal_dev) as *const core::ffi::c_void))) as i32);
    }
    ret = thermal_zone_get_temp(thermal_dev, temp);
    if (ret) != 0 {
        { {
}
_printk(((b"%sicnss2: Fail to get temperature. ret: %d\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Fail to get temperature. ret: %d\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
    }
    return ret;
}

// source line 1024
unsafe extern "C" fn fw_soc_wake_ack_handler(mut irq: i32, mut ctx: *mut core::ffi::c_void) -> u32 {
    let mut r#priv: *mut icnss_priv = ((ctx) as *mut icnss_priv);
    if !(r#priv).is_null() {
        set_bit((((27 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
        complete((((&raw mut (*(r#priv)).smp2p_soc_wake_wait)) as *mut completion));
    }
    return (((1 as i32)) as u32);
}

// source line 1036
unsafe extern "C" fn register_soc_wake_notif(mut dev: *mut device) {
    let mut r#priv: *mut icnss_priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
    let mut dev_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut irq: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    if (!(!(r#priv).is_null())) {
        return;
    }
    dev_node = of_find_node_by_name((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node), ((b"qcom,smp2p_map_wlan_2_in\0".as_ptr()) as *const u8));
    if (!(!(dev_node).is_null())) {
        {
            { {
}
_printk(((b"%sicnss2: Failed to get smp2p node for soc-wake-ack\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Failed to get smp2p node for soc-wake-ack\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return;
    }
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"icnss2: smp2p node->name=%s\n\0".as_ptr()) as *const u8), (*(dev_node)).name);
    }
    if ((strcmp(((b"qcom,smp2p_map_wlan_2_in\0".as_ptr()) as *const u8), (*(dev_node)).name)) == ((0 as i32))) {
        ret = { let __v: i32 = of_irq_get_byname(dev_node, ((b"qcom,smp2p-soc-wake-ack\0".as_ptr()) as *const u8)); irq = __v; __v };
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"%sicnss2: Unable to get soc wake ack irq %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), irq) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Unable to get soc wake ack irq %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), irq);
            }
            return;
        }
    }
    ret = devm_request_threaded_irq(dev, ((irq) as u32), (Option::<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>::None), Some(fw_soc_wake_ack_handler), (((8195 as i32)) as u64), ((b"wlanfw-soc-wake-ack\0".as_ptr()) as *const u8), ((r#priv) as *mut core::ffi::c_void));
    if ((ret) < ((0 as i32))) {
        {
            { {
}
_printk(((b"%sicnss2: Unable to register for SOC Wake ACK IRQ handler %d ret = %d\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), irq, ret) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Unable to register for SOC Wake ACK IRQ handler %d ret = %d\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), irq, ret);
        }
        return;
    }
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"icnss2: FW SOC Wake ACK handler registered irq = %d\n\0".as_ptr()) as *const u8), irq);
    }
    (*(r#priv)).fw_soc_wake_ack_irq = ((irq) as u32);
}

// source line 1078
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_call_driver_uevent(mut r#priv: *mut icnss_priv, mut uevent: u32, mut data: *mut core::ffi::c_void) -> i32 {
    let mut uevent_data: icnss_uevent_data = core::mem::zeroed::<icnss_uevent_data>();
    if (((!(!((*(r#priv)).ops).is_null()))) || ((!(((*((*(r#priv)).ops)).uevent).is_some())))) {
        return (0 as i32);
    }
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"icnss2: Calling driver uevent state: 0x%lx, uevent: %d\n\0".as_ptr()) as *const u8), (*(r#priv)).state, uevent);
    }
    (uevent_data).uevent = uevent;
    (uevent_data).data = data;
    return (((*((*(r#priv)).ops)).uevent).unwrap_unchecked())((((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device), (((&raw mut (uevent_data))) as *mut icnss_uevent_data));
}

// source line 1095
unsafe extern "C" fn icnss_setup_dms_mac(mut r#priv: *mut icnss_priv) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    '__lbl_qmi_send: {
        ret = (0 as i32);
        ret = icnss_qmi_get_dms_mac(r#priv);
        if ((((ret) == ((0 as i32)))) && ((((((*(r#priv)).dms).mac_valid) as i32)) != 0)) {
            break '__lbl_qmi_send;
        }
        if ((*(r#priv)).use_nv_mac) != 0 {
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((200 as i32)))) { break '__kf_loop_1; }
                    if (((*(r#priv)).dms).mac_valid) != 0 {
                        break '__kf_loop_1;
                    }
                    ret = icnss_qmi_get_dms_mac(r#priv);
                    if ((ret) != (((11 as i32)).wrapping_neg())) {
                        break '__kf_loop_1;
                    }
                    msleep((((50 as i32)) as u32));
                }
            }
            if (((!((((*(r#priv)).dms).nv_mac_not_prov) != 0))) && ((!((((*(r#priv)).dms).mac_valid) != 0)))) {
                {
                    { {
}
_printk(((b"%sicnss2: Unable to get MAC from DMS after retries\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Unable to get MAC from DMS after retries\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
                }
                {
                    {
                        {
                            { {
}
_printk(((b"%sicnss2: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (1119 as i32)) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (1119 as i32));
                        }
                        {
                            __kabi_asm_icnss2_main_3();
                            {
                                {
                                }
                                core::hint::unreachable_unchecked();
                            }
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
        }
    } // label: qmi_send
    if (((*(r#priv)).dms).mac_valid) != 0 {
        ret = icnss_wlfw_wlan_mac_req_send_sync(r#priv, (((&raw mut ((*(r#priv)).dms).mac)) as *mut u8), (((6 as u64)) as u32));
    }
    return ret;
    0 as i32
}

// source line 1131
unsafe extern "C" fn icnss_read_dtsi_config(mut dev: *mut device, mut property: *const u8, mut dest: *mut u32, mut size: i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    ret = of_property_read_u32_array((((*(dev)).of_node) as *const device_node), property, dest, ((size) as u64));
    if ((ret) == (((75 as i32)).wrapping_neg())) {
        ret = of_property_read_u32_array((((*(dev)).of_node) as *const device_node), property, dest, (((1 as i32)) as u64));
    }
    return ret;
}

// source line 1145
unsafe extern "C" fn icnss_parse_gpio_config(mut r#priv: *mut icnss_priv) {
    let mut i: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    let mut arr: [u32; 16] = { let mut __init: [u32; 16] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut gpio_config_names: [*const u8; 6] = { let mut __init: [*const u8; 6] = core::mem::zeroed();
__init[0] = ((b"wlan-en-gpio\0".as_ptr()) as *const u8);
__init[1] = ((b"bt-en-gpio\0".as_ptr()) as *const u8);
__init[2] = ((b"host-sol-gpio\0".as_ptr()) as *const u8);
__init[3] = ((b"dev-sol-gpio\0".as_ptr()) as *const u8);
__init[4] = ((b"sw-ctrl-gpio\0".as_ptr()) as *const u8);
__init[5] = ((b"reset-b-gpio\0".as_ptr()) as *const u8);
__init };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
            ret = icnss_read_dtsi_config((((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device), (*((((&raw mut (gpio_config_names))) as *mut *const u8)).wrapping_offset((i) as isize)), (((&raw mut (arr))) as *mut u32), (16 as i32));
            if (!((ret) != 0)) {
                memcpy((((((((((&raw mut (*(r#priv)).gpio_config_arr)) as *mut [u32; 16])).wrapping_offset((i) as isize))) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (arr))) as *mut u32)) as *const core::ffi::c_void), (64u64));
                {
                    (0 as i32);
                    ipc_log_string(icnss_ipc_log_context, ((b"icnss2: Parse %s config property through DT\n\0".as_ptr()) as *const u8), (*((((&raw mut (gpio_config_names))) as *mut *const u8)).wrapping_offset((i) as isize)));
                }
                {
                    (0 as i32);
                    ipc_log_string(icnss_ipc_log_context, ((b"icnss2: GPIO_NUM: %d, GPIO_NAME: %s, PMIC_INDEX: %d, GPIO_TYPE: %s\n\0".as_ptr()) as *const u8), (*((((((((&raw mut (*(r#priv)).gpio_config_arr)) as *mut [u32; 16])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), icnss_gpio_name_str((((*((((((((&raw mut (*(r#priv)).gpio_config_arr)) as *mut [u32; 16])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as i32)), (*((((((((&raw mut (*(r#priv)).gpio_config_arr)) as *mut [u32; 16])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), icnss_gpio_type_str((((*((((((((&raw mut (*(r#priv)).gpio_config_arr)) as *mut [u32; 16])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) as i32)));
                }
                {
                    (0 as i32);
                    ipc_log_string(icnss_ipc_log_context, ((b"icnss2: OUTPUT_VALUE: %s, FUNC_SELECT: %d, GPIO_DIRECTION: %s, DRIVE_STRENGTH: %d\n\0".as_ptr()) as *const u8), icnss_gpio_output_str((((*((((((((&raw mut (*(r#priv)).gpio_config_arr)) as *mut [u32; 16])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((4 as i32)) as isize))) as i32)), (*((((((((&raw mut (*(r#priv)).gpio_config_arr)) as *mut [u32; 16])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((5 as i32)) as isize)), icnss_gpio_direction_str((((*((((((((&raw mut (*(r#priv)).gpio_config_arr)) as *mut [u32; 16])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((6 as i32)) as isize))) as i32)), (*((((((((&raw mut (*(r#priv)).gpio_config_arr)) as *mut [u32; 16])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((7 as i32)) as isize)));
                }
                {
                    (0 as i32);
                    ipc_log_string(icnss_ipc_log_context, ((b"icnss2: BIAS_TYPE: %s, IS_CLK: %d, IS_WAKE: %d, INTRPT_TRIGGER_TYPE: %s\n\0".as_ptr()) as *const u8), icnss_gpio_bias_str((((*((((((((&raw mut (*(r#priv)).gpio_config_arr)) as *mut [u32; 16])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((8 as i32)) as isize))) as i32)), (*((((((((&raw mut (*(r#priv)).gpio_config_arr)) as *mut [u32; 16])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((9 as i32)) as isize)), (*((((((((&raw mut (*(r#priv)).gpio_config_arr)) as *mut [u32; 16])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((10 as i32)) as isize)), icnss_gpio_intr_trigger_str((((*((((((((&raw mut (*(r#priv)).gpio_config_arr)) as *mut [u32; 16])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((11 as i32)) as isize))) as i32)));
                }
                {
                    (0 as i32);
                    ipc_log_string(icnss_ipc_log_context, ((b"icnss2: PRIORITY: %d, GPIO_BITRESERVED: %d, GPIO_ARRAY_VALID: %d, GPIO_OWNER: %d\n\0".as_ptr()) as *const u8), (*((((((((&raw mut (*(r#priv)).gpio_config_arr)) as *mut [u32; 16])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((12 as i32)) as isize)), (*((((((((&raw mut (*(r#priv)).gpio_config_arr)) as *mut [u32; 16])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((13 as i32)) as isize)), (*((((((((&raw mut (*(r#priv)).gpio_config_arr)) as *mut [u32; 16])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((14 as i32)) as isize)), (*((((((((&raw mut (*(r#priv)).gpio_config_arr)) as *mut [u32; 16])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((15 as i32)) as isize)));
                }
            }
        }
    }
}

// source line 1185
unsafe extern "C" fn icnss_get_smp2p_info(mut r#priv: *mut icnss_priv, mut smp2p_entry: u32) {
    let mut retry: i32 = 0 as i32;
    let mut error: i32 = 0 as i32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                retry = (0 as i32);
                if !(((*((((&raw mut (*(r#priv)).smp2p_info)) as *mut smp2p_out_info)).wrapping_offset((smp2p_entry) as isize))).smem_state).is_null() {
                    return;
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: retry
            1 => {
                ((*((((&raw mut (*(r#priv)).smp2p_info)) as *mut smp2p_out_info)).wrapping_offset((smp2p_entry) as isize))).smem_state = qcom_smem_state_get((((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device), (*((((&raw mut (icnss_smp2p_str))) as *const *const u8)).wrapping_offset((smp2p_entry) as isize)), (((&raw mut ((*((((&raw mut (*(r#priv)).smp2p_info)) as *mut smp2p_out_info)).wrapping_offset((smp2p_entry) as isize))).smem_bit)) as *mut u32));
                if icnss_is_smp2p_valid(r#priv, smp2p_entry) {
                    if (({ let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __old }) < ((4 as i32))) {
                        error = ((__kforge_ptr_err(((((*((((&raw mut (*(r#priv)).smp2p_info)) as *mut smp2p_out_info)).wrapping_offset((smp2p_entry) as isize))).smem_state) as *const core::ffi::c_void))) as i32);
                        {
                            { {
}
_printk(((b"%sicnss2: Failed to get smem state, ret: %d Entry: %s\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), error, (*((((&raw mut (icnss_smp2p_str))) as *const *const u8)).wrapping_offset((smp2p_entry) as isize))) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Failed to get smem state, ret: %d Entry: %s\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), error, (*((((&raw mut (icnss_smp2p_str))) as *const *const u8)).wrapping_offset((smp2p_entry) as isize)));
                        }
                        msleep((((500 as i32)) as u32));
                        __kforge_lbl = 1; continue '__kforge_sm;
                    }
                    {
                        {
                            {
                                { {
}
_printk(((b"%sicnss2: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (1206 as i32)) };
                                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (1206 as i32));
                            }
                            {
                                __kabi_asm_icnss2_main_4();
                                {
                                    {
                                    }
                                    core::hint::unreachable_unchecked();
                                }
                            }
                        }
                    }
                    return;
                }
                {
                    (0 as i32);
                    ipc_log_string(icnss_ipc_log_context, ((b"icnss2: smem state, Entry: %s\0".as_ptr()) as *const u8), (*((((&raw mut (icnss_smp2p_str))) as *const *const u8)).wrapping_offset((smp2p_entry) as isize)));
                }
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 1214
#[inline(always)]
unsafe extern "C" fn icnss_set_wlan_en_delay(mut r#priv: *mut icnss_priv) {
    if (((*(r#priv)).wlan_en_delay_ms_user) > ((((500 as i32)) as u32))) {
        (*(r#priv)).wlan_en_delay_ms = (*(r#priv)).wlan_en_delay_ms_user;
    } else {
        (*(r#priv)).wlan_en_delay_ms = (((500 as i32)) as u32);
    }
}

// source line 1223
unsafe extern "C" fn icnss_rf_subtype_value_to_type(mut val: u32) -> i32 {
    match ((val) as i128) {
        0 => '__kf_sw_1: {
            return (0 as i32);
        },
        1 => '__kf_sw_1: {
            return (1 as i32);
        },
        _ => '__kf_sw_1: {
            return (2147483647 as i32);
        },
    }
    0 as i32
}

// source line 1265
unsafe extern "C" fn icnss_send_wlan_boot_complete() {
}

// source line 1269
unsafe extern "C" fn icnss_wait_for_slate_complete(mut r#priv: *mut icnss_priv) -> i32 {
    return (0 as i32);
}

// source line 1275
unsafe extern "C" fn icnss_driver_event_server_arrive(mut r#priv: *mut icnss_priv, mut data: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut temp: i32 = 0 as i32;
    let mut ignore_assert: bool = false;
    let mut rf_subtype: i32 = 0 as i32;
    '__lbl_qmi_registered: {
        '__lbl_fail: {
            '__lbl_cleanup_hw_poweroff: {
                ret = (0 as i32);
                temp = (0 as i32);
                ignore_assert = ((0 as i32)) != 0;
                if (!(!(r#priv).is_null())) {
                    return ((19 as i32)).wrapping_neg();
                }
                set_bit((((10 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
                clear_bit((((13 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
                clear_bit((((2 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
                (*(r#priv)).soc_wake_req_fail = (0 as u32);
                if ((*(r#priv)).is_slate_rfa) != 0 {
                    ret = icnss_wait_for_slate_complete(r#priv);
                    if ((ret) == (((22 as i32)).wrapping_neg())) {
                        {
                            { {
}
_printk(((b"%sicnss2: Slate complete failed\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Slate complete failed\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
                        }
                        return ret;
                    }
                }
                icnss_ignore_fw_timeout(((0 as i32)) != 0);
                if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                    {
                        { {
}
_printk(((b"%sicnss2: QMI Server already in Connected State\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: QMI Server already in Connected State\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
                    }
                    {
                        {
                            {
                                { {
}
_printk(((b"%sicnss2: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (1303 as i32)) };
                                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (1303 as i32));
                            }
                            {
                                __kabi_asm_icnss2_main_5();
                                {
                                    {
                                    }
                                    core::hint::unreachable_unchecked();
                                }
                            }
                        }
                    }
                }
                ret = icnss_connect_to_fw_server(r#priv, data);
                if (ret) != 0 {
                    break '__lbl_fail;
                }
                set_bit((0 as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
                if (((((((*(r#priv)).device_id) == ((((43981 as i32)) as u64)))) || ((((*(r#priv)).device_id) == ((((30544 as i32)) as u64)))))) || ((((*(r#priv)).device_id) == ((((34640 as i32)) as u64))))) {
                    ret = icnss_hw_power_on(r#priv);
                    if (ret) != 0 {
                        break '__lbl_fail;
                    }
                }
                ret = wlfw_ind_register_send_sync_msg(r#priv);
                if ((ret) < ((0 as i32))) {
                    if ((ret) == (((114 as i32)).wrapping_neg())) {
                        ret = (0 as i32);
                        break '__lbl_qmi_registered;
                    }
                    ignore_assert = ((1 as i32)) != 0;
                    break '__lbl_cleanup_hw_poweroff;
                }
                if (*(r#priv)).is_rf_subtype_valid {
                    rf_subtype = icnss_rf_subtype_value_to_type((*(r#priv)).rf_subtype);
                    if ((rf_subtype) != ((2147483647 as i32))) {
                        ret = wlfw_wlan_hw_init_cfg_msg(r#priv, rf_subtype);
                        if ((ret) < ((0 as i32))) {
                            (0 as i32);
                            ipc_log_string(icnss_ipc_log_context, ((b"icnss2: Sending rf_subtype failed ret %d\n\0".as_ptr()) as *const u8), ret);
                        }
                    } else {
                        {
                            (0 as i32);
                            ipc_log_string(icnss_ipc_log_context, ((b"icnss2: Invalid rf subtype %d in DT\n\0".as_ptr()) as *const u8), (*(r#priv)).rf_subtype);
                        }
                    }
                }
                if (((((((((*(r#priv)).device_id) == ((((26448 as i32)) as u64)))) || ((((*(r#priv)).device_id) == ((((30544 as i32)) as u64)))))) || ((((*(r#priv)).device_id) == ((((34640 as i32)) as u64)))))) || ((((*(r#priv)).device_id) == ((((25680 as i32)) as u64))))) {
                    if (!((icnss_get_temperature(r#priv, (((&raw mut (temp))) as *mut i32))) != 0)) {
                        {
                            (0 as i32);
                            ipc_log_string(icnss_ipc_log_context, ((b"icnss2: Temperature: %d\n\0".as_ptr()) as *const u8), temp);
                        }
                        if ((temp) < ((5000 as i32))) {
                            icnss_set_wlan_en_delay(r#priv);
                        }
                    }
                    ret = wlfw_host_cap_send_sync(r#priv);
                    if ((ret) < ((0 as i32))) {
                        break '__lbl_cleanup_hw_poweroff;
                    }
                }
                if (((*(r#priv)).device_id) == ((((43981 as i32)) as u64))) {
                    if (!(!((*(r#priv)).msa_va).is_null())) {
                        {
                            { {
}
_printk(((b"%sicnss2: Invalid MSA address\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Invalid MSA address\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
                        }
                        ret = ((22 as i32)).wrapping_neg();
                        break '__lbl_cleanup_hw_poweroff;
                    }
                    ret = wlfw_msa_mem_info_send_sync_msg(r#priv);
                    if ((ret) < ((0 as i32))) {
                        ignore_assert = ((1 as i32)) != 0;
                        break '__lbl_cleanup_hw_poweroff;
                    }
                    ret = wlfw_msa_ready_send_sync_msg(r#priv);
                    if ((ret) < ((0 as i32))) {
                        ignore_assert = ((1 as i32)) != 0;
                        break '__lbl_cleanup_hw_poweroff;
                    }
                }
                if (((*(r#priv)).device_id) == ((((25680 as i32)) as u64))) {
                    icnss_hw_power_off(r#priv);
                }
                ret = wlfw_cap_send_sync_msg(r#priv);
                if ((ret) < ((0 as i32))) {
                    ignore_assert = ((1 as i32)) != 0;
                    break '__lbl_cleanup_hw_poweroff;
                }
                if (((((*(r#priv)).device_id) == ((((43981 as i32)) as u64)))) && (((((*(r#priv)).is_chain1_supported) as i32)) != 0)) {
                    ret = icnss_power_on_chain1_reg(r#priv);
                    if (ret) != 0 {
                        ignore_assert = ((1 as i32)) != 0;
                        break '__lbl_cleanup_hw_poweroff;
                    }
                }
                if (((((*(r#priv)).device_id) == ((((26448 as i32)) as u64)))) || ((((*(r#priv)).device_id) == ((((25680 as i32)) as u64))))) {
                    ret = icnss_hw_power_on(r#priv);
                    if (ret) != 0 {
                        break '__lbl_fail;
                    }
                }
                if (((((((((*(r#priv)).device_id) == ((((26448 as i32)) as u64)))) || ((((*(r#priv)).device_id) == ((((30544 as i32)) as u64)))))) || ((((*(r#priv)).device_id) == ((((34640 as i32)) as u64)))))) || ((((*(r#priv)).device_id) == ((((25680 as i32)) as u64))))) {
                    ret = wlfw_device_info_send_msg(r#priv);
                    if ((ret) < ((0 as i32))) {
                        ignore_assert = ((1 as i32)) != 0;
                        break '__lbl_cleanup_hw_poweroff;
                    }
                    if (((*((((&raw mut (*(r#priv)).shared_mem)) as *mut wlfw_shared_mem_client_info_v01)).wrapping_offset(((0 as i32)) as isize))).size) != 0 {
                        (*(r#priv)).fw_lpass_shared_mem_size = ((((*((((&raw mut (*(r#priv)).shared_mem)) as *mut wlfw_shared_mem_client_info_v01)).wrapping_offset(((0 as i32)) as isize))).size) as u64);
                    }
                    if (((*((((&raw mut (*(r#priv)).shared_mem)) as *mut wlfw_shared_mem_client_info_v01)).wrapping_offset(((0 as i32)) as isize))).pa_addr) != 0 {
                        (*(r#priv)).fw_lpass_shared_mem = dma_map_resource((((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device), ((*((((&raw mut (*(r#priv)).shared_mem)) as *mut wlfw_shared_mem_client_info_v01)).wrapping_offset(((0 as i32)) as isize))).pa_addr, (*(r#priv)).fw_lpass_shared_mem_size, (0 as u32), (0 as u64));
                        if (dma_mapping_error((((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device), (*(r#priv)).fw_lpass_shared_mem)) != 0 {
                            {
                                { {
}
_printk(((b"%sicnss2: DMA map failed for lpass shared mem address:0x%llx\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((*((((&raw mut (*(r#priv)).shared_mem)) as *mut wlfw_shared_mem_client_info_v01)).wrapping_offset(((0 as i32)) as isize))).pa_addr) };
                                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: DMA map failed for lpass shared mem address:0x%llx\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((*((((&raw mut (*(r#priv)).shared_mem)) as *mut wlfw_shared_mem_client_info_v01)).wrapping_offset(((0 as i32)) as isize))).pa_addr);
                            }
                            break '__lbl_cleanup_hw_poweroff;
                        }
                    }
                    (*(r#priv)).mem_base_va = devm_ioremap((((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device), (*(r#priv)).mem_base_pa, (((*(r#priv)).mem_base_size) as u64));
                    if (!(!((*(r#priv)).mem_base_va).is_null())) {
                        {
                            { {
}
_printk(((b"%sicnss2: Ioremap failed for bar address\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Ioremap failed for bar address\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
                        }
                        break '__lbl_cleanup_hw_poweroff;
                    }
                    {
                        (0 as i32);
                        ipc_log_string(icnss_ipc_log_context, ((b"icnss2: Non-Secured Bar Address pa: %pa, va: 0x%pK\n\0".as_ptr()) as *const u8), (((&raw mut (*(r#priv)).mem_base_pa)) as *mut u64), (*(r#priv)).mem_base_va);
                    }
                    if ((*(r#priv)).mhi_state_info_pa) != 0 {
                        (*(r#priv)).mhi_state_info_va = devm_ioremap((((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device), (*(r#priv)).mhi_state_info_pa, (4096 as u64));
                    }
                    if (!(!((*(r#priv)).mhi_state_info_va).is_null())) {
                        { {
}
_printk(((b"%sicnss2: Ioremap failed for MHI info address\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Ioremap failed for MHI info address\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
                    }
                    {
                        (0 as i32);
                        ipc_log_string(icnss_ipc_log_context, ((b"icnss2: MHI state info Address pa: %pa, va: 0x%pK\n\0".as_ptr()) as *const u8), (((&raw mut (*(r#priv)).mhi_state_info_pa)) as *mut u64), (*(r#priv)).mhi_state_info_va);
                    }
                }
                if (*(r#priv)).bdf_download_support {
                    icnss_wlfw_bdf_dnld_send_sync(r#priv, (((4 as i32)) as u32));
                    ret = icnss_wlfw_bdf_dnld_send_sync(r#priv, ((*(r#priv)).ctrl_params).bdf_type);
                    if ((ret) < ((0 as i32))) {
                        break '__lbl_cleanup_hw_poweroff;
                    }
                }
                if (((((*(r#priv)).device_id) == ((((30544 as i32)) as u64)))) || ((((*(r#priv)).device_id) == ((((34640 as i32)) as u64))))) {
                    ret = icnss_load_phy_ucode(r#priv);
                    if ((ret) < ((0 as i32))) {
                        {
                            { {
}
_printk(((b"%sicnss2: Phy ucode image loading failed, ret = %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Phy ucode image loading failed, ret = %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                        }
                        break '__lbl_cleanup_hw_poweroff;
                    }
                    ret = icnss_wlfw_phy_ucode_dnld_send_sync(r#priv);
                    if ((ret) < ((0 as i32))) {
                        {
                            { {
}
_printk(((b"%sicnss2: Phy ucode download to wlan fw failed, ret = %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Phy ucode download to wlan fw failed, ret = %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                        }
                        break '__lbl_cleanup_hw_poweroff;
                    }
                }
                if (*(r#priv)).fw_aux_uc_support {
                    ret = icnss_load_aux(r#priv);
                    if ((ret) < ((0 as i32))) {
                        {
                            { {
}
_printk(((b"%sicnss2: AUX image loading failed, ret = %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: AUX image loading failed, ret = %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                        }
                        break '__lbl_cleanup_hw_poweroff;
                    }
                    ret = icnss_wlfw_aux_dnld_send_sync(r#priv);
                    if ((ret) < ((0 as i32))) {
                        {
                            { {
}
_printk(((b"%sicnss2: AUX download to wlan fw failed, ret = %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: AUX download to wlan fw failed, ret = %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                        }
                        break '__lbl_cleanup_hw_poweroff;
                    }
                }
                if (((((((*(r#priv)).device_id) == ((((25680 as i32)) as u64)))) || ((((*(r#priv)).device_id) == ((((30544 as i32)) as u64)))))) || ((((*(r#priv)).device_id) == ((((34640 as i32)) as u64))))) {
                    ret = icnss_wlfw_qdss_dnld_send_sync(r#priv);
                    if ((ret) < ((0 as i32))) {
                        { {
}
_printk(((b"%sicnss2: Failed to download qdss config file, ret = %d\n\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8), ret) };
                        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Failed to download qdss config file, ret = %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                    }
                }
                if (((((((((((*(r#priv)).device_id) == ((((26448 as i32)) as u64)))) || ((((*(r#priv)).device_id) == ((((30544 as i32)) as u64)))))) || ((((*(r#priv)).device_id) == ((((34640 as i32)) as u64)))))) || ((((*(r#priv)).device_id) == ((((25680 as i32)) as u64)))))) && ((!((*(r#priv)).legacy_ipc_transport)))) {
                    if (!(((*(r#priv)).fw_soc_wake_ack_irq) != 0)) {
                        register_soc_wake_notif((((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device));
                    }
                    icnss_get_smp2p_info(r#priv, (((1 as i32)) as u32));
                    icnss_get_smp2p_info(r#priv, (((2 as i32)) as u32));
                }
                if (*(r#priv)).wpss_supported {
                    icnss_get_smp2p_info(r#priv, (0 as u32));
                }
                if (((*(r#priv)).device_id) == ((((43981 as i32)) as u64))) {
                    if (*(r#priv)).bdf_download_support {
                        ret = wlfw_cal_report_req(r#priv);
                        if ((ret) < ((0 as i32))) {
                            break '__lbl_cleanup_hw_poweroff;
                        }
                    }
                    wlfw_dynamic_feature_mask_send_sync_msg(r#priv, dynamic_feature_mask);
                }
                if (!(((*(r#priv)).fw_error_fatal_irq) != 0)) {
                    register_fw_error_notifications((((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device));
                }
                if (!(((*(r#priv)).fw_early_crash_irq) != 0)) {
                    register_early_crash_notifications((((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device));
                }
                if (*(r#priv)).psf_supported {
                    queue_work((*(r#priv)).soc_update_wq, (((&raw mut (*(r#priv)).soc_update_work)) as *mut work_struct));
                }
                return ret;
            } // label: cleanup_hw_poweroff
            icnss_hw_power_off(r#priv);
        } // label: fail
        {
            if (!(ignore_assert)) {
                {
                    { {
}
_printk(((b"%sicnss2: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (1540 as i32)) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (1540 as i32));
                }
                {
                    __kabi_asm_icnss2_main_6();
                    {
                        {
                        }
                        core::hint::unreachable_unchecked();
                    }
                }
            }
        }
    } // label: qmi_registered
    return ret;
    0 as i32
}

// source line 1545
unsafe extern "C" fn icnss_driver_event_server_exit(mut r#priv: *mut icnss_priv) -> i32 {
    if (!(!(r#priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    {
        { {
}
_printk(((b"%sicnss2: WLAN FW Service Disconnected: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8), (*(r#priv)).state) };
        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: WLAN FW Service Disconnected: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(r#priv)).state);
    }
    icnss_clear_server(r#priv);
    if (*(r#priv)).psf_supported {
        (*(r#priv)).last_updated_voltage = (0 as i32);
    }
    return (0 as i32);
}

// source line 1560
unsafe extern "C" fn icnss_call_driver_probe(mut r#priv: *mut icnss_priv) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut probe_cnt: i32 = 0 as i32;
    '__lbl_out: {
        ret = (0 as i32);
        probe_cnt = (0 as i32);
        if (((!(!((*(r#priv)).ops).is_null()))) || ((!(((*((*(r#priv)).ops)).probe).is_some())))) {
            return (0 as i32);
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            return ((22 as i32)).wrapping_neg();
        }
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2: Calling driver probe state: 0x%lx\n\0".as_ptr()) as *const u8), (*(r#priv)).state);
        }
        icnss_hw_power_on(r#priv);
        icnss_block_shutdown(((1 as i32)) != 0);
        '__kf_loop_1: while ((probe_cnt) < ((2 as i32))) {
            ret = (((*((*(r#priv)).ops)).probe).unwrap_unchecked())((((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device));
            { let __old = probe_cnt; let __nv = (__old).wrapping_add(1); probe_cnt = __nv; __old };
            if ((ret) != (((517 as i32)).wrapping_neg())) {
                break '__kf_loop_1;
            }
        }
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"%sicnss2: Driver probe failed: %d, state: 0x%lx, probe_cnt: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret, (*(r#priv)).state, probe_cnt) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Driver probe failed: %d, state: 0x%lx, probe_cnt: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret, (*(r#priv)).state, probe_cnt);
            }
            icnss_block_shutdown(((0 as i32)) != 0);
            break '__lbl_out;
        }
        icnss_block_shutdown(((0 as i32)) != 0);
        set_bit((((3 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
        return (0 as i32);
    } // label: out
    icnss_hw_power_off(r#priv);
    return ret;
    0 as i32
}

// source line 1606
unsafe extern "C" fn icnss_host_ramdump_dev_release(mut dev: *mut device) {
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"icnss2: free host ramdump device\n\0".as_ptr()) as *const u8));
    }
    kfree(((dev) as *const core::ffi::c_void));
}

// source line 1612
unsafe extern "C" fn icnss_get_wlan_str(mut r#type: u32) -> *const u8 {
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            return ((b"wlan_logs\0".as_ptr()) as *const u8);
        },
        1 => '__kf_sw_1: {
            return ((b"htc_credit\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"wmi_tx_cmp\0".as_ptr()) as *const u8);
        },
        3 => '__kf_sw_1: {
            return ((b"wmi_command_log\0".as_ptr()) as *const u8);
        },
        4 => '__kf_sw_1: {
            return ((b"wmi_event_log\0".as_ptr()) as *const u8);
        },
        5 => '__kf_sw_1: {
            return ((b"wmi_rx_event\0".as_ptr()) as *const u8);
        },
        6 => '__kf_sw_1: {
            return ((b"hal_soc\0".as_ptr()) as *const u8);
        },
        7 => '__kf_sw_1: {
            return ((b"gwlan_logging\0".as_ptr()) as *const u8);
        },
        8 => '__kf_sw_1: {
            return ((b"wmi_debug_log_info\0".as_ptr()) as *const u8);
        },
        9 => '__kf_sw_1: {
            return ((b"htc_credit_history_idx\0".as_ptr()) as *const u8);
        },
        10 => '__kf_sw_1: {
            return ((b"htc_credit_history_length\0".as_ptr()) as *const u8);
        },
        11 => '__kf_sw_1: {
            return ((b"wmi_tx_cmp_idx\0".as_ptr()) as *const u8);
        },
        12 => '__kf_sw_1: {
            return ((b"wmi_command_log_idx\0".as_ptr()) as *const u8);
        },
        13 => '__kf_sw_1: {
            return ((b"wmi_event_log_idx\0".as_ptr()) as *const u8);
        },
        14 => '__kf_sw_1: {
            return ((b"wmi_rx_event_idx\0".as_ptr()) as *const u8);
        },
        15 => '__kf_sw_1: {
            return ((b"hif_ce_desc_history_buff\0".as_ptr()) as *const u8);
        },
        16 => '__kf_sw_1: {
            return ((b"hang_event_data\0".as_ptr()) as *const u8);
        },
        17 => '__kf_sw_1: {
            return ((b"hif_ce_desc_hist\0".as_ptr()) as *const u8);
        },
        18 => '__kf_sw_1: {
            return ((b"hif_ce_count_max\0".as_ptr()) as *const u8);
        },
        19 => '__kf_sw_1: {
            return ((b"hif_ce_history_max\0".as_ptr()) as *const u8);
        },
        20 => '__kf_sw_1: {
            return ((b"hif_ce_only_for_crit\0".as_ptr()) as *const u8);
        },
        21 => '__kf_sw_1: {
            return ((b"hif_event_history\0".as_ptr()) as *const u8);
        },
        22 => '__kf_sw_1: {
            return ((b"hif_event_hist_max\0".as_ptr()) as *const u8);
        },
        23 => '__kf_sw_1: {
            return ((b"wbm_desc_rel_ring\0".as_ptr()) as *const u8);
        },
        24 => '__kf_sw_1: {
            return ((b"wbm_desc_rel_ring_handle\0".as_ptr()) as *const u8);
        },
        25 => '__kf_sw_1: {
            return ((b"tcl_cmd_ring\0".as_ptr()) as *const u8);
        },
        26 => '__kf_sw_1: {
            return ((b"tcl_cmd_ring_handle\0".as_ptr()) as *const u8);
        },
        27 => '__kf_sw_1: {
            return ((b"tcl_status_ring\0".as_ptr()) as *const u8);
        },
        28 => '__kf_sw_1: {
            return ((b"tcl_status_ring_handle\0".as_ptr()) as *const u8);
        },
        29 => '__kf_sw_1: {
            return ((b"reo_reinject_ring\0".as_ptr()) as *const u8);
        },
        30 => '__kf_sw_1: {
            return ((b"reo_reinject_ring_handle\0".as_ptr()) as *const u8);
        },
        31 => '__kf_sw_1: {
            return ((b"rx_rel_ring\0".as_ptr()) as *const u8);
        },
        32 => '__kf_sw_1: {
            return ((b"rx_rel_ring_handle\0".as_ptr()) as *const u8);
        },
        33 => '__kf_sw_1: {
            return ((b"reo_exception_ring\0".as_ptr()) as *const u8);
        },
        34 => '__kf_sw_1: {
            return ((b"reo_exception_ring_handle\0".as_ptr()) as *const u8);
        },
        35 => '__kf_sw_1: {
            return ((b"reo_cmd_ring\0".as_ptr()) as *const u8);
        },
        36 => '__kf_sw_1: {
            return ((b"reo_cmd_ring_handle\0".as_ptr()) as *const u8);
        },
        37 => '__kf_sw_1: {
            return ((b"reo_status_ring\0".as_ptr()) as *const u8);
        },
        38 => '__kf_sw_1: {
            return ((b"reo_status_ring_handle\0".as_ptr()) as *const u8);
        },
        39 => '__kf_sw_1: {
            return ((b"tcl_data_ring_0\0".as_ptr()) as *const u8);
        },
        40 => '__kf_sw_1: {
            return ((b"tcl_data_ring_0_handle\0".as_ptr()) as *const u8);
        },
        41 => '__kf_sw_1: {
            return ((b"tx_comp_ring_0\0".as_ptr()) as *const u8);
        },
        42 => '__kf_sw_1: {
            return ((b"tx_comp_ring_0_handle\0".as_ptr()) as *const u8);
        },
        43 => '__kf_sw_1: {
            return ((b"tcl_data_ring_1\0".as_ptr()) as *const u8);
        },
        44 => '__kf_sw_1: {
            return ((b"tcl_data_ring_1_handle\0".as_ptr()) as *const u8);
        },
        45 => '__kf_sw_1: {
            return ((b"tx_comp_ring_1\0".as_ptr()) as *const u8);
        },
        46 => '__kf_sw_1: {
            return ((b"tx_comp_ring_1_handle\0".as_ptr()) as *const u8);
        },
        47 => '__kf_sw_1: {
            return ((b"tcl_data_ring_2\0".as_ptr()) as *const u8);
        },
        48 => '__kf_sw_1: {
            return ((b"tcl_data_ring_2_handle\0".as_ptr()) as *const u8);
        },
        49 => '__kf_sw_1: {
            return ((b"tx_comp_ring_2\0".as_ptr()) as *const u8);
        },
        50 => '__kf_sw_1: {
            return ((b"tx_comp_ring_2_handle\0".as_ptr()) as *const u8);
        },
        51 => '__kf_sw_1: {
            return ((b"reo_dest_ring_0\0".as_ptr()) as *const u8);
        },
        52 => '__kf_sw_1: {
            return ((b"reo_dest_ring_0_handle\0".as_ptr()) as *const u8);
        },
        53 => '__kf_sw_1: {
            return ((b"reo_dest_ring_1\0".as_ptr()) as *const u8);
        },
        54 => '__kf_sw_1: {
            return ((b"reo_dest_ring_1_handle\0".as_ptr()) as *const u8);
        },
        55 => '__kf_sw_1: {
            return ((b"reo_dest_ring_2\0".as_ptr()) as *const u8);
        },
        56 => '__kf_sw_1: {
            return ((b"reo_dest_ring_2_handle\0".as_ptr()) as *const u8);
        },
        57 => '__kf_sw_1: {
            return ((b"reo_dest_ring_3\0".as_ptr()) as *const u8);
        },
        58 => '__kf_sw_1: {
            return ((b"reo_dest_ring_3_handle\0".as_ptr()) as *const u8);
        },
        59 => '__kf_sw_1: {
            return ((b"reo_dest_ring_4\0".as_ptr()) as *const u8);
        },
        60 => '__kf_sw_1: {
            return ((b"reo_dest_ring_4_handle\0".as_ptr()) as *const u8);
        },
        61 => '__kf_sw_1: {
            return ((b"reo_dest_ring_5\0".as_ptr()) as *const u8);
        },
        62 => '__kf_sw_1: {
            return ((b"reo_dest_ring_5_handle\0".as_ptr()) as *const u8);
        },
        63 => '__kf_sw_1: {
            return ((b"reo_dest_ring_6\0".as_ptr()) as *const u8);
        },
        64 => '__kf_sw_1: {
            return ((b"reo_dest_ring_6_handle\0".as_ptr()) as *const u8);
        },
        65 => '__kf_sw_1: {
            return ((b"reo_dest_ring_7\0".as_ptr()) as *const u8);
        },
        66 => '__kf_sw_1: {
            return ((b"reo_dest_ring_7_handle\0".as_ptr()) as *const u8);
        },
        67 => '__kf_sw_1: {
            return ((b"dp_pdev_0\0".as_ptr()) as *const u8);
        },
        68 => '__kf_sw_1: {
            return ((b"wlan_cfg_ctx\0".as_ptr()) as *const u8);
        },
        69 => '__kf_sw_1: {
            return ((b"dp_soc\0".as_ptr()) as *const u8);
        },
        70 => '__kf_sw_1: {
            return ((b"hal_rx_fst\0".as_ptr()) as *const u8);
        },
        71 => '__kf_sw_1: {
            return ((b"dp_fisa\0".as_ptr()) as *const u8);
        },
        72 => '__kf_sw_1: {
            return ((b"dp_fisa_hw_fse_table\0".as_ptr()) as *const u8);
        },
        73 => '__kf_sw_1: {
            return ((b"dp_fisa_sw_fse_table\0".as_ptr()) as *const u8);
        },
        74 => '__kf_sw_1: {
            return ((b"hif\0".as_ptr()) as *const u8);
        },
        75 => '__kf_sw_1: {
            return ((b"qdf_nbuf_history\0".as_ptr()) as *const u8);
        },
        76 => '__kf_sw_1: {
            return ((b"tcl_wbm_map_array\0".as_ptr()) as *const u8);
        },
        77 => '__kf_sw_1: {
            return ((b"rx_mac_buf_ring_0\0".as_ptr()) as *const u8);
        },
        78 => '__kf_sw_1: {
            return ((b"rx_mac_buf_ring_0_handle\0".as_ptr()) as *const u8);
        },
        79 => '__kf_sw_1: {
            return ((b"rx_mac_buf_ring_1\0".as_ptr()) as *const u8);
        },
        80 => '__kf_sw_1: {
            return ((b"rx_mac_buf_ring_1_handle\0".as_ptr()) as *const u8);
        },
        81 => '__kf_sw_1: {
            return ((b"rx_refill_buf_ring_0\0".as_ptr()) as *const u8);
        },
        82 => '__kf_sw_1: {
            return ((b"rx_refill_buf_ring_0_handle\0".as_ptr()) as *const u8);
        },
        83 => '__kf_sw_1: {
            return ((b"ce_0\0".as_ptr()) as *const u8);
        },
        84 => '__kf_sw_1: {
            return ((b"ce_0_src_ring\0".as_ptr()) as *const u8);
        },
        85 => '__kf_sw_1: {
            return ((b"ce_0_src_ring_ctx\0".as_ptr()) as *const u8);
        },
        86 => '__kf_sw_1: {
            return ((b"ce_1\0".as_ptr()) as *const u8);
        },
        87 => '__kf_sw_1: {
            return ((b"ce_1_status_ring\0".as_ptr()) as *const u8);
        },
        88 => '__kf_sw_1: {
            return ((b"ce_1_status_ring_ctx\0".as_ptr()) as *const u8);
        },
        89 => '__kf_sw_1: {
            return ((b"ce_1_dest_ring\0".as_ptr()) as *const u8);
        },
        90 => '__kf_sw_1: {
            return ((b"ce_1_dest_ring_ctx\0".as_ptr()) as *const u8);
        },
        91 => '__kf_sw_1: {
            return ((b"ce_2\0".as_ptr()) as *const u8);
        },
        92 => '__kf_sw_1: {
            return ((b"ce_2_status_ring\0".as_ptr()) as *const u8);
        },
        93 => '__kf_sw_1: {
            return ((b"ce_2_status_ring_ctx\0".as_ptr()) as *const u8);
        },
        94 => '__kf_sw_1: {
            return ((b"ce_2_dest_ring\0".as_ptr()) as *const u8);
        },
        95 => '__kf_sw_1: {
            return ((b"ce_2_dest_ring_ctx\0".as_ptr()) as *const u8);
        },
        96 => '__kf_sw_1: {
            return ((b"ce_3\0".as_ptr()) as *const u8);
        },
        97 => '__kf_sw_1: {
            return ((b"ce_3_src_ring\0".as_ptr()) as *const u8);
        },
        98 => '__kf_sw_1: {
            return ((b"ce_3_src_ring_ctx\0".as_ptr()) as *const u8);
        },
        99 => '__kf_sw_1: {
            return ((b"ce_4\0".as_ptr()) as *const u8);
        },
        100 => '__kf_sw_1: {
            return ((b"ce_4_src_ring\0".as_ptr()) as *const u8);
        },
        101 => '__kf_sw_1: {
            return ((b"ce_4_src_ring_ctx\0".as_ptr()) as *const u8);
        },
        102 => '__kf_sw_1: {
            return ((b"ce_5\0".as_ptr()) as *const u8);
        },
        103 => '__kf_sw_1: {
            return ((b"ce_6\0".as_ptr()) as *const u8);
        },
        104 => '__kf_sw_1: {
            return ((b"ce_7\0".as_ptr()) as *const u8);
        },
        105 => '__kf_sw_1: {
            return ((b"ce_7_status_ring\0".as_ptr()) as *const u8);
        },
        106 => '__kf_sw_1: {
            return ((b"ce_7_status_ring_ctx\0".as_ptr()) as *const u8);
        },
        107 => '__kf_sw_1: {
            return ((b"ce_7_dest_ring\0".as_ptr()) as *const u8);
        },
        108 => '__kf_sw_1: {
            return ((b"ce_7_dest_ring_ctx\0".as_ptr()) as *const u8);
        },
        109 => '__kf_sw_1: {
            return ((b"ce_8\0".as_ptr()) as *const u8);
        },
        110 => '__kf_sw_1: {
            return ((b"tcl_data_ring_3\0".as_ptr()) as *const u8);
        },
        111 => '__kf_sw_1: {
            return ((b"tcl_data_ring_3_handle\0".as_ptr()) as *const u8);
        },
        112 => '__kf_sw_1: {
            return ((b"tx_comp_ring_3\0".as_ptr()) as *const u8);
        },
        113 => '__kf_sw_1: {
            return ((b"tx_comp_ring_3_handle\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"unknown\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 1848
unsafe extern "C" fn icnss_do_host_ramdump(mut r#priv: *mut icnss_priv, mut ssr_entry: *mut cnss_ssr_driver_dump_entry, mut num_entries_loaded: u64) -> i32 {
    let mut seg: *mut qcom_dump_segment = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcom_dump_segment);
    let mut meta_info: *mut cnss_host_dump_meta_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_host_dump_meta_info);
    let mut head: list_head = core::mem::zeroed::<list_head>();
    let mut dev_ret: i32 = 0 as i32;
    let mut new_device: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut dump_type_id: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_put_device: {
        '__lbl_skip_host_dump: {
            dev_ret = ((1 as i32)).wrapping_neg();
            ret = (0 as i32);
            if (!(dump_enabled())) {
                {
                    { {
}
_printk(((b"%sicnss2: Dump collection is not enabled\n\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8)) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Dump collection is not enabled\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
                }
                return ret;
            }
            meta_info = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((1384u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((1384u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut cnss_host_dump_meta_info);
            if (!(!(meta_info).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            new_device = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kmalloc_array_noprof((((1 as i32)) as u64), (824u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kmalloc_array_noprof((((1 as i32)) as u64), (824u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut device);
            if (!(!(new_device).is_null())) {
                {
                    { {
}
_printk(((b"%sicnss2: Failed to alloc device mem\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Failed to alloc device mem\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
                }
                kfree(((meta_info) as *const core::ffi::c_void));
                return ((12 as i32)).wrapping_neg();
            }
            (*(new_device)).release = Some(icnss_host_ramdump_dev_release);
            device_initialize(new_device);
            dev_set_name(new_device, ((b"wlan_driver\0".as_ptr()) as *const u8));
            dev_ret = device_add(new_device);
            if (dev_ret) != 0 {
                {
                    { {
}
_printk(((b"%sicnss2: Failed to add new device\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Failed to add new device\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
                }
                break '__lbl_put_device;
            }
            INIT_LIST_HEAD((((&raw mut (head))) as *mut list_head));
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u64)) < (num_entries_loaded))) { break '__kf_loop_1; }
                    ((*((((&raw mut (*(meta_info)).entry)) as *mut icnss_dump_entry)).wrapping_offset((i) as isize))).r#type = ((1 as i32)).wrapping_neg();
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
                        {
                            { {
}
_printk(((b"%sicnss2: Failed to alloc seg entry %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), i) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Failed to alloc seg entry %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), i);
                        }
                        continue '__kf_loop_1;
                    }
                    (*(seg)).va = ((*(ssr_entry).wrapping_offset((i) as isize))).buffer_pointer;
                    (*(seg)).da = ((((*(ssr_entry).wrapping_offset((i) as isize))).buffer_pointer) as u64);
                    (*(seg)).size = ((*(ssr_entry).wrapping_offset((i) as isize))).buffer_size;
                    {
                        dump_type_id = (0 as u32);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = dump_type_id; let __nv = (__old).wrapping_add(1); dump_type_id = __nv; __old }; }
                            if !(((dump_type_id) < ((((114 as i32)) as u32)))) { break '__kf_loop_2; }
                            if ((strcmp((((((&raw mut ((*(ssr_entry).wrapping_offset((i) as isize))).region_name)) as *mut u8)) as *const u8), icnss_get_wlan_str(dump_type_id))) == ((0 as i32))) {
                                ((*((((&raw mut (*(meta_info)).entry)) as *mut icnss_dump_entry)).wrapping_offset((i) as isize))).r#type = ((dump_type_id) as i32);
                            }
                        }
                    }
                    ((*((((&raw mut (*(meta_info)).entry)) as *mut icnss_dump_entry)).wrapping_offset((i) as isize))).entry_start = ((((i).wrapping_add((1 as i32)))) as u32);
                    { let __lp = ((&raw mut ((*((((&raw mut (*(meta_info)).entry)) as *mut icnss_dump_entry)).wrapping_offset((i) as isize))).entry_num)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    list_add_tail((((&raw mut (*(seg)).node)) as *mut list_head), (((&raw mut (head))) as *mut list_head));
                }
            }
            seg = (({ { let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__5 = _kmalloc_array_noprof((((1 as i32)) as u64), (48u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__5 = _kmalloc_array_noprof((((1 as i32)) as u64), (48u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__5 } }) as *mut qcom_dump_segment);
            if (!(!(seg).is_null())) {
                {
                    { {
}
_printk(((b"%sicnss2: %s: Failed to allocate mem for host dump seg\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((b"icnss_do_host_ramdump\0".as_ptr()) as *const u8)) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: %s: Failed to allocate mem for host dump seg\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((b"icnss_do_host_ramdump\0".as_ptr()) as *const u8));
                }
                break '__lbl_skip_host_dump;
            }
            (*(meta_info)).magic = (((1464615246 as i32)) as u32);
            (*(meta_info)).version = (0 as u32);
            (*(meta_info)).chipset = (((*(r#priv)).device_id) as u32);
            (*(meta_info)).total_entries = ((num_entries_loaded) as u32);
            (*(seg)).va = ((meta_info) as *mut core::ffi::c_void);
            (*(seg)).da = ((meta_info) as u64);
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
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"icnss2: host ramdump result %d\n\0".as_ptr()) as *const u8), ret);
    }
    kfree(((meta_info) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 1955
unsafe extern "C" fn icnss_collect_host_dump_info(mut r#priv: *mut icnss_priv) {
    let mut ssr_entry: *mut cnss_ssr_driver_dump_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_ssr_driver_dump_entry);
    let mut num_entries_loaded: u64 = 0 as u64;
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut x: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        num_entries_loaded = (0 as u64);
        dev = (((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device);
        x = (0 as i32);
        ret = ((1 as i32)).wrapping_neg();
        ssr_entry = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof((5472 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof((5472 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut cnss_ssr_driver_dump_entry);
        if (!(!(ssr_entry).is_null())) {
            {
                { {
}
_printk(((b"%sicnss2: ssr_entry malloc failed\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: ssr_entry malloc failed\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
            }
            return;
        }
        if ((!((*(r#priv)).ops).is_null()) && (((*((*(r#priv)).ops)).collect_driver_dump).is_some())) {
            ret = (((*((*(r#priv)).ops)).collect_driver_dump).unwrap_unchecked())(dev, ssr_entry, (((&raw mut (num_entries_loaded))) as *mut u64));
            if (ret) != 0 {
                kfree(((ssr_entry) as *const core::ffi::c_void));
                break '__lbl_out;
            }
            {
                x = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = x; let __nv = (__old).wrapping_add(1); x = __nv; __old }; }
                    if !(((((x) as u64)) < (num_entries_loaded))) { break '__kf_loop_1; }
                    {
                        (0 as i32);
                        ipc_log_string(icnss_ipc_log_long_context, ((b"icnss2: Idx:%d, ptr: %p, name: %s, size: %zu\n\0".as_ptr()) as *const u8), x, ((*(ssr_entry).wrapping_offset((x) as isize))).buffer_pointer, (((&raw mut ((*(ssr_entry).wrapping_offset((x) as isize))).region_name)) as *mut u8), ((*(ssr_entry).wrapping_offset((x) as isize))).buffer_size);
                    }
                }
            }
            icnss_do_host_ramdump(r#priv, ssr_entry, num_entries_loaded);
            kfree(((ssr_entry) as *const core::ffi::c_void));
            return;
        }
    } // label: out
    {
        { {
}
_printk(((b"%sicnss2: Host SSR elf dump collection feature disabled\n\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8)) };
        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Host SSR elf dump collection feature disabled\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
    }
}

// source line 1998
unsafe extern "C" fn icnss_call_driver_shutdown(mut r#priv: *mut icnss_priv) -> i32 {
    '__lbl_out: {
        if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            break '__lbl_out;
        }
        if (((!(!((*(r#priv)).ops).is_null()))) || ((!(((*((*(r#priv)).ops)).shutdown).is_some())))) {
            break '__lbl_out;
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((11 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((11 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            break '__lbl_out;
        }
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2: Calling driver shutdown state: 0x%lx\n\0".as_ptr()) as *const u8), (*(r#priv)).state);
        }
        memset((((((&raw mut (print_optimize))) as *mut icnss_print_optimize)) as *mut core::ffi::c_void), (0 as i32), (8u64));
        (((*((*(r#priv)).ops)).shutdown).unwrap_unchecked())((((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device));
        set_bit((((11 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
    } // label: out
    return (0 as i32);
    0 as i32
}

// source line 2019
unsafe extern "C" fn icnss_pd_restart_complete(mut r#priv: *mut icnss_priv) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        '__lbl_out_power_off: {
            '__lbl_call_probe: {
                ret = (0 as i32);
                icnss_pm_relax(r#priv);
                icnss_collect_host_dump_info(r#priv);
                icnss_call_driver_shutdown(r#priv);
                clear_bit((((18 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
                clear_bit((((15 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
                clear_bit((((9 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
                clear_bit((((26 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
                (*(r#priv)).early_crash_ind = ((0 as i32)) != 0;
                (*(r#priv)).is_ssr = ((0 as i32)) != 0;
                if (((!(!((*(r#priv)).ops).is_null()))) || ((!(((*((*(r#priv)).ops)).reinit).is_some())))) {
                    break '__lbl_out;
                }
                if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((13 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((13 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                    {
                        { {
}
_printk(((b"%sicnss2: FW is in bad state, state: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (*(r#priv)).state) };
                        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: FW is in bad state, state: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(r#priv)).state);
                    }
                    break '__lbl_out;
                }
                if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                    break '__lbl_call_probe;
                }
                {
                    (0 as i32);
                    ipc_log_string(icnss_ipc_log_context, ((b"icnss2: Calling driver reinit state: 0x%lx\n\0".as_ptr()) as *const u8), (*(r#priv)).state);
                }
                icnss_hw_power_on(r#priv);
                icnss_block_shutdown(((1 as i32)) != 0);
                memset((((((&raw mut (print_optimize))) as *mut icnss_print_optimize)) as *mut core::ffi::c_void), (0 as i32), (8u64));
                ret = (((*((*(r#priv)).ops)).reinit).unwrap_unchecked())((((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device));
                if ((ret) < ((0 as i32))) {
                    {
                        { {
}
_printk(((b"%sicnss2: fatal: Driver reinit failed: %d, state: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret, (*(r#priv)).state) };
                        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: fatal: Driver reinit failed: %d, state: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret, (*(r#priv)).state);
                    }
                    if (!((*(r#priv)).allow_recursive_recovery)) {
                        {
                            {
                                { {
}
_printk(((b"%sicnss2: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (2059 as i32)) };
                                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (2059 as i32));
                            }
                            {
                                __kabi_asm_icnss2_main_7();
                                {
                                    {
                                    }
                                    core::hint::unreachable_unchecked();
                                }
                            }
                        }
                    }
                    icnss_block_shutdown(((0 as i32)) != 0);
                    break '__lbl_out_power_off;
                }
                icnss_block_shutdown(((0 as i32)) != 0);
                clear_bit((((11 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
                return (0 as i32);
            } // label: call_probe
            return icnss_call_driver_probe(r#priv);
        } // label: out_power_off
        icnss_hw_power_off(r#priv);
    } // label: out
    return ret;
    0 as i32
}

// source line 2079
unsafe extern "C" fn icnss_driver_event_fw_ready_ind(mut r#priv: *mut icnss_priv, mut data: *mut core::ffi::c_void, mut cold_boot: bool) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        ret = (0 as i32);
        if (!(!(r#priv).is_null())) {
            return ((19 as i32)).wrapping_neg();
        }
        icnss_timer_delete((((&raw mut (*(r#priv)).recovery_timer)) as *mut timer_list));
        set_bit((((2 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
        clear_bit((((16 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
        atomic_set((((&raw mut (*(r#priv)).soc_wake_ref_count)) as *mut atomic_t), (0 as i32));
        if (((*(r#priv)).device_id) == ((((26448 as i32)) as u64))) {
            icnss_free_qdss_mem(r#priv);
        }
        {
            { {
}
_printk(((b"%sicnss2: WLAN FW is ready: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8), (*(r#priv)).state) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: WLAN FW is ready: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(r#priv)).state);
        }
        if (!((((((*(r#priv)).device_id) == ((((30544 as i32)) as u64)))) || ((((*(r#priv)).device_id) == ((((34640 as i32)) as u64))))))) {
            icnss_hw_power_off(r#priv);
        } else {
            if cold_boot {
                icnss_hw_power_off(r#priv);
            }
        }
        if (!(!((*(r#priv)).pdev).is_null())) {
            {
                { {
}
_printk(((b"%sicnss2: Device is not ready\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Device is not ready\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
            }
            ret = ((19 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        if ((((((*(r#priv)).is_slate_rfa) as i32)) != 0) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((24 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((24 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            icnss_send_wlan_boot_complete();
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((9 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((9 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            ret = icnss_pd_restart_complete(r#priv);
        } else {
            if (*(r#priv)).wpss_supported {
                icnss_setup_dms_mac(r#priv);
            }
            ret = icnss_call_driver_probe(r#priv);
        }
        icnss_vreg_unvote(r#priv);
    } // label: out
    return ret;
    0 as i32
}

// source line 2129
unsafe extern "C" fn icnss_driver_event_fw_init_done(mut r#priv: *mut icnss_priv, mut data: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (!(!(r#priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    {
        { {
}
_printk(((b"%sicnss2: WLAN FW Initialization done: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8), (*(r#priv)).state) };
        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: WLAN FW Initialization done: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(r#priv)).state);
    }
    if (((*(r#priv)).device_id) == ((((26448 as i32)) as u64))) {
        ret = icnss_wlfw_qdss_dnld_send_sync(r#priv);
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"%sicnss2: Failed to download qdss config file for WCN6750, ret = %d\n\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8), ret) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Failed to download qdss config file for WCN6750, ret = %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
        }
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((21 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((21 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        mod_timer((((&raw mut (*(r#priv)).recovery_timer)) as *mut timer_list), ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(msecs_to_jiffies((((40000 as i32)) as u32)))));
        ret = wlfw_wlan_mode_send_sync_msg(r#priv, (7 as i32));
    } else {
        icnss_driver_event_fw_ready_ind(r#priv, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), ((0 as i32)) != 0);
    }
    return ret;
}

// source line 2157
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_free_qdss_mem(mut r#priv: *mut icnss_priv) {
    let mut pdev: *mut platform_device = (*(r#priv)).pdev;
    let mut qdss_mem: *mut icnss_fw_mem = (((&raw mut (*(r#priv)).qdss_mem)) as *mut icnss_fw_mem);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(r#priv)).qdss_mem_seg_len))) { break '__kf_loop_1; }
            if ((!(((*(qdss_mem).wrapping_offset((i) as isize))).va).is_null()) && ((((*(qdss_mem).wrapping_offset((i) as isize))).size) != 0)) {
                {
                    (0 as i32);
                    ipc_log_string(icnss_ipc_log_context, ((b"icnss2: Freeing memory for QDSS: pa: %pa, size: 0x%zx, type: %u\n\0".as_ptr()) as *const u8), (((&raw mut ((*(qdss_mem).wrapping_offset((i) as isize))).pa)) as *mut u64), ((*(qdss_mem).wrapping_offset((i) as isize))).size, ((*(qdss_mem).wrapping_offset((i) as isize))).r#type);
                }
                dma_free_coherent((((&raw mut (*(pdev)).dev)) as *mut device), ((*(qdss_mem).wrapping_offset((i) as isize))).size, ((*(qdss_mem).wrapping_offset((i) as isize))).va, ((*(qdss_mem).wrapping_offset((i) as isize))).pa);
                ((*(qdss_mem).wrapping_offset((i) as isize))).va = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                ((*(qdss_mem).wrapping_offset((i) as isize))).pa = (0 as u64);
                ((*(qdss_mem).wrapping_offset((i) as isize))).size = (0 as u64);
                ((*(qdss_mem).wrapping_offset((i) as isize))).r#type = (0 as u32);
            }
        }
    }
    (*(r#priv)).qdss_mem_seg_len = (0 as u32);
}

// source line 2180
unsafe extern "C" fn icnss_alloc_qdss_mem(mut r#priv: *mut icnss_priv) -> i32 {
    let mut pdev: *mut platform_device = (*(r#priv)).pdev;
    let mut qdss_mem: *mut icnss_fw_mem = (((&raw mut (*(r#priv)).qdss_mem)) as *mut icnss_fw_mem);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(r#priv)).qdss_mem_seg_len))) { break '__kf_loop_1; }
            if (((!(!(((*(qdss_mem).wrapping_offset((i) as isize))).va).is_null()))) && ((((*(qdss_mem).wrapping_offset((i) as isize))).size) != 0)) {
                ((*(qdss_mem).wrapping_offset((i) as isize))).va = dma_alloc_coherent((((&raw mut (*(pdev)).dev)) as *mut device), ((*(qdss_mem).wrapping_offset((i) as isize))).size, (((&raw mut ((*(qdss_mem).wrapping_offset((i) as isize))).pa)) as *mut u64), (3264 as u32));
                if (!(!(((*(qdss_mem).wrapping_offset((i) as isize))).va).is_null())) {
                    {
                        { {
}
_printk(((b"%sicnss2: Failed to allocate QDSS memory for FW, size: 0x%zx, type: %u, chuck-ID: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((*(qdss_mem).wrapping_offset((i) as isize))).size, ((*(qdss_mem).wrapping_offset((i) as isize))).r#type, i) };
                        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Failed to allocate QDSS memory for FW, size: 0x%zx, type: %u, chuck-ID: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((*(qdss_mem).wrapping_offset((i) as isize))).size, ((*(qdss_mem).wrapping_offset((i) as isize))).r#type, i);
                    }
                    break '__kf_loop_1;
                }
            }
        }
    }
    if ((((i) as u32)) < ((*(r#priv)).qdss_mem_seg_len)) {
        {
            j = i;
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                if !(((((j) as u32)) < ((*(r#priv)).qdss_mem_seg_len))) { break '__kf_loop_2; }
                ((*(qdss_mem).wrapping_offset((j) as isize))).r#type = (0 as u32);
                ((*(qdss_mem).wrapping_offset((j) as isize))).size = (0 as u64);
            }
        }
        (*(r#priv)).qdss_mem_seg_len = ((i) as u32);
    }
    return (0 as i32);
}

// source line 2214
unsafe extern "C" fn icnss_qdss_trace_req_mem_hdlr(mut r#priv: *mut icnss_priv) -> i32 {
    let mut ret: i32 = (0 as i32);
    ret = icnss_alloc_qdss_mem(r#priv);
    if ((ret) < ((0 as i32))) {
        return ret;
    }
    return wlfw_qdss_trace_mem_info_send_sync(r#priv);
}

// source line 2225
unsafe extern "C" fn icnss_qdss_trace_pa_to_va(mut fw_mem: *mut icnss_fw_mem, mut mem_seg_len: u32, mut pa: u64, mut size: u32, mut seg_id: *mut i32) -> *mut core::ffi::c_void {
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
    (*(seg_id)) = i;
    return va;
}

// source line 2254
unsafe extern "C" fn icnss_qdss_trace_save_hdlr(mut r#priv: *mut icnss_priv, mut data: *mut core::ffi::c_void) -> i32 {
    let mut event_data: *mut icnss_qmi_event_qdss_trace_save_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_qmi_event_qdss_trace_save_data);
    let mut qdss_mem: *mut icnss_fw_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_fw_mem);
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut va: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut pa: u64 = 0 as u64;
    let mut size: u32 = 0 as u32;
    let mut fw_mem_seg_len: u32 = 0 as u32;
    let mut seg_id: i32 = 0 as i32;
    let mut fw_mem_seg_data: icnss_fw_mem = core::mem::zeroed::<icnss_fw_mem>();
    let mut fw_mem_seg: *mut icnss_fw_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_fw_mem);
    '__lbl_invalid_mem_save: {
        event_data = ((data) as *mut icnss_qmi_event_qdss_trace_save_data);
        qdss_mem = (((&raw mut (*(r#priv)).qdss_mem)) as *mut icnss_fw_mem);
        ret = (0 as i32);
        va = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        seg_id = (0 as i32);
        fw_mem_seg = (((&raw mut (fw_mem_seg_data))) as *mut icnss_fw_mem);
        match (((*(event_data)).mem_type) as i128) {
            1 => '__kf_sw_1: {
                ((*(fw_mem_seg).wrapping_offset(((0 as i32)) as isize))).pa = (*(r#priv)).msa_pa;
                ((*(fw_mem_seg).wrapping_offset(((0 as i32)) as isize))).va = (*(r#priv)).msa_va;
                ((*(fw_mem_seg).wrapping_offset(((0 as i32)) as isize))).size = (((*(r#priv)).msa_mem_size) as u64);
                fw_mem_seg_len = (((1 as i32)) as u32);
                break '__kf_sw_1;
            },
            6 => '__kf_sw_1: {
                if (!(((*(r#priv)).qdss_mem_seg_len) != 0)) {
                    break '__lbl_invalid_mem_save;
                }
                fw_mem_seg = (((&raw mut (*(r#priv)).qdss_mem)) as *mut icnss_fw_mem);
                fw_mem_seg_len = (*(r#priv)).qdss_mem_seg_len;
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                break '__lbl_invalid_mem_save;
            },
        }
        if (((*(event_data)).mem_seg_len) == ((0 as u32))) {
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(r#priv)).qdss_mem_seg_len))) { break '__kf_loop_2; }
                    ret = icnss_genl_send_msg(((*(qdss_mem).wrapping_offset((i) as isize))).va, (((1 as i32)) as u8), (((&raw mut (*(event_data)).file_name)) as *mut u8), ((((*(qdss_mem).wrapping_offset((i) as isize))).size) as u32));
                    if ((ret) < ((0 as i32))) {
                        {
                            { {
}
_printk(((b"%sicnss2: Fail to save QDSS data: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Fail to save QDSS data: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                        }
                        break '__kf_loop_2;
                    }
                }
            }
        } else {
            {
                i = (0 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(event_data)).mem_seg_len))) { break '__kf_loop_3; }
                    pa = ((*((((&raw mut (*(event_data)).mem_seg)) as *mut icnss_mem_seg)).wrapping_offset((i) as isize))).addr;
                    size = ((*((((&raw mut (*(event_data)).mem_seg)) as *mut icnss_mem_seg)).wrapping_offset((i) as isize))).size;
                    va = icnss_qdss_trace_pa_to_va(fw_mem_seg, fw_mem_seg_len, pa, size, (((&raw mut (seg_id))) as *mut i32));
                    if (!(!(va).is_null())) {
                        {
                            { {
}
_printk(((b"%sicnss2: Fail to find matching va for pa %pa\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (((&raw mut (pa))) as *mut u64)) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Fail to find matching va for pa %pa\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (pa))) as *mut u64));
                        }
                        ret = ((22 as i32)).wrapping_neg();
                        break '__kf_loop_3;
                    }
                    ret = icnss_genl_send_msg(va, (((1 as i32)) as u8), (((&raw mut (*(event_data)).file_name)) as *mut u8), size);
                    if ((ret) < ((0 as i32))) {
                        {
                            { {
}
_printk(((b"%sicnss2: Fail to save QDSS data: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Fail to save QDSS data: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                        }
                        break '__kf_loop_3;
                    }
                }
            }
        }
        kfree(((data) as *const core::ffi::c_void));
        return ret;
    } // label: invalid_mem_save
    {
        { {
}
_printk(((b"%sicnss2: FW Mem type %d not allocated. Invalid save request\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (*(event_data)).mem_type) };
        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: FW Mem type %d not allocated. Invalid save request\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(event_data)).mem_type);
    }
    kfree(((data) as *const core::ffi::c_void));
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 2332
#[inline(always)]
unsafe extern "C" fn icnss_atomic_dec_if_greater_one(mut v: *mut atomic_t) -> i32 {
    let mut dec: i32 = 0 as i32;
    let mut c: i32 = atomic_read(((v) as *const atomic_t));
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            dec = ((c).wrapping_sub((1 as i32)));
            if core::hint::unlikely(((dec) < ((1 as i32)))) {
                break '__kf_loop_1;
            }
        }
        if !((!(atomic_try_cmpxchg(v, (((&raw mut (c))) as *mut i32), dec)))) { break '__kf_loop_1; }
    }
    return dec;
}

// source line 2345
unsafe extern "C" fn icnss_qdss_trace_req_data_hdlr(mut r#priv: *mut icnss_priv, mut data: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut event_data: *mut icnss_qmi_event_qdss_trace_save_data = ((data) as *mut icnss_qmi_event_qdss_trace_save_data);
    if (!(!(r#priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    if (!(!(data).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    ret = icnss_wlfw_qdss_data_send_sync(r#priv, (((&raw mut (*(event_data)).file_name)) as *mut u8), (*(event_data)).total_size);
    kfree(((data) as *const core::ffi::c_void));
    return ret;
}

// source line 2364
unsafe extern "C" fn icnss_event_soc_wake_request(mut r#priv: *mut icnss_priv, mut data: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (!(!(r#priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    if atomic_inc_not_zero((((&raw mut (*(r#priv)).soc_wake_ref_count)) as *mut atomic_t)) {
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_soc_wake_context, ((b"icnss2: SOC awake after posting work, Ref count: %d\0".as_ptr()) as *const u8), atomic_read((((((&raw mut (*(r#priv)).soc_wake_ref_count)) as *mut atomic_t)) as *const atomic_t)));
        }
        return (0 as i32);
    }
    if (*(r#priv)).legacy_ipc_transport {
        ret = wlfw_send_soc_wake_msg(r#priv, (0 as i32));
    } else {
        ret = icnss_send_smp2p(r#priv, (((4 as i32)) as u32), (((1 as i32)) as u32));
    }
    if (!((ret) != 0)) {
        atomic_inc((((&raw mut (*(r#priv)).soc_wake_ref_count)) as *mut atomic_t));
    }
    return ret;
}

// source line 2388
unsafe extern "C" fn icnss_event_soc_wake_release(mut r#priv: *mut icnss_priv, mut data: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (!(!(r#priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    if (atomic_dec_if_positive((((&raw mut (*(r#priv)).soc_wake_ref_count)) as *mut atomic_t))) != 0 {
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_soc_wake_context, ((b"icnss2: Wake release not called. Ref count: %d\0".as_ptr()) as *const u8), atomic_read((((((&raw mut (*(r#priv)).soc_wake_ref_count)) as *mut atomic_t)) as *const atomic_t)));
        }
        return (0 as i32);
    }
    if (*(r#priv)).legacy_ipc_transport {
        ret = wlfw_send_soc_wake_msg(r#priv, (1 as i32));
    } else {
        ret = icnss_send_smp2p(r#priv, (((5 as i32)) as u32), (((1 as i32)) as u32));
    }
    return ret;
}

// source line 2410
unsafe extern "C" fn icnss_driver_event_register_driver(mut r#priv: *mut icnss_priv, mut data: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut probe_cnt: i32 = 0 as i32;
    '__lbl_out: {
        '__lbl_power_off: {
            ret = (0 as i32);
            probe_cnt = (0 as i32);
            if !((*(r#priv)).ops).is_null() {
                return ((17 as i32)).wrapping_neg();
            }
            (*(r#priv)).ops = ((data) as *mut icnss_driver_ops);
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(r#priv)).ctrl_params).quirks)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut ((*(r#priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut ((*(r#priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                set_bit((((2 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
            }
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((13 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((13 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                {
                    { {
}
_printk(((b"%sicnss2: FW is in bad state, state: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (*(r#priv)).state) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: FW is in bad state, state: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(r#priv)).state);
                }
                return ((19 as i32)).wrapping_neg();
            }
            if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                {
                    (0 as i32);
                    ipc_log_string(icnss_ipc_log_context, ((b"icnss2: FW is not ready yet, state: 0x%lx\n\0".as_ptr()) as *const u8), (*(r#priv)).state);
                }
                break '__lbl_out;
            }
            ret = icnss_hw_power_on(r#priv);
            if (ret) != 0 {
                break '__lbl_out;
            }
            icnss_block_shutdown(((1 as i32)) != 0);
            '__kf_loop_1: while ((probe_cnt) < ((2 as i32))) {
                ret = (((*((*(r#priv)).ops)).probe).unwrap_unchecked())((((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device));
                { let __old = probe_cnt; let __nv = (__old).wrapping_add(1); probe_cnt = __nv; __old };
                if ((ret) != (((517 as i32)).wrapping_neg())) {
                    break '__kf_loop_1;
                }
            }
            if (ret) != 0 {
                {
                    { {
}
_printk(((b"%sicnss2: Driver probe failed: %d, state: 0x%lx, probe_cnt: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret, (*(r#priv)).state, probe_cnt) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Driver probe failed: %d, state: 0x%lx, probe_cnt: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret, (*(r#priv)).state, probe_cnt);
                }
                icnss_block_shutdown(((0 as i32)) != 0);
                break '__lbl_power_off;
            }
            icnss_block_shutdown(((0 as i32)) != 0);
            set_bit((((3 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
            return (0 as i32);
        } // label: power_off
        icnss_hw_power_off(r#priv);
    } // label: out
    return ret;
    0 as i32
}

// source line 2465
unsafe extern "C" fn icnss_driver_event_unregister_driver(mut r#priv: *mut icnss_priv, mut data: *mut core::ffi::c_void) -> i32 {
    '__lbl_out: {
        if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            (*(r#priv)).ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_driver_ops);
            break '__lbl_out;
        }
        set_bit((((14 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
        icnss_block_shutdown(((1 as i32)) != 0);
        if !((*(r#priv)).ops).is_null() {
            (((*((*(r#priv)).ops)).remove).unwrap_unchecked())((((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device));
        }
        icnss_block_shutdown(((0 as i32)) != 0);
        clear_bit((((14 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
        clear_bit((((3 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
        (*(r#priv)).ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_driver_ops);
        icnss_hw_power_off(r#priv);
    } // label: out
    return (0 as i32);
    0 as i32
}

// source line 2493
unsafe extern "C" fn icnss_fw_crashed(mut r#priv: *mut icnss_priv, mut event_data: *mut icnss_event_pd_service_down_data) -> i32 {
    let mut fw_down_data: icnss_uevent_fw_down_data = { let mut __init: icnss_uevent_fw_down_data = core::mem::zeroed();
__init.crashed = ((0 as i32)) != 0;
__init };
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"icnss2: FW crashed, state: 0x%lx\n\0".as_ptr()) as *const u8), (*(r#priv)).state);
    }
    set_bit((((9 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
    icnss_pm_stay_awake(r#priv);
    if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        clear_bit((((2 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
        (fw_down_data).crashed = ((1 as i32)) != 0;
        icnss_call_driver_uevent(r#priv, (((1 as i32)) as u32), (((((&raw mut (fw_down_data))) as *mut icnss_uevent_fw_down_data)) as *mut core::ffi::c_void));
    }
    if ((!(event_data).is_null()) && (((((*(event_data)).fw_rejuvenate) as i32)) != 0)) {
        wlfw_rejuvenate_ack_send_sync_msg(r#priv);
    }
    return (0 as i32);
}

// source line 2519
unsafe extern "C" fn icnss_update_hang_event_data(mut r#priv: *mut icnss_priv, mut hang_data: *mut icnss_uevent_hang_data) -> i32 {
    if (!(!((*(r#priv)).hang_event_data_va).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(r#priv)).hang_event_data = { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = kmemdup_noprof((((*(r#priv)).hang_event_data_va) as *const core::ffi::c_void), (((*(r#priv)).hang_event_data_len) as u64), (2080 as u32));
    {
    }
} else {
    _res = kmemdup_noprof((((*(r#priv)).hang_event_data_va) as *const core::ffi::c_void), (((*(r#priv)).hang_event_data_len) as u64), (2080 as u32));
}
_res } };
    if (!(!((*(r#priv)).hang_event_data).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(hang_data)).hang_event_data = (*(r#priv)).hang_event_data;
    (*(hang_data)).hang_event_data_len = (*(r#priv)).hang_event_data_len;
    return (0 as i32);
}

// source line 2538
unsafe extern "C" fn icnss_send_hang_event_data(mut r#priv: *mut icnss_priv) -> i32 {
    let mut hang_data: icnss_uevent_hang_data = { let mut __init: icnss_uevent_hang_data = core::mem::zeroed();
__init.hang_event_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
    let mut ret: i32 = (255 as i32);
    if (*(r#priv)).early_crash_ind {
        ret = icnss_update_hang_event_data(r#priv, (((&raw mut (hang_data))) as *mut icnss_uevent_hang_data));
        if (ret) != 0 {
            { {
}
_printk(((b"%sicnss2: Unable to allocate memory for Hang event data\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Unable to allocate memory for Hang event data\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
    }
    icnss_call_driver_uevent(r#priv, (((2 as i32)) as u32), (((((&raw mut (hang_data))) as *mut icnss_uevent_hang_data)) as *mut core::ffi::c_void));
    if (!((ret) != 0)) {
        kfree((((*(r#priv)).hang_event_data) as *const core::ffi::c_void));
        (*(r#priv)).hang_event_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    return (0 as i32);
}

// source line 2559
unsafe extern "C" fn icnss_driver_event_pd_service_down(mut r#priv: *mut icnss_priv, mut data: *mut core::ffi::c_void) -> i32 {
    let mut event_data: *mut icnss_event_pd_service_down_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_event_pd_service_down_data);
    '__lbl_out: {
        event_data = ((data) as *mut icnss_event_pd_service_down_data);
        if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((10 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((10 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            icnss_ignore_fw_timeout(((0 as i32)) != 0);
            break '__lbl_out;
        }
        if (*(r#priv)).force_err_fatal {
            {
                {
                    { {
}
_printk(((b"%sicnss2: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (2570 as i32)) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (2570 as i32));
                }
                {
                    __kabi_asm_icnss2_main_8();
                    {
                        {
                        }
                        core::hint::unreachable_unchecked();
                    }
                }
            }
        }
        if (((((((((((*(r#priv)).device_id) == ((((26448 as i32)) as u64)))) || ((((*(r#priv)).device_id) == ((((30544 as i32)) as u64)))))) || ((((*(r#priv)).device_id) == ((((34640 as i32)) as u64)))))) || ((((*(r#priv)).device_id) == ((((25680 as i32)) as u64)))))) && ((!((*(r#priv)).legacy_ipc_transport)))) {
            icnss_send_smp2p(r#priv, (0 as u32), (((1 as i32)) as u32));
            icnss_send_smp2p(r#priv, (0 as u32), (((2 as i32)) as u32));
        }
        if (*(r#priv)).wpss_supported {
            icnss_send_smp2p(r#priv, (0 as u32), (0 as u32));
        }
        icnss_send_hang_event_data(r#priv);
        if (*(r#priv)).early_crash_ind {
            {
                (0 as i32);
                ipc_log_string(icnss_ipc_log_context, ((b"icnss2: PD Down ignored as early indication is processed: %d, state: 0x%lx\n\0".as_ptr()) as *const u8), (((*(event_data)).crashed) as i32), (*(r#priv)).state);
            }
            break '__lbl_out;
        }
        if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((9 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((9 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0) && (((((*(event_data)).crashed) as i32)) != 0)) {
            {
                { {
}
_printk(((b"%sicnss2: fatal: PD Down while recovery inprogress, crashed: %d, state: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (((*(event_data)).crashed) as i32), (*(r#priv)).state) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: fatal: PD Down while recovery inprogress, crashed: %d, state: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((*(event_data)).crashed) as i32), (*(r#priv)).state);
            }
            if (!((*(r#priv)).allow_recursive_recovery)) {
                {
                    {
                        { {
}
_printk(((b"%sicnss2: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (2599 as i32)) };
                        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (2599 as i32));
                    }
                    {
                        __kabi_asm_icnss2_main_9();
                        {
                            {
                            }
                            core::hint::unreachable_unchecked();
                        }
                    }
                }
            }
            break '__lbl_out;
        }
        if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((9 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((9 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            icnss_fw_crashed(r#priv, event_data);
        }
    } // label: out
    kfree(((data) as *const core::ffi::c_void));
    return (0 as i32);
    0 as i32
}

// source line 2612
unsafe extern "C" fn icnss_driver_event_early_crash_ind(mut r#priv: *mut icnss_priv, mut data: *mut core::ffi::c_void) -> i32 {
    '__lbl_out: {
        if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((10 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((10 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            icnss_ignore_fw_timeout(((0 as i32)) != 0);
            break '__lbl_out;
        }
        (*(r#priv)).early_crash_ind = ((1 as i32)) != 0;
        if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((9 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((9 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            icnss_fw_crashed(r#priv, (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_event_pd_service_down_data));
        }
    } // label: out
    kfree(((data) as *const core::ffi::c_void));
    return (0 as i32);
    0 as i32
}

// source line 2630
unsafe extern "C" fn icnss_driver_event_idle_shutdown(mut r#priv: *mut icnss_priv, mut data: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((!(!((*(r#priv)).ops).is_null()))) || ((!(((*((*(r#priv)).ops)).idle_shutdown).is_some())))) {
        return (0 as i32);
    }
    if ((((((((*(r#priv)).is_ssr) as i32)) != 0) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((18 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((18 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0))) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((15 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((15 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        {
            { {
}
_printk(((b"%sicnss2: SSR/PDR is already in-progress during idle shutdown callback\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: SSR/PDR is already in-progress during idle shutdown callback\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        ret = ((16 as i32)).wrapping_neg();
    } else {
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2: Calling driver idle shutdown, state: 0x%lx\n\0".as_ptr()) as *const u8), (*(r#priv)).state);
        }
        icnss_block_shutdown(((1 as i32)) != 0);
        memset((((((&raw mut (print_optimize))) as *mut icnss_print_optimize)) as *mut core::ffi::c_void), (0 as i32), (8u64));
        ret = (((*((*(r#priv)).ops)).idle_shutdown).unwrap_unchecked())((((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device));
        icnss_block_shutdown(((0 as i32)) != 0);
    }
    return ret;
}

// source line 2654
unsafe extern "C" fn icnss_driver_event_idle_restart(mut r#priv: *mut icnss_priv, mut data: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((!(!((*(r#priv)).ops).is_null()))) || ((!(((*((*(r#priv)).ops)).idle_restart).is_some())))) {
        return (0 as i32);
    }
    if ((((((((*(r#priv)).is_ssr) as i32)) != 0) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((18 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((18 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0))) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((15 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((15 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        {
            { {
}
_printk(((b"%sicnss2: SSR/PDR is already in-progress during idle restart callback\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: SSR/PDR is already in-progress during idle restart callback\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        ret = ((16 as i32)).wrapping_neg();
    } else {
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2: Calling driver idle restart, state: 0x%lx\n\0".as_ptr()) as *const u8), (*(r#priv)).state);
        }
        icnss_block_shutdown(((1 as i32)) != 0);
        memset((((((&raw mut (print_optimize))) as *mut icnss_print_optimize)) as *mut core::ffi::c_void), (0 as i32), (8u64));
        ret = (((*((*(r#priv)).ops)).idle_restart).unwrap_unchecked())((((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device));
        icnss_block_shutdown(((0 as i32)) != 0);
    }
    return ret;
}

// source line 2678
unsafe extern "C" fn icnss_qdss_trace_free_hdlr(mut r#priv: *mut icnss_priv) -> i32 {
    icnss_free_qdss_mem(r#priv);
    return (0 as i32);
}

// source line 2685
unsafe extern "C" fn icnss_m3_dump_upload_req_hdlr(mut r#priv: *mut icnss_priv, mut data: *mut core::ffi::c_void) -> i32 {
    let mut event_data: *mut icnss_m3_upload_segments_req_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_m3_upload_segments_req_data);
    let mut segment: qcom_dump_segment = core::mem::zeroed::<qcom_dump_segment>();
    let mut i: i32 = 0 as i32;
    let mut status: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut head: list_head = core::mem::zeroed::<list_head>();
    '__lbl_send_resp: {
        event_data = ((data) as *mut icnss_m3_upload_segments_req_data);
        status = (0 as i32);
        ret = (0 as i32);
        if (!(dump_enabled())) {
            {
                { {
}
_printk(((b"%sicnss2: Dump collection is not enabled\n\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Dump collection is not enabled\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
            }
            return ret;
        }
        if (((((((((((IS_ERR_OR_NULL((((*(r#priv)).m3_dump_phyareg) as *const core::ffi::c_void))) as i32)) != 0) || ((((IS_ERR_OR_NULL((((*(r#priv)).m3_dump_phydbg) as *const core::ffi::c_void))) as i32)) != 0))) || ((((IS_ERR_OR_NULL((((*(r#priv)).m3_dump_wmac0reg) as *const core::ffi::c_void))) as i32)) != 0))) || ((((IS_ERR_OR_NULL((((*(r#priv)).m3_dump_wcssdbg) as *const core::ffi::c_void))) as i32)) != 0))) || ((((IS_ERR_OR_NULL((((*(r#priv)).m3_dump_phyapdmem) as *const core::ffi::c_void))) as i32)) != 0)) {
            return ret;
        }
        INIT_LIST_HEAD((((&raw mut (head))) as *mut list_head));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(event_data)).no_of_valid_segments))) { break '__kf_loop_1; }
                memset((((((&raw mut (segment))) as *mut qcom_dump_segment)) as *mut core::ffi::c_void), (0 as i32), (48u64));
                (segment).va = devm_ioremap((((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device), ((*((((&raw mut (*(event_data)).m3_segment)) as *mut icnss_m3_segment)).wrapping_offset((i) as isize))).addr, ((*((((&raw mut (*(event_data)).m3_segment)) as *mut icnss_m3_segment)).wrapping_offset((i) as isize))).size);
                if (!(!((segment).va).is_null())) {
                    {
                        { {
}
_printk(((b"%sicnss2: Failed to ioremap M3 Dump region\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Failed to ioremap M3 Dump region\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
                    }
                    ret = ((12 as i32)).wrapping_neg();
                    break '__lbl_send_resp;
                }
                (segment).size = ((*((((&raw mut (*(event_data)).m3_segment)) as *mut icnss_m3_segment)).wrapping_offset((i) as isize))).size;
                list_add((((&raw mut (segment).node)) as *mut list_head), (((&raw mut (head))) as *mut list_head));
                {
                    (0 as i32);
                    ipc_log_string(icnss_ipc_log_context, ((b"icnss2: Started Dump colletcion for %s segment\0".as_ptr()) as *const u8), (((&raw mut ((*((((&raw mut (*(event_data)).m3_segment)) as *mut icnss_m3_segment)).wrapping_offset((i) as isize))).name)) as *mut u8));
                }
                match ((((*((((&raw mut (*(event_data)).m3_segment)) as *mut icnss_m3_segment)).wrapping_offset((i) as isize))).r#type) as i128) {
                    1 => '__kf_sw_2: {
                        ret = qcom_dump((((&raw mut (head))) as *mut list_head), (*((*(r#priv)).m3_dump_phyareg)).dev);
                        break '__kf_sw_2;
                    },
                    2 => '__kf_sw_2: {
                        ret = qcom_dump((((&raw mut (head))) as *mut list_head), (*((*(r#priv)).m3_dump_phydbg)).dev);
                        break '__kf_sw_2;
                    },
                    3 => '__kf_sw_2: {
                        ret = qcom_dump((((&raw mut (head))) as *mut list_head), (*((*(r#priv)).m3_dump_wmac0reg)).dev);
                        break '__kf_sw_2;
                    },
                    4 => '__kf_sw_2: {
                        ret = qcom_dump((((&raw mut (head))) as *mut list_head), (*((*(r#priv)).m3_dump_wcssdbg)).dev);
                        break '__kf_sw_2;
                    },
                    5 => '__kf_sw_2: {
                        ret = qcom_dump((((&raw mut (head))) as *mut list_head), (*((*(r#priv)).m3_dump_phyapdmem)).dev);
                        break '__kf_sw_2;
                    },
                    _ => '__kf_sw_2: {
                        {
                            { {
}
_printk(((b"%sicnss2: Invalid Segment type: %d\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((*((((&raw mut (*(event_data)).m3_segment)) as *mut icnss_m3_segment)).wrapping_offset((i) as isize))).r#type) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Invalid Segment type: %d\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((*((((&raw mut (*(event_data)).m3_segment)) as *mut icnss_m3_segment)).wrapping_offset((i) as isize))).r#type);
                        }
                    },
                }
                if (ret) != 0 {
                    status = ret;
                    {
                        { {
}
_printk(((b"%sicnss2: Failed to dump m3 %s segment, err = %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (((&raw mut ((*((((&raw mut (*(event_data)).m3_segment)) as *mut icnss_m3_segment)).wrapping_offset((i) as isize))).name)) as *mut u8), ret) };
                        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Failed to dump m3 %s segment, err = %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut ((*((((&raw mut (*(event_data)).m3_segment)) as *mut icnss_m3_segment)).wrapping_offset((i) as isize))).name)) as *mut u8), ret);
                    }
                }
                list_del((((&raw mut (segment).node)) as *mut list_head));
            }
        }
    } // label: send_resp
    icnss_wlfw_m3_dump_upload_done_send_sync(r#priv, (*(event_data)).pdev_id, status);
    return ret;
    0 as i32
}

// source line 2760
unsafe extern "C" fn icnss_subsys_restart_level(mut r#priv: *mut icnss_priv, mut data: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut event_data: *mut icnss_subsys_restart_level_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_subsys_restart_level_data);
    '__lbl_out: {
        ret = (0 as i32);
        event_data = ((data) as *mut icnss_subsys_restart_level_data);
        if (!(!(data).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        if (!(!(r#priv).is_null())) {
            ret = ((19 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        ret = wlfw_subsys_restart_level_msg(r#priv, (*(event_data)).restart_level);
    } // label: out
    kfree(((data) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 2780
unsafe extern "C" fn icnss_wpss_self_recovery(mut wpss_load_work: *mut work_struct) {
    let mut ret: i32 = 0 as i32;
    let mut r#priv: *mut icnss_priv = icnss_get_plat_priv();
    rproc_shutdown((*(r#priv)).rproc);
    ret = rproc_boot((*(r#priv)).rproc);
    if (ret) != 0 {
        {
            { {
}
_printk(((b"%sicnss2: Failed to self recover wpss rproc, ret: %d\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Failed to self recover wpss rproc, ret: %d\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
        }
        rproc_put((*(r#priv)).rproc);
    }
}

// source line 2802
unsafe extern "C" fn icnss_xo_trim_init(mut r#priv: *mut icnss_priv) {
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut xo_trim_conf: *mut icnss_xo_trim_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_xo_trim_config);
    dev = (((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device);
    xo_trim_conf = (((&raw mut (*(r#priv)).xo_trim_conf)) as *mut icnss_xo_trim_config);
    (*(xo_trim_conf)).xo_calib_reg = devm_nvmem_cell_get(dev, ((b"xo_calib_reg\0".as_ptr()) as *const u8));
    if __kforge_is_err((((*(xo_trim_conf)).xo_calib_reg) as *const core::ffi::c_void)) {
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2: Invalid xo_calib_reg: %ld\n\0".as_ptr()) as *const u8), __kforge_ptr_err((((*(xo_trim_conf)).xo_calib_reg) as *const core::ffi::c_void)));
        }
        return;
    }
    (*(xo_trim_conf)).wcal_pbs = devm_regulator_get_optional(dev, ((b"wcal-pbs\0".as_ptr()) as *const u8));
    if __kforge_is_err((((*(xo_trim_conf)).wcal_pbs) as *const core::ffi::c_void)) {
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2: Invalid wcal_pbs: %ld\n\0".as_ptr()) as *const u8), __kforge_ptr_err((((*(xo_trim_conf)).wcal_pbs) as *const core::ffi::c_void)));
        }
        return;
    }
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"icnss2: XO trim initialized\n\0".as_ptr()) as *const u8));
    }
}

// source line 2833
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_xo_trim_deinit(mut r#priv: *mut icnss_priv) {
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"icnss2: XO trim de-initialized\n\0".as_ptr()) as *const u8));
    }
}

// source line 2853
unsafe extern "C" fn icnss_xo_trim_perform(mut xo_trim_conf: *mut icnss_xo_trim_config) -> i32 {
    let mut ret: i32 = 0 as i32;
    if (((((IS_ERR_OR_NULL((((*(xo_trim_conf)).xo_calib_reg) as *const core::ffi::c_void))) as i32)) != 0) || ((((IS_ERR_OR_NULL((((*(xo_trim_conf)).wcal_pbs) as *const core::ffi::c_void))) as i32)) != 0)) {
        {
            { {
}
_printk(((b"%sicnss2: Invalid xo trim config\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Invalid xo trim config\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((22 as i32)).wrapping_neg();
    }
    ret = nvmem_cell_write((*(xo_trim_conf)).xo_calib_reg, (((((&raw mut (*(xo_trim_conf)).trim_val)) as *mut u8)) as *mut core::ffi::c_void), (1u64));
    if ((ret) < ((0 as i32))) {
        {
            { {
}
_printk(((b"%sicnss2: Fail to write xo_calib_reg, ret = %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Fail to write xo_calib_reg, ret = %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
        }
        return ret;
    }
    ret = regulator_enable((*(xo_trim_conf)).wcal_pbs);
    if (ret) != 0 {
        {
            { {
}
_printk(((b"%sicnss2: Fail to enable wcal_pbs: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Fail to enable wcal_pbs: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
        }
        return ret;
    }
    ret = regulator_disable((*(xo_trim_conf)).wcal_pbs);
    if (ret) != 0 {
        {
            { {
}
_printk(((b"%sicnss2: Fail to disable wcal_pbs: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Fail to disable wcal_pbs: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
        }
        return ret;
    }
    return (0 as i32);
}

// source line 2896
unsafe extern "C" fn icnss_set_xo_trim(mut r#priv: *mut icnss_priv, mut data: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        ret = ((22 as i32)).wrapping_neg();
        if (!(!(data).is_null())) {
            break '__lbl_out;
        }
        ((*(r#priv)).xo_trim_conf).trim_val = (*(((data) as *mut u8)));
        kfree(((data) as *const core::ffi::c_void));
        ret = icnss_xo_trim_perform((((&raw mut (*(r#priv)).xo_trim_conf)) as *mut icnss_xo_trim_config));
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2: XO trim result with value(%u): %d\n\0".as_ptr()) as *const u8), ((((*(r#priv)).xo_trim_conf).trim_val) as i32), ret);
        }
    } // label: out
    return icnss_wlfw_xo_trim_result_send_sync(r#priv, ret);
    0 as i32
}

// source line 2914
unsafe extern "C" fn icnss_driver_event_work(mut work: *mut work_struct) {
    let mut r#priv: *mut icnss_priv = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1568 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_priv) };
    let mut event: *mut icnss_driver_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_driver_event);
    let mut flags: u64 = 0 as u64;
    let mut ret: i32 = 0 as i32;
    icnss_pm_stay_awake(r#priv);
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(r#priv)).event_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    '__kf_loop_1: while (!((list_empty((((((&raw mut (*(r#priv)).event_list)) as *mut list_head)) as *const list_head))) != 0)) {
        event = { {
}
((((((((*((((&raw mut (*(r#priv)).event_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_driver_event) };
        list_del((((&raw mut (*(event)).list)) as *mut list_head));
        spin_unlock_irqrestore((((&raw mut (*(r#priv)).event_lock)) as *mut spinlock), flags);
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2: Processing event: %s%s(%d), state: 0x%lx\n\0".as_ptr()) as *const u8), icnss_driver_event_to_str((*(event)).r#type), (if ((((*(event)).sync) as i32)) != 0 { ((b"-sync\0".as_ptr()) as *mut u8) } else { ((b"\0".as_ptr()) as *mut u8) }), (*(event)).r#type, (*(r#priv)).state);
        }
        match (((*(event)).r#type) as i128) {
            0 => '__kf_sw_2: {
                ret = icnss_driver_event_server_arrive(r#priv, (*(event)).data);
                break '__kf_sw_2;
            },
            1 => '__kf_sw_2: {
                ret = icnss_driver_event_server_exit(r#priv);
                break '__kf_sw_2;
            },
            2 => '__kf_sw_2: {
                ret = icnss_driver_event_fw_ready_ind(r#priv, (*(event)).data, ((1 as i32)) != 0);
                break '__kf_sw_2;
            },
            3 => '__kf_sw_2: {
                ret = icnss_driver_event_register_driver(r#priv, (*(event)).data);
                break '__kf_sw_2;
            },
            4 => '__kf_sw_2: {
                ret = icnss_driver_event_unregister_driver(r#priv, (*(event)).data);
                break '__kf_sw_2;
            },
            5 => '__kf_sw_2: {
                ret = icnss_driver_event_pd_service_down(r#priv, (*(event)).data);
                break '__kf_sw_2;
            },
            6 => '__kf_sw_2: {
                ret = icnss_driver_event_early_crash_ind(r#priv, (*(event)).data);
                break '__kf_sw_2;
            },
            7 => '__kf_sw_2: {
                ret = icnss_driver_event_idle_shutdown(r#priv, (*(event)).data);
                break '__kf_sw_2;
            },
            8 => '__kf_sw_2: {
                ret = icnss_driver_event_idle_restart(r#priv, (*(event)).data);
                break '__kf_sw_2;
            },
            9 => '__kf_sw_2: {
                ret = icnss_driver_event_fw_init_done(r#priv, (*(event)).data);
                break '__kf_sw_2;
            },
            10 => '__kf_sw_2: {
                ret = icnss_qdss_trace_req_mem_hdlr(r#priv);
                break '__kf_sw_2;
            },
            11 => '__kf_sw_2: {
                ret = icnss_qdss_trace_save_hdlr(r#priv, (*(event)).data);
                break '__kf_sw_2;
            },
            12 => '__kf_sw_2: {
                ret = icnss_qdss_trace_free_hdlr(r#priv);
                break '__kf_sw_2;
            },
            13 => '__kf_sw_2: {
                ret = icnss_m3_dump_upload_req_hdlr(r#priv, (*(event)).data);
                break '__kf_sw_2;
            },
            16 => '__kf_sw_2: {
                ret = icnss_qdss_trace_req_data_hdlr(r#priv, (*(event)).data);
                break '__kf_sw_2;
            },
            17 => '__kf_sw_2: {
                ret = icnss_subsys_restart_level(r#priv, (*(event)).data);
                break '__kf_sw_2;
            },
            14 => '__kf_sw_2: {
                ret = icnss_process_wfc_call_ind_event(r#priv, (*(event)).data);
                break '__kf_sw_2;
            },
            15 => '__kf_sw_2: {
                ret = icnss_process_twt_cfg_ind_event(r#priv, (*(event)).data);
                break '__kf_sw_2;
            },
            18 => '__kf_sw_2: {
                ret = icnss_set_xo_trim(r#priv, (*(event)).data);
                break '__kf_sw_2;
            },
            _ => '__kf_sw_2: {
                {
                    { {
}
_printk(((b"%sicnss2: Invalid Event type: %d\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (*(event)).r#type) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Invalid Event type: %d\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(event)).r#type);
                }
                kfree(((event) as *const core::ffi::c_void));
                continue '__kf_loop_1;
            },
        }
        { let __lp = ((&raw mut ((*((((&raw mut ((*(r#priv)).stats).events)) as *mut __anon_rec_451d66722a8a)).wrapping_offset(((*(event)).r#type) as isize))).processed)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2: Event Processed: %s%s(%d), ret: %d, state: 0x%lx\n\0".as_ptr()) as *const u8), icnss_driver_event_to_str((*(event)).r#type), (if ((((*(event)).sync) as i32)) != 0 { ((b"-sync\0".as_ptr()) as *mut u8) } else { ((b"\0".as_ptr()) as *mut u8) }), (*(event)).r#type, ret, (*(r#priv)).state);
        }
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(r#priv)).event_lock)) as *mut spinlock)));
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
        spin_unlock_irqrestore((((&raw mut (*(r#priv)).event_lock)) as *mut spinlock), flags);
        kfree(((event) as *const core::ffi::c_void));
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(r#priv)).event_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
    }
    spin_unlock_irqrestore((((&raw mut (*(r#priv)).event_lock)) as *mut spinlock), flags);
    icnss_pm_relax(r#priv);
}

// source line 3038
unsafe extern "C" fn icnss_soc_wake_msg_work(mut work: *mut work_struct) {
    let mut r#priv: *mut icnss_priv = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1632 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_priv) };
    let mut event: *mut icnss_soc_wake_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_soc_wake_event);
    let mut flags: u64 = 0 as u64;
    let mut ret: i32 = 0 as i32;
    icnss_pm_stay_awake(r#priv);
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(r#priv)).soc_wake_msg_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    '__kf_loop_1: while (!((list_empty((((((&raw mut (*(r#priv)).soc_wake_msg_list)) as *mut list_head)) as *const list_head))) != 0)) {
        event = { {
}
((((((((*((((&raw mut (*(r#priv)).soc_wake_msg_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_soc_wake_event) };
        list_del((((&raw mut (*(event)).list)) as *mut list_head));
        spin_unlock_irqrestore((((&raw mut (*(r#priv)).soc_wake_msg_lock)) as *mut spinlock), flags);
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_soc_wake_context, ((b"icnss2: Processing event: %s%s(%d), state: 0x%lx\n\0".as_ptr()) as *const u8), icnss_soc_wake_event_to_str((*(event)).r#type), (if ((((*(event)).sync) as i32)) != 0 { ((b"-sync\0".as_ptr()) as *mut u8) } else { ((b"\0".as_ptr()) as *mut u8) }), (*(event)).r#type, (*(r#priv)).state);
        }
        match (((*(event)).r#type) as i128) {
            0 => '__kf_sw_2: {
                ret = icnss_event_soc_wake_request(r#priv, (*(event)).data);
                if ((ret) == (((110 as i32)).wrapping_neg())) {
                    { let __lp = ((&raw mut (*(r#priv)).soc_wake_req_fail)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                } else {
                    (*(r#priv)).soc_wake_req_fail = (0 as u32);
                }
                break '__kf_sw_2;
            },
            1 => '__kf_sw_2: {
                ret = icnss_event_soc_wake_release(r#priv, (*(event)).data);
                break '__kf_sw_2;
            },
            _ => '__kf_sw_2: {
                {
                    { {
}
_printk(((b"%sicnss2: Invalid Event type: %d\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (*(event)).r#type) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Invalid Event type: %d\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(event)).r#type);
                }
                kfree(((event) as *const core::ffi::c_void));
                continue '__kf_loop_1;
            },
        }
        { let __lp = ((&raw mut ((*((((&raw mut ((*(r#priv)).stats).soc_wake_events)) as *mut __anon_rec_29b4da7dcf86)).wrapping_offset(((*(event)).r#type) as isize))).processed)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_soc_wake_context, ((b"icnss2: Event Processed: %s%s(%d), ret: %d, state: 0x%lx soc_wake_fail_count:%u\n\0".as_ptr()) as *const u8), icnss_soc_wake_event_to_str((*(event)).r#type), (if ((((*(event)).sync) as i32)) != 0 { ((b"-sync\0".as_ptr()) as *mut u8) } else { ((b"\0".as_ptr()) as *mut u8) }), (*(event)).r#type, ret, (*(r#priv)).state, (*(r#priv)).soc_wake_req_fail);
        }
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(r#priv)).soc_wake_msg_lock)) as *mut spinlock)));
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
        spin_unlock_irqrestore((((&raw mut (*(r#priv)).soc_wake_msg_lock)) as *mut spinlock), flags);
        kfree(((event) as *const core::ffi::c_void));
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(r#priv)).soc_wake_msg_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
    }
    spin_unlock_irqrestore((((&raw mut (*(r#priv)).soc_wake_msg_lock)) as *mut spinlock), flags);
    icnss_pm_relax(r#priv);
    if (((((*(r#priv)).soc_wake_req_fail) >= ((((5 as i32)) as u32)))) && ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((13 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((13 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
        { let __lp = ((&raw mut ((*((((&raw mut ((*(r#priv)).stats).soc_wake_events)) as *mut __anon_rec_29b4da7dcf86)).wrapping_offset(((0 as i32)) as isize))).recovery_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        {
            { {
}
_printk(((b"%sicnss2: Triggering recovery due to soc wake fail count: %u\n\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8), ((*((((&raw mut ((*(r#priv)).stats).soc_wake_events)) as *mut __anon_rec_29b4da7dcf86)).wrapping_offset(((0 as i32)) as isize))).recovery_count) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Triggering recovery due to soc wake fail count: %u\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((*((((&raw mut ((*(r#priv)).stats).soc_wake_events)) as *mut __anon_rec_29b4da7dcf86)).wrapping_offset(((0 as i32)) as isize))).recovery_count);
        }
        (*(r#priv)).soc_wake_req_fail = (0 as u32);
        ret = icnss_trigger_recovery((((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"%sicnss2: fatal: Soc wake recovery fail: ret: %d, state: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret, (*(r#priv)).state) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: fatal: Soc wake recovery fail: ret: %d, state: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret, (*(r#priv)).state);
            }
            {
                {
                    {
                        { {
}
_printk(((b"%sicnss2: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (3115 as i32)) };
                        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (3115 as i32));
                    }
                    {
                        __kabi_asm_icnss2_main_10();
                        {
                            {
                            }
                            core::hint::unreachable_unchecked();
                        }
                    }
                }
            }
        }
    }
}

// source line 3120
unsafe extern "C" fn icnss_msa0_ramdump(mut r#priv: *mut icnss_priv) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut segment: qcom_dump_segment = core::mem::zeroed::<qcom_dump_segment>();
    let mut msa0_dump_dev: *mut icnss_ramdump_info = (*(r#priv)).msa0_dump_dev;
    let mut head: list_head = core::mem::zeroed::<list_head>();
    if (!(dump_enabled())) {
        {
            { {
}
_printk(((b"%sicnss2: Dump collection is not enabled\n\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Dump collection is not enabled\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ret;
    }
    if IS_ERR_OR_NULL(((msa0_dump_dev) as *const core::ffi::c_void)) {
        return ret;
    }
    INIT_LIST_HEAD((((&raw mut (head))) as *mut list_head));
    memset((((((&raw mut (segment))) as *mut qcom_dump_segment)) as *mut core::ffi::c_void), (0 as i32), (48u64));
    (segment).va = (*(r#priv)).msa_va;
    (segment).size = (((*(r#priv)).msa_mem_size) as u64);
    list_add((((&raw mut (segment).node)) as *mut list_head), (((&raw mut (head))) as *mut list_head));
    if (!(!((*(msa0_dump_dev)).dev).is_null())) {
        {
            { {
}
_printk(((b"%sicnss2: Created Dump Device not found\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Created Dump Device not found\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return (0 as i32);
    }
    ret = qcom_dump((((&raw mut (head))) as *mut list_head), (*(msa0_dump_dev)).dev);
    if (ret) != 0 {
        {
            { {
}
_printk(((b"%sicnss2: Failed to dump msa0, err = %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Failed to dump msa0, err = %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
        }
        return ret;
    }
    list_del((((&raw mut (segment).node)) as *mut list_head));
    return ret;
}

// source line 3159
unsafe extern "C" fn icnss_update_shutdown_state_to_fw(mut r#priv: *mut icnss_priv, mut data: *mut core::ffi::c_void) {
    let mut notif: *mut qcom_ssr_notify_data = ((data) as *mut qcom_ssr_notify_data);
    let mut ret: i32 = (0 as i32);
    if (!((*(notif)).crashed)) {
        if (atomic_read((((((&raw mut (*(r#priv)).is_shutdown)) as *mut atomic_t)) as *const atomic_t))) != 0 {
            atomic_set((((&raw mut (*(r#priv)).is_shutdown)) as *mut atomic_t), (0 as i32));
            if (((((((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((9 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((9 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0))) && ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((11 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((11 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0))))) && ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((17 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((17 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0))))) && ((!((atomic_read((((((&raw mut (*(r#priv)).is_idle_shutdown)) as *mut atomic_t)) as *const atomic_t))) != 0)))) {
                icnss_driver_event_post(r#priv, (((4 as i32)) as u32), (((3 as u64)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                clear_bit((((2 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
            }
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((17 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((17 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            if (!((wait_for_completion_timeout((((&raw mut (*(r#priv)).unblock_shutdown)) as *mut completion), msecs_to_jiffies((((15000 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"%sicnss2: FW block shutdown timeout\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: FW block shutdown timeout\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
            }
        }
        if (!((atomic_read((((((&raw mut (*(r#priv)).is_idle_shutdown)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
            ret = wlfw_send_fw_shutdown_msg(r#priv);
            if ((ret) < ((0 as i32))) {
                { {
}
_printk(((b"%sicnss2: Fail to send FW shutdown Indication %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Fail to send FW shutdown Indication %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
        }
    }
}

// source line 3198
unsafe extern "C" fn icnss_qcom_ssr_notify_state_to_str(mut code: u32) -> *mut u8 {
    match ((code) as i128) {
        0 => '__kf_sw_1: {
            return ((b"BEFORE_POWERUP\0".as_ptr()) as *mut u8);
        },
        1 => '__kf_sw_1: {
            return ((b"AFTER_POWERUP\0".as_ptr()) as *mut u8);
        },
        2 => '__kf_sw_1: {
            return ((b"BEFORE_SHUTDOWN\0".as_ptr()) as *mut u8);
        },
        3 => '__kf_sw_1: {
            return ((b"AFTER_SHUTDOWN\0".as_ptr()) as *mut u8);
        },
        _ => '__kf_sw_1: {
            return ((b"UNKNOWN\0".as_ptr()) as *mut u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)
}

// source line 3214
unsafe extern "C" fn icnss_wpss_early_notifier_nb(mut nb: *mut notifier_block, mut code: u64, mut data: *mut core::ffi::c_void) -> i32 {
    let mut r#priv: *mut icnss_priv = { {
}
(((((((nb) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((2728 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_priv) };
    {
        { {
}
_printk(((b"%sicnss2: WPSS-EARLY-Notify: event %s(%lu)\n\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8), icnss_qcom_ssr_notify_state_to_str(((code) as u32)), code) };
        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: WPSS-EARLY-Notify: event %s(%lu)\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), icnss_qcom_ssr_notify_state_to_str(((code) as u32)), code);
    }
    if ((code) == ((((2 as i32)) as u64))) {
        set_bit((((13 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
        icnss_ignore_fw_timeout(((1 as i32)) != 0);
        if (((((((((*(r#priv)).device_id) == ((((26448 as i32)) as u64)))) || ((((*(r#priv)).device_id) == ((((30544 as i32)) as u64)))))) || ((((*(r#priv)).device_id) == ((((34640 as i32)) as u64)))))) || ((((*(r#priv)).device_id) == ((((25680 as i32)) as u64))))) {
            clear_bit((((27 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
            complete((((&raw mut (*(r#priv)).smp2p_soc_wake_wait)) as *mut completion));
        }
    }
    return (0 as i32);
}

// source line 3239
unsafe extern "C" fn icnss_reboot_notifier(mut nb: *mut notifier_block, mut action: u64, mut data: *mut core::ffi::c_void) -> i32 {
    let mut r#priv: *mut icnss_priv = { {
}
(((((((nb) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((2784 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_priv) };
    if (atomic_read((((((&raw mut (*(r#priv)).is_shutdown)) as *mut atomic_t)) as *const atomic_t))) != 0 {
        return (0 as i32);
    }
    {
        { {
}
_printk(((b"%sicnss2: Received Reboot indication\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8)) };
        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Received Reboot indication\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
    }
    atomic_set((((&raw mut (*(r#priv)).is_shutdown)) as *mut atomic_t), (1 as i32));
    icnss_wpss_unload(r#priv);
    return (0 as i32);
}

// source line 3256
unsafe extern "C" fn icnss_wpss_notifier_nb(mut nb: *mut notifier_block, mut code: u64, mut data: *mut core::ffi::c_void) -> i32 {
    let mut event_data: *mut icnss_event_pd_service_down_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_event_pd_service_down_data);
    let mut notif: *mut qcom_ssr_notify_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcom_ssr_notify_data);
    let mut r#priv: *mut icnss_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_priv);
    let mut fw_down_data: icnss_uevent_fw_down_data = core::mem::zeroed::<icnss_uevent_fw_down_data>();
    let mut ret: i32 = 0 as i32;
    let mut gpio_val: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        notif = ((data) as *mut qcom_ssr_notify_data);
        r#priv = { {
}
(((((((nb) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((2704 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_priv) };
        fw_down_data = { let mut __init: icnss_uevent_fw_down_data = core::mem::zeroed();
__init.crashed = ((0 as i32)) != 0;
__init };
        ret = (0 as i32);
        gpio_val = (0 as i32);
        {
            { {
}
_printk(((b"%sicnss2: WPSS-Notify: event %s(%lu)\n\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8), icnss_qcom_ssr_notify_state_to_str(((code) as u32)), code) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: WPSS-Notify: event %s(%lu)\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), icnss_qcom_ssr_notify_state_to_str(((code) as u32)), code);
        }
        match ((code) as i128) {
            2 => '__kf_sw_1: {
                (*(r#priv)).notif_crashed = (*(notif)).crashed;
                break '__kf_sw_1;
            },
            3 => '__kf_sw_1: {
                if (*(r#priv)).notif_crashed {
                    {
                        { {
}
_printk(((b"%sicnss2: Collecting msa0 segment dump\n\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8)) };
                        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Collecting msa0 segment dump\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
                    }
                    icnss_msa0_ramdump(r#priv);
                    (*(r#priv)).notif_crashed = ((0 as i32)) != 0;
                } else {
                    if (((((*(r#priv)).device_id) == ((((30544 as i32)) as u64)))) || ((((*(r#priv)).device_id) == ((((34640 as i32)) as u64))))) {
                        if (((*(r#priv)).pinctrl_info).wlan_en_gpio) != 0 {
                            gpio_val = gpio_get_value(((((*(r#priv)).pinctrl_info).wlan_en_gpio) as u32));
                            {
                                { {
}
_printk(((b"%sicnss2: WLAN_EN Value: %d\n\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8), gpio_val) };
                                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: WLAN_EN Value: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), gpio_val);
                            }
                            if ((gpio_val) > ((0 as i32))) {
                                ret = icnss_select_pinctrl_state(r#priv, ((0 as i32)) != 0);
                                if (ret) != 0 {
                                    { {
}
_printk(((b"%sicnss2: Failed to select pinctrl state, err = %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Failed to select pinctrl state, err = %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                                }
                            }
                        } else {
                            {
                                { {
}
_printk(((b"%sicnss2: Invalid WLAN_EN GPIO\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Invalid WLAN_EN GPIO\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
                            }
                        }
                    }
                }
                break '__lbl_out;
            },
            _ => '__kf_sw_1: {
                break '__lbl_out;
            },
        }
        if (*(r#priv)).wpss_self_recovery_enabled {
            icnss_timer_delete((((&raw mut (*(r#priv)).wpss_ssr_timer)) as *mut timer_list));
        }
        (*(r#priv)).is_ssr = ((1 as i32)) != 0;
        {
            { {
}
_printk(((b"%sicnss2: WPSS went down, state: 0x%lx, crashed: %d\n\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8), (*(r#priv)).state, (((*(notif)).crashed) as i32)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: WPSS went down, state: 0x%lx, crashed: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(r#priv)).state, (((*(notif)).crashed) as i32));
        }
        if (((((((((*(r#priv)).device_id) == ((((43981 as i32)) as u64)))) || ((((*(r#priv)).device_id) == ((((30544 as i32)) as u64)))))) || ((((*(r#priv)).device_id) == ((((25680 as i32)) as u64)))))) || ((((*(r#priv)).device_id) == ((((34640 as i32)) as u64))))) {
            icnss_update_shutdown_state_to_fw(r#priv, data);
        }
        set_bit((((13 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
        icnss_ignore_fw_timeout(((1 as i32)) != 0);
        if (*(notif)).crashed {
            { let __lp = ((&raw mut (((*(r#priv)).stats).recovery).root_pd_crash)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        } else {
            { let __lp = ((&raw mut (((*(r#priv)).stats).recovery).root_pd_shutdown)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
        event_data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((2u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((2u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut icnss_event_pd_service_down_data);
        if ((event_data) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_event_pd_service_down_data))) {
            return notifier_from_errno(((12 as i32)).wrapping_neg());
        }
        (*(event_data)).crashed = (*(notif)).crashed;
        (fw_down_data).crashed = (!((!((*(notif)).crashed))));
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            clear_bit((((2 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
            (fw_down_data).crashed = (!((!((*(notif)).crashed))));
            icnss_call_driver_uevent(r#priv, (((1 as i32)) as u32), (((((&raw mut (fw_down_data))) as *mut icnss_uevent_fw_down_data)) as *mut core::ffi::c_void));
        }
        icnss_driver_event_post(r#priv, (((5 as i32)) as u32), (((1 as u64)) as u32), ((event_data) as *mut core::ffi::c_void));
        if (*(notif)).crashed {
            mod_timer((((&raw mut (*(r#priv)).recovery_timer)) as *mut timer_list), ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(msecs_to_jiffies((((60000 as i32)) as u32)))));
        }
    } // label: out
    {
        { {
}
_printk(((b"%sicnss2: Exit %s,state: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8), ((b"icnss_wpss_notifier_nb\0".as_ptr()) as *const u8), (*(r#priv)).state) };
        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Exit %s,state: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((b"icnss_wpss_notifier_nb\0".as_ptr()) as *const u8), (*(r#priv)).state);
    }
    return (1 as i32);
    0 as i32
}

// source line 3355
unsafe extern "C" fn icnss_modem_notifier_nb(mut nb: *mut notifier_block, mut code: u64, mut data: *mut core::ffi::c_void) -> i32 {
    let mut event_data: *mut icnss_event_pd_service_down_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_event_pd_service_down_data);
    let mut notif: *mut qcom_ssr_notify_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcom_ssr_notify_data);
    let mut r#priv: *mut icnss_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_priv);
    let mut fw_down_data: icnss_uevent_fw_down_data = core::mem::zeroed::<icnss_uevent_fw_down_data>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        notif = ((data) as *mut qcom_ssr_notify_data);
        r#priv = { {
}
(((((((nb) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((2680 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_priv) };
        fw_down_data = { let mut __init: icnss_uevent_fw_down_data = core::mem::zeroed();
__init.crashed = ((0 as i32)) != 0;
__init };
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_long_context, ((b"icnss2: Modem-Notify: event %s(%lu)\n\0".as_ptr()) as *const u8), icnss_qcom_ssr_notify_state_to_str(((code) as u32)), code);
        }
        match ((code) as i128) {
            2 => '__kf_sw_1: {
                if ((*(r#priv)).is_slate_rfa) != 0 {
                    complete((((&raw mut (*(r#priv)).slate_boot_complete)) as *mut completion));
                }
                if (((!((*(notif)).crashed))) && (((((*(r#priv)).low_power_support) as i32)) != 0)) {
                    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((16 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((16 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                        icnss_driver_event_post(r#priv, (((7 as i32)) as u32), (((3 as u64)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                    }
                    set_bit((((26 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
                }
                break '__kf_sw_1;
            },
            3 => '__kf_sw_1: {
                if (*(notif)).crashed {
                    {
                        { {
}
_printk(((b"%sicnss2: Collecting msa0 segment dump\n\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8)) };
                        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Collecting msa0 segment dump\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
                    }
                    icnss_msa0_ramdump(r#priv);
                }
                break '__lbl_out;
            },
            _ => '__kf_sw_1: {
                break '__lbl_out;
            },
        }
        (*(r#priv)).is_ssr = ((1 as i32)) != 0;
        if (*(notif)).crashed {
            { let __lp = ((&raw mut (((*(r#priv)).stats).recovery).root_pd_crash)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            (*(r#priv)).root_pd_shutdown = ((0 as i32)) != 0;
        } else {
            { let __lp = ((&raw mut (((*(r#priv)).stats).recovery).root_pd_shutdown)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            (*(r#priv)).root_pd_shutdown = ((1 as i32)) != 0;
        }
        icnss_update_shutdown_state_to_fw(r#priv, data);
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((8 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((8 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            set_bit((((13 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
            icnss_ignore_fw_timeout(((1 as i32)) != 0);
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                clear_bit((((2 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
                (fw_down_data).crashed = (!((!((*(notif)).crashed))));
                icnss_call_driver_uevent(r#priv, (((1 as i32)) as u32), (((((&raw mut (fw_down_data))) as *mut icnss_uevent_fw_down_data)) as *mut core::ffi::c_void));
            }
            break '__lbl_out;
        }
        {
            { {
}
_printk(((b"%sicnss2: Modem went down, state: 0x%lx, crashed: %d\n\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8), (*(r#priv)).state, (((*(notif)).crashed) as i32)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Modem went down, state: 0x%lx, crashed: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(r#priv)).state, (((*(notif)).crashed) as i32));
        }
        set_bit((((13 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
        icnss_ignore_fw_timeout(((1 as i32)) != 0);
        event_data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((2u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((2u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut icnss_event_pd_service_down_data);
        if ((event_data) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_event_pd_service_down_data))) {
            return notifier_from_errno(((12 as i32)).wrapping_neg());
        }
        (*(event_data)).crashed = (*(notif)).crashed;
        (fw_down_data).crashed = (!((!((*(notif)).crashed))));
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            clear_bit((((2 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
            (fw_down_data).crashed = (!((!((*(notif)).crashed))));
            icnss_call_driver_uevent(r#priv, (((1 as i32)) as u32), (((((&raw mut (fw_down_data))) as *mut icnss_uevent_fw_down_data)) as *mut core::ffi::c_void));
        }
        icnss_driver_event_post(r#priv, (((5 as i32)) as u32), (((1 as u64)) as u32), ((event_data) as *mut core::ffi::c_void));
        if (*(notif)).crashed {
            mod_timer((((&raw mut (*(r#priv)).recovery_timer)) as *mut timer_list), ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(msecs_to_jiffies((((60000 as i32)) as u32)))));
        }
    } // label: out
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_long_context, ((b"icnss2: Exit %s,state: 0x%lx\n\0".as_ptr()) as *const u8), ((b"icnss_modem_notifier_nb\0".as_ptr()) as *const u8), (*(r#priv)).state);
    }
    return (1 as i32);
    0 as i32
}

// source line 3453
unsafe extern "C" fn icnss_wpss_early_ssr_register_notifier(mut r#priv: *mut icnss_priv) -> i32 {
    let mut ret: i32 = (0 as i32);
    ((*(r#priv)).wpss_early_ssr_nb).notifier_call = Some(icnss_wpss_early_notifier_nb);
    (*(r#priv)).wpss_early_notify_handler = qcom_register_early_ssr_notifier(((b"wpss\0".as_ptr()) as *const u8), (((&raw mut (*(r#priv)).wpss_early_ssr_nb)) as *mut notifier_block));
    if IS_ERR_OR_NULL((((*(r#priv)).wpss_early_notify_handler) as *const core::ffi::c_void)) {
        ret = ((__kforge_ptr_err((((*(r#priv)).wpss_early_notify_handler) as *const core::ffi::c_void))) as i32);
        {
            { {
}
_printk(((b"%sicnss2: WPSS register early notifier failed: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: WPSS register early notifier failed: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
        }
    }
    return ret;
}

// source line 3471
unsafe extern "C" fn icnss_wpss_ssr_register_notifier(mut r#priv: *mut icnss_priv) -> i32 {
    let mut ret: i32 = (0 as i32);
    ((*(r#priv)).wpss_ssr_nb).notifier_call = Some(icnss_wpss_notifier_nb);
    ((*(r#priv)).wpss_ssr_nb).priority = (1 as i32);
    (*(r#priv)).wpss_notify_handler = qcom_register_ssr_notifier(((b"wpss\0".as_ptr()) as *const u8), (((&raw mut (*(r#priv)).wpss_ssr_nb)) as *mut notifier_block));
    if IS_ERR_OR_NULL((((*(r#priv)).wpss_notify_handler) as *const core::ffi::c_void)) {
        ret = ((__kforge_ptr_err((((*(r#priv)).wpss_notify_handler) as *const core::ffi::c_void))) as i32);
        {
            { {
}
_printk(((b"%sicnss2: WPSS register notifier failed: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: WPSS register notifier failed: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
        }
    }
    set_bit((((7 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
    atomic_set((((&raw mut (*(r#priv)).is_idle_shutdown)) as *mut atomic_t), (0 as i32));
    return ret;
}

// source line 3497
unsafe extern "C" fn icnss_reboot_register_notifier(mut r#priv: *mut icnss_priv) -> i32 {
    let mut ret: i32 = (0 as i32);
    ((*(r#priv)).reboot_nb).notifier_call = Some(icnss_reboot_notifier);
    ret = register_reboot_notifier((((&raw mut (*(r#priv)).reboot_nb)) as *mut notifier_block));
    if (ret) != 0 {
        { {
}
_printk(((b"%sicnss2: Failed to register Reboot notifier, err = %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Failed to register Reboot notifier, err = %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
    } else {
        set_bit((((28 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
    }
    return ret;
}

// source line 3633
unsafe extern "C" fn icnss_register_slate_event_notifier(mut r#priv: *mut icnss_priv) -> i32 {
    return (0 as i32);
}

// source line 3638
unsafe extern "C" fn icnss_unregister_slate_event_notifier(mut r#priv: *mut icnss_priv) -> i32 {
    return (0 as i32);
}

// source line 3643
unsafe extern "C" fn icnss_slate_ssr_register_notifier(mut r#priv: *mut icnss_priv) -> i32 {
    return (0 as i32);
}

// source line 3648
unsafe extern "C" fn icnss_slate_ssr_unregister_notifier(mut r#priv: *mut icnss_priv) -> i32 {
    return (0 as i32);
}

// source line 3654
unsafe extern "C" fn icnss_modem_ssr_register_notifier(mut r#priv: *mut icnss_priv) -> i32 {
    let mut ret: i32 = (0 as i32);
    ((*(r#priv)).modem_ssr_nb).notifier_call = Some(icnss_modem_notifier_nb);
    ((*(r#priv)).modem_ssr_nb).priority = (1 as i32);
    (*(r#priv)).modem_notify_handler = qcom_register_ssr_notifier(((b"mpss\0".as_ptr()) as *const u8), (((&raw mut (*(r#priv)).modem_ssr_nb)) as *mut notifier_block));
    if IS_ERR_OR_NULL((((*(r#priv)).modem_notify_handler) as *const core::ffi::c_void)) {
        ret = ((__kforge_ptr_err((((*(r#priv)).modem_notify_handler) as *const core::ffi::c_void))) as i32);
        {
            { {
}
_printk(((b"%sicnss2: Modem register notifier failed: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Modem register notifier failed: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
        }
    }
    set_bit((((7 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
    return ret;
}

// source line 3678
unsafe extern "C" fn icnss_wpss_early_ssr_unregister_notifier(mut r#priv: *mut icnss_priv) {
    if IS_ERR_OR_NULL((((*(r#priv)).wpss_early_notify_handler) as *const core::ffi::c_void)) {
        return;
    }
    qcom_unregister_early_ssr_notifier((*(r#priv)).wpss_early_notify_handler, (((&raw mut (*(r#priv)).wpss_early_ssr_nb)) as *mut notifier_block));
    (*(r#priv)).wpss_early_notify_handler = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
}

// source line 3688
unsafe extern "C" fn icnss_wpss_ssr_unregister_notifier(mut r#priv: *mut icnss_priv) -> i32 {
    if (!(test_and_clear_bit((((7 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64)))) {
        return (0 as i32);
    }
    qcom_unregister_ssr_notifier((*(r#priv)).wpss_notify_handler, (((&raw mut (*(r#priv)).wpss_ssr_nb)) as *mut notifier_block));
    (*(r#priv)).wpss_notify_handler = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    return (0 as i32);
}

// source line 3700
unsafe extern "C" fn icnss_modem_ssr_unregister_notifier(mut r#priv: *mut icnss_priv) -> i32 {
    if (!(test_and_clear_bit((((7 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64)))) {
        return (0 as i32);
    }
    qcom_unregister_ssr_notifier((*(r#priv)).modem_notify_handler, (((&raw mut (*(r#priv)).modem_ssr_nb)) as *mut notifier_block));
    (*(r#priv)).modem_notify_handler = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    return (0 as i32);
}

// source line 3712
unsafe extern "C" fn icnss_reboot_unregister_notifier(mut r#priv: *mut icnss_priv) -> i32 {
    if (!(test_and_clear_bit((((28 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64)))) {
        return (0 as i32);
    }
    unregister_reboot_notifier((((&raw mut (*(r#priv)).reboot_nb)) as *mut notifier_block));
    return (0 as i32);
}

// source line 3722
unsafe extern "C" fn icnss_pdr_notifier_cb(mut state: i32, mut service_path: *mut u8, mut priv_cb: *mut core::ffi::c_void) {
    let mut r#priv: *mut icnss_priv = ((priv_cb) as *mut icnss_priv);
    let mut event_data: *mut icnss_event_pd_service_down_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_event_pd_service_down_data);
    let mut fw_down_data: icnss_uevent_fw_down_data = { let mut __init: icnss_uevent_fw_down_data = core::mem::zeroed();
__init.crashed = ((0 as i32)) != 0;
__init };
    let mut cause: u32 = (((1 as i32)) as u32);
    if (!(!(r#priv).is_null())) {
        return;
    }
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"icnss2: PD service notification: 0x%x state: 0x%lx\n\0".as_ptr()) as *const u8), state, (*(r#priv)).state);
    }
    match ((state) as i128) {
        268435455 => '__kf_sw_1: {
            event_data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((2u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((2u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut icnss_event_pd_service_down_data);
            if (!(!(event_data).is_null())) {
                return;
            }
            (*(event_data)).crashed = ((1 as i32)) != 0;
            if (!((*(r#priv)).is_ssr)) {
                set_bit((((18 as i32)) as i64), (((((&raw mut (*(penv)).state)) as *mut u64)) as *mut u64));
                if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((12 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((12 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                    cause = (((3 as i32)) as u32);
                    { let __lp = ((&raw mut (((*(r#priv)).stats).recovery).pdr_host_error)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                } else {
                    cause = (0 as u32);
                    { let __lp = ((&raw mut (((*(r#priv)).stats).recovery).pdr_fw_crash)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                }
            } else {
                if (*(r#priv)).root_pd_shutdown {
                    cause = (((2 as i32)) as u32);
                    (*(event_data)).crashed = ((0 as i32)) != 0;
                }
            }
            {
                { {
}
_printk(((b"%sicnss2: PD service down, state: 0x%lx: cause: %s\n\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8), (*(r#priv)).state, (*((((&raw mut (icnss_pdr_cause))) as *const *const u8)).wrapping_offset((cause) as isize))) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: PD service down, state: 0x%lx: cause: %s\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(r#priv)).state, (*((((&raw mut (icnss_pdr_cause))) as *const *const u8)).wrapping_offset((cause) as isize)));
            }
            if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((13 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((13 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                set_bit((((13 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
                icnss_ignore_fw_timeout(((1 as i32)) != 0);
                if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                    clear_bit((((2 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
                    (fw_down_data).crashed = (*(event_data)).crashed;
                    icnss_call_driver_uevent(r#priv, (((1 as i32)) as u32), (((((&raw mut (fw_down_data))) as *mut icnss_uevent_fw_down_data)) as *mut core::ffi::c_void));
                }
            }
            clear_bit((((12 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
            if (*(event_data)).crashed {
                mod_timer((((&raw mut (*(r#priv)).recovery_timer)) as *mut timer_list), ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(msecs_to_jiffies((((60000 as i32)) as u32)))));
            }
            icnss_driver_event_post(r#priv, (((5 as i32)) as u32), (((1 as u64)) as u32), ((event_data) as *mut core::ffi::c_void));
            break '__kf_sw_1;
        },
        536870911 => '__kf_sw_1: {
            clear_bit((((13 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return;
}

// source line 3792
unsafe extern "C" fn icnss_pd_restart_enable(mut r#priv: *mut icnss_priv) -> i32 {
    let mut handle: *mut pdr_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdr_handle);
    let mut service: *mut pdr_service = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdr_service);
    let mut err: i32 = 0 as i32;
    '__lbl_out: {
        handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdr_handle);
        service = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdr_service);
        err = (0 as i32);
        handle = pdr_handle_alloc(Some(icnss_pdr_notifier_cb), ((r#priv) as *mut core::ffi::c_void));
        if IS_ERR_OR_NULL(((handle) as *const core::ffi::c_void)) {
            err = ((__kforge_ptr_err(((handle) as *const core::ffi::c_void))) as i32);
            {
                { {
}
_printk(((b"%sicnss2: Failed to alloc pdr handle, err %d\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), err) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Failed to alloc pdr handle, err %d\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), err);
            }
            break '__lbl_out;
        }
        service = pdr_add_lookup(handle, ((b"wlan/fw\0".as_ptr()) as *const u8), ((b"msm/modem/wlan_pd\0".as_ptr()) as *const u8));
        if IS_ERR_OR_NULL(((service) as *const core::ffi::c_void)) {
            err = ((__kforge_ptr_err(((service) as *const core::ffi::c_void))) as i32);
            {
                { {
}
_printk(((b"%sicnss2: Failed to add lookup, err %d\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), err) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Failed to add lookup, err %d\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), err);
            }
            break '__lbl_out;
        }
        (*(r#priv)).pdr_handle = handle;
        (*(r#priv)).pdr_service = service;
        set_bit((((8 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
        {
            { {
}
_printk(((b"%sicnss2: PDR registration happened\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: PDR registration happened\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
    } // label: out
    return err;
    0 as i32
}

// source line 3819
unsafe extern "C" fn icnss_pdr_unregister_notifier(mut r#priv: *mut icnss_priv) {
    if (!(test_and_clear_bit((((8 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64)))) {
        return;
    }
    pdr_handle_release((*(r#priv)).pdr_handle);
}

// source line 3827
unsafe extern "C" fn icnss_ramdump_devnode_init(mut r#priv: *mut icnss_priv) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_fail_alloc_major: {
        ret = (0 as i32);
        (*(r#priv)).icnss_ramdump_class = class_create(((b"icnss_ramdump\0".as_ptr()) as *const u8));
        if IS_ERR_OR_NULL((((*(r#priv)).icnss_ramdump_class) as *const core::ffi::c_void)) {
            ret = ((__kforge_ptr_err((((*(r#priv)).icnss_ramdump_class) as *const core::ffi::c_void))) as i32);
            {
                { {
}
_printk(((b"%sicnss2: %s:Class create failed for ramdump devices (%d)\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((b"icnss_ramdump_devnode_init\0".as_ptr()) as *const u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: %s:Class create failed for ramdump devices (%d)\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((b"icnss_ramdump_devnode_init\0".as_ptr()) as *const u8), ret);
            }
            return ret;
        }
        ret = alloc_chrdev_region((((&raw mut (*(r#priv)).icnss_ramdump_dev)) as *mut u32), (0 as u32), (((256 as i32)) as u32), ((b"icnss_ramdump\0".as_ptr()) as *const u8));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"%sicnss2: %s: Unable to allocate major\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((b"icnss_ramdump_devnode_init\0".as_ptr()) as *const u8)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: %s: Unable to allocate major\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((b"icnss_ramdump_devnode_init\0".as_ptr()) as *const u8));
            }
            break '__lbl_fail_alloc_major;
        }
        return (0 as i32);
    } // label: fail_alloc_major
    class_destroy((((*(r#priv)).icnss_ramdump_class) as *const class));
    return ret;
    0 as i32
}

// source line 3855
unsafe extern "C" fn icnss_create_ramdump_device(mut r#priv: *mut icnss_priv, mut dev_name: *const u8) -> *mut core::ffi::c_void {
    let mut ret: i32 = 0 as i32;
    let mut ramdump_info: *mut icnss_ramdump_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_ramdump_info);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_fail_out_of_minors: {
        '__lbl_fail_device_create: {
            ret = (0 as i32);
            ramdump_info = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((48u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((48u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut icnss_ramdump_info);
            if (!(!(ramdump_info).is_null())) {
                return __kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64);
            }
            if (!(!(dev_name).is_null())) {
                {
                    { {
}
_printk(((b"%sicnss2: %s: Invalid device name.\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((b"icnss_create_ramdump_device\0".as_ptr()) as *const u8)) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: %s: Invalid device name.\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((b"icnss_create_ramdump_device\0".as_ptr()) as *const u8));
                }
                return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            }
            snprintf((((&raw mut (*(ramdump_info)).name)) as *mut u8), (32 as u64), ((b"icnss_%s\0".as_ptr()) as *const u8), dev_name);
            (*(ramdump_info)).minor = ida_alloc_max((((&raw mut (rd_minor_id))) as *mut ida), (((255 as i32)) as u32), (3264 as u32));
            if (((*(ramdump_info)).minor) < ((0 as i32))) {
                {
                    { {
}
_printk(((b"%sicnss2: %s: No more minor numbers left! rc:%d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((b"icnss_create_ramdump_device\0".as_ptr()) as *const u8), (*(ramdump_info)).minor) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: %s: No more minor numbers left! rc:%d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((b"icnss_create_ramdump_device\0".as_ptr()) as *const u8), (*(ramdump_info)).minor);
                }
                ret = ((19 as i32)).wrapping_neg();
                break '__lbl_fail_out_of_minors;
            }
            (*(ramdump_info)).dev = device_create((((*(r#priv)).icnss_ramdump_class) as *const class), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device), (((((((*(r#priv)).icnss_ramdump_dev) >> (((20 as i32)) as u32))) << (((20 as i32)) as u32))) | ((((*(ramdump_info)).minor) as u32))), ((ramdump_info) as *mut core::ffi::c_void), (((((&raw mut (*(ramdump_info)).name)) as *mut u8)) as *const u8));
            if IS_ERR_OR_NULL((((*(ramdump_info)).dev) as *const core::ffi::c_void)) {
                ret = ((__kforge_ptr_err((((*(ramdump_info)).dev) as *const core::ffi::c_void))) as i32);
                {
                    { {
}
_printk(((b"%sicnss2: %s: Device create failed for %s (%d)\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((b"icnss_create_ramdump_device\0".as_ptr()) as *const u8), (((&raw mut (*(ramdump_info)).name)) as *mut u8), ret) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: %s: Device create failed for %s (%d)\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((b"icnss_create_ramdump_device\0".as_ptr()) as *const u8), (((&raw mut (*(ramdump_info)).name)) as *mut u8), ret);
                }
                break '__lbl_fail_device_create;
            }
            return ((ramdump_info) as *mut core::ffi::c_void);
        } // label: fail_device_create
        ida_free((((&raw mut (rd_minor_id))) as *mut ida), (((*(ramdump_info)).minor) as u32));
    } // label: fail_out_of_minors
    kfree(((ramdump_info) as *const core::ffi::c_void));
    return __kforge_err_ptr((((ret) as i64)) as i64);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)
}

// source line 3898
unsafe extern "C" fn icnss_register_ramdump_devices(mut r#priv: *mut icnss_priv) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((!(!(r#priv).is_null()))) || ((!(!((*(r#priv)).pdev).is_null())))) {
        {
            { {
}
_printk(((b"%sicnss2: Platform priv or pdev is NULL\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Platform priv or pdev is NULL\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((22 as i32)).wrapping_neg();
    }
    ret = icnss_ramdump_devnode_init(r#priv);
    if (ret) != 0 {
        return ret;
    }
    (*(r#priv)).msa0_dump_dev = ((icnss_create_ramdump_device(r#priv, ((b"wcss_msa0\0".as_ptr()) as *const u8))) as *mut icnss_ramdump_info);
    if (((((IS_ERR_OR_NULL((((*(r#priv)).msa0_dump_dev) as *const core::ffi::c_void))) as i32)) != 0) || ((!(!((*((*(r#priv)).msa0_dump_dev)).dev).is_null())))) {
        {
            { {
}
_printk(((b"%sicnss2: Failed to create msa0 dump device!\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Failed to create msa0 dump device!\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((12 as i32)).wrapping_neg();
    }
    if (((((((((*(r#priv)).device_id) == ((((26448 as i32)) as u64)))) || ((((*(r#priv)).device_id) == ((((30544 as i32)) as u64)))))) || ((((*(r#priv)).device_id) == ((((34640 as i32)) as u64)))))) || ((((*(r#priv)).device_id) == ((((25680 as i32)) as u64))))) {
        (*(r#priv)).m3_dump_phyareg = ((icnss_create_ramdump_device(r#priv, ((b"wcnss_phyareg\0".as_ptr()) as *const u8))) as *mut icnss_ramdump_info);
        if (((((IS_ERR_OR_NULL((((*(r#priv)).m3_dump_phyareg) as *const core::ffi::c_void))) as i32)) != 0) || ((!(!((*((*(r#priv)).m3_dump_phyareg)).dev).is_null())))) {
            {
                { {
}
_printk(((b"%sicnss2: Failed to create m3 dump for Phyareg segment device!\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Failed to create m3 dump for Phyareg segment device!\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
            }
            return ((12 as i32)).wrapping_neg();
        }
        (*(r#priv)).m3_dump_phydbg = ((icnss_create_ramdump_device(r#priv, ((b"wcnss_phydbg\0".as_ptr()) as *const u8))) as *mut icnss_ramdump_info);
        if (((((IS_ERR_OR_NULL((((*(r#priv)).m3_dump_phydbg) as *const core::ffi::c_void))) as i32)) != 0) || ((!(!((*((*(r#priv)).m3_dump_phydbg)).dev).is_null())))) {
            {
                { {
}
_printk(((b"%sicnss2: Failed to create m3 dump for Phydbg segment device!\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Failed to create m3 dump for Phydbg segment device!\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
            }
            return ((12 as i32)).wrapping_neg();
        }
        (*(r#priv)).m3_dump_wmac0reg = ((icnss_create_ramdump_device(r#priv, ((b"wcnss_wmac0reg\0".as_ptr()) as *const u8))) as *mut icnss_ramdump_info);
        if (((((IS_ERR_OR_NULL((((*(r#priv)).m3_dump_wmac0reg) as *const core::ffi::c_void))) as i32)) != 0) || ((!(!((*((*(r#priv)).m3_dump_wmac0reg)).dev).is_null())))) {
            {
                { {
}
_printk(((b"%sicnss2: Failed to create m3 dump for Wmac0reg segment device!\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Failed to create m3 dump for Wmac0reg segment device!\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
            }
            return ((12 as i32)).wrapping_neg();
        }
        (*(r#priv)).m3_dump_wcssdbg = ((icnss_create_ramdump_device(r#priv, ((b"wcnss_WCSSDBG\0".as_ptr()) as *const u8))) as *mut icnss_ramdump_info);
        if (((((IS_ERR_OR_NULL((((*(r#priv)).m3_dump_wcssdbg) as *const core::ffi::c_void))) as i32)) != 0) || ((!(!((*((*(r#priv)).m3_dump_wcssdbg)).dev).is_null())))) {
            {
                { {
}
_printk(((b"%sicnss2: Failed to create m3 dump for Wcssdbg segment device!\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Failed to create m3 dump for Wcssdbg segment device!\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
            }
            return ((12 as i32)).wrapping_neg();
        }
        (*(r#priv)).m3_dump_phyapdmem = ((icnss_create_ramdump_device(r#priv, ((b"wcnss_PHYAPDMEM\0".as_ptr()) as *const u8))) as *mut icnss_ramdump_info);
        if (((((IS_ERR_OR_NULL((((*(r#priv)).m3_dump_phyapdmem) as *const core::ffi::c_void))) as i32)) != 0) || ((!(!((*((*(r#priv)).m3_dump_phyapdmem)).dev).is_null())))) {
            {
                { {
}
_printk(((b"%sicnss2: Failed to create m3 dump for Phyapdmem segment device!\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Failed to create m3 dump for Phyapdmem segment device!\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
            }
            return ((12 as i32)).wrapping_neg();
        }
    }
    return (0 as i32);
}

// source line 3976
unsafe extern "C" fn icnss_enable_recovery(mut r#priv: *mut icnss_priv) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_enable_pdr: {
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(r#priv)).ctrl_params).quirks)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut ((*(r#priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut ((*(r#priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            {
                (0 as i32);
                ipc_log_string(icnss_ipc_log_context, ((b"icnss2: Recovery disabled through module parameter\n\0".as_ptr()) as *const u8));
            }
            return (0 as i32);
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(r#priv)).ctrl_params).quirks)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((5 as i32)) as u64), (((((&raw mut ((*(r#priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((5 as i32)) as u64), (((((&raw mut ((*(r#priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            {
                (0 as i32);
                ipc_log_string(icnss_ipc_log_context, ((b"icnss2: SSR disabled through module parameter\n\0".as_ptr()) as *const u8));
            }
            break '__lbl_enable_pdr;
        }
        ret = icnss_register_ramdump_devices(r#priv);
        if (ret) != 0 {
            return ret;
        }
        if (*(r#priv)).wpss_supported {
            icnss_wpss_early_ssr_register_notifier(r#priv);
            icnss_wpss_ssr_register_notifier(r#priv);
            return (0 as i32);
        }
        if (!((*(r#priv)).rproc_fw_download)) {
            icnss_modem_ssr_register_notifier(r#priv);
        }
        if ((*(r#priv)).is_slate_rfa) != 0 {
            icnss_slate_ssr_register_notifier(r#priv);
            icnss_register_slate_event_notifier(r#priv);
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(r#priv)).ctrl_params).quirks)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut ((*(r#priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut ((*(r#priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            {
                (0 as i32);
                ipc_log_string(icnss_ipc_log_context, ((b"icnss2: PDR disabled through module parameter\n\0".as_ptr()) as *const u8));
            }
            return (0 as i32);
        }
    } // label: enable_pdr
    ret = icnss_pd_restart_enable(r#priv);
    if (ret) != 0 {
        return ret;
    }
    return (0 as i32);
    0 as i32
}

// source line 4022
unsafe extern "C" fn icnss_dev_id_match(mut r#priv: *mut icnss_priv, mut dev_info: *mut device_info) -> i32 {
    '__kf_loop_1: while ((*(dev_info)).device_id) != 0 {
        if (((*(r#priv)).device_id) == ((((*(dev_info)).device_id) as u64))) {
            return (1 as i32);
        }
        { let __old = dev_info; let __nv = (__old).wrapping_offset(1); dev_info = __nv; __old };
    }
    return (0 as i32);
}

// source line 4033
unsafe extern "C" fn icnss_tcdev_get_max_state(mut tcdev: *mut thermal_cooling_device, mut thermal_state: *mut u64) -> i32 {
    let mut icnss_tcdev: *mut icnss_thermal_cdev = (((*(tcdev)).devdata) as *mut icnss_thermal_cdev);
    (*(thermal_state)) = (*(icnss_tcdev)).max_thermal_state;
    return (0 as i32);
}

// source line 4043
unsafe extern "C" fn icnss_tcdev_get_cur_state(mut tcdev: *mut thermal_cooling_device, mut thermal_state: *mut u64) -> i32 {
    let mut icnss_tcdev: *mut icnss_thermal_cdev = (((*(tcdev)).devdata) as *mut icnss_thermal_cdev);
    (*(thermal_state)) = (*(icnss_tcdev)).curr_thermal_state;
    return (0 as i32);
}

// source line 4053
unsafe extern "C" fn icnss_tcdev_set_cur_state(mut tcdev: *mut thermal_cooling_device, mut thermal_state: u64) -> i32 {
    let mut icnss_tcdev: *mut icnss_thermal_cdev = (((*(tcdev)).devdata) as *mut icnss_thermal_cdev);
    let mut dev: *mut device = (((&raw mut (*((*(penv)).pdev)).dev)) as *mut device);
    let mut ret: i32 = (0 as i32);
    if (((!(!((*(penv)).ops).is_null()))) || ((!(((*((*(penv)).ops)).set_therm_cdev_state).is_some())))) {
        return (0 as i32);
    }
    if ((thermal_state) > ((*(icnss_tcdev)).max_thermal_state)) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_long_context, ((b"icnss2: Cooling device set current state: %ld,for cdev id %d\0".as_ptr()) as *const u8), thermal_state, (*(icnss_tcdev)).tcdev_id);
    }
    mutex_lock((((&raw mut (*(penv)).tcdev_lock)) as *mut mutex));
    ret = (((*((*(penv)).ops)).set_therm_cdev_state).unwrap_unchecked())(dev, thermal_state, (*(icnss_tcdev)).tcdev_id);
    if (!((ret) != 0)) {
        (*(icnss_tcdev)).curr_thermal_state = thermal_state;
    }
    mutex_unlock((((&raw mut (*(penv)).tcdev_lock)) as *mut mutex));
    if (ret) != 0 {
        {
            { {
}
_printk(((b"%sicnss2: Setting Current Thermal State Failed: %d,for cdev id %d\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret, (*(icnss_tcdev)).tcdev_id) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Setting Current Thermal State Failed: %d,for cdev id %d\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret, (*(icnss_tcdev)).tcdev_id);
        }
        return ret;
    }
    return (0 as i32);
}

// source line 4091
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_thermal_cdev_register(mut dev: *mut device, mut max_state: u64, mut tcdev_id: i32) -> i32 {
    let mut r#priv: *mut icnss_priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
    let mut icnss_tcdev: *mut icnss_thermal_cdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_thermal_cdev);
    let mut cdev_node_name: [u8; 20] = [0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8];
    let mut dev_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut ret: i32 = (0 as i32);
    icnss_tcdev = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((56u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((56u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut icnss_thermal_cdev);
    if (!(!(icnss_tcdev).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(icnss_tcdev)).tcdev_id = tcdev_id;
    (*(icnss_tcdev)).max_thermal_state = max_state;
    snprintf((((&raw mut (cdev_node_name))) as *mut u8), (((20 as i32)) as u64), ((b"icnss_cdev%d\0".as_ptr()) as *const u8), tcdev_id);
    dev_node = of_find_node_by_name((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node), (((((&raw mut (cdev_node_name))) as *mut u8)) as *const u8));
    if (!(!(dev_node).is_null())) {
        snprintf((((&raw mut (cdev_node_name))) as *mut u8), (((20 as i32)) as u64), ((b"qcom,icnss_cdev%d\0".as_ptr()) as *const u8), tcdev_id);
        dev_node = of_find_node_by_name((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node), (((((&raw mut (cdev_node_name))) as *mut u8)) as *const u8));
        if (!(!(dev_node).is_null())) {
            {
                { {
}
_printk(((b"%sicnss2: Failed to get cooling device node\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Failed to get cooling device node\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
            }
            return ((22 as i32)).wrapping_neg();
        }
    }
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"icnss2: tcdev node->name=%s\n\0".as_ptr()) as *const u8), (*(dev_node)).name);
    }
    if !(of_find_property(((dev_node) as *const device_node), ((b"#cooling-cells\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null() {
        (*(icnss_tcdev)).tcdev = thermal_of_cooling_device_register(dev_node, (0 as u32), (((((&raw mut (cdev_node_name))) as *mut u8)) as *const u8), ((icnss_tcdev) as *mut core::ffi::c_void), (((((&raw mut (icnss_cooling_ops))) as *mut thermal_cooling_device_ops)) as *const thermal_cooling_device_ops));
        if IS_ERR_OR_NULL((((*(icnss_tcdev)).tcdev) as *const core::ffi::c_void)) {
            ret = ((__kforge_ptr_err((((*(icnss_tcdev)).tcdev) as *const core::ffi::c_void))) as i32);
            {
                { {
}
_printk(((b"%sicnss2: Cooling device register failed: %d, for cdev id %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret, (*(icnss_tcdev)).tcdev_id) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Cooling device register failed: %d, for cdev id %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret, (*(icnss_tcdev)).tcdev_id);
            }
        } else {
            {
                (0 as i32);
                ipc_log_string(icnss_ipc_log_context, ((b"icnss2: Cooling device registered for cdev id %d\0".as_ptr()) as *const u8), (*(icnss_tcdev)).tcdev_id);
            }
            list_add((((&raw mut (*(icnss_tcdev)).tcdev_list)) as *mut list_head), (((&raw mut (*(r#priv)).icnss_tcdev_list)) as *mut list_head));
        }
    } else {
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2: Cooling device registration not supported\0".as_ptr()) as *const u8));
        }
        ret = ((95 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 4150
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_thermal_cdev_unregister(mut dev: *mut device, mut tcdev_id: i32) {
    let mut r#priv: *mut icnss_priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
    let mut icnss_tcdev: *mut icnss_thermal_cdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_thermal_cdev);
    '__kf_loop_1: while (!((list_empty((((((&raw mut (*(r#priv)).icnss_tcdev_list)) as *mut list_head)) as *const list_head))) != 0)) {
        icnss_tcdev = { {
}
((((((((*((((&raw mut (*(r#priv)).icnss_tcdev_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_thermal_cdev) };
        thermal_cooling_device_unregister((*(icnss_tcdev)).tcdev);
        list_del((((&raw mut (*(icnss_tcdev)).tcdev_list)) as *mut list_head));
        kfree(((icnss_tcdev) as *const core::ffi::c_void));
    }
}

// source line 4166
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_get_curr_therm_cdev_state(mut dev: *mut device, mut thermal_state: *mut u64, mut tcdev_id: i32) -> i32 {
    let mut r#priv: *mut icnss_priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
    let mut icnss_tcdev: *mut icnss_thermal_cdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_thermal_cdev);
    mutex_lock((((&raw mut (*(r#priv)).tcdev_lock)) as *mut mutex));
    {
        icnss_tcdev = { {
}
((((((((*((((&raw mut (*(r#priv)).icnss_tcdev_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_thermal_cdev) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut icnss_thermal_cdev = { {
}
(((((((((*(icnss_tcdev)).tcdev_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_thermal_cdev) }; icnss_tcdev = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(icnss_tcdev)).tcdev_list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(r#priv)).icnss_tcdev_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(icnss_tcdev)).tcdev_id) != (tcdev_id)) {
                continue '__kf_loop_1;
            }
            (*(thermal_state)) = (*(icnss_tcdev)).curr_thermal_state;
            mutex_unlock((((&raw mut (*(r#priv)).tcdev_lock)) as *mut mutex));
            {
                (0 as i32);
                ipc_log_string(icnss_ipc_log_context, ((b"icnss2: Cooling device current state: %ld, for cdev id %d\0".as_ptr()) as *const u8), (*(icnss_tcdev)).curr_thermal_state, tcdev_id);
            }
            return (0 as i32);
        }
    }
    mutex_unlock((((&raw mut (*(r#priv)).tcdev_lock)) as *mut mutex));
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"icnss2: Cooling device ID not found: %d\0".as_ptr()) as *const u8), tcdev_id);
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 4190
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_qmi_send(mut dev: *mut device, mut r#type: i32, mut cmd: *mut core::ffi::c_void, mut cmd_len: i32, mut cb_ctx: *mut core::ffi::c_void, mut cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, i32) -> i32>) -> i32 {
    let mut r#priv: *mut icnss_priv = icnss_get_plat_priv();
    let mut ret: i32 = 0 as i32;
    if (!(!(r#priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(r#priv)).get_info_cb = cb;
    (*(r#priv)).get_info_cb_ctx = cb_ctx;
    ret = icnss_wlfw_get_info_send_sync(r#priv, r#type, cmd, cmd_len);
    if (ret) != 0 {
        (*(r#priv)).get_info_cb = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, i32) -> i32>::None);
        (*(r#priv)).get_info_cb_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    return ret;
}

// source line 4216
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_register_driver_async_data_cb(mut dev: *mut device, mut cb_ctx: *mut core::ffi::c_void, mut cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u16, *mut core::ffi::c_void, i32) -> i32>) -> i32 {
    let mut plat_priv: *mut icnss_priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(plat_priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(plat_priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(plat_priv)).get_driver_async_data_cb = cb;
    (*(plat_priv)).get_driver_async_data_ctx = cb_ctx;
    return (0 as i32);
}

// source line 4235
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __icnss_register_driver(mut ops: *mut icnss_driver_ops, mut owner: *mut module, mut mod_name: *const u8) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut r#priv: *mut icnss_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_priv);
    '__lbl_out: {
        ret = (0 as i32);
        r#priv = icnss_get_plat_priv();
        if (((!(!(r#priv).is_null()))) || ((!(!((*(r#priv)).pdev).is_null())))) {
            {
                (0 as i32);
                ipc_log_string(icnss_ipc_log_long_context, ((b"icnss2: icnss2 is not ready for register driver\n\0".as_ptr()) as *const u8));
            }
            ret = ((11 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2: Registering driver, state: 0x%lx\n\0".as_ptr()) as *const u8), (*(r#priv)).state);
        }
        if !((*(r#priv)).ops).is_null() {
            {
                { {
}
_printk(((b"%sicnss2: Driver already registered\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Driver already registered\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
            }
            ret = ((17 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        if (!(!((*(ops)).dev_info).is_null())) {
            {
                { {
}
_printk(((b"%sicnss2: WLAN driver devinfo is null, Reject wlan driver loading\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: WLAN driver devinfo is null, Reject wlan driver loading\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
            }
            return ((22 as i32)).wrapping_neg();
        }
        if (!((icnss_dev_id_match(r#priv, (*(ops)).dev_info)) != 0)) {
            {
                { {
}
_printk(((b"%sicnss2: WLAN driver dev name is %s, not supported by platform driver\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (((&raw mut (*((*(ops)).dev_info)).name)) as *mut u8)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: WLAN driver dev name is %s, not supported by platform driver\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*((*(ops)).dev_info)).name)) as *mut u8));
            }
            return ((19 as i32)).wrapping_neg();
        }
        if (((!(((*(ops)).probe).is_some()))) || ((!(((*(ops)).remove).is_some())))) {
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        ret = icnss_driver_event_post(r#priv, (((3 as i32)) as u32), (0 as u32), ((ops) as *mut core::ffi::c_void));
        if ((ret) == (((4 as i32)).wrapping_neg())) {
            ret = (0 as i32);
        }
    } // label: out
    return ret;
    0 as i32
}

// source line 4282
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_unregister_driver(mut ops: *mut icnss_driver_ops) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut r#priv: *mut icnss_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_priv);
    '__lbl_out: {
        r#priv = icnss_get_plat_priv();
        if (((!(!(r#priv).is_null()))) || ((!(!((*(r#priv)).pdev).is_null())))) {
            ret = ((19 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        {
            { {
}
_printk(((b"%sicnss2: Unregistering driver, state: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8), (*(r#priv)).state) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Unregistering driver, state: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(r#priv)).state);
        }
        if (!(!((*(r#priv)).ops).is_null())) {
            {
                { {
}
_printk(((b"%sicnss2: Driver not registered\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Driver not registered\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
            }
            ret = ((2 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        ret = icnss_driver_event_post(r#priv, (((4 as i32)) as u32), (((3 as u64)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    } // label: out
    return ret;
    0 as i32
}

// source line 4344
unsafe extern "C" fn icnss_get_msi_assignment(mut r#priv: *mut icnss_priv) -> i32 {
    if (((*(r#priv)).device_id) == ((((26448 as i32)) as u64))) {
        (*(r#priv)).msi_config = (((&raw mut (msi_config_wcn6750))) as *mut icnss_msi_config);
    } else {
        if (((*(r#priv)).device_id) == ((((25680 as i32)) as u64))) {
            (*(r#priv)).msi_config = (((&raw mut (msi_config_wcn6450))) as *mut icnss_msi_config);
        } else {
            if (((*(r#priv)).device_id) == ((((30544 as i32)) as u64))) {
                (*(r#priv)).msi_config = (((&raw mut (msi_config_wcn7750))) as *mut icnss_msi_config);
            } else {
                if (((*(r#priv)).device_id) == ((((34640 as i32)) as u64))) {
                    (*(r#priv)).msi_config = (((&raw mut (msi_config_wcn8750))) as *mut icnss_msi_config);
                }
            }
        }
    }
    return (0 as i32);
}

// source line 4358
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_get_user_msi_assignment(mut dev: *mut device, mut user_name: *mut u8, mut num_vectors: *mut i32, mut user_base_data: *mut u32, mut base_vector: *mut u32) -> i32 {
    let mut r#priv: *mut icnss_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_priv);
    let mut msi_config: *mut icnss_msi_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_msi_config);
    let mut idx: i32 = 0 as i32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                r#priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
                if (!(!(r#priv).is_null())) {
                    return ((19 as i32)).wrapping_neg();
                }
                msi_config = (*(r#priv)).msi_config;
                if (!(!(msi_config).is_null())) {
                    {
                        { {
}
_printk(((b"%sicnss2: MSI is not supported.\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: MSI is not supported.\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
                    }
                    return ((22 as i32)).wrapping_neg();
                }
                idx = (0 as i32);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_fcond_0
            1 => {
                if (!(((idx) < ((*(msi_config)).total_users)))) {
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                if (!(((strcmp(((user_name) as *const u8), ((((*((*(msi_config)).users).wrapping_offset((idx) as isize))).name) as *const u8))) == ((0 as i32))))) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                (*(num_vectors)) = ((*((*(msi_config)).users).wrapping_offset((idx) as isize))).num_vectors;
                (*(user_base_data)) = ((((*((*(msi_config)).users).wrapping_offset((idx) as isize))).base_vector).wrapping_add((*(r#priv)).msi_base_data));
                (*(base_vector)) = ((*((*(msi_config)).users).wrapping_offset((idx) as isize))).base_vector;
                if ({ let __lp = ((((((&raw mut (print_optimize).msi_log_chk)) as *mut i32)).wrapping_offset((idx) as isize))) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) != 0 {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                {
                    (0 as i32);
                    ipc_log_string(icnss_ipc_log_context, ((b"icnss2: Assign MSI to user: %s, num_vectors: %d, user_base_data: %u, base_vector: %u\n\0".as_ptr()) as *const u8), user_name, (*(num_vectors)), (*(user_base_data)), (*(base_vector)));
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: skip_print
            2 => {
                return (0 as i32);
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_if_end_1
            3 => {
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_fstep_0
            4 => {
                { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 5;
                continue '__kforge_sm;
            }
            // label: __kf_fend_0
            5 => {
                {
                    { {
}
_printk(((b"%sicnss2: Failed to find MSI assignment for %s!\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), user_name) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Failed to find MSI assignment for %s!\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), user_name);
                }
                return ((22 as i32)).wrapping_neg();
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 4400
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_get_msi_irq(mut dev: *mut device, mut vector: u32) -> i32 {
    let mut r#priv: *mut icnss_priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
    let mut irq_num: i32 = (((*((((&raw mut (*(r#priv)).srng_irqs)) as *mut u32)).wrapping_offset((vector) as isize))) as i32);
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"icnss2: Get IRQ number %d for vector index %d\n\0".as_ptr()) as *const u8), irq_num, vector);
    }
    return irq_num;
}

// source line 4413
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_get_msi_address(mut dev: *mut device, mut msi_addr_low: *mut u32, mut msi_addr_high: *mut u32) {
    let mut r#priv: *mut icnss_priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
    (*(msi_addr_low)) = (((((*(r#priv)).msi_addr_iova) & ((((4294967295 as u32)) as u64)))) as u32);
    (*(msi_addr_high)) = (((((((*(r#priv)).msi_addr_iova) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32);
}

// source line 4424
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_ce_request_irq(mut dev: *mut device, mut ce_id: u32, mut handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, mut flags: u64, mut name: *const u8, mut ctx: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut irq: u32 = 0 as u32;
    let mut irq_entry: *mut ce_irq_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_irq_list);
    let mut r#priv: *mut icnss_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_priv);
    '__lbl_out: {
        ret = (0 as i32);
        r#priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
        if (((!(!(r#priv).is_null()))) || ((!(!((*(r#priv)).pdev).is_null())))) {
            ret = ((19 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_long_context, ((b"icnss2: CE request IRQ: %d, state: 0x%lx\n\0".as_ptr()) as *const u8), ce_id, (*(r#priv)).state);
        }
        if ((ce_id) >= ((((12 as i32)) as u32))) {
            {
                { {
}
_printk(((b"%sicnss2: Invalid CE ID, ce_id: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ce_id) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Invalid CE ID, ce_id: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ce_id);
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        irq = (*((((&raw mut (*(r#priv)).ce_irqs)) as *mut u32)).wrapping_offset((ce_id) as isize));
        irq_entry = (((((((&raw mut (*(r#priv)).ce_irq_list)) as *mut ce_irq_list)).wrapping_offset((ce_id) as isize))) as *mut ce_irq_list);
        if ((((*(irq_entry)).handler).is_some()) || (((*(irq_entry)).irq) != 0)) {
            {
                { {
}
_printk(((b"%sicnss2: IRQ already requested: %d, ce_id: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), irq, ce_id) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: IRQ already requested: %d, ce_id: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), irq, ce_id);
            }
            ret = ((17 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        ret = request_irq(irq, handler, flags, name, ctx);
        if (ret) != 0 {
            {
                { {
}
_printk(((b"%sicnss2: IRQ request failed: %d, ce_id: %d, ret: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), irq, ce_id, ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: IRQ request failed: %d, ce_id: %d, ret: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), irq, ce_id, ret);
            }
            break '__lbl_out;
        }
        (*(irq_entry)).irq = ((irq) as i32);
        (*(irq_entry)).handler = handler;
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_long_context, ((b"icnss2: IRQ requested: %d, ce_id: %d\n\0".as_ptr()) as *const u8), irq, ce_id);
        }
        { let __lp = ((&raw mut ((*((((&raw mut ((*(penv)).stats).ce_irqs)) as *mut __anon_rec_91b21beab416)).wrapping_offset((ce_id) as isize))).request)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    } // label: out
    return ret;
    0 as i32
}

// source line 4472
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_ce_free_irq(mut dev: *mut device, mut ce_id: u32, mut ctx: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut irq: u32 = 0 as u32;
    let mut irq_entry: *mut ce_irq_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_irq_list);
    '__lbl_out: {
        ret = (0 as i32);
        if (((((!(!(penv).is_null()))) || ((!(!((*(penv)).pdev).is_null()))))) || ((!(!(dev).is_null())))) {
            ret = ((19 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_long_context, ((b"icnss2: CE free IRQ: %d, state: 0x%lx\n\0".as_ptr()) as *const u8), ce_id, (*(penv)).state);
        }
        if ((ce_id) >= ((((12 as i32)) as u32))) {
            {
                { {
}
_printk(((b"%sicnss2: Invalid CE ID to free, ce_id: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ce_id) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Invalid CE ID to free, ce_id: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ce_id);
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        irq = (*((((&raw mut (*(penv)).ce_irqs)) as *mut u32)).wrapping_offset((ce_id) as isize));
        irq_entry = (((((((&raw mut (*(penv)).ce_irq_list)) as *mut ce_irq_list)).wrapping_offset((ce_id) as isize))) as *mut ce_irq_list);
        if (((!(((*(irq_entry)).handler).is_some()))) || ((!(((*(irq_entry)).irq) != 0)))) {
            {
                { {
}
_printk(((b"%sicnss2: IRQ not requested: %d, ce_id: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), irq, ce_id) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: IRQ not requested: %d, ce_id: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), irq, ce_id);
            }
            ret = ((17 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        free_irq(irq, ctx);
        (*(irq_entry)).irq = (0 as i32);
        (*(irq_entry)).handler = (Option::<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>::None);
        { let __lp = ((&raw mut ((*((((&raw mut ((*(penv)).stats).ce_irqs)) as *mut __anon_rec_91b21beab416)).wrapping_offset((ce_id) as isize))).free)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    } // label: out
    return ret;
    0 as i32
}

// source line 4508
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_enable_irq(mut dev: *mut device, mut ce_id: u32) {
    let mut irq: u32 = 0 as u32;
    if (((((!(!(penv).is_null()))) || ((!(!((*(penv)).pdev).is_null()))))) || ((!(!(dev).is_null())))) {
        {
            { {
}
_printk(((b"%sicnss2: Platform driver not initialized\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Platform driver not initialized\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return;
    }
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_long_context, ((b"icnss2: Enable IRQ: ce_id: %d, state: 0x%lx\n\0".as_ptr()) as *const u8), ce_id, (*(penv)).state);
    }
    if ((ce_id) >= ((((12 as i32)) as u32))) {
        {
            { {
}
_printk(((b"%sicnss2: Invalid CE ID to enable IRQ, ce_id: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ce_id) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Invalid CE ID to enable IRQ, ce_id: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ce_id);
        }
        return;
    }
    { let __lp = ((&raw mut ((*((((&raw mut ((*(penv)).stats).ce_irqs)) as *mut __anon_rec_91b21beab416)).wrapping_offset((ce_id) as isize))).enable)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    irq = (*((((&raw mut (*(penv)).ce_irqs)) as *mut u32)).wrapping_offset((ce_id) as isize));
    enable_irq(irq);
}

// source line 4532
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_disable_irq(mut dev: *mut device, mut ce_id: u32) {
    let mut irq: u32 = 0 as u32;
    if (((((!(!(penv).is_null()))) || ((!(!((*(penv)).pdev).is_null()))))) || ((!(!(dev).is_null())))) {
        {
            { {
}
_printk(((b"%sicnss2: Platform driver not initialized\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Platform driver not initialized\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return;
    }
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_long_context, ((b"icnss2: Disable IRQ: ce_id: %d, state: 0x%lx\n\0".as_ptr()) as *const u8), ce_id, (*(penv)).state);
    }
    if ((ce_id) >= ((((12 as i32)) as u32))) {
        {
            { {
}
_printk(((b"%sicnss2: Invalid CE ID to disable IRQ, ce_id: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ce_id) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Invalid CE ID to disable IRQ, ce_id: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ce_id);
        }
        return;
    }
    irq = (*((((&raw mut (*(penv)).ce_irqs)) as *mut u32)).wrapping_offset((ce_id) as isize));
    disable_irq(irq);
    { let __lp = ((&raw mut ((*((((&raw mut ((*(penv)).stats).ce_irqs)) as *mut __anon_rec_91b21beab416)).wrapping_offset((ce_id) as isize))).disable)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
}

// source line 4557
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_get_soc_info(mut dev: *mut device, mut info: *mut icnss_soc_info) -> i32 {
    let mut fw_build_timestamp: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut r#priv: *mut icnss_priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
    if (!(!(r#priv).is_null())) {
        {
            { {
}
_printk(((b"%sicnss2: Platform driver not initialized\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Platform driver not initialized\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*(info)).v_addr = (*(r#priv)).mem_base_va;
    (*(info)).p_addr = (*(r#priv)).mem_base_pa;
    (*(info)).chip_id = ((*(r#priv)).chip_info).chip_id;
    (*(info)).chip_family = ((*(r#priv)).chip_info).chip_family;
    (*(info)).board_id = (*(r#priv)).board_id;
    (*(info)).soc_id = (*(r#priv)).soc_id;
    (*(info)).fw_version = ((*(r#priv)).fw_version_info).fw_version;
    fw_build_timestamp = (((&raw mut ((*(r#priv)).fw_version_info).fw_build_timestamp)) as *mut u8);
    (*(fw_build_timestamp).wrapping_offset(((32 as i32)) as isize)) = (0 as u8);
    sized_strscpy((((&raw mut (*(info)).fw_build_timestamp)) as *mut u8), (((((&raw mut ((*(r#priv)).fw_version_info).fw_build_timestamp)) as *mut u8)) as *const u8), (((33 as i32)) as u64));
    sized_strscpy((((&raw mut (*(info)).fw_build_id)) as *mut u8), (((((&raw mut (*(r#priv)).fw_build_id)) as *mut u8)) as *const u8), (((129 as i32)) as u64));
    (*(info)).rd_card_chain_cap = (*(r#priv)).rd_card_chain_cap;
    (*(info)).phy_he_channel_width_cap = (*(r#priv)).phy_he_channel_width_cap;
    (*(info)).phy_qam_cap = (*(r#priv)).phy_qam_cap;
    memcpy((((((&raw mut (*(info)).dev_mem_info)) as *mut [icnss_dev_mem_info; 4])) as *mut core::ffi::c_void), (((((&raw mut (*(r#priv)).dev_mem_info)) as *mut [icnss_dev_mem_info; 4])) as *const core::ffi::c_void), (64u64));
    return (0 as i32);
}

// source line 4591
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_get_mhi_state(mut dev: *mut device) -> i32 {
    let mut r#priv: *mut icnss_priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
    if (!(!(r#priv).is_null())) {
        {
            { {
}
_printk(((b"%sicnss2: Platform driver not initialized\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Platform driver not initialized\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*(r#priv)).mhi_state_info_va).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    return ((ioread32((((*(r#priv)).mhi_state_info_va) as *const core::ffi::c_void))) as i32);
}

// source line 4607
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_set_fw_log_mode(mut dev: *mut device, mut fw_log_mode: u8) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut r#priv: *mut icnss_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_priv);
    if (!(!(dev).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    r#priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
    if (!(!(r#priv).is_null())) {
        {
            { {
}
_printk(((b"%sicnss2: Platform driver not initialized\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Platform driver not initialized\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(penv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((13 as i32)) as u64), (((((&raw mut (*(penv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((13 as i32)) as u64), (((((&raw mut (*(penv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0) || ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(penv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(penv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(penv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
        {
            { {
}
_printk(((b"%sicnss2: FW down, ignoring fw_log_mode state: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (*(r#priv)).state) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: FW down, ignoring fw_log_mode state: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(r#priv)).state);
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"icnss2: FW log mode: %u\n\0".as_ptr()) as *const u8), ((fw_log_mode) as i32));
    }
    ret = wlfw_ini_send_sync_msg(r#priv, fw_log_mode);
    if (ret) != 0 {
        { {
}
_printk(((b"%sicnss2: Fail to send ini, ret = %d, fw_log_mode: %u\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret, ((fw_log_mode) as i32)) };
        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Fail to send ini, ret = %d, fw_log_mode: %u\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret, ((fw_log_mode) as i32));
    }
    return ret;
}

// source line 4639
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_force_wake_request(mut dev: *mut device) -> i32 {
    let mut r#priv: *mut icnss_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_priv);
    if (!(!(dev).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    r#priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
    if (!(!(r#priv).is_null())) {
        {
            { {
}
_printk(((b"%sicnss2: Platform driver not initialized\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Platform driver not initialized\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((13 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((13 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0) || ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_soc_wake_context, ((b"icnss2: FW down, ignoring SOC Wake request state: 0x%lx\n\0".as_ptr()) as *const u8), (*(r#priv)).state);
        }
        return ((22 as i32)).wrapping_neg();
    }
    if atomic_inc_not_zero((((&raw mut (*(r#priv)).soc_wake_ref_count)) as *mut atomic_t)) {
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_soc_wake_context, ((b"icnss2: SOC already awake, Ref count: %d\0".as_ptr()) as *const u8), atomic_read((((((&raw mut (*(r#priv)).soc_wake_ref_count)) as *mut atomic_t)) as *const atomic_t)));
        }
        return (0 as i32);
    }
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_soc_wake_context, ((b"icnss2: Calling SOC Wake request, Ref_count: %d\0".as_ptr()) as *const u8), atomic_read((((((&raw mut (*(r#priv)).soc_wake_ref_count)) as *mut atomic_t)) as *const atomic_t)));
    }
    icnss_soc_wake_event_post(r#priv, (0 as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 4676
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_force_wake_release(mut dev: *mut device) -> i32 {
    let mut r#priv: *mut icnss_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_priv);
    if (!(!(dev).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    r#priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
    if (!(!(r#priv).is_null())) {
        {
            { {
}
_printk(((b"%sicnss2: Platform driver not initialized\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Platform driver not initialized\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((13 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((13 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0) || ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_soc_wake_context, ((b"icnss2: FW down, ignoring SOC Wake release state: 0x%lx\n\0".as_ptr()) as *const u8), (*(r#priv)).state);
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_soc_wake_context, ((b"icnss2: Calling SOC Wake response, Ref_count: %d\0".as_ptr()) as *const u8), atomic_read((((((&raw mut (*(r#priv)).soc_wake_ref_count)) as *mut atomic_t)) as *const atomic_t)));
    }
    if (((atomic_read((((((&raw mut (*(r#priv)).soc_wake_ref_count)) as *mut atomic_t)) as *const atomic_t))) != 0) && ((icnss_atomic_dec_if_greater_one((((&raw mut (*(r#priv)).soc_wake_ref_count)) as *mut atomic_t))) != 0)) {
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_soc_wake_context, ((b"icnss2: SOC previous release pending, Ref count: %d\0".as_ptr()) as *const u8), atomic_read((((((&raw mut (*(r#priv)).soc_wake_ref_count)) as *mut atomic_t)) as *const atomic_t)));
        }
        return (0 as i32);
    }
    icnss_soc_wake_event_post(r#priv, (((1 as i32)) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 4714
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_is_device_awake(mut dev: *mut device) -> i32 {
    let mut r#priv: *mut icnss_priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
    if (!(!(r#priv).is_null())) {
        {
            { {
}
_printk(((b"%sicnss2: Platform driver not initialized\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Platform driver not initialized\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_smp2p_context, ((b"icnss2: SOC wake ref_count: %d\n\0".as_ptr()) as *const u8), atomic_read((((((&raw mut (*(r#priv)).soc_wake_ref_count)) as *mut atomic_t)) as *const atomic_t)));
    }
    return atomic_read((((((&raw mut (*(r#priv)).soc_wake_ref_count)) as *mut atomic_t)) as *const atomic_t));
}

// source line 4729
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_is_pci_ep_awake(mut dev: *mut device) -> i32 {
    let mut r#priv: *mut icnss_priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
    if (!(!(r#priv).is_null())) {
        {
            { {
}
_printk(((b"%sicnss2: Platform driver not initialized\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Platform driver not initialized\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*(r#priv)).mhi_state_info_va).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    return ((ioread32(((((((*(r#priv)).mhi_state_info_va) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void))) as i32);
}

// source line 4745
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_athdiag_read(mut dev: *mut device, mut offset: u32, mut mem_type: u32, mut data_len: u32, mut output: *mut u8) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut r#priv: *mut icnss_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_priv);
    '__lbl_out: {
        ret = (0 as i32);
        r#priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
        if (((*(r#priv)).magic) != ((((1522293436 as i32)) as u32))) {
            {
                { {
}
_printk(((b"%sicnss2: Invalid drvdata for diag read: dev %pK, data %pK, magic 0x%x\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), dev, r#priv, (*(r#priv)).magic) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Invalid drvdata for diag read: dev %pK, data %pK, magic 0x%x\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), dev, r#priv, (*(r#priv)).magic);
            }
            return ((22 as i32)).wrapping_neg();
        }
        if (((((!(!(output).is_null()))) || (((data_len) == ((0 as u32)))))) || (((data_len) > ((((6144 as i32)) as u32))))) {
            {
                { {
}
_printk(((b"%sicnss2: Invalid parameters for diag read: output %pK, data_len %u\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), output, data_len) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Invalid parameters for diag read: output %pK, data_len %u\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), output, data_len);
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        if (((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0))) || ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
            {
                { {
}
_printk(((b"%sicnss2: Invalid state for diag read: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (*(r#priv)).state) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Invalid state for diag read: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(r#priv)).state);
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        ret = wlfw_athdiag_read_send_sync_msg(r#priv, offset, mem_type, data_len, output);
    } // label: out
    return ret;
    0 as i32
}

// source line 4781
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_athdiag_write(mut dev: *mut device, mut offset: u32, mut mem_type: u32, mut data_len: u32, mut input: *mut u8) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut r#priv: *mut icnss_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_priv);
    '__lbl_out: {
        ret = (0 as i32);
        r#priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
        if (((*(r#priv)).magic) != ((((1522293436 as i32)) as u32))) {
            {
                { {
}
_printk(((b"%sicnss2: Invalid drvdata for diag write: dev %pK, data %pK, magic 0x%x\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), dev, r#priv, (*(r#priv)).magic) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Invalid drvdata for diag write: dev %pK, data %pK, magic 0x%x\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), dev, r#priv, (*(r#priv)).magic);
            }
            return ((22 as i32)).wrapping_neg();
        }
        if (((((!(!(input).is_null()))) || (((data_len) == ((0 as u32)))))) || (((data_len) > ((((6144 as i32)) as u32))))) {
            {
                { {
}
_printk(((b"%sicnss2: Invalid parameters for diag write: input %pK, data_len %u\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), input, data_len) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Invalid parameters for diag write: input %pK, data_len %u\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), input, data_len);
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        if (((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0))) || ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
            {
                { {
}
_printk(((b"%sicnss2: Invalid state for diag write: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (*(r#priv)).state) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Invalid state for diag write: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(r#priv)).state);
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        ret = wlfw_athdiag_write_send_sync_msg(r#priv, offset, mem_type, data_len, input);
    } // label: out
    return ret;
    0 as i32
}

// source line 4817
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_wlan_enable(mut dev: *mut device, mut config: *mut icnss_wlan_enable_cfg, mut mode: u32, mut host_version: *const u8) -> i32 {
    let mut r#priv: *mut icnss_priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
    let mut temp: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((13 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((13 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0) || ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
        {
            { {
}
_printk(((b"%sicnss2: FW down, ignoring wlan_enable state: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (*(r#priv)).state) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: FW down, ignoring wlan_enable state: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(r#priv)).state);
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((16 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((16 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        {
            { {
}
_printk(((b"%sicnss2: Already Mode on, ignoring wlan_enable state: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (*(r#priv)).state) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Already Mode on, ignoring wlan_enable state: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(r#priv)).state);
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((((((((*(r#priv)).wpss_supported) as i32)) != 0) && ((!((((*(r#priv)).dms).nv_mac_not_prov) != 0))))) && ((!((((*(r#priv)).dms).mac_valid) != 0)))) {
        icnss_setup_dms_mac(r#priv);
    }
    if (((((((*(r#priv)).device_id) == ((((26448 as i32)) as u64)))) || ((((*(r#priv)).device_id) == ((((30544 as i32)) as u64)))))) || ((((*(r#priv)).device_id) == ((((34640 as i32)) as u64))))) {
        if (!((icnss_get_temperature(r#priv, (((&raw mut (temp))) as *mut i32))) != 0)) {
            {
                (0 as i32);
                ipc_log_string(icnss_ipc_log_context, ((b"icnss2: Temperature: %d\n\0".as_ptr()) as *const u8), temp);
            }
            if ((temp) < ((5000 as i32))) {
                icnss_set_wlan_en_delay(r#priv);
            }
        }
    }
    if (((*(r#priv)).device_id) == ((((25680 as i32)) as u64))) {
        icnss_hw_power_off(r#priv);
    }
    ret = icnss_send_wlan_enable_to_fw(r#priv, config, mode, host_version);
    if (((*(r#priv)).device_id) == ((((25680 as i32)) as u64))) {
        icnss_hw_power_on(r#priv);
    }
    return ret;
}

// source line 4863
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_wlan_disable(mut dev: *mut device, mut mode: u32) -> i32 {
    let mut r#priv: *mut icnss_priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((13 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((13 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2: FW down, ignoring wlan_disable state: 0x%lx\n\0".as_ptr()) as *const u8), (*(r#priv)).state);
        }
        return (0 as i32);
    }
    return icnss_send_wlan_disable_to_fw(r#priv);
}

// source line 4877
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_is_qmi_disable(mut dev: *mut device) -> bool {
    return ((if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(penv)).ctrl_params).quirks)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut ((*(penv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut ((*(penv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) })) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
}

// source line 4883
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_get_ce_id(mut dev: *mut device, mut irq: i32) -> i32 {
    let mut i: i32 = 0 as i32;
    if (((((!(!(penv).is_null()))) || ((!(!((*(penv)).pdev).is_null()))))) || ((!(!(dev).is_null())))) {
        return ((19 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((12 as i32)))) { break '__kf_loop_1; }
            if (((*((((&raw mut (*(penv)).ce_irqs)) as *mut u32)).wrapping_offset((i) as isize))) == (((irq) as u32))) {
                return i;
            }
        }
    }
    {
        { {
}
_printk(((b"%sicnss2: No matching CE id for irq %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), irq) };
        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: No matching CE id for irq %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), irq);
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 4901
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_get_irq(mut dev: *mut device, mut ce_id: i32) -> i32 {
    let mut irq: i32 = 0 as i32;
    if (((((!(!(penv).is_null()))) || ((!(!((*(penv)).pdev).is_null()))))) || ((!(!(dev).is_null())))) {
        return ((19 as i32)).wrapping_neg();
    }
    if ((ce_id) >= ((12 as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    irq = (((*((((&raw mut (*(penv)).ce_irqs)) as *mut u32)).wrapping_offset((ce_id) as isize))) as i32);
    return irq;
}

// source line 4917
unsafe extern "C" fn icnss_get_audio_iommu_domain(mut r#priv: *mut icnss_priv) -> i32 {
    let mut audio_ion_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut audio_ion_pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    audio_ion_node = of_find_compatible_node((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), ((b"qcom,msm-audio-ion\0".as_ptr()) as *const u8));
    if (!(!(audio_ion_node).is_null())) {
        {
            { {
}
_printk(((b"%sicnss2: Unable to get Audio ion node\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Unable to get Audio ion node\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((22 as i32)).wrapping_neg();
    }
    audio_ion_pdev = of_find_device_by_node(audio_ion_node);
    of_node_put(audio_ion_node);
    if (!(!(audio_ion_pdev).is_null())) {
        {
            { {
}
_printk(((b"%sicnss2: Unable to get Audio ion platform device\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Unable to get Audio ion platform device\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*(r#priv)).audio_iommu_domain = iommu_get_domain_for_dev((((&raw mut (*(audio_ion_pdev)).dev)) as *mut device));
    put_device((((&raw mut (*(audio_ion_pdev)).dev)) as *mut device));
    if (!(!((*(r#priv)).audio_iommu_domain).is_null())) {
        {
            { {
}
_printk(((b"%sicnss2: Unable to get Audio ion iommu domain\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Unable to get Audio ion iommu domain\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 4947
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_get_audio_shared_iommu_group_cap(mut dev: *mut device) -> bool {
    let mut r#priv: *mut icnss_priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
    let mut direct_link_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut icnss_iommu_group_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut direct_link_iommu_group_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    if (!(!(r#priv).is_null())) {
        return ((0 as i32)) != 0;
    }
    direct_link_node = of_find_compatible_node((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), ((b"qcom,icnss-direct-link\0".as_ptr()) as *const u8));
    if (!(!(direct_link_node).is_null())) {
        {
            { {
}
_printk(((b"%sicnss2: Unable to get direct link node\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Unable to get direct link node\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((0 as i32)) != 0;
    }
    direct_link_iommu_group_node = of_parse_phandle(((direct_link_node) as *const device_node), ((b"qcom,iommu-group\0".as_ptr()) as *const u8), (0 as i32));
    of_node_put(direct_link_node);
    if (!(!(direct_link_iommu_group_node).is_null())) {
        {
            { {
}
_printk(((b"%sicnss2: Unable to get direct link iommu group phandle\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Unable to get direct link iommu group phandle\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((0 as i32)) != 0;
    }
    of_node_put(direct_link_iommu_group_node);
    icnss_iommu_group_node = of_parse_phandle((((*(dev)).of_node) as *const device_node), ((b"qcom,iommu-group\0".as_ptr()) as *const u8), (0 as i32));
    if (!(!(icnss_iommu_group_node).is_null())) {
        {
            { {
}
_printk(((b"%sicnss2: Unable to get cnss iommu group phandle\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Unable to get cnss iommu group phandle\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((0 as i32)) != 0;
    }
    of_node_put(icnss_iommu_group_node);
    if ((icnss_iommu_group_node) == (direct_link_iommu_group_node)) {
        (*(r#priv)).is_audio_shared_iommu_group = ((1 as i32)) != 0;
        {
            { {
}
_printk(((b"%sicnss2: CNSS and direct link share IOMMU group\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: CNSS and direct link share IOMMU group\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
    } else {
        {
            { {
}
_printk(((b"%sicnss2: CNSS and direct link do not share IOMMU group\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: CNSS and direct link do not share IOMMU group\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
    }
    return (*(r#priv)).is_audio_shared_iommu_group;
}

// source line 4993
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_get_direct_link_sid(mut dev: *mut device, mut sid: *mut u16) -> i32 {
    let mut r#priv: *mut icnss_priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
    let mut direct_link_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut iommu_spec: of_phandle_args = { let mut __init: of_phandle_args = core::mem::zeroed();
__init.args_count = (1 as i32);
__init };
    if (!(!(r#priv).is_null())) {
        return (0 as i32);
    }
    direct_link_node = of_find_compatible_node((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), ((b"qcom,icnss-direct-link\0".as_ptr()) as *const u8));
    if (!(!(direct_link_node).is_null())) {
        {
            { {
}
_printk(((b"%sicnss2: Unable to get direct link node\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Unable to get direct link node\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((19 as i32)).wrapping_neg();
    }
    if (of_parse_phandle_with_args(((direct_link_node) as *const device_node), ((b"iommus\0".as_ptr()) as *const u8), ((b"#iommu-cells\0".as_ptr()) as *const u8), (0 as i32), (((&raw mut (iommu_spec))) as *mut of_phandle_args))) != 0 {
        of_node_put(direct_link_node);
        {
            { {
}
_printk(((b"%sicnss2: Unable to parse iommus property\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Unable to parse iommus property\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((19 as i32)).wrapping_neg();
    }
    of_node_put(direct_link_node);
    of_node_put((iommu_spec).np);
    (*(sid)) = (((((*((((&raw mut (iommu_spec).args)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((31 as i32)) as u32)))) as u16);
    {
        { {
}
_printk(((b"%sicnss2: Direct link SID value:%u\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8), (((*(sid))) as i32)) };
        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Direct link SID value:%u\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((*(sid))) as i32));
    }
    return (0 as i32);
}

// source line 5030
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_get_fw_direct_link_cap(mut dev: *mut device) -> bool {
    let mut r#priv: *mut icnss_priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
    if (!(!(r#priv).is_null())) {
        return ((0 as i32)) != 0;
    }
    return (*(r#priv)).fw_direct_link_support;
}

// source line 5048
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_audio_is_direct_link_supported(mut dev: *mut device) -> bool {
    let mut r#priv: *mut icnss_priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
    let mut is_supported: bool = ((0 as i32)) != 0;
    if (!(!(r#priv).is_null())) {
        {
            { {
}
_printk(((b"%sicnss2: plat_priv not available to check audio direct link cap\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: plat_priv not available to check audio direct link cap\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return is_supported;
    }
    if ((icnss_get_audio_iommu_domain(r#priv)) == ((0 as i32))) {
        is_supported = ((1 as i32)) != 0;
    }
    return is_supported;
}

// source line 5065
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_smmu_get_domain(mut dev: *mut device) -> *mut iommu_domain {
    let mut r#priv: *mut icnss_priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
    if (!(!(r#priv).is_null())) {
        {
            { {
}
_printk(((b"%sicnss2: Invalid drvdata: dev %pK\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), dev) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Invalid drvdata: dev %pK\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), dev);
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut iommu_domain);
    }
    return (*(r#priv)).iommu_domain;
}

// source line 5081
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_get_wifi_kobj(mut dev: *mut device) -> *mut kobject {
    let mut r#priv: *mut icnss_priv = icnss_get_plat_priv();
    if (!(!(r#priv).is_null())) {
        {
            { {
}
_printk(((b"%sicnss2: Platform priv is NULL\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Platform priv is NULL\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut kobject);
    }
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"icnss2: Successfully returned wifi kobj\n\0".as_ptr()) as *const u8));
    }
    return (*(r#priv)).wifi_kobj;
}

// source line 5103
unsafe extern "C" fn icnss_iommu_map(mut domain: *mut iommu_domain, mut iova: u64, mut paddr: u64, mut size: u64, mut prot: i32) -> i32 {
    return iommu_map(domain, iova, paddr, size, prot, (3264 as u32));
}

// source line 5110
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_audio_smmu_map(mut dev: *mut device, mut paddr: u64, mut iova: u64, mut size: u64) -> i32 {
    let mut r#priv: *mut icnss_priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
    let mut page_offset: u32 = 0 as u32;
    if (!(!(r#priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    if (!(!((*(r#priv)).audio_iommu_domain).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (*(r#priv)).is_audio_shared_iommu_group {
        return (0 as i32);
    }
    page_offset = ((((iova) & ((4095 as u64)))) as u32);
    if ((((((page_offset) as u64)).wrapping_add(size))) > ((4096 as u64))) {
        { let __old = size; let __nv = __old.wrapping_add((4096 as u64)); size = __nv; __nv };
    }
    { let __old = iova; let __nv = __old.wrapping_sub(((page_offset) as u64)); iova = __nv; __nv };
    { let __old = paddr; let __nv = __old.wrapping_sub(((page_offset) as u64)); paddr = __nv; __nv };
    return icnss_iommu_map((*(r#priv)).audio_iommu_domain, iova, paddr, { let mut __y: u64 = (4096 as u64);
(({ let __a: u64 = ((size).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) }, (7 as i32));
}

// source line 5138
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_audio_smmu_unmap(mut dev: *mut device, mut iova: u64, mut size: u64) {
    let mut r#priv: *mut icnss_priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
    let mut page_offset: u32 = 0 as u32;
    if (((((!(!(r#priv).is_null()))) || ((!(!((*(r#priv)).audio_iommu_domain).is_null()))))) || (((((*(r#priv)).is_audio_shared_iommu_group) as i32)) != 0)) {
        return;
    }
    page_offset = ((((iova) & ((4095 as u64)))) as u32);
    if ((((((page_offset) as u64)).wrapping_add(size))) > ((4096 as u64))) {
        { let __old = size; let __nv = __old.wrapping_add((4096 as u64)); size = __nv; __nv };
    }
    { let __old = iova; let __nv = __old.wrapping_sub(((page_offset) as u64)); iova = __nv; __nv };
    iommu_unmap((*(r#priv)).audio_iommu_domain, iova, { let mut __y: u64 = (4096 as u64);
(({ let __a: u64 = ((size).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) });
}

// source line 5158
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_get_fw_lpass_shared_mem(mut dev: *mut device, mut iova: *mut u64, mut size: *mut u64) -> i32 {
    let mut r#priv: *mut icnss_priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
    if (((!(!(r#priv).is_null()))) || ((!(((*(r#priv)).fw_lpass_shared_mem) != 0)))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(iova)) = (*(r#priv)).fw_lpass_shared_mem;
    (*(size)) = (*(r#priv)).fw_lpass_shared_mem_size;
    return (0 as i32);
}

// source line 5173
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_smmu_map(mut dev: *mut device, mut paddr: u64, mut iova_addr: *mut u32, mut size: u64) -> i32 {
    let mut r#priv: *mut icnss_priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
    let mut flag: i32 = (3 as i32);
    let mut dma_coherent: bool = ((0 as i32)) != 0;
    let mut iova: u64 = 0 as u64;
    let mut prop_len: i32 = (0 as i32);
    let mut len: u64 = 0 as u64;
    let mut ret: i32 = (0 as i32);
    if (!(!(r#priv).is_null())) {
        {
            { {
}
_printk(((b"%sicnss2: Invalid drvdata: dev %pK, data %pK\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), dev, r#priv) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Invalid drvdata: dev %pK, data %pK\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), dev, r#priv);
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(iova_addr).is_null())) {
        {
            { {
}
_printk(((b"%sicnss2: iova_addr is NULL, paddr %pa, size %zu\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (((&raw mut (paddr))) as *mut u64), size) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: iova_addr is NULL, paddr %pa, size %zu\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (paddr))) as *mut u64), size);
        }
        return ((22 as i32)).wrapping_neg();
    }
    len = { let mut __y: u64 = (4096 as u64);
(({ let __a: u64 = ((((((size).wrapping_add(paddr))).wrapping_sub({ let mut __x: u64 = paddr;
((__x).wrapping_sub({ let __a: u64 = __x; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }))).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) };
    iova = { let mut __y: u64 = (4096 as u64);
(({ let __a: u64 = (((*(r#priv)).smmu_iova_ipa_current).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) };
    if ((!(of_get_property((((*(dev)).of_node) as *const device_node), ((b"qcom,iommu-geometry\0".as_ptr()) as *const u8), (((&raw mut (prop_len))) as *mut i32))).is_null()) && (((iova) >= ((((*(r#priv)).smmu_iova_ipa_start).wrapping_add((*(r#priv)).smmu_iova_ipa_len)))))) {
        {
            { {
}
_printk(((b"%sicnss2: No IOVA space to map, iova %lx, smmu_iova_ipa_start %pad, smmu_iova_ipa_len %zu\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), iova, (((&raw mut (*(r#priv)).smmu_iova_ipa_start)) as *mut u64), (*(r#priv)).smmu_iova_ipa_len) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: No IOVA space to map, iova %lx, smmu_iova_ipa_start %pad, smmu_iova_ipa_len %zu\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), iova, (((&raw mut (*(r#priv)).smmu_iova_ipa_start)) as *mut u64), (*(r#priv)).smmu_iova_ipa_len);
        }
        return ((12 as i32)).wrapping_neg();
    }
    dma_coherent = of_property_read_bool((((*(dev)).of_node) as *const device_node), ((b"dma-coherent\0".as_ptr()) as *const u8));
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"icnss2: dma-coherent is %s\n\0".as_ptr()) as *const u8), (if (((dma_coherent) as i32)) != 0 { ((b"enabled\0".as_ptr()) as *mut u8) } else { ((b"disabled\0".as_ptr()) as *mut u8) }));
    }
    if dma_coherent {
        { let __old = flag; let __nv = (__old | ((4 as i32))); flag = __nv; __nv };
    }
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"icnss2: IOMMU Map: iova %lx, len %zu\n\0".as_ptr()) as *const u8), iova, len);
    }
    ret = icnss_iommu_map((*(r#priv)).iommu_domain, iova, { let mut __x: u64 = paddr;
((__x).wrapping_sub({ let __a: u64 = __x; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }, len, flag);
    if (ret) != 0 {
        {
            { {
}
_printk(((b"%sicnss2: PA to IOVA mapping failed, ret %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: PA to IOVA mapping failed, ret %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
        }
        return ret;
    }
    (*(r#priv)).smmu_iova_ipa_current = ((iova).wrapping_add(len));
    (*(iova_addr)) = ((((((iova).wrapping_add(paddr))).wrapping_sub({ let mut __x: u64 = paddr;
((__x).wrapping_sub({ let __a: u64 = __x; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }))) as u32);
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"icnss2: IOVA addr mapped to physical addr %x\n\0".as_ptr()) as *const u8), (*(iova_addr)));
    }
    return (0 as i32);
}

// source line 5232
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_smmu_unmap(mut dev: *mut device, mut iova_addr: u32, mut size: u64) -> i32 {
    let mut r#priv: *mut icnss_priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
    let mut iova: u64 = 0 as u64;
    let mut len: u64 = 0 as u64;
    let mut unmapped_len: u64 = 0 as u64;
    if (!(!(r#priv).is_null())) {
        {
            { {
}
_printk(((b"%sicnss2: Invalid drvdata: dev %pK, data %pK\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), dev, r#priv) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Invalid drvdata: dev %pK, data %pK\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), dev, r#priv);
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (!((iova_addr) != 0)) {
        {
            { {
}
_printk(((b"%sicnss2: iova_addr is NULL, size %zu\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), size) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: iova_addr is NULL, size %zu\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), size);
        }
        return ((22 as i32)).wrapping_neg();
    }
    len = { let mut __y: u64 = (4096 as u64);
(({ let __a: u64 = ((((((size).wrapping_add(((iova_addr) as u64)))).wrapping_sub({ let mut __x: u32 = iova_addr;
((((__x) as u64)).wrapping_sub({ let __a: u64 = ((__x) as u64); let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }))).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) };
    iova = { let mut __x: u32 = iova_addr;
((((__x) as u64)).wrapping_sub({ let __a: u64 = ((__x) as u64); let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) };
    if ((iova) >= ((((*(r#priv)).smmu_iova_ipa_start).wrapping_add((*(r#priv)).smmu_iova_ipa_len)))) {
        {
            { {
}
_printk(((b"%sicnss2: Out of IOVA space during unmap, iova %lx, smmu_iova_ipa_start %pad, smmu_iova_ipa_len %zu\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), iova, (((&raw mut (*(r#priv)).smmu_iova_ipa_start)) as *mut u64), (*(r#priv)).smmu_iova_ipa_len) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Out of IOVA space during unmap, iova %lx, smmu_iova_ipa_start %pad, smmu_iova_ipa_len %zu\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), iova, (((&raw mut (*(r#priv)).smmu_iova_ipa_start)) as *mut u64), (*(r#priv)).smmu_iova_ipa_len);
        }
        return ((12 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"icnss2: IOMMU Unmap: iova %lx, len %zu\n\0".as_ptr()) as *const u8), iova, len);
    }
    unmapped_len = iommu_unmap((*(r#priv)).iommu_domain, iova, len);
    if ((unmapped_len) != (len)) {
        {
            { {
}
_printk(((b"%sicnss2: Failed to unmap, %zu\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), unmapped_len) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Failed to unmap, %zu\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), unmapped_len);
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*(r#priv)).smmu_iova_ipa_current = iova;
    return (0 as i32);
}

// source line 5277
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_socinfo_get_serial_number(mut dev: *mut device) -> u32 {
    return socinfo_get_serial_number();
}

// source line 5283
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_trigger_recovery(mut dev: *mut device) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut r#priv: *mut icnss_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_priv);
    '__lbl_out: {
        ret = (0 as i32);
        r#priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
        if (((*(r#priv)).magic) != ((((1522293436 as i32)) as u32))) {
            {
                { {
}
_printk(((b"%sicnss2: Invalid drvdata: magic 0x%x\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (*(r#priv)).magic) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Invalid drvdata: magic 0x%x\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(r#priv)).magic);
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((9 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((9 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            {
                { {
}
_printk(((b"%sicnss2: PD recovery already in progress: state: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (*(r#priv)).state) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: PD recovery already in progress: state: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(r#priv)).state);
            }
            ret = ((1 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        if (*(r#priv)).wpss_supported {
            {
                (0 as i32);
                ipc_log_string(icnss_ipc_log_long_context, ((b"icnss2: Initiate Root PD restart\0".as_ptr()) as *const u8));
            }
            ret = icnss_send_smp2p(r#priv, (((3 as i32)) as u32), (0 as u32));
            if (!((ret) != 0)) {
                set_bit((((12 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
            }
            return ret;
        }
        if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((8 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((8 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            {
                { {
}
_printk(((b"%sicnss2: PD restart not enabled to trigger recovery: state: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (*(r#priv)).state) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: PD restart not enabled to trigger recovery: state: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(r#priv)).state);
            }
            ret = ((95 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        {
            { {
}
_printk(((b"%sicnss2: Initiate PD restart at WLAN FW, state: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\x014\0".as_ptr()) as *mut u8), (*(r#priv)).state) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Initiate PD restart at WLAN FW, state: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(r#priv)).state);
        }
        ret = pdr_restart_pd((*(r#priv)).pdr_handle, (*(r#priv)).pdr_service);
        if (!((ret) != 0)) {
            set_bit((((12 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
        }
    } // label: out
    return ret;
    0 as i32
}

// source line 5330
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_idle_shutdown(mut dev: *mut device) -> i32 {
    let mut r#priv: *mut icnss_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_priv);
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        r#priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
        ret = (0 as i32);
        if (!(!(r#priv).is_null())) {
            {
                { {
}
_printk(((b"%sicnss2: Invalid drvdata: dev %pK\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), dev) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Invalid drvdata: dev %pK\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), dev);
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        atomic_set((((&raw mut (*(r#priv)).is_idle_shutdown)) as *mut atomic_t), (1 as i32));
        if ((((((((((*(r#priv)).is_ssr) as i32)) != 0) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((18 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((18 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0))) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((15 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((15 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0))) || ((atomic_read((((((&raw mut (*(r#priv)).is_shutdown)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
            {
                { {
}
_printk(((b"%sicnss2: SSR/PDR/Shutdown is already in-progress during idle shutdown\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: SSR/PDR/Shutdown is already in-progress during idle shutdown\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
            }
            atomic_set((((&raw mut (*(r#priv)).is_idle_shutdown)) as *mut atomic_t), (0 as i32));
            ret = ((16 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        ret = icnss_driver_event_post(r#priv, (((7 as i32)) as u32), (((3 as u64)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        atomic_set((((&raw mut (*(r#priv)).is_idle_shutdown)) as *mut atomic_t), (0 as i32));
    } // label: out
    return ret;
    0 as i32
}

// source line 5359
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_idle_restart(mut dev: *mut device) -> i32 {
    let mut r#priv: *mut icnss_priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
    if (!(!(r#priv).is_null())) {
        {
            { {
}
_printk(((b"%sicnss2: Invalid drvdata: dev %pK\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), dev) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Invalid drvdata: dev %pK\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), dev);
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((((((((*(r#priv)).is_ssr) as i32)) != 0) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((18 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((18 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0))) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((15 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((15 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        {
            { {
}
_printk(((b"%sicnss2: SSR/PDR is already in-progress during idle restart\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: SSR/PDR is already in-progress during idle restart\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((16 as i32)).wrapping_neg();
    }
    return icnss_driver_event_post(r#priv, (((8 as i32)) as u32), (((3 as u64)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 5379
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_exit_power_save(mut dev: *mut device) -> i32 {
    let mut r#priv: *mut icnss_priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_long_context, ((b"icnss2: Calling Exit Power Save\n\0".as_ptr()) as *const u8));
    }
    if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((9 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((9 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0) || ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((16 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((16 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
        return (0 as i32);
    }
    return icnss_send_smp2p(r#priv, (((2 as i32)) as u32), (0 as u32));
}

// source line 5394
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_set_bmps(mut dev: *mut device, mut disable: bool) -> i32 {
    let mut r#priv: *mut icnss_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_priv);
    let mut req: *mut wlfw_bmps_ctrl_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_bmps_ctrl_req_msg_v01);
    let mut resp: *mut wlfw_bmps_ctrl_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_bmps_ctrl_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        r#priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
        if (!(!(r#priv).is_null())) {
            return ((19 as i32)).wrapping_neg();
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((13 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((13 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            return ((22 as i32)).wrapping_neg();
        }
        if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((9 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((9 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0) || ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((16 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((16 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
            return (0 as i32);
        }
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2: Sending BMPS ctrl: disable=%d, state: 0x%lx\n\0".as_ptr()) as *const u8), ((disable) as i32), (*(r#priv)).state);
        }
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_bmps_ctrl_req_msg_v01);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut wlfw_bmps_ctrl_resp_msg_v01);
        if (!(!(resp).is_null())) {
            kfree(((req) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        (*(req)).bmps_state = (if (((disable) as i32)) != 0 { (1 as i32) } else { (0 as i32) });
        { let __lp = ((&raw mut ((*(r#priv)).stats).set_bmps_req)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        ret = qmi_txn_init((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_bmps_ctrl_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"%sicnss2: Fail to init txn for BMPS ctrl: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Fail to init txn for BMPS ctrl: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        }
        ret = ((qmi_send_request((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (93 as i32), (((7 as i32)) as u64), (((((&raw mut (wlfw_bmps_ctrl_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            {
                { {
}
_printk(((b"%sicnss2: Fail to send BMPS ctrl req: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Fail to send BMPS ctrl req: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), ((((*(r#priv)).ctrl_params).qmi_timeout) as u64));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"%sicnss2: BMPS ctrl resp wait failed: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: BMPS ctrl resp wait failed: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        }
        if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
            {
                { {
}
_printk(((b"%sicnss2: BMPS ctrl req rejected: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((((*(resp)).resp).error) as i32)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: BMPS ctrl req rejected: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((((*(resp)).resp).error) as i32));
            }
            ret = (((((*(resp)).resp).error) as i32)).wrapping_neg();
            break '__lbl_out;
        }
        { let __lp = ((&raw mut ((*(r#priv)).stats).set_bmps_resp)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    } // label: out
    if (ret) != 0 {
        { let __lp = ((&raw mut ((*(r#priv)).stats).set_bmps_err)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    kfree(((resp) as *const core::ffi::c_void));
    kfree(((req) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 5470
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_prevent_l1(mut dev: *mut device) -> i32 {
    let mut r#priv: *mut icnss_priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
    if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((9 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((9 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0) || ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((16 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((16 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
        return (0 as i32);
    }
    return icnss_send_smp2p(r#priv, (((7 as i32)) as u32), (((if ((((*(r#priv)).legacy_ipc_transport) as i32)) != 0 { (0 as i32) } else { (2 as i32) })) as u32));
}

// source line 5484
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_allow_l1(mut dev: *mut device) {
    let mut r#priv: *mut icnss_priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
    if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((9 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((9 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0) || ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((16 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((16 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
        return;
    }
    icnss_send_smp2p(r#priv, (((6 as i32)) as u32), (((if ((((*(r#priv)).legacy_ipc_transport) as i32)) != 0 { (0 as i32) } else { (2 as i32) })) as u32));
}

// source line 5498
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_get_iova_info(mut dev: *mut device, mut addr: *mut u64, mut size: *mut u64) -> i32 {
    let mut r#priv: *mut icnss_priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
    return icnss_get_iova(r#priv, addr, size);
}

// source line 5506
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_allow_recursive_recovery(mut dev: *mut device) {
    let mut r#priv: *mut icnss_priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
    (*(r#priv)).allow_recursive_recovery = ((1 as i32)) != 0;
    {
        { {
}
_printk(((b"%sicnss2: Recursive recovery allowed for WLAN\n\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8)) };
        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Recursive recovery allowed for WLAN\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
    }
}

// source line 5515
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_disallow_recursive_recovery(mut dev: *mut device) {
    let mut r#priv: *mut icnss_priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
    (*(r#priv)).allow_recursive_recovery = ((0 as i32)) != 0;
    {
        { {
}
_printk(((b"%sicnss2: Recursive recovery disallowed for WLAN\n\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8)) };
        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Recursive recovery disallowed for WLAN\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
    }
}

// source line 5524
unsafe extern "C" fn icnss_create_shutdown_sysfs(mut r#priv: *mut icnss_priv) -> i32 {
    let mut icnss_kobject: *mut kobject = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kobject);
    let mut ret: i32 = (0 as i32);
    atomic_set((((&raw mut (*(r#priv)).is_shutdown)) as *mut atomic_t), (0 as i32));
    icnss_kobject = kobject_create_and_add(((b"shutdown_wlan\0".as_ptr()) as *const u8), kernel_kobj);
    if (!(!(icnss_kobject).is_null())) {
        {
            { {
}
_printk(((b"%sicnss2: Unable to create shutdown_wlan kernel object\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Unable to create shutdown_wlan kernel object\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*(r#priv)).icnss_kobject = icnss_kobject;
    ret = sysfs_create_file(icnss_kobject, (((((&raw mut (icnss_sysfs_attribute).attr)) as *mut attribute)) as *const attribute));
    if (ret) != 0 {
        {
            { {
}
_printk(((b"%sicnss2: Unable to create icnss sysfs file err:%d\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Unable to create icnss sysfs file err:%d\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
        }
        return ret;
    }
    return ret;
}

// source line 5548
unsafe extern "C" fn icnss_destroy_shutdown_sysfs(mut r#priv: *mut icnss_priv) {
    let mut icnss_kobject: *mut kobject = (*(r#priv)).icnss_kobject;
    if !(icnss_kobject).is_null() {
        kobject_put(icnss_kobject);
    }
}

// source line 5557
unsafe extern "C" fn qdss_tr_start_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut r#priv: *mut icnss_priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
    wlfw_qdss_trace_start(r#priv);
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"icnss2: Received QDSS start command\n\0".as_ptr()) as *const u8));
    }
    return ((count) as i64);
}

// source line 5568
unsafe extern "C" fn qdss_tr_stop_store(mut dev: *mut device, mut attr: *mut device_attribute, mut user_buf: *const u8, mut count: u64) -> i64 {
    let mut r#priv: *mut icnss_priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
    let mut option: u32 = (0 as u32);
    if ((sscanf(user_buf, ((b"%du\0".as_ptr()) as *const u8), (((&raw mut (option))) as *mut u32))) != ((1 as i32))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    wlfw_qdss_trace_stop(r#priv, ((option) as u64));
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"icnss2: Received QDSS stop command\n\0".as_ptr()) as *const u8));
    }
    return ((count) as i64);
}

// source line 5583
unsafe extern "C" fn qdss_conf_download_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut r#priv: *mut icnss_priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
    icnss_wlfw_qdss_dnld_send_sync(r#priv);
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"icnss2: Received QDSS download config command\n\0".as_ptr()) as *const u8));
    }
    return ((count) as i64);
}

// source line 5594
unsafe extern "C" fn hw_trc_override_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut r#priv: *mut icnss_priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
    let mut tmp: i32 = (0 as i32);
    if ((sscanf(buf, ((b"%du\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut i32))) != ((1 as i32))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    (*(r#priv)).hw_trc_override = ((tmp) as u32);
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"icnss2: Received QDSS hw_trc_override indication\n\0".as_ptr()) as *const u8));
    }
    return ((count) as i64);
}

// source line 5609
unsafe extern "C" fn icnss_wpss_load(mut wpss_load_work: *mut work_struct) {
    let mut r#priv: *mut icnss_priv = icnss_get_plat_priv();
    let mut rproc_phandle: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    if (of_property_read_u32(((((*((*(r#priv)).pdev)).dev).of_node) as *const device_node), ((b"qcom,rproc-handle\0".as_ptr()) as *const u8), (((&raw mut (rproc_phandle))) as *mut u32))) != 0 {
        {
            { {
}
_printk(((b"%sicnss2: error reading rproc phandle\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: error reading rproc phandle\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return;
    }
    (*(r#priv)).rproc = rproc_get_by_phandle(rproc_phandle);
    if IS_ERR_OR_NULL((((*(r#priv)).rproc) as *const core::ffi::c_void)) {
        {
            { {
}
_printk(((b"%sicnss2: rproc not found\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: rproc not found\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return;
    }
    ret = rproc_boot((*(r#priv)).rproc);
    if (ret) != 0 {
        {
            { {
}
_printk(((b"%sicnss2: Failed to boot wpss rproc, ret: %d\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Failed to boot wpss rproc, ret: %d\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
        }
        rproc_put((*(r#priv)).rproc);
    }
}

// source line 5634
unsafe extern "C" fn wpss_boot_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut r#priv: *mut icnss_priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
    let mut wpss_rproc: i32 = (0 as i32);
    if (((!((*(r#priv)).wpss_supported))) && ((!((*(r#priv)).rproc_fw_download)))) {
        return ((count) as i64);
    }
    if ((sscanf(buf, ((b"%du\0".as_ptr()) as *const u8), (((&raw mut (wpss_rproc))) as *mut i32))) != ((1 as i32))) {
        {
            { {
}
_printk(((b"%sicnss2: Failed to read wpss rproc info\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Failed to read wpss rproc info\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"icnss2: WPSS Remote Processor: %s\0".as_ptr()) as *const u8), (if (wpss_rproc) != 0 { ((b"GET\0".as_ptr()) as *mut u8) } else { ((b"PUT\0".as_ptr()) as *mut u8) }));
    }
    if ((wpss_rproc) == ((1 as i32))) {
        schedule_work((((&raw mut (wpss_loader))) as *mut work_struct));
    } else {
        if ((wpss_rproc) == ((0 as i32))) {
            icnss_wpss_unload(r#priv);
        }
    }
    return ((count) as i64);
}

// source line 5659
unsafe extern "C" fn wlan_en_delay_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut r#priv: *mut icnss_priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
    let mut wlan_en_delay: u32 = (0 as u32);
    if (((*(r#priv)).device_id) == ((((43981 as i32)) as u64))) {
        return ((count) as i64);
    }
    if ((sscanf(buf, ((b"%du\0".as_ptr()) as *const u8), (((&raw mut (wlan_en_delay))) as *mut u32))) != ((1 as i32))) {
        {
            { {
}
_printk(((b"%sicnss2: Failed to read wlan_en_delay\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Failed to read wlan_en_delay\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"icnss2: WLAN_EN delay: %dms\0".as_ptr()) as *const u8), wlan_en_delay);
    }
    (*(r#priv)).wlan_en_delay_ms_user = wlan_en_delay;
    return ((count) as i64);
}

// source line 5680
unsafe extern "C" fn wcn_name_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut r#priv: *mut icnss_priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
    let mut buf_size: u32 = (((4096 as u64)) as u32);
    return ((scnprintf(buf, ((buf_size) as u64), ((b"%s\n\0".as_ptr()) as *const u8), (*(r#priv)).wcn_hw_version)) as i64);
}

// source line 5713
unsafe extern "C" fn icnss_create_sysfs_link(mut r#priv: *mut icnss_priv) -> i32 {
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        dev = (((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device);
        ret = sysfs_create_link(kernel_kobj, (((&raw mut (*(dev)).kobj)) as *mut kobject), ((b"icnss\0".as_ptr()) as *const u8));
        if (ret) != 0 {
            {
                { {
}
_printk(((b"%sicnss2: Failed to create icnss link, err = %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Failed to create icnss link, err = %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        }
        return (0 as i32);
    } // label: out
    return ret;
    0 as i32
}

// source line 5730
unsafe extern "C" fn icnss_remove_sysfs_link(mut r#priv: *mut icnss_priv) {
    sysfs_remove_link(kernel_kobj, ((b"icnss\0".as_ptr()) as *const u8));
}

// source line 5741
unsafe extern "C" fn devm_icnss_group_remove(mut dev: *mut device, mut res: *mut core::ffi::c_void) {
    let mut devres: *mut icnss_device_group_devres = ((res) as *mut icnss_device_group_devres);
    let mut group: *const attribute_group = (*(devres)).group;
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"icnss2: %s: removing group %p\n\0".as_ptr()) as *const u8), ((b"devm_icnss_group_remove\0".as_ptr()) as *const u8), group);
    }
    sysfs_remove_group((((&raw mut (*(dev)).kobj)) as *mut kobject), group);
}

// source line 5750
unsafe extern "C" fn devm_icnss_group_match(mut dev: *mut device, mut res: *mut core::ffi::c_void, mut data: *mut core::ffi::c_void) -> i32 {
    return ((((((res) as *mut icnss_device_group_devres)) == (((data) as *mut icnss_device_group_devres)))) as i32);
}

// source line 5755
unsafe extern "C" fn icnss_devm_device_remove_group(mut r#priv: *mut icnss_priv) {
    { let mut __ret_warn_on: i32 = (((!((!((devres_release((((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device), Some(devm_icnss_group_remove), Some(devm_icnss_group_match), (((((&raw mut (icnss_attr_group))) as *mut attribute_group)) as *mut core::ffi::c_void))) != 0))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_icnss2_main_11();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
}

// source line 5768
unsafe extern "C" fn icnss_sysfs_create(mut r#priv: *mut icnss_priv) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        '__lbl_remove_icnss_group: {
            ret = (0 as i32);
            ret = devm_device_add_group((((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device), (((((&raw mut (icnss_attr_group))) as *mut attribute_group)) as *const attribute_group));
            if (ret) != 0 {
                {
                    { {
}
_printk(((b"%sicnss2: Failed to create icnss device group, err = %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Failed to create icnss device group, err = %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                }
                break '__lbl_out;
            }
            icnss_create_sysfs_link(r#priv);
            ret = icnss_create_shutdown_sysfs(r#priv);
            if (ret) != 0 {
                break '__lbl_remove_icnss_group;
            }
            return (0 as i32);
        } // label: remove_icnss_group
        icnss_devm_device_remove_group(r#priv);
    } // label: out
    return ret;
    0 as i32
}

// source line 5793
unsafe extern "C" fn icnss_sysfs_destroy(mut r#priv: *mut icnss_priv) {
    icnss_destroy_shutdown_sysfs(r#priv);
    icnss_remove_sysfs_link(r#priv);
    icnss_devm_device_remove_group(r#priv);
}

// source line 5800
unsafe extern "C" fn icnss_get_wcn_ktb_info(mut r#priv: *mut icnss_priv) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut pdev: *mut platform_device = (*(r#priv)).pdev;
    let mut dev: *mut device = (((&raw mut (*(pdev)).dev)) as *mut device);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u64 = (0 as u64);
    (*(r#priv)).wcn_ktb_info_reg = devm_nvmem_cell_get(dev, ((b"wcn_info_reg\0".as_ptr()) as *const u8));
    if __kforge_is_err((((*(r#priv)).wcn_ktb_info_reg) as *const core::ffi::c_void)) {
        ret = ((__kforge_ptr_err((((*(r#priv)).wcn_ktb_info_reg) as *const core::ffi::c_void))) as i32);
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2:  WCN_KTB_rail not supported \n\0".as_ptr()) as *const u8));
        }
        (*(r#priv)).wcn_ktb_info_reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nvmem_cell);
        (*(r#priv)).wcn_ktb_info_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    } else {
        buf = ((nvmem_cell_read((*(r#priv)).wcn_ktb_info_reg, (((&raw mut (len))) as *mut u64))) as *mut u8);
        if __kforge_is_err(((buf) as *const core::ffi::c_void)) {
            ret = ((__kforge_ptr_err(((buf) as *const core::ffi::c_void))) as i32);
            {
                { {
}
_printk(((b"%sicnss2: Failed to read wcn_ktb_info cell, ret=%d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Failed to read wcn_ktb_info cell, ret=%d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            (*(r#priv)).wcn_ktb_info_reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nvmem_cell);
            (*(r#priv)).wcn_ktb_info_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            return ret;
        }
        if ((len) < ((((1 as i32)) as u64))) {
            {
                { {
}
_printk(((b"%sicnss2: Invalid wcn_ktb_info length: %zu\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), len) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Invalid wcn_ktb_info length: %zu\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), len);
            }
            kfree(((buf) as *const core::ffi::c_void));
            (*(r#priv)).wcn_ktb_info_reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nvmem_cell);
            (*(r#priv)).wcn_ktb_info_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            return ((22 as i32)).wrapping_neg();
        }
        (*(r#priv)).wcn_ktb_info_buf = buf;
    }
    return (0 as i32);
}

// source line 5836
unsafe extern "C" fn icnss_resource_parse(mut r#priv: *mut icnss_priv) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut irq: i32 = 0 as i32;
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut res: *mut resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut resource);
    let mut int_prop: u32 = 0 as u32;
    '__lbl_out: {
        '__lbl_cleanup_ktb_info: {
            '__lbl_put_vreg: {
                '__lbl_put_clk: {
                    ret = (0 as i32);
                    i = (0 as i32);
                    irq = (0 as i32);
                    pdev = (*(r#priv)).pdev;
                    dev = (((&raw mut (*(pdev)).dev)) as *mut device);
                    if (((*(r#priv)).device_id) == ((((30544 as i32)) as u64))) {
                        ret = icnss_get_wcn_ktb_info(r#priv);
                        if (ret) != 0 {
                            break '__lbl_out;
                        }
                    }
                    ret = icnss_get_vreg(r#priv);
                    if (ret) != 0 {
                        {
                            { {
}
_printk(((b"%sicnss2: Failed to get vreg, err = %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Failed to get vreg, err = %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                        }
                        break '__lbl_cleanup_ktb_info;
                    }
                    ret = icnss_get_clk(r#priv);
                    if (ret) != 0 {
                        {
                            { {
}
_printk(((b"%sicnss2: Failed to get clocks, err = %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Failed to get clocks, err = %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                        }
                        break '__lbl_put_vreg;
                    }
                    ret = icnss_get_pinctrl(r#priv);
                    if (ret) != 0 {
                        {
                            { {
}
_printk(((b"%sicnss2: Failed to get pinctrl, err = %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Failed to get pinctrl, err = %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                        }
                        break '__lbl_put_clk;
                    }
                    if of_property_read_bool(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,psf-supported\0".as_ptr()) as *const u8)) {
                        ret = icnss_get_psf_info(r#priv);
                        if ((ret) < ((0 as i32))) {
                            break '__lbl_out;
                        }
                        (*(r#priv)).psf_supported = ((1 as i32)) != 0;
                    }
                    if (((((((*(r#priv)).device_id) == ((((25680 as i32)) as u64)))) || ((((*(r#priv)).device_id) == ((((30544 as i32)) as u64)))))) || ((((*(r#priv)).device_id) == ((((34640 as i32)) as u64))))) {
                        icnss_parse_gpio_config(r#priv);
                    }
                    if (((*(r#priv)).device_id) == ((((43981 as i32)) as u64))) {
                        res = platform_get_resource_byname(pdev, (((512 as i32)) as u32), ((b"membase\0".as_ptr()) as *const u8));
                        if (!(!(res).is_null())) {
                            {
                                { {
}
_printk(((b"%sicnss2: Memory base not found in DT\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Memory base not found in DT\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
                            }
                            ret = ((22 as i32)).wrapping_neg();
                            break '__lbl_put_clk;
                        }
                        (*(r#priv)).mem_base_pa = (*(res)).start;
                        (*(r#priv)).mem_base_va = devm_ioremap(dev, (*(r#priv)).mem_base_pa, resource_size(((res) as *const resource)));
                        if (!(!((*(r#priv)).mem_base_va).is_null())) {
                            {
                                { {
}
_printk(((b"%sicnss2: Memory base ioremap failed: phy addr: %pa\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (((&raw mut (*(r#priv)).mem_base_pa)) as *mut u64)) };
                                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Memory base ioremap failed: phy addr: %pa\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(r#priv)).mem_base_pa)) as *mut u64));
                            }
                            ret = ((22 as i32)).wrapping_neg();
                            break '__lbl_put_clk;
                        }
                        {
                            (0 as i32);
                            ipc_log_string(icnss_ipc_log_context, ((b"icnss2: MEM_BASE pa: %pa, va: 0x%pK\n\0".as_ptr()) as *const u8), (((&raw mut (*(r#priv)).mem_base_pa)) as *mut u64), (*(r#priv)).mem_base_va);
                        }
                        {
                            i = (0 as i32);
                            let mut __kf_first_1: bool = true;
                            '__kf_loop_1: loop {
                                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((i) < ((12 as i32)))) { break '__kf_loop_1; }
                                irq = platform_get_irq(pdev, ((i) as u32));
                                if ((irq) < ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"%sicnss2: Fail to get IRQ-%d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), i) };
                                        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Fail to get IRQ-%d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), i);
                                    }
                                    ret = ((19 as i32)).wrapping_neg();
                                    break '__lbl_put_clk;
                                } else {
                                    (*((((&raw mut (*(r#priv)).ce_irqs)) as *mut u32)).wrapping_offset((i) as isize)) = ((irq) as u32);
                                }
                            }
                        }
                        if of_property_read_bool(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,is_low_power\0".as_ptr()) as *const u8)) {
                            (*(r#priv)).low_power_support = (((1 as i32)) as u8);
                            {
                                (0 as i32);
                                ipc_log_string(icnss_ipc_log_context, ((b"icnss2: Deep Sleep/Hibernate mode supported\n\0".as_ptr()) as *const u8));
                            }
                        }
                        if ((of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,rf_subtype\0".as_ptr()) as *const u8), (((&raw mut (*(r#priv)).rf_subtype)) as *mut u32))) == ((0 as i32))) {
                            (*(r#priv)).is_rf_subtype_valid = ((1 as i32)) != 0;
                            {
                                (0 as i32);
                                ipc_log_string(icnss_ipc_log_context, ((b"icnss2: RF subtype 0x%x\n\0".as_ptr()) as *const u8), (*(r#priv)).rf_subtype);
                            }
                        }
                        if of_property_read_bool(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,is_slate_rfa\0".as_ptr()) as *const u8)) {
                            (*(r#priv)).is_slate_rfa = (((1 as i32)) as u8);
                            {
                                { {
}
_printk(((b"%sicnss2: SLATE rfa is enabled\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: SLATE rfa is enabled\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
                            }
                        }
                    } else {
                        if (((((((((*(r#priv)).device_id) == ((((26448 as i32)) as u64)))) || ((((*(r#priv)).device_id) == ((((30544 as i32)) as u64)))))) || ((((*(r#priv)).device_id) == ((((34640 as i32)) as u64)))))) || ((((*(r#priv)).device_id) == ((((25680 as i32)) as u64))))) {
                            res = platform_get_resource_byname(pdev, (((512 as i32)) as u32), ((b"msi_addr\0".as_ptr()) as *const u8));
                            if (!(!(res).is_null())) {
                                {
                                    { {
}
_printk(((b"%sicnss2: MSI address not found in DT\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: MSI address not found in DT\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
                                }
                                ret = ((22 as i32)).wrapping_neg();
                                break '__lbl_put_clk;
                            }
                            (*(r#priv)).msi_addr_pa = (*(res)).start;
                            (*(r#priv)).msi_addr_iova = dma_map_resource(dev, (*(r#priv)).msi_addr_pa, (4096 as u64), (((2 as i32)) as u32), (0 as u64));
                            if (dma_mapping_error(dev, (*(r#priv)).msi_addr_iova)) != 0 {
                                {
                                    { {
}
_printk(((b"%sicnss2: MSI: failed to map msi address\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: MSI: failed to map msi address\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
                                }
                                (*(r#priv)).msi_addr_iova = (0 as u64);
                                ret = ((12 as i32)).wrapping_neg();
                                break '__lbl_put_clk;
                            }
                            {
                                (0 as i32);
                                ipc_log_string(icnss_ipc_log_context, ((b"icnss2: MSI Addr pa: %pa, iova: %lluK\n\0".as_ptr()) as *const u8), (((&raw mut (*(r#priv)).msi_addr_pa)) as *mut u64), (*(r#priv)).msi_addr_iova);
                            }
                            ret = of_property_read_u32_index((((*(dev)).of_node) as *const device_node), ((b"interrupts\0".as_ptr()) as *const u8), (((1 as i32)) as u32), (((&raw mut (int_prop))) as *mut u32));
                            if (ret) != 0 {
                                {
                                    (0 as i32);
                                    ipc_log_string(icnss_ipc_log_context, ((b"icnss2: Read interrupt prop failed\0".as_ptr()) as *const u8));
                                }
                                break '__lbl_put_clk;
                            }
                            (*(r#priv)).msi_base_data = ((int_prop).wrapping_add((((32 as i32)) as u32)));
                            {
                                (0 as i32);
                                ipc_log_string(icnss_ipc_log_context, ((b"icnss2:  MSI Base Data: %d, IRQ Index: %d\n\0".as_ptr()) as *const u8), (*(r#priv)).msi_base_data, int_prop);
                            }
                            icnss_get_msi_assignment(r#priv);
                            {
                                i = (0 as i32);
                                let mut __kf_first_2: bool = true;
                                '__kf_loop_2: loop {
                                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                    if !(((i) < ((*((*(r#priv)).msi_config)).total_vectors))) { break '__kf_loop_2; }
                                    irq = platform_get_irq((*(r#priv)).pdev, ((i) as u32));
                                    if ((irq) < ((0 as i32))) {
                                        {
                                            { {
}
_printk(((b"%sicnss2: Fail to get IRQ-%d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), i) };
                                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Fail to get IRQ-%d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), i);
                                        }
                                        ret = ((19 as i32)).wrapping_neg();
                                        break '__lbl_put_clk;
                                    } else {
                                        (*((((&raw mut (*(r#priv)).srng_irqs)) as *mut u32)).wrapping_offset((i) as isize)) = ((irq) as u32);
                                    }
                                }
                            }
                        }
                    }
                    icnss_xo_trim_init(r#priv);
                    return (0 as i32);
                } // label: put_clk
                icnss_put_clk(r#priv);
            } // label: put_vreg
            icnss_put_vreg(r#priv);
        } // label: cleanup_ktb_info
        if !((*(r#priv)).wcn_ktb_info_buf).is_null() {
            kfree((((*(r#priv)).wcn_ktb_info_buf) as *const core::ffi::c_void));
            (*(r#priv)).wcn_ktb_info_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        }
    } // label: out
    return ret;
    0 as i32
}

// source line 5999
unsafe extern "C" fn icnss_msa_dt_parse(mut r#priv: *mut icnss_priv) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut np: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut prop_size: u64 = 0 as u64;
    let mut addrp: *const u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u32);
    '__lbl_out: {
        ret = (0 as i32);
        pdev = (*(r#priv)).pdev;
        dev = (((&raw mut (*(pdev)).dev)) as *mut device);
        np = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
        prop_size = (0 as u64);
        addrp = (core::ptr::null_mut::<core::ffi::c_void>() as *const u32);
        np = of_parse_phandle((((*(dev)).of_node) as *const device_node), ((b"qcom,wlan-msa-fixed-region\0".as_ptr()) as *const u8), (0 as i32));
        if !(np).is_null() {
            addrp = of_get_address(np, (0 as i32), (((&raw mut (prop_size))) as *mut u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32));
            if (!(!(addrp).is_null())) {
                {
                    { {
}
_printk(((b"%sicnss2: Failed to get assigned-addresses or property\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Failed to get assigned-addresses or property\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
                }
                ret = ((22 as i32)).wrapping_neg();
                of_node_put(np);
                break '__lbl_out;
            }
            (*(r#priv)).msa_pa = of_translate_address(np, addrp);
            if (((*(r#priv)).msa_pa) == (((((1 as i32)).wrapping_neg()) as u64))) {
                {
                    { {
}
_printk(((b"%sicnss2: Failed to translate MSA PA from device-tree\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Failed to translate MSA PA from device-tree\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
                }
                ret = ((22 as i32)).wrapping_neg();
                of_node_put(np);
                break '__lbl_out;
            }
            of_node_put(np);
            (*(r#priv)).msa_va = memremap((*(r#priv)).msa_pa, prop_size, (((2 as i32)) as u64));
            if (!(!((*(r#priv)).msa_va).is_null())) {
                {
                    { {
}
_printk(((b"%sicnss2: MSA PA ioremap failed: phy addr: %pa\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (((&raw mut (*(r#priv)).msa_pa)) as *mut u64)) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: MSA PA ioremap failed: phy addr: %pa\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(r#priv)).msa_pa)) as *mut u64));
                }
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_out;
            }
            (*(r#priv)).msa_mem_size = ((prop_size) as u32);
        } else {
            ret = of_property_read_u32((((*(dev)).of_node) as *const device_node), ((b"qcom,wlan-msa-memory\0".as_ptr()) as *const u8), (((&raw mut (*(r#priv)).msa_mem_size)) as *mut u32));
            if (((ret) != 0) || ((((*(r#priv)).msa_mem_size) == ((0 as u32))))) {
                {
                    { {
}
_printk(((b"%sicnss2: Fail to get MSA Memory Size: %u ret: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (*(r#priv)).msa_mem_size, ret) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Fail to get MSA Memory Size: %u ret: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(r#priv)).msa_mem_size, ret);
                }
                break '__lbl_out;
            }
            (*(r#priv)).msa_va = dmam_alloc_coherent((((&raw mut (*(pdev)).dev)) as *mut device), (((*(r#priv)).msa_mem_size) as u64), (((&raw mut (*(r#priv)).msa_pa)) as *mut u64), (3264 as u32));
            if (!(!((*(r#priv)).msa_va).is_null())) {
                {
                    { {
}
_printk(((b"%sicnss2: DMA alloc failed for MSA\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: DMA alloc failed for MSA\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
                }
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_out;
            }
        }
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2: MSA pa: %pa, MSA va: 0x%pK MSA Memory Size: 0x%x\n\0".as_ptr()) as *const u8), (((&raw mut (*(r#priv)).msa_pa)) as *mut u64), (*(r#priv)).msa_va, (*(r#priv)).msa_mem_size);
        }
        (*(r#priv)).use_prefix_path = ((of_property_read_bool(((((*((*(r#priv)).pdev)).dev).of_node) as *const device_node), ((b"qcom,fw-prefix\0".as_ptr()) as *const u8))) as u8);
        return (0 as i32);
    } // label: out
    return ret;
    0 as i32
}

// source line 6068
unsafe extern "C" fn icnss_smmu_fault_handler(mut domain: *mut iommu_domain, mut dev: *mut device, mut iova: u64, mut flags: i32, mut handler_token: *mut core::ffi::c_void) -> i32 {
    let mut r#priv: *mut icnss_priv = ((handler_token) as *mut icnss_priv);
    let mut fw_down_data: icnss_uevent_fw_down_data = { let mut __init: icnss_uevent_fw_down_data = core::mem::zeroed();
__init.crashed = ((0 as i32)) != 0;
__init };
    {
        { {
}
_printk(((b"%sicnss2: fatal: SMMU fault happened with IOVA 0x%lx\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), iova) };
        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: fatal: SMMU fault happened with IOVA 0x%lx\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), iova);
    }
    if (!(!(r#priv).is_null())) {
        {
            { {
}
_printk(((b"%sicnss2: priv is NULL\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: priv is NULL\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((19 as i32)).wrapping_neg();
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        clear_bit((((2 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
        (fw_down_data).crashed = ((1 as i32)) != 0;
        icnss_call_driver_uevent(r#priv, (((3 as i32)) as u32), (((((&raw mut (fw_down_data))) as *mut icnss_uevent_fw_down_data)) as *mut core::ffi::c_void));
        icnss_call_driver_uevent(r#priv, (((1 as i32)) as u32), (((((&raw mut (fw_down_data))) as *mut icnss_uevent_fw_down_data)) as *mut core::ffi::c_void));
    }
    icnss_trigger_recovery((((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device));
    return ((38 as i32)).wrapping_neg();
}

// source line 6180
unsafe extern "C" fn icnss_register_iommu_fault_handler_irq(mut r#priv: *mut icnss_priv) {
}

// source line 6184
#[inline(always)]
unsafe extern "C" fn icnss_pci_set_suspended(mut r#priv: *mut icnss_priv, mut val: i32) {
}

// source line 6190
unsafe extern "C" fn icnss_dt_parse_iommu_address(mut dev: *mut device, mut addr_win: *mut u32) -> i32 {
    let mut maps: *const u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u32);
    let mut end: *const u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u32);
    let mut size: i32 = 0 as i32;
    let mut of_node: *mut device_node = (*(dev)).of_node;
    let mut of_node_iova: *mut device_node = of_find_node_by_name(of_node, ((b"icnss2_iommu_region_partition\0".as_ptr()) as *const u8));
    if (!(!(of_node_iova).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    maps = ((of_get_property(((of_node_iova) as *const device_node), ((b"iommu-addresses\0".as_ptr()) as *const u8), (((&raw mut (size))) as *mut i32))) as *const u32);
    if (!(!(maps).is_null())) {
        of_node_put(of_node_iova);
        return ((22 as i32)).wrapping_neg();
    }
    end = (maps).wrapping_offset(({ let __a: u64 = ((size) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize);
    (*(addr_win).wrapping_offset(((0 as i32)) as isize)) = (0 as u32);
    (*(addr_win).wrapping_offset(((1 as i32)) as isize)) = (0 as u32);
    '__kf_loop_1: while ((maps) < (end)) {
        let mut iova: u64 = 0 as u64;
        let mut length: u64 = 0 as u64;
        { let __old = maps; let __nv = (__old).wrapping_offset(1); maps = __nv; __old };
        maps = of_translate_dma_region(of_node, maps, (((&raw mut (iova))) as *mut u64), (((&raw mut (length))) as *mut u64));
        if (!(((*(addr_win).wrapping_offset(((0 as i32)) as isize))) != 0)) {
            (*(addr_win).wrapping_offset(((0 as i32)) as isize)) = ((length) as u32);
        } else {
            (*(addr_win).wrapping_offset(((1 as i32)) as isize)) = ((((iova).wrapping_sub((((*(addr_win).wrapping_offset(((0 as i32)) as isize))) as u64)))) as u32);
        }
    }
    of_node_put(of_node_iova);
    return (if ((((*(addr_win).wrapping_offset(((0 as i32)) as isize))) != 0) && (((*(addr_win).wrapping_offset(((1 as i32)) as isize))) != 0)) { (0 as i32) } else { ((22 as i32)).wrapping_neg() });
}

// source line 6242
unsafe extern "C" fn icnss_set_smmu_fault_handler(mut r#priv: *mut icnss_priv) {
    iommu_set_fault_handler((*(r#priv)).iommu_domain, Some(icnss_smmu_fault_handler), ((r#priv) as *mut core::ffi::c_void));
}

// source line 6248
unsafe extern "C" fn icnss_smmu_dt_parse(mut r#priv: *mut icnss_priv) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut pdev: *mut platform_device = (*(r#priv)).pdev;
    let mut dev: *mut device = (((&raw mut (*(pdev)).dev)) as *mut device);
    let mut iommu_dma_type: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut res: *mut resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut resource);
    let mut addr_win: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    let mut of_node: *mut device_node = (*(dev)).of_node;
    let mut iommu_group_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    ret = of_property_read_u32_array(((of_node) as *const device_node), ((b"qcom,iommu-dma-addr-pool\0".as_ptr()) as *const u8), (((&raw mut (addr_win))) as *mut u32), (2 as u64));
    if (ret) != 0 {
        iommu_group_node = of_parse_phandle((((*(dev)).of_node) as *const device_node), ((b"qcom,iommu-group\0".as_ptr()) as *const u8), (0 as i32));
        if !(iommu_group_node).is_null() {
            of_node = iommu_group_node;
            ret = of_property_read_u32_array(((of_node) as *const device_node), ((b"qcom,iommu-dma-addr-pool\0".as_ptr()) as *const u8), (((&raw mut (addr_win))) as *mut u32), (2 as u64));
        }
    }
    if (ret) != 0 {
        ret = icnss_dt_parse_iommu_address(dev, (((&raw mut (addr_win))) as *mut u32));
    }
    if (ret) != 0 {
        {
            { {
}
_printk(((b"%sicnss2: SMMU IOVA base not found\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: SMMU IOVA base not found\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
    } else {
        (*(r#priv)).smmu_iova_start = (((*((((&raw mut (addr_win))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u64);
        (*(r#priv)).smmu_iova_len = (((*((((&raw mut (addr_win))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as u64);
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2: SMMU IOVA start: %pa, len: %zx\n\0".as_ptr()) as *const u8), (((&raw mut (*(r#priv)).smmu_iova_start)) as *mut u64), (*(r#priv)).smmu_iova_len);
        }
        (*(r#priv)).iommu_domain = iommu_get_domain_for_dev((((&raw mut (*(pdev)).dev)) as *mut device));
        if (!(!((*(r#priv)).iommu_domain).is_null())) {
            of_node_put(iommu_group_node);
            return ((517 as i32)).wrapping_neg();
        }
        ret = of_property_read_string(((of_node) as *const device_node), ((b"qcom,iommu-dma\0".as_ptr()) as *const u8), (((&raw mut (iommu_dma_type))) as *mut *const u8));
        if (((!((ret) != 0))) && ((!((strcmp(((b"fastmap\0".as_ptr()) as *const u8), iommu_dma_type)) != 0)))) {
            {
                (0 as i32);
                ipc_log_string(icnss_ipc_log_context, ((b"icnss2: SMMU S1 stage enabled\n\0".as_ptr()) as *const u8));
            }
            (*(r#priv)).smmu_s1_enable = ((1 as i32)) != 0;
            if (((((*(r#priv)).device_id) == ((((26448 as i32)) as u64)))) || ((((*(r#priv)).device_id) == ((((25680 as i32)) as u64))))) {
                icnss_set_smmu_fault_handler(r#priv);
            } else {
                if (((((*(r#priv)).device_id) == ((((30544 as i32)) as u64)))) || ((((*(r#priv)).device_id) == ((((34640 as i32)) as u64))))) {
                    icnss_register_iommu_fault_handler_irq(r#priv);
                }
            }
        }
        res = platform_get_resource_byname(pdev, (((512 as i32)) as u32), ((b"smmu_iova_ipa\0".as_ptr()) as *const u8));
        if (!(!(res).is_null())) {
            {
                { {
}
_printk(((b"%sicnss2: SMMU IOVA IPA not found\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: SMMU IOVA IPA not found\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
            }
        } else {
            (*(r#priv)).smmu_iova_ipa_start = (*(res)).start;
            (*(r#priv)).smmu_iova_ipa_current = (*(res)).start;
            (*(r#priv)).smmu_iova_ipa_len = resource_size(((res) as *const resource));
            {
                (0 as i32);
                ipc_log_string(icnss_ipc_log_context, ((b"icnss2: SMMU IOVA IPA start: %pa, len: %zx\n\0".as_ptr()) as *const u8), (((&raw mut (*(r#priv)).smmu_iova_ipa_start)) as *mut u64), (*(r#priv)).smmu_iova_ipa_len);
            }
        }
    }
    of_node_put(iommu_group_node);
    return (0 as i32);
}

// source line 6329
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_get_iova(mut r#priv: *mut icnss_priv, mut addr: *mut u64, mut size: *mut u64) -> i32 {
    if (!(!(r#priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    if (!(((*(r#priv)).smmu_iova_len) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(addr)) = (*(r#priv)).smmu_iova_start;
    (*(size)) = (*(r#priv)).smmu_iova_len;
    return (0 as i32);
}

// source line 6343
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_get_iova_ipa(mut r#priv: *mut icnss_priv, mut addr: *mut u64, mut size: *mut u64) -> i32 {
    if (!(!(r#priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    if (!(((*(r#priv)).smmu_iova_ipa_len) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(addr)) = (*(r#priv)).smmu_iova_ipa_start;
    (*(size)) = (*(r#priv)).smmu_iova_ipa_len;
    return (0 as i32);
}

// source line 6357
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_add_fw_prefix_name(mut r#priv: *mut icnss_priv, mut prefix_name: *mut u8, mut name: *mut u8) {
    if (!(!(r#priv).is_null())) {
        return;
    }
    if (!(((*(r#priv)).use_prefix_path) != 0)) {
        scnprintf(prefix_name, (((45 as i32)) as u64), ((b"%s\0".as_ptr()) as *const u8), name);
        return;
    }
    if (((*(r#priv)).device_id) == ((((43981 as i32)) as u64))) {
        scnprintf(prefix_name, (((45 as i32)) as u64), ((b"adrastea/%s\0".as_ptr()) as *const u8), name);
    } else {
        if (((*(r#priv)).device_id) == ((((26448 as i32)) as u64))) {
            if !((*(r#priv)).wcn_hw_version).is_null() {
                scnprintf(prefix_name, (((45 as i32)) as u64), ((b"%s/%s\0".as_ptr()) as *const u8), (*(r#priv)).wcn_hw_version, name);
            } else {
                scnprintf(prefix_name, (((45 as i32)) as u64), ((b"qca6750/%s\0".as_ptr()) as *const u8), name);
            }
        } else {
            if (((*(r#priv)).device_id) == ((((25680 as i32)) as u64))) {
                scnprintf(prefix_name, (((45 as i32)) as u64), ((b"wcn6450/%s\0".as_ptr()) as *const u8), name);
            } else {
                if (((*(r#priv)).device_id) == ((((30544 as i32)) as u64))) {
                    scnprintf(prefix_name, (((45 as i32)) as u64), ((b"wcn7750/%s\0".as_ptr()) as *const u8), name);
                } else {
                    if (((*(r#priv)).device_id) == ((((34640 as i32)) as u64))) {
                        scnprintf(prefix_name, (((45 as i32)) as u64), ((b"wcn8750/%s\0".as_ptr()) as *const u8), name);
                    }
                }
            }
        }
    }
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"icnss2: File added with prefix: %s\n\0".as_ptr()) as *const u8), prefix_name);
    }
}

// source line 6452
unsafe extern "C" fn icnss_init_control_params(mut r#priv: *mut icnss_priv) {
    let mut hw_version: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut ret: i32 = 0 as i32;
    ((*(r#priv)).ctrl_params).qmi_timeout = ((msecs_to_jiffies(((qmi_timeout) as u32))) as u32);
    ((*(r#priv)).ctrl_params).quirks = (64 as u64);
    ((*(r#priv)).ctrl_params).bdf_type = (((1 as i32)) as u32);
    if (((((((((((*(r#priv)).device_id) == ((((26448 as i32)) as u64)))) || ((((*(r#priv)).device_id) == ((((30544 as i32)) as u64)))))) || ((((*(r#priv)).device_id) == ((((34640 as i32)) as u64)))))) || ((((*(r#priv)).device_id) == ((((25680 as i32)) as u64)))))) || ((((of_property_read_bool(((((*((*(r#priv)).pdev)).dev).of_node) as *const device_node), ((b"wpss-support-enable\0".as_ptr()) as *const u8))) as i32)) != 0)) {
        (*(r#priv)).wpss_supported = ((1 as i32)) != 0;
    }
    if (((((((((*(r#priv)).device_id) == ((((26448 as i32)) as u64)))) || ((((*(r#priv)).device_id) == ((((30544 as i32)) as u64)))))) || ((((*(r#priv)).device_id) == ((((34640 as i32)) as u64)))))) || ((((*(r#priv)).device_id) == ((((25680 as i32)) as u64))))) {
        ret = of_property_read_string(((((*((*(r#priv)).pdev)).dev).of_node) as *const device_node), ((b"wcn-hw-version\0".as_ptr()) as *const u8), (((&raw mut (hw_version))) as *mut *const u8));
        if (!((ret) != 0)) {
            (*(r#priv)).wcn_hw_version = hw_version;
        }
    }
    if of_property_read_bool(((((*((*(r#priv)).pdev)).dev).of_node) as *const device_node), ((b"bdf-download-support\0".as_ptr()) as *const u8)) {
        (*(r#priv)).bdf_download_support = ((1 as i32)) != 0;
    }
    if of_property_read_bool(((((*((*(r#priv)).pdev)).dev).of_node) as *const device_node), ((b"rproc-fw-download\0".as_ptr()) as *const u8)) {
        (*(r#priv)).rproc_fw_download = ((1 as i32)) != 0;
    }
    if ((((((*(r#priv)).bdf_download_support) as i32)) != 0) && ((((*(r#priv)).device_id) == ((((43981 as i32)) as u64))))) {
        ((*(r#priv)).ctrl_params).bdf_type = (0 as u32);
    }
    if (((((*(r#priv)).device_id) == ((((30544 as i32)) as u64)))) || ((((*(r#priv)).device_id) == ((((34640 as i32)) as u64))))) {
        icnss_set_feature_list(r#priv, (6 as i32));
    }
    if of_property_read_bool(((((*((*(r#priv)).pdev)).dev).of_node) as *const device_node), ((b"qcom,rc-ep-short-channel\0".as_ptr()) as *const u8)) {
        icnss_set_feature_list(r#priv, (5 as i32));
    }
    if of_property_read_bool(((((*((*(r#priv)).pdev)).dev).of_node) as *const device_node), ((b"qcom,wlan-legacy-ipc-transport\0".as_ptr()) as *const u8)) {
        (*(r#priv)).legacy_ipc_transport = ((1 as i32)) != 0;
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2: Legacy IPC selected for soc_wake & PCI Endpoint Power Save\n\0".as_ptr()) as *const u8));
        }
    }
}

// source line 6507
unsafe extern "C" fn icnss_read_device_configs(mut r#priv: *mut icnss_priv) {
    if of_property_read_bool(((((*((*(r#priv)).pdev)).dev).of_node) as *const device_node), ((b"wlan-ipa-disabled\0".as_ptr()) as *const u8)) {
        set_bit((0 as i64), (((((&raw mut (*(r#priv)).device_config)) as *mut u64)) as *mut u64));
    }
    if of_property_read_bool(((((*((*(r#priv)).pdev)).dev).of_node) as *const device_node), ((b"qcom,wpss-self-recovery\0".as_ptr()) as *const u8)) {
        (*(r#priv)).wpss_self_recovery_enabled = ((1 as i32)) != 0;
    }
}

// source line 6519
#[inline(always)]
unsafe extern "C" fn icnss_runtime_pm_init(mut r#priv: *mut icnss_priv) {
    pm_runtime_get_sync((((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device));
    pm_runtime_forbid((((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device));
    pm_runtime_set_active((((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device));
    pm_runtime_enable((((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device));
}

// source line 6527
#[inline(always)]
unsafe extern "C" fn icnss_runtime_pm_deinit(mut r#priv: *mut icnss_priv) {
    pm_runtime_disable((((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device));
    pm_runtime_allow((((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device));
    pm_runtime_put_sync((((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device));
}

// source line 6534
#[inline(always)]
unsafe extern "C" fn icnss_use_nv_mac(mut r#priv: *mut icnss_priv) -> bool {
    return of_property_read_bool(((((*((*(r#priv)).pdev)).dev).of_node) as *const device_node), ((b"use-nv-mac\0".as_ptr()) as *const u8));
}

// source line 6540
unsafe extern "C" fn rproc_restart_level_notifier(mut data: *mut core::ffi::c_void, mut rproc: *mut rproc) {
    let mut restart_level_data: *mut icnss_subsys_restart_level_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_subsys_restart_level_data);
    {
        { {
}
_printk(((b"%sicnss2: rproc name: %s(%zu) recovery disable: %d\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8), (*(rproc)).name, strlen((*(rproc)).name), (((*(rproc)).recovery_disabled) as i32)) };
        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: rproc name: %s(%zu) recovery disable: %d\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(rproc)).name, strlen((*(rproc)).name), (((*(rproc)).recovery_disabled) as i32));
    }
    if !(strnstr((*(rproc)).name, ((b"wpss\0".as_ptr()) as *const u8), strlen((*(rproc)).name))).is_null() {
        restart_level_data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((1u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((1u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut icnss_subsys_restart_level_data);
        if (!(!(restart_level_data).is_null())) {
            return;
        }
        if (*(rproc)).recovery_disabled {
            (*(restart_level_data)).restart_level = (0 as u8);
        } else {
            (*(restart_level_data)).restart_level = (((1 as i32)) as u8);
        }
        icnss_driver_event_post(penv, (((17 as i32)) as u32), (0 as u32), ((restart_level_data) as *mut core::ffi::c_void));
    }
}

// source line 6564
unsafe extern "C" fn icnss_initialize_mem_pool(mut device_id: u64) {
    cnss_initialize_prealloc_pool(device_id);
}

// source line 6568
unsafe extern "C" fn icnss_deinitialize_mem_pool() {
    cnss_deinitialize_prealloc_pool();
}

// source line 6581
unsafe extern "C" fn register_rproc_restart_level_notifier() {
    register_trace_android_vh_rproc_recovery_set(Some(rproc_restart_level_notifier), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 6586
unsafe extern "C" fn unregister_rproc_restart_level_notifier() {
    unregister_trace_android_vh_rproc_recovery_set(Some(rproc_restart_level_notifier), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 6591
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_get_cpumask_for_wlan_rx_interrupts(mut dev: *mut device, mut cpu_mask: *mut u32) {
    let mut r#priv: *mut icnss_priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
    (*(cpu_mask)) = (*(r#priv)).cpumask_for_rx_intrs;
}

// source line 6600
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_get_cpumask_for_wlan_tx_comp_interrupts(mut dev: *mut device, mut cpu_mask: *mut u32) {
    let mut r#priv: *mut icnss_priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
    (*(cpu_mask)) = (*(r#priv)).cpumask_for_tx_comp_intrs;
}

// source line 6610
unsafe extern "C" fn icnss_get_cpumask_for_wlan_txrx_intr(mut r#priv: *mut icnss_priv) {
    let mut pdev: *mut platform_device = (*(r#priv)).pdev;
    let mut dev: *mut device = (((&raw mut (*(pdev)).dev)) as *mut device);
    let mut cpumask: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    let mut ret: i32 = (0 as i32);
    ret = of_property_read_u32_array((((*(dev)).of_node) as *const device_node), ((b"wlan-txrx-intr-cpumask\0".as_ptr()) as *const u8), (((&raw mut (cpumask))) as *mut u32), (((2 as i32)) as u64));
    if (ret) != 0 {
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2: irq affinity not defined in DT, applying default affinity\0".as_ptr()) as *const u8));
        }
        return;
    }
    (*(r#priv)).cpumask_for_rx_intrs = (*((((&raw mut (cpumask))) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    (*(r#priv)).cpumask_for_tx_comp_intrs = (*((((&raw mut (cpumask))) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
}

// source line 6629
unsafe extern "C" fn icnss_get_device_name(mut device_id: *const platform_device_id) -> *const u8 {
    match (((*(device_id)).driver_data) as i128) {
        26448 => '__kf_sw_1: {
            return ((b"MOSELLE\0".as_ptr()) as *const u8);
        },
        43981 => '__kf_sw_1: {
            return ((b"ADRASTEA\0".as_ptr()) as *const u8);
        },
        25680 => '__kf_sw_1: {
            return ((b"EVROS\0".as_ptr()) as *const u8);
        },
        30544 => '__kf_sw_1: {
            return ((b"ORNE\0".as_ptr()) as *const u8);
        },
        34640 => '__kf_sw_1: {
            return ((b"KASAI\0".as_ptr()) as *const u8);
        },
        _ => {}
    }
    return ((b"UNKNOWN\0".as_ptr()) as *const u8);
}

// source line 6650
unsafe extern "C" fn icnss_direct_link_probe(mut pdev: *mut platform_device) -> i32 {
    {
        { {
}
_printk(((b"%sicnss2: icnss direct link device probed!\n\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8)) };
        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: icnss direct link device probed!\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
    }
    return (0 as i32);
}

// source line 6659
unsafe extern "C" fn icnss_direct_link_remove(mut pdev: *mut platform_device) {
    {
        { {
}
_printk(((b"%sicnss2: icnss direct link device removed!\n\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8)) };
        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: icnss direct link device removed!\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
    }
}

// source line 6678
unsafe extern "C" fn icnss_vendor_wonder_comp_bind(mut comp: *mut device, mut master: *mut device, mut master_data: *mut core::ffi::c_void) -> i32 {
    {
        { {
}
_printk(((b"%sicnss2: vendor wonder bound to master device %s\n\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8), dev_name(((master) as *const device))) };
        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: vendor wonder bound to master device %s\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), dev_name(((master) as *const device)));
    }
    return (0 as i32);
}

// source line 6696
unsafe extern "C" fn icnss_vendor_wonder_comp_unbind(mut comp: *mut device, mut master: *mut device, mut master_data: *mut core::ffi::c_void) {
    {
        { {
}
_printk(((b"%sicnss2: vendor wonder unbound to master device\n\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8)) };
        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: vendor wonder unbound to master device\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
    }
}

// source line 6710
#[inline(always)]
unsafe extern "C" fn icnss_add_vendor_wonder_component() -> i32 {
    platform_set_drvdata(wonder_plat_dev, ((wonder_priv_data) as *mut core::ffi::c_void));
    return component_add((((&raw mut (*(wonder_plat_dev)).dev)) as *mut device), (((&raw const (wonder_comp_ops))) as *const component_ops));
}

// source line 6717
#[inline(always)]
unsafe extern "C" fn icnss_del_vendor_wonder_component() {
    component_del((((&raw mut (*(wonder_plat_dev)).dev)) as *mut device), (((&raw const (wonder_comp_ops))) as *const component_ops));
    platform_set_drvdata(wonder_plat_dev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 6723
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_set_vendor_wonder_priv_data(mut priv_data: *const core::ffi::c_void) -> i32 {
    wonder_priv_data = priv_data;
    if (!(!(wonder_plat_dev).is_null())) {
        {
            { {
}
_printk(((b"%sicnss2: vendor wonder plat device not available\n\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: vendor wonder plat device not available\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return (0 as i32);
    }
    if !(wonder_priv_data).is_null() {
        return icnss_add_vendor_wonder_component();
    }
    icnss_del_vendor_wonder_component();
    return (0 as i32);
}

// source line 6741
unsafe extern "C" fn icnss_wonder_probe(mut pdev: *mut platform_device) -> i32 {
    if (!(!(wonder_plat_dev).is_null())) {
        {
            { {
}
_printk(((b"%sicnss2: wlan vendor wonder device probed!\n\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: wlan vendor wonder device probed!\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        wonder_plat_dev = pdev;
        if !(wonder_priv_data).is_null() {
            return icnss_add_vendor_wonder_component();
        }
        return (0 as i32);
    }
    {
        { {
}
_printk(((b"%sicnss2: wlan vendor wonder device already exists!\n\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8)) };
        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: wlan vendor wonder device already exists!\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
    }
    return ((17 as i32)).wrapping_neg();
}

// source line 6760
unsafe extern "C" fn icnss_wonder_remove(mut pdev: *mut platform_device) {
    if ((!(wonder_plat_dev).is_null()) && (!(wonder_priv_data).is_null())) {
        icnss_del_vendor_wonder_component();
    }
    {
        { {
}
_printk(((b"%sicnss2: wlan vendor wonder device removed!\n\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8)) };
        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: wlan vendor wonder device removed!\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
    }
    wonder_plat_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    wonder_priv_data = (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void);
}

// source line 6774
unsafe extern "C" fn icnss_probe(mut pdev: *mut platform_device) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut bt_en_gpio: i32 = 0 as i32;
    let mut bt_en_gpio_val: i32 = 0 as i32;
    let mut device_name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut r#priv: *mut icnss_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_priv);
    let mut of_id: *const of_device_id = (core::ptr::null_mut::<core::ffi::c_void>() as *const of_device_id);
    let mut device_id: *const platform_device_id = (core::ptr::null_mut::<core::ffi::c_void>() as *const platform_device_id);
    let mut _res: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__4: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    let mut _old__5: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut prealloc_initialized: bool = false;
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__1: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__2: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__3: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__6: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__7: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__8: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_out_reset_drvdata: {
        '__lbl_out_free_resources: {
            '__lbl_unreg_bus_scale: {
                '__lbl_smmu_cleanup: {
                    '__lbl_out_destroy_wq: {
                        '__lbl_out_unregister_fw_service: {
                            ret = (0 as i32);
                            dev = (((&raw mut (*(pdev)).dev)) as *mut device);
                            of_id = of_match_device((((&raw const (icnss_dt_match))) as *const of_device_id), (((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device));
                            if (((!(!(of_id).is_null()))) || ((!(!((*(of_id)).data).is_null())))) {
                                {
                                    { {
}
_printk(((b"%sicnss2: Failed to find of match device!\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Failed to find of match device!\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
                                }
                                ret = ((19 as i32)).wrapping_neg();
                                break '__lbl_out_reset_drvdata;
                            }
                            device_id = (((*(of_id)).data) as *const platform_device_id);
                            if !(dev_get_drvdata(((dev) as *const device))).is_null() {
                                {
                                    { {
}
_printk(((b"%sicnss2: Driver is already initialized\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Driver is already initialized\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
                                }
                                return ((17 as i32)).wrapping_neg();
                            }
                            device_name = icnss_get_device_name(device_id);
                            {
                                (0 as i32);
                                ipc_log_string(icnss_ipc_log_context, ((b"icnss2: Platform driver probe for %s!\n\0".as_ptr()) as *const u8), device_name);
                            }
                            r#priv = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (6560u64), (3264 as u32))) as *mut icnss_priv);
                            if (!(!(r#priv).is_null())) {
                                return ((12 as i32)).wrapping_neg();
                            }
                            (*(r#priv)).magic = (((1522293436 as i32)) as u32);
                            dev_set_drvdata(dev, ((r#priv) as *mut core::ffi::c_void));
                            (*(r#priv)).pdev = pdev;
                            (*(r#priv)).device_id = (*(device_id)).driver_data;
                            (*(r#priv)).is_chain1_supported = ((1 as i32)) != 0;
                            INIT_LIST_HEAD((((&raw mut (*(r#priv)).vreg_list)) as *mut list_head));
                            INIT_LIST_HEAD((((&raw mut (*(r#priv)).clk_list)) as *mut list_head));
                            icnss_allow_recursive_recovery(dev);
                            icnss_get_cpumask_for_wlan_txrx_intr(r#priv);
                            (*(r#priv)).ddr_type = ((of_fdt_get_ddrtype()) as u32);
                            if (!(prealloc_initialized)) {
                                icnss_initialize_mem_pool((*(r#priv)).device_id);
                                prealloc_initialized = ((1 as i32)) != 0;
                            }
                            icnss_init_control_params(r#priv);
                            icnss_read_device_configs(r#priv);
                            ret = icnss_resource_parse(r#priv);
                            if (ret) != 0 {
                                break '__lbl_out_reset_drvdata;
                            }
                            if (((((*(r#priv)).device_id) == ((((30544 as i32)) as u64)))) && ((((gpio_is_valid(((*(r#priv)).pinctrl_info).bt_en_gpio)) as i32)) != 0)) {
                                bt_en_gpio = ((*(r#priv)).pinctrl_info).bt_en_gpio;
                                bt_en_gpio_val = gpio_get_value(((bt_en_gpio) as u32));
                                ret = gpio_direction_output(((bt_en_gpio) as u32), (0 as i32));
                                {
                                    { {
}
_printk(((b"%sicnss2: BT_EN GPIO(%d) before: %d after: %d\n\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8), bt_en_gpio, bt_en_gpio_val, gpio_get_value(((bt_en_gpio) as u32))) };
                                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: BT_EN GPIO(%d) before: %d after: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), bt_en_gpio, bt_en_gpio_val, gpio_get_value(((bt_en_gpio) as u32)));
                                }
                                if (ret) != 0 {
                                    { {
}
_printk(((b"%sicnss2: Failed to reset BT_EN GPIO(%d), err = %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), bt_en_gpio, ret) };
                                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Failed to reset BT_EN GPIO(%d), err = %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), bt_en_gpio, ret);
                                }
                                ret = (0 as i32);
                            }
                            ret = icnss_msa_dt_parse(r#priv);
                            if (ret) != 0 {
                                break '__lbl_out_free_resources;
                            }
                            ret = icnss_register_bus_scale(r#priv);
                            if (ret) != 0 {
                                break '__lbl_out_free_resources;
                            }
                            ret = icnss_smmu_dt_parse(r#priv);
                            if (ret) != 0 {
                                break '__lbl_unreg_bus_scale;
                            }
                            {
                                spinlock_check((((&raw mut (*(r#priv)).event_lock)) as *mut spinlock));
                                (*((((&raw mut (*(r#priv)).event_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
                            }
                            {
                                spinlock_check((((&raw mut (*(r#priv)).on_off_lock)) as *mut spinlock));
                                (*((((&raw mut (*(r#priv)).on_off_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
                            }
                            {
                                spinlock_check((((&raw mut (*(r#priv)).soc_wake_msg_lock)) as *mut spinlock));
                                (*((((&raw mut (*(r#priv)).soc_wake_msg_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
                            }
                            {
                                __mutex_init((((&raw mut (*(r#priv)).dev_lock)) as *mut mutex), ((b"&priv->dev_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                            }
                            {
                                __mutex_init((((&raw mut (*(r#priv)).tcdev_lock)) as *mut mutex), ((b"&priv->tcdev_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__1))) as *mut lock_class_key));
                            }
                            {
                                __mutex_init((((&raw mut (*(r#priv)).wpss_lock)) as *mut mutex), ((b"&priv->wpss_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__2))) as *mut lock_class_key));
                            }
                            (*(r#priv)).event_wq = { { let mut _res: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = alloc_workqueue_noprof(((b"icnss_driver_event\0".as_ptr()) as *const u8), (((2 as i32)) as u32), (1 as i32));
    {
    }
} else {
    _res = alloc_workqueue_noprof(((b"icnss_driver_event\0".as_ptr()) as *const u8), (((2 as i32)) as u32), (1 as i32));
}
_res } };
                            if (!(!((*(r#priv)).event_wq).is_null())) {
                                {
                                    { {
}
_printk(((b"%sicnss2: Workqueue creation failed\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Workqueue creation failed\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
                                }
                                ret = ((14 as i32)).wrapping_neg();
                                break '__lbl_smmu_cleanup;
                            }
                            {
                                {
                                    __init_work((((&raw mut (*(r#priv)).event_work)) as *mut work_struct), (0 as i32));
                                    (*((((&raw mut (*(r#priv)).event_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                                    INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(r#priv)).event_work)) as *mut work_struct))).entry)) as *mut list_head));
                                    (*((((&raw mut (*(r#priv)).event_work)) as *mut work_struct))).func = Some(icnss_driver_event_work);
                                }
                            }
                            INIT_LIST_HEAD((((&raw mut (*(r#priv)).event_list)) as *mut list_head));
                            if ((*(r#priv)).is_slate_rfa) != 0 {
                                init_completion((((&raw mut (*(r#priv)).slate_boot_complete)) as *mut completion));
                            }
                            ret = icnss_register_fw_service(r#priv);
                            if ((ret) < ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"%sicnss2: fw service registration failed: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: fw service registration failed: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                                }
                                break '__lbl_out_destroy_wq;
                            }
                            icnss_power_misc_params_init(r#priv);
                            icnss_enable_recovery(r#priv);
                            icnss_debugfs_create(r#priv);
                            icnss_sysfs_create(r#priv);
                            ret = device_init_wakeup((((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device), ((1 as i32)) != 0);
                            if (ret) != 0 {
                                { {
}
_printk(((b"%sicnss2: Failed to init platform device wakeup source, err = %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Failed to init platform device wakeup source, err = %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                            }
                            icnss_set_plat_priv(r#priv);
                            init_completion((((&raw mut (*(r#priv)).unblock_shutdown)) as *mut completion));
                            if (((((((((*(r#priv)).device_id) == ((((26448 as i32)) as u64)))) || ((((*(r#priv)).device_id) == ((((30544 as i32)) as u64)))))) || ((((*(r#priv)).device_id) == ((((34640 as i32)) as u64)))))) || ((((*(r#priv)).device_id) == ((((25680 as i32)) as u64))))) {
                                (*(r#priv)).soc_wake_wq = { { let mut _res__4: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old__5: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__4 = alloc_workqueue_noprof(((b"icnss_soc_wake_event\0".as_ptr()) as *const u8), (((18 as i32)) as u32), (1 as i32));
    {
    }
} else {
    _res__4 = alloc_workqueue_noprof(((b"icnss_soc_wake_event\0".as_ptr()) as *const u8), (((18 as i32)) as u32), (1 as i32));
}
_res__4 } };
                                if (!(!((*(r#priv)).soc_wake_wq).is_null())) {
                                    {
                                        { {
}
_printk(((b"%sicnss2: Soc wake Workqueue creation failed\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                                        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Soc wake Workqueue creation failed\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
                                    }
                                    ret = ((14 as i32)).wrapping_neg();
                                    break '__lbl_out_unregister_fw_service;
                                }
                                {
                                    {
                                        __init_work((((&raw mut (*(r#priv)).soc_wake_msg_work)) as *mut work_struct), (0 as i32));
                                        (*((((&raw mut (*(r#priv)).soc_wake_msg_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                                        INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(r#priv)).soc_wake_msg_work)) as *mut work_struct))).entry)) as *mut list_head));
                                        (*((((&raw mut (*(r#priv)).soc_wake_msg_work)) as *mut work_struct))).func = Some(icnss_soc_wake_msg_work);
                                    }
                                }
                                INIT_LIST_HEAD((((&raw mut (*(r#priv)).soc_wake_msg_list)) as *mut list_head));
                                ret = icnss_genl_init();
                                if ((ret) < ((0 as i32))) {
                                    { {
}
_printk(((b"%sicnss2: ICNSS genl init failed %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: ICNSS genl init failed %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                                }
                                init_completion((((&raw mut (*(r#priv)).smp2p_soc_wake_wait)) as *mut completion));
                                icnss_runtime_pm_init(r#priv);
                                icnss_aop_interface_init(r#priv);
                                set_bit((((21 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
                                (*(r#priv)).bdf_download_support = ((1 as i32)) != 0;
                                register_rproc_restart_level_notifier();
                            }
                            if (((((((*(r#priv)).device_id) == ((((30544 as i32)) as u64)))) || ((((*(r#priv)).device_id) == ((((25680 as i32)) as u64)))))) || ((((*(r#priv)).device_id) == ((((34640 as i32)) as u64))))) {
                                icnss_reboot_register_notifier(r#priv);
                            }
                            if (*(r#priv)).wpss_supported {
                                ret = icnss_dms_init(r#priv);
                                if (ret) != 0 {
                                    { {
}
_printk(((b"%sicnss2: ICNSS DMS init failed %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: ICNSS DMS init failed %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                                }
                                (*(r#priv)).use_nv_mac = ((icnss_use_nv_mac(r#priv)) as u8);
                                {
                                    (0 as i32);
                                    ipc_log_string(icnss_ipc_log_context, ((b"icnss2: NV MAC feature is %s\n\0".as_ptr()) as *const u8), (if ((((*(r#priv)).use_nv_mac) as i32)) != 0 { ((b"Mandatory\0".as_ptr()) as *mut u8) } else { ((b"Not Mandatory\0".as_ptr()) as *mut u8) }));
                                }
                            }
                            if ((((((*(r#priv)).wpss_supported) as i32)) != 0) || (((((*(r#priv)).rproc_fw_download) as i32)) != 0)) {
                                {
                                    __init_work((((&raw mut (wpss_loader))) as *mut work_struct), (0 as i32));
                                    (*((((&raw mut (wpss_loader))) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                                    INIT_LIST_HEAD((((&raw mut (*((((&raw mut (wpss_loader))) as *mut work_struct))).entry)) as *mut list_head));
                                    (*((((&raw mut (wpss_loader))) as *mut work_struct))).func = Some(icnss_wpss_load);
                                }
                            }
                            timer_init_key((((&raw mut (*(r#priv)).recovery_timer)) as *mut timer_list), Some(icnss_recovery_timeout_hdlr), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
                            if (*(r#priv)).wpss_self_recovery_enabled {
                                {
                                    {
                                        __init_work((((&raw mut (wpss_ssr_work))) as *mut work_struct), (0 as i32));
                                        (*((((&raw mut (wpss_ssr_work))) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                                        INIT_LIST_HEAD((((&raw mut (*((((&raw mut (wpss_ssr_work))) as *mut work_struct))).entry)) as *mut list_head));
                                        (*((((&raw mut (wpss_ssr_work))) as *mut work_struct))).func = Some(icnss_wpss_self_recovery);
                                    }
                                }
                                timer_init_key((((&raw mut (*(r#priv)).wpss_ssr_timer)) as *mut timer_list), Some(icnss_wpss_ssr_timeout_hdlr), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
                            }
                            icnss_register_ims_service(r#priv);
                            INIT_LIST_HEAD((((&raw mut (*(r#priv)).icnss_tcdev_list)) as *mut list_head));
                            {
                                { {
}
_printk(((b"%sicnss2: Platform driver probed successfully\n\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8)) };
                                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Platform driver probed successfully\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
                            }
                            return (0 as i32);
                        } // label: out_unregister_fw_service
                        icnss_unregister_fw_service(r#priv);
                    } // label: out_destroy_wq
                    destroy_workqueue((*(r#priv)).event_wq);
                } // label: smmu_cleanup
                (*(r#priv)).iommu_domain = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iommu_domain);
            } // label: unreg_bus_scale
            icnss_unregister_bus_scale(r#priv);
        } // label: out_free_resources
        icnss_put_resources(r#priv);
    } // label: out_reset_drvdata
    dev_set_drvdata(dev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 6974
unsafe extern "C" fn icnss_destroy_ramdump_device(mut ramdump_info: *mut icnss_ramdump_info) {
    if IS_ERR_OR_NULL(((ramdump_info) as *const core::ffi::c_void)) {
        return;
    }
    device_unregister((*(ramdump_info)).dev);
    ida_free((((&raw mut (rd_minor_id))) as *mut ida), (((*(ramdump_info)).minor) as u32));
    kfree(((ramdump_info) as *const core::ffi::c_void));
}

// source line 6987
unsafe extern "C" fn icnss_unregister_power_supply_notifier(mut r#priv: *mut icnss_priv) {
    if !((*(r#priv)).batt_psy).is_null() {
        power_supply_put((*(penv)).batt_psy);
    }
    if (*(r#priv)).psf_supported {
        { let mut _wq: *mut workqueue_struct = (*(r#priv)).soc_update_wq;
__flush_workqueue(_wq);
 };
        destroy_workqueue((*(r#priv)).soc_update_wq);
        power_supply_unreg_notifier((((&raw mut (*(r#priv)).psf_nb)) as *mut notifier_block));
    }
}

// source line 7002
unsafe extern "C" fn icnss_remove(mut pdev: *mut platform_device) {
    let mut r#priv: *mut icnss_priv = ((dev_get_drvdata((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device))) as *mut icnss_priv);
    {
        { {
}
_printk(((b"%sicnss2: Removing driver: state: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8), (*(r#priv)).state) };
        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Removing driver: state: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(r#priv)).state);
    }
    icnss_timer_delete((((&raw mut (*(r#priv)).recovery_timer)) as *mut timer_list));
    if (*(r#priv)).wpss_self_recovery_enabled {
        icnss_timer_delete((((&raw mut (*(r#priv)).wpss_ssr_timer)) as *mut timer_list));
    }
    device_init_wakeup((((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device), ((0 as i32)) != 0);
    icnss_unregister_ims_service(r#priv);
    icnss_debugfs_destroy(r#priv);
    icnss_unregister_power_supply_notifier(penv);
    icnss_sysfs_destroy(r#priv);
    complete_all((((&raw mut (*(r#priv)).unblock_shutdown)) as *mut completion));
    if ((*(r#priv)).is_slate_rfa) != 0 {
        complete((((&raw mut (*(r#priv)).slate_boot_complete)) as *mut completion));
        icnss_slate_ssr_unregister_notifier(r#priv);
        icnss_unregister_slate_event_notifier(r#priv);
    }
    icnss_destroy_ramdump_device((*(r#priv)).msa0_dump_dev);
    if (*(r#priv)).wpss_supported {
        icnss_dms_deinit(r#priv);
        icnss_wpss_early_ssr_unregister_notifier(r#priv);
        icnss_wpss_ssr_unregister_notifier(r#priv);
    } else {
        icnss_modem_ssr_unregister_notifier(r#priv);
        icnss_pdr_unregister_notifier(r#priv);
    }
    if (((((*(r#priv)).device_id) == ((((30544 as i32)) as u64)))) || ((((*(r#priv)).device_id) == ((((34640 as i32)) as u64))))) {
        icnss_reboot_unregister_notifier(r#priv);
    }
    if (((((((((*(r#priv)).device_id) == ((((26448 as i32)) as u64)))) || ((((*(r#priv)).device_id) == ((((30544 as i32)) as u64)))))) || ((((*(r#priv)).device_id) == ((((34640 as i32)) as u64)))))) || ((((*(r#priv)).device_id) == ((((25680 as i32)) as u64))))) {
        icnss_genl_exit();
        icnss_runtime_pm_deinit(r#priv);
        unregister_rproc_restart_level_notifier();
        complete_all((((&raw mut (*(r#priv)).smp2p_soc_wake_wait)) as *mut completion));
        icnss_destroy_ramdump_device((*(r#priv)).m3_dump_phyareg);
        icnss_destroy_ramdump_device((*(r#priv)).m3_dump_phydbg);
        icnss_destroy_ramdump_device((*(r#priv)).m3_dump_wmac0reg);
        icnss_destroy_ramdump_device((*(r#priv)).m3_dump_wcssdbg);
        icnss_destroy_ramdump_device((*(r#priv)).m3_dump_phyapdmem);
        if !((*(r#priv)).soc_wake_wq).is_null() {
            destroy_workqueue((*(r#priv)).soc_wake_wq);
        }
        icnss_aop_interface_deinit(r#priv);
    }
    class_destroy((((*(r#priv)).icnss_ramdump_class) as *const class));
    unregister_chrdev_region((*(r#priv)).icnss_ramdump_dev, (((256 as i32)) as u32));
    icnss_unregister_fw_service(r#priv);
    if !((*(r#priv)).event_wq).is_null() {
        destroy_workqueue((*(r#priv)).event_wq);
    }
    (*(r#priv)).iommu_domain = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iommu_domain);
    icnss_hw_power_off(r#priv);
    if !((*(r#priv)).wcn_ktb_info_buf).is_null() {
        kfree((((*(r#priv)).wcn_ktb_info_buf) as *const core::ffi::c_void));
    }
    icnss_put_resources(r#priv);
    icnss_deinitialize_mem_pool();
    dev_set_drvdata((((&raw mut (*(pdev)).dev)) as *mut device), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 7091
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_recovery_timeout_hdlr(mut t: *mut timer_list) {
    let mut r#priv: *mut icnss_priv = { {
}
(((((((t) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((5856 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_priv) };
    if ((((((*(r#priv)).is_slate_rfa) as i32)) != 0) && ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((24 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((24 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
        return;
    }
    {
        { {
}
_printk(((b"%sicnss2: Timeout waiting for FW Ready 0x%lx\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (*(r#priv)).state) };
        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Timeout waiting for FW Ready 0x%lx\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(r#priv)).state);
    }
    {
        {
            {
                { {
}
_printk(((b"%sicnss2: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (7100 as i32)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (7100 as i32));
            }
            {
                __kabi_asm_icnss2_main_12();
                {
                    {
                    }
                    core::hint::unreachable_unchecked();
                }
            }
        }
    }
}

// source line 7103
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_wpss_ssr_timeout_hdlr(mut t: *mut timer_list) {
    let mut r#priv: *mut icnss_priv = { {
}
(((((((t) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((5896 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_priv) };
    {
        { {
}
_printk(((b"%sicnss2: Timeout waiting for WPSS SSR notification 0x%lx\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (*(r#priv)).state) };
        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Timeout waiting for WPSS SSR notification 0x%lx\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(r#priv)).state);
    }
    schedule_work((((&raw mut (wpss_ssr_work))) as *mut work_struct));
}

// source line 7113
unsafe extern "C" fn icnss_pm_suspend(mut dev: *mut device) -> i32 {
    let mut r#priv: *mut icnss_priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
    let mut ret: i32 = (0 as i32);
    if (!(!(r#priv).is_null())) {
        {
            { {
}
_printk(((b"%sicnss2: icnss priv is NULL\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: icnss priv is NULL\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((12 as i32)).wrapping_neg();
    }
    if (((*(r#priv)).magic) != ((((1522293436 as i32)) as u32))) {
        {
            { {
}
_printk(((b"%sicnss2: Invalid drvdata for pm suspend: dev %pK, data %pK, magic 0x%x\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), dev, r#priv, (*(r#priv)).magic) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Invalid drvdata for pm suspend: dev %pK, data %pK, magic 0x%x\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), dev, r#priv, (*(r#priv)).magic);
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_long_context, ((b"icnss2: PM Suspend, state: 0x%lx\n\0".as_ptr()) as *const u8), (*(r#priv)).state);
    }
    if (((((((!(!((*(r#priv)).ops).is_null()))) || ((!(((*((*(r#priv)).ops)).pm_suspend).is_some()))))) || ((((icnss_is_smp2p_valid(r#priv, (0 as u32))) as i32)) != 0))) || ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
        return (0 as i32);
    }
    ret = (((*((*(r#priv)).ops)).pm_suspend).unwrap_unchecked())(dev);
    if ((ret) == ((0 as i32))) {
        if (((((((((*(r#priv)).device_id) == ((((26448 as i32)) as u64)))) || ((((*(r#priv)).device_id) == ((((30544 as i32)) as u64)))))) || ((((*(r#priv)).device_id) == ((((34640 as i32)) as u64)))))) || ((((*(r#priv)).device_id) == ((((25680 as i32)) as u64))))) {
            if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((9 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((9 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0) || ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((16 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((16 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
                return (0 as i32);
            }
            ret = icnss_send_smp2p(r#priv, (((1 as i32)) as u32), (0 as u32));
            icnss_pci_set_suspended(r#priv, (1 as i32));
        }
        { let __lp = ((&raw mut ((*(r#priv)).stats).pm_suspend)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        set_bit((((5 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
    } else {
        { let __lp = ((&raw mut ((*(r#priv)).stats).pm_suspend_err)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    return ret;
}

// source line 7159
unsafe extern "C" fn icnss_pm_resume(mut dev: *mut device) -> i32 {
    let mut r#priv: *mut icnss_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_priv);
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        r#priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
        ret = (0 as i32);
        if (!(!(r#priv).is_null())) {
            {
                { {
}
_printk(((b"%sicnss2: icnss priv is NULL\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: icnss priv is NULL\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
            }
            return ((12 as i32)).wrapping_neg();
        }
        if (((*(r#priv)).magic) != ((((1522293436 as i32)) as u32))) {
            {
                { {
}
_printk(((b"%sicnss2: Invalid drvdata for pm resume: dev %pK, data %pK, magic 0x%x\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), dev, r#priv, (*(r#priv)).magic) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Invalid drvdata for pm resume: dev %pK, data %pK, magic 0x%x\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), dev, r#priv, (*(r#priv)).magic);
            }
            return ((22 as i32)).wrapping_neg();
        }
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_long_context, ((b"icnss2: PM resume, state: 0x%lx\n\0".as_ptr()) as *const u8), (*(r#priv)).state);
        }
        if (((((((!(!((*(r#priv)).ops).is_null()))) || ((!(((*((*(r#priv)).ops)).pm_resume).is_some()))))) || ((((icnss_is_smp2p_valid(r#priv, (0 as u32))) as i32)) != 0))) || ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
            break '__lbl_out;
        }
        ret = (((*((*(r#priv)).ops)).pm_resume).unwrap_unchecked())(dev);
        icnss_pci_set_suspended(r#priv, (0 as i32));
    } // label: out
    if ((ret) == ((0 as i32))) {
        { let __lp = ((&raw mut ((*(r#priv)).stats).pm_resume)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        clear_bit((((5 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
    } else {
        { let __lp = ((&raw mut ((*(r#priv)).stats).pm_resume_err)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    return ret;
    0 as i32
}

// source line 7194
unsafe extern "C" fn icnss_pm_suspend_noirq(mut dev: *mut device) -> i32 {
    let mut r#priv: *mut icnss_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_priv);
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        r#priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
        ret = (0 as i32);
        if (!(!(r#priv).is_null())) {
            {
                { {
}
_printk(((b"%sicnss2: icnss priv is NULL\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: icnss priv is NULL\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
            }
            return ((12 as i32)).wrapping_neg();
        }
        if (((*(r#priv)).magic) != ((((1522293436 as i32)) as u32))) {
            {
                { {
}
_printk(((b"%sicnss2: Invalid drvdata for pm suspend_noirq: dev %pK, data %pK, magic 0x%x\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), dev, r#priv, (*(r#priv)).magic) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Invalid drvdata for pm suspend_noirq: dev %pK, data %pK, magic 0x%x\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), dev, r#priv, (*(r#priv)).magic);
            }
            return ((22 as i32)).wrapping_neg();
        }
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_long_context, ((b"icnss2: PM suspend_noirq, state: 0x%lx\n\0".as_ptr()) as *const u8), (*(r#priv)).state);
        }
        if (((((!(!((*(r#priv)).ops).is_null()))) || ((!(((*((*(r#priv)).ops)).suspend_noirq).is_some()))))) || ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
            break '__lbl_out;
        }
        ret = (((*((*(r#priv)).ops)).suspend_noirq).unwrap_unchecked())(dev);
    } // label: out
    if ((ret) == ((0 as i32))) {
        { let __lp = ((&raw mut ((*(r#priv)).stats).pm_suspend_noirq)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        set_bit((((6 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
    } else {
        { let __lp = ((&raw mut ((*(r#priv)).stats).pm_suspend_noirq_err)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    return ret;
    0 as i32
}

// source line 7228
unsafe extern "C" fn icnss_pm_resume_noirq(mut dev: *mut device) -> i32 {
    let mut r#priv: *mut icnss_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_priv);
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        r#priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
        ret = (0 as i32);
        if (!(!(r#priv).is_null())) {
            {
                { {
}
_printk(((b"%sicnss2: icnss priv is NULL\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: icnss priv is NULL\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
            }
            return ((12 as i32)).wrapping_neg();
        }
        if (((*(r#priv)).magic) != ((((1522293436 as i32)) as u32))) {
            {
                { {
}
_printk(((b"%sicnss2: Invalid drvdata for pm resume_noirq: dev %pK, data %pK, magic 0x%x\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), dev, r#priv, (*(r#priv)).magic) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Invalid drvdata for pm resume_noirq: dev %pK, data %pK, magic 0x%x\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), dev, r#priv, (*(r#priv)).magic);
            }
            return ((22 as i32)).wrapping_neg();
        }
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_long_context, ((b"icnss2: PM resume_noirq, state: 0x%lx\n\0".as_ptr()) as *const u8), (*(r#priv)).state);
        }
        if (((((!(!((*(r#priv)).ops).is_null()))) || ((!(((*((*(r#priv)).ops)).resume_noirq).is_some()))))) || ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
            break '__lbl_out;
        }
        ret = (((*((*(r#priv)).ops)).resume_noirq).unwrap_unchecked())(dev);
    } // label: out
    if ((ret) == ((0 as i32))) {
        { let __lp = ((&raw mut ((*(r#priv)).stats).pm_resume_noirq)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        clear_bit((((6 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
    } else {
        { let __lp = ((&raw mut ((*(r#priv)).stats).pm_resume_noirq_err)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    return ret;
    0 as i32
}

// source line 7262
unsafe extern "C" fn icnss_pm_runtime_suspend(mut dev: *mut device) -> i32 {
    let mut r#priv: *mut icnss_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_priv);
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        r#priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
        ret = (0 as i32);
        if (!(!(r#priv).is_null())) {
            {
                { {
}
_printk(((b"%sicnss2: icnss priv is NULL\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: icnss priv is NULL\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
            }
            return ((12 as i32)).wrapping_neg();
        }
        if (((*(r#priv)).device_id) == ((((43981 as i32)) as u64))) {
            {
                { {
}
_printk(((b"%sicnss2: Ignore runtime suspend:\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Ignore runtime suspend:\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
            }
            break '__lbl_out;
        }
        if (((*(r#priv)).magic) != ((((1522293436 as i32)) as u32))) {
            {
                { {
}
_printk(((b"%sicnss2: Invalid drvdata for runtime suspend: dev %pK, data %pK, magic 0x%x\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), dev, r#priv, (*(r#priv)).magic) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Invalid drvdata for runtime suspend: dev %pK, data %pK, magic 0x%x\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), dev, r#priv, (*(r#priv)).magic);
            }
            return ((22 as i32)).wrapping_neg();
        }
        if (((((!(!((*(r#priv)).ops).is_null()))) || ((!(((*((*(r#priv)).ops)).runtime_suspend).is_some()))))) || ((((icnss_is_smp2p_valid(r#priv, (0 as u32))) as i32)) != 0)) {
            break '__lbl_out;
        }
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_long_context, ((b"icnss2: Runtime suspend\n\0".as_ptr()) as *const u8));
        }
        ret = (((*((*(r#priv)).ops)).runtime_suspend).unwrap_unchecked())(dev);
        if (!((ret) != 0)) {
            if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((9 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((9 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0) || ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((16 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((16 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
                return (0 as i32);
            }
            ret = icnss_send_smp2p(r#priv, (((1 as i32)) as u32), (0 as u32));
            icnss_pci_set_suspended(r#priv, (1 as i32));
        }
    } // label: out
    return ret;
    0 as i32
}

// source line 7302
unsafe extern "C" fn icnss_pm_runtime_resume(mut dev: *mut device) -> i32 {
    let mut r#priv: *mut icnss_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_priv);
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        r#priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
        ret = (0 as i32);
        if (!(!(r#priv).is_null())) {
            {
                { {
}
_printk(((b"%sicnss2: icnss priv is NULL\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: icnss priv is NULL\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
            }
            return ((12 as i32)).wrapping_neg();
        }
        if (((*(r#priv)).device_id) == ((((43981 as i32)) as u64))) {
            {
                { {
}
_printk(((b"%sicnss2: Ignore runtime resume\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Ignore runtime resume\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
            }
            break '__lbl_out;
        }
        if (((*(r#priv)).magic) != ((((1522293436 as i32)) as u32))) {
            {
                { {
}
_printk(((b"%sicnss2: Invalid drvdata for runtime resume: dev %pK, data %pK, magic 0x%x\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), dev, r#priv, (*(r#priv)).magic) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Invalid drvdata for runtime resume: dev %pK, data %pK, magic 0x%x\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), dev, r#priv, (*(r#priv)).magic);
            }
            return ((22 as i32)).wrapping_neg();
        }
        if (((((!(!((*(r#priv)).ops).is_null()))) || ((!(((*((*(r#priv)).ops)).runtime_resume).is_some()))))) || ((((icnss_is_smp2p_valid(r#priv, (0 as u32))) as i32)) != 0)) {
            break '__lbl_out;
        }
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_long_context, ((b"icnss2: Runtime resume, state: 0x%lx\n\0".as_ptr()) as *const u8), (*(r#priv)).state);
        }
        ret = (((*((*(r#priv)).ops)).runtime_resume).unwrap_unchecked())(dev);
        icnss_pci_set_suspended(r#priv, (0 as i32));
    } // label: out
    return ret;
    0 as i32
}

// source line 7335
unsafe extern "C" fn icnss_pm_runtime_idle(mut dev: *mut device) -> i32 {
    let mut r#priv: *mut icnss_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_priv);
    '__lbl_out: {
        r#priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
        if (!(!(r#priv).is_null())) {
            {
                { {
}
_printk(((b"%sicnss2: icnss priv is NULL\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: icnss priv is NULL\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
            }
            return ((12 as i32)).wrapping_neg();
        }
        if (((*(r#priv)).device_id) == ((((43981 as i32)) as u64))) {
            {
                { {
}
_printk(((b"%sicnss2: Ignore runtime idle\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Ignore runtime idle\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
            }
            break '__lbl_out;
        }
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_long_context, ((b"icnss2: Runtime idle\n\0".as_ptr()) as *const u8));
        }
        pm_request_autosuspend(dev);
    } // label: out
    return ((16 as i32)).wrapping_neg();
    0 as i32
}

// source line 7403
unsafe extern "C" fn icnss_has_valid_dt_node() -> bool {
    let mut dn: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    {
        dn = of_find_matching_node((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node), (((&raw const (icnss_dt_match))) as *const of_device_id));
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut device_node = of_find_matching_node(dn, (((&raw const (icnss_dt_match))) as *const of_device_id)); dn = __v; __v }; }
            if !(!(dn).is_null()) { break '__kf_loop_1; }
            if of_device_is_available(((dn) as *const device_node)) {
                return ((1 as i32)) != 0;
            }
        }
    }
    {
        { {
}
_printk(((b"%sicnss2: No valid icnss2 dtsi entry\n\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8)) };
        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: No valid icnss2 dtsi entry\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
    }
    return ((0 as i32)) != 0;
}

// source line 7416
unsafe extern "C" fn icnss_direct_link_has_valid_dt_node() -> bool {
    let mut dn: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    {
        dn = of_find_matching_node((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node), (((&raw const (icnss_direct_link_dt_match))) as *const of_device_id));
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut device_node = of_find_matching_node(dn, (((&raw const (icnss_direct_link_dt_match))) as *const of_device_id)); dn = __v; __v }; }
            if !(!(dn).is_null()) { break '__kf_loop_1; }
            if of_device_is_available(((dn) as *const device_node)) {
                return ((1 as i32)) != 0;
            }
        }
    }
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"icnss2: No valid icnss2 direct link dtsi entry\n\0".as_ptr()) as *const u8));
    }
    return ((0 as i32)) != 0;
}

// source line 7429
unsafe extern "C" fn icnss_wonder_has_valid_dt_node() -> bool {
    let mut dn: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    {
        dn = of_find_matching_node((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node), (((&raw const (icnss_wonder_dt_match))) as *const of_device_id));
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut device_node = of_find_matching_node(dn, (((&raw const (icnss_wonder_dt_match))) as *const of_device_id)); dn = __v; __v }; }
            if !(!(dn).is_null()) { break '__kf_loop_1; }
            if of_device_is_available(((dn) as *const device_node)) {
                return ((1 as i32)) != 0;
            }
        }
    }
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"icnss2: No valid icnss2 vendor wonder dtsi entry\n\0".as_ptr()) as *const u8));
    }
    return ((0 as i32)) != 0;
}

// source line 7442
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn icnss_initialize() -> i32 {
    let mut ret: i32 = 0 as i32;
    if (!(icnss_has_valid_dt_node())) {
        return ((19 as i32)).wrapping_neg();
    }
    icnss_debug_init();
    ret = __platform_driver_register((((&raw mut (icnss_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"icnss2\0".as_ptr()) as *const u8));
    if (((!((ret) != 0))) && ((((icnss_direct_link_has_valid_dt_node()) as i32)) != 0)) {
        ret = __platform_driver_register((((&raw mut (icnss_direct_link_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"icnss2\0".as_ptr()) as *const u8));
        {
            { {
}
_printk(((b"%sicnss2: Direct link driver register status:%d\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8), ret) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Direct link driver register status:%d\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
        }
        if (ret) != 0 {
            platform_driver_unregister((((&raw mut (icnss_driver))) as *mut platform_driver));
            icnss_debug_deinit();
            return ret;
        }
    }
    if (((!((ret) != 0))) && ((((icnss_wonder_has_valid_dt_node()) as i32)) != 0)) {
        ret = __platform_driver_register((((&raw mut (icnss_wonder_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"icnss2\0".as_ptr()) as *const u8));
        {
            { {
}
_printk(((b"%sicnss2: Vendor wonder driver register status:%d\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8), ret) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2: Vendor wonder driver register status:%d\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
        }
        if (ret) != 0 {
            platform_driver_unregister((((&raw mut (icnss_direct_link_driver))) as *mut platform_driver));
            platform_driver_unregister((((&raw mut (icnss_driver))) as *mut platform_driver));
            icnss_debug_deinit();
        }
    }
    return ret;
}

// source line 7475
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn icnss_exit() {
    platform_driver_unregister((((&raw mut (icnss_driver))) as *mut platform_driver));
    platform_driver_unregister((((&raw mut (icnss_direct_link_driver))) as *mut platform_driver));
    platform_driver_unregister((((&raw mut (icnss_wonder_driver))) as *mut platform_driver));
    icnss_debug_deinit();
}

