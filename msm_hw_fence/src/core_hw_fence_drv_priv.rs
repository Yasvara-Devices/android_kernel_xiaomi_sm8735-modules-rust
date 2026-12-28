// ===========================================================================
// LAYER 1: Module Core Logic — hw_fence_drv_priv
// Source: qcom/opensource/mm-drivers/hw_fence/src/hw_fence_drv_priv.c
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
    pub static mut hw_fence_dbg_ops: dma_fence_ops = unsafe { { let mut __init: dma_fence_ops = core::mem::zeroed();
__init.get_driver_name = Some(hw_fence_dbg_get_driver_name);
__init.get_timeline_name = Some(hw_fence_dbg_get_timeline_name);
__init.enable_signaling = Some(hw_fence_dbg_enable_signaling);
__init.wait = Some(dma_fence_default_wait);
__init.release = Some(hw_fence_dbg_release);
__init } };
}
use __globals::hw_fence_dbg_ops;

// source line 50
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_get_qtime(mut drv_data: *mut hw_fence_driver_data) -> u64 {
    return ((arch_timer_read_counter).unwrap_unchecked())();
}

// source line 60
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_get_queue_idx_ptrs(mut drv_data: *mut hw_fence_driver_data, mut va_header: *mut core::ffi::c_void, mut rd_idx_ptr: *mut *mut u32, mut wr_idx_ptr: *mut *mut u32, mut tx_wm_ptr: *mut *mut u32) {
    let mut hfi_header: *mut msm_hw_fence_hfi_queue_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence_hfi_queue_header);
    let mut hfi_header_v2: *mut msm_hw_fence_hfi_queue_header_v2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence_hfi_queue_header_v2);
    if (*(drv_data)).has_soccp {
        hfi_header_v2 = ((va_header) as *mut msm_hw_fence_hfi_queue_header_v2);
        (*(rd_idx_ptr)) = (((&raw mut (*(hfi_header_v2)).read_index)) as *mut u32);
        (*(wr_idx_ptr)) = (((&raw mut (*(hfi_header_v2)).write_index)) as *mut u32);
        if !(tx_wm_ptr).is_null() {
            (*(tx_wm_ptr)) = (((&raw mut (*(hfi_header_v2)).tx_wm)) as *mut u32);
        }
    } else {
        hfi_header = ((va_header) as *mut msm_hw_fence_hfi_queue_header);
        (*(rd_idx_ptr)) = (((&raw mut (*(hfi_header)).read_index)) as *mut u32);
        (*(wr_idx_ptr)) = (((&raw mut (*(hfi_header)).write_index)) as *mut u32);
        if !(tx_wm_ptr).is_null() {
            (*(tx_wm_ptr)) = (((&raw mut (*(hfi_header)).tx_wm)) as *mut u32);
        }
    }
}

// source line 82
unsafe extern "C" fn init_hw_fences_queues(mut drv_data: *mut hw_fence_driver_data, mut mem_reserve_id: u32, mut mem_descriptor: *mut msm_hw_fence_mem_addr, mut queues: *mut msm_hw_fence_queue, mut queues_num: i32, mut client_id: i32) -> i32 {
    let mut hfi_table_header: *mut msm_hw_fence_hfi_queue_table_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence_hfi_queue_table_header);
    let mut hfi_queue_header: *mut msm_hw_fence_hfi_queue_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence_hfi_queue_header);
    let mut desc: *mut hw_fence_client_type_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hw_fence_client_type_desc);
    let mut ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut qptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut phys: u64 = 0 as u64;
    let mut qphys: u64 = 0 as u64;
    let mut size: u32 = 0 as u32;
    let mut start_queue_offset: u32 = 0 as u32;
    let mut txq_idx_start: u32 = (0 as u32);
    let mut txq_idx_factor: u32 = (((1 as i32)) as u32);
    let mut wr_idx_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut rd_idx_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut tx_wm_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut headers_size: i32 = 0 as i32;
    let mut queue_size: i32 = 0 as i32;
    let mut payload_size: i32 = 0 as i32;
    let mut start_padding: i32 = (0 as i32);
    let mut end_padding: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = (0 as i32);
    let mut skip_txq_wr_idx: bool = ((0 as i32)) != 0;
    {
        if (((msm_hw_fence_debug_level) & ((((8 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbg:%s:%d]mem_reserve_id:%d client_id:%d\n\0".as_ptr()) as *const u8), ((b"init_hw_fences_queues\0".as_ptr()) as *const u8), (100 as i32), mem_reserve_id, client_id) };
            }
        }
    }
    match ((mem_reserve_id) as i128) {
        0 => '__kf_sw_1: {
            headers_size = (((((if ((((*(drv_data)).has_soccp) as i32)) != 0 { (64u64) } else { (24u64) })).wrapping_add((((if ((((*(drv_data)).has_soccp) as i32)) != 0 { (192u64) } else { (56u64) })).wrapping_mul((((2 as i32)) as u64)))))) as i32);
            queue_size = (((*(drv_data)).hw_fence_ctrl_queue_size) as i32);
            payload_size = (((64u64)) as i32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            if ((((((client_id) as u32)) >= ((*(drv_data)).clients_num))) || ((!(!(((*((*(drv_data)).hw_fence_client_queue_size).wrapping_offset((client_id) as isize))).r#type).is_null())))) {
                { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Invalid client_id:%d for clients_num:%u\n\0".as_ptr()) as *const u8), ((b"init_hw_fences_queues\0".as_ptr()) as *const u8), (111 as i32), core::ptr::null_mut::<core::ffi::c_void>(), client_id, (*(drv_data)).clients_num) };
                return ((22 as i32)).wrapping_neg();
            }
            desc = ((*((*(drv_data)).hw_fence_client_queue_size).wrapping_offset((client_id) as isize))).r#type;
            start_padding = (((*(desc)).start_padding) as i32);
            end_padding = (((*(desc)).end_padding) as i32);
            headers_size = (((((((((if ((((*(drv_data)).has_soccp) as i32)) != 0 { (64u64) } else { (24u64) })).wrapping_add((((if ((((*(drv_data)).has_soccp) as i32)) != 0 { (192u64) } else { (56u64) })).wrapping_mul(((queues_num) as u64)))))).wrapping_add(((start_padding) as u64)))).wrapping_add(((end_padding) as u64)))) as i32);
            queue_size = (((((64u64)).wrapping_mul((((*(desc)).queue_entries) as u64)))) as i32);
            payload_size = (((64u64)) as i32);
            txq_idx_start = (*(desc)).txq_idx_start;
            txq_idx_factor = (if ((*(desc)).txq_idx_factor) != 0 { (*(desc)).txq_idx_factor } else { (((1 as i32)) as u32) });
            skip_txq_wr_idx = (*(desc)).skip_txq_wr_idx;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Unexpected mem reserve id: %d\n\0".as_ptr()) as *const u8), ((b"init_hw_fences_queues\0".as_ptr()) as *const u8), (127 as i32), core::ptr::null_mut::<core::ffi::c_void>(), mem_reserve_id) };
            return ((22 as i32)).wrapping_neg();
        },
    }
    ret = hw_fence_utils_reserve_mem(drv_data, mem_reserve_id, (((&raw mut (phys))) as *mut u64), (((&raw mut (ptr))) as *mut *mut core::ffi::c_void), (((&raw mut (size))) as *mut u32), client_id);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Failed to reserve id:%d client %d\n\0".as_ptr()) as *const u8), ((b"init_hw_fences_queues\0".as_ptr()) as *const u8), (134 as i32), core::ptr::null_mut::<core::ffi::c_void>(), mem_reserve_id, client_id) };
        return ((12 as i32)).wrapping_neg();
    }
    {
        if (((msm_hw_fence_debug_level) & ((((8 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbg:%s:%d]phys:0x%llx ptr:0x%pK size:%d\n\0".as_ptr()) as *const u8), ((b"init_hw_fences_queues\0".as_ptr()) as *const u8), (137 as i32), phys, ptr, size) };
            }
        }
    }
    (*(mem_descriptor)).virtual_addr = ptr;
    (*(mem_descriptor)).device_addr = phys;
    (*(mem_descriptor)).size = ((size) as u64);
    (*(mem_descriptor)).mem_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    {
        if (((msm_hw_fence_debug_level) & ((((8 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbg:%s:%d]Initialize headers: headers_size:%d start_padding:%d end_padding:%d\n\0".as_ptr()) as *const u8), ((b"init_hw_fences_queues\0".as_ptr()) as *const u8), (146 as i32), headers_size, start_padding, end_padding) };
            }
        }
    }
    hfi_table_header = ((ptr) as *mut msm_hw_fence_hfi_queue_table_header);
    (*(hfi_table_header)).version = (0 as u32);
    (*(hfi_table_header)).size = size;
    (*(hfi_table_header)).qhdr0_offset = (((((if ((((*(drv_data)).has_soccp) as i32)) != 0 { (64u64) } else { (24u64) })).wrapping_add(((start_padding) as u64)))) as u32);
    (*(hfi_table_header)).qhdr_size = (((if ((((*(drv_data)).has_soccp) as i32)) != 0 { (192u64) } else { (56u64) })) as u32);
    (*(hfi_table_header)).num_q = ((queues_num) as u32);
    (*(hfi_table_header)).num_active_q = ((queues_num) as u32);
    {
        if (((msm_hw_fence_debug_level) & ((((8 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbg:%s:%d]Initialize queues\n\0".as_ptr()) as *const u8), ((b"init_hw_fences_queues\0".as_ptr()) as *const u8), (164 as i32)) };
            }
        }
    }
    hfi_queue_header = (((((ptr) as *mut u8)).wrapping_offset(((*(hfi_table_header)).qhdr0_offset) as isize)) as *mut msm_hw_fence_hfi_queue_header);
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (queues_num))) { break '__kf_loop_2; }
            {
                if (((msm_hw_fence_debug_level) & ((((8 as i32)) as u32)))) != 0 {
                    if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x013[hwfence_dbg:%s:%d]init queue[%d]\n\0".as_ptr()) as *const u8), ((b"init_hw_fences_queues\0".as_ptr()) as *const u8), (168 as i32), i) };
                    }
                }
            }
            start_queue_offset = ((((headers_size).wrapping_add(((i).wrapping_mul(queue_size))))) as u32);
            qphys = ((phys).wrapping_add(((start_queue_offset) as u64)));
            qptr = (((((ptr) as *mut u8)).wrapping_offset((start_queue_offset) as isize)) as *mut core::ffi::c_void);
            (*(hfi_queue_header)).start_addr = ((qphys) as u32);
            (*(hfi_queue_header)).r#type = (((if ((i) == ((0 as i32))) { (1 as i32) } else { (2 as i32) })) as u32);
            (*(hfi_queue_header)).queue_size = ((queue_size) as u32);
            (*(hfi_queue_header)).pkt_size = ((payload_size) as u32);
            hw_fence_get_queue_idx_ptrs(drv_data, ((hfi_queue_header) as *mut core::ffi::c_void), (((&raw mut (rd_idx_ptr))) as *mut *mut u32), (((&raw mut (wr_idx_ptr))) as *mut *mut u32), (((&raw mut (tx_wm_ptr))) as *mut *mut u32));
            if (((((txq_idx_start) != 0) && (((i) == ((0 as i32)))))) && ((!(((*(wr_idx_ptr))) != 0)))) {
                if skip_txq_wr_idx {
                    (*(tx_wm_ptr)) = txq_idx_start;
                }
                (*(rd_idx_ptr)) = txq_idx_start;
                (*(wr_idx_ptr)) = txq_idx_start;
                {
                    if (((msm_hw_fence_debug_level) & ((((8 as i32)) as u32)))) != 0 {
                        if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x013[hwfence_dbg:%s:%d]init:TX_QUEUE client:%d rd_idx=%s=%u\n\0".as_ptr()) as *const u8), ((b"init_hw_fences_queues\0".as_ptr()) as *const u8), (199 as i32), client_id, (if (((skip_txq_wr_idx) as i32)) != 0 { ((b"wr_idx=tx_wm\0".as_ptr()) as *mut u8) } else { ((b"wr_idx\0".as_ptr()) as *mut u8) }), txq_idx_start) };
                        }
                    }
                }
            }
            {
                {
                }
                core::arch::asm!("dsb st", options(nostack));
            }
            ((*(queues).wrapping_offset((i) as isize))).va_queue = qptr;
            ((*(queues).wrapping_offset((i) as isize))).pa_queue = qphys;
            ((*(queues).wrapping_offset((i) as isize))).va_header = ((hfi_queue_header) as *mut core::ffi::c_void);
            ((*(queues).wrapping_offset((i) as isize))).q_size_bytes = ((queue_size) as u32);
            {
                if (((msm_hw_fence_debug_level) & ((((8 as i32)) as u32)))) != 0 {
                    if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x013[hwfence_dbg:%s:%d]init:%s client:%d q[%d] va=0x%pK pa=0x%llx hd:0x%pK sz:%u pkt:%d\n\0".as_ptr()) as *const u8), ((b"init_hw_fences_queues\0".as_ptr()) as *const u8), (213 as i32), (if (((*(hfi_queue_header)).r#type) == ((((1 as i32)) as u32))) { ((b"TX_QUEUE\0".as_ptr()) as *mut u8) } else { ((b"RX_QUEUE\0".as_ptr()) as *mut u8) }), client_id, i, ((*(queues).wrapping_offset((i) as isize))).va_queue, ((*(queues).wrapping_offset((i) as isize))).pa_queue, ((*(queues).wrapping_offset((i) as isize))).va_header, ((*(queues).wrapping_offset((i) as isize))).q_size_bytes, payload_size) };
                    }
                }
            }
            if ((i) == ((0 as i32))) {
                ((*(queues).wrapping_offset((i) as isize))).rd_wr_idx_start = txq_idx_start;
                ((*(queues).wrapping_offset((i) as isize))).rd_wr_idx_factor = txq_idx_factor;
                ((*(queues).wrapping_offset((i) as isize))).skip_wr_idx = skip_txq_wr_idx;
            } else {
                ((*(queues).wrapping_offset((i) as isize))).rd_wr_idx_factor = (((1 as i32)) as u32);
            }
            {
                if (((msm_hw_fence_debug_level) & ((((8 as i32)) as u32)))) != 0 {
                    if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x013[hwfence_dbg:%s:%d]rd_wr_idx_start:%u rd_wr_idx_factor:%u skip_wr_idx:%s\n\0".as_ptr()) as *const u8), ((b"init_hw_fences_queues\0".as_ptr()) as *const u8), (225 as i32), ((*(queues).wrapping_offset((i) as isize))).rd_wr_idx_start, ((*(queues).wrapping_offset((i) as isize))).rd_wr_idx_factor, (if (((((*(queues).wrapping_offset((i) as isize))).skip_wr_idx) as i32)) != 0 { ((b"true\0".as_ptr()) as *mut u8) } else { ((b"false\0".as_ptr()) as *mut u8) })) };
                    }
                }
            }
            hfi_queue_header = (((((hfi_queue_header) as *mut u8)).wrapping_offset(((*(hfi_table_header)).qhdr_size) as isize)) as *mut msm_hw_fence_hfi_queue_header);
        }
    }
    return ret;
}

// source line 235
#[inline(always)]
unsafe extern "C" fn _lock_client_queue(mut queue_type: i32) -> bool {
    return ((if ((queue_type) == ((1 as i32))) { (1 as i32) } else { (0 as i32) })) != 0;
}

// source line 241
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _get_queue_type(mut queue_type: i32) -> *mut u8 {
    return (if ((queue_type) == ((1 as i32))) { ((b"RXQ\0".as_ptr()) as *mut u8) } else { ((b"TXQ\0".as_ptr()) as *mut u8) });
}

// source line 246
unsafe extern "C" fn _translate_queue_indexes_custom_to_default(mut queue: *mut msm_hw_fence_queue, mut read_idx: *mut u32, mut write_idx: *mut u32) {
    if ((((*(queue)).rd_wr_idx_factor) != 0) && (((((*(queue)).rd_wr_idx_start) != 0) || ((((*(queue)).rd_wr_idx_factor) > ((((1 as i32)) as u32))))))) {
        (*(read_idx)) = (((((*(read_idx))).wrapping_sub((*(queue)).rd_wr_idx_start))).wrapping_mul((*(queue)).rd_wr_idx_factor));
        (*(write_idx)) = (((((*(write_idx))).wrapping_sub((*(queue)).rd_wr_idx_start))).wrapping_mul((*(queue)).rd_wr_idx_factor));
        {
            if (((msm_hw_fence_debug_level) & ((((16 as i32)) as u32)))) != 0 {
                if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x013[hwfence_dbgq:%s:%d]rd_idx_u32:%u wr_idx_u32:%u rd_wr_idx start:%u factor:%u\n\0".as_ptr()) as *const u8), ((b"_translate_queue_indexes_custom_to_default\0".as_ptr()) as *const u8), (253 as i32), (*(read_idx)), (*(write_idx)), (*(queue)).rd_wr_idx_start, (*(queue)).rd_wr_idx_factor) };
                }
            }
        }
    }
}

// source line 257
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_read_queue(mut drv_data: *mut hw_fence_driver_data, mut hw_fence_client: *mut msm_hw_fence_client, mut payload: *mut msm_hw_fence_queue_payload, mut queue_type: i32) -> i32 {
    let mut queue: *mut msm_hw_fence_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence_queue);
    if ((((((queue_type) >= ((2 as i32)))) || ((!(!(hw_fence_client).is_null()))))) || ((!(!(payload).is_null())))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Invalid queue type:%d hw_fence_client:0x%pK payload:0x%pK\n\0".as_ptr()) as *const u8), ((b"hw_fence_read_queue\0".as_ptr()) as *const u8), (265 as i32), core::ptr::null_mut::<core::ffi::c_void>(), queue_type, hw_fence_client, payload) };
        return ((22 as i32)).wrapping_neg();
    }
    queue = (((((((&raw mut (*(hw_fence_client)).queues)) as *mut msm_hw_fence_queue)).wrapping_offset((queue_type) as isize))) as *mut msm_hw_fence_queue);
    {
        if (((msm_hw_fence_debug_level) & ((((16 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgq:%s:%d]read client:%d queue:0x%pK\n\0".as_ptr()) as *const u8), ((b"hw_fence_read_queue\0".as_ptr()) as *const u8), (270 as i32), (*(hw_fence_client)).client_id, queue) };
            }
        }
    }
    return hw_fence_read_queue_helper(drv_data, queue, payload);
}

// source line 275
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_read_queue_helper(mut drv_data: *mut hw_fence_driver_data, mut queue: *mut msm_hw_fence_queue, mut payload: *mut msm_hw_fence_queue_payload) -> i32 {
    let mut read_idx: u32 = 0 as u32;
    let mut write_idx: u32 = 0 as u32;
    let mut to_read_idx: u32 = 0 as u32;
    let mut read_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut rd_idx_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut wr_idx_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut payload_size_u32: u32 = 0 as u32;
    let mut q_size_u32: u32 = 0 as u32;
    let mut read_ptr_payload: *mut msm_hw_fence_queue_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence_queue_payload);
    q_size_u32 = (({ let __a: u64 = (((*(queue)).q_size_bytes) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    payload_size_u32 = (((16 as u64)) as u32);
    {
        if (((msm_hw_fence_debug_level) & ((((16 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgq:%s:%d]sizeof payload:%lu\n\0".as_ptr()) as *const u8), ((b"hw_fence_read_queue_helper\0".as_ptr()) as *const u8), (285 as i32), (64u64)) };
            }
        }
    }
    if (((!(!((*(queue)).va_header).is_null()))) || ((!(!(payload).is_null())))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Invalid queue\n\0".as_ptr()) as *const u8), ((b"hw_fence_read_queue_helper\0".as_ptr()) as *const u8), (288 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
        return ((22 as i32)).wrapping_neg();
    }
    hw_fence_get_queue_idx_ptrs(drv_data, (*(queue)).va_header, (((&raw mut (rd_idx_ptr))) as *mut *mut u32), (((&raw mut (wr_idx_ptr))) as *mut *mut u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut u32));
    {
        {
        }
        core::arch::asm!("dsb sy", options(nostack));
    }
    read_idx = readl_relaxed(((rd_idx_ptr) as *const core::ffi::c_void));
    write_idx = readl_relaxed(((wr_idx_ptr) as *const core::ffi::c_void));
    _translate_queue_indexes_custom_to_default(queue, (((&raw mut (read_idx))) as *mut u32), (((&raw mut (write_idx))) as *mut u32));
    {
        if (((msm_hw_fence_debug_level) & ((((16 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgq:%s:%d]read rd_ptr:0x%pK wr_ptr:0x%pK rd_idx:%d wr_idx:%d queue:0x%pK\n\0".as_ptr()) as *const u8), ((b"hw_fence_read_queue_helper\0".as_ptr()) as *const u8), (305 as i32), rd_idx_ptr, wr_idx_ptr, read_idx, write_idx, queue) };
            }
        }
    }
    if ((read_idx) == (write_idx)) {
        {
            if (((msm_hw_fence_debug_level) & ((((16 as i32)) as u32)))) != 0 {
                if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x013[hwfence_dbgq:%s:%d]Nothing to read!\n\0".as_ptr()) as *const u8), ((b"hw_fence_read_queue_helper\0".as_ptr()) as *const u8), (308 as i32)) };
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    read_ptr = ((((*(queue)).va_queue) as *mut u32)).wrapping_offset((read_idx) as isize);
    read_ptr_payload = ((read_ptr) as *mut msm_hw_fence_queue_payload);
    {
        if (((msm_hw_fence_debug_level) & ((((16 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgq:%s:%d]read_ptr:0x%pK queue: va=0x%pK pa=0x%llx read_ptr_payload:0x%pK\n\0".as_ptr()) as *const u8), ((b"hw_fence_read_queue_helper\0".as_ptr()) as *const u8), (316 as i32), read_ptr, (*(queue)).va_queue, (*(queue)).pa_queue, read_ptr_payload) };
            }
        }
    }
    to_read_idx = ((read_idx).wrapping_add(payload_size_u32));
    if ((to_read_idx) >= (q_size_u32)) {
        to_read_idx = (0 as u32);
    }
    if ((((*(queue)).rd_wr_idx_factor) != 0) && (((((*(queue)).rd_wr_idx_start) != 0) || ((((*(queue)).rd_wr_idx_factor) > ((((1 as i32)) as u32))))))) {
        to_read_idx = (({ let __a: u32 = to_read_idx; let __b: u32 = (*(queue)).rd_wr_idx_factor; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((*(queue)).rd_wr_idx_start));
        {
            if (((msm_hw_fence_debug_level) & ((((16 as i32)) as u32)))) != 0 {
                if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x013[hwfence_dbgq:%s:%d]translated to_read_idx:%u rd_wr_idx start:%u factor:%u\n\0".as_ptr()) as *const u8), ((b"hw_fence_read_queue_helper\0".as_ptr()) as *const u8), (333 as i32), to_read_idx, (*(queue)).rd_wr_idx_start, (*(queue)).rd_wr_idx_factor) };
                }
            }
        }
    }
    (*(payload)) = (*(read_ptr_payload));
    writel_relaxed(to_read_idx, ((rd_idx_ptr) as *mut core::ffi::c_void));
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    return (if ((to_read_idx) == (write_idx)) { (0 as i32) } else { (1 as i32) });
}

// source line 349
unsafe extern "C" fn _get_update_queue_params(mut drv_data: *mut hw_fence_driver_data, mut queue: *mut msm_hw_fence_queue, mut q_size_u32: *mut u32, mut payload_size: *mut u32, mut payload_size_u32: *mut u32, mut rd_idx_ptr: *mut *mut u32, mut wr_ptr: *mut *mut u32) -> i32 {
    let mut tx_wm_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    if (((!(!(queue).is_null()))) || ((!(!((*(queue)).va_header).is_null())))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid queue\n\0".as_ptr()) as *const u8), ((b"_get_update_queue_params\0".as_ptr()) as *const u8), (356 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
        return ((22 as i32)).wrapping_neg();
    }
    (*(q_size_u32)) = (({ let __a: u64 = (((*(queue)).q_size_bytes) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    (*(payload_size)) = (((64u64)) as u32);
    (*(payload_size_u32)) = (({ let __a: u64 = (((*(payload_size))) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    hw_fence_get_queue_idx_ptrs(drv_data, (*(queue)).va_header, rd_idx_ptr, wr_ptr, (((&raw mut (tx_wm_ptr))) as *mut *mut u32));
    if (*(queue)).skip_wr_idx {
        (*(wr_ptr)) = tx_wm_ptr;
    }
    return (0 as i32);
}

// source line 373
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_update_queue_helper(mut drv_data: *mut hw_fence_driver_data, mut client_id: u32, mut queue: *mut msm_hw_fence_queue, mut r#type: u16, mut ctxt_id: u64, mut seqno: u64, mut hash: u64, mut flags: u64, mut client_data: u64, mut error: u32, mut queue_type: i32) -> i32 {
    let mut read_idx: u32 = 0 as u32;
    let mut write_idx: u32 = 0 as u32;
    let mut to_write_idx: u32 = 0 as u32;
    let mut q_size_u32: u32 = 0 as u32;
    let mut q_free_u32: u32 = 0 as u32;
    let mut q_payload_write_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut payload_size: u32 = 0 as u32;
    let mut payload_size_u32: u32 = 0 as u32;
    let mut write_ptr_payload: *mut msm_hw_fence_queue_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence_queue_payload);
    let mut lock_client: bool = false;
    let mut lock_idx: u32 = 0 as u32;
    let mut timestamp: u64 = 0 as u64;
    let mut rd_idx_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut wr_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut ret: i32 = 0 as i32;
    '__lbl_exit: {
        lock_client = ((0 as i32)) != 0;
        ret = (0 as i32);
        if (_get_update_queue_params(drv_data, queue, (((&raw mut (q_size_u32))) as *mut u32), (((&raw mut (payload_size))) as *mut u32), (((&raw mut (payload_size_u32))) as *mut u32), (((&raw mut (rd_idx_ptr))) as *mut *mut u32), (((&raw mut (wr_ptr))) as *mut *mut u32))) != 0 {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Invalid client:%d q_type:%d queue\n\0".as_ptr()) as *const u8), ((b"hw_fence_update_queue_helper\0".as_ptr()) as *const u8), (393 as i32), core::ptr::null_mut::<core::ffi::c_void>(), client_id, queue_type) };
            return ((22 as i32)).wrapping_neg();
        }
        lock_client = _lock_client_queue(queue_type);
        if lock_client {
            lock_idx = ((((client_id).wrapping_sub((((1 as i32)) as u32)))).wrapping_mul((((8 as i32)) as u32)));
            if ((lock_idx) >= ((*(drv_data)).client_lock_tbl_cnt)) {
                { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] can't reset rxq, lock for client:%d lock_idx:%d exceed max:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_update_queue_helper\0".as_ptr()) as *const u8), (408 as i32), core::ptr::null_mut::<core::ffi::c_void>(), client_id, lock_idx, (*(drv_data)).client_lock_tbl_cnt) };
                return ((22 as i32)).wrapping_neg();
            }
            {
                if (((msm_hw_fence_debug_level) & ((((16 as i32)) as u32)))) != 0 {
                    if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x013[hwfence_dbgq:%s:%d]Locking client id:%d: idx:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_update_queue_helper\0".as_ptr()) as *const u8), (411 as i32), client_id, lock_idx) };
                    }
                }
            }
            global_atomic_store(drv_data, (((((*(drv_data)).client_lock_tbl).wrapping_offset((lock_idx) as isize))) as *mut u64), ((1 as i32)) != 0);
        }
        {
            {
            }
            core::arch::asm!("dsb sy", options(nostack));
        }
        read_idx = readl_relaxed(((rd_idx_ptr) as *const core::ffi::c_void));
        write_idx = readl_relaxed(((wr_ptr) as *const core::ffi::c_void));
        {
            if (((msm_hw_fence_debug_level) & ((((16 as i32)) as u32)))) != 0 {
                if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x013[hwfence_dbgq:%s:%d]wr client:%d r_ptr:0x%pK w_ptr:0x%pK r_idx:%d w_idx:%d q:0x%pK type:%d s:%s\n\0".as_ptr()) as *const u8), ((b"hw_fence_update_queue_helper\0".as_ptr()) as *const u8), (426 as i32), client_id, rd_idx_ptr, wr_ptr, read_idx, write_idx, queue, queue_type, (if ((((*(queue)).skip_wr_idx) as i32)) != 0 { ((b"true\0".as_ptr()) as *mut u8) } else { ((b"false\0".as_ptr()) as *mut u8) })) };
                }
            }
        }
        _translate_queue_indexes_custom_to_default(queue, (((&raw mut (read_idx))) as *mut u32), (((&raw mut (write_idx))) as *mut u32));
        q_free_u32 = (if ((read_idx) <= (write_idx)) { ((q_size_u32).wrapping_sub(((write_idx).wrapping_sub(read_idx)))) } else { ((read_idx).wrapping_sub(write_idx)) });
        if ((q_free_u32) <= (payload_size_u32)) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] cannot fit the message size:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_update_queue_helper\0".as_ptr()) as *const u8), (435 as i32), core::ptr::null_mut::<core::ffi::c_void>(), payload_size_u32) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        {
            if (((msm_hw_fence_debug_level) & ((((16 as i32)) as u32)))) != 0 {
                if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x013[hwfence_dbgq:%s:%d]q_free_u32:%d payload_size_u32:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_update_queue_helper\0".as_ptr()) as *const u8), (439 as i32), q_free_u32, payload_size_u32) };
                }
            }
        }
        q_payload_write_ptr = ((((*(queue)).va_queue) as *mut u32)).wrapping_offset((write_idx) as isize);
        write_ptr_payload = ((q_payload_write_ptr) as *mut msm_hw_fence_queue_payload);
        {
            if (((msm_hw_fence_debug_level) & ((((16 as i32)) as u32)))) != 0 {
                if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x013[hwfence_dbgq:%s:%d]q_payload_write_ptr:0x%pK queue: va=0x%pK pa=0x%llx write_ptr_payload:0x%pK\n\0".as_ptr()) as *const u8), ((b"hw_fence_update_queue_helper\0".as_ptr()) as *const u8), (445 as i32), q_payload_write_ptr, (*(queue)).va_queue, (*(queue)).pa_queue, write_ptr_payload) };
                }
            }
        }
        to_write_idx = ((write_idx).wrapping_add(payload_size_u32));
        {
            if (((msm_hw_fence_debug_level) & ((((16 as i32)) as u32)))) != 0 {
                if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x013[hwfence_dbgq:%s:%d]to_write_idx:%u write_idx:%u payload_size:%u\n\0".as_ptr()) as *const u8), ((b"hw_fence_update_queue_helper\0".as_ptr()) as *const u8), (451 as i32), to_write_idx, write_idx, payload_size_u32) };
                }
            }
        }
        {
            if (((msm_hw_fence_debug_level) & ((((2 as i32)) as u32)))) != 0 {
                if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x013[hwfence_dbgl:%s:%d]client_id:%d update %s type:%u hash:%llu ctx:%llu seq:%llu flags:%llu e:%u\n\0".as_ptr()) as *const u8), ((b"hw_fence_update_queue_helper\0".as_ptr()) as *const u8), (453 as i32), client_id, _get_queue_type(queue_type), ((r#type) as i32), hash, ctxt_id, seqno, flags, error) };
                }
            }
        }
        if ((to_write_idx) >= (q_size_u32)) {
            to_write_idx = (0 as u32);
        }
        if ((((*(queue)).rd_wr_idx_factor) != 0) && (((((*(queue)).rd_wr_idx_start) != 0) || ((((*(queue)).rd_wr_idx_factor) > ((((1 as i32)) as u32))))))) {
            to_write_idx = (({ let __a: u32 = to_write_idx; let __b: u32 = (*(queue)).rd_wr_idx_factor; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((*(queue)).rd_wr_idx_start));
            {
                if (((msm_hw_fence_debug_level) & ((((16 as i32)) as u32)))) != 0 {
                    if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x013[hwfence_dbgq:%s:%d]translated to_write_idx:%d rd_wr_idx start:%d factor:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_update_queue_helper\0".as_ptr()) as *const u8), (467 as i32), to_write_idx, (*(queue)).rd_wr_idx_start, (*(queue)).rd_wr_idx_factor) };
                    }
                }
            }
        }
        writeq_relaxed(((payload_size) as u64), (((((&raw mut (*(write_ptr_payload)).size)) as *mut u32)) as *mut core::ffi::c_void));
        writew_relaxed(r#type, (((((&raw mut (*(write_ptr_payload)).r#type)) as *mut u16)) as *mut core::ffi::c_void));
        writew_relaxed((((256 as i32)) as u16), (((((&raw mut (*(write_ptr_payload)).version)) as *mut u16)) as *mut core::ffi::c_void));
        writeq_relaxed(ctxt_id, (((((&raw mut (*(write_ptr_payload)).ctxt_id)) as *mut u64)) as *mut core::ffi::c_void));
        writeq_relaxed(seqno, (((((&raw mut (*(write_ptr_payload)).seqno)) as *mut u64)) as *mut core::ffi::c_void));
        writeq_relaxed(((hash) | ((2147483648 as u64))), (((((&raw mut (*(write_ptr_payload)).hash)) as *mut u64)) as *mut core::ffi::c_void));
        writeq_relaxed(flags, (((((&raw mut (*(write_ptr_payload)).flags)) as *mut u64)) as *mut core::ffi::c_void));
        writeq_relaxed(client_data, (((((&raw mut (*(write_ptr_payload)).client_data)) as *mut u64)) as *mut core::ffi::c_void));
        writel_relaxed(error, (((((&raw mut (*(write_ptr_payload)).error)) as *mut u32)) as *mut core::ffi::c_void));
        timestamp = hw_fence_get_qtime(drv_data);
        writel_relaxed(((timestamp) as u32), (((((&raw mut (*(write_ptr_payload)).timestamp_lo)) as *mut u32)) as *mut core::ffi::c_void));
        writel_relaxed(((((timestamp) >> (((32 as i32)) as u32))) as u32), (((((&raw mut (*(write_ptr_payload)).timestamp_hi)) as *mut u32)) as *mut core::ffi::c_void));
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
        writel_relaxed(to_write_idx, ((wr_ptr) as *mut core::ffi::c_void));
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
    } // label: exit
    if lock_client {
        global_atomic_store(drv_data, (((((*(drv_data)).client_lock_tbl).wrapping_offset((lock_idx) as isize))) as *mut u64), ((0 as i32)) != 0);
    }
    return ret;
    0 as i32
}

// source line 504
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_update_queue(mut drv_data: *mut hw_fence_driver_data, mut hw_fence_client: *mut msm_hw_fence_client, mut ctxt_id: u64, mut seqno: u64, mut hash: u64, mut flags: u64, mut client_data: u64, mut error: u32, mut queue_type: i32) -> i32 {
    let mut queue: *mut msm_hw_fence_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence_queue);
    if ((queue_type) >= ((*(hw_fence_client)).queues_num)) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Invalid queue type:%d client_id:%d q_num:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_update_queue\0".as_ptr()) as *const u8), (512 as i32), core::ptr::null_mut::<core::ffi::c_void>(), queue_type, (*(hw_fence_client)).client_id, (*(hw_fence_client)).queues_num) };
        return ((22 as i32)).wrapping_neg();
    }
    queue = (((((((&raw mut (*(hw_fence_client)).queues)) as *mut msm_hw_fence_queue)).wrapping_offset((queue_type) as isize))) as *mut msm_hw_fence_queue);
    return hw_fence_update_queue_helper(drv_data, (*(hw_fence_client)).client_id, queue, (((1 as i32)) as u16), ctxt_id, seqno, hash, flags, client_data, error, queue_type);
}

// source line 522
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_update_existing_txq_payload(mut drv_data: *mut hw_fence_driver_data, mut hw_fence_client: *mut msm_hw_fence_client, mut hash: u64, mut error: u32) -> i32 {
    let mut q_size_u32: u32 = 0 as u32;
    let mut payload_size: u32 = 0 as u32;
    let mut payload_size_u32: u32 = 0 as u32;
    let mut read_idx: u32 = 0 as u32;
    let mut write_idx: u32 = 0 as u32;
    let mut second_idx: u32 = 0 as u32;
    let mut tmp: msm_hw_fence_queue_payload = core::mem::zeroed::<msm_hw_fence_queue_payload>();
    let mut first_payload: *mut msm_hw_fence_queue_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence_queue_payload);
    let mut second_payload: *mut msm_hw_fence_queue_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence_queue_payload);
    let mut queue: *mut msm_hw_fence_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence_queue);
    let mut rd_idx_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut wr_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut ret: i32 = (0 as i32);
    queue = (((((((&raw mut (*(hw_fence_client)).queues)) as *mut msm_hw_fence_queue)).wrapping_offset(((0 as i32)) as isize))) as *mut msm_hw_fence_queue);
    if (_get_update_queue_params(drv_data, queue, (((&raw mut (q_size_u32))) as *mut u32), (((&raw mut (payload_size))) as *mut u32), (((&raw mut (payload_size_u32))) as *mut u32), (((&raw mut (rd_idx_ptr))) as *mut *mut u32), (((&raw mut (wr_ptr))) as *mut *mut u32))) != 0 {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Invalid client:%d tx queue\n\0".as_ptr()) as *const u8), ((b"hw_fence_update_existing_txq_payload\0".as_ptr()) as *const u8), (534 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(hw_fence_client)).client_id) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        {
        }
        core::arch::asm!("dsb sy", options(nostack));
    }
    read_idx = (*(rd_idx_ptr));
    write_idx = (*(wr_ptr));
    _translate_queue_indexes_custom_to_default(queue, (((&raw mut (read_idx))) as *mut u32), (((&raw mut (write_idx))) as *mut u32));
    if ((read_idx) == (write_idx)) {
        {
            if (((msm_hw_fence_debug_level) & ((((16 as i32)) as u32)))) != 0 {
                if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x013[hwfence_dbgq:%s:%d]Empty queue, no entry matches with hash:%llu\n\0".as_ptr()) as *const u8), ((b"hw_fence_update_existing_txq_payload\0".as_ptr()) as *const u8), (549 as i32), hash) };
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    first_payload = ((((((*(queue)).va_queue) as *mut u32)).wrapping_offset((read_idx) as isize)) as *mut msm_hw_fence_queue_payload);
    {
        if (((msm_hw_fence_debug_level) & ((((16 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgq:%s:%d]client:%d txq: va=0x%pK pa=0x%llx idx:%d ptr_payload:0x%pK\n\0".as_ptr()) as *const u8), ((b"hw_fence_update_existing_txq_payload\0".as_ptr()) as *const u8), (556 as i32), (*(hw_fence_client)).client_id, (*(queue)).va_queue, (*(queue)).pa_queue, read_idx, first_payload) };
            }
        }
    }
    if (((*(first_payload)).hash) == (hash)) {
        (*(first_payload)).error = error;
    } else {
        second_idx = ((read_idx).wrapping_add(payload_size_u32));
        if ((second_idx) >= (q_size_u32)) {
            second_idx = (0 as u32);
        }
        if ((second_idx) == (write_idx)) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Failed to find matching entry with hash:%llu\n\0".as_ptr()) as *const u8), ((b"hw_fence_update_existing_txq_payload\0".as_ptr()) as *const u8), (570 as i32), core::ptr::null_mut::<core::ffi::c_void>(), hash) };
            return ((22 as i32)).wrapping_neg();
        }
        second_payload = ((((((*(queue)).va_queue) as *mut u32)).wrapping_offset((second_idx) as isize)) as *mut msm_hw_fence_queue_payload);
        {
            if (((msm_hw_fence_debug_level) & ((((16 as i32)) as u32)))) != 0 {
                if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x013[hwfence_dbgq:%s:%d]client:%d txq: va=0x%pK pa=0x%llx idx:%d ptr_payload:0x%pK\n\0".as_ptr()) as *const u8), ((b"hw_fence_update_existing_txq_payload\0".as_ptr()) as *const u8), (578 as i32), (*(hw_fence_client)).client_id, (*(queue)).va_queue, (*(queue)).pa_queue, second_idx, second_payload) };
                }
            }
        }
        if (((*(second_payload)).hash) != (hash)) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] hash:%llu not found in first two queue payloads:%u, %u\n\0".as_ptr()) as *const u8), ((b"hw_fence_update_existing_txq_payload\0".as_ptr()) as *const u8), (582 as i32), core::ptr::null_mut::<core::ffi::c_void>(), hash, read_idx, second_idx) };
            return ((22 as i32)).wrapping_neg();
        }
        tmp = (*(first_payload));
        (*(first_payload)) = (*(second_payload));
        (*(first_payload)).error = error;
        (*(second_payload)) = tmp;
        {
            if (((msm_hw_fence_debug_level) & ((((2 as i32)) as u32)))) != 0 {
                if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x013[hwfence_dbgl:%s:%d]client_id:%d txq move from idx:%u to idx:%u hash:%llu c:%llu s:%llu\n\0".as_ptr()) as *const u8), ((b"hw_fence_update_existing_txq_payload\0".as_ptr()) as *const u8), (594 as i32), (*(hw_fence_client)).client_id, read_idx, second_idx, hash, (tmp).ctxt_id, (tmp).seqno) };
                }
            }
        }
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    {
        if (((msm_hw_fence_debug_level) & ((((2 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgl:%s:%d]client_id:%d update tx queue index:%u hash:%llu error:%u\n\0".as_ptr()) as *const u8), ((b"hw_fence_update_existing_txq_payload\0".as_ptr()) as *const u8), (601 as i32), (*(hw_fence_client)).client_id, read_idx, hash, error) };
            }
        }
    }
    return ret;
}

// source line 606
unsafe extern "C" fn init_global_locks(mut drv_data: *mut hw_fence_driver_data) -> i32 {
    let mut mem_descriptor: *mut msm_hw_fence_mem_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence_mem_addr);
    let mut phys: u64 = 0 as u64;
    let mut ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut size: u32 = 0 as u32;
    let mut ret: i32 = hw_fence_utils_reserve_mem(drv_data, (((1 as i32)) as u32), (((&raw mut (phys))) as *mut u64), (((&raw mut (ptr))) as *mut *mut core::ffi::c_void), (((&raw mut (size))) as *mut u32), (0 as i32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Failed to reserve clients locks mem %d\n\0".as_ptr()) as *const u8), ((b"init_global_locks\0".as_ptr()) as *const u8), (617 as i32), core::ptr::null_mut::<core::ffi::c_void>(), ret) };
        return ((12 as i32)).wrapping_neg();
    }
    {
        if (((msm_hw_fence_debug_level) & ((((8 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbg:%s:%d]phys:0x%llx ptr:0x%pK size:%d\n\0".as_ptr()) as *const u8), ((b"init_global_locks\0".as_ptr()) as *const u8), (620 as i32), phys, ptr, size) };
            }
        }
    }
    mem_descriptor = (((&raw mut (*(drv_data)).clients_locks_mem_desc)) as *mut msm_hw_fence_mem_addr);
    (*(mem_descriptor)).virtual_addr = ptr;
    (*(mem_descriptor)).device_addr = phys;
    (*(mem_descriptor)).size = ((size) as u64);
    (*(mem_descriptor)).mem_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (*(drv_data)).client_lock_tbl = ((((*(drv_data)).clients_locks_mem_desc).virtual_addr) as *mut u64);
    (*(drv_data)).client_lock_tbl_cnt = (({ let __a: u64 = ((*(drv_data)).clients_locks_mem_desc).size; let __b: u64 = (8u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    return (0 as i32);
}

// source line 636
unsafe extern "C" fn init_hw_fences_table(mut drv_data: *mut hw_fence_driver_data) -> i32 {
    let mut mem_descriptor: *mut msm_hw_fence_mem_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence_mem_addr);
    let mut phys: u64 = 0 as u64;
    let mut ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut size: u32 = 0 as u32;
    let mut ret: i32 = hw_fence_utils_reserve_mem(drv_data, (((2 as i32)) as u32), (((&raw mut (phys))) as *mut u64), (((&raw mut (ptr))) as *mut *mut core::ffi::c_void), (((&raw mut (size))) as *mut u32), (0 as i32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Failed to reserve table mem %d\n\0".as_ptr()) as *const u8), ((b"init_hw_fences_table\0".as_ptr()) as *const u8), (647 as i32), core::ptr::null_mut::<core::ffi::c_void>(), ret) };
        return ((12 as i32)).wrapping_neg();
    }
    {
        if (((msm_hw_fence_debug_level) & ((((8 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbg:%s:%d]phys:0x%llx ptr:0x%pK size:%d\n\0".as_ptr()) as *const u8), ((b"init_hw_fences_table\0".as_ptr()) as *const u8), (650 as i32), phys, ptr, size) };
            }
        }
    }
    mem_descriptor = (((&raw mut (*(drv_data)).hw_fences_mem_desc)) as *mut msm_hw_fence_mem_addr);
    (*(mem_descriptor)).virtual_addr = ptr;
    (*(mem_descriptor)).device_addr = phys;
    (*(mem_descriptor)).size = ((size) as u64);
    (*(mem_descriptor)).mem_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (*(drv_data)).hw_fences_tbl = ((((*(drv_data)).hw_fences_mem_desc).virtual_addr) as *mut msm_hw_fence);
    (*(drv_data)).hw_fences_tbl_cnt = (({ let __a: u64 = ((*(drv_data)).hw_fences_mem_desc).size; let __b: u64 = (128u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    (*(drv_data)).hlos_key_tbl = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof((((*(drv_data)).hw_fences_tbl_cnt) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof((((*(drv_data)).hw_fences_tbl_cnt) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u64);
    if (!(!((*(drv_data)).hlos_key_tbl).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    {
        if (((msm_hw_fence_debug_level) & ((((8 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbg:%s:%d]hw_fences_table:0x%pK cnt:%u\n\0".as_ptr()) as *const u8), ((b"init_hw_fences_table\0".as_ptr()) as *const u8), (669 as i32), (*(drv_data)).hw_fences_tbl, (*(drv_data)).hw_fences_tbl_cnt) };
            }
        }
    }
    return (0 as i32);
}

// source line 674
unsafe extern "C" fn init_hw_fences_events(mut drv_data: *mut hw_fence_driver_data) -> i32 {
    let mut phys: u64 = 0 as u64;
    let mut ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut size: u32 = 0 as u32;
    let mut ret: i32 = hw_fence_utils_reserve_mem(drv_data, (((4 as i32)) as u32), (((&raw mut (phys))) as *mut u64), (((&raw mut (ptr))) as *mut *mut core::ffi::c_void), (((&raw mut (size))) as *mut u32), (0 as i32));
    if (ret) != 0 {
        {
            if (((msm_hw_fence_debug_level) & ((((4 as i32)) as u32)))) != 0 {
                if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x013[hwfence_dbgi:%s:%d]Failed to reserve events buffer %d\n\0".as_ptr()) as *const u8), ((b"init_hw_fences_events\0".as_ptr()) as *const u8), (684 as i32), ret) };
                }
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    (*(drv_data)).events = ((ptr) as *mut msm_hw_fence_event);
    (*(drv_data)).total_events = (({ let __a: u64 = ((size) as u64); let __b: u64 = (64u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    {
        if (((msm_hw_fence_debug_level) & ((((8 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbg:%s:%d]events:0x%pK total_events:%u event_sz:%lu total_size:%u\n\0".as_ptr()) as *const u8), ((b"init_hw_fences_events\0".as_ptr()) as *const u8), (690 as i32), (*(drv_data)).events, (*(drv_data)).total_events, (64u64), size) };
            }
        }
    }
    return (0 as i32);
}

// source line 695
unsafe extern "C" fn init_ctrl_queue(mut drv_data: *mut hw_fence_driver_data) -> i32 {
    let mut mem_descriptor: *mut msm_hw_fence_mem_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence_mem_addr);
    let mut ret: i32 = 0 as i32;
    mem_descriptor = (((&raw mut (*(drv_data)).ctrl_queue_mem_desc)) as *mut msm_hw_fence_mem_addr);
    ret = init_hw_fences_queues(drv_data, (0 as u32), mem_descriptor, (((&raw mut (*(drv_data)).ctrl_queues)) as *mut msm_hw_fence_queue), (2 as i32), (0 as i32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Failure to init ctrl queue\n\0".as_ptr()) as *const u8), ((b"init_ctrl_queue\0".as_ptr()) as *const u8), (707 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
    }
    return ret;
}

// source line 712
unsafe extern "C" fn hw_fence_dma_fence_init_hash_table(mut drv_data: *mut hw_fence_driver_data) {
    __hash_init((((&raw mut (*(drv_data)).dma_fence_table)) as *mut hlist_head), (((4096 as u64)) as u32));
    {
        spinlock_check((((&raw mut (*(drv_data)).dma_fence_table_lock)) as *mut spinlock));
        (*((((&raw mut (*(drv_data)).dma_fence_table_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
}

// source line 718
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_init(mut drv_data: *mut hw_fence_driver_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut mem: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    '__lbl_exit: {
        ret = hw_fence_utils_parse_dt_props(drv_data);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to set dt properties\n\0".as_ptr()) as *const u8), ((b"hw_fence_init\0".as_ptr()) as *const u8), (725 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
            break '__lbl_exit;
        }
        ret = hw_fence_utils_alloc_mem(drv_data);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to alloc base memory\n\0".as_ptr()) as *const u8), ((b"hw_fence_init\0".as_ptr()) as *const u8), (732 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
            break '__lbl_exit;
        }
        ret = init_ctrl_queue(drv_data);
        if (ret) != 0 {
            break '__lbl_exit;
        }
        ret = init_global_locks(drv_data);
        if (ret) != 0 {
            break '__lbl_exit;
        }
        {
            if (((msm_hw_fence_debug_level) & ((((8 as i32)) as u32)))) != 0 {
                if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x013[hwfence_dbg:%s:%d]Locks allocated at 0x%pK total locks:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_init\0".as_ptr()) as *const u8), (745 as i32), (*(drv_data)).client_lock_tbl, (*(drv_data)).client_lock_tbl_cnt) };
                }
            }
        }
        ret = init_hw_fences_table(drv_data);
        if (ret) != 0 {
            break '__lbl_exit;
        }
        ret = init_hw_fences_events(drv_data);
        if (ret) != 0 {
            if (((msm_hw_fence_debug_level) & ((((4 as i32)) as u32)))) != 0 {
                if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x013[hwfence_dbgi:%s:%d]Unable to init events\n\0".as_ptr()) as *const u8), ((b"hw_fence_init\0".as_ptr()) as *const u8), (755 as i32)) };
                }
            }
        }
        ret = hw_fence_utils_map_ipcc(drv_data);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] ipcc regs mapping failed\n\0".as_ptr()) as *const u8), ((b"hw_fence_init\0".as_ptr()) as *const u8), (760 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
            break '__lbl_exit;
        }
        ret = hw_fence_utils_map_qtime(drv_data);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] qtime reg mapping failed\n\0".as_ptr()) as *const u8), ((b"hw_fence_init\0".as_ptr()) as *const u8), (767 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
            break '__lbl_exit;
        }
        ret = hw_fence_debug_debugfs_register(drv_data);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] debugfs init failed\n\0".as_ptr()) as *const u8), ((b"hw_fence_init\0".as_ptr()) as *const u8), (774 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
            break '__lbl_exit;
        }
        if (*(drv_data)).has_soccp {
            ret = hw_fence_utils_init_soccp_irq(drv_data);
        } else {
            ret = hw_fence_utils_init_virq(drv_data);
        }
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to init irq has_soccp:%s\n\0".as_ptr()) as *const u8), ((b"hw_fence_init\0".as_ptr()) as *const u8), (785 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (if ((((*(drv_data)).has_soccp) as i32)) != 0 { ((b"true\0".as_ptr()) as *mut u8) } else { ((b"false\0".as_ptr()) as *mut u8) })) };
            break '__lbl_exit;
        }
        if (*(drv_data)).has_soccp {
            ret = hw_fence_utils_register_soccp_ssr_notifier(drv_data);
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to register for soccp ssr notification\n\0".as_ptr()) as *const u8), ((b"hw_fence_init\0".as_ptr()) as *const u8), (792 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
                break '__lbl_exit;
            }
        }
        hw_fence_dma_fence_init_hash_table(drv_data);
        mem = (((*(drv_data)).io_mem_base) as *mut u32);
        {
            if (((msm_hw_fence_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x013[hwfence_dbgh:%s:%d]memory ptr:0x%pK val:0x%x\n\0".as_ptr()) as *const u8), ((b"hw_fence_init\0".as_ptr()) as *const u8), (800 as i32), mem, (*(mem))) };
                }
            }
        }
        {
            if (((msm_hw_fence_debug_level) & ((((8 as i32)) as u32)))) != 0 {
                if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x013[hwfence_dbg:%s:%d]HW Fences Table Initialized: 0x%pK cnt:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_init\0".as_ptr()) as *const u8), (803 as i32), (*(drv_data)).hw_fences_tbl, (*(drv_data)).hw_fences_tbl_cnt) };
                }
            }
        }
    } // label: exit
    return ret;
    0 as i32
}

// source line 809
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_alloc_client_resources(mut drv_data: *mut hw_fence_driver_data, mut hw_fence_client: *mut msm_hw_fence_client, mut mem_descriptor: *mut msm_hw_fence_mem_addr) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_exit: {
        if (!(!(((*((*(drv_data)).hw_fence_client_queue_size).wrapping_offset(((*(hw_fence_client)).client_id) as isize))).r#type).is_null())) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid client_id:%d not reserved client queue; check dt props\n\0".as_ptr()) as *const u8), ((b"hw_fence_alloc_client_resources\0".as_ptr()) as *const u8), (817 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(hw_fence_client)).client_id) };
            return ((22 as i32)).wrapping_neg();
        }
        ret = init_hw_fences_queues(drv_data, (((3 as i32)) as u32), (((&raw mut (*(hw_fence_client)).mem_descriptor)) as *mut msm_hw_fence_mem_addr), (((&raw mut (*(hw_fence_client)).queues)) as *mut msm_hw_fence_queue), (((*(((*((*(drv_data)).hw_fence_client_queue_size).wrapping_offset(((*(hw_fence_client)).client_id) as isize))).r#type)).queues_num) as i32), (((*(hw_fence_client)).client_id) as i32));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Failure to init the queue for client:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_alloc_client_resources\0".as_ptr()) as *const u8), (828 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(hw_fence_client)).client_id) };
            break '__lbl_exit;
        }
        if (!(IS_ERR_OR_NULL(((mem_descriptor) as *const core::ffi::c_void)))) {
            memcpy(((mem_descriptor) as *mut core::ffi::c_void), (((((&raw mut (*(hw_fence_client)).mem_descriptor)) as *mut msm_hw_fence_mem_addr)) as *const core::ffi::c_void), (32u64));
        } else {
            if (((msm_hw_fence_debug_level) & ((((2 as i32)) as u32)))) != 0 {
                if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x013[hwfence_dbgl:%s:%d]null mem descriptor, skipping copy\n\0".as_ptr()) as *const u8), ((b"hw_fence_alloc_client_resources\0".as_ptr()) as *const u8), (837 as i32)) };
                }
            }
        }
    } // label: exit
    return ret;
    0 as i32
}

// source line 843
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_init_controller_signal(mut drv_data: *mut hw_fence_driver_data, mut hw_fence_client: *mut msm_hw_fence_client) -> i32 {
    let mut client_id: i32 = 0 as i32;
    let mut ret: i32 = (0 as i32);
    match (((((*(hw_fence_client)).client_id_ext) as i32)) as i128) {
        1 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        8 | 9 | 10 | 11 | 12 | 13 | 14 => '__kf_sw_1: {
            {
                if (((msm_hw_fence_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                    if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x013[hwfence_dbgh:%s:%d]init_controller_signal: val client_id_ext:%d init:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_init_controller_signal\0".as_ptr()) as *const u8), (870 as i32), (*(hw_fence_client)).client_id_ext, (((*(drv_data)).ipcc_val_initialized) as i32)) };
                    }
                }
            }
            if (!((*(drv_data)).ipcc_val_initialized)) {
                (*(drv_data)).ipcc_val_initialized = ((1 as i32)) != 0;
                client_id = ((hw_fence_utils_get_client_id_priv(drv_data, (((8 as i32)) as u32))) as i32);
                if (*(drv_data)).has_soccp {
                    hw_fence_ipcc_enable_client_signal_pairs(drv_data, ((client_id) as u32));
                }
            }
            break '__kf_sw_1;
        },
        2 | 3 | 4 | 5 | 6 | 7 => '__kf_sw_1: {
            {
                if (((msm_hw_fence_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                    if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x013[hwfence_dbgh:%s:%d]init_controller_signal: DPU client_id_ext:%d initialized:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_init_controller_signal\0".as_ptr()) as *const u8), (892 as i32), (*(hw_fence_client)).client_id_ext, (((*(drv_data)).ipcc_dpu_initialized) as i32)) };
                    }
                }
            }
            if (!((*(drv_data)).ipcc_dpu_initialized)) {
                (*(drv_data)).ipcc_dpu_initialized = ((1 as i32)) != 0;
                client_id = ((hw_fence_utils_get_client_id_priv(drv_data, (((2 as i32)) as u32))) as i32);
                hw_fence_ipcc_enable_protocol(drv_data, ((client_id) as u32));
                hw_fence_ipcc_enable_client_signal_pairs(drv_data, ((client_id) as u32));
            }
            break '__kf_sw_1;
        },
        15..=78 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        79..=142 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        143..=206 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        207..=974 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Unexpected client_id_ext:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_init_controller_signal\0".as_ptr()) as *const u8), (920 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(hw_fence_client)).client_id_ext) };
            ret = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 928
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_init_controller_resources(mut hw_fence_client: *mut msm_hw_fence_client) -> i32 {
    return (0 as i32);
}

// source line 948
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_cleanup_client(mut drv_data: *mut hw_fence_driver_data, mut hw_fence_client: *mut msm_hw_fence_client) {
    mutex_lock((((&raw mut (*(drv_data)).clients_register_lock)) as *mut mutex));
    (*((*(drv_data)).clients).wrapping_offset(((*(hw_fence_client)).client_id) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence_client);
    mutex_unlock((((&raw mut (*(drv_data)).clients_register_lock)) as *mut mutex));
    {
        if (((msm_hw_fence_debug_level) & ((((32 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbglut:%s:%d]freeing client_id:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_cleanup_client\0".as_ptr()) as *const u8), (967 as i32), (*(hw_fence_client)).client_id) };
            }
        }
    }
    kfree(((hw_fence_client) as *const core::ffi::c_void));
}

// source line 971
#[inline(always)]
unsafe extern "C" fn _calculate_hash(mut context: u64, mut seqno: u64, mut m_size: u64) -> i32 {
    let mut a_multiplier: u64 = (((4969 as i32)) as u64);
    let mut c_multiplier: u64 = (((907 as i32)) as u64);
    let mut b_multiplier: u64 = ((context).wrapping_add(((context).wrapping_sub((((1 as i32)) as u64)))));
    return (({ let __a: u64 = ((((((a_multiplier).wrapping_mul(seqno))).wrapping_mul(b_multiplier))).wrapping_add(((c_multiplier).wrapping_mul(context)))); let __b: u64 = m_size; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as i32);
}

// source line 984
#[inline(always)]
unsafe extern "C" fn _get_hw_fence(mut table_total_entries: u32, mut hw_fences_tbl: *mut msm_hw_fence, mut hash: u64) -> *mut msm_hw_fence {
    if ((hash) >= (((table_total_entries) as u64))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] hash:%llu out of max range:%u\n\0".as_ptr()) as *const u8), ((b"_get_hw_fence\0".as_ptr()) as *const u8), (990 as i32), core::ptr::null_mut::<core::ffi::c_void>(), hash, table_total_entries) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence);
    }
    return ((((hw_fences_tbl).wrapping_offset((hash) as isize))) as *mut msm_hw_fence);
}

// source line 997
unsafe extern "C" fn _hw_fence_lookup_next(mut drv_data: *mut hw_fence_driver_data, mut hw_fence: *mut *mut msm_hw_fence, mut hash: *mut u64, mut init_step: u32, mut incr: u32, mut m_size: u32) -> i32 {
    (*(hash)) = { let __a: u64 = (((*(hash))).wrapping_add(((incr) as u64))); let __b: u64 = ((m_size) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
    (*(hw_fence)) = _get_hw_fence(m_size, (*(drv_data)).hw_fences_tbl, (*(hash)));
    if (!(!((*(hw_fence))).is_null())) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to get hw-fence hash:%llu\n\0".as_ptr()) as *const u8), ((b"_hw_fence_lookup_next\0".as_ptr()) as *const u8), (1003 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(hash))) };
        return ((m_size) as i32);
    }
    global_atomic_store(drv_data, (((&raw mut (*((*(hw_fence)))).lock)) as *mut u64), ((1 as i32)) != 0);
    return ((((init_step).wrapping_add(incr))) as i32);
}

// source line 1012
unsafe extern "C" fn _hw_fence_iterator_init(mut drv_data: *mut hw_fence_driver_data, mut hw_fence: *mut *mut msm_hw_fence, mut hash: *mut u64, mut context: u64, mut seqno: u64, mut start_step: u32, mut end_step: u32) -> i32 {
    let mut m_size: u32 = 0 as u32;
    if (((((((((!(!(drv_data).is_null()))) || ((!(!(hw_fence).is_null()))))) || ((!(!(hash).is_null()))))) || (((start_step) >= (end_step))))) || (((end_step) > ((*(drv_data)).hw_fences_tbl_cnt)))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid drv_data:0x%pK hwf:0x%pK h:0x%pK start:%u end:%u tbl_size:%u\n\0".as_ptr()) as *const u8), ((b"_hw_fence_iterator_init\0".as_ptr()) as *const u8), (1022 as i32), core::ptr::null_mut::<core::ffi::c_void>(), drv_data, hw_fence, hash, start_step, end_step, (if !(drv_data).is_null() { (*(drv_data)).hw_fences_tbl_cnt } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return ((end_step) as i32);
    }
    m_size = (*(drv_data)).hw_fences_tbl_cnt;
    (*(hash)) = ((_calculate_hash(context, seqno, ((m_size) as u64))) as u64);
    {
        if (((msm_hw_fence_debug_level) & ((((32 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbglut:%s:%d]ctx:%llu seq:%llu tbl_size:%u start_step:%u initial_hash:%llu\n\0".as_ptr()) as *const u8), ((b"_hw_fence_iterator_init\0".as_ptr()) as *const u8), (1029 as i32), context, seqno, m_size, start_step, (*(hash))) };
            }
        }
    }
    return _hw_fence_lookup_next(drv_data, hw_fence, hash, (0 as u32), start_step, m_size);
}

// source line 1035
unsafe extern "C" fn _hw_fence_iterator_next(mut drv_data: *mut hw_fence_driver_data, mut hw_fence: *mut *mut msm_hw_fence, mut hash: *mut u64, mut curr_step: u32, mut end_step: u32, mut found: bool) -> i32 {
    let mut m_size: u32 = (*(drv_data)).hw_fences_tbl_cnt;
    global_atomic_store(drv_data, (((&raw mut (*((*(hw_fence)))).lock)) as *mut u64), ((0 as i32)) != 0);
    if ((((((curr_step).wrapping_add((((1 as i32)) as u32)))) >= (end_step))) || ((((found) as i32)) != 0)) {
        {
            if (((msm_hw_fence_debug_level) & ((((32 as i32)) as u32)))) != 0 {
                if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x013[hwfence_dbglut:%s:%d]found:%s step:%d max:%d h:%llu v:%u ctx:%llu seq:%llu flg:0x%llx\n\0".as_ptr()) as *const u8), ((b"_hw_fence_iterator_next\0".as_ptr()) as *const u8), (1045 as i32), (if (((found) as i32)) != 0 { ((b"true\0".as_ptr()) as *mut u8) } else { ((b"false\0".as_ptr()) as *mut u8) }), curr_step, end_step, (*(hash)), (*((*(hw_fence)))).valid, (*((*(hw_fence)))).ctx_id, (*((*(hw_fence)))).seq_id, (*((*(hw_fence)))).flags) };
                }
            }
        }
        return (((if (((found) as i32)) != 0 { curr_step } else { ((curr_step).wrapping_add((((1 as i32)) as u32))) })) as i32);
    }
    {
        if (((msm_hw_fence_debug_level) & ((((32 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbglut:%s:%d]cmp failed resolving collision step:%u max:%u hash:%llu\n\0".as_ptr()) as *const u8), ((b"_hw_fence_iterator_next\0".as_ptr()) as *const u8), (1050 as i32), ((curr_step).wrapping_add((((1 as i32)) as u32))), end_step, (*(hash))) };
            }
        }
    }
    return _hw_fence_lookup_next(drv_data, hw_fence, hash, curr_step, (((1 as i32)) as u32), m_size);
}

// source line 1055
unsafe extern "C" fn _hw_fence_match(mut drv_data: *mut hw_fence_driver_data, mut hw_fence: *mut msm_hw_fence, mut hash: u64, mut context: u64, mut seqno: u64, mut hlos_key: u64) -> bool {
    return (((((((*(hw_fence)).ctx_id) == (context))) && ((((*(hw_fence)).seq_id) == (seqno))))) && ((((*((*(drv_data)).hlos_key_tbl).wrapping_offset((hash) as isize))) == (hlos_key))));
}

// source line 1063
unsafe extern "C" fn _cleanup_hw_fence(mut hw_fence: *mut msm_hw_fence) {
    let mut i: i32 = 0 as i32;
    (*(hw_fence)).error = (0 as u32);
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    (*(hw_fence)).ctx_id = (0 as u64);
    (*(hw_fence)).seq_id = (0 as u64);
    (*(hw_fence)).wait_client_mask = (0 as u64);
    (*(hw_fence)).fence_allocator = (0 as u32);
    (*(hw_fence)).fence_signal_client = (0 as u32);
    (*(hw_fence)).flags = (0 as u64);
    (*(hw_fence)).fence_create_time = (0 as u64);
    (*(hw_fence)).fence_trigger_time = (0 as u64);
    (*(hw_fence)).fence_wait_time = (0 as u64);
    (*(hw_fence)).refcount = (0 as u32);
    (*(hw_fence)).parents_cnt = (0 as u32);
    (*(hw_fence)).pending_child_cnt = (0 as u32);
    (*(hw_fence)).h_synx = (0 as u32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (*(hw_fence)).parent_list)) as *mut u64)).wrapping_offset((i) as isize)) = (!((0 as u64)));
        }
    }
    memset((((((&raw mut (*(hw_fence)).client_data)) as *mut u64)) as *mut core::ffi::c_void), (0 as i32), (8u64));
}

// source line 1092
unsafe extern "C" fn _unreserve_hw_fence(mut drv_data: *mut hw_fence_driver_data, mut hw_fence: *mut msm_hw_fence, mut hash: u32) -> i32 {
    if ((((((*(hw_fence)).refcount) as u64)) & ((1073741823 as u64)))) != 0 {
        { let __lp = ((&raw mut (*(hw_fence)).refcount)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    } else {
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((*(hw_fence)).refcount) != 0)) {
        _cleanup_hw_fence(hw_fence);
        (*(hw_fence)).valid = (0 as u32);
        (*((*(drv_data)).hlos_key_tbl).wrapping_offset((hash) as isize)) = (0 as u64);
    }
    {
        if (((msm_hw_fence_debug_level) & ((((32 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbglut:%s:%d]Removed ref on fence alloc:%d ctx:%llu seq:%llu refcount:0x%x hash:%u\n\0".as_ptr()) as *const u8), ((b"_unreserve_hw_fence\0".as_ptr()) as *const u8), (1117 as i32), (*(hw_fence)).fence_allocator, (*(hw_fence)).ctx_id, (*(hw_fence)).seq_id, (*(hw_fence)).refcount, hash) };
            }
        }
    }
    return (0 as i32);
}

// source line 1122
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_destroy_refcount(mut drv_data: *mut hw_fence_driver_data, mut hash: u64, mut r#ref: u32) -> i32 {
    let mut hw_fences_tbl: *mut msm_hw_fence = (*(drv_data)).hw_fences_tbl;
    let mut hw_fence: *mut msm_hw_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence);
    let mut ret: i32 = (0 as i32);
    hw_fence = _get_hw_fence((*(drv_data)).hw_fence_table_entries, hw_fences_tbl, hash);
    if (!(!(hw_fence).is_null())) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] bad hw fence hash:%llu\n\0".as_ptr()) as *const u8), ((b"hw_fence_destroy_refcount\0".as_ptr()) as *const u8), (1130 as i32), core::ptr::null_mut::<core::ffi::c_void>(), hash) };
        return ((22 as i32)).wrapping_neg();
    }
    global_atomic_store(drv_data, (((&raw mut (*(hw_fence)).lock)) as *mut u64), ((1 as i32)) != 0);
    if ((((*(hw_fence)).refcount) & (r#ref))) != 0 {
        { let __lp = ((&raw mut (*(hw_fence)).refcount)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!(r#ref)))); *__lp = __nv; __nv };
    } else {
        global_atomic_store(drv_data, (((&raw mut (*(hw_fence)).lock)) as *mut u64), ((0 as i32)) != 0);
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] fence ctx:%llu seq:%llu hash:%llu ref:0x%x before destroy ref:0x%x\n\0".as_ptr()) as *const u8), ((b"hw_fence_destroy_refcount\0".as_ptr()) as *const u8), (1140 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(hw_fence)).ctx_id, (*(hw_fence)).seq_id, hash, (*(hw_fence)).refcount, r#ref) };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((*(hw_fence)).refcount) != 0)) {
        _cleanup_hw_fence(hw_fence);
        (*(hw_fence)).valid = (0 as u32);
    }
    global_atomic_store(drv_data, (((&raw mut (*(hw_fence)).lock)) as *mut u64), ((0 as i32)) != 0);
    {
        if (((msm_hw_fence_debug_level) & ((((1 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgh:%s:%d]Removed 0x%x refcount on fence hash:%llu ref:0x%x\n\0".as_ptr()) as *const u8), ((b"hw_fence_destroy_refcount\0".as_ptr()) as *const u8), (1153 as i32), r#ref, hash, (*(hw_fence)).refcount) };
            }
        }
    }
    return ret;
}

// source line 1159
unsafe extern "C" fn _reserve_hw_fence(mut drv_data: *mut hw_fence_driver_data, mut hw_fence: *mut msm_hw_fence, mut client_id: u32, mut context: u64, mut seqno: u64, mut hash: u32, mut pending_child_cnt: u32, mut hlos_key: u64) -> i32 {
    _cleanup_hw_fence(hw_fence);
    (*(hw_fence)).valid = (((1 as i32)) as u32);
    (*(hw_fence)).ctx_id = context;
    (*(hw_fence)).seq_id = seqno;
    (*(hw_fence)).fence_allocator = client_id;
    (*(hw_fence)).fence_create_time = hw_fence_get_qtime(drv_data);
    (*(hw_fence)).refcount = (((2147483649 as u64)) as u32);
    (*(hw_fence)).pending_child_cnt = pending_child_cnt;
    (*((*(drv_data)).hlos_key_tbl).wrapping_offset((hash) as isize)) = hlos_key;
    {
        if (((msm_hw_fence_debug_level) & ((((32 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbglut:%s:%d]Reserved fence client:%d ctx:%llu seq:%llu pending_child:%u hash:%u\n\0".as_ptr()) as *const u8), ((b"_reserve_hw_fence\0".as_ptr()) as *const u8), (1180 as i32), client_id, context, seqno, pending_child_cnt, hash) };
            }
        }
    }
    return (0 as i32);
}

// source line 1186
unsafe extern "C" fn _fence_found(mut drv_data: *mut hw_fence_driver_data, mut hw_fence: *mut msm_hw_fence, mut hash: u32) -> i32 {
    if (((((((*(hw_fence)).refcount) as u64)) & ((1073741823 as u64)))) == ((1073741823 as u64))) {
        return ((22 as i32)).wrapping_neg();
    }
    { let __lp = ((&raw mut (*(hw_fence)).refcount)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    {
        if (((msm_hw_fence_debug_level) & ((((32 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbglut:%s:%d]Found fence alloc:%d ctx:%llu seq:%llu refcount:0x%x hash:%u\n\0".as_ptr()) as *const u8), ((b"_fence_found\0".as_ptr()) as *const u8), (1200 as i32), (*(hw_fence)).fence_allocator, (*(hw_fence)).ctx_id, (*(hw_fence)).seq_id, (*(hw_fence)).refcount, hash) };
            }
        }
    }
    return (0 as i32);
}

// source line 1205
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _hw_fence_lookup_and_create_range(mut drv_data: *mut hw_fence_driver_data, mut client_id: u32, mut hlos_key: u64, mut context: u64, mut seqno: u64, mut pending_child_cnt: u32, mut hash: *mut u64, mut start_step: u32, mut end_step: u32, mut flags: u64) -> *mut msm_hw_fence {
    let mut hw_fence: *mut msm_hw_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence);
    let mut hw_fence_found: bool = false;
    let mut ret: i32 = (0 as i32);
    let mut step: u32 = 0 as u32;
    if (((!(!(drv_data).is_null()))) || ((!(!(hash).is_null())))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Invalid input for hw_fence_lookup drv_data:0x%pK hash:0x%pK\n\0".as_ptr()) as *const u8), ((b"_hw_fence_lookup_and_create_range\0".as_ptr()) as *const u8), (1216 as i32), core::ptr::null_mut::<core::ffi::c_void>(), drv_data, hash) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence);
    }
    {
        step = ((_hw_fence_iterator_init(drv_data, (((&raw mut (hw_fence))) as *mut *mut msm_hw_fence), hash, context, seqno, start_step, end_step)) as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: u32 = ((_hw_fence_iterator_next(drv_data, (((&raw mut (hw_fence))) as *mut *mut msm_hw_fence), hash, step, end_step, hw_fence_found)) as u32); step = __v; __v }; }
            if !(((((step) < (end_step))) && ((!(hw_fence_found))))) { break '__kf_loop_1; }
            if (!(((*(hw_fence)).valid) != 0)) {
                ret = _reserve_hw_fence(drv_data, hw_fence, client_id, context, seqno, (((*(hash))) as u32), pending_child_cnt, hlos_key);
                {
                    {
                    }
                    core::arch::asm!("dsb st", options(nostack));
                }
                {
                    if (((msm_hw_fence_debug_level) & ((((2 as i32)) as u32)))) != 0 {
                        if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x013[hwfence_dbgl:%s:%d]client_id:%u ctx:%llu seqno:%llu hash:%llu step:%u\n\0".as_ptr()) as *const u8), ((b"_hw_fence_lookup_and_create_range\0".as_ptr()) as *const u8), (1231 as i32), client_id, context, seqno, (*(hash)), step) };
                        }
                    }
                }
                hw_fence_found = ((1 as i32)) != 0;
            } else {
                if _hw_fence_match(drv_data, hw_fence, (*(hash)), context, seqno, hlos_key) {
                    hw_fence_found = ((1 as i32)) != 0;
                    if (((flags) & ((2 as u64)))) != 0 {
                        ret = _fence_found(drv_data, hw_fence, (((*(hash))) as u32));
                    } else {
                        ret = ((114 as i32)).wrapping_neg();
                    }
                    {
                        if (((msm_hw_fence_debug_level) & ((((2 as i32)) as u32)))) != 0 {
                            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                                { {
}
_printk(((b"\x013[hwfence_dbgl:%s:%d]client_id:%u ctx:%llu seqno:%llu hash:%llu step:%u\n\0".as_ptr()) as *const u8), ((b"_hw_fence_lookup_and_create_range\0".as_ptr()) as *const u8), (1242 as i32), client_id, context, seqno, (*(hash)), step) };
                            }
                        }
                    }
                }
            }
        }
    }
    if ((ret) == (((114 as i32)).wrapping_neg())) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] can't create hfence w/ same ctx:%llu seq:%llu hlos_key:0x%pK\n\0".as_ptr()) as *const u8), ((b"_hw_fence_lookup_and_create_range\0".as_ptr()) as *const u8), (1248 as i32), core::ptr::null_mut::<core::ffi::c_void>(), context, seqno, (if ((context) == (hlos_key)) { (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void) } else { ((hlos_key) as *mut core::ffi::c_void) })) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence);
    }
    if (((!(hw_fence_found))) || ((ret) != 0)) {
        {
            if (((msm_hw_fence_debug_level) & ((((32 as i32)) as u32)))) != 0 {
                if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x013[hwfence_dbglut:%s:%d]fail to process create hw_fence ctx:%llu seq:%llu start:%u end:%u\n\0".as_ptr()) as *const u8), ((b"_hw_fence_lookup_and_create_range\0".as_ptr()) as *const u8), (1255 as i32), context, seqno, start_step, end_step) };
                }
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence);
    }
    return hw_fence;
}

// source line 1262
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _hw_fence_lookup_and_create(mut drv_data: *mut hw_fence_driver_data, mut client_id: u32, mut hlos_key: u64, mut context: u64, mut seqno: u64, mut pending_child_cnt: u32, mut hash: *mut u64) -> *mut msm_hw_fence {
    return _hw_fence_lookup_and_create_range(drv_data, client_id, hlos_key, context, seqno, pending_child_cnt, hash, (0 as u32), (*(drv_data)).hw_fences_tbl_cnt, (0 as u64));
}

// source line 1269
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _hw_fence_lookup_and_process_range(mut drv_data: *mut hw_fence_driver_data, mut hlos_key: u64, mut context: u64, mut seqno: u64, mut hash: *mut u64, mut start_step: u32, mut end_step: u32, mut process_fn: Option<unsafe extern "C" fn(*mut hw_fence_driver_data, *mut msm_hw_fence, u32) -> i32>) -> *mut msm_hw_fence {
    let mut hw_fence: *mut msm_hw_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence);
    let mut hw_fence_found: bool = false;
    let mut ret: i32 = (0 as i32);
    let mut step: u32 = 0 as u32;
    if (((((!(!(drv_data).is_null()))) || ((!(!(hash).is_null()))))) || ((!((process_fn).is_some())))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Invalid input drv_data:0x%pK hash:0x%pK process_fn:0x%pK\n\0".as_ptr()) as *const u8), ((b"_hw_fence_lookup_and_process_range\0".as_ptr()) as *const u8), (1281 as i32), core::ptr::null_mut::<core::ffi::c_void>(), drv_data, hash, process_fn) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence);
    }
    {
        step = ((_hw_fence_iterator_init(drv_data, (((&raw mut (hw_fence))) as *mut *mut msm_hw_fence), hash, context, seqno, start_step, end_step)) as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: u32 = ((_hw_fence_iterator_next(drv_data, (((&raw mut (hw_fence))) as *mut *mut msm_hw_fence), hash, step, end_step, hw_fence_found)) as u32); step = __v; __v }; }
            if !(((((step) < (end_step))) && ((!(hw_fence_found))))) { break '__kf_loop_1; }
            if _hw_fence_match(drv_data, hw_fence, (*(hash)), context, seqno, hlos_key) {
                ret = ((process_fn).unwrap_unchecked())(drv_data, hw_fence, (((*(hash))) as u32));
                {
                    if (((msm_hw_fence_debug_level) & ((((2 as i32)) as u32)))) != 0 {
                        if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x013[hwfence_dbgl:%s:%d]ctx:%llu seqno:%llu hash:%llu step:%u\n\0".as_ptr()) as *const u8), ((b"_hw_fence_lookup_and_process_range\0".as_ptr()) as *const u8), (1291 as i32), context, seqno, (*(hash)), step) };
                        }
                    }
                }
                hw_fence_found = ((1 as i32)) != 0;
            }
        }
    }
    if (((!(hw_fence_found))) || ((ret) != 0)) {
        {
            if (((msm_hw_fence_debug_level) & ((((32 as i32)) as u32)))) != 0 {
                if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x013[hwfence_dbglut:%s:%d]fail to process create hw_fence ctx:%llu seq:%llu\n\0".as_ptr()) as *const u8), ((b"_hw_fence_lookup_and_process_range\0".as_ptr()) as *const u8), (1299 as i32), context, seqno) };
                }
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence);
    }
    return hw_fence;
}

// source line 1306
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _hw_fence_lookup_and_process(mut drv_data: *mut hw_fence_driver_data, mut hlos_key: u64, mut context: u64, mut seqno: u64, mut hash: *mut u64, mut process_fn: Option<unsafe extern "C" fn(*mut hw_fence_driver_data, *mut msm_hw_fence, u32) -> i32>) -> *mut msm_hw_fence {
    return _hw_fence_lookup_and_process_range(drv_data, hlos_key, context, seqno, hash, (0 as u32), (*(drv_data)).hw_fences_tbl_cnt, process_fn);
}

// source line 1316
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_dma_fence_init(mut hw_fence_client: *mut msm_hw_fence_client, mut context: u64, mut seqno: u64) -> *mut dma_fence {
    let mut fence: *mut hw_dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hw_dma_fence);
    let mut fence_lock: *mut spinlock = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spinlock);
    fence_lock = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((4u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((4u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut spinlock);
    if (!(!(fence_lock).is_null())) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut dma_fence);
    }
    fence = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((200u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((200u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut hw_dma_fence);
    if (!(!(fence).is_null())) {
        kfree(((fence_lock) as *const core::ffi::c_void));
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut dma_fence);
    }
    snprintf((((&raw mut (*(fence)).name)) as *mut u8), (((64 as i32)) as u64), ((b"hwfence:id:%d:ctx=%llu:seqno:%llu\0".as_ptr()) as *const u8), (*(hw_fence_client)).client_id, context, seqno);
    {
        spinlock_check(fence_lock);
        (*(fence_lock)) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    {
        if (((msm_hw_fence_debug_level) & ((((2 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgl:%s:%d]creating dma_fence for client:%d ctx:%llu seqno:%llu\n\0".as_ptr()) as *const u8), ((b"hw_dma_fence_init\0".as_ptr()) as *const u8), (1338 as i32), (*(hw_fence_client)).client_id, context, seqno) };
            }
        }
    }
    dma_fence_init((((&raw mut (*(fence)).base)) as *mut dma_fence), (((((&raw mut (hw_fence_dbg_ops))) as *mut dma_fence_ops)) as *const dma_fence_ops), fence_lock, context, seqno);
    (*(fence)).client_handle = ((hw_fence_client) as *mut core::ffi::c_void);
    return ((fence) as *mut dma_fence);
}

// source line 1346
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_dma_fence_table_add(mut drv_data: *mut hw_fence_driver_data, mut hw_fence_client: *mut msm_hw_fence_client, mut fence: *mut dma_fence, mut hw_fence_hash: u64) -> i32 {
    let mut hw_dma_fence: *mut hw_dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hw_dma_fence);
    let mut dma_fence_key: u32 = (({ let __a: u64 = hw_fence_hash; let __b: u64 = (((4096 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
    let mut flags: u64 = 0 as u64;
    if (((((!(!(fence).is_null()))) || ((!(!(drv_data).is_null()))))) || ((!(!(hw_fence_client).is_null())))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid params fence:0x%pK drv_data:0x%pK hw_fence_client:0x%pK\n\0".as_ptr()) as *const u8), ((b"hw_fence_dma_fence_table_add\0".as_ptr()) as *const u8), (1355 as i32), core::ptr::null_mut::<core::ffi::c_void>(), fence, drv_data, hw_fence_client) };
        return ((22 as i32)).wrapping_neg();
    }
    hw_dma_fence = to_hw_dma_fence(fence);
    {
        if (((msm_hw_fence_debug_level) & ((((2 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgl:%s:%d]add hw_dma_fence:%pK client:%d ctx:%llu seqno:%llu key:%u hash:%llu\n\0".as_ptr()) as *const u8), ((b"hw_fence_dma_fence_table_add\0".as_ptr()) as *const u8), (1362 as i32), hw_dma_fence, (*(hw_fence_client)).client_id, (*(fence)).context, (*(fence)).seqno, dma_fence_key, hw_fence_hash) };
            }
        }
    }
    (*(hw_dma_fence)).dma_fence_key = dma_fence_key;
    (*(hw_dma_fence)).is_internal = ((1 as i32)) != 0;
    ((*(hw_dma_fence)).signal_cb).hash = hw_fence_hash;
    ((*(hw_dma_fence)).signal_cb).drv_data = drv_data;
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(drv_data)).dma_fence_table_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    hlist_add_head((((&raw mut (*(hw_dma_fence)).node)) as *mut hlist_node), (((((((&raw mut (*(drv_data)).dma_fence_table)) as *mut hlist_head)).wrapping_offset((hash_32(dma_fence_key, (((12 as i32)) as u32))) as isize))) as *mut hlist_head));
    spin_unlock_irqrestore((((&raw mut (*(drv_data)).dma_fence_table_lock)) as *mut spinlock), flags);
    return (0 as i32);
}

// source line 1376
unsafe extern "C" fn msm_hw_fence_internal_signal_callback(mut fence: *mut dma_fence, mut cb: *mut dma_fence_cb) {
    let mut signal_cb: *mut hw_fence_signal_cb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hw_fence_signal_cb);
    if (((!(!(fence).is_null()))) || ((!(!(cb).is_null())))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Invalid params fence:0x%pK cb:0x%pK\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_internal_signal_callback\0".as_ptr()) as *const u8), (1381 as i32), core::ptr::null_mut::<core::ffi::c_void>(), fence, cb) };
        return;
    }
    {
        if (((msm_hw_fence_debug_level) & ((((64 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgirq:%s:%d]dma-fence signal callback ctx:%llu seqno:%llu flags:%lx err:%d\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_internal_signal_callback\0".as_ptr()) as *const u8), (1386 as i32), (*(fence)).context, (*(fence)).seqno, (*(fence)).flags, (*(fence)).error) };
            }
        }
    }
    signal_cb = ((cb) as *mut hw_fence_signal_cb);
    if (hw_fence_signal_fence((*(signal_cb)).drv_data, fence, (*(signal_cb)).hash, (((*(fence)).error) as u32), ((0 as i32)) != 0)) != 0 {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to signal fence ctx:%llu seq:%llu hash:%llu err:%u\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_internal_signal_callback\0".as_ptr()) as *const u8), (1392 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(fence)).context, (*(fence)).seqno, (*(signal_cb)).hash, (*(fence)).error) };
    }
}

// source line 1396
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_internal_dma_fence_create(mut drv_data: *mut hw_fence_driver_data, mut hw_fence_client: *mut msm_hw_fence_client, mut hash: *mut u64) -> *mut dma_fence {
    let mut hw_dma_fence: *mut hw_dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hw_dma_fence);
    let mut hw_fence: *mut msm_hw_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence);
    let mut fence: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    let mut context: u64 = 0 as u64;
    let mut seqno: u64 = 0 as u64;
    let mut ret: i32 = 0 as i32;
    '__lbl_error: {
        ret = (0 as i32);
        if (((((!(!(drv_data).is_null()))) || ((!(!(hw_fence_client).is_null()))))) || ((!(!(hash).is_null())))) {
            return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut dma_fence);
        }
        context = (*(hw_fence_client)).context_id;
        seqno = ((atomic_add_return((1 as i32), (((&raw mut (*(hw_fence_client)).seqno)) as *mut atomic_t))) as u64);
        fence = hw_dma_fence_init(hw_fence_client, context, seqno);
        if IS_ERR_OR_NULL(((fence) as *const core::ffi::c_void)) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to create internal dma-fence client:%d ctx:%llu seq:%llu\n\0".as_ptr()) as *const u8), ((b"hw_fence_internal_dma_fence_create\0".as_ptr()) as *const u8), (1413 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(hw_fence_client)).client_id, context, seqno) };
            return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut dma_fence);
        }
        ret = hw_fence_create(drv_data, hw_fence_client, ((fence) as u64), context, seqno, hash);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to back internal dma-fence client:%d ctx:%llu seq:%llu\n\0".as_ptr()) as *const u8), ((b"hw_fence_internal_dma_fence_create\0".as_ptr()) as *const u8), (1420 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(hw_fence_client)).client_id, context, seqno) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        hw_fence = _get_hw_fence((*(drv_data)).hw_fence_table_entries, (*(drv_data)).hw_fences_tbl, (*(hash)));
        if (!(!(hw_fence).is_null())) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] bad hw fence hash:%llu client:%u\n\0".as_ptr()) as *const u8), ((b"hw_fence_internal_dma_fence_create\0".as_ptr()) as *const u8), (1427 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(hash)), (*(hw_fence_client)).client_id) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        global_atomic_store(drv_data, (((&raw mut (*(hw_fence)).lock)) as *mut u64), ((1 as i32)) != 0);
        { let __lp = ((&raw mut (*(hw_fence)).flags)) as *mut u64; let __old = *__lp; let __nv = (__old | ((4 as u64))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(hw_fence)).refcount)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1073741824 as u64)) as u32))); *__lp = __nv; __nv };
        global_atomic_store(drv_data, (((&raw mut (*(hw_fence)).lock)) as *mut u64), ((0 as i32)) != 0);
        set_bit((((31 as i32)) as i64), (((((&raw mut (*(fence)).flags)) as *mut u64)) as *mut u64));
        ret = hw_fence_dma_fence_table_add(drv_data, hw_fence_client, fence, (*(hash)));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to add hw-fence ctx:%llu seq:%llu hash:%llu to dma-fence table\n\0".as_ptr()) as *const u8), ((b"hw_fence_internal_dma_fence_create\0".as_ptr()) as *const u8), (1443 as i32), core::ptr::null_mut::<core::ffi::c_void>(), context, seqno, (*(hash))) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        hw_dma_fence = to_hw_dma_fence(fence);
        ret = dma_fence_add_callback(fence, (((&raw mut ((*(hw_dma_fence)).signal_cb).fence_cb)) as *mut dma_fence_cb), Some(msm_hw_fence_internal_signal_callback));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Failed to add signal callback ctx:%llu seq:%llu hash:%llu ret:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_internal_dma_fence_create\0".as_ptr()) as *const u8), (1454 as i32), core::ptr::null_mut::<core::ffi::c_void>(), context, seqno, (*(hash)), ret) };
        }
    } // label: error
    if (ret) != 0 {
        dma_fence_put(fence);
        return ((__kforge_err_ptr((((ret) as i64)) as i64)) as *mut dma_fence);
    }
    return fence;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence)
}

// source line 1465
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_dma_fence_find(mut drv_data: *mut hw_fence_driver_data, mut hw_fence_hash: u64, mut incr_refcount: bool) -> *mut dma_fence {
    let mut dma_fence_key: u32 = (({ let __a: u64 = hw_fence_hash; let __b: u64 = (((4096 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
    let mut hw_dma_fence: *mut hw_dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hw_dma_fence);
    let mut curr: *mut hw_dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hw_dma_fence);
    let mut fence: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    let mut flags: u64 = 0 as u64;
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(drv_data)).dma_fence_table_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    {
        curr = { let mut ____ptr: *mut hlist_node = (*((((((((&raw mut (*(drv_data)).dma_fence_table)) as *mut hlist_head)).wrapping_offset((hash_32(dma_fence_key, (((12 as i32)) as u32))) as isize))) as *mut hlist_head))).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((184 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hw_dma_fence) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut hw_dma_fence) }) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut hw_dma_fence = { let mut ____ptr: *mut hlist_node = ((*(curr)).node).next;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((184 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hw_dma_fence) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut hw_dma_fence) }) }; curr = __v; __v }; }
            if !(!(curr).is_null()) { break '__kf_loop_1; }
            if ((hw_fence_hash) == (((*(curr)).signal_cb).hash)) {
                hw_dma_fence = curr;
                fence = (((&raw mut (*(hw_dma_fence)).base)) as *mut dma_fence);
                if incr_refcount {
                    dma_fence_get(fence);
                }
                break '__kf_loop_1;
            }
        }
    }
    spin_unlock_irqrestore((((&raw mut (*(drv_data)).dma_fence_table_lock)) as *mut spinlock), flags);
    {
        if (((msm_hw_fence_debug_level) & ((((2 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgl:%s:%d]hw_dma_fence: %s:%pK ctx:%llu seqno:%llu key:%u dma_fence_ref:%u incr:%s\n\0".as_ptr()) as *const u8), ((b"hw_fence_dma_fence_find\0".as_ptr()) as *const u8), (1489 as i32), (if !(fence).is_null() { ((b"found\0".as_ptr()) as *mut u8) } else { ((b"not found\0".as_ptr()) as *mut u8) }), hw_dma_fence, (if !(fence).is_null() { (*(fence)).context } else { (0 as u64) }), (if !(fence).is_null() { (*(fence)).seqno } else { (0 as u64) }), dma_fence_key, (if !(fence).is_null() { kref_read((((((&raw mut (*(fence)).refcount)) as *mut kref)) as *const kref)) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if (((incr_refcount) as i32)) != 0 { ((b"true\0".as_ptr()) as *mut u8) } else { ((b"false\0".as_ptr()) as *mut u8) })) };
            }
        }
    }
    return fence;
}

// source line 1494
unsafe extern "C" fn hw_fence_dma_fence_table_del(mut drv_data: *mut hw_fence_driver_data, mut hash: u64, mut flags: u64, mut error: u32) -> i32 {
    let mut hw_dma_fence: *mut hw_dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hw_dma_fence);
    let mut fence: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    let mut lock_flags: u64 = 0 as u64;
    let mut ret: i32 = (0 as i32);
    fence = hw_fence_dma_fence_find(drv_data, hash, ((0 as i32)) != 0);
    if IS_ERR_OR_NULL(((fence) as *const core::ffi::c_void)) {
        return ((__kforge_ptr_err(((fence) as *const core::ffi::c_void))) as i32);
    }
    hw_dma_fence = to_hw_dma_fence(fence);
    {
        if (((msm_hw_fence_debug_level) & ((((2 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgl:%s:%d]removing dma_fence ctx:%llu seqno:%llu key:%u dma_fence_ref:%u\n\0".as_ptr()) as *const u8), ((b"hw_fence_dma_fence_table_del\0".as_ptr()) as *const u8), (1510 as i32), (*(fence)).context, (*(fence)).seqno, (*(hw_dma_fence)).dma_fence_key, kref_read((((((&raw mut (*(fence)).refcount)) as *mut kref)) as *const kref))) };
            }
        }
    }
    {
        {
            (1 as i32);
            lock_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(drv_data)).dma_fence_table_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if hash_hashed((((&raw mut (*(hw_dma_fence)).node)) as *mut hlist_node)) {
        hash_del((((&raw mut (*(hw_dma_fence)).node)) as *mut hlist_node));
    } else {
        ret = ((22 as i32)).wrapping_neg();
    }
    spin_unlock_irqrestore((((&raw mut (*(drv_data)).dma_fence_table_lock)) as *mut spinlock), lock_flags);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] internally owned dma-fence is not in table ctx:%llu seqno:%llu key:%u\n\0".as_ptr()) as *const u8), ((b"hw_fence_dma_fence_table_del\0".as_ptr()) as *const u8), (1522 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(fence)).context, (*(fence)).seqno, (*(hw_dma_fence)).dma_fence_key) };
    }
    dma_fence_remove_callback(fence, (((&raw mut ((*(hw_dma_fence)).signal_cb).fence_cb)) as *mut dma_fence_cb));
    {
        {
            (1 as i32);
            lock_flags = _raw_spin_lock_irqsave(spinlock_check(dma_fence_spinlock(fence)));
        }
        {
        }
        {
        }
    }
    if (!(dma_fence_is_signaled(fence))) {
        if (!((((flags) & ((1 as u64)))) != 0)) {
            error = (((4 as i32)) as u32);
        }
        if (error) != 0 {
            dma_fence_set_error(fence, (((error).wrapping_neg()) as i32));
        }
        dma_fence_signal_locked(fence);
    }
    spin_unlock_irqrestore(dma_fence_spinlock(fence), lock_flags);
    dma_fence_put(fence);
    return ret;
}

// source line 1541
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_create(mut drv_data: *mut hw_fence_driver_data, mut hw_fence_client: *mut msm_hw_fence_client, mut hlos_key: u64, mut context: u64, mut seqno: u64, mut hash: *mut u64) -> i32 {
    let mut client_id: u32 = (*(hw_fence_client)).client_id;
    let mut ret: i32 = (0 as i32);
    if (!(!(_hw_fence_lookup_and_create(drv_data, client_id, hlos_key, context, seqno, (0 as u32), hash)).is_null())) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Fail to create fence client:%u ctx:%llu seqno:%llu\n\0".as_ptr()) as *const u8), ((b"hw_fence_create\0".as_ptr()) as *const u8), (1551 as i32), core::ptr::null_mut::<core::ffi::c_void>(), client_id, context, seqno) };
        ret = ((22 as i32)).wrapping_neg();
    }
    if (!((*(drv_data)).fctl_ready)) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] unable to create hw-fence while fctl is not in valid state\n\0".as_ptr()) as *const u8), ((b"hw_fence_create\0".as_ptr()) as *const u8), (1560 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
        hw_fence_destroy_refcount(drv_data, (*(hash)), (((2147483648 as u64)) as u32));
        hw_fence_destroy_with_hash(drv_data, hw_fence_client, (*(hash)));
        return ((11 as i32)).wrapping_neg();
    }
    if (*(hw_fence_client)).skip_fctl_ref {
        ret = hw_fence_destroy_refcount(drv_data, (*(hash)), (((2147483648 as u64)) as u32));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Can't remove fctl ref client:%u ctx:%llu seqno:%llu hash:%llu\n\0".as_ptr()) as *const u8), ((b"hw_fence_create\0".as_ptr()) as *const u8), (1570 as i32), core::ptr::null_mut::<core::ffi::c_void>(), client_id, context, seqno, (*(hash))) };
        }
    }
    return ret;
}

// source line 1576
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_destroy(mut drv_data: *mut hw_fence_driver_data, mut hw_fence_client: *mut msm_hw_fence_client, mut hlos_key: u64, mut context: u64, mut seqno: u64) -> i32 {
    let mut client_id: u32 = (*(hw_fence_client)).client_id;
    let mut ret: i32 = (0 as i32);
    let mut hash: u64 = 0 as u64;
    if (!(!(_hw_fence_lookup_and_process(drv_data, hlos_key, context, seqno, (((&raw mut (hash))) as *mut u64), Some(_unreserve_hw_fence))).is_null())) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Fail removing ref on fence client:%u ctx:%llu seqno:%llu\n\0".as_ptr()) as *const u8), ((b"hw_fence_destroy\0".as_ptr()) as *const u8), (1587 as i32), core::ptr::null_mut::<core::ffi::c_void>(), client_id, context, seqno) };
        ret = ((22 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 1598
unsafe extern "C" fn hw_fence_put_and_unlock(mut drv_data: *mut hw_fence_driver_data, mut client_id: u32, mut hw_fence: *mut msm_hw_fence, mut hash: u64) -> i32 {
    let mut release_dma: bool = false;
    let mut ret: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    let mut error: u32 = 0 as u32;
    '__lbl_end: {
        release_dma = ((0 as i32)) != 0;
        ret = (0 as i32);
        if ((((((*(hw_fence)).refcount) as u64)) & ((1073741823 as u64)))) != 0 {
            { let __lp = ((&raw mut (*(hw_fence)).refcount)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        } else {
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if ((((((*(hw_fence)).flags) & ((4 as u64)))) != 0) && ((!(((((((*(hw_fence)).refcount) as u64)) & ((1073741823 as u64)))) != 0)))) {
            { let __lp = ((&raw mut (*(hw_fence)).flags)) as *mut u64; let __old = *__lp; let __nv = (__old & ((!((4 as u64))))); *__lp = __nv; __nv };
            release_dma = ((1 as i32)) != 0;
            flags = (*(hw_fence)).flags;
            error = (*(hw_fence)).error;
        }
        if (!(((*(hw_fence)).refcount) != 0)) {
            _cleanup_hw_fence(hw_fence);
            (*(hw_fence)).valid = (0 as u32);
        }
    } // label: end
    global_atomic_store(drv_data, (((&raw mut (*(hw_fence)).lock)) as *mut u64), ((0 as i32)) != 0);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] fence client:%d ctx:%llu seq:%llu hash:%llu ref:0x%x before decr\n\0".as_ptr()) as *const u8), ((b"hw_fence_put_and_unlock\0".as_ptr()) as *const u8), (1633 as i32), core::ptr::null_mut::<core::ffi::c_void>(), client_id, (*(hw_fence)).ctx_id, (*(hw_fence)).seq_id, hash, (*(hw_fence)).refcount) };
        return ret;
    }
    if release_dma {
        ret = hw_fence_dma_fence_table_del(drv_data, hash, flags, error);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Failed to delete internal dma-fence for hw-fence hash:%llu\n\0".as_ptr()) as *const u8), ((b"hw_fence_put_and_unlock\0".as_ptr()) as *const u8), (1641 as i32), core::ptr::null_mut::<core::ffi::c_void>(), hash) };
        }
    }
    return ret;
    0 as i32
}

// source line 1647
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_destroy_with_hash(mut drv_data: *mut hw_fence_driver_data, mut hw_fence_client: *mut msm_hw_fence_client, mut hash: u64) -> i32 {
    let mut client_id: u32 = (if !(hw_fence_client).is_null() { (*(hw_fence_client)).client_id } else { (((!((0 as i32)))) as u32) });
    let mut hw_fences_tbl: *mut msm_hw_fence = (*(drv_data)).hw_fences_tbl;
    let mut hw_fence: *mut msm_hw_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence);
    hw_fence = _get_hw_fence((*(drv_data)).hw_fence_table_entries, hw_fences_tbl, hash);
    if (!(!(hw_fence).is_null())) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] bad hw fence hash:%llu client:%u\n\0".as_ptr()) as *const u8), ((b"hw_fence_destroy_with_hash\0".as_ptr()) as *const u8), (1656 as i32), core::ptr::null_mut::<core::ffi::c_void>(), hash, client_id) };
        return ((22 as i32)).wrapping_neg();
    }
    global_atomic_store(drv_data, (((&raw mut (*(hw_fence)).lock)) as *mut u64), ((1 as i32)) != 0);
    return hw_fence_put_and_unlock(drv_data, client_id, hw_fence, hash);
}

// source line 1664
unsafe extern "C" fn _hw_fence_process_join_fence(mut drv_data: *mut hw_fence_driver_data, mut hw_fence_client: *mut msm_hw_fence_client, mut array: *mut dma_fence_array, mut hash: *mut u64, mut create: bool) -> *mut msm_hw_fence {
    let mut hw_fences_tbl: *mut msm_hw_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence);
    let mut join_fence: *mut msm_hw_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence);
    let mut context: u64 = 0 as u64;
    let mut seqno: u64 = 0 as u64;
    let mut client_id: u32 = 0 as u32;
    let mut pending_child_cnt: u32 = 0 as u32;
    hw_fences_tbl = (*(drv_data)).hw_fences_tbl;
    context = ((*(array)).base).context;
    seqno = ((*(array)).base).seqno;
    pending_child_cnt = (*(array)).num_fences;
    client_id = (!((0 as u32)));
    if create {
        join_fence = _hw_fence_lookup_and_create(drv_data, client_id, ((array) as u64), context, seqno, pending_child_cnt, hash);
        if (!(!(join_fence).is_null())) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Fail to create join fence client:%u ctx:%llu seqno:%llu\n\0".as_ptr()) as *const u8), ((b"_hw_fence_process_join_fence\0".as_ptr()) as *const u8), (1696 as i32), core::ptr::null_mut::<core::ffi::c_void>(), client_id, context, seqno) };
        }
    } else {
        if (hw_fence_destroy_refcount(drv_data, (*(hash)), (((2147483648 as u64)) as u32))) != 0 {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Fail destroy join fence client:%u ctx:%llu seq:%llu hash:%llu\n\0".as_ptr()) as *const u8), ((b"_hw_fence_process_join_fence\0".as_ptr()) as *const u8), (1699 as i32), core::ptr::null_mut::<core::ffi::c_void>(), client_id, context, seqno, (*(hash))) };
        }
    }
    return join_fence;
}

// source line 1705
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_hw_fence_find(mut drv_data: *mut hw_fence_driver_data, mut hw_fence_client: *mut msm_hw_fence_client, mut hlos_key: u64, mut context: u64, mut seqno: u64, mut hash: *mut u64) -> *mut msm_hw_fence {
    let mut hw_fence: *mut msm_hw_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence);
    let mut client_id: u32 = (if !(hw_fence_client).is_null() { (*(hw_fence_client)).client_id } else { (((!((0 as i32)))) as u32) });
    hw_fence = _hw_fence_lookup_and_process(drv_data, hlos_key, context, seqno, hash, Some(_fence_found));
    if (!(!(hw_fence).is_null())) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Fail to find hw fence client:%u ctx:%llu seqno:%llu\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_find\0".as_ptr()) as *const u8), (1717 as i32), core::ptr::null_mut::<core::ffi::c_void>(), client_id, context, seqno) };
    }
    return hw_fence;
}

// source line 1722
unsafe extern "C" fn _fence_ctl_signal(mut drv_data: *mut hw_fence_driver_data, mut hw_fence_client: *mut msm_hw_fence_client, mut hw_fence: *mut msm_hw_fence, mut hash: u64, mut flags: u64, mut client_data: u64, mut error: u32, mut signal_from_import: bool) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut tx_client_id: u32 = (*(drv_data)).ipcc_client_pid;
    let mut rx_client_id: u32 = (((*(hw_fence_client)).ipc_client_vid) as u32);
    {
        if (((msm_hw_fence_debug_level) & ((((1 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgh:%s:%d]We must signal the client now! hfence hash:%llu\n\0".as_ptr()) as *const u8), ((b"_fence_ctl_signal\0".as_ptr()) as *const u8), (1730 as i32), hash) };
            }
        }
    }
    if (((error) != 0) && (((*(hw_fence_client)).fence_error_cb).is_some())) {
        ret = hw_fence_utils_fence_error_cb(hw_fence_client, (*(hw_fence)).ctx_id, (*(hw_fence)).seq_id, hash, flags, error);
    } else {
        if ((((((*(hw_fence_client)).signaled_update_rxq) as i32)) != 0) || (((((((*(hw_fence_client)).update_rxq) as i32)) != 0) && ((!(signal_from_import)))))) {
            ret = hw_fence_update_queue(drv_data, hw_fence_client, (*(hw_fence)).ctx_id, (*(hw_fence)).seq_id, hash, flags, client_data, error, (1 as i32));
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Can't update rxq clt:%d h:%llu ctx:%llu sq:%llu e:%d\n\0".as_ptr()) as *const u8), ((b"_fence_ctl_signal\0".as_ptr()) as *const u8), (1746 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (if !(hw_fence_client).is_null() { (*(hw_fence_client)).client_id } else { ((((1 as i32)).wrapping_neg()) as u32) }), hash, (*(hw_fence)).ctx_id, (*(hw_fence)).seq_id, error) };
                return ret;
            }
        }
        if (((((!((*(drv_data)).has_soccp))) && ((((*(hw_fence_client)).client_id) >= ((((8 as i32)) as u32)))))) && ((((*(hw_fence_client)).client_id) <= ((((14 as i32)) as u32))))) {
            ret = process_validation_client_loopback(drv_data, (((*(hw_fence_client)).client_id) as i32));
            return ret;
        }
        if ((((((*(hw_fence_client)).signaled_send_ipc) as i32)) != 0) || ((!(signal_from_import)))) {
            hw_fence_ipcc_trigger_signal(drv_data, tx_client_id, rx_client_id, (((*(hw_fence_client)).ipc_signal_id) as u32));
        }
    }
    return ret;
}

// source line 1770
unsafe extern "C" fn _cleanup_join_and_child_fences(mut drv_data: *mut hw_fence_driver_data, mut hw_fence_client: *mut msm_hw_fence_client, mut iteration: i32, mut array: *mut dma_fence_array, mut join_fence: *mut msm_hw_fence, mut hash_join_fence: u64) {
    let mut child_fence: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    let mut hw_fence_child: *mut msm_hw_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence);
    let mut child_is_signaled: bool = false;
    let mut idx: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut hash: u64 = 0 as u64;
    '__lbl_destroy_fence: {
        hash = (0 as u64);
        if (!(!((*(array)).fences).is_null())) {
            break '__lbl_destroy_fence;
        }
        {
            idx = iteration;
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_sub(1); idx = __nv; __old }; }
                if !(((idx) >= ((0 as i32)))) { break '__kf_loop_1; }
                child_fence = (*((*(array)).fences).wrapping_offset((idx) as isize));
                if (!(!(child_fence).is_null())) {
                    { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid child fence idx:%d\n\0".as_ptr()) as *const u8), ((b"_cleanup_join_and_child_fences\0".as_ptr()) as *const u8), (1787 as i32), core::ptr::null_mut::<core::ffi::c_void>(), idx) };
                    continue '__kf_loop_1;
                }
                hw_fence_child = hw_fence_find_with_dma_fence(drv_data, hw_fence_client, child_fence, (((&raw mut (hash))) as *mut u64), (((&raw mut (child_is_signaled))) as *mut bool), ((0 as i32)) != 0);
                if child_is_signaled {
                    continue '__kf_loop_1;
                } else {
                    if (!(!(hw_fence_child).is_null())) {
                        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Cannot cleanup child fence context:%llu seqno:%llu hash:%llu\n\0".as_ptr()) as *const u8), ((b"_cleanup_join_and_child_fences\0".as_ptr()) as *const u8), (1797 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(child_fence)).context, (*(child_fence)).seqno, hash) };
                        continue '__kf_loop_1;
                    }
                }
                global_atomic_store(drv_data, (((&raw mut (*(hw_fence_child)).lock)) as *mut u64), ((1 as i32)) != 0);
                {
                    j = (((*(hw_fence_child)).parents_cnt) as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_sub(1); j = __nv; __old }; }
                        if !(((j) > ((0 as i32)))) { break '__kf_loop_2; }
                        if ((j) > ((3 as i32))) {
                            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Invalid max parents_cnt:%d, will reset to max:%d\n\0".as_ptr()) as *const u8), ((b"_cleanup_join_and_child_fences\0".as_ptr()) as *const u8), (1812 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(hw_fence_child)).parents_cnt, (3 as i32)) };
                            j = (3 as i32);
                        }
                        if (((*((((&raw mut (*(hw_fence_child)).parent_list)) as *mut u64)).wrapping_offset((((j).wrapping_sub((1 as i32)))) as isize))) == (hash_join_fence)) {
                            (*((((&raw mut (*(hw_fence_child)).parent_list)) as *mut u64)).wrapping_offset((((j).wrapping_sub((1 as i32)))) as isize)) = (!((0 as u64)));
                            if ((*(hw_fence_child)).parents_cnt) != 0 {
                                { let __lp = ((&raw mut (*(hw_fence_child)).parents_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                            }
                            {
                                {
                                }
                                core::arch::asm!("dsb st", options(nostack));
                            }
                        }
                    }
                }
                hw_fence_put_and_unlock(drv_data, (*(hw_fence_client)).client_id, hw_fence_child, hash);
            }
        }
    } // label: destroy_fence
    _hw_fence_process_join_fence(drv_data, hw_fence_client, array, (((&raw mut (hash_join_fence))) as *mut u64), ((0 as i32)) != 0);
}

// source line 1838
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _update_and_get_join_fence_signal_status(mut drv_data: *mut hw_fence_driver_data, mut join_fence: *mut msm_hw_fence, mut child_fence_error: u32) -> bool {
    let mut signal_join_fence: bool = false;
    let mut error: bool = ((0 as i32)) != 0;
    global_atomic_store(drv_data, (((&raw mut (*(join_fence)).lock)) as *mut u64), ((1 as i32)) != 0);
    { let __lp = ((&raw mut (*(join_fence)).error)) as *mut u32; let __old = *__lp; let __nv = (__old | (child_fence_error)); *__lp = __nv; __nv };
    if ((*(join_fence)).pending_child_cnt) != 0 {
        { let __lp = ((&raw mut (*(join_fence)).pending_child_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    } else {
        error = ((1 as i32)) != 0;
    }
    signal_join_fence = (!(((*(join_fence)).pending_child_cnt) != 0));
    global_atomic_store(drv_data, (((&raw mut (*(join_fence)).lock)) as *mut u64), ((0 as i32)) != 0);
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    if error {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] join fence ctx:%llu seq:%llu pending_child_cnt==0 before decrement\n\0".as_ptr()) as *const u8), ((b"_update_and_get_join_fence_signal_status\0".as_ptr()) as *const u8), (1858 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(join_fence)).ctx_id, (*(join_fence)).seq_id) };
    }
    return signal_join_fence;
}

// source line 1863
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_process_fence_array(mut drv_data: *mut hw_fence_driver_data, mut hw_fence_client: *mut msm_hw_fence_client, mut array: *mut dma_fence_array, mut hash_join_fence: *mut u64, mut client_data: u64) -> i32 {
    let mut join_fence: *mut msm_hw_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence);
    let mut hw_fence_child: *mut msm_hw_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence);
    let mut child_fence: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    let mut child_is_signaled: bool = false;
    let mut signal_join_fence: bool = false;
    let mut hash: u64 = 0 as u64;
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut data_id: u32 = 0 as u32;
    '__lbl_error_array: {
        signal_join_fence = ((0 as i32)) != 0;
        ret = (0 as i32);
        if (client_data) != 0 {
            data_id = hw_fence_get_client_data_id((*(hw_fence_client)).client_id_ext);
            if ((data_id) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Populating client_data:%llu with invalid client_id_ext:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_process_fence_array\0".as_ptr()) as *const u8), (1879 as i32), core::ptr::null_mut::<core::ffi::c_void>(), client_data, (*(hw_fence_client)).client_id_ext) };
                return ((22 as i32)).wrapping_neg();
            }
        }
        join_fence = _hw_fence_process_join_fence(drv_data, hw_fence_client, array, hash_join_fence, ((1 as i32)) != 0);
        if (!(!(join_fence).is_null())) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] cannot alloc hw fence for join fence array\n\0".as_ptr()) as *const u8), ((b"hw_fence_process_fence_array\0".as_ptr()) as *const u8), (1892 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
            return ((22 as i32)).wrapping_neg();
        }
        global_atomic_store(drv_data, (((&raw mut (*(join_fence)).lock)) as *mut u64), ((1 as i32)) != 0);
        { let __lp = ((&raw mut (*(join_fence)).wait_client_mask)) as *mut u64; let __old = *__lp; let __nv = (__old | ((((1 as u64)) << (((*(hw_fence_client)).client_id) as u32)))); *__lp = __nv; __nv };
        global_atomic_store(drv_data, (((&raw mut (*(join_fence)).lock)) as *mut u64), ((0 as i32)) != 0);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(array)).num_fences))) { break '__kf_loop_1; }
                child_fence = (*((*(array)).fences).wrapping_offset((i) as isize));
                if (!(!(child_fence).is_null())) {
                    { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] NULL child fence at index:%d for fence array\n\0".as_ptr()) as *const u8), ((b"hw_fence_process_fence_array\0".as_ptr()) as *const u8), (1906 as i32), core::ptr::null_mut::<core::ffi::c_void>(), i) };
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_error_array;
                }
                if !(to_dma_fence_array(child_fence)).is_null() {
                    { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] This is a nested fence, fail!\n\0".as_ptr()) as *const u8), ((b"hw_fence_process_fence_array\0".as_ptr()) as *const u8), (1913 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_error_array;
                }
                if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(child_fence)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((31 as i32)) as u64), (((((&raw mut (*(child_fence)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((31 as i32)) as u64), (((((&raw mut (*(child_fence)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                    { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] DMA Fence in FenceArray is not a HW Fence\n\0".as_ptr()) as *const u8), ((b"hw_fence_process_fence_array\0".as_ptr()) as *const u8), (1920 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_error_array;
                }
                hw_fence_child = hw_fence_find_with_dma_fence(drv_data, hw_fence_client, child_fence, (((&raw mut (hash))) as *mut u64), (((&raw mut (child_is_signaled))) as *mut bool), ((0 as i32)) != 0);
                if child_is_signaled {
                    signal_join_fence = _update_and_get_join_fence_signal_status(drv_data, join_fence, (((*(child_fence)).error) as u32));
                    continue '__kf_loop_1;
                } else {
                    if (!(!(hw_fence_child).is_null())) {
                        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Cannot find child fence context:%llu seqno:%llu hash:%llu\n\0".as_ptr()) as *const u8), ((b"hw_fence_process_fence_array\0".as_ptr()) as *const u8), (1934 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(child_fence)).context, (*(child_fence)).seqno, hash) };
                        ret = ((22 as i32)).wrapping_neg();
                        break '__lbl_error_array;
                    }
                }
                global_atomic_store(drv_data, (((&raw mut (*(hw_fence_child)).lock)) as *mut u64), ((1 as i32)) != 0);
                if ((((*(hw_fence_child)).flags) & ((1 as u64)))) != 0 {
                    signal_join_fence = _update_and_get_join_fence_signal_status(drv_data, join_fence, (*(hw_fence_child)).error);
                } else {
                    { let __lp = ((&raw mut (*(hw_fence_child)).parents_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    if (((((*(hw_fence_child)).parents_cnt) >= ((((3 as i32)) as u32)))) || ((((*(hw_fence_child)).parents_cnt) < ((((1 as i32)) as u32))))) {
                        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] DMA Fence in FenceArray exceeds parents:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_process_fence_array\0".as_ptr()) as *const u8), (1955 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(hw_fence_child)).parents_cnt) };
                        { let __lp = ((&raw mut (*(hw_fence_child)).parents_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                        hw_fence_put_and_unlock(drv_data, (*(hw_fence_client)).client_id, hw_fence_child, hash);
                        ret = ((22 as i32)).wrapping_neg();
                        break '__lbl_error_array;
                    }
                    (*((((&raw mut (*(hw_fence_child)).parent_list)) as *mut u64)).wrapping_offset(((((*(hw_fence_child)).parents_cnt).wrapping_sub((((1 as i32)) as u32)))) as isize)) = (*(hash_join_fence));
                }
                hw_fence_put_and_unlock(drv_data, (*(hw_fence_client)).client_id, hw_fence_child, hash);
            }
        }
        if (client_data) != 0 {
            (*((((&raw mut (*(join_fence)).client_data)) as *mut u64)).wrapping_offset((data_id) as isize)) = client_data;
        }
        if signal_join_fence {
            _fence_ctl_signal(drv_data, hw_fence_client, join_fence, (*(hash_join_fence)), (0 as u64), client_data, (*(join_fence)).error, ((1 as i32)) != 0);
            set_bit((((30 as i32)) as i64), (((((&raw mut ((*(array)).base).flags)) as *mut u64)) as *mut u64));
            _hw_fence_process_join_fence(drv_data, hw_fence_client, array, hash_join_fence, ((0 as i32)) != 0);
        } else {
            if (!(((*(array)).num_fences) != 0)) {
                { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid fence-array ctx:%llu seqno:%llu without fences\n\0".as_ptr()) as *const u8), ((b"hw_fence_process_fence_array\0".as_ptr()) as *const u8), (1998 as i32), core::ptr::null_mut::<core::ffi::c_void>(), ((*(array)).base).context, ((*(array)).base).seqno) };
                break '__lbl_error_array;
            }
        }
        return ret;
    } // label: error_array
    _cleanup_join_and_child_fences(drv_data, hw_fence_client, i, array, join_fence, (*(hash_join_fence)));
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 2020
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_register_wait_client(mut drv_data: *mut hw_fence_driver_data, mut fence: *mut dma_fence, mut hw_fence_client: *mut msm_hw_fence_client, mut context: u64, mut seqno: u64, mut hash: *mut u64, mut client_data: u64) -> i32 {
    let mut hw_fence: *mut msm_hw_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence);
    let mut data_id: u32 = 0 as u32;
    let mut is_signaled: bool = ((0 as i32)) != 0;
    let mut destroy_ret: i32 = 0 as i32;
    let mut ret: i32 = (0 as i32);
    if (client_data) != 0 {
        data_id = hw_fence_get_client_data_id((*(hw_fence_client)).client_id_ext);
        if ((data_id) >= ((((1 as i32)) as u32))) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Populating client_data:%llu with invalid client_id_ext:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_register_wait_client\0".as_ptr()) as *const u8), (2033 as i32), core::ptr::null_mut::<core::ffi::c_void>(), client_data, (*(hw_fence_client)).client_id) };
            return ((22 as i32)).wrapping_neg();
        }
    }
    if !(fence).is_null() {
        hw_fence = hw_fence_find_with_dma_fence(drv_data, hw_fence_client, fence, hash, (((&raw mut (is_signaled))) as *mut bool), ((1 as i32)) != 0);
    } else {
        hw_fence = msm_hw_fence_find(drv_data, hw_fence_client, context, context, seqno, hash);
    }
    if (!(!(hw_fence).is_null())) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Cannot find fence!\n\0".as_ptr()) as *const u8), ((b"hw_fence_register_wait_client\0".as_ptr()) as *const u8), (2046 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
        return ((22 as i32)).wrapping_neg();
    }
    global_atomic_store(drv_data, (((&raw mut (*(hw_fence)).lock)) as *mut u64), ((1 as i32)) != 0);
    if (((*(hw_fence)).fence_allocator) == ((*(hw_fence_client)).client_id)) {
        { let __lp = ((&raw mut (*(hw_fence)).refcount)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2147483648 as u64)) as u32))); *__lp = __nv; __nv };
    } else {
        is_signaled = ((((*(hw_fence)).flags) & ((1 as u64)))) != 0;
        { let __lp = ((&raw mut (*(hw_fence)).wait_client_mask)) as *mut u64; let __old = *__lp; let __nv = (__old | ((((1 as u64)) << (((*(hw_fence_client)).client_id) as u32)))); *__lp = __nv; __nv };
        (*(hw_fence)).fence_wait_time = hw_fence_get_qtime(drv_data);
        if (client_data) != 0 {
            (*((((&raw mut (*(hw_fence)).client_data)) as *mut u64)).wrapping_offset((data_id) as isize)) = client_data;
        }
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    global_atomic_store(drv_data, (((&raw mut (*(hw_fence)).lock)) as *mut u64), ((0 as i32)) != 0);
    if is_signaled {
        if ((fence) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence))) {
            set_bit((((30 as i32)) as i64), (((((&raw mut (*(fence)).flags)) as *mut u64)) as *mut u64));
        }
        ret = _fence_ctl_signal(drv_data, hw_fence_client, hw_fence, (*(hash)), (0 as u64), client_data, (*(hw_fence)).error, ((1 as i32)) != 0);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to signal client:%d for import signaled fence h:%llu\n\0".as_ptr()) as *const u8), ((b"hw_fence_register_wait_client\0".as_ptr()) as *const u8), (2080 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (if !(hw_fence_client).is_null() { (*(hw_fence_client)).client_id } else { (((255 as i32)) as u32) }), (*(hash))) };
            destroy_ret = hw_fence_destroy_with_hash(drv_data, hw_fence_client, (*(hash)));
            if (destroy_ret) != 0 {
                { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed destroy ref for failed import client:%d h:%llu\n\0".as_ptr()) as *const u8), ((b"hw_fence_register_wait_client\0".as_ptr()) as *const u8), (2084 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (if !(hw_fence_client).is_null() { (*(hw_fence_client)).client_id } else { (((255 as i32)) as u32) }), (*(hash))) };
            }
        }
    }
    return ret;
}

// source line 2091
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_process_fence(mut drv_data: *mut hw_fence_driver_data, mut hw_fence_client: *mut msm_hw_fence_client, mut fence: *mut dma_fence, mut hash: *mut u64, mut client_data: u64) -> i32 {
    let mut ret: i32 = (0 as i32);
    if ((((((((!(!(drv_data).is_null()))) as i32)) | ((((!(!(hw_fence_client).is_null()))) as i32)))) | ((((!(!(fence).is_null()))) as i32)))) != 0 {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Invalid Input!\n\0".as_ptr()) as *const u8), ((b"hw_fence_process_fence\0".as_ptr()) as *const u8), (2098 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(fence)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((31 as i32)) as u64), (((((&raw mut (*(fence)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((31 as i32)) as u64), (((((&raw mut (*(fence)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] DMA Fence in is not a HW Fence flags:0x%lx\n\0".as_ptr()) as *const u8), ((b"hw_fence_process_fence\0".as_ptr()) as *const u8), (2103 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(fence)).flags) };
        return ((22 as i32)).wrapping_neg();
    }
    ret = hw_fence_register_wait_client(drv_data, fence, hw_fence_client, (*(fence)).context, (*(fence)).seqno, hash, client_data);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Error registering for wait client:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_process_fence\0".as_ptr()) as *const u8), (2110 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(hw_fence_client)).client_id) };
    }
    return ret;
}

// source line 2115
unsafe extern "C" fn _signal_all_wait_clients(mut drv_data: *mut hw_fence_driver_data, mut hw_fence: *mut msm_hw_fence, mut wait_client_mask: u64, mut hash: u64, mut error: i32) {
    let mut wait_client_id: u32 = 0 as u32;
    let mut data_id: u32 = 0 as u32;
    let mut hw_fence_wait_client: *mut msm_hw_fence_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence_client);
    let mut client_data: u64 = (0 as u64);
    {
        wait_client_id = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = wait_client_id; let __nv = (__old).wrapping_add(1); wait_client_id = __nv; __old }; }
            if !(((wait_client_id) <= ((*(drv_data)).rxq_clients_num))) { break '__kf_loop_1; }
            if (((wait_client_mask) & ((((1 as u64)) << ((wait_client_id) as u32))))) != 0 {
                hw_fence_wait_client = (*((*(drv_data)).clients).wrapping_offset((wait_client_id) as isize));
                if (!(!(hw_fence_wait_client).is_null())) {
                    continue '__kf_loop_1;
                }
                data_id = hw_fence_get_client_data_id((*(hw_fence_wait_client)).client_id_ext);
                if ((data_id) < ((((1 as i32)) as u32))) {
                    client_data = (*((((&raw mut (*(hw_fence)).client_data)) as *mut u64)).wrapping_offset((data_id) as isize));
                }
                _fence_ctl_signal(drv_data, hw_fence_wait_client, hw_fence, hash, (0 as u64), client_data, ((error) as u32), ((0 as i32)) != 0);
            }
        }
    }
}

// source line 2146
unsafe extern "C" fn _signal_parent_fences(mut drv_data: *mut hw_fence_driver_data, mut hw_fence: *mut msm_hw_fence, mut parents_cnt: u32, mut hash: u64, mut error: i32) {
    let mut join_fence: *mut msm_hw_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence);
    let mut parent_hash: u64 = 0 as u64;
    let mut i: i32 = 0 as i32;
    if ((parents_cnt) > ((((3 as i32)) as u32))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] hw_fence hash:%llu has invalid parents_cnt:%u max:%u\n\0".as_ptr()) as *const u8), ((b"_signal_parent_fences\0".as_ptr()) as *const u8), (2155 as i32), core::ptr::null_mut::<core::ffi::c_void>(), hash, parents_cnt, (3 as i32)) };
        parents_cnt = (((3 as i32)) as u32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (parents_cnt))) { break '__kf_loop_1; }
            parent_hash = (*((((&raw mut (*(hw_fence)).parent_list)) as *mut u64)).wrapping_offset((i) as isize));
            join_fence = _get_hw_fence((*(drv_data)).hw_fence_table_entries, (*(drv_data)).hw_fences_tbl, parent_hash);
            if (!(!(join_fence).is_null())) {
                { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] bad parent hash:%llu of child hash:%llu\n\0".as_ptr()) as *const u8), ((b"_signal_parent_fences\0".as_ptr()) as *const u8), (2164 as i32), core::ptr::null_mut::<core::ffi::c_void>(), parent_hash, hash) };
                continue '__kf_loop_1;
            }
            if _update_and_get_join_fence_signal_status(drv_data, join_fence, ((error) as u32)) {
                _signal_all_wait_clients(drv_data, join_fence, (*(join_fence)).wait_client_mask, parent_hash, (((*(join_fence)).error) as i32));
                hw_fence_destroy_refcount(drv_data, parent_hash, (((2147483648 as u64)) as u32));
            }
        }
    }
}

// source line 2185
unsafe extern "C" fn _signal_fence_if_unsignaled(mut drv_data: *mut hw_fence_driver_data, mut hw_fence: *mut msm_hw_fence, mut hash: u64, mut error: i32, mut release_ref: bool) {
    let mut wait_client_mask: u64 = 0 as u64;
    let mut parents_cnt: u32 = 0 as u32;
    global_atomic_store(drv_data, (((&raw mut (*(hw_fence)).lock)) as *mut u64), ((1 as i32)) != 0);
    if ((((*(hw_fence)).flags) & ((1 as u64)))) != 0 {
        global_atomic_store(drv_data, (((&raw mut (*(hw_fence)).lock)) as *mut u64), ((0 as i32)) != 0);
        return;
    }
    { let __lp = ((&raw mut (*(hw_fence)).flags)) as *mut u64; let __old = *__lp; let __nv = (__old | ((1 as u64))); *__lp = __nv; __nv };
    (*(hw_fence)).error = ((error) as u32);
    wait_client_mask = (*(hw_fence)).wait_client_mask;
    parents_cnt = (*(hw_fence)).parents_cnt;
    (*(hw_fence)).parents_cnt = (0 as u32);
    global_atomic_store(drv_data, (((&raw mut (*(hw_fence)).lock)) as *mut u64), ((0 as i32)) != 0);
    _signal_parent_fences(drv_data, hw_fence, parents_cnt, hash, error);
    _signal_all_wait_clients(drv_data, hw_fence, wait_client_mask, hash, error);
    if release_ref {
        hw_fence_destroy_refcount(drv_data, hash, (((2147483648 as u64)) as u32));
    }
}

// source line 2214
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _create_signaled_hw_fence(mut drv_data: *mut hw_fence_driver_data, mut client_id: u32, mut fence: *mut dma_fence, mut hash: *mut u64) -> *mut msm_hw_fence {
    let mut hw_fence: *mut msm_hw_fence = _hw_fence_lookup_and_create_range(drv_data, client_id, ((fence) as u64), (*(fence)).context, (*(fence)).seqno, (0 as u32), hash, (0 as u32), (*(drv_data)).hw_fences_tbl_cnt, (2 as u64));
    if !(hw_fence).is_null() {
        _signal_fence_if_unsignaled(drv_data, hw_fence, (*(hash)), (*(fence)).error, ((1 as i32)) != 0);
        {
            if (((msm_hw_fence_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x013[hwfence_dbgh:%s:%d]created hw-fence to back signaled fence client:%u ctx:%llu seq:%llu\n\0".as_ptr()) as *const u8), ((b"_create_signaled_hw_fence\0".as_ptr()) as *const u8), (2226 as i32), client_id, (*(fence)).context, (*(fence)).seqno) };
                }
            }
        }
    } else {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Fail to create signaled hfence client:%u ctx:%llu seq:%llu\n\0".as_ptr()) as *const u8), ((b"_create_signaled_hw_fence\0".as_ptr()) as *const u8), (2229 as i32), core::ptr::null_mut::<core::ffi::c_void>(), client_id, (*(fence)).context, (*(fence)).seqno) };
    }
    return hw_fence;
}

// source line 2236
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_find_with_dma_fence(mut drv_data: *mut hw_fence_driver_data, mut hw_fence_client: *mut msm_hw_fence_client, mut fence: *mut dma_fence, mut hash: *mut u64, mut is_signaled: *mut bool, mut create: bool) -> *mut msm_hw_fence {
    let mut step: u32 = 0 as u32;
    let mut end_step: u32 = 0 as u32;
    let mut client_id: u32 = (if !(hw_fence_client).is_null() { (*(hw_fence_client)).client_id } else { (((255 as i32)) as u32) });
    let mut hw_fence: *mut msm_hw_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence);
    if (((!(create))) && ((((dma_fence_is_signaled(fence)) as i32)) != 0)) {
        (*(is_signaled)) = ((1 as i32)) != 0;
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence);
    }
    {
        step = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = step; let __nv = __old.wrapping_add((((10 as i32)) as u32)); step = __nv; __nv }; }
            if !(((step) < ((*(drv_data)).hw_fences_tbl_cnt))) { break '__kf_loop_1; }
            end_step = (if ((((step).wrapping_add((((10 as i32)) as u32)))) > ((*(drv_data)).hw_fences_tbl_cnt)) { (*(drv_data)).hw_fences_tbl_cnt } else { ((step).wrapping_add((((10 as i32)) as u32))) });
            hw_fence = _hw_fence_lookup_and_process_range(drv_data, ((fence) as u64), (*(fence)).context, (*(fence)).seqno, hash, step, end_step, Some(_fence_found));
            if !(hw_fence).is_null() {
                (*(is_signaled)) = ((0 as i32)) != 0;
                return hw_fence;
            }
            if dma_fence_is_signaled(fence) {
                (*(is_signaled)) = ((1 as i32)) != 0;
                return (if (((create) as i32)) != 0 { _create_signaled_hw_fence(drv_data, client_id, fence, hash) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence) });
            }
        }
    }
    { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Can't find backing hwfence for dma-fence client:%u ctx:%llu seq:%llu f:0x%lx\n\0".as_ptr()) as *const u8), ((b"hw_fence_find_with_dma_fence\0".as_ptr()) as *const u8), (2273 as i32), core::ptr::null_mut::<core::ffi::c_void>(), client_id, (*(fence)).context, (*(fence)).seqno, (*(fence)).flags) };
    (*(is_signaled)) = ((0 as i32)) != 0;
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence);
}

// source line 2278
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_utils_reset_queues(mut drv_data: *mut hw_fence_driver_data, mut hw_fence_client: *mut msm_hw_fence_client) {
    let mut queue: *mut msm_hw_fence_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence_queue);
    let mut rd_idx: u32 = 0 as u32;
    let mut wr_idx: u32 = 0 as u32;
    let mut lock_idx: u32 = 0 as u32;
    let mut rd_idx_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut wr_idx_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut tx_wm_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    queue = (((((((&raw mut (*(hw_fence_client)).queues)) as *mut msm_hw_fence_queue)).wrapping_offset(((0 as i32)) as isize))) as *mut msm_hw_fence_queue);
    hw_fence_get_queue_idx_ptrs(drv_data, (*(queue)).va_header, (((&raw mut (rd_idx_ptr))) as *mut *mut u32), (((&raw mut (wr_idx_ptr))) as *mut *mut u32), (((&raw mut (tx_wm_ptr))) as *mut *mut u32));
    {
        {
        }
        core::arch::asm!("dsb sy", options(nostack));
    }
    wr_idx = readl_relaxed(((wr_idx_ptr) as *const core::ffi::c_void));
    if (*(queue)).skip_wr_idx {
        (*(tx_wm_ptr)) = wr_idx;
    }
    writel_relaxed(wr_idx, ((rd_idx_ptr) as *mut core::ffi::c_void));
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    {
        if (((msm_hw_fence_debug_level) & ((((16 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgq:%s:%d]update tx queue %s to match write_index:%u\n\0".as_ptr()) as *const u8), ((b"hw_fence_utils_reset_queues\0".as_ptr()) as *const u8), (2297 as i32), (if ((((*(queue)).skip_wr_idx) as i32)) != 0 { ((b"read_index=tx_wm\0".as_ptr()) as *mut u8) } else { ((b"read_index\0".as_ptr()) as *mut u8) }), wr_idx) };
            }
        }
    }
    if (*(hw_fence_client)).update_rxq {
        lock_idx = (((((*(hw_fence_client)).client_id).wrapping_sub((((1 as i32)) as u32)))).wrapping_mul((((8 as i32)) as u32)));
        if ((lock_idx) >= ((*(drv_data)).client_lock_tbl_cnt)) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] can't reset rxq, lock for client:%d lock_idx:%d exceed max:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_utils_reset_queues\0".as_ptr()) as *const u8), (2306 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(hw_fence_client)).client_id, lock_idx, (*(drv_data)).client_lock_tbl_cnt) };
            return;
        }
        {
            if (((msm_hw_fence_debug_level) & ((((16 as i32)) as u32)))) != 0 {
                if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x013[hwfence_dbgq:%s:%d]Locking client id:%d: idx:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_utils_reset_queues\0".as_ptr()) as *const u8), (2309 as i32), (*(hw_fence_client)).client_id, lock_idx) };
                }
            }
        }
        global_atomic_store(drv_data, (((((*(drv_data)).client_lock_tbl).wrapping_offset((lock_idx) as isize))) as *mut u64), ((1 as i32)) != 0);
        queue = (((((((&raw mut (*(hw_fence_client)).queues)) as *mut msm_hw_fence_queue)).wrapping_offset(((1 as i32)) as isize))) as *mut msm_hw_fence_queue);
        hw_fence_get_queue_idx_ptrs(drv_data, (*(queue)).va_header, (((&raw mut (rd_idx_ptr))) as *mut *mut u32), (((&raw mut (wr_idx_ptr))) as *mut *mut u32), (((&raw mut (tx_wm_ptr))) as *mut *mut u32));
        {
            {
            }
            core::arch::asm!("dsb sy", options(nostack));
        }
        rd_idx = readl_relaxed(((rd_idx_ptr) as *const core::ffi::c_void));
        writel_relaxed(rd_idx, ((wr_idx_ptr) as *mut core::ffi::c_void));
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
        global_atomic_store(drv_data, (((((*(drv_data)).client_lock_tbl).wrapping_offset((lock_idx) as isize))) as *mut u64), ((0 as i32)) != 0);
        {
            if (((msm_hw_fence_debug_level) & ((((16 as i32)) as u32)))) != 0 {
                if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x013[hwfence_dbgq:%s:%d]update rx queue write_index to match read_index:%u\n\0".as_ptr()) as *const u8), ((b"hw_fence_utils_reset_queues\0".as_ptr()) as *const u8), (2325 as i32), rd_idx) };
                }
            }
        }
    }
}

// source line 2329
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_utils_cleanup_fence(mut drv_data: *mut hw_fence_driver_data, mut hw_fence_client: *mut msm_hw_fence_client, mut hw_fence: *mut msm_hw_fence, mut hash: u64, mut reset_flags: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut error: i32 = 0 as i32;
    '__lbl_skip_destroy: {
        ret = (0 as i32);
        error = (((if (((((reset_flags) as u64)) & ((1 as u64)))) != 0 { (0 as u64) } else { (1 as u64) })) as i32);
        global_atomic_store(drv_data, (((&raw mut (*(hw_fence)).lock)) as *mut u64), ((1 as i32)) != 0);
        if ((((*(hw_fence)).wait_client_mask) & ((((1 as u64)) << (((*(hw_fence_client)).client_id) as u32))))) != 0 {
            {
                if (((msm_hw_fence_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                    if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x013[hwfence_dbgh:%s:%d]clearing client:%d wait bit for fence: ctx:%llu seqno:%llu\n\0".as_ptr()) as *const u8), ((b"hw_fence_utils_cleanup_fence\0".as_ptr()) as *const u8), (2340 as i32), (*(hw_fence_client)).client_id, (*(hw_fence)).ctx_id, (*(hw_fence)).seq_id) };
                    }
                }
            }
            { let __lp = ((&raw mut (*(hw_fence)).wait_client_mask)) as *mut u64; let __old = *__lp; let __nv = (__old & ((!((((1 as u64)) << (((*(hw_fence_client)).client_id) as u32)))))); *__lp = __nv; __nv };
            if (!((((((reset_flags) as u64)) & ((2 as u64)))) != 0)) {
                hw_fence_put_and_unlock(drv_data, (*(hw_fence_client)).client_id, hw_fence, hash);
                return (0 as i32);
            }
        }
        global_atomic_store(drv_data, (((&raw mut (*(hw_fence)).lock)) as *mut u64), ((0 as i32)) != 0);
        if (((*(hw_fence)).fence_allocator) == ((*(hw_fence_client)).client_id)) {
            _signal_fence_if_unsignaled(drv_data, hw_fence, hash, error, ((1 as i32)) != 0);
            if (((((reset_flags) as u64)) & ((2 as u64)))) != 0 {
                break '__lbl_skip_destroy;
            }
            ret = hw_fence_destroy_with_hash(drv_data, hw_fence_client, hash);
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Error destroying HW fence: hash:%llu\n\0".as_ptr()) as *const u8), ((b"hw_fence_utils_cleanup_fence\0".as_ptr()) as *const u8), (2362 as i32), core::ptr::null_mut::<core::ffi::c_void>(), hash) };
            }
        }
    } // label: skip_destroy
    return ret;
    0 as i32
}

// source line 2370
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_get_client_data_id(mut client_id: u32) -> u32 {
    let mut data_id: u32 = 0 as u32;
    match ((client_id) as i128) {
        1 => '__kf_sw_1: {
            data_id = (0 as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            data_id = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
    }
    return data_id;
}

// source line 2386
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_signal_fence(mut drv_data: *mut hw_fence_driver_data, mut fence: *mut dma_fence, mut hash: u64, mut error: u32, mut release_ref: bool) -> i32 {
    let mut hw_fence: *mut msm_hw_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence);
    if (!(!(drv_data).is_null())) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] bad drv_data\n\0".as_ptr()) as *const u8), ((b"hw_fence_signal_fence\0".as_ptr()) as *const u8), (2392 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
        return ((22 as i32)).wrapping_neg();
    }
    hw_fence = _get_hw_fence((*(drv_data)).hw_fence_table_entries, (*(drv_data)).hw_fences_tbl, hash);
    if (!(!(hw_fence).is_null())) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] bad hw fence hash:%llu\n\0".as_ptr()) as *const u8), ((b"hw_fence_signal_fence\0".as_ptr()) as *const u8), (2398 as i32), core::ptr::null_mut::<core::ffi::c_void>(), hash) };
        return ((22 as i32)).wrapping_neg();
    }
    if ((!(fence).is_null()) && ((((((*(hw_fence)).ctx_id) != ((*(fence)).context))) || ((((*(hw_fence)).seq_id) != ((*(fence)).seqno)))))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid hfence hash:%llu ctx:%llu seq:%llu expected ctx:%llu seq:%llu\n\0".as_ptr()) as *const u8), ((b"hw_fence_signal_fence\0".as_ptr()) as *const u8), (2404 as i32), core::ptr::null_mut::<core::ffi::c_void>(), hash, (*(hw_fence)).ctx_id, (*(hw_fence)).seq_id, (*(fence)).context, (*(fence)).seqno) };
        return ((22 as i32)).wrapping_neg();
    }
    _signal_fence_if_unsignaled(drv_data, hw_fence, hash, ((error) as i32), release_ref);
    return (0 as i32);
}

// source line 2414
unsafe extern "C" fn msm_hw_fence_signal_callback(mut fence: *mut dma_fence, mut cb: *mut dma_fence_cb) {
    let mut signal_cb: *mut hw_fence_signal_cb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hw_fence_signal_cb);
    let mut ret: i32 = (0 as i32);
    if (((!(!(fence).is_null()))) || ((!(!(cb).is_null())))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Invalid params fence:0x%pK cb:0x%pK\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_signal_callback\0".as_ptr()) as *const u8), (2420 as i32), core::ptr::null_mut::<core::ffi::c_void>(), fence, cb) };
        return;
    }
    {
        if (((msm_hw_fence_debug_level) & ((((64 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgirq:%s:%d]dma-fence signal callback ctx:%llu seqno:%llu flags:%lx err:%d\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_signal_callback\0".as_ptr()) as *const u8), (2425 as i32), (*(fence)).context, (*(fence)).seqno, (*(fence)).flags, (*(fence)).error) };
            }
        }
    }
    signal_cb = ((cb) as *mut hw_fence_signal_cb);
    ret = hw_fence_signal_fence((*(signal_cb)).drv_data, fence, (*(signal_cb)).hash, (((*(fence)).error) as u32), ((0 as i32)) != 0);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to signal fence ctx:%llu seq:%llu hash:%llu err:%u\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_signal_callback\0".as_ptr()) as *const u8), (2432 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(fence)).context, (*(fence)).seqno, (*(signal_cb)).hash, (*(fence)).error) };
    } else {
        hw_fence_destroy_refcount((*(signal_cb)).drv_data, (*(signal_cb)).hash, (((1073741824 as u64)) as u32));
    }
    kfree(((signal_cb) as *const core::ffi::c_void));
}

// source line 2441
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_add_callback(mut drv_data: *mut hw_fence_driver_data, mut fence: *mut dma_fence, mut hash: u64) -> i32 {
    let mut signal_cb: *mut hw_fence_signal_cb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hw_fence_signal_cb);
    let mut hw_fence: *mut msm_hw_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence);
    let mut ret: i32 = 0 as i32;
    hw_fence = _get_hw_fence((*(drv_data)).hw_fence_table_entries, (*(drv_data)).hw_fences_tbl, hash);
    if (!(!(hw_fence).is_null())) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Failed to find hw-fence for hash:%llu\n\0".as_ptr()) as *const u8), ((b"hw_fence_add_callback\0".as_ptr()) as *const u8), (2449 as i32), core::ptr::null_mut::<core::ffi::c_void>(), hash) };
        return ((22 as i32)).wrapping_neg();
    }
    signal_cb = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((40u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((40u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut hw_fence_signal_cb);
    if (!(!(signal_cb).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(signal_cb)).drv_data = drv_data;
    (*(signal_cb)).hash = hash;
    global_atomic_store(drv_data, (((&raw mut (*(hw_fence)).lock)) as *mut u64), ((1 as i32)) != 0);
    { let __lp = ((&raw mut (*(hw_fence)).refcount)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1073741824 as u64)) as u32))); *__lp = __nv; __nv };
    global_atomic_store(drv_data, (((&raw mut (*(hw_fence)).lock)) as *mut u64), ((0 as i32)) != 0);
    ret = dma_fence_add_callback(fence, (((&raw mut (*(signal_cb)).fence_cb)) as *mut dma_fence_cb), Some(msm_hw_fence_signal_callback));
    if (ret) != 0 {
        if dma_fence_is_signaled(fence) {
            {
                if (((msm_hw_fence_debug_level) & ((((64 as i32)) as u32)))) != 0 {
                    if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x013[hwfence_dbgirq:%s:%d]dma_fence is signaled ctx:%llu seq:%llu flags:%lx err:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_add_callback\0".as_ptr()) as *const u8), (2468 as i32), (*(fence)).context, (*(fence)).seqno, (*(fence)).flags, (*(fence)).error) };
                    }
                }
            }
            msm_hw_fence_signal_callback(fence, (((&raw mut (*(signal_cb)).fence_cb)) as *mut dma_fence_cb));
            ret = (0 as i32);
        } else {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to add signal_cb ctx:%llu seq:%llu f:%lx err:%d ret:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_add_callback\0".as_ptr()) as *const u8), (2473 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(fence)).context, (*(fence)).seqno, (*(fence)).flags, (*(fence)).error, ret) };
            hw_fence_destroy_refcount((*(signal_cb)).drv_data, (*(signal_cb)).hash, (((1073741824 as u64)) as u32));
            kfree(((signal_cb) as *const core::ffi::c_void));
        }
    }
    return ret;
}

// source line 2484
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_get_flags_error(mut drv_data: *mut hw_fence_driver_data, mut hash: u64, mut flags: *mut u64, mut error: *mut u32) -> i32 {
    let mut hw_fence: *mut msm_hw_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence);
    if (!(!(drv_data).is_null())) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid drv_data\n\0".as_ptr()) as *const u8), ((b"hw_fence_get_flags_error\0".as_ptr()) as *const u8), (2490 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
        return ((22 as i32)).wrapping_neg();
    }
    hw_fence = _get_hw_fence((*(drv_data)).hw_fence_table_entries, (*(drv_data)).hw_fences_tbl, hash);
    if (!(!(hw_fence).is_null())) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Failed to get hw-fence for hash:%llu\n\0".as_ptr()) as *const u8), ((b"hw_fence_get_flags_error\0".as_ptr()) as *const u8), (2496 as i32), core::ptr::null_mut::<core::ffi::c_void>(), hash) };
        return ((22 as i32)).wrapping_neg();
    }
    (*(flags)) = (*(hw_fence)).flags;
    (*(error)) = (*(hw_fence)).error;
    return (0 as i32);
}

// source line 2505
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_update_hsynx(mut drv_data: *mut hw_fence_driver_data, mut hash: u64, mut h_synx: u32, mut wait_for: bool) -> i32 {
    let mut hw_fence: *mut msm_hw_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence);
    let mut ret: i32 = 0 as i32;
    '__lbl_error: {
        ret = (0 as i32);
        hw_fence = _get_hw_fence((*(drv_data)).hw_fence_table_entries, (*(drv_data)).hw_fences_tbl, hash);
        if (!(!(hw_fence).is_null())) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Failed to get hw-fence for hash:%llu\n\0".as_ptr()) as *const u8), ((b"hw_fence_update_hsynx\0".as_ptr()) as *const u8), (2513 as i32), core::ptr::null_mut::<core::ffi::c_void>(), hash) };
            return ((22 as i32)).wrapping_neg();
        }
        global_atomic_store(drv_data, (((&raw mut (*(hw_fence)).lock)) as *mut u64), ((1 as i32)) != 0);
        if ((((*(hw_fence)).h_synx) != 0) && ((((*(hw_fence)).h_synx) != (h_synx)))) {
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        (*(hw_fence)).h_synx = h_synx;
        if wait_for {
            (*(hw_fence)).fence_wait_time = hw_fence_get_qtime(drv_data);
        }
    } // label: error
    global_atomic_store(drv_data, (((&raw mut (*(hw_fence)).lock)) as *mut u64), ((0 as i32)) != 0);
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] setting h_synx:%u for hw-fence hash:%llu with existing h_synx:%u\n\0".as_ptr()) as *const u8), ((b"hw_fence_update_hsynx\0".as_ptr()) as *const u8), (2532 as i32), core::ptr::null_mut::<core::ffi::c_void>(), h_synx, hash, (*(hw_fence)).h_synx) };
    }
    return ret;
    0 as i32
}

// source line 2537
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_check_hw_fence_driver(mut drv_data: *mut hw_fence_driver_data) -> i32 {
    if (((((IS_ERR_OR_NULL(((drv_data) as *const core::ffi::c_void))) as i32)) != 0) || ((!((*(drv_data)).resources_ready)))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] hw fence driver not ready\n\0".as_ptr()) as *const u8), ((b"hw_fence_check_hw_fence_driver\0".as_ptr()) as *const u8), (2540 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 2547
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_check_valid_client(mut drv_data: *mut hw_fence_driver_data, mut client_handle: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = hw_fence_check_hw_fence_driver(drv_data);
    if (ret) != 0 {
        return ret;
    }
    if IS_ERR_OR_NULL(((client_handle) as *const core::ffi::c_void)) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Invalid client\n\0".as_ptr()) as *const u8), ((b"hw_fence_check_valid_client\0".as_ptr()) as *const u8), (2556 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 2563
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_check_valid_fctl(mut drv_data: *mut hw_fence_driver_data, mut client_handle: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = hw_fence_check_valid_client(drv_data, client_handle);
    if (ret) != 0 {
        return ret;
    }
    if (!((*(drv_data)).fctl_ready)) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] fctl in invalid state, cannot perform operation\n\0".as_ptr()) as *const u8), ((b"hw_fence_check_valid_fctl\0".as_ptr()) as *const u8), (2572 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
        return ((11 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 2580
unsafe extern "C" fn unlock_in_flight_fence(mut drv_data: *mut hw_fence_driver_data, mut hw_fence: *mut msm_hw_fence, mut hash: u64, mut in_flight_lock: u64) {
    let mut wait_client_mask: u64 = 0 as u64;
    let mut wait_client_id: u32 = 0 as u32;
    let mut lock_idx: u32 = 0 as u32;
    {
        if (((msm_hw_fence_debug_level) & ((((256 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgssr:%s:%d]unlock in-flight fence locked as 0x%llx\n\0".as_ptr()) as *const u8), ((b"unlock_in_flight_fence\0".as_ptr()) as *const u8), (2586 as i32), (*(hw_fence)).lock) };
            }
        }
    }
    hw_fence_debug_dump_fence((((256 as i32)) as u32), hw_fence, hash, (0 as u32));
    wait_client_mask = (*(hw_fence)).wait_client_mask;
    global_atomic_store(drv_data, (((&raw mut (*(hw_fence)).lock)) as *mut u64), ((0 as i32)) != 0);
    {
        wait_client_id = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = wait_client_id; let __nv = (__old).wrapping_add(1); wait_client_id = __nv; __old }; }
            if !(((wait_client_id) <= ((*(drv_data)).rxq_clients_num))) { break '__kf_loop_1; }
            if (((wait_client_mask) & ((((1 as u64)) << ((wait_client_id) as u32))))) != 0 {
                lock_idx = ((((wait_client_id).wrapping_sub((((1 as i32)) as u32)))).wrapping_mul((((8 as i32)) as u32)));
                if (((*((*(drv_data)).client_lock_tbl).wrapping_offset((lock_idx) as isize))) == (in_flight_lock)) {
                    global_atomic_store(drv_data, (((((*(drv_data)).client_lock_tbl).wrapping_offset((lock_idx) as isize))) as *mut u64), ((0 as i32)) != 0);
                    {
                        if (((msm_hw_fence_debug_level) & ((((256 as i32)) as u32)))) != 0 {
                            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                                { {
}
_printk(((b"\x013[hwfence_dbgssr:%s:%d]unlock client rxq id:%d locked as 0x%llx\n\0".as_ptr()) as *const u8), ((b"unlock_in_flight_fence\0".as_ptr()) as *const u8), (2598 as i32), wait_client_id, in_flight_lock) };
                            }
                        }
                    }
                }
            }
        }
    }
}

// source line 2604
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_ssr_cleanup_table(mut drv_data: *mut hw_fence_driver_data, mut hw_fences_tbl: *mut msm_hw_fence, mut table_total_entries: u32, mut in_flight_lock: u64) -> i32 {
    let mut hw_fence: *mut msm_hw_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence);
    let mut i: i32 = 0 as i32;
    if (((((((!(!(drv_data).is_null()))) || ((!(!(hw_fences_tbl).is_null()))))) || ((!((in_flight_lock) != 0))))) || (((in_flight_lock) == ((1 as u64))))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid params drv_data:0x%pK table:0x%pK in_flight_lock:0x%llx\0".as_ptr()) as *const u8), ((b"hw_fence_ssr_cleanup_table\0".as_ptr()) as *const u8), (2612 as i32), core::ptr::null_mut::<core::ffi::c_void>(), drv_data, hw_fences_tbl, in_flight_lock) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (table_total_entries))) { break '__kf_loop_1; }
            hw_fence = _get_hw_fence(table_total_entries, hw_fences_tbl, ((i) as u64));
            if (((*(hw_fence)).lock) == (in_flight_lock)) {
                unlock_in_flight_fence(drv_data, hw_fence, ((i) as u64), in_flight_lock);
            }
            _signal_fence_if_unsignaled(drv_data, hw_fence, ((i) as u64), (((1 as u64)) as i32), ((0 as i32)) != 0);
        }
    }
    return (0 as i32);
}

