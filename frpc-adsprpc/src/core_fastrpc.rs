// ===========================================================================
// LAYER 1: Module Core Logic — fastrpc
// Source: qcom/opensource/dsp-kernel/dsp/fastrpc.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_frpc_adsprpc_t0_init_completion"]
    fn init_completion(x: *mut completion);
    #[link_name = "__kabi_wrap_frpc_adsprpc_t0_trace_fastrpc_context_alloc"]
    fn trace_fastrpc_context_alloc(smq_ctx: u64, ctx: u64, handle: u32, sc: u32);
    #[link_name = "__kabi_wrap_frpc_adsprpc_t0_trace_fastrpc_context_complete"]
    fn trace_fastrpc_context_complete(cid: i32, smq_ctx: u64, retval: i32, ctx: u64, handle: u32, sc: u32);
    #[link_name = "__kabi_wrap_frpc_adsprpc_t0_trace_fastrpc_context_free"]
    fn trace_fastrpc_context_free(smq_ctx: u64, ctx: u64, handle: u32, sc: u32);
    #[link_name = "__kabi_wrap_frpc_adsprpc_t0_trace_fastrpc_context_interrupt"]
    fn trace_fastrpc_context_interrupt(cid: i32, smq_ctx: u64, ctx: u64, handle: u32, sc: u32);
    #[link_name = "__kabi_wrap_frpc_adsprpc_t0_trace_fastrpc_context_restore"]
    fn trace_fastrpc_context_restore(cid: i32, smq_ctx: u64, ctx: u64, handle: u32, sc: u32);
    #[link_name = "__kabi_wrap_frpc_adsprpc_t0_trace_fastrpc_dma_alloc"]
    fn trace_fastrpc_dma_alloc(cid: i32, phys: u64, size: u64, attr: u64, mflags: i32);
    #[link_name = "__kabi_wrap_frpc_adsprpc_t0_trace_fastrpc_dma_free"]
    fn trace_fastrpc_dma_free(cid: i32, phys: u64, size: u64);
    #[link_name = "__kabi_wrap_frpc_adsprpc_t0_trace_fastrpc_dma_map"]
    fn trace_fastrpc_dma_map(cid: i32, fd: i32, phys: u64, size: u64, len: u64, attr: u32, mflags: i32);
    #[link_name = "__kabi_wrap_frpc_adsprpc_t0_trace_fastrpc_dma_unmap"]
    fn trace_fastrpc_dma_unmap(cid: i32, phys: u64, size: u64, fd: i32);
    #[link_name = "__kabi_wrap_frpc_adsprpc_t0_trace_fastrpc_dspsignal"]
    fn trace_fastrpc_dspsignal(event: *const u8, signal_id: u32, state: i32, timeout: u32);
    #[link_name = "__kabi_wrap_frpc_adsprpc_t0_trace_fastrpc_msg"]
    fn trace_fastrpc_msg(message: *const u8);
    #[link_name = "__kabi_wrap_frpc_adsprpc_t0_trace_fastrpc_perf_counters"]
    fn trace_fastrpc_perf_counters(handle: u32, sc: u32, count: u64, flush: u64, map: u64, copy: u64, link: u64, getargs: u64, putargs: u64, invargs: u64, invoke: u64, tid: u64);
    #[link_name = "__kabi_wrap_frpc_adsprpc_t0_trace_fastrpc_transport_response"]
    fn trace_fastrpc_transport_response(cid: i32, ctx: u64, retval: i32, rsp_flags: u32, early_wake_time: u32);
    #[link_name = "__kabi_wrap_frpc_adsprpc_t0_trace_fastrpc_transport_send"]
    fn trace_fastrpc_transport_send(cid: i32, smq_ctx: u64, ctx: u64, handle: u32, sc: u32, addr: u64, size: u64);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    #[unsafe(no_mangle)]
    pub static mut g_frpc: fastrpc_common = unsafe { core::mem::zeroed() };
    pub static fastrpc_dma_buf_ops: dma_buf_ops = unsafe { { let mut __init: dma_buf_ops = core::mem::zeroed();
__init.attach = Some(fastrpc_dma_buf_attach);
__init.detach = Some(fastrpc_dma_buf_detatch);
__init.map_dma_buf = Some(fastrpc_map_dma_buf);
__init.unmap_dma_buf = Some(fastrpc_unmap_dma_buf);
__init.mmap = Some(fastrpc_mmap);
__init.vmap = Some(fastrpc_vmap);
__init.release = Some(fastrpc_release);
__init } };
    pub static fastrpc_debugfs_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(fastrpc_debugfs_open);
__init.read = Some(seq_read);
__init.llseek = Some(seq_lseek);
__init.release = Some(single_release);
__init } };
    pub static mut domains: [*const u8; 4] = unsafe { { let mut __init: [*const u8; 4] = core::mem::zeroed();
__init[0] = ((b"adsp\0".as_ptr()) as *const u8);
__init[1] = ((b"mdsp\0".as_ptr()) as *const u8);
__init[2] = ((b"sdsp\0".as_ptr()) as *const u8);
__init[3] = ((b"cdsp\0".as_ptr()) as *const u8);
__init } };
    pub static fastrpc_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(fastrpc_device_open);
__init.release = Some(fastrpc_device_release);
__init.unlocked_ioctl = Some(fastrpc_device_ioctl);
__init.compat_ioctl = Some(fastrpc_device_ioctl);
__init } };
    pub static fastrpc_match_table: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 102u8;
__init[0].compatible[6] = 97u8;
__init[0].compatible[7] = 115u8;
__init[0].compatible[8] = 116u8;
__init[0].compatible[9] = 114u8;
__init[0].compatible[10] = 112u8;
__init[0].compatible[11] = 99u8;
__init[0].compatible[12] = 45u8;
__init[0].compatible[13] = 99u8;
__init[0].compatible[14] = 111u8;
__init[0].compatible[15] = 109u8;
__init[0].compatible[16] = 112u8;
__init[0].compatible[17] = 117u8;
__init[0].compatible[18] = 116u8;
__init[0].compatible[19] = 101u8;
__init[0].compatible[20] = 45u8;
__init[0].compatible[21] = 99u8;
__init[0].compatible[22] = 98u8;
__init } };
    pub static mut fastrpc_cb_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(fastrpc_cb_probe);
__init.remove = Some(fastrpc_cb_remove);
__init.driver.name = ((b"qcom,fastrpc-cb\0".as_ptr()) as *const u8);
__init.driver.of_match_table = (((&raw const (fastrpc_match_table))) as *const of_device_id);
__init.driver.suppress_bind_attrs = ((1 as i32)) != 0;
__init } };
}
pub use __globals::g_frpc;
use __globals::fastrpc_dma_buf_ops;
use __globals::fastrpc_debugfs_fops;
use __globals::domains;
use __globals::fastrpc_fops;
use __globals::fastrpc_match_table;
use __globals::fastrpc_cb_driver;

core::arch::global_asm!(".globl init_module\n.set init_module, fastrpc_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, fastrpc_exit");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_fastrpc_driver_invoke: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad fastrpc_driver_invoke ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_fastrpc_driver_unregister: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad fastrpc_driver_unregister ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_fastrpc_driver_register: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad fastrpc_driver_register ; .previous");

// source line 58
#[inline(always)]
unsafe extern "C" fn getnstimediff(mut start: *mut timespec64) -> i64 {
    let mut ns: i64 = 0 as i64;
    let mut ts: timespec64 = core::mem::zeroed::<timespec64>();
    let mut b: timespec64 = core::mem::zeroed::<timespec64>();
    ktime_get_real_ts64((((&raw mut (ts))) as *mut timespec64));
    b = timespec64_sub(ts, (*(start)));
    ns = timespec64_to_ns((((((&raw mut (b))) as *mut timespec64)) as *const timespec64));
    return ns;
}

// source line 79
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fastrpc_update_gctx(mut cctx: *mut fastrpc_channel_ctx, mut flag: i32) {
    let mut ctx: *mut *mut fastrpc_channel_ctx = (((((((&raw mut (g_frpc).gctx)) as *mut *mut fastrpc_channel_ctx)).wrapping_offset(((*(cctx)).domain_id) as isize))) as *mut *mut fastrpc_channel_ctx);
    if ((flag) == ((1 as i32))) {
        (*(ctx)) = cctx;
    } else {
        (*(ctx)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_channel_ctx);
    }
}

// source line 90
unsafe extern "C" fn dma_buf_unmap_attachment_wrap(mut map: *mut fastrpc_map) {
    trace_fastrpc_dma_unmap((*((*((*(map)).fl)).cctx)).domain_id, (*(map)).phys, (*(map)).size, (*(map)).fd);
    dma_buf_unmap_attachment_unlocked((*(map)).attach, (*(map)).table, (0 as u32));
}

// source line 102
unsafe extern "C" fn dma_buf_map_attachment_wrap(mut map: *mut fastrpc_map) -> i32 {
    let mut err: i32 = (0 as i32);
    let mut table: *mut sg_table = dma_buf_map_attachment_unlocked((*(map)).attach, (0 as u32));
    if __kforge_is_err(((table) as *const core::ffi::c_void)) {
        err = ((__kforge_ptr_err(((table) as *const core::ffi::c_void))) as i32);
        return err;
    }
    (*(map)).table = table;
    return (0 as i32);
}

// source line 127
#[inline(always)]
unsafe extern "C" fn __fastrpc_dma_map_free(mut map: *mut fastrpc_map) {
    dma_buf_unmap_attachment_wrap(map);
    dma_buf_detach((*(map)).buf, (*(map)).attach);
    dma_buf_put((*(map)).buf);
}

// source line 134
unsafe extern "C" fn __fastrpc_free_map(mut map: *mut fastrpc_map) {
    let mut fl: *mut fastrpc_user = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_user);
    let mut smmucb: *mut fastrpc_smmu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_smmu);
    let mut perm: qcom_scm_vmperm = core::mem::zeroed::<qcom_scm_vmperm>();
    let mut vmid: i32 = 0 as i32;
    let mut src_perms: u64 = 0 as u64;
    let mut err: i32 = 0 as i32;
    let mut align_size: u64 = 0 as u64;
    '__lbl_free_map: {
        fl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_user);
        smmucb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_smmu);
        if (!(!(map).is_null())) {
            return;
        }
        fl = (*(map)).fl;
        if !(fl).is_null() {
            spin_lock((((&raw mut (*((*(map)).fl)).lock)) as *mut spinlock));
            list_del((((&raw mut (*(map)).node)) as *mut list_head));
            spin_unlock((((&raw mut (*((*(map)).fl)).lock)) as *mut spinlock));
        }
        if !((*(map)).table).is_null() {
            if ((!(fl).is_null()) && (((((*(map)).attr) & ((((1 as i32)) as u32)))) != 0)) {
                vmid = ((*((((&raw mut (*((*(fl)).cctx)).vmperms)) as *mut qcom_scm_vmperm)).wrapping_offset(((0 as i32)) as isize))).vmid;
                src_perms = (((8 as u64)) | ((((1 as u64)) << ((vmid) as u32))));
                err = (0 as i32);
                (perm).vmid = (3 as i32);
                (perm).perm = (7 as i32);
                err = qcom_scm_assign_mem((*(map)).phys, (*(map)).size, (((&raw mut (src_perms))) as *mut u64), (((((&raw mut (perm))) as *mut qcom_scm_vmperm)) as *const qcom_scm_vmperm), (((1 as i32)) as u32));
                if (err) != 0 {
                    { {
}
_dev_err((((*((*(fl)).cctx)).dev) as *const device), ((b"Failed to assign memory phys 0x%llx size 0x%llx err %d\0".as_ptr()) as *const u8), (*(map)).phys, (*(map)).size, err);
 };
                    break '__lbl_free_map;
                }
            }
            if ((((((*(map)).attr) & ((((16 as i32)) as u32)))) != 0) || ((((*(map)).flags) == ((((16 as i32)) as u32))))) {
                __fastrpc_dma_map_free(map);
            } else {
                smmucb = (*(map)).smmucb;
                mutex_lock((((&raw mut (*(smmucb)).map_mutex)) as *mut mutex));
                if (!(!((*(smmucb)).dev).is_null())) {
                    mutex_unlock((((&raw mut (*(smmucb)).map_mutex)) as *mut mutex));
                    break '__lbl_free_map;
                }
                __fastrpc_dma_map_free(map);
                { let __lp = ((&raw mut (*(smmucb)).allocatedbytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_sub({ let mut align_size: u64 = (0 as u64);
if (((*(map)).size) > ((((1073741824 as i32)) as u64))) {
    align_size = (((1073741824 as i32)) as u64);
} else {
    if (((*(map)).size) > ((((2097152 as i32)) as u64))) {
        align_size = (((2097152 as i32)) as u64);
    } else {
        align_size = (((4096 as i32)) as u64);
    }
}
(((((*(map)).size).wrapping_add(((align_size).wrapping_sub((((1 as i32)) as u64)))))) & ((!(((align_size).wrapping_sub((((1 as i32)) as u64))))))) }); *__lp = __nv; __nv };
                mutex_unlock((((&raw mut (*(smmucb)).map_mutex)) as *mut mutex));
            }
        }
    } // label: free_map
    kfree(((map) as *const core::ffi::c_void));
}

// source line 191
unsafe extern "C" fn fastrpc_free_map(mut r#ref: *mut kref) {
    let mut map: *mut fastrpc_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_map);
    map = { {
}
(((((((r#ref) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((112 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_map) };
    __fastrpc_free_map(map);
}

// source line 199
unsafe extern "C" fn fastrpc_map_put(mut map: *mut fastrpc_map) {
    if !(map).is_null() {
        kref_put((((&raw mut (*(map)).refcount)) as *mut kref), Some(fastrpc_free_map));
    }
}

// source line 205
unsafe extern "C" fn fastrpc_map_get(mut map: *mut fastrpc_map) -> i32 {
    if (!(!(map).is_null())) {
        return ((2 as i32)).wrapping_neg();
    }
    return (if (kref_get_unless_zero((((&raw mut (*(map)).refcount)) as *mut kref))) != 0 { (0 as i32) } else { ((2 as i32)).wrapping_neg() });
}

// source line 214
unsafe extern "C" fn fastrpc_map_lookup(mut fl: *mut fastrpc_user, mut fd: i32, mut va: u64, mut len: u64, mut buf: *mut dma_buf, mut mflags: i32, mut ppmap: *mut *mut fastrpc_map, mut take_ref: bool) -> i32 {
    let mut sess: *mut fastrpc_pool_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_pool_ctx);
    let mut map: *mut fastrpc_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_map);
    let mut ret: i32 = 0 as i32;
    '__lbl_error: {
        '__lbl_map_found: {
            sess = (*(fl)).sctx;
            map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_map);
            ret = ((2 as i32)).wrapping_neg();
            if ((mflags) == ((6 as i32))) {
                if (!(!(buf).is_null())) {
                    return ret;
                }
            } else {
                buf = dma_buf_get(fd);
                if __kforge_is_err(((buf) as *const core::ffi::c_void)) {
                    return ((__kforge_ptr_err(((buf) as *const core::ffi::c_void))) as i32);
                }
            }
            spin_lock((((&raw mut (*(fl)).lock)) as *mut spinlock));
            {
                map = { {
}
((((((((*((((&raw mut (*(fl)).maps)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_map) };
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut fastrpc_map = { {
}
(((((((((*(map)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_map) }; map = __v; __v }; }
                    if !((!((list_is_head((((((&raw mut (*(map)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(fl)).maps)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                    if (((((*(map)).buf) == (buf))) && ((((*(map)).fd) == (fd)))) {
                        break '__lbl_map_found;
                    }
                }
            }
            break '__lbl_error;
        } // label: map_found
        if take_ref {
            ret = fastrpc_map_get(map);
            if (ret) != 0 {
                {  };
                break '__lbl_error;
            }
        }
        (*(ppmap)) = map;
        ret = (0 as i32);
    } // label: error
    spin_unlock((((&raw mut (*(fl)).lock)) as *mut spinlock));
    if ((mflags) != ((6 as i32))) {
        dma_buf_put(buf);
    }
    return ret;
    0 as i32
}

// source line 265
unsafe extern "C" fn fastrpc_get_persistent_buf(mut fl: *mut fastrpc_user, mut size: u64, mut buf_type: i32, mut obuf: *mut *mut fastrpc_buf) -> bool {
    let mut i: u32 = (0 as u32);
    let mut found: bool = ((0 as i32)) != 0;
    let mut buf: *mut fastrpc_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_buf);
    spin_lock((((&raw mut (*(fl)).lock)) as *mut spinlock));
    if (((((!(((*(fl)).num_pers_hdrs) != 0))) || (((buf_type) != ((0 as i32)))))) || (((size) > ((4096 as u64))))) {
        spin_unlock((((&raw mut (*(fl)).lock)) as *mut spinlock));
        return found;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(fl)).num_pers_hdrs))) { break '__kf_loop_1; }
            buf = (((((*(fl)).hdr_bufs).wrapping_offset((i) as isize))) as *mut fastrpc_buf);
            if (!((*(buf)).in_use)) {
                (*(buf)).in_use = ((1 as i32)) != 0;
                (*(obuf)) = buf;
                found = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    spin_unlock((((&raw mut (*(fl)).lock)) as *mut spinlock));
    return found;
}

// source line 296
unsafe extern "C" fn __fastrpc_dma_buf_free(mut buf: *mut fastrpc_buf) {
    trace_fastrpc_dma_free((((*(buf)).domain_id) as i32), (*(buf)).phys, (*(buf)).size);
    dma_free_coherent((*(buf)).dev, (*(buf)).size, (*(buf)).virt, (((*(buf)).phys) & ((((4294967295 as u32)) as u64))));
    kfree(((buf) as *const core::ffi::c_void));
}

// source line 304
unsafe extern "C" fn __fastrpc_buf_free(mut buf: *mut fastrpc_buf) {
    let mut smmucb: *mut fastrpc_smmu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_smmu);
    if (((*(buf)).r#type) == ((((4 as i32)) as u32))) {
        __fastrpc_dma_buf_free(buf);
    } else {
        smmucb = (*(buf)).smmucb;
        mutex_lock((((&raw mut (*(smmucb)).map_mutex)) as *mut mutex));
        if !((*(smmucb)).dev).is_null() {
            { let __lp = ((&raw mut (*(smmucb)).allocatedbytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_sub({ let mut align_size: u64 = (0 as u64);
if (((*(buf)).size) > ((((1073741824 as i32)) as u64))) {
    align_size = (((1073741824 as i32)) as u64);
} else {
    if (((*(buf)).size) > ((((2097152 as i32)) as u64))) {
        align_size = (((2097152 as i32)) as u64);
    } else {
        align_size = (((4096 as i32)) as u64);
    }
}
(((((*(buf)).size).wrapping_add(((align_size).wrapping_sub((((1 as i32)) as u64)))))) & ((!(((align_size).wrapping_sub((((1 as i32)) as u64))))))) }); *__lp = __nv; __nv };
            __fastrpc_dma_buf_free(buf);
        }
        mutex_unlock((((&raw mut (*(smmucb)).map_mutex)) as *mut mutex));
    }
}

// source line 322
unsafe extern "C" fn fastrpc_cached_buf_list_add(mut buf: *mut fastrpc_buf) {
    let mut fl: *mut fastrpc_user = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_user);
    '__lbl_skip_buf_cache: {
        fl = (*(buf)).fl;
        if (((*(buf)).size) < ((((8388608 as i32)) as u64))) {
            spin_lock((((&raw mut (*(fl)).lock)) as *mut spinlock));
            if (((*(fl)).num_cached_buf) > ((((32 as i32)) as u32))) {
                spin_unlock((((&raw mut (*(fl)).lock)) as *mut spinlock));
                break '__lbl_skip_buf_cache;
            }
            list_add_tail((((&raw mut (*(buf)).node)) as *mut list_head), (((&raw mut (*(fl)).cached_bufs)) as *mut list_head));
            { let __lp = ((&raw mut (*(fl)).num_cached_buf)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            (*(buf)).r#type = ((((1 as i32)).wrapping_neg()) as u32);
            spin_unlock((((&raw mut (*(fl)).lock)) as *mut spinlock));
            return;
        }
    } // label: skip_buf_cache
    __fastrpc_buf_free(buf);
    return;
}

// source line 345
unsafe extern "C" fn fastrpc_buf_free(mut buf: *mut fastrpc_buf, mut cache: bool) {
    let mut fl: *mut fastrpc_user = (*(buf)).fl;
    if (*(buf)).in_use {
        spin_lock((((&raw mut (*(fl)).lock)) as *mut spinlock));
        (*(buf)).in_use = ((0 as i32)) != 0;
        spin_unlock((((&raw mut (*(fl)).lock)) as *mut spinlock));
        return;
    }
    if cache {
        fastrpc_cached_buf_list_add(buf);
    } else {
        __fastrpc_buf_free(buf);
    }
}

// source line 362
#[inline(always)]
unsafe extern "C" fn fastrpc_get_cached_buf(mut fl: *mut fastrpc_user, mut size: u64, mut buf_type: i32, mut obuf: *mut *mut fastrpc_buf) -> bool {
    let mut found: bool = ((0 as i32)) != 0;
    let mut buf: *mut fastrpc_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_buf);
    let mut n: *mut fastrpc_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_buf);
    let mut cbuf: *mut fastrpc_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_buf);
    if ((((buf_type) == ((3 as i32)))) || (((buf_type) == ((4 as i32))))) {
        return found;
    }
    spin_lock((((&raw mut (*(fl)).lock)) as *mut spinlock));
    {
        { { let __v: *mut fastrpc_buf = { {
}
((((((((*((((&raw mut (*(fl)).cached_bufs)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_buf) }; buf = __v; __v }; { let __v: *mut fastrpc_buf = { {
}
(((((((((*(buf)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_buf) }; n = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut fastrpc_buf = n; buf = __v; __v }; { let __v: *mut fastrpc_buf = { {
}
(((((((((*(n)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_buf) }; n = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(buf)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(fl)).cached_bufs)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((*(buf)).size) >= (size))) && ((((!(!(cbuf).is_null()))) || ((((*(cbuf)).size) > ((*(buf)).size)))))) {
                cbuf = buf;
            }
        }
    }
    if !(cbuf).is_null() {
        list_del_init((((&raw mut (*(cbuf)).node)) as *mut list_head));
        { let __lp = ((&raw mut (*(fl)).num_cached_buf)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    }
    spin_unlock((((&raw mut (*(fl)).lock)) as *mut spinlock));
    if !(cbuf).is_null() {
        (*(cbuf)).r#type = ((buf_type) as u32);
        (*(obuf)) = cbuf;
        found = ((1 as i32)) != 0;
    }
    return found;
}

// source line 391
unsafe extern "C" fn fastrpc_buf_list_free(mut fl: *mut fastrpc_user, mut buf_list: *mut list_head, mut is_cached_buf: bool) {
    let mut buf: *mut fastrpc_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_buf);
    let mut n: *mut fastrpc_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_buf);
    let mut free: *mut fastrpc_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_buf);
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            free = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_buf);
            spin_lock((((&raw mut (*(fl)).lock)) as *mut spinlock));
            {
                { { let __v: *mut fastrpc_buf = { {
}
((((((((*(buf_list)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_buf) }; buf = __v; __v }; { let __v: *mut fastrpc_buf = { {
}
(((((((((*(buf)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_buf) }; n = __v; __v } };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut fastrpc_buf = n; buf = __v; __v }; { let __v: *mut fastrpc_buf = { {
}
(((((((((*(n)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_buf) }; n = __v; __v } }; }
                    if !((!((list_is_head((((((&raw mut (*(buf)).node)) as *mut list_head)) as *const list_head), ((buf_list) as *const list_head))) != 0))) { break '__kf_loop_2; }
                    list_del((((&raw mut (*(buf)).node)) as *mut list_head));
                    if is_cached_buf {
                        { let __lp = ((&raw mut (*(fl)).num_cached_buf)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                    }
                    free = buf;
                    break '__kf_loop_2;
                }
            }
            spin_unlock((((&raw mut (*(fl)).lock)) as *mut spinlock));
            if !(free).is_null() {
                fastrpc_buf_free(free, ((0 as i32)) != 0);
            }
        }
        if !(!(free).is_null()) { break '__kf_loop_1; }
    }
}

// source line 419
unsafe extern "C" fn fastrpc_rootheap_buf_list_free(mut cctx: *mut fastrpc_channel_ctx) {
    let mut buf: *mut fastrpc_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_buf);
    let mut n: *mut fastrpc_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_buf);
    let mut free: *mut fastrpc_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_buf);
    let mut flags: u64 = (0 as u64);
    if (!((((*(cctx)).rootheap_bufs).num) != 0)) {
        return;
    }
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            free = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_buf);
            {
                {
                    (1 as i32);
                    flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cctx)).lock)) as *mut spinlock)));
                }
                {
                }
                {
                }
            }
            {
                { { let __v: *mut fastrpc_buf = { {
}
((((((((*((((&raw mut ((*(cctx)).rootheap_bufs).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_buf) }; buf = __v; __v }; { let __v: *mut fastrpc_buf = { {
}
(((((((((*(buf)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_buf) }; n = __v; __v } };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut fastrpc_buf = n; buf = __v; __v }; { let __v: *mut fastrpc_buf = { {
}
(((((((((*(n)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_buf) }; n = __v; __v } }; }
                    if !((!((list_is_head((((((&raw mut (*(buf)).node)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(cctx)).rootheap_bufs).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                    list_del((((&raw mut (*(buf)).node)) as *mut list_head));
                    { let __lp = ((&raw mut ((*(cctx)).rootheap_bufs).num)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                    free = buf;
                    break '__kf_loop_2;
                }
            }
            spin_unlock_irqrestore((((&raw mut (*(cctx)).lock)) as *mut spinlock), flags);
            if !(free).is_null() {
                __fastrpc_buf_free(free);
            }
        }
        if !(!(free).is_null()) { break '__kf_loop_1; }
    }
}

// source line 444
#[inline(always)]
unsafe extern "C" fn __fastrpc_dma_alloc(mut buf: *mut fastrpc_buf) {
    (*(buf)).virt = dma_alloc_coherent((*(buf)).dev, (*(buf)).size, (((&raw mut (*(buf)).phys)) as *mut u64), (3264 as u32));
}

// source line 450
unsafe extern "C" fn __fastrpc_buf_alloc(mut fl: *mut fastrpc_user, mut smmucb: *mut fastrpc_smmu, mut domain_id: u32, mut size: u64, mut obuf: *mut *mut fastrpc_buf, mut buf_type: u32) -> i32 {
    let mut buf: *mut fastrpc_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_buf);
    let mut start_ts: timespec64 = core::mem::zeroed::<timespec64>();
    let mut end_ts: timespec64 = core::mem::zeroed::<timespec64>();
    if (((!((size) != 0))) || (((size) > ((((((2147483647 as u32)) as i32)) as u64))))) {
        return ((14 as i32)).wrapping_neg();
    }
    buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((168u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((168u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut fastrpc_buf);
    if (!(!(buf).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    INIT_LIST_HEAD((((&raw mut (*(buf)).attachments)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut (*(buf)).node)) as *mut list_head));
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(buf)).lock)) as *mut mutex), ((b"&buf->lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    (*(buf)).fl = fl;
    (*(buf)).virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (*(buf)).phys = (0 as u64);
    (*(buf)).size = size;
    (*(buf)).raddr = (0 as u64);
    (*(buf)).r#type = buf_type;
    (*(buf)).domain_id = domain_id;
    ktime_get_boottime_ts64((((&raw mut (start_ts))) as *mut timespec64));
    if ((buf_type) == ((((4 as i32)) as u32))) {
        (*(buf)).dev = (*((*(fl)).cctx)).dev;
        if !((*((*(fl)).cctx)).dev).is_null() {
            __fastrpc_dma_alloc(buf);
        }
    } else {
        (*(buf)).dev = (*(smmucb)).dev;
        (*(buf)).smmucb = smmucb;
        mutex_lock((((&raw mut (*(smmucb)).map_mutex)) as *mut mutex));
        if !((*(smmucb)).dev).is_null() {
            __fastrpc_dma_alloc(buf);
        }
        if !((*(buf)).virt).is_null() {
            { let __lp = ((&raw mut (*(smmucb)).allocatedbytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add({ let mut align_size: u64 = (0 as u64);
if (((*(buf)).size) > ((((1073741824 as i32)) as u64))) {
    align_size = (((1073741824 as i32)) as u64);
} else {
    if (((*(buf)).size) > ((((2097152 as i32)) as u64))) {
        align_size = (((2097152 as i32)) as u64);
    } else {
        align_size = (((4096 as i32)) as u64);
    }
}
(((((*(buf)).size).wrapping_add(((align_size).wrapping_sub((((1 as i32)) as u64)))))) & ((!(((align_size).wrapping_sub((((1 as i32)) as u64))))))) }); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (*(buf)).phys)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((((*(smmucb)).sid) as u64)) << (((32 as i32)) as u32))); *__lp = __nv; __nv };
        }
        mutex_unlock((((&raw mut (*(smmucb)).map_mutex)) as *mut mutex));
    }
    if (!(!((*(buf)).virt).is_null())) {
        mutex_destroy((((&raw mut (*(buf)).lock)) as *mut mutex));
        kfree(((buf) as *const core::ffi::c_void));
        return ((12 as i32)).wrapping_neg();
    }
    (*(obuf)) = buf;
    trace_fastrpc_dma_alloc(((domain_id) as i32), (*(buf)).phys, (*(buf)).size, (((*(buf)).r#type) as u64), (0 as i32));
    ktime_get_boottime_ts64((((&raw mut (end_ts))) as *mut timespec64));
    (*(buf)).alloc_time = timespec64_sub(end_ts, start_ts);
    return (0 as i32);
}

// source line 514
unsafe extern "C" fn fastrpc_buf_alloc(mut fl: *mut fastrpc_user, mut smmucb: *mut fastrpc_smmu, mut size: u64, mut buf_type: u32, mut obuf: *mut *mut fastrpc_buf) -> i32 {
    let mut ret: i32 = 0 as i32;
    if fastrpc_get_persistent_buf(fl, size, ((buf_type) as i32), obuf) {
        return (0 as i32);
    }
    if fastrpc_get_cached_buf(fl, size, ((buf_type) as i32), obuf) {
        return (0 as i32);
    }
    ret = __fastrpc_buf_alloc(fl, smmucb, (((*((*(fl)).cctx)).domain_id) as u32), size, obuf, buf_type);
    if ((ret) == (((12 as i32)).wrapping_neg())) {
        fastrpc_buf_list_free(fl, (((&raw mut (*(fl)).cached_bufs)) as *mut list_head), ((1 as i32)) != 0);
        ret = __fastrpc_buf_alloc(fl, smmucb, (((*((*(fl)).cctx)).domain_id) as u32), size, obuf, buf_type);
        if (ret) != 0 {
            return ret;
        }
    }
    return ret;
}

// source line 551
unsafe extern "C" fn fastrpc_smmu_device_lookup(mut sess: *mut fastrpc_pool_ctx, mut size: u64, mut smmuidx: u32) -> u32 {
    let mut smmucb: *mut fastrpc_smmu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_smmu);
    {
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = smmuidx; let __nv = (__old).wrapping_add(1); smmuidx = __nv; __old }; }
            if !(((smmuidx) < ((*(sess)).smmucount))) { break '__kf_loop_1; }
            smmucb = (((((((&raw mut (*(sess)).smmucb)) as *mut fastrpc_smmu)).wrapping_offset((smmuidx) as isize))) as *mut fastrpc_smmu);
            if (((*(smmucb)).maxallocsize) == ((0 as u64))) {
                break '__kf_loop_1;
            }
            if ((((size) >= ((*(smmucb)).minallocsize))) && (((size) < ((((*(smmucb)).totalbytes).wrapping_sub((*(smmucb)).allocatedbytes)))))) {
                break '__kf_loop_1;
            }
        }
    }
    return smmuidx;
}

// source line 582
unsafe extern "C" fn fastrpc_smmu_buf_alloc(mut fl: *mut fastrpc_user, mut size: u64, mut buf_type: u32, mut obuf: *mut *mut fastrpc_buf) -> i32 {
    let mut err: i32 = 0 as i32;
    let mut sess: *mut fastrpc_pool_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_pool_ctx);
    let mut smmucb: *mut fastrpc_smmu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_smmu);
    let mut smmuidx: u32 = 0 as u32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                err = (0 as i32);
                sess = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_pool_ctx);
                smmucb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_smmu);
                smmuidx = (0 as u32);
                sess = (*(fl)).sctx;
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: retry_alloc
            1 => {
                smmuidx = fastrpc_smmu_device_lookup(sess, size, smmuidx);
                if ((smmuidx) >= ((*(sess)).smmucount)) {
                    { {
}
_dev_err((((*((*(fl)).cctx)).dev) as *const device), ((b"%s: No valid smmu context bank found for size 0x%llx\n\0".as_ptr()) as *const u8), ((b"fastrpc_smmu_buf_alloc\0".as_ptr()) as *const u8), size);
 };
                    err = ((63 as i32)).wrapping_neg();
                    return err;
                } else {
                    smmucb = (((((((&raw mut (*(sess)).smmucb)) as *mut fastrpc_smmu)).wrapping_offset((smmuidx) as isize))) as *mut fastrpc_smmu);
                }
                err = fastrpc_buf_alloc(fl, smmucb, size, buf_type, obuf);
                if ((((err) == (((12 as i32)).wrapping_neg()))) || (((err) == (((22 as i32)).wrapping_neg())))) {
                    { let __old = smmuidx; let __nv = (__old).wrapping_add(1); smmuidx = __nv; __old };
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                return err;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 615
unsafe extern "C" fn fastrpc_channel_ctx_free(mut r#ref: *mut kref) {
    let mut cctx: *mut fastrpc_channel_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_channel_ctx);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    cctx = { {
}
(((((((r#ref) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((11656 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_channel_ctx) };
    mutex_destroy((((&raw mut (*(cctx)).wake_mutex)) as *mut mutex));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((14 as i32)))) { break '__kf_loop_1; }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < (((*((((&raw mut (*(cctx)).session)) as *mut fastrpc_pool_ctx)).wrapping_offset((i) as isize))).smmucount))) { break '__kf_loop_2; }
                    mutex_destroy((((&raw mut ((*((((&raw mut ((*((((&raw mut (*(cctx)).session)) as *mut fastrpc_pool_ctx)).wrapping_offset((i) as isize))).smmucb)) as *mut fastrpc_smmu)).wrapping_offset((j) as isize))).map_mutex)) as *mut mutex));
                }
            }
        }
    }
    ida_destroy((((&raw mut (*(cctx)).tgid_frpc_ida)) as *mut ida));
    kfree(((cctx) as *const core::ffi::c_void));
}

// source line 630
unsafe extern "C" fn fastrpc_channel_ctx_get(mut cctx: *mut fastrpc_channel_ctx) {
    kref_get((((&raw mut (*(cctx)).refcount)) as *mut kref));
}

// source line 635
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fastrpc_channel_ctx_put(mut cctx: *mut fastrpc_channel_ctx) {
    kref_put((((&raw mut (*(cctx)).refcount)) as *mut kref), Some(fastrpc_channel_ctx_free));
}

// source line 640
unsafe extern "C" fn fastrpc_context_free(mut r#ref: *mut kref) {
    let mut ctx: *mut fastrpc_invoke_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_invoke_ctx);
    let mut cctx: *mut fastrpc_channel_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_channel_ctx);
    let mut flags: u64 = 0 as u64;
    let mut i: i32 = 0 as i32;
    ctx = { {
}
(((((((r#ref) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((104 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_invoke_ctx) };
    cctx = (*(ctx)).cctx;
    mutex_lock((((&raw mut (*((*(ctx)).fl)).map_mutex)) as *mut mutex));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(ctx)).nbufs))) { break '__kf_loop_1; }
            fastrpc_map_put((*((*(ctx)).maps).wrapping_offset((i) as isize)));
        }
    }
    mutex_unlock((((&raw mut (*((*(ctx)).fl)).map_mutex)) as *mut mutex));
    if !((*(ctx)).buf).is_null() {
        fastrpc_buf_free((*(ctx)).buf, ((1 as i32)) != 0);
    }
    if ((*((*(ctx)).fl)).profile) != 0 {
        kfree((((*(ctx)).perf) as *const core::ffi::c_void));
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cctx)).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    idr_remove((((&raw mut (*(cctx)).ctx_idr)) as *mut idr), (((((*(ctx)).ctxid) >> (((6 as i32)) as u32))) & ((((1023 as i32)) as u64))));
    spin_unlock_irqrestore((((&raw mut (*(cctx)).lock)) as *mut spinlock), flags);
    trace_fastrpc_context_free(((ctx) as u64), (*(ctx)).ctxid, (*(ctx)).handle, (*(ctx)).sc);
    kfree((((*(ctx)).maps) as *const core::ffi::c_void));
    kfree((((*(ctx)).olaps) as *const core::ffi::c_void));
    kfree((((*(ctx)).args) as *const core::ffi::c_void));
    kfree((((*(ctx)).outbufs) as *const core::ffi::c_void));
    kfree(((ctx) as *const core::ffi::c_void));
    fastrpc_channel_ctx_put(cctx);
}

// source line 682
unsafe extern "C" fn fastrpc_context_put(mut ctx: *mut fastrpc_invoke_ctx) {
    kref_put((((&raw mut (*(ctx)).refcount)) as *mut kref), Some(fastrpc_context_free));
}

// source line 697
unsafe extern "C" fn sorted_lists_intersection(mut listA: *mut u32, mut lenA: u32, mut listB: *mut u32, mut lenB: u32) -> u32 {
    let mut i: u32 = (0 as u32);
    let mut j: u32 = (0 as u32);
    '__kf_loop_1: while ((((i) < (lenA))) && (((j) < (lenB)))) {
        if (((*(listA).wrapping_offset((i) as isize))) < ((*(listB).wrapping_offset((j) as isize)))) {
            { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
        } else {
            if (((*(listA).wrapping_offset((i) as isize))) > ((*(listB).wrapping_offset((j) as isize)))) {
                { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
            } else {
                return (*(listA).wrapping_offset((i) as isize));
            }
        }
    }
    return (0 as u32);
}

// source line 713
unsafe extern "C" fn uint_cmp_func(mut p1: *const core::ffi::c_void, mut p2: *const core::ffi::c_void) -> i32 {
    let mut a1: u32 = (*(((p1) as *mut u32)));
    let mut a2: u32 = (*(((p2) as *mut u32)));
    return (if ((a1) == (a2)) { (0 as i32) } else { (if ((a1) < (a2)) { ((1 as i32)).wrapping_neg() } else { (1 as i32) }) });
}

// source line 721
unsafe extern "C" fn olaps_cmp(mut a: *const core::ffi::c_void, mut b: *const core::ffi::c_void) -> i32 {
    let mut pa: *mut fastrpc_buf_overlap = ((a) as *mut fastrpc_buf_overlap);
    let mut pb: *mut fastrpc_buf_overlap = ((b) as *mut fastrpc_buf_overlap);
    let mut st: i32 = (if (((*(pa)).start) == ((*(pb)).start)) { (0 as i32) } else { (if (((*(pa)).start) < ((*(pb)).start)) { ((1 as i32)).wrapping_neg() } else { (1 as i32) }) });
    let mut ed: i32 = (if (((*(pb)).end) == ((*(pa)).end)) { (0 as i32) } else { (if (((*(pb)).end) < ((*(pa)).end)) { ((1 as i32)).wrapping_neg() } else { (1 as i32) }) });
    return (if ((st) == ((0 as i32))) { ed } else { st });
}

// source line 747
unsafe extern "C" fn fastrpc_get_buff_overlaps(mut ctx: *mut fastrpc_invoke_ctx) -> i32 {
    let mut ion_buf_end_pos: u64 = (0 as u64);
    let mut non_ion_buf_end_pos: u64 = (0 as u64);
    let mut i: i32 = 0 as i32;
    let mut dev: *mut device = ((*((((&raw mut (*((*((*(ctx)).fl)).sctx)).smmucb)) as *mut fastrpc_smmu)).wrapping_offset(((0 as i32)) as isize))).dev;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((i) < ((*(ctx)).nbufs))) { break '__kf_loop_1; }
            ((*((*(ctx)).olaps).wrapping_offset((i) as isize))).start = ((*((*(ctx)).args).wrapping_offset((i) as isize))).ptr;
            if ((((*((*(ctx)).olaps).wrapping_offset((i) as isize))).start) > ((((!((0 as u64)))).wrapping_sub(((*((*(ctx)).args).wrapping_offset((i) as isize))).length)))) {
                {  };
                return ((14 as i32)).wrapping_neg();
            }
            ((*((*(ctx)).olaps).wrapping_offset((i) as isize))).end = ((((*((*(ctx)).olaps).wrapping_offset((i) as isize))).start).wrapping_add(((*((*(ctx)).args).wrapping_offset((i) as isize))).length));
            ((*((*(ctx)).olaps).wrapping_offset((i) as isize))).raix = i;
        }
    }
    sort((((*(ctx)).olaps) as *mut core::ffi::c_void), (((*(ctx)).nbufs) as u64), (48u64), Some(olaps_cmp), (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, i32)>::None));
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((i) < ((*(ctx)).nbufs))) { break '__kf_loop_2; }
            let mut last_buf_end: *mut u64 = (if ((((*((*(ctx)).args).wrapping_offset((((*((*(ctx)).olaps).wrapping_offset((i) as isize))).raix) as isize))).fd) <= ((0 as i32))) { (((&raw mut (non_ion_buf_end_pos))) as *mut u64) } else { (((&raw mut (ion_buf_end_pos))) as *mut u64) });
            if ((((*((*(ctx)).olaps).wrapping_offset((i) as isize))).start) < ((*(last_buf_end)))) {
                ((*((*(ctx)).olaps).wrapping_offset((i) as isize))).mstart = (*(last_buf_end));
                ((*((*(ctx)).olaps).wrapping_offset((i) as isize))).mend = ((*((*(ctx)).olaps).wrapping_offset((i) as isize))).end;
                ((*((*(ctx)).olaps).wrapping_offset((i) as isize))).offset = (((*(last_buf_end))).wrapping_sub(((*((*(ctx)).olaps).wrapping_offset((i) as isize))).start));
                if ((((*((*(ctx)).olaps).wrapping_offset((i) as isize))).end) > ((*(last_buf_end)))) {
                    (*(last_buf_end)) = ((*((*(ctx)).olaps).wrapping_offset((i) as isize))).end;
                } else {
                    ((*((*(ctx)).olaps).wrapping_offset((i) as isize))).mend = (0 as u64);
                    ((*((*(ctx)).olaps).wrapping_offset((i) as isize))).mstart = (0 as u64);
                }
            } else {
                ((*((*(ctx)).olaps).wrapping_offset((i) as isize))).mend = ((*((*(ctx)).olaps).wrapping_offset((i) as isize))).end;
                ((*((*(ctx)).olaps).wrapping_offset((i) as isize))).mstart = ((*((*(ctx)).olaps).wrapping_offset((i) as isize))).start;
                ((*((*(ctx)).olaps).wrapping_offset((i) as isize))).offset = (0 as u64);
                (*(last_buf_end)) = ((*((*(ctx)).olaps).wrapping_offset((i) as isize))).end;
            }
        }
    }
    return (0 as i32);
}

// source line 797
unsafe extern "C" fn fastrpc_context_alloc(mut user: *mut fastrpc_user, mut kernel: u32, mut sc: u32, mut invoke: *mut fastrpc_enhanced_invoke) -> *mut fastrpc_invoke_ctx {
    let mut cctx: *mut fastrpc_channel_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_channel_ctx);
    let mut ctx: *mut fastrpc_invoke_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_invoke_ctx);
    let mut flags: u64 = 0 as u64;
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__7: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__8: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err_alloc: {
        '__lbl_err_perf_alloc: {
            '__lbl_err_idr: {
                cctx = (*(user)).cctx;
                ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_invoke_ctx);
                ctx = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((256u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((256u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut fastrpc_invoke_ctx);
                if (!(!(ctx).is_null())) {
                    return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut fastrpc_invoke_ctx);
                }
                INIT_LIST_HEAD((((&raw mut (*(ctx)).node)) as *mut list_head));
                (*(ctx)).fl = user;
                (*(ctx)).nscalars = ((((((((((((sc) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))).wrapping_add(((((sc) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))))).wrapping_add(((((sc) >> (((4 as i32)) as u32))) & ((((15 as i32)) as u32)))))).wrapping_add(((sc) & ((((15 as i32)) as u32)))))) as i32);
                (*(ctx)).nbufs = ((((((((sc) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))).wrapping_add(((((sc) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))))) as i32);
                if ((*(ctx)).nscalars) != 0 {
                    (*(ctx)).maps = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kmalloc_array_noprof((((*(ctx)).nscalars) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kmalloc_array_noprof((((*(ctx)).nscalars) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut *mut fastrpc_map);
                    if (!(!((*(ctx)).maps).is_null())) {
                        ret = ((12 as i32)).wrapping_neg();
                        break '__lbl_err_alloc;
                    }
                    (*(ctx)).olaps = (({ { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = _kmalloc_array_noprof((((*(ctx)).nscalars) as u64), (48u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__3 = _kmalloc_array_noprof((((*(ctx)).nscalars) as u64), (48u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__3 } }) as *mut fastrpc_buf_overlap);
                    if (!(!((*(ctx)).olaps).is_null())) {
                        ret = ((12 as i32)).wrapping_neg();
                        break '__lbl_err_alloc;
                    }
                    (*(ctx)).args = (({ { let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__5 = _kmalloc_array_noprof((((*(ctx)).nscalars) as u64), (24u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__5 = _kmalloc_array_noprof((((*(ctx)).nscalars) as u64), (24u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__5 } }) as *mut fastrpc_invoke_args);
                    if (!(!((*(ctx)).args).is_null())) {
                        ret = ((12 as i32)).wrapping_neg();
                        break '__lbl_err_alloc;
                    }
                    if (!((kernel) != 0)) {
                        if (copy_from_user((((*(ctx)).args) as *mut core::ffi::c_void), ((((((*(invoke)).inv).args) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((((*(ctx)).nscalars) as u64)).wrapping_mul((24u64))))) != 0 {
                            ret = ((14 as i32)).wrapping_neg();
                            break '__lbl_err_alloc;
                        }
                    } else {
                        memcpy((((*(ctx)).args) as *mut core::ffi::c_void), ((((((*(invoke)).inv).args) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((((*(ctx)).nscalars) as u64)).wrapping_mul((24u64))));
                    }
                    ((*(invoke)).inv).args = (((*(ctx)).args) as u64);
                    ret = fastrpc_get_buff_overlaps(ctx);
                    if (ret) != 0 {
                        break '__lbl_err_alloc;
                    }
                }
                fastrpc_channel_ctx_get(cctx);
                (*(ctx)).crc = (((*(invoke)).crc) as *mut u32);
                (*(ctx)).perf_dsp = (((*(invoke)).perf_dsp) as *mut u64);
                (*(ctx)).perf_kernel = (((*(invoke)).perf_kernel) as *mut u64);
                if ((*((*(ctx)).fl)).profile) != 0 {
                    (*(ctx)).perf = (({ { let mut _res__7: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__8: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__7 = _kzalloc_noprof((80u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__7 = _kzalloc_noprof((80u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__7 } }) as *mut fastrpc_perf);
                    if (!(!((*(ctx)).perf).is_null())) {
                        ret = ((12 as i32)).wrapping_neg();
                        break '__lbl_err_perf_alloc;
                    }
                    (*((*(ctx)).perf)).tid = (((*((*(ctx)).fl)).tgid) as u64);
                }
                (*(ctx)).handle = ((*(invoke)).inv).handle;
                (*(ctx)).sc = sc;
                (*(ctx)).retval = ((1 as i32)).wrapping_neg();
                (*(ctx)).pid = (*(get_current())).pid;
                (*(ctx)).tgid = (*(user)).tgid;
                (*(ctx)).cctx = cctx;
                (*(ctx)).rsp_flags = (0 as u32);
                (*(ctx)).is_work_done = ((0 as i32)) != 0;
                init_completion((((&raw mut (*(ctx)).work)) as *mut completion));
                spin_lock((((&raw mut (*(user)).lock)) as *mut spinlock));
                list_add_tail((((&raw mut (*(ctx)).node)) as *mut list_head), (((&raw mut (*(user)).pending)) as *mut list_head));
                spin_unlock((((&raw mut (*(user)).lock)) as *mut spinlock));
                {
                    {
                        (1 as i32);
                        flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cctx)).lock)) as *mut spinlock)));
                    }
                    {
                    }
                    {
                    }
                }
                ret = idr_alloc_cyclic((((&raw mut (*(cctx)).ctx_idr)) as *mut idr), ((ctx) as *mut core::ffi::c_void), (1 as i32), (1024 as i32), (2080 as u32));
                if ((ret) < ((0 as i32))) {
                    spin_unlock_irqrestore((((&raw mut (*(cctx)).lock)) as *mut spinlock), flags);
                    break '__lbl_err_idr;
                }
                { let __lp = ((&raw mut (*(cctx)).jobid)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                (*(ctx)).ctxid = (((*(ctx)).ctxid) | ((((*(cctx)).jobid) << (((16 as i32)) as u32))));
                (*(ctx)).ctxid = (((*(ctx)).ctxid) | (((((((ret) & ((1023 as i32)))) << (((6 as i32)) as u32))) as u64)));
                spin_unlock_irqrestore((((&raw mut (*(cctx)).lock)) as *mut spinlock), flags);
                trace_fastrpc_context_alloc(((ctx) as u64), (*(ctx)).ctxid, (*(ctx)).handle, (*(ctx)).sc);
                kref_init((((&raw mut (*(ctx)).refcount)) as *mut kref));
                return ctx;
            } // label: err_idr
            spin_lock((((&raw mut (*(user)).lock)) as *mut spinlock));
            list_del((((&raw mut (*(ctx)).node)) as *mut list_head));
            spin_unlock((((&raw mut (*(user)).lock)) as *mut spinlock));
        } // label: err_perf_alloc
        fastrpc_channel_ctx_put(cctx);
    } // label: err_alloc
    kfree((((*(ctx)).maps) as *const core::ffi::c_void));
    kfree((((*(ctx)).olaps) as *const core::ffi::c_void));
    kfree((((*(ctx)).args) as *const core::ffi::c_void));
    kfree(((ctx) as *const core::ffi::c_void));
    return ((__kforge_err_ptr((((ret) as i64)) as i64)) as *mut fastrpc_invoke_ctx);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_invoke_ctx)
}

// source line 914
unsafe extern "C" fn fastrpc_context_restore_interrupted(mut fl: *mut fastrpc_user, mut inv: *mut fastrpc_invoke) -> *mut fastrpc_invoke_ctx {
    let mut ctx: *mut fastrpc_invoke_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_invoke_ctx);
    let mut ictx: *mut fastrpc_invoke_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_invoke_ctx);
    let mut n: *mut fastrpc_invoke_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_invoke_ctx);
    spin_lock((((&raw mut (*(fl)).lock)) as *mut spinlock));
    {
        { { let __v: *mut fastrpc_invoke_ctx = { {
}
((((((((*((((&raw mut (*(fl)).interrupted)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_invoke_ctx) }; ictx = __v; __v }; { let __v: *mut fastrpc_invoke_ctx = { {
}
(((((((((*(ictx)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_invoke_ctx) }; n = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut fastrpc_invoke_ctx = n; ictx = __v; __v }; { let __v: *mut fastrpc_invoke_ctx = { {
}
(((((((((*(n)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_invoke_ctx) }; n = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(ictx)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(fl)).interrupted)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(ictx)).pid) == ((*(get_current())).pid)) {
                if (((((*(inv)).sc) != ((*(ictx)).sc))) || ((((*(ictx)).fl) != (fl)))) {
                    { {
}
_dev_err(((((*((((&raw mut (*((*((*(ictx)).fl)).sctx)).smmucb)) as *mut fastrpc_smmu)).wrapping_offset(((0 as i32)) as isize))).dev) as *const device), ((b"interrupted sc (0x%x) or fl (%pK) does not match with invoke sc (0x%x) or fl (%pK)\n\0".as_ptr()) as *const u8), (*(ictx)).sc, (*(ictx)).fl, (*(inv)).sc, fl);
 };
                    spin_unlock((((&raw mut (*(fl)).lock)) as *mut spinlock));
                    return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut fastrpc_invoke_ctx);
                } else {
                    ctx = ictx;
                    list_del((((&raw mut (*(ctx)).node)) as *mut list_head));
                    list_add_tail((((&raw mut (*(ctx)).node)) as *mut list_head), (((&raw mut (*(fl)).pending)) as *mut list_head));
                }
                break '__kf_loop_1;
            }
        }
    }
    spin_unlock((((&raw mut (*(fl)).lock)) as *mut spinlock));
    return ctx;
}

// source line 940
unsafe extern "C" fn fastrpc_context_save_interrupted(mut ctx: *mut fastrpc_invoke_ctx) {
    trace_fastrpc_context_interrupt((*((*(ctx)).cctx)).domain_id, ((ctx) as u64), ((*(ctx)).msg).ctx, ((*(ctx)).msg).handle, ((*(ctx)).msg).sc);
    spin_lock((((&raw mut (*((*(ctx)).fl)).lock)) as *mut spinlock));
    list_del((((&raw mut (*(ctx)).node)) as *mut list_head));
    list_add_tail((((&raw mut (*(ctx)).node)) as *mut list_head), (((&raw mut (*((*(ctx)).fl)).interrupted)) as *mut list_head));
    spin_unlock((((&raw mut (*((*(ctx)).fl)).lock)) as *mut spinlock));
}

// source line 952
unsafe extern "C" fn fastrpc_map_dma_buf(mut attachment: *mut dma_buf_attachment, mut dir: u32) -> *mut sg_table {
    let mut a: *mut fastrpc_dma_buf_attachment = (((*(attachment)).r#priv) as *mut fastrpc_dma_buf_attachment);
    let mut table: *mut sg_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
    let mut ret: i32 = 0 as i32;
    table = (((&raw mut (*(a)).sgt)) as *mut sg_table);
    ret = dma_map_sgtable((*(attachment)).dev, table, dir, (0 as u64));
    if (ret) != 0 {
        table = ((__kforge_err_ptr((((ret) as i64)) as i64)) as *mut sg_table);
    }
    return table;
}

// source line 967
unsafe extern "C" fn fastrpc_unmap_dma_buf(mut attach: *mut dma_buf_attachment, mut table: *mut sg_table, mut dir: u32) {
    dma_unmap_sgtable((*(attach)).dev, table, dir, (0 as u64));
}

// source line 974
unsafe extern "C" fn fastrpc_release(mut dmabuf: *mut dma_buf) {
    let mut buffer: *mut fastrpc_buf = (((*(dmabuf)).r#priv) as *mut fastrpc_buf);
    fastrpc_buf_free(buffer, ((0 as i32)) != 0);
}

// source line 981
unsafe extern "C" fn fastrpc_dma_buf_attach(mut dmabuf: *mut dma_buf, mut attachment: *mut dma_buf_attachment) -> i32 {
    let mut a: *mut fastrpc_dma_buf_attachment = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_dma_buf_attachment);
    let mut buffer: *mut fastrpc_buf = (((*(dmabuf)).r#priv) as *mut fastrpc_buf);
    let mut ret: i32 = 0 as i32;
    a = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut fastrpc_dma_buf_attachment);
    if (!(!(a).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    ret = dma_get_sgtable_attrs((*(buffer)).dev, (((&raw mut (*(a)).sgt)) as *mut sg_table), (*(buffer)).virt, (((*(buffer)).phys) & ((((4294967295 as u32)) as u64))), (*(buffer)).size, (0 as u64));
    if ((ret) < ((0 as i32))) {
        { {
}
_dev_err((((*(buffer)).dev) as *const device), ((b"failed to get scatterlist from DMA API\n\0".as_ptr()) as *const u8));
 };
        kfree(((a) as *const core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    (*(a)).dev = (*(attachment)).dev;
    INIT_LIST_HEAD((((&raw mut (*(a)).node)) as *mut list_head));
    (*(attachment)).r#priv = ((a) as *mut core::ffi::c_void);
    mutex_lock((((&raw mut (*(buffer)).lock)) as *mut mutex));
    list_add((((&raw mut (*(a)).node)) as *mut list_head), (((&raw mut (*(buffer)).attachments)) as *mut list_head));
    mutex_unlock((((&raw mut (*(buffer)).lock)) as *mut mutex));
    return (0 as i32);
}

// source line 1011
unsafe extern "C" fn fastrpc_dma_buf_detatch(mut dmabuf: *mut dma_buf, mut attachment: *mut dma_buf_attachment) {
    let mut a: *mut fastrpc_dma_buf_attachment = (((*(attachment)).r#priv) as *mut fastrpc_dma_buf_attachment);
    let mut buffer: *mut fastrpc_buf = (((*(dmabuf)).r#priv) as *mut fastrpc_buf);
    mutex_lock((((&raw mut (*(buffer)).lock)) as *mut mutex));
    list_del((((&raw mut (*(a)).node)) as *mut list_head));
    mutex_unlock((((&raw mut (*(buffer)).lock)) as *mut mutex));
    sg_free_table((((&raw mut (*(a)).sgt)) as *mut sg_table));
    kfree(((a) as *const core::ffi::c_void));
}

// source line 1024
unsafe extern "C" fn fastrpc_vmap(mut dmabuf: *mut dma_buf, mut map: *mut iosys_map) -> i32 {
    let mut buf: *mut fastrpc_buf = (((*(dmabuf)).r#priv) as *mut fastrpc_buf);
    iosys_map_set_vaddr(map, (*(buf)).virt);
    return (0 as i32);
}

// source line 1033
unsafe extern "C" fn fastrpc_mmap(mut dmabuf: *mut dma_buf, mut vma: *mut vm_area_struct) -> i32 {
    let mut buf: *mut fastrpc_buf = (((*(dmabuf)).r#priv) as *mut fastrpc_buf);
    let mut size: u64 = (((*(vma)).vm_end).wrapping_sub((*(vma)).vm_start));
    return dma_mmap_attrs((*(buf)).dev, vma, (*(buf)).virt, (((*(buf)).phys) & ((((4294967295 as u32)) as u64))), size, (0 as u64));
}

// source line 1053
unsafe extern "C" fn fastrpc_session_alloc(mut fl: *mut fastrpc_user, mut secure: bool) -> *mut fastrpc_pool_ctx {
    let mut session: *mut fastrpc_pool_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_pool_ctx);
    let mut isess: *mut fastrpc_pool_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_pool_ctx);
    let mut cctx: *mut fastrpc_channel_ctx = (*(fl)).cctx;
    let mut flags: u64 = 0 as u64;
    let mut sharedcb: bool = (*(fl)).sharedcb;
    let mut pd_type: i32 = (((*(fl)).pd_type) as i32);
    let mut i: i32 = 0 as i32;
    if (!(!((*(cctx)).dev).is_null())) {
        return session;
    }
    if (((((secure) as i32)) != 0) && (((((*(cctx)).pd_type) as i32)) != 0)) {
        pd_type = (6 as i32);
        sharedcb = ((1 as i32)) != 0;
    } else {
        if secure {
            pd_type = (0 as i32);
        }
    }
    if ((!((*(fl)).sctx).is_null()) && ((!(secure)))) {
        return (*(fl)).sctx;
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cctx)).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(cctx)).sesscount))) { break '__kf_loop_1; }
            isess = (((((((&raw mut (*(cctx)).session)) as *mut fastrpc_pool_ctx)).wrapping_offset((i) as isize))) as *mut fastrpc_pool_ctx);
            if (((((((((((((*(isess)).usecount) == ((0 as i32)))) || ((((*(isess)).smmucount) > ((((1 as i32)) as u32)))))) && ((((((*((((&raw mut (*(isess)).smmucb)) as *mut fastrpc_smmu)).wrapping_offset(((0 as i32)) as isize))).valid) as i32)) != 0))) && ((((((*(isess)).secure) as i32)) == (((secure) as i32)))))) && ((((((*(isess)).sharedcb) as i32)) == (((sharedcb) as i32)))))) && (((((((pd_type) == ((0 as i32)))) || ((((*(isess)).pd_type) == (((pd_type) as u32)))))) || ((((secure) as i32)) != 0)))) {
                session = isess;
                { let __lp = ((&raw mut (*(session)).usecount)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                break '__kf_loop_1;
            }
        }
    }
    spin_unlock_irqrestore((((&raw mut (*(cctx)).lock)) as *mut spinlock), flags);
    return session;
}

// source line 1125
unsafe extern "C" fn fastrpc_session_free(mut cctx: *mut fastrpc_channel_ctx, mut session: *mut fastrpc_pool_ctx) {
    let mut flags: u64 = 0 as u64;
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cctx)).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if (((*(session)).usecount) > ((0 as i32))) {
        { let __lp = ((&raw mut (*(session)).usecount)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    }
    spin_unlock_irqrestore((((&raw mut (*(cctx)).lock)) as *mut spinlock), flags);
}

// source line 1136
unsafe extern "C" fn fastrpc_pm_awake(mut fl: *mut fastrpc_user, mut is_secure_channel: u32) {
    let mut cctx: *mut fastrpc_channel_ctx = (*(fl)).cctx;
    let mut wake_source: *mut wakeup_source = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wakeup_source);
    if (is_secure_channel) != 0 {
        wake_source = (*(cctx)).wake_source_secure;
    } else {
        wake_source = (*(cctx)).wake_source;
    }
    if !(wake_source).is_null() {
        pm_wakeup_ws_event(wake_source, (*(fl)).ws_timeout, ((1 as i32)) != 0);
    }
}

// source line 1155
unsafe extern "C" fn fastrpc_pm_relax(mut fl: *mut fastrpc_user, mut is_secure_channel: u32) {
    let mut cctx: *mut fastrpc_channel_ctx = (*(fl)).cctx;
    let mut wake_source: *mut wakeup_source = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wakeup_source);
    if (!(((*(fl)).wake_enable) != 0)) {
        return;
    }
    mutex_lock((((&raw mut (*(cctx)).wake_mutex)) as *mut mutex));
    if (is_secure_channel) != 0 {
        wake_source = (*(cctx)).wake_source_secure;
    } else {
        wake_source = (*(cctx)).wake_source;
    }
    if !(wake_source).is_null() {
        __pm_relax(wake_source);
    }
    mutex_unlock((((&raw mut (*(cctx)).wake_mutex)) as *mut mutex));
}

// source line 1175
unsafe extern "C" fn get_buffer_attr(mut buf: *mut dma_buf, mut exclusive_access: *mut bool) -> i32 {
    let mut vmids_list: *const i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *const i32);
    let mut perms: *const i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *const i32);
    let mut err: i32 = (0 as i32);
    let mut vmids_list_len: i32 = (0 as i32);
    (*(exclusive_access)) = ((0 as i32)) != 0;
    err = mem_buf_dma_buf_get_vmperm(buf, (((&raw mut (vmids_list))) as *mut *const i32), (((&raw mut (perms))) as *mut *const i32), (((&raw mut (vmids_list_len))) as *mut i32));
    if (err) != 0 {
        return err;
    }
    if ((((vmids_list_len) == ((1 as i32)))) && ((((*(vmids_list).wrapping_offset(((0 as i32)) as isize))) == (mem_buf_current_vmid())))) {
        (*(exclusive_access)) = ((1 as i32)) != 0;
    }
    return err;
}

// source line 1196
unsafe extern "C" fn set_buffer_secure_type(mut map: *mut fastrpc_map) -> i32 {
    let mut err: i32 = (0 as i32);
    let mut exclusive_access: bool = ((0 as i32)) != 0;
    let mut dev: *mut device = (*((*((*(map)).fl)).cctx)).dev;
    err = get_buffer_attr((*(map)).buf, (((&raw mut (exclusive_access))) as *mut bool));
    if (err) != 0 {
        { {
}
_dev_err(((dev) as *const device), ((b"failed to obtain buffer attributes for fd %d ret %d\n\0".as_ptr()) as *const u8), (*(map)).fd, err);
 };
        return ((77 as i32)).wrapping_neg();
    }
    (*(map)).secure = (if (((exclusive_access) as i32)) != 0 { (0 as i32) } else { (1 as i32) });
    return err;
}

// source line 1226
unsafe extern "C" fn fastrpc_map_create(mut fl: *mut fastrpc_user, mut fd: i32, mut va: u64, mut buf: *mut dma_buf, mut len: u64, mut attr: u32, mut mflags: i32, mut ppmap: *mut *mut fastrpc_map, mut take_ref: bool) -> i32 {
    let mut sess: *mut fastrpc_pool_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_pool_ctx);
    let mut map: *mut fastrpc_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_map);
    let mut sgl: *mut scatterlist = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scatterlist);
    let mut err: i32 = 0 as i32;
    let mut sgl_index: i32 = 0 as i32;
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut smmucb: *mut fastrpc_smmu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_smmu);
    let mut secsctx: *mut fastrpc_pool_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_pool_ctx);
    let mut smmuidx: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut align_size: u64 = 0 as u64;
    let mut align_size__1: u64 = 0 as u64;
    let mut src_perms: u64 = 0 as u64;
    let mut dst_perms: [qcom_scm_vmperm; 2] = core::mem::zeroed::<[qcom_scm_vmperm; 2]>();
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                sess = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_pool_ctx);
                map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_map);
                sgl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scatterlist);
                err = (0 as i32);
                sgl_index = (0 as i32);
                dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
                smmucb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_smmu);
                secsctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_pool_ctx);
                smmuidx = (0 as u32);
                if (!((fastrpc_map_lookup(fl, fd, va, len, buf, mflags, ppmap, take_ref)) != 0)) {
                    return (0 as i32);
                }
                map = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((128u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((128u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut fastrpc_map);
                if (!(!(map).is_null())) {
                    return ((12 as i32)).wrapping_neg();
                }
                INIT_LIST_HEAD((((&raw mut (*(map)).node)) as *mut list_head));
                kref_init((((&raw mut (*(map)).refcount)) as *mut kref));
                (*(map)).fl = fl;
                (*(map)).fd = fd;
                (*(map)).flags = ((mflags) as u32);
                (*(map)).len = len;
                if ((mflags) == ((6 as i32))) {
                    if (!(!(buf).is_null())) {
                        err = ((14 as i32)).wrapping_neg();
                        __kforge_lbl = 5; continue '__kforge_sm;
                    }
                    (*(map)).buf = buf;
                    get_dma_buf((*(map)).buf);
                } else {
                    (*(map)).buf = dma_buf_get(fd);
                    if __kforge_is_err((((*(map)).buf) as *const core::ffi::c_void)) {
                        err = ((__kforge_ptr_err((((*(map)).buf) as *const core::ffi::c_void))) as i32);
                        __kforge_lbl = 5; continue '__kforge_sm;
                    }
                }
                err = set_buffer_secure_type(map);
                if (err) != 0 {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                if ((((*(map)).secure) != 0) && ((!((((((attr) & ((((16 as i32)) as u32)))) != 0) || (((mflags) == ((16 as i32))))))))) {
                    if (!(!((*(fl)).secsctx).is_null())) {
                        secsctx = fastrpc_session_alloc(fl, ((1 as i32)) != 0);
                        if (!(!(secsctx).is_null())) {
                            { {
}
_dev_err((((*((*(fl)).cctx)).dev) as *const device), ((b"No secure session available\n\0".as_ptr()) as *const u8));
 };
                            err = ((16 as i32)).wrapping_neg();
                            __kforge_lbl = 4; continue '__kforge_sm;
                        }
                        (*(fl)).secsctx = secsctx;
                    }
                    sess = (*(fl)).secsctx;
                } else {
                    sess = (*(fl)).sctx;
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: map_retry
            1 => {
                smmuidx = fastrpc_smmu_device_lookup(sess, len, smmuidx);
                if ((smmuidx) >= ((*(sess)).smmucount)) {
                    { {
}
_dev_err((((*((*(fl)).cctx)).dev) as *const device), ((b"%s: No valid smmu context bank found for len 0x%llx\n\0".as_ptr()) as *const u8), ((b"fastrpc_map_create\0".as_ptr()) as *const u8), len);
 };
                    err = ((63 as i32)).wrapping_neg();
                    __kforge_lbl = 4; continue '__kforge_sm;
                } else {
                    smmucb = (((((((&raw mut (*(sess)).smmucb)) as *mut fastrpc_smmu)).wrapping_offset((smmuidx) as isize))) as *mut fastrpc_smmu);
                }
                if (((((attr) & ((((16 as i32)) as u32)))) != 0) || (((mflags) == ((16 as i32))))) {
                    dev = (*((*(fl)).cctx)).dev;
                } else {
                    dev = (*(smmucb)).dev;
                    (*(map)).smmucb = smmucb;
                }
                mutex_lock((((&raw mut (*(smmucb)).map_mutex)) as *mut mutex));
                if (!(!((*(smmucb)).dev).is_null())) {
                    err = ((19 as i32)).wrapping_neg();
                    mutex_unlock((((&raw mut (*(smmucb)).map_mutex)) as *mut mutex));
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                (*(map)).attach = dma_buf_attach((*(map)).buf, dev);
                if __kforge_is_err((((*(map)).attach) as *const core::ffi::c_void)) {
                    { {
}
_dev_err(((dev) as *const device), ((b"Failed to attach dmabuf\n\0".as_ptr()) as *const u8));
 };
                    err = ((__kforge_ptr_err((((*(map)).attach) as *const core::ffi::c_void))) as i32);
                    mutex_unlock((((&raw mut (*(smmucb)).map_mutex)) as *mut mutex));
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                err = dma_buf_map_attachment_wrap(map);
                if ((((err) == (((12 as i32)).wrapping_neg()))) || (((err) == (((22 as i32)).wrapping_neg())))) {
                    mutex_unlock((((&raw mut (*(smmucb)).map_mutex)) as *mut mutex));
                    dma_buf_detach((*(map)).buf, (*(map)).attach);
                    { let __old = smmuidx; let __nv = (__old).wrapping_add(1); smmuidx = __nv; __old };
                    __kforge_lbl = 1; continue '__kforge_sm;
                } else {
                    if (err) != 0 {
                        mutex_unlock((((&raw mut (*(smmucb)).map_mutex)) as *mut mutex));
                        __kforge_lbl = 3; continue '__kforge_sm;
                    }
                }
                if (((attr) & ((((1 as i32)) as u32)))) != 0 {
                    (*(map)).phys = sg_phys((*((*(map)).table)).sgl);
                    {
                        { { let __v: i32 = (0 as i32); sgl_index = __v; __v }; { let __v: *mut scatterlist = (*((*(map)).table)).sgl; sgl = __v; __v } };
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = sgl_index; let __nv = (__old).wrapping_add(1); sgl_index = __nv; __old }; { let __v: *mut scatterlist = sg_next(sgl); sgl = __v; __v } }; }
                            if !(((((sgl_index) as u32)) < ((*((*(map)).table)).nents))) { break '__kf_loop_1; }
                            { let __lp = ((&raw mut (*(map)).size)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(sgl)).dma_length) as u64)); *__lp = __nv; __nv };
                        }
                    }
                    (*(map)).va = ((va) as *mut core::ffi::c_void);
                    { let __lp = ((&raw mut (*(smmucb)).allocatedbytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add({ let mut align_size: u64 = (0 as u64);
if (((*(map)).size) > ((((1073741824 as i32)) as u64))) {
    align_size = (((1073741824 as i32)) as u64);
} else {
    if (((*(map)).size) > ((((2097152 as i32)) as u64))) {
        align_size = (((2097152 as i32)) as u64);
    } else {
        align_size = (((4096 as i32)) as u64);
    }
}
(((((*(map)).size).wrapping_add(((align_size).wrapping_sub((((1 as i32)) as u64)))))) & ((!(((align_size).wrapping_sub((((1 as i32)) as u64))))))) }); *__lp = __nv; __nv };
                } else {
                    if (((((attr) & ((((16 as i32)) as u32)))) != 0) || (((mflags) == ((16 as i32))))) {
                        (*(map)).phys = (*((*((*(map)).table)).sgl)).dma_address;
                        (*(map)).size = (((*((*((*(map)).table)).sgl)).dma_length) as u64);
                        (*(map)).va = ((va) as *mut core::ffi::c_void);
                    } else {
                        (*(map)).phys = (*((*((*(map)).table)).sgl)).dma_address;
                        { let __lp = ((&raw mut (*(map)).phys)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((((*(smmucb)).sid) as u64)) << (((32 as i32)) as u32))); *__lp = __nv; __nv };
                        {
                            { { let __v: i32 = (0 as i32); sgl_index = __v; __v }; { let __v: *mut scatterlist = (*((*(map)).table)).sgl; sgl = __v; __v } };
                            let mut __kf_first_2: bool = true;
                            '__kf_loop_2: loop {
                                if __kf_first_2 { __kf_first_2 = false; } else { { { let __old = sgl_index; let __nv = (__old).wrapping_add(1); sgl_index = __nv; __old }; { let __v: *mut scatterlist = sg_next(sgl); sgl = __v; __v } }; }
                                if !(((((sgl_index) as u32)) < ((*((*(map)).table)).nents))) { break '__kf_loop_2; }
                                { let __lp = ((&raw mut (*(map)).size)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(sgl)).dma_length) as u64)); *__lp = __nv; __nv };
                            }
                        }
                        (*(map)).va = ((va) as *mut core::ffi::c_void);
                        { let __lp = ((&raw mut (*(smmucb)).allocatedbytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add({ let mut align_size__1: u64 = (0 as u64);
if (((*(map)).size) > ((((1073741824 as i32)) as u64))) {
    align_size__1 = (((1073741824 as i32)) as u64);
} else {
    if (((*(map)).size) > ((((2097152 as i32)) as u64))) {
        align_size__1 = (((2097152 as i32)) as u64);
    } else {
        align_size__1 = (((4096 as i32)) as u64);
    }
}
(((((*(map)).size).wrapping_add(((align_size__1).wrapping_sub((((1 as i32)) as u64)))))) & ((!(((align_size__1).wrapping_sub((((1 as i32)) as u64))))))) }); *__lp = __nv; __nv };
                    }
                }
                trace_fastrpc_dma_map((*((*((*(map)).fl)).cctx)).domain_id, (*(map)).fd, (*(map)).phys, (*(map)).size, (*(map)).len, (((*((*(map)).attach)).dma_map_attrs) as u32), (((*(map)).flags) as i32));
                mutex_unlock((((&raw mut (*(smmucb)).map_mutex)) as *mut mutex));
                if (((attr) & ((((1 as i32)) as u32)))) != 0 {
                    src_perms = (8 as u64);
                    dst_perms = { let mut __init: [qcom_scm_vmperm; 2] = core::mem::zeroed();
__init };
                    ((*((((&raw mut (dst_perms))) as *mut qcom_scm_vmperm)).wrapping_offset(((0 as i32)) as isize))).vmid = (3 as i32);
                    ((*((((&raw mut (dst_perms))) as *mut qcom_scm_vmperm)).wrapping_offset(((0 as i32)) as isize))).perm = (6 as i32);
                    ((*((((&raw mut (dst_perms))) as *mut qcom_scm_vmperm)).wrapping_offset(((1 as i32)) as isize))).vmid = ((*((((&raw mut (*((*(fl)).cctx)).vmperms)) as *mut qcom_scm_vmperm)).wrapping_offset(((0 as i32)) as isize))).vmid;
                    ((*((((&raw mut (dst_perms))) as *mut qcom_scm_vmperm)).wrapping_offset(((1 as i32)) as isize))).perm = (7 as i32);
                    err = qcom_scm_assign_mem((*(map)).phys, (*(map)).size, (((&raw mut (src_perms))) as *mut u64), (((((&raw mut (dst_perms))) as *mut qcom_scm_vmperm)) as *const qcom_scm_vmperm), (((2 as i32)) as u32));
                    if (err) != 0 {
                        { {
}
_dev_err((((*(smmucb)).dev) as *const device), ((b"Failed to assign memory with phys 0x%llx size 0x%llx err %d\0".as_ptr()) as *const u8), (*(map)).phys, (*(map)).size, err);
 };
                        __kforge_lbl = 2; continue '__kforge_sm;
                    }
                }
                (*(map)).attr = attr;
                spin_lock((((&raw mut (*(fl)).lock)) as *mut spinlock));
                list_add_tail((((&raw mut (*(map)).node)) as *mut list_head), (((&raw mut (*(fl)).maps)) as *mut list_head));
                spin_unlock((((&raw mut (*(fl)).lock)) as *mut spinlock));
                (*(ppmap)) = map;
                return (0 as i32);
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: assign_err
            2 => {
                dma_buf_unmap_attachment_wrap(map);
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: map_err
            3 => {
                dma_buf_detach((*(map)).buf, (*(map)).attach);
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: attach_err
            4 => {
                dma_buf_put((*(map)).buf);
                __kforge_lbl = 5;
                continue '__kforge_sm;
            }
            // label: get_err
            5 => {
                kfree(((map) as *const core::ffi::c_void));
                return err;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 1433
unsafe extern "C" fn fastrpc_get_meta_size(mut ctx: *mut fastrpc_invoke_ctx) -> i32 {
    let mut size: i32 = (0 as i32);
    size = (((((((((((((40 as u64)).wrapping_mul((((*(ctx)).nscalars) as u64)))).wrapping_add((128 as u64)))).wrapping_add((256 as u64)))).wrapping_add((4u64)))).wrapping_add((96 as u64)))) as i32);
    return size;
}

// source line 1447
unsafe extern "C" fn fastrpc_get_payload_size(mut ctx: *mut fastrpc_invoke_ctx, mut metalen: i32) -> u64 {
    let mut size: u64 = (0 as u64);
    let mut len: u64 = 0 as u64;
    let mut oix: i32 = 0 as i32;
    size = ((((((metalen).wrapping_add((127 as i32)))) & ((!((127 as i32)))))) as u64);
    {
        oix = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = oix; let __nv = (__old).wrapping_add(1); oix = __nv; __old }; }
            if !(((oix) < ((*(ctx)).nbufs))) { break '__kf_loop_1; }
            let mut i: i32 = ((*((*(ctx)).olaps).wrapping_offset((oix) as isize))).raix;
            if ((((((*((*(ctx)).args).wrapping_offset((i) as isize))).fd) == ((0 as i32)))) || (((((*((*(ctx)).args).wrapping_offset((i) as isize))).fd) == (((1 as i32)).wrapping_neg())))) {
                if ((((*((*(ctx)).olaps).wrapping_offset((oix) as isize))).offset) == ((0 as u64))) {
                    if ((size) > ((18446744073709551488 as u64))) {
                        return (0 as u64);
                    }
                    size = ((((size).wrapping_add((127 as u64)))) & ((!((127 as u64)))));
                }
                len = ((((*((*(ctx)).olaps).wrapping_offset((oix) as isize))).mend).wrapping_sub(((*((*(ctx)).olaps).wrapping_offset((oix) as isize))).mstart));
                if ((size) > ((((!((0 as u64)))).wrapping_sub(len)))) {
                    return (0 as u64);
                }
                { let __old = size; let __nv = __old.wrapping_add(len); size = __nv; __nv };
            }
        }
    }
    return size;
}

// source line 1476
unsafe extern "C" fn fastrpc_create_maps(mut ctx: *mut fastrpc_invoke_ctx) -> i32 {
    let mut dev: *mut device = ((*((((&raw mut (*((*((*(ctx)).fl)).sctx)).smmucb)) as *mut fastrpc_smmu)).wrapping_offset(((0 as i32)) as isize))).dev;
    let mut cctx: *mut fastrpc_channel_ctx = (*((*(ctx)).fl)).cctx;
    let mut i: i32 = 0 as i32;
    let mut err: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((i) < ((*(ctx)).nscalars))) { break '__kf_loop_1; }
            let mut take_ref: bool = ((1 as i32)) != 0;
            let mut mflags: i32 = (0 as i32);
            if ((((((((((*((*(ctx)).args).wrapping_offset((i) as isize))).fd) == ((0 as i32)))) || (((((*((*(ctx)).args).wrapping_offset((i) as isize))).fd) == (((1 as i32)).wrapping_neg()))))) || (((((i) >= ((*(ctx)).nbufs))) && (((*((((&raw mut (*(cctx)).dsp_attributes)) as *mut u32)).wrapping_offset(((129 as i32)) as isize))) != 0))))) || (((((*((*(ctx)).args).wrapping_offset((i) as isize))).length) == ((0 as u64))))) {
                continue '__kf_loop_1;
            }
            if ((i) >= ((*(ctx)).nbufs)) {
                take_ref = ((0 as i32)) != 0;
                mflags = (131072 as i32);
            }
            mutex_lock((((&raw mut (*((*(ctx)).fl)).map_mutex)) as *mut mutex));
            err = fastrpc_map_create((*(ctx)).fl, ((*((*(ctx)).args).wrapping_offset((i) as isize))).fd, ((*((*(ctx)).args).wrapping_offset((i) as isize))).ptr, (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf), ((*((*(ctx)).args).wrapping_offset((i) as isize))).length, ((*((*(ctx)).args).wrapping_offset((i) as isize))).attr, mflags, (((((*(ctx)).maps).wrapping_offset((i) as isize))) as *mut *mut fastrpc_map), take_ref);
            mutex_unlock((((&raw mut (*((*(ctx)).fl)).map_mutex)) as *mut mutex));
            if (err) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"Error Creating map %d\n\0".as_ptr()) as *const u8), err);
 };
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    return (0 as i32);
}

// source line 1509
unsafe extern "C" fn fastrpc_invoke_buf_start(mut pra: *mut fastrpc_remote_arg, mut len: i32) -> *mut fastrpc_invoke_buf {
    return ((((((pra).wrapping_offset((len) as isize))) as *mut fastrpc_remote_arg)) as *mut fastrpc_invoke_buf);
}

// source line 1514
unsafe extern "C" fn fastrpc_phy_page_start(mut buf: *mut fastrpc_invoke_buf, mut len: i32) -> *mut fastrpc_phy_page {
    return ((((((buf).wrapping_offset((len) as isize))) as *mut fastrpc_invoke_buf)) as *mut fastrpc_phy_page);
}

// source line 1528
unsafe extern "C" fn fastrpc_get_buffer_offset(mut ctx: *mut fastrpc_invoke_ctx, mut index: i32, mut offset: *mut u64) -> i32 {
    let mut addr: u64 = 0 as u64;
    let mut vm_start: u64 = 0 as u64;
    let mut vm_end: u64 = 0 as u64;
    let mut vma: *mut vm_area_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vm_area_struct);
    let mut vma_file: *mut file = (core::ptr::null_mut::<core::ffi::c_void>() as *mut file);
    let mut err: i32 = 0 as i32;
    '__lbl_bail: {
        addr = ((((*((*(ctx)).args).wrapping_offset((index) as isize))).ptr) & ((!((4095 as u64)))));
        vm_start = (0 as u64);
        vm_end = (0 as u64);
        vma_file = (core::ptr::null_mut::<core::ffi::c_void>() as *mut file);
        err = (0 as i32);
        if (!(((((*((*((*(ctx)).maps).wrapping_offset((index) as isize)))).attr) & ((((256 as i32)) as u32)))) != 0)) {
            mmap_read_lock((*(get_current())).mm);
            vma = find_vma((*(get_current())).mm, ((*((*(ctx)).args).wrapping_offset((index) as isize))).ptr);
            if !(vma).is_null() {
                vm_start = (*(vma)).vm_start;
                vm_end = (*(vma)).vm_end;
                vma_file = (*(vma)).vm_file;
            }
            mmap_read_unlock((*(get_current())).mm);
            if (((((*((*((*((*(ctx)).maps).wrapping_offset((index) as isize)))).buf)).file) != (vma_file))) || (((((((addr) < (vm_start))) || (((((addr).wrapping_add(((*((*(ctx)).args).wrapping_offset((index) as isize))).length))) > (vm_end))))) || (((((((addr).wrapping_sub(vm_start))).wrapping_add(((*((*(ctx)).args).wrapping_offset((index) as isize))).length))) > ((*((*((*(ctx)).maps).wrapping_offset((index) as isize)))).size)))))) {
                err = ((14 as i32)).wrapping_neg();
                break '__lbl_bail;
            }
            (*(offset)) = ((addr).wrapping_sub(vm_start));
        }
        return (0 as i32);
    } // label: bail
    { {
}
_dev_err((((*((*((*(ctx)).fl)).cctx)).dev) as *const device), ((b"Invalid buffer fd %d addr 0x%llx len 0x%llx vm start 0x%llx vm end 0x%llx IPA 0x%llx size 0x%llx, err %d\n\0".as_ptr()) as *const u8), (*((*((*(ctx)).maps).wrapping_offset((index) as isize)))).fd, ((*((*(ctx)).args).wrapping_offset((index) as isize))).ptr, ((*((*(ctx)).args).wrapping_offset((index) as isize))).length, vm_start, vm_end, (*((*((*(ctx)).maps).wrapping_offset((index) as isize)))).phys, (*((*((*(ctx)).maps).wrapping_offset((index) as isize)))).size, err);
 };
    return err;
    0 as i32
}

// source line 1574
unsafe extern "C" fn fastrpc_get_args(mut kernel: u32, mut ctx: *mut fastrpc_invoke_ctx) -> i32 {
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut rpra: *mut fastrpc_remote_arg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_remote_arg);
    let mut list: *mut fastrpc_invoke_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_invoke_buf);
    let mut pages: *mut fastrpc_phy_page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_phy_page);
    let mut inbufs: i32 = 0 as i32;
    let mut outbufs: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut oix: i32 = 0 as i32;
    let mut err: i32 = 0 as i32;
    let mut len: u64 = 0 as u64;
    let mut rlen: u64 = 0 as u64;
    let mut pkt_size: u64 = 0 as u64;
    let mut outbufslen: u64 = 0 as u64;
    let mut pg_start: u64 = 0 as u64;
    let mut pg_end: u64 = 0 as u64;
    let mut perf_counter: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut args: u64 = 0 as u64;
    let mut metalen: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut startT: timespec64 = core::mem::zeroed::<timespec64>();
    let mut counter: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut mlen: u64 = 0 as u64;
    let mut offset: u64 = 0 as u64;
    let mut startT__1: timespec64 = core::mem::zeroed::<timespec64>();
    let mut counter__2: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut startT__3: timespec64 = core::mem::zeroed::<timespec64>();
    let mut counter__4: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut j: i32 = 0 as i32;
    let mut dst: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut src: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut startT__5: timespec64 = core::mem::zeroed::<timespec64>();
    let mut counter__6: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    '__lbl_bail: {
        dev = ((*((((&raw mut (*((*((*(ctx)).fl)).sctx)).smmucb)) as *mut fastrpc_smmu)).wrapping_offset(((0 as i32)) as isize))).dev;
        err = (0 as i32);
        perf_counter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
        if ((*((*(ctx)).fl)).profile) != 0 {
            perf_counter = ((((*(ctx)).perf) as *mut u64)).wrapping_offset(((0 as i32)) as isize);
        }
        inbufs = (((((((*(ctx)).sc) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as i32);
        outbufs = (((((((*(ctx)).sc) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as i32);
        metalen = fastrpc_get_meta_size(ctx);
        pkt_size = fastrpc_get_payload_size(ctx, metalen);
        outbufslen = (((16u64)).wrapping_mul(((outbufs) as u64)));
        (*(ctx)).outbufs = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(outbufslen, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(outbufslen, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut fastrpc_remote_arg);
        if (!(!((*(ctx)).outbufs).is_null())) {
            err = ((12 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        if (!((pkt_size) != 0)) {
            { {
}
_dev_err(((dev) as *const device), ((b"invalid payload size for handle 0x%x, sc 0x%x\n\0".as_ptr()) as *const u8), (*(ctx)).handle, (*(ctx)).sc);
 };
            return ((14 as i32)).wrapping_neg();
        }
        {
            startT = { let mut __init: timespec64 = core::mem::zeroed();
__init.tv_sec = (0 as i64);
__init };
            counter = (if ((perf_counter) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u64))) { (perf_counter).wrapping_offset(((2 as i32)) as isize) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64) });
            if ((((*((*(ctx)).fl)).profile) != 0) && (!(counter).is_null())) {
                ktime_get_real_ts64((((&raw mut (startT))) as *mut timespec64));
            }
            err = fastrpc_create_maps(ctx);
            if (err) != 0 {
                return err;
            }
            (0 as i32);
            if ((((*((*(ctx)).fl)).profile) != 0) && (!(counter).is_null())) {
                { let __lp = (counter) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((getnstimediff((((&raw mut (startT))) as *mut timespec64))) as u64)); *__lp = __nv; __nv };
            }
        }
        (*(ctx)).msg_sz = ((metalen) as u64);
        err = fastrpc_smmu_buf_alloc((*(ctx)).fl, pkt_size, (0 as u32), (((&raw mut (*(ctx)).buf)) as *mut *mut fastrpc_buf));
        if (err) != 0 {
            return err;
        }
        memset((*((*(ctx)).buf)).virt, (0 as i32), pkt_size);
        rpra = (((*((*(ctx)).buf)).virt) as *mut fastrpc_remote_arg);
        list = fastrpc_invoke_buf_start(rpra, (*(ctx)).nscalars);
        pages = fastrpc_phy_page_start(list, (*(ctx)).nscalars);
        args = (((((*((*(ctx)).buf)).virt) as u64)).wrapping_add(((metalen) as u64)));
        rlen = ((pkt_size).wrapping_sub(((metalen) as u64)));
        (*(ctx)).rpra = rpra;
        {
            oix = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = oix; let __nv = (__old).wrapping_add(1); oix = __nv; __nv }; }
                if !(((oix) < ((*(ctx)).nbufs))) { break '__kf_loop_1; }
                offset = (0 as u64);
                i = ((*((*(ctx)).olaps).wrapping_offset((oix) as isize))).raix;
                len = ((*((*(ctx)).args).wrapping_offset((i) as isize))).length;
                (((*(rpra).wrapping_offset((i) as isize))).buf).pv = (0 as u64);
                (((*(rpra).wrapping_offset((i) as isize))).buf).len = len;
                ((*(list).wrapping_offset((i) as isize))).num = (((if (len) != 0 { (1 as i32) } else { (0 as i32) })) as u32);
                ((*(list).wrapping_offset((i) as isize))).pgidx = ((i) as u32);
                if (!((len) != 0)) {
                    continue '__kf_loop_1;
                }
                if !((*((*(ctx)).maps).wrapping_offset((i) as isize))).is_null() {
                    {
                        startT__1 = { let mut __init: timespec64 = core::mem::zeroed();
__init.tv_sec = (0 as i64);
__init };
                        counter__2 = (if ((perf_counter) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u64))) { (perf_counter).wrapping_offset(((2 as i32)) as isize) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64) });
                        if ((((*((*(ctx)).fl)).profile) != 0) && (!(counter__2).is_null())) {
                            ktime_get_real_ts64((((&raw mut (startT__1))) as *mut timespec64));
                        }
                        (((*(rpra).wrapping_offset((i) as isize))).buf).pv = ((*((*(ctx)).args).wrapping_offset((i) as isize))).ptr;
                        ((*(pages).wrapping_offset((i) as isize))).addr = (*((*((*(ctx)).maps).wrapping_offset((i) as isize)))).phys;
                        if ((len) > ((*((*((*(ctx)).maps).wrapping_offset((i) as isize)))).size)) {
                            err = ((14 as i32)).wrapping_neg();
                            { {
}
_dev_err(((dev) as *const device), ((b"Invalid buffer addr 0x%llx len 0x%llx IPA 0x%llx size 0x%llx fd %d\n\0".as_ptr()) as *const u8), ((*((*(ctx)).args).wrapping_offset((i) as isize))).ptr, len, (*((*((*(ctx)).maps).wrapping_offset((i) as isize)))).phys, (*((*((*(ctx)).maps).wrapping_offset((i) as isize)))).size, (*((*((*(ctx)).maps).wrapping_offset((i) as isize)))).fd);
 };
                            break '__lbl_bail;
                        }
                        err = fastrpc_get_buffer_offset(ctx, i, (((&raw mut (offset))) as *mut u64));
                        if (err) != 0 {
                            break '__lbl_bail;
                        }
                        { let __lp = ((&raw mut ((*(pages).wrapping_offset((i) as isize))).addr)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(offset); *__lp = __nv; __nv };
                        pg_start = ((((((*((*(ctx)).args).wrapping_offset((i) as isize))).ptr) & ((!((4095 as u64)))))) >> (((12 as i32)) as u32));
                        pg_end = ((((((((((*((*(ctx)).args).wrapping_offset((i) as isize))).ptr).wrapping_add(len))).wrapping_sub((((1 as i32)) as u64)))) & ((!((4095 as u64)))))) >> (((12 as i32)) as u32));
                        ((*(pages).wrapping_offset((i) as isize))).size = ((((((pg_end).wrapping_sub(pg_start))).wrapping_add((((1 as i32)) as u64)))).wrapping_mul((4096 as u64)));
                        (0 as i32);
                        if ((((*((*(ctx)).fl)).profile) != 0) && (!(counter__2).is_null())) {
                            { let __lp = (counter__2) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((getnstimediff((((&raw mut (startT__1))) as *mut timespec64))) as u64)); *__lp = __nv; __nv };
                        }
                    }
                    if ((((((*(pages).wrapping_offset((i) as isize))).addr) > ((((!((0 as u64)))).wrapping_sub(((*(pages).wrapping_offset((i) as isize))).size))))) || (((((((*(pages).wrapping_offset((i) as isize))).addr).wrapping_add(((*(pages).wrapping_offset((i) as isize))).size))) > ((((*((*((*(ctx)).maps).wrapping_offset((i) as isize)))).phys).wrapping_add((*((*((*(ctx)).maps).wrapping_offset((i) as isize)))).size)))))) {
                        err = ((14 as i32)).wrapping_neg();
                        { {
}
_dev_err(((dev) as *const device), ((b"Invalid buffer addr 0x%llx len 0x%llx IPA 0x%llx size 0x%llx fd %d\n\0".as_ptr()) as *const u8), ((*((*(ctx)).args).wrapping_offset((i) as isize))).ptr, len, (*((*((*(ctx)).maps).wrapping_offset((i) as isize)))).phys, (*((*((*(ctx)).maps).wrapping_offset((i) as isize)))).size, (*((*((*(ctx)).maps).wrapping_offset((i) as isize)))).fd);
 };
                        break '__lbl_bail;
                    }
                } else {
                    {
                        startT__3 = { let mut __init: timespec64 = core::mem::zeroed();
__init.tv_sec = (0 as i64);
__init };
                        counter__4 = (if ((perf_counter) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u64))) { (perf_counter).wrapping_offset(((3 as i32)) as isize) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64) });
                        if ((((*((*(ctx)).fl)).profile) != 0) && (!(counter__4).is_null())) {
                            ktime_get_real_ts64((((&raw mut (startT__3))) as *mut timespec64));
                        }
                        if ((((*((*(ctx)).olaps).wrapping_offset((oix) as isize))).offset) == ((0 as u64))) {
                            { let __old = rlen; let __nv = __old.wrapping_sub(((((((args).wrapping_add((127 as u64)))) & ((!((127 as u64)))))).wrapping_sub(args))); rlen = __nv; __nv };
                            args = ((((args).wrapping_add((127 as u64)))) & ((!((127 as u64)))));
                        }
                        mlen = ((((*((*(ctx)).olaps).wrapping_offset((oix) as isize))).mend).wrapping_sub(((*((*(ctx)).olaps).wrapping_offset((oix) as isize))).mstart));
                        if ((mlen) > ((((524288 as i32)) as u64))) {
                            {  };
                        }
                        if ((rlen) < (mlen)) {
                            err = ((14 as i32)).wrapping_neg();
                            break '__lbl_bail;
                        }
                        if ((i) >= (inbufs)) {
                            j = ((i).wrapping_sub(inbufs));
                            (((*((*(ctx)).outbufs).wrapping_offset((j) as isize))).buf).pv = ((args).wrapping_sub(((*((*(ctx)).olaps).wrapping_offset((oix) as isize))).offset));
                            (((*((*(ctx)).outbufs).wrapping_offset((j) as isize))).buf).len = len;
                        }
                        (((*(rpra).wrapping_offset((i) as isize))).buf).pv = ((args).wrapping_sub(((*((*(ctx)).olaps).wrapping_offset((oix) as isize))).offset));
                        ((*(pages).wrapping_offset((i) as isize))).addr = (((((*((*(ctx)).buf)).phys).wrapping_sub(((*((*(ctx)).olaps).wrapping_offset((oix) as isize))).offset))).wrapping_add(((pkt_size).wrapping_sub(rlen))));
                        ((*(pages).wrapping_offset((i) as isize))).addr = ((((*(pages).wrapping_offset((i) as isize))).addr) & ((!((4095 as u64)))));
                        pg_start = (((((((*(rpra).wrapping_offset((i) as isize))).buf).pv) & ((!((4095 as u64)))))) >> (((12 as i32)) as u32));
                        pg_end = (((((((((((*(rpra).wrapping_offset((i) as isize))).buf).pv).wrapping_add(len))).wrapping_sub((((1 as i32)) as u64)))) & ((!((4095 as u64)))))) >> (((12 as i32)) as u32));
                        ((*(pages).wrapping_offset((i) as isize))).size = ((((((pg_end).wrapping_sub(pg_start))).wrapping_add((((1 as i32)) as u64)))).wrapping_mul((4096 as u64)));
                        args = ((args).wrapping_add(mlen));
                        { let __old = rlen; let __nv = __old.wrapping_sub(mlen); rlen = __nv; __nv };
                        (0 as i32);
                        if ((((*((*(ctx)).fl)).profile) != 0) && (!(counter__4).is_null())) {
                            { let __lp = (counter__4) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((getnstimediff((((&raw mut (startT__3))) as *mut timespec64))) as u64)); *__lp = __nv; __nv };
                        }
                    }
                }
                if ((((i) < (inbufs))) && ((!(!((*((*(ctx)).maps).wrapping_offset((i) as isize))).is_null())))) {
                    dst = (((((*(rpra).wrapping_offset((i) as isize))).buf).pv) as *mut core::ffi::c_void);
                    src = ((((*((*(ctx)).args).wrapping_offset((i) as isize))).ptr) as *mut core::ffi::c_void);
                    {
                        startT__5 = { let mut __init: timespec64 = core::mem::zeroed();
__init.tv_sec = (0 as i64);
__init };
                        counter__6 = (if ((perf_counter) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u64))) { (perf_counter).wrapping_offset(((3 as i32)) as isize) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64) });
                        if ((((*((*(ctx)).fl)).profile) != 0) && (!(counter__6).is_null())) {
                            ktime_get_real_ts64((((&raw mut (startT__5))) as *mut timespec64));
                        }
                        if (!((kernel) != 0)) {
                            if (copy_from_user(dst, ((src) as *const core::ffi::c_void), len)) != 0 {
                                { {
}
_dev_err(((dev) as *const device), ((b"invalid buffer length 0x%llx\n\0".as_ptr()) as *const u8), len);
 };
                                err = ((14 as i32)).wrapping_neg();
                                break '__lbl_bail;
                            }
                        } else {
                            memcpy(dst, ((src) as *const core::ffi::c_void), len);
                        }
                        (0 as i32);
                        if ((((*((*(ctx)).fl)).profile) != 0) && (!(counter__6).is_null())) {
                            { let __lp = (counter__6) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((getnstimediff((((&raw mut (startT__5))) as *mut timespec64))) as u64)); *__lp = __nv; __nv };
                        }
                    }
                }
            }
        }
        {
            i = (*(ctx)).nbufs;
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
                if !(((i) < ((*(ctx)).nscalars))) { break '__kf_loop_2; }
                ((*(list).wrapping_offset((i) as isize))).num = (((if (((*((*(ctx)).args).wrapping_offset((i) as isize))).length) != 0 { (1 as i32) } else { (0 as i32) })) as u32);
                ((*(list).wrapping_offset((i) as isize))).pgidx = ((i) as u32);
                if !((*((*(ctx)).maps).wrapping_offset((i) as isize))).is_null() {
                    mutex_lock((((&raw mut (*((*(ctx)).fl)).map_mutex)) as *mut mutex));
                    if (!((fastrpc_map_lookup((*(ctx)).fl, ((*((*(ctx)).args).wrapping_offset((i) as isize))).fd, (0 as u64), (0 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf), (0 as i32), (((((*(ctx)).maps).wrapping_offset((i) as isize))) as *mut *mut fastrpc_map), ((0 as i32)) != 0)) != 0)) {
                        ((*(pages).wrapping_offset((i) as isize))).addr = (*((*((*(ctx)).maps).wrapping_offset((i) as isize)))).phys;
                        ((*(pages).wrapping_offset((i) as isize))).size = (*((*((*(ctx)).maps).wrapping_offset((i) as isize)))).size;
                    }
                    mutex_unlock((((&raw mut (*((*(ctx)).fl)).map_mutex)) as *mut mutex));
                }
                (((*(rpra).wrapping_offset((i) as isize))).dma).fd = ((*((*(ctx)).args).wrapping_offset((i) as isize))).fd;
                (((*(rpra).wrapping_offset((i) as isize))).dma).len = ((((*((*(ctx)).args).wrapping_offset((i) as isize))).length) as u32);
                (((*(rpra).wrapping_offset((i) as isize))).dma).offset = ((((*((*(ctx)).args).wrapping_offset((i) as isize))).ptr) as u32);
            }
        }
    } // label: bail
    if (err) != 0 {
        { {
}
_dev_err(((dev) as *const device), ((b"Error: get invoke args failed:%d\n\0".as_ptr()) as *const u8), err);
 };
    }
    return err;
    0 as i32
}

// source line 1766
unsafe extern "C" fn fastrpc_put_args(mut ctx: *mut fastrpc_invoke_ctx, mut kernel: u32) -> i32 {
    let mut rpra: *mut fastrpc_remote_arg = (*(ctx)).rpra;
    let mut fl: *mut fastrpc_user = (*(ctx)).fl;
    let mut mmap: *mut fastrpc_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_map);
    let mut list: *mut fastrpc_invoke_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_invoke_buf);
    let mut pages: *mut fastrpc_phy_page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_phy_page);
    let mut fdlist: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut perf_dsp_list: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut crclist: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut poll: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut i: i32 = 0 as i32;
    let mut inbufs: i32 = 0 as i32;
    let mut outbufs: i32 = 0 as i32;
    let mut handles: i32 = 0 as i32;
    let mut perferr: i32 = 0 as i32;
    inbufs = (((((((*(ctx)).sc) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as i32);
    outbufs = (((((((*(ctx)).sc) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as i32);
    handles = (((((((((*(ctx)).sc) >> (((4 as i32)) as u32))) & ((((15 as i32)) as u32)))).wrapping_add((((*(ctx)).sc) & ((((15 as i32)) as u32)))))) as i32);
    list = fastrpc_invoke_buf_start(rpra, (*(ctx)).nscalars);
    pages = fastrpc_phy_page_start(list, (*(ctx)).nscalars);
    fdlist = (((((pages).wrapping_offset((inbufs) as isize)).wrapping_offset((outbufs) as isize)).wrapping_offset((handles) as isize)) as *mut u64);
    crclist = (((fdlist).wrapping_offset(((16 as i32)) as isize)) as *mut u32);
    poll = (crclist).wrapping_offset(((64 as i32)) as isize);
    perf_dsp_list = (((poll).wrapping_offset(((1 as i32)) as isize)) as *mut u64);
    {
        i = inbufs;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((i) < ((*(ctx)).nbufs))) { break '__kf_loop_1; }
            if (!(!((*((*(ctx)).maps).wrapping_offset((i) as isize))).is_null())) {
                let mut j: i32 = ((i).wrapping_sub(inbufs));
                let mut src: *mut core::ffi::c_void = (((((*((*(ctx)).outbufs).wrapping_offset((j) as isize))).buf).pv) as *mut core::ffi::c_void);
                let mut dst: *mut core::ffi::c_void = ((((*((*(ctx)).args).wrapping_offset((i) as isize))).ptr) as *mut core::ffi::c_void);
                let mut len: u64 = (((*((*(ctx)).outbufs).wrapping_offset((j) as isize))).buf).len;
                if (!((kernel) != 0)) {
                    if (copy_to_user(dst, ((src) as *const core::ffi::c_void), len)) != 0 {
                        return ((14 as i32)).wrapping_neg();
                    }
                } else {
                    memcpy(dst, ((src) as *const core::ffi::c_void), len);
                }
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((16 as i32)))) { break '__kf_loop_2; }
            if (!(((*(fdlist).wrapping_offset((i) as isize))) != 0)) {
                break '__kf_loop_2;
            }
            mutex_lock((((&raw mut (*(fl)).map_mutex)) as *mut mutex));
            if (!((fastrpc_map_lookup(fl, (((*(fdlist).wrapping_offset((i) as isize))) as i32), (0 as u64), (0 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf), (0 as i32), (((&raw mut (mmap))) as *mut *mut fastrpc_map), ((0 as i32)) != 0)) != 0)) {
                if (((*(mmap)).flags) == ((((131072 as i32)) as u32))) {
                    (*(mmap)).flags = (0 as u32);
                    fastrpc_map_put(mmap);
                }
            }
            mutex_unlock((((&raw mut (*(fl)).map_mutex)) as *mut mutex));
        }
    }
    if ((((!((*(ctx)).crc).is_null()) && (!(crclist).is_null()))) && (!(rpra).is_null())) {
        if (copy_to_user((((*(ctx)).crc) as *mut core::ffi::c_void), ((crclist) as *const core::ffi::c_void), (256 as u64))) != 0 {
            return ((14 as i32)).wrapping_neg();
        }
    }
    if ((!((*(ctx)).perf_dsp).is_null()) && (!(perf_dsp_list).is_null())) {
        if (((0 as i32)) != ({ let __v: i32 = ((copy_to_user((((*(ctx)).perf_dsp) as *mut core::ffi::c_void), ((perf_dsp_list) as *const core::ffi::c_void), (96 as u64))) as i32); perferr = __v; __v })) {
            { {
}
_printk(((b"\x013failed to copy perf data %d\n\0".as_ptr()) as *const u8), perferr) };
        }
    }
    return (0 as i32);
}

// source line 1829
unsafe extern "C" fn get_timestamp_in_ns() -> i64 {
    let mut ns: i64 = (0 as i64);
    let mut ts: timespec64 = core::mem::zeroed::<timespec64>();
    ktime_get_boottime_ts64((((&raw mut (ts))) as *mut timespec64));
    ns = timespec64_to_ns((((((&raw mut (ts))) as *mut timespec64)) as *const timespec64));
    return ns;
}

// source line 1839
unsafe extern "C" fn fastrpc_update_txmsg_buf(mut chan: *mut fastrpc_channel_ctx, mut msg: *mut fastrpc_msg, mut rpmsg_send_err: i32, mut ns: i64) {
    let mut flags: u64 = (0 as u64);
    let mut tx_index: u32 = (0 as u32);
    let mut tx_msg: *mut fastrpc_tx_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_tx_msg);
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut ((*(chan)).gmsg_log).tx_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    tx_index = ((*(chan)).gmsg_log).tx_index;
    tx_msg = (((((((&raw mut ((*(chan)).gmsg_log).tx_msgs)) as *mut fastrpc_tx_msg)).wrapping_offset((tx_index) as isize))) as *mut fastrpc_tx_msg);
    memcpy((((((&raw mut (*(tx_msg)).msg)) as *mut fastrpc_msg)) as *mut core::ffi::c_void), ((msg) as *const core::ffi::c_void), (40u64));
    (*(tx_msg)).rpmsg_send_err = rpmsg_send_err;
    (*(tx_msg)).ns = ns;
    { let __old = tx_index; let __nv = (__old).wrapping_add(1); tx_index = __nv; __old };
    ((*(chan)).gmsg_log).tx_index = (if ((tx_index) > ((((127 as i32)) as u32))) { (0 as u32) } else { tx_index });
    spin_unlock_irqrestore((((&raw mut ((*(chan)).gmsg_log).tx_lock)) as *mut spinlock), flags);
}

// source line 1862
unsafe extern "C" fn fastrpc_update_rxmsg_buf(mut chan: *mut fastrpc_channel_ctx, mut ctx: u64, mut retval: i32, mut rsp_flags: u32, mut early_wake_time: u32, mut ver: u32, mut ns: i64) {
    let mut flags: u64 = (0 as u64);
    let mut rx_index: u32 = (0 as u32);
    let mut rx_msg: *mut fastrpc_rx_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_rx_msg);
    let mut rsp: *mut fastrpc_invoke_rspv2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_invoke_rspv2);
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut ((*(chan)).gmsg_log).rx_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    rx_index = ((*(chan)).gmsg_log).rx_index;
    rx_msg = (((((((&raw mut ((*(chan)).gmsg_log).rx_msgs)) as *mut fastrpc_rx_msg)).wrapping_offset((rx_index) as isize))) as *mut fastrpc_rx_msg);
    rsp = (((&raw mut (*(rx_msg)).rsp)) as *mut fastrpc_invoke_rspv2);
    (*(rsp)).ctx = ctx;
    (*(rsp)).retval = retval;
    (*(rsp)).flags = rsp_flags;
    (*(rsp)).early_wake_time = early_wake_time;
    (*(rsp)).version = ver;
    (*(rx_msg)).ns = ns;
    { let __old = rx_index; let __nv = (__old).wrapping_add(1); rx_index = __nv; __old };
    ((*(chan)).gmsg_log).rx_index = (if ((rx_index) > ((((127 as i32)) as u32))) { (0 as u32) } else { rx_index });
    spin_unlock_irqrestore((((&raw mut ((*(chan)).gmsg_log).rx_lock)) as *mut spinlock), flags);
}

// source line 1895
#[inline(always)]
unsafe extern "C" fn fastrpc_getpd_msgidx(mut pd_type: u32) -> i32 {
    if ((pd_type) == ((((1 as i32)) as u32))) {
        return (0 as i32);
    } else {
        if ((pd_type) == ((((3 as i32)) as u32))) {
            return (2 as i32);
        } else {
            return (1 as i32);
        }
    }
    0 as i32
}

// source line 1904
unsafe extern "C" fn fastrpc_invoke_send(mut sctx: *mut fastrpc_pool_ctx, mut ctx: *mut fastrpc_invoke_ctx, mut kernel: u32, mut handle: u32) -> i32 {
    let mut cctx: *mut fastrpc_channel_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_channel_ctx);
    let mut fl: *mut fastrpc_user = (*(ctx)).fl;
    let mut msg: *mut fastrpc_msg = (((&raw mut (*(ctx)).msg)) as *mut fastrpc_msg);
    let mut ret: i32 = 0 as i32;
    cctx = (*(fl)).cctx;
    (*(msg)).pid = (*(fl)).tgid_frpc;
    (*(msg)).tid = (*(get_current())).pid;
    if ((kernel) == ((((1 as i32)) as u32))) {
        (*(msg)).pid = (0 as i32);
    }
    (*(msg)).ctx = (((*(ctx)).ctxid) | (((((fastrpc_getpd_msgidx((*(fl)).pd_type)) & ((15 as i32)))) as u64)));
    (*(msg)).handle = handle;
    (*(msg)).sc = (*(ctx)).sc;
    (*(msg)).addr = (if !((*(ctx)).buf).is_null() { (*((*(ctx)).buf)).phys } else { (0 as u64) });
    (*(msg)).size = { let mut __y: u64 = (4096 as u64);
(({ let __a: u64 = (((*(ctx)).msg_sz).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) };
    ret = fastrpc_transport_send(cctx, ((msg) as *mut core::ffi::c_void), (((40u64)) as u32));
    trace_fastrpc_transport_send((*(cctx)).domain_id, ((ctx) as u64), (*(msg)).ctx, (*(msg)).handle, (*(msg)).sc, (*(msg)).addr, (*(msg)).size);
    fastrpc_update_txmsg_buf(cctx, msg, ret, get_timestamp_in_ns());
    return ret;
}

// source line 1941
unsafe extern "C" fn poll_for_remote_response(mut ctx: *mut fastrpc_invoke_ctx, mut timeout: u32) -> i32 {
    let mut err: i32 = ((5 as i32)).wrapping_neg();
    let mut ii: i32 = (0 as i32);
    let mut jj: i32 = (0 as i32);
    let mut sc: u32 = (*(ctx)).sc;
    let mut list: *mut fastrpc_invoke_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_invoke_buf);
    let mut pages: *mut fastrpc_phy_page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_phy_page);
    let mut fdlist: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut crclist: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut poll: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut inbufs: u32 = 0 as u32;
    let mut outbufs: u32 = 0 as u32;
    let mut handles: u32 = 0 as u32;
    inbufs = ((((sc) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)));
    outbufs = ((((sc) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)));
    handles = ((((((sc) >> (((4 as i32)) as u32))) & ((((15 as i32)) as u32)))).wrapping_add(((sc) & ((((15 as i32)) as u32)))));
    list = fastrpc_invoke_buf_start((*(ctx)).rpra, (*(ctx)).nscalars);
    pages = fastrpc_phy_page_start(list, (*(ctx)).nscalars);
    fdlist = (((((pages).wrapping_offset((inbufs) as isize)).wrapping_offset((outbufs) as isize)).wrapping_offset((handles) as isize)) as *mut u64);
    crclist = (((fdlist).wrapping_offset(((16 as i32)) as isize)) as *mut u32);
    poll = (crclist).wrapping_offset(((64 as i32)) as isize);
    {
        { { let __v: i32 = (0 as i32); ii = __v; __v }; { let __v: i32 = (0 as i32); jj = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = ii; let __nv = (__old).wrapping_add(1); ii = __nv; __old }; { let __old = jj; let __nv = (__old).wrapping_add(1); jj = __nv; __old } }; }
            if !(((((ii) as u32)) < (timeout))) { break '__kf_loop_1; }
            if (((*(poll))) == ((2881277406 as u32))) {
                err = (0 as i32);
                break '__kf_loop_1;
            } else {
                if (((*(poll))) == ((((912559 as i32)) as u32))) {
                    err = (0 as i32);
                    (*(ctx)).is_work_done = ((1 as i32)) != 0;
                    (*(ctx)).retval = (0 as i32);
                    fastrpc_update_rxmsg_buf((*((*(ctx)).fl)).cctx, ((*(ctx)).msg).ctx, (0 as i32), (((5 as i32)) as u32), (0 as u32), (((2 as i32)) as u32), get_timestamp_in_ns());
                    break '__kf_loop_1;
                }
            }
            if ((jj) == ((500 as i32))) {
                {
                    {
                    }
                    core::arch::asm!("dsb ld", options(nostack));
                }
                jj = (0 as i32);
            }
            udelay((((1 as i32)) as u64));
        }
    }
    return err;
}

// source line 1985
#[inline(always)]
unsafe extern "C" fn fastrpc_wait_for_response(mut ctx: *mut fastrpc_invoke_ctx, mut kernel: u32) -> i32 {
    let mut interrupted: i32 = (0 as i32);
    if (kernel) != 0 {
        wait_for_completion((((&raw mut (*(ctx)).work)) as *mut completion));
    } else {
        interrupted = wait_for_completion_interruptible((((&raw mut (*(ctx)).work)) as *mut completion));
    }
    return interrupted;
}

// source line 1998
unsafe extern "C" fn fastrpc_wait_for_completion(mut ctx: *mut fastrpc_invoke_ctx, mut ptr_interrupted: *mut i32, mut kernel: u32) {
    let mut err: i32 = (0 as i32);
    let mut jj: i32 = (0 as i32);
    let mut wait_resp: bool = ((0 as i32)) != 0;
    let mut wTimeout: u32 = (((500 as i32)) as u32);
    let mut wakeTime: u32 = (*(ctx)).early_wake_time;
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            match (((*(ctx)).rsp_flags) as i128) {
                2 => '__kf_sw_2: {
                    {
                        __preempt_count_add((1 as i32));
                        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
                    }
                    jj = (0 as i32);
                    wait_resp = ((0 as i32)) != 0;
                    {
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = jj; let __nv = (__old).wrapping_add(1); jj = __nv; __old }; }
                            if !(((((wakeTime) < (wTimeout))) && (((((jj) as u32)) < (wTimeout))))) { break '__kf_loop_3; }
                            wait_resp = try_wait_for_completion((((&raw mut (*(ctx)).work)) as *mut completion));
                            if wait_resp {
                                break '__kf_loop_3;
                            }
                            udelay((((1 as i32)) as u64));
                        }
                    }
                    {
                        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
                        if core::hint::unlikely(__preempt_count_dec_and_test()) {
                            preempt_schedule();
                        }
                    }
                    if (!(wait_resp)) {
                        (*(ptr_interrupted)) = fastrpc_wait_for_response(ctx, kernel);
                        if ((((*(ptr_interrupted))) != 0) || (((((*(ctx)).is_work_done) as i32)) != 0)) {
                            return;
                        }
                    }
                    break '__kf_sw_2;
                },
                1 => '__kf_sw_2: {
                    trace_fastrpc_msg(((b"early_response: poll_begin\0".as_ptr()) as *const u8));
                    err = poll_for_remote_response(ctx, (((4000 as i32)) as u32));
                    if (!((err) != 0)) {
                        (*(ctx)).is_work_done = ((1 as i32)) != 0;
                        return;
                    }
                    trace_fastrpc_msg(((b"early_response: poll_timeout\0".as_ptr()) as *const u8));
                    if (!((*(ctx)).is_work_done)) {
                        (*(ptr_interrupted)) = fastrpc_wait_for_response(ctx, kernel);
                        if ((((*(ptr_interrupted))) != 0) || (((((*(ctx)).is_work_done) as i32)) != 0)) {
                            return;
                        }
                    }
                    break '__kf_sw_2;
                },
                3 | 0 => '__kf_sw_2: {
                    (*(ptr_interrupted)) = fastrpc_wait_for_response(ctx, kernel);
                    if ((((*(ptr_interrupted))) != 0) || (((((*(ctx)).is_work_done) as i32)) != 0)) {
                        return;
                    }
                    break '__kf_sw_2;
                },
                5 => '__kf_sw_2: {
                    trace_fastrpc_msg(((b"poll_mode: begin\0".as_ptr()) as *const u8));
                    err = poll_for_remote_response(ctx, (*((*(ctx)).fl)).poll_timeout);
                    if (err) != 0 {
                        trace_fastrpc_msg(((b"poll_mode: timeout\0".as_ptr()) as *const u8));
                        (*(ctx)).rsp_flags = (0 as u32);
                    } else {
                        (*(ptr_interrupted)) = (0 as i32);
                    }
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    (*(ptr_interrupted)) = ((53 as i32)).wrapping_neg();
                    { {
}
_printk(((b"\x013unsupported response type:0x%x\n\0".as_ptr()) as *const u8), (*(ctx)).rsp_flags) };
                    break '__kf_sw_2;
                },
            }
        }
        if !((!((*(ctx)).is_work_done))) { break '__kf_loop_1; }
    }
}

// source line 2071
unsafe extern "C" fn fastrpc_update_invoke_count(mut handle: u32, mut perf_counter: *mut u64, mut invoket: *mut timespec64) {
    let mut invcount: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut count: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    invcount = (if ((perf_counter) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u64))) { (perf_counter).wrapping_offset(((8 as i32)) as isize) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64) });
    if !(invcount).is_null() {
        { let __lp = (invcount) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((getnstimediff(invoket)) as u64)); *__lp = __nv; __nv };
    }
    count = (if ((perf_counter) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u64))) { (perf_counter).wrapping_offset(((0 as i32)) as isize) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64) });
    if !(count).is_null() {
        { let __lp = (count) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
    }
}

// source line 2085
unsafe extern "C" fn fastrpc_internal_invoke(mut fl: *mut fastrpc_user, mut kernel: u32, mut invoke: *mut fastrpc_enhanced_invoke) -> i32 {
    let mut ctx: *mut fastrpc_invoke_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_invoke_ctx);
    let mut inv: *mut fastrpc_invoke = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_invoke);
    let mut handle: u32 = 0 as u32;
    let mut sc: u32 = 0 as u32;
    let mut err: i32 = 0 as i32;
    let mut perferr: i32 = 0 as i32;
    let mut interrupted: i32 = 0 as i32;
    let mut perf_counter: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut invoket: timespec64 = core::mem::zeroed::<timespec64>();
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut startT: timespec64 = core::mem::zeroed::<timespec64>();
    let mut counter: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut startT__1: timespec64 = core::mem::zeroed::<timespec64>();
    let mut counter__2: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut startT__3: timespec64 = core::mem::zeroed::<timespec64>();
    let mut counter__4: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    '__lbl_bail: {
        '__lbl_wait: {
            ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_invoke_ctx);
            inv = (((&raw mut (*(invoke)).inv)) as *mut fastrpc_invoke);
            err = (0 as i32);
            perferr = (0 as i32);
            interrupted = (0 as i32);
            perf_counter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
            invoket = { let mut __init: timespec64 = core::mem::zeroed();
__init.tv_sec = (0 as i64);
__init };
            dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
            if (atomic_read((((((&raw mut (*((*(fl)).cctx)).teardown)) as *mut atomic_t)) as *const atomic_t))) != 0 {
                return ((32 as i32)).wrapping_neg();
            }
            if ((*(fl)).profile) != 0 {
                ktime_get_real_ts64((((&raw mut (invoket))) as *mut timespec64));
            }
            if (!(!((*(fl)).sctx).is_null())) {
                return ((22 as i32)).wrapping_neg();
            }
            dev = ((*((((&raw mut (*((*(fl)).sctx)).smmucb)) as *mut fastrpc_smmu)).wrapping_offset(((0 as i32)) as isize))).dev;
            if (((!(!((*((*(fl)).cctx)).dev).is_null()))) || ((!(!(dev).is_null())))) {
                return ((32 as i32)).wrapping_neg();
            }
            handle = (*(inv)).handle;
            sc = (*(inv)).sc;
            if ((((handle) == ((((1 as i32)) as u32)))) && ((!((kernel) != 0)))) {
                {
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"fastrpc_internal_invoke\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_warn(((dev) as *const device), ((b"user app trying to send a kernel RPC message (%d)\n\0".as_ptr()) as *const u8), handle);
 };
                    }
                }
                return ((1 as i32)).wrapping_neg();
            }
            if ((((!((*(fl)).spd).is_null()) && ((((*((*(fl)).spd)).pdrcount) != ((*((*(fl)).spd)).prevpdrcount))))) && ((((*(fl)).pd_type) == ((((3 as i32)) as u32))))) {
                err = ((32 as i32)).wrapping_neg();
                return err;
            }
            if (!((kernel) != 0)) {
                ctx = fastrpc_context_restore_interrupted(fl, inv);
                if __kforge_is_err(((ctx) as *const core::ffi::c_void)) {
                    return ((__kforge_ptr_err(((ctx) as *const core::ffi::c_void))) as i32);
                }
                if !(ctx).is_null() {
                    trace_fastrpc_context_restore((*((*(ctx)).cctx)).domain_id, ((ctx) as u64), ((*(ctx)).msg).ctx, ((*(ctx)).msg).handle, ((*(ctx)).msg).sc);
                    break '__lbl_wait;
                }
            }
            trace_fastrpc_msg(((b"context_alloc: begin\0".as_ptr()) as *const u8));
            ctx = fastrpc_context_alloc(fl, kernel, sc, invoke);
            trace_fastrpc_msg(((b"context_alloc: end\0".as_ptr()) as *const u8));
            if __kforge_is_err(((ctx) as *const core::ffi::c_void)) {
                return ((__kforge_ptr_err(((ctx) as *const core::ffi::c_void))) as i32);
            }
            if ((*(fl)).profile) != 0 {
                perf_counter = ((((*(ctx)).perf) as *mut u64)).wrapping_offset(((0 as i32)) as isize);
            }
            {
                startT = { let mut __init: timespec64 = core::mem::zeroed();
__init.tv_sec = (0 as i64);
__init };
                counter = (if ((perf_counter) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u64))) { (perf_counter).wrapping_offset(((5 as i32)) as isize) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64) });
                if ((((*(fl)).profile) != 0) && (!(counter).is_null())) {
                    ktime_get_real_ts64((((&raw mut (startT))) as *mut timespec64));
                }
                err = fastrpc_get_args(kernel, ctx);
                if (err) != 0 {
                    break '__lbl_bail;
                }
                (0 as i32);
                if ((((*(fl)).profile) != 0) && (!(counter).is_null())) {
                    { let __lp = (counter) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((getnstimediff((((&raw mut (startT))) as *mut timespec64))) as u64)); *__lp = __nv; __nv };
                }
            }
            trace_fastrpc_msg(((b"get_args: end\0".as_ptr()) as *const u8));
            {
                {
                }
                core::arch::asm!("dmb oshst", options(nostack));
            }
            {
                startT__1 = { let mut __init: timespec64 = core::mem::zeroed();
__init.tv_sec = (0 as i64);
__init };
                counter__2 = (if ((perf_counter) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u64))) { (perf_counter).wrapping_offset(((4 as i32)) as isize) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64) });
                if ((((*(fl)).profile) != 0) && (!(counter__2).is_null())) {
                    ktime_get_real_ts64((((&raw mut (startT__1))) as *mut timespec64));
                }
                err = fastrpc_invoke_send((*(fl)).sctx, ctx, kernel, handle);
                if (err) != 0 {
                    break '__lbl_bail;
                }
                (0 as i32);
                if ((((*(fl)).profile) != 0) && (!(counter__2).is_null())) {
                    { let __lp = (counter__2) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((getnstimediff((((&raw mut (startT__1))) as *mut timespec64))) as u64)); *__lp = __nv; __nv };
                }
            }
            trace_fastrpc_msg(((b"invoke_send: end\0".as_ptr()) as *const u8));
        } // label: wait
        if ((((((((((*(fl)).poll_mode) as i32)) != 0) && (((handle) > ((((20 as i32)) as u32)))))) && ((((*((*(fl)).cctx)).domain_id) == ((3 as i32)))))) && ((((((*(fl)).pd_type) == ((((7 as i32)) as u32)))) || ((((*(fl)).pd_type) == ((((9 as i32)) as u32))))))) {
            (*(ctx)).rsp_flags = (((5 as i32)) as u32);
        }
        fastrpc_wait_for_completion(ctx, (((&raw mut (interrupted))) as *mut i32), kernel);
        if ((interrupted) != ((0 as i32))) {
            trace_fastrpc_msg(((b"wait_for_completion: interrupted\0".as_ptr()) as *const u8));
            err = interrupted;
            break '__lbl_bail;
        }
        trace_fastrpc_msg(((b"wait_for_completion: end\0".as_ptr()) as *const u8));
        if (!((*(ctx)).is_work_done)) {
            err = ((110 as i32)).wrapping_neg();
            { {
}
_dev_err(((dev) as *const device), ((b"Error: Invalid workdone state for handle 0x%x, sc 0x%x\n\0".as_ptr()) as *const u8), handle, sc);
 };
            break '__lbl_bail;
        }
        {
            {
            }
            core::arch::asm!("dmb oshld", options(nostack));
        }
        {
            startT__3 = { let mut __init: timespec64 = core::mem::zeroed();
__init.tv_sec = (0 as i64);
__init };
            counter__4 = (if ((perf_counter) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u64))) { (perf_counter).wrapping_offset(((6 as i32)) as isize) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64) });
            if ((((*(fl)).profile) != 0) && (!(counter__4).is_null())) {
                ktime_get_real_ts64((((&raw mut (startT__3))) as *mut timespec64));
            }
            err = fastrpc_put_args(ctx, kernel);
            if (err) != 0 {
                break '__lbl_bail;
            }
            (0 as i32);
            if ((((*(fl)).profile) != 0) && (!(counter__4).is_null())) {
                { let __lp = (counter__4) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((getnstimediff((((&raw mut (startT__3))) as *mut timespec64))) as u64)); *__lp = __nv; __nv };
            }
        }
        trace_fastrpc_msg(((b"put_args: end\0".as_ptr()) as *const u8));
        err = (*(ctx)).retval;
        if (err) != 0 {
            break '__lbl_bail;
        }
    } // label: bail
    if ((!(ctx).is_null()) && (((interrupted) == (((512 as i32)).wrapping_neg())))) {
        fastrpc_context_save_interrupted(ctx);
    } else {
        if !(ctx).is_null() {
            if ((((*(fl)).profile) != 0) && ((!((interrupted) != 0)))) {
                fastrpc_update_invoke_count(handle, perf_counter, (((&raw mut (invoket))) as *mut timespec64));
            }
            if ((((((*(fl)).profile) != 0) && (!((*(ctx)).perf).is_null()))) && (((handle) > ((((20 as i32)) as u32))))) {
                trace_fastrpc_perf_counters(handle, (*(ctx)).sc, (*((*(ctx)).perf)).count, (*((*(ctx)).perf)).flush, (*((*(ctx)).perf)).map, (*((*(ctx)).perf)).copy, (*((*(ctx)).perf)).link, (*((*(ctx)).perf)).getargs, (*((*(ctx)).perf)).putargs, (*((*(ctx)).perf)).invargs, (*((*(ctx)).perf)).invoke, (*((*(ctx)).perf)).tid);
                if ((((((*(fl)).profile) != 0) && (!((*(ctx)).perf).is_null()))) && (!((*(ctx)).perf_kernel).is_null())) {
                    if (((0 as i32)) != ({ let __v: i32 = ((copy_to_user((((*(ctx)).perf_kernel) as *mut core::ffi::c_void), (((*(ctx)).perf) as *const core::ffi::c_void), (80 as u64))) as i32); perferr = __v; __v })) {
                        { {
}
_printk(((b"\x014failed to copy perf data err 0x%x\n\0".as_ptr()) as *const u8), perferr) };
                    }
                }
            }
            spin_lock((((&raw mut (*(fl)).lock)) as *mut spinlock));
            list_del((((&raw mut (*(ctx)).node)) as *mut list_head));
            spin_unlock((((&raw mut (*(fl)).lock)) as *mut spinlock));
            fastrpc_context_put(ctx);
            trace_fastrpc_msg(((b"context_free: end\0".as_ptr()) as *const u8));
        }
    }
    if (err) != 0 {
        {  };
    }
    return err;
    0 as i32
}

// source line 2226
unsafe extern "C" fn fastrpc_mem_map_to_dsp(mut fl: *mut fastrpc_user, mut fd: i32, mut offset: i32, mut flags: u32, mut va: u64, mut phys: u64, mut size: u64, mut raddr: *mut u64) -> i32 {
    let mut args: [fastrpc_invoke_args; 4] = { let mut __init: [fastrpc_invoke_args; 4] = core::mem::zeroed();
{ let mut __ri_1: usize = 0; while __ri_1 <= 3 {
__init[__ri_1].ptr = (0 as u64);
__ri_1 += 1; } }
__init };
    let mut ioctl: fastrpc_enhanced_invoke = core::mem::zeroed::<fastrpc_enhanced_invoke>();
    let mut req_msg: fastrpc_mem_map_req_msg = { let mut __init: fastrpc_mem_map_req_msg = core::mem::zeroed();
__init.pgid = (0 as i32);
__init };
    let mut rsp_msg: fastrpc_mmap_rsp_msg = { let mut __init: fastrpc_mmap_rsp_msg = core::mem::zeroed();
__init.vaddr = (0 as u64);
__init };
    let mut pages: fastrpc_phy_page = { let mut __init: fastrpc_phy_page = core::mem::zeroed();
__init.addr = (0 as u64);
__init };
    let mut dev: *mut device = ((*((((&raw mut (*((*(fl)).sctx)).smmucb)) as *mut fastrpc_smmu)).wrapping_offset(((0 as i32)) as isize))).dev;
    let mut err: i32 = (0 as i32);
    if (!(!(fl).is_null())) {
        err = ((9 as i32)).wrapping_neg();
        return err;
    }
    (req_msg).pgid = (*(fl)).tgid_frpc;
    (req_msg).fd = fd;
    (req_msg).offset = offset;
    (req_msg).vaddrin = va;
    (req_msg).flags = flags;
    (req_msg).num = (((16u64)) as i32);
    (req_msg).data_len = (0 as i32);
    ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((0 as i32)) as isize))).ptr = (((((&raw mut (req_msg))) as *mut fastrpc_mem_map_req_msg)) as u64);
    ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((0 as i32)) as isize))).length = (32u64);
    (pages).addr = phys;
    (pages).size = size;
    ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((1 as i32)) as isize))).ptr = (((((&raw mut (pages))) as *mut fastrpc_phy_page)) as u64);
    ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((1 as i32)) as isize))).length = (16u64);
    ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((2 as i32)) as isize))).ptr = (((((&raw mut (pages))) as *mut fastrpc_phy_page)) as u64);
    ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((2 as i32)) as isize))).length = (0 as u64);
    ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((3 as i32)) as isize))).ptr = (((((&raw mut (rsp_msg))) as *mut fastrpc_mmap_rsp_msg)) as u64);
    ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((3 as i32)) as isize))).length = (8u64);
    ((ioctl).inv).handle = (((1 as i32)) as u32);
    ((ioctl).inv).sc = (((167969024 as i32)) as u32);
    ((ioctl).inv).args = (((((&raw mut (args))) as *mut fastrpc_invoke_args)) as u64);
    err = fastrpc_internal_invoke(fl, (((1 as i32)) as u32), (((&raw mut (ioctl))) as *mut fastrpc_enhanced_invoke));
    if (err) != 0 {
        { {
}
_dev_err(((dev) as *const device), ((b"mem mmap error, fd %d, vaddr %llx, size %zx, err 0x%x\n\0".as_ptr()) as *const u8), fd, va, size, err);
 };
        return err;
    }
    (*(raddr)) = (rsp_msg).vaddr;
    return (0 as i32);
}

// source line 2280
unsafe extern "C" fn fastrpc_create_persistent_headers(mut fl: *mut fastrpc_user) -> i32 {
    let mut err: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut virtb: u64 = 0 as u64;
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut hdr_bufs: *mut fastrpc_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_buf);
    let mut buf: *mut fastrpc_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_buf);
    let mut pers_hdr_buf: *mut fastrpc_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_buf);
    let mut num_pers_hdrs: u32 = 0 as u32;
    let mut hdr_buf_alloc_len: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err_dsp_map: {
        err = (0 as i32);
        i = (0 as i32);
        virtb = (0 as u64);
        dev = ((*((((&raw mut (*((*(fl)).sctx)).smmucb)) as *mut fastrpc_smmu)).wrapping_offset(((0 as i32)) as isize))).dev;
        pers_hdr_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_buf);
        num_pers_hdrs = (0 as u32);
        hdr_buf_alloc_len = (0 as u64);
        num_pers_hdrs = (((8 as i32)) as u32);
        hdr_buf_alloc_len = ((((num_pers_hdrs) as u64)).wrapping_mul((4096 as u64)));
        err = fastrpc_smmu_buf_alloc(fl, hdr_buf_alloc_len, (0 as u32), (((&raw mut (pers_hdr_buf))) as *mut *mut fastrpc_buf));
        if (err) != 0 {
            return err;
        }
        virtb = (((*(pers_hdr_buf)).virt) as u64);
        err = fastrpc_mem_map_to_dsp(fl, ((1 as i32)).wrapping_neg(), (0 as i32), (((16384 as i32)) as u32), (0 as u64), (*(pers_hdr_buf)).phys, (*(pers_hdr_buf)).size, (((&raw mut (*(pers_hdr_buf)).raddr)) as *mut u64));
        if (err) != 0 {
            break '__lbl_err_dsp_map;
        }
        hdr_bufs = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(((num_pers_hdrs) as u64), (168u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(((num_pers_hdrs) as u64), (168u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut fastrpc_buf);
        if (!(!(hdr_bufs).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        spin_lock((((&raw mut (*(fl)).lock)) as *mut spinlock));
        (*(fl)).pers_hdr_buf = pers_hdr_buf;
        (*(fl)).num_pers_hdrs = num_pers_hdrs;
        (*(fl)).hdr_bufs = hdr_bufs;
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (num_pers_hdrs))) { break '__kf_loop_1; }
                buf = (((((*(fl)).hdr_bufs).wrapping_offset((i) as isize))) as *mut fastrpc_buf);
                (*(buf)).fl = fl;
                (*(buf)).virt = ((((virtb).wrapping_add(((((i) as u64)).wrapping_mul((4096 as u64)))))) as *mut core::ffi::c_void);
                (*(buf)).phys = (((*(pers_hdr_buf)).phys).wrapping_add(((((i) as u64)).wrapping_mul((4096 as u64)))));
                (*(buf)).size = (4096 as u64);
                (*(buf)).r#type = (*(pers_hdr_buf)).r#type;
                (*(buf)).in_use = ((0 as i32)) != 0;
            }
        }
        spin_unlock((((&raw mut (*(fl)).lock)) as *mut spinlock));
        return (0 as i32);
    } // label: err_dsp_map
    { {
}
_dev_err(((dev) as *const device), ((b"Warning: failed to map len %zu, flags %d, num headers %u with err %d\n\0".as_ptr()) as *const u8), hdr_buf_alloc_len, (16384 as i32), num_pers_hdrs, err);
 };
    fastrpc_buf_free(pers_hdr_buf, ((0 as i32)) != 0);
    return err;
    0 as i32
}

// source line 2338
unsafe extern "C" fn is_session_rejected(mut fl: *mut fastrpc_user, mut unsigned_pd_request: bool) -> bool {
    '__lbl_reject_session: {
        if (((!((*(fl)).is_secure_dev))) && (((((*((*(fl)).cctx)).secure) as i32)) != 0)) {
            if (((!((*((*(fl)).cctx)).unsigned_support))) || ((!(unsigned_pd_request)))) {
                break '__lbl_reject_session;
            }
        }
        if ((((((*(fl)).untrusted_process) as i32)) != 0) && ((!(unsigned_pd_request)))) {
            break '__lbl_reject_session;
        }
        return ((0 as i32)) != 0;
    } // label: reject_session
    { {
}
_dev_err((((*((*(fl)).cctx)).dev) as *const device), ((b"Error: Untrusted application trying to offload to signed PD\0".as_ptr()) as *const u8));
 };
    return ((1 as i32)) != 0;
    false
}

// source line 2360
unsafe extern "C" fn fastrpc_get_process_gids(mut gidlist: *mut gid_list) -> i32 {
    let mut group_info: *mut group_info = (*((*(get_current())).cred)).group_info;
    let mut i: i32 = 0 as i32;
    let mut num_gids: i32 = 0 as i32;
    let mut gids: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    if (!(!(group_info).is_null())) {
        return ((14 as i32)).wrapping_neg();
    }
    num_gids = (((*(group_info)).ngroups).wrapping_add((1 as i32)));
    gids = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(((num_gids) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(((num_gids) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u32);
    if (!(!(gids).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(gids).wrapping_offset(((0 as i32)) as isize)) = __kgid_val({ (*((*(get_current())).cred)).gid });
    {
        i = (1 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_gids))) { break '__kf_loop_1; }
            (*(gids).wrapping_offset((i) as isize)) = __kgid_val((*((((&raw mut (*(group_info)).gid)) as *mut kgid_t)).wrapping_offset((((i).wrapping_sub((1 as i32)))) as isize)));
        }
    }
    sort(((gids) as *mut core::ffi::c_void), ((num_gids) as u64), (4u64), Some(uint_cmp_func), (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, i32)>::None));
    (*(gidlist)).gids = gids;
    (*(gidlist)).gidcount = ((num_gids) as u32);
    return (0 as i32);
}

// source line 2388
unsafe extern "C" fn fastrpc_check_privileged_process(mut fl: *mut fastrpc_user, mut init: *mut fastrpc_init_create) {
    let mut gidlist: gid_list = { let mut __init: gid_list = core::mem::zeroed();
__init.gids = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init };
    let mut gid: u32 = 0 as u32;
    { let __lp = ((&raw mut (*(init)).attrs)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((64 as i32)))) as u32))); *__lp = __nv; __nv };
    if (fastrpc_get_process_gids((((&raw mut (gidlist))) as *mut gid_list))) != 0 {
        { {
}
_dev_info((((*((*(fl)).cctx)).dev) as *const device), ((b"%s failed to get gidlist\n\0".as_ptr()) as *const u8), ((b"fastrpc_check_privileged_process\0".as_ptr()) as *const u8));
 };
        return;
    }
    gid = sorted_lists_intersection((gidlist).gids, (gidlist).gidcount, ((*((*(fl)).cctx)).gidlist).gids, ((*((*(fl)).cctx)).gidlist).gidcount);
    if (gid) != 0 {
        { {
}
_dev_info((((*((*(fl)).cctx)).dev) as *const device), ((b"%s: %s (PID %d, GID %u) is a privileged process\n\0".as_ptr()) as *const u8), ((b"fastrpc_check_privileged_process\0".as_ptr()) as *const u8), (((&raw mut (*(get_current())).comm)) as *mut u8), (*(fl)).tgid, gid);
 };
        { let __lp = ((&raw mut (*(init)).attrs)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((64 as i32)) as u32))); *__lp = __nv; __nv };
    }
    kfree((((gidlist).gids) as *const core::ffi::c_void));
}

// source line 2417
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fastrpc_mmap_remove_ssr(mut cctx: *mut fastrpc_channel_ctx) -> i32 {
    let mut buf: *mut fastrpc_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_buf);
    let mut b: *mut fastrpc_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_buf);
    let mut r#match: *mut fastrpc_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_buf);
    let mut flags: u64 = 0 as u64;
    let mut err: i32 = (0 as i32);
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            r#match = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_buf);
            {
                {
                    (1 as i32);
                    flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cctx)).lock)) as *mut spinlock)));
                }
                {
                }
                {
                }
            }
            {
                { { let __v: *mut fastrpc_buf = { {
}
((((((((*((((&raw mut (*(cctx)).gmaps)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_buf) }; buf = __v; __v }; { let __v: *mut fastrpc_buf = { {
}
(((((((((*(buf)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_buf) }; b = __v; __v } };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut fastrpc_buf = b; buf = __v; __v }; { let __v: *mut fastrpc_buf = { {
}
(((((((((*(b)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_buf) }; b = __v; __v } }; }
                    if !((!((list_is_head((((((&raw mut (*(buf)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(cctx)).gmaps)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                    r#match = buf;
                    list_del((((&raw mut (*(buf)).node)) as *mut list_head));
                    break '__kf_loop_2;
                }
            }
            spin_unlock_irqrestore((((&raw mut (*(cctx)).lock)) as *mut spinlock), flags);
            if (!(!(r#match).is_null())) {
                return (0 as i32);
            }
            if ((*(cctx)).vmcount) != 0 {
                let mut src_perms: u64 = (0 as u64);
                let mut dst_perms: qcom_scm_vmperm = core::mem::zeroed::<qcom_scm_vmperm>();
                let mut i: u32 = 0 as u32;
                {
                    i = (0 as u32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((((*(cctx)).vmcount) as u32)))) { break '__kf_loop_3; }
                        { let __old = src_perms; let __nv = (__old | ((((1 as u64)) << ((((*((((&raw mut (*(cctx)).vmperms)) as *mut qcom_scm_vmperm)).wrapping_offset((i) as isize))).vmid) as u32)))); src_perms = __nv; __nv };
                    }
                }
                (dst_perms).vmid = (3 as i32);
                (dst_perms).perm = (7 as i32);
                err = qcom_scm_assign_mem((*(r#match)).phys, (*(r#match)).size, (((&raw mut (src_perms))) as *mut u64), (((((&raw mut (dst_perms))) as *mut qcom_scm_vmperm)) as *const qcom_scm_vmperm), (((1 as i32)) as u32));
                if (err) != 0 {
                    { {
}
_dev_err((((*(cctx)).dev) as *const device), ((b"%s: Failed to assign memory with phys 0x%llx size 0x%llx err %d\0".as_ptr()) as *const u8), ((b"fastrpc_mmap_remove_ssr\0".as_ptr()) as *const u8), (*(r#match)).phys, (*(r#match)).size, err);
 };
                    {
                        {
                            (1 as i32);
                            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cctx)).lock)) as *mut spinlock)));
                        }
                        {
                        }
                        {
                        }
                    }
                    list_add_tail((((&raw mut (*(r#match)).node)) as *mut list_head), (((&raw mut (*(cctx)).gmaps)) as *mut list_head));
                    spin_unlock_irqrestore((((&raw mut (*(cctx)).lock)) as *mut spinlock), flags);
                    return err;
                }
            }
            __fastrpc_buf_free(r#match);
        }
        if !(!(r#match).is_null()) { break '__kf_loop_1; }
    }
    return (0 as i32);
}

// source line 2467
unsafe extern "C" fn fastrpc_get_static_pd_session(mut fl: *mut fastrpc_user, mut session: *mut u32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut err: i32 = (0 as i32);
    if (!(!(fl).is_null())) {
        return ((9 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            if (!(!(((*((((&raw mut (*((*(fl)).cctx)).spd)) as *mut fastrpc_static_pd)).wrapping_offset((i) as isize))).servloc_name).is_null())) {
                continue '__kf_loop_1;
            }
            if (!((strcmp((((*(fl)).servloc_name) as *const u8), ((((*((((&raw mut (*((*(fl)).cctx)).spd)) as *mut fastrpc_static_pd)).wrapping_offset((i) as isize))).servloc_name) as *const u8))) != 0)) {
                (*(session)) = ((i) as u32);
                break '__kf_loop_1;
            }
        }
    }
    if ((i) >= ((4 as i32))) {
        return ((87 as i32)).wrapping_neg();
    }
    if ((atomic_read((((((&raw mut ((*((((&raw mut (*((*(fl)).cctx)).spd)) as *mut fastrpc_static_pd)).wrapping_offset((i) as isize))).ispdup)) as *mut atomic_t)) as *const atomic_t))) == ((0 as i32))) {
        return ((107 as i32)).wrapping_neg();
    }
    return err;
}

// source line 2493
unsafe extern "C" fn fastrpc_check_static_pd_status(mut fl: *mut fastrpc_user, mut session: u32) -> i32 {
    if ((atomic_read((((((&raw mut ((*((((&raw mut (*((*(fl)).cctx)).spd)) as *mut fastrpc_static_pd)).wrapping_offset((session) as isize))).ispdup)) as *mut atomic_t)) as *const atomic_t))) == ((0 as i32))) {
        return ((107 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 2504
unsafe extern "C" fn fastrpc_init_static_pd_status(mut fl: *mut fastrpc_user) -> i32 {
    let mut err: i32 = (0 as i32);
    let mut session: u32 = (0 as u32);
    if (!(!(fl).is_null())) {
        return ((9 as i32)).wrapping_neg();
    }
    err = fastrpc_get_static_pd_session(fl, (((&raw mut (session))) as *mut u32));
    if (err) != 0 {
        return err;
    }
    err = fastrpc_check_static_pd_status(fl, session);
    if (err) != 0 {
        return err;
    }
    if atomic_add_unless((((&raw mut ((*((((&raw mut (*((*(fl)).cctx)).spd)) as *mut fastrpc_static_pd)).wrapping_offset((session) as isize))).is_attached)) as *mut atomic_t), (1 as i32), (1 as i32)) {
        (*(fl)).spd = (((((((&raw mut (*((*(fl)).cctx)).spd)) as *mut fastrpc_static_pd)).wrapping_offset((session) as isize))) as *mut fastrpc_static_pd);
    } else {
        { {
}
_dev_err((((*((*(fl)).cctx)).dev) as *const device), ((b"Application already attached to audio PD\n\0".as_ptr()) as *const u8));
 };
        return ((111 as i32)).wrapping_neg();
    }
    return err;
}

// source line 2535
unsafe extern "C" fn fastrpc_init_sensor_static_pd_status(mut fl: *mut fastrpc_user) -> i32 {
    let mut err: i32 = (0 as i32);
    let mut session: u32 = (0 as u32);
    if (!(!(fl).is_null())) {
        return ((9 as i32)).wrapping_neg();
    }
    err = fastrpc_get_static_pd_session(fl, (((&raw mut (session))) as *mut u32));
    if (err) != 0 {
        return err;
    }
    err = fastrpc_check_static_pd_status(fl, session);
    if (err) != 0 {
        return err;
    }
    (*(fl)).spd = (((((((&raw mut (*((*(fl)).cctx)).spd)) as *mut fastrpc_static_pd)).wrapping_offset((session) as isize))) as *mut fastrpc_static_pd);
    (*((*(fl)).spd)).prevpdrcount = (*((*(fl)).spd)).pdrcount;
    return err;
}

// source line 2560
#[unsafe(no_mangle)]
pub unsafe extern "C" fn print_buf_info(mut s_file: *mut seq_file, mut buf: *mut fastrpc_buf) {
    seq_printf(s_file, ((b"\n %s %2s 0x%p\0".as_ptr()) as *const u8), ((b"virt\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (*(buf)).virt);
    seq_printf(s_file, ((b"\n %s %2s 0x%llx\0".as_ptr()) as *const u8), ((b"phys\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (*(buf)).phys);
    seq_printf(s_file, ((b"\n %s %2s 0x%lx\0".as_ptr()) as *const u8), ((b"raddr\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (*(buf)).raddr);
    seq_printf(s_file, ((b"\n %s %2s 0x%x\0".as_ptr()) as *const u8), ((b"type\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (*(buf)).r#type);
    seq_printf(s_file, ((b"\n %s %2s 0x%llx\0".as_ptr()) as *const u8), ((b"size\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (*(buf)).size);
    seq_printf(s_file, ((b"\n %s %s %d\0".as_ptr()) as *const u8), ((b"in_use\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (((*(buf)).in_use) as i32));
}

// source line 2570
#[unsafe(no_mangle)]
pub unsafe extern "C" fn print_ictx_info(mut s_file: *mut seq_file, mut ictx: *mut fastrpc_invoke_ctx) {
    seq_printf(s_file, ((b"\n %s %7s %d\0".as_ptr()) as *const u8), ((b"nscalars\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (*(ictx)).nscalars);
    seq_printf(s_file, ((b"\n %s %10s %d\0".as_ptr()) as *const u8), ((b"nbufs\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (*(ictx)).nbufs);
    seq_printf(s_file, ((b"\n %s %10s %d\0".as_ptr()) as *const u8), ((b"retval\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (*(ictx)).retval);
    seq_printf(s_file, ((b"\n %s %12s %px\0".as_ptr()) as *const u8), ((b"crc\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (*(ictx)).crc);
    seq_printf(s_file, ((b"\n %s %1s %d\0".as_ptr()) as *const u8), ((b"early_wake_time\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (*(ictx)).early_wake_time);
    seq_printf(s_file, ((b"\n %s %5s %px\0".as_ptr()) as *const u8), ((b"perf_kernel\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (*(ictx)).perf_kernel);
    seq_printf(s_file, ((b"\n %s %7s %px\0".as_ptr()) as *const u8), ((b"perf_dsp\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (*(ictx)).perf_dsp);
    seq_printf(s_file, ((b"\n %s %12s %d\0".as_ptr()) as *const u8), ((b"pid\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (*(ictx)).pid);
    seq_printf(s_file, ((b"\n %s %11s %d\0".as_ptr()) as *const u8), ((b"tgid\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (*(ictx)).tgid);
    seq_printf(s_file, ((b"\n %s %13s 0x%x\0".as_ptr()) as *const u8), ((b"sc\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (*(ictx)).sc);
    seq_printf(s_file, ((b"\n %s %10s %llu\0".as_ptr()) as *const u8), ((b"ctxid\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (*(ictx)).ctxid);
    seq_printf(s_file, ((b"\n %s %3s %d\0".as_ptr()) as *const u8), ((b"is_work_done\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (((*(ictx)).is_work_done) as i32));
    seq_printf(s_file, ((b"\n %s %9s %llu\0".as_ptr()) as *const u8), ((b"msg_sz\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (*(ictx)).msg_sz);
}

// source line 2587
#[unsafe(no_mangle)]
pub unsafe extern "C" fn print_sctx_info(mut s_file: *mut seq_file, mut sctx: *mut fastrpc_pool_ctx) {
    let mut i: i32 = 0 as i32;
    let mut s: *mut fastrpc_smmu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_smmu);
    seq_printf(s_file, ((b"%s %9s %d\n\0".as_ptr()) as *const u8), ((b"pd_type\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (*(sctx)).pd_type);
    seq_printf(s_file, ((b"%s %10s %d\n\0".as_ptr()) as *const u8), ((b"secure\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (((*(sctx)).secure) as i32));
    seq_printf(s_file, ((b"%s %8s %d\n\0".as_ptr()) as *const u8), ((b"sharedcb\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (((*(sctx)).sharedcb) as i32));
    seq_printf(s_file, ((b"%s %7s %d\n\0".as_ptr()) as *const u8), ((b"smmucount\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (*(sctx)).smmucount);
    seq_printf(s_file, ((b"%s %8s %d\n\0".as_ptr()) as *const u8), ((b"usecount\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (*(sctx)).usecount);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sctx)).smmucount))) { break '__kf_loop_1; }
            s = (((((((&raw mut (*(sctx)).smmucb)) as *mut fastrpc_smmu)).wrapping_offset((i) as isize))) as *mut fastrpc_smmu);
            seq_printf(s_file, ((b"\n========== SMMU context bank %d=============\n\0".as_ptr()) as *const u8), i);
            seq_printf(s_file, ((b"%s %13s %d\n\0".as_ptr()) as *const u8), ((b"sid\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (*(s)).sid);
            seq_printf(s_file, ((b"%s %11s %d\n\0".as_ptr()) as *const u8), ((b"valid\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (((*(s)).valid) as i32));
            seq_printf(s_file, ((b"%s %4s %lu\n\0".as_ptr()) as *const u8), ((b"genpool_iova\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (*(s)).genpool_iova);
            seq_printf(s_file, ((b"%s %4s %zu\n\0".as_ptr()) as *const u8), ((b"genpool_size\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (*(s)).genpool_size);
            seq_printf(s_file, ((b"%s %2s %llx\n\0".as_ptr()) as *const u8), ((b"allocatedbytes\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (*(s)).allocatedbytes);
            seq_printf(s_file, ((b"%s %6s %llx\n\0".as_ptr()) as *const u8), ((b"totalbytes\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (*(s)).totalbytes);
            seq_printf(s_file, ((b"%s %4s %llx\n\0".as_ptr()) as *const u8), ((b"minallocsize\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (*(s)).minallocsize);
            seq_printf(s_file, ((b"%s %4s %llx\n\0".as_ptr()) as *const u8), ((b"maxallocsize\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (*(s)).maxallocsize);
        }
    }
}

// source line 2617
#[unsafe(no_mangle)]
pub unsafe extern "C" fn print_ctx_info(mut s_file: *mut seq_file, mut ctx: *mut fastrpc_channel_ctx) {
    seq_printf(s_file, ((b"%s %8s %d\n\0".as_ptr()) as *const u8), ((b"domain_id\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (*(ctx)).domain_id);
    seq_printf(s_file, ((b"%s %8s %d\n\0".as_ptr()) as *const u8), ((b"sesscount\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (*(ctx)).sesscount);
    seq_printf(s_file, ((b"%s %10s %d\n\0".as_ptr()) as *const u8), ((b"vmcount\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (*(ctx)).vmcount);
    seq_printf(s_file, ((b"%s %12s %llu\n\0".as_ptr()) as *const u8), ((b"perms\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (*(ctx)).perms);
    seq_printf(s_file, ((b"%s %s %d\n\0".as_ptr()) as *const u8), ((b"valid_attributes\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (((*(ctx)).valid_attributes) as i32));
    seq_printf(s_file, ((b"%s %3s %d\n\0".as_ptr()) as *const u8), ((b"cpuinfo_status\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (((*(ctx)).cpuinfo_status) as i32));
    seq_printf(s_file, ((b"%s %2s %d\n\0".as_ptr()) as *const u8), ((b"staticpd_status\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (((*(ctx)).staticpd_status) as i32));
    seq_printf(s_file, ((b"%s %11s %d\n\0".as_ptr()) as *const u8), ((b"secure\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (((*(ctx)).secure) as i32));
    seq_printf(s_file, ((b"%s %s %d\n\0".as_ptr()) as *const u8), ((b"unsigned_support\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (((*(ctx)).unsigned_support) as i32));
}

// source line 2630
#[unsafe(no_mangle)]
pub unsafe extern "C" fn print_map_info(mut s_file: *mut seq_file, mut map: *mut fastrpc_map) {
    seq_printf(s_file, ((b"%s %4s %d\n\0".as_ptr()) as *const u8), ((b"fd\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (*(map)).fd);
    seq_printf(s_file, ((b"%s %s 0x%llx\n\0".as_ptr()) as *const u8), ((b"phys\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (*(map)).phys);
    seq_printf(s_file, ((b"%s %s 0x%llx\n\0".as_ptr()) as *const u8), ((b"size\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (*(map)).size);
    seq_printf(s_file, ((b"%s %4s 0x%p\n\0".as_ptr()) as *const u8), ((b"va\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (*(map)).va);
    seq_printf(s_file, ((b"%s %3s 0x%llx\n\0".as_ptr()) as *const u8), ((b"len\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (*(map)).len);
    seq_printf(s_file, ((b"%s %2s 0x%llx\n\0".as_ptr()) as *const u8), ((b"raddr\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (*(map)).raddr);
    seq_printf(s_file, ((b"%s %2s 0x%x\n\0".as_ptr()) as *const u8), ((b"attr\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (*(map)).attr);
    seq_printf(s_file, ((b"%s %2s 0x%x\n\0".as_ptr()) as *const u8), ((b"flags\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (*(map)).flags);
}

// source line 2642
unsafe extern "C" fn fastrpc_debugfs_show(mut s_file: *mut seq_file, mut data: *mut core::ffi::c_void) -> i32 {
    let mut fl: *mut fastrpc_user = (((*(s_file)).private) as *mut fastrpc_user);
    let mut map: *mut fastrpc_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_map);
    let mut ctx: *mut fastrpc_channel_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_channel_ctx);
    let mut sctx: *mut fastrpc_pool_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_pool_ctx);
    let mut ictx: *mut fastrpc_invoke_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_invoke_ctx);
    let mut m: *mut fastrpc_invoke_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_invoke_ctx);
    let mut buf: *mut fastrpc_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_buf);
    let mut n: *mut fastrpc_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_buf);
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut irq_flags: u64 = (0 as u64);
    if ((fl) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_user))) {
        ret = fastrpc_file_get(fl);
        if (ret) != 0 {
            return (0 as i32);
        }
        seq_printf(s_file, ((b"%s %12s %d\n\0".as_ptr()) as *const u8), ((b"tgid\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (*(fl)).tgid);
        seq_printf(s_file, ((b"%s %7s %d\n\0".as_ptr()) as *const u8), ((b"tgid_frpc\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (*(fl)).tgid_frpc);
        seq_printf(s_file, ((b"%s %3s %d\n\0".as_ptr()) as *const u8), ((b"is_secure_dev\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (((*(fl)).is_secure_dev) as i32));
        seq_printf(s_file, ((b"%s %3s %d\n\0".as_ptr()) as *const u8), ((b"num_pers_hdrs\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (*(fl)).num_pers_hdrs);
        seq_printf(s_file, ((b"%s %2s %d\n\0".as_ptr()) as *const u8), ((b"num_cached_buf\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (*(fl)).num_cached_buf);
        seq_printf(s_file, ((b"%s %5s %d\n\0".as_ptr()) as *const u8), ((b"wake_enable\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (*(fl)).wake_enable);
        seq_printf(s_file, ((b"%s %2s %d\n\0".as_ptr()) as *const u8), ((b"is_unsigned_pd\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (((*(fl)).is_unsigned_pd) as i32));
        seq_printf(s_file, ((b"%s %7s %d\n\0".as_ptr()) as *const u8), ((b"sessionid\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (*(fl)).sessionid);
        seq_printf(s_file, ((b"%s %9s %d\n\0".as_ptr()) as *const u8), ((b"pd_type\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (*(fl)).pd_type);
        seq_printf(s_file, ((b"%s %9s %d\n\0".as_ptr()) as *const u8), ((b"profile\0".as_ptr()) as *mut u8), ((b":\0".as_ptr()) as *mut u8), (*(fl)).profile);
        if (!(!((*(fl)).cctx).is_null())) {
            fastrpc_file_put(fl, ((0 as i32)) != 0);
            return (0 as i32);
        }
        seq_printf(s_file, ((b"\n=============== Channel Context ===============\n\0".as_ptr()) as *const u8));
        ctx = (*(fl)).cctx;
        print_ctx_info(s_file, ctx);
        if !((*(fl)).sctx).is_null() {
            seq_printf(s_file, ((b"\n=============== Session Context ===============\n\0".as_ptr()) as *const u8));
            sctx = (*(fl)).sctx;
            print_sctx_info(s_file, sctx);
        }
        if !((*(fl)).secsctx).is_null() {
            seq_printf(s_file, ((b"\n=============== Secure Session Context ===============\n\0".as_ptr()) as *const u8));
            sctx = (*(fl)).secsctx;
            print_sctx_info(s_file, sctx);
        }
        spin_lock((((&raw mut (*(fl)).lock)) as *mut spinlock));
        if !((*(fl)).init_mem).is_null() {
            seq_printf(s_file, ((b"\n=============== Init Mem ===============\n\0".as_ptr()) as *const u8));
            buf = (*(fl)).init_mem;
            print_buf_info(s_file, buf);
        }
        if !((*(fl)).pers_hdr_buf).is_null() {
            seq_printf(s_file, ((b"\n=============== Persistent Header Buf ===============\n\0".as_ptr()) as *const u8));
            buf = (*(fl)).pers_hdr_buf;
            print_buf_info(s_file, buf);
        }
        if !((*(fl)).hdr_bufs).is_null() {
            seq_printf(s_file, ((b"\n=============== Pre-allocated Header Buf ===============\n\0".as_ptr()) as *const u8));
            buf = (*(fl)).hdr_bufs;
            print_buf_info(s_file, buf);
        }
        spin_unlock((((&raw mut (*(fl)).lock)) as *mut spinlock));
        seq_printf(s_file, ((b"\n=============== Global Maps ===============\n\0".as_ptr()) as *const u8));
        {
            {
                (1 as i32);
                irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*((*(fl)).cctx)).lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        {
            { { let __v: *mut fastrpc_buf = { {
}
((((((((*((((&raw mut (*((*(fl)).cctx)).gmaps)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_buf) }; buf = __v; __v }; { let __v: *mut fastrpc_buf = { {
}
(((((((((*(buf)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_buf) }; n = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut fastrpc_buf = n; buf = __v; __v }; { let __v: *mut fastrpc_buf = { {
}
(((((((((*(n)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_buf) }; n = __v; __v } }; }
                if !((!((list_is_head((((((&raw mut (*(buf)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*((*(fl)).cctx)).gmaps)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                print_buf_info(s_file, buf);
            }
        }
        spin_unlock_irqrestore((((&raw mut (*((*(fl)).cctx)).lock)) as *mut spinlock), irq_flags);
        seq_printf(s_file, ((b"\n=============== DSP Signal Status ===============\n\0".as_ptr()) as *const u8));
        {
            {
                (1 as i32);
                irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(fl)).dspsignals_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((4 as i32)))) { break '__kf_loop_2; }
                if (((*((((&raw mut (*(fl)).signal_groups)) as *mut *mut fastrpc_dspsignal)).wrapping_offset((i) as isize))) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_dspsignal))) {
                    seq_printf(s_file, ((b"%d : %d \0".as_ptr()) as *const u8), i, (*((*((((&raw mut (*(fl)).signal_groups)) as *mut *mut fastrpc_dspsignal)).wrapping_offset((i) as isize)))).state);
                }
            }
        }
        spin_unlock_irqrestore((((&raw mut (*(fl)).dspsignals_lock)) as *mut spinlock), irq_flags);
        seq_printf(s_file, ((b"\n=============== User space maps ===============\n\0".as_ptr()) as *const u8));
        spin_lock((((&raw mut (*(fl)).lock)) as *mut spinlock));
        {
            map = { {
}
((((((((*((((&raw mut (*(fl)).maps)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_map) };
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __v: *mut fastrpc_map = { {
}
(((((((((*(map)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_map) }; map = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(map)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(fl)).maps)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
                if !(map).is_null() {
                    print_map_info(s_file, map);
                }
            }
        }
        seq_printf(s_file, ((b"\n=============== Kernel maps ===============\n\0".as_ptr()) as *const u8));
        {
            buf = { {
}
((((((((*((((&raw mut (*(fl)).mmaps)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_buf) };
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __v: *mut fastrpc_buf = { {
}
(((((((((*(buf)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_buf) }; buf = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(buf)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(fl)).mmaps)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_4; }
                if !(buf).is_null() {
                    print_buf_info(s_file, buf);
                }
            }
        }
        seq_printf(s_file, ((b"\n=============== Cached Bufs ===============\n\0".as_ptr()) as *const u8));
        {
            { { let __v: *mut fastrpc_buf = { {
}
((((((((*((((&raw mut (*(fl)).cached_bufs)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_buf) }; buf = __v; __v }; { let __v: *mut fastrpc_buf = { {
}
(((((((((*(buf)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_buf) }; n = __v; __v } };
            let mut __kf_first_5: bool = true;
            '__kf_loop_5: loop {
                if __kf_first_5 { __kf_first_5 = false; } else { { { let __v: *mut fastrpc_buf = n; buf = __v; __v }; { let __v: *mut fastrpc_buf = { {
}
(((((((((*(n)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_buf) }; n = __v; __v } }; }
                if !((!((list_is_head((((((&raw mut (*(buf)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(fl)).cached_bufs)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_5; }
                if !(buf).is_null() {
                    print_buf_info(s_file, buf);
                }
            }
        }
        seq_printf(s_file, ((b"\n=============== Pending contexts ===============\n\0".as_ptr()) as *const u8));
        {
            { { let __v: *mut fastrpc_invoke_ctx = { {
}
((((((((*((((&raw mut (*(fl)).pending)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_invoke_ctx) }; ictx = __v; __v }; { let __v: *mut fastrpc_invoke_ctx = { {
}
(((((((((*(ictx)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_invoke_ctx) }; m = __v; __v } };
            let mut __kf_first_6: bool = true;
            '__kf_loop_6: loop {
                if __kf_first_6 { __kf_first_6 = false; } else { { { let __v: *mut fastrpc_invoke_ctx = m; ictx = __v; __v }; { let __v: *mut fastrpc_invoke_ctx = { {
}
(((((((((*(m)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_invoke_ctx) }; m = __v; __v } }; }
                if !((!((list_is_head((((((&raw mut (*(ictx)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(fl)).pending)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_6; }
                if !(ictx).is_null() {
                    print_ictx_info(s_file, ictx);
                }
            }
        }
        seq_printf(s_file, ((b"\n=============== Interrupted contexts ===============\n\0".as_ptr()) as *const u8));
        {
            { { let __v: *mut fastrpc_invoke_ctx = { {
}
((((((((*((((&raw mut (*(fl)).interrupted)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_invoke_ctx) }; ictx = __v; __v }; { let __v: *mut fastrpc_invoke_ctx = { {
}
(((((((((*(ictx)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_invoke_ctx) }; m = __v; __v } };
            let mut __kf_first_7: bool = true;
            '__kf_loop_7: loop {
                if __kf_first_7 { __kf_first_7 = false; } else { { { let __v: *mut fastrpc_invoke_ctx = m; ictx = __v; __v }; { let __v: *mut fastrpc_invoke_ctx = { {
}
(((((((((*(m)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_invoke_ctx) }; m = __v; __v } }; }
                if !((!((list_is_head((((((&raw mut (*(ictx)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(fl)).interrupted)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_7; }
                if !(ictx).is_null() {
                    print_ictx_info(s_file, ictx);
                }
            }
        }
        spin_unlock((((&raw mut (*(fl)).lock)) as *mut spinlock));
        fastrpc_file_put(fl, ((0 as i32)) != 0);
    }
    return (0 as i32);
}

// source line 3
unsafe extern "C" fn fastrpc_debugfs_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    return single_open(file, Some(fastrpc_debugfs_show), (*(inode)).i_private);
}

// source line 2754
unsafe extern "C" fn fastrpc_create_session_debugfs(mut fl: *mut fastrpc_user) -> i32 {
    let mut cur_comm: [u8; 16] = core::mem::zeroed::<[u8; 16]>();
    let mut domain_id: i32 = ((1 as i32)).wrapping_neg();
    let mut size: i32 = (0 as i32);
    let mut debugfs_root: *mut dentry = (g_frpc).debugfs_root;
    if (atomic_cmpxchg((((&raw mut (*(fl)).debugfs_file_create)) as *mut atomic_t), (0 as i32), (1 as i32))) != 0 {
        return (0 as i32);
    }
    memcpy((((((&raw mut (cur_comm))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(get_current())).comm)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u64));
    (*((((&raw mut (cur_comm))) as *mut u8)).wrapping_offset(((15 as i32)) as isize)) = (0 as u8);
    if ((((debugfs_root) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry)))) && (((fl) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_user))))) {
        domain_id = (*((*(fl)).cctx)).domain_id;
        size = ((((((((((((((((strlen((((((&raw mut (cur_comm))) as *mut u8)) as *const u8))).wrapping_add(strlen(((b"_\0".as_ptr()) as *const u8))))).wrapping_add((((if (((*(get_current())).pid) == ((0 as i32))) { (((1 as i32)) as u32) } else { { let mut count: u32 = (0 as u32);
let mut i: u32 = (((*(get_current())).pid) as u32);
'__kf_loop_101: while ((i) != ((0 as u32))) {
    { let __old = i; let __nv = { let __b: u32 = (((10 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; i = __nv; __nv };
    { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
}
count } })) as u64)))).wrapping_add(strlen(((b"_\0".as_ptr()) as *const u8))))).wrapping_add((((if (((*(fl)).tgid_frpc) == ((0 as i32))) { (((1 as i32)) as u32) } else { { let mut count: u32 = (0 as u32);
let mut i: u32 = (((*(fl)).tgid_frpc) as u32);
'__kf_loop_101: while ((i) != ((0 as u32))) {
    { let __old = i; let __nv = { let __b: u32 = (((10 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; i = __nv; __nv };
    { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
}
count } })) as u64)))).wrapping_add(strlen(((b"_\0".as_ptr()) as *const u8))))).wrapping_add((({ let mut count: u32 = (0 as u32);
let mut i: u32 = (((4 as i32)) as u32);
'__kf_loop_101: while ((i) != ((0 as u32))) {
    { let __old = i; let __nv = { let __b: u32 = (((10 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; i = __nv; __nv };
    { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
}
count }) as u64)))).wrapping_add((((1 as i32)) as u64)))) as i32);
        (*(fl)).debugfs_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (((*(fl)).debugfs_buf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
            return ((12 as i32)).wrapping_neg();
        }
        snprintf((*(fl)).debugfs_buf, ((size) as u64), ((b"%.10s%s%d%s%d%s%d\0".as_ptr()) as *const u8), (((&raw mut (cur_comm))) as *mut u8), ((b"_\0".as_ptr()) as *mut u8), (*(get_current())).pid, ((b"_\0".as_ptr()) as *mut u8), (*(fl)).tgid_frpc, ((b"_\0".as_ptr()) as *mut u8), domain_id);
        (*(fl)).debugfs_file = debugfs_create_file_full((((*(fl)).debugfs_buf) as *const u8), (((420 as i32)) as u16), debugfs_root, ((fl) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (fastrpc_debugfs_fops))) as *const file_operations));
        if IS_ERR_OR_NULL((((*(fl)).debugfs_file) as *const core::ffi::c_void)) {
            { {
}
_printk(((b"\x014Error: %s: %s: failed to create debugfs file %s\n\0".as_ptr()) as *const u8), (((&raw mut (cur_comm))) as *mut u8), ((b"fastrpc_create_session_debugfs\0".as_ptr()) as *const u8), (*(fl)).debugfs_buf) };
            (*(fl)).debugfs_file = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
        }
        kfree((((*(fl)).debugfs_buf) as *const core::ffi::c_void));
    }
    return (0 as i32);
}

// source line 2796
unsafe extern "C" fn fastrpc_init_create_static_process(mut fl: *mut fastrpc_user, mut argp: *mut u8) -> i32 {
    let mut init: fastrpc_init_create_static = core::mem::zeroed::<fastrpc_init_create_static>();
    let mut args: [fastrpc_invoke_args; 3] = core::mem::zeroed::<[fastrpc_invoke_args; 3]>();
    let mut ioctl: fastrpc_enhanced_invoke = core::mem::zeroed::<fastrpc_enhanced_invoke>();
    let mut pages: [fastrpc_phy_page; 1] = core::mem::zeroed::<[fastrpc_phy_page; 1]>();
    let mut buf: *mut fastrpc_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_buf);
    let mut smmucb: *mut fastrpc_smmu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_smmu);
    let mut sctx: *mut fastrpc_pool_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_pool_ctx);
    let mut phys: u64 = 0 as u64;
    let mut size: u64 = 0 as u64;
    let mut name: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut err: i32 = 0 as i32;
    let mut scm_done: bool = false;
    let mut is_oispd: bool = false;
    let mut is_audiopd: bool = false;
    let mut flags: u64 = 0 as u64;
    let mut inbuf: __anon_rec_3a9202bc4186 = core::mem::zeroed::<__anon_rec_3a9202bc4186>();
    let mut src_perms: u64 = 0 as u64;
    let mut src_perms__1: u64 = 0 as u64;
    let mut dst_perms: qcom_scm_vmperm = core::mem::zeroed::<qcom_scm_vmperm>();
    let mut i: u32 = 0 as u32;
    '__lbl_err_name: {
        '__lbl_err_map: {
            '__lbl_err_invoke: {
                args = { let mut __init: [fastrpc_invoke_args; 3] = core::mem::zeroed();
__init };
                buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_buf);
                smmucb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_smmu);
                sctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_pool_ctx);
                phys = (0 as u64);
                size = (0 as u64);
                err = (0 as i32);
                scm_done = ((0 as i32)) != 0;
                is_oispd = ((0 as i32)) != 0;
                is_audiopd = ((0 as i32)) != 0;
                if (!((*(fl)).is_secure_dev)) {
                    { {
}
_dev_err((((*((*(fl)).cctx)).dev) as *const device), ((b"untrusted app trying to attach to privileged DSP PD\n\0".as_ptr()) as *const u8));
 };
                    return ((13 as i32)).wrapping_neg();
                }
                if (copy_from_user((((((&raw mut (init))) as *mut fastrpc_init_create_static)) as *mut core::ffi::c_void), ((argp) as *const core::ffi::c_void), (16u64))) != 0 {
                    return ((14 as i32)).wrapping_neg();
                }
                if (((((init).namelen) > ((((128 as i32)) as u32)))) || ((!(((init).namelen) != 0)))) {
                    return ((22 as i32)).wrapping_neg();
                }
                name = ((memdup_user_nul((({ (1 as i32);
(((init).name) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (((init).namelen) as u64))) as *mut u8);
                if __kforge_is_err(((name) as *const core::ffi::c_void)) {
                    return ((__kforge_ptr_err(((name) as *const core::ffi::c_void))) as i32);
                }
                sctx = fastrpc_session_alloc(fl, ((0 as i32)) != 0);
                if (!(!(sctx).is_null())) {
                    { {
}
_dev_err((((*((*(fl)).cctx)).dev) as *const device), ((b"No session available\n\0".as_ptr()) as *const u8));
 };
                    err = ((16 as i32)).wrapping_neg();
                    break '__lbl_err_name;
                }
                (*(fl)).sctx = sctx;
                smmucb = (((((((&raw mut (*((*(fl)).sctx)).smmucb)) as *mut fastrpc_smmu)).wrapping_offset(((0 as i32)) as isize))) as *mut fastrpc_smmu);
                is_oispd = (!((strcmp(((name) as *const u8), ((b"oispd\0".as_ptr()) as *const u8))) != 0));
                is_audiopd = (!((strcmp(((name) as *const u8), ((b"audiopd\0".as_ptr()) as *const u8))) != 0));
                if is_audiopd {
                    (*(fl)).pd_type = (((2 as i32)) as u32);
                    (*(fl)).servloc_name = ((b"audio_pdr_adsp\0".as_ptr()) as *mut u8);
                } else {
                    if is_oispd {
                        (*(fl)).pd_type = (((5 as i32)) as u32);
                        (*(fl)).servloc_name = ((b"ois_pdr_adsprpc\0".as_ptr()) as *mut u8);
                    } else {
                        { {
}
_dev_err((((*(smmucb)).dev) as *const device), ((b"Create static process is failed for proc_name %s\0".as_ptr()) as *const u8), name);
 };
                        err = ((22 as i32)).wrapping_neg();
                        break '__lbl_err_name;
                    }
                }
                err = fastrpc_init_static_pd_status(fl);
                if (err) != 0 {
                    break '__lbl_err_name;
                }
                if (((((is_audiopd) as i32)) != 0) && (((!((*(fl)).spd).is_null()) && ((((*((*(fl)).spd)).pdrcount) != ((*((*(fl)).spd)).prevpdrcount)))))) {
                    err = fastrpc_mmap_remove_ssr((*(fl)).cctx);
                    if (err) != 0 {
                        { {
}
_printk(((b"\x014%s: %s: failed to unmap remote heap (err %d)\n\0".as_ptr()) as *const u8), (((&raw mut (*(get_current())).comm)) as *mut u8), ((b"fastrpc_init_create_static_process\0".as_ptr()) as *const u8), err) };
                        break '__lbl_err_name;
                    }
                }
                (*((*(fl)).spd)).prevpdrcount = (*((*(fl)).spd)).pdrcount;
                (inbuf).pgid = (*(fl)).tgid_frpc;
                (inbuf).namelen = (init).namelen;
                (inbuf).pageslen = (0 as u32);
                if (((!((*((*(fl)).cctx)).staticpd_status))) && ((!(is_oispd)))) {
                    (inbuf).pageslen = (((1 as i32)) as u32);
                    err = fastrpc_buf_alloc(fl, (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_smmu), (((init).memlen) as u64), (((4 as i32)) as u32), (((&raw mut (buf))) as *mut *mut fastrpc_buf));
                    if (err) != 0 {
                        break '__lbl_err_name;
                    }
                    phys = (*(buf)).phys;
                    size = (*(buf)).size;
                    if ((*((*(fl)).cctx)).vmcount) != 0 {
                        src_perms = (8 as u64);
                        err = qcom_scm_assign_mem(phys, size, (((&raw mut (src_perms))) as *mut u64), (((((&raw mut (*((*(fl)).cctx)).vmperms)) as *mut qcom_scm_vmperm)) as *const qcom_scm_vmperm), (((*((*(fl)).cctx)).vmcount) as u32));
                        if (err) != 0 {
                            { {
}
_dev_err((((*(smmucb)).dev) as *const device), ((b"%s: Failed to assign memory with phys 0x%llx size 0x%llx err %d\0".as_ptr()) as *const u8), ((b"fastrpc_init_create_static_process\0".as_ptr()) as *const u8), phys, size, err);
 };
                            break '__lbl_err_map;
                        }
                        scm_done = ((1 as i32)) != 0;
                    }
                    (*((*(fl)).cctx)).staticpd_status = ((1 as i32)) != 0;
                }
                ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((0 as i32)) as isize))).ptr = (((((&raw mut (inbuf))) as *mut __anon_rec_3a9202bc4186)) as u64);
                ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((0 as i32)) as isize))).length = (12u64);
                ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((0 as i32)) as isize))).fd = ((1 as i32)).wrapping_neg();
                ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((1 as i32)) as isize))).ptr = ((name) as u64);
                ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((1 as i32)) as isize))).length = (((inbuf).namelen) as u64);
                ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((1 as i32)) as isize))).fd = ((1 as i32)).wrapping_neg();
                ((*((((&raw mut (pages))) as *mut fastrpc_phy_page)).wrapping_offset(((0 as i32)) as isize))).addr = phys;
                ((*((((&raw mut (pages))) as *mut fastrpc_phy_page)).wrapping_offset(((0 as i32)) as isize))).size = size;
                ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((2 as i32)) as isize))).ptr = (((((&raw mut (pages))) as *mut fastrpc_phy_page)) as u64);
                ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((2 as i32)) as isize))).length = (16u64);
                ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((2 as i32)) as isize))).fd = ((1 as i32)).wrapping_neg();
                ((ioctl).inv).handle = (((1 as i32)) as u32);
                ((ioctl).inv).sc = (((134414336 as i32)) as u32);
                ((ioctl).inv).args = (((((&raw mut (args))) as *mut fastrpc_invoke_args)) as u64);
                err = fastrpc_internal_invoke(fl, (((1 as i32)) as u32), (((&raw mut (ioctl))) as *mut fastrpc_enhanced_invoke));
                if (err) != 0 {
                    break '__lbl_err_invoke;
                }
                if ((fl) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_user))) {
                    fastrpc_create_session_debugfs(fl);
                }
                kfree(((name) as *const core::ffi::c_void));
                if !(buf).is_null() {
                    {
                        {
                            (1 as i32);
                            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*((*(fl)).cctx)).lock)) as *mut spinlock)));
                        }
                        {
                        }
                        {
                        }
                    }
                    list_add_tail((((&raw mut (*(buf)).node)) as *mut list_head), (((&raw mut (*((*(fl)).cctx)).gmaps)) as *mut list_head));
                    spin_unlock_irqrestore((((&raw mut (*((*(fl)).cctx)).lock)) as *mut spinlock), flags);
                }
                return (0 as i32);
            } // label: err_invoke
            if ((((*((*(fl)).cctx)).vmcount) != 0) && ((((scm_done) as i32)) != 0)) {
                src_perms__1 = (0 as u64);
                {
                    i = (0 as u32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((((*((*(fl)).cctx)).vmcount) as u32)))) { break '__kf_loop_1; }
                        { let __old = src_perms__1; let __nv = (__old | ((((1 as u64)) << ((((*((((&raw mut (*((*(fl)).cctx)).vmperms)) as *mut qcom_scm_vmperm)).wrapping_offset((i) as isize))).vmid) as u32)))); src_perms__1 = __nv; __nv };
                    }
                }
                (dst_perms).vmid = (3 as i32);
                (dst_perms).perm = (7 as i32);
                err = qcom_scm_assign_mem(phys, size, (((&raw mut (src_perms__1))) as *mut u64), (((((&raw mut (dst_perms))) as *mut qcom_scm_vmperm)) as *const qcom_scm_vmperm), (((1 as i32)) as u32));
                if (err) != 0 {
                    { {
}
_dev_err((((*(smmucb)).dev) as *const device), ((b"%s: Failed to assign memory phys 0x%llx size 0x%llx err %d\0".as_ptr()) as *const u8), ((b"fastrpc_init_create_static_process\0".as_ptr()) as *const u8), phys, size, err);
 };
                }
            }
        } // label: err_map
        if !(buf).is_null() {
            (*((*(fl)).cctx)).staticpd_status = ((0 as i32)) != 0;
            fastrpc_buf_free(buf, ((0 as i32)) != 0);
        }
    } // label: err_name
    kfree(((name) as *const core::ffi::c_void));
    return err;
    0 as i32
}

// source line 2985
unsafe extern "C" fn fastrpc_get_root_session(mut cctx: *mut fastrpc_channel_ctx, mut sess: *mut *mut fastrpc_pool_ctx) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut err: i32 = ((63 as i32)).wrapping_neg();
    let mut s: *mut fastrpc_pool_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_pool_ctx);
    let mut flags: u64 = (0 as u64);
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cctx)).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(cctx)).sesscount))) { break '__kf_loop_1; }
            s = (((((((&raw mut (*(cctx)).session)) as *mut fastrpc_pool_ctx)).wrapping_offset((i) as isize))) as *mut fastrpc_pool_ctx);
            if (((((*(s)).pd_type) == ((((1 as i32)) as u32)))) && ((((((*((((&raw mut (*(s)).smmucb)) as *mut fastrpc_smmu)).wrapping_offset(((0 as i32)) as isize))).valid) as i32)) != 0)) {
                (*(sess)) = s;
                err = (0 as i32);
                break '__kf_loop_1;
            }
        }
    }
    spin_unlock_irqrestore((((&raw mut (*(cctx)).lock)) as *mut spinlock), flags);
    return err;
}

// source line 3013
unsafe extern "C" fn fastrpc_alloc_rootheap_buf(mut cctx: *mut fastrpc_channel_ctx, mut pages: *mut fastrpc_phy_page, mut pageslen: *mut u32) -> i32 {
    let mut buf: *mut fastrpc_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_buf);
    let mut sess: *mut fastrpc_pool_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_pool_ctx);
    let mut smmucb: *mut fastrpc_smmu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_smmu);
    let mut ROOTHEAP_BUF_SIZE: u32 = 0 as u32;
    let mut NUM_ROOTHEAP_BUFS: u32 = 0 as u32;
    let mut err: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    '__lbl_bail: {
        buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_buf);
        sess = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_pool_ctx);
        smmucb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_smmu);
        ROOTHEAP_BUF_SIZE = (((1048576 as i32)) as u32);
        NUM_ROOTHEAP_BUFS = (((3 as i32)) as u32);
        err = (0 as i32);
        flags = (0 as u64);
        if (((!(((*((((&raw mut (*(cctx)).dsp_attributes)) as *mut u32)).wrapping_offset(((132 as i32)) as isize))) != 0))) || (((((*(cctx)).rootheap_bufs).num) >= (NUM_ROOTHEAP_BUFS)))) {
            return err;
        }
        err = fastrpc_get_root_session(cctx, (((&raw mut (sess))) as *mut *mut fastrpc_pool_ctx));
        if (err) != 0 {
            break '__lbl_bail;
        }
        smmucb = (((((((&raw mut (*(sess)).smmucb)) as *mut fastrpc_smmu)).wrapping_offset(((0 as i32)) as isize))) as *mut fastrpc_smmu);
        err = __fastrpc_buf_alloc((core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_user), smmucb, (((*(cctx)).domain_id) as u32), ((ROOTHEAP_BUF_SIZE) as u64), (((&raw mut (buf))) as *mut *mut fastrpc_buf), (((5 as i32)) as u32));
        if (err) != 0 {
            break '__lbl_bail;
        }
        (*(pageslen)) = (((3 as i32)) as u32);
        ((*(pages).wrapping_offset(((2 as i32)) as isize))).addr = (*(buf)).phys;
        ((*(pages).wrapping_offset(((2 as i32)) as isize))).size = (*(buf)).size;
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cctx)).lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        list_add_tail((((&raw mut (*(buf)).node)) as *mut list_head), (((&raw mut ((*(cctx)).rootheap_bufs).list)) as *mut list_head));
        { let __lp = ((&raw mut ((*(cctx)).rootheap_bufs).num)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        spin_unlock_irqrestore((((&raw mut (*(cctx)).lock)) as *mut spinlock), flags);
    } // label: bail
    return err;
    0 as i32
}

// source line 3054
unsafe extern "C" fn get_unique_hlos_process_id(mut cctx: *mut fastrpc_channel_ctx) -> i32 {
    let mut tgid_frpc: i32 = ((1 as i32)).wrapping_neg();
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    ret = ida_alloc_range((((&raw mut (*(cctx)).tgid_frpc_ida)) as *mut ida), (((1 as i32)) as u32), (((64 as i32)) as u32), (2080 as u32));
    if ((ret) < ((0 as i32))) {
        return ((1 as i32)).wrapping_neg();
    }
    tgid_frpc = (((((*(cctx)).domain_id).wrapping_mul((1000 as i32)))).wrapping_add(ret));
    return tgid_frpc;
}

// source line 3080
unsafe extern "C" fn fastrpc_pack_root_sharedpage(mut fl: *mut fastrpc_user, mut pages: *mut fastrpc_phy_page, mut pageslen: *mut u32) -> i32 {
    let mut err: i32 = 0 as i32;
    let mut addr: u64 = 0 as u64;
    let mut size: u32 = 0 as u32;
    let mut smmucb: *mut fastrpc_smmu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_smmu);
    '__lbl_err_sharedbuf_fail: {
        err = (0 as i32);
        addr = ((*(fl)).config).root_addr;
        size = ((*(fl)).config).root_size;
        smmucb = (((((((&raw mut (*((*(fl)).sctx)).smmucb)) as *mut fastrpc_smmu)).wrapping_offset(((0 as i32)) as isize))) as *mut fastrpc_smmu);
        if (((addr) != 0) && ((size) != 0)) {
            err = fastrpc_buf_alloc(fl, smmucb, ((size) as u64), (((3 as i32)) as u32), (((&raw mut (*(fl)).proc_init_sharedbuf)) as *mut *mut fastrpc_buf));
            if (err) != 0 {
                { {
}
_dev_err((((*(smmucb)).dev) as *const device), ((b"failed to allocate buffer\n\0".as_ptr()) as *const u8));
 };
                return err;
            }
            if (copy_from_user((*((*(fl)).proc_init_sharedbuf)).virt, ((((addr) as *mut core::ffi::c_void)) as *const core::ffi::c_void), ((size) as u64))) != 0 {
                err = ((14 as i32)).wrapping_neg();
                break '__lbl_err_sharedbuf_fail;
            }
            (*(pageslen)) = (((4 as i32)) as u32);
            ((*(pages).wrapping_offset(((3 as i32)) as isize))).addr = (*((*(fl)).proc_init_sharedbuf)).phys;
            ((*(pages).wrapping_offset(((3 as i32)) as isize))).size = (*((*(fl)).proc_init_sharedbuf)).size;
        }
        return (0 as i32);
    } // label: err_sharedbuf_fail
    if !((*(fl)).proc_init_sharedbuf).is_null() {
        fastrpc_buf_free((*(fl)).proc_init_sharedbuf, ((0 as i32)) != 0);
        (*(fl)).proc_init_sharedbuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_buf);
    }
    return err;
    0 as i32
}

// source line 3120
unsafe extern "C" fn fastrpc_init_create_process(mut fl: *mut fastrpc_user, mut argp: *mut u8) -> i32 {
    let mut init: fastrpc_init_create = core::mem::zeroed::<fastrpc_init_create>();
    let mut args: [fastrpc_invoke_args; 6] = core::mem::zeroed::<[fastrpc_invoke_args; 6]>();
    let mut ioctl: fastrpc_enhanced_invoke = core::mem::zeroed::<fastrpc_enhanced_invoke>();
    let mut pages: [fastrpc_phy_page; 4] = core::mem::zeroed::<[fastrpc_phy_page; 4]>();
    let mut configmap: *mut fastrpc_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_map);
    let mut imem: *mut fastrpc_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_buf);
    let mut sctx: *mut fastrpc_pool_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_pool_ctx);
    let mut memlen: i32 = 0 as i32;
    let mut err: i32 = 0 as i32;
    let mut user_fd: i32 = 0 as i32;
    let mut user_size: i32 = 0 as i32;
    let mut file: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut inbuf: __anon_rec_2c86cf5bd97e = core::mem::zeroed::<__anon_rec_2c86cf5bd97e>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut __UNIQUE_ID_x__1008: i32 = 0 as i32;
    let mut __UNIQUE_ID_y__1009: i32 = 0 as i32;
    '__lbl_err_out: {
        '__lbl_err_alloc: {
            '__lbl_err_invoke: {
                args = { let mut __init: [fastrpc_invoke_args; 6] = core::mem::zeroed();
__init };
                pages = { let mut __init: [fastrpc_phy_page; 4] = core::mem::zeroed();
__init };
                configmap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_map);
                imem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_buf);
                sctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_pool_ctx);
                err = (0 as i32);
                user_fd = ((*(fl)).config).user_fd;
                user_size = ((*(fl)).config).user_size;
                file = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                if (copy_from_user((((((&raw mut (init))) as *mut fastrpc_init_create)) as *mut core::ffi::c_void), ((argp) as *const core::ffi::c_void), (24u64))) != 0 {
                    return ((14 as i32)).wrapping_neg();
                }
                if (((init).filelen) > ((((5242880 as i32)) as u32))) {
                    return ((22 as i32)).wrapping_neg();
                }
                if ((atomic_cmpxchg((((&raw mut (*(fl)).state)) as *mut atomic_t), (0 as i32), (1 as i32))) != ((0 as i32))) {
                    return ((114 as i32)).wrapping_neg();
                }
                if (((init).filefd) <= ((0 as i32))) {
                    if (((!(((init).filelen) != 0))) || ((!(((init).file) != 0)))) {
                        (init).file = (0 as u64);
                        (init).filelen = (0 as u32);
                    } else {
                        file = { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((init).filelen) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((init).filelen) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } };
                        if (!(!(file).is_null())) {
                            err = ((12 as i32)).wrapping_neg();
                            break '__lbl_err_out;
                        }
                        if (copy_from_user(file, (((((init).file) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((init).filelen) as u64))) != 0 {
                            err = ((14 as i32)).wrapping_neg();
                            { {
}
_dev_err((((*((*(fl)).cctx)).dev) as *const device), ((b"copy_from_user failed for shell file\n\0".as_ptr()) as *const u8));
 };
                            break '__lbl_err_out;
                        }
                    }
                }
                if (((*(get_current())).tgid) != ((*(fl)).tgid)) {
                    (*(fl)).untrusted_process = ((1 as i32)) != 0;
                }
                if ((((init).attrs) & ((((8 as i32)) as u32)))) != 0 {
                    (*(fl)).is_unsigned_pd = ((1 as i32)) != 0;
                }
                { let __lp = ((&raw mut (init).attrs)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((131072 as i32)))) as u32))); *__lp = __nv; __nv };
                if is_session_rejected(fl, (*(fl)).is_unsigned_pd) {
                    err = ((13 as i32)).wrapping_neg();
                    break '__lbl_err_out;
                }
                if (((!((*(fl)).untrusted_process))) && (((((*(fl)).is_unsigned_pd) as i32)) != 0)) {
                    { let __lp = ((&raw mut (init).attrs)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((131072 as i32)) as u32))); *__lp = __nv; __nv };
                }
                if ((((((*(fl)).is_unsigned_pd) as i32)) != 0) && (((((*((*(fl)).cctx)).smmucb_pool) as i32)) != 0)) {
                    (*(fl)).pd_type = (((9 as i32)) as u32);
                }
                sctx = fastrpc_session_alloc(fl, ((0 as i32)) != 0);
                if (!(!(sctx).is_null())) {
                    { {
}
_dev_err((((*((*(fl)).cctx)).dev) as *const device), ((b"No session available\n\0".as_ptr()) as *const u8));
 };
                    err = ((16 as i32)).wrapping_neg();
                    break '__lbl_err_out;
                }
                (*(fl)).sctx = sctx;
                fastrpc_check_privileged_process(fl, (((&raw mut (init))) as *mut fastrpc_init_create));
                (inbuf).pgid = (*(fl)).tgid_frpc;
                (inbuf).namelen = ((((strlen((((((&raw mut (*(get_current())).comm)) as *mut u8)) as *const u8))).wrapping_add((((1 as i32)) as u64)))) as u32);
                (inbuf).filelen = (init).filelen;
                (inbuf).pageslen = (((1 as i32)) as u32);
                (inbuf).attrs = (init).attrs;
                (inbuf).siglen = (init).siglen;
                if (((*(fl)).pd_type) == ((0 as u32))) {
                    (*(fl)).pd_type = (((7 as i32)) as u32);
                }
                if ((((user_fd) != (((1 as i32)).wrapping_neg()))) && (((user_size) > ((0 as i32))))) {
                    mutex_lock((((&raw mut (*(fl)).map_mutex)) as *mut mutex));
                    err = fastrpc_map_create(fl, user_fd, (0 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf), ((user_size) as u64), (0 as u32), (0 as i32), (((&raw mut (configmap))) as *mut *mut fastrpc_map), ((1 as i32)) != 0);
                    mutex_unlock((((&raw mut (*(fl)).map_mutex)) as *mut mutex));
                    if (err) != 0 {
                        break '__lbl_err_out;
                    }
                    (inbuf).pageslen = (((2 as i32)) as u32);
                    ((*((((&raw mut (pages))) as *mut fastrpc_phy_page)).wrapping_offset(((1 as i32)) as isize))).addr = (*(configmap)).phys;
                    ((*((((&raw mut (pages))) as *mut fastrpc_phy_page)).wrapping_offset(((1 as i32)) as isize))).size = (*(configmap)).size;
                }
                fastrpc_alloc_rootheap_buf((*(fl)).cctx, (((&raw mut (pages))) as *mut fastrpc_phy_page), (((&raw mut (inbuf).pageslen)) as *mut u32));
                fastrpc_pack_root_sharedpage(fl, (((&raw mut (pages))) as *mut fastrpc_phy_page), (((&raw mut (inbuf).pageslen)) as *mut u32));
                memlen = (((({ let mut __UNIQUE_ID_x__1008: i32 = (5242880 as i32);
let mut __UNIQUE_ID_y__1009: i32 = (((((init).filelen) as i32)).wrapping_mul((4 as i32)));
{
    {
    }
}
(if ((__UNIQUE_ID_x__1008) > (__UNIQUE_ID_y__1009)) { __UNIQUE_ID_x__1008 } else { __UNIQUE_ID_y__1009 }) }).wrapping_add((1048575 as i32)))) & ((!((1048575 as i32)))));
                err = fastrpc_smmu_buf_alloc(fl, ((memlen) as u64), (((2 as i32)) as u32), (((&raw mut (imem))) as *mut *mut fastrpc_buf));
                if (err) != 0 {
                    break '__lbl_err_alloc;
                }
                (*(fl)).init_mem = imem;
                ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((0 as i32)) as isize))).ptr = (((((&raw mut (inbuf))) as *mut __anon_rec_2c86cf5bd97e)) as u64);
                ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((0 as i32)) as isize))).length = (24u64);
                ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((0 as i32)) as isize))).fd = ((1 as i32)).wrapping_neg();
                ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((1 as i32)) as isize))).ptr = (((((&raw mut (*(get_current())).comm)) as *mut u8)) as u64);
                ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((1 as i32)) as isize))).length = (((inbuf).namelen) as u64);
                ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((1 as i32)) as isize))).fd = ((1 as i32)).wrapping_neg();
                ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((2 as i32)) as isize))).ptr = (if !(file).is_null() { ((file) as u64) } else { (init).file });
                ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((2 as i32)) as isize))).length = (((inbuf).filelen) as u64);
                ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((2 as i32)) as isize))).fd = (init).filefd;
                ((*((((&raw mut (pages))) as *mut fastrpc_phy_page)).wrapping_offset(((0 as i32)) as isize))).addr = (*(imem)).phys;
                ((*((((&raw mut (pages))) as *mut fastrpc_phy_page)).wrapping_offset(((0 as i32)) as isize))).size = (*(imem)).size;
                ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((3 as i32)) as isize))).ptr = (((((&raw mut (pages))) as *mut fastrpc_phy_page)) as u64);
                ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((3 as i32)) as isize))).length = (((((inbuf).pageslen) as u64)).wrapping_mul((16u64)));
                ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((3 as i32)) as isize))).fd = ((1 as i32)).wrapping_neg();
                ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((4 as i32)) as isize))).ptr = (((((&raw mut (inbuf).attrs)) as *mut u32)) as u64);
                ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((4 as i32)) as isize))).length = (4u64);
                ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((4 as i32)) as isize))).fd = ((1 as i32)).wrapping_neg();
                ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((5 as i32)) as isize))).ptr = (((((&raw mut (inbuf).siglen)) as *mut u32)) as u64);
                ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((5 as i32)) as isize))).length = (4u64);
                ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((5 as i32)) as isize))).fd = ((1 as i32)).wrapping_neg();
                ((ioctl).inv).handle = (((1 as i32)) as u32);
                ((ioctl).inv).sc = (((100925440 as i32)) as u32);
                if ((init).attrs) != 0 {
                    ((ioctl).inv).sc = (((117702656 as i32)) as u32);
                }
                ((ioctl).inv).args = (((((&raw mut (args))) as *mut fastrpc_invoke_args)) as u64);
                err = fastrpc_internal_invoke(fl, (((1 as i32)) as u32), (((&raw mut (ioctl))) as *mut fastrpc_enhanced_invoke));
                if (err) != 0 {
                    break '__lbl_err_invoke;
                }
                if (((*((*(fl)).cctx)).domain_id) == ((3 as i32))) {
                    fastrpc_create_persistent_headers(fl);
                }
                fastrpc_create_session_debugfs(fl);
                if !((*(fl)).proc_init_sharedbuf).is_null() {
                    fastrpc_buf_free((*(fl)).proc_init_sharedbuf, ((0 as i32)) != 0);
                    (*(fl)).proc_init_sharedbuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_buf);
                }
                kfree(((file) as *const core::ffi::c_void));
                return (0 as i32);
            } // label: err_invoke
            spin_lock((((&raw mut (*(fl)).lock)) as *mut spinlock));
            (*(fl)).init_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_buf);
            spin_unlock((((&raw mut (*(fl)).lock)) as *mut spinlock));
            fastrpc_buf_free(imem, ((0 as i32)) != 0);
        } // label: err_alloc
        if !((*(fl)).proc_init_sharedbuf).is_null() {
            fastrpc_buf_free((*(fl)).proc_init_sharedbuf, ((0 as i32)) != 0);
            (*(fl)).proc_init_sharedbuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_buf);
        }
        if !(configmap).is_null() {
            mutex_lock((((&raw mut (*(fl)).map_mutex)) as *mut mutex));
            fastrpc_map_put(configmap);
            mutex_unlock((((&raw mut (*(fl)).map_mutex)) as *mut mutex));
        }
    } // label: err_out
    kfree(((file) as *const core::ffi::c_void));
    atomic_set((((&raw mut (*(fl)).state)) as *mut atomic_t), (0 as i32));
    return err;
    0 as i32
}

// source line 3334
unsafe extern "C" fn fastrpc_context_list_free(mut fl: *mut fastrpc_user) {
    let mut ctx: *mut fastrpc_invoke_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_invoke_ctx);
    let mut n: *mut fastrpc_invoke_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_invoke_ctx);
    {
        { { let __v: *mut fastrpc_invoke_ctx = { {
}
((((((((*((((&raw mut (*(fl)).interrupted)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_invoke_ctx) }; ctx = __v; __v }; { let __v: *mut fastrpc_invoke_ctx = { {
}
(((((((((*(ctx)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_invoke_ctx) }; n = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut fastrpc_invoke_ctx = n; ctx = __v; __v }; { let __v: *mut fastrpc_invoke_ctx = { {
}
(((((((((*(n)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_invoke_ctx) }; n = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(ctx)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(fl)).interrupted)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            spin_lock((((&raw mut (*(fl)).lock)) as *mut spinlock));
            list_del((((&raw mut (*(ctx)).node)) as *mut list_head));
            spin_unlock((((&raw mut (*(fl)).lock)) as *mut spinlock));
            fastrpc_context_put(ctx);
        }
    }
    {
        { { let __v: *mut fastrpc_invoke_ctx = { {
}
((((((((*((((&raw mut (*(fl)).pending)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_invoke_ctx) }; ctx = __v; __v }; { let __v: *mut fastrpc_invoke_ctx = { {
}
(((((((((*(ctx)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_invoke_ctx) }; n = __v; __v } };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut fastrpc_invoke_ctx = n; ctx = __v; __v }; { let __v: *mut fastrpc_invoke_ctx = { {
}
(((((((((*(n)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_invoke_ctx) }; n = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(ctx)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(fl)).pending)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            spin_lock((((&raw mut (*(fl)).lock)) as *mut spinlock));
            list_del((((&raw mut (*(ctx)).node)) as *mut list_head));
            spin_unlock((((&raw mut (*(fl)).lock)) as *mut spinlock));
            fastrpc_context_put(ctx);
        }
    }
}

// source line 3353
unsafe extern "C" fn fastrpc_release_current_dsp_process(mut fl: *mut fastrpc_user) -> i32 {
    let mut args: [fastrpc_invoke_args; 1] = core::mem::zeroed::<[fastrpc_invoke_args; 1]>();
    let mut ioctl: fastrpc_enhanced_invoke = core::mem::zeroed::<fastrpc_enhanced_invoke>();
    let mut tgid: i32 = (0 as i32);
    tgid = (*(fl)).tgid_frpc;
    ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((0 as i32)) as isize))).ptr = (((((&raw mut (tgid))) as *mut i32)) as u64);
    ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((0 as i32)) as isize))).length = (4u64);
    ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((0 as i32)) as isize))).fd = ((1 as i32)).wrapping_neg();
    ((ioctl).inv).handle = (((1 as i32)) as u32);
    ((ioctl).inv).sc = (((16842752 as i32)) as u32);
    ((ioctl).inv).args = (((((&raw mut (args))) as *mut fastrpc_invoke_args)) as u64);
    return fastrpc_internal_invoke(fl, (((2 as i32)) as u32), (((&raw mut (ioctl))) as *mut fastrpc_enhanced_invoke));
}

// source line 3375
#[inline(always)]
unsafe extern "C" fn fastrpc_channel_update_invoke_cnt(mut cctx: *mut fastrpc_channel_ctx, mut incr: bool) {
    if incr {
        { let __lp = ((&raw mut (*(cctx)).invoke_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    } else {
        { let __lp = ((&raw mut (*(cctx)).invoke_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        if (((*(cctx)).invoke_cnt) == ((0 as u32))) {
            __wake_up((((&raw mut (*(cctx)).ssr_wait_queue)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        }
    }
}

// source line 3388
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fastrpc_free_user(mut fl: *mut fastrpc_user) {
    let mut map: *mut fastrpc_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_map);
    let mut m: *mut fastrpc_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_map);
    fastrpc_context_list_free(fl);
    if !((*(fl)).init_mem).is_null() {
        fastrpc_buf_free((*(fl)).init_mem, ((0 as i32)) != 0);
        (*(fl)).init_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_buf);
    }
    mutex_lock((((&raw mut (*(fl)).remote_map_mutex)) as *mut mutex));
    mutex_lock((((&raw mut (*(fl)).map_mutex)) as *mut mutex));
    {
        { { let __v: *mut fastrpc_map = { {
}
((((((((*((((&raw mut (*(fl)).maps)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_map) }; map = __v; __v }; { let __v: *mut fastrpc_map = { {
}
(((((((((*(map)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_map) }; m = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut fastrpc_map = m; map = __v; __v }; { let __v: *mut fastrpc_map = { {
}
(((((((((*(m)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_map) }; m = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(map)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(fl)).maps)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            __fastrpc_free_map(map);
        }
    }
    mutex_unlock((((&raw mut (*(fl)).map_mutex)) as *mut mutex));
    mutex_unlock((((&raw mut (*(fl)).remote_map_mutex)) as *mut mutex));
    fastrpc_buf_list_free(fl, (((&raw mut (*(fl)).mmaps)) as *mut list_head), ((0 as i32)) != 0);
    if !((*(fl)).pers_hdr_buf).is_null() {
        fastrpc_buf_free((*(fl)).pers_hdr_buf, ((0 as i32)) != 0);
        (*(fl)).pers_hdr_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_buf);
    }
    if !((*(fl)).hdr_bufs).is_null() {
        kfree((((*(fl)).hdr_bufs) as *const core::ffi::c_void));
        (*(fl)).hdr_bufs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_buf);
    }
    fastrpc_buf_list_free(fl, (((&raw mut (*(fl)).cached_bufs)) as *mut list_head), ((1 as i32)) != 0);
    return;
}

// source line 3430
unsafe extern "C" fn fastrpc_user_release(mut r#ref: *mut kref) {
    let mut fl: *mut fastrpc_user = { {
}
(((((((r#ref) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((540 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_user) };
    fastrpc_user_obj_free(fl);
}

// source line 3438
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fastrpc_file_get(mut fl: *mut fastrpc_user) -> i32 {
    return (if (kref_get_unless_zero((((&raw mut (*(fl)).refcount)) as *mut kref))) != 0 { (0 as i32) } else { ((2 as i32)).wrapping_neg() });
}

// source line 3443
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fastrpc_file_put(mut fl: *mut fastrpc_user, mut worker: bool) {
    let mut kref: *mut kref = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kref);
    let mut old: u32 = 0 as u32;
    let mut new_val: u32 = 0 as u32;
    let mut val: u32 = 0 as u32;
    '__lbl_schedule_work: {
        if worker {
            kref = (((&raw mut (*(fl)).refcount)) as *mut kref);
            val = ((atomic_read((((((&raw mut ((*(kref)).refcount).refs)) as *mut atomic_t)) as *const atomic_t))) as u32);
            if ((((val) > ((((1 as i32)) as u32)))) && (core::hint::likely(((val) != ((!((0 as u32)))))))) {
                {
                    '__kf_loop_1: loop {
                        new_val = ((val).wrapping_sub((((1 as i32)) as u32)));
                        if ((val) == ((((1 as i32)) as u32))) {
                            break '__lbl_schedule_work;
                        }
                        old = ((atomic_cmpxchg_release((((&raw mut ((*(kref)).refcount).refs)) as *mut atomic_t), ((val) as i32), ((new_val) as i32))) as u32);
                        if ((old) == (val)) {
                            break '__kf_loop_1;
                        }
                        val = old;
                    }
                }
            } else {
                if ((val) == ((((1 as i32)) as u32))) {
                    break '__lbl_schedule_work;
                }
            }
        } else {
            kref_put((((&raw mut (*(fl)).refcount)) as *mut kref), Some(fastrpc_user_release));
        }
        return;
    } // label: schedule_work
    schedule_work((((&raw mut (*(fl)).put_work)) as *mut work_struct));
}

// source line 3482
unsafe extern "C" fn fastrpc_file_put_worker(mut work: *mut work_struct) {
    let mut fl: *mut fastrpc_user = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((544 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_user) };
    fastrpc_file_put(fl, ((0 as i32)) != 0);
}

// source line 3501
unsafe extern "C" fn fastrpc_user_obj_free(mut fl: *mut fastrpc_user) {
    let mut cctx: *mut fastrpc_channel_ctx = (*(fl)).cctx;
    let mut frpc_drv: *mut fastrpc_driver = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_driver);
    let mut d: *mut fastrpc_driver = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_driver);
    let mut buf: *mut fastrpc_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_buf);
    let mut b: *mut fastrpc_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_buf);
    let mut i: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    let mut irq_flags: u64 = 0 as u64;
    let mut locked: bool = ((0 as i32)) != 0;
    let mut is_driver_registered: bool = ((0 as i32)) != 0;
    let mut glock: *mut spinlock = (((&raw mut (g_frpc).glock)) as *mut spinlock);
    let mut err: i32 = (0 as i32);
    let mut inotif: *mut fastrpc_notif_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_notif_rsp);
    let mut n1: *mut fastrpc_notif_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_notif_rsp);
    {
        {
            (1 as i32);
            irq_flags = _raw_spin_lock_irqsave(spinlock_check(glock));
        }
        {
        }
        {
        }
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cctx)).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if (atomic_read((((((&raw mut (*(cctx)).teardown)) as *mut atomic_t)) as *const atomic_t))) != 0 {
        spin_unlock_irqrestore((((&raw mut (*(cctx)).lock)) as *mut spinlock), flags);
        spin_unlock_irqrestore(glock, irq_flags);
        wait_for_completion((((&raw mut (*(cctx)).ssr_complete)) as *mut completion));
        {
            {
                (1 as i32);
                irq_flags = _raw_spin_lock_irqsave(spinlock_check(glock));
            }
            {
            }
            {
            }
        }
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cctx)).lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
    } else {
        fastrpc_channel_update_invoke_cnt(cctx, ((1 as i32)) != 0);
    }
    if !((*(fl)).device).is_null() {
        (*((*(fl)).device)).dev_close = ((1 as i32)) != 0;
        (*((*(fl)).device)).fl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_user);
    }
    atomic_set((((&raw mut (*(fl)).state)) as *mut atomic_t), (3 as i32));
    {
        { { let __v: *mut fastrpc_driver = { {
}
((((((((*((((&raw mut (*(fl)).fastrpc_drivers)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_driver) }; frpc_drv = __v; __v }; { let __v: *mut fastrpc_driver = { {
}
(((((((((*(frpc_drv)).hn).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_driver) }; d = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut fastrpc_driver = d; frpc_drv = __v; __v }; { let __v: *mut fastrpc_driver = { {
}
(((((((((*(d)).hn).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_driver) }; d = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(frpc_drv)).hn)) as *mut list_head)) as *const list_head), (((((&raw mut (*(fl)).fastrpc_drivers)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            list_del((((&raw mut (*(frpc_drv)).hn)) as *mut list_head));
            if ((*(frpc_drv)).callback).is_some() {
                spin_unlock_irqrestore((((&raw mut (*(cctx)).lock)) as *mut spinlock), flags);
                spin_unlock_irqrestore(glock, irq_flags);
                (((*(frpc_drv)).callback).unwrap_unchecked())((*(fl)).device, (0 as u32));
                {
                    {
                        (1 as i32);
                        irq_flags = _raw_spin_lock_irqsave(spinlock_check(glock));
                    }
                    {
                    }
                    {
                    }
                }
                {
                    {
                        (1 as i32);
                        flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cctx)).lock)) as *mut spinlock)));
                    }
                    {
                    }
                    {
                    }
                }
            }
            is_driver_registered = ((1 as i32)) != 0;
        }
    }
    spin_unlock_irqrestore((((&raw mut (*(cctx)).lock)) as *mut spinlock), flags);
    spin_unlock_irqrestore(glock, irq_flags);
    if (!(is_driver_registered)) {
        kfree((((*(fl)).device) as *const core::ffi::c_void));
    }
    if !((*(fl)).spd).is_null() {
        atomic_set((((&raw mut (*((*(fl)).spd)).is_attached)) as *mut atomic_t), (0 as i32));
    }
    err = fastrpc_release_current_dsp_process(fl);
    if ((err) == (((110 as i32)).wrapping_neg())) {
        { {
}
_printk(((b"\x013%s failed with err %d for process %s fl->tgid %d fl->tgid_frpc %d\n\0".as_ptr()) as *const u8), ((b"fastrpc_user_obj_free\0".as_ptr()) as *const u8), err, (((&raw mut (*(get_current())).comm)) as *mut u8), (*(fl)).tgid, (*(fl)).tgid_frpc) };
        {
            {
                __kabi_asm_frpc_adsprpc_fastrpc_1();
                {
                    {
                    }
                    core::hint::unreachable_unchecked();
                }
            }
        }
    }
    atomic_set((((&raw mut (*(fl)).state)) as *mut atomic_t), (4 as i32));
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cctx)).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    locked = ((1 as i32)) != 0;
    if (*(fl)).is_dma_invoke_pend {
        spin_unlock_irqrestore((((&raw mut (*(cctx)).lock)) as *mut spinlock), flags);
        wait_for_completion((((&raw mut (*(fl)).dma_invoke)) as *mut completion));
        locked = ((0 as i32)) != 0;
    }
    if locked {
        spin_unlock_irqrestore((((&raw mut (*(cctx)).lock)) as *mut spinlock), flags);
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cctx)).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    list_del((((&raw mut (*(fl)).user)) as *mut list_head));
    spin_unlock_irqrestore((((&raw mut (*(cctx)).lock)) as *mut spinlock), flags);
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut ((*(fl)).proc_state_notif).nqlock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    atomic_add((1 as i32), (((&raw mut ((*(fl)).proc_state_notif).notif_queue_count)) as *mut atomic_t));
    __wake_up((((&raw mut ((*(fl)).proc_state_notif).notif_wait_queue)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    {
        { { let __v: *mut fastrpc_notif_rsp = { {
}
((((((((*((((&raw mut (*(fl)).notif_queue)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_notif_rsp) }; inotif = __v; __v }; { let __v: *mut fastrpc_notif_rsp = { {
}
(((((((((*(inotif)).notifn).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_notif_rsp) }; n1 = __v; __v } };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut fastrpc_notif_rsp = n1; inotif = __v; __v }; { let __v: *mut fastrpc_notif_rsp = { {
}
(((((((((*(n1)).notifn).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_notif_rsp) }; n1 = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(inotif)).notifn)) as *mut list_head)) as *const list_head), (((((&raw mut (*(fl)).notif_queue)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            list_del_init((((&raw mut (*(inotif)).notifn)) as *mut list_head));
            atomic_sub((1 as i32), (((&raw mut ((*(fl)).proc_state_notif).notif_queue_count)) as *mut atomic_t));
            kfree(((inotif) as *const core::ffi::c_void));
        }
    }
    spin_unlock_irqrestore((((&raw mut ((*(fl)).proc_state_notif).nqlock)) as *mut spinlock), flags);
    if (((*(fl)).tgid_frpc) != (((1 as i32)).wrapping_neg())) {
        ida_free((((&raw mut (*(cctx)).tgid_frpc_ida)) as *mut ida), (((((*(fl)).tgid_frpc).wrapping_sub((((*(cctx)).domain_id).wrapping_mul((1000 as i32)))))) as u32));
    }
    (*(fl)).is_dma_invoke_pend = ((0 as i32)) != 0;
    fastrpc_free_user(fl);
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cctx)).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    {
        { { let __v: *mut fastrpc_buf = { {
}
((((((((*((((&raw mut (*(cctx)).gmaps)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_buf) }; buf = __v; __v }; { let __v: *mut fastrpc_buf = { {
}
(((((((((*(buf)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_buf) }; b = __v; __v } };
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { { let __v: *mut fastrpc_buf = b; buf = __v; __v }; { let __v: *mut fastrpc_buf = { {
}
(((((((((*(b)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_buf) }; b = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(buf)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(cctx)).gmaps)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
            if (((*(buf)).fl) == (fl)) {
                (*(buf)).fl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_user);
            }
        }
    }
    spin_unlock_irqrestore((((&raw mut (*(cctx)).lock)) as *mut spinlock), flags);
    if ((((*(fl)).qos_request) != 0) && (!((*(fl)).dev_pm_qos_req).is_null())) {
        {
            i = (0 as i32);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(cctx)).lowest_capacity_core_count))) { break '__kf_loop_4; }
                if (!((dev_pm_qos_request_active((((((*(fl)).dev_pm_qos_req).wrapping_offset((i) as isize))) as *mut dev_pm_qos_request))) != 0)) {
                    continue '__kf_loop_4;
                }
                dev_pm_qos_remove_request((((((*(fl)).dev_pm_qos_req).wrapping_offset((i) as isize))) as *mut dev_pm_qos_request));
            }
        }
    }
    kfree((((*(fl)).dev_pm_qos_req) as *const core::ffi::c_void));
    fastrpc_pm_relax(fl, (((*(cctx)).secure) as u32));
    if !((*(fl)).sctx).is_null() {
        fastrpc_session_free(cctx, (*(fl)).sctx);
    }
    if !((*(fl)).secsctx).is_null() {
        fastrpc_session_free(cctx, (*(fl)).secsctx);
    }
    {
        {
            (1 as i32);
            irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(fl)).dspsignals_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_5: bool = true;
        '__kf_loop_5: loop {
            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_5; }
            kfree((((*((((&raw mut (*(fl)).signal_groups)) as *mut *mut fastrpc_dspsignal)).wrapping_offset((i) as isize))) as *const core::ffi::c_void));
        }
    }
    spin_unlock_irqrestore((((&raw mut (*(fl)).dspsignals_lock)) as *mut spinlock), irq_flags);
    debugfs_remove((*(fl)).debugfs_file);
    mutex_destroy((((&raw mut (*(fl)).signal_create_mutex)) as *mut mutex));
    mutex_destroy((((&raw mut (*(fl)).remote_map_mutex)) as *mut mutex));
    mutex_destroy((((&raw mut (*(fl)).map_mutex)) as *mut mutex));
    mutex_destroy((((&raw mut (*(fl)).pm_qos_mutex)) as *mut mutex));
    {
        {
            (1 as i32);
            irq_flags = _raw_spin_lock_irqsave(spinlock_check(glock));
        }
        {
        }
        {
        }
    }
    kfree(((fl) as *const core::ffi::c_void));
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cctx)).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    fastrpc_channel_update_invoke_cnt(cctx, ((0 as i32)) != 0);
    spin_unlock_irqrestore((((&raw mut (*(cctx)).lock)) as *mut spinlock), flags);
    fastrpc_channel_ctx_put(cctx);
    spin_unlock_irqrestore(glock, irq_flags);
}

// source line 3658
unsafe extern "C" fn fastrpc_device_release(mut inode: *mut inode, mut file: *mut file) -> i32 {
    let mut fl: *mut fastrpc_user = (((*(file)).private_data) as *mut fastrpc_user);
    fastrpc_file_put(fl, ((0 as i32)) != 0);
    (*(file)).private_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    return (0 as i32);
}

// source line 3667
unsafe extern "C" fn fastrpc_device_open(mut inode: *mut inode, mut filp: *mut file) -> i32 {
    let mut cctx: *mut fastrpc_channel_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_channel_ctx);
    let mut fdevice: *mut fastrpc_device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_device_node);
    let mut fl: *mut fastrpc_user = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_user);
    let mut flags: u64 = 0 as u64;
    let mut err: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__6: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__7: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__1: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__2: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__3: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__4: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__5: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_error: {
        fl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_user);
        fdevice = { {
}
((((((*(filp)).private_data) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_device_node) };
        cctx = (*(fdevice)).cctx;
        if (atomic_read((((((&raw mut (*(cctx)).teardown)) as *mut atomic_t)) as *const atomic_t))) != 0 {
            return ((32 as i32)).wrapping_neg();
        }
        fl = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((576u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((576u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut fastrpc_user);
        if (!(!(fl).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        fastrpc_channel_ctx_get(cctx);
        (*(filp)).private_data = ((fl) as *mut core::ffi::c_void);
        {
            spinlock_check((((&raw mut (*(fl)).lock)) as *mut spinlock));
            (*((((&raw mut (*(fl)).lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
        }
        {
            __mutex_init((((&raw mut (*(fl)).remote_map_mutex)) as *mut mutex), ((b"&fl->remote_map_mutex\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
        }
        {
            __mutex_init((((&raw mut (*(fl)).map_mutex)) as *mut mutex), ((b"&fl->map_mutex\0".as_ptr()) as *const u8), (((&raw mut (__key__1))) as *mut lock_class_key));
        }
        {
            spinlock_check((((&raw mut (*(fl)).dspsignals_lock)) as *mut spinlock));
            (*((((&raw mut (*(fl)).dspsignals_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
        }
        {
            __mutex_init((((&raw mut (*(fl)).signal_create_mutex)) as *mut mutex), ((b"&fl->signal_create_mutex\0".as_ptr()) as *const u8), (((&raw mut (__key__2))) as *mut lock_class_key));
        }
        {
            __mutex_init((((&raw mut (*(fl)).pm_qos_mutex)) as *mut mutex), ((b"&fl->pm_qos_mutex\0".as_ptr()) as *const u8), (((&raw mut (__key__3))) as *mut lock_class_key));
        }
        INIT_LIST_HEAD((((&raw mut (*(fl)).pending)) as *mut list_head));
        INIT_LIST_HEAD((((&raw mut (*(fl)).interrupted)) as *mut list_head));
        INIT_LIST_HEAD((((&raw mut (*(fl)).maps)) as *mut list_head));
        INIT_LIST_HEAD((((&raw mut (*(fl)).mmaps)) as *mut list_head));
        INIT_LIST_HEAD((((&raw mut (*(fl)).user)) as *mut list_head));
        INIT_LIST_HEAD((((&raw mut (*(fl)).cached_bufs)) as *mut list_head));
        INIT_LIST_HEAD((((&raw mut (*(fl)).notif_queue)) as *mut list_head));
        INIT_LIST_HEAD((((&raw mut (*(fl)).fastrpc_drivers)) as *mut list_head));
        {
            __init_waitqueue_head((((&raw mut ((*(fl)).proc_state_notif).notif_wait_queue)) as *mut wait_queue_head), ((b"&fl->proc_state_notif.notif_wait_queue\0".as_ptr()) as *const u8), (((&raw mut (__key__4))) as *mut lock_class_key));
        }
        {
            spinlock_check((((&raw mut ((*(fl)).proc_state_notif).nqlock)) as *mut spinlock));
            (*((((&raw mut ((*(fl)).proc_state_notif).nqlock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
        }
        init_completion((((&raw mut (*(fl)).dma_invoke)) as *mut completion));
        kref_init((((&raw mut (*(fl)).refcount)) as *mut kref));
        {
            {
                __init_work((((&raw mut (*(fl)).put_work)) as *mut work_struct), (0 as i32));
                (*((((&raw mut (*(fl)).put_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(fl)).put_work)) as *mut work_struct))).entry)) as *mut list_head));
                (*((((&raw mut (*(fl)).put_work)) as *mut work_struct))).func = Some(fastrpc_file_put_worker);
            }
        }
        (*(fl)).cctx = cctx;
        (*(fl)).tgid = (*(get_current())).tgid;
        (*(fl)).tgid_frpc = get_unique_hlos_process_id(cctx);
        if (((*(fl)).tgid_frpc) == (((1 as i32)).wrapping_neg())) {
            { {
}
_dev_err((((*(cctx)).dev) as *const device), ((b"too many fastrpc clients, max %u allowed\n\0".as_ptr()) as *const u8), (64 as i32));
 };
            err = ((87 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        {  };
        (*(fl)).is_secure_dev = (*(fdevice)).secure;
        (*(fl)).sessionid = (0 as i32);
        ((*(fl)).config).user_fd = ((1 as i32)).wrapping_neg();
        (*(fl)).pd_type = (0 as u32);
        (*(fl)).multi_session_support = ((0 as i32)) != 0;
        (*(fl)).set_session_info = ((0 as i32)) != 0;
        if ((*(cctx)).lowest_capacity_core_count) != 0 {
            (*(fl)).dev_pm_qos_req = (({ { let mut _res__6: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__7: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__6 = _kzalloc_noprof((((((*(cctx)).lowest_capacity_core_count) as u64)).wrapping_mul((72u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__6 = _kzalloc_noprof((((((*(cctx)).lowest_capacity_core_count) as u64)).wrapping_mul((72u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__6 } }) as *mut dev_pm_qos_request);
            if (!(!((*(fl)).dev_pm_qos_req).is_null())) {
                err = ((12 as i32)).wrapping_neg();
                break '__lbl_error;
            }
        }
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cctx)).lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        list_add_tail((((&raw mut (*(fl)).user)) as *mut list_head), (((&raw mut (*(cctx)).users)) as *mut list_head));
        spin_unlock_irqrestore((((&raw mut (*(cctx)).lock)) as *mut spinlock), flags);
        return (0 as i32);
    } // label: error
    mutex_destroy((((&raw mut (*(fl)).remote_map_mutex)) as *mut mutex));
    mutex_destroy((((&raw mut (*(fl)).map_mutex)) as *mut mutex));
    mutex_destroy((((&raw mut (*(fl)).signal_create_mutex)) as *mut mutex));
    kfree(((fl) as *const core::ffi::c_void));
    fastrpc_channel_ctx_put(cctx);
    return err;
    0 as i32
}

// source line 3751
unsafe extern "C" fn fastrpc_dmabuf_alloc(mut fl: *mut fastrpc_user, mut argp: *mut u8) -> i32 {
    let mut bp: fastrpc_alloc_dma_buf = core::mem::zeroed::<fastrpc_alloc_dma_buf>();
    let mut exp_info: dma_buf_export_info = { let mut __init: dma_buf_export_info = core::mem::zeroed();
__init.exp_name = ((b"frpc_adsprpc\0".as_ptr()) as *const u8);
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init };
    let mut buf: *mut fastrpc_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_buf);
    let mut err: i32 = 0 as i32;
    if (copy_from_user((((((&raw mut (bp))) as *mut fastrpc_alloc_dma_buf)) as *mut core::ffi::c_void), ((argp) as *const core::ffi::c_void), (16u64))) != 0 {
        return ((14 as i32)).wrapping_neg();
    }
    if (!(((bp).size) != 0)) {
        return ((14 as i32)).wrapping_neg();
    }
    if (!(!((*(fl)).sctx).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    err = fastrpc_smmu_buf_alloc(fl, (bp).size, (((3 as i32)) as u32), (((&raw mut (buf))) as *mut *mut fastrpc_buf));
    if (err) != 0 {
        return err;
    }
    (exp_info).ops = (((&raw const (fastrpc_dma_buf_ops))) as *const dma_buf_ops);
    (exp_info).size = (bp).size;
    (exp_info).flags = (2 as i32);
    (exp_info).r#priv = ((buf) as *mut core::ffi::c_void);
    (*(buf)).dmabuf = dma_buf_export((((((&raw mut (exp_info))) as *mut dma_buf_export_info)) as *const dma_buf_export_info));
    if __kforge_is_err((((*(buf)).dmabuf) as *const core::ffi::c_void)) {
        err = ((__kforge_ptr_err((((*(buf)).dmabuf) as *const core::ffi::c_void))) as i32);
        fastrpc_buf_free(buf, ((0 as i32)) != 0);
        return err;
    }
    (bp).fd = dma_buf_fd((*(buf)).dmabuf, (3 as i32));
    if (((bp).fd) < ((0 as i32))) {
        dma_buf_put((*(buf)).dmabuf);
        return ((22 as i32)).wrapping_neg();
    }
    if (copy_to_user(((argp) as *mut core::ffi::c_void), (((((&raw mut (bp))) as *mut fastrpc_alloc_dma_buf)) as *const core::ffi::c_void), (16u64))) != 0 {
        return ((14 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 3800
unsafe extern "C" fn fastrpc_send_cpuinfo_to_dsp(mut fl: *mut fastrpc_user) -> i32 {
    let mut err: i32 = (0 as i32);
    let mut cpuinfo: u64 = (0 as u64);
    let mut args: [fastrpc_invoke_args; 1] = core::mem::zeroed::<[fastrpc_invoke_args; 1]>();
    let mut ioctl: fastrpc_enhanced_invoke = core::mem::zeroed::<fastrpc_enhanced_invoke>();
    if (!(!(fl).is_null())) {
        return ((9 as i32)).wrapping_neg();
    }
    cpuinfo = (*((*(fl)).cctx)).cpuinfo_todsp;
    if (*((*(fl)).cctx)).cpuinfo_status {
        return (0 as i32);
    }
    ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((0 as i32)) as isize))).ptr = (((((&raw mut (cpuinfo))) as *mut u64)) as u64);
    ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((0 as i32)) as isize))).length = (8u64);
    ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((0 as i32)) as isize))).fd = ((1 as i32)).wrapping_neg();
    ((ioctl).inv).handle = (((2 as i32)) as u32);
    ((ioctl).inv).sc = (((16842752 as i32)) as u32);
    ((ioctl).inv).args = (((((&raw mut (args))) as *mut fastrpc_invoke_args)) as u64);
    err = fastrpc_internal_invoke(fl, (((1 as i32)) as u32), (((&raw mut (ioctl))) as *mut fastrpc_enhanced_invoke));
    if (!((err) != 0)) {
        (*((*(fl)).cctx)).cpuinfo_status = ((1 as i32)) != 0;
    }
    return err;
}

// source line 3831
unsafe extern "C" fn fastrpc_init_attach(mut fl: *mut fastrpc_user, mut pd: i32) -> i32 {
    let mut args: [fastrpc_invoke_args; 1] = core::mem::zeroed::<[fastrpc_invoke_args; 1]>();
    let mut ioctl: fastrpc_enhanced_invoke = core::mem::zeroed::<fastrpc_enhanced_invoke>();
    let mut sctx: *mut fastrpc_pool_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_pool_ctx);
    let mut err: i32 = 0 as i32;
    let mut tgid: i32 = (*(fl)).tgid_frpc;
    if (!((*(fl)).is_secure_dev)) {
        { {
}
_dev_err((((*((*(fl)).cctx)).dev) as *const device), ((b"untrusted app trying to attach to privileged DSP PD\n\0".as_ptr()) as *const u8));
 };
        return ((13 as i32)).wrapping_neg();
    }
    sctx = fastrpc_session_alloc(fl, ((0 as i32)) != 0);
    if (!(!(sctx).is_null())) {
        { {
}
_dev_err((((*((*(fl)).cctx)).dev) as *const device), ((b"No session available\n\0".as_ptr()) as *const u8));
 };
        return ((16 as i32)).wrapping_neg();
    }
    (*(fl)).sctx = sctx;
    if (((*(fl)).pd_type) == ((0 as u32))) {
        (*(fl)).pd_type = ((pd) as u32);
    }
    if ((pd) == ((3 as i32))) {
        if (((*((*(fl)).cctx)).domain_id) == ((0 as i32))) {
            (*(fl)).servloc_name = ((b"sensors_pdr_adsp\0".as_ptr()) as *mut u8);
        } else {
            if (((*((*(fl)).cctx)).domain_id) == ((2 as i32))) {
                (*(fl)).servloc_name = ((b"sensors_pdr_slpi\0".as_ptr()) as *mut u8);
            }
        }
        err = fastrpc_init_sensor_static_pd_status(fl);
        if (err) != 0 {
            return err;
        }
    }
    ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((0 as i32)) as isize))).ptr = (((((&raw mut (tgid))) as *mut i32)) as u64);
    ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((0 as i32)) as isize))).length = (4u64);
    ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((0 as i32)) as isize))).fd = ((1 as i32)).wrapping_neg();
    ((ioctl).inv).handle = (((1 as i32)) as u32);
    ((ioctl).inv).sc = (((65536 as i32)) as u32);
    ((ioctl).inv).args = (((((&raw mut (args))) as *mut fastrpc_invoke_args)) as u64);
    err = fastrpc_internal_invoke(fl, (((1 as i32)) as u32), (((&raw mut (ioctl))) as *mut fastrpc_enhanced_invoke));
    if (err) != 0 {
        return err;
    }
    fastrpc_create_session_debugfs(fl);
    return (0 as i32);
}

// source line 3888
unsafe extern "C" fn fastrpc_invoke(mut fl: *mut fastrpc_user, mut argp: *mut u8) -> i32 {
    let mut ioctl: fastrpc_enhanced_invoke = { let mut __init: fastrpc_enhanced_invoke = core::mem::zeroed();
__init };
    let mut inv: fastrpc_invoke = core::mem::zeroed::<fastrpc_invoke>();
    let mut err: i32 = 0 as i32;
    if (copy_from_user((((((&raw mut (inv))) as *mut fastrpc_invoke)) as *mut core::ffi::c_void), ((argp) as *const core::ffi::c_void), (16u64))) != 0 {
        return ((14 as i32)).wrapping_neg();
    }
    (ioctl).inv = inv;
    err = fastrpc_internal_invoke(fl, (0 as u32), (((&raw mut (ioctl))) as *mut fastrpc_enhanced_invoke));
    return err;
}

// source line 3904
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fastrpc_queue_pd_status(mut fl: *mut fastrpc_user, mut domain: i32, mut status: i32, mut sessionid: i32) {
    let mut notif_rsp: *mut fastrpc_notif_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_notif_rsp);
    let mut flags: u64 = 0 as u64;
    notif_rsp = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((32u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((32u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut fastrpc_notif_rsp);
    if (!(!(notif_rsp).is_null())) {
        { {
}
_dev_err((((*((*(fl)).cctx)).dev) as *const device), ((b"Allocation failed for notif\n\0".as_ptr()) as *const u8));
 };
        return;
    }
    (*(notif_rsp)).status = ((status) as u32);
    (*(notif_rsp)).domain = ((domain) as u32);
    (*(notif_rsp)).session = ((sessionid) as u32);
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut ((*(fl)).proc_state_notif).nqlock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    list_add_tail((((&raw mut (*(notif_rsp)).notifn)) as *mut list_head), (((&raw mut (*(fl)).notif_queue)) as *mut list_head));
    atomic_add((1 as i32), (((&raw mut ((*(fl)).proc_state_notif).notif_queue_count)) as *mut atomic_t));
    __wake_up((((&raw mut ((*(fl)).proc_state_notif).notif_wait_queue)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    spin_unlock_irqrestore((((&raw mut ((*(fl)).proc_state_notif).nqlock)) as *mut spinlock), flags);
}

// source line 3926
unsafe extern "C" fn fastrpc_notif_find_process(mut domain: i32, mut cctx: *mut fastrpc_channel_ctx, mut notif: *mut dsp_notif_rsp) {
    let mut is_process_found: bool = ((0 as i32)) != 0;
    let mut irq_flags: u64 = (0 as u64);
    let mut user: *mut fastrpc_user = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_user);
    let mut err: i32 = 0 as i32;
    {
        {
            (1 as i32);
            irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cctx)).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    {
        user = { {
}
((((((((*((((&raw mut (*(cctx)).users)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_user) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut fastrpc_user = { {
}
(((((((((*(user)).user).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_user) }; user = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(user)).user)) as *mut list_head)) as *const list_head), (((((&raw mut (*(cctx)).users)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(user)).tgid_frpc) == ((*(notif)).pid)) {
                err = fastrpc_file_get(user);
                if (err) != 0 {
                    { {
}
_dev_warn((((*(cctx)).dev) as *const device), ((b"Warning: %s: user-obj for fl (%pK) being released\n\0".as_ptr()) as *const u8), ((b"fastrpc_notif_find_process\0".as_ptr()) as *const u8), user);
 };
                    break '__kf_loop_1;
                }
                is_process_found = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    spin_unlock_irqrestore((((&raw mut (*(cctx)).lock)) as *mut spinlock), irq_flags);
    if (!(is_process_found)) {
        return;
    }
    fastrpc_queue_pd_status(user, domain, (((*(notif)).status) as i32), (*(user)).sessionid);
    fastrpc_file_put(user, ((1 as i32)) != 0);
}

// source line 3954
unsafe extern "C" fn fastrpc_wait_on_notif_queue(mut notif_rsp: *mut fastrpc_internal_notif_rsp, mut fl: *mut fastrpc_user) -> i32 {
    let mut err: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    let mut notif: *mut fastrpc_notif_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_notif_rsp);
    let mut inotif: *mut fastrpc_notif_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_notif_rsp);
    let mut n: *mut fastrpc_notif_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_notif_rsp);
    let mut __ret: i32 = 0 as i32;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                err = (0 as i32);
                notif = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_notif_rsp);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: read_notif_status
            1 => {
                err = { let mut __ret: i32 = (0 as i32);
{
    {
    }
}
if (!((atomic_read((((((&raw mut ((*(fl)).proc_state_notif).notif_queue_count)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
    __ret = (({ let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__1: i64 = 0 as i64;
let mut __int: i64 = 0 as i64;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__1 = (0 as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_201: loop {
        __int = prepare_to_wait_event((((&raw mut ((*(fl)).proc_state_notif).notif_wait_queue)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if (atomic_read((((((&raw mut ((*(fl)).proc_state_notif).notif_queue_count)) as *mut atomic_t)) as *const atomic_t))) != 0 {
            break '__kf_loop_201;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        schedule();
        if (atomic_read((((((&raw mut ((*(fl)).proc_state_notif).notif_queue_count)) as *mut atomic_t)) as *const atomic_t))) != 0 {
            break '__kf_loop_201;
        }
    }
}
finish_wait((((&raw mut ((*(fl)).proc_state_notif).notif_wait_queue)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__1 }) as i32);
}
__ret };
                if (err) != 0 {
                    return err;
                }
                if (*(fl)).exit_notif {
                    return ((14 as i32)).wrapping_neg();
                }
                {
                    {
                        (1 as i32);
                        flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut ((*(fl)).proc_state_notif).nqlock)) as *mut spinlock)));
                    }
                    {
                    }
                    {
                    }
                }
                {
                    { { let __v: *mut fastrpc_notif_rsp = { {
}
((((((((*((((&raw mut (*(fl)).notif_queue)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_notif_rsp) }; inotif = __v; __v }; { let __v: *mut fastrpc_notif_rsp = { {
}
(((((((((*(inotif)).notifn).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_notif_rsp) }; n = __v; __v } };
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut fastrpc_notif_rsp = n; inotif = __v; __v }; { let __v: *mut fastrpc_notif_rsp = { {
}
(((((((((*(n)).notifn).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_notif_rsp) }; n = __v; __v } }; }
                        if !((!((list_is_head((((((&raw mut (*(inotif)).notifn)) as *mut list_head)) as *const list_head), (((((&raw mut (*(fl)).notif_queue)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                        list_del((((&raw mut (*(inotif)).notifn)) as *mut list_head));
                        atomic_sub((1 as i32), (((&raw mut ((*(fl)).proc_state_notif).notif_queue_count)) as *mut atomic_t));
                        notif = inotif;
                        break '__kf_loop_1;
                    }
                }
                spin_unlock_irqrestore((((&raw mut ((*(fl)).proc_state_notif).nqlock)) as *mut spinlock), flags);
                if !(notif).is_null() {
                    (*(notif_rsp)).status = (*(notif)).status;
                    (*(notif_rsp)).domain = (*(notif)).domain;
                    (*(notif_rsp)).session = (*(notif)).session;
                } else {
                    { {
}
_dev_err((((*((*(fl)).cctx)).dev) as *const device), ((b"Invalid status notification response\n\0".as_ptr()) as *const u8));
 };
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                kfree(((notif) as *const core::ffi::c_void));
                return err;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 3992
unsafe extern "C" fn fastrpc_get_notif_response(mut notif: *mut fastrpc_internal_notif_rsp, mut param: *mut core::ffi::c_void, mut fl: *mut fastrpc_user) -> i32 {
    let mut err: i32 = (0 as i32);
    err = fastrpc_wait_on_notif_queue(notif, fl);
    if (err) != 0 {
        return err;
    }
    if (copy_to_user(param, ((notif) as *const core::ffi::c_void), (12u64))) != 0 {
        return ((14 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 4008
unsafe extern "C" fn fastrpc_manage_poll_mode(mut fl: *mut fastrpc_user, mut enable: u32, mut timeout: u32) -> i32 {
    let mut MAX_POLL_TIMEOUT_US: u32 = (((10000 as i32)) as u32);
    if (((((*((*(fl)).cctx)).domain_id) != ((3 as i32)))) || ((((((*(fl)).pd_type) != ((((7 as i32)) as u32)))) && ((((*(fl)).pd_type) != ((((9 as i32)) as u32))))))) {
        { {
}
_dev_err((((*((*(fl)).cctx)).dev) as *const device), ((b"poll mode only allowed for dynamic CDSP process\n\0".as_ptr()) as *const u8));
 };
        return ((1 as i32)).wrapping_neg();
    }
    if ((timeout) > (MAX_POLL_TIMEOUT_US)) {
        { {
}
_dev_err((((*((*(fl)).cctx)).dev) as *const device), ((b"poll timeout %u is greater than max allowed value %u\n\0".as_ptr()) as *const u8), timeout, MAX_POLL_TIMEOUT_US);
 };
        return ((74 as i32)).wrapping_neg();
    }
    spin_lock((((&raw mut (*(fl)).lock)) as *mut spinlock));
    if (enable) != 0 {
        (*(fl)).poll_mode = ((1 as i32)) != 0;
        (*(fl)).poll_timeout = timeout;
    } else {
        (*(fl)).poll_mode = ((0 as i32)) != 0;
        (*(fl)).poll_timeout = (0 as u32);
    }
    spin_unlock((((&raw mut (*(fl)).lock)) as *mut spinlock));
    { {
}
_dev_info((((*((*(fl)).cctx)).dev) as *const device), ((b"updated poll mode to %d, timeout %u\n\0".as_ptr()) as *const u8), enable, timeout);
 };
    return (0 as i32);
}

// source line 4035
unsafe extern "C" fn fastrpc_internal_control(mut fl: *mut fastrpc_user, mut cp: *mut fastrpc_internal_control) -> i32 {
    let mut err: i32 = (0 as i32);
    let mut cctx: *mut fastrpc_channel_ctx = (*(fl)).cctx;
    let mut latency: u32 = (0 as u32);
    let mut cpu: u32 = (0 as u32);
    let mut flags: u64 = (0 as u64);
    if (!(!(fl).is_null())) {
        return ((9 as i32)).wrapping_neg();
    }
    if (!(!(cp).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    match (((*(cp)).req) as i128) {
        1 => '__kf_sw_1: {
            if (((*(cp)).lp).enable) != 0 {
                latency = (*(cctx)).qos_latency;
            } else {
                latency = (((((2147483647 as u32)) as i32)) as u32);
            }
            if ((latency) == ((0 as u32))) {
                return ((22 as i32)).wrapping_neg();
            }
            if (!(((((*(cctx)).lowest_capacity_core_count) != 0) && (!((*(fl)).dev_pm_qos_req).is_null())))) {
                { {
}
_dev_err((((*((*(fl)).cctx)).dev) as *const device), ((b"Skipping PM QoS latency voting, core count: %u\n\0".as_ptr()) as *const u8), (*(cctx)).lowest_capacity_core_count);
 };
                return ((22 as i32)).wrapping_neg();
            }
            mutex_lock((((&raw mut (*(fl)).pm_qos_mutex)) as *mut mutex));
            {
                cpu = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = cpu; let __nv = (__old).wrapping_add(1); cpu = __nv; __old }; }
                    if !(((cpu) < ((*(cctx)).lowest_capacity_core_count))) { break '__kf_loop_2; }
                    if (!(((*(fl)).qos_request) != 0)) {
                        err = dev_pm_qos_add_request(get_cpu_device(cpu), (((((*(fl)).dev_pm_qos_req).wrapping_offset((cpu) as isize))) as *mut dev_pm_qos_request), (((1 as i32)) as u32), ((latency) as i32));
                    } else {
                        err = dev_pm_qos_update_request((((((*(fl)).dev_pm_qos_req).wrapping_offset((cpu) as isize))) as *mut dev_pm_qos_request), ((latency) as i32));
                    }
                    if ((err) < ((0 as i32))) {
                        { {
}
_dev_err((((*((*(fl)).cctx)).dev) as *const device), ((b"QoS with lat %u failed for CPU %d, err %d, req %d\n\0".as_ptr()) as *const u8), latency, cpu, err, (*(fl)).qos_request);
 };
                        break '__kf_loop_2;
                    }
                }
            }
            if ((err) >= ((0 as i32))) {
                (*(fl)).qos_request = (((1 as i32)) as u32);
                err = (0 as i32);
            }
            mutex_unlock((((&raw mut (*(fl)).pm_qos_mutex)) as *mut mutex));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            (*(fl)).sharedcb = (core::ptr::read_unaligned(((&raw mut (*((fastrpc_internal_control::__fld_ptr_smmu(((cp) as *mut fastrpc_internal_control))) as *mut fastrpc_ctrl_smmu)).sharedcb)) as *const u32)) != 0;
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            if (!((*(fl)).is_secure_dev)) {
                { {
}
_dev_err((((*((*(fl)).cctx)).dev) as *const device), ((b"PM voting not allowed for non-secure device node\0".as_ptr()) as *const u8));
 };
                err = ((1 as i32)).wrapping_neg();
                return err;
            }
            (*(fl)).wake_enable = core::ptr::read_unaligned(((&raw mut (*((fastrpc_internal_control::__fld_ptr_wp(((cp) as *mut fastrpc_internal_control))) as *mut fastrpc_ctrl_wakelock)).enable)) as *const u32);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            if (!(((*(fl)).wake_enable) != 0)) {
                return ((13 as i32)).wrapping_neg();
            }
            if ((core::ptr::read_unaligned(((&raw mut (*((fastrpc_internal_control::__fld_ptr_pm(((cp) as *mut fastrpc_internal_control))) as *mut fastrpc_ctrl_pm)).timeout)) as *const u32)) > ((((50 as i32)) as u32))) {
                (*(fl)).ws_timeout = (((50 as i32)) as u32);
            } else {
                (*(fl)).ws_timeout = core::ptr::read_unaligned(((&raw mut (*((fastrpc_internal_control::__fld_ptr_pm(((cp) as *mut fastrpc_internal_control))) as *mut fastrpc_ctrl_pm)).timeout)) as *const u32);
            }
            mutex_lock((((&raw mut (*(cctx)).wake_mutex)) as *mut mutex));
            fastrpc_pm_awake(fl, (((*((*(fl)).cctx)).secure) as u32));
            mutex_unlock((((&raw mut (*(cctx)).wake_mutex)) as *mut mutex));
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            err = fastrpc_release_current_dsp_process(fl);
            if (!((err) != 0)) {
                fastrpc_queue_pd_status(fl, (*((*(fl)).cctx)).domain_id, (2 as i32), (*(fl)).sessionid);
            }
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            err = fastrpc_manage_poll_mode(fl, ((*(cp)).lp).enable, ((*(cp)).lp).latency);
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            (*(fl)).exit_notif = ((1 as i32)) != 0;
            {
                {
                    (1 as i32);
                    flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut ((*(fl)).proc_state_notif).nqlock)) as *mut spinlock)));
                }
                {
                }
                {
                }
            }
            atomic_add((1 as i32), (((&raw mut ((*(fl)).proc_state_notif).notif_queue_count)) as *mut atomic_t));
            __wake_up((((&raw mut ((*(fl)).proc_state_notif).notif_wait_queue)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            spin_unlock_irqrestore((((&raw mut ((*(fl)).proc_state_notif).nqlock)) as *mut spinlock), flags);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            err = ((56 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return err;
}

// source line 4138
unsafe extern "C" fn fastrpc_set_session_info(mut fl: *mut fastrpc_user, mut sessinfo: *mut fastrpc_internal_sessinfo) -> i32 {
    spin_lock((((&raw mut (*(fl)).lock)) as *mut spinlock));
    if (*(fl)).set_session_info {
        spin_unlock((((&raw mut (*(fl)).lock)) as *mut spinlock));
        { {
}
_dev_err((((*((*(fl)).cctx)).dev) as *const device), ((b"Set session info invoked multiple times\n\0".as_ptr()) as *const u8));
 };
        return ((53 as i32)).wrapping_neg();
    }
    (*(fl)).set_session_info = ((1 as i32)) != 0;
    spin_unlock((((&raw mut (*(fl)).lock)) as *mut spinlock));
    if (((((*(sessinfo)).pd) <= ((0 as u32)))) || ((((*(sessinfo)).pd) >= ((((10 as i32)) as u32))))) {
        { {
}
_dev_err((((*((*(fl)).cctx)).dev) as *const device), ((b"Invalid PD type %d, range is %d - %d\n\0".as_ptr()) as *const u8), (*(sessinfo)).pd, (1 as i32), (9 as i32));
 };
        return ((53 as i32)).wrapping_neg();
    }
    if (*((*(fl)).cctx)).pd_type {
        (*(fl)).pd_type = (*(sessinfo)).pd;
    }
    if (((*(sessinfo)).pd) == ((((3 as i32)) as u32))) {
        (*(fl)).sharedcb = ((1 as i32)) != 0;
    }
    if (((*(sessinfo)).session_id) >= ((((*((*(fl)).cctx)).max_sess_per_proc) as u32))) {
        { {
}
_dev_err((((*((*(fl)).cctx)).dev) as *const device), ((b"Session ID %u cannot be beyond %u\n\0".as_ptr()) as *const u8), (*(sessinfo)).session_id, (*((*(fl)).cctx)).max_sess_per_proc);
 };
        return ((53 as i32)).wrapping_neg();
    }
    (*(fl)).sessionid = (((*(sessinfo)).session_id) as i32);
    (*(fl)).multi_session_support = ((1 as i32)) != 0;
    return (0 as i32);
}

// source line 4179
unsafe extern "C" fn fastrpc_dspsignal_signal(mut fl: *mut fastrpc_user, mut fsig: *mut fastrpc_internal_dspsignal) -> i32 {
    let mut err: i32 = (0 as i32);
    let mut cctx: *mut fastrpc_channel_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_channel_ctx);
    let mut msg: u64 = (0 as u64);
    let mut signal_id: u32 = (*(fsig)).signal_id;
    {  };
    cctx = (*(fl)).cctx;
    if (!(((signal_id) < ((((1024 as i32)) as u32))))) {
        { {
}
_dev_err((((*((*(fl)).cctx)).dev) as *const device), ((b"Sending bad signal %u for PID %u\0".as_ptr()) as *const u8), signal_id, (*(fl)).tgid);
 };
        return ((22 as i32)).wrapping_neg();
    }
    msg = (((((((*(fl)).tgid_frpc) as u64)) << (((32 as i32)) as u32))) | ((((*(fsig)).signal_id) as u64)));
    err = fastrpc_transport_send(cctx, (((((&raw mut (msg))) as *mut u64)) as *mut core::ffi::c_void), (((8u64)) as u32));
    trace_fastrpc_dspsignal(((b"signal\0".as_ptr()) as *const u8), signal_id, (0 as i32), (0 as u32));
    return err;
}

// source line 4203
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fastrpc_dspsignal_wait(mut fl: *mut fastrpc_user, mut fsig: *mut fastrpc_internal_dspsignal) -> i32 {
    let mut err: i32 = (0 as i32);
    let mut timeout_usec: u32 = (*(fsig)).timeout_usec;
    let mut timeout: u64 = usecs_to_jiffies(timeout_usec);
    let mut signal_id: u32 = (*(fsig)).signal_id;
    let mut s: *mut fastrpc_dspsignal = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_dspsignal);
    let mut ret: i64 = (0 as i64);
    let mut irq_flags: u64 = (0 as u64);
    {  };
    if (!(((signal_id) < ((((1024 as i32)) as u32))))) {
        { {
}
_dev_err((((*((*(fl)).cctx)).dev) as *const device), ((b"Waiting on bad signal %u\n\0".as_ptr()) as *const u8), signal_id);
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        {
            (1 as i32);
            irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(fl)).dspsignals_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if (((*((((&raw mut (*(fl)).signal_groups)) as *mut *mut fastrpc_dspsignal)).wrapping_offset(({ let __a: u32 = signal_id; let __b: u32 = (((256 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize))) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_dspsignal))) {
        let mut group: *mut fastrpc_dspsignal = (*((((&raw mut (*(fl)).signal_groups)) as *mut *mut fastrpc_dspsignal)).wrapping_offset(({ let __a: u32 = signal_id; let __b: u32 = (((256 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize));
        s = ((((group).wrapping_offset(({ let __a: u32 = signal_id; let __b: u32 = (((256 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut fastrpc_dspsignal);
    }
    if ((((s) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_dspsignal)))) || ((((*(s)).state) == ((0 as i32))))) {
        spin_unlock_irqrestore((((&raw mut (*(fl)).dspsignals_lock)) as *mut spinlock), irq_flags);
        { {
}
_dev_err((((*((*(fl)).cctx)).dev) as *const device), ((b"Unknown signal id %u\n\0".as_ptr()) as *const u8), signal_id);
 };
        return ((2 as i32)).wrapping_neg();
    }
    if (((*(s)).state) != ((1 as i32))) {
        if (((((*(s)).state) == ((3 as i32)))) || ((((*(s)).state) == ((0 as i32))))) {
            err = ((4 as i32)).wrapping_neg();
        }
        if (((*(s)).state) == ((2 as i32))) {
            (*(s)).state = (1 as i32);
            reinit_completion((((&raw mut (*(s)).comp)) as *mut completion));
        }
        spin_unlock_irqrestore((((&raw mut (*(fl)).dspsignals_lock)) as *mut spinlock), irq_flags);
        {  };
        return err;
    }
    spin_unlock_irqrestore((((&raw mut (*(fl)).dspsignals_lock)) as *mut spinlock), irq_flags);
    trace_fastrpc_dspsignal(((b"wait\0".as_ptr()) as *const u8), signal_id, (*(s)).state, (*(fsig)).timeout_usec);
    if ((timeout_usec) != ((4294967295 as u32))) {
        ret = wait_for_completion_interruptible_timeout((((&raw mut (*(s)).comp)) as *mut completion), timeout);
    } else {
        ret = ((wait_for_completion_interruptible((((&raw mut (*(s)).comp)) as *mut completion))) as i64);
    }
    trace_fastrpc_dspsignal(((b"wakeup\0".as_ptr()) as *const u8), signal_id, (*(s)).state, (*(fsig)).timeout_usec);
    if ((((timeout_usec) != ((4294967295 as u32)))) && (((ret) == ((0 as i64))))) {
        {  };
        return ((110 as i32)).wrapping_neg();
    } else {
        if ((ret) < ((0 as i64))) {
            { {
}
_dev_err((((*((*(fl)).cctx)).dev) as *const device), ((b"Wait for signal %u failed %d\n\0".as_ptr()) as *const u8), signal_id, ((ret) as i32));
 };
            return ((ret) as i32);
        }
    }
    {
        {
            (1 as i32);
            irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(fl)).dspsignals_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if (((*(s)).state) == ((2 as i32))) {
        (*(s)).state = (1 as i32);
        {  };
    } else {
        if (((((*(s)).state) == ((3 as i32)))) || ((((*(s)).state) == ((0 as i32))))) {
            {  };
            err = ((4 as i32)).wrapping_neg();
        }
    }
    spin_unlock_irqrestore((((&raw mut (*(fl)).dspsignals_lock)) as *mut spinlock), irq_flags);
    return err;
}

// source line 4275
unsafe extern "C" fn fastrpc_dspsignal_create(mut fl: *mut fastrpc_user, mut fsig: *mut fastrpc_internal_dspsignal) -> i32 {
    let mut err: i32 = (0 as i32);
    let mut signal_id: u32 = (*(fsig)).signal_id;
    let mut group: *mut fastrpc_dspsignal = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_dspsignal);
    let mut sig: *mut fastrpc_dspsignal = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_dspsignal);
    let mut irq_flags: u64 = (0 as u64);
    if (!(((signal_id) < ((((1024 as i32)) as u32))))) {
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(fl)).signal_create_mutex)) as *mut mutex));
    {
        {
            (1 as i32);
            irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(fl)).dspsignals_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    group = (*((((&raw mut (*(fl)).signal_groups)) as *mut *mut fastrpc_dspsignal)).wrapping_offset(({ let __a: u32 = signal_id; let __b: u32 = (((256 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize));
    if ((group) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_dspsignal))) {
        let mut i: i32 = 0 as i32;
        spin_unlock_irqrestore((((&raw mut (*(fl)).dspsignals_lock)) as *mut spinlock), irq_flags);
        group = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((10240 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((10240 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut fastrpc_dspsignal);
        if ((group) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_dspsignal))) {
            { {
}
_dev_err((((*((*(fl)).cctx)).dev) as *const device), ((b"Unable to allocate signal group\n\0".as_ptr()) as *const u8));
 };
            mutex_unlock((((&raw mut (*(fl)).signal_create_mutex)) as *mut mutex));
            return ((12 as i32)).wrapping_neg();
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((256 as i32)))) { break '__kf_loop_1; }
                sig = ((((group).wrapping_offset((i) as isize))) as *mut fastrpc_dspsignal);
                init_completion((((&raw mut (*(sig)).comp)) as *mut completion));
                (*(sig)).state = (0 as i32);
            }
        }
        {
            {
                (1 as i32);
                irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(fl)).dspsignals_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        (*((((&raw mut (*(fl)).signal_groups)) as *mut *mut fastrpc_dspsignal)).wrapping_offset(({ let __a: u32 = signal_id; let __b: u32 = (((256 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize)) = group;
    }
    sig = ((((group).wrapping_offset(({ let __a: u32 = signal_id; let __b: u32 = (((256 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut fastrpc_dspsignal);
    if (((*(sig)).state) != ((0 as i32))) {
        spin_unlock_irqrestore((((&raw mut (*(fl)).dspsignals_lock)) as *mut spinlock), irq_flags);
        mutex_unlock((((&raw mut (*(fl)).signal_create_mutex)) as *mut mutex));
        { {
}
_dev_err((((*((*(fl)).cctx)).dev) as *const device), ((b"Attempting to create signal %u already in use (state %u)\n\0".as_ptr()) as *const u8), signal_id, (*(sig)).state);
 };
        return ((16 as i32)).wrapping_neg();
    }
    (*(sig)).state = (1 as i32);
    reinit_completion((((&raw mut (*(sig)).comp)) as *mut completion));
    spin_unlock_irqrestore((((&raw mut (*(fl)).dspsignals_lock)) as *mut spinlock), irq_flags);
    mutex_unlock((((&raw mut (*(fl)).signal_create_mutex)) as *mut mutex));
    {  };
    return err;
}

// source line 4329
unsafe extern "C" fn fastrpc_dspsignal_destroy(mut fl: *mut fastrpc_user, mut fsig: *mut fastrpc_internal_dspsignal) -> i32 {
    let mut signal_id: u32 = (*(fsig)).signal_id;
    let mut s: *mut fastrpc_dspsignal = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_dspsignal);
    let mut irq_flags: u64 = (0 as u64);
    {  };
    if (!(((signal_id) < ((((1024 as i32)) as u32))))) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        {
            (1 as i32);
            irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(fl)).dspsignals_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if (((*((((&raw mut (*(fl)).signal_groups)) as *mut *mut fastrpc_dspsignal)).wrapping_offset(({ let __a: u32 = signal_id; let __b: u32 = (((256 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize))) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_dspsignal))) {
        let mut group: *mut fastrpc_dspsignal = (*((((&raw mut (*(fl)).signal_groups)) as *mut *mut fastrpc_dspsignal)).wrapping_offset(({ let __a: u32 = signal_id; let __b: u32 = (((256 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize));
        s = ((((group).wrapping_offset(({ let __a: u32 = signal_id; let __b: u32 = (((256 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut fastrpc_dspsignal);
    }
    if ((((s) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_dspsignal)))) || ((((*(s)).state) == ((0 as i32))))) {
        spin_unlock_irqrestore((((&raw mut (*(fl)).dspsignals_lock)) as *mut spinlock), irq_flags);
        { {
}
_dev_err((((*((*(fl)).cctx)).dev) as *const device), ((b"Attempting to destroy unused signal %u\n\0".as_ptr()) as *const u8), signal_id);
 };
        return ((2 as i32)).wrapping_neg();
    }
    (*(s)).state = (0 as i32);
    complete_all((((&raw mut (*(s)).comp)) as *mut completion));
    spin_unlock_irqrestore((((&raw mut (*(fl)).dspsignals_lock)) as *mut spinlock), irq_flags);
    {  };
    return (0 as i32);
}

// source line 4363
unsafe extern "C" fn fastrpc_dspsignal_cancel_wait(mut fl: *mut fastrpc_user, mut fsig: *mut fastrpc_internal_dspsignal) -> i32 {
    let mut signal_id: u32 = (*(fsig)).signal_id;
    let mut s: *mut fastrpc_dspsignal = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_dspsignal);
    let mut irq_flags: u64 = (0 as u64);
    {  };
    if (!(((signal_id) < ((((1024 as i32)) as u32))))) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        {
            (1 as i32);
            irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(fl)).dspsignals_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if (((*((((&raw mut (*(fl)).signal_groups)) as *mut *mut fastrpc_dspsignal)).wrapping_offset(({ let __a: u32 = signal_id; let __b: u32 = (((256 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize))) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_dspsignal))) {
        let mut group: *mut fastrpc_dspsignal = (*((((&raw mut (*(fl)).signal_groups)) as *mut *mut fastrpc_dspsignal)).wrapping_offset(({ let __a: u32 = signal_id; let __b: u32 = (((256 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize));
        s = ((((group).wrapping_offset(({ let __a: u32 = signal_id; let __b: u32 = (((256 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut fastrpc_dspsignal);
    }
    if ((((s) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_dspsignal)))) || ((((*(s)).state) == ((0 as i32))))) {
        spin_unlock_irqrestore((((&raw mut (*(fl)).dspsignals_lock)) as *mut spinlock), irq_flags);
        { {
}
_dev_err((((*((*(fl)).cctx)).dev) as *const device), ((b"Attempting to cancel unused signal %u\n\0".as_ptr()) as *const u8), signal_id);
 };
        return ((2 as i32)).wrapping_neg();
    }
    if (((*(s)).state) != ((3 as i32))) {
        (*(s)).state = (3 as i32);
        trace_fastrpc_dspsignal(((b"cancel\0".as_ptr()) as *const u8), signal_id, (*(s)).state, (0 as u32));
        complete_all((((&raw mut (*(s)).comp)) as *mut completion));
    }
    spin_unlock_irqrestore((((&raw mut (*(fl)).dspsignals_lock)) as *mut spinlock), irq_flags);
    {  };
    return (0 as i32);
}

// source line 4410
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fastrpc_ssr_dspsignal_cancel_wait(mut fl: *mut fastrpc_user) {
    let mut irq_flags: u64 = (0 as u64);
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut group: *mut fastrpc_dspsignal = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_dspsignal);
    let mut sig: *mut fastrpc_dspsignal = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_dspsignal);
    {
        {
            (1 as i32);
            irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(fl)).dspsignals_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            group = (*((((&raw mut (*(fl)).signal_groups)) as *mut *mut fastrpc_dspsignal)).wrapping_offset((i) as isize));
            if !(group).is_null() {
                {
                    j = (0 as u32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < ((((256 as i32)) as u32)))) { break '__kf_loop_2; }
                        sig = ((((group).wrapping_offset((j) as isize))) as *mut fastrpc_dspsignal);
                        if ((!(sig).is_null()) && ((((*(sig)).state) == ((1 as i32))))) {
                            complete_all((((&raw mut (*(sig)).comp)) as *mut completion));
                            (*(sig)).state = (3 as i32);
                        }
                    }
                }
            }
        }
    }
    spin_unlock_irqrestore((((&raw mut (*(fl)).dspsignals_lock)) as *mut spinlock), irq_flags);
}

// source line 4436
unsafe extern "C" fn fastrpc_invoke_dspsignal(mut fl: *mut fastrpc_user, mut fsig: *mut fastrpc_internal_dspsignal) -> i32 {
    let mut err: i32 = (0 as i32);
    match (((*(fsig)).req) as i128) {
        1 => '__kf_sw_1: {
            err = fastrpc_dspsignal_signal(fl, fsig);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            err = fastrpc_dspsignal_wait(fl, fsig);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            err = fastrpc_dspsignal_create(fl, fsig);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            err = fastrpc_dspsignal_destroy(fl, fsig);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            err = fastrpc_dspsignal_cancel_wait(fl, fsig);
            break '__kf_sw_1;
        },
        _ => {}
    }
    return err;
}

// source line 4460
unsafe extern "C" fn fastrpc_multimode_invoke(mut fl: *mut fastrpc_user, mut argp: *mut u8) -> i32 {
    let mut inv2: fastrpc_enhanced_invoke = { let mut __init: fastrpc_enhanced_invoke = core::mem::zeroed();
__init };
    let mut invoke: fastrpc_ioctl_multimode_invoke = core::mem::zeroed::<fastrpc_ioctl_multimode_invoke>();
    let mut cp: fastrpc_internal_control = { let mut __init: fastrpc_internal_control = core::mem::zeroed();
__init.req = (0 as u32);
__init };
    let mut fsig: *mut fastrpc_internal_dspsignal = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_internal_dspsignal);
    let mut notif: fastrpc_internal_notif_rsp = core::mem::zeroed::<fastrpc_internal_notif_rsp>();
    let mut config: fastrpc_internal_config = { let mut __init: fastrpc_internal_config = core::mem::zeroed();
__init.user_fd = (0 as i32);
__init };
    let mut sessinfo: fastrpc_internal_sessinfo = core::mem::zeroed::<fastrpc_internal_sessinfo>();
    let mut multisession: u32 = 0 as u32;
    let mut size: u32 = (0 as u32);
    let mut perf_kernel: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut err: i32 = (0 as i32);
    if (copy_from_user((((((&raw mut (invoke))) as *mut fastrpc_ioctl_multimode_invoke)) as *mut core::ffi::c_void), ((argp) as *const core::ffi::c_void), (56u64))) != 0 {
        return ((14 as i32)).wrapping_neg();
    }
    let __kf_sw_s_1: usize = match (((invoke).req) as i128) {
        1 => 0,
        2 => 1,
        3 => 2,
        4 => 3,
        5 => 4,
        6 => 5,
        7 => 6,
        8 => 7,
        _ => 8,
    };
    '__kf_sw_1: {
        if __kf_sw_s_1 <= 0 {
            size = (((56u64)) as u32);
        }
        if __kf_sw_s_1 <= 1 {
            if (!((size) != 0)) {
                size = (((120u64)) as u32);
            }
            if (copy_from_user((((((&raw mut (inv2))) as *mut fastrpc_enhanced_invoke)) as *mut core::ffi::c_void), (((((invoke).invparam) as *mut core::ffi::c_void)) as *const core::ffi::c_void), ((size) as u64))) != 0 {
                return ((14 as i32)).wrapping_neg();
            }
            perf_kernel = (((inv2).perf_kernel) as *mut u64);
            if !(perf_kernel).is_null() {
                (*(fl)).profile = (((1 as i32)) as u32);
            }
            err = fastrpc_internal_invoke(fl, (0 as u32), (((&raw mut (inv2))) as *mut fastrpc_enhanced_invoke));
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 2 {
            if (copy_from_user((((((&raw mut (cp))) as *mut fastrpc_internal_control)) as *mut core::ffi::c_void), (((((invoke).invparam) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (12u64))) != 0 {
                return ((14 as i32)).wrapping_neg();
            }
            err = fastrpc_internal_control(fl, (((&raw mut (cp))) as *mut fastrpc_internal_control));
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 3 {
            if (((invoke).size) > ((12u64))) {
                return ((22 as i32)).wrapping_neg();
            }
            fsig = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((12u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((12u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut fastrpc_internal_dspsignal);
            if (!(!(fsig).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            if (copy_from_user(((fsig) as *mut core::ffi::c_void), (((((invoke).invparam) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (invoke).size)) != 0 {
                kfree(((fsig) as *const core::ffi::c_void));
                return ((14 as i32)).wrapping_neg();
            }
            err = fastrpc_invoke_dspsignal(fl, fsig);
            kfree(((fsig) as *const core::ffi::c_void));
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 4 {
            err = fastrpc_get_notif_response((((&raw mut (notif))) as *mut fastrpc_internal_notif_rsp), (((invoke).invparam) as *mut core::ffi::c_void), fl);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 5 {
            if (copy_from_user((((((&raw mut (multisession))) as *mut u32)) as *mut core::ffi::c_void), (((((invoke).invparam) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (4u64))) != 0 {
                return ((14 as i32)).wrapping_neg();
            }
            if (!((*(fl)).multi_session_support)) {
                (*(fl)).sessionid = (1 as i32);
            }
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 6 {
            size = (((24u64)) as u32);
            if (((invoke).size) < (((size) as u64))) {
                size = (((invoke).size) as u32);
            }
            if (copy_from_user((((((&raw mut (config))) as *mut fastrpc_internal_config)) as *mut core::ffi::c_void), (((((invoke).invparam) as *mut core::ffi::c_void)) as *const core::ffi::c_void), ((size) as u64))) != 0 {
                return ((14 as i32)).wrapping_neg();
            }
            ((*(fl)).config).user_fd = (config).user_fd;
            ((*(fl)).config).user_size = (config).user_size;
            ((*(fl)).config).root_addr = (config).root_addr;
            ((*(fl)).config).root_size = (config).root_size;
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 7 {
            if (copy_from_user((((((&raw mut (sessinfo))) as *mut fastrpc_internal_sessinfo)) as *mut core::ffi::c_void), (((((invoke).invparam) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (16u64))) != 0 {
                return ((14 as i32)).wrapping_neg();
            }
            err = fastrpc_set_session_info(fl, (((&raw mut (sessinfo))) as *mut fastrpc_internal_sessinfo));
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 8 {
            err = ((25 as i32)).wrapping_neg();
            break '__kf_sw_1;
        }
    }
    return err;
}

// source line 4547
unsafe extern "C" fn fastrpc_get_info_from_dsp(mut fl: *mut fastrpc_user, mut dsp_attr_buf: *mut u32, mut dsp_attr_buf_len: u32) -> i32 {
    let mut args: [fastrpc_invoke_args; 2] = { let mut __init: [fastrpc_invoke_args; 2] = core::mem::zeroed();
__init };
    let mut ioctl: fastrpc_enhanced_invoke = core::mem::zeroed::<fastrpc_enhanced_invoke>();
    (*(dsp_attr_buf).wrapping_offset(((0 as i32)) as isize)) = (0 as u32);
    { let __old = dsp_attr_buf_len; let __nv = __old.wrapping_sub((((1 as i32)) as u32)); dsp_attr_buf_len = __nv; __nv };
    ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((0 as i32)) as isize))).ptr = (((((&raw mut (dsp_attr_buf_len))) as *mut u32)) as u64);
    ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((0 as i32)) as isize))).length = (4u64);
    ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((0 as i32)) as isize))).fd = ((1 as i32)).wrapping_neg();
    ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((1 as i32)) as isize))).ptr = ((((((dsp_attr_buf).wrapping_offset(((1 as i32)) as isize))) as *mut u32)) as u64);
    ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((1 as i32)) as isize))).length = ((((dsp_attr_buf_len) as u64)).wrapping_mul((4u64)));
    ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((1 as i32)) as isize))).fd = ((1 as i32)).wrapping_neg();
    ((ioctl).inv).handle = (((2 as i32)) as u32);
    ((ioctl).inv).sc = (((65792 as i32)) as u32);
    ((ioctl).inv).args = (((((&raw mut (args))) as *mut fastrpc_invoke_args)) as u64);
    return fastrpc_internal_invoke(fl, (((1 as i32)) as u32), (((&raw mut (ioctl))) as *mut fastrpc_enhanced_invoke));
}

// source line 4571
unsafe extern "C" fn fastrpc_get_info_from_kernel(mut cap: *mut fastrpc_ioctl_capability, mut fl: *mut fastrpc_user) -> i32 {
    let mut cctx: *mut fastrpc_channel_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_channel_ctx);
    let mut attribute_id: u32 = 0 as u32;
    let mut dsp_attributes: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut flags: u64 = 0 as u64;
    let mut domain: u32 = 0 as u32;
    let mut err: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_done: {
        cctx = (*(fl)).cctx;
        attribute_id = (*(cap)).attribute_id;
        domain = (*(cap)).domain;
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cctx)).lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        if (*(cctx)).valid_attributes {
            spin_unlock_irqrestore((((&raw mut (*(cctx)).lock)) as *mut spinlock), flags);
            break '__lbl_done;
        }
        spin_unlock_irqrestore((((&raw mut (*(cctx)).lock)) as *mut spinlock), flags);
        dsp_attributes = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((1024 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((1024 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u32);
        if (!(!(dsp_attributes).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        err = fastrpc_get_info_from_dsp(fl, dsp_attributes, (((256 as i32)) as u32));
        if ((((err) as u32)) == ((2147484692 as u32))) {
            { {
}
_dev_info((((*(cctx)).dev) as *const device), ((b"Warning: DSP capabilities not supported on domain: %d\n\0".as_ptr()) as *const u8), domain);
 };
            kfree(((dsp_attributes) as *const core::ffi::c_void));
            return ((95 as i32)).wrapping_neg();
        } else {
            if (err) != 0 {
                {  };
                kfree(((dsp_attributes) as *const core::ffi::c_void));
                return err;
            }
        }
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cctx)).lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        memcpy((((((&raw mut (*(cctx)).dsp_attributes)) as *mut u32)) as *mut core::ffi::c_void), ((dsp_attributes) as *const core::ffi::c_void), (1024 as u64));
        (*(cctx)).valid_attributes = ((1 as i32)) != 0;
        spin_unlock_irqrestore((((&raw mut (*(cctx)).lock)) as *mut spinlock), flags);
        kfree(((dsp_attributes) as *const core::ffi::c_void));
    } // label: done
    (*(cap)).capability = (*((((&raw mut (*(cctx)).dsp_attributes)) as *mut u32)).wrapping_offset((attribute_id) as isize));
    return (0 as i32);
    0 as i32
}

// source line 4615
unsafe extern "C" fn fastrpc_get_dsp_info(mut fl: *mut fastrpc_user, mut argp: *mut u8) -> i32 {
    let mut cap: fastrpc_ioctl_capability = { let mut __init: fastrpc_ioctl_capability = core::mem::zeroed();
__init.domain = (0 as u32);
__init };
    let mut err: i32 = (0 as i32);
    if (copy_from_user((((((&raw mut (cap))) as *mut fastrpc_ioctl_capability)) as *mut core::ffi::c_void), ((argp) as *const core::ffi::c_void), (28u64))) != 0 {
        return ((14 as i32)).wrapping_neg();
    }
    (cap).capability = (0 as u32);
    if (((cap).domain) >= ((((4 as i32)) as u32))) {
        { {
}
_dev_err((((*((*(fl)).cctx)).dev) as *const device), ((b"Error: Invalid domain id:%d, err:%d\n\0".as_ptr()) as *const u8), (cap).domain, err);
 };
        return ((44 as i32)).wrapping_neg();
    }
    if (((cap).domain) == ((((1 as i32)) as u32))) {
        { {
}
_dev_err((((*((*(fl)).cctx)).dev) as *const device), ((b"Error: modem not supported %d\n\0".as_ptr()) as *const u8), err);
 };
        return ((44 as i32)).wrapping_neg();
    }
    if (((cap).attribute_id) >= ((((256 as i32)) as u32))) {
        { {
}
_dev_err((((*((*(fl)).cctx)).dev) as *const device), ((b"Error: invalid attribute: %d, err: %d\n\0".as_ptr()) as *const u8), (cap).attribute_id, err);
 };
        return ((75 as i32)).wrapping_neg();
    }
    err = fastrpc_get_info_from_kernel((((&raw mut (cap))) as *mut fastrpc_ioctl_capability), fl);
    if (err) != 0 {
        return err;
    }
    if (copy_to_user(((argp) as *mut core::ffi::c_void), (((((&raw mut (cap))) as *mut fastrpc_ioctl_capability)) as *const core::ffi::c_void), (28u64))) != 0 {
        return ((14 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 4652
unsafe extern "C" fn fastrpc_req_munmap_dsp(mut fl: *mut fastrpc_user, mut raddr: u64, mut size: u64) -> i32 {
    let mut args: [fastrpc_invoke_args; 1] = { let mut __init: [fastrpc_invoke_args; 1] = core::mem::zeroed();
__init[0].ptr = (0 as u64);
__init };
    let mut ioctl: fastrpc_enhanced_invoke = core::mem::zeroed::<fastrpc_enhanced_invoke>();
    let mut req_msg: fastrpc_munmap_req_msg = core::mem::zeroed::<fastrpc_munmap_req_msg>();
    let mut err: i32 = (0 as i32);
    (req_msg).pgid = (*(fl)).tgid_frpc;
    (req_msg).size = size;
    (req_msg).vaddr = raddr;
    ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((0 as i32)) as isize))).ptr = (((((&raw mut (req_msg))) as *mut fastrpc_munmap_req_msg)) as u64);
    ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((0 as i32)) as isize))).length = (24u64);
    ((ioctl).inv).handle = (((1 as i32)) as u32);
    ((ioctl).inv).sc = (((83951616 as i32)) as u32);
    ((ioctl).inv).args = (((((&raw mut (args))) as *mut fastrpc_invoke_args)) as u64);
    err = fastrpc_internal_invoke(fl, (((1 as i32)) as u32), (((&raw mut (ioctl))) as *mut fastrpc_enhanced_invoke));
    return err;
}

// source line 4676
unsafe extern "C" fn fastrpc_req_munmap_impl(mut fl: *mut fastrpc_user, mut buf: *mut fastrpc_buf) -> i32 {
    let mut dev: *mut device = ((*((((&raw mut (*((*(fl)).sctx)).smmucb)) as *mut fastrpc_smmu)).wrapping_offset(((0 as i32)) as isize))).dev;
    let mut err: i32 = fastrpc_req_munmap_dsp(fl, (*(buf)).raddr, (*(buf)).size);
    if (!((err) != 0)) {
        if (((*(buf)).r#type) == ((((4 as i32)) as u32))) {
            if ((*((*(fl)).cctx)).vmcount) != 0 {
                let mut src_perms: u64 = (0 as u64);
                let mut dst_perms: qcom_scm_vmperm = core::mem::zeroed::<qcom_scm_vmperm>();
                let mut i: u32 = 0 as u32;
                {
                    i = (0 as u32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((((*((*(fl)).cctx)).vmcount) as u32)))) { break '__kf_loop_1; }
                        { let __old = src_perms; let __nv = (__old | ((((1 as u64)) << ((((*((((&raw mut (*((*(fl)).cctx)).vmperms)) as *mut qcom_scm_vmperm)).wrapping_offset((i) as isize))).vmid) as u32)))); src_perms = __nv; __nv };
                    }
                }
                (dst_perms).vmid = (3 as i32);
                (dst_perms).perm = (7 as i32);
                err = qcom_scm_assign_mem((*(buf)).phys, (*(buf)).size, (((&raw mut (src_perms))) as *mut u64), (((((&raw mut (dst_perms))) as *mut qcom_scm_vmperm)) as *const qcom_scm_vmperm), (((1 as i32)) as u32));
                if (err) != 0 {
                    { {
}
_dev_err(((dev) as *const device), ((b"%s: Failed to assign memory phys 0x%llx size 0x%llx err %d\0".as_ptr()) as *const u8), ((b"fastrpc_req_munmap_impl\0".as_ptr()) as *const u8), (*(buf)).phys, (*(buf)).size, err);
 };
                    return err;
                }
            }
        }
        {  };
    } else {
        { {
}
_dev_err(((dev) as *const device), ((b"unmmap\tpt 0x%09lx ERROR\n\0".as_ptr()) as *const u8), (*(buf)).raddr);
 };
    }
    return err;
}

// source line 4712
unsafe extern "C" fn fastrpc_req_munmap(mut fl: *mut fastrpc_user, mut argp: *mut u8) -> i32 {
    let mut buf: *mut fastrpc_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_buf);
    let mut iter: *mut fastrpc_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_buf);
    let mut b: *mut fastrpc_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_buf);
    let mut req: fastrpc_req_munmap = core::mem::zeroed::<fastrpc_req_munmap>();
    let mut map: *mut fastrpc_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_map);
    let mut iterm: *mut fastrpc_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_map);
    let mut m: *mut fastrpc_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_map);
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut err: i32 = ((22 as i32)).wrapping_neg();
    let mut flags: u64 = 0 as u64;
    if ((atomic_read((((((&raw mut (*(fl)).state)) as *mut atomic_t)) as *const atomic_t))) != ((2 as i32))) {
        { {
}
_dev_err((((*((*(fl)).cctx)).dev) as *const device), ((b" %s: %s: trying to unmap buf before creating remote session\n\0".as_ptr()) as *const u8), ((b"fastrpc_req_munmap\0".as_ptr()) as *const u8), (((&raw mut (*(get_current())).comm)) as *mut u8));
 };
        return ((112 as i32)).wrapping_neg();
    }
    if (copy_from_user((((((&raw mut (req))) as *mut fastrpc_req_munmap)) as *mut core::ffi::c_void), ((argp) as *const core::ffi::c_void), (16u64))) != 0 {
        return ((14 as i32)).wrapping_neg();
    }
    dev = ((*((((&raw mut (*((*(fl)).sctx)).smmucb)) as *mut fastrpc_smmu)).wrapping_offset(((0 as i32)) as isize))).dev;
    spin_lock((((&raw mut (*(fl)).lock)) as *mut spinlock));
    {
        { { let __v: *mut fastrpc_buf = { {
}
((((((((*((((&raw mut (*(fl)).mmaps)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_buf) }; iter = __v; __v }; { let __v: *mut fastrpc_buf = { {
}
(((((((((*(iter)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_buf) }; b = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut fastrpc_buf = b; iter = __v; __v }; { let __v: *mut fastrpc_buf = { {
}
(((((((((*(b)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_buf) }; b = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(iter)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(fl)).mmaps)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((*(iter)).raddr) == ((req).vaddrout))) && ((((*(iter)).size) == ((req).size)))) {
                buf = iter;
                list_del((((&raw mut (*(buf)).node)) as *mut list_head));
                break '__kf_loop_1;
            }
        }
    }
    spin_unlock((((&raw mut (*(fl)).lock)) as *mut spinlock));
    if !(buf).is_null() {
        err = fastrpc_req_munmap_impl(fl, buf);
        if (!((err) != 0)) {
            fastrpc_buf_free(buf, ((0 as i32)) != 0);
        } else {
            spin_lock((((&raw mut (*(fl)).lock)) as *mut spinlock));
            list_add_tail((((&raw mut (*(buf)).node)) as *mut list_head), (((&raw mut (*(fl)).mmaps)) as *mut list_head));
            spin_unlock((((&raw mut (*(fl)).lock)) as *mut spinlock));
        }
        return err;
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*((*(fl)).cctx)).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    {
        { { let __v: *mut fastrpc_buf = { {
}
((((((((*((((&raw mut (*((*(fl)).cctx)).gmaps)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_buf) }; iter = __v; __v }; { let __v: *mut fastrpc_buf = { {
}
(((((((((*(iter)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_buf) }; b = __v; __v } };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut fastrpc_buf = b; iter = __v; __v }; { let __v: *mut fastrpc_buf = { {
}
(((((((((*(b)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_buf) }; b = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(iter)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*((*(fl)).cctx)).gmaps)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            if (((((*(iter)).raddr) == ((req).vaddrout))) && ((((*(iter)).size) == ((req).size)))) {
                buf = iter;
                list_del((((&raw mut (*(buf)).node)) as *mut list_head));
                break '__kf_loop_2;
            }
        }
    }
    spin_unlock_irqrestore((((&raw mut (*((*(fl)).cctx)).lock)) as *mut spinlock), flags);
    if !(buf).is_null() {
        err = fastrpc_req_munmap_impl(fl, buf);
        if (!((err) != 0)) {
            fastrpc_buf_free(buf, ((0 as i32)) != 0);
        } else {
            {
                {
                    (1 as i32);
                    flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*((*(fl)).cctx)).lock)) as *mut spinlock)));
                }
                {
                }
                {
                }
            }
            list_add_tail((((&raw mut (*(buf)).node)) as *mut list_head), (((&raw mut (*((*(fl)).cctx)).gmaps)) as *mut list_head));
            spin_unlock_irqrestore((((&raw mut (*((*(fl)).cctx)).lock)) as *mut spinlock), flags);
        }
        return err;
    }
    spin_lock((((&raw mut (*(fl)).lock)) as *mut spinlock));
    {
        { { let __v: *mut fastrpc_map = { {
}
((((((((*((((&raw mut (*(fl)).maps)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_map) }; iterm = __v; __v }; { let __v: *mut fastrpc_map = { {
}
(((((((((*(iterm)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_map) }; m = __v; __v } };
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { { let __v: *mut fastrpc_map = m; iterm = __v; __v }; { let __v: *mut fastrpc_map = { {
}
(((((((((*(m)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_map) }; m = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(iterm)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(fl)).maps)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
            if (((*(iterm)).raddr) == ((req).vaddrout)) {
                if ((atomic_cmpxchg((((&raw mut (*(iterm)).state)) as *mut atomic_t), (2 as i32), (3 as i32))) != ((2 as i32))) {
                    err = ((114 as i32)).wrapping_neg();
                } else {
                    map = iterm;
                }
                break '__kf_loop_3;
            }
        }
    }
    spin_unlock((((&raw mut (*(fl)).lock)) as *mut spinlock));
    if (!(!(map).is_null())) {
        { {
}
_dev_err(((dev) as *const device), ((b"buffer not in buf or map list\n\0".as_ptr()) as *const u8));
 };
        return err;
    }
    err = fastrpc_req_munmap_dsp(fl, (*(map)).raddr, (*(map)).size);
    if (err) != 0 {
        { {
}
_dev_err(((dev) as *const device), ((b"unmmap\tpt fd = %d, 0x%09llx error\n\0".as_ptr()) as *const u8), (*(map)).fd, (*(map)).raddr);
 };
        atomic_set((((&raw mut (*(map)).state)) as *mut atomic_t), (2 as i32));
    } else {
        atomic_set((((&raw mut (*(map)).state)) as *mut atomic_t), (0 as i32));
        mutex_lock((((&raw mut (*(fl)).map_mutex)) as *mut mutex));
        fastrpc_map_put(map);
        mutex_unlock((((&raw mut (*(fl)).map_mutex)) as *mut mutex));
    }
    return err;
}

// source line 4812
unsafe extern "C" fn fastrpc_req_mmap(mut fl: *mut fastrpc_user, mut argp: *mut u8) -> i32 {
    let mut args: [fastrpc_invoke_args; 3] = core::mem::zeroed::<[fastrpc_invoke_args; 3]>();
    let mut ioctl: fastrpc_enhanced_invoke = core::mem::zeroed::<fastrpc_enhanced_invoke>();
    let mut buf: *mut fastrpc_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_buf);
    let mut req_msg: fastrpc_mmap_req_msg = core::mem::zeroed::<fastrpc_mmap_req_msg>();
    let mut rsp_msg: fastrpc_mmap_rsp_msg = core::mem::zeroed::<fastrpc_mmap_rsp_msg>();
    let mut pages: fastrpc_phy_page = core::mem::zeroed::<fastrpc_phy_page>();
    let mut req: fastrpc_req_mmap = core::mem::zeroed::<fastrpc_req_mmap>();
    let mut map: *mut fastrpc_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_map);
    let mut smmucb: *mut fastrpc_smmu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_smmu);
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut start_ts: timespec64 = core::mem::zeroed::<timespec64>();
    let mut end_ts: timespec64 = core::mem::zeroed::<timespec64>();
    let mut err: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    let mut src_perms: u64 = 0 as u64;
    '__lbl_err_invoke: {
        '__lbl_err_assign: {
            args = { let mut __init: [fastrpc_invoke_args; 3] = core::mem::zeroed();
{ let mut __ri_1: usize = 0; while __ri_1 <= 2 {
__init[__ri_1].ptr = (0 as u64);
__ri_1 += 1; } }
__init };
            buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_buf);
            map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_map);
            smmucb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_smmu);
            dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
            if ((atomic_read((((((&raw mut (*(fl)).state)) as *mut atomic_t)) as *const atomic_t))) != ((2 as i32))) {
                { {
}
_dev_err((((*((*(fl)).cctx)).dev) as *const device), ((b"%s: %s: trying to map buf before creating remote session\n\0".as_ptr()) as *const u8), ((b"fastrpc_req_mmap\0".as_ptr()) as *const u8), (((&raw mut (*(get_current())).comm)) as *mut u8));
 };
                return ((112 as i32)).wrapping_neg();
            }
            if (copy_from_user((((((&raw mut (req))) as *mut fastrpc_req_mmap)) as *mut core::ffi::c_void), ((argp) as *const core::ffi::c_void), (32u64))) != 0 {
                return ((14 as i32)).wrapping_neg();
            }
            if (!(((req).size) != 0)) {
                return ((14 as i32)).wrapping_neg();
            }
            smmucb = (((((((&raw mut (*((*(fl)).sctx)).smmucb)) as *mut fastrpc_smmu)).wrapping_offset(((0 as i32)) as isize))) as *mut fastrpc_smmu);
            dev = (*(smmucb)).dev;
            if (((((((req).flags) == ((((4096 as i32)) as u32)))) || ((((req).flags) == ((((8 as i32)) as u32)))))) && ((!((*(fl)).is_unsigned_pd)))) {
                if ((req).vaddrin) != 0 {
                    { {
}
_dev_err(((dev) as *const device), ((b"adding user allocated pages is only supported for unsigned PD\n\0".as_ptr()) as *const u8));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                if (((req).flags) == ((((8 as i32)) as u32))) {
                    err = fastrpc_buf_alloc(fl, (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_smmu), (req).size, (((4 as i32)) as u32), (((&raw mut (buf))) as *mut *mut fastrpc_buf));
                } else {
                    err = fastrpc_smmu_buf_alloc(fl, (req).size, (((3 as i32)) as u32), (((&raw mut (buf))) as *mut *mut fastrpc_buf));
                }
                if (err) != 0 {
                    { {
}
_dev_err(((dev) as *const device), ((b"failed to allocate buffer\n\0".as_ptr()) as *const u8));
 };
                    return err;
                }
                if (((req).flags) == ((((4096 as i32)) as u32))) {
                    dev = (*((*(buf)).smmucb)).dev;
                }
                (req_msg).pgid = (*(fl)).tgid_frpc;
                (req_msg).flags = (req).flags;
                (req_msg).vaddr = (req).vaddrin;
                (req_msg).num = (((16u64)) as i32);
                ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((0 as i32)) as isize))).ptr = (((((&raw mut (req_msg))) as *mut fastrpc_mmap_req_msg)) as u64);
                ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((0 as i32)) as isize))).length = (24u64);
                (pages).addr = (*(buf)).phys;
                (pages).size = (*(buf)).size;
                ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((1 as i32)) as isize))).ptr = (((((&raw mut (pages))) as *mut fastrpc_phy_page)) as u64);
                ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((1 as i32)) as isize))).length = (16u64);
                ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((2 as i32)) as isize))).ptr = (((((&raw mut (rsp_msg))) as *mut fastrpc_mmap_rsp_msg)) as u64);
                ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((2 as i32)) as isize))).length = (8u64);
                ((ioctl).inv).handle = (((1 as i32)) as u32);
                ((ioctl).inv).sc = (((67240192 as i32)) as u32);
                ((ioctl).inv).args = (((((&raw mut (args))) as *mut fastrpc_invoke_args)) as u64);
                err = fastrpc_internal_invoke(fl, (((1 as i32)) as u32), (((&raw mut (ioctl))) as *mut fastrpc_enhanced_invoke));
                if (err) != 0 {
                    { {
}
_dev_err(((dev) as *const device), ((b"mmap error (len 0x%08llx)\n\0".as_ptr()) as *const u8), (*(buf)).size);
 };
                    break '__lbl_err_invoke;
                }
                (*(buf)).raddr = (rsp_msg).vaddr;
                (req).vaddrout = (rsp_msg).vaddr;
                if (((((req).flags) == ((((8 as i32)) as u32)))) && (((*((*(fl)).cctx)).vmcount) != 0)) {
                    src_perms = (8 as u64);
                    ktime_get_boottime_ts64((((&raw mut (start_ts))) as *mut timespec64));
                    err = qcom_scm_assign_mem((*(buf)).phys, (*(buf)).size, (((&raw mut (src_perms))) as *mut u64), (((((&raw mut (*((*(fl)).cctx)).vmperms)) as *mut qcom_scm_vmperm)) as *const qcom_scm_vmperm), (((*((*(fl)).cctx)).vmcount) as u32));
                    ktime_get_boottime_ts64((((&raw mut (end_ts))) as *mut timespec64));
                    (*(buf)).scm_assign_time = timespec64_sub(end_ts, start_ts);
                    if (err) != 0 {
                        { {
}
_dev_err(((dev) as *const device), ((b"Failed to assign memory phys 0x%llx size 0x%llx err %d\0".as_ptr()) as *const u8), (*(buf)).phys, (*(buf)).size, err);
 };
                        break '__lbl_err_assign;
                    }
                }
                if (((req).flags) == ((((8 as i32)) as u32))) {
                    {
                        {
                            (1 as i32);
                            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*((*(fl)).cctx)).lock)) as *mut spinlock)));
                        }
                        {
                        }
                        {
                        }
                    }
                    list_add_tail((((&raw mut (*(buf)).node)) as *mut list_head), (((&raw mut (*((*(fl)).cctx)).gmaps)) as *mut list_head));
                    spin_unlock_irqrestore((((&raw mut (*((*(fl)).cctx)).lock)) as *mut spinlock), flags);
                } else {
                    spin_lock((((&raw mut (*(fl)).lock)) as *mut spinlock));
                    list_add_tail((((&raw mut (*(buf)).node)) as *mut list_head), (((&raw mut (*(fl)).mmaps)) as *mut list_head));
                    spin_unlock((((&raw mut (*(fl)).lock)) as *mut spinlock));
                }
                if (copy_to_user(((argp) as *mut core::ffi::c_void), (((((&raw mut (req))) as *mut fastrpc_req_mmap)) as *const core::ffi::c_void), (32u64))) != 0 {
                    return ((14 as i32)).wrapping_neg();
                }
            } else {
                if (((((req).flags) == ((((8 as i32)) as u32)))) && (((((*(fl)).is_unsigned_pd) as i32)) != 0)) {
                    { {
}
_dev_err(((dev) as *const device), ((b"remote heap is not supported for unsigned PD\n\0".as_ptr()) as *const u8));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                mutex_lock((((&raw mut (*(fl)).map_mutex)) as *mut mutex));
                err = fastrpc_map_create(fl, (req).fd, (req).vaddrin, (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf), (req).size, (0 as u32), (0 as i32), (((&raw mut (map))) as *mut *mut fastrpc_map), ((1 as i32)) != 0);
                mutex_unlock((((&raw mut (*(fl)).map_mutex)) as *mut mutex));
                if (err) != 0 {
                    { {
}
_dev_err(((dev) as *const device), ((b"failed to map buffer, fd = %d\n\0".as_ptr()) as *const u8), (req).fd);
 };
                    return err;
                }
                if ((atomic_cmpxchg((((&raw mut (*(map)).state)) as *mut atomic_t), (0 as i32), (1 as i32))) != ((0 as i32))) {
                    err = ((114 as i32)).wrapping_neg();
                    break '__lbl_err_invoke;
                }
                (req_msg).pgid = (*(fl)).tgid_frpc;
                (req_msg).flags = (req).flags;
                (req_msg).vaddr = (req).vaddrin;
                (req_msg).num = (((16u64)) as i32);
                ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((0 as i32)) as isize))).ptr = (((((&raw mut (req_msg))) as *mut fastrpc_mmap_req_msg)) as u64);
                ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((0 as i32)) as isize))).length = (24u64);
                (pages).addr = (*(map)).phys;
                (pages).size = (*(map)).size;
                ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((1 as i32)) as isize))).ptr = (((((&raw mut (pages))) as *mut fastrpc_phy_page)) as u64);
                ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((1 as i32)) as isize))).length = (16u64);
                ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((2 as i32)) as isize))).ptr = (((((&raw mut (rsp_msg))) as *mut fastrpc_mmap_rsp_msg)) as u64);
                ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((2 as i32)) as isize))).length = (8u64);
                ((ioctl).inv).handle = (((1 as i32)) as u32);
                ((ioctl).inv).sc = (((67240192 as i32)) as u32);
                ((ioctl).inv).args = (((((&raw mut (args))) as *mut fastrpc_invoke_args)) as u64);
                err = fastrpc_internal_invoke(fl, (((1 as i32)) as u32), (((&raw mut (ioctl))) as *mut fastrpc_enhanced_invoke));
                if (err) != 0 {
                    { {
}
_dev_err(((dev) as *const device), ((b"mmap error (len 0x%08llx)\n\0".as_ptr()) as *const u8), (*(map)).size);
 };
                    atomic_set((((&raw mut (*(map)).state)) as *mut atomic_t), (0 as i32));
                    break '__lbl_err_invoke;
                }
                (*(map)).raddr = (rsp_msg).vaddr;
                (req).vaddrout = (rsp_msg).vaddr;
                atomic_set((((&raw mut (*(map)).state)) as *mut atomic_t), (2 as i32));
                if (copy_to_user(((argp) as *mut core::ffi::c_void), (((((&raw mut (req))) as *mut fastrpc_req_mmap)) as *const core::ffi::c_void), (32u64))) != 0 {
                    return ((14 as i32)).wrapping_neg();
                }
            }
            return (0 as i32);
        } // label: err_assign
        err = fastrpc_req_munmap_dsp(fl, (*(buf)).raddr, (*(buf)).size);
        if (err) != 0 {
            if (((req).flags) == ((((8 as i32)) as u32))) {
                {
                    {
                        (1 as i32);
                        flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*((*(fl)).cctx)).lock)) as *mut spinlock)));
                    }
                    {
                    }
                    {
                    }
                }
                list_add_tail((((&raw mut (*(buf)).node)) as *mut list_head), (((&raw mut (*((*(fl)).cctx)).gmaps)) as *mut list_head));
                spin_unlock_irqrestore((((&raw mut (*((*(fl)).cctx)).lock)) as *mut spinlock), flags);
            } else {
                spin_lock((((&raw mut (*(fl)).lock)) as *mut spinlock));
                list_add_tail((((&raw mut (*(buf)).node)) as *mut list_head), (((&raw mut (*(fl)).mmaps)) as *mut list_head));
                spin_unlock((((&raw mut (*(fl)).lock)) as *mut spinlock));
            }
            buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_buf);
        }
    } // label: err_invoke
    if !(map).is_null() {
        mutex_lock((((&raw mut (*(fl)).map_mutex)) as *mut mutex));
        fastrpc_map_put(map);
        mutex_unlock((((&raw mut (*(fl)).map_mutex)) as *mut mutex));
    }
    if !(buf).is_null() {
        fastrpc_buf_free(buf, ((0 as i32)) != 0);
    }
    return err;
    0 as i32
}

// source line 5029
unsafe extern "C" fn fastrpc_req_mem_unmap_impl(mut fl: *mut fastrpc_user, mut req: *mut fastrpc_mem_unmap) -> i32 {
    let mut args: [fastrpc_invoke_args; 1] = { let mut __init: [fastrpc_invoke_args; 1] = core::mem::zeroed();
__init[0].ptr = (0 as u64);
__init };
    let mut ioctl: fastrpc_enhanced_invoke = core::mem::zeroed::<fastrpc_enhanced_invoke>();
    let mut map: *mut fastrpc_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_map);
    let mut iter: *mut fastrpc_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_map);
    let mut m: *mut fastrpc_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_map);
    let mut req_msg: fastrpc_mem_unmap_req_msg = { let mut __init: fastrpc_mem_unmap_req_msg = core::mem::zeroed();
__init.pgid = (0 as i32);
__init };
    let mut err: i32 = ((22 as i32)).wrapping_neg();
    let mut dev: *mut device = ((*((((&raw mut (*((*(fl)).sctx)).smmucb)) as *mut fastrpc_smmu)).wrapping_offset(((0 as i32)) as isize))).dev;
    spin_lock((((&raw mut (*(fl)).lock)) as *mut spinlock));
    {
        { { let __v: *mut fastrpc_map = { {
}
((((((((*((((&raw mut (*(fl)).maps)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_map) }; iter = __v; __v }; { let __v: *mut fastrpc_map = { {
}
(((((((((*(iter)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_map) }; m = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut fastrpc_map = m; iter = __v; __v }; { let __v: *mut fastrpc_map = { {
}
(((((((((*(m)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_map) }; m = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(iter)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(fl)).maps)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((((*(req)).fd) < ((0 as i32)))) || ((((*(iter)).fd) == ((*(req)).fd))))) && ((((*(iter)).raddr) == ((*(req)).vaddr)))) {
                if ((atomic_cmpxchg((((&raw mut (*(iter)).state)) as *mut atomic_t), (2 as i32), (3 as i32))) != ((2 as i32))) {
                    err = ((114 as i32)).wrapping_neg();
                } else {
                    map = iter;
                }
                break '__kf_loop_1;
            }
        }
    }
    spin_unlock((((&raw mut (*(fl)).lock)) as *mut spinlock));
    if (!(!(map).is_null())) {
        { {
}
_dev_err(((dev) as *const device), ((b"map not in list\n\0".as_ptr()) as *const u8));
 };
        return err;
    }
    (req_msg).pgid = (*(fl)).tgid_frpc;
    (req_msg).len = (*(map)).len;
    (req_msg).vaddrin = (*(map)).raddr;
    (req_msg).fd = (*(map)).fd;
    ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((0 as i32)) as isize))).ptr = (((((&raw mut (req_msg))) as *mut fastrpc_mem_unmap_req_msg)) as u64);
    ((*((((&raw mut (args))) as *mut fastrpc_invoke_args)).wrapping_offset(((0 as i32)) as isize))).length = (24u64);
    ((ioctl).inv).handle = (((1 as i32)) as u32);
    ((ioctl).inv).sc = (((184614912 as i32)) as u32);
    ((ioctl).inv).args = (((((&raw mut (args))) as *mut fastrpc_invoke_args)) as u64);
    err = fastrpc_internal_invoke(fl, (((1 as i32)) as u32), (((&raw mut (ioctl))) as *mut fastrpc_enhanced_invoke));
    if (err) != 0 {
        { {
}
_dev_err(((dev) as *const device), ((b"Unmap on DSP failed for fd:%d, addr:0x%09llx\n\0".as_ptr()) as *const u8), (*(map)).fd, (*(map)).raddr);
 };
        atomic_set((((&raw mut (*(map)).state)) as *mut atomic_t), (2 as i32));
        return err;
    }
    atomic_set((((&raw mut (*(map)).state)) as *mut atomic_t), (0 as i32));
    mutex_lock((((&raw mut (*(fl)).map_mutex)) as *mut mutex));
    fastrpc_map_put(map);
    mutex_unlock((((&raw mut (*(fl)).map_mutex)) as *mut mutex));
    return (0 as i32);
}

// source line 5088
unsafe extern "C" fn fastrpc_req_mem_unmap(mut fl: *mut fastrpc_user, mut argp: *mut u8) -> i32 {
    let mut req: fastrpc_mem_unmap = core::mem::zeroed::<fastrpc_mem_unmap>();
    if ((atomic_read((((((&raw mut (*(fl)).state)) as *mut atomic_t)) as *const atomic_t))) != ((2 as i32))) {
        { {
}
_dev_err((((*((*(fl)).cctx)).dev) as *const device), ((b"%s: %s: trying to unmap buf before creating remote session\n\0".as_ptr()) as *const u8), ((b"fastrpc_req_mem_unmap\0".as_ptr()) as *const u8), (((&raw mut (*(get_current())).comm)) as *mut u8));
 };
        return ((112 as i32)).wrapping_neg();
    }
    if (copy_from_user((((((&raw mut (req))) as *mut fastrpc_mem_unmap)) as *mut core::ffi::c_void), ((argp) as *const core::ffi::c_void), (48u64))) != 0 {
        return ((14 as i32)).wrapping_neg();
    }
    return fastrpc_req_mem_unmap_impl(fl, (((&raw mut (req))) as *mut fastrpc_mem_unmap));
}

// source line 5104
unsafe extern "C" fn fastrpc_req_mem_map(mut fl: *mut fastrpc_user, mut argp: *mut u8) -> i32 {
    let mut req: fastrpc_mem_map = core::mem::zeroed::<fastrpc_mem_map>();
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut map: *mut fastrpc_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_map);
    let mut err: i32 = 0 as i32;
    '__lbl_err_invoke: {
        req = { let mut __init: fastrpc_mem_map = core::mem::zeroed();
__init.version = (0 as i32);
__init };
        dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
        map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_map);
        if ((atomic_read((((((&raw mut (*(fl)).state)) as *mut atomic_t)) as *const atomic_t))) != ((2 as i32))) {
            { {
}
_dev_err((((*((*(fl)).cctx)).dev) as *const device), ((b"%s: %s: trying to map buf before creating remote session\n\0".as_ptr()) as *const u8), ((b"fastrpc_req_mem_map\0".as_ptr()) as *const u8), (((&raw mut (*(get_current())).comm)) as *mut u8));
 };
            return ((112 as i32)).wrapping_neg();
        }
        if (copy_from_user((((((&raw mut (req))) as *mut fastrpc_mem_map)) as *mut core::ffi::c_void), ((argp) as *const core::ffi::c_void), (64u64))) != 0 {
            return ((14 as i32)).wrapping_neg();
        }
        if (((req).flags) == ((((131072 as i32)) as u32))) {
            return ((22 as i32)).wrapping_neg();
        }
        dev = ((*((((&raw mut (*((*(fl)).sctx)).smmucb)) as *mut fastrpc_smmu)).wrapping_offset(((0 as i32)) as isize))).dev;
        mutex_lock((((&raw mut (*(fl)).map_mutex)) as *mut mutex));
        err = fastrpc_map_create(fl, (req).fd, (req).vaddrin, (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf), (req).length, (((req).attrs) as u32), (((req).flags) as i32), (((&raw mut (map))) as *mut *mut fastrpc_map), ((1 as i32)) != 0);
        mutex_unlock((((&raw mut (*(fl)).map_mutex)) as *mut mutex));
        if (err) != 0 {
            { {
}
_dev_err(((dev) as *const device), ((b"failed to map buffer, fd = %d\n\0".as_ptr()) as *const u8), (req).fd);
 };
            return err;
        }
        if ((atomic_cmpxchg((((&raw mut (*(map)).state)) as *mut atomic_t), (0 as i32), (1 as i32))) != ((0 as i32))) {
            err = ((114 as i32)).wrapping_neg();
            break '__lbl_err_invoke;
        }
        (*(map)).va = (((req).vaddrin) as *mut core::ffi::c_void);
        err = fastrpc_mem_map_to_dsp(fl, (*(map)).fd, (req).offset, (req).flags, (req).vaddrin, (*(map)).phys, (*(map)).size, (((&raw mut (req).vaddrout)) as *mut u64));
        if (err) != 0 {
            { {
}
_dev_err(((dev) as *const device), ((b"failed to map buffer on dsp, fd = %d\n\0".as_ptr()) as *const u8), (*(map)).fd);
 };
            atomic_set((((&raw mut (*(map)).state)) as *mut atomic_t), (0 as i32));
            break '__lbl_err_invoke;
        }
        (*(map)).raddr = (req).vaddrout;
        atomic_set((((&raw mut (*(map)).state)) as *mut atomic_t), (2 as i32));
        if (copy_to_user(((argp) as *mut core::ffi::c_void), (((((&raw mut (req))) as *mut fastrpc_mem_map)) as *const core::ffi::c_void), (64u64))) != 0 {
            return ((14 as i32)).wrapping_neg();
        }
        return (0 as i32);
    } // label: err_invoke
    mutex_lock((((&raw mut (*(fl)).map_mutex)) as *mut mutex));
    fastrpc_map_put(map);
    mutex_unlock((((&raw mut (*(fl)).map_mutex)) as *mut mutex));
    return err;
    0 as i32
}

// source line 5177
unsafe extern "C" fn fastrpc_device_ioctl(mut file: *mut file, mut cmd: u32, mut arg: u64) -> i64 {
    let mut fl: *mut fastrpc_user = (((*(file)).private_data) as *mut fastrpc_user);
    let mut cctx: *mut fastrpc_channel_ctx = (*(fl)).cctx;
    let mut argp: *mut u8 = ((arg) as *mut u8);
    let mut err: i32 = 0 as i32;
    let mut process_init: i32 = (0 as i32);
    let mut flags: u64 = (0 as u64);
    fastrpc_channel_ctx_get(cctx);
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cctx)).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if (atomic_read((((((&raw mut (*(cctx)).teardown)) as *mut atomic_t)) as *const atomic_t))) != 0 {
        spin_unlock_irqrestore((((&raw mut (*(cctx)).lock)) as *mut spinlock), flags);
        fastrpc_channel_ctx_put(cctx);
        return ((((32 as i32)).wrapping_neg()) as i64);
    }
    fastrpc_channel_update_invoke_cnt(cctx, ((1 as i32)) != 0);
    spin_unlock_irqrestore((((&raw mut (*(cctx)).lock)) as *mut spinlock), flags);
    match ((cmd) as i128) {
        3222295043 => '__kf_sw_1: {
            trace_fastrpc_msg(((b"invoke: begin\0".as_ptr()) as *const u8));
            err = fastrpc_invoke(fl, argp);
            trace_fastrpc_msg(((b"invoke: end\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        3224916492 => '__kf_sw_1: {
            err = fastrpc_multimode_invoke(fl, argp);
            break '__kf_sw_1;
        },
        20996 => '__kf_sw_1: {
            err = fastrpc_init_attach(fl, (1 as i32));
            fastrpc_send_cpuinfo_to_dsp(fl);
            process_init = (1 as i32);
            break '__kf_sw_1;
        },
        21000 => '__kf_sw_1: {
            err = fastrpc_init_attach(fl, (3 as i32));
            process_init = (1 as i32);
            break '__kf_sw_1;
        },
        3222295049 => '__kf_sw_1: {
            err = fastrpc_init_create_static_process(fl, argp);
            process_init = (1 as i32);
            break '__kf_sw_1;
        },
        3222819333 => '__kf_sw_1: {
            err = fastrpc_init_create_process(fl, argp);
            process_init = (1 as i32);
            break '__kf_sw_1;
        },
        3222295041 => '__kf_sw_1: {
            err = fastrpc_dmabuf_alloc(fl, argp);
            break '__kf_sw_1;
        },
        3223343622 => '__kf_sw_1: {
            mutex_lock((((&raw mut (*(fl)).remote_map_mutex)) as *mut mutex));
            err = fastrpc_req_mmap(fl, argp);
            mutex_unlock((((&raw mut (*(fl)).remote_map_mutex)) as *mut mutex));
            break '__kf_sw_1;
        },
        3222295047 => '__kf_sw_1: {
            mutex_lock((((&raw mut (*(fl)).remote_map_mutex)) as *mut mutex));
            err = fastrpc_req_munmap(fl, argp);
            mutex_unlock((((&raw mut (*(fl)).remote_map_mutex)) as *mut mutex));
            break '__kf_sw_1;
        },
        3225440778 => '__kf_sw_1: {
            err = fastrpc_req_mem_map(fl, argp);
            break '__kf_sw_1;
        },
        3224392203 => '__kf_sw_1: {
            err = fastrpc_req_mem_unmap(fl, argp);
            break '__kf_sw_1;
        },
        3223081485 => '__kf_sw_1: {
            err = fastrpc_get_dsp_info(fl, argp);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            err = ((25 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    if (((process_init) != 0) && ((!((err) != 0)))) {
        err = fastrpc_device_create(fl);
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cctx)).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    fastrpc_channel_update_invoke_cnt(cctx, ((0 as i32)) != 0);
    spin_unlock_irqrestore((((&raw mut (*(cctx)).lock)) as *mut spinlock), flags);
    fastrpc_channel_ctx_put((*(fl)).cctx);
    return ((err) as i64);
}

// source line 5265
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fastrpc_init_privileged_gids(mut dev: *mut device, mut prop_name: *mut u8, mut gidlist: *mut gid_list) -> i32 {
    let mut err: i32 = 0 as i32;
    let mut len: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut gids: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_read_error: {
        err = (0 as i32);
        len = (0 as u32);
        gids = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        if (!(!(of_find_property((((*(dev)).of_node) as *const device_node), ((prop_name) as *const u8), (((((&raw mut (len))) as *mut u32)) as *mut i32))).is_null())) {
            return (0 as i32);
        }
        if ((len) == ((0 as u32))) {
            return (0 as i32);
        }
        { let __old = len; let __nv = { let __b: u32 = (((4u64)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; len = __nv; __nv };
        gids = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(((len) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(((len) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u32);
        if (!(!(gids).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (len))) { break '__kf_loop_1; }
                err = of_property_read_u32_index((((*(dev)).of_node) as *const device_node), ((prop_name) as *const u8), i, ((((gids).wrapping_offset((i) as isize))) as *mut u32));
                if (err) != 0 {
                    { {
}
_dev_err(((dev) as *const device), ((b"%s: failed to read GID %u\n\0".as_ptr()) as *const u8), ((b"fastrpc_init_privileged_gids\0".as_ptr()) as *const u8), i);
 };
                    break '__lbl_read_error;
                }
                { {
}
_dev_info(((dev) as *const device), ((b"adsprpc: %s: privileged GID: %u\n\0".as_ptr()) as *const u8), ((b"fastrpc_init_privileged_gids\0".as_ptr()) as *const u8), (*(gids).wrapping_offset((i) as isize)));
 };
            }
        }
        sort(((gids) as *mut core::ffi::c_void), ((len) as u64), (4u64), Some(uint_cmp_func), (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, i32)>::None));
        (*(gidlist)).gids = gids;
        (*(gidlist)).gidcount = len;
        return (0 as i32);
    } // label: read_error
    kfree(((gids) as *const core::ffi::c_void));
    return err;
    0 as i32
}

// source line 5318
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fastrpc_dev_map_dma(mut dev: *mut fastrpc_device, mut invoke_param: u64) -> i64 {
    let mut err: i32 = 0 as i32;
    let mut is_cnt_updated: bool = false;
    let mut p: fastrpc_dev_param = core::mem::zeroed::<fastrpc_dev_param>();
    let mut fl: *mut fastrpc_user = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_user);
    let mut map: *mut fastrpc_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_map);
    let mut raddr: u64 = 0 as u64;
    let mut irq_flags: u64 = 0 as u64;
    let mut cctx: *mut fastrpc_channel_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_channel_ctx);
    let mut glock: *mut spinlock = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spinlock);
    '__lbl_error: {
        err = (0 as i32);
        is_cnt_updated = ((0 as i32)) != 0;
        fl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_user);
        map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_map);
        raddr = (0 as u64);
        irq_flags = (0 as u64);
        cctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_channel_ctx);
        glock = (((&raw mut (g_frpc).glock)) as *mut spinlock);
        (p).map = ((invoke_param) as *mut fastrpc_dev_map_dma);
        {
            {
                (1 as i32);
                irq_flags = _raw_spin_lock_irqsave(spinlock_check(glock));
            }
            {
            }
            {
            }
        }
        if (((!(!(dev).is_null()))) || (((((*(dev)).dev_close) as i32)) != 0)) {
            err = ((3 as i32)).wrapping_neg();
            { {
}
_printk(((b"\x013%s : bad dev or device is already closed\0".as_ptr()) as *const u8), ((b"fastrpc_dev_map_dma\0".as_ptr()) as *const u8)) };
            spin_unlock_irqrestore(glock, irq_flags);
            return ((err) as i64);
        }
        fl = (*(dev)).fl;
        if (!(!(fl).is_null())) {
            err = ((9 as i32)).wrapping_neg();
            { {
}
_printk(((b"\x013%s : bad fl\0".as_ptr()) as *const u8), ((b"fastrpc_dev_map_dma\0".as_ptr()) as *const u8)) };
            spin_unlock_irqrestore(glock, irq_flags);
            return ((err) as i64);
        }
        cctx = (*(fl)).cctx;
        fastrpc_channel_ctx_get(cctx);
        (*(fl)).is_dma_invoke_pend = ((1 as i32)) != 0;
        spin_unlock_irqrestore(glock, irq_flags);
        {
            {
                (1 as i32);
                irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cctx)).lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        if (atomic_read((((((&raw mut (*(cctx)).teardown)) as *mut atomic_t)) as *const atomic_t))) != 0 {
            spin_unlock_irqrestore((((&raw mut (*(cctx)).lock)) as *mut spinlock), irq_flags);
            err = ((32 as i32)).wrapping_neg();
            break '__lbl_error;
        } else {
            fastrpc_channel_update_invoke_cnt(cctx, ((1 as i32)) != 0);
            is_cnt_updated = ((1 as i32)) != 0;
        }
        spin_unlock_irqrestore((((&raw mut (*(cctx)).lock)) as *mut spinlock), irq_flags);
        mutex_lock((((&raw mut (*(fl)).remote_map_mutex)) as *mut mutex));
        mutex_lock((((&raw mut (*(fl)).map_mutex)) as *mut mutex));
        err = fastrpc_map_create(fl, ((1 as i32)).wrapping_neg(), (0 as u64), (*((p).map)).buf, (*((p).map)).size, (*((p).map)).attrs, (6 as i32), (((&raw mut (map))) as *mut *mut fastrpc_map), ((1 as i32)) != 0);
        mutex_unlock((((&raw mut (*(fl)).map_mutex)) as *mut mutex));
        if (err) != 0 {
            break '__lbl_error;
        }
        if ((atomic_cmpxchg((((&raw mut (*(map)).state)) as *mut atomic_t), (0 as i32), (1 as i32))) != ((0 as i32))) {
            err = ((114 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        err = fastrpc_mem_map_to_dsp(fl, ((1 as i32)).wrapping_neg(), (0 as i32), (*(map)).flags, (0 as u64), (*(map)).phys, (*(map)).size, (((&raw mut (raddr))) as *mut u64));
        if (err) != 0 {
            { {
}
_printk(((b"\x013%s : failed to map buffer on DSP \0".as_ptr()) as *const u8), ((b"fastrpc_dev_map_dma\0".as_ptr()) as *const u8)) };
            atomic_set((((&raw mut (*(map)).state)) as *mut atomic_t), (0 as i32));
            break '__lbl_error;
        }
        (*(map)).raddr = raddr;
        (*((p).map)).v_dsp_addr = raddr;
        atomic_set((((&raw mut (*(map)).state)) as *mut atomic_t), (2 as i32));
    } // label: error
    if (((err) != 0) && (!(map).is_null())) {
        mutex_lock((((&raw mut (*(fl)).map_mutex)) as *mut mutex));
        fastrpc_map_put(map);
        mutex_unlock((((&raw mut (*(fl)).map_mutex)) as *mut mutex));
    }
    {
        {
            (1 as i32);
            irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cctx)).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if !(fl).is_null() {
        if ((((atomic_read((((((&raw mut (*(fl)).state)) as *mut atomic_t)) as *const atomic_t))) >= ((3 as i32)))) && (((((*(fl)).is_dma_invoke_pend) as i32)) != 0)) {
            complete((((&raw mut (*(fl)).dma_invoke)) as *mut completion));
        }
        (*(fl)).is_dma_invoke_pend = ((0 as i32)) != 0;
    }
    mutex_unlock((((&raw mut (*(fl)).remote_map_mutex)) as *mut mutex));
    if is_cnt_updated {
        fastrpc_channel_update_invoke_cnt(cctx, ((0 as i32)) != 0);
    }
    spin_unlock_irqrestore((((&raw mut (*(cctx)).lock)) as *mut spinlock), irq_flags);
    fastrpc_channel_ctx_put(cctx);
    return ((err) as i64);
    0 as i64
}

// source line 5436
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fastrpc_dev_unmap_dma(mut dev: *mut fastrpc_device, mut invoke_param: u64) -> i64 {
    let mut err: i32 = 0 as i32;
    let mut is_cnt_updated: bool = false;
    let mut p: fastrpc_dev_param = core::mem::zeroed::<fastrpc_dev_param>();
    let mut fl: *mut fastrpc_user = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_user);
    let mut map: *mut fastrpc_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_map);
    let mut irq_flags: u64 = 0 as u64;
    let mut cctx: *mut fastrpc_channel_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_channel_ctx);
    let mut glock: *mut spinlock = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spinlock);
    '__lbl_error: {
        err = (0 as i32);
        is_cnt_updated = ((0 as i32)) != 0;
        fl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_user);
        map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_map);
        irq_flags = (0 as u64);
        cctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_channel_ctx);
        glock = (((&raw mut (g_frpc).glock)) as *mut spinlock);
        (p).unmap = ((invoke_param) as *mut fastrpc_dev_unmap_dma);
        {
            {
                (1 as i32);
                irq_flags = _raw_spin_lock_irqsave(spinlock_check(glock));
            }
            {
            }
            {
            }
        }
        if (((!(!(dev).is_null()))) || (((((*(dev)).dev_close) as i32)) != 0)) {
            { {
}
_printk(((b"\x013%s : bad dev or device is already closed\0".as_ptr()) as *const u8), ((b"fastrpc_dev_unmap_dma\0".as_ptr()) as *const u8)) };
            err = ((3 as i32)).wrapping_neg();
            spin_unlock_irqrestore(glock, irq_flags);
            return ((err) as i64);
        }
        fl = (*(dev)).fl;
        if (!(!(fl).is_null())) {
            err = ((9 as i32)).wrapping_neg();
            { {
}
_printk(((b"\x013%s : bad fl \0".as_ptr()) as *const u8), ((b"fastrpc_dev_unmap_dma\0".as_ptr()) as *const u8)) };
            spin_unlock_irqrestore(glock, irq_flags);
            return ((err) as i64);
        }
        cctx = (*(fl)).cctx;
        fastrpc_channel_ctx_get(cctx);
        (*(fl)).is_dma_invoke_pend = ((1 as i32)) != 0;
        spin_unlock_irqrestore(glock, irq_flags);
        {
            {
                (1 as i32);
                irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cctx)).lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        if (atomic_read((((((&raw mut (*(cctx)).teardown)) as *mut atomic_t)) as *const atomic_t))) != 0 {
            spin_unlock_irqrestore((((&raw mut (*(cctx)).lock)) as *mut spinlock), irq_flags);
            err = ((32 as i32)).wrapping_neg();
            break '__lbl_error;
        } else {
            fastrpc_channel_update_invoke_cnt(cctx, ((1 as i32)) != 0);
            is_cnt_updated = ((1 as i32)) != 0;
        }
        spin_unlock_irqrestore((((&raw mut (*(cctx)).lock)) as *mut spinlock), irq_flags);
        mutex_lock((((&raw mut (*(fl)).remote_map_mutex)) as *mut mutex));
        mutex_lock((((&raw mut (*(fl)).map_mutex)) as *mut mutex));
        err = fastrpc_map_lookup(fl, ((1 as i32)).wrapping_neg(), (0 as u64), (0 as u64), (*((p).unmap)).buf, (6 as i32), (((&raw mut (map))) as *mut *mut fastrpc_map), ((0 as i32)) != 0);
        if (((!((err) != 0))) && (((atomic_cmpxchg((((&raw mut (*(map)).state)) as *mut atomic_t), (2 as i32), (3 as i32))) != ((2 as i32))))) {
            err = ((114 as i32)).wrapping_neg();
        }
        mutex_unlock((((&raw mut (*(fl)).map_mutex)) as *mut mutex));
        if (err) != 0 {
            break '__lbl_error;
        }
        err = fastrpc_req_munmap_dsp(fl, (*(map)).raddr, (*(map)).size);
        if (err) != 0 {
            { {
}
_printk(((b"\x013Unmap on DSP failed for buf phy:0x%llx, raddr:0x%llx, size:0x%llx\n\0".as_ptr()) as *const u8), (*(map)).phys, (*(map)).raddr, (*(map)).size) };
            atomic_set((((&raw mut (*(map)).state)) as *mut atomic_t), (2 as i32));
            break '__lbl_error;
        }
        atomic_set((((&raw mut (*(map)).state)) as *mut atomic_t), (0 as i32));
        mutex_lock((((&raw mut (*(fl)).map_mutex)) as *mut mutex));
        fastrpc_map_put(map);
        mutex_unlock((((&raw mut (*(fl)).map_mutex)) as *mut mutex));
    } // label: error
    {
        {
            (1 as i32);
            irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cctx)).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if !(fl).is_null() {
        if ((((atomic_read((((((&raw mut (*(fl)).state)) as *mut atomic_t)) as *const atomic_t))) >= ((3 as i32)))) && (((((*(fl)).is_dma_invoke_pend) as i32)) != 0)) {
            complete((((&raw mut (*(fl)).dma_invoke)) as *mut completion));
        }
        (*(fl)).is_dma_invoke_pend = ((0 as i32)) != 0;
    }
    mutex_unlock((((&raw mut (*(fl)).remote_map_mutex)) as *mut mutex));
    if is_cnt_updated {
        fastrpc_channel_update_invoke_cnt(cctx, ((0 as i32)) != 0);
    }
    spin_unlock_irqrestore((((&raw mut (*(cctx)).lock)) as *mut spinlock), irq_flags);
    fastrpc_channel_ctx_put(cctx);
    return ((err) as i64);
    0 as i64
}

// source line 5543
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fastrpc_dev_get_hlos_pid(mut dev: *mut fastrpc_device, mut invoke_param: u64) -> i64 {
    let mut err: i32 = (0 as i32);
    let mut p: fastrpc_dev_param = core::mem::zeroed::<fastrpc_dev_param>();
    let mut fl: *mut fastrpc_user = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_user);
    let mut irq_flags: u64 = (0 as u64);
    let mut cctx: *mut fastrpc_channel_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_channel_ctx);
    let mut glock: *mut spinlock = (((&raw mut (g_frpc).glock)) as *mut spinlock);
    {
        {
            (1 as i32);
            irq_flags = _raw_spin_lock_irqsave(spinlock_check(glock));
        }
        {
        }
        {
        }
    }
    if (((!(!(dev).is_null()))) || (((((*(dev)).dev_close) as i32)) != 0)) {
        { {
}
_printk(((b"\x013%s : bad dev or device is already closed\0".as_ptr()) as *const u8), ((b"fastrpc_dev_get_hlos_pid\0".as_ptr()) as *const u8)) };
        err = ((3 as i32)).wrapping_neg();
        spin_unlock_irqrestore(glock, irq_flags);
        return ((err) as i64);
    }
    fl = (*(dev)).fl;
    if (!(!(fl).is_null())) {
        err = ((9 as i32)).wrapping_neg();
        { {
}
_printk(((b"\x013%s : bad fl \0".as_ptr()) as *const u8), ((b"fastrpc_dev_get_hlos_pid\0".as_ptr()) as *const u8)) };
        spin_unlock_irqrestore(glock, irq_flags);
        return ((err) as i64);
    }
    cctx = (*(fl)).cctx;
    fastrpc_channel_ctx_get(cctx);
    (p).hpid = ((invoke_param) as *mut fastrpc_dev_get_hlos_pid);
    (*((p).hpid)).hlos_pid = (*(fl)).tgid;
    spin_unlock_irqrestore(glock, irq_flags);
    fastrpc_channel_ctx_put(cctx);
    return ((err) as i64);
}

// source line 5593
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fastrpc_driver_invoke(mut dev: *mut fastrpc_device, mut invoke_num: u32, mut invoke_param: u64) -> i64 {
    let mut err: i32 = (0 as i32);
    match ((invoke_num) as i128) {
        1 => '__kf_sw_1: {
            err = ((fastrpc_dev_map_dma(dev, invoke_param)) as i32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            err = ((fastrpc_dev_unmap_dma(dev, invoke_param)) as i32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            err = ((fastrpc_dev_get_hlos_pid(dev, invoke_param)) as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            err = ((25 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return ((err) as i64);
}

// source line 5628
unsafe extern "C" fn fastrpc_device_create(mut fl: *mut fastrpc_user) -> i32 {
    let mut err: i32 = (0 as i32);
    let mut frpc_dev: *mut fastrpc_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_device);
    frpc_dev = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((864u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((864u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut fastrpc_device);
    if (!(!(frpc_dev).is_null())) {
        err = ((12 as i32)).wrapping_neg();
        return err;
    }
    (*(frpc_dev)).fl = fl;
    (*(frpc_dev)).handle = (*(fl)).tgid_frpc;
    (*(fl)).device = frpc_dev;
    atomic_set((((&raw mut (*(fl)).state)) as *mut atomic_t), (2 as i32));
    return err;
}

// source line 5658
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fastrpc_driver_unregister(mut frpc_driver: *mut fastrpc_driver) {
    let mut frpc_dev: *mut fastrpc_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_device);
    let mut irq_flags: u64 = (0 as u64);
    let mut flags: u64 = (0 as u64);
    let mut cctx: *mut fastrpc_channel_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_channel_ctx);
    let mut fl: *mut fastrpc_user = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_user);
    let mut glock: *mut spinlock = (((&raw mut (g_frpc).glock)) as *mut spinlock);
    {
        {
            (1 as i32);
            irq_flags = _raw_spin_lock_irqsave(spinlock_check(glock));
        }
        {
        }
        {
        }
    }
    frpc_dev = (((*(frpc_driver)).device) as *mut fastrpc_device);
    if (!(!(frpc_dev).is_null())) {
        spin_unlock_irqrestore(glock, irq_flags);
        { {
}
_printk(((b"\x013passed invalid driver, fastrpc device not present\0".as_ptr()) as *const u8)) };
        return;
    }
    if (*(frpc_dev)).dev_close {
        spin_unlock_irqrestore(glock, irq_flags);
        kfree(((frpc_dev) as *const core::ffi::c_void));
        { {
}
_printk(((b"\x016Un-registering fastrpc driver with handle 0x%x\n\0".as_ptr()) as *const u8), (*(frpc_driver)).handle) };
        return;
    }
    fl = (*(frpc_dev)).fl;
    if (!(!(fl).is_null())) {
        spin_unlock_irqrestore(glock, irq_flags);
        { {
}
_printk(((b"\x013passed invalid driver, invalid process\0".as_ptr()) as *const u8)) };
        return;
    }
    cctx = (*((*(frpc_dev)).fl)).cctx;
    fastrpc_channel_ctx_get(cctx);
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cctx)).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    list_del_init((((&raw mut (*(frpc_driver)).hn)) as *mut list_head));
    spin_unlock_irqrestore((((&raw mut (*(cctx)).lock)) as *mut spinlock), flags);
    spin_unlock_irqrestore(glock, irq_flags);
    fastrpc_channel_ctx_put(cctx);
    { {
}
_printk(((b"\x016Un-registering fastrpc driver with handle 0x%x\n\0".as_ptr()) as *const u8), (*(frpc_driver)).handle) };
}

// source line 5722
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fastrpc_driver_register(mut frpc_driver: *mut fastrpc_driver) -> i32 {
    let mut err: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut irq_flags: u64 = 0 as u64;
    let mut user: *mut fastrpc_user = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_user);
    let mut cctx: *mut fastrpc_channel_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_channel_ctx);
    '__lbl_process_found: {
        err = (0 as i32);
        i = (0 as i32);
        irq_flags = (0 as u64);
        user = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_user);
        cctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_channel_ctx);
        if ((frpc_driver) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_driver))) {
            { {
}
_printk(((b"\x013%s : invalid registraion request\0".as_ptr()) as *const u8), ((b"fastrpc_driver_register\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        (*(frpc_driver)).device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
                cctx = (*((((&raw mut (g_frpc).gctx)) as *mut *mut fastrpc_channel_ctx)).wrapping_offset((i) as isize));
                if (!(!(cctx).is_null())) {
                    continue '__kf_loop_1;
                }
                {
                    {
                        (1 as i32);
                        irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cctx)).lock)) as *mut spinlock)));
                    }
                    {
                    }
                    {
                    }
                }
                {
                    user = { {
}
((((((((*((((&raw mut (*(cctx)).users)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_user) };
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut fastrpc_user = { {
}
(((((((((*(user)).user).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_user) }; user = __v; __v }; }
                        if !((!((list_is_head((((((&raw mut (*(user)).user)) as *mut list_head)) as *const list_head), (((((&raw mut (*(cctx)).users)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                        if (((*(user)).tgid_frpc) == ((*(frpc_driver)).handle)) {
                            break '__lbl_process_found;
                        }
                    }
                }
                spin_unlock_irqrestore((((&raw mut (*(cctx)).lock)) as *mut spinlock), irq_flags);
            }
        }
        { {
}
_printk(((b"\x013%s: no client found for handle 0x%x\0".as_ptr()) as *const u8), ((b"fastrpc_driver_register\0".as_ptr()) as *const u8), (*(frpc_driver)).handle) };
        return ((3 as i32)).wrapping_neg();
    } // label: process_found
    if ((atomic_read((((((&raw mut (*(user)).state)) as *mut atomic_t)) as *const atomic_t))) >= ((3 as i32))) {
        spin_unlock_irqrestore((((&raw mut (*(cctx)).lock)) as *mut spinlock), irq_flags);
        { {
}
_printk(((b"\x013%s : process already exited\0".as_ptr()) as *const u8), ((b"fastrpc_driver_register\0".as_ptr()) as *const u8)) };
        return ((3 as i32)).wrapping_neg();
    }
    (*(frpc_driver)).device = (((*(user)).device) as *mut device);
    list_add_tail((((&raw mut (*(frpc_driver)).hn)) as *mut list_head), (((&raw mut (*(user)).fastrpc_drivers)) as *mut list_head));
    spin_unlock_irqrestore((((&raw mut (*(cctx)).lock)) as *mut spinlock), irq_flags);
    (((*(frpc_driver)).probe).unwrap_unchecked())((*(user)).device);
    { {
}
_printk(((b"\x016fastrpc driver registered with handle 0x%x\n\0".as_ptr()) as *const u8), (*(frpc_driver)).handle) };
    return err;
    0 as i32
}

// source line 5775
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fastrpc_notify_users(mut user: *mut fastrpc_user) {
    let mut ctx: *mut fastrpc_invoke_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_invoke_ctx);
    let mut fl: *mut fastrpc_user = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_user);
    spin_lock((((&raw mut (*(user)).lock)) as *mut spinlock));
    {
        ctx = { {
}
((((((((*((((&raw mut (*(user)).pending)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_invoke_ctx) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut fastrpc_invoke_ctx = { {
}
(((((((((*(ctx)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_invoke_ctx) }; ctx = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(ctx)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(user)).pending)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            fl = (*(ctx)).fl;
            if ((((((((((atomic_read((((((&raw mut (*(fl)).state)) as *mut atomic_t)) as *const atomic_t))) >= ((3 as i32)))) && ((!(((((!(fl).is_null()) && (!((*(fl)).cctx).is_null()))) && ((atomic_read((((((&raw mut (*((*(fl)).cctx)).teardown)) as *mut atomic_t)) as *const atomic_t))) != 0))))))) && (((!((*(fl)).spd).is_null()) && ((((*((*(fl)).spd)).pdrcount) != ((*((*(fl)).spd)).prevpdrcount))))))) && ((((*(fl)).pd_type) != ((((3 as i32)) as u32)))))) && (((((*(ctx)).msg).handle) == ((((1 as i32)) as u32))))) {
                continue '__kf_loop_1;
            }
            (*(ctx)).retval = ((32 as i32)).wrapping_neg();
            (*(ctx)).is_work_done = ((1 as i32)) != 0;
            trace_fastrpc_context_complete((*((*((*(ctx)).fl)).cctx)).domain_id, ((ctx) as u64), (*(ctx)).retval, (((*(ctx)).pid) as u64), (((*(ctx)).pid) as u32), (*(ctx)).sc);
            complete((((&raw mut (*(ctx)).work)) as *mut completion));
        }
    }
    {
        ctx = { {
}
((((((((*((((&raw mut (*(user)).interrupted)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_invoke_ctx) };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut fastrpc_invoke_ctx = { {
}
(((((((((*(ctx)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_invoke_ctx) }; ctx = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(ctx)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(user)).interrupted)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            (*(ctx)).retval = ((32 as i32)).wrapping_neg();
            (*(ctx)).is_work_done = ((1 as i32)) != 0;
            trace_fastrpc_context_complete((*((*((*(ctx)).fl)).cctx)).domain_id, ((ctx) as u64), (*(ctx)).retval, (((*(ctx)).pid) as u64), (((*(ctx)).pid) as u32), (*(ctx)).sc);
            complete((((&raw mut (*(ctx)).work)) as *mut completion));
        }
    }
    spin_unlock((((&raw mut (*(user)).lock)) as *mut spinlock));
}

// source line 5810
unsafe extern "C" fn fastrpc_notify_pdr_drivers(mut cctx: *mut fastrpc_channel_ctx, mut servloc_name: *mut u8) {
    let mut fl: *mut fastrpc_user = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_user);
    let mut flags: u64 = 0 as u64;
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cctx)).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    {
        fl = { {
}
((((((((*((((&raw mut (*(cctx)).users)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_user) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut fastrpc_user = { {
}
(((((((((*(fl)).user).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_user) }; fl = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(fl)).user)) as *mut list_head)) as *const list_head), (((((&raw mut (*(cctx)).users)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((!((*(fl)).servloc_name).is_null()) && ((!((strcmp(((servloc_name) as *const u8), (((*(fl)).servloc_name) as *const u8))) != 0)))) {
                fastrpc_notify_users(fl);
            }
        }
    }
    spin_unlock_irqrestore((((&raw mut (*(cctx)).lock)) as *mut spinlock), flags);
}

// source line 5824
unsafe extern "C" fn fastrpc_pdr_cb(mut state: i32, mut service_path: *mut u8, mut r#priv: *mut core::ffi::c_void) {
    let mut spd: *mut fastrpc_static_pd = ((r#priv) as *mut fastrpc_static_pd);
    let mut cctx: *mut fastrpc_channel_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_channel_ctx);
    let mut flags: u64 = 0 as u64;
    if (!(!(spd).is_null())) {
        return;
    }
    cctx = (*(spd)).cctx;
    match ((state) as i128) {
        268435455 => '__kf_sw_1: {
            { {
}
_printk(((b"\x016fastrpc: %s: %s (%s) is down for PDR on %s\n\0".as_ptr()) as *const u8), ((b"fastrpc_pdr_cb\0".as_ptr()) as *const u8), (*(spd)).spdname, (*(spd)).servloc_name, (*((((&raw mut (domains))) as *mut *const u8)).wrapping_offset(((*(cctx)).domain_id) as isize))) };
            {
                {
                    (1 as i32);
                    flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cctx)).lock)) as *mut spinlock)));
                }
                {
                }
                {
                }
            }
            { let __lp = ((&raw mut (*(spd)).pdrcount)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            atomic_set((((&raw mut (*(spd)).ispdup)) as *mut atomic_t), (0 as i32));
            atomic_set((((&raw mut (*(spd)).is_attached)) as *mut atomic_t), (0 as i32));
            spin_unlock_irqrestore((((&raw mut (*(cctx)).lock)) as *mut spinlock), flags);
            if (!((strcmp((((*(spd)).servloc_name) as *const u8), ((b"audio_pdr_adsp\0".as_ptr()) as *const u8))) != 0)) {
                (*(cctx)).staticpd_status = ((0 as i32)) != 0;
            }
            fastrpc_notify_pdr_drivers(cctx, (*(spd)).servloc_name);
            break '__kf_sw_1;
        },
        536870911 => '__kf_sw_1: {
            { {
}
_printk(((b"\x016fastrpc: %s: %s (%s) is up for PDR on %s\n\0".as_ptr()) as *const u8), ((b"fastrpc_pdr_cb\0".as_ptr()) as *const u8), (*(spd)).spdname, (*(spd)).servloc_name, (*((((&raw mut (domains))) as *mut *const u8)).wrapping_offset(((*(cctx)).domain_id) as isize))) };
            atomic_set((((&raw mut (*(spd)).ispdup)) as *mut atomic_t), (1 as i32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return;
}

// source line 5871
unsafe extern "C" fn fastrpc_cb_probe(mut pdev: *mut platform_device) -> i32 {
    let mut cctx: *mut fastrpc_channel_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_channel_ctx);
    let mut sess: *mut fastrpc_pool_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_pool_ctx);
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut i: i32 = 0 as i32;
    let mut sessions: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    let mut pd_type: u32 = 0 as u32;
    let mut smmuidx: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut err: i32 = 0 as i32;
    let mut buf: *mut fastrpc_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_buf);
    let mut domain: *mut iommu_domain = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iommu_domain);
    let mut gen_pool: *mut gen_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen_pool);
    let mut frpc_gen_addr_pool: [i32; 2] = core::mem::zeroed::<[i32; 2]>();
    let mut smmu_alloc_range: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    let mut sgt: sg_table = core::mem::zeroed::<sg_table>();
    let mut smmucb: *mut fastrpc_smmu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_smmu);
    let mut debugfs_root: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    let mut debugfs_global_file: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    let mut dup_sess: *mut fastrpc_pool_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_pool_ctx);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__1: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__2: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_dma_alloc_bail: {
        '__lbl_iommu_map_bail: {
            '__lbl_genpool_create_bail: {
                '__lbl_genpool_add_bail: {
                    '__lbl_bail: {
                        sess = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_pool_ctx);
                        dev = (((&raw mut (*(pdev)).dev)) as *mut device);
                        sessions = (0 as i32);
                        pd_type = (0 as u32);
                        smmuidx = (0 as u32);
                        err = (0 as i32);
                        buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_buf);
                        domain = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iommu_domain);
                        gen_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen_pool);
                        frpc_gen_addr_pool = { let mut __init: [i32; 2] = core::mem::zeroed();
__init[0] = (0 as i32);
__init[1] = (0 as i32);
__init };
                        smmu_alloc_range = { let mut __init: [u32; 2] = core::mem::zeroed();
__init[0] = (0 as u32);
__init[1] = (0 as u32);
__init };
                        smmucb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_smmu);
                        debugfs_root = (g_frpc).debugfs_root;
                        debugfs_global_file = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
                        cctx = get_current_channel_ctx(dev);
                        if IS_ERR_OR_NULL(((cctx) as *const core::ffi::c_void)) {
                            return ((22 as i32)).wrapping_neg();
                        }
                        of_property_read_u32((((*(dev)).of_node) as *const device_node), ((b"qcom,nsessions\0".as_ptr()) as *const u8), (((((&raw mut (sessions))) as *mut i32)) as *mut u32));
                        if ((of_get_property((((*(dev)).of_node) as *const device_node), ((b"pd-type\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) != ((core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void))) {
                            err = of_property_read_u32((((*(dev)).of_node) as *const device_node), ((b"pd-type\0".as_ptr()) as *const u8), (((&raw mut (pd_type))) as *mut u32));
                            if (err) != 0 {
                                break '__lbl_bail;
                            }
                            (*(cctx)).pd_type = ((1 as i32)) != 0;
                        }
                        {
                            {
                                (1 as i32);
                                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cctx)).lock)) as *mut spinlock)));
                            }
                            {
                            }
                            {
                            }
                        }
                        if (((*(cctx)).sesscount) >= ((14 as i32))) {
                            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"too many sessions\n\0".as_ptr()) as *const u8));
 };
                            spin_unlock_irqrestore((((&raw mut (*(cctx)).lock)) as *mut spinlock), flags);
                            return ((28 as i32)).wrapping_neg();
                        }
                        {
                            i = (0 as i32);
                            let mut __kf_first_1: bool = true;
                            '__kf_loop_1: loop {
                                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((i) < ((*(cctx)).sesscount))) { break '__kf_loop_1; }
                                if ((pd_type) != ((((9 as i32)) as u32))) {
                                    break '__kf_loop_1;
                                }
                                if ((((*((((&raw mut (*(cctx)).session)) as *mut fastrpc_pool_ctx)).wrapping_offset((i) as isize))).pd_type) == (pd_type)) {
                                    sess = (((((((&raw mut (*(cctx)).session)) as *mut fastrpc_pool_ctx)).wrapping_offset((i) as isize))) as *mut fastrpc_pool_ctx);
                                    (*(cctx)).smmucb_pool = ((1 as i32)) != 0;
                                    break '__kf_loop_1;
                                }
                            }
                        }
                        if (!(!(sess).is_null())) {
                            sess = (((((((&raw mut (*(cctx)).session)) as *mut fastrpc_pool_ctx)).wrapping_offset(({ let __lp = ((&raw mut (*(cctx)).sesscount)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize))) as *mut fastrpc_pool_ctx);
                        }
                        if (((*(sess)).smmucount) == ((0 as u32))) {
                            (*(sess)).usecount = (0 as i32);
                            (*(sess)).pd_type = pd_type;
                        }
                        (*(sess)).secure = of_property_read_bool((((*(dev)).of_node) as *const device_node), ((b"qcom,secure-context-bank\0".as_ptr()) as *const u8));
                        smmuidx = { let __lp = ((&raw mut (*(sess)).smmucount)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        smmucb = (((((((&raw mut (*(sess)).smmucb)) as *mut fastrpc_smmu)).wrapping_offset((smmuidx) as isize))) as *mut fastrpc_smmu);
                        (*(smmucb)).valid = ((1 as i32)) != 0;
                        (*(smmucb)).dev = dev;
                        (*(smmucb)).sess = sess;
                        {
                            __mutex_init((((&raw mut (*(smmucb)).map_mutex)) as *mut mutex), ((b"&smmucb->map_mutex\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                        }
                        if (of_property_read_u32((((*(dev)).of_node) as *const device_node), ((b"reg\0".as_ptr()) as *const u8), (((((&raw mut (*(smmucb)).sid)) as *mut i32)) as *mut u32))) != 0 {
                            { {
}
_dev_info(((dev) as *const device), ((b"FastRPC Session ID not specified in DT\n\0".as_ptr()) as *const u8));
 };
                        }
                        if (!((of_property_read_u32_array((((*(dev)).of_node) as *const device_node), ((b"alloc-size-range\0".as_ptr()) as *const u8), (((&raw mut (smmu_alloc_range))) as *mut u32), (8u64))) != 0)) {
                            (*(smmucb)).minallocsize = (((*((((&raw mut (smmu_alloc_range))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u64);
                            (*(smmucb)).maxallocsize = (((*((((&raw mut (smmu_alloc_range))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as u64);
                        }
                        (*(smmucb)).totalbytes = (((4294967295 as u32)) as u64);
                        dev_set_drvdata(dev, ((smmucb) as *mut core::ffi::c_void));
                        if ((sessions) > ((0 as i32))) {
                            dup_sess = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_pool_ctx);
                            (*(sess)).sharedcb = ((1 as i32)) != 0;
                            {
                                i = (1 as i32);
                                let mut __kf_first_2: bool = true;
                                '__kf_loop_2: loop {
                                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                    if !(((i) < (sessions))) { break '__kf_loop_2; }
                                    if (((*(cctx)).sesscount) >= ((14 as i32))) {
                                        break '__kf_loop_2;
                                    }
                                    dup_sess = (((((((&raw mut (*(cctx)).session)) as *mut fastrpc_pool_ctx)).wrapping_offset(({ let __lp = ((&raw mut (*(cctx)).sesscount)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize))) as *mut fastrpc_pool_ctx);
                                    memcpy(((dup_sess) as *mut core::ffi::c_void), ((sess) as *const core::ffi::c_void), (800u64));
                                    {
                                        __mutex_init((((&raw mut ((*((((&raw mut (*(dup_sess)).smmucb)) as *mut fastrpc_smmu)).wrapping_offset(((0 as i32)) as isize))).map_mutex)) as *mut mutex), ((b"&dup_sess->smmucb[DEFAULT_SMMU_IDX].map_mutex\0".as_ptr()) as *const u8), (((&raw mut (__key__1))) as *mut lock_class_key));
                                    }
                                }
                            }
                        }
                        spin_unlock_irqrestore((((&raw mut (*(cctx)).lock)) as *mut spinlock), flags);
                        if ((of_get_property((((*(dev)).of_node) as *const device_node), ((b"qrtr-gen-pool\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) != ((core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void))) {
                            err = of_property_read_u32_array((((*(dev)).of_node) as *const device_node), ((b"frpc-gen-addr-pool\0".as_ptr()) as *const u8), (((((&raw mut (frpc_gen_addr_pool))) as *mut i32)) as *mut u32), (((2 as i32)) as u64));
                            if (err) != 0 {
                                { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"Error: parsing frpc-gen-addr-pool arguments failed for %s with err %d\n\0".as_ptr()) as *const u8), dev_name(((dev) as *const device)), err);
 };
                                break '__lbl_bail;
                            }
                            (*(smmucb)).genpool_iova = (((*((((&raw mut (frpc_gen_addr_pool))) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) as u64);
                            (*(smmucb)).genpool_size = (((*((((&raw mut (frpc_gen_addr_pool))) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) as u64);
                            buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((168u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((168u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut fastrpc_buf);
                            if IS_ERR_OR_NULL(((buf) as *const core::ffi::c_void)) {
                                err = ((12 as i32)).wrapping_neg();
                                { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"allocation failed for size 0x%zx\n\0".as_ptr()) as *const u8), (168u64));
 };
                                break '__lbl_bail;
                            }
                            INIT_LIST_HEAD((((&raw mut (*(buf)).attachments)) as *mut list_head));
                            INIT_LIST_HEAD((((&raw mut (*(buf)).node)) as *mut list_head));
                            {
                                __mutex_init((((&raw mut (*(buf)).lock)) as *mut mutex), ((b"&buf->lock\0".as_ptr()) as *const u8), (((&raw mut (__key__2))) as *mut lock_class_key));
                            }
                            (*(buf)).virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                            (*(buf)).phys = (0 as u64);
                            (*(buf)).size = (((*((((&raw mut (frpc_gen_addr_pool))) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) as u64);
                            (*(buf)).dev = (*(smmucb)).dev;
                            (*(buf)).raddr = (0 as u64);
                            (*(buf)).virt = dma_alloc_coherent((*(buf)).dev, (*(buf)).size, (((&raw mut (*(buf)).phys)) as *mut u64), (3264 as u32));
                            if IS_ERR_OR_NULL((((*(buf)).virt) as *const core::ffi::c_void)) {
                                { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"dma_alloc failed for size 0x%llx, returned %pK\n\0".as_ptr()) as *const u8), (*(buf)).size, (*(buf)).virt);
 };
                                err = ((105 as i32)).wrapping_neg();
                                break '__lbl_dma_alloc_bail;
                            }
                            err = dma_get_sgtable_attrs((*(smmucb)).dev, (((&raw mut (sgt))) as *mut sg_table), (*(buf)).virt, (*(buf)).phys, (*(buf)).size, (0 as u64));
                            if (err) != 0 {
                                { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"dma_get_sgtable_attrs failed with err %d\0".as_ptr()) as *const u8), err);
 };
                                break '__lbl_iommu_map_bail;
                            }
                            domain = iommu_get_domain_for_dev((*(smmucb)).dev);
                            if (!(!(domain).is_null())) {
                                { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"iommu_get_domain_for_dev failed \0".as_ptr()) as *const u8));
 };
                                break '__lbl_iommu_map_bail;
                            }
                            err = ((iommu_map_sg(domain, (((*((((&raw mut (frpc_gen_addr_pool))) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) as u64), (sgt).sgl, (sgt).nents, (7 as i32), (3264 as u32))) as i32);
                            if ((err) < ((0 as i32))) {
                                { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"iommu_map_sg failed with err %d\0".as_ptr()) as *const u8), err);
 };
                                break '__lbl_iommu_map_bail;
                            }
                            gen_pool = devm_gen_pool_create((*(smmucb)).dev, (0 as i32), ((1 as i32)).wrapping_neg(), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8));
                            if __kforge_is_err(((gen_pool) as *const core::ffi::c_void)) {
                                err = ((__kforge_ptr_err(((gen_pool) as *const core::ffi::c_void))) as i32);
                                { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"devm_gen_pool_create failed with err %d\0".as_ptr()) as *const u8), err);
 };
                                break '__lbl_genpool_create_bail;
                            }
                            err = gen_pool_add_virt(gen_pool, (((*(buf)).virt) as u64), (*(buf)).phys, (*(buf)).size, ((1 as i32)).wrapping_neg());
                            if (err) != 0 {
                                { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"gen_pool_add_virt failed with err %d\0".as_ptr()) as *const u8), err);
 };
                                break '__lbl_genpool_add_bail;
                            }
                            (*(smmucb)).frpc_genpool = gen_pool;
                            (*(smmucb)).frpc_genpool_buf = buf;
                            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"fastrpc_cb_probe qrtr-gen-pool end\n\0".as_ptr()) as *const u8));
 };
                        }
                        rc = dma_set_mask(dev, (4294967295 as u64));
                        if (rc) != 0 {
                            { {
}
_dev_err(((dev) as *const device), ((b"32-bit DMA enable failed\n\0".as_ptr()) as *const u8));
 };
                            return rc;
                        }
                        if ((!(debugfs_root).is_null()) && ((!(!((g_frpc).debugfs_global_file).is_null())))) {
                            debugfs_global_file = debugfs_create_file_full(((b"global\0".as_ptr()) as *const u8), (((420 as i32)) as u16), debugfs_root, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (fastrpc_debugfs_fops))) as *const file_operations));
                            if IS_ERR_OR_NULL(((debugfs_global_file) as *const core::ffi::c_void)) {
                                { {
}
_printk(((b"\x014Error: %s: %s: failed to create debugfs global file\n\0".as_ptr()) as *const u8), (((&raw mut (*(get_current())).comm)) as *mut u8), ((b"fastrpc_cb_probe\0".as_ptr()) as *const u8)) };
                                debugfs_global_file = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
                            }
                            (g_frpc).debugfs_global_file = debugfs_global_file;
                        }
                    } // label: bail
                    if (!((err) != 0)) {
                        { {
}
_dev_info(((dev) as *const device), ((b"Successfully added %s\0".as_ptr()) as *const u8), ((*(dev)).kobj).name);
 };
                    }
                    return err;
                } // label: genpool_add_bail
                gen_pool_destroy(gen_pool);
            } // label: genpool_create_bail
            iommu_unmap(domain, (*(smmucb)).genpool_iova, (*(smmucb)).genpool_size);
        } // label: iommu_map_bail
        dma_free_coherent((*(smmucb)).dev, (*(buf)).size, (*(buf)).virt, (((*(buf)).phys) & ((((4294967295 as u32)) as u64))));
    } // label: dma_alloc_bail
    kfree(((buf) as *const core::ffi::c_void));
    return err;
    0 as i32
}

// source line 6095
unsafe extern "C" fn fastrpc_genpool_free(mut smmucb: *mut fastrpc_smmu) {
    let mut buf: *mut fastrpc_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_buf);
    let mut domain: *mut iommu_domain = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iommu_domain);
    if (!(!(smmucb).is_null())) {
        return;
    }
    buf = (*(smmucb)).frpc_genpool_buf;
    if !((*(smmucb)).frpc_genpool).is_null() {
        gen_pool_destroy((*(smmucb)).frpc_genpool);
        (*(smmucb)).frpc_genpool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen_pool);
    }
    if ((!(buf).is_null()) && (!((*(smmucb)).dev).is_null())) {
        domain = iommu_get_domain_for_dev((*(smmucb)).dev);
        iommu_unmap(domain, (*(smmucb)).genpool_iova, (*(smmucb)).genpool_size);
        if ((*(buf)).phys) != 0 {
            dma_free_coherent((*(buf)).dev, (*(buf)).size, (*(buf)).virt, (((*(buf)).phys) & ((((4294967295 as u32)) as u64))));
        }
        kfree(((buf) as *const core::ffi::c_void));
        (*(smmucb)).frpc_genpool_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_buf);
    }
}

// source line 6119
unsafe extern "C" fn fastrpc_cb_remove(mut pdev: *mut platform_device) {
    let mut cctx: *mut fastrpc_channel_ctx = ((dev_get_drvdata(((((*(pdev)).dev).parent) as *const device))) as *mut fastrpc_channel_ctx);
    let mut smmucb: *mut fastrpc_smmu = ((dev_get_drvdata((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device))) as *mut fastrpc_smmu);
    let mut ismmucb: *mut fastrpc_smmu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_smmu);
    let mut sess: *mut fastrpc_pool_ctx = (*(smmucb)).sess;
    let mut flags: u64 = 0 as u64;
    let mut i: i32 = (0 as i32);
    let mut j: i32 = (0 as i32);
    if (((*(sess)).pd_type) == ((((1 as i32)) as u32))) {
        fastrpc_rootheap_buf_list_free(cctx);
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cctx)).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((14 as i32)))) { break '__kf_loop_1; }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < (((*((((&raw mut (*(cctx)).session)) as *mut fastrpc_pool_ctx)).wrapping_offset((i) as isize))).smmucount))) { break '__kf_loop_2; }
                    ismmucb = (((((((&raw mut ((*((((&raw mut (*(cctx)).session)) as *mut fastrpc_pool_ctx)).wrapping_offset((i) as isize))).smmucb)) as *mut fastrpc_smmu)).wrapping_offset((j) as isize))) as *mut fastrpc_smmu);
                    if (((*(ismmucb)).sid) != ((*(smmucb)).sid)) {
                        continue '__kf_loop_2;
                    }
                    spin_unlock_irqrestore((((&raw mut (*(cctx)).lock)) as *mut spinlock), flags);
                    mutex_lock((((&raw mut (*(ismmucb)).map_mutex)) as *mut mutex));
                    if !((*(ismmucb)).frpc_genpool).is_null() {
                        fastrpc_genpool_free(ismmucb);
                    }
                    (*(ismmucb)).dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
                    mutex_unlock((((&raw mut (*(ismmucb)).map_mutex)) as *mut mutex));
                    {
                        {
                            (1 as i32);
                            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cctx)).lock)) as *mut spinlock)));
                        }
                        {
                        }
                        {
                        }
                    }
                    (*(ismmucb)).valid = ((0 as i32)) != 0;
                    { let __lp = ((&raw mut (*(cctx)).sesscount)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                }
            }
        }
    }
    spin_unlock_irqrestore((((&raw mut (*(cctx)).lock)) as *mut spinlock), flags);
    { {
}
_dev_info((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"Successfully removed %s\0".as_ptr()) as *const u8), (((*(pdev)).dev).kobj).name);
 };
}

// source line 6167
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fastrpc_device_register(mut dev: *mut device, mut cctx: *mut fastrpc_channel_ctx, mut is_secured: bool, mut domain: *const u8) -> i32 {
    let mut fdev: *mut fastrpc_device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_device_node);
    let mut err: i32 = 0 as i32;
    fdev = ((devm_kzalloc(dev, (96u64), (3264 as u32))) as *mut fastrpc_device_node);
    if (!(!(fdev).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(fdev)).secure = is_secured;
    (*(fdev)).cctx = cctx;
    (*(cctx)).dev = dev;
    ((*(fdev)).miscdev).minor = (255 as i32);
    ((*(fdev)).miscdev).fops = (((&raw const (fastrpc_fops))) as *const file_operations);
    ((*(fdev)).miscdev).name = ((devm_kasprintf(dev, (3264 as u32), ((b"fastrpc-%s%s\0".as_ptr()) as *const u8), domain, (if (((is_secured) as i32)) != 0 { ((b"-secure\0".as_ptr()) as *mut u8) } else { ((b"\0".as_ptr()) as *mut u8) }))) as *const u8);
    if (!(!(((*(fdev)).miscdev).name).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    err = misc_register((((&raw mut (*(fdev)).miscdev)) as *mut miscdevice));
    if (!((err) != 0)) {
        if is_secured {
            (*(cctx)).secure_fdevice = fdev;
        } else {
            (*(cctx)).fdevice = fdev;
        }
    }
    return err;
}

// source line 6198
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fastrpc_lowest_capacity_corecount(mut dev: *mut device, mut cctx: *mut fastrpc_channel_ctx) {
    let mut cpu: u32 = (0 as u32);
    cpu = cpumask_first((((((&raw mut (__cpu_possible_mask))) as *mut cpumask)) as *const cpumask));
    {
        cpu = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cpu; let __nv = (__old).wrapping_add(1); cpu = __nv; __old }; }
            if !({ { let __v: u32 = ((find_next_bit((((&raw const (*((((((&raw mut (__cpu_possible_mask))) as *mut cpumask)) as *const cpumask))).bits)) as *const u64), (((((32 as i32)) as u32)) as u64), ((cpu) as u64))) as u32); cpu = __v; __v }; ((cpu) < ((((32 as i32)) as u32))) }) { break '__kf_loop_1; }
            if ((((*((((&raw mut (cpu_topology))) as *mut cpu_topology)).wrapping_offset((cpu) as isize))).cluster_id) == ((0 as i32))) {
                { let __lp = ((&raw mut (*(cctx)).lowest_capacity_core_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
        }
    }
    { {
}
_dev_info(((dev) as *const device), ((b"Lowest capacity core count: %u\n\0".as_ptr()) as *const u8), (*(cctx)).lowest_capacity_core_count);
 };
}

// source line 6211
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fastrpc_setup_service_locator(mut cctx: *mut fastrpc_channel_ctx, mut client_name: *mut u8, mut service_name: *mut u8, mut service_path: *mut u8, mut spd_session: i32) -> i32 {
    let mut err: i32 = 0 as i32;
    let mut handle: *mut pdr_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdr_handle);
    let mut service: *mut pdr_service = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdr_service);
    '__lbl_bail: {
        err = (0 as i32);
        handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdr_handle);
        service = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdr_service);
        handle = pdr_handle_alloc(Some(fastrpc_pdr_cb), (((((((((&raw mut (*(cctx)).spd)) as *mut fastrpc_static_pd)).wrapping_offset((spd_session) as isize))) as *mut fastrpc_static_pd)) as *mut core::ffi::c_void));
        if __kforge_is_err(((handle) as *const core::ffi::c_void)) {
            err = ((__kforge_ptr_err(((handle) as *const core::ffi::c_void))) as i32);
            break '__lbl_bail;
        }
        ((*((((&raw mut (*(cctx)).spd)) as *mut fastrpc_static_pd)).wrapping_offset((spd_session) as isize))).pdrhandle = ((handle) as *mut core::ffi::c_void);
        ((*((((&raw mut (*(cctx)).spd)) as *mut fastrpc_static_pd)).wrapping_offset((spd_session) as isize))).servloc_name = client_name;
        ((*((((&raw mut (*(cctx)).spd)) as *mut fastrpc_static_pd)).wrapping_offset((spd_session) as isize))).spdname = service_path;
        ((*((((&raw mut (*(cctx)).spd)) as *mut fastrpc_static_pd)).wrapping_offset((spd_session) as isize))).cctx = cctx;
        service = pdr_add_lookup(handle, ((service_name) as *const u8), ((service_path) as *const u8));
        if __kforge_is_err(((service) as *const core::ffi::c_void)) {
            err = ((__kforge_ptr_err(((service) as *const core::ffi::c_void))) as i32);
            break '__lbl_bail;
        }
        { {
}
_dev_info((((*(cctx)).dev) as *const device), ((b"%s: pdr_add_lookup enabled for %s (%s, %s)\n\0".as_ptr()) as *const u8), ((b"fastrpc_setup_service_locator\0".as_ptr()) as *const u8), service_name, client_name, service_path);
 };
    } // label: bail
    if (err) != 0 {
        { {
}
_dev_err((((*(cctx)).dev) as *const device), ((b"%s: failed for %s (%s, %s)with err %d\n\0".as_ptr()) as *const u8), ((b"fastrpc_setup_service_locator\0".as_ptr()) as *const u8), service_name, client_name, service_path, err);
 };
    }
    return err;
    0 as i32
}

// source line 6243
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fastrpc_register_wakeup_source(mut dev: *mut device, mut client_name: *const u8, mut device_wake_source: *mut *mut wakeup_source) {
    let mut wake_source: *mut wakeup_source = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wakeup_source);
    wake_source = wakeup_source_register(dev, client_name);
    if IS_ERR_OR_NULL(((wake_source) as *const core::ffi::c_void)) {
        { {
}
_dev_err(((dev) as *const device), ((b"wakeup_source_register failed for dev %s, client %s with err %ld\n\0".as_ptr()) as *const u8), dev_name(((dev) as *const device)), client_name, __kforge_ptr_err(((wake_source) as *const core::ffi::c_void)));
 };
        return;
    }
    (*(device_wake_source)) = wake_source;
}

// source line 6258
unsafe extern "C" fn fastrpc_notify_user_ctx(mut ctx: *mut fastrpc_invoke_ctx, mut retval: i32, mut rsp_flags: u32, mut early_wake_time: u32) {
    if (!(!((*(ctx)).cctx).is_null())) {
        return;
    }
    if (!((atomic_read((((((&raw mut (*((*(ctx)).cctx)).teardown)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
        fastrpc_pm_awake((*(ctx)).fl, (((*((*(ctx)).cctx)).secure) as u32));
    }
    (*(ctx)).retval = retval;
    (*(ctx)).rsp_flags = rsp_flags;
    trace_fastrpc_context_complete((*((*(ctx)).cctx)).domain_id, ((ctx) as u64), retval, (*(ctx)).ctxid, (((*(ctx)).pid) as u32), (*(ctx)).sc);
    match ((rsp_flags) as i128) {
        0 | 3 => '__kf_sw_1: {
            (*(ctx)).is_work_done = ((1 as i32)) != 0;
            trace_fastrpc_msg(((b"wakeup_task: begin\0".as_ptr()) as *const u8));
            complete((((&raw mut (*(ctx)).work)) as *mut completion));
            trace_fastrpc_msg(((b"wakeup_task: end\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            (*(ctx)).early_wake_time = early_wake_time;
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            trace_fastrpc_msg(((b"wakeup_task: begin\0".as_ptr()) as *const u8));
            complete((((&raw mut (*(ctx)).work)) as *mut completion));
            trace_fastrpc_msg(((b"wakeup_task: end\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
}

// source line 6293
unsafe extern "C" fn fastrpc_handle_signal_rpmsg(mut msg: u64, mut cctx: *mut fastrpc_channel_ctx) {
    let mut pid: u32 = ((((msg) >> (((32 as i32)) as u32))) as u32);
    let mut signal_id: u32 = ((((msg) & ((((4294967295 as u32)) as u64)))) as u32);
    let mut fl: *mut fastrpc_user = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_user);
    let mut irq_flags: u64 = (0 as u64);
    let mut process_found: bool = ((0 as i32)) != 0;
    let mut err: i32 = 0 as i32;
    if ((signal_id) >= ((((1024 as i32)) as u32))) {
        return;
    }
    {
        {
            (1 as i32);
            irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cctx)).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    {
        fl = { {
}
((((((((*((((&raw mut (*(cctx)).users)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_user) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut fastrpc_user = { {
}
(((((((((*(fl)).user).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_user) }; fl = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(fl)).user)) as *mut list_head)) as *const list_head), (((((&raw mut (*(cctx)).users)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((*(fl)).tgid_frpc) as u32)) == (pid)) {
                err = fastrpc_file_get(fl);
                if (err) != 0 {
                    { {
}
_dev_warn((((*(cctx)).dev) as *const device), ((b"Warning: %s: user-obj for fl (%pK) being released\n\0".as_ptr()) as *const u8), ((b"fastrpc_handle_signal_rpmsg\0".as_ptr()) as *const u8), fl);
 };
                    break '__kf_loop_1;
                }
                process_found = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    spin_unlock_irqrestore((((&raw mut (*(cctx)).lock)) as *mut spinlock), irq_flags);
    if (!(process_found)) {
        { {
}
_printk(((b"\x014Warning: %s: no active processes found for pid %u, signal id %u\0".as_ptr()) as *const u8), ((b"fastrpc_handle_signal_rpmsg\0".as_ptr()) as *const u8), pid, signal_id) };
        return;
    }
    {
        {
            (1 as i32);
            irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(fl)).dspsignals_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if !((*((((&raw mut (*(fl)).signal_groups)) as *mut *mut fastrpc_dspsignal)).wrapping_offset(({ let __a: u32 = signal_id; let __b: u32 = (((256 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize))).is_null() {
        let mut group: *mut fastrpc_dspsignal = (*((((&raw mut (*(fl)).signal_groups)) as *mut *mut fastrpc_dspsignal)).wrapping_offset(({ let __a: u32 = signal_id; let __b: u32 = (((256 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize));
        let mut sig: *mut fastrpc_dspsignal = ((((group).wrapping_offset(({ let __a: u32 = signal_id; let __b: u32 = (((256 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut fastrpc_dspsignal);
        if (((((*(sig)).state) == ((1 as i32)))) || ((((*(sig)).state) == ((2 as i32))))) {
            trace_fastrpc_dspsignal(((b"complete\0".as_ptr()) as *const u8), signal_id, (*(sig)).state, (0 as u32));
            complete((((&raw mut (*(sig)).comp)) as *mut completion));
            (*(sig)).state = (2 as i32);
        } else {
            if (((*(sig)).state) == ((0 as i32))) {
                { {
}
_printk(((b"\x013Received unknown signal %u for PID %u\n\0".as_ptr()) as *const u8), signal_id, pid) };
            }
        }
    } else {
        { {
}
_printk(((b"\x013Received unknown signal %u for PID %u\n\0".as_ptr()) as *const u8), signal_id, pid) };
    }
    spin_unlock_irqrestore((((&raw mut (*(fl)).dspsignals_lock)) as *mut spinlock), irq_flags);
    fastrpc_file_put(fl, ((1 as i32)) != 0);
}

// source line 6349
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fastrpc_handle_rpc_response(mut cctx: *mut fastrpc_channel_ctx, mut data: *mut core::ffi::c_void, mut len: i32) -> i32 {
    let mut rsp: *mut fastrpc_invoke_rsp = ((data) as *mut fastrpc_invoke_rsp);
    let mut rspv2: *mut fastrpc_invoke_rspv2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_invoke_rspv2);
    let mut notif: *mut dsp_notif_rsp = ((data) as *mut dsp_notif_rsp);
    let mut ctx: *mut fastrpc_invoke_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_invoke_ctx);
    let mut flags: u64 = (0 as u64);
    let mut idr: u64 = (0 as u64);
    let mut ctxid: u64 = (0 as u64);
    let mut rsp_flags: u32 = (0 as u32);
    let mut early_wake_time: u32 = (0 as u32);
    let mut version: u32 = (0 as u32);
    if ((((len) as u64)) == ((8u64))) {
        trace_fastrpc_transport_response((*(cctx)).domain_id, (*(((data) as *mut u64))), (0 as i32), (0 as u32), (0 as u32));
        fastrpc_handle_signal_rpmsg((*(((data) as *mut u64))), cctx);
        return (0 as i32);
    }
    if (((*(notif)).ctx) == ((((2882382797 as u32)) as u64))) {
        if (((((*(notif)).r#type) == ((((4 as i32)) as u32)))) && (((((len) as u64)) >= ((24u64))))) {
            fastrpc_notif_find_process((*(cctx)).domain_id, cctx, notif);
            return (0 as i32);
        } else {
            return ((2 as i32)).wrapping_neg();
        }
    }
    if ((((len) as u64)) < ((16u64))) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((((len) as u64)) >= ((24u64))) {
        rspv2 = ((data) as *mut fastrpc_invoke_rspv2);
        if !(rspv2).is_null() {
            early_wake_time = (*(rspv2)).early_wake_time;
            rsp_flags = (*(rspv2)).flags;
            version = (*(rspv2)).version;
        }
    }
    fastrpc_update_rxmsg_buf(cctx, (*(rsp)).ctx, (*(rsp)).retval, rsp_flags, early_wake_time, version, get_timestamp_in_ns());
    trace_fastrpc_transport_response((*(cctx)).domain_id, (*(rsp)).ctx, (*(rsp)).retval, rsp_flags, early_wake_time);
    idr = (((((*(rsp)).ctx) >> (((6 as i32)) as u32))) & ((((1023 as i32)) as u64)));
    ctxid = (((*(rsp)).ctx) & ((((!((15 as i32)))) as u64)));
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cctx)).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    ctx = ((idr_find((((((&raw mut (*(cctx)).ctx_idr)) as *mut idr)) as *const idr), idr)) as *mut fastrpc_invoke_ctx);
    if (!(!(ctx).is_null())) {
        spin_unlock_irqrestore((((&raw mut (*(cctx)).lock)) as *mut spinlock), flags);
        return (0 as i32);
    }
    if (((*(ctx)).ctxid) != (ctxid)) {
        spin_unlock_irqrestore((((&raw mut (*(cctx)).lock)) as *mut spinlock), flags);
        { {
}
_dev_info((((*(cctx)).dev) as *const device), ((b"Warning: rsp ctxid 0x%llx mismatch with local ctxid 0x%llx (full rsp ctx 0x%llx)\0".as_ptr()) as *const u8), ctxid, (*(ctx)).ctxid, (*(rsp)).ctx);
 };
        return (0 as i32);
    }
    if !(rspv2).is_null() {
        if (((*(rspv2)).version) != ((((2 as i32)) as u32))) {
            { {
}
_dev_err((((*(cctx)).dev) as *const device), ((b"Incorrect response version %d\n\0".as_ptr()) as *const u8), (*(rspv2)).version);
 };
            spin_unlock_irqrestore((((&raw mut (*(cctx)).lock)) as *mut spinlock), flags);
            return ((22 as i32)).wrapping_neg();
        }
    }
    fastrpc_notify_user_ctx(ctx, (*(rsp)).retval, rsp_flags, early_wake_time);
    spin_unlock_irqrestore((((&raw mut (*(cctx)).lock)) as *mut spinlock), flags);
    return (0 as i32);
}

// source line 6429
#[unsafe(no_mangle)]
unsafe extern "C" fn fastrpc_init() -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut debugfs_root: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    {
        spinlock_check((((&raw mut (g_frpc).glock)) as *mut spinlock));
        (*((((&raw mut (g_frpc).glock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    ret = __platform_driver_register((((&raw mut (fastrpc_cb_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"frpc_adsprpc\0".as_ptr()) as *const u8));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013fastrpc: failed to register cb driver\n\0".as_ptr()) as *const u8)) };
        return ret;
    }
    ret = fastrpc_transport_init();
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013fastrpc: failed to register rpmsg driver\n\0".as_ptr()) as *const u8)) };
        platform_driver_unregister((((&raw mut (fastrpc_cb_driver))) as *mut platform_driver));
        return ret;
    }
    debugfs_root = debugfs_create_dir(((b"fastrpc\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry));
    if IS_ERR_OR_NULL(((debugfs_root) as *const core::ffi::c_void)) {
        { {
}
_printk(((b"\x014Error: %s: %s: failed to create debugfs root dir\n\0".as_ptr()) as *const u8), (((&raw mut (*(get_current())).comm)) as *mut u8), ((b"fastrpc_init\0".as_ptr()) as *const u8)) };
        debugfs_remove(debugfs_root);
        debugfs_root = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    }
    (g_frpc).debugfs_root = debugfs_root;
    return (0 as i32);
}

// source line 6463
#[unsafe(no_mangle)]
unsafe extern "C" fn fastrpc_exit() {
    platform_driver_unregister((((&raw mut (fastrpc_cb_driver))) as *mut platform_driver));
    fastrpc_transport_deinit();
    debugfs_remove((g_frpc).debugfs_root);
}

