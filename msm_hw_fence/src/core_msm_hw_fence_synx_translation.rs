// ===========================================================================
// LAYER 1: Module Core Logic — msm_hw_fence_synx_translation
// Source: qcom/opensource/mm-drivers/hw_fence/src/msm_hw_fence_synx_translation.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_synx_hwfence_initialize: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad synx_hwfence_initialize ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_synx_hwfence_recover: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad synx_hwfence_recover ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_synx_hwfence_init_ops: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad synx_hwfence_init_ops ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_synx_hwfence_enable_resources: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad synx_hwfence_enable_resources ; .previous");

// source line 24
unsafe extern "C" fn _get_hw_fence_client_id(mut synx_client_id: u32) -> u32 {
    let mut hw_fence_client_id: u32 = 0 as u32;
    match ((((synx_client_id) as i32)) as i128) {
        1024 => '__kf_sw_1: {
            hw_fence_client_id = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        1088..=1151 => '__kf_sw_1: {
            hw_fence_client_id = ((((synx_client_id).wrapping_sub((((1088 as i32)) as u32)))).wrapping_add((((15 as i32)) as u32)));
            break '__kf_sw_1;
        },
        1152..=1215 => '__kf_sw_1: {
            hw_fence_client_id = ((((synx_client_id).wrapping_sub((((1152 as i32)) as u32)))).wrapping_add((((79 as i32)) as u32)));
            break '__kf_sw_1;
        },
        1216..=1221 => '__kf_sw_1: {
            hw_fence_client_id = ((((synx_client_id).wrapping_sub((((1216 as i32)) as u32)))).wrapping_add((((2 as i32)) as u32)));
            break '__kf_sw_1;
        },
        2432..=2495 => '__kf_sw_1: {
            hw_fence_client_id = ((((synx_client_id).wrapping_sub((((2432 as i32)) as u32)))).wrapping_add((((143 as i32)) as u32)));
            break '__kf_sw_1;
        },
        1344..=2111 => '__kf_sw_1: {
            hw_fence_client_id = ((((synx_client_id).wrapping_sub((((1344 as i32)) as u32)))).wrapping_add((((207 as i32)) as u32)));
            break '__kf_sw_1;
        },
        2368..=2374 => '__kf_sw_1: {
            hw_fence_client_id = ((((synx_client_id).wrapping_sub((((2368 as i32)) as u32)))).wrapping_add((((8 as i32)) as u32)));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Unsupported hw-fence client for synx_id:%d\n\0".as_ptr()) as *const u8), ((b"_get_hw_fence_client_id\0".as_ptr()) as *const u8), (61 as i32), core::ptr::null_mut::<core::ffi::c_void>(), synx_client_id) };
            hw_fence_client_id = (((975 as i32)) as u32);
            break '__kf_sw_1;
        },
    }
    return hw_fence_client_id;
}

// source line 69
unsafe extern "C" fn is_hw_fence_client(mut synx_client_id: u32) -> bool {
    return ((((synx_client_id) >= ((((1024 as i32)) as u32)))) && (((synx_client_id) < ((((4096 as i32)) as u32)))));
}

// source line 75
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_hwfence_initialize(mut params: *mut synx_initialization_params) -> *mut synx_session {
    let mut session: *mut synx_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_session);
    let mut client_id: u32 = 0 as u32;
    let mut client_handle: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!(hw_fence_driver_enable)) {
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut synx_session);
    }
    if IS_ERR_OR_NULL(((params) as *const core::ffi::c_void)) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid params:0x%pK\n\0".as_ptr()) as *const u8), ((b"synx_hwfence_initialize\0".as_ptr()) as *const u8), (85 as i32), core::ptr::null_mut::<core::ffi::c_void>(), params) };
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut synx_session);
    }
    client_id = _get_hw_fence_client_id((*(params)).id);
    if (((!(is_hw_fence_client((*(params)).id)))) || (((client_id) == ((((975 as i32)) as u32))))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Initializing session for invalid synx_id:%d\n\0".as_ptr()) as *const u8), ((b"synx_hwfence_initialize\0".as_ptr()) as *const u8), (91 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(params)).id) };
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut synx_session);
    }
    session = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((24u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((24u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut synx_session);
    if (!(!(session).is_null())) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut synx_session);
    }
    client_handle = msm_hw_fence_register(client_id, (((*(params)).ptr) as *mut msm_hw_fence_mem_addr));
    if IS_ERR_OR_NULL(((client_handle) as *const core::ffi::c_void)) {
        kfree(((session) as *const core::ffi::c_void));
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to initialize synx_id:%d ret:%ld\n\0".as_ptr()) as *const u8), ((b"synx_hwfence_initialize\0".as_ptr()) as *const u8), (104 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(params)).id, __kforge_ptr_err(((client_handle) as *const core::ffi::c_void))) };
        return ((__kforge_err_ptr((((hw_fence_interop_to_synx_status(((__kforge_ptr_err(((client_handle) as *const core::ffi::c_void))) as i32))) as i64)) as i64)) as *mut synx_session);
    }
    (*(session)).client = client_handle;
    (*(session)).r#type = (*(params)).id;
    {
        if (((msm_hw_fence_debug_level) & ((((8 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbg:%s:%d]initialized session synx_id:%d hw_fence_id:%d\n\0".as_ptr()) as *const u8), ((b"synx_hwfence_initialize\0".as_ptr()) as *const u8), (109 as i32), (*(params)).id, client_id) };
            }
        }
    }
    return session;
}

// source line 115
unsafe extern "C" fn synx_hwfence_uninitialize(mut session: *mut synx_session) -> i32 {
    let mut ret: i32 = 0 as i32;
    if (((((IS_ERR_OR_NULL(((session) as *const core::ffi::c_void))) as i32)) != 0) || ((!(is_hw_fence_client((*(session)).r#type))))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid session:0x%pK synx_id:%d\n\0".as_ptr()) as *const u8), ((b"synx_hwfence_uninitialize\0".as_ptr()) as *const u8), (121 as i32), core::ptr::null_mut::<core::ffi::c_void>(), session, (if (((IS_ERR_OR_NULL(((session) as *const core::ffi::c_void))) as i32)) != 0 { ((((1 as i32)).wrapping_neg()) as u32) } else { (*(session)).r#type })) };
        return ((22 as i32)).wrapping_neg();
    }
    ret = msm_hw_fence_deregister((*(session)).client);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Failed to deregister synx_id:%d ret:%d\n\0".as_ptr()) as *const u8), ((b"synx_hwfence_uninitialize\0".as_ptr()) as *const u8), (127 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(session)).r#type, ret) };
    } else {
        kfree(((session) as *const core::ffi::c_void));
    }
    return hw_fence_interop_to_synx_status(ret);
}

// source line 134
unsafe extern "C" fn synx_hwfence_create(mut session: *mut synx_session, mut params: *mut synx_create_params) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut hwfence_params: msm_hw_fence_create_params = core::mem::zeroed::<msm_hw_fence_create_params>();
    let mut handle: u64 = 0 as u64;
    if (((((((IS_ERR_OR_NULL(((session) as *const core::ffi::c_void))) as i32)) != 0) || ((!(is_hw_fence_client((*(session)).r#type)))))) || ((((IS_ERR_OR_NULL(((params) as *const core::ffi::c_void))) as i32)) != 0)) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid session:0x%pK synx_id:%d params:0x%pK\n\0".as_ptr()) as *const u8), ((b"synx_hwfence_create\0".as_ptr()) as *const u8), (143 as i32), core::ptr::null_mut::<core::ffi::c_void>(), session, (if (((IS_ERR_OR_NULL(((session) as *const core::ffi::c_void))) as i32)) != 0 { ((((1 as i32)).wrapping_neg()) as u32) } else { (*(session)).r#type }), params) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((((IS_ERR_OR_NULL((((*(params)).h_synx) as *const core::ffi::c_void))) as i32)) != 0) || ((((*(params)).flags) > ((((16 as i32)) as u32)))))) || (((((*(params)).flags) & ((((8 as i32)) as u32)))) != 0)) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] synx_id:%d invalid create params h_synx:0x%pK flags:0x%x\n\0".as_ptr()) as *const u8), ((b"synx_hwfence_create\0".as_ptr()) as *const u8), (150 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(session)).r#type, (*(params)).h_synx, (*(params)).flags) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(!((*(params)).fence).is_null()))) && (((((*(params)).flags) & ((((4 as i32)) as u32)))) != 0)) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] synx_id:%d invalid fence:%pK params flags:0x%x\n\0".as_ptr()) as *const u8), ((b"synx_hwfence_create\0".as_ptr()) as *const u8), (157 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(session)).r#type, (*(params)).fence, (*(params)).flags) };
        return ((22 as i32)).wrapping_neg();
    }
    (hwfence_params).fence = (*(params)).fence;
    (hwfence_params).handle = (((&raw mut (handle))) as *mut u64);
    ret = msm_hw_fence_create((*(session)).client, (((&raw mut (hwfence_params))) as *mut msm_hw_fence_create_params));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] synx_id:%d failed create fence:0x%pK flags:0x%x ret:%d\n\0".as_ptr()) as *const u8), ((b"synx_hwfence_create\0".as_ptr()) as *const u8), (166 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(session)).r#type, (*(params)).fence, (*(params)).flags, ret) };
        return hw_fence_interop_to_synx_status(ret);
    }
    if ((handle) > ((((!((0 as u32)))) as u64))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] synx_id:%d fence handle:%llu would overflow h_synx\n\0".as_ptr()) as *const u8), ((b"synx_hwfence_create\0".as_ptr()) as *const u8), (171 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(session)).r#type, handle) };
        hw_fence_destroy_refcount(hw_fence_drv_data, handle, (((2147483648 as u64)) as u32));
        msm_hw_fence_destroy_with_handle((*(session)).client, handle);
        return ((22 as i32)).wrapping_neg();
    }
    (*((*(params)).h_synx)) = (((((2147483648 as u64)) | (handle))) as u32);
    return (0 as i32);
}

// source line 181
unsafe extern "C" fn synx_hwfence_release(mut session: *mut synx_session, mut h_synx: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    if (((((((IS_ERR_OR_NULL(((session) as *const core::ffi::c_void))) as i32)) != 0) || ((!(is_hw_fence_client((*(session)).r#type)))))) || ((!((((((h_synx) as u64)) & ((2147483648 as u64)))) != 0)))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid session:0x%pK synx_id:%d\n\0".as_ptr()) as *const u8), ((b"synx_hwfence_release\0".as_ptr()) as *const u8), (188 as i32), core::ptr::null_mut::<core::ffi::c_void>(), session, (if (((IS_ERR_OR_NULL(((session) as *const core::ffi::c_void))) as i32)) != 0 { ((((1 as i32)).wrapping_neg()) as u32) } else { (*(session)).r#type })) };
        return ((22 as i32)).wrapping_neg();
    }
    { let __old = h_synx; let __nv = (__old & ((((131071 as u64)) as u32))); h_synx = __nv; __nv };
    ret = msm_hw_fence_destroy_with_handle((*(session)).client, ((h_synx) as u64));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] synx_id:%d failed to destroy fence h_synx:%u ret:%d\n\0".as_ptr()) as *const u8), ((b"synx_hwfence_release\0".as_ptr()) as *const u8), (196 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(session)).r#type, h_synx, ret) };
    }
    return hw_fence_interop_to_synx_status(ret);
}

// source line 201
unsafe extern "C" fn synx_hwfence_signal(mut session: *mut synx_session, mut h_synx: u32, mut status: u32) -> i32 {
    let mut hw_fence_client: *mut msm_hw_fence_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence_client);
    let mut error: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    '__lbl_error: {
        if (((((((((((IS_ERR_OR_NULL(((session) as *const core::ffi::c_void))) as i32)) != 0) || ((!(is_hw_fence_client((*(session)).r#type)))))) || ((!(!((*(session)).client).is_null()))))) || ((!((((((h_synx) as u64)) & ((2147483648 as u64)))) != 0))))) || ((!(((((((status) == ((((2 as i32)) as u32)))) || (((status) == ((((4 as i32)) as u32)))))) || (((status) > ((((64 as i32)) as u32))))))))) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid session:0x%pK synx_id:%d client:0x%pK h_synx:%u status:%u\n\0".as_ptr()) as *const u8), ((b"synx_hwfence_signal\0".as_ptr()) as *const u8), (215 as i32), core::ptr::null_mut::<core::ffi::c_void>(), session, (if (((IS_ERR_OR_NULL(((session) as *const core::ffi::c_void))) as i32)) != 0 { ((((1 as i32)).wrapping_neg()) as u32) } else { (*(session)).r#type }), (if (((IS_ERR_OR_NULL(((session) as *const core::ffi::c_void))) as i32)) != 0 { (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void) } else { (*(session)).client }), h_synx, status) };
            return ((22 as i32)).wrapping_neg();
        }
        error = hw_fence_interop_to_hw_fence_error(status);
        { let __old = h_synx; let __nv = (__old & ((((131071 as u64)) as u32))); h_synx = __nv; __nv };
        ret = msm_hw_fence_update_txq((*(session)).client, ((h_synx) as u64), (0 as u64), error);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] synx_id:%d failed to signal fence h_synx:%u status:%d ret:%d\n\0".as_ptr()) as *const u8), ((b"synx_hwfence_signal\0".as_ptr()) as *const u8), (224 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(session)).r#type, h_synx, status, ret) };
            break '__lbl_error;
        }
        hw_fence_client = (((*(session)).client) as *mut msm_hw_fence_client);
        if (*(hw_fence_client)).txq_update_send_ipc {
            hw_fence_ipcc_trigger_signal(hw_fence_drv_data, (((*(hw_fence_client)).ipc_client_pid) as u32), (*(hw_fence_drv_data)).ipcc_fctl_vid, (((*(hw_fence_client)).ipc_signal_id) as u32));
        }
    } // label: error
    return hw_fence_interop_to_synx_status(ret);
    0 as i32
}

// source line 238
unsafe extern "C" fn synx_hwfence_wait(mut session: *mut synx_session, mut h_synx: u32, mut timeout_ms: u64) -> i32 {
    let mut ret: i32 = ((22 as i32)).wrapping_neg();
    let mut error: u32 = 0 as u32;
    if (((((((IS_ERR_OR_NULL(((session) as *const core::ffi::c_void))) as i32)) != 0) || ((!(is_hw_fence_client((*(session)).r#type)))))) || ((!((((((h_synx) as u64)) & ((2147483648 as u64)))) != 0)))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid session:0x%pK synx_id:%d\n\0".as_ptr()) as *const u8), ((b"synx_hwfence_wait\0".as_ptr()) as *const u8), (246 as i32), core::ptr::null_mut::<core::ffi::c_void>(), session, (if (((IS_ERR_OR_NULL(((session) as *const core::ffi::c_void))) as i32)) != 0 { ((((1 as i32)).wrapping_neg()) as u32) } else { (*(session)).r#type })) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(session)).r#type) >= ((((2368 as i32)) as u32)))) && ((((*(session)).r#type) <= ((((2374 as i32)) as u32))))) {
        ret = hw_fence_debug_wait_val(hw_fence_drv_data, (((*(session)).client) as *mut msm_hw_fence_client), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence), ((h_synx) as u64), (131071 as u64), timeout_ms, (((&raw mut (error))) as *mut u32));
    }
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] synx_id:%d failed to wait on fence h_synx:%u timeout_ms:%llu\n\0".as_ptr()) as *const u8), ((b"synx_hwfence_wait\0".as_ptr()) as *const u8), (259 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(session)).r#type, h_synx, timeout_ms) };
        return hw_fence_interop_to_synx_status(ret);
    }
    return ((hw_fence_interop_to_synx_signal_status((((1 as u64)) as u32), error)) as i32);
}

// source line 266
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_hwfence_recover(mut id: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    if (!(is_hw_fence_client(id))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid synx_id:%d\n\0".as_ptr()) as *const u8), ((b"synx_hwfence_recover\0".as_ptr()) as *const u8), (271 as i32), core::ptr::null_mut::<core::ffi::c_void>(), id) };
        return ((22 as i32)).wrapping_neg();
    }
    ret = msm_hw_fence_reset_client_by_id(_get_hw_fence_client_id(id), (((2 as u64)) as u32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] synx_id:%d failed to recover ret:%d\n\0".as_ptr()) as *const u8), ((b"synx_hwfence_recover\0".as_ptr()) as *const u8), (278 as i32), core::ptr::null_mut::<core::ffi::c_void>(), id, ret) };
    }
    return hw_fence_interop_to_synx_status(ret);
}

// source line 284
unsafe extern "C" fn synx_hwfence_get_fence(mut session: *mut synx_session, mut h_synx: u32) -> *mut core::ffi::c_void {
    if (((((((IS_ERR_OR_NULL(((session) as *const core::ffi::c_void))) as i32)) != 0) || ((!(is_hw_fence_client((*(session)).r#type)))))) || ((!((((((h_synx) as u64)) & ((2147483648 as u64)))) != 0)))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid session:0x%pK synx_id:%d h_synx:%u\n\0".as_ptr()) as *const u8), ((b"synx_hwfence_get_fence\0".as_ptr()) as *const u8), (289 as i32), core::ptr::null_mut::<core::ffi::c_void>(), session, (if (((IS_ERR_OR_NULL(((session) as *const core::ffi::c_void))) as i32)) != 0 { ((((1 as i32)).wrapping_neg()) as u32) } else { (*(session)).r#type }), h_synx) };
        return __kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64);
    }
    return hw_fence_interop_get_fence(h_synx);
}

// source line 296
unsafe extern "C" fn synx_hwfence_get_status(mut session: *mut synx_session, mut h_synx: u32) -> i32 {
    let mut flags: u64 = 0 as u64;
    let mut error: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    if (((((((IS_ERR_OR_NULL(((session) as *const core::ffi::c_void))) as i32)) != 0) || ((!(is_hw_fence_client((*(session)).r#type)))))) || ((!((((((h_synx) as u64)) & ((2147483648 as u64)))) != 0)))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid session:0x%pK synx_id:%d h_synx:%u\n\0".as_ptr()) as *const u8), ((b"synx_hwfence_get_status\0".as_ptr()) as *const u8), (305 as i32), core::ptr::null_mut::<core::ffi::c_void>(), session, (if (((IS_ERR_OR_NULL(((session) as *const core::ffi::c_void))) as i32)) != 0 { ((((1 as i32)).wrapping_neg()) as u32) } else { (*(session)).r#type }), h_synx) };
        return (0 as i32);
    }
    { let __old = h_synx; let __nv = (__old & ((((131071 as u64)) as u32))); h_synx = __nv; __nv };
    ret = hw_fence_get_flags_error(hw_fence_drv_data, ((h_synx) as u64), (((&raw mut (flags))) as *mut u64), (((&raw mut (error))) as *mut u32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Failed to get status for client:%d h_synx:%u\n\0".as_ptr()) as *const u8), ((b"synx_hwfence_get_status\0".as_ptr()) as *const u8), (312 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(session)).r#type, h_synx) };
        return (0 as i32);
    }
    return ((hw_fence_interop_to_synx_signal_status(((flags) as u32), error)) as i32);
}

// source line 319
unsafe extern "C" fn synx_hwfence_import_fence(mut client: *mut core::ffi::c_void, mut params: *mut synx_import_indv_params) -> i32 {
    let mut array: *mut dma_fence_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence_array);
    let mut fence: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    let mut handle: u64 = 0 as u64;
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    '__lbl_error: {
        ret = hw_fence_check_valid_fctl(hw_fence_drv_data, client);
        if (ret) != 0 {
            return hw_fence_interop_to_synx_status(ret);
        }
        fence = (((*(params)).fence) as *mut dma_fence);
        array = to_dma_fence_array(fence);
        if !(array).is_null() {
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(array)).num_fences))) { break '__kf_loop_1; }
                    if dma_fence_is_array((*((*(array)).fences).wrapping_offset((i) as isize))) {
                        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] nested fence arrays not supported idx:%d fence:0x%pK\n\0".as_ptr()) as *const u8), ((b"synx_hwfence_import_fence\0".as_ptr()) as *const u8), (336 as i32), core::ptr::null_mut::<core::ffi::c_void>(), i, (*((*(array)).fences).wrapping_offset((i) as isize))) };
                        ret = ((22 as i32)).wrapping_neg();
                        break '__kf_loop_1;
                    }
                    (*(params)).fence = (((*((*(array)).fences).wrapping_offset((i) as isize))) as *mut core::ffi::c_void);
                    ret = hw_fence_interop_create_fence_from_import(params);
                    if (ret) != 0 {
                        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to back dma_fence_array idx:%d fence:0x%pK\n\0".as_ptr()) as *const u8), ((b"synx_hwfence_import_fence\0".as_ptr()) as *const u8), (345 as i32), core::ptr::null_mut::<core::ffi::c_void>(), i, (*((*(array)).fences).wrapping_offset((i) as isize))) };
                        (*(params)).fence = ((fence) as *mut core::ffi::c_void);
                        break '__kf_loop_1;
                    }
                }
            }
            (*(params)).fence = ((fence) as *mut core::ffi::c_void);
        } else {
            ret = hw_fence_interop_create_fence_from_import(params);
        }
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to back dma-fence:0x%pK with hw-fence(s) ret:%d\n\0".as_ptr()) as *const u8), ((b"synx_hwfence_import_fence\0".as_ptr()) as *const u8), (357 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(params)).fence, ret) };
            return ret;
        }
        ret = msm_hw_fence_wait_update_v2(client, (((((&raw mut (*(params)).fence)) as *mut *mut core::ffi::c_void)) as *mut *mut dma_fence), (((&raw mut (handle))) as *mut u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64), (((1 as i32)) as u32), ((1 as i32)) != 0);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to import fence:0x%pK flags:0x%x ret:%d\n\0".as_ptr()) as *const u8), ((b"synx_hwfence_import_fence\0".as_ptr()) as *const u8), (365 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(params)).fence, (*(params)).flags, ret) };
            break '__lbl_error;
        }
        if ((handle) > ((((!((0 as u32)))) as u64))) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] fence handle:%llu would overflow new_h_synx\n\0".as_ptr()) as *const u8), ((b"synx_hwfence_import_fence\0".as_ptr()) as *const u8), (369 as i32), core::ptr::null_mut::<core::ffi::c_void>(), handle) };
            msm_hw_fence_wait_update_v2(client, (((((&raw mut (*(params)).fence)) as *mut *mut core::ffi::c_void)) as *mut *mut dma_fence), (((&raw mut (handle))) as *mut u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64), (((1 as i32)) as u32), ((0 as i32)) != 0);
            return ((22 as i32)).wrapping_neg();
        }
        (*((*(params)).new_h_synx)) = (((((2147483648 as u64)) | (handle))) as u32);
    } // label: error
    return hw_fence_interop_to_synx_status(ret);
    0 as i32
}

// source line 380
unsafe extern "C" fn synx_hwfence_import_handle(mut client: *mut core::ffi::c_void, mut params: *mut synx_import_indv_params) -> i32 {
    let mut fence_params: synx_import_indv_params = core::mem::zeroed::<synx_import_indv_params>();
    let mut h_synx: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    if (!(((synx_interops).get_fence).is_some())) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid synx_get_fence:0x%pK\n\0".as_ptr()) as *const u8), ((b"synx_hwfence_import_handle\0".as_ptr()) as *const u8), (387 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (synx_interops).get_fence) };
        return ((22 as i32)).wrapping_neg();
    }
    h_synx = (*((((*(params)).fence) as *mut u32)));
    if (((((h_synx) as u64)) & ((2147483648 as u64)))) != 0 {
        (fence_params).fence = hw_fence_interop_get_fence(h_synx);
    } else {
        (fence_params).fence = (((synx_interops).get_fence).unwrap_unchecked())(h_synx);
    }
    if IS_ERR_OR_NULL((((fence_params).fence) as *const core::ffi::c_void)) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to get native fence h_synx:%u ret:0x%pK\n\0".as_ptr()) as *const u8), ((b"synx_hwfence_import_handle\0".as_ptr()) as *const u8), (397 as i32), core::ptr::null_mut::<core::ffi::c_void>(), h_synx, (fence_params).fence) };
        return ((22 as i32)).wrapping_neg();
    }
    (fence_params).new_h_synx = (*(params)).new_h_synx;
    (fence_params).flags = (((8 as i32)) as u32);
    ret = synx_hwfence_import_fence(client, (((&raw mut (fence_params))) as *mut synx_import_indv_params));
    dma_fence_put((((fence_params).fence) as *mut dma_fence));
    return ret;
}

// source line 408
unsafe extern "C" fn synx_hwfence_import_indv(mut client: *mut core::ffi::c_void, mut params: *mut synx_import_indv_params) -> i32 {
    if (((((((((((IS_ERR_OR_NULL(((client) as *const core::ffi::c_void))) as i32)) != 0) || ((((IS_ERR_OR_NULL(((params) as *const core::ffi::c_void))) as i32)) != 0))) || ((((IS_ERR_OR_NULL((((*(params)).new_h_synx) as *const core::ffi::c_void))) as i32)) != 0))) || ((!(((((((*(params)).flags) & ((((8 as i32)) as u32)))) != 0) || (((((*(params)).flags) & ((((4 as i32)) as u32)))) != 0))))))) || ((((IS_ERR_OR_NULL((((*(params)).fence) as *const core::ffi::c_void))) as i32)) != 0)) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid client:0x%pK params:0x%pK h_synx:0x%pK flags:0x%x fence:0x%pK\n\0".as_ptr()) as *const u8), ((b"synx_hwfence_import_indv\0".as_ptr()) as *const u8), (418 as i32), core::ptr::null_mut::<core::ffi::c_void>(), client, params, (if (((IS_ERR_OR_NULL(((params) as *const core::ffi::c_void))) as i32)) != 0 { (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32) } else { (*(params)).new_h_synx }), (if (((IS_ERR_OR_NULL(((params) as *const core::ffi::c_void))) as i32)) != 0 { (0 as u32) } else { (*(params)).flags }), (if (((IS_ERR_OR_NULL(((params) as *const core::ffi::c_void))) as i32)) != 0 { (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void) } else { (*(params)).fence })) };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((*(params)).flags) & ((((8 as i32)) as u32)))) != 0 {
        return synx_hwfence_import_fence(client, params);
    } else {
        if ((((*(params)).flags) & ((((4 as i32)) as u32)))) != 0 {
            return synx_hwfence_import_handle(client, params);
        }
    }
    { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid import flags:0x%x\n\0".as_ptr()) as *const u8), ((b"synx_hwfence_import_indv\0".as_ptr()) as *const u8), (427 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(params)).flags) };
    return ((22 as i32)).wrapping_neg();
}

// source line 432
unsafe extern "C" fn synx_hwfence_import_arr(mut client: *mut core::ffi::c_void, mut params: *mut synx_import_arr_params) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    if (((((((IS_ERR_OR_NULL(((client) as *const core::ffi::c_void))) as i32)) != 0) || ((((IS_ERR_OR_NULL(((params) as *const core::ffi::c_void))) as i32)) != 0))) || ((!(((*(params)).num_fences) != 0)))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid import arr client:0x%pK params:0x%pK num_fences:%u\n\0".as_ptr()) as *const u8), ((b"synx_hwfence_import_arr\0".as_ptr()) as *const u8), (438 as i32), core::ptr::null_mut::<core::ffi::c_void>(), client, params, (if (((IS_ERR_OR_NULL(((params) as *const core::ffi::c_void))) as i32)) != 0 { ((((1 as i32)).wrapping_neg()) as u32) } else { (*(params)).num_fences })) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(params)).num_fences))) { break '__kf_loop_1; }
            ret = synx_hwfence_import_indv(client, (((((*(params)).list).wrapping_offset((i) as isize))) as *mut synx_import_indv_params));
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] importing fence[%u] 0x%pK failed ret:%d\n\0".as_ptr()) as *const u8), ((b"synx_hwfence_import_arr\0".as_ptr()) as *const u8), (446 as i32), core::ptr::null_mut::<core::ffi::c_void>(), i, ((*((*(params)).list).wrapping_offset((i) as isize))).fence, ret) };
                return ret;
            }
        }
    }
    return (0 as i32);
}

// source line 454
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_hwfence_import(mut session: *mut synx_session, mut params: *mut synx_import_params) -> i32 {
    let mut ret: i32 = 0 as i32;
    if (((((((IS_ERR_OR_NULL(((session) as *const core::ffi::c_void))) as i32)) != 0) || ((!(is_hw_fence_client((*(session)).r#type)))))) || ((((IS_ERR_OR_NULL(((params) as *const core::ffi::c_void))) as i32)) != 0)) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid session:0x%pK synx_id:%d params:0x%pK\n\0".as_ptr()) as *const u8), ((b"synx_hwfence_import\0".as_ptr()) as *const u8), (461 as i32), core::ptr::null_mut::<core::ffi::c_void>(), session, (if (((IS_ERR_OR_NULL(((session) as *const core::ffi::c_void))) as i32)) != 0 { ((((1 as i32)).wrapping_neg()) as u32) } else { (*(session)).r#type }), params) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(params)).r#type) == ((((2 as i32)) as u32))) {
        ret = synx_hwfence_import_arr((*(session)).client, (((&raw mut (*(params)).arr)) as *mut synx_import_arr_params));
    } else {
        ret = synx_hwfence_import_indv((*(session)).client, ((synx_import_params::__fld_ptr_indv(((params) as *mut synx_import_params))) as *mut synx_import_indv_params));
    }
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] synx_id:%d failed to import type:%s fences ret:%d\n\0".as_ptr()) as *const u8), ((b"synx_hwfence_import\0".as_ptr()) as *const u8), (472 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(session)).r#type, (if (((*(params)).r#type) == ((((2 as i32)) as u32))) { ((b"arr\0".as_ptr()) as *mut u8) } else { ((b"indv\0".as_ptr()) as *mut u8) }), ret) };
    }
    return ret;
}

// source line 477
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_hwfence_init_ops(mut hwfence_ops: *mut synx_ops) -> i32 {
    if IS_ERR_OR_NULL(((hwfence_ops) as *const core::ffi::c_void)) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid ops\n\0".as_ptr()) as *const u8), ((b"synx_hwfence_init_ops\0".as_ptr()) as *const u8), (480 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
        return ((22 as i32)).wrapping_neg();
    }
    (*(hwfence_ops)).uninitialize = Some(synx_hwfence_uninitialize);
    (*(hwfence_ops)).create = Some(synx_hwfence_create);
    (*(hwfence_ops)).release = Some(synx_hwfence_release);
    (*(hwfence_ops)).signal = Some(synx_hwfence_signal);
    (*(hwfence_ops)).import = Some(synx_hwfence_import);
    (*(hwfence_ops)).get_fence = Some(synx_hwfence_get_fence);
    (*(hwfence_ops)).get_status = Some(synx_hwfence_get_status);
    (*(hwfence_ops)).wait = Some(synx_hwfence_wait);
    return (0 as i32);
}

// source line 497
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_hwfence_enable_resources(mut id: u32, mut resource: u32, mut enable: bool) -> i32 {
    let mut ret: i32 = 0 as i32;
    if (!(hw_fence_driver_enable)) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((((IS_ERR_OR_NULL(((hw_fence_drv_data) as *const core::ffi::c_void))) as i32)) != 0) || ((!((*(hw_fence_drv_data)).resources_ready)))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] hw fence driver not ready\n\0".as_ptr()) as *const u8), ((b"synx_hwfence_enable_resources\0".as_ptr()) as *const u8), (506 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(is_hw_fence_client(id)))) || ((!(((resource) == ((((1 as i32)) as u32))))))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] enabling hw-fence resources for invalid client id:%d res:%d enable:%d\n\0".as_ptr()) as *const u8), ((b"synx_hwfence_enable_resources\0".as_ptr()) as *const u8), (512 as i32), core::ptr::null_mut::<core::ffi::c_void>(), id, resource, ((enable) as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (!((*(hw_fence_drv_data)).has_soccp)) {
        return (0 as i32);
    }
    ret = hw_fence_utils_set_power_vote(hw_fence_drv_data, enable);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Failed to vote for SOCCP state:%d\n\0".as_ptr()) as *const u8), ((b"synx_hwfence_enable_resources\0".as_ptr()) as *const u8), (521 as i32), core::ptr::null_mut::<core::ffi::c_void>(), ((enable) as i32)) };
    }
    return hw_fence_interop_to_synx_status(ret);
}

