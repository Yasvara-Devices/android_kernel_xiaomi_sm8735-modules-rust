// ===========================================================================
// LAYER 1: Module Core Logic — venus_hfi_queue
// Source: qcom/opensource/video-driver/driver/vidc/src/venus_hfi_queue.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 14
unsafe extern "C" fn __set_queue_hdr_defaults(mut q_hdr: *mut hfi_queue_header) {
    (*(q_hdr)).qhdr_status = (((1 as i32)) as u32);
    (*(q_hdr)).qhdr_type = (((16842752 as i32)) as u32);
    (*(q_hdr)).qhdr_q_size = (((204800 as i32)) as u32);
    (*(q_hdr)).qhdr_pkt_size = (0 as u32);
    (*(q_hdr)).qhdr_rx_wm = (((1 as i32)) as u32);
    (*(q_hdr)).qhdr_tx_wm = (((1 as i32)) as u32);
    (*(q_hdr)).qhdr_rx_req = (((1 as i32)) as u32);
    (*(q_hdr)).qhdr_tx_req = (0 as u32);
    (*(q_hdr)).qhdr_rx_irq_status = (0 as u32);
    (*(q_hdr)).qhdr_tx_irq_status = (0 as u32);
    (*(q_hdr)).qhdr_read_idx = (0 as u32);
    (*(q_hdr)).qhdr_write_idx = (0 as u32);
}

// source line 30
unsafe extern "C" fn __dump_packet(mut packet: *mut u8, mut function: *const u8, mut qinfo: *mut core::ffi::c_void) {
    let mut c: u32 = (0 as u32);
    let mut session_id: u32 = 0 as u32;
    let mut packet_size: u32 = (*(((packet) as *mut u32)));
    let mut row_size: i32 = (32 as i32);
    let mut q: *mut msm_vidc_iface_q_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_iface_q_info);
    let mut q_hdr: *mut hfi_queue_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_queue_header);
    let mut row: [u8; 96] = core::mem::zeroed::<[u8; 96]>();
    session_id = (*((((packet) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
    q = ((qinfo) as *mut msm_vidc_iface_q_info);
    q_hdr = (((*(q)).q_hdr) as *mut hfi_queue_header);
    {
        if (((msm_vidc_debug) & ((((16 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %08x: %s: %pK: read_idx = %u, write_idx = %u\n\0".as_ptr()) as *const u8), ((b"pkt \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), session_id, function, qinfo, (*(q_hdr)).qhdr_read_idx, (*(q_hdr)).qhdr_write_idx) };
        }
    }
    {
        c = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = c; let __nv = (__old).wrapping_add(1); c = __nv; __nv }; }
            if !(((((c).wrapping_mul(((row_size) as u32)))) < (packet_size))) { break '__kf_loop_1; }
            let mut bytes_to_read: i32 = (((if ((((((c).wrapping_add((((1 as i32)) as u32)))).wrapping_mul(((row_size) as u32)))) > (packet_size)) { { let __a: u32 = packet_size; let __b: u32 = ((row_size) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b } } else { ((row_size) as u32) })) as i32);
            hex_dump_to_buffer((((packet).wrapping_offset((((c).wrapping_mul(((row_size) as u32)))) as isize)) as *const core::ffi::c_void), ((bytes_to_read) as u64), row_size, (4 as i32), (((&raw mut (row))) as *mut u8), (96u64), ((0 as i32)) != 0);
            {
                if (((msm_vidc_debug) & ((((16 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %08x: %s\n\0".as_ptr()) as *const u8), ((b"pkt \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), session_id, (((&raw mut (row))) as *mut u8)) };
                }
            }
        }
    }
}

// source line 58
unsafe extern "C" fn __write_queue(mut qinfo: *mut msm_vidc_iface_q_info, mut packet: *mut u8, mut rx_req_is_set: *mut bool) -> i32 {
    let mut queue: *mut hfi_queue_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_queue_header);
    let mut packet_size_in_words: u32 = 0 as u32;
    let mut new_write_idx: u32 = 0 as u32;
    let mut empty_space: u32 = 0 as u32;
    let mut read_idx: u32 = 0 as u32;
    let mut write_idx: u32 = 0 as u32;
    let mut write_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    if (((!(!(qinfo).is_null()))) || ((!(!(packet).is_null())))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params %pK %pK\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__write_queue\0".as_ptr()) as *const u8), qinfo, packet) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    } else {
        if (!(!(((*(qinfo)).q_array).align_virtual_addr).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Queues have already been freed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
    }
    queue = (((*(qinfo)).q_hdr) as *mut hfi_queue_header);
    if (!(!(queue).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: queue not present\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
            }
        }
        return ((2 as i32)).wrapping_neg();
    }
    if (((msm_vidc_debug) & ((((16 as i32)) as u32)))) != 0 {
        __dump_packet(packet, ((b"__write_queue\0".as_ptr()) as *const u8), ((qinfo) as *mut core::ffi::c_void));
    }
    packet_size_in_words = (((*(((packet) as *mut u32)))) >> (((2 as i32)) as u32));
    if (((!((packet_size_in_words) != 0))) || (((packet_size_in_words) > (((((*(qinfo)).q_array).mem_size) >> (((2 as i32)) as u32)))))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Invalid packet size\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
            }
        }
        return ((61 as i32)).wrapping_neg();
    }
    read_idx = (*(queue)).qhdr_read_idx;
    write_idx = (*(queue)).qhdr_write_idx;
    empty_space = (if ((write_idx) >= (read_idx)) { ((((((*(qinfo)).q_array).mem_size) >> (((2 as i32)) as u32))).wrapping_sub(((write_idx).wrapping_sub(read_idx)))) } else { ((read_idx).wrapping_sub(write_idx)) });
    if ((empty_space) <= (packet_size_in_words)) {
        (*(queue)).qhdr_tx_req = (((1 as i32)) as u32);
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Insufficient size (%d) to write (%d)\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), empty_space, packet_size_in_words) };
            }
        }
        return ((39 as i32)).wrapping_neg();
    }
    (*(queue)).qhdr_tx_req = (0 as u32);
    new_write_idx = ((write_idx).wrapping_add(packet_size_in_words));
    write_ptr = (((((*(qinfo)).q_array).align_virtual_addr).wrapping_offset((((write_idx) << (((2 as i32)) as u32))) as isize)) as *mut u32);
    if ((((write_ptr) < (((((*(qinfo)).q_array).align_virtual_addr) as *mut u32)))) || (((write_ptr) > ((((((*(qinfo)).q_array).align_virtual_addr).wrapping_offset((((*(qinfo)).q_array).mem_size) as isize)) as *mut u32))))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Invalid write index\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
            }
        }
        return ((61 as i32)).wrapping_neg();
    }
    if ((new_write_idx) < (((((*(qinfo)).q_array).mem_size) >> (((2 as i32)) as u32)))) {
        memcpy(((write_ptr) as *mut core::ffi::c_void), ((packet) as *const core::ffi::c_void), ((((packet_size_in_words) << (((2 as i32)) as u32))) as u64));
    } else {
        { let __old = new_write_idx; let __nv = __old.wrapping_sub(((((*(qinfo)).q_array).mem_size) >> (((2 as i32)) as u32))); new_write_idx = __nv; __nv };
        memcpy(((write_ptr) as *mut core::ffi::c_void), ((packet) as *const core::ffi::c_void), ((((((packet_size_in_words).wrapping_sub(new_write_idx))) << (((2 as i32)) as u32))) as u64));
        memcpy(((((*(qinfo)).q_array).align_virtual_addr) as *mut core::ffi::c_void), (((packet).wrapping_offset((((((packet_size_in_words).wrapping_sub(new_write_idx))) << (((2 as i32)) as u32))) as isize)) as *const core::ffi::c_void), ((((new_write_idx) << (((2 as i32)) as u32))) as u64));
    }
    {
        {
        }
        core::arch::asm!("dsb sy", options(nostack));
    }
    (*(queue)).qhdr_write_idx = new_write_idx;
    if !(rx_req_is_set).is_null() {
        (*(rx_req_is_set)) = ((1 as i32)) != 0;
    }
    {
        {
        }
        core::arch::asm!("dsb sy", options(nostack));
    }
    return (0 as i32);
}

// source line 147
unsafe extern "C" fn __read_queue(mut qinfo: *mut msm_vidc_iface_q_info, mut packet: *mut u8, mut pb_tx_req_is_set: *mut u32) -> i32 {
    let mut queue: *mut hfi_queue_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_queue_header);
    let mut packet_size_in_words: u32 = 0 as u32;
    let mut new_read_idx: u32 = 0 as u32;
    let mut read_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut receive_request: u32 = (0 as u32);
    let mut read_idx: u32 = 0 as u32;
    let mut write_idx: u32 = 0 as u32;
    let mut rc: i32 = (0 as i32);
    if (((((!(!(qinfo).is_null()))) || ((!(!(packet).is_null()))))) || ((!(!(pb_tx_req_is_set).is_null())))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params %pK %pK %pK\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__read_queue\0".as_ptr()) as *const u8), qinfo, packet, pb_tx_req_is_set) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    } else {
        if (!(!(((*(qinfo)).q_array).align_virtual_addr).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Queues have already been freed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
    }
    {
        {
        }
        core::arch::asm!("dsb sy", options(nostack));
    }
    queue = (((*(qinfo)).q_hdr) as *mut hfi_queue_header);
    if (!(!(queue).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Queue memory is not allocated\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    if ((((*(queue)).qhdr_type) & ((((1 as i32)) as u32)))) != 0 {
        receive_request = (((1 as i32)) as u32);
    }
    read_idx = (*(queue)).qhdr_read_idx;
    write_idx = (*(queue)).qhdr_write_idx;
    if ((read_idx) == (write_idx)) {
        (*(queue)).qhdr_rx_req = receive_request;
        {
            {
            }
            core::arch::asm!("dsb sy", options(nostack));
        }
        (*(pb_tx_req_is_set)) = (0 as u32);
        {
            if (((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s queue is empty, rx_req = %u, tx_req = %u, read_idx = %u\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), (if (receive_request) != 0 { ((b"message\0".as_ptr()) as *mut u8) } else { ((b"debug\0".as_ptr()) as *mut u8) }), (*(queue)).qhdr_rx_req, (*(queue)).qhdr_tx_req, (*(queue)).qhdr_read_idx) };
            }
        }
        return ((61 as i32)).wrapping_neg();
    }
    read_ptr = (((((*(qinfo)).q_array).align_virtual_addr).wrapping_offset((((read_idx) << (((2 as i32)) as u32))) as isize)) as *mut u32);
    if ((((read_ptr) < (((((*(qinfo)).q_array).align_virtual_addr) as *mut u32)))) || (((read_ptr) > (((((((*(qinfo)).q_array).align_virtual_addr).wrapping_offset((((*(qinfo)).q_array).mem_size) as isize)).wrapping_offset((((4u64)) as isize).wrapping_neg())) as *mut u32))))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Invalid read index\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
            }
        }
        return ((61 as i32)).wrapping_neg();
    }
    packet_size_in_words = (((*(read_ptr))) >> (((2 as i32)) as u32));
    if (!((packet_size_in_words) != 0)) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Zero packet size\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
            }
        }
        return ((61 as i32)).wrapping_neg();
    }
    new_read_idx = ((read_idx).wrapping_add(packet_size_in_words));
    if ((((((packet_size_in_words) << (((2 as i32)) as u32))) <= ((((4096 as i32)) as u32)))) && (((read_idx) <= (((((*(qinfo)).q_array).mem_size) >> (((2 as i32)) as u32)))))) {
        if ((new_read_idx) < (((((*(qinfo)).q_array).mem_size) >> (((2 as i32)) as u32)))) {
            memcpy(((packet) as *mut core::ffi::c_void), ((read_ptr) as *const core::ffi::c_void), ((((packet_size_in_words) << (((2 as i32)) as u32))) as u64));
        } else {
            { let __old = new_read_idx; let __nv = __old.wrapping_sub(((((*(qinfo)).q_array).mem_size) >> (((2 as i32)) as u32))); new_read_idx = __nv; __nv };
            memcpy(((packet) as *mut core::ffi::c_void), ((read_ptr) as *const core::ffi::c_void), ((((((packet_size_in_words).wrapping_sub(new_read_idx))) << (((2 as i32)) as u32))) as u64));
            memcpy((((packet).wrapping_offset((((((packet_size_in_words).wrapping_sub(new_read_idx))) << (((2 as i32)) as u32))) as isize)) as *mut core::ffi::c_void), ((((*(qinfo)).q_array).align_virtual_addr) as *const core::ffi::c_void), ((((new_read_idx) << (((2 as i32)) as u32))) as u64));
        }
    } else {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: BAD packet received, read_idx: %#x, pkt_size: %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), read_idx, ((packet_size_in_words) << (((2 as i32)) as u32))) };
            }
        }
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Dropping this packet\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
            }
        }
        new_read_idx = write_idx;
        rc = ((61 as i32)).wrapping_neg();
    }
    (*(queue)).qhdr_rx_req = receive_request;
    (*(queue)).qhdr_read_idx = new_read_idx;
    {
        {
        }
        core::arch::asm!("dsb sy", options(nostack));
    }
    (*(pb_tx_req_is_set)) = (((if (((*(queue)).qhdr_tx_req) == ((((1 as i32)) as u32))) { (1 as i32) } else { (0 as i32) })) as u32);
    if (((((msm_vidc_debug) & ((((16 as i32)) as u32)))) != 0) && ((!(((((*(queue)).qhdr_type) & ((((2 as i32)) as u32)))) != 0)))) {
        __dump_packet(packet, ((b"__read_queue\0".as_ptr()) as *const u8), ((qinfo) as *mut core::ffi::c_void));
    }
    return rc;
}

// source line 266
unsafe extern "C" fn __iface_cmdq_write_relaxed(mut core: *mut msm_vidc_core, mut pkt: *mut core::ffi::c_void, mut requires_interrupt: *mut bool) -> i32 {
    let mut q_info: *mut msm_vidc_iface_q_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_iface_q_info);
    let mut rc: i32 = 0 as i32;
    '__lbl_err_q_null: {
        rc = ((7 as i32)).wrapping_neg();
        rc = __strict_check(core, ((b"__iface_cmdq_write_relaxed\0".as_ptr()) as *const u8));
        if (rc) != 0 {
            return rc;
        }
        if (!(core_in_valid_state(core))) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: fw not in init state\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__iface_cmdq_write_relaxed\0".as_ptr()) as *const u8)) };
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_err_q_null;
        }
        q_info = (((((((&raw mut (*(core)).iface_queues)) as *mut msm_vidc_iface_q_info)).wrapping_offset(((0 as i32)) as isize))) as *mut msm_vidc_iface_q_info);
        if (!(!(q_info).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: cannot write to shared Q's\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
                }
            }
            break '__lbl_err_q_null;
        }
        if (!(!(((*(q_info)).q_array).align_virtual_addr).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: cannot write to shared CMD Q's\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
                }
            }
            rc = ((61 as i32)).wrapping_neg();
            break '__lbl_err_q_null;
        }
        if (!((__write_queue(q_info, ((pkt) as *mut u8), requires_interrupt)) != 0)) {
            rc = (0 as i32);
        } else {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: queue full\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
            }
        }
    } // label: err_q_null
    return rc;
    0 as i32
}

// source line 307
#[unsafe(no_mangle)]
pub unsafe extern "C" fn venus_hfi_queue_cmd_write(mut core: *mut msm_vidc_core, mut pkt: *mut core::ffi::c_void) -> i32 {
    let mut needs_interrupt: bool = ((0 as i32)) != 0;
    let mut rc: i32 = __iface_cmdq_write_relaxed(core, pkt, (((&raw mut (needs_interrupt))) as *mut bool));
    if (((!((rc) != 0))) && ((((needs_interrupt) as i32)) != 0)) {
        (if ((((!(core).is_null()) && (!((*(core)).venus_ops).is_null()))) && (((*((*(core)).venus_ops)).raise_interrupt).is_some())) { (((*((*(core)).venus_ops)).raise_interrupt).unwrap_unchecked())(core) } else { (0 as i32) });
    }
    return rc;
}

// source line 318
#[unsafe(no_mangle)]
pub unsafe extern "C" fn venus_hfi_queue_cmd_write_intr(mut core: *mut msm_vidc_core, mut pkt: *mut core::ffi::c_void, mut allow_intr: bool) -> i32 {
    let mut needs_interrupt: bool = ((0 as i32)) != 0;
    let mut rc: i32 = __iface_cmdq_write_relaxed(core, pkt, (((&raw mut (needs_interrupt))) as *mut bool));
    if (((((!((rc) != 0))) && ((((allow_intr) as i32)) != 0))) && ((((needs_interrupt) as i32)) != 0)) {
        (if ((((!(core).is_null()) && (!((*(core)).venus_ops).is_null()))) && (((*((*(core)).venus_ops)).raise_interrupt).is_some())) { (((*((*(core)).venus_ops)).raise_interrupt).unwrap_unchecked())(core) } else { (0 as i32) });
    }
    return rc;
}

// source line 330
#[unsafe(no_mangle)]
pub unsafe extern "C" fn venus_hfi_queue_msg_read(mut core: *mut msm_vidc_core, mut pkt: *mut core::ffi::c_void) -> i32 {
    let mut tx_req_is_set: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut q_info: *mut msm_vidc_iface_q_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_iface_q_info);
    '__lbl_read_error_null: {
        tx_req_is_set = (0 as u32);
        rc = (0 as i32);
        if (!(!(pkt).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"venus_hfi_queue_msg_read\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        if (!(core_in_valid_state(core))) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: fw not in init state\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"venus_hfi_queue_msg_read\0".as_ptr()) as *const u8)) };
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_read_error_null;
        }
        q_info = (((((((&raw mut (*(core)).iface_queues)) as *mut msm_vidc_iface_q_info)).wrapping_offset(((1 as i32)) as isize))) as *mut msm_vidc_iface_q_info);
        if (!(!(((*(q_info)).q_array).align_virtual_addr).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: cannot read from shared MSG Q's\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
                }
            }
            rc = ((61 as i32)).wrapping_neg();
            break '__lbl_read_error_null;
        }
        if (!((__read_queue(q_info, ((pkt) as *mut u8), (((&raw mut (tx_req_is_set))) as *mut u32))) != 0)) {
            if (tx_req_is_set) != 0 {
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: queue is full\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"venus_hfi_queue_msg_read\0".as_ptr()) as *const u8)) };
                    }
                }
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_read_error_null;
            }
            rc = (0 as i32);
        } else {
            rc = ((61 as i32)).wrapping_neg();
        }
    } // label: read_error_null
    return rc;
    0 as i32
}

// source line 370
#[unsafe(no_mangle)]
pub unsafe extern "C" fn venus_hfi_queue_dbg_read(mut core: *mut msm_vidc_core, mut pkt: *mut core::ffi::c_void) -> i32 {
    let mut tx_req_is_set: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut q_info: *mut msm_vidc_iface_q_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_iface_q_info);
    '__lbl_dbg_error_null: {
        tx_req_is_set = (0 as u32);
        rc = (0 as i32);
        if (!(!(pkt).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"venus_hfi_queue_dbg_read\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        q_info = (((((((&raw mut (*(core)).iface_queues)) as *mut msm_vidc_iface_q_info)).wrapping_offset(((2 as i32)) as isize))) as *mut msm_vidc_iface_q_info);
        if (!(!(((*(q_info)).q_array).align_virtual_addr).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: cannot read from shared DBG Q's\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
                }
            }
            rc = ((61 as i32)).wrapping_neg();
            break '__lbl_dbg_error_null;
        }
        if (!((__read_queue(q_info, ((pkt) as *mut u8), (((&raw mut (tx_req_is_set))) as *mut u32))) != 0)) {
            if (tx_req_is_set) != 0 {
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: queue is full\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"venus_hfi_queue_dbg_read\0".as_ptr()) as *const u8)) };
                    }
                }
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_dbg_error_null;
            }
            rc = (0 as i32);
        } else {
            rc = ((61 as i32)).wrapping_neg();
        }
    } // label: dbg_error_null
    return rc;
    0 as i32
}

// source line 404
#[unsafe(no_mangle)]
pub unsafe extern "C" fn venus_hfi_queue_deinit(mut core: *mut msm_vidc_core) {
    let mut i: i32 = 0 as i32;
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: deinitializing interface queue\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"venus_hfi_queue_deinit\0".as_ptr()) as *const u8)) };
        }
    }
    if (!(!(((*(core)).iface_q_table).align_virtual_addr).is_null())) {
        {
            if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: queues already deallocated\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"venus_hfi_queue_deinit\0".as_ptr()) as *const u8)) };
            }
        }
        return;
    }
    (if ((((!(core).is_null()) && (!((*(core)).mem_ops).is_null()))) && (((*((*(core)).mem_ops)).memory_unmap_free).is_some())) { (((*((*(core)).mem_ops)).memory_unmap_free).unwrap_unchecked())(core, (((&raw mut ((*(core)).iface_q_table).mem)) as *mut msm_vidc_mem)) } else { (0 as i32) });
    (if ((((!(core).is_null()) && (!((*(core)).mem_ops).is_null()))) && (((*((*(core)).mem_ops)).memory_unmap_free).is_some())) { (((*((*(core)).mem_ops)).memory_unmap_free).unwrap_unchecked())(core, (((&raw mut ((*(core)).sfr).mem)) as *mut msm_vidc_mem)) } else { (0 as i32) });
    (if ((((!(core).is_null()) && (!((*(core)).mem_ops).is_null()))) && (((*((*(core)).mem_ops)).iommu_unmap).is_some())) { (((*((*(core)).mem_ops)).iommu_unmap).unwrap_unchecked())(core, (((&raw mut ((*(core)).aon_reg).mem)) as *mut msm_vidc_mem)) } else { (0 as i32) });
    (if ((((!(core).is_null()) && (!((*(core)).mem_ops).is_null()))) && (((*((*(core)).mem_ops)).iommu_unmap).is_some())) { (((*((*(core)).mem_ops)).iommu_unmap).unwrap_unchecked())(core, (((&raw mut ((*(core)).fence_reg).mem)) as *mut msm_vidc_mem)) } else { (0 as i32) });
    (if ((((!(core).is_null()) && (!((*(core)).mem_ops).is_null()))) && (((*((*(core)).mem_ops)).iommu_unmap).is_some())) { (((*((*(core)).mem_ops)).iommu_unmap).unwrap_unchecked())(core, (((&raw mut ((*(core)).qtimer_reg).mem)) as *mut msm_vidc_mem)) } else { (0 as i32) });
    (if ((((!(core).is_null()) && (!((*(core)).mem_ops).is_null()))) && (((*((*(core)).mem_ops)).memory_unmap_free).is_some())) { (((*((*(core)).mem_ops)).memory_unmap_free).unwrap_unchecked())(core, (((&raw mut ((*(core)).mmap_buf).mem)) as *mut msm_vidc_mem)) } else { (0 as i32) });
    if (((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((43 as i32)) as isize))).value) != 0 {
        (if ((((!(core).is_null()) && (!((*(core)).mem_ops).is_null()))) && (((*((*(core)).mem_ops)).mem_dma_unmap_page).is_some())) { (((*((*(core)).mem_ops)).mem_dma_unmap_page).unwrap_unchecked())(core, (((&raw mut ((*(core)).synx_fence_data).queue)) as *mut msm_vidc_mem)) } else { (0 as i32) });
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
            ((*((((&raw mut (*(core)).iface_queues)) as *mut msm_vidc_iface_q_info)).wrapping_offset((i) as isize))).q_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            (((*((((&raw mut (*(core)).iface_queues)) as *mut msm_vidc_iface_q_info)).wrapping_offset((i) as isize))).q_array).align_virtual_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            (((*((((&raw mut (*(core)).iface_queues)) as *mut msm_vidc_iface_q_info)).wrapping_offset((i) as isize))).q_array).align_device_addr = (0 as u32);
        }
    }
    ((*(core)).iface_q_table).align_virtual_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    ((*(core)).iface_q_table).align_device_addr = (0 as u32);
    ((*(core)).sfr).align_virtual_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    ((*(core)).sfr).align_device_addr = (0 as u32);
    ((*(core)).aon_reg).align_virtual_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    ((*(core)).aon_reg).align_device_addr = (0 as u32);
    ((*(core)).fence_reg).align_virtual_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    ((*(core)).fence_reg).align_device_addr = (0 as u32);
    ((*(core)).qtimer_reg).align_virtual_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    ((*(core)).qtimer_reg).align_device_addr = (0 as u32);
    ((*(core)).mmap_buf).align_virtual_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    ((*(core)).mmap_buf).align_device_addr = (0 as u32);
}

// source line 451
#[unsafe(no_mangle)]
pub unsafe extern "C" fn venus_hfi_reset_queue_header(mut core: *mut msm_vidc_core) -> i32 {
    let mut iface_q: *mut msm_vidc_iface_q_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_iface_q_info);
    let mut q_hdr: *mut hfi_queue_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_queue_header);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
            iface_q = (((((((&raw mut (*(core)).iface_queues)) as *mut msm_vidc_iface_q_info)).wrapping_offset((i) as isize))) as *mut msm_vidc_iface_q_info);
            __set_queue_hdr_defaults((((*(iface_q)).q_hdr) as *mut hfi_queue_header));
        }
    }
    iface_q = (((((((&raw mut (*(core)).iface_queues)) as *mut msm_vidc_iface_q_info)).wrapping_offset(((0 as i32)) as isize))) as *mut msm_vidc_iface_q_info);
    q_hdr = (((*(iface_q)).q_hdr) as *mut hfi_queue_header);
    (*(q_hdr)).qhdr_start_addr = ((*(iface_q)).q_array).align_device_addr;
    { let __lp = ((&raw mut (*(q_hdr)).qhdr_type)) as *mut u32; let __old = *__lp; let __nv = (__old | ((0 as u32))); *__lp = __nv; __nv };
    iface_q = (((((((&raw mut (*(core)).iface_queues)) as *mut msm_vidc_iface_q_info)).wrapping_offset(((1 as i32)) as isize))) as *mut msm_vidc_iface_q_info);
    q_hdr = (((*(iface_q)).q_hdr) as *mut hfi_queue_header);
    (*(q_hdr)).qhdr_start_addr = ((*(iface_q)).q_array).align_device_addr;
    { let __lp = ((&raw mut (*(q_hdr)).qhdr_type)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
    iface_q = (((((((&raw mut (*(core)).iface_queues)) as *mut msm_vidc_iface_q_info)).wrapping_offset(((2 as i32)) as isize))) as *mut msm_vidc_iface_q_info);
    q_hdr = (((*(iface_q)).q_hdr) as *mut hfi_queue_header);
    (*(q_hdr)).qhdr_start_addr = ((*(iface_q)).q_array).align_device_addr;
    { let __lp = ((&raw mut (*(q_hdr)).qhdr_type)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
    (*(q_hdr)).qhdr_rx_req = (0 as u32);
    return rc;
}

// source line 485
unsafe extern "C" fn venus_hfi_iommu_map_registers(mut core: *mut msm_vidc_core, mut reg_region: u32, mut buf_region: u32, mut core_mem: *mut msm_vidc_mem_addr) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut dev_reg: *mut device_region_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_region_info);
    let mut mem: msm_vidc_mem = core::mem::zeroed::<msm_vidc_mem>();
    '__lbl_fail_alloc_queue: {
        '__lbl_skip_mmap_buffer: {
            rc = (0 as i32);
            if (!(!(core_mem).is_null())) {
                {
                    if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"venus_hfi_iommu_map_registers\0".as_ptr()) as *const u8)) };
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            memset((((((&raw mut (mem))) as *mut msm_vidc_mem)) as *mut core::ffi::c_void), (0 as i32), (120u64));
            dev_reg = venus_hfi_get_device_region_info(core, reg_region);
            if (!(!(dev_reg).is_null())) {
                {
                    if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: %u device region not available\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"venus_hfi_iommu_map_registers\0".as_ptr()) as *const u8), reg_region) };
                    }
                }
                break '__lbl_skip_mmap_buffer;
            }
            (mem).region = buf_region;
            (mem).phys_addr = (*(dev_reg)).phy_addr;
            (mem).size = (*(dev_reg)).size;
            (mem).device_addr = (((*(dev_reg)).dev_addr) as u64);
            rc = (if ((((!(core).is_null()) && (!((*(core)).mem_ops).is_null()))) && (((*((*(core)).mem_ops)).iommu_map).is_some())) { (((*((*(core)).mem_ops)).iommu_map).unwrap_unchecked())(core, (((&raw mut (mem))) as *mut msm_vidc_mem)) } else { (0 as i32) });
            if (rc) != 0 {
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: %u map failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"venus_hfi_iommu_map_registers\0".as_ptr()) as *const u8), reg_region) };
                    }
                }
                break '__lbl_fail_alloc_queue;
            }
            (*(core_mem)).align_device_addr = (((mem).device_addr) as u32);
            (*(core_mem)).mem = mem;
        } // label: skip_mmap_buffer
        return (0 as i32);
    } // label: fail_alloc_queue
    return ((12 as i32)).wrapping_neg();
    0 as i32
}

// source line 525
#[unsafe(no_mangle)]
pub unsafe extern "C" fn venus_hfi_queue_init(mut core: *mut msm_vidc_core) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut q_tbl_hdr: *mut hfi_queue_table_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_queue_table_header);
    let mut q_hdr: *mut hfi_queue_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_queue_header);
    let mut iface_q: *mut msm_vidc_iface_q_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_iface_q_info);
    let mut mem: msm_vidc_mem = core::mem::zeroed::<msm_vidc_mem>();
    let mut offset: i32 = 0 as i32;
    let mut payload: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut i: u32 = 0 as u32;
    '__lbl_fail_alloc_queue: {
        rc = (0 as i32);
        offset = (0 as i32);
        {
            if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: initializing interface queue\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"venus_hfi_queue_init\0".as_ptr()) as *const u8)) };
            }
        }
        if !(((*(core)).iface_q_table).align_virtual_addr).is_null() {
            {
                if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: queues already allocated\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"venus_hfi_queue_init\0".as_ptr()) as *const u8)) };
                }
            }
            venus_hfi_reset_queue_header(core);
            return (0 as i32);
        }
        memset((((((&raw mut (mem))) as *mut msm_vidc_mem)) as *mut core::ffi::c_void), (0 as i32), (120u64));
        (mem).r#type = (((6 as i32)) as u32);
        (mem).region = (((1 as i32)) as u32);
        (mem).size = (((3133440 as u64)) as u32);
        msm_vidc_mem::__bf_set_secure((((&raw mut (mem))) as *mut msm_vidc_mem), (0 as u8));
        msm_vidc_mem::__bf_set_map_kernel((((&raw mut (mem))) as *mut msm_vidc_mem), (((1 as i32)) as u8));
        rc = (if ((((!(core).is_null()) && (!((*(core)).mem_ops).is_null()))) && (((*((*(core)).mem_ops)).memory_alloc_map).is_some())) { (((*((*(core)).mem_ops)).memory_alloc_map).unwrap_unchecked())(core, (((&raw mut (mem))) as *mut msm_vidc_mem)) } else { (0 as i32) });
        if (rc) != 0 {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: alloc and map failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"venus_hfi_queue_init\0".as_ptr()) as *const u8)) };
                }
            }
            break '__lbl_fail_alloc_queue;
        }
        ((*(core)).iface_q_table).align_virtual_addr = (((mem).kvaddr) as *mut u8);
        ((*(core)).iface_q_table).align_device_addr = (((mem).device_addr) as u32);
        ((*(core)).iface_q_table).mem = mem;
        ((*(core)).iface_q_table).mem_size = (((456 as u64)) as u32);
        { let __old = offset; let __nv = __old.wrapping_add(((((*(core)).iface_q_table).mem_size) as i32)); offset = __nv; __nv };
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((3 as i32)) as u32)))) { break '__kf_loop_1; }
                iface_q = (((((((&raw mut (*(core)).iface_queues)) as *mut msm_vidc_iface_q_info)).wrapping_offset((i) as isize))) as *mut msm_vidc_iface_q_info);
                ((*(iface_q)).q_array).align_device_addr = (((((mem).device_addr).wrapping_add(((offset) as u64)))) as u32);
                ((*(iface_q)).q_array).align_virtual_addr = ((((((((mem).kvaddr) as *mut u8)).wrapping_offset((offset) as isize)) as *mut core::ffi::c_void)) as *mut u8);
                ((*(iface_q)).q_array).mem_size = (((819200 as i32)) as u32);
                { let __old = offset; let __nv = __old.wrapping_add(((((*(iface_q)).q_array).mem_size) as i32)); offset = __nv; __nv };
                (*(iface_q)).q_hdr = ((((((*(core)).iface_q_table).align_virtual_addr).wrapping_offset(((288u64)) as isize)).wrapping_offset((((((i) as u64)).wrapping_mul((56u64)))) as isize)) as *mut core::ffi::c_void);
                __set_queue_hdr_defaults((((*(iface_q)).q_hdr) as *mut hfi_queue_header));
            }
        }
        q_tbl_hdr = ((((*(core)).iface_q_table).align_virtual_addr) as *mut hfi_queue_table_header);
        (*(q_tbl_hdr)).qtbl_version = (0 as u32);
        (*(q_tbl_hdr)).device_addr = ((core) as *mut core::ffi::c_void);
        sized_strscpy((((&raw mut (*(q_tbl_hdr)).name)) as *mut u8), ((b"msm_v4l2_vidc\0".as_ptr()) as *const u8), (256 as u64));
        (*(q_tbl_hdr)).qtbl_size = (((456 as u64)) as u32);
        (*(q_tbl_hdr)).qtbl_qhdr0_offset = (((288u64)) as u32);
        (*(q_tbl_hdr)).qtbl_qhdr_size = (((56u64)) as u32);
        (*(q_tbl_hdr)).qtbl_num_q = (((3 as i32)) as u32);
        (*(q_tbl_hdr)).qtbl_num_active_q = (((3 as i32)) as u32);
        iface_q = (((((((&raw mut (*(core)).iface_queues)) as *mut msm_vidc_iface_q_info)).wrapping_offset(((0 as i32)) as isize))) as *mut msm_vidc_iface_q_info);
        q_hdr = (((*(iface_q)).q_hdr) as *mut hfi_queue_header);
        (*(q_hdr)).qhdr_start_addr = ((*(iface_q)).q_array).align_device_addr;
        { let __lp = ((&raw mut (*(q_hdr)).qhdr_type)) as *mut u32; let __old = *__lp; let __nv = (__old | ((0 as u32))); *__lp = __nv; __nv };
        iface_q = (((((((&raw mut (*(core)).iface_queues)) as *mut msm_vidc_iface_q_info)).wrapping_offset(((1 as i32)) as isize))) as *mut msm_vidc_iface_q_info);
        q_hdr = (((*(iface_q)).q_hdr) as *mut hfi_queue_header);
        (*(q_hdr)).qhdr_start_addr = ((*(iface_q)).q_array).align_device_addr;
        { let __lp = ((&raw mut (*(q_hdr)).qhdr_type)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
        iface_q = (((((((&raw mut (*(core)).iface_queues)) as *mut msm_vidc_iface_q_info)).wrapping_offset(((2 as i32)) as isize))) as *mut msm_vidc_iface_q_info);
        q_hdr = (((*(iface_q)).q_hdr) as *mut hfi_queue_header);
        (*(q_hdr)).qhdr_start_addr = ((*(iface_q)).q_array).align_device_addr;
        { let __lp = ((&raw mut (*(q_hdr)).qhdr_type)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
        (*(q_hdr)).qhdr_rx_req = (0 as u32);
        memset((((((&raw mut (mem))) as *mut msm_vidc_mem)) as *mut core::ffi::c_void), (0 as i32), (120u64));
        (mem).r#type = (((6 as i32)) as u32);
        (mem).region = (((1 as i32)) as u32);
        (mem).size = (((4096 as i32)) as u32);
        msm_vidc_mem::__bf_set_secure((((&raw mut (mem))) as *mut msm_vidc_mem), (0 as u8));
        msm_vidc_mem::__bf_set_map_kernel((((&raw mut (mem))) as *mut msm_vidc_mem), (((1 as i32)) as u8));
        rc = (if ((((!(core).is_null()) && (!((*(core)).mem_ops).is_null()))) && (((*((*(core)).mem_ops)).memory_alloc_map).is_some())) { (((*((*(core)).mem_ops)).memory_alloc_map).unwrap_unchecked())(core, (((&raw mut (mem))) as *mut msm_vidc_mem)) } else { (0 as i32) });
        if (rc) != 0 {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: sfr alloc and map failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"venus_hfi_queue_init\0".as_ptr()) as *const u8)) };
                }
            }
            break '__lbl_fail_alloc_queue;
        }
        ((*(core)).sfr).align_virtual_addr = (((mem).kvaddr) as *mut u8);
        ((*(core)).sfr).align_device_addr = (((mem).device_addr) as u32);
        ((*(core)).sfr).mem = mem;
        ((*(core)).sfr).mem_size = (((4096 as i32)) as u32);
        (*(((((*(core)).sfr).align_virtual_addr) as *mut u32))) = ((*(core)).sfr).mem_size;
        if (((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((43 as i32)) as isize))).value) != 0 {
            rc = (if ((((!(core).is_null()) && (!((*(core)).mem_ops).is_null()))) && (((*((*(core)).mem_ops)).mem_dma_map_page).is_some())) { (((*((*(core)).mem_ops)).mem_dma_map_page).unwrap_unchecked())(core, (((&raw mut ((*(core)).synx_fence_data).queue)) as *mut msm_vidc_mem)) } else { (0 as i32) });
            if (rc) != 0 {
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: synx fence queue buffer map failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"venus_hfi_queue_init\0".as_ptr()) as *const u8)) };
                    }
                }
                break '__lbl_fail_alloc_queue;
            }
        }
        rc = venus_hfi_iommu_map_registers(core, (((1 as i32)) as u32), (((1 as i32)) as u32), (((&raw mut (*(core)).aon_reg)) as *mut msm_vidc_mem_addr));
        if (rc) != 0 {
            return rc;
        }
        rc = venus_hfi_iommu_map_registers(core, (((2 as i32)) as u32), (((1 as i32)) as u32), (((&raw mut (*(core)).fence_reg)) as *mut msm_vidc_mem_addr));
        if (rc) != 0 {
            return rc;
        }
        rc = venus_hfi_iommu_map_registers(core, (((3 as i32)) as u32), (((1 as i32)) as u32), (((&raw mut (*(core)).qtimer_reg)) as *mut msm_vidc_mem_addr));
        if (rc) != 0 {
            return rc;
        }
        memset((((((&raw mut (mem))) as *mut msm_vidc_mem)) as *mut core::ffi::c_void), (0 as i32), (120u64));
        (mem).r#type = (((6 as i32)) as u32);
        (mem).region = (((1 as i32)) as u32);
        (mem).size = (((4096 as i32)) as u32);
        msm_vidc_mem::__bf_set_secure((((&raw mut (mem))) as *mut msm_vidc_mem), (0 as u8));
        msm_vidc_mem::__bf_set_map_kernel((((&raw mut (mem))) as *mut msm_vidc_mem), (((1 as i32)) as u8));
        rc = (if ((((!(core).is_null()) && (!((*(core)).mem_ops).is_null()))) && (((*((*(core)).mem_ops)).memory_alloc_map).is_some())) { (((*((*(core)).mem_ops)).memory_alloc_map).unwrap_unchecked())(core, (((&raw mut (mem))) as *mut msm_vidc_mem)) } else { (0 as i32) });
        if (rc) != 0 {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: mmap buffer alloc and map failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"venus_hfi_queue_init\0".as_ptr()) as *const u8)) };
                }
            }
            break '__lbl_fail_alloc_queue;
        }
        ((*(core)).mmap_buf).align_virtual_addr = (((mem).kvaddr) as *mut u8);
        ((*(core)).mmap_buf).align_device_addr = (((mem).device_addr) as u32);
        ((*(core)).mmap_buf).mem_size = (((4096 as i32)) as u32);
        ((*(core)).mmap_buf).mem = mem;
        memset(((((*(core)).mmap_buf).align_virtual_addr) as *mut core::ffi::c_void), (0 as i32), (((4096 as i32)) as u64));
        payload = ((((*(core)).mmap_buf).align_virtual_addr) as *mut u32);
        (*(payload).wrapping_offset(((0 as i32)) as isize)) = (((1 as i32)) as u32);
        if ((((*(core)).aon_reg).mem).device_addr) != 0 {
            (*(payload).wrapping_offset(((11 as i32)) as isize)) = (((((*(core)).aon_reg).mem).device_addr) as u32);
            (*(payload).wrapping_offset(((12 as i32)) as isize)) = (((*(core)).aon_reg).mem).size;
        }
        if ((((*(core)).fence_reg).mem).device_addr) != 0 {
            (*(payload).wrapping_offset(((19 as i32)) as isize)) = (((((*(core)).fence_reg).mem).device_addr) as u32);
            (*(payload).wrapping_offset(((20 as i32)) as isize)) = (((*(core)).fence_reg).mem).size;
        }
        if ((((*(core)).qtimer_reg).mem).device_addr) != 0 {
            (*(payload).wrapping_offset(((21 as i32)) as isize)) = (((((*(core)).qtimer_reg).mem).device_addr) as u32);
            (*(payload).wrapping_offset(((22 as i32)) as isize)) = (((*(core)).qtimer_reg).mem).size;
        }
        return (0 as i32);
    } // label: fail_alloc_queue
    return ((12 as i32)).wrapping_neg();
    0 as i32
}

