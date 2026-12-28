// ===========================================================================
// LAYER 1: Module Core Logic — cam_cdm_virtual_core
// Source: qcom/opensource/camera-kernel/drivers/cam_cdm/cam_cdm_virtual_core.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_camera_c0_t31_init_completion"]
    fn init_completion(x: *mut completion);
}

// source line 29
unsafe extern "C" fn cam_virtual_cdm_work(mut work: *mut work_struct) {
    let mut payload: *mut cam_cdm_work_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_work_payload);
    let mut cdm_hw: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut core: *mut cam_cdm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm);
    payload = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_cdm_work_payload) };
    if !(payload).is_null() {
        cdm_hw = (*(payload)).hw;
        core = (((*(cdm_hw)).core_info) as *mut cam_cdm);
        cam_common_util_thread_switch_delay_detect(((b"virtual_cdm_workq\0".as_ptr()) as *mut u8), ((b"schedule\0".as_ptr()) as *const u8), ((cam_virtual_cdm_work as *const ()) as *mut core::ffi::c_void), (*(payload)).workq_scheduled_ts, (((5 as i32)) as u32));
        if ((((*(payload)).irq_status) & ((((2 as i32)) as u32)))) != 0 {
            let mut node: *mut cam_cdm_bl_cb_request_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_bl_cb_request_entry);
            { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_virtual_cdm_work\0".as_ptr()) as *const u8), (49 as i32), ((b"CDM HW Gen/inline IRQ with data=%x\0".as_ptr()) as *const u8), (*(payload)).irq_data);
 };
}
 };
            mutex_lock((((&raw mut (*(cdm_hw)).hw_mutex)) as *mut mutex));
            node = cam_cdm_find_request_by_bl_tag((*(payload)).irq_data, (((&raw mut (*(core)).bl_request_list)) as *mut list_head));
            if !(node).is_null() {
                if (((*(node)).request_type) == ((((1 as i32)) as u32))) {
                    cam_cdm_notify_clients(cdm_hw, (0 as u32), ((node) as *mut core::ffi::c_void));
                } else {
                    if (((*(node)).request_type) == ((((2 as i32)) as u32))) {
                        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_virtual_cdm_work\0".as_ptr()) as *const u8), (63 as i32), ((b"Invalid node=%pK %d\0".as_ptr()) as *const u8), node, (*(node)).request_type);
 };
                    }
                }
                list_del_init((((&raw mut (*(node)).entry)) as *mut list_head));
                (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((node) as *const core::ffi::c_void)); } } else { { kvfree(((node) as *const core::ffi::c_void)); } });
            } else {
                { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_virtual_cdm_work\0".as_ptr()) as *const u8), (68 as i32), ((b"Invalid node for inline irq\0".as_ptr()) as *const u8));
 };
            }
            mutex_unlock((((&raw mut (*(cdm_hw)).hw_mutex)) as *mut mutex));
        }
        if ((((*(payload)).irq_status) & ((((1 as i32)) as u32)))) != 0 {
            { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_virtual_cdm_work\0".as_ptr()) as *const u8), (73 as i32), ((b"CDM HW reset done IRQ\0".as_ptr()) as *const u8));
 };
}
 };
            complete((((&raw mut (*(core)).reset_complete)) as *mut completion));
        }
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((payload) as *const core::ffi::c_void)); } } else { { kvfree(((payload) as *const core::ffi::c_void)); } });
    }
}

// source line 81
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_virtual_cdm_submit_bl(mut cdm_hw: *mut cam_hw_info, mut req: *mut cam_cdm_hw_intf_cmd_submit_bl, mut client: *mut cam_cdm_client) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut cdm_cmd: *mut cam_cdm_bl_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_bl_request);
    let mut core: *mut cam_cdm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm);
    let mut vaddr_ptr: u64 = 0 as u64;
    let mut len: u64 = 0 as u64;
    let mut payload: *mut cam_cdm_work_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_work_payload);
    let mut node: *mut cam_cdm_bl_cb_request_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_bl_cb_request_entry);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_err: {
        '__lbl_put_cpu_buf: {
            rc = ((22 as i32)).wrapping_neg();
            cdm_cmd = (*(req)).data;
            core = (((*(cdm_hw)).core_info) as *mut cam_cdm);
            mutex_lock((((&raw mut (*(client)).lock)) as *mut mutex));
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*((*(req)).data)).cmd_arrary_count))) { break '__kf_loop_1; }
                    vaddr_ptr = (0 as u64);
                    len = (0 as u64);
                    if (((!((((*((((&raw mut (*(cdm_cmd)).cmd_flex)) as *mut cam_cdm_bl_cmd)).wrapping_offset((i) as isize))).len) != 0))) && (((((*((((&raw mut (*(cdm_cmd)).cmd_flex)) as *mut cam_cdm_bl_cmd)).wrapping_offset((i) as isize))).len) > ((((1048576 as i32)) as u32))))) {
                        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_virtual_cdm_submit_bl\0".as_ptr()) as *const u8), (99 as i32), ((b"len(%d) is invalid count=%d total cnt=%d\0".as_ptr()) as *const u8), ((*((((&raw mut (*(cdm_cmd)).cmd_flex)) as *mut cam_cdm_bl_cmd)).wrapping_offset((i) as isize))).len, i, (*((*(req)).data)).cmd_arrary_count);
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__kf_loop_1;
                    }
                    if (((*((*(req)).data)).r#type) == ((0 as u32))) {
                        rc = cam_mem_get_cpu_buf((((*((((&raw mut (*(cdm_cmd)).cmd_flex)) as *mut cam_cdm_bl_cmd)).wrapping_offset((i) as isize))).bl_addr).mem_handle, (((&raw mut (vaddr_ptr))) as *mut u64), (((&raw mut (len))) as *mut u64));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_virtual_cdm_submit_bl\0".as_ptr()) as *const u8), (110 as i32), ((b"Falied to get CPU addr_i[%d] req_type %d\0".as_ptr()) as *const u8), i, (*((*(req)).data)).r#type);
 };
                        }
                    } else {
                        if (((*((*(req)).data)).r#type) == ((((2 as i32)) as u32))) {
                            rc = (0 as i32);
                            vaddr_ptr = (((*((((&raw mut (*(cdm_cmd)).cmd_flex)) as *mut cam_cdm_bl_cmd)).wrapping_offset((i) as isize))).bl_addr).kernel_iova;
                            len = ((((((*((((&raw mut (*(cdm_cmd)).cmd_flex)) as *mut cam_cdm_bl_cmd)).wrapping_offset((i) as isize))).offset).wrapping_add(((*((((&raw mut (*(cdm_cmd)).cmd_flex)) as *mut cam_cdm_bl_cmd)).wrapping_offset((i) as isize))).len))) as u64);
                        } else {
                            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_virtual_cdm_submit_bl\0".as_ptr()) as *const u8), (120 as i32), ((b"Only mem hdl/Kernel va type is supported %d\0".as_ptr()) as *const u8), (*((*(req)).data)).r#type);
 };
                            rc = ((22 as i32)).wrapping_neg();
                        }
                    }
                    if (((((((!((rc) != 0))) && ((vaddr_ptr) != 0))) && ((len) != 0))) && (((len) >= (((((*((((&raw mut (*(cdm_cmd)).cmd_flex)) as *mut cam_cdm_bl_cmd)).wrapping_offset((i) as isize))).offset) as u64))))) {
                        if ((((len).wrapping_sub(((((*((((&raw mut (*(cdm_cmd)).cmd_flex)) as *mut cam_cdm_bl_cmd)).wrapping_offset((i) as isize))).offset) as u64)))) < (((((*((((&raw mut (*(cdm_cmd)).cmd_flex)) as *mut cam_cdm_bl_cmd)).wrapping_offset((i) as isize))).len) as u64))) {
                            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_virtual_cdm_submit_bl\0".as_ptr()) as *const u8), (130 as i32), ((b"Not enough buffer\0".as_ptr()) as *const u8));
 };
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_put_cpu_buf;
                        }
                        { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_virtual_cdm_submit_bl\0".as_ptr()) as *const u8), (138 as i32), ((b"hdl=%x vaddr=%pK offset=%d cmdlen=%d:%zu\0".as_ptr()) as *const u8), (((*((((&raw mut (*(cdm_cmd)).cmd_flex)) as *mut cam_cdm_bl_cmd)).wrapping_offset((i) as isize))).bl_addr).mem_handle, ((vaddr_ptr) as *mut core::ffi::c_void), ((*((((&raw mut (*(cdm_cmd)).cmd_flex)) as *mut cam_cdm_bl_cmd)).wrapping_offset((i) as isize))).offset, ((*((((&raw mut (*(cdm_cmd)).cmd_flex)) as *mut cam_cdm_bl_cmd)).wrapping_offset((i) as isize))).len, len);
 };
}
 };
                        rc = cam_cdm_util_cmd_buf_write((((&raw mut (*(client)).changebase_addr)) as *mut *mut core::ffi::c_void), (((vaddr_ptr) as *mut u32)).wrapping_offset(({ let __a: u32 = ((*((((&raw mut (*(cdm_cmd)).cmd_flex)) as *mut cam_cdm_bl_cmd)).wrapping_offset((i) as isize))).offset; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize), ((*((((&raw mut (*(cdm_cmd)).cmd_flex)) as *mut cam_cdm_bl_cmd)).wrapping_offset((i) as isize))).len, (((&raw mut ((*(client)).data).base_array)) as *mut *mut cam_soc_reg_map), ((*(client)).data).base_array_cnt, (*(core)).bl_tag);
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_virtual_cdm_submit_bl\0".as_ptr()) as *const u8), (149 as i32), ((b"write failed for cnt=%d:%d len %u\0".as_ptr()) as *const u8), i, (*((*(req)).data)).cmd_arrary_count, ((*((((&raw mut (*(cdm_cmd)).cmd_flex)) as *mut cam_cdm_bl_cmd)).wrapping_offset((i) as isize))).len);
 };
                            break '__lbl_put_cpu_buf;
                        }
                    } else {
                        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_virtual_cdm_submit_bl\0".as_ptr()) as *const u8), (156 as i32), ((b"Sanity check failed for hdl=%x len=%zu:%d\0".as_ptr()) as *const u8), (((*((((&raw mut (*(cdm_cmd)).cmd_flex)) as *mut cam_cdm_bl_cmd)).wrapping_offset((i) as isize))).bl_addr).mem_handle, len, ((*((((&raw mut (*(cdm_cmd)).cmd_flex)) as *mut cam_cdm_bl_cmd)).wrapping_offset((i) as isize))).offset);
 };
                        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_virtual_cdm_submit_bl\0".as_ptr()) as *const u8), (159 as i32), ((b"Sanity check failed for cmd_count=%d cnt=%d\0".as_ptr()) as *const u8), i, (*((*(req)).data)).cmd_arrary_count);
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_err;
                    }
                    if (!((rc) != 0)) {
                        { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_virtual_cdm_submit_bl\0".as_ptr()) as *const u8), (168 as i32), ((b"write BL success for cnt=%d with tag=%d\0".as_ptr()) as *const u8), i, (((*(core)).bl_tag) as i32));
 };
}
 };
                        if ((((((*((*(req)).data)).flag) as i32)) != 0) && (((((i) as u32)) == ((*((*(req)).data)).cmd_arrary_count)))) {
                            node = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((56u64), (3264 as u32), ((b"cam_virtual_cdm_submit_bl\0".as_ptr()) as *const u8), (174 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((56u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((56u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_cdm_bl_cb_request_entry);
                            if (!(!(node).is_null())) {
                                rc = ((12 as i32)).wrapping_neg();
                                break '__lbl_err;
                            }
                            (*(node)).request_type = (((1 as i32)) as u32);
                            (*(node)).client_hdl = (*(req)).handle;
                            (*(node)).cookie = (((*((*(req)).data)).cookie) as u32);
                            (*(node)).bl_tag = (*(core)).bl_tag;
                            (*(node)).userdata = (*((*(req)).data)).userdata;
                            mutex_lock((((&raw mut (*(cdm_hw)).hw_mutex)) as *mut mutex));
                            list_add_tail((((&raw mut (*(node)).entry)) as *mut list_head), (((&raw mut (*(core)).bl_request_list)) as *mut list_head));
                            mutex_unlock((((&raw mut (*(cdm_hw)).hw_mutex)) as *mut mutex));
                            payload = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((64u64), (2080 as u32), ((b"cam_virtual_cdm_submit_bl\0".as_ptr()) as *const u8), (191 as i32)) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = __kvmalloc_node_noprof((64u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (2336 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__1 = __kvmalloc_node_noprof((64u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (2336 as u32), ((1 as i32)).wrapping_neg());
}
_res__1 } } })) as *mut cam_cdm_work_payload);
                            if !(payload).is_null() {
                                (*(payload)).irq_status = (((2 as i32)) as u32);
                                (*(payload)).irq_data = (((*(core)).bl_tag) as u32);
                                (*(payload)).hw = cdm_hw;
                                {
                                    {
                                        __init_work((((&raw mut (*(payload)).work)) as *mut work_struct), (0 as i32));
                                        (*((((&raw mut (*(payload)).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                                        INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(payload)).work)) as *mut work_struct))).entry)) as *mut list_head));
                                        (*((((&raw mut (*(payload)).work)) as *mut work_struct))).func = Some(cam_virtual_cdm_work);
                                    }
                                }
                                (*(payload)).workq_scheduled_ts = ktime_get();
                                queue_work((*(core)).work_queue, (((&raw mut (*(payload)).work)) as *mut work_struct));
                            }
                        }
                        { let __lp = ((&raw mut (*(core)).bl_tag)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_virtual_cdm_submit_bl\0".as_ptr()) as *const u8), (207 as i32), ((b"Now commit the BL nothing for virtual\0".as_ptr()) as *const u8));
 };
}
 };
                        if (((!((rc) != 0))) && ((((((*(core)).bl_tag) as i32)) == ((63 as i32))))) {
                            (*(core)).bl_tag = (0 as u8);
                        }
                        if (((*((*(req)).data)).r#type) == ((0 as u32))) {
                            cam_mem_put_cpu_buf((((*((((&raw mut (*(cdm_cmd)).cmd_flex)) as *mut cam_cdm_bl_cmd)).wrapping_offset((i) as isize))).bl_addr).mem_handle);
                        }
                    }
                }
            }
            mutex_unlock((((&raw mut (*(client)).lock)) as *mut mutex));
            return rc;
        } // label: put_cpu_buf
        if (((*((*(req)).data)).r#type) == ((0 as u32))) {
            cam_mem_put_cpu_buf((((*((((&raw mut (*(cdm_cmd)).cmd_flex)) as *mut cam_cdm_bl_cmd)).wrapping_offset((i) as isize))).bl_addr).mem_handle);
        }
    } // label: err
    mutex_unlock((((&raw mut (*(client)).lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 229
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_virtual_cdm_probe(mut pdev: *mut platform_device) -> i32 {
    let mut cdm_hw: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut cdm_hw_intf: *mut cam_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    let mut cdm_core: *mut cam_cdm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm);
    let mut soc_private: *mut cam_cdm_private_dt_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_private_dt_data);
    let mut rc: i32 = 0 as i32;
    let mut cpas_parms: cam_cpas_register_params = core::mem::zeroed::<cam_cpas_register_params>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__7: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    let mut _old__8: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _wq: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_soc_load_failed: {
        '__lbl_cpas_registration_failed: {
            '__lbl_intf_registration_failed: {
                cdm_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
                cdm_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
                cdm_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm);
                soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_private_dt_data);
                cdm_hw_intf = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((120u64), (3264 as u32), ((b"cam_virtual_cdm_probe\0".as_ptr()) as *const u8), (238 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((120u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((120u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_hw_intf);
                if (!(!(cdm_hw_intf).is_null())) {
                    return ((12 as i32)).wrapping_neg();
                }
                cdm_hw = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((3408u64), (3264 as u32), ((b"cam_virtual_cdm_probe\0".as_ptr()) as *const u8), (242 as i32)) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = __kvmalloc_node_noprof((3408u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__1 = __kvmalloc_node_noprof((3408u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__1 } } })) as *mut cam_hw_info);
                if (!(!(cdm_hw).is_null())) {
                    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((cdm_hw_intf) as *const core::ffi::c_void)); } } else { { kvfree(((cdm_hw_intf) as *const core::ffi::c_void)); } });
                    return ((12 as i32)).wrapping_neg();
                }
                (*(cdm_hw)).core_info = (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((4784u64), (3264 as u32), ((b"cam_virtual_cdm_probe\0".as_ptr()) as *const u8), (248 as i32)) } else { { { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = __kvmalloc_node_noprof((4784u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__3 = __kvmalloc_node_noprof((4784u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__3 } } });
                if (!(!((*(cdm_hw)).core_info).is_null())) {
                    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((cdm_hw) as *const core::ffi::c_void)); } } else { { kvfree(((cdm_hw) as *const core::ffi::c_void)); } });
                    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((cdm_hw_intf) as *const core::ffi::c_void)); } } else { { kvfree(((cdm_hw_intf) as *const core::ffi::c_void)); } });
                    return ((12 as i32)).wrapping_neg();
                }
                (*(cdm_hw)).hw_state = (0 as u32);
                ((*(cdm_hw)).soc_info).pdev = pdev;
                (*(cdm_hw_intf)).hw_type = (0 as u32);
                ((*(cdm_hw)).soc_info).soc_private = (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((2080u64), (3264 as u32), ((b"cam_virtual_cdm_probe\0".as_ptr()) as *const u8), (258 as i32)) } else { { { let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__5 = __kvmalloc_node_noprof((2080u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__5 = __kvmalloc_node_noprof((2080u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__5 } } });
                if (!(!(((*(cdm_hw)).soc_info).soc_private).is_null())) {
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_soc_load_failed;
                }
                rc = cam_cdm_soc_load_dt_private(pdev, ((((*(cdm_hw)).soc_info).soc_private) as *mut cam_cdm_private_dt_data));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_virtual_cdm_probe\0".as_ptr()) as *const u8), (266 as i32), ((b"Failed to load CDM dt private data\0".as_ptr()) as *const u8));
 };
                    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*(cdm_hw)).soc_info).soc_private) as *const core::ffi::c_void)); } } else { { kvfree(((((*(cdm_hw)).soc_info).soc_private) as *const core::ffi::c_void)); } });
                    ((*(cdm_hw)).soc_info).soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                    break '__lbl_soc_load_failed;
                }
                cdm_core = (((*(cdm_hw)).core_info) as *mut cam_cdm);
                soc_private = ((((*(cdm_hw)).soc_info).soc_private) as *mut cam_cdm_private_dt_data);
                if (((((*(soc_private)).dt_cdm_shared) as i32)) == ((1 as i32))) {
                    (*(cdm_core)).flags = (0 as u32);
                } else {
                    (*(cdm_core)).flags = (((1 as i32)) as u32);
                }
                (*(cdm_core)).bl_tag = (0 as u8);
                INIT_LIST_HEAD((((&raw mut (*(cdm_core)).bl_request_list)) as *mut list_head));
                init_completion((((&raw mut (*(cdm_core)).reset_complete)) as *mut completion));
                (*(cdm_hw_intf)).hw_priv = ((cdm_hw) as *mut core::ffi::c_void);
                ((*(cdm_hw_intf)).hw_ops).get_hw_caps = Some(cam_cdm_get_caps);
                ((*(cdm_hw_intf)).hw_ops).init = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, u32) -> i32>::None);
                ((*(cdm_hw_intf)).hw_ops).deinit = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, u32) -> i32>::None);
                ((*(cdm_hw_intf)).hw_ops).start = Some(cam_cdm_stream_start);
                ((*(cdm_hw_intf)).hw_ops).stop = Some(cam_cdm_stream_stop);
                ((*(cdm_hw_intf)).hw_ops).read = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, u32) -> i32>::None);
                ((*(cdm_hw_intf)).hw_ops).write = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, u32) -> i32>::None);
                ((*(cdm_hw_intf)).hw_ops).process_cmd = Some(cam_cdm_process_cmd);
                { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_virtual_cdm_probe\0".as_ptr()) as *const u8), (294 as i32), ((b"type %d index %d\0".as_ptr()) as *const u8), (*(cdm_hw_intf)).hw_type, (*(cdm_hw_intf)).hw_idx);
 };
}
 };
                platform_set_drvdata(pdev, ((cdm_hw_intf) as *mut core::ffi::c_void));
                (*(cdm_hw)).open_count = (0 as u32);
                ((*(cdm_core)).iommu_hdl).non_secure = ((1 as i32)).wrapping_neg();
                ((*(cdm_core)).iommu_hdl).secure = ((1 as i32)).wrapping_neg();
                {
                    __mutex_init((((&raw mut (*(cdm_hw)).hw_mutex)) as *mut mutex), ((b"&cdm_hw->hw_mutex\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                }
                {
                    spinlock_check((((&raw mut (*(cdm_hw)).hw_lock)) as *mut spinlock));
                    (*((((&raw mut (*(cdm_hw)).hw_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
                }
                init_completion((((&raw mut (*(cdm_hw)).hw_complete)) as *mut completion));
                mutex_lock((((&raw mut (*(cdm_hw)).hw_mutex)) as *mut mutex));
                (*(cdm_core)).id = (0 as u32);
                memcpy((((((&raw mut (*(cdm_core)).name)) as *mut u8)) as *mut core::ffi::c_void), ((b"qcom,cam_virtual_cdm\0".as_ptr()) as *const core::ffi::c_void), (21u64));
                (*(cdm_core)).work_queue = { { let mut _res__7: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old__8: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__7 = alloc_workqueue_noprof((((((&raw mut (*(cdm_core)).name)) as *mut u8)) as *const u8), (((74 as i32)) as u32), (5 as i32));
    {
    }
} else {
    _res__7 = alloc_workqueue_noprof((((((&raw mut (*(cdm_core)).name)) as *mut u8)) as *const u8), (((74 as i32)) as u32), (5 as i32));
}
_res__7 } };
                (*(cdm_core)).ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_utils_ops);
                (cpas_parms).cam_cpas_client_cb = Some(cam_cdm_cpas_cb);
                (cpas_parms).cell_index = ((*(cdm_hw)).soc_info).index;
                (cpas_parms).dev = (((&raw mut (*(pdev)).dev)) as *mut device);
                (cpas_parms).userdata = ((cdm_hw_intf) as *mut core::ffi::c_void);
                sized_strscpy((((&raw mut (cpas_parms).identifier)) as *mut u8), ((b"cam-cdm-intf\0".as_ptr()) as *const u8), (((128 as i32)) as u64));
                rc = cam_cpas_register_client((((&raw mut (cpas_parms))) as *mut cam_cpas_register_params));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_virtual_cdm_probe\0".as_ptr()) as *const u8), (321 as i32), ((b"Virtual CDM CPAS registration failed\0".as_ptr()) as *const u8));
 };
                    break '__lbl_cpas_registration_failed;
                }
                { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_virtual_cdm_probe\0".as_ptr()) as *const u8), (325 as i32), ((b"CPAS registration successful handle=%d\0".as_ptr()) as *const u8), (cpas_parms).client_handle);
 };
}
 };
                (*(cdm_core)).cpas_handle = (cpas_parms).client_handle;
                { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_virtual_cdm_probe\0".as_ptr()) as *const u8), (328 as i32), ((b"CDM%d probe successful\0".as_ptr()) as *const u8), (*(cdm_hw_intf)).hw_idx);
 };
}
 };
                rc = cam_cdm_intf_register_hw_cdm(cdm_hw_intf, soc_private, (0 as u32), (((&raw mut (*(cdm_core)).index)) as *mut u32));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_virtual_cdm_probe\0".as_ptr()) as *const u8), (333 as i32), ((b"Virtual CDM Interface registration failed\0".as_ptr()) as *const u8));
 };
                    break '__lbl_intf_registration_failed;
                }
                { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_virtual_cdm_probe\0".as_ptr()) as *const u8), (337 as i32), ((b"CDM%d registered to intf successful\0".as_ptr()) as *const u8), (*(cdm_hw_intf)).hw_idx);
 };
}
 };
                mutex_unlock((((&raw mut (*(cdm_hw)).hw_mutex)) as *mut mutex));
                return (0 as i32);
            } // label: intf_registration_failed
            cam_cpas_unregister_client((*(cdm_core)).cpas_handle);
        } // label: cpas_registration_failed
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*(cdm_hw)).soc_info).soc_private) as *const core::ffi::c_void)); } } else { { kvfree(((((*(cdm_hw)).soc_info).soc_private) as *const core::ffi::c_void)); } });
        { let mut _wq: *mut workqueue_struct = (*(cdm_core)).work_queue;
__flush_workqueue(_wq);
 };
        destroy_workqueue((*(cdm_core)).work_queue);
        mutex_unlock((((&raw mut (*(cdm_hw)).hw_mutex)) as *mut mutex));
        mutex_destroy((((&raw mut (*(cdm_hw)).hw_mutex)) as *mut mutex));
    } // label: soc_load_failed
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(cdm_hw)).core_info) as *const core::ffi::c_void)); } } else { { kvfree((((*(cdm_hw)).core_info) as *const core::ffi::c_void)); } });
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((cdm_hw) as *const core::ffi::c_void)); } } else { { kvfree(((cdm_hw) as *const core::ffi::c_void)); } });
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((cdm_hw_intf) as *const core::ffi::c_void)); } } else { { kvfree(((cdm_hw_intf) as *const core::ffi::c_void)); } });
    return rc;
    0 as i32
}

// source line 356
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_virtual_cdm_remove(mut pdev: *mut platform_device) -> i32 {
    let mut cdm_hw: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut cdm_hw_intf: *mut cam_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    let mut cdm_core: *mut cam_cdm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm);
    let mut rc: i32 = ((16 as i32)).wrapping_neg();
    cdm_hw_intf = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut cam_hw_intf);
    if (!(!(cdm_hw_intf).is_null())) {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_virtual_cdm_remove\0".as_ptr()) as *const u8), (365 as i32), ((b"Failed to get dev private data\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    cdm_hw = (((*(cdm_hw_intf)).hw_priv) as *mut cam_hw_info);
    if (!(!(cdm_hw).is_null())) {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_virtual_cdm_remove\0".as_ptr()) as *const u8), (373 as i32), ((b"Failed to get virtual private data for type=%d idx=%d\0".as_ptr()) as *const u8), (*(cdm_hw_intf)).hw_type, (*(cdm_hw_intf)).hw_idx);
 };
        return rc;
    }
    cdm_core = (((*(cdm_hw)).core_info) as *mut cam_cdm);
    if (!(!(cdm_core).is_null())) {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_virtual_cdm_remove\0".as_ptr()) as *const u8), (381 as i32), ((b"Failed to get virtual core data for type=%d idx=%d\0".as_ptr()) as *const u8), (*(cdm_hw_intf)).hw_type, (*(cdm_hw_intf)).hw_idx);
 };
        return rc;
    }
    rc = cam_cpas_unregister_client((*(cdm_core)).cpas_handle);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_virtual_cdm_remove\0".as_ptr()) as *const u8), (387 as i32), ((b"CPAS unregister failed\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    rc = cam_cdm_intf_deregister_hw_cdm(cdm_hw_intf, ((((*(cdm_hw)).soc_info).soc_private) as *mut cam_cdm_private_dt_data), (0 as u32), (*(cdm_core)).index);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_virtual_cdm_remove\0".as_ptr()) as *const u8), (396 as i32), ((b"Virtual CDM Interface de-registration failed\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    { let mut _wq: *mut workqueue_struct = (*(cdm_core)).work_queue;
__flush_workqueue(_wq);
 };
    destroy_workqueue((*(cdm_core)).work_queue);
    mutex_destroy((((&raw mut (*(cdm_hw)).hw_mutex)) as *mut mutex));
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*(cdm_hw)).soc_info).soc_private) as *const core::ffi::c_void)); } } else { { kvfree(((((*(cdm_hw)).soc_info).soc_private) as *const core::ffi::c_void)); } });
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(cdm_hw)).core_info) as *const core::ffi::c_void)); } } else { { kvfree((((*(cdm_hw)).core_info) as *const core::ffi::c_void)); } });
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((cdm_hw) as *const core::ffi::c_void)); } } else { { kvfree(((cdm_hw) as *const core::ffi::c_void)); } });
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((cdm_hw_intf) as *const core::ffi::c_void)); } } else { { kvfree(((cdm_hw_intf) as *const core::ffi::c_void)); } });
    rc = (0 as i32);
    return rc;
}

