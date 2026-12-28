// ===========================================================================
// LAYER 1: Module Core Logic — hfi
// Source: qcom/opensource/camera-kernel/drivers/cam_icp/hfi.c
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
    pub static mut g_hfi: hfi_top_info = unsafe { core::mem::zeroed() };
    pub static mut g_hfi_lock: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
}
pub use __globals::g_hfi;
use __globals::g_hfi_lock;

// source line 55
unsafe extern "C" fn hfi_irq_raise(mut hfi: *mut hfi_info) {
    if (((*(hfi)).ops).irq_raise).is_some() {
        ((((*(hfi)).ops).irq_raise).unwrap_unchecked())((*(hfi)).r#priv);
    }
}

// source line 62
unsafe extern "C" fn hfi_irq_enable(mut hfi: *mut hfi_info) {
    if (((*(hfi)).ops).irq_enable).is_some() {
        ((((*(hfi)).ops).irq_enable).unwrap_unchecked())((*(hfi)).r#priv);
    }
}

// source line 68
unsafe extern "C" fn hfi_iface_addr(mut hfi: *mut hfi_info) -> *mut core::ffi::c_void {
    let mut ret: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (((*(hfi)).ops).iface_addr).is_some() {
        ret = ((((*(hfi)).ops).iface_addr).unwrap_unchecked())((*(hfi)).r#priv);
    }
    return (if (((IS_ERR_OR_NULL(((ret) as *const core::ffi::c_void))) as i32)) != 0 { (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void) } else { ret });
}

// source line 78
#[inline(always)]
unsafe extern "C" fn hfi_get_client_info(mut client_handle: i32, mut hfi: *mut *mut hfi_info) -> i32 {
    let mut idx: u32 = ((client_handle) as u32);
    if (!(((idx) < ((((2 as i32)) as u32))))) {
        { cam_print_log((3 as i32), (18 as i32), (1 as i32), ((b"hfi_get_client_info\0".as_ptr()) as *const u8), (85 as i32), ((b"Invalid HFI index: %u from hdl:%d\0".as_ptr()) as *const u8), idx, client_handle);
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*(hfi)) = (*((((&raw mut (g_hfi).hfi)) as *mut *mut hfi_info)).wrapping_offset((idx) as isize));
    if (!(!((*((((&raw mut (g_hfi).hfi)) as *mut *mut hfi_info)).wrapping_offset((idx) as isize))).is_null())) {
        { cam_print_log((3 as i32), (18 as i32), (1 as i32), ((b"hfi_get_client_info\0".as_ptr()) as *const u8), (92 as i32), ((b"[%s] HFI interface not setup for client hdl: %d\0".as_ptr()) as *const u8), (((&raw mut (*((*((((&raw mut (g_hfi).hfi)) as *mut *mut hfi_info)).wrapping_offset((idx) as isize)))).client_name)) as *mut u8), client_handle);
 };
        return ((19 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 99
unsafe extern "C" fn hfi_queue_dump(mut dwords: *mut u32, mut count: i32) {
    let mut i: i32 = 0 as i32;
    let mut rows: i32 = 0 as i32;
    let mut remaining: i32 = 0 as i32;
    rows = { let __a: i32 = count; let __b: i32 = (4 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    remaining = { let __a: i32 = count; let __b: i32 = (4 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = dwords; let __nv = __old.wrapping_offset(((4 as i32)) as isize); dwords = __nv; __nv } }; }
            if !(((i) < (rows))) { break '__kf_loop_1; }
            { if core::hint::unlikely((((((debug_mdl) & ((262144 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (18 as i32), (4 as i32), ((b"hfi_queue_dump\0".as_ptr()) as *const u8), (111 as i32), ((b"word[%04d]: 0x%08x 0x%08x 0x%08x 0x%08x\0".as_ptr()) as *const u8), ((i).wrapping_mul((4 as i32))), (*(dwords).wrapping_offset(((0 as i32)) as isize)), (*(dwords).wrapping_offset(((1 as i32)) as isize)), (*(dwords).wrapping_offset(((2 as i32)) as isize)), (*(dwords).wrapping_offset(((3 as i32)) as isize)));
 };
}
 };
        }
    }
    if ((remaining) == ((1 as i32))) {
        { if core::hint::unlikely((((((debug_mdl) & ((262144 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (18 as i32), (4 as i32), ((b"hfi_queue_dump\0".as_ptr()) as *const u8), (114 as i32), ((b"word[%04d]: 0x%08x\0".as_ptr()) as *const u8), ((rows).wrapping_mul((4 as i32))), (*(dwords).wrapping_offset(((0 as i32)) as isize)));
 };
}
 };
    } else {
        if ((remaining) == ((2 as i32))) {
            { if core::hint::unlikely((((((debug_mdl) & ((262144 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (18 as i32), (4 as i32), ((b"hfi_queue_dump\0".as_ptr()) as *const u8), (117 as i32), ((b"word[%04d]: 0x%08x 0x%08x\0".as_ptr()) as *const u8), ((rows).wrapping_mul((4 as i32))), (*(dwords).wrapping_offset(((0 as i32)) as isize)), (*(dwords).wrapping_offset(((1 as i32)) as isize)));
 };
}
 };
        } else {
            if ((remaining) == ((3 as i32))) {
                { if core::hint::unlikely((((((debug_mdl) & ((262144 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (18 as i32), (4 as i32), ((b"hfi_queue_dump\0".as_ptr()) as *const u8), (120 as i32), ((b"word[%04d]: 0x%08x 0x%08x 0x%08x\0".as_ptr()) as *const u8), ((rows).wrapping_mul((4 as i32))), (*(dwords).wrapping_offset(((0 as i32)) as isize)), (*(dwords).wrapping_offset(((1 as i32)) as isize)), (*(dwords).wrapping_offset(((2 as i32)) as isize)));
 };
}
 };
            }
        }
    }
}

// source line 123
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_hfi_mini_dump(mut client_handle: i32, mut dst: *mut hfi_mini_dump_info) {
    let mut hfi: *mut hfi_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_info);
    let mut hfi_mem: *mut hfi_mem_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_mem_info);
    let mut dwords: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut rc: i32 = hfi_get_client_info(client_handle, (((&raw mut (hfi))) as *mut *mut hfi_info));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (18 as i32), (1 as i32), ((b"cam_hfi_mini_dump\0".as_ptr()) as *const u8), (133 as i32), ((b"Failed to get hfi info rc: %d for hdl: %d\0".as_ptr()) as *const u8), rc, client_handle);
 };
        return;
    }
    hfi_mem = (((&raw mut (*(hfi)).map)) as *mut hfi_mem_info);
    if (!(!(hfi_mem).is_null())) {
        { cam_print_log((3 as i32), (18 as i32), (1 as i32), ((b"cam_hfi_mini_dump\0".as_ptr()) as *const u8), (140 as i32), ((b"[%s] hfi mem info NULL... unable to dump queues for hdl: %d\0".as_ptr()) as *const u8), (((&raw mut (*(hfi)).client_name)) as *mut u8), client_handle);
 };
        return;
    }
    dwords = ((((*(hfi_mem)).cmd_q).kva) as *mut u32);
    memcpy((((((&raw mut (*(dst)).cmd_q)) as *mut u32)) as *mut core::ffi::c_void), ((dwords) as *const core::ffi::c_void), (((8192 as i32)) as u64));
    dwords = ((((*(hfi_mem)).msg_q).kva) as *mut u32);
    memcpy((((((&raw mut (*(dst)).msg_q)) as *mut u32)) as *mut core::ffi::c_void), ((dwords) as *const core::ffi::c_void), (((8192 as i32)) as u64));
    (*(dst)).msg_q_state = (*(hfi)).msg_q_state;
    (*(dst)).cmd_q_state = (*(hfi)).cmd_q_state;
    (*(dst)).dbg_q_state = (*(hfi)).dbg_q_state;
}

// source line 154
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_hfi_queue_dump(mut client_handle: i32, mut dump_queue_data: bool) {
    let mut hfi: *mut hfi_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_info);
    let mut hfi_mem: *mut hfi_mem_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_mem_info);
    let mut qtbl: *mut hfi_qtbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_qtbl);
    let mut q_hdr: *mut hfi_q_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_q_hdr);
    let mut dwords: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut num_dwords: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    rc = hfi_get_client_info(client_handle, (((&raw mut (hfi))) as *mut *mut hfi_info));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (18 as i32), (1 as i32), ((b"cam_hfi_queue_dump\0".as_ptr()) as *const u8), (166 as i32), ((b"Failed to get hfi info rc:%d for hdl:%d\0".as_ptr()) as *const u8), rc, client_handle);
 };
        return;
    }
    hfi_mem = (((&raw mut (*(hfi)).map)) as *mut hfi_mem_info);
    if (!(!(hfi_mem).is_null())) {
        { cam_print_log((3 as i32), (18 as i32), (1 as i32), ((b"cam_hfi_queue_dump\0".as_ptr()) as *const u8), (173 as i32), ((b"[%s] mem info NULL... unable to dump queues for hdl: %d\0".as_ptr()) as *const u8), (((&raw mut (*(hfi)).client_name)) as *mut u8), client_handle);
 };
        return;
    }
    qtbl = ((((*(hfi_mem)).qtbl).kva) as *mut hfi_qtbl);
    { cam_print_log((3 as i32), (18 as i32), (3 as i32), ((b"cam_hfi_queue_dump\0".as_ptr()) as *const u8), (182 as i32), ((b"[%s] hfi hdl: %u qtbl header: version=0x%08x tbl_size=%u numq=%u qhdr_size=%u\0".as_ptr()) as *const u8), (((&raw mut (*(hfi)).client_name)) as *mut u8), client_handle, core::ptr::read_unaligned(((&raw mut ((*(qtbl)).q_tbl_hdr).qtbl_version)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*(qtbl)).q_tbl_hdr).qtbl_size)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*(qtbl)).q_tbl_hdr).qtbl_num_q)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*(qtbl)).q_tbl_hdr).qtbl_qhdr_size)) as *const u32));
 };
    q_hdr = (((((((&raw mut (*(qtbl)).q_hdr)) as *mut hfi_q_hdr)).wrapping_offset(((0 as i32)) as isize))) as *mut hfi_q_hdr);
    { cam_print_log((3 as i32), (18 as i32), (3 as i32), ((b"cam_hfi_queue_dump\0".as_ptr()) as *const u8), (190 as i32), ((b"cmd_q: addr=0x%08x size=%u read_idx=%u write_idx=%u\0".as_ptr()) as *const u8), ((*(hfi_mem)).cmd_q).iova, (*(q_hdr)).qhdr_q_size, (*(q_hdr)).qhdr_read_idx, (*(q_hdr)).qhdr_write_idx);
 };
    dwords = ((((*(hfi_mem)).cmd_q).kva) as *mut u32);
    num_dwords = (2048 as i32);
    if dump_queue_data {
        hfi_queue_dump(dwords, num_dwords);
    }
    q_hdr = (((((((&raw mut (*(qtbl)).q_hdr)) as *mut hfi_q_hdr)).wrapping_offset(((1 as i32)) as isize))) as *mut hfi_q_hdr);
    { cam_print_log((3 as i32), (18 as i32), (3 as i32), ((b"cam_hfi_queue_dump\0".as_ptr()) as *const u8), (204 as i32), ((b"msg_q: addr=0x%08x size=%u read_idx=%u write_idx=%u\0".as_ptr()) as *const u8), ((*(hfi_mem)).msg_q).iova, (*(q_hdr)).qhdr_q_size, (*(q_hdr)).qhdr_read_idx, (*(q_hdr)).qhdr_write_idx);
 };
    dwords = ((((*(hfi_mem)).msg_q).kva) as *mut u32);
    num_dwords = (2048 as i32);
    if dump_queue_data {
        hfi_queue_dump(dwords, num_dwords);
    }
}

// source line 214
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hfi_write_cmd(mut client_handle: i32, mut cmd_ptr: *mut core::ffi::c_void) -> i32 {
    let mut size_in_words: u32 = 0 as u32;
    let mut empty_space: u32 = 0 as u32;
    let mut new_write_idx: u32 = 0 as u32;
    let mut read_idx: u32 = 0 as u32;
    let mut temp: u32 = 0 as u32;
    let mut write_q: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut write_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut hfi: *mut hfi_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_info);
    let mut q_tbl: *mut hfi_qtbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_qtbl);
    let mut q: *mut hfi_q_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_q_hdr);
    let mut rc: i32 = 0 as i32;
    '__lbl_err: {
        rc = (0 as i32);
        rc = hfi_get_client_info(client_handle, (((&raw mut (hfi))) as *mut *mut hfi_info));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (18 as i32), (1 as i32), ((b"hfi_write_cmd\0".as_ptr()) as *const u8), (226 as i32), ((b"Failed to get hfi info rc: %d for hdl: %d\0".as_ptr()) as *const u8), rc, client_handle);
 };
            return rc;
        }
        if (!(!(cmd_ptr).is_null())) {
            { cam_print_log((3 as i32), (18 as i32), (1 as i32), ((b"hfi_write_cmd\0".as_ptr()) as *const u8), (232 as i32), ((b"[%s] command is null for hfi hdl: %d\0".as_ptr()) as *const u8), (((&raw mut (*(hfi)).client_name)) as *mut u8), client_handle);
 };
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(hfi)).cmd_q_lock)) as *mut mutex));
        if (((((((*(hfi)).hfi_state) as i32)) != ((2 as i32)))) || ((!((*(hfi)).cmd_q_state)))) {
            { cam_print_log((3 as i32), (18 as i32), (1 as i32), ((b"hfi_write_cmd\0".as_ptr()) as *const u8), (241 as i32), ((b"[%s] Invalid hfi state: %u cmd q state: %u hfi hdl: %d\0".as_ptr()) as *const u8), (((&raw mut (*(hfi)).client_name)) as *mut u8), (((*(hfi)).hfi_state) as i32), (((*(hfi)).cmd_q_state) as i32), client_handle);
 };
            rc = ((19 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        q_tbl = (((((*(hfi)).map).qtbl).kva) as *mut hfi_qtbl);
        q = (((((((&raw mut (*(q_tbl)).q_hdr)) as *mut hfi_q_hdr)).wrapping_offset(((0 as i32)) as isize))) as *mut hfi_q_hdr);
        write_q = (((((*(hfi)).map).cmd_q).kva) as *mut u32);
        size_in_words = (((*(((cmd_ptr) as *mut u32)))) >> (((2 as i32)) as u32));
        if (!((size_in_words) != 0)) {
            { if core::hint::unlikely((((((debug_mdl) & ((262144 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (18 as i32), (4 as i32), ((b"hfi_write_cmd\0".as_ptr()) as *const u8), (254 as i32), ((b"[%s] hfi hdl: %u word size is NULL\0".as_ptr()) as *const u8), (((&raw mut (*(hfi)).client_name)) as *mut u8), client_handle);
 };
}
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        read_idx = (*(q)).qhdr_read_idx;
        empty_space = (if (((*(q)).qhdr_write_idx) >= (read_idx)) { (((*(q)).qhdr_q_size).wrapping_sub((((*(q)).qhdr_write_idx).wrapping_sub(read_idx)))) } else { ((read_idx).wrapping_sub((*(q)).qhdr_write_idx)) });
        if ((empty_space) <= (size_in_words)) {
            { cam_print_log((3 as i32), (18 as i32), (1 as i32), ((b"hfi_write_cmd\0".as_ptr()) as *const u8), (265 as i32), ((b"[%s] hfi hdl: %u failed: empty space %u, size_in_words %u\0".as_ptr()) as *const u8), (((&raw mut (*(hfi)).client_name)) as *mut u8), client_handle, empty_space, size_in_words);
 };
            rc = ((5 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        new_write_idx = (((*(q)).qhdr_write_idx).wrapping_add(size_in_words));
        write_ptr = (write_q).wrapping_offset(((*(q)).qhdr_write_idx) as isize);
        if ((new_write_idx) < ((*(q)).qhdr_q_size)) {
            memcpy(((write_ptr) as *mut core::ffi::c_void), ((((cmd_ptr) as *mut u8)) as *const core::ffi::c_void), ((((size_in_words) << (((2 as i32)) as u32))) as u64));
        } else {
            { let __old = new_write_idx; let __nv = __old.wrapping_sub((*(q)).qhdr_q_size); new_write_idx = __nv; __nv };
            temp = ((((size_in_words).wrapping_sub(new_write_idx))) << (((2 as i32)) as u32));
            memcpy(((write_ptr) as *mut core::ffi::c_void), ((((cmd_ptr) as *mut u8)) as *const core::ffi::c_void), ((temp) as u64));
            memcpy(((write_q) as *mut core::ffi::c_void), (((((cmd_ptr) as *mut u8)).wrapping_offset((temp) as isize)) as *const core::ffi::c_void), ((((new_write_idx) << (((2 as i32)) as u32))) as u64));
        }
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
        (*(q)).qhdr_write_idx = new_write_idx;
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
        hfi_irq_raise(hfi);
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
    } // label: err
    mutex_unlock((((&raw mut (*(hfi)).cmd_q_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 306
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hfi_read_message(mut client_handle: i32, mut pmsg: *mut u32, mut q_id: u8, mut buf_words_size: u64, mut words_read: *mut u32) -> i32 {
    let mut hfi: *mut hfi_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_info);
    let mut q_tbl_ptr: *mut hfi_qtbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_qtbl);
    let mut q: *mut hfi_q_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_q_hdr);
    let mut new_read_idx: u32 = 0 as u32;
    let mut size_in_words: u32 = 0 as u32;
    let mut word_diff: u32 = 0 as u32;
    let mut temp: u32 = 0 as u32;
    let mut read_q: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut read_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut write_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut q_lock: *mut mutex = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex);
    let mut rc: i32 = 0 as i32;
    '__lbl_err: {
        rc = (0 as i32);
        rc = hfi_get_client_info(client_handle, (((&raw mut (hfi))) as *mut *mut hfi_info));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (18 as i32), (1 as i32), ((b"hfi_read_message\0".as_ptr()) as *const u8), (320 as i32), ((b"Failed to get hfi info rc: %d for hdl:%d\0".as_ptr()) as *const u8), rc, client_handle);
 };
            return rc;
        }
        if (!(!(pmsg).is_null())) {
            { cam_print_log((3 as i32), (18 as i32), (1 as i32), ((b"hfi_read_message\0".as_ptr()) as *const u8), (326 as i32), ((b"[%s] client hdl: %d Invalid msg\0".as_ptr()) as *const u8), (((&raw mut (*(hfi)).client_name)) as *mut u8), client_handle);
 };
            return ((22 as i32)).wrapping_neg();
        }
        match ((((q_id) as i32)) as i128) {
            1 => '__kf_sw_1: {
                q_lock = (((&raw mut (*(hfi)).msg_q_lock)) as *mut mutex);
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                q_lock = (((&raw mut (*(hfi)).dbg_q_lock)) as *mut mutex);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                { cam_print_log((3 as i32), (18 as i32), (1 as i32), ((b"hfi_read_message\0".as_ptr()) as *const u8), (338 as i32), ((b"Invalid q_id: %u for read\0".as_ptr()) as *const u8), ((q_id) as i32));
 };
                return ((22 as i32)).wrapping_neg();
            },
        }
        mutex_lock(q_lock);
        if (((((((*(hfi)).hfi_state) as i32)) != ((2 as i32)))) || ((!((*(hfi)).msg_q_state)))) {
            { cam_print_log((3 as i32), (18 as i32), (1 as i32), ((b"hfi_read_message\0".as_ptr()) as *const u8), (347 as i32), ((b"[%s] Invalid hfi state:%u msg q state: %u hfi hdl: %d\0".as_ptr()) as *const u8), (((&raw mut (*(hfi)).client_name)) as *mut u8), (((*(hfi)).hfi_state) as i32), (((*(hfi)).msg_q_state) as i32), client_handle);
 };
            rc = ((19 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        q_tbl_ptr = (((((*(hfi)).map).qtbl).kva) as *mut hfi_qtbl);
        q = (((((((&raw mut (*(q_tbl_ptr)).q_hdr)) as *mut hfi_q_hdr)).wrapping_offset((q_id) as isize))) as *mut hfi_q_hdr);
        if ((((q_id) as i32)) == ((1 as i32))) {
            read_q = (((((*(hfi)).map).msg_q).kva) as *mut u32);
        } else {
            read_q = (((((*(hfi)).map).dbg_q).kva) as *mut u32);
        }
        read_ptr = (read_q).wrapping_offset(((*(q)).qhdr_read_idx) as isize);
        write_ptr = (read_q).wrapping_offset(((*(q)).qhdr_write_idx) as isize);
        if ((write_ptr) >= (read_ptr)) {
            size_in_words = ((((((((write_ptr) as usize as isize).wrapping_sub((read_ptr) as usize as isize)) / (core::mem::size_of::<u32>().max(1) as isize))) as i64)) as u32);
        } else {
            word_diff = ((((((((read_ptr) as usize as isize).wrapping_sub((write_ptr) as usize as isize)) / (core::mem::size_of::<u32>().max(1) as isize))) as i64)) as u32);
            size_in_words = (((*(q)).qhdr_q_size).wrapping_sub(word_diff));
        }
        if ((size_in_words) == ((0 as u32))) {
            { if core::hint::unlikely((((((debug_mdl) & ((262144 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (18 as i32), (4 as i32), ((b"hfi_read_message\0".as_ptr()) as *const u8), (373 as i32), ((b"[%s] hfi hdl: %d Q is empty, state:%u, r idx:%u, w idx:%u\0".as_ptr()) as *const u8), (((&raw mut (*(hfi)).client_name)) as *mut u8), client_handle, (((*(hfi)).hfi_state) as i32), (*(q)).qhdr_read_idx, (*(q)).qhdr_write_idx);
 };
}
 };
            rc = ((42 as i32)).wrapping_neg();
            break '__lbl_err;
        } else {
            if ((size_in_words) > ((*(q)).qhdr_q_size)) {
                { cam_print_log((3 as i32), (18 as i32), (1 as i32), ((b"hfi_read_message\0".as_ptr()) as *const u8), (379 as i32), ((b"[%s] Invalid HFI message packet size - 0x%08x hfi hdl:%d\0".as_ptr()) as *const u8), (((&raw mut (*(hfi)).client_name)) as *mut u8), ((size_in_words) << (((2 as i32)) as u32)), client_handle);
 };
                (*(q)).qhdr_read_idx = (*(q)).qhdr_write_idx;
                rc = ((5 as i32)).wrapping_neg();
                break '__lbl_err;
            }
        }
        if ((((size_in_words) as u64)) > (buf_words_size)) {
            size_in_words = ((buf_words_size) as u32);
        }
        new_read_idx = (((*(q)).qhdr_read_idx).wrapping_add(size_in_words));
        if ((new_read_idx) < ((*(q)).qhdr_q_size)) {
            memcpy(((pmsg) as *mut core::ffi::c_void), ((read_ptr) as *const core::ffi::c_void), ((((size_in_words) << (((2 as i32)) as u32))) as u64));
        } else {
            { let __old = new_read_idx; let __nv = __old.wrapping_sub((*(q)).qhdr_q_size); new_read_idx = __nv; __nv };
            temp = ((((size_in_words).wrapping_sub(new_read_idx))) << (((2 as i32)) as u32));
            memcpy(((pmsg) as *mut core::ffi::c_void), ((read_ptr) as *const core::ffi::c_void), ((temp) as u64));
            memcpy((((((pmsg) as *mut u8)).wrapping_offset((temp) as isize)) as *mut core::ffi::c_void), ((read_q) as *const core::ffi::c_void), ((((new_read_idx) << (((2 as i32)) as u32))) as u64));
        }
        (*(q)).qhdr_read_idx = new_read_idx;
        (*(words_read)) = size_in_words;
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
    } // label: err
    mutex_unlock(q_lock);
    return rc;
    0 as i32
}

// source line 414
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hfi_cmd_ubwc_config(mut client_handle: i32, mut ubwc_cfg: *mut u32) -> i32 {
    let mut prop: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut dbg_prop: *mut hfi_cmd_prop = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_cmd_prop);
    let mut hfi: *mut hfi_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_info);
    let mut size: u32 = (0 as u32);
    let mut rc: i32 = 0 as i32;
    let mut prop_ref_data: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    size = (((24 as u64)) as u32);
    rc = hfi_get_client_info(client_handle, (((&raw mut (hfi))) as *mut *mut hfi_info));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (18 as i32), (1 as i32), ((b"hfi_cmd_ubwc_config\0".as_ptr()) as *const u8), (429 as i32), ((b"Failed to get hfi info rc: %d for hdl:%d\0".as_ptr()) as *const u8), rc, client_handle);
 };
        return rc;
    }
    { if core::hint::unlikely((((((debug_mdl) & ((262144 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (18 as i32), (4 as i32), ((b"hfi_cmd_ubwc_config\0".as_ptr()) as *const u8), (435 as i32), ((b"[%s] hfi hdl: %d size of ubwc %u, ubwc_cfg [rd-0x%x,wr-0x%x]\0".as_ptr()) as *const u8), (((&raw mut (*(hfi)).client_name)) as *mut u8), client_handle, size, (*(ubwc_cfg).wrapping_offset(((0 as i32)) as isize)), (*(ubwc_cfg).wrapping_offset(((1 as i32)) as isize)));
 };
}
 };
    prop = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc(((size) as u64), (3264 as u32), ((b"hfi_cmd_ubwc_config\0".as_ptr()) as *const u8), (437 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof(((size) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof(((size) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut u8);
    if (!(!(prop).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    dbg_prop = ((prop) as *mut hfi_cmd_prop);
    core::ptr::write_unaligned(((&raw mut (*(dbg_prop)).size)) as *mut u32, size);
    core::ptr::write_unaligned(((&raw mut (*(dbg_prop)).pkt_type)) as *mut u32, (((65539 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut (*(dbg_prop)).num_prop)) as *mut u32, (((1 as i32)) as u32));
    prop_ref_data = (((((((&raw mut (*(dbg_prop)).prop_data_flex)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32);
    (*(prop_ref_data).wrapping_offset(((0 as i32)) as isize)) = (((2 as i32)) as u32);
    (*(prop_ref_data).wrapping_offset(((1 as i32)) as isize)) = (*(ubwc_cfg).wrapping_offset(((0 as i32)) as isize));
    (*(prop_ref_data).wrapping_offset(((2 as i32)) as isize)) = (*(ubwc_cfg).wrapping_offset(((1 as i32)) as isize));
    hfi_write_cmd(client_handle, ((prop) as *mut core::ffi::c_void));
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((prop) as *const core::ffi::c_void)); } } else { { kvfree(((prop) as *const core::ffi::c_void)); } });
    return (0 as i32);
}

// source line 456
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hfi_cmd_ubwc_config_ext(mut client_handle: i32, mut ubwc_ipe_cfg: *mut u32, mut ubwc_bps_cfg: *mut u32, mut ubwc_ofe_cfg: *mut u32) -> i32 {
    let mut prop: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut dbg_prop: *mut hfi_cmd_prop = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_cmd_prop);
    let mut hfi: *mut hfi_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_info);
    let mut size: u32 = (0 as u32);
    let mut rc: i32 = 0 as i32;
    let mut prop_ref_data: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    rc = hfi_get_client_info(client_handle, (((&raw mut (hfi))) as *mut *mut hfi_info));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (18 as i32), (1 as i32), ((b"hfi_cmd_ubwc_config_ext\0".as_ptr()) as *const u8), (469 as i32), ((b"Failed to get hfi info rc: %d for hdl:%d\0".as_ptr()) as *const u8), rc, client_handle);
 };
        return rc;
    }
    size = (((40 as u64)) as u32);
    { if core::hint::unlikely((((((debug_mdl) & ((262144 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (18 as i32), (4 as i32), ((b"hfi_cmd_ubwc_config_ext\0".as_ptr()) as *const u8), (480 as i32), ((b"[%s] hfi hdl: %d size of ubwc %u, ubwc_ipe_cfg[rd-0x%x,wr-0x%x] ubwc_bps_cfg[rd-0x%x,wr-0x%x] ubwc_ofe_cfg[rd-0x%x,wr-0x%x]\0".as_ptr()) as *const u8), (((&raw mut (*(hfi)).client_name)) as *mut u8), client_handle, size, (*(ubwc_ipe_cfg).wrapping_offset(((0 as i32)) as isize)), (*(ubwc_ipe_cfg).wrapping_offset(((1 as i32)) as isize)), (*(ubwc_bps_cfg).wrapping_offset(((0 as i32)) as isize)), (*(ubwc_bps_cfg).wrapping_offset(((1 as i32)) as isize)), (*(ubwc_ofe_cfg).wrapping_offset(((0 as i32)) as isize)), (*(ubwc_ofe_cfg).wrapping_offset(((1 as i32)) as isize)));
 };
}
 };
    prop = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc(((size) as u64), (3264 as u32), ((b"hfi_cmd_ubwc_config_ext\0".as_ptr()) as *const u8), (482 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof(((size) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof(((size) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut u8);
    if (!(!(prop).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    dbg_prop = ((prop) as *mut hfi_cmd_prop);
    core::ptr::write_unaligned(((&raw mut (*(dbg_prop)).size)) as *mut u32, size);
    core::ptr::write_unaligned(((&raw mut (*(dbg_prop)).pkt_type)) as *mut u32, (((65539 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut (*(dbg_prop)).num_prop)) as *mut u32, (((1 as i32)) as u32));
    prop_ref_data = (((((((&raw mut (*(dbg_prop)).prop_data_flex)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32);
    (*(prop_ref_data).wrapping_offset(((0 as i32)) as isize)) = (((9 as i32)) as u32);
    (*(prop_ref_data).wrapping_offset(((1 as i32)) as isize)) = (*(ubwc_bps_cfg).wrapping_offset(((0 as i32)) as isize));
    (*(prop_ref_data).wrapping_offset(((2 as i32)) as isize)) = (*(ubwc_bps_cfg).wrapping_offset(((1 as i32)) as isize));
    (*(prop_ref_data).wrapping_offset(((3 as i32)) as isize)) = (*(ubwc_ipe_cfg).wrapping_offset(((0 as i32)) as isize));
    (*(prop_ref_data).wrapping_offset(((4 as i32)) as isize)) = (*(ubwc_ipe_cfg).wrapping_offset(((1 as i32)) as isize));
    (*(prop_ref_data).wrapping_offset(((5 as i32)) as isize)) = (*(ubwc_ofe_cfg).wrapping_offset(((0 as i32)) as isize));
    (*(prop_ref_data).wrapping_offset(((6 as i32)) as isize)) = (*(ubwc_ofe_cfg).wrapping_offset(((1 as i32)) as isize));
    hfi_write_cmd(client_handle, ((prop) as *mut core::ffi::c_void));
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((prop) as *const core::ffi::c_void)); } } else { { kvfree(((prop) as *const core::ffi::c_void)); } });
    return (0 as i32);
}

// source line 504
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hfi_set_debug_level(mut client_handle: i32, mut icp_dbg_type: u64, mut lvl: u32) -> i32 {
    let mut prop: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut hfi: *mut hfi_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_info);
    let mut dbg_prop: *mut hfi_cmd_prop = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_cmd_prop);
    let mut size: u32 = (0 as u32);
    let mut val: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut prop_ref_data: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    rc = hfi_get_client_info(client_handle, (((&raw mut (hfi))) as *mut *mut hfi_info));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (18 as i32), (1 as i32), ((b"hfi_set_debug_level\0".as_ptr()) as *const u8), (516 as i32), ((b"Failed to get hfi info rc: %d for hdl: %d\0".as_ptr()) as *const u8), rc, client_handle);
 };
        return rc;
    }
    val = (((285212735 as i32)) as u32);
    if ((lvl) > (val)) {
        return ((22 as i32)).wrapping_neg();
    }
    if !(hfi).is_null() {
        (*(hfi)).dbg_lvl = ((lvl) as u64);
    }
    size = (((24 as u64)) as u32);
    prop = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc(((size) as u64), (3264 as u32), ((b"hfi_set_debug_level\0".as_ptr()) as *const u8), (538 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof(((size) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof(((size) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut u8);
    if (!(!(prop).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    dbg_prop = ((prop) as *mut hfi_cmd_prop);
    core::ptr::write_unaligned(((&raw mut (*(dbg_prop)).size)) as *mut u32, size);
    core::ptr::write_unaligned(((&raw mut (*(dbg_prop)).pkt_type)) as *mut u32, (((65539 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut (*(dbg_prop)).num_prop)) as *mut u32, (((1 as i32)) as u32));
    prop_ref_data = (((((((&raw mut (*(dbg_prop)).prop_data_flex)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32);
    (*(prop_ref_data).wrapping_offset(((0 as i32)) as isize)) = (((1 as i32)) as u32);
    (*(prop_ref_data).wrapping_offset(((1 as i32)) as isize)) = lvl;
    (*(prop_ref_data).wrapping_offset(((2 as i32)) as isize)) = ((icp_dbg_type) as u32);
    hfi_write_cmd(client_handle, ((prop) as *mut core::ffi::c_void));
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((prop) as *const core::ffi::c_void)); } } else { { kvfree(((prop) as *const core::ffi::c_void)); } });
    return (0 as i32);
}

// source line 557
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hfi_set_fw_dump_levels(mut client_handle: i32, mut hang_dump_lvl: u32, mut ram_dump_lvl: u32) -> i32 {
    let mut prop: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut hfi: *mut hfi_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_info);
    let mut fw_dump_level_switch_prop: *mut hfi_cmd_prop = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_cmd_prop);
    let mut size: u32 = (0 as u32);
    let mut rc: i32 = 0 as i32;
    let mut prop_ref_data: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    rc = hfi_get_client_info(client_handle, (((&raw mut (hfi))) as *mut *mut hfi_info));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (18 as i32), (1 as i32), ((b"hfi_set_fw_dump_levels\0".as_ptr()) as *const u8), (570 as i32), ((b"Failed to get hfi info rc: %d for hdl: %d\0".as_ptr()) as *const u8), rc, client_handle);
 };
        return rc;
    }
    { if core::hint::unlikely((((((debug_mdl) & ((262144 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (18 as i32), (4 as i32), ((b"hfi_set_fw_dump_levels\0".as_ptr()) as *const u8), (575 as i32), ((b"[%s] hfi hdl: %d fw dump ENTER\0".as_ptr()) as *const u8), (((&raw mut (*(hfi)).client_name)) as *mut u8), client_handle);
 };
}
 };
    size = (((20 as u64)) as u32);
    prop = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc(((size) as u64), (3264 as u32), ((b"hfi_set_fw_dump_levels\0".as_ptr()) as *const u8), (578 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof(((size) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof(((size) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut u8);
    if (!(!(prop).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    fw_dump_level_switch_prop = ((prop) as *mut hfi_cmd_prop);
    core::ptr::write_unaligned(((&raw mut (*(fw_dump_level_switch_prop)).size)) as *mut u32, size);
    core::ptr::write_unaligned(((&raw mut (*(fw_dump_level_switch_prop)).pkt_type)) as *mut u32, (((65539 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut (*(fw_dump_level_switch_prop)).num_prop)) as *mut u32, (((1 as i32)) as u32));
    prop_ref_data = (((((((&raw mut (*(fw_dump_level_switch_prop)).prop_data_flex)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32);
    (*(prop_ref_data).wrapping_offset(((0 as i32)) as isize)) = (((8 as i32)) as u32);
    (*(prop_ref_data).wrapping_offset(((1 as i32)) as isize)) = hang_dump_lvl;
    hfi_write_cmd(client_handle, ((prop) as *mut core::ffi::c_void));
    (*(prop_ref_data).wrapping_offset(((0 as i32)) as isize)) = (((11 as i32)) as u32);
    (*(prop_ref_data).wrapping_offset(((1 as i32)) as isize)) = ram_dump_lvl;
    hfi_write_cmd(client_handle, ((prop) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((262144 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (18 as i32), (4 as i32), ((b"hfi_set_fw_dump_levels\0".as_ptr()) as *const u8), (602 as i32), ((b"[%s] hfi hdl: %d prop->size = %d prop->pkt_type = %d prop->num_prop = %d hang_dump_lvl = %u ram_dump_lvl = %u\0".as_ptr()) as *const u8), (((&raw mut (*(hfi)).client_name)) as *mut u8), client_handle, core::ptr::read_unaligned(((&raw mut (*(fw_dump_level_switch_prop)).size)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(fw_dump_level_switch_prop)).pkt_type)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(fw_dump_level_switch_prop)).num_prop)) as *const u32), hang_dump_lvl, ram_dump_lvl);
 };
}
 };
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((prop) as *const core::ffi::c_void)); } } else { { kvfree(((prop) as *const core::ffi::c_void)); } });
    return (0 as i32);
}

// source line 608
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hfi_send_freq_info(mut client_handle: i32, mut freq: i32) -> i32 {
    let mut prop: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut hfi: *mut hfi_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_info);
    let mut dbg_prop: *mut hfi_cmd_prop = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_cmd_prop);
    let mut size: u32 = (0 as u32);
    let mut rc: i32 = 0 as i32;
    let mut prof_ref_data: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    rc = hfi_get_client_info(client_handle, (((&raw mut (hfi))) as *mut *mut hfi_info));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (18 as i32), (1 as i32), ((b"hfi_send_freq_info\0".as_ptr()) as *const u8), (620 as i32), ((b"Failed to get hfi info rc: %d for hdl: %d\0".as_ptr()) as *const u8), rc, client_handle);
 };
        return rc;
    }
    if (!(((((*(hfi)).dbg_lvl) & ((((32 as i32)) as u64)))) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    size = (((20 as u64)) as u32);
    prop = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc(((size) as u64), (3264 as u32), ((b"hfi_send_freq_info\0".as_ptr()) as *const u8), (628 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof(((size) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof(((size) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut u8);
    if (!(!(prop).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    dbg_prop = ((prop) as *mut hfi_cmd_prop);
    core::ptr::write_unaligned(((&raw mut (*(dbg_prop)).size)) as *mut u32, size);
    core::ptr::write_unaligned(((&raw mut (*(dbg_prop)).pkt_type)) as *mut u32, (((65539 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut (*(dbg_prop)).num_prop)) as *mut u32, (((1 as i32)) as u32));
    prof_ref_data = (((((((&raw mut (*(dbg_prop)).prop_data_flex)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32);
    (*(prof_ref_data).wrapping_offset(((0 as i32)) as isize)) = (((10 as i32)) as u32);
    (*(prof_ref_data).wrapping_offset(((1 as i32)) as isize)) = ((freq) as u32);
    { if core::hint::unlikely((((((debug_mdl) & ((262144 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (18 as i32), (4 as i32), ((b"hfi_send_freq_info\0".as_ptr()) as *const u8), (655 as i32), ((b"[%s] hfi hdl: %d\nprop->size = %d\nprop->pkt_type = %d\nprop->num_prop = %d\nprop->prop_data[0] = %d\nprop->prop_data[1] = %d\ndbg_lvl = 0x%x\n\0".as_ptr()) as *const u8), (((&raw mut (*(hfi)).client_name)) as *mut u8), client_handle, core::ptr::read_unaligned(((&raw mut (*(dbg_prop)).size)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(dbg_prop)).pkt_type)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(dbg_prop)).num_prop)) as *const u32), (*(prof_ref_data).wrapping_offset(((0 as i32)) as isize)), (*(prof_ref_data).wrapping_offset(((1 as i32)) as isize)), (*(hfi)).dbg_lvl);
 };
}
 };
    hfi_write_cmd(client_handle, ((prop) as *mut core::ffi::c_void));
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((prop) as *const core::ffi::c_void)); } } else { { kvfree(((prop) as *const core::ffi::c_void)); } });
    return (0 as i32);
}

// source line 662
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hfi_send_system_cmd(mut client_handle: i32, mut r#type: u32, mut data: u64, mut size: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut hfi: *mut hfi_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_info);
    rc = hfi_get_client_info(client_handle, (((&raw mut (hfi))) as *mut *mut hfi_info));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (18 as i32), (1 as i32), ((b"hfi_send_system_cmd\0".as_ptr()) as *const u8), (670 as i32), ((b"Failed to get hfi info rc: %d for hdl: %d\0".as_ptr()) as *const u8), rc, client_handle);
 };
        return rc;
    }
    match ((r#type) as i128) {
        65537 => '__kf_sw_1: {
            {
                let mut init: hfi_cmd_sys_init = core::mem::zeroed::<hfi_cmd_sys_init>();
                core::ptr::write_unaligned(((&raw mut (init).size)) as *mut u32, (((8u64)) as u32));
                core::ptr::write_unaligned(((&raw mut (init).pkt_type)) as *mut u32, r#type);
                rc = hfi_write_cmd(client_handle, (((((&raw mut (init))) as *mut hfi_cmd_sys_init)) as *mut core::ffi::c_void));
            }
            break '__kf_sw_1;
        },
        65538 => '__kf_sw_1: {
            {
                let mut prep: hfi_cmd_pc_prep = core::mem::zeroed::<hfi_cmd_pc_prep>();
                core::ptr::write_unaligned(((&raw mut (prep).size)) as *mut u32, (((8u64)) as u32));
                core::ptr::write_unaligned(((&raw mut (prep).pkt_type)) as *mut u32, r#type);
                rc = hfi_write_cmd(client_handle, (((((&raw mut (prep))) as *mut hfi_cmd_pc_prep)) as *mut core::ffi::c_void));
            }
            break '__kf_sw_1;
        },
        65539 => '__kf_sw_1: {
            {
                let mut prop: hfi_cmd_prop = core::mem::zeroed::<hfi_cmd_prop>();
                if ((((data) as u32)) == ((((1 as i32)) as u32))) {
                    core::ptr::write_unaligned(((&raw mut (prop).size)) as *mut u32, (((16u64)) as u32));
                    core::ptr::write_unaligned(((&raw mut (prop).pkt_type)) as *mut u32, r#type);
                    core::ptr::write_unaligned(((&raw mut (prop).num_prop)) as *mut u32, (((1 as i32)) as u32));
                    (*((((&raw mut (prop).prop_data_flex)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1 as i32)) as u32);
                    rc = hfi_write_cmd(client_handle, (((((&raw mut (prop))) as *mut hfi_cmd_prop)) as *mut core::ffi::c_void));
                }
            }
            break '__kf_sw_1;
        },
        65540 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        65541 => '__kf_sw_1: {
            {
                let mut ping: hfi_cmd_ping_pkt = core::mem::zeroed::<hfi_cmd_ping_pkt>();
                core::ptr::write_unaligned(((&raw mut (ping).size)) as *mut u32, (((16u64)) as u32));
                core::ptr::write_unaligned(((&raw mut (ping).pkt_type)) as *mut u32, r#type);
                core::ptr::write_unaligned(((&raw mut (ping).user_data)) as *mut u64, data);
                rc = hfi_write_cmd(client_handle, (((((&raw mut (ping))) as *mut hfi_cmd_ping_pkt)) as *mut core::ffi::c_void));
            }
            break '__kf_sw_1;
        },
        65542 => '__kf_sw_1: {
            {
                let mut reset: hfi_cmd_sys_reset_pkt = core::mem::zeroed::<hfi_cmd_sys_reset_pkt>();
                core::ptr::write_unaligned(((&raw mut (reset).size)) as *mut u32, (((16u64)) as u32));
                core::ptr::write_unaligned(((&raw mut (reset).pkt_type)) as *mut u32, r#type);
                core::ptr::write_unaligned(((&raw mut (reset).user_data)) as *mut u64, data);
                rc = hfi_write_cmd(client_handle, (((((&raw mut (reset))) as *mut hfi_cmd_sys_reset_pkt)) as *mut core::ffi::c_void));
            }
            break '__kf_sw_1;
        },
        16842760 => '__kf_sw_1: {
            {
                let mut handle: hfi_cmd_create_handle = core::mem::zeroed::<hfi_cmd_create_handle>();
                core::ptr::write_unaligned(((&raw mut (handle).size)) as *mut u32, (((28u64)) as u32));
                core::ptr::write_unaligned(((&raw mut (handle).pkt_type)) as *mut u32, r#type);
                core::ptr::write_unaligned(((&raw mut (handle).handle_type)) as *mut u32, ((data) as u32));
                core::ptr::write_unaligned(((&raw mut (handle).user_data1)) as *mut u64, (0 as u64));
                rc = hfi_write_cmd(client_handle, (((((&raw mut (handle))) as *mut hfi_cmd_create_handle)) as *mut core::ffi::c_void));
            }
            break '__kf_sw_1;
        },
        16842766 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (18 as i32), (1 as i32), ((b"hfi_send_system_cmd\0".as_ptr()) as *const u8), (737 as i32), ((b"[%s] command not supported: %u client handle: %d\0".as_ptr()) as *const u8), (((&raw mut (*(hfi)).client_name)) as *mut u8), r#type, client_handle);
 };
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 745
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hfi_get_hw_caps(mut query_buf: *mut core::ffi::c_void) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut query_cmd: *mut cam_icp_query_cap_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_query_cap_cmd);
    if (!(!(query_buf).is_null())) {
        { cam_print_log((3 as i32), (18 as i32), (1 as i32), ((b"hfi_get_hw_caps\0".as_ptr()) as *const u8), (751 as i32), ((b"query buf is NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    query_cmd = ((query_buf) as *mut cam_icp_query_cap_cmd);
    ((*(query_cmd)).fw_version).major = (((18 as i32)) as u32);
    ((*(query_cmd)).fw_version).minor = (((18 as i32)) as u32);
    ((*(query_cmd)).fw_version).revision = (((18 as i32)) as u32);
    ((*(query_cmd)).api_version).major = (((19 as i32)) as u32);
    ((*(query_cmd)).api_version).minor = (((19 as i32)) as u32);
    ((*(query_cmd)).api_version).revision = (((19 as i32)) as u32);
    (*(query_cmd)).num_ipe = (((2 as i32)) as u32);
    (*(query_cmd)).num_bps = (((1 as i32)) as u32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((5 as i32)))) { break '__kf_loop_1; }
            ((*((((&raw mut (*(query_cmd)).dev_ver)) as *mut cam_icp_dev_ver)).wrapping_offset((i) as isize))).dev_type = ((i) as u32);
            (((*((((&raw mut (*(query_cmd)).dev_ver)) as *mut cam_icp_dev_ver)).wrapping_offset((i) as isize))).hw_ver).major = (((((52 as i32)).wrapping_add(i))) as u32);
            (((*((((&raw mut (*(query_cmd)).dev_ver)) as *mut cam_icp_dev_ver)).wrapping_offset((i) as isize))).hw_ver).minor = (((((52 as i32)).wrapping_add(i))) as u32);
            (((*((((&raw mut (*(query_cmd)).dev_ver)) as *mut cam_icp_dev_ver)).wrapping_offset((i) as isize))).hw_ver).incr = (((((52 as i32)).wrapping_add(i))) as u32);
        }
    }
    return (0 as i32);
}

// source line 776
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hfi_get_hw_caps_v2(mut client_handle: i32, mut query_buf: *mut core::ffi::c_void) -> i32 {
    let mut query_cmd: *mut cam_icp_query_cap_cmd_v2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_query_cap_cmd_v2);
    let mut hfi: *mut hfi_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_info);
    let mut rc: i32 = (0 as i32);
    rc = hfi_get_client_info(client_handle, (((&raw mut (hfi))) as *mut *mut hfi_info));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (18 as i32), (1 as i32), ((b"hfi_get_hw_caps_v2\0".as_ptr()) as *const u8), (785 as i32), ((b"Failed to get hfi info rc: %d for hdl: %d\0".as_ptr()) as *const u8), rc, client_handle);
 };
        return rc;
    }
    if (!(!(query_buf).is_null())) {
        { cam_print_log((3 as i32), (18 as i32), (1 as i32), ((b"hfi_get_hw_caps_v2\0".as_ptr()) as *const u8), (790 as i32), ((b"[%s] query cap buf is NULL\0".as_ptr()) as *const u8), (((&raw mut (*(hfi)).client_name)) as *mut u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    query_cmd = ((query_buf) as *mut cam_icp_query_cap_cmd_v2);
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(query_cmd)).fw_version)) as *mut cam_icp_ver)).major)) as *mut u32, (((((*(hfi)).fw_version) & ((4278190080 as u32)))) >> (((24 as i32)) as u32)));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(query_cmd)).fw_version)) as *mut cam_icp_ver)).minor)) as *mut u32, (((((*(hfi)).fw_version) & ((((16711680 as i32)) as u32)))) >> (((16 as i32)) as u32)));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(query_cmd)).fw_version)) as *mut cam_icp_ver)).revision)) as *mut u32, (((*(hfi)).fw_version) & ((((65535 as i32)) as u32))));
    return (0 as i32);
}

// source line 802
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_hfi_resume(mut client_handle: i32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut hfi: *mut hfi_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_info);
    let mut hfi_mem: *mut hfi_mem_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_mem_info);
    let mut status: u32 = (0 as u32);
    let mut icp_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    rc = hfi_get_client_info(client_handle, (((&raw mut (hfi))) as *mut *mut hfi_info));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (18 as i32), (1 as i32), ((b"cam_hfi_resume\0".as_ptr()) as *const u8), (813 as i32), ((b"Failed to get hfi info rc: %d for hdl:%d\0".as_ptr()) as *const u8), rc, client_handle);
 };
        return rc;
    }
    icp_base = hfi_iface_addr(hfi);
    if (!(!(icp_base).is_null())) {
        { cam_print_log((3 as i32), (18 as i32), (1 as i32), ((b"cam_hfi_resume\0".as_ptr()) as *const u8), (821 as i32), ((b"[%s] Invalid HFI interface address for hdl:%d\0".as_ptr()) as *const u8), (((&raw mut (*(hfi)).client_name)) as *mut u8), client_handle);
 };
        return ((22 as i32)).wrapping_neg();
    }
    hfi_mem = (((&raw mut (*(hfi)).map)) as *mut hfi_mem_info);
    cam_io_w_mb(((*(hfi_mem)).qtbl).iova, (((icp_base) as *mut u8).wrapping_offset(((24 as i32)) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb(((*(hfi_mem)).sfr_buf).iova, (((icp_base) as *mut u8).wrapping_offset(((40 as i32)) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb(((*(hfi_mem)).shmem).iova, (((icp_base) as *mut u8).wrapping_offset(((16 as i32)) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb(((((*(hfi_mem)).shmem).len) as u32), (((icp_base) as *mut u8).wrapping_offset(((20 as i32)) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb(((*(hfi_mem)).sec_heap).iova, (((icp_base) as *mut u8).wrapping_offset(((28 as i32)) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb(((((*(hfi_mem)).sec_heap).len) as u32), (((icp_base) as *mut u8).wrapping_offset(((32 as i32)) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb(((*(hfi_mem)).qdss).iova, (((icp_base) as *mut u8).wrapping_offset(((44 as i32)) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb(((((*(hfi_mem)).qdss).len) as u32), (((icp_base) as *mut u8).wrapping_offset(((48 as i32)) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb(((*(hfi_mem)).io_mem).iova, (((icp_base) as *mut u8).wrapping_offset(((52 as i32)) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb(((((*(hfi_mem)).io_mem).len) as u32), (((icp_base) as *mut u8).wrapping_offset(((56 as i32)) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb(((*(hfi_mem)).io_mem2).iova, (((icp_base) as *mut u8).wrapping_offset(((60 as i32)) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb(((((*(hfi_mem)).io_mem2).len) as u32), (((icp_base) as *mut u8).wrapping_offset(((64 as i32)) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb(((*(hfi_mem)).fw_uncached).iova, (((icp_base) as *mut u8).wrapping_offset(((68 as i32)) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb(((((*(hfi_mem)).fw_uncached).len) as u32), (((icp_base) as *mut u8).wrapping_offset(((72 as i32)) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb(((*(hfi_mem)).device_mem).iova, (((icp_base) as *mut u8).wrapping_offset(((76 as i32)) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb(((((*(hfi_mem)).device_mem).len) as u32), (((icp_base) as *mut u8).wrapping_offset(((80 as i32)) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb((((1 as i32)) as u32), (((icp_base) as *mut u8).wrapping_offset(((8 as i32)) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((262144 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (18 as i32), (4 as i32), ((b"cam_hfi_resume\0".as_ptr()) as *const u8), (867 as i32), ((b"IO1 : [0x%x 0x%x] IO2 [0x%x 0x%x]\0".as_ptr()) as *const u8), ((*(hfi_mem)).io_mem).iova, ((*(hfi_mem)).io_mem).len, ((*(hfi_mem)).io_mem2).iova, ((*(hfi_mem)).io_mem2).len);
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((262144 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (18 as i32), (4 as i32), ((b"cam_hfi_resume\0".as_ptr()) as *const u8), (871 as i32), ((b"FwUncached : [0x%x 0x%x] Shared [0x%x 0x%x]\0".as_ptr()) as *const u8), ((*(hfi_mem)).fw_uncached).iova, ((*(hfi_mem)).fw_uncached).len, ((*(hfi_mem)).shmem).iova, ((*(hfi_mem)).shmem).len);
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((262144 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (18 as i32), (4 as i32), ((b"cam_hfi_resume\0".as_ptr()) as *const u8), (875 as i32), ((b"SecHeap : [0x%x 0x%x] QDSS [0x%x 0x%x]\0".as_ptr()) as *const u8), ((*(hfi_mem)).sec_heap).iova, ((*(hfi_mem)).sec_heap).len, ((*(hfi_mem)).qdss).iova, ((*(hfi_mem)).qdss).len);
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((262144 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (18 as i32), (4 as i32), ((b"cam_hfi_resume\0".as_ptr()) as *const u8), (880 as i32), ((b"QTbl : [0x%x 0x%x] Sfr [0x%x 0x%x] Device [0x%x 0x%x]\0".as_ptr()) as *const u8), ((*(hfi_mem)).qtbl).iova, ((*(hfi_mem)).qtbl).len, ((*(hfi_mem)).sfr_buf).iova, ((*(hfi_mem)).sfr_buf).len, ((*(hfi_mem)).device_mem).iova, ((*(hfi_mem)).device_mem).len);
 };
}
 };
    if (cam_common_read_poll_timeout((((icp_base) as *mut u8).wrapping_offset(((12 as i32)) as isize) as *mut core::ffi::c_void), (((10 as i32)) as u64), (((1500000 as i32)) as u64), (!((0 as u32))), (((1 as i32)) as u32), (((&raw mut (status))) as *mut u32))) != 0 {
        { cam_print_log((3 as i32), (18 as i32), (1 as i32), ((b"cam_hfi_resume\0".as_ptr()) as *const u8), (887 as i32), ((b"[%s] response poll timed out: status=0x%08x hfi hdl: %d\0".as_ptr()) as *const u8), (((&raw mut (*(hfi)).client_name)) as *mut u8), status, client_handle);
 };
        return ((110 as i32)).wrapping_neg();
    }
    hfi_irq_enable(hfi);
    { if core::hint::unlikely((((((debug_mdl) & ((262144 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (18 as i32), (4 as i32), ((b"cam_hfi_resume\0".as_ptr()) as *const u8), (894 as i32), ((b"[%s] hfi hdl: %d fw version : [0x%x]\0".as_ptr()) as *const u8), (((&raw mut (*(hfi)).client_name)) as *mut u8), client_handle, (*(hfi)).fw_version);
 };
}
 };
    return rc;
}

// source line 899
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_hfi_init(mut client_handle: i32, mut hfi_mem: *mut hfi_mem_info, mut hfi_ops: *const hfi_ops, mut r#priv: *mut core::ffi::c_void, mut event_driven_mode: u8) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    let mut hfi: *mut hfi_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_info);
    let mut qtbl: *mut hfi_qtbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_qtbl);
    let mut qtbl_hdr: *mut hfi_qtbl_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_qtbl_hdr);
    let mut cmd_q_hdr: *mut hfi_q_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_q_hdr);
    let mut msg_q_hdr: *mut hfi_q_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_q_hdr);
    let mut dbg_q_hdr: *mut hfi_q_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_q_hdr);
    let mut sfr_buffer: *mut sfr_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sfr_buf);
    let mut icp_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_regions_fail: {
        rc = (0 as i32);
        status = (0 as u32);
        hfi = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_info);
        rc = hfi_get_client_info(client_handle, (((&raw mut (hfi))) as *mut *mut hfi_info));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (18 as i32), (1 as i32), ((b"cam_hfi_init\0".as_ptr()) as *const u8), (915 as i32), ((b"Failed to get hfi info rc: %d for hdl %d\0".as_ptr()) as *const u8), rc, client_handle);
 };
            return rc;
        }
        if (((((!(!(hfi_mem).is_null()))) || ((!(!(hfi_ops).is_null()))))) || ((!(!(r#priv).is_null())))) {
            { cam_print_log((3 as i32), (18 as i32), (1 as i32), ((b"cam_hfi_init\0".as_ptr()) as *const u8), (922 as i32), ((b"[%s] Invalid arg: hfi_mem=%pK hfi_ops=%pK priv=%pK hfi hdl:%d\0".as_ptr()) as *const u8), (((&raw mut (*(hfi)).client_name)) as *mut u8), hfi_mem, hfi_ops, r#priv, client_handle);
 };
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(hfi)).cmd_q_lock)) as *mut mutex));
        mutex_lock((((&raw mut (*(hfi)).msg_q_lock)) as *mut mutex));
        mutex_lock((((&raw mut (*(hfi)).dbg_q_lock)) as *mut mutex));
        (*(hfi)).hfi_state = (((1 as i32)) as u8);
        memcpy((((((&raw mut (*(hfi)).map)) as *mut hfi_mem_info)) as *mut core::ffi::c_void), ((hfi_mem) as *const core::ffi::c_void), (288u64));
        qtbl = ((((*(hfi_mem)).qtbl).kva) as *mut hfi_qtbl);
        qtbl_hdr = (((&raw mut (*(qtbl)).q_tbl_hdr)) as *mut hfi_qtbl_hdr);
        core::ptr::write_unaligned(((&raw mut (*(qtbl_hdr)).qtbl_version)) as *mut u32, (4294967295 as u32));
        core::ptr::write_unaligned(((&raw mut (*(qtbl_hdr)).qtbl_size)) as *mut u32, (((3848u64)) as u32));
        core::ptr::write_unaligned(((&raw mut (*(qtbl_hdr)).qtbl_qhdr0_offset)) as *mut u32, (((24 as u64)) as u32));
        core::ptr::write_unaligned(((&raw mut (*(qtbl_hdr)).qtbl_qhdr_size)) as *mut u32, (((956u64)) as u32));
        core::ptr::write_unaligned(((&raw mut (*(qtbl_hdr)).qtbl_num_q)) as *mut u32, (((3 as i32)) as u32));
        core::ptr::write_unaligned(((&raw mut (*(qtbl_hdr)).qtbl_num_active_q)) as *mut u32, (((3 as i32)) as u32));
        cmd_q_hdr = (((((((&raw mut (*(qtbl)).q_hdr)) as *mut hfi_q_hdr)).wrapping_offset(((0 as i32)) as isize))) as *mut hfi_q_hdr);
        (*(cmd_q_hdr)).qhdr_status = (((1 as i32)) as u32);
        (*(cmd_q_hdr)).qhdr_start_addr = ((*(hfi_mem)).cmd_q).iova;
        (*(cmd_q_hdr)).qhdr_q_size = (((2048 as i32)) as u32);
        (*(cmd_q_hdr)).qhdr_pkt_size = (0 as u32);
        (*(cmd_q_hdr)).qhdr_pkt_drop_cnt = (0 as u32);
        (*(cmd_q_hdr)).qhdr_read_idx = (0 as u32);
        (*(cmd_q_hdr)).qhdr_write_idx = (0 as u32);
        msg_q_hdr = (((((((&raw mut (*(qtbl)).q_hdr)) as *mut hfi_q_hdr)).wrapping_offset(((1 as i32)) as isize))) as *mut hfi_q_hdr);
        (*(msg_q_hdr)).qhdr_status = (((1 as i32)) as u32);
        (*(msg_q_hdr)).qhdr_start_addr = ((*(hfi_mem)).msg_q).iova;
        (*(msg_q_hdr)).qhdr_q_size = (((2048 as i32)) as u32);
        (*(msg_q_hdr)).qhdr_pkt_size = (0 as u32);
        (*(msg_q_hdr)).qhdr_pkt_drop_cnt = (0 as u32);
        (*(msg_q_hdr)).qhdr_read_idx = (0 as u32);
        (*(msg_q_hdr)).qhdr_write_idx = (0 as u32);
        dbg_q_hdr = (((((((&raw mut (*(qtbl)).q_hdr)) as *mut hfi_q_hdr)).wrapping_offset(((2 as i32)) as isize))) as *mut hfi_q_hdr);
        (*(dbg_q_hdr)).qhdr_status = (((1 as i32)) as u32);
        (*(dbg_q_hdr)).qhdr_start_addr = ((*(hfi_mem)).dbg_q).iova;
        (*(dbg_q_hdr)).qhdr_q_size = (((25600 as i32)) as u32);
        (*(dbg_q_hdr)).qhdr_pkt_size = (0 as u32);
        (*(dbg_q_hdr)).qhdr_pkt_drop_cnt = (0 as u32);
        (*(dbg_q_hdr)).qhdr_read_idx = (0 as u32);
        (*(dbg_q_hdr)).qhdr_write_idx = (0 as u32);
        sfr_buffer = ((((*(hfi_mem)).sfr_buf).kva) as *mut sfr_buf);
        (*(sfr_buffer)).size = (((4096 as i32)) as u32);
        match ((((event_driven_mode) as i32)) as i128) {
            0 => '__kf_sw_1: {
                (*(cmd_q_hdr)).qhdr_type = (0 as u32);
                (*(cmd_q_hdr)).qhdr_rx_wm = (((1 as i32)) as u32);
                (*(cmd_q_hdr)).qhdr_tx_wm = (((1 as i32)) as u32);
                (*(cmd_q_hdr)).qhdr_rx_req = (((1 as i32)) as u32);
                (*(cmd_q_hdr)).qhdr_tx_req = (0 as u32);
                (*(cmd_q_hdr)).qhdr_rx_irq_status = (0 as u32);
                (*(cmd_q_hdr)).qhdr_tx_irq_status = (0 as u32);
                (*(msg_q_hdr)).qhdr_type = (((1 as i32)) as u32);
                (*(msg_q_hdr)).qhdr_rx_wm = (((1 as i32)) as u32);
                (*(msg_q_hdr)).qhdr_tx_wm = (((1 as i32)) as u32);
                (*(msg_q_hdr)).qhdr_rx_req = (((1 as i32)) as u32);
                (*(msg_q_hdr)).qhdr_tx_req = (0 as u32);
                (*(msg_q_hdr)).qhdr_rx_irq_status = (0 as u32);
                (*(msg_q_hdr)).qhdr_tx_irq_status = (0 as u32);
                (*(dbg_q_hdr)).qhdr_type = (((2 as i32)) as u32);
                (*(dbg_q_hdr)).qhdr_rx_wm = (((1 as i32)) as u32);
                (*(dbg_q_hdr)).qhdr_tx_wm = (((1024 as i32)) as u32);
                (*(dbg_q_hdr)).qhdr_rx_req = (0 as u32);
                (*(dbg_q_hdr)).qhdr_tx_req = (0 as u32);
                (*(dbg_q_hdr)).qhdr_rx_irq_status = (0 as u32);
                (*(dbg_q_hdr)).qhdr_tx_irq_status = (0 as u32);
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                (*(cmd_q_hdr)).qhdr_type = (((33685504 as i32)) as u32);
                (*(msg_q_hdr)).qhdr_type = (((33685505 as i32)) as u32);
                (*(dbg_q_hdr)).qhdr_type = (((33685506 as i32)) as u32);
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                (*(cmd_q_hdr)).qhdr_type = (((16842752 as i32)) as u32);
                (*(cmd_q_hdr)).qhdr_rx_wm = (((1 as i32)) as u32);
                (*(cmd_q_hdr)).qhdr_tx_wm = (((1 as i32)) as u32);
                (*(cmd_q_hdr)).qhdr_rx_req = (0 as u32);
                (*(cmd_q_hdr)).qhdr_tx_req = (((1 as i32)) as u32);
                (*(cmd_q_hdr)).qhdr_rx_irq_status = (0 as u32);
                (*(cmd_q_hdr)).qhdr_tx_irq_status = (0 as u32);
                (*(msg_q_hdr)).qhdr_type = (((16842753 as i32)) as u32);
                (*(msg_q_hdr)).qhdr_rx_wm = (((1 as i32)) as u32);
                (*(msg_q_hdr)).qhdr_tx_wm = (((1 as i32)) as u32);
                (*(msg_q_hdr)).qhdr_rx_req = (((1 as i32)) as u32);
                (*(msg_q_hdr)).qhdr_tx_req = (0 as u32);
                (*(msg_q_hdr)).qhdr_rx_irq_status = (0 as u32);
                (*(msg_q_hdr)).qhdr_tx_irq_status = (0 as u32);
                (*(dbg_q_hdr)).qhdr_type = (((16842754 as i32)) as u32);
                (*(dbg_q_hdr)).qhdr_rx_wm = (((1 as i32)) as u32);
                (*(dbg_q_hdr)).qhdr_tx_wm = (((1024 as i32)) as u32);
                (*(dbg_q_hdr)).qhdr_rx_req = (0 as u32);
                (*(dbg_q_hdr)).qhdr_tx_req = (0 as u32);
                (*(dbg_q_hdr)).qhdr_rx_irq_status = (0 as u32);
                (*(dbg_q_hdr)).qhdr_tx_irq_status = (0 as u32);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                { cam_print_log((3 as i32), (18 as i32), (1 as i32), ((b"cam_hfi_init\0".as_ptr()) as *const u8), (1043 as i32), ((b"[%s] Invalid event driven mode :%u for hdl:%d\0".as_ptr()) as *const u8), (((&raw mut (*(hfi)).client_name)) as *mut u8), ((event_driven_mode) as i32), client_handle);
 };
                break '__kf_sw_1;
            },
        }
        (*(hfi)).ops = (*(hfi_ops));
        (*(hfi)).r#priv = r#priv;
        icp_base = hfi_iface_addr(hfi);
        if (!(!(icp_base).is_null())) {
            { cam_print_log((3 as i32), (18 as i32), (1 as i32), ((b"cam_hfi_init\0".as_ptr()) as *const u8), (1053 as i32), ((b"[%s] Invalid HFI interface address for hdl: %d\0".as_ptr()) as *const u8), (((&raw mut (*(hfi)).client_name)) as *mut u8), client_handle);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_regions_fail;
        }
        cam_io_w_mb(((*(hfi_mem)).qtbl).iova, (((icp_base) as *mut u8).wrapping_offset(((24 as i32)) as isize) as *mut core::ffi::c_void));
        cam_io_w_mb(((*(hfi_mem)).sfr_buf).iova, (((icp_base) as *mut u8).wrapping_offset(((40 as i32)) as isize) as *mut core::ffi::c_void));
        cam_io_w_mb(((*(hfi_mem)).shmem).iova, (((icp_base) as *mut u8).wrapping_offset(((16 as i32)) as isize) as *mut core::ffi::c_void));
        cam_io_w_mb(((((*(hfi_mem)).shmem).len) as u32), (((icp_base) as *mut u8).wrapping_offset(((20 as i32)) as isize) as *mut core::ffi::c_void));
        cam_io_w_mb(((*(hfi_mem)).sec_heap).iova, (((icp_base) as *mut u8).wrapping_offset(((28 as i32)) as isize) as *mut core::ffi::c_void));
        cam_io_w_mb(((((*(hfi_mem)).sec_heap).len) as u32), (((icp_base) as *mut u8).wrapping_offset(((32 as i32)) as isize) as *mut core::ffi::c_void));
        cam_io_w_mb(((*(hfi_mem)).qdss).iova, (((icp_base) as *mut u8).wrapping_offset(((44 as i32)) as isize) as *mut core::ffi::c_void));
        cam_io_w_mb(((((*(hfi_mem)).qdss).len) as u32), (((icp_base) as *mut u8).wrapping_offset(((48 as i32)) as isize) as *mut core::ffi::c_void));
        cam_io_w_mb(((*(hfi_mem)).io_mem).iova, (((icp_base) as *mut u8).wrapping_offset(((52 as i32)) as isize) as *mut core::ffi::c_void));
        cam_io_w_mb(((((*(hfi_mem)).io_mem).len) as u32), (((icp_base) as *mut u8).wrapping_offset(((56 as i32)) as isize) as *mut core::ffi::c_void));
        cam_io_w_mb(((*(hfi_mem)).io_mem2).iova, (((icp_base) as *mut u8).wrapping_offset(((60 as i32)) as isize) as *mut core::ffi::c_void));
        cam_io_w_mb(((((*(hfi_mem)).io_mem2).len) as u32), (((icp_base) as *mut u8).wrapping_offset(((64 as i32)) as isize) as *mut core::ffi::c_void));
        cam_io_w_mb(((*(hfi_mem)).fw_uncached).iova, (((icp_base) as *mut u8).wrapping_offset(((68 as i32)) as isize) as *mut core::ffi::c_void));
        cam_io_w_mb(((((*(hfi_mem)).fw_uncached).len) as u32), (((icp_base) as *mut u8).wrapping_offset(((72 as i32)) as isize) as *mut core::ffi::c_void));
        cam_io_w_mb(((*(hfi_mem)).device_mem).iova, (((icp_base) as *mut u8).wrapping_offset(((76 as i32)) as isize) as *mut core::ffi::c_void));
        cam_io_w_mb(((((*(hfi_mem)).device_mem).len) as u32), (((icp_base) as *mut u8).wrapping_offset(((80 as i32)) as isize) as *mut core::ffi::c_void));
        { if core::hint::unlikely((((((debug_mdl) & ((262144 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (18 as i32), (4 as i32), ((b"cam_hfi_init\0".as_ptr()) as *const u8), (1092 as i32), ((b"[%s] HFI handle: %d\0".as_ptr()) as *const u8), (((&raw mut (*(hfi)).client_name)) as *mut u8), client_handle);
 };
}
 };
        { if core::hint::unlikely((((((debug_mdl) & ((262144 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (18 as i32), (4 as i32), ((b"cam_hfi_init\0".as_ptr()) as *const u8), (1096 as i32), ((b"IO1 : [0x%x 0x%x] IO2 [0x%x 0x%x]\0".as_ptr()) as *const u8), ((*(hfi_mem)).io_mem).iova, ((*(hfi_mem)).io_mem).len, ((*(hfi_mem)).io_mem2).iova, ((*(hfi_mem)).io_mem2).len);
 };
}
 };
        { if core::hint::unlikely((((((debug_mdl) & ((262144 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (18 as i32), (4 as i32), ((b"cam_hfi_init\0".as_ptr()) as *const u8), (1100 as i32), ((b"FwUncached : [0x%x 0x%x] Shared [0x%x 0x%x]\0".as_ptr()) as *const u8), ((*(hfi_mem)).fw_uncached).iova, ((*(hfi_mem)).fw_uncached).len, ((*(hfi_mem)).shmem).iova, ((*(hfi_mem)).shmem).len);
 };
}
 };
        { if core::hint::unlikely((((((debug_mdl) & ((262144 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (18 as i32), (4 as i32), ((b"cam_hfi_init\0".as_ptr()) as *const u8), (1104 as i32), ((b"SecHeap : [0x%x 0x%x] QDSS [0x%x 0x%x]\0".as_ptr()) as *const u8), ((*(hfi_mem)).sec_heap).iova, ((*(hfi_mem)).sec_heap).len, ((*(hfi_mem)).qdss).iova, ((*(hfi_mem)).qdss).len);
 };
}
 };
        { if core::hint::unlikely((((((debug_mdl) & ((262144 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (18 as i32), (4 as i32), ((b"cam_hfi_init\0".as_ptr()) as *const u8), (1109 as i32), ((b"QTbl : [0x%x 0x%x] Sfr [0x%x 0x%x] Device [0x%x 0x%x]\0".as_ptr()) as *const u8), ((*(hfi_mem)).qtbl).iova, ((*(hfi_mem)).qtbl).len, ((*(hfi_mem)).sfr_buf).iova, ((*(hfi_mem)).sfr_buf).len, ((*(hfi_mem)).device_mem).iova, ((*(hfi_mem)).device_mem).len);
 };
}
 };
        if cam_presil_mode_enabled() {
            cam_hfi_presil_setup(hfi_mem);
        }
        cam_io_w_mb((((1 as i32)) as u32), (((icp_base) as *mut u8).wrapping_offset(((8 as i32)) as isize) as *mut core::ffi::c_void));
        if cam_presil_mode_enabled() {
            cam_hfi_presil_set_init_request();
        }
        if (cam_common_read_poll_timeout((((icp_base) as *mut u8).wrapping_offset(((12 as i32)) as isize) as *mut core::ffi::c_void), (((10 as i32)) as u64), (((1500000 as i32)) as u64), (!((0 as u32))), (((1 as i32)) as u32), (((&raw mut (status))) as *mut u32))) != 0 {
            { cam_print_log((3 as i32), (18 as i32), (1 as i32), ((b"cam_hfi_init\0".as_ptr()) as *const u8), (1125 as i32), ((b"[%s] hfi hdl:%u response poll timed out: status=0x%08x\0".as_ptr()) as *const u8), (((&raw mut (*(hfi)).client_name)) as *mut u8), client_handle, status);
 };
            rc = ((110 as i32)).wrapping_neg();
            break '__lbl_regions_fail;
        }
        (*(hfi)).fw_version = cam_io_r((((icp_base) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void));
        { if core::hint::unlikely((((((debug_mdl) & ((262144 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (18 as i32), (4 as i32), ((b"cam_hfi_init\0".as_ptr()) as *const u8), (1132 as i32), ((b"[%s] ICP fw version: 0x%x\0".as_ptr()) as *const u8), (((&raw mut (*(hfi)).client_name)) as *mut u8), (*(hfi)).fw_version);
 };
}
 };
        (*(hfi)).cmd_q_state = ((1 as i32)) != 0;
        (*(hfi)).msg_q_state = ((1 as i32)) != 0;
        (*(hfi)).dbg_q_state = ((1 as i32)) != 0;
        (*(hfi)).hfi_state = (((2 as i32)) as u8);
        hfi_irq_enable(hfi);
        mutex_unlock((((&raw mut (*(hfi)).dbg_q_lock)) as *mut mutex));
        mutex_unlock((((&raw mut (*(hfi)).msg_q_lock)) as *mut mutex));
        mutex_unlock((((&raw mut (*(hfi)).cmd_q_lock)) as *mut mutex));
        return rc;
    } // label: regions_fail
    mutex_unlock((((&raw mut (*(hfi)).dbg_q_lock)) as *mut mutex));
    mutex_unlock((((&raw mut (*(hfi)).msg_q_lock)) as *mut mutex));
    mutex_unlock((((&raw mut (*(hfi)).cmd_q_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 1154
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_hfi_deinit(mut client_handle: i32) {
    let mut hfi: *mut hfi_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_info);
    let mut rc: i32 = hfi_get_client_info(client_handle, (((&raw mut (hfi))) as *mut *mut hfi_info));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (18 as i32), (1 as i32), ((b"cam_hfi_deinit\0".as_ptr()) as *const u8), (1162 as i32), ((b"Failed to get hfi info rc: %d for hdl: %d\0".as_ptr()) as *const u8), rc, client_handle);
 };
        return;
    }
    if cam_presil_mode_enabled() {
        { if core::hint::unlikely((((((debug_mdl) & ((262144 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (18 as i32), (4 as i32), ((b"cam_hfi_deinit\0".as_ptr()) as *const u8), (1169 as i32), ((b"[%s] HFI hdl: %d SYS_RESET Needed in presil for back to back hfi_init success\0".as_ptr()) as *const u8), (((&raw mut (*(hfi)).client_name)) as *mut u8), client_handle);
 };
}
 };
        hfi_send_system_cmd(client_handle, (((65542 as i32)) as u32), (0 as u64), (0 as u32));
    }
    mutex_lock((((&raw mut (*(hfi)).cmd_q_lock)) as *mut mutex));
    mutex_lock((((&raw mut (*(hfi)).msg_q_lock)) as *mut mutex));
    mutex_lock((((&raw mut (*(hfi)).dbg_q_lock)) as *mut mutex));
    (*(hfi)).hfi_state = (0 as u8);
    (*(hfi)).cmd_q_state = ((0 as i32)) != 0;
    (*(hfi)).msg_q_state = ((0 as i32)) != 0;
    (*(hfi)).dbg_q_state = ((0 as i32)) != 0;
    mutex_unlock((((&raw mut (*(hfi)).dbg_q_lock)) as *mut mutex));
    mutex_unlock((((&raw mut (*(hfi)).cmd_q_lock)) as *mut mutex));
    mutex_unlock((((&raw mut (*(hfi)).msg_q_lock)) as *mut mutex));
    memset((((((&raw mut (*(hfi)).map)) as *mut hfi_mem_info)) as *mut core::ffi::c_void), (0 as i32), (288u64));
    memset((((((&raw mut (*(hfi)).ops)) as *mut hfi_ops)) as *mut core::ffi::c_void), (0 as i32), (24u64));
    (*(hfi)).smem_size = (0 as u32);
    (*(hfi)).uncachedheap_size = (0 as u32);
    memset((((((&raw mut (*(hfi)).msgpacket_buf)) as *mut u32)) as *mut core::ffi::c_void), (0 as i32), (4u64));
    (*(hfi)).r#priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (*(hfi)).dbg_lvl = (0 as u64);
}

// source line 1195
unsafe extern "C" fn hfi_get_free_index(mut free_index: *mut u32) -> i32 {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (g_hfi).hfi)) as *mut *mut hfi_info)).wrapping_offset((i) as isize))).is_null())) {
                (*(free_index)) = ((i) as u32);
                return (0 as i32);
            }
        }
    }
    return ((87 as i32)).wrapping_neg();
}

// source line 1209
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_hfi_register(mut client_handle: *mut i32, mut client_name: *const u8) -> i32 {
    let mut hfi: *mut hfi_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_info);
    let mut hfi_index: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__1: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__2: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_failed_hfi_register: {
        '__lbl_hfi_failed_state: {
            hfi = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_info);
            rc = (0 as i32);
            if (!(!(client_handle).is_null())) {
                { cam_print_log((3 as i32), (18 as i32), (1 as i32), ((b"cam_hfi_register\0".as_ptr()) as *const u8), (1215 as i32), ((b"Client handle is NULL\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
            mutex_lock((((&raw mut (g_hfi_lock))) as *mut mutex));
            if (((*(client_handle))) < ((2 as i32))) {
                rc = hfi_get_client_info((*(client_handle)), (((&raw mut (hfi))) as *mut *mut hfi_info));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (18 as i32), (1 as i32), ((b"cam_hfi_register\0".as_ptr()) as *const u8), (1224 as i32), ((b"Unable to retrieve existing hfi info for handle:%d\0".as_ptr()) as *const u8), (*(client_handle)));
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_failed_hfi_register;
                }
                { cam_print_log((3 as i32), (18 as i32), (1 as i32), ((b"cam_hfi_register\0".as_ptr()) as *const u8), (1230 as i32), ((b"[%s] HFI client handle:%d is already established\0".as_ptr()) as *const u8), (((&raw mut (*(hfi)).client_name)) as *mut u8), (*(client_handle)));
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_failed_hfi_register;
            }
            rc = hfi_get_free_index((((((&raw mut (hfi_index))) as *mut i32)) as *mut u32));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (18 as i32), (1 as i32), ((b"cam_hfi_register\0".as_ptr()) as *const u8), (1237 as i32), ((b"No available hfi slots rc:%d\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_failed_hfi_register;
            }
            hfi = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((968u64), (3264 as u32), ((b"cam_hfi_register\0".as_ptr()) as *const u8), (1241 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((968u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((968u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut hfi_info);
            if (!(!(hfi).is_null())) {
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_failed_hfi_register;
            }
            if (((((*(hfi)).hfi_state) as i32)) != ((0 as i32))) {
                { cam_print_log((3 as i32), (18 as i32), (1 as i32), ((b"cam_hfi_register\0".as_ptr()) as *const u8), (1249 as i32), ((b"hfi_init: invalid state: %u hfi idx: %u\0".as_ptr()) as *const u8), (((*(hfi)).hfi_state) as i32), hfi_index);
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_hfi_failed_state;
            }
            (*((((&raw mut (g_hfi).hfi)) as *mut *mut hfi_info)).wrapping_offset((hfi_index) as isize)) = hfi;
            { let __lp = ((&raw mut (g_hfi).num_hfi)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            (*(client_handle)) = hfi_index;
            memcpy((((((&raw mut (*(hfi)).client_name)) as *mut u8)) as *mut core::ffi::c_void), ((client_name) as *const core::ffi::c_void), (((32 as i32)) as u64));
            mutex_unlock((((&raw mut (g_hfi_lock))) as *mut mutex));
            {
                __mutex_init((((&raw mut (*(hfi)).cmd_q_lock)) as *mut mutex), ((b"&hfi->cmd_q_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
            }
            {
                __mutex_init((((&raw mut (*(hfi)).msg_q_lock)) as *mut mutex), ((b"&hfi->msg_q_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__1))) as *mut lock_class_key));
            }
            {
                __mutex_init((((&raw mut (*(hfi)).dbg_q_lock)) as *mut mutex), ((b"&hfi->dbg_q_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__2))) as *mut lock_class_key));
            }
            return rc;
        } // label: hfi_failed_state
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((hfi) as *const core::ffi::c_void)); } } else { { kvfree(((hfi) as *const core::ffi::c_void)); } });
    } // label: failed_hfi_register
    mutex_unlock((((&raw mut (g_hfi_lock))) as *mut mutex));
    return rc;
    0 as i32
}

// source line 1273
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_hfi_unregister(mut client_handle: *mut i32) -> i32 {
    let mut hfi: *mut hfi_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_info);
    let mut idx: u32 = 0 as u32;
    let mut rc: i32 = hfi_get_client_info((*(client_handle)), (((&raw mut (hfi))) as *mut *mut hfi_info));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (18 as i32), (1 as i32), ((b"cam_hfi_unregister\0".as_ptr()) as *const u8), (1282 as i32), ((b"Failed to get hfi info rc: %d for hdl: %d\0".as_ptr()) as *const u8), rc, client_handle);
 };
        return rc;
    }
    mutex_lock((((&raw mut (g_hfi_lock))) as *mut mutex));
    mutex_destroy((((&raw mut (*(hfi)).dbg_q_lock)) as *mut mutex));
    mutex_destroy((((&raw mut (*(hfi)).msg_q_lock)) as *mut mutex));
    mutex_destroy((((&raw mut (*(hfi)).cmd_q_lock)) as *mut mutex));
    if core::hint::likely((!(((((((hfi) as *mut core::ffi::c_void)) as u64)) <= ((((((16 as i32)) as *mut core::ffi::c_void)) as u64)))))) {
        memset(((hfi) as *mut core::ffi::c_void), (0 as i32), (968u64));
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((hfi) as *mut core::ffi::c_void)) as *const core::ffi::c_void)); } } else { { kvfree(((((hfi) as *mut core::ffi::c_void)) as *const core::ffi::c_void)); } });
    }
    idx = (((*(client_handle))) as u32);
    (*((((&raw mut (g_hfi).hfi)) as *mut *mut hfi_info)).wrapping_offset((idx) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_info);
    { let __lp = ((&raw mut (g_hfi).num_hfi)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    mutex_unlock((((&raw mut (g_hfi_lock))) as *mut mutex));
    (*(client_handle)) = (2 as i32);
    return (0 as i32);
}

// source line 1423
unsafe extern "C" fn cam_hfi_presil_setup(mut hfi_mem: *mut hfi_mem_info) -> i32 {
    return (0 as i32);
}

// source line 1428
unsafe extern "C" fn cam_hfi_presil_set_init_request() -> i32 {
    return (0 as i32);
}

