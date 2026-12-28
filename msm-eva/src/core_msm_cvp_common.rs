// ===========================================================================
// LAYER 1: Module Core Logic — msm_cvp_common
// Source: qcom/opensource/eva-kernel/msm/eva/msm_cvp_common.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_eva_t3_trace_tracing_mark_write"]
    fn trace_tracing_mark_write(pid: i32, name: *const u8, trace_begin: bool);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    #[unsafe(no_mangle)]
    pub static mut cvp_error_count: atomic_t = unsafe { core::mem::zeroed() };
    #[unsafe(no_mangle)]
    pub static mut trigger_smmu_fault: bool = false;
    pub static mut state_names: [[u8; 32]; 10] = unsafe { { let mut __init: [[u8; 32]; 10] = core::mem::zeroed();
__init[0][0] = 73u8;
__init[0][1] = 110u8;
__init[0][2] = 118u8;
__init[0][3] = 108u8;
__init[0][4] = 105u8;
__init[0][5] = 100u8;
__init[0][6] = 32u8;
__init[0][7] = 101u8;
__init[0][8] = 110u8;
__init[0][9] = 116u8;
__init[0][10] = 114u8;
__init[0][11] = 121u8;
__init[1][0] = 67u8;
__init[1][1] = 79u8;
__init[1][2] = 82u8;
__init[1][3] = 69u8;
__init[1][4] = 95u8;
__init[1][5] = 85u8;
__init[1][6] = 78u8;
__init[1][7] = 73u8;
__init[1][8] = 78u8;
__init[1][9] = 73u8;
__init[1][10] = 84u8;
__init[1][11] = 95u8;
__init[1][12] = 68u8;
__init[1][13] = 79u8;
__init[1][14] = 78u8;
__init[1][15] = 69u8;
__init[2][0] = 67u8;
__init[2][1] = 79u8;
__init[2][2] = 82u8;
__init[2][3] = 69u8;
__init[2][4] = 95u8;
__init[2][5] = 73u8;
__init[2][6] = 78u8;
__init[2][7] = 73u8;
__init[2][8] = 84u8;
__init[3][0] = 67u8;
__init[3][1] = 79u8;
__init[3][2] = 82u8;
__init[3][3] = 69u8;
__init[3][4] = 95u8;
__init[3][5] = 73u8;
__init[3][6] = 78u8;
__init[3][7] = 73u8;
__init[3][8] = 84u8;
__init[3][9] = 95u8;
__init[3][10] = 68u8;
__init[3][11] = 79u8;
__init[3][12] = 78u8;
__init[3][13] = 69u8;
__init[4][0] = 79u8;
__init[4][1] = 80u8;
__init[4][2] = 69u8;
__init[4][3] = 78u8;
__init[5][0] = 79u8;
__init[5][1] = 80u8;
__init[5][2] = 69u8;
__init[5][3] = 78u8;
__init[5][4] = 95u8;
__init[5][5] = 68u8;
__init[5][6] = 79u8;
__init[5][7] = 78u8;
__init[5][8] = 69u8;
__init[6][0] = 67u8;
__init[6][1] = 76u8;
__init[6][2] = 79u8;
__init[6][3] = 83u8;
__init[6][4] = 69u8;
__init[7][0] = 67u8;
__init[7][1] = 76u8;
__init[7][2] = 79u8;
__init[7][3] = 83u8;
__init[7][4] = 69u8;
__init[7][5] = 95u8;
__init[7][6] = 68u8;
__init[7][7] = 79u8;
__init[7][8] = 78u8;
__init[7][9] = 69u8;
__init[8][0] = 67u8;
__init[8][1] = 79u8;
__init[8][2] = 82u8;
__init[8][3] = 69u8;
__init[8][4] = 95u8;
__init[8][5] = 85u8;
__init[8][6] = 78u8;
__init[8][7] = 73u8;
__init[8][8] = 78u8;
__init[8][9] = 73u8;
__init[8][10] = 84u8;
__init[9][0] = 67u8;
__init[9][1] = 79u8;
__init[9][2] = 82u8;
__init[9][3] = 69u8;
__init[9][4] = 95u8;
__init[9][5] = 73u8;
__init[9][6] = 78u8;
__init[9][7] = 86u8;
__init[9][8] = 65u8;
__init[9][9] = 76u8;
__init[9][10] = 73u8;
__init[9][11] = 68u8;
__init } };
}
pub use __globals::cvp_error_count;
pub use __globals::trigger_smmu_fault;
use __globals::state_names;

// source line 28
unsafe extern "C" fn dump_hfi_queue(mut device: *mut iris_hfi_device) {
    let mut queue: *mut cvp_hfi_queue_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_queue_header);
    let mut qinfo: *mut cvp_iface_q_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_iface_q_info);
    let mut i: i32 = 0 as i32;
    let mut read_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut read_idx: u32 = 0 as u32;
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: HFI queues in order of cmd(rd, wr), msg and dbg:\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                }
            }
        }
    }
    {
        {
        }
        core::arch::asm!("dsb sy", options(nostack));
    }
    mutex_lock((((&raw mut (*(device)).lock)) as *mut mutex));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) <= ((2 as i32)))) { break '__kf_loop_1; }
            qinfo = (((((((&raw mut (*(device)).iface_queues)) as *mut cvp_iface_q_info)).wrapping_offset((i) as isize))) as *mut cvp_iface_q_info);
            queue = (((*(qinfo)).q_hdr) as *mut cvp_hfi_queue_header);
            if (!(!(queue).is_null())) {
                mutex_unlock((((&raw mut (*(device)).lock)) as *mut mutex));
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: HFI queue not init, fail to dump\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                            }
                        }
                    }
                }
                return;
            }
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: queue details: r:w %d:%d r:t %d %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), (*(queue)).qhdr_read_idx, (*(queue)).qhdr_write_idx, (*(queue)).qhdr_rx_req, (*(queue)).qhdr_tx_req) };
                        }
                    }
                }
            }
            if (((*(queue)).qhdr_read_idx) != ((*(queue)).qhdr_write_idx)) {
                read_idx = (*(queue)).qhdr_read_idx;
                read_ptr = (((((*(qinfo)).q_array).align_virtual_addr).wrapping_offset((((read_idx) << (((2 as i32)) as u32))) as isize)) as *mut u32);
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: queue payload: %x %x %x %x %x %x %x %x %x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), (*(read_ptr).wrapping_offset(((0 as i32)) as isize)), (*(read_ptr).wrapping_offset(((1 as i32)) as isize)), (*(read_ptr).wrapping_offset(((2 as i32)) as isize)), (*(read_ptr).wrapping_offset(((3 as i32)) as isize)), (*(read_ptr).wrapping_offset(((4 as i32)) as isize)), (*(read_ptr).wrapping_offset(((5 as i32)) as isize)), (*(read_ptr).wrapping_offset(((6 as i32)) as isize)), (*(read_ptr).wrapping_offset(((7 as i32)) as isize)), (*(read_ptr).wrapping_offset(((8 as i32)) as isize))) };
                            }
                        }
                    }
                }
            }
        }
    }
    mutex_unlock((((&raw mut (*(device)).lock)) as *mut mutex));
}

// source line 69
#[unsafe(no_mangle)]
pub unsafe extern "C" fn print_hfi_queue_info(mut ops_tbl: *mut cvp_hfi_ops) {
    if ((!(ops_tbl).is_null()) && (!((*(ops_tbl)).hfi_device_data).is_null())) {
        (if ((!(ops_tbl).is_null()) && (((*(ops_tbl)).flush_debug_queue).is_some())) { (((*(ops_tbl)).flush_debug_queue).unwrap_unchecked())((*(ops_tbl)).hfi_device_data) } else { (0 as i32) });
        dump_hfi_queue((((*(ops_tbl)).hfi_device_data) as *mut iris_hfi_device));
    }
}

// source line 77
unsafe extern "C" fn handle_sys_init_done(mut cmd: u32, mut data: *mut core::ffi::c_void) {
    let mut response: *mut msm_cvp_cb_cmd_done = ((data) as *mut msm_cvp_cb_cmd_done);
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    let mut sys_init_msg: *mut cvp_hal_sys_init_done = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hal_sys_init_done);
    let mut index: u32 = 0 as u32;
    if (!(((((cmd) >= ((((1 as i32)) as u32)))) && (((cmd) <= ((((9 as i32)) as u32))))))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s - invalid cmd\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"handle_sys_init_done\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return;
    }
    index = ((cmd).wrapping_sub((((1 as i32)) as u32)));
    if (!(!(response).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to get valid response for sys init\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                    }
                }
            }
        }
        return;
    }
    core = (*(cvp_driver)).cvp_core;
    if (!(!(core).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Wrong device_id received\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                    }
                }
            }
        }
        return;
    }
    sys_init_msg = (((&raw mut ((*(response)).data).sys_init_done)) as *mut cvp_hal_sys_init_done);
    if (!(!(sys_init_msg).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: sys_init_done message not proper\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                    }
                }
            }
        }
        return;
    }
    ((*(core)).resources).max_inst_count = (if ((*(sys_init_msg)).max_sessions_supported) != 0 { { let mut __UNIQUE_ID_x__558: u32 = (*(sys_init_msg)).max_sessions_supported;
let mut __UNIQUE_ID_y__559: u32 = (((16 as i32)) as u32);
(if ((__UNIQUE_ID_x__558) < (__UNIQUE_ID_y__559)) { __UNIQUE_ID_x__558 } else { __UNIQUE_ID_y__559 }) } } else { (((16 as i32)) as u32) });
    ((*(core)).resources).max_secure_inst_count = (if (((*(core)).resources).max_secure_inst_count) != 0 { ((*(core)).resources).max_secure_inst_count } else { ((*(core)).resources).max_inst_count });
    memcpy((((*(core)).capabilities) as *mut core::ffi::c_void), (((*(sys_init_msg)).capabilities) as *const core::ffi::c_void), (((((*(sys_init_msg)).codec_count) as u64)).wrapping_mul((732u64))));
    {
        if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s: max_inst_count %d, max_secure_inst_count %d\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32)), ((b"handle_sys_init_done\0".as_ptr()) as *const u8), ((*(core)).resources).max_inst_count, ((*(core)).resources).max_secure_inst_count) };
                }
            }
        }
    }
    complete((((((((&raw mut (*(core)).completions)) as *mut completion)).wrapping_offset((index) as isize))) as *mut completion));
}

// source line 129
unsafe extern "C" fn put_inst_helper(mut kref: *mut kref) {
    let mut inst: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    if (!(!(kref).is_null())) {
        return;
    }
    inst = { {
}
(((((((kref) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((18336 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_inst) };
    msm_cvp_destroy(inst);
}

// source line 142
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_put_inst(mut inst: *mut msm_cvp_inst) {
    if (((!(!(inst).is_null()))) || (((kref_read((((((&raw mut (*(inst)).kref)) as *mut kref)) as *const kref))) < ((((1 as i32)) as u32))))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid session %llx\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), inst) };
                    }
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_eva_msm_cvp_common_71();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return;
    }
    kref_put((((&raw mut (*(inst)).kref)) as *mut kref), Some(put_inst_helper));
}

// source line 153
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_get_inst(mut core: *mut msm_cvp_core, mut session_id: *mut core::ffi::c_void) -> *mut msm_cvp_inst {
    let mut inst: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    let mut matches: bool = ((0 as i32)) != 0;
    if (((!(!(core).is_null()))) || ((!(!(session_id).is_null())))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    }
    mutex_lock((((&raw mut (*(core)).lock)) as *mut mutex));
    {
        inst = { {
}
((((((((*((((&raw mut (*(core)).instances)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_inst) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_cvp_inst = { {
}
(((((((((*(inst)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_inst) }; inst = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(inst)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(core)).instances)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((inst) == (((session_id) as *mut msm_cvp_inst))) {
                matches = (!((!(!((*(inst)).session).is_null()))));
                break '__kf_loop_1;
            }
        }
    }
    inst = (if (((((matches) as i32)) != 0) && ((kref_get_unless_zero((((&raw mut (*(inst)).kref)) as *mut kref))) != 0)) { inst } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst) });
    mutex_unlock((((&raw mut (*(core)).lock)) as *mut mutex));
    return inst;
}

// source line 192
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_get_inst_validate(mut core: *mut msm_cvp_core, mut session_id: *mut core::ffi::c_void) -> *mut msm_cvp_inst {
    let mut rc: i32 = (0 as i32);
    let mut ops_tbl: *mut cvp_hfi_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_ops);
    let mut inst: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    let mut sessObj: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    inst = cvp_get_inst(core, session_id);
    if (!(!(inst).is_null())) {
        {
            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s Inst doesn't exit\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"cvp_get_inst_validate\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    }
    sessObj = get_sessObj_from_idr(inst);
    if (((!(!(sessObj).is_null()))) || (((sessObj) != ((*(inst)).session)))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Either sessionObj is null or not matching with inst->session\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                    }
                }
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    }
    ops_tbl = (*((*(inst)).core)).dev_ops;
    rc = (if ((!(ops_tbl).is_null()) && (((*(ops_tbl)).validate_session).is_some())) { (((*(ops_tbl)).validate_session).unwrap_unchecked())(sessObj, ((b"cvp_get_inst_validate\0".as_ptr()) as *const u8)) } else { (0 as i32) });
    if (rc) != 0 {
        cvp_put_inst(inst);
        inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    }
    return inst;
}

// source line 223
unsafe extern "C" fn handle_session_set_buf_done(mut cmd: u32, mut data: *mut core::ffi::c_void) {
    let mut response: *mut msm_cvp_cb_cmd_done = ((data) as *mut msm_cvp_cb_cmd_done);
    let mut inst: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    if (!(!(response).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid set_buf_done response\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                    }
                }
            }
        }
        return;
    }
    inst = cvp_get_inst((*(cvp_driver)).cvp_core, (*(response)).session_id);
    if (!(!(inst).is_null())) {
        {
            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: set_buf_done has an inactive session\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32))) };
                    }
                }
            }
        }
        return;
    }
    if ((*(response)).status) != 0 {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: set ARP buffer error from FW : %#x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), (*(response)).status) };
                    }
                }
            }
        }
    }
    (*(inst)).hfi_error_code = (*(response)).status;
    if ((((cmd) >= ((((10 as i32)) as u32)))) && (((cmd) <= ((((29 as i32)) as u32))))) {
        complete((((((((&raw mut (*(inst)).completions)) as *mut completion)).wrapping_offset((((cmd).wrapping_sub((((10 as i32)) as u32)))) as isize))) as *mut completion));
    } else {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: set_buf_done: invalid cmd: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), cmd) };
                }
            }
        }
    }
    cvp_put_inst(inst);
}

// source line 255
unsafe extern "C" fn handle_session_release_buf_done(mut cmd: u32, mut data: *mut core::ffi::c_void) {
    let mut response: *mut msm_cvp_cb_cmd_done = ((data) as *mut msm_cvp_cb_cmd_done);
    let mut inst: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    let mut buf: *mut cvp_internal_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_internal_buf);
    let mut ptr: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut buf_found: u32 = (0 as u32);
    let mut address: u32 = 0 as u32;
    if (!(!(response).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid release_buf_done response\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                    }
                }
            }
        }
        return;
    }
    inst = cvp_get_inst((*(cvp_driver)).cvp_core, (*(response)).session_id);
    if (!(!(inst).is_null())) {
        {
            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Got a response for an inactive session\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"handle_session_release_buf_done\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return;
    }
    address = ((*(response)).data).buffer_addr;
    mutex_lock((((&raw mut ((*(inst)).persistbufs).lock)) as *mut mutex));
    {
        { { let __v: *mut list_head = (*((((&raw mut ((*(inst)).persistbufs).list)) as *mut list_head))).next; ptr = __v; __v }; { let __v: *mut list_head = (*(ptr)).next; next = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut list_head = next; ptr = __v; __v }; { let __v: *mut list_head = (*(ptr)).next; next = __v; __v } }; }
            if !((!((list_is_head(((ptr) as *const list_head), (((((&raw mut ((*(inst)).persistbufs).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            buf = { {
}
(((((((ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_internal_buf) };
            if ((address) == ((((*((*(buf)).smem)).device_addr).wrapping_add((*(buf)).offset)))) {
                {
                    if (((msm_cvp_debug) & ((8192 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016msm_cvp: %4s: releasing persist: %#x\n\0".as_ptr()) as *const u8), get_debug_level_str((8192 as i32)), (*((*(buf)).smem)).device_addr) };
                            }
                        }
                    }
                }
                buf_found = (((1 as i32)) as u32);
            }
        }
    }
    mutex_unlock((((&raw mut ((*(inst)).persistbufs).lock)) as *mut mutex));
    if ((*(response)).status) != 0 {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: HFI release persist buf err 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), (*(response)).status) };
                }
            }
        }
    }
    (*(inst)).hfi_error_code = (*(response)).status;
    if ((((cmd) >= ((((10 as i32)) as u32)))) && (((cmd) <= ((((29 as i32)) as u32))))) {
        complete((((((((&raw mut (*(inst)).completions)) as *mut completion)).wrapping_offset((((cmd).wrapping_sub((((10 as i32)) as u32)))) as isize))) as *mut completion));
    } else {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid inst cmd response: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), cmd) };
                }
            }
        }
    }
    cvp_put_inst(inst);
}

// source line 304
unsafe extern "C" fn handle_sys_release_res_done(mut cmd: u32, mut data: *mut core::ffi::c_void) {
    let mut response: *mut msm_cvp_cb_cmd_done = ((data) as *mut msm_cvp_cb_cmd_done);
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    if (!(!(response).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to get valid response for sys init\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                    }
                }
            }
        }
        return;
    }
    core = (*(cvp_driver)).cvp_core;
    if (!(!(core).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Wrong device_id received\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                    }
                }
            }
        }
        return;
    }
    complete((((((((&raw mut (*(core)).completions)) as *mut completion)).wrapping_offset(((2 as i32)) as isize))) as *mut completion));
}

// source line 324
#[unsafe(no_mangle)]
pub unsafe extern "C" fn change_cvp_inst_state(mut inst: *mut msm_cvp_inst, mut state: u32) {
    '__lbl_exit: {
        if (!(!(inst).is_null())) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid parameter %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"change_cvp_inst_state\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            return;
        }
        mutex_lock((((&raw mut (*(inst)).lock)) as *mut mutex));
        if (((*(inst)).state) == ((((9 as i32)) as u32))) {
            {
                if (((msm_cvp_debug) & ((8192 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: Inst: %pK is in bad state can't change state to %d\n\0".as_ptr()) as *const u8), get_debug_level_str((8192 as i32)), inst, state) };
                        }
                    }
                }
            }
            break '__lbl_exit;
        }
        {
            if (((msm_cvp_debug) & ((8192 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: Moved inst: %pK from state: %d to state: %d\n\0".as_ptr()) as *const u8), get_debug_level_str((8192 as i32)), inst, (*(inst)).state, state) };
                    }
                }
            }
        }
        (*(inst)).state = state;
    } // label: exit
    mutex_unlock((((&raw mut (*(inst)).lock)) as *mut mutex));
}

// source line 344
unsafe extern "C" fn signal_session_msg_receipt(mut cmd: u32, mut inst: *mut msm_cvp_inst) -> i32 {
    if (!(!(inst).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid(%pK) instance id\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), inst) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((((cmd) >= ((((10 as i32)) as u32)))) && (((cmd) <= ((((29 as i32)) as u32))))) {
        complete((((((((&raw mut (*(inst)).completions)) as *mut completion)).wrapping_offset((((cmd).wrapping_sub((((10 as i32)) as u32)))) as isize))) as *mut completion));
    } else {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid inst cmd response: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), cmd) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 360
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wait_for_sess_signal_receipt(mut inst: *mut msm_cvp_inst, mut cmd: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut ops_tbl: *mut cvp_hfi_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_ops);
    if (!(((((cmd) >= ((((10 as i32)) as u32)))) && (((cmd) <= ((((29 as i32)) as u32))))))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid inst cmd response: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), cmd) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    ops_tbl = (*((*(inst)).core)).dev_ops;
    rc = ((wait_for_completion_timeout((((((((&raw mut (*(inst)).completions)) as *mut completion)).wrapping_offset((((cmd).wrapping_sub((((10 as i32)) as u32)))) as isize))) as *mut completion), msecs_to_jiffies(((((*((*(inst)).core)).resources).msm_cvp_hw_rsp_timeout) as u32)))) as i32);
    if (!((rc) != 0)) {
        {
            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Wait interrupted or timed out: %d session_id = %#x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((cmd).wrapping_sub((((10 as i32)) as u32))), (*(inst)).sess_id) };
                    }
                }
            }
        }
        if (((*(inst)).state) != ((((9 as i32)) as u32))) {
            print_hfi_queue_info(ops_tbl);
        }
        if ((((((((((cmd) != ((((16 as i32)) as u32)))) && (((cmd) != ((((18 as i32)) as u32)))))) && (((cmd) != ((((13 as i32)) as u32)))))) && (((cmd) != ((((11 as i32)) as u32)))))) && (((cmd) != ((((15 as i32)) as u32))))) {
            handle_session_timeout(inst, ((1 as i32)) != 0);
        } else {
            handle_session_timeout(inst, ((0 as i32)) != 0);
        }
        rc = ((110 as i32)).wrapping_neg();
    } else {
        if (((*(inst)).state) == ((((9 as i32)) as u32))) {
            rc = ((104 as i32)).wrapping_neg();
        } else {
            rc = (((*(inst)).hfi_error_code) as i32);
            (*(inst)).prev_hfi_error_code = (*(inst)).hfi_error_code;
            (*(inst)).hfi_error_code = (0 as u32);
        }
    }
    return rc;
}

// source line 399
unsafe extern "C" fn wait_for_state(mut inst: *mut msm_cvp_inst, mut flipped_state: u32, mut desired_state: u32, mut hal_cmd: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_err_same_state: {
        rc = (0 as i32);
        if ((flipped_state) >= (desired_state)) {
            {
                if (((msm_cvp_debug) & ((4 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: inst: %pK is already in state: %d\n\0".as_ptr()) as *const u8), get_debug_level_str((4 as i32)), inst, (*(inst)).state) };
                        }
                    }
                }
            }
            break '__lbl_err_same_state;
        }
        {
            if (((msm_cvp_debug) & ((8192 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: Waiting for hal_cmd: %d\n\0".as_ptr()) as *const u8), get_debug_level_str((8192 as i32)), hal_cmd) };
                    }
                }
            }
        }
        rc = wait_for_sess_signal_receipt(inst, hal_cmd);
        if (!((rc) != 0)) {
            change_cvp_inst_state(inst, desired_state);
        }
    } // label: err_same_state
    return rc;
    0 as i32
}

// source line 419
unsafe extern "C" fn handle_session_init_done(mut cmd: u32, mut data: *mut core::ffi::c_void) {
    let mut response: *mut msm_cvp_cb_cmd_done = ((data) as *mut msm_cvp_cb_cmd_done);
    let mut inst: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    if (!(!(response).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to get valid response for session init\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                    }
                }
            }
        }
        return;
    }
    core = (*(cvp_driver)).cvp_core;
    inst = cvp_get_inst((*(cvp_driver)).cvp_core, (*(response)).session_id);
    if (!(!(inst).is_null())) {
        {
            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s:Got a response for an inactive session %#x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"handle_session_init_done\0".as_ptr()) as *const u8), (*(response)).session_id) };
                    }
                }
            }
        }
        {
            inst = { {
}
((((((((*((((&raw mut (*(core)).instances)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_inst) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_cvp_inst = { {
}
(((((((((*(inst)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_inst) }; inst = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(inst)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(core)).instances)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if (kref_get_unless_zero((((&raw mut (*(inst)).kref)) as *mut kref))) != 0 {
                    cvp_print_inst((((2 as i32)) as u32), inst);
                    cvp_put_inst(inst);
                }
            }
        }
        return;
    }
    if ((*(response)).status) != 0 {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Session %#x init err response from FW : 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), (*(inst)).sess_id, (*(response)).status) };
                }
            }
        }
    } else {
        if (((msm_cvp_debug) & ((8192 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s: cvp session %#x\n\0".as_ptr()) as *const u8), get_debug_level_str((8192 as i32)), ((b"handle_session_init_done\0".as_ptr()) as *const u8), (*(inst)).sess_id) };
                }
            }
        }
    }
    (*(inst)).hfi_error_code = (*(response)).status;
    signal_session_msg_receipt(cmd, inst);
    cvp_put_inst(inst);
    return;
}

// source line 460
unsafe extern "C" fn handle_event_change(mut cmd: u32, mut data: *mut core::ffi::c_void) {
    {
        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s is not supported on CVP!\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"handle_event_change\0".as_ptr()) as *const u8)) };
                }
            }
        }
    }
}

// source line 465
unsafe extern "C" fn handle_session_dump_notify(mut cmd: u32, mut data: *mut core::ffi::c_void) {
    let mut response: *mut msm_cvp_cb_cmd_done = ((data) as *mut msm_cvp_cb_cmd_done);
    let mut inst: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    let mut flags: u64 = (0 as u64);
    if (!(!(response).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to get valid response during dump notify\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                    }
                }
            }
        }
        return;
    }
    inst = cvp_get_inst((*(cvp_driver)).cvp_core, (*(response)).session_id);
    if (!(!(inst).is_null())) {
        {
            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s:Got a response for an inactive session\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"handle_session_dump_notify\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return;
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut ((*(inst)).event_handler).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    ((*(inst)).event_handler).event = (((6 as i32)) as u32);
    spin_unlock_irqrestore((((&raw mut ((*(inst)).event_handler).lock)) as *mut spinlock), flags);
    __wake_up((((&raw mut ((*(inst)).event_handler).wq)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Event_handler woken up\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                }
            }
        }
    }
    cvp_put_inst(inst);
}

// source line 492
unsafe extern "C" fn handle_release_res_done(mut cmd: u32, mut data: *mut core::ffi::c_void) {
    let mut response: *mut msm_cvp_cb_cmd_done = ((data) as *mut msm_cvp_cb_cmd_done);
    let mut inst: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    if (!(!(response).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to get valid response for release resource\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                    }
                }
            }
        }
        return;
    }
    inst = cvp_get_inst((*(cvp_driver)).cvp_core, (*(response)).session_id);
    if (!(!(inst).is_null())) {
        {
            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s:Got a response for an inactive session\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"handle_release_res_done\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return;
    }
    signal_session_msg_receipt(cmd, inst);
    cvp_put_inst(inst);
}

// source line 514
unsafe extern "C" fn handle_session_ctrl(mut cmd: u32, mut data: *mut core::ffi::c_void) {
    let mut response: *mut msm_cvp_cb_cmd_done = ((data) as *mut msm_cvp_cb_cmd_done);
    let mut inst: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    if (!(!(response).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to get valid response for release resource\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                    }
                }
            }
        }
        return;
    }
    inst = cvp_get_inst((*(cvp_driver)).cvp_core, (*(response)).session_id);
    if (!(!(inst).is_null())) {
        {
            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s:Got a response for an inactive session\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"handle_session_ctrl\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return;
    }
    if ((*(response)).status) != 0 {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: HFI sess ctrl err 0x%x HAL cmd %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), (*(response)).status, cmd) };
                }
            }
        }
    }
    (*(inst)).hfi_error_code = (*(response)).status;
    signal_session_msg_receipt(cmd, inst);
    cvp_put_inst(inst);
}

// source line 541
#[unsafe(no_mangle)]
pub unsafe extern "C" fn handle_session_error(mut cmd: u32, mut data: *mut core::ffi::c_void) {
    let mut response: *mut msm_cvp_cb_cmd_done = ((data) as *mut msm_cvp_cb_cmd_done);
    let mut ops_tbl: *mut cvp_hfi_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_ops);
    let mut inst: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    let mut sq: *mut cvp_session_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_session_queue);
    let mut flags: u64 = (0 as u64);
    let mut i: i32 = 0 as i32;
    let mut s_state: u32 = 0 as u32;
    let mut s_ecode: u32 = 0 as u32;
    if (!(!(response).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to get valid response for session error\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                    }
                }
            }
        }
        return;
    }
    inst = cvp_get_inst((*(cvp_driver)).cvp_core, (*(response)).session_id);
    if (!(!(inst).is_null())) {
        {
            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: response for an inactive session\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"handle_session_error\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return;
    }
    ops_tbl = (*((*(inst)).core)).dev_ops;
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Sess error 0x%x received for inst %pK sess %x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), (*(response)).status, inst, (*(inst)).sess_id) };
                }
            }
        }
    }
    sq = (((&raw mut (*(inst)).session_queue)) as *mut cvp_session_queue);
    spin_lock((((&raw mut (*(sq)).lock)) as *mut spinlock));
    s_state = (((1 as i32)) as u32);
    s_ecode = (((2 as i32)) as u32);
    if ((atomic_read((((((&raw mut (cvp_error_count))) as *mut atomic_t)) as *const atomic_t))) < ((65535 as i32))) {
        atomic_inc((((&raw mut (cvp_error_count))) as *mut atomic_t));
    }
    spin_unlock((((&raw mut (*(sq)).lock)) as *mut spinlock));
    (*(inst)).session_error_code = ((((((s_state) << (((28 as i32)) as u32))) | (((s_ecode) << (((16 as i32)) as u32))))) | (((atomic_read((((((&raw mut (cvp_error_count))) as *mut atomic_t)) as *const atomic_t))) as u32)));
    cvp_print_inst((((2 as i32)) as u32), inst);
    if (((*(inst)).state) != ((((9 as i32)) as u32))) {
        change_cvp_inst_state(inst, (((9 as i32)) as u32));
        if (cvp_clean_session_queues(inst)) != 0 {
            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to clean sess queues\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32))) };
                    }
                }
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < ((20 as u64)))) { break '__kf_loop_1; }
                complete((((((((&raw mut (*(inst)).completions)) as *mut completion)).wrapping_offset((i) as isize))) as *mut completion));
            }
        }
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut ((*(inst)).event_handler).lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        ((*(inst)).event_handler).event = (((1 as i32)) as u32);
        spin_unlock_irqrestore((((&raw mut ((*(inst)).event_handler).lock)) as *mut spinlock), flags);
        __wake_up((((&raw mut ((*(inst)).event_handler).wq)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    }
    {
        if core::hint::unlikely((!((msm_cvp_session_error_recovery) != 0))) {
            __kabi_asm_msm_eva_msm_cvp_common_72();
            {
                {
                }
                core::hint::unreachable_unchecked();
            }
        }
    }
    cvp_put_inst(inst);
}

// source line 599
#[unsafe(no_mangle)]
pub unsafe extern "C" fn handle_session_timeout(mut inst: *mut msm_cvp_inst, mut stop_required: bool) {
    let mut sq: *mut cvp_session_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_session_queue);
    let mut flags: u64 = (0 as u64);
    let mut s_state: u32 = 0 as u32;
    let mut s_ecode: u32 = 0 as u32;
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: timeout occurred for inst %pK sess %x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), inst, (*(inst)).sess_id) };
                }
            }
        }
    }
    sq = (((&raw mut (*(inst)).session_queue)) as *mut cvp_session_queue);
    spin_lock((((&raw mut (*(sq)).lock)) as *mut spinlock));
    s_state = (((1 as i32)) as u32);
    s_ecode = (((4 as i32)) as u32);
    if ((atomic_read((((((&raw mut (cvp_error_count))) as *mut atomic_t)) as *const atomic_t))) < ((65535 as i32))) {
        atomic_inc((((&raw mut (cvp_error_count))) as *mut atomic_t));
    }
    spin_unlock((((&raw mut (*(sq)).lock)) as *mut spinlock));
    (*(inst)).session_error_code = ((((((s_state) << (((28 as i32)) as u32))) | (((s_ecode) << (((16 as i32)) as u32))))) | (((atomic_read((((((&raw mut (cvp_error_count))) as *mut atomic_t)) as *const atomic_t))) as u32)));
    cvp_print_inst((((2 as i32)) as u32), inst);
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut ((*(inst)).event_handler).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    ((*(inst)).event_handler).event = (((1 as i32)) as u32);
    spin_unlock_irqrestore((((&raw mut ((*(inst)).event_handler).lock)) as *mut spinlock), flags);
    __wake_up((((&raw mut ((*(inst)).event_handler).wq)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    {
        if core::hint::unlikely((!((msm_cvp_session_error_recovery) != 0))) {
            __kabi_asm_msm_eva_msm_cvp_common_73();
            {
                {
                }
                core::hint::unreachable_unchecked();
            }
        }
    }
    if stop_required {
        msm_cvp_session_flush_stop(inst);
    }
}

// source line 633
#[unsafe(no_mangle)]
pub unsafe extern "C" fn handle_sys_error(mut cmd: u32, mut data: *mut core::ffi::c_void) {
    let mut response: *mut msm_cvp_cb_cmd_done = ((data) as *mut msm_cvp_cb_cmd_done);
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    let mut ops_tbl: *mut cvp_hfi_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_ops);
    let mut hfi_device: *mut iris_hfi_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iris_hfi_device);
    let mut inst: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    let mut sq: *mut cvp_session_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_session_queue);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut flags: u64 = (0 as u64);
    let mut cur_state: u32 = 0 as u32;
    let mut s_state: u32 = 0 as u32;
    let mut s_ecode: u32 = 0 as u32;
    if (!(!(response).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to get valid response for sys error\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                    }
                }
            }
        }
        return;
    }
    core = (*(cvp_driver)).cvp_core;
    if (!(!(core).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Got SYS_ERR but unable to identify core\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                    }
                }
            }
        }
        return;
    }
    ops_tbl = (*(core)).dev_ops;
    mutex_lock((((&raw mut (*(core)).lock)) as *mut mutex));
    { let __lp = ((&raw mut (*(core)).ssr_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    if (((*(core)).state) == ((0 as u32))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Core %pK already moved to state %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"handle_sys_error\0".as_ptr()) as *const u8), core, (*(core)).state) };
                    }
                }
            }
        }
        mutex_unlock((((&raw mut (*(core)).lock)) as *mut mutex));
        return;
    }
    cur_state = (*(core)).state;
    (*(core)).state = (0 as u32);
    {
        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: SYS_ERROR from core %pK cmd %x total: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), core, cmd, (*(core)).ssr_count) };
                }
            }
        }
    }
    mutex_lock((((&raw mut (*(core)).clk_lock)) as *mut mutex));
    hfi_device = (((*(ops_tbl)).hfi_device_data) as *mut iris_hfi_device);
    (if ((!(ops_tbl).is_null()) && (((*(ops_tbl)).flush_debug_queue).is_some())) { (((*(ops_tbl)).flush_debug_queue).unwrap_unchecked())((*(ops_tbl)).hfi_device_data) } else { (0 as i32) });
    if (((*(hfi_device)).error) == ((2147483667 as u32))) {
        {
            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Got NOC error\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32))) };
                    }
                }
            }
        }
        msm_cvp_noc_error_info(core);
    }
    {
        inst = { {
}
((((((((*((((&raw mut (*(core)).instances)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_inst) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_cvp_inst = { {
}
(((((((((*(inst)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_inst) }; inst = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(inst)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(core)).instances)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            cvp_print_inst((((1 as i32)) as u32), inst);
            if (((*(inst)).state) != ((((9 as i32)) as u32))) {
                sq = (((&raw mut (*(inst)).session_queue)) as *mut cvp_session_queue);
                spin_lock((((&raw mut (*(sq)).lock)) as *mut spinlock));
                s_state = (((1 as i32)) as u32);
                s_ecode = (((1 as i32)) as u32);
                if ((atomic_read((((((&raw mut (cvp_error_count))) as *mut atomic_t)) as *const atomic_t))) < ((65535 as i32))) {
                    atomic_inc((((&raw mut (cvp_error_count))) as *mut atomic_t));
                }
                (*(inst)).session_error_code = ((((((s_state) << (((28 as i32)) as u32))) | (((s_ecode) << (((16 as i32)) as u32))))) | (((atomic_read((((((&raw mut (cvp_error_count))) as *mut atomic_t)) as *const atomic_t))) as u32)));
                spin_unlock((((&raw mut (*(sq)).lock)) as *mut spinlock));
                change_cvp_inst_state(inst, (((9 as i32)) as u32));
                if (cvp_clean_session_queues(inst)) != 0 {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to clean fences\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                            }
                        }
                    }
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u64)) < ((20 as u64)))) { break '__kf_loop_2; }
                        complete((((((((&raw mut (*(inst)).completions)) as *mut completion)).wrapping_offset((i) as isize))) as *mut completion));
                    }
                }
                {
                    {
                        (1 as i32);
                        flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut ((*(inst)).event_handler).lock)) as *mut spinlock)));
                    }
                    {
                    }
                    {
                    }
                }
                ((*(inst)).event_handler).event = (((1 as i32)) as u32);
                spin_unlock_irqrestore((((&raw mut ((*(inst)).event_handler).lock)) as *mut spinlock), flags);
                __wake_up((((&raw mut ((*(inst)).event_handler).wq)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            }
            if (!((*(core)).trigger_ssr)) {
                if (((*(hfi_device)).error) != ((2147483667 as u32))) {
                    msm_cvp_print_inst_bufs(inst, ((0 as i32)) != 0);
                }
            }
        }
    }
    msm_cvp_handle_hw_error(core);
    {
        if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: Calling core_release\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32))) };
                }
            }
        }
    }
    rc = (if ((!(ops_tbl).is_null()) && (((*(ops_tbl)).core_release).is_some())) { (((*(ops_tbl)).core_release).unwrap_unchecked())((*(ops_tbl)).hfi_device_data) } else { (0 as i32) });
    if (rc) != 0 {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: core_release failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                    }
                }
            }
        }
        (*(core)).state = cur_state;
        mutex_unlock((((&raw mut (*(core)).clk_lock)) as *mut mutex));
        mutex_unlock((((&raw mut (*(core)).lock)) as *mut mutex));
        return;
    }
    mutex_unlock((((&raw mut (*(core)).clk_lock)) as *mut mutex));
    mutex_unlock((((&raw mut (*(core)).lock)) as *mut mutex));
    {
        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: SYS_ERROR handled.\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32))) };
                }
            }
        }
    }
    {
        if core::hint::unlikely(((*(core)).resources).fatal_ssr) {
            __kabi_asm_msm_eva_msm_cvp_common_74();
            {
                {
                }
                core::hint::unreachable_unchecked();
            }
        }
    }
}

// source line 731
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_comm_session_clean(mut inst: *mut msm_cvp_inst) {
    let mut rc: i32 = (0 as i32);
    let mut ops_tbl: *mut cvp_hfi_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_ops);
    if (((((!(!(inst).is_null()))) || ((!(!((*(inst)).core).is_null()))))) || ((!(!((*((*(inst)).core)).dev_ops).is_null())))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_comm_session_clean\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return;
    }
    mutex_lock((((&raw mut (*(inst)).lock)) as *mut mutex));
    if (!(!((*(inst)).session).is_null())) {
        {
            if (((msm_cvp_debug) & ((8192 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s: inst %pK session already cleaned\n\0".as_ptr()) as *const u8), get_debug_level_str((8192 as i32)), ((b"msm_cvp_comm_session_clean\0".as_ptr()) as *const u8), inst) };
                    }
                }
            }
        }
        mutex_unlock((((&raw mut (*(inst)).lock)) as *mut mutex));
        return;
    }
    ops_tbl = (*((*(inst)).core)).dev_ops;
    {
        if (((msm_cvp_debug) & ((8192 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s: inst %pK\n\0".as_ptr()) as *const u8), get_debug_level_str((8192 as i32)), ((b"msm_cvp_comm_session_clean\0".as_ptr()) as *const u8), inst) };
                }
            }
        }
    }
    rc = (if ((!(ops_tbl).is_null()) && (((*(ops_tbl)).session_clean).is_some())) { (((*(ops_tbl)).session_clean).unwrap_unchecked())((*(inst)).session) } else { (0 as i32) });
    if (rc) != 0 {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Session clean failed :%pK\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), inst) };
                    }
                }
            }
        }
    }
    (*(inst)).session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    mutex_unlock((((&raw mut (*(inst)).lock)) as *mut mutex));
}

// source line 760
unsafe extern "C" fn handle_session_close(mut cmd: u32, mut data: *mut core::ffi::c_void) {
    let mut response: *mut msm_cvp_cb_cmd_done = ((data) as *mut msm_cvp_cb_cmd_done);
    let mut inst: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    let mut temp: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    if (!(!(response).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to get valid response for session close\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                    }
                }
            }
        }
        return;
    }
    core = (*(cvp_driver)).cvp_core;
    inst = cvp_get_inst((*(cvp_driver)).cvp_core, (*(response)).session_id);
    if (!(!(inst).is_null())) {
        {
            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: response for an inactive session %#x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"handle_session_close\0".as_ptr()) as *const u8), (*(response)).session_id) };
                    }
                }
            }
        }
        {
            { { let __v: *mut msm_cvp_inst = { {
}
((((((((*((((&raw mut (*(core)).instances)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_inst) }; inst = __v; __v }; { let __v: *mut msm_cvp_inst = { {
}
(((((((((*(inst)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_inst) }; temp = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut msm_cvp_inst = temp; inst = __v; __v }; { let __v: *mut msm_cvp_inst = { {
}
(((((((((*(temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_inst) }; temp = __v; __v } }; }
                if !((!((list_is_head((((((&raw mut (*(inst)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(core)).instances)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                cvp_print_inst((((2 as i32)) as u32), inst);
            }
        }
        return;
    }
    if ((*(response)).status) != 0 {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: HFI sess close fail 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), (*(response)).status) };
                }
            }
        }
    }
    (*(inst)).hfi_error_code = (*(response)).status;
    signal_session_msg_receipt(cmd, inst);
    show_stats(inst);
    cvp_put_inst(inst);
}

// source line 794
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_handle_cmd_response(mut cmd: u32, mut data: *mut core::ffi::c_void) {
    {
        if (((msm_cvp_debug) & ((16384 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: Command response = %d\n\0".as_ptr()) as *const u8), get_debug_level_str((16384 as i32)), cmd) };
                }
            }
        }
    }
    match ((cmd) as i128) {
        1 => '__kf_sw_1: {
            handle_sys_init_done(cmd, data);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            handle_sys_release_res_done(cmd, data);
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            handle_session_init_done(cmd, data);
            break '__kf_sw_1;
        },
        26 => '__kf_sw_1: {
            handle_release_res_done(cmd, data);
            break '__kf_sw_1;
        },
        12 | 14 => '__kf_sw_1: {
            handle_session_close(cmd, data);
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            handle_event_change(cmd, data);
            break '__kf_sw_1;
        },
        18 | 15 | 16 => '__kf_sw_1: {
            handle_session_ctrl(cmd, data);
            break '__kf_sw_1;
        },
        8 | 9 => '__kf_sw_1: {
            handle_sys_error(cmd, data);
            break '__kf_sw_1;
        },
        29 => '__kf_sw_1: {
            handle_session_error(cmd, data);
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            handle_session_set_buf_done(cmd, data);
            break '__kf_sw_1;
        },
        23 => '__kf_sw_1: {
            handle_session_release_buf_done(cmd, data);
            break '__kf_sw_1;
        },
        28 => '__kf_sw_1: {
            handle_session_dump_notify(cmd, data);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                if (((msm_cvp_debug) & ((16384 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: response unhandled: %d\n\0".as_ptr()) as *const u8), get_debug_level_str((16384 as i32)), cmd) };
                        }
                    }
                }
            }
            break '__kf_sw_1;
        },
    }
}

// source line 858
unsafe extern "C" fn msm_comm_session_abort(mut inst: *mut msm_cvp_inst) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut abort_completion: i32 = 0 as i32;
    let mut ops_tbl: *mut cvp_hfi_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_ops);
    '__lbl_exit: {
        rc = (0 as i32);
        abort_completion = (0 as i32);
        if (((((!(!(inst).is_null()))) || ((!(!((*(inst)).core).is_null()))))) || ((!(!((*((*(inst)).core)).dev_ops).is_null())))) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_comm_session_abort\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        ops_tbl = (*((*(inst)).core)).dev_ops;
        print_hfi_queue_info(ops_tbl);
        return (0 as i32);
        abort_completion = (4 as i32);
        {
            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: inst %pK session %x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"msm_comm_session_abort\0".as_ptr()) as *const u8), inst, (*(inst)).sess_id) };
                    }
                }
            }
        }
        rc = (if ((!(ops_tbl).is_null()) && (((*(ops_tbl)).session_abort).is_some())) { (((*(ops_tbl)).session_abort).unwrap_unchecked())((*(inst)).session) } else { (0 as i32) });
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s session_abort failed rc: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_comm_session_abort\0".as_ptr()) as *const u8), rc) };
                        }
                    }
                }
            }
            break '__lbl_exit;
        }
        rc = ((wait_for_completion_timeout((((((((&raw mut (*(inst)).completions)) as *mut completion)).wrapping_offset((abort_completion) as isize))) as *mut completion), msecs_to_jiffies(((((*((*(inst)).core)).resources).msm_cvp_hw_rsp_timeout) as u32)))) as i32);
        if (!((rc) != 0)) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: inst %pK session %x abort timed out\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_comm_session_abort\0".as_ptr()) as *const u8), inst, (*(inst)).sess_id) };
                        }
                    }
                }
            }
            print_hfi_queue_info(ops_tbl);
            msm_cvp_comm_generate_sys_error(inst);
            rc = ((16 as i32)).wrapping_neg();
        } else {
            rc = (0 as i32);
        }
    } // label: exit
    return rc;
    0 as i32
}

// source line 902
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_comm_handle_thermal_event() {
    {
        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: deprecated %s called\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"msm_cvp_comm_handle_thermal_event\0".as_ptr()) as *const u8)) };
                }
            }
        }
    }
}

// source line 907
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_comm_check_core_init(mut core: *mut msm_cvp_core) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut ops_tbl: *mut cvp_hfi_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_ops);
    '__lbl_exit: {
        rc = (0 as i32);
        mutex_lock((((&raw mut (*(core)).lock)) as *mut mutex));
        if (((*(core)).state) >= ((((2 as i32)) as u32))) {
            {
                if (((msm_cvp_debug) & ((4 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: CVP core: is already in state: %d\n\0".as_ptr()) as *const u8), get_debug_level_str((4 as i32)), (*(core)).state) };
                        }
                    }
                }
            }
            break '__lbl_exit;
        }
        {
            if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: Waiting for SYS_INIT_DONE\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32))) };
                    }
                }
            }
        }
        rc = ((wait_for_completion_timeout((((((((&raw mut (*(core)).completions)) as *mut completion)).wrapping_offset(((0 as i32)) as isize))) as *mut completion), msecs_to_jiffies(((((*(core)).resources).msm_cvp_hw_rsp_timeout) as u32)))) as i32);
        if (!((rc) != 0)) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Wait interrupted or timed out: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_comm_check_core_init\0".as_ptr()) as *const u8), (0 as i32)) };
                        }
                    }
                }
            }
            ops_tbl = (*(core)).dev_ops;
            print_hfi_queue_info(ops_tbl);
            rc = ((5 as i32)).wrapping_neg();
            break '__lbl_exit;
        } else {
            (*(core)).state = (((2 as i32)) as u32);
            rc = (0 as i32);
        }
        {
            if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: SYS_INIT_DONE!!!\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32))) };
                    }
                }
            }
        }
    } // label: exit
    mutex_unlock((((&raw mut (*(core)).lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 939
unsafe extern "C" fn msm_comm_init_core_done(mut inst: *mut msm_cvp_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    trace_tracing_mark_write((*(get_current())).tgid, ((b"msm_comm_init_core_done\0".as_ptr()) as *const u8), ((1 as i32)) != 0);
    rc = msm_cvp_comm_check_core_init((*(inst)).core);
    if (rc) != 0 {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s - failed to initialize core\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_comm_init_core_done\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        msm_cvp_comm_generate_sys_error(inst);
        return rc;
    }
    change_cvp_inst_state(inst, (((3 as i32)) as u32));
    trace_tracing_mark_write((*(get_current())).tgid, ((b"msm_comm_init_core_done\0".as_ptr()) as *const u8), ((0 as i32)) != 0);
    return rc;
}

// source line 955
unsafe extern "C" fn msm_comm_init_core(mut inst: *mut msm_cvp_inst) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut ops_tbl: *mut cvp_hfi_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_ops);
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_fail_cap_alloc: {
        '__lbl_fail_core_init: {
            '__lbl_core_already_inited: {
                rc = (0 as i32);
                trace_tracing_mark_write((*(get_current())).tgid, ((b"msm_comm_init_core\0".as_ptr()) as *const u8), ((1 as i32)) != 0);
                if (((((!(!(inst).is_null()))) || ((!(!((*(inst)).core).is_null()))))) || ((!(!((*((*(inst)).core)).dev_ops).is_null())))) {
                    return ((22 as i32)).wrapping_neg();
                }
                core = (*(inst)).core;
                ops_tbl = (*(core)).dev_ops;
                mutex_lock((((&raw mut (*(core)).lock)) as *mut mutex));
                if (((*(core)).state) >= ((((1 as i32)) as u32))) {
                    {
                        if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016msm_cvp: %4s: CVP core: is already in state: %d\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32)), (*(core)).state) };
                                }
                            }
                        }
                    }
                    break '__lbl_core_already_inited;
                }
                if (!(!((*(core)).capabilities).is_null())) {
                    (*(core)).capabilities = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof((((32 as i32)) as u64), (732u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof((((32 as i32)) as u64), (732u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut msm_cvp_capability);
                    if (!(!((*(core)).capabilities).is_null())) {
                        {
                            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: failed to allocate capabilities\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_comm_init_core\0".as_ptr()) as *const u8)) };
                                    }
                                }
                            }
                        }
                        rc = ((12 as i32)).wrapping_neg();
                        break '__lbl_fail_cap_alloc;
                    }
                } else {
                    {
                        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: capabilities memory is expected to be freed\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"msm_comm_init_core\0".as_ptr()) as *const u8)) };
                                }
                            }
                        }
                    }
                }
                {
                    if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016msm_cvp: %4s: %s: core %pK\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32)), ((b"msm_comm_init_core\0".as_ptr()) as *const u8), core) };
                            }
                        }
                    }
                }
                rc = (if ((!(ops_tbl).is_null()) && (((*(ops_tbl)).core_init).is_some())) { (((*(ops_tbl)).core_init).unwrap_unchecked())((*(ops_tbl)).hfi_device_data) } else { (0 as i32) });
                if (rc) != 0 {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to init core\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                                }
                            }
                        }
                    }
                    break '__lbl_fail_core_init;
                }
                (*(core)).state = (((1 as i32)) as u32);
                (*(core)).trigger_ssr = ((0 as i32)) != 0;
            } // label: core_already_inited
            change_cvp_inst_state(inst, (((2 as i32)) as u32));
            mutex_unlock((((&raw mut (*(core)).lock)) as *mut mutex));
            trace_tracing_mark_write((*(get_current())).tgid, ((b"msm_comm_init_core\0".as_ptr()) as *const u8), ((0 as i32)) != 0);
            return rc;
        } // label: fail_core_init
        kfree((((*(core)).capabilities) as *const core::ffi::c_void));
    } // label: fail_cap_alloc
    (*(core)).capabilities = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_capability);
    (*(core)).state = (0 as u32);
    mutex_unlock((((&raw mut (*(core)).lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 1012
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_deinit_core(mut inst: *mut msm_cvp_inst) -> i32 {
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    let mut ops_tbl: *mut cvp_hfi_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_ops);
    trace_tracing_mark_write((*(get_current())).tgid, ((b"msm_cvp_deinit_core\0".as_ptr()) as *const u8), ((1 as i32)) != 0);
    if (((((!(!(inst).is_null()))) || ((!(!((*(inst)).core).is_null()))))) || ((!(!((*((*(inst)).core)).dev_ops).is_null())))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s invalid parameters\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_deinit_core\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    core = (*(inst)).core;
    ops_tbl = (*(core)).dev_ops;
    mutex_lock((((&raw mut (*(core)).lock)) as *mut mutex));
    change_cvp_inst_state(inst, (((8 as i32)) as u32));
    mutex_unlock((((&raw mut (*(core)).lock)) as *mut mutex));
    trace_tracing_mark_write((*(get_current())).tgid, ((b"msm_cvp_deinit_core\0".as_ptr()) as *const u8), ((0 as i32)) != 0);
    return (0 as i32);
}

// source line 1033
unsafe extern "C" fn msm_comm_session_init_done(mut flipped_state: i32, mut inst: *mut msm_cvp_inst) -> i32 {
    let mut rc: i32 = 0 as i32;
    trace_tracing_mark_write((*(get_current())).tgid, ((b"msm_comm_session_init_done\0".as_ptr()) as *const u8), ((1 as i32)) != 0);
    {
        if (((msm_cvp_debug) & ((8192 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: inst %pK: waiting for session init done\n\0".as_ptr()) as *const u8), get_debug_level_str((8192 as i32)), inst) };
                }
            }
        }
    }
    rc = wait_for_state(inst, ((flipped_state) as u32), (((5 as i32)) as u32), (((11 as i32)) as u32));
    if (rc) != 0 {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Session init failed for inst %pK\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), inst) };
                    }
                }
            }
        }
        return rc;
    }
    trace_tracing_mark_write((*(get_current())).tgid, ((b"msm_comm_session_init_done\0".as_ptr()) as *const u8), ((0 as i32)) != 0);
    return rc;
}

// source line 1051
unsafe extern "C" fn msm_comm_session_init(mut flipped_state: i32, mut inst: *mut msm_cvp_inst) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut ops_tbl: *mut cvp_hfi_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_ops);
    '__lbl_exit: {
        rc = (0 as i32);
        trace_tracing_mark_write((*(get_current())).tgid, ((b"msm_comm_session_init\0".as_ptr()) as *const u8), ((1 as i32)) != 0);
        if (((((!(!(inst).is_null()))) || ((!(!((*(inst)).core).is_null()))))) || ((!(!((*((*(inst)).core)).dev_ops).is_null())))) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s invalid parameters\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_comm_session_init\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        ops_tbl = (*((*(inst)).core)).dev_ops;
        if ((flipped_state) >= ((4 as i32))) {
            {
                if (((msm_cvp_debug) & ((4 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: inst: %pK is already in state: %d\n\0".as_ptr()) as *const u8), get_debug_level_str((4 as i32)), inst, (*(inst)).state) };
                        }
                    }
                }
            }
            break '__lbl_exit;
        }
        {
            if (((msm_cvp_debug) & ((8192 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s: inst %pK\n\0".as_ptr()) as *const u8), get_debug_level_str((8192 as i32)), ((b"msm_comm_session_init\0".as_ptr()) as *const u8), inst) };
                    }
                }
            }
        }
        rc = (if ((!(ops_tbl).is_null()) && (((*(ops_tbl)).session_init).is_some())) { (((*(ops_tbl)).session_init).unwrap_unchecked())((*(ops_tbl)).hfi_device_data, ((inst) as *mut core::ffi::c_void), (((&raw mut (*(inst)).session)) as *mut *mut core::ffi::c_void)) } else { (0 as i32) });
        if (((rc) != 0) || ((!(!((*(inst)).session).is_null())))) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to call session init for: %pK, %pK, %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), (*((*(inst)).core)).dev_ops, inst, (*(inst)).session_type) };
                        }
                    }
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        change_cvp_inst_state(inst, (((4 as i32)) as u32));
    } // label: exit
    trace_tracing_mark_write((*(get_current())).tgid, ((b"msm_comm_session_init\0".as_ptr()) as *const u8), ((0 as i32)) != 0);
    return rc;
    0 as i32
}

// source line 1088
unsafe extern "C" fn msm_comm_session_close(mut flipped_state: i32, mut inst: *mut msm_cvp_inst) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut ops_tbl: *mut cvp_hfi_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_ops);
    '__lbl_exit: {
        rc = (0 as i32);
        trace_tracing_mark_write((*(get_current())).tgid, ((b"msm_comm_session_close\0".as_ptr()) as *const u8), ((1 as i32)) != 0);
        if (((((!(!(inst).is_null()))) || ((!(!((*(inst)).core).is_null()))))) || ((!(!((*((*(inst)).core)).dev_ops).is_null())))) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_comm_session_close\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        if ((flipped_state) >= ((6 as i32))) {
            {
                if (((msm_cvp_debug) & ((4 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: inst: %pK is already in state: %d\n\0".as_ptr()) as *const u8), get_debug_level_str((4 as i32)), inst, (*(inst)).state) };
                        }
                    }
                }
            }
            break '__lbl_exit;
        }
        ops_tbl = (*((*(inst)).core)).dev_ops;
        {
            if (((msm_cvp_debug) & ((8192 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s: inst %pK\n\0".as_ptr()) as *const u8), get_debug_level_str((8192 as i32)), ((b"msm_comm_session_close\0".as_ptr()) as *const u8), inst) };
                    }
                }
            }
        }
        rc = (if ((!(ops_tbl).is_null()) && (((*(ops_tbl)).session_end).is_some())) { (((*(ops_tbl)).session_end).unwrap_unchecked())((*(inst)).session) } else { (0 as i32) });
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to send close\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                        }
                    }
                }
            }
            break '__lbl_exit;
        }
        change_cvp_inst_state(inst, (((6 as i32)) as u32));
    } // label: exit
    trace_tracing_mark_write((*(get_current())).tgid, ((b"msm_comm_session_close\0".as_ptr()) as *const u8), ((0 as i32)) != 0);
    return rc;
    0 as i32
}

// source line 1119
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_comm_suspend() -> i32 {
    let mut ops_tbl: *mut cvp_hfi_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_ops);
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    let mut rc: i32 = (0 as i32);
    core = (*(cvp_driver)).cvp_core;
    if (!(!(core).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Failed to find cvp core\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_comm_suspend\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    ops_tbl = (*(core)).dev_ops;
    if (!(!(ops_tbl).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s Invalid device handle\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_comm_suspend\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    rc = (if ((!(ops_tbl).is_null()) && (((*(ops_tbl)).suspend).is_some())) { (((*(ops_tbl)).suspend).unwrap_unchecked())((*(ops_tbl)).hfi_device_data) } else { (0 as i32) });
    return rc;
}

// source line 1143
unsafe extern "C" fn get_flipped_state(mut present_state: i32, mut desired_state: i32) -> i32 {
    let mut flipped_state: i32 = 0 as i32;
    if ((((present_state) == ((3 as i32)))) && (((desired_state) > ((6 as i32))))) {
        flipped_state = (8 as i32);
    } else {
        if ((present_state) == ((9 as i32))) {
            flipped_state = (6 as i32);
        } else {
            flipped_state = present_state;
        }
    }
    return flipped_state;
}

// source line 1170
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_state_result_check(mut inst: *mut msm_cvp_inst, mut input: i32, mut state: i32) -> i32 {
    if ((input) == (((110 as i32)).wrapping_neg())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Timedout move from state: %s to %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), (((((((&raw mut (state_names))) as *mut [u8; 32])).wrapping_offset(((*(inst)).state) as isize))) as *mut u8), (((((((&raw mut (state_names))) as *mut [u8; 32])).wrapping_offset((state) as isize))) as *mut u8)) };
                    }
                }
            }
        }
        if (((*(inst)).state) != ((((9 as i32)) as u32))) {
            msm_cvp_comm_kill_session(inst);
        }
        return ((110 as i32)).wrapping_neg();
    }
    if (((input) != 0) && (((*(inst)).prev_hfi_error_code) != 0)) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Instance has invalid msg error code from FW\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1190
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_comm_try_state(mut inst: *mut msm_cvp_inst, mut state: i32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut flipped_state: i32 = 0 as i32;
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    trace_tracing_mark_write((*(get_current())).tgid, ((b"msm_cvp_comm_try_state\0".as_ptr()) as *const u8), ((1 as i32)) != 0);
    core = (*(cvp_driver)).cvp_core;
    if (!(!(inst).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid params %pK\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_comm_try_state\0".as_ptr()) as *const u8), inst) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(inst)).sync_lock)) as *mut mutex));
    if (((((*(inst)).state) == ((((9 as i32)) as u32)))) && ((((*(core)).state) == ((0 as u32))))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: inst %pK & core are in invalid\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_comm_try_state\0".as_ptr()) as *const u8), inst) };
                    }
                }
            }
        }
        mutex_unlock((((&raw mut (*(inst)).sync_lock)) as *mut mutex));
        return ((22 as i32)).wrapping_neg();
    }
    flipped_state = get_flipped_state((((*(inst)).state) as i32), state);
    {
        if (((msm_cvp_debug) & ((8192 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: inst: %pK (%#x) cur_state %s dest_state %s flipped_state = %s\n\0".as_ptr()) as *const u8), get_debug_level_str((8192 as i32)), inst, (*(inst)).sess_id, (((((((&raw mut (state_names))) as *mut [u8; 32])).wrapping_offset(((*(inst)).state) as isize))) as *mut u8), (((((((&raw mut (state_names))) as *mut [u8; 32])).wrapping_offset((state) as isize))) as *mut u8), (((((((&raw mut (state_names))) as *mut [u8; 32])).wrapping_offset((flipped_state) as isize))) as *mut u8)) };
                }
            }
        }
    }
    let __kf_sw_s_1: usize = match ((flipped_state) as i128) {
        1 => 0,
        2 => 1,
        3 => 2,
        4 => 3,
        5 => 4,
        6 => 5,
        7 => 6,
        8 => 7,
        9 => 8,
        _ => 9,
    };
    '__kf_sw_1: {
        if __kf_sw_s_1 <= 1 {
            rc = msm_comm_init_core(inst);
            if (((rc) != 0) || (((state) <= (get_flipped_state((((*(inst)).state) as i32), state))))) {
                break '__kf_sw_1;
            }
        }
        if __kf_sw_s_1 <= 2 {
            rc = msm_comm_init_core_done(inst);
            if (((rc) != 0) || (((state) <= (get_flipped_state((((*(inst)).state) as i32), state))))) {
                break '__kf_sw_1;
            }
        }
        if __kf_sw_s_1 <= 3 {
            rc = msm_comm_session_init(flipped_state, inst);
            if (((rc) != 0) || (((state) <= (get_flipped_state((((*(inst)).state) as i32), state))))) {
                break '__kf_sw_1;
            }
        }
        if __kf_sw_s_1 <= 4 {
            rc = msm_comm_session_init_done(flipped_state, inst);
            if (((rc) != 0) || (((state) <= (get_flipped_state((((*(inst)).state) as i32), state))))) {
                break '__kf_sw_1;
            }
        }
        if __kf_sw_s_1 <= 5 {
            {
                if (((msm_cvp_debug) & ((4 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: to CVP_CLOSE state\n\0".as_ptr()) as *const u8), get_debug_level_str((4 as i32))) };
                        }
                    }
                }
            }
            rc = msm_comm_session_close(flipped_state, inst);
            if (((rc) != 0) || (((state) <= (get_flipped_state((((*(inst)).state) as i32), state))))) {
                break '__kf_sw_1;
            }
        }
        if __kf_sw_s_1 <= 6 {
            {
                if (((msm_cvp_debug) & ((4 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: to CVP_CLOSE_DONE state\n\0".as_ptr()) as *const u8), get_debug_level_str((4 as i32))) };
                        }
                    }
                }
            }
            rc = wait_for_state(inst, ((flipped_state) as u32), (((7 as i32)) as u32), (((12 as i32)) as u32));
            if (((rc) != 0) || (((state) <= (get_flipped_state((((*(inst)).state) as i32), state))))) {
                break '__kf_sw_1;
            }
            msm_cvp_comm_session_clean(inst);
        }
        if __kf_sw_s_1 <= 8 {
            {
                if (((msm_cvp_debug) & ((4 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: Sending core uninit\n\0".as_ptr()) as *const u8), get_debug_level_str((4 as i32))) };
                        }
                    }
                }
            }
            rc = msm_cvp_deinit_core(inst);
            if (((rc) != 0) || (((state) <= (get_flipped_state((((*(inst)).state) as i32), state))))) {
                break '__kf_sw_1;
            }
        }
        if __kf_sw_s_1 <= 9 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: State not recognized\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                        }
                    }
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        }
    }
    mutex_unlock((((&raw mut (*(inst)).sync_lock)) as *mut mutex));
    rc = msm_cvp_state_result_check(inst, rc, state);
    trace_tracing_mark_write((*(get_current())).tgid, ((b"msm_cvp_comm_try_state\0".as_ptr()) as *const u8), ((0 as i32)) != 0);
    return rc;
}

// source line 1277
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_noc_error_info(mut core: *mut msm_cvp_core) -> i32 {
    let mut ops_tbl: *mut cvp_hfi_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_ops);
    static mut last_fault_count: u32 = (0 as u32);
    if (((!(!(core).is_null()))) || ((!(!((*(core)).dev_ops).is_null())))) {
        {
            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Invalid parameters: %pK\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"msm_cvp_noc_error_info\0".as_ptr()) as *const u8), core) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(((*(core)).smmu_fault_count) != 0))) || ((((*(core)).smmu_fault_count) == (last_fault_count)))) {
        return (0 as i32);
    }
    last_fault_count = (*(core)).smmu_fault_count;
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: cvp ssr count %d %d %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), (*(core)).ssr_count, ((*(core)).resources).max_ssr_allowed, (*(core)).smmu_fault_count) };
                }
            }
        }
    }
    ops_tbl = (*(core)).dev_ops;
    (if ((!(ops_tbl).is_null()) && (((*(ops_tbl)).noc_error_info).is_some())) { (((*(ops_tbl)).noc_error_info).unwrap_unchecked())((*(ops_tbl)).hfi_device_data) } else { (0 as i32) });
    if (((*(core)).smmu_fault_count) >= (((*(core)).resources).max_ssr_allowed)) {
        {
            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: msm_cvp_smmu_fault_recovery %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), msm_cvp_smmu_fault_recovery) };
                    }
                }
            }
        }
        if (msm_cvp_smmu_fault_recovery) != 0 {
            ((*(core)).resources).non_fatal_pagefaults = ((1 as i32)) != 0;
        }
        {
            if core::hint::unlikely((!(((*(core)).resources).non_fatal_pagefaults))) {
                __kabi_asm_msm_eva_msm_cvp_common_75();
                {
                    {
                    }
                    core::hint::unreachable_unchecked();
                }
            }
        }
    }
    return (0 as i32);
}

// source line 1311
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_trigger_ssr(mut core: *mut msm_cvp_core, mut r#type: u32) -> i32 {
    if (!(!(core).is_null())) {
        {
            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Invalid parameters\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"msm_cvp_trigger_ssr\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*(core)).ssr_type = r#type;
    schedule_work((((&raw mut (*(core)).ssr_work)) as *mut work_struct));
    return (0 as i32);
}

// source line 1323
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_ssr_handler(mut work: *mut work_struct) {
    let mut rc: i32 = 0 as i32;
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    let mut ops_tbl: *mut cvp_hfi_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_ops);
    let mut inst: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    let mut s: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    let mut inst_temp: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    let mut response: msm_cvp_cb_cmd_done = core::mem::zeroed::<msm_cvp_cb_cmd_done>();
    let mut inst__1: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    let mut inst_t: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    let mut inst__2: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    let mut inst_t__3: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                if (!(!(work).is_null())) {
                    return;
                }
                core = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1096 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_core) };
                if (((!(!(core).is_null()))) || ((!(!((*(core)).dev_ops).is_null())))) {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_ssr_handler\0".as_ptr()) as *const u8)) };
                                }
                            }
                        }
                    }
                    return;
                }
                ops_tbl = (*(core)).dev_ops;
                if (((*(core)).ssr_type) == ((((4 as i32)) as u32))) {
                    inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Session abort triggered\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                                }
                            }
                        }
                    }
                    mutex_lock((((&raw mut (*(core)).lock)) as *mut mutex));
                    {
                        { { let __v: *mut msm_cvp_inst = { {
}
((((((((*((((&raw mut (*(core)).instances)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_inst) }; inst = __v; __v }; { let __v: *mut msm_cvp_inst = { {
}
(((((((((*(inst)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_inst) }; inst_temp = __v; __v } };
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut msm_cvp_inst = inst_temp; inst = __v; __v }; { let __v: *mut msm_cvp_inst = { {
}
(((((((((*(inst_temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_inst) }; inst_temp = __v; __v } }; }
                            if !((!((list_is_head((((((&raw mut (*(inst)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(core)).instances)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                            {
                                if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                                        {
                                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Session to abort: inst %#x ref %x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), inst, kref_read((((((&raw mut (*(inst)).kref)) as *mut kref)) as *const kref))) };
                                        }
                                    }
                                }
                            }
                            if ((inst) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst))) {
                                s = cvp_get_inst_validate((*(inst)).core, ((inst) as *mut core::ffi::c_void));
                                if (!(!(s).is_null())) {
                                    {
                                        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                                {
                                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Session is not a valid session\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"msm_cvp_ssr_handler\0".as_ptr()) as *const u8)) };
                                                }
                                            }
                                        }
                                    }
                                    continue '__kf_loop_1;
                                }
                                print_hfi_queue_info(ops_tbl);
                                cvp_put_inst(s);
                            } else {
                                {
                                    if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                                            {
                                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: No active CVP session to abort\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32))) };
                                            }
                                        }
                                    }
                                }
                            }
                            break '__kf_loop_1;
                        }
                    }
                    mutex_unlock((((&raw mut (*(core)).lock)) as *mut mutex));
                    return;
                }
                if (((*(core)).ssr_type) == ((((5 as i32)) as u32))) {
                    response = { let mut __init: msm_cvp_cb_cmd_done = core::mem::zeroed();
__init.device_id = (((1 as i32)) as u32);
__init };
                    inst__1 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Session error triggered\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                                }
                            }
                        }
                    }
                    mutex_lock((((&raw mut (*(core)).lock)) as *mut mutex));
                    {
                        { { let __v: *mut msm_cvp_inst = { {
}
((((((((*((((&raw mut (*(core)).instances)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_inst) }; inst__1 = __v; __v }; { let __v: *mut msm_cvp_inst = { {
}
(((((((((*(inst__1)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_inst) }; inst_t = __v; __v } };
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut msm_cvp_inst = inst_t; inst__1 = __v; __v }; { let __v: *mut msm_cvp_inst = { {
}
(((((((((*(inst_t)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_inst) }; inst_t = __v; __v } }; }
                            if !((!((list_is_head((((((&raw mut (*(inst__1)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(core)).instances)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                            if ((inst__1) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst))) {
                                {
                                    if (((msm_cvp_debug) & ((4 as i32)))) != 0 {
                                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                                            {
                                                { {
}
_printk(((b"\x016msm_cvp: %4s: Session to be taken for session error 0x%x\n\0".as_ptr()) as *const u8), get_debug_level_str((4 as i32)), inst__1) };
                                            }
                                        }
                                    }
                                }
                                (response).session_id = ((inst__1) as *mut core::ffi::c_void);
                                break '__kf_loop_2;
                            }
                        }
                    }
                    mutex_unlock((((&raw mut (*(core)).lock)) as *mut mutex));
                    if (!(!((response).session_id).is_null())) {
                        {
                            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: No active session\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                                    }
                                }
                            }
                        }
                        return;
                    }
                    (response).device_id = (((255 as i32)) as u32);
                    (response).status = (2147483657 as u32);
                    (response).size = (((760u64)) as u32);
                    handle_session_error((((29 as i32)) as u32), (((((&raw mut (response))) as *mut msm_cvp_cb_cmd_done)) as *mut core::ffi::c_void));
                    return;
                }
                if (((*(core)).ssr_type) == ((((8 as i32)) as u32))) {
                    inst__2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Session timeout triggered\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                                }
                            }
                        }
                    }
                    mutex_lock((((&raw mut (*(core)).lock)) as *mut mutex));
                    {
                        { { let __v: *mut msm_cvp_inst = { {
}
((((((((*((((&raw mut (*(core)).instances)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_inst) }; inst__2 = __v; __v }; { let __v: *mut msm_cvp_inst = { {
}
(((((((((*(inst__2)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_inst) }; inst_t__3 = __v; __v } };
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { { let __v: *mut msm_cvp_inst = inst_t__3; inst__2 = __v; __v }; { let __v: *mut msm_cvp_inst = { {
}
(((((((((*(inst_t__3)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_inst) }; inst_t__3 = __v; __v } }; }
                            if !((!((list_is_head((((((&raw mut (*(inst__2)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(core)).instances)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
                            if ((inst__2) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst))) {
                                {
                                    if (((msm_cvp_debug) & ((4 as i32)))) != 0 {
                                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                                            {
                                                { {
}
_printk(((b"\x016msm_cvp: %4s: Session to be taken for session timeout 0x%x\n\0".as_ptr()) as *const u8), get_debug_level_str((4 as i32)), inst__2) };
                                            }
                                        }
                                    }
                                }
                                handle_session_timeout(inst__2, ((0 as i32)) != 0);
                                break '__kf_loop_3;
                            }
                        }
                    }
                    mutex_unlock((((&raw mut (*(core)).lock)) as *mut mutex));
                    return;
                }
                if (((*(core)).ssr_type) == ((((7 as i32)) as u32))) {
                    trigger_smmu_fault = ((1 as i32)) != 0;
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: smmu fault triggered\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                                }
                            }
                        }
                    }
                    return;
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: send_again
            1 => {
                mutex_lock((((&raw mut (*(core)).lock)) as *mut mutex));
                if (((*(core)).state) == ((((2 as i32)) as u32))) {
                    {
                        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: ssr type %d at %llu\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"msm_cvp_ssr_handler\0".as_ptr()) as *const u8), (*(core)).ssr_type, get_aon_time()) };
                                }
                            }
                        }
                    }
                    (*(core)).trigger_ssr = ((1 as i32)) != 0;
                    rc = (if ((!(ops_tbl).is_null()) && (((*(ops_tbl)).core_trigger_ssr).is_some())) { (((*(ops_tbl)).core_trigger_ssr).unwrap_unchecked())((*(ops_tbl)).hfi_device_data, (*(core)).ssr_type) } else { (0 as i32) });
                    if (rc) != 0 {
                        if ((rc) == (((11 as i32)).wrapping_neg())) {
                            (*(core)).trigger_ssr = ((0 as i32)) != 0;
                            mutex_unlock((((&raw mut (*(core)).lock)) as *mut mutex));
                            usleep_range((((500 as i32)) as u64), (((1000 as i32)) as u64));
                            {
                                if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                                        {
                                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Retry ssr\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32))) };
                                        }
                                    }
                                }
                            }
                            __kforge_lbl = 1; continue '__kforge_sm;
                        }
                        {
                            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: trigger_ssr failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_ssr_handler\0".as_ptr()) as *const u8)) };
                                    }
                                }
                            }
                        }
                        (*(core)).trigger_ssr = ((0 as i32)) != 0;
                    }
                } else {
                    {
                        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: cvp core %pK not initialized\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"msm_cvp_ssr_handler\0".as_ptr()) as *const u8), core) };
                                }
                            }
                        }
                    }
                }
                mutex_unlock((((&raw mut (*(core)).lock)) as *mut mutex));
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 1446
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_comm_generate_sys_error(mut inst: *mut msm_cvp_inst) {
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    let mut cmd: u32 = (((9 as i32)) as u32);
    let mut response: msm_cvp_cb_cmd_done = { let mut __init: msm_cvp_cb_cmd_done = core::mem::zeroed();
__init.device_id = (0 as u32);
__init };
    if (((!(!(inst).is_null()))) || ((!(!((*(inst)).core).is_null())))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid input parameters\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_comm_generate_sys_error\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return;
    }
    {
        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: inst %pK\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"msm_cvp_comm_generate_sys_error\0".as_ptr()) as *const u8), inst) };
                }
            }
        }
    }
    core = (*(inst)).core;
    handle_sys_error(cmd, (((((&raw mut (response))) as *mut msm_cvp_cb_cmd_done)) as *mut core::ffi::c_void));
}

// source line 1462
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_comm_kill_session(mut inst: *mut msm_cvp_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut flags: u64 = (0 as u64);
    if (((((!(!(inst).is_null()))) || ((!(!((*(inst)).core).is_null()))))) || ((!(!((*((*(inst)).core)).dev_ops).is_null())))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid input parameters\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_comm_kill_session\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    } else {
        if (!(!((*(inst)).session).is_null())) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: no session to kill for inst %pK\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_comm_kill_session\0".as_ptr()) as *const u8), inst) };
                        }
                    }
                }
            }
            return (0 as i32);
        }
    }
    {
        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: inst %pK, session %x state %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"msm_cvp_comm_kill_session\0".as_ptr()) as *const u8), inst, (*(inst)).sess_id, (*(inst)).state) };
                }
            }
        }
    }
    if (((((*(inst)).state) >= ((((5 as i32)) as u32)))) && ((((*(inst)).state) < ((((7 as i32)) as u32))))) {
        msm_comm_session_abort(inst);
        change_cvp_inst_state(inst, (((9 as i32)) as u32));
    }
    if (((*(inst)).state) >= ((((8 as i32)) as u32))) {
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut ((*(inst)).event_handler).lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        ((*(inst)).event_handler).event = (((1 as i32)) as u32);
        spin_unlock_irqrestore((((&raw mut ((*(inst)).event_handler).lock)) as *mut spinlock), flags);
        __wake_up((((&raw mut ((*(inst)).event_handler).wq)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    }
    return rc;
}

// source line 1498
unsafe extern "C" fn set_internal_buf_on_fw(mut inst: *mut msm_cvp_inst, mut handle: *mut msm_cvp_smem) -> i32 {
    let mut ops_tbl: *mut cvp_hfi_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_ops);
    let mut rc: i32 = (0 as i32);
    let mut iova: u32 = 0 as u32;
    let mut size: u32 = 0 as u32;
    if (((((((!(!(inst).is_null()))) || ((!(!((*(inst)).core).is_null()))))) || ((!(!((*((*(inst)).core)).dev_ops).is_null()))))) || ((!(!(handle).is_null())))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s - invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"set_internal_buf_on_fw\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    ops_tbl = (*((*(inst)).core)).dev_ops;
    iova = (*(handle)).device_addr;
    size = (*(handle)).size;
    {
        if (((msm_cvp_debug) & ((8192 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s: allocated ARP buffer : %x\n\0".as_ptr()) as *const u8), get_debug_level_str((8192 as i32)), ((b"set_internal_buf_on_fw\0".as_ptr()) as *const u8), iova) };
                }
            }
        }
    }
    rc = (if ((!(ops_tbl).is_null()) && (((*(ops_tbl)).session_set_buffers).is_some())) { (((*(ops_tbl)).session_set_buffers).unwrap_unchecked())((*(inst)).session, iova, size) } else { (0 as i32) });
    if (rc) != 0 {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: cvp_session_set_buffers failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                    }
                }
            }
        }
        return rc;
    }
    return (0 as i32);
}

// source line 1528
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_comm_set_arp_buffers(mut inst: *mut msm_cvp_inst) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut buf: *mut cvp_internal_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_internal_buf);
    '__lbl_error: {
        rc = (0 as i32);
        if (((((!(!(inst).is_null()))) || ((!(!((*(inst)).core).is_null()))))) || ((!(!((*((*(inst)).core)).dev_ops).is_null())))) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s invalid parameters\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_comm_set_arp_buffers\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        buf = cvp_allocate_arp_bufs(inst, (((3145728 as i32)) as u32));
        if (!(!(buf).is_null())) {
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        rc = set_internal_buf_on_fw(inst, (*(buf)).smem);
        if (rc) != 0 {
            break '__lbl_error;
        }
        rc = wait_for_sess_signal_receipt(inst, (((13 as i32)) as u32));
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: set_buffer_done failed %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), rc) };
                        }
                    }
                }
            }
            break '__lbl_error;
        }
        return rc;
    } // label: error
    if ((rc) != (((12 as i32)).wrapping_neg())) {
        cvp_release_arp_buffers(inst);
    }
    return rc;
    0 as i32
}

// source line 1563
#[unsafe(no_mangle)]
pub unsafe extern "C" fn is_cvp_inst_valid(mut inst: *mut msm_cvp_inst) -> bool {
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    let mut sess: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    core = (*(cvp_driver)).cvp_core;
    if (!(!(core).is_null())) {
        return ((0 as i32)) != 0;
    }
    mutex_lock((((&raw mut (*(core)).lock)) as *mut mutex));
    {
        sess = { {
}
((((((((*((((&raw mut (*(core)).instances)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_inst) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_cvp_inst = { {
}
(((((((((*(sess)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_inst) }; sess = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(sess)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(core)).instances)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((inst) == (sess)) {
                if (kref_read((((((&raw mut (*(inst)).kref)) as *mut kref)) as *const kref))) != 0 {
                    mutex_unlock((((&raw mut (*(core)).lock)) as *mut mutex));
                    return ((1 as i32)) != 0;
                }
            }
        }
    }
    mutex_unlock((((&raw mut (*(core)).lock)) as *mut mutex));
    return ((0 as i32)) != 0;
}

// source line 1585
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_print_inst(mut tag: u32, mut inst: *mut msm_cvp_inst) -> i32 {
    let mut session_prop: *mut cvp_session_prop = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_session_prop);
    if (!(!(inst).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s invalid inst %pK\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_print_inst\0".as_ptr()) as *const u8), inst) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    session_prop = (((&raw mut (*(inst)).prop)) as *mut cvp_session_prop);
    {
        if (((((msm_cvp_debug) as u32)) & (tag))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                if ((((tag) == ((((1 as i32)) as u32)))) || (((tag) == ((((2 as i32)) as u32))))) {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s inst stype %d %pK id = %#x ptype %#x prio %#x secure %#x kmask %#x\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str(((tag) as i32)), (((&raw mut (*(inst)).proc_name)) as *mut u8), (*(inst)).session_type, inst, (*(inst)).sess_id, ((*(inst)).prop).r#type, ((*(inst)).prop).priority, ((*(inst)).prop).is_secure, ((*(inst)).prop).kernel_mask) };
                } else {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s inst stype %d %pK id = %#x ptype %#x prio %#x secure %#x kmask %#x\0".as_ptr()) as *const u8), get_debug_level_str(((tag) as i32)), (((&raw mut (*(inst)).proc_name)) as *mut u8), (*(inst)).session_type, inst, (*(inst)).sess_id, ((*(inst)).prop).r#type, ((*(inst)).prop).priority, ((*(inst)).prop).is_secure, ((*(inst)).prop).kernel_mask) };
                }
            }
        }
    }
    {
        if (((((msm_cvp_debug) as u32)) & (tag))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                if ((((tag) == ((((1 as i32)) as u32)))) || (((tag) == ((((2 as i32)) as u32))))) {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: dmask %#x, kref %#x state %#x session_error_code 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str(((tag) as i32)), ((*(inst)).prop).dsp_mask, kref_read((((((&raw mut (*(inst)).kref)) as *mut kref)) as *const kref)), (*(inst)).state, (*(inst)).session_error_code) };
                } else {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: dmask %#x, kref %#x state %#x session_error_code 0x%x\n\0".as_ptr()) as *const u8), get_debug_level_str(((tag) as i32)), ((*(inst)).prop).dsp_mask, kref_read((((((&raw mut (*(inst)).kref)) as *mut kref)) as *const kref)), (*(inst)).state, (*(inst)).session_error_code) };
                }
            }
        }
    }
    {
        if (((((msm_cvp_debug) as u32)) & (tag))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                if ((((tag) == ((((1 as i32)) as u32)))) || (((tag) == ((((2 as i32)) as u32))))) {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: session name %s\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str(((tag) as i32)), (((&raw mut (*(session_prop)).session_name)) as *mut u8)) };
                } else {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: session name %s\0".as_ptr()) as *const u8), get_debug_level_str(((tag) as i32)), (((&raw mut (*(session_prop)).session_name)) as *mut u8)) };
                }
            }
        }
    }
    return (0 as i32);
}

