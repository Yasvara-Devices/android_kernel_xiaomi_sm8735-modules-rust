// ===========================================================================
// LAYER 1: Module Core Logic — ipa_dma
// Source: qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipa_dma.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_ipam_t19_init_completion"]
    fn init_completion(x: *mut completion);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut dbg_buff: [u8; 1024] = [0 as u8; 1024];
    pub static mut ipa3_dma_ctx: *mut ipa3_dma_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_dma_ctx);
    pub static mut ipa_dma_init_refcnt_ctrl: *mut ipa_dma_init_refcnt_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_dma_init_refcnt_ctrl);
    pub static mut dent: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    pub static mut dfile_info: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    #[unsafe(no_mangle)]
    pub static ipa3_ipadma_stats_ops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.read = Some(ipa3_dma_debugfs_read);
__init.write = Some(ipa3_dma_debugfs_reset_statistics);
__init } };
}
use __globals::dbg_buff;
use __globals::ipa3_dma_ctx;
use __globals::ipa_dma_init_refcnt_ctrl;
use __globals::dent;
use __globals::dfile_info;
pub use __globals::ipa3_ipadma_stats_ops;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_dma_init: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_dma_init ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_dma_enable: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_dma_enable ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_dma_disable: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_dma_disable ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_dma_sync_memcpy: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_dma_sync_memcpy ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_dma_async_memcpy: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_dma_async_memcpy ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_dma_destroy: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_dma_destroy ; .previous");

// source line 138
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_dma_setup() -> i32 {
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa3_dma_setup\0".as_ptr()) as *const u8), (140 as i32));
            }
        }
    }
    if !(ipa_dma_init_refcnt_ctrl).is_null() {
        {
            { {
}
_printk(((b"\x013ipa_dma %s:%d Setup already done\n\0".as_ptr()) as *const u8), ((b"ipa3_dma_setup\0".as_ptr()) as *const u8), (143 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d Setup already done\n\0".as_ptr()) as *const u8), ((b"ipa3_dma_setup\0".as_ptr()) as *const u8), (143 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d Setup already done\n\0".as_ptr()) as *const u8), ((b"ipa3_dma_setup\0".as_ptr()) as *const u8), (143 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    ipa_dma_init_refcnt_ctrl = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_dma_init_refcnt_ctrl);
    if (!(!(ipa_dma_init_refcnt_ctrl).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_dma %s:%d kzalloc error.\n\0".as_ptr()) as *const u8), ((b"ipa3_dma_setup\0".as_ptr()) as *const u8), (151 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d kzalloc error.\n\0".as_ptr()) as *const u8), ((b"ipa3_dma_setup\0".as_ptr()) as *const u8), (151 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d kzalloc error.\n\0".as_ptr()) as *const u8), ((b"ipa3_dma_setup\0".as_ptr()) as *const u8), (151 as i32));
                }
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(ipa_dma_init_refcnt_ctrl)).lock)) as *mut mutex), ((b"&ipa_dma_init_refcnt_ctrl->lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa3_dma_setup\0".as_ptr()) as *const u8), (157 as i32));
            }
        }
    }
    return (0 as i32);
}

// source line 170
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_dma_shutdown() {
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa3_dma_shutdown\0".as_ptr()) as *const u8), (172 as i32));
            }
        }
    }
    if (!(!(ipa_dma_init_refcnt_ctrl).is_null())) {
        return;
    }
    kfree(((ipa_dma_init_refcnt_ctrl) as *const core::ffi::c_void));
    ipa_dma_init_refcnt_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_dma_init_refcnt_ctrl);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa3_dma_shutdown\0".as_ptr()) as *const u8), (180 as i32));
            }
        }
    }
}

// source line 198
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_dma_init() -> i32 {
    let mut ipa_dma_ctx_t: *mut ipa3_dma_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_dma_ctx);
    let mut sys_in: ipa_sys_connect_params = core::mem::zeroed::<ipa_sys_connect_params>();
    let mut res: i32 = 0 as i32;
    let mut sync_sz: i32 = 0 as i32;
    let mut async_sz: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__1: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_init_unlock: {
        '__lbl_fail_mem_ctrl: {
            '__lbl_fail_alloc_dummy: {
                '__lbl_fail_sync_prod: {
                    '__lbl_fail_sync_cons: {
                        '__lbl_fail_async_prod: {
                            '__lbl_fail_async_cons: {
                                res = (0 as i32);
                                {
                                    (0 as i32);
                                    {
                                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_dma_init\0".as_ptr()) as *const u8), (206 as i32));
                                        }
                                    }
                                }
                                if (!(!(ipa_dma_init_refcnt_ctrl).is_null())) {
                                    {
                                        { {
}
_printk(((b"\x013ipa_dma %s:%d Setup isn't done yet!\n\0".as_ptr()) as *const u8), ((b"ipa_dma_init\0".as_ptr()) as *const u8), (209 as i32)) };
                                        {
                                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d Setup isn't done yet!\n\0".as_ptr()) as *const u8), ((b"ipa_dma_init\0".as_ptr()) as *const u8), (209 as i32));
                                            }
                                        }
                                        {
                                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d Setup isn't done yet!\n\0".as_ptr()) as *const u8), ((b"ipa_dma_init\0".as_ptr()) as *const u8), (209 as i32));
                                            }
                                        }
                                    }
                                    return ((22 as i32)).wrapping_neg();
                                }
                                mutex_lock((((&raw mut (*(ipa_dma_init_refcnt_ctrl)).lock)) as *mut mutex));
                                if (((*(ipa_dma_init_refcnt_ctrl)).ref_cnt) > ((0 as u32))) {
                                    {
                                        (0 as i32);
                                        {
                                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d Already initialized refcnt=%d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_init\0".as_ptr()) as *const u8), (216 as i32), (*(ipa_dma_init_refcnt_ctrl)).ref_cnt);
                                            }
                                        }
                                        {
                                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d Already initialized refcnt=%d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_init\0".as_ptr()) as *const u8), (216 as i32), (*(ipa_dma_init_refcnt_ctrl)).ref_cnt);
                                            }
                                        }
                                    }
                                    if (!(!(ipa3_dma_ctx).is_null())) {
                                        {
                                            { {
}
_printk(((b"\x013ipa_dma %s:%d Context missing. refcnt=%d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_init\0".as_ptr()) as *const u8), (219 as i32), (*(ipa_dma_init_refcnt_ctrl)).ref_cnt) };
                                            {
                                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d Context missing. refcnt=%d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_init\0".as_ptr()) as *const u8), (219 as i32), (*(ipa_dma_init_refcnt_ctrl)).ref_cnt);
                                                }
                                            }
                                            {
                                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d Context missing. refcnt=%d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_init\0".as_ptr()) as *const u8), (219 as i32), (*(ipa_dma_init_refcnt_ctrl)).ref_cnt);
                                                }
                                            }
                                        }
                                        res = ((14 as i32)).wrapping_neg();
                                    } else {
                                        { let __lp = ((&raw mut (*(ipa_dma_init_refcnt_ctrl)).ref_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                                    }
                                    break '__lbl_init_unlock;
                                }
                                if !(ipa3_dma_ctx).is_null() {
                                    {
                                        { {
}
_printk(((b"\x013ipa_dma %s:%d Context already exist\n\0".as_ptr()) as *const u8), ((b"ipa_dma_init\0".as_ptr()) as *const u8), (228 as i32)) };
                                        {
                                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d Context already exist\n\0".as_ptr()) as *const u8), ((b"ipa_dma_init\0".as_ptr()) as *const u8), (228 as i32));
                                            }
                                        }
                                        {
                                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d Context already exist\n\0".as_ptr()) as *const u8), ((b"ipa_dma_init\0".as_ptr()) as *const u8), (228 as i32));
                                            }
                                        }
                                    }
                                    res = ((14 as i32)).wrapping_neg();
                                    break '__lbl_init_unlock;
                                }
                                if (!(ipa_is_ready())) {
                                    {
                                        { {
}
_printk(((b"\x013ipa_dma %s:%d IPA is not ready yet\n\0".as_ptr()) as *const u8), ((b"ipa_dma_init\0".as_ptr()) as *const u8), (234 as i32)) };
                                        {
                                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d IPA is not ready yet\n\0".as_ptr()) as *const u8), ((b"ipa_dma_init\0".as_ptr()) as *const u8), (234 as i32));
                                            }
                                        }
                                        {
                                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d IPA is not ready yet\n\0".as_ptr()) as *const u8), ((b"ipa_dma_init\0".as_ptr()) as *const u8), (234 as i32));
                                            }
                                        }
                                    }
                                    res = ((22 as i32)).wrapping_neg();
                                    break '__lbl_init_unlock;
                                }
                                ipa_dma_ctx_t = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((248u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((248u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa3_dma_ctx);
                                if (!(!(ipa_dma_ctx_t).is_null())) {
                                    res = ((12 as i32)).wrapping_neg();
                                    break '__lbl_init_unlock;
                                }
                                (*(ipa_dma_ctx_t)).ipa_dma_xfer_wrapper_cache = __kmem_cache_create(((b"IPA DMA XFER WRAPPER\0".as_ptr()) as *const u8), (((88u64)) as u32), (0 as u32), (0 as u32), (Option::<unsafe extern "C" fn(*mut core::ffi::c_void)>::None));
                                if (!(!((*(ipa_dma_ctx_t)).ipa_dma_xfer_wrapper_cache).is_null())) {
                                    {
                                        { {
}
_printk(((b"\x013ipa %s:%d :failed to create ipa dma xfer wrapper cache.\n\0".as_ptr()) as *const u8), ((b"ipa_dma_init\0".as_ptr()) as *const u8), (250 as i32)) };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d :failed to create ipa dma xfer wrapper cache.\n\0".as_ptr()) as *const u8), ((b"ipa_dma_init\0".as_ptr()) as *const u8), (250 as i32));
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d :failed to create ipa dma xfer wrapper cache.\n\0".as_ptr()) as *const u8), ((b"ipa_dma_init\0".as_ptr()) as *const u8), (250 as i32));
                                                }
                                            }
                                        }
                                    }
                                    res = ((12 as i32)).wrapping_neg();
                                    break '__lbl_fail_mem_ctrl;
                                }
                                {
                                    __mutex_init((((&raw mut (*(ipa_dma_ctx_t)).enable_lock)) as *mut mutex), ((b"&ipa_dma_ctx_t->enable_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                                }
                                {
                                    spinlock_check((((&raw mut (*(ipa_dma_ctx_t)).async_lock)) as *mut spinlock));
                                    (*((((&raw mut (*(ipa_dma_ctx_t)).async_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
                                }
                                {
                                    __mutex_init((((&raw mut (*(ipa_dma_ctx_t)).sync_lock)) as *mut mutex), ((b"&ipa_dma_ctx_t->sync_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__1))) as *mut lock_class_key));
                                }
                                {
                                    spinlock_check((((&raw mut (*(ipa_dma_ctx_t)).pending_lock)) as *mut spinlock));
                                    (*((((&raw mut (*(ipa_dma_ctx_t)).pending_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
                                }
                                init_completion((((&raw mut (*(ipa_dma_ctx_t)).done)) as *mut completion));
                                (*(ipa_dma_ctx_t)).enable_ref_cnt = (0 as u32);
                                (*(ipa_dma_ctx_t)).destroy_pending = ((0 as i32)) != 0;
                                atomic_set((((&raw mut (*(ipa_dma_ctx_t)).async_memcpy_pending_cnt)) as *mut atomic_t), (0 as i32));
                                atomic_set((((&raw mut (*(ipa_dma_ctx_t)).sync_memcpy_pending_cnt)) as *mut atomic_t), (0 as i32));
                                atomic_set((((&raw mut (*(ipa_dma_ctx_t)).uc_memcpy_pending_cnt)) as *mut atomic_t), (0 as i32));
                                atomic_set((((&raw mut (*(ipa_dma_ctx_t)).total_async_memcpy)) as *mut atomic_t), (0 as i32));
                                atomic_set((((&raw mut (*(ipa_dma_ctx_t)).total_sync_memcpy)) as *mut atomic_t), (0 as i32));
                                atomic_set((((&raw mut (*(ipa_dma_ctx_t)).total_uc_memcpy)) as *mut atomic_t), (0 as i32));
                                sync_sz = (2048 as i32);
                                async_sz = (32760 as i32);
                                if ((ipa_get_hw_type()) == ((((12 as i32)) as u32))) {
                                    { let __old = sync_sz; let __nv = __old.wrapping_mul((2 as i32)); sync_sz = __nv; __nv };
                                    { let __old = async_sz; let __nv = __old.wrapping_mul((2 as i32)); async_sz = __nv; __nv };
                                    ((*(ipa_dma_ctx_t)).ipa_dma_dummy_src_sync).base = dma_alloc_coherent((*(ipa3_ctx)).pdev, (((32 as i32)) as u64), (((&raw mut ((*(ipa_dma_ctx_t)).ipa_dma_dummy_src_sync).phys_base)) as *mut u64), (3264 as u32));
                                    if (!(!(((*(ipa_dma_ctx_t)).ipa_dma_dummy_src_sync).base).is_null())) {
                                        {
                                            { {
}
_printk(((b"\x013ipa %s:%d DMA alloc fail %d bytes for prefetch WA\n\0".as_ptr()) as *const u8), ((b"ipa_dma_init\0".as_ptr()) as *const u8), (287 as i32), (8 as i32)) };
                                            if !(ipa3_ctx).is_null() {
                                                {
                                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d DMA alloc fail %d bytes for prefetch WA\n\0".as_ptr()) as *const u8), ((b"ipa_dma_init\0".as_ptr()) as *const u8), (287 as i32), (8 as i32));
                                                    }
                                                }
                                                {
                                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d DMA alloc fail %d bytes for prefetch WA\n\0".as_ptr()) as *const u8), ((b"ipa_dma_init\0".as_ptr()) as *const u8), (287 as i32), (8 as i32));
                                                    }
                                                }
                                            }
                                        }
                                        res = ((12 as i32)).wrapping_neg();
                                        break '__lbl_fail_alloc_dummy;
                                    }
                                    ((*(ipa_dma_ctx_t)).ipa_dma_dummy_dst_sync).base = (((((*(ipa_dma_ctx_t)).ipa_dma_dummy_src_sync).base) as *mut u8).wrapping_offset(((8 as i32)) as isize) as *mut core::ffi::c_void);
                                    ((*(ipa_dma_ctx_t)).ipa_dma_dummy_dst_sync).phys_base = ((((*(ipa_dma_ctx_t)).ipa_dma_dummy_src_sync).phys_base).wrapping_add((((8 as i32)) as u64)));
                                    ((*(ipa_dma_ctx_t)).ipa_dma_dummy_src_async).base = (((((*(ipa_dma_ctx_t)).ipa_dma_dummy_dst_sync).base) as *mut u8).wrapping_offset(((8 as i32)) as isize) as *mut core::ffi::c_void);
                                    ((*(ipa_dma_ctx_t)).ipa_dma_dummy_src_async).phys_base = ((((*(ipa_dma_ctx_t)).ipa_dma_dummy_dst_sync).phys_base).wrapping_add((((8 as i32)) as u64)));
                                    ((*(ipa_dma_ctx_t)).ipa_dma_dummy_dst_async).base = (((((*(ipa_dma_ctx_t)).ipa_dma_dummy_src_async).base) as *mut u8).wrapping_offset(((8 as i32)) as isize) as *mut core::ffi::c_void);
                                    ((*(ipa_dma_ctx_t)).ipa_dma_dummy_dst_async).phys_base = ((((*(ipa_dma_ctx_t)).ipa_dma_dummy_src_async).phys_base).wrapping_add((((8 as i32)) as u64)));
                                }
                                memset((((((&raw mut (sys_in))) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
                                (sys_in).client = (((44 as i32)) as u32);
                                (sys_in).desc_fifo_sz = ((sync_sz) as u32);
                                (((sys_in).ipa_ep_cfg).mode).mode = (((3 as i32)) as u32);
                                (((sys_in).ipa_ep_cfg).mode).dst = (((45 as i32)) as u32);
                                (sys_in).skip_ep_cfg = ((0 as i32)) != 0;
                                if (ipa_setup_sys_pipe((((&raw mut (sys_in))) as *mut ipa_sys_connect_params), (((&raw mut (*(ipa_dma_ctx_t)).ipa_dma_sync_prod_hdl)) as *mut u32))) != 0 {
                                    {
                                        { {
}
_printk(((b"\x013ipa_dma %s:%d :setup sync prod pipe failed\n\0".as_ptr()) as *const u8), ((b"ipa_dma_init\0".as_ptr()) as *const u8), (321 as i32)) };
                                        {
                                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d :setup sync prod pipe failed\n\0".as_ptr()) as *const u8), ((b"ipa_dma_init\0".as_ptr()) as *const u8), (321 as i32));
                                            }
                                        }
                                        {
                                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d :setup sync prod pipe failed\n\0".as_ptr()) as *const u8), ((b"ipa_dma_init\0".as_ptr()) as *const u8), (321 as i32));
                                            }
                                        }
                                    }
                                    res = ((1 as i32)).wrapping_neg();
                                    break '__lbl_fail_sync_prod;
                                }
                                memset((((((&raw mut (sys_in))) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
                                (sys_in).client = (((45 as i32)) as u32);
                                (sys_in).desc_fifo_sz = ((sync_sz) as u32);
                                (sys_in).skip_ep_cfg = ((0 as i32)) != 0;
                                (((sys_in).ipa_ep_cfg).mode).mode = (0 as u32);
                                (sys_in).notify = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, u64)>::None);
                                (sys_in).r#priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                                if (ipa_setup_sys_pipe((((&raw mut (sys_in))) as *mut ipa_sys_connect_params), (((&raw mut (*(ipa_dma_ctx_t)).ipa_dma_sync_cons_hdl)) as *mut u32))) != 0 {
                                    {
                                        { {
}
_printk(((b"\x013ipa_dma %s:%d :setup sync cons pipe failed.\n\0".as_ptr()) as *const u8), ((b"ipa_dma_init\0".as_ptr()) as *const u8), (336 as i32)) };
                                        {
                                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d :setup sync cons pipe failed.\n\0".as_ptr()) as *const u8), ((b"ipa_dma_init\0".as_ptr()) as *const u8), (336 as i32));
                                            }
                                        }
                                        {
                                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d :setup sync cons pipe failed.\n\0".as_ptr()) as *const u8), ((b"ipa_dma_init\0".as_ptr()) as *const u8), (336 as i32));
                                            }
                                        }
                                    }
                                    res = ((1 as i32)).wrapping_neg();
                                    break '__lbl_fail_sync_cons;
                                }
                                {
                                    (0 as i32);
                                    {
                                        if !(ipa3_get_ipc_logbuf()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d SYNC MEMCPY pipes are connected\n\0".as_ptr()) as *const u8), ((b"ipa_dma_init\0".as_ptr()) as *const u8), (341 as i32));
                                        }
                                    }
                                    {
                                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d SYNC MEMCPY pipes are connected\n\0".as_ptr()) as *const u8), ((b"ipa_dma_init\0".as_ptr()) as *const u8), (341 as i32));
                                        }
                                    }
                                }
                                memset((((((&raw mut (sys_in))) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
                                (sys_in).client = (((46 as i32)) as u32);
                                (sys_in).desc_fifo_sz = ((async_sz) as u32);
                                (((sys_in).ipa_ep_cfg).mode).mode = (((3 as i32)) as u32);
                                (((sys_in).ipa_ep_cfg).mode).dst = (((47 as i32)) as u32);
                                (sys_in).skip_ep_cfg = ((0 as i32)) != 0;
                                (sys_in).notify = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, u64)>::None);
                                if (ipa_setup_sys_pipe((((&raw mut (sys_in))) as *mut ipa_sys_connect_params), (((&raw mut (*(ipa_dma_ctx_t)).ipa_dma_async_prod_hdl)) as *mut u32))) != 0 {
                                    {
                                        { {
}
_printk(((b"\x013ipa_dma %s:%d :setup async prod pipe failed.\n\0".as_ptr()) as *const u8), ((b"ipa_dma_init\0".as_ptr()) as *const u8), (353 as i32)) };
                                        {
                                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d :setup async prod pipe failed.\n\0".as_ptr()) as *const u8), ((b"ipa_dma_init\0".as_ptr()) as *const u8), (353 as i32));
                                            }
                                        }
                                        {
                                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d :setup async prod pipe failed.\n\0".as_ptr()) as *const u8), ((b"ipa_dma_init\0".as_ptr()) as *const u8), (353 as i32));
                                            }
                                        }
                                    }
                                    res = ((1 as i32)).wrapping_neg();
                                    break '__lbl_fail_async_prod;
                                }
                                memset((((((&raw mut (sys_in))) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
                                (sys_in).client = (((47 as i32)) as u32);
                                (sys_in).desc_fifo_sz = ((async_sz) as u32);
                                (sys_in).skip_ep_cfg = ((0 as i32)) != 0;
                                (((sys_in).ipa_ep_cfg).mode).mode = (0 as u32);
                                (sys_in).notify = Some(ipa3_dma_async_memcpy_notify_cb);
                                (sys_in).r#priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                                if (ipa_setup_sys_pipe((((&raw mut (sys_in))) as *mut ipa_sys_connect_params), (((&raw mut (*(ipa_dma_ctx_t)).ipa_dma_async_cons_hdl)) as *mut u32))) != 0 {
                                    {
                                        { {
}
_printk(((b"\x013ipa_dma %s:%d :setup async cons pipe failed.\n\0".as_ptr()) as *const u8), ((b"ipa_dma_init\0".as_ptr()) as *const u8), (368 as i32)) };
                                        {
                                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d :setup async cons pipe failed.\n\0".as_ptr()) as *const u8), ((b"ipa_dma_init\0".as_ptr()) as *const u8), (368 as i32));
                                            }
                                        }
                                        {
                                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d :setup async cons pipe failed.\n\0".as_ptr()) as *const u8), ((b"ipa_dma_init\0".as_ptr()) as *const u8), (368 as i32));
                                            }
                                        }
                                    }
                                    res = ((1 as i32)).wrapping_neg();
                                    break '__lbl_fail_async_cons;
                                }
                                ipa3_dma_debugfs_init();
                                ipa3_dma_ctx = ipa_dma_ctx_t;
                                (*(ipa_dma_init_refcnt_ctrl)).ref_cnt = (((1 as i32)) as u32);
                                {
                                    (0 as i32);
                                    {
                                        if !(ipa3_get_ipc_logbuf()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d ASYNC MEMCPY pipes are connected\n\0".as_ptr()) as *const u8), ((b"ipa_dma_init\0".as_ptr()) as *const u8), (375 as i32));
                                        }
                                    }
                                    {
                                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d ASYNC MEMCPY pipes are connected\n\0".as_ptr()) as *const u8), ((b"ipa_dma_init\0".as_ptr()) as *const u8), (375 as i32));
                                        }
                                    }
                                }
                                {
                                    (0 as i32);
                                    {
                                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_dma_init\0".as_ptr()) as *const u8), (377 as i32));
                                        }
                                    }
                                }
                                break '__lbl_init_unlock;
                            } // label: fail_async_cons
                            ipa_teardown_sys_pipe((*(ipa_dma_ctx_t)).ipa_dma_async_prod_hdl);
                        } // label: fail_async_prod
                        ipa_teardown_sys_pipe((*(ipa_dma_ctx_t)).ipa_dma_sync_cons_hdl);
                    } // label: fail_sync_cons
                    ipa_teardown_sys_pipe((*(ipa_dma_ctx_t)).ipa_dma_sync_prod_hdl);
                } // label: fail_sync_prod
                dma_free_coherent((*(ipa3_ctx)).pdev, (((32 as i32)) as u64), ((*(ipa_dma_ctx_t)).ipa_dma_dummy_src_sync).base, ((*(ipa_dma_ctx_t)).ipa_dma_dummy_src_sync).phys_base);
            } // label: fail_alloc_dummy
            kmem_cache_destroy((*(ipa_dma_ctx_t)).ipa_dma_xfer_wrapper_cache);
        } // label: fail_mem_ctrl
        kfree(((ipa_dma_ctx_t) as *const core::ffi::c_void));
        ipa3_dma_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_dma_ctx);
    } // label: init_unlock
    mutex_unlock((((&raw mut (*(ipa_dma_init_refcnt_ctrl)).lock)) as *mut mutex));
    return res;
    0 as i32
}

// source line 410
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_dma_enable() -> i32 {
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_dma_enable\0".as_ptr()) as *const u8), (412 as i32));
            }
        }
    }
    if ((((ipa3_dma_ctx) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_dma_ctx)))) || ((((*(ipa_dma_init_refcnt_ctrl)).ref_cnt) < ((((1 as i32)) as u32))))) {
        {
            { {
}
_printk(((b"\x013ipa_dma %s:%d IPADMA isn't initialized, can't enable\n\0".as_ptr()) as *const u8), ((b"ipa_dma_enable\0".as_ptr()) as *const u8), (415 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d IPADMA isn't initialized, can't enable\n\0".as_ptr()) as *const u8), ((b"ipa_dma_enable\0".as_ptr()) as *const u8), (415 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d IPADMA isn't initialized, can't enable\n\0".as_ptr()) as *const u8), ((b"ipa_dma_enable\0".as_ptr()) as *const u8), (415 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(ipa3_dma_ctx)).enable_lock)) as *mut mutex));
    if (((*(ipa3_dma_ctx)).enable_ref_cnt) > ((0 as u32))) {
        {
            { {
}
_printk(((b"\x013ipa_dma %s:%d Already enabled refcnt=%d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_enable\0".as_ptr()) as *const u8), (421 as i32), (*(ipa3_dma_ctx)).enable_ref_cnt) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d Already enabled refcnt=%d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_enable\0".as_ptr()) as *const u8), (421 as i32), (*(ipa3_dma_ctx)).enable_ref_cnt);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d Already enabled refcnt=%d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_enable\0".as_ptr()) as *const u8), (421 as i32), (*(ipa3_dma_ctx)).enable_ref_cnt);
                }
            }
        }
        { let __lp = ((&raw mut (*(ipa3_dma_ctx)).enable_ref_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        mutex_unlock((((&raw mut (*(ipa3_dma_ctx)).enable_lock)) as *mut mutex));
        return (0 as i32);
    }
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_dma.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_dma.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_dma.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (426 as i32);
        (log_info).r#type = (((3 as i32)) as u32);
        (log_info).id_string = ((b"DMA\0".as_ptr()) as *const u8);
        ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    (*(ipa3_dma_ctx)).enable_ref_cnt = (((1 as i32)) as u32);
    mutex_unlock((((&raw mut (*(ipa3_dma_ctx)).enable_lock)) as *mut mutex));
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_dma_enable\0".as_ptr()) as *const u8), (430 as i32));
            }
        }
    }
    return (0 as i32);
}

// source line 435
unsafe extern "C" fn ipa3_dma_work_pending() -> bool {
    if (atomic_read((((((&raw mut (*(ipa3_dma_ctx)).sync_memcpy_pending_cnt)) as *mut atomic_t)) as *const atomic_t))) != 0 {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d pending sync\n\0".as_ptr()) as *const u8), ((b"ipa3_dma_work_pending\0".as_ptr()) as *const u8), (438 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d pending sync\n\0".as_ptr()) as *const u8), ((b"ipa3_dma_work_pending\0".as_ptr()) as *const u8), (438 as i32));
                }
            }
        }
        return ((1 as i32)) != 0;
    }
    if (atomic_read((((((&raw mut (*(ipa3_dma_ctx)).async_memcpy_pending_cnt)) as *mut atomic_t)) as *const atomic_t))) != 0 {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d pending async\n\0".as_ptr()) as *const u8), ((b"ipa3_dma_work_pending\0".as_ptr()) as *const u8), (442 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d pending async\n\0".as_ptr()) as *const u8), ((b"ipa3_dma_work_pending\0".as_ptr()) as *const u8), (442 as i32));
                }
            }
        }
        return ((1 as i32)) != 0;
    }
    if (atomic_read((((((&raw mut (*(ipa3_dma_ctx)).uc_memcpy_pending_cnt)) as *mut atomic_t)) as *const atomic_t))) != 0 {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d pending uc\n\0".as_ptr()) as *const u8), ((b"ipa3_dma_work_pending\0".as_ptr()) as *const u8), (446 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d pending uc\n\0".as_ptr()) as *const u8), ((b"ipa3_dma_work_pending\0".as_ptr()) as *const u8), (446 as i32));
                }
            }
        }
        return ((1 as i32)) != 0;
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d no pending work\n\0".as_ptr()) as *const u8), ((b"ipa3_dma_work_pending\0".as_ptr()) as *const u8), (449 as i32));
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 465
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_dma_disable() -> i32 {
    let mut flags: u64 = 0 as u64;
    let mut res: i32 = 0 as i32;
    let mut dec_clks: bool = false;
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_completed: {
        res = (0 as i32);
        dec_clks = ((0 as i32)) != 0;
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_dma_disable\0".as_ptr()) as *const u8), (471 as i32));
                }
            }
        }
        if ((((ipa3_dma_ctx) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_dma_ctx)))) || ((((*(ipa_dma_init_refcnt_ctrl)).ref_cnt) < ((((1 as i32)) as u32))))) {
            {
                { {
}
_printk(((b"\x013ipa_dma %s:%d IPADMA isn't initialized, can't disable\n\0".as_ptr()) as *const u8), ((b"ipa_dma_disable\0".as_ptr()) as *const u8), (474 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d IPADMA isn't initialized, can't disable\n\0".as_ptr()) as *const u8), ((b"ipa_dma_disable\0".as_ptr()) as *const u8), (474 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d IPADMA isn't initialized, can't disable\n\0".as_ptr()) as *const u8), ((b"ipa_dma_disable\0".as_ptr()) as *const u8), (474 as i32));
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(ipa3_dma_ctx)).enable_lock)) as *mut mutex));
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(ipa3_dma_ctx)).pending_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        if (((*(ipa3_dma_ctx)).enable_ref_cnt) > ((((1 as i32)) as u32))) {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d Multiple enablement done. refcnt=%d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_disable\0".as_ptr()) as *const u8), (481 as i32), (*(ipa3_dma_ctx)).enable_ref_cnt);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d Multiple enablement done. refcnt=%d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_disable\0".as_ptr()) as *const u8), (481 as i32), (*(ipa3_dma_ctx)).enable_ref_cnt);
                    }
                }
            }
            { let __lp = ((&raw mut (*(ipa3_dma_ctx)).enable_ref_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            break '__lbl_completed;
        }
        if (((*(ipa3_dma_ctx)).enable_ref_cnt) == ((0 as u32))) {
            {
                { {
}
_printk(((b"\x013ipa_dma %s:%d Already disabled\n\0".as_ptr()) as *const u8), ((b"ipa_dma_disable\0".as_ptr()) as *const u8), (487 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d Already disabled\n\0".as_ptr()) as *const u8), ((b"ipa_dma_disable\0".as_ptr()) as *const u8), (487 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d Already disabled\n\0".as_ptr()) as *const u8), ((b"ipa_dma_disable\0".as_ptr()) as *const u8), (487 as i32));
                    }
                }
            }
            res = ((1 as i32)).wrapping_neg();
            break '__lbl_completed;
        }
        if ipa3_dma_work_pending() {
            {
                { {
}
_printk(((b"\x013ipa_dma %s:%d There is pending work, can't disable.\n\0".as_ptr()) as *const u8), ((b"ipa_dma_disable\0".as_ptr()) as *const u8), (493 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d There is pending work, can't disable.\n\0".as_ptr()) as *const u8), ((b"ipa_dma_disable\0".as_ptr()) as *const u8), (493 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d There is pending work, can't disable.\n\0".as_ptr()) as *const u8), ((b"ipa_dma_disable\0".as_ptr()) as *const u8), (493 as i32));
                    }
                }
            }
            res = ((14 as i32)).wrapping_neg();
            break '__lbl_completed;
        }
        (*(ipa3_dma_ctx)).enable_ref_cnt = (0 as u32);
        dec_clks = ((1 as i32)) != 0;
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_dma_disable\0".as_ptr()) as *const u8), (499 as i32));
                }
            }
        }
    } // label: completed
    spin_unlock_irqrestore((((&raw mut (*(ipa3_dma_ctx)).pending_lock)) as *mut spinlock), flags);
    if dec_clks {
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_dma.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_dma.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_dma.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (504 as i32);
        (log_info).r#type = (((3 as i32)) as u32);
        (log_info).id_string = ((b"DMA\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    mutex_unlock((((&raw mut (*(ipa3_dma_ctx)).enable_lock)) as *mut mutex));
    return res;
    0 as i32
}

// source line 524
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_dma_sync_memcpy(mut dest: u64, mut src: u64, mut len: i32) -> i32 {
    let mut ep_idx: i32 = 0 as i32;
    let mut res: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut cons_sys: *mut ipa3_sys_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_sys_context);
    let mut prod_sys: *mut ipa3_sys_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_sys_context);
    let mut xfer_descr: *mut ipa3_dma_xfer_wrapper = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_dma_xfer_wrapper);
    let mut head_descr: *mut ipa3_dma_xfer_wrapper = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_dma_xfer_wrapper);
    let mut prod_xfer_elem: gsi_xfer_elem = core::mem::zeroed::<gsi_xfer_elem>();
    let mut cons_xfer_elem: gsi_xfer_elem = core::mem::zeroed::<gsi_xfer_elem>();
    let mut gsi_notify: gsi_chan_xfer_notify = core::mem::zeroed::<gsi_chan_xfer_notify>();
    let mut flags: u64 = 0 as u64;
    let mut stop_polling: bool = false;
    let mut prefetch_wa: bool = false;
    let mut __UNIQUE_ID_x__924: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__925: u64 = 0 as u64;
    let mut __UNIQUE_ID_x__927: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__928: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_fail_mem_alloc: {
        '__lbl_fail_send: {
            i = (0 as i32);
            xfer_descr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_dma_xfer_wrapper);
            head_descr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_dma_xfer_wrapper);
            stop_polling = ((0 as i32)) != 0;
            prefetch_wa = ((0 as i32)) != 0;
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_dma_sync_memcpy\0".as_ptr()) as *const u8), (540 as i32));
                    }
                }
            }
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d dest =  0x%llx, src = 0x%llx, len = %d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_sync_memcpy\0".as_ptr()) as *const u8), (542 as i32), dest, src, len);
                    }
                }
            }
            if ((ipa3_dma_ctx) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_dma_ctx))) {
                {
                    { {
}
_printk(((b"\x013ipa_dma %s:%d IPADMA isn't initialized, can't memcpy\n\0".as_ptr()) as *const u8), ((b"ipa_dma_sync_memcpy\0".as_ptr()) as *const u8), (544 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d IPADMA isn't initialized, can't memcpy\n\0".as_ptr()) as *const u8), ((b"ipa_dma_sync_memcpy\0".as_ptr()) as *const u8), (544 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d IPADMA isn't initialized, can't memcpy\n\0".as_ptr()) as *const u8), ((b"ipa_dma_sync_memcpy\0".as_ptr()) as *const u8), (544 as i32));
                        }
                    }
                }
                return ((1 as i32)).wrapping_neg();
            }
            if (((({ let mut __UNIQUE_ID_x__924: u64 = src;
let mut __UNIQUE_ID_y__925: u64 = dest;
{
    {
    }
}
(if ((__UNIQUE_ID_x__924) > (__UNIQUE_ID_y__925)) { __UNIQUE_ID_x__924 } else { __UNIQUE_ID_y__925 }) }).wrapping_sub({ let mut __UNIQUE_ID_x__927: u64 = src;
let mut __UNIQUE_ID_y__928: u64 = dest;
{
    {
    }
}
(if ((__UNIQUE_ID_x__927) < (__UNIQUE_ID_y__928)) { __UNIQUE_ID_x__927 } else { __UNIQUE_ID_y__928 }) }))) < (((len) as u64))) {
                {
                    { {
}
_printk(((b"\x013ipa_dma %s:%d invalid addresses - overlapping buffers\n\0".as_ptr()) as *const u8), ((b"ipa_dma_sync_memcpy\0".as_ptr()) as *const u8), (548 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d invalid addresses - overlapping buffers\n\0".as_ptr()) as *const u8), ((b"ipa_dma_sync_memcpy\0".as_ptr()) as *const u8), (548 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d invalid addresses - overlapping buffers\n\0".as_ptr()) as *const u8), ((b"ipa_dma_sync_memcpy\0".as_ptr()) as *const u8), (548 as i32));
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            if ((((len) > ((65535 as i32)))) || (((len) <= ((0 as i32))))) {
                {
                    { {
}
_printk(((b"\x013ipa_dma %s:%d invalid len, %d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_sync_memcpy\0".as_ptr()) as *const u8), (552 as i32), len) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d invalid len, %d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_sync_memcpy\0".as_ptr()) as *const u8), (552 as i32), len);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d invalid len, %d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_sync_memcpy\0".as_ptr()) as *const u8), (552 as i32), len);
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            {
                {
                    (1 as i32);
                    flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(ipa3_dma_ctx)).pending_lock)) as *mut spinlock)));
                }
                {
                }
                {
                }
            }
            if (!(((*(ipa3_dma_ctx)).enable_ref_cnt) != 0)) {
                {
                    { {
}
_printk(((b"\x013ipa_dma %s:%d can't memcpy, IPADMA isn't enabled\n\0".as_ptr()) as *const u8), ((b"ipa_dma_sync_memcpy\0".as_ptr()) as *const u8), (557 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d can't memcpy, IPADMA isn't enabled\n\0".as_ptr()) as *const u8), ((b"ipa_dma_sync_memcpy\0".as_ptr()) as *const u8), (557 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d can't memcpy, IPADMA isn't enabled\n\0".as_ptr()) as *const u8), ((b"ipa_dma_sync_memcpy\0".as_ptr()) as *const u8), (557 as i32));
                        }
                    }
                }
                spin_unlock_irqrestore((((&raw mut (*(ipa3_dma_ctx)).pending_lock)) as *mut spinlock), flags);
                return ((1 as i32)).wrapping_neg();
            }
            atomic_inc((((&raw mut (*(ipa3_dma_ctx)).sync_memcpy_pending_cnt)) as *mut atomic_t));
            spin_unlock_irqrestore((((&raw mut (*(ipa3_dma_ctx)).pending_lock)) as *mut spinlock), flags);
            ep_idx = ipa_get_ep_mapping((((45 as i32)) as u32));
            if ((((1 as i32)).wrapping_neg()) == (ep_idx)) {
                {
                    { {
}
_printk(((b"\x013ipa_dma %s:%d Client %u is not mapped\n\0".as_ptr()) as *const u8), ((b"ipa_dma_sync_memcpy\0".as_ptr()) as *const u8), (567 as i32), (45 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d Client %u is not mapped\n\0".as_ptr()) as *const u8), ((b"ipa_dma_sync_memcpy\0".as_ptr()) as *const u8), (567 as i32), (45 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d Client %u is not mapped\n\0".as_ptr()) as *const u8), ((b"ipa_dma_sync_memcpy\0".as_ptr()) as *const u8), (567 as i32), (45 as i32));
                        }
                    }
                }
                return ((14 as i32)).wrapping_neg();
            }
            cons_sys = ((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ep_idx) as isize))).sys;
            ep_idx = ipa_get_ep_mapping((((44 as i32)) as u32));
            if ((((1 as i32)).wrapping_neg()) == (ep_idx)) {
                {
                    { {
}
_printk(((b"\x013ipa_dma %s:%d Client %u is not mapped\n\0".as_ptr()) as *const u8), ((b"ipa_dma_sync_memcpy\0".as_ptr()) as *const u8), (575 as i32), (44 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d Client %u is not mapped\n\0".as_ptr()) as *const u8), ((b"ipa_dma_sync_memcpy\0".as_ptr()) as *const u8), (575 as i32), (44 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d Client %u is not mapped\n\0".as_ptr()) as *const u8), ((b"ipa_dma_sync_memcpy\0".as_ptr()) as *const u8), (575 as i32), (44 as i32));
                        }
                    }
                }
                return ((14 as i32)).wrapping_neg();
            }
            prod_sys = ((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ep_idx) as isize))).sys;
            xfer_descr = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = kmem_cache_alloc_noprof((*(ipa3_dma_ctx)).ipa_dma_xfer_wrapper_cache, (3520 as u32));
    {
    }
} else {
    _res = kmem_cache_alloc_noprof((*(ipa3_dma_ctx)).ipa_dma_xfer_wrapper_cache, (3520 as u32));
}
_res } }) as *mut ipa3_dma_xfer_wrapper);
            if (!(!(xfer_descr).is_null())) {
                {
                    { {
}
_printk(((b"\x013ipa_dma %s:%d failed to alloc xfer descr wrapper\n\0".as_ptr()) as *const u8), ((b"ipa_dma_sync_memcpy\0".as_ptr()) as *const u8), (583 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d failed to alloc xfer descr wrapper\n\0".as_ptr()) as *const u8), ((b"ipa_dma_sync_memcpy\0".as_ptr()) as *const u8), (583 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d failed to alloc xfer descr wrapper\n\0".as_ptr()) as *const u8), ((b"ipa_dma_sync_memcpy\0".as_ptr()) as *const u8), (583 as i32));
                        }
                    }
                }
                res = ((12 as i32)).wrapping_neg();
                break '__lbl_fail_mem_alloc;
            }
            (*(xfer_descr)).phys_addr_dest = dest;
            (*(xfer_descr)).phys_addr_src = src;
            (*(xfer_descr)).len = ((len) as u16);
            init_completion((((&raw mut (*(xfer_descr)).xfer_done)) as *mut completion));
            mutex_lock((((&raw mut (*(ipa3_dma_ctx)).sync_lock)) as *mut mutex));
            list_add_tail((((&raw mut (*(xfer_descr)).link)) as *mut list_head), (((&raw mut (*(cons_sys)).head_desc_list)) as *mut list_head));
            { let __lp = ((&raw mut (*(cons_sys)).len)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            (cons_xfer_elem).addr = dest;
            (cons_xfer_elem).len = ((len) as u16);
            (cons_xfer_elem).r#type = (0 as u32);
            (cons_xfer_elem).flags = (((512 as i32)) as u16);
            (prod_xfer_elem).addr = src;
            (prod_xfer_elem).len = ((len) as u16);
            (prod_xfer_elem).r#type = (0 as u32);
            (prod_xfer_elem).xfer_user_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            prefetch_wa = ((((ipa_get_hw_type()) == ((((12 as i32)) as u32)))) && (((len) < ((9 as i32)))));
            if prefetch_wa {
                (cons_xfer_elem).xfer_user_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                res = gsi_queue_xfer((*((*(cons_sys)).ep)).gsi_chan_hdl, (((1 as i32)) as u16), (((&raw mut (cons_xfer_elem))) as *mut gsi_xfer_elem), ((0 as i32)) != 0);
                if (res) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_dma %s:%d Failed: gsi_queue_xfer dest descr res:%d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_sync_memcpy\0".as_ptr()) as *const u8), (619 as i32), res) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d Failed: gsi_queue_xfer dest descr res:%d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_sync_memcpy\0".as_ptr()) as *const u8), (619 as i32), res);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d Failed: gsi_queue_xfer dest descr res:%d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_sync_memcpy\0".as_ptr()) as *const u8), (619 as i32), res);
                            }
                        }
                    }
                    break '__lbl_fail_send;
                }
                (cons_xfer_elem).addr = ((*(ipa3_dma_ctx)).ipa_dma_dummy_dst_sync).phys_base;
                (cons_xfer_elem).len = (((8 as i32)) as u16);
                (cons_xfer_elem).r#type = (0 as u32);
                (cons_xfer_elem).flags = (((512 as i32)) as u16);
                (cons_xfer_elem).xfer_user_data = ((xfer_descr) as *mut core::ffi::c_void);
                res = gsi_queue_xfer((*((*(cons_sys)).ep)).gsi_chan_hdl, (((1 as i32)) as u16), (((&raw mut (cons_xfer_elem))) as *mut gsi_xfer_elem), ((1 as i32)) != 0);
                if (res) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_dma %s:%d Failed: gsi_queue_xfer dummy dest descr res:%d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_sync_memcpy\0".as_ptr()) as *const u8), (633 as i32), res) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d Failed: gsi_queue_xfer dummy dest descr res:%d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_sync_memcpy\0".as_ptr()) as *const u8), (633 as i32), res);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d Failed: gsi_queue_xfer dummy dest descr res:%d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_sync_memcpy\0".as_ptr()) as *const u8), (633 as i32), res);
                            }
                        }
                    }
                    break '__lbl_fail_send;
                }
                (prod_xfer_elem).flags = (((1 as i32)) as u16);
                res = gsi_queue_xfer((*((*(prod_sys)).ep)).gsi_chan_hdl, (((1 as i32)) as u16), (((&raw mut (prod_xfer_elem))) as *mut gsi_xfer_elem), ((0 as i32)) != 0);
                if (res) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_dma %s:%d Failed: gsi_queue_xfer src descr res:%d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_sync_memcpy\0".as_ptr()) as *const u8), (642 as i32), res) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d Failed: gsi_queue_xfer src descr res:%d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_sync_memcpy\0".as_ptr()) as *const u8), (642 as i32), res);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d Failed: gsi_queue_xfer src descr res:%d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_sync_memcpy\0".as_ptr()) as *const u8), (642 as i32), res);
                            }
                        }
                    }
                    ipa_assert();
                    break '__lbl_fail_send;
                }
                (prod_xfer_elem).addr = ((*(ipa3_dma_ctx)).ipa_dma_dummy_src_sync).phys_base;
                (prod_xfer_elem).len = (((8 as i32)) as u16);
                (prod_xfer_elem).r#type = (0 as u32);
                (prod_xfer_elem).flags = (((512 as i32)) as u16);
                (prod_xfer_elem).xfer_user_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                res = gsi_queue_xfer((*((*(prod_sys)).ep)).gsi_chan_hdl, (((1 as i32)) as u16), (((&raw mut (prod_xfer_elem))) as *mut gsi_xfer_elem), ((1 as i32)) != 0);
                if (res) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_dma %s:%d Failed: gsi_queue_xfer dummy src descr res:%d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_sync_memcpy\0".as_ptr()) as *const u8), (657 as i32), res) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d Failed: gsi_queue_xfer dummy src descr res:%d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_sync_memcpy\0".as_ptr()) as *const u8), (657 as i32), res);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d Failed: gsi_queue_xfer dummy src descr res:%d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_sync_memcpy\0".as_ptr()) as *const u8), (657 as i32), res);
                            }
                        }
                    }
                    ipa_assert();
                    break '__lbl_fail_send;
                }
            } else {
                (cons_xfer_elem).xfer_user_data = ((xfer_descr) as *mut core::ffi::c_void);
                res = gsi_queue_xfer((*((*(cons_sys)).ep)).gsi_chan_hdl, (((1 as i32)) as u16), (((&raw mut (cons_xfer_elem))) as *mut gsi_xfer_elem), ((1 as i32)) != 0);
                if (res) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_dma %s:%d Failed: gsi_queue_xfer dest descr res:%d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_sync_memcpy\0".as_ptr()) as *const u8), (668 as i32), res) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d Failed: gsi_queue_xfer dest descr res:%d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_sync_memcpy\0".as_ptr()) as *const u8), (668 as i32), res);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d Failed: gsi_queue_xfer dest descr res:%d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_sync_memcpy\0".as_ptr()) as *const u8), (668 as i32), res);
                            }
                        }
                    }
                    break '__lbl_fail_send;
                }
                (prod_xfer_elem).flags = (((512 as i32)) as u16);
                res = gsi_queue_xfer((*((*(prod_sys)).ep)).gsi_chan_hdl, (((1 as i32)) as u16), (((&raw mut (prod_xfer_elem))) as *mut gsi_xfer_elem), ((1 as i32)) != 0);
                if (res) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_dma %s:%d Failed: gsi_queue_xfer src descr res:%d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_sync_memcpy\0".as_ptr()) as *const u8), (677 as i32), res) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d Failed: gsi_queue_xfer src descr res:%d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_sync_memcpy\0".as_ptr()) as *const u8), (677 as i32), res);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d Failed: gsi_queue_xfer src descr res:%d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_sync_memcpy\0".as_ptr()) as *const u8), (677 as i32), res);
                            }
                        }
                    }
                    ipa_assert();
                    break '__lbl_fail_send;
                }
            }
            head_descr = { {
}
((((((((*((((&raw mut (*(cons_sys)).head_desc_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_dma_xfer_wrapper) };
            if ((xfer_descr) != (head_descr)) {
                mutex_unlock((((&raw mut (*(ipa3_dma_ctx)).sync_lock)) as *mut mutex));
                wait_for_completion((((&raw mut (*(xfer_descr)).xfer_done)) as *mut completion));
                mutex_lock((((&raw mut (*(ipa3_dma_ctx)).sync_lock)) as *mut mutex));
                head_descr = { {
}
((((((((*((((&raw mut (*(cons_sys)).head_desc_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_dma_xfer_wrapper) };
                {
                    if core::hint::unlikely(((xfer_descr) != (head_descr))) {
                        ipa_assert();
                    }
                }
            }
            mutex_unlock((((&raw mut (*(ipa3_dma_ctx)).sync_lock)) as *mut mutex));
            '__kf_loop_1: loop {
                '__kf_dw_1: {
                    res = gsi_poll_channel((*((*(cons_sys)).ep)).gsi_chan_hdl, (((&raw mut (gsi_notify))) as *mut gsi_chan_xfer_notify));
                    if ((res) == ((0 as i32))) {
                        stop_polling = ((1 as i32)) != 0;
                    } else {
                        if ((res) != ((9 as i32))) {
                            { {
}
_printk(((b"\x013ipa_dma %s:%d Failed: gsi_poll_chanel, returned %d loop#:%d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_sync_memcpy\0".as_ptr()) as *const u8), (706 as i32), res, i) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d Failed: gsi_poll_chanel, returned %d loop#:%d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_sync_memcpy\0".as_ptr()) as *const u8), (706 as i32), res, i);
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d Failed: gsi_poll_chanel, returned %d loop#:%d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_sync_memcpy\0".as_ptr()) as *const u8), (706 as i32), res, i);
                                }
                            }
                        }
                    }
                    usleep_range((((1010 as i32)) as u64), (((1050 as i32)) as u64));
                    { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                }
                if !((!(stop_polling))) { break '__kf_loop_1; }
            }
            if prefetch_wa {
                if core::hint::unlikely((((((gsi_notify).bytes_xfered) as i32)) != ((8 as i32)))) {
                    ipa_assert();
                }
            } else {
                if core::hint::unlikely(((len) != ((((gsi_notify).bytes_xfered) as i32)))) {
                    ipa_assert();
                }
            }
            {
                if core::hint::unlikely(((dest) != ((*((((gsi_notify).xfer_user_data) as *mut ipa3_dma_xfer_wrapper))).phys_addr_dest))) {
                    ipa_assert();
                }
            }
            mutex_lock((((&raw mut (*(ipa3_dma_ctx)).sync_lock)) as *mut mutex));
            list_del((((&raw mut (*(head_descr)).link)) as *mut list_head));
            { let __lp = ((&raw mut (*(cons_sys)).len)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            kmem_cache_free((*(ipa3_dma_ctx)).ipa_dma_xfer_wrapper_cache, ((xfer_descr) as *mut core::ffi::c_void));
            if (!((list_empty((((((&raw mut (*(cons_sys)).head_desc_list)) as *mut list_head)) as *const list_head))) != 0)) {
                head_descr = { {
}
((((((((*((((&raw mut (*(cons_sys)).head_desc_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_dma_xfer_wrapper) };
                complete((((&raw mut (*(head_descr)).xfer_done)) as *mut completion));
            }
            mutex_unlock((((&raw mut (*(ipa3_dma_ctx)).sync_lock)) as *mut mutex));
            atomic_inc((((&raw mut (*(ipa3_dma_ctx)).total_sync_memcpy)) as *mut atomic_t));
            atomic_dec((((&raw mut (*(ipa3_dma_ctx)).sync_memcpy_pending_cnt)) as *mut atomic_t));
            if ((((((*(ipa3_dma_ctx)).destroy_pending) as i32)) != 0) && ((!(ipa3_dma_work_pending())))) {
                complete((((&raw mut (*(ipa3_dma_ctx)).done)) as *mut completion));
            }
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_dma_sync_memcpy\0".as_ptr()) as *const u8), (741 as i32));
                    }
                }
            }
            return res;
        } // label: fail_send
        list_del((((&raw mut (*(xfer_descr)).link)) as *mut list_head));
        { let __lp = ((&raw mut (*(cons_sys)).len)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        mutex_unlock((((&raw mut (*(ipa3_dma_ctx)).sync_lock)) as *mut mutex));
        kmem_cache_free((*(ipa3_dma_ctx)).ipa_dma_xfer_wrapper_cache, ((xfer_descr) as *mut core::ffi::c_void));
    } // label: fail_mem_alloc
    atomic_dec((((&raw mut (*(ipa3_dma_ctx)).sync_memcpy_pending_cnt)) as *mut atomic_t));
    if ((((((*(ipa3_dma_ctx)).destroy_pending) as i32)) != 0) && ((!(ipa3_dma_work_pending())))) {
        complete((((&raw mut (*(ipa3_dma_ctx)).done)) as *mut completion));
    }
    return res;
    0 as i32
}

// source line 773
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_dma_async_memcpy(mut dest: u64, mut src: u64, mut len: i32, mut user_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, mut user_param: *mut core::ffi::c_void) -> i32 {
    let mut ep_idx: i32 = 0 as i32;
    let mut res: i32 = 0 as i32;
    let mut xfer_descr: *mut ipa3_dma_xfer_wrapper = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_dma_xfer_wrapper);
    let mut prod_sys: *mut ipa3_sys_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_sys_context);
    let mut cons_sys: *mut ipa3_sys_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_sys_context);
    let mut xfer_elem_cons: gsi_xfer_elem = core::mem::zeroed::<gsi_xfer_elem>();
    let mut xfer_elem_prod: gsi_xfer_elem = core::mem::zeroed::<gsi_xfer_elem>();
    let mut flags: u64 = 0 as u64;
    let mut __UNIQUE_ID_x__931: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__932: u64 = 0 as u64;
    let mut __UNIQUE_ID_x__934: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__935: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_fail_mem_alloc: {
        '__lbl_fail_send: {
            res = (0 as i32);
            xfer_descr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_dma_xfer_wrapper);
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_dma_async_memcpy\0".as_ptr()) as *const u8), (784 as i32));
                    }
                }
            }
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d dest =  0x%llx, src = 0x%llx, len = %d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_async_memcpy\0".as_ptr()) as *const u8), (786 as i32), dest, src, len);
                    }
                }
            }
            if ((ipa3_dma_ctx) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_dma_ctx))) {
                {
                    { {
}
_printk(((b"\x013ipa_dma %s:%d IPADMA isn't initialized, can't memcpy\n\0".as_ptr()) as *const u8), ((b"ipa_dma_async_memcpy\0".as_ptr()) as *const u8), (788 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d IPADMA isn't initialized, can't memcpy\n\0".as_ptr()) as *const u8), ((b"ipa_dma_async_memcpy\0".as_ptr()) as *const u8), (788 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d IPADMA isn't initialized, can't memcpy\n\0".as_ptr()) as *const u8), ((b"ipa_dma_async_memcpy\0".as_ptr()) as *const u8), (788 as i32));
                        }
                    }
                }
                return ((1 as i32)).wrapping_neg();
            }
            if (((({ let mut __UNIQUE_ID_x__931: u64 = src;
let mut __UNIQUE_ID_y__932: u64 = dest;
{
    {
    }
}
(if ((__UNIQUE_ID_x__931) > (__UNIQUE_ID_y__932)) { __UNIQUE_ID_x__931 } else { __UNIQUE_ID_y__932 }) }).wrapping_sub({ let mut __UNIQUE_ID_x__934: u64 = src;
let mut __UNIQUE_ID_y__935: u64 = dest;
{
    {
    }
}
(if ((__UNIQUE_ID_x__934) < (__UNIQUE_ID_y__935)) { __UNIQUE_ID_x__934 } else { __UNIQUE_ID_y__935 }) }))) < (((len) as u64))) {
                {
                    { {
}
_printk(((b"\x013ipa_dma %s:%d invalid addresses - overlapping buffers\n\0".as_ptr()) as *const u8), ((b"ipa_dma_async_memcpy\0".as_ptr()) as *const u8), (792 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d invalid addresses - overlapping buffers\n\0".as_ptr()) as *const u8), ((b"ipa_dma_async_memcpy\0".as_ptr()) as *const u8), (792 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d invalid addresses - overlapping buffers\n\0".as_ptr()) as *const u8), ((b"ipa_dma_async_memcpy\0".as_ptr()) as *const u8), (792 as i32));
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            if ((((len) > ((65535 as i32)))) || (((len) <= ((0 as i32))))) {
                {
                    { {
}
_printk(((b"\x013ipa_dma %s:%d invalid len, %d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_async_memcpy\0".as_ptr()) as *const u8), (796 as i32), len) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d invalid len, %d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_async_memcpy\0".as_ptr()) as *const u8), (796 as i32), len);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d invalid len, %d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_async_memcpy\0".as_ptr()) as *const u8), (796 as i32), len);
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            if (!((user_cb).is_some())) {
                {
                    { {
}
_printk(((b"\x013ipa_dma %s:%d null pointer: user_cb\n\0".as_ptr()) as *const u8), ((b"ipa_dma_async_memcpy\0".as_ptr()) as *const u8), (800 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d null pointer: user_cb\n\0".as_ptr()) as *const u8), ((b"ipa_dma_async_memcpy\0".as_ptr()) as *const u8), (800 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d null pointer: user_cb\n\0".as_ptr()) as *const u8), ((b"ipa_dma_async_memcpy\0".as_ptr()) as *const u8), (800 as i32));
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            {
                {
                    (1 as i32);
                    flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(ipa3_dma_ctx)).pending_lock)) as *mut spinlock)));
                }
                {
                }
                {
                }
            }
            if (!(((*(ipa3_dma_ctx)).enable_ref_cnt) != 0)) {
                {
                    { {
}
_printk(((b"\x013ipa_dma %s:%d can't memcpy, IPA_DMA isn't enabled\n\0".as_ptr()) as *const u8), ((b"ipa_dma_async_memcpy\0".as_ptr()) as *const u8), (805 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d can't memcpy, IPA_DMA isn't enabled\n\0".as_ptr()) as *const u8), ((b"ipa_dma_async_memcpy\0".as_ptr()) as *const u8), (805 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d can't memcpy, IPA_DMA isn't enabled\n\0".as_ptr()) as *const u8), ((b"ipa_dma_async_memcpy\0".as_ptr()) as *const u8), (805 as i32));
                        }
                    }
                }
                spin_unlock_irqrestore((((&raw mut (*(ipa3_dma_ctx)).pending_lock)) as *mut spinlock), flags);
                return ((1 as i32)).wrapping_neg();
            }
            atomic_inc((((&raw mut (*(ipa3_dma_ctx)).async_memcpy_pending_cnt)) as *mut atomic_t));
            spin_unlock_irqrestore((((&raw mut (*(ipa3_dma_ctx)).pending_lock)) as *mut spinlock), flags);
            ep_idx = ipa_get_ep_mapping((((47 as i32)) as u32));
            if ((((1 as i32)).wrapping_neg()) == (ep_idx)) {
                {
                    { {
}
_printk(((b"\x013ipa_dma %s:%d Client %u is not mapped\n\0".as_ptr()) as *const u8), ((b"ipa_dma_async_memcpy\0".as_ptr()) as *const u8), (815 as i32), (47 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d Client %u is not mapped\n\0".as_ptr()) as *const u8), ((b"ipa_dma_async_memcpy\0".as_ptr()) as *const u8), (815 as i32), (47 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d Client %u is not mapped\n\0".as_ptr()) as *const u8), ((b"ipa_dma_async_memcpy\0".as_ptr()) as *const u8), (815 as i32), (47 as i32));
                        }
                    }
                }
                return ((14 as i32)).wrapping_neg();
            }
            cons_sys = ((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ep_idx) as isize))).sys;
            ep_idx = ipa_get_ep_mapping((((46 as i32)) as u32));
            if ((((1 as i32)).wrapping_neg()) == (ep_idx)) {
                {
                    { {
}
_printk(((b"\x013ipa_dma %s:%d Client %u is not mapped\n\0".as_ptr()) as *const u8), ((b"ipa_dma_async_memcpy\0".as_ptr()) as *const u8), (823 as i32), (46 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d Client %u is not mapped\n\0".as_ptr()) as *const u8), ((b"ipa_dma_async_memcpy\0".as_ptr()) as *const u8), (823 as i32), (46 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d Client %u is not mapped\n\0".as_ptr()) as *const u8), ((b"ipa_dma_async_memcpy\0".as_ptr()) as *const u8), (823 as i32), (46 as i32));
                        }
                    }
                }
                return ((14 as i32)).wrapping_neg();
            }
            prod_sys = ((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ep_idx) as isize))).sys;
            xfer_descr = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = kmem_cache_alloc_noprof((*(ipa3_dma_ctx)).ipa_dma_xfer_wrapper_cache, (3520 as u32));
    {
    }
} else {
    _res = kmem_cache_alloc_noprof((*(ipa3_dma_ctx)).ipa_dma_xfer_wrapper_cache, (3520 as u32));
}
_res } }) as *mut ipa3_dma_xfer_wrapper);
            if (!(!(xfer_descr).is_null())) {
                res = ((12 as i32)).wrapping_neg();
                break '__lbl_fail_mem_alloc;
            }
            (*(xfer_descr)).phys_addr_dest = dest;
            (*(xfer_descr)).phys_addr_src = src;
            (*(xfer_descr)).len = ((len) as u16);
            (*(xfer_descr)).callback = user_cb;
            (*(xfer_descr)).user1 = user_param;
            {
                {
                    (1 as i32);
                    flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(ipa3_dma_ctx)).async_lock)) as *mut spinlock)));
                }
                {
                }
                {
                }
            }
            list_add_tail((((&raw mut (*(xfer_descr)).link)) as *mut list_head), (((&raw mut (*(cons_sys)).head_desc_list)) as *mut list_head));
            { let __lp = ((&raw mut (*(cons_sys)).len)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            if ((((ipa_get_hw_type()) == ((((12 as i32)) as u32)))) && (((len) < ((9 as i32))))) {
                (xfer_elem_cons).addr = dest;
                (xfer_elem_cons).len = ((len) as u16);
                (xfer_elem_cons).r#type = (0 as u32);
                (xfer_elem_cons).flags = (((512 as i32)) as u16);
                (xfer_elem_cons).xfer_user_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                res = gsi_queue_xfer((*((*(cons_sys)).ep)).gsi_chan_hdl, (((1 as i32)) as u16), (((&raw mut (xfer_elem_cons))) as *mut gsi_xfer_elem), ((0 as i32)) != 0);
                if (res) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_dma %s:%d Failed: gsi_queue_xfer on dest descr res: %d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_async_memcpy\0".as_ptr()) as *const u8), (859 as i32), res) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d Failed: gsi_queue_xfer on dest descr res: %d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_async_memcpy\0".as_ptr()) as *const u8), (859 as i32), res);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d Failed: gsi_queue_xfer on dest descr res: %d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_async_memcpy\0".as_ptr()) as *const u8), (859 as i32), res);
                            }
                        }
                    }
                    break '__lbl_fail_send;
                }
                (xfer_elem_cons).addr = ((*(ipa3_dma_ctx)).ipa_dma_dummy_dst_async).phys_base;
                (xfer_elem_cons).len = (((8 as i32)) as u16);
                (xfer_elem_cons).r#type = (0 as u32);
                (xfer_elem_cons).flags = (((512 as i32)) as u16);
                (xfer_elem_cons).xfer_user_data = ((xfer_descr) as *mut core::ffi::c_void);
                res = gsi_queue_xfer((*((*(cons_sys)).ep)).gsi_chan_hdl, (((1 as i32)) as u16), (((&raw mut (xfer_elem_cons))) as *mut gsi_xfer_elem), ((1 as i32)) != 0);
                if (res) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_dma %s:%d Failed: gsi_queue_xfer on dummy dest descr res: %d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_async_memcpy\0".as_ptr()) as *const u8), (873 as i32), res) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d Failed: gsi_queue_xfer on dummy dest descr res: %d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_async_memcpy\0".as_ptr()) as *const u8), (873 as i32), res);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d Failed: gsi_queue_xfer on dummy dest descr res: %d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_async_memcpy\0".as_ptr()) as *const u8), (873 as i32), res);
                            }
                        }
                    }
                    break '__lbl_fail_send;
                }
                (xfer_elem_prod).addr = src;
                (xfer_elem_prod).len = ((len) as u16);
                (xfer_elem_prod).r#type = (0 as u32);
                (xfer_elem_prod).flags = (((1 as i32)) as u16);
                (xfer_elem_prod).xfer_user_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                res = gsi_queue_xfer((*((*(prod_sys)).ep)).gsi_chan_hdl, (((1 as i32)) as u16), (((&raw mut (xfer_elem_prod))) as *mut gsi_xfer_elem), ((0 as i32)) != 0);
                if (res) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_dma %s:%d Failed: gsi_queue_xfer on src descr res: %d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_async_memcpy\0".as_ptr()) as *const u8), (887 as i32), res) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d Failed: gsi_queue_xfer on src descr res: %d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_async_memcpy\0".as_ptr()) as *const u8), (887 as i32), res);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d Failed: gsi_queue_xfer on src descr res: %d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_async_memcpy\0".as_ptr()) as *const u8), (887 as i32), res);
                            }
                        }
                    }
                    ipa_assert();
                    break '__lbl_fail_send;
                }
                (xfer_elem_prod).addr = ((*(ipa3_dma_ctx)).ipa_dma_dummy_src_async).phys_base;
                (xfer_elem_prod).len = (((8 as i32)) as u16);
                (xfer_elem_prod).r#type = (0 as u32);
                (xfer_elem_prod).flags = (((512 as i32)) as u16);
                (xfer_elem_prod).xfer_user_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                res = gsi_queue_xfer((*((*(prod_sys)).ep)).gsi_chan_hdl, (((1 as i32)) as u16), (((&raw mut (xfer_elem_prod))) as *mut gsi_xfer_elem), ((1 as i32)) != 0);
                if (res) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_dma %s:%d Failed: gsi_queue_xfer on dummy src descr res: %d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_async_memcpy\0".as_ptr()) as *const u8), (902 as i32), res) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d Failed: gsi_queue_xfer on dummy src descr res: %d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_async_memcpy\0".as_ptr()) as *const u8), (902 as i32), res);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d Failed: gsi_queue_xfer on dummy src descr res: %d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_async_memcpy\0".as_ptr()) as *const u8), (902 as i32), res);
                            }
                        }
                    }
                    ipa_assert();
                    break '__lbl_fail_send;
                }
            } else {
                (xfer_elem_cons).addr = dest;
                (xfer_elem_cons).len = ((len) as u16);
                (xfer_elem_cons).r#type = (0 as u32);
                (xfer_elem_cons).flags = (((512 as i32)) as u16);
                (xfer_elem_cons).xfer_user_data = ((xfer_descr) as *mut core::ffi::c_void);
                res = gsi_queue_xfer((*((*(cons_sys)).ep)).gsi_chan_hdl, (((1 as i32)) as u16), (((&raw mut (xfer_elem_cons))) as *mut gsi_xfer_elem), ((1 as i32)) != 0);
                if (res) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_dma %s:%d Failed: gsi_queue_xfer on dummy dest descr res: %d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_async_memcpy\0".as_ptr()) as *const u8), (918 as i32), res) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d Failed: gsi_queue_xfer on dummy dest descr res: %d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_async_memcpy\0".as_ptr()) as *const u8), (918 as i32), res);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d Failed: gsi_queue_xfer on dummy dest descr res: %d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_async_memcpy\0".as_ptr()) as *const u8), (918 as i32), res);
                            }
                        }
                    }
                    ipa_assert();
                    break '__lbl_fail_send;
                }
                (xfer_elem_prod).addr = src;
                (xfer_elem_prod).len = ((len) as u16);
                (xfer_elem_prod).r#type = (0 as u32);
                (xfer_elem_prod).flags = (((512 as i32)) as u16);
                (xfer_elem_prod).xfer_user_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                res = gsi_queue_xfer((*((*(prod_sys)).ep)).gsi_chan_hdl, (((1 as i32)) as u16), (((&raw mut (xfer_elem_prod))) as *mut gsi_xfer_elem), ((1 as i32)) != 0);
                if (res) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_dma %s:%d Failed: gsi_queue_xfer on dummy src descr res: %d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_async_memcpy\0".as_ptr()) as *const u8), (932 as i32), res) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d Failed: gsi_queue_xfer on dummy src descr res: %d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_async_memcpy\0".as_ptr()) as *const u8), (932 as i32), res);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d Failed: gsi_queue_xfer on dummy src descr res: %d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_async_memcpy\0".as_ptr()) as *const u8), (932 as i32), res);
                            }
                        }
                    }
                    ipa_assert();
                    break '__lbl_fail_send;
                }
            }
            spin_unlock_irqrestore((((&raw mut (*(ipa3_dma_ctx)).async_lock)) as *mut spinlock), flags);
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_dma_async_memcpy\0".as_ptr()) as *const u8), (939 as i32));
                    }
                }
            }
            return res;
        } // label: fail_send
        list_del((((&raw mut (*(xfer_descr)).link)) as *mut list_head));
        spin_unlock_irqrestore((((&raw mut (*(ipa3_dma_ctx)).async_lock)) as *mut spinlock), flags);
        kmem_cache_free((*(ipa3_dma_ctx)).ipa_dma_xfer_wrapper_cache, ((xfer_descr) as *mut core::ffi::c_void));
    } // label: fail_mem_alloc
    atomic_dec((((&raw mut (*(ipa3_dma_ctx)).async_memcpy_pending_cnt)) as *mut atomic_t));
    if ((((((*(ipa3_dma_ctx)).destroy_pending) as i32)) != 0) && ((!(ipa3_dma_work_pending())))) {
        complete((((&raw mut (*(ipa3_dma_ctx)).done)) as *mut completion));
    }
    return res;
    0 as i32
}

// source line 966
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_dma_uc_memcpy(mut dest: u64, mut src: u64, mut len: i32) -> i32 {
    let mut res: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    let mut __UNIQUE_ID_x__938: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__939: u64 = 0 as u64;
    let mut __UNIQUE_ID_x__941: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__942: u64 = 0 as u64;
    '__lbl_dec_and_exit: {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa3_dma_uc_memcpy\0".as_ptr()) as *const u8), (971 as i32));
                }
            }
        }
        if ((ipa3_dma_ctx) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_dma_ctx))) {
            {
                { {
}
_printk(((b"\x013ipa_dma %s:%d IPADMA isn't initialized, can't memcpy\n\0".as_ptr()) as *const u8), ((b"ipa3_dma_uc_memcpy\0".as_ptr()) as *const u8), (973 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d IPADMA isn't initialized, can't memcpy\n\0".as_ptr()) as *const u8), ((b"ipa3_dma_uc_memcpy\0".as_ptr()) as *const u8), (973 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d IPADMA isn't initialized, can't memcpy\n\0".as_ptr()) as *const u8), ((b"ipa3_dma_uc_memcpy\0".as_ptr()) as *const u8), (973 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        if (((({ let mut __UNIQUE_ID_x__938: u64 = src;
let mut __UNIQUE_ID_y__939: u64 = dest;
{
    {
    }
}
(if ((__UNIQUE_ID_x__938) > (__UNIQUE_ID_y__939)) { __UNIQUE_ID_x__938 } else { __UNIQUE_ID_y__939 }) }).wrapping_sub({ let mut __UNIQUE_ID_x__941: u64 = src;
let mut __UNIQUE_ID_y__942: u64 = dest;
{
    {
    }
}
(if ((__UNIQUE_ID_x__941) < (__UNIQUE_ID_y__942)) { __UNIQUE_ID_x__941 } else { __UNIQUE_ID_y__942 }) }))) < (((len) as u64))) {
            {
                { {
}
_printk(((b"\x013ipa_dma %s:%d invalid addresses - overlapping buffers\n\0".as_ptr()) as *const u8), ((b"ipa3_dma_uc_memcpy\0".as_ptr()) as *const u8), (977 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d invalid addresses - overlapping buffers\n\0".as_ptr()) as *const u8), ((b"ipa3_dma_uc_memcpy\0".as_ptr()) as *const u8), (977 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d invalid addresses - overlapping buffers\n\0".as_ptr()) as *const u8), ((b"ipa3_dma_uc_memcpy\0".as_ptr()) as *const u8), (977 as i32));
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        if ((((len) > ((65535 as i32)))) || (((len) <= ((0 as i32))))) {
            {
                { {
}
_printk(((b"\x013ipa_dma %s:%d invalid len, %d\n\0".as_ptr()) as *const u8), ((b"ipa3_dma_uc_memcpy\0".as_ptr()) as *const u8), (981 as i32), len) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d invalid len, %d\n\0".as_ptr()) as *const u8), ((b"ipa3_dma_uc_memcpy\0".as_ptr()) as *const u8), (981 as i32), len);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d invalid len, %d\n\0".as_ptr()) as *const u8), ((b"ipa3_dma_uc_memcpy\0".as_ptr()) as *const u8), (981 as i32), len);
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(ipa3_dma_ctx)).pending_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        if (!(((*(ipa3_dma_ctx)).enable_ref_cnt) != 0)) {
            {
                { {
}
_printk(((b"\x013ipa_dma %s:%d can't memcpy, IPADMA isn't enabled\n\0".as_ptr()) as *const u8), ((b"ipa3_dma_uc_memcpy\0".as_ptr()) as *const u8), (987 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d can't memcpy, IPADMA isn't enabled\n\0".as_ptr()) as *const u8), ((b"ipa3_dma_uc_memcpy\0".as_ptr()) as *const u8), (987 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d can't memcpy, IPADMA isn't enabled\n\0".as_ptr()) as *const u8), ((b"ipa3_dma_uc_memcpy\0".as_ptr()) as *const u8), (987 as i32));
                    }
                }
            }
            spin_unlock_irqrestore((((&raw mut (*(ipa3_dma_ctx)).pending_lock)) as *mut spinlock), flags);
            return ((1 as i32)).wrapping_neg();
        }
        atomic_inc((((&raw mut (*(ipa3_dma_ctx)).uc_memcpy_pending_cnt)) as *mut atomic_t));
        spin_unlock_irqrestore((((&raw mut (*(ipa3_dma_ctx)).pending_lock)) as *mut spinlock), flags);
        res = ipa3_uc_memcpy(dest, src, len);
        if (res) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_dma %s:%d ipa3_uc_memcpy failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_dma_uc_memcpy\0".as_ptr()) as *const u8), (996 as i32), res) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d ipa3_uc_memcpy failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_dma_uc_memcpy\0".as_ptr()) as *const u8), (996 as i32), res);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d ipa3_uc_memcpy failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_dma_uc_memcpy\0".as_ptr()) as *const u8), (996 as i32), res);
                    }
                }
            }
            break '__lbl_dec_and_exit;
        }
        atomic_inc((((&raw mut (*(ipa3_dma_ctx)).total_uc_memcpy)) as *mut atomic_t));
        res = (0 as i32);
    } // label: dec_and_exit
    atomic_dec((((&raw mut (*(ipa3_dma_ctx)).uc_memcpy_pending_cnt)) as *mut atomic_t));
    if ((((((*(ipa3_dma_ctx)).destroy_pending) as i32)) != 0) && ((!(ipa3_dma_work_pending())))) {
        complete((((&raw mut (*(ipa3_dma_ctx)).done)) as *mut completion));
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa3_dma_uc_memcpy\0".as_ptr()) as *const u8), (1006 as i32));
            }
        }
    }
    return res;
    0 as i32
}

// source line 1015
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_dma_destroy() {
    let mut res: i32 = 0 as i32;
    '__lbl_completed: {
        res = (0 as i32);
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_dma_destroy\0".as_ptr()) as *const u8), (1019 as i32));
                }
            }
        }
        if (!(!(ipa_dma_init_refcnt_ctrl).is_null())) {
            {
                { {
}
_printk(((b"\x013ipa_dma %s:%d Setup isn't done\n\0".as_ptr()) as *const u8), ((b"ipa_dma_destroy\0".as_ptr()) as *const u8), (1022 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d Setup isn't done\n\0".as_ptr()) as *const u8), ((b"ipa_dma_destroy\0".as_ptr()) as *const u8), (1022 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d Setup isn't done\n\0".as_ptr()) as *const u8), ((b"ipa_dma_destroy\0".as_ptr()) as *const u8), (1022 as i32));
                    }
                }
            }
            return;
        }
        mutex_lock((((&raw mut (*(ipa_dma_init_refcnt_ctrl)).lock)) as *mut mutex));
        if (((*(ipa_dma_init_refcnt_ctrl)).ref_cnt) > ((((1 as i32)) as u32))) {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d Multiple initialization done. refcnt=%d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_destroy\0".as_ptr()) as *const u8), (1029 as i32), (*(ipa_dma_init_refcnt_ctrl)).ref_cnt);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d Multiple initialization done. refcnt=%d\n\0".as_ptr()) as *const u8), ((b"ipa_dma_destroy\0".as_ptr()) as *const u8), (1029 as i32), (*(ipa_dma_init_refcnt_ctrl)).ref_cnt);
                    }
                }
            }
            { let __lp = ((&raw mut (*(ipa_dma_init_refcnt_ctrl)).ref_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            break '__lbl_completed;
        }
        if (((!(!(ipa3_dma_ctx).is_null()))) || ((((*(ipa_dma_init_refcnt_ctrl)).ref_cnt) == ((0 as u32))))) {
            {
                { {
}
_printk(((b"\x013ipa_dma %s:%d IPADMA isn't initialized ctx=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_dma_destroy\0".as_ptr()) as *const u8), (1035 as i32), ipa3_dma_ctx) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d IPADMA isn't initialized ctx=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_dma_destroy\0".as_ptr()) as *const u8), (1035 as i32), ipa3_dma_ctx);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d IPADMA isn't initialized ctx=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_dma_destroy\0".as_ptr()) as *const u8), (1035 as i32), ipa3_dma_ctx);
                    }
                }
            }
            break '__lbl_completed;
        }
        if ipa3_dma_work_pending() {
            (*(ipa3_dma_ctx)).destroy_pending = ((1 as i32)) != 0;
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d There are pending memcpy, wait for completion\n\0".as_ptr()) as *const u8), ((b"ipa_dma_destroy\0".as_ptr()) as *const u8), (1041 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d There are pending memcpy, wait for completion\n\0".as_ptr()) as *const u8), ((b"ipa_dma_destroy\0".as_ptr()) as *const u8), (1041 as i32));
                    }
                }
            }
            wait_for_completion((((&raw mut (*(ipa3_dma_ctx)).done)) as *mut completion));
        }
        if (((*(ipa3_dma_ctx)).enable_ref_cnt) > ((0 as u32))) {
            {
                { {
}
_printk(((b"\x013ipa_dma %s:%d IPADMA still enabled\n\0".as_ptr()) as *const u8), ((b"ipa_dma_destroy\0".as_ptr()) as *const u8), (1046 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d IPADMA still enabled\n\0".as_ptr()) as *const u8), ((b"ipa_dma_destroy\0".as_ptr()) as *const u8), (1046 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d IPADMA still enabled\n\0".as_ptr()) as *const u8), ((b"ipa_dma_destroy\0".as_ptr()) as *const u8), (1046 as i32));
                    }
                }
            }
            break '__lbl_completed;
        }
        res = ipa_teardown_sys_pipe((*(ipa3_dma_ctx)).ipa_dma_async_cons_hdl);
        if (res) != 0 {
            { {
}
_printk(((b"\x013ipa_dma %s:%d teardown IPADMA ASYNC CONS failed\n\0".as_ptr()) as *const u8), ((b"ipa_dma_destroy\0".as_ptr()) as *const u8), (1052 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d teardown IPADMA ASYNC CONS failed\n\0".as_ptr()) as *const u8), ((b"ipa_dma_destroy\0".as_ptr()) as *const u8), (1052 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d teardown IPADMA ASYNC CONS failed\n\0".as_ptr()) as *const u8), ((b"ipa_dma_destroy\0".as_ptr()) as *const u8), (1052 as i32));
                }
            }
        }
        (*(ipa3_dma_ctx)).ipa_dma_async_cons_hdl = (0 as u32);
        res = ipa_teardown_sys_pipe((*(ipa3_dma_ctx)).ipa_dma_sync_cons_hdl);
        if (res) != 0 {
            { {
}
_printk(((b"\x013ipa_dma %s:%d teardown IPADMA SYNC CONS failed\n\0".as_ptr()) as *const u8), ((b"ipa_dma_destroy\0".as_ptr()) as *const u8), (1056 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d teardown IPADMA SYNC CONS failed\n\0".as_ptr()) as *const u8), ((b"ipa_dma_destroy\0".as_ptr()) as *const u8), (1056 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d teardown IPADMA SYNC CONS failed\n\0".as_ptr()) as *const u8), ((b"ipa_dma_destroy\0".as_ptr()) as *const u8), (1056 as i32));
                }
            }
        }
        (*(ipa3_dma_ctx)).ipa_dma_sync_cons_hdl = (0 as u32);
        res = ipa_teardown_sys_pipe((*(ipa3_dma_ctx)).ipa_dma_async_prod_hdl);
        if (res) != 0 {
            { {
}
_printk(((b"\x013ipa_dma %s:%d teardown IPADMA ASYNC PROD failed\n\0".as_ptr()) as *const u8), ((b"ipa_dma_destroy\0".as_ptr()) as *const u8), (1060 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d teardown IPADMA ASYNC PROD failed\n\0".as_ptr()) as *const u8), ((b"ipa_dma_destroy\0".as_ptr()) as *const u8), (1060 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d teardown IPADMA ASYNC PROD failed\n\0".as_ptr()) as *const u8), ((b"ipa_dma_destroy\0".as_ptr()) as *const u8), (1060 as i32));
                }
            }
        }
        (*(ipa3_dma_ctx)).ipa_dma_async_prod_hdl = (0 as u32);
        res = ipa_teardown_sys_pipe((*(ipa3_dma_ctx)).ipa_dma_sync_prod_hdl);
        if (res) != 0 {
            { {
}
_printk(((b"\x013ipa_dma %s:%d teardown IPADMA SYNC PROD failed\n\0".as_ptr()) as *const u8), ((b"ipa_dma_destroy\0".as_ptr()) as *const u8), (1064 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d teardown IPADMA SYNC PROD failed\n\0".as_ptr()) as *const u8), ((b"ipa_dma_destroy\0".as_ptr()) as *const u8), (1064 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d teardown IPADMA SYNC PROD failed\n\0".as_ptr()) as *const u8), ((b"ipa_dma_destroy\0".as_ptr()) as *const u8), (1064 as i32));
                }
            }
        }
        (*(ipa3_dma_ctx)).ipa_dma_sync_prod_hdl = (0 as u32);
        ipa3_dma_debugfs_destroy();
        kmem_cache_destroy((*(ipa3_dma_ctx)).ipa_dma_xfer_wrapper_cache);
        dma_free_coherent((*(ipa3_ctx)).pdev, (((32 as i32)) as u64), ((*(ipa3_dma_ctx)).ipa_dma_dummy_src_sync).base, ((*(ipa3_dma_ctx)).ipa_dma_dummy_src_sync).phys_base);
        kfree(((ipa3_dma_ctx) as *const core::ffi::c_void));
        ipa3_dma_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_dma_ctx);
        (*(ipa_dma_init_refcnt_ctrl)).ref_cnt = (0 as u32);
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_dma_destroy\0".as_ptr()) as *const u8), (1076 as i32));
                }
            }
        }
    } // label: completed
    mutex_unlock((((&raw mut (*(ipa_dma_init_refcnt_ctrl)).lock)) as *mut mutex));
}

// source line 1092
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_dma_async_memcpy_notify_cb(mut r#priv: *mut core::ffi::c_void, mut evt: u32, mut data: u64) {
    let mut ep_idx: i32 = (0 as i32);
    let mut xfer_descr_expected: *mut ipa3_dma_xfer_wrapper = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_dma_xfer_wrapper);
    let mut sys: *mut ipa3_sys_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_sys_context);
    let mut flags: u64 = 0 as u64;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa3_dma_async_memcpy_notify_cb\0".as_ptr()) as *const u8), (1100 as i32));
            }
        }
    }
    ep_idx = ipa_get_ep_mapping((((47 as i32)) as u32));
    if ((ep_idx) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa_dma %s:%d IPA Client mapping failed\n\0".as_ptr()) as *const u8), ((b"ipa3_dma_async_memcpy_notify_cb\0".as_ptr()) as *const u8), (1104 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d IPA Client mapping failed\n\0".as_ptr()) as *const u8), ((b"ipa3_dma_async_memcpy_notify_cb\0".as_ptr()) as *const u8), (1104 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d IPA Client mapping failed\n\0".as_ptr()) as *const u8), ((b"ipa3_dma_async_memcpy_notify_cb\0".as_ptr()) as *const u8), (1104 as i32));
                }
            }
        }
        return;
    }
    sys = ((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ep_idx) as isize))).sys;
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(ipa3_dma_ctx)).async_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    xfer_descr_expected = { {
}
((((((((*((((&raw mut (*(sys)).head_desc_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_dma_xfer_wrapper) };
    list_del((((&raw mut (*(xfer_descr_expected)).link)) as *mut list_head));
    { let __lp = ((&raw mut (*(sys)).len)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    spin_unlock_irqrestore((((&raw mut (*(ipa3_dma_ctx)).async_lock)) as *mut spinlock), flags);
    atomic_inc((((&raw mut (*(ipa3_dma_ctx)).total_async_memcpy)) as *mut atomic_t));
    atomic_dec((((&raw mut (*(ipa3_dma_ctx)).async_memcpy_pending_cnt)) as *mut atomic_t));
    (((*(xfer_descr_expected)).callback).unwrap_unchecked())((*(xfer_descr_expected)).user1);
    kmem_cache_free((*(ipa3_dma_ctx)).ipa_dma_xfer_wrapper_cache, ((xfer_descr_expected) as *mut core::ffi::c_void));
    if ((((((*(ipa3_dma_ctx)).destroy_pending) as i32)) != 0) && ((!(ipa3_dma_work_pending())))) {
        complete((((&raw mut (*(ipa3_dma_ctx)).done)) as *mut completion));
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa3_dma_async_memcpy_notify_cb\0".as_ptr()) as *const u8), (1125 as i32));
            }
        }
    }
}

// source line 1132
unsafe extern "C" fn ipa3_dma_debugfs_read(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut nbytes: i32 = 0 as i32;
    '__lbl_completed: {
        nbytes = (0 as i32);
        if (!(!(ipa_dma_init_refcnt_ctrl).is_null())) {
            { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf((((((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize))) as *mut u8), (((((1024 as i32)).wrapping_sub(nbytes))) as u64), ((b"Setup was not done\n\0".as_ptr()) as *const u8))); nbytes = __nv; __nv };
            break '__lbl_completed;
        }
        if (!(!(ipa3_dma_ctx).is_null())) {
            { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf((((((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize))) as *mut u8), (((((1024 as i32)).wrapping_sub(nbytes))) as u64), ((b"Status:\n\tNot initialized (ref_cnt=%d)\n\0".as_ptr()) as *const u8), (*(ipa_dma_init_refcnt_ctrl)).ref_cnt)); nbytes = __nv; __nv };
        } else {
            { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf((((((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize))) as *mut u8), (((((1024 as i32)).wrapping_sub(nbytes))) as u64), ((b"Status:\n\tInitialized (ref_cnt=%d)\n\0".as_ptr()) as *const u8), (*(ipa_dma_init_refcnt_ctrl)).ref_cnt)); nbytes = __nv; __nv };
            { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf((((((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize))) as *mut u8), (((((1024 as i32)).wrapping_sub(nbytes))) as u64), ((b"\t%s (ref_cnt=%d)\n\0".as_ptr()) as *const u8), (if (((*(ipa3_dma_ctx)).enable_ref_cnt) > ((0 as u32))) { ((b"Enabled\0".as_ptr()) as *mut u8) } else { ((b"Disabled\0".as_ptr()) as *mut u8) }), (*(ipa3_dma_ctx)).enable_ref_cnt)); nbytes = __nv; __nv };
            { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf((((((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize))) as *mut u8), (((((1024 as i32)).wrapping_sub(nbytes))) as u64), ((b"Statistics:\n\ttotal sync memcpy: %d\n\t\0".as_ptr()) as *const u8), atomic_read((((((&raw mut (*(ipa3_dma_ctx)).total_sync_memcpy)) as *mut atomic_t)) as *const atomic_t)))); nbytes = __nv; __nv };
            { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf((((((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize))) as *mut u8), (((((1024 as i32)).wrapping_sub(nbytes))) as u64), ((b"total async memcpy: %d\n\t\0".as_ptr()) as *const u8), atomic_read((((((&raw mut (*(ipa3_dma_ctx)).total_async_memcpy)) as *mut atomic_t)) as *const atomic_t)))); nbytes = __nv; __nv };
            { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf((((((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize))) as *mut u8), (((((1024 as i32)).wrapping_sub(nbytes))) as u64), ((b"total uc memcpy: %d\n\t\0".as_ptr()) as *const u8), atomic_read((((((&raw mut (*(ipa3_dma_ctx)).total_uc_memcpy)) as *mut atomic_t)) as *const atomic_t)))); nbytes = __nv; __nv };
            { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf((((((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize))) as *mut u8), (((((1024 as i32)).wrapping_sub(nbytes))) as u64), ((b"pending sync memcpy jobs: %d\n\t\0".as_ptr()) as *const u8), atomic_read((((((&raw mut (*(ipa3_dma_ctx)).sync_memcpy_pending_cnt)) as *mut atomic_t)) as *const atomic_t)))); nbytes = __nv; __nv };
            { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf((((((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize))) as *mut u8), (((((1024 as i32)).wrapping_sub(nbytes))) as u64), ((b"pending async memcpy jobs: %d\n\t\0".as_ptr()) as *const u8), atomic_read((((((&raw mut (*(ipa3_dma_ctx)).async_memcpy_pending_cnt)) as *mut atomic_t)) as *const atomic_t)))); nbytes = __nv; __nv };
            { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf((((((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize))) as *mut u8), (((((1024 as i32)).wrapping_sub(nbytes))) as u64), ((b"pending uc memcpy jobs: %d\n\0".as_ptr()) as *const u8), atomic_read((((((&raw mut (*(ipa3_dma_ctx)).uc_memcpy_pending_cnt)) as *mut atomic_t)) as *const atomic_t)))); nbytes = __nv; __nv };
        }
    } // label: completed
    return simple_read_from_buffer(((ubuf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (dbg_buff))) as *mut u8)) as *const core::ffi::c_void), ((nbytes) as u64));
    0 as i64
}

// source line 1191
unsafe extern "C" fn ipa3_dma_debugfs_reset_statistics(mut file: *mut file, mut ubuf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut in_num: i8 = (0 as i8);
    let mut ret: i32 = kstrtos8_from_user(ubuf, count, (0 as u32), (((&raw mut (in_num))) as *mut i8));
    if (ret) != 0 {
        return ((ret) as i64);
    }
    match ((((in_num) as i32)) as i128) {
        0 => '__kf_sw_1: {
            if ipa3_dma_work_pending() {
                { {
}
_printk(((b"\x013ipa_dma %s:%d Note, there are pending memcpy\n\0".as_ptr()) as *const u8), ((b"ipa3_dma_debugfs_reset_statistics\0".as_ptr()) as *const u8), (1206 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d Note, there are pending memcpy\n\0".as_ptr()) as *const u8), ((b"ipa3_dma_debugfs_reset_statistics\0".as_ptr()) as *const u8), (1206 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d Note, there are pending memcpy\n\0".as_ptr()) as *const u8), ((b"ipa3_dma_debugfs_reset_statistics\0".as_ptr()) as *const u8), (1206 as i32));
                    }
                }
            }
            atomic_set((((&raw mut (*(ipa3_dma_ctx)).total_async_memcpy)) as *mut atomic_t), (0 as i32));
            atomic_set((((&raw mut (*(ipa3_dma_ctx)).total_sync_memcpy)) as *mut atomic_t), (0 as i32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa_dma %s:%d invalid argument: To reset statistics echo 0\n\0".as_ptr()) as *const u8), ((b"ipa3_dma_debugfs_reset_statistics\0".as_ptr()) as *const u8), (1212 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d invalid argument: To reset statistics echo 0\n\0".as_ptr()) as *const u8), ((b"ipa3_dma_debugfs_reset_statistics\0".as_ptr()) as *const u8), (1212 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d invalid argument: To reset statistics echo 0\n\0".as_ptr()) as *const u8), ((b"ipa3_dma_debugfs_reset_statistics\0".as_ptr()) as *const u8), (1212 as i32));
                    }
                }
            }
            break '__kf_sw_1;
        },
    }
    return ((count) as i64);
}

// source line 1223
unsafe extern "C" fn ipa3_dma_debugfs_init() {
    let mut read_write_mode: u32 = 0 as u32;
    '__lbl_fail: {
        read_write_mode = (((438 as i32)) as u32);
        dent = debugfs_create_dir(((b"ipa_dma\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry));
        if __kforge_is_err(((dent) as *const core::ffi::c_void)) {
            {
                { {
}
_printk(((b"\x013ipa_dma %s:%d fail to create folder ipa_dma\n\0".as_ptr()) as *const u8), ((b"ipa3_dma_debugfs_init\0".as_ptr()) as *const u8), (1229 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d fail to create folder ipa_dma\n\0".as_ptr()) as *const u8), ((b"ipa3_dma_debugfs_init\0".as_ptr()) as *const u8), (1229 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d fail to create folder ipa_dma\n\0".as_ptr()) as *const u8), ((b"ipa3_dma_debugfs_init\0".as_ptr()) as *const u8), (1229 as i32));
                    }
                }
            }
            return;
        }
        dfile_info = debugfs_create_file_full(((b"info\0".as_ptr()) as *const u8), ((read_write_mode) as u16), dent, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (ipa3_ipadma_stats_ops))) as *const file_operations));
        if (((!(!(dfile_info).is_null()))) || ((((__kforge_is_err(((dfile_info) as *const core::ffi::c_void))) as i32)) != 0)) {
            {
                { {
}
_printk(((b"\x013ipa_dma %s:%d fail to create file stats\n\0".as_ptr()) as *const u8), ((b"ipa3_dma_debugfs_init\0".as_ptr()) as *const u8), (1237 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_dma %s:%d fail to create file stats\n\0".as_ptr()) as *const u8), ((b"ipa3_dma_debugfs_init\0".as_ptr()) as *const u8), (1237 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_dma %s:%d fail to create file stats\n\0".as_ptr()) as *const u8), ((b"ipa3_dma_debugfs_init\0".as_ptr()) as *const u8), (1237 as i32));
                    }
                }
            }
            break '__lbl_fail;
        }
        return;
    } // label: fail
    debugfs_remove(dent);
}

// source line 1245
unsafe extern "C" fn ipa3_dma_debugfs_destroy() {
    debugfs_remove(dent);
}

