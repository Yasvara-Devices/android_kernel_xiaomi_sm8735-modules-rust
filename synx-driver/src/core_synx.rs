// ===========================================================================
// LAYER 1: Module Core Logic — synx
// Source: qcom/opensource/synx-kernel/msm/synx/synx.c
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
    #[unsafe(no_mangle)]
    pub static mut hwfence_shared_ops: synx_hwfence_interops = unsafe { { let mut __init: synx_hwfence_interops = core::mem::zeroed();
__init.share_handle_status = (Option::<unsafe extern "C" fn(*mut synx_import_indv_params, u32, *mut u32) -> i32>::None);
__init } };
    #[unsafe(no_mangle)]
    pub static mut synx_shared_ops: synx_hwfence_interops = unsafe { { let mut __init: synx_hwfence_interops = core::mem::zeroed();
__init.share_handle_status = (Option::<unsafe extern "C" fn(*mut synx_import_indv_params, u32, *mut u32) -> i32>::None);
__init } };
    #[unsafe(no_mangle)]
    pub static mut synx_dev: *mut synx_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_device);
    pub static mut synx_counter: atomic64_t = unsafe { { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((1 as i32)) as i64);
__init } };
    #[unsafe(no_mangle)]
    pub static mut synx_ratelimit_state: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (300 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    pub static mut synx_fence_ops: dma_fence_ops = unsafe { { let mut __init: dma_fence_ops = core::mem::zeroed();
__init.wait = Some(dma_fence_default_wait);
__init.enable_signaling = Some(synx_fence_enable_signaling);
__init.get_driver_name = Some(synx_fence_driver_name);
__init.get_timeline_name = Some(synx_fence_driver_name);
__init.release = Some(synx_fence_release);
__init } };
    pub static synx_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(synx_open);
__init.read = Some(synx_read);
__init.release = Some(synx_close);
__init.poll = Some(synx_poll);
__init.unlocked_ioctl = Some(synx_ioctl);
__init } };
}
pub use __globals::hwfence_shared_ops;
pub use __globals::synx_shared_ops;
pub use __globals::synx_dev;
use __globals::synx_counter;
pub use __globals::synx_ratelimit_state;
use __globals::synx_fence_ops;
use __globals::synx_fops;

core::arch::global_asm!(".globl init_module\n.set init_module, synx_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, synx_exit");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_synx_external_callback: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad synx_external_callback ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_synx_fence_release: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad synx_fence_release ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_synx_fence_callback: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad synx_fence_callback ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_synx_bind: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad synx_bind ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_synx_register_ops: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad synx_register_ops ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_synx_deregister_ops: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad synx_deregister_ops ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_synx_ipc_callback: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad synx_ipc_callback ; .previous");

// source line 34
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_external_callback(mut sync_obj: i32, mut status: i32, mut data: *mut core::ffi::c_void) {
    let mut signal_cb: *mut synx_signal_cb = ((data) as *mut synx_signal_cb);
    if IS_ERR_OR_NULL(((signal_cb) as *const core::ffi::c_void)) {
        {
            if (((synx_debug) & ((1 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: invalid payload from external obj %d [%d]\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_external_callback\0".as_ptr()) as *const u8), (41 as i32), sync_obj, status) };
            }
        }
        return;
    }
    (*(signal_cb)).status = ((status) as u32);
    (*(signal_cb)).ext_sync_id = ((sync_obj) as u64);
    (*(signal_cb)).flag = (((8 as i32)) as u32);
    {
        if (((synx_debug) & ((8 as i32)))) != 0 {
            { {
}
_printk(((b"\x016synx: %4s: %s: %d: external callback from %d on handle %u\n\0".as_ptr()) as *const u8), synx_debug_str((8 as i32)), ((b"synx_external_callback\0".as_ptr()) as *const u8), (51 as i32), sync_obj, (*(signal_cb)).handle) };
        }
    }
    synx_signal_handler((((&raw mut (*(signal_cb)).cb_dispatch)) as *mut work_struct));
}

// source line 62
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_fence_enable_signaling(mut fence: *mut dma_fence) -> bool {
    return ((1 as i32)) != 0;
}

// source line 67
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_fence_driver_name(mut fence: *mut dma_fence) -> *const u8 {
    return ((b"Global Synx driver\0".as_ptr()) as *const u8);
}

// source line 72
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_fence_release(mut fence: *mut dma_fence) {
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(fence)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(fence)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(fence)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        kfree((((*(fence)).extern_lock) as *const core::ffi::c_void));
    }
    kfree(((fence) as *const core::ffi::c_void));
    {
        if (((synx_debug) & ((128 as i32)))) != 0 {
            { {
}
_printk(((b"\x016synx: %4s: %s: %d: released backing fence %pK\n\0".as_ptr()) as *const u8), synx_debug_str((128 as i32)), ((b"synx_fence_release\0".as_ptr()) as *const u8), (78 as i32), fence) };
        }
    }
}

// source line 90
unsafe extern "C" fn synx_create_sync_fd(mut fence: *mut dma_fence) -> i32 {
    let mut fd: i32 = 0 as i32;
    let mut sync_file: *mut sync_file = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_file);
    '__lbl_err: {
        if IS_ERR_OR_NULL(((fence) as *const core::ffi::c_void)) {
            return ((22 as i32)).wrapping_neg();
        }
        fd = get_unused_fd_flags((((524288 as i32)) as u32));
        if ((fd) < ((0 as i32))) {
            return fd;
        }
        sync_file = sync_file_create(fence);
        if IS_ERR_OR_NULL(((sync_file) as *const core::ffi::c_void)) {
            {
                if (((synx_debug) & ((1 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: error creating sync file\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_create_sync_fd\0".as_ptr()) as *const u8), (104 as i32)) };
                }
            }
            break '__lbl_err;
        }
        fd_install(((fd) as u32), (*(sync_file)).file);
        return fd;
    } // label: err
    put_unused_fd(((fd) as u32));
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 116
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_internal_get_fence(mut session: *mut synx_session, mut h_synx: u32) -> *mut core::ffi::c_void {
    let mut client: *mut synx_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_client);
    let mut synx_data: *mut synx_handle_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_handle_coredata);
    let mut synx_obj: *mut synx_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_coredata);
    let mut fence: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    '__lbl_fail: {
        fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
        client = synx_get_client(session);
        if IS_ERR_OR_NULL(((client) as *const core::ffi::c_void)) {
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        }
        synx_data = synx_util_acquire_handle(client, h_synx);
        synx_obj = synx_util_obtain_object(synx_data);
        if (((((IS_ERR_OR_NULL(((synx_obj) as *const core::ffi::c_void))) as i32)) != 0) || ((((IS_ERR_OR_NULL((((*(synx_obj)).fence) as *const core::ffi::c_void))) as i32)) != 0)) {
            {
                if (((synx_debug) & ((1 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] invalid handle access %u\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_internal_get_fence\0".as_ptr()) as *const u8), (134 as i32), (*(client)).id, h_synx) };
                }
            }
            break '__lbl_fail;
        }
        mutex_lock((((&raw mut (*(synx_obj)).obj_lock)) as *mut mutex));
        fence = (*(synx_obj)).fence;
        dma_fence_get(fence);
        mutex_unlock((((&raw mut (*(synx_obj)).obj_lock)) as *mut mutex));
    } // label: fail
    synx_util_release_handle(synx_data);
    synx_put_client(client);
    return ((fence) as *mut core::ffi::c_void);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)
}

// source line 150
unsafe extern "C" fn synx_native_check_bind(mut client: *mut synx_client, mut params: *mut synx_create_params) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut h_synx: u32 = 0 as u32;
    let mut ext_entry: *mut synx_entry_64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_entry_64);
    let mut entry: *mut synx_map_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_map_entry);
    '__lbl_fail: {
        if IS_ERR_OR_NULL((((*(params)).fence) as *const core::ffi::c_void)) {
            return ((22 as i32)).wrapping_neg();
        }
        ext_entry = synx_util_retrieve_data((*(params)).fence, synx_util_map_params_to_type((*(params)).flags));
        if IS_ERR_OR_NULL(((ext_entry) as *const core::ffi::c_void)) {
            return ((2 as i32)).wrapping_neg();
        }
        h_synx = (*((((&raw mut (*(ext_entry)).data)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
        synx_util_remove_data((*(params)).fence, synx_util_map_params_to_type((*(params)).flags));
        entry = synx_util_get_map_entry(h_synx);
        if IS_ERR_OR_NULL(((entry) as *const core::ffi::c_void)) {
            return ((2 as i32)).wrapping_neg();
        }
        rc = synx_util_init_handle(client, (*(entry)).synx_obj, (((&raw mut (h_synx))) as *mut u32), ((entry) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut synx_handle_coredata));
        if ((rc) != ((0 as i32))) {
            {
                if (((synx_debug) & ((1 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] new handle init failed\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_native_check_bind\0".as_ptr()) as *const u8), (180 as i32), (*(client)).id) };
                }
            }
            break '__lbl_fail;
        }
        (*((*(params)).h_synx)) = h_synx;
        return (0 as i32);
    } // label: fail
    synx_util_release_map_entry(entry);
    return rc;
    0 as i32
}

// source line 192
unsafe extern "C" fn synx_native_create_core(mut client: *mut synx_client, mut params: *mut synx_create_params) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut synx_obj: *mut synx_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_coredata);
    let mut map_entry: *mut synx_map_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_map_entry);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_fail: {
        if (((((((IS_ERR_OR_NULL(((client) as *const core::ffi::c_void))) as i32)) != 0) || ((((IS_ERR_OR_NULL(((params) as *const core::ffi::c_void))) as i32)) != 0))) || ((((IS_ERR_OR_NULL((((*(params)).h_synx) as *const core::ffi::c_void))) as i32)) != 0)) {
            return ((22 as i32)).wrapping_neg();
        }
        synx_obj = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((336u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((336u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut synx_coredata);
        if IS_ERR_OR_NULL(((synx_obj) as *const core::ffi::c_void)) {
            return ((12 as i32)).wrapping_neg();
        }
        rc = synx_util_init_coredata(synx_obj, params, (((&raw mut (synx_fence_ops))) as *mut dma_fence_ops), (*(client)).dma_context);
        if (rc) != 0 {
            {
                if (((synx_debug) & ((1 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] handle allocation failed\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_native_create_core\0".as_ptr()) as *const u8), (212 as i32), (*(client)).id) };
                }
            }
            kfree(((synx_obj) as *const core::ffi::c_void));
            break '__lbl_fail;
        }
        map_entry = synx_util_insert_to_map(synx_obj, (*((*(params)).h_synx)), (0 as u32));
        if IS_ERR_OR_NULL(((map_entry) as *const core::ffi::c_void)) {
            rc = ((__kforge_ptr_err(((map_entry) as *const core::ffi::c_void))) as i32);
            synx_util_put_object(synx_obj);
            break '__lbl_fail;
        }
        rc = synx_util_add_callback(synx_obj, (*((*(params)).h_synx)));
        if ((rc) != ((0 as i32))) {
            synx_util_release_map_entry(map_entry);
            break '__lbl_fail;
        }
        rc = synx_util_init_handle(client, synx_obj, (*(params)).h_synx, ((map_entry) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut synx_handle_coredata));
        if ((rc) < ((0 as i32))) {
            {
                if (((synx_debug) & ((1 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] unable to init new handle\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_native_create_core\0".as_ptr()) as *const u8), (236 as i32), (*(client)).id) };
                }
            }
            synx_util_release_map_entry(map_entry);
            break '__lbl_fail;
        }
        {
            if (((synx_debug) & ((128 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] allocated %u, core %pK, fence %pK\n\0".as_ptr()) as *const u8), synx_debug_str((128 as i32)), ((b"synx_native_create_core\0".as_ptr()) as *const u8), (243 as i32), (*(client)).id, (*((*(params)).h_synx)), synx_obj, (*(synx_obj)).fence) };
            }
        }
        return (0 as i32);
    } // label: fail
    return rc;
    0 as i32
}

// source line 250
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_internal_create(mut session: *mut synx_session, mut params: *mut synx_create_params) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut client: *mut synx_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_client);
    let mut ext_desc: synx_external_desc_v2 = core::mem::zeroed::<synx_external_desc_v2>();
    '__lbl_fail: {
        rc = ((2 as i32)).wrapping_neg();
        ext_desc = { let mut __init: synx_external_desc_v2 = core::mem::zeroed();
__init.id = (0 as u64);
__init };
        if (((((((IS_ERR_OR_NULL(((params) as *const core::ffi::c_void))) as i32)) != 0) || ((((IS_ERR_OR_NULL((((*(params)).h_synx) as *const core::ffi::c_void))) as i32)) != 0))) || ((((*(params)).flags) > ((((16 as i32)) as u32))))) {
            {
                if (((synx_debug) & ((1 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: invalid create arguments\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_internal_create\0".as_ptr()) as *const u8), (259 as i32)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        if ((((*(params)).flags) & ((((4 as i32)) as u32)))) != 0 {
            {
                if (((synx_debug) & ((1 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: handle create with native fence not supported\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_internal_create\0".as_ptr()) as *const u8), (265 as i32)) };
                }
            }
            return ((95 as i32)).wrapping_neg();
        }
        client = synx_get_client(session);
        if IS_ERR_OR_NULL(((client) as *const core::ffi::c_void)) {
            return ((22 as i32)).wrapping_neg();
        }
        (*((*(params)).h_synx)) = (0 as u32);
        '__kf_loop_1: loop {
            '__kf_dw_1: {
                if (!(IS_ERR_OR_NULL((((*(params)).fence) as *const core::ffi::c_void)))) {
                    rc = synx_native_check_bind(client, params);
                }
                if ((rc) == (((2 as i32)).wrapping_neg())) {
                    rc = synx_native_create_core(client, params);
                    if ((((rc) == ((0 as i32)))) && ((!(IS_ERR_OR_NULL((((*(params)).fence) as *const core::ffi::c_void)))))) {
                        rc = synx_util_save_data((*(params)).fence, synx_util_map_params_to_type((*(params)).flags), (*((*(params)).h_synx)));
                        if ((rc) == (((114 as i32)).wrapping_neg())) {
                            synx_native_release_core(client, (*((*(params)).h_synx)));
                            (*((*(params)).h_synx)) = (0 as u32);
                            rc = ((2 as i32)).wrapping_neg();
                            break '__kf_dw_1;
                        } else {
                            if ((rc) != ((0 as i32))) {
                                {
                                    if (((synx_debug) & ((1 as i32)))) != 0 {
                                        { {
}
_printk(((b"\x016synx: %4s: %s: %d: allocating handle failed=%d\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_internal_create\0".as_ptr()) as *const u8), (300 as i32), rc) };
                                    }
                                }
                                synx_native_release_core(client, (*((*(params)).h_synx)));
                                break '__kf_loop_1;
                            }
                        }
                        (ext_desc).id = (((*((((*(params)).fence) as *mut u32)))) as u64);
                        (ext_desc).r#type = synx_util_map_params_to_type((*(params)).flags);
                        rc = synx_bind(session, (*((*(params)).h_synx)), ext_desc);
                        if ((rc) != ((0 as i32))) {
                            {
                                if (((synx_debug) & ((1 as i32)))) != 0 {
                                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] bind external fence failed\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_internal_create\0".as_ptr()) as *const u8), (312 as i32), (*(client)).id) };
                                }
                            }
                            synx_native_release_core(client, (*((*(params)).h_synx)));
                            break '__lbl_fail;
                        }
                    }
                }
                if ((rc) == ((0 as i32))) {
                    if (((synx_debug) & ((16 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] handle allocated %u\n\0".as_ptr()) as *const u8), synx_debug_str((16 as i32)), ((b"synx_internal_create\0".as_ptr()) as *const u8), (322 as i32), (*(client)).id, (*((*(params)).h_synx))) };
                    }
                }
                break '__kf_loop_1;
            }
            if !(((1 as i32)) != 0) { break '__kf_loop_1; }
        }
    } // label: fail
    synx_put_client(client);
    return rc;
    0 as i32
}

// source line 332
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_native_signal_core(mut synx_obj: *mut synx_coredata, mut status: u32, mut cb_signal: bool, mut ext_sync_id: u64) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut ret: i32 = 0 as i32;
    let mut i: u32 = (0 as u32);
    let mut idx: u32 = (0 as u32);
    let mut sync_id: i32 = 0 as i32;
    let mut r#type: u32 = 0 as u32;
    let mut data: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut bind_descs: [synx_bind_desc; 8] = core::mem::zeroed::<[synx_bind_desc; 8]>();
    let mut bind_ops: *mut bind_operations = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bind_operations);
    if IS_ERR_OR_NULL(((synx_obj) as *const core::ffi::c_void)) {
        return ((22 as i32)).wrapping_neg();
    }
    synx_util_callback_dispatch(synx_obj, status);
    if (((*(synx_obj)).num_bound_synxs) > ((0 as u32))) {
        memset((((((&raw mut (bind_descs))) as *mut synx_bind_desc)) as *mut core::ffi::c_void), (0 as i32), (192 as u64));
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(synx_obj)).num_bound_synxs))) { break '__kf_loop_1; }
                if (((((cb_signal) as i32)) != 0) && (((ext_sync_id) == ((((*((((&raw mut (*(synx_obj)).bound_synxs)) as *mut synx_bind_desc)).wrapping_offset((i) as isize))).external_desc).id)))) {
                    {
                        if (((synx_debug) & ((16 as i32)))) != 0 {
                            { {
}
_printk(((b"\x016synx: %4s: %s: %d: skipping signaling inbound sync: %llu\n\0".as_ptr()) as *const u8), synx_debug_str((16 as i32)), ((b"synx_native_signal_core\0".as_ptr()) as *const u8), (366 as i32), ext_sync_id) };
                        }
                    }
                    r#type = (((*((((&raw mut (*(synx_obj)).bound_synxs)) as *mut synx_bind_desc)).wrapping_offset((i) as isize))).external_desc).r#type;
                    memset((((((((((&raw mut (*(synx_obj)).bound_synxs)) as *mut synx_bind_desc)).wrapping_offset((i) as isize))) as *mut synx_bind_desc)) as *mut core::ffi::c_void), (0 as i32), (24u64));
                    synx_util_remove_data((((((&raw mut (ext_sync_id))) as *mut u64)) as *mut core::ffi::c_void), r#type);
                    continue '__kf_loop_1;
                }
                memcpy((((((((((&raw mut (bind_descs))) as *mut synx_bind_desc)).wrapping_offset(({ let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }) as isize))) as *mut synx_bind_desc)) as *mut core::ffi::c_void), (((((((((&raw mut (*(synx_obj)).bound_synxs)) as *mut synx_bind_desc)).wrapping_offset((i) as isize))) as *mut synx_bind_desc)) as *const core::ffi::c_void), (24u64));
                memset((((((((((&raw mut (*(synx_obj)).bound_synxs)) as *mut synx_bind_desc)).wrapping_offset((i) as isize))) as *mut synx_bind_desc)) as *mut core::ffi::c_void), (0 as i32), (24u64));
            }
        }
        (*(synx_obj)).num_bound_synxs = (0 as u32);
    }
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (idx))) { break '__kf_loop_2; }
            sync_id = (((((*((((&raw mut (bind_descs))) as *mut synx_bind_desc)).wrapping_offset((i) as isize))).external_desc).id) as i32);
            data = ((*((((&raw mut (bind_descs))) as *mut synx_bind_desc)).wrapping_offset((i) as isize))).external_data;
            r#type = (((*((((&raw mut (bind_descs))) as *mut synx_bind_desc)).wrapping_offset((i) as isize))).external_desc).r#type;
            bind_ops = synx_util_get_bind_ops(r#type);
            if IS_ERR_OR_NULL(((bind_ops) as *const core::ffi::c_void)) {
                {
                    if (((synx_debug) & ((1 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016synx: %4s: %s: %d: invalid bind ops for type: %u\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_native_signal_core\0".as_ptr()) as *const u8), (391 as i32), r#type) };
                    }
                }
                kfree(((data) as *const core::ffi::c_void));
                continue '__kf_loop_2;
            }
            synx_util_remove_data((((((&raw mut (sync_id))) as *mut i32)) as *mut core::ffi::c_void), r#type);
            ret = (((*(bind_ops)).deregister_callback).unwrap_unchecked())(Some(synx_external_callback), data, sync_id);
            if ((ret) < ((0 as i32))) {
                {
                    if (((synx_debug) & ((1 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016synx: %4s: %s: %d: deregistration fail on %d, type: %u, err=%d\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_native_signal_core\0".as_ptr()) as *const u8), (408 as i32), sync_id, r#type, ret) };
                    }
                }
                continue '__kf_loop_2;
            }
            {
                if (((synx_debug) & ((16 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: signal external sync: %d, type: %u, status: %u\n\0".as_ptr()) as *const u8), synx_debug_str((16 as i32)), ((b"synx_native_signal_core\0".as_ptr()) as *const u8), (413 as i32), sync_id, r#type, status) };
                }
            }
            if ((*(bind_ops)).enable_signaling).is_some() {
                ret = (((*(bind_ops)).enable_signaling).unwrap_unchecked())(sync_id);
                if ((ret) < ((0 as i32))) {
                    if (((synx_debug) & ((1 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016synx: %4s: %s: %d: enabling fail on %d, type: %u, err=%d\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_native_signal_core\0".as_ptr()) as *const u8), (420 as i32), sync_id, r#type, ret) };
                    }
                }
            }
            ret = (((*(bind_ops)).signal).unwrap_unchecked())(sync_id, status);
            if ((ret) < ((0 as i32))) {
                if (((synx_debug) & ((1 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: signaling fail on %d, type: %u, err=%d\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_native_signal_core\0".as_ptr()) as *const u8), (426 as i32), sync_id, r#type, ret) };
                }
            }
            kfree(((data) as *const core::ffi::c_void));
        }
    }
    return rc;
}

// source line 438
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_native_signal_fence(mut synx_obj: *mut synx_coredata, mut status: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut flags: u64 = 0 as u64;
    if (((((IS_ERR_OR_NULL(((synx_obj) as *const core::ffi::c_void))) as i32)) != 0) || ((((IS_ERR_OR_NULL((((*(synx_obj)).fence) as *const core::ffi::c_void))) as i32)) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((status) <= ((((1 as i32)) as u32))) {
        {
            if (((synx_debug) & ((1 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: signaling with wrong status: %u\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_native_signal_fence\0".as_ptr()) as *const u8), (449 as i32), status) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if synx_util_is_merged_object(synx_obj) {
        {
            if (((synx_debug) & ((1 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: signaling a composite handle\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_native_signal_fence\0".as_ptr()) as *const u8), (454 as i32)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((synx_util_get_object_status(synx_obj)) != ((((1 as i32)) as u32))) {
        return ((114 as i32)).wrapping_neg();
    }
    if IS_ERR_OR_NULL((((*(synx_obj)).signal_cb) as *const core::ffi::c_void)) {
        {
            if (((synx_debug) & ((1 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: signal cb in bad state\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_native_signal_fence\0".as_ptr()) as *const u8), (463 as i32)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (!(dma_fence_remove_callback((*(synx_obj)).fence, (((&raw mut (*((*(synx_obj)).signal_cb)).fence_cb)) as *mut dma_fence_cb)))) {
        {
            if (((synx_debug) & ((1 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: callback could not be removed\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_native_signal_fence\0".as_ptr()) as *const u8), (473 as i32)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        if (((synx_debug) & ((128 as i32)))) != 0 {
            { {
}
_printk(((b"\x016synx: %4s: %s: %d: signal cb destroyed %pK\n\0".as_ptr()) as *const u8), synx_debug_str((128 as i32)), ((b"synx_native_signal_fence\0".as_ptr()) as *const u8), (478 as i32), (*(synx_obj)).signal_cb) };
        }
    }
    kfree((((*(synx_obj)).signal_cb) as *const core::ffi::c_void));
    (*(synx_obj)).signal_cb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_signal_cb);
    synx_util_put_object(synx_obj);
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check(dma_fence_spinlock((*(synx_obj)).fence)));
        }
        {
        }
        {
        }
    }
    if ((synx_util_get_object_status_locked(synx_obj)) != ((((1 as i32)) as u32))) {
        spin_unlock_irqrestore(dma_fence_spinlock((*(synx_obj)).fence), flags);
        return ((114 as i32)).wrapping_neg();
    }
    (*(synx_obj)).status = status;
    if ((status) >= ((((4096 as i32)) as u32))) {
        status = (((4095 as i32)) as u32);
    }
    if ((status) != ((((2 as i32)) as u32))) {
        dma_fence_set_error((*(synx_obj)).fence, (((status).wrapping_neg()) as i32));
    }
    rc = (if (((dma_fence_check_and_signal_locked((*(synx_obj)).fence)) as i32)) != 0 { ((22 as i32)).wrapping_neg() } else { (0 as i32) });
    if (rc) != 0 {
        if (((synx_debug) & ((1 as i32)))) != 0 {
            { {
}
_printk(((b"\x016synx: %4s: %s: %d: signaling fence %pK failed=%d\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_native_signal_fence\0".as_ptr()) as *const u8), (506 as i32), (*(synx_obj)).fence, rc) };
        }
    }
    spin_unlock_irqrestore(dma_fence_spinlock((*(synx_obj)).fence), flags);
    return rc;
}

// source line 512
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_native_signal_merged_fence(mut synx_obj: *mut synx_coredata, mut status: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    let mut i: i32 = 0 as i32;
    let mut num_fences: i32 = 0 as i32;
    let mut synx_child_obj: *mut *mut synx_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut synx_coredata);
    '__lbl_fail: {
        rc = (0 as i32);
        i = (0 as i32);
        num_fences = (0 as i32);
        synx_child_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut synx_coredata);
        rc = synx_get_child_coredata(synx_obj, (((&raw mut (synx_child_obj))) as *mut *mut *mut synx_coredata), (((&raw mut (num_fences))) as *mut i32));
        if ((rc) != ((0 as i32))) {
            return rc;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (num_fences))) { break '__kf_loop_1; }
                if (((((IS_ERR_OR_NULL((((*(synx_child_obj).wrapping_offset((i) as isize))) as *const core::ffi::c_void))) as i32)) != 0) || ((((IS_ERR_OR_NULL((((*((*(synx_child_obj).wrapping_offset((i) as isize)))).fence) as *const core::ffi::c_void))) as i32)) != 0)) {
                    {
                        if (((synx_debug) & ((1 as i32)))) != 0 {
                            { {
}
_printk(((b"\x016synx: %4s: %s: %d: Invalid child coredata %d\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_native_signal_merged_fence\0".as_ptr()) as *const u8), (525 as i32), i) };
                        }
                    }
                    rc = ((2 as i32)).wrapping_neg();
                    break '__lbl_fail;
                }
                mutex_lock((((&raw mut (*((*(synx_child_obj).wrapping_offset((i) as isize)))).obj_lock)) as *mut mutex));
                {
                    {
                        (1 as i32);
                        flags = _raw_spin_lock_irqsave(spinlock_check(dma_fence_spinlock((*((*(synx_child_obj).wrapping_offset((i) as isize)))).fence)));
                    }
                    {
                    }
                    {
                    }
                }
                if ((((synx_util_get_object_status_locked((*(synx_child_obj).wrapping_offset((i) as isize)))) != ((((1 as i32)) as u32)))) || ((!(synx_util_is_global_object((*(synx_child_obj).wrapping_offset((i) as isize))))))) {
                    spin_unlock_irqrestore(dma_fence_spinlock((*((*(synx_child_obj).wrapping_offset((i) as isize)))).fence), flags);
                    mutex_unlock((((&raw mut (*((*(synx_child_obj).wrapping_offset((i) as isize)))).obj_lock)) as *mut mutex));
                    continue '__kf_loop_1;
                }
                spin_unlock_irqrestore(dma_fence_spinlock((*((*(synx_child_obj).wrapping_offset((i) as isize)))).fence), flags);
                status = synx_global_get_status((*((*(synx_child_obj).wrapping_offset((i) as isize)))).global_idx);
                rc = synx_native_signal_fence((*(synx_child_obj).wrapping_offset((i) as isize)), status);
                mutex_unlock((((&raw mut (*((*(synx_child_obj).wrapping_offset((i) as isize)))).obj_lock)) as *mut mutex));
            }
        }
    } // label: fail
    kfree(((synx_child_obj) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 550
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_get_child_status(mut synx_obj: *mut synx_coredata) -> u32 {
    let mut h_child: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut child_status: u32 = 0 as u32;
    let mut array: *mut dma_fence_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence_array);
    let mut fence_entry: *mut synx_map_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_map_entry);
    let mut synx_child_obj: *mut synx_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_coredata);
    '__lbl_bail: {
        h_child = (0 as u32);
        i = (0 as u32);
        status = (((4095 as i32)) as u32);
        child_status = (((1 as i32)) as u32);
        array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence_array);
        fence_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_map_entry);
        synx_child_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_coredata);
        if (!(dma_fence_is_array((*(synx_obj)).fence))) {
            return status;
        }
        array = to_dma_fence_array((*(synx_obj)).fence);
        if IS_ERR_OR_NULL(((array) as *const core::ffi::c_void)) {
            break '__lbl_bail;
        }
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(array)).num_fences))) { break '__kf_loop_1; }
                h_child = synx_util_get_fence_entry((((*((*(array)).fences).wrapping_offset((i) as isize))) as u64), (((1 as i32)) as u32));
                if ((h_child) == ((0 as u32))) {
                    h_child = synx_util_get_fence_entry((((*((*(array)).fences).wrapping_offset((i) as isize))) as u64), (0 as u32));
                }
                if ((h_child) == ((0 as u32))) {
                    continue '__kf_loop_1;
                }
                fence_entry = synx_util_get_map_entry(h_child);
                if (((((IS_ERR_OR_NULL(((fence_entry) as *const core::ffi::c_void))) as i32)) != 0) || ((((IS_ERR_OR_NULL((((*(fence_entry)).synx_obj) as *const core::ffi::c_void))) as i32)) != 0)) {
                    {
                        if (((synx_debug) & ((1 as i32)))) != 0 {
                            { {
}
_printk(((b"\x016synx: %4s: %s: %d: Invalid handle access %u\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_get_child_status\0".as_ptr()) as *const u8), (575 as i32), h_child) };
                        }
                    }
                    break '__lbl_bail;
                }
                synx_child_obj = (*(fence_entry)).synx_obj;
                mutex_lock((((&raw mut (*(synx_child_obj)).obj_lock)) as *mut mutex));
                if synx_util_is_global_object(synx_child_obj) {
                    child_status = synx_global_get_status((*(synx_child_obj)).global_idx);
                } else {
                    child_status = (*(synx_child_obj)).status;
                }
                mutex_unlock((((&raw mut (*(synx_child_obj)).obj_lock)) as *mut mutex));
                synx_util_release_map_entry(fence_entry);
                {
                    if (((synx_debug) & ((16 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016synx: %4s: %s: %d: Child handle %u status %d\0".as_ptr()) as *const u8), synx_debug_str((16 as i32)), ((b"synx_get_child_status\0".as_ptr()) as *const u8), (588 as i32), h_child, child_status) };
                    }
                }
                if ((((child_status) != ((((1 as i32)) as u32)))) && (((((status) == ((((4095 as i32)) as u32)))) || (((((child_status) > ((((2 as i32)) as u32)))) && (((child_status) <= ((((64 as i32)) as u32))))))))) {
                    status = child_status;
                }
            }
        }
    } // label: bail
    return status;
    0 as u32
}

// source line 599
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_custom_get_status(mut synx_obj: *mut synx_coredata, mut status: u32) -> u32 {
    let mut custom_status: u32 = 0 as u32;
    let mut parent_global_status: u32 = 0 as u32;
    '__lbl_bail: {
        custom_status = status;
        parent_global_status = (if (((synx_util_is_global_object(synx_obj)) as i32)) != 0 { synx_global_get_status((*(synx_obj)).global_idx) } else { (((1 as i32)) as u32) });
        if IS_ERR_OR_NULL(((synx_obj) as *const core::ffi::c_void)) {
            break '__lbl_bail;
        }
        mutex_lock((((&raw mut (*(synx_obj)).obj_lock)) as *mut mutex));
        if synx_util_is_merged_object(synx_obj) {
            if ((parent_global_status) == ((((1 as i32)) as u32))) {
                (*(synx_obj)).status = synx_get_child_status(synx_obj);
            } else {
                (*(synx_obj)).status = parent_global_status;
            }
            custom_status = (*(synx_obj)).status;
        }
        mutex_unlock((((&raw mut (*(synx_obj)).obj_lock)) as *mut mutex));
    } // label: bail
    return custom_status;
    0 as u32
}

// source line 624
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_signal_handler(mut cb_dispatch: *mut work_struct) {
    let mut rc: i32 = 0 as i32;
    let mut idx: u32 = 0 as u32;
    let mut signal_cb: *mut synx_signal_cb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_signal_cb);
    let mut synx_obj: *mut synx_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_coredata);
    let mut h_synx: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    '__lbl_fail: {
        rc = (0 as i32);
        signal_cb = { {
}
(((((((cb_dispatch) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_signal_cb) };
        synx_obj = (*(signal_cb)).synx_obj;
        h_synx = (*(signal_cb)).handle;
        status = (*(signal_cb)).status;
        if ((((*(signal_cb)).flag) & ((((2 as i32)) as u32)))) != 0 {
            status = synx_custom_get_status(synx_obj, status);
            {
                if (((synx_debug) & ((16 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: handle %d will be updated with status %d\n\0".as_ptr()) as *const u8), synx_debug_str((16 as i32)), ((b"synx_signal_handler\0".as_ptr()) as *const u8), (639 as i32), h_synx, status) };
                }
            }
        }
        if ((((((*(signal_cb)).flag) & ((((2 as i32)) as u32)))) != 0) && ((((((synx_util_is_global_handle(h_synx)) as i32)) != 0) || ((((synx_util_is_global_object(synx_obj)) as i32)) != 0)))) {
            idx = (if (((IS_ERR_OR_NULL(((synx_obj) as *const core::ffi::c_void))) as i32)) != 0 { synx_util_global_idx(h_synx) } else { (*(synx_obj)).global_idx });
            if ((synx_global_get_status(idx)) == ((((1 as i32)) as u32))) {
                rc = synx_global_update_status(idx, status);
                if ((rc) != ((0 as i32))) {
                    if (((synx_debug) & ((1 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016synx: %4s: %s: %d: global status update of %u failed=%d\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_signal_handler\0".as_ptr()) as *const u8), (653 as i32), h_synx, rc) };
                    }
                }
            }
            if IS_ERR_OR_NULL(((synx_obj) as *const core::ffi::c_void)) {
                synx_global_put_ref(idx);
            }
        }
        if IS_ERR_OR_NULL(((synx_obj) as *const core::ffi::c_void)) {
            if (___ratelimit((((&raw mut (synx_ratelimit_state))) as *mut ratelimit_state), ((b"synx_signal_handler\0".as_ptr()) as *const u8))) != 0 {
                {
                    if (((synx_debug) & ((2 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016synx: %4s: %s: %d: handle %d has no local clients\n\0".as_ptr()) as *const u8), synx_debug_str((2 as i32)), ((b"synx_signal_handler\0".as_ptr()) as *const u8), (674 as i32), h_synx) };
                    }
                }
            }
            {
                if (((synx_debug) & ((128 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: signal cb destroyed %pK\n\0".as_ptr()) as *const u8), synx_debug_str((128 as i32)), ((b"synx_signal_handler\0".as_ptr()) as *const u8), (677 as i32), signal_cb) };
                }
            }
            kfree(((signal_cb) as *const core::ffi::c_void));
            return;
        }
        if ((rc) != ((0 as i32))) {
            {
                if (((synx_debug) & ((1 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: global status update for %u failed=%d\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_signal_handler\0".as_ptr()) as *const u8), (685 as i32), h_synx, rc) };
                }
            }
            break '__lbl_fail;
        }
        mutex_lock((((&raw mut (*(synx_obj)).obj_lock)) as *mut mutex));
        if ((((((*(signal_cb)).flag) & ((((4 as i32)) as u32)))) != 0) && (((synx_util_get_object_status(synx_obj)) == ((((1 as i32)) as u32))))) {
            if synx_util_is_merged_object(synx_obj) {
                rc = synx_native_signal_merged_fence(synx_obj, status);
            } else {
                rc = synx_native_signal_fence(synx_obj, status);
            }
        }
        if ((rc) != ((0 as i32))) {
            mutex_unlock((((&raw mut (*(synx_obj)).obj_lock)) as *mut mutex));
            {
                if (((synx_debug) & ((1 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: failed to signal fence %u with err=%d\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_signal_handler\0".as_ptr()) as *const u8), (702 as i32), h_synx, rc) };
                }
            }
            break '__lbl_fail;
        }
        if ((((rc) == ((0 as i32)))) && (((synx_util_get_object_status(synx_obj)) != ((((1 as i32)) as u32))))) {
            rc = synx_native_signal_core(synx_obj, status, ((if ((((*(signal_cb)).flag) & ((((8 as i32)) as u32)))) != 0 { (1 as i32) } else { (0 as i32) })) != 0, (*(signal_cb)).ext_sync_id);
        }
        mutex_unlock((((&raw mut (*(synx_obj)).obj_lock)) as *mut mutex));
        if ((rc) != ((0 as i32))) {
            if (((synx_debug) & ((1 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: internal signaling %u failed=%d\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_signal_handler\0".as_ptr()) as *const u8), (716 as i32), h_synx, rc) };
            }
        }
    } // label: fail
    synx_util_put_object(synx_obj);
    {
        if (((synx_debug) & ((128 as i32)))) != 0 {
            { {
}
_printk(((b"\x016synx: %4s: %s: %d: signal cb destroyed %pK\n\0".as_ptr()) as *const u8), synx_debug_str((128 as i32)), ((b"synx_signal_handler\0".as_ptr()) as *const u8), (721 as i32), signal_cb) };
        }
    }
    kfree(((signal_cb) as *const core::ffi::c_void));
    {
        if (((synx_debug) & ((16 as i32)))) != 0 {
            { {
}
_printk(((b"\x016synx: %4s: %s: %d: signal handle %u dispatch complete=%d\0".as_ptr()) as *const u8), synx_debug_str((16 as i32)), ((b"synx_signal_handler\0".as_ptr()) as *const u8), (724 as i32), h_synx, rc) };
        }
    }
}

// source line 728
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_fence_callback(mut fence: *mut dma_fence, mut cb: *mut dma_fence_cb) {
    let mut status: i32 = 0 as i32;
    let mut signal_cb: *mut synx_signal_cb = { {
}
(((((((cb) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_signal_cb) };
    {
        if (((synx_debug) & ((8 as i32)))) != 0 {
            { {
}
_printk(((b"\x016synx: %4s: %s: %d: callback from external fence %pK for handle %u\n\0".as_ptr()) as *const u8), synx_debug_str((8 as i32)), ((b"synx_fence_callback\0".as_ptr()) as *const u8), (737 as i32), fence, (*(signal_cb)).handle) };
        }
    }
    status = dma_fence_get_status_locked(fence);
    if ((status) == ((1 as i32))) {
        status = (2 as i32);
    } else {
        if ((status) == (((4 as i32)).wrapping_neg())) {
            status = (4 as i32);
        } else {
            if ((((status) < ((0 as i32)))) && (((status) >= (((64 as i32)).wrapping_neg())))) {
                status = (5 as i32);
            } else {
                status = (((((status).wrapping_neg()) as u32)) as i32);
            }
        }
    }
    (*(signal_cb)).status = ((status) as u32);
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(signal_cb)).cb_dispatch)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(signal_cb)).cb_dispatch)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(signal_cb)).cb_dispatch)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(signal_cb)).cb_dispatch)) as *mut work_struct))).func = Some(synx_signal_handler);
        }
    }
    queue_work((*(synx_dev)).wq_cb, (((&raw mut (*(signal_cb)).cb_dispatch)) as *mut work_struct));
}

// source line 763
unsafe extern "C" fn synx_signal_offload_job(mut client: *mut synx_client, mut synx_obj: *mut synx_coredata, mut h_synx: u32, mut status: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut signal_cb: *mut synx_signal_cb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_signal_cb);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_fail: {
        rc = (0 as i32);
        signal_cb = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((88u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((88u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut synx_signal_cb);
        if IS_ERR_OR_NULL(((signal_cb) as *const core::ffi::c_void)) {
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_fail;
        }
        synx_util_get_object(synx_obj);
        (*(signal_cb)).handle = h_synx;
        (*(signal_cb)).status = status;
        (*(signal_cb)).synx_obj = synx_obj;
        (*(signal_cb)).flag = (((1 as i32)) as u32);
        {
            if (((synx_debug) & ((16 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] signal work queued for %u\n\0".as_ptr()) as *const u8), synx_debug_str((16 as i32)), ((b"synx_signal_offload_job\0".as_ptr()) as *const u8), (792 as i32), (*(client)).id, h_synx) };
            }
        }
        {
            {
                __init_work((((&raw mut (*(signal_cb)).cb_dispatch)) as *mut work_struct), (0 as i32));
                (*((((&raw mut (*(signal_cb)).cb_dispatch)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(signal_cb)).cb_dispatch)) as *mut work_struct))).entry)) as *mut list_head));
                (*((((&raw mut (*(signal_cb)).cb_dispatch)) as *mut work_struct))).func = Some(synx_signal_handler);
            }
        }
        queue_work((*(synx_dev)).wq_cb, (((&raw mut (*(signal_cb)).cb_dispatch)) as *mut work_struct));
    } // label: fail
    return rc;
    0 as i32
}

// source line 801
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_internal_signal(mut session: *mut synx_session, mut h_synx: u32, mut status: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut client: *mut synx_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_client);
    let mut synx_data: *mut synx_handle_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_handle_coredata);
    let mut synx_obj: *mut synx_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_coredata);
    '__lbl_fail: {
        rc = (0 as i32);
        synx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_handle_coredata);
        client = synx_get_client(session);
        if IS_ERR_OR_NULL(((client) as *const core::ffi::c_void)) {
            return ((22 as i32)).wrapping_neg();
        }
        if ((((status) <= ((((1 as i32)) as u32)))) || ((!(((((((status) == ((((2 as i32)) as u32)))) || (((status) == ((((4 as i32)) as u32)))))) || (((status) > ((((64 as i32)) as u32))))))))) {
            {
                if (((synx_debug) & ((1 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] signaling with wrong status: %u\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_internal_signal\0".as_ptr()) as *const u8), (818 as i32), (*(client)).id, status) };
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_fail;
        }
        synx_data = synx_util_acquire_handle(client, h_synx);
        synx_obj = synx_util_obtain_object(synx_data);
        if (((((IS_ERR_OR_NULL(((synx_obj) as *const core::ffi::c_void))) as i32)) != 0) || ((((IS_ERR_OR_NULL((((*(synx_obj)).fence) as *const core::ffi::c_void))) as i32)) != 0)) {
            {
                if (((synx_debug) & ((1 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] invalid handle access %u\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_internal_signal\0".as_ptr()) as *const u8), (829 as i32), (*(client)).id, h_synx) };
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_fail;
        }
        mutex_lock((((&raw mut (*(synx_obj)).obj_lock)) as *mut mutex));
        if (((((synx_util_is_global_handle(h_synx)) as i32)) != 0) || ((((synx_util_is_global_object(synx_obj)) as i32)) != 0)) {
            rc = synx_global_update_status((*(synx_obj)).global_idx, status);
        }
        if ((rc) != ((0 as i32))) {
            mutex_unlock((((&raw mut (*(synx_obj)).obj_lock)) as *mut mutex));
            {
                if (((synx_debug) & ((1 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] status update %d failed=%d\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_internal_signal\0".as_ptr()) as *const u8), (844 as i32), (*(client)).id, h_synx, rc) };
                }
            }
            break '__lbl_fail;
        }
        if ((((*(synx_obj)).num_bound_synxs) != 0) || ((!((list_empty((((((&raw mut (*(synx_obj)).reg_cbs_list)) as *mut list_head)) as *const list_head))) != 0)))) {
            rc = synx_signal_offload_job(client, synx_obj, h_synx, status);
        }
        rc = synx_native_signal_fence(synx_obj, status);
        if ((rc) != ((0 as i32))) {
            if (((synx_debug) & ((1 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] signaling %u failed=%d\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_internal_signal\0".as_ptr()) as *const u8), (861 as i32), (*(client)).id, h_synx, rc) };
            }
        }
        mutex_unlock((((&raw mut (*(synx_obj)).obj_lock)) as *mut mutex));
    } // label: fail
    synx_util_release_handle(synx_data);
    synx_put_client(client);
    return rc;
    0 as i32
}

// source line 870
unsafe extern "C" fn synx_match_payload(mut cb_payload: *mut synx_kernel_payload, mut payload: *mut synx_kernel_payload) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((((IS_ERR_OR_NULL(((cb_payload) as *const core::ffi::c_void))) as i32)) != 0) || ((((IS_ERR_OR_NULL(((payload) as *const core::ffi::c_void))) as i32)) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((((((match ((*(cb_payload)).cb_func) { Some(__f) => __f as usize, None => 0usize }) as u64)) == (((match ((*(payload)).cb_func) { Some(__f) => __f as usize, None => 0usize }) as u64)))) && ((((*(cb_payload)).data) == ((*(payload)).data)))) {
        if ((*(payload)).cancel_cb_func).is_some() {
            (*(cb_payload)).cb_func = (*(payload)).cancel_cb_func;
            rc = (1 as i32);
        } else {
            rc = (2 as i32);
            {
                if (((synx_debug) & ((16 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: kernel cb de-registration success\n\0".as_ptr()) as *const u8), synx_debug_str((16 as i32)), ((b"synx_match_payload\0".as_ptr()) as *const u8), (887 as i32)) };
                }
            }
        }
    }
    return rc;
}

// source line 898
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_timer_handler(mut cb_dispatch: *mut work_struct) {
    let mut synx_timer_cb: *mut synx_timer_cb_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_timer_cb_data);
    let mut synx_cb: *mut synx_cb_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_cb_data);
    let mut cur: *mut synx_cb_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_cb_data);
    let mut synx_cb_temp: *mut synx_cb_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_cb_data);
    let mut client: *mut synx_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_client);
    let mut synx_data: *mut synx_handle_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_handle_coredata);
    let mut synx_obj: *mut synx_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_coredata);
    '__lbl_free: {
        '__lbl_fail: {
            synx_timer_cb = { {
}
(((((((cb_dispatch) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_timer_cb_data) };
            synx_cb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_cb_data);
            synx_cb = (*(synx_timer_cb)).synx_cb;
            client = synx_get_client((*(synx_timer_cb)).session);
            if IS_ERR_OR_NULL(((client) as *const core::ffi::c_void)) {
                {
                    if (((synx_debug) & ((1 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016synx: %4s: %s: %d: invalid session data %pK in synx_cb %pK\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_timer_handler\0".as_ptr()) as *const u8), (914 as i32), (*(synx_timer_cb)).session, synx_cb) };
                    }
                }
                break '__lbl_free;
            }
            synx_data = synx_util_acquire_handle(client, (*(synx_timer_cb)).h_synx);
            synx_obj = synx_util_obtain_object(synx_data);
            if IS_ERR_OR_NULL(((synx_obj) as *const core::ffi::c_void)) {
                {
                    if (((synx_debug) & ((1 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess : %pK] invalid handle access 0x%x\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_timer_handler\0".as_ptr()) as *const u8), (922 as i32), (*(synx_timer_cb)).session, (*(synx_timer_cb)).h_synx) };
                    }
                }
                break '__lbl_fail;
            }
            {
                if (((synx_debug) & ((16 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: Timer callback expired for synx_cb %pK\n\0".as_ptr()) as *const u8), synx_debug_str((16 as i32)), ((b"synx_timer_handler\0".as_ptr()) as *const u8), (925 as i32), synx_cb) };
                }
            }
            mutex_lock((((&raw mut (*(synx_obj)).obj_lock)) as *mut mutex));
            {
                { { let __v: *mut synx_cb_data = { {
}
((((((((*((((&raw mut (*(synx_obj)).reg_cbs_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((104 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_cb_data) }; cur = __v; __v }; { let __v: *mut synx_cb_data = { {
}
(((((((((*(cur)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((104 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_cb_data) }; synx_cb_temp = __v; __v } };
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut synx_cb_data = synx_cb_temp; cur = __v; __v }; { let __v: *mut synx_cb_data = { {
}
(((((((((*(synx_cb_temp)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((104 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_cb_data) }; synx_cb_temp = __v; __v } }; }
                    if !((!((list_is_head((((((&raw mut (*(cur)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(synx_obj)).reg_cbs_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                    if ((cur) == (synx_cb)) {
                        {
                            if (((synx_debug) & ((16 as i32)))) != 0 {
                                { {
}
_printk(((b"\x016synx: %4s: %s: %d: Deleting timer synx_cb %pK\n\0".as_ptr()) as *const u8), synx_debug_str((16 as i32)), ((b"synx_timer_handler\0".as_ptr()) as *const u8), (931 as i32), synx_cb) };
                            }
                        }
                        (*(synx_cb)).status = (((7 as i32)) as u32);
                        timer_delete((((&raw mut (*(synx_cb)).synx_timer)) as *mut timer_list));
                        list_del_init((((&raw mut (*(synx_cb)).node)) as *mut list_head));
                        queue_work((*(synx_dev)).wq_cb, (((&raw mut (*(synx_cb)).cb_dispatch)) as *mut work_struct));
                        break '__kf_loop_1;
                    }
                }
            }
            mutex_unlock((((&raw mut (*(synx_obj)).obj_lock)) as *mut mutex));
            synx_util_release_handle(synx_data);
        } // label: fail
        synx_put_client(client);
    } // label: free
    kfree(((synx_timer_cb) as *const core::ffi::c_void));
}

// source line 950
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_timer_cb(mut data: *mut timer_list) {
    let mut synx_cb: *mut synx_cb_data = { {
}
(((((((data) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_cb_data) };
    let mut synx_timer_cb: *mut synx_timer_cb_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_timer_cb_data);
    synx_timer_cb = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((56u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((56u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut synx_timer_cb_data);
    if IS_ERR_OR_NULL(((synx_timer_cb) as *const core::ffi::c_void)) {
        {
            if (((synx_debug) & ((1 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: Cannot allocate memory\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_timer_cb\0".as_ptr()) as *const u8), (959 as i32)) };
            }
        }
        return;
    }
    (*(synx_timer_cb)).synx_cb = synx_cb;
    (*(synx_timer_cb)).session = (*(synx_cb)).session;
    (*(synx_timer_cb)).h_synx = (*(synx_cb)).h_synx;
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(synx_timer_cb)).cb_dispatch)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(synx_timer_cb)).cb_dispatch)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(synx_timer_cb)).cb_dispatch)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(synx_timer_cb)).cb_dispatch)) as *mut work_struct))).func = Some(synx_timer_handler);
        }
    }
    queue_work((*(synx_dev)).wq_cb, (((&raw mut (*(synx_timer_cb)).cb_dispatch)) as *mut work_struct));
}

// source line 975
unsafe extern "C" fn synx_start_timer(mut synx_cb: *mut synx_cb_data) -> i32 {
    let mut rc: i32 = (0 as i32);
    timer_init_key((((&raw mut (*(synx_cb)).synx_timer)) as *mut timer_list), Some(synx_timer_cb), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
    rc = mod_timer((((&raw mut (*(synx_cb)).synx_timer)) as *mut timer_list), ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(msecs_to_jiffies((((*(synx_cb)).timeout) as u32)))));
    {
        if (((synx_debug) & ((16 as i32)))) != 0 {
            { {
}
_printk(((b"\x016synx: %4s: %s: %d: Timer started for synx_cb %p timeout 0x%llx\n\0".as_ptr()) as *const u8), synx_debug_str((16 as i32)), ((b"synx_start_timer\0".as_ptr()) as *const u8), (983 as i32), synx_cb, (*(synx_cb)).timeout) };
        }
    }
    return rc;
}

// source line 987
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_internal_async_wait(mut session: *mut synx_session, mut params: *mut synx_callback_params) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut idx: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut client: *mut synx_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_client);
    let mut synx_data: *mut synx_handle_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_handle_coredata);
    let mut synx_obj: *mut synx_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_coredata);
    let mut synx_cb: *mut synx_cb_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_cb_data);
    let mut payload: synx_kernel_payload = core::mem::zeroed::<synx_kernel_payload>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_fail: {
        '__lbl_release: {
            rc = (0 as i32);
            if (((((IS_ERR_OR_NULL(((session) as *const core::ffi::c_void))) as i32)) != 0) || ((((IS_ERR_OR_NULL(((params) as *const core::ffi::c_void))) as i32)) != 0)) {
                return ((22 as i32)).wrapping_neg();
            }
            client = synx_get_client(session);
            if IS_ERR_OR_NULL(((client) as *const core::ffi::c_void)) {
                return ((22 as i32)).wrapping_neg();
            }
            synx_data = synx_util_acquire_handle(client, (*(params)).h_synx);
            synx_obj = synx_util_obtain_object(synx_data);
            if IS_ERR_OR_NULL(((synx_obj) as *const core::ffi::c_void)) {
                {
                    if (((synx_debug) & ((1 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] invalid handle access %u\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_internal_async_wait\0".as_ptr()) as *const u8), (1011 as i32), (*(client)).id, (*(params)).h_synx) };
                    }
                }
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_fail;
            }
            mutex_lock((((&raw mut (*(synx_obj)).obj_lock)) as *mut mutex));
            synx_cb = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((120u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((120u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut synx_cb_data);
            if IS_ERR_OR_NULL(((synx_cb) as *const core::ffi::c_void)) {
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_release;
            }
            (payload).h_synx = (*(params)).h_synx;
            (payload).cb_func = (*(params)).cb_func;
            (payload).data = (*(params)).userdata;
            rc = synx_util_alloc_cb_entry(client, (((&raw mut (payload))) as *mut synx_kernel_payload), (((&raw mut (idx))) as *mut u32));
            if (rc) != 0 {
                {
                    if (((synx_debug) & ((1 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] error allocating cb entry\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_internal_async_wait\0".as_ptr()) as *const u8), (1032 as i32), (*(client)).id) };
                    }
                }
                kfree(((synx_cb) as *const core::ffi::c_void));
                break '__lbl_release;
            }
            if (((((synx_util_is_global_handle((*(params)).h_synx)) as i32)) != 0) || ((((synx_util_is_global_object(synx_obj)) as i32)) != 0)) {
                status = synx_global_test_status_set_wait(synx_util_global_idx((*(params)).h_synx), (0 as u32));
                if ((status) != ((((1 as i32)) as u32))) {
                    if synx_util_is_merged_object(synx_obj) {
                        synx_native_signal_merged_fence(synx_obj, status);
                    } else {
                        synx_native_signal_fence(synx_obj, status);
                    }
                }
            }
            status = synx_util_get_object_status(synx_obj);
            (*(synx_cb)).session = session;
            (*(synx_cb)).idx = idx;
            (*(synx_cb)).h_synx = (*(params)).h_synx;
            {
                {
                    __init_work((((&raw mut (*(synx_cb)).cb_dispatch)) as *mut work_struct), (0 as i32));
                    (*((((&raw mut (*(synx_cb)).cb_dispatch)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                    INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(synx_cb)).cb_dispatch)) as *mut work_struct))).entry)) as *mut list_head));
                    (*((((&raw mut (*(synx_cb)).cb_dispatch)) as *mut work_struct))).func = Some(synx_util_cb_dispatch);
                }
            }
            if ((status) == ((((1 as i32)) as u32))) {
                list_add((((&raw mut (*(synx_cb)).node)) as *mut list_head), (((&raw mut (*(synx_obj)).reg_cbs_list)) as *mut list_head));
                {
                    if (((synx_debug) & ((16 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] callback added for handle %u\n\0".as_ptr()) as *const u8), synx_debug_str((16 as i32)), ((b"synx_internal_async_wait\0".as_ptr()) as *const u8), (1063 as i32), (*(client)).id, (*(params)).h_synx) };
                    }
                }
                (*(synx_cb)).timeout = (*(params)).timeout_ms;
                if (((*(params)).timeout_ms) != (((((1 as i32)).wrapping_neg()) as u64))) {
                    rc = synx_start_timer(synx_cb);
                    if ((rc) != ((0 as i32))) {
                        {
                            if (((synx_debug) & ((1 as i32)))) != 0 {
                                { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] timer start failed - synx_cb: %p, params->timeout_ms: 0x%llx, handle: 0x%x, ret : %d\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_internal_async_wait\0".as_ptr()) as *const u8), (1071 as i32), (*(client)).id, synx_cb, (*(params)).timeout_ms, (*(params)).h_synx, rc) };
                            }
                        }
                        break '__lbl_release;
                    }
                }
            } else {
                (*(synx_cb)).status = status;
                {
                    if (((synx_debug) & ((16 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] callback queued for handle %u\n\0".as_ptr()) as *const u8), synx_debug_str((16 as i32)), ((b"synx_internal_async_wait\0".as_ptr()) as *const u8), (1079 as i32), (*(client)).id, (*(params)).h_synx) };
                    }
                }
                queue_work((*(synx_dev)).wq_cb, (((&raw mut (*(synx_cb)).cb_dispatch)) as *mut work_struct));
            }
        } // label: release
        mutex_unlock((((&raw mut (*(synx_obj)).obj_lock)) as *mut mutex));
    } // label: fail
    synx_util_release_handle(synx_data);
    synx_put_client(client);
    return rc;
    0 as i32
}

// source line 1092
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_internal_cancel_async_wait(mut session: *mut synx_session, mut params: *mut synx_callback_params) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    let mut match_found: bool = false;
    let mut client: *mut synx_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_client);
    let mut synx_data: *mut synx_handle_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_handle_coredata);
    let mut synx_obj: *mut synx_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_coredata);
    let mut payload: synx_kernel_payload = core::mem::zeroed::<synx_kernel_payload>();
    let mut synx_cb: *mut synx_cb_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_cb_data);
    let mut synx_cb_temp: *mut synx_cb_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_cb_data);
    let mut cb_payload: *mut synx_client_cb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_client_cb);
    '__lbl_fail: {
        '__lbl_release: {
            rc = (0 as i32);
            ret = (0 as i32);
            match_found = ((0 as i32)) != 0;
            if (((((IS_ERR_OR_NULL(((session) as *const core::ffi::c_void))) as i32)) != 0) || ((((IS_ERR_OR_NULL(((params) as *const core::ffi::c_void))) as i32)) != 0)) {
                return ((22 as i32)).wrapping_neg();
            }
            client = synx_get_client(session);
            if IS_ERR_OR_NULL(((client) as *const core::ffi::c_void)) {
                return ((22 as i32)).wrapping_neg();
            }
            synx_data = synx_util_acquire_handle(client, (*(params)).h_synx);
            synx_obj = synx_util_obtain_object(synx_data);
            if IS_ERR_OR_NULL(((synx_obj) as *const core::ffi::c_void)) {
                {
                    if (((synx_debug) & ((1 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] invalid handle access %u\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_internal_cancel_async_wait\0".as_ptr()) as *const u8), (1118 as i32), (*(client)).id, (*(params)).h_synx) };
                    }
                }
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_fail;
            }
            mutex_lock((((&raw mut (*(synx_obj)).obj_lock)) as *mut mutex));
            if synx_util_is_external_object(synx_obj) {
                {
                    if (((synx_debug) & ((1 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016synx: %4s: %s: %d: cannot cancel wait on external fence\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_internal_cancel_async_wait\0".as_ptr()) as *const u8), (1126 as i32)) };
                    }
                }
                break '__lbl_release;
            }
            (payload).h_synx = (*(params)).h_synx;
            (payload).cb_func = (*(params)).cb_func;
            (payload).data = (*(params)).userdata;
            (payload).cancel_cb_func = (*(params)).cancel_cb_func;
            status = synx_util_get_object_status(synx_obj);
            if ((status) != ((((1 as i32)) as u32))) {
                {
                    if (((synx_debug) & ((1 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016synx: %4s: %s: %d: handle %u already signaled or timed out, cannot cancel\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_internal_cancel_async_wait\0".as_ptr()) as *const u8), (1139 as i32), (*(params)).h_synx) };
                    }
                }
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_release;
            }
            status = (((4 as i32)) as u32);
            {
                { { let __v: *mut synx_cb_data = { {
}
((((((((*((((&raw mut (*(synx_obj)).reg_cbs_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((104 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_cb_data) }; synx_cb = __v; __v }; { let __v: *mut synx_cb_data = { {
}
(((((((((*(synx_cb)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((104 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_cb_data) }; synx_cb_temp = __v; __v } };
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut synx_cb_data = synx_cb_temp; synx_cb = __v; __v }; { let __v: *mut synx_cb_data = { {
}
(((((((((*(synx_cb_temp)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((104 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_cb_data) }; synx_cb_temp = __v; __v } }; }
                    if !((!((list_is_head((((((&raw mut (*(synx_cb)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(synx_obj)).reg_cbs_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                    if (((*(synx_cb)).session) != (session)) {
                        continue '__kf_loop_1;
                    } else {
                        if (((((*(synx_cb)).idx) == ((0 as u32)))) || ((((*(synx_cb)).idx) >= ((((4096 as i32)) as u32))))) {
                            {
                                if (((synx_debug) & ((1 as i32)))) != 0 {
                                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] invalid callback data\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_internal_cancel_async_wait\0".as_ptr()) as *const u8), (1160 as i32), (*(client)).id) };
                                }
                            }
                            continue '__kf_loop_1;
                        }
                    }
                    cb_payload = (((((((&raw mut (*(client)).cb_table)) as *mut synx_client_cb)).wrapping_offset(((*(synx_cb)).idx) as isize))) as *mut synx_client_cb);
                    ret = synx_match_payload((((&raw mut (*(cb_payload)).kernel_cb)) as *mut synx_kernel_payload), (((&raw mut (payload))) as *mut synx_kernel_payload));
                    if (((*(synx_cb)).timeout) != (((((1 as i32)).wrapping_neg()) as u64))) {
                        {
                            if (((synx_debug) & ((16 as i32)))) != 0 {
                                { {
}
_printk(((b"\x016synx: %4s: %s: %d: Deleting timer synx_cb %p, timeout 0x%llx\n\0".as_ptr()) as *const u8), synx_debug_str((16 as i32)), ((b"synx_internal_cancel_async_wait\0".as_ptr()) as *const u8), (1169 as i32), synx_cb, (*(synx_cb)).timeout) };
                            }
                        }
                        timer_delete_sync((((&raw mut (*(synx_cb)).synx_timer)) as *mut timer_list));
                    }
                    match ((ret) as i128) {
                        1 => '__kf_sw_2: {
                            list_del_init((((&raw mut (*(synx_cb)).node)) as *mut list_head));
                            (*(synx_cb)).status = status;
                            queue_work((*(synx_dev)).wq_cb, (((&raw mut (*(synx_cb)).cb_dispatch)) as *mut work_struct));
                            match_found = ((1 as i32)) != 0;
                            break '__kf_sw_2;
                        },
                        2 => '__kf_sw_2: {
                            if (synx_util_clear_cb_entry(client, cb_payload)) != 0 {
                                if (((synx_debug) & ((1 as i32)))) != 0 {
                                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] error clearing cb %u\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_internal_cancel_async_wait\0".as_ptr()) as *const u8), (1186 as i32), (*(client)).id, (*(params)).h_synx) };
                                }
                            }
                            list_del_init((((&raw mut (*(synx_cb)).node)) as *mut list_head));
                            kfree(((synx_cb) as *const core::ffi::c_void));
                            match_found = ((1 as i32)) != 0;
                            break '__kf_sw_2;
                        },
                        _ => '__kf_sw_2: {
                            break '__kf_sw_2;
                        },
                    }
                }
            }
            if (!(match_found)) {
                rc = ((22 as i32)).wrapping_neg();
            }
        } // label: release
        mutex_unlock((((&raw mut (*(synx_obj)).obj_lock)) as *mut mutex));
    } // label: fail
    synx_util_release_handle(synx_data);
    synx_put_client(client);
    return rc;
    0 as i32
}

// source line 1207
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_internal_merge(mut session: *mut synx_session, mut params: *mut synx_merge_params) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut num_signaled: i32 = 0 as i32;
    let mut count: u32 = 0 as u32;
    let mut h_child: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut h_child_list: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut h_child_idx_list: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut client: *mut synx_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_client);
    let mut fences: *mut *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut dma_fence);
    let mut map_entry: *mut synx_map_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_map_entry);
    let mut synx_obj: *mut synx_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_coredata);
    let mut synx_obj_child: *mut synx_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_coredata);
    let mut synx_data_child: *mut synx_handle_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_handle_coredata);
    let mut synx_data_merged: *mut synx_handle_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_handle_coredata);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_fail: {
        '__lbl_clean_up: {
            '__lbl_clear: {
                rc = (0 as i32);
                num_signaled = (0 as i32);
                count = (0 as u32);
                status = (((1 as i32)) as u32);
                h_child_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
                h_child_idx_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
                fences = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut dma_fence);
                map_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_map_entry);
                synx_data_merged = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_handle_coredata);
                if (((((IS_ERR_OR_NULL(((session) as *const core::ffi::c_void))) as i32)) != 0) || ((((IS_ERR_OR_NULL(((params) as *const core::ffi::c_void))) as i32)) != 0)) {
                    return ((22 as i32)).wrapping_neg();
                }
                if (((((IS_ERR_OR_NULL((((*(params)).h_synxs) as *const core::ffi::c_void))) as i32)) != 0) || ((((IS_ERR_OR_NULL((((*(params)).h_merged_obj) as *const core::ffi::c_void))) as i32)) != 0)) {
                    {
                        if (((synx_debug) & ((1 as i32)))) != 0 {
                            { {
}
_printk(((b"\x016synx: %4s: %s: %d: invalid arguments\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_internal_merge\0".as_ptr()) as *const u8), (1225 as i32)) };
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                }
                client = synx_get_client(session);
                if IS_ERR_OR_NULL(((client) as *const core::ffi::c_void)) {
                    return ((22 as i32)).wrapping_neg();
                }
                synx_obj = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((336u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((336u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut synx_coredata);
                if IS_ERR_OR_NULL(((synx_obj) as *const core::ffi::c_void)) {
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_fail;
                }
                rc = synx_util_validate_merge(client, (*(params)).h_synxs, (*(params)).num_objs, (((&raw mut (fences))) as *mut *mut *mut dma_fence), (((&raw mut (count))) as *mut u32));
                if ((rc) < ((0 as i32))) {
                    {
                        if (((synx_debug) & ((1 as i32)))) != 0 {
                            { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] merge validation failed\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_internal_merge\0".as_ptr()) as *const u8), (1244 as i32), (*(client)).id) };
                        }
                    }
                    rc = ((22 as i32)).wrapping_neg();
                    kfree(((synx_obj) as *const core::ffi::c_void));
                    break '__lbl_fail;
                }
                rc = synx_util_init_group_coredata(synx_obj, fences, params, count, (*(client)).dma_context);
                if (rc) != 0 {
                    {
                        if (((synx_debug) & ((1 as i32)))) != 0 {
                            { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] error initializing merge handle\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_internal_merge\0".as_ptr()) as *const u8), (1256 as i32), (*(client)).id) };
                        }
                    }
                    break '__lbl_clean_up;
                }
                map_entry = synx_util_insert_to_map(synx_obj, (*((*(params)).h_merged_obj)), (0 as u32));
                if IS_ERR_OR_NULL(((map_entry) as *const core::ffi::c_void)) {
                    rc = ((__kforge_ptr_err(((map_entry) as *const core::ffi::c_void))) as i32);
                    dma_fence_put((*(synx_obj)).fence);
                    kfree(((synx_obj) as *const core::ffi::c_void));
                    break '__lbl_fail;
                }
                rc = synx_util_add_callback(synx_obj, (*((*(params)).h_merged_obj)));
                if ((rc) != ((0 as i32))) {
                    break '__lbl_clean_up;
                }
                rc = synx_util_init_handle(client, synx_obj, (*(params)).h_merged_obj, ((map_entry) as *mut core::ffi::c_void), (((&raw mut (synx_data_merged))) as *mut *mut synx_handle_coredata));
                if (rc) != 0 {
                    {
                        if (((synx_debug) & ((1 as i32)))) != 0 {
                            { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] unable to init merge handle %u\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_internal_merge\0".as_ptr()) as *const u8), (1284 as i32), (*(client)).id, (*((*(params)).h_merged_obj))) };
                        }
                    }
                    break '__lbl_clean_up;
                }
                h_child_list = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof(((((count).wrapping_mul((((4 as i32)) as u32)))) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof(((((count).wrapping_mul((((4 as i32)) as u32)))) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut u32);
                if IS_ERR_OR_NULL(((h_child_list) as *const core::ffi::c_void)) {
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_clear;
                }
                h_child_idx_list = (({ { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = _kzalloc_noprof(((((count).wrapping_mul((((4 as i32)) as u32)))) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__3 = _kzalloc_noprof(((((count).wrapping_mul((((4 as i32)) as u32)))) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__3 } }) as *mut u32);
                if IS_ERR_OR_NULL(((h_child_idx_list) as *const core::ffi::c_void)) {
                    kfree(((h_child_list) as *const core::ffi::c_void));
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_clear;
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < (count))) { break '__kf_loop_1; }
                        h_child = synx_util_get_fence_entry((((*(fences).wrapping_offset((i) as isize))) as u64), (((1 as i32)) as u32));
                        if (!(synx_util_is_global_handle(h_child))) {
                            continue '__kf_loop_1;
                        }
                        (*(h_child_list).wrapping_offset((num_signaled) as isize)) = h_child;
                        (*(h_child_idx_list).wrapping_offset(({ let __old = num_signaled; let __nv = (__old).wrapping_add(1); num_signaled = __nv; __old }) as isize)) = synx_util_global_idx(h_child);
                    }
                }
                if ((((*(params)).flags) & ((((2 as i32)) as u32)))) != 0 {
                    rc = synx_global_merge(h_child_idx_list, ((num_signaled) as u32), synx_util_global_idx((*((*(params)).h_merged_obj))));
                    if ((rc) != ((0 as i32))) {
                        {
                            if (((synx_debug) & ((1 as i32)))) != 0 {
                                { {
}
_printk(((b"\x016synx: %4s: %s: %d: global merge failed\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_internal_merge\0".as_ptr()) as *const u8), (1314 as i32)) };
                            }
                        }
                        kfree(((h_child_list) as *const core::ffi::c_void));
                        kfree(((h_child_idx_list) as *const core::ffi::c_void));
                        break '__lbl_clear;
                    }
                } else {
                    {
                        i = (0 as i32);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < (num_signaled))) { break '__kf_loop_2; }
                            status = synx_global_test_status_set_wait(synx_util_global_idx((*(h_child_list).wrapping_offset((i) as isize))), (0 as u32));
                            if ((status) != ((((1 as i32)) as u32))) {
                                synx_data_child = synx_util_acquire_handle(client, (*(h_child_list).wrapping_offset((i) as isize)));
                                synx_obj_child = synx_util_obtain_object(synx_data_child);
                                if IS_ERR_OR_NULL(((synx_obj_child) as *const core::ffi::c_void)) {
                                    {
                                        if (((synx_debug) & ((1 as i32)))) != 0 {
                                            { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] invalid child handle %u\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_internal_merge\0".as_ptr()) as *const u8), (1331 as i32), (*(client)).id, (*(h_child_list).wrapping_offset((i) as isize))) };
                                        }
                                    }
                                    continue '__kf_loop_2;
                                }
                                mutex_lock((((&raw mut (*(synx_obj_child)).obj_lock)) as *mut mutex));
                                if (((*(synx_obj)).status) == ((((1 as i32)) as u32))) {
                                    rc = synx_native_signal_fence(synx_obj_child, status);
                                }
                                mutex_unlock((((&raw mut (*(synx_obj_child)).obj_lock)) as *mut mutex));
                                if ((rc) != ((0 as i32))) {
                                    if (((synx_debug) & ((1 as i32)))) != 0 {
                                        { {
}
_printk(((b"\x016synx: %4s: %s: %d: h_synx %u failed with status %d\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_internal_merge\0".as_ptr()) as *const u8), (1339 as i32), (*(h_child_list).wrapping_offset((i) as isize)), rc) };
                                    }
                                }
                                synx_util_release_handle(synx_data_child);
                            }
                        }
                    }
                }
                {
                    if (((synx_debug) & ((128 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] merge allocated %u, core %pK, fence %pK\n\0".as_ptr()) as *const u8), synx_debug_str((128 as i32)), ((b"synx_internal_merge\0".as_ptr()) as *const u8), (1349 as i32), (*(client)).id, (*((*(params)).h_merged_obj)), synx_obj, (*(synx_obj)).fence) };
                    }
                }
                kfree(((h_child_list) as *const core::ffi::c_void));
                kfree(((h_child_idx_list) as *const core::ffi::c_void));
                if !(synx_data_merged).is_null() {
                    synx_util_release_handle(synx_data_merged);
                }
                synx_put_client(client);
                return (0 as i32);
            } // label: clear
            synx_native_release_core(client, (*((*(params)).h_merged_obj)));
            if !(synx_data_merged).is_null() {
                synx_util_release_handle(synx_data_merged);
            }
            synx_put_client(client);
            return rc;
        } // label: clean_up
        if IS_ERR_OR_NULL(((map_entry) as *const core::ffi::c_void)) {
            kfree(((synx_obj) as *const core::ffi::c_void));
            synx_util_merge_error(client, (*(params)).h_synxs, count);
            if ((((*(params)).num_objs) != 0) && ((((*(params)).num_objs) <= (count)))) {
                kfree(((fences) as *const core::ffi::c_void));
            }
        } else {
            synx_util_release_map_entry(map_entry);
        }
    } // label: fail
    synx_put_client(client);
    return rc;
    0 as i32
}

// source line 1382
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_native_release_core(mut client: *mut synx_client, mut h_synx: u32) -> i32 {
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    let mut curr: *mut synx_handle_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_handle_coredata);
    let mut synx_handle: *mut synx_handle_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_handle_coredata);
    spin_lock_bh((((&raw mut (*(client)).handle_map_lock)) as *mut spinlock));
    {
        curr = { let mut ____ptr: *mut hlist_node = (*((((((((&raw mut (*(client)).handle_map)) as *mut hlist_head)).wrapping_offset((hash_32(h_synx, (((8 as i32)) as u32))) as isize))) as *mut hlist_head))).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_handle_coredata) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_handle_coredata) }) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut synx_handle_coredata = { let mut ____ptr: *mut hlist_node = ((*(curr)).node).next;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_handle_coredata) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_handle_coredata) }) }; curr = __v; __v }; }
            if !(!(curr).is_null()) { break '__kf_loop_1; }
            if (((((*(curr)).key) == (h_synx))) && ((((*(curr)).rel_count) != ((0 as u32))))) {
                { let __lp = ((&raw mut (*(curr)).rel_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                synx_handle = curr;
                rc = (0 as i32);
                break '__kf_loop_1;
            }
        }
    }
    spin_unlock_bh((((&raw mut (*(client)).handle_map_lock)) as *mut spinlock));
    synx_util_release_handle(synx_handle);
    return rc;
}

// source line 1407
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_internal_release(mut session: *mut synx_session, mut h_synx: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut client: *mut synx_client = synx_get_client(session);
    if IS_ERR_OR_NULL(((client) as *const core::ffi::c_void)) {
        return ((22 as i32)).wrapping_neg();
    }
    rc = synx_native_release_core(client, h_synx);
    synx_put_client(client);
    return rc;
}

// source line 1422
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_internal_wait(mut session: *mut synx_session, mut h_synx: u32, mut timeout_ms: u64) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut timeleft: u64 = 0 as u64;
    let mut client: *mut synx_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_client);
    let mut synx_data: *mut synx_handle_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_handle_coredata);
    let mut synx_obj: *mut synx_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_coredata);
    '__lbl_fail: {
        rc = (0 as i32);
        client = synx_get_client(session);
        if IS_ERR_OR_NULL(((client) as *const core::ffi::c_void)) {
            return ((22 as i32)).wrapping_neg();
        }
        synx_data = synx_util_acquire_handle(client, h_synx);
        synx_obj = synx_util_obtain_object(synx_data);
        if (((((IS_ERR_OR_NULL(((synx_obj) as *const core::ffi::c_void))) as i32)) != 0) || ((((IS_ERR_OR_NULL((((*(synx_obj)).fence) as *const core::ffi::c_void))) as i32)) != 0)) {
            {
                if (((synx_debug) & ((1 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] invalid handle access %u\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_internal_wait\0".as_ptr()) as *const u8), (1440 as i32), (*(client)).id, h_synx) };
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_fail;
        }
        if synx_util_is_global_handle(h_synx) {
            rc = ((synx_global_test_status_set_wait(synx_util_global_idx(h_synx), (0 as u32))) as i32);
            if ((rc) != ((1 as i32))) {
                mutex_lock((((&raw mut (*(synx_obj)).obj_lock)) as *mut mutex));
                if synx_util_is_merged_object(synx_obj) {
                    synx_native_signal_merged_fence(synx_obj, ((rc) as u32));
                } else {
                    synx_native_signal_fence(synx_obj, ((rc) as u32));
                }
                mutex_unlock((((&raw mut (*(synx_obj)).obj_lock)) as *mut mutex));
            }
        }
        timeleft = ((dma_fence_wait_timeout((*(synx_obj)).fence, ((0 as i32)) != 0, ((msecs_to_jiffies(((timeout_ms) as u32))) as i64))) as u64);
        if ((timeleft) <= ((0 as u64))) {
            {
                if (((synx_debug) & ((1 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] wait timeout for handle %u\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_internal_wait\0".as_ptr()) as *const u8), (1463 as i32), (*(client)).id, h_synx) };
                }
            }
            rc = ((110 as i32)).wrapping_neg();
            break '__lbl_fail;
        }
        mutex_lock((((&raw mut (*(synx_obj)).obj_lock)) as *mut mutex));
        rc = ((synx_util_get_object_status(synx_obj)) as i32);
        mutex_unlock((((&raw mut (*(synx_obj)).obj_lock)) as *mut mutex));
    } // label: fail
    synx_util_release_handle(synx_data);
    synx_put_client(client);
    return rc;
    0 as i32
}

// source line 1478
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_bind(mut session: *mut synx_session, mut h_synx: u32, mut external_sync: synx_external_desc_v2) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: u32 = 0 as u32;
    let mut bound_idx: u32 = 0 as u32;
    let mut client: *mut synx_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_client);
    let mut synx_data: *mut synx_handle_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_handle_coredata);
    let mut synx_obj: *mut synx_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_coredata);
    let mut data: *mut synx_signal_cb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_signal_cb);
    let mut bind_ops: *mut bind_operations = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bind_operations);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_fail: {
        '__lbl_release: {
            rc = (0 as i32);
            synx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_handle_coredata);
            data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_signal_cb);
            bind_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bind_operations);
            client = synx_get_client(session);
            if IS_ERR_OR_NULL(((client) as *const core::ffi::c_void)) {
                return ((22 as i32)).wrapping_neg();
            }
            synx_data = synx_util_acquire_handle(client, h_synx);
            synx_obj = synx_util_obtain_object(synx_data);
            if IS_ERR_OR_NULL(((synx_obj) as *const core::ffi::c_void)) {
                if (((rc) != 0) || (!(synx_data).is_null())) {
                    if (((synx_debug) & ((1 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] invalid handle access %u\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_bind\0".as_ptr()) as *const u8), (1501 as i32), (*(client)).id, h_synx) };
                    }
                }
                break '__lbl_fail;
            }
            bind_ops = synx_util_get_bind_ops((external_sync).r#type);
            if IS_ERR_OR_NULL(((bind_ops) as *const core::ffi::c_void)) {
                {
                    if (((synx_debug) & ((1 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] invalid bind ops for %u\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_bind\0".as_ptr()) as *const u8), (1509 as i32), (*(client)).id, (external_sync).r#type) };
                    }
                }
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_fail;
            }
            mutex_lock((((&raw mut (*(synx_obj)).obj_lock)) as *mut mutex));
            if synx_util_is_merged_object(synx_obj) {
                {
                    if (((synx_debug) & ((1 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] cannot bind to composite handle %u\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_bind\0".as_ptr()) as *const u8), (1518 as i32), (*(client)).id, h_synx) };
                    }
                }
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_release;
            }
            if (((*(synx_obj)).num_bound_synxs) >= ((((8 as i32)) as u32))) {
                {
                    if (((synx_debug) & ((1 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] max bindings reached for handle %u\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_bind\0".as_ptr()) as *const u8), (1526 as i32), (*(client)).id, h_synx) };
                    }
                }
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_release;
            }
            {
                i = (0 as u32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((*(synx_obj)).num_bound_synxs))) { break '__kf_loop_1; }
                    if (((((external_sync).id) == ((((*((((&raw mut (*(synx_obj)).bound_synxs)) as *mut synx_bind_desc)).wrapping_offset((i) as isize))).external_desc).id))) && ((((external_sync).r#type) == ((((*((((&raw mut (*(synx_obj)).bound_synxs)) as *mut synx_bind_desc)).wrapping_offset((i) as isize))).external_desc).r#type)))) {
                        {
                            if (((synx_debug) & ((1 as i32)))) != 0 {
                                { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] duplicate bind for sync %llu\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_bind\0".as_ptr()) as *const u8), (1539 as i32), (*(client)).id, (external_sync).id) };
                            }
                        }
                        rc = ((114 as i32)).wrapping_neg();
                        break '__lbl_release;
                    }
                }
            }
            data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((88u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((88u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut synx_signal_cb);
            if IS_ERR_OR_NULL(((data) as *const core::ffi::c_void)) {
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_release;
            }
            synx_util_get_object(synx_obj);
            (*(data)).handle = h_synx;
            (*(data)).synx_obj = synx_obj;
            bound_idx = (*(synx_obj)).num_bound_synxs;
            memcpy((((((((((&raw mut (*(synx_obj)).bound_synxs)) as *mut synx_bind_desc)).wrapping_offset((bound_idx) as isize))) as *mut synx_bind_desc)) as *mut core::ffi::c_void), (((((&raw mut (external_sync))) as *mut synx_external_desc_v2)) as *const core::ffi::c_void), (16u64));
            ((*((((&raw mut (*(synx_obj)).bound_synxs)) as *mut synx_bind_desc)).wrapping_offset((bound_idx) as isize))).external_data = ((data) as *mut core::ffi::c_void);
            { let __lp = ((&raw mut (*(synx_obj)).num_bound_synxs)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            mutex_unlock((((&raw mut (*(synx_obj)).obj_lock)) as *mut mutex));
            rc = (((*(bind_ops)).register_callback).unwrap_unchecked())(Some(synx_external_callback), ((data) as *mut core::ffi::c_void), (((external_sync).id) as i32));
            if (rc) != 0 {
                {
                    if (((synx_debug) & ((1 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] callback reg failed for %llu\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_bind\0".as_ptr()) as *const u8), (1570 as i32), (*(client)).id, (external_sync).id) };
                    }
                }
                mutex_lock((((&raw mut (*(synx_obj)).obj_lock)) as *mut mutex));
                memset((((((((((&raw mut (*(synx_obj)).bound_synxs)) as *mut synx_bind_desc)).wrapping_offset((bound_idx) as isize))) as *mut synx_bind_desc)) as *mut core::ffi::c_void), (0 as i32), (16u64));
                { let __lp = ((&raw mut (*(synx_obj)).num_bound_synxs)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                mutex_unlock((((&raw mut (*(synx_obj)).obj_lock)) as *mut mutex));
                synx_util_put_object(synx_obj);
                kfree(((data) as *const core::ffi::c_void));
                break '__lbl_fail;
            }
            synx_util_release_handle(synx_data);
            {
                if (((synx_debug) & ((8 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] ext sync %llu bound to handle %u\n\0".as_ptr()) as *const u8), synx_debug_str((8 as i32)), ((b"synx_bind\0".as_ptr()) as *const u8), (1584 as i32), (*(client)).id, (external_sync).id, h_synx) };
                }
            }
            synx_put_client(client);
            return (0 as i32);
        } // label: release
        mutex_unlock((((&raw mut (*(synx_obj)).obj_lock)) as *mut mutex));
    } // label: fail
    synx_util_release_handle(synx_data);
    synx_put_client(client);
    return rc;
    0 as i32
}

// source line 1597
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_internal_get_status(mut session: *mut synx_session, mut h_synx: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut status: i32 = 0 as i32;
    let mut client: *mut synx_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_client);
    let mut synx_data: *mut synx_handle_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_handle_coredata);
    let mut synx_obj: *mut synx_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_coredata);
    '__lbl_fail: {
        rc = (0 as i32);
        status = (0 as i32);
        client = synx_get_client(session);
        if IS_ERR_OR_NULL(((client) as *const core::ffi::c_void)) {
            return ((22 as i32)).wrapping_neg();
        }
        synx_data = synx_util_acquire_handle(client, h_synx);
        synx_obj = synx_util_obtain_object(synx_data);
        if (((((IS_ERR_OR_NULL(((synx_obj) as *const core::ffi::c_void))) as i32)) != 0) || ((((IS_ERR_OR_NULL((((*(synx_obj)).fence) as *const core::ffi::c_void))) as i32)) != 0)) {
            {
                if (((synx_debug) & ((1 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] invalid handle access %u\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_internal_get_status\0".as_ptr()) as *const u8), (1615 as i32), (*(client)).id, h_synx) };
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_fail;
        }
        mutex_lock((((&raw mut (*(synx_obj)).obj_lock)) as *mut mutex));
        status = ((synx_util_get_object_status(synx_obj)) as i32);
        rc = (((*(synx_obj)).status) as i32);
        mutex_unlock((((&raw mut (*(synx_obj)).obj_lock)) as *mut mutex));
        {
            if (((synx_debug) & ((16 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] handle %u synx coredata status %d and dma fence status %d\n\0".as_ptr()) as *const u8), synx_debug_str((16 as i32)), ((b"synx_internal_get_status\0".as_ptr()) as *const u8), (1626 as i32), (*(client)).id, h_synx, rc, status) };
            }
        }
    } // label: fail
    synx_util_release_handle(synx_data);
    synx_put_client(client);
    return rc;
    0 as i32
}

// source line 1634
unsafe extern "C" fn synx_handle_conversion(mut client: *mut synx_client, mut h_synx: *mut u32, mut old_entry: *mut synx_map_entry) -> *mut synx_map_entry {
    let mut rc: i32 = 0 as i32;
    let mut map_entry: *mut synx_map_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_map_entry);
    let mut synx_obj: *mut synx_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_coredata);
    if IS_ERR_OR_NULL(((old_entry) as *const core::ffi::c_void)) {
        old_entry = synx_util_get_map_entry((*(h_synx)));
        if IS_ERR_OR_NULL(((old_entry) as *const core::ffi::c_void)) {
            rc = ((__kforge_ptr_err(((old_entry) as *const core::ffi::c_void))) as i32);
            {
                if (((synx_debug) & ((1 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: invalid import handle %u err=%d\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_handle_conversion\0".as_ptr()) as *const u8), (1648 as i32), (*(h_synx)), rc) };
                }
            }
            return old_entry;
        }
    }
    synx_obj = (*(old_entry)).synx_obj;
    {
        if core::hint::unlikely(((synx_obj) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_coredata)))) {
            __kabi_asm_synx_driver_synx_1();
            {
                {
                }
                core::hint::unreachable_unchecked();
            }
        }
    }
    mutex_lock((((&raw mut (*(synx_obj)).obj_lock)) as *mut mutex));
    synx_util_get_object(synx_obj);
    if (((*(synx_obj)).global_idx) != ((0 as u32))) {
        (*(h_synx)) = synx_encode_handle((*(synx_obj)).global_idx, (0 as u32), ((1 as i32)) != 0);
        map_entry = synx_util_get_map_entry((*(h_synx)));
        if IS_ERR_OR_NULL(((map_entry) as *const core::ffi::c_void)) {
            map_entry = synx_util_insert_to_map(synx_obj, (*(h_synx)), (0 as u32));
            if IS_ERR_OR_NULL(((map_entry) as *const core::ffi::c_void)) {
                rc = ((__kforge_ptr_err(((map_entry) as *const core::ffi::c_void))) as i32);
                {
                    if (((synx_debug) & ((1 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016synx: %4s: %s: %d: addition of %u to map failed=%d\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_handle_conversion\0".as_ptr()) as *const u8), (1671 as i32), (*(h_synx)), rc) };
                    }
                }
            }
        }
    } else {
        { let __lp = ((&raw mut (*(synx_obj)).map_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        rc = synx_alloc_global_handle(h_synx);
        if ((rc) == ((0 as i32))) {
            (*(synx_obj)).global_idx = synx_util_global_idx((*(h_synx)));
            { let __lp = ((&raw mut (*(synx_obj)).r#type)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
            map_entry = synx_util_insert_to_map(synx_obj, (*(h_synx)), (0 as u32));
            if IS_ERR_OR_NULL(((map_entry) as *const core::ffi::c_void)) {
                rc = ((__kforge_ptr_err(((map_entry) as *const core::ffi::c_void))) as i32);
                synx_global_put_ref(synx_util_global_idx((*(h_synx))));
                {
                    if (((synx_debug) & ((1 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016synx: %4s: %s: %d: insertion of %u to map failed=%d\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_handle_conversion\0".as_ptr()) as *const u8), (1690 as i32), (*(h_synx)), rc) };
                    }
                }
            }
        }
    }
    mutex_unlock((((&raw mut (*(synx_obj)).obj_lock)) as *mut mutex));
    if IS_ERR_OR_NULL(((map_entry) as *const core::ffi::c_void)) {
        synx_util_put_object(synx_obj);
    }
    synx_util_release_map_entry(old_entry);
    return map_entry;
}

// source line 1703
unsafe extern "C" fn synx_native_import_handle(mut client: *mut synx_client, mut params: *mut synx_import_indv_params) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut h_synx: u32 = 0 as u32;
    let mut core_id: u32 = 0 as u32;
    let mut map_entry: *mut synx_map_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_map_entry);
    let mut old_entry: *mut synx_map_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_map_entry);
    let mut synx_obj: *mut synx_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_coredata);
    let mut synx_data: *mut synx_handle_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_handle_coredata);
    let mut curr: *mut synx_handle_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_handle_coredata);
    let mut name: [u8; 64] = { let mut __init: [u8; 64] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut c_params: synx_create_params = { let mut __init: synx_create_params = core::mem::zeroed();
__init.name = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init };
    if (((((((((IS_ERR_OR_NULL(((client) as *const core::ffi::c_void))) as i32)) != 0) || ((((IS_ERR_OR_NULL(((params) as *const core::ffi::c_void))) as i32)) != 0))) || ((((IS_ERR_OR_NULL((((*(params)).fence) as *const core::ffi::c_void))) as i32)) != 0))) || ((((IS_ERR_OR_NULL((((*(params)).new_h_synx) as *const core::ffi::c_void))) as i32)) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    h_synx = (*((((*(params)).fence) as *mut u32)));
    spin_lock_bh((((&raw mut (*(client)).handle_map_lock)) as *mut spinlock));
    {
        curr = { let mut ____ptr: *mut hlist_node = (*((((((((&raw mut (*(client)).handle_map)) as *mut hlist_head)).wrapping_offset((hash_32(h_synx, (((8 as i32)) as u32))) as isize))) as *mut hlist_head))).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_handle_coredata) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_handle_coredata) }) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut synx_handle_coredata = { let mut ____ptr: *mut hlist_node = ((*(curr)).node).next;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_handle_coredata) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_handle_coredata) }) }; curr = __v; __v }; }
            if !(!(curr).is_null()) { break '__kf_loop_1; }
            if (((((((*(curr)).key) == (h_synx))) && ((((*(curr)).rel_count) != ((0 as u32)))))) && ((((((synx_util_is_global_handle(h_synx)) as i32)) != 0) || (((((*(params)).flags) & ((((1 as i32)) as u32)))) != 0)))) {
                { let __lp = ((&raw mut (*(curr)).rel_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                kref_get((((&raw mut (*(curr)).refcount)) as *mut kref));
                synx_data = curr;
                break '__kf_loop_1;
            }
        }
    }
    spin_unlock_bh((((&raw mut (*(client)).handle_map_lock)) as *mut spinlock));
    if !(synx_data).is_null() {
        (*((*(params)).new_h_synx)) = h_synx;
        return (0 as i32);
    }
    map_entry = synx_util_get_map_entry(h_synx);
    if IS_ERR_OR_NULL(((map_entry) as *const core::ffi::c_void)) {
        core_id = ((((((((h_synx) as u64)) & ((983040 as u64)))) >> (((16 as i32)) as u32))) as u32);
        if ((core_id) == ((0 as u32))) {
            {
                if (((synx_debug) & ((1 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] invalid import handle %u\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_native_import_handle\0".as_ptr()) as *const u8), (1749 as i32), (*(client)).id, h_synx) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        } else {
            if synx_util_is_global_handle(h_synx) {
                synx_util_map_import_params_to_create(params, (((&raw mut (c_params))) as *mut synx_create_params));
                scnprintf((((&raw mut (name))) as *mut u8), (((64 as i32)) as u64), ((b"import-client-%d\0".as_ptr()) as *const u8), (*(get_current())).pid);
                (c_params).name = (((((&raw mut (name))) as *mut u8)) as *const u8);
                (c_params).h_synx = (((&raw mut (h_synx))) as *mut u32);
                rc = synx_native_create_core(client, (((&raw mut (c_params))) as *mut synx_create_params));
                if ((rc) != ((0 as i32))) {
                    return rc;
                }
                (*((*(params)).new_h_synx)) = h_synx;
                return (0 as i32);
            }
        }
        {
            if (((synx_debug) & ((1 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] invalid handle %u\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_native_import_handle\0".as_ptr()) as *const u8), (1768 as i32), (*(client)).id, h_synx) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    synx_obj = (*(map_entry)).synx_obj;
    {
        if core::hint::unlikely(((synx_obj) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_coredata)))) {
            __kabi_asm_synx_driver_synx_2();
            {
                {
                }
                core::hint::unreachable_unchecked();
            }
        }
    }
    if ((((((*(params)).flags) & ((((2 as i32)) as u32)))) != 0) && ((!(synx_util_is_global_handle(h_synx))))) {
        old_entry = map_entry;
        map_entry = synx_handle_conversion(client, (((&raw mut (h_synx))) as *mut u32), old_entry);
    }
    if IS_ERR_OR_NULL(((map_entry) as *const core::ffi::c_void)) {
        return ((22 as i32)).wrapping_neg();
    }
    (*((*(params)).new_h_synx)) = h_synx;
    rc = synx_util_init_handle(client, (*(map_entry)).synx_obj, (*(params)).new_h_synx, ((map_entry) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut synx_handle_coredata));
    if ((rc) != ((0 as i32))) {
        {
            if (((synx_debug) & ((1 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] init of imported handle %u failed=%d\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_native_import_handle\0".as_ptr()) as *const u8), (1792 as i32), (*(client)).id, h_synx, rc) };
            }
        }
        synx_util_release_map_entry(map_entry);
    }
    return rc;
}

// source line 1799
unsafe extern "C" fn synx_internal_get_handle_status(mut params: *mut synx_import_indv_params, mut h_hwfence: u32, mut signal_status: *mut u32, mut is_waiter: bool) -> i32 {
    let mut h_synx: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    '__lbl_bail: {
        status = (((1 as i32)) as u32);
        if (((((((IS_ERR_OR_NULL(((params) as *const core::ffi::c_void))) as i32)) != 0) || ((((IS_ERR_OR_NULL((((*(params)).fence) as *const core::ffi::c_void))) as i32)) != 0))) || ((!(((((*(params)).flags) & ((((8 as i32)) as u32)))) != 0)))) {
            {
                if (((synx_debug) & ((1 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: Invalid params \n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_internal_get_handle_status\0".as_ptr()) as *const u8), (1807 as i32)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        h_synx = synx_util_get_fence_entry((((*(params)).fence) as u64), (((1 as i32)) as u32));
        if ((((h_synx) == ((0 as u32)))) || ((!(synx_util_is_global_handle(h_synx))))) {
            {
                if (((synx_debug) & ((1 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: invalid fence id: %p \n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_internal_get_handle_status\0".as_ptr()) as *const u8), (1815 as i32), (*(params)).fence) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        status = ((synx_global_test_status_update_coredata(synx_util_global_idx(h_synx), (((5 as i32)) as u32), h_hwfence, is_waiter)) as u32);
        if ((status) != ((((1 as i32)) as u32))) {
            if ((status) < ((0 as u32))) {
                {
                    if (((synx_debug) & ((1 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016synx: %4s: %s: %d: Failed to update coredata err:%d \n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_internal_get_handle_status\0".as_ptr()) as *const u8), (1823 as i32), status) };
                    }
                }
                return ((status) as i32);
            }
            break '__lbl_bail;
        }
        (*((*(params)).new_h_synx)) = h_synx;
    } // label: bail
    (*(signal_status)) = status;
    return (0 as i32);
    0 as i32
}

// source line 1836
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_internal_share_handle_status(mut params: *mut synx_import_indv_params, mut h_hwfence: u32, mut signal_status: *mut u32) -> i32 {
    return synx_internal_get_handle_status(params, h_hwfence, signal_status, ((1 as i32)) != 0);
}

// source line 1844
unsafe extern "C" fn synx_register_hw_fence(mut client: *mut synx_client, mut params: *mut synx_import_indv_params) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut h_synx: u32 = 0 as u32;
    let mut signal_status: u32 = 0 as u32;
    '__lbl_bail: {
        rc = (0 as i32);
        signal_status = (((1 as i32)) as u32);
        if (((((((((IS_ERR_OR_NULL(((client) as *const core::ffi::c_void))) as i32)) != 0) || ((((IS_ERR_OR_NULL(((params) as *const core::ffi::c_void))) as i32)) != 0))) || ((((IS_ERR_OR_NULL((((*(params)).new_h_synx) as *const core::ffi::c_void))) as i32)) != 0))) || ((((IS_ERR_OR_NULL(((match ((hwfence_shared_ops).share_handle_status) { Some(__f) => __f as usize, None => 0usize }) as *const core::ffi::c_void))) as i32)) != 0)) {
            return ((22 as i32)).wrapping_neg();
        }
        h_synx = (*((*(params)).new_h_synx));
        rc = (((hwfence_shared_ops).share_handle_status).unwrap_unchecked())(params, h_synx, (((&raw mut (signal_status))) as *mut u32));
        if ((rc) != ((0 as i32))) {
            {
                if (((synx_debug) & ((1 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] failed to get hw fence status \t\t\tfor dma fence %pK, synx handle %u, err=%d\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_register_hw_fence\0".as_ptr()) as *const u8), (1863 as i32), (*(client)).id, (*(params)).fence, h_synx, rc) };
                }
            }
            break '__lbl_bail;
        }
        if ((signal_status) != ((((1 as i32)) as u32))) {
            synx_global_update_status(synx_util_global_idx(h_synx), signal_status);
            {
                if (((synx_debug) & ((8 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] Hw fence %u not registered, \t\t\tsynx handle %u signaled with status %d\0".as_ptr()) as *const u8), synx_debug_str((8 as i32)), ((b"synx_register_hw_fence\0".as_ptr()) as *const u8), (1874 as i32), (*(client)).id, (*((*(params)).new_h_synx)), h_synx, signal_status) };
                }
            }
            break '__lbl_bail;
        } else {
            rc = synx_internal_get_handle_status(params, (*((*(params)).new_h_synx)), (((&raw mut (signal_status))) as *mut u32), ((0 as i32)) != 0);
            if ((rc) != ((0 as i32))) {
                {
                    if (((synx_debug) & ((1 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] unable to register hw_fence %u, \t\t\t\tdma fence %pK with synx handle %u with err=%d\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_register_hw_fence\0".as_ptr()) as *const u8), (1886 as i32), (*(client)).id, (*((*(params)).new_h_synx)), (*(params)).fence, h_synx, rc) };
                    }
                }
                break '__lbl_bail;
            }
        }
        {
            if (((synx_debug) & ((8 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] Successfully registered hw fence %u with \t\tsynx handle %u for hw fence status %d\n\0".as_ptr()) as *const u8), synx_debug_str((8 as i32)), ((b"synx_register_hw_fence\0".as_ptr()) as *const u8), (1894 as i32), (*(client)).id, (*((*(params)).new_h_synx)), h_synx, signal_status) };
            }
        }
    } // label: bail
    return rc;
    0 as i32
}

// source line 1900
unsafe extern "C" fn synx_native_import_fence(mut client: *mut synx_client, mut params: *mut synx_import_indv_params) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut curr_h_synx: u32 = 0 as u32;
    let mut global: u32 = 0 as u32;
    let mut c_params: synx_create_params = core::mem::zeroed::<synx_create_params>();
    let mut name: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    let mut entry: *mut synx_fence_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_fence_entry);
    let mut map_entry: *mut synx_map_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_map_entry);
    let mut synx_data: *mut synx_handle_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_handle_coredata);
    let mut curr: *mut synx_handle_coredata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_handle_coredata);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut ____ptr: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    let mut ____ptr__1: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                rc = (0 as i32);
                c_params = { let mut __init: synx_create_params = core::mem::zeroed();
__init.name = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init };
                name = { let mut __init: [u8; 64] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
                map_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_map_entry);
                synx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_handle_coredata);
                if (((((((((IS_ERR_OR_NULL(((client) as *const core::ffi::c_void))) as i32)) != 0) || ((((IS_ERR_OR_NULL(((params) as *const core::ffi::c_void))) as i32)) != 0))) || ((((IS_ERR_OR_NULL((((*(params)).fence) as *const core::ffi::c_void))) as i32)) != 0))) || ((((IS_ERR_OR_NULL((((*(params)).new_h_synx) as *const core::ffi::c_void))) as i32)) != 0)) {
                    return ((22 as i32)).wrapping_neg();
                }
                global = (((((2 as i32)) as u32)) & ((*(params)).flags));
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: retry
            1 => {
                (*((*(params)).new_h_synx)) = synx_util_get_fence_entry((((*(params)).fence) as u64), global);
                if (((*((*(params)).new_h_synx))) == ((0 as u32))) {
                    synx_util_map_import_params_to_create(params, (((&raw mut (c_params))) as *mut synx_create_params));
                    scnprintf((((&raw mut (name))) as *mut u8), (((64 as i32)) as u64), ((b"import-client-%d\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    (c_params).name = (((((&raw mut (name))) as *mut u8)) as *const u8);
                    (c_params).h_synx = (*(params)).new_h_synx;
                    (c_params).fence = (*(params)).fence;
                    rc = synx_native_create_core(client, (((&raw mut (c_params))) as *mut synx_create_params));
                    if ((rc) != ((0 as i32))) {
                        return rc;
                    }
                    curr_h_synx = (*((*(params)).new_h_synx));
                    entry = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut synx_fence_entry);
                    if IS_ERR_OR_NULL(((entry) as *const core::ffi::c_void)) {
                        rc = ((12 as i32)).wrapping_neg();
                        curr_h_synx = (*((c_params).h_synx));
                        __kforge_lbl = 3; continue '__kforge_sm;
                    }
                    '__kf_loop_1: loop {
                        '__kf_dw_1: {
                            (*(entry)).key = (((*(params)).fence) as u64);
                            if (global) != 0 {
                                (*(entry)).g_handle = (*((*(params)).new_h_synx));
                            } else {
                                (*(entry)).l_handle = (*((*(params)).new_h_synx));
                            }
                            rc = synx_util_insert_fence_entry(entry, (*(params)).new_h_synx, global);
                            if ((rc) == ((0 as i32))) {
                                {
                                    if (((synx_debug) & ((8 as i32)))) != 0 {
                                        { {
}
_printk(((b"\x016synx: %4s: %s: %d: mapped fence %pK to new handle %u\n\0".as_ptr()) as *const u8), synx_debug_str((8 as i32)), ((b"synx_native_import_fence\0".as_ptr()) as *const u8), (1956 as i32), (*(params)).fence, (*((*(params)).new_h_synx))) };
                                    }
                                }
                                break '__kf_loop_1;
                            } else {
                                if ((rc) == (((114 as i32)).wrapping_neg())) {
                                    map_entry = synx_util_get_map_entry((*((*(params)).new_h_synx)));
                                    if IS_ERR_OR_NULL(((map_entry) as *const core::ffi::c_void)) {
                                        {
                                            if (((synx_debug) & ((8 as i32)))) != 0 {
                                                { {
}
_printk(((b"\x016synx: %4s: %s: %d: re-attempting handle import\n\0".as_ptr()) as *const u8), synx_debug_str((8 as i32)), ((b"synx_native_import_fence\0".as_ptr()) as *const u8), (1969 as i32)) };
                                            }
                                        }
                                        (*((*(params)).new_h_synx)) = curr_h_synx;
                                        break '__kf_dw_1;
                                    }
                                    rc = synx_util_init_handle(client, (*(map_entry)).synx_obj, (*(params)).new_h_synx, ((map_entry) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut synx_handle_coredata));
                                    {
                                        if (((synx_debug) & ((8 as i32)))) != 0 {
                                            { {
}
_printk(((b"\x016synx: %4s: %s: %d: mapped fence %pK to handle %u\n\0".as_ptr()) as *const u8), synx_debug_str((8 as i32)), ((b"synx_native_import_fence\0".as_ptr()) as *const u8), (1979 as i32), (*(params)).fence, (*((*(params)).new_h_synx))) };
                                        }
                                    }
                                    __kforge_lbl = 2; continue '__kforge_sm;
                                } else {
                                    {
                                        if (((synx_debug) & ((1 as i32)))) != 0 {
                                            { {
}
_printk(((b"\x016synx: %4s: %s: %d: importing fence %pK failed, err=%d\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_native_import_fence\0".as_ptr()) as *const u8), (1984 as i32), (*(params)).fence, rc) };
                                        }
                                    }
                                    __kforge_lbl = 2; continue '__kforge_sm;
                                }
                            }
                        }
                        if !(((1 as i32)) != 0) { break '__kf_loop_1; }
                    }
                } else {
                    spin_lock_bh((((&raw mut (*(client)).handle_map_lock)) as *mut spinlock));
                    {
                        curr = { let mut ____ptr: *mut hlist_node = (*((((((((&raw mut (*(client)).handle_map)) as *mut hlist_head)).wrapping_offset((hash_32((*((*(params)).new_h_synx)), (((8 as i32)) as u32))) as isize))) as *mut hlist_head))).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_handle_coredata) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_handle_coredata) }) };
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut synx_handle_coredata = { let mut ____ptr__1: *mut hlist_node = ((*(curr)).node).next;
(if !(____ptr__1).is_null() { { {
}
(((((((____ptr__1) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_handle_coredata) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_handle_coredata) }) }; curr = __v; __v }; }
                            if !(!(curr).is_null()) { break '__kf_loop_2; }
                            if (((((*(curr)).key) == ((*((*(params)).new_h_synx))))) && ((((*(curr)).rel_count) != ((0 as u32))))) {
                                { let __lp = ((&raw mut (*(curr)).rel_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                                kref_get((((&raw mut (*(curr)).refcount)) as *mut kref));
                                synx_data = curr;
                                break '__kf_loop_2;
                            }
                        }
                    }
                    spin_unlock_bh((((&raw mut (*(client)).handle_map_lock)) as *mut spinlock));
                    if !(synx_data).is_null() {
                        {
                            if (((synx_debug) & ((8 as i32)))) != 0 {
                                { {
}
_printk(((b"\x016synx: %4s: %s: %d: mapped fence %pK to handle %u\n\0".as_ptr()) as *const u8), synx_debug_str((8 as i32)), ((b"synx_native_import_fence\0".as_ptr()) as *const u8), (2005 as i32), (*(params)).fence, (*((*(params)).new_h_synx))) };
                            }
                        }
                        return (0 as i32);
                    }
                    if (((global) != 0) && ((!(synx_util_is_global_handle((*((*(params)).new_h_synx))))))) {
                        map_entry = synx_handle_conversion(client, (*(params)).new_h_synx, (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_map_entry));
                    } else {
                        map_entry = synx_util_get_map_entry((*((*(params)).new_h_synx)));
                    }
                    if IS_ERR_OR_NULL(((map_entry) as *const core::ffi::c_void)) {
                        {
                            if (((synx_debug) & ((8 as i32)))) != 0 {
                                { {
}
_printk(((b"\x016synx: %4s: %s: %d: re-attempting handle import\n\0".as_ptr()) as *const u8), synx_debug_str((8 as i32)), ((b"synx_native_import_fence\0".as_ptr()) as *const u8), (2019 as i32)) };
                            }
                        }
                        __kforge_lbl = 1; continue '__kforge_sm;
                    }
                    rc = synx_util_init_handle(client, (*(map_entry)).synx_obj, (*(params)).new_h_synx, ((map_entry) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut synx_handle_coredata));
                    {
                        if (((synx_debug) & ((8 as i32)))) != 0 {
                            { {
}
_printk(((b"\x016synx: %4s: %s: %d: mapped fence %pK to existing handle %u\n\0".as_ptr()) as *const u8), synx_debug_str((8 as i32)), ((b"synx_native_import_fence\0".as_ptr()) as *const u8), (2027 as i32), (*(params)).fence, (*((*(params)).new_h_synx))) };
                        }
                    }
                }
                if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((((*(params)).fence) as *mut dma_fence))).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((31 as i32)) as u64), (((((&raw mut (*((((*(params)).fence) as *mut dma_fence))).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((31 as i32)) as u64), (((((&raw mut (*((((*(params)).fence) as *mut dma_fence))).flags)) as *mut u64)) as *const u64))) as i32) })) != 0) && ((((synx_util_is_global_handle((*((*(params)).new_h_synx)))) as i32)) != 0)) {
                    rc = synx_register_hw_fence(client, params);
                    (*((*(params)).new_h_synx)) = curr_h_synx;
                    if ((rc) != ((0 as i32))) {
                        {
                            if (((synx_debug) & ((1 as i32)))) != 0 {
                                { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] failed to register synx handle %u with hw fence with err %d\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_native_import_fence\0".as_ptr()) as *const u8), (2040 as i32), (*(client)).id, (*((*(params)).new_h_synx)), rc) };
                            }
                        }
                        __kforge_lbl = 3; continue '__kforge_sm;
                    }
                }
                return rc;
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: release
            2 => {
                kfree(((entry) as *const core::ffi::c_void));
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: fail
            3 => {
                synx_native_release_core(client, curr_h_synx);
                return rc;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 2054
unsafe extern "C" fn synx_native_import_indv(mut client: *mut synx_client, mut params: *mut synx_import_indv_params) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut fence: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut flags: u32 = 0 as u32;
    let mut hw_fence: u32 = 0 as u32;
    '__lbl_bail: {
        rc = ((22 as i32)).wrapping_neg();
        fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        hw_fence = (0 as u32);
        if (((((((IS_ERR_OR_NULL(((params) as *const core::ffi::c_void))) as i32)) != 0) || ((((IS_ERR_OR_NULL((((*(params)).new_h_synx) as *const core::ffi::c_void))) as i32)) != 0))) || ((((IS_ERR_OR_NULL((((*(params)).fence) as *const core::ffi::c_void))) as i32)) != 0)) {
            {
                if (((synx_debug) & ((1 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: invalid import arguments\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_native_import_indv\0".as_ptr()) as *const u8), (2065 as i32)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        flags = (*(params)).flags;
        fence = (*(params)).fence;
        hw_fence = (*((((*(params)).fence) as *mut u32)));
        if ((((((*(params)).flags) & ((((4 as i32)) as u32)))) != 0) && ((((((hw_fence) as u64)) & ((2147483648 as u64)))) != 0)) {
            if IS_ERR_OR_NULL(((match ((hwfence_shared_ops).get_fence) { Some(__f) => __f as usize, None => 0usize }) as *const core::ffi::c_void)) {
                {
                    if (((synx_debug) & ((1 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016synx: %4s: %s: %d: Hw fence not initialized\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_native_import_indv\0".as_ptr()) as *const u8), (2076 as i32)) };
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            (*(params)).fence = (((hwfence_shared_ops).get_fence).unwrap_unchecked())(hw_fence);
            if IS_ERR_OR_NULL((((*(params)).fence) as *const core::ffi::c_void)) {
                {
                    if (((synx_debug) & ((1 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016synx: %4s: %s: %d: Invalid hw fence %pK, %u passed\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_native_import_indv\0".as_ptr()) as *const u8), (2083 as i32), (*(params)).fence, hw_fence) };
                    }
                }
                (*(params)).fence = fence;
                return ((22 as i32)).wrapping_neg();
            }
            (*(params)).flags = (((10 as i32)) as u32);
        }
        if core::hint::likely(((((*(params)).flags) & ((((8 as i32)) as u32)))) != 0) {
            if dma_fence_is_array((((*(params)).fence) as *mut dma_fence)) {
                {
                    if (((synx_debug) & ((1 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016synx: %4s: %s: %d: Cannot import dma fence array %pK\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_native_import_indv\0".as_ptr()) as *const u8), (2094 as i32), (*(params)).fence) };
                    }
                }
                rc = ((95 as i32)).wrapping_neg();
                break '__lbl_bail;
            }
            rc = synx_native_import_fence(client, params);
        } else {
            if ((((*(params)).flags) & ((((4 as i32)) as u32)))) != 0 {
                rc = synx_native_import_handle(client, params);
            }
        }
    } // label: bail
    if (((((flags) & ((((4 as i32)) as u32)))) != 0) && ((((((hw_fence) as u64)) & ((2147483648 as u64)))) != 0)) {
        dma_fence_put((((*(params)).fence) as *mut dma_fence));
        (*(params)).fence = fence;
        (*(params)).flags = flags;
    }
    {
        if (((synx_debug) & ((8 as i32)))) != 0 {
            { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] import of fence %pK %s, handle %u\n\0".as_ptr()) as *const u8), synx_debug_str((8 as i32)), ((b"synx_native_import_indv\0".as_ptr()) as *const u8), (2115 as i32), (*(client)).id, (*(params)).fence, (if (rc) != 0 { ((b"failed\0".as_ptr()) as *mut u8) } else { ((b"successful\0".as_ptr()) as *mut u8) }), (if (rc) != 0 { (0 as u32) } else { (*((*(params)).new_h_synx)) })) };
        }
    }
    return rc;
    0 as i32
}

// source line 2120
unsafe extern "C" fn synx_native_import_arr(mut client: *mut synx_client, mut params: *mut synx_import_arr_params) -> i32 {
    let mut i: u32 = 0 as u32;
    let mut rc: i32 = (0 as i32);
    if (((((IS_ERR_OR_NULL(((params) as *const core::ffi::c_void))) as i32)) != 0) || ((((*(params)).num_fences) == ((0 as u32))))) {
        {
            if (((synx_debug) & ((1 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: invalid import arr arguments\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_native_import_arr\0".as_ptr()) as *const u8), (2127 as i32)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(params)).num_fences))) { break '__kf_loop_1; }
            rc = synx_native_import_indv(client, (((((*(params)).list).wrapping_offset((i) as isize))) as *mut synx_import_indv_params));
            if ((rc) != ((0 as i32))) {
                {
                    if (((synx_debug) & ((1 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016synx: %4s: %s: %d: importing fence[%u] %pK failed=%d\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_native_import_arr\0".as_ptr()) as *const u8), (2136 as i32), i, ((*((*(params)).list).wrapping_offset((i) as isize))).fence, rc) };
                    }
                }
                break '__kf_loop_1;
            }
        }
    }
    if ((rc) != ((0 as i32))) {
        '__kf_loop_2: while ({ let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }) != 0 {
            if ((synx_native_release_core(client, (*(((*((*(params)).list).wrapping_offset((i) as isize))).new_h_synx)))) != ((0 as i32))) {
                if (((synx_debug) & ((1 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: error cleaning up imported handle[%u] %u\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_native_import_arr\0".as_ptr()) as *const u8), (2148 as i32), i, (*(((*((*(params)).list).wrapping_offset((i) as isize))).new_h_synx))) };
                }
            }
        }
    }
    return rc;
}

// source line 2154
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_internal_import(mut session: *mut synx_session, mut params: *mut synx_import_params) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut client: *mut synx_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_client);
    if IS_ERR_OR_NULL(((params) as *const core::ffi::c_void)) {
        {
            if (((synx_debug) & ((1 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: invalid import arguments\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_internal_import\0".as_ptr()) as *const u8), (2161 as i32)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    client = synx_get_client(session);
    if IS_ERR_OR_NULL(((client) as *const core::ffi::c_void)) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(params)).r#type) == ((((2 as i32)) as u32))) {
        rc = synx_native_import_arr(client, (((&raw mut (*(params)).arr)) as *mut synx_import_arr_params));
    } else {
        rc = synx_native_import_indv(client, ((synx_import_params::__fld_ptr_indv(((params) as *mut synx_import_params))) as *mut synx_import_indv_params));
    }
    synx_put_client(client);
    return rc;
}

// source line 2179
unsafe extern "C" fn synx_handle_initialize(mut k_ioctl: *mut synx_private_ioctl_arg, mut session: *mut *mut synx_session) -> i32 {
    let mut init_info: synx_initialize_v2 = core::mem::zeroed::<synx_initialize_v2>();
    let mut params: synx_initialization_params = { let mut __init: synx_initialization_params = core::mem::zeroed();
__init.name = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init };
    if (((((*(k_ioctl)).size) as u64)) != ((76u64))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!(IS_ERR_OR_NULL((((*(session))) as *const core::ffi::c_void)))) {
        {
            if (((synx_debug) & ((1 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: Session is already initialized %pK \n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_handle_initialize\0".as_ptr()) as *const u8), (2189 as i32), (*(session))) };
            }
        }
        return ((114 as i32)).wrapping_neg();
    }
    if (copy_from_user((((((&raw mut (init_info))) as *mut synx_initialize_v2)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(k_ioctl)).ioctl_ptr) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (((*(k_ioctl)).size) as u64))) != 0 {
        return ((14 as i32)).wrapping_neg();
    }
    (params).id = (init_info).id;
    (params).flags = (init_info).flags;
    (params).name = (((((&raw mut (init_info).name)) as *mut u8)) as *const u8);
    (*(session)) = synx_initialize((((&raw mut (params))) as *mut synx_initialization_params));
    if IS_ERR_OR_NULL((((*(session))) as *const core::ffi::c_void)) {
        {
            if (((synx_debug) & ((1 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: Failed to initialize session, err: %ld \n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_handle_initialize\0".as_ptr()) as *const u8), (2204 as i32), __kforge_ptr_err((((*(session))) as *const core::ffi::c_void))) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 2212
unsafe extern "C" fn synx_handle_create(mut k_ioctl: *mut synx_private_ioctl_arg, mut session: *mut synx_session) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut csl_fence: i32 = 0 as i32;
    let mut create_info: synx_create_v2 = core::mem::zeroed::<synx_create_v2>();
    let mut params: synx_create_params = { let mut __init: synx_create_params = core::mem::zeroed();
__init.name = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init };
    if (((((*(k_ioctl)).size) as u64)) != ((88u64))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (copy_from_user((((((&raw mut (create_info))) as *mut synx_create_v2)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(k_ioctl)).ioctl_ptr) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (((*(k_ioctl)).size) as u64))) != 0 {
        return ((14 as i32)).wrapping_neg();
    }
    (params).h_synx = (((&raw mut (create_info).synx_obj)) as *mut u32);
    (params).name = (((((&raw mut (create_info).name)) as *mut u8)) as *const u8);
    (params).flags = (create_info).flags;
    if ((((create_info).flags) & ((((8 as i32)) as u32)))) != 0 {
        csl_fence = (*((((&raw mut ((create_info).desc).id)) as *mut i32)).wrapping_offset(((0 as i32)) as isize));
        (params).fence = (((((&raw mut (csl_fence))) as *mut i32)) as *mut core::ffi::c_void);
    }
    result = synx_create(session, (((&raw mut (params))) as *mut synx_create_params));
    if (!((result) != 0)) {
        if (copy_to_user({ (1 as i32);
(((*(k_ioctl)).ioctl_ptr) as *mut core::ffi::c_void) }, (((((&raw mut (create_info))) as *mut synx_create_v2)) as *const core::ffi::c_void), (((*(k_ioctl)).size) as u64))) != 0 {
            return ((14 as i32)).wrapping_neg();
        }
    }
    return result;
}

// source line 2246
unsafe extern "C" fn synx_handle_getstatus(mut k_ioctl: *mut synx_private_ioctl_arg, mut session: *mut synx_session) -> i32 {
    let mut signal_info: synx_signal_v2 = core::mem::zeroed::<synx_signal_v2>();
    if (((((*(k_ioctl)).size) as u64)) != ((16u64))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (copy_from_user((((((&raw mut (signal_info))) as *mut synx_signal_v2)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(k_ioctl)).ioctl_ptr) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (((*(k_ioctl)).size) as u64))) != 0 {
        return ((14 as i32)).wrapping_neg();
    }
    (signal_info).synx_state = ((synx_get_status(session, (signal_info).synx_obj)) as u32);
    if (copy_to_user({ (1 as i32);
(((*(k_ioctl)).ioctl_ptr) as *mut core::ffi::c_void) }, (((((&raw mut (signal_info))) as *mut synx_signal_v2)) as *const core::ffi::c_void), (((*(k_ioctl)).size) as u64))) != 0 {
        return ((14 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 2270
unsafe extern "C" fn synx_handle_import(mut k_ioctl: *mut synx_private_ioctl_arg, mut session: *mut synx_session) -> i32 {
    let mut import_info: synx_import_info = core::mem::zeroed::<synx_import_info>();
    let mut params: synx_import_params = { let mut __init: synx_import_params = core::mem::zeroed();
__init.r#type = (0 as u32);
__init };
    let mut result: i32 = (0 as i32);
    if (((((*(k_ioctl)).size) as u64)) != ((32u64))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (copy_from_user((((((&raw mut (import_info))) as *mut synx_import_info)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(k_ioctl)).ioctl_ptr) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (((*(k_ioctl)).size) as u64))) != 0 {
        return ((14 as i32)).wrapping_neg();
    }
    if ((((import_info).flags) & ((((8 as i32)) as u32)))) != 0 {
        core::ptr::write_unaligned(((&raw mut (*((synx_import_params::__fld_ptr_indv((((&raw mut (params))) as *mut synx_import_params))) as *mut synx_import_indv_params)).fence)) as *mut *mut core::ffi::c_void, ((sync_file_get_fence((*((((&raw mut ((import_info).desc).id)) as *mut i32)).wrapping_offset(((0 as i32)) as isize)))) as *mut core::ffi::c_void));
    } else {
        if ((((import_info).flags) & ((((4 as i32)) as u32)))) != 0 {
            core::ptr::write_unaligned(((&raw mut (*((synx_import_params::__fld_ptr_indv((((&raw mut (params))) as *mut synx_import_params))) as *mut synx_import_indv_params)).fence)) as *mut *mut core::ffi::c_void, (((((&raw mut (import_info).synx_obj)) as *mut u32)) as *mut core::ffi::c_void));
        }
    }
    (params).r#type = (((1 as i32)) as u32);
    core::ptr::write_unaligned(((&raw mut (*((synx_import_params::__fld_ptr_indv((((&raw mut (params))) as *mut synx_import_params))) as *mut synx_import_indv_params)).flags)) as *mut u32, (import_info).flags);
    core::ptr::write_unaligned(((&raw mut (*((synx_import_params::__fld_ptr_indv((((&raw mut (params))) as *mut synx_import_params))) as *mut synx_import_indv_params)).new_h_synx)) as *mut *mut u32, (((&raw mut (import_info).new_synx_obj)) as *mut u32));
    if (synx_import(session, (((&raw mut (params))) as *mut synx_import_params))) != 0 {
        result = ((22 as i32)).wrapping_neg();
    }
    if ((((import_info).flags) & ((((8 as i32)) as u32)))) != 0 {
        dma_fence_put(((core::ptr::read_unaligned(((&raw mut (*((synx_import_params::__fld_ptr_indv((((&raw mut (params))) as *mut synx_import_params))) as *mut synx_import_indv_params)).fence)) as *const *mut core::ffi::c_void)) as *mut dma_fence));
    }
    if ((result) != ((0 as i32))) {
        return result;
    }
    if (copy_to_user({ (1 as i32);
(((*(k_ioctl)).ioctl_ptr) as *mut core::ffi::c_void) }, (((((&raw mut (import_info))) as *mut synx_import_info)) as *const core::ffi::c_void), (((*(k_ioctl)).size) as u64))) != 0 {
        return ((14 as i32)).wrapping_neg();
    }
    return result;
}

// source line 2313
unsafe extern "C" fn synx_handle_import_arr(mut k_ioctl: *mut synx_private_ioctl_arg, mut session: *mut synx_session) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut idx: u32 = 0 as u32;
    let mut arr_info: synx_import_arr_info = core::mem::zeroed::<synx_import_arr_info>();
    let mut arr: *mut synx_import_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_import_info);
    let mut params: synx_import_params = core::mem::zeroed::<synx_import_params>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_fail: {
        rc = ((22 as i32)).wrapping_neg();
        idx = (0 as u32);
        params = { let mut __init: synx_import_params = core::mem::zeroed();
__init.r#type = (0 as u32);
__init };
        if (((((*(k_ioctl)).size) as u64)) != ((16u64))) {
            return ((22 as i32)).wrapping_neg();
        }
        if (copy_from_user((((((&raw mut (arr_info))) as *mut synx_import_arr_info)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(k_ioctl)).ioctl_ptr) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (((*(k_ioctl)).size) as u64))) != 0 {
            return ((14 as i32)).wrapping_neg();
        }
        if (((((arr_info).num_objs) == ((0 as u32)))) || ((((arr_info).num_objs) >= ((((4096 as i32)) as u32))))) {
            {
                if (((synx_debug) & ((1 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: invalid num_objs %u\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_handle_import_arr\0".as_ptr()) as *const u8), (2332 as i32), (arr_info).num_objs) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        arr = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof((((arr_info).num_objs) as u64), (32u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof((((arr_info).num_objs) as u64), (32u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut synx_import_info);
        if IS_ERR_OR_NULL(((arr) as *const core::ffi::c_void)) {
            return ((12 as i32)).wrapping_neg();
        }
        if (copy_from_user(((arr) as *mut core::ffi::c_void), (({ (1 as i32);
(((arr_info).list) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (((32u64)).wrapping_mul((((arr_info).num_objs) as u64))))) != 0 {
            rc = ((14 as i32)).wrapping_neg();
            break '__lbl_fail;
        }
        '__kf_loop_1: while ((idx) < ((arr_info).num_objs)) {
            (params).r#type = (((1 as i32)) as u32);
            core::ptr::write_unaligned(((&raw mut (*((synx_import_params::__fld_ptr_indv((((&raw mut (params))) as *mut synx_import_params))) as *mut synx_import_indv_params)).new_h_synx)) as *mut *mut u32, (((&raw mut ((*(arr).wrapping_offset((idx) as isize))).new_synx_obj)) as *mut u32));
            core::ptr::write_unaligned(((&raw mut (*((synx_import_params::__fld_ptr_indv((((&raw mut (params))) as *mut synx_import_params))) as *mut synx_import_indv_params)).flags)) as *mut u32, ((*(arr).wrapping_offset((idx) as isize))).flags);
            core::ptr::write_unaligned(((&raw mut (*((synx_import_params::__fld_ptr_indv((((&raw mut (params))) as *mut synx_import_params))) as *mut synx_import_indv_params)).fence)) as *mut *mut core::ffi::c_void, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            if (((((*(arr).wrapping_offset((idx) as isize))).flags) & ((((8 as i32)) as u32)))) != 0 {
                core::ptr::write_unaligned(((&raw mut (*((synx_import_params::__fld_ptr_indv((((&raw mut (params))) as *mut synx_import_params))) as *mut synx_import_indv_params)).fence)) as *mut *mut core::ffi::c_void, ((sync_file_get_fence((*((((&raw mut (((*(arr).wrapping_offset((idx) as isize))).desc).id)) as *mut i32)).wrapping_offset(((0 as i32)) as isize)))) as *mut core::ffi::c_void));
            } else {
                if (((((*(arr).wrapping_offset((idx) as isize))).flags) & ((((4 as i32)) as u32)))) != 0 {
                    core::ptr::write_unaligned(((&raw mut (*((synx_import_params::__fld_ptr_indv((((&raw mut (params))) as *mut synx_import_params))) as *mut synx_import_indv_params)).fence)) as *mut *mut core::ffi::c_void, (((((&raw mut ((*(arr).wrapping_offset((idx) as isize))).synx_obj)) as *mut u32)) as *mut core::ffi::c_void));
                }
            }
            rc = synx_import(session, (((&raw mut (params))) as *mut synx_import_params));
            if (((((*(arr).wrapping_offset((idx) as isize))).flags) & ((((8 as i32)) as u32)))) != 0 {
                dma_fence_put(((core::ptr::read_unaligned(((&raw mut (*((synx_import_params::__fld_ptr_indv((((&raw mut (params))) as *mut synx_import_params))) as *mut synx_import_indv_params)).fence)) as *const *mut core::ffi::c_void)) as *mut dma_fence));
            }
            if ((rc) != ((0 as i32))) {
                break '__kf_loop_1;
            }
            { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
        }
        if ((rc) != ((0 as i32))) {
            '__kf_loop_2: while ((idx) > ((0 as u32))) {
                synx_release(session, ((*(arr).wrapping_offset(({ let __old = idx; let __nv = (__old).wrapping_sub(1); idx = __nv; __nv }) as isize))).new_synx_obj);
            }
        } else {
            if (copy_to_user({ (1 as i32);
(((arr_info).list) as *mut core::ffi::c_void) }, ((arr) as *const core::ffi::c_void), (((32u64)).wrapping_mul((((arr_info).num_objs) as u64))))) != 0 {
                rc = ((14 as i32)).wrapping_neg();
                '__kf_loop_3: while ((idx) > ((0 as u32))) {
                    synx_release(session, ((*(arr).wrapping_offset(({ let __old = idx; let __nv = (__old).wrapping_sub(1); idx = __nv; __nv }) as isize))).new_synx_obj);
                }
                break '__lbl_fail;
            }
        }
    } // label: fail
    kfree(((arr) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 2393
unsafe extern "C" fn synx_handle_export(mut k_ioctl: *mut synx_private_ioctl_arg, mut session: *mut synx_session) -> i32 {
    return ((22 as i32)).wrapping_neg();
}

// source line 2399
unsafe extern "C" fn synx_handle_signal(mut k_ioctl: *mut synx_private_ioctl_arg, mut session: *mut synx_session) -> i32 {
    let mut signal_info: synx_signal_v2 = core::mem::zeroed::<synx_signal_v2>();
    if (((((*(k_ioctl)).size) as u64)) != ((16u64))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (copy_from_user((((((&raw mut (signal_info))) as *mut synx_signal_v2)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(k_ioctl)).ioctl_ptr) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (((*(k_ioctl)).size) as u64))) != 0 {
        return ((14 as i32)).wrapping_neg();
    }
    return synx_signal(session, (signal_info).synx_obj, (signal_info).synx_state);
}

// source line 2416
unsafe extern "C" fn synx_handle_merge(mut k_ioctl: *mut synx_private_ioctl_arg, mut session: *mut synx_session) -> i32 {
    let mut h_synxs: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut result: i32 = 0 as i32;
    let mut merge_info: synx_merge_v2 = core::mem::zeroed::<synx_merge_v2>();
    let mut params: synx_merge_params = { let mut __init: synx_merge_params = core::mem::zeroed();
__init.h_synxs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init };
    if (((((*(k_ioctl)).size) as u64)) != ((24u64))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (copy_from_user((((((&raw mut (merge_info))) as *mut synx_merge_v2)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(k_ioctl)).ioctl_ptr) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (((*(k_ioctl)).size) as u64))) != 0 {
        return ((14 as i32)).wrapping_neg();
    }
    if (((merge_info).num_objs) >= ((((4096 as i32)) as u32))) {
        return ((22 as i32)).wrapping_neg();
    }
    h_synxs = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof((((merge_info).num_objs) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof((((merge_info).num_objs) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u32);
    if IS_ERR_OR_NULL(((h_synxs) as *const core::ffi::c_void)) {
        return ((12 as i32)).wrapping_neg();
    }
    if (copy_from_user(((h_synxs) as *mut core::ffi::c_void), (({ (1 as i32);
(((merge_info).synx_objs) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (((4u64)).wrapping_mul((((merge_info).num_objs) as u64))))) != 0 {
        kfree(((h_synxs) as *const core::ffi::c_void));
        return ((14 as i32)).wrapping_neg();
    }
    (params).num_objs = (merge_info).num_objs;
    (params).h_synxs = h_synxs;
    (params).flags = (merge_info).flags;
    (params).h_merged_obj = (((&raw mut (merge_info).merged)) as *mut u32);
    result = synx_merge(session, (((&raw mut (params))) as *mut synx_merge_params));
    if (!((result) != 0)) {
        if (copy_to_user({ (1 as i32);
(((*(k_ioctl)).ioctl_ptr) as *mut core::ffi::c_void) }, (((((&raw mut (merge_info))) as *mut synx_merge_v2)) as *const core::ffi::c_void), (((*(k_ioctl)).size) as u64))) != 0 {
            kfree(((h_synxs) as *const core::ffi::c_void));
            return ((14 as i32)).wrapping_neg();
        }
    }
    kfree(((h_synxs) as *const core::ffi::c_void));
    return result;
}

// source line 2465
unsafe extern "C" fn synx_handle_wait(mut k_ioctl: *mut synx_private_ioctl_arg, mut session: *mut synx_session) -> i32 {
    let mut wait_info: synx_wait_v2 = core::mem::zeroed::<synx_wait_v2>();
    if (((((*(k_ioctl)).size) as u64)) != ((16u64))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (copy_from_user((((((&raw mut (wait_info))) as *mut synx_wait_v2)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(k_ioctl)).ioctl_ptr) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (((*(k_ioctl)).size) as u64))) != 0 {
        return ((14 as i32)).wrapping_neg();
    }
    (*(k_ioctl)).result = ((synx_wait(session, (wait_info).synx_obj, (wait_info).timeout_ms)) as u32);
    return (0 as i32);
}

// source line 2484
unsafe extern "C" fn synx_handle_async_wait(mut k_ioctl: *mut synx_private_ioctl_arg, mut session: *mut synx_session) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut user_data: synx_userpayload_info_v2 = core::mem::zeroed::<synx_userpayload_info_v2>();
    let mut params: synx_callback_params = { let mut __init: synx_callback_params = core::mem::zeroed();
__init.h_synx = (0 as u32);
__init };
    if (((((*(k_ioctl)).size) as u64)) != ((40u64))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (copy_from_user((((((&raw mut (user_data))) as *mut synx_userpayload_info_v2)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(k_ioctl)).ioctl_ptr) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (((*(k_ioctl)).size) as u64))) != 0 {
        return ((14 as i32)).wrapping_neg();
    }
    (params).h_synx = (user_data).synx_obj;
    (params).cb_func = Some(synx_util_default_user_callback);
    (params).userdata = (((*((((&raw mut (user_data).payload)) as *mut u64)).wrapping_offset(((0 as i32)) as isize))) as *mut core::ffi::c_void);
    (params).timeout_ms = (*((((&raw mut (user_data).payload)) as *mut u64)).wrapping_offset(((2 as i32)) as isize));
    rc = synx_async_wait(session, (((&raw mut (params))) as *mut synx_callback_params));
    if (rc) != 0 {
        if (((synx_debug) & ((1 as i32)))) != 0 {
            { {
}
_printk(((b"\x016synx: %4s: %s: %d: user cb registration failed for handle %d\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_handle_async_wait\0".as_ptr()) as *const u8), (2509 as i32), (user_data).synx_obj) };
        }
    }
    return rc;
}

// source line 2514
unsafe extern "C" fn synx_handle_cancel_async_wait(mut k_ioctl: *mut synx_private_ioctl_arg, mut session: *mut synx_session) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut user_data: synx_userpayload_info_v2 = core::mem::zeroed::<synx_userpayload_info_v2>();
    let mut params: synx_callback_params = { let mut __init: synx_callback_params = core::mem::zeroed();
__init.h_synx = (0 as u32);
__init };
    if (((((*(k_ioctl)).size) as u64)) != ((40u64))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (copy_from_user((((((&raw mut (user_data))) as *mut synx_userpayload_info_v2)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(k_ioctl)).ioctl_ptr) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (((*(k_ioctl)).size) as u64))) != 0 {
        return ((14 as i32)).wrapping_neg();
    }
    (params).h_synx = (user_data).synx_obj;
    (params).cb_func = Some(synx_util_default_user_callback);
    (params).userdata = (((*((((&raw mut (user_data).payload)) as *mut u64)).wrapping_offset(((0 as i32)) as isize))) as *mut core::ffi::c_void);
    rc = synx_cancel_async_wait(session, (((&raw mut (params))) as *mut synx_callback_params));
    if (rc) != 0 {
        if (((synx_debug) & ((1 as i32)))) != 0 {
            { {
}
_printk(((b"\x016synx: %4s: %s: %d: user cb deregistration failed for handle %d\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_handle_cancel_async_wait\0".as_ptr()) as *const u8), (2538 as i32), (user_data).synx_obj) };
        }
    }
    return rc;
}

// source line 2543
unsafe extern "C" fn synx_handle_bind(mut k_ioctl: *mut synx_private_ioctl_arg, mut session: *mut synx_session) -> i32 {
    let mut synx_bind_info: synx_bind_v2 = core::mem::zeroed::<synx_bind_v2>();
    if (((((*(k_ioctl)).size) as u64)) != ((24u64))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (copy_from_user((((((&raw mut (synx_bind_info))) as *mut synx_bind_v2)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(k_ioctl)).ioctl_ptr) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (((*(k_ioctl)).size) as u64))) != 0 {
        return ((14 as i32)).wrapping_neg();
    }
    (*(k_ioctl)).result = ((synx_bind(session, (synx_bind_info).synx_obj, (synx_bind_info).ext_sync_desc)) as u32);
    return (((*(k_ioctl)).result) as i32);
}

// source line 2563
unsafe extern "C" fn synx_handle_release(mut k_ioctl: *mut synx_private_ioctl_arg, mut session: *mut synx_session) -> i32 {
    let mut release_info: synx_info = core::mem::zeroed::<synx_info>();
    if (((((*(k_ioctl)).size) as u64)) != ((68u64))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (copy_from_user((((((&raw mut (release_info))) as *mut synx_info)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(k_ioctl)).ioctl_ptr) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (((*(k_ioctl)).size) as u64))) != 0 {
        return ((14 as i32)).wrapping_neg();
    }
    return synx_release(session, (((release_info).synx_obj) as u32));
}

// source line 2579
unsafe extern "C" fn synx_handle_get_fence(mut k_ioctl: *mut synx_private_ioctl_arg, mut session: *mut synx_session) -> i32 {
    let mut fence_fd: synx_fence_fd = core::mem::zeroed::<synx_fence_fd>();
    let mut fence: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    if (((((*(k_ioctl)).size) as u64)) != ((8u64))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (copy_from_user((((((&raw mut (fence_fd))) as *mut synx_fence_fd)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(k_ioctl)).ioctl_ptr) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (((*(k_ioctl)).size) as u64))) != 0 {
        return ((14 as i32)).wrapping_neg();
    }
    fence = ((synx_get_fence(session, (fence_fd).synx_obj)) as *mut dma_fence);
    if IS_ERR_OR_NULL(((fence) as *const core::ffi::c_void)) {
        return ((22 as i32)).wrapping_neg();
    }
    (fence_fd).fd = synx_create_sync_fd(fence);
    dma_fence_put(fence);
    if (copy_to_user({ (1 as i32);
(((*(k_ioctl)).ioctl_ptr) as *mut core::ffi::c_void) }, (((((&raw mut (fence_fd))) as *mut synx_fence_fd)) as *const core::ffi::c_void), (((*(k_ioctl)).size) as u64))) != 0 {
        return ((14 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 2612
unsafe extern "C" fn synx_handle_recover(mut k_ioctl: *mut synx_private_ioctl_arg, mut session: *mut synx_session) -> i32 {
    let mut recover_info: synx_recover_info = core::mem::zeroed::<synx_recover_info>();
    if (((((*(k_ioctl)).size) as u64)) != ((8u64))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (copy_from_user((((((&raw mut (recover_info))) as *mut synx_recover_info)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(k_ioctl)).ioctl_ptr) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (((*(k_ioctl)).size) as u64))) != 0 {
        return ((14 as i32)).wrapping_neg();
    }
    (*(k_ioctl)).result = ((synx_recover((*(session)).r#type)) as u32);
    return (((*(k_ioctl)).result) as i32);
}

// source line 2630
unsafe extern "C" fn synx_ioctl(mut filep: *mut file, mut cmd: u32, mut arg: u64) -> i64 {
    let mut rc: i32 = (0 as i32);
    let mut k_ioctl: synx_private_ioctl_arg = core::mem::zeroed::<synx_private_ioctl_arg>();
    let mut session: *mut synx_session = (((*(filep)).private_data) as *mut synx_session);
    if ((((cmd) as u64)) != ((3222827906 as u64))) {
        {
            if (((synx_debug) & ((1 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: invalid ioctl cmd\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_ioctl\0".as_ptr()) as *const u8), (2639 as i32)) };
            }
        }
        return ((((515 as i32)).wrapping_neg()) as i64);
    }
    if (copy_from_user((((((&raw mut (k_ioctl))) as *mut synx_private_ioctl_arg)) as *mut core::ffi::c_void), ((((arg) as *mut synx_private_ioctl_arg)) as *const core::ffi::c_void), (24u64))) != 0 {
        {
            if (((synx_debug) & ((1 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: invalid ioctl args\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_ioctl\0".as_ptr()) as *const u8), (2646 as i32)) };
            }
        }
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    if (!(((k_ioctl).ioctl_ptr) != 0)) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (((((IS_ERR_OR_NULL(((session) as *const core::ffi::c_void))) as i32)) != 0) && ((((k_ioctl).id) != ((((14 as i32)) as u32))))) {
        {
            if (((synx_debug) & ((1 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: session is not initialized \n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_ioctl\0".as_ptr()) as *const u8), (2654 as i32)) };
            }
        }
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    {
        if (((synx_debug) & ((16 as i32)))) != 0 {
            { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] Enter cmd %u from pid %d\n\0".as_ptr()) as *const u8), synx_debug_str((16 as i32)), ((b"synx_ioctl\0".as_ptr()) as *const u8), (2660 as i32), (if (!(IS_ERR_OR_NULL(((session) as *const core::ffi::c_void)))) { (*(((session) as *mut synx_client))).id } else { ((((1 as i32)).wrapping_neg()) as u64) }), (k_ioctl).id, (*(get_current())).pid) };
        }
    }
    match (((k_ioctl).id) as i128) {
        14 => '__kf_sw_1: {
            rc = synx_handle_initialize((((&raw mut (k_ioctl))) as *mut synx_private_ioctl_arg), (((&raw mut (session))) as *mut *mut synx_session));
            (*(filep)).private_data = ((session) as *mut core::ffi::c_void);
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            rc = synx_handle_create((((&raw mut (k_ioctl))) as *mut synx_private_ioctl_arg), session);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            rc = synx_handle_release((((&raw mut (k_ioctl))) as *mut synx_private_ioctl_arg), session);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            rc = synx_handle_async_wait((((&raw mut (k_ioctl))) as *mut synx_private_ioctl_arg), session);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            rc = synx_handle_cancel_async_wait((((&raw mut (k_ioctl))) as *mut synx_private_ioctl_arg), session);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            rc = synx_handle_signal((((&raw mut (k_ioctl))) as *mut synx_private_ioctl_arg), session);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            rc = synx_handle_merge((((&raw mut (k_ioctl))) as *mut synx_private_ioctl_arg), session);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            rc = synx_handle_wait((((&raw mut (k_ioctl))) as *mut synx_private_ioctl_arg), session);
            if (copy_to_user(((arg) as *mut core::ffi::c_void), (((((&raw mut (k_ioctl))) as *mut synx_private_ioctl_arg)) as *const core::ffi::c_void), (24u64))) != 0 {
                {
                    if (((synx_debug) & ((1 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016synx: %4s: %s: %d: invalid ioctl args\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_ioctl\0".as_ptr()) as *const u8), (2692 as i32)) };
                    }
                }
                rc = ((14 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            rc = synx_handle_bind((((&raw mut (k_ioctl))) as *mut synx_private_ioctl_arg), session);
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            rc = synx_handle_getstatus((((&raw mut (k_ioctl))) as *mut synx_private_ioctl_arg), session);
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            rc = synx_handle_import((((&raw mut (k_ioctl))) as *mut synx_private_ioctl_arg), session);
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            rc = synx_handle_import_arr((((&raw mut (k_ioctl))) as *mut synx_private_ioctl_arg), session);
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            rc = synx_handle_export((((&raw mut (k_ioctl))) as *mut synx_private_ioctl_arg), session);
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            rc = synx_handle_get_fence((((&raw mut (k_ioctl))) as *mut synx_private_ioctl_arg), session);
            break '__kf_sw_1;
        },
        15 => '__kf_sw_1: {
            rc = synx_handle_recover((((&raw mut (k_ioctl))) as *mut synx_private_ioctl_arg), session);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            rc = ((22 as i32)).wrapping_neg();
        },
    }
    {
        if (((synx_debug) & ((16 as i32)))) != 0 {
            { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] exit with status %d\n\0".as_ptr()) as *const u8), synx_debug_str((16 as i32)), ((b"synx_ioctl\0".as_ptr()) as *const u8), (2725 as i32), (if (!(IS_ERR_OR_NULL(((session) as *const core::ffi::c_void)))) { (*(((session) as *mut synx_client))).id } else { ((((1 as i32)).wrapping_neg()) as u64) }), rc) };
        }
    }
    return ((rc) as i64);
}

// source line 2730
unsafe extern "C" fn synx_read(mut filep: *mut file, mut buf: *mut u8, mut size: u64, mut f_pos: *mut i64) -> i64 {
    let mut rc: i64 = 0 as i64;
    let mut client: *mut synx_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_client);
    let mut cb: *mut synx_client_cb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_client_cb);
    let mut session: *mut synx_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_session);
    let mut data: synx_userpayload_info_v2 = core::mem::zeroed::<synx_userpayload_info_v2>();
    let mut head__: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut pos__: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    '__lbl_fail: {
        rc = (0 as i64);
        client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_client);
        session = (((*(filep)).private_data) as *mut synx_session);
        if ((size) != ((40u64))) {
            {
                if (((synx_debug) & ((1 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: invalid read size\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_read\0".as_ptr()) as *const u8), (2740 as i32)) };
                }
            }
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        client = synx_get_client(session);
        if IS_ERR_OR_NULL(((client) as *const core::ffi::c_void)) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        mutex_lock((((&raw mut (*(client)).event_q_lock)) as *mut mutex));
        cb = { let mut head__: *mut list_head = (((&raw mut (*(client)).event_q)) as *mut list_head);
let mut pos__: *mut list_head = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(head__)).next)) as *mut *mut list_head)) as *const *mut list_head)) as *const *mut list_head) };
(if ((pos__) != (head__)) { { {
}
(((((((pos__) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_client_cb) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_client_cb) }) };
        if IS_ERR_OR_NULL(((cb) as *const core::ffi::c_void)) {
            mutex_unlock((((&raw mut (*(client)).event_q_lock)) as *mut mutex));
            rc = (0 as i64);
            break '__lbl_fail;
        }
        if (((((*(cb)).idx) == ((0 as u32)))) || ((((*(cb)).idx) >= ((((4096 as i32)) as u32))))) {
            {
                if (((synx_debug) & ((1 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: invalid index\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_read\0".as_ptr()) as *const u8), (2758 as i32)) };
                }
            }
            mutex_unlock((((&raw mut (*(client)).event_q_lock)) as *mut mutex));
            rc = ((((22 as i32)).wrapping_neg()) as i64);
            break '__lbl_fail;
        }
        list_del_init((((&raw mut (*(cb)).node)) as *mut list_head));
        mutex_unlock((((&raw mut (*(client)).event_q_lock)) as *mut mutex));
        memset((((((&raw mut (data))) as *mut synx_userpayload_info_v2)) as *mut core::ffi::c_void), (0 as i32), (40u64));
        rc = ((size) as i64);
        (data).synx_obj = ((*(cb)).kernel_cb).h_synx;
        (data).reserved = ((*(cb)).kernel_cb).status;
        (*((((&raw mut (data).payload)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = ((((*(cb)).kernel_cb).data) as u64);
        if (copy_to_user(((buf) as *mut core::ffi::c_void), (((((&raw mut (data))) as *mut synx_userpayload_info_v2)) as *const core::ffi::c_void), (40u64))) != 0 {
            {
                if (((synx_debug) & ((1 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: couldn't copy user callback data\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_read\0".as_ptr()) as *const u8), (2775 as i32)) };
                }
            }
            rc = ((((14 as i32)).wrapping_neg()) as i64);
        }
        if (synx_util_clear_cb_entry(client, cb)) != 0 {
            if (((synx_debug) & ((1 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] error clearing cb for handle %u\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_read\0".as_ptr()) as *const u8), (2782 as i32), (*(client)).id, (data).synx_obj) };
            }
        }
    } // label: fail
    synx_put_client(client);
    return rc;
    0 as i64
}

// source line 2788
unsafe extern "C" fn synx_poll(mut filep: *mut file, mut poll_table: *mut poll_table_struct) -> u32 {
    let mut rc: i32 = (0 as i32);
    let mut client: *mut synx_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_client);
    let mut session: *mut synx_session = (((*(filep)).private_data) as *mut synx_session);
    client = synx_get_client(session);
    if IS_ERR_OR_NULL(((client) as *const core::ffi::c_void)) {
        {
            if (((synx_debug) & ((1 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: invalid session in poll\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_poll\0".as_ptr()) as *const u8), (2797 as i32)) };
            }
        }
        return (0 as u32);
    }
    poll_wait(filep, (((&raw mut (*(client)).event_wq)) as *mut wait_queue_head), poll_table);
    mutex_lock((((&raw mut (*(client)).event_q_lock)) as *mut mutex));
    if (!((list_empty((((((&raw mut (*(client)).event_q)) as *mut list_head)) as *const list_head))) != 0)) {
        rc = (2 as i32);
    }
    mutex_unlock((((&raw mut (*(client)).event_q_lock)) as *mut mutex));
    synx_put_client(client);
    return ((rc) as u32);
}

// source line 2811
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_internal_initialize(mut params: *mut synx_initialization_params) -> *mut synx_session {
    let mut client: *mut synx_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_client);
    if IS_ERR_OR_NULL(((params) as *const core::ffi::c_void)) {
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut synx_session);
    }
    if (((((*(params)).id) < ((0 as u32)))) || ((((*(params)).id) >= ((((13 as i32)) as u32))))) {
        return ((__kforge_err_ptr((((((95 as i32)).wrapping_neg()) as i64)) as i64)) as *mut synx_session);
    }
    client = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vzalloc_noprof((264928u64));
    {
    }
} else {
    _res = vzalloc_noprof((264928u64));
}
_res } }) as *mut synx_client);
    if IS_ERR_OR_NULL(((client) as *const core::ffi::c_void)) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut synx_session);
    }
    if !((*(params)).name).is_null() {
        sized_strscpy((((&raw mut (*(client)).name)) as *mut u8), (*(params)).name, (64 as u64));
    }
    (*(client)).active = ((1 as i32)) != 0;
    (*(client)).dma_context = dma_fence_context_alloc((((1 as i32)) as u32));
    (*(client)).id = ((atomic64_inc_return((((&raw mut (synx_counter))) as *mut atomic64_t))) as u64);
    kref_init((((&raw mut (*(client)).refcount)) as *mut kref));
    {
        spinlock_check((((&raw mut (*(client)).handle_map_lock)) as *mut spinlock));
        (*((((&raw mut (*(client)).handle_map_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(client)).event_q_lock)) as *mut mutex), ((b"&client->event_q_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    INIT_LIST_HEAD((((&raw mut (*(client)).event_q)) as *mut list_head));
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __init_waitqueue_head((((&raw mut (*(client)).event_wq)) as *mut wait_queue_head), ((b"&client->event_wq\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    set_bit((0 as i64), (((((&raw mut (*(client)).cb_bitmap)) as *mut u64)) as *mut u64));
    spin_lock_bh((((&raw mut (*((*(synx_dev)).native)).metadata_map_lock)) as *mut spinlock));
    hlist_add_head((((&raw mut (*(client)).node)) as *mut hlist_node), (((((((&raw mut (*((*(synx_dev)).native)).client_metadata_map)) as *mut hlist_head)).wrapping_offset((hash_64_generic(((client) as u64), (((8 as i32)) as u32))) as isize))) as *mut hlist_head));
    spin_unlock_bh((((&raw mut (*((*(synx_dev)).native)).metadata_map_lock)) as *mut spinlock));
    if (___ratelimit((((&raw mut (synx_ratelimit_state))) as *mut ratelimit_state), ((b"synx_internal_initialize\0".as_ptr()) as *const u8))) != 0 {
        if (((synx_debug) & ((4 as i32)))) != 0 {
            { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess :%llu] session created %s\n\0".as_ptr()) as *const u8), synx_debug_str((4 as i32)), ((b"synx_internal_initialize\0".as_ptr()) as *const u8), (2848 as i32), (*(client)).id, (*(params)).name) };
        }
    }
    return ((client) as *mut synx_session);
}

// source line 2853
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_internal_uninitialize(mut session: *mut synx_session) -> i32 {
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    let mut client: *mut synx_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_client);
    let mut curr: *mut synx_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_client);
    if IS_ERR_OR_NULL(((session) as *const core::ffi::c_void)) {
        {
            if (((synx_debug) & ((1 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: invalid session\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_internal_uninitialize\0".as_ptr()) as *const u8), (2859 as i32)) };
            }
        }
        return rc;
    }
    spin_lock_bh((((&raw mut (*((*(synx_dev)).native)).metadata_map_lock)) as *mut spinlock));
    {
        curr = { let mut ____ptr: *mut hlist_node = (*((((((((&raw mut (*((*(synx_dev)).native)).client_metadata_map)) as *mut hlist_head)).wrapping_offset((hash_64_generic(((session) as u64), (((8 as i32)) as u32))) as isize))) as *mut hlist_head))).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((264912 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_client) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_client) }) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut synx_client = { let mut ____ptr: *mut hlist_node = ((*(curr)).node).next;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((264912 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_client) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_client) }) }; curr = __v; __v }; }
            if !(!(curr).is_null()) { break '__kf_loop_1; }
            if ((curr) == (((session) as *mut synx_client))) {
                if (*(curr)).active {
                    (*(curr)).active = ((0 as i32)) != 0;
                    client = curr;
                    rc = (0 as i32);
                } else {
                    rc = ((114 as i32)).wrapping_neg();
                    {
                        if (((synx_debug) & ((1 as i32)))) != 0 {
                            { {
}
_printk(((b"\x016synx: %4s: %s: %d: [sess:%llu] already uninitialized rc:%d\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_internal_uninitialize\0".as_ptr()) as *const u8), (2873 as i32), (*(curr)).id, rc) };
                        }
                    }
                }
                break '__kf_loop_1;
            }
        }
    }
    spin_unlock_bh((((&raw mut (*((*(synx_dev)).native)).metadata_map_lock)) as *mut spinlock));
    if ((rc) == (((22 as i32)).wrapping_neg())) {
        if (((synx_debug) & ((1 as i32)))) != 0 {
            { {
}
_printk(((b"\x016synx: %4s: %s: %d: client not found, rc: %d\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_internal_uninitialize\0".as_ptr()) as *const u8), (2880 as i32), rc) };
        }
    }
    synx_put_client(client);
    return rc;
}

// source line 2887
unsafe extern "C" fn synx_open(mut inode: *mut inode, mut filep: *mut file) -> i32 {
    let mut rc: i32 = (0 as i32);
    {
        if (((synx_debug) & ((16 as i32)))) != 0 {
            { {
}
_printk(((b"\x016synx: %4s: %s: %d: Enter pid: %d\n\0".as_ptr()) as *const u8), synx_debug_str((16 as i32)), ((b"synx_open\0".as_ptr()) as *const u8), (2891 as i32), (*(get_current())).pid) };
        }
    }
    (*(filep)).private_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    return rc;
}

// source line 2897
unsafe extern "C" fn synx_close(mut inode: *mut inode, mut filep: *mut file) -> i32 {
    let mut session: *mut synx_session = (((*(filep)).private_data) as *mut synx_session);
    return synx_uninitialize(session);
}

// source line 2916
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_register_ops(mut params: *const synx_register_params) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut client_ops: *mut synx_registered_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_registered_ops);
    if (((((((((((((!(!(synx_dev).is_null()))) || ((!(!(params).is_null()))))) || ((!(!((*(params)).name).is_null()))))) || ((!(synx_util_is_valid_bind_type((*(params)).r#type)))))) || ((!((((*(params)).ops).register_callback).is_some()))))) || ((!((((*(params)).ops).deregister_callback).is_some()))))) || ((!((((*(params)).ops).signal).is_some())))) {
        {
            if (((synx_debug) & ((1 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: invalid register params\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_register_ops\0".as_ptr()) as *const u8), (2927 as i32)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(synx_dev)).vtbl_lock)) as *mut mutex));
    client_ops = (((((((&raw mut (*(synx_dev)).bind_vtbl)) as *mut synx_registered_ops)).wrapping_offset(((*(params)).r#type) as isize))) as *mut synx_registered_ops);
    if (!((*(client_ops)).valid)) {
        (*(client_ops)).valid = ((1 as i32)) != 0;
        memcpy((((((&raw mut (*(client_ops)).ops)) as *mut bind_operations)) as *mut core::ffi::c_void), (((((&raw const (*(params)).ops)) as *const bind_operations)) as *const core::ffi::c_void), (32u64));
        sized_strscpy((((&raw mut (*(client_ops)).name)) as *mut u8), (((*(params)).name) as *const u8), (64 as u64));
        (*(client_ops)).r#type = (*(params)).r#type;
        {
            if (((synx_debug) & ((4 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: registered bind ops type %u for %s\n\0".as_ptr()) as *const u8), synx_debug_str((4 as i32)), ((b"synx_register_ops\0".as_ptr()) as *const u8), (2942 as i32), (*(params)).r#type, (*(params)).name) };
            }
        }
    } else {
        {
            if (((synx_debug) & ((2 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: client already registered for type %u by %s\n\0".as_ptr()) as *const u8), synx_debug_str((2 as i32)), ((b"synx_register_ops\0".as_ptr()) as *const u8), (2946 as i32), (*(client_ops)).r#type, (((&raw mut (*(client_ops)).name)) as *mut u8)) };
            }
        }
        rc = ((114 as i32)).wrapping_neg();
    }
    mutex_unlock((((&raw mut (*(synx_dev)).vtbl_lock)) as *mut mutex));
    return rc;
}

// source line 2955
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_deregister_ops(mut params: *const synx_register_params) -> i32 {
    let mut client_ops: *mut synx_registered_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_registered_ops);
    if (((((((IS_ERR_OR_NULL(((params) as *const core::ffi::c_void))) as i32)) != 0) || (!((*(params)).name).is_null()))) || ((!(synx_util_is_valid_bind_type((*(params)).r#type))))) {
        {
            if (((synx_debug) & ((1 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: invalid params\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_deregister_ops\0".as_ptr()) as *const u8), (2962 as i32)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(synx_dev)).vtbl_lock)) as *mut mutex));
    client_ops = (((((((&raw mut (*(synx_dev)).bind_vtbl)) as *mut synx_registered_ops)).wrapping_offset(((*(params)).r#type) as isize))) as *mut synx_registered_ops);
    memset(((client_ops) as *mut core::ffi::c_void), (0 as i32), (104u64));
    {
        if (((synx_debug) & ((4 as i32)))) != 0 {
            { {
}
_printk(((b"\x016synx: %4s: %s: %d: deregistered bind ops for %s\n\0".as_ptr()) as *const u8), synx_debug_str((4 as i32)), ((b"synx_deregister_ops\0".as_ptr()) as *const u8), (2970 as i32), (*(params)).name) };
        }
    }
    mutex_unlock((((&raw mut (*(synx_dev)).vtbl_lock)) as *mut mutex));
    return (0 as i32);
}

// source line 2977
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_ipc_handler(mut cb_dispatch: *mut work_struct) {
    let mut signal_cb: *mut synx_signal_cb = { {
}
(((((((cb_dispatch) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_signal_cb) };
    let mut map_entry: *mut synx_map_entry = synx_util_get_map_entry((*(signal_cb)).handle);
    if IS_ERR_OR_NULL(((map_entry) as *const core::ffi::c_void)) {
        {
            if (((synx_debug) & ((2 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: no clients to notify for %u\n\0".as_ptr()) as *const u8), synx_debug_str((2 as i32)), ((b"synx_ipc_handler\0".as_ptr()) as *const u8), (2987 as i32), (*(signal_cb)).handle) };
            }
        }
        {
            if (((synx_debug) & ((128 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: signal cb destroyed %pK\n\0".as_ptr()) as *const u8), synx_debug_str((128 as i32)), ((b"synx_ipc_handler\0".as_ptr()) as *const u8), (2988 as i32), signal_cb) };
            }
        }
        kfree(((signal_cb) as *const core::ffi::c_void));
        return;
    }
    synx_util_get_object((*(map_entry)).synx_obj);
    (*(signal_cb)).synx_obj = (*(map_entry)).synx_obj;
    synx_util_release_map_entry(map_entry);
    synx_signal_handler((((&raw mut (*(signal_cb)).cb_dispatch)) as *mut work_struct));
}

// source line 3000
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_ipc_callback(mut client_id: u32, mut data: i64, mut r#priv: *mut core::ffi::c_void) -> i32 {
    let mut signal_cb: *mut synx_signal_cb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_signal_cb);
    let mut status: u32 = ((data) as u32);
    let mut handle: u32 = ((((data) >> (((32 as i32)) as u32))) as u32);
    signal_cb = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((88u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((88u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut synx_signal_cb);
    if IS_ERR_OR_NULL(((signal_cb) as *const core::ffi::c_void)) {
        return ((12 as i32)).wrapping_neg();
    }
    {
        if (((synx_debug) & ((8 as i32)))) != 0 {
            { {
}
_printk(((b"\x016synx: %4s: %s: %d: signal notification for %u received with status %u\n\0".as_ptr()) as *const u8), synx_debug_str((8 as i32)), ((b"synx_ipc_callback\0".as_ptr()) as *const u8), (3013 as i32), handle, status) };
        }
    }
    (*(signal_cb)).status = status;
    (*(signal_cb)).handle = handle;
    (*(signal_cb)).flag = (((4 as i32)) as u32);
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(signal_cb)).cb_dispatch)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(signal_cb)).cb_dispatch)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(signal_cb)).cb_dispatch)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(signal_cb)).cb_dispatch)) as *mut work_struct))).func = Some(synx_ipc_handler);
        }
    }
    queue_work((*(synx_dev)).wq_cb, (((&raw mut (*(signal_cb)).cb_dispatch)) as *mut work_struct));
    return (0 as i32);
}

// source line 3026
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_internal_get_dma_fence(mut h_synx: u32) -> *mut core::ffi::c_void {
    let mut i: i32 = 0 as i32;
    let mut fence: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut tmp: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    let mut curr: *mut synx_fence_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_fence_entry);
    spin_lock_bh((((&raw mut (*((*(synx_dev)).native)).fence_map_lock)) as *mut spinlock));
    {
        { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: *mut synx_fence_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_fence_entry); curr = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((curr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_fence_entry)))) && (((((i) as u64)) < ((1024 as u64)))))) { break '__kf_loop_1; }
            {
                curr = { let mut ____ptr: *mut hlist_node = (*((((((((&raw mut (*((*(synx_dev)).native)).fence_map)) as *mut hlist_head)).wrapping_offset((i) as isize))) as *mut hlist_head))).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_fence_entry) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_fence_entry) }) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut synx_fence_entry = { let mut ____ptr: *mut hlist_node = tmp;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut synx_fence_entry) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_fence_entry) }) }; curr = __v; __v }; }
                    if !(((!(curr).is_null()) && (((1 as i32)) != 0))) { break '__kf_loop_2; }
                    if (((*(curr)).g_handle) == (h_synx)) {
                        fence = (((*(curr)).key) as *mut core::ffi::c_void);
                        dma_fence_get((((*(curr)).key) as *mut dma_fence));
                        break '__kf_loop_2;
                    }
                }
            }
        }
    }
    spin_unlock_bh((((&raw mut (*((*(synx_dev)).native)).fence_map_lock)) as *mut spinlock));
    return fence;
}

// source line 3047
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_internal_recover(mut id: u32) -> i32 {
    let mut core_id: u32 = synx_util_map_client_id_to_core(id);
    if ((core_id) >= ((((6 as i32)) as u32))) {
        {
            if (((synx_debug) & ((1 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: invalid client id %u\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_internal_recover\0".as_ptr()) as *const u8), (3053 as i32), id) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    match ((core_id) as i128) {
        2 | 3 | 4 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                if (((synx_debug) & ((1 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: recovery not supported on %u\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_internal_recover\0".as_ptr()) as *const u8), (3063 as i32), id) };
                }
            }
            return ((95 as i32)).wrapping_neg();
        },
    }
    return synx_global_recover(core_id);
}

// source line 3070
unsafe extern "C" fn synx_local_mem_init() -> i32 {
    if (!(!((*(synx_dev)).native).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    __hash_init((((&raw mut (*((*(synx_dev)).native)).client_metadata_map)) as *mut hlist_head), (((256 as u64)) as u32));
    __hash_init((((&raw mut (*((*(synx_dev)).native)).fence_map)) as *mut hlist_head), (((1024 as u64)) as u32));
    __hash_init((((&raw mut (*((*(synx_dev)).native)).global_map)) as *mut hlist_head), (((1024 as u64)) as u32));
    __hash_init((((&raw mut (*((*(synx_dev)).native)).local_map)) as *mut hlist_head), (((256 as u64)) as u32));
    __hash_init((((&raw mut (*((*(synx_dev)).native)).csl_fence_map)) as *mut hlist_head), (((256 as u64)) as u32));
    {
        spinlock_check((((&raw mut (*((*(synx_dev)).native)).metadata_map_lock)) as *mut spinlock));
        (*((((&raw mut (*((*(synx_dev)).native)).metadata_map_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    {
        spinlock_check((((&raw mut (*((*(synx_dev)).native)).fence_map_lock)) as *mut spinlock));
        (*((((&raw mut (*((*(synx_dev)).native)).fence_map_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    {
        spinlock_check((((&raw mut (*((*(synx_dev)).native)).global_map_lock)) as *mut spinlock));
        (*((((&raw mut (*((*(synx_dev)).native)).global_map_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    {
        spinlock_check((((&raw mut (*((*(synx_dev)).native)).local_map_lock)) as *mut spinlock));
        (*((((&raw mut (*((*(synx_dev)).native)).local_map_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    {
        spinlock_check((((&raw mut (*((*(synx_dev)).native)).csl_map_lock)) as *mut spinlock));
        (*((((&raw mut (*((*(synx_dev)).native)).csl_map_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    set_bit((0 as i64), (((((&raw mut (*((*(synx_dev)).native)).bitmap)) as *mut u64)) as *mut u64));
    return (0 as i32);
}

// source line 3092
unsafe extern "C" fn synx_cdsp_restart_notifier(mut nb: *mut notifier_block, mut code: u64, mut data: *mut core::ffi::c_void) -> i32 {
    let mut cdsp_ssr: *mut synx_cdsp_ssr = (((&raw mut (*(synx_dev)).cdsp_ssr)) as *mut synx_cdsp_ssr);
    if (((((&raw mut (*(cdsp_ssr)).nb)) as *mut notifier_block)) != (nb)) {
        {
            if (((synx_debug) & ((1 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: Invalid SSR Notifier block\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_cdsp_restart_notifier\0".as_ptr()) as *const u8), (3098 as i32)) };
            }
        }
        return (32770 as i32);
    }
    match ((code) as i128) {
        2 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            if (((*(cdsp_ssr)).ssrcnt) != ((0 as u64))) {
                {
                    if (((synx_debug) & ((4 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016synx: %4s: %s: %d: Cleaning up global memory\n\0".as_ptr()) as *const u8), synx_debug_str((4 as i32)), ((b"synx_cdsp_restart_notifier\0".as_ptr()) as *const u8), (3107 as i32)) };
                    }
                }
                synx_global_recover((((1 as i32)) as u32));
            }
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            {
                if (((synx_debug) & ((8 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: CDSP is up\0".as_ptr()) as *const u8), synx_debug_str((8 as i32)), ((b"synx_cdsp_restart_notifier\0".as_ptr()) as *const u8), (3114 as i32)) };
                }
            }
            if (((*(cdsp_ssr)).ssrcnt) == ((0 as u64))) {
                { let __lp = ((&raw mut (*(cdsp_ssr)).ssrcnt)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                if (((synx_debug) & ((1 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: Unknown status code for CDSP SSR\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_cdsp_restart_notifier\0".as_ptr()) as *const u8), (3119 as i32)) };
                }
            }
            break '__kf_sw_1;
        },
    }
    return (0 as i32);
}

// source line 3126
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn synx_init() -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__7: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_alloc_fail: {
        '__lbl_reg_fail: {
            '__lbl_err_class_create: {
                '__lbl_fail: {
                    '__lbl_err: {
                        {
                            if (((synx_debug) & ((4 as i32)))) != 0 {
                                { {
}
_printk(((b"\x016synx: %4s: %s: %d: device initialization start\n\0".as_ptr()) as *const u8), synx_debug_str((4 as i32)), ((b"synx_init\0".as_ptr()) as *const u8), (3130 as i32)) };
                            }
                        }
                        synx_dev = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((360u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((360u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut synx_device);
                        if IS_ERR_OR_NULL(((synx_dev) as *const core::ffi::c_void)) {
                            return ((12 as i32)).wrapping_neg();
                        }
                        rc = alloc_chrdev_region((((&raw mut (*(synx_dev)).dev)) as *mut u32), (0 as u32), (((1 as i32)) as u32), ((b"synx_device\0".as_ptr()) as *const u8));
                        if ((rc) < ((0 as i32))) {
                            {
                                if (((synx_debug) & ((1 as i32)))) != 0 {
                                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: region allocation failed\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_init\0".as_ptr()) as *const u8), (3138 as i32)) };
                                }
                            }
                            break '__lbl_alloc_fail;
                        }
                        cdev_init((((&raw mut (*(synx_dev)).cdev)) as *mut cdev), (((&raw const (synx_fops))) as *const file_operations));
                        ((*(synx_dev)).cdev).owner = (((&raw mut (__this_module))) as *mut module);
                        rc = cdev_add((((&raw mut (*(synx_dev)).cdev)) as *mut cdev), (*(synx_dev)).dev, (((1 as i32)) as u32));
                        if ((rc) < ((0 as i32))) {
                            {
                                if (((synx_debug) & ((1 as i32)))) != 0 {
                                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: device registation failed\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_init\0".as_ptr()) as *const u8), (3146 as i32)) };
                                }
                            }
                            break '__lbl_reg_fail;
                        }
                        (*(synx_dev)).class = class_create(((b"SYNX_DEVICE_NAME\0".as_ptr()) as *const u8));
                        if __kforge_is_err((((*(synx_dev)).class) as *const core::ffi::c_void)) {
                            rc = ((__kforge_ptr_err((((*(synx_dev)).class) as *const core::ffi::c_void))) as i32);
                            break '__lbl_err_class_create;
                        }
                        device_create((((*(synx_dev)).class) as *const class), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device), (*(synx_dev)).dev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), ((b"synx_device\0".as_ptr()) as *const u8));
                        (*(synx_dev)).wq_cb = { { let mut _res__1: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = alloc_workqueue_noprof(((b"hiprio_synx_cb_queue\0".as_ptr()) as *const u8), (((18 as i32)) as u32), (4 as i32));
    {
    }
} else {
    _res__1 = alloc_workqueue_noprof(((b"hiprio_synx_cb_queue\0".as_ptr()) as *const u8), (((18 as i32)) as u32), (4 as i32));
}
_res__1 } };
                        (*(synx_dev)).wq_cleanup = { { let mut _res__3: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = alloc_workqueue_noprof(((b"hiprio_synx_cleanup_queue\0".as_ptr()) as *const u8), (((18 as i32)) as u32), (2 as i32));
    {
    }
} else {
    _res__3 = alloc_workqueue_noprof(((b"hiprio_synx_cleanup_queue\0".as_ptr()) as *const u8), (((18 as i32)) as u32), (2 as i32));
}
_res__3 } };
                        if (((!(!((*(synx_dev)).wq_cb).is_null()))) || ((!(!((*(synx_dev)).wq_cleanup).is_null())))) {
                            {
                                if (((synx_debug) & ((1 as i32)))) != 0 {
                                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: high priority work queue creation failed\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_init\0".as_ptr()) as *const u8), (3169 as i32)) };
                                }
                            }
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_fail;
                        }
                        (*(synx_dev)).native = (({ { let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__5 = vzalloc_noprof((23080u64));
    {
    }
} else {
    _res__5 = vzalloc_noprof((23080u64));
}
_res__5 } }) as *mut synx_native);
                        if IS_ERR_OR_NULL((((*(synx_dev)).native) as *const core::ffi::c_void)) {
                            break '__lbl_fail;
                        }
                        {
                            __mutex_init((((&raw mut (*(synx_dev)).vtbl_lock)) as *mut mutex), ((b"&synx_dev->vtbl_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                        }
                        {
                            __mutex_init((((&raw mut (*(synx_dev)).error_lock)) as *mut mutex), ((b"&synx_dev->error_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__7))) as *mut lock_class_key));
                        }
                        INIT_LIST_HEAD((((&raw mut (*(synx_dev)).error_list)) as *mut list_head));
                        (*(synx_dev)).debugfs_root = synx_init_debugfs_dir(synx_dev);
                        rc = synx_global_mem_init();
                        if (rc) != 0 {
                            {
                                if (((synx_debug) & ((1 as i32)))) != 0 {
                                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: shared mem init failed, err=%d\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_init\0".as_ptr()) as *const u8), (3186 as i32), rc) };
                                }
                            }
                            break '__lbl_err;
                        }
                        ((*(synx_dev)).cdsp_ssr).ssrcnt = (0 as u64);
                        (((*(synx_dev)).cdsp_ssr).nb).notifier_call = Some(synx_cdsp_restart_notifier);
                        ((*(synx_dev)).cdsp_ssr).handle = qcom_register_ssr_notifier(((b"cdsp\0".as_ptr()) as *const u8), (((&raw mut ((*(synx_dev)).cdsp_ssr).nb)) as *mut notifier_block));
                        if ((((*(synx_dev)).cdsp_ssr).handle) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
                            {
                                if (((synx_debug) & ((1 as i32)))) != 0 {
                                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: SSR registration failed\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_init\0".as_ptr()) as *const u8), (3195 as i32)) };
                                }
                            }
                            break '__lbl_err;
                        }
                        rc = synx_hwfence_init_ops((((&raw mut (synx_hwfence_ops))) as *mut synx_ops));
                        if (rc) != 0 {
                            if (((synx_debug) & ((8 as i32)))) != 0 {
                                { {
}
_printk(((b"\x016synx: %4s: %s: %d: hwfence is not supported through synx api, err=%d\n\0".as_ptr()) as *const u8), synx_debug_str((8 as i32)), ((b"synx_init\0".as_ptr()) as *const u8), (3200 as i32), rc) };
                            }
                        }
                        (synx_shared_ops).share_handle_status = Some(synx_internal_share_handle_status);
                        (synx_shared_ops).get_fence = Some(synx_internal_get_dma_fence);
                        (synx_shared_ops).notify_recover = (Option::<unsafe extern "C" fn(u32) -> i32>::None);
                        (synx_shared_ops).signal_fence = (Option::<unsafe extern "C" fn(u32, bool, u32, u32) -> i32>::None);
                        (synx_shared_ops).dma_add_cb_no_enable_sig = (Option::<unsafe extern "C" fn(*mut dma_fence, *mut dma_fence_cb, Option<unsafe extern "C" fn(*mut dma_fence, *mut dma_fence_cb)>) -> i32>::None);
                        rc = synx_hwfence_init_interops((((&raw mut (synx_shared_ops))) as *mut synx_hwfence_interops), (((&raw mut (hwfence_shared_ops))) as *mut synx_hwfence_interops));
                        if (rc) != 0 {
                            {
                                if (((synx_debug) & ((1 as i32)))) != 0 {
                                    { {
}
_printk(((b"\x016synx: %4s: %s: %d: Hw fence inter-op mapping failed, err %d\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_init\0".as_ptr()) as *const u8), (3209 as i32), rc) };
                                }
                            }
                        }
                        ipclite_register_client(Some(synx_ipc_callback), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                        synx_local_mem_init();
                        {
                            if (((synx_debug) & ((4 as i32)))) != 0 {
                                { {
}
_printk(((b"\x016synx: %4s: %s: %d: device initialization success\n\0".as_ptr()) as *const u8), synx_debug_str((4 as i32)), ((b"synx_init\0".as_ptr()) as *const u8), (3215 as i32)) };
                            }
                        }
                        return (0 as i32);
                    } // label: err
                    vfree((((*(synx_dev)).native) as *const core::ffi::c_void));
                } // label: fail
                device_destroy((((*(synx_dev)).class) as *const class), (*(synx_dev)).dev);
                class_destroy((((*(synx_dev)).class) as *const class));
            } // label: err_class_create
            cdev_del((((&raw mut (*(synx_dev)).cdev)) as *mut cdev));
        } // label: reg_fail
        unregister_chrdev_region((*(synx_dev)).dev, (((1 as i32)) as u32));
    } // label: alloc_fail
    kfree(((synx_dev) as *const core::ffi::c_void));
    synx_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_device);
    return rc;
    0 as i32
}

// source line 3234
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn synx_exit() {
    let mut err_node: *mut error_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut error_node);
    let mut err_node_tmp: *mut error_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut error_node);
    { let mut _wq: *mut workqueue_struct = (*(synx_dev)).wq_cb;
__flush_workqueue(_wq);
 };
    { let mut _wq: *mut workqueue_struct = (*(synx_dev)).wq_cleanup;
__flush_workqueue(_wq);
 };
    device_destroy((((*(synx_dev)).class) as *const class), (*(synx_dev)).dev);
    class_destroy((((*(synx_dev)).class) as *const class));
    cdev_del((((&raw mut (*(synx_dev)).cdev)) as *mut cdev));
    unregister_chrdev_region((*(synx_dev)).dev, (((1 as i32)) as u32));
    synx_remove_debugfs_dir(synx_dev);
    {
        { { let __v: *mut error_node = { {
}
((((((((*((((&raw mut (*(synx_dev)).error_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut error_node) }; err_node = __v; __v }; { let __v: *mut error_node = { {
}
(((((((((*(err_node)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut error_node) }; err_node_tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut error_node = err_node_tmp; err_node = __v; __v }; { let __v: *mut error_node = { {
}
(((((((((*(err_node_tmp)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut error_node) }; err_node_tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(err_node)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(synx_dev)).error_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            list_del((((&raw mut (*(err_node)).node)) as *mut list_head));
            kfree(((err_node) as *const core::ffi::c_void));
        }
    }
    mutex_destroy((((&raw mut (*(synx_dev)).vtbl_lock)) as *mut mutex));
    mutex_destroy((((&raw mut (*(synx_dev)).error_lock)) as *mut mutex));
    vfree((((*(synx_dev)).native) as *const core::ffi::c_void));
    kfree(((synx_dev) as *const core::ffi::c_void));
}

