// ===========================================================================
// LAYER 1: Module Core Logic — hif_runtime_pm
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/hif_runtime_pm.c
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
    pub static mut g_hif_rtpm_ctx: hif_rtpm_ctx = unsafe { core::mem::zeroed() };
    pub static mut gp_hif_rtpm_ctx: *mut hif_rtpm_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_rtpm_ctx);
    pub static hif_rtpm_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(hif_rtpm_debugfs_open);
__init.release = Some(single_release);
__init.read = Some(seq_read);
__init.llseek = Some(seq_lseek);
__init } };
}
use __globals::g_hif_rtpm_ctx;
use __globals::gp_hif_rtpm_ctx;
use __globals::hif_rtpm_fops;

// source line 63
unsafe extern "C" fn hif_rtpm_id_to_string(mut id: u32) -> *const u8 {
    static mut strings: [*const u8; 11] = unsafe { { let mut __init: [*const u8; 11] = core::mem::zeroed();
__init[0] = ((b"HIF_RTPM_ID_RESERVED\0".as_ptr()) as *const u8);
__init[1] = ((b"HIF_RTPM_HAL_REO_CMD\0".as_ptr()) as *const u8);
__init[2] = ((b"HIF_RTPM_WMI\0".as_ptr()) as *const u8);
__init[3] = ((b"HIF_RTPM_HTT\0".as_ptr()) as *const u8);
__init[4] = ((b"HIF_RTPM_DP\0".as_ptr()) as *const u8);
__init[5] = ((b"HIF_RTPM_RING_STATS\0".as_ptr()) as *const u8);
__init[6] = ((b"HIF_RTPM_CE\0".as_ptr()) as *const u8);
__init[7] = ((b"HIF_RTPM_FORCE_WAKE\0".as_ptr()) as *const u8);
__init[8] = ((b"HIF_RTPM_ID_PM_QOS_NOTIFY\0".as_ptr()) as *const u8);
__init[9] = ((b"HIF_RTPM_ID_WIPHY_SUSPEND\0".as_ptr()) as *const u8);
__init[10] = ((b"HIF_RTPM_ID_MAX\0".as_ptr()) as *const u8);
__init } };
    return (*((((&raw mut (strings))) as *const *const u8)).wrapping_offset((id) as isize));
}

// source line 87
#[inline(always)]
unsafe extern "C" fn hif_rtpm_read_usage_count() -> i32 {
    return qdf_atomic_read((((&raw mut ((*((*(gp_hif_rtpm_ctx)).dev)).power).usage_count)) as *mut atomic_t));
}

// source line 102
unsafe extern "C" fn hif_rtpm_print(mut r#type: u32, mut index: *mut i32, mut buf: *mut core::ffi::c_void, mut fmt: *mut u8, mut __kforge_va: ...) {
    let mut args: __va_list = core::mem::zeroed::<__va_list>();
    { let __dst = ((&raw mut (args))) as *mut u8; let __sz = core::mem::size_of::<__va_list>(); if core::mem::size_of_val(&__kforge_va) == __sz { core::ptr::copy_nonoverlapping((&raw const __kforge_va) as *const u8, __dst, __sz); } else { let __src = *((&raw const __kforge_va) as *const *const u8); core::ptr::copy_nonoverlapping(__src, __dst, __sz); } };
    if ((r#type) == ((0 as u32))) {
        if !(index).is_null() {
            { let __lp = (index) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add(vscnprintf((((buf) as *mut u8)).wrapping_offset(((*(index))) as isize), (4096 as u64), ((fmt) as *const u8), args)); *__lp = __nv; __nv };
        }
    } else {
        if ((r#type) == ((((1 as i32)) as u32))) {
            seq_vprintf(((buf) as *mut seq_file), ((fmt) as *const u8), args);
        }
    }
    ();
}

// source line 123
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_rtpm_log_debug_stats(mut s: *mut core::ffi::c_void, mut r#type: u32) -> i32 {
    let mut index: i32 = (0 as i32);
    let mut client: *mut hif_rtpm_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_rtpm_client);
    let mut ctx: *mut hif_pm_runtime_lock = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_pm_runtime_lock);
    static mut autopm_state: [*const u8; 6] = unsafe { { let mut __init: [*const u8; 6] = core::mem::zeroed();
__init[0] = ((b"NONE\0".as_ptr()) as *const u8);
__init[1] = ((b"ON\0".as_ptr()) as *const u8);
__init[2] = ((b"RESUMING\0".as_ptr()) as *const u8);
__init[3] = ((b"RESUMING_LINKUP\0".as_ptr()) as *const u8);
__init[4] = ((b"SUSPENDING\0".as_ptr()) as *const u8);
__init[5] = ((b"SUSPENDED\0".as_ptr()) as *const u8);
__init } };
    let mut pm_state: i32 = qdf_atomic_read((((&raw mut (*(gp_hif_rtpm_ctx)).pm_state)) as *mut atomic_t));
    let mut i: i32 = 0 as i32;
    hif_rtpm_print(r#type, (((&raw mut (index))) as *mut i32), s, ((b"%30s: %llu\n\0".as_ptr()) as *mut u8), ((b"Current timestamp\0".as_ptr()) as *mut u8), qdf_get_log_timestamp());
    hif_rtpm_print(r#type, (((&raw mut (index))) as *mut i32), s, ((b"%30s: %s\n\0".as_ptr()) as *mut u8), ((b"Runtime PM state\0".as_ptr()) as *mut u8), (*((((&raw mut (autopm_state))) as *const *const u8)).wrapping_offset((pm_state) as isize)));
    hif_rtpm_print(r#type, (((&raw mut (index))) as *mut i32), s, ((b"%30s: %llu\n\0".as_ptr()) as *mut u8), ((b"Last Busy timestamp\0".as_ptr()) as *mut u8), ((*(gp_hif_rtpm_ctx)).stats).last_busy_ts);
    hif_rtpm_print(r#type, (((&raw mut (index))) as *mut i32), s, ((b"%30s: %llu\n\0".as_ptr()) as *mut u8), ((b"Last resume request timestamp\0".as_ptr()) as *mut u8), ((*(gp_hif_rtpm_ctx)).stats).request_resume_ts);
    hif_rtpm_print(r#type, (((&raw mut (index))) as *mut i32), s, ((b"%30s: %llu\n\0".as_ptr()) as *mut u8), ((b"Last resume request by\0".as_ptr()) as *mut u8), ((*(gp_hif_rtpm_ctx)).stats).request_resume_id);
    hif_rtpm_print(r#type, (((&raw mut (index))) as *mut i32), s, ((b"%30s: %ps\n\0".as_ptr()) as *mut u8), ((b"Last Busy Marker\0".as_ptr()) as *mut u8), ((*(gp_hif_rtpm_ctx)).stats).last_busy_marker);
    hif_rtpm_print(r#type, (((&raw mut (index))) as *mut i32), s, ((b"Rx busy marker counts:\n\0".as_ptr()) as *mut u8));
    hif_rtpm_print(r#type, (((&raw mut (index))) as *mut i32), s, ((b"%30s: %u %llu\n\0".as_ptr()) as *mut u8), hif_rtpm_id_to_string((((4 as i32)) as u32)), (*((*((((&raw mut (*(gp_hif_rtpm_ctx)).clients)) as *mut *mut hif_rtpm_client)).wrapping_offset(((4 as i32)) as isize)))).last_busy_cnt, (*((*((((&raw mut (*(gp_hif_rtpm_ctx)).clients)) as *mut *mut hif_rtpm_client)).wrapping_offset(((4 as i32)) as isize)))).last_busy_ts);
    hif_rtpm_print(r#type, (((&raw mut (index))) as *mut i32), s, ((b"%30s: %u %llu\n\0".as_ptr()) as *mut u8), hif_rtpm_id_to_string((((6 as i32)) as u32)), (*((*((((&raw mut (*(gp_hif_rtpm_ctx)).clients)) as *mut *mut hif_rtpm_client)).wrapping_offset(((6 as i32)) as isize)))).last_busy_cnt, (*((*((((&raw mut (*(gp_hif_rtpm_ctx)).clients)) as *mut *mut hif_rtpm_client)).wrapping_offset(((6 as i32)) as isize)))).last_busy_ts);
    hif_rtpm_print(r#type, (((&raw mut (index))) as *mut i32), s, ((b"%30s: %u\n\0".as_ptr()) as *mut u8), ((b"last_busy_id\0".as_ptr()) as *mut u8), ((*(gp_hif_rtpm_ctx)).stats).last_busy_id);
    if ((pm_state) == ((5 as i32))) {
        hif_rtpm_print(r#type, (((&raw mut (index))) as *mut i32), s, ((b"%30s: %llx us\n\0".as_ptr()) as *mut u8), ((b"Suspended Since\0".as_ptr()) as *mut u8), ((*(gp_hif_rtpm_ctx)).stats).suspend_ts);
    }
    hif_rtpm_print(r#type, (((&raw mut (index))) as *mut i32), s, ((b"%30s: %u\n\0".as_ptr()) as *mut u8), ((b"resume_count\0".as_ptr()) as *mut u8), ((*(gp_hif_rtpm_ctx)).stats).resume_count);
    hif_rtpm_print(r#type, (((&raw mut (index))) as *mut i32), s, ((b"%30s: %u\n\0".as_ptr()) as *mut u8), ((b"suspend_count\0".as_ptr()) as *mut u8), ((*(gp_hif_rtpm_ctx)).stats).suspend_count);
    hif_rtpm_print(r#type, (((&raw mut (index))) as *mut i32), s, ((b"%30s: %u\n\0".as_ptr()) as *mut u8), ((b"suspend_err_count\0".as_ptr()) as *mut u8), ((*(gp_hif_rtpm_ctx)).stats).suspend_err_count);
    hif_rtpm_print(r#type, (((&raw mut (index))) as *mut i32), s, ((b"%30s: %d\n\0".as_ptr()) as *mut u8), ((b"PM Usage count\0".as_ptr()) as *mut u8), hif_rtpm_read_usage_count());
    hif_rtpm_print(r#type, (((&raw mut (index))) as *mut i32), s, ((b"get  put  get-timestamp put-timestamp :DBGID_NAME\n\0".as_ptr()) as *mut u8));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((10 as i32)))) { break '__kf_loop_1; }
            client = (*((((&raw mut (*(gp_hif_rtpm_ctx)).clients)) as *mut *mut hif_rtpm_client)).wrapping_offset((i) as isize));
            if (!(!(client).is_null())) {
                continue '__kf_loop_1;
            }
            hif_rtpm_print(r#type, (((&raw mut (index))) as *mut i32), s, ((b"%-10d \0".as_ptr()) as *mut u8), qdf_atomic_read((((&raw mut (*(client)).get_count)) as *mut atomic_t)));
            hif_rtpm_print(r#type, (((&raw mut (index))) as *mut i32), s, ((b"%-10d \0".as_ptr()) as *mut u8), qdf_atomic_read((((&raw mut (*(client)).put_count)) as *mut atomic_t)));
            hif_rtpm_print(r#type, (((&raw mut (index))) as *mut i32), s, ((b"0x%-10llx \0".as_ptr()) as *mut u8), (*(client)).get_ts);
            hif_rtpm_print(r#type, (((&raw mut (index))) as *mut i32), s, ((b"0x%-10llx \0".as_ptr()) as *mut u8), (*(client)).put_ts);
            hif_rtpm_print(r#type, (((&raw mut (index))) as *mut i32), s, ((b":%-2d %-30s\n\0".as_ptr()) as *mut u8), i, hif_rtpm_id_to_string(((i) as u32)));
        }
    }
    hif_rtpm_print(r#type, (((&raw mut (index))) as *mut i32), s, ((b"\n\0".as_ptr()) as *mut u8));
    qdf_spin_lock_bh((((&raw mut (*(gp_hif_rtpm_ctx)).prevent_list_lock)) as *mut qdf_spinlock), ((b"hif_rtpm_log_debug_stats\0".as_ptr()) as *const u8));
    if (list_empty((((((&raw mut (*(gp_hif_rtpm_ctx)).prevent_list)) as *mut list_head)) as *const list_head))) != 0 {
        qdf_spin_unlock_bh((((&raw mut (*(gp_hif_rtpm_ctx)).prevent_list_lock)) as *mut qdf_spinlock));
        return index;
    }
    hif_rtpm_print(r#type, (((&raw mut (index))) as *mut i32), s, ((b"%30s: \0".as_ptr()) as *mut u8), ((b"Active Wakeup_Sources\0".as_ptr()) as *mut u8));
    {
        ctx = { {
}
((((((((*((((&raw mut (*(gp_hif_rtpm_ctx)).prevent_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hif_pm_runtime_lock) };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut hif_pm_runtime_lock = { {
}
(((((((((*(ctx)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hif_pm_runtime_lock) }; ctx = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(ctx)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(gp_hif_rtpm_ctx)).prevent_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            hif_rtpm_print(r#type, (((&raw mut (index))) as *mut i32), s, ((b"%s\0".as_ptr()) as *mut u8), (*(ctx)).name);
            hif_rtpm_print(r#type, (((&raw mut (index))) as *mut i32), s, ((b" \0".as_ptr()) as *mut u8));
        }
    }
    qdf_spin_unlock_bh((((&raw mut (*(gp_hif_rtpm_ctx)).prevent_list_lock)) as *mut qdf_spinlock));
    hif_rtpm_print(r#type, (((&raw mut (index))) as *mut i32), s, ((b"\n\0".as_ptr()) as *mut u8));
    return index;
}

// source line 222
unsafe extern "C" fn hif_rtpm_debugfs_show(mut s: *mut seq_file, mut data: *mut core::ffi::c_void) -> i32 {
    return hif_rtpm_log_debug_stats(((s) as *mut core::ffi::c_void), (((1 as i32)) as u32));
}

// source line 236
unsafe extern "C" fn hif_rtpm_debugfs_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    return single_open(file, Some(hif_rtpm_debugfs_show), (*(inode)).i_private);
}

// source line 255
unsafe extern "C" fn hif_rtpm_debugfs_create() {
    (*(gp_hif_rtpm_ctx)).pm_dentry = qdf_debugfs_create_entry(((b"cnss_runtime_pm\0".as_ptr()) as *const u8), (((256 as i32)) as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw const (hif_rtpm_fops))) as *const file_operations));
}

// source line 269
unsafe extern "C" fn hif_rtpm_debugfs_remove() {
    qdf_debugfs_remove_file((*(gp_hif_rtpm_ctx)).pm_dentry);
}

// source line 283
unsafe extern "C" fn hif_rtpm_init(mut dev: *mut device, mut delay: i32) {
    pm_runtime_set_autosuspend_delay(dev, delay);
    pm_runtime_use_autosuspend(dev);
    pm_runtime_allow(dev);
    pm_runtime_mark_last_busy(dev);
    pm_runtime_put_noidle(dev);
    pm_suspend_ignore_children(dev, ((1 as i32)) != 0);
}

// source line 301
unsafe extern "C" fn hif_rtpm_exit(mut dev: *mut device) {
    pm_runtime_get_noresume(dev);
    pm_runtime_set_active(dev);
    pm_runtime_forbid(dev);
}

// source line 308
unsafe extern "C" fn hif_rtpm_alloc_last_busy_hist() {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((12 as i32)))) { break '__kf_loop_1; }
            if ((((((i) != ((1 as i32)))) && (((i) != ((2 as i32)))))) && (((i) != ((7 as i32))))) {
                (*((((&raw mut (*(gp_hif_rtpm_ctx)).busy_hist)) as *mut *mut hif_rtpm_last_busy_hist)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_rtpm_last_busy_hist);
                continue '__kf_loop_1;
            }
            (*((((&raw mut (*(gp_hif_rtpm_ctx)).busy_hist)) as *mut *mut hif_rtpm_last_busy_hist)).wrapping_offset((i) as isize)) = ((__qdf_mem_malloc((144u64), ((b"hif_rtpm_alloc_last_busy_hist\0".as_ptr()) as *const u8), (((319 as i32)) as u32))) as *mut hif_rtpm_last_busy_hist);
            if (!(!((*((((&raw mut (*(gp_hif_rtpm_ctx)).busy_hist)) as *mut *mut hif_rtpm_last_busy_hist)).wrapping_offset((i) as isize))).is_null())) {
                return;
            }
        }
    }
}

// source line 325
unsafe extern "C" fn hif_rtpm_free_last_busy_hist() {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((12 as i32)))) { break '__kf_loop_1; }
            if ((((((i) != ((1 as i32)))) && (((i) != ((2 as i32)))))) && (((i) != ((7 as i32))))) {
                continue '__kf_loop_1;
            }
            __qdf_mem_free((((*((((&raw mut (*(gp_hif_rtpm_ctx)).busy_hist)) as *mut *mut hif_rtpm_last_busy_hist)).wrapping_offset((i) as isize))) as *mut core::ffi::c_void));
        }
    }
}

// source line 337
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_rtpm_open(mut scn: *mut hif_softc) {
    gp_hif_rtpm_ctx = (((&raw mut (g_hif_rtpm_ctx))) as *mut hif_rtpm_ctx);
    (*(gp_hif_rtpm_ctx)).dev = (*((*(scn)).qdf_dev)).dev;
    qdf_spinlock_create((((&raw mut (*(gp_hif_rtpm_ctx)).runtime_lock)) as *mut qdf_spinlock), ((b"hif_rtpm_open\0".as_ptr()) as *const u8), (341 as i32));
    qdf_spinlock_create((((&raw mut (*(gp_hif_rtpm_ctx)).runtime_suspend_lock)) as *mut qdf_spinlock), ((b"hif_rtpm_open\0".as_ptr()) as *const u8), (342 as i32));
    qdf_spinlock_create((((&raw mut (*(gp_hif_rtpm_ctx)).prevent_list_lock)) as *mut qdf_spinlock), ((b"hif_rtpm_open\0".as_ptr()) as *const u8), (343 as i32));
    qdf_atomic_init((((&raw mut (*(gp_hif_rtpm_ctx)).pm_state)) as *mut atomic_t));
    qdf_atomic_set((((&raw mut (*(gp_hif_rtpm_ctx)).pm_state)) as *mut atomic_t), (0 as i32));
    qdf_atomic_init((((&raw mut (*(gp_hif_rtpm_ctx)).monitor_wake_intr)) as *mut atomic_t));
    INIT_LIST_HEAD((((&raw mut (*(gp_hif_rtpm_ctx)).prevent_list)) as *mut list_head));
    (*(gp_hif_rtpm_ctx)).client_count = (0 as u32);
    (*(gp_hif_rtpm_ctx)).pending_job = (0 as u64);
    hif_rtpm_register((((6 as i32)) as u32), (Option::<unsafe extern "C" fn()>::None));
    hif_rtpm_register((((7 as i32)) as u32), (Option::<unsafe extern "C" fn()>::None));
    hif_rtpm_alloc_last_busy_hist();
    qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Runtime PM attached\0".as_ptr()) as *const u8), ((b"hif_rtpm_open\0".as_ptr()) as *const u8));
}

// source line 366
unsafe extern "C" fn hif_rtpm_sanitize_exit() {
    let mut ctx: *mut hif_pm_runtime_lock = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_pm_runtime_lock);
    let mut tmp: *mut hif_pm_runtime_lock = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_pm_runtime_lock);
    let mut client: *mut hif_rtpm_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_rtpm_client);
    let mut i: i32 = 0 as i32;
    let mut active_count: i32 = 0 as i32;
    qdf_spin_lock_bh((((&raw mut (*(gp_hif_rtpm_ctx)).prevent_list_lock)) as *mut qdf_spinlock), ((b"hif_rtpm_sanitize_exit\0".as_ptr()) as *const u8));
    {
        { { let __v: *mut hif_pm_runtime_lock = { {
}
((((((((*((((&raw mut (*(gp_hif_rtpm_ctx)).prevent_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hif_pm_runtime_lock) }; ctx = __v; __v }; { let __v: *mut hif_pm_runtime_lock = { {
}
(((((((((*(ctx)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hif_pm_runtime_lock) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut hif_pm_runtime_lock = tmp; ctx = __v; __v }; { let __v: *mut hif_pm_runtime_lock = { {
}
(((((((((*(tmp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hif_pm_runtime_lock) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(ctx)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(gp_hif_rtpm_ctx)).prevent_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            hif_runtime_lock_deinit(ctx);
        }
    }
    qdf_spin_unlock_bh((((&raw mut (*(gp_hif_rtpm_ctx)).prevent_list_lock)) as *mut qdf_spinlock));
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((10 as i32)))) { break '__kf_loop_2; }
            client = (*((((&raw mut (*(gp_hif_rtpm_ctx)).clients)) as *mut *mut hif_rtpm_client)).wrapping_offset((i) as isize));
            if !(client).is_null() {
                if (qdf_atomic_read((((&raw mut (*(client)).active_count)) as *mut atomic_t))) != 0 {
                    active_count = qdf_atomic_read((((&raw mut (*(client)).active_count)) as *mut atomic_t));
                    qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Client active: %u- %s\0".as_ptr()) as *const u8), ((b"hif_rtpm_sanitize_exit\0".as_ptr()) as *const u8), i, hif_rtpm_id_to_string(((i) as u32)));
                    {
                    }
                    '__kf_loop_3: while ({ let __old = active_count; let __nv = (__old).wrapping_sub(1); active_count = __nv; __old }) != 0 {
                        __hif_rtpm_put_noidle((*(gp_hif_rtpm_ctx)).dev);
                    }
                }
                {
                }
                __qdf_mem_free(((client) as *mut core::ffi::c_void));
                (*((((&raw mut (*(gp_hif_rtpm_ctx)).clients)) as *mut *mut hif_rtpm_client)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_rtpm_client);
            }
        }
    }
}

// source line 407
unsafe extern "C" fn hif_rtpm_sanitize_ssr_exit() {
    let mut ctx: *mut hif_pm_runtime_lock = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_pm_runtime_lock);
    let mut tmp: *mut hif_pm_runtime_lock = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_pm_runtime_lock);
    qdf_spin_lock_bh((((&raw mut (*(gp_hif_rtpm_ctx)).prevent_list_lock)) as *mut qdf_spinlock), ((b"hif_rtpm_sanitize_ssr_exit\0".as_ptr()) as *const u8));
    {
        { { let __v: *mut hif_pm_runtime_lock = { {
}
((((((((*((((&raw mut (*(gp_hif_rtpm_ctx)).prevent_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hif_pm_runtime_lock) }; ctx = __v; __v }; { let __v: *mut hif_pm_runtime_lock = { {
}
(((((((((*(ctx)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hif_pm_runtime_lock) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut hif_pm_runtime_lock = tmp; ctx = __v; __v }; { let __v: *mut hif_pm_runtime_lock = { {
}
(((((((((*(tmp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hif_pm_runtime_lock) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(ctx)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(gp_hif_rtpm_ctx)).prevent_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            __hif_pm_runtime_allow_suspend(ctx);
        }
    }
    qdf_spin_unlock_bh((((&raw mut (*(gp_hif_rtpm_ctx)).prevent_list_lock)) as *mut qdf_spinlock));
}

// source line 419
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_rtpm_close(mut scn: *mut hif_softc) {
    hif_rtpm_free_last_busy_hist();
    hif_rtpm_deregister((((6 as i32)) as u32));
    hif_rtpm_deregister((((7 as i32)) as u32));
    (if (((hif_is_recovery_in_progress(scn)) as i32)) != 0 { { hif_rtpm_sanitize_ssr_exit(); } } else { { hif_rtpm_sanitize_exit(); } });
    qdf_mem_set(((gp_hif_rtpm_ctx) as *mut core::ffi::c_void), (((400u64)) as u32), (0 as u32));
    gp_hif_rtpm_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_rtpm_ctx);
    qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Runtime PM context detached\0".as_ptr()) as *const u8), ((b"hif_rtpm_close\0".as_ptr()) as *const u8));
}

// source line 434
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_set_enable_rpm(mut hif_hdl: *mut hif_opaque_softc) {
    let mut scn: *mut hif_softc = ((hif_hdl) as *mut hif_softc);
    (*(gp_hif_rtpm_ctx)).enable_rpm = (((*(scn)).hif_config).enable_runtime_pm) != 0;
}

// source line 441
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_rtpm_start(mut scn: *mut hif_softc) {
    let mut mode: u32 = hif_get_conparam(scn);
    if (!((*(gp_hif_rtpm_ctx)).enable_rpm)) {
        qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: RUNTIME PM is disabled in ini\0".as_ptr()) as *const u8), ((b"hif_rtpm_start\0".as_ptr()) as *const u8));
        return;
    }
    if pld_is_one_msi((*((*(scn)).qdf_dev)).dev) {
        qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: RUNTIME PM is disabled for single MSI mode\0".as_ptr()) as *const u8), ((b"hif_rtpm_start\0".as_ptr()) as *const u8));
        return;
    }
    if ((((((mode) == ((((5 as i32)) as u32)))) || (((mode) == ((((8 as i32)) as u32)))))) || (((mode) == ((((4 as i32)) as u32))))) {
        qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: RUNTIME PM is disabled for FTM/EPPING/MONITOR mode\0".as_ptr()) as *const u8), ((b"hif_rtpm_start\0".as_ptr()) as *const u8));
        return;
    }
    qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Enabling RUNTIME PM, Delay: %d ms\0".as_ptr()) as *const u8), ((b"hif_rtpm_start\0".as_ptr()) as *const u8), ((*(scn)).hif_config).runtime_pm_delay);
    qdf_atomic_set((((&raw mut (*(gp_hif_rtpm_ctx)).pm_state)) as *mut atomic_t), (1 as i32));
    hif_rtpm_init((*(gp_hif_rtpm_ctx)).dev, ((((*(scn)).hif_config).runtime_pm_delay) as i32));
    (*(gp_hif_rtpm_ctx)).cfg_delay = ((((*(scn)).hif_config).runtime_pm_delay) as i32);
    (*(gp_hif_rtpm_ctx)).delay = (*(gp_hif_rtpm_ctx)).cfg_delay;
    hif_rtpm_debugfs_create();
}

// source line 471
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_rtpm_stop(mut scn: *mut hif_softc) {
    let mut mode: u32 = hif_get_conparam(scn);
    if (!((*(gp_hif_rtpm_ctx)).enable_rpm)) {
        return;
    }
    if ((((((mode) == ((((5 as i32)) as u32)))) || (((mode) == ((((8 as i32)) as u32)))))) || (((mode) == ((((4 as i32)) as u32))))) {
        return;
    }
    hif_rtpm_exit((*(gp_hif_rtpm_ctx)).dev);
    hif_rtpm_sync_resume();
    qdf_atomic_set((((&raw mut (*(gp_hif_rtpm_ctx)).pm_state)) as *mut atomic_t), (0 as i32));
    hif_rtpm_debugfs_remove();
}

// source line 490
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_rtpm_register(mut id: u32, mut hif_rtpm_cbk: Option<unsafe extern "C" fn()>) -> u32 {
    let mut client: *mut hif_rtpm_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_rtpm_client);
    if core::hint::unlikely((!(!(gp_hif_rtpm_ctx).is_null()))) {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Runtime PM context NULL\0".as_ptr()) as *const u8), ((b"hif_rtpm_register\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if ((((id) >= ((((10 as i32)) as u32)))) || (!((*((((&raw mut (*(gp_hif_rtpm_ctx)).clients)) as *mut *mut hif_rtpm_client)).wrapping_offset((id) as isize))).is_null())) {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid client %d\0".as_ptr()) as *const u8), ((b"hif_rtpm_register\0".as_ptr()) as *const u8), id);
        return (((4 as i32)) as u32);
    }
    client = ((__qdf_mem_malloc((48u64), ((b"hif_rtpm_register\0".as_ptr()) as *const u8), (((504 as i32)) as u32))) as *mut hif_rtpm_client);
    if (!(!(client).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(client)).hif_rtpm_cbk = hif_rtpm_cbk;
    qdf_atomic_init((((&raw mut (*(client)).active_count)) as *mut atomic_t));
    qdf_atomic_init((((&raw mut (*(client)).get_count)) as *mut atomic_t));
    qdf_atomic_init((((&raw mut (*(client)).put_count)) as *mut atomic_t));
    (*((((&raw mut (*(gp_hif_rtpm_ctx)).clients)) as *mut *mut hif_rtpm_client)).wrapping_offset((id) as isize)) = client;
    { let __lp = ((&raw mut (*(gp_hif_rtpm_ctx)).client_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return (0 as u32);
}

// source line 519
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_rtpm_deregister(mut id: u32) -> u32 {
    let mut client: *mut hif_rtpm_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_rtpm_client);
    let mut active_count: i32 = 0 as i32;
    if core::hint::unlikely((!(!(gp_hif_rtpm_ctx).is_null()))) {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Runtime PM context NULL\0".as_ptr()) as *const u8), ((b"hif_rtpm_deregister\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if ((((id) >= ((((10 as i32)) as u32)))) || ((!(!((*((((&raw mut (*(gp_hif_rtpm_ctx)).clients)) as *mut *mut hif_rtpm_client)).wrapping_offset((id) as isize))).is_null())))) {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid client, id: %u\0".as_ptr()) as *const u8), ((b"hif_rtpm_deregister\0".as_ptr()) as *const u8), id);
        return (((4 as i32)) as u32);
    }
    client = (*((((&raw mut (*(gp_hif_rtpm_ctx)).clients)) as *mut *mut hif_rtpm_client)).wrapping_offset((id) as isize));
    if (qdf_atomic_read((((&raw mut (*(client)).active_count)) as *mut atomic_t))) != 0 {
        active_count = qdf_atomic_read((((&raw mut (*(client)).active_count)) as *mut atomic_t));
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Client: %u-%s Runtime PM active\0".as_ptr()) as *const u8), ((b"hif_rtpm_deregister\0".as_ptr()) as *const u8), id, hif_rtpm_id_to_string(id));
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: last get called: 0x%llx, get count: %d, put count: %d\0".as_ptr()) as *const u8), ((b"hif_rtpm_deregister\0".as_ptr()) as *const u8), (*(client)).get_ts, qdf_atomic_read((((&raw mut (*(client)).get_count)) as *mut atomic_t)), qdf_atomic_read((((&raw mut (*(client)).put_count)) as *mut atomic_t)));
        {
        }
        '__kf_loop_1: while ({ let __old = active_count; let __nv = (__old).wrapping_sub(1); active_count = __nv; __old }) != 0 {
            __hif_rtpm_put_noidle((*(gp_hif_rtpm_ctx)).dev);
        }
    }
    __qdf_mem_free(((client) as *mut core::ffi::c_void));
    (*((((&raw mut (*(gp_hif_rtpm_ctx)).clients)) as *mut *mut hif_rtpm_client)).wrapping_offset((id) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_rtpm_client);
    return (0 as u32);
}

// source line 553
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_rtpm_set_autosuspend_delay(mut delay: i32) -> u32 {
    if ((((((delay) < ((100 as i32)))) || (((delay) > ((10000 as i32)))))) && (((delay) > ((0 as i32))))) {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid delay value %d ms\0".as_ptr()) as *const u8), ((b"hif_rtpm_set_autosuspend_delay\0".as_ptr()) as *const u8), delay);
        return (((4 as i32)) as u32);
    }
    __hif_rtpm_set_autosuspend_delay((*(gp_hif_rtpm_ctx)).dev, delay);
    (*(gp_hif_rtpm_ctx)).delay = delay;
    qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: RTPM delay set: %d ms\0".as_ptr()) as *const u8), ((b"hif_rtpm_set_autosuspend_delay\0".as_ptr()) as *const u8), delay);
    return (0 as u32);
}

// source line 568
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_rtpm_restore_autosuspend_delay() -> u32 {
    if (((*(gp_hif_rtpm_ctx)).delay) == ((*(gp_hif_rtpm_ctx)).cfg_delay)) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((61 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: RTPM delay already default: %d\0".as_ptr()) as *const u8), ((b"hif_rtpm_restore_autosuspend_delay\0".as_ptr()) as *const u8), (*(gp_hif_rtpm_ctx)).delay);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((6 as i32)) as u32);
    }
    __hif_rtpm_set_autosuspend_delay((*(gp_hif_rtpm_ctx)).dev, (*(gp_hif_rtpm_ctx)).cfg_delay);
    (*(gp_hif_rtpm_ctx)).delay = (*(gp_hif_rtpm_ctx)).cfg_delay;
    { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((61 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: RTPM delay set: %d ms\0".as_ptr()) as *const u8), ((b"hif_rtpm_restore_autosuspend_delay\0".as_ptr()) as *const u8), (*(gp_hif_rtpm_ctx)).delay);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
    return (0 as u32);
}

// source line 584
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_rtpm_get_autosuspend_delay() -> i32 {
    return (*(gp_hif_rtpm_ctx)).delay;
}

// source line 589
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_runtime_lock_init(mut lock: *mut qdf_runtime_lock, mut name: *const u8) -> i32 {
    let mut context: *mut hif_pm_runtime_lock = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_pm_runtime_lock);
    if core::hint::unlikely((!(!(gp_hif_rtpm_ctx).is_null()))) {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Runtime PM context NULL\0".as_ptr()) as *const u8), ((b"hif_runtime_lock_init\0".as_ptr()) as *const u8));
        return (16 as i32);
    }
    __qdf_trace_noop((((61 as i32)) as u32), ((b"Initializing Runtime PM wakelock %s\0".as_ptr()) as *const u8), name);
    context = ((__qdf_mem_malloc((32u64), ((b"hif_runtime_lock_init\0".as_ptr()) as *const u8), (((600 as i32)) as u32))) as *mut hif_pm_runtime_lock);
    if (!(!(context).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(context)).name = (if !(name).is_null() { name } else { ((b"Default\0".as_ptr()) as *const u8) });
    (*(lock)).lock = context;
    return (0 as i32);
}

// source line 610
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_runtime_lock_deinit(mut lock: *mut hif_pm_runtime_lock) {
    if (!(!(lock).is_null())) {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Runtime PM lock already freed\0".as_ptr()) as *const u8), ((b"hif_runtime_lock_deinit\0".as_ptr()) as *const u8));
        return;
    }
    __qdf_trace_noop((((61 as i32)) as u32), ((b"Deinitializing Runtime PM wakelock %s\0".as_ptr()) as *const u8), (*(lock)).name);
    if !(gp_hif_rtpm_ctx).is_null() {
        qdf_spin_lock_bh((((&raw mut (*(gp_hif_rtpm_ctx)).prevent_list_lock)) as *mut qdf_spinlock), ((b"hif_runtime_lock_deinit\0".as_ptr()) as *const u8));
        __hif_pm_runtime_allow_suspend(lock);
        qdf_spin_unlock_bh((((&raw mut (*(gp_hif_rtpm_ctx)).prevent_list_lock)) as *mut qdf_spinlock));
    }
    __qdf_mem_free(((lock) as *mut core::ffi::c_void));
}

// source line 635
unsafe extern "C" fn hif_rtpm_enabled() -> bool {
    if core::hint::unlikely((!(!(gp_hif_rtpm_ctx).is_null()))) {
        return ((0 as i32)) != 0;
    }
    if (*(gp_hif_rtpm_ctx)).enable_rpm {
        return ((1 as i32)) != 0;
    }
    return __hif_rtpm_enabled((*(gp_hif_rtpm_ctx)).dev);
}

// source line 646
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_rtpm_get(mut r#type: u8, mut id: u32) -> u32 {
    let mut client: *mut hif_rtpm_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_rtpm_client);
    let mut ret: i32 = 0 as i32;
    let mut pm_state: i32 = 0 as i32;
    '__lbl_out: {
        client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_rtpm_client);
        ret = (16 as i32);
        if (!(hif_rtpm_enabled())) {
            return (0 as u32);
        }
        if ((((id) >= ((((10 as i32)) as u32)))) || ((!(!((*((((&raw mut (*(gp_hif_rtpm_ctx)).clients)) as *mut *mut hif_rtpm_client)).wrapping_offset((id) as isize))).is_null())))) {
            {
            }
            return ((((4 as i32)).wrapping_neg()) as u32);
        }
        client = (*((((&raw mut (*(gp_hif_rtpm_ctx)).clients)) as *mut *mut hif_rtpm_client)).wrapping_offset((id) as isize));
        if ((((r#type) as i32)) != ((0 as i32))) {
            match ((((r#type) as i32)) as i128) {
                1 => '__kf_sw_1: {
                    ret = __hif_rtpm_get((*(gp_hif_rtpm_ctx)).dev);
                    break '__kf_sw_1;
                },
                2 => '__kf_sw_1: {
                    ret = __hif_rtpm_get_sync((*(gp_hif_rtpm_ctx)).dev);
                    break '__kf_sw_1;
                },
                3 => '__kf_sw_1: {
                    __hif_rtpm_get_noresume((*(gp_hif_rtpm_ctx)).dev);
                    ret = (0 as i32);
                    break '__kf_sw_1;
                },
                _ => '__kf_sw_1: {
                    {
                    }
                    return (((7 as i32)) as u32);
                },
            }
            if ((((ret) < ((0 as i32)))) && (((ret) != (((115 as i32)).wrapping_neg())))) {
                qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pm_state: %d ret: %d\0".as_ptr()) as *const u8), ((b"hif_rtpm_get\0".as_ptr()) as *const u8), qdf_atomic_read((((&raw mut (*(gp_hif_rtpm_ctx)).pm_state)) as *mut atomic_t)), ret);
                __hif_rtpm_put_noidle((*(gp_hif_rtpm_ctx)).dev);
            } else {
                ret = (0 as i32);
            }
            break '__lbl_out;
        }
        pm_state = qdf_atomic_read((((&raw mut (*(gp_hif_rtpm_ctx)).pm_state)) as *mut atomic_t));
        if ((pm_state) <= ((2 as i32))) {
            ret = __hif_rtpm_get((*(gp_hif_rtpm_ctx)).dev);
            if ((ret) > ((0 as i32))) {
                ret = (0 as i32);
            } else {
                if ((((ret) == ((0 as i32)))) || (((ret) == (((115 as i32)).wrapping_neg())))) {
                    qdf_spin_lock_bh((((&raw mut (*(gp_hif_rtpm_ctx)).runtime_lock)) as *mut qdf_spinlock), ((b"hif_rtpm_get\0".as_ptr()) as *const u8));
                    pm_state = qdf_atomic_read((((&raw mut (*(gp_hif_rtpm_ctx)).pm_state)) as *mut atomic_t));
                    if ((pm_state) >= ((3 as i32))) {
                        __hif_rtpm_put_noidle((*(gp_hif_rtpm_ctx)).dev);
                        ((*(gp_hif_rtpm_ctx)).stats).request_resume_ts = qdf_get_log_timestamp();
                        ((*(gp_hif_rtpm_ctx)).stats).request_resume_id = ((id) as u64);
                        ret = (16 as i32);
                    } else {
                        ret = (0 as i32);
                    }
                    qdf_spin_unlock_bh((((&raw mut (*(gp_hif_rtpm_ctx)).runtime_lock)) as *mut qdf_spinlock));
                } else {
                    if ((ret) < ((0 as i32))) {
                        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pm_state: %d ret: %d\0".as_ptr()) as *const u8), ((b"hif_rtpm_get\0".as_ptr()) as *const u8), qdf_atomic_read((((&raw mut (*(gp_hif_rtpm_ctx)).pm_state)) as *mut atomic_t)), ret);
                        __hif_rtpm_put_noidle((*(gp_hif_rtpm_ctx)).dev);
                    }
                }
            }
        } else {
            if ((pm_state) >= ((3 as i32))) {
                if ((id) != ((((4 as i32)) as u32))) {
                    qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: request RTPM resume by %d- %s\0".as_ptr()) as *const u8), ((b"hif_rtpm_get\0".as_ptr()) as *const u8), id, hif_rtpm_id_to_string(id));
                }
                __hif_rtpm_request_resume((*(gp_hif_rtpm_ctx)).dev);
                ((*(gp_hif_rtpm_ctx)).stats).request_resume_ts = qdf_get_log_timestamp();
                ((*(gp_hif_rtpm_ctx)).stats).request_resume_id = ((id) as u64);
                return (((16 as i32)) as u32);
            }
        }
    } // label: out
    if (((0 as i32)) == (ret)) {
        qdf_atomic_inc((((&raw mut (*(client)).active_count)) as *mut atomic_t));
        qdf_atomic_inc((((&raw mut (*(client)).get_count)) as *mut atomic_t));
        (*(client)).get_ts = qdf_get_log_timestamp();
    }
    return ((ret) as u32);
    0 as u32
}

// source line 739
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_rtpm_put(mut r#type: u8, mut id: u32) -> u32 {
    let mut client: *mut hif_rtpm_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_rtpm_client);
    let mut usage_count: i32 = 0 as i32;
    if (!(hif_rtpm_enabled())) {
        return (0 as u32);
    }
    if ((((id) >= ((((10 as i32)) as u32)))) || ((!(!((*((((&raw mut (*(gp_hif_rtpm_ctx)).clients)) as *mut *mut hif_rtpm_client)).wrapping_offset((id) as isize))).is_null())))) {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid client, id: %u\0".as_ptr()) as *const u8), ((b"hif_rtpm_put\0".as_ptr()) as *const u8), id);
        return (((4 as i32)) as u32);
    }
    client = (*((((&raw mut (*(gp_hif_rtpm_ctx)).clients)) as *mut *mut hif_rtpm_client)).wrapping_offset((id) as isize));
    usage_count = hif_rtpm_read_usage_count();
    if ((((usage_count) == ((2 as i32)))) && ((!((*(gp_hif_rtpm_ctx)).enable_rpm)))) {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unexpected PUT when runtime PM is disabled\0".as_ptr()) as *const u8), ((b"hif_rtpm_put\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return (((9 as i32)) as u32);
    } else {
        if (((!((usage_count) != 0))) || ((!((qdf_atomic_read((((&raw mut (*(client)).active_count)) as *mut atomic_t))) != 0)))) {
            qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Put without a Get operation, %u-%s\0".as_ptr()) as *const u8), ((b"hif_rtpm_put\0".as_ptr()) as *const u8), id, hif_rtpm_id_to_string(id));
            return (((9 as i32)) as u32);
        }
    }
    match ((((r#type) as i32)) as i128) {
        4 => '__kf_sw_1: {
            __hif_rtpm_put_auto((*(gp_hif_rtpm_ctx)).dev);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            __hif_rtpm_put_noidle((*(gp_hif_rtpm_ctx)).dev);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            __hif_rtpm_put_sync_suspend((*(gp_hif_rtpm_ctx)).dev);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
            }
            return (((7 as i32)) as u32);
        },
    }
    __hif_rtpm_mark_last_busy((*(gp_hif_rtpm_ctx)).dev);
    qdf_atomic_dec((((&raw mut (*(client)).active_count)) as *mut atomic_t));
    qdf_atomic_inc((((&raw mut (*(client)).put_count)) as *mut atomic_t));
    (*(client)).put_ts = qdf_get_log_timestamp();
    ((*(gp_hif_rtpm_ctx)).stats).last_busy_ts = (*(client)).put_ts;
    return (0 as u32);
}

// source line 796
unsafe extern "C" fn __hif_pm_runtime_prevent_suspend(mut lock: *mut hif_pm_runtime_lock) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (*(lock)).active {
        return (0 as i32);
    }
    ret = __hif_rtpm_get((*(gp_hif_rtpm_ctx)).dev);
    if ((((ret) < ((0 as i32)))) && (((ret) != (((115 as i32)).wrapping_neg())))) {
        { let __lp = ((&raw mut ((*(gp_hif_rtpm_ctx)).stats).runtime_get_err)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pm_state: %d ret: %d\0".as_ptr()) as *const u8), ((b"__hif_pm_runtime_prevent_suspend\0".as_ptr()) as *const u8), qdf_atomic_read((((&raw mut (*(gp_hif_rtpm_ctx)).pm_state)) as *mut atomic_t)), ret);
    }
    list_add_tail((((&raw mut (*(lock)).list)) as *mut list_head), (((&raw mut (*(gp_hif_rtpm_ctx)).prevent_list)) as *mut list_head));
    (*(lock)).active = ((1 as i32)) != 0;
    { let __lp = ((&raw mut (*(gp_hif_rtpm_ctx)).prevent_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    { let __lp = ((&raw mut ((*(gp_hif_rtpm_ctx)).stats).prevent_suspend)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return ret;
}

// source line 835
unsafe extern "C" fn __hif_pm_runtime_allow_suspend(mut lock: *mut hif_pm_runtime_lock) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut usage_count: i32 = 0 as i32;
    if (((((*(gp_hif_rtpm_ctx)).prevent_cnt) == ((0 as u32)))) || ((!((*(lock)).active)))) {
        return ret;
    }
    usage_count = hif_rtpm_read_usage_count();
    if ((((usage_count) == ((2 as i32)))) && ((!((*(gp_hif_rtpm_ctx)).enable_rpm)))) {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unexpected PUT when runtime PM is disabled\0".as_ptr()) as *const u8), ((b"__hif_pm_runtime_allow_suspend\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return (9 as i32);
    } else {
        if (!((usage_count) != 0)) {
            qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Put without a Get operation, %s\0".as_ptr()) as *const u8), ((b"__hif_pm_runtime_allow_suspend\0".as_ptr()) as *const u8), (*(lock)).name);
            return (9 as i32);
        }
    }
    hif_rtpm_mark_last_busy((0 as u32));
    ret = __hif_rtpm_put_auto((*(gp_hif_rtpm_ctx)).dev);
    list_del((((&raw mut (*(lock)).list)) as *mut list_head));
    (*(lock)).active = ((0 as i32)) != 0;
    { let __lp = ((&raw mut (*(gp_hif_rtpm_ctx)).prevent_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    { let __lp = ((&raw mut ((*(gp_hif_rtpm_ctx)).stats).allow_suspend)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return ret;
}

// source line 868
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_pm_runtime_prevent_suspend(mut lock: *mut hif_pm_runtime_lock) -> i32 {
    if (((!(hif_rtpm_enabled()))) || ((!(!(lock).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 {
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_qca_cld3_wcn7750_c5_hif_runtime_pm_5();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    }
    qdf_spin_lock_bh((((&raw mut (*(gp_hif_rtpm_ctx)).prevent_list_lock)) as *mut qdf_spinlock), ((b"hif_pm_runtime_prevent_suspend\0".as_ptr()) as *const u8));
    __hif_pm_runtime_prevent_suspend(lock);
    qdf_spin_unlock_bh((((&raw mut (*(gp_hif_rtpm_ctx)).prevent_list_lock)) as *mut qdf_spinlock));
    if ((qdf_atomic_read((((&raw mut (*(gp_hif_rtpm_ctx)).pm_state)) as *mut atomic_t))) >= ((4 as i32))) {
        qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: request RTPM resume by %s\0".as_ptr()) as *const u8), ((b"hif_pm_runtime_prevent_suspend\0".as_ptr()) as *const u8), (*(lock)).name);
    }
    return (0 as i32);
}

// source line 896
unsafe extern "C" fn __hif_pm_runtime_prevent_suspend_sync(mut lock: *mut hif_pm_runtime_lock) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (*(lock)).active {
        return (0 as i32);
    }
    ret = __hif_rtpm_get_sync((*(gp_hif_rtpm_ctx)).dev);
    if ((((ret) < ((0 as i32)))) && (((ret) != (((115 as i32)).wrapping_neg())))) {
        { let __lp = ((&raw mut ((*(gp_hif_rtpm_ctx)).stats).runtime_get_err)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pm_state: %d ret: %d\0".as_ptr()) as *const u8), ((b"__hif_pm_runtime_prevent_suspend_sync\0".as_ptr()) as *const u8), qdf_atomic_read((((&raw mut (*(gp_hif_rtpm_ctx)).pm_state)) as *mut atomic_t)), ret);
    }
    qdf_spin_lock_bh((((&raw mut (*(gp_hif_rtpm_ctx)).prevent_list_lock)) as *mut qdf_spinlock), ((b"__hif_pm_runtime_prevent_suspend_sync\0".as_ptr()) as *const u8));
    list_add_tail((((&raw mut (*(lock)).list)) as *mut list_head), (((&raw mut (*(gp_hif_rtpm_ctx)).prevent_list)) as *mut list_head));
    (*(lock)).active = ((1 as i32)) != 0;
    { let __lp = ((&raw mut (*(gp_hif_rtpm_ctx)).prevent_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    { let __lp = ((&raw mut ((*(gp_hif_rtpm_ctx)).stats).prevent_suspend)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    qdf_spin_unlock_bh((((&raw mut (*(gp_hif_rtpm_ctx)).prevent_list_lock)) as *mut qdf_spinlock));
    return ret;
}

// source line 929
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_pm_runtime_prevent_suspend_sync(mut lock: *mut hif_pm_runtime_lock) -> i32 {
    if (!(hif_rtpm_enabled())) {
        return (0 as i32);
    }
    if (!(!(lock).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 {
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_qca_cld3_wcn7750_c5_hif_runtime_pm_6();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    }
    __hif_pm_runtime_prevent_suspend_sync(lock);
    if ((qdf_atomic_read((((&raw mut (*(gp_hif_rtpm_ctx)).pm_state)) as *mut atomic_t))) >= ((4 as i32))) {
        qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: request RTPM resume by %s\0".as_ptr()) as *const u8), ((b"hif_pm_runtime_prevent_suspend_sync\0".as_ptr()) as *const u8), (*(lock)).name);
    }
    return (0 as i32);
}

// source line 950
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_pm_runtime_allow_suspend(mut lock: *mut hif_pm_runtime_lock) -> i32 {
    if (!(hif_rtpm_enabled())) {
        return (0 as i32);
    }
    if (!(!(lock).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 {
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_qca_cld3_wcn7750_c5_hif_runtime_pm_7();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    }
    qdf_spin_lock_bh((((&raw mut (*(gp_hif_rtpm_ctx)).prevent_list_lock)) as *mut qdf_spinlock), ((b"hif_pm_runtime_allow_suspend\0".as_ptr()) as *const u8));
    __hif_pm_runtime_allow_suspend(lock);
    qdf_spin_unlock_bh((((&raw mut (*(gp_hif_rtpm_ctx)).prevent_list_lock)) as *mut qdf_spinlock));
    return (0 as i32);
}

// source line 968
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_rtpm_sync_resume() -> u32 {
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut pm_state: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    if (!(hif_rtpm_enabled())) {
        return (0 as u32);
    }
    dev = (*(gp_hif_rtpm_ctx)).dev;
    pm_state = qdf_atomic_read((((&raw mut (*(gp_hif_rtpm_ctx)).pm_state)) as *mut atomic_t));
    ret = __hif_rtpm_resume(dev);
    __hif_rtpm_mark_last_busy(dev);
    if ((ret) >= ((0 as i32))) {
        { let __lp = ((&raw mut ((*(gp_hif_rtpm_ctx)).stats).resume_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        ((*(gp_hif_rtpm_ctx)).stats).resume_ts = qdf_get_log_timestamp();
        ((*(gp_hif_rtpm_ctx)).stats).last_busy_ts = ((*(gp_hif_rtpm_ctx)).stats).resume_ts;
        return (0 as u32);
    }
    qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pm_state: %d, err: %d\0".as_ptr()) as *const u8), ((b"hif_rtpm_sync_resume\0".as_ptr()) as *const u8), pm_state, ret);
    return (((16 as i32)) as u32);
}

// source line 995
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_rtpm_request_resume() {
    __hif_rtpm_request_resume((*(gp_hif_rtpm_ctx)).dev);
    qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: request RTPM resume %s\0".as_ptr()) as *const u8), ((b"hif_rtpm_request_resume\0".as_ptr()) as *const u8), ((((core::ptr::null_mut::<core::ffi::c_void>()) as u64)) as *mut u8));
}

// source line 1001
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_rtpm_check_and_request_resume(mut suspend_in_progress: bool) {
    let mut state: u32 = 0 as u32;
    hif_rtpm_suspend_lock();
    state = ((qdf_atomic_read((((&raw mut (*(gp_hif_rtpm_ctx)).pm_state)) as *mut atomic_t))) as u32);
    hif_rtpm_suspend_unlock();
    if ((((state) == ((((5 as i32)) as u32)))) || ((((((suspend_in_progress) as i32)) != 0) && (((state) == ((((4 as i32)) as u32))))))) {
        __hif_rtpm_request_resume((*(gp_hif_rtpm_ctx)).dev);
        ((*(gp_hif_rtpm_ctx)).stats).request_resume_ts = qdf_get_log_timestamp();
        ((*(gp_hif_rtpm_ctx)).stats).request_resume_id = (0 as u64);
    }
}

// source line 1018
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_rtpm_get_monitor_wake_intr() -> i32 {
    return qdf_atomic_read((((&raw mut (*(gp_hif_rtpm_ctx)).monitor_wake_intr)) as *mut atomic_t));
}

// source line 1023
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_rtpm_set_monitor_wake_intr(mut val: i32) {
    qdf_atomic_set((((&raw mut (*(gp_hif_rtpm_ctx)).monitor_wake_intr)) as *mut atomic_t), val);
}

// source line 1028
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_rtpm_display_last_busy_hist(mut hif_ctx: *mut hif_opaque_softc) {
    let mut scn: *mut hif_softc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_softc);
    let mut rtpm_ctx: *mut hif_rtpm_ctx = gp_hif_rtpm_ctx;
    let mut hist: *mut hif_rtpm_last_busy_hist = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_rtpm_last_busy_hist);
    let mut cur_idx: u64 = 0 as u64;
    let mut i: i32 = 0 as i32;
    scn = ((hif_ctx) as *mut hif_softc);
    if (!(!(scn).is_null())) {
        return;
    }
    qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: RTPM last busy ts:%llu client:%s from:%ps\0".as_ptr()) as *const u8), ((b"hif_rtpm_display_last_busy_hist\0".as_ptr()) as *const u8), ((*(rtpm_ctx)).stats).last_busy_ts, hif_rtpm_id_to_string(((*(rtpm_ctx)).stats).last_busy_id), ((*(rtpm_ctx)).stats).last_busy_marker);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((10 as i32)))) { break '__kf_loop_1; }
            if (((!(!((*((((&raw mut (*(rtpm_ctx)).clients)) as *mut *mut hif_rtpm_client)).wrapping_offset((i) as isize))).is_null()))) || (((((i) != ((6 as i32)))) && (((i) != ((4 as i32))))))) {
                continue '__kf_loop_1;
            }
            qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: RTPM client:%s busy_ts:%llu get_ts:%llu put_ts:%llu get_cnt:%d put_cnt:%d\0".as_ptr()) as *const u8), ((b"hif_rtpm_display_last_busy_hist\0".as_ptr()) as *const u8), hif_rtpm_id_to_string(((i) as u32)), (*((*((((&raw mut (*(rtpm_ctx)).clients)) as *mut *mut hif_rtpm_client)).wrapping_offset((i) as isize)))).last_busy_ts, (*((*((((&raw mut (*(rtpm_ctx)).clients)) as *mut *mut hif_rtpm_client)).wrapping_offset((i) as isize)))).get_ts, (*((*((((&raw mut (*(rtpm_ctx)).clients)) as *mut *mut hif_rtpm_client)).wrapping_offset((i) as isize)))).put_ts, qdf_atomic_read((((&raw mut (*((*((((&raw mut (*(rtpm_ctx)).clients)) as *mut *mut hif_rtpm_client)).wrapping_offset((i) as isize)))).get_count)) as *mut atomic_t)), qdf_atomic_read((((&raw mut (*((*((((&raw mut (*(rtpm_ctx)).clients)) as *mut *mut hif_rtpm_client)).wrapping_offset((i) as isize)))).put_count)) as *mut atomic_t)));
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((12 as i32)))) { break '__kf_loop_2; }
            hist = (*((((&raw mut (*(gp_hif_rtpm_ctx)).busy_hist)) as *mut *mut hif_rtpm_last_busy_hist)).wrapping_offset((i) as isize));
            if (!(!(hist).is_null())) {
                continue '__kf_loop_2;
            }
            cur_idx = (*(hist)).last_busy_idx;
            qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: RTPM CE-%u last busy_cnt:%lu cur_idx:%lu ts1:%llu ts2:%llu ts3:%llu ts4:%llu\0".as_ptr()) as *const u8), ((b"hif_rtpm_display_last_busy_hist\0".as_ptr()) as *const u8), i, (*(hist)).last_busy_cnt, cur_idx, (*((((&raw mut (*(hist)).last_busy_ts)) as *mut u64)).wrapping_offset((((cur_idx) & ((((15 as i32)) as u64)))) as isize)), (*((((&raw mut (*(hist)).last_busy_ts)) as *mut u64)).wrapping_offset((((((cur_idx).wrapping_add((((4 as i32)) as u64)))) & ((((15 as i32)) as u64)))) as isize)), (*((((&raw mut (*(hist)).last_busy_ts)) as *mut u64)).wrapping_offset((((((cur_idx).wrapping_add((((8 as i32)) as u64)))) & ((((15 as i32)) as u64)))) as isize)), (*((((&raw mut (*(hist)).last_busy_ts)) as *mut u64)).wrapping_offset((((((cur_idx).wrapping_add((((12 as i32)) as u64)))) & ((((15 as i32)) as u64)))) as isize)));
        }
    }
}

// source line 1074
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_rtpm_record_ce_last_busy_evt(mut scn: *mut hif_softc, mut ce_id: u64) {
    let mut hist: *mut hif_rtpm_last_busy_hist = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_rtpm_last_busy_hist);
    let mut idx: u64 = 0 as u64;
    if (((!(!(scn).is_null()))) || ((!(!((*((((&raw mut (*(gp_hif_rtpm_ctx)).busy_hist)) as *mut *mut hif_rtpm_last_busy_hist)).wrapping_offset((ce_id) as isize))).is_null())))) {
        return;
    }
    hist = (*((((&raw mut (*(gp_hif_rtpm_ctx)).busy_hist)) as *mut *mut hif_rtpm_last_busy_hist)).wrapping_offset((ce_id) as isize));
    { let __lp = ((&raw mut (*(hist)).last_busy_cnt)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    { let __lp = ((&raw mut (*(hist)).last_busy_idx)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    idx = (((*(hist)).last_busy_idx) & ((((15 as i32)) as u64)));
    (*((((&raw mut (*(hist)).last_busy_ts)) as *mut u64)).wrapping_offset((idx) as isize)) = qdf_get_log_timestamp();
}

// source line 1090
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_rtpm_mark_last_busy(mut id: u32) {
    __hif_rtpm_mark_last_busy((*(gp_hif_rtpm_ctx)).dev);
    ((*(gp_hif_rtpm_ctx)).stats).last_busy_ts = qdf_get_log_timestamp();
    ((*(gp_hif_rtpm_ctx)).stats).last_busy_id = id;
    ((*(gp_hif_rtpm_ctx)).stats).last_busy_marker = ((((core::ptr::null_mut::<core::ffi::c_void>()) as u64)) as *mut core::ffi::c_void);
    if !((*((((&raw mut (*(gp_hif_rtpm_ctx)).clients)) as *mut *mut hif_rtpm_client)).wrapping_offset((id) as isize))).is_null() {
        { let __lp = ((&raw mut (*((*((((&raw mut (*(gp_hif_rtpm_ctx)).clients)) as *mut *mut hif_rtpm_client)).wrapping_offset((id) as isize)))).last_busy_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        (*((*((((&raw mut (*(gp_hif_rtpm_ctx)).clients)) as *mut *mut hif_rtpm_client)).wrapping_offset((id) as isize)))).last_busy_ts = ((*(gp_hif_rtpm_ctx)).stats).last_busy_ts;
    }
}

// source line 1103
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_rtpm_set_client_job(mut client_id: u32) {
    let mut pm_state: i32 = 0 as i32;
    if (!(!((*((((&raw mut (*(gp_hif_rtpm_ctx)).clients)) as *mut *mut hif_rtpm_client)).wrapping_offset((client_id) as isize))).is_null())) {
        return;
    }
    qdf_spin_lock_bh((((&raw mut (*(gp_hif_rtpm_ctx)).runtime_lock)) as *mut qdf_spinlock), ((b"hif_rtpm_set_client_job\0".as_ptr()) as *const u8));
    pm_state = qdf_atomic_read((((&raw mut (*(gp_hif_rtpm_ctx)).pm_state)) as *mut atomic_t));
    if ((((pm_state) <= ((2 as i32)))) && (((*((*((((&raw mut (*(gp_hif_rtpm_ctx)).clients)) as *mut *mut hif_rtpm_client)).wrapping_offset((client_id) as isize)))).hif_rtpm_cbk).is_some())) {
        (((*((*((((&raw mut (*(gp_hif_rtpm_ctx)).clients)) as *mut *mut hif_rtpm_client)).wrapping_offset((client_id) as isize)))).hif_rtpm_cbk).unwrap_unchecked())();
    } else {
        __qdf_set_bit(client_id, (((&raw mut (*(gp_hif_rtpm_ctx)).pending_job)) as *mut u64));
    }
    qdf_spin_unlock_bh((((&raw mut (*(gp_hif_rtpm_ctx)).runtime_lock)) as *mut qdf_spinlock));
}

// source line 1125
unsafe extern "C" fn hif_rtpm_pending_job() {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(gp_hif_rtpm_ctx)).client_count))) { break '__kf_loop_1; }
            if __qdf_test_and_clear_bit(((i) as u32), (((&raw mut (*(gp_hif_rtpm_ctx)).pending_job)) as *mut u64)) {
                qdf_spin_unlock_bh((((&raw mut (*(gp_hif_rtpm_ctx)).runtime_lock)) as *mut qdf_spinlock));
                if ((*((*((((&raw mut (*(gp_hif_rtpm_ctx)).clients)) as *mut *mut hif_rtpm_client)).wrapping_offset((i) as isize)))).hif_rtpm_cbk).is_some() {
                    (((*((*((((&raw mut (*(gp_hif_rtpm_ctx)).clients)) as *mut *mut hif_rtpm_client)).wrapping_offset((i) as isize)))).hif_rtpm_cbk).unwrap_unchecked())();
                }
                qdf_spin_lock_bh((((&raw mut (*(gp_hif_rtpm_ctx)).runtime_lock)) as *mut qdf_spinlock), ((b"hif_rtpm_pending_job\0".as_ptr()) as *const u8));
            }
        }
    }
}

// source line 1141
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_rtpm_print_prevent_list() {
    let mut client: *mut hif_rtpm_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_rtpm_client);
    let mut ctx: *mut hif_pm_runtime_lock = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_pm_runtime_lock);
    let mut str_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut i: i32 = 0 as i32;
    let mut prevent_list_count: i32 = 0 as i32;
    let mut len: i32 = (0 as i32);
    str_buf = ((__qdf_mem_malloc((((200 as i32)) as u64), ((b"hif_rtpm_print_prevent_list\0".as_ptr()) as *const u8), (((1148 as i32)) as u32))) as *mut u8);
    if (!(!(str_buf).is_null())) {
        return;
    }
    qdf_spin_lock((((&raw mut (*(gp_hif_rtpm_ctx)).prevent_list_lock)) as *mut qdf_spinlock), ((b"hif_rtpm_print_prevent_list\0".as_ptr()) as *const u8));
    prevent_list_count = (((*(gp_hif_rtpm_ctx)).prevent_cnt) as i32);
    if (prevent_list_count) != 0 {
        {
            ctx = { {
}
((((((((*((((&raw mut (*(gp_hif_rtpm_ctx)).prevent_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hif_pm_runtime_lock) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut hif_pm_runtime_lock = { {
}
(((((((((*(ctx)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hif_pm_runtime_lock) }; ctx = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(ctx)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(gp_hif_rtpm_ctx)).prevent_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                { let __old = len; let __nv = __old.wrapping_add(scnprintf((str_buf).wrapping_offset((len) as isize), (((((200 as i32)).wrapping_sub(len))) as u64), ((b"%s \0".as_ptr()) as *const u8), (*(ctx)).name)); len = __nv; __nv };
            }
        }
    }
    qdf_spin_unlock((((&raw mut (*(gp_hif_rtpm_ctx)).prevent_list_lock)) as *mut qdf_spinlock));
    if (prevent_list_count) != 0 {
        qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: prevent_suspend_cnt %u, prevent_list: %s\0".as_ptr()) as *const u8), ((b"hif_rtpm_print_prevent_list\0".as_ptr()) as *const u8), prevent_list_count, str_buf);
    }
    __qdf_mem_free(((str_buf) as *mut core::ffi::c_void));
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((10 as i32)))) { break '__kf_loop_2; }
            client = (*((((&raw mut (*(gp_hif_rtpm_ctx)).clients)) as *mut *mut hif_rtpm_client)).wrapping_offset((i) as isize));
            if ((!(client).is_null()) && ((qdf_atomic_read((((&raw mut (*(client)).active_count)) as *mut atomic_t))) != 0)) {
                qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: client: %d: %s- active count: %d\0".as_ptr()) as *const u8), ((b"hif_rtpm_print_prevent_list\0".as_ptr()) as *const u8), i, hif_rtpm_id_to_string(((i) as u32)), qdf_atomic_read((((&raw mut (*(client)).active_count)) as *mut atomic_t)));
            }
        }
    }
}

// source line 1182
unsafe extern "C" fn hif_rtpm_is_suspend_allowed() -> bool {
    if (((!(!(gp_hif_rtpm_ctx).is_null()))) || ((!((*(gp_hif_rtpm_ctx)).enable_rpm)))) {
        return ((0 as i32)) != 0;
    }
    if (!((hif_rtpm_read_usage_count()) != 0)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1193
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_rtpm_suspend_lock() {
    qdf_spin_lock_irqsave((((&raw mut (*(gp_hif_rtpm_ctx)).runtime_suspend_lock)) as *mut qdf_spinlock), ((b"hif_rtpm_suspend_lock\0".as_ptr()) as *const u8));
}

// source line 1198
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_rtpm_suspend_unlock() {
    qdf_spin_unlock_irqrestore((((&raw mut (*(gp_hif_rtpm_ctx)).runtime_suspend_lock)) as *mut qdf_spinlock));
}

// source line 1210
#[inline(always)]
unsafe extern "C" fn hif_rtpm_set_state(mut state: u32) {
    qdf_atomic_set((((&raw mut (*(gp_hif_rtpm_ctx)).pm_state)) as *mut atomic_t), ((state) as i32));
}

// source line 1215
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_rtpm_get_state() -> i32 {
    return qdf_atomic_read((((&raw mut (*(gp_hif_rtpm_ctx)).pm_state)) as *mut atomic_t));
}

// source line 1220
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_pre_runtime_suspend(mut hif_ctx: *mut hif_opaque_softc) -> i32 {
    if (!(hif_can_suspend_link(hif_ctx))) {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Runtime PM not supported for link up suspend\0".as_ptr()) as *const u8), ((b"hif_pre_runtime_suspend\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    qdf_spin_lock_bh((((&raw mut (*(gp_hif_rtpm_ctx)).runtime_lock)) as *mut qdf_spinlock), ((b"hif_pre_runtime_suspend\0".as_ptr()) as *const u8));
    hif_rtpm_set_state((((4 as i32)) as u32));
    if (!(hif_rtpm_is_suspend_allowed())) {
        qdf_spin_unlock_bh((((&raw mut (*(gp_hif_rtpm_ctx)).runtime_lock)) as *mut qdf_spinlock));
        hif_rtpm_print_prevent_list();
        { let __lp = ((&raw mut ((*(gp_hif_rtpm_ctx)).stats).suspend_err_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        ((*(gp_hif_rtpm_ctx)).stats).suspend_err_ts = qdf_get_log_timestamp();
        qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Runtime PM not allowed now\0".as_ptr()) as *const u8), ((b"hif_pre_runtime_suspend\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    qdf_spin_unlock_bh((((&raw mut (*(gp_hif_rtpm_ctx)).runtime_lock)) as *mut qdf_spinlock));
    return (0 as i32);
}

// source line 1245
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_process_runtime_suspend_success() {
    hif_rtpm_set_state((((5 as i32)) as u32));
    { let __lp = ((&raw mut ((*(gp_hif_rtpm_ctx)).stats).suspend_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    ((*(gp_hif_rtpm_ctx)).stats).suspend_ts = qdf_get_log_timestamp();
}

// source line 1252
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_process_runtime_suspend_failure() {
    qdf_spin_lock_bh((((&raw mut (*(gp_hif_rtpm_ctx)).runtime_lock)) as *mut qdf_spinlock), ((b"hif_process_runtime_suspend_failure\0".as_ptr()) as *const u8));
    hif_rtpm_set_state((((1 as i32)) as u32));
    hif_rtpm_pending_job();
    qdf_spin_unlock_bh((((&raw mut (*(gp_hif_rtpm_ctx)).runtime_lock)) as *mut qdf_spinlock));
    { let __lp = ((&raw mut ((*(gp_hif_rtpm_ctx)).stats).suspend_err_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    ((*(gp_hif_rtpm_ctx)).stats).suspend_err_ts = qdf_get_log_timestamp();
    ((*(gp_hif_rtpm_ctx)).stats).last_busy_ts = qdf_get_log_timestamp();
    hif_rtpm_mark_last_busy((0 as u32));
}

// source line 1265
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_pre_runtime_resume() {
    qdf_spin_lock_bh((((&raw mut (*(gp_hif_rtpm_ctx)).runtime_lock)) as *mut qdf_spinlock), ((b"hif_pre_runtime_resume\0".as_ptr()) as *const u8));
    hif_rtpm_set_monitor_wake_intr((0 as i32));
    hif_rtpm_set_state((((3 as i32)) as u32));
    qdf_spin_unlock_bh((((&raw mut (*(gp_hif_rtpm_ctx)).runtime_lock)) as *mut qdf_spinlock));
}

// source line 1273
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_process_runtime_resume_linkup() {
    qdf_spin_lock_bh((((&raw mut (*(gp_hif_rtpm_ctx)).runtime_lock)) as *mut qdf_spinlock), ((b"hif_process_runtime_resume_linkup\0".as_ptr()) as *const u8));
    hif_rtpm_set_state((((2 as i32)) as u32));
    hif_rtpm_pending_job();
    qdf_spin_unlock_bh((((&raw mut (*(gp_hif_rtpm_ctx)).runtime_lock)) as *mut qdf_spinlock));
}

// source line 1281
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_process_runtime_resume_success() {
    hif_rtpm_set_state((((1 as i32)) as u32));
    { let __lp = ((&raw mut ((*(gp_hif_rtpm_ctx)).stats).resume_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    ((*(gp_hif_rtpm_ctx)).stats).resume_ts = qdf_get_log_timestamp();
    ((*(gp_hif_rtpm_ctx)).stats).last_busy_ts = ((*(gp_hif_rtpm_ctx)).stats).resume_ts;
    hif_rtpm_mark_last_busy((0 as u32));
}

// source line 1290
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_runtime_suspend(mut hif_ctx: *mut hif_opaque_softc) -> i32 {
    let mut errno: i32 = 0 as i32;
    '__lbl_bus_resume: {
        errno = hif_bus_suspend(hif_ctx);
        if (errno) != 0 {
            qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed bus suspend: %d\0".as_ptr()) as *const u8), ((b"hif_runtime_suspend\0".as_ptr()) as *const u8), errno);
            return errno;
        }
        hif_rtpm_set_monitor_wake_intr((1 as i32));
        errno = hif_bus_suspend_noirq(hif_ctx);
        if (errno) != 0 {
            qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed bus suspend noirq: %d\0".as_ptr()) as *const u8), ((b"hif_runtime_suspend\0".as_ptr()) as *const u8), errno);
            hif_rtpm_set_monitor_wake_intr((0 as i32));
            break '__lbl_bus_resume;
        }
        return (0 as i32);
    } // label: bus_resume
    {
        if (!((!((hif_bus_resume(hif_ctx)) != 0)))) {
        }
    }
    return errno;
    0 as i32
}

// source line 1317
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_runtime_resume(mut hif_ctx: *mut hif_opaque_softc) -> i32 {
    let mut errno: i32 = 0 as i32;
    {
        if (!((!((hif_bus_resume_noirq(hif_ctx)) != 0)))) {
        }
    }
    errno = hif_bus_resume(hif_ctx);
    if (errno) != 0 {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed runtime resume: %d\0".as_ptr()) as *const u8), ((b"hif_runtime_resume\0".as_ptr()) as *const u8), errno);
    }
    return errno;
}

// source line 1329
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_fastpath_resume(mut hif_ctx: *mut hif_opaque_softc) {
    let mut scn: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    let mut ce_state: *mut CE_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut CE_state);
    if (!(!(scn).is_null())) {
        return;
    }
    if (*(scn)).fastpath_mode_on {
        if ((hif_target_sleep_state_adjust(scn, ((0 as i32)) != 0, ((1 as i32)) != 0)) < ((0 as i32))) {
            return;
        }
        ce_state = (((*((((&raw mut (*(scn)).ce_id_to_state)) as *mut *mut core::ffi::c_void)).wrapping_offset(((4 as i32)) as isize))) as *mut CE_state);
        qdf_spin_lock_bh((((&raw mut (*(ce_state)).ce_index_lock)) as *mut qdf_spinlock), ((b"hif_fastpath_resume\0".as_ptr()) as *const u8));
        iowrite32((*((*(ce_state)).src_ring)).write_index, ((((((*(scn)).mem) as *mut u8).wrapping_offset(((((*(ce_state)).ctrl_addr).wrapping_add((*((*(scn)).targetdef)).d_SR_WR_INDEX_ADDRESS))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        qdf_spin_unlock_bh((((&raw mut (*(ce_state)).ce_index_lock)) as *mut qdf_spinlock));
        hif_target_sleep_state_adjust(scn, ((1 as i32)) != 0, ((0 as i32)) != 0);
    }
}

