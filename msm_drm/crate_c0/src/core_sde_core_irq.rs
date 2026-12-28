// ===========================================================================
// LAYER 1: Module Core Logic — sde_core_irq
// Source: qcom/opensource/display-drivers/msm/sde/sde_core_irq.c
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
    pub static sde_debugfs_core_irq_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(sde_debugfs_core_irq_open);
__init.release = Some(single_release);
__init.read = Some(seq_read);
__init.llseek = Some(seq_lseek);
__init } };
    pub static mut sde_core_irq_chip: irq_chip = unsafe { { let mut __init: irq_chip = core::mem::zeroed();
__init.name = ((b"sde\0".as_ptr()) as *const u8);
__init.irq_mask = Some(sde_core_irq_mask);
__init.irq_unmask = Some(sde_core_irq_unmask);
__init } };
    pub static sde_core_irqdomain_ops: irq_domain_ops = unsafe { { let mut __init: irq_domain_ops = core::mem::zeroed();
__init.map = Some(sde_core_irqdomain_map);
__init.xlate = Some(irq_domain_xlate_onecell);
__init } };
}
use __globals::sde_debugfs_core_irq_fops;
use __globals::sde_core_irq_chip;
use __globals::sde_core_irqdomain_ops;

// source line 22
unsafe extern "C" fn sde_core_irq_callback_handler(mut arg: *mut core::ffi::c_void, mut irq_idx: i32) {
    let mut sde_kms: *mut sde_kms = ((arg) as *mut sde_kms);
    let mut irq_obj: *mut sde_irq = (((&raw mut (*(sde_kms)).irq_obj)) as *mut sde_irq);
    let mut cb: *mut sde_irq_callback = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_irq_callback);
    let mut irq_flags: u64 = 0 as u64;
    let mut cb_tbl_error: bool = ((0 as i32)) != 0;
    let mut enable_counts: i32 = (0 as i32);
    (0 as i32);
    {
        {
            (1 as i32);
            irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut ((*(sde_kms)).irq_obj).cb_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if (list_empty((((((((*(irq_obj)).irq_cb_tbl).wrapping_offset((irq_idx) as isize))) as *mut list_head)) as *const list_head))) != 0 {
        cb_tbl_error = ((1 as i32)) != 0;
        enable_counts = atomic_read(((((((((*(sde_kms)).irq_obj).enable_counts).wrapping_offset((irq_idx) as isize))) as *mut atomic_t)) as *const atomic_t));
    }
    atomic_inc((((((*(irq_obj)).irq_counts).wrapping_offset((irq_idx) as isize))) as *mut atomic_t));
    {
        cb = { {
}
((((((((*((((((*(irq_obj)).irq_cb_tbl).wrapping_offset((irq_idx) as isize))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_irq_callback) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut sde_irq_callback = { {
}
(((((((((*(cb)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_irq_callback) }; cb = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(cb)).list)) as *mut list_head)) as *const list_head), (((((((*(irq_obj)).irq_cb_tbl).wrapping_offset((irq_idx) as isize))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((*(cb)).func).is_some() {
                (((*(cb)).func).unwrap_unchecked())((*(cb)).arg, irq_idx);
            }
        }
    }
    spin_unlock_irqrestore((((&raw mut ((*(sde_kms)).irq_obj).cb_lock)) as *mut spinlock), irq_flags);
    if cb_tbl_error {
        if (!((enable_counts) != 0)) {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"irq has no callback, idx %d enables %d\n\0".as_ptr()) as *const u8), irq_idx, enable_counts);
                } else {
                    (0 as i32);
                }
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_core_irq_callback_handler\0".as_ptr()) as *const u8), (62 as i32), (2 as i32), irq_idx, enable_counts, (3235823343 as u32));
        } else {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]irq has no callback, idx %d enables %d\n\0".as_ptr()) as *const u8), ((b"sde_core_irq_callback_handler\0".as_ptr()) as *const u8), (65 as i32), irq_idx, enable_counts) };
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_core_irq_callback_handler\0".as_ptr()) as *const u8), (66 as i32), (2 as i32), irq_idx, enable_counts, (60333 as i32), (3235823343 as u32));
        }
    }
    ((((*((*(sde_kms)).hw_intr)).ops).clear_intr_status_nolock).unwrap_unchecked())((*(sde_kms)).hw_intr, irq_idx);
}

// source line 80
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_core_irq_idx_lookup(mut sde_kms: *mut sde_kms, mut intr_type: u32, mut instance_idx: u32) -> i32 {
    if (((((!(!(sde_kms).is_null()))) || ((!(!((*(sde_kms)).hw_intr).is_null()))))) || ((!((((*((*(sde_kms)).hw_intr)).ops).irq_idx_lookup).is_some())))) {
        return ((22 as i32)).wrapping_neg();
    }
    return ((((*((*(sde_kms)).hw_intr)).ops).irq_idx_lookup).unwrap_unchecked())((*(sde_kms)).hw_intr, intr_type, instance_idx);
}

// source line 97
unsafe extern "C" fn _sde_core_irq_enable(mut sde_kms: *mut sde_kms, mut irq_idx: i32) -> i32 {
    let mut irq_flags: u64 = 0 as u64;
    let mut ret: i32 = (0 as i32);
    if (((((((!(!(sde_kms).is_null()))) || ((!(!((*(sde_kms)).hw_intr).is_null()))))) || ((!(!(((*(sde_kms)).irq_obj).enable_counts).is_null()))))) || ((!(!(((*(sde_kms)).irq_obj).irq_counts).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params\n\0".as_ptr()) as *const u8), ((b"_sde_core_irq_enable\0".as_ptr()) as *const u8), (105 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((irq_idx) < ((0 as i32)))) || (((((irq_idx) as u32)) >= ((*((*(sde_kms)).hw_intr)).sde_irq_map_size)))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid IRQ index: [%d]\n\0".as_ptr()) as *const u8), ((b"_sde_core_irq_enable\0".as_ptr()) as *const u8), (110 as i32), irq_idx) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"irq_idx=%d enable_count=%d\n\0".as_ptr()) as *const u8), irq_idx, atomic_read(((((((((*(sde_kms)).irq_obj).enable_counts).wrapping_offset((irq_idx) as isize))) as *mut atomic_t)) as *const atomic_t)));
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_core_irq_enable\0".as_ptr()) as *const u8), (118 as i32), ((-1i128) as i32), irq_idx, atomic_read(((((((((*(sde_kms)).irq_obj).enable_counts).wrapping_offset((irq_idx) as isize))) as *mut atomic_t)) as *const atomic_t)), (3235823343 as u32));
    if ((atomic_inc_return(((((((*(sde_kms)).irq_obj).enable_counts).wrapping_offset((irq_idx) as isize))) as *mut atomic_t))) == ((1 as i32))) {
        {
            {
                (1 as i32);
                irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut ((*(sde_kms)).irq_obj).cb_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        if (list_empty(((((((((*(sde_kms)).irq_obj).irq_cb_tbl).wrapping_offset((irq_idx) as isize))) as *mut list_head)) as *const list_head))) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enabling irq_idx=%d with no callback\n\0".as_ptr()) as *const u8), ((b"_sde_core_irq_enable\0".as_ptr()) as *const u8), (125 as i32), irq_idx) };
        }
        spin_unlock_irqrestore((((&raw mut ((*(sde_kms)).irq_obj).cb_lock)) as *mut spinlock), irq_flags);
        {
            {
                (1 as i32);
                irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*((*(sde_kms)).hw_intr)).irq_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        ret = ((((*((*(sde_kms)).hw_intr)).ops).enable_irq_nolock).unwrap_unchecked())((*(sde_kms)).hw_intr, irq_idx);
        spin_unlock_irqrestore((((&raw mut (*((*(sde_kms)).hw_intr)).irq_lock)) as *mut spinlock), irq_flags);
    }
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Fail to enable IRQ for irq_idx:%d\n\0".as_ptr()) as *const u8), ((b"_sde_core_irq_enable\0".as_ptr()) as *const u8), (135 as i32), irq_idx) };
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"irq_idx=%d ret=%d\n\0".as_ptr()) as *const u8), irq_idx, ret);
        } else {
            (0 as i32);
        }
    }
    return ret;
}

// source line 142
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_core_irq_enable(mut sde_kms: *mut sde_kms, mut irq_idxs: *mut i32, mut irq_count: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = (0 as i32);
    if (((((!(!(sde_kms).is_null()))) || ((!(!(irq_idxs).is_null()))))) || ((!((irq_count) != 0)))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params\n\0".as_ptr()) as *const u8), ((b"sde_core_irq_enable\0".as_ptr()) as *const u8), (147 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < (irq_count))) && ((!((ret) != 0))))) { break '__kf_loop_1; }
            ret = _sde_core_irq_enable(sde_kms, (*(irq_idxs).wrapping_offset((i) as isize)));
        }
    }
    return ret;
}

// source line 162
unsafe extern "C" fn _sde_core_irq_disable(mut sde_kms: *mut sde_kms, mut irq_idx: i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut irq_flags: u64 = 0 as u64;
    if (((((!(!(sde_kms).is_null()))) || ((!(!((*(sde_kms)).hw_intr).is_null()))))) || ((!(!(((*(sde_kms)).irq_obj).enable_counts).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params\n\0".as_ptr()) as *const u8), ((b"_sde_core_irq_disable\0".as_ptr()) as *const u8), (168 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((irq_idx) < ((0 as i32)))) || (((((irq_idx) as u32)) >= ((*((*(sde_kms)).hw_intr)).sde_irq_map_size)))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid IRQ index: [%d]\n\0".as_ptr()) as *const u8), ((b"_sde_core_irq_disable\0".as_ptr()) as *const u8), (173 as i32), irq_idx) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"irq_idx=%d enable_count=%d\n\0".as_ptr()) as *const u8), irq_idx, atomic_read(((((((((*(sde_kms)).irq_obj).enable_counts).wrapping_offset((irq_idx) as isize))) as *mut atomic_t)) as *const atomic_t)));
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_core_irq_disable\0".as_ptr()) as *const u8), (181 as i32), ((-1i128) as i32), irq_idx, atomic_read(((((((((*(sde_kms)).irq_obj).enable_counts).wrapping_offset((irq_idx) as isize))) as *mut atomic_t)) as *const atomic_t)), (3235823343 as u32));
    {
        {
            (1 as i32);
            irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*((*(sde_kms)).hw_intr)).irq_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if (((((atomic_add_unless(((((((*(sde_kms)).irq_obj).enable_counts).wrapping_offset((irq_idx) as isize))) as *mut atomic_t), ((1 as i32)).wrapping_neg(), (0 as i32))) as i32)) != 0) && (((atomic_read(((((((((*(sde_kms)).irq_obj).enable_counts).wrapping_offset((irq_idx) as isize))) as *mut atomic_t)) as *const atomic_t))) == ((0 as i32))))) {
        ret = ((((*((*(sde_kms)).hw_intr)).ops).disable_irq_nolock).unwrap_unchecked())((*(sde_kms)).hw_intr, irq_idx);
    }
    spin_unlock_irqrestore((((&raw mut (*((*(sde_kms)).hw_intr)).irq_lock)) as *mut spinlock), irq_flags);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Fail to disable IRQ for irq_idx:%d\n\0".as_ptr()) as *const u8), ((b"_sde_core_irq_disable\0".as_ptr()) as *const u8), (191 as i32), irq_idx) };
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"irq_idx=%d ret=%d\n\0".as_ptr()) as *const u8), irq_idx, ret);
        } else {
            (0 as i32);
        }
    }
    return ret;
}

// source line 197
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_core_irq_disable(mut sde_kms: *mut sde_kms, mut irq_idxs: *mut i32, mut irq_count: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = (0 as i32);
    if (((((!(!(sde_kms).is_null()))) || ((!(!(irq_idxs).is_null()))))) || ((!((irq_count) != 0)))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params\n\0".as_ptr()) as *const u8), ((b"sde_core_irq_disable\0".as_ptr()) as *const u8), (202 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < (irq_count))) && ((!((ret) != 0))))) { break '__kf_loop_1; }
            ret = _sde_core_irq_disable(sde_kms, (*(irq_idxs).wrapping_offset((i) as isize)));
        }
    }
    return ret;
}

// source line 218
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_core_irq_disable_nolock(mut sde_kms: *mut sde_kms, mut irq_idx: i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((((!(!(sde_kms).is_null()))) || ((!(!((*(sde_kms)).hw_intr).is_null()))))) || ((!(!(((*(sde_kms)).irq_obj).enable_counts).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params\n\0".as_ptr()) as *const u8), ((b"sde_core_irq_disable_nolock\0".as_ptr()) as *const u8), (223 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((irq_idx) < ((0 as i32)))) || (((((irq_idx) as u32)) >= ((*((*(sde_kms)).hw_intr)).sde_irq_map_size)))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid IRQ index: [%d]\n\0".as_ptr()) as *const u8), ((b"sde_core_irq_disable_nolock\0".as_ptr()) as *const u8), (228 as i32), irq_idx) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"irq_idx=%d enable_count=%d\n\0".as_ptr()) as *const u8), irq_idx, atomic_read(((((((((*(sde_kms)).irq_obj).enable_counts).wrapping_offset((irq_idx) as isize))) as *mut atomic_t)) as *const atomic_t)));
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_core_irq_disable_nolock\0".as_ptr()) as *const u8), (236 as i32), ((-1i128) as i32), irq_idx, atomic_read(((((((((*(sde_kms)).irq_obj).enable_counts).wrapping_offset((irq_idx) as isize))) as *mut atomic_t)) as *const atomic_t)), (3235823343 as u32));
    if ((atomic_dec_return(((((((*(sde_kms)).irq_obj).enable_counts).wrapping_offset((irq_idx) as isize))) as *mut atomic_t))) == ((0 as i32))) {
        ret = ((((*((*(sde_kms)).hw_intr)).ops).disable_irq_nolock).unwrap_unchecked())((*(sde_kms)).hw_intr, irq_idx);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Fail to disable IRQ for irq_idx:%d\n\0".as_ptr()) as *const u8), ((b"sde_core_irq_disable_nolock\0".as_ptr()) as *const u8), (243 as i32), irq_idx) };
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"irq_idx=%d ret=%d\n\0".as_ptr()) as *const u8), irq_idx, ret);
            } else {
                (0 as i32);
            }
        }
    }
    return ret;
}

// source line 250
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_core_irq_read(mut sde_kms: *mut sde_kms, mut irq_idx: i32, mut clear: bool) -> u32 {
    if (((((!(!(sde_kms).is_null()))) || ((!(!((*(sde_kms)).hw_intr).is_null()))))) || ((!((((*((*(sde_kms)).hw_intr)).ops).get_interrupt_status).is_some())))) {
        return (0 as u32);
    }
    if ((irq_idx) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][%pS] invalid irq_idx=%d\n\0".as_ptr()) as *const u8), ((b"sde_core_irq_read\0".as_ptr()) as *const u8), (258 as i32), core::ptr::null_mut::<core::ffi::c_void>(), irq_idx) };
        return (0 as u32);
    }
    return ((((*((*(sde_kms)).hw_intr)).ops).get_interrupt_status).unwrap_unchecked())((*(sde_kms)).hw_intr, irq_idx, clear);
}

// source line 266
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_core_irq_register_callback(mut sde_kms: *mut sde_kms, mut irq_idx: i32, mut register_irq_cb: *mut sde_irq_callback) -> i32 {
    let mut irq_flags: u64 = 0 as u64;
    if (((!(!(sde_kms).is_null()))) || ((!(!(((*(sde_kms)).irq_obj).irq_cb_tbl).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params\n\0".as_ptr()) as *const u8), ((b"sde_core_irq_register_callback\0".as_ptr()) as *const u8), (272 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(!(register_irq_cb).is_null()))) || ((!(((*(register_irq_cb)).func).is_some())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid irq_cb:%d func:%d\n\0".as_ptr()) as *const u8), ((b"sde_core_irq_register_callback\0".as_ptr()) as *const u8), (280 as i32), ((((register_irq_cb) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_irq_callback)))) as i32), (if !(register_irq_cb).is_null() { ((((((match ((*(register_irq_cb)).func) { Some(__f) => __f as usize, None => 0usize }) as u64)) != ((0 as u64)))) as i32) } else { ((1 as i32)).wrapping_neg() })) };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((irq_idx) < ((0 as i32)))) || (((((irq_idx) as u32)) >= ((*((*(sde_kms)).hw_intr)).sde_irq_map_size)))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid IRQ index: [%d]\n\0".as_ptr()) as *const u8), ((b"sde_core_irq_register_callback\0".as_ptr()) as *const u8), (285 as i32), irq_idx) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[%pS] irq_idx=%d\n\0".as_ptr()) as *const u8), core::ptr::null_mut::<core::ffi::c_void>(), irq_idx);
        } else {
            (0 as i32);
        }
    }
    {
        {
            (1 as i32);
            irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut ((*(sde_kms)).irq_obj).cb_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_core_irq_register_callback\0".as_ptr()) as *const u8), (292 as i32), ((-1i128) as i32), irq_idx, register_irq_cb, (3235823343 as u32));
    list_del_init((((&raw mut (*(register_irq_cb)).list)) as *mut list_head));
    list_add_tail((((&raw mut (*(register_irq_cb)).list)) as *mut list_head), ((((((*(sde_kms)).irq_obj).irq_cb_tbl).wrapping_offset((irq_idx) as isize))) as *mut list_head));
    spin_unlock_irqrestore((((&raw mut ((*(sde_kms)).irq_obj).cb_lock)) as *mut spinlock), irq_flags);
    return (0 as i32);
}

// source line 301
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_core_irq_unregister_callback(mut sde_kms: *mut sde_kms, mut irq_idx: i32, mut register_irq_cb: *mut sde_irq_callback) -> i32 {
    let mut irq_flags: u64 = 0 as u64;
    if (((!(!(sde_kms).is_null()))) || ((!(!(((*(sde_kms)).irq_obj).irq_cb_tbl).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params\n\0".as_ptr()) as *const u8), ((b"sde_core_irq_unregister_callback\0".as_ptr()) as *const u8), (307 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(!(register_irq_cb).is_null()))) || ((!(((*(register_irq_cb)).func).is_some())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid irq_cb:%d func:%d\n\0".as_ptr()) as *const u8), ((b"sde_core_irq_unregister_callback\0".as_ptr()) as *const u8), (315 as i32), ((((register_irq_cb) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_irq_callback)))) as i32), (if !(register_irq_cb).is_null() { ((((((match ((*(register_irq_cb)).func) { Some(__f) => __f as usize, None => 0usize }) as u64)) != ((0 as u64)))) as i32) } else { ((1 as i32)).wrapping_neg() })) };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((irq_idx) < ((0 as i32)))) || (((((irq_idx) as u32)) >= ((*((*(sde_kms)).hw_intr)).sde_irq_map_size)))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid IRQ index: [%d]\n\0".as_ptr()) as *const u8), ((b"sde_core_irq_unregister_callback\0".as_ptr()) as *const u8), (320 as i32), irq_idx) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[%pS] irq_idx=%d\n\0".as_ptr()) as *const u8), core::ptr::null_mut::<core::ffi::c_void>(), irq_idx);
        } else {
            (0 as i32);
        }
    }
    {
        {
            (1 as i32);
            irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut ((*(sde_kms)).irq_obj).cb_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_core_irq_unregister_callback\0".as_ptr()) as *const u8), (327 as i32), ((-1i128) as i32), irq_idx, register_irq_cb, (3235823343 as u32));
    list_del_init((((&raw mut (*(register_irq_cb)).list)) as *mut list_head));
    if (((list_empty(((((((((*(sde_kms)).irq_obj).irq_cb_tbl).wrapping_offset((irq_idx) as isize))) as *mut list_head)) as *const list_head))) != 0) && ((atomic_read(((((((((*(sde_kms)).irq_obj).enable_counts).wrapping_offset((irq_idx) as isize))) as *mut atomic_t)) as *const atomic_t))) != 0)) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]irq_idx=%d enabled with no callback\n\0".as_ptr()) as *const u8), ((b"sde_core_irq_unregister_callback\0".as_ptr()) as *const u8), (332 as i32), irq_idx) };
    }
    spin_unlock_irqrestore((((&raw mut ((*(sde_kms)).irq_obj).cb_lock)) as *mut spinlock), irq_flags);
    return (0 as i32);
}

// source line 338
unsafe extern "C" fn sde_clear_all_irqs(mut sde_kms: *mut sde_kms) {
    if (((((!(!(sde_kms).is_null()))) || ((!(!((*(sde_kms)).hw_intr).is_null()))))) || ((!((((*((*(sde_kms)).hw_intr)).ops).clear_all_irqs).is_some())))) {
        return;
    }
    ((((*((*(sde_kms)).hw_intr)).ops).clear_all_irqs).unwrap_unchecked())((*(sde_kms)).hw_intr);
}

// source line 347
unsafe extern "C" fn sde_disable_all_irqs(mut sde_kms: *mut sde_kms) {
    if (((((!(!(sde_kms).is_null()))) || ((!(!((*(sde_kms)).hw_intr).is_null()))))) || ((!((((*((*(sde_kms)).hw_intr)).ops).disable_all_irqs).is_some())))) {
        return;
    }
    ((((*((*(sde_kms)).hw_intr)).ops).disable_all_irqs).unwrap_unchecked())((*(sde_kms)).hw_intr);
}

// source line 370
unsafe extern "C" fn sde_debugfs_core_irq_show(mut s: *mut seq_file, mut v: *mut core::ffi::c_void) -> i32 {
    let mut irq_obj: *mut sde_irq = (((*(s)).private) as *mut sde_irq);
    let mut cb: *mut sde_irq_callback = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_irq_callback);
    let mut irq_flags: u64 = 0 as u64;
    let mut i: i32 = 0 as i32;
    let mut irq_count: i32 = 0 as i32;
    let mut enable_count: i32 = 0 as i32;
    let mut cb_count: i32 = 0 as i32;
    if (((((!(!(irq_obj).is_null()))) || ((!(!((*(irq_obj)).enable_counts).is_null()))))) || ((!(!((*(irq_obj)).irq_cb_tbl).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid parameters\n\0".as_ptr()) as *const u8), ((b"sde_debugfs_core_irq_show\0".as_ptr()) as *const u8), (378 as i32)) };
        return (0 as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(irq_obj)).total_irqs))) { break '__kf_loop_1; }
            {
                {
                    (1 as i32);
                    irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(irq_obj)).cb_lock)) as *mut spinlock)));
                }
                {
                }
                {
                }
            }
            cb_count = (0 as i32);
            irq_count = atomic_read((((((((*(irq_obj)).irq_counts).wrapping_offset((i) as isize))) as *mut atomic_t)) as *const atomic_t));
            enable_count = atomic_read((((((((*(irq_obj)).enable_counts).wrapping_offset((i) as isize))) as *mut atomic_t)) as *const atomic_t));
            {
                cb = { {
}
((((((((*((((((*(irq_obj)).irq_cb_tbl).wrapping_offset((i) as isize))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_irq_callback) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut sde_irq_callback = { {
}
(((((((((*(cb)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_irq_callback) }; cb = __v; __v }; }
                    if !((!((list_is_head((((((&raw mut (*(cb)).list)) as *mut list_head)) as *const list_head), (((((((*(irq_obj)).irq_cb_tbl).wrapping_offset((i) as isize))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                    { let __old = cb_count; let __nv = (__old).wrapping_add(1); cb_count = __nv; __old };
                }
            }
            spin_unlock_irqrestore((((&raw mut (*(irq_obj)).cb_lock)) as *mut spinlock), irq_flags);
            if (((((irq_count) != 0) || ((enable_count) != 0))) || ((cb_count) != 0)) {
                seq_printf(s, ((b"idx:%d irq:%d enable:%d cb:%d\n\0".as_ptr()) as *const u8), i, irq_count, enable_count, cb_count);
            }
        }
    }
    return (0 as i32);
}

// source line 4
unsafe extern "C" fn sde_debugfs_core_irq_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    return single_open(file, Some(sde_debugfs_core_irq_show), (*(inode)).i_private);
}

// source line 401
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_debugfs_core_irq_init(mut sde_kms: *mut sde_kms, mut parent: *mut dentry) -> i32 {
    ((*(sde_kms)).irq_obj).debugfs_file = debugfs_create_file_full(((b"core_irq\0".as_ptr()) as *const u8), (((256 as i32)) as u16), parent, (((((&raw mut (*(sde_kms)).irq_obj)) as *mut sde_irq)) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (sde_debugfs_core_irq_fops))) as *const file_operations));
    return (0 as i32);
}

// source line 411
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_debugfs_core_irq_destroy(mut sde_kms: *mut sde_kms) {
    debugfs_remove(((*(sde_kms)).irq_obj).debugfs_file);
    ((*(sde_kms)).irq_obj).debugfs_file = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
}

// source line 429
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_core_irq_preinstall(mut sde_kms: *mut sde_kms) {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    if (((!(!(sde_kms).is_null()))) || ((!(!((*(sde_kms)).dev).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid sde_kms or dev\n\0".as_ptr()) as *const u8), ((b"sde_core_irq_preinstall\0".as_ptr()) as *const u8), (435 as i32)) };
        return;
    }
    if (!(sde_in_trusted_vm(((sde_kms) as *const sde_kms)))) {
        rc = pm_runtime_resume_and_get((*((*(sde_kms)).dev)).dev);
        if ((rc) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to enable power resource %d\n\0".as_ptr()) as *const u8), ((b"sde_core_irq_preinstall\0".as_ptr()) as *const u8), (442 as i32), rc) };
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_core_irq_preinstall\0".as_ptr()) as *const u8), (443 as i32), ((-1i128) as i32), rc, (60333 as i32), (3235823343 as u32));
            return;
        }
        sde_clear_all_irqs(sde_kms);
        sde_disable_all_irqs(sde_kms);
        pm_runtime_put_sync((*((*(sde_kms)).dev)).dev);
    }
    {
        spinlock_check((((&raw mut ((*(sde_kms)).irq_obj).cb_lock)) as *mut spinlock));
        (*((((&raw mut ((*(sde_kms)).irq_obj).cb_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    ((*(sde_kms)).irq_obj).total_irqs = (*((*(sde_kms)).hw_intr)).sde_irq_map_size;
    ((*(sde_kms)).irq_obj).irq_cb_tbl = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(((((*(sde_kms)).irq_obj).total_irqs) as u64), (16u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(((((*(sde_kms)).irq_obj).total_irqs) as u64), (16u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut list_head);
    ((*(sde_kms)).irq_obj).enable_counts = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(((((*(sde_kms)).irq_obj).total_irqs) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(((((*(sde_kms)).irq_obj).total_irqs) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut atomic_t);
    ((*(sde_kms)).irq_obj).irq_counts = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(((((*(sde_kms)).irq_obj).total_irqs) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(((((*(sde_kms)).irq_obj).total_irqs) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut atomic_t);
    if (((((!(!(((*(sde_kms)).irq_obj).irq_cb_tbl).is_null()))) || ((!(!(((*(sde_kms)).irq_obj).enable_counts).is_null()))))) || ((!(!(((*(sde_kms)).irq_obj).irq_counts).is_null())))) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (((*(sde_kms)).irq_obj).total_irqs))) { break '__kf_loop_1; }
            if !(((*(sde_kms)).irq_obj).irq_cb_tbl).is_null() {
                INIT_LIST_HEAD(((((((*(sde_kms)).irq_obj).irq_cb_tbl).wrapping_offset((i) as isize))) as *mut list_head));
            }
            if !(((*(sde_kms)).irq_obj).enable_counts).is_null() {
                atomic_set(((((((*(sde_kms)).irq_obj).enable_counts).wrapping_offset((i) as isize))) as *mut atomic_t), (0 as i32));
            }
            if !(((*(sde_kms)).irq_obj).irq_counts).is_null() {
                atomic_set(((((((*(sde_kms)).irq_obj).irq_counts).wrapping_offset((i) as isize))) as *mut atomic_t), (0 as i32));
            }
        }
    }
}

// source line 477
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_core_irq_postinstall(mut sde_kms: *mut sde_kms) -> i32 {
    return (0 as i32);
}

// source line 482
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_core_irq_uninstall(mut sde_kms: *mut sde_kms) {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut irq_flags: u64 = 0 as u64;
    if (((!(!(sde_kms).is_null()))) || ((!(!((*(sde_kms)).dev).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid sde_kms or dev\n\0".as_ptr()) as *const u8), ((b"sde_core_irq_uninstall\0".as_ptr()) as *const u8), (489 as i32)) };
        return;
    }
    rc = pm_runtime_resume_and_get((*((*(sde_kms)).dev)).dev);
    if ((rc) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to enable power resource %d\n\0".as_ptr()) as *const u8), ((b"sde_core_irq_uninstall\0".as_ptr()) as *const u8), (495 as i32), rc) };
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_core_irq_uninstall\0".as_ptr()) as *const u8), (496 as i32), ((-1i128) as i32), rc, (60333 as i32), (3235823343 as u32));
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (((*(sde_kms)).irq_obj).total_irqs))) { break '__kf_loop_1; }
            if (((atomic_read(((((((((*(sde_kms)).irq_obj).enable_counts).wrapping_offset((i) as isize))) as *mut atomic_t)) as *const atomic_t))) != 0) || ((!((list_empty(((((((((*(sde_kms)).irq_obj).irq_cb_tbl).wrapping_offset((i) as isize))) as *mut list_head)) as *const list_head))) != 0)))) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]irq_idx=%d still enabled/registered\n\0".as_ptr()) as *const u8), ((b"sde_core_irq_uninstall\0".as_ptr()) as *const u8), (503 as i32), i) };
            }
        }
    }
    sde_clear_all_irqs(sde_kms);
    sde_disable_all_irqs(sde_kms);
    pm_runtime_put_sync((*((*(sde_kms)).dev)).dev);
    {
        {
            (1 as i32);
            irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut ((*(sde_kms)).irq_obj).cb_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    kfree(((((*(sde_kms)).irq_obj).irq_cb_tbl) as *const core::ffi::c_void));
    kfree(((((*(sde_kms)).irq_obj).enable_counts) as *const core::ffi::c_void));
    kfree(((((*(sde_kms)).irq_obj).irq_counts) as *const core::ffi::c_void));
    ((*(sde_kms)).irq_obj).irq_cb_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    ((*(sde_kms)).irq_obj).enable_counts = (core::ptr::null_mut::<core::ffi::c_void>() as *mut atomic_t);
    ((*(sde_kms)).irq_obj).irq_counts = (core::ptr::null_mut::<core::ffi::c_void>() as *mut atomic_t);
    ((*(sde_kms)).irq_obj).total_irqs = (0 as u32);
    spin_unlock_irqrestore((((&raw mut ((*(sde_kms)).irq_obj).cb_lock)) as *mut spinlock), irq_flags);
}

// source line 520
unsafe extern "C" fn sde_core_irq_mask(mut irqd: *mut irq_data) {
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    if (((!(!(irqd).is_null()))) || ((!(!(irq_data_get_irq_chip_data(irqd)).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid parameters irqd %d\n\0".as_ptr()) as *const u8), ((b"sde_core_irq_mask\0".as_ptr()) as *const u8), (525 as i32), ((((irqd) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut irq_data)))) as i32)) };
        return;
    }
    sde_kms = ((irq_data_get_irq_chip_data(irqd)) as *mut sde_kms);
    {
        {
        }
        core::arch::asm!("dmb ish", options(nostack));
    }
    clear_bit((((*(irqd)).hwirq) as i64), (((((&raw mut ((*(sde_kms)).irq_controller).enabled_mask)) as *mut u64)) as *mut u64));
    {
        {
        }
        core::arch::asm!("dmb ish", options(nostack));
    }
}

// source line 537
unsafe extern "C" fn sde_core_irq_unmask(mut irqd: *mut irq_data) {
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    if (((!(!(irqd).is_null()))) || ((!(!(irq_data_get_irq_chip_data(irqd)).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid parameters irqd %d\n\0".as_ptr()) as *const u8), ((b"sde_core_irq_unmask\0".as_ptr()) as *const u8), (542 as i32), ((((irqd) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut irq_data)))) as i32)) };
        return;
    }
    sde_kms = ((irq_data_get_irq_chip_data(irqd)) as *mut sde_kms);
    {
        {
        }
        core::arch::asm!("dmb ish", options(nostack));
    }
    set_bit((((*(irqd)).hwirq) as i64), (((((&raw mut ((*(sde_kms)).irq_controller).enabled_mask)) as *mut u64)) as *mut u64));
    {
        {
        }
        core::arch::asm!("dmb ish", options(nostack));
    }
}

// source line 560
unsafe extern "C" fn sde_core_irqdomain_map(mut domain: *mut irq_domain, mut irq: u32, mut hwirq: u64) -> i32 {
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut rc: i32 = 0 as i32;
    if (((!(!(domain).is_null()))) || ((!(!((*(domain)).host_data).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid parameters domain %d\n\0".as_ptr()) as *const u8), ((b"sde_core_irqdomain_map\0".as_ptr()) as *const u8), (567 as i32), ((((domain) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut irq_domain)))) as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    sde_kms = (((*(domain)).host_data) as *mut sde_kms);
    irq_set_chip_and_handler(irq, (((((&raw mut (sde_core_irq_chip))) as *mut irq_chip)) as *const irq_chip), Some(handle_level_irq));
    rc = irq_set_chip_data(irq, ((sde_kms) as *mut core::ffi::c_void));
    return rc;
}

// source line 583
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_core_irq_domain_add(mut sde_kms: *mut sde_kms) -> i32 {
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut domain: *mut irq_domain = (core::ptr::null_mut::<core::ffi::c_void>() as *mut irq_domain);
    if (((!(!((*(sde_kms)).dev).is_null()))) || ((!(!((*((*(sde_kms)).dev)).dev).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] invalid device handles\n\0".as_ptr()) as *const u8), ((b"sde_core_irq_domain_add\0".as_ptr()) as *const u8), (589 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    dev = (*((*(sde_kms)).dev)).dev;
    domain = irq_domain_create_linear({ let mut __of_fwnode_handle_node: *mut device_node = (*(dev)).of_node;
(if !(__of_fwnode_handle_node).is_null() { (((&raw mut (*(__of_fwnode_handle_node)).fwnode)) as *mut fwnode_handle) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut fwnode_handle) }) }, (((32 as i32)) as u32), (((&raw const (sde_core_irqdomain_ops))) as *const irq_domain_ops), ((sde_kms) as *mut core::ffi::c_void));
    if (!(!(domain).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] failed to add irq_domain\n\0".as_ptr()) as *const u8), ((b"sde_core_irq_domain_add\0".as_ptr()) as *const u8), (598 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    ((*(sde_kms)).irq_controller).enabled_mask = (0 as u64);
    ((*(sde_kms)).irq_controller).domain = domain;
    return (0 as i32);
}

// source line 608
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_core_irq_domain_fini(mut sde_kms: *mut sde_kms) -> i32 {
    if !(((*(sde_kms)).irq_controller).domain).is_null() {
        irq_domain_remove(((*(sde_kms)).irq_controller).domain);
        ((*(sde_kms)).irq_controller).domain = (core::ptr::null_mut::<core::ffi::c_void>() as *mut irq_domain);
    }
    return (0 as i32);
}

// source line 617
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_core_irq(mut sde_kms: *mut sde_kms) -> u32 {
    ((((*((*(sde_kms)).hw_intr)).ops).dispatch_irqs).unwrap_unchecked())((*(sde_kms)).hw_intr, Some(sde_core_irq_callback_handler), ((sde_kms) as *mut core::ffi::c_void));
    return (((1 as i32)) as u32);
}

