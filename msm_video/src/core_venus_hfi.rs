// ===========================================================================
// LAYER 1: Module Core Logic — venus_hfi
// Source: qcom/opensource/video-driver/driver/vidc/src/venus_hfi.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_video_t34_trace_msm_v4l2_vidc_fw_load"]
    fn trace_msm_v4l2_vidc_fw_load(dummy: *mut u8);
}

// source line 45
unsafe extern "C" fn is_sync_session_cmd(mut cmd: u32) -> bool {
    return (!((!(((((cmd) == ((((16777222 as i32)) as u32)))) || (((cmd) == ((((16777220 as i32)) as u32)))))))));
}

// source line 50
unsafe extern "C" fn __fatal_error(mut fatal: bool) {
    { let mut __ret_warn_on: i32 = (((!((!(fatal))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_video_venus_hfi_11();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
}

// source line 55
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __strict_check(mut core: *mut msm_vidc_core, mut function: *const u8) -> i32 {
    let mut fatal: bool = (!(mutex_is_locked((((&raw mut (*(core)).lock)) as *mut mutex))));
    __fatal_error(fatal);
    if fatal {
        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: strict check failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), function) };
        }
    }
    return (if (((fatal) as i32)) != 0 { ((22 as i32)).wrapping_neg() } else { (0 as i32) });
}

// source line 67
unsafe extern "C" fn __is_valid_instance(mut core: *mut msm_vidc_core, mut inst: *mut msm_vidc_inst, mut func: *const u8) -> bool {
    let mut valid: bool = ((0 as i32)) != 0;
    let mut temp: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut rc: i32 = (0 as i32);
    rc = __strict_check(core, func);
    if (rc) != 0 {
        return ((0 as i32)) != 0;
    }
    {
        temp = { {
}
((((((((*((((&raw mut (*(core)).instances)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_vidc_inst = { {
}
(((((((((*(temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) }; temp = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(temp)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(core)).instances)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((temp) == (inst)) {
                valid = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    if (!(valid)) {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid inst\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), func) };
        }
    }
    return valid;
}

// source line 90
unsafe extern "C" fn __schedule_power_collapse_work(mut core: *mut msm_vidc_core) {
    if (!((((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((22 as i32)) as isize))).value) != 0)) {
        {
            if (((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: software power collapse not enabled\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
            }
        }
        return;
    }
    if (!(mod_delayed_work((*(core)).pm_workq, (((&raw mut (*(core)).pm_work)) as *mut delayed_work), msecs_to_jiffies(((((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((23 as i32)) as isize))).value) as u32))))) {
        {
            if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: power collapse already scheduled\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
            }
        }
    } else {
        {
            if (((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: power collapse scheduled for %lld ms\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((23 as i32)) as isize))).value) };
            }
        }
    }
}

// source line 106
unsafe extern "C" fn __cancel_power_collapse_work(mut core: *mut msm_vidc_core) {
    if (!((((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((22 as i32)) as isize))).value) != 0)) {
        return;
    }
    cancel_delayed_work((((&raw mut (*(core)).pm_work)) as *mut delayed_work));
}

// source line 114
unsafe extern "C" fn __flush_debug_queue(mut core: *mut msm_vidc_core, mut packet: *mut u8, mut packet_size: u32) -> i32 {
    let mut log: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut pkt: *mut hfi_debug_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_debug_header);
    let mut local_packet: bool = ((0 as i32)) != 0;
    let mut log_level_fw: u32 = msm_fw_debug;
    let mut num_pkts: i32 = (0 as i32);
    if (((!(!(packet).is_null()))) || ((!((packet_size) != 0)))) {
        packet = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vzalloc_noprof((((4096 as i32)) as u64));
    {
    }
} else {
    _res = vzalloc_noprof((((4096 as i32)) as u64));
}
_res } }) as *mut u8);
        if (!(!(packet).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: allocation failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__flush_debug_queue\0".as_ptr()) as *const u8)) };
                }
            }
            return num_pkts;
        }
        packet_size = (((4096 as i32)) as u32);
        local_packet = ((1 as i32)) != 0;
        { let __old = log_level_fw; let __nv = (__old | ((((268435456 as i32)) as u32))); log_level_fw = __nv; __nv };
    }
    '__kf_loop_1: while (!((venus_hfi_queue_dbg_read(core, ((packet) as *mut core::ffi::c_void))) != 0)) {
        pkt = ((packet) as *mut hfi_debug_header);
        { let __old = num_pkts; let __nv = (__old).wrapping_add(1); num_pkts = __nv; __old };
        if (((((*(pkt)).size) as u64)) < ((16u64))) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid pkt size %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__flush_debug_queue\0".as_ptr()) as *const u8), (*(pkt)).size) };
                }
            }
            continue '__kf_loop_1;
        }
        if (((*(pkt)).size) >= (packet_size)) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: pkt size[%d] >= packet_size[%d]\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__flush_debug_queue\0".as_ptr()) as *const u8), (*(pkt)).size, packet_size) };
                }
            }
            continue '__kf_loop_1;
        }
        (*(packet).wrapping_offset(((*(pkt)).size) as isize)) = (0 as u8);
        log = ((packet).wrapping_offset(((16u64)) as isize)).wrapping_offset(((1 as i32)) as isize);
        {
            if (((((msm_fw_debug) & (log_level_fw))) & ((((268435456 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %6s: %s\0".as_ptr()) as *const u8), ((b"fw\0".as_ptr()) as *mut u8), log) };
            }
        }
    }
    if local_packet {
        vfree(((packet) as *const core::ffi::c_void));
    }
    return num_pkts;
}

// source line 173
unsafe extern "C" fn __cmdq_write(mut core: *mut msm_vidc_core, mut pkt: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = __resume(core);
    if (rc) != 0 {
        return rc;
    }
    rc = venus_hfi_queue_cmd_write(core, pkt);
    if (!((rc) != 0)) {
        __schedule_power_collapse_work(core);
    }
    return rc;
}

// source line 188
unsafe extern "C" fn __cmdq_write_intr(mut core: *mut msm_vidc_core, mut pkt: *mut core::ffi::c_void, mut allow_intr: bool) -> i32 {
    let mut rc: i32 = __resume(core);
    if (rc) != 0 {
        return rc;
    }
    rc = venus_hfi_queue_cmd_write_intr(core, pkt, allow_intr);
    if (!((rc) != 0)) {
        __schedule_power_collapse_work(core);
    }
    return rc;
}

// source line 203
unsafe extern "C" fn __sys_set_debug(mut core: *mut msm_vidc_core, mut debug: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_exit: {
        rc = (0 as i32);
        rc = hfi_packet_sys_debug_config(core, (*(core)).packet, (*(core)).packet_size, debug);
        if (rc) != 0 {
            break '__lbl_exit;
        }
        rc = __cmdq_write(core, (((*(core)).packet) as *mut core::ffi::c_void));
        if (rc) != 0 {
            break '__lbl_exit;
        }
    } // label: exit
    if (rc) != 0 {
        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Debug mode setting to FW failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
        }
    }
    return rc;
    0 as i32
}

// source line 223
unsafe extern "C" fn __sys_set_power_control(mut core: *mut msm_vidc_core, mut enable: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(is_core_sub_state(core, (((2 as i32)) as u32)))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: skipping as power control hanfoff was not done\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__sys_set_power_control\0".as_ptr()) as *const u8)) };
            }
        }
        return rc;
    }
    if (!(core_in_valid_state(core))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid core state %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__sys_set_power_control\0".as_ptr()) as *const u8), core_state_name((*(core)).state)) };
            }
        }
        return rc;
    }
    rc = hfi_packet_sys_intraframe_powercollapse(core, (*(core)).packet, (*(core)).packet_size, ((enable) as u32));
    if (rc) != 0 {
        return rc;
    }
    rc = __cmdq_write(core, (((*(core)).packet) as *mut core::ffi::c_void));
    if (rc) != 0 {
        return rc;
    }
    rc = msm_vidc_change_core_sub_state(core, (0 as u32), (((8 as i32)) as u32), ((b"__sys_set_power_control\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        return rc;
    }
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: set hardware power control successful\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__sys_set_power_control\0".as_ptr()) as *const u8)) };
        }
    }
    return rc;
}

// source line 257
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __prepare_pc(mut core: *mut msm_vidc_core) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_err_pc_prep: {
        rc = (0 as i32);
        rc = hfi_packet_sys_pc_prep(core, (*(core)).packet, (*(core)).packet_size);
        if (rc) != 0 {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Failed to create sys pc prep pkt\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
                }
            }
            break '__lbl_err_pc_prep;
        }
        if (__cmdq_write(core, (((*(core)).packet) as *mut core::ffi::c_void))) != 0 {
            rc = ((39 as i32)).wrapping_neg();
        }
        if (rc) != 0 {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Failed to prepare venus for power off\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
            }
        }
    } // label: err_pc_prep
    return rc;
    0 as i32
}

// source line 275
unsafe extern "C" fn __power_collapse(mut core: *mut msm_vidc_core, mut force: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_skip_power_off: {
        '__lbl_exit: {
            rc = (0 as i32);
            if (!(is_core_sub_state(core, (((1 as i32)) as u32)))) {
                {
                    if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: Power already disabled\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_collapse\0".as_ptr()) as *const u8)) };
                    }
                }
                break '__lbl_exit;
            }
            if (!(core_in_valid_state(core))) {
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: Core not in init state\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_collapse\0".as_ptr()) as *const u8)) };
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            __flush_debug_queue(core, (if (!(force)) { (*(core)).packet } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8) }), (*(core)).packet_size);
            rc = (if ((((!(core).is_null()) && (!((*(core)).venus_ops).is_null()))) && (((*((*(core)).venus_ops)).prepare_pc).is_some())) { (((*((*(core)).venus_ops)).prepare_pc).unwrap_unchecked())(core) } else { (0 as i32) });
            if (rc) != 0 {
                break '__lbl_skip_power_off;
            }
            rc = __suspend(core);
            if (rc) != 0 {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Failed __suspend\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
                }
            }
        } // label: exit
        return rc;
    } // label: skip_power_off
    {
        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: skipped\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_collapse\0".as_ptr()) as *const u8)) };
        }
    }
    return ((11 as i32)).wrapping_neg();
    0 as i32
}

// source line 307
unsafe extern "C" fn __release_subcaches(mut core: *mut msm_vidc_core) -> i32 {
    let mut sinfo: *mut subcache_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut subcache_info);
    let mut buf: hfi_buffer = core::mem::zeroed::<hfi_buffer>();
    let mut cnt: u32 = (0 as u32);
    let mut rc: i32 = (0 as i32);
    if (((((msm_vidc_syscache_disable) as i32)) != 0) || ((!(is_sys_cache_present(core))))) {
        return (0 as i32);
    }
    if (!((*(core)).is_subcache_set_to_fw)) {
        {
            if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Subcaches not set to Venus\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
            }
        }
        return (0 as i32);
    }
    rc = hfi_create_header((*(core)).packet, (*(core)).packet_size, (0 as u32), { let __lp = ((&raw mut (*(core)).header_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old });
    if (rc) != 0 {
        return rc;
    }
    memset((((((&raw mut (buf))) as *mut hfi_buffer)) as *mut core::ffi::c_void), (0 as i32), (64u64));
    (buf).r#type = (((4 as i32)) as u32);
    (buf).flags = (((1 as i32)) as u32);
    {
        cnt = (*(core)).subcache_tbl_count;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_sub(1); cnt = __nv; __nv }; }
            if !(((cnt) > ((0 as u32)))) { break '__kf_loop_1; }
            sinfo = (((((*(core)).subcache_tbl).wrapping_offset((((cnt).wrapping_sub((((1 as i32)) as u32)))) as isize))) as *mut subcache_info);
            if (!((*(sinfo)).isactive)) {
                continue '__kf_loop_1;
            }
            (buf).index = (*((*(sinfo)).subcache)).slice_id;
            (buf).buffer_size = (((*((*(sinfo)).subcache)).slice_size) as u32);
            rc = hfi_create_packet((*(core)).packet, (*(core)).packet_size, (((16777225 as i32)) as u32), (0 as u32), (((5 as i32)) as u32), (0 as u32), { let __lp = ((&raw mut (*(core)).packet_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }, (((((&raw mut (buf))) as *mut hfi_buffer)) as *mut core::ffi::c_void), (((64u64)) as u32));
            if (rc) != 0 {
                return rc;
            }
        }
    }
    rc = __cmdq_write(core, (((*(core)).packet) as *mut core::ffi::c_void));
    if (rc) != 0 {
        return rc;
    }
    {
        cnt = (*(core)).subcache_tbl_count;
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_sub(1); cnt = __nv; __nv }; }
            if !(((cnt) > ((0 as u32)))) { break '__kf_loop_2; }
            sinfo = (((((*(core)).subcache_tbl).wrapping_offset((((cnt).wrapping_sub((((1 as i32)) as u32)))) as isize))) as *mut subcache_info);
            if (!((*(sinfo)).isactive)) {
                continue '__kf_loop_2;
            }
            {
                if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: release Subcache id %d size %lu done\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__release_subcaches\0".as_ptr()) as *const u8), (*((*(sinfo)).subcache)).slice_id, (*((*(sinfo)).subcache)).slice_size) };
                }
            }
        }
    }
    (*(core)).is_subcache_set_to_fw = ((0 as i32)) != 0;
    return (0 as i32);
}

// source line 371
unsafe extern "C" fn __set_subcaches(mut core: *mut msm_vidc_core) -> i32 {
    let mut sinfo: *mut subcache_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut subcache_info);
    let mut buf: hfi_buffer = core::mem::zeroed::<hfi_buffer>();
    let mut cnt: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    '__lbl_err_fail_set_subacaches: {
        cnt = (0 as u32);
        rc = (0 as i32);
        if (((((msm_vidc_syscache_disable) as i32)) != 0) || ((!(is_sys_cache_present(core))))) {
            return (0 as i32);
        }
        if (*(core)).is_subcache_set_to_fw {
            {
                if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Subcaches already set to Venus\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
                }
            }
            return (0 as i32);
        }
        rc = hfi_create_header((*(core)).packet, (*(core)).packet_size, (0 as u32), { let __lp = ((&raw mut (*(core)).header_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old });
        if (rc) != 0 {
            break '__lbl_err_fail_set_subacaches;
        }
        memset((((((&raw mut (buf))) as *mut hfi_buffer)) as *mut core::ffi::c_void), (0 as i32), (64u64));
        (buf).r#type = (((4 as i32)) as u32);
        (buf).flags = (0 as u32);
        {
            cnt = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __nv }; }
                if !(((cnt) < ((*(core)).subcache_tbl_count))) { break '__kf_loop_1; }
                sinfo = (((((*(core)).subcache_tbl).wrapping_offset((cnt) as isize))) as *mut subcache_info);
                if (!((*(sinfo)).isactive)) {
                    continue '__kf_loop_1;
                }
                (buf).index = (*((*(sinfo)).subcache)).slice_id;
                (buf).buffer_size = (((*((*(sinfo)).subcache)).slice_size) as u32);
                rc = hfi_create_packet((*(core)).packet, (*(core)).packet_size, (((16777225 as i32)) as u32), (0 as u32), (((5 as i32)) as u32), (0 as u32), { let __lp = ((&raw mut (*(core)).packet_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }, (((((&raw mut (buf))) as *mut hfi_buffer)) as *mut core::ffi::c_void), (((64u64)) as u32));
                if (rc) != 0 {
                    break '__lbl_err_fail_set_subacaches;
                }
            }
        }
        rc = __cmdq_write(core, (((*(core)).packet) as *mut core::ffi::c_void));
        if (rc) != 0 {
            break '__lbl_err_fail_set_subacaches;
        }
        {
            cnt = (0 as u32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __nv }; }
                if !(((cnt) < ((*(core)).subcache_tbl_count))) { break '__kf_loop_2; }
                sinfo = (((((*(core)).subcache_tbl).wrapping_offset((cnt) as isize))) as *mut subcache_info);
                if (!((*(sinfo)).isactive)) {
                    continue '__kf_loop_2;
                }
                {
                    if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: set Subcache id %d size %lu done\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__set_subcaches\0".as_ptr()) as *const u8), (*((*(sinfo)).subcache)).slice_id, (*((*(sinfo)).subcache)).slice_size) };
                    }
                }
            }
        }
        (*(core)).is_subcache_set_to_fw = ((1 as i32)) != 0;
        return (0 as i32);
    } // label: err_fail_set_subacaches
    (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).llcc).is_some())) { (((*((*(core)).res_ops)).llcc).unwrap_unchecked())(core, ((0 as i32)) != 0) } else { (0 as i32) });
    return rc;
    0 as i32
}

// source line 439
unsafe extern "C" fn __venus_power_off(mut core: *mut msm_vidc_core) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(is_core_sub_state(core, (((1 as i32)) as u32)))) {
        return (0 as i32);
    }
    rc = (if ((((!(core).is_null()) && (!((*(core)).venus_ops).is_null()))) && (((*((*(core)).venus_ops)).power_off).is_some())) { (((*((*(core)).venus_ops)).power_off).unwrap_unchecked())(core) } else { (0 as i32) });
    if (rc) != 0 {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Failed to power off, err: %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), rc) };
            }
        }
        return rc;
    }
    msm_vidc_change_core_sub_state(core, (((1 as i32)) as u32), (0 as u32), ((b"__venus_power_off\0".as_ptr()) as *const u8));
    return rc;
}

// source line 456
unsafe extern "C" fn __venus_power_on(mut core: *mut msm_vidc_core) -> i32 {
    let mut rc: i32 = (0 as i32);
    if is_core_sub_state(core, (((1 as i32)) as u32)) {
        return (0 as i32);
    }
    rc = (if ((((!(core).is_null()) && (!((*(core)).venus_ops).is_null()))) && (((*((*(core)).venus_ops)).power_on).is_some())) { (((*((*(core)).venus_ops)).power_on).unwrap_unchecked())(core) } else { (0 as i32) });
    if (rc) != 0 {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Failed to power on, err: %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), rc) };
            }
        }
        return rc;
    }
    rc = msm_vidc_change_core_sub_state(core, (0 as u32), (((1 as i32)) as u32), ((b"__venus_power_on\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

// source line 476
unsafe extern "C" fn __suspend(mut core: *mut msm_vidc_core) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_err_tzbsp_suspend: {
        rc = (0 as i32);
        if (!(is_core_sub_state(core, (((1 as i32)) as u32)))) {
            {
                if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Power already disabled\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
                }
            }
            return (0 as i32);
        }
        rc = __strict_check(core, ((b"__suspend\0".as_ptr()) as *const u8));
        if (rc) != 0 {
            return rc;
        }
        {
            if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Entering suspend\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
            }
        }
        rc = fw_suspend(core);
        if (rc) != 0 {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Failed to suspend video core %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), rc) };
                }
            }
            break '__lbl_err_tzbsp_suspend;
        }
        (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).llcc).is_some())) { (((*((*(core)).res_ops)).llcc).unwrap_unchecked())(core, ((0 as i32)) != 0) } else { (0 as i32) });
        __venus_power_off(core);
        {
            if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Venus power off\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
            }
        }
        return rc;
    } // label: err_tzbsp_suspend
    return rc;
    0 as i32
}

// source line 507
unsafe extern "C" fn __resume(mut core: *mut msm_vidc_core) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_err_venus_power_on: {
        '__lbl_err_set_video_state: {
            '__lbl_err_reset_core: {
                '__lbl_exit: {
                    rc = (0 as i32);
                    if is_core_sub_state(core, (((1 as i32)) as u32)) {
                        break '__lbl_exit;
                    } else {
                        if (!(core_in_valid_state(core))) {
                            {
                                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: core not in valid state\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__resume\0".as_ptr()) as *const u8)) };
                                }
                            }
                            return ((22 as i32)).wrapping_neg();
                        }
                    }
                    rc = __strict_check(core, ((b"__resume\0".as_ptr()) as *const u8));
                    if (rc) != 0 {
                        return rc;
                    }
                    {
                        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Resuming from power collapse\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
                        }
                    }
                    rc = msm_vidc_change_core_sub_state(core, (((2 as i32)) as u32), (0 as u32), ((b"__resume\0".as_ptr()) as *const u8));
                    if (rc) != 0 {
                        return rc;
                    }
                    rc = msm_vidc_change_core_sub_state(core, (((8 as i32)) as u32), (0 as u32), ((b"__resume\0".as_ptr()) as *const u8));
                    if (rc) != 0 {
                        return rc;
                    }
                    rc = __venus_power_on(core);
                    if (rc) != 0 {
                        {
                            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Failed to power on venus\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
                            }
                        }
                        break '__lbl_err_venus_power_on;
                    }
                    rc = fw_resume(core);
                    if (rc) != 0 {
                        {
                            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Failed to resume video core %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), rc) };
                            }
                        }
                        break '__lbl_err_set_video_state;
                    }
                    (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).gdsc_hw_ctrl).is_some())) { (((*((*(core)).res_ops)).gdsc_hw_ctrl).unwrap_unchecked())(core) } else { (0 as i32) });
                    rc = (if ((((!(core).is_null()) && (!((*(core)).venus_ops).is_null()))) && (((*((*(core)).venus_ops)).boot_firmware).is_some())) { (((*((*(core)).venus_ops)).boot_firmware).unwrap_unchecked())(core) } else { (0 as i32) });
                    if (rc) != 0 {
                        {
                            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Failed to reset venus core\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
                            }
                        }
                        break '__lbl_err_reset_core;
                    }
                    __sys_set_debug(core, ((msm_fw_debug) & ((((268435455 as i32)) as u32))));
                    rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).llcc).is_some())) { (((*((*(core)).res_ops)).llcc).unwrap_unchecked())(core, ((1 as i32)) != 0) } else { (0 as i32) });
                    if (rc) != 0 {
                        {
                            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Failed to activate subcache\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
                            }
                        }
                        break '__lbl_err_reset_core;
                    }
                    __set_subcaches(core);
                    rc = __sys_set_power_control(core, ((1 as i32)) != 0);
                    if (rc) != 0 {
                        {
                            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: set power control failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__resume\0".as_ptr()) as *const u8)) };
                            }
                        }
                        (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).gdsc_sw_ctrl).is_some())) { (((*((*(core)).res_ops)).gdsc_sw_ctrl).unwrap_unchecked())(core) } else { (0 as i32) });
                        rc = (0 as i32);
                    }
                    {
                        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Resumed from power collapse\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
                        }
                    }
                } // label: exit
                return rc;
            } // label: err_reset_core
            fw_suspend(core);
        } // label: err_set_video_state
        __venus_power_off(core);
    } // label: err_venus_power_on
    {
        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Failed to resume from power collapse\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
        }
    }
    return rc;
    0 as i32
}

// source line 591
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __load_fw(mut core: *mut msm_vidc_core) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_fail_power: {
        '__lbl_fail_load_fw: {
            rc = (0 as i32);
            {
                if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: loading video firmware\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__load_fw\0".as_ptr()) as *const u8)) };
                }
            }
            msm_vidc_change_core_sub_state(core, (((127 as i32)) as u32), (0 as u32), ((b"__load_fw\0".as_ptr()) as *const u8));
            trace_msm_v4l2_vidc_fw_load(((b"START\0".as_ptr()) as *mut u8));
            rc = __venus_power_on(core);
            if (rc) != 0 {
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: power on failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__load_fw\0".as_ptr()) as *const u8)) };
                    }
                }
                break '__lbl_fail_power;
            }
            rc = fw_load(core);
            if (rc) != 0 {
                break '__lbl_fail_load_fw;
            }
            (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).gdsc_hw_ctrl).is_some())) { (((*((*(core)).res_ops)).gdsc_hw_ctrl).unwrap_unchecked())(core) } else { (0 as i32) });
            trace_msm_v4l2_vidc_fw_load(((b"END\0".as_ptr()) as *mut u8));
            return rc;
        } // label: fail_load_fw
        __venus_power_off(core);
    } // label: fail_power
    trace_msm_v4l2_vidc_fw_load(((b"END\0".as_ptr()) as *mut u8));
    return rc;
    0 as i32
}

// source line 628
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __unload_fw(mut core: *mut msm_vidc_core) {
    if (!(((*(core)).fw_cookie) != 0)) {
        return;
    }
    cancel_delayed_work((((&raw mut (*(core)).pm_work)) as *mut delayed_work));
    __venus_power_off(core);
    fw_unload(core);
    msm_vidc_change_core_sub_state(core, (((127 as i32)) as u32), (0 as u32), ((b"__unload_fw\0".as_ptr()) as *const u8));
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s unloaded video firmware\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__unload_fw\0".as_ptr()) as *const u8)) };
        }
    }
}

// source line 643
#[inline(always)]
unsafe extern "C" fn find_instance(mut instances: *const *mut msm_vidc_inst, mut count: i32, mut session_id: u32) -> *mut msm_vidc_inst {
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut found: bool = ((0 as i32)) != 0;
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (count))) { break '__kf_loop_1; }
            if (((*((*(instances).wrapping_offset((i) as isize)))).session_id) == (session_id)) {
                inst = (*(instances).wrapping_offset((i) as isize));
                found = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    return (if (((found) as i32)) != 0 { inst } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst) });
}

// source line 661
unsafe extern "C" fn __process_msg_q(mut core: *mut msm_vidc_core, mut instances: *const *mut msm_vidc_inst, mut num_instances: i32) -> i32 {
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut hdr: *mut hfi_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_header);
    let mut num_pkts: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut local_inst: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
                hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_header);
                num_pkts = (0 as i32);
                rc = (0 as i32);
                memset((((*(core)).response_packet) as *mut core::ffi::c_void), (0 as i32), (((*(core)).packet_size) as u64));
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_wcond_0
            1 => {
                if (!((!((venus_hfi_queue_msg_read(core, (((*(core)).response_packet) as *mut core::ffi::c_void))) != 0)))) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                hdr = (((*(core)).response_packet) as *mut hfi_header);
                { let __old = num_pkts; let __nv = (__old).wrapping_add(1); num_pkts = __nv; __old };
                rc = validate_hdr_packet(core, hdr, ((b"__process_msg_q\0".as_ptr()) as *const u8));
                if (rc) != 0 {
                    {
                        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: hdr pkt validation failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__process_msg_q\0".as_ptr()) as *const u8)) };
                        }
                    }
                    handle_system_error(core, (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_packet));
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                if (!(((*(hdr)).session_id) != 0)) {
                    rc = handle_system_response(core, hdr);
                } else {
                    local_inst = ((0 as i32)) != 0;
                    inst = find_instance(instances, num_instances, (*(hdr)).session_id);
                    if (!(!(inst).is_null())) {
                        {
                            if (((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0 {
                                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: inst not found in cache - %#x\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__process_msg_q\0".as_ptr()) as *const u8), (*(hdr)).session_id) };
                            }
                        }
                        inst = get_inst(core, (*(hdr)).session_id);
                        if (!(!(inst).is_null())) {
                            {
                                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: Invalid inst - %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__process_msg_q\0".as_ptr()) as *const u8), (*(hdr)).session_id) };
                                }
                            }
                            rc = ((22 as i32)).wrapping_neg();
                            __kforge_lbl = 2; continue '__kforge_sm;
                        }
                        local_inst = ((1 as i32)) != 0;
                    }
                    inst_lock(inst, ((b"__process_msg_q\0".as_ptr()) as *const u8));
                    rc = handle_session_response(inst, hdr);
                    inst_unlock(inst, ((b"__process_msg_q\0".as_ptr()) as *const u8));
                    if local_inst {
                        put_inst(inst);
                    }
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: error
            2 => {
                if (rc) != 0 {
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                if (((*(core)).state) != ((((2 as i32)) as u32))) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                memset((((*(core)).response_packet) as *mut core::ffi::c_void), (0 as i32), (((*(core)).packet_size) as u64));
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_wend_0
            3 => {
                return num_pkts;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 719
unsafe extern "C" fn __response_handler(mut core: *mut msm_vidc_core) -> i32 {
    let mut instances: *mut *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut msm_vidc_inst);
    let mut max_supported_instances: i32 = 0 as i32;
    let mut dummy: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut num_instances: i32 = (0 as i32);
    let mut num_msg_pkts: i32 = (0 as i32);
    let mut num_debug_pkts: i32 = (0 as i32);
    let mut rc: i32 = (0 as i32);
    max_supported_instances = ((((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((3 as i32)) as isize))).value) as i32);
    instances = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vzalloc_noprof(((((max_supported_instances) as u64)).wrapping_mul((8u64))));
    {
    }
} else {
    _res = vzalloc_noprof(((((max_supported_instances) as u64)).wrapping_mul((8u64))));
}
_res } }) as *mut *mut msm_vidc_inst);
    if (!(!(instances).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: instances allocation failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__response_handler\0".as_ptr()) as *const u8)) };
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    if ((if ((((!(core).is_null()) && (!((*(core)).venus_ops).is_null()))) && (((*((*(core)).venus_ops)).watchdog).is_some())) { (((*((*(core)).venus_ops)).watchdog).unwrap_unchecked())(core, (*(core)).intr_status) } else { (0 as i32) })) != 0 {
        let mut pkt: hfi_packet = { let mut __init: hfi_packet = core::mem::zeroed();
__init.r#type = (((83886081 as i32)) as u32);
__init };
        core_lock(core, ((b"__response_handler\0".as_ptr()) as *const u8));
        msm_vidc_change_core_state(core, (((3 as i32)) as u32), ((b"__response_handler\0".as_ptr()) as *const u8));
        msm_vidc_change_core_sub_state(core, (0 as u32), (((32 as i32)) as u32), ((b"__response_handler\0".as_ptr()) as *const u8));
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: CPU WD error received\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__response_handler\0".as_ptr()) as *const u8)) };
            }
        }
        core_unlock(core, ((b"__response_handler\0".as_ptr()) as *const u8));
        vfree(((instances) as *const core::ffi::c_void));
        return handle_system_error(core, (((&raw mut (pkt))) as *mut hfi_packet));
    }
    core_lock(core, ((b"__response_handler\0".as_ptr()) as *const u8));
    {
        { { let __v: *mut msm_vidc_inst = { {
}
((((((((*((((&raw mut (*(core)).instances)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) }; inst = __v; __v }; { let __v: *mut msm_vidc_inst = { {
}
(((((((((*(inst)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) }; dummy = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut msm_vidc_inst = dummy; inst = __v; __v }; { let __v: *mut msm_vidc_inst = { {
}
(((((((((*(dummy)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) }; dummy = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(inst)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(core)).instances)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(!((*(inst)).packet).is_null())) {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: session not ready\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"__response_handler\0".as_ptr()) as *const u8)) };
                    }
                }
                continue '__kf_loop_1;
            }
            inst = get_inst_ref_locked(inst);
            if !(inst).is_null() {
                (*(instances).wrapping_offset(({ let __old = num_instances; let __nv = (__old).wrapping_add(1); num_instances = __nv; __old }) as isize)) = inst;
            }
        }
    }
    __schedule_power_collapse_work(core);
    core_unlock(core, ((b"__response_handler\0".as_ptr()) as *const u8));
    '__kf_loop_2: while ((1 as i32)) != 0 {
        num_msg_pkts = __process_msg_q(core, ((instances) as *const *mut msm_vidc_inst), num_instances);
        num_debug_pkts = __flush_debug_queue(core, (*(core)).response_packet, (*(core)).packet_size);
        if (((!((num_msg_pkts) != 0))) && ((!((num_debug_pkts) != 0)))) {
            break '__kf_loop_2;
        }
    }
    '__kf_loop_3: while ({ let __old = num_instances; let __nv = (__old).wrapping_sub(1); num_instances = __nv; __old }) != 0 {
        put_inst((*(instances).wrapping_offset((num_instances) as isize)));
    }
    vfree(((instances) as *const core::ffi::c_void));
    return rc;
}

// source line 784
#[unsafe(no_mangle)]
pub unsafe extern "C" fn venus_hfi_isr(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    disable_irq_nosync(((irq) as u32));
    return (((2 as i32)) as u32);
}

// source line 790
#[unsafe(no_mangle)]
pub unsafe extern "C" fn venus_hfi_isr_handler(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut num_responses: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    '__lbl_exit: {
        core = ((data) as *mut msm_vidc_core);
        num_responses = (0 as i32);
        rc = (0 as i32);
        {
            if (((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: received interrupt from hardware\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"venus_hfi_isr_handler\0".as_ptr()) as *const u8)) };
            }
        }
        if (!(!(core).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"venus_hfi_isr_handler\0".as_ptr()) as *const u8)) };
                }
            }
            return (0 as u32);
        }
        core_lock(core, ((b"venus_hfi_isr_handler\0".as_ptr()) as *const u8));
        rc = __resume(core);
        if (rc) != 0 {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: Power on failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"venus_hfi_isr_handler\0".as_ptr()) as *const u8)) };
                }
            }
            core_unlock(core, ((b"venus_hfi_isr_handler\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        (if ((((!(core).is_null()) && (!((*(core)).venus_ops).is_null()))) && (((*((*(core)).venus_ops)).clear_interrupt).is_some())) { (((*((*(core)).venus_ops)).clear_interrupt).unwrap_unchecked())(core) } else { (0 as i32) });
        core_unlock(core, ((b"venus_hfi_isr_handler\0".as_ptr()) as *const u8));
        num_responses = __response_handler(core);
        if ((num_responses) < ((0 as i32))) {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: response handler failed: %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"venus_hfi_isr_handler\0".as_ptr()) as *const u8), num_responses) };
            }
        }
    } // label: exit
    if (!(((if ((((!(core).is_null()) && (!((*(core)).venus_ops).is_null()))) && (((*((*(core)).venus_ops)).watchdog).is_some())) { (((*((*(core)).venus_ops)).watchdog).unwrap_unchecked())(core, (*(core)).intr_status) } else { (0 as i32) })) != 0)) {
        enable_irq(((irq) as u32));
    }
    return (((1 as i32)) as u32);
    0 as u32
}

// source line 823
#[unsafe(no_mangle)]
pub unsafe extern "C" fn venus_hfi_pm_work_handler(mut work: *mut work_struct) {
    let mut rc: i32 = 0 as i32;
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    '__lbl_unlock: {
        rc = (0 as i32);
        core = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((5736 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_core) };
        core_lock(core, ((b"venus_hfi_pm_work_handler\0".as_ptr()) as *const u8));
        {
            if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: try power collapse\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"venus_hfi_pm_work_handler\0".as_ptr()) as *const u8)) };
            }
        }
        if (((*(core)).skip_pc_count) >= ((((10 as i32)) as u32))) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Failed to PC for %d times\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), (*(core)).skip_pc_count) };
                }
            }
            (*(core)).skip_pc_count = (0 as u32);
            msm_vidc_change_core_state(core, (((3 as i32)) as u32), ((b"venus_hfi_pm_work_handler\0".as_ptr()) as *const u8));
            msm_vidc_change_core_sub_state(core, (0 as u32), (((64 as i32)) as u32), ((b"venus_hfi_pm_work_handler\0".as_ptr()) as *const u8));
            msm_vidc_core_deinit_locked(core, ((1 as i32)) != 0);
            break '__lbl_unlock;
        }
        if is_core_state(core, (0 as u32)) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid core state %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"venus_hfi_pm_work_handler\0".as_ptr()) as *const u8), core_state_name((*(core)).state)) };
                }
            }
            break '__lbl_unlock;
        }
        rc = __power_collapse(core, ((0 as i32)) != 0);
        match ((rc) as i128) {
            0 => '__kf_sw_1: {
                (*(core)).skip_pc_count = (0 as u32);
                __cancel_power_collapse_work(core);
                {
                    if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: power collapse successful!\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"venus_hfi_pm_work_handler\0".as_ptr()) as *const u8)) };
                    }
                }
                break '__kf_sw_1;
            },
            -16 => '__kf_sw_1: {
                (*(core)).skip_pc_count = (0 as u32);
                {
                    if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: retry PC as dsp is busy\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"venus_hfi_pm_work_handler\0".as_ptr()) as *const u8)) };
                    }
                }
                __schedule_power_collapse_work(core);
                break '__kf_sw_1;
            },
            -11 => '__kf_sw_1: {
                { let __lp = ((&raw mut (*(core)).skip_pc_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: retry power collapse (count %d)\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"venus_hfi_pm_work_handler\0".as_ptr()) as *const u8), (*(core)).skip_pc_count) };
                    }
                }
                __schedule_power_collapse_work(core);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: power collapse failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"venus_hfi_pm_work_handler\0".as_ptr()) as *const u8)) };
                    }
                }
                break '__kf_sw_1;
            },
        }
    } // label: unlock
    core_unlock(core, ((b"venus_hfi_pm_work_handler\0".as_ptr()) as *const u8));
}

// source line 883
unsafe extern "C" fn __sys_init(mut core: *mut msm_vidc_core) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = hfi_packet_sys_init(core, (*(core)).packet, (*(core)).packet_size);
    if (rc) != 0 {
        return rc;
    }
    rc = __cmdq_write(core, (((*(core)).packet) as *mut core::ffi::c_void));
    if (rc) != 0 {
        return rc;
    }
    return (0 as i32);
}

// source line 898
unsafe extern "C" fn __sys_image_version(mut core: *mut msm_vidc_core) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = hfi_packet_image_version(core, (*(core)).packet, (*(core)).packet_size);
    if (rc) != 0 {
        return rc;
    }
    rc = __cmdq_write(core, (((*(core)).packet) as *mut core::ffi::c_void));
    if (rc) != 0 {
        return rc;
    }
    return (0 as i32);
}

// source line 913
#[unsafe(no_mangle)]
pub unsafe extern "C" fn venus_hfi_core_init(mut core: *mut msm_vidc_core) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        {
            if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s(): core %pK\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"venus_hfi_core_init\0".as_ptr()) as *const u8), core) };
            }
        }
        rc = __strict_check(core, ((b"venus_hfi_core_init\0".as_ptr()) as *const u8));
        if (rc) != 0 {
            return rc;
        }
        rc = venus_hfi_queue_init(core);
        if (rc) != 0 {
            break '__lbl_error;
        }
        rc = __load_fw(core);
        if (rc) != 0 {
            break '__lbl_error;
        }
        rc = (if ((((!(core).is_null()) && (!((*(core)).venus_ops).is_null()))) && (((*((*(core)).venus_ops)).boot_firmware).is_some())) { (((*((*(core)).venus_ops)).boot_firmware).unwrap_unchecked())(core) } else { (0 as i32) });
        if (rc) != 0 {
            break '__lbl_error;
        }
        rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).llcc).is_some())) { (((*((*(core)).res_ops)).llcc).unwrap_unchecked())(core, ((1 as i32)) != 0) } else { (0 as i32) });
        if (rc) != 0 {
            break '__lbl_error;
        }
        rc = __sys_init(core);
        if (rc) != 0 {
            break '__lbl_error;
        }
        rc = __sys_image_version(core);
        if (rc) != 0 {
            break '__lbl_error;
        }
        rc = __sys_set_debug(core, ((msm_fw_debug) & ((((268435455 as i32)) as u32))));
        if (rc) != 0 {
            break '__lbl_error;
        }
        rc = __set_subcaches(core);
        if (rc) != 0 {
            break '__lbl_error;
        }
        rc = __sys_set_power_control(core, ((1 as i32)) != 0);
        if (rc) != 0 {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: set power control failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"venus_hfi_core_init\0".as_ptr()) as *const u8)) };
                }
            }
            (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).gdsc_sw_ctrl).is_some())) { (((*((*(core)).res_ops)).gdsc_sw_ctrl).unwrap_unchecked())(core) } else { (0 as i32) });
            rc = (0 as i32);
        }
        {
            if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s(): successful\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"venus_hfi_core_init\0".as_ptr()) as *const u8)) };
            }
        }
        return (0 as i32);
    } // label: error
    {
        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s(): failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"venus_hfi_core_init\0".as_ptr()) as *const u8)) };
        }
    }
    return rc;
    0 as i32
}

// source line 970
#[unsafe(no_mangle)]
pub unsafe extern "C" fn venus_hfi_core_deinit(mut core: *mut msm_vidc_core, mut force: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s(): core %pK\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"venus_hfi_core_deinit\0".as_ptr()) as *const u8), core) };
        }
    }
    rc = __strict_check(core, ((b"venus_hfi_core_deinit\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        return rc;
    }
    if is_core_state(core, (0 as u32)) {
        return (0 as i32);
    }
    __resume(core);
    __flush_debug_queue(core, (if (!(force)) { (*(core)).packet } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8) }), (*(core)).packet_size);
    __release_subcaches(core);
    (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).llcc).is_some())) { (((*((*(core)).res_ops)).llcc).unwrap_unchecked())(core, ((0 as i32)) != 0) } else { (0 as i32) });
    __unload_fw(core);
    if msm_vidc_fw_dump {
        fw_coredump(core);
    }
    return (0 as i32);
}

// source line 996
#[unsafe(no_mangle)]
pub unsafe extern "C" fn venus_hfi_noc_error_info(mut core: *mut msm_vidc_core) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_unlock: {
        rc = (0 as i32);
        if (!((((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((39 as i32)) as isize))).value) != 0)) {
            return (0 as i32);
        }
        core_lock(core, ((b"venus_hfi_noc_error_info\0".as_ptr()) as *const u8));
        if is_core_state(core, (0 as u32)) {
            break '__lbl_unlock;
        }
        rc = __resume(core);
        if (rc) != 0 {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: Power on failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"venus_hfi_noc_error_info\0".as_ptr()) as *const u8)) };
                }
            }
            break '__lbl_unlock;
        }
        (if ((((!(core).is_null()) && (!((*(core)).venus_ops).is_null()))) && (((*((*(core)).venus_ops)).noc_error_info).is_some())) { (((*((*(core)).venus_ops)).noc_error_info).unwrap_unchecked())(core) } else { (0 as i32) });
    } // label: unlock
    core_unlock(core, ((b"venus_hfi_noc_error_info\0".as_ptr()) as *const u8));
    return rc;
    0 as i32
}

// source line 1021
#[unsafe(no_mangle)]
pub unsafe extern "C" fn venus_hfi_suspend(mut core: *mut msm_vidc_core) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = __strict_check(core, ((b"venus_hfi_suspend\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        return rc;
    }
    if (!((((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((22 as i32)) as isize))).value) != 0)) {
        {
            if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Skip suspending venus\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
            }
        }
        return (0 as i32);
    }
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Suspending Venus\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
        }
    }
    rc = __power_collapse(core, ((1 as i32)) != 0);
    if (!((rc) != 0)) {
        __cancel_power_collapse_work(core);
    } else {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: Venus is busy\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"venus_hfi_suspend\0".as_ptr()) as *const u8)) };
            }
        }
        rc = ((16 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 1047
unsafe extern "C" fn venus_hfi_session_command_locked(mut inst: *mut msm_vidc_inst, mut pkt_type: u32, mut flags: u32, mut port: u32, mut session_id: u32, mut payload_type: u32, mut payload: *mut core::ffi::c_void, mut payload_size: u32, mut func: *const u8) -> i32 {
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        core = (((*(inst)).core) as *mut msm_vidc_core);
        rc = (0 as i32);
        rc = __strict_check(core, func);
        if (rc) != 0 {
            return rc;
        }
        if (((!((((((is_sync_session_cmd(pkt_type)) as i32)) != 0) && ((((__is_valid_instance(core, inst, ((b"venus_hfi_session_command_locked\0".as_ptr()) as *const u8))) as i32)) != 0))))) && ((((is_session_error(inst)) as i32)) != 0)) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: failled. Session error. cmd %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), func, pkt_type) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        if (!(!((*(inst)).packet).is_null())) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid session\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), func) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        rc = hfi_create_header((((*(inst)).packet) as *mut u8), (*(inst)).packet_size, session_id, { let __lp = ((&raw mut (*(core)).header_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old });
        if (rc) != 0 {
            break '__lbl_error;
        }
        rc = hfi_create_packet((((*(inst)).packet) as *mut u8), (*(inst)).packet_size, pkt_type, flags, payload_type, port, { let __lp = ((&raw mut (*(core)).packet_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }, payload, payload_size);
        if (rc) != 0 {
            break '__lbl_error;
        }
        rc = __cmdq_write(core, (*(inst)).packet);
        if (rc) != 0 {
            break '__lbl_error;
        }
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: command packet 0x%x posted\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), func, pkt_type) };
            }
        }
        return rc;
    } // label: error
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: create packet failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), func) };
        }
    }
    return rc;
    0 as i32
}

// source line 1106
#[unsafe(no_mangle)]
pub unsafe extern "C" fn venus_hfi_session_command(mut inst: *mut msm_vidc_inst, mut pkt_type: u32, mut flags: u32, mut port: u32, mut session_id: u32, mut payload_type: u32, mut payload: *mut core::ffi::c_void, mut payload_size: u32, mut func: *const u8) -> i32 {
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut rc: i32 = 0 as i32;
    '__lbl_unlock: {
        core = (((*(inst)).core) as *mut msm_vidc_core);
        rc = (0 as i32);
        core_lock(core, func);
        rc = venus_hfi_session_command_locked(inst, pkt_type, flags, port, session_id, payload_type, payload, payload_size, func);
        if (rc) != 0 {
            break '__lbl_unlock;
        }
    } // label: unlock
    core_unlock(core, func);
    return rc;
    0 as i32
}

// source line 1132
#[unsafe(no_mangle)]
pub unsafe extern "C" fn venus_hfi_trigger_ssr(mut core: *mut msm_vidc_core, mut r#type: u32, mut client_id: u32, mut addr: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut payload: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    '__lbl_exit: {
        rc = (0 as i32);
        rc = __resume(core);
        if (rc) != 0 {
            return rc;
        }
        (*((((&raw mut (payload))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((((client_id) << (((4 as i32)) as u32))) | (r#type));
        (*((((&raw mut (payload))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = addr;
        rc = hfi_create_header((*(core)).packet, (*(core)).packet_size, (0 as u32), { let __lp = ((&raw mut (*(core)).header_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old });
        if (rc) != 0 {
            break '__lbl_exit;
        }
        rc = hfi_create_packet((*(core)).packet, (*(core)).packet_size, (((16777229 as i32)) as u32), (((3 as i32)) as u32), (((3 as i32)) as u32), (0 as u32), { let __lp = ((&raw mut (*(core)).packet_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }, (((((&raw mut (payload))) as *mut [u32; 2])) as *mut core::ffi::c_void), (((8u64)) as u32));
        if (rc) != 0 {
            break '__lbl_exit;
        }
        rc = __cmdq_write(core, (((*(core)).packet) as *mut core::ffi::c_void));
        if (rc) != 0 {
            break '__lbl_exit;
        }
    } // label: exit
    if (rc) != 0 {
        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s(): failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"venus_hfi_trigger_ssr\0".as_ptr()) as *const u8)) };
        }
    }
    return rc;
    0 as i32
}

// source line 1180
#[unsafe(no_mangle)]
pub unsafe extern "C" fn venus_hfi_set_crc(mut core: *mut msm_vidc_core) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_exit: {
        rc = (0 as i32);
        rc = hfi_create_header((*(core)).packet, (*(core)).packet_size, (0 as u32), { let __lp = ((&raw mut (*(core)).header_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old });
        if (rc) != 0 {
            break '__lbl_exit;
        }
        if (*(core)).debug_enable_crc {
            { let __lp = ((&raw mut (*(core)).hfi_debug_config)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u32))); *__lp = __nv; __nv };
        } else {
            { let __lp = ((&raw mut (*(core)).hfi_debug_config)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((8 as i32)))) as u32))); *__lp = __nv; __nv };
        }
        rc = hfi_create_packet((*(core)).packet, (*(core)).packet_size, (((50331658 as i32)) as u32), (0 as u32), (((9 as i32)) as u32), (0 as u32), { let __lp = ((&raw mut (*(core)).packet_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }, (((((&raw mut (*(core)).hfi_debug_config)) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
        if (rc) != 0 {
            break '__lbl_exit;
        }
        rc = __cmdq_write(core, (((*(core)).packet) as *mut core::ffi::c_void));
        if (rc) != 0 {
            break '__lbl_exit;
        }
        return rc;
    } // label: exit
    if (rc) != 0 {
        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s(): failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"venus_hfi_set_crc\0".as_ptr()) as *const u8)) };
        }
    }
    return rc;
    0 as i32
}

// source line 1220
#[unsafe(no_mangle)]
pub unsafe extern "C" fn venus_hfi_trigger_stability(mut inst: *mut msm_vidc_inst, mut r#type: u32, mut client_id: u32, mut val: u32) -> i32 {
    let mut payload: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    let mut rc: i32 = (0 as i32);
    (*((((&raw mut (payload))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((((client_id) << (((4 as i32)) as u32))) | (r#type));
    (*((((&raw mut (payload))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = val;
    rc = venus_hfi_session_command(inst, (((16777230 as i32)) as u32), (((3 as i32)) as u32), (0 as u32), (*(inst)).session_id, (((3 as i32)) as u32), (((((&raw mut (payload))) as *mut [u32; 2])) as *mut core::ffi::c_void), (((8u64)) as u32), ((b"venus_hfi_trigger_stability\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

// source line 1244
#[unsafe(no_mangle)]
pub unsafe extern "C" fn venus_hfi_reserve_hardware(mut inst: *mut msm_vidc_inst, mut duration: u32) -> i32 {
    let mut payload: u32 = 0 as u32;
    let mut rc: i32 = (0 as i32);
    payload = (((if (duration) != 0 { (1 as i32) } else { (2 as i32) })) as u32);
    rc = venus_hfi_session_command(inst, (((16777231 as i32)) as u32), (0 as u32), (0 as u32), (*(inst)).session_id, (((9 as i32)) as u32), (((((&raw mut (payload))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32), ((b"venus_hfi_reserve_hardware\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

// source line 1265
#[unsafe(no_mangle)]
pub unsafe extern "C" fn venus_hfi_session_open_locked(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        __sys_set_debug((((*(inst)).core) as *mut msm_vidc_core), ((msm_fw_debug) & ((((268435455 as i32)) as u32))));
        rc = venus_hfi_session_command_locked(inst, (((16777219 as i32)) as u32), (((3 as i32)) as u32), (0 as u32), (0 as u32), (((1 as i32)) as u32), (((((&raw mut (*(inst)).session_id)) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32), ((b"venus_hfi_session_open_locked\0".as_ptr()) as *const u8));
        if (rc) != 0 {
            break '__lbl_error;
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 1289
#[unsafe(no_mangle)]
pub unsafe extern "C" fn venus_hfi_session_set_codec(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut codec: u32 = 0 as u32;
    let mut rc: i32 = (0 as i32);
    codec = get_hfi_codec(inst);
    rc = venus_hfi_session_command(inst, (((50331904 as i32)) as u32), (0 as u32), (0 as u32), (*(inst)).session_id, (((9 as i32)) as u32), (((((&raw mut (codec))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32), ((b"venus_hfi_session_set_codec\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

// source line 1310
#[unsafe(no_mangle)]
pub unsafe extern "C" fn venus_hfi_session_set_secure_mode(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut secure_mode: u32 = 0 as u32;
    let mut rc: i32 = (0 as i32);
    secure_mode = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((96 as i32)) as isize))).value) as u32);
    rc = venus_hfi_session_command(inst, (((50331906 as i32)) as u32), (0 as u32), (0 as u32), (*(inst)).session_id, (((1 as i32)) as u32), (((((&raw mut (secure_mode))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32), ((b"venus_hfi_session_set_secure_mode\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

// source line 1331
unsafe extern "C" fn venus_hfi_cache_packet(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut hdr: *mut hfi_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_header);
    let mut packet: *mut hfi_pending_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_pending_packet);
    let mut rc: i32 = (0 as i32);
    hdr = (((*(inst)).packet) as *mut hfi_header);
    if (((((*(hdr)).size) as u64)) < ((32u64))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid hdr size %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"venus_hfi_cache_packet\0".as_ptr()) as *const u8), (*(hdr)).size) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    packet = ((msm_vidc_pool_alloc(inst, (((4 as i32)) as u32))) as *mut hfi_pending_packet);
    if (!(!(packet).is_null())) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: failed to allocate pending packet\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"venus_hfi_cache_packet\0".as_ptr()) as *const u8)) };
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    INIT_LIST_HEAD((((&raw mut (*(packet)).list)) as *mut list_head));
    list_add_tail((((&raw mut (*(packet)).list)) as *mut list_head), (((&raw mut (*(inst)).pending_pkts)) as *mut list_head));
    (*(packet)).data = (((((packet) as *mut u8)).wrapping_offset(((24u64)) as isize)) as *mut core::ffi::c_void);
    if (((*(hdr)).size) > ((((1024 as i32)) as u32))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: header size %d exceeds pool packet size %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"venus_hfi_cache_packet\0".as_ptr()) as *const u8), (*(hdr)).size, (1024 as i32)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    memcpy((*(packet)).data, (((*(inst)).packet) as *const core::ffi::c_void), (((*(hdr)).size) as u64));
    return rc;
}

// source line 1363
#[unsafe(no_mangle)]
pub unsafe extern "C" fn venus_hfi_session_property(mut inst: *mut msm_vidc_inst, mut pkt_type: u32, mut flags: u32, mut port: u32, mut payload_type: u32, mut payload: *mut core::ffi::c_void, mut payload_size: u32) -> i32 {
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut rc: i32 = 0 as i32;
    '__lbl_unlock: {
        core = (((*(inst)).core) as *mut msm_vidc_core);
        rc = (0 as i32);
        core_lock(core, ((b"venus_hfi_session_property\0".as_ptr()) as *const u8));
        if is_session_error(inst) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: failled. Session error\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"venus_hfi_session_property\0".as_ptr()) as *const u8)) };
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_unlock;
        }
        if (!(!((*(inst)).packet).is_null())) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid session\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"venus_hfi_session_property\0".as_ptr()) as *const u8)) };
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_unlock;
        }
        rc = hfi_create_header((((*(inst)).packet) as *mut u8), (*(inst)).packet_size, (*(inst)).session_id, { let __lp = ((&raw mut (*(core)).header_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old });
        if (rc) != 0 {
            break '__lbl_unlock;
        }
        rc = hfi_create_packet((((*(inst)).packet) as *mut u8), (*(inst)).packet_size, pkt_type, flags, payload_type, port, { let __lp = ((&raw mut (*(core)).packet_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }, payload, payload_size);
        if (rc) != 0 {
            break '__lbl_unlock;
        }
        if (*(inst)).request {
            rc = venus_hfi_cache_packet(inst);
            break '__lbl_unlock;
        }
        rc = __cmdq_write((((*(inst)).core) as *mut msm_vidc_core), (*(inst)).packet);
        if (rc) != 0 {
            break '__lbl_unlock;
        }
    } // label: unlock
    core_unlock(core, ((b"venus_hfi_session_property\0".as_ptr()) as *const u8));
    return rc;
    0 as i32
}

// source line 1413
#[unsafe(no_mangle)]
pub unsafe extern "C" fn venus_hfi_session_close(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = venus_hfi_session_command(inst, (((16777220 as i32)) as u32), (((7 as i32)) as u32), (0 as u32), (*(inst)).session_id, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32), ((b"venus_hfi_session_close\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

// source line 1434
#[unsafe(no_mangle)]
pub unsafe extern "C" fn venus_hfi_start(mut inst: *mut msm_vidc_inst, mut port: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    if ((((port) != ((0 as u32)))) && (((port) != ((((1 as i32)) as u32))))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid port %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"venus_hfi_start\0".as_ptr()) as *const u8), port) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    rc = venus_hfi_session_command(inst, (((16777221 as i32)) as u32), (((3 as i32)) as u32), get_hfi_port(inst, port), (*(inst)).session_id, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32), ((b"venus_hfi_start\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

// source line 1459
#[unsafe(no_mangle)]
pub unsafe extern "C" fn venus_hfi_stop(mut inst: *mut msm_vidc_inst, mut port: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    if ((((port) != ((0 as u32)))) && (((port) != ((((1 as i32)) as u32))))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid port %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"venus_hfi_stop\0".as_ptr()) as *const u8), port) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    rc = venus_hfi_session_command(inst, (((16777222 as i32)) as u32), (((7 as i32)) as u32), get_hfi_port(inst, port), (*(inst)).session_id, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32), ((b"venus_hfi_stop\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

// source line 1485
#[unsafe(no_mangle)]
pub unsafe extern "C" fn venus_hfi_session_pause(mut inst: *mut msm_vidc_inst, mut port: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    if ((((port) != ((0 as u32)))) && (((port) != ((((1 as i32)) as u32))))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid port %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"venus_hfi_session_pause\0".as_ptr()) as *const u8), port) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    rc = venus_hfi_session_command(inst, (((16777233 as i32)) as u32), (((3 as i32)) as u32), get_hfi_port(inst, port), (*(inst)).session_id, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32), ((b"venus_hfi_session_pause\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

// source line 1510
#[unsafe(no_mangle)]
pub unsafe extern "C" fn venus_hfi_session_resume(mut inst: *mut msm_vidc_inst, mut port: u32, mut payload: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    if ((((port) != ((0 as u32)))) && (((port) != ((((1 as i32)) as u32))))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid port %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"venus_hfi_session_resume\0".as_ptr()) as *const u8), port) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    rc = venus_hfi_session_command(inst, (((16777224 as i32)) as u32), (((3 as i32)) as u32), get_hfi_port(inst, port), (*(inst)).session_id, (((1 as i32)) as u32), (((((&raw mut (payload))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32), ((b"venus_hfi_session_resume\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

// source line 1536
#[unsafe(no_mangle)]
pub unsafe extern "C" fn venus_hfi_session_drain(mut inst: *mut msm_vidc_inst, mut port: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    if ((port) != ((0 as u32))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid port %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"venus_hfi_session_drain\0".as_ptr()) as *const u8), port) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    rc = venus_hfi_session_command(inst, (((16777223 as i32)) as u32), (((7 as i32)) as u32), get_hfi_port(inst, port), (*(inst)).session_id, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32), ((b"venus_hfi_session_drain\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

// source line 1562
#[unsafe(no_mangle)]
pub unsafe extern "C" fn venus_hfi_queue_super_buffer(mut inst: *mut msm_vidc_inst, mut buffer: *mut msm_vidc_buffer, mut metabuf: *mut msm_vidc_buffer) -> i32 {
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut hfi_buffer: hfi_buffer = core::mem::zeroed::<hfi_buffer>();
    let mut hfi_meta_buffer: hfi_buffer = core::mem::zeroed::<hfi_buffer>();
    let mut frame_size: u32 = 0 as u32;
    let mut meta_size: u32 = 0 as u32;
    let mut batch_size: u32 = 0 as u32;
    let mut cnt: u32 = 0 as u32;
    let mut ts_delta_us: u64 = 0 as u64;
    let mut rc: i32 = 0 as i32;
    let mut __base: u32 = 0 as u32;
    let mut __rem: u32 = 0 as u32;
    let mut __base__1: u32 = 0 as u32;
    let mut __rem__2: u32 = 0 as u32;
    '__lbl_unlock: {
        core = (((*(inst)).core) as *mut msm_vidc_core);
        cnt = (0 as u32);
        rc = (0 as i32);
        core_lock(core, ((b"venus_hfi_queue_super_buffer\0".as_ptr()) as *const u8));
        if is_session_error(inst) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: failled. Session error\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"venus_hfi_queue_super_buffer\0".as_ptr()) as *const u8)) };
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_unlock;
        }
        if (!(!((*(inst)).packet).is_null())) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid session\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"venus_hfi_queue_super_buffer\0".as_ptr()) as *const u8)) };
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_unlock;
        }
        rc = get_hfi_buffer(inst, buffer, (((&raw mut (hfi_buffer))) as *mut hfi_buffer));
        if (rc) != 0 {
            break '__lbl_unlock;
        }
        if !(metabuf).is_null() {
            rc = get_hfi_buffer(inst, metabuf, (((&raw mut (hfi_meta_buffer))) as *mut hfi_buffer));
            if (rc) != 0 {
                break '__lbl_unlock;
            }
        }
        batch_size = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((104 as i32)) as isize))).value) as u32);
        frame_size = (((if ((((!(core).is_null()) && (!((*(core)).session_ops).is_null()))) && (((*((*(core)).session_ops)).buffer_size).is_some())) { (((*((*(core)).session_ops)).buffer_size).unwrap_unchecked())(inst, (((1 as i32)) as u32)) } else { (0 as i32) })) as u32);
        meta_size = (((if ((((!(core).is_null()) && (!((*(core)).session_ops).is_null()))) && (((*((*(core)).session_ops)).buffer_size).is_some())) { (((*((*(core)).session_ops)).buffer_size).unwrap_unchecked())(inst, (((3 as i32)) as u32)) } else { (0 as i32) })) as u32);
        ts_delta_us = (({ let __a: i64 = (((1000000 as i32)) as i64); let __b: i64 = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((84 as i32)) as isize))).value) >> (((16 as i32)) as u32)); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
        if ((((frame_size).wrapping_mul(batch_size))) != ((*(buffer)).buffer_size)) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid super yuv buffer. frame %u, batch %u, buffer size %u\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"venus_hfi_queue_super_buffer\0".as_ptr()) as *const u8), frame_size, batch_size, (*(buffer)).buffer_size) };
                }
            }
            break '__lbl_unlock;
        }
        if ((!(metabuf).is_null()) && (((((meta_size).wrapping_mul(batch_size))) > ((*(metabuf)).buffer_size)))) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid super meta buffer. meta %u, batch %u, buffer size %u\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"venus_hfi_queue_super_buffer\0".as_ptr()) as *const u8), meta_size, batch_size, (*(metabuf)).buffer_size) };
                }
            }
            break '__lbl_unlock;
        }
        (hfi_buffer).data_size = frame_size;
        (hfi_buffer).addr_offset = (0 as u32);
        if !(metabuf).is_null() {
            (hfi_meta_buffer).data_size = meta_size;
            (hfi_meta_buffer).addr_offset = (0 as u32);
        }
        '__kf_loop_1: while ((cnt) < (batch_size)) {
            rc = hfi_create_header((((*(inst)).packet) as *mut u8), (*(inst)).packet_size, (*(inst)).session_id, { let __lp = ((&raw mut (*(core)).header_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old });
            if (rc) != 0 {
                break '__lbl_unlock;
            }
            { let __lp = ((&raw mut (hfi_buffer).addr_offset)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((if (cnt) != 0 { frame_size } else { (0 as u32) })); *__lp = __nv; __nv };
            {
                { let mut __base: u32 = (((1000 as i64)) as u32);
let mut __rem: u32 = (({ let __a: u64 = (hfi_buffer).timestamp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
(hfi_buffer).timestamp = { let __a: u64 = (hfi_buffer).timestamp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
                { let __lp = ((&raw mut (hfi_buffer).timestamp)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((if (cnt) != 0 { ts_delta_us } else { (0 as u64) })); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (hfi_buffer).timestamp)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_mul((((1000 as i64)) as u64)); *__lp = __nv; __nv };
            }
            rc = hfi_create_packet((((*(inst)).packet) as *mut u8), (*(inst)).packet_size, (((16777225 as i32)) as u32), (((1 as i32)) as u32), (((5 as i32)) as u32), get_hfi_port_from_buffer_type(inst, (*(buffer)).r#type), { let __lp = ((&raw mut (*(core)).packet_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }, (((((&raw mut (hfi_buffer))) as *mut hfi_buffer)) as *mut core::ffi::c_void), (((64u64)) as u32));
            if (rc) != 0 {
                break '__lbl_unlock;
            }
            if !(metabuf).is_null() {
                { let __lp = ((&raw mut (hfi_meta_buffer).addr_offset)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((if (cnt) != 0 { meta_size } else { (0 as u32) })); *__lp = __nv; __nv };
                {
                    { let mut __base__1: u32 = (((1000 as i64)) as u32);
let mut __rem__2: u32 = (({ let __a: u64 = (hfi_meta_buffer).timestamp; let __b: u64 = ((__base__1) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
(hfi_meta_buffer).timestamp = { let __a: u64 = (hfi_meta_buffer).timestamp; let __b: u64 = ((__base__1) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem__2 };
                    { let __lp = ((&raw mut (hfi_meta_buffer).timestamp)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((if (cnt) != 0 { ts_delta_us } else { (0 as u64) })); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (hfi_meta_buffer).timestamp)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_mul((((1000 as i64)) as u64)); *__lp = __nv; __nv };
                }
                rc = hfi_create_packet((((*(inst)).packet) as *mut u8), (*(inst)).packet_size, (((16777225 as i32)) as u32), (((1 as i32)) as u32), (((5 as i32)) as u32), get_hfi_port_from_buffer_type(inst, (*(metabuf)).r#type), { let __lp = ((&raw mut (*(core)).packet_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }, (((((&raw mut (hfi_meta_buffer))) as *mut hfi_buffer)) as *mut core::ffi::c_void), (((64u64)) as u32));
                if (rc) != 0 {
                    break '__lbl_unlock;
                }
            }
            rc = __cmdq_write_intr((((*(inst)).core) as *mut msm_vidc_core), (*(inst)).packet, ((cnt) == (((batch_size).wrapping_sub((((1 as i32)) as u32))))));
            if (rc) != 0 {
                break '__lbl_unlock;
            }
            msm_vidc_add_buffer_stats(inst, buffer, (hfi_buffer).timestamp);
            { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old };
        }
    } // label: unlock
    core_unlock(core, ((b"venus_hfi_queue_super_buffer\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: queue super buffer failed: %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"venus_hfi_queue_super_buffer\0".as_ptr()) as *const u8), rc) };
        }
    }
    return rc;
    0 as i32
}

// source line 1684
unsafe extern "C" fn venus_hfi_add_pending_packets(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut pkt_info: *mut hfi_pending_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_pending_packet);
    let mut dummy: *mut hfi_pending_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_pending_packet);
    let mut hdr: *mut hfi_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_header);
    let mut src_hdr: *mut hfi_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_header);
    let mut src_pkt: *mut hfi_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_packet);
    let mut num_packets: i32 = (0 as i32);
    let mut rc: i32 = (0 as i32);
    hdr = (((*(inst)).packet) as *mut hfi_header);
    if (((((*(hdr)).size) as u64)) < ((32u64))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid hdr size %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"venus_hfi_add_pending_packets\0".as_ptr()) as *const u8), (*(hdr)).size) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        { { let __v: *mut hfi_pending_packet = { {
}
((((((((*((((&raw mut (*(inst)).pending_pkts)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hfi_pending_packet) }; pkt_info = __v; __v }; { let __v: *mut hfi_pending_packet = { {
}
(((((((((*(pkt_info)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hfi_pending_packet) }; dummy = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut hfi_pending_packet = dummy; pkt_info = __v; __v }; { let __v: *mut hfi_pending_packet = { {
}
(((((((((*(dummy)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hfi_pending_packet) }; dummy = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(pkt_info)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(inst)).pending_pkts)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            src_hdr = (((*(pkt_info)).data) as *mut hfi_header);
            num_packets = (((*(src_hdr)).num_packets) as i32);
            src_pkt = (((((src_hdr) as *mut u8)).wrapping_offset(((32u64)) as isize)) as *mut hfi_packet);
            '__kf_loop_2: while ((num_packets) > ((0 as i32))) {
                memcpy((((((hdr) as *mut u8)).wrapping_offset(((*(hdr)).size) as isize)) as *mut core::ffi::c_void), ((((src_pkt) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((*(src_pkt)).size) as u64));
                { let __lp = ((&raw mut (*(hdr)).num_packets)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                { let __lp = ((&raw mut (*(hdr)).size)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(src_pkt)).size); *__lp = __nv; __nv };
                { let __old = num_packets; let __nv = (__old).wrapping_sub(1); num_packets = __nv; __old };
                src_pkt = (((((src_pkt) as *mut u8)).wrapping_offset(((*(src_pkt)).size) as isize)) as *mut hfi_packet);
                if ((((((src_pkt) as *mut u8)) < (((src_hdr) as *mut u8)))) || (((((src_pkt) as *mut u8)) > ((((src_hdr) as *mut u8)).wrapping_offset(((*(hdr)).size) as isize))))) {
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid packet address\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"venus_hfi_add_pending_packets\0".as_ptr()) as *const u8)) };
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                }
            }
            list_del((((&raw mut (*(pkt_info)).list)) as *mut list_head));
            msm_vidc_pool_free(inst, ((pkt_info) as *mut core::ffi::c_void));
        }
    }
    return rc;
}

// source line 1720
#[unsafe(no_mangle)]
pub unsafe extern "C" fn venus_hfi_queue_buffer(mut inst: *mut msm_vidc_inst, mut buffer: *mut msm_vidc_buffer, mut metabuf: *mut msm_vidc_buffer) -> i32 {
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut hfi_buffer: hfi_buffer = core::mem::zeroed::<hfi_buffer>();
    let mut hfi_meta_buffer: hfi_buffer = core::mem::zeroed::<hfi_buffer>();
    let mut rc: i32 = 0 as i32;
    '__lbl_unlock: {
        core = (((*(inst)).core) as *mut msm_vidc_core);
        rc = (0 as i32);
        core_lock(core, ((b"venus_hfi_queue_buffer\0".as_ptr()) as *const u8));
        if is_session_error(inst) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: failled. Session error\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"venus_hfi_queue_buffer\0".as_ptr()) as *const u8)) };
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_unlock;
        }
        if (!(!((*(inst)).packet).is_null())) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid session\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"venus_hfi_queue_buffer\0".as_ptr()) as *const u8)) };
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_unlock;
        }
        rc = get_hfi_buffer(inst, buffer, (((&raw mut (hfi_buffer))) as *mut hfi_buffer));
        if (rc) != 0 {
            break '__lbl_unlock;
        }
        rc = hfi_create_header((((*(inst)).packet) as *mut u8), (*(inst)).packet_size, (*(inst)).session_id, { let __lp = ((&raw mut (*(core)).header_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old });
        if (rc) != 0 {
            break '__lbl_unlock;
        }
        rc = hfi_create_packet((((*(inst)).packet) as *mut u8), (*(inst)).packet_size, (((16777225 as i32)) as u32), (((1 as i32)) as u32), (((5 as i32)) as u32), get_hfi_port_from_buffer_type(inst, (*(buffer)).r#type), { let __lp = ((&raw mut (*(core)).packet_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }, (((((&raw mut (hfi_buffer))) as *mut hfi_buffer)) as *mut core::ffi::c_void), (((64u64)) as u32));
        if (rc) != 0 {
            break '__lbl_unlock;
        }
        if !(metabuf).is_null() {
            rc = get_hfi_buffer(inst, metabuf, (((&raw mut (hfi_meta_buffer))) as *mut hfi_buffer));
            if (rc) != 0 {
                break '__lbl_unlock;
            }
            rc = hfi_create_packet((((*(inst)).packet) as *mut u8), (*(inst)).packet_size, (((16777225 as i32)) as u32), (((1 as i32)) as u32), (((5 as i32)) as u32), get_hfi_port_from_buffer_type(inst, (*(metabuf)).r#type), { let __lp = ((&raw mut (*(core)).packet_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }, (((((&raw mut (hfi_meta_buffer))) as *mut hfi_buffer)) as *mut core::ffi::c_void), (((64u64)) as u32));
            if (rc) != 0 {
                break '__lbl_unlock;
            }
        }
        if (((((is_meta_rx_inp_enabled(inst, (((7 as i32)) as u32))) as i32)) != 0) && ((((is_output_buffer((*(buffer)).r#type)) as i32)) != 0)) {
            if (!(((*(buffer)).fence_id) != 0)) {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: fence id cannot be 0\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"venus_hfi_queue_buffer\0".as_ptr()) as *const u8)) };
                    }
                }
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_unlock;
            }
            rc = hfi_create_packet((((*(inst)).packet) as *mut u8), (*(inst)).packet_size, (((50332043 as i32)) as u32), (0 as u32), (((3 as i32)) as u32), (((2 as i32)) as u32), { let __lp = ((&raw mut (*(core)).packet_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }, (((((&raw mut (*(buffer)).fence_id)) as *mut u64)) as *mut core::ffi::c_void), (((8u64)) as u32));
            if (rc) != 0 {
                break '__lbl_unlock;
            }
        }
        rc = venus_hfi_add_pending_packets(inst);
        if (rc) != 0 {
            break '__lbl_unlock;
        }
        rc = __cmdq_write((((*(inst)).core) as *mut msm_vidc_core), (*(inst)).packet);
        if (rc) != 0 {
            break '__lbl_unlock;
        }
        msm_vidc_add_buffer_stats(inst, buffer, (hfi_buffer).timestamp);
    } // label: unlock
    core_unlock(core, ((b"venus_hfi_queue_buffer\0".as_ptr()) as *const u8));
    return rc;
    0 as i32
}

// source line 1814
#[unsafe(no_mangle)]
pub unsafe extern "C" fn venus_hfi_release_buffer(mut inst: *mut msm_vidc_inst, mut buffer: *mut msm_vidc_buffer) -> i32 {
    let mut hfi_buffer: hfi_buffer = core::mem::zeroed::<hfi_buffer>();
    let mut rc: i32 = (0 as i32);
    if (!(!(buffer).is_null())) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"venus_hfi_release_buffer\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    rc = get_hfi_buffer(inst, buffer, (((&raw mut (hfi_buffer))) as *mut hfi_buffer));
    if (rc) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    { let __lp = ((&raw mut (hfi_buffer).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
    rc = venus_hfi_session_command(inst, (((16777225 as i32)) as u32), (((3 as i32)) as u32), get_hfi_port_from_buffer_type(inst, (*(buffer)).r#type), (*(inst)).session_id, (((5 as i32)) as u32), (((((&raw mut (hfi_buffer))) as *mut hfi_buffer)) as *mut core::ffi::c_void), (((64u64)) as u32), ((b"venus_hfi_release_buffer\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

// source line 1848
#[unsafe(no_mangle)]
pub unsafe extern "C" fn venus_hfi_scale_clocks(mut inst: *mut msm_vidc_inst, mut freq: u64) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    '__lbl_exit: {
        rc = (0 as i32);
        core = (((*(inst)).core) as *mut msm_vidc_core);
        core_lock(core, ((b"venus_hfi_scale_clocks\0".as_ptr()) as *const u8));
        rc = __resume(core);
        if (rc) != 0 {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: Resume from power collapse failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"venus_hfi_scale_clocks\0".as_ptr()) as *const u8)) };
                }
            }
            break '__lbl_exit;
        }
        rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).set_clks).is_some())) { (((*((*(core)).res_ops)).set_clks).unwrap_unchecked())(core, freq) } else { (0 as i32) });
        if (rc) != 0 {
            break '__lbl_exit;
        }
    } // label: exit
    core_unlock(core, ((b"venus_hfi_scale_clocks\0".as_ptr()) as *const u8));
    return rc;
    0 as i32
}

// source line 1871
#[unsafe(no_mangle)]
pub unsafe extern "C" fn venus_hfi_scale_buses(mut inst: *mut msm_vidc_inst, mut bw_ddr: u64, mut bw_llcc: u64) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    '__lbl_exit: {
        rc = (0 as i32);
        core = (((*(inst)).core) as *mut msm_vidc_core);
        core_lock(core, ((b"venus_hfi_scale_buses\0".as_ptr()) as *const u8));
        rc = __resume(core);
        if (rc) != 0 {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: Resume from power collapse failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"venus_hfi_scale_buses\0".as_ptr()) as *const u8)) };
                }
            }
            break '__lbl_exit;
        }
        rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).set_bw).is_some())) { (((*((*(core)).res_ops)).set_bw).unwrap_unchecked())(core, bw_ddr, bw_llcc) } else { (0 as i32) });
        if (rc) != 0 {
            break '__lbl_exit;
        }
    } // label: exit
    core_unlock(core, ((b"venus_hfi_scale_buses\0".as_ptr()) as *const u8));
    return rc;
    0 as i32
}

// source line 1894
#[unsafe(no_mangle)]
pub unsafe extern "C" fn venus_hfi_set_ir_period(mut inst: *mut msm_vidc_inst, mut ir_type: u32, mut cap_id: u32) -> i32 {
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut ir_period: u32 = 0 as u32;
    let mut sync_frame_req: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    '__lbl_exit: {
        core = (((*(inst)).core) as *mut msm_vidc_core);
        sync_frame_req = (0 as u32);
        rc = (0 as i32);
        core_lock(core, ((b"venus_hfi_set_ir_period\0".as_ptr()) as *const u8));
        if is_session_error(inst) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: failled. Session error\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"venus_hfi_set_ir_period\0".as_ptr()) as *const u8)) };
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        if (!(!((*(inst)).packet).is_null())) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid session\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"venus_hfi_set_ir_period\0".as_ptr()) as *const u8)) };
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        ir_period = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).value) as u32);
        rc = hfi_create_header((((*(inst)).packet) as *mut u8), (*(inst)).packet_size, (*(inst)).session_id, { let __lp = ((&raw mut (*(core)).header_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old });
        if (rc) != 0 {
            break '__lbl_exit;
        }
        if (!((*(inst)).ir_enabled)) {
            (*(inst)).ir_enabled = ((if ((ir_period) > ((0 as u32))) { (1 as i32) } else { (0 as i32) })) != 0;
            if ((((((*(inst)).ir_enabled) as i32)) != 0) && ((((vb2_queue::__bf_get_streaming(((((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((1 as i32)) as isize))).vb2q) as *const vb2_queue))) as i32)) != 0)) {
                sync_frame_req = (((2 as i32)) as u32);
                rc = hfi_create_packet((((*(inst)).packet) as *mut u8), (*(inst)).packet_size, (((50331973 as i32)) as u32), (0 as u32), (((9 as i32)) as u32), msm_vidc_get_port_info(inst, (((109 as i32)) as u32)), { let __lp = ((&raw mut (*(core)).packet_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }, (((((&raw mut (sync_frame_req))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
                if (rc) != 0 {
                    break '__lbl_exit;
                }
            }
        }
        rc = hfi_create_packet((((*(inst)).packet) as *mut u8), (*(inst)).packet_size, ir_type, (0 as u32), (((1 as i32)) as u32), msm_vidc_get_port_info(inst, cap_id), { let __lp = ((&raw mut (*(core)).packet_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }, (((((&raw mut (ir_period))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
        if (rc) != 0 {
            break '__lbl_exit;
        }
        rc = __cmdq_write(core, (*(inst)).packet);
        if (rc) != 0 {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: failed to set inst->capabilities[%d] %s to fw\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"venus_hfi_set_ir_period\0".as_ptr()) as *const u8), cap_id, cap_name(cap_id)) };
                }
            }
            break '__lbl_exit;
        }
    } // label: exit
    core_unlock(core, ((b"venus_hfi_set_ir_period\0".as_ptr()) as *const u8));
    return rc;
    0 as i32
}

// source line 1962
#[unsafe(no_mangle)]
pub unsafe extern "C" fn venus_hfi_get_device_region_info(mut core: *mut msm_vidc_core, mut region: u32) -> *mut device_region_info {
    let mut dev_reg: *mut device_region_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_region_info);
    let mut r#match: *mut device_region_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_region_info);
    let mut cnt: u32 = 0 as u32;
    if (((!((region) != 0))) || (((region) >= ((((4 as i32)) as u32))))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid region %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"venus_hfi_get_device_region_info\0".as_ptr()) as *const u8), region) };
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_region_info);
    }
    {
        cnt = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __nv }; }
            if !(((cnt) < ((*(core)).device_region_tbl_count))) { break '__kf_loop_1; }
            dev_reg = (((((*(core)).device_region_tbl).wrapping_offset((cnt) as isize))) as *mut device_region_info);
            if (((*(dev_reg)).region) == (region)) {
                r#match = dev_reg;
                break '__kf_loop_1;
            }
        }
    }
    if (!(!(r#match).is_null())) {
        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: device region %d not found\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"venus_hfi_get_device_region_info\0".as_ptr()) as *const u8), region) };
        }
    }
    return r#match;
}

