// ===========================================================================
// LAYER 1: Module Core Logic — ipa_gsb
// Source: qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_clients/ipa_gsb.c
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
    pub static mut dent: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    pub static mut dfile_stats: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    pub static mut dbg_buff: [u8; 512] = [0 as u8; 512];
    pub static mut ipa_gsb_ctx: *mut ipa_gsb_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_gsb_context);
    pub static ipa_gsb_stats_ops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.read = Some(ipa_gsb_debugfs_stats);
__init } };
}
use __globals::dent;
use __globals::dfile_stats;
use __globals::dbg_buff;
use __globals::ipa_gsb_ctx;
use __globals::ipa_gsb_stats_ops;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_bridge_init: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_bridge_init ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_bridge_cleanup: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_bridge_cleanup ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_bridge_connect: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_bridge_connect ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_bridge_disconnect: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_bridge_disconnect ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_bridge_resume: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_bridge_resume ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_bridge_suspend: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_bridge_suspend ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_bridge_set_perf_profile: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_bridge_set_perf_profile ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_bridge_tx_dp: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_bridge_tx_dp ; .previous");

// source line 177
unsafe extern "C" fn ipa_gsb_debugfs_stats(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut i: i32 = 0 as i32;
    let mut nbytes: i32 = (0 as i32);
    let mut iface: *mut ipa_gsb_iface_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_gsb_iface_info);
    let mut iface_stats: stats = core::mem::zeroed::<stats>();
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((5 as i32)))) { break '__kf_loop_1; }
            iface = (*((((&raw mut (*(ipa_gsb_ctx)).iface)) as *mut *mut ipa_gsb_iface_info)).wrapping_offset((i) as isize));
            if ((iface) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_gsb_iface_info))) {
                iface_stats = (*(iface)).iface_stats;
                { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf((((((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize))) as *mut u8), (((((512 as i32)).wrapping_sub(nbytes))) as u64), ((b"netdev: %s\n\0".as_ptr()) as *const u8), (((&raw mut (*(iface)).netdev_name)) as *mut u8))); nbytes = __nv; __nv };
                { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf((((((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize))) as *mut u8), (((((512 as i32)).wrapping_sub(nbytes))) as u64), ((b"UL packets: %lld\n\0".as_ptr()) as *const u8), (iface_stats).num_ul_packets)); nbytes = __nv; __nv };
                { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf((((((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize))) as *mut u8), (((((512 as i32)).wrapping_sub(nbytes))) as u64), ((b"DL packets: %lld\n\0".as_ptr()) as *const u8), (iface_stats).num_dl_packets)); nbytes = __nv; __nv };
                { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf((((((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize))) as *mut u8), (((((512 as i32)).wrapping_sub(nbytes))) as u64), ((b"packets with insufficient headroom: %lld\n\0".as_ptr()) as *const u8), (iface_stats).num_insufficient_headroom_packets)); nbytes = __nv; __nv };
            }
        }
    }
    return simple_read_from_buffer(((ubuf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (dbg_buff))) as *mut u8)) as *const core::ffi::c_void), ((nbytes) as u64));
}

// source line 218
unsafe extern "C" fn ipa_gsb_debugfs_init() {
    let mut read_only_mode: u32 = 0 as u32;
    '__lbl_fail: {
        read_only_mode = (((292 as i32)) as u32);
        dent = debugfs_create_dir(((b"ipa_gsb\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry));
        if (!(!(dent).is_null())) {
            {
                { {
}
_printk(((b"\x013ipa_gsb %s:%d fail to create folder ipa_gsb\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_debugfs_init\0".as_ptr()) as *const u8), (224 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d fail to create folder ipa_gsb\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_debugfs_init\0".as_ptr()) as *const u8), (224 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d fail to create folder ipa_gsb\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_debugfs_init\0".as_ptr()) as *const u8), (224 as i32));
                    }
                }
            }
            return;
        }
        dfile_stats = debugfs_create_file_full(((b"stats\0".as_ptr()) as *const u8), ((read_only_mode) as u16), dent, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (ipa_gsb_stats_ops))) as *const file_operations));
        if (((!(!(dfile_stats).is_null()))) || ((((__kforge_is_err(((dfile_stats) as *const core::ffi::c_void))) as i32)) != 0)) {
            {
                { {
}
_printk(((b"\x013ipa_gsb %s:%d fail to create file stats\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_debugfs_init\0".as_ptr()) as *const u8), (232 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d fail to create file stats\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_debugfs_init\0".as_ptr()) as *const u8), (232 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d fail to create file stats\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_debugfs_init\0".as_ptr()) as *const u8), (232 as i32));
                    }
                }
            }
            break '__lbl_fail;
        }
        return;
    } // label: fail
    debugfs_remove(dent);
}

// source line 242
unsafe extern "C" fn ipa_gsb_debugfs_destroy() {
    debugfs_remove(dent);
}

// source line 256
unsafe extern "C" fn ipa_gsb_driver_init(mut params: *mut odu_bridge_params) -> i32 {
    let mut i: i32 = 0 as i32;
    if (!(ipa_is_ready())) {
        {
            { {
}
_printk(((b"\x013ipa_gsb %s:%d IPA is not ready\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_driver_init\0".as_ptr()) as *const u8), (261 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d IPA is not ready\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_driver_init\0".as_ptr()) as *const u8), (261 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d IPA is not ready\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_driver_init\0".as_ptr()) as *const u8), (261 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    ipa_gsb_ctx = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((264u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((264u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_gsb_context);
    if (!(!(ipa_gsb_ctx).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(ipa_gsb_ctx)).lock)) as *mut mutex), ((b"&ipa_gsb_ctx->lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((5 as i32)))) { break '__kf_loop_1; }
            {
                static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
                __mutex_init((((((((&raw mut (*(ipa_gsb_ctx)).iface_lock)) as *mut mutex)).wrapping_offset((i) as isize))) as *mut mutex), ((b"&ipa_gsb_ctx->iface_lock[i]\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
            }
            {
                spinlock_check((((((((&raw mut (*(ipa_gsb_ctx)).iface_spinlock)) as *mut spinlock)).wrapping_offset((i) as isize))) as *mut spinlock));
                (*((((((((&raw mut (*(ipa_gsb_ctx)).iface_spinlock)) as *mut spinlock)).wrapping_offset((i) as isize))) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
            }
        }
    }
    ipa_gsb_debugfs_init();
    return (0 as i32);
}

// source line 281
unsafe extern "C" fn ipa_gsb_commit_partial_hdr(mut iface_info: *mut ipa_gsb_iface_info) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut hdr: *mut ipa_ioc_add_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_add_hdr);
    if (!(!(iface_info).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_gsb %s:%d invalid input\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_commit_partial_hdr\0".as_ptr()) as *const u8), (287 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d invalid input\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_commit_partial_hdr\0".as_ptr()) as *const u8), (287 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d invalid input\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_commit_partial_hdr\0".as_ptr()) as *const u8), (287 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    hdr = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((620 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((620 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_ioc_add_hdr);
    if (!(!(hdr).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(hdr)).commit = (0 as u8);
    (*(hdr)).num_hdrs = (((2 as i32)) as u8);
    snprintf((((&raw mut ((*((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset(((0 as i32)) as isize))).name)) as *mut u8), (32u64), ((b"%s_ipv4\0".as_ptr()) as *const u8), (((&raw mut (*(iface_info)).netdev_name)) as *mut u8));
    snprintf((((&raw mut ((*((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset(((1 as i32)) as isize))).name)) as *mut u8), (32u64), ((b"%s_ipv6\0".as_ptr()) as *const u8), (((&raw mut (*(iface_info)).netdev_name)) as *mut u8));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            ((*((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset((i) as isize))).hdr_len = (((60 as u64)) as u8);
            ((*((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset((i) as isize))).r#type = (((1 as i32)) as u32);
            ((*((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset((i) as isize))).is_partial = (((1 as i32)) as u8);
            ((*((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset((i) as isize))).is_eth2_ofst_valid = (((1 as i32)) as u8);
            ((*((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset((i) as isize))).eth2_ofst = (((46 as u64)) as u16);
            (*((((&raw mut ((*((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset((i) as isize))).hdr)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (*(iface_info)).iface_hdl;
            memcpy((((((((((&raw mut ((*((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset((i) as isize))).hdr)) as *mut u8)).wrapping_offset(((52 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(iface_info)).device_ethaddr)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64));
            if ((i) == ((0 as i32))) {
                (*((((((((&raw mut ((*((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset((i) as isize))).hdr)) as *mut u8)).wrapping_offset(((16 as i32)) as isize)).wrapping_offset(((42 as i32)) as isize)) as *mut u16))) = (((((((8 as i32)) as u16)) as i32)) as u16);
            } else {
                (*((((((((&raw mut ((*((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset((i) as isize))).hdr)) as *mut u8)).wrapping_offset(((16 as i32)) as isize)).wrapping_offset(((42 as i32)) as isize)) as *mut u16))) = (((((((56710 as i32)) as u16)) as i32)) as u16);
            }
        }
    }
    if (ipa_add_hdr(hdr)) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_gsb %s:%d fail to add partial headers\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_commit_partial_hdr\0".as_ptr()) as *const u8), (336 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d fail to add partial headers\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_commit_partial_hdr\0".as_ptr()) as *const u8), (336 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d fail to add partial headers\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_commit_partial_hdr\0".as_ptr()) as *const u8), (336 as i32));
                }
            }
        }
        kfree(((hdr) as *const core::ffi::c_void));
        return ((14 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_2; }
            (*((((&raw mut (*(iface_info)).partial_hdr_hdl)) as *mut u32)).wrapping_offset((i) as isize)) = ((*((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset((i) as isize))).hdr_hdl;
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d added partial hdr hdl for ipv4: %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_commit_partial_hdr\0".as_ptr()) as *const u8), (346 as i32), (*((((&raw mut (*(iface_info)).partial_hdr_hdl)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d added partial hdr hdl for ipv4: %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_commit_partial_hdr\0".as_ptr()) as *const u8), (346 as i32), (*((((&raw mut (*(iface_info)).partial_hdr_hdl)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d added partial hdr hdl for ipv6: %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_commit_partial_hdr\0".as_ptr()) as *const u8), (348 as i32), (*((((&raw mut (*(iface_info)).partial_hdr_hdl)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d added partial hdr hdl for ipv6: %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_commit_partial_hdr\0".as_ptr()) as *const u8), (348 as i32), (*((((&raw mut (*(iface_info)).partial_hdr_hdl)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
            }
        }
    }
    kfree(((hdr) as *const core::ffi::c_void));
    return (0 as i32);
}

// source line 354
unsafe extern "C" fn ipa_gsb_delete_partial_hdr(mut iface_info: *mut ipa_gsb_iface_info) {
    let mut del_hdr: *mut ipa_ioc_del_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_del_hdr);
    del_hdr = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((20 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((20 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_ioc_del_hdr);
    if (!(!(del_hdr).is_null())) {
        return;
    }
    (*(del_hdr)).commit = (((1 as i32)) as u8);
    (*(del_hdr)).num_hdls = (((2 as i32)) as u8);
    ((*((((&raw mut (*(del_hdr)).hdl)) as *mut ipa_hdr_del)).wrapping_offset(((0 as i32)) as isize))).hdl = (*((((&raw mut (*(iface_info)).partial_hdr_hdl)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    ((*((((&raw mut (*(del_hdr)).hdl)) as *mut ipa_hdr_del)).wrapping_offset(((1 as i32)) as isize))).hdl = (*((((&raw mut (*(iface_info)).partial_hdr_hdl)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
    if ((ipa_del_hdr(del_hdr)) != ((0 as i32))) {
        { {
}
_printk(((b"\x013ipa_gsb %s:%d failed to delete partial hdr\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_delete_partial_hdr\0".as_ptr()) as *const u8), (369 as i32)) };
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d failed to delete partial hdr\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_delete_partial_hdr\0".as_ptr()) as *const u8), (369 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d failed to delete partial hdr\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_delete_partial_hdr\0".as_ptr()) as *const u8), (369 as i32));
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d deleted partial hdr hdl for ipv4: %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_delete_partial_hdr\0".as_ptr()) as *const u8), (372 as i32), (*((((&raw mut (*(iface_info)).partial_hdr_hdl)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d deleted partial hdr hdl for ipv4: %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_delete_partial_hdr\0".as_ptr()) as *const u8), (372 as i32), (*((((&raw mut (*(iface_info)).partial_hdr_hdl)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d deleted partial hdr hdl for ipv6: %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_delete_partial_hdr\0".as_ptr()) as *const u8), (374 as i32), (*((((&raw mut (*(iface_info)).partial_hdr_hdl)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d deleted partial hdr hdl for ipv6: %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_delete_partial_hdr\0".as_ptr()) as *const u8), (374 as i32), (*((((&raw mut (*(iface_info)).partial_hdr_hdl)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
            }
        }
    }
    kfree(((del_hdr) as *const core::ffi::c_void));
}

// source line 379
unsafe extern "C" fn ipa_gsb_reg_intf_props(mut iface_info: *mut ipa_gsb_iface_info) -> i32 {
    let mut tx: ipa_tx_intf = core::mem::zeroed::<ipa_tx_intf>();
    let mut rx: ipa_rx_intf = core::mem::zeroed::<ipa_rx_intf>();
    let mut tx_prop: [ipa_ioc_tx_intf_prop; 2] = core::mem::zeroed::<[ipa_ioc_tx_intf_prop; 2]>();
    let mut rx_prop: [ipa_ioc_rx_intf_prop; 2] = core::mem::zeroed::<[ipa_ioc_rx_intf_prop; 2]>();
    (tx).num_props = (((2 as i32)) as u32);
    (tx).prop = (((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop);
    memset((((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)) as *mut core::ffi::c_void), (0 as i32), (400u64));
    ((*((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)).wrapping_offset(((0 as i32)) as isize))).ip = (0 as u32);
    ((*((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)).wrapping_offset(((0 as i32)) as isize))).dst_pipe = (((39 as i32)) as u32);
    ((*((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)).wrapping_offset(((0 as i32)) as isize))).hdr_l2_type = (((1 as i32)) as u32);
    snprintf((((&raw mut ((*((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)).wrapping_offset(((0 as i32)) as isize))).hdr_name)) as *mut u8), (32u64), ((b"%s_ipv4\0".as_ptr()) as *const u8), (((&raw mut (*(iface_info)).netdev_name)) as *mut u8));
    ((*((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)).wrapping_offset(((1 as i32)) as isize))).ip = (((1 as i32)) as u32);
    ((*((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)).wrapping_offset(((1 as i32)) as isize))).dst_pipe = (((39 as i32)) as u32);
    ((*((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)).wrapping_offset(((1 as i32)) as isize))).hdr_l2_type = (((1 as i32)) as u32);
    snprintf((((&raw mut ((*((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)).wrapping_offset(((1 as i32)) as isize))).hdr_name)) as *mut u8), (32u64), ((b"%s_ipv6\0".as_ptr()) as *const u8), (((&raw mut (*(iface_info)).netdev_name)) as *mut u8));
    (rx).num_props = (((2 as i32)) as u32);
    (rx).prop = (((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop);
    memset((((((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop)) as *mut core::ffi::c_void), (0 as i32), (328u64));
    ((*((((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop)).wrapping_offset(((0 as i32)) as isize))).ip = (0 as u32);
    ((*((((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop)).wrapping_offset(((0 as i32)) as isize))).src_pipe = (((38 as i32)) as u32);
    ((*((((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop)).wrapping_offset(((0 as i32)) as isize))).hdr_l2_type = (((1 as i32)) as u32);
    { let __lp = ((&raw mut (((*((((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop)).wrapping_offset(((0 as i32)) as isize))).attrib).attrib_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16384 as u64)) as u32))); *__lp = __nv; __nv };
    (((*((((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop)).wrapping_offset(((0 as i32)) as isize))).attrib).meta_data = (((*(iface_info)).iface_hdl) as u32);
    (((*((((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop)).wrapping_offset(((0 as i32)) as isize))).attrib).meta_data_mask = (((255 as i32)) as u32);
    ((*((((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop)).wrapping_offset(((1 as i32)) as isize))).ip = (((1 as i32)) as u32);
    ((*((((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop)).wrapping_offset(((1 as i32)) as isize))).src_pipe = (((38 as i32)) as u32);
    ((*((((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop)).wrapping_offset(((1 as i32)) as isize))).hdr_l2_type = (((1 as i32)) as u32);
    { let __lp = ((&raw mut (((*((((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop)).wrapping_offset(((1 as i32)) as isize))).attrib).attrib_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16384 as u64)) as u32))); *__lp = __nv; __nv };
    (((*((((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop)).wrapping_offset(((1 as i32)) as isize))).attrib).meta_data = (((*(iface_info)).iface_hdl) as u32);
    (((*((((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop)).wrapping_offset(((1 as i32)) as isize))).attrib).meta_data_mask = (((255 as i32)) as u32);
    if (ipa_register_intf((((((&raw mut (*(iface_info)).netdev_name)) as *mut u8)) as *const u8), (((((&raw mut (tx))) as *mut ipa_tx_intf)) as *const ipa_tx_intf), (((((&raw mut (rx))) as *mut ipa_rx_intf)) as *const ipa_rx_intf))) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_gsb %s:%d fail to add interface prop\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_reg_intf_props\0".as_ptr()) as *const u8), (423 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d fail to add interface prop\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_reg_intf_props\0".as_ptr()) as *const u8), (423 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d fail to add interface prop\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_reg_intf_props\0".as_ptr()) as *const u8), (423 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 430
unsafe extern "C" fn ipa_gsb_dereg_intf_props(mut iface_info: *mut ipa_gsb_iface_info) {
    if ((ipa_deregister_intf((((((&raw mut (*(iface_info)).netdev_name)) as *mut u8)) as *const u8))) != ((0 as i32))) {
        { {
}
_printk(((b"\x013ipa_gsb %s:%d fail to dereg intf props\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_dereg_intf_props\0".as_ptr()) as *const u8), (433 as i32)) };
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d fail to dereg intf props\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_dereg_intf_props\0".as_ptr()) as *const u8), (433 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d fail to dereg intf props\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_dereg_intf_props\0".as_ptr()) as *const u8), (433 as i32));
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d deregistered iface props for %s\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_dereg_intf_props\0".as_ptr()) as *const u8), (436 as i32), (((&raw mut (*(iface_info)).netdev_name)) as *mut u8));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d deregistered iface props for %s\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_dereg_intf_props\0".as_ptr()) as *const u8), (436 as i32), (((&raw mut (*(iface_info)).netdev_name)) as *mut u8));
            }
        }
    }
}

// source line 439
unsafe extern "C" fn ipa_gsb_pm_cb(mut user_data: *mut core::ffi::c_void, mut event: u32) {
    let mut i: i32 = 0 as i32;
    if ((event) != ((((1 as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013ipa_gsb %s:%d Unexpected event %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_pm_cb\0".as_ptr()) as *const u8), (444 as i32), event) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d Unexpected event %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_pm_cb\0".as_ptr()) as *const u8), (444 as i32), event);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d Unexpected event %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_pm_cb\0".as_ptr()) as *const u8), (444 as i32), event);
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_gsb_213();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return;
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d wake up clients\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_pm_cb\0".as_ptr()) as *const u8), (449 as i32));
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((5 as i32)))) { break '__kf_loop_1; }
            if (((*((((&raw mut (*(ipa_gsb_ctx)).iface)) as *mut *mut ipa_gsb_iface_info)).wrapping_offset((i) as isize))) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_gsb_iface_info))) {
                (((*((*((((&raw mut (*(ipa_gsb_ctx)).iface)) as *mut *mut ipa_gsb_iface_info)).wrapping_offset((i) as isize)))).wakeup_request).unwrap_unchecked())((*((*((((&raw mut (*(ipa_gsb_ctx)).iface)) as *mut *mut ipa_gsb_iface_info)).wrapping_offset((i) as isize)))).r#priv);
            }
        }
    }
}

// source line 456
unsafe extern "C" fn ipa_gsb_register_pm() -> i32 {
    let mut reg_params: ipa_pm_register_params = core::mem::zeroed::<ipa_pm_register_params>();
    let mut ret: i32 = 0 as i32;
    '__lbl_fail_pm_reg: {
        '__lbl_fail_pm_cons: {
            memset((((((&raw mut (reg_params))) as *mut ipa_pm_register_params)) as *mut core::ffi::c_void), (0 as i32), (32u64));
            (reg_params).name = ((b"ipa_gsb\0".as_ptr()) as *const u8);
            (reg_params).callback = Some(ipa_gsb_pm_cb);
            (reg_params).user_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            (reg_params).group = (0 as u32);
            ret = ipa_pm_register((((&raw mut (reg_params))) as *mut ipa_pm_register_params), (((&raw mut (*(ipa_gsb_ctx)).pm_hdl)) as *mut u32));
            if (ret) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_gsb %s:%d fail to register with PM %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_register_pm\0".as_ptr()) as *const u8), (470 as i32), ret) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d fail to register with PM %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_register_pm\0".as_ptr()) as *const u8), (470 as i32), ret);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d fail to register with PM %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_register_pm\0".as_ptr()) as *const u8), (470 as i32), ret);
                        }
                    }
                }
                break '__lbl_fail_pm_reg;
            }
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d ipa pm hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_register_pm\0".as_ptr()) as *const u8), (473 as i32), (*(ipa_gsb_ctx)).pm_hdl);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d ipa pm hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_register_pm\0".as_ptr()) as *const u8), (473 as i32), (*(ipa_gsb_ctx)).pm_hdl);
                    }
                }
            }
            ret = ipa_pm_associate_ipa_cons_to_client((*(ipa_gsb_ctx)).pm_hdl, (((39 as i32)) as u32));
            if (ret) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_gsb %s:%d fail to associate cons with PM %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_register_pm\0".as_ptr()) as *const u8), (478 as i32), ret) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d fail to associate cons with PM %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_register_pm\0".as_ptr()) as *const u8), (478 as i32), ret);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d fail to associate cons with PM %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_register_pm\0".as_ptr()) as *const u8), (478 as i32), ret);
                        }
                    }
                }
                break '__lbl_fail_pm_cons;
            }
            return (0 as i32);
        } // label: fail_pm_cons
        ipa_pm_deregister((*(ipa_gsb_ctx)).pm_hdl);
        (*(ipa_gsb_ctx)).pm_hdl = (((!((0 as i32)))) as u32);
    } // label: fail_pm_reg
    return ret;
    0 as i32
}

// source line 491
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_bridge_init(mut params: *mut ipa_bridge_init_params, mut hdl: *mut u32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut new_intf: *mut ipa_gsb_iface_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_gsb_iface_info);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_fail_alloc_mem: {
        '__lbl_fail_partial_hdr: {
            '__lbl_fail_reg_intf_props: {
                '__lbl_fail_register_pm: {
                    if (((((((((((!(!(params).is_null()))) || ((!(((*(params)).wakeup_request).is_some()))))) || ((!(!(hdl).is_null()))))) || ((!(!(((*(params)).info).netdev_name).is_null()))))) || ((!((((*(params)).info).tx_dp_notify).is_some()))))) || ((!((((*(params)).info).send_dl_skb).is_some())))) {
                        {
                            { {
}
_printk(((b"\x013ipa_gsb %s:%d Invalid parameters\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_init\0".as_ptr()) as *const u8), (499 as i32)) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d Invalid parameters\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_init\0".as_ptr()) as *const u8), (499 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d Invalid parameters\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_init\0".as_ptr()) as *const u8), (499 as i32));
                                }
                            }
                        }
                        return ((22 as i32)).wrapping_neg();
                    }
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d netdev_name: %s\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_init\0".as_ptr()) as *const u8), (503 as i32), ((*(params)).info).netdev_name);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d netdev_name: %s\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_init\0".as_ptr()) as *const u8), (503 as i32), ((*(params)).info).netdev_name);
                            }
                        }
                    }
                    if ((ipa_gsb_ctx) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_gsb_context))) {
                        ret = ipa_gsb_driver_init((((&raw mut (*(params)).info)) as *mut odu_bridge_params));
                        if (ret) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa_gsb %s:%d fail to init ipa gsb driver\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_init\0".as_ptr()) as *const u8), (508 as i32)) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d fail to init ipa gsb driver\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_init\0".as_ptr()) as *const u8), (508 as i32));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d fail to init ipa gsb driver\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_init\0".as_ptr()) as *const u8), (508 as i32));
                                    }
                                }
                            }
                            return ((14 as i32)).wrapping_neg();
                        }
                        (*(ipa_gsb_ctx)).ipa_sys_desc_size = ((*(params)).info).ipa_desc_size;
                        {
                            (0 as i32);
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d desc size: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_init\0".as_ptr()) as *const u8), (513 as i32), (*(ipa_gsb_ctx)).ipa_sys_desc_size);
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d desc size: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_init\0".as_ptr()) as *const u8), (513 as i32), (*(ipa_gsb_ctx)).ipa_sys_desc_size);
                                }
                            }
                        }
                    }
                    mutex_lock((((&raw mut (*(ipa_gsb_ctx)).lock)) as *mut mutex));
                    if ((((*(params)).info).ipa_desc_size) != ((*(ipa_gsb_ctx)).ipa_sys_desc_size)) {
                        {
                            { {
}
_printk(((b"\x013ipa_gsb %s:%d unmatch: orig desc size %d, new desc size %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_init\0".as_ptr()) as *const u8), (521 as i32), (*(ipa_gsb_ctx)).ipa_sys_desc_size, ((*(params)).info).ipa_desc_size) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d unmatch: orig desc size %d, new desc size %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_init\0".as_ptr()) as *const u8), (521 as i32), (*(ipa_gsb_ctx)).ipa_sys_desc_size, ((*(params)).info).ipa_desc_size);
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d unmatch: orig desc size %d, new desc size %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_init\0".as_ptr()) as *const u8), (521 as i32), (*(ipa_gsb_ctx)).ipa_sys_desc_size, ((*(params)).info).ipa_desc_size);
                                }
                            }
                        }
                        mutex_unlock((((&raw mut (*(ipa_gsb_ctx)).lock)) as *mut mutex));
                        return ((14 as i32)).wrapping_neg();
                    }
                    {
                        i = (0 as i32);
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < ((5 as i32)))) { break '__kf_loop_1; }
                            if (((((((*((((&raw mut (*(ipa_gsb_ctx)).iface)) as *mut *mut ipa_gsb_iface_info)).wrapping_offset((i) as isize))) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_gsb_iface_info)))) && (((strnlen((((((&raw mut (*((*((((&raw mut (*(ipa_gsb_ctx)).iface)) as *mut *mut ipa_gsb_iface_info)).wrapping_offset((i) as isize)))).netdev_name)) as *mut u8)) as *const u8), (((32 as i32)) as u64))) == (strnlen(((*(params)).info).netdev_name, (((32 as i32)) as u64))))))) && (((strcmp((((((&raw mut (*((*((((&raw mut (*(ipa_gsb_ctx)).iface)) as *mut *mut ipa_gsb_iface_info)).wrapping_offset((i) as isize)))).netdev_name)) as *mut u8)) as *const u8), ((*(params)).info).netdev_name)) == ((0 as i32))))) {
                                {
                                    { {
}
_printk(((b"\x013ipa_gsb %s:%d intf was added before.\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_init\0".as_ptr()) as *const u8), (534 as i32)) };
                                    {
                                        if !(ipa3_get_ipc_logbuf()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d intf was added before.\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_init\0".as_ptr()) as *const u8), (534 as i32));
                                        }
                                    }
                                    {
                                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d intf was added before.\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_init\0".as_ptr()) as *const u8), (534 as i32));
                                        }
                                    }
                                }
                                mutex_unlock((((&raw mut (*(ipa_gsb_ctx)).lock)) as *mut mutex));
                                return ((14 as i32)).wrapping_neg();
                            }
                        }
                    }
                    if (((*(ipa_gsb_ctx)).num_iface) == ((5 as i32))) {
                        {
                            { {
}
_printk(((b"\x013ipa_gsb %s:%d reached maximum supported interfaces\0".as_ptr()) as *const u8), ((b"ipa_bridge_init\0".as_ptr()) as *const u8), (540 as i32)) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d reached maximum supported interfaces\0".as_ptr()) as *const u8), ((b"ipa_bridge_init\0".as_ptr()) as *const u8), (540 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d reached maximum supported interfaces\0".as_ptr()) as *const u8), ((b"ipa_bridge_init\0".as_ptr()) as *const u8), (540 as i32));
                                }
                            }
                        }
                        mutex_unlock((((&raw mut (*(ipa_gsb_ctx)).lock)) as *mut mutex));
                        return ((14 as i32)).wrapping_neg();
                    }
                    {
                        i = (0 as i32);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < ((5 as i32)))) { break '__kf_loop_2; }
                            if (!((*((((&raw mut (*(ipa_gsb_ctx)).iface_hdl)) as *mut bool)).wrapping_offset((i) as isize)))) {
                                (*((((&raw mut (*(ipa_gsb_ctx)).iface_hdl)) as *mut bool)).wrapping_offset((i) as isize)) = ((1 as i32)) != 0;
                                (*(hdl)) = ((i) as u32);
                                {
                                    (0 as i32);
                                    {
                                        if !(ipa3_get_ipc_logbuf()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d iface hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_init\0".as_ptr()) as *const u8), (549 as i32), (*(hdl)));
                                        }
                                    }
                                    {
                                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d iface hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_init\0".as_ptr()) as *const u8), (549 as i32), (*(hdl)));
                                        }
                                    }
                                }
                                break '__kf_loop_2;
                            }
                        }
                    }
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d intf was not added before, proceed.\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_init\0".as_ptr()) as *const u8), (553 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d intf was not added before, proceed.\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_init\0".as_ptr()) as *const u8), (553 as i32));
                            }
                        }
                    }
                    new_intf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((112u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((112u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_gsb_iface_info);
                    if ((new_intf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_gsb_iface_info))) {
                        ret = ((12 as i32)).wrapping_neg();
                        break '__lbl_fail_alloc_mem;
                    }
                    sized_strscpy((((&raw mut (*(new_intf)).netdev_name)) as *mut u8), ((*(params)).info).netdev_name, (32 as u64));
                    (*(new_intf)).wakeup_request = (*(params)).wakeup_request;
                    (*(new_intf)).r#priv = ((*(params)).info).r#priv;
                    (*(new_intf)).tx_dp_notify = ((*(params)).info).tx_dp_notify;
                    (*(new_intf)).send_dl_skb = ((*(params)).info).send_dl_skb;
                    (*(new_intf)).iface_hdl = (((*(hdl))) as u8);
                    memcpy((((((&raw mut (*(new_intf)).device_ethaddr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(params)).info).device_ethaddr)) as *mut u8)) as *const core::ffi::c_void), (6u64));
                    if ((ipa_gsb_commit_partial_hdr(new_intf)) != ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x013ipa_gsb %s:%d fail to commit partial hdrs\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_init\0".as_ptr()) as *const u8), (571 as i32)) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d fail to commit partial hdrs\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_init\0".as_ptr()) as *const u8), (571 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d fail to commit partial hdrs\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_init\0".as_ptr()) as *const u8), (571 as i32));
                                }
                            }
                        }
                        ret = ((14 as i32)).wrapping_neg();
                        break '__lbl_fail_partial_hdr;
                    }
                    if ((ipa_gsb_reg_intf_props(new_intf)) != ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x013ipa_gsb %s:%d fail to register interface props\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_init\0".as_ptr()) as *const u8), (577 as i32)) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d fail to register interface props\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_init\0".as_ptr()) as *const u8), (577 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d fail to register interface props\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_init\0".as_ptr()) as *const u8), (577 as i32));
                                }
                            }
                        }
                        ret = ((14 as i32)).wrapping_neg();
                        break '__lbl_fail_reg_intf_props;
                    }
                    if (((*(ipa_gsb_ctx)).num_iface) == ((0 as i32))) {
                        ret = ipa_gsb_register_pm();
                        if (ret) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa_gsb %s:%d fail to register with IPA PM %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_init\0".as_ptr()) as *const u8), (585 as i32), ret) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d fail to register with IPA PM %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_init\0".as_ptr()) as *const u8), (585 as i32), ret);
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d fail to register with IPA PM %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_init\0".as_ptr()) as *const u8), (585 as i32), ret);
                                    }
                                }
                            }
                            ret = ((14 as i32)).wrapping_neg();
                            break '__lbl_fail_register_pm;
                        }
                    }
                    (*((((&raw mut (*(ipa_gsb_ctx)).iface)) as *mut *mut ipa_gsb_iface_info)).wrapping_offset(((*(hdl))) as isize)) = new_intf;
                    { let __lp = ((&raw mut (*(ipa_gsb_ctx)).num_iface)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d num_iface %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_init\0".as_ptr()) as *const u8), (593 as i32), (*(ipa_gsb_ctx)).num_iface);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d num_iface %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_init\0".as_ptr()) as *const u8), (593 as i32), (*(ipa_gsb_ctx)).num_iface);
                            }
                        }
                    }
                    mutex_unlock((((&raw mut (*(ipa_gsb_ctx)).lock)) as *mut mutex));
                    return (0 as i32);
                } // label: fail_register_pm
                ipa_gsb_dereg_intf_props(new_intf);
            } // label: fail_reg_intf_props
            ipa_gsb_delete_partial_hdr(new_intf);
        } // label: fail_partial_hdr
        kfree(((new_intf) as *const core::ffi::c_void));
    } // label: fail_alloc_mem
    (*((((&raw mut (*(ipa_gsb_ctx)).iface_hdl)) as *mut bool)).wrapping_offset(((*(hdl))) as isize)) = ((0 as i32)) != 0;
    mutex_unlock((((&raw mut (*(ipa_gsb_ctx)).lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 610
unsafe extern "C" fn ipa_gsb_deregister_pm() {
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d deregister ipa pm hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_deregister_pm\0".as_ptr()) as *const u8), (612 as i32), (*(ipa_gsb_ctx)).pm_hdl);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d deregister ipa pm hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_deregister_pm\0".as_ptr()) as *const u8), (612 as i32), (*(ipa_gsb_ctx)).pm_hdl);
            }
        }
    }
    ipa_pm_deactivate_sync((*(ipa_gsb_ctx)).pm_hdl);
    ipa_pm_deregister((*(ipa_gsb_ctx)).pm_hdl);
    (*(ipa_gsb_ctx)).pm_hdl = (((!((0 as i32)))) as u32);
}

// source line 618
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_bridge_cleanup(mut hdl: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    if (!(!(ipa_gsb_ctx).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_gsb %s:%d ipa_gsb_ctx was not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_cleanup\0".as_ptr()) as *const u8), (623 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d ipa_gsb_ctx was not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_cleanup\0".as_ptr()) as *const u8), (623 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d ipa_gsb_ctx was not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_cleanup\0".as_ptr()) as *const u8), (623 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    if ((hdl) >= ((((5 as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013ipa_gsb %s:%d invalid hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_cleanup\0".as_ptr()) as *const u8), (628 as i32), hdl) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d invalid hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_cleanup\0".as_ptr()) as *const u8), (628 as i32), hdl);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d invalid hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_cleanup\0".as_ptr()) as *const u8), (628 as i32), hdl);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((((((&raw mut (*(ipa_gsb_ctx)).iface_lock)) as *mut mutex)).wrapping_offset((hdl) as isize))) as *mut mutex));
    if (!(!((*((((&raw mut (*(ipa_gsb_ctx)).iface)) as *mut *mut ipa_gsb_iface_info)).wrapping_offset((hdl) as isize))).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_gsb %s:%d fail to find interface, hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_cleanup\0".as_ptr()) as *const u8), (634 as i32), hdl) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d fail to find interface, hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_cleanup\0".as_ptr()) as *const u8), (634 as i32), hdl);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d fail to find interface, hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_cleanup\0".as_ptr()) as *const u8), (634 as i32), hdl);
                }
            }
        }
        mutex_unlock((((((((&raw mut (*(ipa_gsb_ctx)).iface_lock)) as *mut mutex)).wrapping_offset((hdl) as isize))) as *mut mutex));
        return ((14 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d client hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_cleanup\0".as_ptr()) as *const u8), (639 as i32), hdl);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d client hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_cleanup\0".as_ptr()) as *const u8), (639 as i32), hdl);
            }
        }
    }
    if (*((*((((&raw mut (*(ipa_gsb_ctx)).iface)) as *mut *mut ipa_gsb_iface_info)).wrapping_offset((hdl) as isize)))).is_connected {
        {
            { {
}
_printk(((b"\x013ipa_gsb %s:%d cannot cleanup when iface is connected\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_cleanup\0".as_ptr()) as *const u8), (642 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d cannot cleanup when iface is connected\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_cleanup\0".as_ptr()) as *const u8), (642 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d cannot cleanup when iface is connected\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_cleanup\0".as_ptr()) as *const u8), (642 as i32));
                }
            }
        }
        mutex_unlock((((((((&raw mut (*(ipa_gsb_ctx)).iface_lock)) as *mut mutex)).wrapping_offset((hdl) as isize))) as *mut mutex));
        return ((14 as i32)).wrapping_neg();
    }
    ipa_gsb_dereg_intf_props((*((((&raw mut (*(ipa_gsb_ctx)).iface)) as *mut *mut ipa_gsb_iface_info)).wrapping_offset((hdl) as isize)));
    ipa_gsb_delete_partial_hdr((*((((&raw mut (*(ipa_gsb_ctx)).iface)) as *mut *mut ipa_gsb_iface_info)).wrapping_offset((hdl) as isize)));
    spin_lock_bh((((((((&raw mut (*(ipa_gsb_ctx)).iface_spinlock)) as *mut spinlock)).wrapping_offset((hdl) as isize))) as *mut spinlock));
    kfree((((*((((&raw mut (*(ipa_gsb_ctx)).iface)) as *mut *mut ipa_gsb_iface_info)).wrapping_offset((hdl) as isize))) as *const core::ffi::c_void));
    (*((((&raw mut (*(ipa_gsb_ctx)).iface)) as *mut *mut ipa_gsb_iface_info)).wrapping_offset((hdl) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_gsb_iface_info);
    (*((((&raw mut (*(ipa_gsb_ctx)).iface_hdl)) as *mut bool)).wrapping_offset((hdl) as isize)) = ((0 as i32)) != 0;
    spin_unlock_bh((((((((&raw mut (*(ipa_gsb_ctx)).iface_spinlock)) as *mut spinlock)).wrapping_offset((hdl) as isize))) as *mut spinlock));
    mutex_unlock((((((((&raw mut (*(ipa_gsb_ctx)).iface_lock)) as *mut mutex)).wrapping_offset((hdl) as isize))) as *mut mutex));
    mutex_lock((((&raw mut (*(ipa_gsb_ctx)).lock)) as *mut mutex));
    { let __lp = ((&raw mut (*(ipa_gsb_ctx)).num_iface)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d num_iface %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_cleanup\0".as_ptr()) as *const u8), (656 as i32), (*(ipa_gsb_ctx)).num_iface);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d num_iface %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_cleanup\0".as_ptr()) as *const u8), (656 as i32), (*(ipa_gsb_ctx)).num_iface);
            }
        }
    }
    if (((*(ipa_gsb_ctx)).num_iface) == ((0 as i32))) {
        ipa_gsb_deregister_pm();
        ipa_gsb_debugfs_destroy();
        ipc_log_context_destroy((*(ipa_gsb_ctx)).logbuf);
        ipc_log_context_destroy((*(ipa_gsb_ctx)).logbuf_low);
        mutex_unlock((((&raw mut (*(ipa_gsb_ctx)).lock)) as *mut mutex));
        mutex_destroy((((&raw mut (*(ipa_gsb_ctx)).lock)) as *mut mutex));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((5 as i32)))) { break '__kf_loop_1; }
                mutex_destroy((((((((&raw mut (*(ipa_gsb_ctx)).iface_lock)) as *mut mutex)).wrapping_offset((i) as isize))) as *mut mutex));
            }
        }
        kfree(((ipa_gsb_ctx) as *const core::ffi::c_void));
        ipa_gsb_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_gsb_context);
        return (0 as i32);
    }
    mutex_unlock((((&raw mut (*(ipa_gsb_ctx)).lock)) as *mut mutex));
    return (0 as i32);
}

// source line 675
unsafe extern "C" fn ipa_gsb_cons_cb(mut r#priv: *mut core::ffi::c_void, mut evt: u32, mut data: u64) {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut skb2: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut mux_hdr: *mut ipa_gsb_mux_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_gsb_mux_hdr);
    let mut pkt_size: u16 = 0 as u16;
    let mut pad_byte: u16 = 0 as u16;
    let mut hdl: u8 = 0 as u8;
    if ((evt) != ((0 as u32))) {
        {
            { {
}
_printk(((b"\x013ipa_gsb %s:%d unexpected event\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_cons_cb\0".as_ptr()) as *const u8), (685 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d unexpected event\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_cons_cb\0".as_ptr()) as *const u8), (685 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d unexpected event\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_cons_cb\0".as_ptr()) as *const u8), (685 as i32));
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_gsb_214();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return;
    }
    skb = ((data) as *mut sk_buff);
    if ((skb) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff))) {
        {
            { {
}
_printk(((b"\x013ipa_gsb %s:%d unexpected NULL data\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_cons_cb\0".as_ptr()) as *const u8), (693 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d unexpected NULL data\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_cons_cb\0".as_ptr()) as *const u8), (693 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d unexpected NULL data\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_cons_cb\0".as_ptr()) as *const u8), (693 as i32));
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_gsb_215();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return;
    }
    '__kf_loop_1: while ((*(skb)).len) != 0 {
        mux_hdr = (((*(skb)).data) as *mut ipa_gsb_mux_hdr);
        pkt_size = (*(mux_hdr)).pkt_size;
        pad_byte = ((((((((((((((((pkt_size) as u64)).wrapping_add((4u64)))).wrapping_add((((14 as i32)) as u64)))).wrapping_add((((3 as i32)) as u64)))).wrapping_add((((42 as i32)) as u64)))) & ((((!((3 as i32)))) as u64)))).wrapping_sub(((((((((pkt_size) as u64)).wrapping_add((4u64)))).wrapping_add((((14 as i32)) as u64)))).wrapping_add((((42 as i32)) as u64)))))) as u16);
        hdl = (*(mux_hdr)).iface_hdl;
        if ((((hdl) as i32)) >= ((5 as i32))) {
            {
                { {
}
_printk(((b"\x013ipa_gsb %s:%d invalid hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_cons_cb\0".as_ptr()) as *const u8), (708 as i32), ((hdl) as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d invalid hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_cons_cb\0".as_ptr()) as *const u8), (708 as i32), ((hdl) as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d invalid hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_cons_cb\0".as_ptr()) as *const u8), (708 as i32), ((hdl) as i32));
                    }
                }
            }
            break '__kf_loop_1;
        }
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d pkt_size: %d, pad_byte: %d, hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_cons_cb\0".as_ptr()) as *const u8), (712 as i32), ((pkt_size) as i32), ((pad_byte) as i32), ((hdl) as i32));
                }
            }
        }
        skb_pull(skb, (((46 as u64)) as u32));
        skb2 = skb_clone(skb, (3264 as u32));
        if (!(!(skb2).is_null())) {
            {
                { {
}
_printk(((b"\x013ipa_gsb %s:%d skb_clone failed\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_cons_cb\0".as_ptr()) as *const u8), (719 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d skb_clone failed\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_cons_cb\0".as_ptr()) as *const u8), (719 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d skb_clone failed\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_cons_cb\0".as_ptr()) as *const u8), (719 as i32));
                    }
                }
            }
            { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_gsb_216();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
            break '__kf_loop_1;
        }
        skb_trim(skb2, ((((((pkt_size) as i32)).wrapping_add((14 as i32)))) as u32));
        spin_lock_bh((((((((&raw mut (*(ipa_gsb_ctx)).iface_spinlock)) as *mut spinlock)).wrapping_offset((hdl) as isize))) as *mut spinlock));
        if (((*((((&raw mut (*(ipa_gsb_ctx)).iface)) as *mut *mut ipa_gsb_iface_info)).wrapping_offset((hdl) as isize))) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_gsb_iface_info))) {
            (((*((*((((&raw mut (*(ipa_gsb_ctx)).iface)) as *mut *mut ipa_gsb_iface_info)).wrapping_offset((hdl) as isize)))).send_dl_skb).unwrap_unchecked())((*((*((((&raw mut (*(ipa_gsb_ctx)).iface)) as *mut *mut ipa_gsb_iface_info)).wrapping_offset((hdl) as isize)))).r#priv, skb2);
            { let __lp = ((&raw mut ((*((*((((&raw mut (*(ipa_gsb_ctx)).iface)) as *mut *mut ipa_gsb_iface_info)).wrapping_offset((hdl) as isize)))).iface_stats).num_dl_packets)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            spin_unlock_bh((((((((&raw mut (*(ipa_gsb_ctx)).iface_spinlock)) as *mut spinlock)).wrapping_offset((hdl) as isize))) as *mut spinlock));
            skb_pull(skb, ((((((((pkt_size) as i32)).wrapping_add((14 as i32)))).wrapping_add(((pad_byte) as i32)))) as u32));
        } else {
            {
                { {
}
_printk(((b"\x013ipa_gsb %s:%d Invalid hdl: %d, drop the skb\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_cons_cb\0".as_ptr()) as *const u8), (732 as i32), ((hdl) as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d Invalid hdl: %d, drop the skb\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_cons_cb\0".as_ptr()) as *const u8), (732 as i32), ((hdl) as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d Invalid hdl: %d, drop the skb\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_cons_cb\0".as_ptr()) as *const u8), (732 as i32), ((hdl) as i32));
                    }
                }
            }
            spin_unlock_bh((((((((&raw mut (*(ipa_gsb_ctx)).iface_spinlock)) as *mut spinlock)).wrapping_offset((hdl) as isize))) as *mut spinlock));
            dev_kfree_skb_any(skb2);
            break '__kf_loop_1;
        }
    }
    if !(skb).is_null() {
        dev_kfree_skb_any(skb);
        skb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    }
}

// source line 745
unsafe extern "C" fn ipa_gsb_tx_dp_notify(mut r#priv: *mut core::ffi::c_void, mut evt: u32, mut data: u64) {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut mux_hdr: *mut ipa_gsb_mux_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_gsb_mux_hdr);
    let mut hdl: u8 = 0 as u8;
    skb = ((data) as *mut sk_buff);
    if ((skb) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff))) {
        {
            { {
}
_printk(((b"\x013ipa_gsb %s:%d unexpected NULL data\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_tx_dp_notify\0".as_ptr()) as *const u8), (755 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d unexpected NULL data\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_tx_dp_notify\0".as_ptr()) as *const u8), (755 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d unexpected NULL data\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_tx_dp_notify\0".as_ptr()) as *const u8), (755 as i32));
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_gsb_217();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return;
    }
    if ((((evt) != ((((1 as i32)) as u32)))) && (((evt) != ((0 as u32))))) {
        {
            { {
}
_printk(((b"\x013ipa_gsb %s:%d unexpected event: %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_tx_dp_notify\0".as_ptr()) as *const u8), (761 as i32), evt) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d unexpected event: %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_tx_dp_notify\0".as_ptr()) as *const u8), (761 as i32), evt);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d unexpected event: %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_tx_dp_notify\0".as_ptr()) as *const u8), (761 as i32), evt);
                }
            }
        }
        dev_kfree_skb_any(skb);
        return;
    }
    mux_hdr = (((*(skb)).data) as *mut ipa_gsb_mux_hdr);
    (*(((mux_hdr) as *mut u32))) = __fswab32((*(((mux_hdr) as *mut u32))));
    hdl = (*(mux_hdr)).iface_hdl;
    if ((((((((hdl) as i32)) < ((0 as i32)))) || (((((hdl) as i32)) >= ((5 as i32)))))) || ((!(!((*((((&raw mut (*(ipa_gsb_ctx)).iface)) as *mut *mut ipa_gsb_iface_info)).wrapping_offset((hdl) as isize))).is_null())))) {
        {
            { {
}
_printk(((b"\x013ipa_gsb %s:%d invalid hdl: %d and cb, drop the skb\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_tx_dp_notify\0".as_ptr()) as *const u8), (773 as i32), ((hdl) as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d invalid hdl: %d and cb, drop the skb\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_tx_dp_notify\0".as_ptr()) as *const u8), (773 as i32), ((hdl) as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d invalid hdl: %d and cb, drop the skb\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_tx_dp_notify\0".as_ptr()) as *const u8), (773 as i32), ((hdl) as i32));
                }
            }
        }
        dev_kfree_skb_any(skb);
        return;
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d evt: %d, hdl in tx_dp_notify: %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_tx_dp_notify\0".as_ptr()) as *const u8), (777 as i32), evt, ((hdl) as i32));
            }
        }
    }
    skb_pull(skb, (((4u64)) as u32));
    (((*((*((((&raw mut (*(ipa_gsb_ctx)).iface)) as *mut *mut ipa_gsb_iface_info)).wrapping_offset((hdl) as isize)))).tx_dp_notify).unwrap_unchecked())((*((*((((&raw mut (*(ipa_gsb_ctx)).iface)) as *mut *mut ipa_gsb_iface_info)).wrapping_offset((hdl) as isize)))).r#priv, evt, ((skb) as u64));
}

// source line 786
unsafe extern "C" fn ipa_gsb_connect_sys_pipe() -> i32 {
    let mut prod_params: ipa_sys_connect_params = core::mem::zeroed::<ipa_sys_connect_params>();
    let mut cons_params: ipa_sys_connect_params = core::mem::zeroed::<ipa_sys_connect_params>();
    let mut res: i32 = 0 as i32;
    '__lbl_fail_prod: {
        '__lbl_fail_cons: {
            memset((((((&raw mut (prod_params))) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
            memset((((((&raw mut (cons_params))) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
            (prod_params).client = (((38 as i32)) as u32);
            (((prod_params).ipa_ep_cfg).hdr).hdr_len = (((18 as u64)) as u32);
            (((prod_params).ipa_ep_cfg).nat).nat_en = (((1 as i32)) as u32);
            (((prod_params).ipa_ep_cfg).hdr).hdr_ofst_metadata_valid = (((1 as i32)) as u32);
            (((prod_params).ipa_ep_cfg).hdr).hdr_ofst_metadata = (0 as u32);
            (prod_params).desc_fifo_sz = (*(ipa_gsb_ctx)).ipa_sys_desc_size;
            (prod_params).r#priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            (prod_params).notify = Some(ipa_gsb_tx_dp_notify);
            res = ipa_setup_sys_pipe((((&raw mut (prod_params))) as *mut ipa_sys_connect_params), (((&raw mut (*(ipa_gsb_ctx)).prod_hdl)) as *mut u32));
            if (res) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_gsb %s:%d fail to setup prod sys pipe %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_connect_sys_pipe\0".as_ptr()) as *const u8), (808 as i32), res) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d fail to setup prod sys pipe %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_connect_sys_pipe\0".as_ptr()) as *const u8), (808 as i32), res);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d fail to setup prod sys pipe %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_connect_sys_pipe\0".as_ptr()) as *const u8), (808 as i32), res);
                        }
                    }
                }
                break '__lbl_fail_prod;
            }
            (cons_params).client = (((39 as i32)) as u32);
            (((cons_params).ipa_ep_cfg).hdr).hdr_len = (((60 as u64)) as u32);
            (((cons_params).ipa_ep_cfg).hdr).hdr_ofst_pkt_size_valid = (((1 as i32)) as u32);
            (((cons_params).ipa_ep_cfg).hdr).hdr_ofst_pkt_size = (((2 as i32)) as u32);
            (((cons_params).ipa_ep_cfg).hdr_ext).hdr_pad_to_alignment = (((2 as i32)) as u32);
            (((cons_params).ipa_ep_cfg).hdr_ext).hdr_little_endian = ((1 as i32)) != 0;
            (((cons_params).ipa_ep_cfg).nat).nat_en = (0 as u32);
            (((cons_params).ipa_ep_cfg).aggr).aggr_en = (((1 as i32)) as u32);
            (((cons_params).ipa_ep_cfg).aggr).aggr = (((4 as i32)) as u32);
            (((cons_params).ipa_ep_cfg).aggr).aggr_time_limit = (((1000 as i32)) as u32);
            (((cons_params).ipa_ep_cfg).aggr).aggr_byte_limit = (((14 as i32)) as u32);
            (cons_params).desc_fifo_sz = (*(ipa_gsb_ctx)).ipa_sys_desc_size;
            (cons_params).r#priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            (cons_params).notify = Some(ipa_gsb_cons_cb);
            res = ipa_setup_sys_pipe((((&raw mut (cons_params))) as *mut ipa_sys_connect_params), (((&raw mut (*(ipa_gsb_ctx)).cons_hdl)) as *mut u32));
            if (res) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_gsb %s:%d fail to setup cons sys pipe %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_connect_sys_pipe\0".as_ptr()) as *const u8), (835 as i32), res) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d fail to setup cons sys pipe %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_connect_sys_pipe\0".as_ptr()) as *const u8), (835 as i32), res);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d fail to setup cons sys pipe %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_connect_sys_pipe\0".as_ptr()) as *const u8), (835 as i32), res);
                        }
                    }
                }
                break '__lbl_fail_cons;
            }
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d prod_hdl = %d, cons_hdl = %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_connect_sys_pipe\0".as_ptr()) as *const u8), (840 as i32), (*(ipa_gsb_ctx)).prod_hdl, (*(ipa_gsb_ctx)).cons_hdl);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d prod_hdl = %d, cons_hdl = %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_connect_sys_pipe\0".as_ptr()) as *const u8), (840 as i32), (*(ipa_gsb_ctx)).prod_hdl, (*(ipa_gsb_ctx)).cons_hdl);
                    }
                }
            }
            return (0 as i32);
        } // label: fail_cons
        ipa_teardown_sys_pipe((*(ipa_gsb_ctx)).prod_hdl);
        (*(ipa_gsb_ctx)).prod_hdl = (0 as u32);
    } // label: fail_prod
    return res;
    0 as i32
}

// source line 851
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_bridge_connect(mut hdl: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    if (!(!(ipa_gsb_ctx).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_gsb %s:%d ipa_gsb_ctx was not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_connect\0".as_ptr()) as *const u8), (856 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d ipa_gsb_ctx was not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_connect\0".as_ptr()) as *const u8), (856 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d ipa_gsb_ctx was not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_connect\0".as_ptr()) as *const u8), (856 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    if ((hdl) >= ((((5 as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013ipa_gsb %s:%d invalid hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_connect\0".as_ptr()) as *const u8), (861 as i32), hdl) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d invalid hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_connect\0".as_ptr()) as *const u8), (861 as i32), hdl);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d invalid hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_connect\0".as_ptr()) as *const u8), (861 as i32), hdl);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d client hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_connect\0".as_ptr()) as *const u8), (865 as i32), hdl);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d client hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_connect\0".as_ptr()) as *const u8), (865 as i32), hdl);
            }
        }
    }
    mutex_lock((((((((&raw mut (*(ipa_gsb_ctx)).iface_lock)) as *mut mutex)).wrapping_offset((hdl) as isize))) as *mut mutex));
    if (!(!((*((((&raw mut (*(ipa_gsb_ctx)).iface)) as *mut *mut ipa_gsb_iface_info)).wrapping_offset((hdl) as isize))).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_gsb %s:%d fail to find interface, hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_connect\0".as_ptr()) as *const u8), (869 as i32), hdl) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d fail to find interface, hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_connect\0".as_ptr()) as *const u8), (869 as i32), hdl);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d fail to find interface, hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_connect\0".as_ptr()) as *const u8), (869 as i32), hdl);
                }
            }
        }
        mutex_unlock((((((((&raw mut (*(ipa_gsb_ctx)).iface_lock)) as *mut mutex)).wrapping_offset((hdl) as isize))) as *mut mutex));
        return ((14 as i32)).wrapping_neg();
    }
    if (*((*((((&raw mut (*(ipa_gsb_ctx)).iface)) as *mut *mut ipa_gsb_iface_info)).wrapping_offset((hdl) as isize)))).is_connected {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d iface was already connected\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_connect\0".as_ptr()) as *const u8), (875 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d iface was already connected\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_connect\0".as_ptr()) as *const u8), (875 as i32));
                }
            }
        }
        mutex_unlock((((((((&raw mut (*(ipa_gsb_ctx)).iface_lock)) as *mut mutex)).wrapping_offset((hdl) as isize))) as *mut mutex));
        return (0 as i32);
    }
    mutex_lock((((&raw mut (*(ipa_gsb_ctx)).lock)) as *mut mutex));
    if (((*(ipa_gsb_ctx)).num_connected_iface) == ((0 as i32))) {
        ret = ipa_pm_activate_sync((*(ipa_gsb_ctx)).pm_hdl);
        if (ret) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_gsb %s:%d failed to activate ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_connect\0".as_ptr()) as *const u8), (884 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d failed to activate ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_connect\0".as_ptr()) as *const u8), (884 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d failed to activate ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_connect\0".as_ptr()) as *const u8), (884 as i32));
                    }
                }
            }
            mutex_unlock((((&raw mut (*(ipa_gsb_ctx)).lock)) as *mut mutex));
            mutex_unlock((((((((&raw mut (*(ipa_gsb_ctx)).iface_lock)) as *mut mutex)).wrapping_offset((hdl) as isize))) as *mut mutex));
            return ret;
        }
        ret = ipa_gsb_connect_sys_pipe();
        if (ret) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_gsb %s:%d fail to connect pipe\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_connect\0".as_ptr()) as *const u8), (891 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d fail to connect pipe\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_connect\0".as_ptr()) as *const u8), (891 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d fail to connect pipe\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_connect\0".as_ptr()) as *const u8), (891 as i32));
                    }
                }
            }
            mutex_unlock((((&raw mut (*(ipa_gsb_ctx)).lock)) as *mut mutex));
            mutex_unlock((((((((&raw mut (*(ipa_gsb_ctx)).iface_lock)) as *mut mutex)).wrapping_offset((hdl) as isize))) as *mut mutex));
            return ret;
        }
    }
    (*((*((((&raw mut (*(ipa_gsb_ctx)).iface)) as *mut *mut ipa_gsb_iface_info)).wrapping_offset((hdl) as isize)))).is_connected = ((1 as i32)) != 0;
    (*((*((((&raw mut (*(ipa_gsb_ctx)).iface)) as *mut *mut ipa_gsb_iface_info)).wrapping_offset((hdl) as isize)))).is_resumed = ((1 as i32)) != 0;
    { let __lp = ((&raw mut (*(ipa_gsb_ctx)).num_connected_iface)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d connected iface: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_connect\0".as_ptr()) as *const u8), (904 as i32), (*(ipa_gsb_ctx)).num_connected_iface);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d connected iface: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_connect\0".as_ptr()) as *const u8), (904 as i32), (*(ipa_gsb_ctx)).num_connected_iface);
            }
        }
    }
    { let __lp = ((&raw mut (*(ipa_gsb_ctx)).num_resumed_iface)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d num resumed iface: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_connect\0".as_ptr()) as *const u8), (907 as i32), (*(ipa_gsb_ctx)).num_resumed_iface);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d num resumed iface: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_connect\0".as_ptr()) as *const u8), (907 as i32), (*(ipa_gsb_ctx)).num_resumed_iface);
            }
        }
    }
    mutex_unlock((((&raw mut (*(ipa_gsb_ctx)).lock)) as *mut mutex));
    mutex_unlock((((((((&raw mut (*(ipa_gsb_ctx)).iface_lock)) as *mut mutex)).wrapping_offset((hdl) as isize))) as *mut mutex));
    return (0 as i32);
}

// source line 914
unsafe extern "C" fn ipa_gsb_disconnect_sys_pipe() -> i32 {
    let mut ret: i32 = 0 as i32;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d prod_hdl = %d, cons_hdl = %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_disconnect_sys_pipe\0".as_ptr()) as *const u8), (919 as i32), (*(ipa_gsb_ctx)).prod_hdl, (*(ipa_gsb_ctx)).cons_hdl);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d prod_hdl = %d, cons_hdl = %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_disconnect_sys_pipe\0".as_ptr()) as *const u8), (919 as i32), (*(ipa_gsb_ctx)).prod_hdl, (*(ipa_gsb_ctx)).cons_hdl);
            }
        }
    }
    ret = ipa_teardown_sys_pipe((*(ipa_gsb_ctx)).prod_hdl);
    if (ret) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_gsb %s:%d failed to tear down prod pipe\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_disconnect_sys_pipe\0".as_ptr()) as *const u8), (923 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d failed to tear down prod pipe\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_disconnect_sys_pipe\0".as_ptr()) as *const u8), (923 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d failed to tear down prod pipe\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_disconnect_sys_pipe\0".as_ptr()) as *const u8), (923 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    (*(ipa_gsb_ctx)).prod_hdl = (0 as u32);
    ret = ipa_teardown_sys_pipe((*(ipa_gsb_ctx)).cons_hdl);
    if (ret) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_gsb %s:%d failed to tear down cons pipe\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_disconnect_sys_pipe\0".as_ptr()) as *const u8), (930 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d failed to tear down cons pipe\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_disconnect_sys_pipe\0".as_ptr()) as *const u8), (930 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d failed to tear down cons pipe\n\0".as_ptr()) as *const u8), ((b"ipa_gsb_disconnect_sys_pipe\0".as_ptr()) as *const u8), (930 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    (*(ipa_gsb_ctx)).cons_hdl = (0 as u32);
    return (0 as i32);
}

// source line 938
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_bridge_disconnect(mut hdl: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_fail: {
        ret = (0 as i32);
        if (!(!(ipa_gsb_ctx).is_null())) {
            {
                { {
}
_printk(((b"\x013ipa_gsb %s:%d ipa_gsb_ctx was not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_disconnect\0".as_ptr()) as *const u8), (943 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d ipa_gsb_ctx was not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_disconnect\0".as_ptr()) as *const u8), (943 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d ipa_gsb_ctx was not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_disconnect\0".as_ptr()) as *const u8), (943 as i32));
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        if ((hdl) >= ((((5 as i32)) as u32))) {
            {
                { {
}
_printk(((b"\x013ipa_gsb %s:%d invalid hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_disconnect\0".as_ptr()) as *const u8), (948 as i32), hdl) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d invalid hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_disconnect\0".as_ptr()) as *const u8), (948 as i32), hdl);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d invalid hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_disconnect\0".as_ptr()) as *const u8), (948 as i32), hdl);
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d client hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_disconnect\0".as_ptr()) as *const u8), (952 as i32), hdl);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d client hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_disconnect\0".as_ptr()) as *const u8), (952 as i32), hdl);
                }
            }
        }
        mutex_lock((((((((&raw mut (*(ipa_gsb_ctx)).iface_lock)) as *mut mutex)).wrapping_offset((hdl) as isize))) as *mut mutex));
        atomic_set((((&raw mut (*(ipa_gsb_ctx)).disconnect_in_progress)) as *mut atomic_t), (1 as i32));
        if (!(!((*((((&raw mut (*(ipa_gsb_ctx)).iface)) as *mut *mut ipa_gsb_iface_info)).wrapping_offset((hdl) as isize))).is_null())) {
            {
                { {
}
_printk(((b"\x013ipa_gsb %s:%d fail to find interface, hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_disconnect\0".as_ptr()) as *const u8), (958 as i32), hdl) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d fail to find interface, hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_disconnect\0".as_ptr()) as *const u8), (958 as i32), hdl);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d fail to find interface, hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_disconnect\0".as_ptr()) as *const u8), (958 as i32), hdl);
                    }
                }
            }
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_fail;
        }
        if (!((*((*((((&raw mut (*(ipa_gsb_ctx)).iface)) as *mut *mut ipa_gsb_iface_info)).wrapping_offset((hdl) as isize)))).is_connected)) {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d iface was not connected\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_disconnect\0".as_ptr()) as *const u8), (964 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d iface was not connected\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_disconnect\0".as_ptr()) as *const u8), (964 as i32));
                    }
                }
            }
            ret = (0 as i32);
            break '__lbl_fail;
        }
        mutex_lock((((&raw mut (*(ipa_gsb_ctx)).lock)) as *mut mutex));
        if (((*(ipa_gsb_ctx)).num_connected_iface) == ((1 as i32))) {
            ret = ipa_gsb_disconnect_sys_pipe();
            if (ret) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_gsb %s:%d fail to discon pipes\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_disconnect\0".as_ptr()) as *const u8), (973 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d fail to discon pipes\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_disconnect\0".as_ptr()) as *const u8), (973 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d fail to discon pipes\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_disconnect\0".as_ptr()) as *const u8), (973 as i32));
                        }
                    }
                }
                ret = ((14 as i32)).wrapping_neg();
                break '__lbl_fail;
            }
            ret = ipa_pm_deactivate_sync((*(ipa_gsb_ctx)).pm_hdl);
            if (ret) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_gsb %s:%d failed to deactivate ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_disconnect\0".as_ptr()) as *const u8), (980 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d failed to deactivate ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_disconnect\0".as_ptr()) as *const u8), (980 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d failed to deactivate ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_disconnect\0".as_ptr()) as *const u8), (980 as i32));
                        }
                    }
                }
                ret = ((14 as i32)).wrapping_neg();
                break '__lbl_fail;
            }
        }
        (*((*((((&raw mut (*(ipa_gsb_ctx)).iface)) as *mut *mut ipa_gsb_iface_info)).wrapping_offset((hdl) as isize)))).is_connected = ((0 as i32)) != 0;
        { let __lp = ((&raw mut (*(ipa_gsb_ctx)).num_connected_iface)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d connected iface: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_disconnect\0".as_ptr()) as *const u8), (990 as i32), (*(ipa_gsb_ctx)).num_connected_iface);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d connected iface: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_disconnect\0".as_ptr()) as *const u8), (990 as i32), (*(ipa_gsb_ctx)).num_connected_iface);
                }
            }
        }
        if (*((*((((&raw mut (*(ipa_gsb_ctx)).iface)) as *mut *mut ipa_gsb_iface_info)).wrapping_offset((hdl) as isize)))).is_resumed {
            (*((*((((&raw mut (*(ipa_gsb_ctx)).iface)) as *mut *mut ipa_gsb_iface_info)).wrapping_offset((hdl) as isize)))).is_resumed = ((0 as i32)) != 0;
            { let __lp = ((&raw mut (*(ipa_gsb_ctx)).num_resumed_iface)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d num resumed iface: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_disconnect\0".as_ptr()) as *const u8), (996 as i32), (*(ipa_gsb_ctx)).num_resumed_iface);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d num resumed iface: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_disconnect\0".as_ptr()) as *const u8), (996 as i32), (*(ipa_gsb_ctx)).num_resumed_iface);
                    }
                }
            }
        }
    } // label: fail
    mutex_unlock((((&raw mut (*(ipa_gsb_ctx)).lock)) as *mut mutex));
    atomic_set((((&raw mut (*(ipa_gsb_ctx)).disconnect_in_progress)) as *mut atomic_t), (0 as i32));
    mutex_unlock((((((((&raw mut (*(ipa_gsb_ctx)).iface_lock)) as *mut mutex)).wrapping_offset((hdl) as isize))) as *mut mutex));
    return ret;
    0 as i32
}

// source line 1007
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_bridge_resume(mut hdl: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    if (!(!(ipa_gsb_ctx).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_gsb %s:%d ipa_gsb_ctx was not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_resume\0".as_ptr()) as *const u8), (1012 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d ipa_gsb_ctx was not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_resume\0".as_ptr()) as *const u8), (1012 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d ipa_gsb_ctx was not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_resume\0".as_ptr()) as *const u8), (1012 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    if ((hdl) >= ((((5 as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013ipa_gsb %s:%d invalid hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_resume\0".as_ptr()) as *const u8), (1017 as i32), hdl) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d invalid hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_resume\0".as_ptr()) as *const u8), (1017 as i32), hdl);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d invalid hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_resume\0".as_ptr()) as *const u8), (1017 as i32), hdl);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d client hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_resume\0".as_ptr()) as *const u8), (1021 as i32), hdl);
            }
        }
    }
    mutex_lock((((((((&raw mut (*(ipa_gsb_ctx)).iface_lock)) as *mut mutex)).wrapping_offset((hdl) as isize))) as *mut mutex));
    if (!(!((*((((&raw mut (*(ipa_gsb_ctx)).iface)) as *mut *mut ipa_gsb_iface_info)).wrapping_offset((hdl) as isize))).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_gsb %s:%d fail to find interface, hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_resume\0".as_ptr()) as *const u8), (1025 as i32), hdl) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d fail to find interface, hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_resume\0".as_ptr()) as *const u8), (1025 as i32), hdl);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d fail to find interface, hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_resume\0".as_ptr()) as *const u8), (1025 as i32), hdl);
                }
            }
        }
        mutex_unlock((((((((&raw mut (*(ipa_gsb_ctx)).iface_lock)) as *mut mutex)).wrapping_offset((hdl) as isize))) as *mut mutex));
        return ((14 as i32)).wrapping_neg();
    }
    if (!((*((*((((&raw mut (*(ipa_gsb_ctx)).iface)) as *mut *mut ipa_gsb_iface_info)).wrapping_offset((hdl) as isize)))).is_connected)) {
        {
            { {
}
_printk(((b"\x013ipa_gsb %s:%d iface is not connected\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_resume\0".as_ptr()) as *const u8), (1031 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d iface is not connected\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_resume\0".as_ptr()) as *const u8), (1031 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d iface is not connected\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_resume\0".as_ptr()) as *const u8), (1031 as i32));
                }
            }
        }
        mutex_unlock((((((((&raw mut (*(ipa_gsb_ctx)).iface_lock)) as *mut mutex)).wrapping_offset((hdl) as isize))) as *mut mutex));
        return ((14 as i32)).wrapping_neg();
    }
    if (*((*((((&raw mut (*(ipa_gsb_ctx)).iface)) as *mut *mut ipa_gsb_iface_info)).wrapping_offset((hdl) as isize)))).is_resumed {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d iface was already resumed\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_resume\0".as_ptr()) as *const u8), (1037 as i32));
                }
            }
        }
        mutex_unlock((((((((&raw mut (*(ipa_gsb_ctx)).iface_lock)) as *mut mutex)).wrapping_offset((hdl) as isize))) as *mut mutex));
        return (0 as i32);
    }
    mutex_lock((((&raw mut (*(ipa_gsb_ctx)).lock)) as *mut mutex));
    if (((*(ipa_gsb_ctx)).num_resumed_iface) == ((0 as i32))) {
        ret = ipa_pm_activate_sync((*(ipa_gsb_ctx)).pm_hdl);
        if (ret) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_gsb %s:%d fail to activate ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_resume\0".as_ptr()) as *const u8), (1046 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d fail to activate ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_resume\0".as_ptr()) as *const u8), (1046 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d fail to activate ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_resume\0".as_ptr()) as *const u8), (1046 as i32));
                    }
                }
            }
            mutex_unlock((((&raw mut (*(ipa_gsb_ctx)).lock)) as *mut mutex));
            mutex_unlock((((((((&raw mut (*(ipa_gsb_ctx)).iface_lock)) as *mut mutex)).wrapping_offset((hdl) as isize))) as *mut mutex));
            return ret;
        }
        ret = ipa3_start_gsi_channel((*(ipa_gsb_ctx)).cons_hdl);
        if (ret) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_gsb %s:%d fail to start con ep %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_resume\0".as_ptr()) as *const u8), (1057 as i32), ret) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d fail to start con ep %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_resume\0".as_ptr()) as *const u8), (1057 as i32), ret);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d fail to start con ep %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_resume\0".as_ptr()) as *const u8), (1057 as i32), ret);
                    }
                }
            }
            mutex_unlock((((&raw mut (*(ipa_gsb_ctx)).lock)) as *mut mutex));
            mutex_unlock((((((((&raw mut (*(ipa_gsb_ctx)).iface_lock)) as *mut mutex)).wrapping_offset((hdl) as isize))) as *mut mutex));
            return ret;
        }
    }
    (*((*((((&raw mut (*(ipa_gsb_ctx)).iface)) as *mut *mut ipa_gsb_iface_info)).wrapping_offset((hdl) as isize)))).is_resumed = ((1 as i32)) != 0;
    { let __lp = ((&raw mut (*(ipa_gsb_ctx)).num_resumed_iface)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d num resumed iface: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_resume\0".as_ptr()) as *const u8), (1067 as i32), (*(ipa_gsb_ctx)).num_resumed_iface);
            }
        }
    }
    mutex_unlock((((&raw mut (*(ipa_gsb_ctx)).lock)) as *mut mutex));
    mutex_unlock((((((((&raw mut (*(ipa_gsb_ctx)).iface_lock)) as *mut mutex)).wrapping_offset((hdl) as isize))) as *mut mutex));
    return (0 as i32);
}

// source line 1075
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_bridge_suspend(mut hdl: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    if (!(!(ipa_gsb_ctx).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_gsb %s:%d ipa_gsb_ctx was not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_suspend\0".as_ptr()) as *const u8), (1080 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d ipa_gsb_ctx was not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_suspend\0".as_ptr()) as *const u8), (1080 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d ipa_gsb_ctx was not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_suspend\0".as_ptr()) as *const u8), (1080 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    if ((hdl) >= ((((5 as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013ipa_gsb %s:%d invalid hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_suspend\0".as_ptr()) as *const u8), (1085 as i32), hdl) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d invalid hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_suspend\0".as_ptr()) as *const u8), (1085 as i32), hdl);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d invalid hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_suspend\0".as_ptr()) as *const u8), (1085 as i32), hdl);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d client hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_suspend\0".as_ptr()) as *const u8), (1089 as i32), hdl);
            }
        }
    }
    mutex_lock((((((((&raw mut (*(ipa_gsb_ctx)).iface_lock)) as *mut mutex)).wrapping_offset((hdl) as isize))) as *mut mutex));
    atomic_set((((&raw mut (*(ipa_gsb_ctx)).suspend_in_progress)) as *mut atomic_t), (1 as i32));
    if (!(!((*((((&raw mut (*(ipa_gsb_ctx)).iface)) as *mut *mut ipa_gsb_iface_info)).wrapping_offset((hdl) as isize))).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_gsb %s:%d fail to find interface, hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_suspend\0".as_ptr()) as *const u8), (1094 as i32), hdl) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d fail to find interface, hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_suspend\0".as_ptr()) as *const u8), (1094 as i32), hdl);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d fail to find interface, hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_suspend\0".as_ptr()) as *const u8), (1094 as i32), hdl);
                }
            }
        }
        atomic_set((((&raw mut (*(ipa_gsb_ctx)).suspend_in_progress)) as *mut atomic_t), (0 as i32));
        mutex_unlock((((((((&raw mut (*(ipa_gsb_ctx)).iface_lock)) as *mut mutex)).wrapping_offset((hdl) as isize))) as *mut mutex));
        return ((14 as i32)).wrapping_neg();
    }
    if (!((*((*((((&raw mut (*(ipa_gsb_ctx)).iface)) as *mut *mut ipa_gsb_iface_info)).wrapping_offset((hdl) as isize)))).is_connected)) {
        {
            { {
}
_printk(((b"\x013ipa_gsb %s:%d iface is not connected\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_suspend\0".as_ptr()) as *const u8), (1101 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d iface is not connected\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_suspend\0".as_ptr()) as *const u8), (1101 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d iface is not connected\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_suspend\0".as_ptr()) as *const u8), (1101 as i32));
                }
            }
        }
        atomic_set((((&raw mut (*(ipa_gsb_ctx)).suspend_in_progress)) as *mut atomic_t), (0 as i32));
        mutex_unlock((((((((&raw mut (*(ipa_gsb_ctx)).iface_lock)) as *mut mutex)).wrapping_offset((hdl) as isize))) as *mut mutex));
        return ((14 as i32)).wrapping_neg();
    }
    if (!((*((*((((&raw mut (*(ipa_gsb_ctx)).iface)) as *mut *mut ipa_gsb_iface_info)).wrapping_offset((hdl) as isize)))).is_resumed)) {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d iface was already suspended\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_suspend\0".as_ptr()) as *const u8), (1108 as i32));
                }
            }
        }
        atomic_set((((&raw mut (*(ipa_gsb_ctx)).suspend_in_progress)) as *mut atomic_t), (0 as i32));
        mutex_unlock((((((((&raw mut (*(ipa_gsb_ctx)).iface_lock)) as *mut mutex)).wrapping_offset((hdl) as isize))) as *mut mutex));
        return (0 as i32);
    }
    mutex_lock((((&raw mut (*(ipa_gsb_ctx)).lock)) as *mut mutex));
    if (((*(ipa_gsb_ctx)).num_resumed_iface) == ((1 as i32))) {
        ret = ipa_stop_gsi_channel((*(ipa_gsb_ctx)).cons_hdl);
        if (ret) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_gsb %s:%d fail to stop cons ep %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_suspend\0".as_ptr()) as *const u8), (1121 as i32), ret) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d fail to stop cons ep %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_suspend\0".as_ptr()) as *const u8), (1121 as i32), ret);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d fail to stop cons ep %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_suspend\0".as_ptr()) as *const u8), (1121 as i32), ret);
                    }
                }
            }
            atomic_set((((&raw mut (*(ipa_gsb_ctx)).suspend_in_progress)) as *mut atomic_t), (0 as i32));
            mutex_unlock((((&raw mut (*(ipa_gsb_ctx)).lock)) as *mut mutex));
            mutex_unlock((((((((&raw mut (*(ipa_gsb_ctx)).iface_lock)) as *mut mutex)).wrapping_offset((hdl) as isize))) as *mut mutex));
            return ret;
        }
        ret = ipa_pm_deactivate_sync((*(ipa_gsb_ctx)).pm_hdl);
        if (ret) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_gsb %s:%d fail to deactivate ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_suspend\0".as_ptr()) as *const u8), (1130 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d fail to deactivate ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_suspend\0".as_ptr()) as *const u8), (1130 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d fail to deactivate ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_suspend\0".as_ptr()) as *const u8), (1130 as i32));
                    }
                }
            }
            ipa3_start_gsi_channel((*(ipa_gsb_ctx)).cons_hdl);
            atomic_set((((&raw mut (*(ipa_gsb_ctx)).suspend_in_progress)) as *mut atomic_t), (0 as i32));
            mutex_unlock((((&raw mut (*(ipa_gsb_ctx)).lock)) as *mut mutex));
            mutex_unlock((((((((&raw mut (*(ipa_gsb_ctx)).iface_lock)) as *mut mutex)).wrapping_offset((hdl) as isize))) as *mut mutex));
            return ret;
        }
    }
    (*((*((((&raw mut (*(ipa_gsb_ctx)).iface)) as *mut *mut ipa_gsb_iface_info)).wrapping_offset((hdl) as isize)))).is_resumed = ((0 as i32)) != 0;
    { let __lp = ((&raw mut (*(ipa_gsb_ctx)).num_resumed_iface)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d num resumed iface: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_suspend\0".as_ptr()) as *const u8), (1142 as i32), (*(ipa_gsb_ctx)).num_resumed_iface);
            }
        }
    }
    atomic_set((((&raw mut (*(ipa_gsb_ctx)).suspend_in_progress)) as *mut atomic_t), (0 as i32));
    mutex_unlock((((&raw mut (*(ipa_gsb_ctx)).lock)) as *mut mutex));
    mutex_unlock((((((((&raw mut (*(ipa_gsb_ctx)).iface_lock)) as *mut mutex)).wrapping_offset((hdl) as isize))) as *mut mutex));
    return (0 as i32);
}

// source line 1150
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_bridge_set_perf_profile(mut hdl: u32, mut bandwidth: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    if (!(!(ipa_gsb_ctx).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_gsb %s:%d ipa_gsb_ctx was not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_set_perf_profile\0".as_ptr()) as *const u8), (1155 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d ipa_gsb_ctx was not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_set_perf_profile\0".as_ptr()) as *const u8), (1155 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d ipa_gsb_ctx was not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_set_perf_profile\0".as_ptr()) as *const u8), (1155 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    if ((hdl) >= ((((5 as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013ipa_gsb %s:%d invalid hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_set_perf_profile\0".as_ptr()) as *const u8), (1160 as i32), hdl) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d invalid hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_set_perf_profile\0".as_ptr()) as *const u8), (1160 as i32), hdl);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d invalid hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_set_perf_profile\0".as_ptr()) as *const u8), (1160 as i32), hdl);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d client hdl: %d, BW: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_set_perf_profile\0".as_ptr()) as *const u8), (1164 as i32), hdl, bandwidth);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d client hdl: %d, BW: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_set_perf_profile\0".as_ptr()) as *const u8), (1164 as i32), hdl, bandwidth);
            }
        }
    }
    mutex_lock((((((((&raw mut (*(ipa_gsb_ctx)).iface_lock)) as *mut mutex)).wrapping_offset((hdl) as isize))) as *mut mutex));
    ret = ipa_pm_set_throughput((*(ipa_gsb_ctx)).pm_hdl, ((bandwidth) as i32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013ipa_gsb %s:%d fail to set perf profile\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_set_perf_profile\0".as_ptr()) as *const u8), (1171 as i32)) };
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d fail to set perf profile\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_set_perf_profile\0".as_ptr()) as *const u8), (1171 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d fail to set perf profile\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_set_perf_profile\0".as_ptr()) as *const u8), (1171 as i32));
            }
        }
    }
    mutex_unlock((((((((&raw mut (*(ipa_gsb_ctx)).iface_lock)) as *mut mutex)).wrapping_offset((hdl) as isize))) as *mut mutex));
    return ret;
}

// source line 1178
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_bridge_tx_dp(mut hdl: u32, mut skb: *mut sk_buff, mut metadata: *mut ipa_tx_meta) -> i32 {
    let mut mux_hdr: *mut ipa_gsb_mux_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_gsb_mux_hdr);
    let mut skb2: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut iface_stats: stats = core::mem::zeroed::<stats>();
    let mut ret: i32 = 0 as i32;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d client hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_tx_dp\0".as_ptr()) as *const u8), (1186 as i32), hdl);
            }
        }
    }
    iface_stats = (*((*((((&raw mut (*(ipa_gsb_ctx)).iface)) as *mut *mut ipa_gsb_iface_info)).wrapping_offset((hdl) as isize)))).iface_stats;
    if (!(!((*((((&raw mut (*(ipa_gsb_ctx)).iface)) as *mut *mut ipa_gsb_iface_info)).wrapping_offset((hdl) as isize))).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_gsb %s:%d fail to find interface, hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_tx_dp\0".as_ptr()) as *const u8), (1190 as i32), hdl) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d fail to find interface, hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_tx_dp\0".as_ptr()) as *const u8), (1190 as i32), hdl);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d fail to find interface, hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_tx_dp\0".as_ptr()) as *const u8), (1190 as i32), hdl);
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    if core::hint::unlikely((atomic_read((((((&raw mut (*(ipa_gsb_ctx)).disconnect_in_progress)) as *mut atomic_t)) as *const atomic_t))) != 0) {
        {
            { {
}
_printk(((b"\x013ipa_gsb %s:%d ipa bridge disconnect_in_progress\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_tx_dp\0".as_ptr()) as *const u8), (1195 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d ipa bridge disconnect_in_progress\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_tx_dp\0".as_ptr()) as *const u8), (1195 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d ipa bridge disconnect_in_progress\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_tx_dp\0".as_ptr()) as *const u8), (1195 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    if core::hint::unlikely((atomic_read((((((&raw mut (*(ipa_gsb_ctx)).suspend_in_progress)) as *mut atomic_t)) as *const atomic_t))) != 0) {
        {
            { {
}
_printk(((b"\x013ipa_gsb %s:%d ipa bridge suspend_in_progress\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_tx_dp\0".as_ptr()) as *const u8), (1200 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d ipa bridge suspend_in_progress\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_tx_dp\0".as_ptr()) as *const u8), (1200 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d ipa bridge suspend_in_progress\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_tx_dp\0".as_ptr()) as *const u8), (1200 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    if core::hint::unlikely((!((*((*((((&raw mut (*(ipa_gsb_ctx)).iface)) as *mut *mut ipa_gsb_iface_info)).wrapping_offset((hdl) as isize)))).is_resumed))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_bridge_tx_dp\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa_gsb %s:%d iface %d was suspended\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_tx_dp\0".as_ptr()) as *const u8), (1205 as i32), hdl) };
}
 };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d iface %d was suspended\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_tx_dp\0".as_ptr()) as *const u8), (1205 as i32), hdl);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d iface %d was suspended\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_tx_dp\0".as_ptr()) as *const u8), (1205 as i32), hdl);
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    if core::hint::unlikely(((((skb_headroom(((skb) as *const sk_buff))) as u64)) < ((4u64)))) {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d skb doesn't have enough headroom\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_tx_dp\0".as_ptr()) as *const u8), (1211 as i32));
                }
            }
        }
        skb2 = skb_copy_expand(((skb) as *const sk_buff), (((4u64)) as i32), (0 as i32), (2080 as u32));
        if (!(!(skb2).is_null())) {
            dev_kfree_skb_any(skb);
            return ((12 as i32)).wrapping_neg();
        }
        dev_kfree_skb_any(skb);
        skb = skb2;
        { let __lp = ((&raw mut (iface_stats).num_insufficient_headroom_packets)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    mux_hdr = ((skb_push(skb, (((4u64)) as u32))) as *mut ipa_gsb_mux_hdr);
    (*(mux_hdr)).iface_hdl = ((hdl) as u8);
    (*(((mux_hdr) as *mut u32))) = __fswab32((*(((mux_hdr) as *mut u32))));
    ret = ipa_tx_dp((((38 as i32)) as u32), skb, metadata);
    if (ret) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_gsb %s:%d tx dp failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_tx_dp\0".as_ptr()) as *const u8), (1232 as i32), ret) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_gsb %s:%d tx dp failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_tx_dp\0".as_ptr()) as *const u8), (1232 as i32), ret);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_gsb %s:%d tx dp failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_bridge_tx_dp\0".as_ptr()) as *const u8), (1232 as i32), ret);
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    { let __lp = ((&raw mut ((*((*((((&raw mut (*(ipa_gsb_ctx)).iface)) as *mut *mut ipa_gsb_iface_info)).wrapping_offset((hdl) as isize)))).iface_stats).num_ul_packets)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return (0 as i32);
}

