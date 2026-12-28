// ===========================================================================
// LAYER 1: Module Core Logic — cam_sfe_soc
// Source: qcom/opensource/camera-kernel/drivers/cam_isp/isp_hw_mgr/isp_hw/sfe_hw/cam_sfe_soc.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 13
unsafe extern "C" fn cam_sfe_get_dt_properties(mut soc_info: *mut cam_hw_soc_info) -> i32 {
    let mut soc_private: *mut cam_sfe_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_soc_private);
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut num_pid: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        soc_private = (((*(soc_info)).soc_private) as *mut cam_sfe_soc_private);
        pdev = (*(soc_info)).pdev;
        num_pid = (0 as u32);
        rc = (0 as i32);
        rc = cam_soc_util_get_dt_properties(soc_info);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_get_dt_properties\0".as_ptr()) as *const u8), (22 as i32), ((b"Error get DT properties failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
            break '__lbl_end;
        }
        rc = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"rt-wrapper-base\0".as_ptr()) as *const u8), (((&raw mut (*(soc_private)).rt_wrapper_base)) as *mut u32));
        if (rc) != 0 {
            (*(soc_private)).rt_wrapper_base = (0 as u32);
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_sfe_get_dt_properties\0".as_ptr()) as *const u8), (31 as i32), ((b"rc: %d Error reading rt_wrapper_base for core_idx: %u\0".as_ptr()) as *const u8), rc, (*(soc_info)).index);
 };
}
 };
            rc = (0 as i32);
        }
        (*(soc_private)).num_pid = (0 as u32);
        num_pid = ((of_property_count_u32_elems(((((*(pdev)).dev).of_node) as *const device_node), ((b"cam_hw_pid\0".as_ptr()) as *const u8))) as u32);
        { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_get_dt_properties\0".as_ptr()) as *const u8), (37 as i32), ((b"sfe:%d pid count %d\0".as_ptr()) as *const u8), (*(soc_info)).index, num_pid);
 };
}
 };
        if ((((num_pid) <= ((0 as u32)))) || (((num_pid) > ((((4 as i32)) as u32))))) {
            break '__lbl_end;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (num_pid))) { break '__kf_loop_1; }
                of_property_read_u32_index(((((*(pdev)).dev).of_node) as *const device_node), ((b"cam_hw_pid\0".as_ptr()) as *const u8), ((i) as u32), (((((((&raw mut (*(soc_private)).pid)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32));
            }
        }
        (*(soc_private)).num_pid = num_pid;
    } // label: end
    return rc;
    0 as i32
}

// source line 51
unsafe extern "C" fn cam_sfe_request_platform_resource(mut soc_info: *mut cam_hw_soc_info, mut irq_handler_func: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, mut data: *mut core::ffi::c_void) -> i32 {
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
    rc = cam_soc_util_request_platform_resource(soc_info, irq_handler_func, (((((((&raw mut (irq_data))) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize))) as *mut *mut core::ffi::c_void));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_request_platform_resource\0".as_ptr()) as *const u8), (64 as i32), ((b"Error Request platform resource failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
    }
    return rc;
}

// source line 69
unsafe extern "C" fn cam_sfe_release_platform_resource(mut soc_info: *mut cam_hw_soc_info) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = cam_soc_util_release_platform_resource(soc_info);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_release_platform_resource\0".as_ptr()) as *const u8), (76 as i32), ((b"Error Release platform resource failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
    }
    return rc;
}

// source line 81
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sfe_init_soc_resources(mut soc_info: *mut cam_hw_soc_info, mut irq_handler_func: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, mut irq_data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut soc_private: *mut cam_sfe_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_soc_private);
    let mut cpas_register_param: cam_cpas_register_params = core::mem::zeroed::<cam_cpas_register_params>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_free_soc_private: {
        '__lbl_release_soc: {
            rc = (0 as i32);
            soc_private = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((32u64), (3264 as u32), ((b"cam_sfe_init_soc_resources\0".as_ptr()) as *const u8), (89 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((32u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((32u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_sfe_soc_private);
            if (!(!(soc_private).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            (*(soc_info)).soc_private = ((soc_private) as *mut core::ffi::c_void);
            rc = cam_cpas_get_cpas_hw_version((((&raw mut (*(soc_private)).cpas_version)) as *mut u32));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_init_soc_resources\0".as_ptr()) as *const u8), (96 as i32), ((b"Error! Invalid cpas version rc=%d\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_free_soc_private;
            }
            (*(soc_info)).hw_version = (*(soc_private)).cpas_version;
            rc = cam_sfe_get_dt_properties(soc_info);
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_init_soc_resources\0".as_ptr()) as *const u8), (103 as i32), ((b"Error Get DT properties failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_free_soc_private;
            }
            rc = cam_cpas_query_drv_enable((core::ptr::null_mut::<core::ffi::c_void>() as *mut bool), (((&raw mut (*(soc_info)).is_clk_drv_en)) as *mut bool));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_init_soc_resources\0".as_ptr()) as *const u8), (109 as i32), ((b"Failed to query DRV enable rc:%d\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_free_soc_private;
            }
            rc = cam_sfe_request_platform_resource(soc_info, irq_handler_func, irq_data);
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_init_soc_resources\0".as_ptr()) as *const u8), (117 as i32), ((b"Error Request platform resources failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_free_soc_private;
            }
            sized_strscpy((((&raw mut (cpas_register_param).identifier)) as *mut u8), ((b"sfe\0".as_ptr()) as *const u8), (((128 as i32)) as u64));
            (cpas_register_param).cell_index = (*(soc_info)).index;
            (cpas_register_param).dev = (*(soc_info)).dev;
            (cpas_register_param).cam_cpas_client_cb = (Option::<unsafe extern "C" fn(u32, *mut core::ffi::c_void, *mut cam_cpas_irq_data) -> bool>::None);
            (cpas_register_param).userdata = ((soc_info) as *mut core::ffi::c_void);
            rc = cam_cpas_register_client((((&raw mut (cpas_register_param))) as *mut cam_cpas_register_params));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_init_soc_resources\0".as_ptr()) as *const u8), (129 as i32), ((b"CPAS registration failed rc=%d\0".as_ptr()) as *const u8), rc);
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

// source line 144
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sfe_deinit_soc_resources(mut soc_info: *mut cam_hw_soc_info) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut soc_private: *mut cam_sfe_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_soc_private);
    if (!(!(soc_info).is_null())) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_deinit_soc_resources\0".as_ptr()) as *const u8), (150 as i32), ((b"Error soc_info NULL\0".as_ptr()) as *const u8));
 };
        return ((19 as i32)).wrapping_neg();
    }
    soc_private = (((*(soc_info)).soc_private) as *mut cam_sfe_soc_private);
    if (!(!(soc_private).is_null())) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_deinit_soc_resources\0".as_ptr()) as *const u8), (156 as i32), ((b"Error! soc_private NULL\0".as_ptr()) as *const u8));
 };
        return ((19 as i32)).wrapping_neg();
    }
    rc = cam_cpas_unregister_client((*(soc_private)).cpas_handle);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_deinit_soc_resources\0".as_ptr()) as *const u8), (162 as i32), ((b"CPAS unregistration failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
    }
    rc = cam_sfe_release_platform_resource(soc_info);
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_deinit_soc_resources\0".as_ptr()) as *const u8), (167 as i32), ((b"Error Release platform resources failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
    }
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((soc_private) as *const core::ffi::c_void)); } } else { { kvfree(((soc_private) as *const core::ffi::c_void)); } });
    return rc;
}

// source line 173
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sfe_enable_soc_resources(mut soc_info: *mut cam_hw_soc_info) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut soc_private: *mut cam_sfe_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_soc_private);
    let mut ahb_vote: cam_ahb_vote = core::mem::zeroed::<cam_ahb_vote>();
    let mut axi_vote: cam_axi_vote = core::mem::zeroed::<cam_axi_vote>();
    '__lbl_end: {
        '__lbl_stop_cpas: {
            rc = (0 as i32);
            axi_vote = { let mut __init: cam_axi_vote = core::mem::zeroed();
__init.num_paths = (0 as u32);
__init };
            if (!(!(soc_info).is_null())) {
                { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_enable_soc_resources\0".as_ptr()) as *const u8), (181 as i32), ((b"Error! Invalid params\0".as_ptr()) as *const u8));
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            soc_private = (((*(soc_info)).soc_private) as *mut cam_sfe_soc_private);
            (ahb_vote).r#type = (0 as u32);
            ((ahb_vote).vote).level = (((2 as i32)) as u32);
            (axi_vote).num_paths = (((1 as i32)) as u32);
            ((*((((&raw mut (axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).path_data_type = (((512 as i32)) as u32);
            ((*((((&raw mut (axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).transac_type = (((1 as i32)) as u32);
            ((*((((&raw mut (axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).camnoc_bw = (((2000000000 as i64)) as u64);
            ((*((((&raw mut (axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).mnoc_ab_bw = (((2000000000 as i64)) as u64);
            ((*((((&raw mut (axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).mnoc_ib_bw = (((2000000000 as i64)) as u64);
            rc = cam_cpas_start((*(soc_private)).cpas_handle, (((&raw mut (ahb_vote))) as *mut cam_ahb_vote), (((&raw mut (axi_vote))) as *mut cam_axi_vote));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_enable_soc_resources\0".as_ptr()) as *const u8), (199 as i32), ((b"CPAS start failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
                rc = ((14 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            rc = cam_cpas_query_drv_enable((core::ptr::null_mut::<core::ffi::c_void>() as *mut bool), (((&raw mut (*(soc_info)).is_clk_drv_en)) as *mut bool));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_sfe_enable_soc_resources\0".as_ptr()) as *const u8), (206 as i32), ((b"Failed to query DRV enable rc:%d\0".as_ptr()) as *const u8), rc);
 };
                return rc;
            }
            rc = cam_soc_util_enable_platform_resource(soc_info, (((if ((((*(soc_info)).is_clk_drv_en) as i32)) != 0 { (*(soc_info)).index } else { ((((1 as i32)).wrapping_neg()) as u32) })) as i32), ((1 as i32)) != 0, (*(soc_info)).lowest_clk_level, ((1 as i32)) != 0);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_enable_soc_resources\0".as_ptr()) as *const u8), (218 as i32), ((b"Enable platform failed rc=%d\0".as_ptr()) as *const u8), rc);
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

// source line 230
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sfe_soc_enable_clk(mut soc_info: *mut cam_hw_soc_info, mut clk_name: *const u8) -> i32 {
    return ((1 as i32)).wrapping_neg();
}

// source line 236
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sfe_soc_disable_clk(mut soc_info: *mut cam_hw_soc_info, mut clk_name: *const u8) -> i32 {
    return ((1 as i32)).wrapping_neg();
}

// source line 242
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sfe_disable_soc_resources(mut soc_info: *mut cam_hw_soc_info) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut soc_private: *mut cam_sfe_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_soc_private);
    if (!(!(soc_info).is_null())) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_disable_soc_resources\0".as_ptr()) as *const u8), (248 as i32), ((b"Invalid params\0".as_ptr()) as *const u8));
 };
        rc = ((22 as i32)).wrapping_neg();
        return rc;
    }
    soc_private = (((*(soc_info)).soc_private) as *mut cam_sfe_soc_private);
    rc = cam_soc_util_disable_platform_resource(soc_info, (((if ((((*(soc_info)).is_clk_drv_en) as i32)) != 0 { (*(soc_info)).index } else { ((((1 as i32)).wrapping_neg()) as u32) })) as i32), ((1 as i32)) != 0, ((1 as i32)) != 0);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_disable_soc_resources\0".as_ptr()) as *const u8), (258 as i32), ((b"Disable platform failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
    }
    rc = cam_cpas_stop((*(soc_private)).cpas_handle);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_disable_soc_resources\0".as_ptr()) as *const u8), (262 as i32), ((b"CPAS stop failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
    }
    return rc;
}

