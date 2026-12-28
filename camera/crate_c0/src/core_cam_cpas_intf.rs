// ===========================================================================
// LAYER 1: Module Core Logic — cam_cpas_intf
// Source: qcom/opensource/camera-kernel/drivers/cam_cpas/cam_cpas_intf.c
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
    pub static mut g_cpas_intf: *mut cam_cpas_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_intf);
    pub static mut cpas_subdev_core_ops: v4l2_subdev_core_ops = unsafe { { let mut __init: v4l2_subdev_core_ops = core::mem::zeroed();
__init.ioctl = Some(cam_cpas_subdev_ioctl);
__init } };
    pub static cpas_subdev_ops: v4l2_subdev_ops = unsafe { { let mut __init: v4l2_subdev_ops = core::mem::zeroed();
__init.core = (((((&raw mut (cpas_subdev_core_ops))) as *mut v4l2_subdev_core_ops)) as *const v4l2_subdev_core_ops);
__init } };
    pub static cpas_subdev_intern_ops: v4l2_subdev_internal_ops = unsafe { { let mut __init: v4l2_subdev_internal_ops = core::mem::zeroed();
__init.open = Some(cam_cpas_subdev_open);
__init.close = Some(cam_cpas_subdev_close);
__init } };
    pub static cam_cpas_dev_component_ops: component_ops = unsafe { { let mut __init: component_ops = core::mem::zeroed();
__init.bind = Some(cam_cpas_dev_component_bind);
__init.unbind = Some(cam_cpas_dev_component_unbind);
__init } };
    pub static cam_cpas_dt_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 99u8;
__init[0].compatible[6] = 97u8;
__init[0].compatible[7] = 109u8;
__init[0].compatible[8] = 45u8;
__init[0].compatible[9] = 99u8;
__init[0].compatible[10] = 112u8;
__init[0].compatible[11] = 97u8;
__init[0].compatible[12] = 115u8;
__init[0].data = (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void);
__init } };
    #[unsafe(no_mangle)]
    pub static mut cam_cpas_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(cam_cpas_dev_probe);
__init.remove = Some(cam_cpas_dev_remove);
__init.driver.name = ((b"cam-cpas\0".as_ptr()) as *const u8);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.driver.of_match_table = (((&raw const (cam_cpas_dt_match))) as *const of_device_id);
__init.driver.suppress_bind_attrs = ((1 as i32)) != 0;
__init } };
}
use __globals::g_cpas_intf;
use __globals::cpas_subdev_core_ops;
use __globals::cpas_subdev_ops;
use __globals::cpas_subdev_intern_ops;
use __globals::cam_cpas_dev_component_ops;
use __globals::cam_cpas_dt_match;
pub use __globals::cam_cpas_driver;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_cpas_axi_util_path_type_to_string: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_cpas_axi_util_path_type_to_string ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_cpas_axi_util_trans_type_to_string: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_cpas_axi_util_trans_type_to_string ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_cpas_axi_util_drv_vote_lvl_to_string: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_cpas_axi_util_drv_vote_lvl_to_string ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_cpas_util_vote_type_to_string: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_cpas_util_vote_type_to_string ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_cpas_query_drv_enable: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_cpas_query_drv_enable ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_cpas_csid_process_resume: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_cpas_csid_process_resume ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_cpas_csid_input_core_info_update: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_cpas_csid_input_core_info_update ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_cpas_dump_camnoc_buff_fill_info: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_cpas_dump_camnoc_buff_fill_info ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_cpas_is_feature_supported: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_cpas_is_feature_supported ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_cpas_get_hw_info: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_cpas_get_hw_info ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_cpas_set_addr_trans: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_cpas_set_addr_trans ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_cpas_reg_write: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_cpas_reg_write ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_cpas_reg_read: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_cpas_reg_read ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_cpas_update_axi_vote: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_cpas_update_axi_vote ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_cpas_update_ahb_vote: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_cpas_update_ahb_vote ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_cpas_stop: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_cpas_stop ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_cpas_start: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_cpas_start ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_cpas_log_votes: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_cpas_log_votes ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_cpas_select_qos_settings: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_cpas_select_qos_settings ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_cpas_enable_tpg_mux_sel: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_cpas_enable_tpg_mux_sel ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_cpas_notify_event: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_cpas_notify_event ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_cpas_unregister_client: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_cpas_unregister_client ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_cpas_register_client: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_cpas_register_client ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_cpas_get_scid: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_cpas_get_scid ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_cpas_prepare_subpart_info: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_cpas_prepare_subpart_info ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_cpas_activate_llcc: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_cpas_activate_llcc ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_cpas_deactivate_llcc: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_cpas_deactivate_llcc ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_cpas_configure_staling_llcc: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_cpas_configure_staling_llcc ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_cpas_notif_increment_staling_counter: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_cpas_notif_increment_staling_counter ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_cpas_is_notif_staling_supported: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_cpas_is_notif_staling_supported ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_cpas_is_fw_based_sys_caching_supported: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_cpas_is_fw_based_sys_caching_supported ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_cpas_query_domain_id_security_support: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_cpas_query_domain_id_security_support ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_cpas_enable_clks_for_domain_id: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_cpas_enable_clks_for_domain_id ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_cpas_dump_state_monitor_info: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_cpas_dump_state_monitor_info ; .previous");

// source line 72
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_axi_util_path_type_to_string(mut path_data_type: u32) -> *const u8 {
    match ((path_data_type) as i128) {
        0 => '__kf_sw_1: {
            return ((b"IFE_LINEAR\0".as_ptr()) as *const u8);
        },
        1 => '__kf_sw_1: {
            return ((b"IFE_VID\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"IFE_DISP\0".as_ptr()) as *const u8);
        },
        3 => '__kf_sw_1: {
            return ((b"IFE_STATS\0".as_ptr()) as *const u8);
        },
        4 => '__kf_sw_1: {
            return ((b"IFE_RDI0\0".as_ptr()) as *const u8);
        },
        5 => '__kf_sw_1: {
            return ((b"IFE_RDI1\0".as_ptr()) as *const u8);
        },
        6 => '__kf_sw_1: {
            return ((b"IFE_RDI2\0".as_ptr()) as *const u8);
        },
        7 => '__kf_sw_1: {
            return ((b"IFE_RDI3\0".as_ptr()) as *const u8);
        },
        8 => '__kf_sw_1: {
            return ((b"IFE_PDAF\0".as_ptr()) as *const u8);
        },
        9 => '__kf_sw_1: {
            return ((b"IFE_PIXEL_RAW\0".as_ptr()) as *const u8);
        },
        10 => '__kf_sw_1: {
            return ((b"IFE_FULL\0".as_ptr()) as *const u8);
        },
        11 => '__kf_sw_1: {
            return ((b"IFE_DS2\0".as_ptr()) as *const u8);
        },
        12 => '__kf_sw_1: {
            return ((b"IFE_DS4\0".as_ptr()) as *const u8);
        },
        13 => '__kf_sw_1: {
            return ((b"IFE_DS16\0".as_ptr()) as *const u8);
        },
        14 => '__kf_sw_1: {
            return ((b"IFE_RDI4\0".as_ptr()) as *const u8);
        },
        15 => '__kf_sw_1: {
            return ((b"IFE_PDAF_1\0".as_ptr()) as *const u8);
        },
        16 => '__kf_sw_1: {
            return ((b"IFE_PDAF_2\0".as_ptr()) as *const u8);
        },
        17 => '__kf_sw_1: {
            return ((b"IFE_PDAF_3\0".as_ptr()) as *const u8);
        },
        18 => '__kf_sw_1: {
            return ((b"IFE_IR\0".as_ptr()) as *const u8);
        },
        19 => '__kf_sw_1: {
            return ((b"IFE_FD\0".as_ptr()) as *const u8);
        },
        32 => '__kf_sw_1: {
            return ((b"IPE_RD_IN\0".as_ptr()) as *const u8);
        },
        33 => '__kf_sw_1: {
            return ((b"IPE_RD_REF\0".as_ptr()) as *const u8);
        },
        34 => '__kf_sw_1: {
            return ((b"IPE_WR_VID\0".as_ptr()) as *const u8);
        },
        35 => '__kf_sw_1: {
            return ((b"IPE_WR_DISP\0".as_ptr()) as *const u8);
        },
        36 => '__kf_sw_1: {
            return ((b"IPE_WR_REF\0".as_ptr()) as *const u8);
        },
        37 => '__kf_sw_1: {
            return ((b"IPE_WR_APP\0".as_ptr()) as *const u8);
        },
        64 => '__kf_sw_1: {
            return ((b"OPE_RD_IN\0".as_ptr()) as *const u8);
        },
        65 => '__kf_sw_1: {
            return ((b"OPE_RD_REF\0".as_ptr()) as *const u8);
        },
        66 => '__kf_sw_1: {
            return ((b"OPE_WR_VID\0".as_ptr()) as *const u8);
        },
        67 => '__kf_sw_1: {
            return ((b"OPE_WR_DISP\0".as_ptr()) as *const u8);
        },
        68 => '__kf_sw_1: {
            return ((b"OPE_WR_REF\0".as_ptr()) as *const u8);
        },
        96 => '__kf_sw_1: {
            return ((b"SFE_NRDI\0".as_ptr()) as *const u8);
        },
        97 => '__kf_sw_1: {
            return ((b"SFE_RDI0\0".as_ptr()) as *const u8);
        },
        98 => '__kf_sw_1: {
            return ((b"SFE_RDI1\0".as_ptr()) as *const u8);
        },
        99 => '__kf_sw_1: {
            return ((b"SFE_RDI2\0".as_ptr()) as *const u8);
        },
        100 => '__kf_sw_1: {
            return ((b"SFE_RDI3\0".as_ptr()) as *const u8);
        },
        101 => '__kf_sw_1: {
            return ((b"SFE_RDI4\0".as_ptr()) as *const u8);
        },
        102 => '__kf_sw_1: {
            return ((b"SFE_STATS\0".as_ptr()) as *const u8);
        },
        128 => '__kf_sw_1: {
            return ((b"CRE_RD_IN\0".as_ptr()) as *const u8);
        },
        129 => '__kf_sw_1: {
            return ((b"CRE_WR_OUT\0".as_ptr()) as *const u8);
        },
        160 => '__kf_sw_1: {
            return ((b"OFE_RD_EXT\0".as_ptr()) as *const u8);
        },
        161 => '__kf_sw_1: {
            return ((b"OFE_RD_INT_PDI\0".as_ptr()) as *const u8);
        },
        162 => '__kf_sw_1: {
            return ((b"OFE_RD_INT_HDR\0".as_ptr()) as *const u8);
        },
        163 => '__kf_sw_1: {
            return ((b"OFE_WR_VID\0".as_ptr()) as *const u8);
        },
        164 => '__kf_sw_1: {
            return ((b"OFE_WR_DISP\0".as_ptr()) as *const u8);
        },
        165 => '__kf_sw_1: {
            return ((b"OFE_WR_IR\0".as_ptr()) as *const u8);
        },
        166 => '__kf_sw_1: {
            return ((b"OFE_WR_HDR_LTM\0".as_ptr()) as *const u8);
        },
        167 => '__kf_sw_1: {
            return ((b"OFE_WR_DC4\0".as_ptr()) as *const u8);
        },
        168 => '__kf_sw_1: {
            return ((b"OFE_WR_AI\0".as_ptr()) as *const u8);
        },
        169 => '__kf_sw_1: {
            return ((b"OFE_WR_PDI\0".as_ptr()) as *const u8);
        },
        170 => '__kf_sw_1: {
            return ((b"OFE_WR_IDEALRAW\0".as_ptr()) as *const u8);
        },
        171 => '__kf_sw_1: {
            return ((b"OFE_WR_STATS\0".as_ptr()) as *const u8);
        },
        256 => '__kf_sw_1: {
            return ((b"DATA_ALL\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"CPAS_PATH_INVALID\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 199
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_axi_util_trans_type_to_string(mut transac_type: u32) -> *const u8 {
    match ((transac_type) as i128) {
        0 => '__kf_sw_1: {
            return ((b"TRANSAC_READ\0".as_ptr()) as *const u8);
        },
        1 => '__kf_sw_1: {
            return ((b"TRANSAC_WRITE\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"TRANSAC_INVALID\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 213
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_axi_util_drv_vote_lvl_to_string(mut vote_lvl: u32) -> *const u8 {
    match ((vote_lvl) as i128) {
        2 => '__kf_sw_1: {
            return ((b"VOTE_LVL_LOW\0".as_ptr()) as *const u8);
        },
        1 => '__kf_sw_1: {
            return ((b"VOTE_LVL_HIGH\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"VOTE_LVL_INVALID\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 227
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_util_vote_type_to_string(mut vote_type: u32) -> *const u8 {
    match ((vote_type) as i128) {
        0 => '__kf_sw_1: {
            return ((b"VOTE_TYPE_HLOS\0".as_ptr()) as *const u8);
        },
        1 => '__kf_sw_1: {
            return ((b"VOTE_TYPE_DRV\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"VOTE_TYPE_INVALID\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 240
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_query_drv_enable(mut is_ddr_drv_enabled: *mut bool, mut is_clk_drv_enabled: *mut bool) -> i32 {
    let mut cpas_hw: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut soc_private: *mut cam_cpas_private_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_private_soc);
    if (!(((!(g_cpas_intf).is_null()) && (((((*(g_cpas_intf)).probe_done) as i32)) != 0)))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_query_drv_enable\0".as_ptr()) as *const u8), (246 as i32), ((b"cpas intf not initialized\0".as_ptr()) as *const u8));
 };
        return ((19 as i32)).wrapping_neg();
    }
    if (((!(!(is_ddr_drv_enabled).is_null()))) && ((!(!(is_clk_drv_enabled).is_null())))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_query_drv_enable\0".as_ptr()) as *const u8), (252 as i32), ((b"invalid input ddr: %pK clk: %pK\0".as_ptr()) as *const u8), is_ddr_drv_enabled, is_clk_drv_enabled);
 };
        return ((22 as i32)).wrapping_neg();
    }
    cpas_hw = (((*((*(g_cpas_intf)).hw_intf)).hw_priv) as *mut cam_hw_info);
    soc_private = ((((*(cpas_hw)).soc_info).soc_private) as *mut cam_cpas_private_soc);
    if !(is_ddr_drv_enabled).is_null() {
        (*(is_ddr_drv_enabled)) = (*(soc_private)).enable_cam_ddr_drv;
    }
    if !(is_clk_drv_enabled).is_null() {
        (*(is_clk_drv_enabled)) = (*(soc_private)).enable_cam_clk_drv;
    }
    return (0 as i32);
}

// source line 269
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_csid_process_resume(mut csid_idx: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    if (!(((!(g_cpas_intf).is_null()) && (((((*(g_cpas_intf)).probe_done) as i32)) != 0)))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_csid_process_resume\0".as_ptr()) as *const u8), (274 as i32), ((b"cpas intf not initialized\0".as_ptr()) as *const u8));
 };
        return ((19 as i32)).wrapping_neg();
    }
    if (((*((*(g_cpas_intf)).hw_intf)).hw_ops).process_cmd).is_some() {
        rc = ((((*((*(g_cpas_intf)).hw_intf)).hw_ops).process_cmd).unwrap_unchecked())((*((*(g_cpas_intf)).hw_intf)).hw_priv, (((18 as i32)) as u32), (((((&raw mut (csid_idx))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_csid_process_resume\0".as_ptr()) as *const u8), (284 as i32), ((b"Failed in process_cmd, rc=%d\0".as_ptr()) as *const u8), rc);
 };
        }
    } else {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_csid_process_resume\0".as_ptr()) as *const u8), (286 as i32), ((b"Invalid process_cmd ops\0".as_ptr()) as *const u8));
 };
        rc = ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 295
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_csid_input_core_info_update(mut csid_idx: i32, mut sfe_idx: i32, mut set_port: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    if (!(((!(g_cpas_intf).is_null()) && (((((*(g_cpas_intf)).probe_done) as i32)) != 0)))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_csid_input_core_info_update\0".as_ptr()) as *const u8), (300 as i32), ((b"cpas intf not initialized\0".as_ptr()) as *const u8));
 };
        return ((19 as i32)).wrapping_neg();
    }
    if (((*((*(g_cpas_intf)).hw_intf)).hw_ops).process_cmd).is_some() {
        let mut core_info_update: cam_cpas_hw_cmd_csid_input_core_info_update = core::mem::zeroed::<cam_cpas_hw_cmd_csid_input_core_info_update>();
        (core_info_update).csid_idx = csid_idx;
        (core_info_update).sfe_idx = sfe_idx;
        (core_info_update).set_port = set_port;
        rc = ((((*((*(g_cpas_intf)).hw_intf)).hw_ops).process_cmd).unwrap_unchecked())((*((*(g_cpas_intf)).hw_intf)).hw_priv, (((17 as i32)) as u32), (((((&raw mut (core_info_update))) as *mut cam_cpas_hw_cmd_csid_input_core_info_update)) as *mut core::ffi::c_void), (((12u64)) as u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_csid_input_core_info_update\0".as_ptr()) as *const u8), (315 as i32), ((b"Failed in process_cmd, rc=%d\0".as_ptr()) as *const u8), rc);
 };
        }
    } else {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_csid_input_core_info_update\0".as_ptr()) as *const u8), (317 as i32), ((b"Invalid process_cmd ops\0".as_ptr()) as *const u8));
 };
        rc = ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 325
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_dump_camnoc_buff_fill_info(mut client_handle: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    if (!(((!(g_cpas_intf).is_null()) && (((((*(g_cpas_intf)).probe_done) as i32)) != 0)))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_dump_camnoc_buff_fill_info\0".as_ptr()) as *const u8), (330 as i32), ((b"cpas intf not initialized\0".as_ptr()) as *const u8));
 };
        return ((19 as i32)).wrapping_neg();
    }
    if (((*((*(g_cpas_intf)).hw_intf)).hw_ops).process_cmd).is_some() {
        rc = ((((*((*(g_cpas_intf)).hw_intf)).hw_ops).process_cmd).unwrap_unchecked())((*((*(g_cpas_intf)).hw_intf)).hw_priv, (((16 as i32)) as u32), (((((&raw mut (client_handle))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_dump_camnoc_buff_fill_info\0".as_ptr()) as *const u8), (340 as i32), ((b"Failed in process_cmd, rc=%d\0".as_ptr()) as *const u8), rc);
 };
        }
    } else {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_dump_camnoc_buff_fill_info\0".as_ptr()) as *const u8), (342 as i32), ((b"Invalid process_cmd ops\0".as_ptr()) as *const u8));
 };
        rc = ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 350
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_is_part_supported(mut flag: u32, mut hw_map: u32, mut part_info: u32) -> bool {
    let mut i: i32 = 0 as i32;
    let mut cpas_hw: *mut cam_hw_info = (((*((*(g_cpas_intf)).hw_intf)).hw_priv) as *mut cam_hw_info);
    let mut cpas_core: *mut cam_cpas = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas);
    let mut cam_subpart_info: *mut cam_cpas_subpart_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_subpart_info);
    mutex_lock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
    cpas_core = (((*(cpas_hw)).core_info) as *mut cam_cpas);
    cam_subpart_info = (*(cpas_core)).cam_subpart_info;
    if (!(!(cam_subpart_info).is_null())) {
        { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_is_part_supported\0".as_ptr()) as *const u8), (362 as i32), ((b"Invalid address of cam_subpart_info\0".as_ptr()) as *const u8));
 };
}
 };
        mutex_unlock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
        return ((1 as i32)) != 0;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(cam_subpart_info)).num_bits))) { break '__kf_loop_1; }
            if (((((*((((((((&raw mut (*(cam_subpart_info)).hw_bitmap_mask)) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) == (flag))) && ((((*((((((((&raw mut (*(cam_subpart_info)).hw_bitmap_mask)) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) == (hw_map)))) {
                { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_is_part_supported\0".as_ptr()) as *const u8), (371 as i32), ((b"flag: %u hw_map: %u part_info:0x%x\0".as_ptr()) as *const u8), flag, hw_map, part_info);
 };
}
 };
                mutex_unlock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
                return ((((((part_info) as u64)) & ((((1 as u64)) << ((i) as u32))))) == ((0 as u64)));
            }
        }
    }
    mutex_unlock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
    return ((1 as i32)) != 0;
}

// source line 381
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_is_feature_supported(mut flag: u32, mut hw_map: u32, mut fuse_val: *mut u32) -> bool {
    let mut cpas_hw: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut soc_private: *mut cam_cpas_private_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_private_soc);
    let mut supported: bool = false;
    let mut i: i32 = 0 as i32;
    '__lbl_end: {
        cpas_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
        soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_private_soc);
        supported = ((1 as i32)) != 0;
        if (!(((!(g_cpas_intf).is_null()) && (((((*(g_cpas_intf)).probe_done) as i32)) != 0)))) {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_is_feature_supported\0".as_ptr()) as *const u8), (390 as i32), ((b"cpas intf not initialized\0".as_ptr()) as *const u8));
 };
            return ((0 as i32)) != 0;
        }
        cpas_hw = (((*((*(g_cpas_intf)).hw_intf)).hw_priv) as *mut cam_hw_info);
        soc_private = ((((*(cpas_hw)).soc_info).soc_private) as *mut cam_cpas_private_soc);
        if ((flag) >= ((((12 as i32)) as u32))) {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_is_feature_supported\0".as_ptr()) as *const u8), (399 as i32), ((b"Unknown feature flag %x\0".as_ptr()) as *const u8), flag);
 };
            return ((0 as i32)) != 0;
        }
        supported = cam_cpas_is_part_supported(flag, hw_map, (*(soc_private)).part_info);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(soc_private)).num_feature_info))) { break '__kf_loop_1; }
                if ((((*((((&raw mut (*(soc_private)).feature_info)) as *mut cam_cpas_feature_info)).wrapping_offset((i) as isize))).feature) == (flag)) {
                    break '__kf_loop_1;
                }
            }
        }
        if ((((i) as u32)) == ((*(soc_private)).num_feature_info)) {
            break '__lbl_end;
        }
        if ((((((*((((&raw mut (*(soc_private)).feature_info)) as *mut cam_cpas_feature_info)).wrapping_offset((i) as isize))).r#type) == ((0 as u32)))) || (((((*((((&raw mut (*(soc_private)).feature_info)) as *mut cam_cpas_feature_info)).wrapping_offset((i) as isize))).r#type) == ((((1 as i32)) as u32))))) {
            if ((((((*((((&raw mut (*(soc_private)).feature_info)) as *mut cam_cpas_feature_info)).wrapping_offset((i) as isize))).hw_map) & (hw_map))) == (hw_map)) {
                if (!((((((supported) as i32)) != 0) && ((((((*((((&raw mut (*(soc_private)).feature_info)) as *mut cam_cpas_feature_info)).wrapping_offset((i) as isize))).enable) as i32)) != 0)))) {
                    supported = ((0 as i32)) != 0;
                }
            }
        } else {
            if (!(!(fuse_val).is_null())) {
                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_is_feature_supported\0".as_ptr()) as *const u8), (422 as i32), ((b"Invalid arg fuse_val\0".as_ptr()) as *const u8));
 };
            } else {
                (*(fuse_val)) = ((*((((&raw mut (*(soc_private)).feature_info)) as *mut cam_cpas_feature_info)).wrapping_offset((i) as isize))).value;
            }
        }
    } // label: end
    return supported;
    false
}

// source line 433
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_get_cpas_hw_version(mut hw_version: *mut u32) -> i32 {
    let mut cpas_hw: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    if (!(((!(g_cpas_intf).is_null()) && (((((*(g_cpas_intf)).probe_done) as i32)) != 0)))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_get_cpas_hw_version\0".as_ptr()) as *const u8), (438 as i32), ((b"cpas intf not initialized\0".as_ptr()) as *const u8));
 };
        return ((19 as i32)).wrapping_neg();
    }
    if (!(!(hw_version).is_null())) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_get_cpas_hw_version\0".as_ptr()) as *const u8), (443 as i32), ((b"invalid input %pK\0".as_ptr()) as *const u8), hw_version);
 };
        return ((22 as i32)).wrapping_neg();
    }
    cpas_hw = (((*((*(g_cpas_intf)).hw_intf)).hw_priv) as *mut cam_hw_info);
    (*(hw_version)) = ((*(cpas_hw)).soc_info).hw_version;
    if (((*(hw_version))) == ((0 as u32))) {
        { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_get_cpas_hw_version\0".as_ptr()) as *const u8), (453 as i32), ((b"Didn't find a valid HW Version %d\0".as_ptr()) as *const u8), (*(hw_version)));
 };
}
 };
    }
    return (0 as i32);
}

// source line 459
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_get_hw_info(mut camera_family: *mut u32, mut camera_version: *mut cam_hw_version, mut cpas_version: *mut cam_hw_version, mut cam_caps: *mut *mut u32, mut num_cap_mask: *mut u32, mut cam_fuse_info: *mut cam_cpas_fuse_info, mut domain_id_info: *mut cam_cpas_domain_id_caps) -> i32 {
    let mut cpas_hw: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut soc_private: *mut cam_cpas_private_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_private_soc);
    let mut cpas_domain_id: cam_cpas_domain_id_info = core::mem::zeroed::<cam_cpas_domain_id_info>();
    let mut i: i32 = 0 as i32;
    if (!(((!(g_cpas_intf).is_null()) && (((((*(g_cpas_intf)).probe_done) as i32)) != 0)))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_get_hw_info\0".as_ptr()) as *const u8), (472 as i32), ((b"cpas intf not initialized\0".as_ptr()) as *const u8));
 };
        return ((19 as i32)).wrapping_neg();
    }
    if (((((((((!(!(camera_family).is_null()))) || ((!(!(camera_version).is_null()))))) || ((!(!(cpas_version).is_null()))))) || ((!(!(cam_caps).is_null()))))) || ((!(!(num_cap_mask).is_null())))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_get_hw_info\0".as_ptr()) as *const u8), (478 as i32), ((b"invalid input %pK %pK %pK %pK %pK\0".as_ptr()) as *const u8), camera_family, camera_version, cpas_version, cam_caps, num_cap_mask);
 };
        return ((22 as i32)).wrapping_neg();
    }
    cpas_hw = (((*((*(g_cpas_intf)).hw_intf)).hw_priv) as *mut cam_hw_info);
    soc_private = ((((*(cpas_hw)).soc_info).soc_private) as *mut cam_cpas_private_soc);
    (*(camera_family)) = ((*(g_cpas_intf)).hw_caps).camera_family;
    (*(camera_version)) = ((*(g_cpas_intf)).hw_caps).camera_version;
    (*(cpas_version)) = ((*(g_cpas_intf)).hw_caps).cpas_version;
    (*(cam_caps)) = (((&raw mut ((*(g_cpas_intf)).hw_caps).camera_capability)) as *mut u32);
    (*(num_cap_mask)) = ((*(g_cpas_intf)).hw_caps).num_capability_reg;
    if !(cam_fuse_info).is_null() {
        (*(cam_fuse_info)) = ((*(g_cpas_intf)).hw_caps).fuse_info;
    }
    if !(domain_id_info).is_null() {
        cpas_domain_id = (*(soc_private)).domain_id_info;
        if (!(((*(soc_private)).domain_id_info).domain_id_supported)) {
            (*(domain_id_info)).num_mapping = (0 as u32);
            (*(domain_id_info)).is_supported = (0 as u32);
        } else {
            (*(domain_id_info)).is_supported = (((1 as i32)) as u32);
            (*(domain_id_info)).num_mapping = ((*(soc_private)).domain_id_info).num_domain_ids;
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(domain_id_info)).num_mapping))) { break '__kf_loop_1; }
                    ((*((((&raw mut (*(domain_id_info)).entries)) as *mut cam_cpas_domain_id_pairing)).wrapping_offset((i) as isize))).domain_type = ((*((cpas_domain_id).domain_id_entries).wrapping_offset((i) as isize))).domain_type;
                    ((*((((&raw mut (*(domain_id_info)).entries)) as *mut cam_cpas_domain_id_pairing)).wrapping_offset((i) as isize))).mapping_id = ((*((cpas_domain_id).domain_id_entries).wrapping_offset((i) as isize))).mapping_id;
                }
            }
        }
    }
    { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_get_hw_info\0".as_ptr()) as *const u8), (517 as i32), ((b"Family %d, version %d.%d cam_caps %d, domain_id: %s\0".as_ptr()) as *const u8), (*(camera_family)), (*(camera_version)).major, (*(camera_version)).minor, (*(cam_caps)), (if (((((*(soc_private)).domain_id_info).domain_id_supported) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }));
 };
}
 };
    return (0 as i32);
}

// source line 523
#[inline(always)]
unsafe extern "C" fn __cam_cpas_get_internal_reg_base(mut reg_base: u32) -> u32 {
    match ((reg_base) as i128) {
        0 => '__kf_sw_1: {
            return (0 as u32);
        },
        _ => '__kf_sw_1: {
            return (((8 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 534
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_set_addr_trans(mut client_handle: u32, mut addr_trans_data: *mut cam_cpas_addr_trans_data) -> i32 {
    let mut rc: i32 = 0 as i32;
    if (!(((!(g_cpas_intf).is_null()) && (((((*(g_cpas_intf)).probe_done) as i32)) != 0)))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_set_addr_trans\0".as_ptr()) as *const u8), (540 as i32), ((b"cpas intf not initialized\0".as_ptr()) as *const u8));
 };
        return ((19 as i32)).wrapping_neg();
    }
    if (!(!(addr_trans_data).is_null())) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_set_addr_trans\0".as_ptr()) as *const u8), (545 as i32), ((b"Invalid addr_trans_data\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*((*(g_cpas_intf)).hw_intf)).hw_ops).process_cmd).is_some() {
        let mut cmd_add_trans: cam_cpas_hw_addr_trans_data = core::mem::zeroed::<cam_cpas_hw_addr_trans_data>();
        (cmd_add_trans).client_handle = client_handle;
        (cmd_add_trans).addr_trans_data = addr_trans_data;
        rc = ((((*((*(g_cpas_intf)).hw_intf)).hw_ops).process_cmd).unwrap_unchecked())((*((*(g_cpas_intf)).hw_intf)).hw_priv, (((2 as i32)) as u32), (((((&raw mut (cmd_add_trans))) as *mut cam_cpas_hw_addr_trans_data)) as *mut core::ffi::c_void), (((16u64)) as u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_set_addr_trans\0".as_ptr()) as *const u8), (560 as i32), ((b"Failed in process_cmd, rc=%d\0".as_ptr()) as *const u8), rc);
 };
        }
    } else {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_set_addr_trans\0".as_ptr()) as *const u8), (562 as i32), ((b"Invalid process_cmd ops\0".as_ptr()) as *const u8));
 };
        rc = ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 570
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_reg_write(mut client_handle: u32, mut reg_base: u32, mut offset: u32, mut mb: bool, mut value: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    if (!(((!(g_cpas_intf).is_null()) && (((((*(g_cpas_intf)).probe_done) as i32)) != 0)))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_reg_write\0".as_ptr()) as *const u8), (576 as i32), ((b"cpas intf not initialized\0".as_ptr()) as *const u8));
 };
        return ((19 as i32)).wrapping_neg();
    }
    if (((*((*(g_cpas_intf)).hw_intf)).hw_ops).process_cmd).is_some() {
        let mut cmd_reg_write: cam_cpas_hw_cmd_reg_read_write = core::mem::zeroed::<cam_cpas_hw_cmd_reg_read_write>();
        let mut internal_reg_base: u32 = __cam_cpas_get_internal_reg_base(reg_base);
        if ((internal_reg_base) >= ((((8 as i32)) as u32))) {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_reg_write\0".as_ptr()) as *const u8), (587 as i32), ((b"Invalid reg base: %d for write ops client: %u\0".as_ptr()) as *const u8), reg_base, client_handle);
 };
            return ((22 as i32)).wrapping_neg();
        }
        (cmd_reg_write).client_handle = client_handle;
        (cmd_reg_write).reg_base = internal_reg_base;
        (cmd_reg_write).offset = offset;
        (cmd_reg_write).value = value;
        (cmd_reg_write).mb = mb;
        rc = ((((*((*(g_cpas_intf)).hw_intf)).hw_ops).process_cmd).unwrap_unchecked())((*((*(g_cpas_intf)).hw_intf)).hw_priv, (((3 as i32)) as u32), (((((&raw mut (cmd_reg_write))) as *mut cam_cpas_hw_cmd_reg_read_write)) as *mut core::ffi::c_void), (((20u64)) as u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_reg_write\0".as_ptr()) as *const u8), (602 as i32), ((b"Failed in process_cmd, rc=%d\0".as_ptr()) as *const u8), rc);
 };
        }
    } else {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_reg_write\0".as_ptr()) as *const u8), (604 as i32), ((b"Invalid process_cmd ops\0".as_ptr()) as *const u8));
 };
        rc = ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 612
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_reg_read(mut client_handle: u32, mut reg_base: u32, mut offset: u32, mut mb: bool, mut value: *mut u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    if (!(((!(g_cpas_intf).is_null()) && (((((*(g_cpas_intf)).probe_done) as i32)) != 0)))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_reg_read\0".as_ptr()) as *const u8), (618 as i32), ((b"cpas intf not initialized\0".as_ptr()) as *const u8));
 };
        return ((19 as i32)).wrapping_neg();
    }
    if (!(!(value).is_null())) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_reg_read\0".as_ptr()) as *const u8), (623 as i32), ((b"Invalid arg value\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*((*(g_cpas_intf)).hw_intf)).hw_ops).process_cmd).is_some() {
        let mut cmd_reg_read: cam_cpas_hw_cmd_reg_read_write = core::mem::zeroed::<cam_cpas_hw_cmd_reg_read_write>();
        let mut internal_reg_base: u32 = __cam_cpas_get_internal_reg_base(reg_base);
        if ((internal_reg_base) >= ((((8 as i32)) as u32))) {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_reg_read\0".as_ptr()) as *const u8), (634 as i32), ((b"Invalid reg base: %d for read ops client: %u\0".as_ptr()) as *const u8), reg_base, client_handle);
 };
            return ((22 as i32)).wrapping_neg();
        }
        (cmd_reg_read).client_handle = client_handle;
        (cmd_reg_read).reg_base = internal_reg_base;
        (cmd_reg_read).offset = offset;
        (cmd_reg_read).mb = mb;
        (cmd_reg_read).value = (0 as u32);
        rc = ((((*((*(g_cpas_intf)).hw_intf)).hw_ops).process_cmd).unwrap_unchecked())((*((*(g_cpas_intf)).hw_intf)).hw_priv, (((4 as i32)) as u32), (((((&raw mut (cmd_reg_read))) as *mut cam_cpas_hw_cmd_reg_read_write)) as *mut core::ffi::c_void), (((20u64)) as u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_reg_read\0".as_ptr()) as *const u8), (649 as i32), ((b"Failed in process_cmd, rc=%d\0".as_ptr()) as *const u8), rc);
 };
            return rc;
        }
        (*(value)) = (cmd_reg_read).value;
    } else {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_reg_read\0".as_ptr()) as *const u8), (655 as i32), ((b"Invalid process_cmd ops\0".as_ptr()) as *const u8));
 };
        rc = ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 663
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_update_axi_floor_lvl(mut client_handle: u32, mut axi_floor_lvl: i32) -> i32 {
    let mut rc: i32 = 0 as i32;
    if (!(((!(g_cpas_intf).is_null()) && (((((*(g_cpas_intf)).probe_done) as i32)) != 0)))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_update_axi_floor_lvl\0".as_ptr()) as *const u8), (669 as i32), ((b"cpas intf not initialized\0".as_ptr()) as *const u8));
 };
        return ((19 as i32)).wrapping_neg();
    }
    if (((*((*(g_cpas_intf)).hw_intf)).hw_ops).process_cmd).is_some() {
        let mut floor_lvl_info: cam_cpas_hw_axi_floor_lvl = core::mem::zeroed::<cam_cpas_hw_axi_floor_lvl>();
        (floor_lvl_info).client_handle = client_handle;
        (floor_lvl_info).floor_lvl = ((axi_floor_lvl) as u32);
        rc = ((((*((*(g_cpas_intf)).hw_intf)).hw_ops).process_cmd).unwrap_unchecked())((*((*(g_cpas_intf)).hw_intf)).hw_priv, (((7 as i32)) as u32), (((((&raw mut (floor_lvl_info))) as *mut cam_cpas_hw_axi_floor_lvl)) as *mut core::ffi::c_void), (((8u64)) as u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_update_axi_floor_lvl\0".as_ptr()) as *const u8), (685 as i32), ((b"Failed in process_cmd CAM_CPAS_HW_AXI_FLOOR_LVL, rc=%d\0".as_ptr()) as *const u8), rc);
 };
        }
    } else {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_update_axi_floor_lvl\0".as_ptr()) as *const u8), (687 as i32), ((b"Invalid process_cmd ops\0".as_ptr()) as *const u8));
 };
        rc = ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 695
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_update_axi_vote(mut client_handle: u32, mut axi_vote: *mut cam_axi_vote) -> i32 {
    let mut rc: i32 = 0 as i32;
    if (!(((!(g_cpas_intf).is_null()) && (((((*(g_cpas_intf)).probe_done) as i32)) != 0)))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_update_axi_vote\0".as_ptr()) as *const u8), (701 as i32), ((b"cpas intf not initialized\0".as_ptr()) as *const u8));
 };
        return ((19 as i32)).wrapping_neg();
    }
    if (!(!(axi_vote).is_null())) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_update_axi_vote\0".as_ptr()) as *const u8), (706 as i32), ((b"NULL axi vote\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*((*(g_cpas_intf)).hw_intf)).hw_ops).process_cmd).is_some() {
        let mut cmd_axi_vote: cam_cpas_hw_cmd_axi_vote = core::mem::zeroed::<cam_cpas_hw_cmd_axi_vote>();
        (cmd_axi_vote).client_handle = client_handle;
        (cmd_axi_vote).axi_vote = axi_vote;
        rc = ((((*((*(g_cpas_intf)).hw_intf)).hw_ops).process_cmd).unwrap_unchecked())((*((*(g_cpas_intf)).hw_intf)).hw_priv, (((6 as i32)) as u32), (((((&raw mut (cmd_axi_vote))) as *mut cam_cpas_hw_cmd_axi_vote)) as *mut core::ffi::c_void), (((16u64)) as u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_update_axi_vote\0".as_ptr()) as *const u8), (721 as i32), ((b"Failed in process_cmd, rc=%d\0".as_ptr()) as *const u8), rc);
 };
        }
    } else {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_update_axi_vote\0".as_ptr()) as *const u8), (723 as i32), ((b"Invalid process_cmd ops\0".as_ptr()) as *const u8));
 };
        rc = ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 731
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_update_ahb_vote(mut client_handle: u32, mut ahb_vote: *mut cam_ahb_vote) -> i32 {
    let mut rc: i32 = 0 as i32;
    if (!(((!(g_cpas_intf).is_null()) && (((((*(g_cpas_intf)).probe_done) as i32)) != 0)))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_update_ahb_vote\0".as_ptr()) as *const u8), (737 as i32), ((b"cpas intf not initialized\0".as_ptr()) as *const u8));
 };
        return ((19 as i32)).wrapping_neg();
    }
    if (((*((*(g_cpas_intf)).hw_intf)).hw_ops).process_cmd).is_some() {
        let mut cmd_ahb_vote: cam_cpas_hw_cmd_ahb_vote = core::mem::zeroed::<cam_cpas_hw_cmd_ahb_vote>();
        (cmd_ahb_vote).client_handle = client_handle;
        (cmd_ahb_vote).ahb_vote = ahb_vote;
        rc = ((((*((*(g_cpas_intf)).hw_intf)).hw_ops).process_cmd).unwrap_unchecked())((*((*(g_cpas_intf)).hw_intf)).hw_priv, (((5 as i32)) as u32), (((((&raw mut (cmd_ahb_vote))) as *mut cam_cpas_hw_cmd_ahb_vote)) as *mut core::ffi::c_void), (((16u64)) as u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_update_ahb_vote\0".as_ptr()) as *const u8), (752 as i32), ((b"Failed in process_cmd, rc=%d\0".as_ptr()) as *const u8), rc);
 };
        }
    } else {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_update_ahb_vote\0".as_ptr()) as *const u8), (754 as i32), ((b"Invalid process_cmd ops\0".as_ptr()) as *const u8));
 };
        rc = ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 762
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_stop(mut client_handle: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    if (!(((!(g_cpas_intf).is_null()) && (((((*(g_cpas_intf)).probe_done) as i32)) != 0)))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_stop\0".as_ptr()) as *const u8), (767 as i32), ((b"cpas intf not initialized\0".as_ptr()) as *const u8));
 };
        return ((19 as i32)).wrapping_neg();
    }
    if (((*((*(g_cpas_intf)).hw_intf)).hw_ops).stop).is_some() {
        let mut cmd_hw_stop: cam_cpas_hw_cmd_stop = core::mem::zeroed::<cam_cpas_hw_cmd_stop>();
        (cmd_hw_stop).client_handle = client_handle;
        rc = ((((*((*(g_cpas_intf)).hw_intf)).hw_ops).stop).unwrap_unchecked())((*((*(g_cpas_intf)).hw_intf)).hw_priv, (((((&raw mut (cmd_hw_stop))) as *mut cam_cpas_hw_cmd_stop)) as *mut core::ffi::c_void), (((4u64)) as u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_stop\0".as_ptr()) as *const u8), (780 as i32), ((b"Failed in stop, rc=%d\0".as_ptr()) as *const u8), rc);
 };
        }
    } else {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_stop\0".as_ptr()) as *const u8), (782 as i32), ((b"Invalid stop ops\0".as_ptr()) as *const u8));
 };
        rc = ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 790
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_start(mut client_handle: u32, mut ahb_vote: *mut cam_ahb_vote, mut axi_vote: *mut cam_axi_vote) -> i32 {
    let mut rc: i32 = 0 as i32;
    if (!(((!(g_cpas_intf).is_null()) && (((((*(g_cpas_intf)).probe_done) as i32)) != 0)))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_start\0".as_ptr()) as *const u8), (796 as i32), ((b"cpas intf not initialized\0".as_ptr()) as *const u8));
 };
        return ((19 as i32)).wrapping_neg();
    }
    if (!(!(axi_vote).is_null())) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_start\0".as_ptr()) as *const u8), (801 as i32), ((b"NULL axi vote\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*((*(g_cpas_intf)).hw_intf)).hw_ops).start).is_some() {
        let mut cmd_hw_start: cam_cpas_hw_cmd_start = core::mem::zeroed::<cam_cpas_hw_cmd_start>();
        (cmd_hw_start).client_handle = client_handle;
        (cmd_hw_start).ahb_vote = ahb_vote;
        (cmd_hw_start).axi_vote = axi_vote;
        rc = ((((*((*(g_cpas_intf)).hw_intf)).hw_ops).start).unwrap_unchecked())((*((*(g_cpas_intf)).hw_intf)).hw_priv, (((((&raw mut (cmd_hw_start))) as *mut cam_cpas_hw_cmd_start)) as *mut core::ffi::c_void), (((24u64)) as u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_start\0".as_ptr()) as *const u8), (816 as i32), ((b"Failed in start, rc=%d\0".as_ptr()) as *const u8), rc);
 };
        }
    } else {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_start\0".as_ptr()) as *const u8), (818 as i32), ((b"Invalid start ops\0".as_ptr()) as *const u8));
 };
        rc = ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 826
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_log_votes(mut ddr_only: bool) {
    let mut rc: i32 = 0 as i32;
    if (!(((!(g_cpas_intf).is_null()) && (((((*(g_cpas_intf)).probe_done) as i32)) != 0)))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_log_votes\0".as_ptr()) as *const u8), (831 as i32), ((b"cpas intf not initialized\0".as_ptr()) as *const u8));
 };
        return;
    }
    if (((*((*(g_cpas_intf)).hw_intf)).hw_ops).process_cmd).is_some() {
        rc = ((((*((*(g_cpas_intf)).hw_intf)).hw_ops).process_cmd).unwrap_unchecked())((*((*(g_cpas_intf)).hw_intf)).hw_priv, (((8 as i32)) as u32), (((((&raw mut (ddr_only))) as *mut bool)) as *mut core::ffi::c_void), (((1u64)) as u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_log_votes\0".as_ptr()) as *const u8), (841 as i32), ((b"Failed in process_cmd, rc=%d\0".as_ptr()) as *const u8), rc);
 };
        }
    } else {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_log_votes\0".as_ptr()) as *const u8), (843 as i32), ((b"Invalid process_cmd ops\0".as_ptr()) as *const u8));
 };
    }
}

// source line 849
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_select_qos_settings(mut selection_mask: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(((!(g_cpas_intf).is_null()) && (((((*(g_cpas_intf)).probe_done) as i32)) != 0)))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_select_qos_settings\0".as_ptr()) as *const u8), (854 as i32), ((b"cpas intf not initialized\0".as_ptr()) as *const u8));
 };
        return ((53 as i32)).wrapping_neg();
    }
    if (((*((*(g_cpas_intf)).hw_intf)).hw_ops).process_cmd).is_some() {
        rc = ((((*((*(g_cpas_intf)).hw_intf)).hw_ops).process_cmd).unwrap_unchecked())((*((*(g_cpas_intf)).hw_intf)).hw_priv, (((9 as i32)) as u32), (((((&raw mut (selection_mask))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_select_qos_settings\0".as_ptr()) as *const u8), (864 as i32), ((b"Failed in process_cmd, rc=%d\0".as_ptr()) as *const u8), rc);
 };
        }
    } else {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_select_qos_settings\0".as_ptr()) as *const u8), (866 as i32), ((b"Invalid process_cmd ops\0".as_ptr()) as *const u8));
 };
        rc = ((53 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 874
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_enable_tpg_mux_sel(mut tpg_mux_sel: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(((!(g_cpas_intf).is_null()) && (((((*(g_cpas_intf)).probe_done) as i32)) != 0)))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_enable_tpg_mux_sel\0".as_ptr()) as *const u8), (879 as i32), ((b"cpas intf not initialized\0".as_ptr()) as *const u8));
 };
        return ((53 as i32)).wrapping_neg();
    }
    if (((*((*(g_cpas_intf)).hw_intf)).hw_ops).process_cmd).is_some() {
        rc = ((((*((*(g_cpas_intf)).hw_intf)).hw_ops).process_cmd).unwrap_unchecked())((*((*(g_cpas_intf)).hw_intf)).hw_priv, (((20 as i32)) as u32), (((((&raw mut (tpg_mux_sel))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_enable_tpg_mux_sel\0".as_ptr()) as *const u8), (889 as i32), ((b"Failed in process_cmd, rc=%d\0".as_ptr()) as *const u8), rc);
 };
        }
    } else {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_enable_tpg_mux_sel\0".as_ptr()) as *const u8), (891 as i32), ((b"Invalid process_cmd ops\0".as_ptr()) as *const u8));
 };
        rc = ((53 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 899
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_notify_event(mut identifier_string: *const u8, mut identifier_value: i32) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(((!(g_cpas_intf).is_null()) && (((((*(g_cpas_intf)).probe_done) as i32)) != 0)))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_notify_event\0".as_ptr()) as *const u8), (905 as i32), ((b"cpas intf not initialized\0".as_ptr()) as *const u8));
 };
        return ((53 as i32)).wrapping_neg();
    }
    if (((*((*(g_cpas_intf)).hw_intf)).hw_ops).process_cmd).is_some() {
        let mut event: cam_cpas_hw_cmd_notify_event = { let mut __init: cam_cpas_hw_cmd_notify_event = core::mem::zeroed();
__init.identifier_string = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init };
        (event).identifier_string = identifier_string;
        (event).identifier_value = identifier_value;
        rc = ((((*((*(g_cpas_intf)).hw_intf)).hw_ops).process_cmd).unwrap_unchecked())((*((*(g_cpas_intf)).hw_intf)).hw_priv, (((10 as i32)) as u32), (((((&raw mut (event))) as *mut cam_cpas_hw_cmd_notify_event)) as *mut core::ffi::c_void), (((16u64)) as u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_notify_event\0".as_ptr()) as *const u8), (920 as i32), ((b"Failed in process_cmd, rc=%d\0".as_ptr()) as *const u8), rc);
 };
        }
    } else {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_notify_event\0".as_ptr()) as *const u8), (922 as i32), ((b"Invalid process_cmd ops\0".as_ptr()) as *const u8));
 };
        rc = ((53 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 930
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_unregister_client(mut client_handle: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    if (!(((!(g_cpas_intf).is_null()) && (((((*(g_cpas_intf)).probe_done) as i32)) != 0)))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_unregister_client\0".as_ptr()) as *const u8), (935 as i32), ((b"cpas intf not initialized\0".as_ptr()) as *const u8));
 };
        return ((19 as i32)).wrapping_neg();
    }
    if (((*((*(g_cpas_intf)).hw_intf)).hw_ops).process_cmd).is_some() {
        rc = ((((*((*(g_cpas_intf)).hw_intf)).hw_ops).process_cmd).unwrap_unchecked())((*((*(g_cpas_intf)).hw_intf)).hw_priv, (((1 as i32)) as u32), (((((&raw mut (client_handle))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_unregister_client\0".as_ptr()) as *const u8), (945 as i32), ((b"Failed in process_cmd, rc=%d\0".as_ptr()) as *const u8), rc);
 };
        }
    } else {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_unregister_client\0".as_ptr()) as *const u8), (947 as i32), ((b"Invalid process_cmd ops\0".as_ptr()) as *const u8));
 };
        rc = ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 955
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_register_client(mut register_params: *mut cam_cpas_register_params) -> i32 {
    let mut rc: i32 = 0 as i32;
    if (!(((!(g_cpas_intf).is_null()) && (((((*(g_cpas_intf)).probe_done) as i32)) != 0)))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_register_client\0".as_ptr()) as *const u8), (961 as i32), ((b"cpas intf not initialized\0".as_ptr()) as *const u8));
 };
        return ((19 as i32)).wrapping_neg();
    }
    if (((*((*(g_cpas_intf)).hw_intf)).hw_ops).process_cmd).is_some() {
        rc = ((((*((*(g_cpas_intf)).hw_intf)).hw_ops).process_cmd).unwrap_unchecked())((*((*(g_cpas_intf)).hw_intf)).hw_priv, (0 as u32), ((register_params) as *mut core::ffi::c_void), (((168u64)) as u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_register_client\0".as_ptr()) as *const u8), (971 as i32), ((b"Failed in process_cmd, rc=%d\0".as_ptr()) as *const u8), rc);
 };
        }
    } else {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_register_client\0".as_ptr()) as *const u8), (973 as i32), ((b"Invalid process_cmd ops\0".as_ptr()) as *const u8));
 };
        rc = ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 981
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_get_scid(mut r#type: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    if (!(((!(g_cpas_intf).is_null()) && (((((*(g_cpas_intf)).probe_done) as i32)) != 0)))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_get_scid\0".as_ptr()) as *const u8), (987 as i32), ((b"cpas intf not initialized\0".as_ptr()) as *const u8));
 };
        return ((19 as i32)).wrapping_neg();
    }
    if (((*((*(g_cpas_intf)).hw_intf)).hw_ops).process_cmd).is_some() {
        rc = ((((*((*(g_cpas_intf)).hw_intf)).hw_ops).process_cmd).unwrap_unchecked())((*((*(g_cpas_intf)).hw_intf)).hw_priv, (((11 as i32)) as u32), (((((&raw mut (r#type))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
    } else {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_get_scid\0".as_ptr()) as *const u8), (997 as i32), ((b"Invalid process_cmd ops\0".as_ptr()) as *const u8));
 };
        rc = ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 1005
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_prepare_subpart_info(mut idx: u32, mut num_subpart_available: u32, mut num_subpart_functional: u32) -> i32 {
    let mut cpas_hw: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut soc_private: *mut cam_cpas_private_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_private_soc);
    if (!(((!(g_cpas_intf).is_null()) && (((((*(g_cpas_intf)).probe_done) as i32)) != 0)))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_prepare_subpart_info\0".as_ptr()) as *const u8), (1012 as i32), ((b"cpas intf not initialized\0".as_ptr()) as *const u8));
 };
        return ((19 as i32)).wrapping_neg();
    }
    cpas_hw = (((*((*(g_cpas_intf)).hw_intf)).hw_priv) as *mut cam_hw_info);
    mutex_lock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
    soc_private = ((((*(cpas_hw)).soc_info).soc_private) as *mut cam_cpas_private_soc);
    if (!(!(soc_private).is_null())) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_prepare_subpart_info\0".as_ptr()) as *const u8), (1021 as i32), ((b"Invalid soc_private: 0x%x\0".as_ptr()) as *const u8), soc_private);
 };
        mutex_unlock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
        return ((22 as i32)).wrapping_neg();
    }
    match ((idx) as i128) {
        0 => '__kf_sw_1: {
            (*((((&raw mut ((*(soc_private)).sysfs_info).num_ifes)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = num_subpart_available;
            (*((((&raw mut ((*(soc_private)).sysfs_info).num_ifes)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = num_subpart_functional;
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (*((((&raw mut ((*(soc_private)).sysfs_info).num_ife_lites)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = num_subpart_available;
            (*((((&raw mut ((*(soc_private)).sysfs_info).num_ife_lites)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = num_subpart_functional;
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            (*((((&raw mut ((*(soc_private)).sysfs_info).num_sfes)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = num_subpart_available;
            (*((((&raw mut ((*(soc_private)).sysfs_info).num_sfes)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = num_subpart_functional;
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            (*((((&raw mut ((*(soc_private)).sysfs_info).num_custom)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = num_subpart_available;
            (*((((&raw mut ((*(soc_private)).sysfs_info).num_custom)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = num_subpart_functional;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_prepare_subpart_info\0".as_ptr()) as *const u8), (1052 as i32), ((b"Invalid camera subpart index : %d\0".as_ptr()) as *const u8), idx);
 };
            mutex_unlock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
            return ((22 as i32)).wrapping_neg();
        },
    }
    mutex_unlock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
    return (0 as i32);
}

// source line 1062
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_activate_llcc(mut r#type: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    if (!(((!(g_cpas_intf).is_null()) && (((((*(g_cpas_intf)).probe_done) as i32)) != 0)))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_activate_llcc\0".as_ptr()) as *const u8), (1067 as i32), ((b"cpas intf not initialized\0".as_ptr()) as *const u8));
 };
        return ((19 as i32)).wrapping_neg();
    }
    if (((*((*(g_cpas_intf)).hw_intf)).hw_ops).process_cmd).is_some() {
        rc = ((((*((*(g_cpas_intf)).hw_intf)).hw_ops).process_cmd).unwrap_unchecked())((*((*(g_cpas_intf)).hw_intf)).hw_priv, (((12 as i32)) as u32), (((((&raw mut (r#type))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_activate_llcc\0".as_ptr()) as *const u8), (1077 as i32), ((b"Failed in process_cmd, rc=%d\0".as_ptr()) as *const u8), rc);
 };
        }
    } else {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_activate_llcc\0".as_ptr()) as *const u8), (1079 as i32), ((b"Invalid process_cmd ops\0".as_ptr()) as *const u8));
 };
        rc = ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 1087
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_deactivate_llcc(mut r#type: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    if (!(((!(g_cpas_intf).is_null()) && (((((*(g_cpas_intf)).probe_done) as i32)) != 0)))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_deactivate_llcc\0".as_ptr()) as *const u8), (1092 as i32), ((b"cpas intf not initialized\0".as_ptr()) as *const u8));
 };
        return ((19 as i32)).wrapping_neg();
    }
    if (((*((*(g_cpas_intf)).hw_intf)).hw_ops).process_cmd).is_some() {
        rc = ((((*((*(g_cpas_intf)).hw_intf)).hw_ops).process_cmd).unwrap_unchecked())((*((*(g_cpas_intf)).hw_intf)).hw_priv, (((13 as i32)) as u32), (((((&raw mut (r#type))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_deactivate_llcc\0".as_ptr()) as *const u8), (1102 as i32), ((b"Failed in process_cmd, rc=%d\0".as_ptr()) as *const u8), rc);
 };
        }
    } else {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_deactivate_llcc\0".as_ptr()) as *const u8), (1104 as i32), ((b"Invalid process_cmd ops\0".as_ptr()) as *const u8));
 };
        rc = ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 1112
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_configure_staling_llcc(mut r#type: u32, mut mode_param: u32, mut operation_type: u32, mut staling_distance: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut sys_cache_info: cam_sys_cache_local_info = core::mem::zeroed::<cam_sys_cache_local_info>();
    if (!(((!(g_cpas_intf).is_null()) && (((((*(g_cpas_intf)).probe_done) as i32)) != 0)))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_configure_staling_llcc\0".as_ptr()) as *const u8), (1121 as i32), ((b"cpas intf not initialized\0".as_ptr()) as *const u8));
 };
        return ((19 as i32)).wrapping_neg();
    }
    if (!(cam_cpas_is_notif_staling_supported())) {
        return ((95 as i32)).wrapping_neg();
    }
    (sys_cache_info).mode = mode_param;
    (sys_cache_info).op_type = operation_type;
    (sys_cache_info).staling_distance = staling_distance;
    (sys_cache_info).r#type = r#type;
    if (((*((*(g_cpas_intf)).hw_intf)).hw_ops).process_cmd).is_some() {
        rc = ((((*((*(g_cpas_intf)).hw_intf)).hw_ops).process_cmd).unwrap_unchecked())((*((*(g_cpas_intf)).hw_intf)).hw_priv, (((14 as i32)) as u32), (((((&raw mut (sys_cache_info))) as *mut cam_sys_cache_local_info)) as *mut core::ffi::c_void), (((16u64)) as u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_configure_staling_llcc\0".as_ptr()) as *const u8), (1139 as i32), ((b"Failed in process_cmd, rc=%d\0".as_ptr()) as *const u8), rc);
 };
        }
    } else {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_configure_staling_llcc\0".as_ptr()) as *const u8), (1141 as i32), ((b"Invalid process_cmd ops\0".as_ptr()) as *const u8));
 };
        rc = ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 1149
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_notif_increment_staling_counter(mut r#type: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    if (!(((!(g_cpas_intf).is_null()) && (((((*(g_cpas_intf)).probe_done) as i32)) != 0)))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_notif_increment_staling_counter\0".as_ptr()) as *const u8), (1155 as i32), ((b"cpas intf not initialized\0".as_ptr()) as *const u8));
 };
        return ((19 as i32)).wrapping_neg();
    }
    if (!(cam_cpas_is_notif_staling_supported())) {
        return ((95 as i32)).wrapping_neg();
    }
    if (((*((*(g_cpas_intf)).hw_intf)).hw_ops).process_cmd).is_some() {
        rc = ((((*((*(g_cpas_intf)).hw_intf)).hw_ops).process_cmd).unwrap_unchecked())((*((*(g_cpas_intf)).hw_intf)).hw_priv, (((15 as i32)) as u32), (((((&raw mut (r#type))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_notif_increment_staling_counter\0".as_ptr()) as *const u8), (1167 as i32), ((b"Failed in process_cmd, rc=%d\0".as_ptr()) as *const u8), rc);
 };
        }
    } else {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_notif_increment_staling_counter\0".as_ptr()) as *const u8), (1169 as i32), ((b"Invalid process_cmd ops\0".as_ptr()) as *const u8));
 };
        rc = ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 1177
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_is_notif_staling_supported() -> bool {
    return ((1 as i32)) != 0;
}

// source line 1187
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_is_fw_based_sys_caching_supported() -> bool {
    let mut cpas_hw: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut soc_private: *mut cam_cpas_private_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_private_soc);
    let mut i: i32 = 0 as i32;
    let mut supported: bool = ((0 as i32)) != 0;
    if (!(((!(g_cpas_intf).is_null()) && (((((*(g_cpas_intf)).probe_done) as i32)) != 0)))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_is_fw_based_sys_caching_supported\0".as_ptr()) as *const u8), (1195 as i32), ((b"cpas intf not initialized\0".as_ptr()) as *const u8));
 };
        return ((0 as i32)) != 0;
    }
    cpas_hw = (((*((*(g_cpas_intf)).hw_intf)).hw_priv) as *mut cam_hw_info);
    soc_private = ((((*(cpas_hw)).soc_info).soc_private) as *mut cam_cpas_private_soc);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(soc_private)).num_caches))) { break '__kf_loop_1; }
            match ((((*((*(soc_private)).llcc_info).wrapping_offset((i) as isize))).r#type) as i128) {
                6 | 7 | 8 | 9 | 10 => '__kf_sw_2: {
                    supported = ((1 as i32)) != 0;
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    supported = ((0 as i32)) != 0;
                    break '__kf_sw_2;
                },
            }
        }
    }
    return supported;
}

// source line 1222
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_query_domain_id_security_support() -> bool {
    let mut cpas_hw: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut soc_private: *mut cam_cpas_private_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_private_soc);
    if (!(((!(g_cpas_intf).is_null()) && (((((*(g_cpas_intf)).probe_done) as i32)) != 0)))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_query_domain_id_security_support\0".as_ptr()) as *const u8), (1228 as i32), ((b"cpas intf not initialized\0".as_ptr()) as *const u8));
 };
        return ((0 as i32)) != 0;
    }
    cpas_hw = (((*((*(g_cpas_intf)).hw_intf)).hw_priv) as *mut cam_hw_info);
    soc_private = ((((*(cpas_hw)).soc_info).soc_private) as *mut cam_cpas_private_soc);
    return ((*(soc_private)).domain_id_info).domain_id_supported;
}

// source line 1240
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_enable_clks_for_domain_id(mut enable: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(((!(g_cpas_intf).is_null()) && (((((*(g_cpas_intf)).probe_done) as i32)) != 0)))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_enable_clks_for_domain_id\0".as_ptr()) as *const u8), (1245 as i32), ((b"cpas intf not initialized\0".as_ptr()) as *const u8));
 };
        return ((19 as i32)).wrapping_neg();
    }
    if (((*((*(g_cpas_intf)).hw_intf)).hw_ops).process_cmd).is_some() {
        rc = ((((*((*(g_cpas_intf)).hw_intf)).hw_ops).process_cmd).unwrap_unchecked())((*((*(g_cpas_intf)).hw_intf)).hw_priv, (((19 as i32)) as u32), (((((&raw mut (enable))) as *mut bool)) as *mut core::ffi::c_void), (((1u64)) as u32));
    }
    return rc;
}

// source line 1260
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_dump_state_monitor_info(mut info: *mut cam_req_mgr_dump_info) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(((!(g_cpas_intf).is_null()) && (((((*(g_cpas_intf)).probe_done) as i32)) != 0)))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_dump_state_monitor_info\0".as_ptr()) as *const u8), (1265 as i32), ((b"cpas intf not initialized\0".as_ptr()) as *const u8));
 };
        return ((19 as i32)).wrapping_neg();
    }
    if (((*((*(g_cpas_intf)).hw_intf)).hw_ops).process_cmd).is_some() {
        rc = ((((*((*(g_cpas_intf)).hw_intf)).hw_ops).process_cmd).unwrap_unchecked())((*((*(g_cpas_intf)).hw_intf)).hw_priv, (((21 as i32)) as u32), ((info) as *mut core::ffi::c_void), (((32u64)) as u32));
    }
    return rc;
}

// source line 1281
unsafe extern "C" fn cam_cpas_handle_fd_port_config(mut is_secure: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut client_env: Object = core::mem::zeroed::<Object>();
    let mut sc_object: Object = core::mem::zeroed::<Object>();
    let mut cpas_hw: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut cpas_core: *mut cam_cpas = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas);
    '__lbl_release_mutex: {
        '__lbl_remove_default_vote: {
            '__lbl_disable_resources: {
                '__lbl_client_release: {
                    '__lbl_obj_release: {
                        rc = (0 as i32);
                        cpas_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
                        if (!(((!(g_cpas_intf).is_null()) && (((((*(g_cpas_intf)).probe_done) as i32)) != 0)))) {
                            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_handle_fd_port_config\0".as_ptr()) as *const u8), (1289 as i32), ((b"cpas intf not initialized\0".as_ptr()) as *const u8));
 };
                            return ((22 as i32)).wrapping_neg();
                        }
                        cpas_hw = (((*((*(g_cpas_intf)).hw_intf)).hw_priv) as *mut cam_hw_info);
                        if !(cpas_hw).is_null() {
                            cpas_core = (((*(cpas_hw)).core_info) as *mut cam_cpas);
                            mutex_lock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
                            if (((*(cpas_core)).streamon_clients) > ((0 as u32))) {
                                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_handle_fd_port_config\0".as_ptr()) as *const u8), (1299 as i32), ((b"FD port config can not be updated during the session\0".as_ptr()) as *const u8));
 };
                                mutex_unlock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
                                return ((22 as i32)).wrapping_neg();
                            }
                        } else {
                            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_handle_fd_port_config\0".as_ptr()) as *const u8), (1304 as i32), ((b"cpas_hw handle not initialized\0".as_ptr()) as *const u8));
 };
                            return ((22 as i32)).wrapping_neg();
                        }
                        rc = cam_cpas_util_vote_default_ahb_axi(cpas_hw, (1 as i32));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_handle_fd_port_config\0".as_ptr()) as *const u8), (1312 as i32), ((b"failed to vote for the default ahb/axi clock, rc=%d\0".as_ptr()) as *const u8), rc);
 };
                            break '__lbl_release_mutex;
                        }
                        rc = cam_cpas_soc_enable_resources((((&raw mut (*(cpas_hw)).soc_info)) as *mut cam_hw_soc_info), ((*(cpas_hw)).soc_info).lowest_clk_level);
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_handle_fd_port_config\0".as_ptr()) as *const u8), (1319 as i32), ((b"failed in soc_enable_resources, rc=%d\0".as_ptr()) as *const u8), rc);
 };
                            break '__lbl_remove_default_vote;
                        }
                        rc = get_client_env_object((((&raw mut (client_env))) as *mut Object));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_handle_fd_port_config\0".as_ptr()) as *const u8), (1325 as i32), ((b"Failed getting mink env object, rc: %d\0".as_ptr()) as *const u8), rc);
 };
                            break '__lbl_disable_resources;
                        }
                        rc = IClientEnv_open(client_env, (((283 as i32)) as u32), (((&raw mut (sc_object))) as *mut Object));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_handle_fd_port_config\0".as_ptr()) as *const u8), (1331 as i32), ((b"Failed getting mink sc_object, rc: %d\0".as_ptr()) as *const u8), rc);
 };
                            break '__lbl_client_release;
                        }
                        rc = ITrustedCameraDriver_dynamicConfigureFDPort(sc_object, is_secure);
                        if (rc) != 0 {
                            if ((rc) == ((10 as i32))) {
                                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_handle_fd_port_config\0".as_ptr()) as *const u8), (1338 as i32), ((b"Dynamic FD port config not allowed\0".as_ptr()) as *const u8));
 };
                                rc = ((1 as i32)).wrapping_neg();
                            } else {
                                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_handle_fd_port_config\0".as_ptr()) as *const u8), (1341 as i32), ((b"Mink secure call failed, rc: %d\0".as_ptr()) as *const u8), rc);
 };
                                rc = ((22 as i32)).wrapping_neg();
                            }
                            break '__lbl_obj_release;
                        }
                        rc = Object_release(sc_object);
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_cpas_handle_fd_port_config\0".as_ptr()) as *const u8), (1349 as i32), ((b"Failed releasing secure camera object, rc: %d\0".as_ptr()) as *const u8), rc);
 };
                            break '__lbl_client_release;
                        }
                        rc = Object_release(client_env);
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_cpas_handle_fd_port_config\0".as_ptr()) as *const u8), (1355 as i32), ((b"Failed releasing mink env object, rc: %d\0".as_ptr()) as *const u8), rc);
 };
                            break '__lbl_disable_resources;
                        }
                        rc = cam_cpas_soc_disable_resources((((&raw mut (*(cpas_hw)).soc_info)) as *mut cam_hw_soc_info), ((1 as i32)) != 0, ((1 as i32)) != 0);
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_handle_fd_port_config\0".as_ptr()) as *const u8), (1361 as i32), ((b"failed in soc_disable_resources, rc=%d\0".as_ptr()) as *const u8), rc);
 };
                            break '__lbl_remove_default_vote;
                        }
                        rc = cam_cpas_util_vote_default_ahb_axi(cpas_hw, (0 as i32));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_handle_fd_port_config\0".as_ptr()) as *const u8), (1368 as i32), ((b"failed remove the vote on ahb/axi clock, rc=%d\0".as_ptr()) as *const u8), rc);
 };
                        }
                        mutex_unlock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
                        return rc;
                    } // label: obj_release
                    Object_release(sc_object);
                } // label: client_release
                Object_release(client_env);
            } // label: disable_resources
            cam_cpas_soc_disable_resources((((&raw mut (*(cpas_hw)).soc_info)) as *mut cam_hw_soc_info), ((1 as i32)) != 0, ((1 as i32)) != 0);
        } // label: remove_default_vote
        cam_cpas_util_vote_default_ahb_axi(cpas_hw, (0 as i32));
    } // label: release_mutex
    mutex_unlock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 1387
unsafe extern "C" fn cam_cpas_handle_custom_config_cmd(mut cpas_intf: *mut cam_cpas_intf, mut cmd: *mut cam_custom_cmd) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(cmd).is_null())) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_handle_custom_config_cmd\0".as_ptr()) as *const u8), (1393 as i32), ((b"Invalid input cmd\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    match (((*(cmd)).cmd_type) as i128) {
        0 => '__kf_sw_1: {
            {
                let mut cfg: cam_cpas_fd_port_config = core::mem::zeroed::<cam_cpas_fd_port_config>();
                if (((((*(cmd)).size) as u64)) < ((8u64))) {
                    return ((22 as i32)).wrapping_neg();
                }
                rc = ((copy_from_user((((((&raw mut (cfg))) as *mut cam_cpas_fd_port_config)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(cmd)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (8u64))) as i32);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_handle_custom_config_cmd\0".as_ptr()) as *const u8), (1409 as i32), ((b"Failed in copy from user, rc=%d\0".as_ptr()) as *const u8), rc);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                rc = cam_cpas_handle_fd_port_config((cfg).is_secure);
                break '__kf_sw_1;
            }
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_handle_custom_config_cmd\0".as_ptr()) as *const u8), (1419 as i32), ((b"Invalid custom command %d for CPAS\0".as_ptr()) as *const u8), (*(cmd)).cmd_type);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 1429
unsafe extern "C" fn cam_cpas_get_scm_device_type(mut device_type: u32, mut scm_dev_type: *mut u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    match ((device_type) as i128) {
        3 => '__kf_sw_1: {
            (*(scm_dev_type)) = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_get_scm_device_type\0".as_ptr()) as *const u8), (1441 as i32), ((b"unsupported dev type for SCM call\0".as_ptr()) as *const u8), device_type);
 };
            rc = ((22 as i32)).wrapping_neg();
        },
    }
    return rc;
}

// source line 1447
unsafe extern "C" fn cam_cpas_get_scm_port_info(mut config: *mut cam_cpas_cp_mapping_config_info, mut port_info: *mut PortInfo) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    match (((*(config)).device_type) as i128) {
        3 => '__kf_sw_1: {
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(config)).num_ports))) { break '__kf_loop_2; }
                    if (((*((((&raw mut (*(config)).port_ids)) as *mut u32)).wrapping_offset((i) as isize))) == ((0 as u32))) {
                        (*((((&raw mut (*(port_info)).port_id)) as *mut u32)).wrapping_offset(({ let __lp = ((&raw mut (*(port_info)).num_ports)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (0 as u32);
                        (*((((&raw mut (*(port_info)).port_id)) as *mut u32)).wrapping_offset(({ let __lp = ((&raw mut (*(port_info)).num_ports)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (((1 as i32)) as u32);
                    } else {
                        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_get_scm_port_info\0".as_ptr()) as *const u8), (1463 as i32), ((b"unsupported port for DCP call\0".as_ptr()) as *const u8), (*((((&raw mut (*(config)).port_ids)) as *mut u32)).wrapping_offset((i) as isize)));
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__kf_loop_2;
                    }
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_get_scm_port_info\0".as_ptr()) as *const u8), (1471 as i32), ((b"unsupported dev type for SCM call\0".as_ptr()) as *const u8), (*(config)).device_type);
 };
            rc = ((22 as i32)).wrapping_neg();
        },
    }
    return rc;
}

// source line 1477
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_config_cp_mapping_ctrl(mut config: *mut cam_cpas_cp_mapping_config_info) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut client_env: Object = core::mem::zeroed::<Object>();
    let mut sc_object: Object = core::mem::zeroed::<Object>();
    let mut cpas_hw: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut cpas_core: *mut cam_cpas = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas);
    let mut port_info: PortInfo = core::mem::zeroed::<PortInfo>();
    let mut scm_dev_type: i32 = 0 as i32;
    '__lbl_release_mutex: {
        '__lbl_remove_default_vote: {
            '__lbl_disable_resources: {
                '__lbl_client_release: {
                    '__lbl_obj_release: {
                        rc = (0 as i32);
                        cpas_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
                        port_info = { let mut __init: PortInfo = core::mem::zeroed();
__init.hw_type = (0 as u32);
__init };
                        if (!(!(config).is_null())) {
                            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_config_cp_mapping_ctrl\0".as_ptr()) as *const u8), (1488 as i32), ((b"Invalid CP mapping config\0".as_ptr()) as *const u8));
 };
                            return ((22 as i32)).wrapping_neg();
                        }
                        if (!(((!(g_cpas_intf).is_null()) && (((((*(g_cpas_intf)).probe_done) as i32)) != 0)))) {
                            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_config_cp_mapping_ctrl\0".as_ptr()) as *const u8), (1493 as i32), ((b"cpas intf not initialized\0".as_ptr()) as *const u8));
 };
                            return ((22 as i32)).wrapping_neg();
                        }
                        cpas_hw = (((*((*(g_cpas_intf)).hw_intf)).hw_priv) as *mut cam_hw_info);
                        if (!(!(cpas_hw).is_null())) {
                            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_config_cp_mapping_ctrl\0".as_ptr()) as *const u8), (1499 as i32), ((b"cpas_hw handle not initialized\0".as_ptr()) as *const u8));
 };
                            return ((22 as i32)).wrapping_neg();
                        }
                        cpas_core = (((*(cpas_hw)).core_info) as *mut cam_cpas);
                        mutex_lock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
                        if (((*(cpas_core)).streamon_clients) == ((0 as u32))) {
                            rc = cam_cpas_util_vote_default_ahb_axi(cpas_hw, (1 as i32));
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_config_cp_mapping_ctrl\0".as_ptr()) as *const u8), (1511 as i32), ((b"failed to vote for the default ahb/axi clock, rc=%d\0".as_ptr()) as *const u8), rc);
 };
                                break '__lbl_release_mutex;
                            }
                            rc = cam_cpas_soc_enable_resources((((&raw mut (*(cpas_hw)).soc_info)) as *mut cam_hw_soc_info), ((*(cpas_hw)).soc_info).lowest_clk_level);
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_config_cp_mapping_ctrl\0".as_ptr()) as *const u8), (1518 as i32), ((b"failed in soc_enable_resources, rc=%d\0".as_ptr()) as *const u8), rc);
 };
                                break '__lbl_remove_default_vote;
                            }
                        }
                        rc = get_client_env_object((((&raw mut (client_env))) as *mut Object));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_config_cp_mapping_ctrl\0".as_ptr()) as *const u8), (1525 as i32), ((b"Failed getting mink env object, rc: %d\0".as_ptr()) as *const u8), rc);
 };
                            break '__lbl_disable_resources;
                        }
                        rc = IClientEnv_open(client_env, (((283 as i32)) as u32), (((&raw mut (sc_object))) as *mut Object));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_config_cp_mapping_ctrl\0".as_ptr()) as *const u8), (1531 as i32), ((b"Failed getting mink sc_object, rc: %d\0".as_ptr()) as *const u8), rc);
 };
                            break '__lbl_client_release;
                        }
                        rc = cam_cpas_get_scm_device_type((*(config)).device_type, (((((&raw mut (scm_dev_type))) as *mut i32)) as *mut u32));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_config_cp_mapping_ctrl\0".as_ptr()) as *const u8), (1537 as i32), ((b"Failed to get SCM device type, rc: %d\0".as_ptr()) as *const u8), rc);
 };
                            break '__lbl_obj_release;
                        }
                        (port_info).hw_type = ((scm_dev_type) as u32);
                        (port_info).hw_id_mask = (*(config)).hw_instance_id_mask;
                        if (*(config)).protect {
                            (port_info).protect = (((1 as i32)) as u32);
                        } else {
                            (port_info).protect = (0 as u32);
                        }
                        rc = cam_cpas_get_scm_port_info(config, (((&raw mut (port_info))) as *mut PortInfo));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_config_cp_mapping_ctrl\0".as_ptr()) as *const u8), (1550 as i32), ((b"Failed to get SCM port info, rc: %d\0".as_ptr()) as *const u8), rc);
 };
                            break '__lbl_obj_release;
                        }
                        rc = ITrustedCameraDriver_dynamicConfigurePortsV2(sc_object, (((((&raw mut (port_info))) as *mut PortInfo)) as *const PortInfo), (((1 as i32)) as u64));
                        if (rc) != 0 {
                            if ((rc) == ((10 as i32))) {
                                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_config_cp_mapping_ctrl\0".as_ptr()) as *const u8), (1558 as i32), ((b"Dynamic port config not allowed\0".as_ptr()) as *const u8));
 };
                                rc = ((1 as i32)).wrapping_neg();
                            } else {
                                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_config_cp_mapping_ctrl\0".as_ptr()) as *const u8), (1561 as i32), ((b"Dynamic port config failed, rc: %d\0".as_ptr()) as *const u8), rc);
 };
                                rc = ((22 as i32)).wrapping_neg();
                            }
                            break '__lbl_obj_release;
                        }
                        rc = Object_release(sc_object);
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_config_cp_mapping_ctrl\0".as_ptr()) as *const u8), (1569 as i32), ((b"Failed releasing secure camera object, rc: %d\0".as_ptr()) as *const u8), rc);
 };
                            break '__lbl_client_release;
                        }
                        rc = Object_release(client_env);
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_config_cp_mapping_ctrl\0".as_ptr()) as *const u8), (1575 as i32), ((b"Failed releasing mink env object, rc: %d\0".as_ptr()) as *const u8), rc);
 };
                            break '__lbl_disable_resources;
                        }
                        if (((*(cpas_core)).streamon_clients) == ((0 as u32))) {
                            rc = cam_cpas_soc_disable_resources((((&raw mut (*(cpas_hw)).soc_info)) as *mut cam_hw_soc_info), ((1 as i32)) != 0, ((1 as i32)) != 0);
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_config_cp_mapping_ctrl\0".as_ptr()) as *const u8), (1582 as i32), ((b"failed in soc_disable_resources, rc=%d\0".as_ptr()) as *const u8), rc);
 };
                                break '__lbl_remove_default_vote;
                            }
                            rc = cam_cpas_util_vote_default_ahb_axi(cpas_hw, (0 as i32));
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_config_cp_mapping_ctrl\0".as_ptr()) as *const u8), (1589 as i32), ((b"failed remove the vote on ahb/axi clock, rc=%d\0".as_ptr()) as *const u8), rc);
 };
                            }
                        }
                        mutex_unlock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
                        return rc;
                    } // label: obj_release
                    Object_release(sc_object);
                } // label: client_release
                Object_release(client_env);
            } // label: disable_resources
            if (((*(cpas_core)).streamon_clients) == ((0 as u32))) {
                cam_cpas_soc_disable_resources((((&raw mut (*(cpas_hw)).soc_info)) as *mut cam_hw_soc_info), ((1 as i32)) != 0, ((1 as i32)) != 0);
            }
        } // label: remove_default_vote
        if (((*(cpas_core)).streamon_clients) == ((0 as u32))) {
            cam_cpas_util_vote_default_ahb_axi(cpas_hw, (0 as i32));
        }
    } // label: release_mutex
    mutex_unlock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 1618
unsafe extern "C" fn cam_cpas_sys_cache_cap_populate(mut sys_cache_query_cap: *mut cam_cpas_sys_cache_query) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut cpas_hw: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut soc_private: *mut cam_cpas_private_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_private_soc);
    if (!(((!(g_cpas_intf).is_null()) && (((((*(g_cpas_intf)).probe_done) as i32)) != 0)))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_sys_cache_cap_populate\0".as_ptr()) as *const u8), (1626 as i32), ((b"cpas intf not initialized\0".as_ptr()) as *const u8));
 };
        return ((19 as i32)).wrapping_neg();
    }
    cpas_hw = (((*((*(g_cpas_intf)).hw_intf)).hw_priv) as *mut cam_hw_info);
    soc_private = ((((*(cpas_hw)).soc_info).soc_private) as *mut cam_cpas_private_soc);
    (*(sys_cache_query_cap)).num_cache = (*(soc_private)).num_caches;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(soc_private)).num_caches))) { break '__kf_loop_1; }
            ((*((((&raw mut (*(sys_cache_query_cap)).sys_cache_cap)) as *mut cam_cpas_sys_cache_cap)).wrapping_offset((i) as isize))).scid_id = ((*((*(soc_private)).llcc_info).wrapping_offset((i) as isize))).r#type;
            ((*((((&raw mut (*(sys_cache_query_cap)).sys_cache_cap)) as *mut cam_cpas_sys_cache_cap)).wrapping_offset((i) as isize))).scid_num = ((((*((*(soc_private)).llcc_info).wrapping_offset((i) as isize))).scid) as u32);
            ((*((((&raw mut (*(sys_cache_query_cap)).sys_cache_cap)) as *mut cam_cpas_sys_cache_cap)).wrapping_offset((i) as isize))).concur_usage = ((*((*(soc_private)).llcc_info).wrapping_offset((i) as isize))).concur;
        }
    }
    return rc;
}

// source line 1647
unsafe extern "C" fn cam_cpas_handle_generic_query_blob(mut user_data: *mut core::ffi::c_void, mut blob_type: u32, mut blob_size: u32, mut blob_data: *mut u8) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut camera_capability: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut num_cap_mask: u32 = 0 as u32;
    { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_handle_generic_query_blob\0".as_ptr()) as *const u8), (1655 as i32), ((b"blob_type=%d, blob_size=%d\0".as_ptr()) as *const u8), blob_type, blob_size);
 };
}
 };
    match ((blob_type) as i128) {
        51 => '__kf_sw_1: {
            {
                let mut query: *mut cam_cpas_query_cap_v3 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_query_cap_v3);
                if ((((blob_size) as u64)) < ((552u64))) {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_handle_generic_query_blob\0".as_ptr()) as *const u8), (1663 as i32), ((b"Invalid blob size %u, blob_type=%d for query cap v3\0".as_ptr()) as *const u8), blob_size, blob_type);
 };
                    return ((22 as i32)).wrapping_neg();
                }
                query = ((blob_data) as *mut cam_cpas_query_cap_v3);
                rc = cam_cpas_get_hw_info((((&raw mut (*(query)).camera_family)) as *mut u32), (((&raw mut (*(query)).camera_version)) as *mut cam_hw_version), (((&raw mut (*(query)).cpas_version)) as *mut cam_hw_version), (((&raw mut (camera_capability))) as *mut *mut u32), (((&raw mut (num_cap_mask))) as *mut u32), (((&raw mut (*(query)).fuse_info)) as *mut cam_cpas_fuse_info), (((&raw mut (*(query)).domain_id_info)) as *mut cam_cpas_domain_id_caps));
                if (rc) != 0 {
                    break '__kf_sw_1;
                }
                (*(query)).camera_caps = (*(camera_capability).wrapping_offset(((0 as i32)) as isize));
                break '__kf_sw_1;
            }
        },
        52 => '__kf_sw_1: {
            {
                let mut sys_cache_query_cap: *mut cam_cpas_sys_cache_query = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_sys_cache_query);
                if ((((blob_size) as u64)) < ((1288u64))) {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_handle_generic_query_blob\0".as_ptr()) as *const u8), (1682 as i32), ((b"Invalid blob size %u, blob_type=%d for sys cache\0".as_ptr()) as *const u8), blob_size, blob_type);
 };
                    return ((22 as i32)).wrapping_neg();
                }
                sys_cache_query_cap = ((blob_data) as *mut cam_cpas_sys_cache_query);
                rc = cam_cpas_sys_cache_cap_populate(sys_cache_query_cap);
                break '__kf_sw_1;
            }
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (2 as i32), (2 as i32), ((b"cam_cpas_handle_generic_query_blob\0".as_ptr()) as *const u8), (1690 as i32), ((b"Unknown op code %d for CPAS\0".as_ptr()) as *const u8), blob_type);
 };
            rc = (0 as i32);
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 1698
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_subdev_cmd(mut cpas_intf: *mut cam_cpas_intf, mut cmd: *mut cam_control) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut camera_capability: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut num_cap_mask: u32 = 0 as u32;
    if (!(!(cmd).is_null())) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_subdev_cmd\0".as_ptr()) as *const u8), (1705 as i32), ((b"Invalid input cmd\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    match (((*(cmd)).op_code) as i128) {
        257 => '__kf_sw_1: {
            {
                let mut query: cam_cpas_query_cap = core::mem::zeroed::<cam_cpas_query_cap>();
                rc = ((copy_from_user((((((&raw mut (query))) as *mut cam_cpas_query_cap)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(cmd)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (40u64))) as i32);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_subdev_cmd\0".as_ptr()) as *const u8), (1717 as i32), ((b"Failed in copy from user, rc=%d\0".as_ptr()) as *const u8), rc);
 };
                    break '__kf_sw_1;
                }
                rc = cam_cpas_get_hw_info((((&raw mut (query).camera_family)) as *mut u32), (((&raw mut (query).camera_version)) as *mut cam_hw_version), (((&raw mut (query).cpas_version)) as *mut cam_hw_version), (((&raw mut (camera_capability))) as *mut *mut u32), (((&raw mut (num_cap_mask))) as *mut u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_fuse_info), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_domain_id_caps));
                if (rc) != 0 {
                    break '__kf_sw_1;
                }
                (query).reserved = (*(camera_capability).wrapping_offset(((0 as i32)) as isize));
                rc = ((copy_to_user({ (1 as i32);
(((*(cmd)).handle) as *mut core::ffi::c_void) }, (((((&raw mut (query))) as *mut cam_cpas_query_cap)) as *const core::ffi::c_void), (40u64))) as i32);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_subdev_cmd\0".as_ptr()) as *const u8), (1732 as i32), ((b"Failed in copy to user, rc=%d\0".as_ptr()) as *const u8), rc);
 };
                }
                break '__kf_sw_1;
            }
        },
        265 => '__kf_sw_1: {
            {
                let mut query: cam_cpas_query_cap_v2 = core::mem::zeroed::<cam_cpas_query_cap_v2>();
                rc = ((copy_from_user((((((&raw mut (query))) as *mut cam_cpas_query_cap_v2)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(cmd)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (300u64))) as i32);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_subdev_cmd\0".as_ptr()) as *const u8), (1743 as i32), ((b"Failed in copy from user, rc=%d\0".as_ptr()) as *const u8), rc);
 };
                    break '__kf_sw_1;
                }
                rc = cam_cpas_get_hw_info((((&raw mut (query).camera_family)) as *mut u32), (((&raw mut (query).camera_version)) as *mut cam_hw_version), (((&raw mut (query).cpas_version)) as *mut cam_hw_version), (((&raw mut (camera_capability))) as *mut *mut u32), (((&raw mut (num_cap_mask))) as *mut u32), (((&raw mut (query).fuse_info)) as *mut cam_cpas_fuse_info), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_domain_id_caps));
                if (rc) != 0 {
                    break '__kf_sw_1;
                }
                (query).reserved = (*(camera_capability).wrapping_offset(((0 as i32)) as isize));
                rc = ((copy_to_user({ (1 as i32);
(((*(cmd)).handle) as *mut core::ffi::c_void) }, (((((&raw mut (query))) as *mut cam_cpas_query_cap_v2)) as *const core::ffi::c_void), (300u64))) as i32);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_subdev_cmd\0".as_ptr()) as *const u8), (1759 as i32), ((b"Failed in copy to user, rc=%d\0".as_ptr()) as *const u8), rc);
 };
                }
                break '__kf_sw_1;
            }
        },
        340 => '__kf_sw_1: {
            {
                let mut query: cam_cpas_query_cap_v3 = core::mem::zeroed::<cam_cpas_query_cap_v3>();
                rc = ((copy_from_user((((((&raw mut (query))) as *mut cam_cpas_query_cap_v3)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(cmd)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (552u64))) as i32);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_subdev_cmd\0".as_ptr()) as *const u8), (1770 as i32), ((b"Failed in copy from user, rc=%d\0".as_ptr()) as *const u8), rc);
 };
                    break '__kf_sw_1;
                }
                rc = cam_cpas_get_hw_info((((&raw mut (query).camera_family)) as *mut u32), (((&raw mut (query).camera_version)) as *mut cam_hw_version), (((&raw mut (query).cpas_version)) as *mut cam_hw_version), (((&raw mut (camera_capability))) as *mut *mut u32), (((&raw mut (num_cap_mask))) as *mut u32), (((&raw mut (query).fuse_info)) as *mut cam_cpas_fuse_info), (((&raw mut (query).domain_id_info)) as *mut cam_cpas_domain_id_caps));
                if (rc) != 0 {
                    break '__kf_sw_1;
                }
                (query).camera_caps = (*(camera_capability).wrapping_offset(((0 as i32)) as isize));
                rc = ((copy_to_user({ (1 as i32);
(((*(cmd)).handle) as *mut core::ffi::c_void) }, (((((&raw mut (query))) as *mut cam_cpas_query_cap_v3)) as *const core::ffi::c_void), (552u64))) as i32);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_subdev_cmd\0".as_ptr()) as *const u8), (1786 as i32), ((b"Failed in copy to user, rc=%d\0".as_ptr()) as *const u8), rc);
 };
                }
                break '__kf_sw_1;
            }
        },
        342 => '__kf_sw_1: {
            {
                let mut custom_cmd: cam_custom_cmd = core::mem::zeroed::<cam_custom_cmd>();
                rc = ((copy_from_user((((((&raw mut (custom_cmd))) as *mut cam_custom_cmd)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(cmd)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (16u64))) as i32);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_subdev_cmd\0".as_ptr()) as *const u8), (1797 as i32), ((b"Failed in copy from user, rc=%d\0".as_ptr()) as *const u8), rc);
 };
                    break '__kf_sw_1;
                }
                rc = cam_cpas_handle_custom_config_cmd(cpas_intf, (((&raw mut (custom_cmd))) as *mut cam_custom_cmd));
                break '__kf_sw_1;
            }
        },
        343 => '__kf_sw_1: {
            {
                let mut blob_data: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                if (!(((*(cmd)).size) != 0)) {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_subdev_cmd\0".as_ptr()) as *const u8), (1807 as i32), ((b"Invalid cmd size from user, size=%d\0".as_ptr()) as *const u8), (*(cmd)).size);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                blob_data = (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((((*(cmd)).size) as u64), (3264 as u32), ((b"cam_cpas_subdev_cmd\0".as_ptr()) as *const u8), (1812 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((((*(cmd)).size) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((((*(cmd)).size) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } });
                if !(blob_data).is_null() {
                    rc = ((copy_from_user(blob_data, (({ (1 as i32);
(((*(cmd)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (((*(cmd)).size) as u64))) as i32);
                    if (rc) != 0 {
                        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((blob_data) as *const core::ffi::c_void)); } } else { { kvfree(((blob_data) as *const core::ffi::c_void)); } });
                        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_subdev_cmd\0".as_ptr()) as *const u8), (1820 as i32), ((b"Failed in copy from user, rc=%d\0".as_ptr()) as *const u8), rc);
 };
                        break '__kf_sw_1;
                    }
                    rc = cam_packet_util_process_generic_blob((*(cmd)).size, ((blob_data) as *mut u32), Some(cam_cpas_handle_generic_query_blob), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                    if (rc) != 0 {
                        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((blob_data) as *const core::ffi::c_void)); } } else { { kvfree(((blob_data) as *const core::ffi::c_void)); } });
                        break '__kf_sw_1;
                    }
                    rc = ((copy_to_user({ (1 as i32);
(((*(cmd)).handle) as *mut core::ffi::c_void) }, ((blob_data) as *const core::ffi::c_void), (((*(cmd)).size) as u64))) as i32);
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_subdev_cmd\0".as_ptr()) as *const u8), (1833 as i32), ((b"Failed in copy to user, rc=%d\0".as_ptr()) as *const u8), rc);
 };
                    }
                    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((blob_data) as *const core::ffi::c_void)); } } else { { kvfree(((blob_data) as *const core::ffi::c_void)); } });
                } else {
                    rc = ((12 as i32)).wrapping_neg();
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_subdev_cmd\0".as_ptr()) as *const u8), (1837 as i32), ((b"memory allocation is failed rc = %d\0".as_ptr()) as *const u8), rc);
 };
                }
                break '__kf_sw_1;
            }
        },
        263 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_subdev_cmd\0".as_ptr()) as *const u8), (1844 as i32), ((b"Unknown op code %d for CPAS\0".as_ptr()) as *const u8), (*(cmd)).op_code);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 1852
unsafe extern "C" fn cam_cpas_subdev_open(mut sd: *mut v4l2_subdev, mut fh: *mut v4l2_subdev_fh) -> i32 {
    let mut cpas_intf: *mut cam_cpas_intf = ((v4l2_get_subdevdata(((sd) as *const v4l2_subdev))) as *mut cam_cpas_intf);
    if (((!(!(cpas_intf).is_null()))) || ((!((*(cpas_intf)).probe_done)))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_subdev_open\0".as_ptr()) as *const u8), (1858 as i32), ((b"CPAS not initialized\0".as_ptr()) as *const u8));
 };
        return ((19 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(cpas_intf)).intf_lock)) as *mut mutex));
    { let __lp = ((&raw mut (*(cpas_intf)).open_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_subdev_open\0".as_ptr()) as *const u8), (1864 as i32), ((b"CPAS Subdev open count %d\0".as_ptr()) as *const u8), (*(cpas_intf)).open_cnt);
 };
}
 };
    mutex_unlock((((&raw mut (*(cpas_intf)).intf_lock)) as *mut mutex));
    return (0 as i32);
}

// source line 1870
unsafe extern "C" fn __cam_cpas_subdev_close(mut sd: *mut v4l2_subdev, mut fh: *mut v4l2_subdev_fh) -> i32 {
    let mut cpas_intf: *mut cam_cpas_intf = ((v4l2_get_subdevdata(((sd) as *const v4l2_subdev))) as *mut cam_cpas_intf);
    if (((!(!(cpas_intf).is_null()))) || ((!((*(cpas_intf)).probe_done)))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"__cam_cpas_subdev_close\0".as_ptr()) as *const u8), (1876 as i32), ((b"CPAS not initialized\0".as_ptr()) as *const u8));
 };
        return ((19 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(cpas_intf)).intf_lock)) as *mut mutex));
    if (((*(cpas_intf)).open_cnt) <= ((0 as u32))) {
        { cam_print_log((3 as i32), (2 as i32), (2 as i32), ((b"__cam_cpas_subdev_close\0".as_ptr()) as *const u8), (1882 as i32), ((b"device already closed, open_cnt: %d\0".as_ptr()) as *const u8), (*(cpas_intf)).open_cnt);
 };
        mutex_unlock((((&raw mut (*(cpas_intf)).intf_lock)) as *mut mutex));
        return (0 as i32);
    }
    { let __lp = ((&raw mut (*(cpas_intf)).open_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"__cam_cpas_subdev_close\0".as_ptr()) as *const u8), (1887 as i32), ((b"CPAS Subdev close count %d\0".as_ptr()) as *const u8), (*(cpas_intf)).open_cnt);
 };
}
 };
    mutex_unlock((((&raw mut (*(cpas_intf)).intf_lock)) as *mut mutex));
    return (0 as i32);
}

// source line 1893
unsafe extern "C" fn cam_cpas_subdev_close(mut sd: *mut v4l2_subdev, mut fh: *mut v4l2_subdev_fh) -> i32 {
    let mut crm_active: bool = cam_req_mgr_is_open();
    if crm_active {
        { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_subdev_close\0".as_ptr()) as *const u8), (1899 as i32), ((b"CRM is ACTIVE, close should be from CRM\0".as_ptr()) as *const u8));
 };
}
 };
        return (0 as i32);
    }
    return __cam_cpas_subdev_close(sd, fh);
}

// source line 1906
unsafe extern "C" fn cam_cpas_subdev_ioctl(mut sd: *mut v4l2_subdev, mut cmd: u32, mut arg: *mut core::ffi::c_void) -> i64 {
    let mut rc: i32 = 0 as i32;
    let mut cpas_intf: *mut cam_cpas_intf = ((v4l2_get_subdevdata(((sd) as *const v4l2_subdev))) as *mut cam_cpas_intf);
    if (((!(!(cpas_intf).is_null()))) || ((!((*(cpas_intf)).probe_done)))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_subdev_ioctl\0".as_ptr()) as *const u8), (1913 as i32), ((b"CPAS not initialized\0".as_ptr()) as *const u8));
 };
        return ((((19 as i32)).wrapping_neg()) as i64);
    }
    match ((cmd) as i128) {
        3222820544 => '__kf_sw_1: {
            rc = cam_cpas_subdev_cmd(cpas_intf, ((arg) as *mut cam_control));
            break '__kf_sw_1;
        },
        263 => '__kf_sw_1: {
            rc = __cam_cpas_subdev_close(sd, (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_subdev_fh));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_subdev_ioctl\0".as_ptr()) as *const u8), (1925 as i32), ((b"Invalid command %d for CPAS!\0".as_ptr()) as *const u8), cmd);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return ((rc) as i64);
}

// source line 1993
unsafe extern "C" fn cam_cpas_subdev_register(mut pdev: *mut platform_device) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut subdev: *mut cam_subdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_subdev);
    if (!(!(g_cpas_intf).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    subdev = (((&raw mut (*(g_cpas_intf)).subdev)) as *mut cam_subdev);
    (*(subdev)).name = ((b"cam-cpas\0".as_ptr()) as *mut u8);
    (*(subdev)).pdev = pdev;
    (*(subdev)).ops = (((&raw const (cpas_subdev_ops))) as *const v4l2_subdev_ops);
    (*(subdev)).internal_ops = (((&raw const (cpas_subdev_intern_ops))) as *const v4l2_subdev_internal_ops);
    (*(subdev)).token = ((g_cpas_intf) as *mut core::ffi::c_void);
    (*(subdev)).sd_flags = (12 as u32);
    (*(subdev)).ent_function = (((65543 as i32)) as u32);
    (*(subdev)).close_seq_prior = (((3 as i32)) as u32);
    rc = cam_register_subdev(subdev);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_subdev_register\0".as_ptr()) as *const u8), (2016 as i32), ((b"failed register subdev: %s!\0".as_ptr()) as *const u8), ((b"cam-cpas\0".as_ptr()) as *mut u8));
 };
        return rc;
    }
    platform_set_drvdata((*(g_cpas_intf)).pdev, ((g_cpas_intf) as *mut core::ffi::c_void));
    return rc;
}

// source line 2024
unsafe extern "C" fn cam_cpas_dev_component_bind(mut dev: *mut device, mut master_dev: *mut device, mut data: *mut core::ffi::c_void) -> i32 {
    let mut hw_caps: *mut cam_cpas_hw_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_hw_caps);
    let mut hw_intf: *mut cam_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    let mut rc: i32 = 0 as i32;
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut cpas_hw: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut ts_start: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts_end: timespec64 = core::mem::zeroed::<timespec64>();
    let mut microsec: i64 = 0 as i64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_error_destroy_mem: {
        '__lbl_error_hw_remove: {
            pdev = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
            cpas_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
            microsec = (0 as i64);
            ktime_get_real_ts64((((&raw mut (ts_start))) as *mut timespec64));
            if !(g_cpas_intf).is_null() {
                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_dev_component_bind\0".as_ptr()) as *const u8), (2037 as i32), ((b"cpas component already binded\0".as_ptr()) as *const u8));
 };
                return ((114 as i32)).wrapping_neg();
            }
            g_cpas_intf = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((832u64), (3264 as u32), ((b"cam_cpas_dev_component_bind\0".as_ptr()) as *const u8), (2041 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((832u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((832u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_cpas_intf);
            if (!(!(g_cpas_intf).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            {
                __mutex_init((((&raw mut (*(g_cpas_intf)).intf_lock)) as *mut mutex), ((b"&g_cpas_intf->intf_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
            }
            (*(g_cpas_intf)).pdev = pdev;
            rc = cam_cpas_hw_probe(pdev, (((&raw mut (*(g_cpas_intf)).hw_intf)) as *mut *mut cam_hw_intf));
            if (((rc) != 0) || ((((*(g_cpas_intf)).hw_intf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf))))) {
                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_dev_component_bind\0".as_ptr()) as *const u8), (2050 as i32), ((b"Failed in hw probe, rc=%d\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_error_destroy_mem;
            }
            hw_intf = (*(g_cpas_intf)).hw_intf;
            hw_caps = (((&raw mut (*(g_cpas_intf)).hw_caps)) as *mut cam_cpas_hw_caps);
            cpas_hw = (((*(hw_intf)).hw_priv) as *mut cam_hw_info);
            ((*(cpas_hw)).soc_info).hw_id = (((((12800 as i32)) as u32)).wrapping_add(((*(cpas_hw)).soc_info).index));
            rc = cam_vmvm_populate_hw_instance_info((((&raw mut (*(cpas_hw)).soc_info)) as *mut cam_hw_soc_info), Some(cam_cpas_vmrm_callback_handler), ((hw_intf) as *mut core::ffi::c_void));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_dev_component_bind\0".as_ptr()) as *const u8), (2062 as i32), ((b"hw instance populate failed: %d\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_error_hw_remove;
            }
            if (((*(hw_intf)).hw_ops).get_hw_caps).is_some() {
                rc = ((((*(hw_intf)).hw_ops).get_hw_caps).unwrap_unchecked())((*(hw_intf)).hw_priv, ((hw_caps) as *mut core::ffi::c_void), (((308u64)) as u32));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_dev_component_bind\0".as_ptr()) as *const u8), (2070 as i32), ((b"Failed in get_hw_caps, rc=%d\0".as_ptr()) as *const u8), rc);
 };
                    break '__lbl_error_hw_remove;
                }
            } else {
                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_dev_component_bind\0".as_ptr()) as *const u8), (2074 as i32), ((b"Invalid get_hw_caps ops\0".as_ptr()) as *const u8));
 };
                break '__lbl_error_hw_remove;
            }
            rc = cam_cpas_subdev_register(pdev);
            if (rc) != 0 {
                break '__lbl_error_hw_remove;
            }
            (*(g_cpas_intf)).probe_done = ((1 as i32)) != 0;
            ktime_get_real_ts64((((&raw mut (ts_end))) as *mut timespec64));
            { microsec = (0 as i64);
if (((ts_end).tv_nsec) >= ((ts_start).tv_nsec)) {
    microsec = { let __a: i64 = (((ts_end).tv_nsec).wrapping_sub((ts_start).tv_nsec)); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = microsec; let __nv = __old.wrapping_add((((((((ts_end).tv_sec).wrapping_sub((ts_start).tv_sec))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); microsec = __nv; __nv };
} else {
    microsec = { let __a: i64 = (((ts_end).tv_nsec).wrapping_add((((((1000000000 as i32)) as i64)).wrapping_sub((ts_start).tv_nsec)))); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = microsec; let __nv = __old.wrapping_add((((((((((ts_end).tv_sec).wrapping_sub((ts_start).tv_sec))).wrapping_sub((((1 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); microsec = __nv; __nv };
}
 };
            cam_record_bind_latency((*(pdev)).name, ((microsec) as u64));
            { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_dev_component_bind\0".as_ptr()) as *const u8), (2091 as i32), ((b"Component bound successfully %d, %d.%d.%d, %d.%d.%d, 0x%x\0".as_ptr()) as *const u8), (*(hw_caps)).camera_family, ((*(hw_caps)).camera_version).major, ((*(hw_caps)).camera_version).minor, ((*(hw_caps)).camera_version).incr, ((*(hw_caps)).cpas_version).major, ((*(hw_caps)).cpas_version).minor, ((*(hw_caps)).cpas_version).incr, (((&raw mut (*(hw_caps)).camera_capability)) as *mut u32));
 };
}
 };
            return rc;
        } // label: error_hw_remove
        cam_cpas_hw_remove((*(g_cpas_intf)).hw_intf);
    } // label: error_destroy_mem
    mutex_destroy((((&raw mut (*(g_cpas_intf)).intf_lock)) as *mut mutex));
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((g_cpas_intf) as *const core::ffi::c_void)); } } else { { kvfree(((g_cpas_intf) as *const core::ffi::c_void)); } });
    g_cpas_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_intf);
    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_dev_component_bind\0".as_ptr()) as *const u8), (2101 as i32), ((b"CPAS component bind failed\0".as_ptr()) as *const u8));
 };
    return rc;
    0 as i32
}

// source line 2105
unsafe extern "C" fn cam_cpas_dev_component_unbind(mut dev: *mut device, mut master_dev: *mut device, mut data: *mut core::ffi::c_void) {
    if (!(((!(g_cpas_intf).is_null()) && (((((*(g_cpas_intf)).probe_done) as i32)) != 0)))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_dev_component_unbind\0".as_ptr()) as *const u8), (2109 as i32), ((b"cpas intf not initialized\0".as_ptr()) as *const u8));
 };
        return;
    }
    mutex_lock((((&raw mut (*(g_cpas_intf)).intf_lock)) as *mut mutex));
    (*(g_cpas_intf)).probe_done = ((0 as i32)) != 0;
    cam_unregister_subdev((((&raw mut (*(g_cpas_intf)).subdev)) as *mut cam_subdev));
    cam_cpas_hw_remove((*(g_cpas_intf)).hw_intf);
    mutex_unlock((((&raw mut (*(g_cpas_intf)).intf_lock)) as *mut mutex));
    mutex_destroy((((&raw mut (*(g_cpas_intf)).intf_lock)) as *mut mutex));
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((g_cpas_intf) as *const core::ffi::c_void)); } } else { { kvfree(((g_cpas_intf) as *const core::ffi::c_void)); } });
    g_cpas_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_intf);
}

// source line 2128
unsafe extern "C" fn cam_cpas_dev_probe(mut pdev: *mut platform_device) -> i32 {
    let mut rc: i32 = (0 as i32);
    { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_dev_probe\0".as_ptr()) as *const u8), (2132 as i32), ((b"Adding CPAS INTF component\0".as_ptr()) as *const u8));
 };
}
 };
    rc = component_add((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (cam_cpas_dev_component_ops))) as *const component_ops));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_dev_probe\0".as_ptr()) as *const u8), (2135 as i32), ((b"failed to add component rc: %d\0".as_ptr()) as *const u8), rc);
 };
    }
    return rc;
}

// source line 2140
unsafe extern "C" fn cam_cpas_dev_remove(mut pdev: *mut platform_device) {
    component_del((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (cam_cpas_dev_component_ops))) as *const component_ops));
}

// source line 2170
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_dev_init_module() -> i32 {
    return __platform_driver_register((((&raw mut (cam_cpas_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"camera\0".as_ptr()) as *const u8));
}

// source line 2175
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_dev_exit_module() {
    platform_driver_unregister((((&raw mut (cam_cpas_driver))) as *mut platform_driver));
}

