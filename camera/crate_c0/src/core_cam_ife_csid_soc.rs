// ===========================================================================
// LAYER 1: Module Core Logic — cam_ife_csid_soc
// Source: qcom/opensource/camera-kernel/drivers/cam_isp/isp_hw_mgr/isp_hw/ife_csid_hw/cam_ife_csid_soc.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 11
unsafe extern "C" fn cam_ife_csid_get_dt_properties(mut soc_info: *mut cam_hw_soc_info) -> i32 {
    let mut of_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut soc_private: *mut cam_csid_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_csid_soc_private);
    let mut rc: i32 = (0 as i32);
    of_node = ((*((*(soc_info)).pdev)).dev).of_node;
    rc = cam_soc_util_get_dt_properties(soc_info);
    if (rc) != 0 {
        return rc;
    }
    soc_private = (((*(soc_info)).soc_private) as *mut cam_csid_soc_private);
    rc = of_property_read_u32(((of_node) as *const device_node), ((b"max-width\0".as_ptr()) as *const u8), (((&raw mut (*(soc_private)).max_width)) as *mut u32));
    if (rc) != 0 {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_get_dt_properties\0".as_ptr()) as *const u8), (28 as i32), ((b"No max-width declared\0".as_ptr()) as *const u8));
 };
}
 };
        (*(soc_private)).max_width_enabled = ((0 as i32)) != 0;
    } else {
        (*(soc_private)).max_width_enabled = ((1 as i32)) != 0;
    }
    (*(soc_private)).is_ife_csid_lite = ((0 as i32)) != 0;
    if ((strnstr((*(soc_info)).compatible, ((b"lite\0".as_ptr()) as *const u8), strlen((*(soc_info)).compatible))) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        (*(soc_private)).is_ife_csid_lite = ((1 as i32)) != 0;
    }
    rc = of_property_read_u32(((of_node) as *const device_node), ((b"rt-wrapper-base\0".as_ptr()) as *const u8), (((&raw mut (*(soc_private)).rt_wrapper_base)) as *mut u32));
    if (rc) != 0 {
        (*(soc_private)).rt_wrapper_base = (0 as u32);
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_get_dt_properties\0".as_ptr()) as *const u8), (44 as i32), ((b"rc: %d Error reading rt_wrapper_base for core_idx: %u\0".as_ptr()) as *const u8), rc, (*(soc_info)).index);
 };
}
 };
        rc = (0 as i32);
    }
    return rc;
}

// source line 51
unsafe extern "C" fn cam_ife_csid_request_platform_resource(mut soc_info: *mut cam_hw_soc_info, mut csid_irq_handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, mut data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut irq_data: [*mut core::ffi::c_void; 2] = { let mut __init: [*mut core::ffi::c_void; 2] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(soc_info)).irq_count))) { break '__kf_loop_1; }
            (*((((&raw mut (irq_data))) as *mut *mut core::ffi::c_void)).wrapping_offset((i) as isize)) = data;
        }
    }
    rc = cam_soc_util_request_platform_resource(soc_info, csid_irq_handler, (((((((&raw mut (irq_data))) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize))) as *mut *mut core::ffi::c_void));
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

// source line 69
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_init_soc_resources(mut soc_info: *mut cam_hw_soc_info, mut csid_irq_handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, mut cpas_cb: Option<unsafe extern "C" fn(u32, *mut core::ffi::c_void, *mut cam_cpas_irq_data) -> bool>, mut data: *mut core::ffi::c_void, mut is_custom: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut cpas_register_param: cam_cpas_register_params = core::mem::zeroed::<cam_cpas_register_params>();
    let mut soc_private: *mut cam_csid_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_csid_soc_private);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_free_soc_private: {
        '__lbl_release_soc: {
            rc = (0 as i32);
            soc_private = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((16u64), (3264 as u32), ((b"cam_ife_csid_init_soc_resources\0".as_ptr()) as *const u8), (77 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((16u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((16u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_csid_soc_private);
            if (!(!(soc_private).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            (*(soc_info)).soc_private = ((soc_private) as *mut core::ffi::c_void);
            rc = cam_ife_csid_get_dt_properties(soc_info);
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_init_soc_resources\0".as_ptr()) as *const u8), (85 as i32), ((b"Failed in get_dt_properties, rc=%d\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_free_soc_private;
            }
            if (!((*(soc_private)).is_ife_csid_lite)) {
                rc = cam_cpas_query_drv_enable((core::ptr::null_mut::<core::ffi::c_void>() as *mut bool), (((&raw mut (*(soc_info)).is_clk_drv_en)) as *mut bool));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_init_soc_resources\0".as_ptr()) as *const u8), (94 as i32), ((b"Failed to query DRV enable rc:%d\0".as_ptr()) as *const u8), rc);
 };
                    break '__lbl_free_soc_private;
                }
            }
            rc = cam_ife_csid_request_platform_resource(soc_info, csid_irq_handler, data);
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_init_soc_resources\0".as_ptr()) as *const u8), (103 as i32), ((b"Error Request platform resources failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_free_soc_private;
            }
            if is_custom {
                sized_strscpy((((&raw mut (cpas_register_param).identifier)) as *mut u8), ((b"csid-custom\0".as_ptr()) as *const u8), (((128 as i32)) as u64));
            } else {
                sized_strscpy((((&raw mut (cpas_register_param).identifier)) as *mut u8), ((b"csid\0".as_ptr()) as *const u8), (((128 as i32)) as u64));
            }
            (cpas_register_param).cell_index = (*(soc_info)).index;
            (cpas_register_param).dev = (*(soc_info)).dev;
            (cpas_register_param).cam_cpas_client_cb = cpas_cb;
            (cpas_register_param).userdata = data;
            rc = cam_cpas_register_client((((&raw mut (cpas_register_param))) as *mut cam_cpas_register_params));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_init_soc_resources\0".as_ptr()) as *const u8), (120 as i32), ((b"CPAS registration failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_release_soc;
            } else {
                (*(soc_private)).cpas_handle = (cpas_register_param).client_handle;
            }
            return rc;
        } // label: release_soc
        cam_soc_util_release_platform_resource(soc_info);
    } // label: free_soc_private
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((soc_private) as *const core::ffi::c_void)); } } else { { kvfree(((soc_private) as *const core::ffi::c_void)); } });
    return rc;
    0 as i32
}

// source line 136
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_deinit_soc_resources(mut soc_info: *mut cam_hw_soc_info) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut soc_private: *mut cam_csid_soc_private = (((*(soc_info)).soc_private) as *mut cam_csid_soc_private);
    if (!(!(soc_private).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_deinit_soc_resources\0".as_ptr()) as *const u8), (144 as i32), ((b"Error soc_private NULL\0".as_ptr()) as *const u8));
 };
        return ((19 as i32)).wrapping_neg();
    }
    rc = cam_cpas_unregister_client((*(soc_private)).cpas_handle);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_deinit_soc_resources\0".as_ptr()) as *const u8), (150 as i32), ((b"CPAS unregistration failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
    }
    rc = cam_soc_util_release_platform_resource(soc_info);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_ife_csid_deinit_soc_resources\0".as_ptr()) as *const u8), (155 as i32), ((b"soc release platform resource fail rc: %d\0".as_ptr()) as *const u8), rc);
 };
    }
    return rc;
}

// source line 160
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_enable_soc_resources(mut soc_info: *mut cam_hw_soc_info, mut clk_level: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut soc_private: *mut cam_csid_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_csid_soc_private);
    let mut ahb_vote: cam_ahb_vote = core::mem::zeroed::<cam_ahb_vote>();
    let mut axi_vote: cam_axi_vote = core::mem::zeroed::<cam_axi_vote>();
    '__lbl_end: {
        '__lbl_stop_cpas: {
            rc = (0 as i32);
            axi_vote = { let mut __init: cam_axi_vote = core::mem::zeroed();
__init.num_paths = (0 as u32);
__init };
            soc_private = (((*(soc_info)).soc_private) as *mut cam_csid_soc_private);
            (ahb_vote).r#type = (0 as u32);
            ((ahb_vote).vote).level = (((2 as i32)) as u32);
            (axi_vote).num_paths = (((1 as i32)) as u32);
            ((*((((&raw mut (axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).path_data_type = (((256 as i32)) as u32);
            ((*((((&raw mut (axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).transac_type = (((1 as i32)) as u32);
            ((*((((&raw mut (axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).camnoc_bw = (((1024 as i32)) as u64);
            ((*((((&raw mut (axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).mnoc_ab_bw = (((1024 as i32)) as u64);
            ((*((((&raw mut (axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).mnoc_ib_bw = (((1024 as i32)) as u64);
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_enable_soc_resources\0".as_ptr()) as *const u8), (183 as i32), ((b"csid camnoc_bw:%lld mnoc_ab_bw:%lld mnoc_ib_bw:%lld \0".as_ptr()) as *const u8), ((*((((&raw mut (axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).camnoc_bw, ((*((((&raw mut (axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).mnoc_ab_bw, ((*((((&raw mut (axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).mnoc_ib_bw);
 };
}
 };
            rc = cam_cpas_start((*(soc_private)).cpas_handle, (((&raw mut (ahb_vote))) as *mut cam_ahb_vote), (((&raw mut (axi_vote))) as *mut cam_axi_vote));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_enable_soc_resources\0".as_ptr()) as *const u8), (187 as i32), ((b"Error CPAS start failed\0".as_ptr()) as *const u8));
 };
                rc = ((14 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            if (!((*(soc_private)).is_ife_csid_lite)) {
                rc = cam_cpas_query_drv_enable((core::ptr::null_mut::<core::ffi::c_void>() as *mut bool), (((&raw mut (*(soc_info)).is_clk_drv_en)) as *mut bool));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_enable_soc_resources\0".as_ptr()) as *const u8), (196 as i32), ((b"Failed to query DRV enable rc:%d\0".as_ptr()) as *const u8), rc);
 };
                    break '__lbl_stop_cpas;
                }
            }
            rc = cam_soc_util_enable_platform_resource(soc_info, (((if ((((*(soc_info)).is_clk_drv_en) as i32)) != 0 { (*(soc_info)).index } else { ((((1 as i32)).wrapping_neg()) as u32) })) as i32), ((1 as i32)) != 0, clk_level, ((1 as i32)) != 0);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_enable_soc_resources\0".as_ptr()) as *const u8), (205 as i32), ((b"enable platform failed rc %d\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_stop_cpas;
            }
            return rc;
        } // label: stop_cpas
        cam_cpas_stop((*(soc_private)).cpas_handle);
    } // label: end
    return rc;
    0 as i32
}

// source line 217
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_disable_soc_resources(mut soc_info: *mut cam_hw_soc_info) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut soc_private: *mut cam_csid_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_csid_soc_private);
    if (!(!(soc_info).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_disable_soc_resources\0".as_ptr()) as *const u8), (223 as i32), ((b"Error Invalid params\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    soc_private = (((*(soc_info)).soc_private) as *mut cam_csid_soc_private);
    rc = cam_soc_util_disable_platform_resource(soc_info, (((if ((((((*(soc_info)).is_clk_drv_en) as i32)) != 0) && ((!((*(soc_private)).is_ife_csid_lite)))) { (*(soc_info)).index } else { ((((1 as i32)).wrapping_neg()) as u32) })) as i32), ((1 as i32)) != 0, ((1 as i32)) != 0);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_disable_soc_resources\0".as_ptr()) as *const u8), (232 as i32), ((b"Disable platform failed\0".as_ptr()) as *const u8));
 };
    }
    rc = cam_cpas_stop((*(soc_private)).cpas_handle);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_disable_soc_resources\0".as_ptr()) as *const u8), (236 as i32), ((b"Error CPAS stop failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    return rc;
}

// source line 243
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_enable_ife_force_clock_on(mut soc_info: *mut cam_hw_soc_info, mut cpas_ife_base_offset: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut soc_private: *mut cam_csid_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_csid_soc_private);
    let mut cpass_ife_force_clk_offset: u32 = 0 as u32;
    if (!(!(soc_info).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_enable_ife_force_clock_on\0".as_ptr()) as *const u8), (251 as i32), ((b"Error Invalid params\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    soc_private = (((*(soc_info)).soc_private) as *mut cam_csid_soc_private);
    cpass_ife_force_clk_offset = ((cpas_ife_base_offset).wrapping_add((((((4 as i32)) as u32)).wrapping_mul((*(soc_info)).index))));
    rc = cam_cpas_reg_write((*(soc_private)).cpas_handle, (0 as u32), cpass_ife_force_clk_offset, ((1 as i32)) != 0, (((1 as i32)) as u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_enable_ife_force_clock_on\0".as_ptr()) as *const u8), (263 as i32), ((b"CPASS set IFE:%d Force clock On failed\0".as_ptr()) as *const u8), (*(soc_info)).index);
 };
    } else {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_enable_ife_force_clock_on\0".as_ptr()) as *const u8), (266 as i32), ((b"CPASS set IFE:%d Force clock On\0".as_ptr()) as *const u8), (*(soc_info)).index);
 };
}
 };
    }
    return rc;
}

// source line 271
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_disable_ife_force_clock_on(mut soc_info: *mut cam_hw_soc_info, mut cpas_ife_base_offset: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut soc_private: *mut cam_csid_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_csid_soc_private);
    let mut cpass_ife_force_clk_offset: u32 = 0 as u32;
    if (!(!(soc_info).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_disable_ife_force_clock_on\0".as_ptr()) as *const u8), (279 as i32), ((b"Error Invalid params\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    soc_private = (((*(soc_info)).soc_private) as *mut cam_csid_soc_private);
    cpass_ife_force_clk_offset = ((cpas_ife_base_offset).wrapping_add((((((4 as i32)) as u32)).wrapping_mul((*(soc_info)).index))));
    rc = cam_cpas_reg_write((*(soc_private)).cpas_handle, (0 as u32), cpass_ife_force_clk_offset, ((1 as i32)) != 0, (0 as u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_disable_ife_force_clock_on\0".as_ptr()) as *const u8), (291 as i32), ((b"CPASS set IFE:%d Force clock Off failed\0".as_ptr()) as *const u8), (*(soc_info)).index);
 };
    } else {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_disable_ife_force_clock_on\0".as_ptr()) as *const u8), (294 as i32), ((b"CPASS set IFE:%d Force clock off\0".as_ptr()) as *const u8), (*(soc_info)).index);
 };
}
 };
    }
    return rc;
}

