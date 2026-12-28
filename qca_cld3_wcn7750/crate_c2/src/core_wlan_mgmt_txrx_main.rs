// ===========================================================================
// LAYER 1: Module Core Logic — wlan_mgmt_txrx_main
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/mgmt_txrx/core/src/wlan_mgmt_txrx_main.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 31
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mgmt_txrx_desc_pool_init(mut mgmt_txrx_pdev_ctx: *mut mgmt_txrx_priv_pdev_context) -> u32 {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut i: u32 = 0 as u32;
    let mut pdev_id: u8 = 0 as u8;
    let mut psoc_id: u8 = 0 as u8;
    pdev = (*(mgmt_txrx_pdev_ctx)).pdev;
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev context passed is NULL\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_desc_pool_init\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc context in pdev is NULL\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_desc_pool_init\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    pdev_id = wlan_objmgr_pdev_get_pdev_id(pdev);
    psoc_id = wlan_psoc_get_id(psoc);
    __qdf_trace_noop((((75 as i32)) as u32), ((b"mgmt_txrx ctx: %pK pdev: %pK pdev_id: %d psoc_id: %d mgmt desc pool size %d\0".as_ptr()) as *const u8), mgmt_txrx_pdev_ctx, pdev, ((pdev_id) as i32), ((psoc_id) as i32), (64 as i32));
    ((*(mgmt_txrx_pdev_ctx)).mgmt_desc_pool).pool = ((__qdf_mem_malloc((4608 as u64), ((b"wlan_mgmt_txrx_desc_pool_init\0".as_ptr()) as *const u8), (((64 as i32)) as u32))) as *mut mgmt_txrx_desc_elem_t);
    if (!(!(((*(mgmt_txrx_pdev_ctx)).mgmt_desc_pool).pool).is_null())) {
        return (((2 as i32)) as u32);
    }
    qdf_list_create((((&raw mut ((*(mgmt_txrx_pdev_ctx)).mgmt_desc_pool).free_list)) as *mut qdf_list_s), (((64 as i32)) as u32));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((64 as i32)) as u32)))) { break '__kf_loop_1; }
            ((*(((*(mgmt_txrx_pdev_ctx)).mgmt_desc_pool).pool).wrapping_offset((i) as isize))).desc_id = i;
            ((*(((*(mgmt_txrx_pdev_ctx)).mgmt_desc_pool).pool).wrapping_offset((i) as isize))).in_use = ((0 as i32)) != 0;
            qdf_list_insert_front((((&raw mut ((*(mgmt_txrx_pdev_ctx)).mgmt_desc_pool).free_list)) as *mut qdf_list_s), (((&raw mut ((*(((*(mgmt_txrx_pdev_ctx)).mgmt_desc_pool).pool).wrapping_offset((i) as isize))).entry)) as *mut list_head));
        }
    }
    qdf_spinlock_create((((&raw mut ((*(mgmt_txrx_pdev_ctx)).mgmt_desc_pool).desc_pool_lock)) as *mut qdf_spinlock), ((b"wlan_mgmt_txrx_desc_pool_init\0".as_ptr()) as *const u8), (81 as i32));
    __qdf_trace_noop((((75 as i32)) as u32), ((b"exit pdev_id:%d psoc_id:%d\0".as_ptr()) as *const u8), ((pdev_id) as i32), ((psoc_id) as i32));
    return (0 as u32);
}

// source line 88
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mgmt_txrx_desc_pool_deinit(mut mgmt_txrx_pdev_ctx: *mut mgmt_txrx_priv_pdev_context) {
    let mut i: u32 = 0 as u32;
    let mut pool_size: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    if (!(!(((*(mgmt_txrx_pdev_ctx)).mgmt_desc_pool).pool).is_null())) {
        qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Empty mgmt descriptor pool\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_desc_pool_deinit\0".as_ptr()) as *const u8));
        {
            {
                { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"0\0".as_ptr()) as *mut u8), ((b"wlan_mgmt_txrx_desc_pool_deinit\0".as_ptr()) as *const u8), ((b"cmn/umac/cmn_services/mgmt_txrx/core/src/wlan_mgmt_txrx_main.c\0".as_ptr()) as *mut u8), (97 as i32)) };
                dump_stack();
                {
                    {
                    }
                }
            }
        }
        return;
    }
    pool_size = (((*(mgmt_txrx_pdev_ctx)).mgmt_desc_pool).free_list).max_size;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (pool_size))) { break '__kf_loop_1; }
            status = qdf_list_remove_node((((&raw mut ((*(mgmt_txrx_pdev_ctx)).mgmt_desc_pool).free_list)) as *mut qdf_list_s), (((&raw mut ((*(((*(mgmt_txrx_pdev_ctx)).mgmt_desc_pool).pool).wrapping_offset((i) as isize))).entry)) as *mut list_head));
            if ((status) != ((0 as u32))) {
                qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get mgmt desc from freelist, desc id: %d: status %d\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_desc_pool_deinit\0".as_ptr()) as *const u8), i, status);
            }
        }
    }
    qdf_list_destroy((((&raw mut ((*(mgmt_txrx_pdev_ctx)).mgmt_desc_pool).free_list)) as *mut qdf_list_s));
    __qdf_mem_free(((((*(mgmt_txrx_pdev_ctx)).mgmt_desc_pool).pool) as *mut core::ffi::c_void));
    ((*(mgmt_txrx_pdev_ctx)).mgmt_desc_pool).pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mgmt_txrx_desc_elem_t);
    qdf_spinlock_destroy((((&raw mut ((*(mgmt_txrx_pdev_ctx)).mgmt_desc_pool).desc_pool_lock)) as *mut qdf_spinlock));
}

// source line 120
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mgmt_txrx_desc_get(mut mgmt_txrx_pdev_ctx: *mut mgmt_txrx_priv_pdev_context) -> *mut mgmt_txrx_desc_elem_t {
    let mut status: u32 = 0 as u32;
    let mut desc_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut mgmt_txrx_desc: *mut mgmt_txrx_desc_elem_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mgmt_txrx_desc_elem_t);
    qdf_spin_lock_bh((((&raw mut ((*(mgmt_txrx_pdev_ctx)).mgmt_desc_pool).desc_pool_lock)) as *mut qdf_spinlock), ((b"wlan_mgmt_txrx_desc_get\0".as_ptr()) as *const u8));
    if ((qdf_list_peek_front((((&raw mut ((*(mgmt_txrx_pdev_ctx)).mgmt_desc_pool).free_list)) as *mut qdf_list_s), (((&raw mut (desc_node))) as *mut *mut list_head))) != ((0 as u32))) {
        qdf_spin_unlock_bh((((&raw mut ((*(mgmt_txrx_pdev_ctx)).mgmt_desc_pool).desc_pool_lock)) as *mut qdf_spinlock));
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Descriptor freelist empty for mgmt_txrx_ctx %pK\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_desc_get\0".as_ptr()) as *const u8), mgmt_txrx_pdev_ctx);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut mgmt_txrx_desc_elem_t);
    }
    status = qdf_list_remove_node((((&raw mut ((*(mgmt_txrx_pdev_ctx)).mgmt_desc_pool).free_list)) as *mut qdf_list_s), desc_node);
    if ((status) != ((0 as u32))) {
        qdf_spin_unlock_bh((((&raw mut ((*(mgmt_txrx_pdev_ctx)).mgmt_desc_pool).desc_pool_lock)) as *mut qdf_spinlock));
        qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get descriptor from list: status %d\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_desc_get\0".as_ptr()) as *const u8), status);
        {
            {
                { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"0\0".as_ptr()) as *mut u8), ((b"wlan_mgmt_txrx_desc_get\0".as_ptr()) as *const u8), ((b"cmn/umac/cmn_services/mgmt_txrx/core/src/wlan_mgmt_txrx_main.c\0".as_ptr()) as *mut u8), (146 as i32)) };
                dump_stack();
                {
                    {
                    }
                }
            }
        }
    }
    mgmt_txrx_desc = { {
}
(((((((desc_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut mgmt_txrx_desc_elem_t) };
    (*(mgmt_txrx_desc)).in_use = ((1 as i32)) != 0;
    qdf_spin_unlock_bh((((&raw mut ((*(mgmt_txrx_pdev_ctx)).mgmt_desc_pool).desc_pool_lock)) as *mut qdf_spinlock));
    qdf_wake_lock_timeout_acquire((((&raw mut (*(mgmt_txrx_pdev_ctx)).wakelock_tx_cmp)) as *mut qdf_wake_lock), (((300 as i32)) as u32));
    qdf_runtime_pm_prevent_suspend((((&raw mut (*(mgmt_txrx_pdev_ctx)).wakelock_tx_runtime_cmp)) as *mut qdf_runtime_lock));
    return mgmt_txrx_desc;
}

// source line 166
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mgmt_txrx_desc_put(mut mgmt_txrx_pdev_ctx: *mut mgmt_txrx_priv_pdev_context, mut desc_id: u32) {
    let mut desc: *mut mgmt_txrx_desc_elem_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mgmt_txrx_desc_elem_t);
    let mut release_wakelock: bool = ((0 as i32)) != 0;
    desc = ((((((*(mgmt_txrx_pdev_ctx)).mgmt_desc_pool).pool).wrapping_offset((desc_id) as isize))) as *mut mgmt_txrx_desc_elem_t);
    qdf_spin_lock_bh((((&raw mut ((*(mgmt_txrx_pdev_ctx)).mgmt_desc_pool).desc_pool_lock)) as *mut qdf_spinlock), ((b"wlan_mgmt_txrx_desc_put\0".as_ptr()) as *const u8));
    if (!((*(desc)).in_use)) {
        qdf_spin_unlock_bh((((&raw mut ((*(mgmt_txrx_pdev_ctx)).mgmt_desc_pool).desc_pool_lock)) as *mut qdf_spinlock));
        qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: desc %d is freed\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_desc_put\0".as_ptr()) as *const u8), desc_id);
        return;
    }
    (*(desc)).in_use = ((0 as i32)) != 0;
    (*(desc)).context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (*(desc)).peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    (*(desc)).nbuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    (*(desc)).tx_dwnld_cmpl_cb = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff, bool) -> u32>::None);
    (*(desc)).tx_ota_cmpl_cb = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff, u32, *mut core::ffi::c_void) -> u32>::None);
    (*(desc)).vdev_id = (((255 as i32)) as u8);
    qdf_list_insert_front((((&raw mut ((*(mgmt_txrx_pdev_ctx)).mgmt_desc_pool).free_list)) as *mut qdf_list_s), (((&raw mut (*(desc)).entry)) as *mut list_head));
    if (((((*(mgmt_txrx_pdev_ctx)).mgmt_desc_pool).free_list).count) == ((((*(mgmt_txrx_pdev_ctx)).mgmt_desc_pool).free_list).max_size)) {
        release_wakelock = ((1 as i32)) != 0;
    }
    qdf_spin_unlock_bh((((&raw mut ((*(mgmt_txrx_pdev_ctx)).mgmt_desc_pool).desc_pool_lock)) as *mut qdf_spinlock));
    if release_wakelock {
        qdf_runtime_pm_allow_suspend((((&raw mut (*(mgmt_txrx_pdev_ctx)).wakelock_tx_runtime_cmp)) as *mut qdf_runtime_lock));
        qdf_wake_lock_release((((&raw mut (*(mgmt_txrx_pdev_ctx)).wakelock_tx_cmp)) as *mut qdf_wake_lock), (0 as u32));
    }
}

// source line 235
#[unsafe(no_mangle)]
pub unsafe extern "C" fn iot_sim_mgmt_tx_update(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut buf: *mut sk_buff) -> u32 {
    return (0 as u32);
}

